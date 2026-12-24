//! Pre-Control (P5), held to scripts/references/preControl.py (mpmath at 30 digits, rule sequences
//! traced by hand): the Learn article's shafts and table of chances, every decision, one limit,
//! missing readings and the edges.

use serde_json::{Value, json};
use statlab_engine::pre_control::{PreControlInput, pre_control};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/pre-control.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

/// The largest relative difference between what the engine gives and what the reference expects,
/// over every value the reference gives, with the path where it falls; a text, a flag or a missing
/// value that differs is infinitely far.
fn worst(path: &str, got: &Value, expected: &Value, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, out);
            }
        }
        Value::Array(items) => {
            if got.as_array().map(Vec::len) != Some(items.len()) {
                *out = (f64::INFINITY, format!("{path}: {} items against {}", got.as_array().map_or(0, Vec::len), items.len()));
                return;
            }
            for (i, item) in items.iter().enumerate() {
                worst(&format!("{path}[{i}]"), &got[i], item, out);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let Some(have) = got.as_f64() else {
                *out = (f64::INFINITY, format!("{path}: missing, expected {want}"));
                return;
            };
            // A chance near 1 is held against 1 (1 − p keeps the doubles' own rounding).
            let scale = if path.contains(".p") { want.abs().max(1e-300).max(if want > 0.5 { 1.0 } else { 0.0 }) } else { want.abs().max(1e-300) };
            let gap = (have - want).abs() / scale;
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::Bool(want) if got.as_bool() != Some(*want) => *out = (f64::INFINITY, format!("{path}: {got} against {want}")),
        Value::String(want) if got.as_str() != Some(want.as_str()) => {
            *out = (f64::INFINITY, format!("{path}: {got} against {want}"))
        }
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {}
    }
}

fn run(input: &Value) -> Value {
    let input: PreControlInput = serde_json::from_value(input.clone()).unwrap();
    pre_control(&input).unwrap()
}

#[test]
fn matches_the_reference_cases() {
    let cases = cases();
    assert!(cases.len() >= 15);
    for case in &cases {
        let got = run(&case["input"]);
        let mut out = (0.0, String::new());
        worst("", &got, &case["output"], &mut out);
        // Each chance is a difference of Φ at points rounded from the limits and readings, so it
        // keeps about 13 digits of itself where it is small.
        assert!(out.0 < 1e-13, "{}: {}", case["name"], out.1);
    }
}

#[test]
fn traces_the_learn_articles_log() {
    let shafts = [
        12.036, 12.021, 12.008, 11.992, 12.017, 12.004, 12.011, 11.994, 12.019, 12.034, 12.025, 12.016, 12.038, 12.044, 12.002,
        11.996, 12.009, 11.989, 12.005, 11.998, 12.007,
    ];
    let out = run(&json!({ "readings": shafts, "lsl": 11.94, "usl": 12.06 }));
    let decisions: Vec<&str> = out["steps"].as_array().unwrap().iter().map(|s| s["decision"].as_str().unwrap()).collect();
    assert_eq!(
        decisions,
        [
            "restart",
            "count",
            "count",
            "count",
            "count",
            "qualified",
            "continue",
            "continue",
            "continue",
            "adjust",
            "count",
            "count",
            "count",
            "count",
            "qualified",
            "continue"
        ]
    );
    assert_eq!(out["steps"][9]["side"], "high");
    assert_eq!(out["steps"][9]["readings"], json!([12, 13]));
    assert_eq!(out["pairsBetween"], 4.0);
    assert!((out["lowerLine"].as_f64().unwrap() - 11.97).abs() < 1e-12);
    // The article's table: Cp 1.00 gives 86.6% green, a pair calls for action 2.25% of the time.
    let row = &out["table"][0];
    assert_eq!(format!("{:.1}", row["pGreen"].as_f64().unwrap() * 100.0), "86.6");
    assert_eq!(format!("{:.2}", (1.0 - row["pContinue"].as_f64().unwrap()) * 100.0), "2.25");
    assert_eq!(format!("{:.1}", row["pQualify"].as_f64().unwrap() * 100.0), "48.8");
}

#[test]
fn refuses_what_it_cannot_work_with() {
    let refuse = |input: Value, words: &str| {
        let input: PreControlInput = serde_json::from_value(input).unwrap();
        let message = pre_control(&input).unwrap_err().to_string();
        assert!(message.contains(words), "{message}");
    };
    refuse(json!({ "readings": [1.0] }), "at least one specification limit");
    refuse(json!({ "readings": [1.0], "lsl": 2, "usl": 1 }), "below the upper");
    refuse(json!({ "readings": [1.0], "lsl": 0, "usl": 2, "target": 1 }), "leave the target out");
    refuse(json!({ "readings": [1.0], "usl": -1 }), "must be below it");
    refuse(json!({ "readings": [1.0], "lsl": 1 }), "give a target above it");
    refuse(json!({ "readings": [null, null], "lsl": 0, "usl": 2 }), "at least one reading");
    refuse(json!({ "readings": [1.0], "lsl": -1e308, "usl": 1.7e308 }), "too wide");
}
