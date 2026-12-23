//! SciPy's regularized incomplete gamma and beta functions and their inverses (`gammainc`,
//! `gammaincc`, `gammaincinv`, `gammainccinv`, `betainc`, `betaincc`, `betaincinv`,
//! `betainccinv`), for the Distribution plot's gamma, chi-square, beta, F, Poisson and binomial
//! tails and quantiles. They keep about 13 significant digits against mpmath for shapes from 0.001
//! to 10⁹, where v1's (`distributions.rs`, which Calc still uses) lose digits beyond about 10⁴:
//!
//! - the factor in front, x^a e^−x / Γ(a + 1) and its beta counterpart, comes from Loader's
//!   saddle-point form (the Stirling error and the deviance), as R's `dpois_raw` and `dbinom_raw`,
//!   instead of e to a sum of ln Γ terms, which cancel to about ε·a;
//! - the series and continued fractions may take as many terms as the shapes need, about
//!   9·√a near the middle, instead of stopping at 10,000;
//! - Q(a, x) for a < 1 and x < a + 1 comes from its own series, as Cephes' `igamc` does, not as
//!   1 − P, which would cancel;
//! - the inverses are solved for ln x, so a quantile of 10⁻¹⁶⁰ (a gamma of shape 0.01) is found
//!   as surely as one of 1.

use std::f64::consts::PI;

use crate::pymath::lgamma;
use crate::scipy::{deviance, stirling_error};

const TINY: f64 = 1e-300;

/// How many terms a series or continued fraction may take for shapes of this size.
fn most_terms(size: f64) -> u32 {
    (10_000.0 + 50.0 * size.sqrt()).min(1e8) as u32
}

/// ln Γ(1 + a) for 0 ≤ a ≤ 1 to its own last digits (`lgamma` near 1 keeps only absolute ones,
/// which Q(a, x) for a < 1 would lose when it is small): Taylor's series of ln Γ(2 + e) in
/// e = a or a − 1, whose terms are (ζ(k) − 1)·eᵏ/k, as Cephes' `lgam1p` does.
#[allow(clippy::excessive_precision, reason = "mpmath's values, to 22 digits")]
fn lgamma1p(a: f64) -> f64 {
    /// ζ(k) − 1 for k = 2 to 31, from mpmath.
    const ZETA_MINUS_ONE: [f64; 30] = [
        0.6449340668482264364724,
        0.2020569031595942853997,
        0.082323233711138191516,
        0.03692775514336992633137,
        0.01734306198444913971452,
        0.008349277381922826839798,
        0.004077356197944339378685,
        0.002008392826082214417853,
        0.000994575127818085337146,
        0.0004941886041194645587023,
        0.000246086553308048298638,
        0.0001227133475784891467518,
        0.00006124813505870482925855,
        0.00003058823630702049355173,
        0.00001528225940865187173257,
        0.0000076371976378997622736,
        0.000003817293264999839856462,
        0.000001908212716553938925657,
        9.53962033872796113152e-7,
        4.769329867878064631167e-7,
        2.384505027277329900036e-7,
        1.192199259653110730678e-7,
        5.960818905125947961244e-8,
        2.980350351465228018606e-8,
        1.490155482836504123466e-8,
        7.450711789835429491981e-9,
        3.725334024788457054819e-9,
        1.862659723513049006404e-9,
        9.313274324196681828718e-10,
        4.656629065033784072989e-10,
    ];
    const EULER: f64 = 0.577_215_664_901_532_860_6;
    // ln Γ(2 + e) = (1 − γ)e + Σ (−1)ᵏ (ζ(k) − 1) eᵏ/k.
    let around_two = |e: f64| {
        let (mut power, mut total) = (-e, 0.0);
        for (i, z) in ZETA_MINUS_ONE.iter().enumerate() {
            power *= -e;
            total += z * power / (i as f64 + 2.0);
        }
        (1.0 - EULER) * e + total
    };
    if a <= 0.5 { around_two(a) - a.ln_1p() } else { around_two(a - 1.0) }
}

/// x^a e^−x / Γ(a + 1), the Poisson probability of a at mean x, for a > 0 and x > 0.
fn gamma_front(a: f64, x: f64) -> f64 {
    if a < 1.0 {
        return (a * x.ln() - x - lgamma1p(a)).exp();
    }
    (-stirling_error(a) - deviance(a, x)).exp() / (2.0 * PI * a).sqrt()
}

/// P(a, x) by its series, for x < a + 1.
fn lower_series(a: f64, x: f64) -> f64 {
    let front = gamma_front(a, x);
    if front == 0.0 {
        return 0.0;
    }
    let (mut term, mut total) = (1.0, 1.0);
    for n in 1..most_terms(a) {
        term *= x / (a + f64::from(n));
        total += term;
        if term < total * f64::EPSILON / 2.0 {
            return front * total;
        }
    }
    f64::NAN
}

/// Q(a, x) by its continued fraction (modified Lentz), for x ≥ a + 1.
fn upper_fraction(a: f64, x: f64) -> f64 {
    // Q is below a·front, so nothing is left once the front underflows (and 1/x, at the largest
    // doubles, would be subnormal and never let the fraction settle).
    let front = gamma_front(a, x);
    if front == 0.0 {
        return 0.0;
    }
    let mut b = x + 1.0 - a;
    let mut c = 1.0 / TINY;
    let mut d = 1.0 / b;
    let mut h = d;
    for i in 1..most_terms(a) {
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
        if (step - 1.0).abs() <= f64::EPSILON {
            return a * front * h;
        }
    }
    f64::NAN
}

/// Q(a, x) for a < 1 and x < a + 1: 1 − x^a/Γ(a + 1) − x^a/Γ(a + 1) · Σₙ a(−x)ⁿ/(n!(a + n)), the
/// first part by expm1 so nothing cancels.
fn upper_series(a: f64, x: f64) -> f64 {
    let log_front = a * x.ln() - lgamma1p(a);
    let (mut term, mut total) = (1.0, 0.0);
    for n in 1..200 {
        let n = f64::from(n);
        term *= -x / n;
        let part = a * term / (a + n);
        total += part;
        if part.abs() < total.abs() * f64::EPSILON / 2.0 {
            break;
        }
    }
    -log_front.exp_m1() - log_front.exp() * total
}

/// The regularized incomplete gamma function P(a, x), or (`upper`) Q(a, x) = 1 − P(a, x), for
/// a > 0 and x ≥ 0; NaN otherwise.
pub fn gamma_inc(a: f64, x: f64, upper: bool) -> f64 {
    if a.is_nan() || x.is_nan() || a <= 0.0 || x < 0.0 || a.is_infinite() {
        return f64::NAN;
    }
    if x == 0.0 {
        return if upper { 1.0 } else { 0.0 };
    }
    if x.is_infinite() {
        return if upper { 0.0 } else { 1.0 };
    }
    // Large shapes near the peak: Temme's expansion, where the series below would take millions
    // of terms and keep about 11 digits at a = 10¹².
    if crate::temme::applies(a, x) {
        return crate::temme::asymptotic(a, x, upper);
    }
    if x < a + 1.0 {
        if upper && a < 1.0 {
            return upper_series(a, x);
        }
        let p = lower_series(a, x);
        return if upper { 1.0 - p } else { p };
    }
    let q = upper_fraction(a, x);
    if upper { q } else { 1.0 - q }
}

/// x^a y^b / (a·B(a, b)) with y = 1 − x, as (b/(a + b)) times the binomial probability of a in
/// a + b trials (Loader's `dbinom_raw`), for a, b > 0 and 0 < x < 1. The smaller of x and y is
/// taken as given and the larger as 1 minus it, carried to twice a double's digits: at a + b = 10⁹
/// the bit that 1 − 0.49999 rounds away is worth 10⁻¹² of the answer.
pub(crate) fn beta_front(a: f64, b: f64, x: f64, y: f64) -> f64 {
    let n = a + b;
    let small = x.min(y);
    let big = 1.0 - small;
    // The exact 1 − small is big + extra: 1 − big and then its difference from small are exact.
    let extra = (1.0 - big) - small;
    let (x_extra, y_extra) = if x <= y { (0.0, extra) } else { (extra, 0.0) };
    let (x, y) = if x <= y { (small, big) } else { (big, small) };
    let lc =
        stirling_error(n) - stirling_error(a) - stirling_error(b) - exact_deviance(a, n, x, x_extra) - exact_deviance(b, n, y, y_extra);
    let lf = (2.0 * PI).ln() + a.ln() + b.ln() - n.ln();
    b / n * (lc - 0.5 * lf).exp()
}

/// The deviance of k from the mean n·(p + extra), near the mean with the digits n·p loses in
/// rounding, and n·extra, put back by the deviance's slope, 1 − k/m.
fn exact_deviance(k: f64, n: f64, p: f64, extra: f64) -> f64 {
    let m = n * p;
    if (k - m).abs() >= 0.1 * (k + m) {
        // Far from the mean nothing cancels, and k·ln(k/m) is taken as k·(ln(k/n) − ln p), since
        // n·p may underflow (p = 5·10⁻³²⁴).
        return k * ((k / n).ln() - p.ln()) + m - k;
    }
    let lost = n.mul_add(p, -m) + n * extra;
    deviance(k, m) + lost * (1.0 - k / m)
}

/// The continued fraction of I_x(a, b) (modified Lentz).
fn beta_fraction(a: f64, b: f64, x: f64) -> f64 {
    let (qab, qap, qam) = (a + b, a + 1.0, a - 1.0);
    let mut c = 1.0;
    let mut d = 1.0 - (qab * x) / qap;
    if d.abs() < TINY {
        d = TINY;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..most_terms(a + b) {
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
        if (step - 1.0).abs() <= f64::EPSILON {
            return h;
        }
    }
    f64::NAN
}

/// I_x(a, b) for a, b > 1 by Didonato and Morris's continued fraction (TOMS 708's `bfrac`), given
/// x^a y^b/(a·B(a, b)) and λ = a − (a + b)x, which the caller takes from whichever of x and y is
/// exact: near the mean the two terms of λ cancel, and at a + b = 10⁹ the bit lost in rounding
/// 1 − x would cost 10⁻⁹ of the answer, where the plain fraction's 1 − (a + b)x/(a + 1) does.
fn beta_fraction_lambda(a: f64, b: f64, x: f64, y: f64, lambda: f64, front: f64) -> f64 {
    let c = 1.0 + lambda;
    let (c0, c1, yp1) = (b / a, 1.0 + 1.0 / a, y + 1.0);
    let (mut n, mut p, mut s) = (0.0, 1.0, a + 1.0);
    let (mut an, mut bn, mut anp1, mut bnp1) = (0.0, 1.0, 1.0, c / c1);
    let mut r = c1 / c;
    for _ in 0..most_terms(a + b) {
        n += 1.0;
        let t = n / a;
        let w = n * (b - n) * x;
        let e = a / s;
        let alpha = (p * (p + c0) * e * e) * (w * x);
        let e = (1.0 + t) / (c1 + t + t);
        let beta = n + w / s + e * (c + n * yp1);
        p = 1.0 + t;
        s += 2.0;
        let next_a = alpha * an + beta * anp1;
        an = anp1;
        anp1 = next_a;
        let next_b = alpha * bn + beta * bnp1;
        bn = bnp1;
        bnp1 = next_b;
        let r0 = r;
        r = anp1 / bnp1;
        if (r - r0).abs() <= f64::EPSILON * r {
            return a * front * r;
        }
        an /= bnp1;
        bn /= bnp1;
        anp1 = r;
        bnp1 = 1.0;
    }
    f64::NAN
}

/// λ = a − (a + b)x = (a + b)y − b, from the smaller of x and y, which is the one given exactly.
fn beta_lambda(a: f64, b: f64, x: f64, y: f64) -> f64 {
    if x <= y { a - (a + b) * x } else { (a + b) * y - b }
}

/// The regularized incomplete beta function I_x(a, b), or (`upper`) 1 − I_x(a, b), with y = 1 − x
/// given separately so it keeps its digits; for a, b > 0 and 0 ≤ x ≤ 1, NaN otherwise.
pub fn beta_inc(a: f64, b: f64, x: f64, y: f64, upper: bool) -> f64 {
    if [a, b, x, y].iter().any(|v| v.is_nan()) || a <= 0.0 || b <= 0.0 || a.is_infinite() || b.is_infinite() || x < 0.0 || y < 0.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return if upper { 1.0 } else { 0.0 };
    }
    if y == 0.0 {
        return if upper { 0.0 } else { 1.0 };
    }
    // A shape of exactly 1 has a closed form: I_x(1, b) = 1 − y^b and I_x(a, 1) = x^a, each power
    // taken from the logarithm of whichever of x and y is exact (Clopper and Pearson's bounds for
    // 0 or n events of n are these).
    if a == 1.0 || b == 1.0 {
        let (ln_x, ln_y) = if x <= y { (x.ln(), (-x).ln_1p()) } else { ((-y).ln_1p(), y.ln()) };
        let (lower, complement) =
            if a == 1.0 { (-(b * ln_y).exp_m1(), (b * ln_y).exp()) } else { ((a * ln_x).exp(), -(a * ln_x).exp_m1()) };
        return if upper { complement } else { lower };
    }
    // Didonato and Morris's fraction with λ from the exact side for a, b > 1, and also where one
    // shape is at most 1 and the other large, where the plain fraction's 1 − (a + b)x/(a + 1)
    // loses the digits of x that rounding 1 − x dropped (2e-9 of an F tail at 10⁸ degrees of freedom).
    let large = (a > 1.0 && b > 1.0) || a + b > 1e3;
    if x < (a + 1.0) / (a + b + 2.0) {
        let front = beta_front(a, b, x, y);
        let lower = if front == 0.0 {
            0.0
        } else if large {
            beta_fraction_lambda(a, b, x, y, beta_lambda(a, b, x, y), front)
        } else {
            front * beta_fraction(a, b, x)
        };
        let lower = lower.clamp(0.0, 1.0);
        return if upper { 1.0 - lower } else { lower };
    }
    let front = beta_front(b, a, y, x);
    let complement = if front == 0.0 {
        0.0
    } else if large {
        beta_fraction_lambda(b, a, y, x, beta_lambda(b, a, y, x), front)
    } else {
        front * beta_fraction(b, a, y)
    };
    let complement = complement.clamp(0.0, 1.0);
    if upper { complement } else { 1.0 - complement }
}

/// The x = e^t, t in [lo, hi], where `rising`(x) = 0: Newton steps on t kept inside the bracket,
/// with bisection when a step would leave it or when the last one did not halve |f| (far in a
/// tail Newton's steps on t shrink by only about 1/x each, and 400 of them stopped 12% short of a
/// gamma's root at a tail of 10⁻²⁰⁰), then a few Newton steps on x itself, since t holds x only to
/// its own last digit (about 10⁻¹⁴ of x at x = 10⁹); `slope` is the derivative in ln x. NaN if
/// the bracket has not closed after 400 steps.
fn solve_log(rising: impl Fn(f64) -> f64, slope: impl Fn(f64) -> f64, mut lo: f64, mut hi: f64, guess: f64) -> f64 {
    let mut t = if guess > lo && guess < hi { guess } else { (lo + hi) / 2.0 };
    let mut last = f64::INFINITY;
    let mut closed = false;
    for _ in 0..400 {
        let f = rising(t.exp());
        if f == 0.0 {
            return t.exp();
        }
        if f.is_nan() {
            return f64::NAN;
        }
        if f < 0.0 {
            lo = t;
        } else {
            hi = t;
        }
        let d = slope(t.exp());
        let mut next = if d > 0.0 && d.is_finite() && f.abs() <= 0.5 * last { t - f / d } else { f64::NAN };
        last = f.abs();
        if !(next > lo && next < hi) {
            next = (lo + hi) / 2.0;
        }
        let close = 2.0 * f64::EPSILON * next.abs().max(1.0);
        if (next - t).abs() <= close || hi - lo <= close {
            t = next;
            closed = true;
            break;
        }
        t = next;
    }
    if !closed {
        return f64::NAN;
    }
    let mut x = t.exp();
    for _ in 0..3 {
        let (f, d) = (rising(x), slope(x));
        if f == 0.0 || !(d > 0.0 && d.is_finite()) {
            break;
        }
        let next = x - x * (f / d);
        if !(next > 0.0 && rising(next).abs() < f.abs()) {
            break;
        }
        x = next;
    }
    x
}

/// The function an inverse solves, rising with ln x, and its slope in ln x, for the tail `tail`(x)
/// that should be p (`rises` when it grows with x; `slope` its derivative's size in ln x). For
/// p below ½ both are taken in logarithms, ±(ln tail − ln p), on which Newton's steps stay fast
/// far into a tail, where p − tail creeps by about 1/x a step; else p − tail as it is.
fn in_logs(
    p: f64,
    tail: impl Fn(f64) -> f64 + Copy,
    rises: bool,
    slope: impl Fn(f64) -> f64 + Copy,
) -> (impl Fn(f64) -> f64, impl Fn(f64) -> f64) {
    let logs = p < 0.5;
    let ln_p = p.ln();
    let rising = move |x: f64| {
        let t = tail(x);
        match (logs, rises) {
            (true, true) => t.ln() - ln_p,
            (true, false) => ln_p - t.ln(),
            (false, true) => t - p,
            (false, false) => p - t,
        }
    };
    let rate = move |x: f64| if logs { slope(x) / tail(x) } else { slope(x) };
    (rising, rate)
}

/// ln of the smallest positive double and of the largest: where the inverses look for ln x.
const LN_SMALLEST: f64 = -744.440_071_921_381_3;
const LN_LARGEST: f64 = 709.782_712_893_384;

/// The x where P(a, x) = p, or (`upper`) Q(a, x) = p, for a > 0 and 0 ≤ p ≤ 1; NaN otherwise.
pub fn gamma_inc_inv(p: f64, a: f64, upper: bool) -> f64 {
    if p.is_nan() || a.is_nan() || a <= 0.0 || a.is_infinite() || !(0.0..=1.0).contains(&p) {
        return f64::NAN;
    }
    // The tail that is p, as a function rising with ln x; d/d(ln x) of P(a, x) is x^a e^−x / Γ(a).
    let (rising, slope) = in_logs(p, |x| gamma_inc(a, x, upper), !upper, |x| a * gamma_front(a, x));
    if (p == 0.0 && !upper) || (p == 1.0 && upper) || rising(LN_SMALLEST.exp()) >= 0.0 {
        return 0.0;
    }
    if (p == 1.0 && !upper) || (p == 0.0 && upper) || rising(LN_LARGEST.exp()) <= 0.0 {
        return f64::INFINITY;
    }
    let lower = if upper { 1.0 - p } else { p };
    let guess = if a < 1.0 || lower < 1e-3 {
        // Near 0, P(a, x) ≈ x^a / Γ(a + 1).
        (lower.ln() + lgamma(a + 1.0)) / a
    } else {
        // Wilson and Hilferty.
        let z = crate::pymath::normal_inv_cdf(lower);
        let h = 1.0 / (9.0 * a);
        (a * (1.0 - h + z * h.sqrt()).powi(3)).max(1e-300).ln()
    };
    solve_log(rising, slope, LN_SMALLEST, LN_LARGEST, guess)
}

/// The (x, 1 − x) where I_x(a, b) = p, or (`upper`) 1 − I_x(a, b) = p, for a, b > 0 and
/// 0 ≤ p ≤ 1, each with its own digits; NaNs otherwise.
pub fn beta_inc_inv(p: f64, a: f64, b: f64, upper: bool) -> (f64, f64) {
    let nan = (f64::NAN, f64::NAN);
    if [p, a, b].iter().any(|v| v.is_nan()) || a <= 0.0 || b <= 0.0 || a.is_infinite() || b.is_infinite() || !(0.0..=1.0).contains(&p) {
        return nan;
    }
    if (p == 0.0 && !upper) || (p == 1.0 && upper) {
        return (0.0, 1.0);
    }
    if (p == 1.0 && !upper) || (p == 0.0 && upper) {
        return (1.0, 0.0);
    }
    // The answer is at most ½ when the given tail at ½ is not passed.
    let half = beta_inc(a, b, 0.5, 0.5, upper);
    let low_half = if upper { p >= half } else { p <= half };
    let ln_half = -std::f64::consts::LN_2;
    if low_half {
        // Solve for ln x; I_x(a, b) rises with it, and d/d(ln x) of it is x^a y^(b−1)/B(a, b).
        let (rising, slope) = in_logs(p, |x| beta_inc(a, b, x, 1.0 - x, upper), !upper, |x| a * beta_front(a, b, x, 1.0 - x) / (1.0 - x));
        if rising(LN_SMALLEST.exp()) >= 0.0 {
            return (0.0, 1.0);
        }
        // Near 0, I_x(a, b) ≈ x^a / (a·B(a, b)).
        let lower = if upper { 1.0 - p } else { p };
        let guess = (lower.ln() + a.ln() + lgamma(a) + lgamma(b) - lgamma(a + b)) / a;
        let x = solve_log(rising, slope, LN_SMALLEST, ln_half, guess);
        return (x, 1.0 - x);
    }
    // Solve for ln y; 1 − I_x(a, b) = I_y(b, a) rises with it.
    let (rising, slope) = in_logs(p, |y| beta_inc(b, a, y, 1.0 - y, !upper), upper, |y| b * beta_front(b, a, y, 1.0 - y) / (1.0 - y));
    if rising(LN_SMALLEST.exp()) >= 0.0 {
        return (1.0, 0.0);
    }
    let upper_p = if upper { p } else { 1.0 - p };
    let guess = (upper_p.ln() + b.ln() + lgamma(a) + lgamma(b) - lgamma(a + b)) / b;
    let y = solve_log(rising, slope, LN_SMALLEST, ln_half, guess);
    (1.0 - y, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_billion_trials_near_the_mean_keep_their_digits() {
        // 1 − I_p(1001, 10⁹ − 1000) at p just past the mean, from mpmath at 40 digits; the plain
        // continued fraction on 1 − p, rounded, lost 2·10⁻⁹ of it.
        let p = 1.063_952_101_995_288_6e-6;
        let mpmath = 0.025 - 2.800_763_724_031_26e-16;
        let found = beta_inc(1001.0, 1e9 - 1000.0, p, 1.0 - p, true);
        assert!((found / mpmath - 1.0).abs() < 2e-14, "{found}");
        let (root, _) = beta_inc_inv(0.025, 1001.0, 1e9 - 1000.0, true);
        assert!((root / p - 1.0).abs() < 1e-15, "{root}");
    }
}
