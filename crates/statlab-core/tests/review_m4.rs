//! The M4 review of the numerical core: cases the second review found off, each held to mpmath at
//! 60 digits (or a closed form), with the inputs as the doubles written here.

#![allow(clippy::excessive_precision, reason = "mpmath's values, to 20 digits")]

use statlab_core::constants::c4;
use statlab_core::incomplete::{beta_inc, beta_inc_inv, gamma_inc_inv};
use statlab_core::scipy::binomial_pmf;

fn close(got: f64, want: f64, tol: f64, what: &str) {
    let rel = ((got - want) / want).abs();
    assert!(rel <= tol, "{what}: {got} against {want}, {rel:e} apart");
}

#[test]
fn beta_with_a_small_shape_and_a_large_one_keeps_its_digits() {
    // F tails with 1 numerator degree of freedom on huge error degrees of freedom.
    close(beta_inc(0.5, 5e5, 3.8399852544566225e-06, 0.9999961600147456, true), 0.05004379860996724854, 1e-13, "F(1, 1e6)");
    close(beta_inc(0.5, 5e7, 9.9999990000001e-08, 0.99999990000001, true), 0.0015654027255227522042, 1e-12, "F(1, 1e8)");
    close(beta_inc(0.5, 1e6, 1.5e-06, 0.9999985, true), 0.083264439573327678409, 1e-13, "(0.5, 1e6)");
    close(beta_inc(0.3, 5e4, 2e-05, 0.99998, true), 0.084325474832523604942, 1e-13, "(0.3, 5e4)");
    close(beta_inc(2e4, 0.7, 0.99997, 3e-05, true), 0.61077108022102782261, 1e-13, "(2e4, 0.7)");
    // Past 1e16 it had left [0, 1].
    close(beta_inc(0.5, 1e18, 1.5e-18, 1.0, true), 0.083264516663550410543, 1e-12, "(0.5, 1e18)");
    // A shape of exactly 1 by its closed form.
    close(beta_inc(1.0, 1e12, 2.999999999997e-12, 0.999999999997, true), 0.049787068367789262561, 1e-13, "(1, 1e12)");
    close(beta_inc(1.0, 1e18, 3e-18, 1.0, true), 0.049787068367863951247, 1e-13, "(1, 1e18)");
}

#[test]
fn beta_stays_monotone_near_a_small_shape() {
    let mut last = 0.0;
    for i in 0..200 {
        let x = 1.4e-6 + f64::from(i) * 1e-9;
        let value = beta_inc(0.5, 1e6, x, 1.0 - x, false);
        assert!(value >= last, "{x}: {value} below {last}");
        last = value;
    }
}

#[test]
fn clopper_pearson_bounds_for_no_events_follow_their_closed_form() {
    for n in [1e3, 1e7, 1e9, 1e12] {
        let (x, _) = beta_inc_inv(0.025, 1.0, n, true);
        let want = -(0.025f64.ln() / n).exp_m1();
        close(x, want, 1e-14, &format!("n = {n}"));
    }
}

#[test]
fn inverses_reach_far_tails() {
    close(gamma_inc_inv(1e-200, 0.5, true), 456.88135039294023878, 1e-14, "gamma 0.5 at 1e-200");
    close(gamma_inc_inv(1e-300, 5.0, true), 713.88597806494430602, 1e-14, "gamma 5 at 1e-300");
    close(gamma_inc_inv(1e-250, 50.0, true), 755.91603490661024083, 1e-14, "gamma 50 at 1e-250");
    close(beta_inc_inv(1e-200, 1.0, 1e4, true).0, 0.045007413978564050278, 1e-13, "beta (1, 1e4) at 1e-200");
}

#[test]
fn binomial_terms_near_every_trial_keep_their_digits() {
    close(binomial_pmf(999_999_999.0, 1e9, 0.999999999), 0.36787944135538189516, 1e-14, "n = 1e9");
    close(binomial_pmf(999_999.0, 1e6, 0.999999), 0.36787962511127020556, 1e-14, "n = 1e6");
}

#[test]
fn c4_holds_its_digits_at_any_size() {
    // √(2/(n − 1))·Γ(n/2)/Γ((n − 1)/2) by mpmath at 40 digits.
    for (n, want) in [(1e4, 0.99997499781235155757), (1e7, 0.9999999749999978125), (1e15, 0.99999999999999975)] {
        close(c4(n), want, 1e-15, &format!("c4({n})"));
    }
}

#[test]
fn dixon_near_one_is_quick_and_exact() {
    use statlab_core::dixon::dixon_sf;
    // Dixon's closed form for three values, (3/π)·atan(√3(1 − r)/(1 + r)).
    let r: f64 = 1.0 - 1e-11;
    let exact = 3.0 / std::f64::consts::PI * (3f64.sqrt() * (1.0 - r) / (1.0 + r)).atan();
    let start = std::time::Instant::now();
    close(dixon_sf(r, 3, 1, 0), exact, 1e-13, "n = 3 at 1 − 1e-11");
    assert!(start.elapsed().as_secs_f64() < 5.0, "took {:?}", start.elapsed());
}

#[test]
fn tolerance_factors_at_ten_million_values() {
    use statlab_core::tolerance::{two_sided_coverage, two_sided_factor};
    let start = std::time::Instant::now();
    let k = two_sided_factor(1e7, 0.01, 1e-6);
    close(two_sided_coverage(k, 1e7, 0.01, false), 1e-6, 1e-9, "coverage at k");
    assert!(start.elapsed().as_secs_f64() < 10.0, "took {:?}", start.elapsed());
}

#[test]
fn far_quantiles_and_ranges() {
    use statlab_core::range::{normal_range_cdf, studentized_range_cdf};
    use statlab_core::scipy::t_quantile;
    // A Cauchy's quantile is −1/tan(πp); at p = 1e-300, −1/(πp). The logarithm of a value near
    // 1e300, about 690, holds it to about 1e-13.
    close(t_quantile(1e-300, 1.0), -1.0 / (std::f64::consts::PI * 1e-300), 2e-13, "t(1e-300, 1)");
    close(t_quantile(1e-300, 2.0), -1.0 / (2.0 * 1e-300f64).sqrt(), 2e-13, "t(1e-300, 2)");
    assert_eq!(normal_range_cdf(1e9, 3.0), 1.0);
    assert!(normal_range_cdf(1e8, 3.0) == 1.0);
    close(studentized_range_cdf(1e7, 3.0, 2.0), 1.0 - 3.65e-14, 1e-15, "q(1e7, 3, 2)");
}

#[test]
fn the_catalogs_chi_square_inverse_reaches_far_tails() {
    use statlab_core::distributions::chi_square_inv;
    close(chi_square_inv(1e-300, 5.0).unwrap(), 3.2334077805831805e-120, 1e-13, "CHISQINV(1e-300, 5)");
    close(chi_square_inv(1e-200, 1e4).unwrap(), 6313.116858649686, 1e-13, "CHISQINV(1e-200, 1e4)");
}
