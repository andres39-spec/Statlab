//! The attribute agreement analysis against the reference values of
//! scripts/references/attributeAgreement.py (exact fractions and mpmath to 40 digits, checked there
//! against statsmodels' `fleiss_kappa` and SciPy's beta quantiles, mid-ranks and `kendalltau`), to
//! 1e-12 of each value.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/attribute-agreement.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Within 1e-12 of the value, or 1e-14 absolutely (a kappa or tau of 0 is a difference).
fn agree(actual: &Value, expected: &Value, path: &str) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            assert!((a - e).abs() <= 1e-12 * e.abs() + 1e-14, "{path}: {a} against {e}");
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

fn engine(input: &Value) -> Result<Value, String> {
    run("stat.quality.attribute-agreement", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

#[test]
fn matches_the_reference_cases() {
    let cases = references()["cases"].as_array().unwrap().clone();
    assert!(cases.len() >= 10);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let out = engine(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        agree(&out, &case["expected"], name);
    }
}

/// StatLab's own study of four inspectors grading 50 painted panels twice, to the digits SciPy and
/// statsmodels give it in doubles (scripts/references/attributeAgreement.py's `check_study`): Clopper
/// and Pearson's limits from SciPy's beta quantiles, Fleiss' kappas by statsmodels' `fleiss_kappa`,
/// Kendall's W from SciPy's mid-ranks and tau-b by SciPy's `kendalltau`.
#[test]
fn reproduces_the_panel_study() {
    let case = references()["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "Four inspectors grade 50 painted panels twice")
        .unwrap()
        .clone();
    let out = engine(&case["input"]).unwrap();
    let near = |value: &Value, shown: f64, places: i32| {
        let value = value.as_f64().unwrap();
        assert!((value - shown).abs() <= 0.5 * 10f64.powi(-places) + 1e-12, "{value} against {shown}");
    };
    assert_eq!(out["within"][2]["matched"], 38);
    near(&out["within"][2]["lower"], 61.83, 2);
    near(&out["within"][2]["upper"], 86.94, 2);
    near(&out["within"][0]["lower"], 73.26, 2);
    near(&out["within"][1]["kappa"][5]["kappa"], 0.77472, 5);
    near(&out["within"][1]["kappa"][5]["se"], 0.070844, 6);
    near(&out["within"][2]["kendall"]["coef"], 0.96931, 5);
    near(&out["vsStandard"][2]["kappa"][5]["kappa"], 0.84987, 5);
    near(&out["vsStandard"][3]["kendall"]["coef"], 0.967694, 6);
    near(&out["vsStandard"][0]["kendall"]["z"], 14.0063, 4);
    assert_eq!(out["between"]["matched"], 23);
    near(&out["between"]["kappa"][5]["kappa"], 0.793644, 6);
    near(&out["between"]["kendall"]["chiSquare"], 377.448, 3);
    near(&out["allVsStandard"]["kappa"][5]["kappa"], 0.890533, 6);
    near(&out["allVsStandard"]["kendall"]["coef"], 0.958683, 6);
}

#[test]
fn refuses_what_it_cannot_work_out() {
    let refuse = |input: Value| engine(&input).unwrap_err();
    assert!(refuse(json!({ "categories": 1, "ratings": [[[0, 0]]] })).contains("categories"));
    assert!(refuse(json!({ "categories": 2, "ratings": [[[0, 1], [1]]] })).contains("same number of times"));
    assert!(refuse(json!({ "categories": 2, "ratings": [[[0, 1]], [[0, 1], [1, 1]]] })).contains("same number of times"));
    assert!(refuse(json!({ "categories": 2, "ratings": [[[0, 2]]] })).contains("one of the categories"));
    assert!(refuse(json!({ "categories": 2, "ratings": [[[0, 1]]], "standard": [0, 1] })).contains("standard"));
    assert!(refuse(json!({ "categories": 2, "ratings": [[[0, 1]]], "level": 1 })).contains("confidence"));
    assert!(refuse(json!({ "categories": 2, "ratings": [] })).contains("at least one appraiser"));
    assert!(refuse(json!({ "categories": 3, "ratings": [[[0], [1], [2], [1]]] })).contains("nothing to compare"));
}

/// What each table needs: two trials for within, two appraisers for between, a standard for the
/// rest, ordered categories for Kendall's coefficients and two categories for the disagreements.
#[test]
fn gives_each_table_only_when_it_applies() {
    let one = engine(&json!({ "categories": 3, "ratings": [[[0], [1], [2], [1]]], "standard": [0, 1, 2, 2] })).unwrap();
    assert!(one["within"].is_null() && one["between"].is_null() && one["vsStandard"][0]["matched"] == 3);
    let out = engine(&json!({ "categories": 3, "ratings": [[[0, 0], [1, 2], [2, 2], [1, 1]]], "standard": [0, 1, 2, 1] })).unwrap();
    assert!(out["within"][0]["kendall"].is_null());
    assert!(out["vsStandard"][0]["disagreement"].is_null());
    assert!(out["within"][0].get("disagreement").is_none());
    let binary =
        engine(&json!({ "categories": 2, "ratings": [[[0, 0], [1, 0], [1, 1], [0, 0]]], "standard": [0, 1, 0, 1], "ordered": true }))
            .unwrap();
    let d = &binary["vsStandard"][0]["disagreement"];
    assert_eq!((d["firstAsSecond"].as_u64(), d["secondAsFirst"].as_u64(), d["mixed"].as_u64()), (Some(1), Some(1), Some(1)));
    assert!(binary["vsStandard"][0]["kendall"]["coef"].is_number());
}
