//! Graph › Graph builder: the numbers behind a picture put together from columns in roles, of one
//! of ten kinds, drawn in up to 24 panels that share their scales or not.
//!
//! - The rows used have a level in every role that holds categories (X, the color and the panels)
//!   and, in a scatterplot, numbers for X (and the size). The rest are counted and left out; a row
//!   without its Y is counted as missing in its group.
//! - Each panel holds one Y column at one level of the panel column, and in it a group for each
//!   pairing of X's and the color's levels that has rows, with its count, mean, median and
//!   standard deviation (`descriptive::describe`) and what its marks need, each by the function of
//!   the graph that draws them alone: the histogram's bins and Tukey's box (`parts.rs`), the
//!   dotplot's stacks (`spread_graphs.rs`), t's interval of the mean, the least-squares line and
//!   the heatmap's color bands (`heatmap.rs`).
//! - Thousands of points that fall on one another are drawn once: a scatterplot past `MOST_POINTS`
//!   keeps the first point in each cell of a grid too fine to see, a long series the first, lowest,
//!   highest and last of each stretch of rows, and a box's outliers one in each of 400 steps.
//! - `checks` says what the picture may claim: for a graph of values, Welch's analysis of variance
//!   of the levels of each role; for a scatterplot, whether Y changes with X inside the groups
//!   (one slope, each group about its own means); for counts, chi-square. Each p is read against
//!   0.05 shared among the checks.
//!
//! The Show-code Python (statlab-report's `scripts/graph_builder.rs`) computes the same with
//! NumPy, and scripts/references/graphBuilder.py holds both to exact fractions and mpmath.

use serde::{Deserialize, Serialize};
use statlab_core::incomplete::gamma_inc;
use statlab_core::moments::{line_fit, mean_sd};
use statlab_core::scipy::t_quantile;
use statlab_core::sum::{fsum, sort_floats};

use crate::EngineError;
use crate::anova::{Alternative, Best, OneWayInput, one_way, t_two_sided};
use crate::descriptive::{describe, present};
use crate::factor_plots::Factor;
use crate::graphs::GroupedBox;
use crate::heatmap::sequential_breaks;
use crate::parts::{histogram, in_square_range, ten_to, tukey_box};
use crate::spread_graphs::{DotplotInput, dotplot};

/// The most panels a picture holds, every Y column counted.
pub const MOST_PANELS: usize = 24;
/// The most levels X, or the rows of a heat map, may have.
pub const MOST_LEVELS: usize = 50;
/// The most colors, and the most where a color fills a bar, a box or an interval.
pub const MOST_COLORS: usize = 28;
pub const MOST_FILLS: usize = 7;
/// The most points a scatterplot draws, and the most values an individual value plot takes.
pub const MOST_POINTS: usize = 5000;
/// The most points with a size of their own.
pub const MOST_SIZED: usize = 2000;
/// The most outliers a box draws one by one.
const MOST_OUTLIERS: usize = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GraphKind {
    Histogram,
    Dotplot,
    Boxplot,
    Individual,
    Interval,
    Bar,
    Scatter,
    Series,
    Means,
    Map,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Summary {
    Count,
    Mean,
    Median,
    Sum,
    Stdev,
    Minimum,
    Maximum,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphBuilderInput {
    pub kind: GraphKind,
    /// The Y columns, row by row; none to count rows.
    pub ys: Vec<Vec<Option<f64>>>,
    /// The decimals each Y column is recorded to.
    pub decimals: Vec<u32>,
    /// X as categories, or as numbers in a scatterplot.
    pub x: Option<Factor>,
    pub across: Option<Vec<Option<f64>>>,
    pub color: Option<Factor>,
    pub panel: Option<Factor>,
    pub size: Option<Vec<Option<f64>>>,
    /// What a bar, a line of means or a heat map shows of each group.
    pub statistic: Summary,
    /// Whether the panels of one Y column share their scales.
    pub shared: bool,
    /// How many rows each color of a series spans: the rows of the worksheet, when several columns
    /// were laid end to end.
    pub span: usize,
}

/// A least-squares line, drawn from the group's lowest X to its highest.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Line {
    pub intercept: f64,
    pub slope: f64,
    pub r: f64,
    pub from: f64,
    pub to: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Group {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<usize>,
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    pub mean: Option<f64>,
    pub median: Option<f64>,
    pub stdev: Option<f64>,
    /// The bar's height, the line's point or the map's cell; or a box's or interval's ends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q1: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q3: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub high: Option<f64>,
    /// The outliers of a box, or every value of an individual value plot, sorted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<f64>>,
    /// How many values fall in each bin of a histogram, or stand on each center of a dotplot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub centers: Option<Vec<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counts: Option<Vec<u64>>,
    /// X, Y (and the size) of each point; of a series, the row's place and its value or none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<Vec<Vec<Option<f64>>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<Line>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Panel {
    pub y: usize,
    pub panel: Option<usize>,
    /// The bins of a histogram, the width of a dotplot's stacks, the breaks of a map's colors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edges: Option<Vec<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breaks: Option<Vec<f64>>,
    pub groups: Vec<Group>,
}

/// One end of a comparison: the level, its mean (or its count).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct End {
    pub level: usize,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Check {
    /// Which Y column; none for counts.
    pub y: Option<usize>,
    /// "x", "color" or "panel": the means of its levels; "line": Y against X inside the groups;
    /// "even": counts all alike; "linked": the counts of X's levels against the color's.
    pub of: &'static str,
    /// F with its two degrees of freedom, t with one, or chi-square with one.
    pub statistic: Option<f64>,
    #[serde(rename = "DF")]
    pub df: Vec<f64>,
    /// None when the data cannot tell: levels of one value, no spread, or few expected counts.
    pub p: Option<f64>,
    /// The levels with the highest and lowest mean or count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub high: Option<End>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low: Option<End>,
    /// The correlation inside the groups, and how many groups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GraphBuilderOutput {
    /// The rows used, and those left out for want of a level or a number.
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    /// The levels in use, in order: X's, the color's and the panels' that are drawn.
    pub x: Vec<usize>,
    pub color: Vec<usize>,
    pub panel: Vec<usize>,
    /// The panel levels left out past the most a picture holds.
    pub over: Vec<usize>,
    pub panels: Vec<Panel>,
    /// How many points there are and how many are drawn, when some fall on others.
    pub thinned: Option<[usize; 2]>,
    pub checks: Vec<Check>,
}

fn some(value: f64) -> Option<f64> {
    Some(value).filter(|v| v.is_finite())
}

/// The first value in each of `steps` equal steps from the lowest to the highest.
fn one_a_step(sorted: Vec<f64>, steps: usize) -> Vec<f64> {
    let (Some(&low), Some(&high)) = (sorted.first(), sorted.last()) else { return sorted };
    if sorted.len() <= steps || high <= low {
        return sorted;
    }
    let mut last = None;
    sorted
        .into_iter()
        .filter(|v| {
            let step = Some(((v - low) / (high - low) * steps as f64).floor());
            let new = step != last;
            last = step;
            new
        })
        .collect()
}

/// Of a long series, the first, lowest, highest and last value of each stretch of rows.
fn stretches(points: Vec<(usize, Option<f64>)>, stretches: usize) -> Vec<(usize, Option<f64>)> {
    if points.len() <= 4 * stretches {
        return points;
    }
    let mut kept = Vec::new();
    for s in 0..stretches {
        let part = &points[s * points.len() / stretches..(s + 1) * points.len() / stretches];
        let held: Vec<(usize, f64)> = part.iter().filter_map(|(at, v)| v.map(|v| (*at, v))).collect();
        let (Some(first), Some(last)) = (held.first(), held.last()) else {
            kept.extend(part.first());
            continue;
        };
        let lowest = held.iter().fold(first, |a, b| if b.1 < a.1 { b } else { a });
        let highest = held.iter().fold(first, |a, b| if b.1 > a.1 { b } else { a });
        let mut four = vec![*first, *lowest, *highest, *last];
        four.sort_by_key(|(at, _)| *at);
        four.dedup_by_key(|(at, _)| *at);
        kept.extend(four.into_iter().map(|(at, v)| (at, Some(v))));
    }
    kept
}

/// The levels with rows, in order.
fn in_use(factor: Option<&Factor>, rows: &[usize]) -> Vec<usize> {
    let Some(factor) = factor else { return Vec::new() };
    let mut seen = vec![false; factor.levels];
    for &k in rows {
        if let Some(level) = level_of(factor, k) {
            seen[level] = true;
        }
    }
    (0..factor.levels).filter(|&level| seen[level]).collect()
}

fn level_of(factor: &Factor, k: usize) -> Option<usize> {
    factor.of.get(k).copied().flatten()
}

/// A panel's groups before their marks: X's and the color's level, and the rows.
type Held = Vec<(Option<usize>, Option<usize>, Vec<usize>)>;

pub fn graph_builder(input: &GraphBuilderInput) -> Result<GraphBuilderOutput, EngineError> {
    use GraphKind::*;
    let kind = input.kind;
    let filled = matches!(kind, Histogram | Dotplot | Boxplot | Individual | Interval | Bar);
    let ys = &input.ys;
    let by_statistic = matches!(kind, Bar | Means | Map);
    let counted = by_statistic && input.statistic == Summary::Count;
    if ys.is_empty() && !counted {
        return Err(EngineError::new("This graph needs a column of numbers for Y."));
    }
    if ys.len() > MOST_PANELS || input.decimals.len() != ys.len() {
        return Err(EngineError::new(format!("The graph builder takes at most {MOST_PANELS} columns for Y.")));
    }
    if kind == Scatter && input.across.is_none() {
        return Err(EngineError::new("A scatterplot needs a column of numbers for X."));
    }
    if kind == Map && (input.x.is_none() || input.color.is_none()) {
        return Err(EngineError::new("A heat map needs a column for X and one for the color."));
    }
    if matches!(kind, Bar | Means) && input.x.is_none() {
        return Err(EngineError::new("This graph needs a column for X."));
    }
    let factors = [&input.x, &input.color, &input.panel].map(Option::as_ref);
    if factors.iter().flatten().any(|f| f.of.iter().flatten().any(|&level| level >= f.levels)) {
        return Err(EngineError::new("A row names a level the variable does not have."));
    }
    for values in ys.iter().chain(&input.across).chain(&input.size) {
        in_square_range(values.iter().flatten())?;
    }

    // The rows used.
    let numbers = |column: &Option<Vec<Option<f64>>>, k: usize| match column {
        Some(values) => values.get(k).copied().flatten().is_some_and(f64::is_finite),
        None => true,
    };
    let length = factors
        .iter()
        .flatten()
        .map(|f| f.of.len())
        .chain(ys.iter().map(Vec::len))
        .chain(input.across.iter().map(Vec::len))
        .max()
        .unwrap_or(0);
    let value = |y: usize, k: usize| ys[y].get(k).copied().flatten().filter(|v| v.is_finite());
    let (mut rows, mut missing) = (Vec::new(), 0);
    for k in 0..length {
        let whole = factors.iter().flatten().all(|f| level_of(f, k).is_some()) && numbers(&input.across, k) && numbers(&input.size, k);
        let some_y = (0..ys.len()).any(|y| value(y, k).is_some());
        if whole {
            rows.push(k);
        } else if some_y || (ys.is_empty() && factors.iter().flatten().any(|f| level_of(f, k).is_some())) {
            missing += 1;
        }
    }
    if rows.is_empty() {
        return Err(EngineError::new("No row has a value for every column chosen."));
    }
    let x_levels = in_use(factors[0], &rows);
    let colors = in_use(factors[1], &rows);
    if x_levels.len() > MOST_LEVELS {
        return Err(EngineError::new(format!(
            "X has {} different values, and this graph takes at most {MOST_LEVELS} along its axis.",
            x_levels.len()
        )));
    }
    let most = if kind == Map {
        MOST_LEVELS
    } else if filled {
        MOST_FILLS
    } else {
        MOST_COLORS
    };
    if colors.len() > most {
        return Err(EngineError::new(format!(
            "The color column has {} different values, and this graph takes at most {most}.",
            colors.len()
        )));
    }
    // As many panels as the picture holds, the same levels for every Y column.
    let mut panel_levels = in_use(factors[2], &rows);
    let over = panel_levels.split_off(panel_levels.len().min(MOST_PANELS / ys.len().max(1)));
    if !over.is_empty() {
        rows.retain(|&k| factors[2].and_then(|f| level_of(f, k)).is_some_and(|level| panel_levels.contains(&level)));
    }

    // Each panel's groups, in order.
    let wide = colors.len().max(1);
    let place = |levels: &[usize], factor: Option<&Factor>, k: usize| {
        factor.and_then(|f| level_of(f, k)).and_then(|level| levels.binary_search(&level).ok()).unwrap_or(0)
    };
    let mut held: Vec<Held> = (0..panel_levels.len().max(1))
        .map(|_| {
            let xs: Vec<Option<usize>> = if x_levels.is_empty() { vec![None] } else { x_levels.iter().copied().map(Some).collect() };
            let cs: Vec<Option<usize>> = if colors.is_empty() { vec![None] } else { colors.iter().copied().map(Some).collect() };
            xs.iter().flat_map(|&x| cs.iter().map(move |&c| (x, c, Vec::new()))).collect()
        })
        .collect();
    for &k in &rows {
        let at = place(&x_levels, factors[0], k) * wide + place(&colors, factors[1], k);
        held[place(&panel_levels, factors[2], k)][at].2.push(k);
    }
    for groups in &mut held {
        groups.retain(|(_, _, rows)| !rows.is_empty());
    }

    let total: usize = rows.len() * ys.len();
    if kind == Individual && total > MOST_POINTS {
        return Err(EngineError::new(format!(
            "An individual value plot takes at most {MOST_POINTS} values: draw a boxplot or a histogram of so many."
        )));
    }
    if input.size.is_some() && total > MOST_SIZED {
        return Err(EngineError::new(format!("Points with a size of their own are readable up to {MOST_SIZED}: take the size away.")));
    }

    let mut panels = Vec::new();
    let mut thinned = None;
    for y in 0..ys.len().max(1) {
        let pick = |rows: &[usize]| -> Vec<Option<f64>> { rows.iter().map(|&k| if ys.is_empty() { None } else { value(y, k) }).collect() };
        let resolution = input.decimals.get(y).map_or(1.0, |&d| if d == 0 { 1.0 } else { 1.0 / ten_to(f64::from(d)) });
        let sorted = |held: &[&Held]| -> Vec<f64> {
            let mut all: Vec<f64> = held.iter().flat_map(|groups| groups.iter()).flat_map(|(_, _, rows)| present(&pick(rows))).collect();
            sort_floats(&mut all);
            all
        };
        let every: Vec<&Held> = held.iter().collect();
        let common = if kind == Histogram && input.shared { Some(histogram(&sorted(&every), resolution)?.edges) } else { None };
        // The dotplot's stacks: every group a row, the panels together when they share their scale.
        let stacks = |held: &[&Held]| {
            let rows: Vec<GroupedBox> = held
                .iter()
                .flat_map(|groups| groups.iter())
                .map(|(_, _, rows)| GroupedBox { variable: String::new(), group: None, values: pick(rows) })
                .collect();
            dotplot(&DotplotInput { rows, decimals: input.decimals.get(y).copied().unwrap_or(0) })
        };
        let mut together = if kind == Dotplot && input.shared { Some(stacks(&every)?) } else { None };
        for (p, groups) in held.iter().enumerate() {
            let mut panel = Panel { y, panel: panel_levels.get(p).copied(), edges: None, width: None, breaks: None, groups: Vec::new() };
            if kind == Histogram {
                panel.edges = Some(match &common {
                    Some(edges) => edges.clone(),
                    None => histogram(&sorted(&[groups]), resolution)?.edges,
                });
            }
            let mut rows_of_dots = Vec::new();
            if kind == Dotplot {
                match &mut together {
                    Some(all) => {
                        panel.width = Some(all.width);
                        rows_of_dots = all.rows.drain(..groups.len()).collect();
                    }
                    None => {
                        let own = stacks(&[groups])?;
                        panel.width = Some(own.width);
                        rows_of_dots = own.rows;
                    }
                }
            }
            let mut dots = rows_of_dots.into_iter();
            for (x, color, rows) in groups {
                let values = pick(rows);
                let found = describe(&values);
                let mut group = Group {
                    x: *x,
                    color: *color,
                    n: if ys.is_empty() { rows.len() } else { found.n },
                    missing: if ys.is_empty() { 0 } else { found.missing },
                    mean: some(found.mean),
                    median: some(found.median),
                    stdev: some(found.stdev),
                    ..Group::default()
                };
                let mut data = present(&values);
                match kind {
                    Histogram => {
                        let edges = panel.edges.as_deref().unwrap_or_default();
                        let top = edges.len().saturating_sub(2);
                        let mut counts = vec![0; edges.len().saturating_sub(1)];
                        for &v in &data {
                            counts[edges.partition_point(|edge| *edge <= v).saturating_sub(1).min(top)] += 1;
                        }
                        group.counts = Some(counts);
                    }
                    Dotplot => {
                        if let Some(row) = dots.next() {
                            group.centers = Some(row.centers);
                            group.counts = Some(row.counts);
                        }
                    }
                    Boxplot if found.n > 0 => {
                        sort_floats(&mut data);
                        let whiskers = tukey_box(&data, found.q1, found.q3);
                        (group.q1, group.q3) = (some(found.q1), some(found.q3));
                        (group.low, group.high) = (some(whiskers.low), some(whiskers.high));
                        group.values = Some(one_a_step(whiskers.outliers, MOST_OUTLIERS));
                    }
                    Individual => {
                        sort_floats(&mut data);
                        group.values = Some(data);
                    }
                    Interval if found.n > 1 => {
                        let half = t_quantile(0.975, found.n as f64 - 1.0) * found.stdev / (found.n as f64).sqrt();
                        (group.low, group.high) = (some(found.mean - half), some(found.mean + half));
                    }
                    Bar | Means | Map => {
                        group.value = match input.statistic {
                            Summary::Count => Some(group.n as f64),
                            Summary::Mean => group.mean,
                            Summary::Median => group.median,
                            Summary::Stdev => group.stdev,
                            Summary::Sum => (found.n > 0).then(|| fsum(data.iter().copied())).and_then(some),
                            Summary::Minimum => some(found.minimum),
                            Summary::Maximum => some(found.maximum),
                        };
                    }
                    Scatter => {
                        let xs = |k: usize| input.across.as_ref().and_then(|v| v[k]);
                        let points: Vec<Vec<Option<f64>>> = rows
                            .iter()
                            .filter(|&&k| value(y, k).is_some())
                            .map(|&k| match &input.size {
                                Some(size) => vec![xs(k), value(y, k), size[k]],
                                None => vec![xs(k), value(y, k)],
                            })
                            .collect();
                        let at: Vec<f64> = points.iter().filter_map(|point| point[0]).collect();
                        let fit = line_fit(&at, &data);
                        if fit.slope.is_finite() {
                            group.line = Some(Line {
                                intercept: fit.intercept,
                                slope: fit.slope,
                                r: fit.r,
                                from: at.iter().copied().fold(f64::INFINITY, f64::min),
                                to: at.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                            });
                        }
                        group.points = Some(points);
                    }
                    Series => {
                        let span = input.span.max(1);
                        let points = rows.iter().zip(&values).map(|(&k, &v)| (k % span + 1, v)).collect();
                        let lines = held.iter().map(Vec::len).sum::<usize>() * ys.len();
                        let kept = stretches(points, (MOST_POINTS / 4 / lines.max(1)).max(50));
                        group.points = Some(kept.into_iter().map(|(at, v)| vec![Some(at as f64), v]).collect());
                    }
                    _ => {}
                }
                panel.groups.push(group);
            }
            panels.push(panel);
        }
    }
    if kind == Map {
        for y in 0..ys.len().max(1) {
            let ends = |panels: &[&Panel]| {
                let values = || panels.iter().flat_map(|panel| panel.groups.iter().filter_map(|group| group.value));
                (values().fold(f64::INFINITY, f64::min), values().fold(f64::NEG_INFINITY, f64::max))
            };
            let mine: Vec<&Panel> = panels.iter().filter(|panel| panel.y == y).collect();
            let breaks: Vec<Vec<f64>> = mine
                .iter()
                .map(|panel| {
                    let (low, high) = if input.shared { ends(&mine) } else { ends(&[panel]) };
                    sequential_breaks(low, high)
                })
                .collect();
            for (panel, breaks) in panels.iter_mut().filter(|panel| panel.y == y).zip(breaks) {
                panel.breaks = Some(breaks);
            }
        }
    }
    if kind == Scatter {
        thinned = thin(&mut panels, input.shared);
    }

    let checks = if counted {
        count_checks(&panels, &x_levels, &colors)
    } else if by_statistic && input.statistic != Summary::Mean || kind == Series {
        Vec::new()
    } else {
        let mut checks = Vec::new();
        for y in 0..ys.len() {
            if kind == Scatter {
                checks.push(line_check(input, y, &held));
            }
            for (of, factor, levels) in [("x", factors[0], &x_levels), ("color", factors[1], &colors), ("panel", factors[2], &panel_levels)]
            {
                if let Some(factor) = factor.filter(|_| levels.len() > 1) {
                    let mut split = vec![Vec::new(); levels.len()];
                    for &k in &rows {
                        if let Some(v) = value(y, k) {
                            split[place(levels, Some(factor), k)].push(Some(v));
                        }
                    }
                    checks.push(means_check(y, of, levels, split));
                }
            }
        }
        checks
    };
    Ok(GraphBuilderOutput { n: rows.len(), missing, x: x_levels, color: colors, panel: panel_levels, over, panels, thinned, checks })
}

/// Keep the first point in each cell of the finest grid that leaves at most `MOST_POINTS` of them,
/// each Y column's panels over the same ends.
fn thin(panels: &mut [Panel], shared: bool) -> Option<[usize; 2]> {
    let count = |panels: &[Panel]| -> usize {
        panels.iter().flat_map(|panel| &panel.groups).map(|group| group.points.as_ref().map_or(0, Vec::len)).sum()
    };
    let all = count(panels);
    if all <= MOST_POINTS {
        return None;
    }
    // The ends of each panel's axes.
    let ends = |chosen: &dyn Fn(&Panel) -> bool, axis: usize, panels: &[Panel]| {
        let mut ends = (f64::INFINITY, f64::NEG_INFINITY);
        for point in panels.iter().filter(|panel| chosen(panel)).flat_map(|p| &p.groups).flat_map(|g| g.points.iter().flatten()) {
            let v = point[axis].unwrap_or(f64::NAN);
            ends = (ends.0.min(v), ends.1.max(v));
        }
        ends
    };
    let axes: Vec<[(f64, f64); 2]> = panels
        .iter()
        .map(|panel| {
            let same = |other: &Panel| other.y == panel.y && (shared || other.panel == panel.panel);
            let across = |other: &Panel| shared || same(other);
            [ends(&across, 0, panels), ends(&same, 1, panels)]
        })
        .collect();
    let mut kept = Vec::new();
    for cells in [400.0, 300.0, 200.0, 150.0, 100.0, 70.0, 50.0] {
        kept = panels
            .iter()
            .zip(&axes)
            .map(|(panel, axes)| {
                let step = |v: Option<f64>, (low, high): (f64, f64)| {
                    if high > low { ((v.unwrap_or(low) - low) / (high - low) * cells).floor() as u32 } else { 0 }
                };
                panel
                    .groups
                    .iter()
                    .map(|group| {
                        let points = group.points.as_deref().unwrap_or_default();
                        let mut keys: Vec<(u32, u32, usize)> =
                            points.iter().enumerate().map(|(i, p)| (step(p[0], axes[0]), step(p[1], axes[1]), i)).collect();
                        keys.sort_unstable();
                        keys.dedup_by_key(|(a, b, _)| (*a, *b));
                        let mut kept: Vec<usize> = keys.into_iter().map(|(_, _, i)| i).collect();
                        kept.sort_unstable();
                        kept
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        if kept.iter().flatten().map(Vec::len).sum::<usize>() <= MOST_POINTS {
            break;
        }
    }
    for (panel, kept) in panels.iter_mut().zip(kept) {
        for (group, kept) in panel.groups.iter_mut().zip(kept) {
            if let Some(points) = &mut group.points {
                *points = kept.into_iter().map(|i| std::mem::take(&mut points[i])).collect();
            }
        }
    }
    Some([all, count(panels)])
}

/// The highest and lowest of some levels, the first of those alike.
fn extremes(ends: &[End]) -> (Option<End>, Option<End>) {
    let high = ends.iter().copied().reduce(|a, b| if b.value > a.value { b } else { a });
    let low = ends.iter().copied().reduce(|a, b| if b.value < a.value { b } else { a });
    (high, low)
}

/// Welch's analysis of variance of the levels with two values or more.
fn means_check(y: usize, of: &'static str, levels: &[usize], split: Vec<Vec<Option<f64>>>) -> Check {
    let (mut ends, mut kept) = (Vec::new(), Vec::new());
    for (&level, values) in levels.iter().zip(split) {
        if values.len() > 1 {
            ends.push(End { level, value: mean_sd(&present(&values)).0 });
            kept.push(values);
        }
    }
    let (high, low) = extremes(&ends);
    let mut check = Check { y: Some(y), of, statistic: None, df: Vec::new(), p: None, high, low, r: None, groups: None };
    if kept.len() > 1 {
        let input = OneWayInput {
            levels: kept,
            equal_variances: false,
            level: 0.95,
            comparisons: Vec::new(),
            control: 0,
            alternative: Alternative::NotEqual,
            best: Best::Largest,
        };
        if let Some(welch) = one_way(&input).ok().and_then(|out| out.welch).filter(|welch| welch.p.is_finite() && welch.f.is_finite()) {
            (check.statistic, check.df, check.p) = (Some(welch.f), welch.df.to_vec(), Some(welch.p));
        }
    }
    check
}

/// Each value less the mean, both from the first value, so values a billion off keep their digits.
fn departures(data: &[f64]) -> Vec<f64> {
    let from_first: Vec<f64> = data.iter().map(|v| v - data[0]).collect();
    let mean = fsum(from_first.iter().copied()) / data.len() as f64;
    from_first.iter().map(|d| d - mean).collect()
}

/// Whether Y changes with X inside the groups: one slope, each group about its own means.
fn line_check(input: &GraphBuilderInput, y: usize, held: &[Held]) -> Check {
    let (mut dx, mut dy, mut n, mut groups) = (Vec::new(), Vec::new(), 0, 0);
    for (_, _, rows) in held.iter().flatten() {
        let (at, values): (Vec<f64>, Vec<f64>) = rows
            .iter()
            .filter_map(|&k| {
                Some((input.across.as_ref()?.get(k).copied().flatten()?, input.ys[y].get(k).copied().flatten().filter(|v| v.is_finite())?))
            })
            .unzip();
        if at.len() > 1 {
            dx.extend(departures(&at));
            dy.extend(departures(&values));
            n += at.len();
            groups += 1;
        }
    }
    let products = |a: &[f64], b: &[f64]| fsum(a.iter().zip(b).map(|(a, b)| a * b));
    let (sxx, sxy, syy) = (products(&dx, &dx), products(&dx, &dy), products(&dy, &dy));
    let mut check =
        Check { y: Some(y), of: "line", statistic: None, df: Vec::new(), p: None, high: None, low: None, r: None, groups: Some(groups) };
    if n > groups + 1 && sxx > 0.0 && syy > 0.0 {
        let df = (n - groups - 1) as f64;
        let r = (sxy / (sxx * syy).sqrt()).clamp(-1.0, 1.0);
        check.r = Some(r);
        check.df = vec![df];
        let t = r * (df / ((1.0 - r) * (1.0 + r))).sqrt();
        check.statistic = some(t);
        check.p = Some(if t.is_finite() { t_two_sided(t, df) } else { 0.0 });
    }
    check
}

/// Chi-square on the counts: of one role's levels against all alike, or of X's against the color's.
fn count_checks(panels: &[Panel], x: &[usize], color: &[usize]) -> Vec<Check> {
    let count = |xl: Option<usize>, cl: Option<usize>| -> f64 {
        let groups = panels.iter().filter(|panel| panel.y == 0).flat_map(|panel| &panel.groups);
        groups.filter(|g| (xl.is_none() || g.x == xl) && (cl.is_none() || g.color == cl)).map(|g| g.n as f64).sum()
    };
    let total = count(None, None);
    let mut checks = Vec::new();
    let mut push = |of: &'static str, y: Option<usize>, terms: Vec<(f64, f64)>, df: usize, ends: Vec<End>| {
        let (high, low) = extremes(&ends);
        let told = df > 0 && terms.iter().all(|(_, expected)| *expected >= 5.0);
        let statistic = told.then(|| fsum(terms.iter().map(|(observed, expected)| (observed - expected).powi(2) / expected)));
        let p = statistic.map(|x2| gamma_inc(df as f64 / 2.0, x2 / 2.0, true));
        checks.push(Check { y, of, statistic, df: vec![df as f64], p, high, low, r: None, groups: None });
    };
    if x.len() > 1 && color.len() > 1 {
        let columns: Vec<f64> = color.iter().map(|&c| count(None, Some(c))).collect();
        let mut terms = Vec::new();
        for &level in x {
            let row = count(Some(level), None);
            for (&c, column) in color.iter().zip(&columns) {
                terms.push((count(Some(level), Some(c)), row * column / total));
            }
        }
        push("linked", None, terms, (x.len() - 1) * (color.len() - 1), Vec::new());
    } else if x.len() > 1 {
        let ends: Vec<End> = x.iter().map(|&level| End { level, value: count(Some(level), None) }).collect();
        push("even", None, ends.iter().map(|end| (end.value, total / x.len() as f64)).collect(), x.len() - 1, ends);
    }
    checks
}
