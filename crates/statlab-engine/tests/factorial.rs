//! Analyze factorial design, held to Montgomery's filtration rate (Design and Analysis of
//! Experiments, 8th ed., Example 6.2: the effects of the unreplicated 2⁴ and the reduced model's
//! analysis of variance, Table 6.13) and the Learn articles' worked examples: the bracket adhesive's
//! 2⁴⁻¹ with three center points (factorial-design) and the copper etch's unreplicated 2³ judged by
//! Lenth's method (effects-plots).

use serde_json::{Value, json};
use statlab_engine::run;

fn analyze(input: Value) -> Result<Value, String> {
    run("stat.doe.factorial.analyze", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

fn close(actual: &Value, expected: f64, tolerance: f64) {
    let actual = actual.as_f64().unwrap_or_else(|| panic!("{actual} is not a number"));
    assert!((actual - expected).abs() <= tolerance * expected.abs().max(1.0), "{actual} against {expected}");
}

/// The 2^k design in standard order (the first factor changing fastest), coded.
fn design(k: usize) -> Vec<Vec<f64>> {
    (0..k).map(|j| (0..1usize << k).map(|i| if i >> j & 1 == 1 { 1.0 } else { -1.0 }).collect()).collect()
}

fn every_term(k: usize, highest: usize) -> Vec<Vec<usize>> {
    let mut terms: Vec<Vec<usize>> = Vec::new();
    for order in 1..=highest {
        for mask in 1u32..1 << k {
            if mask.count_ones() as usize == order {
                terms.push((0..k).filter(|j| mask >> j & 1 == 1).collect());
            }
        }
    }
    terms.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    terms
}

fn effect_of(out: &Value, term: usize) -> f64 {
    out["coefficients"].as_array().unwrap().iter().find(|c| c["kind"] == "term" && c["term"] == term).unwrap()["effect"].as_f64().unwrap()
}

const FILTRATION: [f64; 16] = [45., 71., 48., 65., 68., 60., 80., 65., 43., 100., 45., 104., 75., 86., 70., 96.];

#[test]
fn montgomerys_filtration_rate_unreplicated() {
    let terms = every_term(4, 4);
    let out = analyze(json!({"y": FILTRATION, "factors": design(4), "terms": terms})).unwrap();
    // Every effect as Montgomery's Table 6.11 prints it.
    let expected = [21.625, 3.125, 9.875, 14.625, 0.125, -18.125, 16.625, 2.375, -0.375, -1.125, 1.875, 4.125, -1.625, -2.625, 1.375];
    for (t, &e) in expected.iter().enumerate() {
        close(&json!(effect_of(&out, t)), e, 1e-14);
    }
    // No error left: Lenth's method judges the effects, and A, C, D, AC and AD clear ME.
    assert!(out["s"].is_null());
    let lenth = &out["lenth"];
    // s₀ = 1.5 × 2.625; the ten effects below 2.5s₀ have median 1.75, so PSE = 1.5 × 1.75.
    close(&lenth["pse"], 2.625, 1e-14);
    close(&lenth["df"], 5.0, 1e-15);
    let significant: Vec<u64> =
        out["effects"].as_array().unwrap().iter().filter(|e| e["significant"] == true).map(|e| e["term"].as_u64().unwrap()).collect();
    assert_eq!(significant, [0, 2, 3, 5, 6]);
}

#[test]
fn montgomerys_reduced_model() {
    // A, C, D, AC and AD (Table 6.13).
    let terms = json!([[0], [2], [3], [0, 2], [0, 3]]);
    let out = analyze(json!({"y": FILTRATION, "factors": design(4), "terms": terms})).unwrap();
    let anova = out["anova"].as_array().unwrap();
    let ss = |kind: &str, term: Option<u64>| -> f64 {
        anova.iter().find(|r| r["kind"] == kind && term.is_none_or(|t| r["term"] == t)).unwrap()["ss"].as_f64().unwrap()
    };
    for (t, expected) in [(0, 1870.5625), (1, 390.0625), (2, 855.5625), (3, 1314.0625), (4, 1105.5625)] {
        close(&json!(ss("term", Some(t))), expected, 1e-13);
    }
    close(&json!(ss("error", None)), 195.125, 1e-13);
    close(&json!(ss("total", None)), 5730.9375, 1e-13);
    close(&json!(ss("model", None)), 5535.8125, 1e-13);
    let error = anova.iter().find(|r| r["kind"] == "error").unwrap();
    assert_eq!(error["df"], 10.0);
    close(&out["s"], 4.417_295_552_710_956, 1e-13);
    close(&out["rSquared"], 0.965_952_342_003_380_8, 1e-13);
    // The linear terms in one line: A, C and D.
    let linear = anova.iter().find(|r| r["kind"] == "order" && r["order"] == 1).unwrap();
    assert_eq!(linear["df"], 3.0);
    close(&linear["ss"], 1870.5625 + 390.0625 + 855.5625, 1e-13);
    // The uncoded equation of coded factors with levels −1 and 1 is the coded one.
    let ranges = json!([[-1, 1], [-1, 1], [-1, 1], [-1, 1]]);
    let out = analyze(json!({"y": FILTRATION, "factors": design(4), "terms": terms, "ranges": ranges})).unwrap();
    let equation = &out["equations"][0]["terms"];
    close(&equation[0]["coefficient"], 70.0625, 1e-14);
    close(&equation[1]["coefficient"], 21.625 / 2.0, 1e-14);
}

/// The adhesive study: A cure temperature (60, 80 °C), B cure time (20, 40 min), C clamp pressure
/// (2, 4 bar), D = ABC bead width (2, 3 mm), and three center points.
fn adhesive() -> (Vec<f64>, Vec<Vec<f64>>) {
    let y = vec![41.3, 50.3, 46.7, 60.9, 43.3, 47.9, 44.0, 63.6, 50.6, 49.9, 51.3];
    let mut factors = design(3);
    let d: Vec<f64> = (0..8).map(|i| factors[0][i] * factors[1][i] * factors[2][i]).collect();
    factors.push(d);
    for factor in &mut factors {
        factor.extend([0.0; 3]);
    }
    (y, factors)
}

#[test]
fn the_learn_articles_half_fraction_with_center_points() {
    let (y, factors) = adhesive();
    let terms = every_term(4, 2);
    let ranges = json!([[60, 80], [20, 40], [2, 4], [2, 3]]);
    let out = analyze(json!({"y": y, "factors": factors, "terms": terms, "ranges": ranges})).unwrap();
    // The effects the article prints, A to AD; BC, BD and CD repeat AD, AC and AB.
    for (t, e) in [(0, 11.85), (1, 8.10), (2, -0.10), (3, 2.45), (4, 5.05), (5, 0.25), (6, 0.10)] {
        close(&json!(effect_of(&out, t)), e, 1e-12);
    }
    let aliased: Vec<(u64, u64)> =
        out["aliased"].as_array().unwrap().iter().map(|a| (a["term"].as_u64().unwrap(), a["with"].as_u64().unwrap())).collect();
    assert_eq!(aliased, [(7, 6), (8, 5), (9, 4)]);
    // A + BCD, and AB + CD among the chains.
    let chains = out["aliases"].as_array().unwrap();
    assert_eq!(chains[0]["term"], 0);
    assert_eq!(chains[0]["aliases"], json!([{"factors": [1, 2, 3], "sign": 1}]));
    assert_eq!(chains[4]["aliases"], json!([{"factors": [2, 3], "sign": 1}]));
    // The center points give the error: s = 0.70 on 2 degrees of freedom, all of it pure error.
    close(&out["s"], 0.7, 1e-12);
    assert_eq!(out["centerPoints"], 3);
    assert_eq!(out["cornerPoints"], 8);
    // The effects' standard error 2s/√8 = 0.495, and A, B, D and AB + CD significant.
    let coefficient =
        |t: u64| out["coefficients"].as_array().unwrap().iter().find(|c| c["kind"] == "term" && c["term"] == t).unwrap().clone();
    close(&json!(2.0 * coefficient(0)["se"].as_f64().unwrap()), 1.4 / 8f64.sqrt(), 1e-12);
    let significant: Vec<u64> =
        out["effects"].as_array().unwrap().iter().filter(|e| e["significant"] == true).map(|e| e["term"].as_u64().unwrap()).collect();
    assert_eq!(significant, [0, 1, 3, 4]);
    close(&out["critical"], 4.302_652_729_749_464, 1e-12);
    // The curvature: the center mean less the corners', 0.85, with t = 1.79 and p = 0.215.
    let center = out["coefficients"].as_array().unwrap().iter().find(|c| c["kind"] == "centerPoint").unwrap().clone();
    close(&center["coefficient"], 0.85, 1e-12);
    close(&center["t"], 1.793_618_868_556_026_6, 1e-10);
    close(&center["p"], 0.214_733_829_362_151_1, 1e-10);
    let curvature = out["anova"].as_array().unwrap().iter().find(|r| r["kind"] == "curvature").unwrap().clone();
    close(&curvature["p"], 0.214_733_829_362_151_1, 1e-10);
    close(&out["rSquared"], 0.997_948_916_997_732, 1e-12);
    close(&out["rSquaredAdj"], 0.989_744_584_988_660_1, 1e-12);
    // The equation in uncoded units at the factorial points: A's slope is its effect over the range.
    let equation = out["equations"][0]["terms"].as_array().unwrap();
    let constant = equation[0]["coefficient"].as_f64().unwrap();
    let fit_at = |a: f64, b: f64, c: f64, d: f64| -> f64 {
        equation[1..]
            .iter()
            .map(|term| {
                let x: f64 = term["factors"].as_array().unwrap().iter().map(|f| [a, b, c, d][f.as_u64().unwrap() as usize]).product();
                term["coefficient"].as_f64().unwrap() * x
            })
            .sum::<f64>()
            + constant
    };
    let fits = out["fits"].as_array().unwrap();
    close(&json!(fit_at(60., 20., 2., 2.)), fits[0].as_f64().unwrap(), 1e-12);
    close(&json!(fit_at(80., 40., 4., 3.)), fits[7].as_f64().unwrap(), 1e-12);
}

#[test]
fn the_learn_articles_etch_judged_by_lenths_method() {
    let y = [9.26, 11.31, 9.15, 12.11, 9.64, 16.90, 9.55, 17.19];
    let out = analyze(json!({"y": y, "factors": design(3), "terms": every_term(3, 3)})).unwrap();
    for (t, e) in [(0, 4.9775), (1, 0.2225), (2, 2.8625), (3, 0.3225), (4, 2.4725), (5, -0.1225), (6, -0.1325)] {
        close(&json!(effect_of(&out, t)), e, 1e-12);
    }
    let lenth = &out["lenth"];
    close(&lenth["pse"], 0.26625, 1e-12);
    close(&lenth["df"], 7.0 / 3.0, 1e-15);
    close(&lenth["me"], 1.002_197_767_941_987_1, 1e-9);
    close(&lenth["sme"], 2.398_461_769_087_851, 1e-9);
    let significant: Vec<u64> =
        out["effects"].as_array().unwrap().iter().filter(|e| e["significant"] == true).map(|e| e["term"].as_u64().unwrap()).collect();
    assert_eq!(significant, [0, 2, 4]);
    // The half-normal scores the article plots: A the largest at 1.8027, BC the smallest at 0.0896.
    let point = |t: u64| out["effects"].as_array().unwrap().iter().find(|e| e["term"] == t).unwrap().clone();
    close(&point(0)["halfNormalScore"], 1.802_7, 1e-4);
    close(&point(5)["halfNormalScore"], 0.089_6, 1e-3);
}

#[test]
fn blocks_take_their_own_line() {
    // Montgomery's filtration in two blocks confounded with ABCD.
    let factors = design(4);
    let blocks: Vec<usize> = (0..16).map(|i| usize::from(factors.iter().map(|f| f[i]).product::<f64>() > 0.0)).collect();
    let out = analyze(json!({"y": FILTRATION, "factors": factors, "terms": every_term(4, 2), "blocks": blocks})).unwrap();
    assert_eq!(out["blocks"], 2);
    let row = out["anova"].as_array().unwrap().iter().find(|r| r["kind"] == "blocks").unwrap().clone();
    assert_eq!(row["df"], 1.0);
    // The blocks' sum of squares is ABCD's: 16·(1.375/2)².
    close(&row["ss"], 16.0 * (1.375f64 / 2.0).powi(2), 1e-12);
    // The effects do not change.
    close(&json!(effect_of(&out, 0)), 21.625, 1e-13);
}

#[test]
fn refuses_what_is_not_a_two_level_design() {
    let mut factors = design(2);
    factors[0][0] = 0.0;
    let error = analyze(json!({"y": [1, 2, 3, 4], "factors": factors, "terms": [[0], [1]]})).unwrap_err();
    assert!(error.contains("Row 1 has some factors at their center"), "{error}");
    let error = analyze(json!({"y": [1, 2, 3, 4], "factors": [[1, 1, 1, 1], [-1, 1, -1, 1]], "terms": [[0], [1]]})).unwrap_err();
    assert!(error.contains("both its low and its high level"), "{error}");
    let error = analyze(json!({"y": [1, 2, 3, 4], "factors": design(2), "terms": [[1, 0]]})).unwrap_err();
    assert!(error.contains("different factors, in order"), "{error}");
}

#[test]
fn values_far_from_one_keep_their_digits() {
    for scale in [1e-200, 1e200] {
        let y: Vec<f64> = FILTRATION.iter().map(|v| v * scale).collect();
        let out = analyze(json!({"y": y, "factors": design(4), "terms": [[0], [2], [3], [0, 2], [0, 3]]})).unwrap();
        close(&out["s"], 4.417_295_552_710_956 * scale, 1e-12);
        close(&json!(effect_of(&out, 0)), 21.625 * scale, 1e-13);
    }
}

fn references() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/factorial.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Keys whose values are tests, chances, shares or scores, without units.
const PURE: [&str; 13] = [
    "t",
    "f",
    "p",
    "vif",
    "rSquared",
    "rSquaredAdj",
    "rSquaredPred",
    "standardized",
    "normalScore",
    "halfNormalScore",
    "critical",
    "leverage",
    "df",
];

/// Every number the reference gives within 1e-10 of it (relative), or, near 0, of the response's
/// spread (its square for sums of squares).
fn agree(rust: &Value, reference: &Value, path: &str, spread: f64, key: &str) {
    match (rust, reference) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            let floor = if key == "ss" || key == "ms" || key == "press" {
                1e-12 * spread * spread
            } else if PURE.contains(&key) {
                1e-12
            } else {
                1e-12 * spread
            };
            assert!((a - b).abs() <= 1e-10 * b.abs() + floor, "{path}: Rust {a}, reference {b}");
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: length");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                agree(a, b, &format!("{path}[{i}]"), spread, key);
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            for (k, b) in b {
                let a = a.get(k).unwrap_or(&Value::Null);
                agree(a, b, &format!("{path}.{k}"), spread, k);
            }
        }
        _ => assert_eq!(rust, reference, "{path}"),
    }
}

#[test]
fn reproduce_the_reference_cases() {
    let refs = references();
    let cases = refs["cases"].as_array().unwrap();
    assert!(cases.len() >= 15);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let out = analyze(case["input"].clone()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let y: Vec<f64> = case["input"]["y"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let mean = y.iter().sum::<f64>() / y.len() as f64;
        let spread = y.iter().fold(0.0f64, |m, v| m.max((v - mean).abs()));
        agree(&out, &case["output"], name, spread, "");
    }
}
