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

fn seeded(k: usize, n: usize, seed: u64) -> Vec<Vec<f64>> {
    let mut state = seed;
    let mut uniform = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((state >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    };
    // Items that share a common part, so they hang together, each on a 1-to-5 scale.
    let common: Vec<f64> = (0..n).map(|_| uniform()).collect();
    (0..k).map(|_| common.iter().map(|c| (1.0 + 4.0 * (0.6 * c + 0.4 * uniform())).round()).collect()).collect()
}

/// The P9 gate review: the squared multiple correlations fitted one least squares per item on
/// every row, 17 s for 50 items and 10,000 rows; they now come from the correlation matrix's
/// factor, once, with the same digits (held to the least squares on the rows here).
#[test]
fn fifty_items_and_many_rows_at_once() {
    let columns = seeded(50, 20_000, 7);
    let started = std::time::Instant::now();
    run(&json!({ "columns": columns })).unwrap();
    let took = started.elapsed().as_secs_f64();
    eprintln!("50 items × 20,000 rows: {took:.2} s");
    assert!(took < 60.0, "{took} s");

    // Each SMC against the R² of the item's least squares on the others, on the rows themselves.
    let small = seeded(6, 40, 11);
    let got = run(&json!({ "columns": small })).unwrap();
    for i in 0..6 {
        let rest: Vec<usize> = (0..6).filter(|&j| j != i).collect();
        let mut columns = vec![vec![statlab_core::double_double::Dd::ONE; 40]];
        columns.extend(rest.iter().map(|&j| small[j].iter().map(|&v| statlab_core::double_double::Dd::new(v)).collect()));
        let fit = statlab_core::least_squares::least_squares(&columns, &small[i], None);
        let r2 = 1.0 - fit.sse / fit.sst;
        let smc = got["omitted"][i]["smc"].as_f64().unwrap();
        assert!((smc - r2).abs() < 1e-13, "item {i}: {smc} against {r2}");
    }
}

/// Items exact combinations of others: each of them, and each item they combine, has an SMC of 1,
/// and an item outside the combination keeps its own.
#[test]
fn an_item_the_sum_of_two() {
    let base = seeded(3, 30, 5);
    let sum: Vec<f64> = base[0].iter().zip(&base[1]).map(|(a, b)| a + b).collect();
    let got = run(&json!({ "columns": [base[0], base[1], sum, base[2]] })).unwrap();
    for i in 0..3 {
        assert_eq!(got["omitted"][i]["smc"], 1.0, "item {i}");
    }
    let outside = got["omitted"][3]["smc"].as_f64().unwrap();
    assert!(outside > 0.0 && outside < 1.0, "{outside}");
}

/// An item whose spread is near 1e-150 beside one near 1e150: not "the same value in every row",
/// as the one scale for both had made it; each item is scaled by its own power of two, so the
/// correlations come out and the SMC is the square of the one correlation.
#[test]
fn items_of_very_different_sizes() {
    let tiny = [1.0e-150, 3.0e-150, 2.0e-150, 5.0e-150, 4.0e-150];
    let huge = [2.0e150, 3.0e150, 1.0e150, 5.0e150, 4.5e150];
    for standardize in [false, true] {
        let got = run(&json!({ "columns": [tiny, huge], "standardize": standardize })).unwrap();
        let r = got["correlation"][0][1].as_f64().unwrap();
        assert!((r - 0.8).abs() < 0.2, "{r}");
        for i in 0..2 {
            let smc = got["omitted"][i]["smc"].as_f64().unwrap();
            assert!((smc - r * r).abs() < 1e-14, "{smc} against {}", r * r);
            let correlation = got["omitted"][i]["correlation"].as_f64().unwrap();
            assert!((correlation - r).abs() < 1e-14, "{correlation} against {r}");
        }
        assert!((got["sds"][0].as_f64().unwrap() / 1.5811388300841898e-150 - 1.0).abs() < 1e-14 || standardize);
    }
}
