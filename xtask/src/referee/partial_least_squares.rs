//! Partial least squares (P11): the Show-code Python against the Rust engine, on the reference
//! cases, on seeded random worksheets (one to three responses, predictors that move together or
//! outnumber the rows, groups, missing cells, every way of leaving rows out, rows to predict), and
//! at the edges, where both must refuse.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::Column;
use statlab_report::scripts::analyses::analysis_run;

use super::{Difference, Referee, differences, none, numeric, reference, sheet, texts};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("partial least squares: the reference cases", references),
    ("partial least squares: 48 seeded random worksheets", random),
    ("partial least squares: the edges", edges),
];

const PLS: &str = "stat.regression.pls";

/// The differences past 12 significant digits. Both sides carry 30 digits or more, so what is left
/// is the rounding of a number near 0 against what it is a share of: a weight, loading, score or
/// standardized coefficient against 1, a raw coefficient against its response's and predictor's
/// spreads, a residual, a fit or a prediction against its response's; and the F test's tail, where F's own rounding grows.
fn beyond(python: &Value, rust: &Value) -> Vec<Difference> {
    const SHARES: [&str; 11] = [
        "weights",
        "loadings",
        "scores",
        "responseLoadings",
        "standardized",
        "standardizedResiduals",
        "importance",
        "rSquared",
        "rSquaredPred",
        "average",
        "xVariance",
    ];
    differences(python, rust, 12)
        .into_iter()
        .filter(|d| {
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            let parts: Vec<&str> = d.path.split('.').collect();
            let name = |part: &str| part.split('[').next().unwrap_or_default().to_owned();
            let place = |part: &str| part.split(['[', ']']).nth(1).and_then(|k| k.parse::<usize>().ok()).unwrap_or(0);
            let field = parts.last().map(|part| name(part)).unwrap_or_default();
            if field == "p" {
                return (a - b).abs() > 1e-12 * (1.0 - b.max(1e-308).ln()) * b;
            }
            if SHARES.contains(&field.as_str()) {
                return (a - b).abs() > 1e-13 * a.abs().max(1.0);
            }
            let own = parts.iter().find(|part| part.starts_with("responses[")).map(|part| &python["responses"][place(part)]);
            let in_units = ["coefficients", "constant", "residuals", "fits", "validated"].contains(&field.as_str());
            let Some(own) = own.filter(|_| in_units) else { return true };
            let sd = own["sd"].as_f64().unwrap_or(0.0);
            let unit = match field.as_str() {
                "coefficients" => {
                    let j = place(parts.last().unwrap_or(&""));
                    let standardized = own["standardized"][j].as_f64().unwrap_or(1.0);
                    if standardized == 0.0 { 0.0 } else { (b / standardized).abs() }
                }
                "constant" | "fits" | "validated" => own["mean"].as_f64().unwrap_or(0.0).abs().max(sd),
                _ => sd,
            };
            (a - b).abs() > 1e-13 * unit
        })
        .collect()
}

/// Whether both gave a result; an error if they disagree.
fn check(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    let Ok(run) = analysis_run(PLS, &worksheet, settings, DEFAULT_REGIONAL, &natural_compare) else { return Ok(false) };
    let (python, rust) = referee.both(PLS, &worksheet, settings).map_err(|error| format!("{label}: {error}"))?;
    match (python, rust) {
        (Ok(python), Ok(rust)) => {
            let value = json::parse(&rust.to_string()).map_err(|error| format!("{label}: {error}"))?;
            match json::get(Some(&run.finished_status(Some(&value))), "state") {
                Some(json::Js::String(state)) if state == "done" => {}
                _ => return Err(format!("{label}: the report could not read the engine's result")),
            }
            none(&beyond(&python, &rust), label).map(|()| true)
        }
        (Err(_), Err(_)) => Ok(false),
        (Err(error), Ok(_)) => Err(format!("{label}: only the Python refused: {error}")),
        (Ok(_), Err(error)) => Err(format!("{label}: only the engine refused: {error}")),
    }
}

/// The settings of a worksheet of responses, continuous predictors and categorical ones, in that
/// order.
fn settings(responses: usize, continuous: usize, categorical: usize) -> Value {
    let from = responses + continuous;
    json!({
        "responses": (0..responses).collect::<Vec<_>>(),
        "continuous": (responses..from).collect::<Vec<_>>(),
        "categorical": (from..from + categorical).collect::<Vec<_>>(),
        "components": null, "validation": "one", "size": 1, "groups": -1,
        "predict": true, "level": 0.95, "listed": true, "residuals": true,
    })
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("partial-least-squares.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let lists = |value: &Value| -> Vec<Vec<Option<f64>>> {
            value.as_array().into_iter().flatten().map(|own| own.as_array().into_iter().flatten().map(Value::as_f64).collect()).collect()
        };
        let (y, x) = (lists(&input["y"]), lists(&input["continuous"]));
        let more = lists(&input["predict"]["continuous"]);
        let new = more.first().map_or(0, Vec::len);
        let mut columns: Vec<Column> = y.iter().enumerate().map(|(k, own)| numeric(&format!("Y{k}"), own.clone())).collect();
        for (j, own) in x.iter().enumerate() {
            let extended = own.iter().copied().chain(more.get(j).into_iter().flatten().copied()).collect();
            columns.push(numeric(&format!("X{j}"), extended));
        }
        let factors = input["categorical"].as_array().cloned().unwrap_or_default();
        for (j, own) in factors.iter().enumerate() {
            let codes = [&own["codes"], &input["predict"]["categorical"][j]];
            let levels: Vec<Option<&str>> = codes
                .iter()
                .filter_map(|codes| codes.as_array())
                .flatten()
                .map(|code| own["levels"][code.as_u64()? as usize].as_str())
                .collect();
            columns.push(texts(&format!("G{j}"), &levels));
        }
        let mut own = settings(y.len(), x.len(), factors.len());
        let validation = &input["validation"];
        own["validation"] = validation["kind"].clone();
        if validation["size"].is_number() {
            own["size"] = validation["size"].clone();
        }
        if let Some(codes) = validation["codes"].as_array() {
            own["groups"] = json!(columns.len());
            columns.push(numeric("Held", codes.iter().map(Value::as_f64).collect()));
        }
        (own["components"], own["level"], own["predict"]) = (input["components"].clone(), input["confidence"].clone(), json!(new > 0));
        if !check(referee, columns, &own, label)? {
            return Err(format!("{label}: refused"));
        }
        checked += 1;
    }
    if checked < 18 { Err(format!("only {checked} reference cases")) } else { Ok(()) }
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut fitted = 0;
    for seed in 0..48usize {
        let mut random = create_random(8300 + seed as u32);
        let mut normal = move || {
            let (a, b) = (random.next(), random.next());
            (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
        };
        let n = 5 + (seed * 11 + 2) % 26;
        let (r, p, g) = (1 + seed % 3, 1 + (seed * 5) % 14, usize::from(seed % 4 == 1) + usize::from(seed % 8 == 5));
        let scale = [1.0, 1e-7, 1e6, 0.02][seed % 4];
        let shift = if seed % 6 == 5 { 1e9 } else { 0.0 };
        // As a gauge writes it: a few decimals of its own scale.
        let rounded = |v: f64, scale: f64| format!("{:.14e}", (v * 1000.0).round() / 1000.0 * scale + shift).parse::<f64>().unwrap_or(v);
        // Two or three things that really vary, and columns that each read some of them.
        let truth: Vec<[f64; 3]> = (0..n + 2).map(|_| [normal(), normal(), 0.4 * normal()]).collect();
        let mut columns = Vec::new();
        let mix: Vec<[f64; 3]> = (0..r + p).map(|_| [normal(), normal(), normal()]).collect();
        let noise = [0.05, 0.4, 1.5][seed % 3];
        for (k, own) in mix.iter().enumerate() {
            let rows = if k < r { n } else { n + 2 };
            let values = (0..rows)
                .map(|i| {
                    Some(rounded(
                        truth[i].iter().zip(own).map(|(t, w)| t * w).sum::<f64>() + noise * normal(),
                        if k < r { 1.0 } else { scale },
                    ))
                })
                .collect();
            columns.push(numeric(&format!("C{k}"), values));
        }
        if seed % 5 == 1 {
            columns[r].values[2] = None;
        }
        let names = ["A", "B", "C"];
        for j in 0..g {
            let own: Vec<Option<&str>> = (0..n + 2).map(|i| Some(names[(i * (j + 2) + seed) / 2 % (2 + j)])).collect();
            columns.push(texts(&format!("G{j}"), &own));
        }
        let mut own = settings(r, p, g);
        own["validation"] = json!(["one", "runs", "groups", "none", "one"][(seed / 2) % 5]);
        own["size"] = json!(1 + seed % (n / 2).max(1));
        own["components"] = json!([None, Some(3), Some(1), Some(20)][(seed / 3) % 4]);
        own["level"] = json!([0.8, 0.95, 0.99, 0.9999][seed % 4]);
        if own["validation"] == json!("groups") {
            own["groups"] = json!(columns.len());
            columns.push(numeric("Held", (0..n).map(|i| Some(((i * 7 + seed) % 4) as f64)).collect()));
        }
        fitted += usize::from(check(referee, columns, &own, &format!("seed {seed}"))?);
    }
    if fitted < 44 { Err(format!("only {fitted} of 48 fitted")) } else { Ok(()) }
}

fn edges(referee: &mut Referee) -> Result<()> {
    let y = [3.1, 4.4, 5.2, 7.9, 8.8, 11.3];
    let x = [1.0, 2.0, 2.5, 4.0, 5.0, 6.5];
    let z = [2.0, 1.0, 4.0, 3.0, 6.0, 5.0];
    let times = |own: &[f64], by: f64| own.iter().map(|v| v * by).collect::<Vec<f64>>();
    for (label, columns, change, expected) in [
        ("two predictors", vec![y.to_vec(), x.to_vec(), z.to_vec()], json!({}), true),
        ("the same predictor twice", vec![y.to_vec(), x.to_vec(), x.to_vec()], json!({}), true),
        ("a predictor and its mirror", vec![y.to_vec(), x.to_vec(), times(&x, -2.0)], json!({}), true),
        ("exactly on a line", vec![times(&x, 3.0), x.to_vec(), z.to_vec()], json!({ "validation": "none" }), true),
        ("exactly on a plane", vec![x.iter().zip(&z).map(|(a, b)| 2.0 * a - b).collect(), x.to_vec(), z.to_vec()], json!({}), true),
        ("a predictor with one value", vec![y.to_vec(), x.to_vec(), vec![4.0; 6]], json!({}), true),
        ("only predictors with one value", vec![y.to_vec(), vec![4.0; 6]], json!({}), false),
        ("a response with one value", vec![vec![0.3; 6], x.to_vec()], json!({}), false),
        ("two rows", vec![vec![1.0, 2.0], vec![1.0, 2.0]], json!({}), false),
        (
            "three rows, runs of one",
            vec![vec![1.0, 2.0, 4.0], vec![1.0, 3.0, 2.0], vec![5.0, 1.0, 2.0]],
            json!({ "validation": "runs" }),
            true,
        ),
        ("nothing shared", vec![vec![1.0, 2.0, 2.0, 1.0], vec![1.0, 2.0, 3.0, 4.0]], json!({}), false),
        ("one row alone holds the spread", vec![y.to_vec(), vec![1.0, 1.0, 1.0, 1.0, 1.0, 9.0], z.to_vec()], json!({}), true),
        ("values near 1e149", vec![times(&y, 1e148), times(&x, 1e148), times(&z, 1e-148)], json!({}), true),
        ("values too large", vec![times(&y, 1e200), x.to_vec()], json!({}), false),
        ("values too small", vec![y.to_vec(), times(&x, 1e-200)], json!({}), false),
        ("a billion off", vec![y.to_vec(), x.iter().map(|v| v + 1e9).collect(), z.to_vec()], json!({}), true),
        ("runs longer than half", vec![y.to_vec(), x.to_vec()], json!({ "validation": "runs", "size": 4 }), false),
    ] {
        let mut own = settings(1, columns.len() - 1, 0);
        for (key, value) in change.as_object().into_iter().flatten() {
            own[key] = value.clone();
        }
        let sheet: Vec<Column> =
            columns.iter().enumerate().map(|(k, own)| numeric(&format!("C{k}"), own.iter().copied().map(Some).collect())).collect();
        if check(referee, sheet, &own, label)? != expected {
            return Err(format!("{label}: expected {}", if expected { "a result" } else { "a refusal" }));
        }
    }
    Ok(())
}
