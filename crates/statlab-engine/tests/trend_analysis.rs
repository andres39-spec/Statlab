//! Trend analysis (P9), held to scripts/references/trendAnalysis.py (exact fractions for the
//! linear and quadratic trends, mpmath at 50 digits for the exponential growth and the S-curve,
//! fitted by nonlinear least squares): the Learn article's fasteners by each model, the census of
//! the United States by the S-curve, seeded series and the edges.

use serde_json::{Value, json};
use statlab_engine::trend_analysis::{TrendInput, power_of_ten, trend_analysis};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/trend-analysis.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

/// The largest difference between what the engine gives and what the reference expects, relative
/// to the value or, for a residual or forecast error, to `scale` (the largest value in the
/// series: a residual is a difference of two values of that size); a text, a flag or a missing
/// value that differs is infinitely far.
fn worst(path: &str, got: &Value, expected: &Value, scale: f64, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, scale, out);
            }
        }
        Value::Array(items) => {
            if got.as_array().map(Vec::len) != Some(items.len()) {
                *out = (f64::INFINITY, format!("{path}: {} items against {}", got.as_array().map_or(0, Vec::len), items.len()));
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
            let size = if path.contains("residuals") || path.contains(".mad") {
                want.abs().max(scale * 1e-3)
            } else if path.contains(".msd") {
                want.abs().max(scale * scale * 1e-6)
            } else if path.contains(".coefficients") {
                // A coefficient of 0 (a flat series) is held against the data's size.
                want.abs().max(scale * 1e-9)
            } else if path.contains(".growth") {
                want.abs().max(1e-6)
            } else if path.contains(".mape") {
                want.abs().max(1e-2)
            } else {
                want.abs()
            };
            let gap = if want == have { 0.0 } else { (have - want).abs() / size.max(1e-300) };
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::Bool(want) if got.as_bool() != Some(*want) => *out = (f64::INFINITY, format!("{path}: {got} against {want}")),
        Value::String(want) if got.as_str() != Some(want.as_str()) => *out = (f64::INFINITY, format!("{path}: {got} against {want}")),
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {}
    }
}

fn run(input: &Value) -> Value {
    let input: TrendInput = serde_json::from_value(input.clone()).unwrap();
    trend_analysis(&input).unwrap()
}

#[test]
fn matches_the_reference_cases() {
    let cases = cases();
    assert!(cases.len() >= 40);
    let mut report = Vec::new();
    for case in &cases {
        let got = run(&case["input"]);
        let scale = case["input"]["values"].as_array().unwrap().iter().filter_map(Value::as_f64).fold(0.0f64, |m, v| m.max(v.abs()));
        let mut out = (0.0, String::new());
        worst("", &got, &case["output"], scale, &mut out);
        report.push(format!("{:e} {}: {}", out.0, case["name"], out.1));
        // The linear and quadratic trends are exact solves; the curves are solved by Gauss-Newton
        // to the point where a step is rounding, so they keep about 12 digits.
        let tolerance = if matches!(case["input"]["model"].as_str(), Some("linear" | "quadratic")) { 1e-12 } else { 1e-12 };
        if out.0 >= tolerance {
            report.push(format!("FAILED {}", case["name"]));
        }
    }
    eprintln!("{}", report.join("\n"));
    assert!(!report.iter().any(|line| line.starts_with("FAILED")));
}


fn attempt(input: Value) -> Result<Value, String> {
    let input: TrendInput = serde_json::from_value(input).unwrap();
    trend_analysis(&input).map_err(|e| e.to_string())
}

#[test]
fn refuses_what_it_cannot_work_with() {
    let refuse = |input: Value, words: &str| {
        let message = attempt(input).unwrap_err();
        assert!(message.contains(words), "{message}");
    };
    refuse(json!({ "values": [1, 2, 3], "model": "cubic" }), "linear, quadratic");
    refuse(json!({ "values": [1, 2, 3], "model": "linear", "forecasts": 1.5 }), "whole number");
    refuse(json!({ "values": [1, 2, 3], "model": "linear", "forecasts": 1001 }), "at most 1000 forecasts");
    refuse(json!({ "values": [1, 2, 3], "model": "linear", "origin": 4 }), "row from 1 to 3");
    refuse(json!({ "values": [1, 2, null, null], "model": "linear" }), "at least 3 values");
    refuse(json!({ "values": [1, 2, 3], "model": "quadratic" }), "at least 4 values");
    refuse(json!({ "values": [1, 2, 3, 4, 5], "model": "linear", "origin": 2 }), "at least 3 values");
    refuse(json!({ "values": [1, 0, 3], "model": "exponential" }), "every value above 0");
    refuse(json!({ "values": [1, 2, -3, 4], "model": "scurve" }), "every value above 0");
    refuse(json!({ "values": [5, 5, 5, 5, 5], "model": "scurve" }), "S-curve has no best fit");
}

#[test]
fn takes_10_to_the_a_at_or_above_the_largest_value() {
    assert_eq!(power_of_ten(1000.0), 3);
    assert_eq!(power_of_ten(1000.0000000000001), 4);
    assert_eq!(power_of_ten(999.9), 3);
    assert_eq!(power_of_ten(0.001), -3);
    assert_eq!(power_of_ten(1.5e-150), -149);
    assert_eq!(power_of_ten(1.7e308), 309);
}

