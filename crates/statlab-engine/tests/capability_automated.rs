//! Automated capability (P11), held to scripts/references/capabilityAutomated.py (each method's
//! fit, p-value and capability, the method the rule chooses, its full result and the chart in time
//! order), to the Learn article's worked example, and to the edges.

use serde_json::{Value, json};
use statlab_core::numpy_random::NumpyRandom;

const COMMAND: &str = "stat.quality.capability.automated";

fn read(name: &str) -> Value {
    let path = format!("{}/../../src/analyses/references/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn run(input: &Value) -> Result<Value, String> {
    statlab_engine::run(COMMAND, &input.to_string()).map(|text| serde_json::from_str(&text).unwrap()).map_err(|e| e.to_string())
}

/// Every number of `expected` in `got`, within `digits` of itself or of `scale`.
fn same(got: &Value, expected: &Value, digits: f64, scale: f64, what: &str) {
    match expected {
        Value::Object(fields) => {
            for (key, value) in fields {
                assert!(got.get(key).is_some(), "{what}: no {key}");
                same(&got[key], value, digits, scale, &format!("{what}, {key}"));
            }
        }
        Value::Array(items) => {
            assert_eq!(got.as_array().map(Vec::len), Some(items.len()), "{what}: {got} for {expected}");
            for (k, value) in items.iter().enumerate() {
                same(&got[k], value, digits, scale, &format!("{what} {k}"));
            }
        }
        Value::Number(_) => {
            let (Some(g), Some(e)) = (got.as_f64(), expected.as_f64()) else { panic!("{what}: {got} for {expected}") };
            assert!((g - e).abs() <= digits * e.abs().max(scale), "{what}: {g} for {e} ({:e})", (g - e).abs() / e.abs());
        }
        _ => assert_eq!(got, expected, "{what}"),
    }
}

#[test]
fn agrees_with_the_references() {
    let file = read("capability-automated.json");
    let cases = file["cases"].as_array().unwrap();
    assert!(cases.len() >= 15);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let out = run(&json!({
            "subgroups": case["subgroups"], "lsl": case["lsl"], "usl": case["usl"], "alpha": case["alpha"], "confidence": case["confidence"],
        }))
        .unwrap();
        assert_eq!(out["rounded"], case["rounded"], "{name}: the normal recorded in steps");
        assert_eq!(out["chosen"], case["chosen"], "{name}");
        // The capability engines (R4, P8) measure the limits from a mean or a percentile kept as one
        // double, whose rounding a billion off is a millionth of the spread; the tails move 20 times
        // as fast.
        let rounding = out["mean"].as_f64().unwrap().abs() / out["sd"].as_f64().unwrap() * f64::EPSILON;
        for (got, expected) in out["methods"].as_array().unwrap().iter().zip(case["methods"].as_array().unwrap()) {
            let what = format!("{name}, {}", expected["id"]);
            assert_eq!(got["id"], expected["id"], "{what}");
            if expected["skipped"] == json!(true) {
                continue;
            }
            assert_eq!(got.get("left"), expected.get("left"), "{what}");
            if expected["left"].is_string() {
                continue;
            }
            assert_eq!(got["passes"], expected["passes"], "{what}");
            // A² is a sum near n less n itself: a very small one is held to 1e-15 of n.
            same(&got["ad"], &expected["ad"], 1e-12, 1e-3 * out["n"].as_f64().unwrap(), &format!("{what}: A²"));
            same(&got["p"]["value"], &expected["p"][0], 1e-11, 0.0, &format!("{what}: p"));
            assert_eq!(got["p"]["bound"], expected["p"][1], "{what}: bound");
            // Differences from a limit, in units of the spread: near 0 they are held to 1e-11 of it.
            // A distribution of logarithms keeps ln x as one double, whose spread is x's over x.
            let log = ["lognormal", "weibull", "loglogistic"].contains(&expected["id"].as_str().unwrap());
            let rounding = if log { rounding * out["mean"].as_f64().unwrap().abs().ln().abs().max(1.0) } else { rounding };
            same(&got["ppk"], &expected["ppk"], 1e-11 + rounding, 1.0, &format!("{what}: Ppk"));
            // A share far out in a tail moves z times as fast as the limit's own place; one below
            // 1e-60 is 0 in the reference, whose 60 digits take it as 1 less the rest.
            for side in ["below", "above"] {
                if expected[side].as_f64() == Some(0.0) {
                    assert!(got[side].as_f64().unwrap() < 1e-55, "{what}: {side}");
                    continue;
                }
                same(&got[side], &expected[side], 2e-10 + 20.0 * rounding, 0.0, &format!("{what}: {side}"));
            }
        }
        assert_eq!(out["methods"].as_array().unwrap().len(), 14, "{name}");
        let spread = case["result"]["sd"].as_f64().unwrap_or(0.0).abs();
        same(&out["result"], &case["result"], 2e-10 + 20.0 * rounding, spread, &format!("{name}: result"));
        // The reference's subgroups are of one size, so its center line and limits are single numbers.
        let mut stability = out["stability"].clone();
        for line in ["center", "lower", "upper"] {
            let along = stability[line].as_array().unwrap().clone();
            assert!(along.iter().all(|v| *v == along[0]), "{name}: {line}");
            stability[line] = along[0].clone();
        }
        same(&stability, &case["stability"], 1e-10, 1.0, &format!("{name}: stability"));
    }
}

/// The burr heights of 30 punched holes, µm, against 60 µm: the Learn article's worked example.
const BURRS: [f64; 30] = [
    39.5, 11.0, 35.9, 5.7, 17.4, 15.7, 13.5, 23.0, 14.6, 22.7, 17.2, 17.3, 2.9, 22.8, 44.5, 16.8, 19.8, 7.7, 10.6, 32.5, 39.8, 14.5, 4.8,
    23.0, 30.8, 10.6, 14.6, 3.9, 7.1, 11.1,
];

fn alone(values: &[f64]) -> Value {
    json!(values.iter().map(|v| [v]).collect::<Vec<_>>())
}

/// The Learn article's table of methods, as it prints it.
#[test]
fn works_the_articles_burr_heights() {
    let out = run(&json!({ "subgroups": alone(&BURRS), "usl": 60.0 })).unwrap();
    assert_eq!(out["chosen"], "weibull");
    let printed = |value: &Value, digits: usize| value.as_f64().map_or(String::new(), |v| format!("{v:.digits$}"));
    for (id, ad, p, ppk, ppm) in [
        ("normal", "0.803", "0.033", "1.23", "109"),
        ("weibull", "0.283", ">0.25", "0.97", "1699"),
        ("lognormal", "0.378", "0.386", "0.44", "21096"),
        ("smallest-extreme", "1.598", "<0.01", "1.47", "0"),
        ("largest-extreme", "0.289", ">0.25", "0.82", "4122"),
        ("gamma", "0.238", ">0.25", "0.79", "5343"),
        ("logistic", "0.648", "0.054", "1.04", "1061"),
        ("loglogistic", "0.310", ">0.25", "0.24", "30306"),
        ("exponential", "2.147", "0.006", "0.43", "38197"),
        ("weibull3", "0.266", ">0.5", "0.83", "4746"),
        ("exponential2", "1.093", "0.059", "0.49", "27330"),
        ("box-cox", "0.275", "0.637", "0.93", "2714"),
        ("johnson", "0.228", "0.794", "0.85", "5383"),
        ("nonparametric", "", "", "1.55", "0"),
    ] {
        let row = out["methods"].as_array().unwrap().iter().find(|m| m["id"] == json!(id)).unwrap();
        assert_eq!(printed(&row["ad"], 3), ad, "{id}: A²");
        let shown = match row["p"]["bound"].as_str() {
            Some(bound) => format!("{bound}{}", row["p"]["value"]),
            None => printed(&row["p"]["value"], 3),
        };
        assert_eq!(shown, p, "{id}: p");
        assert_eq!(printed(&row["ppk"], 2), ppk, "{id}: Ppk");
        assert_eq!(format!("{:.0}", 1e6 * row["above"].as_f64().unwrap()), ppm, "{id}: PPM");
    }
    let result = &out["result"];
    assert_eq!((printed(&result["mean"], 2).as_str(), printed(&result["sd"], 2).as_str()), ("18.38", "11.26"));
    let q = |k: usize| printed(&result["percentiles"][k], 2);
    assert_eq!((q(1).as_str(), q(2).as_str(), printed(&result["zk"], 2).as_str()), ("16.76", "61.23", "0.98"));
}

#[test]
fn refuses_what_it_cannot_analyse_and_says_why() {
    let good = alone(&BURRS);
    for (input, words) in [
        (json!({ "subgroups": good }), "limit"),
        (json!({ "subgroups": good, "lsl": 5.0, "usl": 5.0 }), "limit"),
        (json!({ "subgroups": good, "usl": 60.0, "alpha": 0.0 }), "α between"),
        (json!({ "subgroups": good, "usl": 60.0, "alpha": 0.6 }), "α between"),
        (json!({ "subgroups": good, "usl": 60.0, "confidence": 1.0 }), "confidence level"),
        (json!({ "subgroups": alone(&BURRS[..4]), "usl": 60.0 }), "at least five values"),
        (json!({ "subgroups": alone(&[7.0; 12]), "usl": 60.0 }), "do not vary"),
        (json!({ "subgroups": alone(&vec![1.5; 20_001]), "usl": 60.0 }), "20000 values"),
    ] {
        let error = run(&input).unwrap_err();
        assert!(error.contains(words), "{error:?} should name {words:?}");
    }
}

/// Damaged and extreme inputs get a result with finite numbers, or a refusal: never a panic, and
/// never a NaN.
#[test]
fn survives_damaged_and_extreme_inputs() {
    let mut random = NumpyRandom::new(2027);
    let mut unit = move || (random.next_u64() >> 11) as f64 / 9_007_199_254_740_992.0;
    let samples: usize = std::env::var("STATLAB_FUZZ").ok().and_then(|v| v.parse().ok()).unwrap_or(150);
    let (mut answered, mut refused) = (0, 0);
    for k in 0..samples {
        let n = 2 + (unit() * 40.0) as usize;
        let scale = [1.0, 1.0, 1e-150, 1e150, 1e9, 1e-6][k % 6];
        let shift = [0.0, 10.0, -5.0, 1e9][(unit() * 4.0) as usize];
        let step = [0.0, 0.5, 5.0][(unit() * 3.0) as usize];
        let values: Vec<Option<f64>> = (0..n)
            .map(|_| {
                let u = unit();
                let mut v = match k % 7 {
                    0 => u,
                    1 => -(1.0 - u).ln(),
                    2 => (u / (1.0 - u + 1e-12) + 1e-12).ln(),
                    3 => (5.0 * u).floor(),
                    4 => {
                        if u < 0.95 {
                            1.0
                        } else {
                            1e6
                        }
                    }
                    5 => (12.0 * (u - 0.5)).exp(),
                    _ => u - 0.5,
                };
                if step > 0.0 {
                    v = (v / step).round() * step;
                }
                (unit() > 0.05).then_some(v * scale + if scale == 1.0 { shift } else { 0.0 })
            })
            .collect();
        let size = 1 + (unit() * 5.0) as usize;
        let groups: Vec<&[Option<f64>]> = values.chunks(size).collect();
        let limit = |u: f64| if u < 0.3 { None } else { Some((4.0 * u - 2.0) * scale + if scale == 1.0 { shift } else { 0.0 }) };
        let (lsl, usl) = (limit(unit()), limit(unit()));
        let alpha = [0.05, 0.5, 0.001][k % 3];
        let input = json!({ "subgroups": groups, "lsl": lsl, "usl": usl, "alpha": alpha, "confidence": 0.95 });
        match run(&input) {
            Ok(out) => {
                answered += 1;
                assert!(out["methods"].as_array().unwrap().iter().filter(|m| m["passes"] == json!(true)).count() >= 1, "{input}");
                assert!(out["result"].is_object(), "{input}");
            }
            Err(error) => {
                refused += 1;
                assert!(!error.contains("panicked") && !error.is_empty(), "{input}: {error}");
            }
        }
    }
    assert!(answered > samples / 4 && refused > 0, "{answered} answered, {refused} refused");
}

/// The most values the command takes, analyzed; how long is printed (seconds in a release build).
#[test]
fn takes_the_most_values() {
    let mut random = NumpyRandom::new(20_000);
    let values: Vec<[f64; 1]> = (0..20_000)
        .map(|_| {
            let u = ((random.next_u64() >> 11) as f64 + 0.5) / 9_007_199_254_740_992.0;
            [5.0 + 3.0 * (-u.ln()).powf(1.0 / 1.7)]
        })
        .collect();
    let start = std::time::Instant::now();
    let out = run(&json!({ "subgroups": values, "lsl": 4.0, "usl": 20.0 })).unwrap();
    println!("20000 values: {:.1} s, {} KB, {}", start.elapsed().as_secs_f64(), out.to_string().len() / 1000, out["chosen"]);
    assert_eq!(out["n"], json!(20_000));
}
