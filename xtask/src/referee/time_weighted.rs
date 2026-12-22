//! The time-weighted control charts (moving average, EWMA and CUSUM): the Show-code Python against
//! the Rust engine, on the reference cases, seeded random worksheets (individual values and
//! subgroups of one size or several, one column in subgroups or a subgroup per row, given and
//! estimated targets and standard deviations, every way of estimating σ, missing values and
//! shifts that set off the charts) and the edges: values near 1e±150 and a billion off.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::Column;
use statlab_report::scripts::analyses::analysis_run;

use super::{Referee, Verdict, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("time-weighted charts: the reference cases", references),
    ("time-weighted charts: 60 seeded random worksheets", random),
    ("time-weighted charts: far values", edges),
];

const CHARTS: [&str; 3] = ["moving-average", "ewma", "cusum"];
const METHODS: [&str; 3] = ["pooled", "sbar", "rbar"];

fn command(chart: &str) -> String {
    format!("stat.control-charts.time-weighted.{chart}")
}

/// Whether both engines gave a result; an error if they disagree beyond rounding. The points,
/// limits and sums are in the data's units; the CUSUM's sums carry a rounding of each step's
/// standardized departure, so they are held relative to the largest of them.
fn chart(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let name = settings["chart"].as_str().unwrap_or("ewma").to_owned();
    let command = command(&name);
    let worksheet = sheet(columns);
    read(&command, &worksheet, settings, label)?;
    let scale = worksheet
        .columns
        .iter()
        .flat_map(|column| column.values.iter())
        .filter_map(|cell| match cell {
            Some(statlab_data::worksheet::Value::Number(x)) => Some(x.abs()),
            _ => None,
        })
        .fold(0.0f64, f64::max);
    match referee.verdict(&command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    // Every value in the data's units is a sum of a few hundred terms each known to
                    // a unit in its last place.
                    !super::within(a, b, 1e-12 * scale.max(a.abs()).max(b.abs()))
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

/// The engine's result read as the app reads it, into a result it can show.
fn read(command: &str, worksheet: &statlab_data::worksheet::Worksheet, settings: &Value, label: &str) -> Result<()> {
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

/// The settings of one chart, with each chart's own numbers from the input.
fn settings_of(input: &Value, columns: Value, layout: &str, size: f64) -> Value {
    let mut settings = json!({
        "chart": input["chart"],
        "columns": columns,
        "layout": layout,
        "subgroup": { "kind": "number", "value": size },
        "target": input["target"],
        "sigma": input["sigma"],
        "sigmaMethod": input.get("sigmaMethod").cloned().unwrap_or(json!("pooled")),
    });
    for key in ["span", "lambda", "width", "k", "h"] {
        if let Some(value) = input.get(key).filter(|value| !value.is_null()) {
            settings[key] = value.clone();
        }
    }
    settings
}

/// One column in subgroups of a size, from subgroups that all have it; else a subgroup per row.
fn columns_of(subgroups: &[Vec<Option<f64>>]) -> (Vec<Column>, Value, &'static str, f64) {
    let size = subgroups.first().map_or(1, Vec::len);
    if subgroups.iter().all(|group| group.len() == size) && size == 1 {
        let values = subgroups.iter().map(|group| group[0]).collect();
        (vec![numeric("X", values)], json!([0]), "column", 1.0)
    } else {
        let width = subgroups.iter().map(Vec::len).max().unwrap_or(1);
        let columns: Vec<Column> = (0..width)
            .map(|c| numeric(&format!("X{}", c + 1), subgroups.iter().map(|group| group.get(c).copied().flatten()).collect()))
            .collect();
        (columns, json!((0..width).collect::<Vec<_>>()), "rows", 1.0)
    }
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("time-weighted.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let subgroups: Vec<Vec<Option<f64>>> = input["subgroups"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|group| group.as_array().into_iter().flatten().map(Value::as_f64).collect())
            .collect();
        let (columns, chosen, layout, size) = columns_of(&subgroups);
        if chart(referee, columns, &settings_of(input, chosen, layout, size), label)? {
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
    let mut random = create_random(20261223);
    for n in 0..60 {
        let name = CHARTS[n % 3];
        let count = 12 + (random.next() * 40.0).floor() as usize;
        let size = [1, 1, 4, 5, 3][n % 5];
        let decimals = [1, 2, 3][(random.next() * 3.0).floor() as usize];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let center = [10.0, 250.0, 0.5][n % 3];
        let spread = center * [0.02, 0.05, 0.1][(random.next() * 3.0).floor() as usize];
        let shift_at = (random.next() * count as f64) as usize;
        let shift = if n % 4 == 0 { 0.0 } else { spread * (random.next() * 2.0 - 1.0) * 1.5 };
        let mut values: Vec<Option<f64>> = Vec::new();
        for i in 0..count {
            for _ in 0..size {
                let mean = center + if i >= shift_at { shift } else { 0.0 };
                values.push(Some(round(mean + spread * normal(&mut random))));
            }
        }
        if n % 7 == 2 {
            values[3] = None;
        }
        // With subgroups, a column whose subgroups differ in size half the time.
        let (columns, chosen, layout, subgroup) = if size == 1 || n % 2 == 0 {
            (vec![numeric("X", values)], json!([0]), "column", json!({ "kind": "number", "value": size }))
        } else {
            let ids: Vec<Option<f64>> = (0..values.len()).map(|i| Some((i / size + usize::from(i % 7 == 6)) as f64)).collect();
            (vec![numeric("X", values), numeric("ID", ids)], json!([0]), "column", json!({ "kind": "column", "column": 1 }))
        };
        let mut settings = json!({
            "chart": name,
            "columns": chosen,
            "layout": layout,
            "subgroup": subgroup,
            "target": if n % 3 == 0 { json!(center) } else { Value::Null },
            "sigma": if n % 5 == 1 { json!(spread) } else { Value::Null },
            "sigmaMethod": METHODS[n % 3],
        });
        match name {
            "moving-average" => (settings["span"], settings["width"]) = (json!(2 + n % 5), json!([3.0, 2.5, 2.0][n % 3])),
            "ewma" => (settings["lambda"], settings["width"]) = (json!([0.2, 0.1, 0.4, 0.05][n % 4]), json!([3.0, 2.7, 2.86][n % 3])),
            _ => (settings["k"], settings["h"]) = (json!([0.5, 0.25, 1.0][n % 3]), json!([4.0, 5.0, 4.77][n % 3])),
        }
        let label = format!("random {n} ({name}, {count} subgroups of {size})");
        chart(referee, columns, &settings, &label)?;
    }
    let _ = columns_of;
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let wobble = [0.3, -0.1, 0.2, -0.4, 0.1, 0.0, -0.2, 0.25, -0.15, 0.35, -0.3, 0.05, 0.6, 0.7, 0.8, 0.9];
    for (scale, shift, label) in
        [(1e150, 0.0, "values near 1e150"), (1e-150, 0.0, "values near 1e-150"), (1.0, 1e9, "values a billion off")]
    {
        for name in CHARTS {
            for size in [1usize, 3] {
                let values: Vec<Option<f64>> =
                    (0..wobble.len() * size).map(|i| Some(shift + scale * (10.0 + wobble[(i * 7 + i / size) % wobble.len()]))).collect();
                let settings = json!({
                    "chart": name,
                    "columns": [0],
                    "layout": "column",
                    "subgroup": { "kind": "number", "value": size },
                    "target": null,
                    "sigma": null,
                    "sigmaMethod": "pooled",
                });
                if !chart(referee, vec![numeric("X", values)], &settings, &format!("{label}, {name}, subgroups of {size}"))? {
                    return Err(format!("{label}: both engines refused it"));
                }
            }
        }
    }
    Ok(())
}
