//! Analysis of means: the Show-code Python against the Rust engine on Montgomery's etch rates,
//! seeded random worksheets (one factor, balanced or not; two factors; binomial and Poisson
//! counts) and the edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Referee, Test, Verdict, none, numeric, sheet, texts};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("analysis of means: Montgomery's etch rates at three levels", etch_rates),
    ("analysis of means: 24 seeded random worksheets, every kind of data", random_worksheets),
    ("analysis of means: no spread, counts of 0, a level of one value", edges),
];

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    match referee.verdict("stat.anova.means", &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

fn normal(factor2: i64, alpha: f64) -> Value {
    json!({ "column": 0, "distribution": "normal", "factor": 1, "factor2": factor2, "size": null, "alpha": alpha })
}

/// Montgomery, Design and Analysis of Experiments, 8th ed., Example 3.1: etch rates at four powers.
fn etch_rates(referee: &mut Referee) -> Result<()> {
    let rates = [575, 542, 530, 539, 570, 565, 593, 590, 579, 610, 600, 651, 610, 637, 629, 725, 700, 715, 685, 710];
    let response = numeric("Etch rate", rates.iter().map(|&v| Some(f64::from(v))).collect());
    let power = numeric("Power", (0..20).map(|i| Some(f64::from(160 + 20 * (i / 5)))).collect());
    for alpha in [0.05, 0.01, 0.001] {
        if !same(referee, vec![response.clone(), power.clone()], &normal(-1, alpha), &format!("etch rates at α = {alpha}"))? {
            return Err("the etch rates were refused".into());
        }
    }
    Ok(())
}

fn draw(random: &mut impl Random) -> f64 {
    (0..3).map(|_| random.next()).sum::<f64>() - 1.5
}

fn random_worksheets(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261215);
    let mut compared = 0;
    for case in 0..24 {
        let alpha = [0.05, 0.01, 0.1, 0.001][case % 4];
        let label = format!("case {case}, α = {alpha}");
        let (columns, settings) = match case % 6 {
            // One factor, balanced (case % 6 = 0, 1) or not (2).
            0..=2 => {
                let k = 2 + (random.next() * 7.0).floor() as usize;
                let n = 2 + (random.next() * 5.0).floor() as usize;
                let mut rows = Vec::new();
                for level in 0..k {
                    let size = if case % 6 == 2 { 1 + (random.next() * 7.0).floor() as usize } else { n };
                    let shift = if random.next() < 0.3 { 2.0 } else { 0.0 };
                    for _ in 0..size {
                        rows.push((format!("M{}", level + 1), Some(10.0 + shift + draw(&mut random))));
                    }
                }
                let response = numeric("Diameter", rows.iter().map(|row| row.1).collect());
                let names: Vec<Option<&str>> = rows.iter().map(|row| Some(row.0.as_str())).collect();
                (vec![response, texts("Machine", &names)], normal(-1, alpha))
            }
            // Two factors, balanced.
            3 => {
                let (a, b, n) = (
                    2 + (random.next() * 3.0).floor() as usize,
                    2 + (random.next() * 3.0).floor() as usize,
                    2 + (random.next() * 3.0).floor() as usize,
                );
                let mut values = Vec::new();
                let (mut first, mut second) = (Vec::new(), Vec::new());
                for i in 0..a {
                    for j in 0..b {
                        let effect = if i == 0 && j == 1 { 1.5 } else { 0.0 };
                        for _ in 0..n {
                            values.push(Some(50.0 + i as f64 * 0.5 + effect + draw(&mut random)));
                            first.push(Some((i + 1) as f64));
                            second.push(Some((j + 1) as f64 * 10.0));
                        }
                    }
                }
                (vec![numeric("Yield", values), numeric("Shift", first), numeric("Temperature", second)], normal(2, alpha))
            }
            // Binomial counts out of 200.
            4 => {
                let k = 3 + (random.next() * 15.0).floor() as usize;
                let counts = (0..k).map(|_| Some((random.next() * 25.0).floor())).collect();
                let settings = json!({ "column": 0, "distribution": "binomial", "factor": -1, "factor2": -1, "size": 200, "alpha": alpha });
                (vec![numeric("Defectives", counts)], settings)
            }
            // Poisson counts.
            _ => {
                let k = 3 + (random.next() * 15.0).floor() as usize;
                let counts = (0..k).map(|_| if random.next() < 0.05 { None } else { Some((random.next() * 20.0).floor()) }).collect();
                let settings = json!({ "column": 0, "distribution": "poisson", "factor": -1, "factor2": -1, "size": null, "alpha": alpha });
                (vec![numeric("Flaws", counts)], settings)
            }
        };
        compared += usize::from(same(referee, columns, &settings, &label)?);
    }
    if compared < 24 {
        return Err(format!("only {compared} of 24 runs gave results"));
    }
    Ok(())
}

/// A label, the response's values and the sizes of the factor's levels.
type Case = (&'static str, Vec<Option<f64>>, Vec<usize>);

fn edges(referee: &mut Referee) -> Result<()> {
    let level = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let factor = |sizes: &[usize]| numeric("F", sizes.iter().enumerate().flat_map(|(i, &n)| vec![Some(i as f64); n]).collect());
    let cases: [Case; 6] = [
        ("a level of one value", level(&[1.0, 2.0, 1.5, 3.0, 2.0, 2.5]), vec![3, 1, 2]),
        ("no spread within the levels", level(&[5.0, 5.0, 6.0, 6.0, 5.0, 5.0]), vec![2, 2, 2]),
        ("one value per level", level(&[1.0, 2.0, 3.0]), vec![1, 1, 1]),
        ("two levels of different sizes", level(&[1.0, 2.0, 3.0, 2.5, 3.5, 4.5, 4.0]), vec![3, 4]),
        // Values whose squares overflow or fall into the subnormals, worked in units of a power of two.
        ("values near 1e160", level(&[1.2e160, 3.4e160, 2.2e160, 5.1e160, 4.0e160, 2.7e160, 3.3e160]), vec![3, 2, 2]),
        ("values near 1e-170", level(&[1.2e-170, 3.4e-170, 2.2e-170, 5.1e-170, 4.0e-170, 2.7e-170, 3.3e-170]), vec![3, 2, 2]),
    ];
    for (label, values, sizes) in cases {
        same(referee, vec![numeric("Y", values), factor(&sizes)], &normal(-1, 0.05), label)?;
    }
    let attribute = |distribution: &str, size: Value| json!({ "column": 0, "distribution": distribution, "factor": -1, "factor2": -1, "size": size, "alpha": 0.05 });
    same(referee, vec![numeric("C", level(&[0.0, 0.0, 0.0]))], &attribute("poisson", Value::Null), "Poisson counts of 0")?;
    same(referee, vec![numeric("C", level(&[0.0, 1.0, 1.0, 0.0]))], &attribute("binomial", json!(1)), "binomial samples of 1")?;
    same(referee, vec![numeric("C", level(&[1.0, 2.5]))], &attribute("poisson", Value::Null), "a count that is not whole")?;
    Ok(())
}
