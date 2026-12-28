//! The acceptance control chart (P8f): subgroup means against limits set from the specification
//! and an acceptable fraction nonconforming, so a capable process may drift inside a safe zone.
//!
//! - **σ**, the process's standard deviation within subgroups, is the one given, or estimated as the
//!   Shewhart charts do (the pooled standard deviation over c4, Sbar or Rbar, `control_charts.rs`'s
//!   `within_sigma`), or for individual values the average moving range of two over d2(2).
//! - With z(q) the standard normal value with upper tail q, the acceptable process levels are
//!   UAPL = USL − z(p₁)σ and LAPL = LSL + z(p₁)σ, and each subgroup's acceptance control limits
//!   UACL = UAPL + z(α)σ/√n and LACL = LAPL − z(α)σ/√n (Freund, "Acceptance control charts",
//!   Industrial Quality Control 14, 1957; Montgomery, Introduction to Statistical Quality Control).
//!   A limit applies only where the specification has that side.
//! - With a rejectable fraction p₂ and the risk β of missing it, the rejectable process levels are
//!   URPL = USL − z(p₂)σ and LRPL = LSL + z(p₂)σ, and the subgroup size that meets both risks is
//!   n = ⌈((z(α) + z(β))/(z(p₁) − z(p₂)))²⌉.
//! - Each mean's expected fraction beyond the specification, Φ((LSL − x̄)/σ) + Φ((x̄ − USL)/σ), with
//!   x̄ taken as the first value plus the mean of the departures from it, so the distance to a limit
//!   keeps its digits far from 0; and test 1 alone: a mean beyond an acceptance control limit.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::constants::range_constants;
use statlab_core::pymath::normal_inv_cdf;
use statlab_core::scipy::ndtr;
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::control_charts::within_sigma;

/// The most subgroups the chart takes.
pub const MOST_SUBGROUPS: usize = 100_000;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptanceChartInput {
    /// Each subgroup's values, None where one is missing.
    pub subgroups: Vec<Vec<Option<f64>>>,
    #[serde(default)]
    pub lsl: Option<f64>,
    #[serde(default)]
    pub usl: Option<f64>,
    /// σ if known.
    #[serde(default)]
    pub sigma: Option<f64>,
    #[serde(default = "pooled")]
    pub sigma_method: String,
    /// The acceptable fraction beyond a limit, p₁.
    pub p1: f64,
    /// The risk of a signal at the acceptable level.
    pub alpha: f64,
    /// The rejectable fraction beyond a limit, p₂, if any.
    #[serde(default)]
    pub p2: Option<f64>,
    /// The risk of missing the rejectable level.
    #[serde(default = "default_beta")]
    pub beta: f64,
}

fn pooled() -> String {
    "pooled".to_owned()
}

fn default_beta() -> f64 {
    0.10
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// The z with P(Z > z) = q.
fn z_upper(q: f64) -> f64 {
    -normal_inv_cdf(q)
}

fn mean(values: &[f64]) -> f64 {
    fsum(values.iter().copied()) / values.len() as f64
}

fn finite(v: f64) -> Value {
    if v.is_finite() { json!(v) } else { Value::Null }
}

pub fn acceptance_chart(input: &AcceptanceChartInput) -> Result<Value, EngineError> {
    if input.subgroups.len() > MOST_SUBGROUPS {
        return Err(EngineError::new(format!("A chart takes at most {MOST_SUBGROUPS} subgroups.")));
    }
    let (lsl, usl) = (input.lsl, input.usl);
    if lsl.is_none() && usl.is_none() {
        return Err(err("Give a lower or an upper specification limit, or both."));
    }
    if lsl.is_some_and(|v| !v.is_finite()) || usl.is_some_and(|v| !v.is_finite()) {
        return Err(err("The specification limits must be numbers."));
    }
    if let (Some(l), Some(u)) = (lsl, usl)
        && l >= u
    {
        return Err(err("The lower specification limit must be below the upper one."));
    }
    let (p1, alpha, beta) = (input.p1, input.alpha, input.beta);
    if !(p1 > 0.0 && p1 < 0.5) || !(alpha > 0.0 && alpha < 0.5) {
        return Err(err("The acceptable fraction and α must lie between 0 and 0.5."));
    }
    if let Some(p2) = input.p2
        && !(p2 > p1 && p2 < 0.5 && beta > 0.0 && beta < 0.5)
    {
        return Err(err("The rejectable fraction must lie above the acceptable one and below 0.5, and β between 0 and 0.5."));
    }
    let groups: Vec<Vec<f64>> = input.subgroups.iter().map(|g| g.iter().flatten().copied().collect()).collect();
    if groups.iter().flatten().any(|v| !v.is_finite()) {
        return Err(err("A value is too large to chart."));
    }
    let sizes: Vec<usize> = groups.iter().map(Vec::len).collect();
    let present: Vec<usize> = (0..groups.len()).filter(|&i| sizes[i] > 0).collect();
    if present.is_empty() {
        return Err(err("The chart needs at least one subgroup with values."));
    }
    // Each mean as an origin, the first value, plus the mean of the departures from it, so values
    // far from 0 keep the digits that set their distance from a limit.
    let origin = groups[present[0]][0];
    let shifts: Vec<Option<f64>> =
        groups.iter().map(|g| (!g.is_empty()).then(|| fsum(g.iter().map(|v| v - origin)) / g.len() as f64)).collect();
    let means: Vec<Option<f64>> = shifts.iter().map(|s| s.map(|s| origin + s)).collect();
    if means.iter().flatten().any(|m| !m.is_finite()) {
        return Err(err("A value is too large to chart."));
    }
    let individuals = sizes.iter().all(|&n| n <= 1);
    let (sigma, sigma_given) = match input.sigma {
        Some(s) if s > 0.0 && s.is_finite() => (s, true),
        Some(_) => return Err(err("The standard deviation must be above 0.")),
        None if individuals => {
            let mut ranges = Vec::new();
            for i in 1..groups.len() {
                if let (Some(a), Some(b)) = (groups[i - 1].first(), groups[i].first()) {
                    ranges.push((b - a).abs());
                }
            }
            if ranges.is_empty() {
                return Err(err("The moving ranges need two values in a row; give the process standard deviation."));
            }
            (mean(&ranges) / range_constants(2).0, false)
        }
        None => {
            if !["pooled", "sbar", "rbar"].contains(&input.sigma_method.as_str()) {
                return Err(err("σ is estimated by the pooled standard deviation, Sbar or Rbar."));
            }
            (within_sigma(&groups, &input.sigma_method)?, false)
        }
    };
    if !(sigma.is_finite() && sigma > 0.0) {
        return Err(err("The data show no variation within subgroups to set the limits by; give the process standard deviation."));
    }
    let (z1, za) = (z_upper(p1), z_upper(alpha));
    let uapl = usl.map(|u| u - z1 * sigma);
    let lapl = lsl.map(|l| l + z1 * sigma);
    if let (Some(lo), Some(hi)) = (lapl, uapl)
        && lo >= hi
    {
        return Err(err(
            "The acceptable process levels cross: the process is not capable enough for an acceptance control chart at this fraction.",
        ));
    }
    let count = groups.len();
    let (mut lower, mut upper, mut beyond) = (vec![Value::Null; count], vec![Value::Null; count], vec![Value::Null; count]);
    let (mut above, mut below) = (Vec::new(), Vec::new());
    for &i in &present {
        let margin = za * sigma / (sizes[i] as f64).sqrt();
        let m = means[i].unwrap_or(f64::NAN);
        if let Some(hi) = uapl {
            upper[i] = finite(hi + margin);
            if m > hi + margin {
                above.push(i);
            }
        }
        if let Some(lo) = lapl {
            lower[i] = finite(lo - margin);
            if m < lo - margin {
                below.push(i);
            }
        }
        let shift = shifts[i].unwrap_or(f64::NAN);
        let out = lsl.map_or(0.0, |l| ndtr(((l - origin) - shift) / sigma)) + usl.map_or(0.0, |u| ndtr((shift - (u - origin)) / sigma));
        beyond[i] = json!(out);
    }
    let mut outside: Vec<usize> = above.iter().chain(&below).copied().collect();
    outside.sort_unstable();
    let center = match (lsl, usl) {
        (Some(l), Some(u)) => l + (u - l) / 2.0,
        _ => mean(&present.iter().filter_map(|&i| means[i]).collect::<Vec<_>>()),
    };
    let rejectable = input.p2.map(|p2| {
        let (z2, zb) = (z_upper(p2), z_upper(beta));
        let exact = ((za + zb) / (z1 - z2)).powi(2);
        json!({
            "urpl": usl.map(|u| u - z2 * sigma),
            "lrpl": lsl.map(|l| l + z2 * sigma),
            "zP2": z2,
            "zBeta": zb,
            "exact": exact,
            "n": (exact * (1.0 - 4.0 * f64::EPSILON)).ceil().max(1.0),
        })
    });
    let cp = match (lsl, usl) {
        (Some(l), Some(u)) => json!((u - l) / (6.0 * sigma)),
        _ => Value::Null,
    };
    let last = *present.last().unwrap_or(&0);
    let observed: usize = groups.iter().map(Vec::len).sum();
    let total: usize = input.subgroups.iter().map(Vec::len).sum();
    Ok(json!({
        "subgroups": count,
        "plotted": present.len(),
        "observed": observed,
        "missing": total - observed,
        "sizes": sizes,
        "means": means,
        "individuals": individuals,
        "sigma": sigma,
        "sigmaGiven": sigma_given,
        "lsl": lsl,
        "usl": usl,
        "p1": p1,
        "alpha": alpha,
        "p2": input.p2,
        "beta": beta,
        "zP1": z1,
        "zAlpha": za,
        "uapl": uapl,
        "lapl": lapl,
        "center": center,
        "lower": lower,
        "upper": upper,
        "beyond": beyond,
        "outside": outside,
        "above": above,
        "below": below,
        "last": last,
        "rejectable": rejectable,
        "cp": cp,
    }))
}
