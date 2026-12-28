//! The families of life distributions and the observations a life test gives: exact failure times,
//! units still running (right-censored), units found failed at their first inspection
//! (left-censored) and units that failed between two inspections (interval-censored).

use super::base::Base;

/// A family of life distributions. Each is a standard distribution (`Base`) of z = (y − μ)/σ, with
/// y the time itself, its logarithm, or the logarithm of the time past a threshold λ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// Shape β = 1/σ and scale α = e^μ.
    Weibull,
    Lognormal,
    /// The Weibull with its shape fixed at 1: scale (the mean) θ = e^μ.
    Exponential,
    Loglogistic,
    /// The Weibull of t − λ.
    Weibull3,
    Lognormal3,
    /// The exponential of t − λ.
    Exponential2,
    Loglogistic3,
    SmallestExtreme,
    LargestExtreme,
    Normal,
    Logistic,
}

impl Family {
    /// Every family, those with a threshold after their two-parameter ones.
    pub const ALL: [Family; 12] = [
        Family::Weibull,
        Family::Lognormal,
        Family::Exponential,
        Family::Loglogistic,
        Family::Weibull3,
        Family::Lognormal3,
        Family::Exponential2,
        Family::Loglogistic3,
        Family::SmallestExtreme,
        Family::Normal,
        Family::Logistic,
        Family::LargestExtreme,
    ];

    /// The name settings and results use.
    pub fn id(self) -> &'static str {
        match self {
            Family::Weibull => "weibull",
            Family::Lognormal => "lognormal",
            Family::Exponential => "exponential",
            Family::Loglogistic => "loglogistic",
            Family::Weibull3 => "weibull3",
            Family::Lognormal3 => "lognormal3",
            Family::Exponential2 => "exponential2",
            Family::Loglogistic3 => "loglogistic3",
            Family::SmallestExtreme => "smallest-extreme",
            Family::LargestExtreme => "largest-extreme",
            Family::Normal => "normal",
            Family::Logistic => "logistic",
        }
    }

    pub fn from_id(id: &str) -> Option<Family> {
        Family::ALL.into_iter().find(|f| f.id() == id)
    }

    /// The standard distribution of z.
    pub fn base(self) -> Base {
        match self {
            Family::Weibull | Family::Exponential | Family::Weibull3 | Family::Exponential2 | Family::SmallestExtreme => {
                Base::SmallestExtreme
            }
            Family::LargestExtreme => Base::LargestExtreme,
            Family::Lognormal | Family::Lognormal3 | Family::Normal => Base::Normal,
            Family::Loglogistic | Family::Loglogistic3 | Family::Logistic => Base::Logistic,
        }
    }

    /// Whether y is the logarithm of the time (or of the time past the threshold).
    pub fn is_log(self) -> bool {
        !matches!(self, Family::SmallestExtreme | Family::LargestExtreme | Family::Normal | Family::Logistic)
    }

    pub fn has_threshold(self) -> bool {
        matches!(self, Family::Weibull3 | Family::Lognormal3 | Family::Exponential2 | Family::Loglogistic3)
    }

    /// Whether σ is fixed at 1 (the exponentials).
    pub fn fixed_scale(self) -> Option<f64> {
        matches!(self, Family::Exponential | Family::Exponential2).then_some(1.0)
    }

    /// Whether its parameters are given as a shape β = 1/σ and a scale α = e^μ.
    pub fn is_weibull(self) -> bool {
        matches!(self, Family::Weibull | Family::Weibull3)
    }

    pub fn is_exponential(self) -> bool {
        matches!(self, Family::Exponential | Family::Exponential2)
    }

    /// The family without the threshold.
    pub fn without_threshold(self) -> Family {
        match self {
            Family::Weibull3 => Family::Weibull,
            Family::Lognormal3 => Family::Lognormal,
            Family::Exponential2 => Family::Exponential,
            Family::Loglogistic3 => Family::Loglogistic,
            other => other,
        }
    }

    /// How many parameters it estimates.
    pub fn parameters(self) -> usize {
        1 + usize::from(self.fixed_scale().is_none()) + usize::from(self.has_threshold())
    }
}

/// What one unit's record says about its life.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Observation {
    /// Failed at this time.
    Exact(f64),
    /// Still running at this time.
    Right(f64),
    /// Failed at some time up to this one.
    Left(f64),
    /// Failed after the first time and up to the second.
    Interval(f64, f64),
}

impl Observation {
    /// From a start and an end, as an arbitrarily censored worksheet gives them: no start is
    /// left-censored, no end right-censored, both the same an exact time. None when neither is
    /// given or they are the wrong way round.
    pub fn from_bounds(start: Option<f64>, end: Option<f64>) -> Option<Observation> {
        match (start, end) {
            (Some(a), Some(b)) if a == b => Some(Observation::Exact(a)),
            (Some(a), Some(b)) if a < b => Some(Observation::Interval(a, b)),
            (Some(a), None) => Some(Observation::Right(a)),
            (None, Some(b)) => Some(Observation::Left(b)),
            _ => None,
        }
    }

    /// Whether the unit is known to have failed.
    pub fn failed(self) -> bool {
        !matches!(self, Observation::Right(_))
    }

    /// The times it names.
    pub fn times(self) -> [Option<f64>; 2] {
        match self {
            Observation::Exact(t) | Observation::Right(t) | Observation::Left(t) => [Some(t), None],
            Observation::Interval(a, b) => [Some(a), Some(b)],
        }
    }
}

/// Observations, each with how many units it stands for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Data {
    pub observations: Vec<Observation>,
    pub weights: Vec<f64>,
}

impl Data {
    /// One unit an observation.
    pub fn new(observations: Vec<Observation>) -> Data {
        let weights = vec![1.0; observations.len()];
        Data { observations, weights }
    }

    pub fn iter(&self) -> impl Iterator<Item = (Observation, f64)> + '_ {
        self.observations.iter().copied().zip(self.weights.iter().copied())
    }

    /// The units, and those known to have failed.
    pub fn counts(&self) -> (f64, f64) {
        let total = self.weights.iter().sum();
        let failed = self.iter().filter(|(o, _)| o.failed()).map(|(_, w)| w).sum();
        (total, failed)
    }
}

/// Why a model could not be fitted. `message` says it in English and what to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LifeError {
    /// Every unit is right-censored (or there are none).
    NoFailures,
    /// Every unit is left-censored: nothing says when life ends.
    OnlyLeft,
    /// One moment explains every record, so the scale runs to 0.
    PointMass,
    /// Units found failed were not older than units still running, so the chance of failure does
    /// not rise with time and the scale runs to infinity.
    NoTrend,
    /// A time a family of log times cannot take: 0 or below.
    Nonpositive,
    /// A value, weight or covariate that is not finite, or a weight below 0.
    BadValue,
    /// A covariate (by its place) that is constant or a combination of the others.
    Aliased(usize),
    /// With covariates: the likelihood has no maximum (they separate the records, or the failures
    /// lie exactly on the model).
    NoMaximum,
    /// The best threshold runs off to minus infinity: the family without logarithms fits as well.
    ThresholdRunsOff,
    /// The likelihood rises without end as the threshold nears the first failure, and no other
    /// maximum was found.
    ThresholdUnbounded,
    /// The search did not settle.
    NotConverged,
}

impl LifeError {
    pub fn message(self) -> &'static str {
        match self {
            LifeError::NoFailures => "No unit failed, so the times give no estimate; assume a shape (Weibayes) or test longer.",
            LifeError::OnlyLeft => "Every unit had failed by its first inspection, so nothing says when they failed; inspect earlier.",
            LifeError::PointMass => {
                "Every record agrees with one single failure time, so the spread cannot be estimated; record more different times."
            }
            LifeError::NoTrend => {
                "The units found failed were no older than the units still running, so failure does not grow with time here and no life distribution fits."
            }
            LifeError::Nonpositive => {
                "This distribution takes times above 0; choose the normal, logistic or smallest extreme value distribution."
            }
            LifeError::BadValue => "A time or a frequency is not a usable number.",
            LifeError::Aliased(_) => "A predictor is constant or is a combination of the others; leave it out.",
            LifeError::NoMaximum => {
                "The likelihood has no maximum: the predictors explain the records perfectly. Use fewer predictors or more data."
            }
            LifeError::ThresholdRunsOff => {
                "No threshold fits best: the fit keeps improving as the threshold goes down without end, so use a distribution without one."
            }
            LifeError::ThresholdUnbounded => {
                "No threshold fits best: the fit keeps improving as the threshold nears the first failure, or too few times differ to tell."
            }
            LifeError::NotConverged => "The fit did not settle on an answer.",
        }
    }
}
