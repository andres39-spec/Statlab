//! The general linear model's comparisons of a factor's fitted means with a control's (Dunnett's)
//! against scripts/references/glmDunnett.py (mpmath at 40 digits, its correlations from the
//! covariances themselves and SciPy's multivariate t beside it); against one-way ANOVA's own where
//! the model is one factor; where no exact answer exists; and the edges.

use serde_json::{Value, json};
use statlab_engine::run;

fn glm(input: &Value) -> Result<Value, String> {
    run("stat.anova.glm", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

fn close(a: &Value, b: &Value, share: f64, scale: f64, what: &str) {
    match (a.as_f64(), b.as_f64()) {
        (Some(a), Some(b)) => assert!((a - b).abs() <= share * b.abs().max(scale), "{what}: {a} against {b}"),
        _ => assert_eq!(a, b, "{what}"),
    }
}

#[test]
fn comparisons_agree_with_the_references() {
    let path = format!("{}/../../src/analyses/references/glm-dunnett.json", env!("CARGO_MANIFEST_DIR"));
    let references: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let cases = references["cases"].as_array().unwrap();
    assert!(cases.len() >= 12);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let (found, expected) = (&glm(&case["input"]).unwrap()["dunnett"], &case["output"]);
        for key in ["term", "factor", "exact"] {
            assert_eq!(found[key], expected[key], "{name}: {key}");
        }
        close(&found["critical"], &expected["critical"], 1e-13, 0.0, &format!("{name}: critical"));
        close(&found["confidence"], &expected["confidence"], 1e-13, 0.0, &format!("{name}: confidence"));
        let pairs = found["pairs"].as_array().unwrap();
        assert_eq!(pairs.len(), expected["pairs"].as_array().unwrap().len(), "{name}");
        for (pair, reference) in pairs.iter().zip(expected["pairs"].as_array().unwrap()) {
            assert_eq!((&pair["i"], &pair["j"]), (&reference["i"], &reference["j"]), "{name}");
            // An interval's end is the difference and the half-width, which may cancel.
            let size = ["diff", "lower", "upper"].iter().filter_map(|key| reference[*key].as_f64()).map(f64::abs).fold(0.0, f64::max);
            for key in ["diff", "se", "lower", "upper", "t"] {
                close(&pair[key], &reference[key], 1e-13, size, &format!("{name}: {} {key}", pair["j"]));
            }
            close(&pair["p"], &reference["p"], 1e-12, 0.0, &format!("{name}: {} p", pair["j"]));
        }
    }
}

/// One factor's rows from its levels' values.
fn stacked(levels: &[Vec<f64>]) -> Value {
    let codes: Vec<usize> = levels.iter().enumerate().flat_map(|(i, values)| vec![i; values.len()]).collect();
    let names: Vec<String> = (0..levels.len()).map(|i| format!("L{i}")).collect();
    json!({ "y": levels.concat(), "categorical": [{ "levels": names, "codes": codes }], "terms": [[0]] })
}

/// With one factor alone they are one-way ANOVA's, whatever the sizes.
#[test]
fn one_factor_is_one_way_anova() {
    let levels: Vec<Vec<f64>> =
        (0..9).map(|i| (0..2 + (5 * i) % 7).map(|j| f64::from((7 * i + 11 * j) % 13) * 0.3 + 0.4 * f64::from(i)).collect()).collect();
    for alternative in ["not-equal", "greater", "less"] {
        for control in [0, 4] {
            let given = json!({ "levels": levels, "equalVariances": true, "level": 0.9, "comparisons": ["dunnett"],
                "control": control, "alternative": alternative });
            let one_way: Value = serde_json::from_str(&run("stat.anova.one-way", &given.to_string()).unwrap()).unwrap();
            let one_way = &one_way["comparisons"][0];
            let mut input = stacked(&levels);
            input["level"] = json!(0.9);
            input["control"] = json!({ "factor": 0, "level": control, "alternative": alternative });
            let model = &glm(&input).unwrap()["dunnett"];
            assert_eq!(model["exact"], true);
            close(&model["critical"], &one_way["critical"], 1e-13, 0.0, "critical");
            for (a, b) in model["pairs"].as_array().unwrap().iter().zip(one_way["pairs"].as_array().unwrap()) {
                for (key, other, scale) in
                    [("diff", "diff", 1.0), ("se", "se", 0.0), ("lower", "lower", 1.0), ("upper", "upper", 1.0), ("t", "T", 1.0)]
                {
                    close(&a[key], &b[other], 1e-12, scale, key);
                }
                close(&a["p"], &b["p"], 1e-12, 0.0, "p");
            }
        }
    }
}

/// The Learn article's 18 brackets, to every digit it prints: suppliers B and C against A, with the
/// oven and the glass content in the model.
#[test]
fn the_learn_articles_brackets() {
    let glass = [30.0, 25.4, 28.4, 27.4, 28.5, 28.8, 29.5, 31.3, 30.6, 31.3, 28.2, 28.6, 28.7, 28.3, 27.9, 31.1, 32.0, 31.3];
    let strength =
        [123.4, 107.3, 116.7, 116.8, 122.1, 120.9, 120.6, 127.5, 128.2, 121.9, 112.6, 120.3, 116.8, 116.8, 118.0, 124.0, 125.7, 124.7];
    let input = json!({
        "y": strength, "continuous": [glass], "terms": [[0], [1], [2]],
        "categorical": [
            { "levels": ["1", "2"], "codes": [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1] },
            { "levels": ["A", "B", "C"], "codes": [0, 0, 0, 0, 1, 1, 2, 2, 2, 0, 0, 1, 1, 1, 1, 2, 2, 2] },
        ],
        "control": { "factor": 1, "level": 0 },
    });
    let dunnett = glm(&input).unwrap()["dunnett"].clone();
    let shown = |value: &Value, places: usize| format!("{:.places$}", value.as_f64().unwrap());
    assert_eq!(shown(&dunnett["critical"], 3), "2.500");
    for (pair, printed) in
        [["3.88", "0.97", "1.47", "6.30", "4.02", "0.003"], ["1.61", "1.24", "-1.48", "4.71", "1.30", "0.366"]].iter().enumerate()
    {
        for (key, digits) in ["diff", "se", "lower", "upper", "t", "p"].iter().zip(printed) {
            assert_eq!(shown(&dunnett["pairs"][pair][*key], digits.split('.').nth(1).unwrap().len()), *digits, "{key}");
        }
    }
}

/// Five levels whose covariate leans differently in each: no exact answer, so none is given and
/// the rest stays as it was. Three always have one two-sided; one-sided, not with a negative
/// correlation, as when the control sits between the others.
#[test]
fn no_exact_answer_is_said() {
    let mut input = stacked(&[vec![1.0, 2.0, 1.5], vec![2.0, 3.5], vec![4.0, 4.4, 3.9], vec![2.2, 2.8], vec![3.1, 3.3, 2.6]]);
    input["continuous"] = json!([[1.0, 2.0, 4.0, 3.0, 5.5, 2.0, 2.5, 1.0, 7.0, 6.0, 3.0, 9.0, 4.5]]);
    input["terms"] = json!([[0], [1]]);
    input["means"] = json!(true);
    input["comparisons"] = json!(true);
    let before = glm(&input).unwrap();
    assert!(before.get("dunnett").is_none());
    input["control"] = json!({ "factor": 0, "level": 1 });
    let mut with = glm(&input).unwrap();
    assert_eq!(with["dunnett"], json!({ "term": 1, "factor": 0, "critical": null, "confidence": null, "exact": false, "pairs": [] }));
    with.as_object_mut().unwrap().remove("dunnett");
    assert_eq!(with, before);
    input["control"] = json!(null);
    assert_eq!(glm(&input).unwrap(), before);

    let mut input = stacked(&[vec![1.0, 2.0, 1.4], vec![2.0, 3.5, 2.9], vec![4.0, 4.4, 3.3]]);
    input["continuous"] = json!([[-10.0, -9.0, -11.5, 0.5, -0.5, 1.0, 10.0, 11.0, 9.5]]);
    input["terms"] = json!([[0], [1]]);
    for (alternative, exact) in [("not-equal", true), ("greater", false), ("less", false)] {
        input["control"] = json!({ "factor": 0, "level": 1, "alternative": alternative });
        let dunnett = &glm(&input).unwrap()["dunnett"];
        assert_eq!(dunnett["exact"], exact, "{alternative}");
        assert_eq!(dunnett["pairs"].as_array().unwrap().len(), if exact { 2 } else { 0 });
    }
}

#[test]
fn edges() {
    // An unknown factor or level is refused, and with a combination never run the means, and so their
    // comparisons, cannot be estimated.
    let two = stacked(&[vec![1.0, 2.0, 1.4], vec![2.0, 3.5, 2.9]]);
    for control in [json!({ "factor": 1, "level": 0 }), json!({ "factor": 0, "level": 2 })] {
        let mut input = two.clone();
        input["control"] = control;
        assert_eq!(glm(&input).unwrap_err(), "The control must be one of the levels of a factor.");
    }
    let empty = json!({ "y": [1.0, 2.0, 3.0, 4.5, 5.0, 6.2], "categorical": [{ "levels": ["a", "b"], "codes": [0, 0, 0, 1, 1, 1] },
        { "levels": ["x", "y"], "codes": [0, 1, 0, 0, 0, 0] }], "terms": [[0], [1], [0, 1]], "control": { "factor": 0, "level": 0 } });
    assert!(glm(&empty).unwrap().get("dunnett").is_none());
    // No spread: the differences, and no test of them.
    let mut flat = stacked(&[vec![2.0, 2.0], vec![3.0, 3.0], vec![5.0, 5.0]]);
    flat["control"] = json!({ "factor": 0, "level": 1 });
    let dunnett = &glm(&flat).unwrap()["dunnett"];
    assert_eq!((&dunnett["pairs"][0]["diff"], &dunnett["pairs"][1]["diff"]), (&json!(-1.0), &json!(2.0)));
    assert!(dunnett["pairs"][0]["p"].is_null() && dunnett["critical"].is_null());
    // The comparisons keep their digits at 2^±300.
    let levels = [vec![1.25, 2.5, 1.75, 2.0], vec![2.0, 3.5, 2.75], vec![4.0, 4.5]];
    let at = |power: i32| {
        let scaled: Vec<Vec<f64>> = levels.iter().map(|level| level.iter().map(|v| v * 2f64.powi(power)).collect()).collect();
        let mut input = stacked(&scaled);
        input["control"] = json!({ "factor": 0, "level": 0 });
        glm(&input).unwrap()["dunnett"].clone()
    };
    let (usual, large, small) = (at(0), at(300), at(-300));
    for (i, pair) in usual["pairs"].as_array().unwrap().iter().enumerate() {
        for key in ["t", "p"] {
            close(&large["pairs"][i][key], &pair[key], 1e-14, 0.0, key);
            close(&small["pairs"][i][key], &pair[key], 1e-14, 0.0, key);
        }
    }
}

/// The most levels a factor may have, unbalanced and beside another factor: answered in bounded time.
#[test]
fn fifty_levels() {
    let rows: Vec<(usize, usize)> = (0..50).flat_map(|a| (0..3 + a % 4).map(move |r| (a, r % 3))).collect();
    let mut input = json!({
        "y": rows.iter().enumerate().map(|(i, (a, b))| (*a as f64 * 0.37 + (i * 7 % 11) as f64 * 0.21 + *b as f64).round()).collect::<Vec<_>>(),
        "categorical": [
            { "levels": (0..50).map(|i| format!("L{i}")).collect::<Vec<_>>(), "codes": rows.iter().map(|r| r.0).collect::<Vec<_>>() },
            { "levels": ["x", "y", "z"], "codes": rows.iter().map(|r| r.1).collect::<Vec<_>>() },
        ],
        "terms": [[0]],
        "control": { "factor": 0, "level": 7 },
    });
    let started = std::time::Instant::now();
    let dunnett = &glm(&input).unwrap()["dunnett"];
    assert_eq!((&dunnett["exact"], dunnett["pairs"].as_array().unwrap().len()), (&json!(true), 49));
    input["terms"] = json!([[0], [1]]);
    assert_eq!(glm(&input).unwrap()["dunnett"]["exact"], false);
    println!("{:?}", started.elapsed());
}

/// Damaged inputs: a result or a refusal, never a panic, in bounded time.
#[test]
fn damaged_inputs_are_answered() {
    let mut state = 0x5EED_u64;
    let mut next = move |n: u64| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) % n
    };
    let odd =
        [json!(null), json!(0.0), json!(1e308), json!(-1e308), json!(5e-324), json!(1e9), json!("x"), json!(3.5), json!(-2), json!([1])];
    let mut exact = [0, 0];
    for _ in 0..3000 {
        let n = 3 + next(14);
        let levels = 1 + next(5);
        let mut wild = |usual: u64| if next(60) == 0 { odd[next(odd.len() as u64) as usize].clone() } else { json!(next(usual)) };
        let y: Vec<Value> = (0..n).map(|_| wild(9)).collect();
        let x: Vec<Value> = (0..n).map(|_| wild(7)).collect();
        let a: Vec<u64> = (0..n).map(|_| next(levels)).collect();
        let b: Vec<u64> = (0..n).map(|_| next(2)).collect();
        let (way, level) = (["not-equal", "greater", "less"][next(3) as usize], [0.95, 0.5, 0.999, 0.05][next(4) as usize]);
        let mut control = json!({ "factor": next(3), "level": next(5), "alternative": way });
        if next(20) == 0 {
            control[["factor", "level", "alternative"][next(3) as usize]] = odd[next(odd.len() as u64) as usize].clone();
        }
        let terms =
            [json!([[1]]), json!([[0], [1]]), json!([[1], [2]]), json!([[0], [1], [2], [1, 2]]), json!([[2]])][next(5) as usize].clone();
        let input = json!({
            "y": y, "continuous": [x], "terms": terms, "control": control, "level": level,
            "categorical": [
                { "levels": (0..levels).map(|i| i.to_string()).collect::<Vec<_>>(), "codes": a },
                { "levels": ["p", "q"], "codes": b },
            ],
        });
        let Ok(output) = glm(&input) else { continue };
        let Some(dunnett) = output.get("dunnett") else { continue };
        exact[usize::from(dunnett["exact"] == true)] += 1;
        for pair in dunnett["pairs"].as_array().unwrap() {
            assert!(pair["p"].as_f64().is_none_or(|p| (0.0..=1.0).contains(&p)), "{input}");
            if let (Some(lower), Some(upper)) = (pair["lower"].as_f64(), pair["upper"].as_f64()) {
                assert!(lower <= upper, "{input}");
            }
        }
    }
    assert!(exact[0] > 20 && exact[1] > 200, "{exact:?}");
}
