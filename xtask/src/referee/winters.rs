//! Winters' method (P9): the Show-code Python against the Rust engine, on the reference cases,
//! seeded random series (monthly, quarterly and weekly cycles, both models, any weights, the search
//! for the weights, origins inside the series, empty cells after the last value and every level)
//! and the edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Worksheet};
use statlab_report::scripts::analyses::analysis_run;

use super::{Referee, Verdict, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("Winters' method: the reference cases", references),
    ("Winters' method: 60 seeded random series", random),
    ("Winters' method: the edges", edges),
];

const WINTERS: &str = "stat.time-series.winters";

/// Whether both engines gave a result; an error if they disagree beyond rounding. The Show-code
/// Python repeats the engine's arithmetic step for step, so they agree to the last digit but where
/// a residual, a trend or an additive seasonal component nearly cancels: those are held to the
/// size of the values instead of their own.
fn check(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let size = columns[0].values.iter().filter_map(|v| match v {
        Some(statlab_data::worksheet::Value::Number(x)) => Some(x.abs()),
        _ => None,
    });
    let size = size.fold(0.0_f64, f64::max);
    let worksheet = sheet(columns);
    read(&worksheet, settings, label)?;
    match referee.verdict(WINTERS, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let mut scale = a.abs().max(b.abs()).max(1e-300);
                    if ["residuals", "trend", "seasonal"].iter().any(|key| d.path.contains(key)) {
                        scale = scale.max(size);
                    }
                    !super::within(a, b, 1e-12 * scale)
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

/// The engine's result read as the app reads it, into a result it can show.
fn read(worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    let run =
        analysis_run(WINTERS, worksheet, settings, DEFAULT_REGIONAL, &natural_compare).map_err(|error| format!("{label}: {error}"))?;
    let Ok(output) = statlab_engine::run(&run.command, &run.input.to_string()) else { return Ok(()) };
    let value = json::parse(&output).map_err(|error| format!("{label}: {error}"))?;
    let status = run.finished_status(Some(&value));
    match json::get(Some(&status), "state") {
        Some(json::Js::String(state)) if state == "done" => Ok(()),
        _ => Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status))),
    }
}

#[allow(clippy::too_many_arguments)]
fn settings(
    length: usize,
    model: &str,
    weights: [f64; 3],
    optimize: bool,
    forecasts: usize,
    origin: Option<usize>,
    confidence: f64,
) -> Value {
    json!({
        "column": 0, "length": length, "model": model, "level": weights[0], "trend": weights[1], "seasonal": weights[2],
        "optimize": optimize, "forecasts": forecasts, "origin": origin, "confidence": confidence,
    })
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("winters.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let get = |key: &str, default: f64| input.get(key).and_then(Value::as_f64).unwrap_or(default);
        let values: Vec<Option<f64>> = input["values"].as_array().ok_or("no values")?.iter().map(Value::as_f64).collect();
        let s = settings(
            input["length"].as_u64().unwrap_or(2) as usize,
            input["model"].as_str().unwrap_or("multiplicative"),
            [get("level", 0.2), get("trend", 0.2), get("seasonal", 0.2)],
            case["optimize"] == json!(true),
            input.get("forecasts").and_then(Value::as_u64).unwrap_or(0) as usize,
            input.get("origin").and_then(Value::as_u64).map(|o| o as usize),
            get("confidence", 0.95),
        );
        if check(referee, vec![numeric("Series", values)], &s, label)? {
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

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(19600401);
    let mut checked = 0;
    for n in 0..60 {
        let length = [12, 4, 7, 52, 2, 3][n % 6];
        let seasons = 2 + (random.next() * 4.0).floor() as usize;
        let count = length * seasons + (random.next() * length as f64).floor() as usize;
        let multiplicative = n % 2 == 0;
        let scale = [1.0, 1000.0, 0.01, 1e6, 3.0][n % 5];
        let base = scale * (50.0 + 50.0 * random.next());
        let slope = scale * (random.next() - 0.3);
        let amplitude = 0.1 + 0.4 * random.next();
        let pattern: Vec<f64> = (0..length).map(|_| normal(&mut random)).collect();
        let mut values: Vec<Option<f64>> = (0..count)
            .map(|t| {
                let level = base + slope * t as f64;
                let season = pattern[t % length];
                let noise = 0.05 * scale * 10.0 * normal(&mut random);
                let y = if multiplicative {
                    level * (1.0 + amplitude * season / 3.0) + noise
                } else {
                    level + amplitude * scale * 10.0 * season + noise
                };
                // Written to two decimals in the data's own scale, as a worksheet holds them.
                Some(((y / scale) * 100.0).round() / 100.0 * scale)
            })
            .collect();
        if multiplicative && values.iter().any(|v| v.is_some_and(|y| y <= 0.0)) {
            values.iter_mut().for_each(|v| *v = v.map(|y| y.abs() + scale));
        }
        if n % 7 == 3 {
            values.extend([None, None]);
        }
        let weights =
            [(random.next() * 100.0).round() / 100.0, (random.next() * 100.0).round() / 100.0, (random.next() * 100.0).round() / 100.0];
        let optimize = n % 10 == 4;
        let forecasts = (random.next() * 2.5 * length as f64).floor() as usize;
        let origin = if n % 4 == 1 { Some(2 * length + (random.next() * (count - 2 * length) as f64).floor() as usize) } else { None };
        let confidence = [0.95, 0.9, 0.99, 0.8, 0.999][n % 5];
        let s =
            settings(length, if multiplicative { "multiplicative" } else { "additive" }, weights, optimize, forecasts, origin, confidence);
        if check(referee, vec![numeric("Series", values)], &s, &format!("random series {n}"))? {
            checked += 1;
        }
    }
    if checked < 60 {
        return Err(format!("only {checked} of 60 random series were checked"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let series = |values: Vec<f64>| vec![numeric("Series", values.into_iter().map(Some).collect())];
    let base: Vec<f64> = (0..16).map(|t| 100.0 + 3.0 * t as f64 + [5.0, -2.0, 8.0, -11.0][t % 4]).collect();
    let mult = |weights: [f64; 3], forecasts| settings(4, "multiplicative", weights, false, forecasts, None, 0.95);
    let add = |weights: [f64; 3], forecasts| settings(4, "additive", weights, false, forecasts, None, 0.95);
    // Values far from 0 against their spread, and near the ends of the doubles.
    check(referee, series(base.iter().map(|y| 1e9 + y).collect()), &add([0.2; 3], 4), "a billion off, additive")?;
    check(referee, series(base.iter().map(|y| 1e9 + y).collect()), &mult([0.2; 3], 4), "a billion off, multiplicative")?;
    check(referee, series(base.iter().map(|y| y * 1e150).collect()), &mult([0.3, 0.1, 0.4], 4), "near 1e150")?;
    check(referee, series(base.iter().map(|y| y * 1e-150).collect()), &add([0.3, 0.1, 0.4], 4), "near 1e-150")?;
    check(referee, series(base.iter().map(|y| y * 1e-300).collect()), &mult([0.2; 3], 2), "near 1e-300")?;
    // Constant, the fewest values, the weights at their ends and the search.
    check(referee, series(vec![7.5; 8]), &mult([0.2; 3], 3), "a constant series, multiplicative")?;
    check(referee, series(vec![-3.25; 8]), &add([0.2; 3], 3), "a constant series, additive")?;
    check(referee, series(vec![0.0; 8]), &add([0.2; 3], 3), "a series of zeros, additive")?;
    check(referee, series(base[..8].to_vec()), &mult([1.0, 0.0, 1.0], 8), "the fewest values")?;
    check(referee, series(base.clone()), &add([0.0; 3], 4), "every weight 0")?;
    check(referee, series(base.clone()), &settings(4, "multiplicative", [0.2; 3], true, 4, Some(12), 0.9), "the search from an origin")?;
    check(referee, series(vec![0.0; 8]), &settings(4, "additive", [0.2; 3], true, 2, None, 0.95), "the search on zeros")?;
    // What both refuse.
    let refused = |referee: &mut Referee, columns: Vec<Column>, s: &Value, label: &str| -> Result<()> {
        if check(referee, columns, s, label)? { Err(format!("{label}: both gave a result")) } else { Ok(()) }
    };
    let mut gap: Vec<Option<f64>> = base.iter().copied().map(Some).collect();
    gap[5] = None;
    refused(referee, vec![numeric("Series", gap)], &mult([0.2; 3], 2), "a gap")?;
    refused(referee, series(base[..7].to_vec()), &mult([0.2; 3], 2), "too few values")?;
    let mut negative = base.clone();
    negative[3] = -1.0;
    refused(referee, series(negative), &mult([0.2; 3], 2), "a negative value, multiplicative")?;
    refused(referee, series(base.clone()), &settings(4, "multiplicative", [0.2; 3], false, 2, Some(17), 0.95), "an origin past the end")?;
    let falling: Vec<f64> = (0..8).map(|t| if t < 4 { 400.0 - 100.0 * t as f64 } else { 1.0 }).collect();
    refused(referee, series(falling), &mult([0.2; 3], 2), "a trend line below 0")?;
    Ok(())
}
