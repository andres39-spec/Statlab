//! The tests of means against the reference values of scripts/references/meansTests.py (mpmath to
//! 30 digits, checked there against NIST's e-Handbook, Student's sleep data, Montgomery and Runger's
//! burning rate and SciPy), to 12 significant digits.

use serde_json::{Map, Value, json};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/means-tests.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// The engine's input for a case: its settings, with its datasets as samples or columns.
fn input(case: &Value, datasets: &Value) -> Value {
    let mut input: Map<String, Value> = case["settings"].as_object().unwrap().clone();
    let data = &case["data"];
    let values = |name: &Value| json!({ "values": datasets[name.as_str().unwrap()] });
    if let Some(samples) = data["samples"].as_array() {
        input.insert("samples".into(), samples.iter().map(values).collect());
    } else if case["command"] == "paired-t" {
        input.insert("first".into(), datasets[data["first"].as_str().unwrap()].clone());
        input.insert("second".into(), datasets[data["second"].as_str().unwrap()].clone());
    } else if case["command"] == "two-t" {
        input.insert("first".into(), values(&data["first"]));
        input.insert("second".into(), values(&data["second"]));
    } else {
        input.insert("samples".into(), json!([data["summary"]]));
    }
    Value::Object(input)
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
    assert!(cases.len() >= 20);
    for case in cases {
        let command = format!("stat.basic.{}", case["command"].as_str().unwrap());
        let output = statlab_engine::run(&command, &input(case, &refs["datasets"]).to_string()).unwrap();
        let output: Value = serde_json::from_str(&output).unwrap();
        let actual = if output.get("samples").is_some() { &output["samples"] } else { &output };
        agree(actual, &case["expected"], case["name"].as_str().unwrap());
    }
}

fn run(command: &str, input: Value) -> Value {
    serde_json::from_str(&statlab_engine::run(command, &input.to_string()).unwrap()).unwrap()
}

#[test]
fn gives_no_test_where_the_data_cannot_give_one() {
    // One value has no standard deviation; equal values have none above 0.
    for values in [json!([5]), json!([4, 4, 4]), json!([null])] {
        let output = run(
            "stat.basic.one-t",
            json!({ "samples": [{ "values": values }], "hypothesized": 3, "alternative": "not-equal", "level": 0.95 }),
        );
        let row = &output["samples"][0];
        assert_eq!(
            (&row["statistic"], &row["p"], &row["lower"], &row["upper"]),
            (&Value::Null, &Value::Null, &Value::Null, &Value::Null),
            "{values}"
        );
    }
    // A Z test needs only one value, since σ is known.
    let output = run(
        "stat.basic.one-z",
        json!({ "samples": [{ "values": [5] }], "sigma": 2, "hypothesized": 3, "alternative": "greater", "level": 0.95 }),
    );
    let row = &output["samples"][0];
    assert_eq!((row["statistic"].as_f64(), row["upper"].clone()), (Some(1.0), Value::Null));
    assert!((row["p"].as_f64().unwrap() - 0.15865525393145707).abs() < 1e-15);
    let output = run(
        "stat.basic.paired-t",
        json!({ "first": [1, 2, null], "second": [3, 4, 5, 6], "hypothesized": 0, "alternative": "less", "level": 0.95 }),
    );
    assert_eq!((output["missing"].as_f64(), &output["statistic"], &output["upper"]), (Some(2.0), &Value::Null, &Value::Null));
    assert!(output.get("lower").is_some_and(Value::is_null));
}

#[test]
fn refuses_inputs_a_dialog_never_sends() {
    let base = json!({ "samples": [{ "values": [1, 2] }], "hypothesized": null, "alternative": "not-equal", "level": 0.95 });
    assert!(statlab_engine::run("stat.basic.one-z", &base.to_string()).is_err(), "a Z without σ");
    let mut with_sigma = base.clone();
    with_sigma["sigma"] = json!(1);
    assert!(statlab_engine::run("stat.basic.one-t", &with_sigma.to_string()).is_err(), "a t with σ");
    let mut level = base.clone();
    level["level"] = json!(95);
    assert!(statlab_engine::run("stat.basic.one-t", &level.to_string()).is_err(), "a level of 95");
    let both = json!({ "first": [1, 2], "second": [3, 4], "summary": { "n": 2, "mean": 1, "stdev": 1 }, "hypothesized": 0, "alternative": "less", "level": 0.95 });
    assert!(statlab_engine::run("stat.basic.paired-t", &both.to_string()).is_err(), "columns and a summary");
}

#[test]
fn welch_degrees_of_freedom_do_not_depend_on_the_scale() {
    // Welch's degrees of freedom depend only on the variances' ratio, so standard deviations of
    // 1e100 or 1e-100, whose variances' squares overflow or underflow, give those of 1.
    let df = |scale: f64| {
        let sample = |n: f64, stdev: f64| json!({ "n": n, "mean": 0, "stdev": stdev * scale });
        let output = run(
            "stat.basic.two-t",
            json!({
                "first": sample(10.0, 1.0), "second": sample(15.0, 2.0),
                "hypothesized": 0, "alternative": "not-equal", "level": 0.95, "pooled": false,
            }),
        );
        output["df"].as_f64().unwrap()
    };
    let expected = df(1.0);
    assert!((expected - 21.7179487179487).abs() < 1e-12, "{expected}");
    for scale in [1e100, 1e-100] {
        assert!((df(scale) - expected).abs() <= 1e-13 * expected, "{scale}: {} against {expected}", df(scale));
    }
}

#[test]
fn a_mean_near_the_hypothesized_value_keeps_its_digits() {
    // 10⁶ and 10⁶ + 10⁶ and 2·10⁶ + 1 units in the last place: the mean, 10⁶ + 1000000⅓ units, is
    // not a double, and the mean minus 10⁶ would lose the third. Exact: t = 1.7320505188938147.
    let output = run(
        "stat.basic.one-t",
        json!({
            "samples": [{ "values": [1000000.0, 1000000.0001164153, 1000000.0002328308] }],
            "hypothesized": 1000000.0, "alternative": "not-equal", "level": 0.95,
        }),
    );
    let t = output["samples"][0]["statistic"].as_f64().unwrap();
    assert!((t - 1.7320505188938147).abs() <= 1e-12 * t, "{t}");
}

#[test]
fn paired_differences_equal_in_decimal_have_no_spread_and_no_test() {
    // 1.1 − 1.0, 2.2 − 2.1 and 3.3 − 3.2 are each 0.1 in decimal, but not in binary.
    let output = run(
        "stat.basic.paired-t",
        json!({
            "first": [1.1, 2.2, 3.3], "second": [1.0, 2.1, 3.2],
            "hypothesized": 0, "alternative": "not-equal", "level": 0.95,
        }),
    );
    assert_eq!(output["difference"]["StDev"], json!(0.0), "{output}");
    assert!(output["statistic"].is_null() && output["p"].is_null(), "{output}");
    // A real spread of a thousandth is kept.
    let output = run(
        "stat.basic.paired-t",
        json!({
            "first": [1.1, 2.201, 3.3], "second": [1.0, 2.1, 3.2],
            "hypothesized": 0, "alternative": "not-equal", "level": 0.95,
        }),
    );
    assert!(output["difference"]["StDev"].as_f64().unwrap() > 1e-4, "{output}");
}
