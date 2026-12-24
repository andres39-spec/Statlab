//! The dominant-cause tests of two groups (P5): Tukey's end-count test, the B vs C test, paired
//! comparisons and product/process search, the Show-code Python against the Rust engine on the
//! reference cases, seeded random worksheets (groups of 1 to 600 values, ties from coarse
//! rounding, stacked and in two columns, either direction, units with no status) and the edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Worksheet};
use statlab_report::scripts::analyses::analysis_run;

use super::{Referee, Verdict, none, numeric, reference, sheet, texts};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("End-count, B vs C and good-versus-bad search: the reference cases", references),
    ("End-count, B vs C and good-versus-bad search: 120 seeded random worksheets", random),
    ("End-count, B vs C and good-versus-bad search: the edges", edges),
];

const END_COUNT: &str = "stat.dominant-cause.end-count";
const B_VS_C: &str = "stat.dominant-cause.b-vs-c";
const PAIRED: &str = "stat.dominant-cause.paired-comparisons";
const PROCESS: &str = "stat.dominant-cause.product-process-search";

/// Whether both engines gave a result; an error if they disagree beyond rounding. Counts are exact;
/// the chances are sums of exact counts over one total, or Tukey's series, both within a few units
/// in the last place; medians and gaps are the data's own values or their halves.
fn check(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    read(command, &worksheet, settings, label)?;
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    !super::within(a, b, 1e-12 * a.abs().max(b.abs()).max(1e-300))
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

/// The engine's result read as the app reads it, into a result it can show.
fn read(command: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    let run =
        analysis_run(command, worksheet, settings, DEFAULT_REGIONAL, &natural_compare).map_err(|error| format!("{label}: {error}"))?;
    let Ok(output) = statlab_engine::run(&run.command, &run.input.to_string()) else { return Ok(()) };
    let value = json::parse(&output).map_err(|error| format!("{label}: {error}"))?;
    let status = run.finished_status(Some(&value));
    match json::get(Some(&status), "state") {
        Some(json::Js::String(state)) if state == "done" => Ok(()),
        _ => Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status))),
    }
}

fn floats(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|v| v.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

/// Two groups in two columns.
fn two(first: Vec<Option<f64>>, second: Vec<Option<f64>>) -> (Vec<Column>, Value) {
    (vec![numeric("First", first), numeric("Second", second)], json!({ "first": 0, "second": 1, "samples": -1, "groups": -1 }))
}

/// Two groups stacked in one column with a column naming each row's group.
fn stacked(first: &[Option<f64>], second: &[Option<f64>]) -> (Vec<Column>, Value) {
    let values: Vec<Option<f64>> = first.iter().chain(second).copied().collect();
    let groups: Vec<Option<&str>> = first.iter().map(|_| Some("Old")).chain(second.iter().map(|_| Some("Young"))).collect();
    (vec![numeric("Value", values), texts("Group", &groups)], json!({ "first": -1, "second": -1, "samples": 0, "groups": 1 }))
}

fn b_vs_c(better: Vec<Option<f64>>, current: Vec<Option<f64>>, higher: bool) -> (Vec<Column>, Value) {
    (
        vec![numeric("B", better), numeric("C", current)],
        json!({ "better": 0, "current": 1, "direction": if higher { "higher" } else { "lower" } }),
    )
}

/// The characteristics' columns with a status column of good and bad (or none).
fn search(features: &[Vec<Option<f64>>], bad: &[Option<bool>]) -> (Vec<Column>, Value) {
    let mut columns: Vec<Column> = features.iter().enumerate().map(|(i, f)| numeric(&format!("F{}", i + 1), f.clone())).collect();
    let status: Vec<Option<&str>> = bad.iter().map(|b| b.map(|b| if b { "Reject" } else { "Good" })).collect();
    columns.push(texts("Status", &status));
    let settings = json!({ "columns": (0..features.len()).collect::<Vec<_>>(), "status": features.len(), "good": "good" });
    (columns, settings)
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("end-count.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let runs: Vec<(&str, (Vec<Column>, Value))> = match case["command"].as_str() {
            Some("end-count") => {
                let (first, second) = (floats(&input["first"]), floats(&input["second"]));
                vec![(END_COUNT, two(first.clone(), second.clone())), (END_COUNT, stacked(&first, &second))]
            }
            Some("b-vs-c") => {
                vec![(B_VS_C, b_vs_c(floats(&input["better"]), floats(&input["current"]), input["higher"] == json!(true)))]
            }
            _ => {
                let features: Vec<Vec<Option<f64>>> = input["features"].as_array().into_iter().flatten().map(floats).collect();
                let bad: Vec<Option<bool>> = input["bad"].as_array().into_iter().flatten().map(Value::as_bool).collect();
                vec![(PAIRED, search(&features, &bad)), (PROCESS, search(&features, &bad))]
            }
        };
        for (command, (columns, settings)) in runs {
            if check(referee, command, columns, &settings, label)? {
                checked += 1;
            }
        }
    }
    if checked < 40 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-12), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

/// n values about a center, rounded to a step, some missing.
fn group(random: &mut impl Random, n: usize, center: f64, step: f64, missing: bool) -> Vec<Option<f64>> {
    (0..n).map(|i| if missing && i % 7 == 3 { None } else { Some(((center + normal(random)) / step).round() * step) }).collect()
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261224);
    for n in 0..50 {
        let sizes = [(8, 8), (5, 9), (3, 3), (12, 20), (1, 6), (40, 35), (7, 16), (300, 280), (2, 2), (60, 90)][n % 10];
        let shift = [0.0, 1.0, 2.5, -1.5, 4.0][n % 5];
        let step = [1e-3, 0.5, 0.1, 1.0][n % 4];
        let first = group(&mut random, sizes.0, 0.0, step, n % 6 == 5);
        let second = group(&mut random, sizes.1, shift, step, n % 6 == 2);
        let (columns, settings) = if n % 2 == 0 { two(first, second) } else { stacked(&first, &second) };
        check(referee, END_COUNT, columns, &settings, &format!("random end-count test {n} ({} and {})", sizes.0, sizes.1))?;
    }
    for n in 0..40 {
        let sizes = [(3, 3), (4, 4), (2, 5), (6, 10), (1, 9), (30, 40)][n % 6];
        let shift = [3.0, 1.0, 0.0, -1.0][n % 4];
        let step = [0.01, 0.5, 1.0][n % 3];
        let better = group(&mut random, sizes.0, shift, step, n % 9 == 4);
        let current = group(&mut random, sizes.1, 0.0, step, false);
        let (columns, settings) = b_vs_c(better, current, n % 2 == 0);
        check(referee, B_VS_C, columns, &settings, &format!("random B vs C {n} ({} and {})", sizes.0, sizes.1))?;
    }
    for n in 0..30 {
        let (good, bad) = [(8, 8), (6, 6), (10, 7), (4, 12), (20, 20)][n % 5];
        let k = 1 + (random.next() * 9.0).floor() as usize;
        let mut status: Vec<Option<bool>> = (0..good).map(|_| Some(false)).chain((0..bad).map(|_| Some(true))).collect();
        if n % 4 == 1 {
            status[1] = None;
        }
        let features: Vec<Vec<Option<f64>>> = (0..k)
            .map(|j| {
                let shift = if j == 0 {
                    2.0
                } else if j % 3 == 1 {
                    -1.0
                } else {
                    0.0
                };
                let step = [0.01, 0.1, 1.0][(n + j) % 3];
                status
                    .iter()
                    .enumerate()
                    .map(|(i, s)| {
                        if (i + j) % 11 == 5 && n % 3 == 0 {
                            None
                        } else {
                            Some(((10.0 + normal(&mut random) + if *s == Some(true) { shift } else { 0.0 }) / step).round() * step)
                        }
                    })
                    .collect()
            })
            .collect();
        let (columns, settings) = search(&features, &status);
        check(referee, if n % 2 == 0 { PAIRED } else { PROCESS }, columns, &settings, &format!("random search {n} ({k} characteristics)"))?;
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let base = [14.2, 15.1, 13.8, 14.6, 15.4, 14.0, 14.9, 13.5];
    let other = [15.8, 16.3, 14.8, 15.6, 16.9, 15.2, 16.1, 14.1];
    for (scale, shift, label) in
        [(1e150, 0.0, "near 1e150"), (1e-150, 0.0, "near 1e-150"), (1.0, 1e9, "a billion off"), (1.0, -1e12, "negative")]
    {
        let map = |v: &[f64]| v.iter().map(|x| Some(shift + scale * x)).collect::<Vec<_>>();
        let (columns, settings) = two(map(&base), map(&other));
        check(referee, END_COUNT, columns, &settings, &format!("end-count {label}"))?;
        let (columns, settings) = b_vs_c(map(&other[..3]), map(&base[..3]), true);
        check(referee, B_VS_C, columns, &settings, &format!("B vs C {label}"))?;
        let bad: Vec<Option<bool>> = (0..16).map(|i| Some(i >= 8)).collect();
        let feature: Vec<Option<f64>> = base.iter().chain(&other).map(|x| Some(shift + scale * x)).collect();
        let (columns, settings) = search(&[feature], &bad);
        check(referee, PAIRED, columns, &settings, &format!("paired comparisons {label}"))?;
    }
    // All the same: a count of 0, both ways.
    let (columns, settings) = two(vec![Some(5.0); 6], vec![Some(5.0); 4]);
    check(referee, END_COUNT, columns, &settings, "every value equal")?;
    // Exactly 500 pooled values, the last counted exactly, and 501, the first by Tukey's form.
    for (n1, n2) in [(250, 250), (250, 251)] {
        let first: Vec<Option<f64>> = (0..n1).map(|i| Some(f64::from(i))).collect();
        let second: Vec<Option<f64>> = (0..n2).map(|i| Some(f64::from(i) + 230.5)).collect();
        let (columns, settings) = two(first, second);
        check(referee, END_COUNT, columns, &settings, &format!("{n1} and {n2}, either side of the exact count"))?;
    }
    // 100 units, the most B vs C takes, and 101, which both refuse.
    for (nb, nc) in [(50, 50), (50, 51)] {
        let better: Vec<Option<f64>> = (0..nb).map(|i| Some(f64::from(i) * 0.5 + 10.0)).collect();
        let current: Vec<Option<f64>> = (0..nc).map(|i| Some(f64::from(i) * 0.5)).collect();
        let (columns, settings) = b_vs_c(better, current, false);
        check(referee, B_VS_C, columns, &settings, &format!("B vs C of {nb} and {nc}"))?;
    }
    // A characteristic with no value among the bad units: both refuse.
    let (columns, settings) = search(&[vec![Some(1.0), Some(2.0), None, None]], &[Some(false), Some(false), Some(true), Some(true)]);
    check(referee, PROCESS, columns, &settings, "a parameter with no bad unit's value")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    //! Every reference case's result, read as the app reads it, explains itself in plain words that
    //! keep their rules, in both languages, with no placeholder left unfilled.

    use super::*;
    use statlab_report::i18n::Lang;
    use statlab_report::views::plain::check;
    use statlab_report::views::result_view;
    use statlab_report::views::results::AnalysisResult;

    fn views(command: &str, columns: Vec<Column>, settings: &Value, label: &str, failures: &mut Vec<String>) {
        let worksheet = sheet(columns);
        let run = analysis_run(command, &worksheet, settings, DEFAULT_REGIONAL, &natural_compare).unwrap();
        let Ok(output) = statlab_engine::run(&run.command, &run.input.to_string()) else { return };
        let status = json::to_serde(&run.finished_status(Some(&json::parse(&output).unwrap())));
        let result = AnalysisResult::from_value(&status["result"]).unwrap_or_else(|_| panic!("{label}: {status}"));
        for lang in [Lang::En, Lang::Es] {
            let view = result_view(&result, DEFAULT_REGIONAL, lang);
            if view.plain.is_empty() || view.details.is_empty() {
                failures.push(format!("{label} ({lang:?}): no explanation"));
            }
            if let Err(error) = check(&view.plain, lang) {
                failures.push(format!("{label} ({lang:?}): {error}"));
            }
            for paragraph in view.plain.iter().chain(&view.details) {
                if paragraph.contains('{') {
                    failures.push(format!("{label} ({lang:?}): a placeholder is left: {paragraph}"));
                }
            }
            if std::env::var("STATLAB_PLAIN").is_ok() {
                println!("==== {label} ({lang:?})\n{}\n--\n{}\n", view.plain.join("\n\n"), view.details.join("\n\n"));
            }
        }
    }

    #[test]
    fn every_reference_case_explains_itself_in_plain_words() {
        let refs = reference("end-count.json").unwrap();
        let mut failures = Vec::new();
        for case in refs["cases"].as_array().unwrap() {
            let label = case["name"].as_str().unwrap_or_default();
            let input = &case["input"];
            match case["command"].as_str() {
                Some("end-count") => {
                    let (columns, settings) = two(floats(&input["first"]), floats(&input["second"]));
                    views(END_COUNT, columns, &settings, label, &mut failures);
                }
                Some("b-vs-c") => {
                    let (columns, settings) = b_vs_c(floats(&input["better"]), floats(&input["current"]), input["higher"] == json!(true));
                    views(B_VS_C, columns, &settings, label, &mut failures);
                }
                _ => {
                    let features: Vec<Vec<Option<f64>>> = input["features"].as_array().into_iter().flatten().map(floats).collect();
                    let bad: Vec<Option<bool>> = input["bad"].as_array().into_iter().flatten().map(Value::as_bool).collect();
                    for command in [PAIRED, PROCESS] {
                        let (columns, settings) = search(&features, &bad);
                        views(command, columns, &settings, label, &mut failures);
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
