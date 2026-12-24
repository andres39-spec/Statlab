//! The measurement agreement plot and the realistic tolerance parallelogram (P5): the Show-code
//! Python against the Rust engine, on the reference cases, seeded random studies (every band, rising
//! and falling lines, one or both limits, bands wider than the specification, missing values) and
//! the edges (identical readings, a constant difference, a flat line, values near 1e±150 and a
//! billion off).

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
    ("Measurement agreement plot and tolerance parallelogram: the reference cases", references),
    ("Measurement agreement plot and tolerance parallelogram: 80 seeded random studies", random),
    ("Measurement agreement plot and tolerance parallelogram: the edges", edges),
];

const AGREEMENT: &str = "stat.dominant-cause.measurement-agreement";
const PARALLELOGRAM: &str = "stat.dominant-cause.tolerance-parallelogram";

fn largest(column: &Column) -> f64 {
    column
        .values
        .iter()
        .filter_map(|cell| match cell {
            Some(statlab_data::worksheet::Value::Number(x)) => Some(x.abs()),
            _ => None,
        })
        .fold(0.0f64, f64::max)
}

/// Whether both engines gave a result; an error if they disagree beyond rounding. Values in the
/// data's units are held to 12 digits of the data's largest size, since both sides work from
/// departures from the first value; ratios, t and p to 12 digits of themselves, but where a
/// difference of nearly equal readings carries their rounding (t, the ratios, the bias's bounds)
/// relative to the spread it is divided by.
fn check(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    read(command, &worksheet, settings, label)?;
    let scale = worksheet.columns.iter().map(largest).fold(0.0f64, f64::max);
    let x_scale = largest(&worksheet.columns[0]);
    let y_scale = worksheet.columns.get(1).map_or(scale, largest);
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let size = a.abs().max(b.abs());
                    let path = d.path.as_str();
                    let allowed = if ["ratio", "Ratio", "share", "rSq", "rangeRatio", "sdRatio", "shareM", "bandShare"]
                        .iter()
                        .any(|k| path.contains(k))
                    {
                        1e-10 * size.max(1.0)
                    } else if path.ends_with("t") || path.ends_with("tSlope") || path.ends_with("p") || path.ends_with("pSlope") {
                        1e-9 * size.max(1e-300)
                    } else if command == PARALLELOGRAM && ["slope", "seSlope", "multiplier"].iter().any(|k| path.ends_with(k)) {
                        1e-10 * size
                    } else if command == PARALLELOGRAM && ["xMean", "xMin", "xMax", "low", "high"].iter().any(|k| path.ends_with(k)) {
                        1e-10 * x_scale.max(size)
                    } else if command == PARALLELOGRAM {
                        1e-11 * y_scale.max(size)
                    } else {
                        1e-12 * scale.max(size)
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

fn floats(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|v| v.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

fn agreement(first: Vec<Option<f64>>, second: Vec<Option<f64>>, band: &str, level: f64, guide: f64) -> (Vec<Column>, Value) {
    (
        vec![numeric("First", first), numeric("Second", second)],
        json!({ "first": 0, "second": 1, "band": band, "level": level, "guide": guide }),
    )
}

fn parallelogram(
    x: Vec<Option<f64>>,
    y: Vec<Option<f64>>,
    lsl: Option<f64>,
    usl: Option<f64>,
    band: &str,
    k: f64,
    level: f64,
) -> (Vec<Column>, Value) {
    (
        vec![numeric("Cause", x), numeric("Output", y)],
        json!({ "x": 0, "y": 1, "lsl": lsl, "usl": usl, "band": band, "k": k, "level": level }),
    )
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("agreement-tolerance.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let (command, (columns, settings)) = if case["command"] == "agreement" {
            (
                AGREEMENT,
                agreement(
                    floats(&input["first"]),
                    floats(&input["second"]),
                    input["band"].as_str().unwrap_or("range"),
                    input["level"].as_f64().unwrap_or(0.95),
                    input["guide"].as_f64().unwrap_or(6.0),
                ),
            )
        } else {
            (
                PARALLELOGRAM,
                parallelogram(
                    floats(&input["x"]),
                    floats(&input["y"]),
                    input["lsl"].as_f64(),
                    input["usl"].as_f64(),
                    input["band"].as_str().unwrap_or("sigma"),
                    input["k"].as_f64().unwrap_or(3.0),
                    input["level"].as_f64().unwrap_or(0.95),
                ),
            )
        };
        if check(referee, command, columns, &settings, label)? {
            checked += 1;
        }
    }
    if checked < 20 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-12), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261224);
    for n in 0..40 {
        let parts = 3 + (random.next() * 50.0).floor() as usize;
        let center: f64 = [25.0, 0.012, 480.0, -3.0][n % 4];
        let spread = center.abs() * [0.002, 0.1, 0.01, 0.05][n % 4];
        let noise = spread * [0.05, 0.3, 0.01, 1.0][n % 4];
        let bias = noise * [0.0, 0.5, 2.0, -1.0][(n / 4) % 4];
        let decimals = [4, 5, 1, 3][n % 4];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let (mut first, mut second) = (Vec::new(), Vec::new());
        for _ in 0..parts {
            let part = center + spread * normal(&mut random);
            first.push(Some(round(part + noise * normal(&mut random))));
            second.push(Some(round(part + bias + noise * normal(&mut random))));
        }
        if n % 7 == 3 && parts > 4 {
            second[1] = None;
        }
        let band = if n % 2 == 0 { "range" } else { "sd" };
        let (columns, settings) = agreement(first, second, band, [0.95, 0.9, 0.99, 0.8][n % 4], [6.0, 4.0, 10.0][n % 3]);
        check(referee, AGREEMENT, columns, &settings, &format!("random agreement {n} ({parts} parts, {band})"))?;
    }
    for n in 0..40 {
        let pairs = 3 + (random.next() * 40.0).floor() as usize;
        let x0: f64 = [180.0, 2.5, 0.04, 1200.0][n % 4];
        let dx = x0 * [0.05, 0.3, 0.2, 0.01][n % 4];
        let slope: f64 = [0.01, -2.0, 150.0, -0.004][n % 4] * if n % 8 >= 4 { -1.0 } else { 1.0 };
        let y0 = [25.0, 10.0, 6.0, 3.3][n % 4];
        let scatter = (slope * dx).abs() * [0.1, 0.4, 0.02, 1.5][(n / 4) % 4];
        let decimals = [3, 2, 4, 5][n % 4];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let (mut x, mut y) = (Vec::new(), Vec::new());
        for _ in 0..pairs {
            let xi = round(x0 + dx * (random.next() * 2.0 - 1.0));
            x.push(Some(xi));
            y.push(Some(round(y0 + slope * (xi - x0) + scatter * normal(&mut random))));
        }
        if n % 9 == 5 && pairs > 4 {
            y[0] = None;
        }
        let width = (slope * dx).abs() * [1.5, 3.0, 0.5, 6.0][n % 4];
        let (lsl, usl) = match n % 3 {
            0 => (Some(y0 - width / 2.0), Some(y0 + width / 2.0)),
            1 => (None, Some(y0 + width / 3.0)),
            _ => (Some(y0 - width / 3.0), None),
        };
        let band = ["sigma", "enclose", "prediction"][n % 3];
        let (columns, settings) = parallelogram(x, y, lsl, usl, band, [3.0, 2.0, 2.5][n % 3], [0.95, 0.9, 0.99][n % 3]);
        check(referee, PARALLELOGRAM, columns, &settings, &format!("random parallelogram {n} ({pairs} pairs, {band})"))?;
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let wobble = [0.3, -0.1, 0.2, -0.4, 0.1, 0.0, -0.2, 0.25, -0.15, 0.35, -0.3, 0.05];
    for (scale, shift, label) in
        [(1e140, 0.0, "near 1e140"), (1e-150, 0.0, "near 1e-150"), (1.0, 1e9, "a billion off"), (1e150, 0.0, "past 1e150, refused by both")]
    {
        let first: Vec<Option<f64>> =
            wobble.iter().enumerate().map(|(i, w)| Some(shift + scale * (20.0 + i as f64 * 0.1 + 0.01 * w))).collect();
        let second: Vec<Option<f64>> =
            wobble.iter().enumerate().map(|(i, w)| Some(shift + scale * (20.0 + i as f64 * 0.1 - 0.008 * w + 0.002))).collect();
        for band in ["range", "sd"] {
            let (columns, settings) = agreement(first.clone(), second.clone(), band, 0.95, 6.0);
            check(referee, AGREEMENT, columns, &settings, &format!("agreement {label}, {band}"))?;
        }
        let x: Vec<Option<f64>> = (0..12).map(|i| Some(shift + scale * (2.0 + 0.1 * i as f64))).collect();
        let y: Vec<Option<f64>> = (0..12).map(|i| Some(shift + scale * (10.0 + 0.5 * i as f64 + 0.05 * wobble[i]))).collect();
        for band in ["sigma", "enclose", "prediction"] {
            let (columns, settings) =
                parallelogram(x.clone(), y.clone(), Some(shift + scale * 10.5), Some(shift + scale * 15.0), band, 3.0, 0.95);
            check(referee, PARALLELOGRAM, columns, &settings, &format!("parallelogram {label}, {band}"))?;
        }
    }
    // Identical readings, and a constant difference: no width, no spread of the differences.
    let first: Vec<Option<f64>> = (0..10).map(|i| Some(5.0 + 0.1 * i as f64)).collect();
    let (columns, settings) = agreement(first.clone(), first.clone(), "range", 0.95, 6.0);
    check(referee, AGREEMENT, columns, &settings, "identical readings")?;
    let shifted: Vec<Option<f64>> = (0..10).map(|i| Some(5.5 + 0.1 * i as f64)).collect();
    let (columns, settings) = agreement(first.clone(), shifted, "sd", 0.95, 6.0);
    check(referee, AGREEMENT, columns, &settings, "a constant difference")?;
    // The fewest parts, and parts that are all alike.
    let (columns, settings) = agreement(vec![Some(1.0), Some(2.0), Some(3.0)], vec![Some(1.1), Some(1.9), Some(3.05)], "range", 0.95, 6.0);
    check(referee, AGREEMENT, columns, &settings, "three parts")?;
    let (columns, settings) =
        agreement(vec![Some(4.0); 6], vec![Some(4.1), Some(3.9), Some(4.0), Some(4.2), Some(3.8), Some(4.0)], "sd", 0.9, 6.0);
    check(referee, AGREEMENT, columns, &settings, "parts all alike")?;
    // A flat line, inside and past the limits; a band wider than the specification; an exact line.
    let x: Vec<Option<f64>> = (0..5).map(|i| Some(1.0 + i as f64)).collect();
    let flat = vec![Some(5.1), Some(4.9), Some(5.0), Some(4.9), Some(5.1)];
    for (lsl, usl, label) in [(Some(4.0), Some(6.0), "a flat line inside"), (Some(4.95), None, "a flat line past its limit")] {
        let (columns, settings) = parallelogram(x.clone(), flat.clone(), lsl, usl, "sigma", 3.0, 0.95);
        check(referee, PARALLELOGRAM, columns, &settings, label)?;
    }
    let y: Vec<Option<f64>> = (0..12).map(|i| Some(10.0 + 0.5 * i as f64 + 2.0 * wobble[i])).collect();
    let xs: Vec<Option<f64>> = (0..12).map(|i| Some(i as f64)).collect();
    let (columns, settings) = parallelogram(xs.clone(), y, Some(12.0), Some(13.0), "sigma", 3.0, 0.95);
    check(referee, PARALLELOGRAM, columns, &settings, "a band wider than the specification")?;
    let exact: Vec<Option<f64>> = (0..12).map(|i| Some(3.0 - 0.25 * i as f64)).collect();
    let (columns, settings) = parallelogram(xs, exact, Some(0.0), Some(2.0), "prediction", 3.0, 0.95);
    check(referee, PARALLELOGRAM, columns, &settings, "an exact falling line")?;
    Ok(())
}
