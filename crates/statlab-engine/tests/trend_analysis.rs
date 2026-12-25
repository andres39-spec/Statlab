//! Trend analysis (P9), held to scripts/references/trendAnalysis.py (exact fractions for the
//! linear and quadratic trends, mpmath at 50 digits for the exponential growth and the S-curve,
//! fitted by nonlinear least squares): the Learn article's fasteners by each model, the census of
//! the United States by the S-curve, seeded series and the edges.

use serde_json::{Value, json};
use statlab_engine::trend_analysis::{TrendInput, power_of_ten, trend_analysis};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/trend-analysis.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

/// The largest difference between what the engine gives and what the reference expects, relative
/// to the value or, for a residual or forecast error, to `scale` (the largest value in the
/// series: a residual is a difference of two values of that size); a text, a flag or a missing
/// value that differs is infinitely far.
fn worst(path: &str, got: &Value, expected: &Value, scale: f64, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, scale, out);
            }
        }
        Value::Array(items) => {
            if got.as_array().map(Vec::len) != Some(items.len()) {
                *out = (f64::INFINITY, format!("{path}: {} items against {}", got.as_array().map_or(0, Vec::len), items.len()));
                return;
            }
            for (i, item) in items.iter().enumerate() {
                worst(&format!("{path}[{i}]"), &got[i], item, scale, out);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let Some(have) = got.as_f64() else {
                *out = (f64::INFINITY, format!("{path}: missing, expected {want}"));
                return;
            };
            let size = if path.contains("residuals") || path.contains(".mad") {
                want.abs().max(scale * 1e-3)
            } else if path.contains(".msd") {
                want.abs().max(scale * scale * 1e-6)
            } else if path.contains(".coefficients") {
                // A coefficient of 0 (a flat series) is held against the data's size.
                want.abs().max(scale * 1e-9)
            } else if path.contains(".growth") {
                want.abs().max(1e-6)
            } else if path.contains(".mape") {
                want.abs().max(1e-2)
            } else {
                want.abs()
            };
            let gap = if want == have { 0.0 } else { (have - want).abs() / size.max(1e-300) };
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::Bool(want) if got.as_bool() != Some(*want) => *out = (f64::INFINITY, format!("{path}: {got} against {want}")),
        Value::String(want) if got.as_str() != Some(want.as_str()) => *out = (f64::INFINITY, format!("{path}: {got} against {want}")),
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {}
    }
}

fn run(input: &Value) -> Value {
    let input: TrendInput = serde_json::from_value(input.clone()).unwrap();
    trend_analysis(&input).unwrap()
}

#[test]
fn matches_the_reference_cases() {
    let cases = cases();
    assert!(cases.len() >= 40);
    let mut report = Vec::new();
    for case in &cases {
        let got = run(&case["input"]);
        let scale = case["input"]["values"].as_array().unwrap().iter().filter_map(Value::as_f64).fold(0.0f64, |m, v| m.max(v.abs()));
        let mut out = (0.0, String::new());
        worst("", &got, &case["output"], scale, &mut out);
        report.push(format!("{:e} {}: {}", out.0, case["name"], out.1));
        // The linear and quadratic trends are exact solves; the curves are solved by Gauss-Newton
        // and Newton's method to the point where a step is rounding: all keep 12 digits.
        if out.0 >= 1e-12 {
            report.push(format!("FAILED {}", case["name"]));
        }
    }
    eprintln!("{}", report.join("\n"));
    assert!(!report.iter().any(|line| line.starts_with("FAILED")));
}

fn attempt(input: Value) -> Result<Value, String> {
    let input: TrendInput = serde_json::from_value(input).unwrap();
    trend_analysis(&input).map_err(|e| e.to_string())
}

#[test]
fn refuses_what_it_cannot_work_with() {
    let refuse = |input: Value, words: &str| {
        let message = attempt(input).unwrap_err();
        assert!(message.contains(words), "{message}");
    };
    refuse(json!({ "values": [1, 2, 3], "model": "cubic" }), "linear, quadratic");
    refuse(json!({ "values": [1, 2, 3], "model": "linear", "forecasts": 1.5 }), "whole number");
    refuse(json!({ "values": [1, 2, 3], "model": "linear", "forecasts": 1001 }), "at most 1000 forecasts");
    refuse(json!({ "values": [1, 2, 3], "model": "linear", "origin": 4 }), "row from 1 to 3");
    refuse(json!({ "values": [1, 2, null, null], "model": "linear" }), "at least 3 values");
    refuse(json!({ "values": [1, 2, 3], "model": "quadratic" }), "at least 4 values");
    refuse(json!({ "values": [1, 2, 3, 4, 5], "model": "linear", "origin": 2 }), "at least 3 values");
    refuse(json!({ "values": [1, 0, 3], "model": "exponential" }), "every value above 0");
    refuse(json!({ "values": [1, 2, -3, 4], "model": "scurve" }), "every value above 0");
    refuse(json!({ "values": [5, 5, 5, 5, 5], "model": "scurve" }), "S-curve has no best fit");
}

#[test]
fn takes_10_to_the_a_at_or_above_the_largest_value() {
    assert_eq!(power_of_ten(1000.0), 3);
    assert_eq!(power_of_ten(1000.0000000000001), 4);
    assert_eq!(power_of_ten(999.9), 3);
    assert_eq!(power_of_ten(0.001), -3);
    assert_eq!(power_of_ten(1.5e-150), -149);
    assert_eq!(power_of_ten(1.7e308), 309);
}

const FASTENERS: [f64; 24] = [
    475.0, 385.0, 461.0, 451.0, 465.0, 482.0, 455.0, 507.0, 505.0, 611.0, 556.0, 557.0, 573.0, 579.0, 585.0, 615.0, 650.0, 650.0, 693.0,
    684.0, 706.0, 757.0, 753.0, 749.0,
];

fn fixed(values: &Value, decimals: usize) -> Vec<String> {
    values.as_array().unwrap().iter().map(|v| format!("{:.*}", decimals, v.as_f64().unwrap())).collect()
}

#[test]
fn reproduces_the_learn_article_to_the_digits_it_prints() {
    let fit = |model: &str| run(&json!({ "values": FASTENERS, "model": model, "forecasts": 6 }));
    // The table of fits: each equation, MAPE, MAD and MSD.
    let line = fit("linear");
    assert_eq!(fixed(&line["coefficients"], 3), ["393.605", "14.858"]);
    let measures = |out: &Value| {
        (
            format!("{:.2}", out["mape"].as_f64().unwrap()),
            format!("{:.2}", out["mad"].as_f64().unwrap()),
            format!("{:.1}", out["msd"].as_f64().unwrap()),
        )
    };
    assert_eq!(measures(&line), ("3.61".into(), "19.47".into(), "742.2".into()));
    assert_eq!(fixed(&line["forecasts"], 1), ["765.1", "779.9", "794.8", "809.6", "824.5", "839.4"]);
    let curve = fit("quadratic");
    assert_eq!(fixed(&curve["coefficients"], 3)[..2], ["417.777", "9.280"]);
    assert_eq!(format!("{:.5}", curve["coefficients"][2].as_f64().unwrap()), "0.22312");
    assert_eq!(measures(&curve), ("3.24".into(), "17.39".into(), "651.2".into()));
    assert_eq!(fixed(&curve["forecasts"], 1), ["789.2", "809.9", "831.0", "852.6", "874.5", "897.0"]);
    let growth = fit("exponential");
    assert_eq!(format!("{:.3}", growth["coefficients"][0].as_f64().unwrap()), "412.684");
    assert_eq!(format!("{:.5}", growth["coefficients"][1].as_f64().unwrap()), "1.02619");
    assert_eq!(measures(&growth), ("3.29".into(), "17.64".into(), "655.5".into()));
    assert_eq!(fixed(&growth["forecasts"], 1), ["787.7", "808.3", "829.5", "851.2", "873.5", "896.4"]);
    let rounded: Vec<String> = growth["fits"].as_array().unwrap().iter().map(|v| format!("{:.1}", v.as_f64().unwrap())).collect();
    assert_eq!(rounded[0], "423.5");
    assert_eq!(rounded[23], "767.6");
    let s = fit("scurve");
    assert_eq!(s["power"], 3);
    assert_eq!(fixed(&s["coefficients"], 6)[0], "-0.159846");
    assert_eq!(format!("{:.5}", s["coefficients"][1].as_f64().unwrap()), "2.57431");
    assert_eq!(format!("{:.5}", s["coefficients"][2].as_f64().unwrap()), "0.97665");
    assert_eq!(s["asymptote"], Value::Null);
    assert_eq!(measures(&s), ("3.27".into(), "17.52".into(), "655.0".into()));
    assert_eq!(fixed(&s["forecasts"], 1), ["789.8", "811.1", "833.1", "855.7", "879.0", "903.1"]);
}

/// Values that scatter about a level with no trend, |5 + z| for seeded normal z.
fn levelless(n: usize, seed: u64) -> Vec<f64> {
    let mut state = seed;
    let mut uniform = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((state >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    };
    (0..n)
        .map(|_| {
            let (u, v) = (uniform(), uniform());
            (5.0 + (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()).abs()
        })
        .collect()
}

/// The P9 gate review: an S-curve on values with no level ran Gauss-Newton's 500 steps of 60
/// halvings from each of 11 ceilings, 10 s for 1,000 values and minutes for 100,000. Now each
/// fit stops once its sum of squares stops falling, so any series returns at once (here generously
/// bounded, since the tests run unoptimized), fitted or refused.
#[test]
fn an_s_curve_on_values_with_no_level_returns_at_once() {
    for (n, seed) in [(200, 1), (1000, 2), (3000, 3), (20_000, 4), (100_000, 5)] {
        for model in ["scurve", "exponential"] {
            let started = std::time::Instant::now();
            let _ = attempt(json!({ "values": levelless(n, seed), "model": model }));
            let took = started.elapsed().as_secs_f64();
            eprintln!("{model} {n}: {took:.2} s");
            assert!(took < 20.0, "{model} {n}: {took} s");
        }
    }
}
/// A long S-curve still fits, quickly: 1,000 and 100,000 values of 1000/(1 + 50·rᵗ) with noise.
#[test]
fn a_long_s_curve_still_fits() {
    for (n, rate) in [(1000usize, 0.995f64), (100_000, 0.99995)] {
        let noise = levelless(n, 9);
        let values: Vec<f64> = (1..=n).map(|t| 1000.0 / (1.0 + 50.0 * rate.powi(t as i32)) + 3.0 * (noise[t - 1] - 5.0)).collect();
        let started = std::time::Instant::now();
        let got = attempt(json!({ "values": values, "model": "scurve" })).unwrap();
        let took = started.elapsed().as_secs_f64();
        eprintln!("S-curve of {n} values: {took:.2} s");
        assert!(took < 60.0);
        let b: Vec<f64> = got["coefficients"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        // 10³/(b₀ + b₁·b₂ᵗ) = 1000/(1 + 50·rᵗ): b₀ near 1, b₁ near 50, b₂ near r.
        assert!((b[0] - 1.0).abs() < 0.01 && (b[1] / 50.0 - 1.0).abs() < 0.02 && (b[2] - rate).abs() < 1e-4, "{b:?}");
    }
}
