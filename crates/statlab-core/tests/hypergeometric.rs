//! The hypergeometric probability of Fisher's exact test against exact fractions: binomial
//! coefficients in 128-bit integers for small samples, and for large ones the ratio of neighbouring
//! probabilities, which is exact, so that P(k + 1)/P(k) = (n1 − k)(e − k)/((k + 1)(n2 − e + k + 1)).

use statlab_core::scipy::hypergeometric_pmf;

fn choose(n: u128, k: u128) -> u128 {
    (0..k).fold(1, |c, i| c * (n - i) / (i + 1))
}

#[test]
fn small_samples_exactly() {
    for (n1, n2, events) in [(10u128, 12u128, 9u128), (5, 5, 5), (30, 7, 20), (1, 40, 3), (25, 25, 50)] {
        let whole = choose(n1 + n2, events) as f64;
        let mut total = 0.0;
        for k in events.saturating_sub(n2)..=n1.min(events) {
            let exact = (choose(n1, k) * choose(n2, events - k)) as f64 / whole;
            let p = hypergeometric_pmf(k as f64, n1 as f64, n2 as f64, events as f64);
            assert!((p - exact).abs() <= 4e-15 * exact, "{n1} {n2} {events} {k}: {p} against {exact}");
            total += p;
        }
        assert!((total - 1.0).abs() < 1e-14, "{total}");
        assert_eq!(hypergeometric_pmf(n1.min(events) as f64 + 1.0, n1 as f64, n2 as f64, events as f64), 0.0);
    }
}

#[test]
fn neighbours_keep_their_exact_ratio_at_counts_near_ten_to_the_ten() {
    let (n1, n2, events): (f64, f64, f64) = (2.0e10 + 4.0, 2.0e10 + 6.0, 2.0e10 + 2.0);
    let mode = ((events + 1.0) * (n1 + 1.0) / (n1 + n2 + 2.0)).floor();
    for k in [mode - 200_000.0, mode - 7.0, mode, mode + 3.0, mode + 150_000.0] {
        let ratio = hypergeometric_pmf(k + 1.0, n1, n2, events) / hypergeometric_pmf(k, n1, n2, events);
        let exact = (n1 - k) * (events - k) / ((k + 1.0) * (n2 - events + k + 1.0));
        assert!((ratio - exact).abs() <= 4e-15, "{k}: {ratio} against {exact}");
    }
}
