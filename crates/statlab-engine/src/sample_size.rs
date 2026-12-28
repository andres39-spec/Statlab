//! Stat › Power and Sample Size › Sample size for estimation and Sample size for tolerance
//! intervals, by the methods common quality software's help describes.
//!
//! **Estimation.** For a planning value S (the standard deviation for a mean, the proportion, the
//! rate, the standard deviation or the variance) the confidence interval the data would give at S
//! has a margin below, S − S_L, and a margin above, S_U − S. A sample size is the smallest n whose
//! margins (both for a two-sided interval, the one the bound has for a one-sided one) are at most
//! the margin of error; a margin of error is the interval's margins at n. The intervals:
//!
//! - mean, σ known: S ± z·σ/√n; σ unknown: S ± t_{n−1}·σ/√n (σ the planning value);
//! - proportion, exact (Clopper-Pearson) with x = nS events: S_L = B⁻¹(α/2; x, n − x + 1) and
//!   S_U = B⁻¹(1 − α/2; x + 1, n − x), the F distribution's form of common quality software's help;
//! - rate (events per unit of length t, n units), exact with s = ntS events: S_L = χ²_{2s,α/2}/(2nt),
//!   S_U = χ²_{2s+2,1−α/2}/(2nt);
//! - variance: (n − 1)S²/χ²_{n−1,1−α/2} to (n − 1)S²/χ²_{n−1,α/2}, and the standard deviation its
//!   square roots.
//!
//! The margins fall as n grows, so the smallest n is found by doubling and then halving the gap.
//!
//! **Tolerance intervals.** For a minimum coverage P, a confidence 1 − α, and a chance α* that the
//! interval covers more than P* (Faulkenberry and Weeks, 1968), the sample size is the smallest n
//! whose interval covers at least P with confidence 1 − α and more than P* with chance at most α*,
//! by the normal method (the exact two-sided factor of Odeh, Chou and Owen, or the one-sided one
//! from noncentral t) and the nonparametric one (order statistics); given n, P* is where that
//! chance is α*. The normal method's chance falls as n grows, so its n is found by halving too;
//! the nonparametric one's does not (whole spacings make a sawtooth), so it is the first n, from
//! the one where spacings taken as real numbers first pass, that passes itself. statlab-core's
//! `tolerance.rs` holds the coverage probabilities.

use serde::{Deserialize, Serialize};
use statlab_core::incomplete::{beta_inc_inv, gamma_inc_inv};
use statlab_core::pymath::normal_inv_cdf;
use statlab_core::scipy::t_quantile;
use statlab_core::tolerance::{
    fewest_spacings, one_sided_exceed, one_sided_exceed_inv, one_sided_factor, spacings_coverage, spacings_exceed_inv, two_sided_coverage,
    two_sided_exceed_inv, two_sided_factor,
};

use crate::EngineError;

/// The most values each list takes.
const MOST_VALUES: usize = 100;

// ---- Estimation ---------------------------------------------------------------------------------

/// What is estimated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Parameter {
    Mean,
    Proportion,
    Rate,
    Stdev,
    Variance,
}

/// Which bounds the interval has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Interval {
    TwoSided,
    Lower,
    Upper,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EstimationInput {
    pub parameter: Parameter,
    /// The planning value: the standard deviation (mean), the proportion, the rate, the standard
    /// deviation or the variance.
    pub planning: f64,
    /// Whether σ is known (mean).
    #[serde(default)]
    pub known: bool,
    /// The length of observation of each unit (rate).
    #[serde(default)]
    pub length: Option<f64>,
    pub margins: Vec<f64>,
    pub sizes: Vec<f64>,
    pub interval: Interval,
    /// The confidence level, in percent.
    pub level: f64,
}

/// One row: the margin of error asked for (when the size was worked out), the size, and the
/// interval's margins below and above the planning value at that size (null on a side a one-sided
/// interval does not have, and the size null when no size up to the largest reaches the margin).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EstimationRow {
    pub margin: Option<f64>,
    pub size: Option<f64>,
    pub below: Option<f64>,
    pub above: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EstimationOutput {
    /// `size` or `margin`.
    pub solve: &'static str,
    pub rows: Vec<EstimationRow>,
}

/// The largest sample size looked for.
const MOST_SIZE: f64 = 1e9;

/// The smallest whole n from `least` to `most` for which `ok` holds, `ok` holding from some n on:
/// doubling, then halving the gap.
fn smallest(least: f64, most: f64, ok: impl Fn(f64) -> bool) -> Option<f64> {
    if ok(least) {
        return Some(least);
    }
    let mut holds = least;
    let mut fails;
    loop {
        if holds >= most {
            return None;
        }
        fails = holds;
        holds = (holds * 2.0).min(most);
        if ok(holds) {
            break;
        }
    }
    while holds - fails > 1.0 {
        let middle = ((fails + holds) / 2.0).floor();
        if ok(middle) { holds = middle } else { fails = middle }
    }
    Some(holds)
}

struct Estimate {
    parameter: Parameter,
    planning: f64,
    known: bool,
    length: f64,
    interval: Interval,
    /// α of each bound: half of 1 − level for a two-sided interval.
    tail: f64,
}

impl Estimate {
    fn least(&self) -> f64 {
        match self.parameter {
            Parameter::Mean if !self.known => 2.0,
            Parameter::Stdev | Parameter::Variance => 2.0,
            _ => 1.0,
        }
    }

    /// The margins below and above the planning value at n.
    fn margins(&self, n: f64) -> (f64, f64) {
        let (s, a) = (self.planning, self.tail);
        match self.parameter {
            Parameter::Mean => {
                let quantile = if self.known { -normal_inv_cdf(a) } else { -t_quantile(a, n - 1.0) };
                let margin = quantile * s / n.sqrt();
                (margin, margin)
            }
            Parameter::Proportion => {
                let x = n * s;
                let lower = beta_inc_inv(a, x, n - x + 1.0, false).0;
                let upper = beta_inc_inv(a, x + 1.0, n - x, true).0;
                (s - lower, upper - s)
            }
            Parameter::Rate => {
                let units = n * self.length;
                let events = units * s;
                let lower = gamma_inc_inv(a, events, false) / units;
                let upper = gamma_inc_inv(a, events + 1.0, true) / units;
                (s - lower, upper - s)
            }
            Parameter::Stdev | Parameter::Variance => {
                let nu = n - 1.0;
                // χ²_ν quantiles: the upper α one gives the lower bound.
                let (high, low) = (2.0 * gamma_inc_inv(a, nu / 2.0, true), 2.0 * gamma_inc_inv(a, nu / 2.0, false));
                if self.parameter == Parameter::Variance {
                    (s - nu * s / high, nu * s / low - s)
                } else {
                    (s - s * (nu / high).sqrt(), s * (nu / low).sqrt() - s)
                }
            }
        }
    }

    /// The margins the interval has, below and above.
    fn sides(&self, n: f64) -> (Option<f64>, Option<f64>) {
        let (below, above) = self.margins(n);
        match self.interval {
            Interval::TwoSided => (Some(below), Some(above)),
            Interval::Lower => (Some(below), None),
            Interval::Upper => (None, Some(above)),
        }
    }

    fn within(&self, n: f64, margin: f64) -> bool {
        let (below, above) = self.sides(n);
        below.is_none_or(|b| b <= margin) && above.is_none_or(|a| a <= margin)
    }
}

pub fn estimation(input: &EstimationInput) -> Result<EstimationOutput, EngineError> {
    let level = input.level;
    if !(level > 0.0 && level < 100.0) {
        return Err(EngineError::new("The confidence level must be between 0 and 100."));
    }
    if input.interval != Interval::TwoSided && level <= 50.0 {
        // A bound at 50% or less lies at or beyond the planning value: no margin at all.
        return Err(EngineError::new("A one-sided bound needs a confidence level above 50%."));
    }
    let s = input.planning;
    let planning_ok = match input.parameter {
        Parameter::Proportion => s > 0.0 && s < 1.0,
        _ => s > 0.0 && s.is_finite(),
    };
    if !planning_ok {
        return Err(EngineError::new(match input.parameter {
            Parameter::Proportion => "The planning proportion must be between 0 and 1.",
            _ => "The planning value must be above 0.",
        }));
    }
    let length = input.length.unwrap_or(1.0);
    if !(length > 0.0 && length.is_finite()) {
        return Err(EngineError::new("The length of observation must be above 0."));
    }
    if input.margins.is_empty() == input.sizes.is_empty() {
        return Err(EngineError::new("Give margins of error or sample sizes, and leave the other empty."));
    }
    if input.margins.len() > MOST_VALUES || input.sizes.len() > MOST_VALUES {
        return Err(EngineError::new("Give at most 100 values."));
    }
    let miss = (100.0 - level) / 100.0;
    let tail = if input.interval == Interval::TwoSided { miss / 2.0 } else { miss };
    let estimate = Estimate { parameter: input.parameter, planning: s, known: input.known, length, interval: input.interval, tail };
    let least = estimate.least();
    if input.sizes.iter().any(|&n| !((least..=MOST_SIZE).contains(&n) && n.fract() == 0.0)) {
        return Err(EngineError::new(format!("Each sample size must be a whole number from {least} to 1,000,000,000.")));
    }
    if input.margins.iter().any(|&m| !(m > 0.0 && m.is_finite())) {
        return Err(EngineError::new("Each margin of error must be above 0."));
    }
    let mut rows = Vec::new();
    let solve = if input.sizes.is_empty() {
        for &margin in &input.margins {
            let size = smallest(least, MOST_SIZE, |n| estimate.within(n, margin));
            let (below, above) = size.map_or((None, None), |n| estimate.sides(n));
            rows.push(EstimationRow { margin: Some(margin), size, below, above });
        }
        "size"
    } else {
        for &n in &input.sizes {
            let (below, above) = estimate.sides(n);
            rows.push(EstimationRow { margin: None, size: Some(n), below, above });
        }
        "margin"
    };
    Ok(EstimationOutput { solve, rows })
}

// ---- Tolerance intervals ------------------------------------------------------------------------

/// Whether the interval has two bounds or one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Sides {
    TwoSided,
    OneSided,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToleranceInput {
    /// The minimum percentage of the population in the interval, P.
    pub coverage: f64,
    /// The maximum acceptable percentages, P*.
    pub targets: Vec<f64>,
    pub sizes: Vec<f64>,
    pub interval: Sides,
    /// The confidence level, in percent.
    pub level: f64,
    /// The chance α* that the interval covers more than P*.
    pub probability: f64,
}

/// One row: the P* asked for and the sizes for it (`size` solved), or the size asked for and the
/// P* for it (`target` solved), by the normal and the nonparametric methods, with the
/// nonparametric interval's achieved confidence (percent) and chance of covering more than P*.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ToleranceRow {
    pub target: Option<f64>,
    pub size: Option<f64>,
    pub normal: Option<f64>,
    pub nonparametric: Option<f64>,
    pub confidence: Option<f64>,
    pub error: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ToleranceOutput {
    /// `size` or `target`.
    pub solve: &'static str,
    pub rows: Vec<ToleranceRow>,
}

/// The largest sample size looked for.
const MOST_TOLERANCE_SIZE: f64 = 1e7;

struct Tolerance {
    two: bool,
    /// 1 − P, and 1 − the confidence.
    q: f64,
    a: f64,
    /// α*.
    chance: f64,
}

impl Tolerance {
    /// The most spacings the order statistics take: the two ends of the sample for a two-sided
    /// interval, the sample's extreme for a bound.
    fn most_spacings(&self, n: f64) -> f64 {
        if self.two { n - 1.0 } else { n }
    }

    /// The chance the normal interval from n values covers more than 1 − q_star.
    fn normal_exceed(&self, n: f64, q_star: f64) -> f64 {
        if self.two {
            two_sided_coverage(two_sided_factor(n, self.q, self.a), n, q_star, true)
        } else {
            one_sided_exceed(one_sided_factor(n, self.q, self.a), n, q_star)
        }
    }

    fn normal_size(&self, q_star: f64) -> Option<f64> {
        smallest(2.0, MOST_TOLERANCE_SIZE, |n| self.normal_exceed(n, q_star) <= self.chance)
    }

    fn normal_target(&self, n: f64) -> f64 {
        if self.two {
            two_sided_exceed_inv(two_sided_factor(n, self.q, self.a), n, self.chance, self.q)
        } else {
            one_sided_exceed_inv(one_sided_factor(n, self.q, self.a), n, self.chance)
        }
    }

    /// The nonparametric interval from n values: its spacings, whether they reach the confidence,
    /// and its achieved confidence.
    fn spacings(&self, n: f64) -> (f64, bool, f64) {
        let (j, reached) = fewest_spacings(n, self.q, self.a, self.most_spacings(n));
        (j, reached, spacings_coverage(j, n, self.q, true))
    }

    fn nonparametric_holds(&self, n: f64, q_star: f64) -> bool {
        let (j, reached, _) = self.spacings(n);
        reached && spacings_coverage(j, n, q_star, true) <= self.chance
    }

    /// Whether spacings taken as a real number, just enough for the confidence, pass: they never
    /// pass after a whole number of them would, and they pass for every n from the first that does.
    fn relaxed_holds(&self, n: f64, q_star: f64) -> bool {
        let most = self.most_spacings(n);
        if spacings_coverage(most, n, self.q, false) > self.a {
            return false;
        }
        let gap = |j: f64| spacings_coverage(j, n, self.q, false).ln() - self.a.ln();
        let j = statlab_core::roots::brentq(gap, 1.0_f64.min(most), most, 1e-12, 4.0 * f64::EPSILON, 300)
            .map_or(if gap(1.0) <= 0.0 { 1.0 } else { most }, |root| root.root);
        spacings_coverage(j, n, q_star, true) <= self.chance
    }

    fn nonparametric_size(&self, q_star: f64) -> Option<f64> {
        let start = smallest(2.0, MOST_TOLERANCE_SIZE, |n| self.relaxed_holds(n, q_star))?;
        let mut n = start;
        while n <= MOST_TOLERANCE_SIZE {
            if self.nonparametric_holds(n, q_star) {
                return Some(n);
            }
            n += 1.0;
        }
        None
    }
}

pub fn tolerance(input: &ToleranceInput) -> Result<ToleranceOutput, EngineError> {
    let between = |x: f64| x > 0.0 && x < 100.0;
    if !between(input.level) {
        return Err(EngineError::new("The confidence level must be between 0 and 100."));
    }
    if !between(input.coverage) {
        return Err(EngineError::new("The minimum percentage must be between 0 and 100."));
    }
    if !(input.probability > 0.0 && input.probability < 1.0) {
        return Err(EngineError::new("The chance of covering more than the maximum must be between 0 and 1."));
    }
    if input.probability >= input.level / 100.0 {
        return Err(EngineError::new("The chance of covering more than the maximum must be below the confidence level."));
    }
    if input.targets.is_empty() == input.sizes.is_empty() {
        return Err(EngineError::new("Give maximum acceptable percentages or sample sizes, and leave the other empty."));
    }
    if input.targets.len() > MOST_VALUES || input.sizes.len() > MOST_VALUES {
        return Err(EngineError::new("Give at most 100 values."));
    }
    if input.targets.iter().any(|&t| !(t > input.coverage && t < 100.0)) {
        return Err(EngineError::new("Each maximum acceptable percentage must be above the minimum and below 100."));
    }
    if input.sizes.iter().any(|&n| !((2.0..=MOST_TOLERANCE_SIZE).contains(&n) && n.fract() == 0.0)) {
        return Err(EngineError::new("Each sample size must be a whole number from 2 to 10,000,000."));
    }
    let tolerance = Tolerance {
        two: input.interval == Sides::TwoSided,
        q: (100.0 - input.coverage) / 100.0,
        a: (100.0 - input.level) / 100.0,
        chance: input.probability,
    };
    let mut rows = Vec::new();
    let solve = if input.sizes.is_empty() {
        for &target in &input.targets {
            let q_star = (100.0 - target) / 100.0;
            let normal = tolerance.normal_size(q_star);
            let nonparametric = tolerance.nonparametric_size(q_star);
            let (confidence, error) = nonparametric.map_or((None, None), |n| {
                let (j, _, achieved) = tolerance.spacings(n);
                (Some(100.0 * achieved), Some(spacings_coverage(j, n, q_star, true)))
            });
            rows.push(ToleranceRow { target: Some(target), size: None, normal, nonparametric, confidence, error });
        }
        "size"
    } else {
        for &n in &input.sizes {
            let normal = tolerance.normal_target(n);
            let (j, _, achieved) = tolerance.spacings(n);
            let q_star = spacings_exceed_inv(j, n, tolerance.chance);
            rows.push(ToleranceRow {
                target: None,
                size: Some(n),
                normal: normal.is_finite().then_some(100.0 * (1.0 - normal)),
                nonparametric: q_star.is_finite().then_some(100.0 * (1.0 - q_star)),
                confidence: Some(100.0 * achieved),
                error: Some(tolerance.chance),
            });
        }
        "target"
    };
    Ok(ToleranceOutput { solve, rows })
}
