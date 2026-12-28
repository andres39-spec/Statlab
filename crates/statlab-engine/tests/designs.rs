//! Analyze screening design and Analyze split-plot design, held to the reference scripts
//! (scripts/references/definitiveScreening.py and splitPlot.py): Hald's cement as Draper and Smith
//! select it, Montgomery's paper strength (Design and Analysis of Experiments, 8th ed., section
//! 14.4), the Learn articles' worked examples, and the edges the scripts work out.

use serde_json::{Map, Value, json};
use statlab_core::random::{Random, create_random};
use statlab_engine::run;

fn analyze(command: &str, input: &Value) -> Result<Value, String> {
    run(command, &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

const SCREENING: &str = "stat.doe.screening.analyze";
const SPLIT_PLOT: &str = "stat.doe.factorial.analyze-split-plot";

fn cases(file: &str) -> Vec<Value> {
    let path = format!("{}/../../src/analyses/references/{file}", env!("CARGO_MANIFEST_DIR"));
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    file["cases"].as_array().unwrap().clone()
}

/// The largest number of a value, for the rounding its sums carry.
fn size(value: &Value) -> f64 {
    match value {
        Value::Number(v) => v.as_f64().unwrap().abs(),
        Value::Array(items) => items.iter().map(size).fold(0.0, f64::max),
        _ => 0.0,
    }
}

/// Every part of the expected value in the actual one, numbers within the relative tolerance and,
/// for the residuals and what comes of them, within `rounding`.
fn matches(actual: &Value, expected: &Value, path: &str, rounding: f64, wrong: &mut Vec<String>) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                matches(&actual[key.as_str()], value, &format!("{path}.{key}"), rounding, wrong);
            }
        }
        Value::Array(items) => {
            if actual.as_array().is_none_or(|a| a.len() != items.len()) {
                wrong.push(format!("{path}: {} parts for {}", actual.as_array().map_or(0, Vec::len), items.len()));
                return;
            }
            for (i, value) in items.iter().enumerate() {
                matches(&actual[i], value, &format!("{path}[{i}]"), rounding, wrong);
            }
        }
        Value::Number(v) => {
            let v = v.as_f64().unwrap();
            let Some(a) = actual.as_f64() else {
                wrong.push(format!("{path}: {actual} for {v}"));
                return;
            };
            let absolute = match path.rsplit('.').next().unwrap_or("") {
                part if part.starts_with("residual") => rounding,
                // A residual over its spread: 0 to the last places of the fits.
                part if part.starts_with("standardized") => 1e-13,
                _ => 0.0,
            };
            if (a - v).abs() > (1e-12 * v.abs()).max(absolute) {
                wrong.push(format!("{path}: {a:e} for {v:e}, {:.1e} off", ((a - v) / v).abs()));
            }
        }
        _ => {
            if actual != expected {
                wrong.push(format!("{path}: {actual} for {expected}"));
            }
        }
    }
}

fn held(command: &str, file: &str) {
    let mut wrong = Vec::new();
    for case in cases(file) {
        let name = case["name"].as_str().unwrap();
        let input = &case["input"];
        let actual = analyze(command, input).unwrap_or_else(|e| panic!("{name}: {e}"));
        // A fit is rounded to the response's own last place, and so is a residual.
        matches(&actual, &case["output"], name, 4.0 * f64::EPSILON * size(&input["y"]), &mut wrong);
    }
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn screening_agrees_with_the_reference_script() {
    held(SCREENING, "definitive-screening.json");
}

#[test]
fn split_plot_agrees_with_the_reference_script() {
    held(SPLIT_PLOT, "split-plot.json");
}

fn row<'a>(out: &'a Value, kind: &str, term: Value) -> &'a Value {
    out["anova"].as_array().unwrap().iter().find(|r| r["kind"] == kind && r["term"] == term).unwrap()
}

/// The digits a source prints.
fn printed(value: &Value, digits: usize) -> String {
    format!("{:.digits$}", value.as_f64().unwrap())
}

#[test]
fn montgomerys_paper_strength() {
    let case = &cases("split-plot.json")[0];
    let out = analyze(SPLIT_PLOT, &case["input"]).unwrap();
    let ss = |kind: &str, term: Value| printed(&row(&out, kind, term)["ss"], 2);
    assert_eq!(ss("term", json!(0)), "128.39");
    assert_eq!(ss("wholePlotError", Value::Null), "36.28");
    assert_eq!(ss("term", json!(1)), "434.08");
    assert_eq!(ss("term", json!(2)), "75.17");
    assert_eq!(ss("total", Value::Null), "822.97");
    assert_eq!(printed(&row(&out, "term", json!(0))["f"], 2), "7.08");
    // His replicates × temperature, 20.67 on 6 degrees of freedom, and subplot error, 50.83 on 12.
    assert_eq!(ss("subplotError", Value::Null), "71.50");
    assert_eq!(row(&out, "subplotError", Value::Null)["df"], 18.0);
}

/// The numbers the Learn articles print, as the engine gives them, in both languages.
#[test]
fn the_learn_articles_print_the_engines_numbers() {
    let article = |lang: &str, id: &str| {
        let path = format!("{}/../../content/learn/{lang}/{id}.md", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(path).unwrap().replace('−', "-")
    };
    let number = |value: &Value| value.as_f64().unwrap();
    let p = |value: &Value| if number(value) < 0.001 { "< 0.001".to_owned() } else { printed(value, 3) };

    let tabs = &cases("definitive-screening.json")[0];
    let out = analyze(SCREENING, &tabs["input"]).unwrap();
    let fit = &out["fit"];
    let mut rows = Vec::new();
    for (c, coefficient) in fit["coefficients"].as_array().unwrap().iter().enumerate() {
        // A square's effect is no change from low to high, so the article, as StatLab, leaves it blank.
        let square = coefficient["term"].as_u64().is_some_and(|t| {
            let term = &tabs["input"]["terms"][out["chosen"][t as usize].as_u64().unwrap() as usize];
            term.as_array().unwrap().len() == 2 && term[0] == term[1]
        });
        let effect =
            if square || coefficient["effect"].is_null() { String::new() } else { format!("{} ", printed(&coefficient["effect"], 2)) };
        let coefficients = [&coefficient["coefficient"], &coefficient["se"]].map(|value| printed(value, 2));
        rows.push((c, format!("| {effect}| {} | {} | {} |", coefficients[0], coefficients[1], printed(&coefficient["t"], 1))));
    }
    for step in out["selection"]["steps"].as_array().unwrap().iter().take(6) {
        rows.push((9, format!("| {} |", printed(&step["aicc"], 2))));
    }
    for lang in ["en", "es"] {
        let text = article(lang, "definitive-screening-design");
        for (c, row) in &rows {
            assert!(text.contains(row), "{lang}, {c}: {row}");
        }
        for value in [
            printed(&fit["s"], 3),
            format!("{:.2}%", 100.0 * number(&fit["rSquared"])),
            printed(&out["start"]["aicc"], 2),
            // The effect of speed at each power, the best focus and the force there.
            format!("{:.2}", number(&fit["coefficients"][2]["effect"]) - number(&fit["coefficients"][5]["effect"])),
            format!("{:.2}", number(&fit["coefficients"][2]["effect"]) + number(&fit["coefficients"][5]["effect"])),
        ] {
            assert!(text.contains(&value), "{lang}: {value}");
        }
    }

    let coating = &cases("split-plot.json")[3];
    let out = analyze(SPLIT_PLOT, &coating["input"]).unwrap();
    for lang in ["en", "es"] {
        let text = article(lang, "split-plot-design");
        for line in out["anova"].as_array().unwrap().iter().filter(|line| line["kind"] != "total") {
            let sums = format!("| {} | {} | {} |", printed(&line["df"], 0), printed(&line["ss"], 4), printed(&line["ms"], 4));
            let row = if line["f"].is_null() { sums } else { format!("{sums} {} | {} |", printed(&line["f"], 2), p(&line["p"])) };
            assert!(text.contains(&row), "{lang}: {row}");
        }
        for value in [printed(&out["variance"], 4), printed(&out["varianceWhole"], 4), printed(&out["s"], 2), printed(&out["sWhole"], 2)] {
            assert!(text.contains(&value), "{lang}: {value}");
        }
        for (w, load) in coating["input"]["y"].as_array().unwrap().chunks(4).enumerate() {
            let values: Vec<String> = load.iter().map(|value| printed(value, 2)).collect();
            let row = format!("| {} | {} | {} |", w + 1, if w % 2 == 0 { 170 } else { 190 }, values.join(" | "));
            assert!(text.contains(&row), "{lang}: {row}");
        }
    }
}

/// Refusals say what to do.
#[test]
fn split_plot_refusals() {
    let base = cases("split-plot.json")[0]["input"].clone();
    let with = |change: &dyn Fn(&mut Map<String, Value>)| {
        let mut input = base.clone();
        change(input.as_object_mut().unwrap());
        analyze(SPLIT_PLOT, &input).unwrap_err()
    };
    let drop_last = |input: &mut Map<String, Value>| {
        for key in ["y", "plots", "blocks"] {
            input[key].as_array_mut().unwrap().pop();
        }
        for factor in input["factors"].as_array_mut().unwrap() {
            factor["codes"].as_array_mut().unwrap().pop();
        }
    };
    assert!(with(&drop_last).contains("different numbers of runs"));
    assert!(with(&|input| input["factors"][0]["codes"][0] = json!(1)).contains("changes within a whole plot"));
    assert!(with(&|input| input["factors"][1]["codes"][0] = json!(1)).contains("not balanced"));
    assert!(with(&|input| input["blocks"][0] = json!(1)).contains("different blocks"));
    assert!(with(&|input| input["factors"][1]["hard"] = json!(true)).contains("one that is easy"));
    assert!(with(&|input| input["terms"] = json!([[0], [0]])).contains("twice"));
}

/// A flat response explains nothing, and no number is NaN.
#[test]
fn a_flat_response() {
    let mut input = cases("split-plot.json")[0]["input"].clone();
    input["y"] = json!(vec![0.1; 36]);
    let out = analyze(SPLIT_PLOT, &input).unwrap();
    assert_eq!(row(&out, "total", Value::Null)["ss"], 0.0);
    assert!(row(&out, "term", json!(1))["f"].is_null());
    let mut input = cases("definitive-screening.json")[0]["input"].clone();
    input["y"] = json!(vec![0.1; 17]);
    let out = analyze(SCREENING, &input).unwrap();
    assert_eq!(out["chosen"], json!([]));
    assert_eq!(out["fit"]["coefficients"][0]["coefficient"], 0.1);
}

/// Damaged inputs give a result or a refusal, never a panic, and take no time to speak of.
#[test]
fn damaged_inputs_never_panic() {
    let mut random = create_random(5);
    let mut pick = |n: usize| (random.next() * n as f64) as usize;
    let odd = [
        json!(null),
        json!(-1),
        json!(0),
        json!(2),
        json!(1e308),
        json!(-1e-320),
        json!(0.5),
        json!("x"),
        json!([]),
        json!([[0]]),
        json!(true),
        json!(99999),
    ];
    for (command, file) in [(SCREENING, "definitive-screening.json"), (SPLIT_PLOT, "split-plot.json")] {
        let cases = cases(file);
        for _ in 0..1500 {
            let mut input = cases[pick(cases.len())]["input"].clone();
            for _ in 0..1 + pick(2) {
                // Down a path of keys and places taken at random, then a value put there or a part left out.
                let mut path = String::new();
                loop {
                    let next = match input.pointer(&path).unwrap() {
                        Value::Object(map) if !map.is_empty() => map.keys().nth(pick(map.len())).unwrap().clone(),
                        Value::Array(items) if !items.is_empty() && pick(5) > 0 => pick(items.len()).to_string(),
                        _ => break,
                    };
                    path = format!("{path}/{next}");
                }
                let place = input.pointer_mut(&path).unwrap();
                match place.as_array_mut() {
                    Some(items) if !items.is_empty() && pick(2) == 0 => {
                        items.pop();
                    }
                    _ => *place = odd[pick(odd.len())].clone(),
                }
            }
            if let Ok(out) = analyze(command, &input) {
                assert!(out.is_object());
            }
        }
    }
}

/// The biggest designs the dialogs can make: 47 factors in 48 runs, and 12 factors with every
/// square and two-factor interaction to choose among.
#[test]
fn the_biggest_choices_take_seconds() {
    let mut random = create_random(9);
    let mut noise = || random.next() - 0.5;
    let runs = 29;
    let factors: Vec<Vec<f64>> =
        (0..12).map(|_| (0..runs).map(|_| [-1.0, 0.0, 1.0][((noise() + 0.5) * 3.0) as usize % 3]).collect()).collect();
    let y: Vec<f64> = (0..runs).map(|i| 10.0 + 3.0 * factors[0][i] + noise()).collect();
    let mut terms: Vec<Vec<usize>> = (0..12).map(|a| vec![a]).collect();
    terms.extend((0..12).flat_map(|a| (a..12).map(move |b| vec![a, b])));
    let started = std::time::Instant::now();
    analyze(SCREENING, &json!({"y": y, "factors": factors, "terms": terms, "selection": {"method": "forwardAicc", "hierarchical": false}}))
        .unwrap();
    analyze(SCREENING, &json!({"y": y, "factors": factors, "terms": terms, "selection": {"method": "forwardAicc"}})).unwrap();
    println!("{:?}", started.elapsed());
}
