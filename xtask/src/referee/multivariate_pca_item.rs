//! Principal components and item analysis (P9): the Show-code Python against the Rust engine, on
//! the reference cases, seeded random worksheets (correlated columns, missing values, either
//! matrix, scores, Likert items, reverse-scored items, standardized items) and the edges.
//!
//! Written tolerances, each with its reason:
//! - Principal components: the Python takes NumPy's eigensolver on the matrix rounded to doubles,
//!   whose eigenvalues are within a few units of 2⁻⁵² of the largest, λ₁, and whose eigenvectors
//!   move by that over the gap to the nearest other eigenvalue (Davis and Kahan); the engine works
//!   in double-double. So an eigenvalue is held to 10⁻¹² of λ₁, a coefficient to 10⁻¹³·λ₁/gap, and a
//!   score to that times the largest standardized value; correlations near 0 are held absolutely.
//! - Item analysis: alphas and correlations are held to 10⁻¹² of 1, since several are differences
//!   near 0; the squared multiple correlations come from NumPy's least squares in doubles, whose
//!   residual sum of squares is good to about 10⁻¹⁵ of the item's total times the condition number
//!   (Golub and Van Loan, 5.3.7), so they are held to 10⁻¹⁰.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Worksheet};
use statlab_report::scripts::analyses::analysis_run;

use super::{Referee, none, numeric, reference, sheet, values_of};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("Principal components and item analysis: the reference cases", references),
    ("Principal components and item analysis: 80 seeded random worksheets", random),
    ("Principal components and item analysis: the edges", edges),
];

const PCA: &str = "stat.multivariate.principal-components";
const ITEM: &str = "stat.multivariate.item";

/// The index after `key[` in a path, as in `result.vectors[2][1]`.
fn index_after(path: &str, key: &str) -> Option<usize> {
    let at = path.find(key)? + key.len();
    path[at..].split(']').next()?.parse().ok()
}

/// How far apart the two engines may be at a place in principal components' result.
fn pca_allowed(path: &str, python: &Value, size: f64) -> f64 {
    let eigen: Vec<f64> = python["eigenvalues"].as_array().map(|e| e.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
    let top = eigen.first().copied().unwrap_or(1.0).abs().max(1e-300);
    let gap = |c: usize| {
        let mut gap = f64::INFINITY;
        if c > 0 {
            gap = gap.min(eigen[c - 1] - eigen[c]);
        }
        if c + 1 < eigen.len() {
            gap = gap.min(eigen[c] - eigen[c + 1]);
        }
        gap.max(1e-300)
    };
    let largest_z = python["scores"].as_array().map_or(1.0, |rows| {
        rows.iter().flat_map(|r| r.as_array().cloned().unwrap_or_default()).filter_map(|v| v.as_f64()).fold(1.0_f64, |m, v| m.max(v.abs()))
    });
    if path.contains(".eigenvalues") {
        1e-12 * top
    } else if path.contains(".proportion") || path.contains(".cumulative") {
        1e-12
    } else if path.contains(".vectors[") {
        let c = index_after(path, ".vectors[").unwrap_or(0);
        (1e-13 * top / gap(c)).max(1e-12)
    } else if path.contains(".scores[") {
        let c = path.rsplit('[').next().and_then(|s| s.trim_end_matches(']').parse().ok()).unwrap_or(0);
        (1e-13 * top / gap(c)).max(1e-12) * largest_z * eigen.len() as f64
    } else if path.contains(".matrix[") && python["covariance"] != json!(true) {
        1e-14
    } else if path.contains(".matrix[") {
        let sds: Vec<f64> = python["sds"].as_array().map(|s| s.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
        let a = index_after(path, ".matrix[").unwrap_or(0);
        let b = path.rsplit('[').next().and_then(|s| s.trim_end_matches(']').parse().ok()).unwrap_or(0);
        1e-13 * sds.get(a).copied().unwrap_or(1.0) * sds.get(b).copied().unwrap_or(1.0)
    } else if path.contains(".means[") {
        let j = index_after(path, ".means[").unwrap_or(0);
        1e-13 * python["sds"][j].as_f64().unwrap_or(1.0).max(1e-12 * size)
    } else {
        1e-12 * size
    }
}

/// How far apart the two engines may be at a place in item analysis's result.
fn item_allowed(path: &str, python: &Value, size: f64) -> f64 {
    let total_sd = python["totalSd"].as_f64().unwrap_or(1.0);
    if path.ends_with(".smc") {
        1e-10
    } else if path.contains(".covariance[") {
        let covariance: &Value = &python["covariance"];
        let a = index_after(path, ".covariance[").unwrap_or(0);
        let b = path.rsplit('[').next().and_then(|s| s.trim_end_matches(']').parse().ok()).unwrap_or(0);
        let var = |j: usize| covariance[j][j].as_f64().unwrap_or(1.0).abs();
        1e-13 * (var(a) * var(b)).sqrt()
    } else if path.contains(".mean") || path.contains("totalMean") {
        1e-13 * total_sd.max(1e-12 * size)
    } else if path.contains("alpha") || path.contains("Alpha") || path.contains("orrelation") {
        1e-12 * size.max(1.0)
    } else {
        1e-12 * size
    }
}

/// The differences left once the written tolerances are allowed, for Help › Examples' steps too.
pub(super) fn slack(command: &str, python: &Value, found: Vec<super::Difference>) -> Vec<super::Difference> {
    if command != PCA && command != ITEM {
        return found;
    }
    found
        .into_iter()
        .filter(|d| {
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            let size = a.abs().max(b.abs()).max(1e-300);
            let path = d.path.trim_start_matches("result");
            let allowed = if command == PCA { pca_allowed(path, python, size) } else { item_allowed(path, python, size) };
            !super::within(a, b, allowed)
        })
        .collect()
}

/// Whether both engines gave a result; an error if they disagree beyond the written tolerances.
fn check(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    read(command, &worksheet, settings, label)?;
    let (python, rust) = referee.both(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))?;
    let (python, rust) = match (python, rust) {
        (Err(_), Err(_)) => return Ok(false),
        (Err(error), Ok(_)) => return Err(format!("{label}: only the Python refused it: {error}")),
        (Ok(_), Err(error)) => return Err(format!("{label}: only the Rust refused it: {error}")),
        (Ok(python), Ok(rust)) => (python, rust),
    };
    let found = slack(command, &python, super::differences(&python, &rust, 12));
    none(&found, label).map(|()| true)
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

fn columns_of(input: &Value) -> Vec<Column> {
    input["columns"]
        .as_array()
        .map(|columns| columns.iter().enumerate().map(|(j, c)| numeric(&format!("X{}", j + 1), values_of(c))).collect())
        .unwrap_or_default()
}

fn pca_settings(p: usize, matrix: &str, components: Value, scores: bool) -> Value {
    json!({ "columns": (0..p).collect::<Vec<_>>(), "matrix": matrix, "components": components, "scores": scores })
}

fn item_settings(k: usize, standardize: bool) -> Value {
    json!({ "columns": (0..k).collect::<Vec<_>>(), "standardize": standardize })
}

fn references(referee: &mut Referee) -> Result<()> {
    let mut checked = 0;
    for (file, command) in [("principal-components.json", PCA), ("item-analysis.json", ITEM)] {
        let refs = reference(file)?;
        for case in refs["cases"].as_array().ok_or("no cases")? {
            let label = case["name"].as_str().unwrap_or_default();
            let input = &case["input"];
            let columns = columns_of(input);
            let p = columns.len();
            let settings = if command == PCA {
                pca_settings(
                    p,
                    input["matrix"].as_str().unwrap_or("correlation"),
                    input.get("components").cloned().unwrap_or(Value::Null),
                    input["scores"] == json!(true),
                )
            } else {
                item_settings(p, input["standardize"] == json!(true))
            };
            // A case of one column is refused by the settings themselves, before either engine.
            if p < 2 {
                continue;
            }
            if check(referee, command, columns, &settings, label)? {
                checked += 1;
            }
        }
    }
    if checked < 35 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-12), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261224);
    for t in 0..40 {
        let p = 2 + (random.next() * 7.0).floor() as usize;
        let n = 3 + (random.next() * 40.0).floor() as usize;
        let factors = 1 + (random.next() * 3.0).floor() as usize;
        let latent: Vec<Vec<f64>> = (0..factors).map(|_| (0..n).map(|_| normal(&mut random)).collect()).collect();
        let columns: Vec<Column> = (0..p)
            .map(|j| {
                let weights: Vec<f64> = (0..factors).map(|_| 2.0 * random.next() - 1.0).collect();
                let scale = [1.0, 0.01, 250.0, 1e5][(t + j) % 4];
                let center = [5.0, 0.3, 1000.0, 1e9][(t + j) % 4];
                let noise = 0.2 + random.next();
                let values = (0..n)
                    .map(|i| {
                        if t % 5 == 2 && (i * 7 + j) % 11 == 3 {
                            return None;
                        }
                        let x: f64 = (0..factors).map(|f| weights[f] * latent[f][i]).sum::<f64>() + noise * normal(&mut random);
                        Some(((center + scale * x) / scale * 1e4).round() / 1e4 * scale)
                    })
                    .collect();
                numeric(&format!("X{}", j + 1), values)
            })
            .collect();
        let matrix = if t % 3 == 1 { "covariance" } else { "correlation" };
        let components = if t % 4 == 0 { Value::Null } else { json!(1 + (random.next() * p as f64).floor() as usize) };
        check(referee, PCA, columns, &pca_settings(p, matrix, components, t % 2 == 0), &format!("random principal components {t}"))?;
    }
    for t in 0..40 {
        let k = 2 + (random.next() * 9.0).floor() as usize;
        let n = 5 + (random.next() * 56.0).floor() as usize;
        let trait_: Vec<f64> = (0..n).map(|_| normal(&mut random)).collect();
        let reversed = if t % 3 == 0 { (random.next() * k as f64).floor() as usize } else { usize::MAX };
        let columns: Vec<Column> = (0..k)
            .map(|j| {
                let loading = 0.2 + random.next();
                let values = (0..n)
                    .map(|i| {
                        if t % 4 == 1 && (i * 5 + j) % 13 == 2 {
                            return None;
                        }
                        let x = 3.0 + loading * trait_[i] + 0.8 * normal(&mut random);
                        let x = if j == reversed { 6.0 - x } else { x };
                        Some(x.round().clamp(1.0, 5.0))
                    })
                    .collect();
                numeric(&format!("Q{}", j + 1), values)
            })
            .collect();
        check(referee, ITEM, columns, &item_settings(k, t % 2 == 1), &format!("random item analysis {t}"))?;
    }
    Ok(())
}

fn cols(values: &[&[f64]]) -> Vec<Column> {
    values.iter().enumerate().map(|(j, v)| numeric(&format!("X{}", j + 1), v.iter().map(|&x| Some(x)).collect())).collect()
}

fn edges(referee: &mut Referee) -> Result<()> {
    // Uncorrelated columns: every eigenvalue 1, all tied.
    let plain = cols(&[&[1.0, -1.0, 1.0, -1.0], &[1.0, 1.0, -1.0, -1.0], &[1.0, -1.0, -1.0, 1.0]]);
    check(referee, PCA, plain, &pca_settings(3, "correlation", Value::Null, true), "principal components of uncorrelated columns")?;
    // A column the sum of two others: one eigenvalue 0.
    let sum = cols(&[&[1.0, 2.0, 4.0, 3.0, 6.0, 2.0], &[2.0, 2.0, 1.0, 5.0, 3.0, 4.0], &[3.0, 4.0, 5.0, 8.0, 9.0, 6.0]]);
    check(referee, PCA, sum, &pca_settings(3, "covariance", Value::Null, true), "principal components with a column the sum of two")?;
    // More columns than rows.
    let wide = cols(&[&[1.0, 2.0, 4.0], &[3.0, 1.0, 2.0], &[5.0, 6.0, 4.0], &[2.0, 2.0, 7.0], &[4.0, 1.0, 3.0]]);
    check(referee, PCA, wide, &pca_settings(5, "correlation", Value::Null, true), "principal components of more columns than rows")?;
    let two = cols(&[&[1.0, 2.0], &[3.0, 5.0]]);
    check(referee, PCA, two, &pca_settings(2, "correlation", json!(1), false), "principal components of two rows")?;
    let flat = cols(&[&[1.0, 2.0, 3.0], &[4.0, 4.0, 4.0]]);
    check(referee, PCA, flat, &pca_settings(2, "correlation", Value::Null, false), "principal components of a column with no spread")?;
    let huge = cols(&[&[1e200, 2e200, 3e200, 2.5e200], &[4.0, 5.0, 7.0, 4.5]]);
    check(
        referee,
        PCA,
        huge.clone(),
        &pca_settings(2, "covariance", Value::Null, false),
        "principal components' covariance past the doubles",
    )?;
    check(
        referee,
        PCA,
        huge,
        &pca_settings(2, "correlation", Value::Null, true),
        "principal components' correlation of values near 1e200",
    )?;
    let tiny = cols(&[&[1e-150, 3e-150, 2e-150, 5e-150], &[2e-150, 2.5e-150, 4e-150, 4.5e-150]]);
    check(referee, PCA, tiny.clone(), &pca_settings(2, "covariance", Value::Null, true), "principal components' covariance near 1e-150")?;
    let billion = cols(&[&[1e9 + 1.0, 1e9 + 3.0, 1e9 + 2.0, 1e9 + 5.0], &[1e9 + 2.0, 1e9 + 2.5, 1e9 + 4.0, 1e9 + 4.5]]);
    check(referee, PCA, billion.clone(), &pca_settings(2, "covariance", Value::Null, true), "principal components a billion off")?;

    let pair = cols(&[&[1.0, 2.0, 3.0, 4.0, 5.0, 3.0], &[2.0, 2.0, 4.0, 3.0, 5.0, 4.0]]);
    check(referee, ITEM, pair, &item_settings(2, false), "item analysis of two items")?;
    let cancel = cols(&[&[1.0, 2.0, 3.0, 4.0], &[-1.0, -2.0, -3.0, -4.0]]);
    check(referee, ITEM, cancel, &item_settings(2, false), "item analysis of items that cancel")?;
    let sum = cols(&[&[1.0, 2.0, 4.0, 3.0, 6.0, 2.0], &[2.0, 2.0, 1.0, 5.0, 3.0, 4.0], &[3.0, 4.0, 5.0, 8.0, 9.0, 6.0]]);
    check(referee, ITEM, sum, &item_settings(3, false), "item analysis with an item the sum of two")?;
    let wide = cols(&[&[1.0, 2.0, 4.0], &[3.0, 1.0, 2.0], &[5.0, 6.0, 4.0], &[2.0, 2.0, 7.0]]);
    check(referee, ITEM, wide, &item_settings(4, true), "item analysis of more items than rows")?;
    check(referee, ITEM, tiny, &item_settings(2, true), "item analysis near 1e-150, standardized")?;
    check(referee, ITEM, billion, &item_settings(2, false), "item analysis a billion off")?;
    let huge = cols(&[&[1e150, 3e150, 2e150, 5e150], &[2e150, 2.5e150, 4e150, 4.5e150]]);
    check(referee, ITEM, huge, &item_settings(2, false), "item analysis near 1e150")?;
    let flat = cols(&[&[1.0, 2.0, 3.0], &[4.0, 4.0, 4.0]]);
    check(referee, ITEM, flat, &item_settings(2, false), "item analysis of an item with no spread")?;
    // An item near 1e-150 beside items near 1e150: each scaled by its own power of two.
    let apart =
        cols(&[&[1e-150, 3e-150, 2e-150, 5e-150, 4e-150], &[2e150, 3e150, 1e150, 5e150, 4.5e150], &[3e150, 2e150, 2.5e150, 6e150, 4e150]]);
    for standardize in [false, true] {
        let label = format!("item analysis of sizes far apart, {standardize}");
        if !check(referee, ITEM, apart.clone(), &item_settings(3, standardize), &label)? {
            return Err(format!("{label}: both refused it"));
        }
    }
    Ok(())
}
