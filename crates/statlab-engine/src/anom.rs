//! Stat › ANOVA › Analysis of means: each level's mean (or each sample's proportion or count)
//! against decision limits about the overall mean, so a point beyond them differs from the overall
//! mean at the chosen α. The methods follow common quality software's help, with the exact critical values of
//! Nelson (1983) wherever it uses a bound:
//!
//! - Normal data, one factor: the level means ȳᵢ about the overall mean ȳ, with limits
//!   ȳ ± h·S·√((N − nᵢ)/(N·nᵢ)), S the pooled standard deviation on N − k degrees of freedom. With
//!   equal sizes h is the exact critical value of the analysis of means, the upper α point of the
//!   largest |ȳᵢ − ȳ| over its standard error (statlab-core's `anom`), as common quality software's help takes it
//!   from Nelson's tables for α from 0.001 to 0.1; with two levels it is Student's t(α/2), exact
//!   at any sizes; with unequal sizes and more levels, Šidák's t((1 − (1 − α)^(1/k))/2), as
//!   common quality software's, a little wide.
//! - Normal data, two factors (a × b levels, n values in each combination): each factor's level
//!   means with limits ± h·√(MSE·(a − 1)/(a·b·n)), h exact for a levels on the error's ab(n − 1)
//!   degrees of freedom; and the interaction effects ȳᵢⱼ − ȳᵢ. − ȳ.ⱼ + ȳ about 0 with limits
//!   ± h·√(MSE·(a − 1)(b − 1)/(a·b·n)), h Šidák's t over b, a or ab effects as common quality software's help
//!   says (when a factor has two levels, the effects come in pairs of opposite sign), and over one
//!   when both have two, where the four effects are one up to their signs, so t(α/2) is exact.
//! - Binomial data (k samples of n each): the proportions xᵢ/n about p̄ with limits
//!   p̄ ± h·√(p̄(1 − p̄)/n)·√((k − 1)/k), within 0 and 1; Poisson data (k counts): the counts about
//!   their mean c̄, with limits c̄ ± h·√c̄·√((k − 1)/k), at least 0. Both take h for a known σ,
//!   ν = ∞, by the normal approximation; common quality software's help takes Bonferroni's z(α/(2k)) there, which
//!   gives wider limits than the exact value.
//!
//! Sums are taken about a rounded mean and corrected, as One-way ANOVA's are (`anova.rs`).

use serde::{Deserialize, Serialize};
use statlab_core::anom::anom_isf;
use statlab_core::pymath::ldexp;
use statlab_core::scipy::t_quantile;
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::anova::{Centred, centred, shifted, unit_shift};
use crate::descriptive::present;

/// The most levels or samples a chart takes.
pub const MOST_POINTS: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Distribution {
    Normal,
    Binomial,
    Poisson,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AnomInput {
    pub distribution: Distribution,
    pub alpha: f64,
    /// Normal data with one factor: each level's values; a missing one is null.
    #[serde(default)]
    pub levels: Option<Vec<Vec<Option<f64>>>>,
    /// Normal data with two factors: the values of each combination, by the first factor's level
    /// and then the second's.
    #[serde(default)]
    pub cells: Option<Vec<Vec<Vec<Option<f64>>>>>,
    /// Binomial or Poisson data: each sample's count.
    #[serde(default)]
    pub counts: Option<Vec<Option<f64>>>,
    /// Binomial data: the size of every sample.
    #[serde(default)]
    pub size: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AnomChart {
    /// `levels` (one factor), `factor1`, `factor2`, `interaction` (two factors) or `samples`.
    pub effect: &'static str,
    pub points: Vec<Option<f64>>,
    /// How many values each point averages (normal data).
    #[serde(rename = "N")]
    pub n: Vec<usize>,
    pub center: f64,
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
    /// The critical value and how it was found: `exact` or `sidak`.
    pub h: f64,
    pub method: &'static str,
    /// Whether each point is beyond its limits.
    pub outside: Vec<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AnomOutput {
    pub charts: Vec<AnomChart>,
    #[serde(rename = "N")]
    pub n: usize,
    /// The pooled standard deviation and its degrees of freedom (normal data).
    #[serde(rename = "S")]
    pub s: Option<f64>,
    #[serde(rename = "DF")]
    pub df: Option<usize>,
    /// Whether the normal approximation's rule of thumb holds: n·p̄ and n·(1 − p̄) above 5, or a
    /// mean count of at least 5.
    pub approximation: Option<bool>,
}

/// Šidák's t for m effects: t with tail (1 − (1 − α)^(1/m))/2 on ν degrees of freedom.
fn sidak(alpha: f64, m: usize, nu: f64) -> f64 {
    let tail = -((-alpha).ln_1p() / m as f64).exp_m1() / 2.0;
    -t_quantile(tail, nu)
}

/// The mean of the values, as `centred` keeps it: the rounded mean plus its correction.
fn exact_mean(c: &Centred) -> f64 {
    c.mean + c.correction
}

fn chart(
    effect: &'static str,
    points: Vec<Option<f64>>,
    n: Vec<usize>,
    center: f64,
    half: Vec<f64>,
    h: f64,
    method: &'static str,
) -> AnomChart {
    let lower: Vec<Option<f64>> = half.iter().map(|w| w.is_finite().then(|| center - h * w)).collect();
    let upper: Vec<Option<f64>> = half.iter().map(|w| w.is_finite().then(|| center + h * w)).collect();
    clipped(effect, points, n, center, lower, upper, h, method)
}

#[allow(clippy::too_many_arguments)]
fn clipped(
    effect: &'static str,
    points: Vec<Option<f64>>,
    n: Vec<usize>,
    center: f64,
    lower: Vec<Option<f64>>,
    upper: Vec<Option<f64>>,
    h: f64,
    method: &'static str,
) -> AnomChart {
    let outside = points
        .iter()
        .zip(lower.iter().zip(&upper))
        .map(|(point, (lo, hi))| match point {
            Some(p) => lo.is_some_and(|lo| *p < lo) || hi.is_some_and(|hi| *p > hi),
            None => false,
        })
        .collect();
    AnomChart { effect, points, n, center, lower, upper, h, method, outside }
}

fn check_alpha(alpha: f64) -> Result<(), EngineError> {
    if alpha > 0.0 && alpha < 1.0 { Ok(()) } else { Err(EngineError::new("The significance level must be between 0 and 1.")) }
}

fn check_finite(values: &[f64]) -> Result<(), EngineError> {
    if values.iter().all(|v| v.is_finite()) { Ok(()) } else { Err(EngineError::new("A value is too large to analyze.")) }
}

fn one_factor(levels: &[Vec<Option<f64>>], alpha: f64) -> Result<AnomOutput, EngineError> {
    let data: Vec<Vec<f64>> = levels.iter().map(|values| present(values)).collect();
    check_finite(&data.concat())?;
    let summaries: Vec<Centred> = data.iter().map(|values| centred(values)).collect();
    let present_levels: Vec<usize> = (0..data.len()).filter(|&i| summaries[i].n > 0).collect();
    let k = present_levels.len();
    if k < 2 {
        return Err(EngineError::new("Analysis of means needs at least two levels with values."));
    }
    if levels.len() > MOST_POINTS {
        return Err(EngineError::new(format!("Analysis of means takes at most {MOST_POINTS} levels.")));
    }
    let everything: Vec<f64> = present_levels.iter().flat_map(|&i| data[i].iter().copied()).collect();
    let total = centred(&everything);
    let big_n = total.n;
    if big_n <= k {
        return Err(EngineError::new("Analysis of means needs a level with at least two values, to estimate the spread."));
    }
    let df = big_n - k;
    let s = (fsum(present_levels.iter().map(|&i| summaries[i].ss)) / df as f64).sqrt();
    let sizes: Vec<usize> = summaries.iter().map(|c| c.n).collect();
    let balanced = present_levels.iter().all(|&i| sizes[i] == sizes[present_levels[0]]);
    let (h, method) = if balanced || k == 2 { (anom_isf(alpha, k, df as f64), "exact") } else { (sidak(alpha, k, df as f64), "sidak") };
    let nf = big_n as f64;
    let half: Vec<f64> = sizes.iter().map(|&n| if n == 0 { f64::NAN } else { s * ((nf - n as f64) / (nf * n as f64)).sqrt() }).collect();
    let points: Vec<Option<f64>> = summaries.iter().map(|c| (c.n > 0).then(|| exact_mean(c))).collect();
    let center = exact_mean(&total);
    Ok(AnomOutput {
        charts: vec![chart("levels", points, sizes, center, half, h, method)],
        n: big_n,
        s: Some(s),
        df: Some(df),
        approximation: None,
    })
}

fn two_factors(cells: &[Vec<Vec<Option<f64>>>], alpha: f64) -> Result<AnomOutput, EngineError> {
    let a = cells.len();
    let b = cells.first().map_or(0, Vec::len);
    if a < 2 || b < 2 || cells.iter().any(|row| row.len() != b) {
        return Err(EngineError::new("Analysis of means with two factors needs at least two levels of each."));
    }
    if a > MOST_POINTS || b > MOST_POINTS || a * b > MOST_POINTS {
        return Err(EngineError::new(format!("Analysis of means takes at most {MOST_POINTS} combinations of levels.")));
    }
    let data: Vec<Vec<Vec<f64>>> = cells.iter().map(|row| row.iter().map(|values| present(values)).collect()).collect();
    check_finite(&data.concat().concat())?;
    let n = data[0][0].len();
    if data.iter().flatten().any(|values| values.len() != n) {
        return Err(EngineError::new(
            "Analysis of means with two factors needs the same number of values in every combination of their levels.",
        ));
    }
    if n < 2 {
        return Err(EngineError::new("Analysis of means with two factors needs at least two values in each combination of levels."));
    }
    let summaries: Vec<Vec<Centred>> = data.iter().map(|row| row.iter().map(|values| centred(values)).collect()).collect();
    let total = centred(&data.concat().concat());
    let grand = exact_mean(&total);
    let df = a * b * (n - 1);
    let mse = fsum(summaries.iter().flatten().map(|c| c.ss)) / df as f64;
    let cell_mean = |i: usize, j: usize| exact_mean(&summaries[i][j]);
    // The factors' level means, as means of their cells' means (equal sizes), taken as deviations
    // from the overall mean so they keep their digits.
    let row_mean: Vec<f64> = (0..a).map(|i| grand + fsum((0..b).map(|j| cell_mean(i, j) - grand)) / b as f64).collect();
    let column_mean: Vec<f64> = (0..b).map(|j| grand + fsum((0..a).map(|i| cell_mean(i, j) - grand)) / a as f64).collect();
    let (af, bf, nf) = (a as f64, b as f64, n as f64);
    let nu = df as f64;
    let factor1 = chart(
        "factor1",
        row_mean.iter().map(|&m| Some(m)).collect(),
        vec![b * n; a],
        grand,
        vec![(mse * (af - 1.0) / (af * bf * nf)).sqrt(); a],
        anom_isf(alpha, a, nu),
        "exact",
    );
    let factor2 = chart(
        "factor2",
        column_mean.iter().map(|&m| Some(m)).collect(),
        vec![a * n; b],
        grand,
        vec![(mse * (bf - 1.0) / (af * bf * nf)).sqrt(); b],
        anom_isf(alpha, b, nu),
        "exact",
    );
    let effects: Vec<Option<f64>> = (0..a)
        .flat_map(|i| {
            let (row_mean, column_mean) = (&row_mean, &column_mean);
            (0..b).map(move |j| Some((cell_mean(i, j) - row_mean[i]) - (column_mean[j] - grand)))
        })
        .collect();
    let (m, method) = match (a, b) {
        (2, 2) => (1, "exact"),
        (2, _) => (b, "sidak"),
        (_, 2) => (a, "sidak"),
        _ => (a * b, "sidak"),
    };
    let h = if m == 1 { -t_quantile(alpha / 2.0, nu) } else { sidak(alpha, m, nu) };
    let interaction =
        chart("interaction", effects, vec![n; a * b], 0.0, vec![(mse * (af - 1.0) * (bf - 1.0) / (af * bf * nf)).sqrt(); a * b], h, method);
    Ok(AnomOutput { charts: vec![factor1, factor2, interaction], n: total.n, s: Some(mse.sqrt()), df: Some(df), approximation: None })
}

/// Counts must be whole and at least 0 (and at most the sample size for binomial data).
fn counts_of(counts: &[Option<f64>], most: Option<f64>) -> Result<Vec<Option<f64>>, EngineError> {
    for count in counts.iter().flatten().filter(|v| !v.is_nan()) {
        if *count < 0.0 || count.fract() != 0.0 || !count.is_finite() {
            return Err(EngineError::new("Counts must be whole numbers, at least 0."));
        }
        if most.is_some_and(|most| *count > most) {
            return Err(EngineError::new("A count is larger than the sample size."));
        }
    }
    let kept: Vec<Option<f64>> = counts.iter().map(|count| count.filter(|v| !v.is_nan())).collect();
    let k = kept.iter().flatten().count();
    if k < 2 {
        return Err(EngineError::new("Analysis of means needs at least two samples."));
    }
    if counts.len() > MOST_POINTS {
        return Err(EngineError::new(format!("Analysis of means takes at most {MOST_POINTS} samples.")));
    }
    Ok(kept)
}

fn attributes(input: &AnomInput, alpha: f64) -> Result<AnomOutput, EngineError> {
    let Some(counts) = &input.counts else { return Err(EngineError::new("The input has no counts.")) };
    let binomial = input.distribution == Distribution::Binomial;
    let size = if binomial {
        match input.size {
            Some(size) if size >= 1.0 && size.fract() == 0.0 && size.is_finite() => Some(size),
            _ => return Err(EngineError::new("The sample size must be a whole number, at least 1.")),
        }
    } else {
        None
    };
    let counts = counts_of(counts, size)?;
    let present: Vec<f64> = counts.iter().flatten().copied().collect();
    let k = present.len();
    let kf = k as f64;
    let mean = fsum(present.iter().copied()) / kf;
    let h = anom_isf(alpha, k, f64::INFINITY);
    let shrink = ((kf - 1.0) / kf).sqrt();
    let per_point = |half: f64| vec![half; counts.len()];
    let (points, center, half, approximation, low, high) = match size {
        Some(n) => {
            let pbar = mean / n;
            let points = counts.iter().map(|count| count.map(|c| c / n)).collect();
            let half = (pbar * (1.0 - pbar) / n).sqrt() * shrink;
            (points, pbar, per_point(half), n * pbar > 5.0 && n * (1.0 - pbar) > 5.0, Some(0.0), Some(1.0))
        }
        None => (counts.clone(), mean, per_point(mean.sqrt() * shrink), mean >= 5.0, Some(0.0), None),
    };
    let lower = half.iter().map(|w| Some(low.map_or(center - h * w, |low: f64| (center - h * w).max(low)))).collect();
    let upper = half.iter().map(|w| Some(high.map_or(center + h * w, |high: f64| (center + h * w).min(high)))).collect();
    let n = vec![size.map_or(1, |n| n as usize); counts.len()];
    Ok(AnomOutput {
        charts: vec![clipped("samples", points, n, center, lower, upper, h, "exact")],
        n: k,
        s: None,
        df: None,
        approximation: Some(approximation),
    })
}

pub fn analysis_of_means(input: &AnomInput) -> Result<AnomOutput, EngineError> {
    check_alpha(input.alpha)?;
    match input.distribution {
        // Values past 2¹²⁸ or below 2⁻¹²⁸ in size are worked in units of a power of two
        // (`anova::unit_shift`), so their squares neither overflow nor underflow.
        Distribution::Normal => {
            let output = match (&input.levels, &input.cells) {
                (Some(levels), None) => {
                    let shift = unit_shift(levels.iter().flatten().flatten());
                    (shift, one_factor(&shifted(levels, shift), input.alpha))
                }
                (None, Some(cells)) => {
                    let shift = unit_shift(cells.iter().flatten().flatten().flatten());
                    (shift, two_factors(&cells.iter().map(|row| shifted(row, shift)).collect::<Vec<_>>(), input.alpha))
                }
                _ => return Err(EngineError::new("Normal data come as levels or as cells of two factors.")),
            };
            let (shift, mut output) = (output.0, output.1?);
            if shift != 0 {
                let back = |v: &mut f64| *v = ldexp(*v, -shift);
                for chart in &mut output.charts {
                    chart.points.iter_mut().chain(chart.lower.iter_mut()).chain(chart.upper.iter_mut()).flatten().for_each(back);
                    back(&mut chart.center);
                }
                output.s.iter_mut().for_each(back);
            }
            Ok(output)
        }
        _ => attributes(input, input.alpha),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidaks_tail_for_one_effect_is_half_alpha() {
        assert!((sidak(0.05, 1, 10.0) - 2.228_138_851_986_274).abs() < 1e-14);
    }
}
