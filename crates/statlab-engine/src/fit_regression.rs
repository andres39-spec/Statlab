//! Stat › Regression › Fit regression model (P6): a response on continuous and categorical
//! predictors, their squares and two-way interactions, by least squares in double-double
//! arithmetic (`statlab_core::least_squares`), with what common quality software's help describes:
//!
//! - The design matrix: a constant, then each term's columns in order. A continuous predictor is
//!   its values; its square, or a product of two predictors, the products of their values; a
//!   categorical predictor of k levels is k − 1 columns of (1, 0) indicators, its first level the
//!   reference; a term with categorical predictors has a column for each combination of their
//!   levels past the first (the first factor's level varying slowest), times its continuous values.
//! - Optional weights wᵢ ≥ 0 (rows of weight 0 are left out): b = (XᵀWX)⁻¹XᵀWy. A column that is
//!   (nearly) a combination of the ones before it is aliased and left out, as least_squares decides.
//! - Each coefficient's SE = √(MSE·[(XᵀWX)⁻¹]ⱼⱼ), t and two-sided p on n − p degrees of freedom (p
//!   the coefficients kept), and VIF = [(XᵀWX)⁻¹]ⱼⱼ·Σwᵢ(xᵢⱼ − x̄ⱼ)², 1/(1 − Rⱼ²).
//! - S, R², R²(adj), PRESS = Σwᵢ(eᵢ/(1 − hᵢ))² and R²(pred); −2 ln L = n ln(SSE/n) + n + n ln 2π −
//!   Σ ln wᵢ, AICc = −2 ln L + 2(p + 1) + 2(p + 1)(p + 2)/(n − p − 2) and BIC = −2 ln L + (p + 1) ln n.
//! - The analysis of variance: the regression (the sum of the columns' sequential sums of squares
//!   after the constant) on p − 1; each term's adjusted sum of squares, what the error would grow
//!   by without the term's columns, bᵀ[V_TT]⁻¹b over its columns T (V = (XᵀWX)⁻¹), solved in
//!   double-double; the error; and, when rows share every predictor's value (m distinct settings,
//!   n − m > 0 and m − p > 0), the pure error Σwᵢ(yᵢ − ȳ_setting)² on n − m and the lack of fit on
//!   m − p.
//! - An error (and a pure error) within (8ε)² of the total is the doubles' rounding of an exact
//!   fit, and 0.
//! - The regression equation for each combination of the categorical predictors' levels (up to
//!   `MOST_EQUATIONS`): each product of continuous predictors with its coefficients summed over the
//!   columns that apply there.
//! - Each row's fit, residual, leverage hᵢ and standardized residual √wᵢ·eᵢ/(S√(1 − hᵢ)); unusual
//!   for its residual beyond ±2, or for its predictors when hᵢ > min(3p/n, 0.99).
//! - Predictions (optional) at new settings x₀ (the rows of the worksheet with no response): the
//!   fit x₀ᵀb, its SE = S√h₀ with h₀ = x₀ᵀ(XᵀWX)⁻¹x₀, the confidence interval fit ± t·SE and the
//!   prediction interval fit ± t·S√(1 + h₀) for a single new value of weight 1, on n − p degrees of
//!   freedom; a setting with h₀ above every row's leverage is farther from the data than any row.
//!
//! - Stepwise selection (optional): the terms given are the candidates. Each step adds the term
//!   whose adjusted F test, in the model with it, has the smallest p-value, when that p-value is at
//!   most α to enter, or removes the term with the largest p-value in the model, when it is above α
//!   to remove: stepwise (from no term, a removal checked before each entry, α 0.15 and 0.15),
//!   forward selection (α to enter 0.25), backward elimination (from every term, α to remove 0.1),
//!   or forward by information criterion, which adds the term with the smallest p-value until every
//!   term is in or no term can enter, and keeps the step whose model has the smallest AICc or BIC
//!   (without the hierarchy, it stops after 8 steps that do not improve it). With the hierarchy
//!   (the default), a square or product enters only after its predictors, and a predictor leaves
//!   only after every square and product it is in. Each step reports its terms' p-values, S, R²,
//!   R²(adj), R²(pred), Mallows' Cp = SSE/MSE(all candidates) − n + 2p, AICc and BIC.
//!
//! The response and each continuous predictor past 2¹²⁸ or below 2⁻¹²⁸ in size are worked in units
//! of a power of two, exactly. The Show-code Python (statlab-report's `scripts/fit_regression.rs`)
//! solves the same least squares exactly in Python's fractions, and
//! scripts/references/fitRegression.py holds the engine to mpmath on StatLab's own cure study,
//! checked against statsmodels, and to NIST's certified Longley fit.

use std::collections::HashMap;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use statlab_core::double_double::{Dd, sum};
use statlab_core::dunnett::{Dunnett, Side};
use statlab_core::least_squares::{LeastSquares, least_squares};
use statlab_core::pymath::ldexp;
use statlab_core::scipy::t_quantile;

use crate::EngineError;
use statlab_core::range::UpperRange;

use crate::anova::{Alternative, f_sf, grouping, t_cdf, t_two_sided, unit_shift};
use crate::regression::AnovaLine;

/// The most combinations of the categorical predictors' levels that get an equation each.
pub const MOST_EQUATIONS: usize = 64;

/// The most columns of the design matrix.
pub const MOST_COLUMNS: usize = 300;

/// The most predictors a term of the general linear model crosses.
pub const MOST_ORDER: usize = 4;

/// A categorical predictor's value in the column of one of its levels: the (1, 0) indicator, or,
/// in the general linear model's coding, 1 at the level, −1 at the last level and 0 elsewhere.
pub(crate) fn coded(effects: bool, count: usize, level: usize, code: usize) -> f64 {
    if code == level {
        1.0
    } else if effects && count > 0 && code == count - 1 {
        -1.0
    } else {
        0.0
    }
}

/// An error sum of squares at most this share of the total, (8ε)², is 0.
const ROUNDING: f64 = 64.0 * f64::EPSILON * f64::EPSILON;

/// A leverage this close to 1 is 1.
const LEVERAGE_ONE: f64 = 1e-12;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Categorical {
    /// The levels, the first the reference.
    pub levels: Vec<String>,
    /// Each row's level.
    pub codes: Vec<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FitRegressionInput {
    pub y: Vec<f64>,
    #[serde(default)]
    pub continuous: Vec<Vec<f64>>,
    #[serde(default)]
    pub categorical: Vec<Categorical>,
    /// Each term's predictors: the continuous ones by their place, then the categorical ones after
    /// them; a continuous predictor twice is its square.
    pub terms: Vec<Vec<usize>>,
    #[serde(default)]
    pub weights: Option<Vec<f64>>,
    /// Each row's place in the worksheet (1, 2, … when left out).
    #[serde(default)]
    pub rows: Vec<usize>,
    /// Stepwise selection of the terms, which are then the candidates.
    #[serde(default)]
    pub selection: Option<Selection>,
    /// New settings to predict the response at.
    #[serde(default)]
    pub predict: Option<Predict>,
    /// The confidence level of the predictions' intervals (and of the means' and comparisons').
    #[serde(default = "default_level")]
    pub level: f64,
    /// The general linear model's (−1, 0, +1) coding of the categorical predictors, in place of
    /// (1, 0) indicators against the first level.
    #[serde(default)]
    pub effects: bool,
    /// The fitted mean at each level of each term of categorical predictors only.
    #[serde(default)]
    pub means: bool,
    /// Tukey's comparisons of the fitted means of each categorical predictor in the model alone.
    #[serde(default)]
    pub comparisons: bool,
}

fn default_level() -> f64 {
    0.95
}

/// New settings of the predictors: each continuous predictor's values, each categorical
/// predictor's level (by its place among the levels fitted), each new row's place in the
/// worksheet, and, for Poisson regression, each one's exposure.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Predict {
    #[serde(default)]
    pub continuous: Vec<Vec<f64>>,
    #[serde(default)]
    pub categorical: Vec<Vec<usize>>,
    #[serde(default)]
    pub rows: Vec<usize>,
    #[serde(default)]
    pub exposure: Option<Vec<f64>>,
}

impl Predict {
    /// How many new rows there are.
    pub(crate) fn len(&self) -> usize {
        self.rows.len().max(self.continuous.first().map_or(0, Vec::len)).max(self.categorical.first().map_or(0, Vec::len))
    }

    /// The new rows' settings agree with the model's predictors.
    pub(crate) fn check(&self, continuous: usize, levels: &[usize]) -> Result<(), EngineError> {
        let m = self.len();
        if self.continuous.len() != continuous
            || self.categorical.len() != levels.len()
            || self.continuous.iter().any(|col| col.len() != m)
            || self.categorical.iter().any(|col| col.len() != m)
            || (!self.rows.is_empty() && self.rows.len() != m)
            || self.exposure.as_ref().is_some_and(|e| e.len() != m)
        {
            return Err(EngineError::new("Each new setting needs a value of every predictor."));
        }
        if self.continuous.iter().flatten().any(|v| !v.is_finite()) {
            return Err(EngineError::new("The new settings must be numbers."));
        }
        if self.categorical.iter().zip(levels).any(|(codes, &k)| codes.iter().any(|&code| code >= k)) {
            return Err(EngineError::new("A new setting's level is not one of the levels fitted."));
        }
        if self.exposure.as_ref().is_some_and(|e| e.iter().any(|v| !(v.is_finite() && *v > 0.0))) {
            return Err(EngineError::new("Each new setting's exposure must be above 0."));
        }
        Ok(())
    }

    /// The new row i's value in each column of the design, each continuous predictor in its units
    /// of a power of two.
    /// The new row's value in each column: `counts` are the categorical predictors' numbers of
    /// levels in the general linear model's coding, none for (1, 0) indicators.
    pub(crate) fn row(&self, i: usize, columns: &[Column], shifts: &[i32], counts: Option<&[usize]>) -> Vec<Dd> {
        columns
            .iter()
            .map(|column| {
                let sign = column.categorical.iter().zip(&column.levels).fold(1.0, |acc, (&cat, &level)| {
                    acc * coded(counts.is_some(), counts.map_or(0, |c| c[cat]), level, self.categorical[cat][i])
                });
                if sign == 0.0 {
                    return Dd::ZERO;
                }
                column.continuous.iter().fold(Dd::new(sign), |acc, &f| acc * Dd::new(ldexp(self.continuous[f][i], shifts[f])))
            })
            .collect()
    }

    pub(crate) fn place(&self, i: usize) -> usize {
        self.rows.get(i).copied().unwrap_or(i + 1)
    }
}

/// How far the data reach: the unweighted least squares of the design, whose leverages are each
/// row's distance from the data's center, x·(XᵀX)⁻¹·x.
pub(crate) struct Reach {
    fit: LeastSquares,
    most: f64,
}

impl Reach {
    /// From the design's columns, or from an unweighted fit of them already made.
    pub(crate) fn new(values: &[Vec<Dd>], fitted: Option<&LeastSquares>) -> Self {
        let fit = match fitted {
            Some(fit) => fit.clone(),
            None => least_squares(values, &vec![0.0; values.first().map_or(0, Vec::len)], None),
        };
        let most = fit.leverage.iter().copied().fold(0.0, f64::max);
        Reach { fit, most }
    }

    /// A setting (every column's value) farther from the data's center than every row.
    pub(crate) fn beyond(&self, x: &[Dd]) -> bool {
        self.fit.predict(x).1 > self.most * (1.0 + 1e-9)
    }
}

/// A prediction at a new setting: the fit with its standard error, its confidence interval, the
/// prediction interval for a single new value (least squares only), and whether the setting is
/// farther from the data than any row fitted.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Prediction {
    pub row: usize,
    pub fit: Option<f64>,
    pub se: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pi_lower: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pi_upper: Option<f64>,
    pub beyond: bool,
}

/// Two terms' p-values this close, relative to their size, are the same but for rounding: the first
/// term in order enters, or leaves. In an orthogonal design equal effects tie exactly.
const TIED: f64 = 1e-10;

/// How the terms are chosen: "stepwise", "forward", "backward", "forwardAicc" or "forwardBic", with
/// the p-values to enter and to remove (by default 0.15 and 0.15 for stepwise, 0.25 to enter
/// forward and 0.1 to remove backward), and whether every step's model keeps a term's parts (a
/// predictor before its square or its products).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Selection {
    pub method: String,
    #[serde(default)]
    pub alpha_enter: Option<f64>,
    #[serde(default)]
    pub alpha_remove: Option<f64>,
    #[serde(default = "hierarchical")]
    pub hierarchical: bool,
    /// Terms in every step's model, by their place among the terms given (Analyze screening
    /// design's blocks, `screening.rs`).
    #[serde(default)]
    pub keep: Vec<usize>,
}

fn hierarchical() -> bool {
    true
}

/// A step of the selection: the term that entered or left (none at backward elimination's start,
/// the full model), the p-value that decided it, and the model it leaves.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub action: Option<String>,
    pub term: Option<usize>,
    pub p: Option<f64>,
    /// The terms in the model after the step, in their order among the candidates.
    pub model: Vec<usize>,
    /// Each of those terms' p-value in that model.
    pub tests: Vec<Option<f64>>,
    pub s: Option<f64>,
    pub r_squared: Option<f64>,
    pub r_squared_adj: Option<f64>,
    pub r_squared_pred: Option<f64>,
    /// Mallows' Cp against the model of every candidate.
    pub cp: Option<f64>,
    pub aicc: Option<f64>,
    pub bic: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectionOutput {
    pub method: String,
    pub alpha_enter: Option<f64>,
    pub alpha_remove: Option<f64>,
    pub hierarchical: bool,
    pub steps: Vec<Step>,
    /// The step whose model is fitted (none when no term entered).
    pub chosen: Option<usize>,
}

/// A coefficient: the constant (no term) or a column of a term, with the levels of its
/// categorical predictors.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Coefficient {
    pub term: Option<usize>,
    pub levels: Vec<usize>,
    pub coef: Option<f64>,
    pub se: Option<f64>,
    pub t: Option<f64>,
    pub p: Option<f64>,
    pub vif: Option<f64>,
    pub aliased: bool,
}

/// A product of continuous predictors (none: the constant) and its coefficient.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquationTerm {
    pub monomial: Vec<usize>,
    pub coef: Option<f64>,
}

/// The equation at one level of each categorical predictor in the model (none for those left out).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Equation {
    pub levels: Vec<Option<usize>>,
    pub terms: Vec<EquationTerm>,
}

/// A row unusual for its residual or its predictors.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unusual {
    pub row: usize,
    pub y: f64,
    pub fit: Option<f64>,
    pub residual: Option<f64>,
    pub standardized: Option<f64>,
    pub large_residual: bool,
    pub unusual_x: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FitRegressionOutput {
    pub n: usize,
    pub rank: usize,
    /// The terms fitted, by their place among the terms given.
    pub model: Vec<usize>,
    pub coefficients: Vec<Coefficient>,
    pub s: Option<f64>,
    pub r_squared: Option<f64>,
    pub r_squared_adj: Option<f64>,
    pub r_squared_pred: Option<f64>,
    pub press: Option<f64>,
    pub aicc: Option<f64>,
    pub bic: Option<f64>,
    pub regression: AnovaLine,
    /// Each term's adjusted test, in the order of the terms.
    pub terms: Vec<AnovaLine>,
    pub error: AnovaLine,
    pub lack_of_fit: Option<AnovaLine>,
    pub pure_error: Option<AnovaLine>,
    pub total: AnovaLine,
    pub equations: Vec<Equation>,
    pub fits: Vec<Option<f64>>,
    pub residuals: Vec<Option<f64>>,
    pub standardized: Vec<Option<f64>>,
    pub leverage: Vec<f64>,
    pub unusual: Vec<Unusual>,
    pub selection: Option<SelectionOutput>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub predictions: Option<Vec<Prediction>>,
    /// The general linear model's sequential (Type I) test of each term, in the order of the terms.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequential: Option<Vec<AnovaLine>>,
    /// The fitted means of each term of categorical predictors only (none when a column is aliased).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub means: Option<Vec<TermMeans>>,
    /// Tukey's comparisons of each categorical predictor alone in the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparisons: Option<Vec<TukeyComparison>>,
    /// Dunnett's comparisons of one categorical predictor's fitted means with a control's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dunnett: Option<ControlComparison>,
}

/// The fitted mean at one combination of a term's levels (each of its categorical predictors' level,
/// in the term's order): the other categorical predictors' levels weighed alike and the continuous
/// predictors at their means.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FittedMean {
    pub levels: Vec<usize>,
    pub mean: Option<f64>,
    pub se: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TermMeans {
    pub term: usize,
    pub means: Vec<FittedMean>,
}

/// A pair of levels' fitted means: the second's less the first's.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TukeyPair {
    pub i: usize,
    pub j: usize,
    pub diff: Option<f64>,
    pub se: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub t: Option<f64>,
    pub p: Option<f64>,
}

/// Tukey's simultaneous comparisons of a categorical predictor's fitted means.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TukeyComparison {
    pub term: usize,
    /// The categorical predictor, by its place among them.
    pub factor: usize,
    /// Each interval's own confidence.
    pub confidence: Option<f64>,
    pub pairs: Vec<TukeyPair>,
    /// Each level's letters; levels that share a letter are not significantly different.
    pub grouping: Option<Vec<String>>,
}

pub(crate) fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// A column of the design matrix: its term (none for the constant), the levels of the term's
/// categorical predictors, and its continuous predictors.
pub(crate) struct Column {
    pub(crate) term: Option<usize>,
    pub(crate) levels: Vec<usize>,
    pub(crate) continuous: Vec<usize>,
    pub(crate) categorical: Vec<usize>,
}

/// x·A⁻¹·x for a small symmetric A, by Gaussian elimination with partial pivoting in
/// double-double.
pub(crate) fn quadratic_form(a: &[Vec<f64>], x: &[f64]) -> f64 {
    let k = x.len();
    let mut m: Vec<Vec<Dd>> = (0..k).map(|i| a[i].iter().map(|&v| Dd::new(v)).chain([Dd::new(x[i])]).collect()).collect();
    for col in 0..k {
        let pivot = (col..k).max_by(|&i, &j| m[i][col].hi.abs().total_cmp(&m[j][col].hi.abs())).unwrap_or(col);
        m.swap(col, pivot);
        if m[col][col].hi == 0.0 {
            return f64::NAN;
        }
        let (above, below) = m.split_at_mut(col + 1);
        let pivot_row = &above[col];
        for row in below {
            let factor = row[col] / pivot_row[col];
            for (value, &top) in row.iter_mut().zip(pivot_row).skip(col) {
                *value = *value - factor * top;
            }
        }
    }
    let mut solution = vec![Dd::ZERO; k];
    for i in (0..k).rev() {
        let s = sum((i + 1..k).map(|j| m[i][j] * solution[j]));
        solution[i] = (m[i][k] - s) / m[i][i];
    }
    sum(x.iter().zip(&solution).map(|(&b, &c)| Dd::new(b) * c)).to_f64()
}

/// The weighted spread Σw(v − v̄_w)² of a column, in double-double.
pub(crate) fn spread(values: &[Dd], weights: &[Dd], total: Dd) -> Dd {
    let mean = sum(values.iter().zip(weights).map(|(v, w)| *v * *w)) / total;
    sum(values.iter().zip(weights).map(|(v, w)| *w * (*v - mean).square()))
}

/// The data every model is fitted to: the rows of weight above 0, the response and the continuous
/// predictors past 2^±128 in units of a power of two.
pub(crate) struct Prepared<'a> {
    input: &'a FitRegressionInput,
    c: usize,
    n: usize,
    rows: Vec<usize>,
    y: Vec<f64>,
    weights: Option<Vec<f64>>,
    codes: Vec<Vec<usize>>,
    sy: i32,
    /// Each continuous predictor's power-of-two scale.
    pub(crate) shifts: Vec<i32>,
    pub(crate) x: Vec<Vec<f64>>,
    /// The response in its units of a power of two.
    ys: Vec<f64>,
    row_weights: Vec<Dd>,
    total_weight: Dd,
    /// The general linear model's comparisons with a control, if any.
    control: Option<Control>,
}

/// A model fitted: its columns, their least squares and the error.
struct Solved {
    columns: Vec<Column>,
    values: Vec<Vec<Dd>>,
    fit: LeastSquares,
    p: usize,
    sse: f64,
    mse: f64,
    s: f64,
    df_error: f64,
    inverse: Vec<Vec<f64>>,
}

/// What a model's fit says of it: R² and its kin, PRESS and the information criteria.
struct Criteria {
    r_squared: Option<f64>,
    r_squared_adj: Option<f64>,
    r_squared_pred: Option<f64>,
    press: Option<f64>,
    aicc: Option<f64>,
    bic: Option<f64>,
}

/// A model as a step of the selection sees it.
struct Summary {
    p: usize,
    sse: f64,
    s: f64,
    tests: Vec<Option<f64>>,
    criteria: Criteria,
}

/// A term's parts: the predictor of its square, the two predictors of a product.
fn parts(term: &[usize]) -> Vec<Vec<usize>> {
    match term {
        [a, b] if a == b => vec![vec![*a]],
        [a, b] => vec![vec![*a], vec![*b]],
        _ => Vec::new(),
    }
}

/// Terms chosen step by step, with the S, AICc and BIC of the model the steps start from.
pub(crate) struct Chosen {
    pub output: SelectionOutput,
    pub model: Vec<usize>,
    pub start_s: Option<f64>,
    pub start_aicc: Option<f64>,
    pub start_bic: Option<f64>,
}

impl<'a> Prepared<'a> {
    pub(crate) fn new(input: &'a FitRegressionInput) -> Self {
        let all = input.y.len();
        let used: Vec<usize> = (0..all).filter(|&i| input.weights.as_ref().is_none_or(|w| w[i] > 0.0)).collect();
        let n = used.len();
        let rows = used.iter().map(|&i| input.rows.get(i).copied().unwrap_or(i + 1)).collect();
        let y: Vec<f64> = used.iter().map(|&i| input.y[i]).collect();
        let weights: Option<Vec<f64>> = input.weights.as_ref().map(|w| used.iter().map(|&i| w[i]).collect());
        let codes = input.categorical.iter().map(|cat| used.iter().map(|&i| cat.codes[i]).collect()).collect();
        let sy = unit_shift(&y);
        let shifts: Vec<i32> = input.continuous.iter().map(|col| unit_shift(used.iter().map(|&i| &col[i]))).collect();
        let x = input.continuous.iter().zip(&shifts).map(|(col, &s)| used.iter().map(|&i| ldexp(col[i], s)).collect()).collect();
        let ys = y.iter().map(|v| ldexp(*v, sy)).collect();
        let row_weights: Vec<Dd> = match &weights {
            Some(w) => w.iter().map(|&v| Dd::new(v)).collect(),
            None => vec![Dd::ONE; n],
        };
        let total_weight = sum(row_weights.iter().copied());
        Prepared {
            input,
            c: input.continuous.len(),
            n,
            rows,
            y,
            weights,
            codes,
            sy,
            shifts,
            x,
            ys,
            row_weights,
            total_weight,
            control: None,
        }
    }

    /// A column's categorical factor at these levels of the categorical predictors.
    fn sign(&self, column: &Column, level_of: impl Fn(usize) -> usize) -> f64 {
        column.categorical.iter().zip(&column.levels).fold(1.0, |acc, (&cat, &level)| {
            acc * coded(self.input.effects, self.input.categorical[cat].levels.len(), level, level_of(cat))
        })
    }

    /// The categorical predictors' numbers of levels in the general linear model's coding.
    pub(crate) fn counts(&self) -> Option<Vec<usize>> {
        self.input.effects.then(|| self.input.categorical.iter().map(|cat| cat.levels.len()).collect())
    }

    fn w_of(&self, i: usize) -> f64 {
        self.weights.as_ref().map_or(1.0, |w| w[i])
    }

    /// The columns of the design matrix of the model of these terms (by their places among the
    /// terms given), each continuous predictor in its units of a power of two.
    pub(crate) fn design(&self, model: &[usize]) -> Result<(Vec<Column>, Vec<Vec<Dd>>), EngineError> {
        let (c, n, input) = (self.c, self.n, self.input);
        let mut columns = vec![Column { term: None, levels: Vec::new(), continuous: Vec::new(), categorical: Vec::new() }];
        for &t in model {
            let term = &input.terms[t];
            let continuous: Vec<usize> = term.iter().copied().filter(|&f| f < c).collect();
            let categorical: Vec<usize> = term.iter().filter(|&&f| f >= c).map(|&f| f - c).collect();
            let mut combos: Vec<Vec<usize>> = vec![Vec::new()];
            for &cat in &categorical {
                combos = combos
                    .into_iter()
                    .flat_map(|prefix| {
                        let count = input.categorical[cat].levels.len();
                        // The general linear model's columns are every level but the last; the
                        // indicators', every level but the first.
                        let levels = if input.effects { 0..count - 1 } else { 1..count };
                        levels.map(move |l| [prefix.clone(), vec![l]].concat())
                    })
                    .collect();
                if combos.len() > MOST_COLUMNS {
                    break;
                }
            }
            for levels in combos {
                columns.push(Column { term: Some(t), levels, continuous: continuous.clone(), categorical: categorical.clone() });
            }
            if columns.len() > MOST_COLUMNS {
                return Err(EngineError::new(format!("The model has more than {MOST_COLUMNS} coefficients.")));
            }
        }
        let values: Vec<Vec<Dd>> = columns
            .iter()
            .map(|column| {
                (0..n)
                    .map(|i| {
                        let sign = self.sign(column, |cat| self.codes[cat][i]);
                        if sign == 0.0 {
                            return Dd::ZERO;
                        }
                        column.continuous.iter().fold(Dd::new(sign), |acc, &f| acc * Dd::new(self.x[f][i]))
                    })
                    .collect()
            })
            .collect();
        Ok((columns, values))
    }

    /// The least squares of the model of these terms (by their places among the terms given).
    fn solve(&self, model: &[usize]) -> Result<Solved, EngineError> {
        let n = self.n;
        let (columns, values) = self.design(model)?;
        let mut fit = least_squares(&values, &self.ys, self.weights.as_deref());
        // A flat response is its own constant exactly: every other coefficient is 0, not rounding,
        // and nothing is left to explain (a weighted mean of equal values can round off them).
        if let Some(&level) = self.ys.first()
            && self.ys.iter().all(|&v| v == level)
        {
            fit.sst = 0.0;
            fit.sse = 0.0;
            for (j, b) in fit.coefficients.iter_mut().enumerate() {
                *b = if j == 0 { level } else { 0.0 };
            }
            fit.sequential.iter_mut().for_each(|ss| *ss = 0.0);
            fit.fitted.iter_mut().for_each(|f| *f = level);
            fit.residuals.iter_mut().for_each(|r| *r = 0.0);
        }
        let p = fit.rank;
        if p <= 1 && !model.is_empty() {
            return Err(EngineError::new("None of the terms can be estimated from these data."));
        }
        if n <= p {
            return Err(EngineError::new(format!("A model with {p} coefficients needs at least {} rows.", p + 1)));
        }
        // A flat response leaves no error at all.
        let sse = self.on_curve(fit.sse, fit.sst);
        let df_error = (n - p) as f64;
        let mse = sse / df_error;
        let inverse = fit.inverse();
        Ok(Solved { columns, values, fit, p, sse, mse, s: mse.sqrt(), df_error, inverse })
    }

    /// An error within (8ε)² of the total is the doubles' rounding of an exact fit, and 0.
    fn on_curve(&self, sse: f64, sst: f64) -> f64 {
        if sse <= ROUNDING * sst || sst == 0.0 { 0.0 } else { sse }
    }

    fn squares(&self, v: f64) -> Option<f64> {
        finite(ldexp(v, -2 * self.sy))
    }

    /// The F test of a sum of squares on its degrees of freedom against the error.
    fn test(&self, solved: &Solved, df: usize, ss: f64) -> AnovaLine {
        if df == 0 {
            return AnovaLine { df: 0.0, ss: None, ms: None, f: None, p: None };
        }
        let ms = ss / df as f64;
        let f = (solved.mse > 0.0).then(|| ms / solved.mse).and_then(finite);
        AnovaLine { df: df as f64, ss: self.squares(ss), ms: self.squares(ms), f, p: f.map(|f| f_sf(f, df as f64, solved.df_error)) }
    }

    /// Each term's adjusted test: what the error would grow by without its columns.
    fn term_tests(&self, solved: &Solved, model: &[usize]) -> Vec<AnovaLine> {
        model
            .iter()
            .map(|&t| {
                let own: Vec<usize> =
                    (0..solved.columns.len()).filter(|&j| solved.columns[j].term == Some(t) && !solved.fit.aliased[j]).collect();
                if own.is_empty() {
                    return self.test(solved, 0, 0.0);
                }
                // A flat response explains nothing: its coefficients are exactly 0 (set in `solve`).
                let ss = if solved.fit.sst == 0.0 { 0.0 } else { solved.fit.adjusted_ss(&own).max(0.0) };
                self.test(solved, own.len(), ss)
            })
            .collect()
    }

    /// R², R²(adj), PRESS, R²(pred), AICc and BIC.
    fn criteria(&self, solved: &Solved) -> Criteria {
        let (n, p, sst, sse) = (self.n, solved.p, solved.fit.sst, solved.sse);
        let (r_squared, r_squared_adj) =
            if sst > 0.0 { (Some(1.0 - sse / sst), Some(1.0 - solved.mse / (sst / (n - 1) as f64))) } else { (None, None) };
        let fixed = solved.fit.unleveraged.iter().any(|rest| *rest <= LEVERAGE_ONE);
        let press_scaled = (!fixed).then(|| {
            if sse == 0.0 {
                0.0
            } else {
                (0..n).map(|i| self.w_of(i) * (solved.fit.residuals[i] / solved.fit.unleveraged[i]).powi(2)).sum::<f64>()
            }
        });
        let r_squared_pred = press_scaled.filter(|_| sst > 0.0).map(|press| 1.0 - press / sst);
        let press = press_scaled.and_then(|v| self.squares(v));
        let (aicc, bic) = if sse > 0.0 {
            let nf = n as f64;
            let log_weights: f64 = self.weights.as_ref().map_or(0.0, |w| w.iter().map(|v| v.ln()).sum());
            let log_sse = sse.ln() - 2.0 * self.sy as f64 * std::f64::consts::LN_2;
            let minus_two_log_l = nf * (log_sse - nf.ln()) + nf + nf * (2.0 * std::f64::consts::PI).ln() - log_weights;
            let q = (p + 1) as f64;
            let aicc = (n > p + 2).then(|| minus_two_log_l + 2.0 * q + 2.0 * q * (q + 1.0) / (nf - p as f64 - 2.0));
            (aicc.and_then(finite), finite(minus_two_log_l + q * nf.ln()))
        } else {
            (None, None)
        };
        Criteria { r_squared, r_squared_adj, r_squared_pred, press, aicc, bic }
    }

    fn summary(&self, model: &[usize]) -> Result<Summary, EngineError> {
        let solved = self.solve(model)?;
        let tests = self.term_tests(&solved, model).iter().map(|line| line.p).collect();
        Ok(Summary { p: solved.p, sse: solved.sse, s: solved.s, tests, criteria: self.criteria(&solved) })
    }

    /// Chooses the terms step by step, as the selection says.
    fn select(&self, selection: &Selection) -> Result<(SelectionOutput, Vec<usize>), EngineError> {
        let terms = &self.input.terms;
        let all = terms.len();
        let method = selection.method.as_str();
        let (enter, remove) = match method {
            "stepwise" => (Some(0.15), Some(0.15)),
            "forward" => (Some(0.25), None),
            "backward" => (None, Some(0.1)),
            "forwardAicc" | "forwardBic" => (None, None),
            _ => return Err(EngineError::new("The selection must be stepwise, forward, backward or forward by AICc or BIC.")),
        };
        let alpha_enter = enter.map(|d| selection.alpha_enter.unwrap_or(d));
        let alpha_remove = remove.map(|d| selection.alpha_remove.unwrap_or(d));
        if alpha_enter.iter().chain(&alpha_remove).any(|a| !(*a > 0.0 && *a <= 1.0)) {
            return Err(EngineError::new("The alphas to enter and to remove must be above 0 and at most 1."));
        }
        if let (Some(a), Some(r)) = (alpha_enter, alpha_remove)
            && a > r
        {
            return Err(EngineError::new("The alpha to enter must be at most the alpha to remove."));
        }
        let criterion = |s: &Summary| match method {
            "forwardAicc" => s.criteria.aicc,
            _ => s.criteria.bic,
        };
        let information = matches!(method, "forwardAicc" | "forwardBic");

        // Each term's parts among the terms given, which a hierarchical model holds before it.
        let sorted: Vec<Vec<usize>> = terms
            .iter()
            .map(|t| {
                let mut t = t.clone();
                t.sort_unstable();
                t
            })
            .collect();
        let held: Vec<Vec<usize>> =
            sorted.iter().map(|t| parts(t).iter().filter_map(|part| sorted.iter().position(|u| u == part)).collect()).collect();
        let hierarchy = selection.hierarchical;
        let may_enter = |t: usize, model: &[usize]| !hierarchy || held[t].iter().all(|u| model.contains(u));
        let may_leave =
            |t: usize, model: &[usize]| !selection.keep.contains(&t) && (!hierarchy || !model.iter().any(|&u| held[u].contains(&t)));

        // Mallows' Cp against the model of every candidate.
        let full_model: Vec<usize> = (0..all).collect();
        let mse_full = self.summary(&full_model).ok().filter(|f| f.sse > 0.0).map(|f| f.sse / (self.n - f.p) as f64);
        let n = self.n as f64;
        let step = |action: Option<&str>, term: Option<usize>, p: Option<f64>, model: &[usize], s: &Summary| Step {
            action: action.map(str::to_owned),
            term,
            p,
            model: model.to_vec(),
            tests: s.tests.clone(),
            s: finite(ldexp(s.s, -self.sy)),
            r_squared: s.criteria.r_squared,
            r_squared_adj: s.criteria.r_squared_adj,
            r_squared_pred: s.criteria.r_squared_pred,
            cp: mse_full.and_then(|m| finite(s.sse / m - n + 2.0 * s.p as f64)),
            aicc: s.criteria.aicc,
            bic: s.criteria.bic,
        };

        let mut model: Vec<usize> = if method == "backward" { full_model.clone() } else { selection.keep.clone() };
        let mut current = self.summary(&model)?;
        let mut steps = Vec::new();
        if method == "backward" {
            if current.tests.iter().all(Option::is_none) {
                return Err(EngineError::new("Backward elimination needs the model of every term to leave an error to test them against."));
            }
            steps.push(step(None, None, None, &model, &current));
        }
        let mut seen = vec![model.clone()];
        let (mut best, mut stale) = (f64::INFINITY, 0);
        while steps.len() <= 4 * all + 4 {
            // The term that tests weakest leaves when its p-value is above the alpha to remove.
            if let Some(alpha) = alpha_remove {
                let mut worst: Option<(usize, f64)> = None;
                for (place, &t) in model.iter().enumerate() {
                    if let Some(p) = current.tests[place]
                        && may_leave(t, &model)
                        && worst.is_none_or(|(_, w)| p > w * (1.0 + TIED))
                    {
                        worst = Some((t, p));
                    }
                }
                if let Some((t, p)) = worst
                    && p > alpha
                {
                    model.retain(|&u| u != t);
                    current = self.summary(&model)?;
                    seen.push(model.clone());
                    steps.push(step(Some("remove"), Some(t), Some(p), &model, &current));
                    continue;
                }
            }
            if method == "backward" {
                break;
            }
            // The term that tests strongest enters when its p-value is at most the alpha to enter.
            let mut strongest: Option<(usize, f64, Vec<usize>, Summary)> = None;
            for t in (0..all).filter(|t| !model.contains(t) && may_enter(*t, &model)) {
                let mut trial = model.clone();
                trial.push(t);
                trial.sort_unstable();
                let Ok(summary) = self.summary(&trial) else { continue };
                // An aliased term adds nothing: at best it would take the place of a term after it.
                if summary.p <= current.p {
                    continue;
                }
                let place = trial.iter().position(|&u| u == t).unwrap_or(0);
                // A term that leaves no error at all explains everything left: its p-value is 0.
                let tested = summary.tests[place].or_else(|| (summary.sse == 0.0 && current.sse > 0.0).then_some(0.0));
                if let Some(p) = tested
                    && strongest.as_ref().is_none_or(|(_, w, _, _)| p < *w * (1.0 - TIED))
                {
                    strongest = Some((t, p, trial, summary));
                }
            }
            let Some((t, p, trial, summary)) = strongest else { break };
            if !(information || alpha_enter.is_some_and(|a| p <= a)) || seen.contains(&trial) {
                break;
            }
            model = trial;
            current = summary;
            seen.push(model.clone());
            steps.push(step(Some("enter"), Some(t), Some(p), &model, &current));
            if information {
                // Without the hierarchy, the search stops after 8 steps that do not improve the criterion.
                match criterion(&current) {
                    Some(value) if value < best => (best, stale) = (value, 0),
                    _ => stale += 1,
                }
                if !hierarchy && stale >= 8 {
                    break;
                }
            }
        }

        let chosen = if information {
            let mut chosen: Option<(usize, f64)> = None;
            for (i, s) in steps.iter().enumerate() {
                let value = if method == "forwardAicc" { s.aicc } else { s.bic };
                if let Some(value) = value
                    && chosen.is_none_or(|(_, c)| value < c)
                {
                    chosen = Some((i, value));
                }
            }
            let Some((i, _)) = chosen else {
                return Err(EngineError::new(if method == "forwardAicc" {
                    "No step's model leaves enough rows for AICc."
                } else {
                    "No step's model leaves an error for BIC."
                }));
            };
            model = steps[i].model.clone();
            Some(i)
        } else {
            steps.len().checked_sub(1)
        };
        let output =
            SelectionOutput { method: selection.method.clone(), alpha_enter, alpha_remove, hierarchical: hierarchy, steps, chosen };
        Ok((output, model))
    }

    /// The selection, the terms chosen, and the AICc and BIC of the terms kept in every model alone
    /// (`screening.rs`).
    pub(crate) fn choose(&self, selection: &Selection) -> Result<Chosen, EngineError> {
        let (output, model) = self.select(selection)?;
        let start = self.summary(&selection.keep)?;
        Ok(Chosen {
            output,
            model,
            start_s: finite(ldexp(start.s, -self.sy)),
            start_aicc: start.criteria.aicc,
            start_bic: start.criteria.bic,
        })
    }

    /// The terms that add nothing to those before them, so the model of every term cannot estimate them.
    pub(crate) fn aliased(&self) -> Result<Vec<usize>, EngineError> {
        let every: Vec<usize> = (0..self.input.terms.len()).collect();
        let solved = self.solve(&every)?;
        let estimated =
            |t: &usize| solved.columns.iter().zip(&solved.fit.aliased).any(|(column, aliased)| column.term == Some(*t) && !aliased);
        Ok(every.into_iter().filter(|t| !estimated(t)).collect())
    }

    /// The equations, one for each combination of the levels of the categorical predictors among
    /// the predictors in the model (`in_model`), from each column's coefficient in the predictors'
    /// own units (none when aliased).
    pub(crate) fn equations(&self, in_model: &[usize], columns: &[Column], raw: &[Option<f64>]) -> Vec<Equation> {
        let (c, input) = (self.c, self.input);
        let k = input.categorical.len();
        let present: Vec<usize> = (0..k).filter(|cat| in_model.contains(&(c + cat))).collect();
        let combos: usize = present.iter().map(|&cat| input.categorical[cat].levels.len()).product();
        let mut equations = Vec::new();
        if combos > MOST_EQUATIONS {
            return equations;
        }
        let mut monomials: Vec<Vec<usize>> = Vec::new();
        let monomial_of: Vec<usize> = columns
            .iter()
            .map(|column| {
                let mut mono = column.continuous.clone();
                mono.sort_unstable();
                monomials.iter().position(|m| *m == mono).unwrap_or_else(|| {
                    monomials.push(mono);
                    monomials.len() - 1
                })
            })
            .collect();
        for combo in 0..combos {
            let mut levels = vec![None; k];
            let mut rest = combo;
            for &cat in present.iter().rev() {
                let count = input.categorical[cat].levels.len();
                levels[cat] = Some(rest % count);
                rest /= count;
            }
            let mut parts: Vec<Vec<Dd>> = vec![Vec::new(); monomials.len()];
            for (j, column) in columns.iter().enumerate() {
                let sign = self.sign(column, |cat| levels[cat].unwrap_or(usize::MAX));
                if let (true, Some(b)) = (sign != 0.0, raw[j]) {
                    parts[monomial_of[j]].push(Dd::new(sign * b));
                }
            }
            let terms = monomials
                .iter()
                .zip(parts)
                .map(|(mono, part)| EquationTerm { monomial: mono.clone(), coef: finite(sum(part).to_f64()) })
                .collect();
            equations.push(Equation { levels, terms });
        }
        equations
    }

    /// The full report of the model of these terms.
    fn output(&self, model: &[usize]) -> Result<FitRegressionOutput, EngineError> {
        let (c, n, input) = (self.c, self.n, self.input);
        let solved = self.solve(model)?;
        let (p, sse, mse, s) = (solved.p, solved.sse, solved.mse, solved.s);
        let (fit, columns, inverse) = (&solved.fit, &solved.columns, &solved.inverse);

        // The coefficients.
        let coefficients = columns
            .iter()
            .enumerate()
            .map(|(j, column)| {
                if fit.aliased[j] {
                    return Coefficient {
                        term: column.term,
                        levels: column.levels.clone(),
                        coef: None,
                        se: None,
                        t: None,
                        p: None,
                        vif: None,
                        aliased: true,
                    };
                }
                let b = fit.coefficients[j];
                let se = s * inverse[j][j].sqrt();
                let shift = column.continuous.iter().map(|&f| self.shifts[f]).sum::<i32>() - self.sy;
                let t = (se > 0.0).then(|| b / se).and_then(finite);
                let vif = (j > 0)
                    .then(|| inverse[j][j] * spread(&solved.values[j], &self.row_weights, self.total_weight).to_f64())
                    .and_then(finite);
                Coefficient {
                    term: column.term,
                    levels: column.levels.clone(),
                    coef: finite(ldexp(b, shift)),
                    se: finite(ldexp(se, shift)),
                    t,
                    p: t.map(|t| t_two_sided(t, solved.df_error)),
                    vif,
                    aliased: false,
                }
            })
            .collect();

        // The analysis of variance.
        let ss_regression: f64 = fit.sequential[1..].iter().sum();
        let regression = self.test(&solved, p - 1, ss_regression);
        let terms = self.term_tests(&solved, model);
        let error = AnovaLine { df: solved.df_error, ss: self.squares(sse), ms: self.squares(mse), f: None, p: None };
        let total = AnovaLine { df: (n - 1) as f64, ss: self.squares(fit.sst), ms: None, f: None, p: None };

        // Lack of fit, from the rows that share every predictor's value.
        let mut in_model: Vec<usize> = model.iter().flat_map(|&t| input.terms[t].iter().copied()).collect();
        in_model.sort_unstable();
        in_model.dedup();
        let mut settings: HashMap<Vec<u64>, Vec<usize>> = HashMap::new();
        for i in 0..n {
            let key = in_model.iter().map(|&f| if f < c { (self.x[f][i] + 0.0).to_bits() } else { self.codes[f - c][i] as u64 }).collect();
            settings.entry(key).or_default().push(i);
        }
        let m = settings.len();
        let (lack_of_fit, pure_error) = if n > m && m > p {
            let mut groups: Vec<&Vec<usize>> = settings.values().filter(|g| g.len() > 1).collect();
            groups.sort();
            let sspe = sum(groups.iter().map(|group| {
                let ys: Vec<Dd> = group.iter().map(|&i| Dd::new(self.ys[i])).collect();
                let ws: Vec<Dd> = group.iter().map(|&i| self.row_weights[i]).collect();
                spread(&ys, &ws, sum(ws.iter().copied()))
            }))
            .to_f64();
            let sspe = self.on_curve(sspe, fit.sst);
            let sslof = (sse - sspe).max(0.0);
            let (df_lof, df_pe) = ((m - p) as f64, (n - m) as f64);
            let mspe = sspe / df_pe;
            let f = (mspe > 0.0).then(|| (sslof / df_lof) / mspe).and_then(finite);
            (
                Some(AnovaLine {
                    df: df_lof,
                    ss: self.squares(sslof),
                    ms: self.squares(sslof / df_lof),
                    f,
                    p: f.map(|f| f_sf(f, df_lof, df_pe)),
                }),
                Some(AnovaLine { df: df_pe, ss: self.squares(sspe), ms: self.squares(mspe), f: None, p: None }),
            )
        } else {
            (None, None)
        };

        let criteria = self.criteria(&solved);

        // The equations, one for each combination of the levels of the categorical predictors in the model.
        let raw: Vec<Option<f64>> = columns
            .iter()
            .enumerate()
            .map(|(j, column)| {
                (!fit.aliased[j])
                    .then(|| ldexp(fit.coefficients[j], column.continuous.iter().map(|&f| self.shifts[f]).sum::<i32>() - self.sy))
            })
            .collect();
        let equations = self.equations(&in_model, columns, &raw);

        // Each row's standardized residual, and the unusual rows.
        let standardized: Vec<Option<f64>> = (0..n)
            .map(|i| {
                let h = fit.leverage[i];
                (s > 0.0 && 1.0 - h > LEVERAGE_ONE)
                    .then(|| self.w_of(i).sqrt() * fit.residuals[i] / (s * (1.0 - h).sqrt()))
                    .and_then(finite)
            })
            .collect();
        let high_leverage = (3.0 * p as f64 / n as f64).min(0.99);
        let back = |v: f64| finite(ldexp(v, -self.sy));
        let mut unusual = Vec::new();
        for (i, &standardized) in standardized.iter().enumerate() {
            let large_residual = standardized.is_some_and(|r| r.abs() > 2.0);
            let unusual_x = fit.leverage[i] > high_leverage;
            if large_residual || unusual_x {
                unusual.push(Unusual {
                    row: self.rows[i],
                    y: self.y[i],
                    fit: back(fit.fitted[i]),
                    residual: back(fit.residuals[i]),
                    standardized,
                    large_residual,
                    unusual_x,
                });
            }
        }

        // The general linear model's fitted means and Tukey's comparisons of them.
        let means = (input.means || input.comparisons || self.control.is_some()).then(|| self.fitted_means(&solved, model)).flatten();
        let comparisons = input.comparisons.then(|| means.as_ref().map(|(means, rows)| self.tukey(&solved, means, rows))).flatten();
        let dunnett = self.control.and_then(|control| self.with_control(&solved, control, &means.as_ref()?.1, &means.as_ref()?.0));
        let means = if input.means { means } else { None };

        Ok(FitRegressionOutput {
            n,
            rank: p,
            model: model.to_vec(),
            coefficients,
            s: finite(ldexp(s, -self.sy)),
            r_squared: criteria.r_squared,
            r_squared_adj: criteria.r_squared_adj,
            r_squared_pred: criteria.r_squared_pred,
            press: criteria.press,
            aicc: criteria.aicc,
            bic: criteria.bic,
            regression,
            terms,
            error,
            lack_of_fit,
            pure_error,
            total,
            equations,
            fits: fit.fitted.iter().map(|v| back(*v)).collect(),
            residuals: fit.residuals.iter().map(|v| back(*v)).collect(),
            standardized,
            leverage: fit.leverage.clone(),
            unusual,
            selection: None,
            predictions: self.predictions(&solved),
            sequential: input.effects.then(|| self.sequential_tests(&solved, model)),
            means: means.map(|(means, _)| means),
            comparisons,
            dunnett,
        })
    }

    /// Each term's sequential test: what its columns add after the terms before it.
    fn sequential_tests(&self, solved: &Solved, model: &[usize]) -> Vec<AnovaLine> {
        model
            .iter()
            .map(|&t| {
                let own: Vec<usize> =
                    (0..solved.columns.len()).filter(|&j| solved.columns[j].term == Some(t) && !solved.fit.aliased[j]).collect();
                let ss = sum(own.iter().map(|&j| Dd::new(solved.fit.sequential[j]))).to_f64();
                self.test(solved, own.len(), ss)
            })
            .collect()
    }

    /// The design row of the fitted mean at these levels of a term's categorical predictors (by
    /// their places among them): the other categorical predictors' columns 0, their levels' average
    /// in the general linear model's coding, and the continuous predictors at their means.
    pub(crate) fn mean_row(&self, columns: &[Column], factors: &[usize], levels: &[usize], centers: &[Dd]) -> Vec<Dd> {
        columns
            .iter()
            .map(|column| {
                let sign = column.categorical.iter().zip(&column.levels).fold(1.0, |acc, (&cat, &level)| {
                    acc * factors
                        .iter()
                        .position(|&f| f == cat)
                        .map_or(0.0, |place| coded(self.input.effects, self.input.categorical[cat].levels.len(), level, levels[place]))
                });
                if sign == 0.0 {
                    return Dd::ZERO;
                }
                column.continuous.iter().fold(Dd::new(sign), |acc, &f| acc * centers[f])
            })
            .collect()
    }

    /// The fitted means of each term of categorical predictors only, with each one's design row
    /// (kept for the comparisons); none when a column is aliased, since the means are then not
    /// estimable.
    #[allow(clippy::type_complexity)]
    fn fitted_means(&self, solved: &Solved, model: &[usize]) -> Option<(Vec<TermMeans>, Vec<Vec<Vec<Dd>>>)> {
        let (c, input, fit) = (self.c, self.input, &solved.fit);
        if fit.aliased.iter().any(|&a| a) {
            return None;
        }
        let nf = Dd::new(self.n as f64);
        let centers: Vec<Dd> = self.x.iter().map(|col| sum(col.iter().map(|&v| Dd::new(v))) / nf).collect();
        let t = t_quantile(1.0 - (1.0 - input.level) / 2.0, solved.df_error);
        let back = |v: f64| finite(ldexp(v, -self.sy));
        let mut all = Vec::new();
        let mut rows = Vec::new();
        for &term in model {
            let predictors = &input.terms[term];
            if predictors.iter().any(|&f| f < c) {
                continue;
            }
            let factors: Vec<usize> = predictors.iter().map(|&f| f - c).collect();
            let counts: Vec<usize> = factors.iter().map(|&cat| input.categorical[cat].levels.len()).collect();
            let combos: usize = counts.iter().product();
            if combos > MOST_COLUMNS {
                continue;
            }
            let mut means = Vec::with_capacity(combos);
            let mut term_rows = Vec::with_capacity(combos);
            for combo in 0..combos {
                let mut levels = vec![0; factors.len()];
                let mut rest = combo;
                for (place, &count) in counts.iter().enumerate().rev() {
                    levels[place] = rest % count;
                    rest /= count;
                }
                let row = self.mean_row(&solved.columns, &factors, &levels, &centers);
                let (mean, h) = fit.predict(&row);
                let mean = if fit.sst == 0.0 { fit.coefficients[0] } else { mean };
                let se = solved.s * h.max(0.0).sqrt();
                means.push(FittedMean { levels, mean: back(mean), se: back(se), lower: back(mean - t * se), upper: back(mean + t * se) });
                term_rows.push(row);
            }
            all.push(TermMeans { term, means });
            rows.push(term_rows);
        }
        Some((all, rows))
    }

    /// Tukey's comparisons of each categorical predictor alone in the model, from its fitted means.
    fn tukey(&self, solved: &Solved, means: &[TermMeans], rows: &[Vec<Vec<Dd>>]) -> Vec<TukeyComparison> {
        let (c, input, fit) = (self.c, self.input, &solved.fit);
        let alpha = 1.0 - input.level;
        let nu = solved.df_error;
        let root2 = std::f64::consts::SQRT_2;
        let back = |v: f64| finite(ldexp(v, -self.sy));
        let mut out = Vec::new();
        for (term_means, term_rows) in means.iter().zip(rows) {
            let predictors = &input.terms[term_means.term];
            if predictors.len() != 1 {
                continue;
            }
            let factor = predictors[0] - c;
            let k = term_rows.len();
            let range = UpperRange::new(k as f64);
            let usable = solved.s > 0.0 && nu > 0.0;
            let q = if usable { range.isf(alpha, nu) } else { f64::NAN };
            let confidence = finite(1.0 - t_two_sided(q / root2, nu));
            let mut pairs = Vec::new();
            let mut tested = Vec::new();
            for a in 0..k {
                for b in a + 1..k {
                    let contrast: Vec<Dd> = term_rows[b].iter().zip(&term_rows[a]).map(|(&x, &y)| x - y).collect();
                    let (diff, h) = fit.predict(&contrast);
                    let diff = if fit.sst == 0.0 { 0.0 } else { diff };
                    let se = solved.s * h.max(0.0).sqrt();
                    let t = (usable && se > 0.0).then(|| diff / se).and_then(finite);
                    let p = t.map(|t| range.sf(t.abs() * root2, nu));
                    let half = q * se / root2;
                    if let Some(p) = p {
                        tested.push((a, b, p));
                    }
                    pairs.push(TukeyPair {
                        i: a,
                        j: b,
                        diff: back(diff),
                        se: back(se),
                        lower: if usable { back(diff - half) } else { None },
                        upper: if usable { back(diff + half) } else { None },
                        t,
                        p,
                    });
                }
            }
            let centers: Vec<f64> = term_means.means.iter().map(|m| m.mean.unwrap_or(f64::NAN)).collect();
            let grouping = (tested.len() == pairs.len() && centers.iter().all(|m| m.is_finite()))
                .then(|| grouping(&centers, &tested, alpha))
                .flatten();
            out.push(TukeyComparison { term: term_means.term, factor, confidence, pairs, grouping });
        }
        out
    }

    /// The predictions at the new settings, if any.
    fn predictions(&self, solved: &Solved) -> Option<Vec<Prediction>> {
        let predict = self.input.predict.as_ref()?;
        let fit = &solved.fit;
        let plain = Reach::new(&solved.values, self.weights.is_none().then_some(fit));
        let t = t_quantile(1.0 - (1.0 - self.input.level) / 2.0, solved.df_error);
        let back = |v: f64| finite(ldexp(v, -self.sy));
        self.at_settings(solved, |i, value, h| {
            let se = solved.s * h.sqrt();
            let wide = solved.s * (1.0 + h).sqrt();
            Prediction {
                row: predict.place(i),
                fit: back(value),
                se: back(se),
                lower: back(value - t * se),
                upper: back(value + t * se),
                pi_lower: back(value - t * wide),
                pi_upper: back(value + t * wide),
                beyond: plain.beyond(&predict.row(i, &solved.columns, &self.shifts, self.counts().as_deref())),
            }
        })
    }

    /// Each new setting's fit, in units of 2^-sy, and its leverage, given to `make`.
    fn at_settings<T>(&self, solved: &Solved, make: impl Fn(usize, f64, f64) -> T) -> Option<Vec<T>> {
        let predict = self.input.predict.as_ref()?;
        let fit = &solved.fit;
        Some(
            (0..predict.len())
                .map(|i| {
                    let x = predict.row(i, &solved.columns, &self.shifts, self.counts().as_deref());
                    // The fit from the coefficients in double-double, as the QR solved them (a
                    // flat response is its own level), and xᵀ(XᵀWX)⁻¹x as ‖R⁻ᵀx‖²: no
                    // cancellation when the predictors sit far from 0.
                    let (at, h) = fit.predict(&x);
                    make(i, if fit.sst == 0.0 { fit.coefficients[0] } else { at }, h.max(0.0))
                })
                .collect(),
        )
    }
}

/// The checks every model's data and terms pass: as many values in every column, numbers, weights
/// of at least 0, categorical predictors of two levels or more, and terms that are predictors,
/// squares of continuous ones or products of two, each once.
pub(crate) fn check(input: &FitRegressionInput) -> Result<(), EngineError> {
    let all = input.y.len();
    let c = input.continuous.len();
    let k = input.categorical.len();
    if input.continuous.iter().any(|col| col.len() != all)
        || input.categorical.iter().any(|cat| cat.codes.len() != all)
        || (!input.rows.is_empty() && input.rows.len() != all)
        || input.weights.as_ref().is_some_and(|w| w.len() != all)
    {
        return Err(EngineError::new("The response and the predictors must have the same number of values."));
    }
    if input.y.iter().chain(input.continuous.iter().flatten()).any(|v| !v.is_finite()) {
        return Err(EngineError::new("The values must be numbers."));
    }
    if input.weights.as_ref().is_some_and(|w| w.iter().any(|v| !(v.is_finite() && *v >= 0.0))) {
        return Err(EngineError::new("The weights must be numbers of at least 0."));
    }
    // Weights past 1e±150 would carry the weighted sums of squares out of the doubles.
    if input.weights.as_ref().is_some_and(|w| w.iter().any(|&v| v > 0.0 && !(1e-150..=1e150).contains(&v))) {
        return Err(EngineError::new(
            "Each weight above 0 must lie between 1e-150 and 1e150: multiply them all by the same number to bring them there.",
        ));
    }
    for cat in &input.categorical {
        if cat.levels.len() < 2 {
            return Err(EngineError::new("A categorical predictor needs at least two levels."));
        }
        if cat.codes.iter().any(|&code| code >= cat.levels.len()) {
            return Err(EngineError::new("A categorical predictor's value is not one of its levels."));
        }
    }
    if input.terms.is_empty() {
        return Err(EngineError::new("The model needs at least one term."));
    }
    if input.effects && input.selection.is_some() {
        return Err(EngineError::new("The general linear model fits the terms given; it does not choose among them."));
    }
    if !(input.level > 0.0 && input.level < 1.0) {
        return Err(EngineError::new("The confidence level must be between 0 and 100%."));
    }
    if let Some(predict) = &input.predict {
        let levels: Vec<usize> = input.categorical.iter().map(|cat| cat.levels.len()).collect();
        predict.check(c, &levels)?;
    }
    let mut seen = Vec::new();
    for term in &input.terms {
        let mut sorted = term.clone();
        sorted.sort_unstable();
        let square = sorted.len() == 2 && sorted[0] == sorted[1];
        if input.effects {
            // The general linear model's terms cross up to MOST_ORDER different predictors.
            if sorted.is_empty()
                || sorted.len() > MOST_ORDER
                || sorted.iter().any(|&f| f >= c + k)
                || sorted.windows(2).any(|w| w[0] == w[1])
            {
                return Err(EngineError::new(format!("Each term crosses one to {MOST_ORDER} different predictors.")));
            }
        } else if sorted.is_empty() || sorted.len() > 2 || sorted.iter().any(|&f| f >= c + k) || (square && sorted[0] >= c) {
            return Err(EngineError::new("Each term is a predictor, a continuous predictor's square or a product of two predictors."));
        }
        if seen.contains(&sorted) {
            return Err(EngineError::new("A term is in the model twice."));
        }
        seen.push(sorted);
    }
    Ok(())
}

// P12: model comparison.

/// The number of coefficients the model of every term keeps, and its fits at the new settings
/// (`predict`), as the command gives them.
pub(crate) fn fits_at(input: &FitRegressionInput) -> Result<(usize, Vec<f64>), EngineError> {
    check(input)?;
    let prepared = Prepared::new(input);
    let solved = prepared.solve(&(0..input.terms.len()).collect::<Vec<_>>())?;
    let fits = prepared.at_settings(&solved, |_, value, _| ldexp(value, -prepared.sy));
    Ok((solved.p, fits.unwrap_or_default()))
}

pub fn fit_regression(input: &FitRegressionInput) -> Result<FitRegressionOutput, EngineError> {
    check(input)?;
    let prepared = Prepared::new(input);
    match &input.selection {
        None => prepared.output(&(0..input.terms.len()).collect::<Vec<_>>()),
        Some(selection) => {
            let (selection, model) = prepared.select(selection)?;
            let mut output = prepared.output(&model)?;
            output.selection = Some(selection);
            Ok(output)
        }
    }
}

/// The most free predictors best subsets fits every subset of (2¹⁵ − 1 models).
pub const MOST_FREE: usize = 15;

/// Stat › Regression › Best subsets: a response, the free predictors whose every subset is
/// fitted, the predictors in every model, and how many of the best models of each size to keep.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct BestSubsetsInput {
    pub y: Vec<f64>,
    pub free: Vec<Vec<f64>>,
    #[serde(default)]
    pub always: Vec<Vec<f64>>,
    /// How many models of each size to keep.
    pub best: usize,
    /// Each row's place in the worksheet (1, 2, … when left out).
    #[serde(default)]
    pub rows: Vec<usize>,
}

/// One of the best models of its size: its free predictors (by their places) and how well it fits.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Subset {
    pub size: usize,
    pub vars: Vec<usize>,
    /// The coefficients the model keeps, the constant among them.
    pub p: usize,
    pub r_squared: Option<f64>,
    pub r_squared_adj: Option<f64>,
    pub r_squared_pred: Option<f64>,
    pub cp: Option<f64>,
    pub s: Option<f64>,
    pub aicc: Option<f64>,
    pub bic: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BestSubsetsOutput {
    pub n: usize,
    /// The coefficients of the model of every predictor, whose error Mallows' Cp is measured by.
    pub full_p: usize,
    pub models: Vec<Subset>,
}

/// Every subset of the free predictors, with the predictors in every model, fitted by least
/// squares as Fit regression model fits them; for each number of free predictors, the `best`
/// models with the smallest error (the largest R²), ties in the order the subsets are taken (by
/// size, then as combinations in order). Mallows' Cp = SSE/MSE(every predictor) − n + 2p.
pub fn best_subsets(input: &BestSubsetsInput) -> Result<BestSubsetsOutput, EngineError> {
    let all = input.y.len();
    let (a, k) = (input.always.len(), input.free.len());
    if input.free.iter().chain(&input.always).any(|col| col.len() != all) || (!input.rows.is_empty() && input.rows.len() != all) {
        return Err(EngineError::new("The response and the predictors must have the same number of values."));
    }
    if input.y.iter().chain(input.free.iter().flatten()).chain(input.always.iter().flatten()).any(|v| !v.is_finite()) {
        return Err(EngineError::new("The values must be numbers."));
    }
    if k == 0 {
        return Err(EngineError::new("Best subsets needs at least one free predictor."));
    }
    if k > MOST_FREE {
        return Err(EngineError::new(format!("Best subsets takes at most {MOST_FREE} free predictors.")));
    }
    if input.best == 0 {
        return Err(EngineError::new("Keep at least one model of each size."));
    }
    let fit_input = FitRegressionInput {
        y: input.y.clone(),
        continuous: input.always.iter().chain(&input.free).cloned().collect(),
        categorical: Vec::new(),
        terms: (0..a + k).map(|f| vec![f]).collect(),
        weights: None,
        rows: input.rows.clone(),
        selection: None,
        predict: None,
        level: 0.95,
        effects: false,
        means: false,
        comparisons: false,
    };
    let prepared = Prepared::new(&fit_input);
    let n = prepared.n;
    let full = prepared.solve(&(0..a + k).collect::<Vec<_>>()).ok();
    let full_p = full.as_ref().map_or(0, |solved| solved.p);
    let mse_full = full.as_ref().filter(|solved| solved.sse > 0.0).map(|solved| solved.mse);
    // Each subset is ranked by its error from the centred cross-products, factored as LDLᵀ in
    // double-double with least_squares' rule for an aliased column (what is left of it after the
    // columns before it at most 1e-9 of its spread about its mean, or no room left for it); only
    // the models kept are fitted again by QR.
    let total = a + k;
    let count = Dd::new(n as f64);
    let centred = |values: &[f64]| -> Vec<Dd> {
        let mean = sum(values.iter().map(|&v| Dd::new(v))) / count;
        values.iter().map(|&v| Dd::new(v) - mean).collect()
    };
    let xc: Vec<Vec<Dd>> = prepared.x.iter().map(|col| centred(col)).collect();
    let yc = centred(&prepared.ys);
    let dot = |u: &[Dd], v: &[Dd]| sum(u.iter().zip(v).map(|(&p, &q)| p * q));
    let gram: Vec<Vec<Dd>> = (0..total).map(|i| (0..total).map(|j| dot(&xc[i], &xc[j])).collect()).collect();
    let cross: Vec<Dd> = xc.iter().map(|col| dot(col, &yc)).collect();
    let syy = dot(&yc, &yc).to_f64();
    let mut models = Vec::new();
    for size in 1..=k {
        // Every subset of this size, as combinations in order, ranked by its error to 12 digits.
        let mut fitted: Vec<(u64, usize, Vec<usize>)> = Vec::new();
        let mut vars: Vec<usize> = (0..size).collect();
        let mut index = 0;
        loop {
            let model: Vec<usize> = (0..a).chain(vars.iter().map(|&v| a + v)).collect();
            if let Some(sse) = subset_error(&gram, &cross, syy, &model, n) {
                let share = if syy > 0.0 { sse / syy } else { 0.0 };
                fitted.push(((share * 1e12).round() as u64, index, vars.clone()));
            }
            index += 1;
            // The next combination.
            let Some(i) = (0..size).rev().find(|&i| vars[i] < k - size + i) else { break };
            vars[i] += 1;
            for j in i + 1..size {
                vars[j] = vars[j - 1] + 1;
            }
        }
        fitted.sort_by_key(|(key, index, _)| (*key, *index));
        for (_, _, vars) in fitted.into_iter().take(input.best) {
            let model: Vec<usize> = (0..a).chain(vars.iter().map(|&v| a + v)).collect();
            let solved = prepared.solve(&model)?;
            let criteria = prepared.criteria(&solved);
            let cp = mse_full.and_then(|mse| finite(solved.sse / mse - n as f64 + 2.0 * solved.p as f64));
            models.push(Subset {
                size,
                vars,
                p: solved.p,
                r_squared: criteria.r_squared,
                r_squared_adj: criteria.r_squared_adj,
                r_squared_pred: criteria.r_squared_pred,
                cp,
                s: finite(ldexp(solved.s, -prepared.sy)),
                aicc: criteria.aicc,
                bic: criteria.bic,
            });
        }
    }
    if models.is_empty() {
        return Err(EngineError::new("No subset of the predictors leaves enough rows to fit it."));
    }
    Ok(BestSubsetsOutput { n, full_p, models })
}

/// The error of the model of these columns (by their places) from the centred cross-products, by
/// LDLᵀ in double-double, a column left out as least_squares leaves it out (what is left of it
/// after the columns kept before it at most 1e-9 of its spread, or as many coefficients as rows
/// already); none when Fit regression model would refuse the model (no column kept, or no row
/// left for the error).
fn subset_error(gram: &[Vec<Dd>], cross: &[Dd], syy: f64, model: &[usize], n: usize) -> Option<f64> {
    let mut kept: Vec<usize> = Vec::new();
    let mut lower: Vec<Vec<Dd>> = Vec::new();
    let mut pivots: Vec<Dd> = Vec::new();
    let mut forward: Vec<Dd> = Vec::new();
    let mut explained = Dd::ZERO;
    for &j in model {
        if kept.len() + 1 >= n {
            continue;
        }
        // u_m = G[j][kept_m] − Σ_{q<m} u_q·L[m][q], and L[new][m] = u_m / d_m.
        let mut u: Vec<Dd> = Vec::with_capacity(kept.len());
        let mut row: Vec<Dd> = Vec::with_capacity(kept.len());
        for m in 0..kept.len() {
            let mut v = gram[j][kept[m]];
            for q in 0..m {
                v = v - u[q] * lower[m][q];
            }
            row.push(v / pivots[m]);
            u.push(v);
        }
        let pivot = gram[j][j] - sum(u.iter().zip(&row).map(|(&a, &b)| a * b));
        let spread = gram[j][j].to_f64();
        if spread.is_nan() || spread <= 0.0 || pivot.to_f64() <= 1e-18 * spread {
            continue;
        }
        let w = cross[j] - sum(row.iter().zip(&forward).map(|(&l, &f)| l * f));
        explained = explained + w * w / pivot;
        kept.push(j);
        lower.push(row);
        pivots.push(pivot);
        forward.push(w);
    }
    let p = kept.len() + 1;
    if kept.is_empty() || n <= p {
        return None;
    }
    Some((Dd::new(syy) - explained).to_f64().max(0.0))
}

/// The general linear model's comparisons of one categorical predictor's fitted means with one of its
/// levels, the control (Dunnett's).
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Control {
    /// The categorical predictor, by its place among them, and its control level.
    pub factor: usize,
    pub level: usize,
    #[serde(default)]
    pub alternative: Alternative,
}

/// What the general linear model takes: Fit regression model's input and, in `control`, Dunnett's
/// comparisons with a control.
#[derive(Debug, Clone)]
pub struct GeneralLinearModelInput {
    pub fit: FitRegressionInput,
    pub control: Option<Control>,
}

impl<'de> Deserialize<'de> for GeneralLinearModelInput {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut fields = serde_json::Map::deserialize(deserializer)?;
        let control = fields.remove("control").map_or(Ok(None), serde_json::from_value).map_err(D::Error::custom)?;
        let fit = serde_json::from_value(serde_json::Value::Object(fields)).map_err(D::Error::custom)?;
        Ok(GeneralLinearModelInput { fit, control })
    }
}

/// Dunnett's comparisons of a categorical predictor's fitted means with its control level's.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ControlComparison {
    pub term: usize,
    pub factor: usize,
    /// The critical value of the largest T of them all, and each interval's own confidence.
    pub critical: Option<f64>,
    pub confidence: Option<f64>,
    /// Whether the differences' correlations are products λᵢλⱼ, which Dunnett's distribution takes
    /// exactly; without them no comparison is given.
    pub exact: bool,
    pub pairs: Vec<TukeyPair>,
}

/// Stat › ANOVA › General linear model.
pub fn general_linear_model(input: &GeneralLinearModelInput) -> Result<FitRegressionOutput, EngineError> {
    let fit = FitRegressionInput { effects: true, ..input.fit.clone() };
    check(&fit)?;
    if input.control.is_some_and(|control| fit.categorical.get(control.factor).is_none_or(|factor| control.level >= factor.levels.len())) {
        return Err(EngineError::new("The control must be one of the levels of a factor."));
    }
    let mut prepared = Prepared::new(&fit);
    prepared.control = input.control;
    prepared.output(&(0..fit.terms.len()).collect::<Vec<_>>())
}

impl Prepared<'_> {
    /// Dunnett's comparisons of a categorical predictor's fitted means with its control level's. The
    /// means' differences have the variances and covariances the model gives them, in units of σ²:
    /// with cᵢ = xᵢ − x₀ the contrast of level i, Var = cᵢᵀ(XᵀX)⁻¹cᵢ, and their correlations follow
    /// from the variances of the contrasts and of their own differences.
    fn with_control(&self, solved: &Solved, control: Control, rows: &[Vec<Vec<Dd>>], means: &[TermMeans]) -> Option<ControlComparison> {
        let fit = &solved.fit;
        let place = means.iter().position(|entry| self.input.terms[entry.term] == [self.c + control.factor])?;
        let rows = &rows[place];
        let between = |a: usize, b: usize| -> (f64, f64) {
            let contrast: Vec<Dd> = rows[a].iter().zip(&rows[b]).map(|(&x, &y)| x - y).collect();
            let (diff, h) = fit.predict(&contrast);
            (if fit.sst == 0.0 { 0.0 } else { diff }, h.max(0.0))
        };
        let nu = solved.df_error;
        let alpha = 1.0 - self.input.level;
        let two = control.alternative == Alternative::NotEqual;
        let others: Vec<usize> = (0..rows.len()).filter(|&level| level != control.level).collect();
        let gaps: Vec<(f64, f64)> = others.iter().map(|&level| between(level, control.level)).collect();
        let correlations: Vec<Vec<f64>> = (0..others.len())
            .map(|i| {
                let with = |j: usize| (gaps[i].1 + gaps[j].1 - between(others[i], others[j]).1) / (2.0 * (gaps[i].1 * gaps[j].1).sqrt());
                (0..others.len()).map(|j| if i == j { 1.0 } else { with(j) }).collect()
            })
            .collect();
        let tail = Dunnett::with_correlations(&correlations, if two { Side::Two } else { Side::One });
        let mut result = ControlComparison {
            term: means[place].term,
            factor: control.factor,
            critical: None,
            confidence: None,
            exact: tail.is_some(),
            pairs: Vec::new(),
        };
        let Some(tail) = tail else { return Some(result) };
        let usable = solved.s > 0.0 && nu > 0.0;
        let d = if usable { tail.isf(alpha, nu) } else { f64::NAN };
        let back = |v: f64| finite(ldexp(v, -self.sy));
        result.critical = finite(d);
        result.confidence = finite(if two { 1.0 - t_two_sided(d, nu) } else { t_cdf(d, nu) });
        result.pairs = others
            .iter()
            .zip(&gaps)
            .map(|(&level, &(diff, h))| {
                let se = solved.s * h.sqrt();
                let t = (usable && se > 0.0).then(|| diff / se).and_then(finite);
                let toward = |t: f64| match control.alternative {
                    Alternative::NotEqual => t.abs(),
                    Alternative::Greater => t,
                    Alternative::Less => -t,
                };
                let bound = |wanted: bool, end: f64| if usable && wanted { back(end) } else { None };
                TukeyPair {
                    i: control.level,
                    j: level,
                    diff: back(diff),
                    se: back(se),
                    lower: bound(control.alternative != Alternative::Less, diff - d * se),
                    upper: bound(control.alternative != Alternative::Greater, diff + d * se),
                    t,
                    p: t.and_then(|t| finite(tail.sf(toward(t), nu))),
                }
            })
            .collect();
        Some(result)
    }
}
