//! Analyze response surface design against Montgomery's worked example and the reference script's
//! cases (`scripts/references/responseSurface.py`, mpmath at 50 digits).

use serde_json::Value;
use statlab_engine::response_surface::{
    SourceLine, StationaryKind, SurfaceInput, analyze_response_surface, coding_levels, symmetric_eigenvalues,
};
use statlab_engine::run;

/// Montgomery, Design and Analysis of Experiments, 8th ed., Example 11.2 (Table 11.6): the yield of
/// a chemical process against reaction time (80 to 90 min) and temperature (170 to 180 °F) in a
/// central composite design of 13 runs, α = 1.414, five center points.
fn chemical_process() -> SurfaceInput {
    let time = [80.0, 80.0, 90.0, 90.0, 85.0, 85.0, 85.0, 85.0, 85.0, 92.07, 77.93, 85.0, 85.0];
    let temperature = [170.0, 180.0, 170.0, 180.0, 175.0, 175.0, 175.0, 175.0, 175.0, 175.0, 175.0, 182.07, 167.93];
    let y = [76.5, 77.0, 78.0, 79.5, 79.9, 80.3, 80.0, 79.7, 79.8, 78.4, 75.6, 78.5, 77.0];
    SurfaceInput {
        y: y.to_vec(),
        factors: vec![time.to_vec(), temperature.to_vec()],
        ranges: vec![coding_levels(&time).unwrap(), coding_levels(&temperature).unwrap()],
        blocks: None,
        terms: vec![vec![0], vec![1], vec![0, 0], vec![1, 1], vec![0, 1]],
        alpha: 0.05,
        rows: Vec::new(),
    }
}

fn close(a: f64, b: f64, digits: f64) -> bool {
    (a - b).abs() <= 0.5 * 10f64.powf(-digits)
}

#[test]
fn reproduces_montgomerys_chemical_process() {
    let input = chemical_process();
    assert_eq!(input.ranges, vec![[80.0, 90.0], [170.0, 180.0]]);
    let out = analyze_response_surface(&input).unwrap();
    // ŷ = 79.94 + 0.995x₁ + 0.515x₂ − 1.376x₁² − 1.001x₂² + 0.250x₁x₂ (section 11.3.4).
    let coef: Vec<f64> = out.coefficients.iter().map(|c| c.coefficient).collect();
    let printed = [79.94, 0.995, 0.515, -1.376, -1.001, 0.250];
    let digits = [2.0, 3.0, 3.0, 3.0, 3.0, 3.0];
    for ((c, p), d) in coef.iter().zip(printed).zip(digits) {
        assert!(close(*c, p, d), "{c} against {p}: {coef:?}");
    }
    assert_eq!(out.center_points, 5);
    let stationary = out.stationary.clone().unwrap();
    assert_eq!(stationary.kind, StationaryKind::Maximum);
    assert!(stationary.inside);
    // x₁,s = 0.389, x₂,s = 0.306, ŷ_s = 80.21; 86.95 min and 176.53 °F.
    assert!(close(stationary.coded[0], 0.389, 3.0) && close(stationary.coded[1], 0.306, 3.0), "{stationary:?}");
    assert!(close(stationary.fit, 80.21, 2.0), "{stationary:?}");
    assert!(close(stationary.uncoded[0], 86.95, 2.0) && close(stationary.uncoded[1], 176.53, 2.0), "{stationary:?}");
    // λ₁ = −0.9634, λ₂ = −1.4141, which the book works from the coefficients rounded to three
    // decimals (they give −0.9632 and −1.4139), so they hold to three.
    assert!(close(stationary.eigenvalues[0], -0.9634, 3.0) && close(stationary.eigenvalues[1], -1.4141, 3.0), "{stationary:?}");
    // The analysis of variance: the model's 28.25 on 5 degrees of freedom, the residual 0.50 on 7,
    // its lack of fit 0.2844 on 3 and pure error 0.2120 on 4; R² = 0.9827, R²(adj) = 0.9704.
    let line = |source: SourceLine| out.anova.iter().find(|row| row.source == source).unwrap().line.clone();
    let (model, error, lack, pure) =
        (line(SourceLine::Model), line(SourceLine::Error), line(SourceLine::LackOfFit), line(SourceLine::PureError));
    assert!(model.df == 5.0 && close(model.ss.unwrap(), 28.25, 2.0), "{model:?}");
    assert!(error.df == 7.0 && close(error.ss.unwrap(), 0.50, 2.0), "{error:?}");
    assert!(lack.df == 3.0 && close(lack.ss.unwrap(), 0.2844, 4.0), "{lack:?}");
    assert!(pure.df == 4.0 && close(pure.ss.unwrap(), 0.2120, 4.0), "{pure:?}");
    assert!(close(out.r_squared.unwrap(), 0.9827, 4.0) && close(out.r_squared_adj.unwrap(), 0.9704, 4.0));
}

fn references() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/response-surface.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Keys whose values are tests, chances, shares, coded settings or scores, without units.
const PURE: [&str; 11] = ["t", "f", "p", "vif", "rSquared", "rSquaredAdj", "rSquaredPred", "standardized", "leverage", "df", "coded"];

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
    assert!(cases.len() >= 13);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let out = run("stat.doe.response-surface.analyze", &case["input"].to_string()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let out: Value = serde_json::from_str(&out).unwrap();
        let y: Vec<f64> = case["input"]["y"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let mean = y.iter().sum::<f64>() / y.len() as f64;
        let spread = y.iter().fold(0.0f64, |m, v| m.max((v - mean).abs()));
        agree(&out, &case["output"], name, spread, "");
    }
}

#[test]
fn codes_a_central_composite_design_by_its_cube() {
    assert_eq!(coding_levels(&[6.59, 10.0, 15.0, 20.0, 23.41]), Some([10.0, 20.0]));
    // Five values not set evenly about the middle are coded by the ends.
    assert_eq!(coding_levels(&[1.0, 2.0, 3.0, 5.0, 8.0]), Some([1.0, 8.0]));
    assert_eq!(coding_levels(&[1.0, 2.0, 3.0]), Some([1.0, 3.0]));
    assert_eq!(coding_levels(&[4.0, 4.0]), None);
}

#[test]
fn refuses_what_it_cannot_fit() {
    let mut input = chemical_process();
    input.terms = vec![vec![0], vec![2]];
    assert!(analyze_response_surface(&input).is_err());
    let mut input = chemical_process();
    input.terms = vec![vec![1, 0]];
    assert!(analyze_response_surface(&input).is_err());
    let mut input = chemical_process();
    input.ranges[0] = [90.0, 80.0];
    assert!(analyze_response_surface(&input).is_err());
    let mut input = chemical_process();
    input.y[3] = f64::NAN;
    assert!(analyze_response_surface(&input).is_err());
    let mut input = chemical_process();
    input.terms.push(vec![0]);
    assert!(analyze_response_surface(&input).is_err());
    // No rows, or one: refused, not a panic on p − 1.
    let empty = serde_json::json!({ "y": [], "factors": [[]], "ranges": [[-1, 1]], "terms": [[0], [0, 0]], "alpha": 0.05 });
    assert!(run("stat.doe.response-surface.analyze", &empty.to_string()).is_err());
    let one = serde_json::json!({ "y": [1], "factors": [[0]], "ranges": [[-1, 1]], "terms": [[0]], "alpha": 0.05 });
    assert!(run("stat.doe.response-surface.analyze", &one.to_string()).is_err());
}

/// Center points written as decimals by an inscribed design sit a unit in the last place from the
/// midpoint of the cube's levels; they still count as center points.
#[test]
fn counts_center_points_a_unit_in_the_last_place_off() {
    let (low, high) = (102.69512267647211, 135.50487732352792);
    let middle = 119.10000000000001;
    assert_ne!(low + (high - low) / 2.0, middle);
    let (a1, a2) = (95.9, 142.3);
    let x1 = vec![low, high, low, high, a1, a2, middle, middle, middle, middle, middle, middle, middle];
    let x2 = vec![1.0, 1.0, 3.0, 3.0, 2.0, 2.0, 0.5857864376269049, 3.414213562373095, 2.0, 2.0, 2.0, 2.0, 2.0];
    let y = vec![10.1, 12.3, 11.0, 13.9, 9.0, 13.1, 10.2, 12.6, 13.0, 13.2, 12.9, 13.1, 13.3];
    let input = SurfaceInput {
        y,
        factors: vec![x1, x2],
        ranges: vec![[low, high], [1.0, 3.0]],
        terms: vec![vec![0], vec![1], vec![0, 0], vec![1, 1], vec![0, 1]],
        blocks: None,
        alpha: 0.05,
        rows: Vec::new(),
    };
    assert_eq!(analyze_response_surface(&input).unwrap().center_points, 5);
}

#[test]
fn a_flat_response_is_its_own_constant() {
    let mut input = chemical_process();
    input.y = vec![7.25; 13];
    let out = analyze_response_surface(&input).unwrap();
    assert_eq!(out.coefficients[0].coefficient, 7.25);
    assert!(out.coefficients[1..].iter().all(|c| c.coefficient == 0.0));
    assert!(out.r_squared.is_none() && out.stationary.is_none());
}

#[test]
fn eigenvalues_keep_their_digits_near_1e_200() {
    // trace −1.25 and determinant 0.359375: λ = (−1.25 ± √0.125)/2.
    let exact = [(-1.25 + 0.125f64.sqrt()) / 2.0, (-1.25 - 0.125f64.sqrt()) / 2.0];
    for scale in [1.0, 1e200, 1e-200] {
        let values = symmetric_eigenvalues(&[vec![-0.75 * scale, 0.125 * scale], vec![0.125 * scale, -0.5 * scale]]);
        for (value, exact) in values.iter().zip(exact) {
            assert!((value / scale - exact).abs() <= 1e-14, "{scale}: {value} against {}", exact * scale);
        }
    }
}
