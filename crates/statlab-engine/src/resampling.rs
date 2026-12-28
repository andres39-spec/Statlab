//! Stat › Resampling: the 1-sample bootstrap, the 2-sample bootstrap and the randomization test.
//!
//! Every resample is drawn with NumPy's default generator (statlab-core's `numpy_random.rs`), draw
//! for draw, so a seed gives exactly the resamples `numpy.random.default_rng(seed)` gives the
//! Show-code Python:
//!
//! - **1-sample bootstrap**: for each column, `rng.integers(0, n, size=(B, n))` picks B resamples of
//!   its n values with replacement, and the statistic (mean, median, standard deviation, variance,
//!   sum, minimum or maximum) is worked out on each. The bootstrap distribution's mean and standard
//!   deviation (the bootstrap standard error) are reported, with the percentile interval as
//!   common quality software's help defines it: the order statistics x₍ₗ₎ and x₍ᵤ₎ of the B sorted values, with
//!   l = Bα/2 and u = B(1 − α/2) (Bα or B(1 − α) for a bound), interpolated linearly when l or u is
//!   not whole, and no interval when l falls below 1 (fewer than 40 resamples for 95%).
//! - **2-sample bootstrap**: the first sample's B resamples, then the second's, and the difference
//!   of their means or medians, first less second, with the same interval.
//! - **Randomization test**: the values of both samples pooled and split again into groups of the
//!   two sizes, in every possible way when there are at most a million splits (and at most
//!   twenty million values to look at), otherwise by B random shuffles (`rng.permutation(N)`). The
//!   p-value is the share of splits whose difference of means or medians is at least as extreme as
//!   the observed one: |D| ≥ |D₀| for ≠, D ≥ D₀ for >, D ≤ D₀ for <.
//!
//! A split's difference D is worked the same way in the engine and its Show-code Python, each mean a
//! correctly rounded sum (`fsum`, Python's `math.fsum`) over the count and each median its middle
//! value or the mean of the middle two, on the values times a power of two when they are past 2¹²⁸
//! or below 2⁻¹²⁸; so both count the same splits. A difference within 2⁻⁴⁶ of the largest value
//! (about 1.4e-14 of it) of the observed one counts as equal to it: differences equal in the
//! decimals as typed (15.3 + 12.2 against 14.3 + 13.2) part in their doubles' last bits, and by hand
//! they tie. scripts/references/resampling.py counts in exact decimal fractions.

use serde::{Deserialize, Serialize};
use statlab_core::numpy_random::NumpyRandom;
use statlab_core::pymath::ldexp;
use statlab_core::sum::{fsum, np_sum, sort_floats};

use crate::EngineError;
use crate::anova::unit_shift;
use crate::descriptive::present;
use crate::means_tests::Alternative;
use crate::parts::{Bins, histogram};
use crate::sample_size::Interval;

/// The most resamples.
pub const MOST_RESAMPLES: f64 = 1_000_000.0;
/// The most values drawn in all (resamples times values).
pub const MOST_DRAWS: f64 = 100_000_000.0;
/// The most splits a randomization test counts one by one.
pub const EXACT_SPLITS: u128 = 1_000_000;
/// The most values it looks at doing so (splits times values).
pub const EXACT_WORK: u128 = 20_000_000;
/// The largest seed, the largest whole number a double holds exactly.
pub const MOST_SEED: f64 = 9_007_199_254_740_991.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Statistic {
    Mean,
    Median,
    Stdev,
    Variance,
    Sum,
    Minimum,
    Maximum,
}

fn finite_samples(samples: &[&[f64]]) -> Result<(), EngineError> {
    if samples.iter().any(|xs| xs.is_empty() || xs.iter().any(|v| v.is_infinite())) {
        return Err(EngineError::new("Each sample needs at least one value, and every value must be finite."));
    }
    Ok(())
}

fn check_level(level: f64) -> Result<(), EngineError> {
    if !(0.5..1.0).contains(&level) {
        return Err(EngineError::new("The confidence level must be from 50% to below 100%."));
    }
    Ok(())
}

fn check_resamples(resamples: f64, values: usize) -> Result<usize, EngineError> {
    if !(resamples.fract() == 0.0 && (1.0..=MOST_RESAMPLES).contains(&resamples)) {
        return Err(EngineError::new("The number of resamples must be a whole number from 1 to 1,000,000."));
    }
    if resamples * values as f64 > MOST_DRAWS {
        return Err(EngineError::new(
            "That many resamples of these values is too much to work out here: keep the resamples times the values within 100,000,000.",
        ));
    }
    Ok(resamples as usize)
}

fn check_seed(seed: f64) -> Result<u128, EngineError> {
    if !(seed.fract() == 0.0 && (0.0..=MOST_SEED).contains(&seed)) {
        return Err(EngineError::new("The seed must be a whole number from 0 to 9007199254740991."));
    }
    Ok(seed as u128)
}

fn missing(values: &[Option<f64>]) -> usize {
    values.iter().filter(|v| v.is_none_or(f64::is_nan)).count()
}

/// NumPy's `x.var(ddof=1)`: the mean, the squared deviations from it, their sum over n − 1.
fn np_variance(xs: &[f64]) -> f64 {
    let n = xs.len() as f64;
    let mean = np_sum(xs) / n;
    let squares: Vec<f64> = xs.iter().map(|x| (x - mean) * (x - mean)).collect();
    np_sum(&squares) / (n - 1.0)
}

/// The middle value of values already in order, or the mean of the middle two.
fn middle(sorted: &[f64]) -> f64 {
    let half = sorted.len() / 2;
    if sorted.len() % 2 == 1 { sorted[half] } else { (sorted[half - 1] + sorted[half]) / 2.0 }
}

/// A sample's statistics, as NumPy works them out; one past the largest double is missing.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Observed {
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    pub mean: Option<f64>,
    pub stdev: Option<f64>,
    pub variance: Option<f64>,
    pub sum: Option<f64>,
    pub minimum: f64,
    pub median: Option<f64>,
    pub maximum: f64,
}

fn finite(value: f64) -> Option<f64> {
    value.is_finite().then_some(value)
}

fn observed(values: &[Option<f64>], xs: &[f64]) -> Observed {
    let mut sorted = xs.to_vec();
    sort_floats(&mut sorted);
    let variance = if xs.len() > 1 { finite(np_variance(xs)) } else { None };
    Observed {
        n: xs.len(),
        missing: missing(values),
        mean: finite(np_sum(xs) / xs.len() as f64),
        stdev: variance.map(f64::sqrt),
        variance,
        sum: finite(np_sum(xs)),
        minimum: sorted[0],
        median: finite(middle(&sorted)),
        maximum: sorted[sorted.len() - 1],
    }
}

/// The statistic on one resample of `xs`, given by the positions drawn; `rank` holds each value's
/// place in `sorted`, so order statistics come from counting the places drawn.
struct Resampler<'a> {
    statistic: Statistic,
    xs: &'a [f64],
    sorted: Vec<f64>,
    rank: Vec<usize>,
    picked: Vec<f64>,
    counts: Vec<usize>,
}

impl<'a> Resampler<'a> {
    fn new(statistic: Statistic, xs: &'a [f64]) -> Self {
        let mut order: Vec<usize> = (0..xs.len()).collect();
        order.sort_by(|&a, &b| xs[a].total_cmp(&xs[b]));
        let mut rank = vec![0; xs.len()];
        for (place, &i) in order.iter().enumerate() {
            rank[i] = place;
        }
        let sorted = order.iter().map(|&i| xs[i]).collect();
        Self { statistic, xs, sorted, rank, picked: Vec::with_capacity(xs.len()), counts: vec![0; xs.len()] }
    }

    /// The k-th smallest (from 0) of the drawn values.
    fn kth(&self, k: usize) -> f64 {
        let mut seen = 0;
        for (place, &count) in self.counts.iter().enumerate() {
            seen += count;
            if seen > k {
                return self.sorted[place];
            }
        }
        f64::NAN
    }

    fn statistic(&mut self, rng: &mut NumpyRandom) -> f64 {
        let n = self.xs.len();
        match self.statistic {
            Statistic::Mean | Statistic::Sum | Statistic::Stdev | Statistic::Variance => {
                self.picked.clear();
                for _ in 0..n {
                    self.picked.push(self.xs[rng.below(n as u64) as usize]);
                }
                match self.statistic {
                    Statistic::Mean => np_sum(&self.picked) / n as f64,
                    Statistic::Sum => np_sum(&self.picked),
                    Statistic::Variance => np_variance(&self.picked),
                    _ => np_variance(&self.picked).sqrt(),
                }
            }
            Statistic::Median | Statistic::Minimum | Statistic::Maximum => {
                self.counts.fill(0);
                for _ in 0..n {
                    self.counts[self.rank[rng.below(n as u64) as usize]] += 1;
                }
                match self.statistic {
                    Statistic::Minimum => self.kth(0),
                    Statistic::Maximum => self.kth(n - 1),
                    _ if n % 2 == 1 => self.kth(n / 2),
                    _ => (self.kth(n / 2 - 1) + self.kth(n / 2)) / 2.0,
                }
            }
        }
    }

    /// The statistic on the sample itself.
    fn whole(&self) -> f64 {
        let n = self.xs.len() as f64;
        match self.statistic {
            Statistic::Mean => np_sum(self.xs) / n,
            Statistic::Sum => np_sum(self.xs),
            Statistic::Variance => np_variance(self.xs),
            Statistic::Stdev => np_variance(self.xs).sqrt(),
            Statistic::Median => middle(&self.sorted),
            Statistic::Minimum => self.sorted[0],
            Statistic::Maximum => self.sorted[self.sorted.len() - 1],
        }
    }
}

/// B resamples' statistics of one sample.
fn resample(statistic: Statistic, xs: &[f64], b: usize, rng: &mut NumpyRandom) -> Vec<f64> {
    let mut resampler = Resampler::new(statistic, xs);
    (0..b).map(|_| resampler.statistic(rng)).collect()
}

/// The order statistic x₍ₚₒₛ₎ of the sorted values, from 1, interpolated linearly when pos is not
/// whole (common quality software's percentile interval); none below 1 or past the last value.
fn order_statistic(sorted: &[f64], pos: f64) -> Option<f64> {
    if pos.is_nan() || pos < 1.0 {
        return None;
    }
    let y = pos.trunc();
    let z = pos - y;
    let i = y as usize;
    if i > sorted.len() {
        return None;
    }
    let low = sorted[i - 1];
    if z == 0.0 {
        return Some(low);
    }
    sorted.get(i).map(|&high| low + z * (high - low))
}

/// The percentile interval's ends from the sorted statistics.
fn percentile_interval(sorted: &[f64], level: f64, interval: Interval) -> (Option<f64>, Option<f64>) {
    let b = sorted.len() as f64;
    let alpha = 1.0 - level;
    match interval {
        Interval::TwoSided => match (order_statistic(sorted, b * alpha / 2.0), order_statistic(sorted, b * (1.0 - alpha / 2.0))) {
            (Some(lower), Some(upper)) => (Some(lower), Some(upper)),
            _ => (None, None),
        },
        Interval::Lower => (order_statistic(sorted, b * alpha), None),
        Interval::Upper => (None, if b * alpha < 1.0 { None } else { order_statistic(sorted, b * (1.0 - alpha)) }),
    }
}

/// The bootstrap distribution: its mean, standard deviation, interval and histogram.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Distribution {
    pub resamples: usize,
    pub average: Option<f64>,
    pub stdev: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub bins: Option<Bins>,
}

fn distribution(mut stats: Vec<f64>, level: f64, interval: Interval) -> Result<Distribution, EngineError> {
    if stats.iter().any(|v| !v.is_finite()) {
        return Err(EngineError::new("The values are too large to resample."));
    }
    let b = stats.len();
    let average = finite(np_sum(&stats) / b as f64);
    let stdev = if b > 1 { finite(np_variance(&stats).sqrt()) } else { None };
    sort_floats(&mut stats);
    let (lower, upper) = percentile_interval(&stats, level, interval);
    Ok(Distribution { resamples: b, average, stdev, lower, upper, bins: histogram(&stats, 0.0).ok() })
}

// ---- 1-sample bootstrap -------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BootstrapOneInput {
    /// Each column's values; a missing one is null.
    pub samples: Vec<Vec<Option<f64>>>,
    pub statistic: Statistic,
    pub resamples: f64,
    pub seed: f64,
    pub level: f64,
    pub interval: Interval,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BootstrapRow {
    pub observed: Observed,
    /// The statistic on the sample.
    pub statistic: f64,
    pub bootstrap: Distribution,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BootstrapOneOutput {
    pub samples: Vec<BootstrapRow>,
}

fn check_spread(statistic: Statistic, xs: &[f64]) -> Result<(), EngineError> {
    if matches!(statistic, Statistic::Stdev | Statistic::Variance) && xs.len() < 2 {
        return Err(EngineError::new("The standard deviation and variance need at least two values in each sample."));
    }
    Ok(())
}

/// Each column's bootstrap, each from its own generator seeded alike, so a column's result does not
/// depend on the others chosen with it.
pub fn bootstrap_one(input: &BootstrapOneInput) -> Result<BootstrapOneOutput, EngineError> {
    check_level(input.level)?;
    let seed = check_seed(input.seed)?;
    if input.samples.is_empty() {
        return Err(EngineError::new("Choose at least one column."));
    }
    let samples: Vec<Vec<f64>> = input.samples.iter().map(|values| present(values)).collect();
    finite_samples(&samples.iter().map(Vec::as_slice).collect::<Vec<_>>())?;
    let mut rows = Vec::new();
    for (values, xs) in input.samples.iter().zip(&samples) {
        check_spread(input.statistic, xs)?;
        let b = check_resamples(input.resamples, xs.len())?;
        let statistic = Resampler::new(input.statistic, xs).whole();
        let stats = resample(input.statistic, xs, b, &mut NumpyRandom::new(seed));
        rows.push(BootstrapRow { observed: observed(values, xs), statistic, bootstrap: distribution(stats, input.level, input.interval)? });
    }
    Ok(BootstrapOneOutput { samples: rows })
}

// ---- 2-sample bootstrap -------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BootstrapTwoInput {
    pub first: Vec<Option<f64>>,
    pub second: Vec<Option<f64>>,
    pub statistic: Statistic,
    pub resamples: f64,
    pub seed: f64,
    pub level: f64,
    pub interval: Interval,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BootstrapTwoOutput {
    pub first: Observed,
    pub second: Observed,
    /// The observed difference, first less second.
    pub statistic: f64,
    pub bootstrap: Distribution,
}

fn mean_or_median(statistic: Statistic) -> Result<(), EngineError> {
    if !matches!(statistic, Statistic::Mean | Statistic::Median) {
        return Err(EngineError::new("Two samples are compared by their means or their medians."));
    }
    Ok(())
}

pub fn bootstrap_two(input: &BootstrapTwoInput) -> Result<BootstrapTwoOutput, EngineError> {
    check_level(input.level)?;
    mean_or_median(input.statistic)?;
    let seed = check_seed(input.seed)?;
    let (xs, ys) = (present(&input.first), present(&input.second));
    finite_samples(&[&xs, &ys])?;
    let b = check_resamples(input.resamples, xs.len() + ys.len())?;
    let mut rng = NumpyRandom::new(seed);
    let first = resample(input.statistic, &xs, b, &mut rng);
    let second = resample(input.statistic, &ys, b, &mut rng);
    let statistic = Resampler::new(input.statistic, &xs).whole() - Resampler::new(input.statistic, &ys).whole();
    let differences = first.iter().zip(&second).map(|(a, b)| a - b).collect();
    Ok(BootstrapTwoOutput {
        first: observed(&input.first, &xs),
        second: observed(&input.second, &ys),
        statistic,
        bootstrap: distribution(differences, input.level, input.interval)?,
    })
}

// ---- Randomization test -------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Method {
    /// Every split when there are few enough, otherwise random shuffles.
    Auto,
    Sampled,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RandomizationInput {
    pub first: Vec<Option<f64>>,
    pub second: Vec<Option<f64>>,
    pub statistic: Statistic,
    pub alternative: Alternative,
    pub method: Method,
    pub resamples: f64,
    pub seed: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RandomizationOutput {
    pub first: Observed,
    pub second: Observed,
    /// The observed difference, first less second.
    pub statistic: f64,
    /// `exact` (every split) or `sampled`.
    pub method: &'static str,
    /// How many splits were counted: all of them, or the shuffles.
    pub splits: f64,
    /// How many were at least as extreme as the observed one.
    pub extreme: f64,
    pub p: f64,
    /// The sampled p-value's Monte Carlo standard error.
    pub error: Option<f64>,
    /// The mean and standard deviation of the splits' differences.
    pub average: Option<f64>,
    pub stdev: Option<f64>,
    pub bins: Option<Bins>,
}

/// The pooled values and what a split needs.
struct Splits {
    statistic: Statistic,
    /// The pooled values, then the same times 2^shift, which the differences are worked on.
    pooled: Vec<f64>,
    scaled: Vec<f64>,
    /// The pooled values' positions in their order.
    order: Vec<usize>,
    n1: usize,
    shift: i32,
    /// Differences closer than this are taken as equal.
    tolerance: f64,
}

impl Splits {
    /// The difference D of a split, from the positions in the first group (`first[i]`).
    fn difference(&self, first: &[bool]) -> f64 {
        let n = self.pooled.len();
        let n1 = self.n1;
        match self.statistic {
            Statistic::Mean => {
                let a = fsum((0..n).filter(|&i| first[i]).map(|i| self.scaled[i]));
                let b = fsum((0..n).filter(|&i| !first[i]).map(|i| self.scaled[i]));
                ldexp(a / n1 as f64 - b / (n - n1) as f64, -self.shift)
            }
            _ => {
                let ([a1, b1], [a2, b2]) = self.middles(first);
                let m1 = if a1 == b1 { self.scaled[a1] } else { (self.scaled[a1] + self.scaled[b1]) / 2.0 };
                let m2 = if a2 == b2 { self.scaled[a2] } else { (self.scaled[a2] + self.scaled[b2]) / 2.0 };
                ldexp(m1 - m2, -self.shift)
            }
        }
    }

    /// The positions of each group's middle value (twice) or middle two values.
    fn middles(&self, first: &[bool]) -> ([usize; 2], [usize; 2]) {
        let n = self.pooled.len();
        let sizes = [self.n1, n - self.n1];
        let wanted = sizes.map(|size| [(size - 1) / 2, size / 2]);
        let mut found = [[0usize; 2]; 2];
        let mut seen = [0usize; 2];
        for &i in &self.order {
            let group = usize::from(!first[i]);
            for (slot, &k) in wanted[group].iter().enumerate() {
                if seen[group] == k {
                    found[group][slot] = i;
                }
            }
            seen[group] += 1;
        }
        (found[0], found[1])
    }
}

/// Whether a split's difference d is at least as extreme as the observed d0. Differences within
/// the tolerance of it are taken as equal to it: the doubles of differences equal in the decimals as
/// typed part in their last bits (15.3 + 12.2 and 14.3 + 13.2), and those are counted, as by hand.
fn extreme(d: f64, d0: f64, tolerance: f64, alternative: Alternative) -> bool {
    match alternative {
        Alternative::NotEqual => d.abs() >= d0.abs() - tolerance,
        Alternative::Greater => d >= d0 - tolerance,
        Alternative::Less => d <= d0 + tolerance,
    }
}

/// C(n, k), or None past `EXACT_SPLITS`.
fn splits_count(n: usize, k: usize) -> Option<u128> {
    let k = k.min(n - k);
    let mut c: u128 = 1;
    for i in 0..k {
        c = c * (n - i) as u128 / (i + 1) as u128;
        if c > EXACT_SPLITS {
            return None;
        }
    }
    Some(c)
}

/// The next combination of k positions out of n in lexicographic order, as `itertools.combinations`
/// gives them; false after the last.
fn next_combination(chosen: &mut [usize], n: usize) -> bool {
    let k = chosen.len();
    let mut i = k;
    while i > 0 {
        i -= 1;
        if chosen[i] != i + n - k {
            chosen[i] += 1;
            for j in i + 1..k {
                chosen[j] = chosen[j - 1] + 1;
            }
            return true;
        }
    }
    false
}

pub fn randomization(input: &RandomizationInput) -> Result<RandomizationOutput, EngineError> {
    mean_or_median(input.statistic)?;
    let seed = check_seed(input.seed)?;
    let (xs, ys) = (present(&input.first), present(&input.second));
    finite_samples(&[&xs, &ys])?;
    let pooled: Vec<f64> = xs.iter().chain(&ys).copied().collect();
    let n = pooled.len();
    let n1 = xs.len();
    let shift = unit_shift(&pooled);
    let scaled: Vec<f64> = pooled.iter().map(|&v| ldexp(v, shift)).collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| pooled[a].total_cmp(&pooled[b]));
    let largest = pooled.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let splits = Splits { statistic: input.statistic, pooled, scaled, order, n1, shift, tolerance: ldexp(largest, -46) };
    let mut first: Vec<bool> = (0..n).map(|i| i < n1).collect();
    let d0 = splits.difference(&first);
    if !d0.is_finite() {
        return Err(EngineError::new("The values are too large to resample."));
    }
    let exact = match (input.method, splits_count(n, n1)) {
        (Method::Auto, Some(c)) => (c * n as u128 <= EXACT_WORK).then_some(c),
        _ => None,
    };
    let mut differences = Vec::new();
    let mut count = 0u64;
    let method = if let Some(c) = exact {
        let mut chosen: Vec<usize> = (0..n1).collect();
        differences.reserve(c as usize);
        loop {
            first.fill(false);
            for &i in &chosen {
                first[i] = true;
            }
            let d = splits.difference(&first);
            count += u64::from(extreme(d, d0, splits.tolerance, input.alternative));
            differences.push(d);
            if !next_combination(&mut chosen, n) {
                break;
            }
        }
        "exact"
    } else {
        let b = check_resamples(input.resamples, n)?;
        let mut rng = NumpyRandom::new(seed);
        let mut positions: Vec<usize> = Vec::with_capacity(n);
        differences.reserve(b);
        for _ in 0..b {
            positions.clear();
            positions.extend(0..n);
            rng.shuffle(&mut positions);
            first.fill(false);
            for &i in &positions[..n1] {
                first[i] = true;
            }
            let d = splits.difference(&first);
            count += u64::from(extreme(d, d0, splits.tolerance, input.alternative));
            differences.push(d);
        }
        "sampled"
    };
    let total = differences.len() as f64;
    let p = count as f64 / total;
    let average = finite(np_sum(&differences) / total);
    let stdev = if differences.len() > 1 { finite(np_variance(&differences).sqrt()) } else { None };
    sort_floats(&mut differences);
    Ok(RandomizationOutput {
        first: observed(&input.first, &xs),
        second: observed(&input.second, &ys),
        statistic: d0,
        method,
        splits: total,
        extreme: count as f64,
        p,
        error: (method == "sampled").then(|| (p * (1.0 - p) / total).sqrt()),
        average,
        stdev,
        bins: histogram(&differences, 0.0).ok(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combinations_come_in_itertools_order() {
        let mut chosen = vec![0, 1];
        let mut all = vec![chosen.clone()];
        while next_combination(&mut chosen, 4) {
            all.push(chosen.clone());
        }
        assert_eq!(all, vec![vec![0, 1], vec![0, 2], vec![0, 3], vec![1, 2], vec![1, 3], vec![2, 3]]);
    }

    #[test]
    fn order_statistics_interpolate() {
        let sorted = [1.0, 2.0, 4.0, 8.0];
        assert_eq!(order_statistic(&sorted, 0.5), None);
        assert_eq!(order_statistic(&sorted, 1.0), Some(1.0));
        assert_eq!(order_statistic(&sorted, 2.5), Some(3.0));
        assert_eq!(order_statistic(&sorted, 4.0), Some(8.0));
    }
}
