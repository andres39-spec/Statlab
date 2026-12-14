//! The 1-sample sign test, 1-sample Wilcoxon, Mann-Whitney, Kruskal-Wallis, Mood's median test,
//! the Friedman test and the runs test: the Show-code Python against the Rust engine on the
//! reference cases, seeded random worksheets (ties, missing values, decimals, every alternative and
//! level, sizes on both sides of the exact distributions' limits) and the edges: values a unit in
//! the last place apart, values near 1e300, a sequence whose runs p-value is far below 1e-50.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Referee, Test, Verdict, none, numeric, reference, sheet, text, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("nonparametrics: the reference cases", references),
    ("nonparametrics: 70 seeded random worksheets", random_worksheets),
    ("nonparametrics: values a unit apart, near 1e300, tiny p-values", edges),
];

const SIGN: &str = "stat.nonparametrics.sign";
const WILCOXON: &str = "stat.nonparametrics.wilcoxon";
const MANN_WHITNEY: &str = "stat.nonparametrics.mann-whitney";
const KRUSKAL: &str = "stat.nonparametrics.kruskal-wallis";
const MOOD: &str = "stat.nonparametrics.mood-median";
const FRIEDMAN: &str = "stat.nonparametrics.friedman";
const RUNS: &str = "stat.nonparametrics.runs";

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

/// A factor's level indices as a column of numbers, which sort in the same order.
fn levels(name: &str, factor: &Value) -> Column {
    numeric(name, values_of(&factor["of"]))
}

fn one_sample(referee: &mut Referee, command: &str, columns: Vec<Column>, input: &Value, label: &str) -> Result<bool> {
    let all: Vec<usize> = (0..columns.len()).collect();
    let settings = json!({ "columns": all, "hypothesized": input["median"], "alternative": input["alternative"], "level": input["level"] });
    same(referee, command, columns, &settings, label)
}

fn mann_whitney(referee: &mut Referee, first: Column, second: Column, input: &Value, label: &str) -> Result<bool> {
    let settings = json!({
        "first": 0,
        "second": 1,
        "hypothesized": input["hypothesized"],
        "alternative": input["alternative"],
        "level": input["level"],
    });
    same(referee, MANN_WHITNEY, vec![first, second], &settings, label)
}

fn by_factor(referee: &mut Referee, command: &str, response: Column, factor: Column, label: &str) -> Result<bool> {
    same(referee, command, vec![response, factor], &json!({ "column": 0, "factor": 1 }), label)
}

fn friedman(referee: &mut Referee, columns: Vec<Column>, label: &str) -> Result<bool> {
    same(referee, FRIEDMAN, columns, &json!({ "column": 0, "treatment": 1, "block": 2 }), label)
}

fn runs(referee: &mut Referee, columns: Vec<Column>, above: Value, label: &str) -> Result<bool> {
    let all: Vec<usize> = (0..columns.len()).collect();
    same(referee, RUNS, columns, &json!({ "columns": all, "above": above }), label)
}

/// Each sample of a reference case as a column C1, C2, ….
fn samples(input: &Value) -> Result<Vec<Column>> {
    let samples = input["samples"].as_array().ok_or("no samples")?;
    Ok(samples.iter().enumerate().map(|(i, values)| numeric(&format!("C{}", i + 1), values_of(values))).collect())
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("nonparametric-tests.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let compared = match case["command"].as_str().unwrap_or_default() {
            "sign" => one_sample(referee, SIGN, samples(input)?, input, label)?,
            "wilcoxon" => one_sample(referee, WILCOXON, samples(input)?, input, label)?,
            "mann-whitney" => {
                let (first, second) = (numeric("First", values_of(&input["first"])), numeric("Second", values_of(&input["second"])));
                mann_whitney(referee, first, second, input, label)?
            }
            command @ ("kruskal-wallis" | "mood-median") => {
                let command = if command == "kruskal-wallis" { KRUSKAL } else { MOOD };
                by_factor(referee, command, numeric("Response", values_of(&input["response"])), levels("Factor", &input["factor"]), label)?
            }
            "friedman" => {
                let columns = vec![
                    numeric("Response", values_of(&input["response"])),
                    levels("Treatment", &input["treatment"]),
                    levels("Block", &input["block"]),
                ];
                friedman(referee, columns, label)?
            }
            "runs" => runs(referee, samples(input)?, input["above"].clone(), label)?,
            other => return Err(format!("{label}: unknown command {other}")),
        };
        if !compared {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

/// `n` values about `centre`, on a grid of `step` so that some tie, skewed now and then, a few
/// missing.
fn values(random: &mut impl Random, n: usize, centre: f64, step: f64) -> Vec<Option<f64>> {
    let skewed = random.next() < 0.4;
    (0..n)
        .map(|_| {
            if random.next() < 0.04 {
                return None;
            }
            let u = random.next();
            let spread = if skewed { -(1.0 - u).ln() * 3.0 } else { (u - 0.5) * 6.0 };
            Some(centre + (spread / step).round() * step)
        })
        .collect()
}

fn random_worksheets(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261215);
    let alternatives = ["not-equal", "less", "greater"];
    let levels_of = [0.9, 0.95, 0.99, 0.8];
    let (mut tried, mut compared) = (0, 0);
    for k in 0..10 {
        let step = [1.0, 0.1, 0.25, 0.01, 1e-6][k % 5];
        let centre = [10.0, 0.0, -3.5, 1e6, 0.001][k % 5];
        let alternative = alternatives[k % 3];
        let level = levels_of[k % 4];
        let label = format!("case {k}, {alternative}, {level}");

        // One-sample tests: up to three columns of different sizes, against a median or none.
        let sizes = [5 + k * 7, 1 + k * 3, 60 + k * 40];
        let columns: Vec<Column> =
            sizes.iter().enumerate().map(|(i, &n)| numeric(&format!("C{}", i + 1), values(&mut random, n, centre, step))).collect();
        let median = if k % 4 == 3 { Value::Null } else { json!(centre + step * (k % 3) as f64) };
        let input = json!({ "median": median, "alternative": alternative, "level": level });
        for command in [SIGN, WILCOXON] {
            tried += 1;
            compared += usize::from(one_sample(referee, command, columns.clone(), &input, &format!("{command} {label}"))?);
        }

        // Mann-Whitney: sizes on both sides of the exact limit (100 values in both).
        let (n, m) = [(4, 6), (12, 9), (30, 45), (50, 50), (51, 50), (80, 70), (7, 3), (25, 25), (2, 40), (60, 60)][k];
        let shift = step * (k % 4) as f64;
        let first = numeric("First", values(&mut random, n, centre + shift, step));
        let second = numeric("Second", values(&mut random, m, centre, step));
        let input = json!({ "hypothesized": step * (k % 2) as f64, "alternative": alternative, "level": level });
        tried += 1;
        compared += usize::from(mann_whitney(referee, first, second, &input, &format!("Mann-Whitney {label}"))?);

        // Kruskal-Wallis and Mood's median test: 2 to 5 levels, text or numbers, some empty.
        let count = 2 + k % 4;
        let rows = 12 + k * 9;
        let mut response = Vec::new();
        let mut factor = Vec::new();
        for _ in 0..rows {
            let level = (random.next() * count as f64).floor() as usize;
            response.extend(values(&mut random, 1, centre + step * level as f64 * 2.0, step));
            factor.push(if random.next() < 0.03 { None } else { Some(level) });
        }
        let factor = if k % 2 == 0 {
            text("Supplier", factor.into_iter().map(|v| v.map(|i| format!("Supplier {}", (b'A' + i as u8) as char))).collect())
        } else {
            numeric("Speed", factor.into_iter().map(|v| v.map(|i| 10.0 * i as f64 + 5.0)).collect())
        };
        let response = numeric("Response", response);
        for command in [KRUSKAL, MOOD] {
            tried += 1;
            compared += usize::from(by_factor(referee, command, response.clone(), factor.clone(), &format!("{command} {label}"))?);
        }

        // Friedman: 2 to 5 treatments in 3 to 14 blocks, a block's effect added, a value missing now
        // and then (which drops its block).
        let treatments = 2 + k % 4;
        let blocks = 3 + k + (k % 3) * 2;
        let (mut y, mut t, mut b) = (Vec::new(), Vec::new(), Vec::new());
        for block in 0..blocks {
            let effect = random.next() * 10.0;
            for treatment in 0..treatments {
                let value = values(&mut random, 1, centre + effect + step * treatment as f64, step)[0];
                y.push(value);
                t.push(Some(treatment as f64));
                b.push(Some(block as f64 + 1.0));
            }
        }
        tried += 1;
        let columns = vec![numeric("Response", y), numeric("Treatment", t), numeric("Block", b)];
        compared += usize::from(friedman(referee, columns, &format!("Friedman {label}"))?);

        // Runs: about each column's mean, or about a value.
        let runs_columns: Vec<Column> = [8 + k * 5, 2 + k, 100 + k * 30]
            .iter()
            .enumerate()
            .map(|(i, &n)| numeric(&format!("R{}", i + 1), values(&mut random, n, centre, step)))
            .collect();
        let above = if k % 2 == 0 { Value::Null } else { json!(centre) };
        tried += 1;
        compared += usize::from(runs(referee, runs_columns, above, &format!("runs {label}"))?);
    }
    if compared * 10 < tried * 9 {
        return Err(format!("only {compared} of {tried} runs gave results"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let up = |x: f64, k: u64| f64::from_bits(x.to_bits() + k);
    // Values a unit in the last place apart: never tied, ranked by their exact values.
    let near: Vec<Option<f64>> = (0..12).map(|k| Some(up(1.0, k * 3 % 7))).collect();
    let input = json!({ "median": up(1.0, 3), "alternative": "not-equal", "level": 0.95 });
    for command in [SIGN, WILCOXON] {
        one_sample(referee, command, vec![numeric("Near", near.clone())], &input, &format!("{command}, values a unit apart"))?;
    }
    let other: Vec<Option<f64>> = (0..9).map(|k| Some(up(1.0, k * 5 % 6 + 1))).collect();
    let input = json!({ "hypothesized": 0.0, "alternative": "greater", "level": 0.95 });
    mann_whitney(referee, numeric("A", near.clone()), numeric("B", other), &input, "Mann-Whitney, values a unit apart")?;

    // Values near 1e300: Walsh averages and differences that would overflow if formed naively.
    let huge: Vec<Option<f64>> = [1.7e308, -1.6e308, 1.2e308, 9e307, -1.79e308, 1.5e308, 3e307].map(Some).to_vec();
    let input = json!({ "median": 0.0, "alternative": "not-equal", "level": 0.9 });
    one_sample(referee, WILCOXON, vec![numeric("Huge", huge.clone())], &input, "Wilcoxon near 1e308")?;
    let input = json!({ "hypothesized": 0.0, "alternative": "not-equal", "level": 0.9 });
    let negative: Vec<Option<f64>> = huge.iter().map(|v| v.map(|x| -x * 0.5)).collect();
    let half: Vec<Option<f64>> = huge.iter().map(|v| v.map(|x| x * 0.5)).collect();
    let third: Vec<Option<f64>> = huge.iter().map(|v| v.map(|x| x * 0.3 + 1e307)).collect();
    mann_whitney(referee, numeric("A", half), numeric("B", third), &input, "Mann-Whitney near 1e308")?;
    // Differences past the largest double: both refuse.
    if mann_whitney(referee, numeric("A", huge.clone()), numeric("B", negative), &input, "Mann-Whitney past 1.8e308")? {
        return Err("Mann-Whitney past 1.8e308: differences past the largest double gave a result".into());
    }
    let wide: Vec<Option<f64>> = huge.iter().chain(&huge).chain(&huge).copied().collect();
    let treatment: Vec<Option<f64>> = (0..21).map(|i| Some((i / 7) as f64)).collect();
    let block: Vec<Option<f64>> = (0..21).map(|i| Some((i % 7) as f64)).collect();
    let columns = vec![
        numeric("Response", wide.iter().enumerate().map(|(i, v)| v.map(|x| x * 0.3 + (i / 7) as f64 * 1e306)).collect()),
        numeric("Treatment", treatment),
        numeric("Block", block),
    ];
    friedman(referee, columns, "Friedman near 1e308")?;

    // A strictly alternating sequence of 400: the runs test's p-value far below 1e-50, and a
    // sequence with no values above its value.
    let alternating: Vec<Option<f64>> = (0..400).map(|k| Some(if k % 2 == 0 { 1.0 } else { 2.0 })).collect();
    runs(referee, vec![numeric("Alternating", alternating)], Value::Null, "runs, 400 alternating values")?;
    let flat = vec![Some(3.0); 6];
    runs(referee, vec![numeric("Flat", flat)], json!(3.0), "runs, nothing above")?;

    // Kruskal-Wallis with every value tied (no adjusted H) and two levels.
    let tied = numeric("Tied", vec![Some(5.0); 8]);
    let two = numeric("Two", [1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0].map(Some).to_vec());
    by_factor(referee, KRUSKAL, tied.clone(), two.clone(), "Kruskal-Wallis, every value tied")?;
    by_factor(referee, MOOD, tied, two, "Mood, every value tied")?;
    Ok(())
}
