//! Stat › DOE › Taguchi design › Analyze Taguchi design (P7h): each run's responses, one column
//! for each noise condition, summed up as Taguchi does (System of Experimental Design, 1987;
//! Phadke, Quality Engineering Using Robust Design, 1989, chapter 5), and the factors' effects on
//! those summaries.
//!
//! - The rows used are those where every factor has a level and every response a value; a row
//!   with nothing at all is not counted, and every other row left out is a missing one.
//! - Each run's signal-to-noise ratio, in decibels, by the goal: larger is better,
//!   −10 log₁₀(Σ(1/yᵢ²)/n); smaller is better, −10 log₁₀(Σyᵢ²/n); nominal is best,
//!   10 log₁₀(ȳ²/s²); and nominal is best by the spread alone, −10 log₁₀(s²). A run whose ratio
//!   cannot be taken (a 0 for larger is better, every value 0 for smaller is better, no spread or
//!   a mean of 0 for nominal is best) has none, and is left out of the ratio's tables. Each sum is
//!   taken in units of the run's largest or smallest |y|, and its logarithm added back, so values
//!   near 1e±200 keep their digits; s² is Σ(y − m)² − (Σ(y − m))²/n about the rounded mean m.
//! - Each run's mean and, with two responses or more, its standard deviation.
//! - The response tables: for the ratios, the means and the standard deviations, the average at
//!   each level of each factor (the sum's mean corrected by what its rounding leaves, as the main
//!   effects plot takes it), each factor's delta (its largest level average less its smallest)
//!   and its rank (1 the largest delta; equal deltas share a rank).
//! - The linear model of the ratios and of the means on the factors, each coded (1, 0, −1) against
//!   its last level present, by least squares on statlab-core's double-double QR: the
//!   coefficients with their t tests, each factor's sequential and adjusted sums of squares (the
//!   error the fit gains without it) with their F tests, S, R² and R²(adj). An array filled by
//!   its factors leaves no error, and so no tests.
//! - The best level of each factor, the one with the highest average ratio, and the ratio, mean
//!   and standard deviation each model predicts there.

use serde::{Deserialize, Serialize};
use statlab_core::double_double::Dd;
use statlab_core::least_squares::least_squares;
use statlab_core::pymath::ldexp;
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::anova::{f_sf, t_two_sided, unit_shift};
use crate::factor_plots::{Factor, mean};

/// The most response columns, one for each noise condition.
pub const MOST_RESPONSES: usize = 50;
/// The most factors.
pub const MOST_FACTORS: usize = 50;
/// The most levels a factor may have.
pub const MOST_LEVELS: usize = 50;

/// An error sum of squares within this share of the total is rounding.
const ROUNDING: f64 = 64.0 * f64::EPSILON * f64::EPSILON;

/// The goal the signal-to-noise ratio scores.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Signal {
    Larger,
    Smaller,
    Nominal,
    NominalSd,
}

fn default_alpha() -> f64 {
    0.05
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TaguchiInput {
    /// Each response column's values row by row; a missing one is null.
    pub responses: Vec<Vec<Option<f64>>>,
    pub factors: Vec<Factor>,
    pub signal: Signal,
    #[serde(default = "default_alpha")]
    pub alpha: f64,
}

/// One run's summaries.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Run {
    /// Its row in the worksheet, from 0.
    pub row: usize,
    pub sn: Option<f64>,
    pub mean: f64,
    pub sd: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Coefficient {
    /// The factor, or none for the constant.
    pub factor: Option<usize>,
    /// The factor's level (its effect against the mean of its levels).
    pub level: Option<usize>,
    pub coefficient: Option<f64>,
    pub se: Option<f64>,
    pub t: Option<f64>,
    pub p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnovaRow {
    /// "factor", "error" or "total".
    pub source: &'static str,
    pub factor: Option<usize>,
    pub df: usize,
    pub seq_ss: Option<f64>,
    pub ss: Option<f64>,
    pub ms: Option<f64>,
    pub f: Option<f64>,
    pub p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub df_error: usize,
    pub coefficients: Vec<Coefficient>,
    pub anova: Vec<AnovaRow>,
    pub s: Option<f64>,
    pub r_squared: Option<f64>,
    pub r_squared_adj: Option<f64>,
    /// The factors some of whose effects the runs cannot tell apart from others'.
    pub aliased: Vec<usize>,
}

/// A response table: the S/N ratios', the means' or the standard deviations'.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Characteristic {
    /// "sn", "mean" or "sd".
    pub kind: &'static str,
    /// The runs that have one.
    #[serde(rename = "N")]
    pub n: usize,
    pub grand: f64,
    /// Each factor's average at each level; none where no run has the level.
    pub levels: Vec<Vec<Option<f64>>>,
    pub delta: Vec<Option<f64>>,
    pub rank: Vec<Option<usize>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Model>,
    /// What its model predicts at the best levels.
    pub prediction: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TaguchiOutput {
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    pub responses: usize,
    pub signal: Signal,
    pub alpha: f64,
    pub runs: Vec<Run>,
    pub characteristics: Vec<Characteristic>,
    /// Each factor's level with the highest average ratio.
    pub best: Option<Vec<usize>>,
}

const LOG10_2: f64 = std::f64::consts::LOG10_2;

/// log₁₀(x·2^k) for x > 0, without forming x·2^k.
fn log10_scaled(x: f64, k: i32) -> f64 {
    x.log10() + f64::from(k) * LOG10_2
}

/// A run's mean, and its sum of squares about the mean scaled by 2^(2k) with k, so that values
/// near 1e±200 neither overflow nor underflow.
fn centred(values: &[f64]) -> (f64, f64, i32) {
    let k = unit_shift(values);
    let scaled: Vec<f64> = values.iter().map(|&v| ldexp(v, k)).collect();
    let n = scaled.len() as f64;
    let m = mean(&scaled).unwrap_or(0.0);
    let deviations: Vec<f64> = scaled.iter().map(|&v| v - m).collect();
    let total = fsum(deviations.iter().copied());
    let ss = (fsum(deviations.iter().map(|d| d * d)) - total * total / n).max(0.0);
    (ldexp(m, -k), ss, k)
}

/// What a run's mean, rounded to a double, leaves of the exact mean: the mean of the departures
/// from it, so that the models of the means keep their digits on values far from 0.
fn mean_remainder(values: &[f64]) -> f64 {
    let k = unit_shift(values);
    let scaled: Vec<f64> = values.iter().map(|&v| ldexp(v, k)).collect();
    let m = mean(&scaled).unwrap_or(0.0);
    ldexp(fsum(scaled.iter().map(|&v| v - m)) / scaled.len() as f64, -k)
}

/// A run's signal-to-noise ratio, mean and standard deviation.
fn summarize(values: &[f64], signal: Signal) -> (Option<f64>, f64, Option<f64>) {
    let n = values.len();
    let (m, ss, k) = centred(values);
    // log₁₀ of s², and s, when there is a spread.
    let log_variance = (n > 1 && ss > 0.0).then(|| log10_scaled(ss / (n - 1) as f64, -2 * k));
    let sd = (n > 1).then(|| ldexp((ss / (n - 1) as f64).sqrt(), -k));
    let sn = match signal {
        Signal::Larger => {
            let least = values.iter().fold(f64::INFINITY, |a, v| a.min(v.abs()));
            (least > 0.0).then(|| {
                let a = fsum(values.iter().map(|v| (least / v).powi(2))) / n as f64;
                -10.0 * a.log10() + 20.0 * least.log10()
            })
        }
        Signal::Smaller => {
            let most = values.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            (most > 0.0).then(|| {
                let a = fsum(values.iter().map(|v| (v / most).powi(2))) / n as f64;
                -10.0 * a.log10() - 20.0 * most.log10()
            })
        }
        Signal::Nominal => log_variance.filter(|_| m != 0.0).map(|lv| 20.0 * m.abs().log10() - 10.0 * lv),
        Signal::NominalSd => log_variance.map(|lv| -10.0 * lv),
    };
    (sn.filter(|v| v.is_finite()), m, sd.filter(|v| v.is_finite()))
}

/// Each factor's coded columns over the runs: for the levels present, one column for each but
/// the last, 1 at its level, −1 at the last level, 0 elsewhere.
fn coded(levels_of: &[Vec<usize>], counts: &[usize]) -> (Vec<Vec<usize>>, Vec<Vec<Dd>>, Vec<usize>) {
    let mut present_levels = Vec::new();
    let mut columns = Vec::new();
    let mut owner = Vec::new();
    for (f, of) in levels_of.iter().enumerate() {
        let present: Vec<usize> = (0..counts[f]).filter(|level| of.contains(level)).collect();
        if let Some((&last, rest)) = present.split_last() {
            for &level in rest {
                columns.push(
                    of.iter()
                        .map(|&l| {
                            if l == level {
                                Dd::ONE
                            } else if l == last {
                                Dd::new(-1.0)
                            } else {
                                Dd::ZERO
                            }
                        })
                        .collect(),
                );
                owner.push(f);
            }
        }
        present_levels.push(present);
    }
    (present_levels, columns, owner)
}

/// The linear model of y on the factors, and what it predicts at the levels `at`.
/// `y` is given less `offset`, which the constant and the prediction add back.
fn model(y: &[f64], offset: f64, levels_of: &[Vec<usize>], counts: &[usize], at: Option<&[usize]>) -> (Model, Option<f64>) {
    let n = y.len();
    let sy = unit_shift(y);
    let ys: Vec<f64> = y.iter().map(|&v| ldexp(v, sy)).collect();
    let (present, factor_columns, owner) = coded(levels_of, counts);
    let columns: Vec<Vec<Dd>> = std::iter::once(vec![Dd::ONE; n]).chain(factor_columns).collect();
    let fit = least_squares(&columns, &ys, None);
    let sst = fit.sst;
    let flat = sst == 0.0;
    let sse = if flat || fit.sse <= ROUNDING * sst { 0.0 } else { fit.sse };
    let df_error = n - fit.rank;
    let mse = (df_error > 0).then(|| sse / df_error as f64);
    let inverse = fit.inverse();
    let back = |v: f64| Some(ldexp(v, -sy)).filter(|v| v.is_finite());
    let squares = |v: f64| Some(ldexp(v, -2 * sy)).filter(|v| v.is_finite());
    // A flat response is its own constant exactly.
    let coefficient_of = |j: usize| -> Option<f64> {
        if fit.aliased[j] {
            None
        } else if flat {
            Some(if j == 0 { ys[0] } else { 0.0 })
        } else {
            Some(fit.coefficients[j])
        }
    };
    let mut coefficients = Vec::new();
    for j in 0..columns.len() {
        let factor = (j > 0).then(|| owner[j - 1]);
        let level = factor.map(|f| {
            let before = (1..j).filter(|&i| owner[i - 1] == f).count();
            present[f][before]
        });
        let b = coefficient_of(j);
        let se = (!fit.aliased[j]).then_some(()).and(mse).map(|mse| (mse * inverse[j][j]).sqrt());
        let coefficient = b.and_then(back).map(|b| if j == 0 { b + offset } else { b });
        // The constant's t is of the constant with the offset added back.
        let t = if j == 0 && offset != 0.0 {
            coefficient.zip(se.and_then(back)).filter(|(_, se)| *se > 0.0).map(|(b, se)| b / se)
        } else {
            b.zip(se).filter(|(_, se)| *se > 0.0).map(|(b, se)| b / se)
        };
        let p = t.map(|t| t_two_sided(t, df_error as f64));
        coefficients.push(Coefficient { factor, level, coefficient, se: se.and_then(back), t, p });
    }
    // Each factor's sequential and adjusted sums of squares.
    let mut anova = Vec::new();
    let mut aliased = Vec::new();
    for (f, levels) in present.iter().enumerate() {
        let own: Vec<usize> = (1..columns.len()).filter(|&j| owner[j - 1] == f).collect();
        let kept = own.iter().filter(|&&j| !fit.aliased[j]).count();
        if kept < levels.len().saturating_sub(1) {
            aliased.push(f);
        }
        let seq = if flat { 0.0 } else { own.iter().map(|&j| fit.sequential[j]).sum::<f64>() };
        let reduced: Vec<Vec<Dd>> = (0..columns.len()).filter(|j| !own.contains(j)).map(|j| columns[j].clone()).collect();
        let without = least_squares(&reduced, &ys, None);
        let df = fit.rank - without.rank;
        let ss = if flat { 0.0 } else { (without.sse - sse).max(0.0) };
        let ms = (df > 0).then(|| ss / df as f64);
        let f_ratio = ms.zip(mse).filter(|(_, mse)| *mse > 0.0).map(|(ms, mse)| ms / mse);
        let p = f_ratio.map(|f| f_sf(f, df as f64, df_error as f64));
        anova.push(AnovaRow {
            source: "factor",
            factor: Some(f),
            df,
            seq_ss: squares(seq),
            ss: squares(ss),
            ms: ms.and_then(squares),
            f: f_ratio,
            p,
        });
    }
    anova.push(AnovaRow {
        source: "error",
        factor: None,
        df: df_error,
        seq_ss: squares(sse),
        ss: squares(sse),
        ms: mse.and_then(squares),
        f: None,
        p: None,
    });
    anova.push(AnovaRow { source: "total", factor: None, df: n - 1, seq_ss: squares(sst), ss: squares(sst), ms: None, f: None, p: None });
    let r_squared = (sst > 0.0).then(|| 1.0 - sse / sst);
    let r_squared_adj = mse.filter(|_| sst > 0.0 && n > 1).map(|mse| 1.0 - mse / (sst / (n - 1) as f64));
    // The prediction: the constant plus each factor's effect at its level, the last level's
    // the negative of the others'.
    let prediction = at.and_then(|at| {
        let mut total = vec![Dd::new(coefficient_of(0)?)];
        for (f, &level) in at.iter().enumerate() {
            let own: Vec<usize> = (1..columns.len()).filter(|&j| owner[j - 1] == f).collect();
            let place = present[f].iter().position(|&l| l == level)?;
            if place < own.len() {
                total.push(Dd::new(coefficient_of(own[place])?));
            } else {
                for &j in &own {
                    total.push(Dd::new(-coefficient_of(j)?));
                }
            }
        }
        back(statlab_core::double_double::sum(total).to_f64()).map(|v| v + offset)
    });
    let model = Model { df_error, coefficients, anova, s: mse.map(f64::sqrt).and_then(back), r_squared, r_squared_adj, aliased };
    (model, prediction)
}

/// A response table over the runs that have a value.
fn table(kind: &'static str, values: &[Option<f64>], levels_of: &[Vec<usize>], counts: &[usize]) -> Option<Characteristic> {
    let rows: Vec<usize> = (0..values.len()).filter(|&i| values[i].is_some()).collect();
    if rows.is_empty() {
        return None;
    }
    let y: Vec<f64> = rows.iter().filter_map(|&i| values[i]).collect();
    let grand = mean(&y)?;
    let levels: Vec<Vec<Option<f64>>> = levels_of
        .iter()
        .zip(counts)
        .map(|(of, &count)| {
            (0..count)
                .map(|level| {
                    let at: Vec<f64> = rows.iter().filter(|&&i| of[i] == level).filter_map(|&i| values[i]).collect();
                    mean(&at)
                })
                .collect()
        })
        .collect();
    let delta: Vec<Option<f64>> = levels
        .iter()
        .map(|means| {
            let present: Vec<f64> = means.iter().flatten().copied().collect();
            (present.len() > 1).then(|| {
                let most = present.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let least = present.iter().copied().fold(f64::INFINITY, f64::min);
                most - least
            })
        })
        .collect();
    let rank = delta.iter().map(|d| d.map(|d| 1 + delta.iter().flatten().filter(|&&other| other > d).count())).collect();
    Some(Characteristic { kind, n: rows.len(), grand, levels, delta, rank, model: None, prediction: None })
}

pub fn analyze_taguchi(input: &TaguchiInput) -> Result<TaguchiOutput, EngineError> {
    let r = input.responses.len();
    if !(1..=MOST_RESPONSES).contains(&r) {
        return Err(EngineError::new(format!("Give from 1 to {MOST_RESPONSES} response columns.")));
    }
    if matches!(input.signal, Signal::Nominal | Signal::NominalSd) && r < 2 {
        return Err(EngineError::new("A nominal-is-best ratio needs at least two response columns, to see the spread."));
    }
    let k = input.factors.len();
    if !(1..=MOST_FACTORS).contains(&k) {
        return Err(EngineError::new(format!("Give from 1 to {MOST_FACTORS} factors.")));
    }
    if input.factors.iter().any(|factor| !(2..=MOST_LEVELS).contains(&factor.levels)) {
        return Err(EngineError::new(format!("Each factor needs from 2 to {MOST_LEVELS} levels.")));
    }
    if !(input.alpha > 0.0 && input.alpha < 1.0) {
        return Err(EngineError::new("The significance level must lie between 0 and 1."));
    }
    let rows = input.responses[0].len();
    if input.responses.iter().any(|column| column.len() != rows) || input.factors.iter().any(|factor| factor.of.len() != rows) {
        return Err(EngineError::new("Every column needs the same number of rows."));
    }
    if input.responses.iter().flatten().flatten().any(|v| !v.is_finite()) {
        return Err(EngineError::new("Every response must be a finite number."));
    }
    if input.factors.iter().any(|factor| factor.of.iter().flatten().any(|&level| level >= factor.levels)) {
        return Err(EngineError::new("A row's level is past its factor's levels."));
    }
    let mut runs = Vec::new();
    let mut missing = 0;
    for i in 0..rows {
        let values: Option<Vec<f64>> = input.responses.iter().map(|column| column[i]).collect();
        let levels: Option<Vec<usize>> = input.factors.iter().map(|factor| factor.of[i]).collect();
        match (values, levels) {
            (Some(values), Some(_)) => {
                let (sn, mean, sd) = summarize(&values, input.signal);
                runs.push(Run { row: i, sn, mean, sd });
            }
            _ => {
                let empty =
                    input.responses.iter().all(|column| column[i].is_none()) && input.factors.iter().all(|factor| factor.of[i].is_none());
                if !empty {
                    missing += 1;
                }
            }
        }
    }
    if runs.len() < 2 {
        return Err(EngineError::new("At least two rows need every factor and every response."));
    }
    let counts: Vec<usize> = input.factors.iter().map(|factor| factor.levels).collect();
    let all_levels: Vec<Vec<usize>> =
        input.factors.iter().map(|factor| runs.iter().map(|run| factor.of[run.row].unwrap_or(0)).collect()).collect();
    let mut characteristics = Vec::new();
    let sn: Vec<Option<f64>> = runs.iter().map(|run| run.sn).collect();
    let means: Vec<Option<f64>> = runs.iter().map(|run| Some(run.mean)).collect();
    // The means' model is fitted to each run's exact mean less the first run's, the rounded mean
    // plus what its rounding left, so that means a billion off keep their digits.
    let offset = runs.first().map_or(0.0, |run| run.mean);
    let exact_means: Vec<Option<f64>> = runs
        .iter()
        .map(|run| {
            let values: Vec<f64> = input.responses.iter().filter_map(|column| column[run.row]).collect();
            Some((run.mean - offset) + mean_remainder(&values))
        })
        .collect();
    let sds: Vec<Option<f64>> = runs.iter().map(|run| run.sd).collect();
    let sn_table = table("sn", &sn, &all_levels, &counts);
    // The best level of each factor: its highest average ratio (the first of equals).
    let best: Option<Vec<usize>> = sn_table.as_ref().map(|table| {
        table
            .levels
            .iter()
            .map(|means| {
                let mut best = 0;
                let mut top = f64::NEG_INFINITY;
                for (level, value) in means.iter().enumerate() {
                    if let Some(value) = *value
                        && value > top
                    {
                        top = value;
                        best = level;
                    }
                }
                best
            })
            .collect()
    });
    for (kind, values, fitted) in [("sn", &sn, true), ("mean", &means, true), ("sd", &sds, false)] {
        let Some(mut characteristic) = (if kind == "sn" { sn_table.clone() } else { table(kind, values, &all_levels, &counts) }) else {
            continue;
        };
        let rows: Vec<usize> = (0..values.len()).filter(|&i| values[i].is_some()).collect();
        let (fitted_values, offset) = if kind == "mean" { (&exact_means, offset) } else { (values, 0.0) };
        let y: Vec<f64> = rows.iter().filter_map(|&i| fitted_values[i]).collect();
        let levels_of: Vec<Vec<usize>> = all_levels.iter().map(|of| rows.iter().map(|&i| of[i]).collect()).collect();
        let (model, prediction) = model(&y, offset, &levels_of, &counts, best.as_deref());
        characteristic.prediction = prediction;
        if fitted {
            characteristic.model = Some(model);
        }
        characteristics.push(characteristic);
    }
    Ok(TaguchiOutput { n: runs.len(), missing, responses: r, signal: input.signal, alpha: input.alpha, runs, characteristics, best })
}
