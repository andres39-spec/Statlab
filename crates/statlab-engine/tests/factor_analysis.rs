//! Factor analysis (P11), held to scripts/references/factorAnalysis.py (mpmath at 40 digits by
//! other ways than the engine's, checked against statsmodels): Johnson and Wichern's consumer
//! preference, stock prices and examination scores, Harman's census tracts with their Heywood
//! case, the Learn article, seeded studies, values a billion off and near 1e±150, and the
//! refusals; then the article's own digits, damaged inputs and the largest ones.

mod multi_support;

use multi_support::{Seeded, cases, compare, damage, number, places, reads_back, rounded};
use serde_json::{Value, json};
use statlab_engine::factor_analysis::{FactorInput, factor_analysis};

fn run(input: &Value) -> Result<Value, String> {
    let input: FactorInput = serde_json::from_value(input.clone()).map_err(|e| e.to_string())?;
    factor_analysis(&input).map_err(|e| e.to_string())
}

#[test]
fn matches_the_reference_cases() {
    let mut checked = 0;
    let mut worst = (0.0, String::new());
    for case in cases("factor-analysis.json") {
        let name = case["name"].as_str().unwrap();
        if let Some(why) = case.get("refused") {
            let error = run(&case["input"]).expect_err(name);
            assert!(error.contains(why.as_str().unwrap()), "{name}: {error}");
            continue;
        }
        let got = run(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        let want = &case["output"];
        let covariance = case["input"]["matrix"] == json!("covariance");
        let sd = |j: usize| if covariance { number(&want["sds"][j]) } else { 1.0 };
        // A loading, a residual or a score may cancel to near 0: each is held against its unit.
        let scale = |path: &str| -> f64 {
            let at = places(path);
            let j = at.first().copied().unwrap_or(0);
            if path.contains(".matrix[") {
                sd(j) * sd(at[1])
            } else if path.contains(".loadings[") {
                sd(j)
            } else if path.contains(".specific[") || path.contains(".communality[") {
                sd(j) * sd(j)
            } else if path.contains(".coefficients[") {
                1.0 / sd(j)
            } else if path.contains(".means[") {
                number(&want["sds"][j])
            } else if path.contains(".eigenvalues[") || path.contains(".variance[") {
                number(&want["eigenvalues"][0])
            } else if [".scores[", ".turn[", ".rms", ".largest", ".share[", ".test.f"].iter().any(|part| path.contains(part)) {
                1.0
            } else {
                0.0
            }
        };
        let mut own = (0.0, String::new());
        // Where the test has no F to speak of, its statistic is that of rounding.
        let mut want = want.clone();
        if number(&want["test"]["f"]) < 1e-20 {
            for key in ["chi", "p"] {
                want["test"][key] = got["test"][key].clone();
            }
        }
        compare(name, &got, &want, &scale, 5e-13, &mut own);
        if own.0 > worst.0 {
            worst = own;
        }
        checked += 1;
    }
    assert!(checked >= 25, "{checked}");
    println!("worst: {worst:?}");
}

/// Every digit the Learn article prints of its six survey items.
#[test]
fn reproduces_the_learn_article() {
    let case = cases("factor-analysis.json").into_iter().find(|case| case["name"].as_str().unwrap().contains("Learn article")).unwrap();
    let got = run(&case["input"]).unwrap();
    let list = |values: &Value, digits: i32| -> Vec<f64> { values.as_array().unwrap().iter().map(|v| rounded(v, digits)).collect() };
    assert_eq!(list(&got["eigenvalues"], 3), [2.879, 1.402, 0.523, 0.472, 0.382, 0.342]);
    assert_eq!(
        (got["factors"].clone(), rounded(&json!(100.0 * (number(&got["share"][0]) + number(&got["share"][1]))), 1)),
        (json!(2), 71.4)
    );
    let table = [
        (0.720, -0.493, 0.162, 0.857, 0.761),
        (0.685, -0.432, 0.180, 0.789, 0.656),
        (0.650, -0.517, 0.095, 0.825, 0.690),
        (0.751, 0.357, 0.784, 0.278, 0.692),
        (0.683, 0.483, 0.825, 0.140, 0.700),
        (0.662, 0.587, 0.883, 0.052, 0.783),
    ];
    for (j, (first, second, service, product, communality)) in table.into_iter().enumerate() {
        assert_eq!(list(&got["loadings"][j], 3), [first, second], "item {}", j + 1);
        assert_eq!(list(&got["rotated"]["loadings"][j], 3), [service, product], "item {}", j + 1);
        assert_eq!(rounded(&got["communality"][j], 3), communality, "item {}", j + 1);
    }
    assert_eq!(list(&got["rotated"]["variance"], 3), [2.143, 2.138]);
}

fn made(p: usize, m: usize, n: usize, seed: u64) -> Vec<Vec<f64>> {
    let mut random = Seeded(seed);
    let factors: Vec<Vec<f64>> = (0..m).map(|_| (0..n).map(|_| random.normal()).collect()).collect();
    (0..p)
        .map(|j| {
            let other = random.below(m);
            (0..n).map(|i| 50.0 + 0.8 * factors[j % m][i] + 0.2 * factors[other][i] + 0.6 * random.normal()).collect()
        })
        .collect()
}

#[test]
fn survives_damaged_inputs() {
    let mut random = Seeded(0x5EED_FAC7);
    let whole: Vec<Value> = cases("factor-analysis.json").iter().map(|case| case["input"].clone()).collect();
    let mut answered = 0;
    for at in 0..3000 {
        let mut input = whole[at % whole.len()].clone();
        for _ in 0..1 + random.below(3) {
            damage(&mut input, &mut random);
        }
        if let Ok(value) = run(&input) {
            reads_back(&value);
            answered += 1;
        }
    }
    assert!(answered > 100, "{answered}");
}

/// Maximum likelihood on rows with no factors behind them, where Heywood cases abound: every one
/// settles, fits no worse from any other start of its own, and has communalities up to 1.
#[test]
fn settles_on_noise() {
    let mut heywood = 0;
    for seed in 1..60u64 {
        let mut random = Seeded(seed * 7919);
        let p = 5 + random.below(5);
        let n = 15 + random.below(30);
        let columns: Vec<Vec<f64>> = (0..p).map(|_| (0..n).map(|_| random.normal()).collect()).collect();
        let m = 1 + random.below(2);
        let input =
            json!({ "columns": columns, "matrix": "correlation", "method": "ml", "factors": m, "rotation": "varimax", "normalize": true });
        let got = run(&input).unwrap_or_else(|e| panic!("{seed}: {e}"));
        for h in got["communality"].as_array().unwrap() {
            assert!((0.0..=1.0 + 1e-14).contains(&number(h)), "{seed}: {h}");
        }
        heywood += usize::from(!got["heywood"].as_array().unwrap().is_empty());
        assert!(number(&got["test"]["f"]) >= 0.0);
    }
    assert!(heywood > 5, "{heywood}");
}

#[test]
fn takes_the_largest_study() {
    let started = std::time::Instant::now();
    let input = json!({
        "columns": made(50, 8, 400, 11), "matrix": "correlation", "method": "ml", "factors": 8, "rotation": "varimax",
        "normalize": true, "scores": true,
    });
    let got = run(&input).unwrap();
    assert_eq!(got["factors"], json!(8));
    println!("50 variables, 8 factors by maximum likelihood: {:.1} s", started.elapsed().as_secs_f64());
}
