//! The multi-vari chart and the variability chart (P5): the Show-code Python against the Rust
//! engine, on the reference cases, seeded random studies (one to four factors, nested and crossed,
//! balanced and not, means and medians, missing cells and values) and the edges (values near
//! 1e±140 and a billion off, one value a cell, no spread, text levels).

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Worksheet};
use statlab_report::scripts::analyses::analysis_run;

use super::{Referee, Verdict, none, numeric, reference, sheet, texts};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("Multi-vari and variability charts: the reference cases", references),
    ("Multi-vari and variability charts: 80 seeded random studies", random),
    ("Multi-vari and variability charts: the edges", edges),
];

const MULTI_VARI: &str = "stat.quality.multi-vari";
const VARIABILITY: &str = "stat.quality.variability";

/// Whether both engines gave a result; an error if they disagree beyond rounding. Means, medians,
/// ranges and standard deviations are held to 12 digits of the data's largest size (they are
/// worked from departures from the first value, which both sides take alike); the variance
/// components, solved by differences of mean squares, to 1e-10 of the total.
fn check(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    read(command, &worksheet, settings, label)?;
    let response = settings["response"].as_u64().unwrap_or(0) as usize;
    let scale = worksheet.columns[response]
        .values
        .iter()
        .filter_map(|cell| match cell {
            Some(statlab_data::worksheet::Value::Number(x)) => Some(x.abs()),
            _ => None,
        })
        .fold(0.0f64, f64::max);
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let size = a.abs().max(b.abs());
                    let allowed = if d.path.contains("share") {
                        1e-10
                    } else if d.path.contains("components") {
                        1e-10 * size.max(scale * scale * 1e-6)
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

/// A study as worksheet columns (the response, then each factor's level numbered from 1) and the
/// settings the dialog would give.
fn study(levels: usize, rows: &[Vec<usize>], values: &[Option<f64>], command: &str, option: &str, sd_chart: bool) -> (Vec<Column>, Value) {
    let mut columns = vec![numeric("Y", values.to_vec())];
    for factor in 0..levels {
        columns.push(numeric(&format!("F{}", factor + 1), rows.iter().map(|row| Some((row[factor] + 1) as f64)).collect()));
    }
    let factors: Vec<usize> = (1..=levels).collect();
    let settings = if command == MULTI_VARI {
        json!({ "response": 0, "factors": factors, "center": option })
    } else {
        json!({ "response": 0, "factors": factors, "model": option, "sdChart": sd_chart })
    };
    (columns, settings)
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("multi-vari.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let rows: Vec<Vec<usize>> = input["rows"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|row| row.as_array().into_iter().flatten().filter_map(|l| l.as_u64().map(|l| l as usize)).collect())
            .collect();
        let values: Vec<Option<f64>> = input["values"].as_array().into_iter().flatten().map(Value::as_f64).collect();
        let k = input["levels"].as_array().map_or(0, Vec::len);
        let (command, option) = match input.get("model").and_then(Value::as_str) {
            Some(model) => (VARIABILITY, model.to_owned()),
            None => (MULTI_VARI, input.get("center").and_then(Value::as_str).unwrap_or("mean").to_owned()),
        };
        let (columns, settings) = study(k, &rows, &values, command, &option, true);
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

/// Every combination of the levels, the first factor slowest, `repeats` times each.
fn layout(levels: &[usize], repeats: usize) -> Vec<Vec<usize>> {
    let mut rows = vec![Vec::new()];
    for &count in levels {
        rows = rows.into_iter().flat_map(|row| (0..count).map(move |l| [row.clone(), vec![l]].concat())).collect();
    }
    rows.into_iter().flat_map(|row| std::iter::repeat_n(row, repeats)).collect()
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261224);
    for n in 0..80 {
        let k = 1 + n % 4;
        let levels: Vec<usize> = (0..k).map(|_| 2 + (random.next() * if k > 2 { 3.0 } else { 5.0 }).floor() as usize).collect();
        let repeats = 1 + (random.next() * 3.0).floor() as usize;
        let mut rows = layout(&levels, repeats);
        // Effects for each factor's levels, nested in the levels before it.
        let center: f64 = [20.0, 0.005, 3500.0, -12.0][n % 4];
        let spread = center.abs() * [0.001, 0.05, 0.0002, 0.01][n % 4];
        let effects: Vec<f64> = (0..rows.len() * 4).map(|_| spread * normal(&mut random)).collect();
        let decimals = [3, 6, 1, 2][n % 4];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let mut values: Vec<Option<f64>> = rows
            .iter()
            .map(|row| {
                let mut key = 0usize;
                let mut value = center;
                for (f, &l) in row.iter().enumerate() {
                    key = key * 7 + l + 1;
                    value += effects[(key * 31 + f) % effects.len()];
                }
                Some(round(value + spread * normal(&mut random)))
            })
            .collect();
        // Unbalance a third of them: drop a few rows, blank a value.
        if n % 3 == 2 && rows.len() > 6 {
            let drop = (random.next() * rows.len() as f64) as usize;
            rows.remove(drop);
            values.remove(drop);
            values[0] = None;
        }
        // Shuffle the rows, which the chart must not depend on.
        for i in (1..rows.len()).rev() {
            let j = (random.next() * (i + 1) as f64) as usize;
            rows.swap(i, j);
            values.swap(i, j);
        }
        let (command, option) = match n % 5 {
            0 | 2 => (MULTI_VARI, "mean"),
            1 => (MULTI_VARI, "median"),
            3 => (VARIABILITY, "crossed"),
            _ => (VARIABILITY, "nested"),
        };
        let (columns, settings) = study(k, &rows, &values, command, option, n % 2 == 0);
        check(referee, command, columns, &settings, &format!("random study {n} ({command} {option}, levels {levels:?} × {repeats})"))?;
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let wobble = [0.3, -0.1, 0.2, -0.4, 0.1, 0.0, -0.2, 0.25, -0.15, 0.35, -0.3, 0.05];
    let rows = layout(&[3, 2], 2);
    for (scale, shift, label) in [(1e140, 0.0, "near 1e140"), (1e-140, 0.0, "near 1e-140"), (1.0, 1e9, "a billion off")] {
        let values: Vec<Option<f64>> =
            rows.iter().enumerate().map(|(i, row)| Some(shift + scale * (10.0 + row[0] as f64 * 0.2 + wobble[i % wobble.len()]))).collect();
        for (command, option) in [(MULTI_VARI, "mean"), (VARIABILITY, "crossed"), (VARIABILITY, "nested")] {
            let (columns, settings) = study(2, &rows, &values, command, option, true);
            check(referee, command, columns, &settings, &format!("{command} {option} {label}"))?;
        }
    }
    // One value a cell: no error to measure against.
    let single = layout(&[4, 3], 1);
    let values: Vec<Option<f64>> = single.iter().enumerate().map(|(i, _)| Some(5.0 + wobble[i % wobble.len()])).collect();
    for (command, option) in [(MULTI_VARI, "median"), (VARIABILITY, "crossed"), (VARIABILITY, "nested")] {
        let (columns, settings) = study(2, &single, &values, command, option, true);
        check(referee, command, columns, &settings, &format!("{command} {option} with one value a cell"))?;
    }
    // No spread at all.
    let flat = vec![Some(7.25); rows.len()];
    for (command, option) in [(MULTI_VARI, "mean"), (VARIABILITY, "crossed")] {
        let (columns, settings) = study(2, &rows, &flat, command, option, true);
        check(referee, command, columns, &settings, &format!("{command} {option} with no spread"))?;
    }
    // Text levels, sorted as the worksheet sorts them, and one factor alone.
    let hours = ["Hour 10", "Hour 9", "Hour 11", "Hour 9", "Hour 10", "Hour 11", "Hour 9", "Hour 10", "Hour 11"];
    let values: Vec<Option<f64>> = (0..9).map(|i| Some(25.0 + 0.001 * (i * 7 % 5) as f64)).collect();
    let columns = vec![numeric("Y", values), texts("Hour", &hours.map(Some))];
    for (command, settings) in [
        (MULTI_VARI, json!({ "response": 0, "factors": [1], "center": "mean" })),
        (VARIABILITY, json!({ "response": 0, "factors": [1], "model": "nested", "sdChart": false })),
    ] {
        check(referee, command, columns.clone(), &settings, &format!("{command} by text levels"))?;
    }
    // A factor with one level: it and the interactions it enters have no degrees of freedom and
    // are left out, the rest solved without them (Part 99.45% of the reviewer's study, not 0%).
    for (shape, repeats) in [(vec![1, 3], 2), (vec![1, 3], 1), (vec![2, 1, 3], 2), (vec![3, 1, 2], 2), (vec![2, 3, 1], 3)] {
        let rows = layout(&shape, repeats);
        let values: Vec<Option<f64>> = rows
            .iter()
            .enumerate()
            .map(|(i, row)| Some(1.0 + 9.5 * row[shape.len() - 1] as f64 + 0.5 * row[0] as f64 + wobble[i % wobble.len()]))
            .collect();
        for (command, option) in [(MULTI_VARI, "mean"), (VARIABILITY, "crossed"), (VARIABILITY, "nested")] {
            let (columns, settings) = study(shape.len(), &rows, &values, command, option, true);
            check(referee, command, columns, &settings, &format!("{command} {option}, levels {shape:?}, {repeats} a cell"))?;
        }
    }
    // A crossed model with an empty combination: no components, both sides alike.
    let mut gappy = layout(&[3, 3], 2);
    gappy.retain(|row| row != &vec![2, 2]);
    let values: Vec<Option<f64>> = gappy.iter().enumerate().map(|(i, row)| Some(1.0 + row[1] as f64 + wobble[i % wobble.len()])).collect();
    let (columns, settings) = study(2, &gappy, &values, VARIABILITY, "crossed", true);
    check(referee, VARIABILITY, columns, &settings, "a crossed study with an empty cell")?;
    Ok(())
}
