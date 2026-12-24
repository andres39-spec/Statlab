//! Item analysis (P9), held to scripts/references/itemAnalysis.py (exact fractions, mpmath at 40
//! digits): the Learn article's eight operators as entered and with Q5 recoded, the coffee
//! roastery's survey, standardized items, two items, missing values, items that are combinations of
//! others, negative alpha, values a billion off and near 1e±150, and the refusals.

use serde_json::{Value, json};
use statlab_engine::item_analysis::{ItemAnalysisInput, item_analysis};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/item-analysis.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

fn run(input: &Value) -> Result<Value, String> {
    let input: ItemAnalysisInput = serde_json::from_value(input.clone()).unwrap();
    item_analysis(&input).map_err(|e| e.to_string())
}

/// The largest difference between `got` and `expected` over every number the reference gives, each
/// against `scale` (or its own size, if larger), with its path; anything else that differs is
/// infinitely far.
fn worst(path: &str, got: &Value, expected: &Value, scale: f64, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, scale, out);
            }
        }
        Value::Array(items) => {
            if got.as_array().map(Vec::len) != Some(items.len()) {
                *out = (f64::INFINITY, format!("{path}: {got} against {expected}"));
                return;
            }
            for (i, item) in items.iter().enumerate() {
                worst(&format!("{path}[{i}]"), &got[i], item, scale, out);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let Some(have) = got.as_f64() else {
                *out = (f64::INFINITY, format!("{path}: missing, expected {want}"));
                return;
            };
            let gap = (have - want).abs() / want.abs().max(scale).max(1e-300);
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {}
    }
}

#[test]
fn matches_the_reference_cases() {
    let mut checked = 0;
    for case in cases() {
        let name = case["name"].as_str().unwrap();
        if let Some(why) = case.get("refused") {
            assert!(run(&case["input"]).is_err(), "{name} should be refused ({why})");
            continue;
        }
        let got = run(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        let want = &case["output"];
        let mut out = (0.0, String::new());
        // Alphas, correlations and R² are held against 1; the rest against their own size, the
        // means against the standard deviations (a billion off, the mean's digits that matter).
        for key in ["alpha", "standardizedAlpha", "meanCorrelation", "correlation"] {
            worst(key, &got[key], &want[key], 1.0, &mut out);
        }
        let largest_sd = want["totalSd"].as_f64().unwrap();
        for key in ["sds", "totalSd", "covariance"] {
            worst(key, &got[key], &want[key], 0.0, &mut out);
        }
        worst("means", &got["means"], &want["means"], largest_sd, &mut out);
        worst("totalMean", &got["totalMean"], &want["totalMean"], largest_sd, &mut out);
        for (i, item) in want["omitted"].as_array().unwrap().iter().enumerate() {
            for key in ["correlation", "smc", "alpha"] {
                worst(&format!("omitted[{i}].{key}"), &got["omitted"][i][key], &item[key], 1.0, &mut out);
            }
            worst(&format!("omitted[{i}].sd"), &got["omitted"][i]["sd"], &item["sd"], 0.0, &mut out);
            worst(&format!("omitted[{i}].mean"), &got["omitted"][i]["mean"], &item["mean"], largest_sd, &mut out);
        }
        assert!(out.0 <= 1e-13, "{name}: {}", out.1);
        for key in ["n", "leftOut", "k", "raise"] {
            assert_eq!(got[key], want[key], "{name}: {key}");
        }
        checked += 1;
    }
    assert!(checked >= 15, "only {checked} cases");
}

fn rounded(v: &Value, digits: i32) -> f64 {
    (v.as_f64().unwrap() * 10f64.powi(digits)).round() / 10f64.powi(digits)
}

/// The Learn article's worked example, to the digits it prints.
#[test]
fn reproduces_the_learn_article() {
    let first = [
        [4.0, 3.0, 5.0, 2.0, 4.0, 5.0, 2.0, 3.0],
        [3.0, 3.0, 4.0, 3.0, 5.0, 4.0, 2.0, 4.0],
        [5.0, 2.0, 4.0, 3.0, 4.0, 5.0, 3.0, 4.0],
        [4.0, 2.0, 5.0, 2.0, 3.0, 4.0, 3.0, 5.0],
        [3.0, 3.0, 2.0, 4.0, 3.0, 1.0, 4.0, 2.0],
    ];
    let got = run(&json!({ "columns": first })).unwrap();
    assert_eq!(rounded(&got["alpha"], 3), 0.335);
    assert_eq!(rounded(&got["omitted"][4]["correlation"], 3), -0.821);
    assert_eq!(rounded(&got["omitted"][4]["alpha"], 3), 0.845);
    assert_eq!(got["raise"], json!([4]));
    let mut second = first;
    second[4] = first[4].map(|x| 6.0 - x);
    let got = run(&json!({ "columns": second })).unwrap();
    assert_eq!(rounded(&got["alpha"], 3), 0.889);
    assert_eq!(rounded(&got["standardizedAlpha"], 3), 0.889);
    assert_eq!(rounded(&got["meanCorrelation"], 3), 0.616);
    let column = |key: &str, digits: i32| -> Vec<f64> { (0..5).map(|i| rounded(&got["omitted"][i][key], digits)).collect() };
    assert_eq!(column("correlation", 3), [0.828, 0.595, 0.729, 0.700, 0.821]);
    assert_eq!(column("alpha", 3), [0.841, 0.893, 0.866, 0.874, 0.845]);
    let sds: Vec<f64> = (0..5).map(|i| rounded(&got["sds"][i], 3)).collect();
    assert_eq!(sds, [1.195, 0.926, 1.035, 1.195, 1.035]);
}

#[test]
fn refuses_what_it_cannot_use() {
    let refused = |input: Value| run(&input).unwrap_err();
    assert!(refused(json!({ "columns": [[1.0, 2.0, 3.0]] })).contains("2 to 50 items"));
    assert!(refused(json!({ "columns": [[1.0, 2.0, 3.0], [4.0, 4.0, 4.0]] })).contains("item 2"));
    assert!(refused(json!({ "columns": [[1.0, null, 3.0], [2.0, 5.0, null]] })).contains("at least two rows"));
    assert!(refused(json!({ "columns": [[1.0, 2.0, 3.0], [-1.0, -2.0, -3.0]] })).contains("cancel"));
    assert!(refused(json!({ "columns": [[1e200, 2e200, 3e200], [1e200, 3e200, 2e200]] })).contains("too large or too small"));
    assert!(run(&json!({ "columns": [[1e200, 2e200, 3e200], [1e200, 3e200, 2e200]], "standardize": true })).is_ok());
}
