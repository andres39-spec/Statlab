//! The studentized range distribution against mpmath's at 20 digits
//! (scripts/references/anovaTests.py), relative to the value, out to tails of 1e-11; and its
//! inverse against the tail it inverts.

use serde_json::Value;
use statlab_core::range::{studentized_range_cdf, studentized_range_isf, studentized_range_sf};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/anova-tests.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn agrees_with_mpmath_to_the_last_digits() {
    let refs = references();
    let cases = refs["range"].as_array().unwrap();
    assert!(cases.len() >= 10);
    for case in cases {
        let q = case["q"].as_f64().unwrap();
        let k = case["k"].as_f64().unwrap();
        let nu = case["nu"].as_f64().unwrap_or(f64::INFINITY);
        let expected = case["p"].as_f64().unwrap();
        let actual = if case["upper"].as_bool().unwrap() { studentized_range_sf(q, k, nu) } else { studentized_range_cdf(q, k, nu) };
        assert!((actual - expected).abs() <= 5e-15 * expected, "{case}: {actual}");
    }
}

#[test]
fn two_means_are_students_t() {
    // P(Q > q) = P(|T| > q/√2): 2·P(T > 2/√2 = √2) on 5 degrees of freedom.
    let sf = studentized_range_sf(2.0, 2.0, 5.0);
    assert!((sf - 0.216_437_229_269_685_5).abs() < 1e-16, "{sf}");
    assert!((studentized_range_cdf(2.0, 2.0, 5.0) + sf - 1.0).abs() < 1e-16);
}

#[test]
fn the_inverse_gives_back_its_tail() {
    for (alpha, k, nu) in [
        (0.05, 3.0, 10.0),
        (0.05, 4.0, 16.0),
        (0.01, 10.0, 60.0),
        (1e-6, 5.0, 20.0),
        (0.1, 20.0, 3.0),
        (0.05, 6.0, f64::INFINITY),
        (0.05, 2.0, 7.0),
    ] {
        let q = studentized_range_isf(alpha, k, nu);
        let back = studentized_range_sf(q, k, nu);
        assert!((back - alpha).abs() <= 1e-13 * alpha, "α {alpha} k {k} ν {nu}: q {q} gives {back}");
    }
    // Montgomery's table: q₀.₀₅(4, 16) = 4.05.
    assert!((studentized_range_isf(0.05, 4.0, 16.0) - 4.05).abs() < 0.005);
}

#[test]
fn below_one_degree_of_freedom_its_tails_add_to_one() {
    // The scale's density is unbounded at 0 when ν < 1, and most of the distribution function's
    // mass is at ranges a few units in the last place wide, which the inner integral keeps.
    for nu in [0.2, 0.5, 0.9] {
        for q in [0.01, 1.0, 3.0, 30.0] {
            let (cdf, sf) = (studentized_range_cdf(q, 4.0, nu), studentized_range_sf(q, 4.0, nu));
            assert!(cdf > 0.0 && (cdf + sf - 1.0).abs() < 4e-15, "q {q} ν {nu}: {cdf} + {sf}");
        }
    }
}

#[test]
fn outside_its_arguments_it_has_no_value() {
    assert!(studentized_range_cdf(1.0, 1.0, 5.0).is_nan());
    assert!(studentized_range_sf(1.0, 3.0, 0.0).is_nan());
    assert!(studentized_range_isf(0.0, 3.0, 5.0).is_nan());
    assert_eq!((studentized_range_cdf(0.0, 3.0, 5.0), studentized_range_sf(-1.0, 3.0, 5.0)), (0.0, 1.0));
    assert_eq!((studentized_range_cdf(f64::INFINITY, 3.0, 5.0), studentized_range_sf(f64::INFINITY, 3.0, 5.0)), (1.0, 0.0));
}
