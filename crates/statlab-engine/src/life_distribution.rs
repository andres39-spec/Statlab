//! Stat › Reliability/Survival › Distribution analysis (P11): how long units last, from times on
//! test where some units had not failed (right-censored), had failed before anyone looked
//! (left-censored) or failed between two looks (interval-censored), on `statlab-core`'s `life`.
//!
//! Four analyses of one or several samples:
//!
//! - `fit`: a life distribution by maximum likelihood, or by least squares through the points of
//!   its probability plot: parameters, mean, quartiles, percentiles, survival at given times, the
//!   adjusted Anderson-Darling statistic, Wald's tests that samples share their parameters and
//!   Bonferroni's intervals for how far apart they are. With the shape assumed (Weibayes) a test
//!   without a failure gives the least life it supports.
//! - `compare`: several distributions side by side, by likelihood (AIC), Anderson-Darling and the
//!   correlation of the probability plot.
//! - `survival`: no distribution assumed: Kaplan and Meier, the life table, or Turnbull for looks
//!   now and then, with the log-rank and Wilcoxon tests between samples.
//! - `modes`: a distribution for each way to fail, the others' failures counted as still running,
//!   the unit that lasts until the first of them, and what it would last without each.
//!
//! References: Meeker and Escobar, Statistical Methods for Reliability Data (1998); Lawless,
//! Statistical Models and Methods for Lifetime Data (2nd ed., 2003); the NIST/SEMATECH e-Handbook,
//! chapter 8; Kaplan and Meier (1958); Turnbull (1976).

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::incomplete::gamma_inc;
use statlab_core::life::nonparametric::{self as np, Plotted, Positions, Step};
use statlab_core::life::points::{adjusted_anderson_darling, least_squares};
use statlab_core::life::several::{Compared, System, difference, equal, least_life};
use statlab_core::life::{Base, Data, Family, Fit, LifeError, Model, Observation, Point, Scale, ThresholdKind};

use crate::EngineError;

/// The most records of all samples together, samples, modes and percents or times.
pub const MOST_RECORDS: usize = 50_000;
pub const MOST_SAMPLES: usize = 12;
pub const MOST_MODES: usize = 12;
pub const MOST_ASKED: usize = 100;
/// The points of a drawn curve and of a probability plot's line.
const CURVE: usize = 101;
const LINE: usize = 41;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LifeInput {
    /// "fit", "compare", "survival" or "modes".
    pub analysis: String,
    pub samples: Vec<LifeSample>,
    /// How many ways to fail the samples' `mode` places tell apart.
    #[serde(default)]
    pub modes: usize,
    /// The distribution (fit, modes) or distributions (compare), by `Family::id`.
    #[serde(default)]
    pub families: Vec<String>,
    /// "ml" or "ls".
    #[serde(default = "ml")]
    pub method: String,
    /// The shape assumed for a Weibull, the scale for another family.
    #[serde(default)]
    pub assumed: Option<f64>,
    /// The probability plot's points: "median", "herd-johnson", "modified-km" or "km".
    #[serde(default = "median")]
    pub positions: String,
    /// "kaplan-meier" (Turnbull with looks now and then) or "actuarial".
    #[serde(default = "kaplan_meier")]
    pub estimate: String,
    /// Where the life table's intervals begin, after 0; none for ten or so of a round width.
    #[serde(default)]
    pub cuts: Vec<f64>,
    #[serde(default)]
    pub percents: Vec<f64>,
    #[serde(default)]
    pub times: Vec<f64>,
    #[serde(default = "ninety_five")]
    pub confidence: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LifeSample {
    /// When each unit was last seen running: its failure time when `end` is the same, and none when
    /// it was never seen running.
    pub start: Vec<Option<f64>>,
    /// When it was first seen failed; none while it runs.
    pub end: Vec<Option<f64>>,
    /// How many units each record stands for; 1 each if empty.
    #[serde(default)]
    pub count: Vec<f64>,
    /// What failed, by place; none while it runs.
    #[serde(default)]
    pub mode: Vec<Option<usize>>,
}

fn ml() -> String {
    "ml".to_owned()
}

fn median() -> String {
    "median".to_owned()
}

fn kaplan_meier() -> String {
    "kaplan-meier".to_owned()
}

fn ninety_five() -> f64 {
    0.95
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// Why a sample or a family could not be fitted, as the report names it.
fn code(error: LifeError) -> &'static str {
    match error {
        LifeError::NoFailures => "no-failures",
        LifeError::OnlyLeft => "only-left",
        LifeError::PointMass => "one-time",
        LifeError::NoTrend => "no-trend",
        LifeError::Nonpositive => "nonpositive",
        LifeError::ThresholdRunsOff => "threshold-runs-off",
        LifeError::ThresholdUnbounded => "threshold-unbounded",
        LifeError::BadValue | LifeError::Aliased(_) | LifeError::NoMaximum | LifeError::NotConverged => "not-settled",
    }
}

/// The same as a refusal of the whole analysis.
fn refusal(code: &str) -> EngineError {
    match code {
        "no-failures" => err("No unit failed, so the times alone give no estimate; assume the shape, or let the test run longer."),
        "only-left" => err("Every unit had failed by its first look, so nothing says when they failed; look earlier."),
        "one-time" => err("One single failure time agrees with every record, so the spread cannot be estimated; assume the shape."),
        "no-trend" => err(
            "The units found failed were no older than those still running, so failures do not grow with time and no distribution fits.",
        ),
        "nonpositive" => {
            err("This distribution takes times above 0; choose the normal, logistic, smallest or largest extreme value distribution.")
        }
        "threshold-runs-off" => {
            err("No threshold fits best: the fit keeps improving as it goes down without end; choose the distribution without a threshold.")
        }
        "threshold-unbounded" => err(
            "No threshold fits best: the fit keeps improving as it nears the first failure; choose the distribution without a threshold.",
        ),
        _ => err("The fit did not settle on an answer; check the times."),
    }
}

fn number(x: f64) -> Value {
    if x.is_finite() { json!(x) } else { Value::Null }
}

fn point(p: Point) -> Value {
    json!({ "estimate": number(p.estimate), "se": number(p.se), "lower": number(p.lower), "upper": number(p.upper) })
}

fn numbers(values: impl IntoIterator<Item = f64>) -> Value {
    Value::Array(values.into_iter().map(number).collect())
}

/// The upper tail of the chi-square distribution.
fn chi_square_tail(x: f64, df: usize) -> f64 {
    gamma_inc(df as f64 / 2.0, x / 2.0, true)
}

/// A sample as the core reads it, with the units of each kind.
struct Sample {
    data: Data,
    mode: Vec<Option<usize>>,
    units: f64,
    failed: f64,
    running: f64,
    left: f64,
    between: f64,
}

fn read_sample(sample: &LifeSample) -> Result<Sample, EngineError> {
    let n = sample.start.len();
    if sample.end.len() != n || !(sample.count.is_empty() || sample.count.len() == n) || !(sample.mode.is_empty() || sample.mode.len() == n)
    {
        return Err(err("The start, end, frequency and mode columns must be of one length."));
    }
    let mut out = Sample { data: Data::default(), mode: Vec::new(), units: 0.0, failed: 0.0, running: 0.0, left: 0.0, between: 0.0 };
    for i in 0..n {
        let (start, end) = (sample.start[i], sample.end[i]);
        if [start, end].into_iter().flatten().any(|t| !t.is_finite() || t.abs() > 1e200) {
            return Err(err("Every time must be a number a computer can work with."));
        }
        let w = sample.count.get(i).copied().unwrap_or(1.0);
        if !(w >= 0.0 && w.fract() == 0.0 && w <= 1e9) {
            return Err(err("Frequencies must be whole numbers of 0 or more, up to a billion."));
        }
        if w == 0.0 {
            continue;
        }
        let o = match (start, end) {
            (Some(a), Some(b)) if a > b => return Err(err("A unit cannot be found failed before it was last seen running.")),
            (Some(a), Some(b)) if a == b => Observation::Exact(a),
            (Some(a), Some(b)) => Observation::Interval(a, b),
            (Some(a), None) => Observation::Right(a),
            (None, Some(b)) => Observation::Left(b),
            (None, None) => continue,
        };
        out.units += w;
        *match o {
            Observation::Exact(_) => &mut out.failed,
            Observation::Right(_) => &mut out.running,
            Observation::Left(_) => &mut out.left,
            Observation::Interval(..) => &mut out.between,
        } += w;
        out.data.observations.push(o);
        out.data.weights.push(w);
        out.mode.push(sample.mode.get(i).copied().flatten());
    }
    if out.data.observations.is_empty() {
        return Err(err("A sample has no times."));
    }
    Ok(out)
}

impl Sample {
    /// Whether every record is a failure time or a time still running.
    fn plain(&self) -> bool {
        self.left == 0.0 && self.between == 0.0
    }

    fn counts(&self) -> Value {
        json!({ "units": self.units, "failed": self.failed, "running": self.running, "left": self.left, "between": self.between })
    }

    /// The points of its probability plot.
    fn points(&self, positions: Positions) -> Vec<Plotted> {
        if self.plain() {
            np::positions(&self.data, positions).unwrap_or_default()
        } else {
            np::turnbull(&self.data).map(|t| np::turnbull_points(&t, self.units)).unwrap_or_default()
        }
    }
}

/// The settings every part of the analysis shares.
struct Asked<'a> {
    input: &'a LifeInput,
    z: f64,
    positions: Positions,
    /// The times the curves run over.
    from: f64,
    to: f64,
}

fn normal_score(confidence: f64) -> f64 {
    Base::Normal.quantile(0.5 + confidence / 2.0, 0.5 - confidence / 2.0)
}

/// p and 1 − p of a percent, each to its own digits.
fn shares(percent: f64) -> (f64, f64) {
    (percent / 100.0, (100.0 - percent) / 100.0)
}

impl Asked<'_> {
    fn grid(&self) -> Vec<f64> {
        (0..CURVE).map(|i| self.from + (self.to - self.from) * i as f64 / (CURVE - 1) as f64).collect()
    }

    fn percentiles(&self, at: impl Fn(f64, f64) -> Point) -> Value {
        let row = |percent: &f64| {
            let (p, q) = shares(*percent);
            let mut value = point(at(p, q));
            value["percent"] = json!(percent);
            value
        };
        Value::Array(self.input.percents.iter().map(row).collect())
    }

    fn survivals(&self, at: impl Fn(f64) -> statlab_core::life::Chance) -> Value {
        let row = |time: &f64| {
            let c = at(*time);
            json!({ "time": time, "survival": point(c.survival), "failure": point(c.failure) })
        };
        Value::Array(self.input.times.iter().map(row).collect())
    }

    /// The survival and hazard curves with their limits.
    fn curve(&self, survival: impl Fn(f64) -> Point, hazard: impl Fn(f64) -> Point) -> Value {
        let times = self.grid();
        let s: Vec<Point> = times.iter().map(|t| survival(*t)).collect();
        let h: Vec<Point> = times.iter().map(|t| hazard(*t)).collect();
        json!({
            "time": times,
            "survival": numbers(s.iter().map(|p| p.estimate)),
            "lower": numbers(s.iter().map(|p| p.lower)),
            "upper": numbers(s.iter().map(|p| p.upper)),
            "hazard": numbers(h.iter().map(|p| p.estimate)),
            "hazardLower": numbers(h.iter().map(|p| p.lower)),
            "hazardUpper": numbers(h.iter().map(|p| p.upper)),
        })
    }

    /// The line of a probability plot: the fit's percentiles from 1% to 99%, or the points' reach.
    fn line(&self, fit: &Fit, points: &[Plotted]) -> Value {
        let base = fit.family.base();
        let low = points.iter().map(|p| base.quantile(p.p, p.q)).fold(base.quantile(0.01, 0.99), f64::min);
        let high = points.iter().map(|p| base.quantile(p.p, p.q)).fold(base.quantile(0.99, 0.01), f64::max);
        let scores = (0..LINE).map(|i| low + (high - low) * i as f64 / (LINE - 1) as f64);
        let rows: Vec<(f64, Point)> = scores
            .map(|s| {
                let (p, q) = (base.ln_cdf(s).value.exp(), base.ln_sf(s).value.exp());
                (100.0 * p, fit.percentile(p, q, &[], 0, self.z))
            })
            .collect();
        json!({
            "percent": numbers(rows.iter().map(|r| r.0)),
            "fit": numbers(rows.iter().map(|r| r.1.estimate)),
            "lower": numbers(rows.iter().map(|r| r.1.lower)),
            "upper": numbers(rows.iter().map(|r| r.1.upper)),
        })
    }

    /// All a fit says.
    fn describe(&self, fit: &Fit, points: &[Plotted], correlation: Option<f64>) -> Value {
        let z = self.z;
        let parameters: Vec<Value> = fit
            .parameters(&[], 0, z)
            .into_iter()
            .map(|p| {
                let mut value = point(p.point);
                value["name"] = json!(p.name);
                // Least squares holds no parameter but an assumed one.
                value["fixed"] = json!(p.fixed && (fit.covariance.is_some() || p.name != "threshold" && self.input.assumed.is_some()));
                value
            })
            .collect();
        let maximum = fit.covariance.is_some();
        // Every number chosen from the data counts, a threshold set by the first failure too.
        let free = fit.covariance.as_ref().map_or(0, Vec::len) + usize::from(fit.threshold_kind == ThresholdKind::FirstFailure);
        json!({
            "family": fit.family.id(),
            "threshold": match fit.threshold_kind {
                ThresholdKind::Estimated => "estimated",
                ThresholdKind::FirstFailure => "first-failure",
                ThresholdKind::Given if maximum => "given",
                ThresholdKind::Given => "straightest",
                ThresholdKind::None => "none",
            },
            "parameters": parameters,
            "logLikelihood": number(fit.log_likelihood),
            "aic": if maximum { number(2.0 * free as f64 - 2.0 * fit.log_likelihood) } else { Value::Null },
            "mean": fit.mean(&[], 0, z).map_or(Value::Null, point),
            "deviation": fit.deviation(&[], 0, z).map_or(Value::Null, point),
            "q1": point(fit.percentile(0.25, 0.75, &[], 0, z)),
            "median": point(fit.percentile(0.5, 0.5, &[], 0, z)),
            "q3": point(fit.percentile(0.75, 0.25, &[], 0, z)),
            "iqr": point(fit.quartile_range(&[], 0, z)),
            "b10": point(fit.percentile(0.1, 0.9, &[], 0, z)),
            "percentiles": self.percentiles(|p, q| fit.percentile(p, q, &[], 0, z)),
            "survival": self.survivals(|t| fit.survival(t, &[], 0, z)),
            "andersonDarling": adjusted_anderson_darling(points, fit),
            "correlation": correlation,
            "points": plotted(points),
            "line": self.line(fit, points),
            "curve": self.curve(|t| fit.survival(t, &[], 0, z).survival, |t| fit.hazard(t, &[], 0, z)),
        })
    }

    /// A family fitted to records by the method asked.
    fn fit(&self, family: Family, data: &Data, points: &[Plotted], assumed: Option<f64>) -> Result<(Fit, Option<f64>), LifeError> {
        let sigma = assumed.map(|a| if family.base() == Base::SmallestExtreme && family.is_log() { 1.0 / a } else { a });
        let line = least_squares(family, points, sigma);
        if self.input.method == "ls" {
            return line.map(|(fit, r)| (fit, r.is_finite().then_some(r)));
        }
        let scale = sigma.map_or(Scale::Estimated, Scale::Fixed);
        let fit = Model { scale, ..Model::new(family, data) }.fit()?;
        Ok((fit, line.ok().map(|(_, r)| r).filter(|r| r.is_finite())))
    }
}

/// The points of a probability plot, thinned past what a graph can show.
fn plotted(points: &[Plotted]) -> Value {
    json!({ "time": points.iter().map(|p| p.time).collect::<Vec<_>>(), "percent": points.iter().map(|p| 100.0 * p.p).collect::<Vec<_>>() })
}

/// What a test promises when the shape is assumed: the least life it supports at the confidence
/// asked, a one-sided bound.
fn promise(asked: &Asked, family: Family, sample: &Sample) -> Option<Value> {
    let assumed = match (family.fixed_scale(), asked.input.assumed) {
        (Some(s), _) => s,
        (None, Some(a)) if family.base() == Base::SmallestExtreme && family.is_log() => 1.0 / a,
        (None, Some(a)) => a,
        (None, None) => return None,
    };
    let fit = least_life(family, &sample.data, assumed, asked.input.confidence)?;
    let least = |p: Point| number(p.estimate);
    let percentiles: Vec<Value> = asked
        .input
        .percents
        .iter()
        .map(|percent| {
            let (p, q) = shares(*percent);
            json!({ "percent": percent, "least": least(fit.percentile(p, q, &[], 0, 0.0)) })
        })
        .collect();
    let survival: Vec<Value> =
        asked.input.times.iter().map(|t| json!({ "time": t, "least": least(fit.survival(*t, &[], 0, 0.0).survival) })).collect();
    let times = asked.grid();
    Some(json!({
        "parameters": fit.parameters(&[], 0, 0.0).iter().map(|p| json!({ "name": p.name, "least": number(p.point.estimate), "fixed": p.fixed })).collect::<Vec<_>>(),
        "b10": least(fit.percentile(0.1, 0.9, &[], 0, 0.0)),
        "median": least(fit.percentile(0.5, 0.5, &[], 0, 0.0)),
        "mean": fit.mean(&[], 0, 0.0).map_or(Value::Null, least),
        "percentiles": percentiles,
        "survival": survival,
        "curve": {
            "time": times,
            "survival": numbers(times.iter().map(|t| fit.survival(*t, &[], 0, 0.0).survival.estimate)),
        },
    }))
}

/// Kaplan and Meier's or Turnbull's staircase, to draw beside a fitted curve.
fn staircase(sample: &Sample) -> Value {
    let (mut time, mut survival) = (Vec::new(), Vec::new());
    if let Some(steps) = np::kaplan_meier(&sample.data) {
        for s in steps {
            time.push(s.time);
            survival.push(s.survival);
        }
    } else if let Some(t) = np::turnbull(&sample.data) {
        let mut left = 1.0f64;
        for (i, m) in t.masses.iter().enumerate().filter(|(_, m)| m.end.is_finite()) {
            left = if i + 1 < t.masses.len() { left - m.chance } else { 0.0 };
            time.push(m.end);
            survival.push(left.max(0.0));
        }
    }
    json!({ "time": time, "survival": survival, "running": taken_off(sample) })
}

/// The different times at which units still running were taken off.
fn taken_off(sample: &Sample) -> Vec<f64> {
    let mut running: Vec<f64> =
        sample.data.observations.iter().filter_map(|o| if let Observation::Right(t) = o { Some(*t) } else { None }).collect();
    running.sort_by(f64::total_cmp);
    running.dedup();
    running
}

fn fit_analysis(asked: &Asked, family: Family, samples: &[Sample]) -> Result<Value, EngineError> {
    let mut out = Vec::new();
    let mut fits: Vec<(usize, Fit)> = Vec::new();
    let mut first_error = None;
    for (i, sample) in samples.iter().enumerate() {
        let points = sample.points(asked.positions);
        let mut value = json!({ "counts": sample.counts(), "fit": Value::Null, "refused": Value::Null, "steps": staircase(sample) });
        let promised = promise(asked, family, sample);
        match asked.fit(family, &sample.data, &points, asked.input.assumed) {
            Ok((fit, correlation)) => {
                value["fit"] = asked.describe(&fit, &points, correlation);
                fits.push((i, fit));
            }
            Err(error) => {
                value["refused"] = json!(code(error));
                if promised.is_none() || error != LifeError::NoFailures {
                    first_error = first_error.or(Some(code(error)));
                }
            }
        }
        value["promise"] = promised.unwrap_or(Value::Null);
        out.push(value);
    }
    if out.iter().all(|v| v["fit"].is_null() && v["promise"].is_null())
        && let Some(code) = first_error
    {
        return Err(refusal(code));
    }
    let (tests, comparisons) = between_fits(asked, family, &fits);
    Ok(json!({ "samples": out, "tests": tests, "comparisons": comparisons }))
}

/// Wald's tests that the samples share their parameters, and each pair's ratios (of times, for a
/// family of log times) or differences, with Bonferroni's simultaneous intervals.
fn between_fits(asked: &Asked, family: Family, fits: &[(usize, Fit)]) -> (Value, Value) {
    if fits.len() < 2 || asked.input.method == "ls" {
        return (Value::Null, json!([]));
    }
    let all: Vec<&Fit> = fits.iter().map(|(_, fit)| fit).collect();
    let mut kinds: Vec<(&str, Vec<Compared>)> = vec![("location", vec![Compared::Location])];
    if family.fixed_scale().is_none() && asked.input.assumed.is_none() {
        kinds.insert(0, ("spread", vec![Compared::Spread]));
        kinds.push(("both", vec![Compared::Location, Compared::Spread]));
    }
    if family.has_threshold() {
        kinds.insert(kinds.len().min(2), ("threshold", vec![Compared::Threshold]));
        if let Some(last) = kinds.last_mut()
            && last.0 == "both"
        {
            last.1.push(Compared::Threshold);
        } else {
            kinds.push(("both", vec![Compared::Location, Compared::Threshold]));
        }
    }
    let tests: Vec<Value> = kinds
        .iter()
        .filter_map(|(name, which)| {
            let e = equal(&all, which)?;
            Some(json!({ "test": name, "chiSquare": number(e.chi_square), "df": e.df, "p": number(chi_square_tail(e.chi_square, e.df)) }))
        })
        .collect();
    let pairs = fits.len() * (fits.len() - 1) / 2;
    let share = (1.0 - asked.input.confidence) / (2.0 * pairs as f64);
    let z = -Base::Normal.quantile(share, 1.0 - share);
    let mut comparisons = Vec::new();
    for (k, (i, a)) in fits.iter().enumerate() {
        for (j, b) in &fits[k + 1..] {
            let ratio = |d: f64, se: f64| json!({ "estimate": number(d.exp()), "lower": number((d - z * se).exp()), "upper": number((d + z * se).exp()) });
            let gap = |d: f64, se: f64| json!({ "estimate": number(d), "lower": number(d - z * se), "upper": number(d + z * se) });
            let log = family.is_log();
            let location = difference(a, b, Compared::Location).map(|(d, se)| if log { ratio(d, se) } else { gap(d, se) });
            // A shape is 1/σ, so a Weibull's ratio of shapes turns the other way.
            let turn = if family.is_weibull() { -1.0 } else { 1.0 };
            let spread = (asked.input.assumed.is_none() && family.fixed_scale().is_none())
                .then(|| difference(a, b, Compared::Spread))
                .flatten()
                .map(|(d, se)| ratio(turn * d, se));
            let (ma, mb) = (a.percentile(0.5, 0.5, &[], 0, z), b.percentile(0.5, 0.5, &[], 0, z));
            let median = if log && ma.estimate > 0.0 && mb.estimate > 0.0 {
                ratio((mb.estimate / ma.estimate).ln(), (ma.se / ma.estimate).hypot(mb.se / mb.estimate))
            } else {
                gap(mb.estimate - ma.estimate, ma.se.hypot(mb.se))
            };
            comparisons.push(json!({
                "a": i, "b": j,
                "location": location.unwrap_or(Value::Null),
                "spread": spread.unwrap_or(Value::Null),
                "median": median,
            }));
        }
    }
    (Value::Array(tests), Value::Array(comparisons))
}

fn compare_analysis(asked: &Asked, families: &[Family], samples: &[Sample]) -> Result<Value, EngineError> {
    let mut out = Vec::new();
    let mut fitted = false;
    let mut first_error = None;
    for sample in samples {
        let points = sample.points(asked.positions);
        let mut rows = Vec::new();
        // The best: the lowest AIC, or the highest correlation; a threshold set by the first failure
        // is not at a maximum of the likelihood, so its AIC is not compared.
        let mut best: Option<(usize, f64)> = None;
        for family in families {
            match asked.fit(*family, &sample.data, &points, None) {
                Ok((fit, correlation)) => {
                    let mut value = asked.describe(&fit, &points, correlation);
                    for key in ["curve", "survival", "percentiles", "deviation", "q1", "q3", "iqr"] {
                        value.as_object_mut().expect("an object").remove(key);
                    }
                    value["b1"] = point(fit.percentile(0.01, 0.99, &[], 0, asked.z));
                    let score = if asked.input.method == "ls" {
                        correlation
                    } else if fit.threshold_kind == ThresholdKind::FirstFailure {
                        None
                    } else {
                        value["aic"].as_f64().map(|a| -a)
                    };
                    if let Some(score) = score
                        && best.is_none_or(|(_, b)| score > b)
                    {
                        best = Some((rows.len(), score));
                    }
                    fitted = true;
                    rows.push(value);
                }
                Err(error) => {
                    first_error = first_error.or(Some(code(error)));
                    rows.push(json!({ "family": family.id(), "refused": code(error) }));
                }
            }
        }
        out.push(json!({ "counts": sample.counts(), "fits": rows, "best": best.map(|b| b.0) }));
    }
    match first_error {
        Some(code) if !fitted => Err(refusal(code)),
        _ => Ok(json!({ "samples": out })),
    }
}

/// S ± z·se within 0 and 1, as common quality software gives it.
fn plain(estimate: f64, se: f64, z: f64) -> Point {
    Point { estimate, se, lower: (estimate - z * se).max(0.0), upper: (estimate + z * se).min(1.0) }
}

/// The survival a staircase gives at a time: the last step at or before it. Past the last step it
/// holds until the last unit seen, and says nothing after.
fn step_at(steps: &[Step], last_seen: f64, time: f64, z: f64) -> Value {
    if time > last_seen && steps.last().is_none_or(|s| s.survival > 0.0) {
        return Value::Null;
    }
    let k = steps.partition_point(|s| s.time <= time);
    point(if k == 0 { plain(1.0, 0.0, z) } else { plain(steps[k - 1].survival, steps[k - 1].se, z) })
}

/// Round widths near a tenth of the reach: 1, 2, 2.5 or 5 times a power of ten.
fn round_cuts(last: f64) -> Vec<f64> {
    let raw = last / 10.0;
    let power = 10f64.powi(raw.log10().floor() as i32);
    let width = [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().map(|k| k * power).find(|w| *w >= raw * (1.0 - 1e-9)).unwrap_or(10.0 * power);
    (0..).map(|k| f64::from(k) * width).take_while(|c| *c <= last).collect()
}

fn survival_analysis(asked: &Asked, samples: &[Sample]) -> Result<Value, EngineError> {
    let input = asked.input;
    if samples.iter().any(|s| s.data.observations.iter().any(|o| o.times().into_iter().flatten().any(|t| t < 0.0))) {
        return Err(err("Times on test cannot be below 0."));
    }
    let z = asked.z;
    let mut out = Vec::new();
    for sample in samples {
        let last_seen = sample.data.observations.iter().flat_map(|o| o.times()).flatten().fold(0.0, f64::max);
        let mut value = json!({ "counts": sample.counts() });
        if input.estimate == "actuarial" {
            let cuts = if input.cuts.is_empty() {
                if last_seen > 0.0 { round_cuts(last_seen) } else { vec![0.0] }
            } else {
                std::iter::once(0.0).chain(input.cuts.iter().copied()).collect()
            };
            let rows = np::life_table(&sample.data, &cuts);
            value["table"] = rows
                .iter()
                .map(|r| {
                    json!({
                        "start": r.start, "end": number(r.end), "entered": r.entered, "failed": r.failed, "removed": r.removed,
                        "chance": number(r.chance), "chanceSe": number(r.chance_se),
                        "survival": point(plain(r.survival, r.survival_se, z)),
                        "hazard": number(r.hazard), "hazardSe": number(r.hazard_se),
                        "density": number(r.density), "densitySe": number(r.density_se),
                    })
                })
                .collect();
        } else if let Some(steps) = np::kaplan_meier(&sample.data) {
            value["steps"] = steps
                .iter()
                .map(|s| {
                    let p = plain(s.survival, s.se, z);
                    json!({
                        "time": s.time, "atRisk": s.at_risk, "failed": s.failed,
                        "survival": p.estimate, "se": p.se, "lower": p.lower, "upper": p.upper,
                    })
                })
                .collect();
            value["mean"] = np::mean(&sample.data, &steps).map_or(Value::Null, |m| {
                let mut v = point(Point { estimate: m.mean, se: m.se, lower: m.mean - z * m.se, upper: m.mean + z * m.se });
                v["limited"] = m.limited.map_or(Value::Null, |t| json!(t));
                v
            });
            for (key, p) in [("q1", 0.25), ("median", 0.5), ("q3", 0.75)] {
                value[key] = np::percentile(&steps, p).map_or(Value::Null, |t| json!(t));
            }
            value["percentiles"] = input
                .percents
                .iter()
                .map(|percent| json!({ "percent": percent, "time": np::percentile(&steps, percent / 100.0) }))
                .collect();
            value["survival"] = input.times.iter().map(|t| json!({ "time": t, "survival": step_at(&steps, last_seen, *t, z) })).collect();
            value["running"] = json!(taken_off(sample));
        } else {
            let turnbull = np::turnbull(&sample.data).ok_or_else(|| err("A sample has no times."))?;
            let mut left = 1.0f64;
            let all = turnbull.masses.len();
            value["masses"] = turnbull
                .masses
                .iter()
                .enumerate()
                .map(|(i, m)| {
                    left = if i + 1 < all { left - m.chance } else { 0.0 };
                    json!({
                        "start": number(m.start), "end": number(m.end), "chance": m.chance, "se": m.se,
                        "lower": (m.chance - z * m.se).max(0.0), "upper": (m.chance + z * m.se).min(1.0),
                        "survival": left.max(0.0),
                    })
                })
                .collect();
            value["logLikelihood"] = number(turnbull.log_likelihood);
        }
        out.push(value);
    }
    let mut tests = Vec::new();
    if samples.len() > 1 && samples.iter().all(Sample::plain) {
        let data: Vec<&Data> = samples.iter().map(|s| &s.data).collect();
        for (name, by_risk) in [("log-rank", false), ("wilcoxon", true)] {
            if let Some(c) = np::compare(&data, by_risk).filter(|c| c.df > 0) {
                tests.push(json!({
                    "test": name, "chiSquare": number(c.chi_square), "df": c.df, "p": number(chi_square_tail(c.chi_square, c.df)),
                    "observed": c.observed, "expected": c.expected,
                }));
            }
        }
    }
    Ok(json!({ "samples": out, "tests": tests }))
}

/// Several ways to fail, each with a life of its own.
fn modes_analysis(asked: &Asked, family: Family, samples: &[Sample]) -> Result<Value, EngineError> {
    let count = asked.input.modes;
    if !(1..=MOST_MODES).contains(&count) {
        return Err(EngineError::new(format!("Give from 1 to {MOST_MODES} ways to fail.")));
    }
    if family.has_threshold() {
        return Err(err("Several ways to fail need a distribution without a threshold."));
    }
    let z = asked.z;
    let mut out = Vec::new();
    for sample in samples {
        if !sample.plain() {
            return Err(err("Several ways to fail need each unit's failure time, or how long it has run."));
        }
        for (o, m) in sample.data.observations.iter().zip(&sample.mode) {
            if matches!(o, Observation::Exact(_)) && m.is_none_or(|m| m >= count) {
                return Err(err("Every failed unit needs what failed."));
            }
        }
        let mut modes = Vec::new();
        let mut fits: Vec<(usize, Fit)> = Vec::new();
        let mut refused = Value::Null;
        for mode in 0..count {
            let data = Data {
                observations: sample
                    .data
                    .observations
                    .iter()
                    .zip(&sample.mode)
                    .map(|(o, m)| match *o {
                        Observation::Exact(t) if *m != Some(mode) => Observation::Right(t),
                        o => o,
                    })
                    .collect(),
                weights: sample.data.weights.clone(),
            };
            let failed: f64 = data.iter().filter(|(o, _)| o.failed()).map(|(_, w)| w).sum();
            if failed == 0.0 {
                modes.push(json!({ "mode": mode, "failed": 0.0, "fit": Value::Null }));
                continue;
            }
            let points = np::positions(&data, asked.positions).unwrap_or_default();
            match asked.fit(family, &data, &points, None) {
                Ok((fit, correlation)) => {
                    modes.push(json!({ "mode": mode, "failed": failed, "fit": asked.describe(&fit, &points, correlation) }));
                    fits.push((mode, fit));
                }
                Err(error) => {
                    modes.push(json!({ "mode": mode, "failed": failed, "fit": Value::Null, "refused": code(error) }));
                    if refused.is_null() {
                        refused = json!(code(error));
                    }
                }
            }
        }
        let system = |modes: Vec<&Fit>| -> Value {
            let system = System { modes };
            json!({
                "mean": system.mean(z).map_or(Value::Null, point),
                "median": point(system.percentile(0.5, 0.5, z)),
                "b10": point(system.percentile(0.1, 0.9, z)),
                "percentiles": asked.percentiles(|p, q| system.percentile(p, q, z)),
                "survival": asked.survivals(|t| system.survival(t, z)),
                "curve": asked.curve(|t| system.survival(t, z).survival, |t| system.hazard(t, z)),
            })
        };
        let whole = refused.is_null() && !fits.is_empty();
        let without: Vec<Value> = if whole && fits.len() > 1 {
            fits.iter()
                .map(|(mode, _)| {
                    let mut value = system(fits.iter().filter(|(m, _)| m != mode).map(|(_, f)| f).collect());
                    value["mode"] = json!(mode);
                    value
                })
                .collect()
        } else {
            Vec::new()
        };
        out.push(json!({
            "counts": sample.counts(),
            "modes": modes,
            "refused": if fits.is_empty() && refused.is_null() { json!("no-failures") } else { refused },
            "system": if whole { system(fits.iter().map(|(_, f)| f).collect()) } else { Value::Null },
            "without": without,
            "steps": staircase(sample),
        }));
    }
    if out.iter().all(|v| v["system"].is_null()) {
        return Err(match out[0]["refused"].as_str() {
            Some("no-failures") | None => refusal("no-failures"),
            Some(_) => err(
                "A way to fail has too few different failure times for this distribution; join it to another, or choose the exponential.",
            ),
        });
    }
    Ok(json!({ "samples": out }))
}

pub fn life_distribution(input: &LifeInput) -> Result<Value, EngineError> {
    if !(input.confidence > 0.0 && input.confidence < 1.0) {
        return Err(err("The confidence level must lie between 0 and 100%."));
    }
    if input.samples.is_empty() || input.samples.len() > MOST_SAMPLES {
        return Err(EngineError::new(format!("Give from 1 to {MOST_SAMPLES} samples.")));
    }
    if input.samples.iter().map(|s| s.start.len()).sum::<usize>() > MOST_RECORDS {
        return Err(EngineError::new(format!(
            "Distribution analysis takes at most {MOST_RECORDS} rows; count equal times with a frequency column."
        )));
    }
    if input.percents.len() > MOST_ASKED || input.times.len() > MOST_ASKED || input.cuts.len() > MOST_ASKED {
        return Err(EngineError::new(format!("Ask for at most {MOST_ASKED} percents, times or intervals.")));
    }
    if input.percents.iter().any(|p| !(*p > 0.0 && *p < 100.0)) {
        return Err(err("Each percent must lie between 0 and 100."));
    }
    if input.times.iter().any(|t| !t.is_finite() || t.abs() > 1e200) {
        return Err(err("Every time asked for must be a number."));
    }
    if input.cuts.iter().any(|c| !(*c >= 0.0 && c.is_finite())) {
        return Err(err("The life table's intervals cannot begin below 0."));
    }
    let positions = match input.positions.as_str() {
        "median" => Positions::MedianRank,
        "herd-johnson" => Positions::HerdJohnson,
        "modified-km" => Positions::ModifiedKaplanMeier,
        "km" => Positions::KaplanMeier,
        _ => return Err(err("The points are placed by median ranks, Herd and Johnson, Kaplan and Meier, or its modified form.")),
    };
    if !["ml", "ls"].contains(&input.method.as_str()) {
        return Err(err("The method is maximum likelihood or least squares."));
    }
    if !["kaplan-meier", "actuarial"].contains(&input.estimate.as_str()) {
        return Err(err("The estimate is Kaplan and Meier's or the life table."));
    }
    if input.assumed.is_some_and(|a| !(1e-3..=1e3).contains(&a)) {
        return Err(err("The assumed shape or scale must lie between 0.001 and 1000."));
    }
    let families: Vec<Family> = input
        .families
        .iter()
        .map(|id| Family::from_id(id).ok_or_else(|| err("StatLab has no life distribution of that name.")))
        .collect::<Result<_, _>>()?;
    let samples: Vec<Sample> = input.samples.iter().map(read_sample).collect::<Result<_, _>>()?;
    // One point of the probability plot for each failed unit; those still running only count.
    if samples.iter().map(|s| s.failed).sum::<f64>() > MOST_RECORDS as f64 && input.analysis != "survival" {
        return Err(EngineError::new(format!(
            "A distribution takes at most {MOST_RECORDS} failures; fit it to a random part of the units."
        )));
    }
    let seen = || samples.iter().flat_map(|s| &s.data.observations).flat_map(|o| o.times()).flatten();
    let (low, high) = seen().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), t| (a.min(t), b.max(t)));
    let on_the_line = families.first().is_some_and(|f| !f.is_log()) && input.analysis != "compare" || low < 0.0;
    let room = 0.25 * if on_the_line { (high - low).max(1e-9 * high.abs()) } else { high };
    let asked = Asked {
        input,
        z: normal_score(input.confidence),
        positions,
        from: if on_the_line { low - room } else { 0.0 },
        to: if high > 0.0 || on_the_line { high + room } else { 1.0 },
    };
    let one = || -> Result<Family, EngineError> {
        match families[..] {
            [family] => Ok(family),
            _ => Err(err("Choose one distribution.")),
        }
    };
    let mut value = match input.analysis.as_str() {
        "fit" => {
            let family = one()?;
            if input.assumed.is_some() && (family.has_threshold() || family.fixed_scale().is_some()) {
                return Err(err("An assumed shape or scale needs a distribution that has one and has no threshold."));
            }
            fit_analysis(&asked, family, &samples)?
        }
        "compare" => {
            if families.is_empty() || families.len() > Family::ALL.len() {
                return Err(err("Choose the distributions to compare."));
            }
            compare_analysis(&asked, &families, &samples)?
        }
        "survival" => survival_analysis(&asked, &samples)?,
        "modes" => modes_analysis(&asked, one()?, &samples)?,
        _ => return Err(err("The analysis is a fit, a comparison of distributions, survival without one, or several ways to fail.")),
    };
    value["analysis"] = json!(input.analysis);
    value["confidence"] = json!(input.confidence);
    value["z"] = json!(asked.z);
    Ok(value)
}
