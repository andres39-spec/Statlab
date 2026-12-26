//! Stat › Basic Statistics › Correlation, Covariance, Outlier Test and Goodness-of-Fit Test for
//! Poisson, by the methods common quality software's help describes:
//!
//! - Correlation: Pearson's r, or Spearman's (Pearson's on the ranks, ties given their average
//!   rank), over the rows where both columns have a value; the interval from Fisher's z,
//!   tanh(atanh(r) ± z·se), with se = 1/√(n − 3) for Pearson's and Bonett and Wright's (2000)
//!   √((1 + r²/2)/(n − 3)) for Spearman's; and the p-value of r = 0, 2·P(T > |t|) with
//!   t = r·√((n − 2)/(1 − r²)) on n − 2 degrees of freedom, as I(1 − r²; (n − 2)/2, 1/2). Near
//!   |r| = 1, 1 − r² is the residual sum of squares over Σ(y − ȳ)², which keeps its digits where
//!   (1 − r)(1 + r) would not.
//! - Covariance: Σ(x − x̄)(y − ȳ)/(n − 1) over the rows where both columns have a value.
//! - Outlier test, Grubbs': G = (ȳ − y₍₁₎)/s, (y₍ₙ₎ − ȳ)/s, or the larger of the two, and the
//!   p-value n·P(T > t), or 2n·P(T > t) for either end, at most 1, where t² = n(n − 2)G²/((n − 1)²
//!   − nG²) on n − 2 degrees of freedom, so P(T > t) = I(1 − w; (n − 2)/2, 1/2)/2 with
//!   w = nG²/(n − 1)².
//! - Outlier test, Dixon's: with the values sorted, r_ij = (x₍ₙ₎ − x₍ₙ₋ᵢ₎)/(x₍ₙ₎ − x₍ⱼ₊₁₎) for the
//!   largest value and (x₍ᵢ₊₁₎ − x₍₁₎)/(x₍ₙ₋ⱼ₎ − x₍₁₎) for the smallest (r10, r11, r12, r20, r21
//!   and r22), n ≥ i + j + 2; the p-value P(R > r) for normal data (statlab-core's `dixon.rs`), or
//!   for either end the larger ratio with twice its p-value, at most 1, as King (1953) proposed
//!   (exact for r10 from r = 0.5 on, where both ends cannot pass r at once).
//! - Goodness-of-fit test for Poisson: the mean from the data or a historical one; a first
//!   category "≤ x" expecting at least 2, a last "≥ x" expecting more than 2, and the integers
//!   between, grouped where one alone expects fewer than 2; each category's probability from the
//!   Poisson distribution (the last one's as its own upper tail); the chi-square test on k − 2
//!   degrees of freedom, k − 1 with a historical mean.
//!
//! The Show-code Python (statlab-report's `scripts/association.rs`) computes the same with SciPy,
//! and scripts/references/associationTests.py holds both to mpmath and the published examples.

use serde::{Deserialize, Serialize};
use statlab_core::dixon::{dixon_ratios, dixon_sf};
use statlab_core::incomplete::{beta_inc, gamma_inc};
use statlab_core::pymath::normal_inv_cdf;
use statlab_core::scipy::poisson_pmf;
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::descriptive::present;

/// The mean, corrected once by the mean of the deviations from it.
fn mean_of(data: &[f64]) -> f64 {
    let n = data.len() as f64;
    let mean = fsum(data.iter().copied()) / n;
    mean + fsum(data.iter().map(|v| v - mean)) / n
}

/// The rows where both columns have a value.
fn both(x: &[Option<f64>], y: &[Option<f64>]) -> (Vec<f64>, Vec<f64>) {
    let finite = |v: &Option<f64>| v.filter(|v| !v.is_nan());
    x.iter().zip(y).filter_map(|(a, b)| Some((finite(a)?, finite(b)?))).unzip()
}

/// Ranks from 1, ties given their average rank.
fn ranks(data: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..data.len()).collect();
    order.sort_by(|&a, &b| data[a].total_cmp(&data[b]));
    let mut out = vec![0.0; data.len()];
    let mut i = 0;
    while i < order.len() {
        let mut j = i;
        while j + 1 < order.len() && data[order[j + 1]] == data[order[i]] {
            j += 1;
        }
        for &k in &order[i..=j] {
            out[k] = (i + j + 2) as f64 / 2.0;
        }
        i = j + 1;
    }
    out
}

/// The deviations times a power of two that brings the largest near 1, exactly, so that values
/// near 1e200 or 1e-170, whose squares would overflow or underflow, keep their r.
fn scaled(deviations: Vec<f64>) -> Vec<f64> {
    let top = deviations.iter().fold(0.0f64, |top, v| top.max(v.abs()));
    if !(top > 0.0 && top.is_finite()) {
        return deviations;
    }
    let k = top.log2().floor() as i32;
    let (half, rest) = (2f64.powi(-k / 2), 2f64.powi(-k - (-k / 2)));
    deviations.into_iter().map(|v| v * half * rest).collect()
}

/// A column's deviations from its mean, scaled by a power of two, and their sum of squares.
struct Centered {
    d: Vec<f64>,
    squares: f64,
}

impl Centered {
    fn new(x: &[f64]) -> Centered {
        let mean = mean_of(x);
        let d = scaled(x.iter().map(|v| v - mean).collect());
        let squares = fsum(d.iter().map(|d| d * d));
        Centered { d, squares }
    }

    /// As the method takes a column: its values, or their ranks.
    fn of(x: &[f64], method: CorrelationMethod) -> Centered {
        match method {
            CorrelationMethod::Pearson => Centered::new(x),
            CorrelationMethod::Spearman => Centered::new(&ranks(x)),
        }
    }
}

/// Pearson's r and 1 − r², or None when a column has no spread.
fn pearson(x: &Centered, y: &Centered) -> Option<(f64, f64)> {
    let (dx, dy, sxx, syy) = (&x.d, &y.d, x.squares, y.squares);
    let sxy = fsum(dx.iter().zip(dy).map(|(a, b)| a * b));
    if !(sxx > 0.0 && syy > 0.0 && sxx.is_finite() && syy.is_finite()) {
        return None;
    }
    let r = (sxy / sxx.sqrt() / syy.sqrt()).clamp(-1.0, 1.0);
    let rest = if r * r < 0.5 {
        (1.0 - r) * (1.0 + r)
    } else {
        // The residuals of y on x: their sum of squares over syy is 1 − r², without cancelling.
        let slope = sxy / sxx;
        (fsum(dx.iter().zip(dy).map(|(a, b)| (b - slope * a) * (b - slope * a))) / syy).clamp(0.0, 1.0)
    };
    Some(if rest == 0.0 { (r.signum(), 0.0) } else { (r, rest) })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CorrelationMethod {
    Pearson,
    Spearman,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorrelationInput {
    pub columns: Vec<Vec<Option<f64>>>,
    pub method: CorrelationMethod,
    pub level: f64,
}

/// A pair of columns, by their place in the input.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CorrelationPair {
    pub first: usize,
    pub second: usize,
    #[serde(rename = "N")]
    pub n: usize,
    pub r: f64,
    pub lower: f64,
    pub upper: f64,
    pub p: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CorrelationOutput {
    pub pairs: Vec<CorrelationPair>,
}

fn check_level(level: f64) -> Result<(), EngineError> {
    if level > 0.0 && level < 1.0 { Ok(()) } else { Err(EngineError::new("The confidence level must be between 0 and 1.")) }
}

/// N, r, its interval and p-value for one pair of columns, for the graphs that show them.
pub(crate) fn correlation_of(x: &[f64], y: &[f64], method: CorrelationMethod, level: f64) -> (usize, f64, f64, f64, f64) {
    correlation_pair(&Centered::of(x, method), &Centered::of(y, method), method, level)
}

fn correlation_pair(x: &Centered, y: &Centered, method: CorrelationMethod, level: f64) -> (usize, f64, f64, f64, f64) {
    let n = x.d.len();
    let nan = f64::NAN;
    if n < 2 {
        return (n, nan, nan, nan, nan);
    }
    let Some((r, rest)) = pearson(x, y) else { return (n, nan, nan, nan, nan) };
    let nf = n as f64;
    if rest == 0.0 {
        let p = if n >= 3 { 0.0 } else { nan };
        let end = if n >= 4 { r } else { nan };
        return (n, r, end, end, p);
    }
    let p = if n >= 3 { beta_inc((nf - 2.0) / 2.0, 0.5, rest, r * r, false) } else { nan };
    let (mut lower, mut upper) = (nan, nan);
    if n >= 4 {
        let spread = if method == CorrelationMethod::Spearman { 1.0 + r * r / 2.0 } else { 1.0 };
        let se = (spread / (nf - 3.0)).sqrt();
        let zc = -normal_inv_cdf((1.0 - level) / 2.0);
        // Fisher's z, from 1 − r² near |r| = 1, where r alone may have rounded to ±1:
        // artanh r = ln((1 + |r|)/√(1 − r²)), with r's sign.
        let z = if r * r < 0.5 { r.atanh() } else { ((1.0 + r.abs()) / rest.sqrt()).ln().copysign(r) };
        lower = (z - zc * se).tanh();
        upper = (z + zc * se).tanh();
    }
    (n, r, lower, upper, p)
}

/// Each pair of columns' N, r, interval and p-value, in the columns' order.
pub fn correlation(input: &CorrelationInput) -> Result<CorrelationOutput, EngineError> {
    check_level(input.level)?;
    if input.columns.len() < 2 {
        return Err(EngineError::new("Correlation takes at least two columns."));
    }
    // A column with a value in every row is centered (and ranked) once for all its pairs.
    let whole: Vec<Option<Centered>> = input
        .columns
        .iter()
        .map(|column| {
            let values: Vec<f64> = column.iter().map_while(|v| v.filter(|v| !v.is_nan())).collect();
            (values.len() == column.len()).then(|| Centered::of(&values, input.method))
        })
        .collect();
    let mut pairs = Vec::new();
    for i in 0..input.columns.len() {
        for j in i + 1..input.columns.len() {
            let (n, r, lower, upper, p) = match (&whole[i], &whole[j]) {
                (Some(x), Some(y)) if x.d.len() == y.d.len() => correlation_pair(x, y, input.method, input.level),
                _ => {
                    let (x, y) = both(&input.columns[i], &input.columns[j]);
                    correlation_pair(&Centered::of(&x, input.method), &Centered::of(&y, input.method), input.method, input.level)
                }
            };
            pairs.push(CorrelationPair { first: i, second: j, n, r, lower, upper, p });
        }
    }
    Ok(CorrelationOutput { pairs })
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CovarianceInput {
    pub columns: Vec<Vec<Option<f64>>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CovarianceOutput {
    /// The lower triangle, row by row: the variances on the diagonal.
    pub matrix: Vec<Vec<f64>>,
    /// Each column's count of values.
    #[serde(rename = "N")]
    pub n: Vec<usize>,
}

/// The covariance matrix of the columns.
pub fn covariance(input: &CovarianceInput) -> Result<CovarianceOutput, EngineError> {
    if input.columns.is_empty() {
        return Err(EngineError::new("Covariance takes at least one column."));
    }
    let matrix = (0..input.columns.len())
        .map(|i| {
            (0..=i)
                .map(|j| {
                    let (x, y) = both(&input.columns[i], &input.columns[j]);
                    if x.len() < 2 {
                        return f64::NAN;
                    }
                    let (mx, my) = (mean_of(&x), mean_of(&y));
                    fsum(x.iter().zip(&y).map(|(a, b)| (a - mx) * (b - my))) / (x.len() as f64 - 1.0)
                })
                .collect()
        })
        .collect();
    Ok(CovarianceOutput { matrix, n: input.columns.iter().map(|column| present(column).len()).collect() })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum OutlierSide {
    Either,
    Smallest,
    Largest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OutlierMethod {
    Grubbs,
    R10,
    R11,
    R12,
    R20,
    R21,
    R22,
}

impl OutlierMethod {
    /// Dixon's i and j, the values at the suspect's end and those left out at the other.
    fn dixon(self) -> Option<(usize, usize)> {
        match self {
            OutlierMethod::Grubbs => None,
            OutlierMethod::R10 => Some((1, 0)),
            OutlierMethod::R11 => Some((1, 1)),
            OutlierMethod::R12 => Some((1, 2)),
            OutlierMethod::R20 => Some((2, 0)),
            OutlierMethod::R21 => Some((2, 1)),
            OutlierMethod::R22 => Some((2, 2)),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutlierInput {
    pub columns: Vec<Vec<Option<f64>>>,
    pub method: OutlierMethod,
    pub alternative: OutlierSide,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OutlierOutput {
    #[serde(rename = "N")]
    pub n: usize,
    pub mean: f64,
    pub stdev: f64,
    pub min: f64,
    pub max: f64,
    #[serde(rename = "G")]
    pub g: f64,
    pub p: f64,
    /// The end tested: the smallest or the largest value.
    pub side: Option<OutlierSide>,
    /// The row of that value, from 0.
    pub row: Option<usize>,
    pub value: f64,
}

/// Dixon's test of one column.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DixonOutput {
    #[serde(rename = "N")]
    pub n: usize,
    pub min: f64,
    pub max: f64,
    /// The ratio r_ij of the end tested.
    pub r: f64,
    pub p: f64,
    pub side: Option<OutlierSide>,
    pub row: Option<usize>,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum OutlierSample {
    Grubbs(OutlierOutput),
    Dixon(DixonOutput),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OutliersOutput {
    pub samples: Vec<OutlierSample>,
}

/// Grubbs' or Dixon's test of each column.
pub fn outlier(input: &OutlierInput) -> Result<OutliersOutput, EngineError> {
    if input.columns.is_empty() {
        return Err(EngineError::new("The outlier test takes at least one column."));
    }
    let samples = input
        .columns
        .iter()
        .map(|values| match input.method.dixon() {
            None => OutlierSample::Grubbs(grubbs(values, input.alternative)),
            Some((i, j)) => OutlierSample::Dixon(dixon(values, input.alternative, i, j)),
        })
        .collect();
    Ok(OutliersOutput { samples })
}

/// Dixon's ratio r_ij for the smallest value, the largest, or whichever ratio is larger.
fn dixon(values: &[Option<f64>], alternative: OutlierSide, i: usize, j: usize) -> DixonOutput {
    let mut data = present(values);
    data.sort_by(f64::total_cmp);
    let n = data.len();
    let nan = f64::NAN;
    let mut out = DixonOutput { n, min: nan, max: nan, r: nan, p: nan, side: None, row: None, value: nan };
    if n == 0 {
        return out;
    }
    (out.min, out.max) = (data[0], data[n - 1]);
    let (low, high) = dixon_ratios(&data, i, j);
    let side = match alternative {
        OutlierSide::Smallest => OutlierSide::Smallest,
        // A ratio with no range is no ratio: the other end's, if it has one.
        OutlierSide::Either if low > high || (high.is_nan() && !low.is_nan()) => OutlierSide::Smallest,
        _ => OutlierSide::Largest,
    };
    let (r, value) = if side == OutlierSide::Smallest { (low, data[0]) } else { (high, data[n - 1]) };
    if !r.is_finite() {
        return out;
    }
    let ends = if alternative == OutlierSide::Either { 2.0 } else { 1.0 };
    out.r = r;
    out.p = (ends * dixon_sf(r, n, i, j)).min(1.0);
    out.side = Some(side);
    out.row = values.iter().position(|v| *v == Some(value));
    out.value = value;
    out
}

/// Grubbs' test of the smallest value, the largest, or the farther from the mean.
fn grubbs(values: &[Option<f64>], alternative: OutlierSide) -> OutlierOutput {
    let data = present(values);
    let n = data.len();
    let nan = f64::NAN;
    let mut out = OutlierOutput { n, mean: nan, stdev: nan, min: nan, max: nan, g: nan, p: nan, side: None, row: None, value: nan };
    if n == 0 {
        return out;
    }
    let mean = mean_of(&data);
    let lo = data.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = data.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (out.mean, out.min, out.max) = (mean, lo, hi);
    if n < 3 {
        return out;
    }
    let nf = n as f64;
    let s = (fsum(data.iter().map(|v| (v - mean) * (v - mean))) / (nf - 1.0)).sqrt();
    out.stdev = s;
    if !(s > 0.0 && s.is_finite()) {
        return out;
    }
    let (low, high) = ((mean - lo) / s, (hi - mean) / s);
    let side = match alternative {
        OutlierSide::Smallest => OutlierSide::Smallest,
        OutlierSide::Either if low > high => OutlierSide::Smallest,
        _ => OutlierSide::Largest,
    };
    let (g, value) = if side == OutlierSide::Smallest { (low, lo) } else { (high, hi) };
    let w = (nf * g * g / ((nf - 1.0) * (nf - 1.0))).min(1.0);
    let tail = if w >= 1.0 { 0.0 } else { beta_inc((nf - 2.0) / 2.0, 0.5, 1.0 - w, w, false) / 2.0 };
    let ends = if alternative == OutlierSide::Either { 2.0 } else { 1.0 };
    out.g = g;
    out.p = (ends * nf * tail).min(1.0);
    out.side = Some(side);
    out.row = values.iter().position(|v| *v == Some(value));
    out.value = value;
    out
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoissonFitInput {
    pub values: Vec<Option<f64>>,
    /// How many times each value was seen; none for once each.
    #[serde(default)]
    pub frequencies: Option<Vec<Option<f64>>>,
    /// A historical mean in place of the data's.
    #[serde(default)]
    pub historical: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CategoryKind {
    /// At most `high`.
    Le,
    /// Exactly `low`.
    Eq,
    /// From `low` to `high`.
    Range,
    /// At least `low`.
    Ge,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PoissonCategory {
    pub kind: CategoryKind,
    pub low: u64,
    pub high: u64,
    pub observed: f64,
    pub probability: f64,
    pub expected: f64,
    pub contribution: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PoissonFitOutput {
    #[serde(rename = "N")]
    pub n: f64,
    pub mean: f64,
    pub lambda: f64,
    pub categories: Vec<PoissonCategory>,
    pub statistic: f64,
    pub df: i64,
    pub p: f64,
}

/// The largest count the test takes, so the integers between categories stay few.
const MOST: f64 = 1e7;

/// The categories (kind, low, high), as common quality software's help describes them.
fn categories(distinct: &[u64], n: f64, lambda: f64) -> Vec<(CategoryKind, u64, u64)> {
    let le = |k: u64| gamma_inc(k as f64 + 1.0, lambda, true);
    let ge = |k: u64| if k == 0 { 1.0 } else { gamma_inc(k as f64, lambda, false) };
    let stop = if distinct.len() >= 3 { distinct[distinct.len() - 3] } else { distinct[0] };
    let first = distinct.iter().copied().find(|&v| n * le(v) >= 2.0 || v >= stop).unwrap_or(stop);
    let last = distinct.iter().rev().copied().find(|&v| v > first + 1 && n * ge(v) > 2.0).unwrap_or(first + 1);
    let mut out = vec![(CategoryKind::Le, first, first)];
    // The group's probability as a running sum, compensated (Neumaier's), so that a gap of millions
    // of unlikely integers costs one pass rather than a sum of every prefix.
    let mut group: Option<(u64, u64)> = None;
    let (mut sum, mut carry) = (0.0f64, 0.0f64);
    for v in first + 1..last {
        group = Some((group.map_or(v, |(start, _)| start), v));
        let p = poisson_pmf(v as f64, lambda);
        let t = sum + p;
        carry += if sum.abs() >= p.abs() { (sum - t) + p } else { (p - t) + sum };
        sum = t;
        if n * (sum + carry) >= 2.0 {
            let (start, end) = group.take().unwrap_or((v, v));
            out.push((if start == end { CategoryKind::Eq } else { CategoryKind::Range }, start, end));
            (sum, carry) = (0.0, 0.0);
        }
    }
    if let Some((start, end)) = group {
        if out.len() > 1 {
            let (_, low, _) = out.pop().unwrap_or((CategoryKind::Le, start, end));
            out.push((CategoryKind::Range, low, end));
        } else {
            out.push((if start == end { CategoryKind::Eq } else { CategoryKind::Range }, start, end));
        }
    }
    out.push((CategoryKind::Ge, last, last));
    out
}

/// The chi-square goodness-of-fit test of the counts against a Poisson distribution.
pub fn poisson_fit(input: &PoissonFitInput) -> Result<PoissonFitOutput, EngineError> {
    if let Some(frequencies) = &input.frequencies
        && frequencies.len() != input.values.len()
    {
        return Err(EngineError::new("The frequencies need one value for each count."));
    }
    let mut counts: Vec<(u64, f64)> = Vec::new();
    for (i, value) in input.values.iter().enumerate() {
        let frequency = match &input.frequencies {
            Some(frequencies) => frequencies[i],
            None => Some(1.0),
        };
        let (Some(v), Some(f)) = (value.filter(|v| !v.is_nan()), frequency.filter(|f| !f.is_nan())) else { continue };
        if v < 0.0 || v.fract() != 0.0 || v > MOST {
            return Err(EngineError::new("The counts must be whole numbers from 0 to 10,000,000."));
        }
        if f < 0.0 || f.fract() != 0.0 || f > 1e15 {
            return Err(EngineError::new("The frequencies must be whole numbers 0 or more."));
        }
        counts.push((v as u64, f));
    }
    counts.sort_by_key(|&(v, _)| v);
    let mut merged: Vec<(u64, f64)> = Vec::new();
    for (v, f) in counts {
        match merged.last_mut() {
            Some((last, total)) if *last == v => *total += f,
            _ => merged.push((v, f)),
        }
    }
    merged.retain(|&(_, f)| f > 0.0);
    let n: f64 = fsum(merged.iter().map(|&(_, f)| f));
    if merged.is_empty() {
        return Err(EngineError::new("The test needs at least one count."));
    }
    let mean = fsum(merged.iter().map(|&(v, f)| v as f64 * f)) / n;
    let lambda = input.historical.unwrap_or(mean);
    if !(lambda > 0.0 && lambda.is_finite()) {
        return Err(EngineError::new("The Poisson mean must be above 0."));
    }
    let distinct: Vec<u64> = merged.iter().map(|&(v, _)| v).collect();
    let observed_in = |low: u64, high: u64| fsum(merged.iter().filter(|&&(v, _)| (low..=high).contains(&v)).map(|&(_, f)| f));
    let mut rows = Vec::new();
    for (kind, low, high) in categories(&distinct, n, lambda) {
        let (probability, observed) = match kind {
            CategoryKind::Le => (gamma_inc(high as f64 + 1.0, lambda, true), observed_in(0, high)),
            CategoryKind::Ge => (if low == 0 { 1.0 } else { gamma_inc(low as f64, lambda, false) }, observed_in(low, u64::MAX)),
            _ => (fsum((low..=high).map(|k| poisson_pmf(k as f64, lambda))), observed_in(low, high)),
        };
        let expected = n * probability;
        let contribution = (observed - expected) * (observed - expected) / expected;
        rows.push(PoissonCategory { kind, low, high, observed, probability, expected, contribution });
    }
    let statistic = fsum(rows.iter().map(|row| row.contribution));
    let df = rows.len() as i64 - if input.historical.is_some() { 1 } else { 2 };
    let p = if df > 0 { gamma_inc(df as f64 / 2.0, statistic / 2.0, true) } else { f64::NAN };
    Ok(PoissonFitOutput { n, mean, lambda, categories: rows, statistic, df, p })
}
