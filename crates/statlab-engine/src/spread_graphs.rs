//! Graph › Dotplot and Graph › Interval plot: one or more variables, optionally split by a group
//! column, as stacks of dots on a shared scale or as each mean with an interval around it. A
//! translation of the Python in src/analyses/spreadGraphs.ts, line by line, with SciPy's `t.ppf`
//! from statlab-core's `t_quantile`.

use serde::{Deserialize, Serialize};
use statlab_core::moments::mean_sd;
use statlab_core::scipy::t_quantile;
use statlab_core::sum::{np_median, sort_floats};

use crate::EngineError;
use crate::descriptive::present;
use crate::graphs::GroupedBox;
use crate::parts::{PyDict, no_equal_widths, py_max, significant_12, ten_to};

/// The values of a row, as the script's `clean` gives them: how many there were, and those present,
/// in order.
fn clean(values: &[Option<f64>]) -> (usize, Vec<f64>) {
    let mut data = present(values);
    sort_floats(&mut data);
    (values.len(), data)
}

// ——— Dotplot ———

/// The variables the dotplot's script starts with: its `rows`, and the decimals of the finest step
/// the values are recorded to, which sets `resolution`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DotplotInput {
    pub rows: Vec<GroupedBox>,
    pub decimals: u32,
}

/// One row of dots: its summary, under the script's names, and its stacks.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DotRow {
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
    #[serde(rename = "Median")]
    pub median: f64,
    #[serde(rename = "Maximum")]
    pub maximum: f64,
    pub centers: Vec<f64>,
    pub counts: Vec<u64>,
}

/// The dotplot's `result`: the width every row stacks in, and the rows.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DotplotOutput {
    pub width: f64,
    pub rows: Vec<DotRow>,
}

/// The width of the intervals in which dots stack, the same for every row: the data's resolution
/// when the range spans at most 60 of them, so each possible value gets its own column; otherwise
/// the smallest of 1, 2 or 5 times a power of ten that is at least the range / 60.
fn interval_width(values: &[f64], resolution: f64) -> Result<f64, EngineError> {
    if values.is_empty() {
        return Ok(resolution);
    }
    let (low, high) = values.iter().fold((values[0], values[0]), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    let spread = high - low;
    if spread / resolution <= 60.0 + 1e-9 {
        return Ok(resolution);
    }
    let raw = spread / 60.0;
    // Python raises here on a range that overflows: math.floor(math.log10(inf)).
    if !raw.is_finite() {
        return Err(no_equal_widths());
    }
    let power = ten_to(raw.log10().floor());
    for unit in [1.0, 2.0, 5.0, 10.0] {
        if unit * power >= raw * (1.0 - 1e-9) {
            return Ok(py_max(significant_12(unit * power), resolution));
        }
    }
    Err(no_equal_widths())
}

/// NumPy's `np.round(x, digits)`: x·10^digits rounded half to even, then divided back.
fn np_round(x: f64, digits: u32) -> f64 {
    if digits == 0 {
        return x.round_ties_even();
    }
    let scale = ten_to(f64::from(digits));
    (x * scale).round_ties_even() / scale
}

/// Each value goes to the interval centred on the nearest multiple of the width (halves upward);
/// the stacks' centres and counts, in order (`np.unique`). `data` is sorted, so its keys are too.
fn stacks(data: &[f64], width: f64) -> (Vec<f64>, Vec<u64>) {
    let digits = (1.0 - (width.log10() + 1e-9).floor()).max(0.0) as u32;
    let (mut centers, mut counts): (Vec<f64>, Vec<u64>) = (Vec::new(), Vec::new());
    let mut last = None;
    for &x in data {
        let key = (x / width + 0.5 + 1e-9).floor();
        if last == Some(key) {
            *counts.last_mut().unwrap() += 1;
        } else {
            centers.push(np_round(key * width, digits));
            counts.push(1);
            last = Some(key);
        }
    }
    (centers, counts)
}

/// Graph › Dotplot: the shared width and each row's summary and stacks.
pub fn dotplot(input: &DotplotInput) -> Result<DotplotOutput, EngineError> {
    let resolution = if input.decimals == 0 { 1.0 } else { 1.0 / ten_to(f64::from(input.decimals)) };
    let data: Vec<(usize, Vec<f64>)> = input.rows.iter().map(|row| clean(&row.values)).collect();
    let all: Vec<f64> = data.iter().flat_map(|(_, d)| d.iter().copied()).collect();
    let width = interval_width(&all, resolution)?;
    let rows = data
        .iter()
        .map(|(size, d)| {
            let (mean, sd) = mean_sd(d);
            let (centers, counts) = stacks(d, width);
            let (minimum, median, maximum) = match d.len() {
                0 => (f64::NAN, f64::NAN, f64::NAN),
                n => (d[0], np_median(d), d[n - 1]),
            };
            DotRow { n: d.len(), missing: size - d.len(), mean, stdev: sd, minimum, median, maximum, centers, counts }
        })
        .collect();
    Ok(DotplotOutput { width, rows })
}

// ——— Interval plot ———

/// "ci": a confidence interval for the mean, x̄ ± t × s/√n; "se": the mean ± 1 standard error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bars {
    Ci,
    Se,
}

/// The variables the interval plot's script starts with.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntervalInput {
    pub rows: Vec<GroupedBox>,
    pub bars: Bars,
    /// The confidence level, in percent.
    pub level: f64,
    /// Whether each variable's groups share one pooled standard deviation.
    pub pooled: bool,
    pub show_data: bool,
}

/// One interval, under the script's names; NaN (null in JSON) where undefined, and no degrees of
/// freedom (null) where there are none.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct IntervalRow {
    #[serde(rename = "N")]
    pub n: usize,
    #[serde(rename = "N*")]
    pub missing: usize,
    #[serde(rename = "Mean")]
    pub mean: f64,
    #[serde(rename = "StDev")]
    pub stdev: f64,
    #[serde(rename = "SE Mean")]
    pub se_mean: f64,
    #[serde(rename = "DF")]
    pub df: Option<i64>,
    #[serde(rename = "Lower")]
    pub lower: f64,
    #[serde(rename = "Upper")]
    pub upper: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<f64>>,
}

/// A variable's pooled standard deviation and its degrees of freedom.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pooled {
    #[serde(rename = "StDev")]
    pub stdev: f64,
    #[serde(rename = "DF")]
    pub df: i64,
}

/// The interval plot's `result`: the intervals, and the pooled standard deviations by variable
/// when they are pooled.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct IntervalOutput {
    pub rows: Vec<IntervalRow>,
    pub pooled: Option<PyDict<Pooled>>,
}

/// Graph › Interval plot.
pub fn interval_plot(input: &IntervalInput) -> IntervalOutput {
    let data: Vec<(usize, Vec<f64>)> = input.rows.iter().map(|row| clean(&row.values)).collect();
    let summaries: Vec<(usize, f64, f64)> = data.iter().map(|(_, d)| (d.len(), mean_sd(d))).map(|(n, (mean, sd))| (n, mean, sd)).collect();

    // The pooled standard deviation of each variable's groups, √(Σ(n − 1)s² / Σ(n − 1)), on Σ(n − 1)
    // degrees of freedom; groups of one value add nothing to it.
    let mut sums: PyDict<(f64, i64)> = PyDict::new();
    for (row, &(n, _, sd)) in input.rows.iter().zip(&summaries) {
        let (mut ss, mut df) = sums.0.iter().find(|(name, _)| *name == row.variable).map_or((0.0, 0), |(_, sum)| *sum);
        if n > 1 {
            (ss, df) = (ss + (n - 1) as f64 * (sd * sd), df + n as i64 - 1);
        }
        sums.insert(&row.variable, (ss, df));
    }
    let pool = PyDict(
        sums.0
            .into_iter()
            .map(|(name, (ss, df))| (name, Pooled { stdev: if df != 0 { (ss / df as f64).sqrt() } else { f64::NAN }, df }))
            .collect(),
    );

    let interval = |variable: &str, n: usize, mean: f64, sd: f64| -> (f64, f64, Option<i64>) {
        let (s, df) = if input.pooled {
            let entry = &pool.0.iter().find(|(name, _)| name == variable).expect("every variable is pooled").1;
            (entry.stdev, entry.df)
        } else {
            (sd, n as i64 - 1)
        };
        // `not s >= 0`, true for NaN too.
        if n == 0 || s.is_nan() || s < 0.0 || df < 1 {
            return (f64::NAN, f64::NAN, (df >= 1).then_some(df));
        }
        let factor = match input.bars {
            Bars::Ci => t_quantile(1.0 - (1.0 - input.level / 100.0) / 2.0, df as f64),
            Bars::Se => 1.0,
        };
        let half = factor * s / (n as f64).sqrt();
        (mean - half, mean + half, Some(df))
    };

    let rows = input
        .rows
        .iter()
        .zip(&data)
        .zip(&summaries)
        .map(|((row, (size, d)), &(n, mean, sd))| {
            let (lower, upper, df) = interval(&row.variable, n, mean, sd);
            let se_mean = if n > 1 { sd / (n as f64).sqrt() } else { f64::NAN };
            IntervalRow { n, missing: size - n, mean, stdev: sd, se_mean, df, lower, upper, values: input.show_data.then(|| d.clone()) }
        })
        .collect();
    IntervalOutput { rows, pooled: input.pooled.then_some(pool) }
}
