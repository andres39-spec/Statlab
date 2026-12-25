//! Moving average, single and double exponential smoothing (P9), held to
//! scripts/references/smoothing.py (mpmath at 40 digits) in src/analyses/references/smoothing.json:
//! the three Learn articles' worked examples, the e-Handbook's series (section 6.4.3), centered
//! averages, forecasts from an earlier origin, optimal weights inside and on the edge of their
//! range, values a billion off and near 1e±140; and the recursions held to the e-Handbook's own
//! examples with its own start, and the refusals.

use serde_json::{Value, json};
use statlab_engine::smoothing::{SmoothingInput, optimal_double, optimal_single, smooth_double, smooth_single, smoothing};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/smoothing.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

fn input(value: Value) -> SmoothingInput {
    serde_json::from_value(value).unwrap()
}

/// The largest relative difference between what the engine gives and the reference, with its path;
/// a text, flag or missing value that differs is infinitely far. A fit, residual or level is held
/// against the size of the values, since a residual near 0 is the difference of two of them.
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
            let relative = ["residuals", "trend", "initialTrend", "fits", "smoothed", "averages", "forecast", "lower", "upper", "initial"]
                .iter()
                .any(|key| path.contains(key));
            let floor = if relative { scale } else { 0.0 };
            let gap = (have - want).abs() / want.abs().max(floor).max(1e-300);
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

#[test]
fn reproduces_the_reference() {
    for case in cases() {
        let out = serde_json::to_value(smoothing(&input(case["input"].clone())).unwrap()).unwrap();
        let values: Vec<f64> = case["input"]["values"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let first = values[0];
        let spread = values.iter().fold(0.0_f64, |m, v| m.max((v - first).abs()));
        let mut gap = (0.0, String::new());
        worst("", &out, &case["output"], spread, &mut gap);
        // The optimal weights come from Newton's method on the exact gradient, to about 2e-14;
        // everything else agrees with mpmath to a few units in the last place.
        assert!(gap.0 <= 1e-12, "{}: {} ({:e})", case["name"], gap.1, gap.0);
    }
}

#[test]
fn holds_the_learn_articles() {
    let seals = [
        124.0, 130.0, 124.0, 104.0, 131.0, 125.0, 114.0, 127.0, 124.0, 124.0, 120.0, 127.0, 126.0, 133.0, 129.0, 142.0, 135.0, 131.0,
        126.0, 132.0,
    ];
    let out = smoothing(&input(json!({ "method": "moving-average", "values": seals, "length": 4, "forecasts": 1 }))).unwrap();
    assert_eq!(out.fits[4], Some(120.5));
    assert_eq!(format!("{:.2} {:.2} {:.2}", out.mape.unwrap(), out.mad, out.msd), "3.81 4.92 38.19");
    let f = &out.forecasts[0];
    assert_eq!(f.forecast, 131.0);
    assert_eq!(format!("{:.1} {:.1}", f.lower, f.upper), "118.9 143.1");
    // The weeks before and after the second line started.
    assert_eq!(format!("{:.1} {:.1}", seals[..12].iter().sum::<f64>() / 12.0, seals[12..].iter().sum::<f64>() / 8.0), "122.8 131.8");
    // Each length's measures over weeks 7 to 20, from its residuals.
    let on_common_weeks: Vec<String> = [2, 3, 4, 6]
        .into_iter()
        .map(|k| {
            let out = smoothing(&input(json!({ "method": "moving-average", "values": seals, "length": k }))).unwrap();
            let errors: Vec<(f64, f64)> = (6..20).map(|t| (out.residuals[t].unwrap(), seals[t])).collect();
            let m = errors.len() as f64;
            let mape = 100.0 * errors.iter().map(|(e, y)| (e / y).abs()).sum::<f64>() / m;
            let mad = errors.iter().map(|(e, _)| e.abs()).sum::<f64>() / m;
            let msd = errors.iter().map(|(e, _)| e * e).sum::<f64>() / m;
            format!("{k}: {mape:.2} {mad:.2} {msd:.2}")
        })
        .collect();
    assert_eq!(on_common_weeks, ["2: 4.20 5.32 42.52", "3: 3.52 4.52 33.17", "4: 3.62 4.68 35.23", "6: 4.12 5.30 41.45"]);

    let inserts = [
        218.0, 219.0, 213.0, 204.0, 204.0, 208.0, 210.0, 194.0, 190.0, 213.0, 200.0, 203.0, 210.0, 205.0, 198.0, 200.0, 178.0, 204.0,
        193.0, 188.0,
    ];
    let out = smoothing(&input(json!({ "method": "single", "values": inserts, "optimal": true, "forecasts": 1 }))).unwrap();
    let alpha = out.alpha.unwrap();
    assert_eq!(format!("{alpha:.3} {} {:.1}", out.initial.unwrap(), out.sse), "0.311 211 1727.5");
    assert_eq!(format!("{:.2} {:.2} {:.2}", out.mape.unwrap(), out.mad, out.msd), "3.66 7.22 86.38");
    let f = &out.forecasts[0];
    assert_eq!(format!("{:.1} {:.1} {:.1}", f.forecast, f.lower, f.upper), "193.6 175.9 211.3");
    assert_eq!(format!("{:.2}", out.smoothed.as_ref().unwrap()[0]), "213.17");
    let weights: Vec<String> = (0..4).map(|k| format!("{:.3}", alpha * (1.0 - alpha).powi(k))).collect();
    assert_eq!(weights, ["0.311", "0.214", "0.148", "0.102"]);
    let fits: Vec<String> = out.fits.iter().map(|f| format!("{:.2}", f.unwrap())).collect();
    assert_eq!(fits[..4], ["211.00", "213.17", "214.98", "214.37"]);
    assert_eq!(fits[19], "196.08");
    for (alpha, expected) in [(0.2, "3.73 7.33 89.65 196.0"), (0.3, "3.66 7.22 86.40 193.7"), (0.45, "3.74 7.41 89.06 191.9")] {
        let out = smoothing(&input(json!({ "method": "single", "values": inserts, "alpha": alpha, "forecasts": 1 }))).unwrap();
        let line = format!("{:.2} {:.2} {:.2} {:.1}", out.mape.unwrap(), out.mad, out.msd, out.forecasts[0].forecast);
        assert_eq!(line, expected);
    }
    assert_eq!(format!("{:.1} {:.1}", inserts[..10].iter().sum::<f64>() / 10.0, inserts[10..].iter().sum::<f64>() / 10.0), "207.3 197.9");

    let fittings = [
        298.0, 312.0, 323.0, 302.0, 308.0, 315.0, 332.0, 333.0, 343.0, 344.0, 346.0, 350.0, 351.0, 361.0, 353.0, 361.0, 370.0, 383.0,
        371.0, 372.0, 380.0, 394.0, 391.0, 405.0,
    ];
    let out = smoothing(&input(json!({ "method": "double", "values": fittings, "optimal": true, "forecasts": 6 }))).unwrap();
    assert_eq!(format!("{:.3} {:.3} {:.1}", out.alpha.unwrap(), out.gamma.unwrap(), out.sse), "0.406 0.144 1790.5");
    assert_eq!(format!("{:.2} {:.3}", out.initial.unwrap(), out.initial_trend.unwrap()), "304.47 1.486");
    assert_eq!(format!("{:.2} {:.2} {:.2}", out.mape.unwrap(), out.mad, out.msd), "2.08 7.14 74.61");
    let (levels, trends) = (out.smoothed.as_ref().unwrap(), out.trend.as_ref().unwrap());
    assert_eq!(format!("{:.2} {:.2} {:.2} {:.2}", levels[0], trends[0], levels[23], trends[23]), "302.73 1.02 399.36 4.52");
    assert_eq!(format!("{:.2}", trends[9]), "3.96");
    let fits: Vec<String> = out.fits.iter().map(|f| format!("{:.1}", f.unwrap())).collect();
    assert_eq!(fits[..2], ["306.0", "303.7"]);
    assert_eq!(fits[23], "395.5");
    let forecasts: Vec<String> = out.forecasts.iter().map(|f| format!("{:.1}", f.forecast)).collect();
    assert_eq!(forecasts, ["403.9", "408.4", "412.9", "417.5", "422.0", "426.5"]);
    let (first, last) = (&out.forecasts[0], &out.forecasts[5]);
    assert_eq!(format!("{:.1} {:.1} {:.1} {:.1}", first.lower, first.upper, last.lower, last.upper), "386.4 421.4 400.0 453.0");
    let out = smoothing(&input(json!({ "method": "double", "values": fittings, "alpha": 0.3, "gamma": 0.1, "forecasts": 6 }))).unwrap();
    assert_eq!(format!("{:.2} {:.3}", out.initial.unwrap(), out.initial_trend.unwrap()), "297.78 4.171");
    assert_eq!(format!("{:.2} {:.2} {:.2}", out.mape.unwrap(), out.mad, out.msd), "1.90 6.50 60.27");
    let forecasts: Vec<String> = out.forecasts.iter().map(|f| format!("{:.1}", f.forecast)).collect();
    assert_eq!(forecasts, ["402.8", "407.1", "411.4", "415.6", "419.9", "424.2"]);
}

/// The e-Handbook of Statistical Methods, sections 6.4.3.1 to 6.4.3.4, with its own starts.
#[test]
fn holds_the_handbook() {
    let series = [71.0, 70.0, 69.0, 68.0, 64.0, 65.0, 72.0, 78.0, 75.0, 75.0, 75.0, 70.0];
    let (_, errors) = smooth_single(&series, 0.1, 71.0);
    let sse: f64 = errors.iter().map(|e| e * e).sum();
    // The e-Handbook prints 208.94 and an MSE of 19.0 from smoothed values rounded to 2 decimals.
    assert!((sse - 208.94).abs() < 0.2, "{sse}");
    assert_eq!(format!("{:.1}", sse / 11.0), "19.0");

    let trend = [6.4, 5.6, 7.8, 8.8, 11.0, 11.6, 16.7, 15.3, 21.6, 22.4];
    // S₁ = 6.4 and b₁ = 0.8 at period 1: L₀ = 5.6 and T₀ = 0.8 give them for any weights.
    let (levels, trends, _) = smooth_double(&trend, 0.3623, 1.0, 5.6, 0.8);
    let forecasts: Vec<String> = (1..=5).map(|m| format!("{:.1}", levels[9] + m as f64 * trends[9])).collect();
    assert_eq!(forecasts, ["25.8", "28.7", "31.7", "34.6", "37.6"]);
    // Its optimal weights: α = 0.977 for single smoothing from y₁, and α = 0.3623 with γ = 1 for
    // double smoothing, on the edge of the square.
    assert_eq!(format!("{:.3}", optimal_single(&trend, 6.4)), "0.977");
    let (a, g) = optimal_double(&trend, 5.6, 0.8);
    assert_eq!(g, 1.0);
    assert_eq!(format!("{a:.4}"), "0.3623");
}

#[test]
fn refuses_what_it_cannot_do() {
    let refuse = |value: Value, message: &str| {
        let error = smoothing(&input(value)).unwrap_err().to_string();
        assert!(error.contains(message), "{error}");
    };
    refuse(json!({ "method": "single", "values": [1.0, null, 3.0, 4.0], "alpha": 0.2 }), "value in every period");
    refuse(json!({ "method": "single", "values": [1.0, 2.0], "alpha": 0.2 }), "at least 3 values");
    refuse(json!({ "method": "double", "values": [1.0, 2.0, 4.0], "alpha": 0.2, "gamma": 0.2 }), "at least 4 values");
    refuse(json!({ "method": "moving-average", "values": [1.0, 2.0, 4.0], "length": 3 }), "more values than its length");
    refuse(json!({ "method": "moving-average", "values": [1.0, 2.0, 4.0], "length": 0 }), "1 or more");
    refuse(json!({ "method": "single", "values": [1.0, 2.0, 4.0], "alpha": -0.1 }), "between 0 and 1");
    refuse(json!({ "method": "single", "values": [1.0, 2.0, 4.0], "alpha": 1.5 }), "between 0 and 1");
    refuse(json!({ "method": "double", "values": [1.0, 2.0, 4.0, 3.0], "alpha": 0.5 }), "between 0 and 1");
    refuse(json!({ "method": "single", "values": [5.0, 5.0, 5.0, 5.0], "optimal": true }), "give a weight");
    refuse(json!({ "method": "double", "values": [1.0, 3.0, 5.0, 7.0, 9.0], "optimal": true }), "straight line");
    refuse(json!({ "method": "single", "values": [1.0, 2.0, 4.0], "alpha": 0.5, "forecasts": 1001 }), "at most 1000");
    refuse(json!({ "method": "single", "values": [1.0, 2.0, 4.0], "alpha": 0.5, "forecasts": 2, "origin": 4 }), "from 1 to the last");
    refuse(
        json!({ "method": "moving-average", "values": [1.0, 2.0, 4.0, 5.0], "length": 3, "forecasts": 2, "origin": 2 }),
        "length to the last",
    );
    refuse(json!({ "method": "single", "values": [0.0, 1e200, 4.0], "alpha": 0.5 }), "other units");
    refuse(json!({ "method": "single", "values": [0.0, 1e-160, 0.0], "alpha": 0.5 }), "other units");
    refuse(json!({ "method": "triple", "values": [1.0, 2.0, 4.0] }), "moving-average, single or double");
}

#[test]
fn takes_a_constant_series_with_given_weights() {
    let out = smoothing(&input(json!({ "method": "single", "values": [5.0, 5.0, 5.0], "alpha": 0.3, "forecasts": 1 }))).unwrap();
    assert_eq!((out.mad, out.msd, out.mape), (0.0, 0.0, Some(0.0)));
    assert_eq!((out.forecasts[0].lower, out.forecasts[0].upper), (5.0, 5.0));
    let out = smoothing(&input(json!({ "method": "moving-average", "values": [0.0, 0.0, 0.0], "length": 2 }))).unwrap();
    assert_eq!(out.mape, None, "MAPE needs a value other than 0");
}

/// A given weight of 0 is the part that never moves: the single smoothing stays at its start, and
/// Holt's level and trend follow the starting line, whatever γ, when α is 0, or keep the starting
/// slope when γ is 0; the optimal weights, which can come out as 0, can be given back.
#[test]
fn takes_weights_of_zero() {
    let values = [3.0, 4.5, 4.0, 6.0, 5.5, 7.0, 6.5, 8.0, 9.5, 9.0, 10.5, 12.0];
    let single = smoothing(&input(json!({ "method": "single", "values": values, "alpha": 0.0, "forecasts": 2 }))).unwrap();
    let start = single.initial.unwrap();
    assert!(single.smoothed.as_ref().unwrap().iter().all(|&s| s == start));
    assert_eq!(single.forecasts[1].forecast, start);
    for gamma in [0.0, 0.6] {
        let double =
            smoothing(&input(json!({ "method": "double", "values": values, "alpha": 0.0, "gamma": gamma, "forecasts": 2 }))).unwrap();
        let (l0, t0) = (double.initial.unwrap(), double.initial_trend.unwrap());
        for (t, &level) in double.smoothed.as_ref().unwrap().iter().enumerate() {
            assert!((level - (l0 + t0 * (t + 1) as f64)).abs() < 1e-12, "γ = {gamma}");
            assert!((double.trend.as_ref().unwrap()[t] - t0).abs() < 1e-15);
        }
    }
    let double = smoothing(&input(json!({ "method": "double", "values": values, "alpha": 0.4, "gamma": 0.0 }))).unwrap();
    assert!(double.trend.unwrap().iter().all(|&t| t == double.initial_trend.unwrap()));
}
