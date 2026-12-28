//! What v1's Python takes from SciPy's special functions and Rust lacks: `ndtr`, the standard
//! normal's cumulative probability behind `stats.norm.cdf` and `sf`, `log_ndtr`, the log of the
//! standard normal's cumulative probability behind `stats.norm.logcdf` and `logsf`, and the
//! adjusted skewness and kurtosis of `stats.skew` and `stats.kurtosis`, Student's t, and `binom.pmf`
//! (Loader's binomial density). SciPy's `chi2.ppf` and `binom.cdf` are `distributions::chi_square_inv`
//! and `binomial_cdf`.

use std::f64::consts::{FRAC_1_SQRT_2, PI};

use crate::distributions::{log_gamma, t_inv, t_pdf};
use crate::pymath::normal_inv_cdf;
use crate::sum::np_mean;

/// `scipy.special.ndtr`, behind `stats.norm.cdf` and (as ndtr(−x)) `stats.norm.sf`: P(Z <= x) for a
/// standard normal Z, as Cephes computes it, with t = x/√2: ½ + ½·erf(t) for |t| < 1/√2, else
/// ½·erfc(|t|), taken from 1 for t > 0. Near 1 this rounds as SciPy does, where ½·erfc(−t) can
/// part from it by an ulp, which an inverse would multiply by 1/φ(x) (1e5 at x = 4.5). Its erf and
/// erfc are the libm crate's, not Cephes', so the two can part in the last bit.
pub fn ndtr(x: f64) -> f64 {
    let t = x * FRAC_1_SQRT_2;
    let z = t.abs();
    if z < FRAC_1_SQRT_2 {
        return 0.5 + 0.5 * libm::erf(t);
    }
    let y = 0.5 * libm::erfc(z);
    if t > 0.0 { 1.0 - y } else { y }
}

/// `scipy.special.log_ndtr`: ln P(Z <= x) for a standard normal Z, accurate in both tails, with
/// t = x/√2: ln(1 − erfc(t)/2) from x = −1 up, ln(erfc(−t)/2) below, and past −20, where erfc would
/// lose its digits to underflow, Cephes' asymptotic series. Its erfc is the libm crate's, not
/// SciPy's, so the two part a little (measured against SciPy 1.18 by the R2 gate review): within 3
/// ulps below 0, 10 ulps from 0 to 5, and 6e-14 of the value from 5 to 37, where it is below 3e-7
/// and each erfc rounds exp(−t²) its own way; past 37.5 SciPy gives −0 and this a subnormal.
pub fn log_ndtr(x: f64) -> f64 {
    let t = x * FRAC_1_SQRT_2;
    if x >= -1.0 || x.is_nan() {
        return (-libm::erfc(t) / 2.0).ln_1p();
    }
    if x > -20.0 {
        return (libm::erfc(-t) / 2.0).ln();
    }
    let log_lhs = -0.5 * x * x - (-x).ln() - 0.5 * (2.0 * PI).ln();
    let (mut last_total, mut right_hand_side, mut numerator, mut denom_factor) = (0.0_f64, 1.0_f64, 1.0_f64, 1.0_f64);
    let denom_cons = 1.0 / (x * x);
    let (mut sign, mut i) = (1.0_f64, 0.0_f64);
    while (last_total - right_hand_side).abs() > f64::EPSILON {
        i += 1.0;
        last_total = right_hand_side;
        sign = -sign;
        denom_factor *= denom_cons;
        numerator *= 2.0 * i - 1.0;
        right_hand_side += sign * numerator * denom_factor;
    }
    log_lhs + right_hand_side.ln()
}

/// The central moments SciPy's `skew` and `kurtosis` take: the mean of (x − x̄)^order, with
/// x̄ NumPy's mean, and whether the second is too small to tell from rounding (SciPy's `zero`).
fn central_moments(data: &[f64]) -> (f64, f64, f64, f64, bool) {
    let mean = np_mean(data);
    let deviations: Vec<f64> = data.iter().map(|x| x - mean).collect();
    let moment = |order: f64| np_mean(&deviations.iter().map(|d| if order == 2.0 { d * d } else { d.powf(order) }).collect::<Vec<_>>());
    let (m2, m3, m4) = (moment(2.0), moment(3.0), moment(4.0));
    let floor = f64::EPSILON * mean;
    (mean, m2, m3, m4, m2 <= floor * floor)
}

/// `scipy.stats.skew(data, bias=False)`: the adjusted Fisher-Pearson skewness G1; NaN when the
/// spread is too small to tell from rounding.
pub fn skew_unbiased(data: &[f64]) -> f64 {
    let n = data.len() as f64;
    let (_, m2, m3, _, zero) = central_moments(data);
    if zero {
        return f64::NAN;
    }
    if data.len() > 2 { ((n - 1.0) * n).sqrt() / (n - 2.0) * m3 / m2.powf(1.5) } else { m3 / m2.powf(1.5) }
}

/// `scipy.stats.kurtosis(data, bias=False)`: the adjusted excess kurtosis G2 (Fisher's); NaN when the
/// spread is too small to tell from rounding.
pub fn kurtosis_unbiased(data: &[f64]) -> f64 {
    let n = data.len() as f64;
    let (_, m2, _, m4, zero) = central_moments(data);
    if zero {
        return f64::NAN;
    }
    if data.len() > 3 {
        let corrected = 1.0 / (n - 2.0) / (n - 3.0) * ((n * n - 1.0) * m4 / (m2 * m2) - 3.0 * ((n - 1.0) * (n - 1.0)));
        // SciPy adds 3 to give the kurtosis, then takes 3 away for the excess.
        (corrected + 3.0) - 3.0
    } else {
        m4 / (m2 * m2) - 3.0
    }
}

/// `stats.binom.cdf(k, n, 0.5)` for k = 0, 1, …, n in turn: C(n, j)/2^n summed term by term,
/// each term from the last by the ratio (n − j)/(j + 1), the running sums scaled by exact powers of
/// two so that none underflows. Within about 1e-13 of SciPy's (Boost's incomplete beta) for n in
/// the thousands, where `distributions::binomial_cdf` (v1's, kept for the Calc formulas) parts by
/// up to 5.6e-12.
pub fn binomial_half_cdfs(n: u64) -> impl Iterator<Item = f64> {
    let (mut term, mut total, mut scale, mut j) = (1.0_f64, 1.0_f64, 0_i32, 0_u64);
    std::iter::from_fn(move || {
        if j > n {
            return None;
        }
        let cdf = if j == n { 1.0 } else { libm::scalbn(total, scale - n as i32) };
        term = term * (n - j) as f64 / (j + 1) as f64;
        total += term;
        if total > 2f64.powi(600) {
            (term, total, scale) = (term * 2f64.powi(-600), total * 2f64.powi(-600), scale + 600);
        }
        j += 1;
        Some(cdf)
    })
}

/// The Stirling series' error, ln Γ(n + 1) − (n + ½) ln n + n − ln √(2π), for Loader's binomial
/// density: from mpmath at the half-integers up to 15, and from the series above.
#[allow(clippy::excessive_precision, reason = "mpmath's values, to 25 digits")]
pub(crate) fn stirling_error(n: f64) -> f64 {
    const HALVES: [f64; 31] = [
        0.0,
        0.1534264097200273452913839,
        0.08106146679532725821967026,
        0.0548141210519176538961387,
        0.04134069595540929409382208,
        0.03316287351993628748511051,
        0.02767792568499833914878929,
        0.02374616365629749597133028,
        0.02079067210376509311152277,
        0.01848845053267318523077936,
        0.01664469118982119216319487,
        0.01513497322191737887351384,
        0.01387612882307074799874573,
        0.01281046524292022692425066,
        0.01189670994589177009505572,
        0.01110455975820691732663076,
        0.01041126526197209649747857,
        0.009799416126158803298390373,
        0.009255462182712732917728637,
        0.008768700134139385462955047,
        0.008330563433362871256469319,
        0.007934114564314020547249562,
        0.007573675487951840794972024,
        0.007244554301320383179546197,
        0.006942840107209529865664153,
        0.006665247032707682442356181,
        0.006408994188004207068439631,
        0.006171712263039457647534605,
        0.005951370112758847735624416,
        0.005746216513010115682026102,
        0.00555473355196280137103869,
    ];
    const S0: f64 = 1.0 / 12.0;
    const S1: f64 = 1.0 / 360.0;
    const S2: f64 = 1.0 / 1260.0;
    const S3: f64 = 1.0 / 1680.0;
    const S4: f64 = 1.0 / 1188.0;
    if n <= 15.0 {
        let twice = n + n;
        if twice.fract() == 0.0 {
            return HALVES[twice as usize];
        }
        return crate::pymath::lgamma(n + 1.0) - (n + 0.5) * n.ln() + n - 0.5 * (2.0 * PI).ln();
    }
    let nn = n * n;
    if n > 500.0 {
        return (S0 - S1 / nn) / n;
    }
    if n > 80.0 {
        return (S0 - (S1 - S2 / nn) / nn) / n;
    }
    if n > 35.0 {
        return (S0 - (S1 - (S2 - S3 / nn) / nn) / nn) / n;
    }
    (S0 - (S1 - (S2 - (S3 - S4 / nn) / nn) / nn) / nn) / n
}

/// x ln(x/m) + m − x, the deviance term of Loader's binomial density, by its series where x is
/// close to m and the closed form would cancel.
pub(crate) fn deviance(x: f64, m: f64) -> f64 {
    if (x - m).abs() < 0.1 * (x + m) {
        let mut v = (x - m) / (x + m);
        let mut s = (x - m) * v;
        if s.abs() < f64::MIN_POSITIVE {
            return s;
        }
        let mut ej = 2.0 * x * v;
        v *= v;
        for j in 1..1000 {
            ej *= v;
            let next = s + ej / f64::from(2 * j + 1);
            if next == s {
                return next;
            }
            s = next;
        }
    }
    x * (x / m).ln() + m - x
}

/// ln(1 − k/n) for whole 0 < k < n: from ln_1p where k/n is small, and from the exact n − k where
/// k is near n, since −k/n rounded would lose the digits of 1 − k/n (10⁻⁷ of it at n = 10⁹).
fn ln_rest(k: f64, n: f64) -> f64 {
    if k < 0.5 * n { (-k / n).ln_1p() } else { ((n - k) / n).ln() }
}

/// P(X = k) for a binomial X with n trials and event probability p, for whole 0 <= k <= n:
/// SciPy's `binom.pmf` (Boost's density) to about 15 digits however large n is, by Loader's
/// saddle-point method ("Fast and accurate computation of binomial probabilities", 2000, as R's
/// dbinom), where a sum of ln Γ terms near n ln n would cancel away digits.
pub fn binomial_pmf(k: f64, n: f64, p: f64) -> f64 {
    let q = 1.0 - p;
    if p == 0.0 {
        return if k == 0.0 { 1.0 } else { 0.0 };
    }
    if q == 0.0 {
        return if k == n { 1.0 } else { 0.0 };
    }
    if k < 0.0 || k > n {
        return 0.0;
    }
    if k == 0.0 {
        if n == 0.0 {
            return 1.0;
        }
        let lc = if p < 0.1 { -deviance(n, n * q) - n * p } else { n * q.ln() };
        return lc.exp();
    }
    if k == n {
        let lc = if q < 0.1 { -deviance(n, n * p) - n * q } else { n * p.ln() };
        return lc.exp();
    }
    let lc = stirling_error(n) - stirling_error(k) - stirling_error(n - k) - deviance(k, n * p) - deviance(n - k, n * q);
    let lf = (2.0 * PI).ln() + k.ln() + ln_rest(k, n);
    (lc - 0.5 * lf).exp()
}

/// x ln(x/m) + m − x for x ≥ 0 and m > 0 (m at x = 0), by its series where x is close to m: half
/// the deviance of a count x against its mean m.
pub fn deviance_term(x: f64, m: f64) -> f64 {
    if x == 0.0 { m } else { deviance(x, m) }
}

/// ln P(X = k) for a binomial X with n trials and event probability p (q = 1 − p, given apart so
/// that a p near 1 keeps its complement's digits), for whole 0 <= k <= n: the logarithm of
/// `binomial_pmf` by the same saddle-point terms, which keeps its digits where the probability
/// itself underflows.
pub fn binomial_log_pmf(k: f64, n: f64, p: f64, q: f64) -> f64 {
    if k < 0.0 || k > n {
        return f64::NEG_INFINITY;
    }
    if k == 0.0 {
        return if q == 0.0 {
            f64::NEG_INFINITY
        } else if p < 0.1 {
            -deviance(n, n * q) - n * p
        } else {
            n * q.ln()
        };
    }
    if k == n {
        return if p == 0.0 {
            f64::NEG_INFINITY
        } else if q < 0.1 {
            -deviance(n, n * p) - n * q
        } else {
            n * p.ln()
        };
    }
    if p == 0.0 || q == 0.0 {
        return f64::NEG_INFINITY;
    }
    let lc = stirling_error(n) - stirling_error(k) - stirling_error(n - k) - deviance(k, n * p) - deviance(n - k, n * q);
    let lf = (2.0 * PI).ln() + k.ln() + ln_rest(k, n);
    lc - 0.5 * lf
}

/// ln P(X = k) for a Poisson X with mean m > 0 and whole k >= 0: the logarithm of `poisson_pmf`.
pub fn poisson_log_pmf(k: f64, m: f64) -> f64 {
    if k == 0.0 {
        return -m;
    }
    -stirling_error(k) - deviance(k, m) - 0.5 * (2.0 * PI * k).ln()
}

/// n·a/b for whole n, a and b below 2⁵³, as a double and the part of the quotient it leaves out.
fn product_ratio(n: f64, a: f64, b: f64) -> (f64, f64) {
    let product = n * a;
    let product_low = n.mul_add(a, -product);
    let high = product / b;
    let remainder = (-high).mul_add(b, product);
    (high, (remainder + product_low) / b)
}

/// The deviance x ln(x/m) + m − x at m = high + low, low far smaller than high: its value at high
/// and the first term of its change, (1 − x/m)·low.
fn deviance_at(x: f64, (high, low): (f64, f64)) -> f64 {
    deviance(x, high) + low * (1.0 - x / high)
}

/// P(X = k) for the hypergeometric X of Fisher's exact test: the first of two samples of n1 and n2
/// holding k of the events' whole count, for whole k, n1, n2 and events below 2⁵³. By Loader's
/// saddle-point method as the binomial probabilities' ratio C(n1, k)·C(n2, e − k)/C(n1 + n2, e),
/// whose terms are the binomials' at p = e/(n1 + n2) with their means n·p taken to twice a double's
/// digits: rounded, they part the three binomials by up to 1e-11 at counts near 10¹⁰, where the
/// ratio of the rounded binomial probabilities (SciPy's and R's way) loses those digits.
pub fn hypergeometric_pmf(k: f64, n1: f64, n2: f64, events: f64) -> f64 {
    let total = n1 + n2;
    let (a, b, c, d) = (k, n1 - k, events - k, n2 - events + k);
    if a < 0.0 || b < 0.0 || c < 0.0 || d < 0.0 {
        return 0.0;
    }
    if a == 0.0 || b == 0.0 || c == 0.0 || d == 0.0 {
        let p = events / total;
        return binomial_pmf(k, n1, p) * binomial_pmf(events - k, n2, p) / binomial_pmf(events, total, p);
    }
    let rest = total - events;
    let lc = stirling_error(n1)
        - stirling_error(a)
        - stirling_error(b)
        - deviance_at(a, product_ratio(n1, events, total))
        - deviance_at(b, product_ratio(n1, rest, total))
        + stirling_error(n2)
        - stirling_error(c)
        - stirling_error(d)
        - deviance_at(c, product_ratio(n2, events, total))
        - deviance_at(d, product_ratio(n2, rest, total))
        - stirling_error(total)
        + stirling_error(events)
        + stirling_error(rest);
    let lf = (2.0 * PI).ln() + a.ln() + ln_rest(a, n1) + c.ln() + ln_rest(c, n2) - events.ln() - ln_rest(events, total);
    (lc - 0.5 * lf).exp()
}

/// P(X = k) for a Poisson X with mean m > 0 and whole k >= 0: SciPy's `poisson.pmf` to about 15
/// digits for any mean, by Loader's saddle-point method (R's `dpois_raw`), where k ln m − m −
/// ln k! would cancel digits away.
pub fn poisson_pmf(k: f64, m: f64) -> f64 {
    if k < 0.0 || k.is_nan() || m.is_nan() {
        return 0.0;
    }
    if m == 0.0 {
        return if k == 0.0 { 1.0 } else { 0.0 };
    }
    if k == 0.0 {
        return (-m).exp();
    }
    (-stirling_error(k) - deviance(k, m)).exp() / (2.0 * PI * k).sqrt()
}

/// ln Γ(a + ½) − ln Γ(a), SciPy's `log(poch(a, ½))` in `stats.t.pdf`. From a = 10 up, its asymptotic series (the Bernoulli polynomials'
/// B_k(½) − B_k(0)), within 1.1e-15 of it there and closer beyond, where the difference of the two
/// log-gammas, each near a ln a, would lose digits to cancellation (8e-12 at a = 5,000).
pub fn ln_gamma_half_ratio(a: f64) -> f64 {
    if a < 10.0 {
        return log_gamma(a + 0.5) - log_gamma(a);
    }
    let w = 1.0 / (a * a);
    let series =
        (-1.0 / 8.0 + w * (1.0 / 192.0 + w * (-1.0 / 640.0 + w * (17.0 / 14336.0 + w * (-31.0 / 18432.0 + w * (691.0 / 180224.0)))))) / a;
    0.5 * a.ln() + series
}

/// Evaluates a continued fraction 1/(1 + d1/(1 + d2/(1 + …))) from its tail back, over 32 levels,
/// then 64, and so on until two depths agree. `level(k, f, g)` gives f_k and f_k − 1 from
/// f_(k+1) = f and f_(k+1) − 1 = g, each kept so that neither is found from the other by a
/// cancelling subtraction.
fn backward_fraction(level: impl Fn(u32, f64, f64) -> (f64, f64)) -> f64 {
    let mut previous = f64::NAN;
    let mut depth = 32;
    while depth <= 1 << 16 {
        let (mut f, mut g) = (1.0, 0.0);
        for k in (1..=depth).rev() {
            (f, g) = level(k, f, g);
        }
        let value = 1.0 / f;
        if (value - previous).abs() <= f64::EPSILON * value.abs() {
            return value;
        }
        previous = value;
        depth *= 2;
    }
    previous
}

/// The continued fraction of I_x(a, b) (`beta_fraction`'s) at x = 1/(1 + u), written in u. Its odd
/// levels are 1 − c·x/f with c·x close to 1 for x near 1, where x itself, rounded, would lose 1e-12;
/// in u each is ((1 − c) + u + (f − 1)(1 + u))/((1 + u) f), with 1 − c a ratio of exact
/// polynomials, and nothing cancels.
fn beta_fraction_in_u(a: f64, b: f64, u: f64) -> f64 {
    backward_fraction(|k, f, g| {
        let m = f64::from(k / 2);
        if k % 2 == 0 {
            let g = m * (b - m) / ((1.0 + u) * (a + 2.0 * m - 1.0) * (a + 2.0 * m)) / f;
            (1.0 + g, g)
        } else {
            let one_minus_c = (a * (2.0 * m + 1.0 - b) + m * (3.0 * m + 2.0 - b)) / ((a + 2.0 * m) * (a + 2.0 * m + 1.0));
            let f = (one_minus_c + u + g * (1.0 + u)) / ((1.0 + u) * f);
            (f, f - 1.0)
        }
    })
}

/// The continued fraction of I_y(a, b) as it is, from its tail back.
fn beta_fraction_in_y(a: f64, b: f64, y: f64) -> f64 {
    backward_fraction(|k, f, _| {
        let m = f64::from(k / 2);
        let d = if k % 2 == 0 {
            m * (b - m) * y / ((a + 2.0 * m - 1.0) * (a + 2.0 * m))
        } else {
            -(a + m) * (a + b + m) * y / ((a + 2.0 * m) * (a + 2.0 * m + 1.0))
        };
        (1.0 + d / f, d / f)
    })
}

/// P(T > t) and P(0 < T < t) for Student's t with ν degrees of freedom and t >= 0: ½ I_x(ν/2, ½)
/// and ½ I_y(½, ν/2), with x = ν/(ν + t²) and y = 1 − x, the smaller of the pair from its continued
/// fraction and the other as its complement: the tail for t >= 1, in u = t²/ν, and the centre
/// below, where y's fraction has nothing to cancel. Their prefactor x^(ν/2) y^½ / B(ν/2, ½) comes
/// from ln(1 + u) and ln Γ(a + ½) − ln Γ(a), whose sum stays small however large ν is. Both hold to
/// a few units in the last place against mpmath, out to a million degrees of freedom.
fn t_tails(t: f64, nu: f64) -> (f64, f64) {
    let a = nu / 2.0;
    let u = t * t / nu;
    if u.is_infinite() {
        // t²/ν past the largest double: x = ν/(ν + t²) is below 1e-308, so y = 1, the fraction is 1
        // to the last place, and ln(1 + u) is 2 ln t − ln ν.
        let front = (-a * (2.0 * t.ln() - nu.ln()) - 0.5 * PI.ln() + ln_gamma_half_ratio(a)).exp();
        let lower = front / a;
        return (0.5 * lower, 0.5 * (1.0 - lower));
    }
    let y = u / (1.0 + u);
    let front = (-a * u.ln_1p() + 0.5 * y.ln() - 0.5 * PI.ln() + ln_gamma_half_ratio(a)).exp();
    let (lower, complement) = if t >= 1.0 {
        let lower = front * beta_fraction_in_u(a, 0.5, u) / a;
        (lower, 1.0 - lower)
    } else {
        let complement = front * beta_fraction_in_y(0.5, a, y) / 0.5;
        (1.0 - complement, complement)
    };
    (0.5 * lower, 0.5 * complement)
}

/// P(T > t) for Student's t with ν degrees of freedom and t >= 0 (`stats.t.sf`).
pub fn t_upper_tail(t: f64, nu: f64) -> f64 {
    t_tails(t, nu).0
}

/// `stats.t.ppf(p, ν)` (SciPy's stdtrit, from Boost): Newton steps on `t_upper_tail` from a close
/// start, v1's inverse below 1,000 degrees of freedom and Fisher's expansion about the normal
/// quantile above (Abramowitz and Stegun 26.7.5). v1's own inverse parts from SciPy's by 1.4e-12 at
/// 1,000 degrees of freedom and 2.3e-11 at 9,999, from the cancellation in its prefactor.
pub fn t_quantile(p: f64, nu: f64) -> f64 {
    if !(p > 0.0 && p < 1.0) || nu.is_nan() || nu <= 0.0 {
        return f64::NAN;
    }
    if p == 0.5 {
        return 0.0;
    }
    // Upper tail q = 1 − p, exact for p >= ½; the quantile is odd about ½.
    let (q, sign) = if p > 0.5 { (1.0 - p, 1.0) } else { (p, -1.0) };
    // Below half a unit in the last place of 1, 1 − q rounds to 1, so the start comes from the
    // tail itself (a level of 1e-20 gave no quantile, and power 1 downstream).
    let tiny = 1.0 - q == 1.0;
    let mut t = if nu < 1000.0 {
        if tiny { t_inv(q, nu).map(|t| -t).unwrap_or(f64::NAN) } else { t_inv(1.0 - q, nu).unwrap_or(f64::NAN) }
    } else {
        let z = if tiny { -normal_inv_cdf(q) } else { normal_inv_cdf(1.0 - q) };
        let z2 = z * z;
        let g1 = (z2 + 1.0) * z / 4.0;
        let g2 = ((5.0 * z2 + 16.0) * z2 + 3.0) * z / 96.0;
        let g3 = (((3.0 * z2 + 19.0) * z2 + 17.0) * z2 - 15.0) * z / 384.0;
        let g4 = ((((79.0 * z2 + 776.0) * z2 + 1482.0) * z2 - 1920.0) * z2 - 945.0) * z / 92160.0;
        z + (g1 + (g2 + (g3 + g4 / nu) / nu) / nu) / nu
    };
    for _ in 0..8 {
        // P(T > t) − q, near the centre as (½ − q) − P(0 < T < t), where ½ − q is exact.
        let (upper, central) = t_tails(t, nu);
        let residual = if q < 0.25 { upper - q } else { (0.5 - q) - central };
        let step = residual / t_pdf(t, nu).unwrap_or(f64::NAN);
        if !step.is_finite() {
            break;
        }
        t += step;
        if step.abs() <= 2.0 * f64::EPSILON * t.abs() {
            break;
        }
    }
    if t.is_nan() || t.abs() >= 1e150 {
        // Past 1e150 the tail's t² overflows and the steps stop short (at 1.34e154 for a tail of
        // 1e-300 with one degree of freedom); there P(T > t) = K·t^(−ν)/ν to 1 part in t², K the
        // density's constant Γ((ν + 1)/2)·ν^((ν + 1)/2)/(√(νπ)·Γ(ν/2)).
        let ln_k = log_gamma((nu + 1.0) / 2.0) - log_gamma(nu / 2.0) + 0.5 * nu * nu.ln() - 0.5 * PI.ln();
        t = ((ln_k - nu.ln() - q.ln()) / nu).exp();
    }
    sign * t
}
