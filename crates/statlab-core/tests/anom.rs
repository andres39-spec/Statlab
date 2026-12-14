//! The analysis of means' critical values against mpmath's at 20 digits
//! (scripts/references/anomTests.py): the chance Q_k(e) that some deviation of k level means from
//! their grand mean is beyond ±e for a known σ, relative to the value from 1 down to 1e-28, and its
//! studentized form P(M > h) with ν degrees of freedom; then the inverse against the tail it inverts.

use serde_json::Value;
use statlab_core::anom::{anom_isf, anom_sf, projection_sf};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/anom-tests.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn a_known_sigma_agrees_with_mpmath() {
    let refs = references();
    let cases = refs["normal"].as_array().unwrap();
    assert!(cases.len() >= 15);
    for case in cases {
        let e = case["e"].as_f64().unwrap();
        let k = case["k"].as_u64().unwrap() as usize;
        let expected = case["q"].as_f64().unwrap();
        let actual = projection_sf(e, k);
        assert!((actual - expected).abs() <= 4e-15 * expected, "{case}: {actual}");
    }
}

#[test]
fn the_studentized_tail_agrees_with_mpmath() {
    let refs = references();
    let cases = refs["studentized"].as_array().unwrap();
    assert!(cases.len() >= 9);
    for case in cases {
        let h = case["h"].as_f64().unwrap();
        let k = case["k"].as_u64().unwrap() as usize;
        let nu = case["nu"].as_f64().unwrap();
        let expected = case["sf"].as_f64().unwrap();
        let actual = anom_sf(h, k, nu);
        assert!((actual - expected).abs() <= 1e-14 * expected, "{case}: {actual}");
    }
}

#[test]
fn the_inverse_gives_back_its_tail() {
    for (alpha, k, nu) in [
        (0.05, 3, f64::INFINITY),
        (0.05, 3, 10.0),
        (0.01, 5, 20.0),
        (0.001, 10, 30.0),
        (0.1, 20, 3.0),
        (1e-6, 4, 12.0),
        (0.05, 2, 7.0),
        (0.05, 2, f64::INFINITY),
        (0.2, 6, 1.5),
    ] {
        let h = anom_isf(alpha, k, nu);
        let back = anom_sf(h, k, nu);
        assert!((back - alpha).abs() <= 5e-15 * alpha, "α {alpha} k {k} ν {nu}: h {h} gives {back}");
    }
}

#[test]
fn it_lies_between_one_deviations_chance_and_bonferronis() {
    // h is at least one deviation's own t(α/2) and at most Bonferroni's t(α/(2k)); Šidák's
    // t((1 − (1 − α)^(1/k))/2) is above it too, for a known σ, since the deviations are negatively
    // correlated (Nelson's tables: 2.34 for α = 0.05 and k = 3, where Šidák's gives 2.39).
    let h = anom_isf(0.05, 3, f64::INFINITY);
    assert!((h - 2.34).abs() < 0.005, "{h}");
    let sidak = statlab_core::pymath::normal_inv_cdf(1.0 - (1.0 - 0.95f64.powf(1.0 / 3.0)) / 2.0);
    assert!(h < sidak && h > 1.959_963_984_540_054, "{h} {sidak}");
}

#[test]
fn two_levels_are_students_t() {
    // M = |T|: P(M > 2.5) on 7 degrees of freedom is 2·P(T > 2.5).
    let sf = anom_sf(2.5, 2, 7.0);
    assert!((sf - 0.040_992_218_585_752_89).abs() < 1e-16, "{sf}");
    assert!((projection_sf(1.0, 2) - 0.157_299_207_050_285_16).abs() < 1e-16);
}

#[test]
fn outside_its_arguments_it_has_no_value() {
    assert!(anom_sf(1.0, 1, 5.0).is_nan());
    assert!(anom_sf(1.0, 3, 0.0).is_nan());
    assert!(anom_isf(0.0, 3, 5.0).is_nan());
    assert!(anom_isf(1.0, 3, 5.0).is_nan());
    assert_eq!((anom_sf(0.0, 3, 5.0), anom_sf(f64::INFINITY, 3, 5.0)), (1.0, 0.0));
    assert_eq!(projection_sf(0.0, 4), 1.0);
}
