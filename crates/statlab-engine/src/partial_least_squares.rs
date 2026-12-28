//! Stat › Regression › Partial least squares (P11): one or more responses on predictors that move
//! together, or that outnumber the rows, through a few components chosen by cross-validation.
//!
//! - The model is the one NIPALS builds (H. Wold; Geladi and Kowalski, Analytica Chimica Acta 185,
//!   1986, pp. 1–17), as common quality software's help describes it: every column centred and over
//!   its standard deviation; each component's weights w the direction in the predictors (length 1)
//!   that shares the most with the responses, its scores t = Xw, the loadings p = Xᵀt/tᵀt and
//!   q = Yᵀt/tᵀt, and what t explains taken off both before the next. The standardized
//!   coefficients are W(PᵀW)⁻¹Qᵀ. Categorical predictors are (1, 0) indicators against their first
//!   level.
//! - It is worked on the cross-products rather than the rows (Dayal and MacGregor, Journal of
//!   Chemometrics 11, 1997, pp. 73–85, their second algorithm), in double-double, with each weight
//!   made orthogonal to those before it again, so predictors that nearly repeat each other keep
//!   their digits. With several responses the direction is the largest eigenvector of YᵀXXᵀY,
//!   which NIPALS's own iteration converges to; its sign gives the largest response loading a plus.
//! - Components stop where the predictors share nothing more with the responses (10⁻¹² of a
//!   correlation) or no degrees of freedom would be left.
//! - Cross-validation leaves out one row, a run of rows or a group at a time, and centres and scales
//!   the rest anew, so a row left out has no say in its own prediction: PRESS, and the predicted R²
//!   = 1 − PRESS/SST, its mean over the responses choosing the number of components (the fewest,
//!   when equal). Each part's cross-products are the whole's less its rows'.
//! - A predictor with one value in every row is left out, and in a part where the rest have one
//!   value it takes no part.
//! - The fit's standard error is s·√h, h = 1/n + Σt²/tᵀt the leverage and s² the error's mean square
//!   on n − m − 1 degrees of freedom, as if the scores had been given: the components were chosen by
//!   looking at the responses, so the intervals and the F test are somewhat hopeful.
//! - VIP, a predictor's importance in the projection, is √(p·Σ SSₐwₐⱼ²/Σ SSₐ), SSₐ what component a
//!   explains of the responses; its squares average 1.
//!
//! The Show-code Python is in statlab-report's `scripts/partial_least_squares.rs`;
//! scripts/references/partialLeastSquares.py holds the numbers to mpmath's, by Krylov subspaces for
//! one response and by explicit deflation for several, and to Abdi's (2003) worked example.

use serde::{Deserialize, Serialize};
use statlab_core::double_double::{Dd, sum};
use statlab_core::elementary::as_written;
use statlab_core::scipy::t_quantile;

use crate::EngineError;
use crate::anova::f_sf;
use crate::fit_regression::{Categorical, Predict};
use crate::principal_components::{binary_exponent, cross_products, crosses, jacobi, must_turn};

/// The most responses, and the most columns the predictors may make.
pub const MOST_RESPONSES: usize = 10;
pub const MOST_TERMS: usize = 300;
/// The most components to try.
pub const MOST_COMPONENTS: usize = 50;
/// How many components are tried when none is given, as common quality software does.
pub const USUAL_COMPONENTS: usize = 10;
const LARGEST: f64 = 1e150;
const SMALLEST: f64 = 1e-150;
/// The covariance, in correlation units, that still makes a component.
const NOTHING_SHARED: f64 = 1e-12;
/// An error sum of squares at most this share of the total, (8ε)², is 0.
const ROUNDING: f64 = 64.0 * f64::EPSILON * f64::EPSILON;
/// A residual at most this share of the response's standard deviation is 0: the arithmetic's rounding.
const ROUNDING_LEFT: f64 = 1e-20;
/// Multiplications cross-validation may take: a few seconds in a browser.
const MOST_WORK: f64 = 1.5e8;
/// A column whose spread falls to this share without the rows left out is summed again from the rest.
const CANCELLED: f64 = 1e-10;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PartialLeastSquaresInput {
    /// Each response's values.
    pub y: Vec<Vec<f64>>,
    #[serde(default)]
    pub continuous: Vec<Vec<f64>>,
    #[serde(default)]
    pub categorical: Vec<Categorical>,
    /// Each row's place in the worksheet (1, 2, … when left out).
    #[serde(default)]
    pub rows: Vec<usize>,
    /// The most components to try, or with no validation the number to use; up to 10 when missing.
    #[serde(default)]
    pub components: Option<usize>,
    pub validation: Validation,
    pub confidence: f64,
    /// New settings to predict the responses at.
    #[serde(default)]
    pub predict: Option<Predict>,
}

/// How the number of components is chosen.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Validation {
    /// Every component asked for.
    None,
    /// Each row left out once.
    One,
    /// Each run of `size` rows left out once.
    Runs { size: usize },
    /// Each group of rows left out once: every row's group.
    Groups { codes: Vec<usize> },
}

/// One column the predictors make: a continuous predictor, or a categorical one's level after the
/// first, each predictor by its place (the continuous ones first).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Term {
    pub predictor: usize,
    pub level: Option<usize>,
    /// It has more than one value.
    pub varies: bool,
}

/// The model with this many components.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Size {
    pub components: usize,
    /// The share of the predictors' variance the components hold.
    pub x_variance: f64,
    /// Each response's.
    pub ss_error: Vec<f64>,
    pub r_squared: Vec<f64>,
    pub press: Option<Vec<f64>>,
    pub r_squared_pred: Option<Vec<f64>>,
    /// The mean of the responses' predicted R².
    pub average: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Response {
    pub mean: f64,
    pub sd: f64,
    pub constant: f64,
    /// For each term, 0 for one that does not vary.
    pub coefficients: Vec<f64>,
    pub standardized: Vec<f64>,
    pub ss_regression: f64,
    pub ss_error: f64,
    pub ss_total: f64,
    pub df_error: usize,
    pub s: f64,
    pub f: Option<f64>,
    pub p: Option<f64>,
    pub r_squared: f64,
    pub r_squared_pred: Option<f64>,
    /// The typical size of a cross-validated prediction's error, √(PRESS/n).
    pub prediction_error: Option<f64>,
    pub fits: Vec<f64>,
    pub residuals: Vec<f64>,
    pub standardized_residuals: Vec<Option<f64>>,
    /// Each row predicted from the model without it.
    pub validated: Option<Vec<f64>>,
}

/// A response at a new setting.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Predicted {
    pub fit: f64,
    pub se: f64,
    pub lower: f64,
    pub upper: f64,
    pub pi_lower: f64,
    pub pi_upper: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewRow {
    pub row: usize,
    /// Farther from the middle of the rows fitted than any of them, in the components.
    pub beyond: bool,
    pub responses: Vec<Predicted>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pair {
    pub first: usize,
    pub second: usize,
    pub correlation: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PartialLeastSquaresOutput {
    pub n: usize,
    pub terms: Vec<Term>,
    /// The number of components of the model below.
    pub chosen: usize,
    /// The fewest whose mean predicted R² comes within a point of the best.
    pub close: Option<usize>,
    /// How many times part of the rows was left out.
    pub parts: Option<usize>,
    pub sizes: Vec<Size>,
    pub responses: Vec<Response>,
    /// Each component's weights and loadings by term, scores by row and loadings by response.
    pub weights: Vec<Vec<f64>>,
    pub loadings: Vec<Vec<f64>>,
    pub scores: Vec<Vec<f64>>,
    pub response_loadings: Vec<Vec<f64>>,
    /// Each term's importance in the projection.
    pub importance: Vec<f64>,
    pub leverage: Vec<f64>,
    pub rows: Vec<usize>,
    /// The two predictors' columns that move together the most.
    pub together: Option<Pair>,
    pub predictions: Vec<NewRow>,
}

/// A column centred in double-double, in units of a power of two.
struct Centred {
    /// The values are x·2^−shift.
    shift: i32,
    mean: Dd,
    from: Vec<Dd>,
}

fn centred(values: &[f64]) -> Centred {
    let shift = binary_exponent(values.iter().fold(0.0f64, |m, v| m.max(v.abs())));
    let written: Vec<Dd> = values.iter().map(|&v| as_written(v).scale(-shift)).collect();
    let origin = written[0];
    let from: Vec<Dd> = written.iter().map(|&v| v - origin).collect();
    let mean = sum(from.iter().copied()) / Dd::new(values.len() as f64);
    Centred { shift, mean: origin + mean, from: from.iter().map(|&d| d - mean).collect() }
}

/// The means' departures from the whole's and the centred cross-products of some of the rows.
struct Moments {
    n: f64,
    x_mean: Vec<Dd>,
    y_mean: Vec<Dd>,
    /// Σ x x, p × p; Σ x y, p × r; Σ y², r.
    xx: Vec<Vec<Dd>>,
    xy: Vec<Vec<Dd>>,
    yy: Vec<Dd>,
}

/// One component, on standardized columns.
struct Component {
    /// Weights, of length 1, and as they apply to the predictors themselves rather than what is left.
    w: Vec<Dd>,
    r: Vec<Dd>,
    p: Vec<Dd>,
    q: Vec<Dd>,
    /// The scores' variance.
    variance: Dd,
}

/// What the columns are divided by: their standard deviations, none for one that does not vary.
fn spreads(squares: impl Iterator<Item = Dd>, n: f64) -> Vec<Option<Dd>> {
    squares.map(|ss| (ss.to_f64() > 0.0).then(|| (ss / Dd::new(n - 1.0)).sqrt())).collect()
}

/// The components, up to `most`, of the standardized rows behind `moments`.
fn components(moments: &Moments, x_sd: &[Option<Dd>], y_sd: &[Option<Dd>], most: usize) -> Vec<Component> {
    let (p, r) = (x_sd.len(), y_sd.len());
    let over = |sd: &[Option<Dd>]| -> Vec<Dd> { sd.iter().map(|sd| sd.map_or(Dd::ZERO, |sd| Dd::ONE / sd)).collect() };
    let (by_x, by_y) = (over(x_sd), over(y_sd));
    let df = Dd::new(moments.n - 1.0);
    let correlations: Vec<Vec<Dd>> = (0..p).map(|i| (0..p).map(|j| moments.xx[i][j] * by_x[i] * by_x[j] / df).collect()).collect();
    // What the predictors and responses still share, by response.
    let mut shared: Vec<Vec<Dd>> = (0..r).map(|k| (0..p).map(|j| moments.xy[j][k] * by_x[j] * by_y[k] / df).collect()).collect();
    let mut found: Vec<Component> = Vec::new();
    while found.len() < most {
        let mut direction = if r == 1 {
            vec![Dd::ONE]
        } else {
            let (values, vectors) = jacobi(&cross_products(&shared, Dd::ONE));
            let first = (1..r).fold(0, |best, k| if (values[k] - values[best]).to_f64() > 0.0 { k } else { best });
            vectors.iter().map(|row| row[first]).collect()
        };
        if must_turn(&direction.iter().map(|d| d.to_f64()).collect::<Vec<_>>()) {
            direction.iter_mut().for_each(|d| *d = -*d);
        }
        let mut w: Vec<Dd> = (0..p).map(|j| sum((0..r).map(|k| shared[k][j] * direction[k]))).collect();
        let length = dot(&w, &w).sqrt();
        if length.to_f64() <= NOTHING_SHARED {
            break;
        }
        w.iter_mut().for_each(|v| *v = *v / length);
        // Orthogonal to the weights before it, which rounding forgets once they fit well.
        for _ in 0..2 {
            for before in &found {
                let along = dot(&w, &before.w);
                w.iter_mut().zip(&before.w).for_each(|(v, b)| *v = *v - along * *b);
            }
            let length = dot(&w, &w).sqrt();
            w.iter_mut().for_each(|v| *v = *v / length);
        }
        let mut rotated = w.clone();
        for before in &found {
            let along = dot(&w, &before.p);
            rotated.iter_mut().zip(&before.r).for_each(|(v, b)| *v = *v - along * *b);
        }
        let rows: Vec<&[Dd]> = correlations.iter().map(Vec::as_slice).collect();
        let along = crosses(&rotated, &rows);
        let variance = dot(&rotated, &along);
        if variance.to_f64().is_nan() || variance.to_f64() <= 0.0 {
            break;
        }
        let loadings: Vec<Dd> = along.iter().map(|&v| v / variance).collect();
        let q: Vec<Dd> = shared.iter().map(|own| dot(&rotated, own) / variance).collect();
        for (own, &q) in shared.iter_mut().zip(&q) {
            let share = variance * q;
            own.iter_mut().zip(&loadings).for_each(|(v, &p)| *v = *v - share * p);
        }
        found.push(Component { w, r: rotated, p: loadings, q, variance });
    }
    found
}

/// A sum of squares, 0 when only the arithmetic's rounding is left of `total`.
fn settled(left: Dd, total: Dd) -> Dd {
    if left.to_f64() <= ROUNDING * total.to_f64() { Dd::ZERO } else { left }
}

fn dot(a: &[Dd], b: &[Dd]) -> Dd {
    sum(a.iter().zip(b).map(|(x, y)| *x * *y))
}

/// The moments of the rows outside `part`, from the whole's.
fn without(whole: &Moments, x: &[Centred], y: &[Centred], raw: &Raw, part: &[usize], outside: &dyn Fn(usize) -> bool) -> Moments {
    let n = whole.n - part.len() as f64;
    let less = |columns: &[Centred]| -> Vec<Dd> { columns.iter().map(|c| sum(part.iter().map(|&i| c.from[i]))).collect() };
    let (x_out, y_out) = (less(x), less(y));
    let left = |a: &Centred, b: &Centred, total: Dd, a_out: Dd, b_out: Dd| {
        total - sum(part.iter().map(|&i| a.from[i] * b.from[i])) - a_out * b_out / Dd::new(n)
    };
    let (p, r) = (x.len(), y.len());
    let mut xx = vec![vec![Dd::ZERO; p]; p];
    for i in 0..p {
        for j in i..p {
            xx[i][j] = left(&x[i], &x[j], whole.xx[i][j], x_out[i], x_out[j]);
            xx[j][i] = xx[i][j];
        }
    }
    let mut xy: Vec<Vec<Dd>> = (0..p).map(|j| (0..r).map(|k| left(&x[j], &y[k], whole.xy[j][k], x_out[j], y_out[k])).collect()).collect();
    let mut yy: Vec<Dd> = (0..r).map(|k| left(&y[k], &y[k], whole.yy[k], y_out[k], y_out[k])).collect();
    let x_mean: Vec<Dd> = x_out.iter().map(|&v| -(v / Dd::new(n))).collect();
    let y_mean: Vec<Dd> = y_out.iter().map(|&v| -(v / Dd::new(n))).collect();
    // A column whose spread lay in the rows left out: nothing of it is left, or what is left has lost
    // its digits to theirs, and is summed again.
    let rest: Vec<usize> = (0..whole.n as usize).filter(|&i| outside(i)).collect();
    let again = |c: &Centred, mean: Dd| -> Vec<Dd> { rest.iter().map(|&i| c.from[i] - mean).collect() };
    let lost_x: Vec<usize> = (0..p).filter(|&j| xx[j][j].to_f64() <= CANCELLED * whole.xx[j][j].to_f64()).collect();
    let lost_y: Vec<usize> = (0..r).filter(|&k| yy[k].to_f64() <= CANCELLED * whole.yy[k].to_f64()).collect();
    if !lost_x.is_empty() || !lost_y.is_empty() {
        let xs: Vec<Vec<Dd>> = (0..p).map(|j| again(&x[j], x_mean[j])).collect();
        let ys: Vec<Vec<Dd>> = (0..r).map(|k| again(&y[k], y_mean[k])).collect();
        let flat = |values: &[f64]| rest.iter().all(|&i| values[i] == values[rest[0]]);
        for &j in &lost_x {
            let constant = flat(&raw.x[j]);
            for i in 0..p {
                xx[i][j] = if constant { Dd::ZERO } else { dot(&xs[i], &xs[j]) };
                xx[j][i] = xx[i][j];
            }
            for k in 0..r {
                xy[j][k] = if constant { Dd::ZERO } else { dot(&xs[j], &ys[k]) };
            }
        }
        for &k in &lost_y {
            let constant = flat(&raw.y[k]);
            yy[k] = if constant { Dd::ZERO } else { dot(&ys[k], &ys[k]) };
            for j in 0..p {
                if constant {
                    xy[j][k] = Dd::ZERO;
                } else if xx[j][j].to_f64() > 0.0 {
                    xy[j][k] = dot(&xs[j], &ys[k]);
                }
            }
        }
    }
    Moments { n, x_mean, y_mean, xx, xy, yy }
}

/// The columns as they were given, to tell one value from several.
struct Raw {
    x: Vec<Vec<f64>>,
    y: Vec<Vec<f64>>,
}

#[allow(clippy::needless_range_loop, reason = "a row's or a component's index reads several lists at once")]
pub fn partial_least_squares(input: &PartialLeastSquaresInput) -> Result<PartialLeastSquaresOutput, EngineError> {
    let n = input.y.first().map_or(0, Vec::len);
    let r = input.y.len();
    if r == 0 || r > MOST_RESPONSES {
        return Err(EngineError::new(format!("Choose from 1 to {MOST_RESPONSES} responses.")));
    }
    if input.y.iter().any(|own| own.len() != n)
        || input.continuous.iter().any(|own| own.len() != n)
        || input.categorical.iter().any(|own| own.codes.len() != n || own.codes.iter().any(|&code| code >= own.levels.len()))
        || (!input.rows.is_empty() && input.rows.len() != n)
    {
        return Err(EngineError::new("Every column needs a value in each row."));
    }
    if n < 3 {
        return Err(EngineError::new("Partial least squares needs at least 3 rows with a value in every column."));
    }
    if !(input.confidence > 0.0 && input.confidence < 1.0) {
        return Err(EngineError::new("The confidence level must be between 0 and 1."));
    }
    let all = || input.y.iter().chain(&input.continuous);
    if all().flatten().any(|v| !v.is_finite()) {
        return Err(EngineError::new("The values must be numbers."));
    }
    let size = |own: &[f64]| own.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    if all().any(|own| size(own) > LARGEST || (size(own) > 0.0 && size(own) < SMALLEST)) {
        return Err(EngineError::new("The values are too large or too small to fit components to: record them in other units."));
    }

    // The columns: each continuous predictor, and each categorical one's levels after the first.
    let mut terms: Vec<Term> = (0..input.continuous.len()).map(|predictor| Term { predictor, level: None, varies: true }).collect();
    let mut raw = Raw { x: input.continuous.clone(), y: input.y.clone() };
    for (place, own) in input.categorical.iter().enumerate() {
        for level in 1..own.levels.len() {
            terms.push(Term { predictor: input.continuous.len() + place, level: Some(level), varies: true });
            raw.x.push(own.codes.iter().map(|&code| f64::from(code == level)).collect());
        }
    }
    if terms.len() > MOST_TERMS {
        return Err(EngineError::new(format!("The predictors make {} columns, more than the {MOST_TERMS} allowed.", terms.len())));
    }
    for (term, own) in terms.iter_mut().zip(&raw.x) {
        term.varies = own.iter().any(|&v| v != own[0]);
    }
    if raw.y.iter().any(|own| own.iter().all(|&v| v == own[0])) {
        return Err(EngineError::new("A response is the same in every row, so there is nothing to predict."));
    }
    let used: Vec<usize> = (0..terms.len()).filter(|&j| terms[j].varies).collect();
    if used.is_empty() {
        return Err(EngineError::new("Every predictor is the same in every row, so none can tell the rows apart."));
    }
    raw.x = used.iter().map(|&j| std::mem::take(&mut raw.x[j])).collect();
    let p = used.len();

    if input.components.is_some_and(|most| !(1..=MOST_COMPONENTS).contains(&most)) {
        return Err(EngineError::new(format!("Give from 1 to {MOST_COMPONENTS} components.")));
    }
    let most = input.components.unwrap_or(USUAL_COMPONENTS).min(p).min(n - 2);
    let parts: Option<Vec<Vec<usize>>> = match &input.validation {
        Validation::None => None,
        Validation::One => Some((0..n).map(|i| vec![i]).collect()),
        Validation::Runs { size } => {
            if *size == 0 || 2 * size > n {
                return Err(EngineError::new("Leave out runs of at least 1 row and at most half of them."));
            }
            Some((0..n).collect::<Vec<_>>().chunks(*size).map(<[usize]>::to_vec).collect())
        }
        Validation::Groups { codes } => {
            if codes.len() != n {
                return Err(EngineError::new("Every column needs a value in each row."));
            }
            let mut names: Vec<usize> = codes.clone();
            names.sort_unstable();
            names.dedup();
            if names.len() < 2 {
                return Err(EngineError::new("Cross-validation needs at least 2 groups of rows."));
            }
            Some(names.iter().map(|name| (0..n).filter(|&i| codes[i] == *name).collect()).collect())
        }
    };
    if parts.as_ref().is_some_and(|parts| parts.iter().any(|part| n - part.len() < 2)) {
        return Err(EngineError::new("Cross-validation needs at least 2 rows outside each group."));
    }
    // The cross-products of every row, and each part's components.
    let squares = (p * p) as f64;
    if 2.0 * n as f64 * squares > MOST_WORK {
        return Err(EngineError::new("There are too many rows and predictors to fit together: use fewer rows or fewer predictors."));
    }
    if let Some(parts) = &parts {
        let each = squares * (most + 3) as f64;
        if parts.len() as f64 * each > MOST_WORK {
            let fewest = (n as f64 * each / MOST_WORK).ceil();
            return Err(EngineError::new(format!(
                "Leaving out so few rows at a time would take too long with this many rows and predictors: leave out runs of {fewest} rows or more."
            )));
        }
    }

    let x: Vec<Centred> = raw.x.iter().map(|own| centred(own)).collect();
    let y: Vec<Centred> = raw.y.iter().map(|own| centred(own)).collect();
    let whole = {
        let from: Vec<Vec<Dd>> = x.iter().map(|c| c.from.clone()).collect();
        let responses: Vec<&[Dd]> = y.iter().map(|c| c.from.as_slice()).collect();
        Moments {
            n: n as f64,
            x_mean: vec![Dd::ZERO; p],
            y_mean: vec![Dd::ZERO; r],
            xy: from.iter().map(|own| crosses(own, &responses)).collect(),
            xx: cross_products(&from, Dd::ONE),
            yy: y.iter().map(|c| dot(&c.from, &c.from)).collect(),
        }
    };
    let x_sd = spreads((0..p).map(|j| whole.xx[j][j]), whole.n);
    let y_sd = spreads(whole.yy.iter().copied(), whole.n);
    let model = components(&whole, &x_sd, &y_sd, most);
    if model.is_empty() {
        return Err(EngineError::new("No predictor moves with the responses in these rows, so there is no component to build."));
    }
    let tried = model.len();
    let df = Dd::new(whole.n - 1.0);
    let (x_by, y_by): (Vec<Dd>, Vec<Dd>) =
        (x_sd.iter().map(|s| s.unwrap_or(Dd::ONE)).collect(), y_sd.iter().map(|s| s.unwrap_or(Dd::ONE)).collect());

    // Each component's scores; each response's fits, as departures from its mean, component by
    // component; and what each leaves.
    let scores: Vec<Vec<Dd>> = model
        .iter()
        .map(|own| {
            let by: Vec<Dd> = own.r.iter().zip(&x_by).map(|(&r, &sd)| r / sd).collect();
            (0..n).map(|i| sum((0..p).map(|j| x[j].from[i] * by[j]))).collect()
        })
        .collect();
    let mut fitted = vec![vec![vec![Dd::ZERO; n]; r]; tried];
    let mut errors = vec![vec![Dd::ZERO; r]; tried];
    for a in 0..tried {
        for k in 0..r {
            let step = model[a].q[k] * y_by[k];
            for i in 0..n {
                let before = if a == 0 { Dd::ZERO } else { fitted[a - 1][k][i] };
                fitted[a][k][i] = before + scores[a][i] * step;
            }
            let left = sum((0..n).map(|i| (y[k].from[i] - fitted[a][k][i]).square()));
            errors[a][k] = settled(left, whole.yy[k]);
        }
    }

    // Cross-validation: every row predicted by the components of the rows outside its part.
    let validated: Option<Vec<Vec<Vec<Dd>>>> = parts.as_ref().map(|parts| {
        let mut out = vec![vec![vec![Dd::ZERO; n]; r]; tried];
        let mut part_of = vec![0; n];
        for (own, part) in parts.iter().enumerate() {
            part.iter().for_each(|&i| part_of[i] = own);
        }
        for (own, part) in parts.iter().enumerate() {
            let rest = without(&whole, &x, &y, &raw, part, &|i| part_of[i] != own);
            let x_sd = spreads((0..p).map(|j| rest.xx[j][j]), rest.n);
            let y_sd = spreads(rest.yy.iter().copied(), rest.n);
            let model = components(&rest, &x_sd, &y_sd, tried);
            for &i in part {
                let z: Vec<Dd> = (0..p).map(|j| x_sd[j].map_or(Dd::ZERO, |sd| (x[j].from[i] - rest.x_mean[j]) / sd)).collect();
                let mut fits = rest.y_mean.clone();
                for a in 0..tried {
                    if let Some(own) = model.get(a) {
                        let score = dot(&z, &own.r);
                        for k in 0..r {
                            fits[k] = fits[k] + score * own.q[k] * y_sd[k].unwrap_or(Dd::ZERO);
                        }
                    }
                    for k in 0..r {
                        out[a][k][i] = fits[k];
                    }
                }
            }
        }
        out
    });
    let press: Option<Vec<Vec<Dd>>> = validated.as_ref().map(|validated| {
        validated
            .iter()
            .map(|own| (0..r).map(|k| settled(sum((0..n).map(|i| (y[k].from[i] - own[k][i]).square())), whole.yy[k])).collect())
            .collect()
    });
    let share = |left: Dd, k: usize| (Dd::ONE - left / whole.yy[k]).to_f64();
    let squares = |value: Dd, k: usize| value.scale(2 * y[k].shift).to_f64();
    let mut held = Dd::ZERO;
    let sizes: Vec<Size> = (0..tried)
        .map(|a| {
            held = held + model[a].variance * dot(&model[a].p, &model[a].p);
            let predicted: Option<Vec<f64>> = press.as_ref().map(|press| (0..r).map(|k| share(press[a][k], k)).collect());
            Size {
                components: a + 1,
                x_variance: (held / Dd::new(p as f64)).to_f64(),
                ss_error: (0..r).map(|k| squares(errors[a][k], k)).collect(),
                r_squared: (0..r).map(|k| share(errors[a][k], k)).collect(),
                press: press.as_ref().map(|press| (0..r).map(|k| squares(press[a][k], k)).collect()),
                average: press
                    .as_ref()
                    .map(|press| (Dd::ONE - sum((0..r).map(|k| press[a][k] / whole.yy[k])) / Dd::new(r as f64)).to_f64()),
                r_squared_pred: predicted,
            }
        })
        .collect();
    let averages: Vec<f64> = sizes.iter().filter_map(|size| size.average).collect();
    let best = averages.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let chosen = averages.iter().position(|&own| own >= best - NOTHING_SHARED).map_or(tried, |a| a + 1);
    let close = averages.iter().position(|&own| own >= best - 0.01).map(|a| a + 1);

    let m = chosen;
    let model = &model[..m];
    let everywhere = |own: &[Dd]| -> Vec<f64> {
        let mut out = vec![0.0; terms.len()];
        used.iter().zip(own).for_each(|(&j, v)| out[j] = v.to_f64());
        out
    };
    let leverage: Vec<Dd> =
        (0..n).map(|i| Dd::ONE / Dd::new(whole.n) + sum((0..m).map(|a| scores[a][i].square() / (model[a].variance * df)))).collect();
    let farthest = leverage.iter().map(|h| h.to_f64()).fold(0.0, f64::max);
    let df_error = n - m - 1;
    let explained: Vec<Dd> = model.iter().map(|own| own.variance * dot(&own.q, &own.q)).collect();
    let importance: Vec<Dd> = (0..p)
        .map(|j| (Dd::new(p as f64) * sum((0..m).map(|a| explained[a] * model[a].w[j].square())) / sum(explained.iter().copied())).sqrt())
        .collect();

    let mut slopes: Vec<Vec<Dd>> = Vec::new();
    let mut deviations: Vec<Dd> = Vec::new();
    let responses: Vec<Response> = (0..r)
        .map(|k| {
            let own = &y[k];
            let error = errors[m - 1][k];
            let regression = whole.yy[k] - error;
            let variance = error / Dd::new(df_error as f64);
            let s = variance.sqrt();
            let standardized: Vec<Dd> = (0..p).map(|j| sum(model.iter().map(|c| c.r[j] * c.q[k]))).collect();
            // In the units of the shifted columns.
            let raw: Vec<Dd> = (0..p).map(|j| standardized[j] * y_by[k] / x_by[j]).collect();
            let constant = own.mean - sum((0..p).map(|j| raw[j] * x[j].mean));
            let f = (error.to_f64() > 0.0).then(|| (regression / Dd::new(m as f64) / variance).to_f64());
            let up = |v: Dd| v.scale(own.shift).to_f64();
            let residuals: Vec<Dd> = (0..n)
                .map(|i| {
                    let left = own.from[i] - fitted[m - 1][k][i];
                    if error.to_f64() > 0.0 && left.to_f64().abs() > ROUNDING_LEFT * y_by[k].to_f64() { left } else { Dd::ZERO }
                })
                .collect();
            let out = Response {
                mean: up(own.mean),
                sd: up(y_by[k]),
                constant: up(constant),
                coefficients: {
                    let units: Vec<Dd> = raw.iter().zip(&x).map(|(b, x)| b.scale(own.shift - x.shift)).collect();
                    everywhere(&units)
                },
                standardized: everywhere(&standardized),
                ss_regression: squares(regression, k),
                ss_error: squares(error, k),
                ss_total: squares(whole.yy[k], k),
                df_error,
                s: up(s),
                f,
                p: f.map(|f| f_sf(f, m as f64, df_error as f64)),
                r_squared: sizes[m - 1].r_squared[k],
                r_squared_pred: sizes[m - 1].r_squared_pred.as_ref().map(|own| own[k]),
                prediction_error: press.as_ref().map(|press| up((press[m - 1][k] / Dd::new(whole.n)).sqrt())),
                fits: (0..n).map(|i| up(own.mean + own.from[i] - residuals[i])).collect(),
                standardized_residuals: (0..n)
                    .map(|i| {
                        let left = Dd::ONE - leverage[i];
                        (error.to_f64() > 0.0 && left.to_f64() > 1e-12).then(|| (residuals[i] / (s * left.sqrt())).to_f64())
                    })
                    .collect(),
                residuals: residuals.iter().map(|&v| up(v)).collect(),
                validated: validated.as_ref().map(|own_fits| (0..n).map(|i| up(own.mean + own_fits[m - 1][k][i])).collect()),
            };
            slopes.push(raw);
            deviations.push(s);
            out
        })
        .collect();

    let together = (p > 1).then(|| {
        let mut best = Pair { first: 0, second: 1, correlation: 0.0 };
        for i in 0..p {
            for j in i + 1..p {
                // Two levels of one predictor are tied to each other by being its levels.
                if terms[used[i]].predictor == terms[used[j]].predictor {
                    continue;
                }
                let own = (whole.xx[i][j] / (whole.xx[i][i] * whole.xx[j][j]).sqrt()).to_f64();
                if own.abs() > best.correlation.abs() + NOTHING_SHARED {
                    best = Pair { first: used[i], second: used[j], correlation: own };
                }
            }
        }
        best
    });

    let mut predictions = Vec::new();
    if let Some(new) = &input.predict {
        let levels: Vec<usize> = input.categorical.iter().map(|own| own.levels.len()).collect();
        new.check(input.continuous.len(), &levels)?;
        if new.continuous.iter().flatten().any(|v| v.abs() > LARGEST) {
            return Err(EngineError::new("The values are too large or too small to fit components to: record them in other units."));
        }
        let t = t_quantile((1.0 + input.confidence) / 2.0, df_error as f64);
        for i in 0..new.len() {
            let from: Vec<Dd> = used
                .iter()
                .zip(&x)
                .map(|(&j, own)| {
                    let value = match terms[j].level {
                        Some(level) => f64::from(new.categorical[terms[j].predictor - input.continuous.len()][i] == level),
                        None => new.continuous[terms[j].predictor][i],
                    };
                    as_written(value).scale(-own.shift) - own.mean
                })
                .collect();
            let z: Vec<Dd> = from.iter().zip(&x_by).map(|(&d, &sd)| d / sd).collect();
            let h = Dd::ONE / Dd::new(whole.n) + sum(model.iter().map(|own| dot(&z, &own.r).square() / (own.variance * df)));
            predictions.push(NewRow {
                row: new.place(i),
                beyond: h.to_f64() > farthest * (1.0 + 1e-9),
                responses: (0..r)
                    .map(|k| {
                        let fit = y[k].mean + dot(&from, &slopes[k]);
                        let (se, single) = (deviations[k] * h.sqrt(), deviations[k] * (Dd::ONE + h).sqrt());
                        let up = |v: Dd| v.scale(y[k].shift).to_f64();
                        Predicted {
                            fit: up(fit),
                            se: up(se),
                            lower: up(fit - se.mul_f64(t)),
                            upper: up(fit + se.mul_f64(t)),
                            pi_lower: up(fit - single.mul_f64(t)),
                            pi_upper: up(fit + single.mul_f64(t)),
                        }
                    })
                    .collect(),
            });
        }
    }

    let numbers = |own: &[Dd]| own.iter().map(|v| v.to_f64()).collect::<Vec<_>>();
    Ok(PartialLeastSquaresOutput {
        n,
        terms: terms.clone(),
        chosen,
        close,
        parts: parts.map(|parts| parts.len()),
        sizes,
        responses,
        weights: model.iter().map(|own| everywhere(&own.w)).collect(),
        loadings: model.iter().map(|own| everywhere(&own.p)).collect(),
        scores: scores[..m].iter().map(|own| numbers(own)).collect(),
        response_loadings: model.iter().map(|own| numbers(&own.q)).collect(),
        importance: everywhere(&importance),
        leverage: numbers(&leverage),
        rows: if input.rows.is_empty() { (1..=n).collect() } else { input.rows.clone() },
        together: together.filter(|pair| pair.correlation != 0.0),
        predictions,
    })
}
