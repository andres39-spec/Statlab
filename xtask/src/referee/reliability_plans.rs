//! Test plans, the warranty analysis and the stability study (P11): the Show-code Python against
//! the Rust engine, on the reference cases, seeded random settings and worksheets and the edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::life_plans;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Worksheet};
use statlab_report::scripts::analyses::analysis_run;

use super::{Difference, Referee, Verdict, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("test plans: the reference cases", plan_references),
    ("test plans: 60 seeded random plans", plan_random),
    ("test plans: the edges", plan_edges),
    ("warranty analysis: the reference cases", warranty_references),
    ("warranty analysis: 60 seeded random fleets", warranty_random),
    ("warranty analysis: the edges", warranty_edges),
    ("stability study: the reference cases", stability_references),
    ("stability study: 60 seeded random studies", stability_random),
    ("stability study: the edges", stability_edges),
];

const PLANS: &str = "stat.reliability.test-plans";
const WARRANTY: &str = "stat.reliability.warranty";
const STABILITY: &str = "stat.reliability.stability";

/// Settings with what they leave out as a recipe leaves it.
fn over_defaults(id: &str, given: &Value) -> Value {
    let mut out: serde_json::Map<String, Value> =
        life_plans::defaults(id).into_iter().map(|(key, value)| (key.to_owned(), json::to_serde(&value))).collect();
    for (key, value) in given.as_object().into_iter().flatten() {
        out.insert(key.clone(), value.clone());
    }
    Value::Object(out)
}

/// Whether both engines gave a result; an error if they disagree beyond `bound` (a tolerance by
/// path and size, none for the twelve digits every value is held to).
fn check(
    referee: &mut Referee,
    id: &str,
    columns: Vec<Column>,
    settings: &Value,
    label: &str,
    bound: impl Fn(&str, f64) -> Option<f64>,
) -> Result<bool> {
    let worksheet = sheet(columns);
    read(id, &worksheet, settings, label)?;
    match referee.verdict(id, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    bound(&d.path, a.abs().max(b.abs())).is_none_or(|bound| !super::within(a, b, bound))
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

/// The engine's result read as the app reads it, into a result it can show.
fn read(id: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    let run = analysis_run(id, worksheet, settings, DEFAULT_REGIONAL, &natural_compare).map_err(|error| format!("{label}: {error}"))?;
    let Ok(output) = statlab_engine::run(&run.command, &run.input.to_string()) else { return Ok(()) };
    let value = json::parse(&output).map_err(|error| format!("{label}: {error}"))?;
    let status = run.finished_status(Some(&value));
    match json::get(Some(&status), "state") {
        Some(json::Js::String(state)) if state == "done" => Ok(()),
        _ => Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status))),
    }
}

/// The best shares and the best two stresses lie where a function is flat, so both sides' searches
/// settle them to about 1e-9, as far as doubles tell; the precision there keeps its digits.
fn plan_bound(path: &str) -> Option<f64> {
    if path.contains("share") || path.contains("best.") {
        return Some(3e-7);
    }
    (path.contains("curve") || path.contains("levels") || path.contains("units") || path.contains("failures")).then_some(3e-9)
}

fn plan(referee: &mut Referee, settings: &Value, label: &str) -> Result<bool> {
    let settings = over_defaults(PLANS, settings);
    check(referee, PLANS, vec![], &settings, label, |path, size| Some(plan_bound(path)? * size))
}

fn plan_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("test-plans.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["label"].as_str().unwrap_or_default();
        let mut settings = case["input"].clone();
        for point in settings.get_mut("points").and_then(Value::as_array_mut).into_iter().flatten() {
            if point.get("stress").is_none() {
                point["stress"] = Value::Null;
            }
        }
        if plan(referee, &settings, label)? {
            checked += 1;
        }
    }
    super::check(checked > 80, || format!("only {checked} reference plans were checked"))
}

fn pick<T: Copy>(random: &mut impl Random, of: &[T]) -> T {
    of[((random.next() * of.len() as f64) as usize).min(of.len() - 1)]
}

/// A number to three digits, as people type them.
fn typed(random: &mut impl Random, low: f64, high: f64) -> f64 {
    format!("{:.3e}", low * (high / low).powf(random.next())).parse().unwrap()
}

fn plan_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261227);
    let r = &mut random;
    let mut checked = 0;
    for k in 0..60 {
        let family = pick(r, life_plans::PLAN_FAMILIES);
        let logs = matches!(family, "weibull" | "exponential" | "lognormal" | "loglogistic");
        let life = typed(r, 50.0, 5e4);
        let shape = match family {
            "exponential" => Value::Null,
            "weibull" => json!(typed(r, 0.6, 5.0)),
            _ if logs => json!(typed(r, 0.15, 0.9)),
            _ => json!(typed(r, 0.05, 0.25) * life),
        };
        let level = pick(r, &[60.0, 80.0, 90.0, 95.0, 99.0]);
        let by_size = r.next() < 0.5;
        let settings = match k % 3 {
            0 => {
                let goal = pick(r, life_plans::PLAN_GOALS);
                json!({
                    "plan": "demonstration", "family": family, "shape": shape, "level": level, "goal": goal, "value": life,
                    "at": match goal { "reliability" => json!(typed(r, 60.0, 99.5)), "percentile" => json!(typed(r, 0.5, 40.0)), _ => Value::Null },
                    "failures": [0, pick(r, &[1, 2, 5])],
                    "sizes": if by_size { json!([(r.next() * 60.0) as u32 + 8, 20]) } else { json!([]) },
                    "times": if by_size { json!([]) } else { json!([life * typed(r, 0.6, 1.8), life * 2.0]) },
                })
            }
            1 => {
                let censor = pick(r, &["none", "time", "percent", "inspections"]);
                let target = pick(r, &["percentile", "reliability"]);
                json!({
                    "plan": "estimation", "family": family, "shape": shape, "level": level, "target": target,
                    "targetAt": if target == "percentile" { typed(r, 0.5, 60.0) } else { life * typed(r, 0.5, 1.1) },
                    "planning": "parameters", "scale": life, "known": family != "exponential" && r.next() < 0.3, "censor": censor,
                    "stops": match censor { "none" => json!([]), "time" => json!([life * typed(r, 0.7, 1.6)]), "percent" => json!([typed(r, 15.0, 90.0)]),
                        _ => json!([0.4 * life, 0.7 * life, 1.05 * life, 1.4 * life]) },
                    "precisions": if by_size { json!([]) } else if target == "percentile" { json!([life * typed(r, 0.01, 0.2)]) } else { json!([typed(r, 0.01, 0.2)]) },
                    "sizes": if by_size { json!([(r.next() * 200.0) as u32 + 20]) } else { json!([]) },
                    "bound": pick(r, &["lower", "upper"]), "sides": pick(r, &["one", "two"]),
                })
            }
            _ => {
                let hot = pick(r, &[105.0, 120.0, 130.0]);
                let censor = pick(r, &["none", "time", "inspections"]);
                let family = if logs { family } else { "weibull" };
                let allocation = pick(r, &["optimal", "equal", "given"]);
                json!({
                    "plan": "accelerated", "family": family, "shape": if family == "exponential" { Value::Null } else { json!(typed(r, 0.7, 3.0)) },
                    "level": level, "target": "percentile", "targetAt": typed(r, 1.0, 50.0), "relation": pick(r, &["arrhenius", "inverse"]),
                    "design": 45, "stresses": [hot - 30.0, hot - 12.0, hot], "points": [{ "percent": 50, "time": 500, "stress": hot }],
                    "slope": Value::Null, "censor": censor,
                    "stops": match censor { "none" => json!([]), "time" => json!([typed(r, 500.0, 3000.0)]), _ => json!([200, 500, 1000, 2000]) },
                    "allocation": allocation, "weights": if allocation == "given" { json!([4, 2, 1]) } else { json!([]) },
                    "precisions": [], "sizes": [(r.next() * 200.0) as u32 + 30], "bound": pick(r, &["lower", "upper"]), "sides": "two",
                })
            }
        };
        let mut settings = settings;
        if settings["plan"] == "accelerated" {
            settings["slope"] = json!(if settings["relation"] == "arrhenius" { typed(r, 0.4, 1.2) } else { typed(r, 4000.0, 12_000.0) });
        }
        if plan(referee, &settings, &format!("random plan {}: {settings}", k + 1))? {
            checked += 1;
        }
    }
    super::check(checked >= 50, || format!("only {checked} random plans were made by both"))
}

fn plan_edges(referee: &mut Referee) -> Result<()> {
    let demo = |change: Value| {
        let mut base = json!({ "plan": "demonstration", "family": "weibull", "shape": 2, "level": 90, "goal": "reliability", "value": 1000, "at": 95, "times": [1000] });
        base.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
        base
    };
    let life = |change: Value| {
        let mut base = json!({ "plan": "estimation", "family": "weibull", "shape": 2, "level": 95, "scale": 1000, "targetAt": 10, "precisions": [100] });
        base.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
        base
    };
    for (what, settings, planned) in [
        ("no failure allowed at the time itself", demo(json!({})), true),
        ("a reliability of 99.9999%", demo(json!({ "at": 99.9999 })), true),
        ("lives near 1e-150", demo(json!({ "value": 1e-150, "times": [2e-150] })), true),
        ("lives near 1e150", demo(json!({ "value": 1e150, "sizes": [12], "times": [] })), true),
        ("a thousand failures allowed", demo(json!({ "failures": [1000], "times": [800] })), true),
        ("a shape below 1", demo(json!({ "shape": 0.4, "sizes": [5], "times": [] })), true),
        ("a shape of 0", demo(json!({ "shape": 0 })), false),
        ("times and sizes both", demo(json!({ "sizes": [5] })), false),
        ("a reliability of 100%", demo(json!({ "at": 100 })), false),
        ("the 0.001% point", life(json!({ "targetAt": 0.001, "precisions": [1] })), true),
        ("a test stopped before anything fails", life(json!({ "censor": "time", "stops": [1] })), true),
        ("one inspection", life(json!({ "censor": "inspections", "stops": [900] })), false),
        ("one inspection with the shape known", life(json!({ "censor": "inspections", "stops": [900], "known": true })), true),
        ("a precision past the estimate", life(json!({ "precisions": [1000] })), true),
        ("lives near 1e140", life(json!({ "scale": 1e140, "precisions": [1e139] })), true),
        ("inspections out of order", life(json!({ "censor": "inspections", "stops": [900, 800] })), false),
    ] {
        let made = plan(referee, &settings, what)?;
        super::check(made == planned, || format!("{what}: planned {made}, expected {planned}"))?;
    }
    Ok(())
}

/// An engine input of the reference file as a worksheet with the settings that read it.
fn warranty_case(input: &Value) -> (Vec<Column>, Value) {
    let column = |values: &Value| -> Vec<Option<f64>> { values.as_array().into_iter().flatten().map(Value::as_f64).collect() };
    let mut settings = input.clone();
    let fields = settings.as_object_mut().unwrap();
    let mut columns = Vec::new();
    if input["layout"] == "triangle" {
        let shipments = column(&input["shipments"]);
        let rows: Vec<Vec<Option<f64>>> = input["returns"].as_array().into_iter().flatten().map(column).collect();
        columns.push(numeric("Shipped", shipments));
        let across = rows.iter().map(Vec::len).max().unwrap_or(0);
        for j in 0..across {
            columns.push(numeric(&format!("Back {}", j + 1), rows.iter().map(|row| row.get(j).copied().flatten()).collect::<Vec<_>>()));
        }
        fields.insert("shipments".to_owned(), json!(0));
        fields.insert("returns".to_owned(), json!((1..=across).collect::<Vec<_>>()));
    } else {
        for (key, setting) in [("starts", "start"), ("ends", "end"), ("frequencies", "frequency")] {
            if let Some(Value::Array(_)) = input.get(key) {
                fields.insert(setting.to_owned(), json!(columns.len()));
                columns.push(numeric(setting, column(&input[key])));
            }
            fields.remove(key);
        }
    }
    (columns, settings)
}

/// Counts and sums hold twelve digits. The fit's maximum is settled by Newton's method on both
/// sides to about the rounding of its slopes, a few units in the 12th digit once divided by the
/// curvature, and the standard errors and what comes of them carry it; tails far out on the curve
/// of the share returned multiply it by their own steepness.
fn warranty_bound(path: &str) -> Option<f64> {
    if path.contains("curve") {
        return Some(1e-8);
    }
    ["parameters", "expected", "within", "forecast", "fitted", "logLikelihood"].iter().any(|key| path.contains(key)).then_some(2e-9)
}

fn warranty(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let mut settings = over_defaults(WARRANTY, settings);
    for key in ["shipments", "start", "end", "frequency"] {
        if settings[key].is_null() {
            settings[key] = json!(-1);
        }
    }
    check(referee, WARRANTY, columns, &settings, label, |path, size| Some(warranty_bound(path)? * size))
}

fn warranty_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("warranty.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["label"].as_str().unwrap_or_default();
        let (columns, settings) = warranty_case(&case["input"]);
        if warranty(referee, columns, &settings, label)? {
            checked += 1;
        }
    }
    super::check(checked > 20, || format!("only {checked} reference fleets were checked"))
}

/// A batch's returns drawn unit by unit from a Weibull of this shape and scale.
fn returned(random: &mut impl Random, shipped: usize, ages: usize, shape: f64, scale: f64) -> Vec<f64> {
    let mut counts = vec![0.0; ages];
    for _ in 0..shipped {
        let life = scale * (-(1.0 - random.next()).ln()).powf(1.0 / shape);
        if life < ages as f64 {
            counts[life as usize] += 1.0;
        }
    }
    counts
}

fn warranty_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261228);
    let r = &mut random;
    let mut checked = 0;
    for k in 0..60 {
        let batches = 3 + (r.next() * 9.0) as usize;
        let (shape, scale) = (typed(r, 0.6, 3.0), typed(r, 1.0, 20.0) * batches as f64);
        let calendar = r.next() < 0.4;
        let shipped: Vec<usize> = (0..batches).map(|_| 200 + (r.next() * 2000.0) as usize).collect();
        let mut grid = vec![vec![None; batches]; batches];
        for (i, units) in shipped.iter().enumerate() {
            for (j, count) in returned(r, *units, batches - i, shape, scale).into_iter().enumerate() {
                grid[i][if calendar { i + j } else { j }] = Some(count);
            }
        }
        let family = pick(r, life_plans::WARRANTY_FAMILIES);
        let given = r.next() < 0.2;
        let mut settings = json!({
            "layout": "triangle", "cells": if calendar { "calendar" } else { "age" }, "family": family, "given": given,
            "shape": if given && family != "exponential" { json!(typed(r, 0.7, 2.5)) } else { Value::Null },
            "scale": if given { json!(typed(r, 1.0, 10.0) * batches as f64) } else { Value::Null },
            "warranty": if r.next() < 0.6 { json!((r.next() * 2.0 * batches as f64).ceil()) } else { Value::Null },
            "ages": if r.next() < 0.5 { json!([3, 7.5, 24]) } else { json!([]) },
            "periods": (r.next() * 13.0) as u32,
            "production": match (r.next() * 3.0) as u32 { 0 => json!([]), 1 => json!([800]), _ => json!([500, 0, 700]) },
            "cost": if r.next() < 0.5 { json!(typed(r, 5.0, 500.0)) } else { Value::Null },
            "level": pick(r, &[80.0, 90.0, 95.0, 99.0]),
        });
        // Half as intervals: the same units, a row an age and one a batch still in use.
        let columns = if r.next() < 0.5 {
            settings["shipments"] = json!(0);
            settings["returns"] = json!((1..=batches).collect::<Vec<_>>());
            let mut columns = vec![numeric("Shipped", shipped.iter().map(|n| Some(*n as f64)).collect::<Vec<_>>())];
            columns.extend((0..batches).map(|j| numeric(&format!("Back {}", j + 1), grid.iter().map(|row| row[j]).collect::<Vec<_>>())));
            columns
        } else {
            settings["layout"] = json!("intervals");
            let (mut starts, mut ends, mut counts) = (vec![], vec![], vec![]);
            for (i, units) in shipped.iter().enumerate() {
                let mut left = *units as f64;
                for age in 0..batches - i {
                    let count = grid[i][if calendar { i + age } else { age }].unwrap_or(0.0);
                    starts.push(if age == 0 { None } else { Some(age as f64) });
                    ends.push(Some(age as f64 + 1.0));
                    counts.push(Some(count));
                    left -= count;
                }
                starts.push(Some((batches - i) as f64));
                ends.push(None);
                counts.push(Some(left));
            }
            for (key, column) in [("start", 0), ("end", 1), ("frequency", 2)] {
                settings[key] = json!(column);
            }
            vec![numeric("start", starts), numeric("end", ends), numeric("units", counts)]
        };
        if warranty(referee, columns, &settings, &format!("random fleet {}: {settings}", k + 1))? {
            checked += 1;
        }
    }
    super::check(checked >= 50, || format!("only {checked} random fleets were fitted by both"))
}

fn warranty_edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| -> Vec<Option<f64>> { values.iter().map(|v| if v.is_nan() { None } else { Some(*v) }).collect() };
    let gap = f64::NAN;
    let lives = |starts: &[f64], ends: &[f64], units: &[f64]| {
        vec![numeric("start", some(starts)), numeric("end", some(ends)), numeric("units", some(units))]
    };
    let rows = |change: Value| {
        let mut base = json!({ "layout": "intervals", "start": 0, "end": 1, "frequency": 2, "periods": 3 });
        base.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
        base
    };
    let table = |change: Value| {
        let mut base = json!({ "layout": "triangle", "shipments": 0, "returns": [1, 2, 3], "periods": 3 });
        base.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
        base
    };
    let triangle = |shipped: &[f64], one: &[f64], two: &[f64], three: &[f64]| {
        vec![numeric("Shipped", some(shipped)), numeric("One", some(one)), numeric("Two", some(two)), numeric("Three", some(three))]
    };
    for (what, columns, settings, fitted) in [
        ("two returns", triangle(&[100.0, 100.0, 100.0], &[0.0, 1.0, 0.0], &[1.0, 0.0, gap], &[0.0, gap, gap]), table(json!({})), true),
        (
            "one return, after the first month",
            triangle(&[100.0, 100.0, 100.0], &[0.0, 0.0, 0.0], &[0.0, 1.0, gap], &[0.0, gap, gap]),
            table(json!({})),
            true,
        ),
        ("no return", triangle(&[100.0, 100.0, 100.0], &[0.0, 0.0, 0.0], &[0.0, 0.0, gap], &[0.0, gap, gap]), table(json!({})), false),
        (
            "no return with the distribution given",
            triangle(&[100.0, 100.0, 100.0], &[0.0, 0.0, 0.0], &[0.0, 0.0, gap], &[0.0, gap, gap]),
            table(json!({ "given": true, "shape": 1.5, "scale": 60 })),
            true,
        ),
        (
            "more returns than units",
            triangle(&[3.0, 3.0, 3.0], &[2.0, 1.0, 1.0], &[2.0, 1.0, gap], &[0.0, gap, gap]),
            table(json!({})),
            false,
        ),
        (
            "returns past a batch's age",
            triangle(&[9.0, 9.0, 9.0], &[1.0, 1.0, 1.0], &[2.0, 1.0, 1.0], &[1.0, 1.0, gap]),
            table(json!({})),
            false,
        ),
        (
            "ages near 1e-120",
            lives(&[gap, 1e-120, 2e-120, 3e-120], &[1e-120, 2e-120, 3e-120, gap], &[3.0, 5.0, 9.0, 400.0]),
            rows(json!({ "periods": 0 })),
            true,
        ),
        (
            "ages near 1e120",
            lives(&[gap, 1e120, 2e120, 3e120], &[1e120, 2e120, 3e120, gap], &[3.0, 5.0, 9.0, 400.0]),
            rows(json!({ "periods": 0 })),
            true,
        ),
        ("a trillion units", lives(&[gap, 1.0, 2.0, 3.0], &[1.0, 2.0, 3.0, gap], &[3e9, 5e9, 9e9, 1e12]), rows(json!({})), true),
        ("every unit back at one age", lives(&[2.0, 2.0], &[3.0, gap], &[5.0, 90.0]), rows(json!({})), false),
        (
            "exact ages",
            lives(&[2.5, 4.0, 6.5, 7.0], &[2.5, 4.0, 6.5, gap], &[1.0, 2.0, 1.0, 90.0]),
            rows(json!({ "family": "loglogistic" })),
            true,
        ),
        (
            "exact ages, lognormal",
            lives(&[2.5, 4.0, 6.5, 7.0], &[2.5, 4.0, 6.5, gap], &[1.0, 2.0, 1.0, 90.0]),
            rows(json!({ "family": "lognormal" })),
            true,
        ),
        ("the end before the start", lives(&[2.0, 5.0], &[1.0, gap], &[5.0, 90.0]), rows(json!({})), false),
        (
            "a warranty all have passed",
            lives(&[gap, 1.0, 2.0, 3.0], &[1.0, 2.0, 3.0, gap], &[3.0, 5.0, 9.0, 400.0]),
            rows(json!({ "warranty": 2 })),
            true,
        ),
    ] {
        let made = warranty(referee, columns, &settings, what)?;
        super::check(made == fitted, || format!("{what}: fitted {made}, expected {fitted}"))?;
    }
    Ok(())
}

/// A stability study's worksheet and settings from the engine's input.
fn stability_case(input: &Value) -> (Vec<Column>, Value) {
    let column = |values: &Value| -> Vec<Option<f64>> { values.as_array().into_iter().flatten().map(Value::as_f64).collect() };
    let mut columns = vec![numeric("Response", column(&input["response"])), numeric("Time", column(&input["time"]))];
    let mut settings = json!({ "response": 0, "time": 1, "batches": if input["random"] == true { "random" } else { "fixed" } });
    for key in ["lower", "upper", "change", "percent", "level", "alpha"] {
        settings[key] = input[key].clone();
    }
    if let Some(batches) = input["batch"].as_array() {
        let name = |k: &Value| k.as_u64().and_then(|k| input["names"][k as usize].as_str()).map(str::to_owned);
        columns.push(text("Batch", batches.iter().map(name).collect()));
        settings["batch"] = json!(2);
    }
    (columns, settings)
}

/// How far apart a stability study's two values at a path may be, given their size, whether its
/// batches are drawn at random, whether its shelf life is a percentile's and the largest response:
/// both sides find a percentile's bound by root finding, and the random batches' likelihood by
/// Newton's method (the engine in twice a double's digits, NumPy in a double's), so those are held
/// to 1e-9 of themselves; residuals about a line, to the size of what was measured.
fn stability_bound(path: &str, size: f64, random: bool, percentile: bool, largest: f64) -> Option<f64> {
    if path.contains("residuals") {
        Some(if random { 1e-10 } else { 1e-15 } * largest)
    } else if random {
        Some(1e-9 * size)
    } else {
        (percentile && ["life", "curve", "reach"].iter().any(|key| path.contains(key))).then_some(1e-11 * size)
    }
}

/// What is left of a stability study's differences once its own bounds are allowed, for the
/// examples' referee; another command's are left as they are.
pub fn slack(command: &str, input: &Value, found: Vec<Difference>) -> Vec<Difference> {
    if command != STABILITY {
        return found;
    }
    let largest = input["response"].as_array().into_iter().flatten().filter_map(Value::as_f64).fold(0.0_f64, |most, y| most.max(y.abs()));
    let (random, percentile) = (input["random"] == true, !input["percent"].is_null());
    let apart = |d: &Difference| {
        let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
        stability_bound(&d.path, a.abs().max(b.abs()), random, percentile, largest).is_none_or(|bound| !super::within(a, b, bound))
    };
    found.into_iter().filter(apart).collect()
}

fn stability(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let mut settings = over_defaults(STABILITY, settings);
    if settings["batch"].is_null() {
        settings["batch"] = json!(-1);
    }
    let largest = columns[0]
        .values
        .iter()
        .flatten()
        .filter_map(|cell| if let statlab_data::worksheet::Value::Number(y) = cell { Some(y.abs()) } else { None });
    let largest = largest.fold(0.0_f64, f64::max);
    let random = settings["batches"] == "random";
    let percentile = !settings["percent"].is_null();
    check(referee, STABILITY, columns, &settings, label, |path, size| stability_bound(path, size, random, percentile, largest))
}

fn stability_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("stability.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let (columns, settings) = stability_case(&case["input"]);
        if stability(referee, columns, &settings, case["label"].as_str().unwrap_or_default())? {
            checked += 1;
        }
    }
    super::check(checked >= 28, || format!("only {checked} reference studies were checked"))
}

/// A study's columns: batches of values about lines that start and fall a little differently.
struct Made {
    batches: usize,
    times: Vec<f64>,
    start: f64,
    slope: f64,
    shift: f64,
    tilt: f64,
    noise: f64,
    places: usize,
}

fn studied(r: &mut impl Random, made: &Made, gaps: f64) -> Vec<Column> {
    let mut normal = || (-2.0 * (1.0 - r.next()).ln()).sqrt() * (2.0 * std::f64::consts::PI * r.next()).cos();
    let (mut response, mut time, mut batch) = (vec![], vec![], vec![]);
    for k in 0..made.batches {
        let (shift, tilt) = (made.shift * normal(), made.tilt * normal());
        for t in &made.times {
            let y = made.start + shift + (made.slope + tilt) * t + made.noise * normal();
            response.push(Some(format!("{y:.*}", made.places).parse::<f64>().unwrap()));
            time.push(Some(*t));
            batch.push(Some(format!("Batch {}", k + 1)));
        }
    }
    for value in &mut response {
        if r.next() < gaps {
            *value = None;
        }
    }
    vec![numeric("Response", response), numeric("Time", time), text("Batch", batch)]
}

fn stability_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261229);
    let r = &mut random;
    let mut checked = 0;
    for k in 0..60 {
        let batches = if k % 3 == 0 { 4 + (r.next() * 7.0) as usize } else { 1 + (r.next() * 5.0) as usize };
        let times = pick(r, &[&[0.0, 3.0, 6.0, 9.0, 12.0, 18.0, 24.0][..], &[0.0, 1.0, 2.0, 3.0, 6.0][..], &[0.0, 6.0, 12.0][..]]).to_vec();
        let last = times[times.len() - 1];
        let start = typed(r, 80.0, 120.0);
        let made = Made {
            batches,
            slope: -typed(r, 1.0, 8.0) / last,
            start,
            shift: pick(r, &[0.0, 0.5, 1.5]),
            tilt: pick(r, &[0.0, 1.0, 2.0]) / last,
            noise: typed(r, 0.2, 1.0),
            places: 2,
            times,
        };
        let gaps = if r.next() < 0.3 { 0.1 } else { 0.0 };
        let columns = studied(r, &made, gaps);
        let taken_as_sample = k % 3 == 0;
        let both = r.next() < 0.3;
        let settings = json!({
            "response": 0, "time": 1, "batch": if batches > 1 || taken_as_sample { json!(2) } else { Value::Null },
            "batches": if taken_as_sample { "random" } else { "fixed" },
            "lower": start - typed(r, 5.0, 15.0), "upper": if both { json!(start + 6.0) } else { Value::Null },
            "change": pick(r, &["either", "falls", "rises"]),
            "percent": if taken_as_sample || r.next() < 0.3 { json!(pick(r, &[90.0, 95.0, 99.0])) } else { Value::Null },
            "level": pick(r, &[90.0, 95.0, 99.0]), "alpha": pick(r, &[0.05, 0.25]),
        });
        if stability(referee, columns, &settings, &format!("study {k}"))? {
            checked += 1;
        }
    }
    super::check(checked >= 50, || format!("only {checked} random studies were analyzed by both"))
}

fn stability_edges(referee: &mut Referee) -> Result<()> {
    let gap = f64::NAN;
    let made = |y: &[f64], x: &[f64], batch: &[&str]| {
        let some = |values: &[f64]| -> Vec<Option<f64>> { values.iter().map(|v| if v.is_nan() { None } else { Some(*v) }).collect() };
        vec![numeric("y", some(y)), numeric("x", some(x)), text("b", batch.iter().map(|b| Some((*b).to_owned())).collect())]
    };
    let fixed = |change: Value| {
        let mut base = json!({ "response": 0, "time": 1, "batch": 2, "lower": 90 });
        base.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
        base
    };
    let ab = ["a", "a", "a", "b", "b", "b"];
    let nine = ["a", "a", "a", "b", "b", "b", "c", "c", "c"];
    let y = [100.0, 98.5, 96.0, 99.0, 97.0, 95.5];
    let x = [0.0, 6.0, 12.0, 0.0, 6.0, 12.0];
    let grown: Vec<f64> = y.iter().map(|y| y + 1e9).collect();
    let tiny: Vec<f64> = y.iter().map(|y| y * 1e-150).collect();
    let late: Vec<f64> = x.iter().map(|x| x * 1e150).collect();
    let nine_y = [100.0, 98.0, 97.0, 101.0, 99.5, 97.5, 99.0, 97.5, 95.0];
    let nine_x = [0.0, 6.0, 12.0, 0.0, 6.0, 12.0, 0.0, 6.0, 12.0];
    for (what, columns, settings, analyzed) in [
        ("the fewest values", made(&y, &x, &ab), fixed(json!({})), true),
        ("two values a batch", made(&[100.0, 98.0, 99.0, 98.0], &[0.0, 6.0, 0.0, 6.0], &["a", "a", "b", "b"]), fixed(json!({})), false),
        ("one time in a batch", made(&y, &[0.0, 0.0, 0.0, 0.0, 6.0, 12.0], &ab), fixed(json!({})), false),
        ("a time below 0", made(&y, &[-1.0, 6.0, 12.0, 0.0, 6.0, 12.0], &ab), fixed(json!({})), false),
        ("a batch with no value", made(&[100.0, 98.5, 96.0, gap, gap, gap], &x, &ab), fixed(json!({})), true),
        ("no value", made(&[gap; 6], &x, &ab), fixed(json!({})), false),
        ("lines with no scatter", made(&[100.0, 98.0, 96.0, 99.0, 96.0, 93.0], &x, &ab), fixed(json!({})), true),
        (
            "lines with no scatter, 95% of the units",
            made(&[100.0, 98.0, 96.0, 99.0, 96.0, 93.0], &x, &ab),
            fixed(json!({ "percent": 95 })),
            true,
        ),
        ("every value alike", made(&[100.0; 6], &x, &ab), fixed(json!({})), true),
        ("outside from the start", made(&y, &x, &ab), fixed(json!({ "lower": 101 })), true),
        ("a billion off", made(&grown, &x, &ab), fixed(json!({ "lower": 1e9 + 90.0 })), true),
        ("values near 1e-148 and times near 1e151", made(&tiny, &late, &ab), fixed(json!({ "lower": 90e-150 })), true),
        ("values near 1e-148, 95% of the units", made(&tiny, &late, &ab), fixed(json!({ "lower": 90e-150, "percent": 95 })), true),
        ("two random batches", made(&y, &x, &ab), fixed(json!({ "batches": "random", "percent": 95 })), false),
        ("three random batches", made(&nine_y, &nine_x, &nine), fixed(json!({ "batches": "random", "percent": 90, "level": 90 })), true),
        (
            "random batches with no scatter",
            made(&[100.0, 98.0, 96.0, 99.0, 96.0, 93.0, 101.0, 100.0, 99.0], &nine_x, &nine),
            fixed(json!({ "batches": "random", "percent": 95 })),
            false,
        ),
    ] {
        let got = stability(referee, columns, &settings, what)?;
        super::check(got == analyzed, || format!("{what}: analyzed {got}, expected {analyzed}"))?;
    }
    Ok(())
}
