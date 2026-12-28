//! The gamma function's logarithm and its derivatives, as the life distributions' means, standard
//! deviations and the gamma family need them.

use crate::pymath::lgamma;

/// ζ(k) − 1 for k from 2.
#[allow(clippy::excessive_precision, clippy::unreadable_literal)]
const ZETA_LESS_1: [f64; 31] = [
    0.64493406684822644,
    0.20205690315959429,
    0.082323233711138192,
    0.036927755143369926,
    0.01734306198444914,
    0.0083492773819228268,
    0.0040773561979443394,
    0.0020083928260822144,
    0.00099457512781808534,
    0.00049418860411946456,
    0.0002460865533080483,
    0.00012271334757848915,
    6.1248135058704829e-5,
    3.0588236307020494e-5,
    1.5282259408651872e-5,
    7.6371976378997623e-6,
    3.8172932649998399e-6,
    1.9082127165539389e-6,
    9.5396203387279611e-7,
    4.7693298678780646e-7,
    2.3845050272773299e-7,
    1.1921992596531107e-7,
    5.960818905125948e-8,
    2.980350351465228e-8,
    1.4901554828365041e-8,
    7.4507117898354295e-9,
    3.7253340247884571e-9,
    1.862659723513049e-9,
    9.3132743241966818e-10,
    4.6566290650337841e-10,
    2.3283118336765055e-10,
];

const GAMMA: f64 = 0.577_215_664_901_532_9;

/// Σ over k from 2 of (−1)ᵏ(ζ(k) − 1)·c(k)·xᵏ/k.
fn zeta_series(x: f64, c: impl Fn(i32) -> f64) -> f64 {
    let (mut sum, mut power) = (0.0, -x);
    for (i, zeta) in ZETA_LESS_1.iter().enumerate() {
        let k = i as i32 + 2;
        power *= -x;
        let term = zeta * c(k) * power / f64::from(k);
        sum += term;
        if term.abs() < 1e-18 * f64::abs(sum) {
            break;
        }
    }
    sum
}

/// ln Γ(1 + x) for x > −1, to full relative precision near its zeros at 0 and 1 too.
pub fn ln_gamma_1p(x: f64) -> f64 {
    if x.abs() <= 0.5 {
        return x * (1.0 - GAMMA) - x.ln_1p() + zeta_series(x, |_| 1.0);
    }
    if x > 0.5 && x <= 1.5 {
        // Γ(1 + x) = x·Γ(1 + (x − 1)).
        let y = x - 1.0;
        return y * (1.0 - GAMMA) + zeta_series(y, |_| 1.0);
    }
    lgamma(1.0 + x)
}

/// ln Γ(1 + 2s) − 2 ln Γ(1 + s) for s ≥ 0: the logarithm of 1 plus the squared coefficient of
/// variation of a Weibull with σ = s, about π²s²/6 for small s.
pub fn ln_gamma_double(s: f64) -> f64 {
    if s <= 0.25 {
        return (s * s / (1.0 + 2.0 * s)).ln_1p() + zeta_series(s, |k| f64::from(k).exp2() - 2.0);
    }
    ln_gamma_1p(2.0 * s) - 2.0 * ln_gamma_1p(s)
}

/// ψ(x) = d ln Γ/dx for x > 0.
pub fn digamma(mut x: f64) -> f64 {
    let mut less = 0.0;
    while x < 12.0 {
        less += 1.0 / x;
        x += 1.0;
    }
    x.ln() - ln_less_digamma_tail(x) - less
}

/// ln x − ψ(x) by its asymptotic series, for x ≥ 12.
fn ln_less_digamma_tail(x: f64) -> f64 {
    let z = 1.0 / (x * x);
    1.0 / (2.0 * x)
        + z * (1.0 / 12.0
            - z * (1.0 / 120.0 - z * (1.0 / 252.0 - z * (1.0 / 240.0 - z * (1.0 / 132.0 - z * (691.0 / 32760.0 - z / 12.0))))))
}

/// ln x − ψ(x) for x > 0, without cancellation at large x.
pub fn ln_less_digamma(x: f64) -> f64 {
    if x < 12.0 {
        return ln_less_digamma(x + 1.0) + 1.0 / x - (1.0 / x).ln_1p();
    }
    ln_less_digamma_tail(x)
}

/// ψ′(x) for x > 0.
pub fn trigamma(mut x: f64) -> f64 {
    let mut sum = 0.0;
    while x < 15.0 {
        sum += 1.0 / (x * x);
        x += 1.0;
    }
    let z = 1.0 / (x * x);
    sum + 1.0 / x
        + 0.5 * z
        + z / x
            * (1.0 / 6.0 - z * (1.0 / 30.0 - z * (1.0 / 42.0 - z * (1.0 / 30.0 - z * (5.0 / 66.0 - z * (691.0 / 2730.0 - z * 7.0 / 6.0))))))
}

/// x·ψ′(x) − 1 for x > 0, about 1/(2x) at large x, without cancellation there.
pub fn trigamma_excess(x: f64) -> f64 {
    if x < 15.0 {
        return x * trigamma(x) - 1.0;
    }
    let z = 1.0 / (x * x);
    0.5 / x
        + z * (1.0 / 6.0 - z * (1.0 / 30.0 - z * (1.0 / 42.0 - z * (1.0 / 30.0 - z * (5.0 / 66.0 - z * (691.0 / 2730.0 - z * 7.0 / 6.0))))))
}

/// k ln k − k − ln Γ(k), about ½ ln(k/2π), without cancellation at large k.
pub fn gamma_peak(k: f64) -> f64 {
    if k < 12.0 {
        return k * k.ln() - k - lgamma(k);
    }
    let z = 1.0 / (k * k);
    let rest = (1.0 / 12.0 - z * (1.0 / 360.0 - z * (1.0 / 1260.0 - z * (1.0 / 1680.0 - z * (1.0 / 1188.0 - z * 691.0 / 360_360.0))))) / k;
    0.5 * (k / std::f64::consts::TAU).ln() - rest
}
