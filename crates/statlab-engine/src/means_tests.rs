//! Stat › Basic Statistics › 1-sample Z, 1-sample t, 2-sample t and Paired t: the tests of means,
//! each with its confidence interval, or the one bound a one-sided alternative gives, from data in
//! columns or from summarized data. The 2-sample t uses Welch-Satterthwaite's degrees of freedom,
//! not truncated, as common quality software reports them, unless the variances are assumed equal; then the
//! pooled standard deviation and n₁ + n₂ − 2. The Show-code Python (statlab-report's
//! `scripts/means_tests.rs`) computes the same with NumPy and SciPy, and
//! scripts/references/meansTests.py holds both to mpmath and the published examples.

use serde::{Deserialize, Serialize};
use statlab_core::moments::mean_sd;
use statlab_core::pymath::normal_inv_cdf;
use statlab_core::scipy::{ndtr, t_quantile, t_upper_tail};

use crate::EngineError;
use crate::descriptive::present;

/// The alternative hypothesis: the mean (or difference) is not, is less than, or is greater than
/// the hypothesized value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Alternative {
    NotEqual,
    Less,
    Greater,
}

/// A sample: a column's values (None for a missing value), or its summary: `n`, `mean` and, but
/// for a 1-sample Z, `stdev`. A struct rather than an untagged enum, which costs the WebAssembly
/// several KB.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sample {
    #[serde(default)]
    pub values: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub n: Option<f64>,
    #[serde(default)]
    pub mean: Option<f64>,
    #[serde(default)]
    pub stdev: Option<f64>,
}

/// 1-sample Z (with `sigma`, the known standard deviation) and 1-sample t (without): one test per
/// sample, or only intervals when there is no hypothesized mean.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OneSampleInput {
    pub samples: Vec<Sample>,
    #[serde(default)]
    pub sigma: Option<f64>,
    pub hypothesized: Option<f64>,
    pub alternative: Alternative,
    pub level: f64,
}

/// 2-sample t: the first sample's mean minus the second's.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TwoSampleInput {
    pub first: Sample,
    pub second: Sample,
    pub hypothesized: f64,
    pub alternative: Alternative,
    pub level: f64,
    pub pooled: bool,
}

/// The summary of paired differences: their number, mean and standard deviation.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifferenceSummary {
    pub n: f64,
    pub mean: f64,
    pub stdev: f64,
}

/// Paired t: the first column minus the second, row by row, or the differences' summary.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairedInput {
    #[serde(default)]
    pub first: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub second: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub summary: Option<DifferenceSummary>,
    pub hypothesized: f64,
    pub alternative: Alternative,
    pub level: f64,
}

/// A sample's statistics; N* is none for summarized data, and NaN (null) marks what cannot be
/// worked out.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SampleStatistics {
    #[serde(rename = "N")]
    pub n: f64,
    #[serde(rename = "N*")]
    pub missing: Option<f64>,
    #[serde(rename = "Mean")]
    pub mean: f64,
    #[serde(rename = "StDev")]
    pub stdev: f64,
    #[serde(rename = "SE Mean")]
    pub se: f64,
}

/// One sample's row of a 1-sample Z or t: its statistics (as `SampleStatistics`, written out
/// rather than flattened, which costs the WebAssembly several KB), interval and test.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OneSampleRow {
    #[serde(rename = "N")]
    pub n: f64,
    #[serde(rename = "N*")]
    pub missing: Option<f64>,
    #[serde(rename = "Mean")]
    pub mean: f64,
    #[serde(rename = "StDev")]
    pub stdev: f64,
    #[serde(rename = "SE Mean")]
    pub se: f64,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub statistic: f64,
    /// None for a Z test.
    pub df: Option<f64>,
    pub p: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OneSampleOutput {
    pub samples: Vec<OneSampleRow>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TwoSampleOutput {
    pub first: SampleStatistics,
    pub second: SampleStatistics,
    pub difference: f64,
    /// The pooled standard deviation, when the variances are assumed equal.
    pub pooled: Option<f64>,
    #[serde(rename = "SE")]
    pub se: f64,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub statistic: f64,
    pub df: f64,
    pub p: f64,
}

/// A paired sample's statistics, over the rows where both columns have a value.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PairStatistics {
    #[serde(rename = "N")]
    pub n: f64,
    #[serde(rename = "Mean")]
    pub mean: f64,
    #[serde(rename = "StDev")]
    pub stdev: f64,
    #[serde(rename = "SE Mean")]
    pub se: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PairedOutput {
    /// None for summarized differences.
    pub first: Option<PairStatistics>,
    pub second: Option<PairStatistics>,
    pub difference: PairStatistics,
    /// The rows left out for a missing value in either column; none for summarized differences.
    pub missing: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub statistic: f64,
    pub df: f64,
    pub p: f64,
}

/// A distribution the statistic follows: the standard normal, or Student's t with ν degrees of
/// freedom.
#[derive(Clone, Copy)]
enum Reference {
    Normal,
    T(f64),
}

impl Reference {
    /// P(X > x), accurate far out in either tail (`stats.norm.sf`, `stats.t.sf`).
    fn sf(self, x: f64) -> f64 {
        match self {
            Reference::Normal => ndtr(-x),
            Reference::T(nu) if x >= 0.0 => t_upper_tail(x, nu),
            Reference::T(nu) => 1.0 - t_upper_tail(-x, nu),
        }
    }

    /// P(X <= x) (`stats.norm.cdf`, `stats.t.cdf`).
    fn cdf(self, x: f64) -> f64 {
        match self {
            Reference::Normal => ndtr(x),
            Reference::T(nu) if x < 0.0 => t_upper_tail(-x, nu),
            Reference::T(nu) => 1.0 - t_upper_tail(x, nu),
        }
    }

    /// The quantile (`stats.norm.ppf`, `stats.t.ppf`).
    fn ppf(self, p: f64) -> f64 {
        match self {
            Reference::Normal => normal_inv_cdf(p),
            Reference::T(nu) => t_quantile(p, nu),
        }
    }

    /// The p-value of a statistic for the alternative.
    fn p_value(self, statistic: f64, alternative: Alternative) -> f64 {
        if statistic.is_nan() {
            return f64::NAN;
        }
        match alternative {
            Alternative::Less => self.cdf(statistic),
            Alternative::Greater => self.sf(statistic),
            Alternative::NotEqual => 2.0 * self.sf(statistic.abs()),
        }
    }

    /// The interval for an estimate with this standard error at a confidence level, or the one
    /// bound of a one-sided alternative.
    fn interval(self, estimate: f64, se: f64, level: f64, alternative: Alternative) -> (Option<f64>, Option<f64>) {
        let alpha = 1.0 - level;
        match alternative {
            Alternative::NotEqual => {
                let half = self.ppf(1.0 - alpha / 2.0) * se;
                (Some(estimate - half), Some(estimate + half))
            }
            Alternative::Less => (None, Some(estimate + self.ppf(1.0 - alpha) * se)),
            Alternative::Greater => (Some(estimate - self.ppf(1.0 - alpha) * se), None),
        }
    }
}

/// NaN unless both ends of an interval could be worked out from a standard error above 0.
fn usable(se: f64) -> bool {
    se > 0.0 && se.is_finite()
}

/// A sample's count, missing values, mean and standard deviation (NaN where it has too few values).
pub(crate) fn statistics_of(sample: &Sample) -> Result<SampleStatistics, EngineError> {
    let (n, missing, mean, stdev) = match sample {
        Sample { values: Some(values), n: None, mean: None, stdev: None } => {
            let data = present(values);
            let (mean, sd) = mean_sd(&data);
            (data.len() as f64, Some((values.len() - data.len()) as f64), mean, sd)
        }
        Sample { values: None, n: Some(n), mean: Some(mean), stdev } => (*n, None, *mean, stdev.unwrap_or(f64::NAN)),
        _ => return Err(EngineError::new("A sample takes either its values or its n, mean and standard deviation.")),
    };
    Ok(SampleStatistics { n, missing, mean, stdev, se: stdev / n.sqrt() })
}

fn check_level(level: f64) -> Result<(), EngineError> {
    if level > 0.0 && level < 1.0 { Ok(()) } else { Err(EngineError::new("The confidence level is not between 0 and 1.")) }
}

/// The mean minus the hypothesized value, from a column's values as the mean of x − h: x − h is
/// exact for x near h, so a mean a few units in the last place from h keeps its digits, where the
/// mean, rounded, minus h would keep only that rounding.
pub(crate) fn centered(sample: &Sample, mean: f64, hypothesized: f64) -> f64 {
    match &sample.values {
        Some(values) => mean_sd(&present(values).iter().map(|x| x - hypothesized).collect::<Vec<_>>()).0,
        None => mean - hypothesized,
    }
}

/// 1-sample Z (`sigma` given) or 1-sample t.
pub fn one_sample(input: &OneSampleInput, z: bool) -> Result<OneSampleOutput, EngineError> {
    check_level(input.level)?;
    if z != input.sigma.is_some() {
        return Err(EngineError::new(if z {
            "A 1-sample Z needs the known standard deviation."
        } else {
            "A 1-sample t takes no known standard deviation."
        }));
    }
    let samples = input
        .samples
        .iter()
        .map(|sample| {
            let statistics = statistics_of(sample)?;
            let (se, reference, df) = match input.sigma {
                Some(sigma) => (sigma / statistics.n.sqrt(), Reference::Normal, None),
                None => (statistics.se, Reference::T(statistics.n - 1.0), Some(statistics.n - 1.0)),
            };
            let enough = usable(se) && statistics.n >= if z { 1.0 } else { 2.0 };
            let (lower, upper) = if enough {
                reference.interval(statistics.mean, se, input.level, input.alternative)
            } else {
                unknown_interval(input.alternative)
            };
            let statistic = match input.hypothesized {
                Some(hypothesized) if enough => centered(sample, statistics.mean, hypothesized) / se,
                _ => f64::NAN,
            };
            let p = reference.p_value(statistic, input.alternative);
            let SampleStatistics { n, missing, mean, stdev, .. } = statistics;
            Ok(OneSampleRow { n, missing, mean, stdev, se, lower, upper, statistic, df, p })
        })
        .collect::<Result<_, EngineError>>()?;
    Ok(OneSampleOutput { samples })
}

/// 2-sample t.
pub fn two_sample(input: &TwoSampleInput) -> Result<TwoSampleOutput, EngineError> {
    check_level(input.level)?;
    let (a, b) = (statistics_of(&input.first)?, statistics_of(&input.second)?);
    let difference = a.mean - b.mean;
    let (pooled, se, df) = if input.pooled {
        let df = a.n + b.n - 2.0;
        let sp = pooled_sd(&a, &b);
        (Some(sp), sp * (1.0 / a.n + 1.0 / b.n).sqrt(), df)
    } else {
        let (se_a, se_b) = (a.stdev / a.n.sqrt(), b.stdev / b.n.sqrt());
        (None, se_a.hypot(se_b), welch_df(se_a, se_b, a.n, b.n))
    };
    let enough = a.n >= 2.0 && b.n >= 2.0 && usable(se);
    let reference = Reference::T(df);
    let (lower, upper) =
        if enough { reference.interval(difference, se, input.level, input.alternative) } else { unknown_interval(input.alternative) };
    let statistic = if enough { (difference - input.hypothesized) / se } else { f64::NAN };
    let p = reference.p_value(statistic, input.alternative);
    Ok(TwoSampleOutput { first: a, second: b, difference, pooled, se, lower, upper, statistic, df, p })
}

/// The pooled standard deviation of two samples, √(((n₁ − 1)s₁² + (n₂ − 1)s₂²)/(n₁ + n₂ − 2)), by
/// `hypot`, so that no standard deviation is squared: squares past 1e154 overflow, and below
/// 1e-162 underflow.
pub(crate) fn pooled_sd(a: &SampleStatistics, b: &SampleStatistics) -> f64 {
    ((a.n - 1.0).sqrt() * a.stdev).hypot((b.n - 1.0).sqrt() * b.stdev) / (a.n + b.n - 2.0).sqrt()
}

/// Welch-Satterthwaite's degrees of freedom from the two standard errors, by each one's share of
/// the variance of the difference, (seᵢ/se)², so that no variance is squared.
pub(crate) fn welch_df(se_a: f64, se_b: f64, na: f64, nb: f64) -> f64 {
    let se = se_a.hypot(se_b);
    let (r, q) = ((se_a / se).powi(2), (se_b / se).powi(2));
    1.0 / (r * r / (na - 1.0) + q * q / (nb - 1.0))
}

/// The ends an interval would have, as unknowns.
fn unknown_interval(alternative: Alternative) -> (Option<f64>, Option<f64>) {
    ((alternative != Alternative::Less).then_some(f64::NAN), (alternative != Alternative::Greater).then_some(f64::NAN))
}

fn pair_statistics(data: &[f64]) -> PairStatistics {
    let n = data.len() as f64;
    let (mean, stdev) = mean_sd(data);
    PairStatistics { n, mean, stdev, se: stdev / n.sqrt() }
}

/// Paired t.
pub fn paired(input: &PairedInput) -> Result<PairedOutput, EngineError> {
    check_level(input.level)?;
    let (first, second, difference, missing, centered) = match (&input.first, &input.second, &input.summary) {
        (Some(first), Some(second), None) => {
            let rows = first.len().max(second.len());
            let mut pairs: (Vec<f64>, Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new(), Vec::new());
            for row in 0..rows {
                let (x, y) = (first.get(row).copied().flatten(), second.get(row).copied().flatten());
                if let (Some(x), Some(y)) = (x.filter(|v| !v.is_nan()), y.filter(|v| !v.is_nan())) {
                    pairs.0.push(x);
                    pairs.1.push(y);
                    pairs.2.push(x - y);
                }
            }
            let missing = (rows - pairs.0.len()) as f64;
            let mut difference = pair_statistics(&pairs.2);
            // Differences the same in decimal (1.1 − 1.0 and 2.2 − 2.1) part in binary by a few
            // units in the last place of the values; a standard deviation no larger than that is
            // rounding, not variation, so it is 0, and there is no test.
            let scale = pairs.0.iter().chain(&pairs.1).fold(0.0_f64, |most, v| most.max(v.abs()));
            if difference.stdev <= 4.0 * f64::EPSILON * scale {
                difference.stdev = 0.0;
                difference.se = 0.0;
            }
            let centered = mean_sd(&pairs.2.iter().map(|d| d - input.hypothesized).collect::<Vec<_>>()).0;
            (Some(pair_statistics(&pairs.0)), Some(pair_statistics(&pairs.1)), difference, Some(missing), centered)
        }
        (None, None, Some(summary)) => {
            let difference =
                PairStatistics { n: summary.n, mean: summary.mean, stdev: summary.stdev, se: summary.stdev / summary.n.sqrt() };
            let centered = difference.mean - input.hypothesized;
            (None, None, difference, None, centered)
        }
        _ => return Err(EngineError::new("A paired t takes either two columns or the differences' summary.")),
    };
    let df = difference.n - 1.0;
    let reference = Reference::T(df);
    let enough = difference.n >= 2.0 && usable(difference.se);
    let (lower, upper) = if enough {
        reference.interval(difference.mean, difference.se, input.level, input.alternative)
    } else {
        unknown_interval(input.alternative)
    };
    let statistic = if enough { centered / difference.se } else { f64::NAN };
    let p = reference.p_value(statistic, input.alternative);
    Ok(PairedOutput { first, second, difference, missing, lower, upper, statistic, df, p })
}
