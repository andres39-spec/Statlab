//! The time-weighted control charts (P8a): the moving average, EWMA and CUSUM charts of subgroup
//! means (or of individual values, subgroups of one), each point weighing the subgroups before it,
//! so a small, lasting shift of the mean shows sooner than on a Shewhart chart.
//!
//! - **The target** μ₀ is the one given, or the mean of every value; **σ**, the process's standard
//!   deviation, is the one given, or estimated within subgroups (the pooled standard deviation over
//!   c4, Sbar or Rbar, as `control_charts.rs`'s `within_sigma`), or for individual values the
//!   average moving range of two over d2(2).
//! - **Moving average** of span w: Mᵢ, the mean of the subgroup means x̄ⱼ of the last w subgroups
//!   with values (fewer at the start), with limits μ₀ ± L·σ·√(Σ 1/nⱼ)/wᵢ.
//! - **EWMA** of weight λ: zᵢ = λx̄ᵢ + (1 − λ)zᵢ₋₁ from z₀ = μ₀, with the exact limits
//!   μ₀ ± L·√Var(zᵢ), Var(zᵢ) = λ²σ²/nᵢ + (1 − λ)²Var(zᵢ₋₁) from 0, which for subgroups of one size
//!   n is σ²/n·λ/(2 − λ)·(1 − (1 − λ)^2i) (Montgomery, Introduction to Statistical Quality Control,
//!   section 9.2) and tends to the e-Handbook's limits (section 6.3.2.4).
//! - **CUSUM**, tabular, of reference value k and decision interval h, both in standard deviations
//!   of a subgroup mean: with Zᵢ = (x̄ᵢ − μ₀)/(σ/√nᵢ), the upper sum Sᴴᵢ = max(0, Sᴴᵢ₋₁ + Zᵢ − k) and
//!   the lower Sᴸᵢ = max(0, Sᴸᵢ₋₁ − Zᵢ − k) from 0 (Montgomery, section 9.1). With subgroups of one
//!   size the sums are drawn in the data's units, times σ/√n, against ±h·σ/√n; with sizes that
//!   differ, in standard deviations against ±h. A sum past h signals; the shift is taken to have
//!   started after the last period the sum was 0, and the new mean is estimated as
//!   μ₀ ± (K + Sᵢ/Nᵢ), K = k·σ/√n, Sᵢ and Nᵢ the sum and the number of periods it has been above 0.
//!
//! A subgroup with no values leaves a gap: it is skipped, and the next one carries on from the last.

use serde::{Deserialize, Serialize};
use statlab_core::constants::range_constants;
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::control_charts::within_sigma;

/// The most subgroups a chart takes.
pub const MOST_SUBGROUPS: usize = 100_000;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeWeightedInput {
    /// "moving-average", "ewma" or "cusum".
    pub chart: String,
    /// Each subgroup's values, missing ones as null.
    pub subgroups: Vec<Vec<Option<f64>>>,
    /// μ₀, if given.
    pub target: Option<f64>,
    /// σ, if given.
    pub sigma: Option<f64>,
    /// How σ is estimated within subgroups: "pooled", "sbar" or "rbar".
    #[serde(default = "pooled")]
    pub sigma_method: String,
    /// The moving average's span.
    #[serde(default)]
    pub span: Option<usize>,
    /// The EWMA's weight.
    #[serde(default)]
    pub lambda: Option<f64>,
    /// L: the moving average's and the EWMA's limits are this many standard deviations out.
    #[serde(default)]
    pub width: Option<f64>,
    /// The CUSUM's reference value k and decision interval h.
    #[serde(default)]
    pub k: Option<f64>,
    #[serde(default)]
    pub h: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shift {
    /// The point that signalled, and the first point of the run that led to it.
    pub signal: usize,
    pub start: usize,
    /// The new mean the sum points to.
    pub mean: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeWeightedOutput {
    pub chart: String,
    /// Subgroups, those with values, values and missing values.
    pub subgroups: usize,
    pub plotted: usize,
    pub observed: usize,
    pub missing: usize,
    /// Each subgroup's size (values present) and mean.
    pub sizes: Vec<usize>,
    pub means: Vec<Option<f64>>,
    /// Whether every subgroup has one value.
    pub individuals: bool,
    pub target: f64,
    pub target_given: bool,
    pub sigma: f64,
    pub sigma_given: bool,
    /// The plotted statistic: Mᵢ, zᵢ or the upper CUSUM; the lower CUSUM, drawn below 0, for the CUSUM.
    pub points: Vec<Option<f64>>,
    pub lower_points: Option<Vec<Option<f64>>>,
    pub center: f64,
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
    /// The points past their limits (the CUSUM's upper or lower sum past h).
    pub outside: Vec<usize>,
    pub outside_lower: Vec<usize>,
    /// For the CUSUM: whether the sums are in standard deviations, and the first upward and
    /// downward signals.
    pub standardized: bool,
    pub upward: Option<Shift>,
    pub downward: Option<Shift>,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

fn mean(values: &[f64]) -> f64 {
    fsum(values.iter().copied()) / values.len() as f64
}

fn pooled() -> String {
    "pooled".to_owned()
}

pub fn time_weighted(input: &TimeWeightedInput) -> Result<TimeWeightedOutput, EngineError> {
    let chart = input.chart.as_str();
    if !["moving-average", "ewma", "cusum"].contains(&chart) {
        return Err(EngineError::new("The chart is a moving average, EWMA or CUSUM chart."));
    }
    if input.subgroups.len() > MOST_SUBGROUPS {
        return Err(EngineError::new(format!("A chart takes at most {MOST_SUBGROUPS} subgroups.")));
    }
    let groups: Vec<Vec<f64>> = input.subgroups.iter().map(|g| g.iter().flatten().copied().collect()).collect();
    if groups.iter().flatten().any(|v| !v.is_finite()) {
        return Err(EngineError::new("A value is too large to chart."));
    }
    let total: usize = input.subgroups.iter().map(Vec::len).sum();
    let observed: usize = groups.iter().map(Vec::len).sum();
    let sizes: Vec<usize> = groups.iter().map(Vec::len).collect();
    let present: Vec<usize> = (0..groups.len()).filter(|&i| sizes[i] > 0).collect();
    if present.len() < 2 {
        return Err(EngineError::new("A time-weighted chart needs at least two subgroups with values."));
    }
    let means: Vec<Option<f64>> = groups.iter().map(|g| (!g.is_empty()).then(|| mean(g))).collect();
    if means.iter().flatten().any(|m| !m.is_finite()) {
        return Err(EngineError::new("A value is too large to chart."));
    }
    let individuals = sizes.iter().all(|&n| n <= 1);
    let all: Vec<f64> = groups.concat();
    let (target, target_given) = match input.target {
        Some(t) if t.is_finite() => (t, true),
        Some(_) => return Err(EngineError::new("The target is not a number.")),
        None => (mean(&all), false),
    };
    if !target.is_finite() {
        return Err(EngineError::new("A value is too large to chart."));
    }
    let (sigma, sigma_given) = match input.sigma {
        Some(s) if s > 0.0 && s.is_finite() => (s, true),
        Some(_) => return Err(EngineError::new("The standard deviation must be above 0.")),
        None if individuals => {
            // The average moving range of consecutive values, each range within two subgroups in a row.
            let mut ranges = Vec::new();
            for i in 1..groups.len() {
                if let (Some(a), Some(b)) = (groups[i - 1].first(), groups[i].first()) {
                    ranges.push((b - a).abs());
                }
            }
            if ranges.is_empty() {
                return Err(EngineError::new("The moving ranges need two values in a row."));
            }
            (mean(&ranges) / range_constants(2).0, false)
        }
        None => {
            if !["pooled", "sbar", "rbar"].contains(&input.sigma_method.as_str()) {
                return Err(EngineError::new("σ is estimated by the pooled standard deviation, Sbar or Rbar."));
            }
            (within_sigma(&groups, &input.sigma_method)?, false)
        }
    };
    if !(sigma.is_finite() && sigma > 0.0) {
        return Err(EngineError::new(
            "The data show no variation within subgroups to set the limits by; give the process standard deviation.",
        ));
    }
    let count = groups.len();
    let (mut points, mut lower, mut upper) = (vec![None; count], vec![None; count], vec![None; count]);
    let (mut outside, mut outside_lower) = (Vec::new(), Vec::new());
    let mut lower_points = None;
    let (mut standardized, mut upward, mut downward) = (false, None, None);
    let mut center = target;
    match chart {
        "moving-average" => {
            let span = input.span.unwrap_or(3);
            let width = input.width.unwrap_or(3.0);
            if !(2..=100).contains(&span) || !(width > 0.0 && width.is_finite()) {
                return Err(EngineError::new("The span is 2 to 100 subgroups, and the limits' width above 0."));
            }
            for (p, &i) in present.iter().enumerate() {
                let window = &present[p.saturating_sub(span - 1)..=p];
                let w = window.len() as f64;
                let m = fsum(window.iter().map(|&j| means[j].unwrap_or(0.0))) / w;
                let spread = width * sigma * fsum(window.iter().map(|&j| 1.0 / sizes[j] as f64)).sqrt() / w;
                points[i] = finite(m);
                (lower[i], upper[i]) = (finite(target - spread), finite(target + spread));
            }
        }
        "ewma" => {
            let lambda = input.lambda.unwrap_or(0.2);
            let width = input.width.unwrap_or(3.0);
            if !(lambda > 0.0 && lambda <= 1.0) || !(width > 0.0 && width.is_finite()) {
                return Err(EngineError::new("The weight is above 0 and at most 1, and the limits' width above 0."));
            }
            // Var(z) is carried in units of σ², so σ near 1e±200 neither overflows nor underflows.
            let (mut z, mut var) = (target, 0.0);
            for &i in &present {
                let x = means[i].unwrap_or(0.0);
                // λx̄ + (1 − λ)z, written as z + λ(x̄ − z) so a weight of 1 gives x̄ exactly.
                z += lambda * (x - z);
                let keep = 1.0 - lambda;
                var = lambda * lambda / sizes[i] as f64 + keep * keep * var;
                let spread = width * sigma * var.sqrt();
                points[i] = finite(z);
                (lower[i], upper[i]) = (finite(target - spread), finite(target + spread));
            }
        }
        _ => {
            let k = input.k.unwrap_or(0.5);
            let h = input.h.unwrap_or(4.0);
            if !(k >= 0.0 && k.is_finite()) || !(h > 0.0 && h.is_finite()) {
                return Err(EngineError::new("The reference value is 0 or more, and the decision interval above 0."));
            }
            let first = sizes[present[0]];
            standardized = present.iter().any(|&i| sizes[i] != first);
            let unit = if standardized { 1.0 } else { sigma / (first as f64).sqrt() };
            let mut lows = vec![None; count];
            let (mut high_sum, mut low_sum, mut high_run, mut low_run) = (0.0_f64, 0.0_f64, 0_usize, 0_usize);
            for (p, &i) in present.iter().enumerate() {
                let z = (means[i].unwrap_or(0.0) - target) / (sigma / (sizes[i] as f64).sqrt());
                high_sum = (high_sum + z - k).max(0.0);
                low_sum = (low_sum - z - k).max(0.0);
                high_run = if high_sum > 0.0 { high_run + 1 } else { 0 };
                low_run = if low_sum > 0.0 { low_run + 1 } else { 0 };
                points[i] = finite(high_sum * unit);
                lows[i] = finite(-low_sum * unit);
                (lower[i], upper[i]) = (finite(-h * unit), finite(h * unit));
                let shift = |sum: f64, run: usize, sign: f64| Shift {
                    signal: i,
                    start: present[p + 1 - run],
                    mean: (!standardized).then(|| finite(target + sign * (k * unit + sum * unit / run as f64))).flatten(),
                };
                if high_sum > h {
                    outside.push(i);
                    if upward.is_none() {
                        upward = Some(shift(high_sum, high_run, 1.0));
                    }
                }
                if low_sum > h {
                    outside_lower.push(i);
                    if downward.is_none() {
                        downward = Some(shift(low_sum, low_run, -1.0));
                    }
                }
            }
            lower_points = Some(lows);
            center = 0.0;
        }
    }
    if chart != "cusum" {
        for &i in &present {
            if let (Some(p), Some(lo), Some(hi)) = (points[i], lower[i], upper[i])
                && (p > hi || p < lo)
            {
                outside.push(i);
            }
        }
    }
    Ok(TimeWeightedOutput {
        chart: chart.to_owned(),
        subgroups: count,
        plotted: present.len(),
        observed,
        missing: total - observed,
        sizes,
        means,
        individuals,
        target,
        target_given,
        sigma,
        sigma_given,
        points,
        lower_points,
        center,
        lower,
        upper,
        outside,
        outside_lower,
        standardized,
        upward,
        downward,
    })
}
