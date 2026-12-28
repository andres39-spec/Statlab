//! MANOVA (P11), held to scripts/references/manova.py (exact fractions and mpmath at 50 digits,
//! checked against statsmodels): Johnson and Wichern's Examples 6.9 and 6.13, the Learn article's
//! grades of ABS, covariates, unbalanced and incomplete designs, four hypotheses past the exact
//! cases, values a billion off and near 1e±150, and the refusals; then the article's own digits,
//! a thousand damaged inputs and the largest one the dialog can send.

use serde_json::{Value, json};
use statlab_engine::manova::{ManovaInput, manova};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/manova.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

fn run(input: &Value) -> Result<Value, String> {
    let input: ManovaInput = serde_json::from_value(input.clone()).map_err(|e| e.to_string())?;
    manova(&input).map(|out| json!(out)).map_err(|e| e.to_string())
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

/// Every leaf of the reference against the engine's: numbers within `tolerance` of themselves, or
/// of the sizes `scale` gives their path; everything else the same.
fn compare(path: &str, got: &Value, want: &Value, scale: &dyn Fn(&str) -> f64, tolerance: f64, worst: &mut (f64, String)) {
    match want {
        Value::Array(items) => {
            assert_eq!(got.as_array().map(Vec::len), Some(items.len()), "{path}: {got} {want}");
            for (i, item) in items.iter().enumerate() {
                compare(&format!("{path}[{i}]"), &got[i], item, scale, tolerance, worst);
            }
        }
        Value::Object(items) => {
            for (key, item) in items {
                compare(&format!("{path}.{key}"), &got[key], item, scale, tolerance, worst);
            }
        }
        Value::Number(_) => {
            let (have, wanted) = (number(got), number(want));
            let gap = (have - wanted).abs() / wanted.abs().max(scale(path)).max(f64::MIN_POSITIVE);
            assert!(have == wanted || gap <= tolerance, "{path}: {have} against {wanted} ({gap:e})");
            if gap > worst.0 {
                *worst = (gap, path.to_owned());
            }
        }
        _ => assert_eq!(got, want, "{path}"),
    }
}

/// The two places at the end of a path "…[a][b]".
fn places(path: &str) -> Option<(usize, usize)> {
    let mut parts = path.rsplit('[').take(2).map(|part| part.trim_end_matches(']').parse::<usize>().ok());
    let b = parts.next()??;
    Some((parts.next()??, b))
}

#[test]
fn matches_the_reference_cases() {
    let mut checked = 0;
    let mut worst = (0.0, String::new());
    for case in cases() {
        let name = case["name"].as_str().unwrap();
        if let Some(why) = case.get("refused") {
            let error = run(&case["input"]).expect_err(name);
            assert!(error.contains(why.as_str().unwrap()), "{name}: {error}");
            continue;
        }
        let got = run(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        let want = &case["output"];
        // An off-diagonal sum of cross products, a mean or an F may cancel: each is held against
        // the sizes it is taken from.
        let sd = |j: usize| number(&want["sds"][j]);
        let scale = |path: &str| -> f64 {
            if path.contains(".h[") || path.contains(".error[") {
                let (a, b) = places(path).unwrap();
                return sd(a) * sd(b) * 1e-3;
            }
            if path.contains(".means[") && path.contains("].means[") {
                let place = path.rsplit('[').next().and_then(|part| part.trim_end_matches(']').parse().ok());
                return place.map_or(0.0, sd);
            }
            if path.contains(".partial[") || path.contains(".standardized[") || path.ends_with(".rSquared") {
                return 1.0;
            }
            if path.contains(".vectors[") {
                let (_, j) = places(path).unwrap();
                return 1.0 / sd(j);
            }
            0.0
        };
        let mut own = (0.0, String::new());
        compare(name, &got, want, &scale, 2e-13, &mut own);
        if own.0 > worst.0 {
            worst = own;
        }
        checked += 1;
    }
    assert!(checked >= 20, "{checked}");
    println!("worst: {worst:?}");
}

fn rounded(v: &Value, digits: i32) -> f64 {
    let size = 10f64.powi(digits);
    (number(v) * size).round() / size
}

/// Every digit the Learn article prints of its three grades of ABS.
#[test]
fn reproduces_the_learn_article() {
    let case = cases().into_iter().find(|case| case["name"].as_str().unwrap().contains("three grades of ABS")).unwrap();
    let got = run(&case["input"]).unwrap();
    let term = &got["terms"][0];
    for (key, value, f, d1, d2) in
        [("wilks", 0.2944, 5.90, 4.0, 28.0), ("pillai", 0.7145, 4.17, 4.0, 30.0), ("hotelling", 2.3668, 7.69, 4.0, 26.0)]
    {
        let test = &term[key];
        assert_eq!((rounded(&test["value"], 4), rounded(&test["f"], 2)), (value, f), "{key}");
        assert_eq!((number(&test["df1"]), number(&test["df2"])), (d1, d2), "{key}");
    }
    assert_eq!(rounded(&term["wilks"]["p"], 3), 0.001);
    assert_eq!(rounded(&term["pillai"]["p"], 3), 0.008);
    assert!(number(&term["hotelling"]["p"]) < 0.001);
    assert_eq!((rounded(&term["roy"]["value"], 3), rounded(&term["proportion"][0], 3)), (2.354, 0.995));
    assert_eq!((rounded(&term["vectors"][0][0], 3), rounded(&term["vectors"][0][1], 3)), (0.908, -0.953));
    let table = |m: &Value| [rounded(&m[0][0], 2), rounded(&m[0][1], 2), rounded(&m[1][0], 2), rounded(&m[1][1], 2)];
    assert_eq!(table(&got["error"]), [49.02, 37.58, 37.58, 43.64]);
    assert_eq!(table(&term["h"]), [12.40, -9.65, -9.65, 9.27]);
    assert_eq!((rounded(&got["sds"][0], 2), rounded(&got["sds"][1], 2), rounded(&got["partial"][0][1], 2)), (1.81, 1.71, 0.81));
    let anova = |j: usize| (rounded(&got["responses"][j]["terms"][0]["f"], 2), rounded(&got["responses"][j]["terms"][0]["p"], 3));
    assert_eq!((anova(0), anova(1)), ((1.90, 0.184), (1.59, 0.236)));
    let pairs = &got["comparisons"][0]["pairs"];
    assert_eq!((rounded(&pairs[0]["adjusted"], 3), rounded(&pairs[1]["adjusted"], 2)), (0.053, 0.24));
    assert!(number(&pairs[2]["adjusted"]) < 0.001);
    let means = &got["means"][0]["means"];
    let mean = |k: usize| (rounded(&means[k]["means"][0], 2), rounded(&means[k]["means"][1], 2));
    assert_eq!([mean(0), mean(1), mean(2)], [(52.03, 17.50), (52.82, 16.18), (50.80, 17.85)]);
}

/// A small generator for the damaged inputs (SplitMix64).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn no_nan(value: &Value, path: &str) {
    match value {
        Value::Array(items) => items.iter().enumerate().for_each(|(i, item)| no_nan(item, &format!("{path}[{i}]"))),
        Value::Object(items) => items.iter().for_each(|(key, item)| no_nan(item, &format!("{path}.{key}"))),
        Value::Number(v) => assert!(v.as_f64().unwrap().is_finite(), "{path}"),
        _ => {}
    }
}

#[test]
fn survives_damaged_inputs() {
    let odd = [0.0, 1.0, -1.0, 1e300, -1e300, 1e-300, 5e-324, 1e9, 0.1, 1e-8, 1.797e308, -0.0];
    let good: Vec<Value> = cases().into_iter().map(|case| case["input"].clone()).collect();
    let mut rng = Rng(11);
    let mut answered = 0;
    for _ in 0..4000 {
        let mut input = good[rng.below(good.len())].clone();
        for _ in 0..1 + rng.below(4) {
            match rng.below(6) {
                0 | 1 => {
                    let ys = input["responses"].as_array_mut().unwrap();
                    let j = rng.below(ys.len());
                    let y = ys[j].as_array_mut().unwrap();
                    if !y.is_empty() {
                        let i = rng.below(y.len());
                        y[i] = json!(odd[rng.below(odd.len())]);
                    }
                }
                2 => {
                    // A response a copy of another, or with one value throughout.
                    let ys = input["responses"].as_array_mut().unwrap();
                    let (a, b) = (rng.below(ys.len()), rng.below(ys.len()));
                    ys[a] = if rng.below(2) == 0 { ys[b].clone() } else { json!(vec![3.0; ys[b].as_array().unwrap().len()]) };
                }
                3 => {
                    // Fewer rows.
                    let keep = rng.below(12);
                    for key in ["responses", "continuous"] {
                        for column in input[key].as_array_mut().unwrap() {
                            column.as_array_mut().unwrap().truncate(keep);
                        }
                    }
                    for factor in input["categorical"].as_array_mut().unwrap() {
                        factor["codes"].as_array_mut().unwrap().truncate(keep);
                    }
                }
                4 => {
                    if let Some(factor) = input["categorical"].as_array_mut().unwrap().first_mut() {
                        let codes = factor["codes"].as_array_mut().unwrap();
                        if !codes.is_empty() {
                            let i = rng.below(codes.len());
                            codes[i] = json!(rng.below(6));
                        }
                    }
                }
                _ => {
                    let terms = input["terms"].as_array_mut().unwrap();
                    let i = rng.below(terms.len() + 1);
                    terms.insert(i, json!([rng.below(4)]));
                }
            }
        }
        if let Ok(got) = run(&input) {
            no_nan(&got, "result");
            for term in got["terms"].as_array().unwrap().iter().filter(|term| term["df"] != 0) {
                for key in ["wilks", "pillai", "hotelling", "roy"] {
                    assert!(term[key]["p"].is_null() || (0.0..=1.0).contains(&number(&term[key]["p"])), "{term}");
                }
            }
            answered += 1;
        }
    }
    assert!(answered > 500, "{answered}");
}

/// Twenty responses by four factors with their two-way interactions on 5,000 rows.
#[test]
fn takes_a_large_study() {
    let mut rng = Rng(5);
    let n = 5000;
    let factors: Vec<Value> =
        (0..4).map(|_| json!({"levels": ["a", "b", "c", "d", "e"], "codes": (0..n).map(|_| rng.below(5)).collect::<Vec<_>>()})).collect();
    let responses: Vec<Vec<f64>> = (0..20).map(|_| (0..n).map(|_| rng.below(100_000) as f64 / 1000.0).collect()).collect();
    let terms = json!([[0], [1], [2], [3], [0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]]);
    let start = std::time::Instant::now();
    let got = run(&json!({"responses": responses, "categorical": factors, "terms": terms})).unwrap();
    println!("{:?}", start.elapsed());
    assert_eq!(got["terms"].as_array().unwrap().len(), 10);
}
