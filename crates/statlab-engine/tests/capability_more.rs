//! Nonnormal, nonparametric, between/within, batch, binomial and Poisson capability and the Box-Cox
//! transformation (P8d), held to scripts/references/capabilityMore.py (mpmath at 40 digits): the
//! Learn articles' worked examples, every option and the edges.

use serde_json::Value;
use statlab_engine::capability_more::{CapabilityMoreInput, capability_more};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/capability-more.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

/// The largest relative difference between what the engine gives and what the reference expects,
/// over every number the reference gives, with the path where it falls.
fn worst(path: &str, got: &Value, expected: &Value, scale: f64, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                let mut there = &got[key.as_str()];
                // The engine gives the normality test's p-value with whether it is a bound.
                if key == "adP" && there.is_object() {
                    // Below 0.005 the engine gives only that bound, as the normality test does.
                    if got["adP"]["bound"] == "<" {
                        assert!(value.as_f64().is_some_and(|p| p < 0.005), "{path}: a bound where the reference has {value}");
                        continue;
                    }
                    there = &got["adP"]["value"];
                }
                worst(&format!("{path}.{key}"), there, value, scale, out);
            }
        }
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                let mut there = &got[i];
                // The Box-Cox curve comes as (λ, drop) pairs.
                if there.is_array() && item.is_number() {
                    there = &got[i][1];
                }
                worst(&format!("{path}[{i}]"), there, item, scale, out);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let Some(have) = got.as_f64() else {
                out.0 = f64::INFINITY;
                out.1 = format!("{path}: missing, expected {want}");
                return;
            };
            let gap = (have - want).abs() / want.abs().max(scale);
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::Null if !got.is_null() => {
            out.0 = f64::INFINITY;
            out.1 = format!("{path}: {got} where the reference has none");
        }
        _ => {}
    }
}

#[test]
fn every_reference_case_agrees() {
    let mut failures = Vec::new();
    for case in cases() {
        let name = case["name"].as_str().unwrap();
        let input: CapabilityMoreInput = serde_json::from_value(case["input"].clone()).unwrap();
        let got = match capability_more(&input) {
            Ok(value) => serde_json::from_str::<Value>(&serde_json::to_string(&value).unwrap()).unwrap(),
            Err(error) => {
                failures.push(format!("{name}: {error}"));
                continue;
            }
        };
        // Values a billion off keep about 16 − 9 digits of what differs between them; the indices
        // and spreads are worked from the differences, so the scale for each number is small.
        let mut out = (0.0, String::new());
        worst("", &got, &case["expected"], 1e-300, &mut out);
        // A gamma shape near 5e9 puts each value's rounding, ε·k ≈ 5e-7 in units of the scale, at
        // about 1e-11 standard deviations, which moves a tail near 1e-8 by about 1e-10 of itself.
        let tolerance = if name.contains("billion") {
            1e-6
        } else if name.contains("100,000 off") {
            1e-9
        } else {
            1e-11
        };
        if out.0 > tolerance {
            failures.push(format!("{name}: {:.2e} at {}", out.0, out.1));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_learn_articles_print_these() {
    let find = |name: &str| {
        let case = cases().into_iter().find(|case| case["name"].as_str().unwrap().starts_with(name)).unwrap();
        let input: CapabilityMoreInput = serde_json::from_value(case["input"].clone()).unwrap();
        serde_json::from_str::<Value>(&serde_json::to_string(&capability_more(&input).unwrap()).unwrap()).unwrap()
    };
    let round = |v: &Value, d: i32| (v.as_f64().unwrap() * 10f64.powi(d)).round() / 10f64.powi(d);
    // Pump housings' flatness, lognormal: μ 2.334, σ 0.503, PPU 0.82, 3,530 PPM, Z-method Ppk 0.90.
    let flat = find("Flatness of the pump housings by the lognormal");
    assert_eq!(round(&flat["parameters"]["location"], 3), 2.334);
    assert_eq!(round(&flat["parameters"]["scale"], 3), 0.503);
    assert_eq!(round(&flat["ppu"], 2), 0.82);
    assert_eq!((flat["above"].as_f64().unwrap() * 1e6 / 10.0).round() * 10.0, 3530.0);
    assert_eq!(round(&flat["zk"], 2), 0.90);
    // Valve bores, nonparametric: Pp 1.68, Ppk 1.45.
    let bores = find("Valve bores");
    assert_eq!(round(&bores["pp"], 2), 1.68);
    assert_eq!(round(&bores["ppk"], 2), 1.45);
    // Leakage current, Box-Cox: λ̂ 0.433 between 0.03 and 0.88, the square root's PPU 1.05.
    let leak = find("Leakage current, λ rounded");
    assert_eq!(round(&leak["lambda"], 3), 0.433);
    assert_eq!(round(&leak["lower"], 2), 0.03);
    assert_eq!(round(&leak["upper"], 2), 0.88);
    assert_eq!(leak["used"].as_f64(), Some(0.5));
    assert_eq!(round(&leak["ppu"], 2), 1.05);
    // Coil coating: σ within 0.547, between/within 0.788 (the article had rounded through 0.789), overall 0.730.
    let coil = find("Coil coating, pooled without c4");
    assert_eq!(round(&coil["within"], 3), 0.547);
    assert_eq!(round(&coil["bw"], 3), 0.788);
    assert_eq!(round(&coil["overall"], 3), 0.730);
    // Tablet assays: σ within 0.732, total 1.472, Ppk 1.09, 762 PPM.
    let tablets = find("Tablet assays (the");
    assert_eq!(round(&tablets["within"], 3), 0.732);
    assert_eq!(round(&tablets["total"], 3), 1.472);
    assert_eq!(round(&tablets["t"]["k"], 2), 1.09);
    let ppm = (tablets["t"]["below"].as_f64().unwrap() + tablets["t"]["above"].as_f64().unwrap()) * 1e6;
    assert_eq!(ppm.round(), 762.0);
    // Closures: 1.12% defective, 0.85% to 1.45%, Z 2.28.
    let closures = find("Closures");
    assert_eq!(round(&closures["p"], 4), 0.0112);
    assert_eq!(round(&closures["lower"], 4), 0.0085);
    assert_eq!(round(&closures["upper"], 4), 0.0145);
    assert_eq!(round(&closures["z"], 2), 2.28);
    // Solder joints: DPU 0.159 (0.132 to 0.189), DPMO 1,323.
    let solder = find("Solder joints");
    assert_eq!(round(&solder["dpu"], 3), 0.159);
    assert_eq!(round(&solder["lower"], 3), 0.132);
    assert_eq!(round(&solder["upper"], 3), 0.189);
    assert_eq!(solder["dpmo"].as_f64().unwrap().round(), 1323.0);
}

#[test]
fn each_command_runs_its_own_analysis() {
    let input = r#"{"analysis": "binomial", "counts": [3, 5], "sizes": [100, 100]}"#;
    assert!(statlab_engine::run("stat.quality.capability.binomial", input).is_ok());
    assert!(statlab_engine::run("stat.quality.capability.poisson", input).is_err());
    let input = r#"{"analysis": "box-cox", "values": [1.2, 3.4, 2.2, 5.1, 0.7]}"#;
    assert!(statlab_engine::run("stat.quality.box-cox", input).is_ok());
}

#[test]
fn refusals_say_what_to_do() {
    let run = |json: &str| {
        let input: CapabilityMoreInput = serde_json::from_str(json).unwrap();
        capability_more(&input).err().map(|e| e.to_string()).unwrap_or_default()
    };
    assert!(run(r#"{"analysis": "nonnormal", "values": [1, 2, -3], "usl": 5, "distribution": "weibull"}"#).contains("above 0"));
    assert!(run(r#"{"analysis": "nonnormal", "values": [1, 2, 3], "distribution": "gamma"}"#).contains("specification limit"));
    assert!(run(r#"{"analysis": "batch", "subgroups": [[1, 1], [2, 2]], "usl": 5}"#).contains("within every batch"));
    assert!(run(r#"{"analysis": "binomial", "counts": [3, 105], "sizes": [100, 100]}"#).contains("more defectives"));
    assert!(run(r#"{"analysis": "box-cox", "values": [1, 2, 0]}"#).contains("above 0"));
    // At λ = 0 a value of 1 becomes ln 1 = 0, a value like any other.
    let out = statlab_engine::run("stat.quality.box-cox", r#"{"analysis": "box-cox", "values": [0.25, 0.5, 1, 2, 4]}"#).unwrap();
    assert!(out.contains(r#""used":0.0"#), "{out}");
}
