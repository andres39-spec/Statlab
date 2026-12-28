//! Moments and least squares as v1's Python works them out: `mean_sd` (src/analyses/pythonParts.ts)
//! and the least-squares line `line_fit` (src/analyses/relationGraphs.ts), from the deviations
//! from the means so that large offsets lose no digits; and NumPy's `corrcoef`.

use crate::sum::{np_mean, np_sum};

/// The mean, corrected by a second pass, and the standard deviation with n − 1 (NaN for fewer
/// than 2 values; both NaN for none). Deviations past 2¹²⁸ or below 2⁻¹²⁸ in size are squared in
/// units of a power of two (`deviation_shift`), which is exact, so values near 1e200 or 1e-200 keep
/// a standard deviation whose squares would overflow or underflow; others are not touched.
pub fn mean_sd(data: &[f64]) -> (f64, f64) {
    let n = data.len();
    if n == 0 {
        return (f64::NAN, f64::NAN);
    }
    let mut mean = np_mean(data);
    let deviations: Vec<f64> = data.iter().map(|x| x - mean).collect();
    mean += np_mean(&deviations);
    let deviations: Vec<f64> = data.iter().map(|x| x - mean).collect();
    let k = deviation_shift(&deviations);
    let squares: Vec<f64> = deviations.iter().map(|d| crate::pymath::ldexp(*d, k)).map(|d| d * d).collect();
    let sd = if n > 1 { crate::pymath::ldexp((np_sum(&squares) / (n - 1) as f64).sqrt(), -k) } else { f64::NAN };
    (mean, sd)
}

/// The power of two k that brings the largest of finite deviations into [1, 2) when it lies outside
/// [2⁻¹²⁸, 2¹²⁸], where their squares would leave the doubles; else 0.
pub fn deviation_shift(deviations: &[f64]) -> i32 {
    let largest = deviations.iter().filter(|d| d.is_finite()).fold(0.0f64, |m, d| m.max(d.abs()));
    if largest == 0.0 || (2f64.powi(-128)..=2f64.powi(128)).contains(&largest) {
        return 0;
    }
    -(largest.log2().floor() as i32)
}

/// NumPy's `np.corrcoef(x, y)[0, 1]`: the covariances from the deviations from each mean, their
/// sums of products in a plain loop (NumPy's own dot, which Pyodide's NumPy uses for want of a
/// BLAS), times 1/(n − 1), divided by each standard deviation in turn and clipped to [−1, 1].
pub fn np_corrcoef(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len();
    let (xm, ym) = (np_mean(x), np_mean(y));
    let dx: Vec<f64> = x.iter().map(|v| v - xm).collect();
    let dy: Vec<f64> = y.iter().map(|v| v - ym).collect();
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).fold(0.0, |sum, (a, b)| sum + a * b);
    let scale = 1.0 / (n as f64 - 1.0);
    let (sxx, syy, sxy) = (dot(&dx, &dx) * scale, dot(&dy, &dy) * scale, dot(&dx, &dy) * scale);
    // np.clip, which keeps NaN as clamp does.
    (sxy / sxx.sqrt() / syy.sqrt()).clamp(-1.0, 1.0)
}

/// The least-squares line y = intercept + slope·x and how well it fits; NaN where a value has no
/// meaning (fewer than 2 points, x all equal, S with 2 points, r and R² with y all equal).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineFit {
    /// Pearson's correlation.
    pub r: f64,
    pub intercept: f64,
    pub slope: f64,
    /// The residual standard deviation, √(SSE / (n − 2)).
    pub s: f64,
    /// R² = 1 − SSE / Syy.
    pub rsq: f64,
}

/// The least-squares line through the points (x, y), from the deviations from the means.
pub fn line_fit(x: &[f64], y: &[f64]) -> LineFit {
    let mut out = LineFit { r: f64::NAN, intercept: f64::NAN, slope: f64::NAN, s: f64::NAN, rsq: f64::NAN };
    let n = x.len();
    if n < 2 {
        return out;
    }
    let (xm, _) = mean_sd(x);
    let (ym, _) = mean_sd(y);
    let dx: Vec<f64> = x.iter().map(|v| v - xm).collect();
    let dy: Vec<f64> = y.iter().map(|v| v - ym).collect();
    let products = |a: &[f64], b: &[f64]| np_sum(&a.iter().zip(b).map(|(a, b)| a * b).collect::<Vec<_>>());
    let (sxx, syy, sxy) = (products(&dx, &dx), products(&dy, &dy), products(&dx, &dy));
    if sxx > 0.0 {
        let b1 = sxy / sxx;
        let e: Vec<f64> = dy.iter().zip(&dx).map(|(dy, dx)| dy - b1 * dx).collect();
        let sse = products(&e, &e);
        out.intercept = ym - b1 * xm;
        out.slope = b1;
        if n > 2 {
            out.s = (sse / (n - 2) as f64).sqrt();
        }
        if syy > 0.0 {
            out.rsq = 1.0 - sse / syy;
            out.r = sxy / (sxx * syy).sqrt();
        }
    }
    out
}
