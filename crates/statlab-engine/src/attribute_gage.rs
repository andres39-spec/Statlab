//! Stat › Quality Tools › Gage Study › Attribute gage study (analytic method): the bias and
//! repeatability of a pass/fail gauge, from reference parts of known value each checked many times,
//! by the analytic method of the Automotive Industry Action Group's MSA manual (4th ed.) as
//! common quality software's help describes it.
//!
//! Each part's proportion of acceptances a/m is moved half a count toward 0.5 (Pa′ = (a + 0.5)/m
//! below one half, (a − 0.5)/m above it, 0.5 at it) and turned into a normal score z = Φ⁻¹(Pa′).
//! A straight line z = a + b·x is fitted by least squares over the parts accepted some of the time
//! but not every time, the part never accepted nearest them and the part always accepted nearest
//! them (further parts never or always accepted are left out). The bias is the limit less the
//! reference value the gauge accepts half the time, limit + a/b (positive when the gauge reads
//! high); the pre-adjusted repeatability is the span between the reference values the line accepts
//! 99.5% and 0.5% of the time, and the repeatability that span over the manual's 1.08. The bias is
//! tested by the manual's t = 31.3·|bias|/repeatability on 19 degrees of freedom, which holds only
//! for its design (20 trials a part, 6 parts accepted some of the time, one never and one always),
//! or by the regression method, the line's value at the limit over its standard error on K − 2.
//!
//! The means are taken in two passes (`anova::centred`), the line is worked about them so that
//! references a billion off keep their digits, and references past 2¹²⁸ or below 2⁻¹²⁸ in size are
//! worked in units of a power of two. The Show-code Python (statlab-report's
//! `scripts/attribute_gage.rs`) computes the same with Python's `NormalDist` and SciPy, and
//! scripts/references/attributeGage.py holds the engine to mpmath at 40 digits, the manual's bolt
//! study as common quality software's help works it and the Learn article's shafts.

use serde::{Deserialize, Serialize};
use statlab_core::pymath::{ldexp, normal_inv_cdf};
use statlab_core::scipy::{ndtr, t_upper_tail};
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::anova::{Centred, centred, unit_shift};

/// The points of the gauge performance curve.
pub const CURVE_POINTS: usize = 61;
/// The most parts a study takes.
pub const MOST_PARTS: usize = 10_000;
/// The manual's adjustment factor for the repeatability and its constant for the t statistic.
const ADJUSTMENT: f64 = 1.08;
const AIAG_T: f64 = 31.3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Lower,
    Upper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Method {
    Aiag,
    Regression,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttributeGageInput {
    /// Each part's reference value.
    pub references: Vec<f64>,
    /// How many times each part was accepted.
    pub accepted: Vec<f64>,
    /// How many times each part was checked.
    pub trials: Vec<f64>,
    /// The specification limit the gauge decides at.
    pub limit: f64,
    pub side: Side,
    #[serde(default = "default_method")]
    pub method: Method,
}

fn default_method() -> Method {
    Method::Aiag
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttributePart {
    pub reference: f64,
    pub accepted: usize,
    pub trials: usize,
    pub proportion: f64,
    /// Pa′ and its normal score, for the parts on the fitted line.
    pub adjusted: Option<f64>,
    pub z: Option<f64>,
    pub used: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BiasTest {
    pub method: Method,
    pub t: f64,
    pub df: usize,
    pub p: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurvePoint {
    pub reference: f64,
    pub probability: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttributeGageOutput {
    /// Every part, smallest reference first.
    pub parts: Vec<AttributePart>,
    /// The parts on the fitted line, and those accepted some of the time but not every time.
    pub points: usize,
    pub inner: usize,
    pub intercept: f64,
    pub slope: f64,
    /// None when every point has the same normal score.
    pub r_squared: Option<f64>,
    pub s: f64,
    pub df: usize,
    /// The reference value the gauge accepts half the time.
    pub switch_point: f64,
    pub bias: f64,
    pub preadjusted: f64,
    pub repeatability: f64,
    /// The reference values the line accepts 0.5% and 99.5% of the time.
    pub at005: f64,
    pub at995: f64,
    /// The chance that a part exactly at the limit is accepted.
    pub at_limit: f64,
    /// Whether acceptances rise with the reference value (as a lower limit's gauge should).
    pub rising: bool,
    /// Whether the study has the manual's design, which its t test needs.
    pub aiag_ready: bool,
    pub test: Option<BiasTest>,
    pub curve: Vec<CurvePoint>,
}

/// P(|T| > |t|) on ν degrees of freedom.
fn two_sided(t: f64, nu: f64) -> f64 {
    (2.0 * t_upper_tail(t.abs(), nu)).min(1.0)
}

/// Pa′, the proportion a/m moved half a count toward 0.5.
pub fn adjusted(a: usize, m: usize) -> f64 {
    if 2 * a < m {
        (a as f64 + 0.5) / m as f64
    } else if 2 * a > m {
        (a as f64 - 0.5) / m as f64
    } else {
        0.5
    }
}

fn count(value: f64, what: &str) -> Result<usize, EngineError> {
    if value.is_finite() && value >= 0.0 && value.fract() == 0.0 && value <= 1e15 {
        Ok(value as usize)
    } else {
        Err(EngineError::new(format!("Each {what} must be a whole number of 0 or more.")))
    }
}

pub fn attribute_gage(input: &AttributeGageInput) -> Result<AttributeGageOutput, EngineError> {
    let k = input.references.len();
    if input.accepted.len() != k || input.trials.len() != k {
        return Err(EngineError::new("Every part needs its reference value, acceptances and trials."));
    }
    if k > MOST_PARTS {
        return Err(EngineError::new(format!("An attribute gage study takes at most {MOST_PARTS} parts.")));
    }
    if input.references.iter().any(|v| !v.is_finite()) || !input.limit.is_finite() {
        return Err(EngineError::new("An attribute gage study needs finite reference values and a finite limit."));
    }
    let mut accepted = Vec::with_capacity(k);
    let mut trials = Vec::with_capacity(k);
    for (a, m) in input.accepted.iter().zip(&input.trials) {
        let (a, m) = (count(*a, "number of acceptances")?, count(*m, "number of trials")?);
        if m == 0 || a > m {
            return Err(EngineError::new("Each part needs at least 1 trial, and no more acceptances than trials."));
        }
        accepted.push(a);
        trials.push(m);
    }
    // The parts in order of their reference values (ties in the order given).
    let mut order: Vec<usize> = (0..k).collect();
    order.sort_by(|&i, &j| input.references[i].total_cmp(&input.references[j]));
    let shift = unit_shift(input.references.iter().chain([&input.limit]));
    let x: Vec<f64> = order.iter().map(|&i| ldexp(input.references[i], shift)).collect();
    let a: Vec<usize> = order.iter().map(|&i| accepted[i]).collect();
    let m: Vec<usize> = order.iter().map(|&i| trials[i]).collect();
    let inner: Vec<usize> = (0..k).filter(|&j| a[j] > 0 && a[j] < m[j]).collect();
    if inner.len() < 2 {
        return Err(EngineError::new(
            "An attribute gage study needs at least 2 parts that were accepted some of the time but not every time.",
        ));
    }
    let middle = centred(&inner.iter().map(|&j| x[j]).collect::<Vec<_>>()).mean;
    let nearest = |pred: &dyn Fn(usize) -> bool| -> Option<usize> {
        let mut best: Option<usize> = None;
        for j in (0..k).filter(|&j| pred(j)) {
            if best.is_none_or(|b| (x[j] - middle).abs() < (x[b] - middle).abs()) {
                best = Some(j);
            }
        }
        best
    };
    let never = nearest(&|j| a[j] == 0);
    let always = nearest(&|j| a[j] == m[j]);
    let mut used = inner.clone();
    used.extend(never);
    used.extend(always);
    used.sort_unstable();
    let xs: Vec<f64> = used.iter().map(|&j| x[j]).collect();
    let zs: Vec<f64> = used.iter().map(|&j| normal_inv_cdf(adjusted(a[j], m[j]))).collect();
    let n = xs.len();
    // The means rounded, and what rounding left of them: x̄ = xbar + xc exactly, so the line's value
    // at the limit keeps its digits when the references are a billion off.
    let Centred { mean: xbar, correction: xc, ss: sxx, .. } = centred(&xs);
    let Centred { mean: zbar, correction: zc, ss: szz, .. } = centred(&zs);
    if n < 3 || sxx <= 0.0 {
        return Err(EngineError::new("An attribute gage study needs at least 3 parts with different reference values on its line."));
    }
    let dx: Vec<f64> = xs.iter().map(|v| v - xbar).collect();
    let dz: Vec<f64> = zs.iter().map(|v| v - zbar).collect();
    let sxz = fsum(dx.iter().zip(&dz).map(|(p, q)| p * q)) - fsum(dx.iter().copied()) * fsum(dz.iter().copied()) / n as f64;
    let b = sxz / sxx;
    if b == 0.0 || !b.is_finite() {
        return Err(EngineError::new("The acceptances do not change with the reference value, so no curve can be fitted."));
    }
    let residuals: Vec<f64> = dx.iter().zip(&dz).map(|(p, q)| q - b * p).collect();
    let total = fsum(residuals.iter().copied());
    let mut sse = (fsum(residuals.iter().map(|e| e * e)) - total * total / n as f64).max(0.0);
    if sse <= (8.0 * f64::EPSILON).powi(2) * szz {
        sse = 0.0; // points on a line, to the doubles' rounding
    }
    let df = n - 2;
    let s = (sse / df as f64).sqrt();
    let limit = ldexp(input.limit, shift);
    // The line about its exact means: z = z̄ + b·(x − x̄), with (x − x̄) taken as (x − xbar) − xc.
    let z_mean = zbar + zc;
    let from_mean = |at: f64| (at - xbar) - xc;
    let line = |at: f64| z_mean + b * from_mean(at);
    let switch = xbar + (xc - z_mean / b);
    let bias = from_mean(limit) + z_mean / b;
    let (z995, z005) = (normal_inv_cdf(0.995), normal_inv_cdf(0.005));
    let preadjusted = (z995 - z005) / b.abs();
    let repeatability = preadjusted / ADJUSTMENT;
    let at_limit = ndtr(line(limit));
    let aiag_ready = n == 8 && inner.len() == 6 && never.is_some() && always.is_some() && used.iter().all(|&j| m[j] == 20);
    let test = match input.method {
        Method::Aiag => (aiag_ready && repeatability > 0.0).then(|| {
            let t = AIAG_T * bias.abs() / repeatability;
            BiasTest { method: Method::Aiag, t, df: 19, p: two_sided(t, 19.0) }
        }),
        Method::Regression => (s > 0.0).then(|| {
            let d = from_mean(limit);
            let t = line(limit) / (s * (1.0 / n as f64 + d * d / sxx).sqrt());
            BiasTest { method: Method::Regression, t, df, p: two_sided(t, df as f64) }
        }),
    };
    // The gauge performance curve, from 10% of the span below the references and the limit to 10%
    // above them.
    let (lo, hi) = (x[0].min(limit), x[k - 1].max(limit));
    let pad = (hi - lo) / 10.0;
    let curve = (0..CURVE_POINTS)
        .map(|i| {
            let at = (lo - pad) + (hi - lo + 2.0 * pad) * i as f64 / (CURVE_POINTS - 1) as f64;
            CurvePoint { reference: ldexp(at, -shift), probability: ndtr(line(at)) }
        })
        .collect();
    let back = |v: f64| ldexp(v, -shift);
    let parts = (0..k)
        .map(|j| {
            let on = used.binary_search(&j).is_ok();
            let p = adjusted(a[j], m[j]);
            AttributePart {
                reference: back(x[j]),
                accepted: a[j],
                trials: m[j],
                proportion: a[j] as f64 / m[j] as f64,
                adjusted: on.then_some(p),
                z: on.then(|| normal_inv_cdf(p)),
                used: on,
            }
        })
        .collect();
    Ok(AttributeGageOutput {
        parts,
        points: n,
        inner: inner.len(),
        intercept: z_mean - b * (xbar + xc),
        slope: ldexp(b, shift),
        r_squared: (szz > 0.0).then(|| 1.0 - sse / szz),
        s,
        df,
        switch_point: back(switch),
        bias: back(bias),
        preadjusted: back(preadjusted),
        repeatability: back(repeatability),
        at005: back(xbar + (xc + (z005 - z_mean) / b)),
        at995: back(xbar + (xc + (z995 - z_mean) / b)),
        at_limit,
        rising: b > 0.0,
        aiag_ready,
        test,
        curve,
    })
}
