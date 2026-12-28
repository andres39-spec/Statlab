//! The decision tree (P12), held to scripts/references/decision_tree.py (trees grown by brute force
//! in exact fractions, each size's error worked out row by row): the Learn article's pouches,
//! Fisher's irises, seeded trees of every kind of response, validation and size, values a billion off
//! and near 1e±150; then the article's own digits, the refusals, damaged inputs and the largest ones.

mod multi_support;

use multi_support::{Seeded, cases, compare, damage, number, reads_back, rounded};
use serde_json::{Value, json};
use statlab_engine::decision_tree::{DecisionTreeInput, decision_tree};

fn run(input: &Value) -> Result<Value, String> {
    let input: DecisionTreeInput = serde_json::from_value(input.clone()).map_err(|e| e.to_string())?;
    decision_tree(&input).map_err(|e| e.to_string())
}

fn case(name: &str) -> Value {
    cases("decision-tree.json").into_iter().find(|case| case["name"].as_str().unwrap().starts_with(name)).unwrap()
}

#[test]
fn matches_the_reference_cases() {
    let mut checked = 0;
    let mut worst = (0.0, String::new());
    for case in cases("decision-tree.json") {
        let name = case["name"].as_str().unwrap();
        let got = run(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        // An R² is held as the share left, and a mean against the response's own size.
        let origin = case["input"]["numbers"]
            .as_array()
            .map_or(0.0, |y| y.iter().map(number).filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs())));
        let scale = |path: &str| {
            if path.ends_with(".r2") {
                1.0
            } else if path.ends_with(".mean") {
                origin
            } else {
                0.0
            }
        };
        let mut own = (0.0, String::new());
        compare(name, &got, &case["expected"], &scale, 2e-13, &mut own);
        if own.0 > worst.0 {
            worst = own;
        }
        checked += 1;
    }
    assert!(checked >= 24, "{checked}");
    println!("worst: {worst:?}");
}

/// Every digit the Learn article works out by hand on its 20 pouches.
#[test]
fn reproduces_the_learn_article() {
    let mut input = case("the pouches, 3 leaves")["input"].clone();
    let got = run(&input).unwrap();
    let nodes = got["nodes"].as_array().unwrap();
    assert_eq!(nodes.len(), 5);
    assert_eq!((nodes[0]["question"]["predictor"].clone(), nodes[0]["question"]["at"].clone()), (json!(0), json!(167.0)));
    assert_eq!((nodes[0]["question"]["below"].clone(), nodes[0]["question"]["above"].clone()), (json!(166.0), json!(168.0)));
    assert_eq!((nodes[2]["question"]["predictor"].clone(), rounded(&nodes[2]["question"]["at"], 9)), (json!(1), 0.55));
    // Leaks are class 1: 5 of 5, 4 of 5 and 1 of 10.
    assert_eq!([&nodes[1], &nodes[3], &nodes[4]].map(|node| node["counts"].clone()), [json!([0, 5]), json!([1, 4]), json!([9, 1])]);
    // Gini falls from 0.5 to 0.333, a third of it, and in the branch from 0.444 to 0.227.
    assert_eq!(rounded(&nodes[0]["question"]["gain"], 3), 0.333);
    let gini = |node: &Value| 1.0 - node["shares"].as_array().unwrap().iter().map(|p| number(p) * number(p)).sum::<f64>();
    assert_eq!((gini(&nodes[2]) * 1000.0).round(), 444.0);
    assert_eq!(((5.0 * gini(&nodes[3]) + 10.0 * gini(&nodes[4])) / 15.0 * 1000.0).round(), 227.0);
    assert_eq!(got["fitted"]["wrong"], json!(2));
    // Judged by pouches that had no part in it: 7 of 20 wrong, 15.0 ± 10.9 points better than one answer.
    let mut judged = input.clone();
    for (key, value) in
        [("validation", json!("folds")), ("folds", json!(10)), ("seed", json!(1)), ("minSplit", json!(10)), ("minLeaf", json!(3))]
    {
        judged[key] = value;
    }
    // As the app codes them, Leak before Pass: with as many of each, the first is the one answer.
    let codes: Vec<Option<u64>> = judged["classes"].as_array().unwrap().iter().map(|c| c.as_u64().map(|c| 1 - c)).collect();
    judged["classes"] = json!(codes);
    let got = run(&judged).unwrap();
    assert_eq!(got["tested"]["wrong"], json!(7));
    assert_eq!((rounded(&got["gain"]["value"], 9), rounded(&got["gain"]["error"], 3)), (0.15, 0.109));
    // Left to choose its size: one question, 40% within 10.7 points of the 35%, and 11 wrong in all fairness.
    let mut free = judged;
    (free["size"], free["leaves"]) = (json!("one-se"), json!(null));
    let free = run(&free).unwrap();
    let size = &free["sizes"][free["chosen"].as_u64().unwrap() as usize];
    assert_eq!((size["leaves"].clone(), rounded(&size["error"], 9)), (json!(2), 0.4));
    let best = free["sizes"].as_array().unwrap().iter().min_by(|a, b| number(&a["error"]).total_cmp(&number(&b["error"]))).unwrap();
    assert_eq!((rounded(&best["error"], 9), rounded(&best["se"], 3)), (0.35, 0.107));
    assert_eq!(free["tested"]["wrong"], json!(11));
    // One split, then two: errors 0.50, 0.25 and 0.10, at prices up to 0.15 and 0.25 a leaf.
    input["maxDepth"] = json!(2);
    let got = run(&input).unwrap();
    let sizes: Vec<Vec<f64>> = got["sizes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| ["leaves", "alpha", "own"].iter().map(|key| rounded(&s[key], 9)).collect())
        .collect();
    assert_eq!(sizes, [[3.0, 0.0, 0.10], [2.0, 0.15, 0.25], [1.0, 0.25, 0.50]]);
}

/// The cross-validated sequence of a tree for the 50 states' incomes that the rpart package prints
/// (Therneau and Atkinson, tests/testall.Rout.save, fit4) and the first questions its manual prints for
/// the kyphosis data. Its errors are against all the rows' spread, ours against guessing the mean on
/// the same held-out rows, 1.0157 of it. Its standard errors, over the rows where ours are over the whole
/// groups that fix the folds, are held in the script. Two of its nine errors rest on its own shortcuts, which
/// scripts/references/decision_tree.py works out.
#[test]
fn reproduces_what_rpart_prints() {
    let got = run(&case("the states' incomes")["input"]).unwrap();
    let printed = [
        (0.42831, 1.0, 1.0157),
        (0.13514, 0.5717, 0.5948),
        (0.06458, 0.4365, 0.7005),
        (0.05485, 0.3720, 0.8606),
        (0.05346, 0.3171, 0.8494),
        (0.02479, 0.2637, f64::NAN),
        (0.01940, 0.2389, 0.8196),
        (0.01394, 0.2195, 0.8196),
        (0.0, 0.2055, f64::NAN),
    ];
    let sizes = got["sizes"].as_array().unwrap();
    assert_eq!(sizes.len(), printed.len());
    for (splits, (price, own, error)) in printed.into_iter().enumerate() {
        let size = &sizes[printed.len() - 1 - splits];
        assert_eq!(size["leaves"], splits + 1);
        let near = |name: &str, scale: f64, want: f64, off: f64| {
            let value = size[name].as_f64().unwrap() * scale;
            assert!(want.is_nan() || (value - want).abs() <= off * 1.01, "{splits} {name}: {value} {want}");
        };
        near("alpha", 1.0, price, 5e-6);
        near("own", 1.0, own, 5e-5);
        near("error", 1.01569735, error, 5e-5);
    }
    for (name, at, left) in [("kyphosis, the classes", 8.5, 19), ("kyphosis, the chances", 12.5, 35)] {
        let mut input = case(name)["input"].clone();
        (input["size"], input["leaves"], input["validation"]) = (json!("leaves"), json!(200), json!("none"));
        let whole = run(&input).unwrap();
        assert_eq!((&whole["nodes"][0]["question"]["at"], &whole["nodes"][1]["count"]), (&json!(at), &json!(left)), "{name}");
    }
}

#[test]
fn refuses_what_it_cannot_grow_a_tree_on() {
    let input = case("numbers on numbers and categories")["input"].clone();
    let refused = |change: &dyn Fn(&mut Value), why: &str| {
        let mut input = input.clone();
        change(&mut input);
        let error = run(&input).expect_err(why);
        assert!(error.contains(why), "{error} / {why}");
    };
    refused(&|i| i["predictors"] = json!([]), "Choose 1 to 50 predictors");
    refused(&|i| i["numbers"][0] = json!(1e301), "past 1e300");
    refused(&|i| i["predictors"][0]["values"][0] = json!(-1e301), "past 1e300");
    refused(&|i| i["numbers"] = json!(vec![2.0; 80]), "nothing to predict");
    refused(&|i| i["numbers"] = json!([1.0]), "differ in length");
    refused(&|i| i["folds"] = json!(1), "3 to 50 folds");
    refused(&|i| i["minLeaf"] = json!(0), "at least 1 row");
    refused(&|i| i["seed"] = json!(1.5), "The seed");
    refused(&|i| i["size"] = json!("leaves"), "1 to 200 leaves");
    refused(&|i| (i["validation"], i["share"]) = (json!("held"), json!(1.0)), "between 0 and 1");
    refused(&|i| i["groups"] = json!((0..80).map(|k| k % 4).collect::<Vec<_>>()), "There are 4 groups, too few for 10 folds");
    refused(&|i| (i["validation"], i["groups"]) = (json!("held"), json!(vec![7; 80])), "at least 3 groups");
    refused(&|i| i["predictors"][1]["levels"] = json!(2), "not among its levels");
    refused(&|i| i["predictors"][1]["levels"] = json!(51), "at most 50 levels");
    let few = json!({ "numbers": [1, 2, 3], "predictors": [{ "values": [1, 2, 3] }], "prior": "data", "minSplit": 2, "minLeaf": 1,
        "validation": "folds", "folds": 10, "share": 0.3, "seed": 1, "size": "one-se" });
    assert!(run(&few).unwrap_err().contains("4 or more are needed, and there are 3"));
    let classes = |codes: Value, count: usize| {
        run(
            &json!({ "classes": codes, "classCount": count, "predictors": [{ "values": [1, 2, 3, 4, 5] }], "prior": "data", "minSplit": 2, "minLeaf": 1,
            "validation": "none", "folds": 10, "share": 0.3, "seed": 1, "size": "one-se" }),
        )
    };
    assert!(classes(json!([0, 0, 0, 0, 0]), 2).unwrap_err().contains("same class"));
    assert!(classes(json!([0, 0, 1, 0, 0]), 3).unwrap_err().contains("Every class needs a row"));
    assert!(classes(json!([0, 0, 1, 0, 4]), 3).unwrap_err().contains("not among its classes"));
    assert!(classes(json!([0, 0, 1, 0, 0]), 21).unwrap_err().contains("2 to 20 classes"));
}

/// Two predictors that say nothing keep the root alone, and the tree says so.
#[test]
fn noise_keeps_the_root() {
    for name in ["nothing but noise", "nothing but noise, two classes"] {
        let got = run(&case(name)["input"]).unwrap();
        assert_eq!(got["nodes"].as_array().unwrap().len(), 1, "{name}");
        assert_eq!(got["importance"].as_array().unwrap().iter().map(number).sum::<f64>(), 0.0);
    }
}

/// How many of 100 seeded data sets get a tree whose gain over the simple guess passes twice its
/// standard error, the line past which the words take it as more than luck.
fn past_luck(rows: usize, more: &Value, response: impl Fn(&mut Seeded, &[f64]) -> (Vec<f64>, Option<usize>)) -> usize {
    let mut random = Seeded(20_261_228 + rows as u64);
    (0..100)
        .filter(|seed| {
            let grouped = more["groups"].is_array();
            let mut predictors = Vec::new();
            for _ in 0..4 {
                // A group's rows are run at one setting.
                let each: Vec<f64> = (0..rows).map(|_| random.normal()).collect();
                predictors.push((0..rows).map(|i| each[if grouped { i / 5 } else { i }]).collect::<Vec<f64>>());
            }
            let (y, classes) = response(&mut random, &predictors[0]);
            let mut input = json!({ "predictors": predictors.iter().map(|values| json!({ "values": values })).collect::<Vec<_>>(),
                "prior": "data", "minSplit": 10, "minLeaf": 3, "validation": "folds", "folds": 10, "share": 0.3, "seed": seed, "size": "one-se" });
            match classes {
                Some(count) => {
                    input["classes"] = json!(y.iter().map(|&v| v as u32).collect::<Vec<_>>());
                    input["classCount"] = json!(count);
                }
                None => input["numbers"] = json!(y),
            }
            more.as_object().unwrap().iter().for_each(|(key, value)| input[key] = value.clone());
            let got = run(&input).unwrap();
            let (value, error) = (number(&got["gain"]["value"]), number(&got["gain"]["error"]));
            got["nodes"].as_array().unwrap().len() > 1 && value > 2.0 * error
        })
        .count()
}

/// The one that is above the middle of `score`, as many of each.
fn halves(score: &[f64]) -> Vec<f64> {
    let mut sorted = score.to_vec();
    sorted.sort_by(f64::total_cmp);
    score.iter().map(|&v| f64::from(v >= sorted[score.len() / 2])).collect()
}

/// Predictors that say nothing are seldom sold as rules (the simulations of docs/p12.md, 300 data sets a
/// setting, give 4 in 100 at most), and those that say something are.
#[test]
fn luck_is_told_from_rules() {
    let groups = |rows: usize| json!((0..rows).map(|i| i / 5).collect::<Vec<_>>());
    let noise = |random: &mut Seeded, x: &[f64]| -> Vec<f64> { x.iter().map(|_| random.normal()).collect() };
    for rows in [60, 120] {
        let number = past_luck(rows, &json!({}), |random, x| (noise(random, x), None));
        let even = past_luck(rows, &json!({}), |random, x| (halves(&noise(random, x)), Some(2)));
        let rare = past_luck(rows, &json!({ "prior": "equal" }), |random, x| {
            (noise(random, x).iter().enumerate().map(|(i, v)| f64::from(i < 2 || *v > 1.0)).collect(), Some(2))
        });
        let held = past_luck(rows, &json!({ "validation": "held", "size": "smallest" }), |random, x| (halves(&noise(random, x)), Some(2)));
        // Batches that differ by themselves, as many of each class: the hardest case.
        let batches = past_luck(rows, &json!({ "groups": groups(rows) }), |random, _| {
            let own: Vec<f64> = (0..rows).map(|_| random.normal()).collect();
            (halves(&(0..rows).map(|i| own[i / 5] + 0.5 * random.normal()).collect::<Vec<_>>()), Some(2))
        });
        assert!(number <= 2 && even <= 8 && rare <= 8 && held <= 8 && batches <= 8, "{rows}: {number} {even} {rare} {held} {batches}");
        let mean = (number + even + rare + held + batches) as f64 / 5.0;
        assert!(mean <= 5.0, "{rows}: {mean}");
    }
    let of = |random: &mut Seeded, x: &[f64]| -> Vec<f64> { x.iter().map(|x| 1.5 * x + random.normal()).collect() };
    let number = past_luck(60, &json!({}), |random, x| (of(random, x), None));
    let even = past_luck(60, &json!({}), |random, x| (halves(&of(random, x)), Some(2)));
    let more = past_luck(120, &json!({}), |random, x| (halves(&of(random, x)), Some(2)));
    assert!(number >= 80 && even >= 85 && more >= 98, "{number} {even} {more}");
    println!("{number} {even} {more}");
}

/// Chances as large as numbers go count as their shares do.
#[test]
fn takes_chances_of_any_size() {
    let mut input = case("kyphosis, the chances")["input"].clone();
    let own = run(&input).unwrap();
    for scale in [1e-300, 1e10, 2.0f64.powi(1023)] {
        input["given"] = json!([0.65 * scale, 0.35 * scale]);
        let got = run(&input).unwrap();
        assert_eq!((&got["chosen"], &got["tested"]["wrong"]), (&own["chosen"], &own["tested"]["wrong"]), "{scale}");
    }
    for wrong in [json!([0.0, 1.0]), json!([-1.0, 1.0]), json!([1.0]), json!([1e-300, 1e300])] {
        input["given"] = wrong;
        assert!(run(&input).unwrap_err().contains("a chance above 0 for each class"));
    }
}

#[test]
fn takes_damaged_inputs_without_a_panic() {
    let mut random = Seeded(20270102);
    let all = cases("decision-tree.json");
    let mut fitted = 0;
    for round in 0..4000 {
        let mut input = all[random.below(all.len())]["input"].clone();
        if round % 2 == 0 {
            for _ in 0..1 + random.below(3) {
                damage(&mut input, &mut random);
            }
        } else {
            // A few cells alone, so that the rest still holds together.
            for _ in 0..1 + random.below(6) {
                let j = random.below(input["predictors"].as_array().unwrap().len());
                let column =
                    if input["predictors"][j]["values"].is_array() { &mut input["predictors"][j]["values"] } else { &mut input["numbers"] };
                if let Some(cells) = column.as_array_mut() {
                    let i = random.below(cells.len());
                    cells[i] = [json!(null), json!(0), json!(1e300), json!(-1e300), json!(1e-300), json!(1e15)][random.below(6)].clone();
                }
            }
        }
        // Folds and limits a hand-made file might give.
        if round % 5 == 0 {
            input["folds"] = json!(random.below(60));
            input["minLeaf"] = json!(random.below(40));
        }
        if let Ok(got) = run(&input) {
            reads_back(&got);
            fitted += 1;
        }
    }
    assert!(fitted > 1000, "{fitted}");
}

/// The largest inputs taken, in a release build: `cargo test --release -- --ignored --nocapture`.
#[test]
#[ignore = "timings, for a release build"]
fn timings() {
    let mut random = Seeded(7);
    for (n, numbers, categories, classes, folds) in [
        (10_000, 20, 0, 0, 9),
        (10_000, 14, 6, 0, 9),
        (10_000, 14, 6, 2, 9),
        (10_000, 10, 6, 5, 5),
        (100_000, 10, 0, 0, 10),
        (100_000, 10, 0, 0, 19),
    ] {
        let mut score = vec![0.0; n];
        let mut predictors = Vec::new();
        for j in 0..numbers {
            let values: Vec<f64> = (0..n).map(|_| random.next()).collect();
            score.iter_mut().zip(&values).for_each(|(s, v)| *s += v * f64::from(numbers - j) * 0.2);
            predictors.push(json!({ "values": values }));
        }
        for _ in 0..categories {
            predictors.push(json!({ "codes": (0..n).map(|_| random.below(9)).collect::<Vec<_>>(), "levels": 9 }));
        }
        score.iter_mut().for_each(|s| *s += random.normal());
        let mut input = json!({ "predictors": predictors, "prior": "data", "minSplit": 10, "minLeaf": 3, "validation": "folds", "folds": folds,
            "share": 0.3, "seed": 1, "size": "one-se" });
        if classes == 0 {
            input["numbers"] = json!(score);
        } else {
            input["classes"] = json!(score.iter().map(|s| (s.abs() * 2.0) as usize % classes).collect::<Vec<_>>());
            input["classCount"] = json!(classes);
        }
        let start = std::time::Instant::now();
        let got = run(&input);
        let size = got.as_ref().map_or(0, |v| v.to_string().len());
        println!(
            "{n} rows, {numbers}+{categories} predictors, {classes} classes, {folds} folds: {:?}, {size} bytes, {:?}",
            start.elapsed(),
            got.as_ref().map(|v| (v["full"].clone(), v["chosen"].clone(), v["sizes"].as_array().unwrap().len()))
        );
    }
}
