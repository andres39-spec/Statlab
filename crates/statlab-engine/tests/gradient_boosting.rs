//! Gradient boosting (P12) against scripts/references/gradientBoosting.py: every number of its cases,
//! the published example of Friedman's first function, the edges and a few thousand damaged inputs.

use serde_json::{Value, json};
use statlab_engine::run;

const COMMAND: &str = "stat.predictive.gradient-boosting";

fn references() -> Value {
    serde_json::from_str(include_str!("../../../src/analyses/references/gradient-boosting.json")).unwrap()
}

fn solve(input: &Value) -> Result<Value, String> {
    run(COMMAND, &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|error| error.to_string())
}

/// Every number the reference has, in the engine's own, within `within` of itself or of `size`.
fn same(ours: &Value, theirs: &Value, size: f64, within: f64, at: &str) {
    match theirs {
        Value::Object(fields) => {
            for (name, field) in fields {
                // The fall over its standard error, where both are all but nothing.
                let within = if name == "ratio" || name == "share" { within * 100.0 } else { within };
                let size = match name.as_str() {
                    "relative" => 100.0,
                    "share" | "wrong" | "area" | "logLoss" => 1.0,
                    "at" | "of" => 0.0,
                    _ => size,
                };
                same(&ours[name], field, size, within, &format!("{at}.{name}"));
            }
        }
        Value::Array(items) => {
            assert_eq!(ours.as_array().map(Vec::len), Some(items.len()), "{at}");
            for (i, item) in items.iter().enumerate() {
                same(&ours[i], item, size, within, &format!("{at}[{i}]"));
            }
        }
        Value::Number(b) => {
            let (a, b) = (ours.as_f64().unwrap_or_else(|| panic!("{at}: {ours}")), b.as_f64().unwrap());
            assert!((a - b).abs() <= within * b.abs().max(size), "{at}: {a} against {b}");
        }
        _ => assert_eq!(ours, theirs, "{at}"),
    }
}

/// The size of the response's numbers: their spread, since the mean carries the values' own rounding.
fn size(case: &Value) -> f64 {
    let Some(values) = case["response"]["values"].as_array() else { return 1.0 };
    let known: Vec<f64> = values.iter().filter_map(Value::as_f64).collect();
    known.iter().copied().fold(f64::MIN, f64::max) - known.iter().copied().fold(f64::MAX, f64::min)
}

#[test]
fn every_reference_case() {
    for case in references()["cases"].as_array().unwrap() {
        let out = solve(case).unwrap_or_else(|error| panic!("{}: {error}", case["name"]));
        let mut expected = case["expected"].clone();
        let fields = expected.as_object_mut().unwrap();
        fields.remove("agrees");
        fields.remove("bounded");
        same(&out, &expected, size(case), 2e-12, case["name"].as_str().unwrap());
    }
}

fn settings() -> Value {
    json!({ "trees": 20, "rate": 0.1, "limit": "depth", "size": 3, "minLeaf": 2, "sample": 0.5, "tries": null, "choose": true,
            "validation": "folds", "folds": 3, "held": 0.3, "prior": "data", "seed": 1 })
}

fn with(response: Value, predictors: Value, other: Value) -> Value {
    let mut input = settings();
    input["response"] = response;
    input["predictors"] = predictors;
    for (name, value) in other.as_object().unwrap() {
        input[name] = value.clone();
    }
    input
}

/// scikit-learn's own example: 100 trees of one question, a learning rate of 0.1, 200 rows learned
/// from and 1,000 judged.
#[test]
fn friedmans_first_function() {
    let reference = references()["friedman"].clone();
    let y = reference["y"].as_array().unwrap();
    let learn = reference["learn"].as_u64().unwrap() as usize;
    let mut shown = y.clone();
    shown[learn..].fill(json!(null));
    let predictors: Vec<Value> = reference["x"].as_array().unwrap().iter().map(|x| json!({ "values": x })).collect();
    let out = solve(&with(
        json!({ "values": shown }),
        json!(predictors),
        json!({ "trees": 100, "size": 1, "minLeaf": 1, "sample": 1.0, "choose": false, "validation": "none" }),
    ))
    .unwrap();
    let predicted = out["predicted"].as_array().unwrap();
    assert_eq!(predicted.len(), 1000);
    let mse = predicted
        .iter()
        .map(|p| (p["fit"].as_f64().unwrap() - y[p["row"].as_u64().unwrap() as usize].as_f64().unwrap()).powi(2))
        .sum::<f64>()
        / 1000.0;
    assert!((mse - reference["mse"].as_f64().unwrap()).abs() < 1e-9, "{mse}");
    assert_eq!((mse * 1000.0).round(), 5009.0);
}

fn noise(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    (*seed >> 11) as f64 / (1u64 << 53) as f64
}

/// A response that steps up with the first of three predictors, the last with levels.
fn plain(n: usize, seed: u64) -> (Vec<f64>, Value) {
    let mut at = seed;
    let a: Vec<f64> = (0..n).map(|_| (noise(&mut at) * 100.0).round() / 10.0).collect();
    let b: Vec<f64> = (0..n).map(|_| (noise(&mut at) * 100.0).round()).collect();
    let c: Vec<u32> = (0..n).map(|_| (noise(&mut at) * 4.0) as u32).collect();
    let y = (0..n).map(|i| 3.0 * f64::from(a[i] > 5.0) + 0.01 * b[i] + noise(&mut at)).collect();
    (y, json!([{ "values": a }, { "values": b }, { "codes": c, "levels": 4 }]))
}

fn refused(input: &Value, part: &str) {
    let error = solve(input).expect_err(part);
    assert!(error.contains(part), "{error}");
}

#[test]
fn what_it_refuses() {
    let (y, x) = plain(30, 5);
    let values = json!({ "values": y });
    let one = |other: Value| with(values.clone(), x.clone(), other);
    refused(&with(json!({ "values": vec![2.5; 30] }), x.clone(), json!({})), "the same in every row");
    refused(&with(json!({ "values": &y[..9] }), x.clone(), json!({})), "at least 10 rows");
    refused(
        &with(values.clone(), json!([{ "values": vec![1.0; 30] }, { "codes": vec![2; 30], "levels": 3 }]), json!({})),
        "No predictor changes",
    );
    refused(&with(values.clone(), json!([]), json!({})), "Choose 1 to 50 predictors");
    refused(&one(json!({ "trees": 0 })), "1 to 5000 trees");
    refused(&one(json!({ "rate": 0.0 })), "learning rate");
    refused(&one(json!({ "rate": 1.5 })), "learning rate");
    refused(&one(json!({ "size": 11 })), "questions deep");
    refused(&one(json!({ "limit": "leaves", "size": 1 })), "leaves");
    refused(&one(json!({ "minLeaf": 0 })), "at least 1 row");
    refused(&one(json!({ "sample": 0.05 })), "between 0.1 and 1");
    refused(&one(json!({ "tries": 4 })), "Each split may try");
    refused(&one(json!({ "held": 0.9 })), "held out must be");
    refused(&one(json!({ "folds": 2 })), "3 to 20 folds");
    refused(&one(json!({ "validation": "none" })), "needs rows that were not learned from");
    refused(&one(json!({ "validation": "other" })), "not ones this command takes");
    refused(&one(json!({ "groups": (0..30).map(|i| i % 2).collect::<Vec<_>>() })), "3 folds need at least as many groups: there are 2.");
    refused(&one(json!({ "validation": "held", "groups": (0..30).map(|i| i % 2).collect::<Vec<_>>() })), "at least 3 groups");
    let mut far = y.clone();
    far[3] = 1e305;
    refused(&with(json!({ "values": far }), x.clone(), json!({})), "too large");
    let mut codes = vec![0; 30];
    codes[4] = 1;
    refused(&with(json!({ "codes": codes, "names": ["good", "leaks"] }), x.clone(), json!({})), "leaks has 1");
    refused(&with(json!({ "codes": codes, "names": ["good"] }), x.clone(), json!({})), "2 to 10 classes");
    let (y, x) = plain(5000, 6);
    refused(&with(json!({ "values": y }), x, json!({ "trees": 5000, "folds": 20, "size": 10 })), "too much work");
}

/// Two classes a question tells apart without a miss: leaves of one class, whose best step is without
/// end, stay bounded, and the more trees the surer.
#[test]
fn classes_told_apart_exactly() {
    let x: Vec<f64> = (0..40).map(f64::from).collect();
    let codes: Vec<u32> = (0..40).map(|i| u32::from(i >= 20)).collect();
    let out = solve(&with(
        json!({ "codes": codes, "names": ["a", "b"] }),
        json!([{ "values": x }]),
        json!({ "trees": 500, "rate": 1.0, "choose": false, "sample": 1.0 }),
    ))
    .unwrap();
    assert_eq!(out["own"]["wrong"], json!(0.0));
    let first = out["fits"][0][0].as_f64().unwrap();
    assert!(first > 0.999 && first <= 1.0 && out["own"]["logLoss"].as_f64().unwrap() >= 0.0);
    assert!(out["curve"]["held"].as_array().unwrap().iter().all(|v| v.as_f64().is_some_and(f64::is_finite)));
}

/// Where nothing tells anything, the model says so: no better than the simple guess.
#[test]
fn noise_beats_no_guess() {
    let mut beaten = 0;
    for seed in 0..20 {
        let mut at = 77 + seed;
        let y: Vec<f64> = (0..60).map(|_| noise(&mut at)).collect();
        let x: Vec<Value> = (0..4).map(|_| json!({ "values": (0..60).map(|_| noise(&mut at)).collect::<Vec<_>>() })).collect();
        let out = solve(&with(json!({ "values": y }), json!(x), json!({ "folds": 5, "seed": seed }))).unwrap();
        beaten += usize::from(out["held"]["beats"] == json!(true));
    }
    assert!(beaten <= 1, "{beaten} of 20");
}

/// Eight predictors of pure noise in 15 groups that share their luck: whole groups judge, so neither the
/// model nor a predictor is said to tell anything more often than it should.
#[test]
fn groups_that_share_their_luck_tell_nothing() {
    let (mut beats, mut tells) = (0, 0);
    for seed in 0..40u64 {
        let mut at = 4000 + seed;
        let shared = |at: &mut u64| {
            let of: Vec<f64> = (0..15).map(|_| noise(at)).collect();
            (0..90).map(|i| of[i / 6] + 0.2 * noise(at)).collect::<Vec<f64>>()
        };
        let y = shared(&mut at);
        let x: Vec<Value> = (0..8).map(|_| json!({ "values": shared(&mut at) })).collect();
        let groups: Vec<usize> = (0..90).map(|i| i / 6).collect();
        let out = solve(&with(json!({ "values": y }), json!(x), json!({ "seed": seed, "groups": groups }))).unwrap();
        beats += usize::from(out["held"]["beats"] == json!(true));
        tells += usize::from(out["importance"].as_array().unwrap().iter().any(|own| own["shuffled"]["tells"] == json!(true)));
    }
    assert!(beats <= 3 && tells <= 4, "the model in {beats} of 40, a predictor in {tells}");
}

/// Two predictors work together only when trees that cannot join them do worse on the same rows: never in
/// sums of what each does alone, always where one counts only past a value of the other.
#[test]
fn a_pair_works_together_only_when_it_does() {
    for classes in [false, true] {
        let mut together = [0, 0];
        for seed in 0..12u64 {
            for (joint, together) in together.iter_mut().enumerate() {
                let mut at = 9000 + seed;
                let x: Vec<Vec<f64>> = (0..2).map(|_| (0..240).map(|_| noise(&mut at)).collect()).collect();
                let score = |i: usize| {
                    let (a, b) = (x[0][i], x[1][i]);
                    match joint {
                        0 => 2.0 * f64::from(u8::from(a > 0.5)) + 3.0 * b * b,
                        // On the scale of the log-odds a pair that must both be high still adds up; one that
                        // turns the other's effect round does not.
                        _ if classes => 4.0 * f64::from(u8::from((a > 0.4) == (b > 0.6))),
                        _ => 4.0 * f64::from(u8::from(a > 0.4 && b > 0.4)),
                    }
                };
                let y: Vec<f64> = (0..240).map(|i| score(i) + 0.8 * noise(&mut at)).collect();
                let response = if classes {
                    json!({ "codes": y.iter().map(|&v| u32::from(v > 2.4)).collect::<Vec<_>>(), "names": ["no", "yes"] })
                } else {
                    json!({ "values": y })
                };
                let x: Vec<Value> = x.iter().map(|x| json!({ "values": x })).collect();
                let other = json!({ "seed": seed, "trees": 60, "minLeaf": 5 });
                let out = solve(&with(response, json!(x), other)).unwrap();
                *together += usize::from(out["pair"]["alone"]["together"] == json!(true));
            }
        }
        assert!(together[0] <= 1 && together[1] >= 10, "classes {classes}: {together:?} of 12");
    }
}

/// A chance all but 0 given to what happened counts as 1/(2n) and is told; it cannot make the model beat
/// the guess when its chances as they are would lose to it.
#[test]
fn chances_too_sure_are_told() {
    // Leaves of a row or two, a full step each: sure of everything, and wrong one time in twenty.
    let codes: Vec<u32> = (0..200).map(|i| u32::from((i * 7) % 200 >= 100) ^ u32::from(i % 20 == 7)).collect();
    let x: Vec<f64> = (0..200).map(|i| f64::from((i * 7) % 200)).collect();
    let input = with(
        json!({ "codes": codes, "names": ["a", "b"] }),
        json!([{ "values": x }]),
        json!({ "trees": 1000, "rate": 1.0, "choose": false, "sample": 1.0, "minLeaf": 1 }),
    );
    let held = &solve(&input).unwrap()["held"];
    let (capped, guess) = (&held["capped"], held["guess"]["logLoss"].as_f64().unwrap());
    assert!(capped["rows"].as_u64().unwrap() >= 5 && capped["loss"].as_f64().unwrap() > guess, "{capped} against {guess}");
    assert!(held["model"]["logLoss"].as_f64().unwrap() < capped["loss"].as_f64().unwrap());
    assert_eq!(held["beats"], json!(false));
}

/// Shifted and scaled responses give the same model.
#[test]
fn the_same_whatever_the_units() {
    let (y, x) = plain(60, 9);
    let y: Vec<f64> = y.iter().map(|v| (v * 1024.0).round() / 1024.0).collect();
    let base = solve(&with(json!({ "values": y }), x.clone(), json!({}))).unwrap();
    for (scale, off) in [(1.0, 1e9), (2f64.powi(500), 0.0), (2f64.powi(-500), 0.0)] {
        let moved: Vec<f64> = y.iter().map(|v| v * scale + off).collect();
        let out = solve(&with(json!({ "values": moved }), x.clone(), json!({}))).unwrap();
        assert_eq!(out["trees"], base["trees"], "{scale} {off}");
        for (a, b) in out["held"]["fits"].as_array().unwrap().iter().zip(base["held"]["fits"].as_array().unwrap()) {
            let (a, b) = ((a.as_f64().unwrap() - off) / scale, b.as_f64().unwrap());
            let within = if off == 0.0 { 1e-12 } else { 3e-7 };
            assert!((a - b).abs() < within, "{a} against {b} at {scale} {off}");
        }
        let (a, b) = (out["held"]["model"]["rmse"].as_f64().unwrap() / scale.abs(), base["held"]["model"]["rmse"].as_f64().unwrap());
        assert!((a - b).abs() < 1e-10 * b, "{a} against {b}");
    }
}

fn finite(value: &Value, at: &str) {
    match value {
        Value::Array(items) => items.iter().for_each(|item| finite(item, at)),
        Value::Object(fields) => fields.iter().for_each(|(name, item)| finite(item, name)),
        Value::Null => assert!(
            matches!(
                at,
                "groups"
                    | "folds"
                    | "judging"
                    | "choosing"
                    | "held"
                    | "curve"
                    | "each"
                    | "pair"
                    | "drawn"
                    | "roc"
                    | "r2"
                    | "ratio"
                    | "area"
                    | "shuffled"
                    | "capped"
            ),
            "{at} is null"
        ),
        _ => {}
    }
}

/// Damaged inputs are refused or answered, never with a panic, a NaN or a long wait.
#[test]
fn damaged_inputs() {
    let mut at = 20261228;
    let mut draw = |n: usize| (noise(&mut at) * n as f64) as usize;
    let (mut answered, mut refused) = (0, 0);
    for round in 0..4000u64 {
        let n = 8 + draw(30);
        let (mut y, mut x) = plain(n, round);
        let odd = [0.0, -0.0, 1e308, -1e299, 1e-300, 5e-324, 1e16, 3.0, -7.0, 2.0, 1e9, -1e150];
        for _ in 0..draw(12).saturating_sub(8) {
            let i = draw(n);
            y[i] = odd[draw(odd.len())];
        }
        for _ in 0..draw(12) {
            let (p, i) = (draw(3), draw(n));
            if p == 2 {
                x[2]["codes"][i] = [json!(null), json!(3), json!(9)][draw(20).min(2) % (2 + usize::from(draw(30) == 0))].clone();
            } else {
                x[p]["values"][i] = if draw(2) == 0 { json!(null) } else { json!(odd[draw(odd.len())]) };
            }
        }
        let response = match draw(4) {
            0 | 1 => {
                let mut shown = json!(y);
                for _ in 0..draw(5) {
                    shown[draw(n)] = json!(null);
                }
                json!({ "values": shown })
            }
            2 => json!({ "codes": y.iter().map(|&v| u32::from(v > 1.7)).collect::<Vec<_>>(), "names": ["no", "yes"] }),
            _ => {
                let codes: Vec<Value> = (0..n).map(|_| [json!(0), json!(1), json!(2), json!(null)][draw(4)].clone()).collect();
                json!({ "codes": codes, "names": ["a", "b", "c"] })
            }
        };
        let pick = |list: &[Value], k: usize| list[k % list.len()].clone();
        let mut input = with(
            response,
            x,
            json!({
                "trees": pick(&[json!(1), json!(5), json!(12), json!(12)], draw(4)),
                "rate": pick(&[json!(0.1), json!(1.0), json!(0.001), json!(0.5)], draw(4)),
                "limit": pick(&[json!("depth"), json!("leaves")], draw(2)),
                "size": 1 + draw(8),
                "minLeaf": 1 + draw(6),
                "sample": pick(&[json!(1.0), json!(0.5), json!(0.1)], draw(3)),
                "tries": pick(&[json!(null), json!(1), json!(2)], draw(3)),
                "choose": draw(3) > 0,
                "validation": pick(&[json!("folds"), json!("held"), json!("auto"), json!("none")], draw(4)),
                "folds": 2 + draw(8),
                "held": pick(&[json!(0.3), json!(0.05), json!(0.8)], draw(3)),
                "prior": pick(&[json!("data"), json!("equal")], draw(2)),
                "seed": round,
            }),
        );
        if draw(4) == 0 {
            input["groups"] = json!((0..n).map(|_| if draw(20) == 0 { json!(null) } else { json!(draw(6)) }).collect::<Vec<_>>());
        }
        match solve(&input) {
            Ok(out) => {
                answered += 1;
                finite(&out, "");
            }
            Err(_) => refused += 1,
        }
    }
    assert!(answered > 1000 && refused > 200, "{answered} answered, {refused} refused");
}

/// The largest runs allowed, by hand: cargo test --release … -- --ignored --nocapture.
#[test]
#[ignore = "timings"]
fn timings() {
    for (n, other) in [
        (200, json!({ "trees": 300, "folds": 5 })),
        (1000, json!({ "trees": 300, "folds": 5 })),
        (2000, json!({ "trees": 300, "folds": 5 })),
        (2000, json!({ "trees": 300, "folds": 5, "sample": 1.0 })),
        (20000, json!({ "trees": 300, "validation": "held" })),
        (100000, json!({ "trees": 300, "validation": "held" })),
    ] {
        let (y, x) = plain(n, 3);
        let mut columns = x.as_array().unwrap().clone();
        for k in 0..5 {
            columns.push(plain(n, 10 + k).1[1].clone());
        }
        let input = with(json!({ "values": y }), json!(columns), other.clone());
        let start = std::time::Instant::now();
        let out = solve(&input);
        println!("{n} {other} {:?} {:?}", start.elapsed(), out.map(|o| o["trees"].clone()));
    }
}

/// The Learn article's 60 pouches, read from the article itself, and the numbers it prints.
#[test]
fn the_learn_article() {
    for language in ["en", "es"] {
        let path = format!("{}/../../content/learn/{language}/gradient-boosting.md", env!("CARGO_MANIFEST_DIR"));
        let article = std::fs::read_to_string(path).unwrap();
        let block = article.split("```\n").find(|part| part.starts_with("187 1.2")).unwrap();
        let numbers: Vec<f64> = block.split_whitespace().map(|word| word.parse().unwrap()).collect();
        assert_eq!(numbers.len(), 240);
        let column = |k: usize, more: [Option<f64>; 2]| -> Value {
            json!(numbers.iter().skip(k).step_by(4).copied().map(Some).chain(more).collect::<Vec<_>>())
        };
        let response = json!({ "values": column(3, [None, None]) });
        let predictors = json!([
            { "values": column(0, [Some(165.0), Some(195.0)]) }, { "values": column(1, [Some(1.0), Some(1.4)]) },
            { "values": column(2, [Some(3.0), Some(2.0)]) },
        ]);
        let run = |other: Value| {
            let mut settings = json!({ "trees": 300, "minLeaf": 5, "sample": 0.5, "folds": 5, "validation": "auto" });
            settings.as_object_mut().unwrap().extend(other.as_object().unwrap().clone());
            solve(&with(response.clone(), predictors.clone(), settings)).unwrap()
        };
        let says = |text: &str| assert!(article.contains(text), "{text} is not in the {language} article");
        let print = |value: &Value, places: usize| format!("{:.places$}", value.as_f64().unwrap());

        // One question by hand.
        let one = run(json!({ "trees": 1, "size": 1, "sample": 1, "choose": false, "validation": "none" }));
        let mut fits: Vec<String> = one["fits"].as_array().unwrap().iter().map(|fit| print(fit, 2)).collect();
        fits.sort();
        assert_eq!((fits.iter().filter(|fit| *fit == "12.28").count(), fits.iter().filter(|fit| *fit == "13.35").count()), (18, 42));
        says("− 0.75 = 12.28 N");
        says("+ 0.32 = 13.35 N");

        // The four learning rates, in the table and in the chart.
        for rate in [0.05, 0.1, 0.5, 1.0] {
            let out = run(json!({ "rate": rate }));
            let held = &out["curve"]["held"];
            let chosen = out["trees"]["chosen"].as_u64().unwrap() as usize;
            let cells: Vec<String> = [10, 50, 100, 200, 300].iter().map(|&k| print(&held[k], 2)).collect();
            let name = if rate == 1.0 { "1.0".to_owned() } else { rate.to_string() };
            says(&format!("| {name} | {} | {} ({chosen}) |", cells.join(" | "), print(&held[chosen], 2)));
            let line: Vec<String> = [0, 5, 10, 25, 50, 75, 100, 150, 200, 250, 300]
                .iter()
                .map(|&k| {
                    let thousandths: f64 = print(&held[k], 3).parse().unwrap();
                    thousandths.to_string()
                })
                .collect();
            says(&format!("\"name\": \"η = {name}\", \"y\": [{}]", line.join(", ")));
        }

        // The usual settings.
        let out = run(json!({}));
        assert_eq!(out["trees"]["chosen"], 240);
        let learned = &out["curve"]["learned"];
        assert_eq!([50, 240, 300].map(|k| print(&learned[k], 2)), ["1.81", "0.88", "0.75"]);
        let (model, guess) = (&out["held"]["model"], &out["held"]["guess"]);
        says(&format!(
            "{} N (R² {:.2}%, MAE {} N)",
            print(&model["rmse"], 2),
            100.0 * model["r2"].as_f64().unwrap(),
            print(&model["mae"], 2)
        ));
        assert_eq!((print(&guess["rmse"], 2), print(&out["own"]["rmse"], 2)), ("6.36".to_owned(), "0.70".to_owned()));
        assert_eq!(out["held"]["beats"], true);
        let importance = |j: usize| {
            let one = &out["importance"][j];
            (print(&one["relative"], 1), print(&one["shuffled"]["loss"], 2), one["shuffled"]["tells"] == true)
        };
        assert_eq!(importance(0), ("100.0".to_owned(), "7.73".to_owned(), true));
        assert_eq!(importance(1), ("28.8".to_owned(), "5.29".to_owned(), true));
        assert_eq!(importance(2), ("6.6".to_owned(), "2.65".to_owned(), false));
        assert_eq!(format!("{:.1}", 100.0 * out["pair"]["pairs"][0]["share"].as_f64().unwrap()), "7.6");
        let alone = &out["pair"]["alone"];
        assert_eq!(alone["together"], true);
        says(&format!("{} N", print(&alone["loss"], 2)));
        says(&format!("p = {}", print(&alone["p"], 3)));
        assert_eq!((print(&out["predicted"][0]["fit"], 1), print(&out["predicted"][1]["fit"], 1)), ("16.4".to_owned(), "14.4".to_owned()));
        assert_eq!((&out["predicted"][0]["beyond"], &out["predicted"][1]["beyond"]), (&json!([]), &json!([0])));

        // Another seed, and shallower trees.
        let rmse = |other: Value| print(&run(other)["held"]["model"]["rmse"], 2);
        assert_eq!(rmse(json!({ "seed": 2 })), "3.18");
        assert_eq!((rmse(json!({ "size": 1 })), rmse(json!({ "size": 2 }))), ("3.39".to_owned(), "2.97".to_owned()));
    }
}
