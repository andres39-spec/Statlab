//! Test for equal variances against the reference values of scripts/references/equalVariances.py
//! (mpmath to 40 digits, checked there against the white paper's oven example, the e-Handbook's gear
//! diameters, the Learn article's filling heads and SciPy's Levene and Bartlett tests), to 1e-13 of
//! each value.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/equal-variances.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn agree(actual: &Value, expected: &Value, path: &str) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            assert!((a - e).abs() <= 1e-13 * e.abs().max(1e-300), "{path}: {a} against {e}");
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}");
            for (i, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{i}]"));
            }
        }
        (Value::Object(a), Value::Object(e)) => {
            assert_eq!(a.len(), e.len(), "{path}: {a:?} against {e:?}");
            for (key, e) in e {
                agree(&a[key], e, &format!("{path}.{key}"));
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

fn equal_variances(input: &Value) -> Result<Value, String> {
    run("stat.anova.equal-variances", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

#[test]
fn reproduce_the_reference_cases() {
    let refs = references();
    let cases = refs["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 21);
    for case in cases {
        let mut input = case["input"].clone();
        input["levels"] = refs["datasets"][input["levels"].as_str().unwrap()].clone();
        let output = equal_variances(&input).unwrap();
        agree(&output, &case["expected"], case["name"].as_str().unwrap());
    }
}

#[test]
fn reproduce_the_white_papers_oven_intervals() {
    let refs = references();
    let input = json!({ "levels": refs["datasets"]["ovens"], "level": 0.95, "normal": false });
    let output = equal_variances(&input).unwrap();
    let printed = [(0.896, 2.378), (1.072, 2.760), (4.366, 12.787)];
    for (row, (lower, upper)) in output["levels"].as_array().unwrap().iter().zip(printed) {
        // Oven 1's upper end is 2.3774998, which the paper rounds up: its q comes from quadrature.
        assert!((row["mcLower"].as_f64().unwrap() - lower).abs() < 5.01e-4, "{row}");
        assert!((row["mcUpper"].as_f64().unwrap() - upper).abs() < 5.01e-4, "{row}");
    }
    assert!((output["mc"]["p"].as_f64().unwrap() - 0.001).abs() < 5e-4);
    assert!((output["levene"]["p"].as_f64().unwrap() - 0.002).abs() < 5e-4);
}

#[test]
fn with_two_levels_the_p_value_is_bonetts_test_of_two_standard_deviations() {
    let refs = references();
    for name in ["pairEven", "pairUneven"] {
        let levels = refs["datasets"][name].as_array().unwrap();
        let output = equal_variances(&json!({ "levels": levels, "level": 0.95, "normal": false })).unwrap();
        let two = run(
            "stat.basic.two-variances",
            &json!({
                "first": { "values": levels[0] }, "second": { "values": levels[1] }, "hypothesized": 1.0,
                "alternative": "not-equal", "level": 0.95, "normal": false,
            })
            .to_string(),
        )
        .unwrap();
        let two: Value = serde_json::from_str(&two).unwrap();
        let (ours, bonett) = (output["mc"]["p"].as_f64().unwrap(), two["bonett"]["p"].as_f64().unwrap());
        assert!((ours - bonett).abs() <= 1e-14 * bonett, "{name}: {ours} against {bonett}");
    }
}

#[test]
fn refuse_what_it_cannot_test() {
    let refused = |levels: Value, level: f64| equal_variances(&json!({ "levels": levels, "level": level, "normal": false })).unwrap_err();
    assert!(refused(json!([[1.0, 2.0], []]), 0.95).contains("at least two levels"));
    assert!(refused(json!([[1.0, 2.0], [3.0]]), 0.95).contains("at least two values"));
    assert!(refused(json!([[1.0, 2.0], [3.0, 4.0]]), 1.0).contains("confidence level"));
}

#[test]
fn leave_out_the_tests_a_constant_level_makes_meaningless() {
    let levels = json!([[5.0, 5.0, 5.0], [1.0, 2.0, 4.0], [3.0, 3.5, 2.0, 6.0]]);
    let output = equal_variances(&json!({ "levels": levels, "level": 0.95, "normal": false })).unwrap();
    assert!(output["mc"].is_null());
    assert!(output["levels"][0]["lower"].is_null() && output["levels"][0]["StDev"] == json!(0.0));
    assert!(output["levene"]["p"].is_number());
    let normal = equal_variances(&json!({ "levels": levels, "level": 0.95, "normal": true })).unwrap();
    assert!(normal["bartlett"].is_null() && normal["f"].is_null());
    // A level with no values keeps its row and is left out of the test.
    let output =
        equal_variances(&json!({ "levels": [[1.0, 2.0, 4.0], [null], [3.0, 3.5, 2.0, 6.0]], "level": 0.95, "normal": true })).unwrap();
    assert_eq!(output["levels"][1]["N"], json!(0));
    assert!(output["f"]["p"].is_number());
}
