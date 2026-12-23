//! Stat › Nonparametrics: the 1-sample sign test, 1-sample Wilcoxon, Mann-Whitney, Kruskal-Wallis,
//! Mood's median test, Friedman test and runs test.
//!
//! Each reports the p-value common quality software's help describes, a normal approximation with a continuity
//! correction of 0.5 or a chi-square approximation, so that results can be compared, and where the
//! sizes allow the exact p-value too, which the readings take:
//!
//! - 1-sample sign test: of the values other than the hypothesized median h, s lie above it; the
//!   exact p-value is the binomial(n, ½) tail for any n (common quality software's from n = 51 on is the normal
//!   approximation). The interval is common quality software's three: the exact intervals just below and above the
//!   level, and Hettmansperger and Sheather's (1986) nonlinear interpolation between them.
//! - 1-sample Wilcoxon: W, the ranks of |x − h| summed over the values above h (the Walsh averages
//!   above h, and half those equal to it); its exact distribution given the ties for up to 400
//!   values other than h. The estimate is the median of the Walsh averages, and the interval the
//!   order statistics of the Walsh averages whose achieved confidence, from the signed-rank
//!   statistic's exact distribution up to 400 values (beyond, the normal approximation), is the
//!   least at or above the level.
//! - Mann-Whitney: W, the first sample's rank sum (less the hypothesized difference); common quality software's
//!   p-value and, with ties, its tie-adjusted one; the exact distribution given the ties for up to
//!   100 values in all. The estimate is the median of the differences xᵢ − yⱼ, and the interval
//!   their order statistics, as Wilcoxon's.
//! - Kruskal-Wallis, Mood's median test and the Friedman test: chi-square, with the tie-adjusted H
//!   and S where there are ties.
//! - Runs test: the normal approximation, and the exact distribution of the number of runs.
//!
//! The ranks compare values exactly as they are written: x − h and x − δ are worked in decimal from
//! each value's shortest digits (those the worksheet shows, which read back as the same double),
//! so 0.8 − 0.1 ties with 0.7 as it does on paper, and values a unit in the last place apart,
//! whose digits differ, never tie.
//! Rank sums are doubled to be whole, and the statistics are worked from them in integers where the
//! textbook forms would cancel. The exact distributions are counted in doubles (each count within
//! about n units in its last place). The Show-code Python (statlab-report's
//! `scripts/nonparametrics.rs`) computes the same, and scripts/references/nonparametricTests.py
//! holds both to exact counts in Python's integers, mpmath and the published examples.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use statlab_core::pymath::{ldexp, normal_inv_cdf};
use statlab_core::scipy::{binomial_pmf, hypergeometric_pmf, ndtr};
use statlab_core::sum::{fsum, np_quantile_weibull};

use crate::EngineError;
use crate::anova::{remainder, unit_shift};
use crate::basic_tests::{binom_ge, binom_le, chi2_ge, median};
use crate::descriptive::present;
use crate::factor_plots::Factor;
use crate::means_tests::Alternative;
use crate::quality_tools::Whole;

/// Up to how many values other than h the 1-sample Wilcoxon's exact distribution is worked out.
pub const WILCOXON_EXACT: usize = 400;
/// Up to how many values in both samples the Mann-Whitney's exact distribution is worked out.
pub const MANN_WHITNEY_EXACT: usize = 100;

fn missing(values: &[Option<f64>]) -> usize {
    values.iter().filter(|v| v.is_none_or(f64::is_nan)).count()
}

fn check_level(level: f64) -> Result<(), EngineError> {
    if !(0.5..1.0).contains(&level) {
        return Err(EngineError::new("The confidence level must be from 50% to below 100%."));
    }
    Ok(())
}

fn sorted(values: &[f64]) -> Vec<f64> {
    let mut xs = values.to_vec();
    xs.sort_by(f64::total_cmp);
    xs
}

// ---- Exact comparisons and ranks ----------------------------------------------------------------

/// The order of two finite doubles, −0.0 equal to +0.0 as their values are (`total_cmp` would
/// rank −0.0 first, and a column may hold both).
fn same(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

/// A finite value as the decimal it is written as: ±digits × 10^exponent, its shortest digits that
/// read back as the same double (Rust's formatting, as Python's `repr`).
#[derive(Debug, Clone, Copy)]
struct Written {
    negative: bool,
    digits: u64,
    exponent: i32,
}

impl Written {
    fn of(x: f64) -> Self {
        if x == 0.0 {
            return Self { negative: false, digits: 0, exponent: 0 };
        }
        let text = format!("{:e}", x.abs());
        let (mantissa, power) = text.split_once('e').unwrap_or((&text, "0"));
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let digits = format!("{whole}{fraction}").parse().unwrap_or(0);
        Self { negative: x < 0.0, digits, exponent: power.parse::<i32>().unwrap_or(0) - fraction.len() as i32 }
    }
}

/// The lowest exponent among the nonzero values: every one is a whole number of its units.
fn lowest_exponent<'a>(values: impl IntoIterator<Item = &'a Written>) -> i32 {
    values.into_iter().filter(|w| w.digits != 0).map(|w| w.exponent).min().unwrap_or(0)
}

/// A whole number of any size and its sign: a written value in units of 10^base, exactly.
#[derive(Clone)]
struct Signed {
    negative: bool,
    size: Whole,
}

impl Signed {
    fn at(w: Written, base: i32) -> Self {
        let mut size = Whole::from(w.digits);
        if w.digits != 0 {
            size.times_ten_to((w.exponent - base) as u32);
        }
        Self { negative: w.negative && !size.is_zero(), size }
    }

    fn minus(&self, other: &Self) -> Self {
        if self.negative != other.negative {
            return Self { negative: self.negative, size: self.size.add(&other.size) };
        }
        if other.size.less_than(&self.size) {
            Self { negative: self.negative, size: self.size.sub(&other.size) }
        } else {
            let size = other.size.sub(&self.size);
            Self { negative: !self.negative && !size.is_zero(), size }
        }
    }

    fn sign(&self) -> Ordering {
        if self.size.is_zero() {
            Ordering::Equal
        } else if self.negative {
            Ordering::Less
        } else {
            Ordering::Greater
        }
    }

    fn abs(&self) -> Self {
        Self { negative: false, size: self.size.clone() }
    }

    fn order(&self, other: &Self) -> Ordering {
        let sizes = if self.size.less_than(&other.size) {
            Ordering::Less
        } else if other.size.less_than(&self.size) {
            Ordering::Greater
        } else {
            Ordering::Equal
        };
        match (self.sign(), other.sign()) {
            (a, b) if a != b => a.cmp(&b),
            (Ordering::Less, _) => sizes.reverse(),
            _ => sizes,
        }
    }
}

/// Each key's rank from 1, doubled so that a tie's average rank is whole, and Σ(t³ − t) over the
/// sets of tied keys.
fn midranks<T>(keys: &[T], cmp: impl Fn(&T, &T) -> Ordering) -> (Vec<u64>, u128) {
    let mut order: Vec<usize> = (0..keys.len()).collect();
    order.sort_by(|&a, &b| cmp(&keys[a], &keys[b]));
    let mut doubled = vec![0u64; keys.len()];
    let mut tied = 0u128;
    let mut i = 0;
    while i < order.len() {
        let mut j = i;
        while j + 1 < order.len() && cmp(&keys[order[j + 1]], &keys[order[i]]) == Ordering::Equal {
            j += 1;
        }
        for &k in &order[i..=j] {
            doubled[k] = (i + j + 2) as u64;
        }
        let t = (j - i + 1) as u128;
        tied += t * t * t - t;
        i = j + 1;
    }
    (doubled, tied)
}

fn value_ranks(values: &[f64]) -> (Vec<u64>, u128) {
    midranks(values, |a, b| same(*a, *b))
}

// ---- Exact distributions ------------------------------------------------------------------------

/// How many of the 2ⁿ subsets of the weights add up to each total.
fn subset_sums(weights: &[u64]) -> Vec<f64> {
    let total: u64 = weights.iter().sum();
    let mut counts = vec![0.0; total as usize + 1];
    counts[0] = 1.0;
    let mut reach = 0usize;
    for &w in weights {
        let w = w as usize;
        for s in (w..=reach + w).rev() {
            counts[s] += counts[s - w];
        }
        reach += w;
    }
    counts
}

/// How many subsets of r of the weights add up to each total.
fn chosen_sums(weights: &[u64], r: usize) -> Vec<f64> {
    let mut largest = weights.to_vec();
    largest.sort_unstable();
    let total: u64 = largest.iter().rev().take(r).sum();
    let width = total as usize + 1;
    let mut counts = vec![0.0; (r + 1) * width];
    counts[0] = 1.0;
    for (seen, &w) in weights.iter().enumerate() {
        let w = w as usize;
        for c in (1..=r.min(seen + 1)).rev() {
            let (below, here) = counts.split_at_mut(c * width);
            let below = &below[(c - 1) * width..];
            for s in (w..width).rev() {
                here[s] += below[s - w];
            }
        }
    }
    counts.split_off(r * width)
}

/// P(T ≤ t) and P(T ≥ t) from T's counts.
fn tails(counts: &[f64], t: usize) -> (f64, f64) {
    let whole = fsum(counts.iter().copied());
    let below = fsum(counts[..=t.min(counts.len() - 1)].iter().copied());
    let above = if t < counts.len() { fsum(counts[t..].iter().copied()) } else { 0.0 };
    (below / whole, above / whole)
}

fn exact_p(counts: &[f64], observed: usize, alternative: Alternative) -> f64 {
    let (below, above) = tails(counts, observed);
    match alternative {
        Alternative::Greater => above,
        Alternative::Less => below,
        Alternative::NotEqual => (2.0 * below.min(above)).min(1.0),
    }
}

/// common quality software's normal approximation with a continuity correction of 0.5, for a statistic w whose
/// mean and variance under the null hypothesis are given; for ≠ it takes the smaller of w and
/// total − w.
fn normal_p(w: f64, mean: f64, variance: f64, alternative: Alternative, total: f64) -> Option<f64> {
    if variance.is_nan() || variance <= 0.0 {
        return None;
    }
    let sd = variance.sqrt();
    Some(match alternative {
        Alternative::Greater => ndtr(-((w - 0.5 - mean) / sd)),
        Alternative::Less => ndtr((w + 0.5 - mean) / sd),
        Alternative::NotEqual => (2.0 * ndtr((w.min(total - w) + 0.5 - mean) / sd)).min(1.0),
    })
}

/// The largest k ≥ 1, with k ≤ M + 1 − k, whose interval of order statistics k and M + 1 − k has
/// an achieved confidence 1 − 2·P(T ≤ k − 1) of at least the level, and that confidence: from the
/// counts of T's distribution without ties (T from 0 to M), or, without them, the normal
/// approximation with a continuity correction, P(T ≤ k − 1) ≈ Φ((k − 0.5 − M/2)/σ).
fn interval_index(counts: Option<&[f64]>, level: f64, total: u64, variance: f64) -> (u64, f64) {
    let fits = |k: u64| 2 * k <= total + 1;
    match counts {
        Some(counts) => {
            let whole = fsum(counts.iter().copied());
            // P(T ≤ k − 1)'s count, summed with Neumaier's compensation as k grows.
            let (mut k, mut below, mut carry) = (1u64, counts[0], 0.0f64);
            let achieved = |below: f64, carry: f64| 1.0 - 2.0 * ((below + carry) / whole);
            while fits(k + 1) {
                let term = counts[k as usize];
                let sum = below + term;
                let lost = if below.abs() >= term.abs() { (below - sum) + term } else { (term - sum) + below };
                if achieved(sum, carry + lost) < level {
                    break;
                }
                (below, carry, k) = (sum, carry + lost, k + 1);
            }
            (k, achieved(below, carry))
        }
        None => {
            let sd = variance.sqrt();
            let mean = total as f64 / 2.0;
            let confidence = |k: u64| 1.0 - 2.0 * ndtr((k as f64 - 0.5 - mean) / sd);
            // Φ((k − 0.5 − M/2)/σ) ≤ (1 − γ)/2 where k ≤ M/2 + 0.5 + σ·Φ⁻¹((1 − γ)/2).
            let start = (mean + 0.5 + sd * normal_inv_cdf((1.0 - level) / 2.0)).floor();
            let mut k = if start >= 1.0 { start as u64 } else { 1 };
            while k > 1 && confidence(k) < level {
                k -= 1;
            }
            while fits(k + 1) && confidence(k + 1) >= level {
                k += 1;
            }
            (k, confidence(k))
        }
    }
}

// ---- Order statistics of pairwise averages and differences --------------------------------------

/// A double's place in the order of the doubles, as a whole number.
fn order_key(x: f64) -> u64 {
    let bits = x.to_bits();
    if bits >> 63 == 1 { !bits } else { bits | 1 << 63 }
}

fn from_order_key(key: u64) -> f64 {
    f64::from_bits(if key >> 63 == 1 { key & !(1 << 63) } else { !key })
}

/// The smallest double t in [low, high] with at least k of the values at or below it, by halving
/// the doubles between: the k-th smallest of values that `count` counts.
fn kth(k: u64, low: f64, high: f64, count: impl Fn(f64) -> u64) -> f64 {
    let (mut lo, mut hi) = (order_key(low), order_key(high));
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if count(from_order_key(mid)) >= k { hi = mid } else { lo = mid + 1 }
    }
    from_order_key(lo) + 0.0
}

/// The k-th smallest Walsh average (xᵢ + xⱼ)/2, i ≤ j, of sorted values.
fn walsh_kth(xs: &[f64], k: u64) -> f64 {
    let n = xs.len();
    let average = |i: usize, j: usize| (xs[i] + xs[j]) * 0.5;
    let count = |t: f64| {
        let (mut j, mut c) = (n, 0u64);
        for i in 0..n {
            while j > i && average(i, j - 1) > t {
                j -= 1;
            }
            if j <= i {
                break;
            }
            c += (j - i) as u64;
        }
        c
    };
    kth(k, xs[0], xs[n - 1], count)
}

/// The k-th smallest difference xᵢ − yⱼ of sorted samples.
fn difference_kth(xs: &[f64], ys: &[f64], k: u64) -> f64 {
    let m = ys.len();
    let count = |t: f64| {
        let (mut j, mut c) = (0usize, 0u64);
        for &x in xs {
            while j < m && x - ys[j] > t {
                j += 1;
            }
            c += (m - j) as u64;
        }
        c
    };
    kth(k, xs[0] - ys[m - 1], xs[xs.len() - 1] - ys[0], count)
}

/// The median of M ordered values from their k-th: the middle one, or the two middle ones' mean.
fn middle(total: u64, kth: impl Fn(u64) -> f64) -> f64 {
    if total % 2 == 1 { kth(total.div_ceil(2)) } else { (kth(total / 2) + kth(total / 2 + 1)) * 0.5 }
}

// ---- 1-sample sign test and 1-sample Wilcoxon ---------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OneSampleInput {
    /// Each column's values; a missing one is null.
    pub samples: Vec<Vec<Option<f64>>>,
    /// The hypothesized median; none for only the interval.
    pub median: Option<f64>,
    pub alternative: Alternative,
    pub level: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SignInterval {
    pub lower: f64,
    pub upper: f64,
    pub confidence: f64,
    /// `lower` (the exact interval with confidence at or below the level), `interpolated` or
    /// `upper` (the exact one above it).
    pub kind: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SignRow {
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    pub median: f64,
    pub below: Option<usize>,
    pub equal: Option<usize>,
    pub above: Option<usize>,
    pub p: Option<f64>,
    pub normal_p: Option<f64>,
    pub intervals: Vec<SignInterval>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SignOutput {
    pub samples: Vec<SignRow>,
}

/// P(B ≤ j) for B binomial(n, ½).
fn half_cdf(j: i64, n: usize) -> f64 {
    if j < 0 { 0.0 } else { binom_le(j as f64, n as f64, 0.5) }
}

/// The sign test's intervals for the median at this level, from the sorted values.
pub(crate) fn sign_intervals(xs: &[f64], level: f64) -> Vec<SignInterval> {
    let n = xs.len();
    let target = (1.0 - level) / 2.0;
    // d, the largest whole number with P(B ≤ d − 1) below (1 − γ)/2.
    let (mut lo, mut hi) = (0i64, n as i64);
    while lo < hi {
        let mid = lo + (hi - lo + 1) / 2;
        if half_cdf(mid - 1, n) < target { lo = mid } else { hi = mid - 1 }
    }
    let d = lo as usize;
    let first = 1.0 - 2.0 * half_cdf(d as i64, n);
    if d == 0 {
        return vec![SignInterval { lower: xs[0], upper: xs[n - 1], confidence: first, kind: "lower" }];
    }
    let third = 1.0 - 2.0 * half_cdf(d as i64 - 1, n);
    // I = (γ(d) − γ)/(γ(d) − γ(d+1)): its numerator from 1 − γ, exact for γ ≥ ½, and its
    // denominator the binomial probability of d, so neither cancels.
    let i = ((1.0 - level) - 2.0 * half_cdf(d as i64 - 1, n)) / (2.0 * binomial_pmf(d as f64, n as f64, 0.5));
    let (nf, df) = (n as f64, d as f64);
    let lambda = (nf - df) * i / (df + (nf - 2.0 * df) * i);
    let shift = unit_shift(xs);
    let x = |k: usize| ldexp(xs[k - 1], shift);
    let lower = ldexp(x(d) + lambda * (x(d + 1) - x(d)), -shift);
    let upper = ldexp(x(n - d + 1) - lambda * (x(n - d + 1) - x(n - d)), -shift);
    vec![
        SignInterval { lower: xs[d], upper: xs[n - d - 1], confidence: first, kind: "lower" },
        SignInterval { lower, upper, confidence: level, kind: "interpolated" },
        SignInterval { lower: xs[d - 1], upper: xs[n - d], confidence: third, kind: "upper" },
    ]
}

fn samples_of(input: &OneSampleInput) -> Result<Vec<(Vec<f64>, usize)>, EngineError> {
    if input.samples.is_empty() {
        return Err(EngineError::new("Choose at least one column."));
    }
    check_level(input.level)?;
    if input.median.is_some_and(|h| !h.is_finite()) {
        return Err(EngineError::new("The hypothesized median must be a number."));
    }
    input
        .samples
        .iter()
        .map(|values| {
            let xs = sorted(&present(values));
            if xs.is_empty() || xs.iter().any(|x| x.is_infinite()) {
                return Err(EngineError::new("Each column needs at least one value, and every value must be finite."));
            }
            Ok((xs, missing(values)))
        })
        .collect()
}

pub fn sign(input: &OneSampleInput) -> Result<SignOutput, EngineError> {
    let mut samples = Vec::new();
    for (xs, missing) in samples_of(input)? {
        let mut row = SignRow {
            n: xs.len(),
            missing,
            median: median(&xs),
            below: None,
            equal: None,
            above: None,
            p: None,
            normal_p: None,
            intervals: sign_intervals(&xs, input.level),
        };
        if let Some(h) = input.median {
            let below = xs.iter().filter(|&&x| x < h).count();
            let above = xs.iter().filter(|&&x| x > h).count();
            let n = below + above;
            (row.below, row.equal, row.above) = (Some(below), Some(xs.len() - n), Some(above));
            if n > 0 {
                let (s, nf) = (above as f64, n as f64);
                row.p = Some(match input.alternative {
                    Alternative::Greater => binom_ge(s, nf, 0.5),
                    Alternative::Less => binom_le(s, nf, 0.5),
                    Alternative::NotEqual => (2.0 * binom_le(s.min(nf - s), nf, 0.5)).min(1.0),
                });
                row.normal_p = normal_p(s, nf / 2.0, nf / 4.0, input.alternative, nf);
            }
        }
        samples.push(row);
    }
    Ok(SignOutput { samples })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WilcoxonRow {
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    /// How many values differ from h.
    pub n_test: Option<usize>,
    pub statistic: Option<f64>,
    /// The median of the Walsh averages.
    pub median: f64,
    pub p: Option<f64>,
    pub normal_p: Option<f64>,
    pub lower: f64,
    pub upper: f64,
    pub confidence: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WilcoxonOutput {
    pub samples: Vec<WilcoxonRow>,
}

pub fn wilcoxon(input: &OneSampleInput) -> Result<WilcoxonOutput, EngineError> {
    let mut samples = Vec::new();
    for (xs, missing) in samples_of(input)? {
        let n_all = xs.len();
        let shift = unit_shift(&xs);
        let scaled: Vec<f64> = xs.iter().map(|&x| ldexp(x, shift)).collect();
        let back = |v: f64| ldexp(v, -shift);
        let m_all = (n_all * (n_all + 1) / 2) as u64;
        let ranks: Vec<u64> = (1..=n_all as u64).collect();
        let counts = (n_all <= WILCOXON_EXACT).then(|| subset_sums(&ranks));
        let variance = n_all as f64 * (n_all as f64 + 1.0) * (2.0 * n_all as f64 + 1.0) / 24.0;
        let (k, confidence) = interval_index(counts.as_deref(), input.level, m_all, variance);
        let mut row = WilcoxonRow {
            n: n_all,
            missing,
            n_test: None,
            statistic: None,
            median: back(middle(m_all, |k| walsh_kth(&scaled, k))),
            p: None,
            normal_p: None,
            lower: back(walsh_kth(&scaled, k)),
            upper: back(walsh_kth(&scaled, m_all + 1 - k)),
            confidence,
        };
        if let Some(h) = input.median {
            let written: Vec<Written> = xs.iter().chain([&h]).map(|&x| Written::of(x)).collect();
            let base = lowest_exponent(&written);
            let h = Signed::at(written[xs.len()], base);
            let deviations: Vec<Signed> =
                written[..xs.len()].iter().map(|&x| Signed::at(x, base).minus(&h)).filter(|d| d.sign() != Ordering::Equal).collect();
            let n = deviations.len();
            let magnitudes: Vec<Signed> = deviations.iter().map(Signed::abs).collect();
            let (ranks, _) = midranks(&magnitudes, Signed::order);
            let w2: u64 = ranks.iter().zip(&deviations).filter(|(_, d)| d.sign() == Ordering::Greater).map(|(r, _)| r).sum();
            row.n_test = Some(n);
            row.statistic = Some(w2 as f64 / 2.0);
            if n > 0 {
                let nf = n as f64;
                let total = nf * (nf + 1.0) / 2.0;
                row.normal_p = normal_p(w2 as f64 / 2.0, total / 2.0, nf * (nf + 1.0) * (2.0 * nf + 1.0) / 24.0, input.alternative, total);
                if n <= WILCOXON_EXACT {
                    row.p = Some(exact_p(&subset_sums(&ranks), w2 as usize, input.alternative));
                }
            }
        }
        samples.push(row);
    }
    Ok(WilcoxonOutput { samples })
}

// ---- Mann-Whitney -------------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MannWhitneyInput {
    pub first: Vec<Option<f64>>,
    pub second: Vec<Option<f64>>,
    /// The hypothesized difference of the medians, first less second.
    pub hypothesized: f64,
    pub alternative: Alternative,
    pub level: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SampleSummary {
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    pub median: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MannWhitneyOutput {
    pub first: SampleSummary,
    pub second: SampleSummary,
    /// The median of the differences xᵢ − yⱼ.
    pub estimate: f64,
    pub lower: f64,
    pub upper: f64,
    pub confidence: f64,
    /// The first sample's rank sum.
    pub statistic: f64,
    pub p: Option<f64>,
    pub normal_p: Option<f64>,
    /// With ties, the normal approximation with the tie-adjusted variance.
    pub adjusted_p: Option<f64>,
}

pub fn mann_whitney(input: &MannWhitneyInput) -> Result<MannWhitneyOutput, EngineError> {
    check_level(input.level)?;
    let (xs, ys) = (sorted(&present(&input.first)), sorted(&present(&input.second)));
    if xs.is_empty() || ys.is_empty() || xs.iter().chain(&ys).any(|v| v.is_infinite()) {
        return Err(EngineError::new("Each sample needs at least one value, and every value must be finite."));
    }
    if !input.hypothesized.is_finite() {
        return Err(EngineError::new("The hypothesized difference must be a number."));
    }
    let (n, m) = (xs.len(), ys.len());
    let big_n = n + m;
    let (nf, mf, bf) = (n as f64, m as f64, big_n as f64);

    // The test: ranks of x − δ and y together, compared exactly.
    let written: Vec<Written> = xs.iter().chain(&ys).chain([&input.hypothesized]).map(|&x| Written::of(x)).collect();
    let base = lowest_exponent(&written);
    let delta = Signed::at(written[big_n], base);
    let keys: Vec<Signed> = written[..n]
        .iter()
        .map(|&x| Signed::at(x, base).minus(&delta))
        .chain(written[n..big_n].iter().map(|&y| Signed::at(y, base)))
        .collect();
    let (ranks, tied) = midranks(&keys, Signed::order);
    let w2: u64 = ranks[..n].iter().sum();
    let w = w2 as f64 / 2.0;
    let (mean, total) = (nf * (bf + 1.0) / 2.0, nf * (bf + 1.0));
    let variance = nf * mf * (bf + 1.0) / 12.0;
    let adjusted = nf * mf / 12.0 * ((bf + 1.0) - tied as f64 / (bf * (bf - 1.0)));
    let exact = big_n <= MANN_WHITNEY_EXACT;
    let p = exact.then(|| {
        // The smaller sample's rank sum is counted; the first's is the whole less it.
        if n <= m {
            exact_p(&chosen_sums(&ranks, n), w2 as usize, input.alternative)
        } else {
            let whole = (big_n * (big_n + 1)) as u64;
            let flipped = match input.alternative {
                Alternative::Greater => Alternative::Less,
                Alternative::Less => Alternative::Greater,
                Alternative::NotEqual => Alternative::NotEqual,
            };
            exact_p(&chosen_sums(&ranks, m), (whole - w2) as usize, flipped)
        }
    });

    // The estimate and interval from the differences.
    let shift = unit_shift(xs.iter().chain(&ys));
    let (sx, sy): (Vec<f64>, Vec<f64>) = (xs.iter().map(|&x| ldexp(x, shift)).collect(), ys.iter().map(|&y| ldexp(y, shift)).collect());
    let back = |v: f64| ldexp(v, -shift);
    let pairs = (n * m) as u64;
    let counts = exact.then(|| {
        let r = n.min(m);
        let ranks: Vec<u64> = (1..=big_n as u64).collect();
        chosen_sums(&ranks, r).split_off(r * (r + 1) / 2)
    });
    let (k, confidence) = interval_index(counts.as_deref(), input.level, pairs, variance);
    let estimate = back(middle(pairs, |k| difference_kth(&sx, &sy, k)));
    let (lower, upper) = (back(difference_kth(&sx, &sy, k)), back(difference_kth(&sx, &sy, pairs + 1 - k)));
    // A difference past the largest double, such as 1.7e308 − (−1e308), has no value to show.
    if !(estimate.is_finite() && lower.is_finite() && upper.is_finite()) {
        return Err(EngineError::new("The differences between the samples are too large to work out."));
    }
    Ok(MannWhitneyOutput {
        first: SampleSummary { n, missing: missing(&input.first), median: median(&xs) },
        second: SampleSummary { n: m, missing: missing(&input.second), median: median(&ys) },
        estimate,
        lower,
        upper,
        confidence,
        statistic: w,
        p,
        normal_p: normal_p(w, mean, variance, input.alternative, total),
        adjusted_p: if tied > 0 { normal_p(w, mean, adjusted, input.alternative, total) } else { None },
    })
}

// ---- Kruskal-Wallis and Mood's median test ------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupsInput {
    pub response: Vec<Option<f64>>,
    pub factor: Factor,
}

/// Each level's values, the levels with values, and the rows missing the response or the level.
type Groups = (Vec<Vec<f64>>, Vec<usize>, usize);

fn groups(input: &GroupsInput) -> Result<Groups, EngineError> {
    let factor = &input.factor;
    let mut groups = vec![Vec::new(); factor.levels];
    let mut lost = 0;
    for i in 0..input.response.len().max(factor.of.len()) {
        let value = input.response.get(i).copied().flatten().filter(|v| !v.is_nan());
        let level = factor.of.get(i).copied().flatten();
        match (value, level) {
            (Some(value), Some(level)) => {
                if level >= factor.levels {
                    return Err(EngineError::new("A row names a level the factor does not have."));
                }
                if value.is_infinite() {
                    return Err(EngineError::new("Every value must be finite."));
                }
                groups[level].push(value);
            }
            _ => lost += 1,
        }
    }
    let kept: Vec<usize> = (0..factor.levels).filter(|&j| !groups[j].is_empty()).collect();
    if kept.len() < 2 {
        return Err(EngineError::new("The test needs at least two levels with values."));
    }
    Ok((groups, kept, lost))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KruskalLevel {
    pub level: usize,
    #[serde(rename = "N")]
    pub n: usize,
    pub median: f64,
    pub mean_rank: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KruskalOutput {
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    pub levels: Vec<KruskalLevel>,
    pub h: f64,
    pub df: usize,
    pub p: f64,
    pub h_adjusted: Option<f64>,
    pub p_adjusted: Option<f64>,
}

pub fn kruskal_wallis(input: &GroupsInput) -> Result<KruskalOutput, EngineError> {
    let (groups, kept, lost) = groups(input)?;
    let values: Vec<f64> = kept.iter().flat_map(|&j| groups[j].iter().copied()).collect();
    let big_n = values.len();
    let (ranks, tied) = value_ranks(&values);
    let bf = big_n as f64;
    let (mut levels, mut terms, mut start) = (Vec::new(), Vec::new(), 0);
    for &j in &kept {
        let nj = groups[j].len();
        let r2: u64 = ranks[start..start + nj].iter().sum();
        start += nj;
        // 2nⱼ(R̄ⱼ − R̄) = 2Rⱼ − nⱼ(N + 1), whole.
        let d = r2 as i128 - (nj * (big_n + 1)) as i128;
        let nf = nj as f64;
        terms.push((d * d) as f64 / nf);
        levels.push(KruskalLevel {
            level: j,
            n: nj,
            median: median(&groups[j]),
            mean_rank: r2 as f64 / (2.0 * nf),
            z: (d as f64 / (2.0 * nf)) / ((bf + 1.0) * (bf - nf) / (12.0 * nf)).sqrt(),
        });
    }
    // H = 12/(N(N + 1))·Σ nⱼ(R̄ⱼ − R̄)² = 3/(N(N + 1))·Σ (2Rⱼ − nⱼ(N + 1))²/nⱼ.
    let h = 3.0 * fsum(terms) / (bf * (bf + 1.0));
    let df = kept.len() - 1;
    let cubes = (big_n as u128).pow(3) - big_n as u128;
    let h_adjusted = (tied > 0 && tied < cubes).then(|| h * (cubes as f64 / (cubes - tied) as f64));
    Ok(KruskalOutput {
        n: big_n,
        missing: lost,
        levels,
        h,
        df,
        p: chi2_ge(h, df as f64),
        h_adjusted,
        p_adjusted: h_adjusted.map(|h| chi2_ge(h, df as f64)),
    })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MoodLevel {
    pub level: usize,
    #[serde(rename = "N")]
    pub n: usize,
    pub median: f64,
    /// How many values are at or below the overall median, and above it.
    pub below: usize,
    pub above: usize,
    /// Q3 − Q1.
    pub iqr: f64,
    /// The sign test's interpolated 95% interval for the median, or the widest one there is.
    pub lower: f64,
    pub upper: f64,
    pub confidence: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MoodOutput {
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    pub overall: f64,
    pub levels: Vec<MoodLevel>,
    pub statistic: Option<f64>,
    pub df: usize,
    pub p: Option<f64>,
}

pub fn mood_median(input: &GroupsInput) -> Result<MoodOutput, EngineError> {
    let (groups, kept, lost) = groups(input)?;
    let values: Vec<f64> = kept.iter().flat_map(|&j| groups[j].iter().copied()).collect();
    let big_n = values.len();
    let overall = median(&values);
    let mut levels = Vec::new();
    for &j in &kept {
        let xs = sorted(&groups[j]);
        let below = xs.iter().filter(|&&x| x <= overall).count();
        let intervals = sign_intervals(&xs, 0.95);
        let chosen = &intervals[if intervals.len() == 3 { 1 } else { 0 }];
        levels.push(MoodLevel {
            level: j,
            n: xs.len(),
            median: median(&xs),
            below,
            above: xs.len() - below,
            iqr: np_quantile_weibull(&xs, 0.75) - np_quantile_weibull(&xs, 0.25),
            lower: chosen.lower,
            upper: chosen.upper,
            confidence: chosen.confidence,
        });
    }
    let rows = [levels.iter().map(|l| l.below).sum::<usize>(), levels.iter().map(|l| l.above).sum::<usize>()];
    let statistic = (rows[0] > 0 && rows[1] > 0).then(|| {
        let total = big_n as i128;
        fsum(levels.iter().flat_map(|level| {
            [(level.below, rows[0]), (level.above, rows[1])].map(|(o, r)| {
                // (O − E)²/E = (O·N − R·C)²/(N·R·C), its numerator whole.
                let deviation = (o as i128 * total - (r * level.n) as i128) as f64;
                deviation * deviation / (big_n as f64 * r as f64 * level.n as f64)
            })
        }))
    });
    let df = kept.len() - 1;
    Ok(MoodOutput { n: big_n, missing: lost, overall, levels, statistic, df, p: statistic.map(|s| chi2_ge(s, df as f64)) })
}

// ---- Friedman -----------------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FriedmanInput {
    pub response: Vec<Option<f64>>,
    pub treatment: Factor,
    pub block: Factor,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FriedmanTreatment {
    pub level: usize,
    #[serde(rename = "N")]
    pub n: usize,
    /// Doksum's estimate of the treatment's median.
    pub median: f64,
    pub rank_sum: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FriedmanOutput {
    pub blocks: usize,
    /// Blocks left out for missing a treatment.
    pub dropped: usize,
    pub missing: usize,
    pub grand_median: f64,
    pub treatments: Vec<FriedmanTreatment>,
    pub s: f64,
    pub df: usize,
    pub p: f64,
    pub s_adjusted: Option<f64>,
    pub p_adjusted: Option<f64>,
}

pub fn friedman(input: &FriedmanInput) -> Result<FriedmanOutput, EngineError> {
    let (treatment, block) = (&input.treatment, &input.block);
    let mut cells: Vec<Vec<Option<f64>>> = vec![vec![None; treatment.levels]; block.levels];
    let mut lost = 0;
    for i in 0..input.response.len().max(treatment.of.len()).max(block.of.len()) {
        let value = input.response.get(i).copied().flatten().filter(|v| !v.is_nan());
        let (t, b) = (treatment.of.get(i).copied().flatten(), block.of.get(i).copied().flatten());
        let (Some(value), Some(t), Some(b)) = (value, t, b) else {
            lost += 1;
            continue;
        };
        if t >= treatment.levels || b >= block.levels {
            return Err(EngineError::new("A row names a level the treatment or block does not have."));
        }
        if value.is_infinite() {
            return Err(EngineError::new("Every value must be finite."));
        }
        if cells[b][t].replace(value).is_some() {
            return Err(EngineError::new("Each block may have only one value for each treatment."));
        }
    }
    let used: Vec<usize> = (0..treatment.levels).filter(|&t| cells.iter().any(|row| row[t].is_some())).collect();
    let present_blocks: Vec<usize> = (0..block.levels).filter(|&b| cells[b].iter().any(Option::is_some)).collect();
    let kept: Vec<Vec<f64>> =
        present_blocks.iter().filter_map(|&b| used.iter().map(|&t| cells[b][t]).collect::<Option<Vec<f64>>>()).collect();
    let (k, nb) = (used.len(), kept.len());
    if k < 2 || nb < 2 {
        return Err(EngineError::new("The test needs at least two treatments and two blocks with a value for every treatment."));
    }
    let mut sums = vec![0u64; k];
    let mut tied = 0u128;
    for row in &kept {
        let (ranks, t) = value_ranks(row);
        for (sum, r) in sums.iter_mut().zip(ranks) {
            *sum += r;
        }
        tied += t;
    }
    // S = 12/(bk(k + 1))·Σ(Rⱼ − b(k + 1)/2)² = 3/(bk(k + 1))·Σ(2Rⱼ − b(k + 1))².
    let squares = fsum(sums.iter().map(|&s| {
        let d = (s as i128 - (nb * (k + 1)) as i128) as f64;
        d * d
    }));
    let (kf, bf) = (k as f64, nb as f64);
    let s = 3.0 * squares / (bf * kf * (kf + 1.0));
    let whole = (nb * (k * k * k - k)) as u128;
    let s_adjusted = (tied > 0 && tied < whole).then(|| s * (whole as f64 / (whole - tied) as f64));
    // Doksum's estimates: each treatment's effect is the mean of its pairwise median differences.
    let effects: Vec<f64> =
        (0..k).map(|t| fsum((0..k).map(|u| median(&kept.iter().map(|row| row[t] - row[u]).collect::<Vec<_>>()))) / kf).collect();
    let block_medians: Vec<f64> =
        kept.iter().map(|row| median(&row.iter().zip(&effects).map(|(x, e)| x - e).collect::<Vec<_>>())).collect();
    let grand = median(&block_medians);
    let df = k - 1;
    Ok(FriedmanOutput {
        blocks: nb,
        dropped: present_blocks.len() - nb,
        missing: lost,
        grand_median: grand,
        treatments: used
            .iter()
            .enumerate()
            .map(|(j, &level)| FriedmanTreatment { level, n: nb, median: effects[j] + grand, rank_sum: sums[j] as f64 / 2.0 })
            .collect(),
        s,
        df,
        p: chi2_ge(s, df as f64),
        s_adjusted,
        p_adjusted: s_adjusted.map(|s| chi2_ge(s, df as f64)),
    })
}

// ---- Runs test ----------------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunsInput {
    pub samples: Vec<Vec<Option<f64>>>,
    /// The value runs are counted above and at or below; none for each column's mean.
    pub above: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunsRow {
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    pub k: f64,
    pub runs: usize,
    pub above: usize,
    pub below: usize,
    pub expected: f64,
    pub p: Option<f64>,
    pub normal_p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunsOutput {
    pub samples: Vec<RunsRow>,
}

/// P(R = r) for R runs of a values above and b at or below, both at least 1.
fn runs_probability(r: usize, a: usize, b: usize) -> f64 {
    let (af, bf) = (a as f64, b as f64);
    let (n, s) = (af + bf, (r / 2) as f64);
    let pairs = n * (n - 1.0);
    if a == 1 || b == 1 {
        return match r {
            2 => 2.0 / n,
            3 => (n - 2.0) / n,
            _ => 0.0,
        };
    }
    if r.is_multiple_of(2) {
        // 2·C(A−1, s−1)·C(B−1, s−1)/C(N, A).
        2.0 * (af * bf / pairs) * hypergeometric_pmf(s - 1.0, af - 1.0, bf - 1.0, bf - 1.0)
    } else {
        // [C(A−1, s)·C(B−1, s−1) + C(A−1, s−1)·C(B−1, s)]/C(N, A).
        af * (af - 1.0) / pairs * hypergeometric_pmf(s, af - 1.0, bf - 1.0, bf)
            + bf * (bf - 1.0) / pairs * hypergeometric_pmf(s, bf - 1.0, af - 1.0, af)
    }
}

pub fn runs(input: &RunsInput) -> Result<RunsOutput, EngineError> {
    if input.samples.is_empty() {
        return Err(EngineError::new("Choose at least one column."));
    }
    if input.above.is_some_and(|k| !k.is_finite()) {
        return Err(EngineError::new("The value to count runs about must be a number."));
    }
    let mut samples = Vec::new();
    for values in &input.samples {
        let xs = present(values);
        if xs.is_empty() || xs.iter().any(|x| x.is_infinite()) {
            return Err(EngineError::new("Each column needs at least one value, and every value must be finite."));
        }
        let n = xs.len();
        let k = input.above.unwrap_or_else(|| {
            let rough = fsum(xs.iter().copied()) / n as f64;
            rough + remainder(&xs, rough)
        });
        let signs: Vec<bool> = xs.iter().map(|&x| x > k).collect();
        let a = signs.iter().filter(|&&s| s).count();
        let b = n - a;
        let runs = 1 + signs.windows(2).filter(|pair| pair[0] != pair[1]).count();
        let (af, bf, nf) = (a as f64, b as f64, n as f64);
        let expected = (2.0 * af * bf + nf) / nf;
        let mut row = RunsRow { n, missing: missing(values), k, runs, above: a, below: b, expected, p: None, normal_p: None };
        if a > 0 && b > 0 {
            let product = 2 * a as i128 * b as i128;
            // R − E = (N·R − 2AB − N)/N, its numerator whole, and Var·N² = 2AB(2AB − N)/(N − 1).
            let centre = product + n as i128;
            let numerator = n as i128 * runs as i128 - centre;
            let spread = product as f64 * (product - n as i128) as f64 / (nf - 1.0);
            if spread > 0.0 {
                let z = numerator as f64 / spread.sqrt();
                row.normal_p = Some(2.0 * ndtr(-z.abs()));
            }
            let far = numerator.abs();
            row.p = Some(fsum(
                (2..=2 * a.min(b) + 1).filter(|&r| (n as i128 * r as i128 - centre).abs() >= far).map(|r| runs_probability(r, a, b)),
            ));
        }
        samples.push(row);
    }
    Ok(RunsOutput { samples })
}
