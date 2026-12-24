//! The concentration chart (P5), held to scripts/references/concentrationChart.py (exact fractions,
//! Python's integers and mpmath at 40 digits): the Learn article's car doors, zones of different
//! areas, the exact and simulated p-values, a grid with points outside and the edges.

use serde_json::{Value, json};
use statlab_engine::concentration::{ConcentrationInput, concentration};

fn cases() -> Vec<Value> {
    let text =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/concentration-chart.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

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
            // A standardized deviation or contribution of 0 is held against 1.
            let gap = (have - want).abs() / want.abs().max(if want == 0.0 { 1.0 } else { 1e-300 });
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::String(want) if got.as_str() != Some(want) => *out = (f64::INFINITY, format!("{path}: {got} against {want}")),
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {}
    }
}

fn run(case: &Value) -> Value {
    let input: ConcentrationInput = serde_json::from_value(case["input"].clone()).unwrap();
    concentration(&input).unwrap()
}

#[test]
fn every_case_agrees_with_the_reference() {
    let cases = cases();
    assert!(cases.len() >= 13);
    for case in &cases {
        let got = run(case);
        let mut out = (0.0, String::new());
        worst("", &got, &case["output"], &mut out);
        // The exact p-value sums tens of thousands of multinomial chances, each from lgamma and exp
        // within a few units in the last place of its own size.
        assert!(out.0 <= 1e-12, "{}: {}", case["name"], out.1);
    }
}

fn find(name: &str) -> Value {
    run(&cases().into_iter().find(|case| case["name"].as_str().unwrap().starts_with(name)).unwrap())
}

#[test]
fn the_car_doors_read_as_the_article_prints_them() {
    let out = find("The car doors by zone");
    assert_eq!(out["N"], 120.0);
    assert_eq!(out["statistic"], 114.0);
    assert_eq!(out["df"], 11);
    assert!(out["p"].as_f64().unwrap() < 1e-18);
    assert_eq!(out["smallP"], Value::Null);
    // The two top centre zones, a sixth of the door, hold half the runs.
    assert_eq!(out["half"], json!([10, 9]));
    assert_eq!(out["halfArea"].as_f64().unwrap(), 2.0 / 12.0);
    let grid = find("The car doors on a grid");
    assert_eq!(grid["grid"]["counts"][2], json!([8.0, 29.0, 33.0, 7.0]));
}

#[test]
fn bad_input_is_refused_with_what_to_do() {
    let refuse = |input: Value| {
        let mut input = input;
        input["seed"] = json!(1);
        input["simulations"] = json!(10000);
        concentration(&serde_json::from_value(input).unwrap()).unwrap_err().to_string()
    };
    assert!(refuse(json!({ "layout": "zones", "zones": { "levels": 1, "of": [0, 0] } })).contains("at least 2 zones"));
    assert!(refuse(json!({ "layout": "zones", "zones": { "levels": 2, "of": [0, 1] }, "counts": [0, 0] })).contains("no defects"));
    assert!(refuse(json!({ "layout": "zones", "zones": { "levels": 2, "of": [0, 1] }, "counts": [1.5, 2] })).contains("whole numbers"));
    assert!(refuse(json!({ "layout": "zones", "zones": { "levels": 2, "of": [0, 1] }, "areas": [1, 0] })).contains("above 0"));
    assert!(refuse(json!({ "layout": "zones", "zones": { "levels": 2, "of": [0, 0, 1] }, "areas": [1, 2, 1] })).contains("two different"));
    assert!(refuse(json!({ "layout": "zones", "zones": { "levels": 2, "of": [0, 1] }, "areas": [1, null] })).contains("every zone"));
    assert!(refuse(json!({ "layout": "grid", "x": [1, 1], "y": [1, 2], "columns": 2, "rows": 2 })).contains("extent"));
    assert!(refuse(json!({ "layout": "grid", "x": [1, 2], "y": [1, 2], "columns": 0, "rows": 2 })).contains("columns and rows"));
    assert!(refuse(json!({ "layout": "grid", "x": [null], "y": [1], "columns": 2, "rows": 2 })).contains("both its x"));
}
