//! MANOVA and the multivariate methods of P11: the Show-code Python against the Rust engine, on the
//! reference cases, seeded random worksheets and the edges.
//!
//! Written tolerances, each with its reason:
//! - MANOVA: the Python fits in exact fractions and rotates at 50 digits, the engine in
//!   double-double. A cross product or a fitted mean near 0 is what is left when far larger terms
//!   cancel, so a cross product is held to 10⁻¹³ of √(SSᵢ·SSⱼ), with SS a response's total sum of
//!   squares, and a mean to 10⁻¹³ of the response's largest value; a partial correlation, a
//!   proportion and a standardized coefficient near 0 are held absolutely to 10⁻¹².
//! - Factor analysis: both sides carry at least 30 digits and round once, so a loading, a residual
//!   or a score that cancels to 0 is held to 10⁻²⁰ of the variables' own size, and everything else to
//!   12 digits.
//! - Discriminant analysis: the same: a mean, covariance, distance, coefficient or score that cancels
//!   to 0 is held to 10⁻²⁰ of the predictors' own size.
//! - Correspondence analysis: the same: a coordinate, correlation, contribution or residual that
//!   cancels to 0 is held to 10⁻²⁰ of 1, or of √n for a residual.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Worksheet};
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::scripts::fit_regression::glm_terms;

use super::{Referee, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("multi_ MANOVA: the reference cases", manova_references),
    ("multi_ MANOVA: 40 seeded random designs", manova_random),
    ("multi_ MANOVA: the edges", manova_edges),
    ("multi_ factor analysis: the reference cases", factor_references),
    ("multi_ factor analysis: 40 seeded random studies", factor_random),
    ("multi_ factor analysis: the edges", factor_edges),
    ("multi_ discriminant analysis: the reference cases", discriminant_references),
    ("multi_ discriminant analysis: 40 seeded random studies", discriminant_random),
    ("multi_ discriminant analysis: the edges", discriminant_edges),
    ("multi_ correspondence analysis: the reference cases", correspondence_references),
    ("multi_ correspondence analysis: 40 seeded random tables", correspondence_random),
    ("multi_ correspondence analysis: the edges", correspondence_edges),
];

const MANOVA: &str = "stat.anova.manova";
const FACTOR: &str = "stat.multivariate.factor";
const DISCRIMINANT: &str = "stat.multivariate.discriminant";
const CORRESPONDENCE: &str = "stat.multivariate.correspondence";

/// The indices in a path, as in `result.terms[2].h[0][1]`: 2, 0 and 1.
fn indices(path: &str) -> Vec<usize> {
    path.split('[').skip(1).filter_map(|part| part.split(']').next()?.parse().ok()).collect()
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

/// How far apart the two may be at a place in MANOVA's result, besides 12 significant digits.
fn manova_allowed(path: &str, python: &Value) -> f64 {
    let at = indices(path);
    let total = |j: usize| f(&python["responses"][j]["total"]).max(0.0).sqrt();
    if path.contains(".h[") || path.contains(".error[") {
        1e-13 * total(at[at.len() - 2]) * total(at[at.len() - 1])
    } else if path.contains(".partial[") || path.contains(".proportion[") || path.contains(".standardized[") || path.contains(".rSquared") {
        1e-12
    } else if path.contains(".vectors[") {
        let j = at[at.len() - 1];
        1e-12 / f(&python["sds"][j])
    } else if path.contains(".means[") && path.ends_with(']') {
        let j = at[at.len() - 1];
        let largest = python["means"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|entry| entry["means"].as_array().cloned().unwrap_or_default())
            .map(|row| f(&row["means"][j]).abs())
            .fold(0.0, f64::max);
        1e-13 * largest
    } else {
        0.0
    }
}

/// How far apart the two may be at a place in a factor analysis, besides 12 significant digits:
/// 10⁻²⁰ of the size of what a value there is made of.
fn factor_allowed(path: &str, python: &Value) -> f64 {
    let at = indices(path);
    let own = |j: usize| f(&python["matrix"][j][j]).sqrt();
    let j = at.first().copied().unwrap_or(0);
    let size = if path.contains(".loadings[") {
        own(j)
    } else if path.contains(".residual[") || path.contains(".matrix[") {
        own(j) * own(at[1])
    } else if path.contains(".specific[") || path.contains(".communality[") {
        own(j).powi(2)
    } else if path.contains(".coefficients[") {
        1.0 / own(j)
    } else if path.contains(".means[") {
        f(&python["sds"][j])
    } else if [".scores[", ".turn[", ".rms", ".largest", ".test.f", ".test.chi"].iter().any(|part| path.contains(part)) {
        1.0
    } else {
        0.0
    };
    1e-20 * size
}

/// The same for a discriminant analysis: 10⁻²⁰ of the size of what a value there is made of.
fn discriminant_allowed(path: &str, python: &Value) -> f64 {
    let at = indices(path);
    let sd = |j: usize| f(&python["pooledSds"][j]);
    let last = at.last().copied().unwrap_or(0);
    let size = if path.contains(".means[") || path.contains(".overall[") {
        sd(last) + f(&python["overall"][last]).abs()
    } else if path.contains(".pooled[") || path.contains(".covariances[") {
        sd(at[at.len() - 2]) * sd(last)
    } else if path.contains(".coefficients[") {
        // x̄'S⁻¹, whose terms are as large as the means against the spread.
        let far = (0..python["overall"].as_array().map_or(0, Vec::len)).map(|j| f(&python["overall"][j]).abs() / sd(j)).fold(1.0, f64::max);
        far / sd(last)
    } else if ["istances[", ".odds[", ".scores[", ".standardized[", ".eigenvalues[", ".shares["].iter().any(|part| path.contains(part)) {
        1.0
    } else {
        0.0
    };
    1e-20 * size
}

fn correspondence_allowed(path: &str, python: &Value) -> f64 {
    if path.contains(".residuals[") {
        1e-20 * f(&python["n"]).sqrt()
    } else if [".coordinates[", ".standard[", ".correlations[", ".contributions[", ".quality"].iter().any(|part| path.contains(part)) {
        1e-20
    } else {
        0.0
    }
}

/// The differences left once the written tolerances are allowed, for Help › Examples' steps too.
pub(super) fn slack(command: &str, python: &Value, found: Vec<super::Difference>) -> Vec<super::Difference> {
    let allowed: fn(&str, &Value) -> f64 = match command {
        MANOVA => manova_allowed,
        FACTOR => factor_allowed,
        DISCRIMINANT => discriminant_allowed,
        CORRESPONDENCE => correspondence_allowed,
        _ => return found,
    };
    found
        .into_iter()
        .filter(|d| {
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            !super::within(a, b, allowed(d.path.trim_start_matches("result"), python))
        })
        .collect()
}

/// Whether both engines gave a result; an error if they disagree beyond the written tolerances, or
/// if the report cannot read the engine's.
fn check(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    read(command, &worksheet, settings, label)?;
    let (python, rust) = referee.both(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))?;
    let (python, rust) = match (python, rust) {
        (Err(python), Err(rust)) => {
            // The same refusal, in the same words.
            if !python.ends_with(&rust) {
                return Err(format!("{label}: the Python refused it with “{python}”, the Rust with “{rust}”"));
            }
            return Ok(false);
        }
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

/// A normal draw from the sum of 12 uniforms.
fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn whole(random: &mut impl Random, below: usize) -> usize {
    (random.next() * below as f64).floor() as usize
}

fn some(values: &[f64]) -> Vec<Option<f64>> {
    values.iter().map(|&v| Some(v)).collect()
}

fn names(values: &[&str]) -> Vec<Option<String>> {
    values.iter().map(|&v| Some(v.to_owned())).collect()
}

// ---- MANOVA -------------------------------------------------------------------------------------

/// A study: its responses, covariates and factors (each row's level by name).
struct Study {
    responses: Vec<Vec<Option<f64>>>,
    covariates: Vec<Vec<Option<f64>>>,
    factors: Vec<Vec<Option<String>>>,
}

fn manova(referee: &mut Referee, study: &Study, model: &str, label: &str) -> Result<bool> {
    let mut columns: Vec<Column> =
        study.responses.iter().enumerate().map(|(i, values)| numeric(&format!("Y{}", i + 1), values.clone())).collect();
    let covariates: Vec<usize> = (0..study.covariates.len()).map(|i| columns.len() + i).collect();
    columns.extend(study.covariates.iter().enumerate().map(|(i, values)| numeric(&format!("X{}", i + 1), values.clone())));
    let factors: Vec<usize> = (0..study.factors.len()).map(|i| columns.len() + i).collect();
    columns.extend(study.factors.iter().enumerate().map(|(i, values)| text(&format!("F{}", i + 1), values.clone())));
    let settings = json!({
        "responses": (0..study.responses.len()).collect::<Vec<_>>(),
        "factors": factors,
        "covariates": covariates,
        "model": model,
        "means": true,
        "anovas": true,
        "matrices": true,
    });
    check(referee, MANOVA, columns, &settings, label)
}

fn manova_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("manova.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let columns = |key: &str| -> Vec<Vec<Option<f64>>> { input[key].as_array().into_iter().flatten().map(super::values_of).collect() };
        let factors: Vec<Vec<Option<String>>> = input["categorical"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|factor| {
                let codes = factor["codes"].as_array().into_iter().flatten();
                codes.map(|code| code.as_u64().and_then(|code| factor["levels"][code as usize].as_str()).map(str::to_owned)).collect()
            })
            .collect();
        let study = Study { responses: columns("responses"), covariates: columns("continuous"), factors };
        let terms: Vec<Vec<usize>> = serde_json::from_value(input["terms"].clone()).map_err(|error| error.to_string())?;
        let model = ["main", "twoWay", "full"]
            .into_iter()
            .find(|model| glm_terms(model, study.covariates.len(), study.factors.len()).as_ref() == Some(&terms));
        let Some(model) = model else { continue };
        if study.responses.len() < 2 {
            continue; // refused by the settings themselves
        }
        manova(referee, &study, model, label)?;
        checked += 1;
    }
    super::check(checked >= 20, || format!("only {checked} reference cases were checked"))
}

fn manova_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261227);
    const NAMES: [&str; 5] = ["Alpha", "Beta", "Gamma", "Delta", "Epsilon"];
    for k in 0..40 {
        let model = ["main", "twoWay", "full"][k % 3];
        let p = 2 + whole(&mut random, 4);
        let g = 1 + whole(&mut random, 3);
        let c = usize::from(k % 4 == 1);
        let levels: Vec<usize> = (0..g).map(|_| 2 + whole(&mut random, if g == 1 { 4 } else { 2 })).collect();
        let cells: usize = levels.iter().product();
        let scales: Vec<f64> = (0..p).map(|j| [1.0, 0.01, 250.0, 1e4][(k + j) % 4]).collect();
        let effects: Vec<Vec<Vec<f64>>> = levels
            .iter()
            .map(|&l| (0..l).map(|_| (0..p).map(|_| (random.next() - 0.5) * [0.0, 1.0, 4.0][k % 3]).collect()).collect())
            .collect();
        let mut study = Study { responses: vec![Vec::new(); p], covariates: vec![Vec::new(); c], factors: vec![Vec::new(); g] };
        for cell in 0..cells {
            let mut index = cell;
            let at: Vec<usize> = levels
                .iter()
                .map(|&l| {
                    let level = index % l;
                    index /= l;
                    level
                })
                .collect();
            let runs = 2 + whole(&mut random, 3) + if cells < 4 { 4 } else { 0 };
            for _ in 0..runs {
                let x = (random.next() * 1000.0).round() / 100.0;
                let shared = normal(&mut random);
                for j in 0..p {
                    let mut y = 20.0 + 0.6 * shared + 0.8 * normal(&mut random) + 0.3 * x * c as f64;
                    for (factor, &level) in effects.iter().zip(&at) {
                        y += factor[level][j];
                    }
                    study.responses[j].push(Some((y * 100.0).round() / 100.0 * scales[j]));
                }
                for column in &mut study.covariates {
                    column.push(Some(x));
                }
                for (column, &level) in study.factors.iter_mut().zip(&at) {
                    column.push(Some(NAMES[level].to_owned()));
                }
            }
        }
        if k % 7 == 3 {
            study.responses[1][2] = None;
            study.factors[0][5] = None;
        }
        let label = format!("random MANOVA {k} ({model}, {p} responses, factors {levels:?}, {c} covariate)");
        if !manova(referee, &study, model, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn manova_edges(referee: &mut Referee) -> Result<()> {
    let groups = names(&["A", "A", "A", "B", "B", "B", "C", "C", "C"]);
    let y1 = some(&[2.0, 2.4, 2.1, 3.9, 4.3, 4.0, 9.0, 8.5, 8.7]);
    let y2 = some(&[5.0, 5.5, 4.0, 5.2, 4.1, 4.9, 5.3, 5.8, 4.4]);
    let one = |responses: Vec<Vec<Option<f64>>>| Study { responses, covariates: vec![], factors: vec![groups.clone()] };
    manova(referee, &one(vec![y1.clone(), y2.clone()]), "full", "three small groups")?;
    // A response twice, one a multiple of another, one flat, one fitted exactly.
    let twice: Vec<Option<f64>> = y1.iter().map(|v| v.map(|v| 3.0 * v)).collect();
    manova(referee, &one(vec![y1.clone(), twice]), "full", "a response three times another")?;
    manova(referee, &one(vec![y1.clone(), some(&[4.0; 9])]), "full", "a flat response")?;
    let exact = some(&[1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 5.0, 5.0, 5.0]);
    manova(referee, &one(vec![y1.clone(), exact]), "full", "a response with no scatter in its groups")?;
    // Too few rows for the responses.
    let few = Study { responses: vec![y1[..4].to_vec(), y2[..4].to_vec()], covariates: vec![], factors: vec![groups[..4].to_vec()] };
    manova(referee, &few, "full", "four rows in two groups")?;
    // Means alike to the last digit: every root 0.
    let alike = some(&[1.0, 2.0, 3.0, 1.0, 2.0, 3.0, 1.0, 2.0, 3.0]);
    let other = some(&[2.0, 1.0, 3.5, 2.0, 1.0, 3.5, 2.0, 1.0, 3.5]);
    manova(referee, &one(vec![alike, other]), "full", "groups with the same means")?;
    // Values far off and far apart.
    let billion = |values: &[Option<f64>]| -> Vec<Option<f64>> { values.iter().map(|v| v.map(|v| 1e9 + v)).collect() };
    manova(referee, &one(vec![billion(&y1), billion(&y2)]), "full", "a billion off")?;
    let sized = |values: &[Option<f64>], size: f64| -> Vec<Option<f64>> { values.iter().map(|v| v.map(|v| size * v)).collect() };
    manova(referee, &one(vec![sized(&y1, 1e150), sized(&y2, 1e-150)]), "full", "responses near 1e150 and 1e-150")?;
    manova(referee, &one(vec![sized(&y1, 1e200), sized(&y2, 1e200)]), "full", "responses near 1e200")?;
    // An empty cell, and one level only.
    let second = names(&["u", "u", "v", "u", "v", "v", "u", "u", "u"]);
    let study = Study { responses: vec![y1.clone(), y2.clone()], covariates: vec![], factors: vec![groups.clone(), second] };
    manova(referee, &study, "full", "an empty cell")?;
    manova(referee, &study, "main", "an empty cell, main effects")?;
    let study = Study { responses: vec![y1, y2], covariates: vec![], factors: vec![names(&["A"; 9])] };
    manova(referee, &study, "full", "a factor of one level")?;
    Ok(())
}

// ---- Factor analysis ----------------------------------------------------------------------------

/// The settings of a factor analysis of the first columns, from what differs from the dialog's own.
fn factor_settings(columns: usize, change: &Value) -> Value {
    let mut settings = json!({
        "columns": (0..columns).collect::<Vec<_>>(), "source": "data", "n": null, "matrix": "correlation", "method": "principal",
        "factors": null, "rotation": "varimax", "gamma": null, "normalize": true, "sort": false, "residuals": true, "scores": true,
    });
    for (key, value) in change.as_object().into_iter().flatten() {
        settings[key] = value.clone();
    }
    settings
}

fn factor(referee: &mut Referee, columns: Vec<Vec<Option<f64>>>, change: &Value, label: &str) -> Result<bool> {
    let settings = factor_settings(columns.len(), change);
    let columns = columns.into_iter().enumerate().map(|(i, values)| numeric(&format!("X{}", i + 1), values)).collect();
    check(referee, FACTOR, columns, &settings, label)
}

fn factor_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("factor-analysis.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let typed = input["given"].is_array();
        // A typed matrix goes in the worksheet as it is: row i of column j.
        let columns: Vec<Vec<Option<f64>>> = if typed {
            let rows = input["given"].as_array().into_iter().flatten().map(super::values_of).collect::<Vec<_>>();
            (0..rows.len()).map(|j| rows.iter().map(|row| row[j]).collect()).collect()
        } else {
            input["columns"].as_array().into_iter().flatten().map(super::values_of).collect()
        };
        if columns.len() < 3 || (input["method"] == json!("ml") && case.get("refused").is_some_and(|why| why == "at most 2 factors")) {
            continue; // refused by the settings themselves
        }
        let mut change = json!({ "source": if typed { "matrix" } else { "data" }, "scores": !typed });
        for key in ["n", "matrix", "method", "factors", "rotation", "gamma", "normalize"] {
            change[key] = input[key].clone();
        }
        factor(referee, columns, &change, label)?;
        checked += 1;
    }
    super::check(checked >= 30, || format!("only {checked} reference cases were checked"))
}

fn factor_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261228);
    let mut fitted = 0;
    for k in 0..40 {
        let p = 4 + whole(&mut random, 6);
        let m = 1 + whole(&mut random, 1 + p / 4);
        let n = 12 + whole(&mut random, 40);
        let ml = k % 2 == 0;
        let hidden: Vec<Vec<f64>> = (0..m).map(|_| (0..n).map(|_| normal(&mut random)).collect()).collect();
        let columns: Vec<Vec<Option<f64>>> = (0..p)
            .map(|j| {
                let weights: Vec<f64> = (0..m).map(|c| if j % m == c { 0.9 } else { 0.6 * (random.next() - 0.5) }).collect();
                let scale = [1.0, 0.01, 250.0, 1e4][(k + j) % 4];
                (0..n)
                    .map(|i| {
                        let common: f64 = weights.iter().zip(&hidden).map(|(w, h)| w * h[i]).sum();
                        let value = 20.0 + common + (0.3 + 0.7 * ((j * 7 + k) % 5) as f64 / 5.0) * normal(&mut random);
                        (k % 9 != 4 || i % 11 != j).then(|| (value * 1000.0).round() / 1000.0 * scale)
                    })
                    .collect()
            })
            .collect();
        let most = (1..p).take_while(|m| (p - m).pow(2) >= p + m).last().unwrap_or(1);
        let rotation = ["varimax", "quartimax", "equimax", "orthomax", "none"][k % 5];
        let change = json!({
            "matrix": if k % 5 == 3 { "covariance" } else { "correlation" },
            "method": if ml { "ml" } else { "principal" },
            "factors": if k % 4 == 1 { Value::Null } else { json!(m.min(most)) },
            "rotation": rotation,
            "gamma": if k % 5 == 3 { json!(0.7) } else { Value::Null },
            "normalize": k % 3 != 2,
        });
        let label = format!("random factor analysis {k} ({p} columns, {n} rows, {change})");
        fitted += usize::from(factor(referee, columns, &change, &label)?);
    }
    super::check(fitted >= 36, || format!("only {fitted} random factor analyses were fitted"))
}

fn factor_edges(referee: &mut Referee) -> Result<()> {
    let a = some(&[2.0, 2.4, 2.1, 3.9, 4.3, 4.0, 9.0, 8.5, 8.7, 6.1]);
    let b = some(&[5.0, 5.5, 4.0, 5.2, 4.1, 4.9, 8.3, 9.8, 7.4, 6.6]);
    let c = some(&[1.0, 0.2, 3.1, 2.2, 5.0, 1.4, 2.0, 0.7, 4.2, 3.3]);
    let d = some(&[7.0, 6.1, 9.9, 7.2, 11.4, 6.6, 8.8, 6.0, 9.1, 10.2]);
    let e = some(&[3.0, 1.0, 4.0, 1.0, 5.0, 9.0, 2.0, 6.0, 5.0, 3.0]);
    let five = || vec![a.clone(), b.clone(), c.clone(), d.clone(), e.clone()];
    let with = |method: &str, factors: usize| json!({ "method": method, "factors": factors });
    factor(referee, five(), &with("ml", 2), "ten rows, two factors by maximum likelihood")?;
    factor(referee, five(), &with("ml", 1), "ten rows, one factor by maximum likelihood")?;
    factor(referee, five(), &with("principal", 5), "as many factors as columns")?;
    // Columns twice, or worked out from others.
    let twice: Vec<Option<f64>> = a.iter().map(|v| v.map(|v| 1.0 - 3.0 * v)).collect();
    factor(referee, vec![a.clone(), twice.clone(), b.clone(), c.clone()], &with("ml", 1), "a column times −3, by maximum likelihood")?;
    factor(referee, vec![a.clone(), twice, b.clone(), c.clone()], &with("principal", 2), "a column times −3")?;
    factor(referee, vec![a.clone(), b.clone(), some(&[4.0; 10])], &with("principal", 1), "a flat column")?;
    // Too few rows, and as few as there can be.
    let short = |rows: usize| five().iter().map(|column| column[..rows].to_vec()).collect::<Vec<_>>();
    factor(referee, short(2), &with("principal", 1), "two rows")?;
    factor(referee, short(3), &with("principal", 2), "three rows")?;
    factor(referee, short(3), &with("principal", 3), "three rows, three factors")?;
    factor(referee, short(5), &with("ml", 1), "five rows by maximum likelihood")?;
    // Columns that share nothing, and columns alike in pairs: ties.
    let square = [
        some(&[1.0, 1.0, 1.0, 1.0, -1.0, -1.0, -1.0, -1.0]),
        some(&[1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0]),
        some(&[1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0]),
        some(&[1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0]),
    ];
    for (method, factors) in [("principal", 2), ("principal", 4), ("ml", 1)] {
        factor(referee, square.to_vec(), &with(method, factors), &format!("four columns that share nothing, {factors} by {method}"))?;
    }
    factor(
        referee,
        square.to_vec(),
        &json!({ "method": "principal", "factors": 4, "rotation": "none" }),
        "four columns that share nothing, unrotated",
    )?;
    // Values far off and far apart.
    let moved = |by: &dyn Fn(f64, usize) -> f64| -> Vec<Vec<Option<f64>>> {
        five().iter().enumerate().map(|(j, column)| column.iter().map(|v| v.map(|v| by(v, j))).collect()).collect()
    };
    factor(referee, moved(&|v, _| 1e9 + v), &with("ml", 2), "a billion off")?;
    factor(referee, moved(&|v, j| if j % 2 == 0 { v * 1e150 } else { v * 1e-150 }), &with("ml", 2), "columns near 1e150 and 1e-150")?;
    factor(referee, moved(&|v, _| v * 1e200), &with("principal", 2), "columns near 1e200")?;
    factor(
        referee,
        moved(&|v, _| v * 1e200),
        &json!({ "method": "principal", "factors": 2, "matrix": "covariance" }),
        "columns near 1e200, covariances",
    )?;
    factor(
        referee,
        moved(&|v, j| v * 10f64.powi(3 * j as i32)),
        &json!({ "method": "principal", "factors": 2, "matrix": "covariance", "normalize": false }),
        "covariances of columns of very different sizes",
    )?;
    // Matrices typed badly.
    let typed = |columns: &[&[f64]], label: &str, referee: &mut Referee| {
        factor(referee, columns.iter().map(|c| some(c)).collect(), &json!({ "source": "matrix", "factors": 1 }), label)
    };
    typed(&[&[1.0, 0.5, 0.2], &[f64::NAN, 1.0, 0.1], &[f64::NAN, f64::NAN, 1.0]], "the lower half of a matrix", referee)?;
    typed(&[&[1.0, 0.5], &[0.5, 1.0], &[0.2, 0.1]], "a matrix one row short", referee)?;
    typed(&[&[1.0, 0.5, 0.2], &[f64::NAN, 1.0, f64::NAN], &[f64::NAN, f64::NAN, 1.0]], "a matrix with a hole", referee)?;
    typed(&[&[1.0, 0.5, 0.2], &[0.5, -1.0, 0.1], &[0.2, 0.1, 1.0]], "a negative diagonal", referee)?;
    typed(&[&[1.0, 0.9, -0.9], &[0.9, 1.0, 0.9], &[-0.9, 0.9, 1.0]], "correlations no data can have", referee)?;
    Ok(())
}

// ---- Discriminant analysis ----------------------------------------------------------------------

/// The settings of a discriminant analysis by the first column on the others, from what differs
/// from the dialog's own.
fn discriminant_settings(predictors: usize, change: &Value) -> Value {
    let mut settings = json!({
        "groups": 0, "predictors": (1..=predictors).collect::<Vec<_>>(), "method": "linear", "prior": "equal", "priors": null,
        "cross": true, "every": false, "summary": true,
    });
    for (key, value) in change.as_object().into_iter().flatten() {
        settings[key] = value.clone();
    }
    settings
}

fn discriminant(
    referee: &mut Referee,
    groups: Vec<Option<String>>,
    predictors: Vec<Vec<Option<f64>>>,
    change: &Value,
    label: &str,
) -> Result<bool> {
    let settings = discriminant_settings(predictors.len(), change);
    let mut columns = vec![text("Group", groups)];
    columns.extend(predictors.into_iter().enumerate().map(|(i, values)| numeric(&format!("X{}", i + 1), values)));
    check(referee, DISCRIMINANT, columns, &settings, label)
}

fn discriminant_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("discriminant.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let groups = input["codes"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|code| code.as_u64().and_then(|code| input["levels"][code as usize].as_str()).map(str::to_owned))
            .collect();
        let predictors = input["columns"].as_array().into_iter().flatten().map(super::values_of).collect();
        let change = json!({
            "method": input["method"], "prior": input["prior"], "priors": input["given"], "cross": input["cross"], "every": input["every"],
        });
        discriminant(referee, groups, predictors, &change, label)?;
        checked += 1;
    }
    super::check(checked >= 28, || format!("only {checked} reference cases were checked"))
}

fn discriminant_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261229);
    const NAMES: [&str; 5] = ["Alpha", "Beta", "Gamma", "Delta", "Epsilon"];
    let mut fitted = 0;
    for k in 0..40 {
        let g = 2 + whole(&mut random, 4);
        let p = 1 + whole(&mut random, 5);
        let quadratic = k % 3 == 2;
        let apart = [0.3, 1.0, 3.0][k % 3];
        let centres: Vec<Vec<f64>> = (0..g).map(|_| (0..p).map(|_| apart * normal(&mut random)).collect()).collect();
        let mut groups = Vec::new();
        let mut predictors: Vec<Vec<Option<f64>>> = vec![Vec::new(); p];
        for (level, centre) in centres.iter().enumerate() {
            for i in 0..p + 3 + whole(&mut random, 8) {
                let shared = normal(&mut random);
                groups.push((i != 1 || k % 4 != 1).then(|| NAMES[level].to_owned()));
                for (j, column) in predictors.iter_mut().enumerate() {
                    let value = 10.0 + centre[j] + (1.0 + 0.4 * level as f64) * (0.5 * shared + 0.9 * normal(&mut random));
                    let value = (value * 100.0).round() / 100.0 * [1.0, 0.01, 250.0, 1e4][(k + j) % 4];
                    column.push((k % 7 != 3 || i != j + 1).then_some(value));
                }
            }
        }
        let prior = ["equal", "proportional", "given"][k % 5 % 3];
        let change = json!({
            "method": if quadratic { "quadratic" } else { "linear" },
            "prior": prior,
            "priors": (prior == "given").then(|| (1..=g).map(|v| v as f64).collect::<Vec<_>>()),
            "cross": k % 6 != 5,
            "every": k % 4 == 0,
        });
        let label = format!("random discriminant analysis {k} ({g} groups, {p} predictors, {change})");
        fitted += usize::from(discriminant(referee, groups, predictors, &change, &label)?);
    }
    super::check(fitted >= 34, || format!("only {fitted} random discriminant analyses were fitted"))
}

fn discriminant_edges(referee: &mut Referee) -> Result<()> {
    let groups = names(&["A", "A", "A", "A", "B", "B", "B", "B", "C", "C", "C", "C"]);
    let x = some(&[2.0, 2.4, 2.1, 2.9, 3.9, 4.3, 4.0, 3.1, 9.0, 8.5, 8.7, 6.1]);
    let y = some(&[5.0, 5.5, 4.0, 5.2, 4.1, 4.9, 8.3, 9.8, 7.4, 6.6, 7.0, 8.1]);
    let plain = json!({});
    let quadratic = json!({ "method": "quadratic" });
    discriminant(referee, groups.clone(), vec![x.clone(), y.clone()], &plain, "three small groups")?;
    discriminant(referee, groups.clone(), vec![x.clone(), y.clone()], &quadratic, "three small groups, quadratic")?;
    // A row at its group's mean, groups alike, and groups far apart.
    let centred = some(&[1.0, 2.0, 3.0, 2.0, 11.0, 12.0, 13.0, 12.0, 21.0, 22.0, 23.0, 22.0]);
    discriminant(referee, groups.clone(), vec![centred.clone()], &json!({ "every": true }), "rows at their groups' means")?;
    let alike = some(&[1.0, 2.0, 3.0, 2.0, 1.0, 2.0, 3.0, 2.0, 1.0, 2.0, 3.0, 2.0]);
    let other = some(&[1.0, 2.0, 2.0, 3.0, 1.0, 2.0, 2.0, 3.0, 1.0, 2.0, 2.0, 3.0]);
    discriminant(referee, groups.clone(), vec![alike, other], &json!({ "every": true }), "groups with the same means")?;
    let far = some(&[1.0, 1.1, 0.9, 1.2, 1e4, 1.00001e4, 0.99999e4, 1e4, -1e4, -1.00002e4, -0.99999e4, -1e4]);
    discriminant(referee, groups.clone(), vec![far, y.clone()], &json!({ "every": true }), "groups thousands apart")?;
    // Values far off and far apart.
    let moved = |by: &dyn Fn(f64) -> f64, values: &[Option<f64>]| -> Vec<Option<f64>> { values.iter().map(|v| v.map(by)).collect() };
    for (change, how) in [(&plain, "linear"), (&quadratic, "quadratic")] {
        let label = |what: &str| format!("{what}, {how}");
        discriminant(referee, groups.clone(), vec![moved(&|v| 1e9 + v, &x), moved(&|v| -1e9 - v, &y)], change, &label("a billion off"))?;
        let apart = vec![moved(&|v| 1e150 * v, &x), moved(&|v| 1e-150 * v, &y)];
        discriminant(referee, groups.clone(), apart, change, &label("near 1e150 and 1e-150"))?;
        discriminant(referee, groups.clone(), vec![moved(&|v| 1e200 * v, &x)], change, &label("near 1e200"))?;
        discriminant(referee, groups.clone(), vec![x.clone(), some(&[4.0; 12])], change, &label("a flat predictor"))?;
        let twice = moved(&|v| 1.0 - 3.0 * v, &x);
        discriminant(referee, groups.clone(), vec![x.clone(), twice, y.clone()], change, &label("a predictor times −3"))?;
        let within = some(&[1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0, 5.0, 5.0, 5.0, 5.0]);
        discriminant(referee, groups.clone(), vec![x.clone(), within], change, &label("a predictor flat within the groups"))?;
        // Missing values, a group left with one row, and rows with no group.
        let mut holes = x.clone();
        holes[0] = None;
        discriminant(referee, groups.clone(), vec![holes.clone()], change, &label("a missing value"))?;
        (holes[1], holes[2]) = (None, None);
        discriminant(referee, groups.clone(), vec![holes.clone(), y.clone()], change, &label("a group left with one row"))?;
        let mut open = groups.clone();
        (open[3], open[11]) = (None, None);
        discriminant(referee, open, vec![x.clone()], change, &label("two rows with no group"))?;
    }
    // Too few rows, too many predictors and two groups.
    let few = [0, 1, 4, 5];
    let some_of = |values: &[Option<f64>]| few.iter().map(|&i| values[i]).collect::<Vec<_>>();
    let two: Vec<Option<String>> = few.iter().map(|&i| groups[i].clone()).collect();
    discriminant(referee, two.clone(), vec![some_of(&x)], &plain, "four rows in two groups")?;
    discriminant(referee, two.clone(), vec![some_of(&x), some_of(&y)], &json!({ "cross": false }), "four rows, two predictors")?;
    discriminant(referee, two, vec![some_of(&x), some_of(&y)], &plain, "four rows, two predictors, each held out")?;
    Ok(())
}

// ---- Correspondence analysis --------------------------------------------------------------------

/// The settings of a correspondence analysis, from what differs from the dialog's own.
fn correspondence_settings(change: &Value) -> Value {
    let mut settings = json!({
        "data": "raw", "rowVariable": -1, "columnVariable": -1, "frequencies": -1, "counts": [], "variables": [], "extraVariables": [],
        "extraRows": "", "extraColumns": "", "components": 2, "map": "symmetric", "tables": true,
    });
    for (key, value) in change.as_object().into_iter().flatten() {
        settings[key] = value.clone();
    }
    settings
}

/// A table typed in the worksheet: its rows' names, then a column of counts for each of its columns.
fn typed(
    referee: &mut Referee,
    rows: &[String],
    columns: &[String],
    counts: &[Vec<Option<f64>>],
    change: &Value,
    label: &str,
) -> Result<bool> {
    let mut sheet = vec![text("Row", rows.iter().map(|name| Some(name.clone())).collect())];
    sheet.extend(columns.iter().enumerate().map(|(j, name)| numeric(name, counts.iter().map(|row| row[j]).collect())));
    let mut settings = correspondence_settings(change);
    settings["data"] = json!("table");
    settings["rowVariable"] = json!(0);
    settings["counts"] = json!((1..=columns.len()).collect::<Vec<_>>());
    check(referee, CORRESPONDENCE, sheet, &settings, label)
}

fn strings(value: &Value) -> Vec<String> {
    value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
}

/// A category column from codes and their names.
fn coded(name: &str, codes: &Value, levels: &[String]) -> Column {
    let codes = codes.as_array().into_iter().flatten();
    text(name, codes.map(|code| code.as_u64().and_then(|code| levels.get(code as usize)).cloned()).collect())
}

fn correspondence_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("correspondence.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let (rows, columns) = (strings(&input["rowNames"]), strings(&input["columnNames"]));
        let picked = |names: &[String], places: &Value| -> String {
            let places = places.as_array().into_iter().flatten().filter_map(Value::as_u64);
            places.map(|at| names[at as usize].clone()).collect::<Vec<_>>().join("; ")
        };
        let mut change = json!({ "components": input["components"] });
        if input["analysis"] == json!("simple") {
            change["extraRows"] = json!(picked(&rows, &input["extraRows"]));
            change["extraColumns"] = json!(picked(&columns, &input["extraColumns"]));
        }
        let weights = input["frequencies"].is_array().then(|| numeric("Times", super::values_of(&input["frequencies"])));
        if let Some(counts) = input["counts"].as_array() {
            let counts: Vec<Vec<Option<f64>>> = counts.iter().map(super::values_of).collect();
            typed(referee, &rows, &columns, &counts, &change, label)?;
        } else {
            let mut sheet = Vec::new();
            if input["analysis"] == json!("simple") {
                sheet = vec![coded("Row", &input["rowCodes"], &rows), coded("Column", &input["columnCodes"], &columns)];
                change["rowVariable"] = json!(0);
                change["columnVariable"] = json!(1);
            } else {
                let (mut own, mut extra) = (Vec::new(), Vec::new());
                for (at, variable) in input["variables"].as_array().into_iter().flatten().enumerate() {
                    let name = variable["name"].as_str().unwrap_or_default();
                    sheet.push(coded(name, &variable["codes"], &strings(&variable["levels"])));
                    if variable["extra"] == json!(true) { extra.push(at) } else { own.push(at) }
                }
                if own.len() < 2 {
                    continue; // refused by the settings themselves
                }
                change["data"] = json!("multiple");
                change["variables"] = json!(own);
                change["extraVariables"] = json!(extra);
            }
            if let Some(weights) = weights {
                change["frequencies"] = json!(sheet.len());
                sheet.push(weights);
            }
            check(referee, CORRESPONDENCE, sheet, &correspondence_settings(&change), label)?;
        }
        checked += 1;
    }
    super::check(checked >= 25, || format!("only {checked} reference cases were checked"))
}

fn correspondence_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261230);
    let mut fitted = 0;
    for k in 0..40 {
        let label = format!("random correspondence analysis {k}");
        let given = if k % 4 == 3 {
            // Several questions, answered with a leaning of each row's own.
            let q = 2 + whole(&mut random, 4);
            let n = 30 + whole(&mut random, 60);
            let levels: Vec<usize> = (0..q).map(|_| 2 + whole(&mut random, 3)).collect();
            let mut columns: Vec<Vec<Option<String>>> = vec![Vec::new(); q];
            for i in 0..n {
                let leaning = random.next();
                for (v, (column, &l)) in columns.iter_mut().zip(&levels).enumerate() {
                    let at = if random.next() < 0.5 { (leaning * l as f64) as usize } else { whole(&mut random, l) };
                    column.push((k % 8 != 7 || i % 13 != v).then(|| format!("{}{}", ["low", "mid", "high", "top"][at], v % 2)));
                }
            }
            let mut sheet: Vec<Column> = columns.into_iter().enumerate().map(|(v, column)| text(&format!("Q{}", v + 1), column)).collect();
            let own = if q > 2 && k % 8 == 3 { q - 1 } else { q };
            let mut change = json!({
                "data": "multiple", "variables": (0..own).collect::<Vec<_>>(), "extraVariables": (own..q).collect::<Vec<_>>(),
                "components": 1 + k % 4,
            });
            if k % 5 == 0 {
                change["frequencies"] = json!(q);
                sheet.push(numeric("Times", (0..n).map(|_| Some(whole(&mut random, 5) as f64)).collect()));
            }
            check(referee, CORRESPONDENCE, sheet, &correspondence_settings(&change), &label)?
        } else {
            let (rows, columns) = (2 + whole(&mut random, 7), 2 + whole(&mut random, 6));
            let names = |stem: &str, n: usize| -> Vec<String> { (1..=n).map(|i| format!("{stem} {i}")).collect() };
            let leaning: Vec<f64> = (0..columns).map(|_| random.next()).collect();
            let size = [20.0, 300.0, 1e6, 0.37][k % 4];
            let counts: Vec<Vec<Option<f64>>> = (0..rows)
                .map(|_| {
                    let own = random.next();
                    let cell = |leaning: &f64| {
                        let value = size * (0.2 + 1.0 - (own - leaning).abs()) * (0.5 + random.next());
                        if size < 1.0 { value } else { value.round() }
                    };
                    leaning.iter().map(cell).map(Some).collect()
                })
                .collect();
            let map = ["symmetric", "rows", "columns"][k % 3];
            let change = json!({
                "components": 1 + k % 5,
                "extraRows": if rows > 3 && k % 3 == 1 { "row 2; row 4" } else { "" },
                "extraColumns": if columns > 3 && k % 5 == 2 { "column 1" } else { "" },
                "map": map,
            });
            typed(referee, &names("row", rows), &names("column", columns), &counts, &change, &label)?
        };
        fitted += usize::from(given);
    }
    super::check(fitted >= 38, || format!("only {fitted} random correspondence analyses were fitted"))
}

fn correspondence_edges(referee: &mut Referee) -> Result<()> {
    let plain = json!({ "components": 3 });
    let table = |rows: &[&[f64]]| -> Vec<Vec<Option<f64>>> { rows.iter().map(|row| some(row)).collect() };
    let mut run = |counts: &[Vec<Option<f64>>], change: &Value, label: &str| -> Result<bool> {
        let rows: Vec<String> = (1..=counts.len()).map(|i| format!("r{i}")).collect();
        let columns: Vec<String> = (1..=counts[0].len()).map(|j| format!("c{j}")).collect();
        typed(referee, &rows, &columns, counts, change, label)
    };
    let base = table(&[&[12.0, 5.0, 3.0, 7.0], &[4.0, 9.0, 4.0, 1.0], &[7.0, 6.0, 20.0, 3.0], &[1.0, 2.0, 8.0, 15.0]]);
    run(&base, &plain, "a small table")?;
    let sized = |size: f64| -> Vec<Vec<Option<f64>>> { base.iter().map(|row| row.iter().map(|v| v.map(|v| v * size)).collect()).collect() };
    for size in [1e150, 1e-150, 1e300, 1e-300, 1e14] {
        run(&sized(size), &plain, &format!("counts {size:e} times as large"))?;
    }
    // The diagonal: every axis alike.
    run(&table(&[&[5.0, 0.0, 0.0], &[0.0, 5.0, 0.0], &[0.0, 0.0, 5.0]]), &plain, "a diagonal table")?;
    run(&table(&[&[8.0, 1.0], &[1.0, 8.0]]), &plain, "two by two")?;
    // Rows a hair from independence, and exactly independent ones.
    run(&table(&[&[1e9, 1e9 + 1.0], &[1e9, 1e9]]), &plain, "a hair from independence")?;
    run(&table(&[&[1.0, 2.0], &[2.0, 4.0]]), &plain, "independent rows")?;
    run(&table(&[&[1e300, 1.0], &[2.0, 4.0]]), &plain, "counts too far apart")?;
    run(&table(&[&[1.0, -2.0], &[2.0, 4.0]]), &plain, "a count below 0")?;
    run(&table(&[&[0.0, 0.0], &[2.0, 4.0]]), &plain, "one row left")?;
    // Blanks, an empty row and an empty column.
    let mut holes = base.clone();
    holes[1] = vec![None, None, None, None];
    holes.iter_mut().for_each(|row| row[2] = Some(0.0));
    holes[3][0] = None;
    run(&holes, &plain, "an empty row, an empty column and a blank")?;
    // Supplementary lines, one with nothing in the other's columns.
    run(&base, &json!({ "extraRows": "r2", "extraColumns": "c4; c1" }), "supplementary lines")?;
    run(&base, &json!({ "extraRows": "r2; r3; r4" }), "one active row left")?;
    let only = table(&[&[3.0, 5.0, 0.0], &[4.0, 1.0, 0.0], &[0.0, 0.0, 7.0]]);
    run(&only, &json!({ "extraColumns": "c3" }), "a row with counts in a supplementary column only")?;
    // Columns of categories: a question of one answer, two alike and one with nothing in common.
    let a = names(&["x", "x", "y", "y", "x", "y", "x", "y"]);
    let b = names(&["u", "u", "v", "v", "v", "u", "u", "v"]);
    let c = names(&["p", "q", "p", "q", "p", "q", "p", "q"]);
    let one = names(&["z"; 8]);
    let several = |change: &Value| {
        let mut change = change.clone();
        change["data"] = json!("multiple");
        correspondence_settings(&change)
    };
    let sheet =
        || vec![text("A", a.clone()), text("B", b.clone()), text("C", c.clone()), text("One", one.clone()), text("A again", a.clone())];
    check(referee, CORRESPONDENCE, sheet(), &several(&json!({ "variables": [0, 1, 2], "extraVariables": [4] })), "three questions")?;
    check(referee, CORRESPONDENCE, sheet(), &several(&json!({ "variables": [0, 4] })), "a question twice")?;
    check(referee, CORRESPONDENCE, sheet(), &several(&json!({ "variables": [0, 3] })), "a question with one answer")?;
    let weights = numeric("Times", vec![Some(0.0), Some(2.0), None, Some(1.5), Some(3.0), Some(1.0), Some(4.0), Some(2.0)]);
    let mut weighted = sheet();
    weighted.push(weights);
    check(referee, CORRESPONDENCE, weighted.clone(), &several(&json!({ "variables": [0, 1, 2], "frequencies": 5 })), "weighted questions")?;
    let raw = json!({ "rowVariable": 0, "columnVariable": 1, "frequencies": 5 });
    check(referee, CORRESPONDENCE, weighted, &correspondence_settings(&raw), "a table from weighted rows")?;
    Ok(())
}
