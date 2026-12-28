//! Stat › Reliability/Survival › Cox regression (P11): how much each predictor multiplies a unit's
//! risk of failing, with no assumption about the shape of the life distribution, from times of
//! failure and of units still running, on continuous and categorical predictors with their products
//! and squares, as Fit regression model builds them.
//!
//! - The coefficients maximize Cox's partial likelihood (`statlab-core`'s `cox.rs`), tied failures
//!   by Efron's, Breslow's or the exact method; each stratum has a baseline hazard of its own, and
//!   rows may come under observation at a start time (the counting process form).
//! - Each coefficient's Wald test, and each term's and the model's Wald, likelihood-ratio and score
//!   tests; with clusters, Lin and Wei's (1989) robust standard errors with the Wald tests and the
//!   model's robust score test on them, the likelihood ratio left out since it takes the rows as
//!   independent.
//! - Relative risks for predictors in no other term, Nagelkerke's generalized R², Harrell's
//!   concordance, and AIC, AICc and BIC with the number of events as the sample size.
//! - Grambsch and Therneau's (1994) test of proportional hazards, as the score test of a slope of
//!   each coefficient in g(t), each event time with its own information.
//! - The cumulative hazard and survival at the reference setting (the continuous predictors at
//!   their means, the categorical ones at their first level) in each stratum, by the estimator that
//!   goes with the ties, with limits on ln(−ln S), and the relative risk of new settings against it.
//! - Martingale, deviance, Cox-Snell and scaled Schoenfeld residuals.
//!
//! Held to the data sets Therneau works by hand in "Software validation" (2022), the Learn
//! article's pumps, and mpmath at 40 digits from the definitions
//! (`scripts/references/coxRegression.py`).

use serde::{Deserialize, Serialize};
use statlab_core::cox::{Cox, CoxError, CoxFit, Rows, Ties, inverse_form, quadratic};
use statlab_core::double_double::{Dd, sum};
use statlab_core::pymath::{ldexp, normal_inv_cdf};
use statlab_core::scipy::ndtr;

use crate::EngineError;
use crate::basic_tests::chi2_ge;
use crate::fit_regression::{Categorical, Column, Equation, FitRegressionInput, Predict, Prepared, Reach, check};

/// The most points of a curve or a residual plot kept.
const MOST_POINTS: usize = 400;

/// The most event times a stratum's survival table lists by itself.
const MOST_LISTED: usize = 20;

/// The most times the survival is asked at.
pub const MOST_TIMES: usize = 50;

/// The most levels and strata that get a survival curve each.
const MOST_CURVES: usize = 8;

/// The most coefficients that get a plot of their scaled Schoenfeld residuals.
const MOST_PLOTTED: usize = 8;

/// A variance this small against the information it is what is left of is rounding.
const NOTHING_LEFT: f64 = 1e-18;

const NO_EVENTS: &str = "No unit failed, so there is nothing to compare: the analysis needs at least one failure.";
const NOTHING_TO_COMPARE: &str =
    "None of the terms can be estimated: no predictor varies among the units at risk together when one of them failed.";
const SEPARATED: &str = "The predictors put every failure at the highest risk of the units at risk with it, so a coefficient runs off to infinity and the model cannot be fitted. Leave out or simplify the predictor that does it, join levels in which no unit failed, or collect more failures.";
const TOO_MANY_TIES: &str = "The exact method would take too long on this many failures at the same times: choose Efron's method.";
const NOT_CONVERGED: &str = "The fit did not settle on a solution. Try fewer terms, or predictors less alike.";

fn default_level() -> f64 {
    0.95
}

fn default_ties() -> String {
    "efron".to_owned()
}

fn default_transform() -> String {
    "km".to_owned()
}

/// A Cox regression: each row's time, whether it failed then (1) or was still running (0), the
/// time it came under observation, its stratum and its cluster, the predictors and terms as Fit
/// regression model takes them, how ties are handled ("efron", "breslow" or "exact"), the level of
/// the intervals, each continuous predictor's step for its relative risk, the time scale of the
/// proportional hazards test ("km", "identity", "log" or "rank"), the times to give the survival
/// at, and new settings.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct CoxInput {
    pub time: Vec<f64>,
    pub event: Vec<u8>,
    #[serde(default)]
    pub start: Option<Vec<f64>>,
    #[serde(default)]
    pub strata: Option<Categorical>,
    #[serde(default)]
    pub clusters: Option<Vec<usize>>,
    #[serde(default)]
    pub continuous: Vec<Vec<f64>>,
    #[serde(default)]
    pub categorical: Vec<Categorical>,
    pub terms: Vec<Vec<usize>>,
    #[serde(default = "default_ties")]
    pub ties: String,
    #[serde(default)]
    pub rows: Vec<usize>,
    #[serde(default = "default_level")]
    pub level: f64,
    #[serde(default)]
    pub units: Vec<f64>,
    #[serde(default = "default_transform")]
    pub transform: String,
    #[serde(default)]
    pub times: Vec<f64>,
    #[serde(default)]
    pub predict: Option<Predict>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoxCoefficient {
    pub term: Option<usize>,
    pub levels: Vec<usize>,
    pub coef: Option<f64>,
    pub se: Option<f64>,
    pub z: Option<f64>,
    pub p: Option<f64>,
    pub aliased: bool,
}

/// A relative risk: for a step (`unit`) of a continuous predictor, or for level A against level B
/// of a categorical one (the predictor counted after the continuous ones).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelativeRisk {
    pub predictor: usize,
    pub unit: Option<f64>,
    pub level_a: Option<usize>,
    pub level_b: Option<usize>,
    pub ratio: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

/// A chi-square on its degrees of freedom.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChiSquare {
    pub df: usize,
    pub chi: Option<f64>,
    pub p: Option<f64>,
}

/// A term's, or the model's, three tests.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoxTests {
    pub wald: ChiSquare,
    pub lr: ChiSquare,
    pub score: ChiSquare,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StratumCount {
    pub n: usize,
    pub events: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Concordance {
    pub value: Option<f64>,
    pub concordant: f64,
    pub discordant: f64,
    pub tied: f64,
}

/// The test of proportional hazards: each kept coefficient's and all together.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Proportional {
    pub transform: String,
    /// One for each coefficient, in order (none for an aliased one).
    pub each: Vec<Option<ChiSquare>>,
    pub global: ChiSquare,
}

/// The survival at the reference setting at a time of a stratum.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SurvivalLine {
    pub stratum: Option<usize>,
    pub time: f64,
    pub at_risk: usize,
    pub hazard: Option<f64>,
    pub survival: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

/// A survival curve to draw, a step down at each time: of a stratum, or of a level of the first
/// categorical predictor (or the whole), the other predictors at the reference setting.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Curve {
    pub stratum: Option<usize>,
    pub level: Option<usize>,
    /// When half the units have failed, if the curve comes down that far.
    pub median: Option<f64>,
    pub times: Vec<f64>,
    pub survival: Vec<f64>,
    pub end: f64,
}

/// A new setting's relative risk against the reference setting, and, without strata, when half such
/// units would have failed and the survival at each time asked.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSetting {
    pub row: usize,
    pub ratio: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub median: Option<f64>,
    pub survival: Vec<Option<f64>>,
    pub beyond: bool,
}

/// A row whose failure came much sooner, or whose life was much longer, than the model expects.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoxUnusual {
    pub row: usize,
    pub time: f64,
    pub event: bool,
    /// Its relative risk against the reference setting.
    pub ratio: Option<f64>,
    pub expected: Option<f64>,
    pub martingale: Option<f64>,
    pub deviance: Option<f64>,
}

/// The scaled Schoenfeld residuals of a coefficient, against g(t) at each failure.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SchoenfeldPlot {
    /// The coefficient's place.
    pub coefficient: usize,
    pub g: Vec<f64>,
    pub values: Vec<f64>,
}

/// The Nelson-Aalen cumulative hazard of the Cox-Snell residuals.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoxSnell {
    pub residuals: Vec<f64>,
    pub hazard: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoxOutput {
    pub n: usize,
    pub events: usize,
    pub rank: usize,
    pub ties: String,
    /// How many failures share their time with another of their stratum.
    pub tied: usize,
    pub strata: Vec<StratumCount>,
    pub clusters: Option<usize>,
    pub coefficients: Vec<CoxCoefficient>,
    pub ratios: Vec<RelativeRisk>,
    pub log_likelihood: Option<f64>,
    pub null_log_likelihood: Option<f64>,
    pub r_squared: Option<f64>,
    pub aic: Option<f64>,
    pub aicc: Option<f64>,
    pub bic: Option<f64>,
    pub concordance: Concordance,
    pub regression: CoxTests,
    pub terms: Vec<CoxTests>,
    pub proportional: Proportional,
    pub equations: Vec<Equation>,
    /// The continuous predictors' means over the rows, their reference setting.
    pub reference: Vec<f64>,
    pub survival: Vec<SurvivalLine>,
    pub curves: Vec<Curve>,
    /// Row by row: x'b less the reference setting's, the martingale and the deviance residuals.
    pub predictors: Vec<Option<f64>>,
    pub martingale: Vec<Option<f64>>,
    pub deviance: Vec<Option<f64>>,
    pub cox_snell: CoxSnell,
    pub schoenfeld: Vec<SchoenfeldPlot>,
    pub unusual: Vec<CoxUnusual>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub predictions: Option<Vec<NewSetting>>,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

fn chi_square(df: usize, chi: Option<f64>) -> ChiSquare {
    let chi = chi.and_then(finite).map(|v| v.max(0.0)).filter(|_| df > 0);
    ChiSquare { df, chi, p: chi.map(|v| chi2_ge(v, df as f64)) }
}

fn refusal(e: CoxError) -> EngineError {
    EngineError::new(match e {
        CoxError::NoEvents => NO_EVENTS,
        CoxError::NothingToCompare => NOTHING_TO_COMPARE,
        CoxError::Separated => SEPARATED,
        CoxError::TooManyTies => TOO_MANY_TIES,
        CoxError::NotConverged => NOT_CONVERGED,
    })
}

fn check_rows(input: &CoxInput) -> Result<(), EngineError> {
    let n = input.time.len();
    if n == 0 {
        return Err(EngineError::new("There are no rows to fit."));
    }
    if input.event.len() != n
        || input.start.as_ref().is_some_and(|s| s.len() != n)
        || input.strata.as_ref().is_some_and(|s| s.codes.len() != n)
        || input.clusters.as_ref().is_some_and(|s| s.len() != n)
    {
        return Err(EngineError::new("The times and the other columns must have the same number of values."));
    }
    if input.time.iter().chain(input.start.iter().flatten()).any(|t| !(t.is_finite() && *t >= 0.0)) {
        return Err(EngineError::new("The times must be numbers of at least 0."));
    }
    if input.event.iter().any(|&e| e > 1) {
        return Err(EngineError::new("Each row either failed (1) or was still running (0)."));
    }
    if input.start.as_ref().is_some_and(|s| s.iter().zip(&input.time).any(|(a, b)| a >= b)) {
        return Err(EngineError::new("Each start time must come before the time of the same row."));
    }
    if input.strata.as_ref().is_some_and(|s| s.levels.is_empty() || s.codes.iter().any(|&c| c >= s.levels.len())) {
        return Err(EngineError::new("A row's stratum is not one of the strata."));
    }
    if input.clusters.as_ref().is_some_and(|c| c.iter().any(|&c| c >= n)) {
        return Err(EngineError::new("A row's cluster is not one of the clusters."));
    }
    if !(input.level > 0.0 && input.level < 1.0) {
        return Err(EngineError::new("The confidence level must be above 0 and below 1."));
    }
    let c = input.continuous.len();
    if !input.units.is_empty() && (input.units.len() != c || input.units.iter().any(|u| !(u.is_finite() && *u != 0.0))) {
        return Err(EngineError::new("Each continuous predictor's step for its ratio must be a number other than 0."));
    }
    if input.times.len() > MOST_TIMES || input.times.iter().any(|t| !(t.is_finite() && *t >= 0.0)) {
        return Err(EngineError::new(format!("The times to give the survival at must be up to {MOST_TIMES} numbers of at least 0.")));
    }
    if input.predict.as_ref().is_some_and(|p| p.exposure.is_some()) {
        return Err(EngineError::new("Cox regression takes no exposure."));
    }
    Ok(())
}

/// g at each event time, less their mean over the failures.
fn time_scale(input: &CoxInput, times: &[statlab_core::cox::EventTime]) -> Option<(Vec<Dd>, Vec<f64>)> {
    let n = input.time.len();
    let mut distinct: Vec<f64> = times.iter().map(|t| t.time).collect();
    distinct.sort_by(f64::total_cmp);
    distinct.dedup();
    let place = |t: f64| distinct.partition_point(|&v| v < t);
    let mut events = vec![0usize; distinct.len()];
    for t in times {
        events[place(t.time)] += t.events;
    }
    let scale: Vec<Dd> = match input.transform.as_str() {
        "identity" => distinct.iter().map(|&t| Dd::new(t)).collect(),
        "log" => {
            if distinct[0] <= 0.0 {
                return None;
            }
            // ln t against the first time's, which only shifts g.
            distinct
                .iter()
                .map(|&t| {
                    let gap = (t - distinct[0]) / distinct[0];
                    Dd::new(if gap < 0.5 { gap.ln_1p() } else { (t / distinct[0]).ln() })
                })
                .collect()
        }
        "rank" => {
            let mut before = 0usize;
            events
                .iter()
                .map(|&d| {
                    let rank = before as f64 + 0.5 * (d as f64 + 1.0);
                    before += d;
                    Dd::new(rank)
                })
                .collect()
        }
        _ => {
            let mut stops = input.time.clone();
            stops.sort_by(f64::total_cmp);
            let mut starts = input.start.clone().unwrap_or_default();
            starts.sort_by(f64::total_cmp);
            let mut survival = Dd::ONE;
            distinct
                .iter()
                .zip(&events)
                .map(|(&t, &d)| {
                    let left = n - stops.partition_point(|&v| v < t);
                    let waiting = starts.len() - starts.partition_point(|&v| v < t);
                    let at_risk = left - waiting;
                    let g = Dd::ONE - survival;
                    survival = survival * Dd::new((at_risk - d) as f64) / Dd::new(at_risk as f64);
                    g
                })
                .collect()
        }
    };
    let total: usize = events.iter().sum();
    let mean = sum(scale.iter().zip(&events).map(|(&g, &d)| g.mul_f64(d as f64))) / Dd::new(total as f64);
    // In units of a power of two, so that times near 1e±200 keep their squares.
    let most = scale.iter().map(|&g| (g - mean).abs().hi).fold(0.0, f64::max);
    let shift = if most > 0.0 { -(most.log2().floor() as i32) } else { 0 };
    let shown: Vec<f64> = match input.transform.as_str() {
        "log" => distinct.iter().map(|t| t.ln()).collect(),
        _ => scale.iter().map(|g| g.to_f64()).collect(),
    };
    Some((times.iter().map(|t| (scale[place(t.time)] - mean).scale(shift)).collect(), times.iter().map(|t| shown[place(t.time)]).collect()))
}

/// Harrell's concordance: in each stratum, every pair at risk together of which one failed first.
fn concordance(input: &CoxInput, eta: &[f64], stratum: &[usize]) -> Concordance {
    let n = input.time.len();
    let mut order = eta.to_vec();
    order.sort_by(f64::total_cmp);
    order.dedup();
    let rank: Vec<usize> = eta.iter().map(|&e| order.partition_point(|&v| v < e)).collect();
    let mut by_stop: Vec<usize> = (0..n).collect();
    by_stop.sort_by(|&a, &b| stratum[a].cmp(&stratum[b]).then(input.time[b].total_cmp(&input.time[a])));
    let mut by_start = by_stop.clone();
    if let Some(start) = &input.start {
        by_start.sort_by(|&a, &b| stratum[a].cmp(&stratum[b]).then(start[b].total_cmp(&start[a])));
    }
    let mut tree = vec![0i64; order.len() + 1];
    let add = |tree: &mut Vec<i64>, at: usize, by: i64| {
        let mut k = at + 1;
        while k < tree.len() {
            tree[k] += by;
            k += k & k.wrapping_neg();
        }
    };
    let below = |tree: &[i64], at: usize| {
        let (mut k, mut total) = (at, 0i64);
        while k > 0 {
            total += tree[k];
            k -= k & k.wrapping_neg();
        }
        total
    };
    let (mut good, mut bad, mut tied) = (0u64, 0u64, 0u64);
    let mut from = 0;
    while from < n {
        let s = stratum[by_stop[from]];
        let to = from + by_stop[from..].iter().take_while(|&&i| stratum[i] == s).count();
        let mut inside: Vec<usize> = Vec::new();
        let mut present = 0i64;
        let mut entering = from;
        let mut i = from;
        while i < to {
            let t = input.time[by_stop[i]];
            let end = i + by_stop[i..to].iter().take_while(|&&r| input.time[r] == t).count();
            for &r in by_stop[i..end].iter().filter(|&&r| input.event[r] == 0) {
                add(&mut tree, rank[r], 1);
                inside.push(r);
                present += 1;
            }
            if let Some(start) = &input.start {
                while entering < to && start[by_start[entering]] >= t {
                    // It leaves the rows at risk below its start, and has stopped after it.
                    add(&mut tree, rank[by_start[entering]], -1);
                    present -= 1;
                    entering += 1;
                }
            }
            for &r in by_stop[i..end].iter().filter(|&&r| input.event[r] == 1) {
                let lower = below(&tree, rank[r]);
                let same = below(&tree, rank[r] + 1) - lower;
                good += lower as u64;
                tied += same as u64;
                bad += (present - lower - same) as u64;
            }
            for &r in by_stop[i..end].iter().filter(|&&r| input.event[r] == 1) {
                add(&mut tree, rank[r], 1);
                inside.push(r);
                present += 1;
            }
            i = end;
        }
        // Clears the tree for the next stratum.
        let gone = if input.start.is_some() { entering - from } else { 0 };
        for &r in &by_start[from..from + gone] {
            add(&mut tree, rank[r], 1);
        }
        for r in inside {
            add(&mut tree, rank[r], -1);
        }
        from = to;
    }
    let (good, bad, tied) = (good as f64, bad as f64, tied as f64);
    let all = good + bad + tied;
    Concordance { value: (all > 0.0).then(|| (good + 0.5 * tied) / all), concordant: good, discordant: bad, tied }
}

/// Up to MOST_POINTS of `count` places, evenly spread, the first and the last among them.
fn spread_out(count: usize, most: usize) -> Vec<usize> {
    if count <= most {
        return (0..count).collect();
    }
    let mut out: Vec<usize> = (0..most).map(|k| (k as f64 * (count - 1) as f64 / (most - 1) as f64).round() as usize).collect();
    out.dedup();
    out
}

/// Stat › Reliability/Survival › Cox regression.
pub fn cox_regression(input: &CoxInput) -> Result<CoxOutput, EngineError> {
    check_rows(input)?;
    let ties = match input.ties.as_str() {
        "efron" => Ties::Efron,
        "breslow" => Ties::Breslow,
        "exact" => Ties::Exact,
        _ => return Err(EngineError::new("Tied failures are handled by efron, breslow or exact.")),
    };
    if !matches!(input.transform.as_str(), "km" | "identity" | "log" | "rank") {
        return Err(EngineError::new("The time scale of the test must be km, identity, log or rank."));
    }
    let n = input.time.len();
    let c = input.continuous.len();
    let k_cats = input.categorical.len();
    let rows_input = FitRegressionInput {
        y: input.time.clone(),
        continuous: input.continuous.clone(),
        categorical: input.categorical.clone(),
        terms: input.terms.clone(),
        weights: None,
        rows: input.rows.clone(),
        selection: None,
        predict: input.predict.clone(),
        level: input.level,
        effects: false,
        means: false,
        comparisons: false,
    };
    check(&rows_input)?;
    let model: Vec<usize> = (0..input.terms.len()).collect();
    let prepared = Prepared::new(&rows_input);
    let (columns, values) = prepared.design(&model)?;
    // The design's constant column says nothing here: each stratum's hazard is its own.
    let event: Vec<bool> = input.event.iter().map(|&e| e == 1).collect();
    let stratum: Vec<usize> = input.strata.as_ref().map_or_else(|| vec![0; n], |s| s.codes.clone());
    let rows = Rows { start: input.start.as_deref(), stop: &input.time, event: &event, stratum: &stratum };
    let cox = Cox::new(&rows, &values[1..], ties).map_err(refusal)?;
    let fit = cox.fit().map_err(refusal)?;
    let p = fit.beta.len();
    let kept = cox.kept();
    let place = |j: usize| j.checked_sub(1).and_then(|j| kept.iter().position(|&a| a == j));
    let term_of = |a: usize| columns[kept[a] + 1].term;
    let shift_of = |a: usize| cox.shift(a) + columns[kept[a] + 1].continuous.iter().map(|&f| prepared.shifts[f]).sum::<i32>();
    let parts = cox.row_parts(&fit.beta);

    // The covariance of the coefficients: the information's inverse, or the clusters' sandwich.
    let mut covariance = fit.inverse.clone();
    let mut robust_score = None;
    let cluster_count = input.clusters.as_ref().map(|clusters| {
        let count = clusters.iter().max().map_or(0, |m| m + 1);
        let mut present = vec![false; count];
        clusters.iter().for_each(|&g| present[g] = true);
        let middle = |score: &[Vec<Dd>]| {
            let mut sums = vec![vec![Dd::ZERO; p]; count];
            for (row, &g) in score.iter().zip(clusters) {
                for (into, &v) in sums[g].iter_mut().zip(row) {
                    *into = *into + v;
                }
            }
            (0..p).map(|a| (0..p).map(|b| sums.iter().fold(Dd::ZERO, |acc, u| acc + u[a] * u[b])).collect::<Vec<Dd>>()).collect::<Vec<_>>()
        };
        let bread = &fit.inverse;
        let meat = middle(&parts.score);
        let half: Vec<Vec<Dd>> =
            (0..p).map(|a| (0..p).map(|b| (0..p).fold(Dd::ZERO, |acc, k| acc + bread[a][k] * meat[k][b])).collect()).collect();
        covariance = (0..p).map(|a| (0..p).map(|b| (0..p).fold(Dd::ZERO, |acc, k| acc + half[a][k] * bread[k][b])).collect()).collect();
        let zero = vec![Dd::ZERO; p];
        robust_score = well_conditioned(&middle(&cox.row_parts(&zero).score), &fit.at_zero.score);
        present.iter().filter(|&&p| p).count()
    });
    let robust = cluster_count.is_some();

    // The coefficients in the predictors' own units.
    let coefficients: Vec<CoxCoefficient> = columns[1..]
        .iter()
        .enumerate()
        .map(|(j, column)| {
            let Some(a) = place(j + 1) else {
                return CoxCoefficient {
                    term: column.term,
                    levels: column.levels.clone(),
                    coef: None,
                    se: None,
                    z: None,
                    p: None,
                    aliased: true,
                };
            };
            let se = covariance[a][a].sqrt().to_f64();
            let z = finite(fit.beta[a].to_f64() / se);
            CoxCoefficient {
                term: column.term,
                levels: column.levels.clone(),
                coef: finite(ldexp(fit.beta[a].to_f64(), shift_of(a))),
                se: finite(ldexp(se, shift_of(a))).filter(|v| *v > 0.0),
                z,
                p: z.map(|z| 2.0 * ndtr(-z.abs())),
                aliased: false,
            }
        })
        .collect();

    // The tests.
    let log_l = fit.at_maximum.log_likelihood;
    let ratio_of = |less: Dd| finite(2.0 * (log_l - less).to_f64()).map(|v| v.max(0.0));
    let wald_of = |own: &[usize]| {
        let block: Vec<Vec<Dd>> = own.iter().map(|&a| own.iter().map(|&b| covariance[a][b]).collect()).collect();
        let b: Vec<Dd> = own.iter().map(|&a| fit.beta[a]).collect();
        well_conditioned(&block, &b)
    };
    let everything: Vec<usize> = (0..p).collect();
    let regression = CoxTests {
        wald: chi_square(p, wald_of(&everything)),
        lr: chi_square(p, if robust { None } else { ratio_of(fit.at_zero.log_likelihood) }),
        score: chi_square(p, if robust { robust_score } else { inverse_form(&fit.at_zero.information, &fit.at_zero.score) }),
    };
    let mut terms = Vec::new();
    for &t in &model {
        let own: Vec<usize> = (0..p).filter(|&a| term_of(a) == Some(t)).collect();
        let rest: Vec<usize> = (0..p).filter(|&a| term_of(a) != Some(t)).collect();
        let (mut lr, mut score) = (None, None);
        if !own.is_empty() && !robust {
            // Without the term: what ln L loses, and the pull on its coefficients held at 0.
            if let Ok(less) = cox.only(&rest).fit() {
                lr = ratio_of(less.at_maximum.log_likelihood);
                let mut b = vec![Dd::ZERO; p];
                for (&a, &v) in rest.iter().zip(&less.beta) {
                    b[a] = v;
                }
                let there = cox.moments(&b);
                score = inverse_form(&there.information, &there.score);
            }
        }
        terms.push(CoxTests {
            wald: chi_square(own.len(), wald_of(&own)),
            lr: chi_square(own.len(), lr),
            score: chi_square(own.len(), score),
        });
    }
    let events = event.iter().filter(|&&e| e).count();
    let (ln_l, ln_0) = (log_l.to_f64(), fit.at_zero.log_likelihood.to_f64());
    let (pf, df) = (p as f64, events as f64);
    let aic = -2.0 * ln_l + 2.0 * pf;
    let aicc = (events > p + 1).then(|| aic + 2.0 * pf * (pf + 1.0) / (df - pf - 1.0)).and_then(finite);
    let bic = -2.0 * ln_l + pf * df.ln();
    let lr = 2.0 * (log_l - fit.at_zero.log_likelihood).to_f64();
    let r_squared = finite((-lr / n as f64).exp_m1() / (2.0 * ln_0 / n as f64).exp_m1());

    // The reference setting: the continuous predictors at their means, the others at their first level.
    let means: Vec<Dd> = input.continuous.iter().map(|column| mean(column)).collect();
    let setting = |level: Option<usize>| -> Vec<Dd> {
        let row: Vec<Dd> = columns[1..]
            .iter()
            .map(|column| {
                // Only the first categorical predictor leaves its first level, and only for its curves.
                let there = column.categorical.iter().zip(&column.levels).all(|(&cat, &l)| cat == 0 && level == Some(l));
                if !there {
                    return Dd::ZERO;
                }
                column.continuous.iter().fold(Dd::ONE, |acc, &f| acc * means[f].scale(prepared.shifts[f]))
            })
            .collect();
        cox.setting(&row)
    };
    let reference = setting(None);
    let base = cox.baseline(&fit.beta, &covariance, &reference);
    let z = normal_inv_cdf(0.5 + 0.5 * input.level);
    let line = |stratum: usize, time: f64, at_risk: usize, step: Option<&statlab_core::cox::BaselineStep>| {
        let (hazard, half) = step.map_or((0.0, 0.0), |s| (s.hazard, z * s.log_variance.max(0.0).sqrt()));
        SurvivalLine {
            stratum: input.strata.is_some().then_some(stratum),
            time,
            at_risk,
            hazard: finite(hazard),
            survival: finite((-hazard).exp()),
            lower: finite((-hazard * half.exp()).exp()),
            upper: finite((-hazard * (-half).exp()).exp()),
        }
    };
    let stratum_levels = input.strata.as_ref().map_or(1, |s| s.levels.len());
    let mut strata = vec![StratumCount { n: 0, events: 0 }; stratum_levels];
    let mut ends = vec![0.0f64; stratum_levels];
    for i in 0..n {
        strata[stratum[i]].n += 1;
        strata[stratum[i]].events += usize::from(event[i]);
        ends[stratum[i]] = ends[stratum[i]].max(input.time[i]);
    }
    let at_risk_at = |s: usize, t: f64| {
        (0..n).filter(|&i| stratum[i] == s && input.time[i] >= t && input.start.as_ref().is_none_or(|a| a[i] < t)).count()
    };
    let steps_of = |s: usize| base.iter().filter(move |step| step.at.stratum == s).collect::<Vec<_>>();
    let mut survival = Vec::new();
    for s in (0..stratum_levels).filter(|&s| strata[s].events > 0) {
        let steps = steps_of(s);
        if input.times.is_empty() {
            survival.extend(
                spread_out(steps.len(), MOST_LISTED).into_iter().map(|k| line(s, steps[k].at.time, steps[k].at.at_risk, Some(steps[k]))),
            );
        } else {
            for &t in input.times.iter().filter(|&&t| t <= ends[s]) {
                let k = steps.partition_point(|step| step.at.time <= t);
                survival.push(line(s, t, at_risk_at(s, t), k.checked_sub(1).map(|k| steps[k])));
            }
        }
    }
    let median = |hazards: &[(f64, f64)]| hazards.iter().find(|(_, h)| *h >= std::f64::consts::LN_2).map(|&(t, _)| t);
    let curve = |s: usize, level: Option<usize>, times: f64| {
        let hazards: Vec<(f64, f64)> = steps_of(s).iter().map(|step| (step.at.time, step.hazard * times)).collect();
        let drawn = spread_out(hazards.len(), MOST_POINTS);
        Curve {
            stratum: input.strata.is_some().then_some(s),
            level,
            median: median(&hazards),
            times: drawn.iter().map(|&k| hazards[k].0).collect(),
            survival: drawn.iter().map(|&k| (-hazards[k].1).exp()).collect(),
            end: ends[s],
        }
    };
    let against = |x: &[Dd]| {
        let gap: Vec<Dd> = x.iter().zip(&reference).map(|(&a, &r)| a - r).collect();
        let eta = cox.predictor(&gap, &fit.beta).to_f64();
        (eta, quadratic(&covariance, &gap).to_f64().max(0.0).sqrt())
    };
    let first_levels = input.categorical.first().map_or(0, |cat| cat.levels.len());
    let in_model = |f: usize| input.terms.iter().any(|t| t.contains(&f));
    let curves: Vec<Curve> = if input.strata.is_some() {
        (0..stratum_levels).filter(|&s| strata[s].events > 0).take(MOST_CURVES).map(|s| curve(s, None, 1.0)).collect()
    } else if first_levels > 0 && in_model(c) {
        (0..first_levels).take(MOST_CURVES).map(|l| curve(0, Some(l), against(&setting(Some(l))).0.exp())).collect()
    } else {
        vec![curve(0, None, 1.0)]
    };

    // The residuals.
    let reference_eta = cox.predictor(&reference, &fit.beta);
    let etas: Vec<f64> = cox.predictors(&fit.beta).iter().map(|&e| (e - reference_eta).to_f64()).collect();
    let martingale: Vec<f64> = (0..n).map(|i| f64::from(u8::from(event[i])) - parts.expected[i]).collect();
    let deviance: Vec<f64> = (0..n).map(|i| deviance_residual(event[i], parts.expected[i])).collect();
    let row_of = |i: usize| input.rows.get(i).copied().unwrap_or(i + 1);
    let unusual = (0..n)
        .filter(|&i| deviance[i].abs() > 2.0)
        .map(|i| CoxUnusual {
            row: row_of(i),
            time: input.time[i],
            event: event[i],
            ratio: finite(etas[i].exp()),
            expected: finite(parts.expected[i]),
            martingale: finite(martingale[i]),
            deviance: finite(deviance[i]),
        })
        .collect();

    // The test of proportional hazards, and the residuals it rests on.
    let times = cox.event_times();
    let scale = time_scale(input, &times);
    let (proportional, schoenfeld) = proportional_hazards(input, &cox, &fit, scale.as_ref(), &columns, &shift_of);

    // The relative risks.
    let mut ratios = Vec::new();
    let interval = |est: f64, se: f64| (finite(est.exp()), finite((est - z * se).exp()), finite((est + z * se).exp()));
    for f in 0..c + k_cats {
        let holding: Vec<usize> = model.iter().copied().filter(|&t| input.terms[t].contains(&f)).collect();
        if holding.len() != 1 || input.terms[holding[0]].len() != 1 {
            continue;
        }
        let own: Vec<usize> = (1..columns.len()).filter(|&j| columns[j].term == Some(holding[0])).collect();
        if f < c {
            let Some(a) = place(own[0]) else { continue };
            let u = input.units.get(f).copied().unwrap_or(1.0);
            let est = ldexp(fit.beta[a].to_f64(), shift_of(a)) * u;
            let (ratio, lower, upper) = interval(est, ldexp(covariance[a][a].sqrt().to_f64(), shift_of(a)) * u.abs());
            ratios.push(RelativeRisk { predictor: f, unit: Some(u), level_a: None, level_b: None, ratio, lower, upper });
        } else {
            let column_of = |level: usize| own.iter().copied().find(|&j| columns[j].levels == [level]);
            for la in 1..input.categorical[f - c].levels.len() {
                for lb in 0..la {
                    let Some(a) = column_of(la).and_then(place) else { continue };
                    let b = if lb == 0 { None } else { column_of(lb).and_then(place) };
                    if lb > 0 && b.is_none() {
                        continue;
                    }
                    // An indicator's units in the fit are a power of two too.
                    let mut gap = vec![Dd::ZERO; p];
                    gap[a] = Dd::ONE.scale(cox.shift(a));
                    if let Some(b) = b {
                        gap[b] = -Dd::ONE.scale(cox.shift(b));
                    }
                    let est = cox.predictor(&gap, &fit.beta).to_f64();
                    let (ratio, lower, upper) = interval(est, quadratic(&covariance, &gap).to_f64().max(0.0).sqrt());
                    ratios.push(RelativeRisk { predictor: f, unit: None, level_a: Some(la), level_b: Some(lb), ratio, lower, upper });
                }
            }
        }
    }

    // The equations of ln(relative risk).
    let mut predictors_used: Vec<usize> = input.terms.iter().flatten().copied().collect();
    predictors_used.sort_unstable();
    predictors_used.dedup();
    let raw: Vec<Option<f64>> = (0..columns.len()).map(|j| place(j).map(|a| ldexp(fit.beta[a].to_f64(), shift_of(a)))).collect();
    let equations = prepared.equations(&predictors_used, &columns, &raw);

    // The new settings.
    let predictions = input.predict.as_ref().map(|predict| {
        let reach = Reach::new(&values, None);
        let steps = if input.strata.is_none() { steps_of(0) } else { Vec::new() };
        (0..predict.len())
            .map(|i| {
                let row = predict.row(i, &columns, &prepared.shifts, None);
                let (eta, se) = against(&cox.setting(&row[1..]));
                let (ratio, lower, upper) = interval(eta, se);
                let hazards: Vec<(f64, f64)> = steps.iter().map(|step| (step.at.time, step.hazard * eta.exp())).collect();
                NewSetting {
                    row: predict.place(i),
                    ratio,
                    lower,
                    upper,
                    median: median(&hazards),
                    survival: if steps.is_empty() {
                        Vec::new()
                    } else {
                        input
                            .times
                            .iter()
                            .map(|&t| {
                                let k = hazards.partition_point(|&(at, _)| at <= t);
                                (t <= ends[0]).then(|| if k == 0 { 1.0 } else { (-hazards[k - 1].1).exp() }).and_then(finite)
                            })
                            .collect()
                    },
                    beyond: reach.beyond(&row),
                }
            })
            .collect()
    });

    let concordance = concordance(input, &etas, &stratum);
    let options = |v: &[f64]| v.iter().map(|&v| finite(v)).collect::<Vec<_>>();
    Ok(CoxOutput {
        n,
        events,
        rank: p,
        ties: input.ties.clone(),
        tied: times.iter().filter(|t| t.events > 1).map(|t| t.events).sum(),
        strata,
        clusters: cluster_count,
        coefficients,
        ratios,
        log_likelihood: finite(ln_l),
        null_log_likelihood: finite(ln_0),
        r_squared,
        aic: finite(aic),
        aicc,
        bic: finite(bic),
        concordance,
        regression,
        terms,
        proportional,
        equations,
        reference: means.iter().map(|m| m.to_f64()).collect(),
        survival,
        curves,
        predictors: options(&etas),
        cox_snell: cox_snell(&event, &parts.entry, &parts.expected),
        martingale: options(&martingale),
        deviance: options(&deviance),
        schoenfeld,
        unusual,
        predictions,
    })
}

/// The mean of a column to double-double, in two passes, so that values far from 0 keep theirs.
fn mean(column: &[f64]) -> Dd {
    let n = Dd::new(column.len() as f64);
    let first = Dd::new(column[0]);
    first + sum(column.iter().map(|&v| Dd::new(v) - first)) / n
}

/// v'a⁻¹v, or none when a is singular to rounding.
fn well_conditioned(a: &[Vec<Dd>], v: &[Dd]) -> Option<f64> {
    // On the correlation scale, each pivot is what the variables before it leave of a variable.
    let root: Vec<Dd> = (0..a.len()).map(|i| a[i][i].sqrt()).collect();
    if a.is_empty() || root.iter().any(|r| !(r.hi > 0.0 && r.is_finite())) {
        return None;
    }
    let scaled: Vec<Vec<Dd>> =
        a.iter().enumerate().map(|(i, row)| row.iter().enumerate().map(|(j, &v)| v / (root[i] * root[j])).collect()).collect();
    let lower = statlab_core::cox::cholesky(&scaled)?;
    if (0..a.len()).any(|i| lower[i][i].hi * lower[i][i].hi <= NOTHING_LEFT) {
        return None;
    }
    let v: Vec<Dd> = v.iter().zip(&root).map(|(&v, &r)| v / r).collect();
    let x = statlab_core::cox::solve(&lower, &v);
    finite(v.iter().zip(&x).fold(Dd::ZERO, |acc, (&v, &x)| acc + v * x).to_f64())
}

/// sign(M)·√(−2[M + δ ln(δ − M)]) of a row fitted to have e events, with M = δ − e.
fn deviance_residual(event: bool, e: f64) -> f64 {
    if !event {
        return -(2.0 * e).sqrt();
    }
    // −2[1 − e + ln e], by its series where e is near 1.
    let m = 1.0 - e;
    let half = if m.abs() < 0.05 {
        // −m − ln(1 − m) = m²/2 + m³/3 + …
        let (mut term, mut total) = (m * m, 0.0);
        for k in 2..24 {
            total += term / f64::from(k);
            term *= m;
        }
        total
    } else {
        -m - e.ln()
    };
    m.signum() * (2.0 * half.max(0.0)).sqrt()
}

/// The cumulative hazard of the Cox-Snell residuals by Nelson and Aalen's estimate, each row at
/// risk from its fitted number of events at its start to the one at its end.
fn cox_snell(event: &[bool], entry: &[f64], expected: &[f64]) -> CoxSnell {
    const SAME: f64 = 1e-10;
    let ends: Vec<f64> = entry.iter().zip(expected).map(|(&a, &e)| a + e).collect();
    let mut stops = ends.clone();
    stops.sort_by(f64::total_cmp);
    let mut starts = entry.to_vec();
    starts.sort_by(f64::total_cmp);
    let mut failures: Vec<f64> = ends.iter().zip(event).filter(|(_, e)| **e).map(|(&v, _)| v).filter(|v| v.is_finite()).collect();
    failures.sort_by(f64::total_cmp);
    let (mut residuals, mut hazard) = (Vec::new(), Vec::new());
    let mut total = 0.0;
    let mut i = 0;
    while i < failures.len() {
        let v = failures[i];
        // Residuals that part only by rounding are one.
        let same = failures[i..].iter().take_while(|&&w| w <= v * (1.0 + SAME)).count();
        let left = stops.len() - stops.partition_point(|&w| w < v * (1.0 - SAME));
        let waiting = starts.len() - starts.partition_point(|&w| w < v * (1.0 - SAME));
        total += same as f64 / left.saturating_sub(waiting).max(1) as f64;
        residuals.push(v);
        hazard.push(total);
        i += same;
    }
    let drawn = spread_out(residuals.len(), MOST_POINTS);
    CoxSnell { residuals: drawn.iter().map(|&k| residuals[k]).collect(), hazard: drawn.iter().map(|&k| hazard[k]).collect() }
}

/// Grambsch and Therneau's test, and the scaled Schoenfeld residuals to draw.
fn proportional_hazards(
    input: &CoxInput,
    cox: &Cox,
    fit: &CoxFit,
    scale: Option<&(Vec<Dd>, Vec<f64>)>,
    columns: &[Column],
    shift_of: &impl Fn(usize) -> i32,
) -> (Proportional, Vec<SchoenfeldPlot>) {
    let p = fit.beta.len();
    let kept = cox.kept();
    let place = |j: usize| kept.iter().position(|&a| a == j);
    let nothing = |p: usize| Proportional {
        transform: input.transform.clone(),
        each: (0..columns.len() - 1).map(|j| place(j).map(|_| chi_square(1, None))).collect(),
        global: chi_square(p, None),
    };
    let Some((g, shown)) = scale else { return (nothing(p), Vec::new()) };
    let squares: Vec<Dd> = g.iter().map(|v| v.square()).collect();
    let once = cox.weighed(&fit.beta, g);
    let twice = cox.weighed(&fit.beta, &squares);
    // What the slopes' information keeps once the coefficients' own is taken out.
    let half: Vec<Vec<Dd>> = (0..p)
        .map(|a| (0..p).map(|b| (0..p).fold(Dd::ZERO, |acc, k| acc + once.information[a][k] * fit.inverse[k][b])).collect())
        .collect();
    let left: Vec<Vec<Dd>> = (0..p)
        .map(|a| {
            (0..p).map(|b| twice.information[a][b] - (0..p).fold(Dd::ZERO, |acc, k| acc + half[a][k] * once.information[k][b])).collect()
        })
        .collect();
    let varies = |a: usize| left[a][a].hi > NOTHING_LEFT * twice.information[a][a].hi.max(f64::MIN_POSITIVE);
    let each = (0..columns.len() - 1)
        .map(|j| place(j).map(|a| chi_square(1, varies(a).then(|| (once.score[a].square() / left[a][a]).to_f64()))))
        .collect();
    let global = chi_square(p, if (0..p).all(varies) { well_conditioned(&left, &once.score) } else { None });
    let mut plots = Vec::new();
    if (0..p).any(varies) {
        let residuals = cox.schoenfeld(&fit.beta);
        let mut order: Vec<usize> = (0..residuals.len()).collect();
        order.sort_by(|&a, &b| shown[residuals[a].time].total_cmp(&shown[residuals[b].time]));
        let count = residuals.len() as f64;
        let drawn = spread_out(order.len(), 5 * MOST_POINTS);
        for (a, row) in fit.inverse.iter().enumerate().take(MOST_PLOTTED) {
            let (mut xs, mut ys) = (Vec::new(), Vec::new());
            for &k in &drawn {
                let r = &residuals[order[k]];
                let scaled = row.iter().zip(&r.residual).fold(Dd::ZERO, |acc, (&v, &s)| acc + v * s).mul_f64(count);
                let y = ldexp((fit.beta[a] + scaled).to_f64(), shift_of(a));
                if y.is_finite() {
                    xs.push(shown[r.time]);
                    ys.push(y);
                }
            }
            plots.push(SchoenfeldPlot { coefficient: kept[a], g: xs, values: ys });
        }
    }
    (Proportional { transform: input.transform.clone(), each, global }, plots)
}
