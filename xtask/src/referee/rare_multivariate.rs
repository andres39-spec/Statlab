//! The G and T charts and the T², generalized variance and MEWMA charts (P8c): the Show-code Python
//! against the Rust engine, on the reference cases, seeded random worksheets (gaps and times with
//! a change of rate, Weibull and exponential fits, given parameters and baselines; correlated
//! variables in individual observations and subgroups, with shifts, baselines, given means and
//! covariances, and h found for an average run length) and the edges: values near 1e±100 and a
//! billion off.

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
    ("rare event charts: the reference cases", rare_references),
    ("rare event charts: 40 seeded random worksheets", rare_random),
    ("multivariate charts: the reference cases", multivariate_references),
    ("multivariate charts: 40 seeded random worksheets", multivariate_random),
];

fn command(chart: &str) -> String {
    match chart {
        "g" | "t" => format!("stat.control-charts.rare-events.{chart}"),
        _ => format!("stat.control-charts.multivariate.{chart}"),
    }
}

/// Whether both engines gave a result; an error if they disagree beyond rounding: relative to the
/// larger of them and 1, or to the data's scale.
fn chart(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let name = settings["chart"].as_str().unwrap_or("g").to_owned();
    let command = command(&name);
    let mut settings = settings.clone();
    settings.as_object_mut().map(|object| object.remove("chart"));
    let worksheet = sheet(columns);
    read(&command, &worksheet, &settings, label)?;
    match referee.verdict(&command, &worksheet, &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    // The MEWMA's h comes from a root of an integral equation solved two ways.
                    let relative = if d.path.contains("\"h\"") || d.path.ends_with(".h") { 1e-9 } else { 1e-10 };
                    !super::within(a, b, relative * a.abs().max(b.abs()).max(1e-300))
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

fn rare_settings(input: &Value) -> Value {
    let chart = input["chart"].as_str().unwrap_or("g");
    json!({
        "chart": chart, "columns": [0], "baseline": input.get("baseline").cloned().unwrap_or(Value::Null),
        "distribution": input.get("distribution").cloned().unwrap_or(json!("weibull")),
        "p": input.get("p").cloned().unwrap_or(Value::Null), "scale": input.get("scale").cloned().unwrap_or(Value::Null),
        "shape": input.get("shape").cloned().unwrap_or(Value::Null), "k": input.get("k").cloned().unwrap_or(json!(3)),
        "tests": [1, 2], "run": input.get("k2").cloned().unwrap_or(json!(9)),
    })
}

fn rare_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("rare-events.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        if chart(referee, vec![numeric("Gaps", numbers_of(&input["values"]))], &rare_settings(input), label)? {
            checked += 1;
        }
    }
    if checked < 20 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

const K: [f64; 3] = [3.0, 2.5, 3.5];
const RUNS: [u32; 3] = [9, 7, 8];
const ALPHAS: [f64; 4] = [0.00135, 0.0027, 0.01, 0.05];
const LAMBDAS: [f64; 3] = [0.1, 0.2, 0.3];
const ARLS: [f64; 2] = [200.0, 370.0];

fn rare_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261223);
    let mut checked = 0;
    for n in 0..40 {
        let g = n % 2 == 0;
        let count = 12 + (random.next() * 30.0).floor() as usize;
        let mean = [15.0, 120.0, 900.0, 4.5][n % 4];
        let shape = [0.7, 1.0, 1.6, 2.5][(n / 2) % 4];
        let mut values: Vec<Option<f64>> = (0..count)
            .map(|i| {
                let u: f64 = random.next().max(1e-12);
                let rate = if i > count * 2 / 3 && n % 3 == 0 { 0.3 } else { 1.0 };
                let x = mean * rate * (-u.ln()).powf(1.0 / shape);
                Some(if g { x.floor() } else { (x * 100.0).round() / 100.0 + 0.01 })
            })
            .collect();
        if n % 5 == 4 {
            values[3] = None;
        }
        let mut settings = json!({
            "chart": if g { "g" } else { "t" }, "columns": [0],
            "baseline": if n % 3 == 1 { json!(10) } else { Value::Null },
            "distribution": if n % 4 == 1 { "exponential" } else { "weibull" },
            "p": Value::Null, "scale": Value::Null, "shape": Value::Null,
            "k": K[n % 3], "tests": [1, 2], "run": RUNS[n % 3],
        });
        if n % 7 == 6 {
            if g {
                settings["p"] = json!(1.0 / (mean + 1.0));
            } else {
                settings["scale"] = json!(mean);
                settings["shape"] = json!(shape);
            }
        }
        let label = format!("random {n} ({}, {count} points)", if g { "G" } else { "T" });
        if chart(referee, vec![numeric("Gaps", values)], &settings, &label)? {
            checked += 1;
        }
    }
    if checked < 35 {
        return Err(format!("only {checked} of 40 random worksheets were charted"));
    }
    Ok(())
}

fn multivariate_settings(input: &Value) -> Value {
    let p = input["variables"].as_array().map_or(0, Vec::len);
    json!({
        "chart": input["chart"], "columns": (0..p).collect::<Vec<_>>(), "size": input.get("size").cloned().unwrap_or(json!(1)),
        "baseline": input.get("baseline").cloned().unwrap_or(Value::Null), "mean": input.get("mean").cloned().unwrap_or(Value::Null),
        "covariance": input.get("covariance").cloned().unwrap_or(Value::Null),
        "estimatedFrom": input.get("estimatedFrom").cloned().unwrap_or(Value::Null),
        "determinant": input.get("determinant").cloned().unwrap_or(Value::Null), "alpha": input.get("alpha").cloned().unwrap_or(json!(0.00135)),
        "k": input.get("k").cloned().unwrap_or(json!(3)), "lambda": input.get("lambda").cloned().unwrap_or(json!(0.1)),
        "h": input.get("h").cloned().unwrap_or(Value::Null), "arl": input.get("arl").cloned().unwrap_or(json!(200)),
    })
}

fn columns_of(variables: &[Vec<Option<f64>>]) -> Vec<Column> {
    variables.iter().enumerate().map(|(j, v)| numeric(&format!("X{}", j + 1), v.clone())).collect()
}

fn multivariate_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("multivariate-charts.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let variables: Vec<Vec<Option<f64>>> = input["variables"].as_array().into_iter().flatten().map(numbers_of).collect();
        if chart(referee, columns_of(&variables), &multivariate_settings(input), label)? {
            checked += 1;
        }
    }
    if checked < 30 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn multivariate_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261224);
    let mut checked = 0;
    const CHARTS: [&str; 3] = ["t-squared", "generalized-variance", "mewma"];
    for n in 0..40 {
        let name = CHARTS[n % 3];
        let p = 2 + n % 3;
        let size = match name {
            "generalized-variance" => p + 1 + n % 3,
            _ if n % 2 == 1 => 3,
            _ => 1,
        };
        let points = 15 + (random.next() * 20.0).floor() as usize;
        let shift_at = points * 2 / 3;
        let mut variables: Vec<Vec<Option<f64>>> = vec![Vec::new(); p];
        for g in 0..points {
            for _ in 0..size {
                let common = normal(&mut random);
                for (j, v) in variables.iter_mut().enumerate() {
                    let shift = if g >= shift_at && j == 0 && n % 4 != 0 { 1.2 } else { 0.0 };
                    let spread = if name == "generalized-variance" && g >= shift_at && n % 4 != 0 { 2.0 } else { 1.0 };
                    let x = 10.0 * (j + 1) as f64 + spread * (0.7 * common + 0.7 * normal(&mut random)) + shift;
                    v.push(Some((x * 1000.0).round() / 1000.0));
                }
            }
        }
        if size == 1 && n % 5 == 3 {
            variables[1][4] = None;
        }
        let mut settings = json!({
            "chart": name, "columns": (0..p).collect::<Vec<_>>(), "size": size,
            "baseline": if n % 3 == 1 { json!(10) } else { Value::Null },
            "mean": Value::Null, "covariance": Value::Null, "estimatedFrom": Value::Null, "determinant": Value::Null,
            "alpha": ALPHAS[n % 4], "k": K[n % 2], "lambda": LAMBDAS[n % 3],
            "h": if n % 2 == 0 { json!(10.0 + p as f64) } else { Value::Null }, "arl": ARLS[n % 2],
        });
        if n % 6 == 5 {
            let mean: Vec<f64> = (0..p).map(|j| 10.0 * (j + 1) as f64).collect();
            let cov: Vec<f64> = (0..p * p).map(|c| if c / p == c % p { 0.98 } else { 0.49 }).collect();
            settings["mean"] = json!(mean);
            settings["covariance"] = json!(cov);
            if name == "t-squared" && n % 4 == 1 {
                settings["estimatedFrom"] = json!(25);
            }
        }
        let label = format!("random {n} ({name}, {p} variables, subgroups of {size})");
        if chart(referee, columns_of(&variables), &settings, &label)? {
            checked += 1;
        }
    }
    if checked < 36 {
        return Err(format!("only {checked} of 40 random worksheets were charted"));
    }
    Ok(())
}
