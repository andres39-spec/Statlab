//! Stat › Reliability/Survival › Regression with life data (P11): lives on continuous and
//! categorical predictors, their products and the continuous predictors' squares, as Fit
//! regression model builds them (each categorical predictor (1, 0) against its first level).
//!
//! - y = β₀ + Σβⱼxⱼ + σε, y the logarithm of the life for the Weibull, exponential, lognormal and
//!   loglogistic distributions and the life itself for the normal, logistic and extreme value
//!   ones, ε the standard distribution; one scale σ for every row (a Weibull's shape 1/σ),
//!   estimated or given.
//! - Maximum likelihood on any censoring (`statlab-core`'s `life`), with each coefficient's Z test
//!   and normal interval, and each term's Wald and likelihood-ratio chi-square; the model against
//!   the constant alone.
//! - Time ratios e^β (how many times longer life lasts) for the predictors in no other term.
//! - Two checks where rows repeat their settings: a location for each setting against the model
//!   (lack of fit), and a shape for each against one for all.
//! - Percentiles and chances of survival at new rows; the standardized and Cox-Snell residuals on
//!   their probability plots.
//!
//! Held to Nelson and Hahn's motorettes as Venables and Ripley fit them, the Learn article's hoses
//! and mpmath at 60 digits (`scripts/references/lifeRegression.py`).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use statlab_core::double_double::Dd;
use statlab_core::least_squares::least_squares;
use statlab_core::life::{Data, Family, Fit, LifeError, Model};
use statlab_core::pymath::ldexp;

use crate::EngineError;
use crate::accelerated_life::spread;
use crate::fit_regression::{Categorical, Column, Equation, FitRegressionInput, Predict, Prepared, Reach, check, quadratic_form};
use crate::life_shared::{
    Chances, Check, ChiSquare, Conditions, Counts, Estimate, MOST_CHECKED, Named, Residuals, Tested, chances, counts, family, finite,
    given_scale, level, percents, records, refused, residuals, scale, times,
};

/// The most combinations of the categorical predictors' levels with an equation each.
const MOST_ROWS_PREDICTED: usize = 1000;

fn default_level() -> f64 {
    0.95
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LifeRegressionInput {
    pub family: String,
    pub start: Vec<Option<f64>>,
    pub end: Vec<Option<f64>>,
    #[serde(default)]
    pub weights: Option<Vec<f64>>,
    #[serde(default)]
    pub continuous: Vec<Vec<f64>>,
    #[serde(default)]
    pub categorical: Vec<Categorical>,
    /// Each term's predictors, the continuous first by their place, then the categorical.
    pub terms: Vec<Vec<usize>>,
    /// Each row's place in the worksheet.
    #[serde(default)]
    pub rows: Vec<usize>,
    /// The shape or scale to hold.
    #[serde(default)]
    pub given: Option<f64>,
    #[serde(default = "default_level")]
    pub level: f64,
    #[serde(default)]
    pub percents: Vec<f64>,
    #[serde(default)]
    pub times: Vec<f64>,
    #[serde(default)]
    pub predict: Option<Predict>,
}

/// A coefficient: its term and the levels of the categorical predictors it stands for.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LifeCoefficient {
    pub term: Option<usize>,
    pub levels: Vec<usize>,
    pub aliased: bool,
    #[serde(flatten)]
    pub value: Option<Tested>,
}

/// A term's Wald and likelihood-ratio tests.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct TermTest {
    pub df: usize,
    pub wald: ChiSquare,
    pub lr: Option<ChiSquare>,
}

/// How many times longer life lasts for one step more of a continuous predictor, or at level A of
/// a categorical one against level B.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeRatio {
    pub predictor: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_a: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_b: Option<usize>,
    pub ratio: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

/// What the model says at a new row.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LifePrediction {
    pub row: usize,
    pub percentiles: Vec<Estimate>,
    pub survival: Vec<Chances>,
    /// Farther from the data than any row fitted.
    pub beyond: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LifeRegressionOutput {
    pub counts: Counts,
    pub rows: usize,
    pub log_likelihood: Option<f64>,
    pub null_log_likelihood: Option<f64>,
    pub aic: Option<f64>,
    pub coefficients: Vec<LifeCoefficient>,
    pub spread: Option<Named>,
    pub sigma: f64,
    /// The model against the constant alone.
    pub regression: Option<ChiSquare>,
    pub terms: Vec<TermTest>,
    pub ratios: Vec<TimeRatio>,
    pub equations: Vec<Equation>,
    /// How many settings the rows take.
    pub settings: usize,
    pub lack_of_fit: Option<Check>,
    pub shapes: Option<Check>,
    pub residuals: Residuals,
    pub predictions: Vec<LifePrediction>,
}

/// A model of some of the terms: its columns, those kept (the constant first), and the fit.
struct Fitted {
    columns: Vec<Column>,
    values: Vec<Vec<Dd>>,
    kept: Vec<usize>,
    fit: Fit,
}

struct Problem<'a> {
    prepared: Prepared<'a>,
    data: Data,
    family: Family,
    sigma: Option<f64>,
}

impl Problem<'_> {
    fn fit(&self, model: &[usize]) -> Result<Fitted, EngineError> {
        let (columns, values) = self.prepared.design(model)?;
        let n = self.data.observations.len();
        let any: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let aliased = least_squares(&values, &any, None).aliased;
        let kept: Vec<usize> = (0..columns.len()).filter(|&j| !aliased[j]).collect();
        if kept.len() <= 1 && !model.is_empty() {
            return Err(EngineError::new("None of the terms can be estimated from these data."));
        }
        let mut kept = kept;
        loop {
            let covariates: Vec<Vec<f64>> = kept[1..].iter().map(|&j| values[j].iter().map(|v| v.hi).collect()).collect();
            let model = Model { covariates: &covariates, scale: scale(self.sigma), ..Model::new(self.family, &self.data) };
            match model.fit() {
                Ok(fit) => return Ok(Fitted { columns, values, kept, fit }),
                // The core's own test is a little stricter than the least squares'.
                Err(LifeError::Aliased(j)) if j + 1 < kept.len() && kept.len() > 2 => {
                    kept.remove(j + 1);
                }
                Err(e) => return Err(refused(e)),
            }
        }
    }

    /// The power-of-two scale of a column's values.
    fn shift(&self, column: &Column) -> i32 {
        column.continuous.iter().map(|&f| self.prepared.shifts[f]).sum()
    }
}

pub fn life_regression(input: &LifeRegressionInput) -> Result<LifeRegressionOutput, EngineError> {
    let family = family(&input.family)?;
    let z = level(input.level)?;
    let percents = percents(&input.percents)?;
    times(family, &input.times)?;
    let sigma = given_scale(family, input.given)?;
    let all = input.start.len();
    if !input.rows.is_empty() && input.rows.len() != all {
        return Err(EngineError::new("Each row needs a start, an end and a frequency."));
    }
    let (data, kept) = records(family, &input.start, &input.end, input.weights.as_deref())?;
    if data.counts().1 == 0.0 {
        return Err(refused(LifeError::NoFailures));
    }
    // The rows with units, as Fit regression model takes them (the response stands in for y).
    if input.continuous.iter().any(|c| c.len() != all) || input.categorical.iter().any(|c| c.codes.len() != all) {
        return Err(EngineError::new("The response and the predictors must have the same number of values."));
    }
    let design = FitRegressionInput {
        y: vec![0.0; kept.len()],
        continuous: input.continuous.iter().map(|c| kept.iter().map(|&i| c[i]).collect()).collect(),
        categorical: input
            .categorical
            .iter()
            .map(|c| Categorical { levels: c.levels.clone(), codes: kept.iter().map(|&i| c.codes[i]).collect() })
            .collect(),
        terms: input.terms.clone(),
        weights: None,
        rows: Vec::new(),
        selection: None,
        predict: None,
        level: input.level,
        effects: false,
        means: false,
        comparisons: false,
    };
    check(&design)?;
    let c = design.continuous.len();
    if let Some(predict) = &input.predict {
        predict.check(c, &design.categorical.iter().map(|c| c.levels.len()).collect::<Vec<_>>())?;
        if predict.len() > MOST_ROWS_PREDICTED {
            return Err(EngineError::new(format!("Predict at most {MOST_ROWS_PREDICTED} new rows at a time.")));
        }
    }
    let n = data.observations.len();
    let problem = Problem { prepared: Prepared::new(&design), data, family, sigma };
    let model: Vec<usize> = (0..design.terms.len()).collect();
    let fitted = problem.fit(&model)?;
    let fit = &fitted.fit;
    let null = Model { scale: scale(sigma), ..Model::new(family, &problem.data) }.fit().ok();

    // The coefficients in the predictors' own units, with their covariance.
    let place = |j: usize| fitted.kept.iter().position(|&k| k == j);
    let points = fit.coefficients(z);
    let covariance = fit.raw_covariance();
    let shifts: Vec<i32> = fitted.kept.iter().map(|&j| problem.shift(&fitted.columns[j])).collect();
    let coefficients: Vec<LifeCoefficient> = fitted
        .columns
        .iter()
        .enumerate()
        .map(|(j, column)| {
            let value = place(j).map(|a| {
                let (p, s) = (points[a], shifts[a]);
                let test = Tested::from(p);
                let own = |v: f64| finite(ldexp(v, s));
                Tested { value: Estimate { estimate: own(p.estimate), se: own(p.se), lower: own(p.lower), upper: own(p.upper) }, ..test }
            });
            LifeCoefficient { term: column.term, levels: column.levels.clone(), aliased: value.is_none(), value }
        })
        .collect();

    // Each term's tests: its coefficients' Wald chi-square, and the likelihood without it.
    let lr = |other: &Fit, df: usize| ChiSquare::new(2.0 * (fit.log_likelihood - other.log_likelihood), df);
    let wald = |own: &[usize]| {
        let Some(v) = &covariance else { return ChiSquare::new(f64::NAN, own.len()) };
        // In units of each coefficient's standard error, so none under- or overflows.
        let d: Vec<f64> = own.iter().map(|&a| v[a][a].sqrt()).collect();
        let r: Vec<Vec<f64>> = own.iter().zip(&d).map(|(&a, da)| own.iter().zip(&d).map(|(&b, db)| v[a][b] / da / db).collect()).collect();
        let b: Vec<f64> = own.iter().zip(&d).map(|(&a, da)| points[a].estimate / da).collect();
        ChiSquare::new(quadratic_form(&r, &b), own.len())
    };
    let terms: Vec<TermTest> = model
        .iter()
        .map(|&t| {
            let own: Vec<usize> = (0..fitted.kept.len()).filter(|&a| fitted.columns[fitted.kept[a]].term == Some(t)).collect();
            if own.is_empty() {
                return TermTest { df: 0, wald: ChiSquare { chi: None, df: 0, p: None }, lr: None };
            }
            let rest: Vec<usize> = model.iter().copied().filter(|&u| u != t).collect();
            let without = if rest.is_empty() { null.clone() } else { problem.fit(&rest).ok().map(|f| f.fit) };
            // Leaving a term out frees as many coefficients as it held, unless others stood in for it.
            TermTest { df: own.len(), wald: wald(&own), lr: without.map(|w| lr(&w, own.len())) }
        })
        .collect();

    // The time ratios of the predictors in one term of their own.
    let mut ratios = Vec::new();
    if family.is_log() {
        let interval = |est: f64, se: f64| (finite(est.exp()), finite((est - z * se).exp()), finite((est + z * se).exp()));
        let v = |a: usize, b: usize| covariance.as_ref().map_or(f64::NAN, |v| ldexp(v[a][b], shifts[a] + shifts[b]));
        let own_b = |a: usize| ldexp(points[a].estimate, shifts[a]);
        for f in 0..c + design.categorical.len() {
            let holding: Vec<usize> = model.iter().copied().filter(|&t| design.terms[t].contains(&f)).collect();
            if holding.len() != 1 || design.terms[holding[0]].len() != 1 {
                continue;
            }
            let own: Vec<usize> = (0..fitted.columns.len()).filter(|&j| fitted.columns[j].term == Some(holding[0])).collect();
            if f < c {
                let Some(a) = place(own[0]) else { continue };
                let (ratio, lower, upper) = interval(own_b(a), v(a, a).sqrt());
                ratios.push(TimeRatio { predictor: f, level_a: None, level_b: None, ratio, lower, upper });
                continue;
            }
            let column_of = |level: usize| own.iter().copied().find(|&j| fitted.columns[j].levels == [level]);
            for la in 1..design.categorical[f - c].levels.len() {
                for lb in 0..la {
                    let (Some(a), b) = (column_of(la).and_then(place), if lb == 0 { None } else { column_of(lb).and_then(place) }) else {
                        continue;
                    };
                    if lb > 0 && b.is_none() {
                        continue;
                    }
                    let (est, var) = match b {
                        Some(b) => (own_b(a) - own_b(b), v(a, a) + v(b, b) - 2.0 * v(a, b)),
                        None => (own_b(a), v(a, a)),
                    };
                    let (ratio, lower, upper) = interval(est, var.max(0.0).sqrt());
                    ratios.push(TimeRatio { predictor: f, level_a: Some(la), level_b: Some(lb), ratio, lower, upper });
                }
            }
        }
    }

    let mut in_model: Vec<usize> = design.terms.iter().flatten().copied().collect();
    in_model.sort_unstable();
    in_model.dedup();
    let raw: Vec<Option<f64>> = coefficients.iter().map(|c| c.value.and_then(|v| v.value.estimate)).collect();
    let equations = problem.prepared.equations(&in_model, &fitted.columns, &raw);

    // The rows' settings, for the checks where they repeat.
    let mut index: HashMap<Vec<u64>, usize> = HashMap::new();
    let cell: Vec<usize> = (0..n)
        .map(|i| {
            let key: Vec<u64> = in_model
                .iter()
                .map(|&f| if f < c { (design.continuous[f][i] + 0.0).to_bits() } else { design.categorical[f - c].codes[i] as u64 })
                .collect();
            let next = index.len();
            *index.entry(key).or_insert(next)
        })
        .collect();
    let settings = index.len();
    let covariates: Vec<Vec<f64>> = fitted.kept[1..].iter().map(|&j| fitted.values[j].iter().map(|v| v.hi).collect()).collect();
    let checks = Conditions { family, data: &problem.data, covariates: &covariates, cell: &cell, cells: settings, sigma };
    let (lack_of_fit, shapes) =
        if settings > 1 && settings <= MOST_CHECKED { (checks.relation(), checks.shapes(&checks.own())) } else { (None, None) };

    let x_of = |i: usize| -> Vec<f64> { covariates.iter().map(|c| c[i]).collect() };
    let predictions = input.predict.as_ref().map_or_else(Vec::new, |predict| {
        let reach = Reach::new(&fitted.values, None);
        (0..predict.len())
            .map(|i| {
                let row = predict.row(i, &fitted.columns, &problem.prepared.shifts, None);
                let x: Vec<f64> = fitted.kept[1..].iter().map(|&j| row[j].hi).collect();
                LifePrediction {
                    row: predict.place(i),
                    percentiles: percents.iter().map(|&(p, q)| fit.percentile(p, q, &x, 0, z).into()).collect(),
                    survival: input.times.iter().map(|&t| chances(fit, t, &x, z)).collect(),
                    beyond: reach.beyond(&row),
                }
            })
            .collect()
    });
    let free = fitted.kept.len() + usize::from(sigma.is_none() && family.fixed_scale().is_none());
    Ok(LifeRegressionOutput {
        counts: counts(&problem.data),
        rows: n,
        log_likelihood: finite(fit.log_likelihood),
        null_log_likelihood: null.as_ref().and_then(|f| finite(f.log_likelihood)),
        aic: finite(2.0 * free as f64 - 2.0 * fit.log_likelihood),
        coefficients,
        spread: spread(fit, &x_of(0), z),
        sigma: fit.sigma(0),
        regression: null.as_ref().map(|f| lr(f, fitted.kept.len() - 1)),
        terms,
        ratios,
        equations,
        settings,
        lack_of_fit,
        shapes,
        residuals: residuals(fit, &problem.data, x_of),
        predictions,
    })
}
