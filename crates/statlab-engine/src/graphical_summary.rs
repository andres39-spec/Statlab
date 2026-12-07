//! Stat › Basic Statistics › Graphical summary: for each column, the Anderson-Darling normality
//! test, the usual statistics with skewness and kurtosis, confidence intervals for the mean, median
//! and standard deviation, and the histogram and box that go with them. A translation of the Python
//! in src/analyses/graphicalSummary.ts, line by line, with SciPy's `t.ppf` from statlab-core's
//! `t_quantile` (v1's own t inverse loses 2e-11 by 10,000 degrees of freedom), `chi2.ppf` from its
//! distributions and `binom.cdf(k, n, 0.5)` from its `binomial_half_cdfs`.

use serde::ser::SerializeMap;
use serde::{Deserialize, Serialize, Serializer};
use statlab_core::distributions::chi_square_inv;
use statlab_core::moments::mean_sd;
use statlab_core::scipy::{binomial_half_cdfs, kurtosis_unbiased, log_ndtr, skew_unbiased, t_quantile};
use statlab_core::sum::{np_sum, sort_floats};

use crate::EngineError;
use crate::descriptive::present;
use crate::normality::anderson_darling_p;
use crate::parts::{Bins, histogram, quartiles, ten_to, tukey_box};

/// A column the script names, with its values (None for a missing value, nan in the script) and
/// the decimals it is recorded to, which set the narrowest histogram bar.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SummaryColumn {
    pub name: String,
    pub values: Vec<Option<f64>>,
    pub decimals: u32,
}

/// The variables the Python script starts with: `columns` and `decimals`, dicts by name, in order,
/// and `confidence`, as a fraction.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphicalSummaryInput {
    pub columns: Vec<SummaryColumn>,
    pub confidence: f64,
}

/// One column's statistics, under the names the script gives them, in its order; NaN (null in
/// JSON) where one is undefined.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SummaryStats {
    #[serde(rename = "N")]
    pub n: usize,
    #[serde(rename = "N*")]
    pub missing: usize,
    #[serde(rename = "A2")]
    pub a2: f64,
    #[serde(rename = "P")]
    pub p: f64,
    #[serde(rename = "Mean")]
    pub mean: f64,
    #[serde(rename = "StDev")]
    pub stdev: f64,
    #[serde(rename = "Variance")]
    pub variance: f64,
    #[serde(rename = "Skewness")]
    pub skewness: f64,
    #[serde(rename = "Kurtosis")]
    pub kurtosis: f64,
    #[serde(rename = "Minimum")]
    pub minimum: f64,
    #[serde(rename = "Q1")]
    pub q1: f64,
    #[serde(rename = "Median")]
    pub median: f64,
    #[serde(rename = "Q3")]
    pub q3: f64,
    #[serde(rename = "Maximum")]
    pub maximum: f64,
    #[serde(rename = "Mean lower")]
    pub mean_lower: f64,
    #[serde(rename = "Mean upper")]
    pub mean_upper: f64,
    #[serde(rename = "Median lower")]
    pub median_lower: f64,
    #[serde(rename = "Median upper")]
    pub median_upper: f64,
    #[serde(rename = "StDev lower")]
    pub stdev_lower: f64,
    #[serde(rename = "StDev upper")]
    pub stdev_upper: f64,
    #[serde(rename = "Whisker low")]
    pub whisker_low: f64,
    #[serde(rename = "Whisker high")]
    pub whisker_high: f64,
}

/// The script's summary of one column.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SummaryOutput {
    pub stats: SummaryStats,
    /// "<" when the p-value is only a bound.
    pub bound: Option<&'static str>,
    pub outliers: Vec<f64>,
    pub bins: Bins,
}

/// The script's `result`: each column's summary by name, in order. A later column of the same name
/// replaces an earlier one in its place, as in a Python dict.
#[derive(Debug, Clone, PartialEq)]
pub struct GraphicalSummaryOutput(pub Vec<(String, SummaryOutput)>);

impl Serialize for GraphicalSummaryOutput {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (name, summary) in &self.0 {
            map.serialize_entry(name, summary)?;
        }
        map.end()
    }
}

/// A² against a normal with the sample mean and standard deviation, from SciPy's log-probabilities
/// (x in order).
fn anderson_darling(data: &[f64], mean: f64, sd: f64) -> f64 {
    let n = data.len();
    let z: Vec<f64> = data.iter().map(|x| (x - mean) / sd).collect();
    // stats.norm.logcdf(z) + stats.norm.logsf(z[::-1]), logsf(x) being log_ndtr(−x).
    let terms: Vec<f64> = (0..n).map(|k| (2 * (k + 1) - 1) as f64 * (log_ndtr(z[k]) + log_ndtr(-z[n - 1 - k]))).collect();
    -(n as f64) - np_sum(&terms) / n as f64
}

/// The median's interval by nonlinear interpolation between order statistics (Hettmansperger and
/// Sheather, 1986): d is the deepest order statistic whose interval [x(d), x(n−d+1)] still covers
/// the median with the confidence asked for. NaN when even the minimum and maximum cover less.
/// The script calls binom.cdf(d − 1, n, 0.5) for each d; here they come in turn from one sum.
fn median_interval(data: &[f64], level: f64) -> (f64, f64) {
    let n = data.len();
    if n < 2 {
        return (f64::NAN, f64::NAN);
    }
    // coverage(d) = 1 − 2·binom.cdf(d − 1, n, 0.5), for d = 1, 2, …
    let mut cdfs = binomial_half_cdfs(n as u64);
    let mut coverage = move || 1.0 - 2.0 * cdfs.next().unwrap_or(f64::NAN);
    let mut above = coverage();
    if above < level {
        return (f64::NAN, f64::NAN);
    }
    let mut d = 1;
    let mut below = coverage();
    while d < n / 2 && below >= level {
        d += 1;
        (above, below) = (below, coverage());
    }
    let share = (above - level) / (above - below);
    let lam = (n - d) as f64 * share / (d as f64 + (n - 2 * d) as f64 * share);
    (data[d - 1] + lam * (data[d] - data[d - 1]), data[n - d] - lam * (data[n - d] - data[n - d - 1]))
}

fn summarize(values: &[Option<f64>], resolution: f64, confidence: f64) -> Result<SummaryOutput, EngineError> {
    let mut data = present(values);
    sort_floats(&mut data);
    let n = data.len();
    let nan = f64::NAN;
    let mut s = SummaryStats {
        n,
        missing: values.len() - n,
        a2: nan,
        p: nan,
        mean: nan,
        stdev: nan,
        variance: nan,
        skewness: nan,
        kurtosis: nan,
        minimum: nan,
        q1: nan,
        median: nan,
        q3: nan,
        maximum: nan,
        mean_lower: nan,
        mean_upper: nan,
        median_lower: nan,
        median_upper: nan,
        stdev_lower: nan,
        stdev_upper: nan,
        whisker_low: nan,
        whisker_high: nan,
    };
    let bins = histogram(&data, resolution)?;
    if n == 0 {
        return Ok(SummaryOutput { stats: s, bound: None, outliers: Vec::new(), bins });
    }
    let (mean, sd) = mean_sd(&data);
    let (q1, median, q3) = quartiles(&data);
    let whiskers = tukey_box(&data, q1, q3);
    (s.mean, s.stdev, s.variance, s.minimum, s.q1, s.median, s.q3, s.maximum) = (mean, sd, sd * sd, data[0], q1, median, q3, data[n - 1]);
    (s.whisker_low, s.whisker_high) = (whiskers.low, whiskers.high);
    let mut bound = None;
    let alpha = 1.0 - confidence;
    if n >= 2 {
        // Student's t interval for the mean; chi-square interval for the standard deviation.
        let df = (n - 1) as f64;
        let half = t_quantile(1.0 - alpha / 2.0, df) * sd / (n as f64).sqrt();
        (s.mean_lower, s.mean_upper) = (mean - half, mean + half);
        s.stdev_lower = sd * (df / chi_square_inv(1.0 - alpha / 2.0, df).unwrap_or(nan)).sqrt();
        s.stdev_upper = sd * (df / chi_square_inv(alpha / 2.0, df).unwrap_or(nan)).sqrt();
        (s.median_lower, s.median_upper) = median_interval(&data, confidence);
    }
    if n >= 3 && sd > 0.0 {
        // Skewness and kurtosis with the usual small-sample adjustments (G1 and G2).
        s.skewness = skew_unbiased(&data);
        s.kurtosis = if n >= 4 { kurtosis_unbiased(&data) } else { nan };
        s.a2 = anderson_darling(&data, mean, sd);
        (s.p, bound) = anderson_darling_p(s.a2, n);
    }
    Ok(SummaryOutput { stats: s, bound, outliers: whiskers.outliers, bins })
}

pub fn graphical_summary(input: &GraphicalSummaryInput) -> Result<GraphicalSummaryOutput, EngineError> {
    let mut result: Vec<(String, SummaryOutput)> = Vec::new();
    for (i, column) in input.columns.iter().enumerate() {
        // Both dicts keep the last of a repeated name, values and decimals alike.
        let column = input.columns[i..].iter().rev().find(|later| later.name == column.name).unwrap_or(column);
        let summary = summarize(&column.values, ten_to(-f64::from(column.decimals)), input.confidence)?;
        match result.iter_mut().find(|(name, _)| *name == column.name) {
            Some(entry) => entry.1 = summary,
            None => result.push((column.name.clone(), summary)),
        }
    }
    Ok(GraphicalSummaryOutput(result))
}
