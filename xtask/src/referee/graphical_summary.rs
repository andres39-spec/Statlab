//! The graphical summary: the Show-code Python against the Rust engine, on the reference datasets
//! and on seeded random ones, at each confidence level (v1's
//! `graphicalSummary.differential.test.ts`).

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::descriptive::random_values;
use super::{Difference, Referee, Test, agree, differences, none, numbers, numeric, reference, shape_agree, sheet, symmetric, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("graphical summary: the reference datasets at 90, 95 and 99%", references),
    ("graphical summary: 100 seeded random worksheets", random_worksheets),
    ("graphical summary: large normal samples, recorded to 0.001", large_samples),
    ("graphical summary: symmetric data, whose skewness is about 0", symmetric_data),
    ("graphical summary: empty, single, constant and coarse columns", edges),
];

/// The Anderson-Darling A² of n values, and its p-value, from 1,000 values up agree to 10
/// significant digits rather than 12. A² = −n − S/n, where S/n is within A² of −n: at n = 3,000,
/// S/n is −3,000.7 for an A² of 0.7, so the differences of a few ulps between SciPy's log_ndtr and
/// Rust's (whose erfc is the libm crate's) in each of the n terms of S come out n/A² times larger in
/// A², and the p-value, exp(1.2937 − 5.709 A*² + …), multiplies them by up to 6 again.
fn conditioned(found: Vec<Difference>, python: &Value) -> Vec<Difference> {
    found
        .into_iter()
        .filter(|d| {
            let Some(rest) = d.path.strip_prefix("result.") else { return true };
            let Some(name) = rest.strip_suffix(".stats.A2").or_else(|| rest.strip_suffix(".stats.P")) else { return true };
            let n = python[name]["stats"]["N"].as_f64().unwrap_or(0.0);
            !(n >= 1000.0 && matches!((d.python.as_f64(), d.rust.as_f64()), (Some(p), Some(r)) if agree(p, r, 10)))
        })
        .collect()
}

fn compare(referee: &mut Referee, columns: Vec<Column>, confidence: f64, label: &str) -> Result<()> {
    let settings = json!({ "columns": (0..columns.len()).collect::<Vec<_>>(), "confidence": confidence });
    let (python, rust) = referee.both("stat.basic.graphical-summary", &sheet(columns), &settings)?;
    let python = python.map_err(|error| format!("{label}: the Python stopped: {error}"))?;
    let rust = rust.map_err(|error| format!("{label}: the Rust stopped: {error}"))?;
    let found = shape_agree(conditioned(differences(&python, &rust, 12), &python));
    none(&found, label)
}

fn reference_columns() -> Result<Vec<Column>> {
    let refs = reference("normality.json")?;
    Ok(refs["cases"].as_object().ok_or("no cases")?.iter().map(|(name, case)| numeric(name, values_of(&case["values"]))).collect())
}

fn references(referee: &mut Referee) -> Result<()> {
    for confidence in [0.9, 0.95, 0.99] {
        compare(referee, reference_columns()?, confidence, &format!("{confidence}"))?;
    }
    Ok(())
}

fn random_worksheets(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261209);
    for k in 0..100 {
        let count = 1 + (random.next() * 3.0).floor() as usize;
        let names = ["Length", "Width", "", "Length"];
        let columns: Vec<_> = (0..count)
            .map(|_| {
                let name = names[(random.next() * names.len() as f64).floor() as usize];
                numeric(name, random_values(&mut random))
            })
            .collect();
        let confidence = [0.8, 0.9, 0.95, 0.99, 0.999][(random.next() * 5.0).floor() as usize];
        compare(referee, columns, confidence, &format!("case {k}"))?;
    }
    Ok(())
}

fn large_samples(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(11);
    for n in [500, 1500, 3000, 10000] {
        let values: Vec<f64> = (0..n)
            .map(|_| {
                let normal = (-2.0 * (1.0 - random.next()).ln()).sqrt() * (2.0 * std::f64::consts::PI * random.next()).cos();
                ((25.0 + 0.02 * normal) * 1000.0).round() / 1000.0
            })
            .collect();
        let deviations: Vec<f64> = values.iter().map(|v| ((v - 25.0) * 1000.0).round() / 1000.0).collect();
        for confidence in [0.9, 0.95, 0.99] {
            compare(
                referee,
                vec![numbers("Diameter", &values), numbers("Deviation", &deviations)],
                confidence,
                &format!("n {n}, {confidence}"),
            )?;
        }
    }
    Ok(())
}

fn symmetric_data(referee: &mut Referee) -> Result<()> {
    let columns = symmetric().iter().enumerate().map(|(i, values)| numbers(&format!("S{i}"), values)).collect();
    compare(referee, columns, 0.95, "symmetric")
}

/// The columns at the edges that v1's tests of the graphs and the graphical summary share.
pub fn edge_columns() -> Vec<Column> {
    vec![
        numeric("A", vec![]),
        numeric("B", vec![None, None]),
        numbers("C", &[5.0]),
        numbers("D", &[3.0, 3.0, 3.0, 3.0]),
        numbers("E", &[0.03, 0.05, 0.04, 0.03]),
        numbers("F", &[-120.0, 0.0, 1e6, 7.0, 7.0, 7.0]),
        numbers("G", &[25.01, 25.02, 25.0, 24.99, 25.01]),
        numbers("H", &[1e-7, 2e-7, 1.5e-7]),
    ]
}

fn edges(referee: &mut Referee) -> Result<()> {
    compare(referee, edge_columns(), 0.95, "edges")
}
