//! Discriminant analysis (P11), held to scripts/references/discriminant.py (exact fractions and
//! mpmath at 60 digits, leave-one-out by refitting without each row): Fisher's irises, Johnson and
//! Wichern's Example 11.7, the Learn article's resin lots, seeded groups, predictors a billion off
//! and near 1e±150, and the refusals; then the article's own digits, damaged inputs and the
//! largest ones.

mod multi_support;

use multi_support::{Seeded, cases, compare, damage, number, places, reads_back, rounded};
use serde_json::{Value, json};
use statlab_engine::discriminant::{DiscriminantInput, discriminant};

fn run(input: &Value) -> Result<Value, String> {
    let input: DiscriminantInput = serde_json::from_value(input.clone()).map_err(|e| e.to_string())?;
    discriminant(&input).map_err(|e| e.to_string())
}

#[test]
fn matches_the_reference_cases() {
    let mut checked = 0;
    let mut worst = (0.0, String::new());
    for case in cases("discriminant.json") {
        let name = case["name"].as_str().unwrap();
        if let Some(why) = case.get("refused") {
            let error = run(&case["input"]).expect_err(name);
            assert!(error.contains(why.as_str().unwrap()), "{name}: {error}");
            continue;
        }
        let got = run(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        let want = &case["output"];
        // What may cancel to near 0 is held against its unit, and a distance that is 0 but for its
        // own rounding against 1.
        let sd = |j: usize| number(&want["pooledSds"][j]);
        let scale = |path: &str| -> f64 {
            let at = places(path);
            let last = at.last().copied().unwrap_or(0);
            if path.contains(".pooled[") || path.contains(".covariances[") {
                sd(at[at.len() - 2]) * sd(last)
            } else if path.contains(".coefficients[") {
                1.0 / sd(last)
            } else if path.contains(".means[") || path.contains(".overall[") {
                sd(last)
            } else if ["istances[", ".odds[", ".scores[", ".standardized[", ".lnDeterminants["].iter().any(|part| path.contains(part)) {
                1.0
            } else {
                0.0
            }
        };
        let mut own = (0.0, String::new());
        compare(name, &got, want, &scale, 1e-13, &mut own);
        if own.0 > worst.0 {
            worst = own;
        }
        checked += 1;
    }
    assert!(checked >= 20, "{checked}");
    println!("worst: {worst:?}");
}

/// Every digit the Learn article prints of its resin lots.
#[test]
fn reproduces_the_learn_article() {
    let case = cases("discriminant.json").into_iter().find(|case| case["name"] == "The Learn article: resin lots").unwrap();
    let got = run(&case["input"]).unwrap();
    let list = |values: &Value, digits: i32| -> Vec<f64> { values.as_array().unwrap().iter().map(|v| rounded(v, digits)).collect() };
    assert_eq!((list(&got["means"][0], 2), list(&got["means"][1], 2)), (vec![12.59, 592.0], vec![11.41, 829.0]));
    assert_eq!((rounded(&got["pooledSds"][0], 2), rounded(&got["pooledSds"][1], 0)), (0.68, 148.0));
    let r = number(&got["pooled"][0][1]) / number(&got["pooledSds"][0]) / number(&got["pooledSds"][1]);
    assert_eq!(rounded(&json!(r), 2), 0.28);
    let functions = &got["functions"];
    assert_eq!(list(&functions["constants"], 2), [-172.22, -141.27]);
    for (k, (flow, moisture)) in [(27.680, -0.00918), (24.187, 0.00626)].into_iter().enumerate() {
        assert_eq!((rounded(&functions["coefficients"][k][0], 3), rounded(&functions["coefficients"][k][1], 5)), (flow, moisture));
    }
    assert_eq!(
        list(&got["odds"], 2),
        [4.78, -0.46, 2.34, 6.09, 3.38, 4.85, 4.8, 5.93, 2.6, 4.61, -4.14, -3.93, -1.65, -4.02, -3.2, -11.17, 2.38, -3.23, -6.39, -3.55]
    );
    assert_eq!((got["table"].clone(), got["cross"]["table"].clone()), (json!([[9, 1], [1, 9]]), json!([[9, 1], [2, 8]])));
    // The lots it names: 2 (11.6, 650), 17 (12.9, 760) and, once held out, 13 (10.2, 410).
    let missed: Vec<u64> = got["listed"].as_array().unwrap().iter().map(|row| row["at"].as_u64().unwrap() + 1).collect();
    assert_eq!(missed, [2, 13, 17]);
    assert_eq!((got["predicted"][0]["placed"].clone(), rounded(&got["predicted"][0]["posteriors"][0], 2)), (json!(0), 0.54));
}

fn made(g: usize, p: usize, each: usize, seed: u64) -> Value {
    let mut random = Seeded(seed);
    let centres: Vec<Vec<f64>> = (0..g).map(|_| (0..p).map(|_| random.normal()).collect()).collect();
    let codes: Vec<usize> = (0..g * each).map(|i| i % g).collect();
    let columns: Vec<Vec<f64>> = (0..p).map(|j| codes.iter().map(|&k| 10.0 + centres[k][j] + random.normal()).collect()).collect();
    let levels: Vec<String> = (0..g).map(|k| format!("G{k}")).collect();
    json!({ "levels": levels, "codes": codes, "columns": columns, "method": "linear", "prior": "equal", "cross": true })
}

#[test]
fn survives_damaged_inputs() {
    let mut random = Seeded(0xD15C_0123);
    let whole: Vec<Value> = cases("discriminant.json").iter().map(|case| case["input"].clone()).collect();
    let mut answered = 0;
    for at in 0..3000 {
        let mut input = whole[at % whole.len()].clone();
        if at % 2 == 0 {
            for _ in 0..1 + random.below(3) {
                damage(&mut input, &mut random);
            }
        } else if let Some(columns) = input["columns"].as_array().map(Vec::len) {
            // A cell or two of the predictors alone, so that the rest still holds together.
            for _ in 0..1 + random.below(2) {
                let column = &mut input["columns"][random.below(columns)];
                let row = random.below(column.as_array().unwrap().len());
                column[row] = [json!(null), json!(0), json!(1e300), json!(-1e300), json!(1e-300), json!(1e15)][random.below(6)].clone();
            }
        }
        if let Ok(value) = run(&input) {
            reads_back(&value);
            answered += 1;
        }
    }
    assert!(answered > 300, "{answered}");
}

/// The rule gives the same groups whatever the predictors' units, and probabilities that add up to 1.
#[test]
fn keeps_its_answer_in_other_units() {
    for method in ["linear", "quadratic"] {
        let mut input = made(3, 4, 12, 77);
        input["method"] = json!(method);
        input["every"] = json!(true);
        let first = run(&input).unwrap();
        for column in input["columns"].as_array_mut().unwrap().iter_mut().step_by(2) {
            for v in column.as_array_mut().unwrap() {
                *v = json!(number(v) * 1024.0);
            }
        }
        let second = run(&input).unwrap();
        for key in ["placed", "chances", "table", "listed", "cross", "axes"] {
            assert_eq!(first[key], second[key], "{method} {key}");
        }
        for row in first["listed"].as_array().unwrap() {
            let total: f64 = row["posteriors"].as_array().unwrap().iter().map(number).sum();
            assert!((total - 1.0).abs() < 1e-14, "{total}");
        }
    }
}

#[test]
fn takes_the_largest_studies() {
    for (g, p, each, method) in [(5, 50, 2000, "linear"), (20, 10, 5000, "linear"), (5, 20, 2000, "quadratic")] {
        let mut input = made(g, p, each, 5);
        input["method"] = json!(method);
        let started = std::time::Instant::now();
        let got = run(&input).unwrap();
        assert_eq!(got["n"], json!(g * each));
        println!("{g} groups of {each} rows, {p} predictors, {method}: {:.1} s", started.elapsed().as_secs_f64());
    }
}
