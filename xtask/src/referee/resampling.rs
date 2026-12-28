//! Stat › Resampling: the 1-sample bootstrap, the 2-sample bootstrap and the randomization test.
//! The Show-code Python (NumPy's default generator, seeded) against the Rust engine, which draws
//! the same resamples, on the reference cases, seeded random worksheets (every statistic,
//! interval and level, missing values, ties, every split and shuffles) and the edges: one value,
//! values near 1e-200 and 1e200, the largest seed, too few resamples for an interval, and settings
//! both refuse.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Referee, Test, Verdict, none, numeric, reference, sheet, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("resampling: the reference cases", references),
    ("resampling: 40 seeded random worksheets", random_worksheets),
    ("resampling: edges and refusals", edges),
];

const ONE: &str = "stat.resampling.bootstrap-one";
const TWO: &str = "stat.resampling.bootstrap-two";
const SHUFFLE: &str = "stat.resampling.randomization";

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

/// A reference case's samples as columns and its input as the command's settings.
fn case_settings(command: &str, input: &Value) -> Result<(Vec<Column>, Value)> {
    let mut settings = input.clone();
    let object = settings.as_object_mut().ok_or("no input")?;
    let columns = if command == ONE {
        let samples = input["samples"].as_array().ok_or("no samples")?;
        object.remove("samples");
        object.insert("columns".to_owned(), json!((0..samples.len()).collect::<Vec<_>>()));
        samples.iter().enumerate().map(|(i, values)| numeric(&format!("C{}", i + 1), values_of(values))).collect()
    } else {
        object.remove("first");
        object.remove("second");
        object.insert("first".to_owned(), json!(0));
        object.insert("second".to_owned(), json!(1));
        vec![numeric("First", values_of(&input["first"])), numeric("Second", values_of(&input["second"]))]
    };
    Ok((columns, settings))
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("resampling.json")?;
    let mut ran = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let command = case["command"].as_str().unwrap_or_default();
        let (columns, settings) = case_settings(command, &case["input"])?;
        // A case the builder cannot express (no columns) is left to the engine's own tests.
        if command == ONE && settings["columns"].as_array().is_some_and(Vec::is_empty) {
            continue;
        }
        let both = same(referee, command, columns, &settings, label)?;
        if both == case.get("error").is_some() {
            return Err(format!("{label}: expected {}", if both { "a refusal" } else { "a result" }));
        }
        ran += 1;
    }
    if ran < 50 {
        return Err(format!("only {ran} reference cases ran"));
    }
    Ok(())
}

/// Values with one or two decimals, about `center`, some of them missing.
fn values(random: &mut impl Random, n: usize, center: f64, spread: f64, missing: bool) -> Vec<Option<f64>> {
    (0..n)
        .map(|_| {
            if missing && random.next() < 0.08 {
                None
            } else {
                let x = center + spread * (random.next() + random.next() + random.next() - 1.5);
                Some((x * 10.0).round() / 10.0)
            }
        })
        .collect()
}

fn pick<'a, T>(random: &mut impl Random, items: &'a [T]) -> &'a T {
    &items[((random.next() * items.len() as f64) as usize).min(items.len() - 1)]
}

fn random_worksheets(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261216);
    for i in 0..16 {
        let statistic = ["mean", "median", "stdev", "variance", "sum", "minimum", "maximum"][i % 7];
        let interval = *pick(&mut random, &["two-sided", "lower", "upper"]);
        let level = *pick(&mut random, &[0.8, 0.9, 0.95, 0.99]);
        let n = 3 + (random.next() * 40.0) as usize;
        let m = 5 + (random.next() * 20.0) as usize;
        let columns = vec![numeric("A", values(&mut random, n, 20.0, 6.0, true)), numeric("B", values(&mut random, m, -3.0, 2.0, true))];
        let settings = json!({
            "columns": [0, 1], "statistic": statistic, "resamples": 300.0 + (random.next() * 3000.0).round(),
            "seed": (random.next() * 1e6).round(), "interval": interval, "level": level,
        });
        let label = format!("random {i}: 1-sample bootstrap {settings}");
        if !same(referee, ONE, columns, &settings, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    for i in 0..12 {
        let statistic = if i % 2 == 0 { "mean" } else { "median" };
        let interval = *pick(&mut random, &["two-sided", "lower", "upper"]);
        let level = *pick(&mut random, &[0.9, 0.95, 0.99]);
        let (n1, n2) = (4 + (random.next() * 30.0) as usize, 4 + (random.next() * 30.0) as usize);
        let columns =
            vec![numeric("Old", values(&mut random, n1, 40.0, 15.0, true)), numeric("New", values(&mut random, n2, 35.0, 10.0, true))];
        let settings = json!({
            "first": 0, "second": 1, "statistic": statistic, "resamples": 500.0 + (random.next() * 4000.0).round(),
            "seed": (random.next() * 1e9).round(), "interval": interval, "level": level,
        });
        let label = format!("random {i}: 2-sample bootstrap {settings}");
        if !same(referee, TWO, columns, &settings, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    for i in 0..12 {
        let statistic = if i % 2 == 0 { "mean" } else { "median" };
        let alternative = *pick(&mut random, &["not-equal", "greater", "less"]);
        // Small samples count every split; larger ones, or "sampled", draw shuffles.
        let (n1, n2) = if i < 6 { (3 + i, 4 + i / 2) } else { (12 + i, 10 + i) };
        let method = if i % 3 == 2 { "sampled" } else { "auto" };
        let columns = vec![numeric("A", values(&mut random, n1, 12.0, 4.0, false)), numeric("B", values(&mut random, n2, 11.0, 4.0, true))];
        let settings = json!({
            "first": 0, "second": 1, "statistic": statistic, "alternative": alternative, "method": method,
            "resamples": 400.0 + (random.next() * 1500.0).round(), "seed": (random.next() * 1e6).round(),
        });
        let label = format!("random {i}: randomization test {settings}");
        if !same(referee, SHUFFLE, columns, &settings, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let one = |values: Vec<Option<f64>>, statistic: &str, resamples: f64, seed: f64| {
        (
            vec![numeric("C1", values)],
            json!({ "columns": [0], "statistic": statistic, "resamples": resamples, "seed": seed, "interval": "two-sided", "level": 0.95 }),
        )
    };
    let two = |a: Vec<Option<f64>>, b: Vec<Option<f64>>, settings: Value| (vec![numeric("A", a), numeric("B", b)], settings);
    let tiny: Vec<Option<f64>> = [1.5, 2.25, 3.0, 1.75, 2.5].iter().map(|x| Some(x * 1e-200)).collect();
    let huge: Vec<Option<f64>> = [1.5, 2.25, 3.0, 1.75, 2.5].iter().map(|x| Some(x * 1e200)).collect();
    let ok = [
        ("one value", ONE, one(vec![Some(7.0)], "mean", 100.0, 1.0)),
        ("equal values", ONE, one(vec![Some(3.0); 6], "median", 200.0, 2.0)),
        ("values near 1e-200", ONE, one(tiny.clone(), "variance", 500.0, 3.0)),
        ("values near 1e200, the mean", ONE, one(huge.clone(), "mean", 500.0, 4.0)),
        ("the largest seed", ONE, one(tiny.clone(), "median", 300.0, 9_007_199_254_740_991.0)),
        ("39 resamples, no interval", ONE, one(vec![Some(1.0), Some(4.0), Some(2.0)], "mean", 39.0, 5.0)),
        (
            "medians near 1e200",
            SHUFFLE,
            two(
                huge.clone(),
                tiny.clone(),
                json!({ "first": 0, "second": 1, "statistic": "median", "alternative": "greater", "method": "auto", "resamples": 100, "seed": 6 }),
            ),
        ),
        (
            "ties in the decimals",
            SHUFFLE,
            two(
                vec![Some(14.0), Some(15.3), Some(12.9), Some(10.7)],
                vec![Some(14.3), Some(13.2), Some(12.2), Some(9.5)],
                json!({ "first": 0, "second": 1, "statistic": "mean", "alternative": "not-equal", "method": "auto", "resamples": 100, "seed": 7 }),
            ),
        ),
        (
            "a bound from the 2-sample bootstrap",
            TWO,
            two(
                tiny.clone(),
                vec![Some(0.0), Some(1e-200)],
                json!({ "first": 0, "second": 1, "statistic": "mean", "resamples": 1000, "seed": 8, "interval": "upper", "level": 0.9 }),
            ),
        ),
    ];
    for (label, command, (columns, settings)) in ok {
        if !same(referee, command, columns, &settings, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    let refused = [
        ("the variance of one value", ONE, one(vec![Some(7.0)], "variance", 100.0, 1.0)),
        ("a seed past 2^53", ONE, one(vec![Some(1.0), Some(2.0)], "mean", 100.0, 9_007_199_254_740_992.0)),
        ("too many resamples", ONE, one(vec![Some(1.0); 200], "mean", 1e6, 1.0)),
        ("an empty column", ONE, one(vec![None, None], "mean", 100.0, 1.0)),
        ("means past the largest double", ONE, one(vec![Some(1.7e308), Some(1.7e308), Some(1.6e308)], "sum", 100.0, 1.0)),
    ];
    for (label, command, (columns, settings)) in refused {
        if same(referee, command, columns, &settings, label)? {
            return Err(format!("{label}: both engines gave a result"));
        }
    }
    Ok(())
}
