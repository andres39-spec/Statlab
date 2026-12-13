//! The tests of means (1-sample Z, 1-sample t, 2-sample t and paired t): the Show-code Python
//! against the Rust engine on the reference datasets, seeded random columns and summaries, and the
//! edges where there are too few values for a test.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};

use super::descriptive::random_values;
use super::{Referee, Test, numeric, reference, sheet, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("tests of means: the reference cases", references),
    ("tests of means: 60 seeded random columns, every test and alternative", random_columns),
    ("tests of means: 40 seeded random summaries", random_summaries),
    ("tests of means: no values, one, all the same, missing pairs", edges),
];

const ALTERNATIVES: [&str; 3] = ["not-equal", "less", "greater"];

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
        referee.agree(&id, &sheet(columns), &settings, label)?;
    }
    Ok(())
}

fn random_columns(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261213);
    for k in 0..60 {
        let (a, b) = (random_values(&mut random), random_values(&mut random));
        let worksheet = sheet(vec![numeric("A", a), numeric("B", b)]);
        let alternative = ALTERNATIVES[k % 3];
        let level = [0.9, 0.95, 0.99, 0.5][k % 4];
        let h = (random.next() - 0.5) * 10.0;
        let options = json!({ "hypothesized": h, "alternative": alternative, "level": level });
        let label = format!("case {k}, {alternative}, {level}");
        referee.agree("stat.basic.one-t", &worksheet, &settings("one-t", &[0, 1], &options), &label)?;
        let sigma = json!({ "hypothesized": h, "alternative": alternative, "level": level, "sigma": 0.1 + random.next() * 5.0 });
        referee.agree("stat.basic.one-z", &worksheet, &settings("one-z", &[0, 1], &sigma), &label)?;
        for pooled in [false, true] {
            let options = json!({ "hypothesized": h, "alternative": alternative, "level": level, "pooled": pooled });
            referee.agree("stat.basic.two-t", &worksheet, &settings("two-t", &[0, 1], &options), &format!("{label}, pooled {pooled}"))?;
        }
        referee.agree("stat.basic.paired-t", &worksheet, &settings("paired-t", &[0, 1], &options), &label)?;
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
        let label = format!("summary {k}, {alternative}");
        let base = json!({ "hypothesized": h, "alternative": alternative, "level": 0.95 });
        let mut one = settings("one-t", &[], &base);
        one["summary"] = random_summary(&mut random, true);
        referee.agree("stat.basic.one-t", &worksheet, &one, &label)?;
        let mut z = settings("one-z", &[], &base);
        z["summary"] = random_summary(&mut random, false);
        z["sigma"] = json!(0.5 + random.next() * 3.0);
        referee.agree("stat.basic.one-z", &worksheet, &z, &label)?;
        let mut two = settings("two-t", &[0, 0], &base);
        two["first"] = json!(-1);
        two["second"] = json!(-1);
        two["pooled"] = json!(k % 2 == 0);
        two["summary"] = json!({ "first": random_summary(&mut random, true), "second": random_summary(&mut random, true) });
        referee.agree("stat.basic.two-t", &worksheet, &two, &label)?;
        let mut paired = settings("paired-t", &[0, 0], &base);
        paired["first"] = json!(-1);
        paired["second"] = json!(-1);
        paired["summary"] = random_summary(&mut random, true);
        referee.agree("stat.basic.paired-t", &worksheet, &paired, &label)?;
    }
    Ok(())
}

/// A column's values, a missing value as None.
type Values<'a> = &'a [Option<f64>];

fn edges(referee: &mut Referee) -> Result<()> {
    let columns: [(Values, Values); 6] = [
        (&[], &[]),
        (&[None, None], &[Some(1.0)]),
        (&[Some(3.0)], &[Some(4.0), Some(5.0)]),
        (&[Some(4.0); 4], &[Some(4.0); 4]),
        (&[Some(1.0), None, Some(3.0), Some(4.0)], &[Some(2.0), Some(2.0), None, Some(1.0), Some(9.0)]),
        (&[Some(1e300), Some(-1e300), Some(1.0)], &[Some(0.0), Some(1e-300), Some(2e-300)]),
    ];
    for (a, b) in columns {
        let worksheet = sheet(vec![numeric("A", a.to_vec()), numeric("B", b.to_vec())]);
        let label = format!("{a:?} and {b:?}");
        for alternative in ALTERNATIVES {
            let options = json!({ "hypothesized": 1, "alternative": alternative });
            for test in ["one-t", "one-z", "paired-t"] {
                referee.agree(&format!("stat.basic.{test}"), &worksheet, &settings(test, &[0, 1], &options), &label)?;
            }
            for pooled in [false, true] {
                let options = json!({ "hypothesized": 1, "alternative": alternative, "pooled": pooled });
                referee.agree("stat.basic.two-t", &worksheet, &settings("two-t", &[0, 1], &options), &label)?;
            }
        }
    }
    Ok(())
}
