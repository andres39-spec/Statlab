//! Capability beyond the normal and the Box-Cox transformation (P8d): the Show-code Python against
//! the Rust engine, on the reference cases, seeded random worksheets (skewed values by each fitted
//! distribution, with one or both limits; the nonparametric bound; Box-Cox at each choice of λ;
//! subgroups and batches by an ID column, with every estimate within; defectives and defects with
//! their sizes) and the edges: values near 1e±100 and a billion off.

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
    ("capability beyond the normal: the reference cases", references),
    ("capability beyond the normal: 70 seeded random worksheets", random),
];

fn command(analysis: &str) -> String {
    match analysis {
        "box-cox" => "stat.quality.box-cox".to_owned(),
        _ => format!("stat.quality.capability.{analysis}"),
    }
}

/// Whether both engines gave a result; an error if they disagree beyond rounding. Maximum
/// likelihood fits, λ and the roots of the intervals are solved the same way on both sides, but
/// their stopping points can part in the last digits.
fn check(referee: &mut Referee, analysis: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let command = command(analysis);
    let worksheet = sheet(columns);
    read(&command, &worksheet, settings, label)?;
    match referee.verdict(&command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let relative = match analysis {
                        "nonnormal" | "box-cox" => 1e-8,
                        _ => 1e-10,
                    };
                    !super::within(a, b, relative * a.abs().max(b.abs()).max(1e-300))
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

fn numbers_of(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|items| items.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

/// Groups as a values column and an ID column.
fn grouped(groups: &[Vec<Option<f64>>]) -> Vec<Column> {
    let mut values = Vec::new();
    let mut ids = Vec::new();
    for (i, group) in groups.iter().enumerate() {
        for value in group {
            values.push(*value);
            ids.push(Some(i as f64 + 1.0));
        }
    }
    vec![numeric("Values", values), numeric("Group", ids)]
}

/// A case's worksheet and settings, as the dialog would fill them in.
fn case(input: &Value) -> (String, Vec<Column>, Value) {
    let analysis = input["analysis"].as_str().unwrap_or_default().to_owned();
    let limits = json!({ "lsl": input["lsl"], "usl": input["usl"] });
    let mut settings = limits;
    let columns = match analysis.as_str() {
        "between-within" | "batch" => {
            let key = if analysis == "batch" { "batches" } else { "subgroups" };
            let groups: Vec<Vec<Option<f64>>> = input[key].as_array().map(|g| g.iter().map(numbers_of).collect()).unwrap_or_default();
            settings["layout"] = json!("column");
            settings["columns"] = json!([0]);
            settings["subgroup"] = json!({ "kind": "column", "column": 1 });
            if analysis == "between-within" {
                settings["method"] = input.get("method").cloned().unwrap_or(json!("pooled"));
                settings["unbiased"] = input.get("unbiased").cloned().unwrap_or(json!(true));
            }
            grouped(&groups)
        }
        "binomial" | "poisson" => {
            let (counts, sizes) = if analysis == "binomial" { ("defectives", "sizes") } else { ("defects", "units") };
            settings = json!({
                "columns": [0], "size": { "kind": "column", "column": 1 },
                "confidence": input.get("confidence").and_then(Value::as_f64).unwrap_or(0.95),
            });
            if analysis == "poisson" {
                settings["opportunities"] = input.get("opportunities").cloned().unwrap_or(Value::Null);
            }
            vec![numeric("Counts", numbers_of(&input[counts])), numeric("Sizes", numbers_of(&input[sizes]))]
        }
        _ => {
            settings["columns"] = json!([0]);
            match analysis.as_str() {
                "nonnormal" => settings["distribution"] = input["distribution"].clone(),
                "nonparametric" => settings["confidence"] = json!(input.get("confidence").and_then(Value::as_f64).unwrap_or(0.95)),
                _ => {
                    settings["lambdaChoice"] = input.get("lambdaChoice").cloned().unwrap_or(json!("rounded"));
                    settings["lambda"] = input.get("lambda").cloned().unwrap_or(Value::Null);
                }
            }
            vec![numeric("Values", numbers_of(&input["values"]))]
        }
    };
    (analysis, columns, settings)
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("capability-more.json")?;
    let mut checked = 0;
    for case_ in refs["cases"].as_array().ok_or("no cases")? {
        let label = case_["name"].as_str().unwrap_or_default();
        let (analysis, columns, settings) = case(&case_["input"]);
        if check(referee, &analysis, columns, &settings, label)? {
            checked += 1;
        }
    }
    if checked < 40 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

const DISTRIBUTIONS: [&str; 6] = ["lognormal", "weibull", "gamma", "exponential", "smallest-extreme", "largest-extreme"];
const LEVELS: [f64; 3] = [0.95, 0.90, 0.99];
const METHODS: [&str; 3] = ["pooled", "rbar", "sbar"];

/// A skewed positive value: a Weibull of this shape and scale.
fn skewed(random: &mut impl Random, shape: f64, scale: f64) -> f64 {
    let u: f64 = random.next().max(1e-12);
    scale * (-u.ln()).powf(1.0 / shape)
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-12), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261222);
    let mut checked = 0;
    for n in 0..70 {
        let label = format!("random {n}");
        let analysis = [
            "nonnormal",
            "nonnormal",
            "nonnormal",
            "nonparametric",
            "box-cox",
            "between-within",
            "batch",
            "binomial",
            "poisson",
            "box-cox",
        ][n % 10];
        let scale = [1.0, 40.0, 1e-3, 2500.0][n % 4];
        let (columns, settings) = match analysis {
            "nonnormal" | "nonparametric" | "box-cox" => {
                let count =
                    if analysis == "nonparametric" { 60 + (random.next() * 900.0) as usize } else { 20 + (random.next() * 80.0) as usize };
                let shape = 1.2 + random.next() * 2.5;
                let mut values: Vec<Option<f64>> = (0..count)
                    .map(|_| Some(((skewed(&mut random, shape, scale) + 0.05 * scale) / scale * 1000.0).round() / 1000.0 * scale))
                    .collect();
                if n % 7 == 3 {
                    values[2] = None;
                }
                let top = values.iter().flatten().fold(0.0_f64, |a, &b| a.max(b));
                let (lsl, usl) = match n % 3 {
                    0 => (Value::Null, json!(top * 1.1)),
                    1 => (json!(0.02 * scale), json!(top * 0.95)),
                    _ => (json!(0.1 * scale), Value::Null),
                };
                let mut settings = json!({ "columns": [0], "lsl": lsl, "usl": usl });
                match analysis {
                    "nonnormal" => settings["distribution"] = json!(DISTRIBUTIONS[(n / 3 + n) % 6]),
                    "nonparametric" => settings["confidence"] = json!(LEVELS[n % 3]),
                    _ => {
                        let choice = ["rounded", "optimal", "given"][(n / 4) % 3];
                        settings["lambdaChoice"] = json!(choice);
                        settings["lambda"] = if choice == "given" { json!([0.0, 0.5, -0.5, 1.0][n % 4]) } else { Value::Null };
                        if n % 2 == 0 {
                            settings["lsl"] = Value::Null;
                            settings["usl"] = Value::Null;
                        }
                    }
                }
                (vec![numeric("Values", values)], settings)
            }
            "between-within" | "batch" => {
                let groups = 6 + (random.next() * 20.0) as usize;
                let base: f64 = [10.0, 1e9, 0.002, 500.0][n % 4];
                let spread = base.abs() * 0.01 + 0.01;
                let groups: Vec<Vec<Option<f64>>> = (0..groups)
                    .map(|g| {
                        let size = if n % 3 == 0 { 2 + (random.next() * 6.0) as usize } else { 5 };
                        let shift = if n % 4 == 1 { 0.0 } else { normal(&mut random) * spread * 0.8 };
                        let _ = g;
                        (0..size)
                            .map(|_| Some(((base + shift + normal(&mut random) * spread) / spread * 1e4).round() / 1e4 * spread))
                            .collect()
                    })
                    .collect();
                let mut settings = json!({
                    "layout": "column", "columns": [0], "subgroup": { "kind": "column", "column": 1 },
                    "lsl": if n % 3 == 2 { Value::Null } else { json!(base - 6.0 * spread) },
                    "usl": if n % 3 == 1 { Value::Null } else { json!(base + 5.0 * spread) },
                });
                if analysis == "between-within" {
                    settings["method"] = json!(METHODS[n % 3]);
                    settings["unbiased"] = json!(n % 2 == 0);
                }
                (grouped(&groups), settings)
            }
            _ => {
                let samples = 8 + (random.next() * 25.0) as usize;
                let rate = [0.03, 0.2, 0.001, 0.5][n % 4];
                let mut counts = Vec::new();
                let mut sizes = Vec::new();
                for _ in 0..samples {
                    let size = if analysis == "binomial" {
                        (50.0 + random.next() * 450.0).round()
                    } else {
                        (1.0 + random.next() * 30.0).round() / 2.0
                    };
                    let mean = rate * size;
                    let count = (mean + normal(&mut random) * mean.sqrt()).round().max(0.0);
                    counts.push(Some(if analysis == "binomial" { count.min(size) } else { count }));
                    sizes.push(Some(size));
                }
                let mut settings = json!({ "columns": [0], "size": { "kind": "column", "column": 1 }, "confidence": LEVELS[n % 3] });
                if analysis == "poisson" {
                    settings["opportunities"] = if n % 2 == 0 { json!(4) } else { Value::Null };
                }
                (vec![numeric("Counts", counts), numeric("Sizes", sizes)], settings)
            }
        };
        if check(referee, analysis, columns, &settings, &label)? {
            checked += 1;
        }
    }
    if checked < 60 {
        return Err(format!("only {checked} random worksheets were checked"));
    }
    Ok(())
}
