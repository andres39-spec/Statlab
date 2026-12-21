//! Binary logistic and Poisson regression against the reference values of
//! scripts/references/glmRegression.py (mpmath to 60 digits): Bliss's beetles by the three links,
//! the Challenger's O-rings, the Learn articles' solder joints and pinholes, seeded data with
//! factors, interactions, repeated settings, an aliased predictor, predictors near 1e±100 and large
//! counts; and the refusals.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/glm-regression.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn command(family: &str) -> &'static str {
    if family == "binomial" { "stat.regression.binary-logistic" } else { "stat.regression.poisson" }
}

fn fitted(command: &str, input: &Value) -> Result<Value, String> {
    run(command, &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

/// Values that are differences near a fit (residuals and their kin), measured against 1.
const NEAR_ZERO: [&str; 4] = ["residuals", "residual", "standardized", "z"];

/// Every number within 1e-12 of the reference (relative), or within 1e-11 for values near a fit
/// (an expected count of 10⁸ events, known to a rounding, moves its deviance residual by about
/// √(mμ)·ε); p-values within 1e-10, since a chi-square of 680 known to 1e-14 moves a tail of
/// 3e-142 by 680·1e-14/2 of itself.
fn agree(rust: &Value, reference: &Value, path: &str, near: bool) {
    match (rust, reference) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            let floor = if near { 1e-11 } else { 0.0 };
            let tail = path.ends_with(".p") || path.ends_with("P");
            let relative = if tail { 1e-10 } else { 1e-12 };
            assert!((a - b).abs() <= relative * b.abs() + floor, "{path}: Rust {a}, reference {b}");
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: length");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                agree(a, b, &format!("{path}[{i}]"), near);
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: keys {:?} against {:?}", a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
            for (key, b) in b {
                let a = a.get(key).unwrap_or_else(|| panic!("{path}.{key}: missing"));
                agree(a, b, &format!("{path}.{key}"), near || NEAR_ZERO.contains(&key.as_str()));
            }
        }
        _ => assert_eq!(rust, reference, "{path}"),
    }
}

#[test]
fn reproduce_the_reference_cases() {
    for case in references()["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut input = case["input"].clone();
        let family = input.as_object_mut().unwrap().remove("family").unwrap();
        let out = fitted(command(family.as_str().unwrap()), &input).unwrap_or_else(|e| panic!("{name}: {e}"));
        agree(&out, &case["output"], name, false);
    }
}

fn printed(value: &Value, shown: f64, places: i32) {
    let value = value.as_f64().unwrap();
    let scale = 10f64.powi(places);
    assert!(((value * scale).round() - shown * scale).abs() < 0.5, "{value} is not {shown} to {places} places");
}

#[test]
fn reproduce_the_learn_articles() {
    // Solder joints: 40 boards at each peak temperature.
    let out = fitted(
        "stat.regression.binary-logistic",
        &json!({"y": [18, 10, 12, 2, 3, 1], "trials": [40, 40, 40, 40, 40, 40], "continuous": [[232, 236, 240, 244, 248, 252]], "terms": [[0]], "units": [5]}),
    )
    .unwrap();
    printed(&out["coefficients"][0]["coef"], 36.54, 2);
    printed(&out["coefficients"][1]["coef"], -0.15833, 5);
    printed(&out["coefficients"][1]["se"], 0.03099, 5);
    printed(&out["regression"]["lr"], 33.62, 2);
    printed(&out["nullDeviance"], 39.09, 2);
    printed(&out["goodness"]["deviance"]["chi"], 5.47, 2);
    printed(&out["goodness"]["pearson"]["p"], 0.241, 3);
    printed(&out["ratios"][0]["ratio"], 0.453, 3);
    printed(&out["fits"][4], 0.061, 3);
    // Pinholes on 16 rolls, with the area inspected as the exposure.
    let out = fitted(
        "stat.regression.poisson",
        &json!({
            "y": [9, 9, 10, 7, 9, 10, 16, 12, 7, 1, 10, 2, 10, 8, 14, 12],
            "continuous": [[40, 40, 50, 50, 60, 60, 70, 70, 40, 40, 50, 50, 60, 60, 70, 70], [110, 130, 120, 140, 110, 130, 120, 140, 120, 140, 110, 130, 120, 140, 110, 130]],
            "exposure": [50, 60, 55, 45, 50, 60, 40, 55, 60, 50, 45, 55, 50, 60, 45, 50],
            "terms": [[0], [1]], "units": [10, 10],
        }),
    )
    .unwrap();
    printed(&out["coefficients"][1]["coef"], 0.03016, 5);
    printed(&out["coefficients"][2]["se"], 0.00751, 5);
    printed(&out["regression"]["lr"], 22.10, 2);
    printed(&out["goodness"]["pearson"]["chi"], 13.05, 2);
    printed(&out["terms"][0]["lr"], 15.93, 2);
    printed(&out["terms"][1]["lr"], 6.89, 2);
    printed(&out["ratios"][0]["upper"], 1.572, 3);
}

#[test]
fn refuse_what_cannot_be_fitted() {
    let refused = |command: &str, input: Value, message: &str| {
        let error = fitted(command, &input).unwrap_err();
        assert!(error.contains(message), "{error}");
    };
    let logistic = "stat.regression.binary-logistic";
    // Complete separation: every event above 5, every nonevent below.
    refused(logistic, json!({"y": [0, 0, 0, 1, 1, 1], "continuous": [[1, 2, 3, 6, 7, 8]], "terms": [[0]]}), "separate the events");
    // Quasi-separation: a level of a factor with no events.
    refused(
        logistic,
        json!({"y": [0, 0, 0, 1, 0, 1, 1, 0], "categorical": [{"levels": ["a", "b"], "codes": [0, 0, 0, 1, 1, 1, 1, 1]}], "terms": [[0]]}),
        "separate the events",
    );
    refused(logistic, json!({"y": [1, 1, 1], "continuous": [[1, 2, 3]], "terms": [[0]]}), "both events and nonevents");
    refused(logistic, json!({"y": [2, 0, 1], "continuous": [[1, 2, 3]], "terms": [[0]]}), "from 0 to the trials");
    refused(logistic, json!({"y": [1, 0, 1], "trials": [1, 0, 2], "continuous": [[1, 2, 3]], "terms": [[0]]}), "at least 1");
    refused(logistic, json!({"y": [1, 0, 1], "link": "probit", "continuous": [[1, 2, 3]], "terms": [[0]]}), "logit, normit or gompit");
    refused(logistic, json!({"y": [1, 0, 1], "continuous": [[1, 2, 3]], "terms": [[0]], "level": 1}), "confidence level");
    let poisson = "stat.regression.poisson";
    refused(poisson, json!({"y": [0, 0, 0], "continuous": [[1, 2, 3]], "terms": [[0]]}), "all 0");
    refused(poisson, json!({"y": [1.5, 0, 3], "continuous": [[1, 2, 3]], "terms": [[0]]}), "whole numbers");
    refused(poisson, json!({"y": [1, 0, 3], "exposure": [1, 0, 2], "continuous": [[1, 2, 3]], "terms": [[0]]}), "exposure must be above 0");
    refused(
        poisson,
        json!({"y": [1, 0, 3], "exposure": [1, 1, 2], "continuous": [[1, 2, 3]], "terms": [[0]], "predict": {"continuous": [[4]], "rows": [4]}}),
        "need an exposure",
    );
    refused(
        poisson,
        json!({"y": [1, 0, 3], "continuous": [[1, 2, 3]], "terms": [[0]], "predict": {"continuous": [[4]], "rows": [4], "exposure": [2]}}),
        "need an exposure",
    );
    refused(
        logistic,
        json!({"y": [1, 0, 1], "continuous": [[1, 2, 3]], "terms": [[0]], "predict": {"continuous": [[4]], "rows": [4], "exposure": [1]}}),
        "no exposure",
    );
    // A level whose counts are all 0 sends its mean to 0.
    refused(
        poisson,
        json!({"y": [0, 0, 0, 4, 6, 5], "categorical": [{"levels": ["a", "b"], "codes": [0, 0, 0, 1, 1, 1]}], "terms": [[0]]}),
        "run to 0",
    );
}
