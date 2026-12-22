//! Laney's P′ and U′ charts, the Z-MR chart, the I-MR-R/S chart and the zone chart (P8b): the
//! Show-code Python against the Rust engine, on the reference cases, seeded random worksheets
//! (Laney's counts with sizes of one number or a column and a wandering rate, Z-MR's short runs of
//! several parts with every way of estimating σ and known values, subgroups of one size or several,
//! by an ID column or a row across columns, with missing values and shifts) and the edges: values
//! near 1e±150 and a billion off, and a billion items a sample.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::Column;
use statlab_report::scripts::analyses::analysis_run;

use super::{Referee, Verdict, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("special control charts: the reference cases", references),
    ("special control charts: 60 seeded random worksheets", random),
    ("special control charts: far values", edges),
];

fn command(chart: &str) -> String {
    let family = match chart {
        "laney-p" | "laney-u" => "attributes",
        "z-mr" => "individuals",
        _ => "subgroups",
    };
    format!("stat.control-charts.{family}.{chart}")
}

/// Whether both engines gave a result; an error if they disagree beyond rounding. Values in the
/// data's units are held to a few units in the last place of the data's scale, z-scores, scores
/// and σ_z relative to the larger of them and 1.
fn chart(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let name = settings["chart"].as_str().unwrap_or("zone").to_owned();
    let command = command(&name);
    let mut settings = settings.clone();
    settings.as_object_mut().map(|object| object.remove("chart"));
    let worksheet = sheet(columns);
    read(&command, &worksheet, &settings, label)?;
    let scale = worksheet
        .columns
        .iter()
        .flat_map(|column| column.values.iter())
        .filter_map(|cell| match cell {
            Some(statlab_data::worksheet::Value::Number(x)) => Some(x.abs()),
            _ => None,
        })
        .fold(0.0f64, f64::max);
    match referee.verdict(&command, &worksheet, &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let relative = 1e-11 * a.abs().max(b.abs()).max(1.0);
                    !(super::within(a, b, relative) || super::within(a, b, 1e-12 * scale))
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

fn numbers_of(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|items| items.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

fn tests_of(input: &Value) -> Value {
    json!(input["tests"].as_array().into_iter().flatten().filter_map(|pair| pair.get(0).and_then(Value::as_u64)).collect::<Vec<_>>())
}

/// One column of subgroups with an ID column, an empty subgroup a row with no value.
fn subgroup_columns(subgroups: &[Vec<Option<f64>>]) -> Vec<Column> {
    let (mut values, mut ids) = (Vec::new(), Vec::new());
    for (k, group) in subgroups.iter().enumerate() {
        if group.is_empty() {
            values.push(None);
            ids.push(Some(k as f64));
        }
        for value in group {
            values.push(*value);
            ids.push(Some(k as f64));
        }
    }
    vec![numeric("X", values), numeric("ID", ids)]
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("special-charts.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let name = input["chart"].as_str().unwrap_or_default();
        let (columns, settings) = match name {
            "laney-p" | "laney-u" => (
                vec![numeric("Count", numbers_of(&input["counts"])), numeric("Size", numbers_of(&input["sizes"]))],
                json!({
                    "chart": name, "columns": [0], "subgroup": { "kind": "column", "column": 1 }, "tests": tests_of(input),
                    "mean": input["mean"], "sigma": input["sigma"],
                }),
            ),
            "z-mr" => {
                let parts: Vec<Option<String>> =
                    input["parts"].as_array().into_iter().flatten().map(|part| part.as_str().map(str::to_owned)).collect();
                let mut columns = vec![numeric("X", numbers_of(&input["values"])), text("Part", parts)];
                let mut settings = json!({
                    "chart": name, "columns": [0], "part": 1, "means": -1, "sigmas": -1,
                    "sigmaBy": input.get("sigmaBy").cloned().unwrap_or(json!("constant")), "tests": tests_of(input),
                });
                for (key, field) in [("knownMeans", "means"), ("knownSigmas", "sigmas")] {
                    if input[key].is_array() {
                        settings[field] = json!(columns.len());
                        columns.push(numeric(field, numbers_of(&input[key])));
                    }
                }
                (columns, settings)
            }
            _ => {
                let subgroups: Vec<Vec<Option<f64>>> = input["subgroups"].as_array().into_iter().flatten().map(numbers_of).collect();
                let mut settings = json!({
                    "chart": name, "columns": [0], "layout": "column", "subgroup": { "kind": "column", "column": 1 },
                    "sigmaMethod": input.get("sigmaMethod").cloned().unwrap_or(json!(if name == "zone" { "pooled" } else { "rbar" })),
                });
                if name == "zone" {
                    settings["mean"] = input.get("mean").cloned().unwrap_or(Value::Null);
                    settings["sigma"] = input.get("sigma").cloned().unwrap_or(Value::Null);
                    settings["weights"] = input.get("weights").cloned().unwrap_or(json!([0, 2, 4, 8]));
                    settings["reset"] = input.get("reset").cloned().unwrap_or(json!(true));
                } else {
                    settings["within"] = input.get("within").cloned().unwrap_or(json!("r"));
                    settings["tests"] = tests_of(input);
                }
                (subgroup_columns(&subgroups), settings)
            }
        };
        if chart(referee, columns, &settings, label)? {
            checked += 1;
        }
    }
    if checked < 40 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

/// A normal draw from the sum of 12 uniforms.
fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn pick<T: Copy>(random: &mut impl Random, items: &[T]) -> T {
    items[(random.next() * items.len() as f64).floor() as usize % items.len()]
}

const METHODS: [&str; 3] = ["rbar", "sbar", "pooled"];

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261222);
    let mut checked = 0;
    const CHARTS: [&str; 5] = ["laney-p", "laney-u", "z-mr", "i-mr-r-s", "zone"];
    let tests = |n: usize| match n % 3 {
        0 => json!([1]),
        1 => json!([1, 2, 3, 4]),
        _ => json!([1, 2, 3, 4, 5, 6, 7, 8]),
    };
    for n in 0..60 {
        let name = CHARTS[n % 5];
        let count = 15 + (random.next() * 30.0).floor() as usize;
        let label = format!("random {n} ({name}, {count} points)");
        let (columns, settings) = match name {
            "laney-p" | "laney-u" => {
                let base = pick(&mut random, &[0.02, 0.08, 0.3]);
                let mut counts = Vec::new();
                let mut sizes = Vec::new();
                for i in 0..count {
                    let size = if n % 2 == 0 { 800.0 } else { (300.0 + random.next() * 2000.0).floor() };
                    let rate = (base * (1.0 + 0.3 * normal(&mut random) / 3.0 + if i > count / 2 { 0.2 } else { 0.0 })).max(0.001);
                    let expected = rate * size;
                    let count = (expected + expected.sqrt() * normal(&mut random)).round().clamp(0.0, size);
                    counts.push(Some(count));
                    sizes.push(Some(size));
                }
                if n % 7 == 3 {
                    counts[4] = None;
                }
                let given = n % 4 == 1;
                (
                    vec![numeric("Count", counts), numeric("Size", sizes)],
                    json!({
                        "chart": name, "columns": [0],
                        "subgroup": if n % 2 == 0 { json!({ "kind": "number", "value": 800 }) } else { json!({ "kind": "column", "column": 1 }) },
                        "tests": tests(n), "mean": if given { json!(base) } else { Value::Null },
                        "sigma": if n % 8 == 5 { json!(1.7) } else { Value::Null },
                    }),
                )
            }
            "z-mr" => {
                let parts = ["A", "B", "C", "D"];
                let centers = [10.0, 25.0, 4.0, 120.0];
                let (mut values, mut labels, mut means, mut sigmas) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
                let mut i = 0;
                while i < count {
                    let k = (random.next() * 4.0).floor() as usize % 4;
                    let run = 2 + (random.next() * 5.0).floor() as usize;
                    for _ in 0..run {
                        let spread = if n % 5 == 2 { centers[k] * 0.01 } else { 0.2 };
                        values.push(Some(((centers[k] + spread * normal(&mut random)) * 1000.0).round() / 1000.0));
                        labels.push(Some(parts[k].to_owned()));
                        means.push(Some(centers[k]));
                        sigmas.push(if k == 0 { Some(0.2) } else { None });
                        i += 1;
                    }
                }
                if n % 3 == 1 {
                    values[5] = None;
                    labels[9] = None;
                }
                let by = ["constant", "relative", "parts", "runs"][(n / 5) % 4];
                let known = by != "relative" && n % 2 == 0;
                (
                    vec![numeric("X", values), text("Part", labels), numeric("Means", means), numeric("Sigmas", sigmas)],
                    json!({
                        "chart": name, "columns": [0], "part": 1, "means": if known { 2 } else { -1 }, "sigmas": if known { 3 } else { -1 },
                        "sigmaBy": by, "tests": tests(n),
                    }),
                )
            }
            _ => {
                let size = pick(&mut random, &[1usize, 2, 4, 5]).max(if name == "i-mr-r-s" { 2 } else { 1 });
                let center = pick(&mut random, &[10.0, 250.0, 0.5]);
                let spread = center * 0.02;
                let between = if n % 2 == 0 { spread * 0.8 } else { 0.0 };
                let shift_at = (random.next() * count as f64) as usize;
                let mut groups: Vec<Vec<Option<f64>>> = Vec::new();
                for g in 0..count {
                    let offset = between * normal(&mut random) + if g >= shift_at && n % 4 != 0 { spread } else { 0.0 };
                    let this = if n % 3 == 2 && size > 1 && g % 5 == 4 { size - 1 } else { size };
                    groups.push(
                        (0..this).map(|_| Some(((center + offset + spread * normal(&mut random)) * 1000.0).round() / 1000.0)).collect(),
                    );
                }
                if n % 7 == 4 {
                    groups[2][0] = None;
                }
                let rows = n % 4 == 3 && groups.iter().all(|g| g.len() == size) && size > 1;
                let (columns, chosen, layout, subgroup) = if rows {
                    let columns: Vec<Column> =
                        (0..size).map(|c| numeric(&format!("X{}", c + 1), groups.iter().map(|g| g[c]).collect())).collect();
                    (columns, json!((0..size).collect::<Vec<_>>()), "rows", json!({ "kind": "number", "value": size }))
                } else {
                    (subgroup_columns(&groups), json!([0]), "column", json!({ "kind": "column", "column": 1 }))
                };
                let mut settings = json!({
                    "chart": name, "columns": chosen, "layout": layout, "subgroup": subgroup,
                    "sigmaMethod": METHODS[n % 3],
                });
                if name == "zone" {
                    settings["mean"] = if n % 3 == 0 { json!(center) } else { Value::Null };
                    settings["sigma"] = if n % 5 == 4 { json!(spread) } else { Value::Null };
                    settings["weights"] = [json!([0, 2, 4, 8]), json!([1, 2, 4, 8]), json!([0, 1, 3, 6])][n % 3].clone();
                    settings["reset"] = json!(n % 2 == 0);
                } else {
                    settings["within"] = json!(if n % 2 == 0 { "r" } else { "s" });
                    settings["tests"] = tests(n);
                }
                (columns, settings)
            }
        };
        if chart(referee, columns, &settings, &label)? {
            checked += 1;
        }
    }
    if checked < 55 {
        return Err(format!("only {checked} of 60 random worksheets were charted"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let wobble = [0.3, -0.1, 0.2, -0.4, 0.1, 0.0, -0.2, 0.25, -0.15, 0.35, -0.3, 0.05, 0.6, 0.7, 0.8, 0.9];
    for (scale, shift, label) in
        [(1e150, 0.0, "values near 1e150"), (1e-150, 0.0, "values near 1e-150"), (1.0, 1e9, "values a billion off")]
    {
        for name in ["i-mr-r-s", "zone"] {
            for size in [1usize, 3] {
                if name == "i-mr-r-s" && size == 1 {
                    continue;
                }
                let values: Vec<Option<f64>> =
                    (0..wobble.len() * size).map(|i| Some(shift + scale * (10.0 + wobble[(i * 7 + i / size) % wobble.len()]))).collect();
                let mut settings = json!({
                    "chart": name, "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": size },
                    "sigmaMethod": "pooled",
                });
                if name == "zone" {
                    (settings["mean"], settings["sigma"], settings["weights"], settings["reset"]) =
                        (Value::Null, Value::Null, json!([0, 2, 4, 8]), json!(true));
                } else {
                    (settings["within"], settings["tests"]) = (json!("s"), json!([1, 2]));
                }
                if !chart(referee, vec![numeric("X", values)], &settings, &format!("{label}, {name}, subgroups of {size}"))? {
                    return Err(format!("{label}: both engines refused it"));
                }
            }
        }
        let values: Vec<Option<f64>> = (0..24).map(|i| Some(shift + scale * (10.0 + wobble[(i * 5) % wobble.len()]))).collect();
        let parts: Vec<Option<String>> = (0..24).map(|i| Some(["A", "B"][(i / 4) % 2].to_owned())).collect();
        for by in ["constant", "relative", "parts", "runs"] {
            let settings = json!({ "chart": "z-mr", "columns": [0], "part": 1, "means": -1, "sigmas": -1, "sigmaBy": by, "tests": [1, 2] });
            if !chart(
                referee,
                vec![numeric("X", values.clone()), text("Part", parts.clone())],
                &settings,
                &format!("{label}, Z-MR by {by}"),
            )? {
                return Err(format!("{label}: both engines refused the Z-MR chart"));
            }
        }
    }
    // A billion items a sample, and counts of 0 in most samples.
    let sizes: Vec<Option<f64>> = (0..20).map(|_| Some(1e9)).collect();
    let counts: Vec<Option<f64>> = (0..20).map(|i| Some(1e6 + 1e4 * wobble[i % wobble.len()])).collect();
    let rare: Vec<Option<f64>> = (0..20).map(|i| Some(if i % 6 == 0 { 1.0 } else { 0.0 })).collect();
    for name in ["laney-p", "laney-u"] {
        for (counts, what) in [(&counts, "a billion items a sample"), (&rare, "counts of 0 in most samples")] {
            let settings = json!({
                "chart": name, "columns": [0], "subgroup": { "kind": "column", "column": 1 }, "tests": [1, 2, 3, 4], "mean": null, "sigma": null,
            });
            chart(referee, vec![numeric("Count", counts.clone()), numeric("Size", sizes.clone())], &settings, &format!("{name}, {what}"))?;
        }
    }
    Ok(())
}
