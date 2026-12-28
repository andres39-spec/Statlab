//! Stat › Reliability/Survival › Accelerated life testing (P11): lives at one or two accelerating
//! stresses, read back to the stress of use.
//!
//! - Each stress enters the model through its relation: Arrhenius, x = 1/(kT) with T = °C + 273.15
//!   and Boltzmann's constant k = 8.617333262 × 10⁻⁵ eV/K (so its coefficient is the activation
//!   energy in eV); inverse temperature, x = 1/T; the inverse power law, x = ln(stress); or the
//!   stress as it is. The location μ (ln of a Weibull's scale or a lognormal's median) is
//!   β₀ + β₁x₁ + β₂x₂, with β₁₂x₁x₂ if asked, and every condition shares one scale σ (a Weibull's
//!   shape 1/σ).
//! - The fit is by maximum likelihood on any censoring (`statlab-core`'s `life`), with normal
//!   intervals: on ln for shapes, scales, percentiles and acceleration factors, on z for chances.
//! - The acceleration factor from a condition of use to a tested one is e^(μ_use − μ_test).
//! - Three likelihood-ratio tests: the stresses against none; one shape for every condition
//!   against each its own; and a location for each condition against the relation.
//!
//! Held to Meeker and Escobar's Device A, the NIST/SEMATECH e-Handbook's Arrhenius example, Nelson
//! and Hahn's motorettes, the Learn article's capacitors and mpmath at 60 digits
//! (`scripts/references/acceleratedLife.py`).

use serde::{Deserialize, Serialize};
use statlab_core::life::{Data, Family, Fit, LifeError, Model, Observation};

use crate::EngineError;
use crate::life_shared::{
    Chances, Check, ChiSquare, Conditions, Counts, Estimate, Named, Points, Residuals, Tested, chances, counts, family, finite,
    given_scale, level, parameters, percents, points, records, refused, residuals, scale, times,
};

/// Boltzmann's constant in electronvolts a kelvin: exactly 1.380649 × 10⁻²³ J/K over
/// 1.602176634 × 10⁻¹⁹ C since the SI of 2019.
pub const BOLTZMANN: f64 = 1.380649e-23 / 1.602176634e-19;

/// 0 °C in kelvins.
pub const KELVIN: f64 = 273.15;

/// The most different conditions of stress.
pub const MOST_CONDITIONS: usize = 50;

/// The points a line of the relation plot is drawn through.
const GRID: usize = 41;

fn default_level() -> f64 {
    0.95
}

/// One accelerating stress: how it enters the model, each row's value, and its value at each
/// condition of use.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Stress {
    /// "arrhenius", "inverse", "power" or "linear".
    pub relation: String,
    pub values: Vec<f64>,
    #[serde(default)]
    pub design: Vec<f64>,
}

/// An accelerated life test: each row's start and end (no start: left-censored; no end: still
/// running; both the same: an exact time), its number of units, the stresses, the distribution,
/// the shape or scale if given, the level, the percents to give percentiles for and the times to
/// give chances of survival at.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AcceleratedLifeInput {
    pub family: String,
    pub start: Vec<Option<f64>>,
    pub end: Vec<Option<f64>>,
    #[serde(default)]
    pub weights: Option<Vec<f64>>,
    pub stresses: Vec<Stress>,
    #[serde(default)]
    pub interaction: bool,
    #[serde(default)]
    pub given: Option<f64>,
    #[serde(default = "default_level")]
    pub level: f64,
    #[serde(default)]
    pub percents: Vec<f64>,
    #[serde(default)]
    pub times: Vec<f64>,
}

/// What the model says at a condition.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AtCondition {
    /// Each stress there.
    pub stress: Vec<f64>,
    /// μ, for drawing the fitted line.
    pub location: Option<f64>,
    pub parameters: Vec<Named>,
    pub percentiles: Vec<Estimate>,
    pub survival: Vec<Chances>,
}

/// A tested condition: its units, its own fit and its points on a probability plot.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tried {
    #[serde(flatten)]
    pub model: AtCondition,
    pub counts: Counts,
    /// The longest time on test there.
    pub longest: Option<f64>,
    /// The condition fitted on its own (none when it cannot be, with why).
    pub own: Vec<Named>,
    pub own_location: Option<f64>,
    pub own_sigma: Option<f64>,
    pub own_refused: Option<&'static str>,
    pub points: Points,
}

/// How many times longer life lasts at a condition of use than at a tested one.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Factor {
    /// The condition of use and the tested one, by their places.
    pub design: usize,
    pub tested: usize,
    #[serde(flatten)]
    pub value: Estimate,
}

/// One line of the relation plot: a percentile across the stress, with its interval.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Line {
    pub percent: f64,
    pub estimate: Vec<Option<f64>>,
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
}

/// The relation plot against one stress, the other held at `other`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RelationPlot {
    pub stress: usize,
    pub other: Option<f64>,
    pub x: Vec<f64>,
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceleratedLifeOutput {
    pub counts: Counts,
    pub log_likelihood: Option<f64>,
    pub aic: Option<f64>,
    /// β₀, each stress's coefficient, and the interaction's.
    pub coefficients: Vec<Tested>,
    /// The shape of the Weibull family, else the scale; none when the exponential holds it at 1.
    pub spread: Option<Named>,
    pub sigma: f64,
    /// The stresses against none.
    pub stress_test: Option<ChiSquare>,
    pub shapes: Option<Check>,
    pub relation: Option<Check>,
    pub tested: Vec<Tried>,
    pub design: Vec<AtCondition>,
    pub factors: Vec<Factor>,
    pub plots: Vec<RelationPlot>,
    pub residuals: Residuals,
}

/// The shape of a Weibull family, the scale of the others; none for the exponential.
pub(crate) fn spread(fit: &Fit, x: &[f64], z: f64) -> Option<Named> {
    let family = fit.family;
    if family.is_exponential() {
        return None;
    }
    parameters(fit, x, z).into_iter().find(|p| p.name == if family.is_weibull() { "shape" } else { "scale" })
}

/// How a stress enters the model, and back.
#[derive(Clone, Copy, PartialEq)]
enum Relation {
    Arrhenius,
    Inverse,
    Power,
    Linear,
}

impl Relation {
    fn from_id(id: &str) -> Option<Relation> {
        Some(match id {
            "arrhenius" => Relation::Arrhenius,
            "inverse" => Relation::Inverse,
            "power" => Relation::Power,
            "linear" => Relation::Linear,
            _ => return None,
        })
    }

    fn check(self, v: f64) -> Result<(), EngineError> {
        if !v.is_finite() {
            return Err(EngineError::new("Each stress must be a number."));
        }
        match self {
            Relation::Arrhenius | Relation::Inverse if v <= -KELVIN => {
                Err(EngineError::new("Each temperature must be in degrees Celsius, above -273.15."))
            }
            Relation::Power if v <= 0.0 => {
                Err(EngineError::new("The power relation takes the logarithm of the stress, so each stress must be above 0."))
            }
            _ => Ok(()),
        }
    }

    fn x(self, v: f64) -> f64 {
        match self {
            Relation::Arrhenius => 1.0 / (BOLTZMANN * (v + KELVIN)),
            Relation::Inverse => 1.0 / (v + KELVIN),
            Relation::Power => v.ln(),
            Relation::Linear => v,
        }
    }

    fn back(self, x: f64) -> f64 {
        match self {
            Relation::Arrhenius => 1.0 / (BOLTZMANN * x) - KELVIN,
            Relation::Inverse => 1.0 / x - KELVIN,
            Relation::Power => x.exp(),
            Relation::Linear => x,
        }
    }
}

struct Fitted<'a> {
    fit: Fit,
    relations: &'a [Relation],
    interaction: bool,
    z: f64,
    percents: &'a [(f64, f64)],
    times: &'a [f64],
}

impl Fitted<'_> {
    fn row(&self, stress: &[f64]) -> Vec<f64> {
        row(self.relations, self.interaction, stress)
    }

    fn at(&self, stress: Vec<f64>) -> AtCondition {
        let x = self.row(&stress);
        AtCondition {
            location: finite(self.fit.location(&x, self.z).estimate),
            parameters: parameters(&self.fit, &x, self.z),
            percentiles: self.percents.iter().map(|&(p, q)| self.fit.percentile(p, q, &x, 0, self.z).into()).collect(),
            survival: self.times.iter().map(|&t| chances(&self.fit, t, &x, self.z)).collect(),
            stress,
        }
    }

    /// e^(μ_use − μ_test), its interval on ln.
    fn factor(&self, design: &[f64], tested: &[f64], covariance: Option<&Vec<Vec<f64>>>, coefficients: &[f64]) -> Estimate {
        let d: Vec<f64> = self.row(design).iter().zip(self.row(tested)).map(|(a, b)| a - b).collect();
        let ln = statlab_core::fsum(d.iter().zip(&coefficients[1..]).map(|(d, b)| d * b));
        let factor = ln.exp();
        let Some(v) = covariance else { return Estimate { estimate: finite(factor), se: None, lower: None, upper: None } };
        let variance =
            statlab_core::fsum(d.iter().enumerate().flat_map(|(i, a)| d.iter().enumerate().map(move |(j, b)| a * b * v[i + 1][j + 1])));
        let se = variance.max(0.0).sqrt();
        Estimate {
            estimate: finite(factor),
            se: finite(factor * se),
            lower: finite((ln - self.z * se).exp()),
            upper: finite((ln + self.z * se).exp()),
        }
    }
}

fn row(relations: &[Relation], interaction: bool, stress: &[f64]) -> Vec<f64> {
    let mut x: Vec<f64> = relations.iter().zip(stress).map(|(r, &v)| r.x(v)).collect();
    if interaction && x.len() == 2 {
        x.push(x[0] * x[1]);
    }
    x
}

pub fn accelerated_life(input: &AcceleratedLifeInput) -> Result<AcceleratedLifeOutput, EngineError> {
    let family: Family = family(&input.family)?;
    let z = level(input.level)?;
    let percents = percents(&input.percents)?;
    times(family, &input.times)?;
    let sigma = given_scale(family, input.given)?;
    if input.stresses.is_empty() || input.stresses.len() > 2 {
        return Err(EngineError::new("An accelerated life test takes one or two stresses."));
    }
    let relations: Vec<Relation> = input
        .stresses
        .iter()
        .map(|s| {
            Relation::from_id(&s.relation)
                .ok_or_else(|| EngineError::new("Each stress's relation must be arrhenius, inverse, power or linear."))
        })
        .collect::<Result<_, _>>()?;
    let designs = input.stresses[0].design.len();
    if input.stresses.iter().any(|s| s.values.len() != input.start.len() || s.design.len() != designs) || designs > MOST_CONDITIONS {
        return Err(EngineError::new("Each stress needs a value in every row and at every condition of use."));
    }
    for (s, r) in input.stresses.iter().zip(&relations) {
        for &v in s.values.iter().chain(&s.design) {
            r.check(v)?;
        }
    }
    let (data, kept) = records(family, &input.start, &input.end, input.weights.as_deref())?;
    let stress_of = |i: usize| -> Vec<f64> { input.stresses.iter().map(|s| s.values[kept[i]] + 0.0).collect() };
    let n = data.observations.len();

    // The tested conditions, from the lowest stress up.
    let mut conditions: Vec<Vec<f64>> = Vec::new();
    for i in 0..n {
        let s = stress_of(i);
        if let Err(place) = conditions.binary_search_by(|c| compare(c, &s)) {
            conditions.insert(place, s);
            if conditions.len() > MOST_CONDITIONS {
                return Err(EngineError::new(format!(
                    "The stresses take more than {MOST_CONDITIONS} different settings; use regression with life data, which takes each unit's own."
                )));
            }
        }
    }
    let cell: Vec<usize> = (0..n).map(|i| conditions.binary_search_by(|c| compare(c, &stress_of(i))).unwrap_or(0)).collect();
    if data.counts().1 == 0.0 {
        return Err(refused(LifeError::NoFailures));
    }
    if conditions.len() < 2 {
        return Err(EngineError::new(
            "The units were all tested at the same stress; test at two stresses or more to see how life changes with it.",
        ));
    }

    let width = relations.len() + usize::from(input.interaction && relations.len() == 2);
    let rows: Vec<Vec<f64>> = conditions.iter().map(|c| row(&relations, input.interaction, c)).collect();
    let covariates: Vec<Vec<f64>> = (0..width).map(|j| cell.iter().map(|&c| rows[c][j]).collect()).collect();
    let fit = Model { covariates: &covariates, scale: scale(sigma), ..Model::new(family, &data) }.fit().map_err(|e| match e {
        LifeError::Aliased(j) if j == relations.len() => EngineError::new(
            "These conditions cannot tell the stresses' interaction from the stresses themselves; leave the interaction out or test more combinations.",
        ),
        LifeError::Aliased(_) => EngineError::new(
            "The two stresses changed together in every condition, so their effects cannot be told apart; analyze one of them.",
        ),
        e => refused(e),
    })?;
    let none = Model { scale: scale(sigma), ..Model::new(family, &data) }.fit().ok();
    let fitted = Fitted { fit, relations: &relations, interaction: input.interaction, z, percents: &percents, times: &input.times };
    let fit = &fitted.fit;

    let checks = Conditions { family, data: &data, covariates: &covariates, cell: &cell, cells: conditions.len(), sigma };
    let own = checks.own();
    let shapes = checks.shapes(&own);
    let relation = checks.relation();

    let mut parts = vec![Data::default(); conditions.len()];
    for (&c, (o, w)) in cell.iter().zip(data.iter()) {
        parts[c].observations.push(o);
        parts[c].weights.push(w);
    }
    let tested: Vec<Tried> = conditions
        .iter()
        .zip(&parts)
        .zip(&own)
        .map(|((stress, part), own)| {
            let own_fit = own.as_ref().ok();
            Tried {
                model: fitted.at(stress.clone()),
                counts: counts(part),
                longest: part.observations.iter().flat_map(|o: &Observation| o.times()).flatten().reduce(f64::max),
                own: own_fit.map(|fit| parameters(fit, &[], z)).unwrap_or_default(),
                own_location: own_fit.and_then(|fit| finite(fit.location(&[], z).estimate)),
                own_sigma: own_fit.map(|fit| fit.sigma(0)),
                own_refused: own.as_ref().err().map(|e| e.message()),
                points: points(part),
            }
        })
        .collect();
    let design: Vec<AtCondition> = (0..designs).map(|j| fitted.at(input.stresses.iter().map(|s| s.design[j]).collect())).collect();

    let coefficients = fit.coefficients(z);
    let betas: Vec<f64> = coefficients.iter().map(|c| c.estimate).collect();
    let covariance = fit.raw_covariance();
    let mut factors = Vec::new();
    if family.is_log() {
        for (d, at) in design.iter().enumerate() {
            for (t, c) in conditions.iter().enumerate() {
                factors.push(Factor { design: d, tested: t, value: fitted.factor(&at.stress, c, covariance.as_ref(), &betas) });
            }
        }
    }

    // Each stress's relation plot, from the lowest to the highest of the tested and design values.
    let plots = (0..relations.len())
        .map(|k| {
            let other = (relations.len() == 2).then(|| {
                let o = 1 - k;
                input.stresses[o].design.first().copied().unwrap_or(conditions[conditions.len() / 2][o])
            });
            let all: Vec<f64> = conditions.iter().map(|c| c[k]).chain(input.stresses[k].design.iter().copied()).collect();
            let (lo, hi) = (all.iter().copied().fold(f64::INFINITY, f64::min), all.iter().copied().fold(f64::NEG_INFINITY, f64::max));
            let (a, b) = (relations[k].x(lo), relations[k].x(hi));
            let x: Vec<f64> = (0..GRID)
                .map(|i| match i {
                    0 => lo,
                    i if i == GRID - 1 => hi,
                    i => relations[k].back(a + (b - a) * i as f64 / (GRID - 1) as f64),
                })
                .collect();
            let lines = percents
                .iter()
                .zip(&input.percents)
                .map(|(&(p, q), &percent)| {
                    let points: Vec<Estimate> = x
                        .iter()
                        .map(|&v| {
                            let stress = match other {
                                Some(o) if k == 0 => vec![v, o],
                                Some(o) => vec![o, v],
                                None => vec![v],
                            };
                            fit.percentile(p, q, &fitted.row(&stress), 0, z).into()
                        })
                        .collect();
                    Line {
                        percent,
                        estimate: points.iter().map(|p| p.estimate).collect(),
                        lower: points.iter().map(|p| p.lower).collect(),
                        upper: points.iter().map(|p| p.upper).collect(),
                    }
                })
                .collect();
            RelationPlot { stress: k, other, x, lines }
        })
        .collect();

    let free = width + 1 + usize::from(sigma.is_none() && family.fixed_scale().is_none());
    let spread = spread(fit, &rows[0], z);
    let residuals = residuals(fit, &data, |i| rows[cell[i]].clone());
    Ok(AcceleratedLifeOutput {
        counts: counts(&data),
        log_likelihood: finite(fit.log_likelihood),
        aic: finite(2.0 * free as f64 - 2.0 * fit.log_likelihood),
        coefficients: coefficients.into_iter().map(Tested::from).collect(),
        spread,
        sigma: fit.sigma(0),
        stress_test: none.map(|none| ChiSquare::new(2.0 * (fit.log_likelihood - none.log_likelihood), width)),
        shapes,
        relation,
        tested,
        design,
        factors,
        plots,
        residuals,
    })
}

fn compare(a: &[f64], b: &[f64]) -> std::cmp::Ordering {
    a.iter().zip(b).map(|(x, y)| x.total_cmp(y)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
}
