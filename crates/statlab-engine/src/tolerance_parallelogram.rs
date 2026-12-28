//! Stat › Dominant-Cause Tools › Realistic tolerance parallelogram (P5): pairs of a cause X and an
//! output Y with the output's specification, Y fitted on X by least squares, two lines parallel to
//! the fit at ± h, and the stretch of X over which the whole band stays within the specification:
//! the realistic tolerance for the cause, as Keki and Adi Bhote's World Class Quality (2nd ed.,
//! AMACOM, 2000) sets it once a dominant cause is found, and as Juran's Quality Handbook (5th ed.,
//! 1999) sets a tolerance through a regression.
//!
//! The band's half-width h is k·s (k = 3 by default, s the residual standard deviation on n − 2
//! degrees of freedom), the largest residual in size (the lines drawn to enclose every point, as
//! Bhote draws them), or the 95% prediction interval's half-width at the mean of X,
//! t(1 − α/2, n − 2)·s·√(1 + 1/n), where it is narrowest. With a rising line the lower band line
//! meets the lower specification limit at X = x̄ + (LSL + h − ȳ)/b and the upper line the upper
//! limit at X = x̄ + (USL − h − ȳ)/b; with a falling line the limits swap ends. When the band is
//! wider than the specification no X keeps it inside; when the line is flat, every X or none does.
//!
//! The pairs are worked as departures from the first pair, every sum correctly rounded (`fsum`),
//! so the Show-code Python (statlab-report's `scripts/tolerance_parallelogram.rs`) gives the same
//! numbers; scripts/references/agreementTolerance.py holds the engine to mpmath at 40 digits and
//! the Learn article's plating study.

use serde::{Deserialize, Serialize};
use statlab_core::scipy::{t_quantile, t_upper_tail};
use statlab_core::sum::fsum;

use crate::EngineError;

/// The most pairs a parallelogram takes.
pub const MOST_PAIRS: usize = 10_000;

fn sigma_choice() -> String {
    "sigma".to_owned()
}

fn k_default() -> f64 {
    3.0
}

fn level_default() -> f64 {
    0.95
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParallelogramInput {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    #[serde(default)]
    pub lsl: Option<f64>,
    #[serde(default)]
    pub usl: Option<f64>,
    /// The band: "sigma" (k residual standard deviations), "enclose" (the largest residual) or
    /// "prediction" (the prediction interval's half-width at the mean of X).
    #[serde(default = "sigma_choice")]
    pub band: String,
    #[serde(default = "k_default")]
    pub k: f64,
    #[serde(default = "level_default")]
    pub level: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParallelogramOutput {
    pub n: usize,
    pub x_mean: f64,
    pub y_mean: f64,
    pub x_min: f64,
    pub x_max: f64,
    pub slope: f64,
    pub intercept: f64,
    pub s: f64,
    pub r_sq: Option<f64>,
    pub se_slope: f64,
    pub t_slope: Option<f64>,
    pub p_slope: Option<f64>,
    pub df: f64,
    pub max_residual: f64,
    pub band: String,
    /// The band's half-width, and the multiple of s it is.
    pub half: f64,
    pub multiplier: Option<f64>,
    pub lsl: Option<f64>,
    pub usl: Option<f64>,
    /// The realistic tolerance for X, each end with the limit that sets it ("lsl" or "usl"); an end
    /// is none where the specification has no limit to set it or the line is flat.
    pub low: Option<f64>,
    pub high: Option<f64>,
    pub low_from: Option<String>,
    pub high_from: Option<String>,
    /// Whether some X keeps the whole band within the specification.
    pub fits: bool,
    /// The share of the specification's width the band takes, with both limits.
    pub band_share: Option<f64>,
}

fn mean(values: &[f64]) -> f64 {
    fsum(values.iter().copied()) / values.len() as f64
}

pub fn tolerance_parallelogram(input: &ParallelogramInput) -> Result<ParallelogramOutput, EngineError> {
    let n = input.x.len();
    if input.y.len() != n {
        return Err(EngineError::new("A realistic tolerance parallelogram needs an output for each value of the cause."));
    }
    if n < 3 {
        return Err(EngineError::new("A realistic tolerance parallelogram needs at least 3 pairs."));
    }
    if n > MOST_PAIRS {
        return Err(EngineError::new(format!("A realistic tolerance parallelogram takes at most {MOST_PAIRS} pairs.")));
    }
    let limits = input.lsl.iter().chain(&input.usl);
    if input.x.iter().chain(&input.y).chain(limits).any(|v| !v.is_finite() || v.abs() > 1e150) {
        return Err(EngineError::new("A realistic tolerance parallelogram needs finite values no larger than 1e150 in size."));
    }
    if input.lsl.is_none() && input.usl.is_none() {
        return Err(EngineError::new("A realistic tolerance parallelogram needs the output's lower or upper specification limit."));
    }
    if let (Some(lsl), Some(usl)) = (input.lsl, input.usl)
        && lsl >= usl
    {
        return Err(EngineError::new("The lower specification limit must be below the upper one."));
    }
    match input.band.as_str() {
        "sigma" if !(input.k.is_finite() && input.k > 0.0) => {
            return Err(EngineError::new("The band's number of standard deviations must be above 0."));
        }
        "prediction" if !(input.level > 0.0 && input.level < 1.0) => {
            return Err(EngineError::new("The confidence level must be between 0 and 100%."));
        }
        "sigma" | "enclose" | "prediction" => {}
        _ => {
            return Err(EngineError::new(
                "A realistic tolerance parallelogram's band is k standard deviations, the largest residual or a prediction interval.",
            ));
        }
    }
    let (x0, y0) = (input.x[0], input.y[0]);
    let dx: Vec<f64> = input.x.iter().map(|x| x - x0).collect();
    let dy: Vec<f64> = input.y.iter().map(|y| y - y0).collect();
    let (mx, my) = (mean(&dx), mean(&dy));
    let cx: Vec<f64> = dx.iter().map(|v| v - mx).collect();
    let cy: Vec<f64> = dy.iter().map(|v| v - my).collect();
    let sxx = fsum(cx.iter().map(|v| v * v));
    if sxx == 0.0 {
        return Err(EngineError::new("A realistic tolerance parallelogram needs the cause to take more than one value."));
    }
    let sxy = fsum(cx.iter().zip(&cy).map(|(a, b)| a * b));
    let syy = fsum(cy.iter().map(|v| v * v));
    let slope = sxy / sxx;
    let residuals: Vec<f64> = cx.iter().zip(&cy).map(|(a, b)| b - slope * a).collect();
    let sse = fsum(residuals.iter().map(|r| r * r));
    let df = (n - 2) as f64;
    let s = (sse / df).sqrt();
    let (x_mean, y_mean) = (x0 + mx, y0 + my);
    let max_residual = residuals.iter().fold(0.0f64, |m, r| m.max(r.abs()));
    let se_slope = s / sxx.sqrt();
    let t_slope = (se_slope > 0.0).then(|| slope / se_slope);
    let (half, multiplier) = match input.band.as_str() {
        "sigma" => (input.k * s, Some(input.k)),
        "enclose" => (max_residual, None),
        _ => {
            let t = -t_quantile((1.0 - input.level) / 2.0, df);
            let factor = t * (1.0 + 1.0 / n as f64).sqrt();
            (factor * s, Some(factor))
        }
    };
    // Where the band's lines meet the limits: X = x̄ + (limit ∓ h − ȳ)/b.
    let at = |limit: f64, toward: f64| x0 + mx + ((limit - y0) - my + toward) / slope;
    let (mut low, mut high, mut low_from, mut high_from) = (None, None, None, None);
    let fits;
    if slope == 0.0 {
        fits = input.lsl.is_none_or(|lsl| y_mean - half >= lsl) && input.usl.is_none_or(|usl| y_mean + half <= usl);
    } else {
        let from_lsl = input.lsl.map(|lsl| at(lsl, half));
        let from_usl = input.usl.map(|usl| at(usl, -half));
        let name = |text: &str| Some(text.to_owned());
        if slope > 0.0 {
            (low, low_from) = (from_lsl, from_lsl.and(name("lsl")));
            (high, high_from) = (from_usl, from_usl.and(name("usl")));
        } else {
            (low, low_from) = (from_usl, from_usl.and(name("usl")));
            (high, high_from) = (from_lsl, from_lsl.and(name("lsl")));
        }
        fits = match (low, high) {
            (Some(low), Some(high)) => low <= high,
            _ => true,
        };
    }
    let band_share = input.lsl.zip(input.usl).map(|(lsl, usl)| 2.0 * half / (usl - lsl));
    Ok(ParallelogramOutput {
        n,
        x_mean,
        y_mean,
        x_min: input.x.iter().copied().fold(f64::INFINITY, f64::min),
        x_max: input.x.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        slope,
        intercept: y0 + my - slope * (x0 + mx),
        s,
        r_sq: (syy > 0.0).then(|| 1.0 - sse / syy),
        se_slope,
        t_slope,
        p_slope: t_slope.map(|t| 2.0 * t_upper_tail(t.abs(), df)),
        df,
        max_residual,
        band: input.band.clone(),
        half,
        multiplier,
        lsl: input.lsl,
        usl: input.usl,
        low,
        high,
        low_from,
        high_from,
        fits,
        band_share,
    })
}
