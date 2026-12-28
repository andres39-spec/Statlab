//! What repairable systems need beyond the usual distributions (P11): the limiting distribution of
//! Anderson and Darling's statistic for a sample from a known distribution, and the exact limits of
//! a power law process's intensity at the end of one system's watch.

use std::f64::consts::PI;

use crate::incomplete::gamma_inc;
use crate::quadrature::leggauss;
use crate::roots::brentq;
use crate::scipy::poisson_log_pmf;

/// P(A² > x) in the limit of many values, for a test against a distribution known in full.
///
/// A² tends to Σ Zⱼ²/(j(j + 1)), and Smirnov's formula gives the upper tail of such a sum from
/// D(u) = Π(1 − u/(j(j + 1))) = −cos((π/2)√(1 + 4u))/(πu): the alternating sum over k of
/// (1/π)∫ e^(−xu/2)/(u√(−D(u))) du between the (2k − 1)th zero of D and the next. With
/// √(1 + 4u) = 4k + s, s runs from −1 to 1, and Gauss and Chebyshev's rule takes the square roots at
/// both ends, so that a tail keeps its digits however small it is.
pub fn anderson_darling_tail(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    // Below 0.01 the other side is under 1e-50; above 1500 the tail is below the smallest double.
    if x < 0.01 {
        return 1.0;
    }
    if x > 1500.0 {
        return 0.0;
    }
    // e^(−xu/2) falls by e^(4kx) over an interval, which a polynomial of about this degree follows.
    let nodes = 40 + (3.0 * x) as usize;
    let mut total = 0.0;
    for k in 1..400 {
        let mut part = 0.0;
        for i in 0..nodes {
            let angle = PI * (2 * i + 1) as f64 / (2 * nodes) as f64;
            let s = angle.cos();
            let r = 4.0 * k as f64 + s;
            let u = (r * r - 1.0) / 4.0;
            // sin θ/√cos(πs/2), smooth to both ends: cos(πs/2) = sin(π(1 − |s|)/2).
            let edge = 2.0 * (angle.min(PI - angle) / 2.0).sin().powi(2);
            let ratio = angle.sin() / (PI * edge / 2.0).sin().sqrt();
            part += (-x * u / 2.0).exp() * (PI / u).sqrt() * r / 2.0 * ratio;
        }
        part /= nodes as f64;
        total += if k % 2 == 1 { part } else { -part };
        if part < 1e-18 * total.abs() {
            break;
        }
    }
    total.clamp(0.0, 1.0)
}

/// The most steps a bracket takes outward, and Brent's method inside it.
const MOST_STEPS: usize = 400;

/// Where a function that rises with ln w crosses 0, from `start` outward by steps of ln w.
fn crossing(f: impl Fn(f64) -> f64, start: f64, step: f64) -> Option<f64> {
    let (mut lo, mut hi) = (start - step, start + step);
    let mut wide = step;
    for _ in 0..MOST_STEPS {
        let (a, b) = (f(lo), f(hi));
        if a.is_nan() || b.is_nan() {
            return None;
        }
        if a <= 0.0 && b >= 0.0 {
            return brentq(&f, lo, hi, 1e-15, 4.0 * f64::EPSILON, 200).ok().map(|r| r.root.exp());
        }
        wide *= 1.5;
        if a > 0.0 {
            hi = lo;
            lo -= wide;
        } else {
            lo = hi;
            hi += wide;
        }
    }
    None
}

/// The chances of at most n and of at least n repairs, given a time-truncated system's
/// Σ ln(T/tᵢ) = s: the number of repairs k has the chance (ψs)ᵏ/(k!(k − 1)!), over its sum, with
/// ψ = T·u(T). Summed from n outward, relative to its own term.
fn repairs_given_sum(n: f64, w: f64) -> (f64, f64) {
    let (mut below, mut term, mut k) = (1.0, 1.0, n);
    while k > 1.0 {
        term *= k * (k - 1.0) / w;
        below += term;
        k -= 1.0;
        if term < 1e-18 * below {
            break;
        }
    }
    let (mut above, mut term, mut k) = (1.0, 1.0, n);
    loop {
        k += 1.0;
        term *= w / (k * (k - 1.0));
        above += term;
        if term < 1e-18 * above || !above.is_finite() {
            break;
        }
    }
    let total = below + above - 1.0;
    if below.is_infinite() {
        return (1.0, 0.0);
    }
    if above.is_infinite() {
        return (0.0, 1.0);
    }
    (below / total, above / total)
}

/// Exact limits, each missed with the chance `tail`, of ψ·s for one time-truncated system with n
/// repairs: ψ = T·u(T) its intensity at the end of the watch times its age, s = Σ ln(T/tᵢ)
/// (Crow 1982). One repair is the fewest there can be, so its lower limit is 0.
pub fn time_truncated_limits(n: usize, tail: f64) -> Option<(f64, f64)> {
    let count = n as f64;
    let (start, step) = (2.0 * count.ln(), 1.0 / count.sqrt());
    let lower = if n > 1 { crossing(|v| repairs_given_sum(count, v.exp()).1 / tail - 1.0, start, step)? } else { 0.0 };
    let upper = crossing(|v| 1.0 - repairs_given_sum(count, v.exp()).0 / tail, start, step)?;
    Some((lower, upper))
}

/// Exact limits, each missed with the chance `tail`, of ψ·s for one system watched until its nth
/// repair: ψs = G·E, the product of independent gammas of shapes n and n − 1.
pub fn failure_truncated_limits(n: usize, tail: f64) -> Option<(f64, f64)> {
    if n < 2 {
        return None;
    }
    let (count, shape) = (n as f64, n as f64 - 1.0);
    // P(G·E ≤ x) = ∫ P(G ≤ x/e) f(e) de over v = ln e, where e's weight e·f(e) = exp(shape·v − eᵛ)/Γ
    // is shape times the Poisson chance of `shape` at a mean of e.
    let width = 1.0 / shape.sqrt();
    let (from, to) = (shape.ln() - (45.0 * width).max(9.0 * width + 40.0 / shape), shape.ln() + (11.0 * width).min(6.0));
    const PANELS: usize = 48;
    let (nodes, weights) = leggauss(16);
    let half = (to - from) / (2 * PANELS) as f64;
    let grid: Vec<(f64, f64)> = (0..PANELS)
        .flat_map(|p| {
            let middle = from + half * (2 * p + 1) as f64;
            nodes.iter().zip(&weights).map(move |(&x, &w)| (middle + half * x, half * w)).collect::<Vec<_>>()
        })
        .map(|(v, w)| (v, w * shape * poisson_log_pmf(shape, v.exp()).exp()))
        .filter(|&(_, w)| w > 0.0)
        .collect();
    let chance = |x: f64, upper: bool| grid.iter().map(|&(v, w)| w * gamma_inc(count, x * (-v).exp(), upper)).sum::<f64>();
    let start = 2.0 * count.ln();
    let lower = crossing(|v| chance(v.exp(), false) / tail - 1.0, start, 2.0 * width)?;
    let upper = crossing(|v| 1.0 - chance(v.exp(), true) / tail, start, 2.0 * width)?;
    Some((lower, upper))
}
