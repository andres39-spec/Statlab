//! The mixed effects model (Stat › ANOVA › Mixed effects model) against
//! scripts/references/mixedModel.py (mpmath at 40 digits on dense matrices, from the definitions),
//! the analysis of variance's estimators and exact F tests where the data are balanced, and
//! Pinheiro and Bates's published fits.

use serde_json::{Value, json};
use statlab_engine::run;

fn mixed(input: &Value) -> Result<Value, String> {
    run("stat.anova.mixed", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

/// Every number of the reference against the engine's: within 1e-13 of itself, or of `scale`, the
/// size of the response, for values in its units (a residual, a bound, a difference), which cancel.
fn compare(at: &str, ours: &Value, theirs: &Value, scale: f64, worst: &mut Vec<(f64, String)>) {
    match theirs {
        Value::Object(fields) => {
            for (key, value) in fields {
                compare(&format!("{at}.{key}"), &ours[key], value, scale, worst);
            }
        }
        Value::Array(items) => {
            assert_eq!(ours.as_array().map(Vec::len), Some(items.len()), "{at}: {ours} against {theirs}");
            for (i, value) in items.iter().enumerate() {
                compare(&format!("{at}[{i}]"), &ours[i], value, scale, worst);
            }
        }
        Value::Number(number) => {
            let b = number.as_f64().unwrap();
            let a = ours.as_f64().unwrap_or_else(|| panic!("{at}: {ours} against {b}"));
            let floor = if at.contains("rSquared") {
                1.0
            } else if ["residual", "lower", "upper", "Lower", "Upper", "diff", "effect"].iter().any(|key| at.contains(key)) {
                scale
            } else {
                0.0
            };
            if (a - b).abs() > 1e-13 * b.abs() && (a - b).abs() > 2e-15 * floor {
                worst.push(((a - b).abs() / b.abs(), format!("{at}: {a:e} against {b:e}")));
            }
        }
        _ => assert_eq!(ours, theirs, "{at}"),
    }
}

#[test]
fn every_reference_case() {
    let path = std::env::var("MIXED_REFERENCE")
        .unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/mixed-model.json").to_owned());
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut worst = Vec::new();
    for case in file["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let out = mixed(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut expected = case["expected"].clone();
        expected.as_object_mut().unwrap().remove("information");
        for effect in expected["effects"].as_array_mut().unwrap() {
            effect.as_object_mut().unwrap().remove("level");
        }
        let values = case["input"]["y"].as_array().unwrap();
        let scale = values.iter().filter_map(Value::as_f64).fold(0.0f64, |m, v| m.max(v.abs()));
        compare(name, &out, &expected, scale, &mut worst);
    }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    assert!(
        worst.is_empty(),
        "{} off:\n{}",
        worst.len(),
        worst.iter().take(40).map(|w| format!("{:.1e} {}", w.0, w.1)).collect::<Vec<_>>().join("\n")
    );
}

/// A study of two crossed factors, the second random, read twice: a base for the refusals and the fuzz.
fn small() -> Value {
    let y = [10.1, 10.4, 12.2, 12.0, 9.1, 9.6, 11.9, 11.5, 10.9, 10.6, 13.1, 13.4];
    let mut input = model(&y, json!([factor(2, cycle(12, 2, 2), false), factor(3, cycle(12, 4, 3), true)]), json!([[0], [1], [0, 1]]));
    input["names"] = json!(["A", "B", "A × B"]);
    input
}

#[test]
fn refusals() {
    let refused = |change: &dyn Fn(&mut Value), words: &str| {
        let mut input = small();
        change(&mut input);
        let message = mixed(&input).unwrap_err();
        assert!(message.contains(words), "{message} against {words}");
    };
    assert!(mixed(&small()).is_ok());
    refused(&|v| v["y"] = json!([1.0, 2.0]), "at least 3 rows");
    refused(&|v| v["method"] = json!("least"), "REML or ML");
    refused(&|v| v["test"] = json!("t"), "Satterthwaite");
    refused(&|v| v["level"] = json!(1.0), "above 0 and below 1");
    refused(&|v| v["factors"][0]["codes"] = json!([0, 1]), "a value in every row");
    refused(&|v| v["factors"][0]["codes"][3] = json!(7), "a value in every row");
    refused(&|v| v["factors"][0]["nested"] = json!([0]), "nested in itself");
    refused(
        &|v| {
            v["factors"][0]["nested"] = json!([1]);
            v["factors"][1]["nested"] = json!([0]);
        },
        "nested in itself",
    );
    refused(&|v| v["terms"] = json!(vec![[1]; 61]), "at most 60 terms");
    refused(&|v| v["terms"] = json!([[1, 0]]), "1 to 4 different predictors");
    refused(&|v| v["terms"] = json!([[]]), "1 to 4 different predictors");
    refused(&|v| v["terms"] = json!([[0]]), "at least one random factor");
    refused(&|v| v["terms"] = json!([[1], [1], [1], [1], [1], [1], [1], [1], [1]]), "at most 8 random terms");
    refused(&|v| v["terms"] = json!([[0], [1], [1]]), "can't be told from the other random terms'");
    refused(
        &|v| {
            v["continuous"] = json!([(0..12).map(f64::from).collect::<Vec<_>>()]);
            v["terms"] = json!([[0, 2]]);
        },
        "cross a covariate with a random factor",
    );
    // One reading of each combination: the interaction is the error.
    refused(
        &|v| {
            v["y"] = json!([10.1, 12.2, 9.1, 11.9, 10.9, 13.1]);
            v["factors"][0]["codes"] = json!([0, 1, 0, 1, 0, 1]);
            v["factors"][1]["codes"] = json!([0, 0, 1, 1, 2, 2]);
        },
        "Each level of the random term A × B has a single row",
    );
    // As many fixed coefficients as rows.
    refused(
        &|v| {
            v["y"] = json!([1.0, 3.0, 4.0]);
            v["factors"][0] = factor(3, vec![0, 1, 2], false);
            v["factors"][1]["codes"] = json!([0, 0, 1]);
            v["terms"] = json!([[0], [1]]);
        },
        "nothing to estimate the variances from",
    );
    // A random factor inside a fixed one: supplier fixed, and the same split again as a random factor.
    refused(&|v| v["factors"][1]["codes"] = v["factors"][0]["codes"].clone(), "already explained by the fixed terms");
    // Every row its cell's mean exactly.
    refused(&|v| v["y"] = json!([1.0, 1.0, 2.0, 2.0, 1.5, 1.5, 4.0, 4.0, 3.0, 3.0, 7.0, 7.0]), "fits every row exactly");
    refused(&|v| v["predict"] = json!({"continuous": [], "factors": [[null, 0]], "rows": [13]}), "Each row to predict");
    let levels = 601;
    let y: Vec<f64> = (0..2 * levels).map(|i| (i * 7919 % 1000) as f64).collect();
    let message = mixed(&model(&y, json!([factor(levels, cycle(2 * levels, 2, levels), true)]), json!([[0]]))).unwrap_err();
    assert!(message.contains("601 levels in all"), "{message}");
    let y: Vec<f64> = (0..604).map(|i| (i * 7919 % 1000) as f64).collect();
    let wide = json!([factor(202, cycle(604, 1, 202), false), factor(2, cycle(604, 302, 2), true)]);
    let message = mixed(&model(&y, wide, json!([[0], [1]]))).unwrap_err();
    assert!(message.contains("more than 200 coefficients"), "{message}");
}

/// The Learn article's worked example: two cure temperatures on five resin batches, two coupons each,
/// every number it prints.
#[test]
fn the_learn_articles_example() {
    let strength = [26.3, 26.7, 28.7, 29.4, 19.6, 20.2, 22.4, 22.4, 24.4, 24.6, 26.6, 25.7, 23.7, 23.2, 24.5, 25.1, 25.7, 25.9, 24.8, 24.6];
    let factors = json!([factor(2, cycle(20, 2, 2), false), factor(5, cycle(20, 4, 5), true)]);
    let input = model(&strength, factors, json!([[0], [1], [0, 1]]));
    let printed = |value: &Value, text: &str| {
        let places = text.split_once('.').map_or(0, |(_, after)| after.len());
        let value = value.as_f64().unwrap();
        assert_eq!(format!("{value:.places$}").trim_start_matches('-'), text.trim_start_matches('-'), "{value}");
        assert_eq!(value < 0.0, text.starts_with('-'), "{value}");
    };
    let out = mixed(&input).unwrap();
    for (term, variance, share) in
        [(&out["random"][0], "5.217", "81.7"), (&out["random"][1], "1.042", "16.3"), (&out["error"], "0.128", "2.0")]
    {
        // 0.1275 is a double a little above it, so it rounds up as on paper.
        printed(&json!((term["variance"].as_f64().unwrap() * 1e12).round() / 1e12 + 1e-13), variance);
        printed(&json!(term["share"].as_f64().unwrap() * 100.0), share);
    }
    printed(&out["s"], "0.357");
    printed(&json!(out["random"][0]["variance"].as_f64().unwrap().sqrt()), "2.284");
    printed(&json!(out["random"][1]["variance"].as_f64().unwrap().sqrt()), "1.021");
    printed(&out["tests"][0]["f"], "4.37");
    printed(&out["tests"][0]["p"], "0.105");
    close(&out["tests"][0]["denDf"], 4.0, 1e-12, "the denominator");
    let pair = &out["comparisons"][0]["pairs"][0];
    printed(&pair["diff"], "1.39");
    printed(&pair["lower"], "-0.46");
    printed(&pair["upper"], "3.24");
    // The Z tests and the interval of the batches' variance.
    printed(&out["random"][0]["p"], "0.102");
    printed(&out["random"][1]["p"], "0.091");
    printed(&out["random"][0]["lower"], "1.12");
    printed(&out["random"][0]["upper"], "24.3");
    let mut input = input;
    input["method"] = json!("ml");
    printed(&mixed(&input).unwrap()["random"][0]["variance"], "4.17");
}

/// Several thousand damaged studies: each is fitted or refused, never a crash or a number that is
/// not one.
#[test]
fn damaged_inputs() {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = move |n: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) % n
    };
    let (mut fitted, mut refused) = (0, 0);
    for _ in 0..3000 {
        let n = 3 + next(16) as usize;
        let size = [1.0, 1e-150, 1e150, 1e9, 1e-300, 1e300][next(6) as usize];
        let kind = next(5);
        let y: Vec<f64> = (0..n)
            .map(|_| match kind {
                0 => 5.0,
                1 => next(3) as f64 * size,
                2 => size + next(5) as f64,
                _ => (next(2000) as f64 / 100.0 - 10.0) * size,
            })
            .collect();
        let factors: Vec<Value> = (0..1 + next(3))
            .map(|f| {
                let levels = 1 + next(5) as usize;
                let mut each = factor(levels, (0..n).map(|_| next(levels as u64) as usize).collect(), next(2) == 0);
                if f > 0 && next(3) == 0 {
                    each["nested"] = json!([next(f)]);
                }
                each
            })
            .collect();
        let c = next(2) as usize;
        let mut terms: Vec<Vec<usize>> = Vec::new();
        for bits in 1..1u32 << (c + factors.len()) {
            if next(3) > 0 {
                terms.push((0..c + factors.len()).filter(|f| bits >> f & 1 == 1).collect());
            }
        }
        let mut input = model(&y, json!(factors), json!(terms));
        input["continuous"] = json!((0..c).map(|_| (0..n).map(|_| next(9) as f64 * size).collect::<Vec<_>>()).collect::<Vec<_>>());
        input["method"] = json!(["reml", "ml"][next(2) as usize]);
        input["test"] = json!(["kenwardRoger", "satterthwaite"][next(2) as usize]);
        input["predict"] = json!({
            "continuous": vec![vec![1.0 * size]; c],
            "factors": factors.iter().map(|f| if f["random"] == json!(true) { json!([null]) } else { json!([0]) }).collect::<Vec<_>>(),
            "rows": [n + 1],
        });
        match mixed(&input) {
            Ok(out) => {
                fitted += 1;
                for term in out["random"].as_array().unwrap() {
                    assert!(term["variance"].as_f64().is_none_or(|v| v >= 0.0), "{input}");
                    assert!(term["p"].as_f64().is_none_or(|p| (0.0..=1.0).contains(&p)), "{input}");
                }
                for test in out["tests"].as_array().unwrap() {
                    assert!(test["p"].as_f64().is_none_or(|p| (0.0..=1.0).contains(&p)), "{input}");
                    assert!(test["f"].as_f64().is_none_or(|f| f >= 0.0), "{input}");
                }
            }
            Err(message) => {
                refused += 1;
                assert!(!message.is_empty());
            }
        }
    }
    assert!(fitted > 300 && refused > 300, "{fitted} fitted, {refused} refused");
}

/// Codes 0, 1, …, each `run` times, over and over up to n.
fn cycle(n: usize, run: usize, levels: usize) -> Vec<usize> {
    (0..n).map(|i| i / run % levels).collect()
}

fn factor(levels: usize, codes: Vec<usize>, random: bool) -> Value {
    json!({"levels": (1..=levels).map(|i| i.to_string()).collect::<Vec<_>>(), "codes": codes, "random": random})
}

fn model(y: &[f64], factors: Value, terms: Value) -> Value {
    json!({"y": y, "factors": factors, "terms": terms, "method": "reml", "test": "kenwardRoger", "level": 0.95, "means": true, "comparisons": true})
}

fn close(a: &Value, b: f64, relative: f64, what: &str) {
    let a = a.as_f64().unwrap_or_else(|| panic!("{what}: {a}"));
    assert!((a - b).abs() <= relative * b.abs(), "{what}: {a} against {b}");
}

/// The fits MixedModels.jl's tests hold (test/pls.jl, by maximum likelihood): the dyestuff yields, the
/// pastes with casks nested in batches, and the penicillin plates crossed with samples.
#[test]
fn published_maximum_likelihood_fits() {
    let dyestuff = [
        1545, 1440, 1440, 1520, 1580, 1540, 1555, 1490, 1560, 1495, 1595, 1550, 1605, 1510, 1560, 1445, 1440, 1595, 1465, 1545, 1595, 1630,
        1515, 1635, 1625, 1520, 1455, 1450, 1480, 1445,
    ]
    .map(f64::from);
    let mut input = model(&dyestuff, json!([factor(6, cycle(30, 5, 6), true)]), json!([[0]]));
    input["method"] = json!("ml");
    let out = mixed(&input).unwrap();
    close(&out["minusTwoLogL"], 327.32705988112673, 1e-12, "dyestuff −2 ln L");
    close(&out["s"], 49.5101004, 1e-6, "dyestuff σ");
    close(&out["coefficients"][0]["coef"], 1527.5, 1e-14, "dyestuff mean");

    let pastes = [
        62.8, 62.6, 60.1, 62.3, 62.7, 63.1, 60.0, 61.4, 57.5, 56.9, 61.1, 58.9, 58.7, 57.5, 63.9, 63.1, 65.4, 63.7, 57.1, 56.4, 56.9, 58.6,
        64.7, 64.5, 55.1, 55.1, 54.7, 54.2, 58.8, 57.5, 63.4, 64.9, 59.3, 58.1, 60.5, 60.0, 62.5, 62.6, 61.0, 58.7, 56.9, 57.7, 59.2, 59.4,
        65.2, 66.0, 64.8, 64.1, 54.8, 54.8, 64.0, 64.0, 57.7, 56.8, 58.3, 59.3, 59.2, 59.2, 58.9, 56.6,
    ];
    let mut casks = factor(3, cycle(60, 2, 3), true);
    casks["nested"] = json!([0]);
    let mut input = model(&pastes, json!([factor(10, cycle(60, 6, 10), true), casks]), json!([[0], [1]]));
    input["method"] = json!("ml");
    let out = mixed(&input).unwrap();
    close(&out["minusTwoLogL"], 247.9944658624955, 1e-12, "pastes −2 ln L");
    close(&out["coefficients"][0]["coef"], 60.0533333, 1e-9, "pastes mean");
    close(&out["s"], 0.8234074, 1e-6, "pastes σ");
    close(&json!(out["random"][1]["variance"].as_f64().unwrap().sqrt()), 2.904078, 1e-6, "pastes casks");
    close(&json!(out["random"][0]["variance"].as_f64().unwrap().sqrt()), 1.0950608, 1e-5, "pastes batches");

    let penicillin = [
        27, 23, 26, 23, 23, 21, 27, 23, 26, 23, 23, 21, 25, 21, 25, 24, 24, 20, 26, 23, 25, 23, 23, 20, 25, 22, 26, 22, 23, 20, 24, 22, 25,
        23, 22, 19, 24, 20, 23, 21, 22, 19, 26, 22, 26, 24, 24, 21, 24, 21, 24, 22, 22, 20, 24, 21, 24, 23, 22, 19, 26, 23, 26, 24, 24, 21,
        25, 22, 26, 24, 24, 20, 26, 24, 26, 24, 25, 22, 26, 23, 26, 23, 23, 20, 26, 23, 25, 24, 24, 22, 25, 22, 25, 23, 23, 20, 25, 21, 24,
        23, 23, 20, 25, 22, 24, 23, 23, 19, 24, 21, 23, 21, 21, 19, 26, 23, 26, 24, 24, 21, 25, 21, 24, 22, 22, 18, 25, 22, 25, 22, 22, 20,
        24, 21, 24, 22, 24, 19, 24, 21, 24, 22, 21, 18,
    ]
    .map(f64::from);
    let mut input = model(&penicillin, json!([factor(24, cycle(144, 6, 24), true), factor(6, cycle(144, 1, 6), true)]), json!([[0], [1]]));
    input["method"] = json!("ml");
    let out = mixed(&input).unwrap();
    // Their optimizer stops 1.5e-9 above the minimum.
    close(&out["minusTwoLogL"], 332.1883486700085, 1e-11, "penicillin −2 ln L");
    close(&out["coefficients"][0]["coef"], 22.9722222, 1e-9, "penicillin mean");
    close(&json!(out["random"][0]["variance"].as_f64().unwrap().sqrt()), 0.845572, 1e-5, "penicillin plates");
    close(&json!(out["random"][1]["variance"].as_f64().unwrap().sqrt()), 1.7706665, 2e-5, "penicillin samples");
    close(&out["s"], 0.5499319, 1e-6, "penicillin σ");
}

/// Montgomery's gauge study (Design and Analysis of Experiments, 8th ed., Example 13.1): 20 parts by 3
/// operators, twice. The interaction's estimate from the mean squares is negative, so its component is
/// 0 and the rest are the reduced model's, as the book prints them.
#[test]
fn a_gauge_study_with_an_interaction_at_zero() {
    let readings = [
        21, 20, 20, 20, 19, 21, 24, 23, 24, 24, 23, 24, 20, 21, 19, 21, 20, 22, 27, 27, 28, 26, 27, 28, 19, 18, 19, 18, 18, 21, 23, 21, 24,
        21, 23, 22, 22, 21, 22, 24, 22, 20, 19, 17, 18, 20, 19, 18, 24, 23, 25, 23, 24, 24, 25, 23, 26, 25, 24, 25, 21, 20, 20, 20, 21, 20,
        18, 19, 17, 19, 18, 19, 23, 25, 25, 25, 25, 25, 24, 24, 23, 25, 24, 25, 29, 30, 30, 28, 31, 30, 26, 26, 25, 26, 25, 27, 20, 20, 19,
        20, 20, 20, 19, 21, 19, 19, 21, 23, 25, 26, 25, 24, 25, 25, 19, 19, 18, 17, 19, 17,
    ]
    .map(f64::from);
    let factors = json!([factor(20, cycle(120, 6, 20), true), factor(3, cycle(120, 2, 3), true)]);
    let out = mixed(&model(&readings, factors, json!([[0], [1], [0, 1]]))).unwrap();
    assert_eq!(out["random"][2]["variance"], json!(0.0));
    assert!(out["random"][2]["se"].is_null() && out["random"][2]["p"].is_null());
    for (value, printed) in [(&out["random"][0], 10.2513), (&out["random"][1], 0.0106), (&out["error"], 0.8832)] {
        assert!((value["variance"].as_f64().unwrap() - printed).abs() <= 0.5e-4, "{} against {printed}", value["variance"]);
    }
    // The reduced model's mean squares: parts 1185.425/19, operators 2.6167/2 and the error (27.05 + 59.5)/98.
    let error = (27.05 + 59.5) / 98.0;
    close(&out["error"]["variance"], error, 1e-13, "error");
    close(&out["random"][0]["variance"], (1185.425 / 19.0 - error) / 6.0, 1e-13, "parts");
    close(&out["random"][1]["variance"], (157.0 / 60.0 / 2.0 - error) / 40.0, 1e-12, "operators");
}

/// Values times 2^±500 give the same numbers times that power.
#[test]
fn far_values_keep_their_digits() {
    let file: Value = serde_json::from_str(include_str!("../../../src/analyses/references/mixed-model.json")).unwrap();
    for name in ["machines unbalanced", "paste and age"] {
        let case = file["cases"].as_array().unwrap().iter().find(|case| case["name"] == name).unwrap();
        let here = mixed(&case["input"]).unwrap();
        for power in [-500, 500] {
            let scale = 2f64.powi(power);
            let mut input = case["input"].clone();
            input["y"] = json!(input["y"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() * scale).collect::<Vec<_>>());
            let there = mixed(&input).unwrap();
            for (a, b) in [(&here["s"], &there["s"]), (&here["means"][0]["means"][1]["se"], &there["means"][0]["means"][1]["se"])] {
                close(b, a.as_f64().unwrap() * scale, 1e-14, name);
            }
            close(&there["random"][0]["z"], here["random"][0]["z"].as_f64().unwrap(), 1e-12, "Z");
            close(&there["tests"][0]["f"], here["tests"][0]["f"].as_f64().unwrap(), 1e-13, "F");
            let grown = there["minusTwoLogL"].as_f64().unwrap() - here["minusTwoLogL"].as_f64().unwrap();
            let size = (here["n"].as_f64().unwrap() - here["rank"].as_f64().unwrap()) * 2.0 * 2f64.ln() * f64::from(power);
            assert!((grown - size).abs() < 1e-9 * size.abs(), "{grown} against {size}");
        }
    }
    // A covariate far from 0, or of another size, only changes its own coefficient.
    let case = file["cases"].as_array().unwrap().iter().find(|case| case["name"] == "paste and age").unwrap();
    let here = mixed(&case["input"]).unwrap();
    let mut input = case["input"].clone();
    input["continuous"][0] =
        json!(input["continuous"][0].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() * 2f64.powi(600)).collect::<Vec<_>>());
    input.as_object_mut().unwrap().remove("predict");
    let there = mixed(&input).unwrap();
    close(&there["s"], here["s"].as_f64().unwrap(), 1e-14, "S");
    close(&there["coefficients"][1]["coef"], here["coefficients"][1]["coef"].as_f64().unwrap() * 2f64.powi(-600), 1e-13, "slope");
}

/// With too few degrees of freedom behind every direction of a term, Fai and Cornelius's combination
/// has no mean to match: no p-value, rather than one on a made-up single degree of freedom.
#[test]
fn a_term_without_degrees_of_freedom_has_no_p_value() {
    let y = [
        17.26, 17.59, 20.18, 18.74, 20.23, 20.98, 18.55, 20.3, 19.23, 20.66, 21.87, 19.57, 21.46, 21.78, 22.54, 20.17, 21.25, 21.61, 18.51,
        19.64, 19.64, 20.73, 19.22, 18.28, 20.73, 20.64,
    ];
    let factors = json!([
        factor(3, vec![0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2], false),
        factor(3, vec![0, 1, 2, 0, 1, 2, 1, 2, 0, 1, 2, 0, 0, 1, 2, 0, 1, 2, 2, 0, 1, 2, 0, 0, 1, 2], false),
        factor(4, vec![0, 0, 0, 1, 1, 2, 3, 3, 0, 0, 0, 1, 2, 2, 2, 3, 3, 3, 0, 1, 1, 1, 2, 3, 3, 3], true),
    ]);
    let mut input = model(&y, factors, json!([[0], [1], [0, 1], [2], [0, 2]]));
    input["method"] = json!("ml");
    input["test"] = json!("satterthwaite");
    let tests = mixed(&input).unwrap()["tests"].clone();
    assert!(tests[0]["f"].as_f64().unwrap() > 10.0, "{tests}");
    assert!(tests[0]["denDf"].is_null() && tests[0]["p"].is_null(), "{tests}");
    assert!(tests[1]["p"].as_f64().unwrap() < 0.01, "{tests}");
    input["test"] = json!("kenwardRoger");
    let tests = mixed(&input).unwrap()["tests"].clone();
    assert!(tests[0]["denDf"].as_f64().unwrap() < 2.0 && tests[0]["p"].as_f64().unwrap() > 0.0, "{tests}");
}
