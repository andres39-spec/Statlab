//! Pre-Control and the OEE calculator (P5): the Show-code Python against the Rust engine, on the
//! reference cases, seeded random processes and shifts (both limits, either limit with and without
//! a target, missing readings; losses as one downtime or split, with and without small stops and
//! startup rejects, every unit) and the edges.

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
    ("Pre-Control and OEE calculator: the reference cases", references),
    ("Pre-Control and OEE calculator: 100 seeded random settings", random),
    ("Pre-Control and OEE calculator: the edges", edges),
];

const PRE_CONTROL: &str = "stat.dominant-cause.pre-control";
const OEE: &str = "stat.quality.oee";

/// Whether both engines gave a result; an error if they disagree beyond rounding. Pre-Control's
/// chances are Φ of differences taken from an anchor, whose rounding Φ's slope can raise in the
/// far tail; the OEE's figures are sums and ratios of the data.
fn check(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    read(command, &worksheet, settings, label)?;
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let size = a.abs().max(b.abs()).max(1e-300);
                    let allowed = if command == PRE_CONTROL && d.path.contains("table") { 1e-10 * size } else { 1e-12 * size };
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

fn pre_control_settings(lsl: Value, usl: Value, target: Value) -> Value {
    json!({ "column": 0, "lsl": lsl, "usl": usl, "target": target })
}

fn pre_control_case(input: &Value) -> (Vec<Column>, Value) {
    let get = |key: &str| input.get(key).cloned().unwrap_or(Value::Null);
    (vec![numeric("Readings", floats(&input["readings"]))], pre_control_settings(get("lsl"), get("usl"), get("target")))
}

const OEE_COLUMNS: [&str; 9] = ["planned", "downtime", "breakdowns", "setups", "smallStops", "cycle", "total", "good", "startupRejects"];

/// An OEE case's columns and settings: each column the input gives, in order.
fn oee_case(input: &Value) -> (Vec<Column>, Value) {
    let mut columns = Vec::new();
    let mut settings = json!({
        "entry": "columns",
        "labels": -1,
        "cycleValue": null,
        "numbers": { "planned": null, "downtime": null, "breakdowns": null, "setups": null, "smallStops": null, "total": null, "good": null, "startupRejects": null },
        "timeUnit": input.get("timeUnit").cloned().unwrap_or(json!("minutes")),
        "cycleUnit": input.get("cycleUnit").cloned().unwrap_or(json!("seconds")),
    });
    for key in OEE_COLUMNS {
        if let Some(values) = input.get(key).filter(|v| v.is_array()) {
            settings[key] = json!(columns.len());
            columns.push(numeric(key, floats(values)));
        } else {
            settings[key] = json!(-1);
        }
    }
    (columns, settings)
}

fn references(referee: &mut Referee) -> Result<()> {
    let mut checked = 0;
    for (file, command) in [("pre-control.json", PRE_CONTROL), ("oee.json", OEE)] {
        let refs = reference(file)?;
        for case in refs["cases"].as_array().ok_or("no cases")? {
            let label = case["name"].as_str().unwrap_or_default();
            let (columns, settings) = if command == OEE { oee_case(&case["input"]) } else { pre_control_case(&case["input"]) };
            if check(referee, command, columns, &settings, label)? {
                checked += 1;
            }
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

const UNITS: [&str; 3] = ["minutes", "hours", "seconds"];

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261225);
    for n in 0..40 {
        let scale = [1.0, 0.001, 250.0, 1e6][n % 4];
        let center = [10.0, 50.0, 3.0, 1000.0][n % 4] * scale;
        let half = scale * (1.0 + random.next());
        let spread = half * (0.15 + 0.5 * random.next());
        let drift = spread * 0.05 * random.next();
        let count = 3 + (random.next() * 60.0).floor() as usize;
        let readings: Vec<Option<f64>> = (0..count)
            .map(|i| {
                if n % 7 == 3 && i % 9 == 4 {
                    return None;
                }
                let x = center + drift * i as f64 + spread * normal(&mut random);
                Some((x / scale * 1e4).round() / 1e4 * scale)
            })
            .collect();
        let settings = match n % 4 {
            0 | 2 => pre_control_settings(json!(center - half), json!(center + half), Value::Null),
            1 => pre_control_settings(Value::Null, json!(center + half), if n % 8 == 1 { Value::Null } else { json!(center - half) }),
            _ => pre_control_settings(json!(center - half), Value::Null, json!(center + half / 2.0)),
        };
        check(referee, PRE_CONTROL, vec![numeric("Readings", readings)], &settings, &format!("random Pre-Control {n}"))?;
    }
    // Limits and readings written to two decimals, many of the readings on the lines.
    for n in 0..20 {
        let lsl = (random.next() * 2000.0).round() / 100.0 - 5.0;
        let width = 0.04 * (1.0 + (random.next() * 30.0).floor());
        let usl = ((lsl + width) * 100.0).round() / 100.0;
        let quarter = (usl - lsl) / 4.0;
        let readings: Vec<Option<f64>> = (0..30)
            .map(|_| {
                let x = match (random.next() * 4.0).floor() as u8 {
                    0 => lsl + quarter,
                    1 => usl - quarter,
                    _ => lsl + (usl - lsl) * random.next() * 1.2 - 0.1 * (usl - lsl),
                };
                Some((x * 100.0).round() / 100.0)
            })
            .collect();
        let settings = pre_control_settings(json!(lsl), json!(usl), Value::Null);
        check(referee, PRE_CONTROL, vec![numeric("Readings", readings)], &settings, &format!("random Pre-Control on two decimals {n}"))?;
    }
    for n in 0..40 {
        let rows = 1 + (random.next() * 12.0).floor() as usize;
        let unit = UNITS[n % 3];
        let cycle_unit = UNITS[(n / 3) % 3];
        let planned_size = match unit {
            "hours" => 8.0,
            "seconds" => 28_800.0,
            _ => 480.0,
        };
        let seconds = |u: &str| match u {
            "hours" => 3600.0,
            "seconds" => 1.0,
            _ => 60.0,
        };
        let split = n % 2 == 0;
        let (mut planned, mut downtime, mut breakdowns, mut setups, mut small, mut cycle, mut total, mut good, mut startup) =
            (vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![]);
        for i in 0..rows {
            let p = (planned_size * (0.8 + 0.4 * random.next()) * 100.0).round() / 100.0;
            let down = p * 0.25 * random.next();
            let run = p - down;
            let c_seconds = 5.0 + 55.0 * random.next();
            let c = (c_seconds / seconds(cycle_unit) * 1e6).round() / 1e6;
            let capacity = run * seconds(unit) / (c * seconds(cycle_unit));
            let t = (capacity * (0.6 + 0.45 * random.next())).floor().max(1.0);
            let g = (t * (0.85 + 0.15 * random.next())).floor();
            let b = (down * random.next() * 100.0).round() / 100.0;
            planned.push(if n % 9 == 5 && i == 1 { None } else { Some(p) });
            downtime.push(Some((down * 100.0).round() / 100.0));
            breakdowns.push(Some(b));
            setups.push(Some(((down - b).max(0.0) * 100.0).round() / 100.0));
            let speed = run - t * c * seconds(cycle_unit) / seconds(unit);
            small.push(if i == 2 && n % 5 == 0 { None } else { Some((speed.max(0.0) * random.next() * 100.0).round() / 100.0) });
            cycle.push(Some(c));
            total.push(Some(t));
            good.push(Some(g));
            startup.push(Some(((t - g) * random.next()).floor()));
        }
        let mut columns = vec![numeric("Planned", planned)];
        let mut settings = json!({
            "entry": "columns", "labels": -1, "cycleValue": null,
            "numbers": { "planned": null, "downtime": null, "breakdowns": null, "setups": null, "smallStops": null, "total": null, "good": null, "startupRejects": null },
            "timeUnit": unit, "cycleUnit": cycle_unit, "planned": 0,
            "downtime": -1, "breakdowns": -1, "setups": -1, "smallStops": -1, "startupRejects": -1,
        });
        let add = |key: &str, values: Vec<Option<f64>>, columns: &mut Vec<Column>, settings: &mut Value| {
            settings[key] = json!(columns.len());
            columns.push(numeric(key, values));
        };
        if split {
            add("breakdowns", breakdowns, &mut columns, &mut settings);
            add("setups", setups, &mut columns, &mut settings);
        } else {
            add("downtime", downtime, &mut columns, &mut settings);
        }
        if n % 3 != 2 {
            add("smallStops", small, &mut columns, &mut settings);
        }
        if n % 4 == 1 {
            let c = cycle[0];
            add("total", total, &mut columns, &mut settings);
            add("good", good, &mut columns, &mut settings);
            settings["cycle"] = json!(-1);
            settings["cycleValue"] = json!(c);
        } else {
            add("cycle", cycle, &mut columns, &mut settings);
            add("total", total, &mut columns, &mut settings);
            add("good", good, &mut columns, &mut settings);
        }
        if n % 3 == 0 {
            add("startupRejects", startup, &mut columns, &mut settings);
        }
        check(referee, OEE, columns, &settings, &format!("random OEE {n}"))?;
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let readings = |values: &[f64]| vec![numeric("Readings", values.iter().map(|&x| Some(x)).collect())];
    let both = pre_control_settings(json!(-1e-200), json!(1e-200), Value::Null);
    check(
        referee,
        PRE_CONTROL,
        readings(&[0.0, 1e-201, -2e-201, 3e-201, 0.0, 4e-201, 6e-201, 1.1e-200]),
        &both,
        "Pre-Control near 1e-200",
    )?;
    let far = pre_control_settings(json!(1e15 - 4.0), json!(1e15 + 4.0), Value::Null);
    check(
        referee,
        PRE_CONTROL,
        readings(&[1e15, 1e15 + 1.0, 1e15 - 1.0, 1e15, 1e15 + 3.0, 1e15 + 3.0, 1e15 - 3.0]),
        &far,
        "Pre-Control 1e15 off",
    )?;
    let lines = pre_control_settings(json!(0), json!(8), Value::Null);
    check(
        referee,
        PRE_CONTROL,
        readings(&[2.0, 6.0, 0.0, 8.0, 4.0, 4.0, 4.0, 4.0, 4.0, 2.0, 6.0]),
        &lines,
        "Pre-Control readings on the lines and limits",
    )?;
    // Two-decimal limits whose lines as doubles are a unit in the last place off the readings
    // written on them (13.66 − 0.03 is 13.629999999999999): each is green, as on paper.
    for (l, u, on) in [
        (13.54, 13.66, [13.63, 13.57]),
        (0.1, 0.7, [0.55, 0.25]),
        (1.11, 1.23, [1.14, 1.2]),
        (2.3, 2.9, [2.45, 2.75]),
        (-2.9, -2.3, [-2.45, -2.75]),
    ] {
        let mut values = vec![on[0], on[1], on[0], on[1], on[0], on[0], on[0], on[1], on[1], u, l];
        values.extend([on[0], on[1]]);
        check(
            referee,
            PRE_CONTROL,
            readings(&values),
            &pre_control_settings(json!(l), json!(u), Value::Null),
            &format!("Pre-Control readings on the lines of {l} to {u}"),
        )?;
    }
    check(
        referee,
        PRE_CONTROL,
        readings(&[0.06, 0.06, 0.05, 0.05, 0.05, 0.06, 0.07]),
        &pre_control_settings(Value::Null, json!(0.1), json!(0.02)),
        "Pre-Control readings on the line of 0.02 to 0.1",
    )?;
    check(
        referee,
        PRE_CONTROL,
        readings(&[20.15, 20.15, 20.3, 20.3, 20.3, 20.15, 20.1]),
        &pre_control_settings(json!(20.0), Value::Null, json!(20.3)),
        "Pre-Control readings on the line of 20 with a target of 20.3",
    )?;
    // Limits thirty powers of ten apart: the line 2.5e29 + 7.5e-31, a reading of 2.5e29 just below it.
    check(
        referee,
        PRE_CONTROL,
        readings(&[2.5e29, 2.5e29, 5e29, 5e29, 5e29, 5e29, 5e29, 7.5e29, 7.5e29]),
        &pre_control_settings(json!(1e-30), json!(1e30), Value::Null),
        "Pre-Control limits sixty powers of ten apart",
    )?;
    check(referee, PRE_CONTROL, readings(&[]), &lines, "Pre-Control with no readings")?;
    let bad = pre_control_settings(json!(5), json!(1), Value::Null);
    check(referee, PRE_CONTROL, readings(&[3.0]), &bad, "Pre-Control limits the wrong way round")?;

    let one = |planned: f64, down: f64, cycle: f64, total: f64, good: f64, unit: &str, cycle_unit: &str| {
        let input = json!({
            "planned": [planned], "downtime": [down], "cycle": [cycle], "total": [total], "good": [good],
            "timeUnit": unit, "cycleUnit": cycle_unit,
        });
        oee_case(&input)
    };
    let (columns, settings) = one(1e-150, 1e-151, 1e-160, 1e9, 9e8, "seconds", "seconds");
    check(referee, OEE, columns, &settings, "OEE near 1e-150")?;
    let (columns, settings) = one(1e200, 1e199, 1e180, 1e19, 1e19, "hours", "minutes");
    check(referee, OEE, columns, &settings, "OEE near 1e200")?;
    let (columns, settings) = one(480.0, 0.0, 60.0, 600.0, 600.0, "minutes", "seconds");
    check(referee, OEE, columns, &settings, "OEE faster than the ideal cycle")?;
    let (columns, settings) = one(480.0, 480.0, 60.0, 600.0, 600.0, "minutes", "seconds");
    check(referee, OEE, columns, &settings, "OEE with the whole time down")?;
    let (columns, settings) = one(480.0, 20.0, 60.0, 600.0, 601.0, "minutes", "seconds");
    check(referee, OEE, columns, &settings, "OEE with more good than total")?;
    Ok(())
}
