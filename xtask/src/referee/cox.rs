//! Cox regression: the Show-code Python, which works the partial likelihood one risk set at a time
//! on columns combined exactly in fractions, against the Rust engine's tree over the event times in
//! double-double, on every reference case (Efron's, Breslow's and the exact ties, start times,
//! strata, clusters), 48 seeded random data sets (every way of handling ties, model and time scale
//! of the proportional hazards test, with and without start times, strata, clusters, missing cells,
//! rows to predict and times to give the survival at) and the edges: data in the predictors' own
//! order, refused by both, no failure, no predictor that varies, an aliased predictor, one failure,
//! every time the same, and values near 1e±150 and a billion off.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;
use statlab_report::scripts::fit_regression::model_terms;

use super::{Referee, Verdict, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("cox regression: the reference cases", references),
    ("cox regression: 48 seeded random data sets", random),
    ("cox regression: runaway coefficients, no failure, nothing that varies, aliasing, far values", edges),
];

/// One data set, by column.
#[derive(Default)]
struct Data {
    time: Vec<Option<f64>>,
    event: Vec<Option<f64>>,
    start: Option<Vec<Option<f64>>>,
    continuous: Vec<Vec<Option<f64>>>,
    categorical: Vec<Vec<Option<String>>>,
    strata: Option<Vec<Option<String>>>,
    clusters: Option<Vec<Option<f64>>>,
}

/// How to fit it.
struct How<'a> {
    model: &'a str,
    ties: &'a str,
    transform: &'a str,
    level: f64,
    times: Vec<f64>,
}

impl Default for How<'_> {
    fn default() -> Self {
        How { model: "linear", ties: "efron", transform: "km", level: 0.95, times: Vec::new() }
    }
}

/// How far each kind of number may part beyond 12 digits of itself:
///
/// - A coefficient is the root of a gradient both sides take to its rounding, so it is held to
///   1e-12 of its standard error when that is larger; so are what follow it: the ln of a ratio.
/// - A test's χ² that is a difference of two log-likelihoods, or a quadratic form of a gradient
///   near 0 (a small test of proportional hazards), keeps the digits of what it is a difference of.
/// - A relative risk and its limits are held on the scale of their logarithms, where both sides work.
/// - A martingale residual is a failure (0 or 1) less what the model expects of it.
fn allowed(path: &str) -> f64 {
    let has = |key: &str| path.contains(key);
    if has(".martingale") || has(".schoenfeld") || has(".deviance") || has(".predictors") {
        1e-10
    } else if has(".proportional") || has(".lr.") || has(".score.") || path.ends_with(".p") || path.ends_with(".z") {
        1e-11
    } else {
        1e-12
    }
}

/// Whether both engines gave a result; an error if they disagree.
fn fit(referee: &mut Referee, data: &Data, how: &How, label: &str) -> Result<bool> {
    let mut columns: Vec<Column> = vec![numeric("Hours", data.time.clone()), numeric("Failed", data.event.clone())];
    let mut add = |column: Column| {
        columns.push(column);
        columns.len() - 1
    };
    let start = data.start.as_ref().map_or(-1, |values| add(numeric("Start", values.clone())) as i64);
    let continuous: Vec<usize> =
        data.continuous.iter().enumerate().map(|(i, values)| add(numeric(&format!("X{}", i + 1), values.clone()))).collect();
    let categorical: Vec<usize> =
        data.categorical.iter().enumerate().map(|(i, values)| add(text(&format!("G{}", i + 1), values.clone()))).collect();
    let strata: Vec<usize> = data.strata.iter().map(|values| add(text("Line", values.clone()))).collect();
    let cluster = data.clusters.as_ref().map_or(-1, |values| add(numeric("Unit", values.clone())) as i64);
    let settings = json!({
        "time": 0, "start": start, "status": 1, "censored": "0", "continuous": continuous, "categorical": categorical,
        "model": how.model, "strata": strata, "cluster": cluster, "ties": how.ties, "level": how.level, "transform": how.transform,
        "times": how.times, "residuals": true, "predict": true,
    });
    match referee.verdict("stat.reliability.cox", &sheet(columns), &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    if a > 0.0 && b > 0.0 && (d.path.contains(".ratios") || d.path.contains(".predictions")) {
                        return !super::within(a.ln(), b.ln(), allowed(&d.path) * (1.0 + a.ln().abs()));
                    }
                    !super::within(a, b, allowed(&d.path) * (1.0 + a.abs().max(b.abs())))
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

/// A factor's rows by name, from its levels and codes.
fn names_of(factor: &Value, codes: &Value) -> Vec<Option<String>> {
    let name = |code: &Value| code.as_u64().and_then(|code| factor["levels"][code as usize].as_str()).map(str::to_owned);
    codes.as_array().into_iter().flatten().map(name).collect()
}

/// The model whose terms these are, if they are one of the dialog's.
fn model_of(terms: &Value, continuous: usize, categorical: usize) -> Option<&'static str> {
    let terms: Vec<Vec<usize>> = serde_json::from_value(terms.clone()).ok()?;
    ["linear", "interactions", "quadratic"].into_iter().find(|model| model_terms(model, continuous, categorical).as_ref() == Some(&terms))
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("cox-regression.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let mut data = Data {
            time: floats(&input["time"]),
            event: floats(&input["event"]),
            start: input["start"].is_array().then(|| floats(&input["start"])),
            continuous: input["continuous"].as_array().into_iter().flatten().map(floats).collect(),
            categorical: input["categorical"].as_array().into_iter().flatten().map(|f| names_of(f, &f["codes"])).collect(),
            strata: input["strata"].is_object().then(|| names_of(&input["strata"], &input["strata"]["codes"])),
            clusters: input["clusters"].is_array().then(|| floats(&input["clusters"])),
        };
        let Some(model) = model_of(&input["terms"], data.continuous.len(), data.categorical.len()) else { continue };
        // The new settings the case predicts at, as rows with no time.
        let predict = &input["predict"];
        for (j, column) in data.continuous.iter_mut().enumerate() {
            column.extend(floats(&predict["continuous"][j]));
        }
        for (j, column) in data.categorical.iter_mut().enumerate() {
            column.extend(names_of(&input["categorical"][j], &predict["categorical"][j]));
        }
        for transform in ["km", "identity", "log", "rank"] {
            let how = How {
                model,
                ties: input["ties"].as_str().unwrap_or("efron"),
                transform,
                level: input["level"].as_f64().unwrap_or(0.95),
                times: Vec::new(),
            };
            if !fit(referee, &data, &how, &format!("{label}, {transform}"))? {
                return Err(format!("{label}: both engines refused it"));
            }
        }
        checked += 1;
    }
    if checked < 26 {
        return Err(format!("only {checked} reference cases have a dialog's model"));
    }
    Ok(())
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20_261_227);
    const LEVELS: [&str; 3] = ["North", "East", "South"];
    let mut fitted = 0;
    for k in 0..48 {
        let model = ["linear", "linear", "interactions", "quadratic"][k % 4];
        let ties = ["efron", "breslow", "exact"][(k / 4) % 3];
        let c = 1 + (random.next() * 2.0).floor() as usize;
        let g = usize::from(random.next() < 0.6);
        let levels = 2 + (random.next() * 2.0).floor() as usize;
        let n = 25 + (random.next() * if ties == "exact" { 15.0 } else { 60.0 }).floor() as usize;
        let slopes: Vec<f64> = (0..c).map(|_| (random.next() - 0.5) * 0.6).collect();
        let starts: Vec<f64> = (0..c).map(|_| [0.0, -5.0, 1000.0][(random.next() * 3.0).floor() as usize]).collect();
        // Few different times make many ties.
        let grid = [1.0, 10.0, 0.01][(random.next() * 3.0).floor() as usize];
        let mut data = Data {
            start: (k % 5 == 1).then(Vec::new),
            continuous: vec![Vec::new(); c],
            categorical: vec![Vec::new(); g],
            strata: (k % 3 == 2).then(Vec::new),
            clusters: (k % 6 == 3).then(Vec::new),
            ..Data::default()
        };
        for i in 0..n {
            let mut eta = 0.0;
            for j in 0..c {
                let x = (random.next() * 1000.0).round() / 100.0;
                eta += slopes[j] * (x - 5.0);
                data.continuous[j].push(Some(starts[j] + x));
            }
            let group = i % levels;
            if g > 0 {
                eta += 0.4 * group as f64;
                data.categorical[0].push(Some(LEVELS[group].to_owned()));
            }
            // An exponential life, censored at random.
            let life = 40.0 * (-random.next().ln()) * (-eta).exp();
            let last = 80.0 * random.next();
            let entered = if data.start.is_some() && random.next() < 0.5 { (random.next() * 10.0).floor() } else { 0.0 };
            let time = entered + ((life.min(last) / grid).ceil() * grid).max(grid);
            data.time.push(Some((time * 100.0).round() / 100.0));
            data.event.push(Some(if life <= last { 1.0 } else { 0.0 }));
            if let Some(start) = data.start.as_mut() {
                start.push(Some(entered));
            }
            if let Some(strata) = data.strata.as_mut() {
                strata.push(Some(format!("Line {}", 1.0 + (random.next() * 2.0).floor())));
            }
            if let Some(clusters) = data.clusters.as_mut() {
                clusters.push(Some((i / 2) as f64));
            }
        }
        if k % 7 == 3 {
            data.time[4] = None;
            data.continuous[0][9] = None;
            data.event[11] = None;
        }
        // New settings to predict at: rows with every predictor but no time.
        for i in 0..k % 3 {
            for (j, column) in data.continuous.iter_mut().enumerate() {
                column.push(Some(starts[j] + (random.next() * 1200.0).round() / 100.0 - 1.0));
            }
            if g > 0 {
                data.categorical[0].push(Some(LEVELS[i % levels].to_owned()));
            }
        }
        let how = How {
            model,
            ties,
            transform: ["km", "identity", "log", "rank"][(k / 2) % 4],
            level: [0.95, 0.9, 0.99][k % 3],
            times: if k % 4 == 1 { vec![0.0, 5.0, 12.5, 30.0, 500.0] } else { Vec::new() },
        };
        let label = format!("random fit {k} ({model}, {ties}, {c} continuous, {g} categorical, {n} rows)");
        // A random data set can put its failures in order; then both engines must refuse it alike.
        fitted += usize::from(fit(referee, &data, &how, &label)?);
    }
    if fitted < 40 {
        return Err(format!("only {fitted} random data sets were fitted"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let names = |values: &[&str]| values.iter().map(|&v| Some(v.to_owned())).collect::<Vec<_>>();
    let time = [5.0, 8.0, 12.0, 12.0, 20.0, 21.0, 30.0, 34.0, 40.0, 55.0];
    let event = [1.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0];
    let x = [3.0, 1.0, 4.0, 1.5, 5.0, 9.0, 2.0, 6.0, 5.5, 3.5];
    let of = |time: &[f64], event: &[f64], x: &[f64]| Data {
        time: some(time),
        event: some(event),
        continuous: vec![some(x)],
        ..Data::default()
    };
    let refused = |referee: &mut Referee, data: &Data, how: &How, label: &str| {
        if fit(referee, data, how, label)? { Err(format!("{label}: not refused")) } else { Ok(()) }
    };
    let kept = |referee: &mut Referee, data: &Data, how: &How, label: &str| {
        if fit(referee, data, how, label)? { Ok(()) } else { Err(format!("{label}: refused")) }
    };
    let usual = How::default();
    // The predictor falls as the units fail one after the other: no finite maximum. (With two failures
    // tied, Efron's and Breslow's likelihoods have one, since each tied unit counts against the other.)
    let apart = [5.0, 8.0, 12.0, 13.0, 20.0, 21.0, 30.0, 34.0, 40.0, 55.0];
    let falling: Vec<f64> = (0..10).map(|i| 10.0 - f64::from(i)).collect();
    for ties in ["efron", "breslow", "exact"] {
        let how = How { ties, ..How::default() };
        refused(referee, &of(&apart, &event, &falling), &how, &format!("failures in the predictor's order, {ties}"))?;
        if ties != "exact" {
            kept(referee, &of(&time, &event, &falling), &how, &format!("failures in the predictor's order but for two tied, {ties}"))?;
        }
        kept(referee, &of(&time, &event, &x), &how, &format!("ten rows, {ties}"))?;
        kept(referee, &of(&time, &event, &x), &How { model: "quadratic", ..how }, &format!("ten rows, {ties}, a square"))?;
    }
    // A level in which no unit failed.
    let mut data = of(&time, &event, &x);
    data.categorical = vec![names(&["A", "B", "A", "A", "A", "B", "A", "A", "B", "A"])];
    refused(referee, &data, &usual, "a level without a failure")?;
    refused(referee, &of(&time, &[0.0; 10], &x), &usual, "no failure")?;
    refused(referee, &of(&time, &event, &[2.0; 10]), &usual, "a predictor that does not vary")?;
    // The one failure is last: nothing is at risk with it.
    let last = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    refused(referee, &of(&time, &last, &x), &usual, "one failure alone at the end")?;
    let first = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    kept(referee, &of(&time, &first, &x), &usual, "one failure among the rest")?;
    // Every unit ends at the same time.
    for ties in ["efron", "breslow", "exact"] {
        kept(referee, &of(&[7.0; 10], &event, &x), &How { ties, ..How::default() }, &format!("one time for all, {ties}"))?;
    }
    // A predictor that is the sum of two others is left out.
    let x2 = [2.0, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 9.0, 7.0, 10.0];
    let mut data = of(&time, &event, &x);
    data.continuous.push(some(&x2));
    data.continuous.push(x.iter().zip(&x2).map(|(a, b)| Some(a + b)).collect());
    kept(referee, &data, &usual, "an aliased predictor")?;
    // Far values.
    for (scale, shift, what) in [(1e150, 0.0, "near 1e150"), (1e-150, 0.0, "near 1e-150"), (1.0, 1e9, "a billion off")] {
        let far = |values: &[f64]| values.iter().map(|v| v * scale + shift).collect::<Vec<f64>>();
        kept(referee, &of(&time, &event, &far(&x)), &usual, &format!("a predictor {what}"))?;
        kept(referee, &of(&far(&time), &event, &x), &How { transform: "identity", ..How::default() }, &format!("times {what}"))?;
    }
    Ok(())
}
