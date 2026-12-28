//! Accelerated life testing, regression with life data and probit analysis (P11) against the
//! reference values of scripts/references/acceleratedLife.py, lifeRegression.py and
//! probitAnalysis.py (mpmath to 50 and 60 digits, with the fits their authors print checked
//! there), the Learn articles' worked examples, binary logistic regression where the model is the
//! same, what each command refuses, and thousands of damaged inputs.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_engine::run;

fn references(name: &str) -> Value {
    let path = format!("{}/../../src/analyses/references/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn fitted(command: &str, input: &Value) -> Result<Value, String> {
    run(command, &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

const ACCELERATED: &str = "stat.reliability.accelerated-life";
const REGRESSION: &str = "stat.reliability.life-regression";
const PROBIT: &str = "stat.reliability.probit";

/// Every number the reference gives, to 2e-12 of itself, but where the doubles themselves hold no
/// more: a likelihood-ratio chi-square is twice the difference of two log-likelihoods, so it is
/// known to a few units in the last place of the larger (1e-15·|ln L|), and its p-value moves with
/// it; a tail probability e⁻ʰ known through h moves by h's own rounding, |ln p| times as much; and a
/// residual is a difference, known to the last place of what it is taken from (the logarithm of a
/// time or stress near 1e150, 345, to 6e-14, a few times that once it is over σ).
fn agree(rust: &Value, reference: &Value, path: &str, ln_l: f64) {
    match (rust, reference) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            let tail = if b > 0.0 && b < 1e-2 { -b.ln() } else { 1.0 };
            let ratio = [".relation", ".shapes", ".stressTest", ".lackOfFit", ".regression", ".lr", ".slopes", ".groupTest", ".deviance"]
                .iter()
                .any(|name| path.contains(name));
            let floor = if ratio {
                1e-15 * ln_l.abs().max(1.0)
            } else if path.contains("esidual") {
                5e-13
            } else {
                0.0
            };
            assert!((a - b).abs() <= 2e-12 * tail * b.abs() + floor, "{path}: Rust {a}, reference {b}");
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: length");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                agree(a, b, &format!("{path}[{i}]"), ln_l);
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            for (key, b) in b {
                let a = a.get(key).unwrap_or_else(|| panic!("{path}.{key}: missing"));
                agree(a, b, &format!("{path}.{key}"), ln_l);
            }
        }
        _ => assert_eq!(rust, reference, "{path}"),
    }
}

fn reproduce(command: &str, name: &str) {
    for case in references(name)["cases"].as_array().unwrap() {
        let at = case["name"].as_str().unwrap();
        let out = fitted(command, &case["input"]).unwrap_or_else(|e| panic!("{at}: {e}"));
        agree(&out, &case["expected"], at, case["expected"]["logLikelihood"].as_f64().unwrap());
    }
}

#[test]
fn reproduce_the_accelerated_life_references() {
    reproduce(ACCELERATED, "accelerated-life");
}

#[test]
fn reproduce_the_life_regression_references() {
    reproduce(REGRESSION, "life-regression");
}

#[test]
fn reproduce_the_probit_references() {
    reproduce(PROBIT, "probit-analysis");
}

fn printed(value: &Value, shown: f64, places: i32) {
    let value = value.as_f64().unwrap();
    let scale = 10f64.powi(places);
    assert!(((value * scale).round() - shown * scale).abs() < 0.5, "{value} is not {shown} to {places} places");
}

/// The article's capacitors: ten at each temperature, stopped at 3,000 h.
fn capacitors() -> Value {
    let cells: [(f64, &[f64], usize); 3] = [
        (85.0, &[1140.0, 1460.0, 1920.0, 2510.0, 2800.0], 5),
        (105.0, &[730.0, 1260.0, 2030.0, 2290.0, 2670.0, 2690.0, 2810.0], 3),
        (125.0, &[150.0, 610.0, 630.0, 650.0, 700.0, 830.0, 860.0, 1050.0, 1450.0, 1930.0], 0),
    ];
    let (mut start, mut end, mut celsius) = (Vec::new(), Vec::new(), Vec::new());
    for (t, failures, running) in cells {
        for &hours in failures {
            start.push(json!(hours));
            end.push(json!(hours));
            celsius.push(t);
        }
        for _ in 0..running {
            start.push(json!(3000.0));
            end.push(Value::Null);
            celsius.push(t);
        }
    }
    json!({
        "family": "weibull", "start": start, "end": end, "stresses": [{"relation": "arrhenius", "values": celsius, "design": [55.0]}],
        "percents": [10.0, 63.2], "times": [10000.0],
    })
}

#[test]
fn reproduce_the_learn_article_on_accelerated_tests() {
    let out = fitted(ACCELERATED, &capacitors()).unwrap();
    printed(&out["spread"]["estimate"], 1.97, 2);
    let energy = &out["coefficients"][1];
    printed(&energy["estimate"], 0.444, 3);
    printed(&energy["lower"], 0.236, 3);
    printed(&energy["upper"], 0.653, 3);
    let design = &out["design"][0];
    printed(&design["parameters"][1]["estimate"], 18240.0, -1);
    printed(&design["percentiles"][0]["estimate"], 5820.0, -1);
    printed(&design["percentiles"][0]["lower"], 2050.0, -1);
    printed(&design["percentiles"][0]["upper"], 16500.0, -2);
    printed(&out["factors"][2]["estimate"], 15.8, 1);
    printed(&out["factors"][1]["estimate"], 8.0, 1);
    for (k, b10) in [1559.0, 728.0, 367.0].into_iter().enumerate() {
        printed(&out["tested"][k]["percentiles"][0]["estimate"], b10, 0);
    }
    // The three temperatures do not quite fall on one line.
    printed(&out["relation"]["chi"], 4.61, 2);
    printed(&out["relation"]["p"], 0.032, 3);
    printed(&out["shapes"]["p"], 0.71, 2);
}

/// The article's hoses by supplier and pressure, stopped at 400 thousand cycles.
fn hoses() -> Value {
    let cells: [(usize, f64, &[f64], usize); 4] = [
        (0, 21.0, &[54.0, 195.0, 228.0, 293.0, 354.0], 0),
        (0, 28.0, &[38.0, 52.0, 95.0, 113.0, 139.0], 0),
        (1, 21.0, &[210.0], 4),
        (1, 28.0, &[71.0, 150.0, 162.0, 169.0, 298.0], 0),
    ];
    let (mut start, mut end, mut pressure, mut supplier) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (s, mpa, failures, running) in cells {
        for k in 0..failures.len() + running {
            let failed = failures.get(k);
            start.push(json!(failed.copied().unwrap_or(400.0)));
            end.push(failed.map_or(Value::Null, |t| json!(t)));
            pressure.push(mpa);
            supplier.push(s);
        }
    }
    json!({
        "family": "weibull", "start": start, "end": end, "continuous": [pressure], "categorical": [{"levels": ["A", "B"], "codes": supplier}],
        "terms": [[1], [0]], "percents": [10.0], "times": [100.0],
        "predict": {"continuous": [[21, 24, 28, 21, 24, 28]], "categorical": [[0, 0, 0, 1, 1, 1]], "rows": [21, 22, 23, 24, 25, 26]},
    })
}

#[test]
fn reproduce_the_learn_article_on_regression_with_life_data() {
    let out = fitted(REGRESSION, &hoses()).unwrap();
    let c = &out["coefficients"];
    for (k, [estimate, se, z]) in [[8.757, 0.772, 11.34], [0.773, 0.214, 3.61]].into_iter().enumerate() {
        printed(&c[k]["estimate"], estimate, 3);
        printed(&c[k]["se"], se, 3);
        printed(&c[k]["z"], z, 2);
    }
    printed(&c[2]["estimate"], -0.1506, 4);
    printed(&c[2]["se"], 0.0308, 4);
    printed(&c[2]["z"], -4.89, 2);
    printed(&out["sigma"], 0.400, 3);
    printed(&out["spread"]["estimate"], 2.50, 2);
    printed(&out["spread"]["lower"], 1.68, 2);
    printed(&out["spread"]["upper"], 3.72, 2);
    printed(&out["ratios"][0]["ratio"], 0.860, 3);
    printed(&out["ratios"][1]["ratio"], 2.17, 2);
    printed(&out["ratios"][1]["lower"], 1.42, 2);
    printed(&out["ratios"][1]["upper"], 3.29, 2);
    for (k, b10) in [109.2, 69.5, 38.1, 236.5, 150.5, 82.4].into_iter().enumerate() {
        printed(&out["predictions"][k]["percentiles"][0]["estimate"], b10, 1);
    }
}

fn panels() -> Value {
    json!({
        "family": "normal", "stress": [0.6, 0.8, 1.0, 1.2, 1.4, 1.6], "events": [0, 2, 3, 9, 11, 14], "trials": [15, 15, 15, 15, 15, 15],
        "natural": 0.0, "percents": [1.0, 5.0, 10.0, 50.0], "stresses": [0.8],
    })
}

#[test]
fn reproduce_the_learn_article_on_probit_analysis() {
    let out = fitted(PROBIT, &panels()).unwrap();
    let g = &out["groups"][0];
    printed(&g["location"]["estimate"], 1.184, 3);
    printed(&g["location"]["se"], 0.047, 3);
    printed(&out["spread"]["estimate"], 0.283, 3);
    printed(&out["spread"]["se"], 0.049, 3);
    printed(&out["coefficients"][0]["estimate"], -4.185, 3);
    printed(&out["coefficients"][1]["estimate"], 3.535, 3);
    for (k, (chance, expected)) in
        [(0.020, 0.29), (0.087, 1.31), (0.258, 3.87), (0.523, 7.84), (0.778, 11.67), (0.929, 13.94)].into_iter().enumerate()
    {
        printed(&out["rows"][k]["chance"], chance, 3);
        printed(&out["rows"][k]["expected"], expected, 2);
    }
    printed(&out["pearson"]["chi"], 1.49, 2);
    printed(&out["pearson"]["p"], 0.83, 2);
    // Fieller's intervals, wider below than above.
    for (k, [at, low, high]) in
        [[0.526, 0.178, 0.706], [0.718, 0.463, 0.857], [0.821, 0.613, 0.940], [1.184, 1.088, 1.285]].into_iter().enumerate()
    {
        printed(&g["percentiles"][k]["estimate"], at, 3);
        printed(&g["percentiles"][k]["lower"], low, 3);
        printed(&g["percentiles"][k]["upper"], high, 3);
    }
}

/// With no natural response the normal, logistic and smallest extreme value distributions are the
/// normit, logit and gompit links of binary logistic regression.
#[test]
fn agree_with_binary_logistic_regression() {
    let mut random = create_random(1101);
    let mut same = 0;
    for _ in 0..60 {
        let stresses: Vec<f64> = (0..6).map(|k| f64::from(k) * 1.5 + (random.next() * 100.0).round() / 100.0).collect();
        let trials: Vec<f64> = stresses.iter().map(|_| (8.0 + random.next() * 40.0).floor()).collect();
        let events: Vec<f64> = stresses
            .iter()
            .zip(&trials)
            .map(|(s, n)| (0..*n as usize).filter(|_| random.next() < 1.0 / (1.0 + (2.0 - 0.45 * s).exp())).count() as f64)
            .collect();
        for (family, link) in [("normal", "normit"), ("logistic", "logit"), ("smallest-extreme", "gompit")] {
            let glm = json!({"y": events, "trials": trials, "continuous": [stresses], "terms": [[0]], "link": link});
            let probit = json!({"family": family, "stress": stresses, "events": events, "trials": trials, "natural": 0.0});
            let Ok(glm) = fitted("stat.regression.binary-logistic", &glm) else { continue };
            if glm["coefficients"][1]["coef"].as_f64().unwrap() <= 0.0 {
                assert!(fitted(PROBIT, &probit).unwrap_err().contains("do not give way more often"));
                continue;
            }
            let probit = fitted(PROBIT, &probit).unwrap();
            for k in 0..2 {
                for (a, b) in [("estimate", "coef"), ("se", "se"), ("z", "z")] {
                    let (a, b) = (probit["coefficients"][k][a].as_f64().unwrap(), glm["coefficients"][k][b].as_f64().unwrap());
                    assert!((a - b).abs() <= 1e-10 * b.abs(), "{family}: {a}, {b}");
                }
            }
            let (a, b) = (probit["deviance"]["chi"].as_f64().unwrap(), glm["goodness"]["deviance"]["chi"].as_f64().unwrap());
            assert!((a - b).abs() <= 1e-10 * b.max(1.0), "{family}: {a}, {b}");
            same += 1;
        }
    }
    assert!(same > 150, "{same}");
}

fn changed(base: &Value, changes: Value) -> Value {
    let mut input = base.clone();
    for (key, value) in changes.as_object().unwrap() {
        input[key] = value.clone();
    }
    input
}

fn refused(command: &str, input: &Value, message: &str) {
    match fitted(command, input) {
        Ok(out) => panic!("not refused ({message}): {out}"),
        Err(error) => assert!(error.contains(message), "{error} (not {message})"),
    }
}

#[test]
fn refuse_what_cannot_be_fitted() {
    let base = capacitors();
    let stress = |relation: &str, values: &Value| json!({"stresses": [{"relation": relation, "values": values, "design": [55.0]}]});
    let celsius = base["stresses"][0]["values"].clone();
    let twice =
        json!({"stresses": [{"relation": "arrhenius", "values": celsius}, {"relation": "power", "values": celsius}], "interaction": true});
    let doubled: Vec<f64> = celsius.as_array().unwrap().iter().map(|v| 2.0 * v.as_f64().unwrap()).collect();
    for (changes, message) in [
        (json!({"family": "gamma"}), "The distribution must be"),
        (json!({"stresses": []}), "one or two stresses"),
        (stress("eyring", &celsius), "relation must be"),
        (stress("power", &json!([85.0])), "a value in every row"),
        (stress("arrhenius", &json!(vec![-300.0; 30])), "above -273.15"),
        (stress("power", &json!(vec![0.0; 30])), "must be above 0"),
        (stress("linear", &json!(vec![85.0; 30])), "all tested at the same stress"),
        (stress("linear", &json!((0..30).map(f64::from).collect::<Vec<_>>())), "NONE"),
        (json!({"stresses": [{"relation": "linear", "values": celsius}, {"relation": "linear", "values": doubled}]}), "changed together"),
        (twice, "interaction"),
        (json!({"end": vec![Value::Null; 30]}), "No unit failed"),
        (json!({"start": vec![-5.0; 30], "end": vec![-5.0; 30]}), "times above 0"),
        (json!({"end": [1.0]}), "Each row needs a start"),
        (json!({"weights": vec![-1.0; 30]}), "Each frequency"),
        (json!({"given": 0.0}), "above 0"),
        (json!({"percents": [100.0]}), "between 0 and 100"),
        (json!({"times": [-1.0]}), "above 0 for a distribution"),
        (json!({"level": 1.0}), "confidence level"),
    ] {
        if message == "NONE" {
            // Every unit at a temperature of its own is a regression, and fits.
            fitted(ACCELERATED, &changed(&base, changes)).unwrap();
        } else {
            refused(ACCELERATED, &changed(&base, changes), message);
        }
    }
    let base = hoses();
    for (changes, message) in [
        (json!({"continuous": [vec![3.0; 20]], "terms": [[0]]}), "None of the terms"),
        (json!({"continuous": [[1.0]]}), "same number of values"),
        (json!({"rows": [1]}), "Each row needs"),
        (json!({"end": vec![Value::Null; 20]}), "No unit failed"),
        // One level never fails: its lives run off to infinity.
        (
            json!({"start": [1.0, 2.0, 3.0, 4.0, 5.0, 6.0], "end": [1.0, 2.0, 3.0, null, null, null], "continuous": [], "terms": [[0]], "predict": null,
                "categorical": [{"levels": ["A", "B"], "codes": [0, 0, 0, 1, 1, 1]}]}),
            "no estimate fits best",
        ),
        (json!({"level": 0.0}), "confidence level"),
    ] {
        refused(REGRESSION, &changed(&base, changes), message);
    }
    let base = panels();
    for (changes, message) in [
        (json!({"family": "exponential"}), "Probit analysis takes"),
        (json!({"events": [0, 0, 0, 0, 0, 0]}), "or none did"),
        (json!({"events": [15, 15, 15, 15, 15, 15]}), "Every unit gave way"),
        (json!({"events": [0, 0, 0, 15, 15, 15]}), "gave way above it"),
        (json!({"events": [0, 0, 3, 15, 15, 15]}), "gave way above it"),
        (json!({"events": [14, 11, 9, 3, 2, 0]}), "do not give way more often"),
        // A few that give way anyway, and then every one: as likely as can be with no curve at all.
        (json!({"events": [2, 1, 1, 15, 15, 15], "natural": null}), "A sudden step"),
        (json!({"events": [2, 1, 1, 15, 15, 15], "natural": 0.1}), "A sudden step"),
        (json!({"events": [0, 0, 0, 15, 15, 15], "natural": null}), "Every unit held below"),
        (json!({"events": [14, 11, 9, 3, 2, 0], "natural": null}), "do not give way more often"),
        (json!({"events": [0.5, 2, 3, 9, 11, 14]}), "whole numbers"),
        (json!({"events": [16, 2, 3, 9, 11, 14]}), "whole numbers"),
        (json!({"stress": [1, 1, 1, 1, 1, 1]}), "same stress"),
        (json!({"family": "weibull", "stress": [-1, 0.8, 1.0, 1.2, 1.4, 1.6]}), "not below 0"),
        (json!({"family": "weibull", "stress": [0, 0.8, 1.0, 1.2, 1.4, 1.6], "events": [1, 2, 3, 9, 11, 14]}), "no stress at all"),
        (json!({"natural": 1.0}), "natural response"),
        (json!({"groups": [0, 0, 0, 1, 1, 1], "count": 2, "events": [0, 0, 0, 9, 11, 14]}), "In one of the groups"),
        (json!({"stress": [1]}), "Each row needs a stress"),
    ] {
        refused(PROBIT, &changed(&base, changes), message);
    }
}

/// Fieller's interval has no end when the slope could be 0, and the estimates still come.
#[test]
fn leave_an_interval_open_when_the_slope_could_be_zero() {
    let out = fitted(
        PROBIT,
        &json!({"family": "normal", "stress": [1, 2, 3, 4], "events": [1, 2, 1, 3], "trials": [5, 5, 5, 5], "natural": 0.0, "percents": [50.0]}),
    )
    .unwrap();
    assert!(out["g"].as_f64().unwrap() > 1.0);
    let half = &out["groups"][0]["percentiles"][0];
    assert!(half["estimate"].is_number() && half["lower"].is_null() && half["upper"].is_null(), "{half}");
}

/// Large tests answer within seconds.
#[test]
fn large_tests_answer_quickly() {
    let mut random = create_random(7);
    let n = 20_000;
    let celsius: Vec<f64> = (0..n).map(|i| [60.0, 75.0, 90.0, 105.0][i % 4]).collect();
    let life: Vec<f64> = celsius.iter().map(|t| (8000.0 * (-0.03 * t).exp() * (-random.next().ln()).powf(0.5)).max(1e-3)).collect();
    let end: Vec<Option<f64>> = life.iter().map(|&t| (t < 1500.0).then_some(t)).collect();
    let start: Vec<f64> = life.iter().map(|t| t.min(1500.0)).collect();
    let began = std::time::Instant::now();
    let out = fitted(
        ACCELERATED,
        &json!({"family": "weibull", "start": start, "end": end, "stresses": [{"relation": "arrhenius", "values": celsius, "design": [40.0]}], "percents": [10.0]}),
    )
    .unwrap();
    assert!((out["spread"]["estimate"].as_f64().unwrap() - 2.0).abs() < 0.05);
    let batch: Vec<usize> = (0..n).map(|i| i % 7).collect();
    fitted(
        REGRESSION,
        &json!({"family": "lognormal", "start": start, "end": end, "continuous": [celsius, life.iter().map(|_| random.next()).collect::<Vec<_>>()],
            "categorical": [{"levels": ["a", "b", "c", "d", "e", "f", "g"], "codes": batch}], "terms": [[0], [1], [2], [0, 1], [0, 0]]}),
    )
    .unwrap();
    let gave: Vec<f64> = life.iter().map(|&t| f64::from(u8::from(t < 700.0))).collect();
    fitted(PROBIT, &json!({"family": "weibull", "stress": celsius, "events": gave, "trials": vec![1.0; n], "natural": null})).unwrap();
    // Every unit at a stress of its own, a tenth of them giving way whatever it is: the search for
    // that share pools neighbours first, and then climbs on every unit.
    let stress: Vec<f64> = (0..5_000).map(|_| 10.0 * random.next()).collect();
    let gave: Vec<f64> = stress.iter().map(|x| f64::from(u8::from(random.next() < 0.1 + 0.9 / (1.0 + (-1.5 * (x - 5.0)).exp())))).collect();
    let out = fitted(PROBIT, &json!({"family": "logistic", "stress": stress, "events": gave, "trials": vec![1.0; 5_000], "natural": null}))
        .unwrap();
    assert!((out["natural"]["estimate"].as_f64().unwrap() - 0.1).abs() < 0.03, "{}", out["natural"]);
    assert!(began.elapsed().as_secs() < 60, "{:?}", began.elapsed());
}

/// A place in the input, changed at random: a number to another, a missing value or a word; a list
/// cut, doubled or emptied; a field taken away.
fn damage(value: &mut Value, random: &mut dyn FnMut() -> f64) {
    let pick = |n: usize, random: &mut dyn FnMut() -> f64| ((random() * n as f64) as usize).min(n - 1);
    match value {
        Value::Object(fields) if !fields.is_empty() => {
            let key = fields.keys().nth(pick(fields.len(), random)).unwrap().clone();
            if random() < 0.04 {
                fields.remove(&key);
            } else {
                damage(&mut fields[&key], random);
            }
        }
        Value::Array(items) if !items.is_empty() && random() < 0.93 => {
            let k = pick(items.len(), random);
            damage(&mut items[k], random);
        }
        Value::Array(items) => match pick(5, random) {
            0 => items.clear(),
            1 => items.truncate(items.len() / 2),
            2 => items.extend(items.clone()),
            3 => {
                if let Some(first) = items.first().cloned() {
                    items.iter_mut().for_each(|item| *item = first.clone());
                }
            }
            _ => items.reverse(),
        },
        _ => {
            const NUMBERS: [f64; 17] =
                [0.0, -1.0, 1.0, 0.5, 2.0, 1e-320, 1e-300, 1e-150, 1e-9, 3000.0, 1e9, 1e15, 1e150, 1e300, 1.7e308, -1e300, 9.0];
            const WORDS: [&str; 9] =
                ["weibull", "normal", "lognormal", "logistic", "loglogistic", "exponential", "largest-extreme", "power", "inverse"];
            let whole = value.as_u64().is_some();
            *value = if random() < 0.06 {
                [Value::Null, json!("weibull"), json!([])][pick(3, random)].clone()
            } else if value.is_string() {
                json!(WORDS[pick(9, random)])
            } else if value.is_boolean() {
                json!(!value.as_bool().unwrap())
            } else if whole {
                json!(pick(4, random))
            } else {
                match (pick(4, random), value.as_f64()) {
                    (0, Some(v)) => json!(v * (1.0 + 1e-15)),
                    (1, Some(v)) => json!((v * 1e3).min(1.7e308)),
                    (2, Some(v)) => json!((v / 2.0).round()),
                    _ => json!(NUMBERS[pick(NUMBERS.len(), random)]),
                }
            };
        }
    }
}

/// Damaged inputs are fitted or refused: no panic, no run without end, no estimate left empty by a
/// fit that ran off.
#[test]
fn damaged_inputs_are_fitted_or_refused() {
    let rounds: usize = std::env::var("STATLAB_FUZZ").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
    let mut random = create_random(20_261_227);
    let (mut fits, mut refusals) = (0, 0);
    for (command, name) in [(ACCELERATED, "accelerated-life"), (REGRESSION, "life-regression"), (PROBIT, "probit-analysis")] {
        let cases = references(name);
        let cases = cases["cases"].as_array().unwrap();
        for round in 0..rounds {
            let mut input = cases[round % cases.len()]["input"].clone();
            let mut next = || random.next();
            for _ in 0..1 + round % 3 {
                damage(&mut input, &mut next);
            }
            let began = std::time::Instant::now();
            match fitted(command, &input) {
                Ok(out) => {
                    fits += 1;
                    assert!(out["logLikelihood"].is_number() && out["sigma"].is_number(), "{input}\n{out}");
                }
                Err(error) => {
                    refusals += 1;
                    assert!(!error.is_empty());
                    if std::env::var("STATLAB_FUZZ").is_ok() {
                        println!("{name}: {}", error.chars().take(70).collect::<String>());
                        if error.contains("settle") {
                            println!("  !! {input}");
                        }
                    }
                }
            }
            assert!(began.elapsed().as_secs() < 20, "{:?}: {input}", began.elapsed());
        }
    }
    assert!(fits > rounds / 3 && refusals > rounds / 4, "{fits} fits, {refusals} refusals");
}
