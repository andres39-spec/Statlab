//! The normality test: the Show-code Python against the Rust engine, by each of the three tests,
//! on the reference datasets and on seeded random ones (v1's `normality.differential.test.ts`).

use serde_json::json;
use statlab_core::random::{Random, create_random};

use super::descriptive::random_values;
use super::{Referee, Test, Verdict, numeric, reference, sheet, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("normality: the reference datasets", references),
    ("normality: 100 seeded random columns", random_columns),
    ("normality: samples from a normal, near every p-value bound", normal_samples),
    ("normality: no values, too few, ties, values all the same", edges),
];

const TESTS_BY: [&str; 3] = ["ad", "rj", "ks"];

fn agree(referee: &mut Referee, values: Vec<Option<f64>>, label: &str) -> Result<()> {
    let worksheet = sheet(vec![numeric("X", values)]);
    for test in TESTS_BY {
        referee.agree("stat.basic.normality", &worksheet, &json!({ "column": 0, "test": test }), &format!("{label}, {test}"))?;
    }
    Ok(())
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("normality.json")?;
    for (name, case) in refs["cases"].as_object().ok_or("no cases")? {
        agree(referee, values_of(&case["values"]), name)?;
    }
    Ok(())
}

fn random_columns(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261208);
    for k in 0..100 {
        let values = random_values(&mut random);
        agree(referee, values, &format!("case {k}"))?;
    }
    Ok(())
}

fn normal_samples(referee: &mut Referee) -> Result<()> {
    // Normal samples give p-values across the interpolated range, not only the bounds.
    let mut random = create_random(7);
    for n in [3, 4, 6, 10, 25, 49, 50, 51, 200, 1000] {
        for _ in 0..5 {
            let values = (0..n)
                .map(|_| {
                    let normal = (-2.0 * (1.0 - random.next()).ln()).sqrt() * (2.0 * std::f64::consts::PI * random.next()).cos();
                    Some(10.0 + 0.1 * normal)
                })
                .collect();
            agree(referee, values, &format!("n {n}"))?;
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let columns: [&[Option<f64>]; 7] = [
        &[],
        &[None],
        &[Some(1.0), Some(2.0)],
        &[Some(4.0); 4],
        &[Some(1.0), Some(1.0), Some(2.0), Some(2.0), Some(2.0), Some(3.0)],
        &[Some(0.0), Some(0.0), Some(0.0), Some(1e-140)],
        &[Some(-1e6), Some(1.0), Some(2.0), Some(3.0), Some(1e6)],
    ];
    for values in columns {
        agree(referee, values.to_vec(), &format!("{values:?}"))?;
    }
    // Values whose squares overflow or underflow: both refuse them.
    for values in [vec![Some(0.0), Some(0.0), Some(0.0), Some(1e-300)], vec![Some(1e300), Some(2e300), Some(-1e300)]] {
        let worksheet = sheet(vec![numeric("X", values.clone())]);
        for test in TESTS_BY {
            let verdict = referee.verdict("stat.basic.normality", &worksheet, &json!({ "column": 0, "test": test }))?;
            if !matches!(verdict, Verdict::BothRefused) {
                return Err(format!("{values:?}, {test}: not both refused"));
            }
        }
    }
    Ok(())
}
