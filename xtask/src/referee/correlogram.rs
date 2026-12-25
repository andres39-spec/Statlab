//! Autocorrelation, partial autocorrelation and cross correlation (P9): the Show-code Python against
//! the Rust engine, on the reference cases, seeded random series (white noise, AR(1) and AR(2)
//! processes, trends with a season, with and without differences, default and given lags, empty
//! cells at the ends, pairs of series where one leads the other) and the edges.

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
    ("Correlograms: the reference cases", references),
    ("Correlograms: 90 seeded random series", random),
    ("Correlograms: the edges", edges),
];

const ACF: &str = "stat.time-series.autocorrelation";
const PACF: &str = "stat.time-series.partial-autocorrelation";
const CCF: &str = "stat.time-series.cross-correlation";

/// Whether both engines gave a result; an error if they disagree beyond rounding. A correlation, its
/// t and its partial correlations are held to 1e-12 of their scale, 1 (a correlation that is 0 in
/// exact arithmetic comes out as rounding either side); Ljung and Box's p-value, SciPy's
/// `gammaincc` against the engine's incomplete gamma function, to 1e-12 of itself or 1e-300.
fn check(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    read(command, &worksheet, settings, label)?;
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let size = a.abs().max(b.abs());
                    let correlation = [".r", ".phi", ".t"].iter().any(|end| d.path.ends_with(end));
                    let allowed = if correlation { 1e-12 * size.max(1.0) } else { 1e-12 * size.max(1e-300) };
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

fn floats(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|v| v.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

fn auto(values: Vec<Option<f64>>, lags: Value, difference: f64) -> (Vec<Column>, Value) {
    (vec![numeric("Series", values)], json!({ "column": 0, "lags": lags, "difference": difference }))
}

fn cross(x: Vec<Option<f64>>, y: Vec<Option<f64>>, lags: Value, difference: f64) -> (Vec<Column>, Value) {
    (vec![numeric("First", x), numeric("Second", y)], json!({ "x": 0, "y": 1, "lags": lags, "difference": difference }))
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("correlogram.json")?;
    let mut checked = 0;
    for (kind, command) in [("autocorrelation", ACF), ("partial", PACF)] {
        for case in refs[kind].as_array().ok_or("no cases")? {
            let input = &case["input"];
            let (columns, settings) = auto(floats(&input["values"]), input["lags"].clone(), input["difference"].as_f64().unwrap_or(0.0));
            if check(referee, command, columns, &settings, case["name"].as_str().unwrap_or_default())? {
                checked += 1;
            }
        }
    }
    for case in refs["cross"].as_array().ok_or("no cases")? {
        let input = &case["input"];
        let (columns, settings) =
            cross(floats(&input["x"]), floats(&input["y"]), input["lags"].clone(), input["difference"].as_f64().unwrap_or(0.0));
        if check(referee, CCF, columns, &settings, case["name"].as_str().unwrap_or_default())? {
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

/// A seeded series of one of five kinds, rounded to a few decimals as readings are.
fn series(random: &mut impl Random, kind: usize, n: usize, scale: f64, center: f64) -> Vec<f64> {
    let mut out = Vec::with_capacity(n);
    let (mut a, mut b) = (0.0, 0.0);
    let phi = 0.2 + 0.7 * random.next();
    for t in 0..n {
        let e = normal(random);
        let x = match kind {
            0 => e,
            1 => {
                a = phi * a + e;
                a
            }
            2 => {
                let next = 0.6 * a - 0.3 * b + e;
                b = a;
                a = next;
                a
            }
            3 => 0.05 * t as f64 + 2.0 * (std::f64::consts::TAU * t as f64 / 12.0).sin() + 0.5 * e,
            _ => {
                a = e - 0.7 * b;
                b = e;
                a
            }
        };
        out.push(((center + scale * x) / scale * 1e3).round() / 1e3 * scale);
    }
    out
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261224);
    for k in 0..60 {
        let n = 5 + (random.next() * 250.0).floor() as usize;
        let scale = [1.0, 0.01, 1000.0, 1e-6][k % 4];
        let center = [0.0, 50.0, 1e6, 3.0][k % 4] * scale;
        let values = series(&mut random, k % 5, n, scale, center);
        let mut cells: Vec<Option<f64>> = values.into_iter().map(Some).collect();
        if k % 7 == 3 {
            cells.insert(0, None);
            cells.push(None);
        }
        let difference = match k % 6 {
            4 if n > 20 => 12.0,
            5 => 1.0,
            _ => 0.0,
        };
        let usable = n.saturating_sub(difference as usize);
        let lags = if k % 3 == 0 && usable > 2 { json!(1 + (random.next() * (usable / 2) as f64).floor() as usize) } else { Value::Null };
        let command = if k % 2 == 0 { ACF } else { PACF };
        let (columns, settings) = auto(cells, lags, difference);
        check(referee, command, columns, &settings, &format!("random correlogram {k}"))?;
    }
    for k in 0..30 {
        let n = 6 + (random.next() * 150.0).floor() as usize;
        let lead = (random.next() * 5.0).floor() as usize;
        let driver = series(&mut random, k % 3, n + lead, 1.0, 10.0);
        let y: Vec<Option<f64>> = (0..n).map(|t| Some(((3.0 * driver[t] + normal(&mut random)) * 1e3).round() / 1e3)).collect();
        let x: Vec<Option<f64>> = (0..n).map(|t| Some(driver[t + lead])).collect();
        let difference = if k % 4 == 3 { 1.0 } else { 0.0 };
        let lags = if k % 3 == 0 { json!(1 + (random.next() * (n / 2) as f64).floor() as usize) } else { Value::Null };
        let (columns, settings) = cross(x, y, lags, difference);
        check(referee, CCF, columns, &settings, &format!("random cross correlation {k}"))?;
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let wavy: Vec<f64> = (0..40).map(|t| ((t * 7 % 11) as f64) - 5.0 + 0.1 * t as f64).collect();
    for (label, values) in [
        ("three values", some(&[1.0, 3.0, 2.0])),
        ("a billion off", wavy.iter().map(|v| Some(1e9 + v)).collect()),
        ("near 1e150", wavy.iter().map(|v| Some(1e150 * v)).collect()),
        ("near 1e-150", wavy.iter().map(|v| Some(1e-150 * v)).collect()),
        ("near 1e300", wavy.iter().map(|v| Some(1e300 * v)).collect()),
        ("near the largest double", some(&[1e308, -1e308, 1.7e308, -0.5e308, 0.9e308, -1.6e308, 1.2e308])),
        ("a constant", some(&[4.0; 10])),
        ("a gap inside", vec![Some(1.0), Some(2.0), None, Some(4.0), Some(3.0)]),
        ("two values", some(&[1.0, 2.0])),
        ("no values", vec![None, None]),
    ] {
        for command in [ACF, PACF] {
            let (columns, settings) = auto(values.clone(), Value::Null, 0.0);
            check(referee, command, columns, &settings, &format!("{command} {label}"))?;
        }
    }
    for (label, lags, difference) in [
        ("the most lags", json!(20), 0.0),
        ("too many lags", json!(21), 0.0),
        ("lags of 0", json!(0), 0.0),
        ("lags of 2.5", json!(2.5), 0.0),
    ] {
        let (columns, settings) = auto(some(&wavy), lags, difference);
        check(referee, ACF, columns, &settings, label)?;
    }
    let line: Vec<f64> = (0..20).map(|t| 2.0 * t as f64).collect();
    let (columns, settings) = auto(some(&line), Value::Null, 1.0);
    check(referee, ACF, columns, &settings, "differences all the same")?;
    let (columns, settings) = auto(some(&wavy[..5]), Value::Null, 3.0);
    check(referee, PACF, columns, &settings, "too few values for the differences")?;
    let (columns, settings) = auto(some(&[1.7e308, -1.7e308, 1.0, 2.0]), Value::Null, 1.0);
    check(referee, ACF, columns, &settings, "differences past the largest double")?;
    let shifted: Vec<f64> = wavy.iter().skip(2).chain(wavy.iter().take(2)).copied().collect();
    for (label, x, y) in [
        ("cross: three values", some(&[1.0, 3.0, 2.0]), some(&[2.0, 1.0, 5.0])),
        ("cross: a billion off", wavy.iter().map(|v| Some(1e9 + v)).collect(), shifted.iter().map(|v| Some(1e9 - v)).collect()),
        (
            "cross: near 1e150 and 1e-150",
            wavy.iter().map(|v| Some(1e150 * v)).collect(),
            shifted.iter().map(|v| Some(1e-150 * v)).collect(),
        ),
        ("cross: different lengths", some(&wavy), some(&shifted[..30])),
        ("cross: a constant", some(&wavy), some(&[2.0; 40])),
        ("cross: near the largest double", wavy.iter().map(|v| Some(1.5e307 * v)).collect(), some(&shifted)),
    ] {
        let (columns, settings) = cross(x, y, Value::Null, 0.0);
        check(referee, CCF, columns, &settings, label)?;
    }
    Ok(())
}
