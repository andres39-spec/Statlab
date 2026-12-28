//! Individual distribution identification and Johnson's transformation (P11), held to
//! scripts/references/distributionId.py and johnson.py (mpmath at 60 digits), to the Learn
//! articles' worked examples, to simulations of the p-values, and to the edges.

use serde_json::{Value, json};
use statlab_core::numpy_random::NumpyRandom;

fn read(name: &str) -> Value {
    let path = format!("{}/../../src/analyses/references/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn run(command: &str, input: &Value) -> Result<Value, String> {
    statlab_engine::run(command, &input.to_string()).map(|text| serde_json::from_str(&text).unwrap()).map_err(|e| e.to_string())
}

fn close(got: &Value, expected: &Value, tolerance: f64, what: &str) {
    match (got.as_f64(), expected.as_f64()) {
        (Some(g), Some(e)) => assert!((g - e).abs() <= tolerance * e.abs(), "{what}: {g} for {e} ({:e})", (g - e).abs() / e.abs()),
        (None, None) => {}
        _ => panic!("{what}: {got} for {expected}"),
    }
}

/// Every fit of every case: parameters, A², p-values, the threshold's test and the percentiles
/// with their intervals.
#[test]
fn agrees_with_the_references() {
    let file = read("distribution-id.json");
    for case in file["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let families: Vec<&String> = case["fits"].as_object().unwrap().keys().collect();
        let input = json!({
            "values": case["values"], "families": families, "percents": case["percents"], "confidence": case["level"],
            "lambdaChoice": case["lambda"],
        });
        let out = run("stat.quality.distribution-id", &input).unwrap();
        assert_eq!(out["fits"].as_array().unwrap().len(), families.len());
        for got in out["fits"].as_array().unwrap() {
            let id = got["id"].as_str().unwrap();
            let expected = &case["fits"][id];
            let what = |part: &str| format!("{name}, {id}: {part}");
            if expected["left"].is_string() {
                assert_eq!(got["left"], expected["left"], "{}", what("left out"));
                continue;
            }
            let digits = 1e-12;
            for (k, e) in expected["parameters"].as_array().unwrap().iter().enumerate() {
                let value = &got["parameters"][k];
                if id == "johnson" && value[0] == json!("location") {
                    // The transformed values' mean is near 0 beside a standard deviation near 1, so
                    // it is held to 12 digits of that spread rather than of itself.
                    let (g, e) = (value[1].as_f64().unwrap(), e.as_f64().unwrap());
                    assert!((g - e).abs() <= digits, "{}: {g} for {e}", what("the transformed mean"));
                    continue;
                }
                close(&value[1], e, digits, &what(&format!("parameter {k}")));
            }
            assert_eq!(
                got["parameters"].as_array().unwrap().len(),
                expected["parameters"].as_array().unwrap().len(),
                "{}",
                what("parameters")
            );
            close(&got["ad"], &expected["ad"], digits, &what("A²"));
            if expected["p"].is_array() {
                // A p-value falls 5 to 10 times as fast as its A² rises, each relative to itself.
                close(&got["p"]["value"], &expected["p"][0], 10.0 * digits, &what("p"));
                assert_eq!(got["p"]["bound"], expected["p"][1], "{}", what("bound"));
            } else {
                assert!(got["p"].is_null(), "{}", what("p"));
            }
            if expected["test"].is_array() {
                close(&got["test"][0], &expected["test"][0], 1e-11, &what("the threshold's statistic"));
                close(&got["test"][1], &expected["test"][1], 1e-11, &what("the threshold's p"));
            } else if id == "gamma3" && case["fits"].get("gamma").is_none() {
                // The reference leaves out a gamma whose shape is past mpmath's series, and with it
                // the test against it.
            } else {
                assert!(got["test"].is_null(), "{}: {}", what("test"), got["test"]);
            }
            assert_eq!(got["held"].as_bool(), Some(expected["held"].as_bool().unwrap_or(false)), "{}", what("held"));
            if expected["curve"].is_string() {
                assert_eq!(got["curve"], expected["curve"], "{}", what("curve"));
            }
            for (i, row) in expected["percentiles"].as_array().unwrap().iter().enumerate() {
                for k in 0..4 {
                    close(&got["percentiles"][i][k], &row[k], digits, &what(&format!("percentile {i}, {k}")));
                }
            }
        }
    }
}

/// Johnson's transformation: what every z gives, the curve kept and its transformed values.
#[test]
fn johnson_agrees_with_the_references() {
    let file = read("johnson.json");
    for case in file["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let out = run("stat.quality.johnson", &json!({ "values": case["values"], "criterion": case["criterion"] })).unwrap();
        let what = |part: &str| format!("{name}: {part}");
        assert_eq!(out["status"], case["status"], "{name}");
        for key in ["mean", "sd", "ad"] {
            close(&out["before"][key], &case["before"][key], 1e-12, &what(key));
        }
        close(&out["before"]["p"]["value"], &case["before"]["p"][0], 1e-12, &what("p before"));
        for (got, expected) in out["points"].as_array().unwrap().iter().zip(case["points"].as_array().unwrap()) {
            assert_eq!(got["curve"], expected[1], "{name} at {}", expected[0]);
            close(&got["z"], &expected[0], 0.0, &what("z"));
            close(&got["ad"], &expected[2], 1e-11, &format!("{name}: A² at {}", expected[0]));
        }
        let (got, expected) = (&out["best"], &case["best"]);
        if expected.is_null() {
            assert!(got.is_null(), "{name}");
            continue;
        }
        assert_eq!(got["curve"], expected["curve"], "{name}");
        for key in ["z", "ratio", "gamma", "eta", "epsilon", "lambda", "mean", "sd", "ad"] {
            close(&got[key], &expected[key], 1e-11, &what(key));
        }
        close(&got["p"]["value"], &expected["p"][0], 1e-11, &what("p"));
        if out["status"] == json!("found") {
            // The reference gives them in order.
            let mut y: Vec<f64> = out["values"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
            y.sort_by(f64::total_cmp);
            for (got, expected) in y.iter().zip(expected["transformed"].as_array().unwrap()) {
                let e = expected.as_f64().unwrap();
                assert!((got - e).abs() <= 1e-11 * e.abs().max(1.0), "{name}: {got} for {e}");
            }
        }
    }
}

/// A uniform in (0, 1).
fn uniform(random: &mut NumpyRandom) -> f64 {
    ((random.next_u64() >> 11) as f64 + 0.5) / 9_007_199_254_740_992.0
}

/// How often good data are rejected at 10%, 5% and 1%, by simulation of `samples` samples of n.
fn rejected(id: &str, n: usize, samples: usize, draw: impl Fn(f64) -> f64, seed: u128) -> [f64; 3] {
    let mut random = NumpyRandom::new(seed);
    let mut counts = [0usize; 3];
    let mut fitted = 0usize;
    for _ in 0..samples {
        let values: Vec<f64> = (0..n).map(|_| draw(uniform(&mut random))).collect();
        let out = run("stat.quality.distribution-id", &json!({ "values": values, "families": [id] })).unwrap();
        let p = &out["fits"][0]["p"];
        let Some(value) = p["value"].as_f64() else { continue };
        fitted += 1;
        for (count, alpha) in counts.iter_mut().zip([0.10, 0.05, 0.01]) {
            if value < alpha || (value == alpha && p["bound"] == json!("<")) {
                *count += 1;
            }
        }
    }
    counts.map(|c| c as f64 / fitted as f64)
}

/// The tables' p-values against simulation at n = 10, 30 and 100, through the engine's own fits.
/// `STATLAB_SIMULATE=20000` runs as many samples of each and prints the shares rejected.
#[test]
fn the_p_values_hold_by_simulation() {
    let samples: usize = std::env::var("STATLAB_SIMULATE").ok().and_then(|v| v.parse().ok()).unwrap_or(1500);
    let quantile = |k: f64| move |u: f64| statlab_core::incomplete::gamma_inc_inv(u, k, false);
    type Draw = Box<dyn Fn(f64) -> f64>;
    let families: Vec<(&str, Draw)> = vec![
        ("normal", Box::new(statlab_core::pymath::normal_inv_cdf)),
        ("exponential", Box::new(|u: f64| -(-u).ln_1p())),
        ("exponential2", Box::new(|u: f64| 5.0 - (-u).ln_1p())),
        ("weibull", Box::new(|u: f64| (-(-u).ln_1p()).powf(0.5))),
        ("largest-extreme", Box::new(|u: f64| -(-u.ln()).ln())),
        ("logistic", Box::new(|u: f64| (u / (1.0 - u)).ln())),
        ("gamma", Box::new(quantile(2.0))),
        ("weibull3", Box::new(|u: f64| 5.0 + (-(-u).ln_1p()).powf(1.0 / 2.5))),
    ];
    for (i, (id, draw)) in families.iter().enumerate() {
        for n in [10usize, 30, 100] {
            // The 3-parameter fits are slower; a check of the smaller sizes is enough every time.
            let samples = if *id == "weibull3" && samples == 1500 { 500 } else { samples };
            let shares = rejected(id, n, samples, draw, 1986 + i as u128);
            println!("{id} n = {n}: {:.4} {:.4} {:.4}", shares[0], shares[1], shares[2]);
            for (share, alpha) in shares.iter().zip([0.10f64, 0.05, 0.01]) {
                // Four standard errors of the simulation, and what the tables themselves are off.
                let noise = 4.0 * (alpha * (1.0 - alpha) / samples as f64).sqrt();
                // The 3-parameter Weibull's table is on the safe side with few values: 4% are rejected
                // at 10% with 10 of them, and 6% with 100.
                let off = if *id == "weibull3" { share - alpha } else { (share - alpha).abs() };
                assert!(off <= noise + 0.012, "{id} at n = {n}: {share} rejected at {alpha}");
            }
        }
    }
}

/// Bore roughness Ra, µm, and the solvent lots' purity, %: the Learn articles' worked examples.
#[allow(clippy::approx_constant)] // 0.318 is a reading, not 1/π
const ROUGHNESS: [f64; 30] = [
    0.114, 0.092, 0.144, 0.191, 0.258, 0.168, 0.127, 0.115, 0.219, 0.318, 0.179, 0.095, 0.107, 0.313, 0.174, 0.077, 0.154, 0.098, 0.123,
    0.13, 0.119, 0.202, 0.156, 0.125, 0.19, 0.227, 0.08, 0.144, 0.106, 0.149,
];
const PURITY: [f64; 30] = [
    99.66, 99.77, 99.99, 99.91, 99.38, 99.8, 99.66, 99.83, 99.39, 99.85, 99.85, 99.99, 99.86, 99.89, 99.42, 100.02, 99.3, 99.95, 99.73,
    99.59, 99.65, 99.65, 99.87, 99.78, 99.98, 99.33, 99.8, 99.59, 99.92, 99.25,
];

/// Every distribution and transformation, as the dialog gives them.
const ALL: [&str; 16] = [
    "normal",
    "lognormal",
    "lognormal3",
    "exponential",
    "exponential2",
    "weibull",
    "weibull3",
    "smallest-extreme",
    "largest-extreme",
    "gamma",
    "gamma3",
    "logistic",
    "loglogistic",
    "loglogistic3",
    "box-cox",
    "johnson",
];

/// The number to the digits the article prints.
fn printed(value: &Value, digits: usize) -> String {
    format!("{:.digits$}", value.as_f64().unwrap())
}

#[test]
fn identifies_the_articles_roughness() {
    let out = run("stat.quality.distribution-id", &json!({ "values": ROUGHNESS, "families": ALL, "percents": [99.865] })).unwrap();
    // Family, parameters as printed, A², p, the threshold's p, the 99.865th percentile.
    type Row<'a> = (&'a str, &'a [(&'a str, usize)], &'a str, &'a str, &'a str, &'a str);
    let rows: [Row; 14] = [
        ("normal", &[("0.15647", 5), ("0.062316", 6)], "0.889", "0.020", "", "0.343"),
        ("lognormal", &[("-1.9238", 4), ("0.37099", 5)], "0.183", "0.902", "", "0.444"),
        ("lognormal3", &[("-2.3998", 4), ("0.57417", 5), ("0.050011", 6)], "0.103", "", "0.247", "0.558"),
        ("exponential", &[("0.15647", 5)], "5.709", "<0.0025", "", "1.034"),
        ("exponential2", &[("0.082207", 6), ("0.074260", 6)], "0.824", "0.134", "0.000", "0.617"),
        ("weibull", &[("2.6792", 4), ("0.17626", 5)], "0.728", "0.051", "", "0.357"),
        ("weibull3", &[("1.2938", 4), ("0.087406", 6), ("0.075426", 6)], "0.152", ">0.5", "0.002", "0.452"),
        ("smallest-extreme", &[("0.19000", 5), ("0.072867", 6)], "1.960", "<0.01", "", "0.328"),
        ("largest-extreme", &[("0.12943", 5), ("0.044003", 6)], "0.227", ">0.25", "", "0.420"),
        ("gamma", &[("7.4214", 4), ("0.021083", 6)], "0.350", ">0.25", "", "0.385"),
        ("gamma3", &[("1.6366", 4), ("0.050735", 6), ("0.073435", 6)], "0.134", "", "0.044", "0.485"),
        ("logistic", &[("0.14891", 5), ("0.033353", 6)], "0.605", "0.076", "", "0.369"),
        ("loglogistic", &[("-1.9393", 4), ("0.21192", 5)], "0.190", ">0.25", "", "0.583"),
        ("loglogistic3", &[("-2.5025", 4), ("0.37410", 5), ("0.058524", 6)], "0.126", "", "0.226", "1.028"),
    ];
    let fit = |id: &str| out["fits"].as_array().unwrap().iter().find(|fit| fit["id"] == json!(id)).unwrap().clone();
    for (id, parameters, ad, p, test, high) in rows {
        let got = fit(id);
        for (k, (text, digits)) in parameters.iter().enumerate() {
            assert_eq!(printed(&got["parameters"][k][1], *digits), *text, "{id}, {}", got["parameters"][k][0]);
        }
        assert_eq!(printed(&got["ad"], 3), ad, "{id}: A²");
        match got["p"]["bound"].as_str() {
            Some(bound) => assert_eq!(format!("{bound}{}", got["p"]["value"]), p, "{id}: p"),
            None if p.is_empty() => assert!(got["p"].is_null(), "{id}: p"),
            None => assert_eq!(printed(&got["p"]["value"], 3), p, "{id}: p"),
        }
        if test.is_empty() {
            assert!(got["test"].is_null(), "{id}: the threshold's test");
        } else {
            assert_eq!(printed(&got["test"][1], 3), test, "{id}: the threshold's p");
        }
        assert_eq!(printed(&got["percentiles"][0][0], 3), high, "{id}: the 99.865th percentile");
    }
    let (power, johnson) = (fit("box-cox"), fit("johnson"));
    assert_eq!(power["parameters"][0], json!(["lambda", -0.5]));
    assert_eq!((printed(&power["ad"], 3).as_str(), printed(&power["p"]["value"], 3).as_str()), ("0.101", "0.995"));
    assert_eq!(printed(&power["percentiles"][0][0], 3), "0.670");
    assert_eq!(johnson["curve"], "SB");
    assert_eq!((printed(&johnson["ad"], 3).as_str(), printed(&johnson["p"]["value"], 3).as_str()), ("0.094", "0.997"));
    assert_eq!(printed(&johnson["percentiles"][0][0], 3), "0.486");
}

#[test]
fn transforms_the_articles_purity() {
    let out = run("stat.quality.johnson", &json!({ "values": PURITY })).unwrap();
    assert_eq!(out["status"], "found");
    let (before, best) = (&out["before"], &out["best"]);
    for (value, digits, text) in [
        (&before["mean"], 3, "99.722"),
        (&before["sd"], 4, "0.2261"),
        (&before["ad"], 3, "0.907"),
        (&before["p"]["value"], 3, "0.018"),
        (&best["z"], 2, "0.36"),
        (&best["ratio"], 3, "0.824"),
        (&best["gamma"], 3, "-1.311"),
        (&best["eta"], 3, "0.913"),
        (&best["epsilon"], 3, "98.515"),
        (&best["lambda"], 3, "1.549"),
        (&best["mean"], 3, "0.048"),
        (&best["sd"], 3, "0.873"),
        (&best["ad"], 3, "0.222"),
        (&best["p"]["value"], 3, "0.811"),
    ] {
        assert_eq!(printed(value, digits), text, "{value}");
    }
    let number = |key: &str| best[key].as_f64().unwrap();
    assert_eq!(format!("{:.3}", number("epsilon") + number("lambda")), "100.064");
    // The lower limit transformed, its index and the share the curve expects below it.
    let limit = number("gamma") + number("eta") * ((99.0 - number("epsilon")) / (number("epsilon") + number("lambda") - 99.0)).ln();
    assert_eq!(format!("{limit:.3}"), "-2.029");
    let z = (number("mean") - limit) / number("sd");
    assert_eq!(format!("{:.2}", z / 3.0), "0.79");
    assert_eq!(format!("{:.0}", 1e6 * statlab_core::scipy::ndtr(-z)), "8704");
    let values: Vec<f64> = out["values"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert_eq!(format!("{:.3} {:.3} {:.3}", values[0], values[1], values[29]), "-0.360 0.014 -1.404");
    // Every z that gives a curve, and how far their p-values and the shares below 99.0 go.
    let curves: Vec<&Value> = out["points"].as_array().unwrap().iter().filter(|p| p["curve"].is_string()).collect();
    assert_eq!(printed(&curves[0]["z"], 2), "0.35");
    assert_eq!(printed(&curves[curves.len() - 1]["z"], 2), "0.70");
    assert!(curves.iter().all(|p| p["curve"] == json!("SB")));
}

#[test]
fn refuses_what_it_cannot_fit_and_says_why() {
    for (command, input, words) in [
        ("distribution-id", json!({ "values": ROUGHNESS, "families": [] }), "at least one distribution"),
        ("distribution-id", json!({ "values": ROUGHNESS, "families": ["cauchy"] }), "from the list"),
        ("distribution-id", json!({ "values": ROUGHNESS, "families": ALL, "percents": [0.0] }), "between 0 and 100"),
        ("distribution-id", json!({ "values": ROUGHNESS, "families": ALL, "percents": vec![50.0; 51] }), "at most 50"),
        ("distribution-id", json!({ "values": ROUGHNESS, "families": ALL, "confidence": 1.0 }), "confidence level"),
        ("distribution-id", json!({ "values": ROUGHNESS, "families": ALL, "criterion": 1.0 }), "between 0 and 1"),
        ("distribution-id", json!({ "values": [1.0, 2.0, 3.0, 4.0, null], "families": ALL }), "at least five values"),
        ("distribution-id", json!({ "values": vec![2.5; 9], "families": ALL }), "do not vary"),
        ("distribution-id", json!({ "values": vec![1.5; 20_001], "families": ALL }), "20000 values"),
        ("johnson", json!({ "values": PURITY, "criterion": 0.0 }), "between 0 and 1"),
        ("johnson", json!({ "values": [1.0, 2.0, null] }), "at least five values"),
        ("johnson", json!({ "values": vec![0.1 + 0.2; 9] }), "do not vary"),
        ("johnson", json!({ "values": vec![1.5; 100_001] }), "100000 values"),
        ("johnson", json!({ "values": [1.0, 2.0, 3.0, 4.0, 5e200, -1.7e308] }), "too large"),
    ] {
        let error = run(&format!("stat.quality.{command}"), &input).unwrap_err();
        assert!(error.contains(words), "{error:?} should name {words:?}");
    }
}

/// Families that data cannot take are left out with a reason, not refused: a 0 or a negative value
/// leaves out those of positive data, and the others keep their fits.
#[test]
fn leaves_out_what_the_data_cannot_take() {
    let values: Vec<f64> = ROUGHNESS.iter().map(|v| v - 0.15).collect();
    let out = run("stat.quality.distribution-id", &json!({ "values": values, "families": ALL })).unwrap();
    for fit in out["fits"].as_array().unwrap() {
        let id = fit["id"].as_str().unwrap();
        let positive = ["lognormal", "exponential", "weibull", "gamma", "loglogistic", "box-cox"].contains(&id);
        assert_eq!(fit["left"].is_string(), positive, "{id}: {}", fit["left"]);
    }
    // A billion off, a gamma is the normal, and its tails would take minutes.
    let values: Vec<f64> = ROUGHNESS.iter().map(|v| v + 1e9).collect();
    let out = run("stat.quality.distribution-id", &json!({ "values": values, "families": ["normal", "gamma", "gamma3"] })).unwrap();
    assert_eq!([&out["fits"][0]["left"], &out["fits"][1]["left"]], [&Value::Null, &json!("like-normal")]);
}

/// Damaged and extreme inputs get fits with finite numbers, or a refusal, soon: never a panic or a
/// NaN (which JSON writes as null).
#[test]
fn survives_damaged_and_extreme_inputs() {
    let mut random = NumpyRandom::new(1980);
    let samples: usize = std::env::var("STATLAB_FUZZ").ok().and_then(|v| v.parse().ok()).unwrap_or(150);
    let (mut answered, mut refused) = (0, 0);
    let mut slowest = (0.0, String::new());
    for k in 0..samples {
        let n = 1 + (uniform(&mut random) * 45.0) as usize;
        let scale = [1.0, 1.0, 1e-150, 1e150, 1e9, 1e-6][k % 6];
        let shift = if scale == 1.0 { [0.0, 10.0, -5.0, 1e9][(uniform(&mut random) * 4.0) as usize] } else { 0.0 };
        let step = [0.0, 0.5, 5.0][(uniform(&mut random) * 3.0) as usize];
        let values: Vec<Option<f64>> = (0..n)
            .map(|_| {
                let u = uniform(&mut random);
                let mut v = match k % 7 {
                    0 => u,
                    1 => -(1.0 - u).ln(),
                    2 => (u / (1.0 - u)).ln(),
                    3 => (5.0 * u).floor(),
                    4 => [1.0, 1e6][usize::from(u > 0.95)],
                    5 => (24.0 * (u - 0.5)).exp(),
                    _ => (std::f64::consts::PI * (u - 0.5)).tan(),
                };
                if step > 0.0 {
                    v = (v / step).round() * step;
                }
                (uniform(&mut random) > 0.05).then_some(v * scale + shift)
            })
            .collect();
        for command in ["distribution-id", "johnson"] {
            let input = if command == "johnson" { json!({ "values": values }) } else { json!({ "values": values, "families": ALL }) };
            let start = std::time::Instant::now();
            match run(&format!("stat.quality.{command}"), &input) {
                Ok(out) => {
                    answered += 1;
                    for fit in out["fits"].as_array().into_iter().flatten().filter(|fit| fit["left"].is_null()) {
                        let what = format!("{}, {input}", fit["id"]);
                        assert!(fit["ad"].is_number(), "A² of {what}");
                        assert!(fit["parameters"].as_array().unwrap().iter().all(|p| p[1].is_number()), "the parameters of {what}");
                        assert!(fit["p"].is_null() || (0.0..=1.0).contains(&fit["p"]["value"].as_f64().unwrap()), "p of {what}");
                    }
                    if command == "johnson" {
                        let status = out["status"].as_str().unwrap();
                        assert!(["found", "not-needed", "none"].contains(&status), "{input}");
                        if status == "found" {
                            let some = out["values"].as_array().unwrap().iter().filter(|v| v.is_number()).count();
                            assert_eq!(some, values.iter().flatten().count(), "{input}");
                        }
                    }
                }
                Err(error) => {
                    refused += 1;
                    assert!(!error.is_empty(), "{input}");
                }
            }
            let seconds = start.elapsed().as_secs_f64();
            if seconds > slowest.0 {
                slowest = (seconds, format!("{command} {input}"));
            }
        }
    }
    println!("{answered} answered, {refused} refused; the slowest took {:.2} s: {}", slowest.0, slowest.1);
    assert!(answered > samples / 2 && refused > 0, "{answered} answered, {refused} refused");
}

/// The most values each command takes, analyzed; how long is printed (seconds in a release build).
#[test]
fn takes_the_most_values() {
    let mut random = NumpyRandom::new(20_000);
    for (command, n) in [("distribution-id", 20_000), ("johnson", 100_000)] {
        let values: Vec<f64> = (0..n).map(|_| 5.0 + 3.0 * (-uniform(&mut random).ln()).powf(1.0 / 1.7)).collect();
        let start = std::time::Instant::now();
        let input = if command == "johnson" { json!({ "values": values }) } else { json!({ "values": values, "families": ALL }) };
        let out = run(&format!("stat.quality.{command}"), &input).unwrap();
        println!("{command}, {n} values: {:.1} s, {} KB", start.elapsed().as_secs_f64(), out.to_string().len() / 1000);
        assert_eq!(out["n"], json!(n));
    }
}
