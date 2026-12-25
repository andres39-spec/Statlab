//! Moving average, single and double exponential smoothing (P9): the Show-code Python against the
//! Rust engine, on the reference cases, seeded random series (wandering, trending, seasonal and
//! noisy; every length, centered or not; weights optimal and given; forecasts from the last period
//! and from earlier ones) and the edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::Worksheet;
use statlab_report::scripts::analyses::analysis_run;

use super::{Referee, Verdict, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("Moving average and exponential smoothing: the reference cases", references),
    ("Moving average and exponential smoothing: 150 seeded random series", random),
    ("Moving average and exponential smoothing: the edges", edges),
];

fn command(method: &str) -> &'static str {
    match method {
        "moving-average" => "stat.time-series.moving-average",
        "single" => "stat.time-series.single-exponential",
        _ => "stat.time-series.double-exponential",
    }
}

/// The series' spread, the scale of its fits' errors.
fn spread(values: &[Option<f64>]) -> f64 {
    let finite: Vec<f64> = values.iter().flatten().copied().collect();
    let (low, high) = finite.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &x| (l.min(x), h.max(x)));
    if finite.is_empty() { 0.0 } else { high - low }
}

/// Whether both engines gave a result; an error if they disagree beyond rounding. Each one-period
/// error is a value less its fit, so it keeps 12 digits of the series' spread rather than of
/// itself; so do the trends and the measures of accuracy built from the errors. Everything else
/// is held to 12 significant digits of its own size.
fn check(referee: &mut Referee, method: &str, values: Vec<Option<f64>>, settings: &Value, label: &str) -> Result<bool> {
    let scale = spread(&values);
    let worksheet = sheet(vec![numeric("Series", values)]);
    let command = command(method);
    read(command, &worksheet, settings, label)?;
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let size = a.abs().max(b.abs());
                    let squared = ["msd", "sse"].iter().any(|key| d.path.contains(key));
                    let errors = ["residuals", "trend", "initialTrend", "mad"].iter().any(|key| d.path.contains(key));
                    let allowed = if squared {
                        1e-12 * size.max(2.0 * size.sqrt() * scale)
                    } else if errors {
                        1e-12 * size.max(scale)
                    } else {
                        1e-12 * size
                    };
                    !super::within(a, b, allowed)
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

/// The engine's result read as the app reads it, into a result it can show.
fn read(command: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    let run =
        analysis_run(command, worksheet, settings, DEFAULT_REGIONAL, &natural_compare).map_err(|error| format!("{label}: {error}"))?;
    let Ok(output) = statlab_engine::run(&run.command, &run.input.to_string()) else { return Ok(()) };
    let value = json::parse(&output).map_err(|error| format!("{label}: {error}"))?;
    let status = run.finished_status(Some(&value));
    match json::get(Some(&status), "state") {
        Some(json::Js::String(state)) if state == "done" => Ok(()),
        _ => Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status))),
    }
}

/// The dialog's settings for a method.
fn settings(method: &str, length: usize, centered: bool, weights: Option<(f64, f64)>, forecasts: usize, origin: Option<usize>) -> Value {
    let mut s = json!({ "column": 0, "forecasts": forecasts, "origin": origin });
    if method == "moving-average" {
        s["length"] = json!(length);
        s["centered"] = json!(centered);
    } else {
        s["optimal"] = json!(weights.is_none());
        let (alpha, gamma) = weights.unwrap_or((0.2, 0.2));
        s["alpha"] = json!(alpha);
        if method == "double" {
            s["gamma"] = json!(gamma);
        }
    }
    s
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("smoothing.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let method = input["method"].as_str().unwrap_or_default();
        let values: Vec<Option<f64>> = input["values"].as_array().ok_or("no values")?.iter().map(Value::as_f64).collect();
        let weights = (input["optimal"] != json!(true) && method != "moving-average")
            .then(|| (input["alpha"].as_f64().unwrap_or(0.2), input["gamma"].as_f64().unwrap_or(0.2)));
        let s = settings(
            method,
            input["length"].as_u64().unwrap_or(3) as usize,
            input["centered"] == json!(true),
            weights,
            input["forecasts"].as_u64().unwrap_or(0) as usize,
            input["origin"].as_u64().map(|o| o as usize),
        );
        if check(referee, method, values, &s, label)? {
            checked += 1;
        }
    }
    if checked < 30 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-12), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

/// A seeded series: a level that wanders, a trend, a season of 12 and noise, in a few sizes.
fn series(random: &mut impl Random, n: usize, kind: usize) -> Vec<Option<f64>> {
    let scale = [1.0, 0.01, 300.0, 1e5, 1e-4][kind % 5];
    let center = [20.0, 3.0, 1.0, 50.0, 1000.0][kind % 5] * scale;
    let slope = if kind % 3 == 1 { scale * (random.next() - 0.3) } else { 0.0 };
    let season = if kind % 4 == 2 { scale * 3.0 * random.next() } else { 0.0 };
    let wander = scale * random.next();
    let noise = scale * (0.2 + random.next());
    let mut level = center;
    (0..n)
        .map(|t| {
            level += wander * normal(random) * 0.3;
            let x = level + slope * t as f64 + season * (std::f64::consts::TAU * t as f64 / 12.0).sin() + noise * normal(random);
            Some((x / scale * 1e4).round() / 1e4 * scale)
        })
        .collect()
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20270105);
    let mut checked = 0;
    for k in 0..150 {
        let method = ["moving-average", "single", "double"][k % 3];
        let n = match k % 5 {
            0 => 4 + (random.next() * 8.0) as usize,
            1 => 12 + (random.next() * 40.0) as usize,
            2 => 60 + (random.next() * 200.0) as usize,
            _ => 20 + (random.next() * 80.0) as usize,
        };
        let values = series(&mut random, n, k / 3);
        let length = 1 + (random.next() * (n as f64 - 1.0).min(14.0)) as usize;
        let centered = k % 4 == 0;
        let weights = (k % 2 == 1).then(|| (0.02 + 0.98 * random.next(), 0.02 + 0.98 * random.next()));
        let forecasts = (random.next() * 15.0) as usize;
        let first = if method == "moving-average" { length } else { 1 };
        let origin = (k % 6 == 5).then(|| first + (random.next() * (n - first) as f64) as usize);
        let s = settings(method, length, centered, weights, forecasts, origin);
        if check(referee, method, values, &s, &format!("random {method} {k} ({n} values)"))? {
            checked += 1;
        }
    }
    if checked < 150 {
        return Err(format!("only {checked} random series were checked"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&x| Some(x)).collect::<Vec<_>>();
    let wander = [3.0, 4.5, 4.0, 6.0, 5.5, 7.0, 6.5, 8.0, 9.5, 9.0, 10.5, 12.0];
    let shifted = |offset: f64, factor: f64| some(&wander.map(|x| offset + factor * x));
    for method in ["moving-average", "single", "double"] {
        let given = (method != "moving-average").then_some((0.4, 0.3));
        for (label, values) in [
            ("a billion off", shifted(1e9, 1.0)),
            ("near 1e140", shifted(0.0, 1e140)),
            ("near 1e-140", shifted(0.0, 1e-140)),
            ("a billion off in steps of 1e-6", shifted(1e9, 1e-6)),
        ] {
            for weights in [None, given] {
                let s = settings(method, 3, false, weights, 4, None);
                check(referee, method, values.clone(), &s, &format!("{method} {label} {weights:?}"))?;
            }
        }
        let fewest = some(&[2.0, 5.0, 4.0, 7.0]);
        check(referee, method, fewest.clone(), &settings(method, 3, false, None, 3, None), &format!("{method}: the fewest values"))?;
        check(referee, method, fewest[..2].to_vec(), &settings(method, 3, false, None, 3, None), &format!("{method}: too few"))?;
        let constant = some(&[5.0; 10]);
        check(referee, method, constant.clone(), &settings(method, 3, false, given, 2, None), &format!("{method}: a constant series"))?;
        check(referee, method, constant, &settings(method, 3, false, None, 2, None), &format!("{method}: a constant series, optimal"))?;
        let zeros = some(&[0.0, 2.0, 0.0, 3.0, 1.0, 0.0, 4.0, 2.0]);
        check(referee, method, zeros, &settings(method, 2, true, given, 1, Some(5)), &format!("{method}: zeros, from period 5"))?;
        let missing = vec![Some(1.0), None, Some(3.0), Some(4.0), Some(2.0)];
        check(referee, method, missing, &settings(method, 2, false, given, 1, None), &format!("{method}: a missing value"))?;
    }
    let line = some(&[1.0, 3.0, 5.0, 7.0, 9.0, 11.0, 13.0]);
    check(referee, "double", line.clone(), &settings("double", 3, false, Some((0.5, 0.5)), 3, None), "double: a straight line")?;
    check(referee, "double", line, &settings("double", 3, false, None, 3, None), "double: a straight line, optimal")?;
    check(referee, "single", some(&wander), &settings("single", 3, false, Some((1.0, 1.0)), 3, None), "single: weight 1")?;
    check(referee, "double", some(&wander), &settings("double", 3, false, Some((1.0, 1.0)), 3, None), "double: weights 1")?;
    // Weights of 0: the level, or the trend, never moves from its start.
    check(referee, "single", some(&wander), &settings("single", 3, false, Some((0.0, 0.0)), 3, None), "single: weight 0")?;
    check(referee, "double", some(&wander), &settings("double", 3, false, Some((0.0, 0.0)), 3, None), "double: weights 0")?;
    check(referee, "double", some(&wander), &settings("double", 3, false, Some((0.0, 0.6)), 3, None), "double: level weight 0")?;
    check(referee, "double", some(&wander), &settings("double", 3, false, Some((0.4, 0.0)), 3, None), "double: trend weight 0")?;
    check(referee, "moving-average", some(&wander), &settings("moving-average", 12, false, None, 2, None), "moving average: length n")?;
    check(
        referee,
        "moving-average",
        some(&wander),
        &settings("moving-average", 13, false, None, 2, None),
        "moving average: longer than n",
    )?;
    check(
        referee,
        "moving-average",
        some(&wander),
        &settings("moving-average", 4, true, None, 0, Some(4)),
        "centered even, from the first",
    )?;
    Ok(())
}
