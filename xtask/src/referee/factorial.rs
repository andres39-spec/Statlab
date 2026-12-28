//! Analyze factorial design: the Show-code Python, which solves least squares exactly in fractions
//! and takes Lenth's margins from SciPy's t, against the Rust engine's double-double QR, on the
//! reference cases whose terms are every term up to an order, seeded random designs (full and
//! fractional 2-level factorials and Plackett-Burman designs, replicated or not, with center
//! points, blocks, text factors and missing values, at every order and several levels) and the
//! edges: an exact fit, a response with no scatter, values near 1e±200 and a billion off.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::doe_design::{TwoLevel, plackett_burman};
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::Column;
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::scripts::factorial::factorial_terms;

use super::{Referee, Verdict, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("analyze factorial design: the reference cases", references),
    ("analyze factorial design: 40 seeded random designs", random),
    ("analyze factorial design: an exact fit, no scatter, far values", edges),
];

const COMMAND: &str = "stat.doe.factorial.analyze";

/// One factor: its coded value in each row (−1, 0 or +1, a botched run's own value, or missing) and
/// its low and high levels, or none for a text factor.
struct Factor {
    codes: Vec<Option<f64>>,
    range: Option<[f64; 2]>,
}

/// One design with its response and blocks, and whether the settings give the factors' levels
/// (needed when a run missed them).
struct Data {
    y: Vec<Option<f64>>,
    factors: Vec<Factor>,
    blocks: Option<Vec<Option<f64>>>,
    given: bool,
}

/// Values in the response's units: a fit, a residual, a coefficient, an effect or a sum's square
/// root, which cancel toward 0 where the runs lie close to the model or a term does nothing.
fn in_response_units(path: &str) -> bool {
    ["coef", "effect", "uncoded", "fit", "residual", "se", "me", "sme", "pse", "s0", "constant"]
        .iter()
        .any(|key| path.ends_with(&format!(".{key}")))
        || path.contains(".fits[")
        || path.contains(".residuals[")
        || path.contains(".coefficients[")
        || path.contains(".equations[")
}

/// Sums of squares and mean squares, in the response's units squared.
fn in_squared_units(path: &str) -> bool {
    ["ss", "ms", "seqSs", "adjSs", "adjMs", "press"].iter().any(|key| path.ends_with(&format!(".{key}")))
}

fn column(factor: &Factor, i: usize) -> Column {
    let name = format!("F{}", i + 1);
    match factor.range {
        Some([low, high]) => numeric(
            &name,
            factor
                .codes
                .iter()
                .map(|code| {
                    code.map(|code| {
                        if code == -1.0 {
                            low
                        } else if code == 1.0 {
                            high
                        } else if code == 0.0 {
                            (low + high) / 2.0
                        } else {
                            (low + high) / 2.0 + code * (high - low) / 2.0
                        }
                    })
                })
                .collect(),
        ),
        None => text(&name, factor.codes.iter().map(|code| code.map(|code| (if code < 0.0 { "Lo" } else { "Up" }).to_owned())).collect()),
    }
}

/// Whether both engines gave a result; an error if they disagree beyond what exact fractions
/// against double-double allow.
fn fit(referee: &mut Referee, data: &Data, order: usize, curvature: bool, alpha: f64, label: &str) -> Result<bool> {
    let scale = data.y.iter().flatten().fold(0.0f64, |most, v| most.max(v.abs()));
    let mut columns: Vec<Column> = vec![numeric("Y", data.y.clone())];
    let factors: Vec<usize> = (0..data.factors.len()).map(|i| 1 + i).collect();
    columns.extend(data.factors.iter().enumerate().map(|(i, factor)| column(factor, i)));
    // A column index, or −1 for no blocks, as the dialog gives it.
    let blocks = data.blocks.as_ref().map_or(-1, |values| {
        columns.push(numeric("Block", values.clone()));
        columns.len() as i64 - 1
    });
    let levels: Value = if data.given { json!(data.factors.iter().map(|f| f.range).collect::<Vec<_>>()) } else { Value::Null };
    let settings = json!({
        "response": 0,
        "factors": factors,
        "levels": levels,
        "blocks": blocks,
        "order": order,
        "curvature": curvature,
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
                    let floor = if in_response_units(&d.path) {
                        1e-13 * scale
                    } else if in_squared_units(&d.path) {
                        1e-26 * scale * scale
                    } else if d.path.contains(".standardized") || d.path.ends_with(".t") || d.path.ends_with(".f") {
                        1e-10
                    } else {
                        return true;
                    };
                    !super::within(a, b, floor)
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

/// The engine's result read as the app reads it, into a result it can show: a reader that refuses
/// what the engine gives (a number where a message takes text, say) would fail the analysis.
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

fn codes(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|values| values.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

/// Whether a design has a run off its levels.
fn columns_botched(factors: &[Factor]) -> bool {
    factors.iter().any(|f| f.codes.iter().flatten().any(|&c| c != -1.0 && c != 0.0 && c != 1.0))
}

/// The order whose every term up to it these are, if they are.
fn order_of(terms: &Value, k: usize) -> Option<usize> {
    let terms: Vec<Vec<usize>> = serde_json::from_value(terms.clone()).ok()?;
    (1..=k).find(|&order| factorial_terms(k, order) == terms)
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("factorial.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let columns: Vec<Vec<Option<f64>>> = input["factors"].as_array().into_iter().flatten().map(codes).collect();
        let k = columns.len();
        let Some(order) = order_of(&input["terms"], k) else { continue };
        let ranges = input["ranges"].as_array();
        let factors: Vec<Factor> = columns
            .into_iter()
            .enumerate()
            .map(|(i, codes)| {
                let range = match ranges {
                    // No ranges at all: the coded values themselves, as numbers.
                    None => Some([-1.0, 1.0]),
                    Some(ranges) => ranges[i].as_array().map(|pair| [pair[0].as_f64().unwrap_or(-1.0), pair[1].as_f64().unwrap_or(1.0)]),
                };
                Factor { codes, range }
            })
            .collect();
        let blocks = input["blocks"].as_array().map(|blocks| blocks.iter().map(|b| b.as_f64().map(|b| b + 1.0)).collect());
        let given = columns_botched(&factors);
        let data = Data { y: input["y"].as_array().into_iter().flatten().map(Value::as_f64).collect(), factors, blocks, given };
        let curvature = input["curvature"].as_bool().unwrap_or(true);
        let alpha = input["alpha"].as_f64().unwrap_or(0.05);
        if !fit(referee, &data, order, curvature, alpha, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
        checked += 1;
    }
    if checked < 10 {
        return Err(format!("only {checked} reference cases have every term up to an order"));
    }
    Ok(())
}

/// A normal draw from the sum of 12 uniforms.
fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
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

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261228);
    for n in 0..40 {
        // Full factorials of 2 to 5 factors, half and quarter fractions, and 12-run screens.
        let (k, runs, pb) = match n % 5 {
            0 => (2 + n % 4, 1 << (2 + n % 4), false),
            1 => (4, 8, false),
            2 => (5, 16, false),
            3 => (6, 16, false),
            _ => (5 + n % 3, 12, true),
        };
        let design = corners(k, runs, pb);
        let replicates = if runs >= 12 { 1 + n % 2 } else { 2 + n % 2 };
        let centers = [0, 0, 3, 4][(random.next() * 4.0).floor() as usize];
        let text_factor = n % 6 == 4 && centers == 0;
        let block_count = if n % 4 == 2 { 2 } else { 1 };
        let decimals = [0, 1, 2, 3][(random.next() * 4.0).floor() as usize];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let effects: Vec<f64> = (0..k).map(|_| (random.next() - 0.5) * 10.0).collect();
        let noise = [0.05, 0.7, 3.0][(random.next() * 3.0).floor() as usize];
        let start = [0.0, 100.0, 1e4][n % 3];
        let ranges: Vec<Option<[f64; 2]>> = (0..k)
            .map(|j| if text_factor && j == 1 { None } else { Some([[10.0, 20.0], [0.5, 1.5], [150.0, 175.0], [-1.0, 1.0]][j % 4]) })
            .collect();
        let mut data = Data {
            y: Vec::new(),
            factors: ranges.iter().map(|&range| Factor { codes: Vec::new(), range }).collect(),
            blocks: (block_count > 1).then(Vec::new),
            given: false,
        };
        let mut push = |row: &[i8], block: usize, random: &mut dyn FnMut() -> f64| {
            let mut truth = start;
            for (j, &code) in row.iter().enumerate() {
                truth += effects[j] * f64::from(code);
            }
            if k > 1 {
                truth += 1.5 * f64::from(row[0] * row[1]);
            }
            if row.iter().all(|&code| code == 0) {
                truth += 0.8;
            }
            data.y.push(Some(round(truth + noise * random())));
            for (j, &code) in row.iter().enumerate() {
                data.factors[j].codes.push(Some(f64::from(code)));
            }
            if let Some(blocks) = &mut data.blocks {
                blocks.push(Some(block as f64 + 1.0));
            }
        };
        let mut draw = || normal(&mut random);
        for replicate in 0..replicates {
            let block = replicate % block_count;
            for row in &design {
                push(row, block, &mut draw);
            }
        }
        for c in 0..centers {
            push(&vec![0; k], c % block_count, &mut draw);
        }
        if n % 7 == 3 {
            data.y[1] = None;
            data.factors[0].codes[4] = None;
        }
        // Botched runs: a few settings off their levels by up to 15%, the levels given.
        if n % 4 == 1 && !text_factor {
            for _ in 0..1 + n % 3 {
                let row = (random.next() * design.len() as f64).floor() as usize;
                let j = (random.next() * k as f64).floor() as usize;
                if let Some(code) = data.factors[j].codes[row].as_mut() {
                    *code *= 1.0 + (random.next() - 0.5) * 0.3;
                }
            }
            data.given = true;
        }
        let order = [1, 2, 2, 3][n % 4].min(k);
        let alpha = [0.05, 0.1, 0.01][n % 3];
        let curvature = n % 9 != 5;
        let label = format!(
            "random design {n} ({k} factors in {runs} runs{}, {replicates}×, {centers} centers, order {order})",
            if pb { " PB" } else { "" }
        );
        if !fit(referee, &data, order, curvature, alpha, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let full3 = corners(3, 8, false);
    let make = |y: Vec<f64>, rows: &[Vec<i8>]| Data {
        y: y.into_iter().map(Some).collect(),
        factors: (0..rows[0].len())
            .map(|j| Factor { codes: rows.iter().map(|row| Some(f64::from(row[j]))).collect(), range: Some([1.0, 3.0]) })
            .collect(),
        blocks: None,
        given: false,
    };
    let twice: Vec<Vec<i8>> = full3.iter().chain(full3.iter()).cloned().collect();
    let line = |row: &[i8], scale: f64, shift: f64| {
        shift + scale * (5.0 + 2.0 * f64::from(row[0]) - 1.5 * f64::from(row[1]) + 0.25 * f64::from(row[2]))
    };
    // An exact fit of the main effects, replicated: no scatter at all.
    let exact: Vec<f64> = twice.iter().map(|row| line(row, 1.0, 0.0)).collect();
    fit(referee, &make(exact, &twice), 1, true, 0.05, "an exact fit")?;
    // A flat response.
    fit(referee, &make(vec![7.5; 16], &twice), 2, true, 0.05, "a flat response")?;
    // The same scatter at 1e±200 and a billion off.
    let wobble = [0.3, -0.1, 0.2, -0.4, 0.1, 0.0, -0.2, 0.25, -0.15, 0.05, 0.35, -0.3, 0.1, -0.05, 0.2, -0.1];
    for (scale, shift, label) in
        [(1e200, 0.0, "values near 1e200"), (1e-200, 0.0, "values near 1e-200"), (1.0, 1e9, "values a billion off")]
    {
        let y: Vec<f64> = twice.iter().zip(wobble).map(|(row, w)| line(row, scale, shift) + w * scale).collect();
        if !fit(referee, &make(y, &twice), 2, true, 0.05, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    // An unreplicated 2^4 with every effect: no error left, so Lenth's method alone.
    let full4 = corners(4, 16, false);
    let y: Vec<f64> =
        full4.iter().zip(wobble).map(|(row, w)| 50.0 + 4.0 * f64::from(row[0]) + 2.5 * f64::from(row[2] * row[3]) + w).collect();
    if !fit(referee, &make(y, &full4), 4, true, 0.05, "an unreplicated 2^4, every effect")? {
        return Err("an unreplicated 2^4: both engines refused it".to_owned());
    }
    Ok(())
}
