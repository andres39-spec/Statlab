//! Tolerance intervals and acceptance sampling (P8e), held to scripts/references/toleranceSampling.py
//! (mpmath at 40 digits): the Learn articles' heater elements and molded connectors, every interval
//! and plan, and the edges.

use serde_json::{Value, json};
use statlab_engine::tolerance_sampling::{SamplingInput, ToleranceInput, acceptance_sampling, tolerance};

fn cases() -> Vec<Value> {
    let text =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/tolerance-sampling.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

/// The largest relative difference between what the engine gives and what the reference expects,
/// over every number the reference gives, with the path where it falls; `loose` names the keys held
/// only to `loose_by` (where a maximum is flat).
fn worst(path: &str, got: &Value, expected: &Value, out: &mut (f64, String), loose: &[(&str, f64)]) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                let factor = loose.iter().find(|(name, _)| name == key).map_or(1.0, |(_, by)| *by);
                let mut inner = (0.0, String::new());
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, &mut inner, loose);
                let gap = inner.0 / factor;
                if gap > out.0 {
                    *out = (gap, inner.1);
                }
            }
        }
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                worst(&format!("{path}[{i}]"), &got[i], item, out, loose);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let Some(have) = got.as_f64() else {
                *out = (f64::INFINITY, format!("{path}: missing, expected {want}"));
                return;
            };
            let gap = (have - want).abs() / want.abs().max(1e-300);
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {}
    }
}

fn run(case: &Value) -> Value {
    let input = &case["input"];
    if input.get("kind").is_some() || input.get("distribution").is_some() || input.get("sigma").is_some() {
        let mut input = input.clone();
        if input.get("kind").is_none() {
            input["kind"] = json!(if input.get("sigma").is_some() { "variables" } else { "attributes" });
        }
        let input: SamplingInput = serde_json::from_value(input).unwrap();
        acceptance_sampling(&input).unwrap()
    } else {
        let mut engine = json!({
            "coverage": input["coverage"], "confidence": input["confidence"], "interval": input["interval"],
        });
        if let Some(values) = input.get("values") {
            engine["samples"] = json!([values]);
            engine["names"] = json!(["x"]);
        } else {
            engine["n"] = input["n"].clone();
            engine["mean"] = input["mean"].clone();
            engine["sd"] = input["sd"].clone();
        }
        let input: ToleranceInput = serde_json::from_value(engine).unwrap();
        tolerance(&input).unwrap()["samples"][0].clone()
    }
}

#[test]
fn every_case_agrees_with_the_reference() {
    let cases = cases();
    assert!(cases.len() >= 28, "{} cases", cases.len());
    let mut failures = Vec::new();
    for case in &cases {
        let name = case["name"].as_str().unwrap();
        let got = run(case);
        let expected = &case["expected"];
        let mut out = (0.0, String::new());
        // The p where the AOQ peaks is flat to first order; it is held to 1e-9.
        worst(name, &got, expected, &mut out, &[("aoqlAt", 1e3)]);
        if out.0 > 1e-12 {
            failures.push(format!("{name}: {} ({:.1e})", out.1, out.0));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_learn_articles_numbers() {
    let cases = cases();
    let find = |start: &str| cases.iter().find(|case| case["name"].as_str().unwrap().starts_with(start)).unwrap();
    // The heater elements: 20 values, 95% confidence of 99%; Howe's approximation prints 3.617.
    let heater = run(find("Heater elements, 95% confidence of 99%"));
    assert!((heater["k"].as_f64().unwrap() - 3.62099).abs() < 1e-5);
    assert!((heater["lower"].as_f64().unwrap() - 47.9503).abs() < 1e-4 && (heater["upper"].as_f64().unwrap() - 52.3297).abs() < 1e-4);
    // The molded connectors: AQL 1%, RQL 5%, α 0.05, β 0.10 give n = 132, c = 3.
    let plan = acceptance_sampling(
        &serde_json::from_value(
            json!({ "kind": "attributes", "mode": "create", "distribution": "binomial", "aql": 0.01, "rql": 0.05, "lot": 2000 }),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!((plan["plan"]["n"].as_f64(), plan["plan"]["c"].as_f64()), (Some(132.0), Some(3.0)));
    let row = &plan["plans"][0];
    assert!((row["paAql"].as_f64().unwrap() - 0.9557).abs() < 5e-5 && (row["paRql"].as_f64().unwrap() - 0.0992).abs() < 5e-5);
    assert!((row["aoql"].as_f64().unwrap() - 0.013747).abs() < 5e-7);
    // The article's OC table for the old plan, n = 50, c = 1.
    let old = acceptance_sampling(
        &serde_json::from_value(
            json!({ "kind": "attributes", "mode": "compare", "distribution": "binomial", "aql": 0.01, "rql": 0.05, "plans": [[50, 1]] }),
        )
        .unwrap(),
    )
    .unwrap();
    let oc: Vec<f64> = old["plans"][0]["oc"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    let grid: Vec<f64> = old["grid"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    for (p, want) in [(0.01, 0.911), (0.02, 0.736), (0.03, 0.555), (0.05, 0.279), (0.10, 0.034)] {
        let i = grid.iter().position(|g| (g - p).abs() < 1e-12).unwrap();
        assert!((oc[i] - want).abs() < 5e-4, "Pa({p}) {} against {want}", oc[i]);
    }
}

#[test]
fn refuses_what_it_cannot_work_out() {
    let sampling = |input: Value| acceptance_sampling(&serde_json::from_value(input).unwrap());
    assert!(sampling(json!({ "kind": "attributes", "mode": "create", "distribution": "binomial", "aql": 0.05, "rql": 0.01 })).is_err());
    assert!(
        sampling(json!({ "kind": "attributes", "mode": "create", "distribution": "hypergeometric", "aql": 0.01, "rql": 0.05 })).is_err()
    );
    assert!(
        sampling(
            json!({ "kind": "attributes", "mode": "compare", "distribution": "binomial", "aql": 0.01, "rql": 0.05, "plans": [[10, 10]] })
        )
        .is_err()
    );
    assert!(
        sampling(json!({ "kind": "attributes", "mode": "create", "distribution": "binomial", "aql": 0.01, "rql": 0.05, "alpha": 0.6 }))
            .is_err()
    );
    let interval = |input: Value| tolerance(&serde_json::from_value(input).unwrap());
    assert!(
        interval(json!({ "samples": [[1.0]], "names": ["x"], "coverage": 0.95, "confidence": 0.95, "interval": "two-sided" })).is_err()
    );
    assert!(
        interval(json!({ "samples": [[1.0, 2.0]], "names": ["x"], "coverage": 1.0, "confidence": 0.95, "interval": "two-sided" })).is_err()
    );
    assert!(interval(json!({ "n": 1, "mean": 1.0, "sd": 1.0, "coverage": 0.95, "confidence": 0.95, "interval": "upper" })).is_err());
}
