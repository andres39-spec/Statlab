//! Stat › Quality Tools › Capability analysis and Capability summary: the Show-code Python against
//! the Rust engine, on the reference datasets, on seeded random worksheets with every estimate of
//! σ within, one- and two-sided limits, targets, known values, intervals and the summary's charts,
//! and on edge cases, agreeing to 12 significant digits or both refusing the data (v1's
//! `capability.differential.test.ts`).

use serde_json::{Value, json};
use statlab_core::random::{Random, SeededRandom, create_random};
use statlab_data::worksheet::{Column, Worksheet};

use super::descriptive::random_values;
use super::{Difference, Referee, Test, Verdict, check, none, numbers, numeric, reference, sheet, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("capability: the reference datasets, as an analysis and as a summary", references),
    ("capability: 100 seeded random worksheets, with every estimate of σ and setting", random_worksheets),
    ("capability: flat data, one value, values on the limits, a gap in every subgroup", edges),
    ("capability: refusals where Python raises, no limits or a target alone", refusals),
    ("capability: the last of a repeated column name in rows", repeated_names),
];

const SUBGROUP_METHODS: [&str; 3] = ["pooled", "rbar", "sbar"];
const INDIVIDUAL_METHODS: [&str; 3] = ["average-mr", "median-mr", "mssd"];

fn base() -> Value {
    json!({
        "layout": "column",
        "columns": [0],
        "subgroup": { "kind": "number", "value": 1 },
        "lsl": null,
        "usl": null,
        "target": null,
        "subgroupMethod": "pooled",
        "individualMethod": "average-mr",
        "unbiased": true,
        "historical": { "mean": null, "sigma": null },
        "tolerance": 6,
        "confidence": null,
        "zValues": false,
        "tests": [1, 2, 3, 4, 5, 6, 7, 8],
    })
}

/// Z.bench is −Φ⁻¹(p) of the total fraction out of spec, p, a sum whose last bit the two engines
/// may round differently; that moves Z.bench by up to ε/φ(Z.bench), 10⁻¹¹ at Z.bench = −4.6, where
/// p is 1 − 2·10⁻⁶. Within 8 such units the two agree as far as p lets them.
fn conditioned(found: Vec<Difference>) -> Vec<Difference> {
    found
        .into_iter()
        .filter(|d| {
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            if !d.path.ends_with(".bench") {
                return true;
            }
            let density = (-(a * a) / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt();
            (a - b).abs() > 8.0 * f64::EPSILON / density
        })
        .collect()
}

fn id(analysis: &str) -> String {
    format!("stat.quality.capability.{analysis}")
}

/// What the two engines did: the differences left once Z.bench's rounding is allowed for, or none
/// when both refused.
fn verdict(referee: &mut Referee, analysis: &str, worksheet: &Worksheet, settings: &Value) -> Result<Option<Vec<Difference>>> {
    Ok(match referee.verdict(&id(analysis), worksheet, settings)? {
        Verdict::Differ(found) => Some(conditioned(found)),
        Verdict::BothRefused => None,
    })
}

fn agree(referee: &mut Referee, analysis: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    match verdict(referee, analysis, worksheet, settings)? {
        Some(found) => none(&found, label),
        None => Err(format!("{label}: both refused")),
    }
}

/// The worksheet and settings that give a reference case.
fn setup(case: &Value) -> (Worksheet, Value) {
    let data = &case["data"];
    let given = &case["settings"];
    let mut settings = base();
    let mut columns: Vec<Column> = Vec::new();
    if let Some(rows) = data["rows"].as_array() {
        let width = rows[0].as_array().map_or(0, Vec::len);
        for j in 0..width {
            columns.push(numeric(&format!("X{}", j + 1), rows.iter().map(|row| row[j].as_f64()).collect()));
        }
        settings["layout"] = json!("rows");
        settings["columns"] = json!((0..width).collect::<Vec<_>>());
    } else {
        columns.push(numeric("Data", values_of(&data["values"])));
        if data["ids"].is_array() {
            columns.push(numeric("ID", values_of(&data["ids"])));
            settings["subgroup"] = json!({ "kind": "column", "column": 1 });
        } else {
            settings["subgroup"] = json!({ "kind": "number", "value": data["size"].as_f64().unwrap_or(1.0) });
        }
    }
    for key in ["lsl", "usl", "target"] {
        settings[key] = given[key].clone();
    }
    let within = given["within"].as_str().unwrap_or("pooled");
    if INDIVIDUAL_METHODS.contains(&within) {
        settings["individualMethod"] = json!(within);
    } else {
        settings["subgroupMethod"] = json!(within);
    }
    settings["unbiased"] = json!(given["unbiased"].as_bool().unwrap_or(true));
    settings["historical"] = json!({ "mean": given["mean"], "sigma": given["sigma"] });
    settings["tolerance"] = json!(given["K"].as_f64().unwrap_or(6.0));
    if let Some(level) = given["level"].as_f64().filter(|&level| level != 0.0) {
        settings["confidence"] = json!({ "level": level, "sides": given["sides"].as_str().unwrap_or("two") });
    }
    (sheet(columns), settings)
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("capability.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let (worksheet, settings) = setup(case);
        for analysis in ["normal", "summary"] {
            agree(referee, analysis, &worksheet, &settings, &format!("{}, {analysis}", case["name"]))?;
        }
    }
    Ok(())
}

fn pick<T: Clone>(random: &mut SeededRandom, items: &[T]) -> T {
    items[(random.next() * items.len() as f64).floor() as usize].clone()
}

fn random_worksheets(referee: &mut Referee) -> Result<()> {
    let seed = std::env::var("SEED").ok().and_then(|seed| seed.parse().ok()).unwrap_or(20261209);
    let mut random = create_random(seed);
    let mut refused = 0;
    for k in 0..100 {
        let values = random_values(&mut random);
        let name = pick(&mut random, &["Diameter", "Width", ""]);
        let mut columns = vec![numeric(if name.is_empty() { "C1" } else { name }, values.clone())];
        let mut settings = base();
        let rows = values.len();
        let layout = random.next();
        if layout < 0.35 {
            settings["subgroup"] = json!({ "kind": "number", "value": pick(&mut random, &[1, 1, 2, 3, 5, 8, 10]) });
        } else if layout < 0.7 {
            let width = pick(&mut random, &[1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 12.0]);
            let lot = (0..rows).map(|i| Some((i as f64 / width).floor() + if random.next() < 0.05 { 0.5 } else { 0.0 })).collect();
            columns.push(numeric("Lot", lot));
            settings["subgroup"] = json!({ "kind": "column", "column": 1 });
        } else {
            let width = pick(&mut random, &[2, 3, 4, 5]);
            for j in 1..width {
                let mut more = random_values(&mut random);
                more.truncate(rows);
                columns.push(numeric(&format!("X{}", j + 1), more));
            }
            settings["layout"] = json!("rows");
            settings["columns"] = json!((0..columns.len()).collect::<Vec<_>>());
        }
        settings["subgroupMethod"] = json!(pick(&mut random, &SUBGROUP_METHODS));
        settings["individualMethod"] = json!(pick(&mut random, &INDIVIDUAL_METHODS));
        settings["unbiased"] = json!(random.next() < 0.7);
        // Limits about the data, one or both sides, now and then crossing or right on it.
        let finite: Vec<f64> = values.iter().flatten().copied().collect();
        let center = if finite.is_empty() { 0.0 } else { finite[(random.next() * finite.len() as f64).floor() as usize] };
        let spread = if finite.is_empty() {
            1.0
        } else {
            let range = finite.iter().copied().fold(f64::NEG_INFINITY, f64::max) - finite.iter().copied().fold(f64::INFINITY, f64::min);
            if range == 0.0 || range.is_nan() { 1.0 } else { range }
        };
        let sides = (random.next() * 3.0).floor() as u32;
        settings["lsl"] = if sides != 2 { json!(center - spread * random.next() * 1.5) } else { Value::Null };
        settings["usl"] = if sides != 1 { json!(center + spread * random.next() * 1.5) } else { Value::Null };
        if random.next() < 0.3 {
            // A target between the limits (one outside them is refused, a case of its own).
            let mut target = center + spread * (random.next() - 0.5);
            if let Some(lsl) = settings["lsl"].as_f64() {
                target = target.max(lsl);
            }
            if let Some(usl) = settings["usl"].as_f64() {
                target = target.min(usl);
            }
            settings["target"] = json!(target);
        }
        if random.next() < 0.25 {
            let mean = if random.next() < 0.5 { Some(center) } else { None };
            let sigma = if random.next() < 0.7 { Some(spread * random.next() * 0.5 + 1e-9) } else { None };
            settings["historical"] = json!({ "mean": mean, "sigma": sigma });
        }
        settings["tolerance"] = json!(pick(&mut random, &[6.0, 6.0, 4.0, 5.15, 8.0]));
        if random.next() < 0.5 {
            let level = pick(&mut random, &[90.0, 95.0, 99.0, 99.9, 50.0]) / 100.0;
            settings["confidence"] = json!({ "level": level, "sides": pick(&mut random, &["two", "lower"]) });
        }
        settings["tests"] = json!((1..=8).filter(|_| random.next() < 0.6).collect::<Vec<u32>>());
        let analysis = if random.next() < 0.5 { "normal" } else { "summary" };
        match verdict(referee, analysis, &sheet(columns), &settings)? {
            None => refused += 1,
            Some(found) => none(&found, &format!("case {k}: {analysis}"))?,
        }
    }
    // Both give a result, with missing values where there are too few values, for nearly every
    // worksheet.
    check(refused < 5, || format!("{refused} refused"))
}

/// The base settings with these changed.
fn with(changes: Value) -> Value {
    let mut settings = base();
    for (key, value) in changes.as_object().into_iter().flatten() {
        settings[key] = value.clone();
    }
    settings
}

fn edges(referee: &mut Referee) -> Result<()> {
    let n = |v: f64| Some(v);
    let edges: Vec<(&str, Vec<Option<f64>>, Value)> = vec![
        ("flat", vec![n(5.0); 6], json!({ "lsl": 4, "usl": 6 })),
        ("flat subgroups", vec![n(5.0); 6], json!({ "lsl": 4, "usl": 6, "subgroup": { "kind": "number", "value": 3 } })),
        ("one value", vec![n(5.0)], json!({ "lsl": 4, "usl": 6 })),
        ("two values", vec![n(5.0), n(5.5)], json!({ "usl": 6, "individualMethod": "mssd" })),
        ("on the limits", [4.0, 6.0, 4.0, 6.0, 5.0, 5.0].map(n).to_vec(), json!({ "lsl": 4, "usl": 6, "target": 5 })),
        (
            "outside",
            [1.0, 2.0, 3.0, 9.0, 10.0, 11.0].map(n).to_vec(),
            json!({ "lsl": 4, "usl": 6, "confidence": { "level": 0.95, "sides": "two" } }),
        ),
        (
            "gaps",
            vec![n(1.0), None, n(2.0), n(3.0), None, n(4.0), n(5.0), None, n(6.0)],
            json!({ "lsl": 0, "usl": 7, "subgroup": { "kind": "number", "value": 3 }, "subgroupMethod": "rbar" }),
        ),
        (
            "singletons in subgroups",
            vec![n(1.0), None, None, n(3.0), None, None, n(5.0), n(6.0), n(7.0)],
            json!({ "lsl": 0, "usl": 8, "subgroup": { "kind": "number", "value": 3 }, "subgroupMethod": "sbar" }),
        ),
        (
            "known σ",
            [4.9, 5.1, 5.0, 5.2].map(n).to_vec(),
            json!({ "lsl": 4, "usl": 6, "historical": { "mean": 5, "sigma": 0.1 }, "confidence": { "level": 0.9, "sides": "lower" } }),
        ),
        (
            "target outside",
            [4.9, 5.1, 5.0, 5.2].map(n).to_vec(),
            json!({ "lsl": 4, "usl": 6, "target": 7, "confidence": { "level": 0.95, "sides": "two" } }),
        ),
        ("huge", [1e300, 1.5e300, 1.2e300, 1.1e300].map(n).to_vec(), json!({ "lsl": 0, "usl": 2e300 })),
    ];
    for (name, values, changes) in edges {
        let worksheet = sheet(vec![numeric("X", values)]);
        for analysis in ["normal", "summary"] {
            if let Some(found) = verdict(referee, analysis, &worksheet, &with(changes.clone()))? {
                none(&found, &format!("{name}, {analysis}"))?;
            }
        }
    }
    Ok(())
}

fn refusals(referee: &mut Referee) -> Result<()> {
    let worksheet = sheet(vec![numbers("X", &[4.0, 5.0, 6.0, 5.5, 4.5])]);
    check(verdict(referee, "normal", &worksheet, &base())?.is_none(), || "no limits: not both refused".to_owned())?;
    check(verdict(referee, "normal", &worksheet, &with(json!({ "target": 5 })))?.is_none(), || {
        "a target alone: not both refused".to_owned()
    })
}

fn repeated_names(referee: &mut Referee) -> Result<()> {
    let worksheet =
        sheet(vec![numbers("X", &[1.0, 2.0, 3.0, 4.0]), numbers("X", &[2.0, 3.0, 4.0, 5.0]), numbers("Y", &[1.5, 2.5, 3.5, 4.5])]);
    agree(referee, "summary", &worksheet, &with(json!({ "layout": "rows", "columns": [0, 1, 2], "lsl": 0, "usl": 6 })), "rows")
}
