//! Automated model comparison against its reference values (scripts/references/modelComparison.py), the
//! commands it shares its models with, and damaged inputs.

use serde_json::{Value, json};
use statlab_core::numpy_random::NumpyRandom;

const COMMAND: &str = "stat.predictive.model-comparison";
const REFERENCES: &str = include_str!("../../../src/analyses/references/model-comparison.json");
const ALL: [&str; 6] = ["linear", "interactions", "quadratic", "tree", "forest", "boosting"];

fn run(input: &Value) -> Result<Value, String> {
    statlab_engine::run(COMMAND, &input.to_string()).map(|output| serde_json::from_str(&output).unwrap()).map_err(|error| error.to_string())
}

/// Every number within `slack` of the expected one's size, or of `least`; everything else the same.
fn close(path: &str, got: &Value, want: &Value, slack: f64, least: f64) {
    match (got, want) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            assert!((a - b).abs() <= slack * b.abs().max(least), "{path}: {a} for {b}");
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}");
            a.iter().zip(b).enumerate().for_each(|(i, (a, b))| close(&format!("{path}[{i}]"), a, b, slack, least));
        }
        (Value::Object(a), Value::Object(b)) => {
            for (key, b) in b {
                // A mean difference near none, its t and its p rest on the losses' own size.
                let own = if matches!(key.as_str(), "t" | "p" | "adjusted" | "r2") { least.max(1.0) } else { least };
                close(&format!("{path}.{key}"), &a[key], b, slack, own);
            }
        }
        _ => assert_eq!(got, want, "{path}"),
    }
}

#[test]
fn reference_values() {
    let references: Value = serde_json::from_str(REFERENCES).unwrap();
    let cases = references["cases"].as_array().unwrap();
    assert!(cases.len() >= 20);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let got = run(&case["input"]).unwrap_or_else(|error| panic!("{name}: {error}"));
        // Numbers a million off keep fewer digits of what differs; differences of losses, of the losses' size.
        let slack = if name.contains("million") { 1e-9 } else { 2e-12 };
        let size = got["candidates"][0]["loss"].as_f64().unwrap();
        let least = if case["input"]["numbers"].is_array() { size.min(size * size) } else { 1.0 };
        close(name, &got, &case["expected"], slack, least);
    }
}

fn uniform(rng: &mut NumpyRandom) -> f64 {
    (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64
}

/// Rows of three numbers and a category, a few values missing, and a response they shape.
fn data(seed: u128, n: usize, classes: usize, gaps: bool) -> Value {
    let mut rng = NumpyRandom::new(seed);
    let x: Vec<Vec<f64>> = (0..3).map(|_| (0..n).map(|_| (uniform(&mut rng) * 100.0).round() / 10.0).collect()).collect();
    let level: Vec<u32> = (0..n).map(|_| rng.below(4) as u32).collect();
    let y: Vec<f64> = (0..n)
        .map(|i| x[0][i] - 0.1 * x[1][i] * x[1][i] + f64::from(level[i] % 2) * x[0][i] / 2.0 + 6.0 * (uniform(&mut rng) - 0.5))
        .collect();
    let mut gap = |v: Value| if gaps && uniform(&mut rng) < 0.1 { Value::Null } else { v };
    let mut predictors: Vec<Value> = x.iter().map(|x| json!({ "values": x.iter().map(|v| gap(json!(v))).collect::<Vec<_>>() })).collect();
    predictors.push(json!({ "levels": 4, "codes": level.iter().map(|v| gap(json!(v))).collect::<Vec<_>>() }));
    let given = |i: usize, v: Value| if i % 20 == 19 { Value::Null } else { v };
    let mut out = json!({ "predictors": predictors });
    if classes == 0 {
        out["numbers"] = (0..n).map(|i| given(i, json!((y[i] * 100.0).round() / 100.0))).collect();
    } else {
        let mut sorted = y.clone();
        sorted.sort_by(f64::total_cmp);
        let class = |v: f64| (1..classes).filter(|k| v > sorted[k * n / classes]).count();
        out["classes"] = (0..n).map(|i| given(i, json!(class(y[i])))).collect();
        out["classCount"] = json!(classes);
    }
    out
}

fn asked(mut data: Value, candidates: &[&str], folds: usize, seed: u32) -> Value {
    let more = json!({ "candidates": candidates, "measure": "loss", "folds": folds, "alpha": 0.05, "seed": seed });
    data.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    data
}

/// The forest and the boosted trees are the commands' own, with the same folds and draws, and so is the tree.
#[test]
fn the_commands_themselves_give_these_figures() {
    for (classes, gaps, grouped) in [(0, true, false), (2, false, true), (3, true, false)] {
        let data = data(40 + classes as u128, 90, classes, gaps);
        let mut input = asked(data.clone(), &["tree", "forest", "boosting"], 5, 77);
        let groups: Vec<u32> = (0..90).map(|i| i / 4).collect();
        if grouped {
            input["groups"] = json!(groups);
        }
        let got = run(&input).unwrap();
        let of = |kind: &str| got["candidates"].as_array().unwrap().iter().find(|c| c["kind"] == kind).unwrap().clone();
        let near = |what: &str, a: &Value, b: &Value| {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{what}, {classes} classes: {a} for {b}");
        };

        // Random forest, which takes the numbers first and then the categories, as these come.
        let numbers: Vec<&Value> = (0..3).map(|j| &data["predictors"][j]["values"]).collect();
        let response = if classes == 0 { &data["numbers"] } else { &data["classes"] };
        let mut forest = json!({
            "response": response, "classes": if classes > 0 { json!(classes) } else { Value::Null }, "event": if classes == 2 { json!(1) } else { Value::Null },
            "numbers": numbers, "categories": [data["predictors"][3]], "groups": Value::Null, "trees": 300, "tries": Value::Null, "minLeaf": Value::Null,
            "prior": "data", "validation": "folds", "folds": 5, "share": 0.3, "seed": 77,
        });
        if grouped {
            forest["groups"] = json!(groups);
        }
        let theirs: Value =
            serde_json::from_str(&statlab_engine::run("stat.predictive.random-forest", &forest.to_string()).unwrap()).unwrap();
        let own = of("forest");
        let keys: &[&str] = if classes == 0 { &["r2", "rmse", "mae"] } else { &["error", "logLoss"] };
        for key in keys {
            near(&format!("the forest's {key}"), &own["held"][key], &theirs["judged"][key]);
            near(&format!("the forest's own {key}"), &own["own"][key], &theirs["own"][key]);
        }
        if classes == 2 {
            near("the forest's area", &own["held"]["auc"], &theirs["judged"]["area"]);
        }

        // Gradient boosting.
        let names: Vec<String> = (0..classes).map(|k| k.to_string()).collect();
        let mut boosting = json!({
            "response": if classes == 0 { json!({ "values": response }) } else { json!({ "names": names, "codes": response }) },
            "predictors": data["predictors"], "groups": Value::Null, "limit": "depth", "size": 3, "minLeaf": 5, "tries": Value::Null, "sample": 0.5,
            "rate": 0.1, "trees": 300, "choose": true, "validation": "folds", "folds": 5, "held": 0.3, "prior": "data", "seed": 77,
        });
        if grouped {
            boosting["groups"] = json!(groups);
        }
        let theirs: Value =
            serde_json::from_str(&statlab_engine::run("stat.predictive.gradient-boosting", &boosting.to_string()).unwrap()).unwrap();
        let own = of("boosting");
        assert_eq!(own["size"], theirs["trees"]["chosen"]);
        let keys: &[&str] = if classes == 0 { &["r2", "rmse", "mae"] } else { &["error", "logLoss"] };
        for key in keys {
            let there = if *key == "error" { "wrong" } else { key };
            near(&format!("the boosted trees' {key}"), &own["held"][key], &theirs["held"]["model"][there]);
        }

        // Decision tree.
        let mut tree = json!({
            "predictors": data["predictors"], "prior": "data", "given": Value::Null, "maxDepth": Value::Null, "minSplit": 10, "minLeaf": 3, "validation": "folds",
            "folds": 5, "share": 0.3, "groups": Value::Null, "seed": 77, "size": "one-se", "leaves": Value::Null,
        });
        for key in ["numbers", "classes", "classCount"] {
            if !data[key].is_null() {
                tree[key] = data[key].clone();
            }
        }
        if grouped {
            tree["groups"] = json!(groups);
        }
        let theirs: Value =
            serde_json::from_str(&statlab_engine::run("stat.predictive.decision-tree", &tree.to_string()).unwrap()).unwrap();
        let own = of("tree");
        let chosen = theirs["chosen"].as_u64().unwrap() as usize;
        assert_eq!(own["size"], theirs["sizes"][chosen]["leaves"]);
        for key in if classes == 0 { ["r2", "rmse"] } else { ["error", "logLoss"] } {
            near(&format!("the tree's own {key}"), &own["own"][key], &theirs["fitted"][key]);
        }
    }
}

/// A regression's own accuracy and predictions are Fit regression model's.
#[test]
fn the_regressions_are_fit_regression_models() {
    let data = data(9, 60, 0, false);
    let got = run(&asked(data.clone(), &["linear", "interactions", "quadratic"], 10, 1)).unwrap();
    let used: Vec<usize> = (0..60).filter(|i| i % 20 != 19).collect();
    let pick = |v: &Value, rows: &[usize]| rows.iter().map(|&i| v[i].clone()).collect::<Vec<_>>();
    let open = [19, 39, 59];
    let continuous = |rows: &[usize]| (0..3).map(|j| pick(&data["predictors"][j]["values"], rows)).collect::<Vec<_>>();
    let input = json!({
        "y": pick(&data["numbers"], &used), "continuous": continuous(&used),
        "categorical": [{ "levels": ["a", "b", "c", "d"], "codes": pick(&data["predictors"][3]["codes"], &used) }],
        "terms": [[0], [1], [2], [3]],
        "predict": { "continuous": continuous(&open), "categorical": [pick(&data["predictors"][3]["codes"], &open)], "rows": [1, 2, 3] },
    });
    let theirs: Value = serde_json::from_str(&statlab_engine::run("stat.regression.fit", &input.to_string()).unwrap()).unwrap();
    let r2 = theirs["rSquared"].as_f64().unwrap();
    assert!((got["candidates"][1]["own"]["r2"].as_f64().unwrap() - r2).abs() < 1e-12);
    let alone = run(&asked(data.clone(), &["linear"], 10, 1)).unwrap();
    assert_eq!(alone["suggested"], 1);
    for i in 0..3 {
        let (a, b) = (alone["predicted"][i]["suggested"].as_f64().unwrap(), theirs["predictions"][i]["fit"].as_f64().unwrap());
        assert!((a - b).abs() < 1e-11, "{a} for {b}");
    }
}

/// A level that one fold alone has takes no regression out: its few rows judge no model, and are told.
#[test]
fn a_level_only_one_fold_has_judges_no_model() {
    let mut data = data(5, 40, 0, false);
    data["predictors"][3]["levels"] = json!(5);
    data["predictors"][3]["codes"][0] = json!(4);
    let got = run(&asked(data.clone(), &["linear", "tree"], 5, 1)).unwrap();
    assert_eq!(got["candidates"][1]["status"], "ok");
    assert_eq!(got["unseen"], json!({ "aside": true, "rows": 1, "of": [{ "predictor": 3, "level": 4, "rows": 1 }] }));
    assert_eq!((got["n"].as_u64(), got["judged"].as_u64()), (Some(38), Some(37)));
    assert_eq!(got["folds"].as_array().unwrap().iter().map(|m| m.as_u64().unwrap()).sum::<u64>(), 37);
    // Where no regression is asked for, every row judges.
    let alone = run(&asked(data.clone(), &["tree"], 5, 1)).unwrap();
    assert_eq!((alone["judged"].as_u64(), &alone["unseen"]), (Some(38), &Value::Null));
    // One level in every row alone is too many to leave out: the regression has no answer to judge.
    for i in 0..20 {
        data["predictors"][3]["codes"][i] = json!(4 + i);
    }
    data["predictors"][3]["levels"] = json!(24);
    let got = run(&asked(data, &["linear", "tree"], 5, 1)).unwrap();
    assert_eq!((&got["unseen"]["aside"], &got["judged"]), (&json!(false), &json!(38)));
    let linear = &got["candidates"][1];
    assert_eq!(linear["status"], "failed");
    assert_eq!(linear["failed"], json!([{ "why": "level", "folds": 5 }]));
    assert!(!got["order"].as_array().unwrap().contains(&json!(1)));
}

/// Classes even to the row or nearly so, ranked by the share wrong: guessing names one class throughout,
/// and is not beaten for naming each fold's rarer one.
#[test]
fn even_classes_do_not_make_guessing_lose() {
    let mut said = 0;
    for seed in 0..60u128 {
        let mut rng = NumpyRandom::new(5000 + seed);
        let classes: Vec<u32> = (0..60).map(|i| u32::from(i % 2 == 0)).collect();
        let mut column = || (0..60).map(|_| uniform(&mut rng)).collect::<Vec<f64>>();
        let mut input = asked(
            json!({ "predictors": [{ "values": column() }, { "values": column() }], "classes": classes, "classCount": 2 }),
            &["linear", "tree"],
            10,
            seed as u32,
        );
        input["measure"] = json!("wrong");
        let got = run(&input).unwrap();
        assert_eq!(got["candidates"][0]["held"]["wrong"], 30);
        said += usize::from(!got["suggested"].is_null());
    }
    assert!(said <= 4, "{said} of 60");
}

/// A plain relation is found, and a model twice as good told, with 3 folds as with 10.
#[test]
fn a_plain_relation_is_found_with_three_folds() {
    let (mut found, mut told) = (0, 0);
    for seed in 0..20u128 {
        let mut rng = NumpyRandom::new(300 + seed);
        let mut column = || (0..200).map(|_| uniform(&mut rng) + uniform(&mut rng) - 1.0).collect::<Vec<f64>>();
        let (x, off) = (column(), column());
        // A bend a line cannot follow: 78% of the spread is the curve's.
        let line: Vec<f64> = (0..200).map(|i| 1.9 * x[i] + off[i]).collect();
        let curve: Vec<f64> = (0..200).map(|i| 5.0 * x[i] * x[i] + 0.5 * off[i]).collect();
        let predictors = json!([{ "values": x }]);
        let of = |y: Vec<f64>| run(&asked(json!({ "predictors": predictors, "numbers": y }), &["linear", "quadratic"], 3, 1)).unwrap();
        found += usize::from(of(line)["candidates"][1]["beats"] == json!(true));
        let got = of(curve);
        told += usize::from(got["candidates"][1]["told"] == json!(true) && got["suggested"] == json!(2));
    }
    assert!(found >= 19 && told >= 19, "{found} and {told} of 20");
}

#[test]
fn a_model_that_adds_nothing_is_the_simpler_one() {
    let mut data = data(6, 40, 0, false);
    data["predictors"] = json!([data["predictors"][3]]);
    let got = run(&asked(data, &["linear", "interactions", "quadratic"], 5, 1)).unwrap();
    for at in [2, 3] {
        assert_eq!(got["candidates"][at]["status"], "same");
        assert_eq!(got["candidates"][at]["same"], "linear");
    }
}

/// With nothing to find, guessing is seldom beaten and then nothing is suggested.
#[test]
fn noise_is_seldom_sold_as_a_model() {
    let mut said = 0;
    for seed in 0..60u128 {
        let mut rng = NumpyRandom::new(1000 + seed);
        let mut column = |n: usize| (0..n).map(|_| uniform(&mut rng)).collect::<Vec<f64>>();
        let input =
            json!({ "predictors": [{ "values": column(60) }, { "values": column(60) }, { "values": column(60) }], "numbers": column(60) });
        let got = run(&asked(input, &["linear", "interactions", "quadratic", "tree"], 10, seed as u32)).unwrap();
        said += usize::from(!got["suggested"].is_null());
    }
    assert!(said <= 5, "{said} of 60");
}

#[test]
fn refusals() {
    let base = asked(data(1, 40, 0, false), &["linear"], 5, 1);
    let with = |key: &str, value: Value| {
        let mut input = base.clone();
        input[key] = value;
        run(&input).unwrap_err()
    };
    assert_eq!(with("predictors", json!([])), "Choose 1 to 50 predictors.");
    assert_eq!(with("candidates", json!([])), "Choose at least one kind of model to compare with guessing.");
    assert_eq!(with("folds", json!(2)), "Ask for 3 to 20 folds.");
    assert_eq!(with("folds", json!(21)), "Ask for 3 to 20 folds.");
    assert_eq!(with("measure", json!("wrong")), "Rank numbers by their error, and classes by the log loss or the share wrong.");
    assert_eq!(with("numbers", json!(vec![1.5; 40])), "Every value of the response is the same, so there is nothing to predict.");
    assert_eq!(with("groups", json!((0..40).map(|i| i % 4).collect::<Vec<_>>())), "There are 4 groups, too few for 5 folds.");
    assert!(with("alpha", json!(0.5)).starts_with("The level at which models are told apart"));
    let mut few = base.clone();
    few["numbers"] = json!((0..40).map(|i| if i < 9 { json!(i) } else { Value::Null }).collect::<Vec<_>>());
    assert!(run(&few).unwrap_err().starts_with("There are too few rows with a response and a predictor: 10 or more"));
    let mut gappy = asked(data(1, 40, 0, false), &["linear"], 5, 1);
    gappy["predictors"][0]["values"] = json!((0..40).map(|i| if i % 5 == 0 { json!(i) } else { Value::Null }).collect::<Vec<_>>());
    assert!(run(&gappy).unwrap_err().starts_with("There are too few rows with every predictor, which a regression needs"));
    gappy["candidates"] = json!(["tree"]);
    assert!(run(&gappy).is_ok());
}

/// What would take minutes is refused at once.
#[test]
fn too_much_work_is_refused() {
    let n = 60_000;
    let mut rng = NumpyRandom::new(3);
    let mut column = || (0..n).map(|_| uniform(&mut rng)).collect::<Vec<f64>>();
    let predictors: Vec<Value> = (0..5).map(|_| json!({ "values": column() })).collect();
    let input = json!({ "predictors": predictors, "numbers": column() });
    let start = std::time::Instant::now();
    let error = run(&asked(input, &ALL, 10, 1)).unwrap_err();
    assert!(error.starts_with("Comparing these models would take too long here."), "{error}");
    assert!(start.elapsed().as_secs() < 5);
}

/// Values near the largest and the smallest doubles, and a billion off.
#[test]
fn sizes() {
    let plain = run(&asked(data(12, 50, 0, false), &["linear", "quadratic", "tree"], 5, 2)).unwrap();
    for (scale, slack) in [(2f64.powi(900), 1e-9), (2f64.powi(-900), 1e-9)] {
        let mut input = asked(data(12, 50, 0, false), &["linear", "quadratic", "tree"], 5, 2);
        for v in input["numbers"].as_array_mut().unwrap() {
            if let Some(x) = v.as_f64() {
                *v = json!(x * scale);
            }
        }
        let got = run(&input).unwrap();
        for c in 0..4 {
            for key in ["t", "p"] {
                let (a, b) = (&got["candidates"][c]["best"][key], &plain["candidates"][c]["best"][key]);
                if let (Some(a), Some(b)) = (a.as_f64(), b.as_f64()) {
                    assert!((a - b).abs() <= slack * b.abs().max(1e-3), "{key}: {a} for {b}");
                }
            }
            let (a, b) = (got["candidates"][c]["loss"].as_f64().unwrap(), plain["candidates"][c]["loss"].as_f64().unwrap());
            assert!((a / scale - b).abs() <= slack * b, "{a} for {b}");
        }
    }
}

/// A few thousand damaged inputs: refused or answered, never a panic or a wait.
#[test]
fn damaged_inputs() {
    let mut rng = NumpyRandom::new(2026);
    let start = std::time::Instant::now();
    let (mut answered, mut refused) = (0, 0);
    for round in 0..3000u32 {
        let classes = [0, 2, 3][round as usize % 3];
        let n = 10 + rng.below(30) as usize;
        let mut kinds: Vec<&str> = ALL[..4].iter().copied().filter(|_| rng.below(2) == 0).collect();
        if round % 40 == 0 {
            kinds.push(ALL[4 + rng.below(2) as usize]);
        }
        let mut input = asked(data(u128::from(round), n, classes, rng.below(2) == 0), &kinds, 3 + rng.below(5) as usize, round);
        for _ in 0..rng.below(4) {
            let column = rng.below(5) as usize;
            let row = rng.below(n as u64) as usize;
            let odd = [
                json!(1e300),
                json!(-1e300),
                json!(1e-300),
                json!(0),
                json!(-0.0),
                Value::Null,
                json!(1e301),
                json!("x"),
                json!(7),
                json!(5e-324),
            ][rng.below(10) as usize]
                .clone();
            match rng.below(8) {
                0 if classes == 0 => input["numbers"][row] = odd,
                0 | 1 if classes > 0 => input["classes"][row] = odd,
                2..=4 if column < 3 => input["predictors"][column]["values"][row] = odd,
                2..=4 => input["predictors"][3]["codes"][row] = odd,
                5 if column < 3 => input["predictors"][column]["values"] = json!(vec![odd; n]),
                6 => input["groups"] = json!((0..n).map(|i| i / 3).collect::<Vec<_>>()),
                _ => {
                    let key = ["folds", "alpha", "seed", "measure", "classCount", "candidates", "groups"][rng.below(7) as usize];
                    input[key] = odd;
                }
            }
        }
        match run(&input) {
            Ok(_) => answered += 1,
            Err(_) => refused += 1,
        }
    }
    assert!(answered > 500 && refused > 300, "{answered} answered, {refused} refused");
    println!("{answered} answered, {refused} refused in {:?}", start.elapsed());
}
