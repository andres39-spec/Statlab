//! The statistics behind the interactive demos in the Learn articles (`demos`): a seeded random
//! number generator, so a page built ahead of time and redrawn in the browser shows the same data,
//! and the models each demo recomputes when a slider moves. A translation of v1's
//! `src/site/demoModels.ts`; its `Math.log`, `Math.cos` and `Math.sin` are fdlibm's, as V8's.

use statlab_core::distributions::normal_cdf;
use statlab_data::js;

/// `normalCdf(x, mean, sd)!`.
fn cdf(x: f64, mean: f64, sd: f64) -> f64 {
    normal_cdf(x, mean, sd).unwrap_or(f64::NAN)
}

// ---- Random numbers ------------------------------------------------------------------------------

/// Mulberry32 (Tommy Ettinger, public domain): a small 32-bit generator. The same seed gives the
/// same numbers everywhere, since it only uses 32-bit integer arithmetic. Numbers in [0, 1).
pub struct Random {
    state: u32,
}

impl Random {
    /// The state starts at `seed >>> 0` (JavaScript's ToUint32: the whole part, modulo 2³²).
    pub fn new(seed: f64) -> Random {
        let state = if seed.is_finite() { seed.trunc().rem_euclid(4_294_967_296.0) as u32 } else { 0 };
        Random { state }
    }

    pub fn next_value(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let mut t = self.state;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// `count` standard normal numbers from the seed (Box–Muller, both values of each pair).
pub fn normal_deviates(seed: f64, count: usize) -> Vec<f64> {
    let mut random = Random::new(seed);
    let mut out = Vec::with_capacity(count + 1);
    while out.len() < count {
        let radius = (-2.0 * libm::log(1.0 - random.next_value())).sqrt();
        let angle = 2.0 * std::f64::consts::PI * random.next_value();
        out.push(radius * libm::cos(angle));
        out.push(radius * libm::sin(angle));
    }
    out.truncate(count);
    out
}

// ---- Descriptive statistics ----------------------------------------------------------------------

/// The mean, summed left to right.
pub fn mean(values: &[f64]) -> f64 {
    values.iter().fold(0.0, |s, v| s + v) / values.len() as f64
}

/// `(v) ** 2`.
fn square(v: f64) -> f64 {
    js::pow(v, 2.0)
}

/// Sample standard deviation (n − 1 denominator).
pub fn standard_deviation(values: &[f64]) -> f64 {
    let m = mean(values);
    (values.iter().fold(0.0, |s, v| s + square(v - m)) / (values.len() as f64 - 1.0)).sqrt()
}

/// Adjusted Fisher–Pearson sample skewness, G1 = n / ((n − 1)(n − 2)) Σ((x − x̄)/s)³.
pub fn skewness(values: &[f64]) -> f64 {
    let n = values.len() as f64;
    let m = mean(values);
    let s = standard_deviation(values);
    if n < 3.0 || s.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return 0.0;
    }
    (n / ((n - 1.0) * (n - 2.0))) * values.iter().fold(0.0, |sum, v| sum + js::pow((v - m) / s, 3.0))
}

pub fn pearson(x: &[f64], y: &[f64]) -> f64 {
    let mx = mean(x);
    let my = mean(y);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (xi, yi) in x.iter().zip(y) {
        sxy += (xi - mx) * (yi - my);
        sxx += square(xi - mx);
        syy += square(yi - my);
    }
    sxy / (sxx * syy).sqrt()
}

/// The least-squares line: (intercept, slope).
pub fn least_squares(x: &[f64], y: &[f64]) -> (f64, f64) {
    let mx = mean(x);
    let my = mean(y);
    let (mut sxy, mut sxx) = (0.0, 0.0);
    for (xi, yi) in x.iter().zip(y) {
        sxy += (xi - mx) * (yi - my);
        sxx += square(xi - mx);
    }
    let slope = sxy / sxx;
    (my - slope * mx, slope)
}

// ---- Control charts ------------------------------------------------------------------------------

/// Control chart constants for subgroups of n = 2 to 10, as published (Montgomery, Introduction to
/// Statistical Quality Control, Appendix VI; NIST/SEMATECH e-Handbook, section 6.3.2).
/// d2 relates the average range to σ (σ̂ = R̄/d2); A2 = 3/(d2√n) places the Xbar limits at X̄̄ ± A2R̄.
pub fn d2(n: usize) -> f64 {
    [1.128, 1.693, 2.059, 2.326, 2.534, 2.704, 2.847, 2.97, 3.078][n - 2]
}

pub fn a2(n: usize) -> f64 {
    [1.88, 1.023, 0.729, 0.577, 0.483, 0.419, 0.373, 0.337, 0.308][n - 2]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    pub center: f64,
    pub ucl: f64,
    pub lcl: f64,
    /// The estimate of σ the limits use.
    pub sigma: f64,
    pub mr_bar: f64,
}

/// Individuals chart limits: X̄ ± 3σ̂, with σ̂ = MR̄/d2 from moving ranges of length 2 (d2 = 1.128).
pub fn individuals_limits(values: &[f64]) -> Limits {
    let center = mean(values);
    let ranges: Vec<f64> = values.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    let mr_bar = mean(&ranges);
    let sigma = mr_bar / d2(2);
    Limits { center, mr_bar, sigma, ucl: center + 3.0 * sigma, lcl: center - 3.0 * sigma }
}

/// Test 1: the points (0-based) beyond a control limit.
pub fn test1(values: &[f64], ucl: f64, lcl: f64) -> Vec<usize> {
    values.iter().enumerate().filter(|(_, v)| **v > ucl || **v < lcl).map(|(i, _)| i).collect()
}

/// Test 2: `run` (9) points in a row on one side of the center line. Flags the 9th point of the
/// run and every later point while it lasts. A point on the center line is on neither side.
pub fn test2(values: &[f64], center: f64, run: usize) -> Vec<usize> {
    let mut flagged = Vec::new();
    let mut side = 0.0;
    let mut length = 0;
    for (i, v) in values.iter().enumerate() {
        let s = js::sign(v - center);
        length = if s != 0.0 && s == side {
            length + 1
        } else if s == 0.0 {
            0
        } else {
            1
        };
        side = s;
        if length >= run {
            flagged.push(i);
        }
    }
    flagged
}

/// Test 3: `run` (6) points in a row, each increasing (or each decreasing) from the one before, that
/// is 6 rises or 6 falls in a row over 7 points. Flags the 7th point of the trend and every later
/// point while it lasts. Equal neighbours break the trend.
pub fn test3(values: &[f64], run: usize) -> Vec<usize> {
    let mut flagged = Vec::new();
    let mut direction = 0.0;
    let mut steps = 0;
    for i in 1..values.len() {
        let d = js::sign(values[i] - values[i - 1]);
        steps = if d != 0.0 && d == direction {
            steps + 1
        } else if d == 0.0 {
            0
        } else {
            1
        };
        direction = d;
        if steps >= run {
            flagged.push(i);
        }
    }
    flagged
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signal {
    /// 1, 2 or 3.
    pub test: u8,
    /// 0-based indexes of the flagged points.
    pub points: Vec<usize>,
}

/// The tests that fire (1, 2 and 3, in that order), each with its flagged points.
pub fn special_causes(values: &[f64], center: f64, ucl: f64, lcl: f64) -> Vec<Signal> {
    [(1, test1(values, ucl, lcl)), (2, test2(values, center, 9)), (3, test3(values, 6))]
        .into_iter()
        .filter(|(_, points)| !points.is_empty())
        .map(|(test, points)| Signal { test, points })
        .collect()
}

// ---- control-shift: an individuals chart, then a change in the process ---------------------------

pub const SHIFT_BASELINE: usize = 25;
pub const SHIFT_NEW: usize = 25;

/// 25 baseline points from the stable process set the limits; the 25 new points have their mean
/// moved by `shift` σ plus `drift` σ per point, and their noise scaled by `spread`. The noise is
/// the same draws whatever the change, so moving a slider moves the points smoothly.
pub fn control_shift(mean: f64, sigma: f64, seed: f64, shift: f64, spread: f64, drift: f64) -> (Vec<f64>, Limits, Vec<Signal>) {
    let z = normal_deviates(seed, SHIFT_BASELINE + SHIFT_NEW);
    let values: Vec<f64> = z
        .iter()
        .enumerate()
        .map(|(i, zi)| {
            if i < SHIFT_BASELINE {
                return mean + sigma * zi;
            }
            let k = (i - SHIFT_BASELINE + 1) as f64;
            mean + sigma * (shift + drift * k + spread * zi)
        })
        .collect();
    let limits = individuals_limits(&values[..SHIFT_BASELINE]);
    let signals = special_causes(&values, limits.center, limits.ucl, limits.lcl);
    (values, limits, signals)
}

// ---- xbar-subgroup: an Xbar chart for subgroups of n = 2 to 10 -----------------------------------

pub const XBAR_BASELINE: usize = 20;
pub const XBAR_AFTER: usize = 10;
pub const XBAR_MAX_N: usize = 10;

#[derive(Clone, Debug, PartialEq)]
pub struct XbarModel {
    pub means: Vec<f64>,
    pub ranges: Vec<f64>,
    pub center: f64,
    pub ucl: f64,
    pub lcl: f64,
    pub r_bar: f64,
    /// R̄/d2
    pub sigma_hat: f64,
    /// 0-based subgroups beyond the limits (Test 1).
    pub beyond: Vec<usize>,
    /// How many of the subgroups after the shift fall beyond the limits.
    pub detected: usize,
}

/// 20 baseline subgroups set the limits (X̄̄ ± A2R̄); 10 more come after the mean shifts. Every
/// subgroup draws from the same row of 10 numbers, so a larger n adds measurements to it.
pub fn xbar_subgroups(mean_: f64, sigma: f64, shift: f64, seed: f64, n: usize) -> XbarModel {
    let z = normal_deviates(seed, (XBAR_BASELINE + XBAR_AFTER) * XBAR_MAX_N);
    let groups: Vec<Vec<f64>> = (0..XBAR_BASELINE + XBAR_AFTER)
        .map(|i| {
            z[i * XBAR_MAX_N..i * XBAR_MAX_N + n]
                .iter()
                .map(|zi| mean_ + sigma * (zi + if i >= XBAR_BASELINE { shift } else { 0.0 }))
                .collect()
        })
        .collect();
    let means: Vec<f64> = groups.iter().map(|g| mean(g)).collect();
    let ranges: Vec<f64> = groups
        .iter()
        .map(|g| g.iter().fold(f64::NEG_INFINITY, |a, &b| js::max(a, b)) - g.iter().fold(f64::INFINITY, |a, &b| js::min(a, b)))
        .collect();
    let center = mean(&means[..XBAR_BASELINE]);
    let r_bar = mean(&ranges[..XBAR_BASELINE]);
    let ucl = center + a2(n) * r_bar;
    let lcl = center - a2(n) * r_bar;
    let beyond = test1(&means, ucl, lcl);
    let detected = beyond.iter().filter(|i| **i >= XBAR_BASELINE).count();
    XbarModel { means, ranges, center, ucl, lcl, r_bar, sigma_hat: r_bar / d2(n), beyond, detected }
}

/// The chance that one subgroup mean falls beyond 3-sigma limits after the mean shifts by `shift` σ:
/// Φ(δ√n − 3) + Φ(−3 − δ√n). One over it is the average run length.
pub fn detection_chance(shift: f64, n: f64) -> f64 {
    let d = shift * n.sqrt();
    cdf(d - 3.0, 0.0, 1.0) + cdf(-3.0 - d, 0.0, 1.0)
}

// ---- capability ---------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Capability {
    pub cp: f64,
    pub cpk: f64,
    pub cpl: f64,
    pub cpu: f64,
    /// Expected parts per million below the LSL and above the USL, from the normal model.
    pub ppm_below: f64,
    pub ppm_above: f64,
    pub ppm: f64,
}

/// Capability indices for a normal process with this mean and σ. With the process σ these are Cp
/// and Cpk; with the overall standard deviation of a sample, Pp and Ppk.
pub fn capability(lsl: f64, usl: f64, mu: f64, sigma: f64) -> Capability {
    let cpl = (mu - lsl) / (3.0 * sigma);
    let cpu = (usl - mu) / (3.0 * sigma);
    let ppm_below = cdf(lsl, mu, sigma) * 1e6;
    let ppm_above = cdf(-usl, -mu, sigma) * 1e6;
    Capability { cp: (usl - lsl) / (6.0 * sigma), cpk: js::min(cpl, cpu), cpl, cpu, ppm_below, ppm_above, ppm: ppm_below + ppm_above }
}

// ---- normal-area --------------------------------------------------------------------------------

/// P(a ≤ X ≤ b) for X ~ N(mean, sd²), with the bounds in either order.
pub fn normal_area(mu: f64, sd: f64, a: f64, b: f64) -> f64 {
    let lo = js::min(a, b);
    let hi = js::max(a, b);
    // In the upper half, subtract upper tails, which keep their precision.
    if lo > mu {
        return cdf(-lo, -mu, sd) - cdf(-hi, -mu, sd);
    }
    cdf(hi, mu, sd) - cdf(lo, mu, sd)
}

// ---- sample-means -------------------------------------------------------------------------------

/// `rows` samples of `cols` draws each from an exponential population with this mean (σ = mean).
pub fn exponential_draws(seed: f64, population_mean: f64, rows: usize, cols: usize) -> Vec<Vec<f64>> {
    let mut random = Random::new(seed);
    (0..rows).map(|_| (0..cols).map(|_| -population_mean * libm::log(1.0 - random.next_value())).collect()).collect()
}

/// The mean of the first n draws of each sample.
pub fn sample_means(draws: &[Vec<f64>], n: usize) -> Vec<f64> {
    draws.iter().map(|row| mean(&row[..n])).collect()
}

// ---- correlation --------------------------------------------------------------------------------

fn standardize(values: &[f64]) -> Vec<f64> {
    let m = mean(values);
    let s = standard_deviation(values);
    values.iter().map(|v| (v - m) / s).collect()
}

/// `count` standardized pairs whose sample correlation is exactly r: x is fixed by the seed, and
/// y = r·x + √(1 − r²)·e, where e is noise made uncorrelated with x and scaled to standard deviation 1.
pub fn correlated_pairs(seed: f64, count: usize, r: f64) -> (Vec<f64>, Vec<f64>) {
    let z = normal_deviates(seed, 2 * count);
    let x = standardize(&z[..count]);
    let noise = &z[count..];
    let noise_mean = mean(noise);
    let centered: Vec<f64> = noise.iter().map(|v| v - noise_mean).collect();
    let b = centered.iter().zip(&x).fold(0.0, |s, (v, xi)| s + v * xi) / x.iter().fold(0.0, |s, v| s + v * v);
    let e = standardize(&centered.iter().zip(&x).map(|(v, xi)| v - b * xi).collect::<Vec<f64>>());
    let k = (1.0 - r * r).sqrt();
    let y = x.iter().zip(&e).map(|(xi, ei)| r * xi + k * ei).collect();
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mulberry32_gives_its_published_sequence() {
        // The first numbers of Mulberry32 from seed 1, as v1's TypeScript gives them.
        let mut random = Random::new(1.0);
        let first: Vec<f64> = (0..3).map(|_| random.next_value()).collect();
        assert_eq!(first, [0.6270739405881613, 0.002735721180215478, 0.5274470399599522]);
        // A negative seed wraps as `seed >>> 0` does.
        assert_eq!(Random::new(-5.0).next_value(), 0.48384718922898173);
    }

    #[test]
    fn correlated_pairs_have_exactly_the_correlation_asked() {
        let (x, y) = correlated_pairs(7.0, 50, 0.6);
        assert!((pearson(&x, &y) - 0.6).abs() < 1e-12);
    }

    #[test]
    fn tests_flag_runs_and_trends() {
        assert_eq!(test2(&[1.0; 10].map(|v| v + 1.0), 0.0, 9), [8, 9]);
        assert_eq!(test3(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 5.0], 6), [6]);
    }
}
