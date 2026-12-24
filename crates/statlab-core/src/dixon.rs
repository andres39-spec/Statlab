//! Dixon's ratios for outliers (Dixon 1950, 1951): the chance that a sample of n values from one
//! normal distribution gives a ratio r_ij above r, for the Outlier test (P2).
//!
//! With the values sorted, x₍₁₎ ≤ … ≤ x₍ₙ₎, the ratio for the largest value is
//! r_ij = (x₍ₙ₎ − x₍ₙ₋ᵢ₎)/(x₍ₙ₎ − x₍ⱼ₊₁₎), i = 1 or 2 values at the suspect's end and j = 0, 1 or 2
//! left out at the other; the smallest value's ratio mirrors it and has the same distribution.
//!
//! Let u = x₍ⱼ₊₁₎ and v = x₍ₙ₋ᵢ₎: j values lie below u, m = n − i − j − 2 between u and v, and i
//! above v. The ratio passes r when the largest value passes w = v + c(v − u), c = r/(1 − r), so
//!
//!   P(R > r) = n!/(j! m! i!) ∫∫_{u<v} Φ(u)^j φ(u) [Φ(v) − Φ(u)]^m φ(v) S_i(v, w) dv du,
//!
//! where S_i is the chance that i values all above v include one above w: S₁ = Q(w) and
//! S₂ = Q(w)(2Q(v) − Q(w)), Q the normal upper tail (the order statistics' joint density, as in
//! McBane, Journal of Statistical Software 16(3), 2006, written here for the upper tail). The
//! inner integral runs over s = (v − u)/(1 − r), so that w = u + s and the tail Q(w) keeps its
//! scale however close r is to 1; both are adaptive Gauss-Kronrod quadrature in logarithms, and
//! Φ(v) − Φ(u) is taken without cancellation, so p-values of 1e-100 keep their digits.

use crate::anom::adaptive;
use crate::pymath::lgamma;
use crate::quadrature::leggauss;
use crate::scipy::log_ndtr;

/// ln √(2π).
const LN_SQRT_2PI: f64 = 0.918_938_533_204_672_7;

/// Beyond ±40 the normal density is below 1e-347: nothing there counts.
const EDGE: f64 = 40.0;

fn ln_pdf(x: f64) -> f64 {
    -0.5 * x * x - LN_SQRT_2PI
}

/// ln(eᵃ + eᵇ).
fn ln_add(a: f64, b: f64) -> f64 {
    let (high, low) = if a >= b { (a, b) } else { (b, a) };
    if high == f64::NEG_INFINITY { high } else { high + (low - high).exp().ln_1p() }
}

/// ln(Φ(a + d) − Φ(a)) for d ≥ 0, without the cancellation of the difference.
struct Between {
    nodes: Vec<f64>,
    weights: Vec<f64>,
}

impl Between {
    fn new() -> Between {
        let (nodes, weights) = leggauss(16);
        Between { nodes, weights }
    }

    /// ln(Φ(a + s·g) − Φ(a)) − ln g for a small width s·g (the first branch of `ln`), without
    /// forming ln(s·g), so the factor g can be put back outside an integral.
    fn ln_scaled(&self, a: f64, s: f64, g: f64) -> f64 {
        if s <= 0.0 {
            return f64::NEG_INFINITY;
        }
        let d = s * g;
        let sum: f64 = self
            .nodes
            .iter()
            .zip(&self.weights)
            .map(|(x, weight)| {
                let t = 0.5 * d * (1.0 + x);
                weight * (-a * t - 0.5 * t * t).exp()
            })
            .sum();
        ln_pdf(a) + (0.5 * s * sum).ln()
    }

    fn ln(&self, a: f64, d: f64) -> f64 {
        if d <= 0.0 {
            return f64::NEG_INFINITY;
        }
        let b = a + d;
        if d < 1.0 && d * a.abs().max(b.abs()) < 1.0 {
            // φ(a)·∫₀ᵈ e^(−as − s²/2) ds: the integrand is smooth and changes by less than a factor
            // of e over the interval, so 16 Gauss-Legendre points give it to the last digit.
            let half = 0.5 * d;
            let sum: f64 = self
                .nodes
                .iter()
                .zip(&self.weights)
                .map(|(x, weight)| {
                    let s = half * (1.0 + x);
                    weight * (-a * s - 0.5 * s * s).exp()
                })
                .sum();
            ln_pdf(a) + (half * sum).ln()
        } else if a >= 0.0 {
            // Q(a) − Q(b), Q(b) at most about Q(a)/e.
            let (la, lb) = (log_ndtr(-a), log_ndtr(-b));
            la + (-(lb - la).exp_m1()).ln()
        } else if b <= 0.0 {
            let (la, lb) = (log_ndtr(a), log_ndtr(b));
            lb + (-(la - lb).exp_m1()).ln()
        } else {
            // Across 0, more than a unit wide or away from 0: 1 − Φ(a) − Q(b) does not cancel.
            (-(log_ndtr(a).exp() + log_ndtr(-b).exp())).ln_1p()
        }
    }
}

/// P(R > r): the chance that n values from one normal distribution give Dixon's ratio r_ij above
/// r, for i = 1 or 2 and j = 0, 1 or 2, with n ≥ i + j + 2. NaN for other arguments.
pub fn dixon_sf(r: f64, n: usize, i: usize, j: usize) -> f64 {
    if !(1..=2).contains(&i) || j > 2 || n < i + j + 2 || r.is_nan() {
        return f64::NAN;
    }
    if r <= 0.0 {
        return 1.0;
    }
    if r >= 1.0 {
        return 0.0;
    }
    let m = n - i - j - 2;
    let between = Between::new();
    let gap = 1.0 - r;
    // n!/(j! m! i!), and (1 − r)^(m + 1): 1 − r from dv = (1 − r) ds, and each of the m values
    // between u and v adds a factor 1 − r to the chance Φ(v) − Φ(u), which `scaled` leaves out.
    // Both are put back after the integral, so its logarithms do not carry ln(1 − r).
    let coefficient =
        lgamma(n as f64 + 1.0) - lgamma(j as f64 + 1.0) - lgamma(m as f64 + 1.0) - lgamma(i as f64 + 1.0) + (m + 1) as f64 * (-r).ln_1p();
    let scaled = |a: f64, s: f64| {
        let t = s * gap;
        if t < 1.0 && t * a.abs().max((a + t).abs()) < 1.0 { between.ln_scaled(a, s, gap) } else { between.ln(a, t) - gap.ln() }
    };
    let mut outer = |u: f64| {
        let reach = EDGE - u;
        if reach <= 0.0 {
            return 0.0;
        }
        let low = ln_pdf(u) + if j > 0 { j as f64 * log_ndtr(u) } else { 0.0 };
        // The integrand's logarithm near s = 0. Far out in u it reaches −1,000 and more, whose
        // rounding, about 10⁻¹³ of each value, no inner integral can get under; those integrals
        // count for nothing in the whole, so they are asked only for what their values hold
        // (asking for 10⁻¹⁴ there split each into 4,000 pieces, 8 s a p-value as r nears 1).
        let size = (low + ln_pdf(u) + log_ndtr(-u)).abs() + m as f64 * ln_pdf(u).abs();
        let mut inner = |s: f64| {
            let t = s * gap;
            let (v, w) = (u + t, u + s);
            let mut value = low + ln_pdf(v) + log_ndtr(-w);
            if m > 0 {
                value += m as f64 * scaled(u, s);
            }
            if i == 2 {
                // 2Q(v) − Q(w) = Q(v) + (Φ(w) − Φ(v)).
                value += ln_add(log_ndtr(-v), between.ln(v, s - t));
            }
            value.exp()
        };
        let tolerance = 1e-14f64.max(16.0 * f64::EPSILON * size);
        adaptive(&mut inner, 0.0, reach, (reach / 4.0).ceil().max(1.0) as usize, tolerance)
    };
    (coefficient.exp() * adaptive(&mut outer, -EDGE, EDGE, 16, 1e-13)).min(1.0)
}

/// The ratio for the largest value and for the smallest, (x₍ₙ₎ − x₍ₙ₋ᵢ₎)/(x₍ₙ₎ − x₍ⱼ₊₁₎) and
/// (x₍ᵢ₊₁₎ − x₍₁₎)/(x₍ₙ₋ⱼ₎ − x₍₁₎), of sorted values; NaN where its range is 0. A range past the
/// largest double (1e308 and −1e308) is taken on the values halved, which is exact and leaves the
/// ratio as it is.
pub fn dixon_ratios(sorted: &[f64], i: usize, j: usize) -> (f64, f64) {
    let n = sorted.len();
    if n < i + j + 2 {
        return (f64::NAN, f64::NAN);
    }
    let ratio = |top: f64, inner: f64, bottom: f64| {
        let (mut gap, mut range) = (top - inner, top - bottom);
        if range.is_infinite() {
            (gap, range) = (0.5 * top - 0.5 * inner, 0.5 * top - 0.5 * bottom);
        }
        if range > 0.0 { gap / range } else { f64::NAN }
    };
    let high = ratio(sorted[n - 1], sorted[n - 1 - i], sorted[j]);
    let low = ratio(-sorted[0], -sorted[i], -sorted[n - 1 - j]);
    (low, high)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_past_the_largest_double_keeps_its_ratio() {
        let (low, high) = dixon_ratios(&[-1e308, 0.0, 1e308, 1.7e308], 1, 0);
        // Halved, each value is rounded once more: within a unit or two in the last place.
        assert!((high / (0.7 / 2.7) - 1.0).abs() < 5e-16, "{high}");
        assert!((low / (1.0 / 2.7) - 1.0).abs() < 5e-16, "{low}");
    }

    #[test]
    fn rorabacher_s_critical_values_of_r10_give_back_their_level() {
        // Rorabacher (1991), Table 1, α = 0.05 two-sided: half of it on each end. Within 0.0015,
        // since the table's third decimal is off at four and six values: a simulation of 2·10⁷
        // samples puts its 0.829 and 0.625 at tails of 0.0252 and 0.0257, as these do.
        for (n, critical) in [(3, 0.970), (4, 0.829), (5, 0.710), (6, 0.625), (7, 0.568), (8, 0.526), (9, 0.493), (10, 0.466)] {
            let p = dixon_sf(critical, n, 1, 0);
            assert!((p - 0.025).abs() < 0.0015, "n = {n}: {p}");
        }
    }

    #[test]
    fn three_values_follow_dixon_s_closed_form() {
        // For n = 3, P(r₁₀ > r) = (3/π)·atan(√3(1 − r)/(1 + r)) (Dixon 1950).
        for r in [1e-9, 0.01, 0.2, 0.5, 0.7, 0.9, 0.97, 0.999, 1.0 - 1e-9] {
            let exact = 3.0 / std::f64::consts::PI * (3f64.sqrt() * (1.0 - r) / (1.0 + r)).atan();
            let p = dixon_sf(r, 3, 1, 0);
            assert!((p - exact).abs() <= 1e-14 * exact, "{r}: {p} against {exact}");
        }
    }

    #[test]
    fn the_tail_runs_from_1_to_0() {
        // Its ends, and a tail that falls as r rises.
        assert_eq!(dixon_sf(0.0, 3, 1, 0), 1.0);
        assert_eq!(dixon_sf(1.0, 3, 1, 0), 0.0);
        let mut last = 1.0;
        for k in 1..20 {
            let p = dixon_sf(f64::from(k) / 20.0, 3, 1, 0);
            assert!(p < last && p > 0.0, "{k}: {p}");
            last = p;
        }
    }
}
