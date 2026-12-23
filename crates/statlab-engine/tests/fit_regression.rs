//! Fit regression model against the reference values of scripts/references/fitRegression.py
//! (mpmath to 100 digits): StatLab's own cure study with main effects, interactions and
//! a full quadratic, NIST's Longley, categorical predictors with their own lines and slopes, two
//! factors and their interaction, weights, an aliased predictor, an empty cell, values near 1e±200,
//! an exact plane, a point of leverage 1, the fewest rows and a flat response; and its refusals.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/fit-regression.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn fitted(input: &Value) -> Result<Value, String> {
    run("stat.regression.fit", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

/// Values in the response's units, whose error is measured against the response's size.
const RESPONSE_UNITS: [&str; 4] = ["fit", "fits", "residuals", "residual"];

/// Every number within 1e-11 of the reference (relative), or of the response's size for values
/// in its units, which cancel near a fit's points.
fn agree(rust: &Value, reference: &Value, path: &str, scale: f64, units: bool) {
    match (rust, reference) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            // An exact 0 (a flat response's slope) is the doubles' rounding of one.
            let floor = if units {
                1e-13 * scale
            } else if b == 0.0 {
                1e-25 * scale
            } else {
                0.0
            };
            assert!((a - b).abs() <= 1e-11 * b.abs() + floor, "{path}: Rust {a}, reference {b}");
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: length");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                agree(a, b, &format!("{path}[{i}]"), scale, units);
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: keys {:?} against {:?}", a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
            for (key, b) in b {
                let a = a.get(key).unwrap_or_else(|| panic!("{path}.{key}: missing"));
                agree(a, b, &format!("{path}.{key}"), scale, units || RESPONSE_UNITS.contains(&key.as_str()));
            }
        }
        _ => assert_eq!(rust, reference, "{path}"),
    }
}

#[test]
fn reproduce_the_reference_cases() {
    for case in references()["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let out = fitted(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        let scale = case["input"]["y"].as_array().unwrap().iter().fold(0.0f64, |m, v| m.max(v.as_f64().unwrap().abs()));
        agree(&out, &case["output"], name, scale, false);
    }
}

/// StatLab's own cure study, to the digits statsmodels' OLS gives it in doubles
/// (scripts/references/fitRegression.py).
#[test]
fn reproduce_the_cure_study() {
    let conc = [9, 10, 9, 7, 3, 9, 6, 6, 10, 7, 8, 10, 8, 8, 10, 4, 7, 3, 5, 9, 6, 8, 10, 9, 5, 5, 5, 8, 7, 5, 5, 5];
    let ratio = [7, 13, 13, 1, 10, 13, 1, 1, 4, 10, 7, 10, 10, 1, 7, 1, 13, 4, 1, 4, 4, 10, 13, 4, 13, 13, 1, 4, 7, 7, 7, 7];
    let temp = [
        180, 180, 100, 120, 100, 160, 100, 120, 160, 140, 180, 120, 180, 160, 160, 180, 180, 160, 180, 180, 100, 140, 180, 140, 180, 160,
        120, 100, 140, 120, 120, 120,
    ];
    let time = [7, 5, 7, 5, 1, 1, 5, 7, 5, 1, 1, 3, 5, 1, 7, 1, 5, 1, 3, 3, 3, 1, 1, 1, 1, 1, 3, 7, 5, 5, 5, 5];
    let hardness = [
        4.85, 5.9, 4.75, 1.6, 3.0, 4.85, 2.25, 1.25, 4.6, 4.95, 5.6, 4.45, 6.05, 1.75, 5.05, 1.8, 6.1, 2.3, 2.25, 5.2, 2.7, 4.95, 6.2, 4.2,
        5.15, 5.05, 2.1, 3.9, 5.75, 4.3, 4.35, 4.35,
    ];
    let out = fitted(&json!({"y": hardness, "continuous": [conc, ratio, temp, time], "terms": [[0], [1], [2], [3]]})).unwrap();
    let printed = |value: &Value, shown: f64, places: i32| {
        let value = value.as_f64().unwrap();
        assert!((value - shown).abs() <= 10f64.powi(-places) / 2.0 * (1.0 + 1e-9), "{value} against {shown}");
    };
    printed(&out["coefficients"][1]["coef"], 0.173174, 6);
    printed(&out["coefficients"][2]["t"], 7.28, 2);
    printed(&out["coefficients"][3]["vif"], 1.24, 2);
    printed(&out["s"], 0.749898, 6);
    printed(&json!(100.0 * out["rSquaredPred"].as_f64().unwrap()), 70.63, 2);
    printed(&out["terms"][1]["ss"], 29.8335, 4);
    printed(&out["lackOfFit"]["f"], 728.72, 2);
    printed(&out["pureError"]["ss"], 0.0017, 4);
    printed(&out["aicc"], 82.3149, 4);
    assert_eq!(out["unusual"][0]["row"], 29);
}

/// The Learn article's surface roughness on 18 turned shafts (content/learn/en/regression-analysis.md),
/// to every digit it prints, with coolant and without.
#[test]
fn reproduce_the_learn_article() {
    let feed = [0.10, 0.15, 0.20, 0.25, 0.30, 0.10, 0.15, 0.20, 0.25, 0.30, 0.10, 0.15, 0.20, 0.25, 0.30, 0.15, 0.20, 0.25];
    let speed = [150, 200, 250, 150, 200, 250, 200, 250, 150, 250, 150, 200, 250, 150, 200, 150, 200, 250];
    let coolant = [4, 6, 8, 6, 8, 4, 8, 4, 6, 6, 8, 4, 6, 8, 4, 6, 4, 8];
    let ra = [0.93, 1.28, 1.56, 2.05, 2.42, 0.68, 1.27, 1.69, 2.09, 2.32, 0.99, 1.28, 1.58, 2.06, 2.44, 1.40, 1.53, 1.94];
    let printed = |value: &Value, shown: f64, places: i32| {
        let value = value.as_f64().unwrap();
        assert!((value - shown).abs() <= 10f64.powi(-places) / 2.0 * (1.0 + 1e-9), "{value} against {shown}");
    };
    let percent = |value: &Value| json!(100.0 * value.as_f64().unwrap());
    let full = fitted(&json!({"y": ra, "continuous": [feed, speed, coolant], "terms": [[0], [1], [2]]})).unwrap();
    let coefficients = &full["coefficients"];
    printed(&coefficients[0]["coef"], 0.3833, 4);
    printed(&coefficients[0]["se"], 0.0976, 4);
    printed(&coefficients[0]["t"], 3.93, 2);
    printed(&coefficients[0]["p"], 0.002, 3);
    printed(&coefficients[1]["coef"], 7.666, 3);
    printed(&coefficients[1]["se"], 0.229, 3);
    printed(&coefficients[1]["t"], 33.41, 2);
    printed(&coefficients[1]["vif"], 1.08, 2);
    printed(&coefficients[2]["coef"], -0.001488, 6);
    printed(&coefficients[2]["se"], 0.000368, 6);
    printed(&coefficients[2]["t"], -4.04, 2);
    printed(&coefficients[2]["p"], 0.001, 3);
    printed(&coefficients[2]["vif"], 1.04, 2);
    printed(&coefficients[3]["coef"], 0.0034, 4);
    printed(&coefficients[3]["se"], 0.0093, 4);
    printed(&coefficients[3]["t"], 0.37, 2);
    printed(&coefficients[3]["p"], 0.717, 3);
    printed(&coefficients[3]["vif"], 1.06, 2);
    printed(&full["s"], 0.0626, 4);
    printed(&percent(&full["rSquared"]), 98.83, 2);
    printed(&percent(&full["rSquaredAdj"]), 98.58, 2);
    printed(&full["regression"]["ss"], 4.6195, 4);
    printed(&full["regression"]["ms"], 1.5398, 4);
    printed(&full["regression"]["f"], 393.46, 2);
    printed(&full["error"]["ss"], 0.0548, 4);
    printed(&full["error"]["ms"], 0.00391, 5);
    printed(&full["total"]["ss"], 4.6743, 4);
    // StatLab's criteria, which keep the full likelihood (the article's note).
    printed(&full["aicc"], -38.22, 2);
    printed(&full["bic"], -38.77, 2);
    let reduced = fitted(&json!({"y": ra, "continuous": [feed, speed], "terms": [[0], [1]]})).unwrap();
    printed(&reduced["coefficients"][0]["coef"], 0.4034, 4);
    printed(&reduced["coefficients"][1]["coef"], 7.685, 3);
    printed(&reduced["coefficients"][2]["coef"], -0.001505, 6);
    printed(&reduced["s"], 0.0607, 4);
    printed(&percent(&reduced["rSquared"]), 98.82, 2);
    printed(&percent(&reduced["rSquaredAdj"]), 98.66, 2);
    printed(&reduced["aicc"], -41.97, 2);
    printed(&reduced["bic"], -41.49, 2);
    // Runs 6 and 8 are the two standardized residuals past ±2.
    let unusual = reduced["unusual"].as_array().unwrap();
    assert_eq!(unusual.iter().map(|u| u["row"].as_u64().unwrap()).collect::<Vec<_>>(), [6, 8]);
    printed(&unusual[0]["standardized"], -2.28, 2);
    printed(&unusual[1]["standardized"], 2.23, 2);
}

#[test]
fn refuses_what_it_cannot_fit() {
    let bad = [
        (json!({"y": [1, 2, 3], "continuous": [[1, 2]], "terms": [[0]]}), "same number"),
        (json!({"y": [1, 2, 3, 4], "continuous": [[1, 2, 3, 4]], "terms": []}), "at least one term"),
        (json!({"y": [1, 2, 3, 4], "continuous": [[1, 2, 3, 4]], "terms": [[0], [0]]}), "twice"),
        (json!({"y": [1, 2, 3, 4], "continuous": [[1, 2, 3, 4]], "terms": [[1]]}), "Each term"),
        (json!({"y": [1, 2, 3, 4], "categorical": [{"levels": ["a", "b"], "codes": [0, 1, 0, 1]}], "terms": [[0, 0]]}), "Each term"),
        (json!({"y": [1, 2, 3, 4], "continuous": [[1, 2, 3, 4]], "terms": [[0, 0, 0]]}), "Each term"),
        (json!({"y": [1, 2, 3, 4], "categorical": [{"levels": ["a"], "codes": [0, 0, 0, 0]}], "terms": [[0]]}), "two levels"),
        (json!({"y": [1, 2, 3, 4], "categorical": [{"levels": ["a", "b"], "codes": [0, 2, 0, 1]}], "terms": [[0]]}), "levels"),
        (json!({"y": [1, 2, 3, 4], "continuous": [[1, 2, 3, 4]], "terms": [[0]], "weights": [1, -1, 1, 1]}), "weights"),
        (json!({"y": [1, 2, 3, 4], "continuous": [[5, 5, 5, 5]], "terms": [[0]]}), "None of the terms"),
        (json!({"y": [1, 2], "continuous": [[1, 2]], "terms": [[0]]}), "at least 3 rows"),
        (json!({"y": [1, 2, 3, 4], "continuous": [[1, 2, 3, 4]], "terms": [[0]], "weights": [0, 0, 1, 1]}), "at least 3 rows"),
        (json!({"y": [1, 2, 3, 4], "continuous": [[1, 2, 3, 4]], "terms": [[0]], "level": 1}), "confidence level"),
        (
            json!({"y": [1, 2, 3, 4], "continuous": [[1, 2, 3, 4]], "terms": [[0]], "predict": {"continuous": [], "rows": [5]}}),
            "every predictor",
        ),
        (
            json!({"y": [1, 2, 3, 4], "continuous": [[1, 2, 3, 4]], "terms": [[0]], "predict": {"continuous": [[5, 6]], "rows": [5]}}),
            "every predictor",
        ),
        (
            json!({"y": [1, 2, 3, 4], "categorical": [{"levels": ["a", "b"], "codes": [0, 1, 0, 1]}], "terms": [[0]], "predict": {"categorical": [[2]], "rows": [5]}}),
            "levels fitted",
        ),
    ];
    for (input, words) in bad {
        let error = fitted(&input).unwrap_err();
        assert!(error.contains(words), "{input}: {error}");
    }
}

#[test]
fn keep_their_digits_far_from_one() {
    // The same fit with every value 2^±600 off gives the same t, F, R² and VIF.
    let x1 = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let x2 = [2.0, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 9.0];
    let y = [3.1, 3.9, 7.2, 7.0, 11.4, 10.8, 15.1, 16.4];
    let base = fitted(&json!({"y": y, "continuous": [x1, x2], "terms": [[0], [1], [0, 1]]})).unwrap();
    for (sx, sy) in [(600, -600), (-600, 600)] {
        let scale = |v: &[f64], s: i32| v.iter().map(|v| v * 2f64.powi(s)).collect::<Vec<_>>();
        let far =
            fitted(&json!({"y": scale(&y, sy), "continuous": [scale(&x1, sx), scale(&x2, sx)], "terms": [[0], [1], [0, 1]]})).unwrap();
        for key in ["rSquared", "rSquaredAdj", "rSquaredPred", "aicc", "bic"] {
            let (a, b) = (far[key].as_f64().unwrap(), base[key].as_f64().unwrap());
            let shift = if key == "aicc" || key == "bic" { 16.0 * sy as f64 * std::f64::consts::LN_2 } else { 0.0 };
            assert!((a - b - shift).abs() <= 1e-12 * b.abs().max(1.0) * 100.0, "{key}: {a} against {b}");
        }
        for j in 1..4 {
            for key in ["t", "vif"] {
                let (a, b) = (far["coefficients"][j][key].as_f64().unwrap(), base["coefficients"][j][key].as_f64().unwrap());
                assert!((a - b).abs() <= 1e-12 * b.abs(), "{key} {j}: {a} against {b}");
            }
        }
    }
}

fn hald(selection: Value) -> Result<Value, String> {
    let y = [78.5, 74.3, 104.3, 87.6, 95.9, 109.2, 102.7, 72.5, 93.1, 115.9, 83.8, 113.3, 109.4];
    let x = [
        [7, 1, 11, 11, 7, 11, 3, 1, 2, 21, 1, 11, 10],
        [26, 29, 56, 31, 52, 55, 71, 31, 54, 47, 40, 66, 68],
        [6, 15, 8, 8, 6, 9, 17, 22, 18, 4, 23, 9, 8],
        [60, 52, 20, 47, 33, 22, 6, 44, 22, 26, 34, 12, 12],
    ];
    fitted(&json!({"y": y, "continuous": x, "terms": [[0], [1], [2], [3]], "selection": selection}))
}

/// Hald's cement as Draper and Smith (Applied Regression Analysis, 3rd ed., section 15.2) and
/// Montgomery, Peck and Vining (Introduction to Linear Regression Analysis, 5th ed., Example 10.2)
/// work its stepwise selection.
#[test]
fn select_hald_cement_as_the_textbooks() {
    let printed = |value: &Value, shown: f64, places: i32| {
        let value = value.as_f64().unwrap();
        assert!((value - shown).abs() <= 0.5 * 10f64.powi(-places) * (1.0 + 1e-9), "{value} against {shown}");
    };
    let out = hald(json!({"method": "stepwise"})).unwrap();
    let steps = out["selection"]["steps"].as_array().unwrap();
    let moves: Vec<(Value, Value)> = steps.iter().map(|s| (s["action"].clone(), s["term"].clone())).collect();
    assert_eq!(moves, [(json!("enter"), json!(3)), (json!("enter"), json!(0)), (json!("enter"), json!(1)), (json!("remove"), json!(3))]);
    printed(&steps[2]["p"], 0.052, 3);
    printed(&steps[3]["p"], 0.205, 3);
    for (step, (s, r2)) in steps.iter().zip([(8.96, 67.45), (2.73, 97.25), (2.31, 98.23), (2.41, 97.87)]) {
        printed(&step["s"], s, 2);
        printed(&json!(100.0 * step["rSquared"].as_f64().unwrap()), r2, 2);
    }
    printed(&steps[3]["cp"], 2.68, 2);
    assert_eq!(out["model"], json!([0, 1]));
    assert_eq!(out["selection"]["alphaEnter"], json!(0.15));
    printed(&out["coefficients"][0]["coef"], 52.5773, 4);
    printed(&out["coefficients"][1]["coef"], 1.4683, 4);
    printed(&out["coefficients"][2]["coef"], 0.66225, 5);

    let backward = hald(json!({"method": "backward"})).unwrap();
    assert_eq!(backward["model"], json!([0, 1]));
    assert_eq!(backward["selection"]["alphaRemove"], json!(0.1));
    assert_eq!(backward["selection"]["alphaEnter"], Value::Null);
    printed(&backward["selection"]["steps"][1]["p"], 0.896, 3);
    let forward = hald(json!({"method": "forward"})).unwrap();
    assert_eq!(forward["model"], json!([0, 1, 3]));
    // Nothing enters at α 0.0001: the model is the constant alone.
    let none = hald(json!({"method": "forward", "alphaEnter": 0.0001})).unwrap();
    assert_eq!(none["model"], json!([]));
    assert_eq!(none["rank"], json!(1));
    assert_eq!(none["selection"]["chosen"], Value::Null);
    assert_eq!(none["regression"]["df"], json!(0.0));
}

#[test]
fn refuse_a_selection_it_cannot_make() {
    for (selection, message) in [
        (json!({"method": "sideways"}), "The selection must be"),
        (json!({"method": "stepwise", "alphaEnter": 0.2, "alphaRemove": 0.1}), "at most the alpha to remove"),
        (json!({"method": "forward", "alphaEnter": 0.0}), "above 0 and at most 1"),
        (json!({"method": "backward", "alphaRemove": 1.5}), "above 0 and at most 1"),
    ] {
        let error = hald(selection).unwrap_err();
        assert!(error.contains(message), "{error}");
    }
    // Backward elimination needs an error to test the full model's terms against: an exact plane has none.
    let error = fitted(&json!({"y": [2.0, 4.0, 5.0, 8.0], "continuous": [[1.0, 2.0, 3.0, 4.0], [0.0, 1.0, 1.0, 3.0]], "terms": [[0], [1]],
        "selection": {"method": "backward"}}))
    .unwrap_err();
    assert!(error.contains("Backward elimination needs"), "{error}");
}

#[test]
fn reproduce_the_best_subsets_references() {
    for case in references()["bestSubsets"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let out = run("stat.regression.best-subsets", &case["input"].to_string()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let out: Value = serde_json::from_str(&out).unwrap();
        let scale = case["input"]["y"].as_array().unwrap().iter().fold(0.0f64, |m, v| m.max(v.as_f64().unwrap().abs()));
        agree(&out, &case["output"], name, scale, false);
    }
}

#[test]
fn best_subsets_refuse_what_they_cannot_fit() {
    let refused = |input: Value| run("stat.regression.best-subsets", &input.to_string()).unwrap_err().to_string();
    assert_eq!(refused(json!({"y": [1, 2, 3], "free": [], "best": 2})), "Best subsets needs at least one free predictor.");
    assert_eq!(refused(json!({"y": [1, 2, 3], "free": [[1, 2, 3]], "best": 0})), "Keep at least one model of each size.");
    assert_eq!(
        refused(json!({"y": [1, 2, 3], "free": [[1, 2]], "best": 1})),
        "The response and the predictors must have the same number of values."
    );
    let many: Vec<Vec<f64>> = (0..16).map(|j| (0..20).map(|i| ((i * 7 + j * 3) % 11) as f64).collect()).collect();
    assert_eq!(refused(json!({"y": vec![1.0; 20], "free": many, "best": 1})), "Best subsets takes at most 15 free predictors.");
    assert_eq!(refused(json!({"y": [1, 2], "free": [[1, 2]], "best": 1})), "No subset of the predictors leaves enough rows to fit it.");
}

/// The Learn article's warpage records (content/learn/en/best-subsets.md): the best two models of
/// each size of five molding settings, to the digits the article prints.
#[test]
fn reproduce_the_best_subsets_learn_article() {
    let melt = [216, 221, 235, 214, 209, 234, 218, 214, 233, 233, 232, 229, 229, 226, 225, 234, 236, 236, 238, 225];
    let mold = [45, 60, 65, 40, 45, 75, 45, 45, 80, 65, 55, 60, 65, 50, 45, 70, 65, 60, 75, 60];
    let pressure = [51, 58, 64, 69, 86, 78, 64, 51, 56, 90, 68, 78, 52, 51, 84, 74, 62, 63, 54, 57];
    let time = [2.7, 3.7, 3.4, 3.9, 5.2, 4.0, 4.0, 2.8, 3.5, 4.9, 4.5, 4.8, 2.8, 3.2, 5.6, 5.3, 2.6, 4.1, 3.3, 3.2];
    let cooling = [25, 24, 15, 17, 15, 21, 11, 11, 16, 14, 23, 21, 18, 20, 20, 22, 24, 12, 19, 12];
    let warpage = [1.92, 1.79, 2.01, 2.10, 1.90, 1.41, 2.29, 2.54, 1.84, 1.63, 1.87, 1.71, 2.15, 2.12, 1.77, 1.47, 1.79, 2.35, 1.79, 2.16];
    let output =
        run("stat.regression.best-subsets", &json!({ "y": warpage, "free": [melt, mold, pressure, time, cooling], "best": 2 }).to_string())
            .unwrap();
    let output: Value = serde_json::from_str(&output).unwrap();
    // Size, predictors (melt 0, mold 1, pressure 2, time 3, cooling 4), R², R²(adj), R²(pred), Cp, S.
    type Row = (usize, &'static [usize], f64, f64, f64, f64, f64);
    let printed: [Row; 9] = [
        (1, &[4], 40.1, 36.8, 25.6, 137.1, 0.2285),
        (1, &[2], 30.7, 26.9, 16.3, 161.1, 0.2457),
        (2, &[2, 4], 71.5, 68.2, 61.7, 58.7, 0.1620),
        (2, &[3, 4], 61.5, 57.0, 48.8, 84.3, 0.1884),
        (3, &[1, 2, 4], 92.4, 91.0, 88.6, 7.4, 0.0862),
        (3, &[1, 3, 4], 84.5, 81.5, 76.7, 27.7, 0.1234),
        (4, &[0, 1, 2, 4], 94.5, 93.0, 89.8, 4.1, 0.0759),
        (4, &[1, 2, 3, 4], 92.4, 90.4, 86.2, 9.4, 0.0890),
        (5, &[0, 1, 2, 3, 4], 94.5, 92.6, 88.4, 6.0, 0.0783),
    ];
    let models = output["models"].as_array().unwrap();
    assert_eq!(models.len(), printed.len());
    for (model, (size, vars, r2, adj, pred, cp, s)) in models.iter().zip(printed) {
        assert_eq!(model["size"], json!(size));
        assert_eq!(model["vars"], json!(vars), "{size}");
        let tenth = |key: &str| (model[key].as_f64().unwrap() * 1000.0).round() / 10.0;
        assert_eq!((tenth("rSquared"), tenth("rSquaredAdj"), tenth("rSquaredPred")), (r2, adj, pred), "{vars:?}");
        assert_eq!((model["cp"].as_f64().unwrap() * 10.0).round() / 10.0, cp, "{vars:?}");
        assert_eq!((model["s"].as_f64().unwrap() * 1e4).round() / 1e4, s, "{vars:?}");
    }
}

/// The edges the P6 gate review found: a term that fits exactly enters by selection, a flat
/// response with weights is still flat, and weights past 1e150 are refused.
#[test]
fn handle_exact_lines_flat_weighted_responses_and_extreme_weights() {
    let x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let noise = [0.4, -1.1, 0.9, 0.2, -0.6, 1.3, -0.3, 0.7];
    let line: Vec<f64> = x.iter().map(|x| 3.0 + 2.0 * x).collect();
    for method in ["stepwise", "forward"] {
        let out = fitted(&json!({"y": line, "continuous": [noise, x], "terms": [[0], [1]], "selection": {"method": method}})).unwrap();
        let steps = out["selection"]["steps"].as_array().unwrap();
        assert_eq!(steps[0]["term"], 1, "{method}: the exact line enters first");
        assert_eq!(steps[0]["p"], 0.0, "{method}");
        assert_eq!(steps.len(), 1, "{method}: nothing after it");
    }
    let out = fitted(&json!({"y": vec![0.3; 8], "continuous": [x], "terms": [[0]], "weights": [1.0, 3.0, 0.7, 2.0, 0.1, 5.0, 1.3, 0.9]}))
        .unwrap();
    assert_eq!(out["coefficients"][0]["coef"], 0.3);
    assert_eq!(out["coefficients"][1]["coef"], 0.0);
    assert_eq!(out["s"], 0.0);
    assert!(out["rSquared"].is_null(), "{}", out["rSquared"]);
    let err = fitted(&json!({"y": [1, 3, 2, 5, 4, 6, 8, 7], "continuous": [x], "terms": [[0]], "weights": vec![1e308; 8]})).unwrap_err();
    assert!(err.contains("1e150"), "{err}");
}
