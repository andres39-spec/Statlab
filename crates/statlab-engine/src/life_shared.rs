//! What the regressions of life data share (P11): the records with their censoring as the engine
//! takes them, an estimate with its interval, the residuals placed on probability plots, and the
//! likelihood-ratio checks of a model of lives against one that asks less: that the location
//! follows the predictors, and that every condition shares one shape.

use serde::Serialize;
use statlab_core::life::nonparametric::{Plotted, Positions, positions, turnbull, turnbull_points};
use statlab_core::life::{Base, Data, Family, Fit, LifeError, Model, Observation, Point, Scale};

use crate::EngineError;
use crate::basic_tests::chi2_ge;

/// The most different conditions the likelihood-ratio checks give a location each.
pub(crate) const MOST_CHECKED: usize = 60;

/// The fewest failures a condition, on average, for those checks.
const FEWEST_CHECKED: f64 = 5.0;

pub(crate) fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// An estimate with its standard error and interval.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Estimate {
    pub estimate: Option<f64>,
    pub se: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

impl From<Point> for Estimate {
    fn from(p: Point) -> Self {
        Estimate { estimate: finite(p.estimate), se: finite(p.se), lower: finite(p.lower), upper: finite(p.upper) }
    }
}

/// A coefficient with its Z test.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Tested {
    #[serde(flatten)]
    pub value: Estimate,
    pub z: Option<f64>,
    pub p: Option<f64>,
}

/// P(|Z| ≥ |z|).
pub(crate) fn two_sided(z: f64) -> f64 {
    2.0 * statlab_core::scipy::ndtr(-z.abs())
}

impl From<Point> for Tested {
    fn from(p: Point) -> Self {
        let z = p.estimate / p.se;
        Tested { value: p.into(), z: finite(z), p: finite(two_sided(z)) }
    }
}

/// A parameter of the distribution under its usual name ("shape", "scale", "location", "mean" or
/// "sd"), and whether it was held at a value given.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Named {
    pub name: &'static str,
    #[serde(flatten)]
    pub value: Estimate,
    pub fixed: bool,
}

pub(crate) fn parameters(fit: &Fit, x: &[f64], z: f64) -> Vec<Named> {
    fit.parameters(x, 0, z).into_iter().map(|p| Named { name: p.name, value: p.point.into(), fixed: p.fixed }).collect()
}

/// The chance of lasting past a time and of failing by it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Chances {
    pub survival: Estimate,
    pub failure: Estimate,
}

pub(crate) fn chances(fit: &Fit, t: f64, x: &[f64], z: f64) -> Chances {
    let c = fit.survival(t, x, 0, z);
    Chances { survival: c.survival.into(), failure: c.failure.into() }
}

/// A χ² statistic with its degrees of freedom and p-value.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ChiSquare {
    pub chi: Option<f64>,
    pub df: usize,
    pub p: Option<f64>,
}

impl ChiSquare {
    pub(crate) fn new(chi: f64, df: usize) -> ChiSquare {
        let chi = if chi.is_finite() { chi.max(0.0) } else { f64::NAN };
        ChiSquare { chi: finite(chi), df, p: if df == 0 { None } else { finite(chi2_ge(chi, df as f64)) } }
    }
}

/// The records: how many units failed at a known time, were still running, had failed by their
/// first inspection, or failed between two.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Counts {
    pub units: f64,
    pub failures: f64,
    pub exact: f64,
    pub right: f64,
    pub left: f64,
    pub interval: f64,
}

pub(crate) fn counts(data: &Data) -> Counts {
    let mut c = Counts { units: 0.0, failures: 0.0, exact: 0.0, right: 0.0, left: 0.0, interval: 0.0 };
    for (o, w) in data.iter() {
        c.units += w;
        match o {
            Observation::Exact(_) => c.exact += w,
            Observation::Right(_) => c.right += w,
            Observation::Left(_) => c.left += w,
            Observation::Interval(..) => c.interval += w,
        }
    }
    c.failures = c.units - c.right;
    c
}

pub(crate) fn family(id: &str) -> Result<Family, EngineError> {
    Family::from_id(id).filter(|f| !f.has_threshold()).ok_or_else(|| {
        EngineError::new(
            "The distribution must be the Weibull, exponential, lognormal, loglogistic, normal, logistic or smallest or largest extreme value.",
        )
    })
}

/// The records of the rows that have one, from each row's start, end and number of units. A row of
/// no units is left out; the places kept come back with the records.
pub(crate) fn records(
    family: Family,
    start: &[Option<f64>],
    end: &[Option<f64>],
    weights: Option<&[f64]>,
) -> Result<(Data, Vec<usize>), EngineError> {
    if start.len() != end.len() || weights.is_some_and(|w| w.len() != start.len()) {
        return Err(EngineError::new("Each row needs a start, an end and a frequency."));
    }
    let mut data = Data::default();
    let mut kept = Vec::new();
    for (i, (&a, &b)) in start.iter().zip(end).enumerate() {
        let w = weights.map_or(1.0, |w| w[i]);
        if !(w.is_finite() && (0.0..=1e15).contains(&w)) {
            return Err(EngineError::new("Each frequency must be a number from 0 to 1e15."));
        }
        if a.is_some_and(|v| !v.is_finite()) || b.is_some_and(|v| !v.is_finite()) {
            return Err(refused(LifeError::BadValue));
        }
        if w == 0.0 {
            continue;
        }
        // A unit first inspected at time 0 or below had not failed yet for a family of times above 0.
        let a = a.filter(|&v| !(family.is_log() && v <= 0.0 && b.is_some_and(|end| end > 0.0)));
        let o = Observation::from_bounds(a, b).ok_or_else(|| EngineError::new("Each interval must start before it ends."))?;
        data.observations.push(o);
        data.weights.push(w);
        kept.push(i);
    }
    Ok((data, kept))
}

/// The core's refusal in the engine's words.
pub(crate) fn refused(error: LifeError) -> EngineError {
    EngineError::new(match error {
        LifeError::NoFailures => "No unit failed, so the times give no estimate; test longer, or under a harder stress.",
        LifeError::OnlyLeft => "Every unit had failed by its first look, so nothing says when they failed; look earlier.",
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
            "The predictors explain the records perfectly, or every unit of some group was still running, so no estimate fits best; use fewer predictors or more data."
        }
        // Neither command fits a threshold.
        LifeError::ThresholdRunsOff | LifeError::ThresholdUnbounded | LifeError::NotConverged => {
            "The fit did not settle on an answer; look for a time typed wrong, or a predictor nearly the same as others."
        }
    })
}

pub(crate) fn scale(sigma: Option<f64>) -> Scale<'static> {
    sigma.map_or(Scale::Estimated, Scale::Fixed)
}

/// σ from the shape or scale the reader gave: a Weibull's shape is 1/σ.
pub(crate) fn given_scale(family: Family, given: Option<f64>) -> Result<Option<f64>, EngineError> {
    match given {
        None => Ok(None),
        Some(_) if family.fixed_scale().is_some() => Ok(None),
        Some(v) if v.is_finite() && (1e-6..=1e300).contains(&v) => Ok(Some(if family.is_weibull() { 1.0 / v } else { v })),
        Some(_) => Err(EngineError::new("The shape or scale given must be above 0.")),
    }
}

/// The points of a probability plot: each time with the chance of failing by it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Points {
    pub times: Vec<f64>,
    pub p: Vec<f64>,
}

/// The median ranks of the failures (Johnson's when units were removed), or Turnbull's estimate
/// when some record is known only between inspections.
pub(crate) fn plotted(data: &Data) -> Points {
    let points: Vec<Plotted> = match positions(data, Positions::MedianRank) {
        Some(points) => points,
        None => turnbull(data).map(|t| turnbull_points(&t, data.counts().0)).unwrap_or_default(),
    };
    let points = points.into_iter().filter(|q| q.time.is_finite() && q.p > 0.0 && q.p < 1.0);
    let (times, p) = points.map(|q| (q.time, q.p)).unzip();
    Points { times, p }
}

/// Units past this many are plotted in proportion: a frequency of a billion has no billion points.
const MOST_POINTS: f64 = 5000.0;

/// `plotted`, with frequencies that would give more than 5,000 points for a row of them taken as
/// Turnbull's estimate gives them, one point a time. A point whose chance does not rise from the one
/// before is left out: where the likelihood is as high with no unit there, Turnbull's steps can end
/// with a trace of one or with none.
pub(crate) fn points(data: &Data) -> Points {
    let all = every_point(data);
    let mut kept = Points { times: Vec::new(), p: Vec::new() };
    for (time, p) in all.times.into_iter().zip(all.p) {
        if p > kept.p.last().map_or(0.0, |last| *last) + 1e-9 {
            kept.times.push(time);
            kept.p.push(p);
        }
    }
    kept
}

fn every_point(data: &Data) -> Points {
    if data.counts().1 > MOST_POINTS.max(data.observations.len() as f64) {
        let estimate = turnbull(data).map(|t| turnbull_points(&t, data.counts().0)).unwrap_or_default();
        let (times, p) = estimate.into_iter().filter(|q| q.time.is_finite() && q.p > 0.0 && q.p < 1.0).map(|q| (q.time, q.p)).unzip();
        return Points { times, p };
    }
    plotted(data)
}

/// The residuals of a fit on their probability plots: the standardized ones z = (y − μ)/σ, and the
/// Cox-Snell ones −ln S(z), which follow the exponential distribution of mean 1. Both keep the
/// rows' censoring, so both have the same chances.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Residuals {
    pub standardized: Vec<f64>,
    pub cox_snell: Vec<f64>,
    pub p: Vec<f64>,
}

/// z of each record in place of its time.
pub(crate) fn standardized(fit: &Fit, data: &Data, row: impl Fn(usize) -> Vec<f64>) -> Data {
    let mut out = Data::default();
    for (i, (o, w)) in data.iter().enumerate() {
        let x = row(i);
        let z = |t: f64| fit.standardized(t, &x, 0);
        let o = match o {
            Observation::Exact(t) => Observation::Exact(z(t)),
            Observation::Right(t) => Observation::Right(z(t)),
            Observation::Left(t) => Observation::Left(z(t)),
            Observation::Interval(a, b) => match (z(a), z(b)) {
                (a, b) if a < b => Observation::Interval(a, b),
                (a, _) => Observation::Exact(a),
            },
        };
        // A unit removed at time 0 says nothing.
        if o.times().into_iter().flatten().all(f64::is_finite) {
            out.observations.push(o);
            out.weights.push(w);
        }
    }
    out
}

pub(crate) fn residuals(fit: &Fit, data: &Data, row: impl Fn(usize) -> Vec<f64>) -> Residuals {
    let z = standardized(fit, data, row);
    let points = points(&z);
    let base = fit.family.base();
    let cox_snell = points.times.iter().map(|&z| -base.ln_sf(z).value).collect();
    Residuals { standardized: points.times, cox_snell, p: points.p }
}

/// How the location is free to differ between conditions, for the likelihood-ratio checks.
pub(crate) struct Conditions<'a> {
    pub family: Family,
    pub data: &'a Data,
    pub covariates: &'a [Vec<f64>],
    /// Each record's condition, and how many there are.
    pub cell: &'a [usize],
    pub cells: usize,
    pub sigma: Option<f64>,
}

/// A likelihood-ratio check with the conditions it could use.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Check {
    #[serde(flatten)]
    pub test: ChiSquare,
    pub conditions: Vec<usize>,
}

impl Conditions<'_> {
    /// The records of some conditions, with their covariates and conditions numbered anew.
    fn of(&self, kept: &[usize]) -> (Data, Vec<Vec<f64>>, Vec<usize>) {
        let place: Vec<Option<usize>> = (0..self.cells).map(|c| kept.iter().position(|&k| k == c)).collect();
        let rows: Vec<usize> = (0..self.cell.len()).filter(|&i| place[self.cell[i]].is_some()).collect();
        let data = Data {
            observations: rows.iter().map(|&i| self.data.observations[i]).collect(),
            weights: rows.iter().map(|&i| self.data.weights[i]).collect(),
        };
        let covariates = self.covariates.iter().map(|c| rows.iter().map(|&i| c[i]).collect()).collect();
        (data, covariates, rows.iter().filter_map(|&i| place[self.cell[i]]).collect())
    }

    /// ln L with a location for each condition and one scale.
    fn free(&self, data: &Data, cell: &[usize], cells: usize) -> Option<f64> {
        let dummies: Vec<Vec<f64>> = (1..cells).map(|c| cell.iter().map(|&k| if k == c { 1.0 } else { 0.0 }).collect()).collect();
        let model = Model { covariates: &dummies, scale: scale(self.sigma), ..Model::new(self.family, data) };
        model.fit().ok().map(|fit| fit.log_likelihood)
    }

    /// Whether the locations follow the predictors: twice the log-likelihood a location for each
    /// condition gains over the model, on the conditions with a failure (one without lets its own
    /// location run off). None when no degree of freedom is left, when the conditions have fewer
    /// than five failures each on average, or when the free model has no maximum.
    ///
    /// Both checks cry wolf on few failures, since a location or a scale of its own follows two or
    /// three units closely: simulated lives with equal shapes fail the check of shapes at 5% in 23%
    /// of tests with two failures at each of two conditions, 14% with three, 9% with five and 7%
    /// with ten, and more with more conditions. So neither is given below five.
    pub(crate) fn relation(&self) -> Option<Check> {
        let failed = self.failed();
        let kept: Vec<usize> = (0..self.cells).filter(|&c| failed[c] > 0.0).collect();
        let failures: f64 = failed.iter().sum();
        if kept.len() < 2 || kept.len() > MOST_CHECKED || failures < FEWEST_CHECKED * kept.len() as f64 {
            return None;
        }
        let (data, mut covariates, cell) = self.of(&kept);
        // A predictor that no longer varies over these conditions is left out.
        let fit = loop {
            let model = Model { covariates: &covariates, scale: scale(self.sigma), ..Model::new(self.family, &data) };
            match model.fit() {
                Ok(fit) => break fit,
                Err(LifeError::Aliased(j)) if j < covariates.len() => {
                    covariates.remove(j);
                }
                Err(_) => return None,
            }
        };
        let df = kept.len().checked_sub(covariates.len() + 1).filter(|&df| df > 0)?;
        let free = self.free(&data, &cell, kept.len())?;
        Some(Check { test: ChiSquare::new(2.0 * (free - fit.log_likelihood), df), conditions: kept })
    }

    /// The failures at each condition.
    fn failed(&self) -> Vec<f64> {
        let mut failed = vec![0.0; self.cells];
        for (&c, (o, w)) in self.cell.iter().zip(self.data.iter()) {
            failed[c] += if o.failed() { w } else { 0.0 };
        }
        failed
    }

    /// Each condition fitted on its own (none where it cannot be).
    pub(crate) fn own(&self) -> Vec<Result<Fit, LifeError>> {
        let mut parts = vec![Data::default(); self.cells];
        for (&c, (o, w)) in self.cell.iter().zip(self.data.iter()) {
            parts[c].observations.push(o);
            parts[c].weights.push(w);
        }
        parts.iter().map(|data| Model { scale: scale(self.sigma), ..Model::new(self.family, data) }.fit()).collect()
    }

    /// Whether the conditions share one scale (shape): twice the log-likelihood a scale for each
    /// gains, a location for each either way, on the conditions that can be fitted on their own.
    /// None when they have fewer than five failures each on (harmonic) average, the mean that sets
    /// how far the statistic runs above its chi-square.
    pub(crate) fn shapes(&self, own: &[Result<Fit, LifeError>]) -> Option<Check> {
        if self.sigma.is_some() || self.family.fixed_scale().is_some() || self.cells > MOST_CHECKED {
            return None;
        }
        let kept: Vec<usize> = (0..self.cells).filter(|&c| own[c].is_ok()).collect();
        let failed = self.failed();
        let inverses = statlab_core::fsum(kept.iter().map(|&c| 1.0 / failed[c]));
        if kept.len() < 2 || FEWEST_CHECKED * inverses > kept.len() as f64 * (1.0 + 1e-9) {
            return None;
        }
        let (data, _, cell) = self.of(&kept);
        let common = self.free(&data, &cell, kept.len())?;
        let apart = statlab_core::fsum(kept.iter().filter_map(|&c| own[c].as_ref().ok()).map(|fit| fit.log_likelihood));
        Some(Check { test: ChiSquare::new(2.0 * (apart - common), kept.len() - 1), conditions: kept })
    }
}

/// The percents asked for, each between 0 and 100, as chances with their complements.
pub(crate) fn percents(values: &[f64]) -> Result<Vec<(f64, f64)>, EngineError> {
    if values.len() > 100 {
        return Err(EngineError::new("Ask for at most 100 percents and 100 times."));
    }
    values
        .iter()
        .map(|&v| {
            if v > 0.0 && v < 100.0 {
                Ok((v / 100.0, (100.0 - v) / 100.0))
            } else {
                Err(EngineError::new("Each percent must be between 0 and 100."))
            }
        })
        .collect()
}

/// The times asked for.
pub(crate) fn times(family: Family, values: &[f64]) -> Result<(), EngineError> {
    if values.len() > 100 {
        return Err(EngineError::new("Ask for at most 100 percents and 100 times."));
    }
    if values.iter().any(|v| !v.is_finite() || family.is_log() && *v <= 0.0) {
        return Err(EngineError::new("Each time must be a number, above 0 for a distribution of times above 0."));
    }
    Ok(())
}

pub(crate) fn level(level: f64) -> Result<f64, EngineError> {
    if !(level > 0.0 && level < 1.0) {
        return Err(EngineError::new("The confidence level must be between 0% and 100%."));
    }
    Ok(Base::Normal.quantile(0.5 + level / 2.0, 0.5 - level / 2.0))
}
