//! Gradient boosting (P12): the Show-code Python, which grows the same trees in NumPy, against the
//! Rust engine, on the reference cases, seeded random worksheets and the edges.
//!
//! Written tolerances, each with its reason:
//! - A fit, a mean fit or a loss in the response's units is a sum of hundreds of leaves about the
//!   response's mean, so one near 0 is what is left when they cancel: it is held to 10⁻¹² of the
//!   response's spread (its standard deviation).
//! - A chance, a log loss, an area, R² and a pair's share are shares or logarithms of them, held to
//!   10⁻¹² absolutely; a relative importance, a percentage, to 10⁻¹⁰.
//! - A ratio of a mean fall in loss to its standard error is held to 10⁻⁹, since both are what is
//!   left when two losses that agree in most of their digits are subtracted; so is its p-value.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::Column;
use statlab_report::scripts::analyses::analysis_run;

use super::{Difference, Referee, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("gradient_boosting: the reference cases", references),
    ("gradient_boosting: 48 seeded random worksheets", random),
    ("gradient_boosting: the edges", edges),
];

const COMMAND: &str = "stat.predictive.gradient-boosting";

fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn whole(random: &mut impl Random, below: usize) -> usize {
    (random.next() * below as f64).floor() as usize
}

/// The settings with a change to them: the response first, then the continuous predictors, the
/// categorical ones and the groups.
fn settings(continuous: usize, categorical: usize, grouped: bool, change: &Value) -> Value {
    let mut settings = json!({
        "response": 0, "classes": false, "event": null, "continuous": (1..=continuous).collect::<Vec<_>>(),
        "categorical": (continuous + 1..=continuous + categorical).collect::<Vec<_>>(),
        "groups": if grouped { json!(continuous + categorical + 1) } else { json!(-1) }, "trees": 40, "rate": 0.1, "limit": "depth", "size": 3,
        "minLeaf": 5, "sample": 0.5, "tries": null, "choose": true, "validation": "auto", "folds": 5, "share": 0.3, "prior": "data", "seed": 1,
    });
    for (key, value) in change.as_object().into_iter().flatten() {
        settings[key] = value.clone();
    }
    settings
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

/// How far apart the two may be at a place, besides 12 significant digits.
fn allowed(path: &str, spread: Option<f64>) -> f64 {
    let share = [".r2", ".share", ".area", ".wrong"].iter().any(|end| path.ends_with(end));
    if path.ends_with(".ratio") || path.ends_with(".p") {
        1e-9
    } else if path.ends_with(".relative") {
        1e-10
    } else if share || path.contains(".roc") {
        1e-12
    } else if [".at[", ".of[", ".rows["].iter().any(|key| path.contains(key)) {
        0.0
    } else {
        // Units of the response, or chances and log losses.
        1e-12 * spread.unwrap_or(1.0)
    }
}

/// Both engines on one worksheet; whether they analyzed it, rather than both refusing it in the
/// same words.
fn check(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    let natural = statlab_data::collate::natural_compare;
    let run = analysis_run(COMMAND, &worksheet, settings, DEFAULT_REGIONAL, &natural).map_err(|error| format!("{label}: {error}"))?;
    let (python, rust) = referee.both(COMMAND, &worksheet, settings).map_err(|error| format!("{label}: {error}"))?;
    let (python, rust) = match (python, rust) {
        (Err(python), Err(rust)) => {
            return if python.ends_with(&rust) {
                Ok(false)
            } else {
                Err(format!("{label}: the Python refused it with “{python}”, the Rust with “{rust}”"))
            };
        }
        (Err(error), Ok(_)) => return Err(format!("{label}: only the Python refused it: {error}")),
        (Ok(_), Err(error)) => return Err(format!("{label}: only the Rust refused it: {error}")),
        (Ok(python), Ok(rust)) => (python, rust),
    };
    let spread = run.input["response"]["values"].as_array().map(|values| {
        let known: Vec<f64> = values.iter().filter_map(Value::as_f64).collect();
        let largest = known.iter().map(|v| v.abs()).fold(0.0, f64::max);
        let mean = known.iter().map(|v| v / known.len() as f64).sum::<f64>();
        (known.iter().map(|v| ((v - mean) / largest).powi(2)).sum::<f64>() / known.len() as f64).sqrt() * largest
    });
    let found: Vec<Difference> = super::differences(&python, &rust, 12)
        .into_iter()
        .filter(|d| {
            let (a, b) = (f(&d.python), f(&d.rust));
            a.is_nan() || b.is_nan() || !super::within(a, b, allowed(&d.path, spread))
        })
        .collect();
    none(&found, label)?;
    super::check(run.read(Some(&json::from_serde(&rust))).is_some(), || format!("{label}: the reader refused the result"))?;
    Ok(true)
}

fn label_of(code: u64) -> String {
    format!("L{:02}", code + 1)
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("gradient-boosting.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let coded = |codes: &Value, name: &str| {
            text(name, codes.as_array().into_iter().flatten().map(|code| code.as_u64().map(label_of)).collect())
        };
        let response = &case["response"];
        let mut columns = vec![if response["codes"].is_array() {
            coded(&response["codes"], "Response")
        } else {
            numeric("Response", super::values_of(&response["values"]))
        }];
        let predictors = case["predictors"].as_array().ok_or("no predictors")?;
        let (names, numbers): (Vec<&Value>, Vec<&Value>) = predictors.iter().partition(|p| p["codes"].is_array());
        columns.extend(numbers.iter().enumerate().map(|(i, p)| numeric(&format!("X{}", i + 1), super::values_of(&p["values"]))));
        columns.extend(names.iter().enumerate().map(|(i, p)| coded(&p["codes"], &format!("G{}", i + 1))));
        let grouped = case["groups"].is_array();
        if grouped {
            columns.push(coded(&case["groups"], "Batch"));
        }
        let mut change = json!({ "share": case["held"] });
        for key in ["trees", "rate", "limit", "size", "minLeaf", "sample", "tries", "choose", "validation", "folds", "prior", "seed"] {
            change[key] = case[key].clone();
        }
        if change["folds"].is_null() {
            change["folds"] = json!(5);
        }
        if !check(referee, columns, &settings(numbers.len(), names.len(), grouped, &change), label)? {
            return Err(format!("{label}: refused"));
        }
        checked += 1;
    }
    super::check(checked >= 21, || format!("only {checked} reference cases were checked"))
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20270112);
    let mut fitted = 0;
    for k in 0..48 {
        let n = 24 + whole(&mut random, 70);
        let (p, q) = (1 + whole(&mut random, 4), whole(&mut random, 3));
        let kinds = [0, 0, 2, 3, 0, 4][k % 6];
        let unit = [1.0, 0.001, 250.0, 1e6][k % 4];
        let mut x: Vec<Vec<Option<f64>>> = Vec::new();
        for j in 0..p {
            let steps = [0.0, 1.0, 4.0][(k + j) % 3];
            let column = (0..n).map(|_| {
                let v = 3.0 * random.next();
                let v = if steps > 0.0 { (v * steps).round() / steps } else { (v * 1000.0).round() / 1000.0 };
                (random.next() > [0.0, 0.0, 0.15][k % 3]).then_some(v)
            });
            x.push(column.collect());
        }
        let g: Vec<Vec<Option<String>>> = (0..q)
            .map(|j| {
                let levels = 2 + whole(&mut random, 5 + j);
                (0..n).map(|_| (random.next() > 0.05).then(|| label_of(whole(&mut random, levels) as u64))).collect()
            })
            .collect();
        let score: Vec<f64> = (0..n)
            .map(|i| {
                let a = x[0][i].unwrap_or(1.0);
                let b = x[p - 1][i].unwrap_or(2.0);
                let c = g.first().and_then(|g| g[i].as_ref()).map_or(0.0, |level| if level.ends_with('2') { 1.5 } else { 0.0 });
                2.0 * (a - 1.5) + if a > 1.5 { b } else { -b } + c + 0.6 * normal(&mut random)
            })
            .collect();
        let open = whole(&mut random, 5);
        let response = if kinds == 0 {
            numeric("Response", score.iter().enumerate().map(|(i, &s)| (i >= open).then(|| (s * unit * 100.0).round() / 100.0)).collect())
        } else {
            let place = |s: f64| {
                if kinds == 2 { u64::from(s > 0.8) } else { ((s + 4.0) / 8.0 * kinds as f64).clamp(0.0, kinds as f64 - 1.0) as u64 }
            };
            text("Response", score.iter().enumerate().map(|(i, &s)| (i >= open).then(|| label_of(place(s)))).collect())
        };
        let grouped = k % 8 == 5;
        let batches: Vec<Option<String>> = (0..n).map(|i| Some(label_of((i / 3) as u64))).collect();
        let leaves = k % 5 == 3;
        let choose = k % 7 != 6;
        let validation = match k % 9 {
            4 => "held",
            6 if !choose => "none",
            7 => "folds",
            _ => "auto",
        };
        let change = json!({
            "trees": 10 + whole(&mut random, 40), "rate": ([0.1, 0.05, 0.3, 1.0][k % 4]), "limit": if leaves { "leaves" } else { "depth" },
            "size": if leaves { 2 + whole(&mut random, 7) } else { 1 + whole(&mut random, 4) }, "minLeaf": 1 + whole(&mut random, 6),
            "sample": ([0.5, 1.0, 0.8][k % 3]), "tries": (k % 4 == 1).then(|| 1 + whole(&mut random, p + q)), "choose": choose,
            "validation": validation, "folds": 3 + k % 4, "share": 0.2 + 0.1 * (k % 3) as f64,
            "prior": if kinds > 0 && k % 5 == 2 { "equal" } else { "data" }, "seed": k * 7919,
        });
        let mut columns = vec![response];
        columns.extend(x.into_iter().enumerate().map(|(i, values)| numeric(&format!("X{}", i + 1), values)));
        columns.extend(g.into_iter().enumerate().map(|(i, values)| text(&format!("G{}", i + 1), values)));
        if grouped {
            columns.push(text("Batch", batches));
        }
        let label = format!("random boosting {k} ({n} rows, {p} numbers, {q} categories, {kinds} classes, {change})");
        fitted += usize::from(check(referee, columns, &settings(p, q, grouped, &change), &label)?);
    }
    super::check(fitted >= 42, || format!("only {fitted} random worksheets were fitted"))
}

fn edges(referee: &mut Referee) -> Result<()> {
    let n = 30;
    let x: Vec<f64> = (0..n).map(|i| f64::from(i % 10)).collect();
    let y: Vec<f64> = (0..n).map(|i| f64::from((i * 7) % 13) / 4.0 + f64::from(u8::from(i % 10 > 4)) * 5.0).collect();
    let column = |name: &str, values: &[f64], by: &dyn Fn(f64) -> f64| numeric(name, values.iter().map(|&v| Some(by(v))).collect());
    let same = |v: f64| v;
    let plain = settings(1, 0, false, &json!({}));
    let mut run = |columns: Vec<Column>, settings: &Value, label: &str, fits: bool| -> Result<()> {
        let fitted = check(referee, columns, settings, label)?;
        super::check(fitted == fits, || format!("{label}: {}", if fitted { "not refused" } else { "refused" }))
    };
    run(vec![column("Y", &y, &same), column("X", &x, &same)], &plain, "one predictor", true)?;
    run(vec![column("Y", &y, &|v| 1e9 + v), column("X", &x, &|v| 1e9 - v)], &plain, "a billion off", true)?;
    run(vec![column("Y", &y, &|v| 1e150 * v), column("X", &x, &|v| 1e-150 * v)], &plain, "near 1e150 on 1e-150", true)?;
    run(vec![column("Y", &y, &|v| 1e-150 * v), column("X", &x, &|v| -1e150 * v)], &plain, "near 1e-150 on 1e150", true)?;
    // The fewest rows, a leaf larger than the rows drawn, one tree, a stump, and the largest step.
    let few = |values: &[f64]| values[..10].to_vec();
    run(
        vec![column("Y", &few(&y), &same), column("X", &few(&x), &same)],
        &settings(1, 0, false, &json!({ "minLeaf": 1 })),
        "ten rows",
        true,
    )?;
    run(vec![column("Y", &few(&y), &same), column("X", &few(&x), &same)], &plain, "leaves larger than the rows allow", true)?;
    run(vec![column("Y", &few(&y)[1..], &same), column("X", &few(&x)[1..], &same)], &plain, "nine rows", false)?;
    let stump = json!({ "trees": 1, "rate": 1, "size": 1, "sample": 1, "choose": false, "validation": "none" });
    run(vec![column("Y", &y, &same), column("X", &x, &same)], &settings(1, 0, false, &stump), "one question", true)?;
    // Copies of one predictor, a constant and an empty column beside it.
    let copies = settings(4, 0, false, &json!({ "minLeaf": 2 }));
    let beside = |last: Column| {
        vec![column("Y", &y, &same), column("X", &x, &same), column("Copy", &x, &|v| 2.0 * v), column("Same", &x, &|_| 5.0), last]
    };
    run(beside(numeric("Empty", vec![None; n as usize])), &copies, "copies, a constant and an empty column", true)?;
    run(vec![column("Y", &y, &same), column("X", &x, &|_| 3.0)], &plain, "a constant predictor", false)?;
    run(vec![column("Y", &y, &|_| 0.1), column("X", &x, &same)], &plain, "a constant response", false)?;
    // Classes: one of a single row, two told apart exactly, one level only.
    let named = |of: &dyn Fn(usize) -> &'static str| text("Y", (0..n as usize).map(|i| Some(of(i).to_owned())).collect());
    run(vec![named(&|i| if i == 3 { "Bad" } else { "Good" }), column("X", &x, &same)], &plain, "a class of one row", false)?;
    run(vec![named(&|i| if i % 10 > 4 { "Bad" } else { "Good" }), column("X", &x, &same)], &plain, "classes told apart exactly", true)?;
    run(vec![named(&|i| ["A", "B", "C"][i % 10 / 4]), column("X", &x, &same)], &plain, "three classes told apart exactly", true)?;
    let event = settings(1, 0, false, &json!({ "event": "Bad" }));
    run(vec![named(&|i| if i % 3 == 0 { "Bad" } else { "Good" }), column("X", &x, &same)], &event, "a class named as the event", true)?;
    let numbers = settings(1, 0, false, &json!({ "classes": true, "prior": "equal" }));
    run(vec![column("Y", &x, &|v| f64::from(u8::from(v > 6.0))), column("X", &y, &same)], &numbers, "classes in numbers", true)?;
    // Groups: as many folds as there are, and too few of them.
    let batch = |of: usize| text("Batch", (0..n as usize).map(|i| Some(label_of((i % of) as u64))).collect());
    let by = |folds: usize| settings(1, 0, true, &json!({ "validation": "folds", "folds": folds }));
    run(vec![column("Y", &y, &same), column("X", &x, &same), batch(5)], &by(5), "a group a fold", true)?;
    // Rows to predict: past the data, of a level not seen, and with nothing known.
    let mut wide = y.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    wide.extend([None, None, None]);
    let mut far = x.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    far.extend([Some(99.0), None, None]);
    let mut kind: Vec<Option<String>> = (0..n as u64).map(|i| Some(label_of(i % 3))).collect();
    kind.extend([None, Some("New".to_owned()), None]);
    run(vec![numeric("Y", wide), numeric("X", far), text("Kind", kind)], &settings(1, 1, false, &json!({})), "rows past the data", true)?;
    Ok(())
}
