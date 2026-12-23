//! Tolerance intervals and acceptance sampling (P8e).
//!
//! - Tolerance intervals: for each sample (or a summary n, x̄, s), at a confidence γ and a coverage
//!   P, the normal method's x̄ ± k₂s with Odeh, Chou and Owen's exact factor, or a bound x̄ ∓ k₁s
//!   from the noncentral t (`statlab-core`'s `tolerance.rs`), and the nonparametric method's order
//!   statistics: two-sided x₍ᵣ₎ to x₍ₙ₊₁₋ᵣ₎ with the largest r ≥ 1 whose chance of covering P
//!   reaches γ (else the smallest and largest values), a bound x₍ᵣ₎ or x₍ₙ₊₁₋ᵣ₎ likewise, each
//!   with the confidence it achieves; and the Anderson-Darling test of normality.
//! - Acceptance sampling by attributes: Pa(p) = P(D ≤ c) for D binomial (n, p), hypergeometric
//!   (n of a lot of N holding round(pN) defectives) or Poisson (np); a plan from the AQL, RQL, α
//!   and β (for c = 0, 1, … the smallest n with Pa(RQL) ≤ β, the first with Pa(AQL) ≥ 1 − α) or
//!   the plans given; with a lot size, the AOQ p·Pa·(N − n)/N, its largest value the AOQL, and the
//!   ATI n + (1 − Pa)(N − n); and the OC, AOQ and ATI curves.
//! - By variables against one limit, with σ known or not: n = ((z_α + z_β)/(z_AQL − z_RQL))²,
//!   times 1 + k²/2 when σ is estimated, k = (z_AQL z_β + z_RQL z_α)/(z_α + z_β), and
//!   Pa(p) = Φ(√n′ (z_p − k)), n′ = n or n/(1 + k²/2).
//!
//! Reference values: scripts/references/toleranceSampling.py, into
//! src/analyses/references/tolerance-sampling.json.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::incomplete::{beta_inc, gamma_inc};
use statlab_core::noncentral::nct_sf;
use statlab_core::pymath::normal_inv_cdf;
use statlab_core::roots::brentq;
use statlab_core::scipy::{binomial_pmf, hypergeometric_pmf, ndtr, poisson_pmf};
use statlab_core::sum::{fsum, sort_floats};
use statlab_core::tolerance::{fewest_spacings, one_sided_factor, spacings_coverage, two_sided_factor};

use crate::EngineError;
use crate::normality::{anderson_darling, anderson_darling_p};
use crate::parts::histogram;

/// The most values a sample takes.
pub const MOST_VALUES: usize = 1_000_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToleranceInput {
    /// Each sample's values, with its name.
    #[serde(default)]
    pub samples: Vec<Vec<Option<f64>>>,
    #[serde(default)]
    pub names: Vec<String>,
    /// A summary in place of the samples.
    #[serde(default)]
    pub n: Option<f64>,
    #[serde(default)]
    pub mean: Option<f64>,
    #[serde(default)]
    pub sd: Option<f64>,
    pub coverage: f64,
    pub confidence: f64,
    /// "two-sided", "lower" or "upper".
    pub interval: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SamplingInput {
    /// "attributes" or "variables".
    pub kind: String,
    /// "create" or "compare".
    pub mode: String,
    /// Attributes: "binomial", "hypergeometric" or "poisson".
    #[serde(default)]
    pub distribution: Option<String>,
    /// Variables: "known" or "unknown".
    #[serde(default)]
    pub sigma: Option<String>,
    pub aql: f64,
    pub rql: f64,
    #[serde(default = "default_alpha")]
    pub alpha: f64,
    #[serde(default = "default_beta")]
    pub beta: f64,
    #[serde(default)]
    pub lot: Option<f64>,
    /// The plans to compare: (n, c) by attributes, (n, k) by variables.
    #[serde(default)]
    pub plans: Vec<[f64; 2]>,
}

fn default_alpha() -> f64 {
    0.05
}

fn default_beta() -> f64 {
    0.10
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

fn total(values: &[f64]) -> f64 {
    fsum(values.iter().copied())
}

/// The mean and the sample standard deviation, from the deviations about the first value, so
/// values a billion off keep the digits that differ.
fn moments(values: &[f64]) -> (f64, f64) {
    let origin = values[0];
    let d: Vec<f64> = values.iter().map(|v| v - origin).collect();
    let n = d.len() as f64;
    let m = total(&d) / n;
    let squares: Vec<f64> = d.iter().map(|v| (v - m) * (v - m)).collect();
    (origin + m, (total(&squares) / (n - 1.0)).sqrt())
}

/// The normal method's factor: k₂, or k₁ for a bound.
fn normal_factor(n: f64, coverage: f64, confidence: f64, two_sided: bool) -> f64 {
    let (q, a) = (1.0 - coverage, 1.0 - confidence);
    if two_sided { two_sided_factor(n, q, a) } else { one_sided_factor(n, q, a) / n.sqrt() }
}

pub fn tolerance(input: &ToleranceInput) -> Result<Value, EngineError> {
    let (coverage, confidence) = (input.coverage, input.confidence);
    // Below 1% the factor's solve crawls, and no one asks an interval to cover so little.
    if !(0.01..1.0).contains(&coverage) {
        return Err(err("The percentage of the population to cover is at least 1 and below 100."));
    }
    if !(confidence > 0.0 && confidence < 1.0) {
        return Err(err("The confidence level is between 0 and 100."));
    }
    let two_sided = match input.interval.as_str() {
        "two-sided" => true,
        "lower" | "upper" => false,
        _ => return Err(err("The input is not what this command takes.")),
    };
    let (lower_side, upper_side) = (input.interval != "upper", input.interval != "lower");
    let mut rows = Vec::new();
    if input.samples.is_empty() {
        let (Some(n), Some(mean), Some(sd)) = (input.n, input.mean, input.sd) else {
            return Err(err("Give the samples, or the sample size, mean and standard deviation."));
        };
        if !(n >= 2.0 && n.fract() == 0.0 && n <= MOST_VALUES as f64) {
            return Err(err("The sample size is a whole number of at least 2."));
        }
        if !(mean.is_finite() && sd.is_finite() && sd >= 0.0) {
            return Err(err("The standard deviation is 0 or more."));
        }
        let k = normal_factor(n, coverage, confidence, two_sided);
        rows.push(json!({
            "name": Value::Null, "n": n, "mean": mean, "sd": sd, "k": k,
            "lower": if lower_side { json!(mean - k * sd) } else { Value::Null },
            "upper": if upper_side { json!(mean + k * sd) } else { Value::Null },
        }));
        return Ok(json!({ "samples": rows, "coverage": coverage, "confidence": confidence, "interval": input.interval }));
    }
    for (index, sample) in input.samples.iter().enumerate() {
        let name = input.names.get(index).cloned().unwrap_or_default();
        let mut values: Vec<f64> = sample.iter().flatten().copied().collect();
        if values.iter().any(|v| !v.is_finite()) {
            return Err(err("Every value is a finite number."));
        }
        if values.len() < 2 {
            return Err(err(&format!("{name} needs at least 2 values.")));
        }
        if values.len() > MOST_VALUES {
            return Err(err("A sample takes at most 1,000,000 values."));
        }
        sort_floats(&mut values);
        let count = values.len();
        let n = count as f64;
        let (mean, sd) = moments(&values);
        let k = normal_factor(n, coverage, confidence, two_sided);
        // The nonparametric method: the fewest spacings that reach γ, and the order statistics.
        let (j, reached) = fewest_spacings(n, 1.0 - coverage, 1.0 - confidence, n + 1.0);
        let (rank, achieved) = if two_sided {
            let r = if reached { ((n + 1.0 - j) / 2.0).floor().max(1.0) } else { 1.0 };
            (r, spacings_coverage(n + 1.0 - 2.0 * r, n, 1.0 - coverage, true))
        } else {
            let r = if reached { (n + 1.0 - j).max(1.0) } else { 1.0 };
            (r, spacings_coverage(n + 1.0 - r, n, 1.0 - coverage, true))
        };
        let r = rank as usize;
        let spread = values[count - 1] - values[0];
        let (ad, ad_p) = if sd > 0.0 && spread > 0.0 {
            let a2 = anderson_darling(&values, mean, sd);
            let (pv, bound) = anderson_darling_p(a2, count);
            (json!(a2), json!({ "value": pv, "bound": bound }))
        } else {
            (Value::Null, Value::Null)
        };
        let bins = histogram(&values, 0.0)?;
        rows.push(json!({
            "name": name, "n": n, "mean": mean, "sd": sd, "k": k,
            "lower": if lower_side { json!(mean - k * sd) } else { Value::Null },
            "upper": if upper_side { json!(mean + k * sd) } else { Value::Null },
            "nonparametric": {
                "lower": if lower_side { json!(values[r - 1]) } else { Value::Null },
                "upper": if upper_side { json!(values[count - r]) } else { Value::Null },
                "rank": rank, "achieved": achieved, "reached": achieved >= confidence,
            },
            "ad": ad, "adP": ad_p,
            "histogram": { "edges": bins.edges, "counts": bins.counts },
        }));
    }
    Ok(json!({ "samples": rows, "coverage": coverage, "confidence": confidence, "interval": input.interval }))
}

/// The defectives a lot of N holds at a fraction p: round(pN).
fn lot_defectives(p: f64, lot: f64) -> f64 {
    (p * lot + 0.5).floor()
}

/// Pa(p) = P(D ≤ c) for a sample of n.
fn pa_attributes(distribution: &str, n: f64, c: f64, p: f64, lot: f64) -> f64 {
    if p <= 0.0 || c >= n && distribution != "poisson" {
        return 1.0;
    }
    match distribution {
        "poisson" => gamma_inc(c + 1.0, n * p, true),
        "hypergeometric" => {
            let defectives = lot_defectives(p, lot);
            // Pa = P(d ≤ c), summed from the mode's side of c both ways with the ratios of
            // neighbouring terms, until they fall away: a plan of thousands of items takes a few
            // hundred terms, and a c far above the mode, whose own term underflows, starts at the mode.
            let top = c.min(defectives);
            let floor = (n + defectives - lot).max(0.0);
            if top < floor {
                return 0.0;
            }
            let mode = ((n + 1.0) * (defectives + 1.0) / (lot + 2.0)).floor();
            let start = top.min(mode).max(floor);
            let first = hypergeometric_pmf(start, n, lot - n, defectives);
            let mut terms = vec![first];
            let (mut d, mut term, mut sum) = (start, first, first);
            while d > 0.0 {
                // P(d − 1) = P(d)·d·(N − D − n + d)/((D − d + 1)(n − d + 1)).
                let next = term * d * (lot - defectives - n + d) / ((defectives - d + 1.0) * (n - d + 1.0));
                if next.is_nan() || next <= 0.0 || (next < term && next < sum * 1e-17) {
                    break;
                }
                term = next;
                terms.push(term);
                sum += term;
                d -= 1.0;
            }
            (d, term) = (start, first);
            while d < top {
                // P(d + 1) = P(d)·(D − d)(n − d)/((d + 1)(N − D − n + d + 1)).
                let next = term * (defectives - d) * (n - d) / ((d + 1.0) * (lot - defectives - n + d + 1.0));
                if next.is_nan() || next <= 0.0 || (next < term && next < sum * 1e-17) {
                    break;
                }
                term = next;
                terms.push(term);
                sum += term;
                d += 1.0;
            }
            total(&terms).min(1.0)
        }
        _ if p >= 1.0 => 0.0,
        _ => beta_inc(n - c, c + 1.0, 1.0 - p, p, false),
    }
}

/// The smallest n with Pa(RQL) ≤ β for an acceptance number c, if any (at most the lot for the
/// hypergeometric).
fn smallest_n(distribution: &str, c: f64, rql: f64, beta: f64, lot: f64) -> Option<f64> {
    let limit = if distribution == "hypergeometric" { lot } else { 1e9 };
    let (mut lo, mut hi) = (c, c + 1.0);
    while pa_attributes(distribution, hi, c, rql, lot) > beta {
        if hi >= limit {
            return None;
        }
        lo = hi;
        hi = (hi * 2.0).min(limit);
    }
    while hi - lo > 1.0 {
        let mid = ((lo + hi) / 2.0).floor();
        if pa_attributes(distribution, mid, c, rql, lot) <= beta { hi = mid } else { lo = mid }
    }
    Some(hi)
}

/// The largest AOQ, p·Pa(p)·(N − n)/N, and the p where it falls.
fn aoql(distribution: &str, n: f64, c: f64, lot: f64) -> (f64, f64) {
    let share = (lot - n) / lot;
    if distribution == "hypergeometric" {
        let mut best = (0.0, 0.0);
        let mut d = 0.0;
        while d <= lot {
            let p = d / lot;
            let v = p * pa_attributes(distribution, n, c, p, lot) * share;
            if v > best.0 {
                best = (v, p);
            } else if v < best.0 {
                // p·Pa(p) rises to one peak and falls after it.
                break;
            }
            d += 1.0;
        }
        return best;
    }
    // Elsewhere the peak is where d(p·Pa)/dp = Pa(p) − p·n·f(p) = 0, f the binomial probability
    // of c in n − 1 or the Poisson probability of c at np: h falls from 1 at p = 0 through 0 once.
    let h = |p: f64| {
        let density = if distribution == "poisson" { poisson_pmf(c, n * p) } else { binomial_pmf(c, n - 1.0, p) };
        pa_attributes(distribution, n, c, p, lot) - p * n * density
    };
    // A binomial fraction stays below 1, where h(1) = 0 for every c < n − 1 and would be taken for
    // the root: the bracket ends at the largest double below 1, where h < 0 already.
    let below_one = 1.0 - f64::EPSILON / 2.0;
    let mut top = (c + 2.0) / n;
    if distribution == "binomial" {
        top = top.min(below_one);
    }
    while h(top) > 0.0 && top < 1e300 {
        top *= 2.0;
        if distribution == "binomial" && top >= below_one {
            top = below_one;
            break;
        }
    }
    let p = match brentq(h, 0.0, top, 1e-300, 4.0 * f64::EPSILON, 500) {
        Ok(root) => root.root,
        Err(_) => top,
    };
    (p * pa_attributes(distribution, n, c, p, lot) * share, p)
}

/// The z with P(Z > z) = p.
fn z_upper(p: f64) -> f64 {
    -normal_inv_cdf(p)
}

fn check_levels(input: &SamplingInput) -> Result<(), EngineError> {
    let (aql, rql) = (input.aql, input.rql);
    let poisson = input.distribution.as_deref() == Some("poisson") && input.kind == "attributes";
    if !(aql > 0.0 && aql.is_finite() && rql.is_finite() && rql > aql && (poisson || rql < 1.0)) {
        return Err(err("The AQL is above 0 and below the RQL, and the RQL below 100%."));
    }
    if !(input.alpha > 0.0 && input.alpha < 0.5 && input.beta > 0.0 && input.beta < 0.5) {
        return Err(err("The producer's and consumer's risks are between 0 and 0.5."));
    }
    Ok(())
}

/// The curves: the fractions from 0 to past the RQL.
fn grid(rql: f64, poisson: bool) -> Vec<f64> {
    let top = if poisson { 2.0 * rql } else { (2.0 * rql).min(1.0) };
    (0..=100).map(|i| top * i as f64 / 100.0).collect()
}

fn attributes(input: &SamplingInput) -> Result<Value, EngineError> {
    let distribution = input.distribution.as_deref().unwrap_or("binomial");
    if !matches!(distribution, "binomial" | "hypergeometric" | "poisson") {
        return Err(err("The input is not what this command takes."));
    }
    let lot = input.lot;
    if let Some(n) = lot
        && !(n >= 2.0 && n.fract() == 0.0 && n <= 1e7)
    {
        return Err(err("The lot size is a whole number of at least 2."));
    }
    if distribution == "hypergeometric" && lot.is_none() {
        return Err(err("The hypergeometric distribution needs the lot size."));
    }
    let size = lot.unwrap_or(f64::INFINITY);
    let mut plan = Value::Null;
    let plans: Vec<(f64, f64)> = if input.mode == "create" {
        let mut found = None;
        let mut c = 0.0;
        while c < 5000.0 {
            let Some(n) = smallest_n(distribution, c, input.rql, input.beta, size) else { break };
            if pa_attributes(distribution, n, c, input.aql, size) >= 1.0 - input.alpha {
                found = Some((n, c));
                break;
            }
            c += 1.0;
        }
        let Some((n, c)) = found else {
            return Err(err("No plan meets both risks; widen the gap between the AQL and the RQL, or raise a risk."));
        };
        plan = json!({ "n": n, "c": c });
        vec![(n, c)]
    } else {
        if input.plans.is_empty() || input.plans.len() > 10 {
            return Err(err("Give 1 to 10 plans to compare."));
        }
        for [n, c] in &input.plans {
            if !(*n >= 1.0 && n.fract() == 0.0 && *c >= 0.0 && c.fract() == 0.0 && c < n && *n <= 1e9) {
                return Err(err("Each plan is a sample size of 1 or more and an acceptance number below it."));
            }
            if lot.is_some_and(|lot| *n > lot) {
                return Err(err("A sample is no larger than the lot."));
            }
        }
        input.plans.iter().map(|[n, c]| (*n, *c)).collect()
    };
    let ps = grid(input.rql, distribution == "poisson");
    let mut rows = Vec::new();
    for (n, c) in plans {
        let pa = |p: f64| pa_attributes(distribution, n, c, p, size);
        let mut row = json!({ "n": n, "c": c, "paAql": pa(input.aql), "paRql": pa(input.rql) });
        let oc: Vec<f64> = ps.iter().map(|&p| pa(p)).collect();
        row["oc"] = json!(oc);
        if let Some(lot) = lot {
            let at = |p: f64| if distribution == "hypergeometric" { lot_defectives(p, lot) / lot } else { p };
            for (key, p) in [("Aql", input.aql), ("Rql", input.rql)] {
                let a = pa(p);
                row[format!("aoq{key}")] = json!(at(p) * a * (lot - n) / lot);
                row[format!("ati{key}")] = json!(n + (1.0 - a) * (lot - n));
            }
            let (v, p) = aoql(distribution, n, c, lot);
            row["aoql"] = json!(v);
            row["aoqlAt"] = json!(p);
            row["aoq"] = json!(ps.iter().zip(&oc).map(|(&p, a)| at(p) * a * (lot - n) / lot).collect::<Vec<f64>>());
            row["ati"] = json!(oc.iter().map(|a| n + (1.0 - a) * (lot - n)).collect::<Vec<f64>>());
        }
        rows.push(row);
    }
    Ok(json!({ "plan": plan, "plans": rows, "grid": ps, "distribution": distribution }))
}

fn variables(input: &SamplingInput) -> Result<Value, EngineError> {
    let known = match input.sigma.as_deref().unwrap_or("unknown") {
        "known" => true,
        "unknown" => false,
        _ => return Err(err("The input is not what this command takes.")),
    };
    let (za, zb, z1, z2) = (z_upper(input.alpha), z_upper(input.beta), z_upper(input.aql), z_upper(input.rql));
    // With σ known Pa(p) = Φ(√n (z_p − k)); estimated, Pa(p) = P(T′ > k√n) exactly, T′ the
    // noncentral t with n − 1 degrees of freedom and noncentrality z_p√n.
    let pa_of = |n: f64, k: f64, p: f64| {
        if known { ndtr(n.sqrt() * (z_upper(p) - k)) } else { nct_sf(k * n.sqrt(), n - 1.0, z_upper(p) * n.sqrt()) }
    };
    let mut plan = Value::Null;
    let plans: Vec<(f64, f64)> = if input.mode == "create" {
        let mut k = (z1 * zb + z2 * za) / (za + zb);
        let base = ((za + zb) / (z1 - z2)).powi(2);
        // With σ estimated, Wallis's n·(1 + k²/2) is where the search starts.
        let exact = if known { base } else { base * (1.0 + k * k / 2.0) };
        let mut n = (exact * (1.0 - 4.0 * f64::EPSILON)).ceil().max(2.0);
        if !known {
            if n.is_nan() || n > 1e7 {
                return Err(err("These levels are too close for a plan by variables; widen the gap between the AQL and the RQL."));
            }
            let k_accepting = |n: f64| -> Result<f64, EngineError> {
                // The k with Pa(AQL) = 1 − α, Pa falling in k.
                let g = |k: f64| pa_of(n, k, input.aql) - (1.0 - input.alpha);
                let (mut lo, mut hi, mut step) = (z1 - 1.0, z1 + 1.0, 1.0);
                while g(lo) < 0.0 && step < 1e6 {
                    lo -= step;
                    step *= 2.0;
                }
                step = 1.0;
                while g(hi) > 0.0 && step < 1e6 {
                    hi += step;
                    step *= 2.0;
                }
                brentq(g, lo, hi, 1e-300, 4.0 * f64::EPSILON, 300)
                    .map(|root| root.root)
                    .map_err(|_| err("No critical distance k was found for this plan."))
            };
            let passes = |n: f64| -> Result<bool, EngineError> { Ok(pa_of(n, k_accepting(n)?, input.rql) <= input.beta) };
            if passes(n)? {
                while n > 2.0 && passes(n - 1.0)? {
                    n -= 1.0;
                }
            } else {
                while !passes(n)? {
                    n += 1.0;
                    if n > 1e7 {
                        return Err(err("These levels are too close for a plan by variables; widen the gap between the AQL and the RQL."));
                    }
                }
            }
            k = k_accepting(n)?;
        }
        plan = json!({ "n": n, "k": k, "exact": exact });
        vec![(n, k)]
    } else {
        if input.plans.is_empty() || input.plans.len() > 10 {
            return Err(err("Give 1 to 10 plans to compare."));
        }
        for [n, k] in &input.plans {
            if !(*n >= 2.0 && n.fract() == 0.0 && *n <= 1e9 && k.is_finite()) {
                return Err(err("Each plan is a sample size of 2 or more and a critical distance k."));
            }
        }
        input.plans.iter().map(|[n, k]| (*n, *k)).collect()
    };
    let ps: Vec<f64> = grid(input.rql, false).into_iter().skip(1).collect();
    let mut rows = Vec::new();
    for (n, k) in plans {
        let pa = |p: f64| pa_of(n, k, p);
        let oc: Vec<f64> = ps.iter().map(|&p| pa(p)).collect();
        rows.push(json!({ "n": n, "k": k, "paAql": pa(input.aql), "paRql": pa(input.rql), "oc": oc }));
    }
    Ok(json!({ "plan": plan, "plans": rows, "grid": ps }))
}

pub fn acceptance_sampling(input: &SamplingInput) -> Result<Value, EngineError> {
    if !matches!(input.mode.as_str(), "create" | "compare") {
        return Err(err("The input is not what this command takes."));
    }
    check_levels(input)?;
    let mut out = match input.kind.as_str() {
        "attributes" => attributes(input)?,
        "variables" => variables(input)?,
        _ => return Err(err("The input is not what this command takes.")),
    };
    if let Value::Object(map) = &mut out {
        for (key, value) in [
            ("kind", json!(input.kind)),
            ("mode", json!(input.mode)),
            ("aql", json!(input.aql)),
            ("rql", json!(input.rql)),
            ("alpha", json!(input.alpha)),
            ("beta", json!(input.beta)),
            ("lot", json!(input.lot)),
            ("sigma", json!(input.sigma)),
        ] {
            map.insert(key.to_owned(), value);
        }
    }
    Ok(out)
}
