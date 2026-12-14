//! One-way ANOVA against the reference values of scripts/references/anovaTests.py (mpmath to 30
//! digits, checked there against NIST StRD's certified SiRstv, AtmWtAg and SmLs values and
//! Montgomery's etch rates), to 12 significant digits, the adjusted p-values among them (mpmath's
//! studentized range at 17 digits); Fisher's simultaneous confidence, which the script takes from
//! SciPy, to 5e-14 of the distribution function.

use serde_json::{Value, json};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/anova-tests.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// NIST's SmLs rule: treatment 1 centred on .4, the even ones on .3, the other odd ones on .5, each
/// its centre and then `replicates` pairs 0.1 below and above it, as doubles.
fn smls(level: &Value) -> Value {
    let lead = level["lead"].as_str().unwrap();
    let replicates = level["replicates"].as_u64().unwrap();
    let t = level["treatment"].as_u64().unwrap() + 1;
    let centre = if t == 1 {
        4
    } else if t.is_multiple_of(2) {
        3
    } else {
        5
    };
    let value = |digit: u64| format!("{lead}.{digit}").parse::<f64>().unwrap();
    let mut values = vec![value(centre)];
    for _ in 0..replicates {
        values.push(value(centre - 1));
        values.push(value(centre + 1));
    }
    json!(values)
}

/// A case's input with each level written out: a dataset's name, an SmLs treatment or values.
fn with_datasets(input: &Value, datasets: &Value) -> Value {
    let mut input = input.clone();
    let levels: Vec<Value> = input["levels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|level| match level {
            Value::String(name) => datasets[name.as_str()].clone(),
            Value::Object(_) => smls(level),
            _ => level.clone(),
        })
        .collect();
    input["levels"] = json!(levels);
    input
}

/// `scale` is what an interval's end is the sum of: the difference and the half-width, which may
/// cancel to an end far smaller than either, so the end is held to 1e-12 of them.
fn agree(actual: &Value, expected: &Value, path: &str, scale: f64) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            // Fisher's simultaneous confidence comes from SciPy's studentized range, good to about
            // 1e-14 of the distribution function (3.5e-14 off mpmath in SmLs01).
            let range = path.ends_with(".confidence");
            let ok = if range {
                (a - e).abs() <= 1e-12 * e.abs() || (a - e).abs() <= 5e-14
            } else if e == 0.0 && scale == 0.0 {
                a.abs() < 1e-300
            } else {
                (a - e).abs() <= 1e-12 * e.abs().max(scale)
            };
            assert!(ok, "{path}: {a} against {e}");
        }
        (Value::Object(a), Value::Object(e)) => {
            let ends = match (
                e.get("diff").and_then(Value::as_f64),
                e.get("lower").and_then(Value::as_f64),
                e.get("upper").and_then(Value::as_f64),
            ) {
                (Some(diff), Some(lower), Some(upper)) => diff.abs() + (upper - lower).abs() / 2.0,
                _ => 0.0,
            };
            for (key, value) in e {
                let scale = if key == "lower" || key == "upper" { ends } else { 0.0 };
                agree(a.get(key).unwrap_or_else(|| panic!("{path}.{key} is missing")), value, &format!("{path}.{key}"), scale);
            }
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}");
            for (index, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{index}]"), 0.0);
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

fn run(input: Value) -> Result<Value, String> {
    statlab_engine::run("stat.anova.one-way", &input.to_string())
        .map(|output| serde_json::from_str(&output).unwrap())
        .map_err(|error| error.to_string())
}

#[test]
fn reproduces_the_reference_cases() {
    let refs = references();
    let cases = refs["cases"].as_array().unwrap();
    assert!(cases.len() >= 24, "{}", cases.len());
    for case in cases {
        let input = with_datasets(&case["input"], &refs["datasets"]);
        let name = case["name"].as_str().unwrap();
        let output = run(input).unwrap_or_else(|error| panic!("{name}: {error}"));
        agree(&output, &case["expected"], name, 0.0);
    }
}

#[test]
fn reproduces_montgomerys_etch_rates() {
    let refs = references();
    let etch: Vec<Value> = (160..=220).step_by(20).map(|power| refs["datasets"][format!("etch{power}")].clone()).collect();
    let output = run(json!({ "levels": etch, "equalVariances": true, "level": 0.95, "comparisons": ["tukey", "fisher"] })).unwrap();
    let rounded = |value: &Value, digits: i32| (value.as_f64().unwrap() * 10f64.powi(digits)).round() / 10f64.powi(digits);
    assert_eq!(rounded(&output["anova"]["F"], 2), 66.80);
    assert_eq!(rounded(&output["anova"]["MS"][1], 2), 333.70);
    assert_eq!(rounded(&output["comparisons"][0]["critical"], 2), 4.05);
    assert_eq!(output["comparisons"][0]["groups"], json!(["D", "C", "B", "A"]));
}

#[test]
fn refuses_what_it_cannot_analyze() {
    let level = |comparisons: Value, equal: bool| json!({ "levels": [[1.0, 2.0], [3.0, 4.0]], "equalVariances": equal, "level": 0.95, "comparisons": comparisons });
    assert!(run(level(json!(["games-howell"]), true)).is_err());
    assert!(run(level(json!(["tukey"]), false)).is_err());
    assert!(run(json!({ "levels": [[1.0, 2.0], [null]], "equalVariances": true, "level": 0.95, "comparisons": [] })).is_err());
    assert!(run(json!({ "levels": [[1.0, 2.0], [3.0]], "equalVariances": true, "level": 1.0, "comparisons": [] })).is_err());
    assert!(run(json!({ "levels": [[1.0, 2.0], [3.0, 1e308, 1e308]], "equalVariances": true, "level": 0.95, "comparisons": [] })).is_ok());
}

#[test]
fn equal_decimals_are_no_difference() {
    // 0.1 + 0.2 and 0.3 are the same in decimal and a unit in the last place apart in binary: a
    // spread no larger than a few such units is rounding, so there is nothing to test, where the
    // F test of the doubles would be infinite.
    let input = |second: f64| json!({ "levels": [[0.1 + 0.2, 0.1 + 0.2, 0.1 + 0.2], [second, second, second]], "equalVariances": true, "level": 0.95, "comparisons": ["tukey"] });
    let out = run(input(0.3)).unwrap();
    assert_eq!(out["anova"]["SS"], json!([0.0, 0.0, 0.0]));
    assert!(out["anova"]["F"].is_null() && out["anova"]["p"].is_null(), "{}", out["anova"]);
    // Levels that differ in decimal but not within give an infinite F (no number in JSON), p = 0.
    let out = run(input(0.4)).unwrap();
    assert!(out["anova"]["F"].is_null() && out["anova"]["p"] == json!(0.0), "{}", out["anova"]);
    // Within a level, 1.1 − 1.0 against 2.2 − 2.1 is rounding too.
    let out =
        run(json!({ "levels": [[1.1 - 1.0, 2.2 - 2.1, 0.1], [5.0, 6.0, 7.0]], "equalVariances": true, "level": 0.95, "comparisons": [] }))
            .unwrap();
    assert_eq!(out["levels"][0]["stdev"], json!(0.0));
}
