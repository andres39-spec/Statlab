//! Tolerance intervals and acceptance sampling (P8e): the Show-code Python against the Rust engine,
//! on the reference cases, seeded random worksheets (samples of 2 to 400 values with each side,
//! coverage and confidence, and summaries; plans by attributes created and compared with each
//! distribution and lot size, and by variables with σ known and unknown) and the edges.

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
    ("tolerance intervals and acceptance sampling: the reference cases", references),
    ("tolerance intervals and acceptance sampling: 60 seeded random settings", random),
];

const TOLERANCE: &str = "stat.quality.tolerance-intervals";
const SAMPLING: &str = "stat.quality.acceptance-sampling";

/// Whether both engines gave a result; an error if they disagree beyond rounding. The factor k and
/// the AOQL's p are roots both sides solve the same way, but their stopping points can part in the
/// last digits; the p where the AOQ peaks is flat to first order, so it is held to 1e-7.
fn check(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    read(command, &worksheet, settings, label)?;
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let relative = if d.path.contains("aoqlAt") { 1e-7 } else { 1e-10 };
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

/// A reference case's command, worksheet and settings, as the dialog would fill them in.
fn case(input: &Value) -> (&'static str, Vec<Column>, Value) {
    if input.get("coverage").is_some() {
        let mut settings = json!({
            "columns": [], "summary": null, "coverage": input["coverage"], "confidence": input["confidence"], "interval": input["interval"],
        });
        let columns = match input.get("values") {
            Some(values) => {
                settings["columns"] = json!([0]);
                vec![numeric("Values", values.as_array().map(|v| v.iter().map(Value::as_f64).collect()).unwrap_or_default())]
            }
            None => {
                settings["summary"] = json!({ "n": input["n"], "mean": input["mean"], "stdev": input["sd"] });
                vec![numeric("Values", vec![Some(1.0), Some(2.0)])]
            }
        };
        return (TOLERANCE, columns, settings);
    }
    let variables = input.get("sigma").is_some();
    let plans = input["plans"].as_array().cloned().unwrap_or_default();
    let settings = json!({
        "kind": if variables { "variables" } else { "attributes" },
        "mode": input["mode"],
        "distribution": input.get("distribution").cloned().unwrap_or(json!("binomial")),
        "sigma": input.get("sigma").cloned().unwrap_or(json!("unknown")),
        "aql": input["aql"], "rql": input["rql"], "alpha": input["alpha"], "beta": input["beta"],
        "lot": input.get("lot").cloned().unwrap_or(Value::Null),
        "sizes": plans.iter().map(|plan| plan[0].clone()).collect::<Vec<_>>(),
        "acceptance": plans.iter().map(|plan| plan[1].clone()).collect::<Vec<_>>(),
    });
    (SAMPLING, vec![numeric("Values", vec![Some(1.0)])], settings)
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("tolerance-sampling.json")?;
    let mut checked = 0;
    for case_ in refs["cases"].as_array().ok_or("no cases")? {
        let label = case_["name"].as_str().unwrap_or_default();
        let (command, columns, settings) = case(&case_["input"]);
        if check(referee, command, columns, &settings, label)? {
            checked += 1;
        }
    }
    if checked < 25 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-12), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

const SIDES: [&str; 3] = ["two-sided", "lower", "upper"];
const LEVELS: [f64; 4] = [0.95, 0.90, 0.99, 0.999];

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261223);
    let mut checked = 0;
    for n in 0..60 {
        let label = format!("random {n}");
        let (command, columns, settings) = if n % 2 == 0 {
            let count: usize = [2, 3, 8, 20, 59, 93, 150, 400][n / 2 % 8];
            let base: f64 = [10.0, 1e9, 0.002, -500.0][n % 4];
            let spread = base.abs() * 0.01 + 0.01;
            let mut values: Vec<Option<f64>> =
                (0..count).map(|_| Some(((base + normal(&mut random) * spread) / spread * 1e4).round() / 1e4 * spread)).collect();
            if n % 6 == 4 && count > 3 {
                values[1] = None;
            }
            let summary = n % 10 == 8;
            let settings = json!({
                "columns": if summary { json!([]) } else { json!([0]) },
                "summary": if summary { json!({ "n": count.max(2), "mean": base, "stdev": spread }) } else { Value::Null },
                "coverage": LEVELS[n % 4], "confidence": LEVELS[(n / 4) % 4], "interval": SIDES[(n / 2) % 3],
            });
            (TOLERANCE, vec![numeric("Values", values)], settings)
        } else {
            let variables = n % 5 == 3;
            let aql = [0.001, 0.005, 0.01, 0.025][n % 4];
            let rql = aql * [3.0, 5.0, 8.0][n % 3];
            let compare = n % 3 == 1;
            let distribution = ["binomial", "hypergeometric", "poisson"][(n / 3) % 3];
            let lot = if distribution == "hypergeometric" || n % 7 != 0 { json!([500, 2000, 10000][n % 3]) } else { Value::Null };
            let (sizes, acceptance): (Vec<Value>, Vec<Value>) = if !compare {
                (Vec::new(), Vec::new())
            } else if variables {
                (vec![json!(20), json!(50)], vec![json!(1.8), json!(2.1)])
            } else {
                (vec![json!(32), json!(80), json!(125)], vec![json!(0), json!(2), json!(3)])
            };
            let (alpha, beta) = ([0.05, 0.01, 0.1][n % 3], [0.1, 0.05, 0.2][n % 3]);
            let settings = json!({
                "kind": if variables { "variables" } else { "attributes" },
                "mode": if compare { "compare" } else { "create" },
                "distribution": distribution, "sigma": if n % 2 == 1 { "unknown" } else { "known" },
                "aql": aql, "rql": rql, "alpha": alpha, "beta": beta,
                "lot": if variables { Value::Null } else { lot },
                "sizes": sizes, "acceptance": acceptance,
            });
            (SAMPLING, vec![numeric("Values", vec![Some(1.0)])], settings)
        };
        if check(referee, command, columns, &settings, &label)? {
            checked += 1;
        }
    }
    if checked < 50 {
        return Err(format!("only {checked} random settings were checked"));
    }
    Ok(())
}
