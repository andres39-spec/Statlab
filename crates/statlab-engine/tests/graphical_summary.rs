//! The graphical summary against the reference values of scripts/references/normality.py (mpmath,
//! from the definitions), with the tolerances v1's Python is held to
//! (src/analyses/graphicalSummary.python.test.ts), and its histogram bars and box.

use serde_json::Value;
use statlab_engine::graphical_summary::{GraphicalSummaryInput, SummaryColumn, SummaryOutput, graphical_summary};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/normality.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn relative(actual: f64, expected: f64) -> f64 {
    (actual - expected).abs() / expected.abs().max(1e-300)
}

fn summarize(values: Vec<Option<f64>>, decimals: u32, confidence: f64) -> SummaryOutput {
    let input = GraphicalSummaryInput { columns: vec![SummaryColumn { name: "X1".into(), values, decimals }], confidence };
    graphical_summary(&input).unwrap().0.remove(0).1
}

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
}

/// The decimals a column is recorded to, as v1's `dataDecimals` counts them (at most 10).
fn decimals(values: &[f64]) -> u32 {
    values
        .iter()
        .map(|v| {
            let text = format!("{v}");
            text.split_once('.').map_or(0, |(_, fraction)| fraction.len() as u32)
        })
        .max()
        .unwrap_or(0)
        .min(10)
}

#[test]
fn reproduces_the_reference_values() {
    let refs = references();
    for (name, case) in refs["cases"].as_object().unwrap() {
        let values = numbers(&case["values"]);
        let summary = summarize(values.iter().map(|v| Some(*v)).collect(), decimals(&values), 0.95);
        let s = &summary.stats;
        let at = |key: &str| case[key].as_f64().unwrap();
        assert_eq!(s.n, case["n"].as_u64().unwrap() as usize, "{name}");
        assert!(relative(s.mean, at("mean")) < 1e-12, "{name} mean");
        assert!(relative(s.stdev, at("stdev")) < 1e-11, "{name} stdev");
        assert!(relative(s.variance, at("variance")) < 1e-11, "{name} variance");
        assert!(relative(s.skewness, at("skewness")) < 1e-9, "{name} skewness");
        assert!(relative(s.kurtosis, at("kurtosis")) < 1e-9, "{name} kurtosis");
        assert_eq!(vec![s.q1, s.median, s.q3], numbers(&case["quartiles"]), "{name} quartiles");
        assert!(relative(s.a2, case["ad"]["a2"].as_f64().unwrap()) < 1e-9, "{name} A²");
        let p = case["ad"]["p"].as_f64().unwrap();
        if p < 0.005 {
            assert_eq!((s.p, summary.bound), (0.005, Some("<")), "{name}");
        } else {
            assert!(relative(s.p, p) < 1e-9, "{name} p");
        }
        let ci = |key: &str| numbers(&case[key]);
        assert!(relative(s.mean_lower, ci("ciMean")[0]) < 1e-11 && relative(s.mean_upper, ci("ciMean")[1]) < 1e-11, "{name} mean CI");
        assert!(relative(s.stdev_lower, ci("ciStdev")[0]) < 1e-10 && relative(s.stdev_upper, ci("ciStdev")[1]) < 1e-10, "{name} StDev CI");
        if case["ciMedian"].is_null() {
            assert!(s.median_lower.is_nan() && s.median_upper.is_nan(), "{name}");
        } else {
            let median = ci("ciMedian");
            assert!(relative(s.median_lower, median[0]) < 1e-11 && relative(s.median_upper, median[1]) < 1e-11, "{name} median CI");
        }
        // Every value is in exactly one bar.
        assert_eq!(summary.bins.counts.iter().sum::<u64>() as usize, s.n, "{name}");
    }
}

#[test]
fn interpolates_the_median_interval_as_hettmansperger_and_sheather_worked_by_hand() {
    // n = 20 at 95%: d = 6 (coverage 0.95861), d + 1 = 7 (0.88468), so λ = 0.23523.
    let summary = summarize((1..=20).map(|i| Some(i as f64)).collect(), 0, 0.95);
    let choose = |n: f64, k: u32| (1..=k).fold(1.0, |r, i| r * (n - k as f64 + i as f64) / i as f64);
    let coverage = |d: u32| 1.0 - 2.0 * (0..d).map(|j| choose(20.0, j)).sum::<f64>() / 2f64.powi(20);
    let share = (coverage(6) - 0.95) / (coverage(6) - coverage(7));
    let lambda = 14.0 * share / (6.0 + 8.0 * share);
    assert!((summary.stats.median_lower - (6.0 + lambda)).abs() < 1e-12);
    assert!((summary.stats.median_upper - (15.0 - lambda)).abs() < 1e-12);
    assert!((lambda - 0.23523).abs() < 1e-5);
}

#[test]
fn widens_the_intervals_with_the_confidence_level() {
    let values: Vec<Option<f64>> = numbers(&references()["cases"]["shaft"]["values"]).into_iter().map(Some).collect();
    let (ninety, ninety_nine) = (summarize(values.clone(), 3, 0.9).stats, summarize(values, 3, 0.99).stats);
    assert!(ninety_nine.mean_upper - ninety_nine.mean_lower > ninety.mean_upper - ninety.mean_lower);
}

#[test]
fn handles_empty_single_and_constant_columns() {
    let empty = summarize(vec![None, None], 0, 0.95);
    assert_eq!((empty.stats.n, empty.stats.missing), (0, 2));
    assert!(empty.bins.edges.is_empty() && empty.bins.counts.is_empty());
    let one = summarize(vec![Some(5.0)], 0, 0.95);
    assert_eq!(one.stats.mean, 5.0);
    assert!(one.stats.stdev.is_nan());
    assert_eq!(one.bins.counts, vec![1]);
    let same = summarize(vec![Some(3.0); 4], 0, 0.95);
    assert_eq!(same.stats.stdev, 0.0);
    assert!(same.stats.a2.is_nan() && same.stats.p.is_nan());
    assert_eq!(same.stats.whisker_low, 3.0);
}

#[test]
fn centres_bars_on_round_numbers_never_narrower_than_the_resolution() {
    let dice = summarize((0..60).map(|i| Some((i % 6 + 1) as f64)).collect(), 0, 0.95);
    assert_eq!(dice.bins.edges, vec![0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5]);
    assert_eq!(dice.bins.counts, vec![10; 6]);
}

#[test]
fn puts_a_value_on_an_edge_in_the_bar_to_its_right_and_the_top_value_in_the_last_bar() {
    let mut values: Vec<Option<f64>> = (0..98).map(|i| Some((i as f64 * 0.1 * 10.0).round() / 10.0)).collect();
    values.extend([Some(0.5), Some(9.9)]);
    let bins = summarize(values, 1, 0.95).bins;
    assert_eq!((bins.edges[0], bins.edges[1]), (-0.5, 0.5));
    assert_eq!(bins.counts[0], 5);
    assert_eq!(bins.counts.iter().sum::<u64>(), 100);
    assert!(*bins.edges.last().unwrap() >= 9.9);
}

#[test]
fn marks_outliers_beyond_one_and_a_half_iqr() {
    let row = summarize([10.0, 11.0, 12.0, 12.0, 13.0, 13.0, 13.0, 14.0, 14.0, 15.0, 30.0].map(Some).to_vec(), 0, 0.95);
    assert_eq!(row.outliers, vec![30.0]);
    assert_eq!((row.stats.whisker_low, row.stats.whisker_high), (10.0, 15.0));
}

#[test]
fn writes_the_result_the_script_returns() {
    let input = r#"{"columns": [{"name": "A", "values": [1, 2, 3, null, 7], "decimals": 0}], "confidence": 0.95}"#;
    let value: Value = serde_json::from_str(&statlab_engine::run("stat.basic.graphical-summary", input).unwrap()).unwrap();
    let mut keys: Vec<&str> = value["A"].as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["bins", "bound", "outliers", "stats"]);
    assert_eq!(value["A"]["stats"].as_object().unwrap().len(), 22);
    assert_eq!(value["A"]["stats"]["N*"], 1);
}
