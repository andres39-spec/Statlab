//! Repairable systems: the Show-code Python, which keeps the mean cumulative function in exact
//! fractions and finds the shape by Brent's method, against the Rust engine's running sums in
//! double-double and Newton's, on every reference case, 60 seeded random fleets (one to three
//! groups, both models and every method, watches that end with a repair or without one, ties,
//! costs, one system alone, levels of 80% to 99%) and the edges: repairs all at the end, none at
//! all, one, the same age, ages near 1e±150 and a billion off.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Referee, Verdict, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("repairable systems: the reference cases", references),
    ("repairable systems: 60 seeded random fleets", random),
    ("repairable systems: repairs at the end, none, one, ties, far ages", edges),
];

/// One system: its ages at repairs, what they cost, the end of its watch (none: its last repair)
/// and its group.
#[derive(Clone, Default)]
struct System {
    times: Vec<f64>,
    costs: Option<Vec<f64>>,
    end: Option<f64>,
    group: usize,
}

/// How to follow them.
#[derive(Clone)]
struct How<'a> {
    model: &'a str,
    method: &'a str,
    level: f64,
    at: Vec<f64>,
    ahead: Option<f64>,
}

impl Default for How<'_> {
    fn default() -> Self {
        How { model: "power-law", method: "ml", level: 0.95, at: Vec::new(), ahead: None }
    }
}

/// How far a number may part beyond 12 digits of itself: a test's statistic that adds terms of both
/// signs (Laplace's z, A²) and its p-value keep the digits of the terms, not of a sum near 0.
fn allowed(path: &str) -> f64 {
    if path.ends_with(".z") || path.ends_with(".a2") || path.ends_with(".p") || path.ends_with(".chi") { 1e-12 } else { 1e-13 }
}

/// Whether both engines gave a result; an error if they disagree.
fn follow(referee: &mut Referee, systems: &[System], how: &How, label: &str) -> Result<bool> {
    let (mut age, mut row, mut system, mut group, mut cost) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (i, s) in systems.iter().enumerate() {
        let mut add = |t: f64, what: &str, price: Option<f64>| {
            age.push(Some(t));
            row.push(Some(what.to_owned()));
            system.push(Some(format!("S{}", i + 1)));
            group.push(Some(["A", "B", "C"][s.group].to_owned()));
            cost.push(price);
        };
        for (j, &t) in s.times.iter().enumerate() {
            add(t, "Repair", s.costs.as_ref().map(|costs| costs[j]));
        }
        if let Some(end) = s.end {
            add(end, "End", None);
        }
    }
    let columns: Vec<Column> =
        vec![numeric("Age", age), text("What", row), text("System", system), text("Maker", group), numeric("Cost", cost)];
    let settings = json!({
        "time": 0,
        "status": 1,
        "ended": "End",
        "system": 2,
        "group": if systems.iter().any(|s| s.group > 0) { 3 } else { -1 },
        "cost": if systems.iter().any(|s| s.costs.is_some()) { 4 } else { -1 },
        "model": how.model,
        "method": how.method,
        "level": how.level,
        "at": how.at,
        "ahead": how.ahead,
    });
    match referee.verdict("stat.reliability.repairable", &sheet(columns), &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    !super::within(a, b, allowed(&d.path) * (1.0 + a.abs().max(b.abs())))
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

fn floats(value: &Value) -> Vec<f64> {
    value.as_array().into_iter().flatten().filter_map(Value::as_f64).collect()
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("repairable-systems.json")?;
    let cases = refs["cases"].as_array().ok_or("no cases")?;
    for case in cases {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let systems: Vec<System> = input["systems"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|s| System {
                times: floats(&s["times"]),
                costs: s["costs"].is_array().then(|| floats(&s["costs"])),
                end: if s["failure"].as_bool() == Some(true) { None } else { s["end"].as_f64() },
                group: s["group"].as_u64().unwrap_or(0) as usize,
            })
            .collect();
        let how = How {
            model: input["model"].as_str().unwrap_or("power-law"),
            method: input["method"].as_str().unwrap_or("ml"),
            level: input["level"].as_f64().unwrap_or(0.95),
            at: floats(&input["at"]),
            ahead: input["ahead"].as_f64(),
        };
        if !follow(referee, &systems, &how, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    if cases.len() < 26 { Err(format!("only {} reference cases", cases.len())) } else { Ok(()) }
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20_261_228);
    let mut followed = 0;
    for k in 0..60 {
        let groups = 1 + k % 3;
        let shape = [0.6, 1.0, 1.7, 3.0][(random.next() * 4.0).floor() as usize];
        let scale = [0.5, 40.0, 3000.0][(random.next() * 3.0).floor() as usize];
        // Ages on a coarse grid make ties.
        let grid = scale / [4.0, 100.0, 1000.0][(random.next() * 3.0).floor() as usize];
        let count = if k % 10 == 9 { groups } else { groups * (2 + (random.next() * 6.0).floor() as usize) };
        let systems: Vec<System> = (0..count)
            .map(|i| {
                let end = ((scale * (1.0 + 3.0 * random.next()) / grid).round() * grid * 1e6).round() / 1e6;
                let (mut passed, mut times) = (0.0, Vec::new());
                loop {
                    passed -= random.next().ln();
                    let t = ((scale * f64::powf(passed, 1.0 / shape) / grid).ceil() * grid * 1e6).round() / 1e6;
                    if t > end {
                        break;
                    }
                    times.push(t);
                }
                let until_repair = !times.is_empty() && random.next() < 0.3;
                System {
                    costs: (k % 4 == 2).then(|| times.iter().map(|_| (random.next() * 50_000.0).round() / 100.0).collect()),
                    end: (!until_repair).then_some(end),
                    times,
                    group: i % groups,
                }
            })
            .collect();
        let how = How {
            model: if k % 5 == 4 { "poisson" } else { "power-law" },
            method: ["ml", "conditional", "ml", "least-squares"][(k / 3) % 4],
            level: [0.95, 0.8, 0.99][(k / 2) % 3],
            at: if k % 3 == 1 { vec![scale / 3.0, 2.0 * scale] } else { Vec::new() },
            ahead: (k % 2 == 0).then_some(scale / 2.0),
        };
        let label = format!("random fleet {k} ({}, {}, {count} systems in {groups} groups)", how.model, how.method);
        // A fleet can have a group with no repair; then both engines must refuse it alike.
        followed += usize::from(follow(referee, &systems, &how, &label)?);
    }
    if followed < 50 { Err(format!("only {followed} random fleets were followed")) } else { Ok(()) }
}

fn edges(referee: &mut Referee) -> Result<()> {
    let of = |times: &[f64], end: Option<f64>| System { times: times.to_vec(), end, ..System::default() };
    let refused = |referee: &mut Referee, systems: &[System], how: &How, label: &str| {
        if follow(referee, systems, how, label)? { Err(format!("{label}: not refused")) } else { Ok(()) }
    };
    let kept = |referee: &mut Referee, systems: &[System], how: &How, label: &str| {
        if follow(referee, systems, how, label)? { Ok(()) } else { Err(format!("{label}: refused")) }
    };
    let usual = How::default();
    let steady = How { model: "poisson", ahead: Some(5.0), ..How::default() };
    refused(referee, &[of(&[], Some(100.0)), of(&[], Some(80.0))], &usual, "no repair")?;
    kept(referee, &[of(&[], Some(100.0)), of(&[], Some(80.0))], &steady, "no repair, a constant rate")?;
    refused(referee, &[of(&[100.0, 100.0], Some(100.0))], &usual, "every repair at the end")?;
    refused(referee, &[of(&[100.0], None)], &usual, "one repair that ends the watch")?;
    kept(referee, &[of(&[100.0], None)], &steady, "one repair that ends the watch, a constant rate")?;
    refused(referee, &[of(&[0.0, 50.0], Some(100.0))], &usual, "a repair at age 0")?;
    refused(referee, &[of(&[50.0], None)], &How { method: "conditional", ..How::default() }, "no repair before the end")?;
    refused(referee, &[of(&[50.0, 50.0], Some(90.0))], &How { method: "least-squares", ..How::default() }, "one age, least squares")?;
    kept(referee, &[of(&[50.0, 50.0], Some(90.0))], &usual, "two repairs at one age")?;
    for method in ["ml", "conditional", "least-squares"] {
        let how = How { method, ahead: Some(10.0), at: vec![1.0, 500.0], ..How::default() };
        kept(referee, &[of(&[12.0, 30.0, 44.0, 61.0, 70.0], Some(80.0))], &how, &format!("one system, {method}"))?;
        kept(referee, &[of(&[12.0, 30.0, 44.0, 61.0, 70.0], None)], &how, &format!("one system until its last repair, {method}"))?;
    }
    // Every system repaired at the same ages: no spread between them.
    let alike = vec![of(&[10.0, 25.0, 60.0], Some(80.0)); 4];
    kept(referee, &alike, &usual, "systems alike")?;
    // The groups of one system each, and a group whose watch ends before the other's first repair.
    let mut two = vec![of(&[10.0, 25.0], Some(40.0)), of(&[60.0, 70.0, 75.0], Some(80.0))];
    two[1].group = 1;
    kept(referee, &two, &usual, "a group a system, apart in age")?;
    let base = [vec![3.0, 11.0, 20.0, 26.0], vec![8.0, 15.0, 29.0], vec![21.0, 27.0]];
    for (scale, shift, what) in [(1e150, 0.0, "near 1e150"), (1e-150, 0.0, "near 1e-150"), (1.0, 1e9, "a billion off")] {
        let far = |v: f64| v * scale + shift;
        let systems: Vec<System> = base.iter().map(|t| of(&t.iter().map(|&t| far(t)).collect::<Vec<_>>(), Some(far(30.0)))).collect();
        for method in ["ml", "conditional"] {
            kept(referee, &systems, &How { method, ..How::default() }, &format!("ages {what}, {method}"))?;
        }
        kept(referee, &systems, &How { model: "poisson", ..How::default() }, &format!("ages {what}, a constant rate"))?;
    }
    Ok(())
}
