//! Tally, Cross tabulation and chi-square, and Chi-square goodness-of-fit against
//! scripts/references/tablesTests.py, which works each value out in exact fractions (the p-values and
//! logarithms with mpmath at 30 digits) and checks the e-Handbook's wafer defects and diodes,
//! Fisher's lady tasting tea and Mendel's peas: the counts exactly, every other value within a few
//! units in its last place, and the p-values within 1e-14 relatively.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/tables-tests.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn agree(actual: &Value, expected: &Value, path: &str) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            // A p-value of 1e-184 is exp(−422): its exponent's last bits, not the method, set its
            // last digits, so the allowance grows with its logarithm.
            let tail = if path.ends_with(".p") || path.ends_with("fisher") { 1e-14 * (-e.log10() / 20.0).clamp(1.0, 20.0) } else { 4e-16 };
            let slack = tail * e.abs();
            assert!((a - e).abs() <= slack, "{path}: {a} against {e}");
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

fn table(command: &str, input: &Value) -> Result<Value, String> {
    run(&format!("stat.tables.{command}"), &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

#[test]
fn every_reference_case() {
    let references = references();
    let cases = references["cases"].as_array().unwrap();
    assert!(cases.len() >= 25);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let out = table(case["command"].as_str().unwrap(), &case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        agree(&out, &case["expected"], name);
    }
}

#[test]
fn the_published_examples() {
    let references = references();
    let find = |name: &str| references["cases"].as_array().unwrap().iter().find(|case| case["name"] == name).unwrap().clone();
    let wafers = find("e-Handbook 7.4.5, wafer defects by shift and type");
    let out = table("cross-tabulation", &wafers["input"]).unwrap();
    assert_eq!(format!("{:.2}", out["pearson"]["statistic"].as_f64().unwrap()), "19.18");
    assert_eq!(out["pearson"]["df"], 6);
    let tea = find("Fisher, the lady tasting tea");
    let fisher = table("cross-tabulation", &tea["input"]).unwrap()["fisher"].as_f64().unwrap();
    assert!((fisher - 34.0 / 70.0).abs() <= 1e-15, "{fisher}");
    let mendel = find("Mendel's peas against 9:3:3:1");
    let out = table("chi-square-fit", &mendel["input"]).unwrap();
    assert_eq!(format!("{:.3} {:.3}", out["statistic"].as_f64().unwrap(), out["p"].as_f64().unwrap()), "0.470 0.925");
}

#[test]
fn what_each_command_refuses() {
    let factor = |levels: usize, of: Value| json!({ "levels": levels, "of": of });
    let refused = |command: &str, input: Value| table(command, &input).unwrap_err();
    assert!(refused("tally", json!({ "columns": [] })).contains("at least one column"));
    assert!(refused("tally", json!({ "columns": [factor(2, json!([0, 2]))] })).contains("level"));
    let cross =
        |frequencies: Value| json!({ "rows": factor(2, json!([0, 1])), "columns": factor(2, json!([0, 1])), "frequencies": frequencies });
    assert!(refused("cross-tabulation", cross(json!([1.5, 2]))).contains("whole numbers"));
    assert!(refused("cross-tabulation", cross(json!([-1, 2]))).contains("whole numbers"));
    assert!(refused("cross-tabulation", cross(json!([0, 0]))).contains("no counts"));
    let many: Vec<usize> = (0..1001).collect();
    assert!(
        refused("cross-tabulation", json!({ "rows": factor(1001, json!(many)), "columns": factor(1, json!([0])), "frequencies": null }))
            .contains("1000 levels")
    );
    let fit = |counts: Value, test: &str, proportions: Value| json!({ "counts": counts, "test": test, "proportions": proportions });
    assert!(refused("chi-square-fit", fit(json!([3, 4]), "specific", json!([0.5, 0.6]))).contains("add up to 1"));
    assert!(refused("chi-square-fit", fit(json!([3, 4]), "specific", json!([1, 0]))).contains("above 0"));
    assert!(refused("chi-square-fit", fit(json!([3, 4]), "historical", json!([3, null]))).contains("its test proportion"));
    assert!(refused("chi-square-fit", fit(json!([3, 4]), "specific", Value::Null)).contains("Give the test proportions"));
    assert!(refused("chi-square-fit", fit(json!([3.5, 4]), "equal", Value::Null)).contains("whole numbers"));
    assert!(refused("chi-square-fit", fit(json!([null, null]), "equal", Value::Null)).contains("at least one category"));
    assert!(refused("chi-square-fit", json!({ "test": "equal" })).contains("either the counts"));
    let data = json!({ "categories": factor(3, json!([0, 1, 2, 1])), "test": "specific", "proportions": [0.5, 0.5] });
    assert!(refused("chi-square-fit", data).contains("each of the 3 categories"));
}

#[test]
fn totals_past_two_to_the_53_are_refused() {
    let input = json!({
        "rows": { "levels": 1, "of": vec![0; 10] },
        "columns": { "levels": 1, "of": vec![0; 10] },
        "frequencies": vec![1e15; 10],
    });
    assert!(table("cross-tabulation", &input).unwrap_err().contains("9,007,199,254,740,992"));
}

#[test]
fn the_excess_function() {
    use statlab_engine::tables::excess;
    // Where its terms do not cancel, against the closed form; near 0, against its series' first terms.
    for u in [-1.0, -0.9, -0.5, 0.5, 0.75, 3.0, 1e6] {
        let direct = if u == -1.0 { 1.0 } else { (1.0f64 + u) * u.ln_1p() - u };
        assert!((excess(u) - direct).abs() <= 1e-15 * direct.abs(), "{u}: {} against {direct}", excess(u));
    }
    for u in [-1e-3f64, -1e-6, 1e-9, 1e-6, 1e-3] {
        let series: f64 = (2..12).rev().map(|k| (-u).powi(k) / f64::from(k * (k - 1))).sum();
        assert!((excess(u) - series).abs() <= 4e-16 * series, "{u}: {} against {series}", excess(u));
    }
    // Across 0.5, where it changes method, it stays continuous.
    let (below, at) = (excess(0.5 - 1e-15), excess(0.5));
    assert!((below - at).abs() < 1e-14, "{below} {at}");
    assert_eq!(excess(0.0), 0.0);
}

/// Counts that are all 0 leave nothing to test (M4 review: the statistic and p-value came out
/// missing with no word why).
#[test]
fn a_fit_of_counts_all_zero_is_refused() {
    let input = json!({ "counts": [0, 0, 0], "categories": null, "test": "equal", "proportions": null });
    let error = table("chi-square-fit", &input).unwrap_err();
    assert!(error.contains("Every count is 0"), "{error}");
}
