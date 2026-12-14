//! Stat › ANOVA › Main effects plot and Interaction plot: the means of the data that the two plots
//! draw.
//!
//! - The rows used are those where the response and every factor have a value; a row with
//!   nothing at all is not counted, and every other row left out is a missing one.
//! - Main effects: the mean at each level of each factor, the overall mean (the plot's reference
//!   line) and each factor's spread, its largest level mean less its smallest.
//! - Interaction: the mean at each cell of each pair of factors (A, B); with every cell filled,
//!   the departure from parallel lines, the largest |ȳᵢⱼ − ȳᵢ. − ȳ.ⱼ + ȳ..| over the cells, where
//!   ȳᵢ., ȳ.ⱼ and ȳ.. are plain averages of the cell means, so that it does not depend on how many
//!   rows each cell has; and for two levels each, the interaction effect
//!   [(ȳ₂₂ − ȳ₁₂) − (ȳ₂₁ − ȳ₁₁)]/2, half the change in A's effect between B's levels.
//! - Balanced: every combination of every factor's levels holds the same number of rows.
//!
//! Each mean is the sum's mean corrected by the mean of the residuals from it, as the one-way
//! ANOVA takes its means, so values near 10¹⁵ that differ in their last digits keep them; the
//! departures and effects are taken from differences between cell means, exact for close values.
//! The Show-code Python (statlab-report's `scripts/factor_plots.rs`) computes the same with
//! `math.fsum`, and scripts/references/factorPlots.py holds the engine to exact fractions.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::anova::remainder;

/// The most factors either plot takes.
pub const MOST_FACTORS: usize = 9;
/// The most levels a factor may have.
pub const MOST_LEVELS: usize = 50;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Factor {
    /// How many levels it has.
    pub levels: usize,
    /// Each row's level, by its index; null where the row has none.
    pub of: Vec<Option<usize>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FactorPlotsInput {
    /// Each response's values row by row; a missing one is null.
    pub responses: Vec<Vec<Option<f64>>>,
    pub factors: Vec<Factor>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FactorMeans {
    /// The mean at each level; null where a level has no rows.
    pub means: Vec<Option<f64>>,
    pub counts: Vec<usize>,
    /// The largest level mean less the smallest.
    pub spread: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PairMeans {
    pub first: usize,
    pub second: usize,
    /// The mean at each cell, by the first factor's level and then the second's.
    pub means: Vec<Vec<Option<f64>>>,
    pub counts: Vec<Vec<usize>>,
    /// The interaction effect, for two levels each with every cell filled.
    pub effect: Option<f64>,
    /// The largest departure from parallel lines, with every cell filled.
    pub departure: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResponseMeans {
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    pub mean: Option<f64>,
    pub balanced: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub factors: Option<Vec<FactorMeans>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pairs: Option<Vec<PairMeans>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FactorPlotsOutput {
    pub responses: Vec<ResponseMeans>,
}

/// The mean of values: the sum's mean, corrected by what its rounding leaves (`anova::remainder`).
pub fn mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let n = values.len() as f64;
    let rough = fsum(values.iter().copied()) / n;
    Some(rough + remainder(values, rough))
}

/// The departure from parallel lines and, for two levels each, the interaction effect, from the
/// cell means taken from the first one.
fn departure_of(means: &[Vec<Option<f64>>]) -> (Option<f64>, Option<f64>) {
    let Some(cells) = means.iter().map(|row| row.iter().copied().collect::<Option<Vec<f64>>>()).collect::<Option<Vec<_>>>() else {
        return (None, None);
    };
    let (a, b) = (cells.len(), cells.first().map_or(0, Vec::len));
    if a == 0 || b == 0 {
        return (None, None);
    }
    let base = cells[0][0];
    let d: Vec<Vec<f64>> = cells.iter().map(|row| row.iter().map(|m| m - base).collect()).collect();
    let rows: Vec<f64> = d.iter().map(|row| fsum(row.iter().copied()) / b as f64).collect();
    let columns: Vec<f64> = (0..b).map(|j| fsum(d.iter().map(|row| row[j])) / a as f64).collect();
    let grand = fsum(d.iter().flatten().copied()) / (a * b) as f64;
    let mut departure: f64 = 0.0;
    for i in 0..a {
        for j in 0..b {
            departure = departure.max(fsum([d[i][j], -rows[i], -columns[j], grand]).abs());
        }
    }
    let effect = (a == 2 && b == 2).then(|| ((cells[1][1] - cells[0][1]) - (cells[1][0] - cells[0][0])) / 2.0);
    (effect, Some(departure))
}

/// The means both plots draw: the levels' means for the main effects plot, the cells' of each
/// pair of factors for the interaction plot.
pub fn factor_plots(input: &FactorPlotsInput, pairs: bool) -> Result<FactorPlotsOutput, EngineError> {
    let factors = &input.factors;
    let least = if pairs { 2 } else { 1 };
    if factors.len() < least || factors.len() > MOST_FACTORS {
        return Err(EngineError::new(if pairs {
            format!("The interaction plot takes 2 to {MOST_FACTORS} factors.")
        } else {
            format!("The main effects plot takes 1 to {MOST_FACTORS} factors.")
        }));
    }
    if input.responses.is_empty() {
        return Err(EngineError::new("There is no response."));
    }
    for factor in factors {
        if factor.levels == 0 || factor.levels > MOST_LEVELS {
            return Err(EngineError::new(format!("A factor may have 1 to {MOST_LEVELS} levels.")));
        }
        if factor.of.iter().flatten().any(|&level| level >= factor.levels) {
            return Err(EngineError::new("A row names a level the factor does not have."));
        }
    }
    let mut responses = Vec::new();
    for response in &input.responses {
        let length = factors.iter().map(|factor| factor.of.len()).chain([response.len()]).max().unwrap_or(0);
        let at = |column: &[Option<usize>], i: usize| column.get(i).copied().flatten();
        let mut used: Vec<(f64, Vec<usize>)> = Vec::new();
        let mut seen = 0;
        for i in 0..length {
            let y = response.get(i).copied().flatten();
            let keys: Vec<Option<usize>> = factors.iter().map(|factor| at(&factor.of, i)).collect();
            if y.is_some() || keys.iter().any(Option::is_some) {
                seen += 1;
            }
            if let (Some(y), Some(keys)) = (y, keys.into_iter().collect::<Option<Vec<usize>>>()) {
                if !y.is_finite() {
                    return Err(EngineError::new("A value is too large to analyze."));
                }
                used.push((y, keys));
            }
        }
        let all: Vec<f64> = used.iter().map(|(y, _)| *y).collect();
        let mut combinations: HashMap<&[usize], usize> = HashMap::new();
        for (_, keys) in &used {
            *combinations.entry(keys.as_slice()).or_insert(0) += 1;
        }
        let cells = factors.iter().try_fold(1usize, |product, factor| product.checked_mul(factor.levels));
        let mut counts = combinations.values();
        let first = counts.next();
        let balanced = cells == Some(combinations.len()) && counts.all(|count| Some(count) == first);
        let main = (!pairs).then(|| {
            factors
                .iter()
                .enumerate()
                .map(|(j, factor)| {
                    let groups: Vec<Vec<f64>> = (0..factor.levels)
                        .map(|level| used.iter().filter(|(_, keys)| keys[j] == level).map(|(y, _)| *y).collect())
                        .collect();
                    let means: Vec<Option<f64>> = groups.iter().map(|group| mean(group)).collect();
                    let present: Vec<f64> = means.iter().flatten().copied().collect();
                    let spread = (!present.is_empty()).then(|| {
                        present.iter().copied().fold(f64::NEG_INFINITY, f64::max) - present.iter().copied().fold(f64::INFINITY, f64::min)
                    });
                    FactorMeans { means, counts: groups.iter().map(Vec::len).collect(), spread }
                })
                .collect()
        });
        let pair_means = pairs.then(|| {
            let mut out = Vec::new();
            for first in 0..factors.len() {
                for second in first + 1..factors.len() {
                    let (a, b) = (factors[first].levels, factors[second].levels);
                    let mut groups = vec![vec![Vec::new(); b]; a];
                    for (y, keys) in &used {
                        groups[keys[first]][keys[second]].push(*y);
                    }
                    let means: Vec<Vec<Option<f64>>> = groups.iter().map(|row| row.iter().map(|cell| mean(cell)).collect()).collect();
                    let (effect, departure) = departure_of(&means);
                    out.push(PairMeans {
                        first,
                        second,
                        counts: groups.iter().map(|row| row.iter().map(Vec::len).collect()).collect(),
                        means,
                        effect,
                        departure,
                    });
                }
            }
            out
        });
        responses.push(ResponseMeans {
            n: used.len(),
            missing: seen - used.len(),
            mean: mean(&all),
            balanced,
            factors: main,
            pairs: pair_means,
        });
    }
    Ok(FactorPlotsOutput { responses })
}
