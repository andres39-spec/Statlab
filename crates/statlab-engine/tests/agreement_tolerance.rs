//! The measurement agreement plot and the realistic tolerance parallelogram (P5), held to
//! scripts/references/agreementTolerance.py (exact fractions and mpmath at 40 digits): the Learn
//! articles' extruded tubes and nickel plating, every band, falling and flat lines and the edges.

use serde_json::{Value, json};
use statlab_engine::measurement_agreement::{AgreementInput, measurement_agreement};
use statlab_engine::tolerance_parallelogram::{ParallelogramInput, tolerance_parallelogram};

fn cases() -> Vec<Value> {
    let text =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/agreement-tolerance.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

/// The largest relative difference between what the engine gives and what the reference expects.
/// A mean difference and its interval's ends are held against the differences' spread, since the
/// bias can be 0 in exact arithmetic.
fn worst(path: &str, got: &Value, expected: &Value, spread: f64, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, spread, out);
            }
        }
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                worst(&format!("{path}[{i}]"), &got[i], item, spread, out);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let Some(have) = got.as_f64() else {
                *out = (f64::INFINITY, format!("{path}: missing, expected {want}"));
                return;
            };
            let floor = if ["bias", "biasLower", "biasUpper", "t", "vLow", "vHigh"].iter().any(|key| path.ends_with(key)) {
                spread
            } else {
                1e-300
            };
            let gap = (have - want).abs() / want.abs().max(floor);
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::Bool(want) if got.as_bool() != Some(*want) => *out = (f64::INFINITY, format!("{path}: {got} against {want}")),
        Value::String(want) if got.as_str() != Some(want) => *out = (f64::INFINITY, format!("{path}: {got} against {want}")),
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {}
    }
}

fn run(case: &Value) -> Value {
    if case["command"] == "agreement" {
        let input: AgreementInput = serde_json::from_value(case["input"].clone()).unwrap();
        serde_json::to_value(measurement_agreement(&input).unwrap()).unwrap()
    } else {
        let input: ParallelogramInput = serde_json::from_value(case["input"].clone()).unwrap();
        serde_json::to_value(tolerance_parallelogram(&input).unwrap()).unwrap()
    }
}

#[test]
fn every_case_agrees_with_the_reference() {
    let cases = cases();
    assert!(cases.len() >= 23);
    for case in &cases {
        let got = run(case);
        let output = &case["output"];
        let spread = output["sdDifference"].as_f64().map_or(1e-300, |s| s.max(1e-300));
        let mut out = (0.0, String::new());
        worst("", &got, output, spread, &mut out);
        // A billion off, the readings themselves carry 1e-7 of rounding in their last digits.
        let allowed = if case["name"].as_str().unwrap().contains("billion") { 1e-8 } else { 1e-12 };
        assert!(out.0 <= allowed, "{}: {}", case["name"], out.1);
    }
}

fn find(name: &str) -> Value {
    let case = cases().into_iter().find(|case| case["name"].as_str().unwrap().starts_with(name)).unwrap();
    run(&case)
}

fn round(v: &Value, digits: i32) -> f64 {
    let scale = 10f64.powi(digits);
    (v.as_f64().unwrap() * scale).round() / scale
}

#[test]
fn the_learn_articles_numbers() {
    // The tubes: L = 0.523 mm, W = 0.042 mm, L/W = 12.3; measurement 0.0159 mm, parts 0.118 mm,
    // the mean difference +0.002 mm.
    let tubes = find("The extruded tubes");
    assert_eq!(round(&tubes["rangeP"], 3), 0.523);
    assert_eq!(round(&tubes["rangeM"], 3), 0.042);
    assert_eq!(round(&tubes["ratio"], 1), 12.3);
    assert_eq!(round(&tubes["sigmaM"], 4), 0.0159);
    assert_eq!(round(&tubes["sigmaP"], 3), 0.118);
    assert_eq!(round(&tubes["bias"], 3), 0.002);
    assert_eq!(tubes["passes"], true);
    // The plating: thickness = 2.054 + 2.944 × current density, s 0.200 µm, R² 0.982; at ±3s the
    // tolerance is 2.22 to 3.17 A/dm², enclosing every point (largest residual 0.32) 2.13 to 3.27.
    let plating = find("The nickel plating");
    assert_eq!(round(&plating["intercept"], 3), 2.054);
    assert_eq!(round(&plating["slope"], 3), 2.944);
    assert_eq!(round(&plating["s"], 3), 0.2);
    assert_eq!(round(&plating["rSq"], 3), 0.982);
    assert_eq!(round(&plating["low"], 2), 2.22);
    assert_eq!(round(&plating["high"], 2), 3.17);
    let enclose = find("The plating, the band enclosing");
    assert_eq!(round(&enclose["maxResidual"], 2), 0.32);
    assert_eq!(round(&enclose["low"], 2), 2.13);
    assert_eq!(round(&enclose["high"], 2), 3.27);
}

#[test]
fn refuses_what_it_cannot_work_out() {
    let agree = |input: Value| measurement_agreement(&serde_json::from_value::<AgreementInput>(input).unwrap()).unwrap_err().to_string();
    assert!(agree(json!({ "first": [1.0, 2.0, 3.0], "second": [1.0, 2.0] })).contains("two readings"));
    assert!(agree(json!({ "first": [1.0, 2.0], "second": [1.0, 2.0] })).contains("at least 3"));
    assert!(agree(json!({ "first": [1.0, 2.0, 1e200], "second": [1.0, 2.0, 3.0] })).contains("1e150"));
    assert!(agree(json!({ "first": [1.0, 2.0, 3.0], "second": [1.0, 2.0, 3.0], "band": "oval" })).contains("band"));
    assert!(agree(json!({ "first": [1.0, 2.0, 3.0], "second": [1.0, 2.0, 3.0], "level": 1.0 })).contains("confidence level"));
    assert!(agree(json!({ "first": [1.0, 2.0, 3.0], "second": [1.0, 2.0, 3.0], "guide": 0.0 })).contains("guide"));
    let tol =
        |input: Value| tolerance_parallelogram(&serde_json::from_value::<ParallelogramInput>(input).unwrap()).unwrap_err().to_string();
    let x = json!([1.0, 2.0, 3.0]);
    assert!(tol(json!({ "x": x, "y": [1.0, 2.0], "usl": 3 })).contains("an output for each"));
    assert!(tol(json!({ "x": [1.0, 2.0], "y": [1.0, 2.0], "usl": 3 })).contains("at least 3"));
    assert!(tol(json!({ "x": x, "y": [1.0, 2.0, 3.0] })).contains("specification limit"));
    assert!(tol(json!({ "x": x, "y": [1.0, 2.0, 3.0], "lsl": 3, "usl": 2 })).contains("below the upper"));
    assert!(tol(json!({ "x": [2.0, 2.0, 2.0], "y": [1.0, 2.0, 3.0], "usl": 3 })).contains("more than one value"));
    assert!(tol(json!({ "x": x, "y": [1.0, 2.0, 3.0], "usl": 3, "band": "sigma", "k": 0 })).contains("above 0"));
    assert!(tol(json!({ "x": x, "y": [1.0, 2.0, 3.0], "usl": 3, "band": "ellipse" })).contains("band is"));
}
