//! What the sample size of a tolerance interval rests on: the chance that an interval from n
//! values covers at least a share P of the population, for the normal method (the interval
//! x̄ ± k·s, or the bound x̄ + k·s) and the nonparametric one (order statistics).
//!
//! Coverage is written through its miss, q = 1 − P, which the caller works out from the percent
//! the user gave ((100 − 95)/100 is 0.05 to the last digit, where 1 − 0.95 is not), so a coverage
//! of 99.99% keeps its digits.
//!
//! **Two-sided normal.** With x̄ ~ N(μ, σ²/n) and s² ~ σ²χ²_ν/ν, ν = n − 1, the interval x̄ ± k·s
//! covers at least P of the population when s ≥ r(z)·σ/k, z = (x̄ − μ)√n/σ... more exactly, when
//! Φ(z' + k·s/σ) − Φ(z' − k·s/σ) ≥ P with z' = (x̄ − μ)/σ, which holds when k·s/σ ≥ r(z'), r the
//! half-width with Φ(z' + r) − Φ(z' − r) = P. So (Odeh, Chou and Owen's I(k, n, P))
//!
//! P(coverage ≥ P) = √(2/π) ∫₀^∞ Q_χ²ν(ν r(u/√n)²/k²) e^{−u²/2} du,
//!
//! u = z'√n, Q the chi-square's upper tail; and P(coverage < P) the same with the lower tail, each
//! summed on its own so neither is 1 minus the other. r is solved in logarithms, as
//! Q(r + z) + Q(r − z) = q, bracketed by z + Q⁻¹(q) ≤ r ≤ z + Q⁻¹(q/2); the integral by adaptive
//! Gauss-Kronrod quadrature on [0, 13], past which e^{−u²/2} is below 1e-36.
//!
//! **One-sided normal.** The bound x̄ + k·s covers at least P when T = (z_P√n + Z)/S ≤ k√n, T
//! noncentral t with ν degrees of freedom and noncentrality δ = z_P√n (Faulkenberry and Daly), so
//! k√n is noncentral t's 1 − α quantile and P(coverage > P*) is noncentral t's distribution
//! function at k√n with δ* = z_P*√n.
//!
//! **Nonparametric.** The coverage of an interval between order statistics j spacings apart
//! (j = s − r for (X_r, X_s), j = n − k + 1 for the bound X_k) is Beta(j, n − j + 1), whatever
//! the population, so P(coverage ≥ P) = P(Bin(n, P) ≤ j − 1) (Hahn and Meeker, 1991, p. 170).
//!
//! Checked against mpmath at 30 digits (`scripts/references/sampleSize.py`).

use crate::anom::adaptive;
use crate::incomplete::{beta_inc, beta_inc_inv};
use crate::noncentral::{nct_cdf, nct_sf};
use crate::pymath::normal_inv_cdf;
use crate::roots::brentq;
use crate::scipy::{log_ndtr, ndtr};

/// Q⁻¹(q): the z with P(Z > z) = q.
fn upper_z(q: f64) -> f64 {
    -normal_inv_cdf(q)
}

/// ln(eˣ + eʸ).
fn log_add(x: f64, y: f64) -> f64 {
    let (hi, lo) = if x >= y { (x, y) } else { (y, x) };
    if hi == f64::NEG_INFINITY { hi } else { hi + (lo - hi).exp().ln_1p() }
}

/// The r ≥ 0 with Φ(z + r) − Φ(z − r) = 1 − q, for z ≥ 0 and 0 < q < 1.
fn half_width(z: f64, q: f64) -> f64 {
    let ln_q = q.ln();
    let gap = |r: f64| log_add(log_ndtr(-(r + z)), log_ndtr(-(r - z))) - ln_q;
    let (lo, hi) = ((z + upper_z(q)).max(0.0), z + upper_z(q / 2.0));
    let (at_lo, at_hi) = (gap(lo), gap(hi));
    if at_lo <= 0.0 {
        return lo;
    }
    if at_hi >= 0.0 {
        return hi;
    }
    brentq(gap, lo, hi, 1e-300, 4.0 * f64::EPSILON, 200).map_or(f64::NAN, |root| root.root)
}

/// P(the interval x̄ ± k·s from n normal values covers at least 1 − q of the population), or
/// (`!at_least`) the chance it covers less, for k > 0, n ≥ 2 and 0 < q < 1.
pub fn two_sided_coverage(k: f64, n: f64, q: f64, at_least: bool) -> f64 {
    if !(k > 0.0 && n >= 2.0 && q > 0.0 && q < 1.0) || k.is_infinite() || n.is_infinite() {
        return f64::NAN;
    }
    let nu = n - 1.0;
    let root_n = n.sqrt();
    let mut g = |u: f64| {
        let r = half_width(u / root_n, q);
        let x = nu * (r / k) * (r / k);
        crate::incomplete::gamma_inc(nu / 2.0, x / 2.0, at_least) * (-0.5 * u * u).exp()
    };
    // 1e-13: the chi-square's tail holds about that much of itself far from its middle at
    // millions of degrees of freedom, and asking for 1e-15 there split the integral into 4,000
    // pieces (2 s for each of the dozen probabilities a factor's root takes at 10⁷ values). k
    // moves by far less than its last digit for it, the coverage's slope in k being so steep.
    let total = adaptive(&mut g, 0.0, 13.0, 16, 1e-13);
    (total * std::f64::consts::FRAC_2_PI.sqrt()).clamp(0.0, 1.0)
}

/// The k of a two-sided normal tolerance interval x̄ ± k·s from n values that covers at least
/// 1 − q of the population with confidence 1 − a (a the chance it covers less), for n ≥ 2 and
/// 0 < q, a < 1: where P(coverage < 1 − q) = a, by Brent's method on ln k.
pub fn two_sided_factor(n: f64, q: f64, a: f64) -> f64 {
    if !(n >= 2.0 && q > 0.0 && q < 1.0 && a > 0.0 && a < 1.0) || n.is_infinite() {
        return f64::NAN;
    }
    let ln_a = a.ln();
    let gap = |ln_k: f64| two_sided_coverage(ln_k.exp(), n, q, false).ln() - ln_a;
    // Howe's approximation to start from: z_{q/2} √(ν(1 + 1/n)/χ²_ν,a).
    let nu = n - 1.0;
    let chi = 2.0 * crate::incomplete::gamma_inc_inv(a, nu / 2.0, false);
    let guess = (upper_z(q / 2.0) * (nu * (1.0 + 1.0 / n) / chi).sqrt()).ln();
    // Howe's k is off by about 1/n, and s, which k scales, spreads by about 1/√(2ν) of itself: a
    // first step of that size keeps the probabilities Brent's method sees away from 1e-300, where
    // each took a second at a million values (15 s at ten million and a = 10⁻⁶).
    let step = 0.25f64.min(2.0 / (2.0 * nu).sqrt());
    bracketed(gap, guess, step, true).unwrap_or(f64::NAN).exp()
}

/// The root of `gap`, falling (`falling`) or rising, found by stepping out from `guess` by `step`,
/// doubling each time, until it changes sign, then Brent's method.
fn bracketed(gap: impl Fn(f64) -> f64, guess: f64, step: f64, falling: bool) -> Option<f64> {
    let sign = |x: f64| if falling { gap(x) } else { -gap(x) };
    let (mut lo, mut hi) = (guess - step, guess + step);
    let mut width = step;
    for _ in 0..200 {
        let (at_lo, at_hi) = (sign(lo), sign(hi));
        if at_lo.is_nan() || at_hi.is_nan() {
            return None;
        }
        if at_lo >= 0.0 && at_hi <= 0.0 {
            return brentq(&sign, lo, hi, 1e-300, 4.0 * f64::EPSILON, 300).ok().map(|root| root.root);
        }
        width *= 2.0;
        if at_lo < 0.0 {
            hi = lo;
            lo -= width;
        } else {
            lo = hi;
            hi += width;
        }
    }
    None
}

/// The k√n of a one-sided normal tolerance bound x̄ + k·s (or x̄ − k·s) from n values that covers
/// at least 1 − q of the population with confidence 1 − a: noncentral t's quantile, where
/// P(T > t) = a with ν = n − 1 and δ = z_{1−q}√n.
pub fn one_sided_factor(n: f64, q: f64, a: f64) -> f64 {
    if !(n >= 2.0 && q > 0.0 && q < 1.0 && a > 0.0 && a < 1.0) || n.is_infinite() {
        return f64::NAN;
    }
    let (nu, delta) = (n - 1.0, upper_z(q) * n.sqrt());
    let ln_a = a.ln();
    let gap = |t: f64| nct_sf(t, nu, delta).ln() - ln_a;
    let guess = delta + upper_z(a) * (1.0 + delta * delta / (2.0 * nu)).sqrt();
    bracketed(gap, guess, 0.1 * (1.0 + guess.abs()), true).unwrap_or(f64::NAN)
}

/// The chance that a one-sided bound with k√n = `t` from n values covers more than 1 − q of the
/// population: noncentral t's distribution function at t with δ = z_{1−q}√n.
pub fn one_sided_exceed(t: f64, n: f64, q: f64) -> f64 {
    nct_cdf(t, n - 1.0, upper_z(q) * n.sqrt())
}

/// The q at which a one-sided bound with k√n = `t` from n values has chance `a` of covering more
/// than 1 − q: δ* with noncentral t's distribution function at t equal to a, and q = Q(δ*/√n).
pub fn one_sided_exceed_inv(t: f64, n: f64, a: f64) -> f64 {
    let nu = n - 1.0;
    let ln_a = a.ln();
    // P(T ≤ t) falls as δ rises; it is a at about δ = t − z_a.
    let gap = |delta: f64| nct_cdf(t, nu, delta).ln() - ln_a;
    let guess = t + upper_z(a);
    bracketed(gap, guess, 0.1 * (1.0 + guess.abs()), true).map_or(f64::NAN, |delta| ndtr(-delta / n.sqrt()))
}

/// The q at which the two-sided interval x̄ ± k·s from n values has chance `a` of covering more
/// than 1 − q, for a below the chance it covers 1 − `q_min`: by Brent's method on ln q.
pub fn two_sided_exceed_inv(k: f64, n: f64, a: f64, q_min: f64) -> f64 {
    let ln_a = a.ln();
    // P(coverage ≥ 1 − q) rises with q.
    let gap = |ln_q: f64| two_sided_coverage(k, n, ln_q.exp(), true).ln() - ln_a;
    let top = q_min.ln();
    if gap(top) <= 0.0 {
        return f64::NAN;
    }
    let mut lo = top - 1.0;
    while gap(lo) > 0.0 {
        if lo < -700.0 {
            return f64::NAN;
        }
        lo -= 2.0 * (top - lo);
    }
    brentq(gap, lo, top, 1e-300, 4.0 * f64::EPSILON, 300).map_or(f64::NAN, |root| root.root.exp())
}

/// P(Bin(n, 1 − q) ≤ j − 1): the chance that order statistics j spacings apart, from n values,
/// cover at least 1 − q of a continuous population (`at_least`), or P(Bin(n, 1 − q) ≥ j), the
/// chance they cover less.
pub fn spacings_coverage(j: f64, n: f64, q: f64, at_least: bool) -> f64 {
    if j >= n + 1.0 {
        return if at_least { 1.0 } else { 0.0 };
    }
    beta_inc(n - j + 1.0, j, q, 1.0 - q, !at_least)
}

/// The fewest spacings j, from 1 to `most`, whose order statistics cover at least 1 − q with
/// confidence 1 − a, and whether any does; `most` when none does.
pub fn fewest_spacings(n: f64, q: f64, a: f64, most: f64) -> (f64, bool) {
    if spacings_coverage(most, n, q, false) > a {
        return (most, false);
    }
    // P(coverage < 1 − q) falls as j rises: halve the gap between one that fails and one that holds.
    let (mut lo, mut hi) = (0.0, most);
    while hi - lo > 1.0 {
        let mid = ((lo + hi) / 2.0).floor();
        if spacings_coverage(mid, n, q, false) <= a { hi = mid } else { lo = mid }
    }
    (hi, true)
}

/// The q at which order statistics j spacings apart, from n values, have chance `a` of covering
/// more than 1 − q: I_q(n − j + 1, j) = a.
pub fn spacings_exceed_inv(j: f64, n: f64, a: f64) -> f64 {
    beta_inc_inv(a, n - j + 1.0, j, false).0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(x: f64, y: f64, tolerance: f64) {
        assert!((x - y).abs() <= tolerance * y.abs(), "{x} against {y}");
    }

    #[test]
    fn two_sided_factors_match_the_published_tables() {
        // Odeh and Owen's exact two-sided factor to the digits tables print: n = 10, P = 0.90,
        // 95% confidence, 2.856; and n = 30, P = 0.99, 95%, 3.355 (Howe's approximation 3.351).
        close(two_sided_factor(10.0, 0.1, 0.05), 2.856, 2e-4);
        close(two_sided_factor(30.0, 0.01, 0.05), 3.355, 2e-4);
    }

    #[test]
    fn the_two_tails_add_to_one() {
        for (k, n, q) in [(2.0, 10.0, 0.1), (3.5, 200.0, 0.01), (1.98, 5000.0, 0.05)] {
            let (at_least, less) = (two_sided_coverage(k, n, q, true), two_sided_coverage(k, n, q, false));
            close(at_least + less, 1.0, 1e-14);
        }
    }

    #[test]
    fn one_sided_factors_match_the_published_tables() {
        // Natrella's one-sided factor (e-Handbook 7.2.6.3): n = 10, P = 0.90, 95%: 2.355.
        close(one_sided_factor(10.0, 0.1, 0.05) / 10f64.sqrt(), 2.355, 5e-4);
    }
}
