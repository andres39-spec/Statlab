//! The Graph menu's core graphs: Histogram, Boxplot, Individual value plot and Time series plot. A
//! translation of the Python in src/analyses/graphs.ts, line by line: each works out the numbers
//! (bars, quartiles, whiskers, summaries) and the app draws them.

use serde::{Deserialize, Serialize};
use statlab_core::moments::mean_sd;
use statlab_core::sum::{np_sum, sort_floats};

use crate::EngineError;
use crate::descriptive::{NamedColumn, present};
use crate::graphical_summary::SummaryColumn;
use crate::parts::{Bins, PyDict, histogram, quartiles, ten_to, tukey_box};

// ——— Histogram ———

/// The variables the histogram's script starts with: `columns` and `decimals`, dicts by name, in
/// order (`fit_normal` changes only its drawing).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistogramInput {
    pub columns: Vec<SummaryColumn>,
}

/// One column's histogram, under the script's names; NaN (null in JSON) where undefined.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HistogramRow {
    #[serde(rename = "N")]
    pub n: usize,
    #[serde(rename = "N*")]
    pub missing: usize,
    #[serde(rename = "Mean")]
    pub mean: f64,
    #[serde(rename = "StDev")]
    pub stdev: f64,
    #[serde(rename = "Skewness")]
    pub skewness: f64,
    pub bins: Bins,
}

/// Skewness with the usual small-sample adjustment (G1, as Excel's SKEW).
fn skewness(data: &[f64], mean: f64, sd: f64) -> f64 {
    let n = data.len();
    // `not sd > 0`, true for NaN too.
    if n < 3 || sd.is_nan() || sd <= 0.0 {
        return f64::NAN;
    }
    let cubes: Vec<f64> = data.iter().map(|x| ((x - mean) / sd).powf(3.0)).collect();
    let n = n as f64;
    n / ((n - 1.0) * (n - 2.0)) * np_sum(&cubes)
}

fn describe_histogram(values: &[Option<f64>], resolution: f64) -> Result<HistogramRow, EngineError> {
    let mut data = present(values);
    sort_floats(&mut data);
    let (mean, sd) = mean_sd(&data);
    Ok(HistogramRow {
        n: data.len(),
        missing: values.len() - data.len(),
        mean,
        stdev: sd,
        skewness: skewness(&data, mean, sd),
        bins: histogram(&data, resolution)?,
    })
}

/// Graph › Histogram: each column's summary and bars, by name.
pub fn histogram_graph(input: &HistogramInput) -> Result<PyDict<HistogramRow>, EngineError> {
    let mut result = PyDict::new();
    for (i, column) in input.columns.iter().enumerate() {
        // Both dicts keep the last of a repeated name, values and decimals alike.
        let last = input.columns[i..].iter().rev().find(|later| later.name == column.name).unwrap_or(column);
        result.insert(&column.name, describe_histogram(&last.values, ten_to(-f64::from(last.decimals)))?);
    }
    Ok(result)
}

// ——— Boxplot and individual value plot ———

/// One box (or column of points): a variable, or its values in one group.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupedBox {
    pub variable: String,
    pub group: Option<String>,
    pub values: Vec<Option<f64>>,
}

/// The variables the boxplot's and individual value plot's scripts start with: `boxes`, and
/// whether the plot lists every value (`show_mean` changes only the drawing).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupedInput {
    pub boxes: Vec<GroupedBox>,
    pub individual: bool,
}

/// One box's statistics, under the script's names; NaN (null in JSON) where undefined.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GroupedRow {
    #[serde(rename = "N")]
    pub n: usize,
    #[serde(rename = "N*")]
    pub missing: usize,
    #[serde(rename = "Mean")]
    pub mean: f64,
    #[serde(rename = "StDev")]
    pub stdev: f64,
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
    #[serde(rename = "Whisker low")]
    pub whisker_low: f64,
    #[serde(rename = "Whisker high")]
    pub whisker_high: f64,
    pub outliers: Vec<f64>,
    /// Every value, in order: the individual value plot's alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<f64>>,
}

fn describe_box(values: &[Option<f64>], individual: bool) -> GroupedRow {
    let mut data = present(values);
    sort_floats(&mut data);
    let n = data.len();
    let nan = f64::NAN;
    let mut row = GroupedRow {
        n,
        missing: values.len() - n,
        mean: nan,
        stdev: nan,
        minimum: nan,
        q1: nan,
        median: nan,
        q3: nan,
        maximum: nan,
        whisker_low: nan,
        whisker_high: nan,
        outliers: Vec::new(),
        values: individual.then(|| data.clone()),
    };
    if n == 0 {
        return row;
    }
    (row.mean, row.stdev) = mean_sd(&data);
    (row.q1, row.median, row.q3) = quartiles(&data);
    let whiskers = tukey_box(&data, row.q1, row.q3);
    (row.minimum, row.maximum) = (data[0], data[n - 1]);
    (row.whisker_low, row.whisker_high, row.outliers) = (whiskers.low, whiskers.high, whiskers.outliers);
    row
}

/// Graph › Boxplot and Graph › Individual value plot: each box's statistics, in order.
pub fn grouped_graph(input: &GroupedInput) -> Vec<GroupedRow> {
    input.boxes.iter().map(|b| describe_box(&b.values, input.individual)).collect()
}

// ——— Time series plot ———

/// The variables the time series plot's script starts with: `series`, a dict by name of values
/// in worksheet order, in order (`overlay` changes only its drawing).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeSeriesInput {
    pub series: Vec<NamedColumn>,
}

/// One series' summary and its values, under the script's names; NaN (null in JSON) where
/// undefined or missing.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SeriesRow {
    #[serde(rename = "N")]
    pub n: usize,
    #[serde(rename = "N*")]
    pub missing: usize,
    #[serde(rename = "Mean")]
    pub mean: f64,
    #[serde(rename = "StDev")]
    pub stdev: f64,
    #[serde(rename = "Minimum")]
    pub minimum: f64,
    #[serde(rename = "Maximum")]
    pub maximum: f64,
    pub values: Vec<f64>,
}

fn describe_series(values: &[Option<f64>]) -> SeriesRow {
    let x: Vec<f64> = values.iter().map(|v| v.unwrap_or(f64::NAN)).collect();
    let data = present(values);
    let (mean, sd) = mean_sd(&data);
    let (low, high) = match data.first() {
        Some(&first) => data.iter().fold((first, first), |(lo, hi), &v| (lo.min(v), hi.max(v))),
        None => (f64::NAN, f64::NAN),
    };
    SeriesRow { n: data.len(), missing: x.len() - data.len(), mean, stdev: sd, minimum: low, maximum: high, values: x }
}

/// Graph › Time series plot: each series' summary and values, by name.
pub fn time_series_graph(input: &TimeSeriesInput) -> PyDict<SeriesRow> {
    let mut result = PyDict::new();
    for series in &input.series {
        result.insert(&series.name, describe_series(&series.values));
    }
    result
}
