//! Gage linearity and bias, and the type 1 gage study: the Show-code Python against the Rust engine
//! on the reference cases, seeded random studies (references in any order, unequal readings per
//! reference, with and without the process variation; type 1 studies with limits or a tolerance,
//! every share and multiplier, with and without a resolution) and the edges: two references, a
//! gauge exactly on a line, no scatter, missing cells, and values far from 1.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};

use super::{Referee, Verdict, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("gage linearity and bias: the reference cases", linearity_references),
    ("gage linearity and bias: 40 seeded random studies", linearity_random),
    ("gage linearity and bias: two references, a line, missing cells, values far from 1", linearity_edges),
    ("type 1 gage study: the reference cases", type1_references),
    ("type 1 gage study: 40 seeded random studies", type1_random),
    ("type 1 gage study: no scatter, limits, missing cells, values far from 1", type1_edges),
];

/// Each reading's reference and the reading.
type Pairs = (Vec<Option<f64>>, Vec<Option<f64>>);

/// Whether both gave a result; an error if they disagree.
fn agree(
    referee: &mut Referee,
    command: &str,
    columns: Vec<statlab_data::worksheet::Column>,
    settings: &Value,
    label: &str,
) -> Result<bool> {
    let worksheet = sheet(columns);
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

fn floats(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|values| values.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

fn linearity(
    referee: &mut Referee,
    references: Vec<Option<f64>>,
    readings: Vec<Option<f64>>,
    variation: Value,
    method: &str,
    label: &str,
) -> Result<bool> {
    let columns = vec![numeric("Reference", references), numeric("Reading", readings)];
    let settings = json!({ "reference": 0, "column": 1, "variation": variation, "method": method });
    let worksheet = sheet(columns);
    match referee.verdict("stat.quality.gage.linearity-bias", &worksheet, &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            // By the range method each repeatability is R/d₂* on Patnaik's degrees of freedom, and
            // the engine and the Python each work d₂* and ν out by their own quadratures, to about
            // 12 and 13 digits; a p-value far in the tail multiplies that relative error by about
            // t²·(ν + 1)/(ν + t²) (1.6e-12 of a p of 1.4e-10 at t ≈ 9), so p-values agree to 1e-10.
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let loose = method == "range" && d.path.ends_with(".p");
                    !(loose && matches!((d.python.as_f64(), d.rust.as_f64()), (Some(a), Some(b)) if super::agree(a, b, 10)))
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

fn type1(referee: &mut Referee, values: Vec<Option<f64>>, settings: Value, label: &str) -> Result<bool> {
    let mut settings = settings;
    settings["column"] = json!(0);
    for key in ["lower", "upper", "tolerance", "resolution"] {
        if settings.get(key).is_none() {
            settings[key] = Value::Null;
        }
    }
    agree(referee, "stat.quality.gage.type-1", vec![numeric("Reading", values)], &settings, label)
}

/// A normal draw from the sum of 12 uniforms.
fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn linearity_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("gage-accuracy.json")?;
    for case in refs["linearity"].as_array().ok_or("no linearity cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let method = input["method"].as_str().unwrap_or("range");
        if !linearity(referee, floats(&input["references"]), floats(&input["readings"]), input["variation"].clone(), method, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn linearity_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261222);
    for k in 0..40 {
        let levels = 2 + (random.next() * 6.0).floor() as usize;
        let start = [0.0, 1.0, 25.0, 1e6][(random.next() * 4.0).floor() as usize];
        let step = [0.5, 2.0, 10.0, 0.01][(random.next() * 4.0).floor() as usize];
        let decimals = [1, 2, 3, 4][(random.next() * 4.0).floor() as usize];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let (offset, slope, scatter) =
            (step * (random.next() - 0.5) * 0.2, (random.next() - 0.5) * 0.04, step * (0.005 + random.next() * 0.05));
        let mut rows: Vec<(f64, f64)> = Vec::new();
        for level in 0..levels {
            let truth = round(start + step * level as f64);
            let count = if k % 3 == 1 { 1 + (random.next() * 6.0).floor() as usize } else { 4 };
            for _ in 0..count {
                rows.push((truth, round(truth + offset + slope * (truth - start) + scatter * normal(&mut random))));
            }
        }
        if k % 4 == 2 {
            let mut keyed: Vec<(f64, (f64, f64))> = rows.iter().map(|&row| (random.next(), row)).collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
            rows = keyed.into_iter().map(|(_, row)| row).collect();
        }
        let variation = if k % 2 == 0 { json!(round(step * levels as f64 * (0.5 + random.next()))) } else { Value::Null };
        let label = format!("random linearity {k}");
        let (references, readings) = rows.iter().map(|&(r, v)| (Some(r), Some(v))).unzip();
        let method = if k % 5 == 3 { "sd" } else { "range" };
        if !linearity(referee, references, readings, variation, method, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn linearity_edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let references = [2.0, 2.0, 2.0, 4.0, 4.0, 4.0, 6.0, 6.0, 6.0];
    let readings = [2.02, 1.98, 2.01, 4.03, 4.05, 4.01, 6.06, 6.04, 6.07];
    let scaled = |factor: f64| -> Pairs {
        (references.iter().map(|&v| Some(v * factor)).collect(), readings.iter().map(|&v| Some(v * factor)).collect())
    };
    let shifted = |shift: f64| -> Pairs {
        (references.iter().map(|&v| Some(v + shift)).collect(), readings.iter().map(|&v| Some(v + shift)).collect())
    };
    let mut gaps = (some(&references), some(&readings));
    gaps.0[1] = None;
    gaps.1[4] = None;
    let cases: Vec<(&str, Pairs, Value)> = vec![
        ("two references", (some(&[1.0, 1.0, 1.0, 3.0, 3.0, 3.0]), some(&[1.01, 0.99, 1.02, 3.04, 3.02, 3.03])), json!(5)),
        ("exactly on a line", (some(&[1.0, 2.0, 3.0, 4.0]), some(&[1.5, 2.5, 3.5, 4.5])), Value::Null),
        ("no bias at all", (some(&references), some(&references)), json!(10)),
        ("missing cells", gaps, json!(8)),
        ("values near 1e150", scaled(1e150), json!(1e151)),
        ("values near 1e-150", scaled(1e-150), json!(1e-149)),
        ("values a billion off", shifted(1e9), json!(6)),
        ("negative references", (references.iter().map(|&v| Some(-v)).collect(), readings.iter().map(|&v| Some(-v)).collect()), json!(6)),
    ];
    for (label, (references, readings), variation) in cases {
        for method in ["range", "sd"] {
            if !linearity(referee, references.clone(), readings.clone(), variation.clone(), method, label)? {
                return Err(format!("{label} ({method}): both engines refused it"));
            }
        }
    }
    // References a subnormal apart: no slope in the data's units, so no test of it.
    let subnormal = (some(&[0.0, 0.0, 0.0, 5e-324]), some(&[0.0, 1e-300, 2e-300, 5e-324]));
    if !linearity(referee, subnormal.0, subnormal.1, Value::Null, "range", "references a subnormal apart")? {
        return Err("references a subnormal apart: both engines refused it".to_owned());
    }
    Ok(())
}

fn type1_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("gage-accuracy.json")?;
    for case in refs["type1"].as_array().ok_or("no type 1 cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let settings = json!({
            "reference": input["reference"],
            "tolerance": input["tolerance"],
            "percent": input["percent"],
            "multiplier": input["multiplier"],
            "resolution": input["resolution"],
        });
        if !type1(referee, floats(&input["values"]), settings, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn type1_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261223);
    for k in 0..40 {
        let n = [10, 25, 30, 50, 100][(random.next() * 5.0).floor() as usize];
        let reference = [1.0, 12.5, 25.002, 100.0, 1e6][(random.next() * 5.0).floor() as usize];
        let tolerance: f64 = [0.01, 0.04, 0.2, 2.0][(random.next() * 4.0).floor() as usize];
        let resolution = tolerance / [100.0, 200.0, 1000.0][(random.next() * 3.0).floor() as usize];
        let decimals = (-resolution.log10()).ceil() as i32;
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let (bias, scatter) = (tolerance * (random.next() - 0.5) * 0.1, tolerance * (0.002 + random.next() * 0.03));
        let values: Vec<Option<f64>> = (0..n).map(|_| Some(round(reference + bias + scatter * normal(&mut random)))).collect();
        let percent = [10.0, 15.0, 20.0][(random.next() * 3.0).floor() as usize];
        let multiplier = [4.0, 5.15, 6.0][(random.next() * 3.0).floor() as usize];
        let mut settings = json!({ "reference": reference, "percent": percent, "multiplier": multiplier });
        if k % 2 == 0 {
            settings["tolerance"] = json!(tolerance);
        } else {
            settings["lower"] = json!(round(reference - tolerance / 2.0));
            settings["upper"] = json!(round(reference + tolerance / 2.0));
        }
        if k % 3 != 0 {
            settings["resolution"] = json!(resolution);
        }
        let label = format!("random type 1 {k}");
        if !type1(referee, values, settings, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn type1_edges(referee: &mut Referee) -> Result<()> {
    let base = [10.02, 10.01, 10.03, 10.02, 10.0, 10.02, 10.01, 10.03, 10.02, 10.01, 10.02, 10.04];
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let settings = json!({ "reference": 10.0, "tolerance": 0.5, "percent": 20, "multiplier": 6 });
    let with = |reference: f64, tolerance: f64| json!({ "reference": reference, "tolerance": tolerance, "percent": 20, "multiplier": 6 });
    let mut gaps = some(&base);
    gaps[3] = None;
    gaps[7] = None;
    let cases: Vec<(&str, Vec<Option<f64>>, Value)> = vec![
        ("no scatter", some(&[5.0; 12]), with(5.0, 0.2)),
        ("no scatter, off target", some(&[5.01; 12]), with(5.0, 0.2)),
        (
            "limits",
            some(&base),
            json!({ "reference": 10.0, "lower": 9.75, "upper": 10.25, "percent": 20, "multiplier": 6, "resolution": 0.01 }),
        ),
        (
            "one limit's tolerance given",
            some(&base),
            json!({ "reference": 10.0, "lower": 9.75, "tolerance": 0.5, "percent": 20, "multiplier": 6 }),
        ),
        ("missing cells", gaps, settings.clone()),
        ("two readings", some(&[10.01, 10.02]), settings.clone()),
        ("values near 1e150", base.iter().map(|&v| Some(v * 1e150)).collect(), with(1e151, 5e149)),
        ("values near 1e-150", base.iter().map(|&v| Some(v * 1e-150)).collect(), with(1e-149, 5e-151)),
        ("values a billion off", base.iter().map(|&v| Some(v + 1e9)).collect(), with(1e9 + 10.0, 0.5)),
        ("negative values", base.iter().map(|&v| Some(-v)).collect(), with(-10.0, 0.5)),
    ];
    for (label, values, settings) in cases {
        if !type1(referee, values, settings, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}
