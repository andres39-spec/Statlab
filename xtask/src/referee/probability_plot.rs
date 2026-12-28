//! Graph › Probability plot: the Show-code Python against the Rust engine, on the reference
//! datasets with every distribution and several confidence levels, on seeded random worksheets,
//! and on edge cases, agreeing to 12 significant digits (v1's
//! `probabilityPlot.differential.test.ts`).

use serde_json::{Value, json};
use statlab_core::random::{Random, SeededRandom, create_random};
use statlab_data::worksheet::{Column, Worksheet};

use super::descriptive::random_values;
use super::{Difference, Referee, Test, Verdict, none, numbers, numeric, reference, sheet, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("probability plot: the reference datasets, with every distribution and level", references),
    ("probability plot: 100 seeded random worksheets, with every distribution", random_worksheets),
    ("probability plot: two values, ties, a value far out, huge and tiny scales", edges),
    ("probability plot: the last data of a repeated name, at the first one's place", repeated_names),
];

const DISTRIBUTIONS: [&str; 4] = ["normal", "lognormal", "exponential", "weibull"];

/// The normal fit's percentiles and their limits, m + s·z_p ∓ z·se, agree within 1e-12 of the
/// terms they add rather than of what is left: where those cancel (a mean near −s·z_p, or a lower
/// limit near 0), a last-bit difference between SciPy's `norm.ppf` and Python's
/// `NormalDist().inv_cdf` (within a few ulps of each other, statlab-core's scipy.rs) leaves the two
/// a few ulps of m and s apart, as large a share of the result as you like. |z_p| <= 4.5 and
/// z·se <= 3.3·s·√(5.6) below 8s, so the terms are below |m| + 10s. The lognormal and Weibull fits
/// take exp of the same sums, which turns an error of a few ulps of their log-scale terms into the
/// same relative error, inside 12 digits.
fn cancelled(found: Vec<Difference>, python: &Value) -> Vec<Difference> {
    found
        .into_iter()
        .filter(|d| {
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            let Some(column) = d.path.strip_prefix("result.").and_then(|rest| {
                ["line.fit[", "line.lower[", "line.upper[", "percentiles["]
                    .iter()
                    .find_map(|part| rest.find(&format!(".{part}")).map(|at| &rest[..at]))
                    .filter(|_| !d.path.ends_with("][0]"))
            }) else {
                return true;
            };
            let params = python[column]["params"].as_array();
            let Some([m, sd]) =
                params.map(|params| params.iter().filter_map(Value::as_f64).collect::<Vec<_>>()).and_then(|p| <[f64; 2]>::try_from(p).ok())
            else {
                return true;
            };
            !super::within(a, b, 1e-12 * (m.abs() + 10.0 * sd))
        })
        .collect()
}

/// The two engines agree (and neither refused).
fn agree(referee: &mut Referee, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    let (python, rust) = referee.both("graph.probability", worksheet, settings)?;
    let verdict = match (python, rust) {
        (Err(_), Err(_)) => Verdict::BothRefused,
        (Err(error), Ok(_)) => return Err(format!("{label}: the Python stopped: {error}")),
        (Ok(_), Err(error)) => return Err(format!("{label}: the Rust stopped: {error}")),
        (Ok(python), Ok(rust)) => {
            let found = super::differences(&python, &rust, 12);
            Verdict::Differ(if settings["distribution"] == "normal" { cancelled(found, &python) } else { found })
        }
    };
    match verdict {
        Verdict::Differ(found) => none(&found, label),
        Verdict::BothRefused => Err(format!("{label}: both refused")),
    }
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("probability-plot.json")?;
    let mut seen = Vec::new();
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let name = case["name"].as_str().unwrap_or_default();
        if seen.contains(&name) {
            continue;
        }
        seen.push(name);
        let worksheet = sheet(vec![numeric(name, values_of(&case["data"]))]);
        for distribution in DISTRIBUTIONS {
            for level in [json!(95), json!(90), json!(99.9), Value::Null] {
                let settings = json!({ "columns": [0], "distribution": distribution, "level": level });
                agree(referee, &worksheet, &settings, &format!("{name}, {distribution}, {level}"))?;
            }
        }
    }
    Ok(())
}

fn pick<T: Clone>(random: &mut SeededRandom, items: &[T]) -> T {
    items[(random.next() * items.len() as f64).floor() as usize].clone()
}

fn random_worksheets(referee: &mut Referee) -> Result<()> {
    let seed = std::env::var("SEED").ok().and_then(|seed| seed.parse().ok()).unwrap_or(20261210);
    let mut random = create_random(seed);
    for k in 0..100 {
        let count = 1 + (random.next() * 3.0).floor() as usize;
        let mut columns: Vec<Column> = Vec::new();
        for j in 0..count {
            let values = if random.next() < 0.4 {
                random_values(&mut random)
            } else {
                // Positive data: Weibull with shapes from 0.3 to 20 and scales from 1e-6 to 1e6, now
                // and then rounded to 3 significant digits.
                let n = pick(&mut random, &[2, 3, 5, 10, 23, 60, 200]);
                let shape = 0.3 * 66f64.powf(random.next());
                let scale = 10f64.powf(12.0 * random.next() - 6.0);
                let round = random.next() < 0.3;
                (0..n)
                    .map(|_| {
                        if random.next() < 0.05 {
                            return None;
                        }
                        let x = scale * (-(1.0 - random.next()).ln()).powf(1.0 / shape);
                        Some(if round { format!("{x:.2e}").parse().unwrap_or(x) } else { x })
                    })
                    .collect()
            };
            let name = pick(&mut random, &["Life", "Strength", "Life", ""]);
            let name = if name.is_empty() { format!("C{}", j + 1) } else { name.to_owned() };
            columns.push(numeric(&name, values));
        }
        let distribution = DISTRIBUTIONS[k % 4];
        let level = pick(&mut random, &[json!(95), json!(90), json!(99), Value::Null]);
        let settings = json!({ "columns": (0..count).collect::<Vec<_>>(), "distribution": distribution, "level": level });
        // Columns with too few values, or values not above 0, get a problem, not an error.
        agree(referee, &sheet(columns), &settings, &format!("case {k}: {distribution}"))?;
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let n = |v: f64| Some(v);
    let edges: Vec<(&str, Vec<Option<f64>>)> = vec![
        ("two", vec![n(1.0), n(2.0)]),
        ("three", vec![n(1.0), n(2.0), n(2.0)]),
        ("ties", [5.0, 5.0, 5.0, 5.0, 6.0].map(n).to_vec()),
        ("outlier", [1.0, 1.1, 0.9, 1.05, 0.95, 1e6].map(n).to_vec()),
        ("tiny", [1e-300, 2e-300, 5e-300, 3e-300].map(n).to_vec()),
        ("huge", [1e300, 2e300, 5e300, 3e300].map(n).to_vec()),
        ("empty", vec![]),
        ("missing", vec![None, None, n(3.0)]),
        ("zero", [0.0, 1.0, 2.0, 3.0].map(n).to_vec()),
        ("negative", [-1.0, -2.0, -3.0, 4.0].map(n).to_vec()),
    ];
    for (name, values) in edges {
        let worksheet = sheet(vec![numeric("X", values)]);
        for distribution in DISTRIBUTIONS {
            let settings = json!({ "columns": [0], "distribution": distribution, "level": 95 });
            let label = format!("{name}, {distribution}");
            // The normal's and exponential's squares overflow or underflow at 1e±300: both refuse.
            if matches!(name, "tiny" | "huge") && matches!(distribution, "normal" | "exponential") {
                let (python, rust) = referee.both("graph.probability", &worksheet, &settings)?;
                if python.is_ok() || rust.is_ok() {
                    return Err(format!("{label}: not both refused"));
                }
                continue;
            }
            agree(referee, &worksheet, &settings, &label)?;
        }
    }
    Ok(())
}

fn repeated_names(referee: &mut Referee) -> Result<()> {
    let worksheet = sheet(vec![numbers("A", &[1.0, 2.0, 3.0]), numbers("B", &[4.0, 5.0, 9.0]), numbers("A", &[5.0, 7.0, 6.0, 8.0])]);
    agree(referee, &worksheet, &json!({ "columns": [0, 1, 2], "distribution": "weibull", "level": 95 }), "repeated")
}
