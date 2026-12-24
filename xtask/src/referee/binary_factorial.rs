//! Analyze binary response: the Show-code Python, which takes the design's structure from Analyze
//! factorial design's script and the fit from Binary logistic regression's (Fisher's scoring solved
//! exactly in fractions), against the Rust engine's double-double QR, on the reference cases whose
//! terms are every term up to an order, seeded random designs (full and fractional factorials and
//! Plackett-Burman designs, events of many trials a run or one outcome a run, with center points,
//! blocks, botched runs and every link) and the edges: a billion trials a run, one event in a
//! thousand, separated outcomes and a constant outcome.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::doe_design::{TwoLevel, plackett_burman};
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::Column;
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::scripts::factorial::factorial_terms;

use super::{Referee, Verdict, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("analyze binary response: the reference cases", references),
    ("analyze binary response: 40 seeded random designs", random),
    ("analyze binary response: a billion trials, rare events, separation, a constant outcome", edges),
];

const COMMAND: &str = "stat.doe.factorial.binary";

/// One design: each run's events, its trials (none: one outcome a run, 0 or 1), each factor's
/// coded values (−1, 0, +1 or a botched run's own) with its levels, and the blocks.
struct Data {
    y: Vec<Option<f64>>,
    trials: Option<Vec<Option<f64>>>,
    factors: Vec<Vec<Option<f64>>>,
    ranges: Vec<[f64; 2]>,
    blocks: Option<Vec<Option<f64>>>,
    given: bool,
    link: &'static str,
}

/// A residual, z or likelihood-ratio χ²: the Python's fit is the exact solution of the last scoring
/// step rounded once, the Rust's a double-double QR's, so values that cancel (a residual whose
/// observed and fitted counts nearly agree, a small χ² as the difference of two deviances, a
/// saturated fit's tests of fit, 0 within rounding) are held
/// to 1e-10 rather than to 12 digits.
fn cancels(path: &str) -> bool {
    [".residuals[", ".residual", ".standardized", ".z", ".deviance", ".mean", ".normalScore", ".halfNormalScore", ".chi"]
        .iter()
        .any(|key| path.contains(key))
        || path.ends_with(".p")
        || path.contains(".coefficients[")
        || path.contains(".equations[")
        || path.contains(".effect")
}

/// Whether both engines gave a result; an error if they disagree.
fn fit(referee: &mut Referee, data: &Data, order: usize, curvature: bool, alpha: f64, label: &str) -> Result<bool> {
    let mut columns: Vec<Column> = vec![numeric("Y", data.y.clone())];
    let trials = data.trials.as_ref().map_or(-1, |values| {
        columns.push(numeric("Trials", values.clone()));
        columns.len() as i64 - 1
    });
    let first = columns.len();
    for (j, (codes, [low, high])) in data.factors.iter().zip(&data.ranges).enumerate() {
        let values = codes.iter().map(|code| code.map(|c| (low + high) / 2.0 + c * (high - low) / 2.0)).collect();
        columns.push(numeric(&format!("F{}", j + 1), values));
    }
    let factors: Vec<usize> = (first..first + data.factors.len()).collect();
    let blocks = data.blocks.as_ref().map_or(-1, |values| {
        columns.push(numeric("Block", values.clone()));
        columns.len() as i64 - 1
    });
    let levels: Value = if data.given { json!(data.ranges) } else { Value::Null };
    let settings = json!({
        "response": 0,
        "trials": trials,
        "event": null,
        "factors": factors,
        "levels": levels,
        "blocks": blocks,
        "order": order,
        "curvature": curvature,
        "link": data.link,
        "alpha": alpha,
        "residuals": true,
    });
    let worksheet = sheet(columns);
    read(&worksheet, &settings, label)?;
    match referee.verdict(COMMAND, &worksheet, &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    if cancels(&d.path) {
                        return !super::within(a, b, 1e-10);
                    }
                    true
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

/// The engine's result read as the app reads it.
fn read(worksheet: &statlab_data::worksheet::Worksheet, settings: &Value, label: &str) -> Result<()> {
    let run =
        analysis_run(COMMAND, worksheet, settings, DEFAULT_REGIONAL, &natural_compare).map_err(|error| format!("{label}: {error}"))?;
    let Ok(output) = statlab_engine::run(&run.command, &run.input.to_string()) else { return Ok(()) };
    let value = json::parse(&output).map_err(|error| format!("{label}: {error}"))?;
    let status = run.finished_status(Some(&value));
    match json::get(Some(&status), "state") {
        Some(json::Js::String(state)) if state == "done" => Ok(()),
        _ => Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status))),
    }
}

fn numbers(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|values| values.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

/// The order whose every term up to it these are, if they are.
fn order_of(terms: &Value, k: usize) -> Option<usize> {
    let terms: Vec<Vec<usize>> = serde_json::from_value(terms.clone()).ok()?;
    (1..=k).find(|&order| factorial_terms(k, order) == terms)
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("binary-factorial.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let factors: Vec<Vec<Option<f64>>> = input["factors"].as_array().into_iter().flatten().map(numbers).collect();
        let k = factors.len();
        let Some(order) = order_of(&input["terms"], k) else { continue };
        // A text factor reads as numbers at ±1 here: the coding is the same.
        let ranges: Vec<[f64; 2]> = (0..k)
            .map(|i| {
                input["ranges"][i]
                    .as_array()
                    .map_or([-1.0, 1.0], |pair| [pair[0].as_f64().unwrap_or(-1.0), pair[1].as_f64().unwrap_or(1.0)])
            })
            .collect();
        let given = factors.iter().flatten().flatten().any(|&c| c != -1.0 && c != 0.0 && c != 1.0);
        let data = Data {
            y: numbers(&input["y"]),
            trials: input["trials"].as_array().map(|_| numbers(&input["trials"])),
            factors,
            ranges,
            blocks: input["blocks"].as_array().map(|blocks| blocks.iter().map(|b| b.as_f64().map(|b| b + 1.0)).collect()),
            given,
            link: match input["link"].as_str() {
                Some("normit") => "normit",
                Some("gompit") => "gompit",
                _ => "logit",
            },
        };
        let curvature = input["curvature"].as_bool().unwrap_or(true);
        let alpha = input["alpha"].as_f64().unwrap_or(0.05);
        if !fit(referee, &data, order, curvature, alpha, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
        checked += 1;
    }
    if checked < 6 {
        return Err(format!("only {checked} reference cases have every term up to an order"));
    }
    Ok(())
}

/// The corner runs of a design: a 2-level factorial (full or a fraction) or a Plackett-Burman one.
fn corners(k: usize, runs: usize, pb: bool) -> Vec<Vec<i8>> {
    if pb {
        let design = plackett_burman(runs).expect("a Plackett-Burman design");
        return design.into_iter().map(|row| row[..k].to_vec()).collect();
    }
    let design = TwoLevel::of(k, runs).expect("a 2-level design");
    (0..design.runs())
        .map(|i| {
            let base = |j: usize| if i >> j & 1 == 1 { 1 } else { -1 };
            let mut row: Vec<i8> = (0..design.base).map(base).collect();
            for &generator in &design.generators {
                row.push((0..design.base).filter(|&j| generator >> j & 1 == 1).map(base).product());
            }
            row
        })
        .collect()
}

/// A binomial draw of `trials` with chance `chance`, by counting uniforms.
fn binomial(random: &mut impl Random, trials: usize, chance: f64) -> f64 {
    (0..trials).filter(|_| random.next() < chance).count() as f64
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261229);
    let mut fitted = 0;
    for n in 0..40 {
        let (k, runs, pb) = match n % 5 {
            0 => (2 + n % 3, 1 << (2 + n % 3), false),
            1 => (4, 8, false),
            2 => (5, 16, false),
            3 => (3, 8, false),
            _ => (5 + n % 3, 12, true),
        };
        let design = corners(k, runs, pb);
        // Many trials a run, or one outcome a run replicated several times.
        let one_a_run = n % 4 == 3;
        let replicates = if one_a_run {
            8
        } else if runs >= 12 {
            1
        } else {
            2
        };
        let trials = [20usize, 50, 200][n % 3];
        let centers = if pb { 0 } else { [0, 0, 2, 4][(random.next() * 4.0).floor() as usize] };
        let block_count = if n % 6 == 2 { 2 } else { 1 };
        let effects: Vec<f64> = (0..k).map(|_| (random.next() - 0.5) * 1.6).collect();
        let base = (random.next() - 0.5) * 2.0;
        let link = ["logit", "logit", "normit", "gompit"][n % 4];
        let ranges: Vec<[f64; 2]> = (0..k).map(|j| [[10.0, 20.0], [0.5, 1.5], [150.0, 175.0], [-1.0, 1.0]][j % 4]).collect();
        let mut data = Data {
            y: Vec::new(),
            trials: (!one_a_run).then(Vec::new),
            factors: vec![Vec::new(); k],
            ranges,
            blocks: (block_count > 1).then(Vec::new),
            given: false,
            link,
        };
        let mut rows: Vec<(Vec<i8>, usize)> = Vec::new();
        for replicate in 0..replicates {
            for row in &design {
                rows.push((row.clone(), replicate % block_count));
            }
        }
        for c in 0..centers {
            rows.push((vec![0; k], c % block_count));
        }
        for (row, block) in &rows {
            let mut eta = base;
            for (j, &code) in row.iter().enumerate() {
                eta += effects[j] * f64::from(code) / 2.0;
            }
            if k > 1 {
                eta += 0.3 * f64::from(row[0] * row[1]);
            }
            let chance = 1.0 / (1.0 + (-eta).exp());
            if one_a_run {
                data.y.push(Some(binomial(&mut random, 1, chance)));
            } else {
                data.y.push(Some(binomial(&mut random, trials, chance)));
                if let Some(t) = &mut data.trials {
                    t.push(Some(trials as f64));
                }
            }
            for (j, &code) in row.iter().enumerate() {
                data.factors[j].push(Some(f64::from(code)));
            }
            if let Some(blocks) = &mut data.blocks {
                blocks.push(Some(*block as f64 + 1.0));
            }
        }
        // Botched runs: a few settings off their levels by up to 15%, the levels given.
        if n % 5 == 1 {
            for _ in 0..1 + n % 3 {
                let row = (random.next() * design.len() as f64).floor() as usize;
                let j = (random.next() * k as f64).floor() as usize;
                if let Some(code) = data.factors[j][row].as_mut() {
                    *code *= 1.0 + (random.next() - 0.5) * 0.3;
                }
            }
            data.given = true;
        }
        let order = if one_a_run { 1 } else { [1, 2, 2][n % 3].min(k) };
        let alpha = [0.05, 0.1, 0.01][n % 3];
        let curvature = n % 9 != 5;
        let label = format!(
            "random design {n} ({k} factors in {runs} runs{}, {replicates}×, {centers} centers, order {order}, {link}{})",
            if pb { " PB" } else { "" },
            if one_a_run { ", one outcome a run" } else { "" }
        );
        // A small design can separate the outcomes by chance; both engines then refuse it.
        if fit(referee, &data, order, curvature, alpha, &label)? {
            fitted += 1;
        }
    }
    if fitted < 30 {
        return Err(format!("only {fitted} of the 40 random designs could be fitted"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let full3 = corners(3, 8, false);
    let twice: Vec<Vec<i8>> = full3.iter().chain(full3.iter()).cloned().collect();
    let make = |y: Vec<f64>, trials: Option<Vec<f64>>, rows: &[Vec<i8>]| Data {
        y: y.into_iter().map(Some).collect(),
        trials: trials.map(|t| t.into_iter().map(Some).collect()),
        factors: (0..rows[0].len()).map(|j| rows.iter().map(|row| Some(f64::from(row[j]))).collect()).collect(),
        ranges: vec![[1.0, 3.0]; rows[0].len()],
        blocks: None,
        given: false,
        link: "logit",
    };
    // A billion trials a run.
    let chance = |row: &[i8]| 1.0 / (1.0 + (-(0.2 + 0.4 * f64::from(row[0]) - 0.1 * f64::from(row[1]))).exp());
    let y: Vec<f64> = twice.iter().enumerate().map(|(i, row)| (1e9 * chance(row)).round() + (i as f64 * 37.0) % 101.0).collect();
    if !fit(referee, &make(y, Some(vec![1e9; 16]), &twice), 2, true, 0.05, "a billion trials a run")? {
        return Err("a billion trials a run: both engines refused it".to_owned());
    }
    // Rare events: a few in a thousand.
    let y: Vec<f64> = twice.iter().enumerate().map(|(i, row)| 2.0 + f64::from(row[0] + 1) * 2.0 + (i % 3) as f64).collect();
    if !fit(referee, &make(y, Some(vec![1000.0; 16]), &twice), 1, true, 0.05, "rare events")? {
        return Err("rare events: both engines refused it".to_owned());
    }
    // Outcomes separated by the first factor, and a constant outcome: both refuse.
    let separated: Vec<f64> = twice.iter().map(|row| if row[0] > 0 { 1.0 } else { 0.0 }).collect();
    if fit(referee, &make(separated, None, &twice), 1, true, 0.05, "separated outcomes")? {
        return Err("separated outcomes: an engine fitted them".to_owned());
    }
    // Quasi-complete separation that scoring settles on: runs 4 (all events) and 5 (none) are a
    // foldover pair, and a direction of the coefficients is 0 on the six other runs (M4 review 9).
    let half: Vec<Vec<i8>> = full3.iter().map(|row| vec![row[0], row[1], row[2], row[0] * row[1] * row[2]]).collect();
    let quasi = make(vec![41.0, 22.0, 31.0, 50.0, 0.0, 13.0, 21.0, 4.0], Some(vec![50.0; 8]), &half);
    if fit(referee, &quasi, 1, true, 0.05, "quasi-complete separation")? {
        return Err("quasi-complete separation: an engine fitted it".to_owned());
    }
    if fit(referee, &make(vec![3.0; 16], Some(vec![3.0; 16]), &twice), 1, true, 0.05, "every trial an event")? {
        return Err("every trial an event: an engine fitted it".to_owned());
    }
    Ok(())
}
