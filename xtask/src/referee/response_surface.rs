//! Analyze response surface design: the Show-code Python, which solves least squares exactly in
//! fractions and takes the stationary point's eigenvalues from NumPy, against the Rust engine's
//! double-double QR, on the reference cases whose terms are a dialog's model, seeded random designs
//! (central composite designs, rotatable, face-centered and inscribed, full and half-fraction
//! cubes, with and without blocks, and Box-Behnken designs, at every model and several levels)
//! and the edges: an exact quadratic, a flat response, values near 1e±200 and a billion off.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::doe_design::TwoLevel;
use statlab_data::doe_surface::box_behnken_runs;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::Column;
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::scripts::response_surface::{SurfaceModel, coding_levels, surface_terms};

use super::{Referee, Verdict, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("analyze response surface design: the reference cases", references),
    ("analyze response surface design: 40 seeded random designs", random),
    ("analyze response surface design: an exact quadratic, no scatter, far values", edges),
];

const COMMAND: &str = "stat.doe.response-surface.analyze";

const MODELS: [SurfaceModel; 4] = [SurfaceModel::Full, SurfaceModel::Linear, SurfaceModel::Squares, SurfaceModel::Interactions];

/// One design with its response, each factor's values in its own units and the blocks.
struct Data {
    y: Vec<Option<f64>>,
    factors: Vec<Vec<Option<f64>>>,
    blocks: Option<Vec<Option<f64>>>,
}

/// Values in the response's units: a fit, a residual, a coefficient or a sum's square root, which
/// cancel toward 0 where the runs lie close to the model or a term does nothing.
fn in_response_units(path: &str) -> bool {
    [".coefficient", ".se", ".fit", ".s", ".residual"].iter().any(|key| path.ends_with(key))
        || path.contains(".fits[")
        || path.contains(".residuals[")
        || path.contains(".eigenvalues[")
}

/// Sums of squares and mean squares, in the response's units squared.
fn in_squared_units(path: &str) -> bool {
    [".ss", ".ms", ".press"].iter().any(|key| path.ends_with(key))
}

/// Whether both engines gave a result; an error if they disagree beyond what exact fractions
/// against double-double allow.
fn fit(referee: &mut Referee, data: &Data, model: SurfaceModel, alpha: f64, label: &str) -> Result<bool> {
    let scale = data.y.iter().flatten().fold(0.0f64, |most, v| most.max(v.abs()));
    let mut columns: Vec<Column> = vec![numeric("Y", data.y.clone())];
    columns.extend(data.factors.iter().enumerate().map(|(i, values)| numeric(&format!("F{}", i + 1), values.clone())));
    let factors: Vec<usize> = (1..=data.factors.len()).collect();
    // A column index, or −1 for no blocks, as the dialog gives it.
    let blocks = data.blocks.as_ref().map_or(-1, |values| {
        columns.push(numeric("Block", values.clone()));
        columns.len() as i64 - 1
    });
    let settings = json!({
        "response": 0,
        "factors": factors,
        "blocks": blocks,
        "model": model.key(),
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

/// The engine's result read as the app reads it, into a result it can show.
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

/// The model whose terms these are, if a dialog's model gives them.
fn model_of(terms: &Value, k: usize) -> Option<SurfaceModel> {
    let terms: Vec<Vec<usize>> = serde_json::from_value(terms.clone()).ok()?;
    MODELS.into_iter().find(|&model| surface_terms(k, model) == terms)
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("response-surface.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let factors: Vec<Vec<Option<f64>>> = input["factors"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|column| column.as_array().into_iter().flatten().map(Value::as_f64).collect())
            .collect();
        let k = factors.len();
        let Some(model) = model_of(&input["terms"], k) else { continue };
        // The dialog codes each factor by its own values; a case whose ranges differ is the
        // engine's alone.
        let same_coding = factors.iter().zip(input["ranges"].as_array().into_iter().flatten()).all(|(values, range)| {
            let values: Vec<f64> = values.iter().flatten().copied().collect();
            coding_levels(&values)
                .zip(range.as_array())
                .is_some_and(|([low, high], pair)| pair[0].as_f64() == Some(low) && pair[1].as_f64() == Some(high))
        });
        if !same_coding {
            continue;
        }
        let blocks = input["blocks"].as_array().map(|blocks| blocks.iter().map(|b| b.as_f64().map(|b| b + 1.0)).collect());
        let data = Data { y: input["y"].as_array().into_iter().flatten().map(Value::as_f64).collect(), factors, blocks };
        let alpha = input["alpha"].as_f64().unwrap_or(0.05);
        if !fit(referee, &data, model, alpha, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
        checked += 1;
    }
    if checked < 10 {
        return Err(format!("only {checked} reference cases have a dialog's model and coding"));
    }
    Ok(())
}

/// A normal draw from the sum of 12 uniforms.
fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

/// The corner runs of a 2-level factorial, full or a fraction.
fn corners(k: usize, runs: usize) -> Vec<Vec<f64>> {
    let design = TwoLevel::of(k, runs).expect("a 2-level design");
    (0..design.runs())
        .map(|i| {
            let base = |j: usize| if i >> j & 1 == 1 { 1.0 } else { -1.0 };
            let mut row: Vec<f64> = (0..design.base).map(base).collect();
            for &generator in &design.generators {
                row.push((0..design.base).filter(|&j| generator >> j & 1 == 1).map(base).product());
            }
            row
        })
        .collect()
}

/// A central composite design in coded units, each run with its block: the cube (block 0) and its
/// center points, then the axial points at ±α and theirs (block 1 when blocked, else 0). Inscribed,
/// every run is divided by α.
fn composite(k: usize, cube_runs: usize, alpha: f64, inscribed: bool, centers: usize, blocked: bool) -> Vec<(Vec<f64>, usize)> {
    let mut runs: Vec<(Vec<f64>, usize)> = corners(k, cube_runs).into_iter().map(|row| (row, 0)).collect();
    let axial_block = usize::from(blocked);
    let (cube_centers, axial_centers) = if blocked { (centers - centers / 2, centers / 2) } else { (centers, 0) };
    runs.extend((0..cube_centers).map(|_| (vec![0.0; k], 0)));
    for j in 0..k {
        for sign in [-1.0, 1.0] {
            let mut row = vec![0.0; k];
            row[j] = sign * alpha;
            runs.push((row, axial_block));
        }
    }
    runs.extend((0..axial_centers).map(|_| (vec![0.0; k], axial_block)));
    if inscribed {
        for (row, _) in &mut runs {
            for code in row.iter_mut() {
                *code /= alpha;
            }
        }
    }
    runs
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261229);
    for n in 0..40 {
        let k = [2, 3, 4, 5, 3][n % 5];
        let box_behnken = n % 5 == 4 || (n % 7 == 6 && (3..=7).contains(&k));
        let blocked = n % 4 == 1;
        let centers = 3 + n % 4;
        let runs: Vec<(Vec<f64>, usize)> = if box_behnken {
            let replicates = 1 + n % 2;
            box_behnken_runs(k, centers, replicates, blocked && replicates > 1, false, 0)
                .map_err(|problem| format!("Box-Behnken design: {problem:?}"))?
                .into_iter()
                .map(|run| (run.coded, run.block))
                .collect()
        } else {
            let cube_runs = if k == 5 && n % 2 == 0 { 16 } else { 1 << k };
            let rotatable = (cube_runs as f64).sqrt().sqrt();
            let (alpha, inscribed) = match n % 3 {
                0 => (rotatable, false),
                1 => (1.0, false),
                _ => (rotatable, true),
            };
            composite(k, cube_runs, alpha, inscribed, centers, blocked)
        };
        let decimals = [1, 2, 3][(random.next() * 3.0).floor() as usize];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let linear: Vec<f64> = (0..k).map(|_| (random.next() - 0.5) * 6.0).collect();
        let squares: Vec<f64> = (0..k).map(|_| -random.next() * 3.0).collect();
        let noise = [0.05, 0.4, 1.5][(random.next() * 3.0).floor() as usize];
        let start = [50.0, 0.0, 1e4][n % 3];
        let ranges: Vec<[f64; 2]> = (0..k).map(|j| [[10.0, 20.0], [0.5, 1.5], [150.0, 175.0], [-1.0, 1.0], [2.0, 3.0]][j % 5]).collect();
        let mut data = Data { y: Vec::new(), factors: vec![Vec::new(); k], blocks: blocked.then(Vec::new) };
        for (row, block) in &runs {
            let mut truth = start + if *block == 1 { 0.7 } else { 0.0 };
            for (j, &code) in row.iter().enumerate() {
                truth += linear[j] * code + squares[j] * code * code;
            }
            truth += 1.2 * row[0] * row[1];
            data.y.push(Some(round(truth + noise * normal(&mut random))));
            for (j, &code) in row.iter().enumerate() {
                let [low, high] = ranges[j];
                // The settings as a person types them: rounded to a few digits.
                let value = (low + high) / 2.0 + code * (high - low) / 2.0;
                data.factors[j].push(Some((value * 1e4).round() / 1e4));
            }
            if let Some(blocks) = &mut data.blocks {
                blocks.push(Some(*block as f64 + 1.0));
            }
        }
        if n % 7 == 3 {
            data.y[1] = None;
            data.factors[0][4] = None;
        }
        let model = MODELS[n % 4];
        let alpha = [0.05, 0.1, 0.01][n % 3];
        let label = format!(
            "random design {n} ({k} factors, {}, {} runs, {centers} centers{}, {})",
            if box_behnken { "Box-Behnken" } else { "central composite" },
            runs.len(),
            if blocked { ", blocked" } else { "" },
            model.key()
        );
        if !fit(referee, &data, model, alpha, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    // A face-centered design of two factors with 5 center points, at 1 to 3 in each factor.
    let design = composite(2, 4, 1.0, false, 5, false);
    let make = |y: Vec<f64>| Data {
        y: y.into_iter().map(Some).collect(),
        factors: (0..2).map(|j| design.iter().map(|(row, _)| Some(2.0 + row[j])).collect()).collect(),
        blocks: None,
    };
    let quadratic = |row: &[f64], scale: f64, shift: f64| {
        shift + scale * (5.0 + 2.0 * row[0] - 1.5 * row[1] - 0.75 * row[0] * row[0] - 0.5 * row[1] * row[1] + 0.25 * row[0] * row[1])
    };
    // An exact quadratic: no scatter at all.
    let exact: Vec<f64> = design.iter().map(|(row, _)| quadratic(row, 1.0, 0.0)).collect();
    fit(referee, &make(exact), SurfaceModel::Full, 0.05, "an exact quadratic")?;
    // A flat response.
    fit(referee, &make(vec![7.5; design.len()]), SurfaceModel::Full, 0.05, "a flat response")?;
    // The same scatter at 1e±200 and a billion off.
    let wobble = [0.3, -0.1, 0.2, -0.4, 0.1, 0.0, -0.2, 0.25, -0.15, 0.05, 0.35, -0.3, 0.1];
    for (scale, shift, label) in
        [(1e200, 0.0, "values near 1e200"), (1e-200, 0.0, "values near 1e-200"), (1.0, 1e9, "values a billion off")]
    {
        let y: Vec<f64> = design.iter().zip(wobble).map(|((row, _), w)| quadratic(row, scale, shift) + w * scale).collect();
        if !fit(referee, &make(y), SurfaceModel::Full, 0.05, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}
