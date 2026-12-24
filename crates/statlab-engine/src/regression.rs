//! Stat › Regression (P6). The fitted line plot: a response regressed on one predictor by a
//! straight line, a quadratic or a cubic, by least squares in double-double arithmetic
//! (`statlab_core::least_squares`), with what common quality software's help describes for it and for the
//! fit of a regression model:
//!
//! - The coefficients b₀ … b_d of y = b₀ + b₁x + … + b_d·x^d, each with its standard error
//!   √(MSE·[(XᵀX)⁻¹]ₖₖ), t = bₖ/SE and its two-sided p-value on n − d − 1 degrees of freedom.
//! - S = √MSE, R² = 1 − SSE/SST, R²(adj) = 1 − (SSE/(n − p))/(SST/(n − 1)), and R²(pred) =
//!   1 − PRESS/SST, PRESS = Σ(eᵢ/(1 − hᵢ))² (none when a leverage is 1, 0 when SSE is), with
//!   p = d + 1 coefficients.
//! - The analysis of variance: the regression's SS (the sum of the terms' sequential sums of
//!   squares), d degrees of freedom, its F = MS(regression)/MSE and p-value; the error's and the
//!   total's; and the sequential analysis of variance, each power's sequential SS tested against
//!   the error of the polynomial up to that power, F = SSₖ/(SSEₖ/(n − k − 1)), the extra sum of
//!   squares test of adding xᵏ to the polynomial of degree k − 1.
//! - The fit's confidence band ŷ ± t·S·√h and prediction band ŷ ± t·S·√(1 + h), h = x₀ᵀ(XᵀX)⁻¹x₀,
//!   t = t((1 + level)/2, n − p), at 101 points from the smallest x to the largest, and at the
//!   values the user asks to predict, each marked when it lies outside the data's x.
//! - An error sum of squares within (8ε)² of the total is the doubles' rounding of points on the
//!   curve, and 0.
//! - Each observation's fit, residual, leverage hᵢ and standardized residual eᵢ/(S·√(1 − hᵢ)); an
//!   observation is unusual for its residual when that is beyond ±2, and for its x when hᵢ
//!   exceeds 3p/n (or 0.99).
//!
//! x and y past 2¹²⁸ or below 2⁻¹²⁸ in size are worked in units of a power of two, exactly, so
//! values near 1e±200 keep their digits; a sum of squares past the largest double shows as
//! missing. The Show-code Python (statlab-report's `scripts/regression.rs`) solves the same
//! least squares exactly in Python's fractions, and scripts/references/regression.py holds the
//! engine to mpmath, NIST's certified Norris and Pontius fits and the Learn article's example.

use serde::{Deserialize, Serialize};
use statlab_core::double_double::Dd;
use statlab_core::least_squares::least_squares;
use statlab_core::pymath::ldexp;
use statlab_core::scipy::t_quantile;

use crate::EngineError;
use crate::anova::{f_sf, t_two_sided, unit_shift};

/// Points along the fitted line's bands.
pub const CURVE_POINTS: usize = 101;

/// An error sum of squares at most this share of the total, (8ε)², is 0.
const ROUNDING: f64 = 64.0 * f64::EPSILON * f64::EPSILON;

/// A leverage this close to 1 is 1: its observation fixes the fit there.
const LEVERAGE_ONE: f64 = 1e-12;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FittedLineInput {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    /// Each observation's row in the worksheet (1, 2, … when left out).
    #[serde(default)]
    pub rows: Vec<usize>,
    /// 1 (linear), 2 (quadratic) or 3 (cubic).
    pub degree: u32,
    /// The confidence level of the bands and the predictions' intervals.
    pub confidence: f64,
    /// Values of x to predict y at.
    #[serde(default)]
    pub predict: Vec<f64>,
}

/// A coefficient of the polynomial: the power of x it multiplies.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Coefficient {
    pub power: u32,
    pub coef: Option<f64>,
    pub se: Option<f64>,
    pub t: Option<f64>,
    pub p: Option<f64>,
}

/// A line of an analysis of variance.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnovaLine {
    pub df: f64,
    pub ss: Option<f64>,
    pub ms: Option<f64>,
    pub f: Option<f64>,
    pub p: Option<f64>,
}

/// The fit at a value of x, with its confidence and prediction intervals.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FitAt {
    pub x: f64,
    pub fit: Option<f64>,
    pub se_fit: Option<f64>,
    pub ci_lower: Option<f64>,
    pub ci_upper: Option<f64>,
    pub pi_lower: Option<f64>,
    pub pi_upper: Option<f64>,
    /// Outside the data's x, where the fit is a guess.
    pub extrapolated: bool,
}

/// An observation unusual for its residual or its x.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unusual {
    pub row: usize,
    pub x: f64,
    pub y: f64,
    pub fit: Option<f64>,
    pub residual: Option<f64>,
    pub standardized: Option<f64>,
    pub large_residual: bool,
    pub unusual_x: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FittedLineOutput {
    pub n: usize,
    pub degree: u32,
    pub confidence: f64,
    /// t((1 + level)/2, n − p), the bands' multiplier.
    pub t_value: f64,
    pub coefficients: Vec<Coefficient>,
    pub s: Option<f64>,
    pub r_squared: Option<f64>,
    pub r_squared_adj: Option<f64>,
    pub r_squared_pred: Option<f64>,
    pub press: Option<f64>,
    pub regression: AnovaLine,
    pub error: AnovaLine,
    pub total: AnovaLine,
    /// Each power's sequential test, from x¹ up.
    pub sequential: Vec<AnovaLine>,
    pub x_min: f64,
    pub x_max: f64,
    pub curve: Vec<FitAt>,
    pub predictions: Vec<FitAt>,
    pub fits: Vec<Option<f64>>,
    pub residuals: Vec<Option<f64>>,
    pub standardized: Vec<Option<f64>>,
    pub leverage: Vec<f64>,
    pub unusual: Vec<Unusual>,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// The predictor centred and scaled: u = (z − c)·2^(−e), with c the middle of z's range and 2^e
/// near its half-width, exact in double-double.
struct Centre {
    c: f64,
    e: i32,
}

impl Centre {
    fn new(lo: f64, hi: f64) -> Centre {
        let c = lo / 2.0 + hi / 2.0;
        let half = (hi / 2.0 - lo / 2.0).abs();
        Centre { c, e: if half > 0.0 { half.log2().floor() as i32 } else { 0 } }
    }

    fn u(&self, z: f64) -> Dd {
        (Dd::new(z) - Dd::new(self.c)).scale(-self.e)
    }

    /// The design matrix's row at z: 1, u, …, u^degree.
    fn powers(&self, z: f64, degree: u32) -> Vec<Dd> {
        let u = self.u(z);
        (0..=degree).map(|k| u.powi(k)).collect()
    }

    /// The weights on u's coefficients that give z^k's: C(j, k)·(−c)^(j−k)·2^(−je) for j ≥ k.
    fn coefficient_row(&self, k: u32, degree: u32) -> Vec<Dd> {
        let binomial = |j: u32, k: u32| (0..k).fold(1.0, |acc, i| acc * (j - i) as f64 / (i + 1) as f64);
        (0..=degree)
            .map(|j| if j < k { Dd::ZERO } else { Dd::new(-self.c).powi(j - k).mul_f64(binomial(j, k)).scale(-(j as i32) * self.e) })
            .collect()
    }
}

pub fn fitted_line(input: &FittedLineInput) -> Result<FittedLineOutput, EngineError> {
    let (x, y) = (&input.x, &input.y);
    let n = x.len();
    let degree = input.degree;
    if !(1..=3).contains(&degree) {
        return Err(EngineError::new("The fitted line must be linear, quadratic or cubic."));
    }
    if y.len() != n || (!input.rows.is_empty() && input.rows.len() != n) {
        return Err(EngineError::new("The response and the predictor must have the same number of values."));
    }
    if !(input.confidence > 0.0 && input.confidence < 1.0) {
        return Err(EngineError::new("The confidence level must be between 0 and 100 percent."));
    }
    if x.iter().chain(y).chain(&input.predict).any(|v| !v.is_finite()) {
        return Err(EngineError::new("The values must be numbers."));
    }
    let p = degree as usize + 1;
    if n < p + 1 {
        return Err(EngineError::new(format!("A fit of degree {degree} needs at least {} observations.", p + 1)));
    }
    let (sx, sy) = (unit_shift(x), unit_shift(y));
    let z: Vec<f64> = x.iter().map(|v| ldexp(*v, sx)).collect();
    let w: Vec<f64> = y.iter().map(|v| ldexp(*v, sy)).collect();
    let (z_min, z_max) = z.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    let distinct = || EngineError::new(format!("A fit of degree {degree} needs at least {p} different values of the predictor."));
    if z_min == z_max {
        return Err(distinct());
    }
    // The polynomial is fitted in u = (z − c)/2^e, centred and scaled exactly in double-double, so
    // x far from 0 (a million off, say) does not make its powers nearly collinear; it spans the
    // same curves as 1, z, …, z^d.
    let centre = Centre::new(z_min, z_max);
    let columns: Vec<Vec<Dd>> = (0..=degree).map(|k| z.iter().map(|v| centre.u(*v).powi(k)).collect()).collect();
    let mut fit = least_squares(&columns, &w, None);
    if fit.aliased.iter().any(|a| *a) {
        return Err(distinct());
    }
    // A flat response is its own constant exactly: the other coefficients are 0, not rounding.
    let flat = w.iter().all(|&v| v == w[0]);
    if flat {
        fit.sse = 0.0;
        fit.sst = 0.0;
        fit.sequential.iter_mut().for_each(|ss| *ss = 0.0);
        fit.fitted.iter_mut().for_each(|f| *f = w[0]);
        fit.residuals.iter_mut().for_each(|r| *r = 0.0);
    }

    // An error within (8ε)² of the total is the doubles' rounding of points on the curve.
    let on_curve = |sse: f64| if sse <= ROUNDING * fit.sst { 0.0 } else { sse };
    let sse = on_curve(fit.sse);
    let df_error = (n - p) as f64;
    let mse = sse / df_error;
    let s = mse.sqrt();
    let back = |v: f64, shift: i32| finite(ldexp(v, shift));
    let squares = |v: f64| back(v, -2 * sy);

    // Each coefficient of z^k, and its variance factor, as the fit at the combination of u's
    // powers that z^k's coefficient is: b_k = Σ_{j≥k} a_j·C(j, k)·(−c)^(j−k)·2^(−je).
    let coefficients = (0..=degree)
        .map(|k| {
            let (b, h) = fit.predict(&centre.coefficient_row(k, degree));
            let b = if flat { if k == 0 { w[0] } else { 0.0 } } else { b };
            let se = s * h.sqrt();
            let shift = k as i32 * sx - sy;
            let t = (se > 0.0).then(|| b / se).and_then(finite);
            Coefficient { power: k, coef: back(b, shift), se: back(se, shift), t, p: t.map(|t| t_two_sided(t, df_error)) }
        })
        .collect();

    // The analysis of variance, its regression the terms' sequential sums of squares.
    let ss_regression: f64 = fit.sequential[1..].iter().sum();
    let ms_regression = ss_regression / degree as f64;
    let (f_regression, p_regression) = if mse > 0.0 {
        let f = ms_regression / mse;
        (finite(f), finite(f).map(|f| f_sf(f, degree as f64, df_error)))
    } else {
        (None, None)
    };
    let regression =
        AnovaLine { df: degree as f64, ss: squares(ss_regression), ms: squares(ms_regression), f: f_regression, p: p_regression };
    let error = AnovaLine { df: df_error, ss: squares(sse), ms: squares(mse), f: None, p: None };
    let total = AnovaLine { df: (n - 1) as f64, ss: squares(fit.sst), ms: None, f: None, p: None };
    let sequential = (1..=degree as usize)
        .map(|k| {
            let ss = fit.sequential[k];
            let sse_k = on_curve(sse + fit.sequential[k + 1..].iter().sum::<f64>());
            let df_k = (n - k - 1) as f64;
            let (f, p) = if sse_k > 0.0 {
                let f = ss / (sse_k / df_k);
                (finite(f), finite(f).map(|f| f_sf(f, 1.0, df_k)))
            } else {
                (None, None)
            };
            AnovaLine { df: 1.0, ss: squares(ss), ms: squares(ss), f, p }
        })
        .collect();

    let (r_squared, r_squared_adj) =
        if fit.sst > 0.0 { (Some(1.0 - sse / fit.sst), Some(1.0 - mse / (fit.sst / (n - 1) as f64))) } else { (None, None) };
    let fixed = fit.leverage.iter().any(|h| 1.0 - h <= LEVERAGE_ONE);
    let press_scaled = (!fixed)
        .then(|| if sse == 0.0 { 0.0 } else { fit.residuals.iter().zip(&fit.leverage).map(|(e, h)| (e / (1.0 - h)).powi(2)).sum::<f64>() });
    let r_squared_pred = press_scaled.filter(|_| fit.sst > 0.0).map(|press| 1.0 - press / fit.sst);
    let press = press_scaled.and_then(squares);

    // The bands and predictions.
    let t_value = -t_quantile((1.0 - input.confidence) / 2.0, df_error);
    let fit_at = |zx: f64, extrapolated: bool| -> FitAt {
        let (value, h) = fit.predict(&centre.powers(zx, degree));
        let value = if flat { w[0] } else { value };
        let se_fit = s * h.sqrt();
        let (ci, pi) = (t_value * se_fit, t_value * s * (1.0 + h).sqrt());
        let y_back = |v: f64| back(v, -sy);
        FitAt {
            x: ldexp(zx, -sx),
            fit: y_back(value),
            se_fit: y_back(se_fit),
            ci_lower: y_back(value - ci),
            ci_upper: y_back(value + ci),
            pi_lower: y_back(value - pi),
            pi_upper: y_back(value + pi),
            extrapolated,
        }
    };
    let curve = (0..CURVE_POINTS).map(|k| fit_at(z_min + (z_max - z_min) * k as f64 / (CURVE_POINTS - 1) as f64, false)).collect();
    let (x_min, x_max) = (ldexp(z_min, -sx), ldexp(z_max, -sx));
    let predictions = input
        .predict
        .iter()
        .map(|&x0| {
            let zx = ldexp(x0, sx);
            let mut at = fit_at(zx, x0 < x_min || x0 > x_max);
            at.x = x0;
            at
        })
        .collect();

    // Each observation's residual, and the unusual ones.
    let standardized: Vec<Option<f64>> = fit
        .residuals
        .iter()
        .zip(&fit.leverage)
        .map(|(e, h)| (s > 0.0 && 1.0 - h > LEVERAGE_ONE).then(|| e / (s * (1.0 - h).sqrt())).and_then(finite))
        .collect();
    let high_leverage = (3.0 * p as f64 / n as f64).min(0.99);
    let mut unusual = Vec::new();
    for i in 0..n {
        let large_residual = standardized[i].is_some_and(|r| r.abs() > 2.0);
        let unusual_x = fit.leverage[i] > high_leverage;
        if large_residual || unusual_x {
            unusual.push(Unusual {
                row: input.rows.get(i).copied().unwrap_or(i + 1),
                x: x[i],
                y: y[i],
                fit: back(fit.fitted[i], -sy),
                residual: back(fit.residuals[i], -sy),
                standardized: standardized[i],
                large_residual,
                unusual_x,
            });
        }
    }

    Ok(FittedLineOutput {
        n,
        degree,
        confidence: input.confidence,
        t_value,
        coefficients,
        s: back(s, -sy),
        r_squared,
        r_squared_adj,
        r_squared_pred,
        press,
        regression,
        error,
        total,
        sequential,
        x_min,
        x_max,
        curve,
        predictions,
        fits: fit.fitted.iter().map(|v| back(*v, -sy)).collect(),
        residuals: fit.residuals.iter().map(|v| back(*v, -sy)).collect(),
        standardized,
        leverage: fit.leverage.clone(),
        unusual,
    })
}
