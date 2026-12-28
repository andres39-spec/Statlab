//! The tests of proportions, Poisson rates and variances: the Show-code Python against the Rust
//! engine on the reference cases, seeded random columns and summaries, and the edges where a test
//! has too few values or none.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::{Column, Worksheet};

use super::descriptive::random_values;
use super::{Difference, Referee, Test, Verdict, agree, none, numeric, reference, sheet, text, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("proportions, rates and variances: the reference cases", references),
    ("proportions, rates and variances: 60 seeded random columns, every option", random_columns),
    ("proportions, rates and variances: 60 seeded random summaries", random_summaries),
    ("proportions, rates and variances: no values, one, all the same, text", edges),
];

const ALTERNATIVES: [&str; 3] = ["not-equal", "less", "greater"];
const COMMANDS: [&str; 6] = ["one-proportion", "two-proportions", "one-poisson", "two-poisson", "one-variance", "two-variances"];

/// A test's settings from these columns, with these options over its defaults.
fn settings(test: &str, columns: &[usize], options: &Value) -> Value {
    let mut settings = if test.starts_with("one") {
        json!({ "columns": columns, "summary": null, "hypothesized": null, "alternative": "not-equal", "level": 0.95 })
    } else {
        let hypothesized = if test == "two-variances" { 1 } else { 0 };
        json!({ "first": columns[0], "second": columns[1], "summary": null, "hypothesized": hypothesized, "alternative": "not-equal", "level": 0.95 })
    };
    if test.contains("proportion") {
        settings["event"] = Value::Null;
    }
    if test.contains("poisson") {
        settings["length"] = json!(1);
    }
    match test {
        "one-proportion" | "one-poisson" => settings["method"] = json!("exact"),
        "two-proportions" | "two-poisson" => settings["pooled"] = json!(false),
        "two-variances" => settings["normal"] = json!(false),
        _ => {}
    }
    for (key, value) in options.as_object().into_iter().flatten() {
        settings[key] = value.clone();
    }
    settings
}

/// The two engines agree, or both refuse the data (a sample with too few values, or with more than
/// two different values for a proportion).
/// The differences left once p-values in the far tail, below 1e-100, are allowed 11 digits: there
/// SciPy's Poisson and binomial tails lose their last digit (a 2-sided exact Poisson p of
/// 8.3902541935294e-272, as mpmath gives it, is 8.390254193522e-272 in SciPy and 8.390254193531e-272
/// in the engine).
fn far_tails(found: Vec<Difference>) -> Vec<Difference> {
    found
        .into_iter()
        .filter(|difference| match (difference.python.as_f64(), difference.rust.as_f64()) {
            (Some(a), Some(b)) => !(a.abs() < 1e-100 && b.abs() < 1e-100 && agree(a, b, 11)),
            _ => true,
        })
        .collect()
}

/// Whether both gave a result.
fn same(referee: &mut Referee, id: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<bool> {
    match referee.verdict(id, worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&far_tails(found), label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

/// A column of a reference sample's values: a dataset's name, or the values themselves, text or
/// numbers.
fn column(name: &str, values: &Value, datasets: &Value) -> Column {
    let values = match values {
        Value::String(dataset) => &datasets[dataset],
        values => values,
    };
    let items = values.as_array().cloned().unwrap_or_default();
    if items.iter().any(Value::is_string) {
        text(name, items.iter().map(|item| item.as_str().map(str::to_owned)).collect())
    } else {
        numeric(name, values_of(values))
    }
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("basic-tests.json")?;
    let datasets = &refs["datasets"];
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let test = case["command"].as_str().ok_or("no command")?;
        let input = &case["input"];
        let samples: Vec<&Value> = match input["samples"].as_array() {
            Some(samples) => samples.iter().collect(),
            None => vec![&input["first"], &input["second"]],
        };
        let from_columns = samples.iter().all(|sample| sample.get("values").is_some());
        // A column for one sample and a summary for the other is the engine's alone: no dialog or
        // recipe sends it.
        if !from_columns && samples.iter().any(|sample| sample.get("values").is_some()) {
            continue;
        }
        let mut options = input.clone();
        let object = options.as_object_mut().ok_or("no input")?;
        for key in ["samples", "first", "second"] {
            object.remove(key);
        }
        let mut columns = Vec::new();
        if from_columns {
            for (index, sample) in samples.iter().enumerate() {
                columns.push(column(&format!("Sample {}", index + 1), &sample["values"], datasets));
            }
            if let Some(event) = samples[0].get("event") {
                object.insert("event".to_owned(), event.clone());
            }
        } else if test.starts_with("one") {
            if samples.len() != 1 {
                return Err(format!("{label}: one summary at a time"));
            }
            object.insert("summary".to_owned(), samples[0].clone());
        } else {
            object.insert("summary".to_owned(), json!({ "first": samples[0], "second": samples[1] }));
        }
        let indexes: Vec<usize> = (0..columns.len()).collect();
        let mut settings = settings(test, if test.starts_with("one") { &indexes } else { &[0, 1] }, &options);
        if !from_columns && !test.starts_with("one") {
            settings["first"] = json!(-1);
            settings["second"] = json!(-1);
        }
        if columns.is_empty() {
            columns.push(numeric("A", vec![Some(1.0)]));
        }
        referee.agree(&format!("stat.basic.{test}"), &sheet(columns), &settings, label)?;
    }
    Ok(())
}

/// Seeded values for a test: 0s and 1s for proportions (sometimes as text), counts for rates, and
/// measurements for variances.
fn random_column(random: &mut impl Random, test: &str, name: &str) -> Column {
    let rows = 2 + (random.next() * 60.0).floor() as usize;
    if test.contains("proportion") {
        let p = random.next();
        let values: Vec<Option<f64>> =
            (0..rows).map(|_| if random.next() < 0.05 { None } else { Some(if random.next() < p { 1.0 } else { 0.0 }) }).collect();
        if random.next() < 0.5 {
            return text(name, values.iter().map(|v| v.map(|v| if v == 1.0 { "pass".to_owned() } else { "fail".to_owned() })).collect());
        }
        numeric(name, values)
    } else if test.contains("poisson") {
        let mean = random.next() * 20.0;
        numeric(name, (0..rows).map(|_| if random.next() < 0.05 { None } else { Some((random.next() * 2.0 * mean).floor()) }).collect())
    } else {
        numeric(name, random_values(random))
    }
}

/// A hypothesized value a test can take.
fn hypothesized(random: &mut impl Random, test: &str) -> Value {
    match test {
        "one-proportion" => json!(0.05 + random.next() * 0.9),
        "two-proportions" => json!((random.next() - 0.5) * 0.6),
        "one-poisson" => json!(0.5 + random.next() * 15.0),
        "two-poisson" => json!((random.next() - 0.5) * 6.0),
        "one-variance" => json!(0.1 + random.next() * 5.0),
        _ => json!(0.2 + random.next() * 3.0),
    }
}

fn random_columns(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261214);
    let mut compared = 0;
    for k in 0..60 {
        let test = COMMANDS[k % COMMANDS.len()];
        let first = random_column(&mut random, test, "A");
        let second = random_column(&mut random, test, "B");
        let worksheet = sheet(vec![first, second]);
        let alternative = ALTERNATIVES[(k / COMMANDS.len()) % 3];
        let level = [0.9, 0.95, 0.99, 0.5][k % 4];
        let mut options = json!({ "alternative": alternative, "level": level, "hypothesized": hypothesized(&mut random, test) });
        match test {
            "one-proportion" => options["method"] = json!(["exact", "wilson", "agresti-coull", "normal"].as_slice()[k % 4]),
            "one-poisson" => {
                options["method"] = json!(["exact", "normal"].as_slice()[k % 2]);
                options["length"] = json!(0.5 + random.next() * 3.0);
            }
            "two-poisson" => options["length"] = json!(0.5 + random.next() * 3.0),
            "two-variances" => options["normal"] = json!(k % 2 == 0),
            _ => {}
        }
        let id = format!("stat.basic.{test}");
        let label = format!("case {k}, {alternative}, {level}");
        if test == "two-proportions" || test == "two-poisson" {
            for pooled in [false, true] {
                options["pooled"] = json!(pooled);
                if pooled {
                    options["hypothesized"] = json!(0);
                }
                compared +=
                    usize::from(same(referee, &id, &worksheet, &settings(test, &[0, 1], &options), &format!("{label}, pooled {pooled}"))?);
            }
        } else {
            compared += usize::from(same(referee, &id, &worksheet, &settings(test, &[0, 1], &options), &label)?);
        }
    }
    // Most seeded columns have enough values for every test.
    if compared < 70 {
        return Err(format!("only {compared} of 80 runs gave results"));
    }
    Ok(())
}

/// A seeded summary for a test.
fn random_summary(random: &mut impl Random, test: &str) -> Value {
    let n = 1.0 + (random.next() * 500.0).floor();
    if test.contains("proportion") {
        json!({ "events": (random.next() * (n + 1.0)).floor().min(n), "trials": n })
    } else if test.contains("poisson") {
        json!({ "total": (random.next() * 40.0 * n).floor(), "n": n })
    } else {
        json!({ "n": n + 1.0, "stdev": 1e-3 + random.next() * 50.0 })
    }
}

fn random_summaries(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(1214);
    let worksheet = sheet(vec![numeric("A", vec![Some(1.0)])]);
    for k in 0..60 {
        let test = COMMANDS[k % COMMANDS.len()];
        let alternative = ALTERNATIVES[(k / COMMANDS.len()) % 3];
        let level = [0.9, 0.95, 0.99][k % 3];
        let mut options = json!({ "alternative": alternative, "level": level, "hypothesized": hypothesized(&mut random, test) });
        match test {
            "one-proportion" => options["method"] = json!(["exact", "wilson", "agresti-coull", "normal"].as_slice()[(k / 6) % 4]),
            "one-poisson" => options["method"] = json!(["exact", "normal"].as_slice()[(k / 6) % 2]),
            "two-proportions" | "two-poisson" => {
                options["pooled"] = json!((k / 6) % 2 == 0);
                if (k / 6) % 2 == 0 {
                    options["hypothesized"] = json!(0);
                }
            }
            "two-variances" => options["normal"] = json!((k / 6) % 2 == 0),
            _ => {}
        }
        let mut settings = settings(test, if test.starts_with("one") { &[] } else { &[0, 1] }, &options);
        if test.starts_with("one") {
            settings["summary"] = random_summary(&mut random, test);
        } else {
            settings["first"] = json!(-1);
            settings["second"] = json!(-1);
            settings["summary"] = json!({ "first": random_summary(&mut random, test), "second": random_summary(&mut random, test) });
        }
        referee.agree(&format!("stat.basic.{test}"), &worksheet, &settings, &format!("summary {k}, {test}, {alternative}"))?;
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
        (&[Some(1.0); 4], &[Some(0.0); 4]),
        (&[Some(1.0), None, Some(0.0), Some(1.0)], &[Some(0.0), Some(1.0), None, Some(1.0), Some(0.0)]),
        (&[Some(0.0), Some(0.0), Some(0.0)], &[Some(2.0), Some(3.0), Some(2.0)]),
    ];
    for (a, b) in columns {
        let worksheet = sheet(vec![numeric("A", a.to_vec()), numeric("B", b.to_vec())]);
        let label = format!("{a:?} and {b:?}");
        for test in COMMANDS {
            for alternative in ALTERNATIVES {
                let hypothesized = match test {
                    "one-proportion" => json!(0.5),
                    "two-variances" | "one-variance" | "one-poisson" => json!(1),
                    _ => json!(0),
                };
                let options = json!({ "hypothesized": hypothesized, "alternative": alternative });
                same(referee, &format!("stat.basic.{test}"), &worksheet, &settings(test, &[0, 1], &options), &label)?;
            }
        }
    }
    // No occurrences against means where the other side's count is e·mean itself, the root
    // finder's bracket end (M4 review: p was 1 for a quarter of the means).
    let zeros = sheet(vec![numeric("Zeros", vec![Some(0.0); 12]), numeric("Zero", vec![Some(0.0)])]);
    for mean in [0.25, 1.0, 2.75, 10.0, 37.5, 120.0, 499.75] {
        for column in [0, 1] {
            let options = json!({ "hypothesized": mean, "method": "exact" });
            same(
                referee,
                "stat.basic.one-poisson",
                &zeros,
                &settings("one-poisson", &[column], &options),
                &format!("no occurrences against {mean}"),
            )?;
        }
    }
    // Spreads far from 1, where squares and fourth powers leave the doubles unless the samples are
    // worked in units of a power of two (M4 review).
    let x = [4.1, 5.3, 3.9, 6.2, 5.0, 4.4, 5.8, 4.9, 6.6, 3.7, 5.1, 4.6];
    let y = [2.2, 7.9, 5.4, 1.8, 8.6, 4.0, 6.9, 3.1, 7.4, 5.5];
    for scale in [1e90, 1e-90, 1e200, 1e-200] {
        let far = |values: &[f64]| values.iter().map(|v| Some(v * scale)).collect::<Vec<_>>();
        let worksheet = sheet(vec![numeric("A", far(&x)), numeric("B", far(&y))]);
        for alternative in ALTERNATIVES {
            let one = json!({ "hypothesized": 1.2 * scale, "alternative": alternative });
            same(
                referee,
                "stat.basic.one-variance",
                &worksheet,
                &settings("one-variance", &[0, 1], &one),
                &format!("spreads near {scale:e}"),
            )?;
            for normal in [false, true] {
                let two = json!({ "alternative": alternative, "normal": normal });
                same(
                    referee,
                    "stat.basic.two-variances",
                    &worksheet,
                    &settings("two-variances", &[0, 1], &two),
                    &format!("spreads near {scale:e}"),
                )?;
            }
            let summary = json!({ "hypothesized": 1.2 * scale, "alternative": alternative, "summary": { "n": 12, "stdev": 0.9 * scale } });
            same(
                referee,
                "stat.basic.one-variance",
                &worksheet,
                &settings("one-variance", &[0], &summary),
                &format!("summary near {scale:e}"),
            )?;
            let summary = json!({ "alternative": alternative, "normal": true,
                "summary": { "first": { "n": 12, "stdev": 0.9 * scale }, "second": { "n": 10, "stdev": 2.3 * scale } } });
            same(
                referee,
                "stat.basic.two-variances",
                &worksheet,
                &settings("two-variances", &[0, 1], &summary),
                &format!("summaries near {scale:e}"),
            )?;
        }
    }
    let worksheet = sheet(vec![
        text("Result", ["ok", "bad", " ok ", "", "bad"].iter().map(|v| Some((*v).to_owned())).collect()),
        text("Other", ["a", "b", "c"].iter().map(|v| Some((*v).to_owned())).collect()),
    ]);
    for event in [Value::Null, json!("ok"), json!("missing")] {
        let options = json!({ "hypothesized": 0.5, "event": event });
        same(
            referee,
            "stat.basic.one-proportion",
            &worksheet,
            &settings("one-proportion", &[0], &options),
            &format!("text, event {event}"),
        )?;
        same(referee, "stat.basic.one-proportion", &worksheet, &settings("one-proportion", &[1], &options), "three different values")?;
        same(
            referee,
            "stat.basic.two-proportions",
            &worksheet,
            &settings("two-proportions", &[0, 1], &options),
            "three values in the second",
        )?;
    }
    Ok(())
}
