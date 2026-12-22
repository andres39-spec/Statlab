//! Analyze Taguchi design: the Show-code Python, which works out each run's signal-to-noise ratio
//! and fits the linear models exactly in fractions, against the Rust engine, on the reference
//! cases, seeded random orthogonal arrays (every array, signal and noise level, with text levels,
//! missing values and zeros) and the edges: every run alike, an exact additive ratio, and values
//! near 1e±200 and a billion off.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::doe_taguchi::TaguchiArray;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, ColumnType, Value as Cell};
use statlab_report::scripts::analyses::analysis_run;

use super::{Referee, Verdict, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("analyze Taguchi design: the reference cases", references),
    ("analyze Taguchi design: 40 seeded random arrays", random),
    ("analyze Taguchi design: alike runs, an exact model, far values", edges),
];

const COMMAND: &str = "stat.doe.taguchi.analyze";
const SIGNALS: [&str; 4] = ["larger", "smaller", "nominal", "nominalSd"];

/// The responses (one column for each noise condition) and each factor's level in each row,
/// from 0, as numbers or as text.
struct Data {
    responses: Vec<Vec<Option<f64>>>,
    factors: Vec<Vec<Option<usize>>>,
    text: bool,
}

/// Values in decibels or in the response's units, which cancel toward 0 where the levels agree.
fn in_units(path: &str) -> bool {
    [".coefficient", ".se", ".s", ".prediction", ".grand", ".sn", ".mean", ".sd"].iter().any(|key| path.ends_with(key))
        || path.contains(".levels[")
        || path.contains(".delta[")
}

/// Sums of squares and mean squares.
fn in_squared_units(path: &str) -> bool {
    [".ss", ".ms", ".seqSs"].iter().any(|key| path.ends_with(key))
}

/// Whether both engines gave a result; an error if they disagree beyond what exact fractions
/// against double-double allow.
fn fit(referee: &mut Referee, data: &Data, signal: &str, alpha: f64, label: &str) -> Result<bool> {
    let mut columns: Vec<Column> =
        data.responses.iter().enumerate().map(|(i, values)| numeric(&format!("Y{}", i + 1), values.clone())).collect();
    for (f, of) in data.factors.iter().enumerate() {
        let name = format!("F{}", f + 1);
        columns.push(if data.text {
            Column {
                name,
                kind: ColumnType::Text,
                values: of.iter().map(|level| level.map(|l| Cell::Text(format!("L{}", l + 1)))).collect(),
            }
        } else {
            numeric(&name, of.iter().map(|level| level.map(|l| 10.0 * (l + 1) as f64)).collect())
        });
    }
    let responses: Vec<usize> = (0..data.responses.len()).collect();
    let factors: Vec<usize> = (data.responses.len()..data.responses.len() + data.factors.len()).collect();
    let settings = json!({ "responses": responses, "factors": factors, "signal": signal, "alpha": alpha });
    let worksheet = sheet(columns);
    read(&worksheet, &settings, label)?;
    // The ratios are in decibels: what limits them is the sums inside the logarithm, kept to a
    // unit in the last place; the response tables average them, and their models fit them.
    let scale = data.responses.iter().flatten().flatten().fold(0.0f64, |most, v| most.max(v.abs())).max(1.0);
    let decibels = 200.0f64.max(20.0 * scale.log10().abs());
    match referee.verdict(COMMAND, &worksheet, &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let units = scale.max(decibels);
                    let floor = if in_units(&d.path) {
                        1e-12 * units
                    } else if in_squared_units(&d.path) {
                        // A sum of squared deviations of values known to a unit in their last
                        // place is off by about ε·largest·√SS, which is all there is where the
                        // ratios sit far from 0 (near ±4000 dB for values near 1e∓200).
                        1e-24 * units * units + 1e-12 * units * a.abs().max(b.abs()).sqrt()
                    } else if d.path.ends_with(".t") || d.path.ends_with(".f") {
                        1e-9
                    } else {
                        return true;
                    };
                    !super::within(a, b, floor)
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

/// The engine's result read as the app reads it, into a result it can show.
fn read(worksheet: &statlab_data::worksheet::Worksheet, settings: &Value, label: &str) -> Result<()> {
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

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("taguchi.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let data = Data {
            responses: input["responses"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|column| column.as_array().into_iter().flatten().map(Value::as_f64).collect())
                .collect(),
            factors: input["factors"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|factor| factor["of"].as_array().into_iter().flatten().map(|l| l.as_u64().map(|l| l as usize)).collect())
                .collect(),
            text: checked % 2 == 1,
        };
        let signal = input["signal"].as_str().unwrap_or("larger");
        let alpha = input["alpha"].as_f64().unwrap_or(0.05);
        if fit(referee, &data, signal, alpha, label)? {
            checked += 1;
        }
    }
    if checked < 20 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

/// A normal draw from the sum of 12 uniforms.
fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261222);
    for n in 0..40 {
        let array = TaguchiArray::ALL[n % TaguchiArray::ALL.len()];
        // The larger arrays' exact refits take a while in fractions, so they hold fewer factors.
        let most = if array.runs() > 27 { 6 } else { 10 };
        let table = array.table();
        let k = (2 + n % 5).min(array.columns()).min(most);
        let signal = SIGNALS[n % 4];
        let noise_columns = if signal.starts_with("nominal") { 2 + n % 3 } else { 1 + n % 3 };
        let decimals = [1, 2, 3][(random.next() * 3.0).floor() as usize];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let base = [50.0, 5.0, 1200.0][n % 3];
        let effects: Vec<Vec<f64>> = (0..k).map(|_| (0..3).map(|_| (random.next() - 0.5) * base * 0.2).collect()).collect();
        let spread: Vec<f64> = (0..k).map(|_| random.next() * 0.5).collect();
        let noise = [0.02, 0.1, 0.3][(random.next() * 3.0).floor() as usize];
        let mut data = Data { responses: vec![Vec::new(); noise_columns], factors: vec![Vec::new(); k], text: n % 3 == 1 };
        for run in &table {
            let mut truth = base;
            let mut scatter = noise;
            for (f, row) in effects.iter().enumerate() {
                let level = usize::from(run[f]);
                truth += row[level.min(2)];
                scatter *= 1.0 + spread[f] * level as f64;
                data.factors[f].push(Some(level));
            }
            for column in &mut data.responses {
                column.push(Some(round(truth * (1.0 + scatter * normal(&mut random) * 0.1))));
            }
        }
        if n % 7 == 3 {
            data.responses[0][1] = None;
            data.factors[0][2] = None;
        }
        if n % 9 == 4 && signal == "larger" {
            data.responses[0][3] = Some(0.0);
        }
        let alpha = [0.05, 0.1, 0.01][n % 3];
        let label = format!("random array {n} ({}, {k} factors, {noise_columns} responses, {signal})", array.label());
        fit(referee, &data, signal, alpha, &label)?;
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let table = TaguchiArray::L9.table();
    let factors: Vec<Vec<Option<usize>>> = (0..4).map(|f| table.iter().map(|run| Some(usize::from(run[f]))).collect()).collect();
    let make = |responses: Vec<Vec<f64>>| Data {
        responses: responses.into_iter().map(|column| column.into_iter().map(Some).collect()).collect(),
        factors: factors.clone(),
        text: false,
    };
    let alike = vec![vec![7.5; 9], vec![7.5; 9], vec![7.6; 9]];
    for signal in SIGNALS {
        fit(referee, &make(alike.clone()), signal, 0.05, &format!("every run alike, {signal}"))?;
    }
    // Results whose smaller-is-better ratio is exactly additive in three factors.
    let additive: Vec<Vec<f64>> = (0..2)
        .map(|c| table.iter().map(|run| 2f64.powi(i32::from(run[0]) - i32::from(run[1]) + i32::from(run[2])) * (1.0 + c as f64)).collect())
        .collect();
    fit(referee, &make(additive), "smaller", 0.05, "an additive ratio")?;
    let wobble = [0.3, -0.1, 0.2, -0.4, 0.1, 0.0, -0.2, 0.25, -0.15];
    for (scale, shift, label) in
        [(1e200, 0.0, "values near 1e200"), (1e-200, 0.0, "values near 1e-200"), (1.0, 1e9, "values a billion off")]
    {
        let responses: Vec<Vec<f64>> = (0..3)
            .map(|c| {
                table
                    .iter()
                    .enumerate()
                    .map(|(i, run)| shift + scale * (10.0 + f64::from(run[0]) - 0.5 * f64::from(run[1]) + wobble[(i + c) % 9]))
                    .collect()
            })
            .collect();
        for signal in SIGNALS {
            if !fit(referee, &make(responses.clone()), signal, 0.05, &format!("{label}, {signal}"))? {
                return Err(format!("{label}: both engines refused it"));
            }
        }
    }
    Ok(())
}
