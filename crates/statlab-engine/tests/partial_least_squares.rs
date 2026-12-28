//! Partial least squares against scripts/references/partialLeastSquares.py's values, worked out with
//! mpmath by other algorithms (Krylov subspaces and deflation of the rows), Abdi's (2003) published
//! example, the Learn article's worked example to the digits it prints, and the edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_engine::run;

const PLS: &str = "stat.regression.pls";

fn fit(input: &Value) -> Result<Value, String> {
    let out = run(PLS, &input.to_string()).map_err(|error| error.to_string())?;
    Ok(serde_json::from_str(&out).unwrap())
}

fn cases() -> Vec<Value> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/partial-least-squares.json");
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    file["cases"].as_array().unwrap().clone()
}

fn case(name: &str) -> Value {
    cases().into_iter().find(|case| case["name"] == name).unwrap_or_else(|| panic!("no case {name}"))
}

/// The largest difference between what the engine gives and the reference, as a share of the value
/// or of `unit`, what the value is a difference of.
fn worst(path: &str, got: &Value, expected: &Value, unit: f64, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                let unit = match key.as_str() {
                    // In standard deviations, correlations and shares of the variance.
                    "standardized"
                    | "weights"
                    | "loadings"
                    | "scores"
                    | "responseLoadings"
                    | "standardizedResiduals"
                    | "rSquaredPred"
                    | "average"
                    | "rSquared" => 1.0,
                    // Departures from the fit, against the response's spread or the fit itself.
                    "residuals" | "ssError" | "se" => unit,
                    "fits" | "validated" | "fit" | "lower" | "upper" | "piLower" | "piUpper" => unit,
                    _ => 0.0,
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
    for case in cases() {
        let name = case["name"].as_str().unwrap();
        let out = fit(&case["input"]).unwrap_or_else(|why| panic!("{name}: {why}"));
        for (key, expected) in case["output"].as_object().unwrap() {
            let mut gap = (0.0, String::new());
            let unit = if matches!(key.as_str(), "weights" | "loadings" | "scores" | "responseLoadings") { 1.0 } else { 0.0 };
            worst(key, &out[key.as_str()], expected, unit, &mut gap);
            // Past 10^±40 the engine takes a value as its double rather than as it is written.
            let allowed = if name == "Near 1e140 and 1e-140" { 1e-13 } else { 2e-14 };
            assert!(gap.0 < allowed, "{name}: {:e} {}", gap.0, gap.1);
        }
    }
}

/// H. Abdi, "Partial least squares (PLS) regression", in Encyclopedia of Social Sciences Research
/// Methods, Sage, 2003: the standardized coefficients of his wines with three latent vectors, and
/// the variance each explains of the predictors (70, 28 and 2%) and of the responses (63, 22, 10%).
// −1.4142 is as he prints it.
#[allow(clippy::approx_constant)]
#[test]
fn reproduces_abdis_wines() {
    let out = fit(&case("Abdi's wines")["input"]).unwrap();
    let printed = [[-1.0607, 0.3354, -1.4142, 1.2298], [-0.0745, 0.2593, 0.7454, 0.1650], [0.1250, 0.7510, 0.5000, 0.1186]];
    for (k, own) in printed.iter().enumerate() {
        for (j, value) in own.iter().enumerate() {
            let found = out["responses"][k]["standardized"][j].as_f64().unwrap();
            assert!((found - value).abs() <= 0.5e-4, "{found} against {value}");
        }
    }
    let mut before = (0.0, 0.0);
    for (a, (of_x, of_y)) in [(70.0, 63.0), (28.0, 22.0), (2.0, 10.0)].into_iter().enumerate() {
        let size = &out["sizes"][a];
        let x = 100.0 * size["xVariance"].as_f64().unwrap();
        let y = 100.0 * size["rSquared"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).sum::<f64>() / 3.0;
        assert_eq!(((x - before.0).round(), (y - before.1).round()), (of_x, of_y));
        before = (x, y);
    }
}

/// A run on nothing but its rows' order: neither the units nor the origin of a column changes a fit.
#[test]
fn units_change_nothing_but_the_units() {
    let input = case("The Learn article's batches")["input"].clone();
    let out = fit(&input).unwrap();
    let mut other = input.clone();
    for (j, (by, add)) in [(2.0, 0.0), (0.25, 1024.0), (1.0, -200.0)].into_iter().enumerate() {
        for v in other["continuous"][j].as_array_mut().unwrap() {
            *v = json!(((v.as_f64().unwrap() * 10.0).round() * by + add * 10.0) / 10.0);
        }
        for v in other["predict"]["continuous"][j].as_array_mut().unwrap() {
            *v = json!(((v.as_f64().unwrap() * 10.0).round() * by + add * 10.0) / 10.0);
        }
    }
    let turned = fit(&other).unwrap();
    for (key, unit) in [("sizes", 0.0), ("predictions", 0.0), ("importance", 0.0), ("scores", 1.0)] {
        let mut gap = (0.0, String::new());
        worst(key, &turned[key], &out[key], unit, &mut gap);
        assert!(gap.0 < 1e-13, "{key}: {:e} {}", gap.0, gap.1);
    }
}

/// Rounded as the article prints it.
fn prints(value: &Value, percent: bool, places: i32, printed: f64, label: &str) {
    let value = value.as_f64().unwrap_or(f64::NAN) * if percent { 100.0 } else { 1.0 };
    assert!((value - printed).abs() <= 0.5000001 * 10f64.powi(-places), "{label}: {value} against {printed}");
}

fn numbers(column: &Value) -> Vec<f64> {
    column.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
}

fn correlation(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len() as f64;
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let sum = |f: &dyn Fn(f64, f64) -> f64| a.iter().zip(b).map(|(x, y)| f(x - ma, y - mb)).sum::<f64>();
    sum(&|x, y| x * y) / (sum(&|x, _| x * x) * sum(&|_, y| y * y)).sqrt()
}

/// Every number the Learn article prints of its extruder's 20 batches.
#[test]
fn article_example() {
    let input = case("The Learn article's batches")["input"].clone();
    let out = fit(&input).unwrap();
    assert_eq!(out["chosen"], 2);
    let table = [(92.55, 90.23), (95.23, 93.41), (95.75, 90.83), (96.07, 86.79), (96.15, 87.17), (96.16, 87.52)];
    for (m, (rsq, pred)) in table.into_iter().enumerate() {
        prints(&out["sizes"][m]["rSquared"][0], true, 2, rsq, "R-sq");
        prints(&out["sizes"][m]["rSquaredPred"][0], true, 2, pred, "R-sq(pred)");
    }
    let coefficients = [0.171, 0.176, 0.174, 0.176, 0.158, -0.131, -0.160, -0.162];
    let importance = [1.148, 1.175, 1.161, 1.164, 1.105, 0.547, 0.726, 0.742];
    for j in 0..8 {
        prints(&out["responses"][0]["standardized"][j], false, 3, coefficients[j], "a coefficient");
        prints(&out["importance"][j], false, 3, importance[j], "a VIP");
    }
    let miss = |press: &Value| json!((press.as_f64().unwrap() / 20.0).sqrt());
    prints(&miss(&out["sizes"][1]["press"][0]), false, 3, 0.293, "the typical error");
    let new = &out["predictions"][0]["responses"][0];
    for (key, printed) in [("fit", 11.51), ("piLower", 10.93), ("piUpper", 12.10)] {
        prints(&new[key], false, 2, printed, key);
    }
    // The signals and the melt flow themselves.
    let columns: Vec<Vec<f64>> = input["continuous"].as_array().unwrap().iter().map(|x| numbers(x)[..20].to_vec()).collect();
    let flow = numbers(&input["y"][0]);
    assert_eq!((flow.len(), flow.iter().copied().fold(f64::MAX, f64::min), flow.iter().copied().fold(0.0, f64::max)), (20, 9.66, 13.97));
    prints(&out["responses"][0]["sd"], false, 3, 1.170, "the standard deviation");
    let mut zones = Vec::new();
    for a in 0..5 {
        for b in 0..a {
            zones.push(correlation(&columns[a], &columns[b]));
        }
    }
    prints(&json!(zones.iter().copied().fold(1.0, f64::min)), false, 2, 0.97, "the least alike temperatures");
    prints(&json!(zones.iter().copied().fold(0.0, f64::max)), false, 2, 0.99, "the most alike temperatures");
    prints(&json!(correlation(&columns[6], &columns[7])), false, 2, 0.97, "motor current and melt pressure");
    prints(&json!(correlation(&columns[4], &flow)), false, 2, 0.83, "the die and the flow");
    // Least squares on all eight.
    let terms: Vec<Value> = (0..8).map(|j| json!([j])).collect();
    let ordinary = json!({ "y": flow, "continuous": columns, "categorical": [], "terms": terms });
    let ordinary: Value = serde_json::from_str(&run("stat.regression.fit", &ordinary.to_string()).unwrap()).unwrap();
    prints(&ordinary["rSquared"], true, 1, 96.2, "least squares' R-sq");
    prints(&ordinary["rSquaredPred"], true, 1, 86.3, "least squares' R-sq(pred)");
    prints(&miss(&ordinary["press"]), false, 3, 0.422, "least squares' typical error");
    let own = |key: &str| (1..=8).map(|j| ordinary["coefficients"][j][key].as_f64().unwrap()).collect::<Vec<f64>>();
    assert!(own("p").into_iter().all(|p| p > 0.16));
    prints(&json!(own("vif").into_iter().fold(f64::MAX, f64::min)), false, 0, 21.0, "the smallest VIF");
    prints(&json!(own("vif").into_iter().fold(0.0, f64::max)), false, 0, 224.0, "the largest VIF");
    assert!(own("coef")[4] < 0.0, "the die's coefficient");
}

fn refusal(input: Value) -> String {
    fit(&input).expect_err("refused")
}

#[test]
fn refuses_what_has_no_model() {
    let y = json!([[1.0, 2.0, 4.0, 3.0, 5.0]]);
    let x = json!([[1.0, 2.0, 3.0, 4.0, 5.0], [2.0, 1.0, 4.0, 3.0, 6.0]]);
    let with = |key: &str, value: Value| {
        let mut input = json!({ "y": y, "continuous": x, "validation": { "kind": "one" }, "confidence": 0.95 });
        input[key] = value;
        input
    };
    assert!(fit(&with("rows", json!([1, 2, 3, 4, 5]))).is_ok());
    for (input, why) in [
        (with("y", json!([])), "Choose from 1 to 10 responses."),
        (with("y", json!([[1.0, 2.0]])), "Every column needs a value in each row."),
        (with("y", json!([[2.0, 2.0, 2.0, 2.0, 2.0]])), "A response is the same in every row"),
        (with("y", json!([[1e151, 2.0, 2.0, 2.0, 2.0]])), "too large or too small"),
        (with("continuous", json!([[3.0, 3.0, 3.0, 3.0, 3.0]])), "Every predictor is the same in every row"),
        (with("continuous", json!([])), "Every predictor is the same in every row"),
        (with("components", json!(0)), "Give from 1 to 50 components."),
        (with("validation", json!({ "kind": "runs", "size": 3 })), "at most half of them"),
        (with("validation", json!({ "kind": "groups", "codes": [1, 1, 1, 1, 1] })), "at least 2 groups"),
        (with("validation", json!({ "kind": "groups", "codes": [1, 1, 1, 1, 2] })), ""),
        (with("validation", json!({ "kind": "groups", "codes": [1, 1, 1, 2, 2] })), ""),
        (with("confidence", json!(1.0)), "between 0 and 1"),
    ] {
        if why.is_empty() {
            let out = fit(&input);
            assert!(out.is_ok() || out.unwrap_err().contains("at least 2 rows outside"));
            continue;
        }
        let said = refusal(input);
        assert!(said.contains(why), "{said} for {why}");
    }
    // The response's departures and the predictor's have nothing in common.
    let input = json!({ "y": [[1.0, -1.0, -1.0, 1.0]], "continuous": [[-1.0, -1.0, 1.0, 1.0]], "validation": { "kind": "none" }, "confidence": 0.95 });
    assert!(refusal(input).contains("No predictor moves with the responses"));
}

fn finite(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.values().all(finite),
        Value::Array(items) => items.iter().all(finite),
        Value::Number(number) => number.as_f64().is_some_and(f64::is_finite),
        _ => true,
    }
}

/// Thousands of damaged data sets: each is fitted with every number finite, or refused; none stops.
#[test]
fn survives_damage() {
    let mut random = create_random(20261227);
    let mut fitted = 0;
    for round in 0..3000 {
        let draw = |random: &mut dyn Random| {
            let v = random.next();
            match (random.next() * 40.0) as usize {
                0 => 0.0,
                1 => 1e150 * v,
                2 => 1e-150 * v,
                3 => 1e9,
                4 => -v * 1e6,
                5..=12 => (v * 3.0).floor(),
                _ => (v * 1000.0).round() / 100.0,
            }
        };
        let n = 1 + (random.next() * 12.0) as usize;
        let responses = 1 + (random.next() * 2.5) as usize;
        let p = (random.next() * 6.0) as usize;
        let columns = |count: usize, random: &mut dyn Random| -> Vec<Vec<f64>> {
            (0..count).map(|_| (0..n).map(|_| draw(random)).collect()).collect()
        };
        let y = columns(responses, &mut random);
        let mut x = columns(p, &mut random);
        if p > 1 && random.next() < 0.3 {
            x[1] = x[0].clone();
        }
        let levels = 1 + (random.next() * 3.0) as usize;
        let codes: Vec<usize> = (0..n).map(|_| (random.next() * levels as f64) as usize).collect();
        let kind = match round % 4 {
            0 => json!({ "kind": "none" }),
            1 => json!({ "kind": "one" }),
            2 => json!({ "kind": "runs", "size": (random.next() * 4.0) as usize }),
            _ => json!({ "kind": "groups", "codes": codes }),
        };
        let input = json!({
            "y": y, "continuous": x, "categorical": [{ "levels": (0..levels).map(|k| k.to_string()).collect::<Vec<_>>(), "codes": codes }],
            "validation": kind, "confidence": 0.95,
            "predict": { "continuous": x.iter().map(|_| json!([1.5])).collect::<Vec<_>>(), "categorical": [[0]], "rows": [99] },
        });
        if let Ok(out) = fit(&input) {
            assert!(finite(&out), "{input} gives {out}");
            fitted += 1;
        }
    }
    assert!(fitted > 1200, "{fitted} fitted");
}
