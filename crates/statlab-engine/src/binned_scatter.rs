//! Graph › Advanced plots › Binned scatterplot (P10): the points counted in rectangular or
//! hexagonal bins, for data too many to draw one by one.
//!
//! - Rectangles: bin k of an axis holds the values from start + k·width up to, not including, the
//!   next edge. A value within a billionth of a width of an edge is on it, since 0.3 divided by
//!   0.1 is a unit in the last place short of 3 as doubles. By the number of bins, they run from
//!   the smallest value to the largest, which the last bin holds.
//! - Hexagons with their points up: rows of centres, every second one half a width along; a
//!   point goes to the nearest centre by (Δx/width)² + ¾(Δy/height)², regular hexagons when the
//!   height between rows is drawn as √3/2 of the width (Carr et al., 1987).
//! - The automatic widths are Scott's rule for two variables, 3.5·s·n^(−1/4) (Multivariate
//!   Density Estimation, 1992), rounded down to 1, 2, 2.5 or 5 times a power of 10, and up again
//!   while an axis would have more than `MOST_BINS` bins, with the edges at whole multiples of the
//!   width.
//! - With the bins, the mean of Y in each X bin and its standard error s/√n; Pearson's r and
//!   the least-squares line are the points' own, not the bins'.
//!
//! One pass counts the points, so a million rows take well under a second.
//!
//! Held to scripts/references/binnedScatterplot.py (exact fractions and mpmath).

use serde::{Deserialize, Serialize};
use statlab_core::moments::line_fit;

use crate::EngineError;
use crate::anova::centred;
use crate::association::{CorrelationMethod, correlation_pair};
use crate::parts::in_square_range;
use crate::surface_grid::round_number;

/// The most bins along an axis.
pub const MOST_BINS: usize = 100;
/// A value this close to an edge, in widths, is on it.
const NEAR: f64 = 1e-9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BinShape {
    Rectangles,
    Hexagons,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BinRule {
    Auto,
    Count,
    Width,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BinnedInput {
    pub x: Vec<Option<f64>>,
    pub y: Vec<Option<f64>>,
    pub shape: BinShape,
    pub rule: BinRule,
    /// With `Count`: the bins along each axis.
    pub x_bins: Option<usize>,
    pub y_bins: Option<usize>,
    /// With `Width`: each axis's width (for hexagons, their width and the height between rows),
    /// and an edge (for hexagons, a centre), 0 if not given.
    pub x_width: Option<f64>,
    pub y_width: Option<f64>,
    pub x_start: Option<f64>,
    pub y_start: Option<f64>,
    pub means: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bin {
    /// The bin's place along X and Y (a hexagon's row j, and its place i in the row).
    pub i: i64,
    pub j: i64,
    /// Its centre.
    pub x: f64,
    pub y: f64,
    pub count: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ColumnMean {
    pub from: f64,
    pub to: f64,
    #[serde(rename = "N")]
    pub n: usize,
    pub mean: f64,
    pub se: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BinnedOutput {
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    /// The first edge along each axis (for hexagons, the first centre).
    pub x_start: f64,
    pub y_start: f64,
    pub x_width: f64,
    pub y_width: f64,
    pub x_bins: usize,
    pub y_bins: usize,
    /// The bins that hold a point, row by row along Y and then along X.
    pub cells: Vec<Bin>,
    pub fullest: u64,
    /// How few of the fullest bins hold half the points.
    pub half: usize,
    /// The bins that hold a single point.
    pub singles: usize,
    pub columns: Vec<ColumnMean>,
    pub r: f64,
    pub p: f64,
    pub slope: f64,
    pub intercept: f64,
    pub s: f64,
}

/// The bin of a value `q` widths from the first edge.
fn snap(q: f64) -> i64 {
    let r = (q + 0.5).floor();
    if (q - r).abs() <= NEAR { r as i64 } else { q.floor() as i64 }
}

struct Axis {
    start: f64,
    width: f64,
    bins: usize,
}

/// Scott's width rounded down to a round number, up again while the bins are too many.
fn automatic(low: f64, high: f64, sd: f64, n: usize) -> Axis {
    let target = 3.5 * sd * (n as f64).powf(-0.25);
    const STEPS: [i128; 4] = [10, 20, 25, 50];
    let mut e = target.log10().floor() as i32 - 1;
    let mut at = 0;
    let next = |e: &mut i32, at: &mut usize| {
        *at += 1;
        if *at == STEPS.len() {
            *at = 0;
            *e += 1;
        }
    };
    loop {
        let (mut e2, mut at2) = (e, at);
        next(&mut e2, &mut at2);
        if round_number(1, STEPS[at2], e2) > target {
            break;
        }
        (e, at) = (e2, at2);
    }
    loop {
        let width = round_number(1, STEPS[at], e);
        let first = snap_wide(low / width);
        let start = round_number(first, STEPS[at], e);
        let bins = snap((high - start) / width) + 1;
        if (1..=MOST_BINS as i64).contains(&bins) {
            return Axis { start, width, bins: bins as usize };
        }
        next(&mut e, &mut at);
    }
}

/// `snap` for a quotient that can be large, where a double's own rounding passes a billionth.
fn snap_wide(q: f64) -> i128 {
    let r = (q + 0.5).floor();
    if (q - r).abs() <= NEAR.max(4.0 * f64::EPSILON * q.abs()) { r as i128 } else { q.floor() as i128 }
}

fn too_many() -> EngineError {
    EngineError::new(format!("These widths make more than {MOST_BINS} bins along an axis: give wider ones."))
}

fn axis(input: &BinnedInput, values: &[f64], bins: Option<usize>, width: Option<f64>, start: Option<f64>) -> Result<Axis, EngineError> {
    let low = values.iter().copied().fold(f64::INFINITY, f64::min);
    let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    match input.rule {
        BinRule::Auto => {
            let c = centred(values);
            Ok(automatic(low, high, (c.ss / (c.n - 1) as f64).sqrt(), c.n))
        }
        BinRule::Count => {
            let bins = bins
                .filter(|b| (1..=MOST_BINS).contains(b))
                .ok_or_else(|| EngineError::new(format!("Give from 1 to {MOST_BINS} bins along each axis.")))?;
            let width = (high - low) / bins as f64;
            let start = if input.shape == BinShape::Hexagons { low + width / 2.0 } else { low };
            Ok(Axis { start, width, bins })
        }
        BinRule::Width => {
            let width =
                width.filter(|w| *w > 0.0 && w.is_finite()).ok_or_else(|| EngineError::new("Each bin width must be a number above 0."))?;
            let anchor = start.filter(|s| s.is_finite()).unwrap_or(0.0);
            let first = (low - anchor) / width;
            if first.abs() > 1e12 || (high - low) / width > MOST_BINS as f64 {
                return Err(too_many());
            }
            let start = anchor + width * snap_wide(first) as f64;
            let bins = snap((high - start) / width) + 1;
            if bins > MOST_BINS as i64 {
                return Err(too_many());
            }
            Ok(Axis { start, width, bins: bins.max(1) as usize })
        }
    }
}

pub fn binned_scatterplot(input: &BinnedInput) -> Result<BinnedOutput, EngineError> {
    let length = input.x.len().max(input.y.len());
    let (mut xs, mut ys, mut missing) = (Vec::with_capacity(length), Vec::with_capacity(length), 0);
    let at = |column: &[Option<f64>], i: usize| column.get(i).copied().flatten().filter(|v| v.is_finite());
    for i in 0..length {
        match (at(&input.x, i), at(&input.y, i)) {
            (Some(x), Some(y)) => {
                xs.push(x + 0.0);
                ys.push(y + 0.0);
            }
            (None, None) => {}
            _ => missing += 1,
        }
    }
    let n = xs.len();
    if n < 2 {
        return Err(EngineError::new("Give at least 2 rows with both X and Y."));
    }
    in_square_range(&xs)?;
    in_square_range(&ys)?;
    if xs.iter().all(|x| *x == xs[0]) || ys.iter().all(|y| *y == ys[0]) {
        return Err(EngineError::new("X and Y each need at least two different values."));
    }
    let x_axis = axis(input, &xs, input.x_bins, input.x_width, input.x_start)?;
    let y_axis = axis(input, &ys, input.y_bins, input.y_width, input.y_start)?;
    let hexagons = input.shape == BinShape::Hexagons;
    let (last_i, last_j) = (x_axis.bins as i64 - 1, y_axis.bins as i64 - 1);
    let by_count = input.rule == BinRule::Count;

    // Every cell a point can reach: hexagons spill half a width past each end, and a row past the last.
    let (wide, tall) = (x_axis.bins + 2, y_axis.bins + 1);
    let mut counts = vec![0u64; wide * tall];
    for (&x, &y) in xs.iter().zip(&ys) {
        let (u, v) = ((x - x_axis.start) / x_axis.width, (y - y_axis.start) / y_axis.width);
        let (i, j) = if hexagons {
            let below = v.floor() as i64;
            let place = |j: i64| {
                let j = if by_count { j.clamp(0, last_j) } else { j };
                let off = if j.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
                // The largest value, half a width past the last centre, stays in the last hexagon.
                let i = if by_count { snap(u - off + 0.5).min(last_i) } else { snap(u - off + 0.5) };
                let (du, dv) = (u - off - i as f64, v - j as f64);
                (du * du + 0.75 * dv * dv, i, j)
            };
            let (low, up) = (place(below), place(below + 1));
            let best = if up.0 <= low.0 + NEAR { up } else { low };
            (best.1, best.2)
        } else {
            let (i, j) = (snap(u), snap(v));
            if by_count { (i.min(last_i), j.min(last_j)) } else { (i, j) }
        };
        let (i, j) = (i.clamp(-1, last_i + 1), j.clamp(0, last_j + 1));
        counts[j as usize * wide + (i + 1) as usize] += 1;
    }
    let cells: Vec<Bin> = counts
        .iter()
        .enumerate()
        .filter(|(_, count)| **count > 0)
        .map(|(k, &count)| {
            let (i, j) = ((k % wide) as i64 - 1, (k / wide) as i64);
            let across = if !hexagons || j % 2 == 1 { 0.5 } else { 0.0 };
            let up = if hexagons { 0.0 } else { 0.5 };
            Bin { i, j, x: x_axis.start + (i as f64 + across) * x_axis.width, y: y_axis.start + (j as f64 + up) * y_axis.width, count }
        })
        .collect();
    let mut order: Vec<u64> = cells.iter().map(|c| c.count).collect();
    order.sort_unstable_by(|a, b| b.cmp(a));
    let (mut half, mut held) = (0, 0u64);
    while 2 * held < n as u64 {
        held += order[half];
        half += 1;
    }

    let columns = if input.means {
        let left = if hexagons { x_axis.start - x_axis.width / 2.0 } else { x_axis.start };
        let mut by_column: Vec<Vec<f64>> = vec![Vec::new(); x_axis.bins + 1];
        for (&x, &y) in xs.iter().zip(&ys) {
            let c = snap((x - left) / x_axis.width).clamp(0, if by_count { last_i } else { last_i + 1 });
            by_column[c as usize].push(y);
        }
        by_column
            .iter()
            .enumerate()
            .filter(|(_, values)| !values.is_empty())
            .map(|(c, values)| {
                let centre = centred(values);
                let count = centre.n as f64;
                ColumnMean {
                    from: left + c as f64 * x_axis.width,
                    to: left + (c + 1) as f64 * x_axis.width,
                    n: centre.n,
                    mean: centre.mean,
                    se: if centre.n > 1 { (centre.ss / (count - 1.0) / count).sqrt() } else { f64::NAN },
                }
            })
            .collect()
    } else {
        Vec::new()
    };

    let (_, r, _, _, p) = correlation_pair(&xs, &ys, CorrelationMethod::Pearson, 0.95);
    let line = line_fit(&xs, &ys);
    Ok(BinnedOutput {
        n,
        missing,
        x_start: x_axis.start,
        y_start: y_axis.start,
        x_width: x_axis.width,
        y_width: y_axis.width,
        x_bins: x_axis.bins,
        y_bins: y_axis.bins,
        fullest: order[0],
        half,
        singles: order.iter().filter(|c| **c == 1).count(),
        cells,
        columns,
        r,
        p,
        slope: line.slope,
        intercept: line.intercept,
        s: line.s,
    })
}
