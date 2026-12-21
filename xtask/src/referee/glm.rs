//! Binary logistic and Poisson regression: the Show-code Python, which solves each step of
//! Fisher's scoring exactly in fractions and works the log-likelihood with Loader's terms, against
//! the Rust engine's double-double QR, on the reference cases whose terms are one of the dialog's
//! models, seeded random data (events with and without trials by every link, counts with and
//! without an exposure, one to two continuous predictors, none or one categorical, every model,
//! missing cells) and the edges: separated outcomes, a constant outcome, an aliased predictor, a
//! level seen once, an exposure of 0, values near 1e±100 and a billion trials a row; with
//! predictions at the rows with no response, on the cases and the random data sets.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;
use statlab_report::scripts::fit_regression::model_terms;

use super::{Referee, Verdict, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("binary logistic and Poisson regression: the reference cases", references),
    ("binary logistic and Poisson regression: 40 seeded random data sets", random),
    ("binary logistic and Poisson regression: separation, a constant outcome, aliasing, far values", edges),
];

/// One data set: the response, each row's trials or exposure, the continuous predictors and the
/// categorical ones (each row's level by name).
struct Data {
    binary: bool,
    y: Vec<Option<f64>>,
    extra: Option<Vec<Option<f64>>>,
    continuous: Vec<Vec<Option<f64>>>,
    categorical: Vec<Vec<Option<String>>>,
    link: &'static str,
}

/// A residual or z: the Python's fit is the exact solution of the last scoring step rounded once,
/// the Rust's a double-double QR's, so a residual whose observed and fitted counts nearly cancel
/// (√(mμ)·ε at a billion trials or ten million counts) is held to 1e-11 rather than to 12 digits.
///
/// A term's likelihood-ratio χ² is the difference of two deviances, each right to its last place,
/// so a small one cancels to that place: it and its p-value are held to 1e-10 too.
fn cancels(path: &str) -> bool {
    [".residuals[", ".residual", ".standardized", ".z"].iter().any(|key| path.contains(key))
        || path.contains(".terms[") && (path.ends_with(".lr") || path.ends_with(".lrP"))
}

/// The regression's Wald χ² and its p-value: b′V⁻¹b over every coefficient but the constant
/// inverts their covariance, whose condition (a product with its own predictors, a predictor far
/// from 0) magnifies the two fits' last-place differences, and a small p-value magnifies them
/// again by about χ²/2, near its |ln p|; held to 1e-10 of itself, times 1 + |ln p| for the p-value.
fn wald(path: &str) -> bool {
    path.ends_with(".regression.wald") || path.ends_with(".regression.waldP")
}

/// Whether both engines gave a result; an error if they disagree.
fn fit(referee: &mut Referee, data: &Data, model: &str, level: f64, label: &str) -> Result<bool> {
    let command = if data.binary { "stat.regression.binary-logistic" } else { "stat.regression.poisson" };
    let mut columns: Vec<Column> = vec![numeric("Y", data.y.clone())];
    let continuous: Vec<usize> = (0..data.continuous.len()).map(|i| 1 + i).collect();
    columns.extend(data.continuous.iter().enumerate().map(|(i, values)| numeric(&format!("X{}", i + 1), values.clone())));
    let categorical: Vec<usize> = (0..data.categorical.len()).map(|i| columns.len() + i).collect();
    columns.extend(data.categorical.iter().enumerate().map(|(i, values)| text(&format!("G{}", i + 1), values.clone())));
    let extra = data.extra.as_ref().map(|values| {
        columns.push(numeric("N", values.clone()));
        columns.len() - 1
    });
    let extra = extra.map_or(-1, |e| e as i64);
    let settings = if data.binary {
        json!({
            "response": 0, "trials": extra, "event": null, "continuous": continuous, "categorical": categorical,
            "model": model, "link": data.link, "level": level, "residuals": true, "predict": true,
        })
    } else {
        json!({
            "response": 0, "exposure": extra, "continuous": continuous, "categorical": categorical,
            "model": model, "level": level, "residuals": true, "predict": true,
        })
    };
    match referee.verdict(command, &sheet(columns), &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    !(cancels(&d.path) && super::within(a, b, if d.path.contains(".terms[") { 1e-10 } else { 1e-11 })
                        || wald(&d.path) && super::within(a, b, 1e-10 * a.abs().max(b.abs()) * (1.0 + a.abs().ln().abs())))
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

fn floats(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|values| values.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

/// The model whose terms these are, if they are one of the dialog's.
fn model_of(terms: &Value, continuous: usize, categorical: usize) -> Option<&'static str> {
    let terms: Vec<Vec<usize>> = serde_json::from_value(terms.clone()).ok()?;
    ["linear", "interactions", "quadratic"].into_iter().find(|model| model_terms(model, continuous, categorical).as_ref() == Some(&terms))
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("glm-regression.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let continuous: Vec<Vec<Option<f64>>> = input["continuous"].as_array().into_iter().flatten().map(floats).collect();
        let categorical: Vec<Vec<Option<String>>> = input["categorical"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|factor| {
                let levels = &factor["levels"];
                factor["codes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|code| code.as_u64().and_then(|code| levels[code as usize].as_str()).map(str::to_owned))
                    .collect()
            })
            .collect();
        let Some(model) = model_of(&input["terms"], continuous.len(), categorical.len()) else { continue };
        // The new settings the case predicts at, as rows with no response.
        let (mut continuous, mut categorical) = (continuous, categorical);
        let mut y = floats(&input["y"]);
        let predict = &input["predict"];
        let added = predict["rows"].as_array().map_or(0, Vec::len);
        for (j, column) in continuous.iter_mut().enumerate() {
            column.extend(floats(&predict["continuous"][j]));
        }
        for (j, column) in categorical.iter_mut().enumerate() {
            let levels = &input["categorical"][j]["levels"];
            column.extend(
                predict["categorical"][j]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|code| code.as_u64().and_then(|code| levels[code as usize].as_str()).map(str::to_owned)),
            );
        }
        y.extend(std::iter::repeat_n(None, added));
        let binary = input["family"] == "binomial";
        let extra = if binary { &input["trials"] } else { &input["exposure"] };
        let data = Data {
            binary,
            y,
            extra: extra.is_array().then(|| {
                let mut values = floats(extra);
                let exposures = floats(&predict["exposure"]);
                values.extend(if exposures.is_empty() { vec![Some(10.0); added] } else { exposures });
                values
            }),
            continuous,
            categorical,
            link: match input["link"].as_str() {
                Some("normit") => "normit",
                Some("gompit") => "gompit",
                _ => "logit",
            },
        };
        if !fit(referee, &data, model, input["level"].as_f64().unwrap_or(0.95), label)? {
            return Err(format!("{label}: both engines refused it"));
        }
        checked += 1;
    }
    if checked < 14 {
        return Err(format!("only {checked} reference cases have a dialog's model"));
    }
    Ok(())
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261222);
    const LEVELS: [&str; 3] = ["North", "East", "South"];
    for k in 0..40 {
        let binary = k % 2 == 0;
        let model = ["linear", "linear", "interactions", "quadratic"][(k / 2) % 4];
        let c = 1 + (random.next() * 2.0).floor() as usize;
        let g = usize::from(random.next() < 0.5);
        let levels = 2 + (random.next() * 2.0).floor() as usize;
        let grouped = k % 4 < 2;
        let n = if grouped { 16 + (random.next() * 12.0).floor() as usize } else { 60 + (random.next() * 60.0).floor() as usize };
        let link = ["logit", "normit", "gompit"][(k / 2) % 3];
        let starts: Vec<f64> = (0..c).map(|_| [0.0, -5.0, 100.0][(random.next() * 3.0).floor() as usize]).collect();
        let slopes: Vec<f64> = (0..c).map(|_| (random.next() - 0.5) * 0.8).collect();
        let shift = (random.next() - 0.5) * 1.2;
        let mut data = Data {
            binary,
            y: Vec::new(),
            extra: (binary == grouped || !binary && k % 3 == 1).then(Vec::new),
            continuous: vec![Vec::new(); c],
            categorical: vec![Vec::new(); g],
            link,
        };
        if !binary && k % 3 != 1 {
            data.extra = None;
        }
        for i in 0..n {
            let x: Vec<f64> = (0..c).map(|_| (random.next() * 10.0 * 100.0).round() / 100.0).collect();
            let group = i % levels;
            let mut eta = -0.5 + if g > 0 { shift * group as f64 } else { 0.0 };
            for (j, value) in x.iter().enumerate() {
                eta += slopes[j] * (value - 5.0);
            }
            if binary {
                let chance = 1.0 / (1.0 + (-eta).exp());
                let trials = if grouped { 5.0 + (random.next() * 40.0).floor() } else { 1.0 };
                let events = (0..trials as usize).filter(|_| random.next() < chance).count() as f64;
                data.y.push(Some(events));
                if let Some(extra) = data.extra.as_mut() {
                    extra.push(Some(trials));
                }
            } else {
                let exposure = if data.extra.is_some() { 0.5 + (random.next() * 4.0).round() / 2.0 } else { 1.0 };
                let mean = exposure * (1.5 + 0.5 * eta).exp();
                // A Poisson draw by counting arrivals.
                let (mut count, mut time) = (0.0, -random.next().ln());
                while time < mean {
                    count += 1.0;
                    time -= random.next().ln();
                }
                data.y.push(Some(count));
                if let Some(extra) = data.extra.as_mut() {
                    extra.push(Some(exposure));
                }
            }
            for (j, value) in x.iter().enumerate() {
                data.continuous[j].push(Some(starts[j] + value));
            }
            if g > 0 {
                data.categorical[0].push(Some(LEVELS[group].to_owned()));
            }
            if k % 7 == 3 && i % 9 == 4 {
                match i % 2 {
                    0 => data.y[i] = None,
                    _ => data.continuous[0][i] = None,
                }
            }
        }
        // New settings to predict at: rows with every predictor (and an exposure) but no response.
        for i in 0..1 + k % 3 {
            data.y.push(None);
            for (j, column) in data.continuous.iter_mut().enumerate() {
                column.push(Some(starts[j] + (random.next() * 1200.0).round() / 100.0 - 1.0));
            }
            if g > 0 {
                data.categorical[0].push(Some(LEVELS[i % levels].to_owned()));
            }
            if let Some(extra) = data.extra.as_mut() {
                extra.push(Some(if binary { 10.0 } else { 0.5 + f64::from(i as u8) }));
            }
        }
        let level = [0.95, 0.9, 0.99][k % 3];
        let label =
            format!("random fit {k} ({}, {model}, {link}, {c} continuous, {g} categorical)", if binary { "events" } else { "counts" });
        // A random data set can separate its outcomes; then both engines must refuse it alike.
        fit(referee, &data, model, level, &label)?;
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let names = |values: &[&str]| values.iter().map(|&v| Some(v.to_owned())).collect::<Vec<_>>();
    let x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
    let events = |y: &[f64]| Data { binary: true, y: some(y), extra: None, continuous: vec![some(&x)], categorical: vec![], link: "logit" };
    // Outcomes the predictor separates completely: no finite fit.
    if fit(referee, &events(&[0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0]), "linear", 0.95, "separated outcomes")? {
        return Err("separated outcomes: a fit with no finite maximum was not refused".to_owned());
    }
    // One outcome only.
    if fit(referee, &events(&[1.0; 10]), "linear", 0.95, "a constant outcome")? {
        return Err("a constant outcome: a fit with one outcome was not refused".to_owned());
    }
    // Overlapping outcomes by every link.
    let y = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 1.0];
    for link in ["logit", "normit", "gompit"] {
        let mut data = events(&y);
        data.link = link;
        fit(referee, &data, "linear", 0.95, &format!("overlapping outcomes, {link}"))?;
    }
    // A predictor that is the sum of two others is left out.
    let x2 = [2.0, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 9.0, 7.0, 10.0];
    let sum: Vec<f64> = x.iter().zip(&x2).map(|(a, b)| a + b).collect();
    let counts = [1.0, 0.0, 2.0, 3.0, 2.0, 5.0, 4.0, 7.0, 6.0, 9.0];
    let data = Data {
        binary: false,
        y: some(&counts),
        extra: None,
        continuous: vec![some(&x), some(&x2), some(&sum)],
        categorical: vec![],
        link: "logit",
    };
    fit(referee, &data, "linear", 0.95, "an aliased predictor")?;
    // A level seen once fixes its own coefficient: that row has leverage 1.
    let groups = names(&["A", "A", "A", "B", "B", "B", "A", "B", "A", "C"]);
    let data = Data { binary: false, y: some(&counts), extra: None, continuous: vec![some(&x)], categorical: vec![groups], link: "logit" };
    fit(referee, &data, "linear", 0.9, "a level seen once")?;
    // An exposure of 0 is refused by both.
    let mut exposure = vec![Some(2.0); 10];
    exposure[3] = Some(0.0);
    let data =
        Data { binary: false, y: some(&counts), extra: Some(exposure), continuous: vec![some(&x)], categorical: vec![], link: "logit" };
    fit(referee, &data, "linear", 0.95, "an exposure of 0")?;
    // Events out of trials with a predictor near 1e-100 and one near 1e100.
    let tiny: Vec<f64> = x.iter().map(|v| v * 1e-100).collect();
    let huge: Vec<f64> = x2.iter().map(|v| v * 1e100).collect();
    let data = Data {
        binary: true,
        y: some(&[3.0, 5.0, 4.0, 9.0, 8.0, 12.0, 11.0, 15.0, 14.0, 17.0]),
        extra: Some(some(&[20.0; 10])),
        continuous: vec![some(&tiny), some(&huge)],
        categorical: vec![],
        link: "logit",
    };
    fit(referee, &data, "linear", 0.95, "predictors near 1e-100 and 1e100")?;
    // A billion trials a row.
    let data = Data {
        binary: true,
        y: some(&[1.2e8, 1.9e8, 2.8e8, 3.9e8, 5.1e8, 6.0e8, 7.2e8, 8.0e8, 8.8e8, 9.3e8]),
        extra: Some(some(&[1e9; 10])),
        continuous: vec![some(&x)],
        categorical: vec![],
        link: "logit",
    };
    fit(referee, &data, "quadratic", 0.95, "a billion trials a row")?;
    Ok(())
}
