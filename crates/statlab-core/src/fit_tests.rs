//! The p-values of the Anderson-Darling statistic against a distribution fitted to the same data
//! (P11, individual distribution identification), from the percentage points of D'Agostino and
//! Stephens, *Goodness-of-Fit Techniques* (Marcel Dekker, 1986), chapter 4 (M. A. Stephens, "Tests
//! based on EDF statistics"), and, for the 3-parameter Weibull, of Lockhart and Stephens
//! ("Estimation and tests of fit for the three-parameter Weibull distribution", Journal of the Royal
//! Statistical Society B 56, 1994, 491–500):
//!
//! | Fitted | Statistic compared | Points |
//! | --- | --- | --- |
//! | exponential, scale estimated | A²(1 + 0.6/n) | Table 4.11 |
//! | exponential, origin and scale estimated | A²(1 + 5.4/n − 11/n²) | Table 4.14 |
//! | extreme value (and Weibull), both estimated | A²(1 + 0.2/√n) | Table 4.17 |
//! | logistic (and loglogistic), both estimated | A²(1 + 0.25/n) | Table 4.22 |
//! | gamma, shape and scale estimated | A² | Table 4.21, by the shape |
//! | 3-parameter Weibull, all estimated | A² | their Table 1, by 1/shape, up to 1/2 |
//!
//! Between two points the p-value is interpolated in a straight line in the statistic, and past the
//! table's ends it is a bound. The gamma's points are interpolated in the shape (in 1/shape past
//! 20, whose limit is the normal's row); below a shape of 1, where the published table ends, the
//! rows are StatLab's own, worked out from the same large-sample law, A² → Σλⱼχ²₁, that
//! `scripts/references/distributionId.py` holds every row of every table to. For the 3-parameter
//! Weibull a shape below 2, where the usual theory of its likelihood ends, takes the row of 2, as
//! Lockhart and Stephens advise; at 1/shape = 0.45 the 25% point is 0.459, as that law gives it
//! (some software carries 0.469, which breaks the row's step).

/// A p-value, and "<" or ">" when it is only a bound.
pub type PValue = (f64, Option<&'static str>);

/// Which parameters were estimated from the data, and of which distribution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fitted {
    /// The exponential's scale, its origin known.
    Exponential,
    /// The exponential's origin and scale.
    ShiftedExponential,
    /// A smallest or largest extreme value's location and scale, or a Weibull's shape and scale.
    ExtremeValue,
    /// A logistic's or loglogistic's location and scale.
    Logistic,
    /// A gamma's shape (given) and scale, its origin known.
    Gamma(f64),
    /// A 3-parameter Weibull's shape (given), scale and threshold.
    Weibull3(f64),
}

const EXPONENTIAL: [(f64, f64); 9] = [
    (0.25, 0.736),
    (0.20, 0.816),
    (0.15, 0.916),
    (0.10, 1.062),
    (0.05, 1.321),
    (0.025, 1.591),
    (0.01, 1.959),
    (0.005, 2.244),
    (0.0025, 2.534),
];
const EXTREME: [(f64, f64); 5] = [(0.25, 0.474), (0.10, 0.637), (0.05, 0.757), (0.025, 0.877), (0.01, 1.038)];
const LOGISTIC: [(f64, f64); 6] = [(0.25, 0.426), (0.10, 0.563), (0.05, 0.660), (0.025, 0.769), (0.01, 0.906), (0.005, 1.010)];

const GAMMA_P: [f64; 6] = [0.25, 0.10, 0.05, 0.025, 0.01, 0.005];
/// By the shape; those below 1 are StatLab's own.
pub const GAMMA: [(f64, [f64; 6]); 18] = [
    (0.05, [0.628, 0.900, 1.116, 1.340, 1.647, 1.885]),
    (0.1, [0.585, 0.829, 1.022, 1.221, 1.493, 1.704]),
    (0.2, [0.543, 0.756, 0.923, 1.094, 1.328, 1.508]),
    (0.3, [0.522, 0.720, 0.873, 1.029, 1.242, 1.406]),
    (0.5, [0.502, 0.685, 0.825, 0.967, 1.159, 1.306]),
    (0.75, [0.491, 0.666, 0.799, 0.933, 1.114, 1.253]),
    (1.0, [0.486, 0.657, 0.786, 0.917, 1.092, 1.227]),
    (2.0, [0.477, 0.643, 0.768, 0.894, 1.062, 1.190]),
    (3.0, [0.475, 0.639, 0.762, 0.886, 1.052, 1.178]),
    (4.0, [0.473, 0.637, 0.759, 0.883, 1.048, 1.173]),
    (5.0, [0.472, 0.635, 0.758, 0.881, 1.045, 1.170]),
    (6.0, [0.472, 0.635, 0.757, 0.880, 1.043, 1.168]),
    (8.0, [0.471, 0.634, 0.755, 0.878, 1.041, 1.165]),
    (10.0, [0.471, 0.633, 0.754, 0.877, 1.040, 1.164]),
    (12.0, [0.471, 0.633, 0.754, 0.876, 1.038, 1.162]),
    (15.0, [0.470, 0.632, 0.754, 0.876, 1.038, 1.162]),
    (20.0, [0.470, 0.632, 0.753, 0.875, 1.037, 1.161]),
    (f64::INFINITY, [0.470, 0.631, 0.752, 0.873, 1.035, 1.159]),
];

const WEIBULL3_P: [f64; 8] = [0.5, 0.25, 0.15, 0.10, 0.05, 0.025, 0.01, 0.005];
/// By 1/shape = 0, 0.05, …, 0.5.
pub const WEIBULL3: [[f64; 8]; 11] = [
    [0.292, 0.395, 0.467, 0.522, 0.617, 0.711, 0.836, 0.931],
    [0.295, 0.399, 0.471, 0.527, 0.623, 0.719, 0.845, 0.941],
    [0.298, 0.403, 0.476, 0.534, 0.631, 0.728, 0.856, 0.954],
    [0.301, 0.408, 0.483, 0.541, 0.640, 0.738, 0.869, 0.969],
    [0.305, 0.414, 0.490, 0.549, 0.650, 0.751, 0.885, 0.986],
    [0.309, 0.421, 0.498, 0.559, 0.662, 0.765, 0.902, 1.007],
    [0.314, 0.429, 0.508, 0.570, 0.676, 0.782, 0.923, 1.030],
    [0.320, 0.438, 0.519, 0.583, 0.692, 0.802, 0.947, 1.057],
    [0.327, 0.448, 0.532, 0.598, 0.711, 0.824, 0.974, 1.089],
    [0.334, 0.459, 0.547, 0.615, 0.732, 0.850, 1.006, 1.125],
    [0.342, 0.472, 0.563, 0.636, 0.757, 0.879, 1.043, 1.167],
];

/// The p-value of `a` between points of falling probability and rising statistic.
fn interpolate(a: f64, points: impl Iterator<Item = (f64, f64)>) -> PValue {
    let mut last: Option<(f64, f64)> = None;
    for (p, at) in points {
        if a < at {
            return match last {
                None => (p, Some(">")),
                Some((p0, at0)) => (p0 + (p - p0) * ((a - at0) / (at - at0)), None),
            };
        }
        last = Some((p, at));
    }
    let (p, at) = last.unwrap_or((f64::NAN, f64::NAN));
    // At the last point itself the p-value is the point's.
    if a == at { (p, None) } else { (p, Some("<")) }
}

/// The gamma's percentage points at a shape.
fn gamma_points(shape: f64) -> [f64; 6] {
    if shape <= GAMMA[0].0 {
        return GAMMA[0].1;
    }
    let above = GAMMA.iter().position(|(k, _)| shape <= *k).unwrap_or(GAMMA.len() - 1);
    let ((k0, row0), (k1, row1)) = (GAMMA[above - 1], GAMMA[above]);
    let share = if k1.is_finite() { (shape - k0) / (k1 - k0) } else { 1.0 - k0 / shape };
    std::array::from_fn(|i| row0[i] + (row1[i] - row0[i]) * share)
}

/// The 3-parameter Weibull's percentage points at a shape.
fn weibull3_points(shape: f64) -> [f64; 8] {
    let place = (1.0 / shape).clamp(0.0, 0.5) * 20.0;
    let i = (place.floor() as usize).min(9);
    let share = place - i as f64;
    std::array::from_fn(|j| WEIBULL3[i][j] + (WEIBULL3[i + 1][j] - WEIBULL3[i][j]) * share)
}

/// The p-value of A² for n values against the distribution fitted to them.
pub fn anderson_darling_p(fitted: Fitted, a2: f64, n: usize) -> PValue {
    let n = n as f64;
    if a2.is_nan() {
        return (f64::NAN, None);
    }
    match fitted {
        Fitted::Exponential => interpolate(a2 * (1.0 + 0.6 / n), EXPONENTIAL.into_iter()),
        // The table for an estimated origin stops at 1%.
        Fitted::ShiftedExponential => {
            interpolate(a2 * (1.0 + 5.4 / n - 11.0 / (n * n)), EXPONENTIAL.into_iter().filter(|(p, _)| *p >= 0.01))
        }
        Fitted::ExtremeValue => interpolate(a2 * (1.0 + 0.2 / n.sqrt()), EXTREME.into_iter()),
        Fitted::Logistic => interpolate(a2 * (1.0 + 0.25 / n), LOGISTIC.into_iter()),
        Fitted::Gamma(shape) => interpolate(a2, GAMMA_P.into_iter().zip(gamma_points(shape))),
        Fitted::Weibull3(shape) => interpolate(a2, WEIBULL3_P.into_iter().zip(weibull3_points(shape))),
    }
}

/// A² of values in order, from ln F and ln(1 − F) of each.
pub fn anderson_darling(ln_cdf: &[f64], ln_sf: &[f64]) -> f64 {
    let n = ln_cdf.len();
    let sum = crate::sum::fsum((0..n).map(|i| (2 * i + 1) as f64 * (ln_cdf[i] + ln_sf[n - 1 - i])));
    -(n as f64) - sum / n as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolates_between_points_and_bounds_beyond_them() {
        assert_eq!(anderson_darling_p(Fitted::Gamma(3.0), 0.2, 50), (0.25, Some(">")));
        assert_eq!(anderson_darling_p(Fitted::Gamma(3.0), 2.0, 50), (0.005, Some("<")));
        let (p, bound) = anderson_darling_p(Fitted::Gamma(2.5), (0.6405 + 0.765) / 2.0, 50);
        assert!((p - 0.075).abs() < 5e-4 && bound.is_none(), "{p}");
        assert_eq!(anderson_darling_p(Fitted::Weibull3(1.2), 0.472, 50).0, 0.25);
        assert_eq!(anderson_darling_p(Fitted::ShiftedExponential, 5.0, 50), (0.01, Some("<")));
        assert_eq!(anderson_darling_p(Fitted::Exponential, 5.0, 50), (0.0025, Some("<")));
        assert_eq!(anderson_darling_p(Fitted::Logistic, f64::INFINITY, 50), (0.005, Some("<")));
        assert!(anderson_darling_p(Fitted::Gamma(1e300), 0.7, 50).0 > 0.07);
    }
}
