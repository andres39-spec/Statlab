//! Analyze mixture design: the Show-code Python, which solves Scheffé's least squares exactly in
//! fractions, against the Rust engine's double-double QR, on the reference cases, seeded random
//! designs (simplex lattices and centroids, with and without check blends, extreme vertices on
//! proportions and pseudo-components, replicated, blocked, at every model and several levels) and
//! the edges: an exact quadratic, a flat response, values near 1e±200 and a billion off.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::doe_mixture::{Mixture, MixtureKind, mixture_runs};
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::Column;
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::scripts::mixture::{MixtureModel, mixture_terms};

use super::{Referee, Verdict, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("analyze mixture design: the reference cases", references),
    ("analyze mixture design: 40 seeded random designs", random),
    ("analyze mixture design: an exact quadratic, no scatter, far values", edges),
];

const COMMAND: &str = "stat.doe.mixture.analyze";

const MODELS: [MixtureModel; 4] = [MixtureModel::Quadratic, MixtureModel::Linear, MixtureModel::SpecialCubic, MixtureModel::FullCubic];

/// One design with its response, each component's amounts and the blocks.
struct Data {
    y: Vec<Option<f64>>,
    components: Vec<Vec<Option<f64>>>,
    blocks: Option<Vec<Option<f64>>>,
}

/// Values in the response's units: a fit, a residual, a coefficient or a sum's square root, which
/// cancel toward 0 where the runs lie close to the model or a term does nothing.
fn in_response_units(path: &str) -> bool {
    [".coefficient", ".se", ".s"].iter().any(|key| path.ends_with(key))
        || path.contains(".fits[")
        || path.contains(".residuals[")
        || path.contains(".fit[")
        || path.ends_with(".fit")
        || path.ends_with(".residual")
}

/// Sums of squares and mean squares, in the response's units squared.
fn in_squared_units(path: &str) -> bool {
    [".ss", ".ms", ".press"].iter().any(|key| path.ends_with(key))
}

/// Whether both engines gave a result; an error if they disagree beyond what exact fractions
/// against double-double allow.
fn fit(referee: &mut Referee, data: &Data, model: MixtureModel, pseudo: bool, alpha: f64, label: &str) -> Result<bool> {
    let scale = data.y.iter().flatten().fold(0.0f64, |most, v| most.max(v.abs()));
    let mut columns: Vec<Column> = vec![numeric("Y", data.y.clone())];
    columns.extend(data.components.iter().enumerate().map(|(i, values)| numeric(&format!("C{}", i + 1), values.clone())));
    let components: Vec<usize> = (1..=data.components.len()).collect();
    // A column index, or −1 for no blocks, as the dialog gives it.
    let blocks = data.blocks.as_ref().map_or(-1, |values| {
        columns.push(numeric("Block", values.clone()));
        columns.len() as i64 - 1
    });
    let settings = json!({
        "response": 0,
        "components": components,
        "blocks": blocks,
        "model": model.key(),
        "pseudo": pseudo,
        "alpha": alpha,
        "trace": true,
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

fn column_of(value: &Value) -> Vec<Option<f64>> {
    value.as_array().into_iter().flatten().map(Value::as_f64).collect()
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("mixture.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let model = MixtureModel::parse(input["model"].as_str().unwrap_or_default()).ok_or("an unknown model")?;
        let blocks = input["blocks"].as_array().map(|blocks| blocks.iter().map(|b| b.as_f64().map(|b| b + 1.0)).collect());
        let data = Data {
            y: column_of(&input["y"]),
            components: input["components"].as_array().into_iter().flatten().map(column_of).collect(),
            blocks,
        };
        let pseudo = input["pseudo"].as_bool() == Some(true);
        let alpha = input["alpha"].as_f64().unwrap_or(0.05);
        if !fit(referee, &data, model, pseudo, alpha, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
        checked += 1;
    }
    if checked < 10 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

/// A normal draw from the sum of 12 uniforms.
fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261230);
    for n in 0..40 {
        let q = [3, 3, 4, 2, 5][n % 5];
        let model = MODELS[n % 4];
        // A special cubic needs three components, and a full cubic a lattice fine enough.
        // (Exact fractions take minutes past about 20 terms, so the cubics stay at 3 or 4 components.)
        let model = match model {
            MixtureModel::SpecialCubic if !(3..=4).contains(&q) => MixtureModel::Quadratic,
            MixtureModel::FullCubic if q == 4 => MixtureModel::SpecialCubic,
            MixtureModel::FullCubic if q > 4 => MixtureModel::Quadratic,
            model => model,
        };
        let total = [1.0, 100.0, 50.0][n % 3];
        let (kind, lower, upper, pseudo) = match n % 4 {
            0 => (MixtureKind::Lattice(if model == MixtureModel::FullCubic { 3 } else { 2 + n % 2 }), vec![0.0; q], vec![], false),
            1 => (MixtureKind::Centroid, vec![0.0; q], vec![], false),
            2 => {
                let lower: Vec<f64> = (0..q).map(|i| total * [0.05, 0.1, 0.0, 0.15, 0.05][i]).collect();
                (MixtureKind::Lattice(if model == MixtureModel::FullCubic { 3 } else { 2 }), lower, vec![], n % 8 == 2)
            }
            _ => {
                let lower: Vec<f64> = (0..q).map(|i| total * [0.1, 0.2, 0.05, 0.1, 0.0][i]).collect();
                let upper: Vec<f64> = (0..q).map(|i| total * [0.6, 0.7, 0.5, 0.4, 0.3][i]).collect();
                (MixtureKind::ExtremeVertices(2), lower, upper, n % 8 == 7)
            }
        };
        let design = Mixture { kind, total, lower, upper, center: true, axial: n % 3 == 0 };
        // Replicated until the model has more runs than terms (a special cubic on a {q, 2}
        // lattice keeps few distinct blends, and its triples are aliased but for the centroid).
        let terms = mixture_terms(q, model).len();
        let mut replicates = 1 + n % 2;
        let runs = loop {
            let blocked = replicates > 1 && n % 5 == 1;
            let runs =
                mixture_runs(&design, replicates, blocked, true, n as u32).map_err(|problem| format!("random design {n}: {problem:?}"))?;
            if runs.len() >= terms + 3 {
                break runs;
            }
            replicates += 1;
        };
        let blocked = runs.iter().any(|run| run.block > 0);
        let decimals = [1, 2, 3][(random.next() * 3.0).floor() as usize];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let pure: Vec<f64> = (0..q).map(|_| 10.0 + random.next() * 20.0).collect();
        let pairs: Vec<f64> = (0..q * q).map(|_| (random.next() - 0.5) * 30.0).collect();
        let noise = [0.05, 0.4, 1.5][(random.next() * 3.0).floor() as usize];
        let start = [0.0, 0.0, 1e4][n % 3];
        let mut data = Data { y: Vec::new(), components: vec![Vec::new(); q], blocks: blocked.then(Vec::new) };
        for run in &runs {
            let x: Vec<f64> = run.amounts.iter().map(|a| a / total).collect();
            let mut truth = start + if run.block == 1 { 0.7 } else { 0.0 };
            for i in 0..q {
                truth += pure[i] * x[i];
                for j in i + 1..q {
                    truth += pairs[i * q + j] * x[i] * x[j];
                }
            }
            data.y.push(Some(round(truth + noise * normal(&mut random))));
            for (i, &amount) in run.amounts.iter().enumerate() {
                // The amounts as a person types them: rounded to a few digits.
                data.components[i].push(Some((amount * 1e6).round() / 1e6));
            }
            if let Some(blocks) = &mut data.blocks {
                blocks.push(Some(run.block as f64 + 1.0));
            }
        }
        if n % 7 == 3 && data.y.len() > 8 {
            data.y[1] = None;
            data.components[0][4] = None;
        }
        let alpha = [0.05, 0.1, 0.01][n % 3];
        let label = format!(
            "random design {n} ({q} components, {:?}, {} runs, total {total}{}{}, {})",
            design.kind,
            runs.len(),
            if blocked { ", blocked" } else { "" },
            if pseudo { ", pseudo-components" } else { "" },
            model.key()
        );
        // A design too small for its model is refused by both; that is checked too.
        fit(referee, &data, model, pseudo, alpha, &label)?;
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    // The {3, 2} simplex lattice with the centroid and the axial blends, twice over.
    let design = Mixture { kind: MixtureKind::Lattice(2), total: 1.0, lower: vec![0.0; 3], upper: vec![], center: true, axial: true };
    let runs = mixture_runs(&design, 2, false, false, 0).map_err(|problem| format!("{problem:?}"))?;
    let make = |y: Vec<f64>| Data {
        y: y.into_iter().map(Some).collect(),
        components: (0..3).map(|i| runs.iter().map(|run| Some(run.amounts[i])).collect()).collect(),
        blocks: None,
    };
    let quadratic = |x: &[f64], scale: f64, shift: f64| {
        shift + scale * (12.0 * x[0] + 9.0 * x[1] + 15.0 * x[2] + 18.0 * x[0] * x[1] - 8.0 * x[0] * x[2] + 6.0 * x[1] * x[2])
    };
    let exact: Vec<f64> = runs.iter().map(|run| quadratic(&run.amounts, 1.0, 0.0)).collect();
    fit(referee, &make(exact), MixtureModel::Quadratic, false, 0.05, "an exact quadratic")?;
    fit(referee, &make(vec![7.5; runs.len()]), MixtureModel::Quadratic, false, 0.05, "a flat response")?;
    let wobble = [0.3, -0.1, 0.2, -0.4, 0.1, 0.0, -0.2, 0.25, -0.15, 0.05, 0.35, -0.3, 0.1, 0.2];
    for (scale, shift, label) in
        [(1e200, 0.0, "values near 1e200"), (1e-200, 0.0, "values near 1e-200"), (1.0, 1e9, "values a billion off")]
    {
        let y: Vec<f64> =
            runs.iter().enumerate().map(|(i, run)| quadratic(&run.amounts, scale, shift) + wobble[i % wobble.len()] * scale).collect();
        if !fit(referee, &make(y), MixtureModel::Quadratic, false, 0.05, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    // The full cubic on pseudo-components of a lattice in grams, where the binary blends give two
    // components the same share and the differences alias (M4 review 9).
    let a = [243.0, 15.0, 15.0, 129.0, 129.0, 15.0, 91.0];
    let b = [24.0, 252.0, 24.0, 138.0, 24.0, 138.0, 100.0];
    let c = [33.0, 33.0, 261.0, 33.0, 147.0, 147.0, 109.0];
    let y = [
        16.45, 10.99, 10.9, 18.53, 14.24, 10.31, 13.66, 18.52, 12.87, 10.75, 16.16, 13.17, 12.46, 14.65, 16.04, 11.16, 9.32, 16.77, 13.64,
        10.15, 15.0,
    ];
    let thrice = |column: &[f64; 7]| (0..21).map(|i| Some(column[i % 7])).collect::<Vec<_>>();
    let grams = Data { y: y.iter().map(|&v| Some(v)).collect(), components: vec![thrice(&a), thrice(&b), thrice(&c)], blocks: None };
    if !fit(referee, &grams, MixtureModel::FullCubic, true, 0.05, "equal shares on pseudo-components")? {
        return Err("equal shares on pseudo-components: both engines refused it".to_owned());
    }
    Ok(())
}
