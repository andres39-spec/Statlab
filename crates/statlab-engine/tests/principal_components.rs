//! Principal components (P9), held to scripts/references/principalComponents.py (mpmath at 40
//! digits, its own symmetric eigensolver): the e-Handbook's wafers (section 6.5.5.2), the Learn
//! article's resin lots, the coffee roastery's tasting panel, ties, zeros, missing values, values a
//! billion off and near 1e±150, and the refusals.

use serde_json::{Value, json};
use statlab_engine::principal_components::{PrincipalComponentsInput, principal_components};

fn cases() -> Vec<Value> {
    let text =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/principal-components.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

fn run(input: &Value) -> Result<Value, String> {
    let input: PrincipalComponentsInput = serde_json::from_value(input.clone()).unwrap();
    principal_components(&input).map_err(|e| e.to_string())
}

/// The largest difference between `got` and `expected` over every number the reference gives, each
/// against `scale` (or its own size, if larger), with its path; anything else that differs is
/// infinitely far.
fn worst(path: &str, got: &Value, expected: &Value, scale: f64, out: &mut (f64, String)) {
    match expected {
        Value::Array(items) => {
            if got.as_array().map(Vec::len) != Some(items.len()) {
                *out = (f64::INFINITY, format!("{path}: {got} against {expected}"));
                return;
            }
            for (i, item) in items.iter().enumerate() {
                worst(&format!("{path}[{i}]"), &got[i], item, scale, out);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let Some(have) = got.as_f64() else {
                *out = (f64::INFINITY, format!("{path}: missing, expected {want}"));
                return;
            };
            let gap = (have - want).abs() / want.abs().max(scale).max(1e-300);
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {}
    }
}

#[test]
fn matches_the_reference_cases() {
    let mut checked = 0;
    for case in cases() {
        let name = case["name"].as_str().unwrap();
        if let Some(why) = case.get("refused") {
            assert!(run(&case["input"]).is_err(), "{name} should be refused ({why})");
            continue;
        }
        let got = run(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        let want = &case["output"];
        let top = want["eigenvalues"][0].as_f64().unwrap();
        let mut out = (0.0, String::new());
        for (key, scale) in [
            ("eigenvalues", top),
            ("proportion", 1.0),
            ("cumulative", 1.0),
            ("vectors", 1.0),
            ("scores", top.sqrt()),
            ("matrix", want["matrix"][0][0].as_f64().unwrap().abs()),
            ("sds", 0.0),
        ] {
            worst(key, &got[key], &want[key], scale, &mut out);
        }
        let sds: Vec<f64> = want["sds"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        for (j, mean) in want["means"].as_array().unwrap().iter().enumerate() {
            worst(&format!("means[{j}]"), &got["means"][j], mean, sds[j], &mut out);
        }
        assert!(out.0 <= 1e-13, "{name}: {}", out.1);
        for key in ["n", "leftOut", "rows", "ties", "zeros", "above"] {
            assert_eq!(got[key], want[key], "{name}: {key}");
        }
        checked += 1;
    }
    assert!(checked >= 20, "only {checked} cases");
}

fn rounded(v: &Value, digits: i32) -> f64 {
    (v.as_f64().unwrap() * 10f64.powi(digits)).round() / 10f64.powi(digits)
}

/// The e-Handbook's printed values (section 6.5.5.2), to the digits it prints (its PC2 coefficient
/// 0.9179 is cut to 0.91 there, so PC2 is held by the reference file only).
#[test]
fn reproduces_the_e_handbook() {
    let wafers = [
        [7.0, 4.0, 3.0],
        [4.0, 1.0, 8.0],
        [6.0, 3.0, 5.0],
        [8.0, 6.0, 1.0],
        [8.0, 5.0, 7.0],
        [7.0, 2.0, 9.0],
        [5.0, 3.0, 3.0],
        [9.0, 5.0, 8.0],
        [7.0, 4.0, 5.0],
        [8.0, 2.0, 2.0],
    ];
    let columns: Vec<Vec<f64>> = (0..3).map(|j| wafers.iter().map(|r| r[j]).collect()).collect();
    let got = run(&json!({ "columns": columns, "matrix": "correlation" })).unwrap();
    let values: Vec<f64> = (0..3).map(|k| rounded(&got["eigenvalues"][k], 3)).collect();
    assert_eq!(values, [1.769, 0.927, 0.304]);
    let cumulative: Vec<f64> = (0..3).map(|k| rounded(&got["cumulative"][k], 3)).collect();
    assert_eq!(cumulative, [0.590, 0.899, 1.0]);
    let vector = |k: usize| -> Vec<f64> { (0..3).map(|j| rounded(&got["vectors"][k][j], 2)).collect() };
    assert_eq!(vector(0), [0.64, 0.69, -0.34]);
    assert_eq!(vector(2), [-0.66, 0.72, 0.20]);
}

#[test]
fn refuses_what_it_cannot_use() {
    let refused = |input: Value| run(&input).unwrap_err();
    assert!(refused(json!({ "columns": [[1.0, 2.0, 3.0]] })).contains("2 to 50 columns"));
    assert!(refused(json!({ "columns": [[1.0, 2.0, 3.0], [4.0, 4.0, 4.0]] })).contains("column 2"));
    assert!(refused(json!({ "columns": [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]], "matrix": "other" })).contains("correlation or the covariance"));
    assert!(refused(json!({ "columns": [[1.0, 2.0, 3.0], [4.0, 5.0, 7.0]], "components": 3 })).contains("number of components"));
    assert!(
        refused(json!({ "columns": [[1e200, 2e200, 3e200], [4.0, 5.0, 7.0]], "matrix": "covariance" })).contains("too large or too small")
    );
    // The correlation matrix of the same columns is fine.
    assert!(run(&json!({ "columns": [[1e200, 2e200, 3e200], [4.0, 5.0, 7.0]] })).is_ok());
    // 0.1 + 0.2 and 0.3 differ only by rounding: no spread.
    assert!(refused(json!({ "columns": [[1.0, 2.0, 3.0], [0.1 + 0.2, 0.3, 0.3]] })).contains("column 2"));
}

/// Fifty columns of a hundred rows, the most columns: the eigenvalues sum to 50 and the Jacobi
/// rotations settle.
#[test]
fn takes_fifty_columns() {
    use statlab_core::random::Random;
    let mut random = statlab_core::random::create_random(7);
    let columns: Vec<Vec<f64>> = (0..50).map(|_| (0..100).map(|_| random.next()).collect()).collect();
    let got = run(&json!({ "columns": columns, "components": 3 })).unwrap();
    let total: f64 = got["eigenvalues"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).sum();
    assert!((total - 50.0).abs() < 1e-12, "{total}");
    assert_eq!(got["vectors"].as_array().unwrap().len(), 3);
}

/// The most the analysis takes, 50 columns of 100,000 rows with every component's scores: 6.4 s
/// natively at the P9 gate review, now a fraction of that (here generously bounded, since the
/// tests run unoptimized).
#[test]
fn the_most_rows_and_columns_with_every_score() {
    use statlab_core::random::Random;
    let mut random = statlab_core::random::create_random(11);
    let columns: Vec<Vec<f64>> = (0..50).map(|_| (0..100_000).map(|_| random.next()).collect()).collect();
    let started = std::time::Instant::now();
    let got = run(&json!({ "columns": columns, "scores": true })).unwrap();
    let took = started.elapsed().as_secs_f64();
    eprintln!("50 columns × 100,000 rows with scores: {took:.2} s");
    assert!(took < 120.0, "{took} s");
    assert_eq!(got["scores"].as_array().unwrap().len(), 100_000);
}
