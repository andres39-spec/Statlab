//! Graph › Advanced › Heatmap: a value for every pairing of two categories, drawn as color.
//!
//! - Each cell holds one statistic of the rows with its row and its column: the mean, median, sum,
//!   count, minimum, maximum or standard deviation of a column of values, or, with no values, how
//!   many rows there are. A pairing with no rows has no value (0 for a count), and a level left
//!   with no rows is not drawn.
//! - The row, column and overall means are plain means of the cells' values, every cell alike
//!   whatever its rows, so a crowded cell does not drown the others.
//! - Order: as given (the builder puts the levels in the data's order or their natural one), by
//!   mean, the highest first, or clustered: average linkage (`cluster::amalgamate`) on the
//!   Euclidean distance between two rows' (or columns') cells, over the cells both have, scaled up
//!   by √(p/shared) for those they lack; two that share none are as far apart as the farthest pair.
//! - The color bands: for a sequential scale the multiples of the smallest round step (1, 2, 2.5
//!   or 5 times a power of 10) that leaves at most 6 of them strictly between the scale's ends; for
//!   a diverging one c ± s(k − ½), a neutral band of width s about the center c and at most 4 on
//!   each side, s the smallest round step with the farther end within 4.5 steps. The scale's ends
//!   are the lowest and highest cells, or the caps given: a cell past a cap takes the end color.
//!
//! The Show-code Python (statlab-report's `scripts/heatmap.rs`) computes the same, and
//! scripts/references/heatmap.py holds both to exact fractions.

use serde::{Deserialize, Serialize};
use statlab_core::moments::mean_sd;
use statlab_core::pymath::ldexp;
use statlab_core::sum::{fsum, np_quantile_weibull, sort_floats};

use crate::EngineError;
use crate::cluster::{amalgamate, leaf_order};
use crate::factor_plots::{Factor, mean};

/// The most levels either axis may have.
pub const MOST_LEVELS: usize = 200;
/// A cell with fewer rows than this rests on few.
pub const FEW_ROWS: usize = 5;
/// The most breaks of a sequential scale, and the most bands on each side of a diverging one.
const MOST_BREAKS: usize = 6;
const MOST_ARM: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CellStatistic {
    Mean,
    Median,
    Sum,
    Count,
    Minimum,
    Maximum,
    Stdev,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AxisOrder {
    Given,
    Mean,
    Cluster,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct HeatmapInput {
    pub rows: Factor,
    pub columns: Factor,
    /// The values, row by row; none to count the rows.
    pub values: Option<Vec<Option<f64>>>,
    pub statistic: CellStatistic,
    pub row_order: AxisOrder,
    pub column_order: AxisOrder,
    /// The diverging scale's center; none for a sequential scale.
    pub center: Option<f64>,
    /// The caps on the scale's ends.
    pub low: Option<f64>,
    pub high: Option<f64>,
}

/// The highest or lowest cell: its levels, value and rows, and how many cells share the value.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Extreme {
    pub row: usize,
    pub column: usize,
    pub value: f64,
    pub count: usize,
    pub ties: usize,
    /// The means of the other cells of its row and of its column.
    pub row_rest: Option<f64>,
    pub column_rest: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeatmapOutput {
    /// The rows of data used, and those left out for want of a category or a value.
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    /// The levels drawn, in order.
    pub rows: Vec<usize>,
    pub columns: Vec<usize>,
    /// Each cell's value and its number of rows, in the order drawn.
    pub values: Vec<Vec<Option<f64>>>,
    pub counts: Vec<Vec<usize>>,
    pub row_means: Vec<Option<f64>>,
    pub column_means: Vec<Option<f64>>,
    pub grand: Option<f64>,
    pub highest: Option<Extreme>,
    pub lowest: Option<Extreme>,
    /// The cells with a value, those with none, and those whose value rests on fewer than 5 rows
    /// or on one.
    pub filled: usize,
    pub empty: usize,
    pub few: usize,
    pub single: usize,
    /// The values between the color bands, rising; a band takes the values from its lower break up
    /// to its upper one.
    pub breaks: Vec<f64>,
    /// How many cells lie below the low cap and above the high one.
    pub below: usize,
    pub above: usize,
}

/// A number k·10ᵉ, as the double nearest its decimal digits.
fn decimal(k: i128, e: i32) -> f64 {
    format!("{k}e{e}").parse().unwrap_or(f64::NAN)
}

/// The round steps 1, 2, 2.5 and 5 times each power of 10, from well below `range` up: ten times
/// the digits, and the power.
fn steps(range: f64) -> impl Iterator<Item = (i128, i32)> {
    (range.log10().floor() as i32 - 3..).flat_map(|e| [10i128, 20, 25, 50].map(|c10| (c10, e)))
}

/// The breaks of a sequential scale from `low` to `high`.
pub fn sequential_breaks(low: f64, high: f64) -> Vec<f64> {
    let range = high - low;
    if !(range > 0.0 && range.is_finite()) {
        return Vec::new();
    }
    for (c10, e) in steps(range) {
        let step = decimal(c10, e - 1);
        if step == 0.0 || range / step > (MOST_BREAKS + 2) as f64 {
            continue;
        }
        let first = (low / step).floor() as i128 - 1;
        let mut breaks: Vec<f64> = Vec::new();
        for k in first.. {
            let at = decimal(k * c10, e - 1);
            if at.is_nan() || at >= high || breaks.len() > MOST_BREAKS {
                break;
            }
            if at > low && breaks.last() != Some(&at) {
                breaks.push(at);
            }
        }
        if breaks.len() <= MOST_BREAKS {
            return breaks;
        }
    }
    Vec::new()
}

/// The breaks of a diverging scale about `center` that reaches `half` either way: as many below as
/// above.
pub fn diverging_breaks(center: f64, half: f64) -> Vec<f64> {
    if !(half > 0.0 && half.is_finite()) {
        return Vec::new();
    }
    for (c10, e) in steps(half) {
        let step = decimal(c10, e - 1);
        if step == 0.0 || half / step > MOST_ARM as f64 + 0.5 {
            continue;
        }
        // s(k − ½) = (2k − 1)·5·c10·10^(e − 2).
        let arm: Vec<f64> = (1..=MOST_ARM as i128).map(|k| decimal((2 * k - 1) * 5 * c10, e - 2)).filter(|at| *at < half).collect();
        let mut breaks: Vec<f64> = arm.iter().rev().map(|at| center - at).chain(arm.iter().map(|at| center + at)).collect();
        breaks.dedup();
        return breaks;
    }
    Vec::new()
}

/// One cell's statistic of its values, or none where they give none.
fn statistic_of(statistic: CellStatistic, values: &[f64]) -> Option<f64> {
    if statistic == CellStatistic::Count {
        return Some(values.len() as f64);
    }
    if values.is_empty() {
        return None;
    }
    let sorted = || {
        let mut sorted = values.to_vec();
        sort_floats(&mut sorted);
        sorted
    };
    match statistic {
        CellStatistic::Mean => mean(values),
        CellStatistic::Median => Some(np_quantile_weibull(&sorted(), 0.5)),
        CellStatistic::Sum => Some(fsum(values.iter().copied())),
        CellStatistic::Minimum => Some(sorted()[0]),
        CellStatistic::Maximum => Some(sorted()[values.len() - 1]),
        _ => (values.len() > 1).then(|| mean_sd(values).1),
    }
}

/// The order of the lines by average linkage on the distances between their cells, each a
/// departure from the lowest value in units of a power of two.
fn clustered(lines: &[Vec<Option<f64>>]) -> Vec<usize> {
    let n = lines.len();
    if n < 3 {
        return (0..n).collect();
    }
    let mut d = Vec::with_capacity(n * (n - 1) / 2);
    for i in 0..n {
        for j in i + 1..n {
            let squares: Vec<f64> = lines[i].iter().zip(&lines[j]).filter_map(|(a, b)| Some(((*a)? - (*b)?) * ((*a)? - (*b)?))).collect();
            d.push(if squares.is_empty() { f64::NAN } else { (lines[i].len() as f64 / squares.len() as f64 * fsum(squares)).sqrt() });
        }
    }
    let farthest = d.iter().copied().filter(|v| !v.is_nan()).fold(0.0, f64::max);
    for v in &mut d {
        if v.is_nan() {
            *v = farthest;
        }
    }
    leaf_order(n, &amalgamate(n, d, "average"))
}

/// The places of the lines in their order.
fn placed(order: AxisOrder, means: &[Option<f64>], lines: &[Vec<Option<f64>>]) -> Vec<usize> {
    match order {
        AxisOrder::Given => (0..means.len()).collect(),
        AxisOrder::Mean => {
            let mut places: Vec<usize> = (0..means.len()).collect();
            // The highest first, those with no mean last, ties as given.
            places.sort_by(|&a, &b| {
                means[b]
                    .unwrap_or(f64::NEG_INFINITY)
                    .partial_cmp(&means[a].unwrap_or(f64::NEG_INFINITY))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            places
        }
        AxisOrder::Cluster => clustered(lines),
    }
}

fn transpose<T: Clone>(table: &[Vec<T>], width: usize) -> Vec<Vec<T>> {
    (0..width).map(|j| table.iter().map(|row| row[j].clone()).collect()).collect()
}

fn mean_of(line: &[Option<f64>]) -> Option<f64> {
    mean(&line.iter().flatten().copied().collect::<Vec<f64>>())
}

pub fn heatmap(input: &HeatmapInput) -> Result<HeatmapOutput, EngineError> {
    let (r, c) = (input.rows.levels, input.columns.levels);
    if r > MOST_LEVELS || c > MOST_LEVELS {
        return Err(EngineError::new(format!(
            "A heatmap takes at most {MOST_LEVELS} categories on each axis; these data have {}.",
            r.max(c)
        )));
    }
    if [input.center, input.low, input.high].iter().flatten().any(|v| !v.is_finite()) {
        return Err(EngineError::new("The scale's center and ends must be finite numbers."));
    }
    if let (Some(low), Some(high)) = (input.low, input.high)
        && low >= high
    {
        return Err(EngineError::new("The low end of the scale must be below the high end."));
    }
    let length = input.rows.of.len().max(input.columns.of.len()).max(input.values.as_ref().map_or(0, Vec::len));
    let mut cells: Vec<Vec<Vec<f64>>> = vec![vec![Vec::new(); c]; r];
    let (mut n, mut missing) = (0, 0);
    for k in 0..length {
        let (row, column) = (input.rows.of.get(k).copied().flatten(), input.columns.of.get(k).copied().flatten());
        let value = match &input.values {
            Some(values) => values.get(k).copied().flatten().filter(|v| v.is_finite()),
            None => (row.is_some() && column.is_some()).then_some(1.0),
        };
        match (row, column, value) {
            (Some(i), Some(j), Some(value)) => {
                cells
                    .get_mut(i)
                    .and_then(|row| row.get_mut(j))
                    .ok_or_else(|| EngineError::new("A row names a level the variable does not have."))?
                    .push(value);
                n += 1;
            }
            (None, None, None) => {}
            _ => missing += 1,
        }
    }
    let kept_rows: Vec<usize> = (0..r).filter(|&i| cells[i].iter().any(|cell| !cell.is_empty())).collect();
    let kept_columns: Vec<usize> = (0..c).filter(|&j| cells.iter().any(|row| !row[j].is_empty())).collect();
    if n == 0 {
        return Err(EngineError::new("No row has a row category, a column category and a value."));
    }
    let statistic = if input.values.is_none() { CellStatistic::Count } else { input.statistic };
    let values: Vec<Vec<Option<f64>>> =
        kept_rows.iter().map(|&i| kept_columns.iter().map(|&j| statistic_of(statistic, &cells[i][j])).collect()).collect();
    let present: Vec<f64> = values.iter().flatten().flatten().copied().collect();
    if present.is_empty() {
        return Err(EngineError::new("A standard deviation needs at least two values in a cell, and no cell has two."));
    }
    let (min, max) = present.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    if !(max - min).is_finite() || !fsum(present.iter().copied()).is_finite() {
        return Err(EngineError::new("The values are too large to work out."));
    }
    let row_means: Vec<Option<f64>> = values.iter().map(|row| mean_of(row)).collect();
    let by_column = transpose(&values, kept_columns.len());
    let column_means: Vec<Option<f64>> = by_column.iter().map(|column| mean_of(column)).collect();
    // The distances between lines, from departures no larger than 2.
    let shift = if max > min { -((max - min).log2().floor() as i32) } else { 0 };
    let small: Vec<Vec<Option<f64>>> = values.iter().map(|row| row.iter().map(|v| v.map(|v| ldexp(v - min, shift))).collect()).collect();
    let row_places = placed(input.row_order, &row_means, &small);
    let column_places = placed(input.column_order, &column_means, &transpose(&small, kept_columns.len()));
    let rows: Vec<usize> = row_places.iter().map(|&i| kept_rows[i]).collect();
    let columns: Vec<usize> = column_places.iter().map(|&j| kept_columns[j]).collect();
    let values: Vec<Vec<Option<f64>>> = row_places.iter().map(|&i| column_places.iter().map(|&j| values[i][j]).collect()).collect();
    let counts: Vec<Vec<usize>> = rows.iter().map(|&i| columns.iter().map(|&j| cells[i][j].len()).collect()).collect();

    let extreme = |better: fn(f64, f64) -> bool| -> Option<Extreme> {
        let mut best: Option<(usize, usize, f64)> = None;
        let mut ties = 0;
        for (i, row) in values.iter().enumerate() {
            for (j, value) in row.iter().enumerate() {
                let Some(value) = *value else { continue };
                match best {
                    Some((_, _, top)) if value == top => ties += 1,
                    Some((_, _, top)) if !better(value, top) => {}
                    _ => (best, ties) = (Some((i, j, value)), 1),
                }
            }
        }
        let (i, j, value) = best?;
        let others = |line: Vec<Option<f64>>, at: usize| {
            mean(&line.into_iter().enumerate().filter(|(k, _)| *k != at).filter_map(|(_, v)| v).collect::<Vec<f64>>())
        };
        Some(Extreme {
            row: rows[i],
            column: columns[j],
            value,
            count: counts[i][j],
            ties,
            row_rest: others(values[i].clone(), j),
            column_rest: others(values.iter().map(|row| row[j]).collect(), i),
        })
    };
    let (highest, lowest) = (extreme(|a, b| a > b), extreme(|a, b| a < b));
    let (low, high) = (input.low.unwrap_or(min), input.high.unwrap_or(max));
    let breaks = match input.center {
        Some(center) => diverging_breaks(center, (high - center).abs().max((low - center).abs())),
        None => sequential_breaks(low, high),
    };
    let rested = |most: usize| -> usize {
        if input.values.is_none() {
            return 0;
        }
        values.iter().flatten().zip(counts.iter().flatten()).filter(|(value, count)| value.is_some() && (1..=most).contains(*count)).count()
    };
    let (few, single) = (rested(FEW_ROWS - 1), rested(1));
    Ok(HeatmapOutput {
        n,
        missing,
        row_means: row_places.iter().map(|&i| row_means[i]).collect(),
        column_means: column_places.iter().map(|&j| column_means[j]).collect(),
        grand: mean(&present),
        highest,
        lowest,
        filled: present.len(),
        empty: rows.len() * columns.len() - present.len(),
        few,
        single,
        breaks,
        below: input.low.map_or(0, |low| present.iter().filter(|v| **v < low).count()),
        above: input.high.map_or(0, |high| present.iter().filter(|v| **v > high).count()),
        rows,
        columns,
        values,
        counts,
    })
}
