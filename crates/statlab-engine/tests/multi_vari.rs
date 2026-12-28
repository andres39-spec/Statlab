//! The multi-vari chart and the variability chart (P5), held to scripts/references/multiVari.py
//! (exact fractions and mpmath at 40 digits): the Learn articles' lathe shafts and juice fillers,
//! one to four factors, nested and crossed models, unbalanced data and the edges.

use serde_json::{Value, json};
use statlab_engine::multi_vari::{MultiVariInput, VariabilityInput, multi_vari, variability};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/multi-vari.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

/// The largest relative difference between what the engine gives and what the reference expects,
/// with the path where it falls. The sums of squares and components are held against the total
/// of the components, since one that is 0 in exact arithmetic comes out as rounding.
fn worst(path: &str, got: &Value, expected: &Value, scale: f64, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, scale, out);
            }
        }
        Value::Array(items) => {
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
            let size = if path.contains("components") && !path.ends_with(".df") {
                if path.ends_with("share") { 1.0 } else { want.abs().max(scale) }
            } else {
                want.abs().max(1e-300)
            };
            let gap = (have - want).abs() / size;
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
    if case["command"] == "multiVari" {
        let input: MultiVariInput = serde_json::from_value(case["input"].clone()).unwrap();
        serde_json::to_value(multi_vari(&input).unwrap()).unwrap()
    } else {
        let input: VariabilityInput = serde_json::from_value(case["input"].clone()).unwrap();
        serde_json::to_value(variability(&input).unwrap()).unwrap()
    }
}

#[test]
fn every_case_agrees_with_the_reference() {
    let cases = cases();
    assert!(cases.len() >= 25);
    for case in &cases {
        let got = run(case);
        let scale = case["output"]["components"]["total"].as_f64().unwrap_or(0.0) * 1e-3;
        let mut out = (0.0, String::new());
        worst("", &got, &case["output"], scale, &mut out);
        // A billion off, the values themselves carry 1e-7 of rounding in their last digits.
        let allowed = if case["name"].as_str().unwrap().contains("billion") { 1e-9 } else { 1e-12 };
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
    // The lathe's shafts: within-piece 0.0135 mm, piece-to-piece 0.0041 and time-to-time 0.0012.
    let lathe = find("The lathe shafts (the Learn article)");
    assert_eq!(round(&lathe["families"][2]["range"], 4), 0.0135);
    assert_eq!(round(&lathe["families"][1]["range"], 4), 0.0041);
    assert_eq!(round(&lathe["families"][0]["range"], 4), 0.0012);
    // The juice fillers: filler means 500.91 and 501.72 mL, all 30 bottles 0.83 mL, nozzle 3 of
    // filler 2 1.42 mL against 0.29 mL.
    let fill = find("The juice fillers (the Learn article)");
    assert_eq!(round(&fill["groups"][0][0]["mean"], 2), 500.91);
    assert_eq!(round(&fill["groups"][0][1]["mean"], 2), 501.72);
    assert_eq!(round(&fill["sd"], 2), 0.83);
    assert_eq!(round(&fill["cells"][5]["sd"], 2), 1.42);
    assert_eq!(round(&fill["cells"][0]["sd"], 2), 0.29);
    assert_eq!(round(&fill["cells"][5]["mean"], 2), 502.56);
}

#[test]
fn refuses_what_it_cannot_work_out() {
    let mv = |input: Value| multi_vari(&serde_json::from_value::<MultiVariInput>(input).unwrap()).unwrap_err().to_string();
    assert!(mv(json!({ "levels": [], "rows": [], "values": [] })).contains("1 to 4 factors"));
    assert!(mv(json!({ "levels": [2, 2, 2, 2, 2], "rows": [], "values": [] })).contains("1 to 4 factors"));
    assert!(mv(json!({ "levels": [2], "rows": [[0]], "values": [] })).contains("each value's level"));
    assert!(mv(json!({ "levels": [2], "rows": [[2]], "values": [1.0] })).contains("each value's level"));
    assert!(mv(json!({ "levels": [2], "rows": [], "values": [] })).contains("at least one value"));
    assert!(mv(json!({ "levels": [2], "rows": [[0]], "values": [1.0], "center": "mode" })).contains("mean or median"));
    assert!(mv(json!({ "levels": [101], "rows": [[0]], "values": [1.0] })).contains("levels a factor"));
    let vc = |input: Value| variability(&serde_json::from_value::<VariabilityInput>(input).unwrap()).unwrap_err().to_string();
    assert!(vc(json!({ "levels": [2], "rows": [[0]], "values": [1.0], "model": "mixed" })).contains("nested or crossed"));
    // One value of one level: nothing left for an error.
    let one = multi_vari(&serde_json::from_value(json!({ "levels": [1], "rows": [[0]], "values": [3.0] })).unwrap()).unwrap();
    assert_eq!(one.missing.as_deref(), Some("noError"));
    assert!(one.sd.is_none());
}
