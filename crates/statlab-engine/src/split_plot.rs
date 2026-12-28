//! Stat › DOE › Factorial design › Analyze split-plot design: a response on factors some of which
//! are hard to change, set once for a whole plot of several runs, by the exact analysis of variance
//! of a balanced design (Montgomery, Design and Analysis of Experiments, 8th ed., section 14.4).
//!
//! - A run's value is the constant, its block, the terms of the factors, an error of its whole
//!   plot (variance σ²_WP) and an error of its own (σ²). A term whose columns stay the same within
//!   every whole plot is judged by the whole plots' error, and one whose columns add up to 0 within
//!   every whole plot by the runs' own (the subplots'), so the two sets are orthogonal and each
//!   test is exact. A term that is neither, or whole plots of different sizes, are refused.
//! - A factor of two levels is coded −1 and +1, one of k levels by k − 1 columns of 1 at a level,
//!   −1 at the last and 0 elsewhere; the blocks likewise.
//! - The least squares are in double-double. The residuals' whole-plot means give the whole plots'
//!   error, mΣr̄² on W − (the columns that stay the same) degrees of freedom for W whole plots of m
//!   runs; what is left within the whole plots, the subplots' error, on N − W − (the others).
//! - σ² is the subplots' mean square and σ²_WP = (MS_WP − MS_SP)/m, 0 when negative; R²(WP) is
//!   1 − SS_WP/(the sum of squares between the whole plots, less the blocks'), and R²(SP)
//!   1 − SS_SP/(the sum of squares within them).
//! - With every factor of two levels, each stratum's effects are drawn apart, judged by their t or,
//!   with three effects or more and no error of their own, by Lenth's method, and the equation in
//!   uncoded units comes at each combination of the text factors' levels.

use serde::{Deserialize, Serialize};
use statlab_core::double_double::{Dd, sum};
use statlab_core::least_squares::least_squares;
use statlab_core::pymath::ldexp;
use statlab_core::scipy::t_quantile;

use crate::EngineError;
use crate::anova::{f_sf, t_two_sided, unit_shift};
use crate::factorial::{EffectPoint, Lenth, UncodedEquation, effect_scores, lenth, uncoded_equations};
use crate::regression::AnovaLine;

/// The most factors and levels a design can have, and the most columns its model.
pub const MOST_FACTORS: usize = 10;
pub const MOST_LEVELS: usize = 50;
pub const MOST_COLUMNS: usize = 300;
/// The most runs.
pub const MOST_RUNS: usize = 10_000;

/// The least effects Lenth's method takes here.
const LEAST_LENTH: usize = 3;

/// A leverage this close to 1 is 1.
const LEVERAGE_ONE: f64 = 1e-12;

/// An error sum of squares at most this share of the total, (8ε)², is 0.
const ROUNDING: f64 = 64.0 * f64::EPSILON * f64::EPSILON;

/// A factor: how many levels it has and each row's, from 0.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SplitFactor {
    pub levels: usize,
    pub codes: Vec<usize>,
    /// Whether it is hard to change: the same in every run of a whole plot.
    #[serde(default)]
    pub hard: bool,
    /// The levels of a numeric factor of two levels, for the equation in uncoded units.
    #[serde(default)]
    pub range: Option<[f64; 2]>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SplitPlotInput {
    pub y: Vec<f64>,
    pub factors: Vec<SplitFactor>,
    /// Each row's whole plot, from 0.
    pub plots: Vec<usize>,
    /// Each row's block, from 0.
    #[serde(default)]
    pub blocks: Option<Vec<usize>>,
    /// Each term's factors, in order.
    pub terms: Vec<Vec<usize>>,
    #[serde(default = "default_alpha")]
    pub alpha: f64,
    /// Each row's place in the worksheet (1, 2, … when left out).
    #[serde(default)]
    pub rows: Vec<usize>,
}

fn default_alpha() -> f64 {
    0.05
}

/// A coefficient: the constant (no term, no block), a block's or a term's column (its levels, for
/// factors of more than two), judged by the whole plots' error or the subplots'.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitPlotCoefficient {
    pub term: Option<usize>,
    pub block: Option<usize>,
    pub levels: Vec<usize>,
    pub whole: bool,
    /// Twice the coefficient, for a term of factors of two levels.
    pub effect: Option<f64>,
    pub coefficient: f64,
    pub se: Option<f64>,
    pub t: Option<f64>,
    pub p: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SplitPlotSource {
    Blocks,
    Term,
    WholePlotError,
    SubplotError,
    Total,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitPlotRow {
    pub kind: SplitPlotSource,
    pub term: Option<usize>,
    pub whole: bool,
    #[serde(flatten)]
    pub line: AnovaLine,
}

/// The effects judged by one of the two errors.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stratum {
    pub whole: bool,
    pub effects: Vec<EffectPoint>,
    pub critical: Option<f64>,
    pub lenth: Option<Lenth>,
}

/// The mean response at a level of a factor.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelMean {
    pub factor: usize,
    pub level: usize,
    pub n: usize,
    pub mean: Option<f64>,
}

/// A whole plot: its mean, its fit by the terms and its residual, over the standard deviation the
/// whole plots' error gives it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlotMean {
    pub mean: Option<f64>,
    pub fit: Option<f64>,
    pub residual: Option<f64>,
    pub standardized: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitPlotUnusual {
    pub row: usize,
    pub y: f64,
    pub fit: Option<f64>,
    pub residual: Option<f64>,
    pub standardized: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitPlotOutput {
    pub n: usize,
    pub whole_plots: usize,
    /// The runs in each whole plot.
    pub plot_runs: usize,
    pub blocks: usize,
    /// The terms fitted, by their place among the terms given, and which of them the whole plots'
    /// error judges.
    pub model: Vec<usize>,
    pub whole: Vec<bool>,
    pub aliased: Vec<usize>,
    pub coefficients: Vec<SplitPlotCoefficient>,
    pub anova: Vec<SplitPlotRow>,
    /// S of the subplots, √MS_SP, and of the whole plots, √σ²_WP.
    pub s: Option<f64>,
    pub s_whole: Option<f64>,
    pub variance: Option<f64>,
    pub variance_whole: Option<f64>,
    /// (MS_WP − MS_SP)/m as it comes, below 0 when the whole plots differ less than their runs'
    /// scatter alone would make them.
    pub variance_whole_raw: Option<f64>,
    pub r_squared: Option<f64>,
    pub r_squared_whole: Option<f64>,
    pub r_squared_sub: Option<f64>,
    pub means: Vec<LevelMean>,
    pub strata: Vec<Stratum>,
    pub equations: Vec<UncodedEquation>,
    pub plots: Vec<PlotMean>,
    /// Each row's fit with its whole plot's own error, and what is left of it.
    pub fits: Vec<Option<f64>>,
    pub residuals: Vec<Option<f64>>,
    pub standardized: Vec<Option<f64>>,
    pub unusual: Vec<SplitPlotUnusual>,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// A column of the design matrix.
struct Column {
    term: Option<usize>,
    block: Option<usize>,
    levels: Vec<usize>,
    values: Vec<i32>,
}

fn invalid(input: &SplitPlotInput) -> Result<(), EngineError> {
    let (n, k) = (input.y.len(), input.factors.len());
    if !(2..=MOST_FACTORS).contains(&k) {
        return Err(EngineError::new(format!("Give from 2 to {MOST_FACTORS} factors.")));
    }
    let same_length = input.factors.iter().all(|factor| factor.codes.len() == n)
        && input.plots.len() == n
        && input.blocks.as_ref().is_none_or(|blocks| blocks.len() == n)
        && (input.rows.is_empty() || input.rows.len() == n);
    if !same_length {
        return Err(EngineError::new("Every run needs a level of each factor, a whole plot and a block."));
    }
    if !(4..=MOST_RUNS).contains(&n) {
        return Err(EngineError::new(format!("Give from 4 to {MOST_RUNS} runs.")));
    }
    if input.y.iter().any(|v| !v.is_finite()) {
        return Err(EngineError::new("Every response must be a finite number."));
    }
    if !(input.alpha > 0.0 && input.alpha < 1.0) {
        return Err(EngineError::new("The significance level must be between 0 and 1."));
    }
    for (j, factor) in input.factors.iter().enumerate() {
        if !(2..=MOST_LEVELS).contains(&factor.levels) || (0..factor.levels).any(|level| !factor.codes.contains(&level)) {
            return Err(EngineError::new(format!("Factor {} needs from 2 to {MOST_LEVELS} levels, each with a run.", j + 1)));
        }
        if factor.codes.iter().any(|&code| code >= factor.levels) {
            return Err(EngineError::new(format!("Factor {} has a run at none of its levels.", j + 1)));
        }
        if factor.range.is_some_and(|[low, high]| !(low.is_finite() && high.is_finite() && low < high) || factor.levels != 2) {
            return Err(EngineError::new(format!("Factor {}'s low level must be below its high level.", j + 1)));
        }
    }
    let hard = input.factors.iter().filter(|factor| factor.hard).count();
    if hard == 0 || hard == k {
        return Err(EngineError::new("A split-plot design has at least one factor that is hard to change and one that is easy to change."));
    }
    let counted = |codes: &[usize]| {
        let count = codes.iter().max().map_or(0, |code| code.saturating_add(1));
        count <= n && (0..count).all(|code| codes.contains(&code))
    };
    if !counted(&input.plots) || !input.blocks.as_deref().is_none_or(counted) {
        return Err(EngineError::new("Every whole plot and every block from the first to the last must have a run."));
    }
    if input.terms.is_empty() {
        return Err(EngineError::new("The model needs at least one term."));
    }
    for (t, term) in input.terms.iter().enumerate() {
        if term.is_empty() || term.windows(2).any(|pair| pair[0] >= pair[1]) || term.iter().any(|&f| f >= k) {
            return Err(EngineError::new("Each term must name different factors, in order."));
        }
        if input.terms[..t].contains(term) {
            return Err(EngineError::new("A term is given twice."));
        }
    }
    Ok(())
}

/// The columns of the constant, the blocks and the terms.
fn columns_of(input: &SplitPlotInput, blocks: usize) -> Result<Vec<Column>, EngineError> {
    let n = input.y.len();
    // A level's column: −1 and +1 for two levels, else 1 at the level and −1 at the last.
    let coded = |count: usize, level: usize, code: usize| -> i32 {
        if count == 2 {
            2 * code as i32 - 1
        } else if code == level {
            1
        } else if code + 1 == count {
            -1
        } else {
            0
        }
    };
    let mut columns = vec![Column { term: None, block: None, levels: Vec::new(), values: vec![1; n] }];
    if let Some(codes) = &input.blocks {
        for b in 0..blocks - 1 {
            // The blocks' coefficients are each block's own, two blocks' among them.
            let value = |&code: &usize| if code == b { 1 } else { -i32::from(code + 1 == blocks) };
            columns.push(Column { term: None, block: Some(b), levels: Vec::new(), values: codes.iter().map(value).collect() });
        }
    }
    for (t, term) in input.terms.iter().enumerate() {
        let mut combos: Vec<Vec<usize>> = vec![Vec::new()];
        for &f in term {
            let count = input.factors[f].levels;
            combos =
                combos.into_iter().flat_map(|prefix| (0..count - 1).map(move |level| [prefix.clone(), vec![level]].concat())).collect();
            if columns.len() + combos.len() > MOST_COLUMNS {
                return Err(EngineError::new(format!("The model has more than {MOST_COLUMNS} coefficients.")));
            }
        }
        for levels in combos {
            let value = |i: usize| -> i32 {
                term.iter().zip(&levels).map(|(&f, &level)| coded(input.factors[f].levels, level, input.factors[f].codes[i])).product()
            };
            columns.push(Column { term: Some(t), block: None, levels: levels.clone(), values: (0..n).map(value).collect() });
        }
    }
    Ok(columns)
}

pub fn analyze_split_plot(input: &SplitPlotInput) -> Result<SplitPlotOutput, EngineError> {
    invalid(input)?;
    let n = input.y.len();
    let place = |i: usize| input.rows.get(i).copied().unwrap_or(i + 1);
    let plot_count = input.plots.iter().max().map_or(0, |plot| plot + 1);
    let members: Vec<Vec<usize>> = {
        let mut members = vec![Vec::new(); plot_count];
        input.plots.iter().enumerate().for_each(|(i, &plot)| members[plot].push(i));
        members
    };
    let blocks = input.blocks.as_ref().map_or(1, |blocks| blocks.iter().max().map_or(1, |b| b + 1));
    // A whole plot keeps its block and the settings of the factors that are hard to change.
    for own in &members {
        let first = own[0];
        if let Some(&i) = own.iter().find(|&&i| input.blocks.as_ref().is_some_and(|blocks| blocks[i] != blocks[first])) {
            return Err(EngineError::new(format!(
                "Rows {} and {} are in the same whole plot but in different blocks.",
                place(first),
                place(i)
            )));
        }
        for (j, factor) in input.factors.iter().enumerate().filter(|(_, factor)| factor.hard) {
            if let Some(&i) = own.iter().find(|&&i| factor.codes[i] != factor.codes[first]) {
                return Err(EngineError::new(format!(
                    "Factor {} changes within a whole plot, between rows {} and {}: a hard-to-change factor keeps one level there.",
                    j + 1,
                    place(first),
                    place(i)
                )));
            }
        }
    }
    let m = members[0].len();
    if members.iter().any(|own| own.len() != m) {
        return Err(EngineError::new(
            "The whole plots have different numbers of runs: the exact analysis needs the same runs in each. Leave out the whole plots with a run missing, or analyze every run with a mixed effects model.",
        ));
    }
    if m == 1 {
        return Err(EngineError::new(
            "Each whole plot has one run, so nothing changes within it: analyze the design as a factorial design.",
        ));
    }

    let columns = columns_of(input, blocks)?;
    // Each column stays the same within every whole plot or adds up to 0 within each.
    let mut whole_column = Vec::with_capacity(columns.len());
    for column in &columns {
        let stays = members.iter().all(|own| own.iter().all(|&i| column.values[i] == column.values[own[0]]));
        if !stays && members.iter().any(|own| own.iter().map(|&i| column.values[i]).sum::<i32>() != 0) {
            return Err(EngineError::new(
                "The runs within the whole plots are not balanced: the exact analysis needs each whole plot to have every level of the other factors equally often. Leave out the whole plots with a run missing, or analyze every run with a mixed effects model.",
            ));
        }
        whole_column.push(stays);
    }

    let sy = unit_shift(&input.y);
    let ys: Vec<f64> = input.y.iter().map(|&v| ldexp(v, sy)).collect();
    let values: Vec<Vec<Dd>> = columns.iter().map(|column| column.values.iter().map(|&v| Dd::new(f64::from(v))).collect()).collect();
    let mut fit = least_squares(&values, &ys, None);
    let flat = ys.iter().all(|&v| v == ys[0]);
    if flat {
        // A flat response is its own constant exactly.
        fit.sst = 0.0;
        fit.coefficients.iter_mut().enumerate().for_each(|(j, b)| *b = if j == 0 { ys[0] } else { 0.0 });
    }
    let rank = |whole: bool| (0..columns.len()).filter(|&j| whole_column[j] == whole && !fit.aliased[j]).count();
    let (rank_whole, rank_sub) = (rank(true), rank(false));
    let (df_whole, df_sub) = (plot_count - rank_whole, n - plot_count - rank_sub);

    // The residuals in double-double, their whole-plot means and what is left within.
    let row = |i: usize| -> Vec<Dd> { values.iter().map(|column| column[i]).collect() };
    let raw: Vec<Dd> = (0..n).map(|i| if flat { Dd::ZERO } else { fit.residual(&row(i), ys[i]) }).collect();
    let size = Dd::new(m as f64);
    let plot_residual: Vec<Dd> = members.iter().map(|own| sum(own.iter().map(|&i| raw[i])) / size).collect();
    let within: Vec<Dd> = (0..n).map(|i| raw[i] - plot_residual[input.plots[i]]).collect();
    let rounded = |ss: f64, df: usize| if ss <= ROUNDING * fit.sst || fit.sst == 0.0 || df == 0 { 0.0 } else { ss };
    let sse_whole = rounded((sum(plot_residual.iter().map(|r| r.square())) * size).to_f64(), df_whole);
    let sse_sub = rounded(sum(within.iter().map(|r| r.square())).to_f64(), df_sub);
    let mean_square = |sse: f64, df: usize| if df > 0 { sse / df as f64 } else { f64::NAN };
    let (ms_whole, ms_sub) = (mean_square(sse_whole, df_whole), mean_square(sse_sub, df_sub));
    let error = |whole: bool| if whole { (ms_whole, df_whole) } else { (ms_sub, df_sub) };
    let back = |v: f64| finite(ldexp(v, -sy));
    let squares = |v: f64| finite(ldexp(v, -2 * sy));
    // The sum of squares between the whole plots, and within them.
    let plot_mean: Vec<Dd> = members.iter().map(|own| sum(own.iter().map(|&i| Dd::new(ys[i]))) / size).collect();
    let grand = sum(plot_mean.iter().copied()) / Dd::new(plot_count as f64);
    let between = (sum(plot_mean.iter().map(|mean| (*mean - grand).square())) * size).to_f64();
    let inside = sum((0..n).map(|i| (Dd::new(ys[i]) - plot_mean[input.plots[i]]).square())).to_f64();

    // The coefficients, each judged by its own error.
    let inverse = fit.inverse();
    let two_levels = |term: &[usize]| term.iter().all(|&f| input.factors[f].levels == 2);
    let coefficients: Vec<SplitPlotCoefficient> = columns
        .iter()
        .enumerate()
        .filter(|(j, _)| !fit.aliased[*j])
        .map(|(j, column)| {
            let whole = whole_column[j];
            let (ms, df) = error(whole);
            let coefficient = ldexp(fit.coefficients[j], -sy);
            let se = (df > 0).then(|| ldexp((ms * inverse[j][j]).sqrt(), -sy)).and_then(finite);
            let t = se.filter(|&se| se > 0.0).map(|se| coefficient / se).and_then(finite);
            let effect = column.term.filter(|&t| two_levels(&input.terms[t])).map(|_| 2.0 * coefficient).and_then(finite);
            SplitPlotCoefficient {
                term: column.term,
                block: column.block,
                levels: column.levels.clone(),
                whole,
                effect,
                coefficient,
                se,
                t,
                p: t.map(|t| t_two_sided(t, df as f64)),
            }
        })
        .collect();

    // The analysis of variance: the whole plots' lines, then the subplots'.
    let kept = |t: usize| -> Vec<usize> { (0..columns.len()).filter(|&j| columns[j].term == Some(t) && !fit.aliased[j]).collect() };
    let model: Vec<usize> = (0..input.terms.len()).filter(|&t| !kept(t).is_empty()).collect();
    let aliased: Vec<usize> = (0..input.terms.len()).filter(|&t| kept(t).is_empty()).collect();
    let is_whole = |t: usize| kept(t).iter().all(|&j| whole_column[j]);
    let line = |own: &[usize], whole: bool| -> AnovaLine {
        let ss = if flat { 0.0 } else { fit.adjusted_ss(own).max(0.0) };
        let (df, (ms_error, df_error)) = (own.len(), error(whole));
        let ms = ss / df as f64;
        let f = (df_error > 0 && ms_error > 0.0).then(|| ms / ms_error).and_then(finite);
        AnovaLine { df: df as f64, ss: squares(ss), ms: squares(ms), f, p: f.map(|f| f_sf(f, df as f64, df_error as f64)) }
    };
    let plain = |df: usize, ss: f64, ms: bool| AnovaLine {
        df: df as f64,
        ss: squares(ss),
        ms: (ms && df > 0).then(|| squares(ss / df as f64)).flatten(),
        f: None,
        p: None,
    };
    let mut anova = Vec::new();
    let block_columns: Vec<usize> = (0..columns.len()).filter(|&j| columns[j].block.is_some() && !fit.aliased[j]).collect();
    if !block_columns.is_empty() {
        anova.push(SplitPlotRow { kind: SplitPlotSource::Blocks, term: None, whole: true, line: line(&block_columns, true) });
    }
    let mut stratum_lines = |whole: bool, kind: SplitPlotSource, df: usize, sse: f64| {
        for &t in model.iter().filter(|&&t| is_whole(t) == whole) {
            anova.push(SplitPlotRow { kind: SplitPlotSource::Term, term: Some(t), whole, line: line(&kept(t), whole) });
        }
        anova.push(SplitPlotRow { kind, term: None, whole, line: plain(df, sse, true) });
    };
    stratum_lines(true, SplitPlotSource::WholePlotError, df_whole, sse_whole);
    stratum_lines(false, SplitPlotSource::SubplotError, df_sub, sse_sub);
    anova.push(SplitPlotRow { kind: SplitPlotSource::Total, term: None, whole: false, line: plain(n - 1, fit.sst, false) });

    // The variance components and the shares explained, the blocks' differences apart.
    let variance = (df_sub > 0).then_some(ms_sub);
    let raw_whole = (df_whole > 0 && df_sub > 0).then(|| (ms_whole - ms_sub) / m as f64);
    let variance_whole = raw_whole.map(|v| v.max(0.0));
    let block_ss = if block_columns.is_empty() || flat { 0.0 } else { fit.adjusted_ss(&block_columns).max(0.0) };
    let r_squared = (fit.sst > 0.0).then(|| 1.0 - (sse_whole + sse_sub) / fit.sst);
    let left = between - block_ss;
    let r_squared_whole = (df_whole > 0 && left > ROUNDING * fit.sst && fit.sst > 0.0).then(|| 1.0 - sse_whole / left);
    let r_squared_sub = (df_sub > 0 && inside > ROUNDING * fit.sst && fit.sst > 0.0).then(|| 1.0 - sse_sub / inside);

    // Each factor's mean response at each level.
    let mut means = Vec::new();
    for (j, factor) in input.factors.iter().enumerate() {
        for level in 0..factor.levels {
            let own: Vec<usize> = (0..n).filter(|&i| factor.codes[i] == level).collect();
            let mean = sum(own.iter().map(|&i| Dd::new(ys[i]))) / Dd::new(own.len() as f64);
            means.push(LevelMean { factor: j, level, n: own.len(), mean: back(mean.to_f64()) });
        }
    }

    // The effects plots, each stratum's apart, when every factor has two levels.
    let all_two = input.factors.iter().all(|factor| factor.levels == 2);
    let mut strata = Vec::new();
    for whole in [true, false] {
        let own: Vec<(usize, f64, Option<f64>, Option<f64>)> =
            coefficients.iter().filter(|c| c.whole == whole && all_two).filter_map(|c| Some((c.term?, c.effect?, c.t, c.p))).collect();
        if own.is_empty() {
            continue;
        }
        let (ms, df) = error(whole);
        let judged = df > 0 && ms > 0.0;
        let sizes: Vec<f64> = own.iter().map(|(_, effect, _, _)| *effect).collect();
        let lenth = if judged || own.len() < LEAST_LENTH { None } else { lenth(&sizes, input.alpha) };
        let critical = judged.then(|| -t_quantile(input.alpha / 2.0, df as f64)).and_then(finite);
        let plotted: Vec<f64> = own.iter().map(|(_, effect, t, _)| if judged { t.unwrap_or(0.0) } else { *effect }).collect();
        let effects = own
            .iter()
            .zip(effect_scores(&plotted))
            .map(|(&(term, effect, t, p), (normal_score, half_normal_score))| EffectPoint {
                term,
                effect,
                standardized: t.filter(|_| judged),
                normal_score,
                half_normal_score,
                significant: if judged { p.is_some_and(|p| p < input.alpha) } else { lenth.as_ref().is_some_and(|l| effect.abs() > l.me) },
            })
            .collect();
        strata.push(Stratum { whole, effects, critical, lenth });
    }
    let equations = if all_two {
        let reported: Vec<(Option<usize>, f64)> =
            coefficients.iter().filter(|c| c.block.is_none()).map(|c| (c.term, c.coefficient)).collect();
        let ranges: Vec<Option<[f64; 2]>> = input.factors.iter().map(|factor| factor.range).collect();
        uncoded_equations(input.factors.len(), &input.terms, &ranges, &reported)
    } else {
        Vec::new()
    };

    // The leverages: a whole plot's among the whole plots, and a run's among the runs of all, whose
    // whole plot takes 1/m of it.
    let share = |i: usize, whole: bool| -> f64 {
        let own: Vec<usize> = (0..columns.len()).filter(|&j| whole_column[j] == whole && !fit.aliased[j]).collect();
        own.iter()
            .flat_map(|&a| own.iter().map(move |&b| (a, b)))
            .map(|(a, b)| f64::from(columns[a].values[i]) * inverse[a][b] * f64::from(columns[b].values[i]))
            .sum()
    };
    let over =
        |residual: f64, ms: f64, rest: f64| (ms > 0.0 && rest > LEVERAGE_ONE).then(|| residual / (ms * rest).sqrt()).and_then(finite);
    let plots: Vec<PlotMean> = members
        .iter()
        .enumerate()
        .map(|(plot, own)| {
            let residual = plot_residual[plot].to_f64();
            PlotMean {
                mean: back(plot_mean[plot].to_f64()),
                fit: back((plot_mean[plot] - plot_residual[plot]).to_f64()),
                residual: back(residual),
                standardized: over(residual, ms_whole / m as f64, 1.0 - m as f64 * share(own[0], true)),
            }
        })
        .collect();
    let fits: Vec<Option<f64>> = (0..n).map(|i| back((Dd::new(ys[i]) - within[i]).to_f64())).collect();
    let residuals: Vec<Option<f64>> = within.iter().map(|r| back(r.to_f64())).collect();
    let standardized: Vec<Option<f64>> = (0..n).map(|i| over(within[i].to_f64(), ms_sub, 1.0 - 1.0 / m as f64 - share(i, false))).collect();
    let unusual = (0..n)
        .filter(|&i| standardized[i].is_some_and(|r| r.abs() > 2.0))
        .map(|i| SplitPlotUnusual { row: place(i), y: input.y[i], fit: fits[i], residual: residuals[i], standardized: standardized[i] })
        .collect();

    Ok(SplitPlotOutput {
        n,
        whole_plots: plot_count,
        plot_runs: m,
        blocks,
        whole: model.iter().map(|&t| is_whole(t)).collect(),
        model,
        aliased,
        coefficients,
        anova,
        s: variance.map(f64::sqrt).and_then(back),
        s_whole: variance_whole.map(f64::sqrt).and_then(back),
        variance: variance.and_then(squares),
        variance_whole: variance_whole.and_then(squares),
        variance_whole_raw: raw_whole.and_then(squares),
        r_squared,
        r_squared_whole,
        r_squared_sub,
        means,
        strata,
        equations,
        plots,
        fits,
        residuals,
        standardized,
        unusual,
    })
}
