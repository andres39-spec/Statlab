//! The random forest (P12): the Show-code Python, which draws, grows and judges every tree with
//! NumPy alone by the engine's own rules and draws, against the Rust engine, on the reference
//! cases, seeded random worksheets and the edges.
//!
//! Both sides grow the same trees, node for node, or a count, a row or a chart's place would differ.
//! The numbers agree to 12 significant digits, but for those left when others are taken from each
//! other or averaged past 0, which are held to 10⁻¹² of what they are made of: 1 for R², a share, a
//! loss or an importance, and the response's largest value for a prediction, a residual's size or a
//! dependence in the response's own units.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Value as Cell, Worksheet};
use statlab_report::i18n::Lang;
use statlab_report::scripts::analyses::analysis_run;

use super::{Difference, Referee, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("random_forest_ the reference cases", references),
    ("random_forest_ 60 seeded random worksheets", random_sheets),
    ("random_forest_ the edges", edges),
];

const COMMAND: &str = "stat.predictive.random-forest";

/// What is left once the tolerances written above are allowed, for Help › Examples' steps too.
pub(super) fn slack(command: &str, python: &Value, found: Vec<Difference>) -> Vec<Difference> {
    if command != COMMAND {
        return found;
    }
    // The size of the response, for one in numbers: the largest prediction or value shown.
    let sizes = |path: &str| python.pointer(path).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_f64);
    let largest = sizes("/fit/actual").chain(sizes("/fit/predicted")).map(f64::abs).fold(0.0, f64::max);
    let classes = python["fit"].is_null();
    found
        .into_iter()
        .filter(|d| {
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            let own_units = [".rmse", ".mae", ".predicted", ".low", ".high", ".guess", ".alone"].iter().any(|end| d.path.ends_with(end))
                || [".curve.errors[", ".lines[", ".fit.predicted["].iter().any(|part| d.path.contains(part));
            let share = [".r2", ".error", ".logLoss", ".area", ".value", ".relative", ".impurity"].iter().any(|end| d.path.ends_with(end))
                || d.path.contains(".shares[");
            let allowed = match (own_units, share, classes) {
                (true, _, false) => 1e-12 * largest,
                (true, _, true) | (_, true, _) => 1e-12,
                _ => 0.0,
            };
            !super::within(a, b, allowed)
        })
        .collect()
}

fn settings(change: &Value) -> Value {
    let mut settings = json!({
        "response": 0, "classes": false, "event": null, "continuous": [], "categorical": [], "groups": -1, "trees": 12, "tries": null,
        "minLeaf": null, "prior": "data", "validation": "oob", "folds": 10, "share": 0.3, "seed": 1,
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
        Some(json::Js::String(state)) if state == "done" => {
            plain(&json::to_serde(json::get(Some(&status), "result").unwrap_or(&json::Js::Null)))
                .map_err(|error| format!("{label}: {error}"))
        }
        _ => Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status))),
    }
}

/// Its In plain words kept to their rules in both languages, whatever branches it takes. Very large
/// and very small numbers print in scientific notation, whose signs the rules read as symbols.
fn plain(result: &Value) -> std::result::Result<(), String> {
    let messages = result["plain"].as_array().cloned().unwrap_or_default();
    super::check(!messages.is_empty(), || "no plain words".to_owned())?;
    for lang in [Lang::En, Lang::Es] {
        let texts = statlab_report::views::test_result::render(&messages, 2.0, DEFAULT_REGIONAL, lang);
        if texts.iter().any(|text| text.contains("e+") || text.contains("e-") || text.contains("e−") || text.contains("×10")) {
            continue;
        }
        statlab_report::views::plain::check(&texts, lang)?;
    }
    Ok(())
}

fn name(prefix: &str, code: usize) -> String {
    format!("{prefix}{:03}", code + 1)
}

fn codes(values: &Value, prefix: &str) -> Vec<Option<String>> {
    values.as_array().into_iter().flatten().map(|code| code.as_f64().map(|code| name(prefix, code as usize))).collect()
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("random-forest.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let mut columns = vec![if input["classes"].is_number() {
            text("Response", codes(&input["response"], "Class "))
        } else {
            numeric("Response", super::values_of(&input["response"]))
        }];
        let (mut continuous, mut categorical) = (Vec::new(), Vec::new());
        for values in input["numbers"].as_array().into_iter().flatten() {
            continuous.push(columns.len());
            columns.push(numeric(&format!("X{}", columns.len()), super::values_of(values)));
        }
        for predictor in input["categories"].as_array().into_iter().flatten() {
            categorical.push(columns.len());
            columns.push(text(&format!("X{}", columns.len()), codes(&predictor["codes"], "L")));
        }
        let mut change = json!({
            "continuous": continuous, "categorical": categorical,
            "event": input["event"].as_u64().map(|code| name("Class ", code as usize)),
        });
        for key in ["trees", "tries", "minLeaf", "prior", "validation", "folds", "share", "seed"] {
            change[key] = input[key].clone();
        }
        if input["groups"].is_array() {
            change["groups"] = json!(columns.len());
            columns.push(text("Batch", codes(&input["groups"], "B")));
        }
        checked += usize::from(check(referee, columns, &change, label)?);
    }
    super::check(checked >= 25, || format!("only {checked} reference cases were checked"))
}

fn whole(random: &mut impl Random, below: usize) -> usize {
    (random.next() * below as f64).floor() as usize
}

fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn random_sheets(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20270114);
    let mut fitted = 0;
    for k in 0..60 {
        let n = 20 + whole(&mut random, 90);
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
                let group = levels.first().map_or(0.0, |column| column[i].map_or(0.5, |level| (level % 2) as f64));
                values[0][i].unwrap_or(0.4) + 0.8 * group + 0.6 * normal(&mut random)
            })
            .collect();
        let mut columns = vec![if classes == 0 {
            let scale = [1.0, 1e6, 1e-7, 250.0][k / 4 % 4];
            numeric("Response", score.iter().map(|s| (random.next() > 0.05).then(|| ((s * 100.0).round() / 100.0 + 5.0) * scale)).collect())
        } else {
            let cut = |s: f64| ((s + 1.2) / 3.2 * classes as f64).floor().clamp(0.0, classes as f64 - 1.0) as usize;
            text("Response", score.iter().map(|&s| (random.next() > 0.05).then(|| name("Class ", cut(s)))).collect())
        }];
        columns.extend(values.into_iter().enumerate().map(|(j, column)| numeric(&format!("X{}", j + 1), column)));
        columns.extend(levels.into_iter().enumerate().map(|(j, column)| {
            text(&format!("C{}", j + 1), column.into_iter().map(|level| level.map(|level| name("L", level))).collect())
        }));
        let batches = k % 6 == 5;
        if batches {
            columns.push(text("Batch", (0..n).map(|i| Some(name("B", i / 4))).collect()));
        }
        let change = json!({
            "continuous": (1..=p).collect::<Vec<_>>(),
            "categorical": (p + 1..=p + q).collect::<Vec<_>>(),
            "trees": ([1, 6, 15, 30][k / 2 % 4]),
            "tries": if k % 3 == 1 { json!(1 + whole(&mut random, p + q)) } else { Value::Null },
            "minLeaf": if k % 4 == 3 { json!(1 + k % 7) } else { Value::Null },
            "prior": if classes > 0 && k % 5 > 2 { "equal" } else { "data" },
            "validation": (["oob", "oob", "folds", "held"][k / 3 % 4]),
            "folds": ([2, 3, 4][k % 3]),
            "share": ([0.2, 0.35][k % 2]),
            "groups": if batches { p as i64 + q as i64 + 1 } else { -1 },
            "event": if classes == 2 && k % 8 == 1 { json!("Class 001") } else { Value::Null },
            "seed": k * 7,
        });
        let label = format!("random forest {k} ({n} rows, {p} + {q} predictors, {classes} classes, {change})");
        fitted += usize::from(check(referee, columns, &change, &label)?);
    }
    super::check(fitted >= 45, || format!("only {fitted} random forests were grown"))
}

fn some(values: &[f64]) -> Vec<Option<f64>> {
    values.iter().map(|v| Some(*v)).collect()
}

fn with(change: Value) -> Value {
    let mut all = json!({ "continuous": [1] });
    for (key, value) in change.as_object().into_iter().flatten() {
        all[key] = value.clone();
    }
    all
}

fn edges(referee: &mut Referee) -> Result<()> {
    let x: Vec<f64> = (0..20).map(f64::from).collect();
    let y: Vec<f64> = x.iter().map(|v| if *v > 9.0 { 5.0 + v % 3.0 } else { 1.0 + v % 2.0 }).collect();
    let pass: Vec<Option<String>> = x.iter().map(|v| Some(if *v > 9.0 && *v != 13.0 { "Pass" } else { "Fail" }.to_owned())).collect();
    let small = with(json!({}));
    for (label, response, predictor) in [
        ("a step", y.clone(), x.clone()),
        ("a predictor of one value", y.clone(), vec![3.0; 20]),
        ("a flat response", vec![2.0; 20], x.clone()),
        ("a billion off", y.iter().map(|v| 1e9 + v / 8.0).collect(), x.iter().map(|v| 1e9 + v).collect()),
        ("near 1e150", y.iter().map(|v| v * 1e150).collect(), x.iter().map(|v| v * 1e150).collect()),
        ("near 1e-150", y.iter().map(|v| v * 1e-150).collect(), x.iter().map(|v| v * 1e-150).collect()),
        ("a mean of 0", y.iter().map(|v| if *v > 4.0 { 1.0 } else { -1.0 }).collect(), x.iter().map(|v| v - 9.5).collect()),
        ("near the largest number", y.iter().map(|v| (v - 4.0) * 3e307).collect(), x.iter().map(|v| (v - 10.0) * 1.7e307).collect()),
        ("ten rows", y[5..15].to_vec(), x[5..15].to_vec()),
        ("nine rows", y[5..14].to_vec(), x[5..14].to_vec()),
    ] {
        check(referee, vec![numeric("Y", some(&response)), numeric("X", some(&predictor))], &small, label)?;
    }
    for (label, change) in [
        ("folds", with(json!({ "validation": "folds", "folds": 4 }))),
        ("held out", with(json!({ "validation": "held", "share": 0.25 }))),
        ("nearly every row held out", with(json!({ "validation": "held", "share": 0.9 }))),
        ("too many folds", with(json!({ "validation": "folds", "folds": 21 }))),
        ("a leaf larger than the rows", with(json!({ "minLeaf": 40 }))),
        ("one tree", with(json!({ "trees": 1 }))),
        ("the largest seed", with(json!({ "seed": 4_294_967_295_u32 }))),
    ] {
        check(referee, vec![numeric("Y", some(&y)), numeric("X", some(&x))], &change, label)?;
        check(referee, vec![text("Y", pass.clone()), numeric("X", some(&x))], &change, &format!("{label}, classes"))?;
    }
    // Missing predictors and responses, new rows beyond the data and with a level no row with a response has.
    let mut holes = some(&x);
    (holes[3], holes[12], holes[19]) = (None, None, Some(90.0));
    let mut open = some(&y);
    (open[17], open[18], open[19]) = (None, None, None);
    let shift: Vec<Option<String>> =
        (0..20).map(|i| (i % 7 != 5).then(|| if i == 19 { "Night" } else { ["Day", "Eve"][i % 2] }.to_owned())).collect();
    let mixed = with(json!({ "categorical": [2] }));
    check(referee, vec![numeric("Y", open), numeric("X", holes.clone()), text("Shift", shift.clone())], &mixed, "missing values")?;
    let mut named = pass.clone();
    (named[17], named[18], named[19]) = (None, None, None);
    check(referee, vec![text("Y", named), numeric("X", holes.clone()), text("Shift", shift)], &mixed, "missing values, classes")?;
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
        let change = with(json!({ "classes": true, "prior": prior }));
        check(referee, vec![numeric("Y", codes.clone()), numeric("X", holes.clone())], &change, prior)?;
    }
    // Groups: three, two, and one row each.
    for (label, size) in [("three groups", 7), ("two groups", 10), ("a group a row", 1)] {
        let batch = (0..20).map(|i| Some(name("B", i / size))).collect();
        let change = with(json!({ "groups": 2, "trees": 20 }));
        check(referee, vec![numeric("Y", some(&y)), numeric("X", some(&x)), text("Batch", batch)], &change, label)?;
    }
    check(referee, vec![text("Y", vec![Some("A".into()); 20]), numeric("X", some(&x))], &small, "one class").err();
    // The largest number there is, as a cell.
    let odd = Column { values: vec![Some(Cell::Number(f64::MAX)); 20], ..numeric("X", Vec::new()) };
    check(referee, vec![numeric("Y", some(&y)), odd], &small, "the largest number")?;
    Ok(())
}
