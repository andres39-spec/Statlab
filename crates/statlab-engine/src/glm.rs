//! Stat › Regression › Binary logistic regression and Poisson regression (P6e): a generalized
//! linear model of the chance of an event (events of trials in each row, one trial a row when the
//! response is 0 or 1) by the logit, normit or gompit link, or of a count's mean by the log link
//! with an optional exposure, on continuous and categorical predictors, their products and the
//! continuous predictors' squares, as Fit regression model builds them.
//!
//! - Binomial rows with the same value of every predictor in the model are one covariate pattern,
//!   their events and trials added; the coefficients are the same either way, and the goodness-of-
//!   fit tests, residuals and leverages are the patterns' (Poisson rows are each their own).
//! - The coefficients maximize the likelihood by Fisher's scoring: each step is the weighted least
//!   squares, on `statlab-core`'s double-double QR, of the working residuals (y − mμ)/(m·dμ/dη) on
//!   the design matrix with the weights m(dμ/dη)²/V(μ), until a step moves no coefficient by more
//!   than 10⁻¹² of its standard error (or the steps stop shrinking, at rounding); (XᵀWX)⁻¹ at the
//!   end gives the standard errors. The mean and its complement are each taken directly
//!   (1/(1 + e^−η) and 1/(1 + e^η)), so a chance near 1 keeps the digits of what it leaves.
//! - Each term's Wald chi-square b'V⁻¹b over its coefficients, and its likelihood-ratio chi-square
//!   from fitting without it; the same for all the terms against the constant alone.
//! - The deviance (each row's 2[y ln(y/mμ) + (m − y) ln((m − y)/(m(1 − μ)))], or 2[y ln(y/μ) −
//!   (y − μ)], by its series where y is near its fit), deviance R² and its adjusted form, and AIC,
//!   AICc and BIC from the full log-likelihood (with the binomial coefficients and ln y!, by
//!   Loader's saddle-point terms so that large counts keep their digits), on the rows as given.
//! - Hosmer and Lemeshow's test on up to ten groups of the patterns in order of their fitted
//!   chance, and the area under the ROC curve; odds ratios (logit) and rate ratios (Poisson) for
//!   predictors in no other term.
//!
//! Held to Bliss's beetles by the three links and the Challenger's O-rings as Dobson and Barnett
//! and Agresti print them, the Learn articles' worked examples, and mpmath at 60 digits
//! (`scripts/references/glmRegression.py`).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use statlab_core::double_double::{Dd, sum};
use statlab_core::least_squares::{LeastSquares, least_squares};
use statlab_core::pymath::{ldexp, normal_inv_cdf};
use statlab_core::scipy::{binomial_log_pmf, deviance_term, log_ndtr, ndtr, poisson_log_pmf};

use crate::EngineError;
use crate::basic_tests::chi2_ge;
use crate::fit_regression::{
    Categorical, Column, Equation, FitRegressionInput, Predict, Prediction, Prepared, Reach, check, quadratic_form, spread,
};

/// Hosmer and Lemeshow's groups.
const GROUPS: u64 = 10;

/// The most steps of the scoring.
const MOST_STEPS: usize = 2000;

/// A step this small against each coefficient's standard error ends the scoring.
const CONVERGED: f64 = 1e-12;

/// Steps below this share of their standard errors that no longer shrink are rounding.
const STAGNANT: f64 = 1e-9;

/// Steps that shrink by less than this a step have stopped shrinking: Fisher's scoring converges
/// only linearly for the normit and gompit, often at a rate of a third or a half, so a fourfold
/// test stopped those fits about 1e-10 of a standard error short.
const STALLED: f64 = 0.8;

/// A fitted chance (or its complement, or a fitted rate against the overall one) this small where the data have none is
/// a separation: the coefficients run off without bound.
const SEPARATED: f64 = 1e-13;

/// A separated row's linear predictor keeps running off by about 1 a scoring step; at an optimum
/// it moves by far less than this.
const MOVING: f64 = 1e-6;

/// A step may raise the deviance by this share of it and still count as no rise: rounding.
const ROUNDING: f64 = 1e-13;

/// How many times a scoring step is halved before the fit counts as at rounding.
const MOST_HALVINGS: usize = 60;

const SEPARATED_EVENTS: &str = "The predictors separate the events from the nonevents (completely or nearly), so the coefficients run off without bound and the model cannot be fitted.";
const SEPARATED_COUNTS: &str =
    "Some fitted means run to 0 where the counts are all 0, so the coefficients run off without bound and the model cannot be fitted.";

/// A leverage this close to 1 is 1.
const LEVERAGE_ONE: f64 = 1e-12;

/// The largest whole count, 2⁵³.
const MOST_COUNT: f64 = 9_007_199_254_740_992.0;

fn default_level() -> f64 {
    0.95
}

/// A binary logistic or Poisson regression: each row's events (0 or 1 with no trials) or count,
/// the binomial trials or the Poisson exposure, the link ("logit", "normit" or "gompit" for binary
/// data; "log" for counts), the predictors and terms as Fit regression model takes them, the
/// confidence level of the ratios' intervals, and each continuous predictor's step for its ratio.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct GlmInput {
    pub y: Vec<f64>,
    #[serde(default)]
    pub trials: Option<Vec<f64>>,
    #[serde(default)]
    pub exposure: Option<Vec<f64>>,
    #[serde(default)]
    pub link: Option<String>,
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
    /// New settings to predict the chance or the mean at.
    #[serde(default)]
    pub predict: Option<Predict>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlmCoefficient {
    pub term: Option<usize>,
    pub levels: Vec<usize>,
    pub coef: Option<f64>,
    pub se: Option<f64>,
    pub z: Option<f64>,
    pub p: Option<f64>,
    pub vif: Option<f64>,
    pub aliased: bool,
}

/// An odds or rate ratio: for a step (`unit`) of a continuous predictor, or for level A against
/// level B of a categorical one (the predictor counted after the continuous ones).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ratio {
    pub predictor: usize,
    pub unit: Option<f64>,
    pub level_a: Option<usize>,
    pub level_b: Option<usize>,
    pub ratio: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

/// A term's (or all the terms') Wald and likelihood-ratio chi-squares.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlmTest {
    pub df: usize,
    pub wald: Option<f64>,
    pub wald_p: Option<f64>,
    pub lr: Option<f64>,
    pub lr_p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FitTest {
    pub df: usize,
    pub chi: Option<f64>,
    pub p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HosmerGroup {
    pub events: f64,
    pub trials: f64,
    pub expected: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HosmerLemeshow {
    pub df: usize,
    pub chi: Option<f64>,
    pub p: Option<f64>,
    pub groups: Vec<HosmerGroup>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Goodness {
    pub deviance: FitTest,
    pub pearson: FitTest,
    pub hosmer_lemeshow: Option<HosmerLemeshow>,
}

/// A pattern unusual for its residual or its predictors: its first row, its events (or count) and
/// trials, its fitted chance (or mean), its deviance residual and that residual standardized.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlmUnusual {
    pub row: usize,
    pub y: f64,
    pub trials: Option<f64>,
    pub fit: Option<f64>,
    pub residual: Option<f64>,
    pub standardized: Option<f64>,
    pub large_residual: bool,
    pub unusual_x: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlmOutput {
    /// The rows used and their covariate patterns.
    pub n: usize,
    pub patterns: usize,
    pub rank: usize,
    pub link: String,
    pub events: Option<f64>,
    pub trials: Option<f64>,
    pub coefficients: Vec<GlmCoefficient>,
    pub ratios: Vec<Ratio>,
    pub deviance: Option<f64>,
    pub null_deviance: Option<f64>,
    pub deviance_r_squared: Option<f64>,
    pub deviance_r_squared_adj: Option<f64>,
    pub log_likelihood: Option<f64>,
    pub aic: Option<f64>,
    pub aicc: Option<f64>,
    pub bic: Option<f64>,
    pub auc: Option<f64>,
    pub regression: GlmTest,
    pub terms: Vec<GlmTest>,
    pub goodness: Goodness,
    pub equations: Vec<Equation>,
    /// Each pattern's fitted chance (or mean), deviance residual, its standardized form and leverage.
    pub fits: Vec<Option<f64>>,
    pub residuals: Vec<Option<f64>>,
    pub standardized: Vec<Option<f64>>,
    pub leverage: Vec<Option<f64>>,
    pub unusual: Vec<GlmUnusual>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub predictions: Option<Vec<Prediction>>,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

#[derive(Clone, Copy, PartialEq)]
enum Link {
    Logit,
    Normit,
    Gompit,
    Log,
}

impl Link {
    fn name(self) -> &'static str {
        match self {
            Link::Logit => "logit",
            Link::Normit => "normit",
            Link::Gompit => "gompit",
            Link::Log => "log",
        }
    }

    /// μ, 1 − μ (binomial links) and dμ/dη at η.
    fn mean(self, eta: f64) -> (f64, f64, f64) {
        self.mean_at(eta, 0.0)
    }

    /// μ, 1 − μ and dμ/dη at η = hi + lo, lo far smaller than hi: the exponentials take e^lo as
    /// 1 + lo, so a large η's own rounding does not move the mean by |η|·ε.
    fn mean_at(self, hi: f64, lo: f64) -> (f64, f64, f64) {
        match self {
            Link::Logit => {
                let down = (-hi).exp() * (1.0 - lo);
                let up = hi.exp() * (1.0 + lo);
                let mu = 1.0 / (1.0 + down);
                let rest = 1.0 / (1.0 + up);
                (mu, rest, mu * rest)
            }
            Link::Normit => {
                let density = (-0.5 * hi * hi).exp() / (2.0 * std::f64::consts::PI).sqrt();
                (ndtr(hi) + density * lo, ndtr(-hi) - density * lo, density)
            }
            Link::Gompit => {
                let e = hi.exp() * (1.0 + lo);
                (-(-e).exp_m1(), (-e).exp(), (hi - e).exp() * (1.0 + lo))
            }
            Link::Log => {
                let mu = hi.exp() * (1.0 + lo);
                (mu, f64::NAN, mu)
            }
        }
    }

    /// A binomial pattern's weight m·(dμ/dη)²/(μ(1 − μ)) at η, taken in logarithms for the normit
    /// and gompit links so that it neither overflows nor turns 0/0 far in a tail.
    fn weight(self, hi: f64, m: f64, mu: f64, rest: f64) -> f64 {
        match self {
            Link::Logit => m * mu * rest,
            Link::Normit => {
                let log_density = -0.5 * hi * hi - (2.0 * std::f64::consts::PI).sqrt().ln();
                m * (2.0 * log_density - log_ndtr(hi) - log_ndtr(-hi)).exp()
            }
            Link::Gompit => {
                let e = hi.exp();
                let log_mu = if e > 0.0 { (-(-e).exp_m1()).ln() } else { hi };
                m * (2.0 * hi - e - log_mu).exp()
            }
            Link::Log => mu,
        }
    }

    /// η at a starting mean (and its complement).
    fn eta(self, mu: f64, rest: f64) -> f64 {
        match self {
            Link::Logit => (mu / rest).ln(),
            Link::Normit => -normal_inv_cdf(rest),
            Link::Gompit => (-rest.ln()).ln(),
            Link::Log => mu.ln(),
        }
    }
}

/// The data on their covariate patterns.
struct Data<'a> {
    link: Link,
    binomial: bool,
    prepared: Prepared<'a>,
    /// Each pattern's events (or count), trials and offset.
    y: Vec<f64>,
    m: Vec<f64>,
    offset: Vec<f64>,
}

/// A model fitted by scoring.
struct Fitted {
    columns: Vec<Column>,
    values: Vec<Vec<Dd>>,
    /// The kept columns, their coefficients in the predictors' units of a power of two.
    kept: Vec<usize>,
    b: Vec<f64>,
    mu: Vec<f64>,
    rest: Vec<f64>,
    w: Vec<f64>,
    /// The last weighted least squares, at the coefficients: (XᵀWX)⁻¹ and the leverages.
    fit: LeastSquares,
    inverse: Vec<Vec<f64>>,
    deviance: f64,
}

impl Data<'_> {
    fn unit_deviance(&self, y: f64, m: f64, mu: f64, rest: f64) -> f64 {
        if self.binomial { 2.0 * (deviance_term(y, m * mu) + deviance_term(m - y, m * rest)) } else { 2.0 * deviance_term(y, mu) }
    }

    /// The patterns' means (and complements), dμ/dη and weights at the coefficients.
    fn means(&self, link: Link, values: &[Vec<Dd>], kept: &[usize], b: &[f64]) -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) {
        let k = self.y.len();
        let (mut mu, mut rest, mut d, mut w) = (vec![0.0; k], vec![0.0; k], vec![0.0; k], vec![0.0; k]);
        for i in 0..k {
            let eta = Dd::new(self.offset[i]) + sum(kept.iter().zip(b).map(|(&j, &bj)| values[j][i] * Dd::new(bj)));
            let (m_i, r_i, d_i) = link.mean_at(eta.hi, eta.lo);
            mu[i] = m_i;
            rest[i] = r_i;
            d[i] = d_i;
            w[i] = if self.binomial { link.weight(eta.hi, self.m[i], m_i, r_i) } else { m_i };
        }
        (mu, rest, d, w)
    }

    /// Each pattern's working residual, (y − mμ)/(m·dμ/dη): above a mean of one half from 1 − μ, so
    /// a pattern with every trial an event keeps its digits; 0 where dμ/dη underflows (its weight is
    /// 0 there too).
    fn working(&self, mu: &[f64], rest: &[f64], d: &[f64]) -> Vec<f64> {
        (0..self.y.len())
            .map(|i| {
                let gap = if !self.binomial {
                    self.y[i] - mu[i]
                } else if mu[i] > 0.5 {
                    (self.y[i] - self.m[i]) + self.m[i] * rest[i]
                } else {
                    self.y[i] - self.m[i] * mu[i]
                };
                let slope = if self.binomial { self.m[i] * d[i] } else { d[i] };
                if slope == 0.0 { 0.0 } else { gap / slope }
            })
            .collect()
    }

    /// The maximum-likelihood fit of the model of these terms.
    fn fit(&self, model: &[usize]) -> Result<Fitted, EngineError> {
        self.fit_with(model, self.link)
    }

    /// The fit by this link. The normit's and gompit's tails fall far faster than the logit's, so a
    /// mean within 1e-13 of 0 or 1 at the optimum need not mean separation; and whether the optimum
    /// exists does not depend on the link (Silvapulle, 1981), so the logit's fit decides.
    fn fit_with(&self, model: &[usize], link: Link) -> Result<Fitted, EngineError> {
        let k = self.y.len();
        let (columns, values) = self.prepared.design(model)?;
        // The aliased columns, by an unweighted least squares on the columns before each.
        let any: Vec<f64> = (0..k).map(|i| i as f64).collect();
        let aliased = least_squares(&values, &any, None).aliased;
        let kept: Vec<usize> = (0..columns.len()).filter(|&j| !aliased[j]).collect();
        let p = kept.len();
        if p <= 1 && !model.is_empty() {
            return Err(EngineError::new("None of the terms can be estimated from these data."));
        }
        if k < p {
            return Err(EngineError::new(format!(
                "A model with {p} coefficients needs at least {p} different settings of the predictors."
            )));
        }
        let kept_values: Vec<Vec<Dd>> = kept.iter().map(|&j| values[j].clone()).collect();
        let all: Vec<usize> = (0..p).collect();

        // The start: each pattern's own chance moved half an event toward the middle (a count
        // plus a tenth), and one weighted least squares of its η.
        let start: Vec<(f64, f64)> = (0..k)
            .map(|i| {
                if self.binomial {
                    ((self.y[i] + 0.5) / (self.m[i] + 1.0), (self.m[i] - self.y[i] + 0.5) / (self.m[i] + 1.0))
                } else {
                    (self.y[i] + 0.1, f64::NAN)
                }
            })
            .collect();
        let eta0: Vec<f64> = start.iter().zip(&self.offset).map(|(&(mu, rest), o)| link.eta(mu, rest) - o).collect();
        let w0: Vec<f64> = start
            .iter()
            .zip(&self.m)
            .map(|(&(mu, rest), &m)| {
                let eta = link.eta(mu, rest);
                let (mean, r, _) = link.mean(eta);
                if self.binomial { link.weight(eta, m, mean, r) } else { mean }
            })
            .collect();
        let mut b: Vec<f64> =
            least_squares(&kept_values, &eta0, Some(&w0)).coefficients.iter().map(|v| if v.is_finite() { *v } else { 0.0 }).collect();

        let mut last = f64::INFINITY;
        let mut converged = false;
        let mut before = b.clone();
        let deviance_at = |b: &[f64]| -> f64 {
            let (mu, rest, _, w) = self.means(link, &kept_values, &all, b);
            if w.iter().any(|v| !(*v >= 0.0 && v.is_finite())) {
                return f64::NAN;
            }
            (0..k).map(|i| self.unit_deviance(self.y[i], self.m[i], mu[i], rest[i])).sum::<f64>()
        };
        let mut current = deviance_at(&b);
        for _ in 0..MOST_STEPS {
            let (mu, rest, d, w) = self.means(link, &kept_values, &all, &b);
            if w.iter().any(|v| !(*v >= 0.0 && v.is_finite())) {
                break;
            }
            let r = self.working(&mu, &rest, &d);
            let ls = least_squares(&kept_values, &r, Some(&w));
            let inverse = ls.inverse();
            let step: Vec<f64> = ls.coefficients.iter().map(|v| if v.is_finite() { *v } else { 0.0 }).collect();
            // Full scoring steps overshoot on a model that fits badly, so a step that raises the
            // deviance (or leaves a weight that is not finite) is halved until it does not.
            let mut scale = 1.0;
            let mut next: Vec<f64> = b.iter().zip(&step).map(|(bj, sj)| bj + sj).collect();
            let mut trial = deviance_at(&next);
            let mut halvings = 0;
            let lower =
                |trial: f64, current: f64| trial.is_finite() && (current.is_nan() || trial <= current + ROUNDING * current.abs().max(1.0));
            while !lower(trial, current) && halvings < MOST_HALVINGS {
                scale *= 0.5;
                halvings += 1;
                next = b.iter().zip(&step).map(|(bj, sj)| bj + scale * sj).collect();
                trial = deviance_at(&next);
            }
            if !lower(trial, current) {
                // No step lowers the deviance: scoring has gone as far as it can.
                break;
            }
            let mut worst: f64 = 0.0;
            for (j, sj) in step.iter().enumerate() {
                let se = inverse[j][j].sqrt();
                if se > 0.0 {
                    worst = worst.max((scale * sj).abs() / se);
                }
            }
            before = std::mem::replace(&mut b, next);
            current = trial;
            // Converged, or at rounding: the steps no longer shrink.
            if worst <= CONVERGED || (worst < STAGNANT && worst > STALLED * last) {
                converged = true;
                break;
            }
            last = worst;
        }
        // Steps still shrinking slowly at rounding's level when the steps run out are as close as it gets.
        converged |= last < STAGNANT;
        if !converged && link != Link::Logit && link != Link::Log {
            // Fisher's scoring need not settle for the normit and gompit, whose expected information
            // can differ from the observed so far that its steps circle the optimum or creep away from
            // it (in exact arithmetic too); Newton's method on the observed information settles there.
            if let Some((polished, previous)) = self.newton(link, &kept_values, &b) {
                before = previous;
                b = polished;
                converged = true;
            }
        }
        let (mu, rest, d, w) = self.means(link, &kept_values, &all, &b);
        let overall = self.y.iter().sum::<f64>() / self.offset.iter().map(|o| o.exp()).sum::<f64>();
        // A row whose fitted chance runs to 0 or 1 where its data have none or all is separated
        // only while its linear predictor is still running off: at an optimum that exists a
        // fitted chance can be far below 1e-13 and stay there.
        let eta = |b: &[f64], i: usize| sum(all.iter().zip(b).map(|(&j, &bj)| kept_values[j][i] * Dd::new(bj))).to_f64();
        let moving = |i: usize| !converged || (eta(&b, i) - eta(&before, i)).abs() > MOVING;
        let mut separated = (0..k).any(|i| {
            if self.binomial {
                ((self.y[i] == 0.0 && mu[i] < SEPARATED) || (self.y[i] == self.m[i] && rest[i] < SEPARATED)) && moving(i)
            } else {
                self.y[i] == 0.0 && mu[i] / self.offset[i].exp() < SEPARATED * overall
            }
        });
        if !separated && self.binomial {
            // Quasi-complete separation can also settle: once the separated rows' weights fall to
            // nothing, the weighted fit loses the direction that separates them and scoring stops.
            // The optimum exists only if the rows whose chance stays inside (0, 1) fix every
            // coefficient (M4 review 9).
            let extreme = |i: usize| (self.y[i] == 0.0 && mu[i] < SEPARATED) || (self.y[i] == self.m[i] && rest[i] < SEPARATED);
            if (0..k).any(extreme) {
                let inside: Vec<usize> = (0..k).filter(|&i| !extreme(i)).collect();
                let rows: Vec<Vec<Dd>> = kept_values.iter().map(|column| inside.iter().map(|&i| column[i]).collect()).collect();
                let any: Vec<f64> = (0..inside.len()).map(|i| i as f64).collect();
                separated = inside.len() < p || least_squares(&rows, &any, None).aliased.iter().any(|&a| a);
            }
        }
        if separated && !self.binomial {
            // The counts' optimum exists when the rows with a count above 0 alone fix every
            // coefficient (Haberman, 1974), however small the means of the zeros come out.
            let positive: Vec<usize> = (0..k).filter(|&i| self.y[i] > 0.0).collect();
            let rows: Vec<Vec<Dd>> = kept_values.iter().map(|column| positive.iter().map(|&i| column[i]).collect()).collect();
            let any: Vec<f64> = (0..positive.len()).map(|i| i as f64).collect();
            separated = positive.len() < p || least_squares(&rows, &any, None).aliased.iter().any(|&a| a);
        }
        if separated && self.binomial && link != Link::Logit {
            separated = match self.fit_with(model, Link::Logit) {
                Ok(_) => false,
                Err(error) if error.to_string() == SEPARATED_EVENTS => true,
                Err(error) => return Err(error),
            };
        }
        if separated || w.iter().any(|v| !(*v >= 0.0 && v.is_finite())) {
            return Err(EngineError::new(if self.binomial { SEPARATED_EVENTS } else { SEPARATED_COUNTS }));
        }
        if !converged {
            return Err(EngineError::new("The fit did not converge."));
        }
        let r = self.working(&mu, &rest, &d);
        let fit = least_squares(&kept_values, &r, Some(&w));
        let inverse = fit.inverse();
        let deviance = (0..k).map(|i| self.unit_deviance(self.y[i], self.m[i], mu[i], rest[i])).sum::<f64>();
        Ok(Fitted { columns, values, kept, b, mu, rest, w, fit, inverse, deviance })
    }

    /// Newton's method on the observed information from b, each step halved while the deviance
    /// rises: the coefficients and the ones before the last step, once a step is below CONVERGED of
    /// each coefficient's standard error; None if the observed information is not positive or the
    /// steps do not settle.
    #[allow(clippy::needless_range_loop, reason = "the rows and coefficients index several arrays at once")]
    fn newton(&self, link: Link, values: &[Vec<Dd>], start: &[f64]) -> Option<(Vec<f64>, Vec<f64>)> {
        let k = self.y.len();
        let p = start.len();
        let all: Vec<usize> = (0..p).collect();
        let deviance_at = |b: &[f64]| -> f64 {
            let (mu, rest, _, w) = self.means(link, values, &all, b);
            if w.iter().any(|v| !(*v >= 0.0 && v.is_finite())) {
                return f64::NAN;
            }
            (0..k).map(|i| self.unit_deviance(self.y[i], self.m[i], mu[i], rest[i])).sum::<f64>()
        };
        let mut b = start.to_vec();
        let mut current = deviance_at(&b);
        let mut last = f64::INFINITY;
        for _ in 0..MOST_STEPS {
            // The score Σ x·u and the observed information Σ x·x'·v, each row's u and v from μ, 1 − μ,
            // dμ/dη = d, r = d/(μ(1 − μ)) and s = (d²μ/dη²)/d.
            let mut score = vec![Dd::new(0.0); p];
            let mut information = vec![vec![Dd::new(0.0); p]; p];
            for i in 0..k {
                let eta = Dd::new(self.offset[i]) + sum(all.iter().zip(&b).map(|(&j, &bj)| values[j][i] * Dd::new(bj)));
                let (mu, rest, d) = link.mean_at(eta.hi, eta.lo);
                let (r, slope) = match link {
                    Link::Gompit => {
                        let e = eta.hi.exp();
                        (e / mu, 1.0 - e)
                    }
                    _ => (d / (mu * rest), -eta.hi),
                };
                if d == 0.0 || !(r.is_finite() && slope.is_finite()) {
                    continue;
                }
                let gap = if mu > 0.5 { (self.y[i] - self.m[i]) + self.m[i] * rest } else { self.y[i] - self.m[i] * mu };
                let q = r * (slope - r * (rest - mu));
                let u = gap * r;
                let v = self.m[i] * d * r - gap * q;
                for a in 0..p {
                    let xa = values[a][i];
                    score[a] = score[a] + xa * Dd::new(u);
                    for c in 0..=a {
                        information[a][c] = information[a][c] + xa * values[c][i] * Dd::new(v);
                    }
                }
            }
            for a in 0..p {
                for c in 0..a {
                    information[c][a] = information[a][c];
                }
            }
            let inverse = invert(&information)?;
            let step: Vec<f64> = (0..p).map(|a| sum((0..p).map(|c| inverse[a][c] * score[c])).to_f64()).collect();
            let mut worst: f64 = 0.0;
            for a in 0..p {
                let se = inverse[a][a].to_f64();
                if se.is_nan() || se <= 0.0 || !step[a].is_finite() {
                    return None;
                }
                worst = worst.max(step[a].abs() / se.sqrt());
            }
            let lower = |trial: f64| trial.is_finite() && trial <= current + ROUNDING * current.abs().max(1.0);
            let mut scale = 1.0;
            let mut next: Vec<f64> = b.iter().zip(&step).map(|(bj, sj)| bj + sj).collect();
            let mut trial = deviance_at(&next);
            let mut halvings = 0;
            while !lower(trial) && halvings < MOST_HALVINGS {
                scale *= 0.5;
                halvings += 1;
                next = b.iter().zip(&step).map(|(bj, sj)| bj + scale * sj).collect();
                trial = deviance_at(&next);
            }
            if !lower(trial) {
                return None;
            }
            let previous = std::mem::replace(&mut b, next);
            current = trial;
            if scale * worst <= CONVERGED || (worst < STAGNANT && worst > STALLED * last) {
                return Some((b, previous));
            }
            last = worst;
        }
        None
    }

    /// A column's power-of-two scale: its continuous predictors' together.
    fn shift(&self, column: &Column) -> i32 {
        column.continuous.iter().map(|&f| self.prepared.shifts[f]).sum()
    }
}

/// b'V⁻¹b over these kept columns, on the correlation scale.
fn wald(fitted: &Fitted, own: &[usize]) -> f64 {
    let root: Vec<f64> = own.iter().map(|&a| fitted.inverse[a][a].sqrt()).collect();
    let block: Vec<Vec<f64>> =
        own.iter().zip(&root).map(|(&a, ra)| own.iter().zip(&root).map(|(&c, rc)| fitted.inverse[a][c] / (ra * rc)).collect()).collect();
    let b: Vec<f64> = own.iter().zip(&root).map(|(&a, ra)| fitted.b[a] / ra).collect();
    quadratic_form(&block, &b).max(0.0)
}

/// The inverse of a symmetric matrix by Gauss-Jordan elimination with partial pivoting in
/// double-double; None when it is singular.
#[allow(clippy::needless_range_loop, reason = "row operations read one row while writing another")]
fn invert(matrix: &[Vec<Dd>]) -> Option<Vec<Vec<Dd>>> {
    let p = matrix.len();
    let mut rows: Vec<Vec<Dd>> = matrix
        .iter()
        .enumerate()
        .map(|(i, row)| row.iter().copied().chain((0..p).map(|j| Dd::new(if i == j { 1.0 } else { 0.0 }))).collect())
        .collect();
    for col in 0..p {
        let pivot = (col..p).max_by(|&a, &c| rows[a][col].abs().to_f64().total_cmp(&rows[c][col].abs().to_f64()))?;
        if rows[pivot][col].to_f64() == 0.0 || !rows[pivot][col].is_finite() {
            return None;
        }
        rows.swap(col, pivot);
        let lead = rows[col][col];
        for v in rows[col].iter_mut() {
            *v = *v / lead;
        }
        for r in 0..p {
            if r != col {
                let factor = rows[r][col];
                if factor.to_f64() != 0.0 {
                    for j in 0..2 * p {
                        rows[r][j] = rows[r][j] - factor * rows[col][j];
                    }
                }
            }
        }
    }
    Some(rows.into_iter().map(|row| row[p..].to_vec()).collect())
}

fn test(df: usize, wald: f64, lr: f64) -> GlmTest {
    let df_f = df as f64;
    let wald = finite(wald);
    let lr = finite(lr);
    GlmTest { df, wald, wald_p: wald.map(|v| chi2_ge(v, df_f)), lr, lr_p: lr.map(|v| chi2_ge(v, df_f)) }
}

fn whole(v: f64) -> bool {
    v.is_finite() && v >= 0.0 && v.fract() == 0.0 && v <= MOST_COUNT
}

/// Stat › Regression › Binary logistic regression.
pub fn binary_logistic(input: &GlmInput) -> Result<GlmOutput, EngineError> {
    let link = match input.link.as_deref() {
        None | Some("logit") => Link::Logit,
        Some("normit") => Link::Normit,
        Some("gompit") => Link::Gompit,
        _ => return Err(EngineError::new("The link must be logit, normit or gompit.")),
    };
    if input.exposure.is_some() {
        return Err(EngineError::new("Binary logistic regression takes no exposure."));
    }
    glm(input, link)
}

/// Stat › Regression › Poisson regression.
pub fn poisson_regression(input: &GlmInput) -> Result<GlmOutput, EngineError> {
    match input.link.as_deref() {
        None | Some("log") => {}
        _ => return Err(EngineError::new("The link must be log.")),
    }
    if input.trials.is_some() {
        return Err(EngineError::new("Poisson regression takes no trials."));
    }
    glm(input, Link::Log)
}

fn glm(input: &GlmInput, link: Link) -> Result<GlmOutput, EngineError> {
    let binomial = link != Link::Log;
    let n = input.y.len();
    let c = input.continuous.len();
    let k_cats = input.categorical.len();
    let rows_input = FitRegressionInput {
        y: input.y.clone(),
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
    if !binomial
        && let Some(predict) = &input.predict
        && input.exposure.is_some() != predict.exposure.is_some()
    {
        return Err(EngineError::new("The new settings need an exposure when the counts have one, and only then."));
    }
    if binomial && input.predict.as_ref().is_some_and(|p| p.exposure.is_some()) {
        return Err(EngineError::new("Binary logistic regression takes no exposure."));
    }
    if n == 0 {
        return Err(EngineError::new("There are no rows to fit."));
    }
    if input.trials.as_ref().is_some_and(|t| t.len() != n) || input.exposure.as_ref().is_some_and(|t| t.len() != n) {
        return Err(EngineError::new("The response and the predictors must have the same number of values."));
    }
    if !(input.level > 0.0 && input.level < 1.0) {
        return Err(EngineError::new("The confidence level must be above 0 and below 1."));
    }
    if !input.units.is_empty() && (input.units.len() != c || input.units.iter().any(|u| !(u.is_finite() && *u != 0.0))) {
        return Err(EngineError::new("Each continuous predictor's step for its ratio must be a number other than 0."));
    }
    let trials: Vec<f64> = input.trials.clone().unwrap_or_else(|| vec![1.0; n]);
    if binomial {
        if trials.iter().any(|&m| !(whole(m) && m >= 1.0)) {
            return Err(EngineError::new("The trials must be whole numbers of at least 1."));
        }
        if input.y.iter().zip(&trials).any(|(&y, &m)| !whole(y) || y > m) {
            return Err(EngineError::new("The events must be whole numbers from 0 to the trials."));
        }
        if trials.iter().sum::<f64>() > MOST_COUNT {
            return Err(EngineError::new("There are too many trials."));
        }
    } else {
        if input.y.iter().any(|&y| !whole(y)) {
            return Err(EngineError::new("The counts must be whole numbers of at least 0."));
        }
        if input.exposure.as_ref().is_some_and(|e| e.iter().any(|v| !(v.is_finite() && *v > 0.0))) {
            return Err(EngineError::new("The exposure must be above 0."));
        }
    }
    let events: f64 = input.y.iter().sum();
    let total: f64 = trials.iter().sum();
    if binomial && (events == 0.0 || events == total) {
        return Err(EngineError::new("The response needs both events and nonevents."));
    }
    if !binomial && events == 0.0 {
        return Err(EngineError::new("The counts are all 0."));
    }

    // The covariate patterns.
    let mut in_model: Vec<usize> = input.terms.iter().flatten().copied().collect();
    in_model.sort_unstable();
    in_model.dedup();
    let mut members: Vec<Vec<usize>> = Vec::new();
    if binomial {
        let mut index: HashMap<Vec<u64>, usize> = HashMap::new();
        for i in 0..n {
            let key: Vec<u64> = in_model
                .iter()
                .map(|&f| if f < c { (input.continuous[f][i] + 0.0).to_bits() } else { input.categorical[f - c].codes[i] as u64 })
                .collect();
            match index.get(&key) {
                Some(&g) => members[g].push(i),
                None => {
                    index.insert(key, members.len());
                    members.push(vec![i]);
                }
            }
        }
    } else {
        members = (0..n).map(|i| vec![i]).collect();
    }
    let first: Vec<usize> = members.iter().map(|g| g[0]).collect();
    let rows = |i: usize| input.rows.get(i).copied().unwrap_or(i + 1);
    let y: Vec<f64> = members.iter().map(|g| g.iter().map(|&i| input.y[i]).sum()).collect();
    let m: Vec<f64> = members.iter().map(|g| g.iter().map(|&i| trials[i]).sum()).collect();
    let offset: Vec<f64> = first.iter().map(|&i| input.exposure.as_ref().map_or(0.0, |e| e[i].ln())).collect();
    let pattern_input = FitRegressionInput {
        y: y.clone(),
        continuous: input.continuous.iter().map(|col| first.iter().map(|&i| col[i]).collect()).collect(),
        categorical: input
            .categorical
            .iter()
            .map(|cat| Categorical { levels: cat.levels.clone(), codes: first.iter().map(|&i| cat.codes[i]).collect() })
            .collect(),
        terms: input.terms.clone(),
        weights: None,
        rows: first.iter().map(|&i| rows(i)).collect(),
        selection: None,
        predict: None,
        level: input.level,
        effects: false,
        means: false,
        comparisons: false,
    };
    let data = Data { link, binomial, prepared: Prepared::new(&pattern_input), y, m, offset };
    let k = data.y.len();
    let model: Vec<usize> = (0..input.terms.len()).collect();
    let fitted = data.fit(&model)?;
    let null = data.fit(&[])?;
    let p = fitted.kept.len();
    let place = |j: usize| fitted.kept.iter().position(|&a| a == j);

    // The coefficients in the predictors' own units.
    let total_w: Dd = sum(fitted.w.iter().map(|&v| Dd::new(v)));
    let w_dd: Vec<Dd> = fitted.w.iter().map(|&v| Dd::new(v)).collect();
    let coefficients: Vec<GlmCoefficient> = fitted
        .columns
        .iter()
        .enumerate()
        .map(|(j, column)| match place(j) {
            None => GlmCoefficient {
                term: column.term,
                levels: column.levels.clone(),
                coef: None,
                se: None,
                z: None,
                p: None,
                vif: None,
                aliased: true,
            },
            Some(a) => {
                let shift = data.shift(column);
                let se = fitted.inverse[a][a].sqrt();
                let z = finite(fitted.b[a] / se);
                let vif = (j > 0).then(|| fitted.inverse[a][a] * spread(&fitted.values[j], &w_dd, total_w).to_f64()).and_then(finite);
                GlmCoefficient {
                    term: column.term,
                    levels: column.levels.clone(),
                    coef: finite(ldexp(fitted.b[a], shift)),
                    se: finite(ldexp(se, shift)),
                    z,
                    p: z.map(|z| 2.0 * ndtr(-z.abs())),
                    vif,
                    aliased: false,
                }
            }
        })
        .collect();

    // The tests.
    let own_all: Vec<usize> = (0..p).filter(|&a| fitted.kept[a] > 0).collect();
    let regression = if own_all.is_empty() {
        test(0, f64::NAN, f64::NAN)
    } else {
        test(own_all.len(), wald(&fitted, &own_all), (null.deviance - fitted.deviance).max(0.0))
    };
    let mut terms = Vec::new();
    for &t in &model {
        let own: Vec<usize> = (0..p).filter(|&a| fitted.columns[fitted.kept[a]].term == Some(t)).collect();
        if own.is_empty() {
            terms.push(GlmTest { df: 0, wald: None, wald_p: None, lr: None, lr_p: None });
            continue;
        }
        let rest: Vec<usize> = model.iter().copied().filter(|&u| u != t).collect();
        // A reduced model that cannot be fitted (the rest of the terms separate the events) leaves
        // this term without its likelihood-ratio test, not the whole analysis.
        let lr = data.fit(&rest).map_or(f64::NAN, |without| (without.deviance - fitted.deviance).max(0.0));
        terms.push(test(own.len(), wald(&fitted, &own), lr));
    }

    // The deviance and log-likelihood on the rows as given.
    let mut pattern_of = vec![0; n];
    for (g, group) in members.iter().enumerate() {
        for &i in group {
            pattern_of[i] = g;
        }
    }
    let row_sums = |fit: &Fitted| -> (f64, f64) {
        let mut deviance = Vec::with_capacity(n);
        let mut log_l = Vec::with_capacity(n);
        for i in 0..n {
            let g = pattern_of[i];
            let (mu, rest) = (fit.mu[g], fit.rest[g]);
            deviance.push(Dd::new(data.unit_deviance(input.y[i], trials[i], mu, rest)));
            log_l.push(Dd::new(if binomial { binomial_log_pmf(input.y[i], trials[i], mu, rest) } else { poisson_log_pmf(input.y[i], mu) }));
        }
        (sum(deviance).to_f64(), sum(log_l).to_f64())
    };
    let (row_deviance, log_l) = row_sums(&fitted);
    let (null_row_deviance, _) = row_sums(&null);
    let (r_squared, r_squared_adj) = if null_row_deviance > 0.0 {
        (Some(1.0 - row_deviance / null_row_deviance), Some((1.0 - (row_deviance + (p - 1) as f64) / null_row_deviance).max(0.0)))
    } else {
        (None, None)
    };
    let pf = p as f64;
    let nf = n as f64;
    let minus_two = -2.0 * log_l;
    let aic = minus_two + 2.0 * pf;
    let aicc = (n > p + 1).then(|| aic + 2.0 * pf * (pf + 1.0) / (nf - pf - 1.0)).and_then(finite);
    let bic = minus_two + pf * nf.ln();

    // The goodness of fit, on the patterns.
    let expected = |i: usize| if binomial { data.m[i] * fitted.mu[i] } else { fitted.mu[i] };
    let pearson: f64 = (0..k)
        .map(|i| {
            let e = expected(i);
            let v = if binomial { e * fitted.rest[i] } else { e };
            (data.y[i] - e).powi(2) / v
        })
        .sum();
    let df_fit = k.saturating_sub(p);
    let fit_test =
        |chi: f64| FitTest { df: df_fit, chi: finite(chi), p: (df_fit > 0).then(|| chi2_ge(chi, df_fit as f64)).and_then(finite) };
    let mut goodness = Goodness { deviance: fit_test(fitted.deviance), pearson: fit_test(pearson), hosmer_lemeshow: None };
    let mut auc = None;
    if binomial {
        let mut order: Vec<usize> = (0..k).collect();
        order.sort_by(|&a, &b| fitted.mu[a].total_cmp(&fitted.mu[b]).then(first[a].cmp(&first[b])));
        let total_trials = total as u64;
        let mut groups: Vec<(u64, Vec<usize>)> = Vec::new();
        let mut cumulative: u64 = 0;
        for &i in &order {
            cumulative += data.m[i] as u64;
            let g = (GROUPS * cumulative).div_ceil(total_trials);
            match groups.last_mut() {
                Some((last, list)) if *last == g => list.push(i),
                _ => groups.push((g, vec![i])),
            }
        }
        if groups.len() >= 3 {
            let mut chi = Vec::new();
            let mut listed = Vec::new();
            for (_, list) in &groups {
                let events: f64 = list.iter().map(|&i| data.y[i]).sum();
                let trials_g: f64 = list.iter().map(|&i| data.m[i]).sum();
                let e = sum(list.iter().map(|&i| Dd::new(data.m[i]) * Dd::new(fitted.mu[i]))).to_f64();
                let e_rest = sum(list.iter().map(|&i| Dd::new(data.m[i]) * Dd::new(fitted.rest[i]))).to_f64();
                chi.push((events - e).powi(2) / (e * e_rest / trials_g));
                listed.push(HosmerGroup { events, trials: trials_g, expected: finite(e) });
            }
            let df = groups.len() - 2;
            let chi: f64 = chi.iter().sum();
            goodness.hosmer_lemeshow = Some(HosmerLemeshow { df, chi: finite(chi), p: finite(chi2_ge(chi, df as f64)), groups: listed });
        }
        // The area under the ROC curve: each event against each nonevent of a smaller fitted chance.
        let nonevents_total = total - events;
        let mut below = 0.0;
        let mut concordant = Vec::new();
        let mut i = 0;
        while i < order.len() {
            let mut j = i;
            while j < order.len() && fitted.mu[order[j]] == fitted.mu[order[i]] {
                j += 1;
            }
            let tie_events: f64 = order[i..j].iter().map(|&a| data.y[a]).sum();
            let tie_nonevents: f64 = order[i..j].iter().map(|&a| data.m[a] - data.y[a]).sum();
            concordant.push(Dd::new(tie_events) * Dd::new(below + 0.5 * tie_nonevents));
            below += tie_nonevents;
            i = j;
        }
        auc = finite((sum(concordant) / (Dd::new(events) * Dd::new(nonevents_total))).to_f64());
    }

    // The odds or rate ratios.
    let mut ratios = Vec::new();
    if matches!(link, Link::Logit | Link::Log) {
        let z = normal_inv_cdf(0.5 + 0.5 * input.level);
        let interval = |est: f64, se: f64| (finite(est.exp()), finite((est - z * se).exp()), finite((est + z * se).exp()));
        for f in 0..c + k_cats {
            let holding: Vec<usize> = model.iter().copied().filter(|&t| input.terms[t].contains(&f)).collect();
            if holding.len() != 1 || input.terms[holding[0]].len() != 1 {
                continue;
            }
            let t = holding[0];
            let own: Vec<usize> = (0..fitted.columns.len()).filter(|&j| fitted.columns[j].term == Some(t)).collect();
            let true_b = |a: usize| ldexp(fitted.b[a], data.shift(&fitted.columns[fitted.kept[a]]));
            let true_v = |a: usize, b: usize| {
                ldexp(fitted.inverse[a][b], data.shift(&fitted.columns[fitted.kept[a]]) + data.shift(&fitted.columns[fitted.kept[b]]))
            };
            if f < c {
                let Some(a) = place(own[0]) else { continue };
                let u = input.units.get(f).copied().unwrap_or(1.0);
                let (ratio, lower, upper) = interval(true_b(a) * u, true_v(a, a).sqrt() * u.abs());
                ratios.push(Ratio { predictor: f, unit: Some(u), level_a: None, level_b: None, ratio, lower, upper });
            } else {
                let count = input.categorical[f - c].levels.len();
                let column_of = |level: usize| own.iter().copied().find(|&j| fitted.columns[j].levels == [level]);
                for la in 1..count {
                    for lb in 0..la {
                        let ja = column_of(la);
                        let jb = if lb == 0 { None } else { column_of(lb) };
                        let (Some(a), b) = (ja.and_then(place), jb.and_then(place)) else { continue };
                        if lb > 0 && b.is_none() {
                            continue;
                        }
                        let (est, var) = match b {
                            Some(b) => (true_b(a) - true_b(b), true_v(a, a) + true_v(b, b) - 2.0 * true_v(a, b)),
                            None => (true_b(a), true_v(a, a)),
                        };
                        let (ratio, lower, upper) = interval(est, var.max(0.0).sqrt());
                        ratios.push(Ratio { predictor: f, unit: None, level_a: Some(la), level_b: Some(lb), ratio, lower, upper });
                    }
                }
            }
        }
    }

    // Each pattern's fit, residual and leverage, and the unusual ones.
    let mut fits = Vec::with_capacity(k);
    let mut residuals = Vec::with_capacity(k);
    let mut standardized = Vec::with_capacity(k);
    let mut leverage = Vec::with_capacity(k);
    let limit = (3.0 * pf / k as f64).min(0.99);
    let mut unusual = Vec::new();
    for (i, &start) in first.iter().enumerate().take(k) {
        let d = data.unit_deviance(data.y[i], data.m[i], fitted.mu[i], fitted.rest[i]).max(0.0);
        let e = expected(i);
        let r = if data.y[i] >= e { d.sqrt() } else { -d.sqrt() };
        let h = fitted.fit.leverage[i];
        let s = (1.0 - h > LEVERAGE_ONE).then(|| r / (1.0 - h).sqrt()).and_then(finite);
        fits.push(finite(fitted.mu[i]));
        residuals.push(finite(r));
        standardized.push(s);
        leverage.push(finite(h));
        let large_residual = s.is_some_and(|v| v.abs() > 2.0);
        let unusual_x = h > limit;
        if large_residual || unusual_x {
            unusual.push(GlmUnusual {
                row: rows(start),
                y: data.y[i],
                trials: binomial.then_some(data.m[i]),
                fit: finite(fitted.mu[i]),
                residual: finite(r),
                standardized: s,
                large_residual,
                unusual_x,
            });
        }
    }

    // The equations.
    let raw: Vec<Option<f64>> =
        (0..fitted.columns.len()).map(|j| place(j).map(|a| ldexp(fitted.b[a], data.shift(&fitted.columns[j])))).collect();
    let equations = data.prepared.equations(&in_model, &fitted.columns, &raw);

    // The predictions at the new settings: η and its standard error, the interval on η taken
    // through the link, and the standard error of the fit by the delta method.
    let predictions = input.predict.as_ref().map(|predict| {
        let reach = Reach::new(&fitted.values, None);
        let z = normal_inv_cdf(1.0 - (1.0 - input.level) / 2.0);
        (0..predict.len())
            .map(|i| {
                let x = predict.row(i, &fitted.columns, &data.prepared.shifts, None);
                let xk: Vec<Dd> = fitted.kept.iter().map(|&j| x[j]).collect();
                let offset = predict.exposure.as_ref().map_or(0.0, |e| e[i].ln());
                let eta = Dd::new(offset) + sum(xk.iter().zip(&fitted.b).map(|(&v, &b)| v * Dd::new(b)));
                // xᵀ(XᵀWX)⁻¹x through the last weighted QR, in double-double.
                let se_eta = fitted.fit.predict(&xk).1.max(0.0).sqrt();
                let (mu, _, d) = link.mean_at(eta.hi, eta.lo);
                let (low, high) = (eta - Dd::new(z * se_eta), eta + Dd::new(z * se_eta));
                let (lower, _, _) = link.mean_at(low.hi, low.lo);
                let (upper, _, _) = link.mean_at(high.hi, high.lo);
                Prediction {
                    row: predict.place(i),
                    fit: finite(mu),
                    se: finite(d * se_eta),
                    lower: finite(lower),
                    upper: finite(upper),
                    pi_lower: None,
                    pi_upper: None,
                    beyond: reach.beyond(&x),
                }
            })
            .collect()
    });

    Ok(GlmOutput {
        n,
        patterns: k,
        rank: p,
        link: link.name().to_string(),
        events: binomial.then_some(events),
        trials: binomial.then_some(total),
        coefficients,
        ratios,
        deviance: finite(row_deviance),
        null_deviance: finite(null_row_deviance),
        deviance_r_squared: r_squared.and_then(finite),
        deviance_r_squared_adj: r_squared_adj.and_then(finite),
        log_likelihood: finite(log_l),
        aic: finite(aic),
        aicc,
        bic: finite(bic),
        auc,
        regression,
        terms,
        goodness,
        equations,
        fits,
        residuals,
        standardized,
        leverage,
        unusual,
        predictions,
    })
}
