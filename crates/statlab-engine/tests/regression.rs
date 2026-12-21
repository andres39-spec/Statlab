//! The fitted line plot against the reference values of scripts/references/regression.py
//! (mpmath to 50 digits): NIST's certified Norris and Pontius fits, the Learn article's clamp
//! force against torque, seeded data, replicates, a cubic on x a million off, values near 1e±200,
//! an exact line, the fewest observations, a point of leverage 1 and an outlier; and a flat
//! response, exactly.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/regression.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn fitted(input: &Value) -> Result<Value, String> {
    run("stat.regression.fitted-line", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

/// Values in the response's units, whose error is measured against the response's size.
const RESPONSE_UNITS: [&str; 9] = ["fit", "seFit", "ciLower", "ciUpper", "piLower", "piUpper", "fits", "residuals", "residual"];

/// Every number within 1e-12 of the reference (relative), or of the response's size for values
/// in its units, which cancel near a fit's points; nulls, booleans and texts alike.
fn agree(rust: &Value, reference: &Value, path: &str, scale: f64, units: bool) {
    match (rust, reference) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            let floor = if units { 1e-13 * scale } else { 0.0 };
            assert!((a - b).abs() <= 1e-12 * b.abs() + floor, "{path}: Rust {a}, reference {b}");
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: length");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                agree(a, b, &format!("{path}[{i}]"), scale, units);
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: keys {:?} against {:?}", a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
            for (key, b) in b {
                let a = a.get(key).unwrap_or_else(|| panic!("{path}.{key}: missing"));
                agree(a, b, &format!("{path}.{key}"), scale, units || RESPONSE_UNITS.contains(&key.as_str()));
            }
        }
        _ => assert_eq!(rust, reference, "{path}"),
    }
}

#[test]
fn reproduce_the_reference_cases() {
    for case in references()["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let out = fitted(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        let scale = case["input"]["y"].as_array().unwrap().iter().fold(0.0f64, |m, v| m.max(v.as_f64().unwrap().abs()));
        agree(&out, &case["output"], name, scale, false);
    }
}

#[test]
fn reproduce_the_learn_article() {
    let torque = [20, 20, 25, 25, 30, 30, 35, 35, 40, 40, 45, 45, 50, 50, 55, 55];
    let force = [9.6, 9.0, 12.2, 12.6, 15.6, 15.2, 17.0, 16.6, 20.9, 21.9, 22.3, 21.0, 23.5, 26.9, 27.4, 25.1];
    let out = fitted(&json!({"x": torque, "y": force, "degree": 1, "confidence": 0.95, "predict": [40]})).unwrap();
    let printed = |value: &Value, shown: f64, places: i32| {
        let value = value.as_f64().unwrap();
        assert!((value - shown).abs() <= 10f64.powi(-places) / 2.0 * (1.0 + 1e-9), "{value} against {shown}");
    };
    printed(&out["coefficients"][0]["coef"], 0.157, 3);
    printed(&out["coefficients"][1]["coef"], 0.4905, 4);
    printed(&out["s"], 1.202, 3);
    printed(&json!(100.0 * out["rSquared"].as_f64().unwrap()), 96.15, 2);
    printed(&out["regression"]["f"], 349.62, 2);
    printed(&out["predictions"][0]["piLower"], 17.11, 2);
    printed(&out["predictions"][0]["piUpper"], 22.44, 2);
    assert_eq!(out["predictions"][0]["extrapolated"], false);
}

#[test]
fn refuses_what_it_cannot_fit() {
    let bad = [
        (json!({"x": [1, 2, 3], "y": [1, 2, 3], "degree": 4, "confidence": 0.95}), "linear, quadratic or cubic"),
        (json!({"x": [1, 2, 3], "y": [1, 2], "degree": 1, "confidence": 0.95}), "same number"),
        (json!({"x": [1, 2], "y": [1, 2], "degree": 1, "confidence": 0.95}), "at least 3 observations"),
        (json!({"x": [1, 1, 2, 2, 2], "y": [1, 2, 3, 4, 5], "degree": 2, "confidence": 0.95}), "at least 3 different values"),
        (json!({"x": [1, 2, 3], "y": [1, 2, 3], "degree": 1, "confidence": 1.0}), "confidence level"),
    ];
    for (input, message) in bad {
        let error = fitted(&input).unwrap_err();
        assert!(error.contains(message), "{error}");
    }
}

#[test]
fn a_flat_response_has_no_slope() {
    let out = fitted(&json!({"x": [1, 2, 3, 4], "y": [2, 2, 2, 2], "degree": 1, "confidence": 0.95})).unwrap();
    assert_eq!(out["coefficients"][0]["coef"], 2.0);
    assert!(out["coefficients"][1]["coef"].as_f64().unwrap().abs() < 1e-30);
    assert_eq!(out["s"], 0.0);
    assert_eq!(out["rSquared"], Value::Null);
    assert_eq!(out["regression"]["f"], Value::Null);
    assert_eq!(out["coefficients"][1]["t"], Value::Null);
}

/// A flat response is its own constant exactly, even a value no power of two divides, a million off.
#[test]
fn a_flat_response_is_its_own_constant() {
    let x: Vec<f64> = (0..6).map(|i| 1e6 + 0.37 * i as f64).collect();
    let out: serde_json::Value = serde_json::from_str(
        &statlab_engine::run(
            "stat.regression.fitted-line",
            &serde_json::json!({"x": x, "y": vec![0.3; 6], "degree": 1, "confidence": 0.95, "predict": []}).to_string(),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(out["coefficients"][0]["coef"], 0.3, "{}", out["coefficients"]);
    assert_eq!(out["coefficients"][1]["coef"], 0.0);
    assert_eq!(out["s"], 0.0);
    assert!(out["coefficients"][1]["p"].is_null());
}
