//! Probability distributions: density (or probability), cumulative probability and inverse for
//! the normal, t, chi-square, F, lognormal, exponential, Weibull, gamma, beta, uniform, binomial,
//! Poisson and integer distributions, used by the formula language, Calc › Probability
//! distributions and Calc › Random data.
//!
//! A translation of v1's src/data/distributions.ts, function by function and in its order.
//! Everything rests on two special functions computed to near machine precision: the regularized
//! incomplete gamma function (series and Lentz continued fraction) and the regularized incomplete
//! beta function (Lentz continued fraction), as in Press et al., Numerical Recipes, 3rd ed.,
//! sections 6.2 and 6.4. Each tail is computed directly rather than as 1 minus the other, and
//! inverses solve in the smaller tail, so small probabilities keep their precision.
//!
//! Invalid parameters give `None`, which the formula language shows as missing. Tests check every
//! function against 40-digit references (mpmath, checked against SciPy) and the NIST/SEMATECH
//! e-Handbook tables.

use std::f64::consts::{LN_2, PI};

const EPS: f64 = 1e-16;
const TINY: f64 = 1e-300;
const MAX_ITERATIONS: u32 = 10_000;

/// 0.5 · ln(2π), as JavaScript's `0.5 * Math.log(2 * Math.PI)`.
fn log_sqrt_2pi() -> f64 {
    0.5 * (2.0 * PI).ln()
}

/// JavaScript's `Math.max`: NaN if either is NaN, where Rust's `f64::max` takes the other.
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}

/// JavaScript's `Math.min`, NaN-propagating like [`js_max`].
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) }
}

/// JavaScript's `**`: NaN for a NaN exponent, and for 1 or −1 to an infinite power, where Rust's
/// `powf` gives 1.
pub(crate) fn js_pow(base: f64, exponent: f64) -> f64 {
    if exponent.is_nan() || (exponent.is_infinite() && base.abs() == 1.0) { f64::NAN } else { base.powf(exponent) }
}

/// e to the sum of these terms, added in this order; NaN where the terms (and `parts`, the size of
/// terms already summed into one) are so large that the sum keeps fewer than about 6 significant
/// digits of the result, as ln Γ of a parameter beyond about 10⁸ does, unless the result is 0 anyway:
/// 0 even at the top of the sum's error, size·ε.
fn exp_of_sum(terms: &[f64], parts: f64) -> f64 {
    let (mut sum, mut size) = (0.0, parts);
    for term in terms {
        sum += term;
        size += term.abs();
    }
    let error = size * f64::EPSILON;
    if error > 1e-6 && (sum + error).exp() != 0.0 { f64::NAN } else { sum.exp() }
}

/// A tail probability, or NaN when the computation stopped short of one.
fn probability(p: f64) -> f64 {
    if (-1e-9..=1.0 + 1e-9).contains(&p) { p } else { f64::NAN }
}

// ---- Special functions --------------------------------------------------------------

/// Lanczos coefficients (g = 7, n = 9): about 15 correct digits.
#[allow(clippy::excessive_precision, reason = "copied digit for digit from v1, which the reference tests hold")]
const LANCZOS: [f64; 9] = [
    0.99999999999980993,
    676.5203681218851,
    -1259.1392167224028,
    771.32342877765313,
    -176.61502916214059,
    12.507343278686905,
    -0.13857109526572012,
    9.9843695780195716e-6,
    1.5056327351493116e-7,
];

/// ln Γ(x) for x > 0.
pub fn log_gamma(x: f64) -> f64 {
    if x < 0.5 {
        return (PI / (PI * x).sin()).ln() - log_gamma(1.0 - x);
    }
    let z = x - 1.0;
    let mut a = LANCZOS[0];
    for (i, coefficient) in LANCZOS.iter().enumerate().skip(1) {
        a += coefficient / (z + i as f64);
    }
    let t = z + 7.5;
    log_sqrt_2pi() + (z + 0.5) * t.ln() - t + a.ln()
}

/// ln Γ(1/2) = ln √π exactly, for the normal distribution.
fn ln_gamma(a: f64) -> f64 {
    if a == 0.5 { 0.5 * PI.ln() } else { log_gamma(a) }
}

/// Regularized incomplete gamma: the lower tail P(a, x), or the upper tail Q(a, x).
fn gamma_regularized(a: f64, x: f64, upper: bool) -> f64 {
    if x <= 0.0 {
        return if upper { 1.0 } else { 0.0 };
    }
    let front = exp_of_sum(&[-x, a * x.ln(), -ln_gamma(a)], 0.0);
    if x < a + 1.0 {
        // Series for P.
        let mut term = 1.0 / a;
        let mut total = term;
        let mut converged = false;
        for n in 1..MAX_ITERATIONS {
            term *= x / (a + f64::from(n));
            total += term;
            if term.abs() < total.abs() * EPS {
                converged = true;
                break;
            }
        }
        // Stopping short gives a wrong probability (P(10⁸, 10⁸) came out 0.341): none at all instead.
        if !converged {
            return f64::NAN;
        }
        let p = probability(front * total);
        return if upper { 1.0 - p } else { p };
    }
    // Continued fraction for Q (modified Lentz).
    let mut b = x + 1.0 - a;
    let mut c = 1.0 / TINY;
    let mut d = 1.0 / b;
    let mut h = d;
    let mut converged = false;
    for i in 1..MAX_ITERATIONS {
        let i = f64::from(i);
        let an = -i * (i - a);
        b += 2.0;
        d = an * d + b;
        if d.abs() < TINY {
            d = TINY;
        }
        c = b + an / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        let step = d * c;
        h *= step;
        if (step - 1.0).abs() < EPS {
            converged = true;
            break;
        }
    }
    if !converged {
        return f64::NAN;
    }
    let q = probability(front * h);
    if upper { q } else { 1.0 - q }
}

/// Continued fraction for the incomplete beta function (modified Lentz); NaN if it does not converge.
fn beta_fraction(a: f64, b: f64, x: f64) -> f64 {
    let (qab, qap, qam) = (a + b, a + 1.0, a - 1.0);
    let mut c = 1.0;
    let mut d = 1.0 - (qab * x) / qap;
    if d.abs() < TINY {
        d = TINY;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..MAX_ITERATIONS {
        let m = f64::from(m);
        let m2 = 2.0 * m;
        let mut aa = (m * (b - m) * x) / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = 1.0 + aa / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        h *= d * c;
        aa = (-(a + m) * (qab + m) * x) / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = 1.0 + aa / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        let step = d * c;
        h *= step;
        if (step - 1.0).abs() < EPS {
            return h;
        }
    }
    f64::NAN
}

/// Regularized incomplete beta I_x(a, b), or its complement 1 − I_x(a, b) when `upper` is set.
/// `y` is 1 − x, passed separately so it keeps full precision.
fn beta_regularized(a: f64, b: f64, x: f64, y: f64, upper: bool) -> f64 {
    if x <= 0.0 {
        return if upper { 1.0 } else { 0.0 };
    }
    if y <= 0.0 {
        return if upper { 0.0 } else { 1.0 };
    }
    let front = exp_of_sum(&[ln_gamma(a + b), -ln_gamma(a), -ln_gamma(b), a * x.ln(), b * y.ln()], 0.0);
    if x < (a + 1.0) / (a + b + 2.0) {
        let lower = probability((front * beta_fraction(a, b, x)) / a);
        return if upper { 1.0 - lower } else { lower };
    }
    let complement = probability((front * beta_fraction(b, a, y)) / b);
    if upper { complement } else { 1.0 - complement }
}

/// Solve increasing(x) = target for x ≥ 0 by Newton steps kept inside a bracket, with bisection
/// when a step would leave it. `slope` is the derivative.
fn solve(increasing: impl Fn(f64) -> f64, slope: impl Fn(f64) -> f64, target: f64, guess: f64) -> f64 {
    let mut lo = 0.0;
    let mut hi = js_max(guess, 1.0);
    while increasing(hi) < target {
        lo = hi;
        hi *= 2.0;
        if !hi.is_finite() {
            return f64::INFINITY;
        }
    }
    let mut x = if guess > lo && guess < hi { guess } else { (lo + hi) / 2.0 };
    for _ in 0..400 {
        let f = increasing(x) - target;
        if f == 0.0 {
            return x;
        }
        if f.is_nan() {
            return f64::NAN;
        }
        if f < 0.0 {
            lo = x;
        } else {
            hi = x;
        }
        let d = slope(x);
        let mut next = if d > 0.0 && d.is_finite() { x - f / d } else { f64::NAN };
        if !(next > lo && next < hi) {
            next = (lo + hi) / 2.0;
        }
        if (next - x).abs() <= 4.0 * f64::EPSILON * next.abs() || hi - lo <= 4.0 * f64::EPSILON * hi {
            return next;
        }
        x = next;
    }
    x
}

fn is_probability(p: f64) -> bool {
    (0.0..=1.0).contains(&p)
}

fn positive(values: &[f64]) -> bool {
    values.iter().all(|&v| v > 0.0 && v.is_finite())
}

// ---- Normal --------------------------------------------------------------------------

/// Lower tail of the standard normal: Φ(z) = Q(1/2, z²/2) / 2 for z < 0.
fn phi(z: f64) -> f64 {
    if z.is_nan() {
        return f64::NAN;
    }
    let tail = 0.5 * gamma_regularized(0.5, (z * z) / 2.0, true);
    if z < 0.0 { tail } else { 1.0 - tail }
}

fn standard_pdf(z: f64) -> f64 {
    (-0.5 * z * z - log_sqrt_2pi()).exp()
}

pub fn normal_pdf(x: f64, mean: f64, sd: f64) -> Option<f64> {
    if !positive(&[sd]) {
        return None;
    }
    Some(standard_pdf((x - mean) / sd) / sd)
}

pub fn normal_cdf(x: f64, mean: f64, sd: f64) -> Option<f64> {
    if !positive(&[sd]) {
        return None;
    }
    Some(phi((x - mean) / sd))
}

/// Acklam's rational approximation to the normal quantile (relative error below 1.2e-9), as a
/// starting point.
fn acklam(p: f64) -> f64 {
    let a = [-39.69683028665376, 220.9460984245205, -275.9285104469687, 138.357751867269, -30.66479806614716, 2.506628277459239];
    let b = [-54.47609879822406, 161.5858368580409, -155.6989798598866, 66.80131188771972, -13.28068155288572];
    let c = [-0.007784894002430293, -0.3223964580411365, -2.400758277161838, -2.549732539343734, 4.374664141464968, 2.938163982698783];
    let d = [0.007784695709041462, 0.3224671290700398, 2.445134137142996, 3.754408661907416];
    if p < 0.02425 {
        let q = (-2.0 * p.ln()).sqrt();
        return (((((c[0] * q + c[1]) * q + c[2]) * q + c[3]) * q + c[4]) * q + c[5])
            / ((((d[0] * q + d[1]) * q + d[2]) * q + d[3]) * q + 1.0);
    }
    let q = p - 0.5;
    let r = q * q;
    ((((((a[0] * r + a[1]) * r + a[2]) * r + a[3]) * r + a[4]) * r + a[5]) * q)
        / (((((b[0] * r + b[1]) * r + b[2]) * r + b[3]) * r + b[4]) * r + 1.0)
}

/// The standard normal quantile for p ≤ 1/2: Acklam's start, polished by Halley steps on the
/// exact tail.
fn lower_quantile(p: f64) -> f64 {
    if p == 0.5 {
        return 0.0;
    }
    let mut z = acklam(p);
    for _ in 0..4 {
        let e = phi(z) - p;
        let u = e / standard_pdf(z);
        let next = z - u / (1.0 + (z * u) / 2.0);
        if next == z {
            break;
        }
        z = next;
    }
    z
}

pub fn normal_inv(p: f64, mean: f64, sd: f64) -> Option<f64> {
    if !positive(&[sd]) || !(p > 0.0 && p < 1.0) {
        return None;
    }
    // Solve in the smaller tail: 1 − p is exact for p ≥ 1/2.
    let z = if p <= 0.5 { lower_quantile(p) } else { -lower_quantile(1.0 - p) };
    Some(mean + sd * z)
}

// ---- Student's t ---------------------------------------------------------------------

/// P(T > t) for t ≥ 0.
fn t_upper(t: f64, df: f64) -> f64 {
    let t2 = t * t;
    0.5 * beta_regularized(df / 2.0, 0.5, df / (df + t2), t2 / (df + t2), false)
}

pub fn t_pdf(x: f64, df: f64) -> Option<f64> {
    if !positive(&[df]) {
        return None;
    }
    Some(exp_of_sum(
        &[log_gamma((df + 1.0) / 2.0), -log_gamma(df / 2.0), -0.5 * (df * PI).ln(), -((df + 1.0) / 2.0) * ((x * x) / df).ln_1p()],
        0.0,
    ))
}

pub fn t_cdf(x: f64, df: f64) -> Option<f64> {
    if !positive(&[df]) {
        return None;
    }
    if x == 0.0 {
        return Some(0.5);
    }
    let tail = t_upper(x.abs(), df);
    Some(if x < 0.0 { tail } else { 1.0 - tail })
}

pub fn t_inv(p: f64, df: f64) -> Option<f64> {
    if !positive(&[df]) || !(p > 0.0 && p < 1.0) {
        return None;
    }
    if p == 0.5 {
        return Some(0.0);
    }
    let q = if p < 0.5 { p } else { 1.0 - p };
    // Find t ≥ 0 with P(T > t) = q: the upper tail falls as t grows.
    let t = solve(|x| -t_upper(x, df), |x| t_pdf(x, df).unwrap_or(f64::NAN), -q, lower_quantile(q).abs());
    Some(if p < 0.5 { -t } else { t })
}

// ---- Gamma (scale 1), shared by the chi-square and gamma distributions -------------

fn standard_gamma_pdf(x: f64, shape: f64) -> f64 {
    if x < 0.0 {
        return 0.0;
    }
    if x == 0.0 {
        return if shape < 1.0 {
            f64::INFINITY
        } else if shape == 1.0 {
            1.0
        } else {
            0.0
        };
    }
    exp_of_sum(&[(shape - 1.0) * x.ln(), -x, -log_gamma(shape)], 0.0)
}

/// The quantile of the gamma distribution with scale 1, for 0 < p < 1.
fn standard_gamma_inv(p: f64, shape: f64) -> f64 {
    if p < 1e-100 {
        // Far in the lower tail v1's search starts too far off and stops short (CHISQINV(1e-300,
        // 5) gave 3.6e-97 for 3.2e-120); the incomplete gamma's own inverse solves in logarithms.
        return crate::incomplete::gamma_inc_inv(p, shape, false);
    }
    // Wilson–Hilferty, on the chi-square with 2 × shape degrees of freedom, for the starting point.
    let z = normal_inv(p, 0.0, 1.0).unwrap_or(f64::NAN);
    let h = 1.0 / (9.0 * shape);
    let guess = js_max(shape * js_pow(1.0 - h + z * h.sqrt(), 3.0), 1e-8);
    let pdf = |x: f64| standard_gamma_pdf(x, shape);
    if p <= 0.5 {
        solve(|x| gamma_regularized(shape, x, false), pdf, p, guess)
    } else {
        solve(|x| -gamma_regularized(shape, x, true), pdf, -(1.0 - p), guess)
    }
}

/// The gamma distribution with scale 1's value with upper-tail probability q, 0 < q < 1 (SciPy's
/// `gammainccinv`): solved in the upper tail below ½, where 1 − q would lose q's digits.
fn standard_gamma_isf(q: f64, shape: f64) -> f64 {
    if q >= 0.5 {
        return standard_gamma_inv(1.0 - q, shape);
    }
    let z = -lower_quantile(q);
    let h = 1.0 / (9.0 * shape);
    let guess = js_max(shape * js_pow(1.0 - h + z * h.sqrt(), 3.0), 1e-8);
    solve(|x| -gamma_regularized(shape, x, true), |x| standard_gamma_pdf(x, shape), -q, guess)
}

/// The regularized incomplete gamma functions, P(a, x) or (`upper`) Q(a, x), for a > 0 and x ≥ 0
/// (SciPy's `gammainc` and `gammaincc`), and their inverses in x for 0 < p < 1 (`gammaincinv` and
/// `gammainccinv`): the tails of the gamma and chi-square distributions.
pub fn regularized_gamma(a: f64, x: f64, upper: bool) -> f64 {
    gamma_regularized(a, x, upper)
}

pub fn regularized_gamma_inv(p: f64, a: f64, upper: bool) -> f64 {
    if upper { standard_gamma_isf(p, a) } else { standard_gamma_inv(p, a) }
}

/// The regularized incomplete beta function I_x(a, b), or (`upper`) 1 − I_x(a, b), with y = 1 − x
/// given separately so it keeps its digits (SciPy's `betainc` and `betaincc`).
pub fn regularized_beta(a: f64, b: f64, x: f64, y: f64, upper: bool) -> f64 {
    beta_regularized(a, b, x, y, upper)
}

// ---- Chi-square ----------------------------------------------------------------------

pub fn chi_square_pdf(x: f64, df: f64) -> Option<f64> {
    if !positive(&[df]) {
        return None;
    }
    if x < 0.0 {
        return Some(0.0);
    }
    if x == 0.0 {
        return if df < 2.0 {
            None
        } else if df == 2.0 {
            Some(0.5)
        } else {
            Some(0.0)
        };
    }
    let k = df / 2.0;
    Some(exp_of_sum(&[(k - 1.0) * x.ln(), -x / 2.0, -k * LN_2, -log_gamma(k)], 0.0))
}

pub fn chi_square_cdf(x: f64, df: f64) -> Option<f64> {
    if !positive(&[df]) {
        return None;
    }
    Some(gamma_regularized(df / 2.0, js_max(x, 0.0) / 2.0, false))
}

pub fn chi_square_inv(p: f64, df: f64) -> Option<f64> {
    if !positive(&[df]) || !(0.0..1.0).contains(&p) {
        return None;
    }
    if p == 0.0 {
        return Some(0.0);
    }
    Some(2.0 * standard_gamma_inv(p, df / 2.0))
}

// ---- F -------------------------------------------------------------------------------

fn f_tail(x: f64, d1: f64, d2: f64, upper: bool) -> f64 {
    if x <= 0.0 {
        return if upper { 1.0 } else { 0.0 };
    }
    let denominator = d1 * x + d2;
    beta_regularized(d1 / 2.0, d2 / 2.0, (d1 * x) / denominator, d2 / denominator, upper)
}

pub fn f_pdf(x: f64, d1: f64, d2: f64) -> Option<f64> {
    if !positive(&[d1, d2]) {
        return None;
    }
    if x < 0.0 {
        return Some(0.0);
    }
    if x == 0.0 {
        return if d1 < 2.0 {
            None
        } else if d1 == 2.0 {
            Some(1.0)
        } else {
            Some(0.0)
        };
    }
    let denominator = d1 * x + d2;
    let (g1, g2, g12) = (log_gamma(d1 / 2.0), log_gamma(d2 / 2.0), log_gamma((d1 + d2) / 2.0));
    let log_beta = g1 + g2 - g12;
    let parts = g1.abs() + g2.abs() + g12.abs();
    Some(exp_of_sum(&[(d1 / 2.0) * ((d1 * x) / denominator).ln(), (d2 / 2.0) * (d2 / denominator).ln(), -x.ln(), -log_beta], parts))
}

pub fn f_cdf(x: f64, d1: f64, d2: f64) -> Option<f64> {
    if !positive(&[d1, d2]) {
        return None;
    }
    Some(f_tail(x, d1, d2, false))
}

pub fn f_inv(p: f64, d1: f64, d2: f64) -> Option<f64> {
    if !positive(&[d1, d2]) || !(0.0..1.0).contains(&p) {
        return None;
    }
    if p == 0.0 {
        return Some(0.0);
    }
    let pdf = |x: f64| f_pdf(x, d1, d2).unwrap_or(0.0);
    Some(if p <= 0.5 {
        solve(|x| f_tail(x, d1, d2, false), pdf, p, 1.0)
    } else {
        solve(|x| -f_tail(x, d1, d2, true), pdf, -(1.0 - p), 1.0)
    })
}

// ---- Binomial and Poisson -----------------------------------------------------------

/// JavaScript's `Number.isInteger(n) && n >= 0`.
fn is_count(n: f64) -> bool {
    n.is_finite() && n.fract() == 0.0 && n >= 0.0
}

pub fn binomial_pdf(k: f64, n: f64, p: f64) -> Option<f64> {
    if !is_count(n) || !is_probability(p) {
        return None;
    }
    let j = k.floor();
    if j < 0.0 || j > n {
        return Some(0.0);
    }
    if p == 0.0 {
        return Some(if j == 0.0 { 1.0 } else { 0.0 });
    }
    if p == 1.0 {
        return Some(if j == n { 1.0 } else { 0.0 });
    }
    Some(exp_of_sum(&[log_gamma(n + 1.0), -log_gamma(j + 1.0), -log_gamma(n - j + 1.0), j * p.ln(), (n - j) * (-p).ln_1p()], 0.0))
}

pub fn binomial_cdf(k: f64, n: f64, p: f64) -> Option<f64> {
    if !is_count(n) || !is_probability(p) {
        return None;
    }
    let j = k.floor();
    if j < 0.0 {
        return Some(0.0);
    }
    if j >= n {
        return Some(1.0);
    }
    // P(X ≤ j) = I_{1−p}(n − j, j + 1).
    Some(beta_regularized(n - j, j + 1.0, 1.0 - p, p, false))
}

pub fn poisson_pdf(k: f64, mean: f64) -> Option<f64> {
    if !(mean >= 0.0 && mean.is_finite()) {
        return None;
    }
    let j = k.floor();
    if j < 0.0 {
        return Some(0.0);
    }
    if mean == 0.0 {
        return Some(if j == 0.0 { 1.0 } else { 0.0 });
    }
    Some(exp_of_sum(&[j * mean.ln(), -mean, -log_gamma(j + 1.0)], 0.0))
}

pub fn poisson_cdf(k: f64, mean: f64) -> Option<f64> {
    if !(mean >= 0.0 && mean.is_finite()) {
        return None;
    }
    let j = k.floor();
    if j < 0.0 {
        return Some(0.0);
    }
    if mean == 0.0 {
        return Some(1.0);
    }
    // P(X ≤ j) = Q(j + 1, mean).
    Some(gamma_regularized(j + 1.0, mean, true))
}

// ---- Lognormal, exponential, Weibull and gamma --------------------------------------
// Each takes a threshold (the lowest possible value), 0 when the formula leaves it out.

/// Location and scale are the mean and standard deviation of ln(x − threshold).
pub fn lognormal_pdf(x: f64, location: f64, scale: f64, threshold: f64) -> Option<f64> {
    if !positive(&[scale]) || !location.is_finite() || !threshold.is_finite() {
        return None;
    }
    let y = x - threshold;
    if y <= 0.0 {
        return Some(0.0);
    }
    Some(standard_pdf((y.ln() - location) / scale) / (scale * y))
}

pub fn lognormal_cdf(x: f64, location: f64, scale: f64, threshold: f64) -> Option<f64> {
    if !positive(&[scale]) || !location.is_finite() || !threshold.is_finite() {
        return None;
    }
    let y = x - threshold;
    if y <= 0.0 {
        return Some(0.0);
    }
    Some(phi((y.ln() - location) / scale))
}

pub fn lognormal_inv(p: f64, location: f64, scale: f64, threshold: f64) -> Option<f64> {
    if !positive(&[scale]) || !location.is_finite() || !threshold.is_finite() || !(0.0..1.0).contains(&p) {
        return None;
    }
    if p == 0.0 {
        return Some(threshold);
    }
    Some(threshold + (location + scale * normal_inv(p, 0.0, 1.0).unwrap_or(f64::NAN)).exp())
}

/// The scale is the mean above the threshold (1 / rate).
pub fn exponential_pdf(x: f64, scale: f64, threshold: f64) -> Option<f64> {
    if !positive(&[scale]) || !threshold.is_finite() {
        return None;
    }
    let y = x - threshold;
    Some(if y < 0.0 { 0.0 } else { (-y / scale).exp() / scale })
}

pub fn exponential_cdf(x: f64, scale: f64, threshold: f64) -> Option<f64> {
    if !positive(&[scale]) || !threshold.is_finite() {
        return None;
    }
    let y = x - threshold;
    Some(if y <= 0.0 { 0.0 } else { -(-y / scale).exp_m1() })
}

pub fn exponential_inv(p: f64, scale: f64, threshold: f64) -> Option<f64> {
    if !positive(&[scale]) || !threshold.is_finite() || !(0.0..1.0).contains(&p) {
        return None;
    }
    Some(threshold - scale * (-p).ln_1p())
}

pub fn weibull_pdf(x: f64, shape: f64, scale: f64, threshold: f64) -> Option<f64> {
    if !positive(&[shape, scale]) || !threshold.is_finite() {
        return None;
    }
    let z = (x - threshold) / scale;
    if z < 0.0 {
        return Some(0.0);
    }
    if z == 0.0 {
        return if shape < 1.0 {
            None
        } else if shape == 1.0 {
            Some(1.0 / scale)
        } else {
            Some(0.0)
        };
    }
    Some(((shape / scale).ln() + (shape - 1.0) * z.ln() - js_pow(z, shape)).exp())
}

pub fn weibull_cdf(x: f64, shape: f64, scale: f64, threshold: f64) -> Option<f64> {
    if !positive(&[shape, scale]) || !threshold.is_finite() {
        return None;
    }
    let z = (x - threshold) / scale;
    Some(if z <= 0.0 { 0.0 } else { -(-js_pow(z, shape)).exp_m1() })
}

pub fn weibull_inv(p: f64, shape: f64, scale: f64, threshold: f64) -> Option<f64> {
    if !positive(&[shape, scale]) || !threshold.is_finite() || !(0.0..1.0).contains(&p) {
        return None;
    }
    Some(threshold + scale * js_pow(-(-p).ln_1p(), 1.0 / shape))
}

pub fn gamma_pdf(x: f64, shape: f64, scale: f64, threshold: f64) -> Option<f64> {
    if !positive(&[shape, scale]) || !threshold.is_finite() {
        return None;
    }
    let density = standard_gamma_pdf((x - threshold) / scale, shape) / scale;
    if density.is_finite() { Some(density) } else { None }
}

pub fn gamma_cdf(x: f64, shape: f64, scale: f64, threshold: f64) -> Option<f64> {
    if !positive(&[shape, scale]) || !threshold.is_finite() {
        return None;
    }
    Some(gamma_regularized(shape, js_max(x - threshold, 0.0) / scale, false))
}

pub fn gamma_inv(p: f64, shape: f64, scale: f64, threshold: f64) -> Option<f64> {
    if !positive(&[shape, scale]) || !threshold.is_finite() || !(0.0..1.0).contains(&p) {
        return None;
    }
    if p == 0.0 {
        return Some(threshold);
    }
    Some(threshold + scale * standard_gamma_inv(p, shape))
}

// ---- Beta and uniform ----------------------------------------------------------------

pub fn beta_pdf(x: f64, a: f64, b: f64) -> Option<f64> {
    if !positive(&[a, b]) {
        return None;
    }
    // As JavaScript's x < 0 || x > 1, which is false for NaN (a range's `contains` is not).
    #[allow(clippy::manual_range_contains)]
    if x < 0.0 || x > 1.0 {
        return Some(0.0);
    }
    // At the ends the density is infinite (shape below 1), the other shape (shape 1) or 0.
    if x == 0.0 {
        return if a < 1.0 {
            None
        } else if a == 1.0 {
            Some(b)
        } else {
            Some(0.0)
        };
    }
    if x == 1.0 {
        return if b < 1.0 {
            None
        } else if b == 1.0 {
            Some(a)
        } else {
            Some(0.0)
        };
    }
    Some(exp_of_sum(&[(a - 1.0) * x.ln(), (b - 1.0) * (-x).ln_1p(), -log_gamma(a), -log_gamma(b), log_gamma(a + b)], 0.0))
}

pub fn beta_cdf(x: f64, a: f64, b: f64) -> Option<f64> {
    if !positive(&[a, b]) {
        return None;
    }
    if x <= 0.0 {
        return Some(0.0);
    }
    if x >= 1.0 {
        return Some(1.0);
    }
    Some(beta_regularized(a, b, x, 1.0 - x, false))
}

/// Solves in the smaller tail; above 1/2 it finds 1 − x from the mirrored distribution.
pub fn beta_inv(p: f64, a: f64, b: f64) -> Option<f64> {
    if !positive(&[a, b]) || !is_probability(p) {
        return None;
    }
    if p == 0.0 {
        return Some(0.0);
    }
    if p == 1.0 {
        return Some(1.0);
    }
    let lower = |q: f64, s: f64, t: f64| {
        solve(
            |x| if x >= 1.0 { 1.0 } else { beta_regularized(s, t, x, 1.0 - x, false) },
            |x| beta_pdf(x, s, t).unwrap_or(f64::INFINITY),
            q,
            s / (s + t),
        )
    };
    Some(if p <= 0.5 { lower(p, a, b) } else { 1.0 - lower(1.0 - p, b, a) })
}

fn uniform_valid(lower: f64, upper: f64) -> bool {
    lower < upper && (upper - lower).is_finite()
}

pub fn uniform_pdf(x: f64, lower: f64, upper: f64) -> Option<f64> {
    if !uniform_valid(lower, upper) {
        return None;
    }
    Some(if x < lower || x > upper { 0.0 } else { 1.0 / (upper - lower) })
}

pub fn uniform_cdf(x: f64, lower: f64, upper: f64) -> Option<f64> {
    if !uniform_valid(lower, upper) {
        return None;
    }
    Some(if x <= lower {
        0.0
    } else if x >= upper {
        1.0
    } else {
        (x - lower) / (upper - lower)
    })
}

pub fn uniform_inv(p: f64, lower: f64, upper: f64) -> Option<f64> {
    if !uniform_valid(lower, upper) || !is_probability(p) {
        return None;
    }
    Some(if p == 1.0 { upper } else { lower + p * (upper - lower) })
}

// ---- Discrete inverses and the integer distribution ----------------------------------

/// The smallest whole k from `low` to `high` with cdf(k) ≥ p, searched from a starting guess. A
/// relative allowance of a few units in the last place lets p = cdf(k), computed by the same
/// function or copied from a printout, give k.
fn discrete_inv(cdf: impl Fn(f64) -> f64, p: f64, guess: f64, low: f64, high: f64) -> Option<f64> {
    let target = p * (1.0 - 64.0 * f64::EPSILON);
    let mut k = js_min(js_max(guess.floor(), low), high);
    // The normal approximation starts within a few hundred steps of the answer, even in the far tails.
    for _ in 0..100_000 {
        // Past 2^53 whole numbers run together (k - 1 == k), and the search could not end.
        if !is_safe_integer(k) {
            return None;
        }
        let f = cdf(k);
        // A cumulative probability that could not be computed (too large a mean or count) ends the search.
        if f.is_nan() {
            return None;
        }
        if f >= target {
            if k == low || cdf(k - 1.0) < target {
                return Some(k);
            }
            k -= 1.0;
        } else {
            if k >= high {
                return Some(high);
            }
            k += 1.0;
        }
    }
    None
}

pub fn binomial_inv(p: f64, n: f64, q: f64) -> Option<f64> {
    if !is_count(n) || !is_probability(q) || !is_probability(p) {
        return None;
    }
    if p == 0.0 || q == 0.0 {
        return Some(0.0);
    }
    if p == 1.0 || q == 1.0 {
        return Some(n);
    }
    let guess = n * q + normal_inv(p, 0.0, 1.0).unwrap_or(f64::NAN) * (n * q * (1.0 - q)).sqrt();
    discrete_inv(|k| binomial_cdf(k, n, q).unwrap_or(f64::NAN), p, guess, 0.0, n)
}

pub fn poisson_inv(p: f64, mean: f64) -> Option<f64> {
    if !(mean >= 0.0 && mean.is_finite()) || !(0.0..1.0).contains(&p) {
        return None;
    }
    if p == 0.0 || mean == 0.0 {
        return Some(0.0);
    }
    let guess = mean + normal_inv(p, 0.0, 1.0).unwrap_or(f64::NAN) * mean.sqrt();
    discrete_inv(|k| poisson_cdf(k, mean).unwrap_or(f64::NAN), p, guess, 0.0, f64::INFINITY)
}

/// JavaScript's `Number.isSafeInteger`.
fn is_safe_integer(x: f64) -> bool {
    x.is_finite() && x.fract() == 0.0 && x.abs() <= 9007199254740991.0
}

/// Every whole number from the minimum to the maximum equally likely (the discrete uniform).
fn is_range(minimum: f64, maximum: f64) -> bool {
    is_safe_integer(minimum) && is_safe_integer(maximum) && minimum <= maximum
}

pub fn integer_pdf(k: f64, minimum: f64, maximum: f64) -> Option<f64> {
    if !is_range(minimum, maximum) {
        return None;
    }
    let j = k.floor();
    Some(if j < minimum || j > maximum { 0.0 } else { 1.0 / (maximum - minimum + 1.0) })
}

pub fn integer_cdf(k: f64, minimum: f64, maximum: f64) -> Option<f64> {
    if !is_range(minimum, maximum) {
        return None;
    }
    let j = k.floor();
    Some(if j < minimum {
        0.0
    } else if j >= maximum {
        1.0
    } else {
        (j - minimum + 1.0) / (maximum - minimum + 1.0)
    })
}

pub fn integer_inv(p: f64, minimum: f64, maximum: f64) -> Option<f64> {
    if !is_range(minimum, maximum) || !is_probability(p) {
        return None;
    }
    if p == 0.0 {
        return Some(minimum);
    }
    let count = maximum - minimum + 1.0;
    discrete_inv(|k| (k - minimum + 1.0) / count, p, minimum + p * count - 1.0, minimum, maximum)
}

// ---- Counting ------------------------------------------------------------------------

/// n!, exact to the nearest double; whole numbers only (n is rounded down, as in Excel).
pub fn factorial(n: f64) -> Option<f64> {
    let m = n.floor();
    if !(0.0..=170.0).contains(&m) {
        return None;
    }
    let mut product = big::Big::from_integer(1.0);
    for i in 2..=(m as u32) {
        product.mul_small(i);
    }
    finite(product.to_f64())
}

/// The number of ways to choose k of n, exact to the nearest double (n and k rounded down, as in
/// Excel).
pub fn combinations(n: f64, k: f64) -> Option<f64> {
    let (m, j) = (n.floor(), k.floor());
    if m.is_nan() || m < 0.0 || j.is_nan() || j < 0.0 || !m.is_finite() {
        return None;
    }
    if j > m {
        return Some(0.0);
    }
    let r = js_min(j, m - j);
    if r > 100_000.0 {
        return None;
    }
    let mut result = big::Big::from_integer(1.0);
    for i in 1..=(r as u32) {
        result.mul(&big::Big::from_integer(m - r + f64::from(i)));
        result.div_small(i);
        // result is now C(m − r + i, i), which only grows with i: past the largest double it stays past.
        if result.bit_length() > 1024 {
            return None;
        }
    }
    finite(result.to_f64())
}

/// JavaScript's `toNumber` in distributions.ts: a value too large for a double is none.
fn finite(x: f64) -> Option<f64> {
    if x.is_finite() { Some(x) } else { None }
}

/// The few big-integer steps `factorial` and `combinations` take with JavaScript's BigInt.
mod big {
    /// A non-negative integer as 32-bit limbs, least significant first.
    pub struct Big(Vec<u32>);

    impl Big {
        /// An integer-valued, non-negative, finite double, exactly.
        pub fn from_integer(x: f64) -> Big {
            let bits = x.to_bits();
            let exponent = ((bits >> 52) & 0x7ff) as i32;
            if exponent == 0 {
                return Big(Vec::new()); // Zero (no integer is subnormal).
            }
            let mantissa = (bits & ((1 << 52) - 1)) | (1 << 52);
            let shift = exponent - 1075; // x = mantissa · 2^shift
            let mut big = if shift >= 0 {
                Big(vec![mantissa as u32, (mantissa >> 32) as u32])
            } else {
                let whole = mantissa >> (-shift);
                Big(vec![whole as u32, (whole >> 32) as u32])
            };
            if shift > 0 {
                big.shift_left(shift as u32);
            }
            big.trim();
            big
        }

        fn trim(&mut self) {
            while self.0.last() == Some(&0) {
                self.0.pop();
            }
        }

        fn shift_left(&mut self, bits: u32) {
            let (words, rest) = ((bits / 32) as usize, bits % 32);
            let mut shifted = vec![0u32; words];
            let mut carry = 0u32;
            for &limb in &self.0 {
                if rest == 0 {
                    shifted.push(limb);
                } else {
                    shifted.push((limb << rest) | carry);
                    carry = limb >> (32 - rest);
                }
            }
            if carry != 0 {
                shifted.push(carry);
            }
            self.0 = shifted;
        }

        pub fn mul_small(&mut self, factor: u32) {
            let mut carry = 0u64;
            for limb in &mut self.0 {
                let product = u64::from(*limb) * u64::from(factor) + carry;
                *limb = product as u32;
                carry = product >> 32;
            }
            if carry != 0 {
                self.0.push(carry as u32);
            }
            self.trim();
        }

        pub fn mul(&mut self, other: &Big) {
            let mut product = vec![0u32; self.0.len() + other.0.len()];
            for (i, &a) in self.0.iter().enumerate() {
                let mut carry = 0u64;
                for (j, &b) in other.0.iter().enumerate() {
                    let sum = u64::from(a) * u64::from(b) + u64::from(product[i + j]) + carry;
                    product[i + j] = sum as u32;
                    carry = sum >> 32;
                }
                product[i + other.0.len()] = carry as u32;
            }
            self.0 = product;
            self.trim();
        }

        /// Division rounding toward zero, as BigInt's `/`.
        pub fn div_small(&mut self, divisor: u32) {
            let mut remainder = 0u64;
            for limb in self.0.iter_mut().rev() {
                let current = (remainder << 32) | u64::from(*limb);
                *limb = (current / u64::from(divisor)) as u32;
                remainder = current % u64::from(divisor);
            }
            self.trim();
        }

        pub fn bit_length(&self) -> u32 {
            match self.0.last() {
                None => 0,
                Some(&top) => 32 * (self.0.len() as u32 - 1) + (32 - top.leading_zeros()),
            }
        }

        fn bit(&self, index: u32) -> bool {
            self.0.get((index / 32) as usize).is_some_and(|limb| (limb >> (index % 32)) & 1 == 1)
        }

        /// To the nearest double, ties to even, as JavaScript's `Number(bigint)`; infinity past the
        /// largest double.
        pub fn to_f64(&self) -> f64 {
            let length = self.bit_length();
            if length <= 53 {
                let mut value = 0u64;
                for (i, &limb) in self.0.iter().enumerate() {
                    value |= u64::from(limb) << (32 * i);
                }
                return value as f64;
            }
            // The top 53 bits, then round on the next bit and any below it.
            let low = length - 53;
            let mut mantissa = 0u64;
            for index in (low..length).rev() {
                mantissa = (mantissa << 1) | u64::from(self.bit(index));
            }
            let half = self.bit(low - 1);
            let below = (0..low - 1).any(|index| self.bit(index));
            let mut exponent = low as i32;
            if half && (below || mantissa & 1 == 1) {
                mantissa += 1;
                if mantissa == 1 << 53 {
                    mantissa >>= 1;
                    exponent += 1;
                }
            }
            if exponent > 1023 - 52 {
                return f64::INFINITY;
            }
            mantissa as f64 * f64::from_bits(((exponent + 1023) as u64) << 52)
        }
    }
}

// ---- For the formula language --------------------------------------------------------

/// A formula's probability function: its required arguments, then optional ones with defaults.
#[derive(Clone, Copy)]
pub struct DistributionFunction {
    pub required: usize,
    pub defaults: &'static [f64],
    pub function: fn(&[f64]) -> Option<f64>,
}

const fn fixed(required: usize, function: fn(&[f64]) -> Option<f64>) -> DistributionFunction {
    DistributionFunction { required, defaults: &[], function }
}

/// The normal's mean and standard deviation, 0 and 1 when left out.
const fn normal(function: fn(&[f64]) -> Option<f64>) -> DistributionFunction {
    DistributionFunction { required: 1, defaults: &[0.0, 1.0], function }
}

/// An optional threshold as the last argument, 0 when left out.
const fn shifted(required: usize, function: fn(&[f64]) -> Option<f64>) -> DistributionFunction {
    DistributionFunction { required, defaults: &[0.0], function }
}

/// Formula names, as in NORMCDF(x, mean, sd), in v1's order.
pub const DISTRIBUTION_FUNCTIONS: &[(&str, DistributionFunction)] = &[
    ("NORMPDF", normal(|a| normal_pdf(a[0], a[1], a[2]))),
    ("NORMCDF", normal(|a| normal_cdf(a[0], a[1], a[2]))),
    ("NORMINV", normal(|a| normal_inv(a[0], a[1], a[2]))),
    ("TPDF", fixed(2, |a| t_pdf(a[0], a[1]))),
    ("TCDF", fixed(2, |a| t_cdf(a[0], a[1]))),
    ("TINV", fixed(2, |a| t_inv(a[0], a[1]))),
    ("CHISQPDF", fixed(2, |a| chi_square_pdf(a[0], a[1]))),
    ("CHISQCDF", fixed(2, |a| chi_square_cdf(a[0], a[1]))),
    ("CHISQINV", fixed(2, |a| chi_square_inv(a[0], a[1]))),
    ("FPDF", fixed(3, |a| f_pdf(a[0], a[1], a[2]))),
    ("FCDF", fixed(3, |a| f_cdf(a[0], a[1], a[2]))),
    ("FINV", fixed(3, |a| f_inv(a[0], a[1], a[2]))),
    ("BINOMPDF", fixed(3, |a| binomial_pdf(a[0], a[1], a[2]))),
    ("BINOMCDF", fixed(3, |a| binomial_cdf(a[0], a[1], a[2]))),
    ("POISSONPDF", fixed(2, |a| poisson_pdf(a[0], a[1]))),
    ("POISSONCDF", fixed(2, |a| poisson_cdf(a[0], a[1]))),
    ("BINOMINV", fixed(3, |a| binomial_inv(a[0], a[1], a[2]))),
    ("POISSONINV", fixed(2, |a| poisson_inv(a[0], a[1]))),
    ("LOGNORMPDF", shifted(3, |a| lognormal_pdf(a[0], a[1], a[2], a[3]))),
    ("LOGNORMCDF", shifted(3, |a| lognormal_cdf(a[0], a[1], a[2], a[3]))),
    ("LOGNORMINV", shifted(3, |a| lognormal_inv(a[0], a[1], a[2], a[3]))),
    ("EXPONPDF", shifted(2, |a| exponential_pdf(a[0], a[1], a[2]))),
    ("EXPONCDF", shifted(2, |a| exponential_cdf(a[0], a[1], a[2]))),
    ("EXPONINV", shifted(2, |a| exponential_inv(a[0], a[1], a[2]))),
    ("WEIBULLPDF", shifted(3, |a| weibull_pdf(a[0], a[1], a[2], a[3]))),
    ("WEIBULLCDF", shifted(3, |a| weibull_cdf(a[0], a[1], a[2], a[3]))),
    ("WEIBULLINV", shifted(3, |a| weibull_inv(a[0], a[1], a[2], a[3]))),
    ("GAMMAPDF", shifted(3, |a| gamma_pdf(a[0], a[1], a[2], a[3]))),
    ("GAMMACDF", shifted(3, |a| gamma_cdf(a[0], a[1], a[2], a[3]))),
    ("GAMMAINV", shifted(3, |a| gamma_inv(a[0], a[1], a[2], a[3]))),
    ("BETAPDF", fixed(3, |a| beta_pdf(a[0], a[1], a[2]))),
    ("BETACDF", fixed(3, |a| beta_cdf(a[0], a[1], a[2]))),
    ("BETAINV", fixed(3, |a| beta_inv(a[0], a[1], a[2]))),
    ("UNIFPDF", fixed(3, |a| uniform_pdf(a[0], a[1], a[2]))),
    ("UNIFCDF", fixed(3, |a| uniform_cdf(a[0], a[1], a[2]))),
    ("UNIFINV", fixed(3, |a| uniform_inv(a[0], a[1], a[2]))),
    ("FACT", fixed(1, |a| factorial(a[0]))),
    ("COMBIN", fixed(2, |a| combinations(a[0], a[1]))),
];

/// Call a formula's probability function by name, filling optional arguments with their defaults,
/// as the formula language does; none for an unknown name or the wrong number of arguments.
pub fn call(name: &str, args: &[f64]) -> Option<f64> {
    let (_, spec) = DISTRIBUTION_FUNCTIONS.iter().find(|(known, _)| *known == name)?;
    if args.len() < spec.required || args.len() > spec.required + spec.defaults.len() {
        return None;
    }
    let mut full = args.to_vec();
    full.extend_from_slice(&spec.defaults[args.len() - spec.required..]);
    (spec.function)(&full)
}
