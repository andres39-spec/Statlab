//! Stat › Quality Tools › Gage Study › Gage run chart: every reading of a gage study plotted by part,
//! each operator's in the order taken, about the mean of them all, with the numbers a reader looks
//! for on it: each part's and each operator's mean, each operator's range on each part with their
//! average R̄ and, when every part has the same number of readings by each operator, the range
//! chart's upper limit D₄R̄, a range past which is a repeat that disagrees more than the rest of the
//! study explains; and the mean of each trial (the first reading of each part by each operator, the
//! second, …), which shows drift between rounds. It has no test.
//!
//! The study need not be balanced or crossed: a part an operator did not measure is left out, so
//! a nested study's data plot too. The means are taken in two passes (`anova::centred`), and values
//! past 2¹²⁸ or below 2⁻¹²⁸ in size are worked in units of a power of two. The Show-code Python
//! (statlab-report's `scripts/gage.rs`) computes the same with NumPy, and
//! scripts/references/gageRR.py holds the engine to exact fractions and the Learn article's worked
//! example.

use serde::{Deserialize, Serialize};
use statlab_core::constants::range_constants;
use statlab_core::pymath::ldexp;

use crate::EngineError;
use crate::anova::{Centred, centred, unit_shift};
use crate::gage::MOST_MEASUREMENTS;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunChartInput {
    /// Each part's readings by each operator, in the order taken: `cells[part][operator][trial]`.
    pub cells: Vec<Vec<Vec<f64>>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunChartOutput {
    pub n: usize,
    pub mean: f64,
    pub part_counts: Vec<usize>,
    /// Each part's mean; none for a part with no readings.
    pub part_means: Vec<Option<f64>>,
    pub operator_counts: Vec<usize>,
    pub operator_means: Vec<Option<f64>>,
    /// Each operator's range on each part, `ranges[part][operator]`; none with fewer than 2 readings.
    pub ranges: Vec<Vec<Option<f64>>>,
    /// The average of the ranges; none when no part has 2 readings by one operator.
    pub r_bar: Option<f64>,
    /// The number of readings of each part by each operator, when it is the same for every one
    /// measured and at least 2.
    pub trials: Option<usize>,
    /// D₄R̄, with that number of readings.
    pub r_upper: Option<f64>,
    /// The mean of the first reading of each part by each operator, of the second, ….
    pub trial_means: Vec<f64>,
    pub trial_counts: Vec<usize>,
}

fn mean_of(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let Centred { mean, .. } = centred(values);
    Some(mean)
}

/// The largest value less the smallest.
fn range(values: &[f64]) -> f64 {
    let most = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let least = values.iter().copied().fold(f64::INFINITY, f64::min);
    most - least
}

pub fn gage_run_chart(input: &RunChartInput) -> Result<RunChartOutput, EngineError> {
    let cells = &input.cells;
    let n: usize = cells.iter().flatten().map(Vec::len).sum();
    if n == 0 {
        return Err(EngineError::new("A gage run chart needs at least one measurement."));
    }
    if n > MOST_MEASUREMENTS {
        return Err(EngineError::new(format!("A gage run chart takes at most {MOST_MEASUREMENTS} measurements.")));
    }
    let operators = cells.first().map_or(0, Vec::len);
    if cells.iter().any(|by_operator| by_operator.len() != operators) {
        return Err(EngineError::new("Every part needs a list of readings for each operator."));
    }
    if cells.iter().flatten().flatten().any(|y| !y.is_finite()) {
        return Err(EngineError::new("A gage run chart needs finite measurements."));
    }
    let shift = unit_shift(cells.iter().flatten().flatten());
    if shift == 0 {
        return Ok(in_units(cells, n));
    }
    let scaled: Vec<Vec<Vec<f64>>> = cells
        .iter()
        .map(|by_operator| by_operator.iter().map(|trials| trials.iter().map(|&y| ldexp(y, shift)).collect()).collect())
        .collect();
    let mut output = in_units(&scaled, n);
    let back = |v: &mut f64| *v = ldexp(*v, -shift);
    back(&mut output.mean);
    for v in output.part_means.iter_mut().chain(output.operator_means.iter_mut()).chain(output.ranges.iter_mut().flatten()).flatten() {
        back(v);
    }
    for v in output.r_bar.iter_mut().chain(output.r_upper.iter_mut()).chain(output.trial_means.iter_mut()) {
        back(v);
    }
    Ok(output)
}

fn in_units(cells: &[Vec<Vec<f64>>], n: usize) -> RunChartOutput {
    let operators = cells.first().map_or(0, Vec::len);
    let all: Vec<f64> = cells.iter().flatten().flatten().copied().collect();
    let part_values: Vec<Vec<f64>> = cells.iter().map(|by_operator| by_operator.iter().flatten().copied().collect()).collect();
    let operator_values: Vec<Vec<f64>> =
        (0..operators).map(|j| cells.iter().flat_map(|by_operator| by_operator[j].iter().copied()).collect()).collect();
    let ranges: Vec<Vec<Option<f64>>> =
        cells.iter().map(|by_operator| by_operator.iter().map(|trials| (trials.len() >= 2).then(|| range(trials))).collect()).collect();
    let found: Vec<f64> = ranges.iter().flatten().flatten().copied().collect();
    let r_bar = mean_of(&found);
    // The range chart's limit needs one number of readings for every part an operator measured.
    let mut counts = cells.iter().flatten().map(Vec::len).filter(|&count| count > 0);
    let first = counts.next().unwrap_or(0);
    let trials = (first >= 2 && counts.all(|count| count == first)).then_some(first);
    let r_upper = trials.zip(r_bar).map(|(m, r_bar)| {
        let (d2, d3) = range_constants(m as u32);
        (1.0 + 3.0 * d3 / d2) * r_bar
    });
    let most = cells.iter().flatten().map(Vec::len).max().unwrap_or(0);
    let by_trial: Vec<Vec<f64>> = (0..most).map(|k| cells.iter().flatten().filter_map(|trials| trials.get(k).copied()).collect()).collect();
    RunChartOutput {
        n,
        mean: mean_of(&all).unwrap_or(f64::NAN),
        part_counts: part_values.iter().map(Vec::len).collect(),
        part_means: part_values.iter().map(|values| mean_of(values)).collect(),
        operator_counts: operator_values.iter().map(Vec::len).collect(),
        operator_means: operator_values.iter().map(|values| mean_of(values)).collect(),
        ranges,
        r_bar,
        trials,
        r_upper,
        trial_means: by_trial.iter().map(|values| mean_of(values).unwrap_or(f64::NAN)).collect(),
        trial_counts: by_trial.iter().map(Vec::len).collect(),
    }
}
