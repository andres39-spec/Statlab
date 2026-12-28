//! The critical values of the analysis of means (ANOM). With k levels of n values each, the
//! deviations ȳᵢ − ȳ of the level means from the grand mean have variance σ²(k − 1)/(kn) and
//! correlation −1/(k − 1), and the decision limits are ȳ ± h·S·√((k − 1)/(kn)) for the pooled S on ν
//! degrees of freedom, h the upper α point of
//!
//! M = max |ȳᵢ − ȳ| / (S √((k − 1)/(kn))),
//!
//! a multivariate t with that correlation (Nelson, "Exact Critical Values for Use with the Analysis
//! of Means", Journal of Quality Technology 15, 1983, which tabulates it to three digits). With
//! s = S/σ,
//!
//! P(M > h) = ∫₀^∞ f_ν(s) Q_k(h·s·√((k − 1)/k)) ds,
//!
//! Q_k(e) the chance that some coordinate of u, the projection of k independent standard normal
//! values onto the plane Σuᵢ = 0, is beyond ±e. A Fourier integral of the delta function gives the
//! plane's density, and
//!
//! Q_k(e) = √(2k/π) ∫₀^∞ [G(τ)^k − ĝ(τ)^k] dτ,  G(τ) = e^(−τ²/2),  ĝ(τ) = ∫₋ₑ^ₑ φ(u) cos(τu) du,
//!
//! since √(2k/π) ∫₀^∞ G^k dτ = 1. With ĝ = G + O, O(τ) = −2 ∫ₑ^∞ φ(u) cos(τu) du, the difference
//! G^k − (G + O)^k is taken as −G^k·expm1(k·ln(1 + O/G)) where O is small beside G, so Q keeps its
//! digits however small. ĝ jumps at ±e, so ĝ^k falls off only as τ^(−k), oscillating with
//! harmonics e^(i(2m−k)eτ): from τ = 10 on, O is −2φ(e)·Re[e^(ieτ) R(e − iτ)] with R(z) = Φ̄(z)/φ(z)
//! by its asymptotic series, accurate there to e^(−50) of itself, and each harmonic, then a rational
//! function times an exponential, is integrated along a vertical ray from 10, where it decays
//! exponentially (the one that does not oscillate, for even k, in 1/τ). The head, from 0 to 10, is
//! integrated by adaptive Gauss-Kronrod quadrature.
//!
//! For the critical value, ln Q_k(e) + e²/(2w²) (w² = (k − 1)/k, each coordinate's variance), a
//! smooth function of e, is fitted by a Chebyshev series up to where Q_k has fallen to α·e^(−50),
//! and Brent's method finds where the outer integral, from range.rs, gives α. With k = 2, M is
//! |T| for Student's T, exactly. Checked against mpmath at 20 digits, which works the same integral
//! out with complex erfc, and against the plane's integral itself for k = 3
//! (`scripts/references/anomTests.py`).

use crate::quadrature::leggauss;
use crate::range::{Rule, log_integral, log_scale_density, scale_edge, t_isf, t_sf};
use crate::roots::brentq;

/// Where the head integral ends and the asymptotic series takes over.
const SPLIT: f64 = 10.0;
/// √(2π).
#[allow(clippy::excessive_precision, reason = "the published digits")]
const SQRT_2PI: f64 = 2.506_628_274_631_000_502_415_765_284_811;

/// Gauss-Kronrod 15-point nodes on [−1, 1] (the positive half), with the Kronrod weights and the
/// 7-point Gauss weights of every other node.
#[allow(clippy::excessive_precision, reason = "QUADPACK's digits")]
const KRONROD_NODES: [f64; 8] = [
    0.991_455_371_120_812_639_206_854_697_526_329,
    0.949_107_912_342_758_524_526_189_684_047_851,
    0.864_864_423_359_769_072_789_712_788_640_926,
    0.741_531_185_599_394_439_863_864_773_280_788,
    0.586_087_235_467_691_130_294_144_845_693_013,
    0.405_845_151_377_397_166_906_606_412_076_961,
    0.207_784_955_007_898_467_600_689_403_773_245,
    0.0,
];
#[allow(clippy::excessive_precision, reason = "QUADPACK's digits")]
const KRONROD_WEIGHTS: [f64; 8] = [
    0.022_935_322_010_529_224_963_732_008_058_970,
    0.063_092_092_629_978_553_290_700_663_189_204,
    0.104_790_010_322_250_183_839_876_322_541_518,
    0.140_653_259_715_525_918_745_189_590_510_238,
    0.169_004_726_639_267_902_826_583_426_598_550,
    0.190_350_578_064_785_409_913_256_402_421_014,
    0.204_432_940_075_298_892_414_161_999_234_649,
    0.209_482_141_084_727_828_012_999_174_891_714,
];
#[allow(clippy::excessive_precision, reason = "QUADPACK's digits")]
const GAUSS_WEIGHTS: [f64; 4] = [
    0.129_484_966_168_869_693_270_611_432_679_082,
    0.279_705_391_489_276_667_901_467_771_423_780,
    0.381_830_050_505_118_944_950_369_775_488_975,
    0.417_959_183_673_469_387_755_102_040_816_327,
];

/// A complex number, for the asymptotic tail.
#[derive(Clone, Copy, Debug)]
struct Complex {
    re: f64,
    im: f64,
}

impl Complex {
    fn new(re: f64, im: f64) -> Complex {
        Complex { re, im }
    }
    fn mul(self, other: Complex) -> Complex {
        Complex::new(self.re * other.re - self.im * other.im, self.re * other.im + self.im * other.re)
    }
    fn scale(self, by: f64) -> Complex {
        Complex::new(self.re * by, self.im * by)
    }
    fn add(self, other: Complex) -> Complex {
        Complex::new(self.re + other.re, self.im + other.im)
    }
    fn recip(self) -> Complex {
        // Smith's division, which does not overflow for large parts.
        if self.re.abs() >= self.im.abs() {
            let r = self.im / self.re;
            let d = self.re + self.im * r;
            Complex::new(1.0 / d, -r / d)
        } else {
            let r = self.re / self.im;
            let d = self.re * r + self.im;
            Complex::new(r / d, -1.0 / d)
        }
    }
    fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    fn powi(self, n: usize) -> Complex {
        let (mut result, mut base, mut n) = (Complex::new(1.0, 0.0), self, n);
        while n > 0 {
            if n & 1 == 1 {
                result = result.mul(base);
            }
            base = base.mul(base);
            n >>= 1;
        }
        result
    }
}

/// R(z) = Φ̄(z)/φ(z) by its asymptotic series Σ (−1)^j (2j − 1)!!/z^(2j+1), summed to its smallest
/// term; for |z| ≥ 10 that is within e^(−50) of R(z) along the line Re z > 0 the tail uses, and the
/// rays' integrands are this rational function wherever they go.
fn mills_series(z: Complex) -> Complex {
    let inverse = z.recip();
    let inverse2 = inverse.mul(inverse);
    let mut term = inverse;
    let mut total = term;
    for j in 1..200 {
        let next = term.mul(inverse2).scale(-(2 * j - 1) as f64);
        if next.abs() >= term.abs() || next.abs() < 1e-19 * total.abs() {
            break;
        }
        term = next;
        total = total.add(term);
    }
    total
}

/// One Gauss-Kronrod 15-point estimate of ∫ f over [a, b] and its error, |K15 − G7| scaled as
/// QUADPACK's QK15 scales it, (200·|K15 − G7|/I)^1.5·I with I the integral of |f − mean|, since
/// K15 is far closer than G7 for a smooth f.
pub(crate) fn kronrod(f: &mut impl FnMut(f64) -> f64, a: f64, b: f64) -> (f64, f64) {
    let center = 0.5 * (a + b);
    let half = 0.5 * (b - a);
    let mut values = [0.0; 15];
    values[7] = f(center);
    for j in 0..7 {
        let x = half * KRONROD_NODES[j];
        values[j] = f(center - x);
        values[14 - j] = f(center + x);
    }
    let weight = |i: usize| KRONROD_WEIGHTS[if i <= 7 { i } else { 14 - i }];
    let kronrod: f64 = (0..15).map(|i| weight(i) * values[i]).sum();
    let mut gauss = values[7] * GAUSS_WEIGHTS[3];
    for j in (1..7).step_by(2) {
        gauss += GAUSS_WEIGHTS[j / 2] * (values[j] + values[14 - j]);
    }
    let mean = 0.5 * kronrod;
    let spread: f64 = (0..15).map(|i| weight(i) * (values[i] - mean).abs()).sum::<f64>() * half;
    let mut error = ((kronrod - gauss) * half).abs();
    if spread > 0.0 && error > 0.0 {
        error = spread * (200.0 * error / spread).powf(1.5).min(1.0);
    }
    (kronrod * half, error)
}

/// ∫ f over [a, b], split first into `pieces`, then bisecting the piece with the largest error
/// until the errors add to `relative` of the total (or 4,000 pieces).
pub(crate) fn adaptive(f: &mut impl FnMut(f64) -> f64, a: f64, b: f64, pieces: usize, relative: f64) -> f64 {
    let step = (b - a) / pieces as f64;
    let mut parts: Vec<(f64, f64, f64, f64)> = (0..pieces)
        .map(|j| {
            let (lo, hi) = (a + j as f64 * step, if j + 1 == pieces { b } else { a + (j + 1) as f64 * step });
            let (value, error) = kronrod(f, lo, hi);
            (lo, hi, value, error)
        })
        .collect();
    loop {
        let total = crate::fsum(parts.iter().map(|part| part.2));
        let error: f64 = parts.iter().map(|part| part.3).sum();
        if error <= relative * total.abs() || error < 1e-300 || parts.len() >= 4000 {
            return total;
        }
        let worst = (0..parts.len()).max_by(|&i, &j| parts[i].3.total_cmp(&parts[j].3)).unwrap_or(0);
        let (lo, hi, _, _) = parts.swap_remove(worst);
        let middle = 0.5 * (lo + hi);
        let (left, left_error) = kronrod(f, lo, middle);
        let (right, right_error) = kronrod(f, middle, hi);
        parts.push((lo, middle, left, left_error));
        parts.push((middle, hi, right, right_error));
    }
}

/// O(τ) = −2 ∫ₑ^∞ φ(u) cos(τu) du for τ ≤ 10, by Gauss-Legendre rules on panels of
/// [e, e + t_max], where φ(e + t)/φ(e) ≤ e^(−e·t − t²/2) has fallen below 1e-20.
struct Outside {
    points: Vec<f64>,
    weights: Vec<f64>,
}

impl Outside {
    fn new(e: f64) -> Outside {
        let (nodes, weights) = leggauss(24);
        // e·t + t²/2 = 46.
        let t_max = (e * e + 92.0).sqrt() - e;
        let width = 1.0 / (e / 4.0).max(1.0);
        let panels = (t_max / width).ceil().max(1.0) as usize;
        let step = t_max / panels as f64;
        let mut outside = Outside { points: Vec::new(), weights: Vec::new() };
        for panel in 0..panels {
            let center = (panel as f64 + 0.5) * step;
            for (node, weight) in nodes.iter().zip(&weights) {
                let t = center + 0.5 * step * node;
                let u = e + t;
                outside.points.push(u);
                outside.weights.push(-2.0 * weight * 0.5 * step * (-0.5 * u * u).exp() / SQRT_2PI);
            }
        }
        outside
    }

    fn at(&self, tau: f64) -> f64 {
        crate::fsum(self.points.iter().zip(&self.weights).map(|(u, weight)| weight * (tau * u).cos()))
    }
}

/// ∫ over τ ≥ 10 of ĝ(τ)^k, where ĝ = −φ(e)·2Re[e^(ieτ) R(e − iτ)] = A + Ā: by the binomial
/// theorem, the harmonics C(k, m)·A^m·Ā^(k−m), each with its conjugate, along rays.
fn tail(e: f64, k: usize) -> f64 {
    let phi = (-0.5 * e * e).exp() / SQRT_2PI;
    let (nodes, weights) = leggauss(16);
    let rule = |f: &mut dyn FnMut(f64) -> Complex, a: f64, b: f64| -> Complex {
        let (center, half) = (0.5 * (a + b), 0.5 * (b - a));
        nodes.iter().zip(&weights).fold(Complex::new(0.0, 0.0), |sum, (x, w)| sum.add(f(center + half * x).scale(w * half)))
    };
    let lead = (-phi).powi(k as i32);
    let mut binomial = 1.0;
    let mut binomials = vec![1.0; k + 1];
    for (m, slot) in binomials.iter_mut().enumerate().skip(1) {
        binomial *= (k + 1 - m) as f64 / m as f64;
        *slot = binomial;
    }
    let mut total = 0.0;
    for (m, binomial) in binomials.iter().enumerate().skip(k / 2 + 1) {
        let omega = (2 * m - k) as f64 * e;
        // e^(iω(10 + iσ))·R(e + σ − 10i)^m·R(e − σ + 10i)^(k−m)·i dσ.
        let mut f = |sigma: f64| -> Complex {
            let phase = Complex::new((omega * SPLIT).cos(), (omega * SPLIT).sin()).scale((-omega * sigma).exp());
            let up = mills_series(Complex::new(e + sigma, -SPLIT)).powi(m);
            let down = mills_series(Complex::new(e - sigma, SPLIT)).powi(k - m);
            let value = phase.mul(up).mul(down);
            Complex::new(-value.im, value.re)
        };
        // The rational part changes on the scale of |z| ≥ 10, the exponential on 1/ω.
        let (mut sum, mut a, mut width) = (Complex::new(0.0, 0.0), 0.0, (1.0 / omega).min(2.0));
        loop {
            let part = rule(&mut f, a, a + width);
            sum = sum.add(part);
            a += width;
            width *= 1.5;
            if part.abs() <= 1e-20 * sum.abs() && a > 4.0 / omega || a > 1e8 {
                break;
            }
        }
        total += 2.0 * binomial * lead * sum.re;
    }
    if k.is_multiple_of(2) {
        // ∫ from 10 to ∞ of |R(e − iτ)|^k, with τ = 10/x.
        let mut f = |x: f64| -> Complex {
            let r = mills_series(Complex::new(e, -SPLIT / x)).abs();
            Complex::new(SPLIT / (x * x) * r.powi(k as i32), 0.0)
        };
        let part = (0..8).fold(Complex::new(0.0, 0.0), |sum, j| sum.add(rule(&mut f, j as f64 / 8.0, (j + 1) as f64 / 8.0)));
        total += binomials[k / 2] * lead * part.re;
    }
    total
}

/// (1 + x)^k − 1 − kx for |x| ≤ 1/4, without cancelling when x is small.
fn beyond_linear(x: f64, k: f64) -> f64 {
    // y = k·ln(1 + x); (1 + x)^k − 1 − kx = (e^y − 1 − y) + k·(ln(1 + x) − x).
    let mut log_gap = 0.0;
    let mut power = x * x;
    for j in 2..60 {
        let term = power / j as f64 * if j % 2 == 0 { -1.0 } else { 1.0 };
        log_gap += term;
        if term.abs() <= 1e-18 * log_gap.abs() {
            break;
        }
        power *= x;
    }
    let y = k * (x + log_gap);
    let exp_gap = if y.abs() > 0.5 {
        y.exp_m1() - y
    } else {
        let (mut term, mut sum) = (y * y / 2.0, 0.0);
        for j in 3..40 {
            sum += term;
            term *= y / j as f64;
            if term.abs() <= 1e-18 * sum.abs() {
                break;
            }
        }
        sum
    };
    exp_gap + k * log_gap
}

/// erfc(x) for x = high + low, a double-double: erfc(high) − low·(2/√π)·e^(−high²). The tail
/// erfc(x) ≈ e^(−x²)/(x√π) moves by 2x² times a relative change of x, 54 times at x = 5.2, so
/// x's rounding would cost digits of Q far out.
fn erfc_pair(high: f64, low: f64) -> f64 {
    crate::pymath::erfc(high) - low * std::f64::consts::FRAC_2_SQRT_PI * (-high * high).exp()
}

/// e·√(k/(2(k − 1))), the argument of Bonferroni's erfc, as a double-double.
fn bonferroni_argument(e: f64, k: f64) -> (f64, f64) {
    let d = 2.0 * k - 2.0;
    let r = k / d;
    let r_low = (-r).mul_add(d, k) / d;
    let c = r.sqrt();
    let c_low = ((-c).mul_add(c, r) + r_low) / (2.0 * c);
    let x = e * c;
    (x, e.mul_add(c, -x) + e * c_low)
}

/// h/√2 as a double-double.
fn half_root_argument(h: f64) -> (f64, f64) {
    const LOW: f64 = -4.833_646_656_726_457e-17;
    let x = h * std::f64::consts::FRAC_1_SQRT_2;
    (x, h.mul_add(std::f64::consts::FRAC_1_SQRT_2, -x) + h * LOW)
}

/// Q_k(e): the chance that some coordinate of the projection of k independent standard normal values
/// onto Σuᵢ = 0 is beyond ±e: P(M > e/w) for a known σ, w² = (k − 1)/k. The term of G^k − ĝ^k linear in O integrates in closed form,
/// to 2k·Φ̄(e/w), the chance of each coordinate's own deviation added up (Bonferroni's sum); only the
/// rest, (G + O)^k − G^k − k·G^(k−1)·O, is integrated, so its cancellation in the far tail, where
/// the linear term oscillates about a total e^(−e²/(2(k−1))) times its size, costs no digits of Q.
pub fn projection_sf(e: f64, k: usize) -> f64 {
    let (high, low) = bonferroni_argument(e.max(0.0), k as f64);
    projection_sf_with(e, k, high, low)
}

/// Q_k(e) with Bonferroni's argument e/(w√2) given as a double-double.
fn projection_sf_with(e: f64, k: usize, high: f64, low: f64) -> f64 {
    if k < 2 || e.is_nan() {
        return f64::NAN;
    }
    if k == 2 {
        // u₁ = −u₂ with variance 1/2: P(|u₁| > e) = erfc(e).
        return erfc_pair(high, low);
    }
    if e <= 0.0 {
        return 1.0;
    }
    let kf = k as f64;
    let bonferroni = kf * erfc_pair(high, low);
    // The rest is about e^(−(k − 2)e²/(2(k − 1))) of Bonferroni's sum, the chance of two deviations
    // beyond ±e with opposite signs.
    if (kf - 2.0) / (2.0 * (kf - 1.0)) * e * e > 42.0 {
        return bonferroni.min(1.0);
    }
    let outside = Outside::new(e);
    let mut rest = |tau: f64| -> f64 {
        let g = (-0.5 * tau * tau).exp();
        let o = outside.at(tau);
        if g > 0.0 && o.abs() <= 0.25 * g {
            g.powi(k as i32) * beyond_linear(o / g, kf)
        } else {
            (g + o).powi(k as i32) - g.powi(k as i32) - kf * g.powi(k as i32 - 1) * o
        }
    };
    let pieces = ((SPLIT * (e + 1.0) / 2.0).ceil() as usize).max(8);
    let head = adaptive(&mut rest, 0.0, SPLIT, pieces, 1e-15);
    // The tail's size is about C(k, k/2)·(φ(e)/10)^k·10; skip it when it cannot matter.
    let phi = (-0.5 * e * e).exp() / SQRT_2PI;
    let bound = 2f64.powi(k as i32) * (1.1 * phi / SPLIT).powi(k as i32) * SPLIT;
    let tail = if bound > 1e-18 * bonferroni { tail(e, k) } else { 0.0 };
    (bonferroni - (2.0 * kf / std::f64::consts::PI).sqrt() * (head + tail)).clamp(0.0, 1.0)
}

fn valid(k: usize, nu: f64) -> bool {
    k >= 2 && nu > 0.0
}

/// ln P(M > h) from ln Q_k(e) (given as a function of e), for ν = ∞ or by the integral over the
/// scale's density, which `range` shares.
fn log_studentized(h: f64, k: usize, nu: f64, log_q: &mut impl FnMut(f64) -> f64) -> f64 {
    let w = ((k - 1) as f64 / k as f64).sqrt();
    if nu == f64::INFINITY {
        return log_q(h * w);
    }

    let rule = Rule::new();
    let a = nu / 2.0;
    let at_one = log_q(h * w).max(-745.0);
    let height = 50.0 - at_one;
    let (lo, hi) = (scale_edge(a, height, -1.0), scale_edge(a, height, 1.0));
    let mut g = |u: f64| log_scale_density(u, nu) + log_q(h * w * u.exp());
    log_integral(&mut g, lo, hi, &rule).min(0.0)
}

/// P(M > h) for the analysis of means' statistic of k levels with ν degrees of freedom for S
/// (ν = ∞ for a known σ, as the binomial and Poisson ANOM take it).
pub fn anom_sf(h: f64, k: usize, nu: f64) -> f64 {
    if h.is_nan() || !valid(k, nu) {
        return f64::NAN;
    }
    if h <= 0.0 {
        return 1.0;
    }
    if h == f64::INFINITY {
        return 0.0;
    }
    if nu == f64::INFINITY {
        // Bonferroni's argument is h/√2 itself; e = h·w for the rest, which is far smaller.
        let (high, low) = half_root_argument(h);
        let w = ((k - 1) as f64 / k as f64).sqrt();
        return projection_sf_with(h * w, k, high, low);
    }
    if k == 2 {
        return 2.0 * t_sf(h, nu);
    }
    let mut log_q = |e: f64| projection_sf(e, k).max(1e-300).ln();
    log_studentized(h, k, nu, &mut log_q).exp()
}

/// The Chebyshev series' degree on each piece of the fit, within 2e-15 of the direct values.
const DEGREE: usize = 24;

/// ln Q_k(e) + e²/(2w²) by Chebyshev series on pieces of [0, top] at most 1 wide.
struct Fitted {
    top: f64,
    pieces: Vec<(f64, f64, Vec<f64>)>,
    curve: f64,
}

impl Fitted {
    fn new(k: usize, top: f64, degree: usize) -> Fitted {
        let curve = k as f64 / (2.0 * (k - 1) as f64);
        let count = top.ceil().max(1.0);
        let edges: Vec<f64> = (0..=count as usize).map(|j| top * j as f64 / count).collect();
        let pieces = edges
            .windows(2)
            .map(|edge| {
                let (a, b) = (edge[0], edge[1]);
                let values: Vec<f64> = (0..degree)
                    .map(|j| {
                        let x = (std::f64::consts::PI * (j as f64 + 0.5) / degree as f64).cos();
                        let e = a + 0.5 * (b - a) * (x + 1.0);
                        projection_sf(e, k).max(1e-300).ln() + curve * e * e
                    })
                    .collect();
                let coefficients = (0..degree)
                    .map(|i| {
                        let sum = crate::fsum(
                            values
                                .iter()
                                .enumerate()
                                .map(|(j, value)| value * (std::f64::consts::PI * i as f64 * (j as f64 + 0.5) / degree as f64).cos()),
                        );
                        sum * if i == 0 { 1.0 } else { 2.0 } / degree as f64
                    })
                    .collect();
                (a, b, coefficients)
            })
            .collect();
        Fitted { top, pieces, curve }
    }

    /// ln Q_k(e), and far below the fit's range where it ends.
    fn log_q(&self, e: f64) -> f64 {
        if e >= self.top {
            return -1e300;
        }
        let e = e.max(0.0);
        let index = self.pieces.iter().position(|piece| e <= piece.1).unwrap_or(self.pieces.len() - 1);
        let (a, b, coefficients) = &self.pieces[index];
        let x = (2.0 * (e - a) / (b - a) - 1.0).clamp(-1.0, 1.0);
        // Clenshaw's recurrence.
        let (mut b1, mut b2) = (0.0, 0.0);
        for c in coefficients.iter().skip(1).rev() {
            (b1, b2) = (2.0 * x * b1 - b2 + c, b1);
        }
        (x * b1 - b2 + coefficients[0] - self.curve * e * e).min(0.0)
    }
}

/// The fits made so far, one for each k with the widest range asked for: a fit takes some 250
/// evaluations of Q_k (about a second), and the analyses ask for the same k again and again (the
/// two charts of two factors, the live results rerunning as the data change).
static FITS: std::sync::Mutex<Vec<(usize, std::sync::Arc<Fitted>)>> = std::sync::Mutex::new(Vec::new());

/// The fit of ln Q_k on [0, top] or wider, made once.
fn fitted(k: usize, top: f64) -> std::sync::Arc<Fitted> {
    let mut fits = FITS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((_, fit)) = fits.iter().find(|(kk, fit)| *kk == k && fit.top >= top) {
        return fit.clone();
    }
    let fit = std::sync::Arc::new(Fitted::new(k, top, DEGREE));
    fits.retain(|(kk, _)| *kk != k);
    if fits.len() >= 32 {
        fits.remove(0);
    }
    fits.push((k, fit.clone()));
    fit
}

/// The h with P(M > h) = α: the analysis of means' critical value for k levels and ν degrees of
/// freedom for S, between one deviation's own t(α/2) and Bonferroni's t(α/(2k)), which hold it.
pub fn anom_isf(alpha: f64, k: usize, nu: f64) -> f64 {
    if !(alpha > 0.0 && alpha < 1.0) || !valid(k, nu) {
        return f64::NAN;
    }
    if k == 2 {
        return t_isf(alpha / 2.0, nu);
    }
    let (low, high) = (t_isf(alpha / 2.0, nu), t_isf(alpha / (2.0 * k as f64), nu));
    let (low, high) = (low * (1.0 - 1e-9), high * (1.0 + 1e-9));
    if nu == f64::INFINITY {
        // Each probability is a single integral here, so no fit is needed.
        let gap = |h: f64| anom_sf(h, k, nu).max(1e-300).ln() - alpha.ln();
        return brentq(gap, low, high, 1e-300, 4.0 * f64::EPSILON, 200).map(|root| root.root).unwrap_or(f64::NAN);
    }
    let w = ((k - 1) as f64 / k as f64).sqrt();
    // The fit reaches the e where Q_k has fallen to α·e^−50, beyond the largest s the scale's
    // density leaves at the highest h: there the outer integrand is past its peak by e^−50.
    let target = alpha.ln() - 50.0;
    let mut top = high * w;
    while projection_sf(top, k).max(1e-300).ln() > target && top < 39.0 {
        top *= 1.25;
    }
    let fitted = fitted(k, top.min(39.0));
    let mut log_q = |e: f64| fitted.log_q(e);
    let gap = |h: f64| log_studentized(h, k, nu, &mut log_q) - alpha.ln();
    brentq(gap, low, high, 1e-300, 4.0 * f64::EPSILON, 200).map(|root| root.root).unwrap_or(f64::NAN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fit_follows_the_direct_values() {
        for (k, top) in [(3, 9.0), (5, 10.0), (12, 11.0), (30, 12.0)] {
            let start = std::time::Instant::now();
            let fitted = Fitted::new(k, top, DEGREE);
            println!("{k}: fit in {:?}", start.elapsed());
            let mut worst: f64 = 0.0;
            for j in 1..60 {
                let e = top * j as f64 / 61.0;
                let direct = projection_sf(e, k).ln();
                let fit = fitted.log_q(e);
                worst = worst.max((fit - direct).abs() / (1.0 + direct.abs()));
            }
            println!("{k}: worst {worst:e}");
            assert!(worst <= 2e-14);
        }
    }
}
