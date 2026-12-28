//! Stat › Regression › Nonlinear regression held to the Learn article's worked example, to
//! scripts/references/nonlinearRegression.py and to what it refuses.

use serde_json::{Value, json};
use statlab_core::curves::CURVES;
use statlab_core::expression::{Jet, Order};
use statlab_core::random::{Random, create_random};
use statlab_engine::run;

fn fit(input: &Value) -> Result<Value, String> {
    run("stat.regression.nonlinear", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|why| why.to_string())
}

fn close(a: &Value, b: f64, tolerance: f64, label: &str) {
    let a = a.as_f64().unwrap_or(f64::NAN);
    assert!((a - b).abs() <= tolerance, "{label}: {a} against {b}");
}

fn cure() -> Value {
    json!({
        "formula": "θ1*(1 - exp(-θ2*x))",
        "predictors": [["Cure time", "x"]],
        "x": [[2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24]],
        "y": [4.4, 8.2, 9.2, 12.7, 13.4, 14.3, 15.1, 15.7, 16.6, 17.5, 17.7, 18.0],
        "parameters": [{ "name": "θ1", "start": 18 }, { "name": "θ2", "start": 0.1 }],
        "algorithm": "gauss-newton",
        "confidence": 0.95,
    })
}

/// Every number the Learn article prints of its cure study.
#[test]
fn article_example() {
    let mut input = cure();
    input["predict"] = json!([[15], [30]]);
    let out = fit(&input).unwrap();
    for (k, estimate, se, wald, profile, places) in
        [(0, 18.579, 0.423, [17.636, 19.523], [17.691, 19.632], 5e-4), (1, 0.12856, 0.00803, [0.11066, 0.14646], [0.11114, 0.14788], 5e-6)]
    {
        let own = &out["parameters"][k];
        close(&own["estimate"], estimate, places, "estimate");
        close(&own["se"], se, places, "se");
        close(&own["waldLower"], wald[0], places, "Wald's lower limit");
        close(&own["waldUpper"], wald[1], places, "Wald's upper limit");
        close(&own["lower"], profile[0], places, "lower limit");
        close(&own["upper"], profile[1], places, "upper limit");
    }
    close(&out["s"], 0.505, 5e-4, "S");
    close(&out["lineS"], 1.485, 5e-4, "the straight line's S");
    close(&out["dfError"], 10.0, 0.0, "degrees of freedom");
    close(&out["tValue"], 2.228, 5e-4, "t");
    close(&out["correlations"][0][1], -0.89, 5e-3, "correlation");
    for (k, (printed_fit, printed_residual)) in [
        (4.21, 0.19),
        (7.47, 0.73),
        (9.99, -0.79),
        (11.94, 0.76),
        (13.44, -0.04),
        (14.61, -0.31),
        (15.51, -0.41),
        (16.20, -0.50),
        (16.74, -0.14),
        (17.16, 0.34),
        (17.48, 0.22),
        (17.73, 0.27),
    ]
    .into_iter()
    .enumerate()
    {
        close(&out["fits"][k], printed_fit, 5.001e-3, "fit");
        close(&out["residuals"][k], printed_residual, 5.001e-3, "residual");
    }
    // The time to 90% of the level, as a parameter of its own.
    input["formula"] = json!("θ1*(1 - exp(-ln(10)*x/t90))");
    input["parameters"] = json!([{ "name": "θ1", "start": 18 }, { "name": "t90", "start": 20 }]);
    let out = fit(&input).unwrap();
    let own = &out["parameters"][1];
    for (key, printed, places) in [("estimate", 17.9, 0.05), ("se", 1.12, 5e-3), ("waldLower", 15.4, 0.05), ("waldUpper", 20.4, 0.05)] {
        close(&own[key], printed, places, key);
    }
}

/// The largest difference between what the engine gives and the reference, each number held to
/// what its own rounding allows: the estimates and intervals to a share of their standard error
/// too (`units`), the fits and residuals to the response's size.
fn worst(path: &str, got: &Value, expected: &Value, unit: f64, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                let own = match key.as_str() {
                    "estimate" | "waldLower" | "waldUpper" | "lower" | "upper" => expected["se"].as_f64().unwrap_or(0.0),
                    "correlations" | "standardized" => 1.0,
                    "fits" | "residuals" | "fit" | "ciLower" | "ciUpper" | "piLower" | "piUpper" => unit,
                    _ => 0.0,
                };
                let inherited =
                    if ["correlations", "standardized", "fits", "residuals"].contains(&key.as_str()) || own > 0.0 { own } else { unit };
                let keep = matches!(value, Value::Number(_)) && own == 0.0;
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, if keep { 0.0 } else { inherited }, out);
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
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/nonlinear-regression.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    for case in file["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        for algorithm in ["gauss-newton", "levenberg-marquardt"] {
            let mut input = case["input"].clone();
            input["algorithm"] = json!(algorithm);
            let out = fit(&input).unwrap_or_else(|why| panic!("{name}: {why}"));
            let s = out["s"].as_f64().unwrap();
            let mut gap = (0.0, String::new());
            worst("", &out, &case["output"], s, &mut gap);
            // Estimates, standard errors, both intervals, correlations, the curve, the lack of fit:
            // all but a few units in the last place.
            assert!(gap.0 < 2e-14, "{name} by {algorithm}: {:e} {}", gap.0, gap.1);
            assert_eq!(out["route"], "start", "{name} by {algorithm}");
        }
    }
}

/// Starting points beside the user's own: a lower sum of squares is told, or taken when a start was
/// left to StatLab.
#[test]
fn tells_of_a_better_start() {
    // A wave whose period, started at half of it, settles on another minimum.
    let x: Vec<f64> = (1..=24).map(f64::from).collect();
    let y: Vec<f64> = x.iter().map(|x| ((70.0 + 4.0 * (2.0 * std::f64::consts::PI * x / 12.0).sin()) * 100.0).round() / 100.0).collect();
    let mut input = json!({
        "formula": "mean + a*sin(2*pi*Hour/period)", "predictors": [["Hour"]], "x": [x], "y": y,
        "parameters": [{ "name": "mean", "start": 70 }, { "name": "a", "start": 1 }, { "name": "period", "start": 7 }],
        "others": [[70, 4, 11.5]], "algorithm": "levenberg-marquardt", "confidence": 0.95,
    });
    let out = fit(&input).unwrap();
    assert!(out["sse"].as_f64().unwrap() > 50.0 && out["route"] == "start");
    close(&out["elsewhere"]["parameters"][2], 12.0, 1e-3, "the other period");
    input["best"] = json!(true);
    let out = fit(&input).unwrap();
    assert!(out["sse"].as_f64().unwrap() < 0.01 && out["route"] == "own" && out["elsewhere"].is_null());
}

#[test]
fn refuses() {
    let changed = |key: &str, value: Value| {
        let mut input = cure();
        input[key] = value;
        fit(&input).unwrap_err()
    };
    let both = |formula: &str, starts: &[(&str, f64)]| {
        let mut input = cure();
        input["formula"] = json!(formula);
        input["parameters"] = starts.iter().map(|(name, start)| json!({ "name": name, "start": start })).collect();
        fit(&input).unwrap_err()
    };
    let y = |v: f64| vec![v; 12];
    for (why, message) in [
        (changed("formula", json!("θ1*(1 - ")), "The curve's formula could not be read."),
        (changed("y", json!([1, 2])), "The response and the predictors must have the same number of values."),
        (changed("parameters", json!([{ "name": "θ1", "start": 1 }])), "Give a starting value for each parameter of the curve's formula."),
        (changed("confidence", json!(1)), "The confidence level must be between 0 and 100 percent."),
        (changed("algorithm", json!("simplex")), "The method must be Gauss-Newton or Levenberg-Marquardt."),
        (changed("predict", json!([[1, 2]])), "A nonlinear regression predicts at most 1000 rows."),
        (changed("y", json!(y(3.0))), "The response is the same in every row: there is no curve to fit."),
        (changed("others", json!([[1]])), "Give a starting value for each parameter of the curve's formula."),
        (
            changed("y", json!([1e200, 2e200, 3e200, 4e200, 5e200, 6e200, 7e200, 8e200, 9e200, 1e201, 2e201, 3e201])),
            "The values are too large or too small to fit a curve to: record them in other units.",
        ),
        (
            changed("parameters", json!([{ "name": "θ1", "start": 18, "lower": 5, "upper": 5 }, { "name": "θ2", "start": 0.1 }])),
            "The limits of θ1 leave it no value: its least must lie below its largest.",
        ),
        (
            changed("parameters", json!([{ "name": "θ1", "start": 18, "locked": true }, { "name": "θ2", "start": 0.1, "locked": true }])),
            "Every parameter is locked: leave at least one free to be fitted.",
        ),
        (
            both("a*b*x + c", &[("a", 1.0), ("b", 1.0), ("c", 0.0)]),
            "The data cannot tell these parameters apart: a, b. Lock one of them, or use a simpler curve.",
        ),
        (
            both("a*ln(x - c)", &[("a", 1.0), ("c", 30.0)]),
            "The curve has no value in at least one row at its starting values: check the formula, or give other starting values.",
        ),
    ] {
        assert_eq!(why, message);
    }
    let mut input = cure();
    (input["x"], input["y"]) = (json!([[2, 4]]), json!([4.4, 8.2]));
    assert_eq!(fit(&input).unwrap_err(), "A curve with 2 parameters to fit needs at least 3 rows.");
}

/// Damaged data and starts of every curve of the catalog: a refusal or a fit no step away from it
/// improves, never a panic, a number missing or a search without end.
#[test]
fn never_panics_and_ends_at_a_minimum() {
    let mut random = create_random(20_261_228);
    let odd = [0.0, -0.0, 1e-300, 1e150, -1e149, f64::MAX, 1e9, -3.0, 0.1 + 0.2, 0.3];
    let mut fitted = 0;
    // 1,200 rounds passed too; these take a tenth of a second each in a test build.
    for round in 0..240 {
        let own = &CURVES[round % CURVES.len()];
        let expression = own.expression();
        let p = expression.parameters.len();
        let truth: Vec<f64> = (0..p).map(|_| (random.next() * 40.0).round() / 10.0 + 0.1).collect();
        let n = (random.next() * 16.0) as usize;
        let x: Vec<f64> = (0..n)
            .map(|i| match round % 4 {
                0 => (random.next() * 5.0).floor(),
                1 if random.next() < 0.1 => odd[(random.next() * odd.len() as f64) as usize],
                _ => 0.5 * (i as f64 + 1.0),
            })
            .collect();
        let mut jet = Jet::new(&expression);
        let mut at = |x: f64, parameters: &[f64]| {
            expression.evaluate(&[x], parameters, Order::Value, &mut jet);
            jet.value()
        };
        let noise = [0.0, 0.01, 0.3, 5.0][round / 7 % 4];
        let y: Vec<f64> = x
            .iter()
            .map(|&x| {
                let value = at(x, &truth) + noise * (random.next() - 0.5);
                if round % 5 == 0 && random.next() < 0.1 {
                    odd[(random.next() * odd.len() as f64) as usize]
                } else if value.is_finite() {
                    value
                } else {
                    1.0
                }
            })
            .collect();
        let parameters: Vec<Value> = expression
            .parameters
            .iter()
            .zip(&truth)
            .map(|(name, &truth)| {
                let start = if round % 11 == 0 { odd[(random.next() * odd.len() as f64) as usize] } else { truth * (0.4 + random.next()) };
                let kept = random.next();
                json!({
                    "name": name, "start": start, "lower": if kept < 0.1 { Some(start - 1.0) } else { None },
                    "upper": if (0.05..0.15).contains(&kept) { Some(start + 0.5) } else { None }, "locked": kept > 0.95,
                })
            })
            .collect();
        let algorithm = ["gauss-newton", "levenberg-marquardt"][round / 3 % 2];
        let input = json!({
            "formula": own.formula, "predictors": [["x"]], "x": [x], "y": y, "parameters": parameters, "algorithm": algorithm,
            "confidence": 0.95, "predict": [[3.3]], "best": round % 2 == 0,
        });
        let began = std::time::Instant::now();
        let out = fit(&input);
        assert!(began.elapsed().as_secs_f64() < 30.0, "{:?} for {input}", began.elapsed());
        let Ok(out) = out else { continue };
        fitted += 1;
        for key in ["sse", "s", "mse", "dfError"] {
            assert!(out[key].is_f64() || out[key].is_u64(), "{key} of {out} for {input}");
        }
        let estimates: Vec<f64> = out["parameters"].as_array().unwrap().iter().map(|own| own["estimate"].as_f64().unwrap()).collect();
        let mut sse = |parameters: &[f64]| x.iter().zip(&y).map(|(&x, &y)| (y - at(x, parameters)).powi(2)).sum::<f64>();
        let (least, scale) = (sse(&estimates), y.iter().map(|y| y * y).sum::<f64>());
        for (k, own) in out["parameters"].as_array().unwrap().iter().enumerate() {
            for step in [-1e-4, 1e-4] {
                let mut near = estimates.clone();
                near[k] += step * near[k].abs().max(1e-6);
                let side = own["atLimit"].as_i64().unwrap();
                if own["locked"] == json!(true) || side as f64 * step > 0.0 {
                    continue;
                }
                let there = sse(&near);
                assert!(there.is_nan() || there >= least * (1.0 - 1e-9) - 1e-20 * scale, "{k} {step}: {there} < {least}\n{input}\n{out}");
            }
        }
    }
    assert!(fitted > 80, "{fitted}");
}
