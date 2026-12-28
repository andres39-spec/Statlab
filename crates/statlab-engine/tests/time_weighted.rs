//! The time-weighted control charts (P8a): Montgomery's 30 observations (Introduction to
//! Statistical Quality Control, 6th ed., Table 9.1) by the tabular CUSUM, the EWMA and the moving
//! average as sections 9.1 to 9.3 work them, the e-Handbook's EWMA (section 6.3.2.4) to the
//! digits it prints, and every reference case of scripts/references/timeWeighted.py (mpmath at
//! 40 digits) in src/analyses/references/time-weighted.json.

use serde_json::{Value, json};
use statlab_engine::time_weighted::{TimeWeightedInput, time_weighted};

const MONTGOMERY: [f64; 30] = [
    9.45, 7.99, 9.29, 11.66, 12.16, 10.18, 8.04, 11.46, 9.20, 10.34, 9.03, 11.47, 10.51, 9.40, 10.08, 9.37, 10.62, 10.31, 8.52, 10.84,
    10.90, 9.33, 12.29, 11.50, 10.60, 11.08, 10.38, 11.62, 11.31, 10.52,
];

fn input(value: Value) -> TimeWeightedInput {
    serde_json::from_value(value).unwrap()
}

fn singles(values: &[f64]) -> Vec<Vec<f64>> {
    values.iter().map(|&v| vec![v]).collect()
}

fn round(x: f64, places: i32) -> f64 {
    let scale = 10f64.powi(places);
    (x * scale).round() / scale
}

#[test]
fn montgomerys_tabular_cusum() {
    let out = time_weighted(&input(json!({
        "chart": "cusum", "subgroups": singles(&MONTGOMERY), "target": 10.0, "sigma": 1.0, "k": 0.5, "h": 5.0
    })))
    .unwrap();
    // C⁺₂₉ = 5.28 is the first sum past H = 5, after 7 periods above 0 since observation 23.
    assert_eq!(round(out.points[28].unwrap(), 2), 5.28);
    assert_eq!(out.outside, [28, 29]);
    assert!(out.outside_lower.is_empty());
    let up = out.upward.unwrap();
    assert_eq!((up.signal, up.start), (28, 22));
    assert_eq!(round(up.mean.unwrap(), 2), 11.25);
    assert!(out.downward.is_none());
    assert_eq!(out.upper[0], Some(5.0));
    assert_eq!(out.lower[0], Some(-5.0));
}

#[test]
fn montgomerys_ewma_and_moving_average() {
    let ewma = time_weighted(&input(json!({
        "chart": "ewma", "subgroups": singles(&MONTGOMERY), "target": 10.0, "sigma": 1.0, "lambda": 0.1, "width": 2.7
    })))
    .unwrap();
    // z₁ = 0.1·9.45 + 0.9·10 = 9.945, with limits 10 ± 0.27 at the first point.
    assert_eq!(round(ewma.points[0].unwrap(), 3), 9.945);
    assert_eq!(round(ewma.upper[0].unwrap(), 2), 10.27);
    // The limits tend to 10 ± 2.7·√(0.1/1.9) = 10 ± 0.62; the chart signals at the last two points.
    assert_eq!(round(ewma.upper[29].unwrap(), 2), 10.62);
    assert_eq!(ewma.outside, [28, 29]);
    let average = time_weighted(&input(json!({
        "chart": "moving-average", "subgroups": singles(&MONTGOMERY), "target": 10.0, "sigma": 1.0, "span": 5, "width": 3.0
    })))
    .unwrap();
    // M₅ = 10.11 with limits 10 ± 3/√5 = 8.66 and 11.34; no point passes them.
    assert_eq!(round(average.points[4].unwrap(), 3), 10.11);
    assert_eq!(round(average.upper[4].unwrap(), 2), 11.34);
    assert_eq!(round(average.upper[0].unwrap(), 2), 13.0);
    assert!(average.outside.is_empty());
}

#[test]
fn the_e_handbooks_ewma() {
    let data = [52.0, 47.0, 53.0, 49.3, 50.1, 47.0, 51.0, 50.1, 51.2, 50.5, 49.6, 47.6, 49.9, 51.3, 47.8, 51.2, 52.6, 52.4, 53.6, 52.1];
    let out = time_weighted(&input(json!({
        "chart": "ewma", "subgroups": singles(&data), "target": 50.0, "sigma": 2.0539, "lambda": 0.3, "width": 3.0
    })))
    .unwrap();
    let printed = [
        50.60, 49.52, 50.56, 50.18, 50.16, 49.21, 49.75, 49.85, 50.26, 50.33, 50.11, 49.36, 49.52, 50.05, 49.38, 49.92, 50.73, 51.23,
        51.94, 51.99,
    ];
    let z: Vec<f64> = out.points.iter().map(|z| round(z.unwrap(), 2)).collect();
    assert_eq!(z, printed);
    // The limits tend to 50 ± 3·2.0539·√(0.3/1.7) = 52.5884 and 47.4116.
    assert_eq!(round(out.upper[19].unwrap(), 4), 52.5884);
    assert!(out.outside.is_empty());
}

#[test]
fn every_reference_case() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/time-weighted.json")).unwrap();
    let refs: Value = serde_json::from_str(&text).unwrap();
    let cases = refs["cases"].as_array().unwrap();
    assert!(cases.len() >= 30);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let out = serde_json::to_value(time_weighted(&input(case["input"].clone())).unwrap()).unwrap();
        let want = &case["output"];
        let scale = want["points"]
            .as_array()
            .unwrap()
            .iter()
            .chain(want["upper"].as_array().unwrap())
            .chain(std::iter::once(&want["target"]))
            .filter_map(Value::as_f64)
            .fold(0.0f64, |most, x| most.max(x.abs()));
        let close = |path: &str, a: &Value, b: &Value| match (a.as_f64(), b.as_f64()) {
            (Some(a), Some(b)) => assert!((a - b).abs() <= 1e-13 * scale.max(a.abs()), "{name}: {path} {a} against {b}"),
            _ => assert_eq!(a, b, "{name}: {path}"),
        };
        for key in want.as_object().unwrap().keys() {
            match (&want[key], &out[key]) {
                (Value::Array(w), Value::Array(o)) => {
                    assert_eq!(w.len(), o.len(), "{name}: {key}");
                    for (i, (w, o)) in w.iter().zip(o).enumerate() {
                        close(&format!("{key}[{i}]"), o, w);
                    }
                }
                (Value::Object(w), Value::Object(o)) => {
                    for (field, w) in w {
                        close(&format!("{key}.{field}"), &o[field], w);
                    }
                }
                (w, o) => close(key, o, w),
            }
        }
    }
}

/// The Learn articles' worked examples, to the digits they print.
#[test]
fn the_learn_articles_examples() {
    let nickel = [80.1, 80.5, 80.6, 81.4, 78.7, 79.4, 79.4, 78.6, 81.3, 79.2, 79.5, 80.5, 79.3, 79.9, 79.2, 80.1, 79.0, 77.4, 78.0, 78.1];
    let ewma = time_weighted(&input(json!({
        "chart": "ewma", "subgroups": singles(&nickel), "target": 80.0, "sigma": 1.2, "lambda": 0.2, "width": 3.0
    })))
    .unwrap();
    let z: Vec<f64> = ewma.points.iter().map(|p| round(p.unwrap(), 3)).collect();
    assert_eq!(
        z,
        [
            80.02, 80.116, 80.213, 80.45, 80.1, 79.96, 79.848, 79.598, 79.939, 79.791, 79.733, 79.886, 79.769, 79.795, 79.676, 79.761,
            79.609, 79.167, 78.934, 78.767
        ]
    );
    assert_eq!(round(ewma.upper[0].unwrap(), 2), 80.72);
    assert_eq!(round(ewma.lower[19].unwrap(), 3), 78.8);
    assert_eq!(ewma.outside, [19]);

    let wire =
        [2.005, 2.003, 1.993, 2.003, 2.002, 1.995, 1.999, 1.998, 2.008, 1.996, 2.001, 1.998, 2.004, 2.008, 2.002, 2.003, 2.008, 2.008];
    let cusum = time_weighted(&input(json!({
        "chart": "cusum", "subgroups": singles(&wire), "target": 2.0, "sigma": 0.004, "k": 0.5, "h": 4.0
    })))
    .unwrap();
    let up: Vec<f64> = cusum.points.iter().map(|p| round(p.unwrap() * 1000.0, 6)).collect();
    assert_eq!(up, [3.0, 4.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 6.0, 0.0, 0.0, 0.0, 2.0, 8.0, 8.0, 9.0, 15.0, 21.0]);
    let down: Vec<f64> = cusum.lower_points.unwrap().iter().map(|p| round(-p.unwrap() * 1000.0, 6).abs()).collect();
    assert_eq!(down, [0.0, 0.0, 5.0, 0.0, 0.0, 3.0, 2.0, 2.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    assert_eq!(round(cusum.upper[0].unwrap(), 6), 0.016);
    assert_eq!(cusum.outside, [17]);
    let shift = cusum.upward.unwrap();
    assert_eq!((shift.signal, shift.start), (17, 12));
    assert_eq!(round(shift.mean.unwrap(), 4), 2.0055);

    let fat = [
        2.998, 2.970, 3.027, 2.987, 3.042, 2.956, 3.014, 2.999, 3.022, 2.975, 3.008, 3.046, 2.966, 2.987, 3.031, 3.018, 3.081, 3.020,
        3.025, 3.065,
    ];
    let average = time_weighted(&input(json!({
        "chart": "moving-average", "subgroups": singles(&fat), "target": 3.0, "sigma": 0.03, "span": 4, "width": 3.0
    })))
    .unwrap();
    // M₉, M₁₂ and M₁₄ fall exactly halfway between the printed digits (2.99775, 3.01275 and
    // 3.00175), which the article rounds down, so each is held within half a unit of the 4th place.
    let printed = [
        2.998, 2.984, 2.9983, 2.9955, 3.0065, 3.003, 2.9997, 3.0027, 2.9977, 3.0025, 3.001, 3.0127, 2.9988, 3.0017, 3.0075, 3.0005, 3.0293,
        3.0375, 3.036, 3.0477,
    ];
    for (point, printed) in average.points.iter().zip(printed) {
        assert!((point.unwrap() - printed).abs() <= 0.5e-4 + 1e-12, "{point:?} against {printed}");
    }
    let upper: Vec<f64> = average.upper.iter().take(4).map(|u| round(u.unwrap(), 4)).collect();
    assert_eq!(upper, [3.09, 3.0636, 3.052, 3.045]);
    assert_eq!(average.outside, [19]);
}
