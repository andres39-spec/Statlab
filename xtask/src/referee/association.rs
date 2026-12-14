//! Correlation, covariance, the outlier test and the goodness-of-fit test for Poisson: the Show-code
//! Python against the Rust engine on the reference cases, seeded random columns, and the edges where
//! a test has too few values or none.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::{Column, Value as Cell};

use super::descriptive::random_values;
use super::{Difference, Referee, Test, Verdict, none, numeric, reference, sheet, text, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("correlation, covariance, outliers and Poisson fit: the reference cases", references),
    ("correlation, covariance, outliers and Poisson fit: 80 seeded random worksheets, every option", random_columns),
    ("correlation, covariance, outliers and Poisson fit: no values, one, all the same, wide counts", edges),
];

/// The differences left once the goodness-of-fit test for Poisson is allowed what SciPy's
/// `poisson.pmf` loses. It works in logarithms, k·ln λ − ln k! − λ, so its value is off by about
/// 1e-16·k·ln λ of itself: 5e-9 for counts near 5,000,000, where the engine's saddle-point pmf gives
/// mpmath's 0.22229042512499805 and SciPy 0.22229042628434553. And a contribution (O − E)²/E with O
/// close to E loses the digits O − E cancels, so contributions are compared to 1e-12 of the
/// statistic's scale, 1, rather than of themselves. Only what the pmf feeds takes the slack: N,
/// the mean, λ, the degrees of freedom and the categories' counts stay exact.
fn scipy_slack(found: Vec<Difference>, slack: f64) -> Vec<Difference> {
    const FED: [&str; 5] = [".probability", ".expected", ".contribution", ".statistic", ".p"];
    found
        .into_iter()
        .filter(|difference| match (difference.python.as_f64(), difference.rust.as_f64()) {
            (Some(a), Some(b)) if FED.iter().any(|field| difference.path.ends_with(field)) => {
                let off = (a - b).abs();
                !(off <= slack * a.abs().max(b.abs()) || (difference.path.ends_with(".contribution") && off <= 1e-12 + slack * a.abs()))
            }
            _ => true,
        })
        .collect()
}

/// What SciPy's Poisson pmf can lose on these counts, from the largest count and the mean.
fn pmf_slack(columns: &[Column], historical: &Value) -> f64 {
    let counts = columns.first().map(|column| {
        column
            .values
            .iter()
            .filter_map(|cell| match cell {
                Some(Cell::Number(x)) => Some(*x),
                _ => None,
            })
            .collect::<Vec<_>>()
    });
    let counts = counts.unwrap_or_default();
    let largest = counts.iter().copied().fold(0.0f64, f64::max);
    let mean = historical.as_f64().unwrap_or_else(|| counts.iter().sum::<f64>() / counts.len().max(1) as f64);
    1e-12 + 4e-16 * largest * mean.max(std::f64::consts::E).ln()
}

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, id: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let slack = if id == "stat.basic.poisson-fit" { Some(pmf_slack(&columns, &settings["historical"])) } else { None };
    match referee.verdict(id, &sheet(columns), settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(
            &match slack {
                Some(slack) => scipy_slack(found, slack),
                None => found,
            },
            label,
        )
        .map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("association-tests.json")?;
    let datasets = &refs["datasets"];
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let command = case["command"].as_str().ok_or("no command")?;
        let input = &case["input"];
        let id = format!("stat.basic.{command}");
        if command == "poisson-fit" {
            let mut columns = vec![numeric("Counts", values_of(&input["values"]))];
            let frequencies = if input["frequencies"].is_null() {
                -1
            } else {
                columns.push(numeric("Frequencies", values_of(&input["frequencies"])));
                1
            };
            let settings = json!({ "column": 0, "frequencies": frequencies, "historical": input["historical"] });
            referee.agree(&id, &sheet(columns), &settings, label)?;
            continue;
        }
        let names = input["columns"].as_array().ok_or("no columns")?;
        // The same dataset twice is two columns, named apart.
        let columns: Vec<Column> = names
            .iter()
            .enumerate()
            .map(|(index, name)| {
                numeric(&format!("{} {index}", name.as_str().unwrap_or_default()), values_of(&datasets[name.as_str().unwrap_or_default()]))
            })
            .collect();
        let mut settings = json!({ "columns": (0..columns.len()).collect::<Vec<_>>() });
        match command {
            "correlation" => {
                settings["method"] = input["method"].clone();
                settings["level"] = input["level"].clone();
            }
            "outlier" => {
                settings["method"] = input["method"].clone();
                settings["alternative"] = input["alternative"].clone();
                settings["level"] = json!(0.95);
            }
            _ => {}
        }
        referee.agree(&id, &sheet(columns), &settings, label)?;
    }
    Ok(())
}

/// A column that follows `base` with noise, often rounded so that ranks tie, now and then missing.
fn related(random: &mut impl Random, name: &str, base: &[Option<f64>]) -> Column {
    let slope = (random.next() - 0.5) * 4.0;
    let noise = 10f64.powi((random.next() * 4.0).floor() as i32 - 2);
    let round = random.next() < 0.4;
    let values = base
        .iter()
        .map(|value| {
            if random.next() < 0.06 {
                return None;
            }
            let x = value.unwrap_or(random.next());
            let y = slope * x + noise * (random.next() - 0.5);
            Some(if round { (y * 2.0).round() / 2.0 } else { y })
        })
        .collect();
    numeric(name, values)
}

/// Seeded counts: Poisson-like around a mean, sometimes spread wider, now and then missing.
fn counts(random: &mut impl Random) -> Vec<Option<f64>> {
    let rows = 1 + (random.next() * 120.0).floor() as usize;
    let mean = [0.3, 1.5, 4.0, 12.0, 60.0][(random.next() * 5.0).floor() as usize];
    let wide = random.next() < 0.3;
    (0..rows)
        .map(|_| {
            if random.next() < 0.05 {
                return None;
            }
            // A sum of uniform draws, close enough to a Poisson's shape for a test of fit.
            let draws: f64 = (0..4).map(|_| random.next()).sum::<f64>() / 2.0;
            let spread = if wide { 3.0 } else { 1.0 };
            Some((mean * draws * spread).floor().max(0.0))
        })
        .collect()
}

fn random_columns(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261215);
    let mut compared = 0;
    for k in 0..80 {
        let label = format!("case {k}");
        match k % 4 {
            0 | 1 => {
                let base = random_values(&mut random);
                let width = 2 + (random.next() * 3.0).floor() as usize;
                let mut columns = vec![numeric("X", base.clone())];
                for index in 1..width {
                    columns.push(if random.next() < 0.7 {
                        related(&mut random, &format!("Y{index}"), &base)
                    } else {
                        numeric(&format!("Y{index}"), random_values(&mut random))
                    });
                }
                let all: Vec<usize> = (0..columns.len()).collect();
                if k % 4 == 0 {
                    let method = if (k / 4) % 2 == 0 { "pearson" } else { "spearman" };
                    let level = [0.9, 0.95, 0.99, 0.5][(k / 8) % 4];
                    let settings = json!({ "columns": all, "method": method, "level": level });
                    compared +=
                        usize::from(same(referee, "stat.basic.correlation", columns, &settings, &format!("{label}, {method}, {level}"))?);
                } else {
                    compared += usize::from(same(referee, "stat.basic.covariance", columns, &json!({ "columns": all }), &label)?);
                }
            }
            2 => {
                let mut values = random_values(&mut random);
                // Now and then a planted outlier at either end.
                if values.len() > 3 && random.next() < 0.5 {
                    let spread = values.iter().flatten().fold(0.0f64, |most, v| most.max(v.abs())).max(1.0);
                    let at = (random.next() * values.len() as f64).floor() as usize;
                    values[at] = Some(if random.next() < 0.5 { 8.0 * spread } else { -8.0 * spread });
                }
                let alternative = ["either", "smallest", "largest"][(k / 4) % 3];
                let level = [0.95, 0.9, 0.99][(k / 12) % 3];
                let columns = vec![numeric("A", values), numeric("B", random_values(&mut random))];
                // Grubbs' test or one of Dixon's six ratios.
                let method = OUTLIER_METHODS[(random.next() * OUTLIER_METHODS.len() as f64).floor() as usize];
                let settings = json!({ "columns": [0, 1], "method": method, "alternative": alternative, "level": level });
                compared +=
                    usize::from(same(referee, "stat.basic.outlier", columns, &settings, &format!("{label}, {method}, {alternative}"))?);
            }
            _ => {
                let values = counts(&mut random);
                let mut columns = vec![numeric("Counts", values.clone())];
                let frequencies = if random.next() < 0.3 {
                    columns.push(numeric("Frequencies", values.iter().map(|_| Some((random.next() * 20.0).floor())).collect()));
                    1
                } else {
                    -1
                };
                let historical = if random.next() < 0.3 { json!(0.2 + random.next() * 30.0) } else { Value::Null };
                let settings = json!({ "column": 0, "frequencies": frequencies, "historical": historical });
                compared += usize::from(same(referee, "stat.basic.poisson-fit", columns, &settings, &label)?);
            }
        }
    }
    // Most seeded worksheets have enough values for every test.
    if compared < 50 {
        return Err(format!("only {compared} of 80 runs gave results"));
    }
    Ok(())
}

/// Grubbs' test and Dixon's six ratios.
const OUTLIER_METHODS: [&str; 7] = ["grubbs", "r10", "r11", "r12", "r20", "r21", "r22"];

/// A column's values, a missing value as None.
type Values<'a> = &'a [Option<f64>];

fn edges(referee: &mut Referee) -> Result<()> {
    let pairs: [(Values, Values); 7] = [
        (&[], &[]),
        (&[None, None], &[Some(1.0)]),
        (&[Some(3.0)], &[Some(4.0), Some(5.0)]),
        (&[Some(1.0), Some(2.0)], &[Some(4.0), Some(5.0)]),
        (&[Some(1.0), Some(2.0), Some(3.0)], &[Some(2.0), Some(4.0), Some(6.0)]),
        (&[Some(1.0); 4], &[Some(0.0), Some(1.0), Some(2.0), Some(3.0)]),
        (&[Some(1.0), None, Some(0.0), Some(1.0), Some(5.0)], &[Some(0.0), Some(1.0), None, Some(1.0), Some(0.0)]),
    ];
    for (a, b) in pairs {
        let label = format!("{a:?} and {b:?}");
        let columns = || vec![numeric("A", a.to_vec()), numeric("B", b.to_vec())];
        for method in ["pearson", "spearman"] {
            let settings = json!({ "columns": [0, 1], "method": method, "level": 0.95 });
            same(referee, "stat.basic.correlation", columns(), &settings, &format!("{label}, {method}"))?;
        }
        same(referee, "stat.basic.covariance", columns(), &json!({ "columns": [0, 1] }), &label)?;
        for method in OUTLIER_METHODS {
            for alternative in ["either", "smallest", "largest"] {
                let settings = json!({ "columns": [0, 1], "method": method, "alternative": alternative, "level": 0.95 });
                same(referee, "stat.basic.outlier", columns(), &settings, &format!("{label}, {method}, {alternative}"))?;
            }
        }
    }
    // Dixon's ratios where the range passes the largest double.
    let huge = || {
        vec![
            numeric("A", vec![Some(1e308), Some(-1e308), Some(0.0), Some(1.7e308)]),
            numeric("B", vec![Some(-1.7e308), Some(1e308), Some(5.0), Some(-1e308), Some(1.5e308)]),
        ]
    };
    for method in ["r10", "r11", "r20"] {
        for alternative in ["either", "smallest", "largest"] {
            let settings = json!({ "columns": [0, 1], "method": method, "alternative": alternative, "level": 0.95 });
            same(referee, "stat.basic.outlier", huge(), &settings, &format!("values near ±1.7e308, {method}, {alternative}"))?;
        }
    }
    // Counts the test cannot take, and counts it can only just.
    let count_cases: [(&str, Values, Option<Values>, Value); 9] = [
        ("no counts", &[], None, Value::Null),
        ("one count", &[Some(3.0)], None, Value::Null),
        ("all 0", &[Some(0.0), Some(0.0)], None, Value::Null),
        ("all 0 with a historical mean", &[Some(0.0), Some(0.0)], None, json!(1.5)),
        ("a negative count", &[Some(1.0), Some(-1.0)], None, Value::Null),
        ("a fraction", &[Some(1.0), Some(1.5)], None, Value::Null),
        ("a negative frequency", &[Some(1.0), Some(2.0)], Some(&[Some(2.0), Some(-1.0)]), Value::Null),
        ("frequencies all 0", &[Some(1.0), Some(2.0)], Some(&[Some(0.0), Some(0.0)]), Value::Null),
        (
            "counts spread over millions",
            &[Some(0.0), Some(5_000_000.0), Some(10_000_000.0)],
            Some(&[Some(3.0), Some(3.0), Some(3.0)]),
            Value::Null,
        ),
    ];
    for (label, values, frequencies, historical) in count_cases {
        let mut columns = vec![numeric("Counts", values.to_vec())];
        let column = match frequencies {
            Some(frequencies) => {
                columns.push(numeric("Frequencies", frequencies.to_vec()));
                1
            }
            None => -1,
        };
        let settings = json!({ "column": 0, "frequencies": column, "historical": historical });
        same(referee, "stat.basic.poisson-fit", columns, &settings, label)?;
    }
    // A text column is no column of numbers for any of them.
    let words = text("Words", ["a", "b", "c"].iter().map(|word| Some((*word).to_owned())).collect());
    let numbers = numeric("Numbers", vec![Some(1.0), Some(2.0), Some(4.0)]);
    same(referee, "stat.basic.covariance", vec![words, numbers], &json!({ "columns": [0, 1] }), "text and numbers")?;
    Ok(())
}
