//! Winters' method (P9), held to scripts/references/winters.py (mpmath at 40 digits): the Learn
//! article's compressor shipments, the e-Handbook's quarterly sales (section 6.4.3.6), the coffee
//! roastery of Help › Examples, seeded random series and the edges; the optimal weights to SciPy's
//! L-BFGS-B, more loosely, since both sides solve by iteration.

use serde_json::{Value, json};
use statlab_engine::winters::{WintersInput, winters};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/winters.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

/// The largest difference between what the engine gives and what the reference expects, relative
/// to the larger of the expected value and `floor` (`largest`, the values' size, for a residual),
/// over every value the reference gives.
fn worst(path: &str, got: &Value, expected: &Value, floor: f64, largest: f64, additive: bool, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, floor, largest, additive, out);
            }
        }
        Value::Array(items) => {
            if got.as_array().map(Vec::len) != Some(items.len()) {
                *out = (f64::INFINITY, format!("{path}: {} items against {}", got.as_array().map_or(0, Vec::len), items.len()));
                return;
            }
            for (i, item) in items.iter().enumerate() {
                worst(&format!("{path}[{i}]"), &got[i], item, floor, largest, additive, out);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let Some(have) = got.as_f64() else {
                *out = (f64::INFINITY, format!("{path}: missing, expected {want}"));
                return;
            };
            // A residual, a trend and an additive seasonal component are differences of numbers the
            // size of the values, so they are held to the values' size.
            // (A multiplicative seasonal component is a ratio near 1, held to its own size.)
            let differences: &[&str] = if additive { &["residuals", "trend", "seasonal"] } else { &["residuals", "trend"] };
            let floor = if differences.iter().any(|key| path.contains(key)) { floor.max(largest) } else { floor };
            let gap = (have - want).abs() / want.abs().max(floor).max(1e-300);
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {}
    }
}

fn run(input: &Value) -> Value {
    let input: WintersInput = serde_json::from_value(input.clone()).unwrap();
    winters(&input).unwrap()
}

/// The largest absolute value in the case's series.
fn largest(case: &Value) -> f64 {
    case["input"]["values"].as_array().unwrap().iter().filter_map(Value::as_f64).fold(0.0, |m, v| m.max(v.abs()))
}

#[test]
fn matches_the_reference_cases() {
    let cases = cases();
    assert!(cases.len() >= 30);
    for case in cases.iter().filter(|case| case["optimize"] != json!(true)) {
        let name = case["name"].as_str().unwrap();
        let got = run(&case["input"]);
        // A number near 0 is held to the size of the values. A billion off, the multiplicative
        // model, which cannot be shifted, divides by seasonal indices within 1e-7 of 1 each period,
        // and keeps about 8 digits of its errors: as many as doubles allow.
        let size = largest(case);
        let (floor, tolerance) = if name.contains("billion off, multiplicative") { (size * 1e-6, 1e-7) } else { (size * 1e-12, 1e-12) };
        let mut out = (0.0, String::new());
        worst("", &got, &case["output"], floor, size, case["input"]["model"] == json!("additive"), &mut out);
        assert!(out.0 < tolerance, "{name}: {}", out.1);
    }
}

#[test]
fn finds_the_optimal_weights() {
    let cases = cases();
    let optimized: Vec<&Value> = cases.iter().filter(|case| case["optimize"] == json!(true)).collect();
    assert!(optimized.len() >= 4);
    for case in optimized {
        let name = case["name"].as_str().unwrap();
        let mut input = case["input"].clone();
        input["optimize"] = json!(true);
        let got = run(&input);
        let want = &case["output"];
        for key in ["level", "trend", "seasonal"] {
            let (have, expected) = (got["weights"][key].as_f64().unwrap(), want["weights"][key].as_f64().unwrap());
            assert!((have - expected).abs() < 1e-5, "{name}: the {key} weight {have} against {expected}");
        }
        // The sum of squares is flat at its least: the engine's is the reference's to 10 digits, or less.
        let (have, expected) = (got["accuracy"]["msd"].as_f64().unwrap(), want["accuracy"]["msd"].as_f64().unwrap());
        assert!(have <= expected * (1.0 + 1e-10), "{name}: MSD {have} against {expected}");
        assert!((have - expected).abs() <= 1e-9 * expected, "{name}: MSD {have} against {expected}");
    }
}

#[test]
fn works_in_units_of_a_power_of_two() {
    // The same series scaled by 2^±600 gives the same results scaled, digit for digit.
    let values = [438.0, 592.0, 687.0, 351.0, 506.0, 684.0, 751.0, 428.0, 522.0, 699.0, 850.0, 446.0];
    for model in ["multiplicative", "additive"] {
        let base = run(&json!({ "values": values, "length": 4, "model": model, "forecasts": 4 }));
        for k in [-600, 600] {
            let scale = 2f64.powi(k);
            let scaled: Vec<f64> = values.iter().map(|v| v * scale).collect();
            let got = run(&json!({ "values": scaled, "length": 4, "model": model, "forecasts": 4 }));
            for key in ["level", "fits", "residuals"] {
                for (a, b) in got[key].as_array().unwrap().iter().zip(base[key].as_array().unwrap()) {
                    assert_eq!(a.as_f64().unwrap(), b.as_f64().unwrap() * scale, "{model} {key} at 2^{k}");
                }
            }
            assert_eq!(got["accuracy"]["mape"], base["accuracy"]["mape"]);
            assert_eq!(got["forecasts"][3]["upper"].as_f64().unwrap(), base["forecasts"][3]["upper"].as_f64().unwrap() * scale);
        }
    }
}

#[test]
fn runs_as_a_command() {
    let text = statlab_engine::run("stat.time-series.winters", r#"{"values": [1, 2, 3, 2, 2, 3, 4, 3], "length": 4, "model": "additive"}"#)
        .unwrap();
    let out: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(out["n"], 8);
    assert!(statlab_engine::COMMANDS.contains(&"stat.time-series.winters"));
}

#[test]
fn refuses_what_it_cannot_work_with() {
    let refuse = |input: Value, words: &str| {
        let input: WintersInput = serde_json::from_value(input).unwrap();
        let message = winters(&input).unwrap_err().to_string();
        assert!(message.contains(words), "{message}");
    };
    let base = |extra: Value| {
        let mut v = json!({ "values": [10, 14, 9, 12, 17, 11, 13, 19], "length": 4 });
        for (k, x) in extra.as_object().unwrap() {
            v[k] = x.clone();
        }
        v
    };
    refuse(base(json!({ "model": "both" })), "multiplicative or additive");
    refuse(base(json!({ "length": 1 })), "2 or more");
    refuse(base(json!({ "level": 1.5 })), "between 0 and 1");
    refuse(base(json!({ "seasonal": -0.1 })), "between 0 and 1");
    refuse(base(json!({ "confidence": 1.0 })), "between 0 and 100%");
    refuse(base(json!({ "forecasts": 10_001 })), "at most 10000 forecasts");
    refuse(base(json!({ "values": [10, null, 9, 12, 17, 11, 13, 19] })), "row 2 is empty");
    refuse(base(json!({ "values": [10, 14, 9, 12, 17, 11, 13] })), "two full seasons: 8 values");
    refuse(base(json!({ "values": [10, 14, 9, 0, 17, 11, 13, 19] })), "row 4 is not");
    refuse(base(json!({ "origin": 9 })), "from 1 to 8");
    refuse(base(json!({ "origin": 0 })), "from 1 to 8");
    refuse(base(json!({ "values": [400, 300, 200, 100, 1, 1, 1, 1] })), "falls to 0 or below");
    // Empty cells after the last value are left off, and an additive model takes 0 and below.
    let out = run(&base(json!({ "values": [10, 14, 9, 12, 17, 11, 13, 19, null, null], "model": "additive" })));
    assert_eq!(out["n"], 8);
    let out = run(&base(json!({ "values": [0, -4, 9, 12, 17, -11, 13, 19], "model": "additive" })));
    assert_eq!(out["accuracy"]["mape"].as_f64().is_some(), true);
}
