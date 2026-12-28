//! Graph › Scatterplot, Matrix plot and Bubble plot: how variables move together. A translation of
//! the Python in src/analyses/relationGraphs.ts, line by line, with its `line_fit` from
//! statlab-core's `moments`.

use serde::{Deserialize, Serialize};
use statlab_core::moments::{line_fit, mean_sd};
use statlab_core::sum::sort_floats;

use crate::descriptive::NamedColumn;
use crate::parts::PyDict;

/// The script's `line_fit` result, under its names: NaN (null) where a value has no meaning.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Fit {
    pub r: f64,
    #[serde(rename = "Intercept")]
    pub intercept: f64,
    #[serde(rename = "Slope")]
    pub slope: f64,
    #[serde(rename = "S")]
    pub s: f64,
    #[serde(rename = "R-sq")]
    pub rsq: f64,
}

fn fit(x: &[f64], y: &[f64]) -> Fit {
    let line = line_fit(x, y);
    Fit { r: line.r, intercept: line.intercept, slope: line.slope, s: line.s, rsq: line.rsq }
}

/// A value as `np.array(..., dtype=float)` reads it: a missing one is NaN.
fn float(value: &Option<f64>) -> f64 {
    value.unwrap_or(f64::NAN)
}

// ——— Scatterplot ———

/// One group of one graph: its label (None without a group column) and its rows' x and y.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScatterGroupInput {
    pub group: Option<String>,
    pub x: Vec<Option<f64>>,
    pub y: Vec<Option<f64>>,
}

/// One graph: the names of its y and x, and its groups.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScatterPlotInput {
    pub y: String,
    pub x: String,
    pub groups: Vec<ScatterGroupInput>,
}

/// The variables the scatterplot's script starts with: `plots`, and `line`, which only its drawing
/// uses.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScatterInput {
    pub plots: Vec<ScatterPlotInput>,
    pub line: String,
}

/// One group's complete pairs and their least-squares line.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScatterGroup {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub fit: Fit,
}

/// One graph: the rows left out for a missing x or y, and its groups.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScatterPlot {
    #[serde(rename = "N*")]
    pub missing: usize,
    pub groups: Vec<ScatterGroup>,
}

/// The script's `pairs`: the rows with both x and y, and how many were left out.
fn pairs(group: &ScatterGroupInput) -> (Vec<f64>, Vec<f64>, usize) {
    let (mut x, mut y) = (Vec::new(), Vec::new());
    for (a, b) in group.x.iter().zip(&group.y) {
        let (a, b) = (float(a), float(b));
        if !a.is_nan() && !b.is_nan() {
            x.push(a);
            y.push(b);
        }
    }
    let left_out = group.x.len() - x.len();
    (x, y, left_out)
}

/// The scatterplot's `result`: each graph's groups, with their lines.
pub fn scatterplot(input: &ScatterInput) -> Vec<ScatterPlot> {
    input
        .plots
        .iter()
        .map(|plot| {
            let (mut groups, mut missing) = (Vec::new(), 0);
            for g in &plot.groups {
                let (x, y, left_out) = pairs(g);
                missing += left_out;
                let fit = fit(&x, &y);
                groups.push(ScatterGroup { x, y, fit });
            }
            ScatterPlot { missing, groups }
        })
        .collect()
}

// ——— Matrix plot ———

/// The variables the matrix plot's script starts with: `columns`, a dict by name (so a name given
/// twice keeps its last values, in its first place), each row's group number or none, and
/// `fit_lines`. Group numbers are read as floats, which they hold exactly, so that the engine needs
/// no code for integers.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixInput {
    pub columns: Vec<NamedColumn>,
    pub groups: Option<Vec<f64>>,
    pub fit_lines: bool,
}

/// The matrix plot's `result`: Pearson's r and the number of complete pairs for each pair of
/// variables, and, when asked, the least-squares line of each pair in each group (none on the
/// diagonal).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MatrixOutput {
    pub r: Vec<Vec<f64>>,
    #[serde(rename = "N")]
    pub n: Vec<Vec<usize>>,
    pub fits: Option<Vec<Vec<Option<Vec<Fit>>>>>,
}

/// `np.ptp`: the largest value less the smallest.
fn ptp(values: &[f64]) -> f64 {
    let low = values.iter().copied().fold(f64::INFINITY, f64::min);
    let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    high - low
}

pub fn matrix_plot(input: &MatrixInput) -> MatrixOutput {
    let mut columns = PyDict::new();
    for column in &input.columns {
        columns.insert(&column.name, column.values.iter().map(float).collect::<Vec<f64>>());
    }
    let data: Vec<Vec<f64>> = columns.0.into_iter().map(|(_, values)| values).collect();
    let k = data.len();
    let group_ids: Vec<Option<f64>> = match &input.groups {
        Some(groups) => {
            let mut ids = groups.clone();
            sort_floats(&mut ids);
            ids.dedup();
            ids.into_iter().map(Some).collect()
        }
        None => vec![None],
    };
    let both = |i: usize, j: usize, g: Option<f64>| -> (Vec<f64>, Vec<f64>) {
        let (mut x, mut y) = (Vec::new(), Vec::new());
        for (row, (a, b)) in data[j].iter().zip(&data[i]).enumerate() {
            let in_group = match (g, &input.groups) {
                (Some(g), Some(labels)) => labels[row] == g,
                _ => true,
            };
            if !a.is_nan() && !b.is_nan() && in_group {
                x.push(*a);
                y.push(*b);
            }
        }
        (x, y)
    };
    let mut r = vec![vec![f64::NAN; k]; k];
    let mut n = vec![vec![0; k]; k];
    for i in 0..k {
        for j in 0..k {
            let (x, y) = both(i, j, None);
            n[i][j] = x.len();
            r[i][j] = if i == j && x.len() > 1 && ptp(&x) > 0.0 { 1.0 } else { line_fit(&x, &y).r };
        }
    }
    let fits = input.fit_lines.then(|| {
        (0..k)
            .map(|i| {
                (0..k)
                    .map(|j| {
                        (i != j).then(|| {
                            group_ids
                                .iter()
                                .map(|&g| {
                                    let (x, y) = both(i, j, g);
                                    fit(&x, &y)
                                })
                                .collect()
                        })
                    })
                    .collect()
            })
            .collect()
    });
    MatrixOutput { r, n, fits }
}

// ——— Bubble plot ———

/// The variables the bubble plot's script starts with: each row's x, y and size, and its group
/// number (none for a row with no group), or no groups at all; group numbers are read as floats,
/// as the matrix plot's are.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BubbleInput {
    pub x: Vec<Option<f64>>,
    pub y: Vec<Option<f64>>,
    pub size: Vec<Option<f64>>,
    pub groups: Option<Vec<Option<f64>>>,
}

/// The script's `describe`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct BubbleStats {
    #[serde(rename = "Mean")]
    pub mean: f64,
    #[serde(rename = "StDev")]
    pub stdev: f64,
    #[serde(rename = "Minimum")]
    pub minimum: f64,
    #[serde(rename = "Maximum")]
    pub maximum: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct BubbleAllStats {
    pub x: BubbleStats,
    pub y: BubbleStats,
    pub size: BubbleStats,
}

/// The bubble plot's `result`: the rows drawn, their x, y and size, the rows left out for a
/// missing value or group and for a negative size, r(x, y), and each variable's summary.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BubbleOutput {
    pub rows: Vec<usize>,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub size: Vec<f64>,
    #[serde(rename = "N*")]
    pub missing: usize,
    pub negative: usize,
    pub r: f64,
    pub stats: BubbleAllStats,
}

fn describe(values: &[f64]) -> BubbleStats {
    let (mean, stdev) = mean_sd(values);
    let (minimum, maximum) = match values.first() {
        Some(&first) => values.iter().fold((first, first), |(lo, hi), &v| (lo.min(v), hi.max(v))),
        None => (f64::NAN, f64::NAN),
    };
    BubbleStats { mean, stdev, minimum, maximum }
}

pub fn bubble_plot(input: &BubbleInput) -> BubbleOutput {
    let (mut rows, mut x, mut y, mut size) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut missing, mut negative) = (0, 0);
    for (row, ((a, b), c)) in input.x.iter().zip(&input.y).zip(&input.size).enumerate() {
        let (a, b, c) = (float(a), float(b), float(c));
        let has_group = input.groups.as_ref().is_none_or(|groups| groups[row].is_some());
        let complete = !a.is_nan() && !b.is_nan() && !c.is_nan() && has_group;
        if !complete {
            missing += 1;
        } else if c >= 0.0 {
            rows.push(row);
            x.push(a);
            y.push(b);
            size.push(c);
        } else {
            negative += 1;
        }
    }
    let r = line_fit(&x, &y).r;
    let stats = BubbleAllStats { x: describe(&x), y: describe(&y), size: describe(&size) };
    BubbleOutput { rows, x, y, size, missing, negative, r, stats }
}
