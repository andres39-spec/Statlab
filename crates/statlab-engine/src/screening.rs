//! Stat › DOE › Screening design › Analyze screening design: a response on the factors of a
//! Plackett-Burman or a definitive screening design, the few that matter picked out of many.
//!
//! - The factors in coded units, −1 low, 0 in the middle and +1 high (a run off its planned levels
//!   as it was set), with the blocks if any, and the candidate terms: the main effects and, if asked,
//!   the squares and the two-factor interactions.
//! - Every candidate is fitted, or some are chosen step by step as Fit regression model chooses
//!   them (`fit_regression.rs`): stepwise, forward or backward by p-values, or forward keeping the
//!   step with the smallest AICc or BIC, with the blocks always in the model and, by default, a
//!   square or an interaction only after its factors' main effects (heredity). By AICc or BIC the
//!   model of no term is a step too: when none improves on it, no term is chosen.
//! - The model chosen is fitted as Analyze factorial design fits one (`factorial.rs`): effects,
//!   coefficients with their t tests and VIF, the analysis of variance with the lack of fit, Lenth's
//!   method when no error is left, the effects plots, the aliases and the uncoded equations.
//! - Look-alikes: each term fitted with the main effect, square or two-factor interaction left out
//!   whose column is most correlated with its own, |r| ≥ 0.2, since part of what the term shows may
//!   be the other's.

use serde::{Deserialize, Serialize};

use crate::EngineError;
use crate::factorial::{FactorialInput, FactorialOutput, analyze_factorial};
use crate::fit_regression::{Categorical, FitRegressionInput, Prepared, Selection, SelectionOutput, check};

/// The most factors, those a 48-run Plackett-Burman design takes.
pub const MOST_SCREENED: usize = 47;

/// The most candidate terms the steps choose among.
pub const MOST_CANDIDATES: usize = 255;

/// The least correlation a look-alike is named for.
const ALIKE: f64 = 0.2;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ScreeningInput {
    pub y: Vec<f64>,
    /// Each factor's coded value in each row.
    pub factors: Vec<Vec<f64>>,
    /// Each numeric factor's low and high levels (none for a text factor).
    #[serde(default)]
    pub ranges: Vec<Option<[f64; 2]>>,
    /// Each row's block, from 0.
    #[serde(default)]
    pub blocks: Option<Vec<usize>>,
    /// The candidate terms: a factor, a factor twice for its square, or two factors in order.
    pub terms: Vec<Vec<usize>>,
    /// How the terms are chosen; every one is fitted when left out.
    #[serde(default)]
    pub selection: Option<Selection>,
    #[serde(default = "default_alpha")]
    pub alpha: f64,
    #[serde(default)]
    pub rows: Vec<usize>,
}

fn default_alpha() -> f64 {
    0.05
}

/// The model the steps start from: the constant and the blocks.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Start {
    pub s: Option<f64>,
    pub aicc: Option<f64>,
    pub bic: Option<f64>,
}

/// A term fitted and the effect left out whose column is most like its own.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LookAlike {
    /// The term, by its place among the candidates.
    pub term: usize,
    /// The other effect's factors.
    pub like: Vec<usize>,
    pub correlation: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreeningOutput {
    /// The terms chosen, by their places among the candidates; `fit` counts them from 0.
    pub chosen: Vec<usize>,
    pub start: Option<Start>,
    pub selection: Option<SelectionOutput>,
    pub look_alikes: Vec<LookAlike>,
    pub fit: FactorialOutput,
}

fn sorted(term: &[usize]) -> bool {
    matches!(term, [_]) || matches!(term, [a, b] if a <= b)
}

pub fn analyze_screening(input: &ScreeningInput) -> Result<ScreeningOutput, EngineError> {
    let k = input.factors.len();
    if input.terms.is_empty() || input.terms.len() > MOST_CANDIDATES {
        return Err(EngineError::new(format!("Give from 1 to {MOST_CANDIDATES} terms to choose among.")));
    }
    if input.terms.iter().any(|term| !sorted(term) || term.iter().any(|&f| f >= k)) {
        return Err(EngineError::new("Each term to choose among is a factor, its square or two factors' interaction."));
    }
    let fit_of = |terms: Vec<Vec<usize>>| {
        analyze_factorial(&FactorialInput {
            y: input.y.clone(),
            factors: input.factors.clone(),
            ranges: input.ranges.clone(),
            blocks: input.blocks.clone(),
            terms,
            curvature: false,
            alpha: input.alpha,
            rows: input.rows.clone(),
            squares: true,
        })
    };
    // The first fit checks the data; when the terms are chosen it is of the main effects alone.
    let (fit, chosen, start, selection) = match &input.selection {
        None => {
            let all: Vec<usize> = (0..input.terms.len()).collect();
            (fit_of(input.terms.clone())?, all, None, None)
        }
        Some(selection) => {
            fit_of(vec![vec![0]])?;
            let flat = input.y.iter().all(|v| *v == input.y[0]);
            let (chosen, start, output) = if flat { nothing(selection) } else { choose(input, selection)? };
            let fit = fit_of(chosen.iter().map(|&t| input.terms[t].clone()).collect())?;
            (fit, chosen, Some(start), Some(output))
        }
    };
    let look_alikes = look_alikes(input, &chosen, &fit);
    Ok(ScreeningOutput { chosen, start, selection, look_alikes, fit })
}

/// No step at all, for a response that never changes: there is nothing to explain.
fn nothing(selection: &Selection) -> (Vec<usize>, Start, SelectionOutput) {
    let output = SelectionOutput {
        method: selection.method.clone(),
        alpha_enter: selection.alpha_enter,
        alpha_remove: selection.alpha_remove,
        hierarchical: selection.hierarchical,
        steps: Vec::new(),
        chosen: None,
    };
    (Vec::new(), Start { s: Some(0.0), aicc: None, bic: None }, output)
}

/// The terms the steps choose, with the model they start from.
fn choose(input: &ScreeningInput, selection: &Selection) -> Result<(Vec<usize>, Start, SelectionOutput), EngineError> {
    let k = input.factors.len();
    // The blocks are a categorical predictor in every model, ahead of the candidates.
    let blocks: Vec<usize> = input.blocks.clone().unwrap_or_default();
    let count = blocks.iter().max().map_or(1, |b| b + 1);
    let ahead = usize::from(count > 1);
    let categorical = (count > 1).then(|| Categorical { levels: (1..=count).map(|b| b.to_string()).collect(), codes: blocks });
    let own = categorical.iter().map(|_| vec![k]);
    let mut problem = FitRegressionInput {
        y: input.y.clone(),
        continuous: input.factors.clone(),
        categorical: categorical.clone().into_iter().collect(),
        terms: own.chain(input.terms.iter().cloned()).collect(),
        weights: None,
        rows: input.rows.clone(),
        selection: None,
        predict: None,
        level: 0.95,
        effects: false,
        means: false,
        comparisons: false,
    };
    check(&problem)?;
    // Backward elimination starts from the terms that can be estimated together, first ones first.
    let aliased = if selection.method == "backward" { Prepared::new(&problem).aliased()? } else { Vec::new() };
    let places: Vec<usize> = (0..problem.terms.len()).filter(|t| !aliased.contains(t)).collect();
    problem.terms = places.iter().map(|&t| problem.terms[t].clone()).collect();
    let selection = Selection { keep: (0..ahead).collect(), ..selection.clone() };
    let chosen = Prepared::new(&problem).choose(&selection)?;
    let start = Start { s: chosen.start_s, aicc: chosen.start_aicc, bic: chosen.start_bic };
    // Back to the candidates' own places.
    let own_places = |model: &[usize]| model.iter().filter(|&&t| t >= ahead).map(|&t| places[t] - ahead).collect::<Vec<usize>>();
    let mut output = chosen.output;
    for step in &mut output.steps {
        step.tests = step.model.iter().zip(&step.tests).filter(|(t, _)| **t >= ahead).map(|(_, p)| *p).collect();
        step.model = own_places(&step.model);
        step.term = step.term.map(|t| places[t] - ahead);
    }
    let mut model = own_places(&chosen.model);
    // By a criterion, the model of no term stays when no step improves on it.
    let step = output.chosen.map(|i| &output.steps[i]);
    let (from, reached) = match selection.method.as_str() {
        "forwardAicc" => (start.aicc, step.and_then(|step| step.aicc)),
        "forwardBic" => (start.bic, step.and_then(|step| step.bic)),
        _ => (None, None),
    };
    if from.zip(reached).is_some_and(|(from, reached)| reached >= from) {
        output.chosen = None;
        model.clear();
    }
    Ok((model, start, output))
}

/// Each term fitted with the effect left out whose column is most like its own.
fn look_alikes(input: &ScreeningInput, chosen: &[usize], fit: &FactorialOutput) -> Vec<LookAlike> {
    let (k, n) = (input.factors.len(), input.y.len());
    let fitted: Vec<usize> = fit.model.iter().map(|&t| chosen[t]).collect();
    // Each column about its mean, over its length.
    let unit = |term: &[usize]| -> Option<Vec<f64>> {
        let column: Vec<f64> = (0..n).map(|i| term.iter().map(|&f| input.factors[f][i]).product()).collect();
        let mean = column.iter().sum::<f64>() / n as f64;
        let size = column.iter().map(|v| (v - mean).powi(2)).sum::<f64>().sqrt();
        (size > 1e-9 * column.iter().map(|v| v * v).sum::<f64>().sqrt()).then(|| column.iter().map(|v| (v - mean) / size).collect())
    };
    let mains = (0..k).map(|a| vec![a]);
    let seconds = (0..k).flat_map(|a| (a..k).map(move |b| vec![a, b]));
    let others: Vec<(Vec<usize>, Vec<f64>)> = mains
        .chain(seconds)
        .filter(|term| !fitted.iter().any(|&t| input.terms[t] == *term))
        .filter_map(|term| unit(&term).map(|column| (term, column)))
        .collect();
    fitted
        .iter()
        .filter_map(|&t| {
            let own = unit(&input.terms[t])?;
            let mut most: Option<(&Vec<usize>, f64)> = None;
            for (term, column) in &others {
                let r: f64 = own.iter().zip(column).map(|(a, b)| a * b).sum();
                // Columns equally alike are taken in order.
                if most.is_none_or(|(_, best)| r.abs() > best.abs() + 1e-9) {
                    most = Some((term, r));
                }
            }
            most.filter(|(_, r)| r.abs() >= ALIKE - 1e-9).map(|(like, r)| LookAlike {
                term: t,
                like: like.clone(),
                correlation: r.clamp(-1.0, 1.0),
            })
        })
        .collect()
}
