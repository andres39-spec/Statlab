//! The distribution of the range of k independent standard normal values, and of that range over
//! an independent estimate of σ with ν degrees of freedom: the studentized range behind Tukey's,
//! Games-Howell's and the equal-variances multiple comparisons. P(Q ≤ q) is
//!
//! ∫₀^∞ f_ν(s) W_k(q·s) ds,  W_k(w) = k ∫ φ(z) [Φ(z + w) − Φ(z)]^(k−1) dz,
//!
//! where W_k is the normal range's distribution (the smallest value at z, the others in
//! [z, z + w]) and f_ν the density of s = √(χ²_ν/ν). The upper tail, which p-values need to many
//! digits when they are tiny, is integrated on its own: since k ∫ φ(z) Φ̄(z)^(k−1) dz = 1,
//!
//! 1 − W_k(w) = k ∫ φ(z) Φ̄(z)^(k−1) [1 − (1 − r)^(k−1)] dz,  r = Φ̄(z + w)/Φ̄(z),
//!
//! with Φ̄ the normal's upper tail, each factor from logarithms, so nothing cancels. Every integrand
//! here is log-concave (in z, and in u = ln s for the outer one), so each integral finds its
//! integrand's peak, the points on either side where it has fallen by e^−46 (about 1e-20), and sums
//! 12-point Gauss-Legendre rules on panels about as wide as the peak, in logarithms, so a tail of
//! 1e-400 keeps its digits too. With k = 2 the range is |T|·√2 for Student's T, and the t
//! distribution gives it exactly. Checked against mpmath at 20 digits
//! (`scripts/references/anovaTests.py`), within about 1e-15 of the value; R's `ptukey` keeps
//! about 8 digits and SciPy's `studentized_range` about 1e-14 of the distribution function.

use crate::pymath::normal_inv_cdf;
use crate::quadrature::leggauss;
use crate::roots::brentq;
use crate::scipy::{log_ndtr, ndtr, stirling_error, t_quantile, t_upper_tail};

/// How far below its peak an integrand is dropped: e^−46 is about 1e-20.
const DROP: f64 = 46.0;
/// How many panels the narrower side of a peak gets.
const PANELS: f64 = 3.6;
/// ln √(2π).
const LN_SQRT_2PI: f64 = 0.918_938_533_204_672_741_780_329_736_406;

/// The Gauss-Legendre rule the panels use.
pub(crate) struct Rule {
    nodes: Vec<f64>,
    weights: Vec<f64>,
}

impl Rule {
    pub(crate) fn new() -> Rule {
        let (nodes, weights) = leggauss(12);
        Rule { nodes, weights }
    }
}

/// ln ∫ e^g over [lo, hi] for a log-concave g that is finite there: the peak by golden-section
/// search, the points either side where g is `DROP` below it by bisection, and panels as wide as
/// the narrower side over 9.6 (a normal's σ, were g a parabola), summed as a log-sum-exp.
pub(crate) fn log_integral(g: &mut impl FnMut(f64) -> f64, lo: f64, hi: f64, rule: &Rule) -> f64 {
    const PHI: f64 = 0.618_033_988_749_894_9;
    let (mut a, mut b) = (lo, hi);
    let mut c = b - PHI * (b - a);
    let mut d = a + PHI * (b - a);
    let (mut gc, mut gd) = (g(c), g(d));
    let tolerance = (hi - lo) * 1e-5;
    while b - a > tolerance {
        if gc >= gd {
            (b, d, gd) = (d, c, gc);
            c = b - PHI * (b - a);
            gc = g(c);
        } else {
            (a, c, gc) = (c, d, gd);
            d = a + PHI * (b - a);
            gd = g(d);
        }
    }
    let (mode, top) = if gc >= gd { (c, gc) } else { (d, gd) };
    if !top.is_finite() {
        return top;
    }
    let floor = top - DROP;
    // The point between `inside` (above the floor) and `outside` where g crosses it.
    let mut edge = |mut inside: f64, mut outside: f64| {
        if g(outside) >= floor {
            return outside;
        }
        let close = (hi - lo) * 1e-5;
        while (outside - inside).abs() > close {
            let middle = 0.5 * (inside + outside);
            if g(middle) >= floor {
                inside = middle;
            } else {
                outside = middle;
            }
        }
        outside
    };
    let left = edge(mode, lo);
    let right = edge(mode, hi);
    let narrow = (mode - left).min(right - mode);
    let width = if narrow > 0.0 { narrow / PANELS } else { (right - left) / 20.0 };
    let panels = (((right - left) / width).ceil() as usize).clamp(4, 400);
    let step = (right - left) / panels as f64;
    let mut terms: Vec<(f64, f64)> = Vec::with_capacity(panels * rule.nodes.len());
    for panel in 0..panels {
        let center = left + (panel as f64 + 0.5) * step;
        for (node, weight) in rule.nodes.iter().zip(&rule.weights) {
            terms.push((g(center + 0.5 * step * node), weight * 0.5 * step));
        }
    }
    let peak = terms.iter().map(|term| term.0).fold(f64::NEG_INFINITY, f64::max);
    if !peak.is_finite() {
        return peak;
    }
    peak + crate::fsum(terms.iter().map(|(log, weight)| weight * (log - peak).exp())).ln()
}

/// ln(1 − e^x) for x < 0, without cancelling at either end.
fn log1m_exp(x: f64) -> f64 {
    if x > -std::f64::consts::LN_2 { (-x.exp_m1()).ln() } else { (-x.exp()).ln_1p() }
}

/// ln(Φ(z + w) − Φ(z)) for w > 0, from the tail where both are small.
fn log_between(z: f64, w: f64) -> f64 {
    if z >= 0.0 {
        let upper = log_ndtr(-z);
        upper + log1m_exp(log_ndtr(-z - w) - upper)
    } else if z + w <= 0.0 {
        let lower = log_ndtr(z + w);
        lower + log1m_exp(log_ndtr(z) - lower)
    } else {
        (-log_ndtr(-z - w).exp() - log_ndtr(z).exp()).ln_1p()
    }
}

/// The inner integrals' range of z: −40 to 40, and lower where the upper tail of a wide range has
/// its mass, around −w/2.
fn inner_range(w: f64) -> (f64, f64) {
    (-(w / 2.0 + 40.0).max(40.0), 40.0)
}

/// ln P(R ≤ w) for the range R of k standard normal values, w > 0.
fn log_normal_range_cdf(w: f64, k: f64, rule: &Rule) -> f64 {
    let mut g = |z: f64| -0.5 * z * z - LN_SQRT_2PI + (k - 1.0) * log_between(z, w);
    let (lo, hi) = inner_range(w);
    (k.ln() + log_integral(&mut g, lo, hi, rule)).min(0.0)
}

/// ln P(R > w) for the range R of k standard normal values, w > 0.
fn log_normal_range_sf(w: f64, k: f64, rule: &Rule) -> f64 {
    let mut g = |z: f64| {
        let upper = log_ndtr(-z);
        let log_r = log_ndtr(-z - w) - upper;
        // ln(1 − (1 − r)^(k−1)).
        let outside = if log_r < -30.0 {
            (k - 1.0).ln() + log_r + (-(k - 2.0) * log_r.exp() / 2.0).ln_1p()
        } else {
            log1m_exp((k - 1.0) * (-log_r.exp()).ln_1p())
        };
        -0.5 * z * z - LN_SQRT_2PI + (k - 1.0) * upper + outside
    };
    let (lo, hi) = inner_range(w);
    (k.ln() + log_integral(&mut g, lo, hi, rule)).min(0.0)
}

/// Whether the arguments of a range's distribution are ones it has.
fn valid(x: f64, k: f64, nu: f64) -> bool {
    !(x.is_nan() || k.is_nan() || nu.is_nan() || k < 2.0 || nu <= 0.0)
}

/// P(R ≤ w) for the range R of k standard normal values.
pub fn normal_range_cdf(w: f64, k: f64) -> f64 {
    studentized_range_cdf(w, k, f64::INFINITY)
}

/// P(R > w) for the range R of k standard normal values, to its last digits however small.
pub fn normal_range_sf(w: f64, k: f64) -> f64 {
    studentized_range_sf(w, k, f64::INFINITY)
}

/// ln(f_ν(s)·s) at s = e^u, the density of u = ln √(χ²_ν/ν), written so that nothing cancels for
/// large ν: with a = ν/2 and v = s² − 1, ln 2 + ½ ln a − ln √(2π) − δ(a) − a(v − ln(1 + v)), where δ
/// is the error of Stirling's series for ln Γ(a).
pub(crate) fn log_scale_density(u: f64, nu: f64) -> f64 {
    let a = nu / 2.0;
    let v = (2.0 * u).exp_m1();
    // v − ln(1 + v) is e^{2u} − 1 − 2u.
    std::f64::consts::LN_2 + 0.5 * a.ln() - LN_SQRT_2PI - stirling_error(a) - a * (v - 2.0 * u)
}

/// The u on the side of 0 that `sign` gives where a·(e^{2u} − 1 − 2u) reaches `height`.
pub(crate) fn scale_edge(a: f64, height: f64, sign: f64) -> f64 {
    let h = |u: f64| a * ((2.0 * u).exp_m1() - 2.0 * u) - height;
    let mut far = sign * 0.5;
    while h(far) < 0.0 {
        far *= 2.0;
        if far.abs() > 1e6 {
            return far;
        }
    }
    brentq(h, 0.0, far, 1e-12, 4.0 * f64::EPSILON, 200).map(|root| root.root).unwrap_or(far)
}

/// ln P(Q ≤ q) or ln P(Q > q) (`upper`) for the studentized range, q > 0 finite.
fn log_studentized(q: f64, k: f64, nu: f64, upper: bool) -> f64 {
    let rule = Rule::new();
    let inner = |w: f64| if upper { log_normal_range_sf(w, k, &rule) } else { log_normal_range_cdf(w, k, &rule) };
    if nu == f64::INFINITY {
        return inner(q);
    }
    // The outer integrand's peak is within the u where the scale's density alone is above its
    // own peak times the inner probability at s = 1, over e^50: outside them the product is below
    // its value at u = 0 by e^50 or more.
    let a = nu / 2.0;
    let at_one = inner(q).max(-745.0);
    let height = 50.0 - at_one;
    let (lo, hi) = (scale_edge(a, height, -1.0), scale_edge(a, height, 1.0));
    let mut g = |u: f64| log_scale_density(u, nu) + inner(q * u.exp());
    log_integral(&mut g, lo, hi, &rule).min(0.0)
}

/// P(T > t) for Student's t with ν degrees of freedom, the normal's at ν = ∞, t >= 0.
pub(crate) fn t_sf(t: f64, nu: f64) -> f64 {
    if nu == f64::INFINITY { ndtr(-t) } else { t_upper_tail(t, nu) }
}

/// The t with P(T > t) = `tail` for Student's t with ν degrees of freedom (the normal's at ν = ∞),
/// 0 < tail < ½, from the lower quantile, which keeps its digits for small tails.
pub(crate) fn t_isf(tail: f64, nu: f64) -> f64 {
    if nu == f64::INFINITY { -normal_inv_cdf(tail) } else { -t_quantile(tail, nu) }
}

/// P(Q ≤ q) for the studentized range of k means with ν degrees of freedom (ν = ∞ is the normal
/// range).
pub fn studentized_range_cdf(q: f64, k: f64, nu: f64) -> f64 {
    if !valid(q, k, nu) {
        return f64::NAN;
    }
    if q <= 0.0 {
        return 0.0;
    }
    if q == f64::INFINITY {
        return 1.0;
    }
    if k == 2.0 {
        return 1.0 - 2.0 * t_sf(q / std::f64::consts::SQRT_2, nu);
    }
    log_studentized(q, k, nu, false).exp()
}

/// P(Q > q) for the studentized range of k means with ν degrees of freedom, to its last digits
/// however small (Tukey's adjusted p-values).
pub fn studentized_range_sf(q: f64, k: f64, nu: f64) -> f64 {
    if !valid(q, k, nu) {
        return f64::NAN;
    }
    if q <= 0.0 {
        return 1.0;
    }
    if q == f64::INFINITY {
        return 0.0;
    }
    if k == 2.0 {
        return 2.0 * t_sf(q / std::f64::consts::SQRT_2, nu);
    }
    log_studentized(q, k, nu, true).exp()
}

/// The q with P(Q > q) = `upper` for the studentized range of k means with ν degrees of freedom:
/// Tukey's critical value at a family error rate `upper`. Found by Brent's method on the logarithm
/// of the upper tail, so it keeps its digits for small rates, between the critical values of one
/// pair alone, √2·t(upper/2), and of Bonferroni's bound over the k(k − 1)/2 pairs,
/// √2·t(upper/(k(k − 1))), which hold it; with k = 2 the first is exact.
pub fn studentized_range_isf(upper: f64, k: f64, nu: f64) -> f64 {
    if !(upper > 0.0 && upper < 1.0) || !valid(0.0, k, nu) {
        return f64::NAN;
    }
    let root2 = std::f64::consts::SQRT_2;
    if k == 2.0 {
        // P(|T| > t) = upper.
        return root2 * t_isf(upper / 2.0, nu);
    }
    let target = upper.ln();
    let gap = |q: f64| log_studentized(q, k, nu, true) - target;
    let (one, all) = (root2 * t_isf(upper / 2.0, nu), root2 * t_isf(upper / (k * (k - 1.0)), nu));
    if one.is_finite() && all.is_finite() && one > 0.0 {
        let (low, high) = (one * (1.0 - 1e-9), all * (1.0 + 1e-9));
        if gap(low) >= 0.0 && gap(high) <= 0.0 {
            return brentq(gap, low, high, 1e-300, 4.0 * f64::EPSILON, 200).map(|root| root.root).unwrap_or(f64::NAN);
        }
    }
    let mut high = 4.0;
    while gap(high) > 0.0 {
        high *= 2.0;
        if high > 1e12 {
            return f64::NAN;
        }
    }
    let mut low = high / 2.0;
    while gap(low) < 0.0 {
        low /= 2.0;
        if low < 1e-300 {
            return f64::NAN;
        }
    }
    brentq(gap, low, high, 1e-300, 4.0 * f64::EPSILON, 200).map(|root| root.root).unwrap_or(f64::NAN)
}
