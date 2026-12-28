//! The equivalence tests against the reference values of scripts/references/equivalenceTests.py
//! (mpmath to 30 digits, checked there against the four Learn articles' worked examples and
//! SciPy's t tests), to 12 significant digits, and the Learn articles' printed values themselves.

use serde_json::{Value, json};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/equivalence-tests.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn run(command: &str, input: &Value) -> Value {
    let output = statlab_engine::run(&format!("stat.equivalence.{command}"), &input.to_string()).unwrap();
    serde_json::from_str(&output).unwrap()
}

fn refuses(command: &str, input: Value) -> String {
    statlab_engine::run(&format!("stat.equivalence.{command}"), &input.to_string()).unwrap_err().to_string()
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
    assert!(cases.len() >= 40);
    for case in cases {
        let output = run(case["command"].as_str().unwrap(), &case["input"]);
        agree(&output, &case["expected"], case["name"].as_str().unwrap());
    }
}

/// Whether a value prints as `printed` to its decimals.
fn prints(value: &Value, printed: &str) -> bool {
    let decimals = printed.split('.').nth(1).map_or(0, str::len);
    format!("{:.*}", decimals, value.as_f64().unwrap()) == printed
}

fn case(name: &str) -> Value {
    references()["cases"].as_array().unwrap().iter().find(|case| case["name"] == name).unwrap()["input"].clone()
}

#[test]
fn the_learn_articles_examples() {
    let bottles = run("one-sample", &case("Learn, bottles against 500 ± 2"));
    let sample = &bottles["samples"][0];
    assert!(prints(&sample["Mean"], "500.70") && prints(&sample["StDev"], "1.188") && prints(&bottles["se"], "0.3067"));
    assert!(prints(&bottles["tests"][0]["t"], "8.80") && prints(&bottles["tests"][1]["t"], "-4.24") && prints(&bottles["p"], "0.0004"));
    assert!(prints(&bottles["lower2"], "0.16") && prints(&bottles["upper2"], "1.24"));
    let four = run("one-sample", &case("Learn, the first four bottles"));
    assert!(prints(&four["lower2"], "-0.02") && prints(&four["upper2"], "2.37"));

    let gears = run("two-sample", &case("Learn, furnaces ± 1 HRC, Welch"));
    assert!(prints(&gears["estimate"], "-0.275") && prints(&gears["se"], "0.424") && prints(&gears["df"], "11.9"));
    assert!(prints(&gears["tests"][0]["t"], "1.71") && prints(&gears["tests"][1]["t"], "-3.01"));
    assert!(prints(&gears["tests"][0]["p"], "0.057") && prints(&gears["tests"][1]["p"], "0.005") && prints(&gears["p"], "0.057"));
    assert!(prints(&gears["lower2"], "-1.03") && prints(&gears["upper2"], "0.48"));
    let pooled = run("two-sample", &case("Learn, furnaces ± 1 HRC, pooled"));
    assert!(prints(&pooled["lower2"], "-1.02") && prints(&pooled["upper2"], "0.47"));

    let paint = run("paired", &case("Learn, gauge against cross-section ± 1.5 µm"));
    assert!(prints(&paint["estimate"], "0.417") && prints(&paint["samples"][2]["StDev"], "1.099") && prints(&paint["se"], "0.317"));
    assert!(prints(&paint["tests"][0]["t"], "6.04") && prints(&paint["tests"][1]["t"], "-3.41") && prints(&paint["p"], "0.003"));
    assert!(prints(&paint["lower2"], "-0.15") && prints(&paint["upper2"], "0.99"));

    let lathes = run("crossover", &case("Learn, coolants ± 20 parts"));
    assert!(prints(&lathes["estimate"], "-1.83") && prints(&lathes["se"], "3.92") && prints(&lathes["pooled"], "6.791"));
    assert!(prints(&lathes["sequences"][0]["Mean"], "-5.833") && prints(&lathes["sequences"][1]["Mean"], "-7.667"));
    assert!(prints(&lathes["tests"][0]["t"], "4.63") && prints(&lathes["tests"][1]["t"], "-5.57") && lathes["p"].as_f64().unwrap() < 0.001);
    let period = &lathes["period"];
    assert!(prints(&period["estimate"], "13.5") && prints(&period["t"], "3.44") && prints(&period["p"], "0.006"));
    assert!(prints(&lathes["carryover"]["t"], "-1.64") && prints(&lathes["carryover"]["p"], "0.13"));
    assert!(prints(&lathes["lower2"], "-8.9") && prints(&lathes["upper2"], "5.3"));
}

#[test]
fn equivalence_holds_exactly_when_the_interval_lies_within_the_limits() {
    // Berger and Hsu's interval lies within the limits exactly when both one-sided tests reject.
    let refs = references();
    for case in refs["cases"].as_array().unwrap() {
        let output = run(case["command"].as_str().unwrap(), &case["input"]);
        let (Some(lower), Some(upper), Some(a), Some(b)) =
            (output["lower"].as_f64(), output["upper"].as_f64(), output["lowerLimit"].as_f64(), output["upperLimit"].as_f64())
        else {
            continue;
        };
        let alpha = 1.0 - case["input"]["level"].as_f64().unwrap();
        let within = a < lower && upper < b;
        assert_eq!(within, output["p"].as_f64().unwrap() < alpha, "{}", case["name"]);
    }
}

#[test]
fn refuses_what_it_cannot_test() {
    let one = |hypothesis: &str, lower: Value, upper: Value| json!({ "sample": { "values": [1.0, 2.0, 3.0] }, "target": 2, "hypothesis": hypothesis, "lower": lower, "upper": upper, "level": 0.95 });
    assert!(refuses("one-sample", one("between", json!(-1), Value::Null)).contains("limits"));
    assert!(refuses("one-sample", one("between", json!(1), json!(-1))).contains("below"));
    assert!(refuses("one-sample", one("greater", Value::Null, json!(1))).contains("limits"));
    let mut level = one("between", json!(-1), json!(1));
    level["level"] = json!(0.4);
    assert!(refuses("one-sample", level).contains("level"));
    let mut multiply = one("between", json!(-0.1), json!(0.1));
    multiply["multiply"] = json!(true);
    multiply["target"] = json!(-2);
    assert!(refuses("one-sample", multiply).contains("target above 0"));
    let two = |form: &str, test: Value| {
        json!({ "test": { "values": test }, "reference": { "values": [1.0, 2.0, 3.0] }, "form": form, "hypothesis": "between",
                "lower": 0.8, "upper": 1.25, "level": 0.95 })
    };
    assert!(refuses("two-sample", two("ratio", json!([-1.0, -2.0, -3.0]))).contains("above 0"));
    assert!(refuses("two-sample", two("log", json!([1.0, 0.0, 3.0]))).contains("above 0"));
    let mut limits = two("ratio", json!([1.0, 2.0]));
    limits["lower"] = json!(-0.5);
    assert!(refuses("two-sample", limits).contains("above 0"));
    let crossover = |treatment: Value| {
        json!({ "response": [1.0, 2.0, 3.0, 4.0, 5.0, 6.0], "subject": { "levels": 3, "of": [0, 0, 1, 1, 2, 2] },
                "period": { "levels": 2, "of": [0, 1, 0, 1, 0, 1] }, "treatment": { "levels": 2, "of": treatment }, "test": 1,
                "hypothesis": "between", "lower": -1, "upper": 1, "level": 0.95 })
    };
    assert!(refuses("crossover", crossover(json!([0, 0, 0, 1, 1, 0]))).contains("both treatments"));
    assert!(refuses("crossover", crossover(json!([0, 1, 0, 1, 0, 1]))).contains("both sequences"));
}

#[test]
fn gives_no_test_where_the_data_cannot_give_one() {
    // Equal values have no spread, one value none at all: no t, no p-value and no interval.
    for values in [json!([5.0, 5.0, 5.0]), json!([5.0])] {
        let output = run(
            "one-sample",
            &json!({ "sample": { "values": values }, "target": 5, "hypothesis": "between", "lower": -1, "upper": 1, "level": 0.95 }),
        );
        assert!(output["p"].is_null() && output["tests"][0]["t"].is_null() && output["lower"].is_null(), "{output}");
    }
    // Paired differences the same in decimal (1.1 − 1.0 and 2.2 − 2.1) are no spread either.
    let output = run(
        "paired",
        &json!({ "test": [1.1, 2.2, 3.3], "reference": [1.0, 2.1, 3.2], "hypothesis": "between", "lower": -1, "upper": 1, "level": 0.95 }),
    );
    assert_eq!(output["se"], json!(0.0));
    assert!(output["p"].is_null(), "{output}");
}

#[test]
fn a_ratio_whose_reference_is_too_uncertain_has_no_upper_bound() {
    // The reference mean is not clearly above 0, so Fieller's set of ratios has no upper end.
    let output = run(
        "two-sample",
        &json!({ "test": { "values": [10.0, 11.0, 9.0, 10.5] }, "reference": { "values": [0.1, 5.0, 0.2, 0.3] }, "form": "ratio",
                 "hypothesis": "between", "lower": 0.8, "upper": 1.25, "level": 0.95 }),
    );
    assert!(output["upper2"].is_null() && output["upper"].is_null(), "{output}");
    assert!(output["lower2"].as_f64().unwrap() > 0.0, "{output}");
}
