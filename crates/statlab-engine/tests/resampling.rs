//! The 1-sample bootstrap, the 2-sample bootstrap and the randomization test against
//! scripts/references/resampling.py, which draws the same resamples with NumPy's own generator,
//! works each statistic out with NumPy and counts the randomization test's splits in exact decimal
//! fractions; it reproduces the three Learn articles' worked examples. Counts, sizes and bins
//! exactly; statistics within a few units in their last place.

use serde_json::Value;
use statlab_engine::run;

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/resampling.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn agree(actual: &Value, expected: &Value, path: &str) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            // NumPy's reductions along a row and the engine's pairwise sums add alike; the medians
            // and order statistics are the values themselves.
            assert!((a - e).abs() <= 1e-14 * e.abs().max(f64::MIN_POSITIVE), "{path}: {a} against {e}");
        }
        (Value::Object(a), Value::Object(e)) => {
            assert_eq!(a.len(), e.len(), "{path}: keys {:?} against {:?}", a.keys().collect::<Vec<_>>(), e.keys().collect::<Vec<_>>());
            for (key, value) in e {
                agree(a.get(key).unwrap_or_else(|| panic!("{path}.{key} is missing")), value, &format!("{path}.{key}"));
            }
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}: lengths");
            for (i, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{i}]"));
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

#[test]
fn every_reference_case_agrees() {
    let all = references();
    let cases = all["cases"].as_array().unwrap();
    assert!(cases.len() >= 50, "{} cases", cases.len());
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let outcome = run(case["command"].as_str().unwrap(), &case["input"].to_string());
        match case.get("error") {
            Some(message) => assert_eq!(outcome.unwrap_err().to_string(), message.as_str().unwrap(), "{name}"),
            None => {
                let output: Value = serde_json::from_str(&outcome.unwrap_or_else(|e| panic!("{name}: {e}"))).unwrap();
                agree(&output, &case["output"], name);
            }
        }
    }
}

fn output(command: &str, input: Value) -> Value {
    serde_json::from_str(&run(command, &input.to_string()).unwrap()).unwrap()
}

#[test]
fn reproduces_the_learn_articles() {
    let stops = [8, 11, 38, 19, 4, 12, 8, 13, 4, 14, 14, 36, 15, 17, 4, 58, 3, 26, 10, 6];
    let one = |statistic: &str| {
        output(
            "stat.resampling.bootstrap-one",
            serde_json::json!({ "samples": [stops], "statistic": statistic, "resamples": 10000, "seed": 2026, "level": 0.95, "interval": "two-sided" }),
        )["samples"][0]["bootstrap"]
            .clone()
    };
    let median = one("median");
    assert_eq!((median["lower"].as_f64(), median["upper"].as_f64()), (Some(8.0), Some(16.0)));
    assert_eq!(format!("{:.2}", median["stdev"].as_f64().unwrap()), "2.12");
    let mean = one("mean");
    assert_eq!((mean["lower"].as_f64(), mean["upper"].as_f64()), (Some(10.65), Some(22.45)));
    assert_eq!(format!("{:.2}", mean["stdev"].as_f64().unwrap()), "3.03");
    let old = [32, 26, 39, 49, 63, 44, 35, 32, 55, 74, 46, 27, 30, 74, 45];
    let new = [17, 31, 21, 26, 27, 25, 39, 31, 26, 37, 43, 18];
    let two = |statistic: &str| {
        output(
            "stat.resampling.bootstrap-two",
            serde_json::json!({ "first": old, "second": new, "statistic": statistic, "resamples": 10000, "seed": 2026, "level": 0.95, "interval": "two-sided" }),
        )
    };
    let medians = two("median");
    assert_eq!(medians["statistic"].as_f64(), Some(17.5));
    assert_eq!((medians["bootstrap"]["lower"].as_f64(), medians["bootstrap"]["upper"].as_f64()), (Some(3.0), Some(26.0)));
    let means = two("mean");
    let ends = (means["bootstrap"]["lower"].as_f64().unwrap(), means["bootstrap"]["upper"].as_f64().unwrap());
    assert_eq!((format!("{:.1}", ends.0), format!("{:.1}", ends.1)), ("7.7".to_owned(), "25.4".to_owned()));
    let a = [14.0, 15.3, 12.9, 10.7, 12.2, 10.4, 14.3, 20.9];
    let b = [9.5, 9.1, 12.7, 12.2, 11.4, 8.3, 10.9, 13.6];
    let test = |alternative: &str, method: &str| {
        output(
            "stat.resampling.randomization",
            serde_json::json!({ "first": a, "second": b, "statistic": "mean", "alternative": alternative, "method": method, "resamples": 10000, "seed": 2026 }),
        )
    };
    let exact = test("not-equal", "auto");
    assert_eq!(
        (exact["method"].as_str(), exact["splits"].as_f64(), exact["extreme"].as_f64()),
        (Some("exact"), Some(12870.0), Some(506.0))
    );
    assert_eq!(format!("{:.3}", exact["p"].as_f64().unwrap()), "0.039");
    assert_eq!(test("not-equal", "sampled")["extreme"].as_f64(), Some(403.0));
    assert_eq!(test("greater", "auto")["extreme"].as_f64(), Some(253.0));
}
