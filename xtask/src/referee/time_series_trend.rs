//! Trend analysis and decomposition (P9): the Show-code Python against the Rust engine, on the
//! reference cases, seeded random series (every model, missing values, an origin, forecasts; every
//! season length, both models, trend or seasonal only, a first value later in the season) and the
//! edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::Worksheet;
use statlab_report::scripts::analyses::analysis_run;

use super::{Referee, Verdict, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("Trend analysis and decomposition: the reference cases", references),
    ("Trend analysis and decomposition: 80 seeded random series", random),
    ("Trend analysis and decomposition: the edges", edges),
];

const TREND: &str = "stat.time-series.trend";
const DECOMPOSITION: &str = "stat.time-series.decomposition";

/// Whether a result's place is a difference of values of the series' size (an error, a detrended
/// value, an accuracy measure, or for the additive model a seasonal value): those are held against
/// the series' size, since each engine rounds the values they are taken from.
fn is_difference(path: &str, additive: bool) -> bool {
    ["residuals", ".mad", "detrended", "adjustedDetrended"].iter().any(|key| path.contains(key))
        || (additive && ["raw", "medians", "indices", "seasonal"].iter().any(|key| path.contains(key)))
}

/// Whether both engines gave a result; an error if they disagree beyond rounding.
fn check(referee: &mut Referee, command: &str, values: Vec<Option<f64>>, settings: &Value, label: &str) -> Result<bool> {
    let size = values.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    let worksheet = sheet(vec![numeric("Series", values)]);
    read(command, &worksheet, settings, label)?;
    let additive = settings["model"] == "additive";
    // The curves are solved by Newton's method to where a step is rounding, in each engine.
    let curve = matches!(settings["model"].as_str(), Some("exponential" | "scurve"));
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let own = a.abs().max(b.abs()).max(1e-300);
                    let digits = if curve { 1e-11 } else { 1e-12 };
                    let allowed = if d.path.contains(".msd") {
                        digits * own.max(size * size * 1e-6)
                    } else if d.path.contains(".mape") {
                        digits * own.max(1e-2)
                    } else if is_difference(&d.path, additive) || (curve && d.path.contains(".growth")) {
                        digits * own.max(size * 1e-3).max(if d.path.contains(".growth") { 1e-3 } else { 0.0 })
                    } else if d.path.contains(".coefficients") {
                        // A coefficient of 0 (a flat trend) against the data's size.
                        digits * own.max(size * 1e-9)
                    } else {
                        digits * own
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

fn trend_settings(model: &str, forecasts: usize, origin: Option<usize>) -> Value {
    json!({ "column": 0, "model": model, "forecasts": forecasts, "origin": origin })
}

fn decomposition_settings(length: usize, model: &str, components: &str, first: usize, forecasts: usize, origin: Option<usize>) -> Value {
    json!({ "column": 0, "length": length, "model": model, "components": components, "first": first, "forecasts": forecasts, "origin": origin })
}

fn references(referee: &mut Referee) -> Result<()> {
    let mut checked = 0;
    for case in reference("trend-analysis.json")?["cases"].as_array().ok_or("no cases")? {
        let input = &case["input"];
        let label = case["name"].as_str().unwrap_or_default();
        let settings = json!({ "column": 0, "model": input["model"], "forecasts": input["forecasts"], "origin": input.get("origin").cloned().unwrap_or(Value::Null) });
        if check(referee, TREND, floats(&input["values"]), &settings, label)? {
            checked += 1;
        }
    }
    for case in reference("decomposition.json")?["cases"].as_array().ok_or("no cases")? {
        let input = &case["input"];
        let label = case["name"].as_str().unwrap_or_default();
        let settings = json!({
            "column": 0, "length": input["length"], "model": input["model"], "components": input["components"], "first": input["first"],
            "forecasts": input["forecasts"], "origin": input.get("origin").cloned().unwrap_or(Value::Null),
        });
        if check(referee, DECOMPOSITION, floats(&input["values"]), &settings, label)? {
            checked += 1;
        }
    }
    if checked < 70 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-12), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

const MODELS: [&str; 4] = ["linear", "quadratic", "exponential", "scurve"];

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261226);
    for k in 0..40 {
        let model = MODELS[k % 4];
        let n = 6 + (random.next() * 60.0).floor() as usize;
        let scale = [1.0, 1000.0, 0.01, 1e6][(k / 4) % 4];
        let noise = 0.01 + 0.04 * random.next();
        let values: Vec<Option<f64>> = (1..=n)
            .map(|t| {
                if k % 5 == 2 && t % 7 == 3 && t > 1 {
                    return None;
                }
                let t = t as f64;
                let level = match model {
                    "linear" => 50.0 + 2.0 * t * (random.next() - 0.3),
                    "quadratic" => 40.0 + 1.5 * t - 0.03 * t * t,
                    "exponential" => 20.0 * (1.0 + 0.04 * (k as f64 % 3.0 - 0.5)).powf(t),
                    _ => 100.0 / (1.0 + 9.0 * (-(6.0 / n as f64) * t).exp()),
                };
                Some(((level * (1.0 + noise * normal(&mut random))).abs().max(0.5) * 1e4).round() / 1e4 * scale)
            })
            .collect();
        let forecasts = (random.next() * 13.0).floor() as usize;
        let origin = (k % 6 == 1).then(|| n - 3);
        let label = format!("random {model} {k}");
        check(referee, TREND, values, &trend_settings(model, forecasts, origin), &label)?;
    }
    for k in 0..40 {
        let length = [2, 3, 4, 5, 6, 7, 12][k % 7];
        let n = length * (2 + (random.next() * 5.0).floor() as usize) + (random.next() * length as f64).floor() as usize;
        let multiplicative = k % 2 == 0;
        let pattern: Vec<f64> = (0..length).map(|_| 0.7 + 0.6 * random.next()).collect();
        let (level, slope) = (100.0 + 400.0 * random.next(), -2.0 + 8.0 * random.next());
        let scale = [1.0, 0.001, 1e4][k % 3];
        let values: Vec<Option<f64>> = (0..n)
            .map(|t| {
                let trend = level + slope * t as f64;
                let y = if multiplicative {
                    trend * pattern[t % length] * (1.0 + 0.03 * normal(&mut random))
                } else {
                    trend + 40.0 * (pattern[t % length] - 1.0) + 3.0 * normal(&mut random)
                };
                Some((y * 100.0).round() / 100.0 * scale)
            })
            .collect();
        let components = if k % 5 == 3 { "seasonal" } else { "trend" };
        let first = 1 + (random.next() * length as f64).floor() as usize;
        let forecasts = (random.next() * 2.0 * length as f64).floor() as usize;
        let origin = (k % 7 == 4 && n > 2 * length + 1).then(|| n - 1);
        let model = if multiplicative { "multiplicative" } else { "additive" };
        let settings = decomposition_settings(length, model, components, first, forecasts, origin);
        check(referee, DECOMPOSITION, values, &settings, &format!("random decomposition {k}"))?;
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let orders = [475.0, 385.0, 461.0, 451.0, 465.0, 482.0, 455.0, 507.0, 505.0, 611.0, 556.0, 557.0];
    for model in MODELS {
        // The fewest values each model takes, values near 1e±150 and a billion off.
        let fewest = if matches!(model, "quadratic" | "scurve") { 4 } else { 3 };
        check(referee, TREND, some(&orders[..fewest]), &trend_settings(model, 2, None), &format!("fewest values, {model}"))?;
        for factor in [1e-150, 1e150] {
            let values: Vec<f64> = orders.iter().map(|v| v * factor).collect();
            check(referee, TREND, some(&values), &trend_settings(model, 3, None), &format!("{model} near {factor:e}"))?;
        }
    }
    let billion: Vec<f64> = orders.iter().map(|v| 1e9 + v).collect();
    for model in ["linear", "quadratic"] {
        check(referee, TREND, some(&billion), &trend_settings(model, 3, None), &format!("a billion off, {model}"))?;
    }
    check(referee, TREND, some(&[7.25; 8]), &trend_settings("linear", 2, None), "a flat series, linear")?;
    check(referee, TREND, some(&[7.25; 8]), &trend_settings("exponential", 2, None), "a flat series, exponential")?;
    check(referee, TREND, some(&[7.25; 8]), &trend_settings("scurve", 2, None), "a flat series, S-curve (refused)")?;
    check(referee, TREND, some(&[0.0, -2.0, 3.0, 0.0, 5.0, 4.0]), &trend_settings("linear", 1, None), "zeros left out of MAPE")?;
    check(referee, TREND, some(&[0.0, 0.0, 0.0, 0.0]), &trend_settings("linear", 1, None), "every value 0")?;
    check(referee, TREND, some(&[1.0, 0.0, 3.0]), &trend_settings("exponential", 1, None), "a 0, exponential (refused)")?;
    check(
        referee,
        TREND,
        vec![Some(3.0), None, None, Some(5.0), Some(6.5), None],
        &trend_settings("linear", 2, None),
        "gaps and trailing cells",
    )?;
    let falling: Vec<f64> = (1..=20).map(|t| 2.0 + 80.0 / (1.0 + (0.4 * (t as f64 - 10.0)).exp())).collect();
    check(referee, TREND, some(&falling), &trend_settings("scurve", 5, None), "a falling S-curve")?;
    check(referee, TREND, some(&orders), &trend_settings("linear", 1000, Some(5)), "a thousand forecasts from an origin")?;
    // Values that scatter about a level with no rise or fall, where the S-curve's steps creep:
    // both engines stop at the same step and work limits and agree.
    let mut random = create_random(90210);
    let levelless: Vec<f64> = (0..100).map(|_| 5.0 + random.next()).collect();
    check(referee, TREND, some(&levelless), &trend_settings("scurve", 2, None), "values with no level, S-curve")?;

    let pumps = [833.0, 978.0, 1101.0, 1399.0, 945.0, 1076.0, 1191.0, 1640.0, 1027.0, 1180.0, 1331.0, 1797.0];
    for model in ["multiplicative", "additive"] {
        check(
            referee,
            DECOMPOSITION,
            some(&pumps[..8]),
            &decomposition_settings(4, model, "trend", 1, 2, None),
            &format!("two seasons, {model}"),
        )?;
        check(
            referee,
            DECOMPOSITION,
            some(&[5.5; 12]),
            &decomposition_settings(4, model, "trend", 2, 2, None),
            &format!("a flat series, {model}"),
        )?;
        for factor in [1e-150, 1e150] {
            let values: Vec<f64> = pumps.iter().map(|v| v * factor).collect();
            let settings = decomposition_settings(4, model, "seasonal", 3, 4, None);
            check(referee, DECOMPOSITION, some(&values), &settings, &format!("{model} near {factor:e}"))?;
        }
    }
    let billion: Vec<f64> = pumps.iter().map(|v| 1e9 + v).collect();
    check(referee, DECOMPOSITION, some(&billion), &decomposition_settings(4, "additive", "trend", 1, 4, None), "a billion off, additive")?;
    check(
        referee,
        DECOMPOSITION,
        some(&pumps[..7]),
        &decomposition_settings(4, "additive", "trend", 1, 1, None),
        "too few values (refused)",
    )?;
    let mut gap = some(&pumps);
    gap[5] = None;
    check(referee, DECOMPOSITION, gap, &decomposition_settings(4, "additive", "trend", 1, 1, None), "a gap (refused)")?;
    check(
        referee,
        DECOMPOSITION,
        some(&pumps),
        &decomposition_settings(4, "multiplicative", "trend", 1, 1000, None),
        "a thousand forecasts",
    )?;
    Ok(())
}
