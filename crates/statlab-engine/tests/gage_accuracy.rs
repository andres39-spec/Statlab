//! Gage linearity and bias and the type 1 gage study against the reference values of
//! scripts/references/gageAccuracy.py (mpmath to 40 digits, checked there against the Learn
//! articles' coating foils and air gauge), to 1e-12 of each value.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/gage-accuracy.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn agree(actual: &Value, expected: &Value, path: &str) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            // The range method's d₂ and d₃ in the reference come from double-precision quadrature,
            // about 1e-15 off, which a p-value of 1e-7 with t near 14 magnifies a few hundred times.
            let tolerance = if path.ends_with(".p") { 1e-11 } else { 1e-12 };
            assert!((a - e).abs() <= tolerance * e.abs().max(1e-300), "{path}: {a} against {e}");
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}");
            for (i, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{i}]"));
            }
        }
        (Value::Object(a), Value::Object(e)) => {
            assert_eq!(a.len(), e.len(), "{path}: {a:?} against {e:?}");
            for (key, e) in e {
                agree(&a[key], e, &format!("{path}.{key}"));
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

fn engine(command: &str, input: &Value) -> Result<Value, String> {
    run(command, &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

#[test]
fn linearity_and_bias_match_the_reference_cases() {
    let cases = references()["linearity"].as_array().unwrap().clone();
    assert!(cases.len() >= 10);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let out = engine("stat.quality.gage.linearity-bias", &case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        agree(&out, &case["expected"], name);
    }
}

#[test]
fn type_1_matches_the_reference_cases() {
    let cases = references()["type1"].as_array().unwrap().clone();
    assert!(cases.len() >= 9);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let out = engine("stat.quality.gage.type-1", &case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        agree(&out, &case["expected"], name);
    }
}

/// The Learn article's coating foils, to the digits it prints.
#[test]
fn linearity_reproduces_the_learn_article() {
    let foils = [
        (20.0, [20.8, 18.5, 20.0, 19.5, 19.6, 19.7]),
        (40.0, [39.2, 40.1, 39.8, 41.9, 40.3, 40.0]),
        (60.0, [60.5, 60.3, 60.1, 60.4, 60.8, 60.5]),
        (80.0, [81.5, 80.9, 81.0, 81.8, 81.3, 80.7]),
        (100.0, [101.3, 101.7, 102.4, 101.3, 101.3, 101.9]),
    ];
    let references: Vec<f64> = foils.iter().flat_map(|(r, v)| std::iter::repeat_n(*r, v.len())).collect();
    let readings: Vec<f64> = foils.iter().flat_map(|(_, v)| v.iter().copied()).collect();
    let out =
        engine("stat.quality.gage.linearity-bias", &json!({ "references": references, "readings": readings, "variation": 24 })).unwrap();
    let near = |value: &Value, shown: f64, places: i32| {
        let value = value.as_f64().unwrap();
        assert!((value - shown).abs() <= 0.5 * 10f64.powi(-places) + 1e-12, "{value} against {shown}");
    };
    near(&out["fit"]["intercept"], -0.838, 3);
    near(&out["fit"]["slope"], 0.02458, 5);
    near(&out["fit"]["seSlope"], 0.00373, 5);
    near(&out["fit"]["tSlope"], 6.60, 2);
    near(&out["fit"]["s"], 0.577, 3);
    near(&out["fit"]["rSquared"], 0.609, 3);
    for (level, bias) in out["levels"].as_array().unwrap().iter().zip([-0.317, 0.217, 0.433, 1.200, 1.650]) {
        near(&level["bias"], bias, 3);
    }
    near(&out["average"]["bias"], 0.637, 3);
    near(&out["band"][0]["lower"], -0.72, 2);
    near(&out["band"][0]["upper"], 0.03, 2);
    near(&out["percentLinearity"], 2.5, 1);
}

#[test]
fn refuses_what_it_cannot_work_out() {
    let linearity = |input: Value| engine("stat.quality.gage.linearity-bias", &input).unwrap_err();
    assert!(linearity(json!({ "references": [1, 1, 1], "readings": [1, 2, 3] })).contains("2 reference values"));
    assert!(linearity(json!({ "references": [1, 2], "readings": [1, 2] })).contains("3 readings"));
    assert!(linearity(json!({ "references": [1, 2, 3], "readings": [1, 2] })).contains("its reference"));
    assert!(linearity(json!({ "references": [1, 2, 3], "readings": [1, 2, 3], "variation": 0 })).contains("process variation"));
    assert!(linearity(json!({ "references": [-1.7e308, 2, 3], "readings": [1.7e308, 2, 3] })).contains("largest number"));
    let type1 = |input: Value| engine("stat.quality.gage.type-1", &input).unwrap_err();
    assert!(type1(json!({ "values": [1], "reference": 1, "tolerance": 1 })).contains("at least 2"));
    assert!(type1(json!({ "values": [1, 2], "reference": 1, "tolerance": 0 })).contains("tolerance"));
    assert!(type1(json!({ "values": [1, 2], "reference": 1, "tolerance": 1, "percent": 120 })).contains("percentage"));
    assert!(type1(json!({ "values": [1, 2], "reference": 1, "tolerance": 1, "multiplier": -6 })).contains("standard deviations"));
    assert!(type1(json!({ "values": [1, 2], "reference": 1, "tolerance": 1, "resolution": 0 })).contains("resolution"));
}

/// Values near 1e±200 give the same digits as ordinary ones scaled, since they are worked in units
/// of a power of two.
#[test]
fn values_far_from_one_keep_their_digits() {
    // Scaled by 2^±660 the values have no short decimal digits, so their differences from the
    // reference are rounded at a different place: a bias some 10⁴ times smaller than the values
    // keeps about 12 digits of it, so the scaled runs are held to 1e-9 rather than 1e-12.
    let agree = |actual: &Value, expected: &Value, path: &str| {
        let (a, e) = (actual.as_f64().unwrap(), expected.as_f64().unwrap());
        assert!((a - e).abs() <= 1e-9 * e.abs(), "{path}: {a} against {e}");
    };
    let values = [25.0035, 25.0030, 25.0030, 25.0010, 25.0045, 25.0040, 25.0030, 25.0040, 25.0035, 25.0030];
    let plain = engine("stat.quality.gage.type-1", &json!({ "values": values, "reference": 25.002, "tolerance": 0.04 })).unwrap();
    for scale in [2f64.powi(660), 2f64.powi(-660)] {
        let scaled: Vec<f64> = values.iter().map(|v| v * scale).collect();
        let out = engine("stat.quality.gage.type-1", &json!({ "values": scaled, "reference": 25.002 * scale, "tolerance": 0.04 * scale }))
            .unwrap();
        for key in ["cg", "cgk", "t", "p"] {
            agree(&out[key], &plain[key], key);
        }
        agree(&json!(out["sd"].as_f64().unwrap() / scale), &plain["sd"], "sd");
    }
    let references = [2.0, 2.0, 2.0, 4.0, 4.0, 4.0, 6.0, 6.0, 6.0];
    let readings = [2.01, 2.03, 2.02, 4.06, 4.04, 4.05, 6.09, 6.07, 6.1];
    let plain = engine("stat.quality.gage.linearity-bias", &json!({ "references": references, "readings": readings })).unwrap();
    for scale in [2f64.powi(660), 2f64.powi(-660)] {
        let r: Vec<f64> = references.iter().map(|v| v * scale).collect();
        let y: Vec<f64> = readings.iter().map(|v| v * scale).collect();
        let out = engine("stat.quality.gage.linearity-bias", &json!({ "references": r, "readings": y })).unwrap();
        agree(&out["fit"]["slope"], &plain["fit"]["slope"], "slope");
        agree(&out["fit"]["tSlope"], &plain["fit"]["tSlope"], "tSlope");
        agree(&out["fit"]["rSquared"], &plain["fit"]["rSquared"], "rSquared");
        agree(&json!(out["fit"]["s"].as_f64().unwrap() / scale), &plain["fit"]["s"], "s");
    }
}

#[test]
fn biases_are_worked_as_the_values_are_written() {
    // 24.981 − 24.98 is 0.001 on paper; the doubles' own difference is 0.0010000000000012, so
    // without decimal differences the level at 24.98 would show a bias of about 6e-16, not 0.
    let references = [24.98, 24.98, 24.98, 25.0, 25.0, 25.0];
    let readings = [24.981, 24.978, 24.981, 25.002, 25.0, 25.001];
    let out = engine("stat.quality.gage.linearity-bias", &json!({ "references": references, "readings": readings })).unwrap();
    assert_eq!(out["levels"][0]["bias"].as_f64(), Some(0.0));
    assert_eq!(out["levels"][0]["t"].as_f64(), Some(0.0));
    assert_eq!(out["levels"][1]["bias"].as_f64(), Some(0.001));
    let out =
        engine("stat.quality.gage.type-1", &json!({ "values": [25.001, 24.999, 25.0], "reference": 25.0, "tolerance": 0.1 })).unwrap();
    assert_eq!(out["bias"].as_f64(), Some(0.0));
    assert_eq!(out["mean"].as_f64(), Some(25.0));
}
