//! The random forest (P12) against its reference script's exact fractions
//! (`scripts/references/randomForest.py`), scikit-learn's own forests and damaged inputs.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};

const COMMAND: &str = "stat.predictive.random-forest";

fn reference() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/random-forest.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("the reference file")).expect("JSON")
}

fn run(input: &Value) -> Result<Value, String> {
    let text = statlab_engine::run(COMMAND, &input.to_string()).map_err(|e| e.to_string())?;
    Ok(serde_json::from_str(&text).expect("a result's JSON"))
}

/// Holds a result to the expected one: numbers within 1e-12 of themselves, or of 1 for shares and
/// what R² loses, which are differences of numbers of that size.
fn hold(path: &str, ours: &Value, expected: &Value) {
    match (ours, expected) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            let shares = ["value", "error", "traded", "gain", "r2", "shares", "own", "said", "lines", "logLoss", "area", "relative"];
            let slack = if shares.iter().any(|name| path.contains(name)) { 1e-12 } else { 0.0 };
            let slack = if path.contains("relative") { 1e-10 } else { slack };
            assert!((a - b).abs() <= 1e-12 * b.abs() + slack, "{path}: {a} where the reference has {b}");
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: {ours} where the reference has {expected}");
            a.iter().zip(b).enumerate().for_each(|(i, (a, b))| hold(&format!("{path}[{i}]"), a, b));
        }
        (Value::Object(a), Value::Object(b)) => {
            b.iter().for_each(|(key, b)| hold(&format!("{path}.{key}"), a.get(key).unwrap_or(&Value::Null), b))
        }
        _ => assert_eq!(ours, expected, "{path}"),
    }
}

#[test]
fn every_case_worked_out_in_fractions() {
    let reference = reference();
    let cases = reference["cases"].as_array().unwrap();
    assert!(cases.len() >= 25);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let ours = run(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        hold(name, &ours, &case["expected"]);
    }
}

fn settings(more: Value) -> Value {
    let mut all = json!({
        "classes": null, "response": [], "event": null, "numbers": [], "categories": [], "groups": null,
        "trees": 300, "tries": null, "minLeaf": null, "prior": "data", "validation": "oob", "folds": 10, "share": 0.3, "seed": 1,
    });
    for (key, value) in more.as_object().unwrap() {
        all[key] = value.clone();
    }
    all
}

/// scikit-learn draws otherwise, so its forests agree on average: the mean over 8 seeds of 500 trees
/// lies within its own seeds' scatter of its mean over 20.
#[test]
fn judged_out_of_bag_as_scikit_learn_judges_its_own() {
    let reference = reference();
    let iris = &reference["scikit"]["iris"];
    let friedman = &reference["scikit"]["friedman"];
    let mean =
        |input: &dyn Fn(u32) -> Value, of: &dyn Fn(&Value) -> f64| (1..=8).map(|seed| of(&run(&input(seed)).unwrap())).sum::<f64>() / 8.0;
    let near = |ours: f64, theirs: &Value, what: &str| {
        let (mean, sd) = (theirs["mean"].as_f64().unwrap(), theirs["sd"].as_f64().unwrap());
        assert!((ours - mean).abs() <= 1.5 * sd, "{what}: {ours} against {mean} ± {sd}");
    };
    let all =
        |seed: u32| settings(json!({ "classes": 3, "response": iris["response"], "numbers": iris["numbers"], "trees": 500, "seed": seed }));
    near(mean(&all, &|r| r["outOfBag"]["wrong"].as_f64().unwrap() / 150.0), &iris["wrong"], "irises misclassified");
    near(mean(&all, &|r| r["outOfBag"]["logLoss"].as_f64().unwrap()), &iris["logLoss"], "the irises' log loss");
    let after = |list: &Value| json!(list.as_array().unwrap()[50..]);
    let response: Vec<f64> = iris["response"].as_array().unwrap()[50..].iter().map(|v| v.as_f64().unwrap() - 1.0).collect();
    let sepals = |seed: u32| {
        settings(
            json!({ "classes": 2, "event": 1, "response": response, "numbers": [after(&iris["numbers"][0]), after(&iris["numbers"][1])], "trees": 500, "seed": seed }),
        )
    };
    near(mean(&sepals, &|r| r["outOfBag"]["area"].as_f64().unwrap()), &iris["area"], "two irises by their sepals");
    let simulated =
        |seed: u32| settings(json!({ "response": friedman["response"], "numbers": friedman["numbers"], "trees": 500, "seed": seed }));
    near(mean(&simulated, &|r| r["outOfBag"]["r2"].as_f64().unwrap()), &friedman["r2"], "Friedman's function");
    // Its first five predictors carry the response, the other five are noise.
    let one = run(&simulated(1)).unwrap();
    let useful: Vec<bool> = one["importance"].as_array().unwrap().iter().map(|i| i["useful"].as_bool().unwrap()).collect();
    assert_eq!(useful[..5], [true; 5]);
    assert!(useful[5..].iter().filter(|u| **u).count() <= 1, "{useful:?}");
}

/// What the user is told: a predictor that is noise is seldom called useful.
#[test]
fn noise_reads_as_noise() {
    let mut random = create_random(20261228);
    let (mut noise, mut called) = (0, 0);
    for seed in 0..40 {
        let classes = seed % 2 == 0;
        let n = 120;
        let numbers: Vec<Vec<f64>> = (0..5).map(|_| (0..n).map(|_| random.next()).collect()).collect();
        let response: Vec<f64> = (0..n)
            .map(|i| {
                let score = 2.0 * numbers[0][i] + random.next() + random.next() - 1.0;
                if classes { f64::from(score > 1.0) } else { score }
            })
            .collect();
        let classes = if classes { json!(2) } else { Value::Null };
        let result =
            run(&settings(json!({ "classes": classes, "response": response, "numbers": numbers, "trees": 100, "seed": seed }))).unwrap();
        let importance = result["importance"].as_array().unwrap();
        assert_eq!(importance[0]["useful"], json!(true), "study {seed}");
        noise += 4;
        called += importance[1..].iter().filter(|i| i["useful"] == json!(true)).count();
    }
    assert!(called * 100 <= noise * 3, "{called} of {noise} noise predictors called useful");
}

#[test]
fn a_shift_or_a_scale_of_a_power_of_two_changes_nothing() {
    let case = reference()["cases"][0].clone();
    let base = run(&case["input"]).unwrap();
    for power in [-600, 600] {
        let mut input = case["input"].clone();
        let scale =
            |list: &mut Value| list.as_array_mut().unwrap().iter_mut().for_each(|v| *v = json!(v.as_f64().unwrap() * 2f64.powi(power)));
        scale(&mut input["response"]);
        input["numbers"].as_array_mut().unwrap().iter_mut().for_each(scale);
        let scaled = run(&input).unwrap();
        for part in ["importance", "gain", "leaves"] {
            let strip = |v: &Value| {
                let mut v = v[part].clone();
                if let Some(list) = v.as_array_mut() {
                    list.iter_mut().for_each(|i| drop(i.as_object_mut().unwrap().remove("traded")));
                }
                v
            };
            assert_eq!(strip(&scaled), strip(&base), "{part} at 2^{power}");
        }
        let rmse = |v: &Value| v["outOfBag"]["rmse"].as_f64().unwrap();
        assert_eq!(rmse(&scaled), rmse(&base) * 2f64.powi(power));
    }
}

#[test]
fn what_cannot_be_grown_is_refused() {
    let n = 12;
    let x: Vec<f64> = (0..n).map(f64::from).collect();
    let y: Vec<f64> = x.iter().map(|v| v * v).collect();
    let good = settings(json!({ "response": y, "numbers": [x], "trees": 5, "minLeaf": 1 }));
    assert!(run(&good).is_ok());
    let with = |more: Value| {
        let mut input = good.clone();
        for (key, value) in more.as_object().unwrap() {
            input[key] = value.clone();
        }
        run(&input).expect_err(&more.to_string())
    };
    let says = |more: Value, words: &str| {
        let message = with(more.clone());
        assert!(message.contains(words), "{more}: {message}");
    };
    says(json!({ "response": vec![4.0; 12] }), "the same, so there is nothing");
    says(json!({ "numbers": [[null, null, null, null, null, null, null, null, null, null, null, null], x] }), "no values");
    says(json!({ "numbers": [] }), "predictors");
    says(json!({ "trees": 0 }), "trees");
    says(json!({ "tries": 2 }), "Try at least 1 predictor");
    says(json!({ "minLeaf": 0 }), "smallest leaf");
    says(json!({ "validation": "folds", "folds": 13 }), "folds");
    says(json!({ "validation": "held", "share": 0.0 }), "between 0 and 1");
    says(json!({ "groups": [0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1] }), "at least 3 groups");
    says(json!({ "classes": 1 }), "classes");
    says(json!({ "response": (0..12).map(|i| if i < 4 { Value::Null } else { json!(i) }).collect::<Vec<_>>() }), "at least 10 rows");
    says(json!({ "numbers": [[1.0]] }), "as many rows");
    let long: Vec<f64> = (0..100_000).map(f64::from).collect();
    says(json!({ "response": long, "numbers": [long], "trees": 3000 }), "too long");
}

/// Damaged inputs: a result or a refusal, never a panic or a number that is not one.
#[test]
fn damaged_inputs_never_panic() {
    let mut random = create_random(77);
    let mut pick = |n: usize| (random.next() * n as f64) as usize;
    let odd = [0.0, -0.0, 1e300, -1e300, 5e-324, 1e-300, 1.0, 1.0 + f64::EPSILON, f64::MAX, f64::MIN, 0.1, 1e17];
    let (mut fitted, mut refused) = (0, 0);
    for k in 0..3000 {
        let n = [0, 1, 9, 10, 11, 14, 25][pick(7)];
        let classes = pick(5);
        let number = |pick: &mut dyn FnMut(usize) -> usize| match pick(6) {
            0 => Value::Null,
            1 => json!(odd[pick(odd.len())]),
            _ => json!(pick(5)),
        };
        let response: Vec<Value> = (0..n)
            .map(|_| {
                if classes > 0 && pick(30) > 0 { if pick(8) == 0 { Value::Null } else { json!(pick(classes)) } } else { number(&mut pick) }
            })
            .collect();
        let numbers: Vec<Vec<Value>> = (0..pick(4)).map(|_| (0..n).map(|_| number(&mut pick)).collect()).collect();
        let categories: Vec<Value> = (0..pick(3))
            .map(|_| {
                let levels = 1 + pick(4);
                // Now and then a code past the levels.
                let codes = levels + usize::from(pick(20) == 0);
                json!({ "levels": levels, "codes": (0..n).map(|_| if pick(6) == 0 { Value::Null } else { json!(pick(codes)) }).collect::<Vec<_>>() })
            })
            .collect();
        let groups = if pick(4) == 0 { json!((0..n).map(|_| pick(6)).collect::<Vec<_>>()) } else { Value::Null };
        let (prior, validation) = (["data", "equal"][pick(2)], ["oob", "folds", "held"][pick(3)]);
        let input = settings(json!({
            "classes": if classes > 0 { json!(classes) } else { Value::Null }, "response": response, "numbers": numbers, "categories": categories,
            "groups": groups, "event": if classes == 2 && pick(2) == 0 { json!(pick(2)) } else { Value::Null },
            "trees": pick(12), "tries": if pick(2) == 0 { Value::Null } else { json!(pick(4)) },
            "minLeaf": if pick(2) == 0 { Value::Null } else { json!(pick(8)) }, "prior": prior,
            "validation": validation, "folds": 1 + pick(8), "share": pick(100) as f64 / 100.0, "seed": k,
        }));
        match run(&input) {
            Ok(_) => fitted += 1,
            Err(message) => {
                assert!(!message.is_empty());
                refused += 1;
            }
        }
    }
    assert!(fitted > 300 && refused > 300, "{fitted} fitted, {refused} refused");
}

/// The time of the largest forests; run by hand in release.
#[test]
#[ignore]
fn how_long_forests_take() {
    let mut random = create_random(5);
    for (n, p, trees, classes) in [
        (500, 8, 300, 0),
        (500, 8, 300, 3),
        (10_000, 20, 300, 0),
        (10_000, 20, 300, 2),
        (10_000, 20, 300, 5),
        (100_000, 1, 100, 0),
        (100_000, 10, 100, 0),
    ] {
        let numbers: Vec<Vec<f64>> = (0..p).map(|_| (0..n).map(|_| random.next()).collect()).collect();
        let response: Vec<f64> = (0..n)
            .map(|i| {
                let score = numbers[0][i] + numbers[1 % p][i] * numbers[2 % p][i] + random.next();
                if classes > 0 { ((score / 3.0 * classes as f64) as usize).min(classes - 1) as f64 } else { score }
            })
            .collect();
        let input = settings(
            json!({ "classes": if classes > 0 { json!(classes) } else { Value::Null }, "response": response, "numbers": numbers, "trees": trees }),
        );
        let start = std::time::Instant::now();
        let result = run(&input);
        let size = result.as_ref().map_or(0, |r| r.to_string().len());
        eprintln!("{n} x {p}, {trees} trees, {classes} classes: {:?}, {size} characters, {:?}", start.elapsed(), result.err());
    }
}
