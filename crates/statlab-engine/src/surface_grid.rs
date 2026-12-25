//! Graph › 3D › Contour plot, 3D surface plot and 3D wireframe plot: the grid of Z over X and Y
//! that the three plots draw.
//!
//! - The rows used are those where X, Y and Z all have a value; a row with nothing at all is not
//!   counted, and every other row left out is a missing one. −0 is read as 0.
//! - On a grid: when every combination of X's different values and Y's has at least one row (and
//!   neither has more than 101 values), the grid is those values, and each node is the mean of its
//!   rows (taken in two passes, the second adding the mean of the departures from the first, so
//!   values near 10¹⁵ that differ in their last digits keep them).
//! - Otherwise the data are spread over a regular mesh of m × m nodes from the smallest X to the
//!   largest and the smallest Y to the largest, xᵢ = x_min + (x_max − x_min)·i/(m − 1), the last
//!   node the largest itself; each node takes the weighted mean of every row, by Shepard's inverse
//!   distance with power 2, the distance taken with X and Y each scaled to [0, 1] by its range so
//!   that neither unit outweighs the other. Each weight is d²_min/d²ᵢ (the nearest row's weight 1,
//!   so no weight overflows), and the mean is z̄ + Σwᵢ(zᵢ − z̄)/Σwᵢ with every sum correctly
//!   rounded; a node on a row (d² = 0) takes the mean of the rows there. The surface never leaves
//!   the range of Z, and it passes through every row.
//! - The contour levels: given a count from 1 to 6, evenly spaced between the grid's lowest and
//!   highest values, zmin + i(zmax − zmin)/(n + 1); otherwise round values: the smallest step
//!   s = c·10ᵉ with c ∈ {1, 2, 2.5, 5} for which the grid's range is at most 6 steps (so the bands between
//!   them, at most 7, each take a color of the plots' 7-step ramp), and every
//!   multiple of s strictly between its lowest and highest values, each read from its decimal
//!   digits (k·c and e), so it is exactly the double nearest the round number (two that round to
//!   the same double are one level).
//! - The highest and lowest points: of the nodes on a grid, of the rows otherwise (the first in
//!   order where several tie), and whether each lies on the edge of the region the data cover.
//!
//! The Show-code Python (statlab-report's `scripts/surface_grid.rs`) computes the same with
//! `math.fsum`, and scripts/references/surfacePlots.py holds the engine to exact fractions.

use serde::{Deserialize, Serialize};
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::anova::remainder;

/// The most different values of X or of Y taken as a grid as they are.
pub const MOST_GRID: usize = 101;
/// The fewest and the most nodes along each side of the mesh.
pub const FEWEST_MESH: usize = 2;
pub const MOST_MESH: usize = 100;
/// The mesh's nodes along each side when none is given.
pub const DEFAULT_MESH: usize = 25;
/// The most contour levels.
pub const MOST_LEVELS: usize = 6;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceGridInput {
    pub x: Vec<Option<f64>>,
    pub y: Vec<Option<f64>>,
    pub z: Vec<Option<f64>>,
    /// The mesh's nodes along each side, for data not on a grid.
    #[serde(default = "default_mesh")]
    pub mesh: usize,
    /// How many contour levels, evenly spaced; 0 for round values.
    #[serde(default)]
    pub levels: usize,
}

fn default_mesh() -> usize {
    DEFAULT_MESH
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Extreme {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// Whether it lies on the edge of the region the data cover.
    pub edge: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceGrid {
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    /// Whether the data lie on a grid, drawn as they are; otherwise interpolated.
    pub grid: bool,
    /// The rows that share their X and Y with a row before them.
    pub repeats: usize,
    pub xs: Vec<f64>,
    pub ys: Vec<f64>,
    /// The value at each node, row by row along Y and then along X: z[j][i] at (xs[i], ys[j]).
    pub z: Vec<Vec<f64>>,
    pub z_min: f64,
    pub z_max: f64,
    pub levels: Vec<f64>,
    pub highest: Extreme,
    pub lowest: Extreme,
    /// The rows, as (x, y, z), when the grid is interpolated.
    pub points: Vec<[f64; 3]>,
}

/// The mean in two passes, as one-way ANOVA takes its means.
pub(crate) fn mean(values: &[f64]) -> f64 {
    let rough = fsum(values.iter().copied()) / values.len() as f64;
    rough + remainder(values, rough)
}

/// Shepard's mean of `values`, each weighted by the inverse of its squared distance `d2`, worked as
/// their mean `centre` plus the weighted mean of their departures from it; the mean of those at a
/// distance of 0 when there are any. Each weight is the nearest one's d² over its own, so none
/// overflows.
pub(crate) fn inverse_distance(d2: &[f64], values: &[f64], centre: f64, departures: &[f64]) -> f64 {
    let on: Vec<f64> = d2.iter().zip(values).filter(|(d, _)| **d == 0.0).map(|(_, v)| *v).collect();
    if !on.is_empty() {
        return mean(&on);
    }
    let nearest = d2.iter().copied().fold(f64::INFINITY, f64::min);
    let weights: Vec<f64> = d2.iter().map(|d| nearest / d).collect();
    let top = fsum(weights.iter().zip(departures).map(|(w, d)| w * d));
    centre + top / fsum(weights.iter().copied())
}

/// The different values, in order.
fn distinct(values: &[f64]) -> Vec<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    sorted.dedup();
    sorted
}

/// A round number k·c·10ᵉ, as the double nearest its decimal digits; `c10` is 10c.
pub(crate) fn round_number(k: i128, c10: i128, e: i32) -> f64 {
    format!("{}e{}", k * c10, e - 1).parse().unwrap_or(f64::NAN)
}

/// The contour levels between the grid's lowest and highest values.
pub fn contour_levels(low: f64, high: f64, count: usize) -> Vec<f64> {
    let range = high - low;
    if range.is_nan() || range <= 0.0 || !range.is_finite() {
        return Vec::new();
    }
    if count > 0 {
        let parts = (count + 1) as f64;
        return (1..=count).map(|i| low + i as f64 * (high - low) / parts).filter(|v| *v > low && *v < high).collect();
    }
    let mut e = range.log10().floor() as i32 - 3;
    loop {
        for c10 in [10i128, 20, 25, 50] {
            let step = round_number(1, c10, e);
            if step > 0.0 && range / step <= MOST_LEVELS as f64 {
                let mut k = (low / step).floor() as i128 - 1;
                let mut levels = Vec::new();
                loop {
                    let level = round_number(k, c10, e);
                    if level.is_nan() || level >= high {
                        break;
                    }
                    if level > low && levels.last() != Some(&level) {
                        levels.push(level);
                    }
                    k += 1;
                }
                return levels;
            }
        }
        e += 1;
    }
}

/// The grid of Z over X and Y, with its contour levels.
pub fn surface_grid(input: &SurfaceGridInput) -> Result<SurfaceGrid, EngineError> {
    let rows = input.x.len().max(input.y.len()).max(input.z.len());
    let at = |column: &[Option<f64>], i: usize| column.get(i).copied().flatten();
    let (mut xs, mut ys, mut zs) = (Vec::new(), Vec::new(), Vec::new());
    let mut missing = 0;
    for i in 0..rows {
        let (x, y, z) = (at(&input.x, i), at(&input.y, i), at(&input.z, i));
        match (x, y, z) {
            (Some(x), Some(y), Some(z)) => {
                if !(x.is_finite() && y.is_finite() && z.is_finite()) {
                    return Err(EngineError::new("X, Y and Z must be finite numbers."));
                }
                xs.push(x + 0.0);
                ys.push(y + 0.0);
                zs.push(z + 0.0);
            }
            (None, None, None) => {}
            _ => missing += 1,
        }
    }
    let n = xs.len();
    if n < 3 {
        return Err(EngineError::new("Give at least 3 rows with X, Y and Z."));
    }
    if !(FEWEST_MESH..=MOST_MESH).contains(&input.mesh) {
        return Err(EngineError::new(format!("The mesh must have from {FEWEST_MESH} to {MOST_MESH} nodes a side.")));
    }
    if input.levels > MOST_LEVELS {
        return Err(EngineError::new(format!("Give at most {MOST_LEVELS} contour levels.")));
    }
    let (x_values, y_values) = (distinct(&xs), distinct(&ys));
    if x_values.len() < 2 || y_values.len() < 2 {
        return Err(EngineError::new("X and Y each need at least two different values."));
    }
    let (x_low, x_high) = (x_values[0], x_values[x_values.len() - 1]);
    let (y_low, y_high) = (y_values[0], y_values[y_values.len() - 1]);
    let (x_range, y_range) = (x_high - x_low, y_high - y_low);
    let z_low = zs.iter().copied().fold(f64::INFINITY, f64::min);
    let z_high = zs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if !(x_range.is_finite() && y_range.is_finite() && (z_high - z_low).is_finite()) {
        return Err(EngineError::new("X, Y or Z spans too wide a range to draw."));
    }

    // Each row's place on the grid of X's and Y's different values.
    let x_index: Vec<usize> = xs.iter().map(|x| x_values.partition_point(|v| v < x)).collect();
    let y_index: Vec<usize> = ys.iter().map(|y| y_values.partition_point(|v| v < y)).collect();
    let (nx, ny) = (x_values.len(), y_values.len());
    let mut cells: Vec<Vec<f64>> = vec![Vec::new(); if nx <= MOST_GRID && ny <= MOST_GRID { nx * ny } else { 0 }];
    let mut seen = std::collections::HashSet::new();
    let mut repeats = 0;
    for i in 0..n {
        if !seen.insert((x_index[i], y_index[i])) {
            repeats += 1;
        }
        if !cells.is_empty() {
            cells[y_index[i] * nx + x_index[i]].push(zs[i]);
        }
    }
    let grid = !cells.is_empty() && cells.iter().all(|c| !c.is_empty());
    let edge = |x: f64, y: f64| x == x_low || x == x_high || y == y_low || y == y_high;

    let (node_x, node_y, z, points) = if grid {
        let z: Vec<Vec<f64>> = (0..ny).map(|j| (0..nx).map(|i| mean(&cells[j * nx + i])).collect()).collect();
        (x_values, y_values, z, Vec::new())
    } else {
        let m = input.mesh;
        let nodes = |low: f64, high: f64| -> Vec<f64> {
            (0..m).map(|i| if i == m - 1 { high } else { low + (high - low) * i as f64 / (m - 1) as f64 }).collect()
        };
        let (node_x, node_y) = (nodes(x_low, x_high), nodes(y_low, y_high));
        let u: Vec<f64> = xs.iter().map(|x| (x - x_low) / x_range).collect();
        let v: Vec<f64> = ys.iter().map(|y| (y - y_low) / y_range).collect();
        let centre = mean(&zs);
        let departures: Vec<f64> = zs.iter().map(|z| z - centre).collect();
        let mut z = Vec::with_capacity(m);
        let mut d2 = vec![0.0; n];
        for &ny_node in &node_y {
            let vn = (ny_node - y_low) / y_range;
            let mut line = Vec::with_capacity(m);
            for &nx_node in &node_x {
                let un = (nx_node - x_low) / x_range;
                for k in 0..n {
                    let (du, dv) = (u[k] - un, v[k] - vn);
                    d2[k] = du * du + dv * dv;
                }
                line.push(inverse_distance(&d2, &zs, centre, &departures));
            }
            z.push(line);
        }
        let points = (0..n).map(|k| [xs[k], ys[k], zs[k]]).collect();
        (node_x, node_y, z, points)
    };

    let z_min = z.iter().flatten().copied().fold(f64::INFINITY, f64::min);
    let z_max = z.iter().flatten().copied().fold(f64::NEG_INFINITY, f64::max);
    let candidates: Vec<(f64, f64, f64)> = if grid {
        (0..node_y.len()).flat_map(|j| (0..node_x.len()).map(move |i| (i, j))).map(|(i, j)| (node_x[i], node_y[j], z[j][i])).collect()
    } else {
        (0..n).map(|k| (xs[k], ys[k], zs[k])).collect()
    };
    let pick = |better: fn(f64, f64) -> bool| {
        let mut best = candidates[0];
        for &c in &candidates[1..] {
            if better(c.2, best.2) {
                best = c;
            }
        }
        Extreme { x: best.0, y: best.1, z: best.2, edge: edge(best.0, best.1) }
    };
    let highest = pick(|a, b| a > b);
    let lowest = pick(|a, b| a < b);
    let levels = contour_levels(z_min, z_max, input.levels);
    Ok(SurfaceGrid { n, missing, grid, repeats, xs: node_x, ys: node_y, z, z_min, z_max, levels, highest, lowest, points })
}
