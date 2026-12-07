//! Stat › Basic Statistics › Display descriptive statistics: counts, mean, standard error of the
//! mean, standard deviation, quartiles and extremes of each column. A translation of the Python in
//! src/analyses/descriptive.ts, line by line.

use serde::ser::SerializeMap;
use serde::{Deserialize, Serialize, Serializer};
use statlab_core::moments::mean_sd;
use statlab_core::sum::{np_quantile_weibull, sort_floats};

/// A column the script names, with its values (None for a missing value, nan in the script).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamedColumn {
    pub name: String,
    pub values: Vec<Option<f64>>,
}

/// The variables the Python script starts with: `columns`, a dict of names to values, in order.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DescriptiveInput {
    pub columns: Vec<NamedColumn>,
}

/// One column's statistics, under the names the script gives them; NaN (null in JSON) where one is
/// undefined.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Statistics {
    #[serde(rename = "N")]
    pub n: usize,
    #[serde(rename = "N*")]
    pub missing: usize,
    #[serde(rename = "Mean")]
    pub mean: f64,
    #[serde(rename = "SE Mean")]
    pub se_mean: f64,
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
}

/// The values present, in their order (the script's `data`).
pub fn present(values: &[Option<f64>]) -> Vec<f64> {
    values.iter().filter_map(|value| value.filter(|v| !v.is_nan())).collect()
}

/// The script's `describe`: counts, mean, standard error of the mean, standard deviation,
/// quartiles and extremes.
pub fn describe(values: &[Option<f64>]) -> Statistics {
    let mut data = present(values);
    let n = data.len();
    let missing = values.len() - n;
    if n == 0 {
        let nan = f64::NAN;
        return Statistics { n, missing, mean: nan, se_mean: nan, stdev: nan, minimum: nan, q1: nan, median: nan, q3: nan, maximum: nan };
    }
    // A second pass corrects the rounding of the first; the standard deviation divides by n − 1.
    let (mean, stdev) = mean_sd(&data);
    // Quartiles at rank (n + 1)p of the sorted data (Hyndman and Fan's definition 6).
    sort_floats(&mut data);
    Statistics {
        n,
        missing,
        mean,
        se_mean: stdev / (n as f64).sqrt(),
        stdev,
        minimum: data[0],
        q1: np_quantile_weibull(&data, 0.25),
        median: np_quantile_weibull(&data, 0.5),
        q3: np_quantile_weibull(&data, 0.75),
        maximum: data[n - 1],
    }
}

/// The script's `result`: each column's statistics by name, in order. A later column of the same
/// name replaces an earlier one in its place, as in a Python dict.
#[derive(Debug, Clone, PartialEq)]
pub struct DescriptiveOutput(pub Vec<(String, Statistics)>);

impl Serialize for DescriptiveOutput {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (name, statistics) in &self.0 {
            map.serialize_entry(name, statistics)?;
        }
        map.end()
    }
}

pub fn descriptive_statistics(input: &DescriptiveInput) -> DescriptiveOutput {
    let mut result: Vec<(String, Statistics)> = Vec::new();
    for column in &input.columns {
        let statistics = describe(&column.values);
        match result.iter_mut().find(|(name, _)| *name == column.name) {
            Some(entry) => entry.1 = statistics,
            None => result.push((column.name.clone(), statistics)),
        }
    }
    DescriptiveOutput(result)
}
