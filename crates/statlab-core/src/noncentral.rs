//! The noncentral t and F distributions behind the power of the t tests and of one-way ANOVA.
//!
//! Noncentral t with ν degrees of freedom and noncentrality λ is T = (Z + λ)/S, S = √(χ²_ν/ν), so
//!
//! P(T ≤ t) = ∫₀^∞ f_ν(s) Φ(t·s − λ) ds,  P(T > t) = ∫₀^∞ f_ν(s) Φ(λ − t·s) ds,
//!
//! each tail integrated on its own, in logarithms, as `range.rs` integrates the studentized range
//! over the same density: nothing cancels, so a tail of 1e-300 keeps its digits as well as one of
//! 0.5. The integrand f_ν(s)·Φ(±(t·s − λ)) is log-concave in s, so it has one peak, which
//! `range::log_integral` finds before summing Gauss-Legendre panels across it. With ν infinite, S
//! is 1 and T is normal.
//!
//! Noncentral F with d₁ and d₂ degrees of freedom and noncentrality λ is a Poisson mixture of
//! central F's: P(F > f) = Σⱼ e^{−λ/2}(λ/2)ʲ/j! · (1 − I_y(d₁/2 + j, d₂/2)), y = d₁f/(d₁f + d₂).
//! Every term is positive, so the sum keeps its digits; it starts at the Poisson weights' mode and
//! goes out both ways until the terms no longer matter. Checked against mpmath at 30 digits
//! (`scripts/references/powerSampleSize.py`).

use crate::incomplete::{beta_inc, gamma_inc};
use crate::range::{Rule, log_integral, log_scale_density, scale_edge};
use crate::scipy::{log_ndtr, poisson_pmf};

/// ln P(T ≤ t), or ln P(T > t) (`upper`), for noncentral t.
fn log_nct(t: f64, nu: f64, lambda: f64, upper: bool) -> f64 {
    let inner = |s: f64| if upper { log_ndtr(lambda - t * s) } else { log_ndtr(t * s - lambda) };
    if nu == f64::INFINITY || t == 0.0 {
        return inner(1.0);
    }
    let rule = Rule::new();
    // As in `range.rs`: the peak lies where the scale's density alone is within e^50 of its peak
    // times the inner probability at s = 1.
    let a = nu / 2.0;
    let height = 50.0 - inner(1.0).max(-745.0);
    let (lo, hi) = (scale_edge(a, height, -1.0), scale_edge(a, height, 1.0));
    let mut g = |u: f64| log_scale_density(u, nu) + inner(u.exp());
    // Φ(±(t·s − λ)) steps from 0 to 1 about s = λ/t over a width of about 1/|λ| in u = ln s, far
    // narrower than the panels the scale's density sets when ν is small and |λ| large (ν = 2,
    // λ = 50 lost six digits), so the step gets a piece of its own: 12/|λ| either side of it, where
    // the normal's argument runs from −12 to 12.
    let ratio = lambda / t;
    if ratio > 0.0 {
        let (star, half) = (ratio.ln(), 12.0 / lambda.abs());
        let (a, b) = ((star - half).max(lo), (star + half).min(hi));
        if a < b && (a > lo || b < hi) {
            let mut pieces = vec![log_integral(&mut g, a, b, &rule)];
            if lo < a {
                pieces.push(log_integral(&mut g, lo, a, &rule));
            }
            if b < hi {
                pieces.push(log_integral(&mut g, b, hi, &rule));
            }
            let top = pieces.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            if !top.is_finite() {
                return top.min(0.0);
            }
            return (top + crate::fsum(pieces.iter().map(|p| (p - top).exp())).ln()).min(0.0);
        }
    }
    log_integral(&mut g, lo, hi, &rule).min(0.0)
}

/// Whether the arguments of noncentral t are ones it has.
fn t_valid(t: f64, nu: f64, lambda: f64) -> bool {
    !(t.is_nan() || nu.is_nan() || lambda.is_nan() || nu <= 0.0 || lambda.is_infinite())
}

/// P(T ≤ t) for noncentral t with ν degrees of freedom and noncentrality λ (`stats.nct.cdf`).
pub fn nct_cdf(t: f64, nu: f64, lambda: f64) -> f64 {
    if !t_valid(t, nu, lambda) {
        return f64::NAN;
    }
    if t.is_infinite() {
        return if t > 0.0 { 1.0 } else { 0.0 };
    }
    log_nct(t, nu, lambda, false).exp()
}

/// P(T > t) for noncentral t with ν degrees of freedom and noncentrality λ (`stats.nct.sf`), to
/// its last digits however small.
pub fn nct_sf(t: f64, nu: f64, lambda: f64) -> f64 {
    if !t_valid(t, nu, lambda) {
        return f64::NAN;
    }
    if t.is_infinite() {
        return if t > 0.0 { 0.0 } else { 1.0 };
    }
    log_nct(t, nu, lambda, true).exp()
}

/// How small a term may be, against the sum so far, before the sum stops.
const NEGLIGIBLE: f64 = 1e-18;

/// P(F > f) for noncentral F with d₁ and d₂ degrees of freedom and noncentrality λ
/// (`stats.ncf.sf`).
pub fn ncf_sf(f: f64, d1: f64, d2: f64, lambda: f64) -> f64 {
    if [f, d1, d2, lambda].iter().any(|v| v.is_nan()) || d1 <= 0.0 || d2 <= 0.0 || lambda < 0.0 || lambda.is_infinite() {
        return f64::NAN;
    }
    if f <= 0.0 {
        return 1.0;
    }
    if f.is_infinite() {
        return 0.0;
    }
    let (y, ym) = (d1 * f / (d1 * f + d2), d2 / (d1 * f + d2));
    let mu = lambda / 2.0;
    let tail = |j: f64| beta_inc(d1 / 2.0 + j, d2 / 2.0, y, ym, true);
    if mu == 0.0 {
        return tail(0.0);
    }
    let mode = mu.floor();
    let mut terms: Vec<f64> = Vec::new();
    let mut total = 0.0;
    // Upward from the mode: the tails rise with j, so once one is 1 the rest are the Poisson
    // weights' own upper tail, P(J ≥ j) = P(j, μ), the lower regularized gamma function.
    let mut j = mode;
    loop {
        let weight = poisson_pmf(j, mu);
        let q = tail(j);
        if q >= 1.0 {
            let rest = if j == 0.0 { 1.0 } else { gamma_inc(j, mu, false) };
            terms.push(rest);
            total += rest;
            break;
        }
        terms.push(weight * q);
        total += weight * q;
        if weight <= NEGLIGIBLE * total || weight == 0.0 {
            break;
        }
        j += 1.0;
    }
    // Downward: the tails fall with j, so a weight below the floor ends it.
    let mut j = mode - 1.0;
    while j >= 0.0 {
        let weight = poisson_pmf(j, mu);
        if weight <= NEGLIGIBLE * total || weight == 0.0 {
            break;
        }
        let term = weight * tail(j);
        terms.push(term);
        total += term;
        if term <= NEGLIGIBLE * total {
            break;
        }
        j -= 1.0;
    }
    crate::fsum(terms.iter().copied()).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(got: f64, want: f64, tolerance: f64) {
        assert!(((got - want) / want).abs() < tolerance, "{got} against {want}");
    }

    #[test]
    fn noncentral_t_against_mpmath() {
        // mpmath at 30 digits, the integral over the scale's density (powerSampleSize.py).
        close(nct_sf(2.0, 10.0, 1.5), 0.340_845_927_557_809_2, 1e-14);
        close(nct_cdf(-2.0, 10.0, 1.5), 0.000_734_748_996_254_364_5, 1e-14);
        close(nct_sf(1.0, 1.0, 0.0), 0.25, 1e-14);
    }

    #[test]
    fn noncentral_t_is_normal_without_degrees_of_freedom_to_lose() {
        close(nct_sf(1.0, f64::INFINITY, 2.0), crate::scipy::ndtr(1.0), 1e-15);
    }

    #[test]
    fn noncentral_f_without_noncentrality_is_central() {
        let (_, upper) = (0.0, beta_inc(1.0, 6.0, 2.0 * 3.0 / (2.0 * 3.0 + 12.0), 12.0 / (2.0 * 3.0 + 12.0), true));
        close(ncf_sf(3.0, 2.0, 12.0, 0.0), upper, 1e-15);
    }
}
