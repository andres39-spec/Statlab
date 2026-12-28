//! Cox regression (P11), held to scripts/references/coxRegression.py (mpmath at 40 digits, each
//! partial likelihood summed from its definition): Therneau's hand-worked data sets, Freireich's
//! leukemia remissions, the Learn article's pumps, seeded random data and the edges.

use serde_json::{Value, json};
use statlab_engine::cox::{CoxInput, cox_regression};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/cox-regression.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

fn run(input: &Value) -> Result<Value, String> {
    let input: CoxInput = serde_json::from_value(input.clone()).unwrap();
    cox_regression(&input).map(|out| serde_json::to_value(out).unwrap()).map_err(|e| e.to_string())
}

fn numbers(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
}

struct Worst(f64, String);

impl Worst {
    /// A value against the reference's, relative to the larger of it and `floor`.
    fn hold(&mut self, what: &str, got: &Value, want: &Value, floor: f64) {
        let gap = match (got.as_f64(), want.as_f64()) {
            (Some(got), Some(want)) => (got - want).abs() / want.abs().max(floor).max(1e-300),
            (None, None) => 0.0,
            _ => f64::INFINITY,
        };
        if gap > self.0 {
            *self = Worst(gap, format!("{what}: {got} against {want}"));
        }
    }
}

#[test]
fn matches_the_reference_cases() {
    let cases = cases();
    assert!(cases.len() >= 29);
    for case in &cases {
        let name = case["name"].as_str().unwrap();
        let want = &case["expected"];
        let input = &case["input"];
        let got = run(input).unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut worst = Worst(0.0, String::new());
        let kept: Vec<usize> = want["kept"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
        assert_eq!(got["rank"], json!(kept.len()), "{name}");
        let se = numbers(&want["se"]);
        for (a, &j) in kept.iter().enumerate() {
            let coefficient = &got["coefficients"][j];
            // A coefficient is known to its standard error's size.
            worst.hold("coef", &coefficient["coef"], &want["coefficients"][a], se[a]);
            worst.hold("se", &coefficient["se"], &want["se"][a], 0.0);
            worst.hold("p", &coefficient["p"], &want["p"][a], 1e-3);
        }
        for coefficient in got["coefficients"].as_array().unwrap().iter().enumerate().filter(|(j, _)| !kept.contains(j)) {
            assert_eq!(coefficient.1["aliased"], json!(true), "{name}");
        }
        // A difference of log-likelihoods keeps the digits of the terms it adds.
        let ln_l = want["nullLogLikelihood"].as_f64().unwrap().abs().max(1.0);
        worst.hold("ln L", &got["logLikelihood"], &want["logLikelihood"], 1.0);
        worst.hold("ln L0", &got["nullLogLikelihood"], &want["nullLogLikelihood"], 1.0);
        worst.hold("R²", &got["rSquared"], &want["rSquared"], 0.01 * ln_l);
        for key in ["aic", "aicc", "bic"] {
            worst.hold(key, &got[key], &want[key], 1.0);
        }
        let robust = !input["clusters"].is_null();
        worst.hold("Wald", &got["regression"]["wald"]["chi"], &want["wald"], 1e-2);
        if robust {
            assert!(got["regression"]["lr"]["chi"].is_null());
            worst.hold("robust score", &got["regression"]["score"]["chi"], &want["robustScore"], 1e-2);
        } else {
            worst.hold("LR", &got["regression"]["lr"]["chi"], &want["lr"], 0.1 * ln_l);
            worst.hold("LR's p", &got["regression"]["lr"]["p"], &want["lrP"], 1e-3);
            worst.hold("score", &got["regression"]["score"]["chi"], &want["score"], 1e-2);
        }
        for (t, term) in want["terms"].as_array().unwrap().iter().enumerate() {
            if term.is_null() {
                assert_eq!(got["terms"][t]["wald"]["df"], json!(0));
                continue;
            }
            worst.hold("a term's Wald", &got["terms"][t]["wald"]["chi"], &term["wald"], 1e-2);
            if !robust {
                worst.hold("a term's LR", &got["terms"][t]["lr"]["chi"], &term["lr"], 0.1 * ln_l);
                worst.hold("a term's score", &got["terms"][t]["score"]["chi"], &term["score"], 1e-2);
            }
        }
        let pairs = numbers(&want["concordance"]);
        for (key, pairs) in ["concordant", "discordant", "tied"].iter().zip(pairs) {
            assert_eq!(got["concordance"][key].as_f64(), Some(pairs), "{name}: {key}");
        }
        for (i, (m, d)) in numbers(&want["martingale"]).into_iter().zip(numbers(&want["deviance"])).enumerate() {
            worst.hold("martingale", &got["martingale"][i], &json!(m), 1.0);
            worst.hold("deviance", &got["deviance"][i], &json!(d), 1e-2);
        }
        for (transform, test) in want["proportional"].as_object().unwrap() {
            let mut input = input.clone();
            input["transform"] = json!(transform);
            let got = run(&input).unwrap();
            for (a, &j) in kept.iter().enumerate() {
                worst.hold(&format!("{transform}: a slope"), &got["proportional"]["each"][j]["chi"], &test["each"][a], 1e-3);
            }
            worst.hold(&format!("{transform}: the slopes"), &got["proportional"]["global"]["chi"], &test["global"], 1e-3);
        }
        // The survival at every event time, in as many runs as it takes.
        for (stratum, steps) in want["curves"].as_object().unwrap() {
            for part in steps.as_array().unwrap().chunks(50) {
                let mut input = input.clone();
                input["times"] = part.iter().map(|s| s["time"].clone()).collect();
                let got = run(&input).unwrap();
                let lines: Vec<&Value> = got["survival"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|l| l["stratum"].as_u64().is_none_or(|own| own.to_string() == *stratum))
                    .collect();
                assert_eq!(lines.len(), part.len(), "{name}");
                for (line, step) in lines.iter().zip(part) {
                    assert_eq!(line["atRisk"], step["atRisk"], "{name}");
                    for key in ["hazard", "survival", "lower", "upper"] {
                        worst.hold(key, &line[key], &step[key], 1e-6);
                    }
                }
            }
        }
        for (i, new) in want["predictions"].as_array().unwrap().iter().enumerate() {
            for key in ["ratio", "lower", "upper"] {
                worst.hold(key, &got["predictions"][i][key], &new[key], 0.0);
            }
        }
        println!("{name}: {:.1e} {}", worst.0, worst.1);
        assert!(worst.0 < 1e-11, "{name}: {}", worst.1);
    }
}

#[test]
fn refuses_exactly_the_data_without_a_maximum() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/cox-regression.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    let small = file["small"].as_array().unwrap();
    assert!(small.len() >= 600);
    let mut refused = 0;
    for case in small {
        let (input, runs_off) = (&case[0], case[1].as_bool().unwrap());
        let got = run(input);
        match &got {
            Err(e) => {
                assert!(e.contains("runs off to infinity"), "{e}: {input}");
                assert!(runs_off, "refused with a maximum: {input}");
                refused += 1;
            }
            Ok(_) => assert!(!runs_off, "fitted without one: {input}"),
        }
    }
    assert!((150..450).contains(&refused));
}

/// A direction the exact method's rounding blurred: the only runaway step moves one level of a
/// factor alone, held to a slack of 1e-9 by the others.
#[test]
fn refuses_a_runaway_that_rounding_blurs() {
    let input = json!({
        "time": [15, 3, 12, 9, 21, 3, 3, 3, 12, 3, 3, 3],
        "event": [0, 0, 1, 1, 0, 1, 0, 1, 1, 0, 0, 1],
        "continuous": [[0.0, -0.127, 1.7, -0.641, -0.9, 0.0, -0.685, 1.0, -0.7, 1.1, 1.4, 0.183]],
        "categorical": [
            {"levels": ["0", "1"], "codes": [1, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1]},
            {"levels": ["0", "1", "2", "3"], "codes": [3, 2, 3, 1, 1, 3, 3, 0, 1, 0, 2, 1]},
            {"levels": ["0", "1", "2"], "codes": [0, 2, 0, 2, 1, 1, 1, 1, 1, 2, 2, 2]},
        ],
        "terms": [[0], [1], [2], [3]],
        "ties": "exact",
    });
    assert!(run(&input).unwrap_err().contains("runs off to infinity"));
}

/// The Learn article's pumps, clean service first: days, whether the seal failed, vibration.
fn pumps(ties: &str, terms: Value) -> Value {
    json!({
        "time": [110, 222, 119, 730, 41, 632, 170, 134, 730, 521, 368, 170, 7, 140, 5, 159, 438, 17, 24, 730],
        "event": [1, 1, 1, 0, 1, 0, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0],
        "continuous": [[4.1, 4.2, 3.8, 1.6, 1.7, 2.5, 4.1, 4.4, 3.1, 3.9, 2.5, 4.0, 4.0, 1.7, 4.4, 2.5, 2.0, 3.1, 3.4, 1.6]],
        "categorical": [{"levels": ["Clean", "Slurry"], "codes": [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]}],
        "terms": terms,
        "ties": ties,
    })
}

/// Every number the Learn article prints, as it prints it.
#[test]
fn the_articles_pumps_to_every_digit_it_prints() {
    let shown = |v: &Value, digits: usize| format!("{:.digits$}", v.as_f64().unwrap());
    let row = |got: &Value, j: usize| {
        let (c, r) = (&got["coefficients"][j], &got["ratios"][j]);
        [
            shown(&c["coef"], 3),
            shown(&c["se"], 3),
            shown(&c["z"], 2),
            shown(&c["p"], 3),
            shown(&r["ratio"], 2),
            shown(&r["lower"], 2),
            shown(&r["upper"], if j == 1 { 1 } else { 2 }),
        ]
    };
    let got = run(&pumps("efron", json!([[0], [1]]))).unwrap();
    assert_eq!(row(&got, 1), ["1.490", "0.605", "2.47", "0.014", "4.44", "1.36", "14.5"]);
    assert_eq!(row(&got, 0), ["0.880", "0.338", "2.60", "0.009", "2.41", "1.24", "4.67"]);
    let lr = &got["regression"]["lr"];
    assert_eq!((shown(&lr["chi"], 2), lr["df"].as_u64(), shown(&lr["p"], 3)), ("9.39".to_owned(), Some(2), "0.009".to_owned()));
    assert_eq!(shown(&got["proportional"]["global"]["p"], 2), "0.99");
    let breslow = run(&pumps("breslow", json!([[0], [1]]))).unwrap();
    assert_eq!(row(&breslow, 1)[4..], ["4.28", "1.31", "13.9"]);
    assert_eq!(row(&breslow, 0)[4..], ["2.35", "1.22", "4.54"]);
    assert_eq!(shown(&breslow["regression"]["lr"]["chi"], 2), "9.03");
    // The service alone.
    let mut alone = pumps("efron", json!([[0]]));
    alone["continuous"] = json!([]);
    let alone = run(&alone).unwrap();
    assert_eq!((shown(&alone["ratios"][0]["ratio"], 2), shown(&alone["coefficients"][0]["p"], 2)), ("2.04".to_owned(), "0.18".to_owned()));
}

#[test]
fn refuses_what_it_cannot_compare() {
    let refused = |change: &dyn Fn(&mut Value), says: &str| {
        let mut input = pumps("efron", json!([[0], [1]]));
        change(&mut input);
        let error = run(&input).unwrap_err();
        assert!(error.contains(says), "{error}");
    };
    refused(&|i| i["event"] = json!(vec![0; 20]), "No unit failed");
    refused(
        &|i| {
            i["terms"] = json!([[0]]);
            i["continuous"] = json!([vec![3.0; 20]]);
        },
        "None of the terms can be estimated",
    );
    // Every failure at the highest vibration of those still running.
    refused(
        &|i| i["continuous"] = json!([i["time"].as_array().unwrap().iter().map(|t| -t.as_f64().unwrap()).collect::<Vec<_>>()]),
        "runs off to infinity",
    );
}

/// The times a billion off, or in other units, order the failures the same: the same fit.
#[test]
fn only_the_order_of_the_times_matters() {
    let plain = run(&pumps("efron", json!([[0], [1]]))).unwrap();
    for (shift, scale) in [(1e9, 1.0), (0.0, 2f64.powi(500)), (0.0, 2f64.powi(-500))] {
        let mut input = pumps("efron", json!([[0], [1]]));
        for time in input["time"].as_array_mut().unwrap() {
            *time = json!(time.as_f64().unwrap() * scale + shift);
        }
        let got = run(&input).unwrap();
        for key in ["coefficients", "ratios", "regression", "terms", "martingale"] {
            assert_eq!(got[key], plain[key], "{key} at {shift} and {scale}");
        }
    }
}
