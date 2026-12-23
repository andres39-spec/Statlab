//! Correlation, covariance, the outlier test and the Poisson goodness-of-fit test against the
//! reference values of scripts/references/associationTests.py (mpmath to 30 digits, checked there
//! against NIST's Norris data, the e-Handbook's Grubbs example, Bortkiewicz's horse kicks and
//! SciPy), to 12 significant digits.

use serde_json::{Value, json};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/association-tests.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// A case's input with each dataset named in `values` or `columns` written out.
fn with_datasets(input: &Value, datasets: &Value) -> Value {
    let mut input = input.clone();
    if let Some(name) = input["values"].as_str() {
        input["values"] = datasets[name].clone();
    }
    if let Some(names) = input["columns"].as_array() {
        input["columns"] = names.iter().map(|name| datasets[name.as_str().unwrap()].clone()).collect();
    }
    input
}

fn agree(actual: &Value, expected: &Value, path: &str) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            let ok = if e == 0.0 { a.abs() < 1e-300 } else { (a - e).abs() <= 1e-12 * e.abs() };
            assert!(ok, "{path}: {a} against {e}");
        }
        (Value::Object(a), Value::Object(e)) => {
            for (key, value) in e {
                agree(a.get(key).unwrap_or_else(|| panic!("{path}.{key} is missing")), value, &format!("{path}.{key}"));
            }
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}");
            for (index, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{index}]"));
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

fn run(command: &str, input: Value) -> Result<Value, String> {
    statlab_engine::run(command, &input.to_string()).map(|output| serde_json::from_str(&output).unwrap()).map_err(|error| error.to_string())
}

#[test]
fn reproduces_the_reference_cases() {
    let refs = references();
    let cases = refs["cases"].as_array().unwrap();
    assert!(cases.len() >= 17, "{}", cases.len());
    for case in cases {
        let command = format!("stat.basic.{}", case["command"].as_str().unwrap());
        let input = with_datasets(&case["input"], &refs["datasets"]);
        let output = run(&command, input).unwrap_or_else(|error| panic!("{}: {error}", case["name"]));
        let actual = match (output.get("pairs"), output.get("samples")) {
            (Some(pairs), _) => pairs,
            (_, Some(samples)) => samples,
            _ => &output,
        };
        agree(actual, &case["expected"], case["name"].as_str().unwrap());
    }
}

#[test]
fn a_perfect_line_has_no_doubt() {
    let output =
        run("stat.basic.correlation", json!({ "columns": [[1, 2, 3, 4, 5], [3, 5, 7, 9, 11]], "method": "pearson", "level": 0.95 }))
            .unwrap();
    let pair = &output["pairs"][0];
    assert_eq!((pair["r"].as_f64(), pair["p"].as_f64(), pair["lower"].as_f64()), (Some(1.0), Some(0.0), Some(1.0)));
    let output = run("stat.basic.correlation", json!({ "columns": [[1, 2, 3], [3, 1, 2]], "method": "pearson", "level": 0.95 })).unwrap();
    assert!(output["pairs"][0]["lower"].is_null(), "three rows give no interval");
}

#[test]
fn refuses_what_the_tests_cannot_take() {
    let fit = |values: Value, frequencies: Value, historical: Value| {
        run("stat.basic.poisson-fit", json!({ "values": values, "frequencies": frequencies, "historical": historical }))
    };
    assert!(fit(json!([1, 2.5]), Value::Null, Value::Null).unwrap_err().contains("whole numbers"));
    assert!(fit(json!([1, -1]), Value::Null, Value::Null).unwrap_err().contains("whole numbers"));
    assert!(fit(json!([0, 0, 0]), Value::Null, Value::Null).unwrap_err().contains("above 0"));
    assert!(fit(json!([1, 2]), json!([1]), Value::Null).unwrap_err().contains("frequencies"));
    assert!(fit(json!([null]), Value::Null, Value::Null).is_err());
    assert!(run("stat.basic.correlation", json!({ "columns": [[1, 2]], "method": "pearson", "level": 0.95 })).is_err());
    assert!(run("stat.basic.correlation", json!({ "columns": [[1], [2]], "method": "pearson", "level": 1 })).is_err());
}

#[test]
fn a_frequency_of_zero_leaves_its_count_out() {
    let with =
        run("stat.basic.poisson-fit", json!({ "values": [0, 1, 2, 3, 9], "frequencies": [2, 6, 10, 10, 0], "historical": null })).unwrap();
    let without =
        run("stat.basic.poisson-fit", json!({ "values": [0, 1, 2, 3], "frequencies": [2, 6, 10, 10], "historical": null })).unwrap();
    assert_eq!(with, without);
}

#[test]
fn a_wide_spread_of_counts_is_grouped_in_one_pass() {
    // Millions of unlikely integers between the counts: each group's sum runs along, so this takes
    // a moment rather than a sum of every prefix.
    let started = std::time::Instant::now();
    let out = run(
        "stat.basic.poisson-fit",
        json!({ "values": [0, 5_000_000, 10_000_000], "frequencies": [1_000_000, 1_000_000, 1_000_000], "historical": null }),
    )
    .unwrap();
    assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
    let categories = out["categories"].as_array().unwrap();
    let observed: f64 = categories.iter().map(|category| category["observed"].as_f64().unwrap()).sum();
    assert_eq!(observed, 3_000_000.0);
    let probability: f64 = categories.iter().map(|category| category["probability"].as_f64().unwrap()).sum();
    assert!((probability - 1.0).abs() < 1e-9, "{probability}");
}

#[test]
fn a_line_with_a_trace_of_noise_keeps_its_interval_below_1() {
    // r rounds to 1, but 1 − r² from the residuals is about 3e-20: Fisher's z comes from that, so
    // the interval has finite ends (the lower is 1 − 4e-20, which rounds to 1) where artanh(1) is
    // infinite, and the Show-code Python's math.atanh(1) raises.
    let x: Vec<f64> = (1..=20).map(f64::from).collect();
    let y: Vec<f64> = x.iter().enumerate().map(|(i, v)| v + if i % 2 == 0 { 1e-9 } else { -1e-9 }).collect();
    let out = run("stat.basic.correlation", json!({ "columns": [x, y], "method": "pearson", "level": 0.95 })).unwrap();
    let pair = &out["pairs"][0];
    let (r, lower, upper) = (pair["r"].as_f64().unwrap(), pair["lower"].as_f64().unwrap(), pair["upper"].as_f64().unwrap());
    assert_eq!(r, 1.0);
    assert!(lower.is_finite() && lower > 0.999_999_999_999 && lower <= 1.0, "{lower}");
    assert!(upper <= 1.0 && upper >= lower, "{upper}");
    assert!(pair["p"].as_f64().unwrap() < 1e-100);
}

#[test]
fn a_count_where_the_poisson_expects_none_has_an_infinite_statistic() {
    // At a mean of 5,000,000 the probability of 0 is e^−5,000,000, which no double holds: the
    // category of 0 expects no counts and has 5, so its contribution and the statistic are
    // infinite (null in JSON), and with no degrees of freedom left there is no p-value.
    let out = run("stat.basic.poisson-fit", json!({ "values": [0, 10_000_000], "frequencies": [5, 5], "historical": null })).unwrap();
    let first = &out["categories"][0];
    assert_eq!((first["expected"].as_f64(), first["observed"].as_f64()), (Some(0.0), Some(5.0)), "{out}");
    assert!(first["contribution"].is_null() && out["statistic"].is_null() && out["p"].is_null(), "{out}");
    // With a historical mean the test has degrees of freedom, and its p-value is 0.
    let out =
        run("stat.basic.poisson-fit", json!({ "values": [0, 1, 2, 3, 4], "frequencies": [3, 3, 3, 3, 3], "historical": 1e7 })).unwrap();
    assert!(out["df"].as_i64().unwrap() > 0 && out["statistic"].is_null(), "{out}");
    assert_eq!(out["p"].as_f64(), Some(0.0), "{out}");
}
