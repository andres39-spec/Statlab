//! Student's t quantile for tails below half a unit in the last place of 1, where 1 − q rounds to
//! 1 (the gate review of P7 found a level of 1e-20 gave no quantile). Each value is SciPy's
//! `t.isf`, held to mpmath's incomplete beta function within 8e-15 of the tail.

use statlab_core::scipy::t_quantile;

#[test]
fn reaches_tails_below_half_an_ulp_of_one() {
    for (q, nu, expected) in [
        (1e-20, 11.0, 179.59605844894884),
        (5e-17, 3.0, 280429.4253211906),
        (1e-30, 50.0, 25.63621256410829),
        (1e-20, 2000.0, 9.363752995330861),
        (1e-18, 999.5, 8.930295536095443),
    ] {
        let upper = -t_quantile(q, nu);
        assert!((upper / expected - 1.0).abs() < 1e-13, "q {q}, ν {nu}: {upper} against {expected}");
    }
}
