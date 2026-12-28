//! The response optimizer: the Show-code Python, which fits each response by least squares in
//! exact fractions and repeats the engine's search (a grid, Nelder and Mead's simplex, Newton's
//! method on the optimality conditions), against the Rust engine, on the reference cases whose
//! terms are one of the dialog's models, seeded random data (one to three continuous predictors,
//! none or one categorical, one to three responses with every goal) and the edges: no setting that
//! meets every goal, every goal met, a response exactly on its model and no continuous predictor.
//!
//! Where the solution is the one best point (`unique`), both solve its conditions exactly, so the
//! settings, fits and intervals are held to 1e-9 of their scale; where it is not (a ridge, or the
//! mean of the desirabilities when no setting meets every goal), the simplex's path may part by a
//! rounding between the exact fits and the double-double ones, so only the composite score is
//! compared, to 1e-9.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;
use statlab_report::scripts::fit_regression::model_terms;

use super::{Referee, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("response optimizer: the reference cases", references),
    ("response optimizer: 30 seeded random data sets", random),
    ("response optimizer: no goal reachable, every goal met, an exact model, groups alone, a narrow band, two best points", edges),
];

const COMMAND: &str = "stat.regression.optimizer";

/// One response's goal: its values, the goal and its limits, weight and importance.
struct Goal {
    y: Vec<Option<f64>>,
    goal: &'static str,
    lower: Option<f64>,
    target: f64,
    upper: Option<f64>,
    weight: f64,
    importance: f64,
}

/// One data set: the responses with their goals, the continuous predictors and the categorical
/// ones (each row's level by name).
struct Data {
    goals: Vec<Goal>,
    continuous: Vec<Vec<Option<f64>>>,
    categorical: Vec<Vec<Option<String>>>,
}

/// The paths compared when the solution is not the one best point: the composite score, whether
/// every goal is met and whether the point is the one best.
fn kept_when_not_unique(path: &str) -> bool {
    matches!(path, "result.composite" | "result.met" | "result.unique" | "error")
}

/// Whether both engines gave a result; an error if they disagree beyond what the search allows.
fn optimize(referee: &mut Referee, data: &Data, model: &str, level: f64, label: &str) -> Result<bool> {
    let mut columns: Vec<Column> = Vec::new();
    for (i, goal) in data.goals.iter().enumerate() {
        columns.push(numeric(&format!("Y{}", i + 1), goal.y.clone()));
    }
    let continuous: Vec<usize> = (0..data.continuous.len()).map(|j| columns.len() + j).collect();
    columns.extend(data.continuous.iter().enumerate().map(|(j, values)| numeric(&format!("X{}", j + 1), values.clone())));
    let categorical: Vec<usize> = (0..data.categorical.len()).map(|j| columns.len() + j).collect();
    columns.extend(data.categorical.iter().enumerate().map(|(j, values)| text(&format!("G{}", j + 1), values.clone())));
    let responses: Vec<Value> = data
        .goals
        .iter()
        .enumerate()
        .map(|(i, goal)| {
            json!({
                "response": i,
                "goal": goal.goal,
                "lower": goal.lower,
                "target": goal.target,
                "upper": goal.upper,
                "weight": goal.weight,
                "importance": goal.importance,
            })
        })
        .collect();
    let settings = json!({
        "responses": responses,
        "continuous": continuous,
        "categorical": categorical,
        "model": model,
        "level": level,
    });
    let scale = data.goals.iter().flat_map(|goal| goal.y.iter().flatten()).fold(1.0f64, |most, v| most.max(v.abs()));
    let range = data.continuous.iter().flatten().flatten().fold(1.0f64, |most, v| most.max(v.abs()));
    let (python, rust) = referee.both(COMMAND, &sheet(columns), &settings).map_err(|error| format!("{label}: {error}"))?;
    let (python, rust) = match (python, rust) {
        (Err(_), Err(_)) => return Ok(false),
        (Err(error), Ok(_)) => return Err(format!("{label}: only the Python refused it: {error}")),
        (Ok(_), Err(error)) => return Err(format!("{label}: only the Rust refused it: {error}")),
        (Ok(python), Ok(rust)) => (python, rust),
    };
    let unique = python["unique"] == json!(true) && rust["unique"] == json!(true);
    let found: Vec<_> = super::differences(&python, &rust, 12)
        .into_iter()
        .filter(|d| {
            if !unique && !kept_when_not_unique(&d.path) {
                return false;
            }
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            // The optimum comes from Newton's method on fits whose last digits part, and the
            // curves' and levels' fits from those settings.
            let floor = if d.path.starts_with("result.settings") || (d.path.starts_with("result.curves") && d.path.contains(".xs")) {
                1e-9 * range
            } else if d.path.contains("desirabilit") || d.path.contains("composite") {
                1e-9
            } else {
                1e-9 * scale
            };
            !super::within(a, b, floor)
        })
        .collect();
    none(&found, label).map(|()| true)
}

fn floats(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|values| values.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

/// The model whose terms these are, if they are one of the dialog's.
fn model_of(terms: &Value, continuous: usize, categorical: usize) -> Option<&'static str> {
    let terms: Vec<Vec<usize>> = serde_json::from_value(terms.clone()).ok()?;
    ["linear", "interactions", "quadratic"].into_iter().find(|model| model_terms(model, continuous, categorical).as_ref() == Some(&terms))
}

fn goal_word(goal: &str) -> &'static str {
    match goal {
        "minimize" => "minimize",
        "target" => "target",
        _ => "maximize",
    }
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("response-optimizer.json")?;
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
        let goals = input["responses"]
            .as_array()
            .ok_or("no responses")?
            .iter()
            .map(|r| Goal {
                y: floats(&r["y"]),
                goal: goal_word(r["goal"].as_str().unwrap_or_default()),
                lower: r["lower"].as_f64(),
                target: r["target"].as_f64().unwrap_or(f64::NAN),
                upper: r["upper"].as_f64(),
                weight: r["weight"].as_f64().unwrap_or(1.0),
                importance: r["importance"].as_f64().unwrap_or(1.0),
            })
            .collect();
        let level = input["level"].as_f64().unwrap_or(0.95);
        let data = Data { goals, continuous, categorical };
        if !optimize(referee, &data, model, level, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
        checked += 1;
    }
    if checked < 8 {
        return Err(format!("only {checked} reference cases have a dialog's model"));
    }
    Ok(())
}

const LEVELS: [&str; 3] = ["A", "B", "C"];

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261227);
    let models = ["linear", "interactions", "quadratic"];
    for k in 0..30 {
        let c = 1 + k % 3;
        let g = usize::from(k % 4 == 1 || k % 4 == 2);
        let r = 1 + (k / 3) % 3;
        let model = models[if c == 1 && k % 3 == 1 { 2 } else { k % 3 }];
        let n = 14 + c * 6 + g * 6 + (random.next() * 6.0) as usize;
        let continuous: Vec<Vec<Option<f64>>> = (0..c)
            .map(|j| {
                let base = [20.0, 150.0, 0.5][j];
                let width = [10.0, 40.0, 0.4][j];
                (0..n).map(|_| Some(base + (random.next() * width * 1e3).round() / 1e3)).collect()
            })
            .collect();
        let categorical: Vec<Vec<Option<String>>> =
            (0..g).map(|_| (0..n).map(|i| Some(LEVELS[(i + (random.next() * 3.0) as usize) % 3].to_owned())).collect()).collect();
        let goals: Vec<Goal> = (0..r)
            .map(|i| {
                // A curved response, so the best setting is often inside the range.
                let a = [1.0, -0.6, 0.3][i];
                let y: Vec<Option<f64>> = (0..n)
                    .map(|row| {
                        let mut v = 50.0 + 5.0 * i as f64;
                        for (j, column) in continuous.iter().enumerate() {
                            let base = [20.0, 150.0, 0.5][j];
                            let width = [10.0, 40.0, 0.4][j];
                            let u = 2.0 * (column[row].unwrap_or(base) - base) / width - 1.0;
                            v += a * (3.0 * u - 2.5 * u * u) * (j + 1) as f64;
                        }
                        if let Some(column) = categorical.first() {
                            v += match column[row].as_deref() {
                                Some("B") => 1.5 * a,
                                Some("C") => -0.8,
                                _ => 0.0,
                            };
                        }
                        Some(((v + random.next() * 1.2 - 0.6) * 1e3).round() / 1e3)
                    })
                    .collect();
                let values: Vec<f64> = y.iter().flatten().copied().collect();
                let low = values.iter().copied().fold(f64::INFINITY, f64::min);
                let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let spread = high - low;
                let (goal, lower, target, upper) = match (k + i) % 3 {
                    0 => ("maximize", Some(low + 0.2 * spread), high + 0.1 * spread * (k % 2) as f64, None),
                    1 => ("minimize", None, low - 0.1 * spread * (k % 2) as f64, Some(high - 0.2 * spread)),
                    _ => ("target", Some(low + 0.1 * spread), low + 0.5 * spread, Some(high - 0.1 * spread)),
                };
                Goal { y, goal, lower, target, upper, weight: [1.0, 2.0, 0.5][(k + 2 * i) % 3], importance: [1.0, 1.0, 3.0][(k + i) % 3] }
            })
            .collect();
        let level = [0.95, 0.9, 0.99][k % 3];
        let label = format!("random optimizer {k} ({model}, {c} continuous, {g} categorical, {r} responses)");
        let data = Data { goals, continuous, categorical };
        if !optimize(referee, &data, model, level, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let x1 = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
    let y1 = [3.1, 5.0, 6.2, 7.1, 7.4, 7.3, 6.8, 6.1, 4.9, 3.2];
    let y2 = [9.8, 9.1, 8.3, 7.2, 6.4, 5.1, 4.4, 3.2, 2.5, 1.4];
    let goal = |y: &[f64], goal, lower, target, upper| Goal { y: some(y), goal, lower, target, upper, weight: 1.0, importance: 1.0 };
    // No setting reaches either lower limit: the mean of the desirabilities is maximized instead.
    let data = Data {
        goals: vec![goal(&y1, "maximize", Some(20.0), 30.0, None), goal(&y2, "maximize", Some(20.0), 30.0, None)],
        continuous: vec![some(&x1)],
        categorical: vec![],
    };
    optimize(referee, &data, "quadratic", 0.95, "no goal reachable")?;
    // Every goal is met in full over a stretch of settings: a ridge, not one best point.
    let data = Data { goals: vec![goal(&y1, "maximize", Some(2.0), 4.0, None)], continuous: vec![some(&x1)], categorical: vec![] };
    optimize(referee, &data, "quadratic", 0.95, "every goal met")?;
    // A response exactly on its model: S is 0, and the intervals have no width.
    let exact: Vec<f64> = x1.iter().map(|x| 2.0 + 1.5 * x - 0.125 * x * x).collect();
    let data = Data { goals: vec![goal(&exact, "target", Some(4.0), 6.0, Some(8.0))], continuous: vec![some(&x1)], categorical: vec![] };
    optimize(referee, &data, "quadratic", 0.95, "an exact model")?;
    // Groups alone: the best level, with no continuous setting to search.
    let groups: Vec<Option<String>> = (0..10).map(|i| Some(LEVELS[i % 3].to_owned())).collect();
    let data = Data { goals: vec![goal(&y1, "maximize", Some(4.0), 7.0, None)], continuous: vec![], categorical: vec![groups] };
    optimize(referee, &data, "linear", 0.9, "groups alone")?;
    // A target band narrower than the grid's step on a steep response: no grid point meets it,
    // and the search finds the settings that do by climbing the smallest margin.
    let tenths: Vec<f64> = (0..=10).map(|i| i as f64 / 10.0).collect();
    let steep: Vec<f64> = tenths.iter().enumerate().map(|(i, x)| 100.0 * x + [0.3, -0.2, 0.1, -0.4, 0.2][i % 5]).collect();
    let data =
        Data { goals: vec![goal(&steep, "target", Some(50.32), 50.37, Some(50.42))], continuous: vec![some(&tenths)], categorical: vec![] };
    if !optimize(referee, &data, "linear", 0.95, "a narrow band")? {
        return Err("a narrow band: refused".to_owned());
    }
    // y = x² aimed at 0.25: met in full at x = −0.5 and at x = 0.5, so not one best point.
    let wide: Vec<f64> = (0..=20).map(|i| -1.0 + i as f64 / 10.0).collect();
    let square: Vec<f64> = wide.iter().map(|x| x * x).collect();
    let data =
        Data { goals: vec![goal(&square, "target", Some(0.0), 0.25, Some(1.0))], continuous: vec![some(&wide)], categorical: vec![] };
    optimize(referee, &data, "quadratic", 0.95, "two best points")?;
    // Too few rows for the quadratic in two predictors: both refuse.
    let data = Data {
        goals: vec![goal(&y1[..5], "maximize", Some(4.0), 7.0, None)],
        continuous: vec![some(&x1[..5]), some(&y2[..5])],
        categorical: vec![],
    };
    if optimize(referee, &data, "quadratic", 0.95, "too few rows")? {
        return Err("too few rows: a quadratic in two predictors from five rows was not refused".to_owned());
    }
    Ok(())
}
