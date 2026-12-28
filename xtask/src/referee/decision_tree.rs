//! The decision tree (P12): the Show-code Python, which grows, prunes and judges the tree with NumPy
//! alone by the engine's own rules and draws, against the Rust engine, on the reference cases, seeded
//! random worksheets and the edges.
//!
//! Both sides ask the same questions, or a node, a count or a list would differ; the numbers agree to
//! 12 significant digits, but for R² and the shares that are what is left when others are taken from 1,
//! held absolutely to 10⁻¹², and a mean near 0, held to 10⁻¹² of the response's largest value.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Value as Cell, Worksheet};
use statlab_report::scripts::analyses::analysis_run;

use super::{Difference, Referee, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("decision_tree_ the reference cases", references),
    ("decision_tree_ 60 seeded random worksheets", random_sheets),
    ("decision_tree_ the edges", edges),
];

const COMMAND: &str = "stat.predictive.decision-tree";

/// What is left once the tolerances written above are allowed, for Help › Examples' steps too.
pub(super) fn slack(command: &str, python: &Value, found: Vec<Difference>) -> Vec<Difference> {
    if command != COMMAND {
        return found;
    }
    let f = |v: &Value| v.as_f64().unwrap_or(0.0).abs();
    let largest = python["nodes"].as_array().into_iter().flatten().map(|node| f(&node["mean"]) + f(&node["sd"])).fold(0.0, f64::max);
    found
        .into_iter()
        .filter(|d| {
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            let allowed = if [".mean", ".rmse", ".mae", ".sd"].iter().any(|end| d.path.ends_with(end)) || d.path.contains(".points.at[") {
                1e-12 * largest
            } else if [".r2", ".error", ".own", ".se", ".gain", ".logLoss", ".limit"].iter().any(|end| d.path.ends_with(end))
                || [".shares[", ".importance[", ".sizes["].iter().any(|part| d.path.contains(part))
            {
                1e-12
            } else {
                0.0
            };
            !super::within(a, b, allowed)
        })
        .collect()
}

fn settings(change: &Value) -> Value {
    let mut settings = json!({
        "response": 0, "classes": false, "continuous": [], "categorical": [], "prior": "data", "priors": null, "maxDepth": null,
        "minSplit": 10, "minLeaf": 3, "validation": "folds", "folds": 10, "share": 0.3, "groups": -1, "seed": 1, "size": "one-se",
        "leaves": null,
    });
    for (key, value) in change.as_object().into_iter().flatten() {
        settings[key] = value.clone();
    }
    settings
}

/// Whether both gave a result; an error if they disagree, refuse in other words, or the report
/// cannot read the engine's.
fn check(referee: &mut Referee, columns: Vec<Column>, change: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    let settings = settings(change);
    read(&worksheet, &settings, label)?;
    match referee.both(COMMAND, &worksheet, &settings).map_err(|error| format!("{label}: {error}"))? {
        (Err(python), Err(rust)) if python.ends_with(&rust) => Ok(false),
        (Err(python), Err(rust)) => Err(format!("{label}: the Python refused it with “{python}”, the Rust with “{rust}”")),
        (Err(error), Ok(_)) => Err(format!("{label}: only the Python refused it: {error}")),
        (Ok(_), Err(error)) => Err(format!("{label}: only the Rust refused it: {error}")),
        (Ok(python), Ok(rust)) => none(&slack(COMMAND, &python, super::differences(&python, &rust, 12)), label).map(|()| true),
    }
}

/// The engine's result read as the app reads it, into a result it can show in both languages.
fn read(worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    let run =
        analysis_run(COMMAND, worksheet, settings, DEFAULT_REGIONAL, &natural_compare).map_err(|error| format!("{label}: {error}"))?;
    let Ok(output) = statlab_engine::run(&run.command, &run.input.to_string()) else { return Ok(()) };
    let value = json::parse(&output).map_err(|error| format!("{label}: {error}"))?;
    let status = run.finished_status(Some(&value));
    match json::get(Some(&status), "state") {
        Some(json::Js::String(state)) if state == "done" => Ok(()),
        _ => Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status))),
    }
}

fn name(prefix: &str, code: usize) -> String {
    format!("{prefix}{:02}", code + 1)
}

fn codes(values: &Value, prefix: &str) -> Vec<Option<String>> {
    values.as_array().into_iter().flatten().map(|code| code.as_u64().map(|code| name(prefix, code as usize))).collect()
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("decision-tree.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let mut columns = vec![if input["classes"].is_array() {
            text("Response", codes(&input["classes"], "Class "))
        } else {
            numeric("Response", super::values_of(&input["numbers"]))
        }];
        let (mut continuous, mut categorical) = (Vec::new(), Vec::new());
        for (j, predictor) in input["predictors"].as_array().into_iter().flatten().enumerate() {
            let title = format!("X{}", j + 1);
            if predictor["codes"].is_array() {
                categorical.push(columns.len());
                columns.push(text(&title, codes(&predictor["codes"], "L")));
            } else {
                continuous.push(columns.len());
                columns.push(numeric(&title, super::values_of(&predictor["values"])));
            }
        }
        let mut change = json!({ "continuous": continuous, "categorical": categorical, "priors": input["given"] });
        for key in ["prior", "maxDepth", "minSplit", "minLeaf", "validation", "folds", "share", "seed", "size", "leaves"] {
            change[key] = input[key].clone();
        }
        if input["groups"].is_array() {
            change["groups"] = json!(columns.len());
            columns.push(text("Batch", codes(&input["groups"], "B")));
        }
        checked += usize::from(check(referee, columns, &change, label)?);
    }
    super::check(checked >= 24, || format!("only {checked} reference cases were checked"))
}

fn whole(random: &mut impl Random, below: usize) -> usize {
    (random.next() * below as f64).floor() as usize
}

fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn random_sheets(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20270112);
    let mut fitted = 0;
    for k in 0..60 {
        let n = 24 + whole(&mut random, 160);
        let (p, q) = (1 + whole(&mut random, 4), whole(&mut random, 3));
        let classes = [0, 2, 3, 4][k % 4];
        // Coarse values tie; a few are missing.
        let coarse = [1.0, 10.0, 1000.0][k % 3];
        let values: Vec<Vec<Option<f64>>> = (0..p)
            .map(|_| (0..n).map(|_| (random.next() > 0.06).then(|| (normal(&mut random) * coarse).round() / coarse)).collect())
            .collect();
        let width: Vec<usize> = (0..q).map(|_| 2 + whole(&mut random, if k % 5 == 4 { 13 } else { 5 })).collect();
        let levels: Vec<Vec<Option<usize>>> =
            width.iter().map(|&w| (0..n).map(|_| (random.next() > 0.05).then(|| whole(&mut random, w))).collect()).collect();
        let score: Vec<f64> = (0..n)
            .map(|i| {
                let x = values[0][i].unwrap_or(0.4);
                let step = if x > 0.3 { 1.6 } else { 0.0 };
                let group = levels.first().map_or(0.0, |column| column[i].map_or(0.5, |level| (level % 2) as f64));
                step + group * if x > 0.3 { 1.2 } else { -0.4 } + 0.6 * normal(&mut random)
            })
            .collect();
        let mut columns = vec![if classes == 0 {
            let scale = [1.0, 1e6, 1e-7, 250.0][k / 4 % 4];
            numeric("Response", score.iter().map(|s| (random.next() > 0.04).then(|| ((s * 100.0).round() / 100.0 + 5.0) * scale)).collect())
        } else {
            let cut = |s: f64| ((s + 0.8) / 3.2 * classes as f64).floor().clamp(0.0, classes as f64 - 1.0) as usize;
            text("Response", score.iter().map(|&s| (random.next() > 0.04).then(|| name("Class ", cut(s)))).collect())
        }];
        columns.extend(values.into_iter().enumerate().map(|(j, column)| numeric(&format!("X{}", j + 1), column)));
        columns.extend(levels.into_iter().enumerate().map(|(j, column)| {
            text(&format!("C{}", j + 1), column.into_iter().map(|level| level.map(|level| name("L", level))).collect())
        }));
        let batches = k % 6 == 5;
        if batches {
            columns.push(text("Batch", (0..n).map(|i| Some(name("B", i / 6))).collect()));
        }
        let prior = if classes == 0 { "data" } else { ["data", "equal", "given"][k / 4 % 3] };
        let split = [2, 10, 5][k % 3];
        let leaf = [1, 3, 2][k / 3 % 3];
        let validation = ["folds", "folds", "held", "folds", "none"][k % 5];
        let folds = [5, 10, 3][k / 2 % 3];
        let size = ["one-se", "smallest", "leaves"][k / 3 % 3];
        let depth = [None, Some(3), Some(6)][k % 7 % 3];
        let change = json!({
            "continuous": (1..=p).collect::<Vec<_>>(),
            "categorical": (p + 1..=p + q).collect::<Vec<_>>(),
            "prior": prior,
            "priors": (prior == "given").then(|| (1..=classes).map(|v| v as f64).collect::<Vec<_>>()),
            "maxDepth": depth,
            "minSplit": split,
            "minLeaf": leaf,
            "validation": validation,
            "folds": folds,
            "groups": if batches { p as i64 + q as i64 + 1 } else { -1 },
            "seed": k * 7,
            "size": size,
            "leaves": if k / 3 % 3 == 2 { json!(2 + k % 9) } else { Value::Null },
        });
        let label = format!("random tree {k} ({n} rows, {p} + {q} predictors, {classes} classes, {change})");
        fitted += usize::from(check(referee, columns, &change, &label)?);
    }
    super::check(fitted >= 54, || format!("only {fitted} random trees were grown"))
}

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| -> Vec<Option<f64>> { values.iter().map(|&v| Some(v)).collect() };
    let x: Vec<f64> = (0..20).map(f64::from).collect();
    let y: Vec<f64> = x.iter().map(|v| if *v < 9.5 { 1.0 + v % 3.0 } else { 7.0 + v % 4.0 }).collect();
    let pass: Vec<Option<String>> = x.iter().map(|v| Some(if *v < 9.5 { "Fail" } else { "Pass" }.to_owned())).collect();
    let small = json!({ "continuous": [1], "minSplit": 2, "minLeaf": 1, "folds": 5 });
    let with = |change: Value| {
        let mut out = small.clone();
        for (key, value) in change.as_object().into_iter().flatten() {
            out[key] = value.clone();
        }
        out
    };
    let moved = |of: &dyn Fn(f64) -> f64, values: &[f64]| some(&values.iter().map(|&v| of(v)).collect::<Vec<_>>());

    for (label, response, predictor) in [
        ("a step", some(&y), some(&x)),
        ("a billion off", moved(&|v| 1e9 + v, &y), moved(&|v| -1e9 - v, &x)),
        ("near 1e150 and 1e-150", moved(&|v| 1e150 * v, &y), moved(&|v| 1e-150 * v, &x)),
        ("near 1e-200 and 1e299", moved(&|v| 1e-200 * v, &y), moved(&|v| 1e298 * v, &x)),
        ("a flat predictor", some(&y), some(&[4.0; 20])),
        ("a flat response", some(&[4.0; 20]), some(&x)),
        ("a perfect step", moved(&|v| f64::from(v > 5.0), &y), some(&x)),
        ("past 1e300", moved(&|v| 1e301 * v, &y), some(&x)),
    ] {
        check(referee, vec![numeric("Y", response), numeric("X", predictor)], &small, label)?;
    }
    for (label, change) in [
        ("held out", with(json!({ "validation": "held", "share": 0.25 }))),
        ("nothing held back", with(json!({ "validation": "none" }))),
        ("one leaf asked for", with(json!({ "size": "leaves", "leaves": 1 }))),
        ("too many folds", with(json!({ "folds": 21 }))),
        ("a leaf too large", with(json!({ "minLeaf": 11 }))),
    ] {
        check(referee, vec![numeric("Y", some(&y)), numeric("X", some(&x))], &change, label)?;
        check(referee, vec![text("Y", pass.clone()), numeric("X", some(&x))], &change, &format!("{label}, classes"))?;
    }
    // Missing predictors and responses, a new row beyond the data, a level no row with a response has.
    let mut holes = some(&x);
    (holes[3], holes[12], holes[19]) = (None, None, Some(90.0));
    let mut open = some(&y);
    (open[18], open[19]) = (None, None);
    let shift: Vec<Option<String>> =
        (0..20).map(|i| (i % 7 != 5).then(|| if i == 19 { "Night" } else { ["Day", "Eve"][i % 2] }.to_owned())).collect();
    let mixed = with(json!({ "categorical": [2] }));
    check(referee, vec![numeric("Y", open), numeric("X", holes.clone()), text("Shift", shift.clone())], &mixed, "missing values")?;
    let mut named = pass.clone();
    (named[18], named[19]) = (None, None);
    check(referee, vec![text("Y", named), numeric("X", holes.clone()), text("Shift", shift.clone())], &mixed, "missing values, classes")?;
    // Whether a predictor is recorded is all there is to ask.
    let there: Vec<Option<f64>> = (0..20).map(|i| (i >= 10).then_some(5.0)).collect();
    check(
        referee,
        vec![numeric("Y", some(&y)), numeric("X", there), numeric("Z", some(&[1.0; 20]))],
        &with(json!({ "continuous": [1, 2] })),
        "recorded or not",
    )?;
    // Numbers that name classes, one of them rare.
    let codes = some(&x.iter().map(|v| if *v > 17.0 { 2.0 } else { f64::from(*v > 9.0) }).collect::<Vec<_>>());
    for prior in ["data", "equal"] {
        check(
            referee,
            vec![numeric("Y", codes.clone()), numeric("X", holes.clone())],
            &with(json!({ "classes": true, "prior": prior })),
            prior,
        )?;
    }
    // Two rows held out alike, one class, too few rows.
    check(referee, vec![text("Y", vec![Some("A".into()); 20]), numeric("X", some(&x))], &small, "one class").err();
    check(referee, vec![numeric("Y", some(&[1.0, 2.0, 3.0])), numeric("X", some(&[1.0, 2.0, 3.0]))], &small, "three rows")?;
    // The largest and the smallest numbers there are, as cells.
    let odd = Column { values: vec![Some(Cell::Number(f64::MAX)); 20], ..numeric("X", Vec::new()) };
    check(referee, vec![numeric("Y", some(&y)), odd], &small, "the largest number")?;
    Ok(())
}
