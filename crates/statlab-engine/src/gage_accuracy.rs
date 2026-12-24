//! Stat › Quality Tools › Gage Study › Gage linearity and bias, and Type 1 gage study: how far a
//! gage's readings sit from the true value (its bias), and whether that bias changes over the
//! range it measures (its linearity), by the methods common quality software's help describes.
//!
//! - Gage linearity and bias: reference parts of known value, each read several times. Each
//!   reading's bias is the reading less its part's reference value; the biases are regressed on the
//!   reference values by least squares (the slope tested against 0 is the linearity test), each
//!   reference's average bias is tested against 0 by a 1-sample t test on its own readings, and the
//!   average bias of every reading by the pooled repeatability (the readings' standard deviation
//!   about their own reference's mean). With the process variation (6σ of the process) the slope
//!   gives the linearity |b|·PV and %linearity 100|b|, and each bias its %bias 100|bias|/PV.
//! - Type 1 gage study: one reference part read many times by one operator. Cg = (K/100·T)/(L·s) and
//!   Cgk = (K/200·T − |bias|)/(L/2·s) compare the gage's spread, and its spread and bias, with a
//!   share K of the tolerance T (20% and L = 6 standard deviations by default), and the bias is
//!   tested against 0 by a 1-sample t test.
//!
//! A reading less its reference is worked in decimal from the values as they are written and
//! rounded once (24.981 − 24.98 is 0.001, as on paper), so a reading equal to its reference in the
//! worksheet has a bias of exactly 0; the means are taken in two passes (`anova::centred`), and values past 2¹²⁸
//! or below 2⁻¹²⁸ in size are worked in units of a power of two. The Show-code Python (statlab-report's
//! `scripts/gage_accuracy.rs`) computes the same with NumPy and SciPy, and
//! scripts/references/gageAccuracy.py holds the engine to mpmath at 40 digits and the Learn
//! articles' worked examples.

use serde::{Deserialize, Serialize};
use statlab_core::pymath::ldexp;
use statlab_core::scipy::{t_quantile, t_upper_tail};
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::anova::{Centred, centred, unit_shift};
use crate::emp::patnaik_df;
use crate::gage::{MOST_MEASUREMENTS, d2_star};

/// The points of the regression line's confidence band, from the smallest reference to the largest.
pub const BAND_POINTS: usize = 21;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinearityInput {
    /// Each reading's reference value.
    pub references: Vec<f64>,
    pub readings: Vec<f64>,
    /// The process variation, 6 times the process's standard deviation, for %linearity and %bias.
    #[serde(default)]
    pub variation: Option<f64>,
    /// How the repeatability behind the bias tests is estimated: "range", each reference's range
    /// over Duncan's d₂* with Patnaik's degrees of freedom (the AIAG manual's method), or "sd",
    /// each reference's standard deviation.
    #[serde(default = "default_method")]
    pub method: String,
}

fn default_method() -> String {
    "range".to_owned()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinearityFit {
    pub intercept: f64,
    pub slope: f64,
    pub se_intercept: f64,
    pub se_slope: f64,
    pub t_intercept: Option<f64>,
    pub t_slope: Option<f64>,
    pub p_intercept: Option<f64>,
    pub p_slope: Option<f64>,
    pub s: f64,
    /// None when every bias is the same.
    pub r_squared: Option<f64>,
    pub df: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BiasLevel {
    pub reference: f64,
    pub n: usize,
    pub bias: f64,
    /// The repeatability at this reference: its range over d₂*(1, m), or its standard deviation;
    /// None with a single reading.
    pub sd: Option<f64>,
    /// Its degrees of freedom: Patnaik's for a range, m − 1 for a standard deviation.
    pub df: Option<f64>,
    /// None with a single reading or no scatter.
    pub t: Option<f64>,
    pub p: Option<f64>,
    pub percent_bias: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AverageBias {
    pub bias: f64,
    /// "range" (R̄ over d₂*(g, m), every reference read m times) or "sd" (the pooled standard
    /// deviation, which the range method falls back to when the references were read unequally).
    pub method: &'static str,
    /// The repeatability; None when no reference was read twice.
    pub sd: Option<f64>,
    pub df: f64,
    pub t: Option<f64>,
    pub p: Option<f64>,
    pub percent_bias: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BandPoint {
    pub reference: f64,
    pub fit: f64,
    pub lower: f64,
    pub upper: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinearityOutput {
    pub n: usize,
    /// "range" or "sd", as asked.
    pub method: &'static str,
    pub fit: LinearityFit,
    pub levels: Vec<BiasLevel>,
    pub average: AverageBias,
    pub band: Vec<BandPoint>,
    pub linearity: Option<f64>,
    pub percent_linearity: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Type1Input {
    pub values: Vec<f64>,
    /// The reference part's value.
    pub reference: f64,
    /// The tolerance's width (the upper less the lower specification limit).
    pub tolerance: f64,
    /// The share of the tolerance the gage may take, in percent.
    #[serde(default = "default_percent")]
    pub percent: f64,
    /// How many standard deviations the gage's spread is taken as.
    #[serde(default = "default_multiplier")]
    pub multiplier: f64,
    #[serde(default)]
    pub resolution: Option<f64>,
}

fn default_percent() -> f64 {
    20.0
}

fn default_multiplier() -> f64 {
    6.0
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Type1Output {
    pub n: usize,
    pub mean: f64,
    pub sd: f64,
    pub bias: f64,
    pub df: usize,
    pub t: Option<f64>,
    pub p: Option<f64>,
    pub cg: Option<f64>,
    pub cgk: Option<f64>,
    pub percent_repeatability: Option<f64>,
    /// None when Cgk is 0 or below.
    pub percent_repeatability_bias: Option<f64>,
    /// The reference ∓ K/200·T, the band the readings should keep to.
    pub lower: f64,
    pub upper: f64,
    pub min: f64,
    pub max: f64,
    pub percent_resolution: Option<f64>,
}

/// P(|T| > |t|) on ν degrees of freedom.
fn two_sided(t: f64, nu: f64) -> f64 {
    (2.0 * t_upper_tail(t.abs(), nu)).min(1.0)
}

/// Σ(x − x̄)(y − ȳ) about the exact means: the products of the deviations from the rounded means,
/// less the share their sums leave.
fn cross(dx: &[f64], dy: &[f64]) -> f64 {
    let n = dx.len() as f64;
    fsum(dx.iter().zip(dy).map(|(a, b)| a * b)) - fsum(dx.iter().copied()) * fsum(dy.iter().copied()) / n
}

/// A finite value's shortest digits (those that read back as the same double, as Python's `repr`
/// writes them) and their power of ten: x = digits × 10^exponent.
pub(crate) fn written(x: f64) -> (i128, i32) {
    if x == 0.0 {
        return (0, 0);
    }
    let text = format!("{x:e}");
    let (mantissa, power) = text.split_once('e').unwrap_or((&text, "0"));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits: i128 = format!("{whole}{fraction}").parse().unwrap_or(0);
    (digits, power.parse::<i32>().unwrap_or(0) - fraction.len() as i32)
}

/// a − b worked in decimal from the values as they are written, then rounded once, so 24.981 −
/// 24.98 is 0.001 as on paper rather than the doubles' 0.0010000000000012; when the two are too
/// many powers of ten apart to align in 128 bits, the doubles' own difference.
pub fn decimal_difference(a: f64, b: f64) -> f64 {
    let ((da, ea), (db, eb)) = (written(a), written(b));
    let base = ea.min(eb);
    let (ga, gb) = ((ea - base) as u32, (eb - base) as u32);
    if ga > 20 || gb > 20 {
        return a - b;
    }
    let difference = da * 10i128.pow(ga) - db * 10i128.pow(gb);
    format!("{difference}e{base}").parse().unwrap_or(a - b)
}

fn checked(value: f64) -> Option<f64> {
    value.is_finite().then_some(value)
}

pub fn gage_linearity(input: &LinearityInput) -> Result<LinearityOutput, EngineError> {
    let n = input.readings.len();
    if input.references.len() != n {
        return Err(EngineError::new("Every reading needs its reference value."));
    }
    if n > MOST_MEASUREMENTS {
        return Err(EngineError::new(format!("A gage linearity study takes at most {MOST_MEASUREMENTS} measurements.")));
    }
    if input.references.iter().chain(&input.readings).any(|v| !v.is_finite()) {
        return Err(EngineError::new("A gage linearity study needs finite reference values and readings."));
    }
    let mut distinct: Vec<f64> = input.references.clone();
    distinct.sort_by(f64::total_cmp);
    distinct.dedup();
    if distinct.len() < 2 || n < 3 {
        return Err(EngineError::new("A gage linearity study needs at least 2 reference values and 3 readings."));
    }
    if let Some(variation) = input.variation
        && !(variation.is_finite() && variation > 0.0)
    {
        return Err(EngineError::new("The process variation must be a number above 0."));
    }
    let by_range = match input.method.as_str() {
        "range" => true,
        "sd" => false,
        _ => return Err(EngineError::new("The method must be \"range\" or \"sd\".")),
    };
    let biases: Vec<f64> =
        input.readings.iter().zip(&input.references).map(|(reading, reference)| decimal_difference(*reading, *reference)).collect();
    if biases.iter().any(|b| !b.is_finite()) {
        return Err(EngineError::new("A reading less its reference value is past the largest number."));
    }
    let (sx, sy) = (unit_shift(&input.references), unit_shift(&biases));
    let x: Vec<f64> = input.references.iter().map(|&v| ldexp(v, sx)).collect();
    let y: Vec<f64> = biases.iter().map(|&v| ldexp(v, sy)).collect();
    let mut out = linearity_in_units(&x, &y, by_range);
    // Back to the data's units: biases by 2^−sy, references by 2^−sx, the slope by their ratio.
    let ys = |v: &mut f64| *v = ldexp(*v, -sy);
    let xs = |v: &mut f64| *v = ldexp(*v, -sx);
    let slope_back = |v: &mut f64| *v = ldexp(*v, sx - sy);
    let fit = &mut out.fit;
    for v in [&mut fit.intercept, &mut fit.se_intercept, &mut fit.s] {
        ys(v);
    }
    slope_back(&mut fit.slope);
    slope_back(&mut fit.se_slope);
    if !fit.slope.is_finite() {
        // No slope in the data's units (references a subnormal apart), so no test of it.
        (fit.t_slope, fit.p_slope) = (None, None);
    }
    for level in &mut out.levels {
        xs(&mut level.reference);
        ys(&mut level.bias);
        level.sd.iter_mut().for_each(ys);
    }
    ys(&mut out.average.bias);
    out.average.sd.iter_mut().for_each(ys);
    for point in &mut out.band {
        xs(&mut point.reference);
        for v in [&mut point.fit, &mut point.lower, &mut point.upper] {
            ys(v);
        }
    }
    if let Some(variation) = input.variation {
        out.linearity = checked(out.fit.slope.abs() * variation);
        out.percent_linearity = checked(100.0 * out.fit.slope.abs());
        for level in &mut out.levels {
            level.percent_bias = checked(100.0 * level.bias.abs() / variation);
        }
        out.average.percent_bias = checked(100.0 * out.average.bias.abs() / variation);
    }
    Ok(out)
}

fn linearity_in_units(x: &[f64], y: &[f64], by_range: bool) -> LinearityOutput {
    let n = x.len();
    let nf = n as f64;
    let Centred { mean: xbar, ss: sxx, .. } = centred(x);
    let Centred { mean: ybar, ss: syy, .. } = centred(y);
    let dx: Vec<f64> = x.iter().map(|v| v - xbar).collect();
    let dy: Vec<f64> = y.iter().map(|v| v - ybar).collect();
    let b = cross(&dx, &dy) / sxx;
    let a = ybar - b * xbar;
    let residuals: Vec<f64> = dx.iter().zip(&dy).map(|(dx, dy)| dy - b * dx).collect();
    let sum = fsum(residuals.iter().copied());
    let mut sse = (fsum(residuals.iter().map(|e| e * e)) - sum * sum / nf).max(0.0);
    if sse <= (8.0 * f64::EPSILON).powi(2) * syy {
        sse = 0.0; // biases on a line, to the doubles' rounding
    }
    let df = n - 2;
    let s = (sse / df as f64).sqrt();
    let se_b = s / sxx.sqrt();
    let se_a = s * (1.0 / nf + xbar * xbar / sxx).sqrt();
    let test = |estimate: f64, se: f64| {
        if se > 0.0 {
            let t = estimate / se;
            (Some(t), Some(two_sided(t, df as f64)))
        } else {
            (None, None)
        }
    };
    let (t_intercept, p_intercept) = test(a, se_a);
    let (t_slope, p_slope) = test(b, se_b);
    let fit = LinearityFit {
        intercept: a,
        slope: b,
        se_intercept: se_a,
        se_slope: se_b,
        t_intercept,
        t_slope,
        p_intercept,
        p_slope,
        s,
        r_squared: (syy > 0.0).then(|| 1.0 - sse / syy),
        df,
    };
    // Each reference value's readings, smallest reference first.
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&i, &j| x[i].total_cmp(&x[j]));
    let mut levels = Vec::new();
    let (mut pooled_ss, mut pooled_df) = (Vec::new(), 0usize);
    // Each reference's range and number of readings, for the range method's average.
    let mut ranges: Vec<(f64, usize)> = Vec::new();
    let mut start = 0;
    while start < n {
        let reference = x[order[start]];
        let end = start + order[start..].iter().take_while(|&&i| x[i] == reference).count();
        let biases: Vec<f64> = order[start..end].iter().map(|&i| y[i]).collect();
        let m = biases.len();
        let Centred { mean, ss, .. } = centred(&biases);
        let mut level = BiasLevel { reference, n: m, bias: mean, sd: None, df: None, t: None, p: None, percent_bias: None };
        if m >= 2 {
            pooled_ss.push(ss);
            pooled_df += m - 1;
            let range = biases.iter().copied().fold(f64::NEG_INFINITY, f64::max) - biases.iter().copied().fold(f64::INFINITY, f64::min);
            ranges.push((range, m));
            let (sd, nu) =
                if by_range { (range / d2_star(1, m), patnaik_df(1, m)) } else { ((ss / (m - 1) as f64).sqrt(), (m - 1) as f64) };
            level.sd = Some(sd);
            level.df = Some(nu);
            if sd > 0.0 {
                let t = mean / (sd / (m as f64).sqrt());
                level.t = Some(t);
                level.p = Some(two_sided(t, nu));
            }
        }
        levels.push(level);
        start = end;
    }
    // The range method's R̄/d₂*(g, m) needs every reference read the same m ≥ 2 times; otherwise
    // the average's repeatability is the pooled standard deviation.
    let common = levels.first().map(|level| level.n).filter(|&m| m >= 2 && levels.iter().all(|level| level.n == m));
    let mut average = AverageBias { bias: ybar, method: "sd", sd: None, df: pooled_df as f64, t: None, p: None, percent_bias: None };
    let estimate = match common.filter(|_| by_range) {
        Some(m) => {
            let g = ranges.len();
            let r_bar = fsum(ranges.iter().map(|&(r, _)| r)) / g as f64;
            average.method = "range";
            Some((r_bar / d2_star(g, m), patnaik_df(g, m)))
        }
        None => (pooled_df > 0).then(|| ((fsum(pooled_ss.iter().copied()) / pooled_df as f64).sqrt(), pooled_df as f64)),
    };
    if let Some((sr, nu)) = estimate {
        average.sd = Some(sr);
        average.df = nu;
        if sr > 0.0 {
            let t = ybar / (sr / nf.sqrt());
            average.t = Some(t);
            average.p = Some(two_sided(t, nu));
        }
    }
    // The 95% confidence band of the line, at 21 points across the references.
    let q = t_quantile(0.975, df as f64);
    let (lo, hi) = (x[order[0]], x[order[n - 1]]);
    let band = (0..BAND_POINTS)
        .map(|k| {
            let step = (hi - lo) * k as f64 / (BAND_POINTS - 1) as f64;
            let d = (lo - xbar) + step;
            let fitted = ybar + b * d;
            let half = q * s * (1.0 / nf + d * d / sxx).sqrt();
            BandPoint { reference: lo + step, fit: fitted, lower: fitted - half, upper: fitted + half }
        })
        .collect();
    let method = if by_range { "range" } else { "sd" };
    LinearityOutput { n, method, fit, levels, average, band, linearity: None, percent_linearity: None }
}

pub fn gage_type1(input: &Type1Input) -> Result<Type1Output, EngineError> {
    let n = input.values.len();
    if n < 2 {
        return Err(EngineError::new("A type 1 gage study needs at least 2 measurements."));
    }
    if n > MOST_MEASUREMENTS {
        return Err(EngineError::new(format!("A type 1 gage study takes at most {MOST_MEASUREMENTS} measurements.")));
    }
    if input.values.iter().any(|v| !v.is_finite()) || !input.reference.is_finite() {
        return Err(EngineError::new("A type 1 gage study needs finite measurements and a finite reference value."));
    }
    let (tolerance, percent, multiplier) = (input.tolerance, input.percent, input.multiplier);
    if !(tolerance.is_finite() && tolerance > 0.0) {
        return Err(EngineError::new("The tolerance must be a number above 0."));
    }
    if !(percent > 0.0 && percent <= 100.0) {
        return Err(EngineError::new("The percentage of the tolerance must be above 0 and at most 100."));
    }
    if !(multiplier.is_finite() && multiplier > 0.0) {
        return Err(EngineError::new("The number of standard deviations must be a number above 0."));
    }
    if let Some(resolution) = input.resolution
        && !(resolution.is_finite() && resolution > 0.0)
    {
        return Err(EngineError::new("The resolution must be a number above 0."));
    }
    let deviations: Vec<f64> = input.values.iter().map(|v| decimal_difference(*v, input.reference)).collect();
    if deviations.iter().any(|d| !d.is_finite()) {
        return Err(EngineError::new("A measurement less the reference value is past the largest number."));
    }
    let shift = unit_shift(&deviations);
    let scaled: Vec<f64> = deviations.iter().map(|&d| ldexp(d, shift)).collect();
    let Centred { mean, ss, .. } = centred(&scaled);
    let bias = ldexp(mean, -shift);
    let sd = ldexp((ss / (n - 1) as f64).sqrt(), -shift);
    let share = percent / 100.0 * tolerance;
    // The readings' own mean, which reference + bias would lose when the reference dwarfs them.
    let value_shift = unit_shift(&input.values);
    let own: Vec<f64> = input.values.iter().map(|&v| ldexp(v, value_shift)).collect();
    let mut out = Type1Output {
        n,
        mean: ldexp(centred(&own).mean, -value_shift),
        sd,
        bias,
        df: n - 1,
        t: None,
        p: None,
        cg: None,
        cgk: None,
        percent_repeatability: None,
        percent_repeatability_bias: None,
        lower: input.reference - share / 2.0,
        upper: input.reference + share / 2.0,
        min: input.values.iter().copied().fold(f64::INFINITY, f64::min),
        max: input.values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        percent_resolution: input.resolution.and_then(|resolution| checked(100.0 * resolution / tolerance)),
    };
    if sd > 0.0 {
        let t = bias / (sd / (n as f64).sqrt());
        out.t = checked(t);
        out.p = out.t.map(|t| two_sided(t, (n - 1) as f64));
        let cg = share / (multiplier * sd);
        let cgk = (share / 2.0 - bias.abs()) / (multiplier / 2.0 * sd);
        out.cg = checked(cg);
        out.cgk = checked(cgk);
        out.percent_repeatability = out.cg.and_then(|cg| checked(percent / cg));
        out.percent_repeatability_bias = out.cgk.filter(|&cgk| cgk > 0.0).and_then(|cgk| checked(percent / cgk));
    }
    Ok(out)
}
