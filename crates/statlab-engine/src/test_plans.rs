//! Test plans (P11): how many units to put on a life test and for how long.
//!
//! - A **demonstration** plan shows that a product meets a requirement: N units run for a time t, and
//!   the test passes with at most m failures. The requirement (a scale, a reliability at a time, a
//!   percentile or a mean life) with a shape assumed known gives q₀, the chance that a unit that only
//!   just meets it fails by t; passing shows the requirement with confidence C when
//!   P(X ≤ m | N, q₀) ≤ 1 − C, X binomial. For given N the time comes from the beta quantile of q; for a given
//!   time N is the smallest that passes, by doubling and halving. A product whose lives are r times the
//!   requirement's passes with the chance at q = F(z(t) − ln r/σ). For the exponential, the total time on test
//!   with failed units replaced or repaired is θ·χ²(C; 2(m + 1))/2 as well.
//! - An **estimation** plan gives the sample size that pins a percentile or a reliability down to a wanted
//!   precision, from the information a unit is expected to give (`statlab_core::life_plan`) and the
//!   normal approximation of maximum likelihood: the bound on ln t for the log families, on t for the
//!   others, on z for a reliability.
//! - An **accelerated** plan shares the units among stress levels to estimate a percentile or a
//!   reliability at the design level, on μ = β₀ + β₁x: the best shares by the convexity of the variance, or
//!   equal or given ones, whole units by the largest remainder, beside the best plan of two levels.
//!
//! Meeker and Escobar, Statistical Methods for Reliability Data (Wiley, 1998), chapters 10 and 20.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::incomplete::{beta_inc, beta_inc_inv, gamma_inc_inv};
use statlab_core::life::{Base, Family};
use statlab_core::life_plan::{Accelerated, Ending, Information, Level, best_pair};
use statlab_core::pymath::lgamma;

use crate::EngineError;

/// The most rows a plan's table takes.
pub const MOST_ROWS: usize = 100;
/// The largest sample size looked for or taken.
pub const MOST_UNITS: f64 = 1e9;
/// The most stress levels of an accelerated plan, and inspections of a test.
pub const MOST_LEVELS: usize = 10;
pub const MOST_INSPECTIONS: usize = 50;
/// The most failures a demonstration allows.
pub const MOST_FAILURES: f64 = 1000.0;
/// Below this chance of failing in the test, nothing can be learned from it.
const LEAST_FAILING: f64 = 1e-10;
/// The chances of passing whose improvement a demonstration's table gives, in percent.
pub const CHANCES: [f64; 4] = [50.0, 80.0, 90.0, 95.0];
/// Boltzmann's constant in eV/K, exact in the SI.
pub const BOLTZMANN: f64 = 8.617333262145179e-5;
const KELVIN: f64 = 273.15;
/// The points of a curve.
const POINTS: usize = 101;

/// A planning value: this percent of the units failed by this time, at a stress in an accelerated plan.
#[derive(Debug, Clone, Deserialize)]
pub struct PlanningPoint {
    pub percent: f64,
    pub time: f64,
    #[serde(default)]
    pub stress: Option<f64>,
}

/// The settings of a test plan of any of the three kinds, as the dialog gives them; a kind takes those it needs.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestPlanInput {
    /// "demonstration", "estimation" or "accelerated".
    pub plan: String,
    pub family: String,
    /// The Weibull's shape, or the scale σ of the other families.
    #[serde(default)]
    pub shape: Option<f64>,
    /// In percent.
    #[serde(default = "ninety_five")]
    pub level: f64,
    /// Sample sizes to work the rest out for.
    #[serde(default)]
    pub sizes: Vec<f64>,

    /// Demonstration: "scale", "reliability", "percentile" or "mean", its value (a time) and, for a
    /// reliability or a percentile, its percent.
    #[serde(default)]
    pub goal: Option<String>,
    #[serde(default)]
    pub value: Option<f64>,
    #[serde(default)]
    pub at: Option<f64>,
    #[serde(default)]
    pub failures: Vec<f64>,
    #[serde(default)]
    pub times: Vec<f64>,

    /// Estimation and accelerated: "percentile" (its percent) or "reliability" (its time).
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub target_at: Option<f64>,
    /// Estimation's planning values: "parameters" (scale and shape), "percentiles" (two points) or
    /// "percentile" (a point and the shape).
    #[serde(default)]
    pub planning: Option<String>,
    #[serde(default)]
    pub scale: Option<f64>,
    /// Whether the shape is taken as known when the life is estimated.
    #[serde(default)]
    pub known: bool,
    #[serde(default)]
    pub points: Vec<PlanningPoint>,
    /// "none", "time", "percent" (failed) or "inspections", and its times (or percent).
    #[serde(default)]
    pub censor: Option<String>,
    #[serde(default)]
    pub stops: Vec<f64>,
    /// Distances from the estimate to the bound.
    #[serde(default)]
    pub precisions: Vec<f64>,
    /// The bound the precision is measured to, "lower" or "upper", and whether the interval has "one" side or "two".
    #[serde(default)]
    pub bound: Option<String>,
    #[serde(default)]
    pub sides: Option<String>,

    /// Accelerated: "arrhenius", "inverse", "log" or "linear", the design level, the test's, and how
    /// the units are shared: "optimal", "equal" or "given".
    #[serde(default)]
    pub relation: Option<String>,
    #[serde(default)]
    pub design: Option<f64>,
    #[serde(default)]
    pub stresses: Vec<f64>,
    /// The activation energy in eV (Arrhenius), else the slope on the transformed stress, when there is one point.
    #[serde(default)]
    pub slope: Option<f64>,
    #[serde(default)]
    pub allocation: Option<String>,
    #[serde(default)]
    pub weights: Vec<f64>,
}

fn ninety_five() -> f64 {
    95.0
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// A number JSON can hold, or none.
fn maybe(v: f64) -> Value {
    if v.is_finite() { json!(v) } else { Value::Null }
}

fn positive(v: Option<f64>) -> bool {
    v.is_some_and(|v| v > 0.0 && v.is_finite())
}

/// A test plan of any kind.
pub fn test_plans(input: &TestPlanInput) -> Result<Value, EngineError> {
    if !(input.level >= 50.0 && input.level < 100.0) {
        return Err(err("The confidence level must be at least 50% and below 100%."));
    }
    let family = Family::from_id(&input.family).filter(|f| !f.has_threshold()).ok_or_else(|| err("There is no such distribution."))?;
    let plan = Plan { input, family, base: family.base(), sigma: 1.0 };
    match input.plan.as_str() {
        "demonstration" => plan.with_sigma()?.demonstration(),
        "estimation" => plan.estimation(),
        "accelerated" => plan.with_sigma()?.accelerated(),
        _ => Err(err("There is no such kind of test plan.")),
    }
}

struct Plan<'a> {
    input: &'a TestPlanInput,
    family: Family,
    base: Base,
    sigma: f64,
}

/// The chance that at most m of n units fail, each with chance q = 1 − r.
fn passing(m: f64, n: f64, q: f64, r: f64) -> f64 {
    if m >= n {
        return 1.0;
    }
    if m == 0.0 {
        // rⁿ, from the smaller of the two.
        let ln_r = if q < 0.5 { (-q).ln_1p() } else { r.ln() };
        return (n * ln_r).exp();
    }
    beta_inc(m + 1.0, n - m, q, r, true)
}

/// The chance q of failing at which at most m of n units fail with this chance, with 1 − q; `above`
/// is 1 − chance.
fn failing(m: f64, n: f64, chance: f64, above: f64) -> (f64, f64) {
    if m == 0.0 {
        let u = if chance > 0.5 { (-above).ln_1p() } else { chance.ln() } / n;
        return (-u.exp_m1(), u.exp());
    }
    // P(X ≤ m) = 1 − I_q(m + 1, n − m).
    if above < chance { beta_inc_inv(above, m + 1.0, n - m, false) } else { beta_inc_inv(chance, m + 1.0, n - m, true) }
}

impl Plan<'_> {
    /// With σ from the shape given.
    fn with_sigma(mut self) -> Result<Self, EngineError> {
        if !self.family.is_exponential() {
            if !positive(self.input.shape) {
                return Err(err("The shape or scale assumed must be above 0."));
            }
            let shape = self.input.shape.unwrap_or(1.0);
            self.sigma = if self.family.is_weibull() { 1.0 / shape } else { shape };
        }
        Ok(self)
    }

    /// y of a time, refused when the family has no such times.
    fn y(&self, t: f64) -> Result<f64, EngineError> {
        if !t.is_finite() {
            return Err(err("Each time must be a number."));
        }
        if !self.family.is_log() {
            return Ok(t);
        }
        if t <= 0.0 {
            return Err(err("Each time must be above 0."));
        }
        Ok(t.ln())
    }

    fn t(&self, y: f64) -> f64 {
        if self.family.is_log() { y.exp() } else { y }
    }

    /// (F, S) at z.
    fn chances(&self, z: f64) -> (f64, f64) {
        (self.base.ln_cdf(z).value.exp(), self.base.ln_sf(z).value.exp())
    }

    fn sizes(&self) -> Result<&[f64], EngineError> {
        let sizes = &self.input.sizes;
        if !sizes.iter().all(|n| *n >= 1.0 && *n <= MOST_UNITS && n.fract() == 0.0) {
            return Err(err("Each sample size must be a whole number from 1 to 1,000,000,000."));
        }
        Ok(sizes)
    }

    // ---- Demonstration. ----

    /// The location of a product that only just meets the requirement.
    fn required(&self) -> Result<f64, EngineError> {
        let value = self.input.value.ok_or_else(|| err("Give the requirement to demonstrate."))?;
        let share = || {
            let at = self.input.at.filter(|p| *p > 0.0 && *p < 100.0);
            at.map(|p| (p / 100.0, (100.0 - p) / 100.0)).ok_or_else(|| err("The requirement's percent must be between 0 and 100."))
        };
        match self.input.goal.as_deref() {
            Some("scale") => self.y(value),
            Some("reliability") => {
                let (r, q) = share()?;
                Ok(self.y(value)? - self.sigma * self.base.quantile(q, r))
            }
            Some("percentile") => {
                let (p, q) = share()?;
                Ok(self.y(value)? - self.sigma * self.base.quantile(p, q))
            }
            Some("mean") => {
                let y = self.y(value)?;
                let s = self.sigma;
                Ok(match self.family {
                    Family::Weibull | Family::Exponential => y - lgamma(1.0 + s),
                    Family::Lognormal => y - s * s / 2.0,
                    Family::Loglogistic if s < 1.0 => y - lgamma(1.0 + s) - lgamma(1.0 - s),
                    Family::Loglogistic => {
                        return Err(err("A loglogistic life has no mean when its scale is 1 or more: give another requirement."));
                    }
                    _ => y - s * self.base.moments().0,
                })
            }
            _ => Err(err("There is no such requirement.")),
        }
    }

    fn demonstration(&self) -> Result<Value, EngineError> {
        let mu = self.required()?;
        let sizes = self.sizes()?;
        let times = &self.input.times;
        if sizes.is_empty() == times.is_empty() {
            return Err(err("Give sample sizes or test times, and leave the other empty."));
        }
        let allowed = &self.input.failures;
        if allowed.is_empty() || !allowed.iter().all(|m| *m >= 0.0 && *m <= MOST_FAILURES && m.fract() == 0.0) {
            return Err(err("The failures allowed must be whole numbers from 0 to 1,000."));
        }
        if allowed.len() * (sizes.len() + times.len()) > MOST_ROWS {
            return Err(err("A plan's table takes at most 100 rows: give fewer values."));
        }
        let level = self.input.level;
        let (miss, sure) = ((100.0 - level) / 100.0, level / 100.0);
        let solve = if times.is_empty() { "time" } else { "size" };
        let mut rows = Vec::new();
        let mut improvements = Vec::new();
        // (m, n, how far the test's end is past the requirement's own location, y − μ₀, or none).
        let mut plans: Vec<Option<(f64, f64, f64)>> = Vec::new();
        for &m in allowed {
            for k in 0..sizes.len() + times.len() {
                let (n, gap) = if solve == "time" {
                    let n = sizes[k];
                    if n <= m {
                        rows.push(json!({ "failures": m, "size": n, "time": null, "reliability": null, "confidence": null }));
                        improvements.push(json!([null, null, null, null]));
                        plans.push(None);
                        continue;
                    }
                    let (q, r) = failing(m, n, miss, sure);
                    (n, self.sigma * self.base.quantile(q, r))
                } else {
                    let gap = self.y(times[k])? - mu;
                    let (q, r) = self.chances(gap / self.sigma);
                    let n = fewest(m, q, r, miss).ok_or_else(|| {
                        err("At that test time a unit that only just meets the requirement almost never fails, so the plan would need more than a billion units: test for longer.")
                    })?;
                    (n, gap)
                };
                let (q, r) = self.chances(gap / self.sigma);
                let time = if solve == "time" { self.t(mu + gap) } else { times[k] };
                rows.push(json!({
                    "failures": m,
                    "size": n,
                    "time": maybe(time),
                    "reliability": maybe(r),
                    "confidence": maybe(100.0 * if m == 0.0 { -((n * self.base.ln_sf(gap / self.sigma).value).exp_m1()) } else { beta_inc(m + 1.0, n - m, q, r, false) }),
                }));
                improvements.push(Value::Array(
                    CHANCES.iter().map(|c| maybe(self.improvement(m, n, gap, c / 100.0, (100.0 - c) / 100.0))).collect(),
                ));
                plans.push(Some((m, n, gap)));
            }
        }
        // The curves run from the requirement itself to where every plan passes 99 times in 100, or ten times the life.
        let far = plans.iter().flatten().map(|&(m, n, gap)| self.improvement(m, n, gap, 0.99, 0.01)).fold(f64::NAN, f64::max);
        let log = self.family.is_log();
        let top = if log { far.min(10.0) } else { far };
        let from = if log { 1.0 } else { 0.0 };
        let curves = if top > from && top.is_finite() {
            let xs: Vec<f64> = (0..POINTS).map(|k| from + (top - from) * k as f64 / (POINTS - 1) as f64).collect();
            let ys: Vec<Value> = plans
                .iter()
                .map(|plan| match plan {
                    None => Value::Null,
                    Some((m, n, gap)) => Value::Array(
                        xs.iter()
                            .map(|&x| {
                                let (q, r) = self.chances((gap - if log { x.ln() } else { x }) / self.sigma);
                                maybe(passing(*m, *n, q, r))
                            })
                            .collect(),
                    ),
                })
                .collect();
            json!({ "xs": xs, "ys": ys })
        } else {
            Value::Null
        };
        let mut out = json!({
            "plan": "demonstration",
            "solve": solve,
            "scale": maybe(self.t(mu)),
            "sigma": self.sigma,
            "rows": rows,
            "passing": improvements,
            "top": maybe(top),
            "curves": curves,
        });
        if self.family.is_exponential() {
            out["total"] = allowed
                .iter()
                .map(|&m| {
                    // Half the chi-square's quantile with 2(m + 1) degrees of freedom.
                    let factor = gamma_inc_inv(miss, m + 1.0, true);
                    json!({ "failures": m, "factor": factor, "total": maybe(factor * self.t(mu)) })
                })
                .collect();
        }
        Ok(out)
    }

    /// How much better than the requirement a product must be to pass with this chance: the ratio of
    /// lives, or for the families on the whole line the difference.
    fn improvement(&self, m: f64, n: f64, gap: f64, chance: f64, above: f64) -> f64 {
        let (q, r) = failing(m, n, chance, above);
        let more = gap - self.sigma * self.base.quantile(q, r);
        if self.family.is_log() { more.exp() } else { more }
    }

    // ---- What estimation and accelerated plans share. ----

    fn failure_target(&self) -> Result<Target, EngineError> {
        let at = self.input.target_at.ok_or_else(|| err("Give the percent or the time to estimate at."))?;
        match self.input.target.as_deref() {
            Some("percentile") => {
                if !(at > 0.0 && at < 100.0) {
                    return Err(err("The percent to estimate must be between 0 and 100."));
                }
                Ok(Target::Percentile(self.base.quantile(at / 100.0, (100.0 - at) / 100.0)))
            }
            Some("reliability") => Ok(Target::Reliability(self.y(at)?)),
            _ => Err(err("There is nothing of that kind to estimate.")),
        }
    }

    fn precisions(&self) -> Result<&[f64], EngineError> {
        let list = &self.input.precisions;
        if !list.iter().all(|d| *d > 0.0 && d.is_finite()) {
            return Err(err("Each precision must be above 0."));
        }
        if list.is_empty() == self.input.sizes.is_empty() {
            return Err(err("Give precisions or sample sizes, and leave the other empty."));
        }
        if list.len() + self.input.sizes.len() > MOST_ROWS {
            return Err(err("A plan's table takes at most 100 rows: give fewer values."));
        }
        Ok(list)
    }

    /// How the test ends at a level, as y (the percent's own z).
    fn stops(&self, levels: usize) -> Result<Stops, EngineError> {
        let stops = &self.input.stops;
        match self.input.censor.as_deref() {
            Some("none") | None => Ok(Stops::Never),
            Some("time") if stops.len() == 1 || (stops.len() == levels && levels > 0) => {
                Ok(Stops::Times(stops.iter().map(|t| self.y(*t)).collect::<Result<_, _>>()?))
            }
            Some("time") if levels > 1 => Err(err("Give one time to stop the test, or one for each stress level.")),
            Some("time") => Err(err("Give the time at which the test stops.")),
            Some("percent") if levels <= 1 => match stops.as_slice() {
                [p] if *p > 0.0 && *p < 100.0 => Ok(Stops::Percent(self.base.quantile(p / 100.0, (100.0 - p) / 100.0))),
                _ => Err(err("The percent failed at which the test stops must be between 0 and 100.")),
            },
            Some("inspections") => {
                if stops.is_empty() || stops.len() > MOST_INSPECTIONS || !stops.windows(2).all(|pair| pair[0] < pair[1]) {
                    return Err(err("The inspection times must be 1 to 50 numbers in rising order."));
                }
                Ok(Stops::Inspections(stops.iter().map(|t| self.y(*t)).collect::<Result<_, _>>()?))
            }
            _ => Err(err("There is no such way to end the test.")),
        }
    }

    fn two_sided(&self) -> bool {
        self.input.sides.as_deref() == Some("two")
    }

    fn lower_bound(&self) -> bool {
        self.input.bound.as_deref() != Some("upper")
    }

    /// The normal quantile of the interval.
    fn quantile(&self) -> f64 {
        let miss = (100.0 - self.input.level) / 100.0;
        let a = if self.two_sided() { miss / 2.0 } else { miss };
        Base::Normal.quantile(1.0 - a, a)
    }

    /// The confidence, in percent, of an interval that reaches this many standard errors.
    fn confidence(&self, reach: f64) -> f64 {
        let miss = Base::Normal.ln_sf(reach).value.exp();
        100.0 * (1.0 - if self.two_sided() { 2.0 * miss } else { miss })
    }

    /// How far the wanted bound is from the estimate, in units of σ (of z for a reliability); none
    /// when no interval reaches it.
    fn reach(&self, estimate: &Estimate, precision: f64) -> Option<f64> {
        let low = self.lower_bound();
        let end = if low { estimate.value - precision } else { estimate.value + precision };
        if estimate.chance {
            if !(end > 0.0 && end < 1.0) {
                return None;
            }
            return Some((self.base.quantile(1.0 - end, end) - estimate.z).abs());
        }
        if self.family.is_log() {
            // ln((t ∓ D)/t).
            let share = precision / estimate.value;
            if low && share >= 1.0 {
                return None;
            }
            return Some((if low { -(-share).ln_1p() } else { share.ln_1p() }) / self.sigma);
        }
        Some(precision / self.sigma)
    }

    /// A row of a plan's table: the interval n units are expected to give, `variance` the one of a unit.
    fn row(&self, estimate: &Estimate, variance: f64, n: f64, precision: Option<f64>) -> Value {
        let half = self.quantile() * (variance / n).sqrt();
        let (lower, upper, below, above) = if estimate.chance {
            let (lower, upper) = (self.chances(estimate.z + half).1, self.chances(estimate.z - half).1);
            (lower, upper, estimate.value - lower, upper - estimate.value)
        } else if self.family.is_log() {
            let s = self.sigma * half;
            let t = estimate.value;
            (t * (-s).exp(), t * s.exp(), -t * (-s).exp_m1(), t * s.exp_m1())
        } else {
            let s = self.sigma * half;
            (estimate.value - s, estimate.value + s, s, s)
        };
        let low = self.lower_bound();
        let confidence = precision.and_then(|d| self.reach(estimate, d)).map(|reach| self.confidence(reach / (variance / n).sqrt()));
        json!({
            "precision": precision,
            "size": n,
            "lower": if self.two_sided() || low { maybe(lower) } else { Value::Null },
            "upper": if self.two_sided() || !low { maybe(upper) } else { Value::Null },
            "distance": maybe(if low { below } else { above }),
            "confidence": confidence,
        })
    }

    /// The row of a precision no interval reaches.
    fn unreachable(precision: f64) -> Value {
        json!({ "precision": precision, "size": null, "lower": null, "upper": null, "distance": null, "confidence": null, "failures": null })
    }

    /// The precision against the number of units, on both sides of the sizes in the table.
    fn curve(&self, estimate: &Estimate, variance: f64, rows: &[Value], least: f64) -> Value {
        let sizes: Vec<f64> = rows.iter().filter_map(|row| row["size"].as_f64()).collect();
        let (Some(low), Some(high)) = (sizes.iter().copied().reduce(f64::min), sizes.iter().copied().reduce(f64::max)) else {
            return Value::Null;
        };
        let (from, to) = ((low / 2.0).max(least).ln(), (high * 2.0).ln());
        let xs: Vec<f64> = (0..POINTS).map(|k| (from + (to - from) * k as f64 / (POINTS - 1) as f64).exp()).collect();
        let ys: Vec<Value> = xs.iter().map(|n| self.row(estimate, variance, *n, None)["distance"].clone()).collect();
        json!({ "xs": xs, "ys": ys })
    }

    fn estimate(&self, target: Target, mu: f64) -> Result<Estimate, EngineError> {
        let estimate = match target {
            Target::Percentile(z) => Estimate { value: self.t(mu + self.sigma * z), z, chance: false },
            Target::Reliability(y) => {
                let z = (y - mu) / self.sigma;
                Estimate { value: self.chances(z).1, z, chance: true }
            }
        };
        if !(estimate.value.is_finite() && estimate.z.is_finite() && (!self.family.is_log() || estimate.value > 0.0)) {
            return Err(err("These planning values put the estimate out of reach."));
        }
        if estimate.chance && !(estimate.value > 0.0 && estimate.value < 1.0) {
            return Err(err("These planning values put the estimate out of reach."));
        }
        Ok(estimate)
    }

    // ---- Estimation. ----

    fn estimation(mut self) -> Result<Value, EngineError> {
        let points = &self.input.points;
        if !points.iter().all(|p| p.percent > 0.0 && p.percent < 100.0) {
            return Err(err("Each planning percent must be between 0 and 100."));
        }
        let z = |base: Base, p: &PlanningPoint| base.quantile(p.percent / 100.0, (100.0 - p.percent) / 100.0);
        let mu = match self.input.planning.as_deref() {
            Some("percentiles") if points.len() == 2 => {
                let (z1, z2) = (z(self.base, &points[0]), z(self.base, &points[1]));
                let (y1, y2) = (self.y(points[0].time)?, self.y(points[1].time)?);
                let sigma = if self.family.is_log() { (points[1].time / points[0].time).ln() } else { y2 - y1 } / (z2 - z1);
                if !(sigma > 0.0 && sigma.is_finite()) {
                    return Err(err("Of the two planning points, the one with more units failed must be the later one."));
                }
                if self.family.is_exponential() {
                    return Err(err("An exponential life has one parameter: plan it from its mean or from one point."));
                }
                self.sigma = sigma;
                y1 - sigma * z1
            }
            Some("percentile") if points.len() == 1 => {
                self = self.with_sigma()?;
                self.y(points[0].time)? - self.sigma * z(self.base, &points[0])
            }
            Some("parameters") => {
                self = self.with_sigma()?;
                self.y(self.input.scale.ok_or_else(|| err("Give the planning values of the life."))?)?
            }
            _ => return Err(err("Give the planning values of the life.")),
        };
        let precisions = self.precisions()?;
        let sizes = self.sizes()?;
        let estimate = self.estimate(self.failure_target()?, mu)?;
        let stops = self.stops(1)?;
        let known = self.input.known || self.family.is_exponential();
        let shifted = stops.at(0, mu, self.sigma);
        let failing = self.failing(&shifted);
        if failing.is_nan() || failing < LEAST_FAILING {
            return Err(err("Almost no unit would fail before the test ends, so it would tell nothing about the life: test for longer."));
        }
        let info = Information::expected(self.base, shifted.as_ending());
        let variance = info.variance(estimate.z, known);
        if !(variance > 0.0 && variance.is_finite()) {
            return Err(err("Almost no unit would fail before the test ends, so it would tell nothing about the life: test for longer."));
        }
        let least = if known { 1.0 } else { 2.0 };
        let u = self.quantile();
        let mut rows = Vec::new();
        for &d in precisions {
            let Some(reach) = self.reach(&estimate, d) else {
                rows.push(Self::unreachable(d));
                continue;
            };
            let n = (variance * (u / reach) * (u / reach)).ceil().max(least);
            if n.is_nan() || n > MOST_UNITS {
                return Err(err("That precision would take more than a billion units: ask for less."));
            }
            rows.push(self.with_failures(self.row(&estimate, variance, n, Some(d)), json!(n * failing)));
        }
        for &n in sizes {
            rows.push(self.with_failures(self.row(&estimate, variance, n, None), json!(n * failing)));
        }
        let curve = self.curve(&estimate, variance, &rows, least);
        Ok(json!({
            "plan": "estimation",
            "solve": if precisions.is_empty() { "precision" } else { "size" },
            "scale": maybe(self.t(mu)),
            "sigma": self.sigma,
            "estimate": estimate.value,
            "failing": failing,
            "variance": if estimate.chance { variance } else { variance * self.sigma * self.sigma },
            "rows": rows,
            "curve": curve,
        }))
    }

    fn with_failures(&self, mut row: Value, failures: Value) -> Value {
        row["failures"] = failures;
        row
    }

    /// The share of the units expected to fail in the test.
    fn failing(&self, ends: &Ends) -> f64 {
        match ends {
            Ends::Never => 1.0,
            Ends::Time(z) => self.chances(*z).0,
            Ends::Inspections(cuts) => cuts.last().map_or(0.0, |z| self.chances(*z).0),
        }
    }

    // ---- Accelerated. ----

    fn x(&self, stress: f64) -> Result<f64, EngineError> {
        let kelvin = || {
            let t = stress + KELVIN;
            if t > 0.0 { Ok(t) } else { Err(err("A temperature must be above absolute zero, −273.15 °C.")) }
        };
        if !stress.is_finite() {
            return Err(err("Each stress must be a number."));
        }
        match self.input.relation.as_deref() {
            Some("arrhenius") => Ok(1.0 / (BOLTZMANN * kelvin()?)),
            Some("inverse") => Ok(1.0 / kelvin()?),
            Some("log") if stress > 0.0 => Ok(stress.ln()),
            Some("log") => Err(err("Each stress must be above 0 to take its logarithm.")),
            Some("linear") => Ok(stress),
            _ => Err(err("There is no such relation between the life and the stress.")),
        }
    }

    fn stress(&self, x: f64) -> f64 {
        match self.input.relation.as_deref() {
            Some("arrhenius") => 1.0 / (BOLTZMANN * x) - KELVIN,
            Some("inverse") => 1.0 / x - KELVIN,
            Some("log") => x.exp(),
            _ => x,
        }
    }

    fn accelerated(&self) -> Result<Value, EngineError> {
        let design = self.x(self.input.design.ok_or_else(|| err("Give the design stress, the one the product works at."))?)?;
        let stresses = &self.input.stresses;
        if !(2..=MOST_LEVELS).contains(&stresses.len()) {
            return Err(err("An accelerated test needs 2 to 10 stress levels."));
        }
        let xs: Vec<f64> = stresses.iter().map(|s| self.x(*s)).collect::<Result<_, _>>()?;
        if (0..xs.len()).any(|i| xs[..i].contains(&xs[i])) {
            return Err(err("The stress levels must all be different."));
        }
        if !(xs.iter().all(|x| *x > design) || xs.iter().all(|x| *x < design)) {
            return Err(err("Every stress level must be on the same side of the design stress."));
        }
        // The planning line, μ = β₀ + β₁x.
        let points = &self.input.points;
        if !points.iter().all(|p| p.percent > 0.0 && p.percent < 100.0) {
            return Err(err("Each planning percent must be between 0 and 100."));
        }
        let place = |p: &PlanningPoint| -> Result<(f64, f64), EngineError> {
            let stress = p.stress.ok_or_else(|| err("Give the stress of each planning point."))?;
            Ok((self.x(stress)?, self.y(p.time)? - self.sigma * self.base.quantile(p.percent / 100.0, (100.0 - p.percent) / 100.0)))
        };
        let (at, slope) = match points.as_slice() {
            [first, second] => {
                let (a, b) = (place(first)?, place(second)?);
                if a.0 == b.0 {
                    return Err(err("The two planning points must be at different stresses."));
                }
                (a, (b.1 - a.1) / (b.0 - a.0))
            }
            [only] => {
                (place(only)?, self.input.slope.filter(|s| s.is_finite()).ok_or_else(|| err("Give the planning values of the life."))?)
            }
            _ => return Err(err("Give the planning values of the life.")),
        };
        let location = |x: f64| at.1 + slope * (x - at.0);
        // Harder stress must shorten the life.
        let step = slope * (xs[0] - design);
        if step.is_nan() || step >= 0.0 {
            return Err(err(
                "With these planning values the life does not get shorter as the stress goes from the design level to the test's: check them.",
            ));
        }
        let mu = location(design);
        let precisions = self.precisions()?;
        let sizes = self.sizes()?;
        let estimate = self.estimate(self.failure_target()?, mu)?;
        let stops = self.stops(xs.len())?;
        let known = self.family.is_exponential();
        let ends: Vec<Ends> = xs.iter().enumerate().map(|(k, x)| stops.at(k, location(*x), self.sigma)).collect();
        let failing: Vec<f64> = ends.iter().map(|e| self.failing(e)).collect();
        if !failing.iter().all(|p| *p >= LEAST_FAILING) {
            return Err(err(
                "At one of the stress levels almost no unit would fail before the test ends: raise the stress or test for longer.",
            ));
        }
        let test = Accelerated {
            levels: xs
                .iter()
                .zip(&ends)
                .map(|(x, e)| Level { distance: x - design, information: Information::expected(self.base, e.as_ending()) })
                .collect(),
            z: estimate.z,
            known,
        };
        let shares = match self.input.allocation.as_deref() {
            Some("equal") => vec![1.0 / xs.len() as f64; xs.len()],
            Some("given") => {
                let weights = &self.input.weights;
                let total: f64 = weights.iter().sum();
                if weights.len() != xs.len()
                    || !weights.iter().all(|w| *w >= 0.0 && w.is_finite())
                    || weights.iter().filter(|w| **w > 0.0).count() < 2
                    || !total.is_finite()
                {
                    return Err(err("Give one share for each stress level, at least two of them above 0."));
                }
                weights.iter().map(|w| w / total).collect()
            }
            _ => test.best_shares().ok_or_else(|| err("The best shares of the units could not be found for these planning values."))?,
        };
        let variance =
            test.variance(&shares).ok_or_else(|| err("The best shares of the units could not be found for these planning values."))?;
        let u = self.quantile();
        let mut rows = Vec::new();
        let mut used = Vec::new();
        // Whole units at each level, and the row they give; none when they leave fewer than two levels.
        let row = |n: f64, precision: Option<f64>| -> Option<(Value, f64)> {
            let units = allocate(&shares, n);
            let v = test.variance(&units.iter().map(|k| k / n).collect::<Vec<f64>>())?;
            let failures: Vec<f64> = units.iter().zip(&failing).map(|(k, p)| k * p).collect();
            let mut row = self.with_failures(self.row(&estimate, v, n, precision), json!(failures));
            row["units"] = json!(units);
            Some((row, v))
        };
        for &d in precisions {
            let Some(reach) = self.reach(&estimate, d) else {
                let mut row = Self::unreachable(d);
                row["units"] = Value::Null;
                rows.push(row);
                continue;
            };
            let mut n = (variance * (u / reach) * (u / reach)).ceil().max(if known { 2.0 } else { 3.0 });
            // Whole units can part a little from the shares, so a few more may be needed.
            let found = loop {
                if n.is_nan() || n > MOST_UNITS {
                    return Err(err("That precision would take more than a billion units: ask for less."));
                }
                match row(n, Some(d)) {
                    Some((row, v)) if u * (v / n).sqrt() <= reach => break row,
                    _ => n += 1.0,
                }
            };
            used.push(n);
            rows.push(found);
        }
        for &n in sizes {
            rows.push(match row(n, None) {
                Some((row, _)) => row,
                None => {
                    json!({ "precision": null, "size": n, "lower": null, "upper": null, "distance": null, "confidence": null, "failures": null, "units": null })
                }
            });
        }
        let levels: Vec<Value> = (0..xs.len())
            .map(|k| {
                let there = location(xs[k]);
                json!({
                    "stress": stresses[k],
                    "scale": maybe(self.t(there)),
                    "share": shares[k],
                    "failing": failing[k],
                    "factor": if self.family.is_log() { maybe((mu - there).exp()) } else { Value::Null },
                })
            })
            .collect();
        // The best plan of two levels, with the hardest of the levels given (its own stopping time at both).
        let hardest = (0..xs.len()).max_by(|&a, &b| (xs[a] - design).abs().total_cmp(&(xs[b] - design).abs())).unwrap_or(0);
        let reach = xs[hardest] - design;
        let from = stops.at(if matches!(&stops, Stops::Times(t) if t.len() > 1) { hardest } else { 0 }, mu, self.sigma);
        let unit = if estimate.chance { 1.0 } else { self.sigma * self.sigma };
        let best = best_pair(self.base, from.as_ending(), estimate.z, known, slope * reach / self.sigma).map(|pair| {
            let x = design + reach * pair.place;
            let there = stops.at(if matches!(&stops, Stops::Times(t) if t.len() > 1) { hardest } else { 0 }, location(x), self.sigma);
            json!({ "stress": self.stress(x), "share": pair.share, "variance": pair.variance * unit, "failing": self.failing(&there) })
        });
        let curve = self.curve(&estimate, variance, &rows, 2.0);
        Ok(json!({
            "plan": "accelerated",
            "solve": if precisions.is_empty() { "precision" } else { "size" },
            "scale": maybe(self.t(mu)),
            "sigma": self.sigma,
            "intercept": maybe(at.1 - slope * at.0),
            "slope": slope,
            "estimate": estimate.value,
            "variance": variance * unit,
            "levels": levels,
            "best": best,
            "rows": rows,
            "curve": curve,
        }))
    }
}

/// The fewest units with P(X ≤ m) ≤ miss at a chance q of failing: doubling, then halving the gap.
fn fewest(m: f64, q: f64, r: f64, miss: f64) -> Option<f64> {
    let passes = |n: f64| passing(m, n, q, r) <= miss;
    let (mut lo, mut hi) = (m, m + 1.0);
    while !passes(hi) {
        lo = hi;
        hi *= 2.0;
        if hi > 2.0 * MOST_UNITS {
            return None;
        }
    }
    while hi - lo > 1.0 {
        let mid = ((lo + hi) / 2.0).floor();
        if passes(mid) { hi = mid } else { lo = mid }
    }
    (hi <= MOST_UNITS).then_some(hi)
}

/// n whole units in these shares, by the largest remainder (the first of equal ones, to 9 decimals).
fn allocate(shares: &[f64], n: f64) -> Vec<f64> {
    let parts: Vec<f64> = shares.iter().map(|w| w * n).collect();
    let mut whole: Vec<f64> = parts.iter().map(|p| (p + 1e-9).floor()).collect();
    let mut left = n - whole.iter().sum::<f64>();
    let rest = |k: usize| ((parts[k] - whole[k]) * 1e9).round();
    let mut order: Vec<usize> = (0..shares.len()).filter(|&k| shares[k] > 0.0).collect();
    order.sort_by(|&a, &b| rest(b).total_cmp(&rest(a)).then(a.cmp(&b)));
    for k in order {
        if left >= 1.0 {
            whole[k] += 1.0;
            left -= 1.0;
        }
    }
    whole
}

/// What is estimated: a percentile's z, or the reliability at a y.
#[derive(Clone, Copy)]
enum Target {
    Percentile(f64),
    Reliability(f64),
}

/// The estimate the planning values give, its z, and whether it is a chance.
struct Estimate {
    value: f64,
    z: f64,
    chance: bool,
}

/// How the test ends, as y: never, at one time or one for each level, at a z (the percent
/// failed), or at inspections.
enum Stops {
    Never,
    Times(Vec<f64>),
    Percent(f64),
    Inspections(Vec<f64>),
}

/// The same at a location, as z.
enum Ends {
    Never,
    Time(f64),
    Inspections(Vec<f64>),
}

impl Stops {
    fn at(&self, level: usize, mu: f64, sigma: f64) -> Ends {
        match self {
            Stops::Never => Ends::Never,
            Stops::Times(ys) => Ends::Time((ys[if ys.len() > 1 { level } else { 0 }] - mu) / sigma),
            Stops::Percent(z) => Ends::Time(*z),
            Stops::Inspections(ys) => Ends::Inspections(ys.iter().map(|y| (y - mu) / sigma).collect()),
        }
    }
}

impl Ends {
    fn as_ending(&self) -> Ending<'_> {
        match self {
            Ends::Never => Ending::Failure,
            Ends::Time(z) => Ending::Time(*z),
            Ends::Inspections(cuts) => Ending::Inspections(cuts),
        }
    }
}
