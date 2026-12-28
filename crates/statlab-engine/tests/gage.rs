//! Gage R&R (crossed and nested) and the gage run chart against the reference values of scripts/references/gageRR.py
//! (mpmath to 40 digits, checked there against the Learn articles' shafts and tensile test): to 1e-12
//! of each value for the ANOVA methods, and to 1e-11 for Xbar and R, whose d₂ and d₃ the engine and
//! the script work out by their own quadratures to about 12 and 13 digits.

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

fn nested(input: &Value) -> Result<Value, String> {
    run("stat.quality.gage.nested", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

fn nested_study(cells: Value) -> Value {
    json!({ "cells": cells, "multiplier": 6, "lower": null, "upper": null, "tolerance": null, "historical": null })
}

#[test]
fn reproduce_the_nested_reference_cases() {
    let refs = references();
    let cases = refs["nestedCases"].as_array().unwrap();
    assert_eq!(cases.len(), 10);
    for case in cases {
        let mut input = case["input"].clone();
        input["cells"] = refs["nestedDatasets"][input["cells"].as_str().unwrap()].clone();
        let output = nested(&input).unwrap();
        agree(&output, &case["expected"], case["name"].as_str().unwrap(), 1e-12);
    }
}

/// The nested Learn article's tensile test, to the digits it prints.
#[test]
fn reproduce_the_nested_learn_articles_tensile_test() {
    let refs = references();
    let mut input = nested_study(refs["nestedDatasets"]["tensile"].clone());
    input["lower"] = json!(160);
    input["upper"] = json!(200);
    let output = nested(&input).unwrap();
    let round = |v: &Value, places: i32| (v.as_f64().unwrap() * 10f64.powi(places)).round() / 10f64.powi(places);
    let anova = output["anova"].as_array().unwrap();
    assert_eq!((round(&anova[0]["MS"], 3), round(&anova[0]["F"], 2), round(&anova[0]["P"], 3)), (49.280, 1.28, 0.314));
    assert_eq!((round(&anova[1]["MS"], 3), round(&anova[1]["F"], 2)), (38.598, 17.57));
    assert_eq!(round(&anova[2]["MS"], 3), 2.197);
    let gage_row = &output["components"][0];
    assert_eq!(round(&gage_row["variance"], 3), 3.265);
    assert_eq!(
        (round(&gage_row["contribution"], 2), round(&gage_row["studyPercent"], 2), round(&gage_row["tolerancePercent"], 2)),
        (15.21, 39.00, 27.11)
    );
    assert_eq!(output["ndc"], 3);
}

#[test]
fn refuses_nested_studies_it_cannot_analyse() {
    let one_operator = nested_study(json!([[[1.0, 2.0], [3.0, 3.5]]]));
    assert!(nested(&one_operator).unwrap_err().contains("at least 2 operators"));
    let one_part = nested_study(json!([[[1.0, 2.0]], [[3.0, 3.5]]]));
    assert!(nested(&one_part).unwrap_err().contains("at least 2 parts"));
    let one_trial = nested_study(json!([[[1.0], [2.0]], [[3.0], [4.0]]]));
    assert!(nested(&one_trial).unwrap_err().contains("at least twice"));
    let unbalanced = nested_study(json!([[[1.0, 2.0], [1.5, 2.5]], [[3.0, 3.1], [3.2, 3.3], [3.0, 3.4]]]));
    assert!(nested(&unbalanced).unwrap_err().contains("same number of parts"));
    let mut limits = nested_study(json!([[[1.0, 2.0], [1.5, 2.5]], [[3.0, 3.1], [3.2, 3.3]]]));
    limits["tolerance"] = json!(0);
    assert!(nested(&limits).unwrap_err().contains("tolerance must be a positive"));
}

/// Values near 10²⁰⁰ and 10⁻²⁰⁰ give the tensile test's percentages, scaled by a power of two.
#[test]
fn nested_keeps_far_magnitudes() {
    let refs = references();
    let tensile = refs["nestedDatasets"]["tensile"].clone();
    let base = nested(&nested_study(tensile.clone())).unwrap();
    for factor in [2f64.powi(660), 2f64.powi(-660)] {
        let scaled: Vec<Vec<Vec<f64>>> = serde_json::from_value::<Vec<Vec<Vec<f64>>>>(tensile.clone())
            .unwrap()
            .into_iter()
            .map(|parts| parts.into_iter().map(|trials| trials.into_iter().map(|y| y * factor).collect()).collect())
            .collect();
        let out = nested(&nested_study(json!(scaled))).unwrap();
        for (a, b) in out["components"].as_array().unwrap().iter().zip(base["components"].as_array().unwrap()) {
            assert_eq!(a["studyPercent"], b["studyPercent"]);
            assert_eq!(a["stdev"].as_f64().unwrap(), b["stdev"].as_f64().unwrap() * factor);
        }
    }
}

fn run_chart(cells: &Value) -> Result<Value, String> {
    run("stat.quality.gage.run-chart", &json!({ "cells": cells }).to_string())
        .map(|out| serde_json::from_str(&out).unwrap())
        .map_err(|e| e.to_string())
}

/// The gage run chart's numbers, to 1e-12 (D₄R̄ to 1e-11, from the two quadratures' d₂ and d₃).
#[test]
fn reproduce_the_run_chart_reference_cases() {
    let refs = references();
    let cases = refs["runCases"].as_array().unwrap();
    assert_eq!(cases.len(), 10);
    for case in cases {
        let output = run_chart(&case["cells"]).unwrap();
        let name = case["name"].as_str().unwrap();
        let mut expected = case["expected"].clone();
        agree(&output["rUpper"], &expected["rUpper"], name, 1e-11);
        expected["rUpper"] = output["rUpper"].clone();
        agree(&output, &expected, name, 1e-12);
    }
}

/// The Learn article's bore depths, to the digits it prints.
#[test]
fn reproduce_the_run_chart_learn_articles_bore_depths() {
    let refs = references();
    let output = run_chart(&refs["runCases"][0]["cells"]).unwrap();
    let shown = |value: &Value, places: i32| (value.as_f64().unwrap() * 10f64.powi(places)).round() / 10f64.powi(places);
    assert_eq!(shown(&output["mean"], 3), 12.178);
    assert_eq!(shown(&output["partMeans"][4], 4), 12.0525);
    assert_eq!(shown(&output["partMeans"][3], 4), 12.3127);
    let operators: Vec<f64> = (0..3).map(|j| shown(&output["operatorMeans"][j], 3)).collect();
    assert_eq!(operators, [12.173, 12.172, 12.188]);
    assert_eq!(shown(&output["rBar"], 4), 0.0062);
    assert_eq!(shown(&output["rUpper"], 3), 0.020);
    assert_eq!(output["trials"], 2);
    // Only B's readings of part 4, 0.031 apart, pass the limit.
    let limit = output["rUpper"].as_f64().unwrap();
    let past: Vec<(usize, usize)> = (0..5)
        .flat_map(|i| (0..3).map(move |j| (i, j)))
        .filter(|&(i, j)| output["ranges"][i][j].as_f64().is_some_and(|r| r > limit))
        .collect();
    assert_eq!(past, [(3, 1)]);
    assert_eq!(shown(&output["trialMeans"][0], 3), 12.176);
    assert_eq!(shown(&output["trialMeans"][1], 3), 12.180);
}

#[test]
fn run_chart_refuses_what_it_cannot_plot_and_keeps_far_magnitudes() {
    assert!(run_chart(&json!([])).unwrap_err().contains("at least one measurement"));
    assert!(run_chart(&json!([[[]], [[]]])).unwrap_err().contains("at least one measurement"));
    assert!(run_chart(&json!([[[1.0], [2.0]], [[3.0]]])).unwrap_err().contains("each operator"));
    // Unequal numbers of readings: R̄ but no limit.
    let uneven = run_chart(&json!([[[1.0, 1.2, 1.1]], [[2.0, 2.1]]])).unwrap();
    assert_eq!(uneven["trials"], Value::Null);
    assert_eq!(uneven["rUpper"], Value::Null);
    assert!((uneven["rBar"].as_f64().unwrap() - 0.15).abs() < 1e-15);
    let base = json!([[[1.25, 1.5], [1.75, 1.5]], [[3.0, 3.5], [2.75, 3.25]]]);
    let reference = run_chart(&base).unwrap();
    for shift in [660, -660] {
        let scale = 2f64.powi(shift);
        let cells: Vec<Vec<Vec<f64>>> = serde_json::from_value::<Vec<Vec<Vec<f64>>>>(base.clone())
            .unwrap()
            .into_iter()
            .map(|p| p.into_iter().map(|o| o.into_iter().map(|v| v * scale).collect()).collect())
            .collect();
        let far = run_chart(&json!(cells)).unwrap();
        for key in ["mean", "rBar", "rUpper"] {
            assert_eq!(far[key].as_f64().unwrap(), reference[key].as_f64().unwrap() * scale, "{key} at 2^{shift}");
        }
    }
}

/// A one-sided limit exactly at the readings' mean leaves no room on that side: no %Tolerance
/// (the gate review found 1.8e15% where 2·|mean − limit| rounded to a few units in the last
/// place); a limit a little away gives a finite one.
#[test]
fn a_one_sided_limit_at_the_mean_gives_no_tolerance_percent() {
    let cells = json!([[[1.0, 1.25], [1.5, 1.0]], [[2.0, 2.5], [2.25, 2.0]], [[3.0, 3.25], [3.0, 3.5]]]);
    let readings = [1.0, 1.25, 1.5, 1.0, 2.0, 2.5, 2.25, 2.0, 3.0, 3.25, 3.0, 3.5];
    let mean = readings.iter().sum::<f64>() / 12.0;
    for side in ["lower", "upper"] {
        let mut input = study(cells.clone());
        input[side] = json!(mean);
        let out = gage(&input).unwrap();
        for row in out["components"].as_array().unwrap() {
            assert!(row["tolerancePercent"].is_null(), "{side}: {row}");
        }
        input[side] = json!(if side == "lower" { mean - 1.0 } else { mean + 1.0 });
        let out = gage(&input).unwrap();
        let total = out["components"].as_array().unwrap().iter().find(|row| row["source"] == "total").unwrap();
        assert!(total["tolerancePercent"].as_f64().is_some_and(|p| p.is_finite() && p > 0.0), "{side}: {total}");
    }
}
