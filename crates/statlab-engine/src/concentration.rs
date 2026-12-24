//! The concentration chart (P5): where defects fall on a part, counted by zone or by the cells of a
//! grid over the part, and whether they pile up somewhere more than an even spread would put them.
//!
//! - **Zones**: each row a defect and its zone, or a zone with its count (a column of counts); each
//!   zone's area if the zones differ in size (equal areas otherwise).
//! - **Grid**: each row a defect's x and y on the part (or a spot with its count), counted in a grid
//!   of columns × rows of equal cells over the part's extent (given, or the data's range); a point on
//!   the far edge falls in the last cell, and points outside the extent are left out and counted.
//! - **The test**: with p_i each zone's share of the area and N the defects, each zone expects
//!   E_i = N·p_i, and Pearson's χ² = Σ (O_i − E_i)²/E_i on k − 1 degrees of freedom tests an even
//!   spread (each sum correctly rounded, so tables that are permutations of each other tie exactly).
//!   When an expected count is below 5 the χ² distribution is a poor guide, so the p-value is also
//!   worked out exactly, as the multinomial chance of a table at least as far from even (every
//!   table of N into k zones, when there are few enough), or by simulation: tables of N defects each
//!   dropped by NumPy's `default_rng(seed).random()` into the zones by the cumulative shares
//!   (`searchsorted(..., side="right")`, as `Generator.choice` with p does), the p-value
//!   (1 + extreme)/(1 + simulations). A table is as far from even when its χ² is within 1e-9 of the
//!   observed one's or above.
//! - **Where**: each zone's density (O/E), its standardized deviation (O − E)/√E, and the densest
//!   zones that hold at least half the defects, with their share of the area.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::numpy_random::NumpyRandom;
use statlab_core::pymath::lgamma;
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::basic_tests::chi2_ge;
use crate::factor_plots::Factor;

/// The most zones, or cells of a grid.
pub const MOST_ZONES: usize = 10_000;
/// The most cells along a side of a grid.
pub const MOST_SIDE: usize = 100;
/// The most defects counted.
pub const MOST_DEFECTS: f64 = 1e9;
/// The most tables enumerated, times the zones, for the exact p-value.
pub const MOST_EXACT_WORK: f64 = 2e6;
/// The most draws (defects × simulations) for the simulated p-value.
pub const MOST_DRAWS: f64 = 2e7;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConcentrationInput {
    /// "zones" or "grid".
    pub layout: String,
    /// Each row's zone.
    #[serde(default)]
    pub zones: Option<Factor>,
    /// Each row's x and y on the part.
    #[serde(default)]
    pub x: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub y: Option<Vec<Option<f64>>>,
    /// Each row's count; none for one defect a row.
    #[serde(default)]
    pub counts: Option<Vec<Option<f64>>>,
    /// Each row's zone area (zones only); none for equal areas.
    #[serde(default)]
    pub areas: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub columns: usize,
    #[serde(default)]
    pub rows: usize,
    #[serde(default)]
    pub x_range: Option<[f64; 2]>,
    #[serde(default)]
    pub y_range: Option<[f64; 2]>,
    pub seed: f64,
    pub simulations: f64,
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// The z(x) a row adds: its count, or 1.
fn row_count(counts: &Option<Vec<Option<f64>>>, row: usize) -> Result<Option<f64>, EngineError> {
    match counts {
        None => Ok(Some(1.0)),
        Some(counts) => match counts.get(row).copied().flatten() {
            None => Ok(None),
            Some(c) if c >= 0.0 && c.fract() == 0.0 && c <= MOST_DEFECTS => Ok(Some(c)),
            Some(_) => Err(err("The counts must be whole numbers of 0 or more.")),
        },
    }
}

/// The edges of `n` equal cells from `lo` to `hi`.
fn edges(lo: f64, hi: f64, n: usize) -> Vec<f64> {
    (0..=n).map(|i| if i == n { hi } else { lo + (hi - lo) * i as f64 / n as f64 }).collect()
}

/// The cell of a value along a side, or None outside it.
fn cell_of(v: f64, lo: f64, hi: f64, n: usize) -> Option<usize> {
    if !(v >= lo && v <= hi) {
        return None;
    }
    let at = ((v - lo) / (hi - lo) * n as f64).floor();
    Some((at.max(0.0) as usize).min(n - 1))
}

fn range_of(values: &[f64]) -> [f64; 2] {
    [values.iter().copied().fold(f64::INFINITY, f64::min), values.iter().copied().fold(f64::NEG_INFINITY, f64::max)]
}

/// Pearson's χ² of counts against expected counts, correctly rounded.
fn chi_square(observed: &[f64], expected: &[f64]) -> f64 {
    fsum(observed.iter().zip(expected).map(|(o, e)| (o - e) * (o - e) / e))
}

pub fn concentration(input: &ConcentrationInput) -> Result<Value, EngineError> {
    let (observed, areas): (Vec<f64>, Vec<f64>);
    let (mut missing, mut outside) = (0.0f64, 0.0f64);
    let mut grid = Value::Null;
    match input.layout.as_str() {
        "zones" => {
            let zones = input.zones.as_ref().ok_or_else(|| err("Choose the column of zones."))?;
            if zones.of.iter().flatten().any(|&level| level >= zones.levels) {
                return Err(err("A row names a zone the column does not have."));
            }
            let k = zones.levels;
            if k < 2 {
                return Err(err("A concentration chart needs at least 2 zones."));
            }
            if k > MOST_ZONES {
                return Err(EngineError::new(format!("A concentration chart takes at most {MOST_ZONES} zones.")));
            }
            let mut counted = vec![0.0; k];
            let mut area: Vec<Option<f64>> = vec![None; k];
            for (row, zone) in zones.of.iter().enumerate() {
                let count = row_count(&input.counts, row)?;
                if let Some(areas) = &input.areas
                    && let (Some(zone), Some(a)) = (zone, areas.get(row).copied().flatten())
                {
                    if !(a > 0.0 && a.is_finite()) {
                        return Err(err("Each zone's area must be above 0."));
                    }
                    match area[*zone] {
                        Some(before) if before != a => return Err(err("A zone is given two different areas.")),
                        _ => area[*zone] = Some(a),
                    }
                }
                match (zone, count) {
                    (Some(zone), Some(c)) => counted[*zone] += c,
                    // A blank zone with a count; a blank cell of a column of zones is no defect.
                    (None, Some(c)) if input.counts.is_some() => missing += c,
                    (None, Some(_)) => {}
                    (_, None) => {}
                }
            }
            observed = counted;
            areas = if input.areas.is_some() {
                area.into_iter().collect::<Option<Vec<f64>>>().ok_or_else(|| err("Give every zone its area, or no areas at all."))?
            } else {
                vec![1.0; k]
            };
        }
        "grid" => {
            let (x, y) = (
                input.x.as_ref().ok_or_else(|| err("Choose the x and y columns."))?,
                input.y.as_ref().ok_or_else(|| err("Choose the x and y columns."))?,
            );
            let (columns, rows) = (input.columns, input.rows);
            if !(1..=MOST_SIDE).contains(&columns) || !(1..=MOST_SIDE).contains(&rows) || columns * rows < 2 {
                return Err(EngineError::new(format!("The grid takes from 1 to {MOST_SIDE} columns and rows, at least 2 cells in all.")));
            }
            let mut points = Vec::new();
            for row in 0..x.len().max(y.len()) {
                let count = row_count(&input.counts, row)?;
                match (x.get(row).copied().flatten(), y.get(row).copied().flatten()) {
                    (Some(a), Some(b)) if !(a.is_finite() && b.is_finite()) => return Err(err("A position is too large to work with.")),
                    (Some(a), Some(b)) => {
                        if let Some(c) = count {
                            points.push((a, b, c));
                        }
                    }
                    // A blank row, or a count with no position.
                    (None, None) => {
                        if input.counts.is_some() {
                            missing += count.unwrap_or(0.0);
                        }
                    }
                    _ => missing += count.unwrap_or(0.0),
                }
            }
            if points.is_empty() {
                return Err(err("No defect has both its x and its y."));
            }
            let xs: Vec<f64> = points.iter().map(|p| p.0).collect();
            let ys: Vec<f64> = points.iter().map(|p| p.1).collect();
            let xr = input.x_range.unwrap_or_else(|| range_of(&xs));
            let yr = input.y_range.unwrap_or_else(|| range_of(&ys));
            for r in [xr, yr] {
                if !(r[0].is_finite() && r[1].is_finite() && r[0] < r[1] && (r[1] - r[0]).is_finite()) {
                    return Err(err(
                        "The part's extent must run from a lower to a higher number on each side; give it when every defect sits on one line.",
                    ));
                }
            }
            let mut counts = vec![vec![0.0; columns]; rows];
            for (a, b, c) in points {
                match (cell_of(a, xr[0], xr[1], columns), cell_of(b, yr[0], yr[1], rows)) {
                    (Some(i), Some(j)) => counts[j][i] += c,
                    _ => outside += c,
                }
            }
            observed = counts.iter().flatten().copied().collect();
            areas = vec![1.0; columns * rows];
            grid = json!({
                "columns": columns,
                "rows": rows,
                "xEdges": edges(xr[0], xr[1], columns),
                "yEdges": edges(yr[0], yr[1], rows),
                "counts": counts,
            });
        }
        _ => return Err(err("The defects are given by zone or on a grid.")),
    }
    let k = observed.len();
    let n = fsum(observed.iter().copied());
    if n > MOST_DEFECTS {
        return Err(err("A concentration chart takes at most 1,000,000,000 defects."));
    }
    if n < 1.0 {
        return Err(err("There are no defects to chart."));
    }
    let total_area = fsum(areas.iter().copied());
    let shares: Vec<f64> = areas.iter().map(|a| a / total_area).collect();
    let expected: Vec<f64> = shares.iter().map(|p| n * p).collect();
    let statistic = chi_square(&observed, &expected);
    let df = k - 1;
    let p = chi2_ge(statistic, df as f64);
    let contributions: Vec<f64> = observed.iter().zip(&expected).map(|(o, e)| (o - e) * (o - e) / e).collect();
    let residuals: Vec<f64> = observed.iter().zip(&expected).map(|(o, e)| (o - e) / e.sqrt()).collect();
    let densities: Vec<f64> = observed.iter().zip(&expected).map(|(o, e)| o / e).collect();
    let smallest = expected.iter().copied().fold(f64::INFINITY, f64::min);
    let small = expected.iter().filter(|&&e| e < 5.0).count();

    // The densest zones that hold at least half the defects.
    let mut order: Vec<usize> = (0..k).collect();
    order.sort_by(|&a, &b| densities[b].total_cmp(&densities[a]).then(a.cmp(&b)));
    let (mut held, mut half) = (0.0, Vec::new());
    for &i in &order {
        if 2.0 * held >= n {
            break;
        }
        held += observed[i];
        half.push(i);
    }
    let half_area = fsum(half.iter().map(|&i| shares[i]));
    let hottest = order[0];

    // The exact or simulated p-value when an expected count is small.
    let tolerance = 1e-9 * statistic.max(1.0);
    let small_p = if small == 0 {
        Value::Null
    } else {
        let tables = binomial(n + k as f64 - 1.0, k as f64 - 1.0);
        if tables * k as f64 <= MOST_EXACT_WORK {
            let p = exact(n as usize, &shares, &expected, statistic - tolerance);
            json!({ "method": "exact", "p": p, "tables": tables })
        } else if n * input.simulations <= MOST_DRAWS {
            let simulations = input.simulations;
            if !(simulations.fract() == 0.0 && (100.0..=1e6).contains(&simulations)) {
                return Err(err("The simulations must be a whole number from 100 to 1,000,000."));
            }
            if !(input.seed.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(&input.seed)) {
                return Err(err("The seed must be a whole number from 0 to 9007199254740991."));
            }
            let extreme = simulate(n as usize, &shares, &expected, statistic - tolerance, simulations as usize, input.seed as u128);
            json!({
                "method": "simulated",
                "p": (1.0 + extreme as f64) / (1.0 + simulations),
                "extreme": extreme,
                "simulations": simulations,
                "seed": input.seed,
            })
        } else {
            json!({ "method": "none" })
        }
    };
    Ok(json!({
        "layout": input.layout,
        "zones": k,
        "N": n,
        "missing": missing,
        "outside": outside,
        "observed": observed,
        "areas": areas,
        "shares": shares,
        "expected": expected,
        "contributions": contributions,
        "residuals": residuals,
        "densities": densities,
        "statistic": statistic,
        "df": df,
        "p": p,
        "small": small,
        "smallest": smallest,
        "smallP": small_p,
        "hottest": hottest,
        "half": half,
        "halfDefects": held / n,
        "halfArea": half_area,
        "grid": grid,
    }))
}

/// C(n, r) as a double (infinite past the largest).
fn binomial(n: f64, r: f64) -> f64 {
    let r = r.min(n - r);
    let mut out = 1.0;
    for i in 0..r as usize {
        out = out * (n - i as f64) / (i as f64 + 1.0);
        if !out.is_finite() {
            return f64::INFINITY;
        }
    }
    out.round()
}

/// The multinomial chance of every table of n defects in the zones whose χ² is at least `cutoff`.
fn exact(n: usize, shares: &[f64], expected: &[f64], cutoff: f64) -> f64 {
    let k = shares.len();
    let logs: Vec<f64> = shares.iter().map(|p| p.ln()).collect();
    let head = lgamma(n as f64 + 1.0);
    let mut table = vec![0usize; k];
    let mut chances = Vec::new();
    // Every table, last zone taking what is left, in lexicographic order.
    fn walk(zone: usize, left: usize, table: &mut [usize], visit: &mut dyn FnMut(&[usize])) {
        if zone + 1 == table.len() {
            table[zone] = left;
            visit(table);
            return;
        }
        for x in (0..=left).rev() {
            table[zone] = x;
            walk(zone + 1, left - x, table, visit);
        }
    }
    let mut observed = vec![0.0; k];
    walk(0, n, &mut table, &mut |table| {
        for (o, &x) in observed.iter_mut().zip(table) {
            *o = x as f64;
        }
        if chi_square(&observed, expected) >= cutoff {
            let log = head + fsum(table.iter().zip(&logs).map(|(&x, l)| if x == 0 { 0.0 } else { x as f64 * l - lgamma(x as f64 + 1.0) }));
            chances.push(log.exp());
        }
    });
    fsum(chances).min(1.0)
}

/// How many of `simulations` tables of n defects, dropped at random by the shares, have a χ² of at
/// least `cutoff`.
fn simulate(n: usize, shares: &[f64], expected: &[f64], cutoff: f64, simulations: usize, seed: u128) -> u64 {
    let k = shares.len();
    let mut cdf = Vec::with_capacity(k);
    let mut running = 0.0;
    for p in shares {
        running += p;
        cdf.push(running);
    }
    let last = cdf[k - 1];
    for c in &mut cdf {
        *c /= last;
    }
    let mut rng = NumpyRandom::new(seed);
    let mut counts = vec![0.0; k];
    let mut extreme = 0;
    for _ in 0..simulations {
        counts.iter_mut().for_each(|c| *c = 0.0);
        for _ in 0..n {
            let u = (rng.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0);
            let cell = cdf.partition_point(|&c| c <= u).min(k - 1);
            counts[cell] += 1.0;
        }
        if chi_square(&counts, expected) >= cutoff {
            extreme += 1;
        }
    }
    extreme
}
