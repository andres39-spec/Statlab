//! The incomplete gamma and beta functions and their inverses against mpmath at 40 digits
//! (its `gammainc` and `betainc`, or for shapes past 1,000 the integral of the density by
//! Gauss-Legendre quadrature over ±60 standard deviations; the inverses by bisection on ln x).

#![allow(clippy::excessive_precision, reason = "mpmath's values, to 17 digits")]

use statlab_core::incomplete::{beta_inc, beta_inc_inv, gamma_inc, gamma_inc_inv};

fn close(actual: f64, expected: f64, tolerance: f64, what: &str) {
    let error = if expected == 0.0 { actual.abs() } else { ((actual - expected) / expected).abs() };
    assert!(error <= tolerance, "{what}: {actual:e} against {expected:e}, relative error {error:e}");
}

/// The beta function's: 13 digits below shapes of a million; beyond, its continued fraction takes
/// about 9·√(a + b) terms, each rounded, and near the mean starts from 1 − (a + b)x/(a + 1), close
/// to 0: 4·10⁻¹² at 10⁹. Boost turns to DiDonato and Morris's asymptotic expansion there, not
/// ported. The gamma function takes Temme's expansion near the mean at large shapes (temme.rs), as
/// SciPy does, and keeps 14 digits everywhere these cases go.
fn shape_tolerance(size: f64) -> f64 {
    if size < 1e6 {
        1e-13
    } else if size < 1e8 {
        1e-12
    } else {
        5e-12
    }
}

#[test]
fn gamma_tails_keep_their_digits_from_tiny_to_huge_shapes() {
    // (a, x, P(a, x), Q(a, x))
    let cases = [
        (1e4, 1e4, 0.5013298083399552, 0.4986701916600448),
        (1e4, 1.01e4, 0.84134875044717962, 0.15865124955282038),
        (1e5, 1e5, 0.50042052211036518, 0.49957947788963482),
        (1e5, 99000.0, 0.00075741992117476797, 0.99924258007882523),
        (1e7, 10003000.0, 0.82861182933187048, 0.17138817066812952),
        (1e9, 999950000.0, 0.056921341719160557, 0.94307865828083944),
        (1e9, 1000190000.0, 0.99999999906062528, 9.3937471896372776e-10),
        // Three standard deviations from a mean of 10¹², by quadrature at 30 digits.
        (1000003000000.0, 1e12, 0.001349906156697704, 0.99865009384330229),
        (999997000001.0, 1e12, 0.99865010566157802, 0.0013498943384219766),
        (0.001, 1.0, 0.99978039164241444, 0.0002196083575855564),
        (0.5, 0.1, 0.34527915398142298, 0.65472084601857702),
        (0.01, 1e-5, 0.8963367982671972, 0.1036632017328028),
        (3.0, 0.2, 0.0011484812448621326, 0.99885151875513787),
        (30.0, 45.0, 0.9926628007022035, 0.0073371992977965036),
        (2.5, 3.5, 0.77935969206328921, 0.22064030793671079),
        (0.2, 0.7, 0.91521960195630549, 0.084780398043694508),
    ];
    for (a, x, p, q) in cases {
        let tolerance = 1e-14;
        close(gamma_inc(a, x, false), p, tolerance, &format!("P({a}, {x})"));
        close(gamma_inc(a, x, true), q, tolerance, &format!("Q({a}, {x})"));
    }
}

#[test]
fn gamma_tails_at_their_edges() {
    assert_eq!(gamma_inc(2.0, 0.0, false), 0.0);
    assert_eq!(gamma_inc(2.0, 0.0, true), 1.0);
    assert_eq!(gamma_inc(2.0, f64::INFINITY, false), 1.0);
    assert!(gamma_inc(0.0, 1.0, false).is_nan());
    assert!(gamma_inc(1.0, -1.0, false).is_nan());
    assert!(gamma_inc(f64::NAN, 1.0, true).is_nan());
}

#[test]
fn beta_tails_keep_their_digits_from_tiny_to_huge_shapes() {
    // (a, b, x, I_x(a, b), 1 − I_x(a, b))
    let cases = [
        (100.0, 1000.0, 0.01, 6.2664008509173156e-61, 1.0),
        (100.0, 1000.0, 0.1, 0.85252082374192765, 0.14747917625807235),
        (30.0, 0.01, 0.99, 0.009157596690058801, 0.9908424033099412),
        (0.01, 1000.0, 1e-5, 0.96034276341683165, 0.03965723658316835),
        (0.5, 0.5, 0.3, 0.36901011956554538, 0.63098988043445462),
        (2.0, 3.0, 0.4, 0.52480000000000004, 0.47519999999999996),
        (1e5, 1e5, 0.501, 0.81445325544244325, 0.18554674455755675),
        (1e6, 3e6, 0.25, 0.50007677648068159, 0.49992322351931841),
        (5e8, 5e8, 0.49999, 0.26354462846354894, 0.73645537153645106),
        (1e7, 10.0, 0.9999992, 0.71662341497475167, 0.28337658502524833),
    ];
    for (a, b, x, lower, upper) in cases {
        let tolerance = shape_tolerance(a + b);
        close(beta_inc(a, b, x, 1.0 - x, false), lower, tolerance, &format!("I({a}, {b}, {x})"));
        close(beta_inc(a, b, x, 1.0 - x, true), upper, tolerance, &format!("1 − I({a}, {b}, {x})"));
    }
}

#[test]
fn gamma_quantiles_are_found_in_log_space() {
    // (a, p, x with P(a, x) = p)
    let cases = [
        (0.01, 0.5, 4.4655350189103551e-31),
        (5.0, 0.01, 1.279106080093603),
        (5.0, 0.999, 14.794149222537208),
        (50.0, 0.5, 49.667064617994228),
    ];
    for (a, p, x) in cases {
        close(gamma_inc_inv(p, a, false), x, 1e-13, &format!("P⁻¹({p}, {a})"));
        close(gamma_inc_inv(1.0 - p, a, true), x, 1e-12, &format!("Q⁻¹({}, {a})", 1.0 - p));
    }
    // Below the smallest double: x is 5.7e-1001 and 7.4e-524.
    assert_eq!(gamma_inc_inv(1e-10, 0.01, false), 0.0);
    assert_eq!(gamma_inc_inv(0.3, 0.001, false), 0.0);
    assert_eq!(gamma_inc_inv(0.0, 2.0, false), 0.0);
    assert_eq!(gamma_inc_inv(1.0, 2.0, false), f64::INFINITY);
    assert_eq!(gamma_inc_inv(0.0, 2.0, true), f64::INFINITY);
    assert!(gamma_inc_inv(1.5, 2.0, false).is_nan());
    // Large shapes go round the trip.
    for a in [1e5, 1e7, 1e9] {
        for p in [1e-6, 0.001, 0.5, 0.999] {
            let x = gamma_inc_inv(p, a, false);
            close(gamma_inc(a, x, false), p, 1e-9, &format!("P(a, P⁻¹({p}, {a}))"));
            let x = gamma_inc_inv(p, a, true);
            close(gamma_inc(a, x, true), p, 1e-9, &format!("Q(a, Q⁻¹({p}, {a}))"));
        }
    }
}

#[test]
fn beta_quantiles_keep_both_sides() {
    // (a, b, p, x, 1 − x with I_x(a, b) = p)
    let cases = [
        (0.01, 0.01, 0.3, 6.4281199357186124e-23, 1.0),
        (0.01, 0.01, 0.7, 1.0, 6.4281199357186124e-23),
        (0.5, 2.0, 0.1, 0.0044576818876213751, 0.99554231811237862),
        (2.0, 3.0, 0.9, 0.6795394162781817, 0.3204605837218183),
        (0.01, 5.0, 0.5, 9.8922404241125399e-32, 1.0),
        (5.0, 0.01, 0.5, 1.0, 9.8922404241125399e-32),
    ];
    for (a, b, p, x, y) in cases {
        let (lower_x, lower_y) = beta_inc_inv(p, a, b, false);
        close(lower_x, x, 1e-12, &format!("x of I⁻¹({p}, {a}, {b})"));
        close(lower_y, y, 1e-12, &format!("y of I⁻¹({p}, {a}, {b})"));
        let (upper_x, upper_y) = beta_inc_inv(1.0 - p, a, b, true);
        close(upper_x, x, 1e-12, &format!("x of (1 − I)⁻¹({}, {a}, {b})", 1.0 - p));
        close(upper_y, y, 1e-12, &format!("y of (1 − I)⁻¹({}, {a}, {b})", 1.0 - p));
    }
    // The 0.01% and 99.99% points of a beta(0.01, 0.01) are about 10⁻³⁷⁰ from its ends, below the
    // smallest double: I_x at x = 5·10⁻³²⁴ is already 2.9·10⁻⁴.
    assert_eq!(beta_inc_inv(1e-4, 0.01, 0.01, false), (0.0, 1.0));
    assert_eq!(beta_inc_inv(1e-4, 0.01, 0.01, true), (1.0, 0.0));
    close(beta_inc(0.01, 0.01, 5e-324, 1.0, false), 2.9240060143152988e-4, 1e-12, "I at the smallest double");
    assert_eq!(beta_inc_inv(0.0, 2.0, 3.0, false), (0.0, 1.0));
    assert_eq!(beta_inc_inv(1.0, 2.0, 3.0, false), (1.0, 0.0));
    for (a, b) in [(1e5, 1e5), (1e6, 3e6), (5e8, 5e8)] {
        for p in [1e-6, 0.001, 0.5, 0.999] {
            let (x, y) = beta_inc_inv(p, a, b, false);
            close(beta_inc(a, b, x, y, false), p, 1e-8, &format!("I(I⁻¹({p}, {a}, {b}))"));
        }
    }
}

/// Tails of very large shapes, 5 to 37 standard deviations out, by mpmath at 40 digits: the
/// density integrated outward from x in units of its own decay.
#[test]
fn tails_of_very_large_shapes_keep_their_digits_and_are_quick() {
    let cases: [(f64, f64, bool, f64); 31] = [
        (100000.0, 101581.1388300842, true, 3.2633789508069305e-07),
        (100000.0, 98418.8611699158, false, 2.510055744605881e-07),
        (100000.0, 102529.8221281347, true, 1.0561434323529743e-15),
        (100000.0, 97470.1778718653, false, 3.5899904413646246e-16),
        (100000.0, 106324.55532033676, true, 8.644924638428654e-86),
        (100000.0, 93675.44467966324, false, 3.932625047958639e-93),
        (100000.0, 111700.427342623, true, 1.2155908672366893e-278),
        (30000000.0, 30027386.127875257, true, 2.8882980680881615e-07),
        (30000000.0, 29972613.872124743, false, 2.8448680003689375e-07),
        (30000000.0, 30043817.804600414, true, 6.417496112198678e-16),
        (30000000.0, 29956182.195399586, false, 6.030032238053644e-16),
        (30000000.0, 30109544.511501033, true, 4.474720577797008e-89),
        (30000000.0, 29890455.488498967, false, 1.6899943842534037e-89),
        (30000000.0, 30202657.346276913, true, 1.2298307351750516e-298),
        (30000000.0, 29797342.653723087, false, 2.5836058280141223e-301),
        (5000000000.0, 5000353553.390594, true, 2.8681981538003974e-07),
        (5000000000.0, 4999646446.609406, false, 2.864834091460533e-07),
        (5000000000.0, 5000565685.42495, true, 6.235981885872549e-16),
        (5000000000.0, 4999434314.57505, false, 6.205972903488003e-16),
        (5000000000.0, 5001414213.562373, true, 2.859427896561247e-89),
        (5000000000.0, 4998585786.437627, false, 2.651692835826806e-89),
        (5000000000.0, 5002616295.09039, true, 7.269073219422224e-300),
        (5000000000.0, 4997383704.90961, false, 4.508968544319948e-300),
        (50000000000000.0, 50000035355339.06, true, 2.8665325324729385e-07),
        (50000000000000.0, 49999964644660.94, false, 2.8664988918505887e-07),
        (50000000000000.0, 50000056568542.49, true, 6.221110640301195e-16),
        (50000000000000.0, 49999943431457.51, false, 6.220810550708213e-16),
        (50000000000000.0, 50000141421356.234, true, 2.7546627725604987e-89),
        (50000000000000.0, 49999858578643.766, false, 2.7525858976822238e-89),
        (50000000000000.0, 50000261629509.04, true, 5.739259030589916e-300),
        (50000000000000.0, 49999738370490.96, false, 5.711915949668741e-300),
    ];
    let started = std::time::Instant::now();
    for (a, x, upper, want) in cases {
        let got = statlab_core::incomplete::gamma_inc(a, x, upper);
        assert!((got / want - 1.0).abs() < 1e-12, "a {a}, x {x}, upper {upper}: {got} for {want}");
    }
    assert!(started.elapsed().as_secs() < 5, "{:?}", started.elapsed());
}
