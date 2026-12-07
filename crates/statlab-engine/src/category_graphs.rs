//! Graph › Bar chart and Graph › Pie chart: counts, totals or other statistics by category. A
//! translation of the Python in src/analyses/categoryGraphs.ts, line by line. That Python uses no
//! NumPy: its totals are `math.fsum`, and its median and standard deviation are those of Python's
//! `statistics` module.
//!
//! Its comprehensions are written as plain loops: in WebAssembly each iterator chain with its own
//! closure is its own copy of the iterator's code, and loops keep the engine about 10 KB smaller.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use statlab_core::fsum;
use statlab_core::sum::sort_floats;

use crate::EngineError;
use crate::descriptive::NamedColumn;

/// A column as the scripts write it: a category variable (its name, each row's category, None for
/// a row without one, and the order of the categories), or, for a pie chart of a table, a column
/// of values (its name and values, None for a missing one).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Column {
    pub name: String,
    #[serde(default)]
    pub labels: Vec<Option<String>>,
    #[serde(default)]
    pub levels: Vec<String>,
    #[serde(default)]
    pub values: Vec<Option<f64>>,
}

/// A row's category: None for a row without one, or past the end of the column (the scripts' `at`).
fn label_at(labels: &[Option<String>], row: usize) -> Option<&str> {
    labels.get(row).and_then(|label| label.as_deref())
}

/// A row's value as the scripts read it: nan for a missing one, or past the end of the column.
fn value_at(values: &[Option<f64>], row: usize) -> f64 {
    values.get(row).copied().flatten().unwrap_or(f64::NAN)
}

/// `math.fsum`, which raises where `fsum` gives NaN or an infinity: `ValueError` for both
/// infinities, `OverflowError` for finite values whose total is too large.
fn py_fsum(values: &[f64]) -> Result<f64, EngineError> {
    let total = fsum(values.iter().copied());
    let mut finite = true;
    let mut nan = false;
    for v in values {
        finite &= v.is_finite();
        nan |= v.is_nan();
    }
    if (total.is_nan() && !nan) || (total.is_infinite() && finite) {
        return Err(EngineError::new("The values add up to more than the largest number there is (about 1.8e308)."));
    }
    Ok(total)
}

/// `statistics.median`: the middle value in order, or the mean of the middle two, `(a + b) / 2`.
fn median(values: &[f64]) -> f64 {
    let mut data = values.to_vec();
    sort_floats(&mut data);
    let (n, i) = (data.len(), data.len() / 2);
    if n % 2 == 1 { data[i] } else { (data[i - 1] + data[i]) / 2.0 }
}

/// `statistics.stdev` of two or more values: Python works out the sum of squares exactly, with
/// fractions, and rounds its square root once; this takes it from the deviations from the mean,
/// each squared and added exactly (`fsum`), less the square of their exact sum over n, which leaves
/// a few units in the last place. The values are first scaled by a power of two, exactly, so that
/// no square overflows or underflows.
fn stdev(values: &[f64]) -> Result<f64, EngineError> {
    let mut biggest = 0.0_f64;
    for v in values {
        biggest = biggest.max(v.abs());
    }
    if biggest == 0.0 {
        return Ok(0.0);
    }
    let scale = 2.0_f64.powi(-(biggest.log2().floor().clamp(-1000.0, 1000.0) as i32));
    let n = values.len() as f64;
    let mut scaled = Vec::with_capacity(values.len());
    for v in values {
        scaled.push(v * scale);
    }
    let mean = py_fsum(&scaled)? / n;
    let (mut deviations, mut squares) = (Vec::with_capacity(scaled.len()), Vec::with_capacity(scaled.len()));
    for v in &scaled {
        let d = v - mean;
        deviations.push(d);
        squares.push(d * d);
    }
    let drift = fsum(deviations);
    let sum_of_squares = (fsum(squares) - drift * drift / n).max(0.0);
    Ok((sum_of_squares / (n - 1.0)).sqrt() / scale)
}

/// The positions of `names`, by name (the first, for a name given twice): a lookup, and a set.
fn positions<'a>(names: &[&'a str]) -> HashMap<&'a str, usize> {
    let mut index = HashMap::new();
    for (k, &name) in names.iter().enumerate() {
        index.entry(name).or_insert(k);
    }
    index
}

/// A stable order of `0..n` by `less`, as Python's `sorted` with a key gives it: a bottom-up merge
/// sort, small in WebAssembly, that keeps equal items in their order.
fn stable_order(n: usize, less: &dyn Fn(usize, usize) -> bool) -> Vec<usize> {
    let mut from: Vec<usize> = (0..n).collect();
    let mut to = from.clone();
    let mut width = 1;
    while width < n {
        let mut start = 0;
        while start < n {
            let middle = (start + width).min(n);
            let end = (start + 2 * width).min(n);
            let (mut i, mut j) = (start, middle);
            for slot in &mut to[start..end] {
                if j >= end || (i < middle && !less(from[j], from[i])) {
                    *slot = from[i];
                    i += 1;
                } else {
                    *slot = from[j];
                    j += 1;
                }
            }
            start = end;
        }
        std::mem::swap(&mut from, &mut to);
        width *= 2;
    }
    from
}

/// `items` in the order `order` gives.
fn reorder<T: Clone>(items: &[T], order: &[usize]) -> Vec<T> {
    let mut out = Vec::with_capacity(order.len());
    for &k in order {
        out.push(items[k].clone());
    }
    out
}

// ——— Bar chart ———

/// The variables the bar chart's script starts with.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BarInput {
    /// "counts", "function" or "table".
    pub bars: String,
    /// sum, mean, median, minimum, maximum, stdev, count or missing.
    pub stat: String,
    pub ys: Vec<NamedColumn>,
    pub categories: Vec<Column>,
    /// "increasing" or "decreasing" sort the bars along the axis; anything else keeps their order.
    pub order: String,
    /// "total", "category" or anything else for none.
    pub percent: String,
    /// "cluster" or "stack": only the drawing uses it.
    pub layout: String,
}

/// The bar chart's `result`: the bars along the axis and within each, their values, their percents
/// when asked, each function bar's count of values, and the rows left out without a category.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BarOutput {
    pub outer: Vec<String>,
    pub inner: Option<Vec<String>>,
    pub values: Vec<Vec<Option<f64>>>,
    pub percents: Option<Vec<Vec<Option<f64>>>>,
    pub n: Option<Vec<Vec<usize>>>,
    pub missing: usize,
}

/// The script's `statistic`: one bar's statistic; None when there is none.
fn statistic(stat: &str, values: &[f64]) -> Result<Option<f64>, EngineError> {
    let mut present = Vec::with_capacity(values.len());
    for &v in values {
        if !v.is_nan() {
            present.push(v);
        }
    }
    if stat == "count" {
        return Ok(Some(present.len() as f64));
    }
    if stat == "missing" {
        return Ok(Some((values.len() - present.len()) as f64));
    }
    let Some(&first) = present.first() else { return Ok(None) };
    Ok(match stat {
        "sum" => Some(py_fsum(&present)?),
        "mean" => Some(py_fsum(&present)? / present.len() as f64),
        "median" => Some(median(&present)),
        // Python's `min` and `max`: the first value that no later one is below (above).
        "minimum" => Some(present.iter().fold(first, |best, &v| if v < best { v } else { best })),
        "maximum" => Some(present.iter().fold(first, |best, &v| if v > best { v } else { best })),
        _ if present.len() > 1 => Some(stdev(&present)?),
        _ => None,
    })
}

/// The values of the bars in a row that have one.
fn present_values(row: &[Option<f64>]) -> Vec<f64> {
    let mut out = Vec::with_capacity(row.len());
    for v in row.iter().flatten() {
        out.push(*v);
    }
    out
}

/// The script's `percents_of`.
fn percents_of(row: &[Option<f64>], total: f64) -> Vec<Option<f64>> {
    let mut out = Vec::with_capacity(row.len());
    for v in row {
        out.push(match v {
            Some(v) if total != 0.0 => Some(100.0 * v / total),
            _ => None,
        });
    }
    out
}

pub fn bar_chart(input: &BarInput) -> Result<BarOutput, EngineError> {
    let (ys, categories, counts) = (&input.ys, &input.categories, input.bars == "counts");
    if ys.is_empty() && categories.is_empty() {
        // `max()` of nothing.
        return Err(EngineError::new("A bar chart needs a variable or a category."));
    }
    let mut length = 0;
    for y in ys {
        length = length.max(y.values.len());
    }
    for c in categories {
        length = length.max(c.labels.len());
    }
    // Rows without a category are left out.
    let mut rows = Vec::new();
    for r in 0..length {
        if categories.iter().all(|c| label_at(&c.labels, r).is_some()) {
            rows.push(r);
        }
    }
    let missing = length - rows.len();
    // Each category variable's categories that some row kept has, in their order.
    let mut used: Vec<Vec<String>> = Vec::new();
    for c in categories {
        let mut seen = Vec::new();
        for &r in &rows {
            seen.push(label_at(&c.labels, r).unwrap_or_default());
        }
        let seen = positions(&seen);
        let mut levels = Vec::new();
        for level in &c.levels {
            if seen.contains_key(level.as_str()) {
                levels.push(level.clone());
            }
        }
        used.push(levels);
    }
    let mut names = Vec::new();
    for y in ys {
        names.push(y.name.clone());
    }

    // Each bar's values (or rows, for counts), by the bar along the axis and the bar within it.
    let mut outer: Vec<String>;
    let inner: Option<Vec<String>>;
    let mut groups: Vec<Vec<Vec<f64>>>;
    if counts || !categories.is_empty() {
        let Some(first) = categories.first() else { return Err(EngineError::new("A bar chart of counts needs a category.")) };
        outer = used[0].clone();
        let outer_names: Vec<&str> = outer.iter().map(String::as_str).collect();
        let outer_index = positions(&outer_names);
        // Every row kept has a category, and it is among those used.
        let of_row = |c: &Column, index: &HashMap<&str, usize>, r: usize| index[label_at(&c.labels, r).unwrap_or_default()];
        if ys.len() > 1 {
            inner = Some(names);
            groups = vec![vec![Vec::new(); ys.len()]; outer.len()];
            for &r in &rows {
                let o = of_row(first, &outer_index, r);
                for (k, y) in ys.iter().enumerate() {
                    groups[o][k].push(value_at(&y.values, r));
                }
            }
        } else {
            inner = if categories.len() > 1 { Some(used[1].clone()) } else { None };
            // `inner or [None]`: an empty list of categories counts as none.
            let second: Vec<&str> = inner.iter().flatten().map(String::as_str).collect();
            let inner_index = positions(&second);
            groups = vec![vec![Vec::new(); second.len().max(1)]; outer.len()];
            if !counts && ys.is_empty() {
                return Err(EngineError::new("A bar chart of a function or a table needs a variable."));
            }
            for &r in &rows {
                let i = if second.is_empty() { 0 } else { of_row(&categories[1], &inner_index, r) };
                let value = if counts { 1.0 } else { value_at(&ys[0].values, r) };
                groups[of_row(first, &outer_index, r)][i].push(value);
            }
        }
    } else if input.bars == "function" {
        // No category: one bar per variable.
        outer = names;
        inner = None;
        groups = Vec::new();
        for y in ys {
            let mut cell = Vec::with_capacity(rows.len());
            for &r in &rows {
                cell.push(value_at(&y.values, r));
            }
            groups.push(vec![cell]);
        }
    } else {
        // A table without a category: a bar for each row (a cluster, with several variables).
        outer = Vec::new();
        for &r in &rows {
            outer.push((r + 1).to_string());
        }
        inner = if ys.len() > 1 { Some(names) } else { None };
        groups = Vec::new();
        for &r in &rows {
            let mut row = Vec::new();
            for y in ys {
                row.push(vec![value_at(&y.values, r)]);
            }
            groups.push(row);
        }
    }

    let mut values: Vec<Vec<Option<f64>>> = Vec::with_capacity(groups.len());
    let mut n: Option<Vec<Vec<usize>>> = (input.bars == "function").then(Vec::new);
    for row in &groups {
        let (mut cells, mut sizes) = (Vec::with_capacity(row.len()), Vec::with_capacity(row.len()));
        for cell in row {
            cells.push(if counts { Some(cell.len() as f64) } else { statistic(&input.stat, cell)? });
            sizes.push(cell.iter().filter(|v| !v.is_nan()).count());
        }
        values.push(cells);
        if let Some(n) = &mut n {
            n.push(sizes);
        }
    }

    if input.order == "increasing" || input.order == "decreasing" {
        let sign = if input.order == "increasing" { 1.0 } else { -1.0 };
        let mut totals = Vec::with_capacity(values.len());
        for row in &values {
            let present = present_values(row);
            totals.push(if present.is_empty() { None } else { Some(sign * py_fsum(&present)?) });
        }
        // Bars without a value go last; the sort is stable, so ties keep their order.
        let ranked = stable_order(outer.len(), &|a, b| match (totals[a], totals[b]) {
            (Some(ta), Some(tb)) => ta < tb,
            (Some(_), None) => true,
            _ => false,
        });
        outer = reorder(&outer, &ranked);
        values = reorder(&values, &ranked);
        n = n.map(|n| reorder(&n, &ranked));
    }

    let percents = match input.percent.as_str() {
        "total" => {
            let mut all = Vec::new();
            for row in &values {
                all.extend(present_values(row));
            }
            let grand = py_fsum(&all)?;
            let mut out = Vec::with_capacity(values.len());
            for row in &values {
                out.push(percents_of(row, grand));
            }
            Some(out)
        }
        "category" => {
            let mut out = Vec::with_capacity(values.len());
            for row in &values {
                out.push(percents_of(row, py_fsum(&present_values(row))?));
            }
            Some(out)
        }
        _ => None,
    };
    Ok(BarOutput { outer, inner, values, percents, n, missing })
}

// ——— Pie chart ———

/// The variables the pie chart's script starts with.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PieInput {
    /// "counts" or "table".
    pub pies: String,
    /// For counts, category variables; for a table, columns of values.
    pub columns: Vec<Column>,
    /// For a table, the column of labels.
    pub categories: Option<Column>,
    /// One pie per value of this variable, in its order; None for one pie per column.
    pub by: Option<Column>,
    /// "increasing" or "decreasing" sort the slices by size; anything else keeps their order.
    pub order: String,
    /// Slices under this percent of the pie go into Other (unless only one would); None keeps them.
    pub combine: Option<f64>,
}

/// At most this many slices keep their own name (`MAX_NAMED_SLICES` in categoryGraphsResult.ts).
const MAX_NAMED: usize = 7;

/// A category of a pie: its total and percent.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PieCategory {
    pub label: String,
    pub count: f64,
    pub percent: Option<f64>,
}

/// A slice drawn: a category, or Other (label None) with the number of categories it combines.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PieSlice {
    pub label: Option<String>,
    pub count: f64,
    pub percent: Option<f64>,
    pub combined: usize,
}

/// One pie: its variable and group, its total, the rows left out, every category and the slices.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pie {
    pub variable: String,
    pub group: Option<String>,
    pub total: f64,
    pub missing: usize,
    pub categories: Vec<PieCategory>,
    pub slices: Vec<PieSlice>,
}

/// The pie chart's `result`: the pies, and the rows without a By value.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PieOutput {
    pub pies: Vec<Pie>,
    pub missing_by: usize,
}

/// The script's `pie`, for one pie of `variable` in `group`: every category's count and percent,
/// and the slices drawn, in order, with Other last. Rows without a category, or with a missing or
/// negative value, are left out.
fn pie(
    input: &PieInput,
    variable: &str,
    group: Option<&str>,
    labels: &[Option<&str>],
    counts: &[f64],
    levels: &[String],
) -> Result<Pie, EngineError> {
    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut parts: Vec<Vec<f64>> = Vec::new();
    let mut missing = 0;
    for (label, &count) in labels.iter().zip(counts) {
        // `label is None or not count >= 0`: no category, or a missing (NaN) or negative value.
        let Some(label) = *label else {
            missing += 1;
            continue;
        };
        if count.is_nan() || count < 0.0 {
            missing += 1;
            continue;
        }
        let next = parts.len();
        let k = *index.entry(label).or_insert(next);
        if k == next {
            parts.push(Vec::new());
        }
        parts[k].push(count);
    }
    let mut totals = Vec::with_capacity(parts.len());
    for values in &parts {
        totals.push(py_fsum(values)?);
    }
    let total_of = |name: &str| totals[index[name]];
    let mut names: Vec<&str> = Vec::new();
    for level in levels {
        if index.contains_key(level.as_str()) {
            names.push(level);
        }
    }
    if input.order == "increasing" || input.order == "decreasing" {
        let sign = if input.order == "increasing" { 1.0 } else { -1.0 };
        let ranked = stable_order(names.len(), &|a, b| sign * total_of(names[a]) < sign * total_of(names[b]));
        names = reorder(&names, &ranked);
    }
    let total = py_fsum(&totals)?;
    let share = |value: f64| if total > 0.0 { Some(100.0 * value / total) } else { None };
    let mut every = Vec::with_capacity(names.len());
    for &name in &names {
        every.push(PieCategory { label: name.to_owned(), count: total_of(name), percent: share(total_of(name)) });
    }

    // The categories with slices of their own, and those combined into Other.
    let (mut named, mut small) = (Vec::new(), Vec::new());
    for &name in &names {
        if total_of(name) > 0.0 {
            named.push(name);
            if input.combine.is_some_and(|combine| total > 0.0 && share(total_of(name)).is_some_and(|s| s < combine)) {
                small.push(name);
            }
        }
    }
    let mut other = if small.len() > 1 { small } else { Vec::new() };
    if !other.is_empty() {
        let combined = positions(&other);
        named.retain(|name| !combined.contains_key(name));
    }
    if named.len() > MAX_NAMED {
        let extra = if other.is_empty() { (named.len() - MAX_NAMED).max(2) } else { named.len() - MAX_NAMED };
        // The smallest go into Other; of equal ones, the later one first.
        let ranked = stable_order(named.len(), &|a, b| {
            let (ta, tb) = (total_of(named[a]), total_of(named[b]));
            ta < tb || (ta == tb && a > b)
        });
        let mut smallest = vec![false; named.len()];
        for &k in ranked.iter().take(extra) {
            smallest[k] = true;
        }
        let mut kept = Vec::new();
        for (k, &name) in named.iter().enumerate() {
            if smallest[k] { other.push(name) } else { kept.push(name) }
        }
        named = kept;
    }
    let mut slices = Vec::with_capacity(named.len() + 1);
    for &name in &named {
        slices.push(PieSlice { label: Some(name.to_owned()), count: total_of(name), percent: share(total_of(name)), combined: 0 });
    }
    if !other.is_empty() {
        let mut rest = Vec::with_capacity(other.len());
        for &name in &other {
            rest.push(total_of(name));
        }
        let rest = py_fsum(&rest)?;
        slices.push(PieSlice { label: None, count: rest, percent: share(rest), combined: other.len() });
    }
    Ok(Pie { variable: variable.to_owned(), group: group.map(str::to_owned), total, missing, categories: every, slices })
}

pub fn pie_chart(input: &PieInput) -> Result<PieOutput, EngineError> {
    let (mut charts, mut length_by) = (Vec::new(), 0);
    let by = input.by.as_ref();
    for column in &input.columns {
        let (labels, levels, counts): (&[Option<String>], &[String], Vec<f64>) = if input.pies == "counts" {
            (&column.labels, &column.levels, vec![1.0; column.labels.len()])
        } else {
            let Some(categories) = &input.categories else {
                return Err(EngineError::new("A pie chart of a table needs a column of labels."));
            };
            let mut counts = Vec::with_capacity(column.values.len());
            for &v in &column.values {
                counts.push(v.unwrap_or(f64::NAN));
            }
            (&categories.labels, &categories.levels, counts)
        };
        let length = labels.len().max(counts.len()).max(by.map_or(0, |by| by.labels.len()));
        length_by = length_by.max(length);
        let groups: Vec<Option<&str>> = match by {
            None => vec![None],
            Some(by) => by.levels.iter().map(|level| Some(level.as_str())).collect(),
        };
        for group in groups {
            let (mut row_labels, mut row_counts) = (Vec::new(), Vec::new());
            for r in 0..length {
                if by.is_none_or(|by| label_at(&by.labels, r) == group) {
                    row_labels.push(label_at(labels, r));
                    row_counts.push(counts.get(r).copied().unwrap_or(f64::NAN));
                }
            }
            charts.push(pie(input, &column.name, group, &row_labels, &row_counts, levels)?);
        }
    }
    let mut missing_by = 0;
    if let Some(by) = by {
        for r in 0..length_by {
            if label_at(&by.labels, r).is_none() {
                missing_by += 1;
            }
        }
    }
    Ok(PieOutput { pies: charts, missing_by })
}
