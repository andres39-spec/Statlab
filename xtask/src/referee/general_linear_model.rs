//! General linear model: the Show-code Python, which solves least squares exactly in fractions and
//! takes the studentized range from SciPy, against the Rust engine's double-double QR and its own
//! studentized range, on the reference cases whose terms are one of the dialog's models, seeded
//! random designs (one to three factors of two to four levels, with or without a covariate, every
//! model, unbalanced, with missing cells and rows to predict) and the edges: an empty cell, a level
//! seen once, a flat response, cells with no scatter, numbers as levels and values near 1e±200.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;
use statlab_report::scripts::fit_regression::glm_terms;

use super::{Referee, Verdict, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("general linear model: the reference cases", references),
    ("general linear model: 40 seeded random designs", random),
    ("general linear model: an empty cell, a lone level, no scatter, far values", edges),
];

const COMMAND: &str = "stat.anova.glm";

/// One data set: the response, the covariates and the factors (each row's level by name).
struct Data {
    y: Vec<Option<f64>>,
    covariates: Vec<Vec<Option<f64>>>,
    factors: Vec<Vec<Option<String>>>,
}

/// Values in the response's units: a fit, a residual, a mean, a difference or an interval's end,
/// which cancel toward 0 where the rows lie close to the model or the bounds straddle 0.
fn in_response_units(path: &str) -> bool {
    ["fit", "residual", "lower", "upper", "piLower", "piUpper", "mean", "diff"].iter().any(|key| path.ends_with(&format!(".{key}")))
        || path.contains(".fits[")
        || path.contains(".residuals[")
}

/// Whether both engines gave a result; an error if they disagree beyond what exact fractions
/// against double-double, and SciPy's studentized range against the engine's, allow.
fn fit(referee: &mut Referee, data: &Data, model: &str, level: f64, label: &str) -> Result<bool> {
    let scale = data.y.iter().flatten().fold(0.0f64, |most, v| most.max(v.abs()));
    let mut columns: Vec<Column> = vec![numeric("Y", data.y.clone())];
    let covariates: Vec<usize> = (0..data.covariates.len()).map(|i| 1 + i).collect();
    columns.extend(data.covariates.iter().enumerate().map(|(i, values)| numeric(&format!("X{}", i + 1), values.clone())));
    let factors: Vec<usize> = (0..data.factors.len()).map(|i| columns.len() + i).collect();
    columns.extend(data.factors.iter().enumerate().map(|(i, values)| text(&format!("F{}", i + 1), values.clone())));
    let settings = json!({
        "response": 0,
        "factors": factors,
        "covariates": covariates,
        "model": model,
        "means": true,
        "comparisons": true,
        "level": level,
        "residuals": true,
        "predict": true,
    });
    let worksheet = sheet(columns);
    match referee.verdict(COMMAND, &worksheet, &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let (python, _) = referee.compare(COMMAND, &worksheet, &settings).map_err(|error| format!("{label}: {error}"))?;
            let found: Vec<_> = super::anova::scipy_slack(&python, found)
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
fn model_of(terms: &Value, covariates: usize, factors: usize) -> Option<&'static str> {
    let terms: Vec<Vec<usize>> = serde_json::from_value(terms.clone()).ok()?;
    ["main", "twoWay", "full"].into_iter().find(|model| glm_terms(model, covariates, factors).as_ref() == Some(&terms))
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("general-linear-model.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let covariates: Vec<Vec<Option<f64>>> = input["continuous"].as_array().into_iter().flatten().map(floats).collect();
        let factors: Vec<Vec<Option<String>>> = input["categorical"]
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
        let Some(model) = model_of(&input["terms"], covariates.len(), factors.len()) else { continue };
        let data = Data { y: floats(&input["y"]), covariates, factors };
        if !fit(referee, &data, model, input["level"].as_f64().unwrap_or(0.95), label)? {
            return Err(format!("{label}: both engines refused it"));
        }
        checked += 1;
    }
    if checked < 9 {
        return Err(format!("only {checked} reference cases have a dialog's model"));
    }
    Ok(())
}

/// A normal draw from the sum of 12 uniforms.
fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261222);
    const NAMES: [&str; 4] = ["Alpha", "Beta", "Gamma", "Delta"];
    for k in 0..40 {
        let model = ["main", "twoWay", "full"][k % 3];
        let g = 1 + (random.next() * 3.0).floor() as usize;
        let c = usize::from(k % 4 == 1);
        let levels: Vec<usize> = (0..g).map(|_| 2 + (random.next() * 3.0).floor() as usize).collect();
        let cells: usize = levels.iter().product();
        let replicates = 2 + (random.next() * 3.0).floor() as usize;
        let decimals = [0, 1, 2, 3][(random.next() * 4.0).floor() as usize];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let effects: Vec<Vec<f64>> = levels.iter().map(|&l| (0..l).map(|_| (random.next() - 0.5) * 8.0).collect()).collect();
        let noise = [0.05, 0.7, 3.0][(random.next() * 3.0).floor() as usize];
        let start = [0.0, 100.0, 1e4][k % 3];
        let mut data = Data { y: Vec::new(), covariates: vec![Vec::new(); c], factors: vec![Vec::new(); g] };
        for cell in 0..cells {
            let mut index = cell;
            let groups: Vec<usize> = levels
                .iter()
                .map(|&l| {
                    let level = index % l;
                    index /= l;
                    level
                })
                .collect();
            // Unbalanced: some cells get a run more or fewer, none fewer than one.
            let runs = (replicates as i64 + [0, 0, 1, -1][(random.next() * 4.0).floor() as usize]).max(1) as usize;
            for _ in 0..runs {
                let x = (random.next() * 10.0 * 100.0).round() / 100.0;
                let mut truth = start + 1.5 * x * c as f64;
                for (j, &group) in groups.iter().enumerate() {
                    truth += effects[j][group];
                }
                if g > 1 && groups[0] == 1 && groups[1] == 0 {
                    truth += 2.0;
                }
                data.y.push(Some(round(truth + noise * normal(&mut random))));
                for column in &mut data.covariates {
                    column.push(Some(x));
                }
                for (j, &group) in groups.iter().enumerate() {
                    data.factors[j].push(Some(NAMES[group].to_owned()));
                }
            }
        }
        if k % 7 == 3 {
            data.y[2] = None;
            data.factors[0][5] = None;
        }
        // Rows to predict: every predictor but no response.
        for i in 0..k % 3 {
            data.y.push(None);
            for column in &mut data.covariates {
                column.push(Some(5.5 + i as f64));
            }
            for (j, column) in data.factors.iter_mut().enumerate() {
                column.push(Some(NAMES[(i + j) % levels[j]].to_owned()));
            }
        }
        let level = [0.95, 0.9, 0.99, 0.8][k % 4];
        let label = format!("random design {k} ({model}, {g} factors {levels:?}, {c} covariate)");
        if !fit(referee, &data, model, level, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let names = |values: &[&str]| values.iter().map(|&v| Some(v.to_owned())).collect::<Vec<_>>();
    // Two factors with one combination never run: the means are not estimable.
    let shift = names(&["Day", "Day", "Day", "Day", "Night", "Night", "Night", "Night", "Day", "Night"]);
    let line = names(&["L1", "L2", "L3", "L1", "L1", "L2", "L1", "L2", "L2", "L1"]);
    let y = some(&[10.0, 12.0, 9.0, 10.5, 11.0, 13.5, 11.2, 13.1, 12.4, 11.5]);
    let data = Data { y: y.clone(), covariates: vec![], factors: vec![shift.clone(), line.clone()] };
    fit(referee, &data, "full", 0.95, "an empty cell")?;
    let data = Data { y, covariates: vec![], factors: vec![shift, line] };
    fit(referee, &data, "main", 0.95, "an empty cell, main effects")?;
    // A level seen once fixes its own mean: that row has leverage 1.
    let groups = names(&["A", "A", "A", "B", "B", "B", "C"]);
    let data = Data { y: some(&[2.0, 2.4, 2.1, 3.9, 4.3, 4.0, 9.0]), covariates: vec![], factors: vec![groups.clone()] };
    fit(referee, &data, "main", 0.95, "a level seen once")?;
    // A response that never changes, and cells with no scatter.
    let data = Data { y: some(&[5.0; 7]), covariates: vec![], factors: vec![groups.clone()] };
    fit(referee, &data, "main", 0.95, "a flat response")?;
    let data = Data { y: some(&[2.0, 2.0, 2.0, 4.0, 4.0, 4.0, 9.0]), covariates: vec![], factors: vec![groups] };
    fit(referee, &data, "main", 0.95, "cells with no scatter")?;
    // Numbers as levels, in their natural order, with a covariate.
    let temperature = names(&["150", "150", "150", "175", "175", "175", "200", "200", "200", "150", "175", "200"]);
    let x = some(&[1.2, 2.3, 3.1, 1.8, 2.9, 3.3, 1.1, 2.2, 3.4, 2.0, 2.4, 2.8]);
    let y = some(&[20.1, 22.3, 23.8, 24.0, 26.2, 26.9, 25.2, 27.6, 30.3, 22.0, 25.1, 27.9]);
    let data = Data { y, covariates: vec![x], factors: vec![temperature] };
    fit(referee, &data, "main", 0.9, "numbers as levels with a covariate")?;
    // Values near 1e±200.
    let a = names(&["p", "p", "p", "q", "q", "q", "r", "r", "r", "s", "s", "s"]);
    let b = names(&["u", "v", "w", "u", "v", "w", "u", "v", "w", "u", "v", "w"]);
    let huge: Vec<f64> = (0..12).map(|i| 1e200 * (3.0 + f64::from((i * 5) % 7) * 0.13 + f64::from(i / 3))).collect();
    let tiny: Vec<f64> = huge.iter().map(|v| v * 1e-200 * 1e-200).collect();
    let data = Data { y: some(&huge), covariates: vec![], factors: vec![a.clone(), b.clone()] };
    fit(referee, &data, "main", 0.95, "a response near 1e200")?;
    let data = Data { y: some(&tiny), covariates: vec![], factors: vec![a, b] };
    fit(referee, &data, "main", 0.95, "a response near 1e-200")?;
    Ok(())
}
