//! The tests of means (1-sample Z, 1-sample t, 2-sample t and paired t): the Show-code Python
//! against the Rust engine on the reference datasets, seeded random columns and summaries, and the
//! edges where there are too few values for a test.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};

use super::descriptive::random_values;
use super::{Difference, Referee, Test, none, numeric, reference, sheet, text, values_of, within};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("tests of means: the reference cases", references),
    ("tests of means: 60 seeded random columns, every test and alternative", random_columns),
    ("tests of means: 40 seeded random summaries", random_summaries),
    ("tests of means: no values, one, all the same, missing pairs", edges),
    ("tests of means: 20 seeded 2-sample t's stacked in one column with a column of groups", stacked),
];

const ALTERNATIVES: [&str; 3] = ["not-equal", "less", "greater"];

/// An interval's end, estimate ∓ t·se, agrees within 1e-12 of the terms it adds rather than of
/// what is left: where they cancel (an end near 0), a last-bit difference between SciPy's `t.ppf`
/// and statlab-core's leaves the two a few ulps of the terms apart, as large a share of the end as
/// you like.
fn cancelled(found: Vec<Difference>, python: &Value) -> Vec<Difference> {
    found
        .into_iter()
        .filter(|d| {
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            let Some(owner) = d.path.strip_suffix(".lower").or_else(|| d.path.strip_suffix(".upper")) else { return true };
            let estimate = match owner.strip_prefix("result.samples[").and_then(|rest| rest.strip_suffix(']')) {
                Some(index) => index.parse::<usize>().ok().and_then(|i| python["samples"][i]["Mean"].as_f64()),
                None if owner == "result" => python["difference"].as_f64().or_else(|| python["difference"]["Mean"].as_f64()),
                None => None,
            };
            let Some(estimate) = estimate else { return true };
            !within(a, b, 1e-12 * (estimate.abs() + (a - estimate).abs()))
        })
        .collect()
}

/// The two engines agree, interval ends by `cancelled`.
fn agree(referee: &mut Referee, id: &str, worksheet: &statlab_data::worksheet::Worksheet, settings: &Value, label: &str) -> Result<()> {
    let (python, found) = referee.compare(id, worksheet, settings).map_err(|error| format!("{label}: {error}"))?;
    none(&cancelled(found, &python), label)
}

/// The settings of a test of means from columns, by test, with these options.
fn settings(test: &str, columns: &[usize], options: &Value) -> Value {
    let mut settings = if test.starts_with("one") {
        json!({ "columns": columns, "summary": null, "hypothesized": null, "alternative": "not-equal", "level": 0.95 })
    } else {
        json!({ "first": columns[0], "second": columns[1], "summary": null, "hypothesized": 0, "alternative": "not-equal", "level": 0.95 })
    };
    if test == "one-z" {
        settings["sigma"] = json!(1);
    }
    if test == "two-t" {
        settings["pooled"] = json!(false);
    }
    for (key, value) in options.as_object().into_iter().flatten() {
        settings[key] = value.clone();
    }
    settings
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("means-tests.json")?;
    let datasets = refs["datasets"].as_object().ok_or("no datasets")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let test = case["command"].as_str().ok_or("no command")?;
        let id = format!("stat.basic.{test}");
        let data = &case["data"];
        let names: Vec<&str> = if let Some(samples) = data["samples"].as_array() {
            samples.iter().filter_map(Value::as_str).collect()
        } else if data["first"].is_string() {
            vec![data["first"].as_str().unwrap_or_default(), data["second"].as_str().unwrap_or_default()]
        } else {
            Vec::new()
        };
        let columns: Vec<_> = names.iter().map(|name| numeric(name, values_of(&datasets[*name]))).collect();
        let indexes: Vec<usize> = (0..columns.len()).collect();
        let mut settings =
            if indexes.is_empty() { settings(test, &[0, 1], &case["settings"]) } else { settings(test, &indexes, &case["settings"]) };
        if let Some(summary) = data.get("summary") {
            settings["summary"] = summary.clone();
            if test.starts_with("one") {
                settings["columns"] = json!([]);
            } else {
                settings["first"] = json!(-1);
                settings["second"] = json!(-1);
            }
        }
        agree(referee, &id, &sheet(columns), &settings, label)?;
    }
    Ok(())
}

fn random_columns(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261213);
    for k in 0..60 {
        let (a, b) = (random_values(&mut random), random_values(&mut random));
        let worksheet = sheet(vec![numeric("A", a), numeric("B", b)]);
        let alternative = ALTERNATIVES[k % 3];
        let level = [0.9, 0.95, 0.99, 0.5, 0.01, 0.9999][k % 6];
        let h = (random.next() - 0.5) * 10.0;
        let options = json!({ "hypothesized": h, "alternative": alternative, "level": level });
        let label = format!("case {k}, {alternative}, {level}");
        agree(referee, "stat.basic.one-t", &worksheet, &settings("one-t", &[0, 1], &options), &label)?;
        let sigma = json!({ "hypothesized": h, "alternative": alternative, "level": level, "sigma": 0.1 + random.next() * 5.0 });
        agree(referee, "stat.basic.one-z", &worksheet, &settings("one-z", &[0, 1], &sigma), &label)?;
        for pooled in [false, true] {
            let options = json!({ "hypothesized": h, "alternative": alternative, "level": level, "pooled": pooled });
            agree(referee, "stat.basic.two-t", &worksheet, &settings("two-t", &[0, 1], &options), &format!("{label}, pooled {pooled}"))?;
        }
        agree(referee, "stat.basic.paired-t", &worksheet, &settings("paired-t", &[0, 1], &options), &label)?;
    }
    Ok(())
}

fn random_summary(random: &mut impl Random, with_stdev: bool) -> Value {
    let n = 2.0 + (random.next() * 200.0).floor();
    let mean = (random.next() - 0.5) * 10f64.powi((random.next() * 8.0).floor() as i32 - 3);
    let mut summary = json!({ "n": n, "mean": mean });
    if with_stdev {
        summary["stdev"] = json!(1e-3 + random.next() * 50.0);
    }
    summary
}

fn random_summaries(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(1213);
    let worksheet = sheet(vec![numeric("A", vec![Some(1.0)])]);
    for k in 0..40 {
        let alternative = ALTERNATIVES[k % 3];
        let h = (random.next() - 0.5) * 2.0;
        let label = format!("summary {k}, {alternative}, {}", [0.95, 0.01, 0.9999, 0.8][k % 4]);
        let level = [0.95, 0.01, 0.9999, 0.8][k % 4];
        let base = json!({ "hypothesized": h, "alternative": alternative, "level": level });
        let mut one = settings("one-t", &[], &base);
        one["summary"] = random_summary(&mut random, true);
        agree(referee, "stat.basic.one-t", &worksheet, &one, &label)?;
        let mut z = settings("one-z", &[], &base);
        z["summary"] = random_summary(&mut random, false);
        z["sigma"] = json!(0.5 + random.next() * 3.0);
        agree(referee, "stat.basic.one-z", &worksheet, &z, &label)?;
        let mut two = settings("two-t", &[0, 0], &base);
        two["first"] = json!(-1);
        two["second"] = json!(-1);
        two["pooled"] = json!(k % 2 == 0);
        two["summary"] = json!({ "first": random_summary(&mut random, true), "second": random_summary(&mut random, true) });
        agree(referee, "stat.basic.two-t", &worksheet, &two, &label)?;
        let mut paired = settings("paired-t", &[0, 0], &base);
        paired["first"] = json!(-1);
        paired["second"] = json!(-1);
        paired["summary"] = random_summary(&mut random, true);
        agree(referee, "stat.basic.paired-t", &worksheet, &paired, &label)?;
    }
    Ok(())
}

/// A column's values, a missing value as None.
type Values<'a> = &'a [Option<f64>];

fn edges(referee: &mut Referee) -> Result<()> {
    let columns: [(Values, Values); 11] = [
        // Values near 1e-200, 1e200 and 1e160, whose squares leave the doubles.
        (&[Some(1e-200), Some(2e-200), Some(3e-200), Some(5e-200)], &[Some(2e-200), Some(2.5e-200), Some(4e-200), Some(7e-200)]),
        (&[Some(1e200), Some(2e200), Some(3e200), Some(5e200)], &[Some(2e200), Some(2.5e200), Some(4e200), Some(7e200)]),
        (&[Some(1e160), Some(2e160), Some(3e160), Some(5e160)], &[Some(-2e160), Some(2.5e160), Some(4e160)]),
        (&[], &[]),
        (&[None, None], &[Some(1.0)]),
        (&[Some(3.0)], &[Some(4.0), Some(5.0)]),
        (&[Some(4.0); 4], &[Some(4.0); 4]),
        (&[Some(1.0), None, Some(3.0), Some(4.0)], &[Some(2.0), Some(2.0), None, Some(1.0), Some(9.0)]),
        (&[Some(1e300), Some(-1e300), Some(1.0)], &[Some(0.0), Some(1e-300), Some(2e-300)]),
        // Means a fraction of a unit in the last place from the hypothesized value, and paired
        // differences equal in decimal but not in binary.
        (&[Some(1.0), Some(1.0000000000000002), Some(1.0000000000000004)], &[Some(1.0), Some(1.0), Some(1.0000000000000002)]),
        (&[Some(1.1), Some(2.2), Some(3.3)], &[Some(1.0), Some(2.1), Some(3.2)]),
    ];
    for (a, b) in columns {
        let worksheet = sheet(vec![numeric("A", a.to_vec()), numeric("B", b.to_vec())]);
        let label = format!("{a:?} and {b:?}");
        for alternative in ALTERNATIVES {
            let options = json!({ "hypothesized": 1, "alternative": alternative });
            for test in ["one-t", "one-z", "paired-t"] {
                agree(referee, &format!("stat.basic.{test}"), &worksheet, &settings(test, &[0, 1], &options), &label)?;
            }
            for pooled in [false, true] {
                let options = json!({ "hypothesized": 1, "alternative": alternative, "pooled": pooled });
                agree(referee, "stat.basic.two-t", &worksheet, &settings("two-t", &[0, 1], &options), &label)?;
            }
        }
    }
    Ok(())
}

/// Both samples in one column, split by a column of two groups, text or numbers, with missing
/// values in either.
fn stacked(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261214);
    for k in 0..20 {
        let values = random_values(&mut random);
        let rows = values.len().max(2);
        // Each group gets a value at least once; then a group at random, or none, for each row.
        let labels: Vec<Option<f64>> = (0..rows)
            .map(|row| match row {
                0 => Some(2.5),
                1 => Some(-1.0),
                _ if random.next() < 0.1 => None,
                _ => Some(if random.next() < 0.5 { 2.5 } else { -1.0 }),
            })
            .collect();
        let groups = if k % 2 == 0 {
            numeric("Shift", labels)
        } else {
            text("Head", labels.iter().map(|x| x.map(|x| if x > 0.0 { "Head 2".to_owned() } else { "Head 1".to_owned() })).collect())
        };
        let worksheet = sheet(vec![numeric("Weight", values), groups]);
        let options = json!({
            "first": -1, "second": -1, "samples": 0, "groups": 1,
            "hypothesized": (random.next() - 0.5) * 2.0, "alternative": ALTERNATIVES[k % 3], "pooled": k % 2 == 0,
        });
        agree(referee, "stat.basic.two-t", &worksheet, &settings("two-t", &[0, 1], &options), &format!("stacked {k}"))?;
    }
    Ok(())
}
