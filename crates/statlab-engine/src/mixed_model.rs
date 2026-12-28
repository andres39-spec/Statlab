//! Stat › ANOVA › Mixed effects model (P11): a response on fixed factors, covariates and random
//! factors, their interactions and nesting, for data of any balance, by the methods common quality
//! software's help describes (`statlab_core::mixed` holds the numerics):
//!
//! - y = Xβ + ΣZᵣuᵣ + ε, uᵣ ~ N(0, σᵣ²I) independent, ε ~ N(0, σ²I). A term with a random factor, or
//!   with one nested in a random factor, is random: one effect for each combination of its factors'
//!   levels (and of those they are nested in) in the data. The rest are fixed: a factor of k levels
//!   is k − 1 columns coded (1, 0, −1), a nested one its levels but the last within each combination
//!   of the factors it is nested in, a covariate its values, a crossed term the products of its
//!   parts' columns. A fixed column with nothing left after the ones before it is aliased and left
//!   out.
//! - The variance components by restricted maximum likelihood (REML), or maximum likelihood (ML).
//!   One whose likelihood falls as it leaves 0 is 0, at the boundary: it has no standard error, and
//!   the model is what it would be without that term.
//! - The components' covariance W is the inverse of the observed information; Z = σ̂²/SE with its
//!   upper normal tail (one-sided, since a variance is never below 0), and the interval
//!   exp(ln σ̂² ± z·SE/σ̂²), which stays above 0.
//! - −2 ln L with every constant ((n − p) ln 2π under REML and no term in ln|XᵀX|),
//!   AICc = −2 ln L + 2dN/(N − d − 1) and BIC = −2 ln L + d ln N, with N = n − p and d the components
//!   under REML, N = n and d the components and coefficients under ML; a component at 0 isn't counted.
//! - S = √σ̂², R² = 1 − Σe²/Σ(y − ȳ)² with e the residuals from the conditional fits Xβ̂ + ΣZᵣûᵣ, and
//!   R²(adj) = 1 − (1 − R²)(n − 1)/(n − p).
//! - The fixed terms' F tests by Kenward and Roger's (1997) method, with their adjusted covariance
//!   of the coefficients, their scale and their denominator degrees of freedom; or by
//!   Satterthwaite's, from the eigenvectors of LΦLᵀ (Fai and Cornelius).
//! - The coefficients, fitted means, best linear unbiased predictions (BLUPs) and predictions, each with
//!   its standard error and Satterthwaite's degrees of freedom 2v²/(gᵀWg), the fixed estimates'
//!   standard errors from Kenward and Roger's covariance when that method is chosen.
//! - Tukey's comparisons of each fixed factor's fitted means, each pair on its own degrees of freedom.

use statlab_core::double_double::{Dd, sum};
use statlab_core::mixed::{Cross, Estimate, Fit, Level, MOST_LEVELS, Refusal};
use statlab_core::pymath::ldexp;
use statlab_core::range::UpperRange;
use statlab_core::scipy::{ndtr, t_quantile};

use serde::{Deserialize, Serialize};

use crate::EngineError;
use crate::anova::{f_sf, grouping, t_two_sided, unit_shift};
use crate::fit_regression::{TukeyPair, finite};

/// The most columns the fixed part may have.
pub const MOST_COLUMNS: usize = 200;

/// The most factors of a term.
pub const MOST_ORDER: usize = 4;

/// The most terms.
pub const MOST_TERMS: usize = 60;

/// The most random terms, each a variance to estimate.
pub const MOST_RANDOM: usize = 8;

/// A row's residual has a standard error worth dividing by above this share of the error's variance.
const LEFT: f64 = 1e-12;

/// A factor: its levels' names, each row's level (from 0), whether it is random, and the factors
/// it is nested in.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Factor {
    pub levels: Vec<String>,
    pub codes: Vec<usize>,
    pub random: bool,
    #[serde(default)]
    pub nested: Vec<usize>,
}

/// New settings to predict at: each covariate's value and each factor's level (none for a level of
/// a random factor the data do not have) in each row, and the rows' places in the worksheet.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct NewRows {
    pub continuous: Vec<Vec<f64>>,
    pub factors: Vec<Vec<Option<usize>>>,
    pub rows: Vec<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct MixedInput {
    pub y: Vec<f64>,
    #[serde(default)]
    pub continuous: Vec<Vec<f64>>,
    pub factors: Vec<Factor>,
    /// The terms, each its predictors in order: the covariates first, then the factors.
    pub terms: Vec<Vec<usize>>,
    /// The terms' names, for the refusals that name one.
    #[serde(default)]
    pub names: Vec<String>,
    /// "reml" or "ml".
    pub method: String,
    /// "kenwardRoger" or "satterthwaite".
    pub test: String,
    pub level: f64,
    /// Whether to give each fixed term's fitted means, and Tukey's comparisons of each fixed factor's.
    #[serde(default)]
    pub means: bool,
    #[serde(default)]
    pub comparisons: bool,
    /// The rows' places in the worksheet (from 1); 1, 2, 3, … without them.
    #[serde(default)]
    pub rows: Vec<usize>,
    #[serde(default)]
    pub predict: Option<NewRows>,
}

/// A variance component.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Component {
    pub variance: Option<f64>,
    /// Its part of the total.
    pub share: f64,
    pub se: Option<f64>,
    pub z: Option<f64>,
    pub p: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

/// A random term's variance component.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RandomTerm {
    pub term: usize,
    /// The factors its levels combine, those it is nested in among them.
    pub factors: Vec<usize>,
    /// The number of its levels in the data.
    pub levels: usize,
    #[serde(flatten)]
    pub component: Component,
}

/// A fixed term's test.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TermTest {
    pub term: usize,
    pub df: usize,
    pub den_df: Option<f64>,
    pub f: Option<f64>,
    pub p: Option<f64>,
}

/// The part a factor plays in a coefficient: the factor, its level, and each factor it is nested
/// in with that one's level.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    pub factor: usize,
    pub level: usize,
    pub within: Vec<[usize; 2]>,
}

/// A coefficient of the fixed part: its term (none for the constant), and its factors' levels.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixedCoefficient {
    pub term: Option<usize>,
    pub parts: Vec<Part>,
    pub aliased: bool,
    pub coef: Option<f64>,
    pub se: Option<f64>,
    pub df: Option<f64>,
    pub t: Option<f64>,
    pub p: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

/// The best linear unbiased prediction of a random term's level.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RandomEffect {
    pub term: usize,
    /// The level of each of the term's factors (`RandomTerm::factors`).
    pub levels: Vec<usize>,
    pub effect: Option<f64>,
    pub se: Option<f64>,
    pub df: Option<f64>,
    pub t: Option<f64>,
    pub p: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixedMean {
    pub levels: Vec<usize>,
    pub mean: Option<f64>,
    pub se: Option<f64>,
    pub df: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixedMeans {
    pub term: usize,
    pub factors: Vec<usize>,
    pub means: Vec<MixedMean>,
}

/// A pair of levels compared, on its own degrees of freedom.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixedPair {
    #[serde(flatten)]
    pub pair: TukeyPair,
    pub df: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixedComparison {
    pub term: usize,
    pub factor: usize,
    pub pairs: Vec<MixedPair>,
    pub grouping: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnusualRow {
    pub row: usize,
    pub value: f64,
    pub fit: Option<f64>,
    pub residual: Option<f64>,
    pub standardized: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixedPrediction {
    pub row: usize,
    /// The conditional fit, with the random levels the data have.
    pub fit: Option<f64>,
    /// The fixed part alone.
    pub marginal: Option<f64>,
    pub se: Option<f64>,
    pub df: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub pi_lower: Option<f64>,
    pub pi_upper: Option<f64>,
    /// Whether some random level is one the data do not have.
    pub new_level: bool,
    /// Whether the setting lies beyond the data's.
    pub beyond: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixedOutput {
    pub n: usize,
    /// The columns of the fixed part kept.
    pub rank: usize,
    pub random: Vec<RandomTerm>,
    pub error: Component,
    pub total: Option<f64>,
    pub minus_two_log_l: Option<f64>,
    pub aicc: Option<f64>,
    pub bic: Option<f64>,
    pub s: Option<f64>,
    pub r_squared: Option<f64>,
    pub r_squared_adj: Option<f64>,
    pub tests: Vec<TermTest>,
    pub coefficients: Vec<MixedCoefficient>,
    pub effects: Vec<RandomEffect>,
    /// Each row's conditional fit, its residual and standardized residual, and its marginal fit.
    pub fits: Vec<Option<f64>>,
    pub residuals: Vec<Option<f64>>,
    pub standardized: Vec<Option<f64>>,
    pub marginal: Vec<Option<f64>>,
    pub unusual: Vec<UnusualRow>,
    /// None when a fixed column is aliased, or when they were not asked for.
    pub means: Option<Vec<MixedMeans>>,
    pub comparisons: Option<Vec<MixedComparison>>,
    pub predictions: Option<Vec<MixedPrediction>>,
}

/// The factors each factor is nested in, directly or through another, in order; none when a
/// factor is nested in itself.
pub fn enclosing(nested: &[Vec<usize>]) -> Option<Vec<Vec<usize>>> {
    (0..nested.len())
        .map(|f| {
            let mut seen = Vec::new();
            let mut waiting = nested[f].clone();
            while let Some(g) = waiting.pop() {
                if g == f || g >= nested.len() {
                    return None;
                }
                if !seen.contains(&g) {
                    seen.push(g);
                    waiting.extend(&nested[g]);
                }
            }
            seen.sort_unstable();
            Some(seen)
        })
        .collect()
}

/// Each factor with those it is nested in (`enclosing`), in order.
pub(crate) fn spans(above: &[Vec<usize>]) -> Vec<Vec<usize>> {
    above
        .iter()
        .enumerate()
        .map(|(f, above)| {
            let mut all = above.clone();
            all.push(f);
            all.sort_unstable();
            all
        })
        .collect()
}

/// A column of the fixed part: its term (none for the constant), its factors' parts, each with the
/// last level of its group, coded −1, and its covariates.
struct Column {
    term: Option<usize>,
    parts: Vec<(Part, usize)>,
    covariates: Vec<usize>,
}

/// A factor's own columns, coded (1, 0, −1) within each combination of the factors it is nested in
/// that the data have: each level's but the last, with that last one. `span` holds the factor and
/// those it is nested in.
pub(crate) fn own_columns(factors: &[Factor], f: usize, span: &[usize]) -> Vec<(Part, usize)> {
    let above: Vec<usize> = span.iter().copied().filter(|&g| g != f).collect();
    let rows = 0..factors[f].codes.len();
    let mut pairs: Vec<(Vec<usize>, usize)> =
        rows.map(|i| (above.iter().map(|&g| factors[g].codes[i]).collect(), factors[f].codes[i])).collect();
    pairs.sort_unstable();
    pairs.dedup();
    pairs
        .chunk_by(|a, b| a.0 == b.0)
        .flat_map(|group| {
            let last = group[group.len() - 1].1;
            let within: Vec<[usize; 2]> = above.iter().zip(&group[0].0).map(|(&g, &level)| [g, level]).collect();
            group[..group.len() - 1].iter().map(move |(_, level)| (Part { factor: f, level: *level, within: within.clone() }, last))
        })
        .collect()
}

/// A factor's column at a setting: 1 at its level, −1 at the last, 0 at others or in another group.
pub(crate) fn coded(part: &(Part, usize), level_of: impl Fn(usize) -> Option<usize>) -> f64 {
    let (part, last) = part;
    if part.within.iter().any(|&[f, level]| level_of(f) != Some(level)) {
        return 0.0;
    }
    match level_of(part.factor) {
        Some(level) if level == part.level => 1.0,
        Some(level) if level == *last => -1.0,
        _ => 0.0,
    }
}

impl Column {
    fn at(&self, level_of: impl Fn(usize) -> Option<usize>, value_of: impl Fn(usize) -> Dd) -> Dd {
        let sign: f64 = self.parts.iter().map(|part| coded(part, &level_of)).product();
        if sign == 0.0 {
            return Dd::ZERO;
        }
        self.covariates.iter().fold(Dd::new(sign), |v, &f| v * value_of(f))
    }
}

struct Model<'a> {
    input: &'a MixedInput,
    /// The number of covariates.
    c: usize,
    n: usize,
    /// Each covariate times 2^`sx`, and the response's scale 2^`sy`.
    x: Vec<Vec<f64>>,
    sx: Vec<i32>,
    sy: i32,
    /// The scaled response's first value, taken off every value.
    origin: f64,
    /// Each factor with the factors it is nested in, in order.
    span: Vec<Vec<usize>>,
    fixed: Vec<usize>,
    random: Vec<usize>,
    /// Each random term's factors and its levels seen, and each row's.
    inside: Vec<Vec<usize>>,
    seen: Vec<Vec<Vec<usize>>>,
    columns: Vec<Column>,
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// The distinct values, in order, and each row's place among them.
pub(crate) fn places(rows: Vec<Vec<usize>>) -> (Vec<Vec<usize>>, Vec<usize>) {
    let mut seen = rows.clone();
    seen.sort_unstable();
    seen.dedup();
    let of = rows.iter().map(|row| seen.binary_search(row).unwrap_or(0)).collect();
    (seen, of)
}

impl<'a> Model<'a> {
    fn new(input: &'a MixedInput) -> Result<(Self, Vec<Vec<usize>>), EngineError> {
        let (c, n) = (input.continuous.len(), input.y.len());
        let factors = &input.factors;
        if n < 3 || input.y.iter().any(|v| !v.is_finite()) {
            return Err(err("A mixed effects model needs at least 3 rows with a response."));
        }
        if !matches!(input.method.as_str(), "reml" | "ml") || !matches!(input.test.as_str(), "kenwardRoger" | "satterthwaite") {
            return Err(err("A mixed effects model is fitted by REML or ML and tested by Kenward and Roger's or Satterthwaite's method."));
        }
        if !(input.level > 0.0 && input.level < 1.0) {
            return Err(err("The confidence level must be above 0 and below 1."));
        }
        if input.continuous.iter().any(|col| col.len() != n || col.iter().any(|v| !v.is_finite()))
            || factors.iter().any(|f| f.codes.len() != n || f.codes.iter().any(|&code| code >= f.levels.len()))
            || !(input.rows.is_empty() || input.rows.len() == n)
        {
            return Err(err("Each predictor needs a value in every row fitted."));
        }
        let nested: Vec<Vec<usize>> = factors.iter().map(|f| f.nested.clone()).collect();
        let above = enclosing(&nested).ok_or_else(|| err("A factor cannot be nested in itself."))?;
        if input.terms.len() > MOST_TERMS {
            return Err(EngineError::new(format!("A mixed effects model takes at most {MOST_TERMS} terms.")));
        }
        let span = spans(&above);
        let (mut fixed, mut random, mut inside) = (Vec::new(), Vec::new(), Vec::new());
        for (t, term) in input.terms.iter().enumerate() {
            let sorted = term.windows(2).all(|w| w[0] < w[1]);
            if term.is_empty() || term.len() > MOST_ORDER || !sorted || term.iter().any(|&f| f >= c + factors.len()) {
                return Err(err("Each term must name from 1 to 4 different predictors of the model, in order."));
            }
            let mut all: Vec<usize> = term.iter().filter(|&&f| f >= c).flat_map(|&f| span[f - c].iter().copied()).collect();
            all.sort_unstable();
            all.dedup();
            if all.iter().any(|&f| factors[f].random) {
                if term[0] < c {
                    return Err(err("A term cannot cross a covariate with a random factor."));
                }
                random.push(t);
                inside.push(all);
            } else {
                fixed.push(t);
            }
        }
        if random.is_empty() {
            return Err(err("A mixed effects model needs at least one random factor in its terms."));
        }
        if random.len() > MOST_RANDOM {
            return Err(EngineError::new(format!("A mixed effects model takes at most {MOST_RANDOM} random terms.")));
        }
        let (seen, levels): (Vec<_>, Vec<_>) =
            inside.iter().map(|all| places((0..n).map(|i| all.iter().map(|&f| factors[f].codes[i]).collect()).collect())).unzip();
        let total: usize = seen.iter().map(Vec::len).sum();
        if total > MOST_LEVELS {
            return Err(EngineError::new(format!(
                "The random terms have {total} levels in all, and a mixed effects model takes at most {MOST_LEVELS}."
            )));
        }
        let sx: Vec<i32> = input.continuous.iter().map(unit_shift).collect();
        let x = input.continuous.iter().zip(&sx).map(|(col, &k)| col.iter().map(|&v| ldexp(v, k)).collect()).collect();
        let sy = unit_shift(&input.y);
        let origin = ldexp(input.y[0], sy);
        let mut model = Model { input, c, n, x, sx, sy, origin, span, fixed, random, inside, seen, columns: Vec::new() };
        model.lay_out()?;
        Ok((model, levels))
    }

    /// The fixed part's columns: the constant, then each fixed term's in order.
    fn lay_out(&mut self) -> Result<(), EngineError> {
        let factors = &self.input.factors;
        // Each fixed factor's own columns.
        let own: Vec<Vec<(Part, usize)>> = self
            .span
            .iter()
            .enumerate()
            .map(|(f, span)| if span.iter().any(|&g| factors[g].random) { Vec::new() } else { own_columns(factors, f, span) })
            .collect();
        let mut columns = vec![Column { term: None, parts: Vec::new(), covariates: Vec::new() }];
        for &t in &self.fixed {
            let term = &self.input.terms[t];
            let covariates: Vec<usize> = term.iter().copied().filter(|&f| f < self.c).collect();
            let mut combos: Vec<Vec<(Part, usize)>> = vec![Vec::new()];
            for &f in term.iter().filter(|&&f| f >= self.c) {
                if combos.len() * own[f - self.c].len() > MOST_COLUMNS {
                    return Err(too_many());
                }
                combos = combos
                    .iter()
                    .flat_map(|combo| own[f - self.c].iter().map(|part| combo.iter().cloned().chain([part.clone()]).collect()))
                    .collect();
            }
            for parts in combos {
                let column = Column { term: Some(t), parts, covariates: covariates.clone() };
                // A combination the data do not have is no column.
                if (0..self.n).any(|i| self.value(&column, i).hi != 0.0) {
                    columns.push(column);
                }
            }
            if columns.len() > MOST_COLUMNS {
                return Err(too_many());
            }
        }
        self.columns = columns;
        Ok(())
    }

    fn value(&self, column: &Column, i: usize) -> Dd {
        column.at(|f| Some(self.input.factors[f].codes[i]), |f| Dd::new(self.x[f][i]))
    }

    /// What a column's covariates were multiplied by, as a power of two.
    fn shift(&self, column: usize) -> i32 {
        self.columns[column].covariates.iter().map(|&f| self.sx[f]).sum()
    }

    fn back(&self, v: f64) -> Option<f64> {
        finite(ldexp(v, -self.sy))
    }
}

fn too_many() -> EngineError {
    EngineError::new(format!(
        "The fixed terms need more than {MOST_COLUMNS} coefficients; leave out some interactions, or make a factor of many levels random."
    ))
}

/// The estimate's standard error, t, p-value and interval, in the units of the fit.
struct Summary {
    se: f64,
    df: Option<f64>,
    t: Option<f64>,
    p: Option<f64>,
    half: f64,
}

fn summary(estimate: &Estimate, value: f64, level: f64) -> Summary {
    let se = estimate.variance.max(0.0).sqrt();
    let df = finite(estimate.df).filter(|&df| df > 0.0);
    let t = (se > 0.0).then(|| value / se).and_then(finite);
    let p = t.zip(df).map(|(t, df)| t_two_sided(t, df)).and_then(finite);
    let half = df.map_or(f64::NAN, |df| t_quantile(1.0 - (1.0 - level) / 2.0, df) * se);
    Summary { se, df, t, p, half }
}

/// A mixed effects model's analysis.
pub fn mixed_model(input: &MixedInput) -> Result<MixedOutput, EngineError> {
    let (model, levels) = Model::new(input)?;
    let (n, c, factors) = (model.n, model.c, &input.factors);
    let y: Vec<Dd> = input.y.iter().map(|&v| Dd::new(ldexp(v, model.sy)) - Dd::new(model.origin)).collect();
    let design: Vec<Vec<Dd>> = model.columns.iter().map(|column| (0..n).map(|i| model.value(column, i)).collect()).collect();
    let cross = Cross::new(&design, &y, levels);
    // What rounding the values to doubles leaves in a sum of squares of n of them.
    let floor = 64.0 * f64::EPSILON * f64::EPSILON * input.y.iter().map(|&v| ldexp(v, model.sy).powi(2)).sum::<f64>();
    let named = |place: usize| input.names.get(model.random[place]).cloned().unwrap_or_else(|| format!("{}", model.random[place] + 1));
    let refused = |refusal: Refusal| match refusal {
        Refusal::NoRows => {
            err("The fixed terms need as many coefficients as there are rows, which leaves nothing to estimate the variances from.")
        }
        Refusal::WithinFixed(place) => EngineError::new(format!(
            "The random term {} is already explained by the fixed terms, so it has no variance of its own: leave one of them out.",
            named(place)
        )),
        Refusal::LikeError(place) => EngineError::new(format!(
            "Each level of the random term {} has a single row, so its variance can't be told from the error's: leave the term out, or repeat its settings.",
            named(place)
        )),
        Refusal::LikeOthers(place) => EngineError::new(format!(
            "The variance of the random term {} can't be told from the other random terms': its levels group the rows as theirs do. Leave one of them out.",
            named(place)
        )),
        Refusal::NoError => err(
            "The model fits every row exactly, so there is no error left to judge the terms against: leave a term out, or repeat some settings.",
        ),
        Refusal::NotFound => err(
            "The variances of this model could not be settled from these data. Look first for a value far from all the others, such as a slip in typing; if every value is right, leave out a random term.",
        ),
    };
    cross.check(floor).map_err(refused)?;
    let fit = cross.fit(input.method == "reml").map_err(refused)?;
    let output = Output { model: &model, cross: &cross, fit: &fit, adjusted: input.test == "kenwardRoger" };

    let p = cross.p();
    let (random, error, total) = output.components();
    let unscaled = 2f64.ln() * -f64::from(model.sy) * 2.0;
    // −2 ln L in the data's own units: each of the values the likelihood is of is scaled, and under
    // REML each column of X with a covariate.
    let reml = input.method == "reml";
    let columns: i32 = cross.keep.iter().map(|&j| model.shift(j)).sum();
    let size = if reml { n - p } else { n };
    let minus_two_log_l = fit.minus_two_log_l + size as f64 * unscaled - if reml { 2.0 * 2f64.ln() * f64::from(columns) } else { 0.0 };
    let parameters = fit.on.len() + 1 + if reml { 0 } else { p };
    let (d, size) = (parameters as f64, size as f64);
    let rows = fit.rows(&cross);
    let sse: f64 = rows.iter().map(|row| row.residual * row.residual).sum();
    let ratio = sse / cross.sst;
    let level = input.level;
    let place = |i: usize| input.rows.get(i).copied().unwrap_or(i + 1);
    let from = |part: f64, i: usize| finite(input.y[i] - ldexp(part, -model.sy));
    let standardized: Vec<Option<f64>> =
        rows.iter().map(|row| (row.left > LEFT).then(|| row.residual / (fit.error * row.left).sqrt()).and_then(finite)).collect();
    let unusual = (0..n)
        .filter(|&i| standardized[i].is_some_and(|r| r.abs() > 2.0))
        .map(|i| UnusualRow {
            row: place(i),
            value: input.y[i],
            fit: from(rows[i].residual, i),
            residual: model.back(rows[i].residual),
            standardized: standardized[i],
        })
        .collect();
    let tests = model
        .fixed
        .iter()
        .map(|&t| {
            let own: Vec<Vec<Dd>> = cross
                .keep
                .iter()
                .enumerate()
                .filter(|&(_, &j)| model.columns[j].term == Some(t))
                .map(|(place, _)| cross.coefficient(place))
                .collect();
            match fit.test(&own, output.adjusted) {
                None => TermTest { term: t, df: own.len(), den_df: None, f: None, p: None },
                Some(test) => {
                    let den_df = finite(test.den_df).filter(|&d| d > 0.0);
                    let f = finite(test.f);
                    let p = f.zip(den_df).map(|(f, d)| f_sf(f, test.df as f64, d)).and_then(finite);
                    TermTest { term: t, df: test.df, den_df, f, p }
                }
            }
        })
        .collect();
    let whole = cross.keep.len() == model.columns.len();
    let (means, combinations) = if (input.means || input.comparisons) && whole { output.means() } else { (Vec::new(), Vec::new()) };
    let comparisons = (input.comparisons && whole).then(|| output.tukey(&means, &combinations));
    // Fits that are the mean itself explain nothing, whatever rounding leaves.
    let ratio = if (ratio - 1.0).abs() < 1e-14 { 1.0 } else { ratio };
    Ok(MixedOutput {
        n,
        rank: p,
        random,
        error,
        total,
        minus_two_log_l: finite(minus_two_log_l),
        aicc: (size - d - 1.0 > 0.0).then(|| minus_two_log_l + 2.0 * d * size / (size - d - 1.0)),
        bic: finite(minus_two_log_l + d * size.ln()),
        s: model.back(fit.error.sqrt()),
        r_squared: finite(1.0 - ratio),
        r_squared_adj: finite(1.0 - ratio * (n as f64 - 1.0) / (n - p) as f64),
        tests,
        coefficients: output.coefficients(),
        effects: output.effects(),
        fits: rows.iter().enumerate().map(|(i, row)| from(row.residual, i)).collect(),
        residuals: rows.iter().map(|row| model.back(row.residual)).collect(),
        standardized,
        marginal: rows.iter().enumerate().map(|(i, row)| from(row.marginal, i)).collect(),
        unusual,
        means: (input.means && whole).then_some(means),
        comparisons,
        predictions: input.predict.as_ref().map(|new| output.predictions(new, c, factors, level)).transpose()?,
    })
}

/// The parts of the output, from a fitted model.
struct Output<'a> {
    model: &'a Model<'a>,
    cross: &'a Cross,
    fit: &'a Fit,
    /// Whether the fixed estimates' standard errors are Kenward and Roger's.
    adjusted: bool,
}

impl Output<'_> {
    fn components(&self) -> (Vec<RandomTerm>, Component, Option<f64>) {
        let (model, fit) = (self.model, self.fit);
        let z = -statlab_core::pymath::normal_inv_cdf((1.0 - model.input.level) / 2.0);
        let all = 1.0 + fit.theta.iter().sum::<f64>();
        // `spread` is the standard error over the error's variance.
        let component = |ratio: f64, place: usize| {
            let spread = fit.covariance.at(place, place).to_f64().max(0.0).sqrt();
            let v = fit.error * ratio;
            let squared = |v: f64| finite(ldexp(ldexp(v, -model.sy), -model.sy));
            let share = z * spread / ratio;
            Component {
                variance: squared(v),
                share: ratio / all,
                se: squared(fit.error * spread),
                z: finite(ratio / spread),
                p: finite(ndtr(-ratio / spread)),
                lower: squared(v * (-share).exp()),
                upper: squared(v * share.exp()),
            }
        };
        let random = model
            .random
            .iter()
            .enumerate()
            .map(|(r, &t)| {
                let component = match fit.on.iter().position(|&on| on == r) {
                    Some(place) => component(fit.theta[r], place + 1),
                    None => Component { variance: Some(0.0), share: 0.0, se: None, z: None, p: None, lower: None, upper: None },
                };
                RandomTerm { term: t, factors: model.inside[r].clone(), levels: model.seen[r].len(), component }
            })
            .collect();
        let total = finite(ldexp(ldexp(fit.error * all, -model.sy), -model.sy));
        (random, component(1.0, 0), total)
    }

    fn coefficients(&self) -> Vec<MixedCoefficient> {
        let model = self.model;
        model
            .columns
            .iter()
            .enumerate()
            .map(|(j, column)| {
                let parts = column.parts.iter().map(|(part, _)| part.clone()).collect();
                let Some(place) = self.cross.keep.iter().position(|&k| k == j) else {
                    let none = None;
                    return MixedCoefficient {
                        term: column.term,
                        parts,
                        aliased: true,
                        coef: none,
                        se: none,
                        df: none,
                        t: none,
                        p: none,
                        lower: none,
                        upper: none,
                    };
                };
                let estimate = self.fit.fixed(&self.cross.coefficient(place), self.adjusted);
                let value = if j == 0 { estimate.value + model.origin } else { estimate.value };
                let s = summary(&estimate, value, model.input.level);
                let back = |v: f64| finite(ldexp(v, model.shift(j) - model.sy));
                MixedCoefficient {
                    term: column.term,
                    parts,
                    aliased: false,
                    coef: back(value),
                    se: back(s.se),
                    df: s.df,
                    t: s.t,
                    p: s.p,
                    lower: back(value - s.half),
                    upper: back(value + s.half),
                }
            })
            .collect()
    }

    fn effects(&self) -> Vec<RandomEffect> {
        let model = self.model;
        let mut out = Vec::new();
        for (r, &term) in model.random.iter().enumerate() {
            for (g, levels) in model.seen[r].iter().enumerate() {
                let levels = levels.clone();
                out.push(match self.fit.effect(r, g) {
                    None => {
                        RandomEffect { term, levels, effect: Some(0.0), se: None, df: None, t: None, p: None, lower: None, upper: None }
                    }
                    Some(estimate) => {
                        let s = summary(&estimate, estimate.value, model.input.level);
                        RandomEffect {
                            term,
                            levels,
                            effect: model.back(estimate.value),
                            se: model.back(s.se),
                            df: s.df,
                            t: s.t,
                            p: s.p,
                            lower: model.back(estimate.value - s.half),
                            upper: model.back(estimate.value + s.half),
                        }
                    }
                });
            }
        }
        out
    }

    /// Each fixed term's fitted means, the terms with a covariate left out: the combinations of its
    /// factors' levels the data have (for a nested factor, within the factors it is nested in), the
    /// other factors' levels weighed alike and each covariate at its mean; and each one's combination
    /// of Q's columns.
    fn means(&self) -> (Vec<MixedMeans>, Vec<Vec<Vec<Dd>>>) {
        let model = self.model;
        let factors = &model.input.factors;
        let nf = Dd::new(model.n as f64);
        let centers: Vec<Dd> = model.x.iter().map(|col| sum(col.iter().map(|&v| Dd::new(v))) / nf).collect();
        let (mut all, mut combinations) = (Vec::new(), Vec::new());
        for &term in &model.fixed {
            let own = &model.input.terms[term];
            if own[0] < model.c {
                continue;
            }
            let mut inside: Vec<usize> = own.iter().flat_map(|&f| model.span[f - model.c].iter().copied()).collect();
            inside.sort_unstable();
            inside.dedup();
            // Each factor's levels with those it is nested in, as the data have them.
            let known: Vec<Vec<Vec<usize>>> = inside
                .iter()
                .map(|&f| places((0..model.n).map(|i| model.span[f].iter().map(|&g| factors[g].codes[i]).collect()).collect()).0)
                .collect();
            let mut combos: Vec<Vec<usize>> = vec![Vec::new()];
            for &f in &inside {
                combos = combos
                    .iter()
                    .flat_map(|combo| (0..factors[f].levels.len()).map(|level| combo.iter().copied().chain([level]).collect()))
                    .collect();
                // Keep the combinations whose factors so far agree with the data.
                combos.retain(|combo: &Vec<usize>| {
                    let done = &inside[..combo.len()];
                    done.iter().zip(&known).all(|(&g, known)| {
                        let own: Option<Vec<usize>> =
                            model.span[g].iter().map(|h| done.iter().position(|d| d == h).map(|place| combo[place])).collect();
                        own.is_none_or(|own| known.binary_search(&own).is_ok())
                    })
                });
                if combos.len() > MOST_COLUMNS {
                    break;
                }
            }
            if combos.len() > MOST_COLUMNS {
                continue;
            }
            let (mut means, mut rows) = (Vec::with_capacity(combos.len()), Vec::with_capacity(combos.len()));
            for levels in combos {
                let level_of = |f: usize| inside.iter().position(|&g| g == f).map(|place| levels[place]);
                let row: Vec<Dd> = self.cross.keep.iter().map(|&j| model.columns[j].at(level_of, |f| centers[f])).collect();
                let l = self.cross.combination(&row);
                let estimate = self.fit.fixed(&l, self.adjusted);
                let value = estimate.value + model.origin;
                let s = summary(&estimate, value, model.input.level);
                means.push(MixedMean {
                    levels,
                    mean: model.back(value),
                    se: model.back(s.se),
                    df: s.df,
                    lower: model.back(value - s.half),
                    upper: model.back(value + s.half),
                });
                rows.push(l);
            }
            all.push(MixedMeans { term, factors: inside, means });
            combinations.push(rows);
        }
        (all, combinations)
    }

    /// Tukey's comparisons of each fixed factor's fitted means, each on its own degrees of freedom.
    fn tukey(&self, means: &[MixedMeans], combinations: &[Vec<Vec<Dd>>]) -> Vec<MixedComparison> {
        let model = self.model;
        let alpha = 1.0 - model.input.level;
        let root2 = std::f64::consts::SQRT_2;
        let mut out = Vec::new();
        for (term_means, rows) in means.iter().zip(combinations) {
            let [factor] = term_means.factors[..] else { continue };
            let k = rows.len();
            let range = UpperRange::new(k as f64);
            // Pairs that share their degrees of freedom share the critical value.
            let mut critical: Vec<(f64, f64)> = Vec::new();
            let (mut pairs, mut tested) = (Vec::new(), Vec::new());
            for a in 0..k {
                for b in a + 1..k {
                    let contrast: Vec<Dd> = rows[b].iter().zip(&rows[a]).map(|(&x, &y)| x - y).collect();
                    let estimate = self.fit.fixed(&contrast, self.adjusted);
                    let s = summary(&estimate, estimate.value, model.input.level);
                    let q = s.df.map(|df| match critical.iter().find(|(at, _)| (at - df).abs() <= 1e-12 * df) {
                        Some(&(_, q)) => q,
                        None => {
                            let q = range.isf(alpha, df);
                            critical.push((df, q));
                            q
                        }
                    });
                    let p = s.t.zip(s.df).map(|(t, df)| range.sf(t.abs() * root2, df)).and_then(finite);
                    if let Some(p) = p {
                        tested.push((a, b, p));
                    }
                    let half = q.map(|q| q * s.se / root2);
                    pairs.push(MixedPair {
                        pair: TukeyPair {
                            i: a,
                            j: b,
                            diff: model.back(estimate.value),
                            se: model.back(s.se),
                            lower: half.and_then(|half| model.back(estimate.value - half)),
                            upper: half.and_then(|half| model.back(estimate.value + half)),
                            t: s.t,
                            p,
                        },
                        df: s.df,
                    });
                }
            }
            let centers: Vec<f64> = term_means.means.iter().map(|m| m.mean.unwrap_or(f64::NAN)).collect();
            let grouping = (tested.len() == pairs.len() && centers.iter().all(|m| m.is_finite()))
                .then(|| grouping(&centers, &tested, alpha))
                .flatten();
            out.push(MixedComparison { term: term_means.term, factor, pairs, grouping });
        }
        out
    }

    fn predictions(&self, new: &NewRows, c: usize, factors: &[Factor], level: f64) -> Result<Vec<MixedPrediction>, EngineError> {
        let model = self.model;
        let m = new.rows.len();
        let fixed_levels =
            |f: usize| new.factors[f].iter().all(|code| factors[f].random || code.is_some_and(|code| code < factors[f].levels.len()));
        if new.continuous.len() != c
            || new.factors.len() != factors.len()
            || new.continuous.iter().any(|col| col.len() != m || col.iter().any(|v| !v.is_finite()))
            || new.factors.iter().any(|col| col.len() != m)
            || !(0..factors.len()).all(fixed_levels)
        {
            return Err(err("Each row to predict needs every covariate and a level of each fixed factor the data have."));
        }
        let farthest = self.cross.farthest();
        // Only the fixed factors' levels, with those they are nested in, must be in the data.
        for (f, span) in model.span.iter().enumerate() {
            if span.iter().any(|&g| factors[g].random) {
                continue;
            }
            let known = places((0..model.n).map(|i| span.iter().map(|&g| factors[g].codes[i]).collect()).collect()).0;
            for i in 0..m {
                let own: Vec<usize> = span.iter().filter_map(|&g| new.factors[g][i]).collect();
                if known.binary_search(&own).is_err() {
                    return Err(EngineError::new(format!(
                        "Row {} has the level {} of a nested factor where the data do not have it.",
                        new.rows[i],
                        new.factors[f][i].and_then(|code| factors[f].levels.get(code)).cloned().unwrap_or_default()
                    )));
                }
            }
        }
        Ok((0..m)
            .map(|i| {
                let level_of = |f: usize| new.factors[f][i];
                let row: Vec<Dd> = self
                    .cross
                    .keep
                    .iter()
                    .map(|&j| model.columns[j].at(level_of, |f| Dd::new(ldexp(new.continuous[f][i], model.sx[f]))))
                    .collect();
                let l = self.cross.combination(&row);
                let at: Vec<Option<Level>> = model
                    .inside
                    .iter()
                    .zip(&model.seen)
                    .map(|(inside, seen)| {
                        let own: Option<Vec<usize>> = inside.iter().map(|&f| level_of(f)).collect();
                        Some(own.and_then(|own| seen.binary_search(&own).ok()).map_or(Level::New, Level::Seen))
                    })
                    .collect();
                let marginal = self.fit.fixed(&l, false).value + model.origin;
                let estimate = self.fit.predict(&l, &at, false);
                let value = estimate.value + model.origin;
                let s = summary(&estimate, value, level);
                let wide = summary(&self.fit.predict(&l, &at, true), value, level);
                MixedPrediction {
                    row: new.rows[i],
                    fit: model.back(value),
                    marginal: model.back(marginal),
                    se: model.back(s.se),
                    df: s.df,
                    lower: model.back(value - s.half),
                    upper: model.back(value + s.half),
                    pi_lower: model.back(value - wide.half),
                    pi_upper: model.back(value + wide.half),
                    new_level: at.contains(&Some(Level::New)),
                    beyond: self.cross.reach(&l) > farthest * (1.0 + 1e-9),
                }
            })
            .collect())
    }
}
