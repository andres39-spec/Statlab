//! Two-level split-plot designs: Stat › DOE › Factorial design › Create split-plot design.
//!
//! One to three factors are hard to change (an oven's temperature), so their settings are set once
//! for a whole plot, a group of runs, and the other factors change from run to run within it. The
//! base design is a full factorial or a fraction of the e-Handbook's catalog (`doe_design`) whose
//! first factors are the hard ones: a whole plot for each combination of their levels, holding the
//! runs of the others. The whole plots are repeated, reset each time, which gives their own error;
//! their order is shuffled, within blocks if each repetition is one, and then the runs within each
//! whole plot.

use statlab_core::random::create_random;

use crate::doe_design::{Effect, FactorLevels, MOST_DESIGN_RUNS, MOST_REPLICATES, TwoLevel, order, shuffle};
use crate::operations::store_column;
use crate::worksheet::{Column, ColumnType, Value, Worksheet, used_column_count};

/// The factors that may be hard to change.
pub const HARD_FACTORS: std::ops::RangeInclusive<usize> = 1..=3;
/// The factors of a split-plot design in all.
pub const MOST_SPLIT_PLOT_FACTORS: usize = 10;

/// What is asked for: the base design, whose first `hard` factors are hard to change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitPlot {
    pub design: TwoLevel,
    pub hard: usize,
    /// The times each whole plot is set up, and the times each run is repeated within it.
    pub plots: usize,
    pub subplots: usize,
    /// Whether each repetition of the whole plots is a block.
    pub blocked: bool,
    pub randomize: bool,
    pub seed: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitPlotProblem {
    Factors,
    /// A factor that is easy to change would never change within a whole plot of this fraction.
    Fraction,
    Replicates,
    TooManyRuns,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitPlotRun {
    pub standard: usize,
    pub block: usize,
    pub plot: usize,
    pub levels: Vec<i8>,
}

/// The base factors of the hard ones, as an effect's mask.
fn hard_mask(hard: usize) -> Effect {
    (1 << hard) - 1
}

/// Whether every factor that is easy to change does change within the whole plots of this design.
pub fn splits(design: &TwoLevel, hard: usize) -> bool {
    hard < design.base && (hard..design.k).all(|j| design.repr(1 << j) & !hard_mask(hard) != 0)
}

/// The run counts of the base designs of k factors, `hard` of them hard to change, fewest first.
pub fn split_plot_run_choices(k: usize, hard: usize) -> Vec<usize> {
    let choices = TwoLevel::run_choices(k);
    choices.into_iter().filter(|&runs| TwoLevel::of(k, runs).is_some_and(|design| splits(&design, hard))).collect()
}

impl SplitPlot {
    /// The whole plots in all, and the runs in each.
    pub fn whole_plots(&self) -> usize {
        self.plots << self.hard
    }

    pub fn plot_runs(&self) -> usize {
        self.subplots * (self.design.runs() >> self.hard)
    }

    /// The effects of up to `up_to` factors that hold an easy factor and yet stay the same within
    /// each whole plot, so the whole plots' error judges them.
    pub fn confounded(&self, up_to: usize) -> Vec<Effect> {
        let mask = hard_mask(self.hard);
        let mut effects: Vec<Effect> = (1u32..1 << self.design.k)
            .filter(|&effect| {
                order(effect) <= up_to && effect & !mask != 0 && {
                    let column = self.design.repr(effect);
                    column != 0 && column & !mask == 0
                }
            })
            .collect();
        effects.sort_by(crate::doe_design::effect_order);
        effects
    }

    /// The whole plots' degrees of freedom left for their own error, once the blocks and the effects
    /// of up to `up_to` factors that stay the same within a whole plot are fitted.
    pub fn whole_left(&self, up_to: usize) -> usize {
        let mask = hard_mask(self.hard);
        let mut columns: Vec<Effect> = (1u32..1 << self.design.k)
            .filter(|&effect| order(effect) <= up_to)
            .map(|effect| self.design.repr(effect))
            .filter(|&column| column != 0 && column & !mask == 0)
            .collect();
        columns.sort_unstable();
        columns.dedup();
        self.whole_plots().saturating_sub(if self.blocked { self.plots } else { 1 } + columns.len())
    }

    pub fn check(&self) -> Result<(), SplitPlotProblem> {
        if !HARD_FACTORS.contains(&self.hard) || self.design.k <= self.hard || self.design.k > MOST_SPLIT_PLOT_FACTORS {
            return Err(SplitPlotProblem::Factors);
        }
        if !splits(&self.design, self.hard) {
            return Err(SplitPlotProblem::Fraction);
        }
        if !(1..=MOST_REPLICATES).contains(&self.plots) || !(1..=MOST_REPLICATES).contains(&self.subplots) {
            return Err(SplitPlotProblem::Replicates);
        }
        if self.whole_plots() * self.plot_runs() > MOST_DESIGN_RUNS {
            return Err(SplitPlotProblem::TooManyRuns);
        }
        Ok(())
    }
}

/// The design's runs in the order to do them, each whole plot's together.
pub fn split_plot_runs(plan: &SplitPlot) -> Result<Vec<SplitPlotRun>, SplitPlotProblem> {
    plan.check()?;
    let (design, settings) = (&plan.design, 1usize << plan.hard);
    // The whole plots, by repetition and then by the hard factors' settings in standard order.
    let mut plots: Vec<Vec<SplitPlotRun>> = Vec::with_capacity(plan.whole_plots());
    let mut standard = 0;
    for repetition in 0..plan.plots {
        for setting in 0..settings {
            let plot = plots.len();
            let block = if plan.blocked { repetition } else { 0 };
            let mut runs = Vec::with_capacity(plan.plot_runs());
            for _ in 0..plan.subplots {
                for i in (0..design.runs()).filter(|i| i % settings == setting) {
                    runs.push(SplitPlotRun { standard, block, plot, levels: design.run(i) });
                    standard += 1;
                }
            }
            plots.push(runs);
        }
    }
    if plan.randomize {
        let mut random = create_random(plan.seed);
        let per_block = if plan.blocked { settings } else { plots.len() };
        plots.chunks_mut(per_block).for_each(|block| shuffle(block, &mut random));
        plots.iter_mut().for_each(|runs| shuffle(runs, &mut random));
    }
    Ok(plots.into_iter().flatten().collect())
}

/// The names of a split-plot design's own columns.
pub struct SplitPlotColumnNames<'a> {
    pub standard: &'a str,
    pub run: &'a str,
    pub blocks: &'a str,
    pub plots: &'a str,
}

/// The worksheet with the design in new columns after its last used one: the standard order, the
/// run order, the block and the whole plot (all from 1) and each factor's level.
pub fn add_split_plot_worksheet(
    worksheet: &Worksheet,
    runs: &[SplitPlotRun],
    factors: &[(String, FactorLevels)],
    names: &SplitPlotColumnNames,
) -> Worksheet {
    let number = |value: usize| Some(Value::Number(value as f64));
    let numeric = |name: &str, values: Vec<Option<Value>>| Column { name: name.to_owned(), kind: ColumnType::Numeric, values };
    let mut columns = vec![
        numeric(names.standard, runs.iter().map(|run| number(run.standard + 1)).collect()),
        numeric(names.run, (1..=runs.len()).map(number).collect()),
        numeric(names.blocks, runs.iter().map(|run| number(run.block + 1)).collect()),
        numeric(names.plots, runs.iter().map(|run| number(run.plot + 1)).collect()),
    ];
    for (j, (name, levels)) in factors.iter().enumerate() {
        let kind = if levels.is_text() { ColumnType::Text } else { ColumnType::Numeric };
        let values = runs.iter().map(|run| levels.value(run.levels.get(j).copied().unwrap_or(0))).collect();
        columns.push(Column { name: name.clone(), kind, values });
    }
    let at = used_column_count(worksheet);
    columns.into_iter().enumerate().fold(worksheet.clone(), |sheet, (j, column)| store_column(&sheet, at + j, column))
}
