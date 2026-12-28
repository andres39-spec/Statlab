//! Warranty analysis (P11): what shipments and the returns so far say about how a product's life
//! ends in the field, and how many returns are still to come.
//!
//! - The data are a triangle, a batch shipped a row with its returns by age (a period in service
//!   each column) or by calendar period, or life data as intervals of age with frequencies. A
//!   batch shipped k periods before the last one counted has the age k; its returns at the age a
//!   failed in (a − 1, a], and what is left of it is still running at its age.
//! - A life distribution is fitted by maximum likelihood (`statlab_core::life`), or its parameters
//!   are given. With a warranty of L, no unit counts past L: one returned later counts as still
//!   running when its warranty ended.
//! - The returns expected so far are the sum over the units of the chance of having come back by
//!   the age reached. By D periods from now, the units running at the age t give n(1 − R(t + D)/R(t))
//!   and those shipped in the j-th period to come d(1 − R(D + 1 − j)), R the chance of lasting;
//!   under a warranty no unit goes past L.
//! - Limits: the exact ones of a Poisson count, ½χ²(α/2; 2s) and ½χ²(1 − α/2; 2(s + 1)), as if the
//!   fit were exact, and, with v the variance of s from the fit (the delta method on μ and ln σ)
//!   and c = 1 + v/s, c times the same limits at s/c, a Poisson count's spread widened by what the
//!   fit does not know.
//!
//! Lawless, Statistical Models and Methods for Lifetime Data (2nd ed., Wiley, 2003), chapter 4;
//! Meeker and Escobar, Statistical Methods for Reliability Data (Wiley, 1998), chapters 7 and 12.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::incomplete::gamma_inc_inv;
use statlab_core::life::{Base, Data, Family, Fit, LifeError, Model, Observation};
use statlab_core::pymath::normal_inv_cdf;
use statlab_core::sum::fsum;

use crate::EngineError;

/// The most batches, and columns of returns.
pub const MOST_BATCHES: usize = 240;
/// The most rows of life data.
pub const MOST_ROWS: usize = 100_000;
/// The most periods to come.
pub const MOST_PERIODS: usize = 240;
/// The most ages to give the share returned at.
pub const MOST_AGES: usize = 50;
/// The most units, all told, so that every count is exact.
const MOST_UNITS: f64 = 1e15;
/// The points of the curve.
const POINTS: usize = 101;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WarrantyInput {
    /// "triangle" or "intervals".
    pub layout: String,
    /// A triangle's columns: "age" (the first one the first period in service) or "calendar" (the
    /// first one the period the first batch shipped in).
    #[serde(default)]
    pub cells: Option<String>,
    #[serde(default)]
    pub shipments: Vec<Option<f64>>,
    /// A row a batch.
    #[serde(default)]
    pub returns: Vec<Vec<Option<f64>>>,
    /// Life data: failed after the start and by the end; no end for a unit still running at the start.
    #[serde(default)]
    pub starts: Vec<Option<f64>>,
    #[serde(default)]
    pub ends: Vec<Option<f64>>,
    #[serde(default)]
    pub frequencies: Option<Vec<Option<f64>>>,
    /// "weibull", "exponential", "lognormal" or "loglogistic".
    pub family: String,
    /// Take the parameters given rather than fit them.
    #[serde(default)]
    pub given: bool,
    /// The Weibull's shape, or the lognormal's or loglogistic's σ.
    #[serde(default)]
    pub shape: Option<f64>,
    /// The Weibull's scale, the exponential's mean or the others' median.
    #[serde(default)]
    pub scale: Option<f64>,
    /// The warranty's length, in periods.
    #[serde(default)]
    pub warranty: Option<f64>,
    /// Ages to give the share returned at.
    #[serde(default)]
    pub ages: Vec<f64>,
    /// Periods to forecast.
    pub periods: usize,
    /// Units to be shipped in each period to come; one number repeats.
    #[serde(default)]
    pub production: Vec<f64>,
    /// What a return costs.
    #[serde(default)]
    pub cost: Option<f64>,
    /// In percent.
    #[serde(default = "ninety_five")]
    pub level: f64,
}

fn ninety_five() -> f64 {
    95.0
}

fn err(message: impl Into<String>) -> EngineError {
    EngineError::new(message)
}

fn maybe(v: f64) -> Value {
    if v.is_finite() { json!(v) } else { Value::Null }
}

fn count(v: f64) -> bool {
    (0.0..=MOST_UNITS).contains(&v) && v.fract() == 0.0
}

/// Units that came back, all alike.
#[derive(Clone, Copy)]
struct Returned {
    /// None for one before the first look.
    start: Option<f64>,
    end: f64,
    units: f64,
    /// The age its batch has reached, or the end of its interval when the batch is not known.
    reached: f64,
}

#[derive(Default)]
struct Field {
    returned: Vec<Returned>,
    running: Vec<(f64, f64)>,
    /// Returns in each period so far (a triangle's).
    history: Vec<f64>,
}

/// Pairs alike added up, in order.
fn gathered<const N: usize>(mut rows: Vec<([f64; N], f64)>) -> Vec<([f64; N], f64)> {
    let order =
        |a: &[f64; N], b: &[f64; N]| a.iter().zip(b).map(|(x, y)| x.total_cmp(y)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal);
    rows.sort_by(|a, b| order(&a.0, &b.0));
    let mut out: Vec<([f64; N], f64)> = Vec::new();
    for (key, n) in rows {
        match out.last_mut() {
            Some((last, total)) if *last == key => *total += n,
            _ => out.push((key, n)),
        }
    }
    out.retain(|(_, n)| *n > 0.0);
    out
}

impl WarrantyInput {
    fn triangle(&self) -> Result<Field, EngineError> {
        let calendar = match self.cells.as_deref() {
            Some("calendar") => true,
            Some("age") | None => false,
            _ => return Err(err("The returns are by age or by calendar period.")),
        };
        // Rows left empty after the last batch.
        let blank = |i: usize| {
            self.shipments.get(i).is_none_or(Option::is_none) && self.returns.get(i).is_none_or(|row| row.iter().all(Option::is_none))
        };
        let mut rows = self.shipments.len().max(self.returns.len());
        while rows > 0 && blank(rows - 1) {
            rows -= 1;
        }
        let columns = self.returns.iter().map(Vec::len).max().unwrap_or(0);
        if rows == 0 || columns == 0 {
            return Err(err("Give the units shipped and at least one column of returns."));
        }
        if rows > MOST_BATCHES || columns > MOST_BATCHES {
            return Err(err("A triangle takes at most 240 batches and 240 columns of returns."));
        }
        if rows > columns {
            return Err(err(
                "There are more batches than columns of returns: give one column for each period up to today, the first batch's first.",
            ));
        }
        let mut field = Field { history: vec![0.0; columns], ..Field::default() };
        for i in 0..rows {
            let at = i + 1;
            let shipped = self.shipments.get(i).copied().flatten().ok_or_else(|| err(format!("Row {at} has no units shipped.")))?;
            if !count(shipped) {
                return Err(err(format!("In row {at}, the units shipped must be a whole number of 0 or more.")));
            }
            let age = columns - i;
            let mut left = shipped;
            for (j, cell) in self.returns.get(i).into_iter().flatten().enumerate() {
                let Some(back) = *cell else { continue };
                if !count(back) {
                    return Err(err(format!("In row {at}, the returns must be whole numbers of 0 or more.")));
                }
                if back == 0.0 {
                    continue;
                }
                let a = if calendar {
                    if j < i {
                        return Err(err(format!(
                            "In row {at}, units came back before they shipped: check whether the columns are ages or calendar periods."
                        )));
                    }
                    j - i + 1
                } else {
                    j + 1
                };
                if a > age {
                    return Err(err(format!(
                        "In row {at}, units came back at an age their batch has not reached: check whether the columns are ages or calendar periods."
                    )));
                }
                left -= back;
                if left < 0.0 {
                    return Err(err(format!("In row {at}, more units came back than were shipped.")));
                }
                field.history[i + a - 1] += back;
                let start = if a == 1 { None } else { Some((a - 1) as f64) };
                field.returned.push(Returned { start, end: a as f64, units: back, reached: age as f64 });
            }
            field.running.push((age as f64, left));
        }
        Ok(field)
    }

    fn intervals(&self) -> Result<Field, EngineError> {
        let rows = self.starts.len();
        if rows != self.ends.len() || self.frequencies.as_ref().is_some_and(|f| f.len() != rows) {
            return Err(err("The columns must have the same number of rows."));
        }
        if rows > MOST_ROWS {
            return Err(err("Warranty analysis takes at most 100,000 rows."));
        }
        let mut field = Field::default();
        for (i, (start, end)) in self.starts.iter().zip(&self.ends).enumerate() {
            let at = i + 1;
            let units = match &self.frequencies {
                None => 1.0,
                Some(f) => match f[i] {
                    Some(n) if count(n) => n,
                    Some(_) => return Err(err(format!("In row {at}, the frequency must be a whole number of 0 or more."))),
                    None => continue,
                },
            };
            if units == 0.0 || (start.is_none() && end.is_none()) {
                continue;
            }
            if [start, end].into_iter().flatten().any(|t| !(t.is_finite() && *t >= 0.0)) {
                return Err(err(format!("In row {at}, an age must be 0 or more.")));
            }
            let start = start.filter(|a| *a > 0.0 || end.is_none());
            match (start, *end) {
                (Some(t), None) => field.running.push((t, units)),
                (_, Some(0.0)) => {
                    return Err(err(format!("In row {at}, a unit failed at the age 0: give the end of its first period instead.")));
                }
                (Some(a), Some(b)) if a > b => return Err(err(format!("In row {at}, the end comes before the start."))),
                (start, Some(end)) => field.returned.push(Returned { start, end, units, reached: end }),
                (None, None) => {}
            }
        }
        Ok(field)
    }
}

/// The distribution, fitted or given, as chances of coming back and their slopes in μ and ln σ.
struct Life {
    base: Base,
    fit: Fit,
    phi: f64,
    covariance: Vec<Vec<f64>>,
}

impl Life {
    /// The chance that a unit running at the age t comes back in the next d periods (a new one for
    /// t = 0), with its slopes in μ and ln σ.
    fn back(&self, t: f64, d: f64) -> (f64, [f64; 2]) {
        if t <= 0.0 {
            let z = self.fit.standardized(d, &[], 0);
            let ln_f = self.base.ln_cdf(z);
            let f = ln_f.value.exp();
            return (f, [-self.phi * ln_f.d1 * f, -z * ln_f.d1 * f]);
        }
        let z = self.fit.standardized(t, &[], 0);
        let rel = d / t;
        let width = if rel < 0.5 { rel.ln_1p() } else { (t + d).ln() - t.ln() } * self.phi;
        if self.base == Base::SmallestExtreme {
            // 1 − e^(−D) with D the rise of the cumulative hazard e^z, and no difference of two of
            // them, which would lose digits where nearly every unit is back.
            let ez = z.exp();
            let drop = ez * width.exp_m1();
            let left = (-drop).exp();
            let by_width = if left > 0.0 { left * ez * width.exp() } else { 0.0 };
            let by_z = if left > 0.0 { left * drop } else { 0.0 };
            return (-(-drop).exp_m1(), [-self.phi * by_z, -z * by_z - width * by_width]);
        }
        let sf = self.base.ln_sf(z);
        let part = self.base.interval(z, width);
        let q = (part.value - sf.value).exp().min(1.0);
        let da = part.da - sf.d1;
        (q, [-self.phi * da * q, (-z * da - width * part.dd) * q])
    }

    /// gᵀCg.
    fn variance(&self, g: &[f64; 2]) -> f64 {
        let c = &self.covariance;
        fsum(c.iter().enumerate().flat_map(|(i, row)| row.iter().enumerate().map(move |(j, v)| g[i] * v * g[j]))).max(0.0)
    }
}

/// The limits of a count expected to be s with its spread widened c times (1 for a Poisson count).
fn limits(s: f64, c: f64, alpha: f64) -> [f64; 2] {
    let lower = if s > 0.0 { c * gamma_inc_inv(alpha / 2.0, s / c, false) } else { 0.0 };
    [lower, c * gamma_inc_inv(alpha / 2.0, s / c + 1.0, true)]
}

fn refusal(error: LifeError) -> EngineError {
    err(match error {
        LifeError::NoFailures => "No unit has come back yet, so there is nothing to fit: give the distribution's parameters instead.",
        LifeError::PointMass => {
            "Every return agrees with one single age, so no spread can be fitted: wait for returns at other ages, or give the parameters."
        }
        LifeError::NoTrend => {
            "The units that came back are no older than those still in use, so no life distribution fits them: check the ages, or give the parameters."
        }
        _ => "The distribution could not be fitted to these returns: try another one, or give its parameters.",
    })
}

/// The warranty analysis.
pub fn warranty(input: &WarrantyInput) -> Result<Value, EngineError> {
    if !(input.level >= 50.0 && input.level < 100.0) {
        return Err(err("The confidence level must be at least 50% and below 100%."));
    }
    let family = match input.family.as_str() {
        "weibull" => Family::Weibull,
        "exponential" => Family::Exponential,
        "lognormal" => Family::Lognormal,
        "loglogistic" => Family::Loglogistic,
        _ => return Err(err("There is no such distribution.")),
    };
    let usable = |v: f64| v > 0.0 && v.is_finite();
    if input.warranty.is_some_and(|l| !usable(l)) || !input.ages.iter().all(|a| usable(*a)) {
        return Err(err("The warranty's length and the ages must be above 0."));
    }
    if input.ages.len() > MOST_AGES {
        return Err(err("Give at most 50 ages."));
    }
    if input.periods > MOST_PERIODS || input.production.len() > MOST_PERIODS {
        return Err(err("The forecast takes at most 240 periods."));
    }
    if !input.production.iter().all(|d| *d >= 0.0 && *d <= MOST_UNITS) {
        return Err(err("The units to be shipped must be 0 or more."));
    }
    if input.cost.is_some_and(|c| !(c >= 0.0 && c.is_finite())) {
        return Err(err("The cost of a return must be 0 or more."));
    }
    let Field { returned, running, history } = match input.layout.as_str() {
        "triangle" => input.triangle()?,
        "intervals" => input.intervals()?,
        _ => return Err(err("There is no such layout.")),
    };

    // No unit counts past its warranty.
    let cap = input.warranty.unwrap_or(f64::INFINITY);
    let (mut kept, mut late, mut on) = (Vec::new(), 0.0, Vec::new());
    for r in returned {
        let exact = r.start == Some(r.end);
        if r.start.is_some_and(|a| a > cap || (a >= cap && !exact)) {
            late += r.units;
            on.push(([cap], r.units));
        } else {
            let reached = if input.layout == "triangle" { r.reached.min(cap) } else { r.end.min(cap.max(r.start.unwrap_or(0.0))) };
            kept.push(Returned { reached, ..r });
        }
    }
    on.extend(running.into_iter().map(|(t, n)| ([t.min(cap)], n)));
    let on: Vec<(f64, f64)> = gathered(on).into_iter().map(|([t], n)| (t, n)).collect();
    // By start (0 for none) and end.
    let back = gathered(kept.iter().map(|r| ([r.start.unwrap_or(0.0), r.end], r.units)).collect());
    let total = |values: &mut dyn Iterator<Item = f64>| -> f64 { fsum(values) };
    let came_back = total(&mut back.iter().map(|(_, n)| *n));
    let still = total(&mut on.iter().map(|(_, n)| *n));
    let units = came_back + still;
    if units == 0.0 {
        return Err(err("There are no units to analyze."));
    }
    if units > MOST_UNITS {
        return Err(err("There are too many units to count exactly."));
    }

    // The distribution.
    let fit = if input.given {
        let scale = input.scale.filter(|v| usable(*v)).ok_or_else(|| err("The scale given must be above 0."))?;
        let sigma = if family.is_exponential() {
            1.0
        } else {
            let shape = input.shape.filter(|v| usable(*v)).ok_or_else(|| err("The shape or scale given must be above 0."))?;
            if family.is_weibull() { 1.0 / shape } else { shape }
        };
        Fit::given(family, scale.ln(), sigma, 0.0)
    } else {
        let mut data = Data::default();
        for ([a, b], n) in &back {
            data.observations.push(if *a == 0.0 {
                Observation::Left(*b)
            } else if a == b {
                Observation::Exact(*a)
            } else {
                Observation::Interval(*a, *b)
            });
            data.weights.push(*n);
        }
        for (t, n) in on.iter().filter(|(t, _)| *t > 0.0) {
            data.observations.push(Observation::Right(*t));
            data.weights.push(*n);
        }
        Model::new(family, &data).fit().map_err(refusal)?
    };
    let alpha = (100.0 - input.level) / 100.0;
    let z = -normal_inv_cdf(alpha / 2.0);
    let life = Life {
        base: family.base(),
        phi: 1.0 / fit.sigma(0),
        covariance: if input.given { vec![] } else { fit.raw_covariance().ok_or_else(|| refusal(LifeError::NotConverged))? },
        fit,
    };

    // The returns by age.
    let whole = back.iter().all(|([a, b], _)| a < b) && back.windows(2).all(|w| w[0].0[1] <= w[1].0[0]);
    let mut lasted = 1.0;
    let ages: Vec<Value> = back
        .iter()
        .filter(|([a, b], _)| a < b)
        .map(|([a, b], n)| {
            let at_risk = total(&mut on.iter().filter(|(t, _)| t >= b).map(|(_, n)| *n))
                + total(&mut back.iter().filter(|([c, _], _)| c >= a).map(|(_, n)| *n));
            lasted *= (at_risk - n) / at_risk;
            json!({
                "from": a, "to": b, "atRisk": at_risk, "returns": n, "rate": n / at_risk, "fitted": maybe(life.back(*a, b - a).0),
                "cumulative": if whole { json!(1.0 - lasted) } else { Value::Null },
            })
        })
        .collect();

    // So far.
    let expected = fsum(
        kept.iter()
            .map(|r| r.units * life.back(0.0, r.reached).0)
            .chain(on.iter().map(|(t, n)| n * if *t > 0.0 { life.back(0.0, *t).0 } else { 0.0 })),
    );
    let share = |age: f64| -> [f64; 3] {
        let p = life.fit.survival(age, &[], 0, z).failure;
        if input.given { [p.estimate; 3] } else { [p.estimate, p.lower, p.upper] }
    };
    let within: Vec<Value> = input
        .warranty
        .iter()
        .chain(&input.ages)
        .map(|age| {
            let [p, lower, upper] = share(*age);
            json!({ "age": age, "share": p, "lower": lower, "upper": upper, "units": units * p })
        })
        .collect();

    // To come.
    let shipping = |j: usize| -> f64 {
        if input.production.len() == 1 { input.production[0] } else { input.production.get(j).copied().unwrap_or(0.0) }
    };
    let mut before = 0.0;
    let mut forecast = Vec::with_capacity(input.periods);
    for d in 1..=input.periods {
        let ahead = d as f64;
        let mut terms: Vec<(f64, f64, [f64; 2])> = Vec::with_capacity(on.len() + d);
        for (t, n) in on.iter().filter(|(t, _)| *t < cap) {
            let (q, g) = life.back(*t, ahead.min(cap - t));
            terms.push((*n, q, g));
        }
        for j in 0..d {
            let n = shipping(j);
            if n > 0.0 {
                let (q, g) = life.back(0.0, ((d - j) as f64).min(cap));
                terms.push((n, q, g));
            }
        }
        let s = fsum(terms.iter().map(|(n, q, _)| n * q));
        let g = [fsum(terms.iter().map(|(n, _, g)| n * g[0])), fsum(terms.iter().map(|(n, _, g)| n * g[1]))];
        let v = if input.given { 0.0 } else { life.variance(&g) };
        let [lower, upper] = limits(s, 1.0, alpha);
        let [wide_lower, wide_upper] = limits(s, if s > 0.0 { 1.0 + v / s } else { 1.0 }, alpha);
        let mut row = json!({
            "period": d, "production": shipping(d - 1), "returns": maybe(s - before), "cumulative": maybe(s), "se": maybe(v.sqrt()),
            "lower": maybe(lower), "upper": maybe(upper), "wideLower": maybe(wide_lower), "wideUpper": maybe(wide_upper),
        });
        if let Some(c) = input.cost {
            row["cost"] = maybe(c * s);
            row["costLower"] = maybe(c * wide_lower);
            row["costUpper"] = maybe(c * wide_upper);
        }
        before = s;
        forecast.push(row);
    }

    // The share returned by age, from 0 to the oldest age anything here is about.
    let oldest = on.iter().map(|(t, _)| *t).chain(back.iter().map(|([_, b], _)| *b)).fold(0.0f64, f64::max);
    let top = input.warranty.into_iter().chain(input.ages.iter().copied()).fold(oldest + input.periods as f64, f64::max);
    let xs: Vec<f64> = (0..POINTS).map(|i| top * i as f64 / (POINTS - 1) as f64).collect();
    let shares: Vec<[f64; 3]> = xs.iter().map(|x| if *x > 0.0 { share(*x) } else { [0.0; 3] }).collect();
    let column = |k: usize| -> Vec<Value> { shares.iter().map(|s| maybe(s[k])).collect() };

    let parameters: Vec<Value> = life
        .fit
        .parameters(&[], 0, z)
        .into_iter()
        .map(|p| {
            let e = p.point.estimate;
            if input.given {
                json!({ "name": p.name, "estimate": e, "se": 0.0, "lower": e, "upper": e })
            } else {
                json!({ "name": p.name, "estimate": e, "se": maybe(p.point.se), "lower": maybe(p.point.lower), "upper": maybe(p.point.upper) })
            }
        })
        .collect();
    let [least, most] = limits(expected, 1.0, alpha);
    Ok(json!({
        "units": units, "returned": came_back, "running": still, "late": late,
        "history": history,
        "ages": ages,
        "suspended": on.iter().map(|(t, n)| json!([t, n])).collect::<Vec<_>>(),
        "parameters": parameters,
        "logLikelihood": if input.given { Value::Null } else { maybe(life.fit.log_likelihood) },
        "expected": { "value": maybe(expected), "lower": maybe(least), "upper": maybe(most) },
        "costSoFar": input.cost.map(|c| c * came_back),
        "within": within,
        "forecast": forecast,
        "curve": { "xs": xs, "share": column(0), "lower": column(1), "upper": column(2) },
    }))
}
