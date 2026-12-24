//! Components search and variables search (P5), held to scripts/references/dominantSearch.py (exact
//! fractions and mpmath at 40 digits): the Learn articles' gear pumps and pouch seals, every verdict,
//! the factorial and the edges.

use serde_json::{Value, json};
use statlab_engine::dominant_search::{SearchInput, search};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/dominant-search.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

/// The largest relative difference between the engine and the reference, with where it falls.
fn worst(path: &str, got: &Value, expected: &Value, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, out);
            }
        }
        Value::Array(items) => {
            if got.as_array().map(Vec::len) != Some(items.len()) {
                *out = (f64::INFINITY, format!("{path}: {got} against {expected}"));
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
            // An effect is a difference of cell means rounded to doubles, so one near 0 (an
            // interaction of 0.0036 among results near 25) and its t are held against 1.
            let floor = if path.ends_with(".effect") || path.ends_with(".t") { 1.0 } else { 1e-3 };
            let gap = (have - want).abs() / want.abs().max(floor);
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::String(want) if got.as_str() != Some(want) => *out = (f64::INFINITY, format!("{path}: {got} against {want}")),
        Value::Bool(want) if got.as_bool() != Some(*want) => *out = (f64::INFINITY, format!("{path}: {got} against {want}")),
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {}
    }
}

fn run(case: &Value) -> Value {
    let input: SearchInput = serde_json::from_value(case["input"].clone()).unwrap();
    search(&input).unwrap()
}

#[test]
fn every_case_agrees_with_the_reference() {
    let cases = cases();
    assert!(cases.len() >= 14);
    for case in &cases {
        let got = run(case);
        let mut out = (0.0, String::new());
        worst("", &got, &case["output"], &mut out);
        // A billion off, the readings as doubles are up to 6e-8 from the decimals the reference
        // takes, which moves a range of 0.04 by a few parts in a million.
        let allowed = if case["name"].as_str().unwrap().contains("billion") { 1e-5 } else { 1e-13 };
        assert!(out.0 <= allowed, "{}: {}", case["name"], out.1);
    }
}

fn find(name: &str) -> Value {
    run(&cases().into_iter().find(|case| case["name"].as_str().unwrap().starts_with(name)).unwrap())
}

fn round(v: &Value, digits: i32) -> f64 {
    let scale = 10f64.powi(digits);
    (v.as_f64().unwrap() * scale).round() / scale
}

#[test]
fn the_gear_pumps_read_as_the_article_prints_them() {
    let out = find("The gear pumps");
    assert_eq!(round(&out["bigD"], 2), 0.49);
    assert_eq!(round(&out["smallD"], 2), 0.04);
    assert_eq!(round(&out["ratio"], 2), 12.25);
    assert_eq!(round(&out["d2"], 2), 1.81);
    assert_eq!(round(&out["t"], 3), 2.776);
    assert_eq!(round(&out["halfWidth"], 4), 0.0615);
    assert_eq!(round(&out["bestLimits"][0], 3), 4.758);
    assert_eq!(round(&out["bestLimits"][1], 3), 4.882);
    assert_eq!(round(&out["worstLimits"][0], 3), 4.268);
    assert_eq!(round(&out["worstLimits"][1], 3), 4.392);
    assert_eq!(out["passes"], true);
    assert_eq!(out["items"], json!(["Relief valve", "Shaft seal", "Idler gear", "End cover", "Housing", "Drive gear and shaft"]));
    assert_eq!(out["important"], json!([2, 3]));
    assert_eq!(out["swaps"][6]["verdict"], "dominant");
    let effects = out["factorial"]["effects"].as_array().unwrap();
    assert_eq!(round(&effects[0]["effect"], 4), 0.1869);
    assert_eq!(round(&effects[1]["effect"], 4), 0.2919);
    assert_eq!(round(&effects[2]["effect"], 4), -0.0019);
    assert!(effects[2]["p"].as_f64().unwrap() > 0.8);
}

#[test]
fn the_pouch_seals_clear_every_suspect_but_c_and_e() {
    let out = find("The pouch seals");
    assert_eq!(round(&out["bigD"], 1), 8.2);
    assert_eq!(round(&out["smallD"], 2), 0.65);
    assert_eq!(round(&out["halfWidth"], 2), 1.00);
    assert_eq!(out["items"][2], "C");
    assert_eq!(out["important"], json!([2, 4]));
    let effects = out["factorial"]["effects"].as_array().unwrap();
    assert_eq!(round(&effects[0]["effect"], 2), 2.24);
    assert_eq!(round(&effects[1]["effect"], 2), 5.80);
}

#[test]
fn bad_runs_are_refused_with_what_to_do() {
    let refuse =
        |runs: Value| search(&serde_json::from_value(json!({ "kind": "components", "runs": runs })).unwrap()).unwrap_err().to_string();
    assert!(refuse(json!([{ "stage": 1, "best": 1, "worst": 0 }])).contains("Stage 1 needs"));
    assert!(refuse(json!([{ "stage": 4, "best": 1, "worst": 0 }])).contains("stage must be"));
    assert!(refuse(json!([{ "stage": 1, "best": 1, "worst": null }, { "stage": 1, "best": 1, "worst": 0 }])).contains("both results"));
    assert!(
        refuse(json!([{ "stage": 1, "best": 1, "worst": 0 }, { "stage": 1, "best": 1.1, "worst": 0.1 }, { "stage": 2, "name": " ", "best": 1, "worst": 0 }]))
            .contains("needs the name")
    );
    assert!(
        refuse(json!([{ "stage": 1, "best": 1e308, "worst": -1e308 }, { "stage": 1, "best": 1e308, "worst": -1e308 }]))
            .contains("too large")
    );
}
