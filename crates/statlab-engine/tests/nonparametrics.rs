//! The 1-sample sign test, 1-sample Wilcoxon, Mann-Whitney, Kruskal-Wallis, Mood's median test,
//! Friedman test and runs test against scripts/references/nonparametricTests.py, which counts the
//! exact distributions in Python's integers, works the normal and chi-square tails with mpmath at
//! 30 digits, and checks the e-Handbook's wafer particle counts, investment firms and beam
//! deflections and Doksum's estimates on a table of solder voids: counts exactly, statistics within
//! a few units in their last place, and p-values and confidences within 1e-13 relatively.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/nonparametric-tests.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn agree(actual: &Value, expected: &Value, path: &str) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            let key = path.rsplit('.').next().unwrap_or("");
            // The exact distributions are counted in doubles, each count within about n units in
            // its last place; an interval's interpolation divides by a difference of two
            // confidences; the rest is rounded a few times.
            let relative = if key.ends_with('p') || key.ends_with('P') || key == "confidence" {
                1e-13 * (-e.log10() / 20.0).clamp(1.0, 20.0)
            } else {
                4e-15
            };
            // An interpolated end near 0 carries λ's error at the data's scale, about 1 (the sign
            // test's second interval, and Mood's intervals, which are those).
            let interpolated = path.contains("intervals[1]") || (path.contains("levels[") && (key == "lower" || key == "upper"));
            let floor = if interpolated { 1e-14 } else { 1e-300 };
            assert!((a - e).abs() <= relative * e.abs() + floor, "{path}: {a} against {e}");
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}");
            for (i, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{i}]"));
            }
        }
        (Value::Object(a), Value::Object(e)) => {
            assert_eq!(a.len(), e.len(), "{path}: {a:?} against {e:?}");
            for (key, e) in e {
                agree(&a[key], e, &format!("{path}.{key}"));
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

fn test(command: &str, input: &Value) -> Result<Value, String> {
    run(&format!("stat.nonparametrics.{command}"), &input.to_string())
        .map(|out| serde_json::from_str(&out).unwrap())
        .map_err(|e| e.to_string())
}

#[test]
fn every_reference_case() {
    let references = references();
    let cases = references["cases"].as_array().unwrap();
    assert!(cases.len() >= 60);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let out = test(case["command"].as_str().unwrap(), &case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        agree(&out, &case["expected"], name);
    }
}

#[test]
fn the_published_examples() {
    // The e-Handbook's wafer particle counts: rank sums 106 and 147, z = −1.346.
    let a = [0.55, 0.67, 0.43, 0.51, 0.48, 0.60, 0.71, 0.53, 0.44, 0.65, 0.75];
    let b = [0.49, 0.68, 0.59, 0.72, 0.67, 0.75, 0.65, 0.77, 0.62, 0.48, 0.59];
    let out =
        test("mann-whitney", &json!({ "first": a, "second": b, "hypothesized": 0.0, "alternative": "not-equal", "level": 0.95 })).unwrap();
    assert_eq!(out["statistic"], json!(106.0));
    // The investment firms: H = 13.678 on 3 degrees of freedom.
    let response = [4.2, 4.6, 3.9, 4.0, 3.3, 2.4, 2.6, 3.8, 2.8, 1.9, 2.4, 2.1, 2.7, 1.8, 3.5, 3.1, 3.7, 4.1, 4.4];
    let of = [0, 0, 0, 0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3];
    let out = test("kruskal-wallis", &json!({ "response": response, "factor": { "levels": 4, "of": of } })).unwrap();
    assert_eq!((out["h"].as_f64().unwrap() * 1000.0).round(), 13678.0);
    assert_eq!(out["df"], json!(3));
    let sums: Vec<f64> =
        out["levels"].as_array().unwrap().iter().map(|l| l["meanRank"].as_f64().unwrap() * l["N"].as_f64().unwrap()).collect();
    assert_eq!(sums, [65.0, 41.5, 17.5, 66.0]);
    // Doksum's treatment effects on voids (%) under three solder pastes on four boards, worked out
    // by hand in exact fractions: the mean of each paste's median differences, −0.05, −0.5167, 0.5667.
    let table = [[4.2, 3.1, 5.6, 2.8], [3.6, 2.9, 4.8, 2.5], [4.9, 3.8, 6.1, 3.0]];
    let response: Vec<f64> = table.iter().flatten().copied().collect();
    let treatment: Vec<usize> = (0..12).map(|i| i / 4).collect();
    let block: Vec<usize> = (0..12).map(|i| i % 4).collect();
    let out = test(
        "friedman",
        &json!({ "response": response, "treatment": { "levels": 3, "of": treatment }, "block": { "levels": 4, "of": block } }),
    )
    .unwrap();
    let grand = out["grandMedian"].as_f64().unwrap();
    let effects: Vec<f64> =
        out["treatments"].as_array().unwrap().iter().map(|t| ((t["median"].as_f64().unwrap() - grand) * 1e4).round() / 1e4).collect();
    assert_eq!(effects, [-0.05, -0.5167, 0.5667]);
}

#[test]
fn negative_zero_is_zero() {
    // −0.0 equals the hypothesized 0 and ties with 0.0, as its value does.
    let out =
        test("wilcoxon", &json!({ "samples": [[-0.0, 0.0, 1.0, -2.0, 3.0]], "median": 0.0, "alternative": "not-equal", "level": 0.9 }))
            .unwrap();
    assert_eq!(out["samples"][0]["nTest"], 3);
    assert_eq!(out["samples"][0]["statistic"], 4.0);
    let out = test("sign", &json!({ "samples": [[-0.0, 0.0, 1.0]], "median": 0.0, "alternative": "not-equal", "level": 0.9 })).unwrap();
    assert_eq!((out["samples"][0]["below"].clone(), out["samples"][0]["equal"].clone()), (json!(0), json!(2)));
    let out = test(
        "mann-whitney",
        &json!({ "first": [-0.0, 2.0], "second": [0.0, 1.0], "hypothesized": 0.0, "alternative": "not-equal", "level": 0.9 }),
    )
    .unwrap();
    assert_eq!(out["statistic"], 5.5);
}

#[test]
fn values_a_unit_apart_are_ranked_apart() {
    // 0.1 + 0.2 lies one unit in the last place above 0.3: above h, not equal to it.
    let out =
        test("wilcoxon", &json!({ "samples": [[0.30000000000000004, 0.4, 0.2]], "median": 0.3, "alternative": "greater", "level": 0.95 }))
            .unwrap();
    assert_eq!(out["samples"][0]["nTest"], json!(3));
    let out =
        test("sign", &json!({ "samples": [[0.30000000000000004, 0.3, 0.2]], "median": 0.3, "alternative": "greater", "level": 0.95 }))
            .unwrap();
    assert_eq!((&out["samples"][0]["below"], &out["samples"][0]["equal"], &out["samples"][0]["above"]), (&json!(1), &json!(1), &json!(1)));
}

#[test]
fn extreme_magnitudes_keep_their_estimates() {
    // Walsh averages and differences of values near the largest double would overflow unscaled.
    let big = f64::MAX / 2.0;
    let out =
        test("wilcoxon", &json!({ "samples": [[big, big * 1.5, big * 1.75]], "median": null, "alternative": "not-equal", "level": 0.9 }))
            .unwrap();
    // The six Walsh averages are 1, 1.25, 1.375, 1.5, 1.625 and 1.75 times big.
    assert_eq!(out["samples"][0]["median"].as_f64().unwrap(), big * 1.4375);
    // The differences are 1.25, 1.5, 1.5 and 1.75 times big; the middle two's sum would overflow.
    let out = test("mann-whitney", &json!({ "first": [big, big * 1.25], "second": [-big * 0.5, -big * 0.25], "hypothesized": 0.0, "alternative": "not-equal", "level": 0.9 })).unwrap();
    assert_eq!(out["estimate"].as_f64().unwrap(), big * 1.5);
    let tiny = 5e-324;
    let out =
        test("wilcoxon", &json!({ "samples": [[tiny, 3.0 * tiny, 5.0 * tiny]], "median": null, "alternative": "not-equal", "level": 0.9 }))
            .unwrap();
    assert_eq!(out["samples"][0]["median"].as_f64().unwrap(), 3.0 * tiny);
}

#[test]
fn errors() {
    assert!(test("sign", &json!({ "samples": [[1.0]], "median": 0.0, "alternative": "not-equal", "level": 0.3 })).is_err());
    assert!(test("sign", &json!({ "samples": [[null]], "median": 0.0, "alternative": "not-equal", "level": 0.95 })).is_err());
    assert!(test("kruskal-wallis", &json!({ "response": [1.0, 2.0], "factor": { "levels": 2, "of": [0, 0] } })).is_err());
    let duplicate = json!({ "response": [1.0, 2.0, 3.0, 4.0, 5.0], "treatment": { "levels": 2, "of": [0, 1, 0, 1, 1] }, "block": { "levels": 2, "of": [0, 0, 1, 1, 1] } });
    assert!(test("friedman", &duplicate).unwrap_err().contains("only one value"));
}

/// A response by the levels of a factor, one slice a level, as the engine takes them.
fn grouped(levels: &[&[f64]]) -> (Vec<f64>, Value) {
    let (mut response, mut of) = (Vec::new(), Vec::new());
    for (level, values) in levels.iter().enumerate() {
        response.extend_from_slice(values);
        of.extend(std::iter::repeat_n(level, values.len()));
    }
    (response, json!({ "levels": levels.len(), "of": of }))
}

/// `value` rounded as the article prints it, `decimals` after the point, is `printed`.
fn prints(value: &Value, decimals: i32, printed: f64) {
    let value = value.as_f64().unwrap();
    let scale = 10f64.powi(decimals);
    assert_eq!((value * scale).round() / scale, printed, "{value} printed with {decimals} decimals");
}

/// The worked examples of the Learn articles (content/learn/en/sign-test.md and the others), each
/// number as the article prints it.
#[test]
fn the_learn_articles_examples() {
    // The sign test: surface roughness against Ra 0.80 µm, H₁: η < 0.80.
    let ra = [0.62, 0.71, 0.58, 0.80, 0.66, 1.24, 0.69, 0.74, 0.55, 0.83, 0.63, 0.77, 0.68, 0.97, 0.60, 0.72];
    let out = test("sign", &json!({ "samples": [ra], "median": 0.8, "alternative": "less", "level": 0.95 })).unwrap();
    let sample = &out["samples"][0];
    assert_eq!((&sample["above"], &sample["below"], &sample["equal"]), (&json!(3), &json!(12), &json!(1)));
    prints(&sample["p"], 3, 0.018);
    prints(&sample["median"], 2, 0.70);
    let upper = &sample["intervals"][2];
    assert_eq!((upper["lower"].as_f64(), upper["upper"].as_f64()), (Some(0.62), Some(0.80)));
    prints(&(upper["confidence"].as_f64().unwrap() * 100.0).into(), 1, 97.9);
    prints(&(sample["intervals"][0]["confidence"].as_f64().unwrap() * 100.0).into(), 1, 92.3);

    // The Wilcoxon test: bottle volumes against 1,005 mL, two-sided; and the sign test beside it.
    let volumes = [1006.8, 1004.1, 1007.9, 1005.6, 1019.6, 1006.2, 1003.7, 1008.5, 1006.9, 1009.3, 1004.6, 1007.3];
    let out = test("wilcoxon", &json!({ "samples": [volumes], "median": 1005.0, "alternative": "not-equal", "level": 0.95 })).unwrap();
    let sample = &out["samples"][0];
    assert_eq!(sample["statistic"].as_f64(), Some(69.0));
    prints(&sample["p"], 3, 0.016);
    prints(&sample["normalP"], 3, 0.021);
    prints(&sample["median"], 2, 1006.78);
    prints(&sample["lower"], 2, 1005.40);
    prints(&sample["upper"], 2, 1008.90);
    prints(&(sample["confidence"].as_f64().unwrap() * 100.0).into(), 1, 95.8);
    let out = test("sign", &json!({ "samples": [volumes], "median": 1005.0, "alternative": "not-equal", "level": 0.95 })).unwrap();
    prints(&out["samples"][0]["p"], 3, 0.146);

    // Mann-Whitney: urgent turnaround times, night against day.
    let day = [38.0, 42.0, 35.0, 51.0, 40.0, 37.0, 45.0, 39.0, 48.0, 36.0, 41.0, 44.0];
    let night = [47.0, 52.0, 44.0, 63.0, 49.0, 58.0, 45.0, 71.0, 50.0, 46.0, 55.0];
    let out =
        test("mann-whitney", &json!({ "first": night, "second": day, "hypothesized": 0.0, "alternative": "not-equal", "level": 0.95 }))
            .unwrap();
    assert_eq!(out["statistic"].as_f64(), Some(186.0));
    assert_eq!((out["estimate"].as_f64(), out["lower"].as_f64(), out["upper"].as_f64()), (Some(10.0), Some(5.0), Some(17.0)));
    prints(&(out["confidence"].as_f64().unwrap() * 100.0).into(), 1, 95.6);
    prints(&out["adjustedP"], 4, 0.0010);
    prints(&out["p"], 5, 0.00037);

    // Kruskal-Wallis: capacitor leakage by supplier.
    let (response, factor) = grouped(&[
        &[1.8, 2.4, 1.5, 3.1, 2.0, 1.7, 2.6, 5.9],
        &[2.2, 3.4, 2.9, 4.8, 2.7, 3.8, 2.4, 3.3],
        &[4.1, 6.3, 3.6, 5.2, 9.8, 4.4, 3.9, 5.5],
    ]);
    let out = test("kruskal-wallis", &json!({ "response": response, "factor": factor })).unwrap();
    for (level, rank) in out["levels"].as_array().unwrap().iter().zip([7.19, 11.19, 19.13]) {
        prints(&level["meanRank"], 2, rank);
    }
    prints(&out["h"], 2, 11.81);
    prints(&out["hAdjusted"], 2, 11.82);
    prints(&out["pAdjusted"], 4, 0.0027);

    // Mood's median test: filtration times by cloth; and Kruskal-Wallis on the same data.
    let (response, factor) = grouped(&[
        &[42.0, 38.0, 45.0, 51.0, 40.0, 36.0, 47.0, 39.0, 44.0, 95.0, 43.0, 48.0],
        &[48.0, 55.0, 52.0, 46.0, 61.0, 50.0, 58.0, 49.0, 53.0, 57.0, 44.0, 51.0],
        &[41.0, 37.0, 43.0, 49.0, 39.0, 35.0, 52.0, 40.0, 38.0, 42.0, 36.0, 118.0],
    ]);
    let out = test("mood-median", &json!({ "response": response, "factor": factor })).unwrap();
    assert_eq!(out["overall"].as_f64(), Some(45.5));
    let counts: Vec<(u64, u64)> = out["levels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|level| (level["below"].as_u64().unwrap(), level["above"].as_u64().unwrap()))
        .collect();
    assert_eq!(counts, [(8, 4), (1, 11), (9, 3)]);
    prints(&out["statistic"], 2, 12.67);
    prints(&out["p"], 4, 0.0018);
    let out = test("kruskal-wallis", &json!({ "response": response, "factor": factor })).unwrap();
    prints(&out["pAdjusted"], 4, 0.0034);

    // The Friedman test: tool life by cutting fluid, in blocks of lathes; Kruskal-Wallis without them.
    let lathes = [
        [212.0, 236.0, 205.0, 248.0],
        [318.0, 341.0, 322.0, 352.0],
        [265.0, 270.0, 251.0, 290.0],
        [190.0, 214.0, 188.0, 207.0],
        [402.0, 420.0, 395.0, 431.0],
        [288.0, 301.0, 301.0, 316.0],
    ];
    let response: Vec<f64> = lathes.iter().flatten().copied().collect();
    let fluid: Vec<usize> = (0..24).map(|i| i % 4).collect();
    let lathe: Vec<usize> = (0..24).map(|i| i / 4).collect();
    let treatment = json!({ "levels": 4, "of": fluid });
    let out = test("friedman", &json!({ "response": response, "treatment": treatment, "block": { "levels": 6, "of": lathe } })).unwrap();
    let sums: Vec<f64> = out["treatments"].as_array().unwrap().iter().map(|t| t["rankSum"].as_f64().unwrap()).collect();
    assert_eq!(sums, [10.0, 18.5, 8.5, 23.0]);
    prints(&out["s"], 2, 14.35);
    prints(&out["sAdjusted"], 2, 14.59);
    prints(&out["pAdjusted"], 4, 0.0022);
    let out = test("kruskal-wallis", &json!({ "response": response, "factor": treatment })).unwrap();
    prints(&out["pAdjusted"], 2, 0.84);

    // The runs test: a check standard's deviations, about the mean and about the median.
    let checks = [
        1.2, 2.5, 0.9, 1.7, -0.6, 0.1, -1.4, 1.0, 2.2, 3.1, 1.5, -0.9, -2.0, 0.2, -1.1, -0.4, 1.9, 0.8, 2.6, -0.3, -1.7, 0.4, -0.8, 1.3,
        2.0, -1.2, 0.0, 1.4,
    ];
    for above in [Value::Null, json!(0.6)] {
        let out = test("runs", &json!({ "samples": [checks], "above": above })).unwrap();
        let sample = &out["samples"][0];
        assert_eq!((&sample["runs"], &sample["above"], &sample["below"]), (&json!(9), &json!(14), &json!(14)));
        assert_eq!(sample["expected"].as_f64(), Some(15.0));
        prints(&sample["normalP"], 3, 0.021);
        prints(&sample["p"], 3, 0.031);
    }
}

/// Differences past the largest double have no value to show, so Mann-Whitney refuses them.
#[test]
fn differences_past_the_largest_double_are_refused() {
    let input = |first: [f64; 2], second: [f64; 2]| json!({ "first": first, "second": second, "hypothesized": 0.0, "alternative": "not-equal", "level": 0.95 });
    let error = test("mann-whitney", &input([1.7e308, 1.6e308], [-1e308, -1.1e308])).unwrap_err();
    assert!(error.contains("too large"), "{error}");
    let out = test("mann-whitney", &input([0.85e308, 0.8e308], [-0.5e308, -0.55e308])).unwrap();
    assert!(out["upper"].as_f64().unwrap() > 1.3e308);
}
