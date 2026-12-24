//! The OEE calculator (P5), held to scripts/references/oee.py (exact fractions): Nakajima's worked
//! example, the oee.com shift, the Learn article's press, a week of shifts with every loss and the
//! edges.

use serde_json::{Value, json};
use statlab_engine::oee::{OeeInput, oee};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/oee.json")).unwrap();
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
            // A loss that is a difference of two times is held against the larger of them.
            let scale = want.abs().max(1e-300).max(1e-6);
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
    let input: OeeInput = serde_json::from_value(input.clone()).unwrap();
    oee(&input).unwrap()
}

#[test]
fn matches_the_reference_cases() {
    let cases = cases();
    assert!(cases.len() >= 12);
    for case in &cases {
        let got = run(&case["input"]);
        let mut out = (0.0, String::new());
        worst("", &got, &case["output"], &mut out);
        assert!(out.0 < 1e-13, "{}: {}", case["name"], out.1);
    }
}

#[test]
fn reads_the_learn_articles_press() {
    let out = run(&json!({
        "planned": [450], "breakdowns": [25], "setups": [22], "smallStops": [18], "cycle": [0.5], "total": [700], "good": [672],
        "timeUnit": "minutes", "cycleUnit": "minutes"
    }));
    let o = &out["overall"];
    let pct = |key: &str| format!("{:.1}", o[key].as_f64().unwrap() * 100.0);
    assert_eq!([pct("availability"), pct("performance"), pct("quality"), pct("oee")], ["89.6", "86.8", "96.0", "74.7"]);
    assert_eq!(o["reducedSpeed"], 35.0);
    assert_eq!(o["fully"], 336.0);
    assert_eq!(o["run"], 403.0);
}

#[test]
fn refuses_what_it_cannot_work_with() {
    let refuse = |input: Value, words: &str| {
        let input: OeeInput = serde_json::from_value(input).unwrap();
        let message = oee(&input).unwrap_err().to_string();
        assert!(message.contains(words), "{message}");
    };
    let base = |extra: Value| {
        let mut v = json!({ "planned": [450], "cycle": [30], "total": [700], "good": [672] });
        for (k, x) in extra.as_object().unwrap() {
            v[k] = x.clone();
        }
        v
    };
    refuse(base(json!({ "timeUnit": "days" })), "seconds, minutes or hours");
    refuse(base(json!({ "downtime": [1], "setups": [2] })), "not both");
    refuse(base(json!({ "total": [700, 1] })), "same number of rows");
    refuse(base(json!({ "planned": [0] })), "In row 1, the planned time");
    refuse(base(json!({ "downtime": [-1] })), "a loss must be 0 or more");
    refuse(base(json!({ "downtime": [450] })), "whole planned time");
    refuse(base(json!({ "cycle": [0] })), "ideal cycle time");
    refuse(base(json!({ "total": [0], "good": [0] })), "total count");
    refuse(base(json!({ "good": [701] })), "good count");
    refuse(base(json!({ "startupRejects": [29] })), "startup rejects");
    refuse(base(json!({ "smallStops": [451] })), "small stops");
    refuse(base(json!({ "planned": [null] })), "at least one row");
    refuse(base(json!({ "cycle": [1e300], "total": [1e300] })), "too large");
}
