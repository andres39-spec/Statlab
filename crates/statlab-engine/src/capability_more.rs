//! Capability beyond the normal (P8d): nonnormal, nonparametric, between/within, batch, binomial and
//! Poisson capability, and the Box-Cox transformation.
//!
//! - Nonnormal: the maximum likelihood fit of a lognormal (μ and σ of ln x, σ by n), Weibull,
//!   gamma (shape k from ln k − ψ(k) = −mean ln(x/x̄)), exponential (θ = x̄), smallest or largest
//!   extreme value distribution; the percentile method's indices from the fit's 0.135th, 50th and
//!   99.865th percentiles, the fraction expected beyond each limit, the Z method's indices
//!   Φ⁻¹(1 − p)/3 and Z.bench, and the Anderson-Darling statistic of the fit.
//! - Nonparametric: the data's own percentiles at ranks (n + 1)p in place of the fit's, the share
//!   observed beyond the limits with its one-sided Clopper-Pearson bound, and the normal indices
//!   beside them.
//! - Box-Cox: λ̂ maximizing the profile likelihood, which is minimizing the variance of
//!   (e^(λw) − 1)/λ, w = ln x less its mean; its 95% interval; λ̂, λ̂ rounded to the nearest 0.5 or a
//!   given λ applied as y = x^λ (ln x at 0); the normal indices of y against the transformed limits.
//! - Between/within: σ within subgroups (pooled, Rbar or Sbar), σ of the subgroup means from their
//!   average moving range over d₂(2) = 2/√π, σ_B² = max(0, σ_x̄² − σ_W²·mean(1/nᵢ)) and
//!   σ_B/W = √(σ_B² + σ_W²), with the indices of each and of the overall standard deviation.
//! - Batch: the one-way random-effects ANOVA of the batches, σ_W² = MSW and
//!   σ_B² = max(0, (MSB − MSW)/n₀); the indices within batches and in total, and each batch's Ppk.
//! - Binomial: p̄ = Σd/Σn with Clopper and Pearson's interval and the process Z = Φ⁻¹(1 − p̄); the P
//!   chart's limits and the cumulative percent defective.
//! - Poisson: DPU = Σc/Σn with the chi-square interval, the first-pass yield e^(−DPU) and DPMO; the U
//!   chart's limits and the cumulative DPU.
//!
//! Reference values: scripts/references/capabilityMore.py, into
//! src/analyses/references/capability-more.json.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::incomplete::{beta_inc, beta_inc_inv, gamma_inc, gamma_inc_inv};
use statlab_core::pymath::{lgamma, normal_inv_cdf};
use statlab_core::roots::brentq;
use statlab_core::scipy::{log_ndtr, ndtr};
use statlab_core::sum::{fsum, sort_floats};

use crate::EngineError;
use crate::control_charts::within_sigma;
use crate::normality::{anderson_darling, anderson_darling_p};
use crate::parts::histogram;
use crate::probability_plot::weibull_fit;

/// The most values an analysis takes.
pub const MOST_VALUES: usize = 1_000_000;

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityMoreInput {
    /// "nonnormal", "nonparametric", "box-cox", "between-within", "batch", "binomial" or "poisson".
    pub analysis: String,
    #[serde(default)]
    pub values: Vec<Option<f64>>,
    /// The subgroups (between/within) or batches (batch).
    #[serde(default, alias = "batches")]
    pub subgroups: Vec<Vec<Option<f64>>>,
    #[serde(default)]
    pub lsl: Option<f64>,
    #[serde(default)]
    pub usl: Option<f64>,
    /// The nonnormal fit: "lognormal", "weibull", "gamma", "exponential", "smallest-extreme" or
    /// "largest-extreme".
    #[serde(default)]
    pub distribution: Option<String>,
    #[serde(default)]
    pub confidence: Option<f64>,
    /// Box-Cox: "optimal", "rounded" or "given".
    #[serde(default)]
    pub lambda_choice: Option<String>,
    #[serde(default)]
    pub lambda: Option<f64>,
    /// Between/within: "pooled", "rbar" or "sbar", and whether the pooled standard deviation is
    /// divided by c4.
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub unbiased: Option<bool>,
    /// Binomial: the defectives and the sample sizes; Poisson: the defects and the units.
    #[serde(default, alias = "defectives", alias = "defects")]
    pub counts: Vec<f64>,
    #[serde(default, alias = "units")]
    pub sizes: Vec<f64>,
    /// Poisson: the opportunities for a defect on each unit.
    #[serde(default)]
    pub opportunities: Option<f64>,
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// Each tail beyond the percentile method's limits: Φ(−3).
fn tail() -> f64 {
    ndtr(-3.0)
}

/// The correctly rounded sum.
fn total(values: &[f64]) -> f64 {
    fsum(values.iter().copied())
}

pub(crate) fn mean(values: &[f64]) -> f64 {
    total(values) / values.len() as f64
}

/// The sample standard deviation, from the deviations about the mean corrected once.
pub(crate) fn sd(values: &[f64]) -> f64 {
    let m = mean(values);
    let d: Vec<f64> = values.iter().map(|v| v - m).collect();
    let m2 = m + mean(&d);
    // Each deviation in units of a power of two near the largest, so none overflows or underflows
    // when squared (values near 1e±200 keep their spread).
    let largest = values.iter().map(|v| (v - m2).abs()).fold(0.0, f64::max);
    if largest == 0.0 || !largest.is_finite() {
        return if largest == 0.0 { 0.0 } else { f64::INFINITY };
    }
    let unit = 2f64.powi(largest.log2().floor() as i32);
    let squares: Vec<f64> = values.iter().map(|v| ((v - m2) / unit) * ((v - m2) / unit)).collect();
    (total(&squares) / (values.len() as f64 - 1.0)).sqrt() * unit
}

fn present(values: &[Option<f64>]) -> Result<Vec<f64>, EngineError> {
    if values.len() > MOST_VALUES {
        return Err(err("The analysis takes at most 1,000,000 values."));
    }
    let x: Vec<f64> = values.iter().flatten().copied().collect();
    if x.iter().any(|v| !v.is_finite()) {
        return Err(err("A value is too large to analyze."));
    }
    Ok(x)
}

pub(crate) fn check_limits(lsl: Option<f64>, usl: Option<f64>, needed: bool) -> Result<(), EngineError> {
    if lsl.is_some_and(|v| !v.is_finite()) || usl.is_some_and(|v| !v.is_finite()) {
        return Err(err("A specification limit is too large."));
    }
    if let (Some(l), Some(u)) = (lsl, usl)
        && l >= u
    {
        return Err(err("The lower specification limit is below the upper one."));
    }
    if needed && lsl.is_none() && usl.is_none() {
        return Err(err("Give a lower specification limit, an upper one or both."));
    }
    Ok(())
}

/// The indices of one spread about a center: (spread, lower, upper, k) and the fractions expected
/// below and above, for a normal with this mean and standard deviation. `offset` is the mean less
/// each limit worked without cancellation: (mean − lsl, usl − mean).
pub(crate) fn sides(offsets: (Option<f64>, Option<f64>), s: f64) -> Value {
    let lower = offsets.0.map(|d| d / (3.0 * s));
    let upper = offsets.1.map(|d| d / (3.0 * s));
    let spread = match offsets {
        (Some(a), Some(b)) => Some((a + b) / (6.0 * s)),
        _ => None,
    };
    let k = match (lower, upper) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    json!({
        "spread": spread, "lower": lower, "upper": upper, "k": k,
        "below": lower.map(|v| ndtr(-3.0 * v)), "above": upper.map(|v| ndtr(-3.0 * v)),
    })
}

/// A histogram of the values whose range reaches the limits too: the bars of the values with the
/// limits, less the limits' own counts.
pub(crate) fn bars(sorted: &[f64], lsl: Option<f64>, usl: Option<f64>) -> Value {
    let mut all = sorted.to_vec();
    let extra: Vec<f64> = [lsl, usl].into_iter().flatten().collect();
    all.extend(&extra);
    sort_floats(&mut all);
    let Ok(mut bins) = histogram(&all, 0.0) else {
        return Value::Null;
    };
    for limit in extra {
        let top = bins.counts.len().saturating_sub(1);
        let index = bins.edges.partition_point(|edge| *edge <= limit).saturating_sub(1).min(top);
        if let Some(count) = bins.counts.get_mut(index) {
            *count -= 1;
        }
    }
    json!({ "edges": bins.edges, "counts": bins.counts })
}

// ---- Nonnormal ----

/// A fitted distribution: its parameters, ln F and ln(1 − F), and its quantile from ln P or ln(1 − P).
struct Fitted {
    parameters: Value,
    /// The density at x, for the curve over the histogram.
    density: Box<dyn Fn(f64) -> f64>,
    ln_cdf: Box<dyn Fn(f64) -> f64>,
    ln_sf: Box<dyn Fn(f64) -> f64>,
    /// (the 0.135th, 50th and 99.865th percentiles less `origin`), and the origin they are measured
    /// from, so differences between them and the limits keep their digits.
    origin: f64,
    percentiles: [f64; 3],
}

/// ln(1 − eᵘ) for u < 0, without cancellation.
fn ln_one_minus_exp(u: f64) -> f64 {
    if u > -std::f64::consts::LN_2 { (-u.exp_m1()).ln() } else { (-u.exp()).ln_1p() }
}

/// The smallest extreme value fit of y: (location, scale), worked about y's mean.
fn smallest_extreme_fit(y: &[f64]) -> Result<(f64, f64), EngineError> {
    let ybar = mean(y);
    let c: Vec<f64> = y.iter().map(|v| v - ybar).collect();
    let top = c.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let s0 = sd(y);
    if s0.is_nan() || s0 <= 0.0 {
        return Err(err("The values do not vary, so no extreme value distribution fits them."));
    }
    if !s0.is_finite() {
        return Err(err("The values are too far apart to fit an extreme value distribution."));
    }
    // b = Σ c e^(c/b) / Σ e^(c/b), the weights taken from the largest so none overflows.
    let h = |b: f64| {
        let w: Vec<f64> = c.iter().map(|v| ((v - top) / b).exp()).collect();
        let cw: Vec<f64> = c.iter().zip(&w).map(|(v, w)| v * w).collect();
        total(&cw) / total(&w) - b
    };
    let (mut lo, mut hi) = (s0 * 1e-3, s0);
    let no_scale = || err("The extreme value fit found no scale.");
    for _ in 0..2100 {
        if h(hi) <= 0.0 {
            break;
        }
        hi *= 2.0;
    }
    for _ in 0..2100 {
        if h(lo) >= 0.0 {
            break;
        }
        lo /= 2.0;
    }
    if !(h(hi) <= 0.0 && h(lo) >= 0.0) || !lo.is_finite() || !hi.is_finite() || lo <= 0.0 {
        return Err(no_scale());
    }
    let root = brentq(h, lo, hi, 1e-300, 4.0 * f64::EPSILON, 200).map_err(|_| err("The extreme value fit found no scale."))?;
    let b = root.root;
    let w: Vec<f64> = c.iter().map(|v| ((v - top) / b).exp()).collect();
    Ok((ybar + top + b * mean(&w).ln(), b))
}

/// d − ln(1 + d) for d = (v − x̄)/x̄, with no cancellation: its series near 0, and ln(v/x̄)
/// itself for v far below x̄, where 1 + d would lose v's digits.
fn d_less_ln1p(d: f64, v: f64, xbar: f64) -> f64 {
    if d.abs() < 0.125 {
        let (mut sum, mut power, mut j) = (0.0, d * d, 2.0);
        loop {
            let term = power / j;
            sum += term;
            if term.abs() <= sum.abs() * 1e-17 || j > 60.0 {
                return sum;
            }
            power *= -d;
            j += 1.0;
        }
    }
    if d < -0.5 { d - (v / xbar).ln() } else { d - d.ln_1p() }
}

/// c = ln x̄ − mean ln x for the gamma fit, from the departures dᵢ = (xᵢ − x̄)/x̄:
/// mean(dᵢ − ln(1 + dᵢ)) − δ + ln(1 + δ), with δ the mean of the departures, which is not 0 when
/// x̄ is rounded, so values far from 0 against their spread keep their digits.
fn gamma_c(x: &[f64], xbar: f64) -> f64 {
    let d: Vec<f64> = x.iter().map(|v| (v - xbar) / xbar).collect();
    let g: Vec<f64> = d.iter().zip(x).map(|(d, v)| d_less_ln1p(*d, *v, xbar)).collect();
    let delta = total(&x.iter().map(|v| v - xbar).collect::<Vec<f64>>()) / x.len() as f64 / xbar;
    // −δ + ln(1 + δ) = −δ²/2 + δ³/3 − …
    mean(&g) - d_less_ln1p(delta, xbar * (1.0 + delta), xbar)
}

/// ln k − ψ(k), worked without cancellation: its asymptotic series from 15 up, and below by
/// f(k) = f(k + 1) + 1/k − ln(1 + 1/k).
fn ln_minus_digamma(k: f64) -> f64 {
    if k < 15.0 {
        return ln_minus_digamma(k + 1.0) + 1.0 / k - (1.0 / k).ln_1p();
    }
    let z = 1.0 / (k * k);
    1.0 / (2.0 * k)
        + z * (1.0 / 12.0
            - z * (1.0 / 120.0 - z * (1.0 / 252.0 - z * (1.0 / 240.0 - z * (1.0 / 132.0 - z * (691.0 / 32760.0 - z / 12.0))))))
}

fn fit(x: &[f64], distribution: &str) -> Result<Fitted, EngineError> {
    let n = x.len() as f64;
    let t = tail();
    // ln P at the three percentiles, and ln(1 − P).
    let ln_p = [t.ln(), 0.5f64.ln(), (-t).ln_1p()];
    let ln_q = [(-t).ln_1p(), 0.5f64.ln(), t.ln()];
    let positive = || -> Result<(), EngineError> {
        if x.iter().any(|v| *v <= 0.0) {
            return Err(err("This distribution takes values above 0; choose an extreme value distribution, or the nonparametric method."));
        }
        Ok(())
    };
    match distribution {
        "lognormal" => {
            positive()?;
            let ln: Vec<f64> = x.iter().map(|v| v.ln()).collect();
            let mu0 = mean(&ln);
            let d: Vec<f64> = ln.iter().map(|v| v - mu0).collect();
            let mu = mu0 + mean(&d);
            let squares: Vec<f64> = ln.iter().map(|v| (v - mu) * (v - mu)).collect();
            let s = (total(&squares) / n).sqrt();
            if s.is_nan() || s <= 0.0 {
                return Err(err("The values do not vary, so no lognormal fits them."));
            }
            let z = [-3.0, 0.0, 3.0];
            let origin = (mu + s * z[0]).exp();
            let percentiles = [0.0, origin * (s * (z[1] - z[0])).exp_m1(), origin * (s * (z[2] - z[0])).exp_m1()];
            Ok(Fitted {
                parameters: json!({ "location": mu, "scale": s }),
                density: Box::new(move |v| {
                    if v <= 0.0 {
                        return 0.0;
                    }
                    let z = (v.ln() - mu) / s;
                    (-0.5 * z * z).exp() / (v * s * (2.0 * std::f64::consts::PI).sqrt())
                }),
                ln_cdf: Box::new(move |v| if v <= 0.0 { f64::NEG_INFINITY } else { log_ndtr((v.ln() - mu) / s) }),
                ln_sf: Box::new(move |v| if v <= 0.0 { 0.0 } else { log_ndtr(-(v.ln() - mu) / s) }),
                origin,
                percentiles,
            })
        }
        "weibull" | "exponential" => {
            positive()?;
            let (beta, eta) = if distribution == "weibull" {
                let mut sorted = x.to_vec();
                sort_floats(&mut sorted);
                if sorted[0] == sorted[sorted.len() - 1] {
                    return Err(err("The values do not vary, so no Weibull fits them."));
                }
                weibull_fit(&sorted)?
            } else {
                (1.0, mean(x))
            };
            // q(P) = η(−ln(1 − P))^(1/β).
            let q = |l: f64| eta * (-l).powf(1.0 / beta);
            let origin = q(ln_q[0]);
            let parameters = if distribution == "weibull" { json!({ "shape": beta, "scale": eta }) } else { json!({ "scale": eta }) };
            Ok(Fitted {
                parameters,
                density: Box::new(move |v| {
                    if v <= 0.0 {
                        return 0.0;
                    }
                    let r = v / eta;
                    beta / eta * r.powf(beta - 1.0) * (-r.powf(beta)).exp()
                }),
                ln_cdf: Box::new(move |v| if v <= 0.0 { f64::NEG_INFINITY } else { ln_one_minus_exp(-(v / eta).powf(beta)) }),
                ln_sf: Box::new(move |v| if v <= 0.0 { 0.0 } else { -(v / eta).powf(beta) }),
                origin,
                percentiles: [0.0, q(ln_q[1]) - origin, q(ln_q[2]) - origin],
            })
        }
        "gamma" => {
            positive()?;
            let xbar = mean(x);
            let c = gamma_c(x, xbar);
            if c.is_nan() || c <= 0.0 {
                return Err(err("The values do not vary, so no gamma fits them."));
            }
            let (mut lo, mut hi) = (1e-8, 1.0);
            while ln_minus_digamma(hi) > c {
                hi *= 2.0;
            }
            while ln_minus_digamma(lo) < c {
                lo /= 2.0;
            }
            let root = brentq(|k| ln_minus_digamma(k) - c, lo, hi, 1e-300, 4.0 * f64::EPSILON, 300)
                .map_err(|_| err("The gamma fit found no shape."))?;
            let k = root.root;
            let theta = xbar / k;
            let q = |p: f64, upper: bool| theta * gamma_inc_inv(p, k, upper);
            let origin = q(t, false);
            let ln_gamma_k = lgamma(k);
            Ok(Fitted {
                parameters: json!({ "shape": k, "scale": theta }),
                density: Box::new(move |v| {
                    if v <= 0.0 {
                        return 0.0;
                    }
                    if k > 1e5 {
                        // (k − 1)·ln x − x − ln Γ(k) cancels at large shapes: with x = k(1 + t) and
                        // Stirling's series, ln f = ½ln(k/2π) − 1/(12k) + 1/(360k³) − ln x̄ − k(t − ln(1 + t)) − ln(1 + t).
                        let t = (v - xbar) / xbar;
                        let ln_f0 =
                            0.5 * (k / (2.0 * std::f64::consts::PI)).ln() - 1.0 / (12.0 * k) + 1.0 / (360.0 * k * k * k) - xbar.ln();
                        return (ln_f0 - k * d_less_ln1p(t, v, xbar) - t.ln_1p()).exp();
                    }
                    ((k - 1.0) * (v / theta).ln() - v / theta - ln_gamma_k).exp() / theta
                }),
                ln_cdf: Box::new(move |v| if v <= 0.0 { f64::NEG_INFINITY } else { gamma_inc(k, v / theta, false).ln() }),
                ln_sf: Box::new(move |v| if v <= 0.0 { 0.0 } else { gamma_inc(k, v / theta, true).ln() }),
                origin,
                percentiles: [0.0, q(0.5, false) - origin, q(t, true) - origin],
            })
        }
        "smallest-extreme" | "largest-extreme" => {
            let smallest = distribution == "smallest-extreme";
            // Fit the smallest extreme value distribution to x, or to −x for the largest, about the mean.
            let xbar = mean(x);
            let y: Vec<f64> = x.iter().map(|v| if smallest { v - xbar } else { xbar - v }).collect();
            let (a, b) = smallest_extreme_fit(&y)?;
            // x = xbar + location + b·w at each percentile, w standardized.
            let (location, w) = if smallest {
                (a, ln_q.map(|l| (-l).ln()))
            } else {
                // x = −(a + b ln(−ln P)).
                (-a, ln_p.map(|l| -(-l).ln()))
            };
            let origin = xbar + location + b * w[0];
            let percentiles = [0.0, b * (w[1] - w[0]), b * (w[2] - w[0])];
            let center = xbar + location;
            let z = move |v: f64| ((v - xbar) - location) / b;
            Ok(Fitted {
                parameters: json!({ "location": center, "scale": b }),
                density: Box::new(move |v| {
                    let u = if smallest { z(v) } else { -z(v) };
                    (u - u.exp()).exp() / b
                }),
                ln_cdf: Box::new(move |v| if smallest { ln_one_minus_exp(-z(v).exp()) } else { -(-z(v)).exp() }),
                ln_sf: Box::new(move |v| if smallest { -z(v).exp() } else { ln_one_minus_exp(-(-z(v)).exp()) }),
                origin,
                percentiles,
            })
        }
        _ => Err(err("Choose the lognormal, Weibull, gamma, exponential or an extreme value distribution.")),
    }
}

/// The percentile method's indices from the three percentiles less `origin`.
pub(crate) fn percentile_indices(origin: f64, p: [f64; 3], lsl: Option<f64>, usl: Option<f64>) -> Value {
    // med − lsl = (origin − lsl) + p[1], usl − med = (usl − origin) − p[1].
    let ppl = lsl.map(|l| ((origin - l) + p[1]) / (p[1] - p[0]));
    let ppu = usl.map(|u| ((u - origin) - p[1]) / (p[2] - p[1]));
    let pp = match (lsl, usl) {
        (Some(l), Some(u)) => Some((u - l) / (p[2] - p[0])),
        _ => None,
    };
    let ppk = match (ppl, ppu) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    json!({ "pp": pp, "ppl": ppl, "ppu": ppu, "ppk": ppk })
}

fn merge(target: &mut Value, other: Value) {
    if let (Some(t), Value::Object(o)) = (target.as_object_mut(), other) {
        t.extend(o);
    }
}

/// A side's Z index Φ⁻¹(1 − p)/3 from ln p, kept for tails far below 1e-16.
fn z_side(p: f64) -> f64 {
    -normal_inv_cdf(p) / 3.0
}

fn nonnormal(input: &CapabilityMoreInput) -> Result<Value, EngineError> {
    let x = present(&input.values)?;
    check_limits(input.lsl, input.usl, true)?;
    if x.len() < 2 {
        return Err(err("The fit needs at least two values."));
    }
    let distribution = input.distribution.as_deref().unwrap_or("lognormal");
    let fitted = fit(&x, distribution)?;
    let p = fitted.percentiles;
    let mut out = json!({
        "n": x.len(), "mean": mean(&x), "sd": sd(&x), "distribution": distribution,
        "parameters": fitted.parameters,
        "percentiles": [fitted.origin + p[0], fitted.origin + p[1], fitted.origin + p[2]],
    });
    merge(&mut out, percentile_indices(fitted.origin, p, input.lsl, input.usl));
    let below = input.lsl.map(|l| (fitted.ln_cdf)(l).exp());
    let above = input.usl.map(|u| (fitted.ln_sf)(u).exp());
    let zl = below.map(z_side);
    let zu = above.map(z_side);
    let zk = match (zl, zu) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    let beyond = below.unwrap_or(0.0) + above.unwrap_or(0.0);
    merge(
        &mut out,
        json!({
            "below": below, "above": above, "zl": zl, "zu": zu, "zk": zk,
            "zbench": zk.map(|_| -normal_inv_cdf(beyond)),
            "observedBelow": input.lsl.map_or(0, |l| x.iter().filter(|v| **v < l).count()),
            "observedAbove": input.usl.map_or(0, |u| x.iter().filter(|v| **v > u).count()),
        }),
    );
    let mut sorted = x.clone();
    sort_floats(&mut sorted);
    let (ad, ad_p) = if distribution == "lognormal" {
        let mut ln: Vec<f64> = sorted.iter().map(|v| v.ln()).collect();
        sort_floats(&mut ln);
        let a2 = anderson_darling(&ln, mean(&ln), sd(&ln));
        let (pv, bound) = anderson_darling_p(a2, ln.len());
        (a2, json!({ "value": pv, "bound": bound }))
    } else {
        let k = sorted.len();
        let terms: Vec<f64> =
            (0..k).map(|i| (2 * i + 1) as f64 * ((fitted.ln_cdf)(sorted[i]) + (fitted.ln_sf)(sorted[k - 1 - i]))).collect();
        (-(k as f64) - total(&terms) / k as f64, Value::Null)
    };
    let bins = bars(&sorted, input.lsl, input.usl);
    let curve = density_curve(&bins, |v| (fitted.density)(v), x.len());
    merge(&mut out, json!({ "ad": ad, "adP": ad_p, "bins": bins, "curve": curve }));
    Ok(out)
}

/// The density over the histogram's range at 121 points, in values per bar.
pub(crate) fn density_curve(bins: &Value, density: impl Fn(f64) -> f64, n: usize) -> Value {
    let Some(edges) = bins["edges"].as_array() else {
        return json!([]);
    };
    let edges: Vec<f64> = edges.iter().filter_map(Value::as_f64).collect();
    if edges.len() < 2 {
        return json!([]);
    }
    let (lo, hi, width) = (edges[0], edges[edges.len() - 1], edges[1] - edges[0]);
    let points: Vec<[f64; 2]> = (0..=120)
        .map(|i| {
            let v = lo + (hi - lo) * i as f64 / 120.0;
            let d = density(v);
            [v, if d.is_finite() { d * n as f64 * width } else { 0.0 }]
        })
        .collect();
    json!(points)
}

// ---- Nonparametric ----

/// The percentile at rank (n + 1)p of sorted values, interpolated, within the first and last.
fn rank_percentile(s: &[f64], p: f64) -> f64 {
    let n = s.len();
    let r = (n as f64 + 1.0) * p;
    if r <= 1.0 {
        return s[0];
    }
    if r >= n as f64 {
        return s[n - 1];
    }
    let i = r.floor() as usize;
    s[i - 1] + (r - i as f64) * (s[i] - s[i - 1])
}

fn nonparametric(input: &CapabilityMoreInput) -> Result<Value, EngineError> {
    let x = present(&input.values)?;
    check_limits(input.lsl, input.usl, true)?;
    if x.len() < 2 {
        return Err(err("The percentiles need at least two values."));
    }
    let confidence = input.confidence.unwrap_or(0.95);
    if !(confidence > 0.0 && confidence < 1.0) {
        return Err(err("The confidence level is between 0 and 1."));
    }
    let mut s = x.clone();
    sort_floats(&mut s);
    let t = tail();
    let q = [rank_percentile(&s, t), rank_percentile(&s, 0.5), rank_percentile(&s, 1.0 - t)];
    if q[2].is_nan() || q[0].is_nan() || q[2] <= q[0] {
        return Err(err("The values do not vary, so their percentiles set no spread."));
    }
    let origin = q[0];
    let mut out = json!({ "n": x.len(), "percentiles": q });
    merge(&mut out, percentile_indices(origin, [0.0, q[1] - origin, q[2] - origin], input.lsl, input.usl));
    let below = input.lsl.map_or(0, |l| x.iter().filter(|v| **v < l).count());
    let above = input.usl.map_or(0, |u| x.iter().filter(|v| **v > u).count());
    let k = (below + above) as f64;
    let n = x.len() as f64;
    let bound = if k >= n { 1.0 } else { beta_inc_inv(confidence, k + 1.0, n - k, false).0 };
    let m = mean(&x);
    let s_all = sd(&x);
    let normal = sides((input.lsl.map(|l| m - l), input.usl.map(|u| u - m)), s_all);
    merge(
        &mut out,
        json!({
            "observedBelow": below, "observedAbove": above, "bound": bound, "mean": m, "sd": s_all,
            "normal": { "pp": normal["spread"], "ppl": normal["lower"], "ppu": normal["upper"], "ppk": normal["k"] },
            "bins": bars(&s, input.lsl, input.usl),
        }),
    );
    Ok(out)
}

// ---- Box-Cox ----

/// The variance (by n) of (e^(λw) − 1)/λ, w the centered logs, and its derivative's sum
/// Σ(v − v̄)·dv/dλ.
fn box_cox_variance(w: &[f64], lambda: f64) -> (f64, f64) {
    let v: Vec<f64> = w.iter().map(|w| if lambda == 0.0 { *w } else { (lambda * w).exp_m1() / lambda }).collect();
    // dv/dλ = w²·h(λw), h(t) = (t eᵗ − eᵗ + 1)/t², by its series near 0.
    let dv: Vec<f64> = w
        .iter()
        .map(|w| {
            let t = lambda * w;
            let h = if t.abs() < 0.1 {
                let mut term = 1.0;
                let mut total = 0.0;
                // Σ t^(k−2)(k − 1)/k!, k from 2.
                let mut factorial = 1.0;
                for k in 2..20 {
                    factorial *= k as f64;
                    total += term * (k - 1) as f64 / factorial;
                    term *= t;
                }
                total
            } else {
                (t * t.exp() - t.exp_m1()) / (t * t)
            };
            w * w * h
        })
        .collect();
    let m = mean(&v);
    let d: Vec<f64> = v.iter().map(|v| v - m).collect();
    let m2 = mean(&d);
    let squares: Vec<f64> = d.iter().map(|d| (d - m2) * (d - m2)).collect();
    let cross: Vec<f64> = d.iter().zip(&dv).map(|(d, dv)| (d - m2) * dv).collect();
    (total(&squares) / v.len() as f64, total(&cross))
}

/// The same variance by plain sums, for the grid.
fn quick_box_cox_variance(w: &[f64], lambda: f64) -> f64 {
    let n = w.len() as f64;
    let of = |w: &f64| if lambda == 0.0 { *w } else { (lambda * w).exp_m1() / lambda };
    let (mut sum, mut squares) = (0.0, 0.0);
    // About the first value, so a spread small against the values keeps its digits.
    let first = w.first().map_or(0.0, of);
    for v in w {
        let d = of(v) - first;
        sum += d;
        squares += d * d;
    }
    (squares - sum * sum / n) / n
}

/// χ²₁(0.95)/2, the drop in the log-likelihood at the 95% interval's ends.
const HALF_CHI: f64 = 1.920_729_410_347_062;

fn box_cox(input: &CapabilityMoreInput) -> Result<Value, EngineError> {
    let x = present(&input.values)?;
    check_limits(input.lsl, input.usl, false)?;
    if x.len() < 3 {
        return Err(err("The transformation needs at least three values."));
    }
    if x.iter().any(|v| *v <= 0.0) || input.lsl.is_some_and(|v| v <= 0.0) || input.usl.is_some_and(|v| v <= 0.0) {
        return Err(err("The Box-Cox transformation takes values and limits above 0."));
    }
    let n = x.len() as f64;
    let ln: Vec<f64> = x.iter().map(|v| v.ln()).collect();
    let lm0 = mean(&ln);
    let d0: Vec<f64> = ln.iter().map(|v| v - lm0).collect();
    let lm = lm0 + mean(&d0);
    let w: Vec<f64> = ln.iter().map(|v| v - lm).collect();
    if w.iter().all(|w| *w == 0.0) {
        return Err(err("The values do not vary, so no λ can be chosen."));
    }
    let var = |l: f64| box_cox_variance(&w, l).0;
    // ℓ(λ) − ℓ(λ̂) = −(n/2) ln(V(λ)/V(λ̂)).
    let grid: Vec<f64> = (-500..=500).map(|i| i as f64 / 100.0).collect();
    // The grid's variances by plain sums, thirty times quicker on 50,000 values than the exact ones,
    // which then settle the least among the nearest places.
    let values: Vec<f64> = grid.iter().map(|l| quick_box_cox_variance(&w, *l)).collect();
    let mut near = 0;
    for i in 1..grid.len() {
        if values[i] < values[near] {
            near = i;
        }
    }
    let places = near.saturating_sub(3)..=(near + 3).min(grid.len() - 1);
    let mut best = *places.start();
    let mut least = var(grid[best]);
    for i in places.skip(1) {
        let v = var(grid[i]);
        if v < least {
            (best, least) = (i, v);
        }
    }
    let score = |l: f64| box_cox_variance(&w, l).1;
    let lambda = if best == 0 || best == grid.len() - 1 {
        grid[best]
    } else {
        let (a, b) = (grid[best - 1], grid[best + 1]);
        if score(a) < 0.0 && score(b) > 0.0 {
            brentq(score, a, b, 1e-300, 4.0 * f64::EPSILON, 200).map_err(|_| err("No λ maximizes the likelihood."))?.root
        } else {
            grid[best]
        }
    };
    let top = var(lambda);
    let drop = |l: f64| -0.5 * n * (var(l) / top).ln();
    let cut = |l: f64| drop(l) + HALF_CHI;
    let lower = if cut(-5.0) < 0.0 {
        Some(brentq(cut, -5.0, lambda, 1e-300, 4.0 * f64::EPSILON, 200).map(|r| r.root).ok()).flatten()
    } else {
        None
    };
    let upper =
        if cut(5.0) < 0.0 { Some(brentq(cut, lambda, 5.0, 1e-300, 4.0 * f64::EPSILON, 200).map(|r| r.root).ok()).flatten() } else { None };
    let used = match input.lambda_choice.as_deref().unwrap_or("rounded") {
        "optimal" => lambda,
        "given" => match input.lambda {
            Some(l) if (-5.0..=5.0).contains(&l) => l,
            _ => return Err(err("Give a λ between −5 and 5.")),
        },
        _ => (lambda * 2.0).round_ties_even() / 2.0,
    };
    let transform = |v: f64| if used == 0.0 { v.ln() } else { v.powf(used) };
    let y: Vec<f64> = x.iter().map(|v| transform(*v)).collect();
    // ln 1 = 0 is a value like any other; a power of 0 has underflowed.
    if y.iter().any(|v| !v.is_finite() || (*v == 0.0 && used != 0.0)) {
        return Err(err("This λ takes the values out of the range of numbers; choose a λ nearer 0."));
    }
    let m = mean(&y);
    let s = sd(&y);
    let mut sorted = y.clone();
    sort_floats(&mut sorted);
    let a2 = anderson_darling(&sorted, m, s);
    let (pv, bound) = anderson_darling_p(a2, sorted.len());
    let (tl, tu) = (input.lsl.map(transform), input.usl.map(transform));
    // A negative λ reverses the order, so the lower limit's side is above the mean.
    let sign = if used < 0.0 { -1.0 } else { 1.0 };
    let indices = sides((tl.map(|t| sign * (m - t)), tu.map(|t| sign * (t - m))), s);
    let curve: Vec<[f64; 2]> = (-20..=30).map(|k| [k as f64 / 10.0, drop(k as f64 / 10.0)]).collect();
    let mut original = x.clone();
    sort_floats(&mut original);
    let (tlo, thi) = match (tl, tu) {
        (Some(a), Some(b)) if a > b => (Some(b), Some(a)),
        pair => pair,
    };
    Ok(json!({
        "n": x.len(), "lambda": lambda, "lower": lower, "upper": upper, "used": used, "mean": m, "sd": s,
        "ad": a2, "adP": { "value": pv, "bound": bound }, "curve": curve, "tl": tl, "tu": tu,
        "ppl": indices["lower"], "ppu": indices["upper"], "pp": indices["spread"], "ppk": indices["k"],
        "below": indices["below"], "above": indices["above"],
        "bins": bars(&original, input.lsl, input.usl), "transformedBins": bars(&sorted, tlo, thi),
    }))
}

// ---- Between/within and batch ----

/// The subgroups or batches with their values, shifted by the first value so values far from 0
/// keep the digits that differ; and that first value.
fn groups_of(input: &CapabilityMoreInput) -> Result<(Vec<Vec<f64>>, f64), EngineError> {
    let mut count = 0;
    let mut groups = Vec::new();
    for g in &input.subgroups {
        let values = present(g)?;
        count += values.len();
        if !values.is_empty() {
            groups.push(values);
        }
    }
    if count > MOST_VALUES {
        return Err(err("The analysis takes at most 1,000,000 values."));
    }
    let origin = groups.first().and_then(|g: &Vec<f64>| g.first()).copied().unwrap_or(0.0);
    Ok((groups.into_iter().map(|g| g.into_iter().map(|v| v - origin).collect()).collect(), origin))
}

fn offsets(origin: f64, shifted_mean: f64, lsl: Option<f64>, usl: Option<f64>) -> (Option<f64>, Option<f64>) {
    (lsl.map(|l| (origin - l) + shifted_mean), usl.map(|u| (u - origin) - shifted_mean))
}

fn between_within(input: &CapabilityMoreInput) -> Result<Value, EngineError> {
    check_limits(input.lsl, input.usl, true)?;
    let (groups, origin) = groups_of(input)?;
    if groups.len() < 2 {
        return Err(err("Between/within capability needs at least two subgroups."));
    }
    if !groups.iter().any(|g| g.len() >= 2) {
        return Err(err("At least one subgroup needs two or more values to show the variation within."));
    }
    let method = input.method.as_deref().unwrap_or("pooled");
    let unbiased = input.unbiased.unwrap_or(true);
    let usable: Vec<Vec<f64>> = groups.iter().filter(|g| g.len() >= 2).cloned().collect();
    let within = match method {
        "rbar" | "sbar" => within_sigma(&usable, method)?,
        _ if unbiased => within_sigma(&usable, "pooled")?,
        _ => {
            let dof: usize = usable.iter().map(|g| g.len() - 1).sum();
            let ss: Vec<f64> = usable
                .iter()
                .map(|g| {
                    let m = mean(g);
                    let sq: Vec<f64> = g.iter().map(|v| (v - m) * (v - m)).collect();
                    total(&sq)
                })
                .collect();
            (total(&ss) / dof as f64).sqrt()
        }
    };
    let means: Vec<f64> = groups.iter().map(|g| mean(g)).collect();
    // Moving ranges of consecutive subgroups only: an empty subgroup breaks the sequence, as on the
    // I-MR-R/S chart.
    let kept: Vec<usize> = input.subgroups.iter().enumerate().filter(|(_, g)| g.iter().any(Option::is_some)).map(|(i, _)| i).collect();
    let ranges: Vec<f64> =
        means.windows(2).zip(kept.windows(2)).filter(|(_, k)| k[1] == k[0] + 1).map(|(p, _)| (p[1] - p[0]).abs()).collect();
    if ranges.is_empty() {
        return Err(err("Between/within capability needs at least two subgroups in a row."));
    }
    let of_means = mean(&ranges) / std::f64::consts::FRAC_2_SQRT_PI;
    let inverse: Vec<f64> = groups.iter().map(|g| 1.0 / g.len() as f64).collect();
    let between2 = of_means * of_means - within * within * mean(&inverse);
    let between = if between2 > 0.0 { between2.sqrt() } else { 0.0 };
    let bw = between.hypot(within);
    let all: Vec<f64> = groups.iter().flatten().copied().collect();
    let m = mean(&all);
    let overall = sd(&all);
    let off = offsets(origin, m, input.lsl, input.usl);
    let observed = |above: bool| {
        all.iter()
            .filter(|v| {
                let v = origin + **v;
                if above { input.usl.is_some_and(|u| v > u) } else { input.lsl.is_some_and(|l| v < l) }
            })
            .count()
    };
    let mut sorted: Vec<f64> = all.iter().map(|v| origin + v).collect();
    sort_floats(&mut sorted);
    let shown: Vec<f64> = means.iter().map(|v| origin + v).collect();
    Ok(json!({
        "mean": origin + m, "within": within, "means": of_means, "between": between, "bw": bw, "overall": overall,
        "w": sides(off, within), "b": sides(off, bw), "o": sides(off, overall),
        "observedBelow": observed(false), "observedAbove": observed(true),
        "subgroupMeans": shown, "subgroups": groups.len(), "n": all.len(),
        "bins": bars(&sorted, input.lsl, input.usl),
    }))
}

fn batch(input: &CapabilityMoreInput) -> Result<Value, EngineError> {
    check_limits(input.lsl, input.usl, true)?;
    let (groups, origin) = groups_of(input)?;
    let k = groups.len();
    if k < 2 {
        return Err(err("Batch capability needs at least two batches."));
    }
    let all: Vec<f64> = groups.iter().flatten().copied().collect();
    let count = all.len();
    if count <= k {
        return Err(err("At least one batch needs two or more values to show the variation within."));
    }
    let gm = mean(&all);
    let means: Vec<f64> = groups.iter().map(|g| mean(g)).collect();
    let ssb_terms: Vec<f64> = groups.iter().zip(&means).map(|(g, m)| g.len() as f64 * (m - gm) * (m - gm)).collect();
    let ssw_terms: Vec<f64> = groups.iter().zip(&means).flat_map(|(g, m)| g.iter().map(move |v| (v - m) * (v - m))).collect();
    let (ssb, ssw) = (total(&ssb_terms), total(&ssw_terms));
    let (df_b, df_w) = ((k - 1) as f64, (count - k) as f64);
    let (msb, msw) = (ssb / df_b, ssw / df_w);
    if msw.is_nan() || msw <= 0.0 {
        return Err(err("The values within every batch are equal, so the variation within cannot be estimated."));
    }
    let squares: Vec<f64> = groups.iter().map(|g| (g.len() * g.len()) as f64).collect();
    let n0 = (count as f64 - total(&squares) / count as f64) / df_b;
    let between2 = (msb - msw) / n0;
    let between = if between2 > 0.0 { between2.sqrt() } else { 0.0 };
    let within = msw.sqrt();
    let total_sd = between.hypot(within);
    let f = msb / msw;
    let p = beta_inc(df_w / 2.0, df_b / 2.0, df_w / (df_w + df_b * f), df_b * f / (df_w + df_b * f), false);
    let each: Vec<Value> = groups
        .iter()
        .zip(&means)
        .map(|(g, m)| {
            let s = sides(offsets(origin, *m, input.lsl, input.usl), within);
            let out = s["below"].as_f64().unwrap_or(0.0) + s["above"].as_f64().unwrap_or(0.0);
            json!({ "mean": origin + m, "sd": if g.len() > 1 { Some(sd(g)) } else { None }, "n": g.len(), "k": s["k"], "out": out })
        })
        .collect();
    let off = offsets(origin, gm, input.lsl, input.usl);
    Ok(json!({
        "mean": origin + gm, "ssb": ssb, "ssw": ssw, "msb": msb, "msw": msw, "f": f, "p": p, "n0": n0,
        "within": within, "between": between, "total": total_sd,
        "w": sides(off, within), "t": sides(off, total_sd), "batches": each, "n": count,
    }))
}

// ---- Binomial and Poisson ----

fn counts_of(input: &CapabilityMoreInput, whole: bool) -> Result<(), EngineError> {
    if input.counts.is_empty() || input.counts.len() != input.sizes.len() {
        return Err(err("Give a count and a size for each sample."));
    }
    if input.counts.len() > MOST_VALUES {
        return Err(err("The analysis takes at most 1,000,000 samples."));
    }
    for (c, n) in input.counts.iter().zip(&input.sizes) {
        if !(c.is_finite() && *c >= 0.0 && c.fract() == 0.0) {
            return Err(err("The counts are whole numbers, 0 or more."));
        }
        if !(n.is_finite() && *n > 0.0) || (whole && n.fract() != 0.0) {
            return Err(err(if whole { "The sample sizes are whole numbers above 0." } else { "The units inspected are above 0." }));
        }
        if whole && c > n {
            return Err(err("A sample has more defectives than items."));
        }
    }
    let confidence = input.confidence.unwrap_or(0.95);
    if !(confidence > 0.0 && confidence < 1.0) {
        return Err(err("The confidence level is between 0 and 1."));
    }
    Ok(())
}

fn cumulative(counts: &[f64], sizes: &[f64]) -> Vec<f64> {
    // Running sums, each with Neumaier's compensation.
    let add = |(sum, carry): (f64, f64), x: f64| {
        let t = sum + x;
        (t, carry + if sum.abs() >= x.abs() { (sum - t) + x } else { (x - t) + sum })
    };
    let (mut c, mut n) = ((0.0, 0.0), (0.0, 0.0));
    counts
        .iter()
        .zip(sizes)
        .map(|(ci, ni)| {
            c = add(c, *ci);
            n = add(n, *ni);
            (c.0 + c.1) / (n.0 + n.1)
        })
        .collect()
}

fn binomial(input: &CapabilityMoreInput) -> Result<Value, EngineError> {
    counts_of(input, true)?;
    let (d, n) = (total(&input.counts), total(&input.sizes));
    let p = d / n;
    let a = (1.0 - input.confidence.unwrap_or(0.95)) / 2.0;
    let lower = if d == 0.0 { 0.0 } else { beta_inc_inv(a, d, n - d + 1.0, false).0 };
    let upper = if d == n { 1.0 } else { beta_inc_inv(a, d + 1.0, n - d, true).0 };
    let z = |q: f64| if q > 0.0 && q < 1.0 { Some(-normal_inv_cdf(q)) } else { None };
    let limits: Vec<[f64; 2]> = input
        .sizes
        .iter()
        .map(|ni| {
            let h = 3.0 * (p * (1.0 - p) / ni).sqrt();
            [(p - h).max(0.0), (p + h).min(1.0)]
        })
        .collect();
    let points: Vec<f64> = input.counts.iter().zip(&input.sizes).map(|(c, n)| c / n).collect();
    Ok(json!({
        "p": p, "lower": lower, "upper": upper, "z": z(p), "zLower": z(upper), "zUpper": z(lower),
        "limits": limits, "cumulative": cumulative(&input.counts, &input.sizes), "points": points,
        "defectives": d, "total": n, "samples": input.counts.len(),
    }))
}

fn poisson(input: &CapabilityMoreInput) -> Result<Value, EngineError> {
    counts_of(input, false)?;
    let (c, n) = (total(&input.counts), total(&input.sizes));
    // Past 10¹⁵ defects the exact interval's incomplete gamma inverse takes seconds (M4 review 9).
    if c > 1e15 {
        return Err(EngineError::new("The defects add up to more than 1,000,000,000,000,000, too many to work with."));
    }
    let u = c / n;
    let a = (1.0 - input.confidence.unwrap_or(0.95)) / 2.0;
    let lower = if c == 0.0 { 0.0 } else { gamma_inc_inv(a, c, false) / n };
    let upper = gamma_inc_inv(a, c + 1.0, true) / n;
    let limits: Vec<[f64; 2]> = input
        .sizes
        .iter()
        .map(|ni| {
            let h = 3.0 * (u / ni).sqrt();
            [(u - h).max(0.0), u + h]
        })
        .collect();
    let points: Vec<f64> = input.counts.iter().zip(&input.sizes).map(|(c, n)| c / n).collect();
    let mut out = json!({
        "dpu": u, "lower": lower, "upper": upper, "yield": (-u).exp(), "yieldLower": (-upper).exp(), "yieldUpper": (-lower).exp(),
        "limits": limits, "cumulative": cumulative(&input.counts, &input.sizes), "points": points,
        "defects": c, "total": n, "samples": input.counts.len(),
    });
    if let Some(o) = input.opportunities {
        if !(o.is_finite() && o > 0.0) {
            return Err(err("The opportunities for a defect on each unit are above 0."));
        }
        merge(&mut out, json!({ "dpmo": u / o * 1e6, "dpmoLower": lower / o * 1e6, "dpmoUpper": upper / o * 1e6 }));
    }
    Ok(out)
}

pub fn capability_more(input: &CapabilityMoreInput) -> Result<Value, EngineError> {
    let mut out = match input.analysis.as_str() {
        "nonnormal" => nonnormal(input)?,
        "nonparametric" => nonparametric(input)?,
        "box-cox" => box_cox(input)?,
        "between-within" => between_within(input)?,
        "batch" => batch(input)?,
        "binomial" => binomial(input)?,
        "poisson" => poisson(input)?,
        _ => return Err(err("The input is not what this command takes.")),
    };
    merge(&mut out, json!({ "analysis": input.analysis, "lsl": input.lsl, "usl": input.usl }));
    Ok(out)
}
