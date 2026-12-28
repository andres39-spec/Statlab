//! Warranty analysis (P11), held to scripts/references/warranty.py (mpmath at 60 digits): the Learn
//! article's drain pumps, triangles by age and by calendar period, warranties, given parameters,
//! life data by intervals and seeded random fleets; then refusals and thousands of damaged inputs.

use serde_json::{Value, json};
use statlab_engine::run;

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/warranty.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

fn case(label: &str) -> Value {
    cases().into_iter().find(|c| c["label"] == label).unwrap()["input"].clone()
}

fn warranty(input: &Value) -> Result<Value, String> {
    let text = run("stat.reliability.warranty", &input.to_string()).map_err(|e| e.to_string())?;
    Ok(serde_json::from_str(&text).unwrap())
}

fn with(input: &Value, change: Value) -> Value {
    let mut input = input.clone();
    input.as_object_mut().unwrap().extend(change.as_object().unwrap().clone());
    input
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
            let gap = got.as_f64().map_or(f64::INFINITY, |have| (have - want).abs() / if want == 0.0 { 1.0 } else { want.abs() });
            if gap > out.0 {
                *out = (gap, format!("{path}: {got} against {want}"));
            }
        }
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
    assert!(cases.len() >= 24);
    let mut bad = Vec::new();
    for case in &cases {
        let label = case["label"].as_str().unwrap();
        let mut out = (0.0, String::new());
        match warranty(&case["input"]) {
            Ok(got) => worst("", &got, &case["output"], &mut out),
            Err(e) => out = (f64::INFINITY, e),
        }
        if out.0 >= 1e-11 {
            bad.push(format!("{label}: {:e} {}", out.0, out.1));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The drain pumps of the Learn article, to the digits it prints.
#[test]
fn reproduces_the_learn_article() {
    let pumps = warranty(&case("Drain pumps")).unwrap();
    let percent = |v: &Value, digits: usize| format!("{:.*}", digits, 100.0 * v.as_f64().unwrap());
    let rates: Vec<String> = pumps["ages"].as_array().unwrap()[..5].iter().map(|a| percent(&a["rate"], 3)).collect();
    assert_eq!(rates, ["0.043", "0.052", "0.077", "0.080", "0.119"]);
    assert_eq!((pumps["units"].as_f64(), pumps["returned"].as_f64()), (Some(16_350.0), Some(36.0)));
    let parameter = |k: usize, key: &str| pumps["parameters"][k][key].as_f64().unwrap();
    let shape = ["estimate", "lower", "upper"].map(|key| format!("{:.2}", parameter(0, key)));
    assert_eq!(shape, ["1.37", "1.00", "1.87"]);
    assert_eq!(parameter(1, "estimate").round(), 308.0);
    assert_eq!([0, 1].map(|k| percent(&pumps["within"][k]["share"], 2)), ["1.17", "2.99"]);
    assert_eq!(pumps["within"][0]["units"].as_f64().unwrap().round(), 191.0);
    let months: Vec<String> =
        pumps["forecast"].as_array().unwrap().iter().map(|f| format!("{:.1}", f["returns"].as_f64().unwrap())).collect();
    assert_eq!(months, ["14.0", "15.4", "16.6"]);
    assert_eq!(pumps["history"], json!([1.0, 6.0, 3.0, 9.0, 5.0, 12.0]));
}

/// The same fleet in other units of time or with every count a thousand times larger, where the
/// answer is known from the first.
#[test]
fn keeps_what_does_not_depend_on_the_units() {
    let field = case("Field data by intervals");
    let base = warranty(&with(&field, json!({ "periods": 0, "production": [], "ages": [24] }))).unwrap();
    for scale in [1e-9, 1e9, 1e120, 1e-120] {
        let times = |key: &str| -> Value {
            field[key].as_array().unwrap().iter().map(|t| t.as_f64().map(|t| t * scale)).collect::<Vec<_>>().into()
        };
        let moved = warranty(&with(
            &field,
            json!({ "starts": times("starts"), "ends": times("ends"), "periods": 0, "production": [], "ages": [24.0 * scale] }),
        ))
        .unwrap();
        for (a, b) in [
            (&base["parameters"][0]["estimate"], &moved["parameters"][0]["estimate"]),
            (&base["parameters"][0]["se"], &moved["parameters"][0]["se"]),
            (&base["within"][0]["share"], &moved["within"][0]["share"]),
            (&base["within"][0]["lower"], &moved["within"][0]["lower"]),
            (&base["expected"]["value"], &moved["expected"]["value"]),
        ] {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            assert!((a - b).abs() <= 2e-12 * a.abs(), "{scale}: {a} against {b}");
        }
    }
}

#[test]
fn says_what_is_wrong() {
    let pumps = case("Drain pumps");
    let field = case("Field data by intervals");
    for (base, change) in [
        (&pumps, json!({ "layout": "other" })),
        (&pumps, json!({ "cells": "week" })),
        (&pumps, json!({ "family": "gamma" })),
        (&pumps, json!({ "level": 100 })),
        (&pumps, json!({ "shipments": [], "returns": [] })),
        (&pumps, json!({ "shipments": [2400, null, 2500, 2900, 3100, 2800] })),
        (&pumps, json!({ "shipments": [2400, 2.5, 2500, 2900, 3100, 2800] })),
        (&pumps, json!({ "shipments": [3, 2650, 2500, 2900, 3100, 2800] })),
        (&pumps, json!({ "shipments": [1, 2, 3], "returns": [[0, 1], [0, null], [1, null]] })),
        (&pumps, json!({ "shipments": [10, 10], "returns": [[0, 1], [0, 1]] })),
        (&pumps, json!({ "shipments": [10, 10], "returns": [[0, 1], [1, 1]], "cells": "calendar" })),
        (&pumps, json!({ "shipments": [10, 10], "returns": [[0, 0.5], [0, null]] })),
        (&pumps, json!({ "shipments": [10, 10], "returns": [[0, 0], [0, null]] })),
        (&pumps, json!({ "shipments": [10], "returns": [[0, 3]] })),
        (&pumps, json!({ "warranty": 0 })),
        (&pumps, json!({ "ages": [-1] })),
        (&pumps, json!({ "periods": 1000 })),
        (&pumps, json!({ "production": [-5] })),
        (&pumps, json!({ "cost": -5 })),
        (&pumps, json!({ "given": true })),
        (&pumps, json!({ "given": true, "scale": 100 })),
        (&field, json!({ "starts": [1] })),
        (&field, json!({ "starts": [5], "ends": [3], "frequencies": [2] })),
        (&field, json!({ "starts": [-5], "ends": [3], "frequencies": [2] })),
        (&field, json!({ "starts": [0], "ends": [0], "frequencies": [2] })),
        (&field, json!({ "starts": [1], "ends": [3], "frequencies": [1.5] })),
        (&field, json!({ "starts": [null], "ends": [null], "frequencies": [1] })),
        // The units back are younger than those still in use, whose share back cannot fall.
        (&field, json!({ "starts": [null, 5], "ends": [2, null], "frequencies": [5, 5] })),
    ] {
        let said = warranty(&with(base, change.clone())).expect_err(&format!("{change} was analyzed"));
        assert!(said.ends_with('.') && !said.contains("NaN"), "{change}: {said}");
    }
}

/// Damaged inputs end in finite numbers or in a message, never in a panic or a hang.
#[test]
fn survives_damaged_inputs() {
    let cases = cases();
    let mut seed = 23u64;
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
        json!(0.5),
        json!(3),
        json!(99.99),
        json!(1e-9),
        json!(1e12),
        json!("weibull"),
        json!("lognormal"),
        json!("intervals"),
        json!("calendar"),
        json!([]),
        json!([0]),
        json!([1e300]),
        json!([1, 2, 3]),
        json!([1e-300]),
        json!(true),
        json!([[1], [1]]),
        json!([1e12, 1e12]),
        json!([null, 3]),
    ];
    let mut analyzed = 0;
    for k in 0..3000 {
        let mut input = cases[draw(cases.len())]["input"].clone();
        for _ in 0..1 + k % 3 {
            let map = input.as_object_mut().unwrap();
            let keys: Vec<String> = map.keys().cloned().collect();
            let key = keys[draw(keys.len())].clone();
            // One number of a list, or the whole setting.
            match map.get_mut(&key) {
                Some(Value::Array(items)) if !items.is_empty() && k % 2 == 0 => {
                    let i = draw(items.len());
                    match &mut items[i] {
                        Value::Array(row) if !row.is_empty() => {
                            let j = draw(row.len());
                            row[j] = odd[draw(12)].clone();
                        }
                        item => *item = odd[draw(12)].clone(),
                    }
                }
                _ => {
                    map.insert(key, odd[draw(odd.len())].clone());
                }
            }
        }
        let started = std::time::Instant::now();
        if warranty(&input).is_ok() {
            analyzed += 1;
        }
        assert!(started.elapsed().as_secs() < 20, "{input}");
    }
    assert!(analyzed > 100, "{analyzed}");
}

/// Forecasts of simulated fleets like the drain pumps against what then came back: the limits that
/// count what the fit does not know hold about 95 fleets in 100, the Poisson ones far fewer.
#[test]
fn limits_hold_what_comes_back() {
    let mut seed = 7u64;
    let mut draw = || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let shipments = [2400, 2650, 2500, 2900, 3100, 2800];
    let (mut wide, mut poisson, mut fleets) = (0, 0, 0);
    for _ in 0..400 {
        let mut rows = vec![vec![Value::Null; 6]; 6];
        let mut later = 0.0;
        for (i, (row, units)) in rows.iter_mut().zip(shipments).enumerate() {
            let age = 6 - i;
            let mut back = vec![0u32; age];
            for _ in 0..units {
                // A Weibull life of shape 1.37 and scale 308 months.
                let life = 308.0 * (-draw().max(1e-300).ln()).powf(1.0 / 1.37);
                if life <= age as f64 {
                    back[(life.ceil() as usize).max(1) - 1] += 1;
                } else if life <= (age + 3) as f64 {
                    later += 1.0;
                }
            }
            for (cell, n) in row.iter_mut().zip(back) {
                *cell = json!(n);
            }
        }
        let input = json!({ "layout": "triangle", "shipments": shipments, "returns": rows, "family": "weibull", "periods": 3 });
        let Ok(got) = warranty(&input) else { continue };
        let last = &got["forecast"][2];
        let holds = |low: &str, high: &str| (last[low].as_f64().unwrap()..=last[high].as_f64().unwrap()).contains(&later);
        fleets += 1;
        wide += usize::from(holds("wideLower", "wideUpper"));
        poisson += usize::from(holds("lower", "upper"));
    }
    let share = |n: usize| n as f64 / fleets as f64;
    assert!(fleets >= 395 && share(wide) > 0.93 && share(poisson) < 0.8, "{fleets}: {} and {}", share(wide), share(poisson));
}
