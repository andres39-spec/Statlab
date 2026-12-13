//! The tests of proportions, Poisson rates and variances against the reference values of
//! scripts/references/basicTests.py (mpmath to 30 digits, checked there against Minitab's help,
//! NIST's e-Handbook and SciPy), to 12 significant digits.

use serde_json::{Value, json};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/basic-tests.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// A case's input with each dataset named in a sample's `values` written out.
fn with_datasets(value: &Value, datasets: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| match (key.as_str(), value) {
                    ("values", Value::String(name)) => (key.clone(), datasets[name].clone()),
                    _ => (key.clone(), with_datasets(value, datasets)),
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(|item| with_datasets(item, datasets)).collect()),
        other => other.clone(),
    }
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

#[test]
fn reproduces_the_reference_cases() {
    let refs = references();
    let cases = refs["cases"].as_array().unwrap();
    assert!(cases.len() >= 100, "{}", cases.len());
    for case in cases {
        let command = format!("stat.basic.{}", case["command"].as_str().unwrap());
        let input = with_datasets(&case["input"], &refs["datasets"]);
        let output = statlab_engine::run(&command, &input.to_string()).unwrap_or_else(|error| panic!("{}: {error}", case["name"]));
        let output: Value = serde_json::from_str(&output).unwrap();
        let actual = if output.get("samples").is_some() { &output["samples"] } else { &output };
        agree(actual, &case["expected"], case["name"].as_str().unwrap());
    }
}

fn run(command: &str, input: Value) -> Result<Value, String> {
    statlab_engine::run(command, &input.to_string()).map(|output| serde_json::from_str(&output).unwrap()).map_err(|error| error.to_string())
}

#[test]
fn refuses_impossible_counts() {
    for sample in [json!({ "events": 5, "trials": 4 }), json!({ "events": 1.5, "trials": 4 }), json!({ "events": 0, "trials": 0 })] {
        let input = json!({ "samples": [sample], "hypothesized": 0.5, "alternative": "not-equal", "level": 0.95, "method": "exact" });
        assert!(run("stat.basic.one-proportion", input).is_err());
    }
    let input = json!({ "samples": [{ "values": [1, 2.5, null] }], "length": 1, "hypothesized": 1, "alternative": "not-equal", "level": 0.95, "method": "exact" });
    assert!(run("stat.basic.one-poisson", input).unwrap_err().contains("whole numbers"));
    let input = json!({ "samples": [{ "values": [3, 3, 3] }], "hypothesized": 1, "alternative": "not-equal", "level": 0.95 });
    assert!(run("stat.basic.one-variance", input).unwrap_err().contains("above 0"));
}

#[test]
fn adjusted_blaker_intervals_are_nested_and_agree_with_their_test() {
    for (x, n) in [(0, 10), (1, 10), (4, 17), (29, 30), (130, 400)] {
        let interval = |level: f64| {
            let input = json!({ "samples": [{ "events": x, "trials": n }], "hypothesized": null, "alternative": "not-equal", "level": level, "method": "exact" });
            let row = run("stat.basic.one-proportion", input).unwrap()["samples"][0].clone();
            (row["lower"].as_f64().unwrap(), row["upper"].as_f64().unwrap())
        };
        let (narrow, wide) = (interval(0.9), interval(0.99));
        assert!(wide.0 <= narrow.0 && narrow.1 <= wide.1, "{x} of {n}: {narrow:?} {wide:?}");
        // A hypothesized proportion just inside the 95% interval has a p-value above 0.05, and
        // one just outside it has one at 0.05 or below.
        let (lower, upper) = interval(0.95);
        for (p0, inside) in [(lower + 1e-7, true), (upper - 1e-7, true), (lower - 1e-7, false), (upper + 1e-7, false)] {
            if !(p0 > 0.0 && p0 < 1.0) {
                continue;
            }
            let input = json!({ "samples": [{ "events": x, "trials": n }], "hypothesized": p0, "alternative": "not-equal", "level": 0.95, "method": "exact" });
            let p = run("stat.basic.one-proportion", input).unwrap()["samples"][0]["p"].as_f64().unwrap();
            assert_eq!(p > 0.05, inside, "{x} of {n} against {p0}: {p}");
        }
    }
}

#[test]
fn fishers_test_of_tens_of_millions_of_trials_is_quick() {
    // The tails are summed outward until their terms stop mattering, a few hundred thousand terms
    // here rather than 40 million; the p-value is near the pooled normal test's.
    let started = std::time::Instant::now();
    let input = json!({ "first": { "events": 20_000_000, "trials": 40_000_000 }, "second": { "events": 20_010_000, "trials": 40_000_000 },
        "hypothesized": 0, "alternative": "not-equal", "level": 0.95, "pooled": true });
    let out = run("stat.basic.two-proportions", input).unwrap();
    assert!(started.elapsed().as_secs() < 30, "{:?}", started.elapsed());
    let (fisher, normal) = (out["fisher"].as_f64().unwrap(), out["p"].as_f64().unwrap());
    assert!(fisher > 0.0 && (fisher / normal - 1.0).abs() < 0.01, "{fisher} {normal}");
}
