//! The attribute gage study (analytic method) against the reference values of
//! scripts/references/attributeGage.py (mpmath to 40 digits, checked there against NumPy and SciPy
//! in doubles on a plug gauge's bores and against the Learn article's shafts), to 1e-12 of each
//! value.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/attribute-gage.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Within 1e-12 of the value, or of the case's scale where the value is near 0 by cancellation (a
/// bias of 0 is a difference of two references).
fn agree(actual: &Value, expected: &Value, path: &str, scale: f64) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            assert!((a - e).abs() <= 1e-12 * e.abs().max(scale), "{path}: {a} against {e}");
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}");
            for (i, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{i}]"), scale);
            }
        }
        (Value::Object(a), Value::Object(e)) => {
            assert_eq!(a.len(), e.len(), "{path}: {a:?} against {e:?}");
            for (key, e) in e {
                agree(&a[key], e, &format!("{path}.{key}"), scale);
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

fn engine(input: &Value) -> Result<Value, String> {
    run("stat.quality.gage.attribute", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

#[test]
fn matches_the_reference_cases() {
    let cases = references()["cases"].as_array().unwrap().clone();
    assert!(cases.len() >= 14);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let out = engine(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        // The scale where a bias cancels to 0: the repeatability, the span of the gray zone.
        let scale = case["expected"]["repeatability"].as_f64().unwrap() * 1e-3;
        agree(&out, &case["expected"], name, scale);
    }
}

/// A plug gauge on eight bores in the MSA manual's design, to the digits NumPy's least squares and
/// SciPy's normal and t distributions give it in doubles (scripts/references/attributeGage.py).
#[test]
fn reproduces_the_plug_gauge_study() {
    let out = engine(&json!({
        "references": [12.464, 12.467, 12.470, 12.473, 12.476, 12.479, 12.482, 12.485],
        "accepted": [0, 1, 3, 6, 9, 13, 18, 20],
        "trials": [20, 20, 20, 20, 20, 20, 20, 20],
        "limit": 12.475,
        "side": "lower",
    }))
    .unwrap();
    let near = |value: &Value, shown: f64, places: i32| {
        let value = value.as_f64().unwrap();
        assert!((value - shown).abs() <= 0.5 * 10f64.powi(-places) + 1e-15, "{value} against {shown}");
    };
    near(&out["bias"], -0.0005054, 7);
    near(&out["preadjusted"], 0.0291475, 7);
    near(&out["repeatability"], 0.0269884, 7);
    near(&out["intercept"], -2204.98, 2);
    near(&out["slope"], 176.745, 3);
    near(&out["rSquared"], 0.983143, 6);
    near(&out["test"]["t"], 0.586149, 6);
    near(&out["test"]["p"], 0.564675, 6);
    assert_eq!(out["test"]["df"], 19);
    assert_eq!(out["aiagReady"], true);
}

#[test]
fn refuses_what_it_cannot_work_out() {
    let refuse = |input: Value| engine(&input).unwrap_err();
    let base = |accepted: Value, trials: Value| json!({ "references": [1, 2, 3, 4], "accepted": accepted, "trials": trials, "limit": 2.5, "side": "lower" });
    assert!(refuse(base(json!([0, 0, 20, 20]), json!([20, 20, 20, 20]))).contains("at least 2 parts"));
    assert!(refuse(base(json!([0, 5, 21, 20]), json!([20, 20, 20, 20]))).contains("no more acceptances"));
    assert!(refuse(base(json!([0, 5.5, 10, 20]), json!([20, 20, 20, 20]))).contains("whole number"));
    assert!(refuse(base(json!([0, 5, 10, 20]), json!([20, 0, 20, 20]))).contains("at least 1 trial"));
    assert!(refuse(base(json!([0, 5, 10]), json!([20, 20, 20, 20]))).contains("Every part"));
    let same = json!({ "references": [1, 1, 1], "accepted": [0, 5, 10], "trials": [20, 20, 20], "limit": 1, "side": "upper" });
    assert!(refuse(same).contains("different reference values"));
    let flat = json!({ "references": [1, 2, 3], "accepted": [10, 10, 10], "trials": [20, 20, 20], "limit": 2, "side": "lower" });
    assert!(refuse(flat).contains("do not change"));
}

/// Without the manual's design its t test is not given; the regression method still is.
#[test]
fn gives_the_manuals_test_only_for_its_design() {
    let input = |method: &str| json!({ "references": [1, 2, 3, 4, 5, 6, 7], "accepted": [0, 3, 6, 10, 14, 17, 20], "trials": vec![20; 7], "limit": 4, "side": "lower", "method": method });
    let out = engine(&input("aiag")).unwrap();
    assert_eq!(out["aiagReady"], false);
    assert!(out["test"].is_null());
    let out = engine(&input("regression")).unwrap();
    assert_eq!(out["test"]["method"], "regression");
    assert_eq!(out["test"]["df"], 5);
}

/// References near 1e±200 give the same digits as ordinary ones scaled, since they are worked in
/// units of a power of two.
#[test]
fn references_far_from_one_keep_their_digits() {
    let refs = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let accepted = [0, 1, 4, 8, 11, 15, 19, 20];
    let plain = engine(
        &json!({ "references": refs, "accepted": accepted, "trials": vec![20; 8], "limit": 4.5, "side": "lower", "method": "regression" }),
    )
    .unwrap();
    for scale in [2f64.powi(660), 2f64.powi(-660)] {
        let scaled: Vec<f64> = refs.iter().map(|v| v * scale).collect();
        let out = engine(&json!({ "references": scaled, "accepted": accepted, "trials": vec![20; 8], "limit": 4.5 * scale, "side": "lower", "method": "regression" })).unwrap();
        for key in ["rSquared", "atLimit"] {
            agree(&out[key], &plain[key], key, 0.0);
        }
        agree(&out["test"], &plain["test"], "test", 0.0);
        for key in ["bias", "repeatability", "switchPoint"] {
            agree(&json!(out[key].as_f64().unwrap() / scale), &plain[key], key, 1e-3);
        }
        agree(&json!(out["slope"].as_f64().unwrap() * scale), &plain["slope"], "slope", 0.0);
    }
}
