//! The stability study (P11), held to scripts/references/stability.py (mpmath at 50 digits): the
//! Learn article's three batches, every model and bound, two limits, random batches with and without
//! slopes of their own, gaps, odd units; then refusals and damaged inputs.

use serde_json::{Value, json};
use statlab_engine::run;

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/stability.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

fn case(label: &str) -> Value {
    cases().into_iter().find(|c| c["label"] == label).unwrap()["input"].clone()
}

fn stability(input: &Value) -> Result<Value, String> {
    let text = run("stat.reliability.stability", &input.to_string()).map_err(|e| e.to_string())?;
    Ok(serde_json::from_str(&text).unwrap())
}

fn with(input: &Value, change: Value) -> Value {
    let mut input = input.clone();
    input.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
    input
}

/// Every value the reference gives that parts from the engine's by more than its allowance.
fn compare(path: &str, got: &Value, expected: &Value, allowed: f64, out: &mut Vec<String>) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                compare(&format!("{path}.{key}"), &got[key.as_str()], value, allowed, out);
            }
        }
        Value::Array(items) => {
            if got.as_array().map(Vec::len) != Some(items.len()) {
                return out.push(format!("{path}: {got} against {expected}"));
            }
            for (i, item) in items.iter().enumerate() {
                compare(&format!("{path}[{i}]"), &got[i], item, allowed, out);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let gap = got.as_f64().map_or(f64::INFINITY, |have| (have - want).abs());
            if gap > allowed * want.abs() {
                out.push(format!("{path}: {got} against {want}, {:e}", gap / want.abs()));
            }
        }
        _ => {
            if got != expected {
                out.push(format!("{path}: {got} against {expected}"));
            }
        }
    }
}

#[test]
fn matches_the_reference_cases() {
    let cases = cases();
    assert!(cases.len() >= 28);
    let mut bad = Vec::new();
    for case in &cases {
        let label = case["label"].as_str().unwrap();
        let mut expected = case["expected"].clone();
        let curve = expected["curve"].take();
        let map = expected.as_object_mut().unwrap();
        map.remove("curve");
        // Residuals are held to the size of the responses they come from.
        let residuals = map.remove("residuals").unwrap();
        let largest = case["input"]["response"].as_array().unwrap().iter().filter_map(Value::as_f64).fold(0.0_f64, |m, y| m.max(y.abs()));
        let got = match stability(&case["input"]) {
            Ok(got) => got,
            Err(e) => {
                bad.push(format!("{label}: {e}"));
                continue;
            }
        };
        let mut out = Vec::new();
        compare("", &got, &expected, 1e-12, &mut out);
        for (i, want) in residuals.as_array().unwrap().iter().enumerate() {
            let have = got["residuals"][i].as_f64().unwrap_or(f64::NAN);
            let gap = (have - want.as_f64().unwrap()).abs();
            if gap.is_nan() || gap > 1e-15 * largest {
                out.push(format!("residual {i}: {have} against {want}"));
            }
        }
        // A few points of the curve: its place, the line and the bounds.
        for point in curve.as_array().unwrap() {
            let k = point[0].as_u64().unwrap() as usize;
            for (j, key) in ["fit", "lower", "upper"].iter().enumerate() {
                let have = if point[j + 1].is_null() { &got["curve"][key] } else { &got["curve"][key][k] };
                compare(&format!("curve.{key}[{k}]"), have, &point[j + 1], 1e-12, &mut out);
            }
        }
        if !out.is_empty() {
            bad.push(format!("{label}: {}", out[..out.len().min(5)].join("\n    ")));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The Learn article's three batches, to the digits it prints.
#[test]
fn reproduces_the_learn_article() {
    let study = case("the tablets' assay, whose batches share a slope");
    let got = stability(&study).unwrap();
    let text = |v: &Value, digits: usize| format!("{:.*}", digits, v.as_f64().unwrap());
    let test = |k: usize| [text(&got["tests"][k]["f"], 2), text(&got["tests"][k]["p"], 3)];
    assert_eq!((got["tests"][2]["term"].as_str(), test(2)), (Some("interaction"), ["0.45", "0.650"].map(String::from)));
    assert_eq!((got["tests"][1]["term"].as_str(), test(1)), (Some("batch"), ["6.62", "0.012"].map(String::from)));
    assert_eq!((got["model"].as_str(), got["df"].as_u64(), text(&got["s"], 3)), (Some("parallel"), Some(14), "0.339".into()));
    let column = |key: &str, digits: usize| -> Vec<String> { (0..3).map(|k| text(&got["lines"][k][key], digits)).collect() };
    assert_eq!(column("intercept", 2), ["100.52", "100.06", "100.79"]);
    assert_eq!((text(&got["lines"][0]["slope"], 4), text(&got["lines"][0]["slopeSe"], 4)), ("-0.2010".into(), "0.0135".into()));
    assert_eq!(column("meets", 1), ["27.5", "25.2", "28.8"]);
    assert_eq!(column("life", 1), ["25.1", "23.0", "26.3"]);
    assert_eq!((got["shortest"].as_u64(), text(&got["life"], 1)), (Some(1), "23.0".into()));
    assert_eq!(text(&stability(&with(&study, json!({ "alpha": 0 }))).unwrap()["life"], 1), "24.4");
}

#[test]
fn says_what_is_wrong() {
    let study = case("the tablets' assay, whose batches share a slope");
    let random = case("six random batches whose slopes differ");
    for (base, change) in [
        (&study, json!({ "level": 100 })),
        (&study, json!({ "level": 40 })),
        (&study, json!({ "alpha": -1 })),
        (&study, json!({ "percent": 50 })),
        (&study, json!({ "percent": 100 })),
        (&random, json!({ "percent": null })),
        (&study, json!({ "lower": null })),
        (&study, json!({ "lower": 95, "upper": 90 })),
        (&study, json!({ "time": [1] })),
        (&study, json!({ "change": "sideways" })),
        (&study, json!({ "response": [1, 2], "time": [0, -1], "batch": [0, 0] })),
        (&study, json!({ "response": [1, 2], "time": [0, 1], "batch": [0, 9] })),
        (&study, json!({ "response": [1, 2, 3], "time": [4, 4, 4], "batch": [0, 0, 0] })),
        (&study, json!({ "response": [1, 2, 3], "time": [4, 4, 4], "batch": null })),
        (&study, json!({ "response": [1, 2], "time": [0, 1], "batch": [0, 0] })),
        (&study, json!({ "response": [], "time": [], "batch": [] })),
        (&study, json!({ "response": [], "time": [], "batch": null })),
        (
            &study,
            json!({ "random": true, "percent": 95, "response": [1, 2, 4, 1, 2, 5], "time": [0, 1, 2, 0, 1, 2], "batch": [0, 0, 0, 1, 1, 1] }),
        ),
        (
            &study,
            json!({ "random": true, "percent": 95, "response": [1, 2, 4, 5, 7, 8], "time": [0, 1, 0, 1, 0, 1], "batch": [0, 0, 1, 1, 2, 2], "lower": 0 }),
        ),
    ] {
        let said = stability(&with(base, change.clone())).expect_err(&format!("{change} was analyzed"));
        assert!(said.ends_with('.') && !said.contains("NaN"), "{change}: {said}");
    }
}

/// The same study in other units, to the last digits.
#[test]
fn keeps_what_does_not_depend_on_the_units() {
    for label in ["six random batches whose slopes differ", "missing values, and a batch with none"] {
        let study = case(label);
        let base = stability(&study).unwrap();
        for (y, x) in [(1e-9, 1e9), (1e140, 1e-140), (1e-140, 1e140)] {
            let times = |key: &str, by: f64| -> Value {
                study[key].as_array().unwrap().iter().map(|v| v.as_f64().map(|v| v * by)).collect::<Vec<_>>().into()
            };
            let limit = |key: &str| study[key].as_f64().map(|v| v * y);
            let moved =
                json!({ "response": times("response", y), "time": times("time", x), "lower": limit("lower"), "upper": limit("upper") });
            let moved = stability(&with(&study, moved)).unwrap();
            let (a, b) = (base["life"].as_f64().unwrap(), moved["life"].as_f64().unwrap() / x);
            assert!((a - b).abs() <= 1e-11 * a, "{label}: {a} against {b}");
            for (one, other) in base["tests"].as_array().unwrap().iter().zip(moved["tests"].as_array().unwrap()) {
                let (a, b) = (one["p"].as_f64().unwrap(), other["p"].as_f64().unwrap());
                assert!((a - b).abs() <= 1e-10 * a, "{label}: {a} against {b}");
            }
        }
    }
}

/// Damaged inputs end in numbers or in a message, never in a panic or a hang.
#[test]
fn survives_damaged_inputs() {
    let cases = cases();
    let mut seed = 29u64;
    let mut draw = |n: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((seed >> 33) as usize) % n
    };
    let odd: Vec<Value> = vec![
        json!(null),
        json!(0),
        json!(1),
        json!(-1),
        json!(1e-300),
        json!(1e300),
        json!(1.7e308),
        json!(0.5),
        json!(3),
        json!(99.99),
        json!(1e-9),
        json!(1e12),
        json!("falls"),
        json!("rises"),
        json!([]),
        json!([0]),
        json!([1e300]),
        json!([1, 2, 3]),
        json!(true),
        json!([null, 3]),
    ];
    let mut analyzed = 0;
    for k in 0..800 {
        let mut input = cases[draw(cases.len())]["input"].clone();
        for _ in 0..1 + k % 3 {
            let map = input.as_object_mut().unwrap();
            let keys: Vec<String> = map.keys().cloned().collect();
            let key = keys[draw(keys.len())].clone();
            match map.get_mut(&key) {
                Some(Value::Array(items)) if !items.is_empty() && k % 4 != 0 => {
                    let i = draw(items.len());
                    items[i] = odd[draw(12)].clone();
                }
                _ => {
                    map.insert(key, odd[draw(odd.len())].clone());
                }
            }
        }
        let started = std::time::Instant::now();
        if stability(&input).is_ok() {
            analyzed += 1;
        }
        // The 41 exact bounds of a curve take a few seconds here, unoptimized, on a busy machine.
        assert!(started.elapsed().as_secs() < 90, "{input}");
    }
    assert!(analyzed > 80, "{analyzed}");
}
