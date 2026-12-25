//! Autocorrelation, partial autocorrelation and cross correlation (P9), held to
//! scripts/references/correlogram.py (mpmath at 40 digits): the e-Handbook's LEW.DAT, the three
//! Learn articles' worked examples, seeded series and the edges; and the refusals.

use serde_json::{Value, json};
use statlab_engine::correlogram::{
    CorrelogramInput, CrossInput, MOST_LAGS, autocorrelation, cross_correlation, default_cross_lags, default_lags, most_lags,
    partial_autocorrelation,
};

fn cases(kind: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/correlogram.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file[kind].as_array().unwrap().clone()
}

/// The largest difference between what the engine gives and what the reference expects, relative
/// to the value but never below 1e-300 (a correlation near 0 is held to 1e-13 absolutely, its scale
/// being 1), with the path where it falls.
fn worst(path: &str, got: &Value, expected: &Value, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, out);
            }
        }
        Value::Array(items) => {
            if got.as_array().map(Vec::len) != Some(items.len()) {
                *out = (f64::INFINITY, format!("{path}: {} items against {}", got.as_array().map_or(0, Vec::len), items.len()));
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
            let correlation = [".r", ".phi", ".t"].iter().any(|end| path.ends_with(end));
            let scale = if correlation { want.abs().max(1.0) } else { want.abs().max(1e-300) };
            let gap = (have - want).abs() / scale;
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {}
    }
}

fn hold(kind: &str, run: impl Fn(&Value) -> Value, tolerance: f64) {
    let cases = cases(kind);
    assert!(cases.len() >= 8, "{kind}");
    for case in &cases {
        let got = run(&case["input"]);
        let mut out = (0.0, String::new());
        worst("", &got, &case["output"], &mut out);
        assert!(out.0 < tolerance, "{}: {}", case["name"], out.1);
    }
}

fn acf(input: &Value) -> Value {
    autocorrelation(&serde_json::from_value::<CorrelogramInput>(input.clone()).unwrap()).unwrap()
}

fn pacf(input: &Value) -> Value {
    partial_autocorrelation(&serde_json::from_value::<CorrelogramInput>(input.clone()).unwrap()).unwrap()
}

fn ccf(input: &Value) -> Value {
    cross_correlation(&serde_json::from_value::<CrossInput>(input.clone()).unwrap()).unwrap()
}

#[test]
fn matches_the_reference_autocorrelations() {
    hold("autocorrelation", acf, 1e-12);
}

#[test]
fn matches_the_reference_partial_autocorrelations() {
    hold("partial", pacf, 1e-12);
}

#[test]
fn matches_the_reference_cross_correlations() {
    hold("cross", ccf, 1e-12);
}

const BRIGHTENER: [f64; 50] = [
    4.16, 3.94, 3.98, 4.13, 4.10, 4.19, 4.42, 4.33, 4.19, 4.04, 4.11, 4.05, 4.02, 4.00, 4.08, 3.93, 3.76, 3.54, 3.82, 3.89, 4.10, 4.07,
    3.96, 4.03, 4.01, 3.86, 3.79, 4.07, 4.09, 4.11, 4.05, 3.95, 4.07, 4.04, 3.94, 3.94, 3.85, 3.92, 4.08, 3.95, 4.14, 4.02, 4.03, 3.92,
    3.92, 3.95, 3.91, 3.85, 3.82, 3.77,
];

fn round(value: &Value, digits: i32) -> f64 {
    let scale = 10f64.powi(digits);
    (value.as_f64().unwrap() * scale).round() / scale
}

/// The autocorrelation article's brightener readings, to every digit it prints.
#[test]
fn reads_the_brightener_article() {
    let out = acf(&json!({ "values": BRIGHTENER.to_vec(), "lags": 12 }));
    let rows = out["rows"].as_array().unwrap();
    let r: Vec<f64> = rows.iter().map(|row| round(&row["r"], 3)).collect();
    assert_eq!(r, [0.627, 0.343, 0.14, 0.046, 0.015, 0.003, -0.006, 0.041, -0.067, -0.186, -0.292, -0.224]);
    assert_eq!(round(&out["mean"], 3), 3.998);
    assert_eq!(round(&rows[0]["limit"], 3), 0.284);
    assert_eq!(round(&rows[10]["limit"], 3), 0.417);
    assert_eq!((round(&rows[5]["lbq"], 2), round(&rows[11]["lbq"], 2)), (28.49, 40.26));
    assert_eq!(
        (format!("{:.5}", rows[5]["p"].as_f64().unwrap()), format!("{:.5}", rows[11]["p"].as_f64().unwrap())),
        ("0.00008".into(), "0.00007".into())
    );
    assert_eq!(out["lags"], 12);
}

/// The partial autocorrelation article's oven deviations.
#[test]
fn reads_the_oven_article() {
    let oven = [
        -0.3, -0.6, 0.7, 1.7, 1.6, 1.3, -0.1, -0.3, -1.6, 0.0, 0.9, 1.0, 1.0, 0.4, -0.4, 0.6, 0.9, -0.4, -0.4, -1.8, 0.2, 0.9, 0.8, 2.5,
        4.0, 2.5, 0.8, 0.6, 1.8, 1.2, 0.3, 0.9, 0.9, 1.1, 1.2, -0.7, -2.0, -4.1, -3.0, 0.7, 1.0, 1.8, 2.1, 0.9, -0.2, -0.6, -1.3, -1.1,
        -0.4, 0.8, 1.7, 0.4, 0.3, -0.7, -0.9, -0.1, 0.3, 0.2, 0.3, -0.4,
    ];
    let out = pacf(&json!({ "values": oven.to_vec(), "lags": 10 }));
    let phi: Vec<f64> = out["rows"].as_array().unwrap().iter().map(|row| round(&row["phi"], 3)).collect();
    assert_eq!(phi, [0.656, -0.421, -0.112, -0.15, 0.085, -0.033, 0.091, 0.027, -0.124, 0.15]);
    assert_eq!(round(&out["limit"], 3), 0.258);
    assert_eq!(round(&out["mean"], 3), 0.315);
    let r: Vec<f64> =
        acf(&json!({ "values": oven.to_vec(), "lags": 10 }))["rows"].as_array().unwrap().iter().map(|row| round(&row["r"], 3)).collect();
    assert_eq!(r, [0.656, 0.191, -0.15, -0.336, -0.294, -0.145, 0.04, 0.178, 0.143, 0.099]);
}

/// The cross correlation article's paint booth: humidity leads the coating weight by two readings,
/// a peak at lag −2 in StatLab's convention (the first series at t + k against the second at t).
#[test]
fn reads_the_paint_booth_article() {
    let humidity = [
        56, 57, 54, 54, 53, 56, 56, 54, 52, 53, 54, 54, 58, 59, 49, 47, 51, 52, 55, 55, 62, 54, 54, 61, 59, 59, 55, 50, 54, 55, 51, 51, 53,
        52, 53, 55, 55, 53, 56, 58,
    ];
    let coating = [
        41.3, 41.5, 41.1, 40.6, 42.5, 42.1, 42.8, 42.1, 40.7, 42.5, 43.8, 42.5, 41.9, 42.8, 41.1, 41.1, 43.9, 43.9, 43.3, 42.8, 42.5, 42.1,
        38.6, 41.6, 42.9, 40.3, 40.2, 40.6, 42.3, 44.0, 42.9, 42.2, 43.3, 43.2, 43.3, 41.7, 42.6, 42.0, 41.1, 42.9,
    ];
    let out = ccf(&json!({ "x": humidity.to_vec(), "y": coating.to_vec(), "lags": 6 }));
    let r: Vec<f64> = out["rows"].as_array().unwrap().iter().map(|row| round(&row["r"], 3)).collect();
    assert_eq!(r, [0.107, 0.111, 0.078, -0.394, -0.875, -0.287, 0.015, -0.134, 0.01, 0.01, 0.024, 0.106, 0.245]);
    assert_eq!(round(&out["limit"], 3), 0.316);
    assert_eq!(out["rows"][0]["lag"], -6);
}

#[test]
fn takes_the_default_lags() {
    assert_eq!([default_lags(3), default_lags(50), default_lags(240), default_lags(241), default_lags(10_000)], [1, 12, 60, 60, 145]);
    // Cross correlation's default stops at n/2 each way, so 3 values take 1 lag and 20 values 10.
    assert_eq!(
        [default_cross_lags(3), default_cross_lags(20), default_cross_lags(40), default_cross_lags(60), default_cross_lags(120)],
        [1, 10, 16, 17, 20]
    );
    assert_eq!([most_lags(3), most_lags(12), most_lags(2001), most_lags(100_000)], [1, 6, MOST_LAGS, MOST_LAGS]);
}

/// A seeded series of `n` values (an AR(1) about 50).
fn seeded(n: usize) -> Vec<f64> {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut previous = 0.0;
    (0..n)
        .map(|_| {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            let u = (state >> 11) as f64 / (1u64 << 53) as f64 - 0.5;
            previous = 0.4 * previous + u;
            50.0 + previous
        })
        .collect()
}

/// The most lags a series may ask for is n/2 and at most 1,000 (each way for cross correlation):
/// 100,000 values at 1,000 lags take a fraction of a second where every lag up to n − 1 took
/// minutes, each lag's sum running over every value.
#[test]
fn caps_the_lags_and_stays_quick() {
    let x = seeded(100_000);
    let y: Vec<f64> = x.iter().rev().copied().collect();
    let start = std::time::Instant::now();
    let a = autocorrelation(&CorrelogramInput { values: x.iter().map(|v| Some(*v)).collect(), lags: Some(1000.0), difference: 0.0 })
        .unwrap();
    let p = partial_autocorrelation(&CorrelogramInput {
        values: x.iter().map(|v| Some(*v)).collect(),
        lags: Some(1000.0),
        difference: 1.0,
    })
    .unwrap();
    let c = cross_correlation(&CrossInput {
        x: x.iter().map(|v| Some(*v)).collect(),
        y: y.iter().map(|v| Some(*v)).collect(),
        lags: Some(1000.0),
        difference: 0.0,
    })
    .unwrap();
    // Unoptimized test builds run several times slower than the app; the old quadratic sums took
    // minutes here.
    assert!(start.elapsed().as_secs_f64() < 30.0, "{:?}", start.elapsed());
    assert_eq!((a["rows"].as_array().unwrap().len(), p["rows"].as_array().unwrap().len()), (1000, 1000));
    assert_eq!(c["rows"].as_array().unwrap().len(), 2001);
    // The compensated sums agree with correctly rounded ones.
    let d: Vec<f64> = x.iter().map(|v| v - a["mean"].as_f64().unwrap()).collect();
    let total = statlab_core::sum::fsum(d.iter().map(|v| v * v));
    for k in [1usize, 17, 999] {
        let exact = statlab_core::sum::fsum((0..d.len() - k).map(|t| d[t] * d[t + k])) / total;
        let got = a["rows"][k - 1]["r"].as_f64().unwrap();
        assert!((got - exact).abs() < 1e-14, "lag {k}: {got} against {exact}");
    }
    let refused = |lags: f64, n: usize| {
        autocorrelation(&CorrelogramInput { values: x[..n].iter().map(|v| Some(*v)).collect(), lags: Some(lags), difference: 0.0 })
            .unwrap_err()
            .to_string()
    };
    assert_eq!(refused(1001.0, 100_000), "With 100000 values, ask for 1 to 1000 lags.");
    assert_eq!(refused(51.0, 100), "With 100 values, ask for 1 to 50 lags.");
}

/// Values near the largest double part by more than it; they are worked in eighths, not read as
/// all the same.
#[test]
fn measures_values_near_the_largest_double() {
    let out = acf(&json!({ "values": [1e308, -1e308, 1e308] }));
    assert!((out["rows"][0]["r"].as_f64().unwrap() + 2.0 / 3.0).abs() < 1e-15, "{out}");
    assert!((out["mean"].as_f64().unwrap() - 1e308 / 3.0).abs() < 1e293);
    let cross = ccf(&json!({ "x": [1e308, -1e308, 1e308, -1e308], "y": [1.0, -1.0, 1.0, -1.0] }));
    assert!((cross["rows"][2]["r"].as_f64().unwrap() - 1.0).abs() < 1e-15, "{cross}");
}

#[test]
fn leaves_out_empty_cells_at_the_ends() {
    let mut padded: Vec<Option<f64>> = vec![None, None];
    padded.extend(BRIGHTENER.iter().map(|v| Some(*v)));
    padded.extend([None, None, None]);
    let out = autocorrelation(&CorrelogramInput { values: padded, lags: Some(12.0), difference: 0.0 }).unwrap();
    assert_eq!(out, acf(&json!({ "values": BRIGHTENER.to_vec(), "lags": 12 })));
}

fn refusal(input: Value) -> String {
    let input: CorrelogramInput = serde_json::from_value(input).unwrap();
    autocorrelation(&input).unwrap_err().to_string()
}

#[test]
fn refuses_what_it_cannot_measure() {
    assert_eq!(
        refusal(json!({ "values": [1.0, null, 2.0, 3.0] })),
        "The series has a missing value in row 2; the readings must be evenly spaced, so fill the gap or shorten the series."
    );
    assert_eq!(refusal(json!({ "values": [5.0, 5.0, 5.0, 5.0] })), "Every value is the same, so the series has no pattern to measure.");
    assert_eq!(
        refusal(json!({ "values": [1.0, 2.0, 3.0, 4.0, 5.0], "difference": 1 })),
        "Every difference is the same, so the series has no pattern to measure."
    );
    assert_eq!(refusal(json!({ "values": [1.0, 2.0] })), "A series needs at least 3 values.");
    assert_eq!(refusal(json!({ "values": [null, null] })), "The series has no values.");
    assert_eq!(refusal(json!({ "values": [1.0, 2.0, 4.0, 3.0], "lags": 3 })), "With 4 values, ask for 1 to 2 lags.");
    assert_eq!(refusal(json!({ "values": [1.0, 2.0, 4.0, 3.0], "lags": 0 })), "With 4 values, ask for 1 to 2 lags.");
    assert_eq!(refusal(json!({ "values": [1.0, 2.0, 4.0, 3.0], "lags": 1.5 })), "The number of lags must be a whole number.");
    assert_eq!(refusal(json!({ "values": [1.0, 2.0, 4.0, 3.0], "difference": -1 })), "The lag of the differences must be a whole number.");
    assert_eq!(refusal(json!({ "values": [1.0, 2.0, 4.0, 3.0], "difference": 2 })), "Differences at lag 2 need at least 5 values.");
    assert_eq!(refusal(json!({ "values": [1.7e308, -1.7e308, 1.0, 2.0], "difference": 1 })), "The differences are too large to work with.");
    let pacf_refusal =
        partial_autocorrelation(&serde_json::from_value(json!({ "values": [2.0, 2.0, 2.0] })).unwrap()).unwrap_err().to_string();
    assert_eq!(pacf_refusal, "Every value is the same, so the series has no pattern to measure.");
    let cross =
        |x: Value, y: Value| cross_correlation(&serde_json::from_value(json!({ "x": x, "y": y })).unwrap()).unwrap_err().to_string();
    assert_eq!(
        cross(json!([1.0, 2.0, 4.0, 3.0]), json!([1.0, 2.0, 3.0])),
        "The two series must have the same number of values (the first has 4, the second 3)."
    );
    assert_eq!(
        cross(json!([1.0, 2.0, 4.0, 3.0]), json!([7.0, 7.0, 7.0, 7.0])),
        "Every value of a series is the same, so it cannot move with the other."
    );
}

/// Shifting a series by a billion or scaling it by a power of ten leaves its correlations as they
/// were, to the digits the shifted values keep.
#[test]
fn keeps_its_digits_far_from_zero() {
    let base = acf(&json!({ "values": BRIGHTENER.to_vec(), "lags": 5 }));
    for (shift, scale, tolerance) in [(1e9, 1.0, 1e-6), (0.0, 1e150, 1e-14), (0.0, 1e-150, 1e-14), (0.0, 2f64.powi(600), 1e-15)] {
        let moved: Vec<f64> = BRIGHTENER.iter().map(|v| v * scale + shift).collect();
        let out = acf(&json!({ "values": moved, "lags": 5 }));
        for k in 0..5 {
            let (a, b) = (out["rows"][k]["r"].as_f64().unwrap(), base["rows"][k]["r"].as_f64().unwrap());
            assert!((a - b).abs() < tolerance, "shift {shift}, scale {scale}, lag {}: {a} against {b}", k + 1);
        }
    }
}
