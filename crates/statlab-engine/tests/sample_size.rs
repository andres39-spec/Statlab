//! Sample size for estimation and for tolerance intervals: the worked examples of Minitab 22.6's
//! help (cited in CLAUDE.md's Validation plan) and the reference cases of
//! scripts/references/sampleSize.py (mpmath at 30 digits): sizes exactly, margins, percentages
//! and chances to 1e-12 of their value.

use serde_json::{Value, json};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/sample-size.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn run(command: &str, input: &Value) -> Value {
    let out = statlab_engine::run(&format!("stat.power.{command}"), &input.to_string()).unwrap();
    serde_json::from_str(&out).unwrap()
}

fn refuses(command: &str, input: Value) -> String {
    statlab_engine::run(&format!("stat.power.{command}"), &input.to_string()).unwrap_err().to_string()
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    if expected == 0.0 { actual.abs() < 1e-300 } else { (actual - expected).abs() <= tolerance * expected.abs() }
}

#[test]
fn every_reference_case_agrees_to_12_digits() {
    let references = references();
    let cases = references["cases"].as_array().unwrap();
    assert!(cases.len() >= 35);
    for case in cases {
        let label = case["label"].as_str().unwrap();
        let output = run(case["command"].as_str().unwrap(), &case["input"]);
        assert_eq!(output["solve"], case["output"]["solve"], "{label}");
        let (rows, expected) = (output["rows"].as_array().unwrap(), case["output"]["rows"].as_array().unwrap());
        assert_eq!(rows.len(), expected.len(), "{label}");
        for (index, (row, want)) in rows.iter().zip(expected).enumerate() {
            let want = want.as_object().unwrap();
            for (key, value) in want {
                let exact =
                    key == "size" || key == "target" || (case["output"]["solve"] == "size" && (key == "normal" || key == "nonparametric"));
                match (row[key].as_f64(), value.as_f64()) {
                    (Some(a), Some(e)) if !exact => assert!(close(a, e, 1e-12), "{label}[{index}].{key}: {a} against {e}"),
                    (a, e) => assert_eq!(a, e, "{label}[{index}].{key}"),
                }
            }
        }
    }
}

#[test]
fn reproduces_the_help_s_examples() {
    // A mean within ±5 with σ ≈ 22.5, σ estimated, 95% two-sided: 81.
    let out = run(
        "estimation",
        &json!({"parameter": "mean", "planning": 22.5, "known": false, "margins": [5], "sizes": [], "interval": "two-sided", "level": 95}),
    );
    assert_eq!(out["rows"][0]["size"], json!(81.0));
    // 95% coverage with 95% confidence, a 5% chance of covering more than 96% or 97%.
    let out = run(
        "tolerance-intervals",
        &json!({"coverage": 95, "targets": [96, 97], "sizes": [], "interval": "two-sided", "level": 95, "probability": 0.05}),
    );
    let rows = &out["rows"];
    assert_eq!((rows[0]["normal"].as_f64(), rows[0]["nonparametric"].as_f64()), (Some(2480.0), Some(4654.0)));
    assert_eq!((rows[1]["normal"].as_f64(), rows[1]["nonparametric"].as_f64()), (Some(525.0), Some(1036.0)));
    // And 90% coverage, a 5% chance of more than 92%: 1395 and 2215.
    let out = run(
        "tolerance-intervals",
        &json!({"coverage": 90, "targets": [92], "sizes": [], "interval": "two-sided", "level": 95, "probability": 0.05}),
    );
    assert_eq!((out["rows"][0]["normal"].as_f64(), out["rows"][0]["nonparametric"].as_f64()), (Some(1395.0), Some(2215.0)));
    // The help's table of P* for 50, 100 and 1000 values, to the digits it prints; and the
    // nonparametric interval's actual confidence.
    let out = run(
        "tolerance-intervals",
        &json!({"coverage": 95, "targets": [], "sizes": [50, 100, 1000], "interval": "two-sided", "level": 95, "probability": 0.05}),
    );
    let printed = [(99.4015, 99.2846, 72.1), (98.6914, 99.6435, 96.3), (96.5124, 97.0544, 95.7)];
    for (row, (normal, nonparametric, confidence)) in out["rows"].as_array().unwrap().iter().zip(printed) {
        assert!((row["normal"].as_f64().unwrap() - normal).abs() < 5e-5, "{row}");
        assert!((row["nonparametric"].as_f64().unwrap() - nonparametric).abs() < 5e-5, "{row}");
        assert!((row["confidence"].as_f64().unwrap() - confidence).abs() < 0.05, "{row}");
    }
}

#[test]
fn halving_a_margin_takes_about_four_times_the_size() {
    let out = run(
        "estimation",
        &json!({"parameter": "mean", "planning": 0.012, "known": true, "margins": [0.002, 0.001], "sizes": [], "interval": "two-sided", "level": 95}),
    );
    // σ known: n = ⌈(z σ / E)²⌉, 138.29 and 553.17.
    assert_eq!(out["rows"][0]["size"], json!(139.0));
    assert_eq!(out["rows"][1]["size"], json!(554.0));
}

#[test]
fn refuses_what_it_cannot_work_out() {
    let estimation =
        || json!({"parameter": "proportion", "planning": 0.1, "margins": [0.03], "sizes": [], "interval": "two-sided", "level": 95});
    let with = |base: Value, key: &str, value: Value| {
        let mut input = base;
        input[key] = value;
        input
    };
    assert_eq!(refuses("estimation", with(estimation(), "level", json!(100))), "The confidence level must be between 0 and 100.");
    assert_eq!(refuses("estimation", with(estimation(), "planning", json!(1))), "The planning proportion must be between 0 and 1.");
    assert_eq!(
        refuses("estimation", with(with(estimation(), "parameter", json!("stdev")), "planning", json!(0))),
        "The planning value must be above 0."
    );
    assert_eq!(refuses("estimation", with(estimation(), "length", json!(0))), "The length of observation must be above 0.");
    assert_eq!(
        refuses("estimation", with(estimation(), "sizes", json!([10]))),
        "Give margins of error or sample sizes, and leave the other empty."
    );
    assert_eq!(refuses("estimation", with(estimation(), "margins", json!([0]))), "Each margin of error must be above 0.");
    assert_eq!(refuses("estimation", with(estimation(), "margins", json!(vec![0.1; 101]))), "Give at most 100 values.");
    assert_eq!(
        refuses("estimation", with(with(estimation(), "margins", json!([])), "sizes", json!([10.5]))),
        "Each sample size must be a whole number from 1 to 1,000,000,000."
    );

    let tolerance = || json!({"coverage": 95, "targets": [97], "sizes": [], "interval": "two-sided", "level": 95, "probability": 0.05});
    assert_eq!(refuses("tolerance-intervals", with(tolerance(), "level", json!(0))), "The confidence level must be between 0 and 100.");
    assert_eq!(
        refuses("tolerance-intervals", with(tolerance(), "coverage", json!(100))),
        "The minimum percentage must be between 0 and 100."
    );
    assert_eq!(
        refuses("tolerance-intervals", with(tolerance(), "probability", json!(1))),
        "The chance of covering more than the maximum must be between 0 and 1."
    );
    assert_eq!(
        refuses("tolerance-intervals", with(with(tolerance(), "level", json!(50)), "probability", json!(0.6))),
        "The chance of covering more than the maximum must be below the confidence level."
    );
    assert_eq!(
        refuses("tolerance-intervals", with(tolerance(), "sizes", json!([30]))),
        "Give maximum acceptable percentages or sample sizes, and leave the other empty."
    );
    assert_eq!(
        refuses("tolerance-intervals", with(tolerance(), "targets", json!([95]))),
        "Each maximum acceptable percentage must be above the minimum and below 100."
    );
    assert_eq!(
        refuses("tolerance-intervals", with(with(tolerance(), "targets", json!([])), "sizes", json!([1]))),
        "Each sample size must be a whole number from 2 to 10,000,000."
    );
}

#[test]
fn reproduces_the_learn_articles_numbers() {
    // content/learn/*/sample-size-for-estimation.md: a mean cycle time within ±1.0 s with σ ≈ 4.0
    // needs 64 cycles, a margin of 0.999 s; the exact interval for a rework rate within ±3 points,
    // 1,098 assemblies at p = 0.5 and 492 at p = 0.10; 70 torque readings, −0.143σ and +0.1999σ.
    let estimate = |parameter: &str, planning: f64, margins: Value, sizes: Value| {
        run(
            "estimation",
            &json!({"parameter": parameter, "planning": planning, "margins": margins, "sizes": sizes, "interval": "two-sided", "level": 95}),
        )
    };
    let out = estimate("mean", 4.0, json!([1]), json!([]));
    assert_eq!(out["rows"][0]["size"], json!(64.0));
    assert!((out["rows"][0]["above"].as_f64().unwrap() - 0.999).abs() < 5e-4);
    for (p, size) in [(0.5, 1098.0), (0.1, 492.0)] {
        assert_eq!(estimate("proportion", p, json!([0.03]), json!([]))["rows"][0]["size"], json!(size), "{p}");
    }
    let out = estimate("stdev", 1.0, json!([0.2]), json!([]));
    assert_eq!(out["rows"][0]["size"], json!(70.0));
    assert!((out["rows"][0]["below"].as_f64().unwrap() - 0.143).abs() < 5e-4);
    assert!((out["rows"][0]["above"].as_f64().unwrap() - 0.1999).abs() < 5e-5);
    // content/learn/*/sample-size-for-tolerance-intervals.md: the nonparametric interval's
    // confidence for 95% coverage, two-sided with 93 values and one-sided with 59 (and one fewer),
    // and for 99% coverage with 473.
    let confidence = |coverage: f64, interval: &str, sizes: Value| -> Vec<f64> {
        let out = run(
            "tolerance-intervals",
            &json!({"coverage": coverage, "targets": [], "sizes": sizes, "interval": interval, "level": 95, "probability": 0.05}),
        );
        out["rows"].as_array().unwrap().iter().map(|row| (row["confidence"].as_f64().unwrap() * 100.0).round() / 100.0).collect()
    };
    assert_eq!(confidence(95.0, "two-sided", json!([92, 93])), [94.79, 95.0]);
    assert_eq!(confidence(95.0, "one-sided", json!([58, 59])), [94.9, 95.15]);
    assert_eq!(confidence(99.0, "two-sided", json!([473])), [95.02]);
}
