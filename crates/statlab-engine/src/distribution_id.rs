//! Stat › Quality Tools › Individual distribution identification (P11): 14 distributions and the
//! Box-Cox and Johnson transformations fitted to the same values, each with its parameters, its
//! Anderson-Darling statistic with a p-value, its percentiles with intervals and its probability
//! plot, so that a distribution can be chosen before a capability analysis.
//!
//! - Fits: maximum likelihood (`statlab_core::life`, complete data), but the normal and lognormal
//!   take the n − 1 standard deviation, as the Probability plot does. A threshold is the highest
//!   maximum inside its range; where the likelihood only rises toward the smallest value (it has no
//!   maximum then), the threshold is the one whose own fit expects the smallest of n values where it
//!   was, held as known; and where it only rises as the threshold falls, the distribution is left
//!   out, since the same one without logarithms fits as well.
//! - A² = −n − Σ(2i − 1)(ln F(x₍ᵢ₎) + ln(1 − F(x₍ₙ₊₁₋ᵢ₎)))/n. Its p-value comes from D'Agostino and
//!   Stephens's tables (1986) for each distribution (`statlab_core::fit_tests`), from their formula
//!   for the normal, the lognormal and the transformations, and from Lockhart and Stephens's (1994)
//!   for the 3-parameter Weibull. The 3-parameter lognormal, gamma and loglogistic have no
//!   published table, so none is given.
//! - Whether a threshold earns its place: 2(ln L with it − ln L without) against χ² with 1 degree
//!   of freedom, for data above 0 and a threshold at a maximum. For the exponential the threshold's
//!   maximum is the smallest value, where that law does not hold; the exact chance is
//!   ((x̄ − x₍₁₎)/x̄)ⁿ⁻¹.
//! - Percentiles: as `life` gives them; the normal's and lognormal's as the Probability plot does
//!   (standard error s√(1/n + z²/2n)); a transformation's are the normal's on the transformed values,
//!   taken back to the data's units with their ends (none where the transformation has no value).
//! - Probability plots: the values at (i − 0.3)/(n + 0.4) against the distribution's own scale, on
//!   ln x, or ln(x − threshold), for the distributions of logarithms.

use serde::Deserialize;
use serde_json::{Map, Value, json};
use statlab_core::fit_tests::{self, Fitted, anderson_darling_p as table_p};
use statlab_core::incomplete::gamma_inc_inv;
use statlab_core::life::gamma::{GammaFit, fit_gamma};
use statlab_core::life::{Base, Data, Family, Fit, LifeError, Model, Observation, ThresholdKind};
use statlab_core::pymath::{erfc, ldexp, lgamma, normal_inv_cdf};
use statlab_core::scipy::{kurtosis_unbiased, log_ndtr, ndtr, skew_unbiased};
use statlab_core::sum::np_median;

use crate::EngineError;
use crate::capability_more::{CapabilityMoreInput, capability_more, mean, sd};
use crate::johnson::{Curve, Johnson, Sample, drawn, p_value, shares, sorted_values};
use crate::normality::{PValue, anderson_darling, anderson_darling_p};

/// The most values the analysis takes.
pub const MOST_VALUES: usize = 20_000;
/// The most percentiles.
pub const MOST_PERCENTS: usize = 50;

/// Every distribution and transformation, in the order they are given.
pub const IDS: [&str; 16] = [
    "normal",
    "box-cox",
    "lognormal",
    "lognormal3",
    "exponential",
    "exponential2",
    "weibull",
    "weibull3",
    "smallest-extreme",
    "largest-extreme",
    "gamma",
    "gamma3",
    "logistic",
    "loglogistic",
    "loglogistic3",
    "johnson",
];

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistributionIdInput {
    /// The column, a row each, or the rows of several columns one after another; null for missing.
    pub values: Vec<Option<f64>>,
    /// The distributions and transformations to fit, by `IDS`.
    pub families: Vec<String>,
    /// The percentiles, as percents.
    #[serde(default)]
    pub percents: Vec<f64>,
    #[serde(default = "ninety_five")]
    pub confidence: f64,
    /// Box-Cox's λ: "rounded" (to 0.5) or "optimal".
    #[serde(default = "rounded")]
    pub lambda_choice: String,
    /// The p-value a Johnson transformation must pass.
    #[serde(default = "tenth")]
    pub criterion: f64,
}

fn ninety_five() -> f64 {
    0.95
}

fn rounded() -> String {
    "rounded".to_owned()
}

fn tenth() -> f64 {
    0.10
}

/// ln x (a power of 0) or (x^λ − 1)/λ of values above 0 in order, less what the smallest gives and in
/// its units, so that values close together beside their size keep the digits that differ; a normal
/// fits these as it fits ln x and x^λ.
fn powers(x: &[f64], lambda: f64) -> Vec<f64> {
    let least = x[0];
    x.iter()
        .map(|v| {
            let ln = if *v <= 2.0 * least { ((v - least) / least).ln_1p() } else { v.ln() - least.ln() };
            if lambda == 0.0 { ln } else { (lambda * ln).exp_m1() / lambda }
        })
        .collect()
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// What was fitted.
pub(crate) enum Shape {
    /// Fitted to x less `from`: 0, or the smallest value when the distribution has a threshold.
    Life {
        fit: Box<Fit>,
        from: f64,
    },
    Gamma {
        fit: GammaFit,
        from: f64,
    },
    /// A normal for x, or for ln x, with the n − 1 standard deviation.
    Normal {
        mean: f64,
        sd: f64,
        log: bool,
        n: f64,
    },
    /// A normal for x^λ, or ln x.
    BoxCox {
        lambda: f64,
        mean: f64,
        sd: f64,
        n: f64,
    },
    Johnson {
        johnson: Johnson,
        mean: f64,
        sd: f64,
        n: f64,
    },
}

/// One distribution or transformation fitted.
pub(crate) struct Candidate {
    pub shape: Shape,
    pub parameters: Vec<(&'static str, f64)>,
    pub ad: f64,
    pub p: Option<PValue>,
    /// The threshold's test: the statistic and its p-value.
    pub threshold_test: Option<(f64, f64)>,
    /// Whether the threshold was set by the smallest value's rule and held.
    pub held: bool,
}

/// Why a distribution was left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Left {
    /// It takes values above 0 only.
    Positive,
    /// Its threshold runs off below the data.
    RunsOff,
    /// No fit was found.
    NoFit,
    /// Its shape is past `LARGEST_SHAPE`.
    LikeNormal,
    /// No Johnson curve passes the criterion.
    NoCurve,
}

impl Left {
    pub fn id(self) -> &'static str {
        match self {
            Left::Positive => "positive",
            Left::RunsOff => "runs-off",
            Left::NoFit => "no-fit",
            Left::LikeNormal => "like-normal",
            Left::NoCurve => "no-curve",
        }
    }
}

impl From<LifeError> for Left {
    fn from(error: LifeError) -> Left {
        match error {
            LifeError::Nonpositive => Left::Positive,
            LifeError::ThresholdRunsOff => Left::RunsOff,
            _ => Left::NoFit,
        }
    }
}

/// x^λ, or ln x at λ = 0.
fn power(x: f64, lambda: f64) -> f64 {
    if lambda == 0.0 { x.ln() } else { x.powf(lambda) }
}

/// A gamma's largest shape k. Its skewness is 2/√k, 0.00002 there, so it is the normal to every digit
/// a sample could tell apart, while its tails take about √k terms (a minute of them at 10¹³).
const LARGEST_SHAPE: f64 = 1e10;

/// Fits each distribution once to sorted values.
pub(crate) struct Fitter<'a> {
    pub x: &'a [f64],
    data: Data,
    /// The values past the smallest, on which a threshold is found: a billion off, the threshold as
    /// one double would jump by a millionth of the spread and its search would not settle.
    past: Vec<f64>,
    past_data: Data,
    pub lambda_choice: &'a str,
    pub criterion: f64,
}

impl<'a> Fitter<'a> {
    pub fn new(x: &'a [f64], lambda_choice: &'a str, criterion: f64) -> Fitter<'a> {
        let exact = |x: &[f64]| Data::new(x.iter().map(|v| Observation::Exact(*v)).collect());
        let past: Vec<f64> = x.iter().map(|v| v - x[0]).collect();
        Fitter { x, data: exact(x), past_data: exact(&past), past, lambda_choice, criterion }
    }

    fn life(&self, family: Family) -> Result<Fit, Left> {
        if family.is_log() && !family.has_threshold() && self.x[0] <= 0.0 {
            return Err(Left::Positive);
        }
        Ok(Model::new(family, if family.has_threshold() { &self.past_data } else { &self.data }).fit()?)
    }

    fn gamma(&self, with_threshold: bool) -> Result<GammaFit, Left> {
        if !with_threshold && self.x[0] <= 0.0 {
            return Err(Left::Positive);
        }
        Ok(fit_gamma(if with_threshold { &self.past } else { self.x }, &self.data.weights, with_threshold)?)
    }

    /// The test of a threshold at a maximum against none.
    fn threshold_test(&self, with: f64, without: Result<f64, Left>) -> Option<(f64, f64)> {
        let statistic = (2.0 * (with - without.ok()?)).max(0.0);
        statistic.is_finite().then(|| (statistic, erfc((statistic / 2.0).sqrt())))
    }

    pub fn fit(&self, id: &str) -> Result<Candidate, Left> {
        let (x, n) = (self.x, self.x.len());
        let count = n as f64;
        let normal = |y: &[f64]| {
            let (m, s) = (mean(y), sd(y));
            let ad = anderson_darling(y, m, s);
            (m, s, ad, anderson_darling_p(ad, y.len()))
        };
        match id {
            "normal" => {
                // About the smallest value, so values a billion off keep the digits that differ.
                let past: Vec<f64> = x.iter().map(|v| v - x[0]).collect();
                let (_, s, ad, p) = normal(&past);
                let m = mean(x);
                Ok(Candidate {
                    shape: Shape::Normal { mean: m, sd: s, log: false, n: count },
                    parameters: vec![("location", m), ("scale", s)],
                    ad,
                    p: Some(p),
                    threshold_test: None,
                    held: false,
                })
            }
            "lognormal" => {
                if x[0] <= 0.0 {
                    return Err(Left::Positive);
                }
                let m = mean(&x.iter().map(|v| v.ln()).collect::<Vec<f64>>());
                let (_, s, ad, p) = normal(&powers(x, 0.0));
                if s.is_nan() || s <= 0.0 {
                    return Err(Left::NoFit);
                }
                Ok(Candidate {
                    shape: Shape::Normal { mean: m, sd: s, log: true, n: count },
                    parameters: vec![("location", m), ("scale", s)],
                    ad,
                    p: Some(p),
                    threshold_test: None,
                    held: false,
                })
            }
            "box-cox" => {
                if x[0] <= 0.0 {
                    return Err(Left::Positive);
                }
                let input = CapabilityMoreInput {
                    analysis: "box-cox".to_owned(),
                    values: x.iter().map(|v| Some(*v)).collect(),
                    lambda_choice: Some(self.lambda_choice.to_owned()),
                    ..CapabilityMoreInput::default()
                };
                let out = capability_more(&input).map_err(|_| Left::NoFit)?;
                let read = |key: &str| out[key].as_f64();
                let (Some(lambda), Some(m), Some(s), Some(given)) = (read("used"), read("mean"), read("sd"), read("ad")) else {
                    return Err(Left::NoFit);
                };
                // Past e³⁵⁰ the squares of the powers would leave the doubles.
                let ad = if lambda * (x[n - 1] / x[0]).ln() < 350.0 { normal(&powers(x, lambda)).2 } else { given };
                Ok(Candidate {
                    shape: Shape::BoxCox { lambda, mean: m, sd: s, n: count },
                    parameters: vec![("lambda", lambda), ("location", m), ("scale", s)],
                    ad,
                    p: Some(anderson_darling_p(ad, n)),
                    threshold_test: None,
                    held: false,
                })
            }
            "johnson" => {
                let sample = Sample::new(x);
                let search = sample.search();
                let (johnson, ad) = search.best.and_then(|i| search.tried[i].fitted).ok_or(Left::NoCurve)?;
                let p = anderson_darling_p(ad, n);
                if p.0 <= self.criterion {
                    return Err(Left::NoCurve);
                }
                let y = sample.transformed(&johnson).ok_or(Left::NoCurve)?;
                let (m, s) = (mean(&y), sd(&y));
                let mut parameters = vec![("gamma", johnson.gamma_in_units()), ("eta", johnson.eta), ("epsilon", johnson.location())];
                if let Some(lambda) = johnson.scale() {
                    parameters.push(("width", lambda));
                }
                parameters.extend([("location", m), ("scale", s)]);
                Ok(Candidate {
                    shape: Shape::Johnson { johnson, mean: m, sd: s, n: count },
                    parameters,
                    ad,
                    p: Some(p),
                    threshold_test: None,
                    held: false,
                })
            }
            "gamma" | "gamma3" => {
                let with_threshold = id == "gamma3";
                let fit = self.gamma(with_threshold)?;
                if fit.shape > LARGEST_SHAPE {
                    return Err(if with_threshold { Left::RunsOff } else { Left::LikeNormal });
                }
                let held = fit.threshold_kind == ThresholdKind::FirstFailure;
                let mut parameters = vec![("shape", fit.shape), ("scale", fit.scale)];
                let from = if with_threshold { x[0] } else { 0.0 };
                if with_threshold {
                    parameters.push(("threshold", from + fit.threshold));
                }
                let (ln_f, ln_s): (Vec<f64>, Vec<f64>) = (if with_threshold { &self.past } else { x })
                    .iter()
                    .map(|v| {
                        let (f, s) = fit.chances(*v);
                        (f.ln(), s.ln())
                    })
                    .unzip();
                let ad = fit_tests::anderson_darling(&ln_f, &ln_s);
                Ok(Candidate {
                    parameters,
                    p: (!with_threshold).then(|| table_p(Fitted::Gamma(fit.shape), ad, n)),
                    threshold_test: if with_threshold && !held {
                        self.threshold_test(fit.log_likelihood, self.gamma(false).map(|f| f.log_likelihood))
                    } else {
                        None
                    },
                    ad,
                    held,
                    shape: Shape::Gamma { fit, from },
                })
            }
            _ => {
                let family = Family::from_id(id).ok_or(Left::NoFit)?;
                let fit = self.life(family)?;
                let held = fit.threshold_kind == ThresholdKind::FirstFailure;
                let from = if family.has_threshold() { x[0] } else { 0.0 };
                let parameters: Vec<(&'static str, f64)> = fit
                    .parameters(&[], 0, 1.0)
                    .into_iter()
                    .map(|p| (p.name, if p.name == "threshold" { from + p.point.estimate } else { p.point.estimate }))
                    .collect();
                let base = family.base();
                let z: Vec<f64> = x.iter().map(|v| fit.standardized(v - from, &[], 0)).collect();
                let ln_f: Vec<f64> = z.iter().map(|z| base.ln_cdf(*z).value).collect();
                let ln_s: Vec<f64> = z.iter().map(|z| base.ln_sf(*z).value).collect();
                let ad = fit_tests::anderson_darling(&ln_f, &ln_s);
                let law = match family {
                    Family::Exponential => Some(Fitted::Exponential),
                    Family::Exponential2 => Some(Fitted::ShiftedExponential),
                    Family::Weibull | Family::SmallestExtreme | Family::LargestExtreme => Some(Fitted::ExtremeValue),
                    Family::Logistic | Family::Loglogistic => Some(Fitted::Logistic),
                    Family::Weibull3 => Some(Fitted::Weibull3(parameters[0].1)),
                    _ => None,
                };
                let threshold_test = if family == Family::Exponential2 {
                    (x[0] > 0.0).then(|| {
                        let share = (mean(&self.past) / mean(x)).ln();
                        (-2.0 * count * share, ((count - 1.0) * share).exp())
                    })
                } else if family.has_threshold() && !held {
                    self.threshold_test(fit.log_likelihood, self.life(family.without_threshold()).map(|f| f.log_likelihood))
                } else {
                    None
                };
                Ok(Candidate {
                    parameters,
                    p: law.map(|law| table_p(law, ad, n)),
                    threshold_test,
                    ad,
                    held,
                    shape: Shape::Life { fit: Box::new(fit), from },
                })
            }
        }
    }
}

/// A percentile: the estimate, its standard error (none for a transformation) and its interval.
pub(crate) type Percentile = [Option<f64>; 4];

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// The normal's percentile and interval at z standard deviations from its mean.
fn normal_percentile(m: f64, s: f64, n: f64, u: f64, z: f64) -> [f64; 4] {
    let se = s * (1.0 / n + u * u / (2.0 * n)).sqrt();
    let at = m + s * u;
    [at, se, at - z * se, at + z * se]
}

/// A percentile of the values past `from` put back in x, with its interval: from the logarithm of
/// what is past a threshold that was held, else from ln x (x itself at or below 0).
fn moved(point: statlab_core::life::Point, from: f64, held: bool, z: f64) -> Percentile {
    let (at, se) = (from + point.estimate, point.se);
    let (lower, upper) = if from == 0.0 {
        (point.lower, point.upper)
    } else if held {
        (from + point.lower, from + point.upper)
    } else if at > 0.0 {
        (at * (-z * se / at).exp(), at * (z * se / at).exp())
    } else {
        (at - z * se, at + z * se)
    };
    [finite(at), finite(se), finite(lower), finite(upper)]
}

/// The same past a threshold `lambda` above `from`, whose differences keep their digits however far
/// from 0 the values lie.
fn beyond(point: statlab_core::life::Point, from: f64, lambda: f64, held: bool, z: f64) -> Percentile {
    let (at, past, se) = (from + point.estimate, point.estimate - lambda, point.se);
    let (lower, upper) = if held {
        (point.lower - lambda, point.upper - lambda)
    } else if at > 0.0 {
        (past + at * (-z * se / at).exp_m1(), past + at * (z * se / at).exp_m1())
    } else {
        (past - z * se, past + z * se)
    };
    [finite(past), finite(se), finite(lower), finite(upper)]
}

impl Shape {
    /// ln F(x).
    pub fn ln_cdf(&self, x: f64) -> f64 {
        match self {
            Shape::Life { fit, from } => match fit.standardized(x - from, &[], 0) {
                z if z.is_nan() => f64::NEG_INFINITY,
                z => fit.family.base().ln_cdf(z).value,
            },
            Shape::Gamma { fit, from } => fit.chances(x - from).0.ln(),
            Shape::Normal { mean, sd, log, .. } => match (*log, x > 0.0) {
                (true, false) => f64::NEG_INFINITY,
                (true, true) => log_ndtr((x.ln() - mean) / sd),
                (false, _) => log_ndtr((x - mean) / sd),
            },
            Shape::BoxCox { .. } | Shape::Johnson { .. } => match self.score(x) {
                Ok(z) => log_ndtr(z),
                Err(above) => {
                    if above {
                        0.0
                    } else {
                        f64::NEG_INFINITY
                    }
                }
            },
        }
    }

    /// ln(1 − F(x)).
    pub fn ln_sf(&self, x: f64) -> f64 {
        match self {
            Shape::Life { fit, from } => match fit.standardized(x - from, &[], 0) {
                z if z.is_nan() => 0.0,
                z => fit.family.base().ln_sf(z).value,
            },
            Shape::Gamma { fit, from } => fit.chances(x - from).1.ln(),
            Shape::Normal { mean, sd, log, .. } => match (*log, x > 0.0) {
                (true, false) => 0.0,
                (true, true) => log_ndtr(-(x.ln() - mean) / sd),
                (false, _) => log_ndtr(-(x - mean) / sd),
            },
            Shape::BoxCox { .. } | Shape::Johnson { .. } => match self.score(x) {
                Ok(z) => log_ndtr(-z),
                Err(above) => {
                    if above {
                        f64::NEG_INFINITY
                    } else {
                        0.0
                    }
                }
            },
        }
    }

    /// A transformation's normal score of x, rising with x; `Err(true)` above its range and
    /// `Err(false)` below.
    pub fn score(&self, x: f64) -> Result<f64, bool> {
        match self {
            Shape::BoxCox { lambda, mean, sd, .. } => {
                if x <= 0.0 {
                    return Err(false);
                }
                let sign = if *lambda < 0.0 { -1.0 } else { 1.0 };
                Ok(sign * (power(x, *lambda) - mean) / sd)
            }
            Shape::Johnson { johnson, mean, sd, .. } => Ok((johnson.transform(x)? - mean) / sd),
            _ => Err(false),
        }
    }

    /// The density at x, for a curve over a histogram.
    pub fn density(&self, x: f64) -> f64 {
        let normal = |z: f64| (-0.5 * z * z).exp() / (2.0 * std::f64::consts::PI).sqrt();
        match self {
            Shape::Life { fit, from } => match fit.ln_pdf(x - from, &[], 0) {
                v if v.is_nan() => 0.0,
                v => v.exp(),
            },
            Shape::Gamma { fit, from } => {
                let (past, k) = ((x - from - fit.threshold) / fit.scale, fit.shape);
                if past > 0.0 { ((k - 1.0) * past.ln() - past - lgamma(k)).exp() / fit.scale } else { 0.0 }
            }
            Shape::Normal { mean, sd, log: false, .. } => normal((x - mean) / sd) / sd,
            Shape::Normal { mean, sd, log: true, .. } if x > 0.0 => normal((x.ln() - mean) / sd) / (sd * x),
            Shape::Normal { .. } => 0.0,
            Shape::BoxCox { lambda, sd, .. } => {
                let slope = if *lambda == 0.0 { 1.0 / x } else { lambda.abs() * x.powf(lambda - 1.0) };
                self.score(x).map_or(0.0, |z| normal(z) * slope / sd)
            }
            Shape::Johnson { johnson, sd, .. } => self.score(x).map_or(0.0, |z| normal(z) * johnson.slope(x) / sd),
        }
    }

    /// The value below which a share p of the distribution lies (q = 1 − p), with its interval.
    pub fn percentile(&self, p: f64, q: f64, z: f64) -> Percentile {
        let u = if p <= 0.5 { normal_inv_cdf(p) } else { -normal_inv_cdf(q) };
        match self {
            Shape::Life { fit, from } => moved(fit.percentile(p, q, &[], 0, z), *from, fit.threshold_kind != ThresholdKind::Estimated, z),
            Shape::Gamma { fit, from } => moved(fit.percentile(p, q, z), *from, fit.threshold_kind != ThresholdKind::Estimated, z),
            Shape::Normal { mean, sd, log, n } => {
                let [at, se, lower, upper] = normal_percentile(*mean, *sd, *n, u, z);
                if *log {
                    let x = at.exp();
                    [finite(x), finite(x * se), finite(lower.exp()), finite(upper.exp())]
                } else {
                    [finite(at), finite(se), finite(lower), finite(upper)]
                }
            }
            Shape::BoxCox { lambda, mean, sd, n } => {
                let sign = if *lambda < 0.0 { -1.0 } else { 1.0 };
                let back = |y: f64| {
                    if *lambda == 0.0 {
                        finite(y.exp())
                    } else if y > 0.0 {
                        finite(y.powf(1.0 / lambda))
                    } else {
                        None
                    }
                };
                let [at, _, low, high] = normal_percentile(*mean, *sd, *n, sign * u, z);
                let (lower, upper) = if sign < 0.0 { (high, low) } else { (low, high) };
                [back(at), None, back(lower), back(upper)]
            }
            Shape::Johnson { johnson, mean, sd, n } => {
                let [at, _, lower, upper] = normal_percentile(*mean, *sd, *n, u, z);
                [finite(johnson.inverse(at)), None, finite(johnson.inverse(lower)), finite(johnson.inverse(upper))]
            }
        }
    }

    /// A value on the plot's axis: x, x less the threshold, or the transformed value.
    fn along(&self, x: f64) -> f64 {
        match self {
            Shape::Life { fit, from } => x - from - fit.lambda(),
            Shape::BoxCox { lambda, .. } => power(x, *lambda),
            Shape::Johnson { johnson, .. } => johnson.transform(x).unwrap_or(f64::NAN),
            _ => x,
        }
    }

    /// The distribution's own scale at a share p: where it puts p on the plot's vertical axis.
    fn height(&self, p: f64, q: f64) -> f64 {
        match self {
            Shape::Life { fit, .. } => fit.family.base().quantile(p, q),
            Shape::Gamma { fit, .. } if p < q => gamma_inc_inv(p, fit.shape, false),
            Shape::Gamma { fit, .. } => gamma_inc_inv(q, fit.shape, true),
            _ if p <= 0.5 => normal_inv_cdf(p),
            _ => -normal_inv_cdf(q),
        }
    }

    /// The plot: how its horizontal axis runs, the values drawn, the line with its bounds, and the
    /// percents with their heights.
    pub fn plot(&self, sorted: &[f64], z: f64) -> Value {
        let n = sorted.len();
        let axis = match self {
            Shape::Life { fit, .. } if fit.family.has_threshold() => "past",
            Shape::Life { fit, .. } if fit.family.is_log() => "log",
            Shape::Normal { log: true, .. } => "log",
            Shape::BoxCox { .. } | Shape::Johnson { .. } => "transformed",
            _ => "plain",
        };
        // A transformation that falls as x rises (λ < 0) is drawn on its own axis, rising.
        let falls = matches!(self, Shape::BoxCox { lambda, .. } if *lambda < 0.0);
        let places = drawn(n);
        let share = |i: usize| ((i as f64 + 0.7) / (n as f64 + 0.4), (n as f64 - i as f64 - 0.3) / (n as f64 + 0.4));
        let value = |i: usize| if falls { sorted[n - 1 - i] } else { sorted[i] };
        let xs: Vec<f64> = places.iter().map(|i| self.along(value(*i))).collect();
        let scores: Vec<f64> = places
            .iter()
            .map(|i| {
                let (p, q) = share(*i);
                self.height(p, q)
            })
            .collect();
        // The line, at 41 shares even in normal scores, a little past the data.
        let end = -normal_inv_cdf(share(0).0) + 0.25;
        let (mut heights, mut line, mut lower, mut upper) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for k in 0..=40 {
            let u = end * (k as f64 - 20.0) / 20.0;
            let (p, q) = (ndtr(u), ndtr(-u));
            let at = match self {
                Shape::BoxCox { mean, sd, n, .. } | Shape::Johnson { mean, sd, n, .. } => {
                    let [at, _, low, high] = normal_percentile(*mean, *sd, *n, u, z);
                    [Some(at), None, Some(low), Some(high)]
                }
                _ => {
                    let positive = |v: f64| if axis == "past" || axis == "log" { (v > 0.0).then_some(v) } else { Some(v) };
                    let at = match self {
                        Shape::Life { fit, from } if axis == "past" => {
                            let held = fit.threshold_kind != ThresholdKind::Estimated;
                            beyond(fit.percentile(p, q, &[], 0, z), *from, fit.lambda(), held, z)
                        }
                        _ => self.percentile(p, q, z),
                    };
                    at.map(|v| v.and_then(positive))
                }
            };
            heights.push(self.height(p, q));
            line.push(at[0]);
            lower.push(at[2]);
            upper.push(at[3]);
        }
        let ticks: Vec<[f64; 2]> = [0.1, 1.0, 5.0, 10.0, 25.0, 50.0, 75.0, 90.0, 95.0, 99.0, 99.9]
            .into_iter()
            .map(|percent| [percent, self.height(percent / 100.0, (100.0 - percent) / 100.0)])
            .collect();
        json!({ "axis": axis, "xs": xs, "scores": scores, "heights": heights, "line": line, "lower": lower, "upper": upper, "ticks": ticks })
    }

    /// The curve, for Johnson's transformation.
    pub fn curve(&self) -> Option<Curve> {
        if let Shape::Johnson { johnson, .. } = self { Some(johnson.curve) } else { None }
    }
}

/// z of a confidence level.
pub(crate) fn z_of(confidence: f64) -> f64 {
    Base::Normal.quantile(0.5 + confidence / 2.0, 0.5 - confidence / 2.0)
}

/// A candidate's parameters, statistic and p-values as JSON.
pub(crate) fn summary(id: &str, candidate: &Candidate) -> Map<String, Value> {
    let mut out = Map::new();
    out.insert("id".to_owned(), json!(id));
    out.insert("parameters".to_owned(), json!(candidate.parameters));
    out.insert("ad".to_owned(), json!(candidate.ad));
    out.insert("p".to_owned(), json!(candidate.p.map(p_value)));
    out.insert("held".to_owned(), json!(candidate.held));
    out.insert("test".to_owned(), json!(candidate.threshold_test));
    out.insert("curve".to_owned(), json!(candidate.shape.curve().map(Curve::id)));
    out
}

pub fn distribution_id(input: &DistributionIdInput) -> Result<Value, EngineError> {
    if input.families.is_empty() {
        return Err(err("Choose at least one distribution or transformation."));
    }
    if input.families.iter().any(|id| !IDS.contains(&id.as_str())) {
        return Err(err("Choose the distributions from the list."));
    }
    if !(input.confidence > 0.0 && input.confidence < 1.0) {
        return Err(err("The confidence level is between 0 and 1."));
    }
    if !(input.criterion > 0.0 && input.criterion < 1.0) {
        return Err(err("The p-value a transformation must pass is between 0 and 1."));
    }
    if input.percents.len() > MOST_PERCENTS {
        return Err(err("Give at most 50 percentiles."));
    }
    if input.percents.iter().any(|p| !(*p >= 1e-9 && *p <= 100.0 - 1e-9)) {
        return Err(err("Each percentile lies between 0 and 100."));
    }
    let x = sorted_values(&input.values, 5, MOST_VALUES, err("Identifying a distribution needs at least five values."))?;
    let z = z_of(input.confidence);
    let fitter = Fitter::new(&x, &input.lambda_choice, input.criterion);
    let mut fits = Vec::new();
    // In the order of `IDS`, each once.
    for id in IDS.into_iter().filter(|id| input.families.iter().any(|family| family == id)) {
        match fitter.fit(id) {
            Ok(candidate) => {
                let mut fit = summary(id, &candidate);
                let percentiles: Vec<Percentile> =
                    input.percents.iter().map(|p| candidate.shape.percentile(p / 100.0, (100.0 - p) / 100.0, z)).collect();
                fit.insert("percentiles".to_owned(), json!(percentiles));
                fit.insert("plot".to_owned(), candidate.shape.plot(&x, z));
                fits.push(Value::Object(fit));
            }
            Err(left) => fits.push(json!({ "id": id, "left": left.id() })),
        }
    }
    // The shape of the data, on values near 1.
    let unit = -((x[x.len() - 1] - x[0]).log2().round() as i32);
    let scaled: Vec<f64> = x.iter().map(|v| ldexp(v - x[0], unit)).collect();
    Ok(json!({
        "n": x.len(), "missing": input.values.len() - x.len(),
        "mean": mean(&x), "sd": sd(&x), "median": np_median(&x), "min": x[0], "max": x[x.len() - 1],
        "skewness": skew_unbiased(&scaled), "kurtosis": kurtosis_unbiased(&scaled),
        "confidence": input.confidence, "percents": input.percents, "shares": shares(x.len()), "fits": fits,
    }))
}
