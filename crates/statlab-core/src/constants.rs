//! The control chart constants d2, d3 and c4 as v1's Python works them out (`range_constants` and
//! `c4` in src/analyses/controlPython.ts), for the control charts (R3) and capability (R4).

use crate::pymath::{erfc, lgamma};
use crate::quadrature::{arange, leggauss};
use crate::sum::np_sum;
use std::sync::Mutex;

/// The standard normal cumulative probability, as v1's Python writes it: ½·erfc(−t/√2).
fn normal_cdf(t: f64) -> f64 {
    0.5 * erfc(-t / std::f64::consts::SQRT_2)
}

/// NumPy's `a ** n` for an array and a whole n: a square is a product (NumPy's fast path), any
/// other power the C library's pow.
fn power(a: f64, n: f64) -> f64 {
    if n == 2.0 { a * a } else { a.powf(n) }
}

/// The sizes worked out so far, with their constants: a list rather than a hash map, which would
/// cost the engine's WebAssembly several KB for the few sizes a chart uses.
static RANGE_CONSTANTS: Mutex<Vec<(u32, (f64, f64))>> = Mutex::new(Vec::new());

/// d2 and d3: the mean and standard deviation of the range of `n` values from a normal
/// distribution with standard deviation 1. With Φ the normal CDF, E[W] = ∫ 1 − Φ(x)ⁿ − (1 − Φ(x))ⁿ dx
/// and E[W²] = 2 ∫∫ 1 − Φ(x + w)ⁿ − (1 − Φ(x))ⁿ + (Φ(x + w) − Φ(x))ⁿ dw dx over w > 0 (Tippett,
/// 1925), worked out as v1 does: x on a grid of step 0.1 over [−12, 12], w by 100-point
/// Gauss-Legendre over [0, 20], which gives 12 significant digits (d2(2) = 2/√π = 1.128379…).
/// Each size is worked out once. For n of 2 or more; below, where v1 has no constants, NaN.
pub fn range_constants(n: u32) -> (f64, f64) {
    if n < 2 {
        return (f64::NAN, f64::NAN);
    }
    if let Some(&(_, found)) = RANGE_CONSTANTS.lock().unwrap().iter().find(|(size, _)| *size == n) {
        return found;
    }
    let size = f64::from(n);
    let h = 0.1;
    let x = arange(-12.0, 12.0 + h / 2.0, h);
    let f: Vec<f64> = x.iter().map(|&t| normal_cdf(t)).collect();
    let s: Vec<f64> = x.iter().map(|&t| normal_cdf(-t)).collect();
    let tails: Vec<f64> = f.iter().zip(&s).map(|(&f, &s)| 1.0 - power(f, size) - power(s, size)).collect();
    let d2 = h * np_sum(&tails);
    let (nodes, weights) = leggauss(100);
    let row_sums = nodes.iter().map(|node| {
        let w = (node + 1.0) * 10.0;
        let row: Vec<f64> = x
            .iter()
            .zip(f.iter().zip(&s))
            .map(|(&t, (&f, &s))| {
                let fw = normal_cdf(t + w);
                1.0 - power(fw, size) - power(s, size) + power(fw - f, size)
            })
            .collect();
        np_sum(&row)
    });
    let terms: Vec<f64> = weights.iter().zip(row_sums).map(|(weight, row)| weight * 10.0 * h * row).collect();
    let ew2 = 2.0 * np_sum(&terms);
    let found = (d2, (ew2 - d2 * d2).sqrt());
    RANGE_CONSTANTS.lock().unwrap().push((n, found));
    found
}

/// c4, E[S]/σ for samples of `n` values from a normal distribution: √(2/(n − 1))·Γ(n/2)/Γ((n − 1)/2),
/// for n of 2 or more. Up to 1,000 values with Python's lgamma, as v1's; past that the two
/// log-gammas, about (n/2)·ln(n/2) each, would cancel (1e-11 of c4 at 10⁴, 1e-8 at 10⁷, and 2.9
/// for c4 itself at 10¹⁵), so c4 is √(1/a)·Γ(a + ½)/Γ(a) with a = (n − 1)/2 and the ratio's
/// logarithm from its asymptotic series, within a few units in the last place at any n.
pub fn c4(n: f64) -> f64 {
    if n > 1000.0 {
        let a = (n - 1.0) / 2.0;
        return (1.0 / a).sqrt() * crate::scipy::ln_gamma_half_ratio(a).exp();
    }
    (2.0 / (n - 1.0)).sqrt() * (lgamma(n / 2.0) - lgamma((n - 1.0) / 2.0)).exp()
}
