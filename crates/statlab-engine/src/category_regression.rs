//! Stat › Regression › Ordinal logistic regression and Nominal logistic regression (P11): the
//! chance of each category of a response, on continuous and categorical predictors, their products
//! and the continuous predictors' squares, as binary logistic regression builds them.
//!
//! - Ordinal: McCullagh's (1980) proportional odds model g(P(Y ≤ k)) = θₖ + xᵀβ for the K − 1 cuts
//!   between ordered categories, with g the logit, normit or gompit; one β for every cut, and a
//!   positive one makes the lower categories more likely, as common quality software has it.
//! - Nominal: ln(P(Y = k)/P(Y = r)) = θₖ + xᵀβₖ for every category but the reference event r.
//! - Rows with the same value of every predictor in the model are one covariate pattern, their
//!   frequencies added.
//! - Both log-likelihoods are concave (Pratt 1981, Burridge 1981), so the coefficients are found by
//!   Newton's method on the analytic gradient and Hessian, each step halved while it lowers the
//!   likelihood or passes its top. The design's columns are first made orthonormal over the observations in
//!   double-double, so values a billion off or collinear powers cost no digits, and each
//!   observation's part of the gradient is taken without cancellation, so its rounding is relative
//!   to itself however close a chance comes to 0 or 1.
//! - Whether a finite fit exists is settled by a certificate, not by how large the coefficients
//!   grow (see `Problem::exists` and `Problem::separates`): the gradient of an observation is a sum
//!   of its constraints aᵢ, each with a weight λᵢ > 0, where a direction d of the coefficients
//!   never lowers the observation's chance when aᵢᵀd ≥ 0 for each of them. A finite fit exists
//!   exactly when no d ≠ 0 does that for every observation (Albert and Anderson 1984, Haberman
//!   1980), which Stiemke's theorem turns into: when some weights λᵢ > 0 have Σλᵢaᵢ = 0.
//! - Standard errors come from the expected information, as binary logistic regression's and common
//!   quality software's do; for the nominal model and the ordinal logit of two categories the
//!   observed information is the same.
//! - The test of proportional odds is the score test of the model with its own β for every cut
//!   (Peterson and Harrell 1990), which needs no fit of that model, whose chances can cross.
//!
//! Held to Agresti's mental impairment and alligator data, Ashford's coal miners as McCullagh and
//! Nelder fit them, the Learn articles' worked examples, mpmath at 50 digits and SciPy's linear
//! program on hundreds of separated and nearly separated designs
//! (`scripts/references/categoryRegression.py`).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use statlab_core::double_double::{Dd, sum};
use statlab_core::least_squares::least_squares;
use statlab_core::pymath::{ldexp, normal_inv_cdf};
use statlab_core::quadrature::leggauss;
use statlab_core::scipy::{deviance_term, log_ndtr, ndtr};

use crate::EngineError;
use crate::basic_tests::chi2_ge;
use crate::fit_regression::{Categorical, Column, FitRegressionInput, MOST_COLUMNS, Predict, Prepared, Reach, check};
use crate::glm::{FitTest, GlmTest, Ratio};

/// The most categories of the response.
pub const MOST_CATEGORIES: usize = 20;

/// The most Newton steps: a nearly separated fit moves its far chances by about 1 a step on the
/// logit scale.
const MOST_STEPS: usize = 600;

/// The steps after which the certificates are worked in double-double.
const PATIENCE: usize = 40;

/// The largest move of a linear predictor below which the quadratic convergence leaves one step to
/// rounding.
const SETTLED: f64 = 1e-7;

/// The share of the log-likelihood, or of the sums of its slope, that rounding may take.
const FALL: f64 = 1e-12;

/// How many times a step is halved before the fit counts as at rounding.
const MOST_HALVINGS: usize = 60;

/// A constraint within this share of the largest counts as met with equality when a direction of
/// separation is sought.
const FLAT: f64 = 1e-6;

/// What is left of a flat constraint after the others, against its size, below which it says nothing
/// new: the rounding of the doubles, some thousand times over.
const NEW: f64 = 1e-13;

/// The most covariate patterns whose observed and fitted counts are listed.
const MOST_FITS: usize = 30;

/// The most combinations of the groups each predictor's chances are drawn for, the most predictors
/// drawn and the steps across a continuous one.
const MOST_GROUPS: usize = 4;
const MOST_PROFILES: usize = 4;
const PROFILE_STEPS: usize = 40;

/// The most coefficients of the model with its own slopes for every cut that the score test takes.
const MOST_SCORES: usize = 600;

/// Two linear predictors this close are the same.
const TIE: f64 = 1e-10;

/// The largest whole count, 2⁵³.
const MOST_COUNT: f64 = 9_007_199_254_740_992.0;

const SEPARATED: &str = "The predictors separate the categories (completely or nearly), so the coefficients run off without bound and the model cannot be fitted: join categories or levels that hold few observations, leave out the predictor that separates them, or collect more data.";

fn default_level() -> f64 {
    0.95
}

/// A response of categories 0..`categories` in each row, its frequency (1 when none is given), the
/// predictors and terms as binary logistic regression takes them, the link (ordinal) or the
/// reference event (nominal), the confidence level of the intervals and each continuous
/// predictor's step for its odds ratio.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct CategoryInput {
    pub y: Vec<usize>,
    pub categories: usize,
    #[serde(default)]
    pub frequencies: Option<Vec<f64>>,
    #[serde(default)]
    pub link: Option<String>,
    #[serde(default)]
    pub reference: Option<usize>,
    #[serde(default)]
    pub continuous: Vec<Vec<f64>>,
    #[serde(default)]
    pub categorical: Vec<Categorical>,
    pub terms: Vec<Vec<usize>>,
    #[serde(default)]
    pub rows: Vec<usize>,
    #[serde(default = "default_level")]
    pub level: f64,
    #[serde(default)]
    pub units: Vec<f64>,
    /// New settings to predict the chances at.
    #[serde(default)]
    pub predict: Option<Predict>,
}

/// A cut's constant.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Constant {
    pub coef: Option<f64>,
    pub se: Option<f64>,
    pub z: Option<f64>,
    pub p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CategoryCoefficient {
    pub term: Option<usize>,
    pub levels: Vec<usize>,
    pub coef: Option<f64>,
    pub se: Option<f64>,
    pub z: Option<f64>,
    pub p: Option<f64>,
    pub aliased: bool,
}

/// One category against the reference event.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Logit {
    pub category: usize,
    pub coefficients: Vec<CategoryCoefficient>,
    pub ratios: Vec<Ratio>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PatternFit {
    pub pearson: FitTest,
    pub deviance: FitTest,
}

/// The pairs of observations in different categories, by whether the one in the lower category has
/// the larger fitted chance of the lower categories, and the measures made of them.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Association {
    pub concordant: f64,
    pub discordant: f64,
    pub ties: f64,
    pub somers_d: Option<f64>,
    pub gamma: Option<f64>,
    pub tau_a: Option<f64>,
}

/// A category's chance at a new setting, its standard error by the delta method and its interval,
/// taken on the logit of the chance.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Chance {
    pub fit: Option<f64>,
    pub se: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CategoryPrediction {
    pub row: usize,
    /// The most likely category.
    pub category: usize,
    pub chances: Vec<Chance>,
    pub beyond: bool,
}

/// A covariate pattern: its first row with every predictor's value there, the observed counts and the
/// fitted chances.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CategoryFit {
    pub row: usize,
    pub xs: Vec<f64>,
    pub codes: Vec<usize>,
    pub counts: Vec<f64>,
    pub chances: Vec<Option<f64>>,
}

/// The chances across one predictor: a continuous one's range at a combination of the groups, or a
/// categorical one's levels, the other continuous predictors at their means and the other
/// categorical ones at their first levels.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Profile {
    pub predictor: usize,
    pub levels: Vec<Option<usize>>,
    pub xs: Vec<f64>,
    pub chances: Vec<Vec<Option<f64>>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryOutput {
    /// The observations, the rows that hold them, their covariate patterns and the coefficients.
    pub n: f64,
    pub rows: usize,
    pub patterns: usize,
    pub rank: usize,
    pub counts: Vec<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub constants: Option<Vec<Constant>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coefficients: Option<Vec<CategoryCoefficient>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ratios: Option<Vec<Ratio>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logits: Option<Vec<Logit>>,
    pub log_likelihood: Option<f64>,
    pub null_log_likelihood: Option<f64>,
    pub regression: GlmTest,
    pub terms: Vec<GlmTest>,
    /// McFadden's 1 − L/L₀.
    pub r_squared: Option<f64>,
    pub aic: Option<f64>,
    pub aicc: Option<f64>,
    pub bic: Option<f64>,
    pub goodness: PatternFit,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub association: Option<Association>,
    /// The score test of proportional odds (null with two categories, or too many coefficients).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proportional: Option<Option<FitTest>>,
    pub predictions: Option<Vec<CategoryPrediction>>,
    pub fits: Option<Vec<CategoryFit>>,
    pub profiles: Vec<Profile>,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

#[derive(Clone, Copy, PartialEq)]
enum Link {
    Logit,
    Normit,
    Gompit,
}

impl Link {
    fn name(self) -> &'static str {
        match self {
            Link::Logit => "logit",
            Link::Normit => "normit",
            Link::Gompit => "gompit",
        }
    }

    /// g(p) for a start.
    fn eta(self, p: f64) -> f64 {
        match self {
            Link::Logit => (p / (1.0 - p)).ln(),
            Link::Normit => normal_inv_cdf(p),
            Link::Gompit => (-(-p).ln_1p()).ln(),
        }
    }

    /// The density's logarithmic slope f′(η)/f(η).
    fn slope(self, eta: f64) -> f64 {
        match self {
            Link::Logit => -(0.5 * eta).tanh(),
            Link::Normit => -eta,
            Link::Gompit => 1.0 - eta.exp(),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Ordinal(Link),
    Nominal(usize),
}

/// ln(1 + eˣ).
fn softplus(x: f64) -> f64 {
    if x > 0.0 { x + (-x).exp().ln_1p() } else { x.exp().ln_1p() }
}

/// φ(x)/(1 − Φ(x)): directly to 5, beyond by Laplace's continued fraction, all of whose terms are
/// positive.
fn hazard(x: f64) -> f64 {
    if x < 5.0 {
        return (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt() / ndtr(-x);
    }
    let mut t = 0.0;
    for k in (1..=60).rev() {
        t = k as f64 / (x + t);
    }
    x + t
}

/// A category's chance π between two cuts of the linear predictor (none at the ends), as its
/// logarithm, and f/π at the cut below it and the one above: the weights of its two constraints.
#[derive(Clone, Copy, Debug)]
struct Cell {
    ln_pi: f64,
    below: f64,
    above: f64,
}

/// The category between the cuts `low` and `high`, `gap` apart, without cancellation: the logit's
/// as F(b)·(1 − F(a))·(1 − e^(a−b)), the gompit's as (1 − F(a))·(1 − e^(e^a − e^b)), and the
/// normit's from the smaller tails, or across a narrow category by Gauss-Legendre quadrature about
/// its middle.
fn cell(link: Link, low: Option<f64>, high: Option<f64>, gap: f64, rule: &(Vec<f64>, Vec<f64>)) -> Cell {
    match (link, low, high) {
        (_, None, None) => Cell { ln_pi: 0.0, below: 0.0, above: 0.0 },
        (Link::Logit, None, Some(b)) => Cell { ln_pi: -softplus(-b), below: 0.0, above: (-softplus(b)).exp() },
        (Link::Logit, Some(a), None) => Cell { ln_pi: -softplus(a), below: (-softplus(-a)).exp(), above: 0.0 },
        (Link::Logit, Some(a), Some(b)) => {
            let width = -(-gap).exp_m1();
            Cell {
                ln_pi: -softplus(-b) - softplus(a) + width.ln(),
                below: (softplus(-b) - softplus(-a)).exp() / width,
                above: (softplus(a) - softplus(b)).exp() / width,
            }
        }
        (Link::Gompit, None, Some(b)) => {
            let e = b.exp();
            Cell { ln_pi: (-(-e).exp_m1()).ln(), below: 0.0, above: if e < 700.0 { e / e.exp_m1() } else { 0.0 } }
        }
        (Link::Gompit, Some(a), None) => Cell { ln_pi: -a.exp(), below: a.exp(), above: 0.0 },
        (Link::Gompit, Some(a), Some(b)) => {
            let (ea, rise) = (a.exp(), a.exp() * gap.exp_m1());
            let width = -(-rise).exp_m1();
            Cell { ln_pi: -ea + width.ln(), below: ea / width, above: if rise.is_finite() { (b - rise).exp() / width } else { 0.0 } }
        }
        (Link::Normit, None, Some(b)) => Cell { ln_pi: log_ndtr(b), below: 0.0, above: hazard(-b) },
        (Link::Normit, Some(a), None) => Cell { ln_pi: log_ndtr(-a), below: hazard(a), above: 0.0 },
        (Link::Normit, Some(a), Some(b)) => {
            // The side where both tails are the smaller: x₀ the inner cut and x₁ the outer.
            let flip = a + b < 0.0;
            let (x0, x1) = if flip { (-b, -a) } else { (a, b) };
            let (h0, h1) = (hazard(x0), hazard(x1));
            let ratio = (-0.5 * gap * (x0 + x1)).exp() * h0 / h1;
            let (ln_pi, inner, outer) = if ratio < 0.5 {
                (log_ndtr(-x0) + (-ratio).ln_1p(), h0 / (1.0 - ratio), h1 * ratio / (1.0 - ratio))
            } else {
                let (middle, half) = (0.5 * (x0 + x1), 0.5 * gap);
                let inside: f64 = rule
                    .0
                    .iter()
                    .zip(&rule.1)
                    .map(|(t, w)| {
                        let s = half * t;
                        w * half * (-middle * s - 0.5 * s * s).exp()
                    })
                    .sum();
                let ln_density = -0.5 * middle * middle - 0.5 * (2.0 * std::f64::consts::PI).ln();
                (ln_density + inside.ln(), (0.5 * half * (x0 + middle)).exp() / inside, (-0.5 * half * (x1 + middle)).exp() / inside)
            };
            if flip { Cell { ln_pi, below: outer, above: inner } } else { Cell { ln_pi, below: inner, above: outer } }
        }
    }
}

/// A symmetric matrix's entry as it is added up: in doubles for the steps, in double-double for the
/// answers.
trait Entry: Copy {
    const ZERO: Self;
    fn add(&mut self, w: Dd, a: f64, b: f64);
    fn exact(self) -> Dd;
}

impl Entry for f64 {
    const ZERO: f64 = 0.0;
    fn add(&mut self, w: Dd, a: f64, b: f64) {
        *self += w.hi * a * b;
    }
    fn exact(self) -> Dd {
        Dd::new(self)
    }
}

impl Entry for Dd {
    const ZERO: Dd = Dd::ZERO;
    fn add(&mut self, w: Dd, a: f64, b: f64) {
        *self = *self + w * Dd::product(a, b);
    }
    fn exact(self) -> Dd {
        self
    }
}

/// The Cholesky factor of a symmetric matrix (its lower triangle) in double-double, on the scale of
/// its diagonal, skipping each row's leading zeros.
struct Cholesky {
    l: Vec<Vec<Dd>>,
    first: Vec<usize>,
    scale: Vec<f64>,
}

impl Cholesky {
    fn new<T: Entry>(matrix: &[Vec<T>]) -> Option<Cholesky> {
        let n = matrix.len();
        let scale: Vec<f64> = (0..n).map(|i| 1.0 / matrix[i][i].exact().hi.sqrt()).collect();
        if scale.iter().any(|d| !(d.is_finite() && *d > 0.0)) {
            return None;
        }
        let first: Vec<usize> = (0..n).map(|i| (0..=i).find(|&j| matrix[i][j].exact().hi != 0.0).unwrap_or(i)).collect();
        let mut l: Vec<Vec<Dd>> = Vec::with_capacity(n);
        for i in 0..n {
            let mut row = vec![Dd::ZERO; i + 1];
            for j in first[i]..=i {
                let mut v = matrix[i][j].exact().mul_f64(scale[i]).mul_f64(scale[j]);
                let other: &[Dd] = if j < i { &l[j] } else { &[] };
                for k in first[i].max(first[j])..j {
                    v = v - row[k] * if j < i { other[k] } else { row[k] };
                }
                if j < i {
                    row[j] = v / other[j];
                } else {
                    if !(v.hi > 0.0 && v.is_finite()) {
                        return None;
                    }
                    row[j] = v.sqrt();
                }
            }
            l.push(row);
        }
        Some(Cholesky { l, first, scale })
    }

    /// L⁻¹Db, whose square is bᵀA⁻¹b.
    fn half(&self, b: &[Dd]) -> Vec<Dd> {
        let mut out: Vec<Dd> = Vec::with_capacity(b.len());
        for (i, row) in self.l.iter().enumerate() {
            let mut v = b[i].mul_f64(self.scale[i]);
            for k in self.first[i]..i {
                v = v - row[k] * out[k];
            }
            out.push(v / row[i]);
        }
        out
    }

    fn solve(&self, b: &[Dd]) -> Vec<Dd> {
        let mut x = self.half(b);
        for i in (0..x.len()).rev() {
            x[i] = x[i] / self.l[i][i];
            for k in self.first[i]..i {
                x[k] = x[k] - self.l[i][k] * x[i];
            }
        }
        x.iter().zip(&self.scale).map(|(v, d)| v.mul_f64(*d)).collect()
    }

    /// bᵀA⁻¹b.
    fn form(&self, b: &[Dd]) -> f64 {
        sum(self.half(b).iter().map(|v| v.square())).to_f64()
    }

    /// A⁻¹, both triangles.
    fn inverse(&self) -> Vec<Vec<Dd>> {
        let n = self.l.len();
        (0..n)
            .map(|j| {
                let mut unit = vec![Dd::ZERO; n];
                unit[j] = Dd::ONE;
                self.solve(&unit)
            })
            .collect()
    }
}

/// The columns of a model made orthonormal over the observations: the kept columns q₀ = 1, q₁, …
/// with Σ mⱼqₐq_b = N or 0, and the upper triangular A with Q = XA.
struct Basis {
    columns: Vec<Column>,
    /// Every column's value in each pattern.
    values: Vec<Vec<Dd>>,
    /// The columns kept (not aliased), the constant first.
    kept: Vec<usize>,
    a: Vec<Vec<Dd>>,
    /// Each pattern's q₁, q₂, ….
    q: Vec<Vec<f64>>,
}

impl Basis {
    fn new(prepared: &Prepared<'_>, model: &[usize], m: &[f64]) -> Result<Basis, EngineError> {
        let (columns, values) = prepared.design(model)?;
        let aliased = least_squares(&values, &vec![0.0; m.len()], Some(m)).aliased;
        let kept: Vec<usize> = (0..columns.len()).filter(|&j| !aliased[j]).collect();
        let total = sum(m.iter().map(|&v| Dd::new(v)));
        let mut done: Vec<Vec<Dd>> = Vec::with_capacity(kept.len());
        let mut a: Vec<Vec<Dd>> = vec![vec![Dd::ZERO; kept.len()]; kept.len()];
        for (at, &j) in kept.iter().enumerate() {
            let mut v = values[j].clone();
            let mut row = vec![Dd::ZERO; at + 1];
            row[at] = Dd::ONE;
            for _ in 0..2 {
                for (b, q) in done.iter().enumerate() {
                    let r = sum(q.iter().zip(&v).zip(m).map(|((x, y), w)| (*x * *y).mul_f64(*w))) / total;
                    for (y, x) in v.iter_mut().zip(q) {
                        *y = *y - r * *x;
                    }
                    for c in 0..=b {
                        row[c] = row[c] - r * a[c][b];
                    }
                }
            }
            let size = (sum(v.iter().zip(m).map(|(y, w)| y.square().mul_f64(*w))) / total).sqrt();
            if at > 0 {
                v.iter_mut().for_each(|y| *y = *y / size);
                row.iter_mut().for_each(|y| *y = *y / size);
            }
            for (c, value) in row.into_iter().enumerate() {
                a[c][at] = value;
            }
            done.push(v);
        }
        let q = (0..m.len()).map(|i| done.iter().skip(1).map(|column| column[i].to_f64()).collect()).collect();
        Ok(Basis { columns, values, kept, a, q })
    }

    fn slopes(&self) -> usize {
        self.kept.len() - 1
    }

    /// A setting's q₁, q₂, … from its value in every column.
    fn place(&self, x: &[Dd]) -> Vec<f64> {
        (1..self.kept.len()).map(|b| sum((0..=b).map(|c| self.a[c][b] * x[self.kept[c]])).to_f64()).collect()
    }
}

/// The likelihood of one model: the kind, the patterns' orthonormal settings and their counts.
struct Problem<'a> {
    kind: Kind,
    /// The logits or cuts, one fewer than the categories.
    cuts: usize,
    q: &'a [Vec<f64>],
    s: usize,
    counts: &'a [Vec<f64>],
    m: &'a [f64],
    rule: (Vec<f64>, Vec<f64>),
}

/// The chances at one setting: each category's cell (ordinal) or logarithm (nominal).
struct At {
    ln_pi: Vec<f64>,
    pi: Vec<f64>,
    cells: Vec<Cell>,
    etas: Vec<f64>,
}

impl Problem<'_> {
    fn size(&self) -> usize {
        match self.kind {
            Kind::Ordinal(_) => self.cuts + self.s,
            Kind::Nominal(_) => self.cuts * (self.s + 1),
        }
    }

    /// The category of a logit of the nominal model.
    fn category(reference: usize, logit: usize) -> usize {
        logit + usize::from(logit >= reference)
    }

    /// Each cut's (or logit's) linear function of the coefficients at the setting q.
    fn lines(&self, b: &[Dd], q: &[f64]) -> Vec<Dd> {
        match self.kind {
            Kind::Ordinal(_) => {
                let slope = sum(q.iter().zip(&b[self.cuts..]).map(|(x, g)| g.mul_f64(*x)));
                (0..self.cuts).map(|k| b[k] + slope).collect()
            }
            Kind::Nominal(_) => (0..self.cuts)
                .map(|l| {
                    let own = &b[l * (self.s + 1)..(l + 1) * (self.s + 1)];
                    own[0] + sum(q.iter().zip(&own[1..]).map(|(x, g)| g.mul_f64(*x)))
                })
                .collect(),
        }
    }

    fn at(&self, b: &[Dd], q: &[f64]) -> At {
        let etas: Vec<f64> = self.lines(b, q).iter().map(|v| v.to_f64()).collect();
        match self.kind {
            Kind::Ordinal(link) => {
                let cells: Vec<Cell> = (0..=self.cuts)
                    .map(|k| {
                        let low = (k > 0).then(|| etas[k - 1]);
                        let high = (k < self.cuts).then(|| etas[k]);
                        let gap = if k > 0 && k < self.cuts { (b[k] - b[k - 1]).to_f64() } else { f64::INFINITY };
                        cell(link, low, high, gap, &self.rule)
                    })
                    .collect();
                let ln_pi: Vec<f64> = cells.iter().map(|c| c.ln_pi).collect();
                At { pi: ln_pi.iter().map(|v| v.exp()).collect(), ln_pi, cells, etas }
            }
            Kind::Nominal(reference) => {
                let mut full = etas.clone();
                full.insert(reference, 0.0);
                let top = full.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let total = sum(full.iter().map(|e| Dd::new((e - top).exp()))).to_f64();
                let ln_pi: Vec<f64> = full.iter().map(|e| e - top - total.ln()).collect();
                At { pi: full.iter().map(|e| (e - top).exp() / total).collect(), ln_pi, cells: Vec::new(), etas }
            }
        }
    }

    /// The log-likelihood and each pattern's chances, or none where an observation has no chance.
    fn evaluate(&self, b: &[Dd]) -> Option<(f64, Vec<At>)> {
        if let Kind::Ordinal(_) = self.kind
            && (1..self.cuts).any(|k| (b[k] - b[k - 1]).hi <= 0.0)
        {
            return None;
        }
        let all: Vec<At> = self.q.iter().map(|q| self.at(b, q)).collect();
        let ll = sum(all
            .iter()
            .zip(self.counts)
            .flat_map(|(at, counts)| at.ln_pi.iter().zip(counts).filter(|(_, n)| **n > 0.0).map(|(l, n)| Dd::product(*l, *n))))
        .to_f64();
        ll.is_finite().then_some((ll, all))
    }

    /// The gradient of the log-likelihood by each cut's (or logit's) line in one pattern, as what
    /// pulls it up less what pulls it down, each without cancellation.
    fn pulls(&self, at: &At, counts: &[f64]) -> Vec<(Dd, Dd)> {
        match self.kind {
            Kind::Ordinal(_) => (0..self.cuts)
                .map(|k| (Dd::product(counts[k], at.cells[k].above), Dd::product(counts[k + 1], at.cells[k + 1].below)))
                .collect(),
            Kind::Nominal(reference) => {
                let m: f64 = counts.iter().sum();
                (0..self.cuts)
                    .map(|l| {
                        let k = Self::category(reference, l);
                        let rest = sum((0..=self.cuts).filter(|&o| o != k).map(|o| Dd::new(at.pi[o])));
                        (rest.mul_f64(counts[k]), Dd::product(m - counts[k], at.pi[k]))
                    })
                    .collect()
            }
        }
    }

    /// The gradient, and the sizes of what each of its sums added up, whose rounding it carries.
    fn gradient(&self, all: &[At]) -> (Vec<Dd>, Vec<f64>) {
        let mut g = vec![Dd::ZERO; self.size()];
        let mut size = vec![0.0; self.size()];
        for ((at, counts), q) in all.iter().zip(self.counts).zip(self.q) {
            let pulls = self.pulls(at, counts);
            let mut add = |i: usize, u: Dd, v: f64| {
                g[i] = g[i] + u;
                size[i] += v;
            };
            let mut whole = (Dd::ZERO, 0.0);
            for (l, (up, down)) in pulls.iter().enumerate() {
                let (u, v) = (*up - *down, up.hi + down.hi);
                match self.kind {
                    Kind::Ordinal(_) => {
                        add(l, u, v);
                        whole = (whole.0 + u, whole.1 + v);
                    }
                    Kind::Nominal(_) => {
                        let o = l * (self.s + 1);
                        add(o, u, v);
                        for (a, x) in q.iter().enumerate() {
                            add(o + 1 + a, u.mul_f64(*x), v * x.abs());
                        }
                    }
                }
            }
            if let Kind::Ordinal(_) = self.kind {
                for (a, x) in q.iter().enumerate() {
                    add(self.cuts + a, whole.0.mul_f64(*x), whole.1 * x.abs());
                }
            }
        }
        (g, size)
    }

    /// Σⱼ Wⱼ over the patterns' settings, for each pattern's symmetric weights by cut (or logit).
    fn assemble<T: Entry>(&self, weights: impl Fn(usize) -> Vec<Vec<Dd>>) -> Vec<Vec<T>> {
        let p = self.size();
        let mut out: Vec<Vec<T>> = (0..p).map(|i| vec![T::ZERO; i + 1]).collect();
        for (j, q) in self.q.iter().enumerate() {
            let w = weights(j);
            match self.kind {
                Kind::Ordinal(_) => {
                    let mut lines = vec![Dd::ZERO; self.cuts];
                    for k in 0..self.cuts {
                        for l in 0..=k {
                            if w[k][l].hi != 0.0 {
                                out[k][l].add(w[k][l], 1.0, 1.0);
                                lines[k] = lines[k] + w[k][l];
                                if l < k {
                                    lines[l] = lines[l] + w[k][l];
                                }
                            }
                        }
                    }
                    let whole = sum(lines.iter().copied());
                    for (a, &x) in q.iter().enumerate() {
                        let row = &mut out[self.cuts + a];
                        for (k, line) in lines.iter().enumerate() {
                            row[k].add(*line, x, 1.0);
                        }
                        for (c, &y) in q[..=a].iter().enumerate() {
                            row[self.cuts + c].add(whole, x, y);
                        }
                    }
                }
                Kind::Nominal(_) => {
                    let width = self.s + 1;
                    for k in 0..self.cuts {
                        for l in 0..=k {
                            let v = w[k][l];
                            if v.hi == 0.0 {
                                continue;
                            }
                            for a in 0..width {
                                let x = if a == 0 { 1.0 } else { q[a - 1] };
                                let row = &mut out[k * width + a];
                                for c in 0..if k == l { a + 1 } else { width } {
                                    row[l * width + c].add(v, x, if c == 0 { 1.0 } else { q[c - 1] });
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// One pattern's expected information by cut (or logit): m Σ πg gᵀ, as exact products of the
    /// chances, so that what a small chance leaves is not lost.
    fn expected(&self, at: &At, m: f64) -> Vec<Vec<Dd>> {
        let c = self.cuts;
        let mut w: Vec<Vec<Dd>> = (0..c).map(|k| vec![Dd::ZERO; k + 1]).collect();
        match self.kind {
            Kind::Ordinal(_) => {
                for (k, cell) in at.cells.iter().enumerate() {
                    let mass = m * at.pi[k];
                    if mass == 0.0 {
                        continue;
                    }
                    if k < c {
                        w[k][k] = w[k][k] + Dd::product(cell.above, cell.above).mul_f64(mass);
                    }
                    if k > 0 {
                        w[k - 1][k - 1] = w[k - 1][k - 1] + Dd::product(cell.below, cell.below).mul_f64(mass);
                    }
                    if k > 0 && k < c {
                        w[k][k - 1] = w[k][k - 1] - Dd::product(cell.above, cell.below).mul_f64(mass);
                    }
                }
            }
            Kind::Nominal(reference) => {
                for (k, row) in w.iter_mut().enumerate() {
                    let own = Self::category(reference, k);
                    let a = at.pi[own];
                    for (l, cell) in row.iter_mut().enumerate() {
                        *cell = if l == k {
                            sum((0..=c).filter(|&o| o != own).map(|o| Dd::product(a, at.pi[o]))).mul_f64(m)
                        } else {
                            -Dd::product(a, at.pi[Self::category(reference, l)]).mul_f64(m)
                        };
                    }
                }
            }
        }
        w
    }

    /// One pattern's observed information, the Hessian's negative (the nominal model's is the
    /// expected).
    fn observed(&self, at: &At, counts: &[f64], m: f64) -> Vec<Vec<Dd>> {
        let Kind::Ordinal(link) = self.kind else { return self.expected(at, m) };
        let c = self.cuts;
        let mut w: Vec<Vec<Dd>> = (0..c).map(|k| vec![Dd::ZERO; k + 1]).collect();
        for (k, (cell, &n)) in at.cells.iter().zip(counts).enumerate() {
            if n == 0.0 {
                continue;
            }
            if k < c {
                w[k][k] = w[k][k] + Dd::product(cell.above, cell.above - link.slope(at.etas[k])).mul_f64(n);
            }
            if k > 0 {
                w[k - 1][k - 1] = w[k - 1][k - 1] + Dd::product(cell.below, cell.below + link.slope(at.etas[k - 1])).mul_f64(n);
            }
            if k > 0 && k < c {
                w[k][k - 1] = w[k][k - 1] - Dd::product(cell.above, cell.below).mul_f64(n);
            }
        }
        w
    }

    /// One pattern's Σᵢ λᵢaᵢaᵢᵀ over the constraints of its observations.
    fn constrained(&self, at: &At, counts: &[f64]) -> Vec<Vec<Dd>> {
        let c = self.cuts;
        let mut w: Vec<Vec<Dd>> = (0..c).map(|k| vec![Dd::ZERO; k + 1]).collect();
        match self.kind {
            Kind::Ordinal(_) => {
                for k in 0..c {
                    w[k][k] = Dd::product(counts[k], at.cells[k].above) + Dd::product(counts[k + 1], at.cells[k + 1].below);
                }
            }
            Kind::Nominal(reference) => {
                // An observation in category o: Σₗ πₗ(u_o − uₗ)(u_o − uₗ)ᵀ.
                let logit = |k: usize| (k != reference).then(|| k - usize::from(k > reference));
                for (o, &n) in counts.iter().enumerate() {
                    if n == 0.0 {
                        continue;
                    }
                    for l in (0..=c).filter(|&l| l != o) {
                        let v = Dd::product(n, at.pi[l]);
                        for k in [logit(o), logit(l)].into_iter().flatten() {
                            w[k][k] = w[k][k] + v;
                        }
                        if let (Some(i), Some(j)) = (logit(o), logit(l)) {
                            w[i.max(j)][i.min(j)] = w[i.max(j)][i.min(j)] - v;
                        }
                    }
                }
            }
        }
        w
    }

    /// Every constraint aᵢᵀd of the observations, given each pattern's lines at d.
    fn each_constraint(&self, d: &[Dd], mut take: impl FnMut(usize, usize, usize, f64)) {
        for (j, (q, counts)) in self.q.iter().zip(self.counts).enumerate() {
            let lines: Vec<f64> = self.lines(d, q).iter().map(|v| v.to_f64()).collect();
            for (k, _) in counts.iter().enumerate().filter(|(_, n)| **n > 0.0) {
                match self.kind {
                    Kind::Ordinal(_) => {
                        if k < self.cuts {
                            take(j, k, k + 1, lines[k]);
                        }
                        if k > 0 {
                            take(j, k, k - 1, -lines[k - 1]);
                        }
                    }
                    Kind::Nominal(reference) => {
                        let line = |k: usize| if k == reference { 0.0 } else { lines[k - usize::from(k > reference)] };
                        for l in (0..=self.cuts).filter(|&l| l != k) {
                            take(j, k, l, line(k) - line(l));
                        }
                    }
                }
            }
        }
    }

    /// Whether a finite fit surely exists. With s = (Σλᵢaᵢaᵢᵀ)⁻¹Σλᵢaᵢ, the weights λᵢ(1 − aᵢᵀs) sum
    /// their constraints to 0, and are above 0 when every aᵢᵀs is below 1: then no direction keeps
    /// every aᵢᵀd ≥ 0 but d = 0 (Stiemke). Also returns s, the direction the coefficients run in when
    /// it does not.
    fn exists(&self, all: &[At], gradient: &[Dd], precise: bool) -> (bool, Option<Vec<Dd>>) {
        let factor = if precise {
            Cholesky::new(&self.assemble::<Dd>(|j| self.constrained(&all[j], &self.counts[j])))
        } else {
            Cholesky::new(&self.assemble::<f64>(|j| self.constrained(&all[j], &self.counts[j])))
        };
        let Some(factor) = factor else { return (false, None) };
        let s = factor.solve(gradient);
        if s.iter().any(|v| !v.is_finite()) {
            return (false, None);
        }
        let mut most = f64::NEG_INFINITY;
        self.each_constraint(&s, |_, _, _, v| most = most.max(v));
        (most < 0.5, Some(s))
    }

    /// Whether the direction s shows that no finite fit exists: moved onto the plane where the
    /// constraints it leaves flat are met with equality, it keeps every other one above 0.
    fn separates(&self, s: &[Dd]) -> bool {
        let (mut low, mut top) = (f64::INFINITY, 0.0_f64);
        self.each_constraint(s, |_, _, _, v| {
            low = low.min(v);
            top = top.max(v);
        });
        if top <= 0.0 || low < -1e-2 * top {
            return false;
        }
        let p = self.size();
        // The flat constraints, made orthonormal one at a time.
        let mut basis: Vec<Vec<f64>> = Vec::new();
        let mut flat = Vec::new();
        self.each_constraint(s, |j, k, l, v| {
            if v <= FLAT * top {
                flat.push((j, k, l));
            }
        });
        for &(j, k, l) in &flat {
            if basis.len() == p {
                return false;
            }
            let mut row = self.constraint(j, k, l);
            let size = row.iter().map(|v| v * v).sum::<f64>().sqrt();
            for _ in 0..2 {
                for q in &basis {
                    let r: f64 = q.iter().zip(&row).map(|(a, b)| a * b).sum();
                    row.iter_mut().zip(q).for_each(|(v, a)| *v -= r * a);
                }
            }
            let left = row.iter().map(|v| v * v).sum::<f64>().sqrt();
            if left > NEW * size {
                row.iter_mut().for_each(|v| *v /= left);
                basis.push(row);
            }
        }
        let mut d: Vec<f64> = s.iter().map(|v| v.to_f64()).collect();
        for _ in 0..2 {
            for q in &basis {
                let r: f64 = q.iter().zip(&d).map(|(a, b)| a * b).sum();
                d.iter_mut().zip(q).for_each(|(v, a)| *v -= r * a);
            }
        }
        let d: Vec<Dd> = d.into_iter().map(Dd::new).collect();
        let (mut low, mut most) = (f64::INFINITY, 0.0_f64);
        self.each_constraint(&d, |_, _, _, v| {
            low = low.min(v);
            most = most.max(v);
        });
        most > 0.5 * top && low >= -NEW * most
    }

    /// The constraint that an observation of pattern j in category k does not move toward l.
    fn constraint(&self, j: usize, k: usize, l: usize) -> Vec<f64> {
        let mut row = vec![0.0; self.size()];
        let q = &self.q[j];
        match self.kind {
            Kind::Ordinal(_) => {
                let (cut, sign) = if l > k { (k, 1.0) } else { (k - 1, -1.0) };
                row[cut] = sign;
                row[self.cuts..].iter_mut().zip(q).for_each(|(v, x)| *v = sign * x);
            }
            Kind::Nominal(reference) => {
                for (o, sign) in [(k, 1.0), (l, -1.0)] {
                    if o != reference {
                        let at = (o - usize::from(o > reference)) * (self.s + 1);
                        row[at] = sign;
                        row[at + 1..at + 1 + self.s].iter_mut().zip(q).for_each(|(v, x)| *v = sign * x);
                    }
                }
            }
        }
        row
    }

    /// The coefficients that maximize the likelihood, the log-likelihood and the chances there; None
    /// when no finite ones exist.
    fn maximize(&self, totals: &[f64]) -> Option<(Vec<Dd>, f64, Vec<At>)> {
        let n: f64 = totals.iter().sum();
        let mut b = vec![Dd::ZERO; self.size()];
        match self.kind {
            Kind::Ordinal(link) => {
                let mut below = 0.0;
                for k in 0..self.cuts {
                    below += totals[k];
                    b[k] = Dd::new(link.eta(below / n));
                }
            }
            Kind::Nominal(reference) => {
                for l in 0..self.cuts {
                    b[l * (self.s + 1)] = Dd::new((totals[Self::category(reference, l)] / totals[reference]).ln());
                }
            }
        }
        let (mut ll, mut all) = self.evaluate(&b)?;
        if self.s == 0 {
            return Some((b, ll, all));
        }
        let (mut gradient, _) = self.gradient(&all);
        let mut certified = false;
        let mut last = f64::INFINITY;
        for step_count in 0..MOST_STEPS {
            let precise = step_count >= PATIENCE;
            let weights = |j: usize| self.observed(&all[j], &self.counts[j], self.m[j]);
            let factor = if precise { Cholesky::new(&self.assemble::<Dd>(weights)) } else { Cholesky::new(&self.assemble::<f64>(weights)) }
                .or_else(|| Cholesky::new(&self.assemble::<Dd>(|j| self.expected(&all[j], self.m[j]))))?;
            let step = factor.solve(&gradient);
            let rise = |g: &[Dd]| sum(step.iter().zip(g).map(|(d, g)| *d * *g)).to_f64();
            let start = rise(&gradient).max(0.0);
            // The most the step moves any observation toward or away from another category: free of
            // how much the likelihood gains by it, so a nearly separated cut settles too.
            let mut moved = 0.0_f64;
            self.each_constraint(&step, |_, _, _, v| moved = moved.max(v.abs()));
            if !certified && (start < 1.0 || step_count % 4 == 3) {
                let (exists, direction) = self.exists(&all, &gradient, precise);
                certified = exists;
                if !exists && step_count >= 3 && direction.is_some_and(|s| self.separates(&s)) {
                    return None;
                }
            }
            // At rounding: the steps no longer shrink.
            if certified && moved < SETTLED && moved >= 0.25 * last {
                return Some((b, ll, all));
            }
            last = moved;
            let mut t = 1.0;
            let mut halvings = 0;
            loop {
                let trial: Vec<Dd> = b.iter().zip(&step).map(|(v, d)| *v + d.mul_f64(t)).collect();
                if trial.iter().any(|v| !v.is_finite()) {
                    return None;
                }
                // The likelihood is concave along the step, so its slope there falls: a step is taken
                // while it has not gone far past the top. The slope keeps its digits, but for its
                // sums' rounding, where the likelihood itself is flat, as near a separation.
                if let Some((new_ll, new_all)) = self.evaluate(&trial)
                    && new_ll >= ll - FALL * ll.abs()
                {
                    let (there, size) = self.gradient(&new_all);
                    let noise: f64 = step.iter().zip(&size).map(|(d, v)| d.hi.abs() * v).sum::<f64>() * FALL;
                    if rise(&there) >= -0.5 * start - noise {
                        (b, ll, all, gradient) = (trial, new_ll, new_all, there);
                        break;
                    }
                }
                halvings += 1;
                if halvings > MOST_HALVINGS {
                    return certified.then_some((b, ll, all));
                }
                t *= 0.5;
            }
        }
        None
    }
}

/// A model fitted: its basis, the coefficients on it with their covariance, the likelihood and the
/// chances of each pattern.
struct Fitted {
    basis: Basis,
    b: Vec<Dd>,
    covariance: Vec<Vec<Dd>>,
    ll: f64,
    all: Vec<At>,
}

struct Data<'a> {
    kind: Kind,
    prepared: Prepared<'a>,
    counts: Vec<Vec<f64>>,
    m: Vec<f64>,
    totals: Vec<f64>,
}

impl Data<'_> {
    fn problem<'b>(&'b self, basis: &'b Basis) -> Problem<'b> {
        Problem {
            kind: self.kind,
            cuts: self.totals.len() - 1,
            q: &basis.q,
            s: basis.slopes(),
            counts: &self.counts,
            m: &self.m,
            rule: leggauss(12),
        }
    }

    fn fit(&self, model: &[usize]) -> Result<Fitted, EngineError> {
        let basis = Basis::new(&self.prepared, model, &self.m)?;
        let problem = self.problem(&basis);
        if problem.size() > MOST_COLUMNS {
            return Err(EngineError::new(format!("The model has more than {MOST_COLUMNS} coefficients.")));
        }
        let (b, ll, all) = problem.maximize(&self.totals).ok_or_else(|| EngineError::new(SEPARATED))?;
        let information = problem.assemble::<Dd>(|j| problem.expected(&all[j], self.m[j]));
        let covariance = Cholesky::new(&information).ok_or_else(|| EngineError::new(SEPARATED))?.inverse();
        Ok(Fitted { basis, b, covariance, ll, all })
    }
}

/// The coefficients in the design's own columns: each one's value and the covariance of any two.
struct Own {
    /// Each coefficient as a combination of the basis's: (place, weight).
    rows: Vec<Vec<(usize, Dd)>>,
}

impl Own {
    /// Ordinal: the cuts' constants and then the slopes; nominal: each logit's constant and slopes.
    fn new(problem: &Problem<'_>, a: &[Vec<Dd>]) -> Own {
        let (s, cuts) = (problem.s, problem.cuts);
        let rows = match problem.kind {
            Kind::Ordinal(_) => (0..cuts)
                .map(|k| [(k, Dd::ONE)].into_iter().chain((0..s).map(|c| (cuts + c, a[0][c + 1]))).collect())
                .chain((0..s).map(|r| (r..s).map(|c| (cuts + c, a[r + 1][c + 1])).collect()))
                .collect(),
            Kind::Nominal(_) => {
                (0..cuts).flat_map(|l| (0..=s).map(move |r| (r..=s).map(|c| (l * (s + 1) + c, a[r][c])).collect())).collect()
            }
        };
        Own { rows }
    }

    fn value(&self, i: usize, b: &[Dd]) -> Dd {
        sum(self.rows[i].iter().map(|&(at, w)| w * b[at]))
    }

    fn covariance(&self, i: usize, j: usize, v: &[Vec<Dd>]) -> Dd {
        sum(self.rows[i].iter().map(|&(at, w)| w * sum(self.rows[j].iter().map(|&(other, u)| u * v[at][other]))))
    }
}

fn tested(df: usize, wald: f64, lr: f64) -> GlmTest {
    let (wald, lr) = (finite(wald), finite(lr));
    GlmTest { df, wald, wald_p: wald.map(|v| chi2_ge(v, df as f64)), lr, lr_p: lr.map(|v| chi2_ge(v, df as f64)) }
}

/// Stat › Regression › Ordinal logistic regression.
pub fn ordinal_logistic(input: &CategoryInput) -> Result<CategoryOutput, EngineError> {
    let link = match input.link.as_deref() {
        None | Some("logit") => Link::Logit,
        Some("normit") => Link::Normit,
        Some("gompit") => Link::Gompit,
        _ => return Err(EngineError::new("The link must be logit, normit or gompit.")),
    };
    if input.reference.is_some() {
        return Err(EngineError::new("Ordinal logistic regression takes no reference event."));
    }
    regression(input, Kind::Ordinal(link))
}

/// Stat › Regression › Nominal logistic regression.
pub fn nominal_logistic(input: &CategoryInput) -> Result<CategoryOutput, EngineError> {
    if input.link.is_some() {
        return Err(EngineError::new("Nominal logistic regression takes no link."));
    }
    let reference = input.reference.unwrap_or(0);
    if reference >= input.categories {
        return Err(EngineError::new("The reference event must be one of the categories."));
    }
    regression(input, Kind::Nominal(reference))
}

// P12: model comparison.

/// The number of coefficients nominal logistic regression's model of every term keeps for each logit, and
/// each category's chances at the new settings (`predict`), as the command gives them: `codes` are the
/// rows' categories, and the input's response is not used. With two categories it is binary logistic
/// regression by the logit.
pub(crate) fn chances_at(input: &FitRegressionInput, codes: &[usize], categories: usize) -> Result<(usize, Vec<Vec<f64>>), EngineError> {
    check(input)?;
    let mut totals = vec![0.0; categories];
    for &code in codes {
        totals[code] += 1.0;
    }
    if totals.contains(&0.0) {
        return Err(EngineError::new("Each category needs at least one observation."));
    }
    let counts = codes.iter().map(|&code| (0..categories).map(|k| f64::from(u8::from(k == code))).collect()).collect();
    let data = Data { kind: Kind::Nominal(0), prepared: Prepared::new(input), counts, m: vec![1.0; codes.len()], totals };
    let fitted = data.fit(&(0..input.terms.len()).collect::<Vec<_>>())?;
    if fitted.basis.slopes() == 0 {
        return Err(EngineError::new("None of the terms can be estimated from these data."));
    }
    let problem = data.problem(&fitted.basis);
    let chances = input.predict.as_ref().map_or(Vec::new(), |predict| {
        (0..predict.len())
            .map(|i| {
                let x = predict.row(i, &fitted.basis.columns, &data.prepared.shifts, None);
                problem.at(&fitted.b, &fitted.basis.place(&x)).pi
            })
            .collect()
    });
    Ok((fitted.basis.kept.len(), chances))
}

#[allow(clippy::too_many_lines, reason = "the report of one fit, part by part")]
fn regression(input: &CategoryInput, kind: Kind) -> Result<CategoryOutput, EngineError> {
    let all = input.y.len();
    let (c, factors) = (input.continuous.len(), input.categorical.len());
    let k = input.categories;
    let whole = |v: &f64| v.is_finite() && *v >= 0.0 && v.fract() == 0.0;
    if !(2..=MOST_CATEGORIES).contains(&k) {
        return Err(EngineError::new(format!("The response must have from 2 to {MOST_CATEGORIES} categories.")));
    }
    if input.y.iter().any(|&y| y >= k) {
        return Err(EngineError::new("Each row's category must be one of the categories."));
    }
    if input.frequencies.as_ref().is_some_and(|f| f.len() != all) {
        return Err(EngineError::new("The response and the predictors must have the same number of values."));
    }
    let frequencies = input.frequencies.clone().unwrap_or_else(|| vec![1.0; all]);
    if !frequencies.iter().all(whole) {
        return Err(EngineError::new("The frequencies must be whole numbers of at least 0."));
    }
    if frequencies.iter().sum::<f64>() > MOST_COUNT {
        return Err(EngineError::new("There are too many observations."));
    }
    let as_rows = |used: &[usize], predict: Option<Predict>| FitRegressionInput {
        y: vec![0.0; used.len()],
        continuous: input.continuous.iter().map(|col| used.iter().map(|&i| col[i]).collect()).collect(),
        categorical: input
            .categorical
            .iter()
            .map(|cat| Categorical { levels: cat.levels.clone(), codes: used.iter().map(|&i| cat.codes[i]).collect() })
            .collect(),
        terms: input.terms.clone(),
        weights: None,
        rows: Vec::new(),
        selection: None,
        predict,
        level: input.level,
        effects: false,
        means: false,
        comparisons: false,
    };
    if input.continuous.iter().any(|col| col.len() != all)
        || input.categorical.iter().any(|cat| cat.codes.len() != all)
        || (!input.rows.is_empty() && input.rows.len() != all)
    {
        return Err(EngineError::new("The response and the predictors must have the same number of values."));
    }
    let everything: Vec<usize> = (0..all).collect();
    check(&as_rows(&everything, input.predict.clone()))?;
    if input.predict.as_ref().is_some_and(|p| p.exposure.is_some()) {
        return Err(EngineError::new("Ordinal and nominal logistic regression take no exposure."));
    }
    if !input.units.is_empty() && (input.units.len() != c || input.units.iter().any(|u| !(u.is_finite() && *u != 0.0))) {
        return Err(EngineError::new("Each continuous predictor's step for its ratio must be a number other than 0."));
    }
    let used: Vec<usize> = (0..all).filter(|&i| frequencies[i] > 0.0).collect();
    let mut totals = vec![0.0; k];
    for &i in &used {
        totals[input.y[i]] += frequencies[i];
    }
    if totals.contains(&0.0) {
        return Err(EngineError::new("Each category needs at least one observation."));
    }

    // The covariate patterns.
    let mut in_model: Vec<usize> = input.terms.iter().flatten().copied().collect();
    in_model.sort_unstable();
    in_model.dedup();
    let mut index: HashMap<Vec<u64>, usize> = HashMap::new();
    let mut first: Vec<usize> = Vec::new();
    let mut counts: Vec<Vec<f64>> = Vec::new();
    for &i in &used {
        let key: Vec<u64> = in_model
            .iter()
            .map(|&f| if f < c { (input.continuous[f][i] + 0.0).to_bits() } else { input.categorical[f - c].codes[i] as u64 })
            .collect();
        let at = *index.entry(key).or_insert_with(|| {
            first.push(i);
            counts.push(vec![0.0; k]);
            first.len() - 1
        });
        counts[at][input.y[i]] += frequencies[i];
    }
    let m: Vec<f64> = counts.iter().map(|row| row.iter().sum()).collect();
    let total: f64 = totals.iter().sum();
    let patterns = as_rows(&first, None);
    let data = Data { kind, prepared: Prepared::new(&patterns), counts, m, totals };
    let model: Vec<usize> = (0..input.terms.len()).collect();
    let fitted = data.fit(&model)?;
    let basis = &fitted.basis;
    let problem = data.problem(basis);
    let (s, cuts, rank) = (problem.s, problem.cuts, problem.size());
    if s == 0 {
        return Err(EngineError::new("None of the terms can be estimated from these data."));
    }

    // The coefficients in the predictors' own units.
    let own = Own::new(&problem, &basis.a);
    let shift = |column: usize| -> i32 { basis.columns[column].continuous.iter().map(|&f| data.prepared.shifts[f]).sum() };
    let stats = |i: usize, shift: i32| {
        let b = own.value(i, &fitted.b).to_f64();
        let se = own.covariance(i, i, &fitted.covariance).to_f64().sqrt();
        let z = finite(b / se);
        (finite(ldexp(b, shift)), finite(ldexp(se, shift)), z, z.map(|z| 2.0 * ndtr(-z.abs())))
    };
    // Where a logit's coefficient of a column stands among `own`: the ordinal model has one set.
    let slope_at = |logit: usize, column: usize| -> Option<usize> {
        let place = basis.kept.iter().position(|&j| j == column)?;
        Some(match kind {
            Kind::Ordinal(_) => cuts + place - 1,
            Kind::Nominal(_) => logit * (s + 1) + place,
        })
    };
    let coefficients = |logit: usize, skip: usize| -> Vec<CategoryCoefficient> {
        basis
            .columns
            .iter()
            .enumerate()
            .skip(skip)
            .map(|(j, column)| {
                let (coef, se, z, p) = slope_at(logit, j).map_or((None, None, None, None), |i| stats(i, shift(j)));
                CategoryCoefficient { term: column.term, levels: column.levels.clone(), coef, se, z, p, aliased: !basis.kept.contains(&j) }
            })
            .collect()
    };
    let zq = normal_inv_cdf(0.5 + 0.5 * input.level);
    let ratios = |logit: usize| -> Vec<Ratio> {
        let mut out = Vec::new();
        if matches!(kind, Kind::Ordinal(link) if link != Link::Logit) {
            return out;
        }
        let interval = |est: f64, se: f64| (finite(est.exp()), finite((est - zq * se).exp()), finite((est + zq * se).exp()));
        for f in 0..c + factors {
            let holding: Vec<usize> = model.iter().copied().filter(|&t| input.terms[t].contains(&f)).collect();
            if holding.len() != 1 || input.terms[holding[0]].len() != 1 {
                continue;
            }
            let columns: Vec<usize> = (0..basis.columns.len()).filter(|&j| basis.columns[j].term == Some(holding[0])).collect();
            if f < c {
                let Some(i) = slope_at(logit, columns[0]) else { continue };
                let u = input.units.get(f).copied().unwrap_or(1.0);
                let by = shift(columns[0]);
                let est = ldexp(own.value(i, &fitted.b).to_f64(), by) * u;
                let se = ldexp(own.covariance(i, i, &fitted.covariance).to_f64().sqrt(), by) * u.abs();
                let (ratio, lower, upper) = interval(est, se);
                out.push(Ratio { predictor: f, unit: Some(u), level_a: None, level_b: None, ratio, lower, upper });
            } else {
                let count = input.categorical[f - c].levels.len();
                let place =
                    |level: usize| columns.iter().copied().find(|&j| basis.columns[j].levels == [level]).and_then(|j| slope_at(logit, j));
                for la in 1..count {
                    for lb in 0..la {
                        let Some(i) = place(la) else { continue };
                        let mut est = own.value(i, &fitted.b);
                        let mut var = own.covariance(i, i, &fitted.covariance);
                        if lb > 0 {
                            let Some(j) = place(lb) else { continue };
                            est = est - own.value(j, &fitted.b);
                            var = var + own.covariance(j, j, &fitted.covariance) - own.covariance(i, j, &fitted.covariance).mul_f64(2.0);
                        }
                        let (ratio, lower, upper) = interval(est.to_f64(), var.to_f64().max(0.0).sqrt());
                        out.push(Ratio { predictor: f, unit: None, level_a: Some(la), level_b: Some(lb), ratio, lower, upper });
                    }
                }
            }
        }
        out
    };

    // The tests: every slope, and each term's.
    let n_dd = Dd::new(total);
    let null_ll = sum(data.totals.iter().map(|&v| Dd::new(v) * Dd::new((Dd::new(v) / n_dd).to_f64().ln()))).to_f64();
    let wald = |columns: &[usize]| -> (usize, f64) {
        let logits = if matches!(kind, Kind::Ordinal(_)) { 1 } else { cuts };
        let mine: Vec<usize> = (0..logits).flat_map(|l| columns.iter().filter_map(move |&j| slope_at(l, j))).collect();
        let block: Vec<Vec<Dd>> =
            mine.iter().enumerate().map(|(a, &i)| mine[..=a].iter().map(|&j| own.covariance(i, j, &fitted.covariance)).collect()).collect();
        let b: Vec<Dd> = mine.iter().map(|&i| own.value(i, &fitted.b)).collect();
        (mine.len(), Cholesky::new(&block).map_or(f64::NAN, |factor| factor.form(&b)))
    };
    let every: Vec<usize> = (1..basis.columns.len()).collect();
    let (slopes, chi) = wald(&every);
    let regression = tested(slopes, chi, (2.0 * (fitted.ll - null_ll)).max(0.0));
    let mut terms = Vec::with_capacity(model.len());
    for &t in &model {
        let mine: Vec<usize> = every.iter().copied().filter(|&j| basis.columns[j].term == Some(t) && basis.kept.contains(&j)).collect();
        if mine.is_empty() {
            terms.push(GlmTest { df: 0, wald: None, wald_p: None, lr: None, lr_p: None });
            continue;
        }
        let rest: Vec<usize> = model.iter().copied().filter(|&u| u != t).collect();
        let without = if rest.is_empty() { null_ll } else { data.fit(&rest).map_or(f64::NAN, |fit| fit.ll) };
        let (df, chi) = wald(&mine);
        terms.push(tested(df, chi, (2.0 * (fitted.ll - without)).max(0.0)));
    }
    let pf = rank as f64;
    let aic = -2.0 * fitted.ll + 2.0 * pf;

    // The goodness of fit over the patterns.
    let patterns = data.counts.len();
    let df = (patterns * cuts).saturating_sub(rank);
    let line = |chi: f64| FitTest { df, chi: finite(chi), p: (df > 0).then(|| chi2_ge(chi, df as f64)).and_then(finite) };
    let mut pearson = Vec::new();
    let mut deviance = Vec::new();
    for ((at, row), &m) in fitted.all.iter().zip(&data.counts).zip(&data.m) {
        for (&pi, &seen) in at.pi.iter().zip(row) {
            let expected = m * pi;
            if expected > 0.0 {
                pearson.push(Dd::new((seen - expected).powi(2) / expected));
            }
            deviance.push(Dd::new(2.0 * deviance_term(seen, expected)));
        }
    }
    let goodness = PatternFit { pearson: line(sum(pearson).to_f64()), deviance: line(sum(deviance).to_f64()) };

    // Ordinal: the pairs and the test of one slope for every cut.
    let (mut association, mut proportional) = (None, None);
    if matches!(kind, Kind::Ordinal(_)) {
        let score: Vec<f64> = basis.q.iter().map(|q| sum(q.iter().zip(&fitted.b[cuts..]).map(|(x, g)| g.mul_f64(*x))).to_f64()).collect();
        association = Some(pairs(&score, &data.counts, &data.totals));
        proportional = Some((k > 2).then(|| parallel(&problem, &fitted.all)).flatten());
    }

    // The chances at any setting, from its value in every column.
    let settled = |x: &[Dd]| problem.at(&fitted.b, &basis.place(x));
    let predictions = input.predict.as_ref().map(|predict| {
        let reach = Reach::new(&basis.values, None);
        (0..predict.len())
            .map(|i| {
                let x = predict.row(i, &basis.columns, &data.prepared.shifts, None);
                let q = basis.place(&x);
                let at = problem.at(&fitted.b, &q);
                let category = (0..k).rev().max_by(|&a, &b| at.pi[a].total_cmp(&at.pi[b])).unwrap_or(0);
                CategoryPrediction {
                    row: predict.place(i),
                    category,
                    chances: (0..k).map(|o| chance(&problem, &at, &q, o, &fitted.covariance, zq)).collect(),
                    beyond: reach.beyond(&x),
                }
            })
            .collect()
    });
    let rows = |i: usize| input.rows.get(i).copied().unwrap_or(i + 1);
    let fits = (patterns <= MOST_FITS).then(|| {
        first
            .iter()
            .zip(&data.counts)
            .zip(&fitted.all)
            .map(|((&i, counts), at)| CategoryFit {
                row: rows(i),
                xs: input.continuous.iter().map(|col| col[i]).collect(),
                codes: input.categorical.iter().map(|cat| cat.codes[i]).collect(),
                counts: counts.clone(),
                chances: at.pi.iter().map(|&v| finite(v)).collect(),
            })
            .collect()
    });

    // The chances across each predictor.
    let means: Vec<f64> = input
        .continuous
        .iter()
        .map(|col| (sum(used.iter().map(|&i| Dd::product(ldexp(col[i], -100), frequencies[i]))) / n_dd).scale(100).to_f64())
        .collect();
    let chances_at = |xs: Vec<f64>, codes: Vec<usize>| -> Vec<Option<f64>> {
        let setting = Predict {
            continuous: xs.into_iter().map(|v| vec![v]).collect(),
            categorical: codes.into_iter().map(|v| vec![v]).collect(),
            rows: Vec::new(),
            exposure: None,
        };
        settled(&setting.row(0, &basis.columns, &data.prepared.shifts, None)).pi.iter().map(|&v| finite(v)).collect()
    };
    let present: Vec<usize> = in_model.iter().filter(|&&f| f >= c).map(|&f| f - c).collect();
    let mut combos: Vec<Vec<usize>> = vec![vec![0; factors]];
    if present.iter().map(|&f| input.categorical[f].levels.len()).try_fold(1usize, usize::checked_mul).is_some_and(|v| v <= MOST_GROUPS) {
        for &f in &present {
            combos = combos
                .into_iter()
                .flat_map(|combo| {
                    (0..input.categorical[f].levels.len()).map(move |level| {
                        let mut own = combo.clone();
                        own[f] = level;
                        own
                    })
                })
                .collect();
        }
    }
    let mut profiles = Vec::new();
    for &f in in_model.iter().filter(|&&f| f < c).take(MOST_PROFILES) {
        let values = || used.iter().map(|&i| input.continuous[f][i]);
        let (low, high) = (values().fold(f64::INFINITY, f64::min), values().fold(f64::NEG_INFINITY, f64::max));
        let xs: Vec<f64> = (0..=PROFILE_STEPS).map(|i| low + (high - low) * i as f64 / PROFILE_STEPS as f64).collect();
        if xs.iter().any(|v| !v.is_finite()) {
            continue;
        }
        for combo in &combos {
            let chances =
                xs.iter().map(|&x| chances_at((0..c).map(|g| if g == f { x } else { means[g] }).collect(), combo.clone())).collect();
            let levels = (0..factors).map(|g| present.contains(&g).then(|| combo[g])).collect();
            profiles.push(Profile { predictor: f, levels, xs: xs.clone(), chances });
        }
    }
    for &f in present.iter().take(MOST_PROFILES) {
        let count = input.categorical[f].levels.len();
        let chances =
            (0..count).map(|level| chances_at(means.clone(), (0..factors).map(|g| if g == f { level } else { 0 }).collect())).collect();
        profiles.push(Profile { predictor: c + f, levels: vec![None; factors], xs: (0..count).map(|v| v as f64).collect(), chances });
    }

    let ordinal = matches!(kind, Kind::Ordinal(_));
    Ok(CategoryOutput {
        n: total,
        rows: used.len(),
        patterns,
        rank,
        counts: data.totals.clone(),
        link: if let Kind::Ordinal(link) = kind { Some(link.name().to_owned()) } else { None },
        constants: ordinal.then(|| {
            (0..cuts)
                .map(|i| {
                    let (coef, se, z, p) = stats(i, 0);
                    Constant { coef, se, z, p }
                })
                .collect()
        }),
        coefficients: ordinal.then(|| coefficients(0, 1)),
        ratios: ordinal.then(|| ratios(0)),
        reference: if let Kind::Nominal(reference) = kind { Some(reference) } else { None },
        logits: if let Kind::Nominal(reference) = kind {
            Some(
                (0..cuts)
                    .map(|l| Logit { category: Problem::category(reference, l), coefficients: coefficients(l, 0), ratios: ratios(l) })
                    .collect(),
            )
        } else {
            None
        },
        log_likelihood: finite(fitted.ll),
        null_log_likelihood: finite(null_ll),
        regression,
        terms,
        r_squared: finite(1.0 - fitted.ll / null_ll),
        aic: finite(aic),
        aicc: (total > pf + 1.0).then(|| aic + 2.0 * pf * (pf + 1.0) / (total - pf - 1.0)).and_then(finite),
        bic: finite(-2.0 * fitted.ll + pf * total.ln()),
        goodness,
        association,
        proportional,
        predictions,
        fits,
        profiles,
    })
}

/// A category's chance at a setting with its delta-method standard error and the interval of its
/// logit.
fn chance(problem: &Problem<'_>, at: &At, q: &[f64], k: usize, covariance: &[Vec<Dd>], zq: f64) -> Chance {
    // ∂ ln π by each cut's (or logit's) line, then by each coefficient.
    let pulls: Vec<f64> = match problem.kind {
        Kind::Ordinal(_) => (0..problem.cuts)
            .map(|cut| {
                if cut == k {
                    at.cells[k].above
                } else if cut + 1 == k {
                    -at.cells[k].below
                } else {
                    0.0
                }
            })
            .collect(),
        Kind::Nominal(reference) => (0..problem.cuts)
            .map(|l| {
                let o = Problem::category(reference, l);
                if o == k { sum((0..=problem.cuts).filter(|&v| v != k).map(|v| Dd::new(at.pi[v]))).to_f64() } else { -at.pi[o] }
            })
            .collect(),
    };
    let g: Vec<Dd> = match problem.kind {
        Kind::Ordinal(_) => {
            let whole = sum(pulls.iter().map(|&v| Dd::new(v)));
            pulls.iter().map(|&v| Dd::new(v)).chain(q.iter().map(|&x| whole.mul_f64(x))).collect()
        }
        Kind::Nominal(_) => pulls.iter().flat_map(|&v| [Dd::new(v)].into_iter().chain(q.iter().map(move |&x| Dd::product(v, x)))).collect(),
    };
    let variance =
        sum(g.iter().zip(covariance).filter(|(a, _)| a.hi != 0.0).map(|(a, row)| *a * sum(g.iter().zip(row).map(|(b, v)| *b * *v))));
    let spread = variance.to_f64().max(0.0).sqrt();
    let pi = at.pi[k];
    let rest = sum((0..=problem.cuts).filter(|&v| v != k).map(|v| Dd::new(at.pi[v]))).to_f64();
    let logit = at.ln_pi[k] - rest.ln();
    let wide = zq * spread / rest;
    let expit = |v: f64| (-softplus(-v)).exp();
    Chance { fit: finite(pi), se: finite(pi * spread), lower: finite(expit(logit - wide)), upper: finite(expit(logit + wide)) }
}

/// The pairs of observations in different categories: concordant when the one in the lower category
/// has the larger xᵀβ, and so the larger chance of the lower categories.
fn pairs(score: &[f64], counts: &[Vec<f64>], totals: &[f64]) -> Association {
    let k = totals.len();
    let mut order: Vec<usize> = (0..score.len()).collect();
    order.sort_by(|&a, &b| score[a].total_cmp(&score[b]));
    let whole = |v: f64| v as u128;
    // How many observations of each category have a smaller score so far.
    let mut below = vec![0u128; k];
    let (mut concordant, mut ties) = (0u128, 0u128);
    let mut i = 0;
    while i < order.len() {
        let mut j = i + 1;
        while j < order.len() && score[order[j]] - score[order[j - 1]] <= TIE {
            j += 1;
        }
        let mut group = vec![0u128; k];
        for &a in &order[i..j] {
            group.iter_mut().zip(&counts[a]).for_each(|(g, &n)| *g += whole(n));
        }
        for low in 0..k {
            for high in low + 1..k {
                concordant += group[low] * below[high];
                ties += group[low] * group[high];
            }
        }
        below.iter_mut().zip(&group).for_each(|(b, g)| *b += g);
        i = j;
    }
    let mut every = 0u128;
    for low in 0..k {
        for high in low + 1..k {
            every += whole(totals[low]) * whole(totals[high]);
        }
    }
    let discordant = every - concordant - ties;
    let gain = concordant as f64 - discordant as f64;
    let n: f64 = totals.iter().sum();
    Association {
        concordant: concordant as f64,
        discordant: discordant as f64,
        ties: ties as f64,
        somers_d: finite(gain / every as f64),
        gamma: finite(gain / (concordant + discordant) as f64),
        tau_a: finite(gain / (0.5 * n * (n - 1.0))),
    }
}

/// The score test of proportional odds: the score of the model with its own slopes for every cut, at
/// the fit with one, against the inverse of its expected information.
fn parallel(problem: &Problem<'_>, all: &[At]) -> Option<FitTest> {
    let (cuts, s) = (problem.cuts, problem.s);
    let width = s + 1;
    let size = cuts * width;
    if size > MOST_SCORES {
        return None;
    }
    let mut score = vec![Dd::ZERO; size];
    let mut information: Vec<Vec<Dd>> = (0..size).map(|i| vec![Dd::ZERO; i + 1]).collect();
    for (((at, counts), &m), q) in all.iter().zip(problem.counts).zip(problem.m).zip(problem.q) {
        let x = |a: usize| if a == 0 { 1.0 } else { q[a - 1] };
        for (k, (up, down)) in problem.pulls(at, counts).iter().enumerate() {
            for a in 0..width {
                score[k * width + a] = score[k * width + a] + (*up - *down).mul_f64(x(a));
            }
        }
        for (k, row) in problem.expected(at, m).iter().enumerate() {
            for (l, w) in row.iter().enumerate().filter(|(_, w)| w.hi != 0.0) {
                for a in 0..width {
                    for c in 0..if k == l { a + 1 } else { width } {
                        information[k * width + a][l * width + c].add(*w, x(a), x(c));
                    }
                }
            }
        }
    }
    let chi = Cholesky::new(&information)?.form(&score);
    let df = (cuts - 1) * s;
    Some(FitTest { df, chi: finite(chi), p: finite(chi2_ge(chi, df as f64)) })
}
