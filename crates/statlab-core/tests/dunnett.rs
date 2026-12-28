//! The distribution behind Dunnett's and Hsu's comparisons against mpmath's (40-digit quadrature of
//! another kind, `scripts/references/dunnettTests.py`), against Student's t where it is Student's t,
//! and at the edges.

use serde_json::Value;
use statlab_core::dunnett::{Dunnett, Side};
use statlab_core::scipy::{ndtr, t_quantile, t_upper_tail};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/dunnett-tests.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn of(case: &Value) -> (Dunnett, f64) {
    let sizes: Vec<f64> = case["sizes"].as_array().unwrap().iter().map(|n| n.as_f64().unwrap()).collect();
    let side = if case["sides"] == 2 { Side::Two } else { Side::One };
    (Dunnett::new(case["control"].as_f64().unwrap(), &sizes, side), case["nu"].as_f64().unwrap_or(f64::INFINITY))
}

#[test]
fn tails_agree_with_mpmath() {
    let references = references();
    for case in references["tails"].as_array().unwrap() {
        let (tail, nu) = of(case);
        let (c, expected) = (case["c"].as_f64().unwrap(), case["tail"].as_f64().unwrap());
        let gap = tail.sf(c, nu) / expected - 1.0;
        // A tail of 1e-n moves by its logarithm's own rounding.
        assert!(gap.abs() <= 1e-14 * (1.0 - expected.ln()), "{case}: off by {gap:e}");
    }
}

#[test]
fn critical_values_agree_with_mpmath() {
    let references = references();
    for case in references["critical"].as_array().unwrap() {
        let (tail, nu) = of(case);
        let expected = case["c"].as_f64().unwrap();
        let gap = tail.isf(case["alpha"].as_f64().unwrap(), nu) / expected - 1.0;
        assert!(gap.abs() <= 2e-14, "{case}: off by {gap:e}");
    }
}

/// One comparison is Student's t; a far larger number of comparisons of almost no correlation is
/// near independence; the two-sided tail holds the one-sided and is within twice it; and the tail
/// falls as c grows and rises as comparisons are added.
#[test]
fn known_relations() {
    for nu in [1.0, 4.0, 60.0] {
        let two = Dunnett::new(7.0, &[3.0], Side::Two);
        assert_eq!(two.sf(2.2, nu), 2.0 * t_upper_tail(2.2, nu));
        let one = Dunnett::new(7.0, &[3.0], Side::One);
        assert!((one.isf(0.3, nu) + t_quantile(0.3, nu)).abs() < 1e-15);
        assert!((one.sf(-1.3, nu) + t_upper_tail(1.3, nu) - 1.0).abs() < 1e-15);
        assert!((one.sf(one.isf(0.8, nu), nu) - 0.8).abs() < 1e-14);
    }
    // λ → 0: independent normal values.
    let tail = Dunnett::new(1e12, &[1.0, 1.0, 1.0], Side::One);
    let alone: f64 = ndtr(-2.0);
    assert!((tail.sf(2.0, f64::INFINITY) - (1.0 - (1.0 - alone).powi(3))).abs() < 1e-7);
    let sizes = [4.0, 9.0, 2.0, 30.0];
    let mut last = f64::INFINITY;
    for step in 1..40 {
        let c = f64::from(step) * 0.4;
        let two = Dunnett::new(5.0, &sizes, Side::Two).sf(c, 9.0);
        let one = Dunnett::new(5.0, &sizes, Side::One).sf(c, 9.0);
        let fewer = Dunnett::new(5.0, &sizes[..3], Side::Two).sf(c, 9.0);
        assert!(one <= two && two <= 2.0 * one * (1.0 + 1e-14) && two < last && fewer < two, "{c}: {one} {two} {fewer}");
        last = two;
    }
}

/// The critical value gives the tail back, from 0.9 to 1e-12, for sizes far apart and many levels.
#[test]
fn critical_values_give_the_tail_back() {
    let many: Vec<f64> = (2..31).map(f64::from).collect();
    for (control, sizes, nu) in
        [(2.0, vec![2.0, 1000.0], 1001.0), (1000.0, vec![2.0, 2.0], 1001.0), (3.0, many, 465.0), (1.0, vec![2.0, 2.0], 1.0)]
    {
        for side in [Side::Two, Side::One] {
            let tail = Dunnett::new(control, &sizes, side);
            for alpha in [0.9, 0.5, 0.05, 1e-4, 1e-12] {
                let c = tail.isf(alpha, nu);
                let gap = tail.sf(c, nu) / alpha - 1.0;
                assert!(c.is_finite() && gap.abs() <= 1e-13, "{control} {sizes:?} {nu} {side:?} {alpha}: {c}, off by {gap:e}");
            }
        }
    }
}

#[test]
fn edges() {
    let tail = Dunnett::new(5.0, &[5.0, 5.0], Side::Two);
    assert_eq!(tail.sf(0.0, 8.0), 1.0);
    assert_eq!(tail.sf(-1.0, 8.0), 1.0);
    assert_eq!(tail.sf(f64::INFINITY, 8.0), 0.0);
    assert!(tail.sf(f64::NAN, 8.0).is_nan() && tail.sf(1.0, 0.0).is_nan() && tail.sf(1.0, f64::NAN).is_nan());
    assert!(tail.isf(0.0, 8.0).is_nan() && tail.isf(1.0, 8.0).is_nan() && tail.isf(f64::NAN, 8.0).is_nan());
    let tiny = tail.sf(1e6, 40.0);
    assert!(tiny > 0.0 && tiny < 1e-190, "{tiny:e}");
    let far = tail.sf(37.0, f64::INFINITY);
    assert!(far > 0.0 && far < 1e-290, "{far:e}");
    let one = Dunnett::new(5.0, &[5.0, 5.0], Side::One);
    assert_eq!(one.sf(f64::NEG_INFINITY, 8.0), 1.0);
    assert!((one.sf(-9.0, 1e4) - 1.0).abs() < 1e-14);
    assert!(Dunnett::new(5.0, &[], Side::One).sf(1.0, 8.0).is_nan());
    assert!(Dunnett::new(0.0, &[5.0, 5.0], Side::One).isf(0.05, 8.0).is_nan());
}

/// The correlations of one control's comparisons give back the sizes' own distribution, whatever the
/// order; a balanced design's are all ½; and those that are no product are refused.
#[test]
fn correlations_of_the_product_form() {
    let sizes = [6.0, 11.0, 4.0, 25.0];
    let control = 9.0;
    let lambda = |n: f64| (n / (n + control)).sqrt();
    let matrix = |loadings: &[f64]| -> Vec<Vec<f64>> {
        (0..loadings.len()).map(|i| (0..loadings.len()).map(|j| if i == j { 1.0 } else { loadings[i] * loadings[j] }).collect()).collect()
    };
    for side in [Side::Two, Side::One] {
        for m in 1..=sizes.len() {
            // Three comparisons or more fix each λ; two fix only their product.
            let by_size = Dunnett::new(control, &sizes[..m], side);
            let by_correlation =
                Dunnett::with_correlations(&matrix(&sizes[..m].iter().map(|n| lambda(*n)).collect::<Vec<_>>()), side).unwrap();
            for (c, nu) in [(0.7, 5.0), (2.4, 12.0), (6.0, 40.0)] {
                let (a, b) = (by_size.sf(c, nu), by_correlation.sf(c, nu));
                assert!((a - b).abs() <= 2e-14 * a, "{side:?}, {m}, c {c}: {a:e} and {b:e}");
            }
        }
        let equal = Dunnett::with_correlations(&matrix(&[0.5f64.sqrt(); 6]), side).unwrap();
        let same = Dunnett::new(7.0, &[7.0; 6], side);
        assert!((equal.isf(0.05, 20.0) - same.isf(0.05, 20.0)).abs() < 1e-13);
    }
    // Two-sided comparisons do not know a statistic's sign; one-sided ones do.
    let turned = matrix(&[0.6, -0.7, 0.8]);
    let plain = Dunnett::with_correlations(&matrix(&[0.6, 0.7, 0.8]), Side::Two).unwrap();
    let two = Dunnett::with_correlations(&turned, Side::Two).unwrap();
    assert!((two.sf(2.0, 9.0) - plain.sf(2.0, 9.0)).abs() < 1e-15);
    assert!(Dunnett::with_correlations(&turned, Side::One).is_none());
    let mut four = matrix(&[0.6, 0.7, 0.8, 0.5]);
    (four[0][3], four[3][0]) = (0.31, 0.31);
    assert!(Dunnett::with_correlations(&four, Side::Two).is_none());
    // λ₁² would be 0.8·0.8/0.5, past 1: possible correlations, but no product.
    let three = vec![vec![1.0, 0.8, 0.8], vec![0.8, 1.0, 0.5], vec![0.8, 0.5, 1.0]];
    assert!(Dunnett::with_correlations(&three, Side::Two).is_none());
}
