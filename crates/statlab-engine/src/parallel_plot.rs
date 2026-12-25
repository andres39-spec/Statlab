//! Graph › Advanced plots › Parallel coordinates plot (P10): each column an axis, each row a line
//! across them, with what the picture suggests put in numbers.
//!
//! - The scales: each axis from its column's smallest value to its largest; z-scores, every axis
//!   over the same span, from the smallest z of any column to the largest; or one scale for all in
//!   the data's own units. A flipped axis runs from its largest value up to its smallest.
//! - Each neighbouring pair of axes: Pearson's r over the rows with both values (lines that run
//!   level mean a high r, lines that cross at one place a low one), its sign as the lines show it
//!   and its two-sided p-value (association.rs).
//! - With groups: the group drawn on top against the rest, on each axis: both ranges, whether they
//!   stay apart, and the share of pairs (one row of each) where the group's value is the larger,
//!   ties counting a half (Mann-Whitney's U over its largest value). Two sides of k and n − k
//!   rows stay apart on an axis that has nothing to do with them in 2 of the C(n, k) orders their
//!   values can take, so the sum over the axes bounds the chance that any of them would by luck.
//!
//! Every number uses every row. The lines themselves are drawn for at most `MOST_LINES` rows,
//! evenly spread over the data.
//!
//! Held to scripts/references/parallelCoordinates.py (mpmath, 50 digits).

use serde::{Deserialize, Serialize};

use crate::EngineError;
use crate::anova::centred;
use crate::association::{CorrelationMethod, correlation_pair};
use crate::parts::in_square_range;

pub const FEWEST_AXES: usize = 2;
pub const MOST_AXES: usize = 20;
pub const MOST_GROUPS: usize = 7;
/// The most rows drawn as lines; past it they are taken evenly from the data.
pub const MOST_LINES: usize = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ParallelScale {
    Range,
    Z,
    Common,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AxisInput {
    pub values: Vec<Option<f64>>,
    pub flipped: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ParallelInput {
    pub axes: Vec<AxisInput>,
    pub scale: ParallelScale,
    /// Each row's group, by its place among the group's names; none for a row without one.
    pub groups: Option<Vec<Option<usize>>>,
    pub group_count: usize,
    /// The group drawn last, on top, and compared with the rest.
    pub top: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AxisSummary {
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    pub sd: f64,
    /// The data's values at the bottom and the top of the axis as drawn.
    pub bottom: f64,
    pub top: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Neighbours {
    #[serde(rename = "N")]
    pub n: usize,
    pub r: f64,
    /// r as the lines show it: turned round when one of the two axes is flipped.
    pub shown: f64,
    pub p: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Line {
    /// The row of the worksheet, from 1.
    pub row: usize,
    pub group: usize,
    /// Its place on each axis, 0 at the bottom and 1 at the top.
    pub at: Vec<Option<f64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AxisComparison {
    pub top_n: usize,
    pub rest_n: usize,
    pub top_min: Option<f64>,
    pub top_max: Option<f64>,
    pub rest_min: Option<f64>,
    pub rest_max: Option<f64>,
    /// The share of pairs where the top group's value is the larger.
    pub share: Option<f64>,
    pub apart: bool,
    /// The chance that sides of these sizes stay apart by luck alone.
    pub chance: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Comparison {
    pub group: usize,
    pub axes: Vec<AxisComparison>,
    /// The chance, at most, that any axis would keep the two sides apart by luck alone.
    pub luck: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParallelOutput {
    /// The rows with a value on some axis (and a group, when there are groups).
    pub rows: usize,
    pub complete: usize,
    pub partial: usize,
    pub ungrouped: usize,
    pub group_rows: Vec<usize>,
    pub axes: Vec<AxisSummary>,
    pub pairs: Vec<Neighbours>,
    pub lines: Vec<Line>,
    pub comparison: Option<Comparison>,
}

/// min(1, 2/C(n, k)): the chance that k of n different values in a random order are the k
/// smallest or the k largest.
fn apart_by_luck(n: usize, k: usize) -> f64 {
    let k = k.min(n - k);
    let mut chance = 2.0;
    for i in 1..=k {
        chance *= i as f64 / (n - k + i) as f64;
        if chance == 0.0 {
            break;
        }
    }
    chance.min(1.0)
}

/// The share of pairs (a of `mine`, b of `rest`) with a > b, ties counting a half.
fn share_above(mine: &[f64], rest: &[f64]) -> f64 {
    let mut sorted = rest.to_vec();
    sorted.sort_by(f64::total_cmp);
    let halves: u128 = mine.iter().map(|a| (sorted.partition_point(|b| b < a) + sorted.partition_point(|b| b <= a)) as u128).sum();
    halves as f64 / (2.0 * mine.len() as f64 * rest.len() as f64)
}

fn compare(columns: &[Vec<Option<f64>>], groups: &[usize], top: usize) -> Comparison {
    let mut luck = 0.0;
    let axes = columns
        .iter()
        .map(|column| {
            let side = |on_top: bool| -> Vec<f64> {
                column.iter().zip(groups).filter(|(_, g)| (**g == top) == on_top).filter_map(|(v, _)| *v).collect()
            };
            let (mine, rest) = (side(true), side(false));
            let low = |values: &[f64]| values.iter().copied().reduce(f64::min);
            let high = |values: &[f64]| values.iter().copied().reduce(f64::max);
            let (top_min, top_max, rest_min, rest_max) = (low(&mine), high(&mine), low(&rest), high(&rest));
            let both = !mine.is_empty() && !rest.is_empty();
            let chance = both.then(|| apart_by_luck(mine.len() + rest.len(), mine.len()));
            luck += chance.unwrap_or(0.0);
            AxisComparison {
                top_n: mine.len(),
                rest_n: rest.len(),
                top_min,
                top_max,
                rest_min,
                rest_max,
                share: both.then(|| share_above(&mine, &rest)),
                apart: both && (top_min > rest_max || top_max < rest_min),
                chance,
            }
        })
        .collect();
    Comparison { group: top, axes, luck: f64::min(luck, 1.0) }
}

pub fn parallel_plot(input: &ParallelInput) -> Result<ParallelOutput, EngineError> {
    if !(FEWEST_AXES..=MOST_AXES).contains(&input.axes.len()) {
        return Err(EngineError::new(format!("Choose from {FEWEST_AXES} to {MOST_AXES} columns.")));
    }
    if input.group_count > MOST_GROUPS {
        return Err(EngineError::new(format!("The group column must have at most {MOST_GROUPS} different values.")));
    }
    let at = |k: usize, i: usize| input.axes[k].values.get(i).copied().flatten().filter(|v| v.is_finite()).map(|v| v + 0.0);
    let length = input.axes.iter().map(|axis| axis.values.len()).max().unwrap_or(0);
    let axes = input.axes.len();
    let (mut rows, mut groups, mut ungrouped) = (Vec::new(), Vec::new(), 0);
    for i in (0..length).filter(|&i| (0..axes).any(|k| at(k, i).is_some())) {
        let group = match &input.groups {
            None => 0,
            Some(of) => match of.get(i).copied().flatten().filter(|g| *g < input.group_count) {
                Some(group) => group,
                None => {
                    ungrouped += 1;
                    continue;
                }
            },
        };
        rows.push(i);
        groups.push(group);
    }
    let columns: Vec<Vec<Option<f64>>> = (0..axes).map(|k| rows.iter().map(|&i| at(k, i)).collect()).collect();
    let present: Vec<Vec<f64>> = columns.iter().map(|column| column.iter().copied().flatten().collect()).collect();
    if present.iter().any(Vec::is_empty) {
        return Err(EngineError::new("Each column needs at least one number."));
    }
    for values in &present {
        in_square_range(values)?;
    }

    let low = |values: &[f64]| values.iter().copied().fold(f64::INFINITY, f64::min);
    let high = |values: &[f64]| values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let centres: Vec<_> = present.iter().map(|values| centred(values)).collect();
    let spreads: Vec<f64> = centres.iter().map(|c| if c.n > 1 { (c.ss / (c.n - 1) as f64).sqrt() } else { f64::NAN }).collect();
    let z = |k: usize, v: f64| {
        let spread = spreads[k];
        if spread > 0.0 { ((v - centres[k].mean) - centres[k].correction) / spread } else { 0.0 }
    };
    // Each axis's two ends in the units it is drawn in, before any flip.
    let ends: Vec<(f64, f64)> = match input.scale {
        ParallelScale::Range => present.iter().map(|values| (low(values), high(values))).collect(),
        ParallelScale::Z => {
            let every: Vec<f64> = (0..axes).flat_map(|k| present[k].iter().map(move |&v| (k, v))).map(|(k, v)| z(k, v)).collect();
            vec![(low(&every), high(&every)); axes]
        }
        ParallelScale::Common => {
            let every: Vec<(f64, f64)> = present.iter().map(|values| (low(values), high(values))).collect();
            let ends = every.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, b| (a.0.min(b.0), a.1.max(b.1)));
            vec![ends; axes]
        }
    };
    let place = |k: usize, v: f64| {
        let (bottom, top) = ends[k];
        let v = if input.scale == ParallelScale::Z { z(k, v) } else { v };
        let at = if bottom == top { 0.5 } else { ((v - bottom) / (top - bottom)).clamp(0.0, 1.0) };
        if input.axes[k].flipped { 1.0 - at } else { at }
    };

    let summaries: Vec<AxisSummary> = (0..axes)
        .map(|k| {
            let (mut bottom, mut top) = ends[k];
            if input.scale == ParallelScale::Z {
                let spread = if spreads[k] > 0.0 { spreads[k] } else { 0.0 };
                (bottom, top) = (centres[k].mean + bottom * spread, centres[k].mean + top * spread);
            }
            if input.axes[k].flipped {
                (bottom, top) = (top, bottom);
            }
            AxisSummary {
                n: present[k].len(),
                missing: rows.len() - present[k].len(),
                min: low(&present[k]),
                max: high(&present[k]),
                mean: centres[k].mean,
                sd: spreads[k],
                bottom,
                top,
            }
        })
        .collect();

    let pairs = (0..axes - 1)
        .map(|k| {
            let (x, y): (Vec<f64>, Vec<f64>) = columns[k].iter().zip(&columns[k + 1]).filter_map(|(a, b)| Some(((*a)?, (*b)?))).unzip();
            let (n, r, _, _, p) = correlation_pair(&x, &y, CorrelationMethod::Pearson, 0.95);
            let shown = if input.axes[k].flipped != input.axes[k + 1].flipped { -r } else { r };
            Neighbours { n, r, shown, p }
        })
        .collect();

    let drawn: Vec<usize> =
        if rows.len() <= MOST_LINES { (0..rows.len()).collect() } else { (0..MOST_LINES).map(|j| j * rows.len() / MOST_LINES).collect() };
    let lines = drawn
        .into_iter()
        .map(|j| Line { row: rows[j] + 1, group: groups[j], at: (0..axes).map(|k| columns[k][j].map(|v| place(k, v))).collect() })
        .collect();

    let complete = (0..rows.len()).filter(|&j| columns.iter().all(|column| column[j].is_some())).count();
    let mut group_rows = vec![0; if input.groups.is_some() { input.group_count } else { 1 }];
    for &group in &groups {
        group_rows[group] += 1;
    }
    let comparison = match (&input.groups, input.top) {
        (Some(_), Some(top)) if input.group_count > 1 && top < input.group_count => Some(compare(&columns, &groups, top)),
        _ => None,
    };
    Ok(ParallelOutput {
        rows: rows.len(),
        complete,
        partial: rows.len() - complete,
        ungrouped,
        group_rows,
        axes: summaries,
        pairs,
        lines,
        comparison,
    })
}
