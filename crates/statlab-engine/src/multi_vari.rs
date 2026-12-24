//! Stat › Quality Tools › Multi-vari chart and Variability chart (P5): a response grouped by one to
//! four factors, outermost first (an hour, then a shaft made in it, then a position on the shaft),
//! as a tree of groups whose leaves are the cells, each combination of every factor's levels that
//! has values.
//!
//! - Each cell's and each group's count, mean, median and (for a cell of 2 values or more) standard
//!   deviation, the smallest and largest value; the multi-vari chart joins each group's mean, or
//!   median, across its children at every level of the tree.
//! - The families of variation, as Seder's multi-vari study measures them (and the Learn article):
//!   at each level, the range of the children's centers within each group, averaged over the groups
//!   with two children or more; and within the cells, the average range of their values.
//! - The variance components by the random-effects analysis of variance on balanced data: the
//!   nested model (each factor within the ones before it) or, for the variability chart, the crossed
//!   one (every factor and every interaction). Each term's effect is its cell means less the effects
//!   of the terms inside it, its sum of squares Σ e² over the rows and its degrees of freedom its
//!   cells less theirs; the error is what the terms leave, or, with one value a cell, the deepest
//!   term itself. Each mean square's expectation is σ²_e + Σ_{U ⊇ T} (N/cells_U)·σ²_U (every factor
//!   random, as Searle, Casella and McCulloch's Variance Components, 1992, ch. 4, give it for
//!   balanced data), solved from the largest term down; an estimate below 0 is shown as 0, as the
//!   gage studies do, and the shares are of the total of the components so kept. A term with no
//!   degrees of freedom (a factor with one level, and the interactions it enters) is left out of
//!   the model and named (`dropped`).
//!
//! The values are worked as departures from the first one (so values a billion off keep the digits
//! that differ), in units of a power of two past 2^±128, every sum correctly rounded (`fsum`), so the
//! Show-code Python (statlab-report's `scripts/multi_vari.rs`, `math.fsum`) gives the same numbers;
//! scripts/references/multiVari.py holds the engine to mpmath at 40 digits.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use statlab_core::pymath::ldexp;
use statlab_core::sum::{fsum, np_median, sort_floats};

use crate::EngineError;
use crate::anova::unit_shift;

/// The most factors a chart takes.
pub const MOST_FACTORS: usize = 4;
/// The most levels a factor takes.
pub const MOST_LEVELS: usize = 100;
/// The most cells a chart draws.
pub const MOST_CELLS: usize = 1000;
/// The most values a chart takes.
pub const MOST_VALUES: usize = 100_000;

fn mean_choice() -> String {
    "mean".to_owned()
}

fn nested_choice() -> String {
    "nested".to_owned()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MultiVariInput {
    /// The number of levels of each factor, outermost first.
    pub levels: Vec<usize>,
    /// Each value's level of each factor (an index below that factor's number of levels).
    pub rows: Vec<Vec<usize>>,
    pub values: Vec<f64>,
    /// What the chart joins: each group's "mean" or "median".
    #[serde(default = "mean_choice")]
    pub center: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariabilityInput {
    pub levels: Vec<usize>,
    pub rows: Vec<Vec<usize>>,
    pub values: Vec<f64>,
    /// The variance components' model: "nested" or "crossed".
    #[serde(default = "nested_choice")]
    pub model: String,
}

/// A cell: one combination of every factor's levels.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cell {
    pub path: Vec<usize>,
    pub n: usize,
    pub mean: f64,
    pub median: f64,
    /// The mean or the median, as the chart joins them.
    pub center: f64,
    /// None with one value.
    pub sd: Option<f64>,
    pub min: f64,
    pub max: f64,
}

/// A group of cells: the levels of the first few factors.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub path: Vec<usize>,
    pub n: usize,
    pub mean: f64,
    pub median: f64,
    pub center: f64,
    /// Its first and last cell.
    pub first: usize,
    pub last: usize,
}

/// A family of variation: the range of the children's centers within each group of the level
/// above, averaged over the groups with two children or more.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Family {
    pub range: Option<f64>,
    /// The groups it averages.
    pub groups: usize,
}

/// A term of the analysis of variance and its variance component.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    /// The factors it takes in; the error's is none when it is the spread within the cells.
    pub term: Option<Vec<usize>>,
    pub df: f64,
    pub ss: f64,
    pub ms: f64,
    /// The component as solved, which may be below 0.
    pub estimate: f64,
    /// The component shown, below 0 taken as 0.
    pub variance: f64,
    /// Its share of the total of the components shown; none when they are all 0.
    pub share: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Components {
    /// "nested" or "crossed".
    pub model: String,
    pub sources: Vec<Source>,
    pub error: Source,
    pub total: f64,
    /// The terms with no degrees of freedom (a factor with one level, or one level within each
    /// group of the factor before it, and the interactions it enters), left out of the model.
    pub dropped: Vec<Vec<usize>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VariationOutput {
    pub n: usize,
    pub mean: f64,
    pub median: f64,
    pub sd: Option<f64>,
    pub center: String,
    pub cells: Vec<Cell>,
    /// The groups of each level above the cells, outermost first.
    pub groups: Vec<Vec<Group>>,
    /// The families of each factor, outermost first.
    pub families: Vec<Family>,
    /// The average range within the cells of two values or more.
    pub within: Option<f64>,
    pub within_cells: usize,
    pub components: Option<Components>,
    /// Why there are no components: "unbalanced", "notCrossed" or "noError".
    pub missing: Option<String>,
}

pub fn multi_vari(input: &MultiVariInput) -> Result<VariationOutput, EngineError> {
    if input.center != "mean" && input.center != "median" {
        return Err(EngineError::new("A multi-vari chart joins each group's mean or median."));
    }
    analyze(&input.levels, &input.rows, &input.values, &input.center, "nested", "A multi-vari chart")
}

pub fn variability(input: &VariabilityInput) -> Result<VariationOutput, EngineError> {
    if input.model != "nested" && input.model != "crossed" {
        return Err(EngineError::new("A variability chart's model is nested or crossed."));
    }
    analyze(&input.levels, &input.rows, &input.values, "mean", &input.model, "A variability chart")
}

/// The mean of values, a correctly rounded sum over the count.
fn mean(values: &[f64]) -> f64 {
    fsum(values.iter().copied()) / values.len() as f64
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sort_floats(&mut sorted);
    np_median(&sorted)
}

/// The sample standard deviation; none for fewer than 2 values.
fn sd(values: &[f64]) -> Option<f64> {
    if values.len() < 2 {
        return None;
    }
    let m = mean(values);
    Some((fsum(values.iter().map(|v| (v - m) * (v - m))) / (values.len() - 1) as f64).sqrt())
}

fn spread(values: &[f64]) -> f64 {
    let most = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let least = values.iter().copied().fold(f64::INFINITY, f64::min);
    most - least
}

fn analyze(
    levels: &[usize],
    rows: &[Vec<usize>],
    values: &[f64],
    center: &str,
    model: &str,
    what: &str,
) -> Result<VariationOutput, EngineError> {
    let k = levels.len();
    if k == 0 || k > MOST_FACTORS {
        return Err(EngineError::new(format!("{what} takes 1 to {MOST_FACTORS} factors.")));
    }
    if levels.iter().any(|&count| count == 0 || count > MOST_LEVELS) {
        return Err(EngineError::new(format!("{what} takes 1 to {MOST_LEVELS} levels a factor.")));
    }
    if rows.len() != values.len() {
        return Err(EngineError::new(format!("{what} needs each value's level of every factor.")));
    }
    if values.is_empty() {
        return Err(EngineError::new(format!("{what} needs at least one value.")));
    }
    if values.len() > MOST_VALUES {
        return Err(EngineError::new(format!("{what} takes at most {MOST_VALUES} values.")));
    }
    if rows.iter().any(|row| row.len() != k || row.iter().zip(levels).any(|(&level, &count)| level >= count)) {
        return Err(EngineError::new(format!("{what} needs each value's level of every factor.")));
    }
    if values.iter().any(|v| !v.is_finite()) {
        return Err(EngineError::new(format!("{what} needs finite values.")));
    }
    // The departures from the first value, in units of a power of two past 2^±128.
    let shift = unit_shift(values.iter());
    let origin = ldexp(values[0], shift);
    let d: Vec<f64> = values.iter().map(|&v| ldexp(v, shift) - origin).collect();
    let mut leaves: BTreeMap<Vec<usize>, Vec<usize>> = BTreeMap::new();
    for (row, path) in rows.iter().enumerate() {
        leaves.entry(path.clone()).or_default().push(row);
    }
    if leaves.len() > MOST_CELLS {
        return Err(EngineError::new(format!("{what} draws at most {MOST_CELLS} cells; these data have {}.", leaves.len())));
    }
    let back = |v: f64| ldexp(origin + v, -shift);
    let unscale = |v: f64| ldexp(v, -shift);
    let pick = |m: f64, md: f64| if center == "median" { md } else { m };
    let of = |rows: &[usize]| -> Vec<f64> { rows.iter().map(|&r| d[r]).collect() };
    let paths: Vec<Vec<usize>> = leaves.keys().cloned().collect();
    let cell_values: Vec<Vec<f64>> = leaves.values().map(|rows| of(rows)).collect();
    let cell_means: Vec<f64> = cell_values.iter().map(|v| mean(v)).collect();
    let cell_medians: Vec<f64> = cell_values.iter().map(|v| median(v)).collect();
    let cells: Vec<Cell> = paths
        .iter()
        .zip(&cell_values)
        .enumerate()
        .map(|(i, (path, v))| Cell {
            path: path.clone(),
            n: v.len(),
            mean: back(cell_means[i]),
            median: back(cell_medians[i]),
            center: back(pick(cell_means[i], cell_medians[i])),
            sd: sd(v).map(unscale),
            min: back(v.iter().copied().fold(f64::INFINITY, f64::min)),
            max: back(v.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
        })
        .collect();
    // The groups of each depth 1..k−1: the cells sharing their first `depth` levels, in order.
    let mut group_spans: Vec<Vec<(Vec<usize>, usize, usize)>> = Vec::new();
    for depth in 1..k {
        let mut spans: Vec<(Vec<usize>, usize, usize)> = Vec::new();
        for (i, path) in paths.iter().enumerate() {
            let prefix = path[..depth].to_vec();
            match spans.last_mut() {
                Some((last, _, end)) if *last == prefix => *end = i,
                _ => spans.push((prefix, i, i)),
            }
        }
        group_spans.push(spans);
    }
    let span_values = |first: usize, last: usize| -> Vec<f64> { cell_values[first..=last].iter().flatten().copied().collect() };
    let mut group_centers: Vec<Vec<f64>> = Vec::new();
    let groups: Vec<Vec<Group>> = group_spans
        .iter()
        .map(|spans| {
            let mut centers = Vec::new();
            let out = spans
                .iter()
                .map(|(path, first, last)| {
                    let v = span_values(*first, *last);
                    let (m, md) = (mean(&v), median(&v));
                    centers.push(pick(m, md));
                    Group {
                        path: path.clone(),
                        n: v.len(),
                        mean: back(m),
                        median: back(md),
                        center: back(pick(m, md)),
                        first: *first,
                        last: *last,
                    }
                })
                .collect();
            group_centers.push(centers);
            out
        })
        .collect();
    // The families: at depth j (1..k), within each group of depth j − 1 the range of its children's centers.
    let leaf_centers: Vec<f64> = cell_means.iter().zip(&cell_medians).map(|(&m, &md)| pick(m, md)).collect();
    let mut families = Vec::new();
    for depth in 1..=k {
        let (children, child_paths): (&[f64], Vec<&[usize]>) = if depth == k {
            (&leaf_centers, paths.iter().map(Vec::as_slice).collect())
        } else {
            (&group_centers[depth - 1], group_spans[depth - 1].iter().map(|(path, _, _)| path.as_slice()).collect())
        };
        let mut by_parent: BTreeMap<&[usize], Vec<f64>> = BTreeMap::new();
        for (path, &c) in child_paths.iter().zip(children) {
            by_parent.entry(&path[..depth - 1]).or_default().push(c);
        }
        let ranges: Vec<f64> = by_parent.values().filter(|v| v.len() >= 2).map(|v| spread(v)).collect();
        families.push(Family { range: (!ranges.is_empty()).then(|| unscale(mean(&ranges))), groups: ranges.len() });
    }
    let within_ranges: Vec<f64> = cell_values.iter().filter(|v| v.len() >= 2).map(|v| spread(v)).collect();
    let within = (!within_ranges.is_empty()).then(|| unscale(mean(&within_ranges)));
    let (components, missing) = match components(levels.len(), rows, &d, &paths, &cell_values, &group_spans, model) {
        Ok(mut found) => {
            let scale = |v: &mut f64| *v = ldexp(*v, -2 * shift);
            for source in found.sources.iter_mut().chain(std::iter::once(&mut found.error)) {
                scale(&mut source.ss);
                scale(&mut source.ms);
                scale(&mut source.estimate);
                scale(&mut source.variance);
            }
            scale(&mut found.total);
            (Some(found), None)
        }
        Err(reason) => (None, Some(reason.to_owned())),
    };
    Ok(VariationOutput {
        n: values.len(),
        mean: back(mean(&d)),
        median: back(median(&d)),
        sd: sd(&d).map(unscale),
        center: center.to_owned(),
        cells,
        groups,
        families,
        within,
        within_cells: within_ranges.len(),
        components,
        missing,
    })
}

/// The variance components of the nested or crossed random-effects model, on balanced data.
fn components(
    k: usize,
    rows: &[Vec<usize>],
    d: &[f64],
    paths: &[Vec<usize>],
    cell_values: &[Vec<f64>],
    group_spans: &[Vec<(Vec<usize>, usize, usize)>],
    model: &str,
) -> Result<Components, &'static str> {
    let n = d.len();
    let per_cell = cell_values[0].len();
    if cell_values.iter().any(|v| v.len() != per_cell) {
        return Err("unbalanced");
    }
    let mut terms: Vec<Vec<usize>> = if model == "nested" {
        // Each group of a depth has the same number of children.
        for depth in 0..k {
            let children: Vec<usize> = if depth + 1 == k {
                let mut counts: BTreeMap<&[usize], usize> = BTreeMap::new();
                for path in paths {
                    *counts.entry(&path[..depth]).or_default() += 1;
                }
                counts.into_values().collect()
            } else {
                let mut counts: BTreeMap<&[usize], usize> = BTreeMap::new();
                for (path, _, _) in &group_spans[depth] {
                    *counts.entry(&path[..depth]).or_default() += 1;
                }
                counts.into_values().collect()
            };
            if children.iter().any(|&c| c != children[0]) {
                return Err("unbalanced");
            }
        }
        (1..=k).map(|depth| (0..depth).collect()).collect()
    } else {
        // Every combination of the levels present has values.
        let present: usize = (0..k)
            .map(|f| {
                let mut seen: Vec<usize> = paths.iter().map(|path| path[f]).collect();
                seen.sort_unstable();
                seen.dedup();
                seen.len()
            })
            .product();
        if present != paths.len() {
            return Err("notCrossed");
        }
        let mut all: Vec<Vec<usize>> = (1..(1usize << k)).map(|mask| (0..k).filter(|f| mask >> f & 1 == 1).collect()).collect();
        all.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
        all
    };
    let full: Vec<usize> = (0..k).collect();
    // With one value a cell the deepest term is the error.
    let error_term = if per_cell == 1 {
        terms.retain(|term| *term != full);
        Some(full)
    } else {
        None
    };
    let key = |row: usize, term: &[usize]| -> Vec<usize> { term.iter().map(|&f| rows[row][f]).collect() };
    let grand = mean(d);
    // Each term's effects, from the terms inside it, smallest first.
    let mut effects: Vec<BTreeMap<Vec<usize>, f64>> = Vec::new();
    let mut counts: Vec<usize> = Vec::new();
    let mut dfs: Vec<f64> = Vec::new();
    for (t, term) in terms.iter().enumerate() {
        let mut groups: BTreeMap<Vec<usize>, Vec<f64>> = BTreeMap::new();
        for (row, &v) in d.iter().enumerate() {
            groups.entry(key(row, term)).or_default().push(v);
        }
        let inside: Vec<usize> = (0..t).filter(|&s| terms[s].iter().all(|f| term.contains(f))).collect();
        let mut effect = BTreeMap::new();
        for (cell, v) in &groups {
            let mut e = mean(v) - grand;
            for &s in &inside {
                let sub: Vec<usize> = terms[s].iter().map(|f| cell[term.iter().position(|g| g == f).unwrap_or(0)]).collect();
                e -= effects[s][&sub];
            }
            effect.insert(cell.clone(), e);
        }
        let df = groups.len() as f64 - 1.0 - inside.iter().map(|&s| dfs[s]).sum::<f64>();
        counts.push(groups.len());
        dfs.push(df);
        effects.push(effect);
    }
    // A term with no degrees of freedom (a factor with one level, or with one level in each group
    // of the factor before it, and every interaction it enters) has no mean square: it is left out.
    let dropped: Vec<Vec<usize>> = terms.iter().zip(&dfs).filter(|(_, df)| **df < 0.5).map(|(term, _)| term.clone()).collect();
    let keep: Vec<bool> = dfs.iter().map(|df| *df >= 0.5).collect();
    let terms: Vec<Vec<usize>> = terms.into_iter().zip(&keep).filter(|(_, k)| **k).map(|(t, _)| t).collect();
    let effects: Vec<BTreeMap<Vec<usize>, f64>> = effects.into_iter().zip(&keep).filter(|(_, k)| **k).map(|(e, _)| e).collect();
    let counts: Vec<usize> = counts.into_iter().zip(&keep).filter(|(_, k)| **k).map(|(c, _)| c).collect();
    let dfs: Vec<f64> = dfs.into_iter().filter(|df| *df >= 0.5).collect();
    let sources_ss: Vec<f64> =
        terms.iter().enumerate().map(|(t, term)| fsum((0..n).map(|row| effects[t][&key(row, term)]).map(|e| e * e))).collect();
    let residuals: Vec<f64> = (0..n)
        .map(|row| {
            let fitted = terms.iter().enumerate().fold(grand, |sum, (t, term)| sum + effects[t][&key(row, term)]);
            d[row] - fitted
        })
        .collect();
    let error_ss = fsum(residuals.iter().map(|r| r * r));
    let error_df = n as f64 - 1.0 - dfs.iter().sum::<f64>();
    if error_df < 1.0 {
        return Err("noError");
    }
    let error_ms = error_ss / error_df;
    let ms: Vec<f64> = sources_ss.iter().zip(&dfs).map(|(ss, df)| ss / df).collect();
    // The components from the largest term down: E(MS_T) = σ²_e + Σ_{U ⊇ T} (N/cells_U)·σ²_U.
    let mut estimates = vec![0.0; terms.len()];
    for t in (0..terms.len()).rev() {
        let mut rest = ms[t] - error_ms;
        for u in t + 1..terms.len() {
            if terms[t].iter().all(|f| terms[u].contains(f)) {
                rest -= n as f64 / counts[u] as f64 * estimates[u];
            }
        }
        estimates[t] = rest / (n as f64 / counts[t] as f64);
    }
    let kept: Vec<f64> = estimates.iter().map(|&e| e.max(0.0)).collect();
    let total = fsum(kept.iter().copied().chain(std::iter::once(error_ms)));
    let share = |v: f64| (total > 0.0).then(|| v / total);
    let sources = terms
        .iter()
        .enumerate()
        .map(|(t, term)| Source {
            term: Some(term.clone()),
            df: dfs[t],
            ss: sources_ss[t],
            ms: ms[t],
            estimate: estimates[t],
            variance: kept[t],
            share: share(kept[t]),
        })
        .collect();
    let error = Source {
        term: error_term,
        df: error_df,
        ss: error_ss,
        ms: error_ms,
        estimate: error_ms,
        variance: error_ms,
        share: share(error_ms),
    };
    Ok(Components { model: model.to_owned(), sources, error, total, dropped })
}
