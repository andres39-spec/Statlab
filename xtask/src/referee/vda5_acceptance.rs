//! The VDA 5 study and the acceptance control chart (P8f): the Show-code Python against the Rust
//! engine, on the reference cases, seeded random studies and charts (budgets of every kind with
//! and without readings of a reference, either limit or a tolerance; subgroups of one size, of
//! several sizes by an ID column and a subgroup per row, σ given or by each estimate, with and
//! without p₂) and the edges.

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
    ("VDA 5 study and acceptance control chart: the reference cases", references),
    ("VDA 5 study and acceptance control chart: 80 seeded random settings", random),
    ("VDA 5 study and acceptance control chart: the edges", edges),
];

const VDA5: &str = "stat.quality.gage.vda-5";
const CHART: &str = "stat.control-charts.acceptance";

/// Whether both engines gave a result; an error if they disagree beyond rounding. The means and
/// limits are in the data's units, held relative to the largest value; each mean's fraction beyond
/// the specification is Φ of a difference that carries the rounding of the mean, which Φ's slope
/// can raise a thousandfold in the far tail.
fn check(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    read(command, &worksheet, settings, label)?;
    let scale = worksheet
        .columns
        .iter()
        .flat_map(|column| column.values.iter())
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
                    let allowed = if d.path.contains("beyond") {
                        1e-9 * size.max(1e-300)
                    } else if command == CHART {
                        1e-12 * scale.max(size)
                    } else {
                        1e-11 * size.max(1e-300)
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

/// A VDA 5 case's worksheet and settings, as the dialog would fill them in.
fn vda5_case(input: &Value) -> (Vec<Column>, Value) {
    let readings = input.get("readings").filter(|value| value.is_array());
    let columns = vec![numeric("Readings", readings.map(floats).unwrap_or_else(|| vec![Some(1.0)]))];
    let settings = json!({
        "components": input["components"].as_array().cloned().unwrap_or_default().into_iter().map(|mut c| {
            if c.get("k").is_none() { c["k"] = Value::Null; }
            c
        }).collect::<Vec<_>>(),
        "readings": if readings.is_some() { 0 } else { -1 },
        "reference": input.get("reference").cloned().unwrap_or(Value::Null),
        "lsl": input.get("lsl").cloned().unwrap_or(Value::Null),
        "usl": input.get("usl").cloned().unwrap_or(Value::Null),
        "tolerance": input.get("tolerance").cloned().unwrap_or(Value::Null),
        "k": input.get("k").cloned().unwrap_or(json!(2)),
        "qMsLimit": input.get("qMsLimit").cloned().unwrap_or(json!(0.15)),
        "qMpLimit": input.get("qMpLimit").cloned().unwrap_or(json!(0.30)),
        "resolutionLimit": input.get("resolutionLimit").cloned().unwrap_or(json!(0.05)),
    });
    (columns, settings)
}

/// A chart's subgroups as one column with an ID column, or one column of single values.
fn chart_columns(subgroups: &[Vec<Option<f64>>]) -> (Vec<Column>, Value) {
    if subgroups.iter().all(|group| group.len() == 1) {
        let values = subgroups.iter().map(|group| group[0]).collect();
        return (vec![numeric("X", values)], json!({ "kind": "number", "value": 1 }));
    }
    let (mut values, mut ids) = (Vec::new(), Vec::new());
    for (i, group) in subgroups.iter().enumerate() {
        for value in group {
            values.push(*value);
            ids.push(Some((i + 1) as f64));
        }
    }
    (vec![numeric("X", values), numeric("ID", ids)], json!({ "kind": "column", "column": 1 }))
}

fn chart_case(input: &Value) -> (Vec<Column>, Value) {
    let subgroups: Vec<Vec<Option<f64>>> = input["subgroups"].as_array().into_iter().flatten().map(floats).collect();
    let (columns, subgroup) = chart_columns(&subgroups);
    let settings = json!({
        "columns": [0],
        "layout": "column",
        "subgroup": subgroup,
        "lsl": input.get("lsl").cloned().unwrap_or(Value::Null),
        "usl": input.get("usl").cloned().unwrap_or(Value::Null),
        "sigma": input.get("sigma").cloned().unwrap_or(Value::Null),
        "sigmaMethod": input.get("sigmaMethod").cloned().unwrap_or(json!("pooled")),
        "p1": input["p1"],
        "alpha": input["alpha"],
        "p2": input.get("p2").cloned().unwrap_or(Value::Null),
        "beta": input.get("beta").cloned().unwrap_or(json!(0.1)),
    });
    (columns, settings)
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("vda5-acceptance.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let (command, (columns, settings)) = if case["command"] == "vda5" { (VDA5, vda5_case(input)) } else { (CHART, chart_case(input)) };
        if check(referee, command, columns, &settings, label)? {
            checked += 1;
        }
    }
    if checked < 18 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-12), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

const KINDS: [&str; 5] = ["standard", "expanded", "rectangular", "resolution", "repeatability"];
const METHODS: [&str; 3] = ["pooled", "sbar", "rbar"];

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261224);
    for n in 0..40 {
        let scale = [1.0, 0.001, 50.0][n % 3];
        let count = 1 + (random.next() * 8.0).floor() as usize;
        let components: Vec<Value> = (0..count)
            .map(|i| {
                let kind = KINDS[(random.next() * 5.0).floor() as usize];
                json!({
                    "name": format!("C{}", i + 1),
                    "stage": if i == 0 || random.next() < 0.5 { "ms" } else { "mp" },
                    "kind": kind,
                    "value": ((random.next() * 2.0 * scale) * 1e4).round() / 1e4,
                    "k": if kind == "expanded" { json!([2.0, 2.58, 3.0][n % 3]) } else { Value::Null },
                })
            })
            .collect();
        let with_readings = n % 3 == 1;
        let reference = 20.0 * scale;
        let readings: Vec<Option<f64>> =
            (0..(5 + n % 20)).map(|_| Some(((reference + scale * (0.3 * normal(&mut random) + 0.1)) * 1e4).round() / 1e4)).collect();
        let tolerance = scale * [20.0, 40.0, 10.0, 100.0][n % 4];
        let (lsl, usl, tol) = match n % 3 {
            0 => (json!(reference - tolerance / 2.0), json!(reference + tolerance / 2.0), Value::Null),
            1 => (Value::Null, json!(reference + tolerance / 2.0), json!(tolerance)),
            _ => (Value::Null, Value::Null, json!(tolerance)),
        };
        let settings = json!({
            "components": components,
            "readings": if with_readings { 0 } else { -1 },
            "reference": if with_readings { json!(reference) } else { Value::Null },
            "lsl": lsl, "usl": usl, "tolerance": tol,
            "k": ([2.0, 3.0, 1.96, 2.0][n % 4]),
            "qMsLimit": ([0.15, 0.1, 0.2][n % 3]), "qMpLimit": ([0.3, 0.25, 0.4][n % 3]), "resolutionLimit": 0.05,
        });
        check(referee, VDA5, vec![numeric("Readings", readings)], &settings, &format!("random VDA 5 study {n}"))?;
    }
    for n in 0..40 {
        let count = 8 + (random.next() * 30.0).floor() as usize;
        let size = [1, 4, 5, 3, 8][n % 5];
        let center = [10.0, 250.0, 0.5][n % 3];
        let spread = center * [0.002, 0.01, 0.005][n % 3];
        let decimals = [2, 3, 4][n % 3];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let shift_at = (random.next() * count as f64) as usize;
        let shift = spread * (random.next() * 2.0 - 1.0) * 3.0;
        let mut subgroups: Vec<Vec<Option<f64>>> = (0..count)
            .map(|i| {
                let size = if size > 1 && n % 2 == 1 { size - (i % 3).min(size - 2) } else { size };
                (0..size).map(|_| Some(round(center + if i >= shift_at { shift } else { 0.0 } + spread * normal(&mut random)))).collect()
            })
            .collect();
        if n % 7 == 3 && size > 1 {
            subgroups[2][0] = None;
        }
        let (columns, subgroup) = chart_columns(&subgroups);
        let (lsl, usl) = match n % 3 {
            0 => (json!(center - 8.0 * spread), json!(center + 8.0 * spread)),
            1 => (Value::Null, json!(center + 6.0 * spread)),
            _ => (json!(center - 7.0 * spread), Value::Null),
        };
        let p1 = [0.001, 0.0027, 0.01, 0.0001][n % 4];
        let settings = json!({
            "columns": [0], "layout": "column", "subgroup": subgroup, "lsl": lsl, "usl": usl,
            "sigma": if n % 5 == 2 { json!(spread) } else { Value::Null },
            "sigmaMethod": METHODS[n % 3],
            "p1": p1, "alpha": ([0.05, 0.01, 0.1][n % 3]),
            "p2": if n % 2 == 0 { json!(p1 * [10.0, 20.0, 5.0][n % 3]) } else { Value::Null },
            "beta": ([0.1, 0.05, 0.2][n % 3]),
        });
        check(referee, CHART, columns, &settings, &format!("random acceptance chart {n} ({count} subgroups of {size})"))?;
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let wobble = [0.3, -0.1, 0.2, -0.4, 0.1, 0.0, -0.2, 0.25, -0.15, 0.35, -0.3, 0.05];
    for (scale, shift, label) in [(1e150, 0.0, "near 1e150"), (1e-150, 0.0, "near 1e-150"), (1.0, 1e9, "a billion off")] {
        let readings: Vec<Option<f64>> = wobble.iter().map(|w| Some(shift + scale * (20.0 + 0.01 * w))).collect();
        let settings = json!({
            "components": [
                { "name": "Calibration", "stage": "ms", "kind": "expanded", "value": scale * 0.004, "k": 2 },
                { "name": "Step", "stage": "ms", "kind": "resolution", "value": scale * 0.001, "k": null },
                { "name": "Operators", "stage": "mp", "kind": "standard", "value": scale * 0.003, "k": null },
            ],
            "readings": 0, "reference": shift + scale * 20.0,
            "lsl": shift + scale * 19.9, "usl": shift + scale * 20.1, "tolerance": null,
            "k": 2, "qMsLimit": 0.15, "qMpLimit": 0.3, "resolutionLimit": 0.05,
        });
        check(referee, VDA5, vec![numeric("Readings", readings.clone())], &settings, &format!("VDA 5 study {label}"))?;
        for size in [1usize, 4] {
            let values: Vec<Option<f64>> =
                (0..wobble.len() * size).map(|i| Some(shift + scale * (10.0 + 0.1 * wobble[(i * 7 + i / size) % wobble.len()]))).collect();
            let settings = json!({
                "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": size },
                "lsl": shift + scale * 8.5, "usl": shift + scale * 11.5, "sigma": null, "sigmaMethod": "pooled",
                "p1": 0.001, "alpha": 0.05, "p2": 0.02, "beta": 0.1,
            });
            check(referee, CHART, vec![numeric("X", values)], &settings, &format!("acceptance chart {label}, size {size}"))?;
        }
    }
    // No variation within the subgroups, and limits closer than the acceptable fraction allows.
    let flat = vec![Some(5.0); 12];
    let settings = json!({
        "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": 3 },
        "lsl": 4.0, "usl": 6.0, "sigma": null, "sigmaMethod": "pooled", "p1": 0.001, "alpha": 0.05, "p2": null, "beta": 0.1,
    });
    check(referee, CHART, vec![numeric("X", flat)], &settings, "acceptance chart with no variation")?;
    let settings = json!({
        "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": 1 },
        "lsl": 9.99, "usl": 10.01, "sigma": 1.0, "sigmaMethod": "pooled", "p1": 0.001, "alpha": 0.05, "p2": null, "beta": 0.1,
    });
    check(referee, CHART, vec![numeric("X", vec![Some(10.0); 6])], &settings, "acceptance chart, a process not capable")?;
    Ok(())
}
