//! Analyze binary response, held to the reference cases worked out by mpmath at 60 digits
//! (`scripts/references/binaryFactorial.py`): replicated, fractional, blocked and Plackett-Burman
//! designs by the three links, with center points, botched runs, a billion trials a run and an
//! aliased interaction.

use serde_json::{Value, json};
use statlab_engine::run;

fn analyze(input: Value) -> Result<Value, String> {
    run("stat.doe.factorial.binary", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

fn references() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/binary-factorial.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Keys whose values can be near 0, held to an absolute floor: a saturated model's deviance and
/// χ² are rounding about 0.
const NEAR_ZERO: &[&str] = &[
    "coefficient",
    "effect",
    "z",
    "residuals",
    "residual",
    "standardized",
    "coef",
    "normalScore",
    "halfNormalScore",
    "factors",
    "chi",
    "deviance",
    "mean",
];

/// Every number within 1e-10 of the reference's (relative), p-values and deviances within 1e-9,
/// and values near 0 within 1e-10.
fn agree(rust: &Value, reference: &Value, path: &str, near: bool) {
    match (rust, reference) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            let floor = if near { 1e-10 } else { 0.0 };
            let loose = path.ends_with(".p") || path.ends_with("P") || path.contains("deviance") || path.contains("table");
            let relative = if loose { 1e-9 } else { 1e-10 };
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
    let refs = references();
    let cases = refs["cases"].as_array().unwrap();
    assert!(cases.len() >= 10);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let out = analyze(case["input"].clone()).unwrap_or_else(|e| panic!("{name}: {e}"));
        agree(&out, &case["output"], name, false);
    }
}

/// The 2³ of the first case, its events by run.
fn first_case() -> Value {
    references()["cases"][0]["input"].clone()
}

#[test]
fn each_effect_is_twice_its_coefficient_and_each_odds_ratio_its_exponential() {
    let mut input = first_case();
    input["terms"] = json!([[0], [1], [2]]);
    let out = analyze(input).unwrap();
    for c in out["coefficients"].as_array().unwrap().iter().filter(|c| c["kind"] == "term") {
        let (b, effect) = (c["coefficient"].as_f64().unwrap(), c["effect"].as_f64().unwrap());
        assert_eq!(effect, 2.0 * b);
    }
    // With no interaction each factor has its odds ratio from low to high, e^effect.
    let odds = out["oddsRatios"].as_array().unwrap();
    assert_eq!(odds.len(), 3);
    for (f, ratio) in odds.iter().enumerate() {
        let effect = out["coefficients"][f + 1]["effect"].as_f64().unwrap();
        let r = ratio["ratio"].as_f64().unwrap();
        assert!((r - effect.exp()).abs() <= 1e-14 * r);
        assert!(ratio["lower"].as_f64().unwrap() < r && r < ratio["upper"].as_f64().unwrap());
    }
    // The terms' deviances add up to the regression's in this orthogonal design only roughly, but
    // each order's deviance is at least each of its terms'.
    let table = out["table"].as_array().unwrap();
    let order = table.iter().find(|l| l["kind"] == "order").unwrap()["deviance"].as_f64().unwrap();
    for line in table.iter().filter(|l| l["kind"] == "term") {
        assert!(line["deviance"].as_f64().unwrap() <= order);
    }
}

#[test]
fn the_normit_and_gompit_give_no_odds_ratios() {
    for link in ["normit", "gompit"] {
        let mut input = first_case();
        input["link"] = json!(link);
        let out = analyze(input).unwrap();
        assert_eq!(out["link"], link);
        assert!(out["oddsRatios"].as_array().unwrap().is_empty());
    }
}

#[test]
fn refuses_what_cannot_be_fitted() {
    // Events past the trials.
    let mut input = first_case();
    input["y"][0] = json!(51);
    assert!(analyze(input).unwrap_err().contains("events"));
    // A response of one kind only.
    let mut input = first_case();
    input["y"] = json!(vec![0; 16]);
    assert!(analyze(input).unwrap_err().contains("both events and nonevents"));
    // Complete separation: every run at A's high level has events, none at its low.
    let a: Vec<f64> = (0..8).map(|i| if i % 2 == 0 { -1.0 } else { 1.0 }).collect();
    let y: Vec<f64> = a.iter().map(|&v| if v > 0.0 { 1.0 } else { 0.0 }).collect();
    let err = analyze(json!({"y": y, "factors": [a], "terms": [[0]]})).unwrap_err();
    assert!(err.contains("separate"), "{err}");
    // Quasi-complete separation that scoring settles on (M4 review 9): runs 4 and 5 of this half
    // fraction are a foldover pair with all and no events, and a direction of the coefficients is 0
    // on the six other runs, so the likelihood rises without end, by every link.
    for link in ["logit", "normit", "gompit"] {
        let err = analyze(json!({
            "y": [41, 22, 31, 50, 0, 13, 21, 4], "trials": [50, 50, 50, 50, 50, 50, 50, 50], "terms": [[0], [1], [2], [3]], "link": link,
            "factors": [[-1, 1, -1, 1, -1, 1, -1, 1], [-1, -1, 1, 1, -1, -1, 1, 1], [-1, -1, -1, -1, 1, 1, 1, 1], [-1, 1, 1, -1, 1, -1, -1, 1]],
        }))
        .unwrap_err();
        assert!(err.contains("separate"), "{link}: {err}");
    }
    // An unknown link.
    let mut input = first_case();
    input["link"] = json!("probit");
    assert!(analyze(input).is_err());
}
