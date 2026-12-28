//! Stat › Regression › Orthogonal regression held to the Learn article's worked example, to NIST
//! Dataplot's, to scripts/references/orthogonalRegression.py and to what it refuses.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_engine::run;

fn fit(input: &Value) -> Result<Value, String> {
    run("stat.regression.orthogonal", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|why| why.to_string())
}

fn close(a: &Value, b: f64, tolerance: f64, label: &str) {
    let a = a.as_f64().unwrap_or(f64::NAN);
    assert!((a - b).abs() <= tolerance, "{label}: {a} against {b}");
}

fn panels() -> Value {
    json!({
        "x": [[67.6, 69.0, 50.9, 36.6, 23.6, 43.8, 42.9, 22.5, 21.9, 79.8, 57.9, 34.1, 46.1, 78.1, 72.8, 70.3, 42.5, 48.2, 60.8, 22.5]],
        "y": [[73.1, 72.3, 48.5, 38.5, 21.2, 44.2, 45.8, 18.9, 22.6, 82.4, 63.0, 32.4, 48.9, 79.2, 75.9, 71.5, 47.6, 52.2, 67.5, 25.1]],
        "ratio": 4,
        "confidence": 0.95,
        "at": [30, 50, 60, 70],
    })
}

/// Every number the Learn article prints of its two coating gauges.
#[test]
fn article_example() {
    let out = fit(&panels()).unwrap();
    close(&out["constant"]["estimate"], -1.623, 5e-4, "intercept");
    close(&out["slope"]["estimate"], 1.0719, 5e-5, "slope");
    close(&out["jackknifeConstant"]["se"], 1.713, 5e-4, "the intercept's jackknife standard error");
    close(&out["jackknifeSlope"]["se"], 0.0312, 5e-5, "the slope's");
    for (k, gap) in [(3, 0.54), (4, 1.97), (5, 2.7), (6, 3.41)] {
        close(&out["at"][k]["gap"], gap, if k == 5 { 0.05 } else { 5e-3 }, "the gauges' difference");
    }
    close(&out["leastSquaresSlope"], 1.0684, 5e-5, "the least-squares slope");
    close(&out["correlation"], 0.993, 5e-4, "correlation");
    let mut alike = panels();
    alike["ratio"] = json!(1);
    close(&fit(&alike).unwrap()["slope"]["estimate"], 1.0769, 5e-5, "the slope with equal errors");
}

/// NIST's Dataplot reference manual, "Deming Fit": its 10 pairs, its delta of 4 (X's error variance
/// over Y's, so 1/4 here), and what it prints.
#[test]
fn reproduces_nist_dataplot() {
    let input = |confidence: f64| {
        json!({
            "x": [[7.0, 8.3, 10.5, 9.0, 5.1, 8.2, 10.2, 10.3, 7.1, 5.9]],
            "y": [[7.9, 8.2, 9.6, 9.0, 6.5, 7.3, 10.2, 10.6, 6.3, 5.2]],
            "ratio": 0.25,
            "confidence": confidence,
        })
    };
    let out = fit(&input(0.95)).unwrap();
    let (constant, slope) = (&out["jackknifeConstant"], &out["jackknifeSlope"]);
    for (value, printed, places) in [
        (&out["constant"]["estimate"], -0.08974, 5e-6),
        (&constant["se"], 1.72199, 5e-6),
        (&constant["corrected"], -0.04481, 5e-6),
        (&out["slope"]["estimate"], 1.00119, 5e-6),
        (&slope["se"], 0.18718, 5e-6),
        (&slope["corrected"], 0.99766, 5e-6),
        (&out["meanX"], 8.16, 1e-9),
        (&out["meanY"], 8.08, 1e-9),
        (&out["fittedX"][0], 7.784546, 5e-7),
        (&out["fits"][0], 7.704097, 5e-7),
        (&out["residuals"][0], 0.9813853, 5e-8),
    ] {
        close(value, printed, places * 1.02, &printed.to_string());
    }
    for (confidence, limits) in [(0.90, [0.65313, 1.34926]), (0.95, [0.56956, 1.43283]), (0.99, [0.37314, 1.62925])] {
        let out = fit(&input(confidence)).unwrap();
        close(&out["jackknifeSlope"]["lower"], limits[0], 5.1e-6, "lower limit");
        close(&out["jackknifeSlope"]["upper"], limits[1], 5.1e-6, "upper limit");
    }
    close(&constant["lower"], -4.06066, 5.1e-6, "the constant's lower limit");
    close(&constant["upper"], 3.88117, 5.1e-6, "the constant's upper limit");
}

/// The largest difference between what the engine gives and the reference: a share of the value,
/// or of the standard error or the size of the column it is worked from where those are larger.
fn worst(path: &str, got: &Value, expected: &Value, unit: f64, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            let own = expected["se"].as_f64().unwrap_or(0.0);
            for (key, value) in map {
                // A normal tail turns z's own share of rounding into z² times it.
                if let Some(z) = match key.as_str() {
                    "p" => expected["z"].as_f64(),
                    "alikeP" => expected["alikeZ"].as_f64(),
                    "gapP" => expected["gap"].as_f64().map(|gap| gap / own),
                    _ => None,
                } {
                    let (have, want) = (got[key.as_str()].as_f64().unwrap_or(f64::NAN), value.as_f64().unwrap());
                    let gap = (have - want).abs() / want.max(f64::MIN_POSITIVE) / (1.0 + z * z);
                    if gap > out.0 || gap.is_nan() {
                        *out = (if gap.is_nan() { f64::INFINITY } else { gap }, format!("{path}.{key}: {have:e} against {want:e}"));
                    }
                    continue;
                }
                let unit = match key.as_str() {
                    "estimate" | "lower" | "upper" | "corrected" | "fit" | "gap" | "gapLower" | "gapUpper" => own.max(unit),
                    "z" | "alikeZ" | "correlation" | "standardized" => 1.0,
                    _ => unit,
                };
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, unit, out);
            }
        }
        Value::Array(items) => {
            assert_eq!(got.as_array().map(Vec::len), Some(items.len()), "{path}");
            for (i, item) in items.iter().enumerate() {
                worst(&format!("{path}[{i}]"), &got[i], item, unit, out);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let have = got.as_f64().unwrap_or(f64::NAN);
            let gap = (have - want).abs() / want.abs().max(unit).max(f64::MIN_POSITIVE);
            if gap > out.0 || gap.is_nan() {
                *out = (if gap.is_nan() { f64::INFINITY } else { gap }, format!("{path}: {got} against {want}"));
            }
        }
        other if other != got => *out = (f64::INFINITY, format!("{path}: {got} against {other}")),
        _ => {}
    }
}

#[test]
fn reproduces_the_reference() {
    let text =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/orthogonal-regression.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    for case in file["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut out = fit(&case["input"]).unwrap_or_else(|why| panic!("{name}: {why}"));
        out["unusual"] = json!(out["unusual"].as_array().unwrap().iter().map(|one| one["row"].clone()).collect::<Vec<_>>());
        // What the line leaves is worked from the column's own size.
        // Past 10^±40 the engine takes a value as its double rather than as it is written, and what the
        // line leaves is worked from that rounding, some 30 times smaller than the values here.
        let size = |key: &str| case["output"][key].as_array().unwrap().iter().fold(0.0f64, |m, v| m.max(v.as_f64().unwrap().abs()));
        let far = [size("x"), size("y")].iter().any(|size| !(1e-40..1e40).contains(size));
        // A level of 99.99% taken as its double moves z by some 1e-13 of itself.
        let sure = case["input"]["confidence"].as_f64().unwrap() > 0.999;
        let allowed = if far || sure { 1e-13 } else { 2e-14 };
        let scatter = case["output"]["errorVarianceY"].as_f64().unwrap().sqrt();
        for (key, expected) in case["output"].as_object().unwrap() {
            let unit = match key.as_str() {
                "residuals" | "fits" | "fittedX" => scatter,
                "standardized" | "correlation" => 1.0,
                _ => 0.0,
            };
            let mut gap = (0.0, String::new());
            worst(key, &out[key.as_str()], expected, unit, &mut gap);
            assert!(gap.0 < allowed, "{name}: {:e} {}", gap.0, gap.1);
        }
    }
}

/// The line takes no side: with the instruments exchanged and the ratio turned over, the slope is
/// 1 over the slope; and units change nothing but the units.
#[test]
fn exchanging_the_instruments_turns_the_line_over() {
    let out = fit(&panels()).unwrap();
    let mut other = panels();
    let (x, y) = (other["x"].take(), other["y"].take());
    (other["x"], other["y"], other["ratio"], other["at"]) = (y, x, json!(0.25), json!([]));
    let turned = fit(&other).unwrap();
    let slope = out["slope"]["estimate"].as_f64().unwrap();
    close(&turned["slope"]["estimate"], 1.0 / slope, 1e-15, "the slope turned over");
    close(&turned["constant"]["estimate"], -out["constant"]["estimate"].as_f64().unwrap() / slope, 1e-13, "the constant turned over");
    close(&turned["errorVarianceY"], out["errorVarianceX"].as_f64().unwrap(), 1e-13, "the error of X");
}

#[test]
fn a_line_through_every_point_has_no_scatter() {
    let out = fit(&json!({ "x": [[1.1, 2.3, 3.7, 4.2, 5.9]], "y": [[3.3, 5.7, 8.5, 9.5, 12.9]], "ratio": 1, "confidence": 0.95 })).unwrap();
    close(&out["slope"]["estimate"], 2.0, 1e-15, "slope");
    close(&out["constant"]["estimate"], 1.1, 1e-15, "constant");
    assert_eq!((&out["errorVarianceX"], &out["slope"]["se"]), (&json!(0.0), &json!(0.0)));
    assert_eq!((&out["slope"]["p"], &out["jackknifeSlope"], &out["standardized"][0]), (&Value::Null, &Value::Null, &Value::Null));
    assert!(out["unusual"].as_array().unwrap().is_empty());
}

#[test]
fn refuses_what_gives_no_line() {
    let data = |x: Value, y: Value, ratio: Value| json!({ "x": x, "y": y, "ratio": ratio, "confidence": 0.95 });
    for (input, said) in [
        (data(json!([[1, 2]]), json!([[1, 2]]), json!(1)), "at least 3 rows"),
        (data(json!([[2, 2, 2, 2]]), json!([[1, 2, 3, 4]]), json!(1)), "X is the same in every row"),
        (data(json!([[1, 2, 3, 4]]), json!([[0.3, 0.3, 0.3, 0.3]]), json!(1)), "Y is the same in every row"),
        (data(json!([[1, 2, 3, 4]]), json!([[1, 2, 3, 4]]), Value::Null), "Give the error variance ratio"),
        (data(json!([[1, 2, 3, 4]]), json!([[1, 2, 3, 4]]), json!(0)), "must be a positive number"),
        (data(json!([[1, 2, 3, 4], [1, 2, 3, 4]]), json!([[1, 2, 3, 4], [1, 2, 3, 5]]), Value::Null), "never differ"),
        (data(json!([[1, 2, 1, 2]]), json!([[1, 1, 2, 2]]), json!(1)), "do not move together"),
        (data(json!([[1, 2, 1, 2]]), json!([[1, 1, 9, 9]]), json!(1)), "do not move together"),
        (data(json!([[1e200, 2e200, 3e200]]), json!([[1, 2, 3]]), json!(1)), "too large or too small"),
        (data(json!([[1, 2, 3]]), json!([[1, 2]]), json!(1)), "same number of values"),
    ] {
        let why = fit(&input).unwrap_err();
        assert!(why.contains(said), "{input}: {why}");
    }
    // With all the leaning in X, a level line is the answer: Y does not change with X.
    let out = fit(&data(json!([[1, 9, 1, 9]]), json!([[1, 1, 2, 2]]), json!(1))).unwrap();
    close(&out["slope"]["estimate"], 0.0, 0.0, "a level line");
}

/// Damaged and random inputs: an answer that is finite and the least of its neighbours, or a
/// refusal, never a panic.
#[test]
fn never_panics_and_finds_the_least_distance() {
    let mut random = create_random(20_261_227);
    let odd = [0.0, -0.0, 1e-300, 1e150, -1e149, f64::MAX, f64::MIN_POSITIVE, 1e9, 0.1 + 0.2, 0.3];
    let mut fitted = 0;
    for round in 0..4000 {
        let n = random.next() * 12.0;
        let n = n as usize;
        let mut column = |spread: f64| -> Vec<f64> {
            (0..n)
                .map(|_| {
                    let v = random.next();
                    if round % 3 == 0 && random.next() < 0.1 {
                        odd[(random.next() * odd.len() as f64) as usize]
                    } else if round % 5 == 0 {
                        (v * 4.0).floor()
                    } else {
                        (v * spread * 1000.0).round() / 1000.0
                    }
                })
                .collect()
        };
        let (kx, ky) = (1 + round % 3, 1 + round % 2);
        let x: Vec<Vec<f64>> = (0..kx).map(|_| column(10.0)).collect();
        let y: Vec<Vec<f64>> = (0..ky).map(|_| column(20.0)).collect();
        let ratio = if round % 4 == 0 { Value::Null } else { json!([1e-6, 0.5, 1.0, 4.0, 1e6][round % 5]) };
        let Ok(out) = fit(&json!({ "x": x, "y": y, "ratio": ratio, "confidence": 0.9, "at": [3] })) else { continue };
        fitted += 1;
        let (slope, constant) = (out["slope"]["estimate"].as_f64().unwrap(), out["constant"]["estimate"].as_f64().unwrap());
        let ratio = out["ratioOfAverages"].as_f64().unwrap();
        assert!(slope.is_finite() && constant.is_finite(), "{out}");
        if out["x"].as_array().unwrap().iter().chain(out["y"].as_array().unwrap()).any(|v| v.as_f64().unwrap().abs() > 1e6) {
            continue;
        }
        let distance = |b: f64| {
            let (mx, my) = (out["meanX"].as_f64().unwrap(), out["meanY"].as_f64().unwrap());
            let pairs = out["x"].as_array().unwrap().iter().zip(out["y"].as_array().unwrap());
            pairs.map(|(x, y)| (y.as_f64().unwrap() - my - b * (x.as_f64().unwrap() - mx)).powi(2)).sum::<f64>() / (ratio + b * b)
        };
        let own = distance(slope);
        for near in [slope - 0.01 * slope.abs().max(0.01), slope + 0.01 * slope.abs().max(0.01), 0.0, -slope, -ratio / slope] {
            assert!(!near.is_finite() || own <= distance(near) * (1.0 + 1e-9) + 1e-12, "{out}\n{near}");
        }
    }
    assert!(fitted > 1500, "{fitted}");
}
