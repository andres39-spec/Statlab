//! The probability functions against the references v1's src/data/distributions.ts passes
//! (src/data/distributions.test.ts): mpmath at 40 digits, checked against SciPy, in
//! src/data/references/distributions.json; the NIST/SEMATECH e-Handbook tables; and the edges.

use serde_json::Value;
use statlab_core::distributions::*;

/// Significant digits two values share: 16 when they are equal.
fn digits(actual: f64, expected: f64) -> f64 {
    if actual == expected { 16.0 } else { -((actual - expected).abs() / expected.abs().max(f64::MIN_POSITIVE)).log10() }
}

fn close(actual: Option<f64>, expected: f64, places: i32) {
    let actual = actual.expect("a value");
    // Vitest's toBeCloseTo: |actual − expected| < 10^−places / 2.
    assert!((actual - expected).abs() < 10f64.powi(-places) / 2.0, "{actual} is not {expected} to {places} places");
}

#[test]
fn reproduces_the_reference_values() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/data/references/distributions.json");
    let references: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let cases = references["cases"].as_array().unwrap();
    let mut names: Vec<&str> = cases.iter().map(|case| case[0].as_str().unwrap()).collect();
    names.sort();
    names.dedup();
    let mut every: Vec<&str> =
        DISTRIBUTION_FUNCTIONS.iter().map(|(name, _)| *name).filter(|name| !["FACT", "COMBIN"].contains(name)).collect();
    every.sort();
    assert_eq!(names, every, "the references cover every distribution function");
    for case in cases {
        let name = case[0].as_str().unwrap();
        let args: Vec<f64> = case[1].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let expected = case[2].as_f64().unwrap();
        let actual = call(name, &args).unwrap_or_else(|| panic!("{name}{args:?} gave no value"));
        assert!(digits(actual, expected) >= 12.0, "{name}{args:?} = {actual}, not {expected}");
    }
}

#[test]
fn reproduces_the_nist_sematech_tables() {
    // 1.3.6.7.1: the area from the mean to z.
    close(normal_cdf(1.96, 0.0, 1.0).map(|p| p - 0.5), 0.475, 5);
    close(normal_cdf(3.0, 0.0, 1.0).map(|p| p - 0.5), 0.49865, 5);
    // 1.3.6.7.2 to 1.3.6.7.4: critical values of t, F and chi-square.
    close(t_inv(0.975, 1.0), 12.706, 3);
    close(t_inv(0.95, 5.0), 2.015, 3);
    close(t_inv(0.975, 10.0), 2.228, 3);
    close(t_inv(0.995, 20.0), 2.845, 3);
    close(f_inv(0.95, 3.0, 10.0), 3.708, 3);
    close(f_inv(0.99, 5.0, 20.0), 4.103, 3);
    close(chi_square_inv(0.95, 1.0), 3.841, 3);
    close(chi_square_inv(0.95, 10.0), 18.307, 3);
    close(chi_square_inv(0.05, 10.0), 3.94, 3);
}

#[test]
fn gives_the_quality_engineering_textbook_values() {
    close(normal_cdf(-3.0, 0.0, 1.0).map(|p| p * 1e6), 1349.898, 3);
    close(normal_cdf(4.5, 0.0, 1.0).map(|p| (1.0 - p) * 1e6), 3.398, 3);
    close(normal_cdf(10.05, 10.01, 0.012), normal_cdf((10.05 - 10.01) / 0.012, 0.0, 1.0).unwrap(), 15);
    assert_eq!(normal_inv(0.5, 25.4, 0.1), Some(25.4));
    close(normal_pdf(10.0, 10.0, 2.0), normal_pdf(0.0, 0.0, 1.0).unwrap() / 2.0, 15);
}

#[test]
fn undoes_each_function_with_its_inverse() {
    for p in [1e-12, 1e-6, 0.01, 0.3, 0.5, 0.7, 0.99, 1.0 - 1e-6] {
        assert!(digits(normal_cdf(normal_inv(p, 0.0, 1.0).unwrap(), 0.0, 1.0).unwrap(), p) >= 13.0, "{p}");
        assert!(digits(t_cdf(t_inv(p, 3.0).unwrap(), 3.0).unwrap(), p) >= 12.0, "{p}");
        assert!(digits(chi_square_cdf(chi_square_inv(p, 7.0).unwrap(), 7.0).unwrap(), p) >= 12.0, "{p}");
        assert!(digits(f_cdf(f_inv(p, 4.0, 9.0).unwrap(), 4.0, 9.0).unwrap(), p) >= 12.0, "{p}");
    }
    for p in [1e-9, 0.01, 0.3, 0.5, 0.7, 0.99, 1.0 - 1e-9] {
        let round = |cdf: Option<f64>| digits(cdf.unwrap(), p);
        assert!(round(lognormal_cdf(lognormal_inv(p, 2.0, 0.4, 0.0).unwrap(), 2.0, 0.4, 0.0)) >= 12.0, "{p}");
        // With a threshold, x − threshold loses a digit where x is close to the threshold.
        assert!(round(lognormal_cdf(lognormal_inv(p, 2.0, 0.4, 3.0).unwrap(), 2.0, 0.4, 3.0)) >= 11.0, "{p}");
        assert!(round(exponential_cdf(exponential_inv(p, 5.0, 0.0).unwrap(), 5.0, 0.0)) >= 12.0, "{p}");
        assert!(round(weibull_cdf(weibull_inv(p, 1.7, 40.0, 0.0).unwrap(), 1.7, 40.0, 0.0)) >= 12.0, "{p}");
        assert!(round(weibull_cdf(weibull_inv(p, 1.7, 40.0, 2.0).unwrap(), 1.7, 40.0, 2.0)) >= 11.0, "{p}");
        assert!(round(gamma_cdf(gamma_inv(p, 0.6, 3.0, 0.0).unwrap(), 0.6, 3.0, 0.0)) >= 12.0, "{p}");
        assert!(round(gamma_cdf(gamma_inv(p, 40.0, 0.5, -1.0).unwrap(), 40.0, 0.5, -1.0)) >= 12.0, "{p}");
        assert!(round(beta_cdf(beta_inv(p, 0.7, 4.0).unwrap(), 0.7, 4.0)) >= 11.0, "{p}");
        assert!(round(beta_cdf(beta_inv(p, 30.0, 2.0).unwrap(), 30.0, 2.0)) >= 11.0, "{p}");
    }
}

#[test]
fn gives_the_smallest_count_whose_cumulative_probability_reaches_p() {
    for k in [0.0, 1.0, 3.0, 7.0, 10.0_f64] {
        assert_eq!(binomial_inv(binomial_cdf(k, 10.0, 0.3).unwrap(), 10.0, 0.3), Some(k));
        assert_eq!(binomial_inv((binomial_cdf(k, 10.0, 0.3).unwrap() * 1.000001).min(1.0), 10.0, 0.3), Some((k + 1.0).min(10.0)));
        assert_eq!(poisson_inv(poisson_cdf(k, 4.2).unwrap(), 4.2), Some(k));
        assert_eq!(poisson_inv(poisson_cdf(k, 4.2).unwrap() * 1.000001, 4.2), Some(k + 1.0));
    }
    assert_eq!(poisson_inv(0.5, 1e6), Some(1e6));
    // Past 2^53 whole numbers run together (k - 1 == k), so no search could end: no value, at once.
    let start = std::time::Instant::now();
    assert_eq!(poisson_inv(0.5, 1e308), None);
    assert_eq!(poisson_inv(0.5, 2f64.powi(60)), None);
    assert!(start.elapsed().as_secs_f64() < 1.0);
    assert_eq!(binomial_inv(0.5, 100000.0, 0.5), Some(50000.0));
    assert_eq!(integer_inv(0.5, 1.0, 6.0), Some(3.0));
    assert_eq!(integer_inv(0.51, 1.0, 6.0), Some(4.0));
    assert_eq!(integer_inv(1.0, 1.0, 6.0), Some(6.0));
    assert_eq!(integer_inv(0.0, -3.0, 3.0), Some(-3.0));
}

#[test]
fn is_symmetric_where_the_distribution_is() {
    assert!(digits(t_inv(0.025, 10.0).unwrap(), -t_inv(0.975, 10.0).unwrap()) >= 14.0);
    assert!(digits(normal_inv(0.1, 0.0, 1.0).unwrap(), -normal_inv(0.9, 0.0, 1.0).unwrap()) >= 14.0);
}

#[test]
fn gives_no_value_for_parameters_outside_their_range() {
    assert_eq!(normal_cdf(1.0, 0.0, 0.0), None);
    assert_eq!(normal_inv(0.0, 0.0, 1.0), None);
    assert_eq!(normal_inv(1.0, 0.0, 1.0), None);
    assert_eq!(normal_inv(1.2, 0.0, 1.0), None);
    assert_eq!(t_cdf(1.0, 0.0), None);
    assert_eq!(t_inv(1.0, 5.0), None);
    assert_eq!(chi_square_cdf(1.0, -2.0), None);
    assert_eq!(f_inv(0.5, 3.0, 0.0), None);
    assert_eq!(binomial_pdf(1.0, 2.5, 0.5), None);
    assert_eq!(binomial_cdf(1.0, 10.0, 1.5), None);
    assert_eq!(poisson_cdf(1.0, -1.0), None);
    assert_eq!(lognormal_cdf(1.0, 0.0, 0.0, 0.0), None);
    assert_eq!(exponential_cdf(1.0, -1.0, 0.0), None);
    assert_eq!(weibull_inv(0.5, 0.0, 1.0, 0.0), None);
    assert_eq!(gamma_cdf(1.0, 1.0, 0.0, 0.0), None);
    assert_eq!(beta_inv(1.5, 2.0, 2.0), None);
    assert_eq!(uniform_cdf(1.0, 3.0, 3.0), None);
    assert_eq!(integer_pdf(1.0, 1.5, 6.0), None);
    assert_eq!(integer_pdf(1.0, 6.0, 1.0), None);
    assert_eq!(binomial_inv(0.5, 10.0, 2.0), None);
    assert_eq!(poisson_inv(1.0, 3.0), None);
}

#[test]
fn handles_the_ends_of_each_range() {
    assert_eq!(chi_square_cdf(0.0, 3.0), Some(0.0));
    assert_eq!(chi_square_cdf(-1.0, 3.0), Some(0.0));
    assert_eq!(chi_square_inv(0.0, 3.0), Some(0.0));
    assert_eq!(chi_square_inv(1.0, 3.0), None);
    assert_eq!(f_cdf(0.0, 2.0, 5.0), Some(0.0));
    assert_eq!(t_cdf(0.0, 7.0), Some(0.5));
    assert_eq!(t_inv(0.5, 7.0), Some(0.0));
    assert_eq!(lognormal_cdf(5.0, 0.0, 1.0, 5.0), Some(0.0));
    assert_eq!(lognormal_inv(0.0, 0.0, 1.0, 5.0), Some(5.0));
    assert_eq!(exponential_pdf(1.0, 2.0, 3.0), Some(0.0));
    assert_eq!(exponential_pdf(3.0, 2.0, 3.0), Some(0.5));
    assert_eq!(exponential_inv(0.0, 2.0, 3.0), Some(3.0));
    assert_eq!(exponential_inv(1.0, 2.0, 0.0), None);
    assert_eq!(weibull_pdf(0.0, 0.5, 1.0, 0.0), None);
    assert_eq!(weibull_pdf(0.0, 1.0, 4.0, 0.0), Some(0.25));
    assert_eq!(weibull_pdf(0.0, 2.0, 4.0, 0.0), Some(0.0));
    assert_eq!(gamma_pdf(0.0, 0.5, 1.0, 0.0), None);
    assert_eq!(gamma_pdf(0.0, 1.0, 4.0, 0.0), Some(0.25));
    assert_eq!(gamma_inv(0.0, 2.0, 1.0, 7.0), Some(7.0));
    assert_eq!(beta_pdf(0.0, 1.0, 3.0), Some(3.0));
    assert_eq!(beta_pdf(1.0, 0.5, 0.5), None);
    assert_eq!(beta_pdf(1.2, 2.0, 2.0), Some(0.0));
    assert_eq!(beta_cdf(1.2, 2.0, 2.0), Some(1.0));
    assert_eq!(beta_inv(1.0, 2.0, 2.0), Some(1.0));
    close(beta_inv(0.5, 3.0, 3.0), 0.5, 14);
    assert_eq!(uniform_pdf(4.0, 2.0, 6.0), Some(0.25));
    assert_eq!(uniform_pdf(7.0, 2.0, 6.0), Some(0.0));
    assert_eq!(uniform_cdf(1.0, 2.0, 6.0), Some(0.0));
    assert_eq!(uniform_inv(1.0, 2.0, 6.0), Some(6.0));
    close(integer_pdf(3.7, 1.0, 6.0), 1.0 / 6.0, 15);
    assert_eq!(integer_cdf(6.0, 1.0, 6.0), Some(1.0));
    assert_eq!(integer_cdf(0.0, 1.0, 6.0), Some(0.0));
}

#[test]
fn rounds_counts_down_as_excel_does() {
    assert_eq!(binomial_pdf(2.9, 10.0, 0.1), binomial_pdf(2.0, 10.0, 0.1));
    assert_eq!(poisson_cdf(3.5, 2.0), poisson_cdf(3.0, 2.0));
    assert_eq!(binomial_pdf(-1.0, 10.0, 0.1), Some(0.0));
    assert_eq!(binomial_cdf(-1.0, 10.0, 0.1), Some(0.0));
    assert_eq!(binomial_pdf(11.0, 10.0, 0.1), Some(0.0));
    assert_eq!(binomial_cdf(10.0, 10.0, 0.1), Some(1.0));
    assert_eq!(binomial_pdf(0.0, 5.0, 0.0), Some(1.0));
    assert_eq!(binomial_pdf(5.0, 5.0, 1.0), Some(1.0));
    assert_eq!(poisson_cdf(0.0, 0.0), Some(1.0));
}

#[test]
fn counts_factorials_and_combinations_exactly_while_they_fit() {
    assert_eq!(factorial(0.0), Some(1.0));
    assert_eq!(factorial(10.0), Some(3628800.0));
    assert_eq!(factorial(20.0), Some(2432902008176640000.0));
    assert!(factorial(170.0).unwrap() > 7.25e306);
    assert_eq!(factorial(171.0), None);
    assert_eq!(factorial(-1.0), None);
    assert_eq!(combinations(10.0, 3.0), Some(120.0));
    assert_eq!(combinations(52.0, 5.0), Some(2598960.0));
    assert_eq!(combinations(5.0, 0.0), Some(1.0));
    assert_eq!(combinations(5.0, 6.0), Some(0.0));
    assert_eq!(combinations(60.0, 30.0), Some(118264581564861424.0));
    // Exact in big integers, then to the nearest double, as JavaScript's BigInt and Number give
    // them (values from Node 22); past the largest double, no value.
    assert_eq!(factorial(170.0), Some(7.257415615307999e306));
    assert_eq!(combinations(9007199254740994.0, 2.0), Some(4.056481920730335e31));
    assert_eq!(combinations(2f64.powi(60), 3.0), Some(2.5541592347764813e53));
    assert_eq!(combinations(1e15, 3.0), Some(1.6666666666666617e44));
    assert_eq!(combinations(123456789.0, 7.0), Some(8.673097525120343e52));
    assert_eq!(combinations(1e150, 2.0), Some(4.9999999999999995e299));
    assert_eq!(combinations(1e300, 2.0), None);
}

#[test]
fn fills_optional_arguments_with_their_defaults() {
    assert_eq!(call("NORMCDF", &[0.0]), Some(0.5));
    assert_eq!(call("EXPONINV", &[0.0, 2.0]), Some(0.0));
    assert_eq!(call("NORMCDF", &[]), None);
    assert_eq!(call("NORMCDF", &[0.0, 0.0, 1.0, 1.0]), None);
    assert_eq!(call("NOSUCH", &[1.0]), None);
}
