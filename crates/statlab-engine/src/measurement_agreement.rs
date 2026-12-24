//! Stat › Dominant-Cause Tools › Measurement agreement plot (P5): two readings of each part (the
//! same gauge twice, or two gauges or operators), the second plotted against the first about the
//! line where they would agree, as Keki and Adi Bhote's World Class Quality (2nd ed., AMACOM, 2000)
//! checks a gauge before a dominant-cause search.
//!
//! Each pair turned onto the line of agreement gives u = (x₁ + x₂)/√2 along it and v = (x₂ − x₁)/√2
//! across it, in the readings' units. The band that encloses every point, as Bhote draws it, is
//! Δp = max u − min u = √2·(range of the pairs' averages) long and Δm = max v − min v = (range of
//! the differences)/√2 wide; the band of ±3 standard deviations is Δp = 6·s_u and Δm = 6·s_v
//! (s_v = s_d/√2). Bhote asks for Δp/Δm of 6 or more. The measurement's standard deviation is
//! σ_m = s_d/√2, the parts' σ_p = √(s_ā² − σ_m²/2) (0 when negative), and σ_m's share of a single
//! reading's √(σ_p² + σ_m²). The bias between the readings is the mean difference d̄ with the paired
//! t test and interval.
//!
//! The readings are worked as departures from the first reading, every sum correctly rounded
//! (`fsum`), so the Show-code Python (statlab-report's `scripts/measurement_agreement.rs`) gives
//! the same numbers; scripts/references/agreementTolerance.py holds the engine to mpmath at 40
//! digits and the Learn article's tubes.

use serde::{Deserialize, Serialize};
use statlab_core::scipy::{t_quantile, t_upper_tail};
use statlab_core::sum::fsum;

use crate::EngineError;

/// The most parts a plot takes.
pub const MOST_PARTS: usize = 10_000;

fn range_choice() -> String {
    "range".to_owned()
}

fn level_default() -> f64 {
    0.95
}

fn guide_default() -> f64 {
    6.0
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgreementInput {
    pub first: Vec<f64>,
    pub second: Vec<f64>,
    /// The band: "range" (enclosing every point) or "sd" (±3 standard deviations).
    #[serde(default = "range_choice")]
    pub band: String,
    #[serde(default = "level_default")]
    pub level: f64,
    /// The least ratio of Δp to Δm that passes.
    #[serde(default = "guide_default")]
    pub guide: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgreementOutput {
    pub n: usize,
    pub mean_first: f64,
    pub mean_second: f64,
    /// The pairs' averages and differences (second − first): their smallest and largest.
    pub average_low: f64,
    pub average_high: f64,
    pub difference_low: f64,
    pub difference_high: f64,
    /// The band enclosing every point: Δp, Δm and their ratio.
    pub range_p: f64,
    pub range_m: f64,
    pub range_ratio: Option<f64>,
    /// The band of ±3 standard deviations.
    pub sd_p: f64,
    pub sd_m: f64,
    pub sd_ratio: Option<f64>,
    /// The band chosen, its Δp, Δm and ratio, and whether the ratio reaches the guide.
    pub band: String,
    pub delta_p: f64,
    pub delta_m: f64,
    pub ratio: Option<f64>,
    pub guide: f64,
    pub passes: bool,
    /// The band's corners along (u) and across (v) the line of agreement.
    pub u_low: f64,
    pub u_high: f64,
    pub v_low: f64,
    pub v_high: f64,
    /// The standard deviations of the measurement, of the parts and of a single reading, and the
    /// measurement's share of the last.
    pub sigma_m: f64,
    pub sigma_p: f64,
    pub sigma_total: f64,
    pub share_m: Option<f64>,
    /// The bias: the mean difference with its paired t test and interval.
    pub bias: f64,
    pub sd_difference: f64,
    pub se: f64,
    pub df: f64,
    pub t: Option<f64>,
    pub p: Option<f64>,
    pub level: f64,
    pub bias_lower: Option<f64>,
    pub bias_upper: Option<f64>,
}

fn mean(values: &[f64]) -> f64 {
    fsum(values.iter().copied()) / values.len() as f64
}

/// The sample standard deviation.
fn sd(values: &[f64]) -> f64 {
    let m = mean(values);
    (fsum(values.iter().map(|v| (v - m) * (v - m))) / (values.len() - 1) as f64).sqrt()
}

fn low(values: &[f64]) -> f64 {
    values.iter().copied().fold(f64::INFINITY, f64::min)
}

fn high(values: &[f64]) -> f64 {
    values.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}

pub fn measurement_agreement(input: &AgreementInput) -> Result<AgreementOutput, EngineError> {
    let n = input.first.len();
    if input.second.len() != n {
        return Err(EngineError::new("A measurement agreement plot needs two readings of each part."));
    }
    if n < 3 {
        return Err(EngineError::new("A measurement agreement plot needs at least 3 parts read twice."));
    }
    if n > MOST_PARTS {
        return Err(EngineError::new(format!("A measurement agreement plot takes at most {MOST_PARTS} parts.")));
    }
    if input.first.iter().chain(&input.second).any(|v| !v.is_finite() || v.abs() > 1e150) {
        return Err(EngineError::new("A measurement agreement plot needs finite readings no larger than 1e150 in size."));
    }
    if input.band != "range" && input.band != "sd" {
        return Err(EngineError::new("A measurement agreement plot's band encloses every point or spans 6 standard deviations."));
    }
    if !(input.level > 0.0 && input.level < 1.0) {
        return Err(EngineError::new("The confidence level must be between 0 and 100%."));
    }
    if !(input.guide.is_finite() && input.guide > 0.0) {
        return Err(EngineError::new("The guide for the ratio must be a number above 0."));
    }
    let origin = input.first[0];
    let a: Vec<f64> = input.first.iter().map(|x| x - origin).collect();
    let b: Vec<f64> = input.second.iter().map(|x| x - origin).collect();
    let averages: Vec<f64> = a.iter().zip(&b).map(|(x, y)| (x + y) / 2.0).collect();
    let differences: Vec<f64> = input.first.iter().zip(&input.second).map(|(x, y)| y - x).collect();
    let root2 = std::f64::consts::SQRT_2;
    let (average_low, average_high) = (low(&averages), high(&averages));
    let (difference_low, difference_high) = (low(&differences), high(&differences));
    let range_p = root2 * (average_high - average_low);
    let range_m = (difference_high - difference_low) / root2;
    let ratio = |p: f64, m: f64| (m > 0.0).then(|| p / m);
    let s_average = sd(&averages);
    let s_difference = sd(&differences);
    let sd_p = 6.0 * root2 * s_average;
    let sd_m = 6.0 * s_difference / root2;
    let (range_ratio, sd_ratio) = (ratio(range_p, range_m), ratio(sd_p, sd_m));
    let mean_average = mean(&averages);
    let bias = mean(&differences);
    let (delta_p, delta_m, chosen, u_low, u_high, v_low, v_high) = if input.band == "range" {
        (range_p, range_m, range_ratio, root2 * average_low, root2 * average_high, difference_low / root2, difference_high / root2)
    } else {
        let (u, v) = (root2 * mean_average, bias / root2);
        (sd_p, sd_m, sd_ratio, u - sd_p / 2.0, u + sd_p / 2.0, v - sd_m / 2.0, v + sd_m / 2.0)
    };
    // The corners along the line are in departures from the first reading: put back its √2·x₁.
    let (u_low, u_high) = (u_low + root2 * origin, u_high + root2 * origin);
    let sigma_m = s_difference / root2;
    let sigma_p = (s_average * s_average - sigma_m * sigma_m / 2.0).max(0.0).sqrt();
    let sigma_total = (sigma_p * sigma_p + sigma_m * sigma_m).sqrt();
    let df = (n - 1) as f64;
    let se = s_difference / (n as f64).sqrt();
    let t = (se > 0.0).then(|| bias / se);
    let p = t.map(|t| 2.0 * t_upper_tail(t.abs(), df));
    let half = (se > 0.0).then(|| -t_quantile((1.0 - input.level) / 2.0, df) * se);
    Ok(AgreementOutput {
        n,
        mean_first: origin + mean(&a),
        mean_second: origin + mean(&b),
        average_low: origin + average_low,
        average_high: origin + average_high,
        difference_low,
        difference_high,
        range_p,
        range_m,
        range_ratio,
        sd_p,
        sd_m,
        sd_ratio,
        band: input.band.clone(),
        delta_p,
        delta_m,
        ratio: chosen,
        guide: input.guide,
        // With no spread across the line at all the readings agree exactly: that passes if the parts differ.
        passes: chosen.map_or(delta_p > 0.0, |r| r >= input.guide),
        u_low,
        u_high,
        v_low,
        v_high,
        sigma_m,
        sigma_p,
        sigma_total,
        share_m: (sigma_total > 0.0).then(|| sigma_m / sigma_total),
        bias,
        sd_difference: s_difference,
        se,
        df,
        t,
        p,
        level: input.level,
        bias_lower: half.map(|h| bias - h),
        bias_upper: half.map(|h| bias + h),
    })
}
