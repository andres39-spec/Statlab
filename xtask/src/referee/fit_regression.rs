//! Fit regression model: the Show-code Python, which solves least squares exactly in fractions,
//! against the Rust engine's double-double QR, on the reference cases whose terms are one of the
//! dialog's models, seeded random data (one to three continuous predictors, none to two
//! categorical ones, every model, weights, replicates, missing cells) and the edges: an exact
//! plane, a flat response, one row more than coefficients, an aliased predictor, an empty cell, a
//! row of leverage 1 and values near 1e±200; predictions at rows with no response, on the cases
//! and the random data sets; and stepwise selection by every method, with and
//! without the hierarchy, on the reference cases that carry one (Hald's cement and the wrinkle
//! study) and on the random data sets with few terms.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;
use statlab_report::scripts::fit_regression::model_terms;

use super::{Referee, Verdict, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("fit regression model: the reference cases", references),
    ("fit regression model: 40 seeded random data sets", random),
    (
        "fit regression model: a plane, flat responses, extreme weights, an exact line selected, too few rows, aliasing, an empty cell, far values",
        edges,
    ),
];

const COMMAND: &str = "stat.regression.fit";

/// No selection: every term is in the model.
const NONE: Value = Value::Null;

/// One data set: the response, the continuous predictors, the categorical ones (each row's level
/// by name) and the weights.
struct Data {
    y: Vec<Option<f64>>,
    continuous: Vec<Vec<Option<f64>>>,
    categorical: Vec<Vec<Option<String>>>,
    weights: Option<Vec<Option<f64>>>,
}

/// Values in the response's units: a fit, a residual or a prediction's bounds, which cancel toward
/// 0 where the rows lie close to the model or the bounds straddle 0.
fn in_response_units(path: &str) -> bool {
    ["fit", "residual", "lower", "upper", "piLower", "piUpper"].iter().any(|key| path.ends_with(&format!(".{key}")))
        || path.contains(".fits[")
        || path.contains(".residuals[")
}

/// Whether both engines gave a result; an error if they disagree.
///
/// The Python works in exact fractions rounded once and the Rust in double-double, so a value in
/// the response's units that cancels toward 0 is held to 1e-13 of the largest response rather than
/// to 12 digits of itself, and a standardized residual to 1e-10.
fn fit(referee: &mut Referee, data: &Data, model: &str, selection: &Value, label: &str) -> Result<bool> {
    fit_at(referee, data, model, selection, 0.95, label)
}

/// As `fit`, predicting at the rows with no response at this confidence level.
fn fit_at(referee: &mut Referee, data: &Data, model: &str, selection: &Value, level: f64, label: &str) -> Result<bool> {
    let scale = data.y.iter().flatten().fold(0.0f64, |most, v| most.max(v.abs()));
    let mut columns: Vec<Column> = vec![numeric("Y", data.y.clone())];
    let continuous: Vec<usize> = (0..data.continuous.len()).map(|i| 1 + i).collect();
    columns.extend(data.continuous.iter().enumerate().map(|(i, values)| numeric(&format!("X{}", i + 1), values.clone())));
    let categorical: Vec<usize> = (0..data.categorical.len()).map(|i| columns.len() + i).collect();
    columns.extend(data.categorical.iter().enumerate().map(|(i, values)| text(&format!("G{}", i + 1), values.clone())));
    let weights = data.weights.as_ref().map(|values| {
        columns.push(numeric("W", values.clone()));
        columns.len() - 1
    });
    let settings = json!({
        "response": 0,
        "continuous": continuous,
        "categorical": categorical,
        "model": model,
        "weights": weights.map_or(-1, |w| w as i64),
        "residuals": true,
        "selection": selection.get("method").cloned().unwrap_or(json!("none")),
        "alphaEnter": selection.get("alphaEnter").cloned().unwrap_or(Value::Null),
        "alphaRemove": selection.get("alphaRemove").cloned().unwrap_or(Value::Null),
        "hierarchical": selection.get("hierarchical").cloned().unwrap_or(json!(true)),
        "predict": true,
        "level": level,
    });
    match referee.verdict(COMMAND, &sheet(columns), &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let floor = if in_response_units(&d.path) {
                        1e-13 * scale
                    } else if d.path.contains(".standardized") {
                        1e-10
                    } else {
                        return true;
                    };
                    !super::within(a, b, floor)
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
    let refs = reference("fit-regression.json")?;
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
        let data = Data {
            y,
            continuous,
            categorical,
            weights: input["weights"].is_array().then(|| {
                let mut weights = floats(&input["weights"]);
                weights.extend(std::iter::repeat_n(Some(1.0), added));
                weights
            }),
        };
        if !fit(referee, &data, model, &input["selection"], label)? {
            return Err(format!("{label}: both engines refused it"));
        }
        checked += 1;
    }
    if checked < 12 {
        return Err(format!("only {checked} reference cases have a dialog's model"));
    }
    Ok(())
}

/// A normal draw from the sum of 12 uniforms.
fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261221);
    const LEVELS: [&str; 4] = ["North", "East", "South", "West"];
    for k in 0..40 {
        let model = ["linear", "interactions", "quadratic"][k % 3];
        let c = 1 + (random.next() * 3.0).floor() as usize;
        let g = (random.next() * 3.0).floor() as usize;
        let levels: Vec<usize> = (0..g).map(|_| 2 + (random.next() * 3.0).floor() as usize).collect();
        let terms = model_terms(model, c, g).unwrap_or_default();
        // Enough rows for every column a model of these predictors could have.
        let columns = 1 + terms.len() * levels.iter().map(|&l| l - 1).product::<usize>().max(1) * 2;
        let n = columns + 4 + (random.next() * 30.0).floor() as usize;
        let decimals = [0, 1, 2, 3][(random.next() * 4.0).floor() as usize];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let starts: Vec<f64> = (0..c).map(|_| [0.0, -5.0, 100.0, 1e4][(random.next() * 4.0).floor() as usize]).collect();
        let effects: Vec<f64> = (0..c + 6).map(|_| (random.next() - 0.5) * 10.0).collect();
        let noise = [0.01, 0.5, 3.0][(random.next() * 3.0).floor() as usize];
        // Replicates: a few settings, each run several times.
        let replicate = k % 5 == 1;
        let settings: Vec<Vec<f64>> = (0..n.div_ceil(3)).map(|_| (0..c).map(|_| (random.next() * 10.0).round() / 2.0).collect()).collect();
        let mut data =
            Data { y: Vec::new(), continuous: vec![Vec::new(); c], categorical: vec![Vec::new(); g], weights: (k % 6 == 2).then(Vec::new) };
        for i in 0..n {
            let x: Vec<f64> = if replicate {
                settings[i % settings.len()].clone()
            } else {
                (0..c).map(|_| (random.next() * 10.0 * 1e3).round() / 1e3).collect()
            };
            let groups: Vec<usize> = levels.iter().map(|&l| i % l).collect();
            let mut truth = 50.0;
            for (j, value) in x.iter().enumerate() {
                truth += effects[j] * value + 0.1 * effects[(j + 1) % effects.len()] * value * value;
            }
            for (j, &group) in groups.iter().enumerate() {
                truth += effects[c + j] * group as f64;
            }
            data.y.push(Some(round(truth + noise * normal(&mut random))));
            for (j, value) in x.iter().enumerate() {
                data.continuous[j].push(Some(starts[j] + value));
            }
            for (j, &group) in groups.iter().enumerate() {
                data.categorical[j].push(Some(LEVELS[group].to_owned()));
            }
            if let Some(weights) = data.weights.as_mut() {
                weights.push(Some([1.0, 2.0, 0.5, 4.0][i % 4]));
            }
            if k % 7 == 3 && i % 5 == 2 {
                match i % 3 {
                    0 => data.y[i] = None,
                    1 => data.continuous[0][i] = None,
                    _ => {
                        if let Some(column) = data.categorical.first_mut() {
                            column[i] = None;
                        }
                    }
                }
            }
        }
        // New settings to predict at: rows with every predictor but no response, at levels seen.
        for i in 0..1 + k % 3 {
            data.y.push(None);
            for (j, column) in data.continuous.iter_mut().enumerate() {
                column.push(Some(starts[j] + (random.next() * 12.0 * 1e3).round() / 1e3 - 1.0));
            }
            for (j, column) in data.categorical.iter_mut().enumerate() {
                column.push(Some(LEVELS[(i + j) % levels[j]].to_owned()));
            }
            if let Some(weights) = data.weights.as_mut() {
                weights.push(None);
            }
        }
        let level = [0.95, 0.9, 0.99, 0.8][k % 4];
        // A selection on the data sets with few terms, since the Python refits every candidate at each step in fractions.
        let methods = ["stepwise", "forward", "backward", "forwardAicc", "forwardBic"];
        let selection = if terms.len() <= 6 && k % 2 == 0 {
            json!({"method": methods[(k / 2) % methods.len()], "hierarchical": k % 4 == 0})
        } else {
            Value::Null
        };
        let label = format!("random fit {k} ({model}, {c} continuous, {g} categorical, selection {})", selection["method"]);
        if !fit_at(referee, &data, model, &selection, level, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let names = |values: &[&str]| values.iter().map(|&v| Some(v.to_owned())).collect::<Vec<_>>();
    let x1 = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let x2 = [2.0, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 9.0];
    // Rows exactly on a plane: no scatter, so S is 0 and the tests have nothing to divide by.
    let plane: Vec<f64> = x1.iter().zip(&x2).map(|(a, b)| 3.0 + 2.0 * a - 0.5 * b).collect();
    let data = Data { y: some(&plane), continuous: vec![some(&x1), some(&x2)], categorical: vec![], weights: None };
    fit(referee, &data, "linear", &NONE, "an exact plane")?;
    // Backward elimination has no error to test the full model's terms against.
    if fit(referee, &data, "linear", &json!({"method": "backward"}), "backward on an exact plane")? {
        return Err("backward on an exact plane: a selection with no error to test against was not refused".to_owned());
    }
    // A response that never changes.
    let data = Data { y: some(&[5.0; 8]), continuous: vec![some(&x1)], categorical: vec![], weights: None };
    fit(referee, &data, "linear", &NONE, "a flat response")?;
    // A flat response of 0.3 with weights, whose weighted mean rounds off 0.3: still flat.
    let weights = some(&[1.0, 3.0, 0.7, 2.0, 0.1, 5.0, 1.3, 0.9]);
    let data = Data { y: some(&[0.3; 8]), continuous: vec![some(&x1)], categorical: vec![], weights: Some(weights) };
    fit(referee, &data, "linear", &NONE, "a flat response with weights")?;
    // Weights past 1e150 would carry the weighted sums out of the doubles: both refuse.
    let data = Data {
        y: some(&[1.0, 3.0, 2.0, 5.0, 4.0, 6.0, 8.0, 7.0]),
        continuous: vec![some(&x1)],
        categorical: vec![],
        weights: Some(some(&[1e308; 8])),
    };
    if fit(referee, &data, "linear", &NONE, "weights of 1e308")? {
        return Err("weights of 1e308: not refused".to_owned());
    }
    // y = 3 + 2x exactly beside a predictor of noise: x enters at once by stepwise and forward
    // selection, since it leaves no error at all, and nothing after it.
    let line: Vec<f64> = x1.iter().map(|x| 3.0 + 2.0 * x).collect();
    let noise = [0.4, -1.1, 0.9, 0.2, -0.6, 1.3, -0.3, 0.7];
    let data = Data { y: some(&line), continuous: vec![some(&noise), some(&x1)], categorical: vec![], weights: None };
    for method in ["stepwise", "forward"] {
        fit(referee, &data, "linear", &json!({"method": method}), &format!("{method} on an exact line"))?;
    }
    // One row more than coefficients, and as many: the second is refused.
    let data =
        Data { y: some(&[1.0, 3.0, 2.0, 5.0]), continuous: vec![some(&x1[..4]), some(&x2[..4])], categorical: vec![], weights: None };
    fit(referee, &data, "linear", &NONE, "one row more than coefficients")?;
    let data = Data { y: some(&[1.0, 3.0, 2.0]), continuous: vec![some(&x1[..3]), some(&x2[..3])], categorical: vec![], weights: None };
    if fit(referee, &data, "linear", &NONE, "as many rows as coefficients")? {
        return Err("as many rows as coefficients: a fit with no error degrees of freedom was not refused".to_owned());
    }
    // A predictor that is the sum of two others is left out.
    let sum: Vec<f64> = x1.iter().zip(&x2).map(|(a, b)| a + b).collect();
    let y = [3.1, 4.2, 6.8, 7.1, 9.9, 10.2, 13.0, 15.1];
    let data = Data { y: some(&y), continuous: vec![some(&x1), some(&x2), some(&sum)], categorical: vec![], weights: None };
    fit(referee, &data, "linear", &NONE, "an aliased predictor")?;
    fit(referee, &data, "linear", &json!({"method": "stepwise"}), "stepwise with an aliased candidate")?;
    fit(referee, &data, "interactions", &json!({"method": "forwardBic", "hierarchical": false}), "forward by BIC, aliased candidates")?;
    // Nothing enters: the model is the constant alone.
    fit(referee, &data, "linear", &json!({"method": "forward", "alphaEnter": 1e-9}), "forward selection where nothing enters")?;
    // Two factors with one combination never run: its interaction column is aliased.
    let shift = names(&["Day", "Day", "Day", "Day", "Night", "Night", "Night", "Night", "Day", "Night"]);
    let line = names(&["L1", "L2", "L3", "L1", "L1", "L2", "L1", "L2", "L2", "L1"]);
    let data = Data {
        y: some(&[10.0, 12.0, 9.0, 10.5, 11.0, 13.5, 11.2, 13.1, 12.4, 11.5]),
        continuous: vec![],
        categorical: vec![shift, line],
        weights: None,
    };
    fit(referee, &data, "interactions", &NONE, "an empty cell")?;
    // A level seen once fixes its own coefficient: that row has leverage 1.
    let groups = names(&["A", "A", "A", "B", "B", "B", "C"]);
    let data = Data { y: some(&[2.0, 2.4, 2.1, 3.9, 4.3, 4.0, 9.0]), continuous: vec![], categorical: vec![groups], weights: None };
    fit(referee, &data, "linear", &NONE, "leverage 1")?;
    // Weights with a 0, and missing cells.
    let data = Data {
        y: vec![Some(2.1), Some(3.0), None, Some(8.2), Some(9.9), Some(12.3), Some(13.8), Some(16.4)],
        continuous: vec![vec![Some(1.0), None, Some(3.0), Some(4.0), Some(5.0), Some(6.0), Some(7.0), Some(8.0)]],
        categorical: vec![],
        weights: Some(some(&[1.0, 2.0, 1.0, 0.0, 3.0, 1.0, 2.0, 1.0])),
    };
    fit(referee, &data, "quadratic", &NONE, "weights with a 0 and missing cells")?;
    // Values near 1e±200.
    let tiny: Vec<f64> = (0..12).map(|i| 1e-200 * (1.0 + f64::from(i))).collect();
    let other: Vec<f64> = (0..12).map(|i| 1e-200 * (f64::from((i * 5) % 7) + 0.5)).collect();
    let huge: Vec<f64> = (0..12).map(|i| 1e200 * (3.0 + 2.0 * f64::from(i) + f64::from((i * 3) % 4) * 0.1)).collect();
    let data = Data { y: some(&huge), continuous: vec![some(&tiny), some(&other)], categorical: vec![], weights: None };
    fit(referee, &data, "interactions", &NONE, "predictors near 1e-200, response near 1e200")?;
    let data = Data { y: some(&tiny), continuous: vec![some(&huge), some(&other)], categorical: vec![], weights: None };
    fit(referee, &data, "quadratic", &NONE, "a predictor near 1e200, response near 1e-200")?;
    Ok(())
}
