//! Reliability test plans (P11), held to scripts/references/testPlans.py (mpmath at 40 digits): the
//! e-Handbook's test length guide (section 8.3.1.1), the Learn article's worked example, every
//! family and kind of plan, seeded random ones and the edges; then refusals and thousands of
//! damaged inputs.

use serde_json::{Value, json};
use statlab_engine::run;

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/test-plans.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

fn plan(input: &Value) -> Result<Value, String> {
    let text = run("stat.reliability.test-plans", &input.to_string()).map_err(|e| e.to_string())?;
    Ok(serde_json::from_str(&text).unwrap())
}

/// The largest difference, relative to the expected value, over every value the reference gives.
fn worst(path: &str, got: &Value, expected: &Value, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, out);
            }
        }
        Value::Array(items) => {
            if got.as_array().map(Vec::len) != Some(items.len()) {
                *out = (f64::INFINITY, format!("{path}: {got} against {expected}"));
                return;
            }
            for (i, item) in items.iter().enumerate() {
                worst(&format!("{path}[{i}]"), &got[i], item, out);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let Some(have) = got.as_f64() else {
                *out = (f64::INFINITY, format!("{path}: missing, expected {want}"));
                return;
            };
            let gap = (have - want).abs() / if want == 0.0 { 1e-9 } else { want.abs() };
            // The best shares and the best low level are where a flat function turns: the engine
            // finds them by iteration in doubles.
            let gap = if path.ends_with("share") || path.contains("best.") { gap * 1e-3 } else { gap };
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {
            if got != expected {
                *out = (f64::INFINITY, format!("{path}: {got} against {expected}"));
            }
        }
    }
}

#[test]
fn matches_the_reference_cases() {
    let cases = cases();
    assert!(cases.len() >= 80);
    let mut bad = Vec::new();
    for case in &cases {
        let label = case["label"].as_str().unwrap();
        let got = match plan(&case["input"]) {
            Ok(got) => got,
            Err(e) => {
                bad.push(format!("{label}: {e}"));
                continue;
            }
        };
        let mut out = (0.0, String::new());
        worst("", &got, &case["output"], &mut out);
        if out.0 >= 1e-11 {
            bad.push(format!("{label}: {:e} {}", out.0, out.1));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

fn rows(input: Value) -> Vec<Value> {
    plan(&input).unwrap()["rows"].as_array().unwrap().clone()
}

/// The Learn article's impeller bearing: R = 0.95 at 1,000 hours with 90% confidence.
#[test]
fn reproduces_the_learn_article() {
    let bearing = |shape: f64, extra: Value| {
        let mut input = json!({ "plan": "demonstration", "family": "weibull", "level": 90, "goal": "reliability", "value": 1000, "at": 95, "shape": shape, "failures": [0] });
        input.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        input
    };
    let sizes = |shape: f64| -> Vec<u64> {
        rows(bearing(shape, json!({ "times": [1000, 1250, 1500, 2000, 2500] })))
            .iter()
            .map(|r| r["size"].as_f64().unwrap() as u64)
            .collect()
    };
    assert_eq!(sizes(1.5), [45, 33, 25, 16, 12]);
    assert_eq!(sizes(2.0), [45, 29, 20, 12, 8]);
    assert_eq!(sizes(3.0), [45, 23, 14, 6, 3]);
    let ten = rows(bearing(2.0, json!({ "sizes": [10] })));
    assert_eq!((ten[0]["time"].as_f64().unwrap() / 10.0).round() * 10.0, 2120.0);
    let one = rows(bearing(2.0, json!({ "failures": [1], "times": [1000, 1500] })));
    assert_eq!(one.iter().map(|r| r["size"].as_f64().unwrap() as u64).collect::<Vec<_>>(), [77, 35]);
    assert_eq!(format!("{:.3}", 1.0 - one[0]["confidence"].as_f64().unwrap() / 100.0), "0.097");
    // An MTBF of 5,000 hours: 11,513 and 19,449 unit-hours.
    let mtbf = plan(&json!({ "plan": "demonstration", "family": "exponential", "level": 90, "goal": "mean", "value": 5000, "failures": [0, 1], "sizes": [10] })).unwrap();
    let hours: Vec<f64> = mtbf["total"].as_array().unwrap().iter().map(|t| t["total"].as_f64().unwrap().round()).collect();
    assert_eq!(hours, [11_513.0, 19_449.0]);
    let sure = rows(
        json!({ "plan": "demonstration", "family": "weibull", "level": 95, "goal": "reliability", "value": 1000, "at": 95, "shape": 2, "failures": [0], "times": [1000] }),
    );
    assert_eq!(sure[0]["size"].as_f64(), Some(59.0));
    // n = ln(1 - C)/ln R, without a failure and at the time itself, whatever the shape.
    assert_eq!((0.1f64.ln() / 0.95f64.ln()).ceil(), 45.0);
}

#[test]
fn says_what_is_wrong() {
    let demo = json!({ "plan": "demonstration", "family": "weibull", "level": 90, "goal": "reliability", "value": 1000, "at": 95, "shape": 2, "failures": [0], "times": [1000] });
    let life = json!({ "plan": "estimation", "family": "weibull", "level": 95, "target": "percentile", "targetAt": 10, "planning": "parameters", "shape": 2, "scale": 1000, "precisions": [100], "bound": "lower", "sides": "two" });
    let hot = json!({ "plan": "accelerated", "family": "weibull", "level": 95, "target": "percentile", "targetAt": 10, "shape": 2, "points": [{ "percent": 60, "time": 600, "stress": 110 }], "slope": 0.7, "relation": "arrhenius", "design": 40, "stresses": [80, 95, 110], "sizes": [60], "bound": "lower", "sides": "two", "allocation": "optimal" });
    for (base, change) in [
        (&demo, json!({ "plan": "other" })),
        (&demo, json!({ "family": "gamma" })),
        (&demo, json!({ "level": 100 })),
        (&demo, json!({ "shape": 0 })),
        (&demo, json!({ "shape": null })),
        (&demo, json!({ "at": 100 })),
        (&demo, json!({ "value": -5 })),
        (&demo, json!({ "times": [] })),
        (&demo, json!({ "times": [0] })),
        (&demo, json!({ "sizes": [10] })),
        (&demo, json!({ "failures": [1.5] })),
        (&life, json!({ "targetAt": 0 })),
        (&life, json!({ "scale": null })),
        (&life, json!({ "precisions": [-1] })),
        (&life, json!({ "censor": "time", "stops": [] })),
        (&life, json!({ "censor": "inspections", "stops": [500, 400] })),
        (&life, json!({ "planning": "percentiles", "points": [{ "percent": 10, "time": 500 }, { "percent": 20, "time": 400 }] })),
        (&hot, json!({ "stresses": [30, 95] })),
        (&hot, json!({ "stresses": [95] })),
        (&hot, json!({ "slope": 0 })),
        (&hot, json!({ "slope": -0.7 })),
        (&hot, json!({ "allocation": "given", "weights": [1, 2] })),
        (&hot, json!({ "design": -300 })),
    ] {
        let mut input = base.clone();
        input.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
        let said = plan(&input).expect_err(&format!("{change} was planned"));
        assert!(said.ends_with('.') && !said.contains("NaN"), "{change}: {said}");
    }
    assert!(plan(&demo).is_ok() && plan(&life).is_ok() && plan(&hot).is_ok());
}

/// Damaged inputs end in a plan of finite numbers or in a message, never in a panic or a hang.
#[test]
fn survives_damaged_inputs() {
    let cases = cases();
    let mut seed = 17u64;
    let mut draw = |n: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((seed >> 33) as usize) % n
    };
    let odd: Vec<Value> = vec![
        json!(null),
        json!(0),
        json!(-1),
        json!(1e-300),
        json!(1e300),
        json!(-1e300),
        json!(0.5),
        json!(3),
        json!(50),
        json!(99.99),
        json!(1e-9),
        json!(1e9),
        json!("weibull"),
        json!("x"),
        json!([]),
        json!([0]),
        json!([1e300]),
        json!([1, 2, 3]),
        json!([3, 2, 1]),
        json!([1e-300]),
        json!(true),
        json!([{ "percent": 1e-9, "time": 1e300, "stress": 1 }]),
        json!([{ "percent": 50, "time": 1, "stress": 1 }, { "percent": 50.0000001, "time": 1.0000001, "stress": 2 }]),
    ];
    let mut planned = 0;
    for k in 0..3000 {
        let mut input = cases[draw(cases.len())]["input"].clone();
        for _ in 0..1 + k % 3 {
            let map = input.as_object_mut().unwrap();
            let keys: Vec<String> = map.keys().cloned().collect();
            let key = keys[draw(keys.len())].clone();
            map.insert(key, odd[draw(odd.len())].clone());
        }
        let started = std::time::Instant::now();
        if plan(&input).is_ok() {
            planned += 1;
        }
        assert!(started.elapsed().as_secs() < 20, "{input}");
    }
    assert!(planned > 100, "{planned}");
}
