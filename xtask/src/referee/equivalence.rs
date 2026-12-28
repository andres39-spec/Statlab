//! The equivalence tests, 1-sample, 2-sample, paired and 2×2 crossover: the Show-code Python
//! against the Rust engine on the reference cases, seeded random worksheets (every hypothesis,
//! form and level, pooled or Welch's, limits as multiples of the target, missing values, text and
//! numeric treatments) and the edges: values near 1e-200 and 1e200, no spread, a single subject
//! in a sequence, a ratio whose reference mean is near 0 and a log of a value at 0.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Referee, Test, Verdict, none, numeric, reference, sheet, text, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("equivalence: the reference cases", references),
    ("equivalence: 60 seeded random worksheets", random_worksheets),
    ("equivalence: tiny and huge values, no spread, ratios near 0", edges),
];

const ONE: &str = "stat.equivalence.one-sample";
const TWO: &str = "stat.equivalence.two-sample";
const PAIRED: &str = "stat.equivalence.paired";
const CROSSOVER: &str = "stat.equivalence.crossover";

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

/// The hypothesis and limits of an input, as the settings take them.
fn limits(input: &Value) -> Value {
    json!({ "hypothesis": input["hypothesis"], "lower": input["lower"], "upper": input["upper"], "level": input["level"] })
}

fn with(mut settings: Value, input: &Value) -> Value {
    for (key, value) in limits(input).as_object().into_iter().flatten() {
        settings[key] = value.clone();
    }
    settings
}

/// A sample of a reference case: its column, or its summary.
fn sample(name: &str, sample: &Value) -> (Option<Column>, Value) {
    if sample.get("values").is_some() {
        (Some(numeric(name, values_of(&sample["values"]))), Value::Null)
    } else {
        (None, json!({ "n": sample["n"], "mean": sample["mean"], "stdev": sample["stdev"] }))
    }
}

fn one_sample(referee: &mut Referee, input: &Value, label: &str) -> Result<bool> {
    let (column, summary) = sample("Sample", &input["sample"]);
    let settings = json!({
        "column": if column.is_some() { json!(0) } else { json!(-1) },
        "summary": summary,
        "target": input["target"],
        "multiply": input["multiply"].as_bool().unwrap_or(false),
    });
    same(referee, ONE, column.into_iter().collect(), &with(settings, input), label)
}

fn two_sample(referee: &mut Referee, input: &Value, label: &str) -> Result<bool> {
    let (test, test_summary) = sample("Test", &input["test"]);
    let (reference, reference_summary) = sample("Reference", &input["reference"]);
    let (columns, settings) = match (test, reference) {
        (Some(test), Some(reference)) => (vec![test, reference], json!({ "test": 0, "reference": 1, "summary": null })),
        _ => (Vec::new(), json!({ "test": -1, "reference": -1, "summary": { "test": test_summary, "reference": reference_summary } })),
    };
    let mut settings = with(settings, input);
    settings["form"] = input["form"].clone();
    settings["pooled"] = json!(input["pooled"].as_bool().unwrap_or(false));
    same(referee, TWO, columns, &settings, label)
}

fn paired(referee: &mut Referee, test: Vec<Option<f64>>, reference: Vec<Option<f64>>, input: &Value, label: &str) -> Result<bool> {
    let settings = with(json!({ "test": 0, "reference": 1, "form": input["form"] }), input);
    same(referee, PAIRED, vec![numeric("Test", test), numeric("Reference", reference)], &settings, label)
}

/// A crossover's columns: the response, the subjects and periods as numbers from 1, and the
/// treatments as text, `A` and `B`, which sort in the order of their indices.
fn crossover(referee: &mut Referee, input: &Value, label: &str) -> Result<bool> {
    let from_one = |factor: &Value| values_of(&factor["of"]).into_iter().map(|v| v.map(|x| x + 1.0)).collect::<Vec<_>>();
    let names = ["A", "B"];
    let treatment: Vec<Option<String>> =
        values_of(&input["treatment"]["of"]).into_iter().map(|v| v.map(|x| names[x as usize].to_owned())).collect();
    let test = names[input["test"].as_u64().unwrap_or(1) as usize];
    let columns = vec![
        numeric("Response", values_of(&input["response"])),
        numeric("Subject", from_one(&input["subject"])),
        numeric("Period", from_one(&input["period"])),
        text("Treatment", treatment),
    ];
    let settings = with(json!({ "column": 0, "subject": 1, "period": 2, "treatment": 3, "testLevel": test, "form": input["form"] }), input);
    same(referee, CROSSOVER, columns, &settings, label)
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("equivalence-tests.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let compared = match case["command"].as_str().unwrap_or_default() {
            "one-sample" => one_sample(referee, input, label)?,
            "two-sample" => two_sample(referee, input, label)?,
            "paired" => paired(referee, values_of(&input["test"]), values_of(&input["reference"]), input, label)?,
            "crossover" => crossover(referee, input, label)?,
            other => return Err(format!("{label}: unknown command {other}")),
        };
        if !compared {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

/// A normal deviate by Box-Muller.
fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-300), random.next());
    (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()
}

/// `n` values of mean `mean` and spread `sd`, rounded to `step`, a few missing.
fn values(random: &mut impl Random, n: usize, mean: f64, sd: f64, step: f64) -> Vec<Option<f64>> {
    (0..n).map(|_| if random.next() < 0.04 { None } else { Some(((mean + sd * normal(random)) / step).round() * step) }).collect()
}

/// The limits of a hypothesis about `centre` (0 for a difference, 1 for a ratio), `width` apart.
fn hypothesis(k: usize, centre: f64, width: f64, ratio: bool) -> Value {
    let (lower, upper) = if ratio { (1.0 / (1.0 + width), 1.0 + width) } else { (centre - width, centre + width * 0.8) };
    match k % 3 {
        0 => json!({ "hypothesis": "between", "lower": lower, "upper": upper }),
        1 => json!({ "hypothesis": "greater", "lower": lower, "upper": null }),
        _ => json!({ "hypothesis": "less", "lower": null, "upper": upper }),
    }
}

fn random_worksheets(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261214);
    let levels = [0.95, 0.9, 0.99, 0.8, 0.9999];
    let forms = ["difference", "ratio", "log"];
    let (mut tried, mut compared) = (0, 0);
    for k in 0..15 {
        let level = levels[k % 5];
        let step = [0.01, 0.1, 1e-4, 1.0, 0.001][k % 5];
        let mean = [50.0, 3.0, 0.02, 400.0, 1e5][k % 5];
        let sd = mean * [0.02, 0.1, 0.05, 0.03, 0.001][(k + 2) % 5];
        let form = forms[k % 3];
        let ratio = form != "difference";
        let label = format!("case {k}, {form}, {level}");

        // 1-sample: against a target, the limits as numbers or as multiples of the target.
        let n = [2, 5, 12, 30, 200][k % 5];
        let multiply = k % 4 == 1;
        let width = if multiply { 0.03 } else { sd * [0.5, 1.0, 2.0][k % 3] };
        let mut input = hypothesis(k + 1, 0.0, width, false);
        input["level"] = json!(level);
        input["sample"] = json!({ "values": values(&mut random, n, mean + sd * 0.3, sd, step) });
        input["target"] = json!(mean);
        input["multiply"] = json!(multiply);
        tried += 1;
        compared += usize::from(one_sample(referee, &input, &format!("1-sample {label}"))?);

        // 2-sample: two sizes, a shift, pooled or Welch's.
        let (n, m) = [(4, 6), (12, 9), (30, 45), (3, 3), (50, 20)][k % 5];
        let mut input = hypothesis(k, 0.0, if ratio { 0.05 } else { sd }, ratio);
        input["level"] = json!(level);
        input["test"] = json!({ "values": values(&mut random, n, mean + sd * 0.2, sd * 1.5, step) });
        input["reference"] = json!({ "values": values(&mut random, m, mean, sd, step) });
        input["form"] = json!(form);
        input["pooled"] = json!(k % 2 == 0);
        tried += 1;
        compared += usize::from(two_sample(referee, &input, &format!("2-sample {label}"))?);

        // 2-sample from summaries (a difference or a ratio).
        if form != "log" {
            input["test"] = json!({ "n": n + 3, "mean": mean * 1.01, "stdev": sd });
            input["reference"] = json!({ "n": m + 1, "mean": mean, "stdev": sd * 0.7 });
            tried += 1;
            compared += usize::from(two_sample(referee, &input, &format!("2-sample summarized {label}"))?);
        }

        // Paired: each item's true value, measured twice.
        let n = [3, 8, 15, 40, 125][k % 5];
        let truth: Vec<f64> = (0..n).map(|_| mean + sd * 5.0 * normal(&mut random)).collect();
        let mut measure = |bias: f64| -> Vec<Option<f64>> {
            truth
                .iter()
                .map(
                    |t| if random.next() < 0.04 { None } else { Some(((t + bias + sd * 0.1 * normal(&mut random)) / step).round() * step) },
                )
                .collect()
        };
        let (test, reference) = (measure(sd * 0.02), measure(0.0));
        let mut input = hypothesis(k + 2, 0.0, if ratio { 0.01 } else { sd * 0.2 }, ratio);
        input["level"] = json!(level);
        input["form"] = json!(form);
        tried += 1;
        compared += usize::from(paired(referee, test, reference, &input, &format!("paired {label}"))?);

        // Crossover: subjects in both sequences, a subject's effect, a period effect, a value
        // missing now and then (which drops its subject).
        if form != "ratio" {
            let subjects = [3, 6, 8, 12, 20][k % 5];
            let (mut y, mut s, mut p, mut t) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            for subject in 0..subjects {
                let effect = sd * 3.0 * normal(&mut random);
                let test_first = subject % 2 == 1;
                for period in 0..2 {
                    let treatment = usize::from(test_first == (period == 0));
                    let value = mean + effect + sd * 0.1 * period as f64 + sd * 0.05 * treatment as f64 + sd * 0.3 * normal(&mut random);
                    y.push(if random.next() < 0.03 { None } else { Some((value / step).round() * step) });
                    s.push(Some(subject as f64));
                    p.push(Some(period as f64));
                    t.push(Some(treatment as f64));
                }
            }
            let mut input = hypothesis(k, 0.0, if form == "log" { 0.05 } else { sd * 0.5 }, form == "log");
            input["level"] = json!(level);
            input["form"] = json!(form);
            input["response"] = json!(y);
            input["subject"] = json!({ "of": s });
            input["period"] = json!({ "of": p });
            input["treatment"] = json!({ "of": t });
            input["test"] = json!(1);
            tried += 1;
            compared += usize::from(crossover(referee, &input, &format!("crossover {label}"))?);
        }
    }
    if compared * 10 < tried * 9 {
        return Err(format!("only {compared} of {tried} runs gave results"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let must = |compared: bool, label: &str| if compared { Ok(()) } else { Err(format!("{label}: both engines refused it")) };
    let between = |lower: f64, upper: f64| json!({ "hypothesis": "between", "lower": lower, "upper": upper, "level": 0.95 });
    let scaled = |scale: f64| -> Vec<Option<f64>> { [1.02, 0.98, 1.01, 0.99, 1.03, 1.0].map(|x| Some(x * scale)).to_vec() };
    // Values near 1e-200 and 1e200: their squares leave the doubles.
    for scale in [1e-200, 1e200] {
        let mut input = between(-0.05 * scale, 0.05 * scale);
        input["sample"] = json!({ "values": scaled(scale) });
        input["target"] = json!(scale);
        {
            let label = format!("1-sample near {scale:e}");
            must(one_sample(referee, &input, &label)?, &label)?;
        }
        let mut input = between(-0.05 * scale, 0.05 * scale);
        input["test"] = json!({ "values": scaled(scale) });
        input["reference"] = json!({ "values": scaled(scale * 1.01) });
        input["form"] = json!("difference");
        {
            let label = format!("2-sample near {scale:e}");
            must(two_sample(referee, &input, &label)?, &label)?;
        }
        let mut input = between(0.9, 1.1);
        input["form"] = json!("ratio");
        let reference: Vec<Option<f64>> = scaled(scale).iter().rev().copied().collect();
        {
            let label = format!("paired ratio near {scale:e}");
            must(paired(referee, scaled(scale), reference, &input, &label)?, &label)?;
        }
    }
    // No spread: equal values.
    let mut input = between(-1.0, 1.0);
    input["sample"] = json!({ "values": [5.0, 5.0, 5.0, 5.0] });
    input["target"] = json!(5.0);
    must(one_sample(referee, &input, "1-sample with no spread")?, "1-sample with no spread")?;
    let mut input = between(-1.0, 1.0);
    input["form"] = json!("difference");
    must(
        paired(referee, vec![Some(2.0), Some(3.0), Some(4.0)], vec![Some(1.5), Some(2.5), Some(3.5)], &input, "paired with no spread")?,
        "paired with no spread",
    )?;
    // A ratio whose reference mean is near 0, and Fieller's bounds that do not close.
    let mut input = between(0.8, 1.25);
    input["test"] = json!({ "values": [0.5, -0.3, 0.1, 0.4, -0.2] });
    input["reference"] = json!({ "values": [0.01, -0.02, 0.03, 0.0, 0.01] });
    input["form"] = json!("ratio");
    must(two_sample(referee, &input, "2-sample ratio, reference mean near 0")?, "2-sample ratio, reference mean near 0")?;
    // A log of a value at 0: both refuse.
    input["form"] = json!("log");
    input["test"] = json!({ "values": [1.0, 2.0, 0.0] });
    input["reference"] = json!({ "values": [1.0, 2.0, 3.0] });
    if two_sample(referee, &input, "2-sample log of 0")? {
        return Err("2-sample log of 0: a log of 0 gave a result".into());
    }
    // A crossover with one subject in a sequence.
    let mut input = between(-1.0, 1.0);
    input["form"] = json!("difference");
    input["response"] = json!([10.0, 10.4, 10.2, 9.9, 10.5, 10.1, 9.8, 10.3]);
    input["subject"] = json!({ "of": [0, 0, 1, 1, 2, 2, 3, 3] });
    input["period"] = json!({ "of": [0, 1, 0, 1, 0, 1, 0, 1] });
    input["treatment"] = json!({ "of": [0, 1, 0, 1, 0, 1, 1, 0] });
    input["test"] = json!(1);
    must(crossover(referee, &input, "crossover, one subject in a sequence")?, "crossover, one subject in a sequence")?;
    Ok(())
}
