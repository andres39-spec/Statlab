//! Descriptive statistics: the Show-code Python against the Rust engine, on NIST's reference
//! datasets and on seeded random ones (v1's `descriptive.differential.test.ts`).

use serde_json::json;
use statlab_core::random::{Random, create_random};

use super::{Referee, Test, check, nist_univariate, numbers, numeric, sheet};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("descriptive: NIST's univariate datasets", nist),
    ("descriptive: 100 seeded random worksheets", random_worksheets),
    ("descriptive: empty columns, one value, values all the same", edges),
];

const ID: &str = "stat.basic.descriptive";

/// A column of random values: of one magnitude or spread over many, with ties, missing values
/// (some at the end, counted as N*), a large offset that the second pass of the mean must
/// correct, or none at all.
pub fn random_values(random: &mut impl Random) -> Vec<Option<f64>> {
    let sizes = [0, 1, 2, 3, 4, 5, 7, 8, 9, 16, 50, 129, 300];
    let n = sizes[(random.next() * 13.0).floor() as usize];
    let kind = (random.next() * 5.0).floor() as u32;
    let offset = if random.next() < 0.2 { 10f64.powi((random.next() * 9.0).floor() as i32) } else { 0.0 };
    (0..n)
        .map(|_| {
            if random.next() < 0.08 {
                return None;
            }
            Some(match kind {
                0 => (random.next() * 6.0).floor(),
                1 => (random.next() - 0.5) * 10f64.powi((random.next() * 24.0).floor() as i32 - 12),
                2 => offset + (random.next() * 1000.0).round() / 100.0,
                3 => -random.next() * 1e6,
                _ => offset + random.next(),
            })
        })
        .collect()
}

fn nist(referee: &mut Referee) -> Result<()> {
    let datasets = nist_univariate()?;
    check(datasets.len() == 9, || format!("{} datasets, not 9", datasets.len()))?;
    let columns: Vec<_> = datasets.iter().map(|(name, values)| numbers(name, values)).collect();
    let settings = json!({ "columns": (0..columns.len()).collect::<Vec<_>>() });
    referee.agree(ID, &sheet(columns), &settings, "NIST")?;
    Ok(())
}

fn random_worksheets(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261207);
    for k in 0..100 {
        let count = 1 + (random.next() * 4.0).floor() as usize;
        // Unnamed columns and repeated names too, which the Python dict keeps once.
        let names = ["Length", "Width", "", "Length", "Diámetro"];
        let columns: Vec<_> = (0..count)
            .map(|_| {
                let name = names[(random.next() * names.len() as f64).floor() as usize];
                numeric(name, random_values(&mut random))
            })
            .collect();
        let settings = json!({ "columns": (0..count).collect::<Vec<_>>() });
        referee.agree(ID, &sheet(columns), &settings, &format!("case {k}"))?;
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let columns = vec![
        numeric("A", vec![]),
        numeric("B", vec![None, None]),
        numbers("C", &[3.25]),
        numbers("D", &[0.1, 0.1, 0.1, 0.1]),
        numbers("E", &[-0.0, 0.0, 1e-320, -1e308, 1e308]),
    ];
    referee.agree(ID, &sheet(columns), &json!({ "columns": [0, 1, 2, 3, 4] }), "edges")?;
    Ok(())
}
