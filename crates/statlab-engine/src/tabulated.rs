//! Stat › Tables › Tabulated statistics: statistics of one or more columns of numbers for every
//! combination of one to three factors, with the margins.
//!
//! - The rows used are those where every factor has a level; a level with none is left out.
//! - Each cell takes the statistics asked for of its rows' values, by Descriptive statistics' own
//!   formulas (`descriptive::describe`: the standard deviation with n − 1, the quartiles at rank
//!   (n + 1)p), with the sum correctly rounded and the variance the standard deviation's square.
//!   The count is of the values present and the missing the rows without one.
//! - A margin is worked out from all its rows, not from its cells' statistics.
//! - The percents are of the counts: of the row's total, of the column's and of the table's, each
//!   layer a table of its own.
//!
//! The Show-code Python (statlab-report's `scripts/tabulated.rs`) computes the same with NumPy,
//! and scripts/references/tabulated.py holds both to exact fractions.

use serde::{Deserialize, Serialize};
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::descriptive::{describe, present};
use crate::factor_plots::Factor;

/// The most levels the rows, and the columns or layers, may have.
pub const MOST_ROWS: usize = 1000;
pub const MOST_COLUMNS: usize = 50;
/// The most cells in all, margins and every variable counted.
pub const MOST_CELLS: usize = 20_000;
/// The most tables a result shows.
pub const MOST_TABLES: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TableStatistic {
    Count,
    Missing,
    Sum,
    Mean,
    Stdev,
    Variance,
    Minimum,
    Q1,
    Median,
    Q3,
    Maximum,
    RowPercent,
    ColumnPercent,
    TotalPercent,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TabulatedInput {
    /// The factors: the rows, then the columns, then the layers.
    pub factors: Vec<Factor>,
    /// Each variable's values, row by row.
    pub variables: Vec<Vec<Option<f64>>>,
    pub statistics: Vec<TableStatistic>,
}

/// A cell's statistics, in the order asked for.
pub type Cell = Vec<Option<f64>>;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TabulatedOutput {
    /// The rows used, and those left out for want of a level.
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    /// Each factor's levels that have rows, in order.
    pub levels: Vec<Vec<usize>>,
    /// For each variable, layer (then every layer together, when there is a third factor), row
    /// (then every row) and column (then every column; that alone with one factor), the statistics
    /// in the order asked for; none where the values give none.
    pub cells: Vec<Vec<Vec<Vec<Cell>>>>,
}

/// A percent of a total, rounded once.
fn percent(count: usize, total: usize) -> Option<f64> {
    (total > 0).then(|| 100.0 * count as f64 / total as f64)
}

pub fn tabulated(input: &TabulatedInput) -> Result<TabulatedOutput, EngineError> {
    let factors = &input.factors;
    if !(1..=3).contains(&factors.len()) {
        return Err(EngineError::new("Tabulated statistics take one to three factors."));
    }
    if input.variables.is_empty() || input.statistics.is_empty() {
        return Err(EngineError::new("Choose at least one variable and one statistic."));
    }
    let length = factors.iter().map(|f| f.of.len()).max().unwrap_or(0).max(input.variables.iter().map(Vec::len).max().unwrap_or(0));
    let (mut used, mut missing) = (Vec::new(), 0);
    for k in 0..length {
        let of: Vec<Option<usize>> = factors.iter().map(|f| f.of.get(k).copied().flatten()).collect();
        if of.iter().zip(factors).any(|(level, factor)| level.is_some_and(|level| level >= factor.levels)) {
            return Err(EngineError::new("A row names a level the variable does not have."));
        }
        match of.iter().copied().collect::<Option<Vec<usize>>>() {
            Some(of) => used.push((k, of)),
            None => {
                let value = input.variables.iter().any(|v| v.get(k).copied().flatten().is_some());
                missing += usize::from(value || of.iter().any(Option::is_some));
            }
        }
    }
    if used.is_empty() {
        return Err(EngineError::new("No row has a level of every factor."));
    }
    // The levels that have rows, and each level's place among them.
    let mut levels = Vec::new();
    let mut place = Vec::new();
    for (f, factor) in factors.iter().enumerate() {
        let mut seen = vec![false; factor.levels];
        for (_, of) in &used {
            seen[of[f]] = true;
        }
        let kept: Vec<usize> = (0..factor.levels).filter(|&level| seen[level]).collect();
        let mut places = vec![0; factor.levels];
        for (at, &level) in kept.iter().enumerate() {
            places[level] = at;
        }
        levels.push(kept);
        place.push(places);
    }
    let counted = |f: usize| levels.get(f).map_or(0, Vec::len);
    let (rows, columns, layers) = (counted(0), counted(1), counted(2));
    if rows > MOST_ROWS || columns > MOST_COLUMNS || layers > MOST_COLUMNS {
        return Err(EngineError::new(format!(
            "Tabulated statistics take at most {MOST_ROWS} rows, {MOST_COLUMNS} columns and {MOST_COLUMNS} layers."
        )));
    }
    let (height, width, depth) = (rows + 1, columns + 1, layers + 1);
    if height * width * depth * input.variables.len() > MOST_CELLS {
        return Err(EngineError::new(format!("The tables would have more than {MOST_CELLS} cells; choose fewer factors or variables.")));
    }
    // With columns each statistic of each layer is a table of its own.
    let tables = input.variables.len() * depth * if factors.len() > 1 { input.statistics.len() } else { 1 };
    if tables > MOST_TABLES {
        return Err(EngineError::new(format!(
            "These choices make {tables} tables, and a result holds at most {MOST_TABLES}; choose fewer."
        )));
    }
    let mut cells = Vec::new();
    for variable in &input.variables {
        // Each row's value joins its cell and every margin over it.
        let mut held: Vec<Vec<Option<f64>>> = vec![Vec::new(); height * width * depth];
        let at = |l: usize, i: usize, j: usize| (l * height + i) * width + j;
        for (k, of) in &used {
            let value = variable.get(*k).copied().flatten().filter(|v| v.is_finite());
            let i = place[0][of[0]];
            let across = if factors.len() > 1 { vec![place[1][of[1]], columns] } else { vec![0] };
            let deep = if factors.len() > 2 { vec![place[2][of[2]], layers] } else { vec![0] };
            for &l in &deep {
                for i in [i, rows] {
                    for &j in &across {
                        held[at(l, i, j)].push(value);
                    }
                }
            }
        }
        let count: Vec<usize> = held.iter().map(|cell| present(cell).len()).collect();
        let mut tables = Vec::new();
        for l in 0..depth {
            let mut table = Vec::new();
            for i in 0..height {
                let mut line = Vec::new();
                for j in 0..width {
                    let cell = &held[at(l, i, j)];
                    let sum = fsum(present(cell));
                    if !sum.is_finite() {
                        return Err(EngineError::new("The values are too large to add up."));
                    }
                    let found = describe(cell);
                    let some = |v: f64| Some(v).filter(|v| v.is_finite());
                    line.push(
                        input
                            .statistics
                            .iter()
                            .map(|statistic| match statistic {
                                TableStatistic::Count => Some(found.n as f64),
                                TableStatistic::Missing => Some(found.missing as f64),
                                TableStatistic::Sum => (found.n > 0).then_some(sum),
                                TableStatistic::Mean => some(found.mean),
                                TableStatistic::Stdev => some(found.stdev),
                                TableStatistic::Variance => some(found.stdev * found.stdev),
                                TableStatistic::Minimum => some(found.minimum),
                                TableStatistic::Q1 => some(found.q1),
                                TableStatistic::Median => some(found.median),
                                TableStatistic::Q3 => some(found.q3),
                                TableStatistic::Maximum => some(found.maximum),
                                TableStatistic::RowPercent => percent(found.n, count[at(l, i, width - 1)]),
                                TableStatistic::ColumnPercent => percent(found.n, count[at(l, height - 1, j)]),
                                TableStatistic::TotalPercent => percent(found.n, count[at(l, height - 1, width - 1)]),
                            })
                            .collect(),
                    );
                }
                table.push(line);
            }
            tables.push(table);
        }
        cells.push(tables);
    }
    Ok(TabulatedOutput { n: used.len(), missing, levels, cells })
}
