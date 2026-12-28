//! The four standard distributions behind the life-data families, on the scale z = (y − μ)/σ: the
//! smallest and largest extreme value, the normal and the logistic. For each, ln f, ln S = ln(1 − F)
//! and ln F keep their digits in both far tails, with their first and second derivatives, and so
//! does the chance of an interval, however narrow or however far out.

use std::f64::consts::PI;
use std::sync::LazyLock;

use crate::pymath::normal_inv_cdf;
use crate::quadrature::leggauss;
use crate::scipy::log_ndtr;

/// A standard distribution (location 0, scale 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    /// F(z) = 1 − exp(−eᶻ): the Weibull's on the log scale.
    SmallestExtreme,
    /// F(z) = exp(−e⁻ᶻ).
    LargestExtreme,
    Normal,
    Logistic,
}

/// A value with its first and second derivatives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jet {
    pub value: f64,
    pub d1: f64,
    pub d2: f64,
}

/// ln P(a < Z ≤ a + δ) with its derivatives in a and δ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntervalJet {
    pub value: f64,
    pub da: f64,
    pub dd: f64,
    pub daa: f64,
    pub dad: f64,
    pub ddd: f64,
}

/// ln(1 − eᵘ) for u < 0, without cancellation.
pub fn ln_one_minus_exp(u: f64) -> f64 {
    if u > -std::f64::consts::LN_2 { (-u.exp_m1()).ln() } else { (-u.exp()).ln_1p() }
}

/// ln(1 + eᶻ).
fn softplus(z: f64) -> f64 {
    if z > 0.0 { z + (-z).exp().ln_1p() } else { z.exp().ln_1p() }
}

/// 1/(1 + e⁻ᶻ).
fn logistic(z: f64) -> f64 {
    if z >= 0.0 {
        1.0 / (1.0 + (-z).exp())
    } else {
        let e = z.exp();
        e / (1.0 + e)
    }
}

const LN_ROOT_2PI: f64 = 0.918_938_533_204_672_8;

/// The normal hazard h(z) = φ(z)/Φ(−z) and h(z) − z: by the ratio below 3, and above by the
/// continued fraction of Mills' ratio, h = z + 1/(z + 2/(z + 3/(z + …))), whose own tail is h − z.
fn normal_hazard(z: f64) -> (f64, f64) {
    if z < 3.0 {
        let h = (-0.5 * z * z - LN_ROOT_2PI - log_ndtr(-z)).exp();
        return (h, h - z);
    }
    let terms = (20.0 + 700.0 / (z * z)) as u32;
    let mut k = z;
    for j in (2..=terms).rev() {
        k = z + f64::from(j) / k;
    }
    let less = 1.0 / k;
    (z + less, less)
}

/// x/(eˣ − 1) and 1 − x − x/(eˣ − 1), the second by Bernoulli's series near 0, where it is about −x/2.
fn bernoulli(x: f64) -> (f64, f64) {
    if x > 745.0 {
        return (0.0, 1.0 - x);
    }
    let r = if x == 0.0 { 1.0 } else { x / x.exp_m1() };
    if x.abs() < 0.6 {
        // x/(eˣ − 1) = 1 − x/2 + x²/12 − x⁴/720 + x⁶/30240 − …
        let s = x * x;
        let even = s
            * (1.0 / 12.0
                - s * (1.0 / 720.0
                    - s * (1.0 / 30240.0
                        - s * (1.0 / 1_209_600.0
                            - s * (1.0 / 47_900_160.0 - s * (691.0 / 1_307_674_368_000.0 - s * (1.0 / 74_724_249_600.0)))))));
        return (r, -0.5 * x - even);
    }
    (r, 1.0 - x - r)
}

/// Nodes on [0, 1] and their weights for the chance of a narrow interval.
static NARROW: LazyLock<(Vec<f64>, Vec<f64>)> = LazyLock::new(|| {
    let (x, w) = leggauss(20);
    (x.iter().map(|x| 0.5 * (x + 1.0)).collect(), w.iter().map(|w| 0.5 * w).collect())
});

/// An interval whose survival and distribution both change by less than this in ln is narrow.
const NARROW_CHANGE: f64 = 0.7;

impl Base {
    /// The mirror image: P(−Z ≤ z).
    pub fn mirror(self) -> Base {
        match self {
            Base::SmallestExtreme => Base::LargestExtreme,
            Base::LargestExtreme => Base::SmallestExtreme,
            other => other,
        }
    }

    /// ln f(z), ψ = d ln f/dz and ψ′.
    pub fn ln_pdf(self, z: f64) -> Jet {
        match self {
            Base::SmallestExtreme => {
                let e = z.exp();
                Jet { value: z - e, d1: -z.exp_m1(), d2: -e }
            }
            Base::LargestExtreme => {
                let e = (-z).exp();
                Jet { value: -z - e, d1: (-z).exp_m1(), d2: -e }
            }
            Base::Normal => Jet { value: -0.5 * z * z - LN_ROOT_2PI, d1: -z, d2: -1.0 },
            Base::Logistic => {
                let (f, s) = (logistic(z), logistic(-z));
                Jet { value: -z.abs() - 2.0 * (-z.abs()).exp().ln_1p(), d1: -(0.5 * z).tanh(), d2: -2.0 * f * s }
            }
        }
    }

    /// ln S(z) = ln(1 − F(z)); its first derivative is −h(z), the hazard's negative.
    pub fn ln_sf(self, z: f64) -> Jet {
        match self {
            Base::SmallestExtreme => {
                let e = z.exp();
                Jet { value: -e, d1: -e, d2: -e }
            }
            Base::LargestExtreme => {
                let j = Base::SmallestExtreme.ln_cdf(-z);
                Jet { value: j.value, d1: -j.d1, d2: j.d2 }
            }
            Base::Normal => {
                let (h, less) = normal_hazard(z);
                Jet { value: log_ndtr(-z), d1: -h, d2: -h * less }
            }
            Base::Logistic => {
                let (f, s) = (logistic(z), logistic(-z));
                Jet { value: -softplus(z), d1: -f, d2: -f * s }
            }
        }
    }

    /// ln h(z), the hazard f/S's logarithm, and its slope, neither by a difference: f and S both
    /// vanish far in the upper tail.
    pub fn ln_hazard(self, z: f64) -> (f64, f64) {
        match self {
            Base::SmallestExtreme => (z, 1.0),
            Base::LargestExtreme => {
                let e = (-z).exp();
                let (r, slope) = bernoulli(e);
                (if e < 1.0 { r.ln() } else { -z - e - (-(-e).exp()).ln_1p() }, -slope)
            }
            Base::Normal => {
                let (h, less) = normal_hazard(z);
                (if z < 3.0 { -0.5 * z * z - LN_ROOT_2PI - log_ndtr(-z) } else { h.ln() }, less)
            }
            Base::Logistic => (-softplus(-z), logistic(-z)),
        }
    }

    /// ln F(z).
    pub fn ln_cdf(self, z: f64) -> Jet {
        match self {
            Base::SmallestExtreme => {
                let e = z.exp();
                if e < 1e-300 {
                    return Jet { value: z, d1: 1.0, d2: -0.5 * e };
                }
                let (r, slope) = bernoulli(e);
                Jet { value: if e.is_finite() { ln_one_minus_exp(-e) } else { 0.0 }, d1: r, d2: if r == 0.0 { 0.0 } else { r * slope } }
            }
            _ => {
                let j = self.mirror().ln_sf(-z);
                Jet { value: j.value, d1: -j.d1, d2: j.d2 }
            }
        }
    }

    /// The quantile at the chance `p` below it and `q` = 1 − p above it, each as exactly as the
    /// caller knows it: the smaller of the two decides.
    pub fn quantile(self, p: f64, q: f64) -> f64 {
        if !(p > 0.0 && q > 0.0) {
            return if p <= 0.0 {
                f64::NEG_INFINITY
            } else if q <= 0.0 {
                f64::INFINITY
            } else {
                f64::NAN
            };
        }
        match self {
            Base::SmallestExtreme => {
                if p < q {
                    (-(-p).ln_1p()).ln()
                } else {
                    (-q.ln()).ln()
                }
            }
            Base::LargestExtreme => -Base::SmallestExtreme.quantile(q, p),
            Base::Normal => {
                if p < q {
                    normal_inv_cdf(p)
                } else {
                    -normal_inv_cdf(q)
                }
            }
            Base::Logistic => {
                if p < q {
                    (p / q).ln()
                } else {
                    -(q / p).ln()
                }
            }
        }
    }

    /// The mean and the variance.
    pub fn moments(self) -> (f64, f64) {
        const GAMMA: f64 = 0.577_215_664_901_532_9;
        match self {
            Base::SmallestExtreme => (-GAMMA, PI * PI / 6.0),
            Base::LargestExtreme => (GAMMA, PI * PI / 6.0),
            Base::Normal => (0.0, 1.0),
            Base::Logistic => (0.0, PI * PI / 3.0),
        }
    }

    /// ln S(a) − ln S(a + δ) > 0, without cancellation where a closed form has none.
    fn survival_drop(self, a: f64, d: f64, at_a: f64, at_b: f64) -> f64 {
        match self {
            Base::SmallestExtreme => a.exp() * d.exp_m1(),
            _ => at_a - at_b,
        }
    }

    /// ln P(a < Z ≤ a + δ), δ > 0, with its derivatives in a and δ. Where both tails change little
    /// over the interval, the chance is ∫f by Gauss and Legendre's rule on 20 nodes, with ln P's
    /// derivatives in a as moments of ψ over the interval, so a narrow interval keeps its digits;
    /// elsewhere it is the tail before the interval less the tail after it, in logarithms.
    pub fn interval(self, a: f64, d: f64) -> IntervalJet {
        let b = a + d;
        let (sa, sb) = (self.ln_sf(a), self.ln_sf(b));
        let drop = self.survival_drop(a, d, sa.value, sb.value);
        if drop >= NARROW_CHANGE {
            // ln S(a) + ln(1 − e^(−D)).
            let em = drop.exp_m1();
            let (one, square) = if em.is_finite() { (1.0 / em, (1.0 + 1.0 / em) / em) } else { (0.0, 0.0) };
            let (sb1, sb2) = if one == 0.0 { (0.0, 0.0) } else { (sb.d1, sb.d2) };
            let da = sa.d1 - sb1;
            return IntervalJet {
                value: sa.value + ln_one_minus_exp(-drop),
                da: sa.d1 + da * one,
                dd: -sb1 * one,
                daa: sa.d2 + (sa.d2 - sb2) * one - da * da * square,
                dad: -sb2 * one + da * sb1 * square,
                ddd: -sb2 * one - sb1 * sb1 * square,
            };
        }
        let (ta, tb) = (self.ln_cdf(a), self.ln_cdf(b));
        // The same drop seen from the other side.
        let rise = self.mirror().survival_drop(-b, d, tb.value, ta.value);
        if rise >= NARROW_CHANGE {
            // ln F(b) + ln(1 − e^(−E)).
            let em = rise.exp_m1();
            let (one, square) = if em.is_finite() { (1.0 / em, (1.0 + 1.0 / em) / em) } else { (0.0, 0.0) };
            let (ta1, ta2) = if one == 0.0 { (0.0, 0.0) } else { (ta.d1, ta.d2) };
            let da = tb.d1 - ta1;
            return IntervalJet {
                value: tb.value + ln_one_minus_exp(-rise),
                da: tb.d1 + da * one,
                dd: tb.d1 + tb.d1 * one,
                daa: tb.d2 + (tb.d2 - ta2) * one - da * da * square,
                dad: tb.d2 + tb.d2 * one - da * tb.d1 * square,
                ddd: tb.d2 + tb.d2 * one - tb.d1 * tb.d1 * square,
            };
        }
        // Narrow: every node's density against the middle's.
        let (nodes, weights) = &*NARROW;
        let middle = self.ln_pdf(a + 0.5 * d).value;
        let jets: Vec<Jet> = nodes.iter().map(|u| self.ln_pdf(a + d * u)).collect();
        let mass: Vec<f64> = jets.iter().zip(weights).map(|(j, w)| w * (j.value - middle).exp()).collect();
        let total: f64 = mass.iter().sum();
        let mean = jets.iter().zip(&mass).map(|(j, m)| j.d1 * m).sum::<f64>() / total;
        let spread = jets.iter().zip(&mass).map(|(j, m)| (j.d2 + (j.d1 - mean) * (j.d1 - mean)) * m).sum::<f64>() / total;
        let end = self.ln_pdf(b);
        let dd = (end.value - middle).exp() / total / d;
        IntervalJet { value: middle + d.ln() + total.ln(), da: mean, dd, daa: spread, dad: dd * (end.d1 - mean), ddd: dd * (end.d1 - dd) }
    }
}
