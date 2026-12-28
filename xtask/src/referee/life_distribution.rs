//! Distribution analysis of life data (P11): the Show-code Python against the Rust engine, on the
//! reference cases a dialog can give, seeded random life tests (every distribution, method and
//! question; units still running, looks now and then, repeats, groups and ways to fail) and the
//! edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::settings::{LIFE_DISTRIBUTIONS, life_threshold};
use statlab_data::worksheet::{Column, Worksheet};
use statlab_report::scripts::analyses::analysis_run;

use super::{Difference, Referee, Verdict, none, numeric, reference, sheet, text, texts};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("life distribution: the reference cases", references),
    ("life distribution: 20 seeded random fits", |referee| random(referee, "fit", 20)),
    ("life distribution: 8 seeded random comparisons", |referee| random(referee, "compare", 8)),
    ("life distribution: 20 seeded random survival curves", |referee| random(referee, "survival", 20)),
    ("life distribution: 12 seeded random tests with several ways to fail", |referee| random(referee, "modes", 12)),
    ("life distribution: the edges", edges),
];

const LIFE: &str = "stat.reliability.distribution";

/// One sample's rows: the last time each unit was seen running, the first it was found failed, how
/// many, and which way.
#[derive(Default)]
struct Rows {
    start: Vec<Option<f64>>,
    end: Vec<Option<f64>>,
    count: Vec<Option<f64>>,
    group: Vec<Option<String>>,
    mode: Vec<Option<String>>,
}

impl Rows {
    fn push(&mut self, start: Option<f64>, end: Option<f64>, count: Option<f64>, group: usize, mode: Option<u64>) {
        self.start.push(start);
        self.end.push(end);
        self.count.push(count.or(Some(1.0)));
        self.group.push(Some(format!("Sample {}", group + 1)));
        self.mode.push(mode.map(|k| format!("Way {}", k + 1)));
    }

    /// The worksheet: times, the end of each look, whether it still ran, counts, groups and ways.
    fn columns(self, modes: bool) -> Vec<Column> {
        let status = self.end.iter().map(|end| Some(if end.is_some() { "Failed" } else { "Running" }.to_owned())).collect::<Vec<_>>();
        let time = if modes { self.start.iter().zip(&self.end).map(|(s, e)| e.or(*s)).collect() } else { self.start };
        vec![
            numeric("Seen running", time),
            numeric("Found failed", self.end),
            text("Status", status),
            numeric("Units", self.count),
            text("Sample", self.group),
            text("What failed", self.mode),
        ]
    }
}

/// Settings over the columns of `Rows`, with what the case changes.
fn settings(modes: bool, groups: bool, changes: Value) -> Value {
    let mut out = json!({
        "time": 0, "end": if modes { -1 } else { 1 }, "status": if modes { 2 } else { -1 },
        "censored": null, "stopTime": null, "stopFailures": null, "frequencies": 3, "group": if groups { 4 } else { -1 },
        "mode": if modes { 5 } else { -1 }, "analysis": "fit", "distribution": "weibull", "distributions": ["weibull"],
        "method": "ml", "assumed": null, "positions": "median", "estimate": "kaplan-meier", "cuts": [], "percents": [], "times": [],
        "confidence": 0.95,
    });
    for (key, value) in changes.as_object().into_iter().flatten() {
        out[key] = value.clone();
    }
    out
}

/// How near the two must be. The Python repeats the engine's formulas with its own sums and
/// optimizer, so estimates found by iterating agree to about 1e-11; standard errors, limits and
/// tests rest on second derivatives there, and a threshold, along which the likelihood is nearly
/// flat, is found only to about 1e-9 of the times' spread, which its errors and limits multiply.
/// Hazards and chances below 1e-200 are held to nothing but being that small.
fn bound(analysis: &Value, families: &[&Value]) -> f64 {
    let threshold = families.iter().filter_map(|family| family.as_str()).any(life_threshold);
    match analysis.as_str() {
        Some("survival") => 1e-11,
        _ if threshold => 1e-6,
        _ => 1e-9,
    }
}

/// The differences left once those bounds are allowed, and what the engine only echoes of the
/// settings.
fn beyond(found: Vec<Difference>, bound: f64) -> Vec<Difference> {
    found
        .into_iter()
        .filter(|d| {
            if ["result.analysis", "result.confidence", "result.z"].contains(&d.path.as_str()) {
                return false;
            }
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            let size = a.abs().max(b.abs());
            size > 1e-200 && !super::within(a, b, bound * size)
        })
        .collect()
}

/// The same for Help › Examples' steps, by the engine's input.
pub(super) fn slack(command: &str, input: &Value, found: Vec<Difference>) -> Vec<Difference> {
    if command != LIFE {
        return found;
    }
    let families: Vec<&Value> = input["families"].as_array().into_iter().flatten().collect();
    beyond(found, bound(&input["analysis"], &families))
}

/// Whether both engines gave a result; an error if they disagree.
fn check(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    read(&worksheet, settings, label)?;
    let families: Vec<&Value> =
        std::iter::once(&settings["distribution"]).chain(settings["distributions"].as_array().into_iter().flatten()).collect();
    let bound = bound(&settings["analysis"], &families);
    match referee.verdict(LIFE, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&beyond(found, bound), label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

/// The engine's result read as the app reads it, into a result it can show.
fn read(worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    let run = analysis_run(LIFE, worksheet, settings, DEFAULT_REGIONAL, &natural_compare).map_err(|error| format!("{label}: {error}"))?;
    let Ok(output) = statlab_engine::run(&run.command, &run.input.to_string()) else { return Ok(()) };
    let value = json::parse(&output).map_err(|error| format!("{label}: {error}"))?;
    let status = run.finished_status(Some(&value));
    match json::get(Some(&status), "state") {
        Some(json::Js::String(state)) if state == "done" => Ok(()),
        _ => Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status))),
    }
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("life-distribution.json")?;
    let mut checked = 0;
    for case in refs.as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let analysis = input["analysis"].as_str().unwrap_or("fit");
        let modes = analysis == "modes";
        let samples = input["samples"].as_array().ok_or("no samples")?;
        let mut rows = Rows::default();
        let mut dialog = true;
        for (k, sample) in samples.iter().enumerate() {
            for i in 0..sample["start"].as_array().ok_or("no times")?.len() {
                let (start, end) = (sample["start"][i].as_f64(), sample["end"][i].as_f64());
                // The ways to fail take each time as it happened.
                dialog &= !modes || end.is_none() || start == end;
                rows.push(start, end, sample["count"][i].as_f64(), k, sample["mode"][i].as_u64());
            }
        }
        let families = input["families"].as_array().cloned().unwrap_or_else(|| vec![json!("weibull")]);
        // A set of ways to fail of which one never struck is a set without it to the builder.
        let struck = (0..input["modes"].as_u64().unwrap_or(0))
            .all(|k| samples.iter().any(|s| s["mode"].as_array().is_some_and(|m| m.contains(&json!(k)))));
        if !dialog || !struck {
            continue;
        }
        let mut changes = json!({ "analysis": analysis, "distribution": families[0], "distributions": families });
        for key in ["method", "assumed", "positions", "estimate", "cuts", "percents", "times", "confidence"] {
            if !input[key].is_null() {
                changes[key] = input[key].clone();
            }
        }
        checked += usize::from(check(referee, rows.columns(modes), &settings(modes, samples.len() > 1, changes), label)?);
    }
    if checked < 55 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

/// A life from a distribution, its chance uniform.
fn life(random: &mut impl Random, family: &str, spread: f64) -> f64 {
    let u = random.next().clamp(1e-9, 1.0 - 1e-9);
    let z = match family {
        "lognormal" | "lognormal3" | "normal" => statlab_core::pymath::normal_inv_cdf(u),
        "loglogistic" | "loglogistic3" | "logistic" => (u / (1.0 - u)).ln(),
        "largest-extreme" => -(-u.ln()).ln(),
        _ => (-(1.0 - u).ln()).ln(),
    };
    if matches!(family, "normal" | "logistic" | "smallest-extreme" | "largest-extreme") {
        10.0 + spread * z
    } else {
        (spread * z).exp() + if life_threshold(family) { 0.5 } else { 0.0 }
    }
}

/// To four significant digits, as a worksheet holds them.
fn written(x: f64) -> f64 {
    format!("{x:.3e}").parse().unwrap_or(x)
}

fn random(referee: &mut Referee, analysis: &str, count: usize) -> Result<()> {
    let modes = analysis == "modes";
    let mut random = create_random(19581201 + analysis.len() as u32 * 7);
    let mut checked = 0;
    for n in 0..count {
        let families: Vec<&str> =
            LIFE_DISTRIBUTIONS.iter().copied().filter(|family| !modes || !life_threshold(family)).cycle().skip(n * 5).take(3).collect();
        let family = families[0];
        let scale = [1000.0, 1.0, 0.01, 1e5][n % 4];
        let spread = 0.2 + random.next();
        let looks = !modes && n % 3 == 2;
        let groups = [1, 1, 2, 1, 3][n % 5];
        let mut rows = Rows::default();
        for group in 0..groups {
            let size = 8 + (random.next() * 25.0) as usize;
            let mut lives: Vec<f64> = (0..size).map(|_| written(scale * life(&mut random, family, spread))).collect();
            lives.sort_by(f64::total_cmp);
            // Stopped once most have failed, or watched for a while of its own each.
            let stop = lives[size * 3 / 4];
            for (i, life) in lives.iter().enumerate() {
                let seen = if n % 2 == 0 { stop } else { written(life * (0.6 + random.next())) };
                let units = if n % 4 == 1 { Some(1.0 + (random.next() * 3.0).floor()) } else { None };
                let (start, end) = if looks {
                    // A look every sixth of the way, and a few failures seen as they happened.
                    let every = written(lives[size - 1] / 6.0);
                    let look = (life / every).floor();
                    match (i % 7, look) {
                        (3, _) => (Some(*life), Some(*life)),
                        (_, look) if look >= 5.0 => (Some(5.0 * every), None),
                        (_, 0.0) => (None, Some(every)),
                        _ => (Some(look * every), Some((look + 1.0) * every)),
                    }
                } else if *life <= seen {
                    (Some(*life), Some(*life))
                } else {
                    (Some(seen), None)
                };
                let way = (modes && end.is_some()).then(|| (random.next() * 3.0) as u64);
                rows.push(start, end, units, group, way);
            }
        }
        let top = rows.start.iter().chain(&rows.end).flatten().fold(0.0_f64, |a, b| a.max(*b));
        let confidence = [0.95, 0.9, 0.99][n % 3];
        let positions = ["median", "herd-johnson", "modified-km", "km"][n % 4];
        let mut changes = json!({
            "analysis": analysis, "distribution": family, "distributions": families, "confidence": confidence,
            "method": if n % 4 == 3 { "ls" } else { "ml" }, "positions": positions,
            "estimate": if n % 5 == 4 || (looks && n % 2 == 0) { "actuarial" } else { "kaplan-meier" },
            "percents": [1, 10, 50, 90], "times": [written(0.3 * top), written(1.5 * top)],
        });
        if analysis == "fit" && n % 6 == 0 && !life_threshold(family) && family != "exponential" {
            changes["assumed"] = json!(written(spread));
        }
        let label = format!("{analysis} {n} ({family}, {groups} samples)");
        checked += usize::from(check(referee, rows.columns(modes), &settings(modes, groups > 1, changes), &label)?);
    }
    if checked < count * 3 / 4 {
        return Err(format!("only {checked} of {count} were checked"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|v| Some(*v)).collect::<Vec<_>>();
    let bearings = [455.0, 760.0, 935.0, 1080.0, 1220.0, 1390.0, 1610.0, 1980.0];
    // Times alone, every one a failure; `ran` still running at 2000.
    let simple = |times: &[f64], ran: usize| {
        let mut status = vec![Some("Failed"); times.len()];
        status.extend(vec![Some("Running"); ran]);
        let mut all = some(times);
        all.extend(vec![Some(2000.0); ran]);
        vec![numeric("Hours", all), texts("Status", &status)]
    };
    let on = |changes: Value| {
        let mut out = settings(false, false, json!({ "end": -1, "status": 1, "frequencies": -1, "percents": [10], "times": [500] }));
        for (key, value) in changes.as_object().into_iter().flatten() {
            out[key] = value.clone();
        }
        out
    };
    let agree = |referee: &mut Referee, columns: Vec<Column>, settings: Value, label: &str| -> Result<()> {
        if check(referee, columns, &settings, label)? { Ok(()) } else { Err(format!("{label}: both refused")) }
    };
    let refuse = |referee: &mut Referee, columns: Vec<Column>, settings: Value, label: &str| -> Result<()> {
        if check(referee, columns, &settings, label)? { Err(format!("{label}: neither refused")) } else { Ok(()) }
    };
    for family in LIFE_DISTRIBUTIONS {
        agree(referee, simple(&bearings, 12), on(json!({ "distribution": family })), &format!("the bearings by {family}"))?;
    }
    let every = json!({ "analysis": "compare", "distributions": LIFE_DISTRIBUTIONS });
    agree(referee, simple(&bearings, 0), on(every), "every distribution compared")?;
    // No failures: what a sealed test promises, by an assumed shape and by the exponential.
    agree(referee, simple(&[], 12), on(json!({ "assumed": 2 })), "no failures, the shape assumed")?;
    agree(referee, simple(&[], 12), on(json!({ "distribution": "exponential" })), "no failures, exponential")?;
    refuse(referee, simple(&[], 12), on(json!({})), "no failures and nothing assumed")?;
    agree(referee, simple(&[700.0], 12), on(json!({})), "one failure")?;
    agree(referee, simple(&[700.0], 12), on(json!({ "assumed": 1.5 })), "one failure, the shape assumed")?;
    refuse(referee, simple(&[700.0, 700.0, 700.0], 0), on(json!({})), "every unit at one time")?;
    agree(referee, simple(&[700.0, 700.0, 700.0, 900.0], 3), on(json!({ "analysis": "survival" })), "ties")?;
    agree(referee, simple(&[], 5), on(json!({ "analysis": "survival" })), "a curve without failures")?;
    refuse(referee, simple(&[-3.0, 5.0, 9.0, 12.0], 0), on(json!({})), "a time below 0 for a Weibull")?;
    agree(referee, simple(&[-3.0, 5.0, 9.0, 12.0], 0), on(json!({ "distribution": "normal" })), "a time below 0 for a normal")?;
    // The test stopped at a time, and at the fourth failure.
    let stop = json!({ "status": -1, "stopTime": 1300 });
    agree(referee, simple(&bearings, 0), on(stop), "stopped at a time")?;
    agree(referee, simple(&bearings, 0), on(json!({ "status": -1, "stopFailures": 4 })), "stopped at the fourth failure")?;
    // Far sizes: powers of ten that squares and products would take past the doubles.
    for size in [1e150, 1e-150] {
        let times: Vec<f64> = bearings.iter().map(|t| t * size).collect();
        for (family, analysis) in [("weibull", "fit"), ("lognormal", "fit"), ("normal", "fit"), ("weibull", "survival")] {
            let columns = vec![numeric("Hours", some(&times))];
            let changes = json!({ "status": -1, "distribution": family, "analysis": analysis, "times": [500.0 * size] });
            agree(referee, columns, on(changes), &format!("{family} {analysis} at {size:e}"))?;
        }
    }
    // Missing cells, and a group with no times.
    let columns = vec![
        numeric("Hours", vec![Some(455.0), None, Some(935.0), Some(1080.0), Some(700.0), Some(810.0), None]),
        texts("Status", &[Some("Failed"), Some("Failed"), Some("Running"), Some("Failed"), Some("Failed"), Some("Failed"), None]),
        texts("Design", &[Some("A"), Some("A"), Some("A"), Some("A"), Some("B"), Some("B"), Some("C")]),
    ];
    agree(referee, columns, on(json!({ "group": 2 })), "missing cells and an empty group")?;
    Ok(())
}
