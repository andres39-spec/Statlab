//! Analyze mixture design against Cornell's yarn elongation, the Learn article's elastomers and the
//! reference script's cases (`scripts/references/mixture.py`, mpmath at 50 digits).

use serde_json::{Value, json};
use statlab_engine::mixture::{MixtureInput, MixtureModel, Source, SourceLine, analyze_mixture, mixture_terms};
use statlab_engine::run;

/// Cornell's yarn elongation as Montgomery works it (Design and Analysis of Experiments, 8th ed.,
/// Example 11.5): a {3, 2} simplex lattice of polyethylene (x₁), polystyrene (x₂) and polypropylene
/// (x₃), the pure blends run twice and the binary blends three times.
fn yarn() -> MixtureInput {
    let runs: [([f64; 3], &[f64]); 6] = [
        ([1.0, 0.0, 0.0], &[11.0, 12.4]),
        ([0.5, 0.5, 0.0], &[15.0, 14.8, 16.1]),
        ([0.0, 1.0, 0.0], &[8.8, 10.0]),
        ([0.0, 0.5, 0.5], &[10.0, 9.7, 11.8]),
        ([0.0, 0.0, 1.0], &[16.8, 16.0]),
        ([0.5, 0.0, 0.5], &[17.7, 16.4, 16.6]),
    ];
    let mut components = vec![Vec::new(); 3];
    let mut y = Vec::new();
    for (blend, values) in runs {
        for &v in values {
            for (c, &x) in components.iter_mut().zip(&blend) {
                c.push(x);
            }
            y.push(v);
        }
    }
    MixtureInput { y, components, model: MixtureModel::Quadratic, pseudo: false, blocks: None, alpha: 0.05, rows: Vec::new() }
}

fn close(a: f64, b: f64, digits: f64) -> bool {
    (a - b).abs() <= 0.5 * 10f64.powf(-digits)
}

#[test]
fn reproduces_cornells_yarn_elongation() {
    let out = analyze_mixture(&yarn()).unwrap();
    // ŷ = 11.7x₁ + 9.4x₂ + 16.4x₃ + 19.0x₁x₂ + 11.4x₁x₃ − 9.6x₂x₃.
    let coef: Vec<f64> = out.coefficients.iter().map(|c| c.coefficient).collect();
    for (c, p) in coef.iter().zip([11.7, 9.4, 16.4, 19.0, 11.4, -9.6]) {
        assert!(close(*c, p, 10.0), "{c} against {p}: {coef:?}");
    }
    // The linear terms carry no test of their own; the binary ones do.
    assert!(out.coefficients[..3].iter().all(|c| c.t.is_none() && c.p.is_none() && c.se.is_some()));
    assert!(out.coefficients[3..].iter().all(|c| c.t.is_some()));
    // The regression 128.296 on 5 degrees of freedom, the linear terms' adjusted 50.92 on 2, the
    // quadratic 70.667 on 3 (the regression less the linear model's 57.629), the residual 6.56 on 9,
    // the total 134.856 on 14.
    let line = |source: SourceLine| out.anova.iter().find(|row| row.source == source).unwrap().line.clone();
    let (regression, linear, quadratic, error, total) = (
        line(SourceLine::Regression),
        line(SourceLine::Linear),
        line(SourceLine::Quadratic),
        line(SourceLine::Error),
        line(SourceLine::Total),
    );
    assert!(regression.df == 5.0 && close(regression.ss.unwrap(), 128.296, 3.0), "{regression:?}");
    assert!(linear.df == 2.0 && close(linear.ss.unwrap(), 50.92, 10.0), "{linear:?}");
    assert!(quadratic.df == 3.0 && close(quadratic.ss.unwrap(), 70.667, 3.0), "{quadratic:?}");
    assert!(error.df == 9.0 && close(error.ss.unwrap(), 6.56, 10.0), "{error:?}");
    assert!(total.df == 14.0 && close(total.ss.unwrap(), 134.856, 10.0), "{total:?}");
    assert_eq!((out.blends, out.total), (6, 1.0));
}

#[test]
fn reproduces_the_learn_articles_elastomers() {
    // An augmented {3, 2} lattice of three grades of thermoplastic elastomer, in percent.
    let blends: [[f64; 3]; 10] = [
        [100.0, 0.0, 0.0],
        [0.0, 100.0, 0.0],
        [0.0, 0.0, 100.0],
        [50.0, 50.0, 0.0],
        [50.0, 0.0, 50.0],
        [0.0, 50.0, 50.0],
        [100.0 / 3.0, 100.0 / 3.0, 100.0 / 3.0],
        [200.0 / 3.0, 100.0 / 6.0, 100.0 / 6.0],
        [100.0 / 6.0, 200.0 / 3.0, 100.0 / 6.0],
        [100.0 / 6.0, 100.0 / 6.0, 200.0 / 3.0],
    ];
    let y = vec![310.0, 402.0, 252.0, 408.0, 254.0, 344.0, 339.0, 341.0, 398.0, 303.0];
    let components = (0..3).map(|j| blends.iter().map(|b| b[j]).collect()).collect();
    let input = MixtureInput { y, components, model: MixtureModel::Quadratic, pseudo: false, blocks: None, alpha: 0.05, rows: Vec::new() };
    let out = analyze_mixture(&input).unwrap();
    // ŷ = 310.8A + 401.8B + 253.6C + 221.4AB − 91.2AC + 82.8BC; R² 0.990, S 8.6 on 4 degrees of
    // freedom, the binary terms' standard error 38.1 and t 5.82, −2.40 and 2.18.
    let printed = [310.8, 401.8, 253.6, 221.4, -91.2, 82.8];
    for (c, p) in out.coefficients.iter().zip(printed) {
        assert!(close(c.coefficient, p, 1.0), "{c:?} against {p}");
    }
    assert!(close(out.r_squared.unwrap(), 0.990, 3.0) && close(out.s.unwrap(), 8.6, 1.0));
    for (c, t) in out.coefficients[3..].iter().zip([5.82, -2.40, 2.18]) {
        assert!(close(c.se.unwrap(), 38.1, 1.0) && close(c.t.unwrap(), t, 2.0), "{c:?}");
    }
    assert_eq!(out.total, 100.0);
    // The response trace starts from the centroid, the average of the ten blends.
    for v in &out.reference {
        assert!((v - 1.0 / 3.0).abs() < 1e-15, "{:?}", out.reference);
    }
    assert!(out.trace.iter().all(|t| t.deviation.len() == 31));
}

#[test]
fn lists_scheffes_terms() {
    let count = |q, model| mixture_terms(q, model).len();
    assert_eq!(count(3, MixtureModel::Linear), 3);
    assert_eq!(count(3, MixtureModel::Quadratic), 6);
    assert_eq!(count(3, MixtureModel::SpecialCubic), 7);
    assert_eq!(count(3, MixtureModel::FullCubic), 10);
    assert_eq!(count(4, MixtureModel::FullCubic), 4 + 6 + 6 + 4);
    assert_eq!(count(10, MixtureModel::FullCubic), 10 + 45 + 45 + 120);
}

fn references() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/mixture.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Keys whose values are tests, chances, shares or proportions, without units.
const PURE: [&str; 15] = [
    "t",
    "f",
    "p",
    "rSquared",
    "rSquaredAdj",
    "rSquaredPred",
    "standardized",
    "leverage",
    "df",
    "lower",
    "scale",
    "reference",
    "deviation",
    "total",
    "components",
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
    assert!(cases.len() >= 16);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let out = run("stat.doe.mixture.analyze", &case["input"].to_string()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let out: Value = serde_json::from_str(&out).unwrap();
        let y: Vec<f64> = case["input"]["y"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let mean = y.iter().sum::<f64>() / y.len() as f64;
        let spread = y.iter().fold(0.0f64, |m, v| m.max((v - mean).abs()));
        agree(&out, &case["output"], name, spread, "");
    }
}

#[test]
fn refuses_what_it_cannot_fit() {
    let mut input = yarn();
    input.components[0][4] = 0.7;
    assert!(analyze_mixture(&input).unwrap_err().to_string().contains("same total"));
    let mut input = yarn();
    input.components[1][2] = -0.5;
    input.components[0][2] = 1.0;
    assert!(analyze_mixture(&input).is_err());
    let mut input = yarn();
    input.components.truncate(2);
    input.model = MixtureModel::SpecialCubic;
    assert!(analyze_mixture(&input).is_err());
    let mut input = yarn();
    // Fewer runs than terms: refused (as many is a saturated design, fitted with no error left).
    input.y.truncate(5);
    input.components.iter_mut().for_each(|c| c.truncate(5));
    assert!(analyze_mixture(&input).unwrap_err().to_string().contains("at least 6 runs"));
    let mut input = yarn();
    input.y[2] = f64::NAN;
    assert!(analyze_mixture(&input).is_err());
    // A component that never changes.
    let mut input = yarn();
    input.components.push(vec![0.0; input.y.len()]);
    assert!(analyze_mixture(&input).unwrap_err().to_string().contains("same share"));
}

#[test]
fn a_flat_response_is_the_same_at_every_pure_component() {
    let mut input = yarn();
    input.y = vec![7.25; input.y.len()];
    let out = analyze_mixture(&input).unwrap();
    assert!(out.coefficients[..3].iter().all(|c| c.coefficient == 7.25));
    assert!(out.coefficients[3..].iter().all(|c| c.coefficient == 0.0));
    assert!(out.r_squared.is_none());
    assert!(out.trace.iter().all(|t| t.fit.iter().all(|&f| (f - 7.25).abs() < 1e-13)));
}

#[test]
fn pseudo_components_change_the_coefficients_and_not_the_fit() {
    // The yarn with every blend moved into the region where each component is at least 0.1.
    let mut input = yarn();
    for c in input.components.iter_mut() {
        for v in c.iter_mut() {
            *v = 0.1 + 0.7 * *v;
        }
    }
    let proportions = analyze_mixture(&input).unwrap();
    input.pseudo = true;
    let pseudo = analyze_mixture(&input).unwrap();
    // On the pseudo-components the coefficients are the yarn's own.
    for (c, p) in pseudo.coefficients.iter().zip([11.7, 9.4, 16.4, 19.0, 11.4, -9.6]) {
        assert!(close(c.coefficient, p, 10.0), "{c:?}");
    }
    assert!(pseudo.lower.iter().all(|&l| close(l, 0.1, 14.0)) && close(pseudo.scale, 0.7, 14.0));
    for (a, b) in proportions.fits.iter().zip(&pseudo.fits) {
        assert!((a.unwrap() - b.unwrap()).abs() < 1e-12);
    }
    assert!(close(proportions.r_squared.unwrap(), pseudo.r_squared.unwrap(), 13.0));
    assert!(matches!(pseudo.coefficients[0].source, Source::Term { term: 0 }));
}

/// On pseudo-components, a lattice's binary blends give two components the same share, so the full
/// cubic's differences are 0 there and aliased, and the fit is the special cubic's (M4 review 9): the
/// difference of two equal shares had kept a column of rounding and a coefficient of 2.35e32.
#[test]
fn equal_shares_on_pseudo_components_alias_the_full_cubic() {
    let input = json!({"y": [16.45, 10.99, 10.9, 18.53, 14.24, 10.31, 13.66, 18.52, 12.87, 10.75, 16.16, 13.17, 12.46, 14.65, 16.04, 11.16, 9.32, 16.77, 13.64, 10.15, 15.0], "components": [[243.0, 15.0, 15.0, 129.0, 129.0, 15.0, 91.0, 243.0, 15.0, 15.0, 129.0, 129.0, 15.0, 91.0, 243.0, 15.0, 15.0, 129.0, 129.0, 15.0, 91.0], [24.0, 252.0, 24.0, 138.0, 24.0, 138.0, 100.0, 24.0, 252.0, 24.0, 138.0, 24.0, 138.0, 100.0, 24.0, 252.0, 24.0, 138.0, 24.0, 138.0, 100.0], [33.0, 33.0, 261.0, 33.0, 147.0, 147.0, 109.0, 33.0, 33.0, 261.0, 33.0, 147.0, 147.0, 109.0, 33.0, 33.0, 261.0, 33.0, 147.0, 147.0, 109.0]], "model": "fullCubic", "pseudo": true});
    let full: Value = serde_json::from_str(&run("stat.doe.mixture.analyze", &input.to_string()).unwrap()).unwrap();
    let mut special = input.clone();
    special["model"] = json!("specialCubic");
    let special: Value = serde_json::from_str(&run("stat.doe.mixture.analyze", &special.to_string()).unwrap()).unwrap();
    assert_eq!(full["aliased"], json!([6, 7, 8]), "{}", full["aliased"]);
    let fitted = |v: &Value| -> Vec<f64> { v["coefficients"].as_array().unwrap().iter().filter_map(|c| c["coef"].as_f64()).collect() };
    let (a, b) = (fitted(&full), fitted(&special));
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!((x - y).abs() <= 1e-9 * y.abs().max(1.0), "{a:?} against {b:?}");
    }
}

/// Batches of one recipe weighed to slightly different totals repeat each other (M4 review 9):
/// 29.964 g of 99.88 and 30.03 g of 100.1 are both 30%, though their doubles can differ.
#[test]
fn batches_weighed_to_different_totals_repeat_each_other() {
    let blends = [[0.3, 0.3, 0.4], [0.6, 0.2, 0.2], [0.2, 0.6, 0.2], [0.2, 0.2, 0.6], [0.5, 0.1, 0.4], [0.1, 0.5, 0.4], [0.4, 0.4, 0.2]];
    let mut components = vec![Vec::new(), Vec::new(), Vec::new()];
    let mut y = Vec::new();
    for (b, blend) in blends.iter().enumerate() {
        for (k, total) in [99.88, 100.1].into_iter().enumerate() {
            for (c, share) in blend.iter().enumerate() {
                components[c].push((share * total * 1000.0_f64).round() / 1000.0);
            }
            y.push(10.0 + blend[0] * 3.0 - blend[1] + (b as f64 * 0.37 + k as f64 * 0.21).sin());
        }
    }
    let out: Value = serde_json::from_str(
        &run("stat.doe.mixture.analyze", &json!({"y": y, "components": components, "model": "linear"}).to_string()).unwrap(),
    )
    .unwrap();
    let pure = out["anova"].as_array().unwrap().iter().find(|row| row["kind"] == "pureError").expect("a pure error line");
    assert_eq!(pure["df"], json!(7.0), "{pure}");
}
