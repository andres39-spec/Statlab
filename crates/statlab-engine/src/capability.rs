//! Stat › Quality Tools › Capability analysis: the normal capability analysis and the capability
//! summary. A translation of the Python in src/analyses/capabilityPython.ts, line by line: σ within
//! and its degrees of freedom by each method (with c4′ for the mean square successive difference),
//! the indices, the parts per million, Cpm, the confidence intervals (SciPy's `chi2.ppf` from
//! statlab-core's chi-square inverse) and, for the summary, the control charts of
//! `control_charts`, the Anderson-Darling test and the probability plot's points.

use serde::{Deserialize, Serialize};
use statlab_core::constants::{c4, range_constants};
use statlab_core::distributions::chi_square_inv;
use statlab_core::moments::mean_sd;
use statlab_core::pymath::{erfc, normal_inv_cdf};
use statlab_core::quadrature::arange;
use statlab_core::sum::{fsum, np_mean, np_median, np_sum, sort_floats};

use crate::EngineError;
use crate::control_charts::{PanelOutput, StageOutput, squared_deviations, std_ddof1, summary_chart, within_sigma};
use crate::descriptive::present;
use crate::normality::{anderson_darling, anderson_darling_p};
use crate::parts::{Bins, PyDict, histogram, ten_to};

/// How many of the last subgroups the summary lists (`LAST_SUBGROUPS` in capabilityResult.ts).
const LAST_SUBGROUPS: usize = 25;

/// The variables the script starts with: the subgroups in time order (None for a missing value,
/// nan in the script), the decimals that set the narrowest histogram bar, the limits and target
/// (None where there is none), how σ within is estimated, the known mean and σ, the spread in σ,
/// the confidence level and sides, and for the summary its chart and tests as [test, K] pairs.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityInput {
    pub name: String,
    pub subgroups: Vec<Vec<Option<f64>>>,
    pub decimals: u32,
    pub lsl: Option<f64>,
    pub usl: Option<f64>,
    pub target: Option<f64>,
    pub method: String,
    pub unbiased: bool,
    pub historical: Known,
    pub tolerance: f64,
    pub confidence: Option<f64>,
    pub sides: String,
    pub summary: Option<SummaryInput>,
}

/// Known values to use instead of the estimates: the mean for every index, σ for the within ones.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Known {
    pub mean: Option<f64>,
    pub sigma: Option<f64>,
}

/// The summary's control chart ("xbar-r", "xbar-s" or "i-mr") and its tests.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SummaryInput {
    pub chart: String,
    pub tests: Vec<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pair<T> {
    pub within: T,
    pub overall: T,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Indices {
    #[serde(rename = "Cp")]
    pub cp: f64,
    #[serde(rename = "CPL")]
    pub cpl: f64,
    #[serde(rename = "CPU")]
    pub cpu: f64,
    #[serde(rename = "Cpk")]
    pub cpk: f64,
    #[serde(rename = "Pp")]
    pub pp: f64,
    #[serde(rename = "PPL")]
    pub ppl: f64,
    #[serde(rename = "PPU")]
    pub ppu: f64,
    #[serde(rename = "Ppk")]
    pub ppk: f64,
    #[serde(rename = "Cpm")]
    pub cpm: f64,
}

/// Each index's interval, [lower, upper] (upper NaN for a lower bound), or None.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Intervals {
    #[serde(rename = "Cp")]
    pub cp: Option<[f64; 2]>,
    #[serde(rename = "Cpk")]
    pub cpk: Option<[f64; 2]>,
    #[serde(rename = "Pp")]
    pub pp: Option<[f64; 2]>,
    #[serde(rename = "Ppk")]
    pub ppk: Option<[f64; 2]>,
    #[serde(rename = "Cpm")]
    pub cpm: Option<[f64; 2]>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ZValues {
    pub bench: f64,
    pub lsl: f64,
    pub usl: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tails {
    pub below: f64,
    pub above: f64,
    pub total: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ppm {
    pub observed: Tails,
    pub within: Tails,
    pub overall: Tails,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LastSubgroups {
    pub start: usize,
    pub subgroups: Vec<Vec<f64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SummaryOutput {
    pub panels: PyDict<PanelOutput>,
    pub stages: Vec<StageOutput>,
    pub sizes: Option<Vec<f64>>,
    #[serde(rename = "A2")]
    pub a2: f64,
    #[serde(rename = "P")]
    pub p: f64,
    pub bound: Option<&'static str>,
    pub sorted: Vec<f64>,
    pub percent: Vec<f64>,
    pub last: LastSubgroups,
}

/// The script's `result`; NaN (null in JSON) where a number is undefined.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CapabilityOutput {
    #[serde(rename = "N")]
    pub n: usize,
    #[serde(rename = "N*")]
    pub missing: usize,
    pub subgroups: usize,
    pub individuals: bool,
    pub mean: f64,
    pub sigma: Pair<f64>,
    pub dof: Pair<f64>,
    pub indices: Indices,
    pub intervals: Option<Intervals>,
    pub z: Pair<ZValues>,
    pub ppm: Ppm,
    pub bins: Bins,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<SummaryOutput>,
}

/// E[√MSSD]/σ for runs of consecutive values of these lengths, where MSSD is half the mean squared
/// successive difference inside the runs. ½Σd²/m (m differences) is a sum of independent χ²₁ terms
/// weighted by (1 − cos(πk/L))/m, k = 1…L − 1, for each run of length L, and
/// E[√Q] = (1/(2√π)) ∫ (1 − E[e^(−tQ)]) t^(−3/2) dt, integrated here over ln t (c4′(2) = √(2/π)).
fn c4_mssd(runs: &[usize]) -> f64 {
    let mut m = 0;
    for &length in runs {
        m += length - 1;
    }
    let mut weights = Vec::with_capacity(m);
    for &length in runs {
        for k in 1..length {
            weights.push((1.0 - (std::f64::consts::PI * k as f64 / length as f64).cos()) / m as f64);
        }
    }
    if m >= 5000 {
        return c4_mssd_series(&weights);
    }
    let h = 0.05;
    let mut total = 0.0;
    let mut logs = vec![0.0; weights.len()];
    for s in arange(-60.0, 60.0 + h / 2.0, h) {
        // 1 − E[e^(−tQ)], without losing digits when it is small.
        let scale = 2.0 * s.exp();
        for (log, w) in logs.iter_mut().zip(&weights) {
            *log = (scale * w).ln_1p();
        }
        total += -(-0.5 * np_sum(&logs)).exp_m1() * (-s / 2.0).exp();
    }
    h * total / (2.0 * std::f64::consts::PI.sqrt())
}

/// E[√Q] for many differences, from the cumulants κᵣ = 2^(r−1)(r − 1)!·Σwʳ of Q (whose mean Σw is 1):
/// √(1 + X) expanded to X⁶, with every term of order m⁻³ or larger. From 5000 differences on the
/// next terms are below 1e-16 and the integral's 2,400 nodes times m logarithms took seconds (10 s
/// at a million values); the two agree within 5e-14, the integral's own step error.
fn c4_mssd_series(weights: &[f64]) -> f64 {
    let power = |r: i32| fsum(weights.iter().map(|w| w.powi(r)));
    let (k2, k3, k4) = (2.0 * power(2), 8.0 * power(3), 48.0 * power(4));
    1.0 - k2 / 8.0 + k3 / 16.0 - 5.0 * (k4 + 3.0 * k2 * k2) / 128.0 + 70.0 * k2 * k3 / 256.0 - 315.0 * k2 * k2 * k2 / 1024.0
}

/// The factor f(n) in the degrees of freedom of Sbar, ν = f(n)·k·(n − 1).
fn sbar_factor(n: f64) -> f64 {
    match n as i64 {
        2 => 0.88,
        3 => 0.92,
        4 => 0.94,
        5 => 0.95,
        6 | 7 => 0.96,
        8 | 9 => 0.97,
        n if n <= 17 => 0.98,
        n if n <= 64 => 0.99,
        _ => 1.0,
    }
}

/// σ within, by `method`, and its degrees of freedom ν for the confidence intervals. `groups`
/// holds each subgroup's values; `values`, for single values, the values in time order with NaN
/// where one is missing. A moving range or successive difference needs both of its values.
fn sigma_within_and_dof(groups: &[Vec<f64>], values: &[f64], method: &str, unbiased: bool) -> Result<(f64, f64), EngineError> {
    if method == "pooled" || method == "rbar" || method == "sbar" {
        let mut usable = Vec::new();
        let mut size = 0;
        for g in groups {
            if g.len() >= 2 {
                size += g.len();
                usable.push(g.clone());
            }
        }
        if usable.is_empty() {
            return Ok((f64::NAN, f64::NAN));
        }
        let k = usable.len() as f64;
        let n_bar = size as f64 / k;
        if method == "rbar" {
            return Ok((within_sigma(&usable, "rbar")?, 0.9 * k * (n_bar - 1.0)));
        }
        if method == "sbar" {
            // Python's round, half to even.
            let factor = sbar_factor(n_bar.round_ties_even());
            let sigma = if unbiased {
                within_sigma(&usable, "sbar")?
            } else {
                let sds: Vec<f64> = usable.iter().map(|g| std_ddof1(g)).collect();
                np_mean(&sds)
            };
            return Ok((sigma, factor * k * (n_bar - 1.0)));
        }
        // Python's sum of the groups' sums of squares, one after another from 0.
        let (mut dof, mut total) = (0, 0.0);
        for g in &usable {
            dof += g.len() - 1;
            total += squared_deviations(g, np_mean(g));
        }
        let pooled = (total / dof as f64).sqrt();
        return Ok((if unbiased { pooled / c4((dof + 1) as f64) } else { pooled }, dof as f64));
    }
    let mut differences = Vec::new();
    for pair in values.windows(2) {
        let d = pair[1] - pair[0];
        if !d.is_nan() {
            differences.push(d);
        }
    }
    if differences.is_empty() {
        return Ok((f64::NAN, f64::NAN));
    }
    let count = differences.len() as f64;
    let mut ranges: Vec<f64> = differences.iter().map(|d| d.abs()).collect();
    if method == "average-mr" {
        return Ok((np_mean(&ranges) / range_constants(2).0, count));
    }
    if method == "median-mr" {
        // d4(2), the median range of 2 standard normal values: √2·Φ⁻¹(0.75) = 0.953873…
        sort_floats(&mut ranges);
        return Ok((np_median(&ranges) / (std::f64::consts::SQRT_2 * normal_inv_cdf(0.75)), count));
    }
    let squares: Vec<f64> = differences.iter().map(|d| d * d).collect();
    let root = (np_sum(&squares) / (2.0 * count)).sqrt();
    if !unbiased {
        return Ok((root, count));
    }
    let (mut runs, mut length) = (Vec::new(), 0);
    for present in values.iter().map(|v| !v.is_nan()).chain([false]) {
        if present {
            length += 1;
            continue;
        }
        if length >= 2 {
            runs.push(length);
        }
        length = 0;
    }
    Ok((root / c4_mssd(&runs), count))
}

/// P(Z > z) for a standard normal Z, accurate far out in the tail.
fn tail(z: f64) -> f64 {
    0.5 * erfc(z / std::f64::consts::SQRT_2)
}

/// The indices, parts per million and Z values from one estimate of σ.
struct Capability {
    spread: f64,
    lower: f64,
    upper: f64,
    k: f64,
    ppm: Tails,
    z: ZValues,
}

/// For a normal distribution with mean `mu` and standard deviation `sigma`: the indices (the
/// tolerance over the spread, each limit's distance over half the spread, and the smaller of the
/// two), the expected parts per million beyond each limit, and the Z values.
fn capability(input: &CapabilityInput, mu: f64, sigma: f64) -> Result<Capability, EngineError> {
    let nan = f64::NAN;
    if sigma.is_nan() || sigma <= 0.0 || mu.is_nan() {
        return Ok(Capability {
            spread: nan,
            lower: nan,
            upper: nan,
            k: nan,
            ppm: Tails { below: nan, above: nan, total: nan },
            z: ZValues { bench: nan, lsl: nan, usl: nan },
        });
    }
    let (lsl, usl, tolerance) = (input.lsl, input.usl, input.tolerance);
    let half = tolerance / 2.0;
    let lower = lsl.map_or(nan, |lsl| (mu - lsl) / (half * sigma));
    let upper = usl.map_or(nan, |usl| (usl - mu) / (half * sigma));
    let spread = match (lsl, usl) {
        (Some(lsl), Some(usl)) => (usl - lsl) / (tolerance * sigma),
        _ => nan,
    };
    // Python's min of the sides there are, which raises when there are none.
    let mut k: Option<f64> = None;
    for x in [lower, upper] {
        if !x.is_nan() && k.is_none_or(|k| x < k) {
            k = Some(x);
        }
    }
    let k = k.ok_or_else(|| EngineError::new("Give a lower or an upper specification limit."))?;
    let below = lsl.map_or(nan, |lsl| tail((mu - lsl) / sigma));
    let above = usl.map_or(nan, |usl| tail((usl - mu) / sigma));
    // Python's sum of those there are, from 0.
    let mut p = 0.0;
    for x in [below, above] {
        if !x.is_nan() {
            p += x;
        }
    }
    let z = ZValues {
        bench: if 0.0 < p && p < 1.0 { -normal_inv_cdf(p) } else { nan },
        lsl: lsl.map_or(nan, |lsl| (mu - lsl) / sigma),
        usl: usl.map_or(nan, |usl| (usl - mu) / sigma),
    };
    Ok(Capability { spread, lower, upper, k, ppm: Tails { below: 1e6 * below, above: 1e6 * above, total: 1e6 * p }, z })
}

/// Cpm: the distance from the target to the nearer limit over half the spread, the spread measured
/// around the target as √(Σ(x − T)²/N).
fn cpm_of(input: &CapabilityInput, data: &[f64]) -> Result<f64, EngineError> {
    let Some(target) = input.target else { return Ok(f64::NAN) };
    if input.lsl.is_some_and(|lsl| target < lsl) || input.usl.is_some_and(|usl| target > usl) {
        return Err(EngineError::new(format!(
            "The target, {target}, lies outside the specification limits: Cpm measures how close the process stays to a target between them."
        )));
    }
    if data.is_empty() {
        return Ok(f64::NAN);
    }
    let tau = (squared_deviations(data, target) / data.len() as f64).sqrt();
    if tau.is_nan() || tau <= 0.0 {
        return Ok(f64::NAN);
    }
    let room = match (input.lsl.map(|lsl| target - lsl), input.usl.map(|usl| usl - target)) {
        (Some(a), Some(b)) => {
            if b < a {
                b
            } else {
                a
            }
        }
        (Some(a), None) | (None, Some(a)) => a,
        // Python's min of an empty list raises.
        (None, None) => return Err(EngineError::new("Cpm needs a lower or an upper specification limit beside the target.")),
    };
    Ok(room / (input.tolerance / 2.0 * tau))
}

/// SciPy's `chi2.ppf(q, nu)` for 0 < q < 1 and ν > 0 (NaN where it finds none).
fn chi2_ppf(q: f64, nu: f64) -> f64 {
    chi_square_inv(q, nu).unwrap_or(f64::NAN)
}

/// Confidence intervals (or lower bounds): chi-square for Cp and Pp, and for Cpm with
/// ν = N(1 + a²)²/(1 + 2a²), a = (x̄ − T)/s; the normal approximation of Bissell (1990) for Cpk and
/// Ppk, ± z·√(1/((K/2)²N) + C²/(2ν)). ν is set by how σ within was estimated, and is N − 1 overall.
fn intervals(
    input: &CapabilityInput,
    confidence: f64,
    indices: &Indices,
    dof: &Pair<f64>,
    n: usize,
    mean: f64,
    sd: f64,
) -> Result<Intervals, EngineError> {
    let two = input.sides == "two";
    let alpha = (1.0 - confidence) / if two { 2.0 } else { 1.0 };
    let level = 1.0 - alpha;
    if !(0.0 < level && level < 1.0) {
        // Python's NormalDist().inv_cdf raises outside (0, 1).
        return Err(EngineError::new("The confidence level must be between 0 and 1."));
    }
    let z = normal_inv_cdf(level);
    let spread = |value: f64, nu: f64| -> Option<[f64; 2]> {
        if value.is_nan() || nu.is_nan() || nu <= 0.0 {
            return None;
        }
        let upper = if two { value * (chi2_ppf(1.0 - alpha, nu) / nu).sqrt() } else { f64::NAN };
        Some([value * (chi2_ppf(alpha, nu) / nu).sqrt(), upper])
    };
    let nearer = |value: f64, nu: f64| -> Option<[f64; 2]> {
        if value.is_nan() || nu.is_nan() || nu <= 0.0 {
            return None;
        }
        let half = input.tolerance / 2.0;
        let e = z * (1.0 / (half * half * n as f64) + value * value / (2.0 * nu)).sqrt();
        Some([value - e, if two { value + e } else { f64::NAN }])
    };
    let estimated = input.historical.sigma.is_none();
    let mut out = Intervals {
        cp: if estimated { spread(indices.cp, dof.within) } else { None },
        cpk: if estimated { nearer(indices.cpk, dof.within) } else { None },
        pp: spread(indices.pp, dof.overall),
        ppk: nearer(indices.ppk, dof.overall),
        cpm: None,
    };
    if !indices.cpm.is_nan() && sd > 0.0 {
        let target = input.target.unwrap_or(f64::NAN);
        let a = (mean - target) / sd;
        let a2 = a * a;
        out.cpm = spread(indices.cpm, n as f64 * ((1.0 + a2) * (1.0 + a2)) / (1.0 + 2.0 * a2));
    }
    Ok(out)
}

/// The script's `result`.
pub fn capability_analysis(input: &CapabilityInput) -> Result<CapabilityOutput, EngineError> {
    crate::parts::in_square_range(input.subgroups.iter().flatten().flatten())?;
    let nan = f64::NAN;
    let groups: Vec<Vec<f64>> = input.subgroups.iter().map(|g| present(g)).collect();
    let individuals = groups.iter().all(|g| g.len() <= 1);
    let values: Vec<f64> = groups.iter().map(|g| g.first().copied().unwrap_or(nan)).collect();
    let mut data = groups.concat();
    sort_floats(&mut data);
    let n = data.len();
    let (mean, sd_overall) = mean_sd(&data);
    let (mut sd_within, dof_within) = sigma_within_and_dof(&groups, &values, &input.method, input.unbiased)?;
    let mu = input.historical.mean.unwrap_or(mean);
    if let Some(sigma) = input.historical.sigma {
        sd_within = sigma;
    }
    let within = capability(input, mu, sd_within)?;
    let overall = capability(input, mu, sd_overall)?;
    let indices = Indices {
        cp: within.spread,
        cpl: within.lower,
        cpu: within.upper,
        cpk: within.k,
        pp: overall.spread,
        ppl: overall.lower,
        ppu: overall.upper,
        ppk: overall.k,
        cpm: cpm_of(input, &data)?,
    };
    // Observed: values beyond a limit; a value equal to a limit is within the specification.
    let share = |beyond: usize| 1e6 * beyond as f64 / n as f64;
    let below = match input.lsl {
        Some(lsl) if n > 0 => share(data.iter().filter(|&&x| x < lsl).count()),
        _ => nan,
    };
    let above = match input.usl {
        Some(usl) if n > 0 => share(data.iter().filter(|&&x| x > usl).count()),
        _ => nan,
    };
    let total = if n > 0 { [below, above].iter().filter(|x| !x.is_nan()).fold(0.0, |a, b| a + b) } else { nan };
    let dof = Pair { within: dof_within, overall: if n > 1 { (n - 1) as f64 } else { nan } };
    let intervals = match input.confidence {
        Some(confidence) => Some(intervals(input, confidence, &indices, &dof, n, mean, sd_overall)?),
        None => None,
    };
    let bins = histogram(&data, ten_to(-f64::from(input.decimals)))?;
    let summary = match &input.summary {
        Some(summary) => {
            let missing_as_none: Vec<Option<f64>> = values.iter().map(|&v| if v.is_nan() { None } else { Some(v) }).collect();
            let (panels, stages, sizes) = summary_chart(
                &summary.chart,
                &input.subgroups,
                &missing_as_none,
                &summary.tests,
                input.historical.mean,
                input.historical.sigma,
            )?;
            // The normality test and the probability plot: each value at its median rank (i − 0.3)/(n + 0.4).
            let (mut a2, mut p, mut bound) = (nan, nan, None);
            if n >= 3 && sd_overall > 0.0 {
                a2 = anderson_darling(&data, mean, sd_overall);
                (p, bound) = anderson_darling_p(a2, n);
            }
            let percent = (1..=n).map(|i| 100.0 * (i as f64 - 0.3) / (n as f64 + 0.4)).collect();
            let start = groups.len().saturating_sub(LAST_SUBGROUPS);
            Some(SummaryOutput {
                panels,
                stages,
                sizes,
                a2,
                p,
                bound,
                sorted: data.clone(),
                percent,
                last: LastSubgroups { start, subgroups: groups[start..].to_vec() },
            })
        }
        None => None,
    };
    let mut count = 0;
    for g in &input.subgroups {
        count += g.len();
    }
    Ok(CapabilityOutput {
        n,
        missing: count - n,
        subgroups: groups.len(),
        individuals,
        mean,
        sigma: Pair { within: sd_within, overall: sd_overall },
        dof,
        indices,
        intervals,
        z: Pair { within: within.z, overall: overall.z },
        ppm: Ppm { observed: Tails { below, above, total }, within: within.ppm, overall: overall.ppm },
        bins,
        summary,
    })
}
