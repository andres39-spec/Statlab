//! Gage R&R (crossed) against the reference values of scripts/references/gageRR.py (mpmath to 40
//! digits, checked there against the Learn article's shafts): to 1e-12 of each value for the ANOVA
//! method, and to 1e-11 for Xbar and R, whose d₂ and d₃ the engine and the script work out by
//! their own quadratures to about 12 and 13 digits.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/gage-rr.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn agree(actual: &Value, expected: &Value, path: &str, tolerance: f64) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            assert!((a - e).abs() <= tolerance * e.abs().max(1e-300), "{path}: {a} against {e}");
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}");
            for (i, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{i}]"), tolerance);
            }
        }
        (Value::Object(a), Value::Object(e)) => {
            assert_eq!(a.len(), e.len(), "{path}: {a:?} against {e:?}");
            for (key, e) in e {
                agree(&a[key], e, &format!("{path}.{key}"), tolerance);
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

fn gage(input: &Value) -> Result<Value, String> {
    run("stat.quality.gage.crossed", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

#[test]
fn reproduce_the_reference_cases() {
    let refs = references();
    let cases = refs["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 21);
    for case in cases {
        let mut input = case["input"].clone();
        input["cells"] = refs["datasets"][input["cells"].as_str().unwrap()].clone();
        let output = gage(&input).unwrap();
        let tolerance = if input["method"] == "xbarR" { 1e-11 } else { 1e-12 };
        agree(&output, &case["expected"], case["name"].as_str().unwrap(), tolerance);
    }
}

/// The Learn article's shafts, to the digits it prints.
#[test]
fn reproduce_the_learn_articles_shafts() {
    let refs = references();
    let input = json!({
        "cells": refs["datasets"]["shafts"], "method": "anova", "alpha": 0.05, "multiplier": 6,
        "lower": null, "upper": null, "tolerance": 0.3, "historical": null,
    });
    let output = gage(&input).unwrap();
    let round = |v: &Value, places: i32| (v.as_f64().unwrap() * 10f64.powi(places)).round() / 10f64.powi(places);
    let full = output["anova"].as_array().unwrap();
    assert_eq!(round(&full[0]["F"], 2), 280.35);
    assert_eq!(round(&full[2]["P"], 3), 0.301);
    assert_eq!(output["interaction"], false);
    let gage_row = &output["components"][0];
    assert_eq!((round(&gage_row["studyPercent"], 2), round(&gage_row["tolerancePercent"], 2)), (19.18, 16.59));
    assert_eq!(output["ndc"], 7);
    // The article's comparison by the Xbar and R method on the same shafts.
    let input = json!({
        "cells": refs["datasets"]["shafts"], "method": "xbarR", "alpha": 0.05, "multiplier": 6,
        "lower": null, "upper": null, "tolerance": 0.3, "historical": null,
    });
    let output = gage(&input).unwrap();
    assert_eq!(round(&output["charts"]["rBar"], 5), 0.00556);
    let row = |source: &str| output["components"].as_array().unwrap().iter().find(|row| row["source"] == source).unwrap().clone();
    assert_eq!(round(&row("repeatability")["stdev"], 5), 0.00485);
    assert_eq!((round(&row("gage")["studyPercent"], 1), round(&row("gage")["tolerancePercent"], 1)), (16.2, 14.9));
    assert_eq!(output["ndc"], 8);
}

fn study(cells: Value) -> Value {
    json!({ "cells": cells, "method": "anova", "alpha": 0.05, "multiplier": 6, "lower": null, "upper": null, "tolerance": null, "historical": null })
}

#[test]
fn refuses_studies_it_cannot_analyse() {
    let one_part = study(json!([[[1.0, 2.0]]]));
    assert!(gage(&one_part).unwrap_err().contains("at least 2 parts"));
    let one_trial = study(json!([[[1.0]], [[2.0]]]));
    assert!(gage(&one_trial).unwrap_err().contains("at least twice"));
    let unbalanced = study(json!([[[1.0, 2.0], [1.5, 2.5]], [[3.0, 3.1], [3.2]]]));
    assert!(gage(&unbalanced).unwrap_err().contains("same number of times"));
    let mut xbar = study(json!([[[1.0, 2.0]], [[3.0, 3.5]]]));
    xbar["method"] = json!("xbarR");
    assert!(gage(&xbar).unwrap_err().contains("at least 2 operators"));
    let mut limits = study(json!([[[1.0, 2.0]], [[3.0, 3.5]]]));
    limits["lower"] = json!(5);
    limits["upper"] = json!(4);
    assert!(gage(&limits).unwrap_err().contains("above the lower"));
}

/// Values near 10²⁰⁰ and 10⁻²⁰⁰ give the shafts' percentages, scaled by a power of two.
#[test]
fn keeps_far_magnitudes() {
    let refs = references();
    let shafts = refs["datasets"]["shafts"].clone();
    let base = gage(&study(shafts.clone())).unwrap();
    for factor in [2f64.powi(660), 2f64.powi(-660)] {
        let scaled: Value = serde_json::from_str(&shafts.to_string()).unwrap();
        let scaled = Value::Array(
            scaled
                .as_array()
                .unwrap()
                .iter()
                .map(|part| {
                    json!(
                        part.as_array()
                            .unwrap()
                            .iter()
                            .map(|t| t.as_array().unwrap().iter().map(|y| y.as_f64().unwrap() * factor).collect::<Vec<_>>())
                            .collect::<Vec<_>>()
                    )
                })
                .collect(),
        );
        let out = gage(&study(scaled)).unwrap();
        for (a, b) in out["components"].as_array().unwrap().iter().zip(base["components"].as_array().unwrap()) {
            assert_eq!(a["studyPercent"], b["studyPercent"]);
            assert_eq!(a["stdev"].as_f64().unwrap(), b["stdev"].as_f64().unwrap() * factor);
        }
    }
}
