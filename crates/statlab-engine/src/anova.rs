//! Stat › ANOVA › One-way ANOVA, by the methods common quality software's help describes:
//!
//! - The analysis of variance: each level's N, mean and standard deviation; the sums of squares
//!   between levels Σnᵢ(ȳᵢ − ȳ)², within them Σ(y − ȳᵢ)² and in all Σ(y − ȳ)², on k − 1, N − k and
//!   N − 1 degrees of freedom; F the ratio of the first two mean squares, and its p-value from the F
//!   distribution; S = √MS_error, R² = SS_between/SS_total, R²(adj) = 1 − MS_error/(SS_total/(N − 1))
//!   and R²(pred) = 1 − PRESS/SS_total, with PRESS = Σ(nᵢ/(nᵢ − 1))²·SSᵢ, since a value's leverage in
//!   its own level is 1/nᵢ (none when a level has one value).
//! - Each level's confidence interval: ȳᵢ ± t·S/√nᵢ on N − k degrees of freedom when the variances
//!   are assumed equal, ȳᵢ ± t·sᵢ/√nᵢ on nᵢ − 1 otherwise.
//! - Welch's test when they are not: wᵢ = nᵢ/sᵢ², F = Σwᵢ(ȳᵢ − ȳw)²/(k − 1)/(1 + 2(k − 2)Λ/(k² − 1)),
//!   Λ = Σ(1 − wᵢ/W)²/(nᵢ − 1), on k − 1 and (k² − 1)/(3Λ) degrees of freedom.
//! - Tukey's method: each difference ȳⱼ − ȳᵢ with SE = S·√(1/nᵢ + 1/nⱼ), T = difference/SE, the
//!   adjusted p-value P(Q > |T|·√2) for the studentized range Q of k means on N − k degrees of
//!   freedom, the simultaneous interval difference ± q·SE/√2 with q its upper α point, and the
//!   individual confidence level P(|T| ≤ q/√2).
//! - Fisher's method: the same differences with t-tests and intervals on N − k degrees of freedom,
//!   and the simultaneous confidence level P(Q ≤ √2·t).
//! - Games-Howell's, when the variances are not assumed equal: SE = √(sᵢ²/nᵢ + sⱼ²/nⱼ), Welch's
//!   degrees of freedom for each pair, and Tukey's p-value and interval on them.
//! - Dunnett's method (P11): each level's difference from a control level, ȳⱼ − ȳ₀, with
//!   SE = S·√(1/nⱼ + 1/n₀), the adjusted p-value the chance that some |T| (one-sided, some T) of
//!   the comparisons passes this one's, and the simultaneous interval difference ± d·SE (one-sided,
//!   a bound), d the critical value of that largest T, exact for any sizes (statlab-core's
//!   `dunnett`).
//! - Hsu's multiple comparisons with the best (P11): each level's mean less the best of the others',
//!   with the constrained intervals of Hsu (Multiple Comparisons, 1996, chapter 4), which stop at 0:
//!   with dⁱ the one-sided d of the comparisons that take level i as their control, the upper bound
//!   max(0, minⱼ(ȳᵢ − ȳⱼ + dⁱ·SEᵢⱼ)); the levels G whose upper bound is above 0 may be the best; and
//!   the lower bound 0 when G is level i alone, else min(0, min over G's others of
//!   (ȳᵢ − ȳⱼ − dʲ·SEᵢⱼ)). With equal sizes they are ȳᵢ − maxȳⱼ ± d·S√(2/n). A level's p-value is the
//!   smallest α at which it is shown not to be the best; the best mean's, the smallest at which
//!   every other level is.
//! - The grouping: the levels from the largest mean to the smallest, and letters by Piepho's
//!   (2004) insert-and-absorb algorithm, so that two levels share a letter exactly when their
//!   difference is not significant at α.
//!
//! Every sum of squares is taken about a mean rounded to a double and corrected by the sum of the
//! deviations from it, Σ(y − m)² − (Σ(y − m))²/n, so data such as NIST's SmLs09 (values about 1e12
//! that differ in their 13th digit) keep their digits. The studentized range is statlab-core's
//! `range`, to about 1e-15. The Show-code Python (statlab-report's `scripts/anova.rs`) computes the
//! same with SciPy, and scripts/references/anovaTests.py holds both to mpmath, NIST's certified
//! values and Montgomery's etch rates.

use serde::{Deserialize, Serialize};
use statlab_core::dunnett::{Dunnett, Side};
use statlab_core::incomplete::beta_inc;
use statlab_core::pymath::ldexp;
use statlab_core::range::{UpperRange, studentized_range_cdf};
use statlab_core::scipy::{t_quantile, t_upper_tail};
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::descriptive::present;

/// How many columns of letters the grouping may take before it is given up.
const MOST_COLUMNS: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum Comparison {
    #[serde(rename = "tukey")]
    Tukey,
    #[serde(rename = "fisher")]
    Fisher,
    #[serde(rename = "games-howell")]
    GamesHowell,
    /// Each level with a control level (P11).
    #[serde(rename = "dunnett")]
    Dunnett,
    /// Each level with the best of the others (P11).
    #[serde(rename = "hsu")]
    Hsu,
}

/// What Dunnett's comparisons look for: any difference from the control, higher levels or lower.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
pub enum Alternative {
    #[default]
    #[serde(rename = "not-equal")]
    NotEqual,
    #[serde(rename = "greater")]
    Greater,
    #[serde(rename = "less")]
    Less,
}

/// Which mean is the best for Hsu's comparisons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Best {
    #[default]
    Largest,
    Smallest,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct OneWayInput {
    /// Each level's values; a missing one is null.
    pub levels: Vec<Vec<Option<f64>>>,
    pub equal_variances: bool,
    pub level: f64,
    pub comparisons: Vec<Comparison>,
    /// Dunnett's control level, by its place, and which differences it looks for.
    #[serde(default)]
    pub control: usize,
    #[serde(default)]
    pub alternative: Alternative,
    /// Hsu's best mean.
    #[serde(default)]
    pub best: Best,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LevelSummary {
    #[serde(rename = "N")]
    pub n: usize,
    pub mean: f64,
    pub stdev: f64,
    pub lower: f64,
    pub upper: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AnovaTable {
    /// Between, within (error) and total.
    #[serde(rename = "DF")]
    pub df: [usize; 3],
    #[serde(rename = "SS")]
    pub ss: [f64; 3],
    #[serde(rename = "MS")]
    pub ms: [f64; 2],
    #[serde(rename = "F")]
    pub f: f64,
    pub p: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WelchTest {
    #[serde(rename = "DF")]
    pub df: [f64; 2],
    #[serde(rename = "F")]
    pub f: f64,
    pub p: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PairComparison {
    /// The levels, by their place in the input: the difference is level j's mean − level i's.
    pub i: usize,
    pub j: usize,
    pub diff: f64,
    pub se: f64,
    pub lower: f64,
    pub upper: f64,
    #[serde(rename = "T")]
    pub t: f64,
    pub p: f64,
    /// Games-Howell's degrees of freedom for the pair.
    #[serde(rename = "DF", skip_serializing_if = "Option::is_none")]
    pub df: Option<f64>,
}

/// A level against the best of the others (Hsu's comparisons).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BestComparison {
    /// The level, by its place in the input.
    pub level: usize,
    /// Its mean less the best of the other levels' means.
    pub diff: f64,
    pub lower: f64,
    pub upper: f64,
    /// The least favorable of its t statistics against the others.
    #[serde(rename = "T")]
    pub t: f64,
    pub p: f64,
    /// The critical value of the comparisons that take it as their control.
    pub critical: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ComparisonResult {
    pub method: Comparison,
    /// Tukey's q, Fisher's t or Dunnett's or Hsu's d at the confidence level (Hsu's only when every
    /// level has the same size, since otherwise each has its own).
    pub critical: f64,
    /// Tukey's, Dunnett's or Hsu's individual confidence level, or Fisher's simultaneous one.
    pub confidence: f64,
    pub pairs: Vec<PairComparison>,
    /// Each level's letters, none for a level without values; none at all when a pair has no test.
    pub groups: Option<Vec<Option<String>>>,
    /// Hsu's comparisons.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub best: Option<Vec<BestComparison>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OneWayOutput {
    pub levels: Vec<LevelSummary>,
    pub anova: AnovaTable,
    #[serde(rename = "S")]
    pub s: f64,
    #[serde(rename = "R2")]
    pub r2: f64,
    #[serde(rename = "R2adj")]
    pub r2_adj: f64,
    #[serde(rename = "R2pred")]
    pub r2_pred: f64,
    pub welch: Option<WelchTest>,
    pub comparisons: Vec<ComparisonResult>,
}

/// A level's values summed about their mean: the mean (rounded), the correction to it (what the
/// rounding leaves, `remainder`) and Σ(y − ȳ)² about the exact mean.
pub(crate) struct Centred {
    pub(crate) n: usize,
    pub(crate) mean: f64,
    pub(crate) correction: f64,
    pub(crate) ss: f64,
}

/// (Σv − n·m)/n, what rounding `m` leaves of the values' mean, with Σv − n·m summed exactly (the
/// values and n copies of −m in one correctly rounded sum), so values that cancel, such as 10¹⁶, 1
/// and −10¹⁶, add no noise to it, and values near 10¹⁵ keep their last digits.
pub(crate) fn remainder(data: &[f64], m: f64) -> f64 {
    fsum(data.iter().copied().chain(std::iter::repeat_n(-m, data.len()))) / data.len() as f64
}

pub(crate) fn centred(data: &[f64]) -> Centred {
    let n = data.len();
    if n == 0 {
        return Centred { n, mean: f64::NAN, correction: 0.0, ss: f64::NAN };
    }
    let nf = n as f64;
    let rough = fsum(data.iter().copied()) / nf;
    let mean = rough + remainder(data, rough);
    let deviations: Vec<f64> = data.iter().map(|v| v - mean).collect();
    let sum = fsum(deviations.iter().copied());
    let ss = (fsum(deviations.iter().map(|d| d * d)) - sum * sum / nf).max(0.0);
    Centred { n, mean, correction: remainder(data, mean), ss }
}

/// The shift k such that the largest |value|·2^k lies in [1, 2), when that value is outside
/// [2⁻¹²⁸, 2¹²⁸]; else 0. Worked in units of 2^−k, values near 10¹⁶⁰ or 10⁻¹⁷⁰ keep their
/// squares and fourth powers clear of overflow and of the subnormals, and since scaling by a power
/// of two is exact, results scaled back are those the values would give with an exponent range
/// wide enough; ordinary values are not touched.
pub(crate) fn unit_shift<'a>(values: impl IntoIterator<Item = &'a f64>) -> i32 {
    let largest = values.into_iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    if largest == 0.0 || (2f64.powi(-128)..=2f64.powi(128)).contains(&largest) {
        return 0;
    }
    -(largest.log2().floor() as i32)
}

/// Each level's values times 2^shift.
pub(crate) fn shifted(levels: &[Vec<Option<f64>>], shift: i32) -> Vec<Vec<Option<f64>>> {
    levels.iter().map(|values| values.iter().map(|v| v.map(|v| ldexp(v, shift))).collect()).collect()
}

/// P(F > f) on d1 and d2 degrees of freedom.
pub(crate) fn f_sf(f: f64, d1: f64, d2: f64) -> f64 {
    if f.is_nan() {
        return f64::NAN;
    }
    if f == f64::INFINITY {
        return 0.0;
    }
    let (top, bottom) = (d1 * f, d2 + d1 * f);
    beta_inc(d2 / 2.0, d1 / 2.0, d2 / bottom, top / bottom, false)
}

/// P(T > t) for t ≥ 0, and P(|T| > |t|) as `two_sided`.
pub(crate) fn t_two_sided(t: f64, nu: f64) -> f64 {
    2.0 * t_upper_tail(t.abs(), nu)
}

/// The t with P(T > t) = tail on ν degrees of freedom, tail < ½.
fn t_isf(tail: f64, nu: f64) -> f64 {
    -t_quantile(tail, nu)
}

/// A, B, …, Z, AA, AB, … as a spreadsheet's columns.
fn letters(mut index: usize) -> String {
    let mut out = Vec::new();
    index += 1;
    while index > 0 {
        let rest = (index - 1) % 26;
        out.push(b'A' + rest as u8);
        index = (index - 1) / 26;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// Each level's letters (`means` in the order of `pairs`' indices): the levels ranked from the
/// largest mean to the smallest (ties in their own order), and Piepho's insert-and-absorb
/// algorithm over the significant pairs in that order. None past `MOST_COLUMNS` columns; past 26,
/// each level's letters are separated by spaces.
pub(crate) fn grouping(means: &[f64], pairs: &[(usize, usize, f64)], alpha: f64) -> Option<Vec<String>> {
    let k = means.len();
    let mut order: Vec<usize> = (0..k).collect();
    order.sort_by(|&a, &b| means[b].total_cmp(&means[a]).then(a.cmp(&b)));
    let mut rank = vec![0; k];
    for (r, &level) in order.iter().enumerate() {
        rank[level] = r;
    }
    let mut significant: Vec<(usize, usize)> =
        pairs.iter().filter(|pair| pair.2 < alpha).map(|&(i, j, _)| (rank[i].min(rank[j]), rank[i].max(rank[j]))).collect();
    significant.sort_unstable();
    // Columns as sorted lists of ranks.
    let mut columns: Vec<Vec<usize>> = vec![(0..k).collect()];
    for (a, b) in significant {
        let mut split = Vec::with_capacity(columns.len() + 1);
        for column in columns {
            if column.contains(&a) && column.contains(&b) {
                split.push(column.iter().copied().filter(|&x| x != b).collect());
                split.push(column.iter().copied().filter(|&x| x != a).collect::<Vec<_>>());
            } else {
                split.push(column);
            }
        }
        let subset = |small: &Vec<usize>, large: &Vec<usize>| small.iter().all(|x| large.binary_search(x).is_ok());
        let mut kept = Vec::with_capacity(split.len());
        for (i, column) in split.iter().enumerate() {
            let absorbed =
                split.iter().enumerate().any(|(j, other)| j != i && subset(column, other) && (column.len() < other.len() || j < i));
            if !absorbed {
                kept.push(column.clone());
            }
        }
        columns = kept;
        if columns.len() > MOST_COLUMNS {
            return None;
        }
    }
    columns.sort();
    // Past 26 columns a level's letters are separated by spaces, so A and AA are not read as AAA.
    let separator = if columns.len() > 26 { " " } else { "" };
    Some(
        (0..k)
            .map(|level| {
                let names: Vec<String> =
                    columns.iter().enumerate().filter(|(_, column)| column.contains(&rank[level])).map(|(c, _)| letters(c)).collect();
                names.join(separator)
            })
            .collect(),
    )
}

/// One mean less another's, from their rounded means and what the rounding left.
fn gap(from: &Centred, to: &Centred) -> f64 {
    (to.mean - from.mean) + (to.correction - from.correction)
}

/// S·√(1/nᵢ + 1/nⱼ).
fn standard_error(s: f64, a: &Centred, b: &Centred) -> f64 {
    s * (1.0 / a.n as f64 + 1.0 / b.n as f64).sqrt()
}

/// P(T <= t) on ν degrees of freedom.
pub(crate) fn t_cdf(t: f64, nu: f64) -> f64 {
    if t >= 0.0 { 1.0 - t_upper_tail(t, nu) } else { t_upper_tail(-t, nu) }
}

/// Dunnett's comparisons of the levels with `control`, on the pooled `s` with ν degrees of freedom.
fn with_control(levels: &[(usize, &Centred)], control: usize, alternative: Alternative, alpha: f64, s: f64, nu: f64) -> ComparisonResult {
    let nan = f64::NAN;
    let mut result =
        ComparisonResult { method: Comparison::Dunnett, critical: nan, confidence: nan, pairs: Vec::new(), groups: None, best: None };
    let Some(&(_, base)) = levels.iter().find(|(i, _)| *i == control) else { return result };
    let others: Vec<&(usize, &Centred)> = levels.iter().filter(|(i, _)| *i != control).collect();
    let sizes: Vec<f64> = others.iter().map(|(_, level)| level.n as f64).collect();
    let two = alternative == Alternative::NotEqual;
    let tail = (s > 0.0).then(|| Dunnett::new(base.n as f64, &sizes, if two { Side::Two } else { Side::One }));
    if let Some(tail) = &tail {
        result.critical = tail.isf(alpha, nu);
        result.confidence = if two { 1.0 - t_two_sided(result.critical, nu) } else { t_cdf(result.critical, nu) };
    }
    result.pairs = others
        .iter()
        .map(|(j, level)| {
            let diff = gap(base, level);
            let mut pair = PairComparison { i: control, j: *j, diff, se: nan, lower: nan, upper: nan, t: nan, p: nan, df: None };
            if let Some(tail) = &tail {
                pair.se = standard_error(s, base, level);
                pair.t = diff / pair.se;
                let half = result.critical * pair.se;
                if alternative != Alternative::Less {
                    pair.lower = diff - half;
                }
                if alternative != Alternative::Greater {
                    pair.upper = diff + half;
                }
                pair.p = tail.sf(
                    if two {
                        pair.t.abs()
                    } else if alternative == Alternative::Less {
                        -pair.t
                    } else {
                        pair.t
                    },
                    nu,
                );
            }
            pair
        })
        .collect();
    result
}

/// Hsu's comparisons of each level with the best of the others, on the pooled `s` with ν degrees of
/// freedom.
fn with_best(levels: &[(usize, &Centred)], best: Best, alpha: f64, s: f64, nu: f64) -> ComparisonResult {
    let nan = f64::NAN;
    let k = levels.len();
    let sign = if best == Best::Largest { 1.0 } else { -1.0 };
    // How much better level a's mean is than level b's, and that over its standard error.
    let ahead = |a: usize, b: usize| sign * gap(levels[b].1, levels[a].1);
    let se = |a: usize, b: usize| standard_error(s, levels[a].1, levels[b].1);
    let others = |a: usize| (0..k).filter(move |&b| b != a);
    let least = |values: &mut dyn Iterator<Item = f64>| values.fold(f64::INFINITY, f64::min);
    let nearest: Vec<f64> = (0..k).map(|a| least(&mut others(a).map(|b| ahead(a, b)))).collect();
    let mut rows: Vec<BestComparison> = (0..k)
        .map(|a| BestComparison { level: levels[a].0, diff: sign * nearest[a], lower: nan, upper: nan, t: nan, p: nan, critical: nan })
        .collect();
    let equal = levels.iter().all(|(_, level)| level.n == levels[0].1.n);
    let (mut critical, mut confidence) = (nan, nan);
    if s > 0.0 {
        // Each level's comparisons with it as the control: levels of one size share them.
        let mut tails: Vec<(usize, Dunnett, f64)> = Vec::new();
        for (a, (_, level)) in levels.iter().enumerate() {
            if !tails.iter().any(|(n, _, _)| *n == level.n) {
                let sizes: Vec<f64> = others(a).map(|b| levels[b].1.n as f64).collect();
                let tail = Dunnett::new(level.n as f64, &sizes, Side::One);
                let d = tail.isf(alpha, nu);
                tails.push((level.n, tail, d));
            }
        }
        let of = |a: usize| tails.iter().find(|(n, _, _)| *n == levels[a].1.n).expect("every size has its tail");
        let d: Vec<f64> = (0..k).map(|a| of(a).2).collect();
        let upper: Vec<f64> = (0..k).map(|a| least(&mut others(a).map(|b| ahead(a, b) + d[a] * se(a, b))).max(0.0)).collect();
        let may: Vec<usize> = (0..k).filter(|&a| upper[a] > 0.0).collect();
        let t: Vec<f64> = (0..k).map(|a| least(&mut others(a).map(|b| ahead(a, b) / se(a, b)))).collect();
        let mut p: Vec<f64> = (0..k).map(|a| if t[a] <= 0.0 { of(a).1.sf(-t[a], nu) } else { nan }).collect();
        for a in (0..k).filter(|&a| t[a] > 0.0) {
            // Only one level can be ahead of every other.
            p[a] = others(a).map(|b| p[b]).fold(0.0, f64::max);
        }
        for (a, row) in rows.iter_mut().enumerate() {
            let lower =
                if may == [a] { 0.0 } else { least(&mut may.iter().filter(|&&b| b != a).map(|&b| ahead(a, b) - d[b] * se(a, b))).min(0.0) };
            (row.lower, row.upper) = if best == Best::Largest { (lower, upper[a]) } else { (0.0 - upper[a], 0.0 - lower) };
            (row.t, row.p, row.critical) = (sign * t[a], p[a], d[a]);
        }
        if equal {
            (critical, confidence) = (d[0], t_cdf(d[0], nu));
        }
    }
    ComparisonResult { method: Comparison::Hsu, critical, confidence, pairs: Vec::new(), groups: None, best: Some(rows) }
}

/// One-way ANOVA of the levels' values, with the multiple comparisons asked for; values past 2¹²⁸
/// or below 2⁻¹²⁸ in size are worked in units of a power of two (`unit_shift`).
pub fn one_way(input: &OneWayInput) -> Result<OneWayOutput, EngineError> {
    let shift = unit_shift(input.levels.iter().flatten().flatten());
    if shift == 0 {
        return one_way_in_units(input);
    }
    let mut output = one_way_in_units(&OneWayInput { levels: shifted(&input.levels, shift), ..input.clone() })?;
    let back = |v: &mut f64| *v = ldexp(*v, -shift);
    for level in &mut output.levels {
        [&mut level.mean, &mut level.stdev, &mut level.lower, &mut level.upper].into_iter().for_each(back);
    }
    for v in output.anova.ss.iter_mut().chain(output.anova.ms.iter_mut()) {
        *v = ldexp(*v, -2 * shift);
    }
    back(&mut output.s);
    for pair in output.comparisons.iter_mut().flat_map(|c| c.pairs.iter_mut()) {
        [&mut pair.diff, &mut pair.se, &mut pair.lower, &mut pair.upper].into_iter().for_each(back);
    }
    for row in output.comparisons.iter_mut().filter_map(|c| c.best.as_mut()).flatten() {
        [&mut row.diff, &mut row.lower, &mut row.upper].into_iter().for_each(back);
    }
    Ok(output)
}

fn one_way_in_units(input: &OneWayInput) -> Result<OneWayOutput, EngineError> {
    if !(input.level > 0.0 && input.level < 1.0) {
        return Err(EngineError::new("The confidence level must be between 0 and 1."));
    }
    for method in &input.comparisons {
        let fits = (*method == Comparison::GamesHowell) != input.equal_variances;
        if !fits {
            return Err(EngineError::new(if input.equal_variances {
                "Games-Howell's comparisons are for variances not assumed equal."
            } else if matches!(method, Comparison::Dunnett | Comparison::Hsu) {
                "Dunnett's and Hsu's comparisons assume equal variances."
            } else {
                "Tukey's and Fisher's comparisons assume equal variances."
            }));
        }
    }
    let alpha = 1.0 - input.level;
    if input.comparisons.contains(&Comparison::Hsu) && input.level < 0.5 {
        return Err(EngineError::new("Hsu's comparisons with the best need a confidence level of 50% or more."));
    }
    let data: Vec<Vec<f64>> = input.levels.iter().map(|values| present(values)).collect();
    if data.iter().flatten().any(|v| !v.is_finite()) {
        return Err(EngineError::new("A value is too large to analyze."));
    }
    let mut summaries: Vec<Centred> = data.iter().map(|values| centred(values)).collect();
    let present_levels: Vec<usize> = (0..data.len()).filter(|&i| summaries[i].n > 0).collect();
    let k = present_levels.len();
    if k < 2 {
        return Err(EngineError::new("One-way ANOVA needs at least two levels with values."));
    }
    if input.comparisons.contains(&Comparison::Dunnett) && !present_levels.contains(&input.control) {
        return Err(EngineError::new("The control level has no values."));
    }
    let everything: Vec<f64> = present_levels.iter().flat_map(|&i| data[i].iter().copied()).collect();
    let mut total = centred(&everything);
    // A spread no larger than a few units in the last place of the values is rounding, not
    // variation (0.1 + 0.2 against 0.3), so it is 0, as in the paired t: then the levels' means
    // differ by rounding too, and there is nothing to test.
    let noise = 4.0 * f64::EPSILON * everything.iter().fold(0.0f64, |most, v| most.max(v.abs()));
    let rounding = |c: &Centred| c.n >= 2 && (c.ss / (c.n as f64 - 1.0)).sqrt() <= noise;
    for &i in &present_levels {
        if rounding(&summaries[i]) {
            summaries[i].ss = 0.0;
        }
    }
    let flat = rounding(&total);
    if flat {
        total.ss = 0.0;
    }
    let big_n = total.n;
    let kf = k as f64;
    let sd_of = |c: &Centred| if c.n >= 2 { (c.ss / (c.n as f64 - 1.0)).sqrt() } else { f64::NAN };
    let ss_within = fsum(present_levels.iter().map(|&i| summaries[i].ss));
    let ss_between = if flat {
        0.0
    } else {
        fsum(present_levels.iter().map(|&i| {
            let level = &summaries[i];
            let gap = (level.mean - total.mean) + (level.correction - total.correction);
            level.n as f64 * gap * gap
        }))
    };
    let ss_total = total.ss;
    let (df_between, df_within) = (k - 1, big_n - k);
    let ms_between = ss_between / df_between as f64;
    let ms_within = if df_within > 0 { ss_within / df_within as f64 } else { f64::NAN };
    let (f, p) = if ms_within.is_nan() {
        (f64::NAN, f64::NAN)
    } else if ms_within == 0.0 {
        if ms_between > 0.0 { (f64::INFINITY, 0.0) } else { (f64::NAN, f64::NAN) }
    } else {
        let f = ms_between / ms_within;
        (f, f_sf(f, df_between as f64, df_within as f64))
    };
    let s = ms_within.sqrt();
    let r2 = if ss_total > 0.0 { ss_between / ss_total } else { f64::NAN };
    let r2_adj = if ss_total > 0.0 { 1.0 - ms_within / (ss_total / (big_n as f64 - 1.0)) } else { f64::NAN };
    let r2_pred = if ss_total > 0.0 && present_levels.iter().all(|&i| summaries[i].n >= 2) {
        let press = fsum(present_levels.iter().map(|&i| {
            let n = summaries[i].n as f64;
            let factor = n / (n - 1.0);
            factor * factor * summaries[i].ss
        }));
        1.0 - press / ss_total
    } else {
        f64::NAN
    };
    let within_t = if df_within > 0 { t_isf(alpha / 2.0, df_within as f64) } else { f64::NAN };
    let levels = summaries
        .iter()
        .map(|level| {
            let sd = sd_of(level);
            let n = level.n as f64;
            let (lower, upper) = if level.n > 0 && input.equal_variances && df_within > 0 {
                let half = within_t * s / n.sqrt();
                (level.mean - half, level.mean + half)
            } else if level.n >= 2 && !input.equal_variances {
                let half = t_isf(alpha / 2.0, n - 1.0) * sd / n.sqrt();
                (level.mean - half, level.mean + half)
            } else {
                (f64::NAN, f64::NAN)
            };
            LevelSummary { n: level.n, mean: level.mean, stdev: sd, lower, upper }
        })
        .collect();
    let welch = (!input.equal_variances).then(|| {
        let used: Vec<&Centred> = present_levels.iter().map(|&i| &summaries[i]).collect();
        if !used.iter().all(|level| level.n >= 2 && level.ss > 0.0) {
            return WelchTest { df: [df_between as f64, f64::NAN], f: f64::NAN, p: f64::NAN };
        }
        let w: Vec<f64> = used.iter().map(|level| level.n as f64 / (level.ss / (level.n as f64 - 1.0))).collect();
        let big_w = fsum(w.iter().copied());
        // The weighted mean, as an offset from the first level's mean so nothing cancels.
        let base = used[0].mean;
        let offset = |level: &Centred| (level.mean - base) + level.correction - used[0].correction;
        let weighted = fsum(w.iter().zip(&used).map(|(wi, level)| wi * offset(level))) / big_w;
        let a = fsum(w.iter().zip(&used).map(|(wi, level)| {
            let gap = offset(level) - weighted;
            wi * gap * gap
        })) / (kf - 1.0);
        let lambda = fsum(w.iter().zip(&used).map(|(wi, level)| {
            let share = 1.0 - wi / big_w;
            share * share / (level.n as f64 - 1.0)
        }));
        let f = a / (1.0 + 2.0 * (kf - 2.0) * lambda / (kf * kf - 1.0));
        let df2 = (kf * kf - 1.0) / (3.0 * lambda);
        WelchTest { df: [df_between as f64, df2], f, p: f_sf(f, kf - 1.0, df2) }
    });
    let root2 = std::f64::consts::SQRT_2;
    // The studentized range's upper tail for k means, fitted once for every pair.
    let range =
        input.comparisons.iter().any(|&method| matches!(method, Comparison::Tukey | Comparison::GamesHowell)).then(|| UpperRange::new(kf));
    let mut comparisons = Vec::new();
    for &method in &input.comparisons {
        let pooled = method != Comparison::GamesHowell && s > 0.0;
        let nu = df_within as f64;
        if matches!(method, Comparison::Dunnett | Comparison::Hsu) {
            let used: Vec<(usize, &Centred)> = present_levels.iter().map(|&i| (i, &summaries[i])).collect();
            comparisons.push(if method == Comparison::Dunnett {
                with_control(&used, input.control, input.alternative, alpha, s, nu)
            } else {
                with_best(&used, input.best, alpha, s, nu)
            });
            continue;
        }
        let (critical, confidence) = match method {
            Comparison::Tukey if pooled => {
                let q = range.as_ref().map_or(f64::NAN, |range| range.isf(alpha, nu));
                (q, 1.0 - t_two_sided(q / root2, nu))
            }
            Comparison::Fisher if pooled => (within_t, studentized_range_cdf(within_t * root2, kf, nu)),
            _ => (f64::NAN, f64::NAN),
        };
        let mut pairs = Vec::new();
        for a in 0..k {
            for b in a + 1..k {
                let (i, j) = (present_levels[a], present_levels[b]);
                let (first, second) = (&summaries[i], &summaries[j]);
                let diff = (second.mean - first.mean) + (second.correction - first.correction);
                let nan = f64::NAN;
                let mut pair = PairComparison { i, j, diff, se: nan, lower: nan, upper: nan, t: nan, p: nan, df: None };
                let (ni, nj) = (first.n as f64, second.n as f64);
                match method {
                    Comparison::Tukey | Comparison::Fisher if pooled => {
                        let se = s * (1.0 / ni + 1.0 / nj).sqrt();
                        let t = diff / se;
                        let (half, p) = if method == Comparison::Tukey {
                            (critical * se / root2, range.as_ref().map_or(f64::NAN, |range| range.sf(t.abs() * root2, nu)))
                        } else {
                            (critical * se, t_two_sided(t, nu))
                        };
                        pair = PairComparison { se, lower: diff - half, upper: diff + half, t, p, ..pair };
                    }
                    Comparison::GamesHowell if first.n >= 2 && second.n >= 2 && (first.ss > 0.0 || second.ss > 0.0) => {
                        let (vi, vj) = (first.ss / (ni - 1.0) / ni, second.ss / (nj - 1.0) / nj);
                        let se = (vi + vj).sqrt();
                        let df = (vi + vj) * (vi + vj) / (vi * vi / (ni - 1.0) + vj * vj / (nj - 1.0));
                        let t = diff / se;
                        let range = range.as_ref().expect("fitted for Games-Howell's comparisons");
                        let q = range.isf(alpha, df);
                        let half = q * se / root2;
                        let p = range.sf(t.abs() * root2, df);
                        pair = PairComparison { se, lower: diff - half, upper: diff + half, t, p, df: Some(df), ..pair };
                    }
                    _ => {}
                }
                pairs.push(pair);
            }
        }
        let groups = if pairs.iter().all(|pair| !pair.p.is_nan()) {
            let means: Vec<f64> = present_levels.iter().map(|&i| summaries[i].mean + summaries[i].correction).collect();
            let place = |level: usize| present_levels.iter().position(|&i| i == level).unwrap_or(0);
            let local: Vec<(usize, usize, f64)> = pairs.iter().map(|pair| (place(pair.i), place(pair.j), pair.p)).collect();
            grouping(&means, &local, alpha).map(|letters| {
                let mut full = vec![None; input.levels.len()];
                for (a, &i) in present_levels.iter().enumerate() {
                    full[i] = Some(letters[a].clone());
                }
                full
            })
        } else {
            None
        };
        comparisons.push(ComparisonResult { method, critical, confidence, pairs, groups, best: None });
    }
    Ok(OneWayOutput {
        levels,
        anova: AnovaTable {
            df: [df_between, df_within, big_n - 1],
            ss: [ss_between, ss_within, ss_total],
            ms: [ms_between, ms_within],
            f,
            p,
        },
        s,
        r2,
        r2_adj,
        r2_pred,
        welch,
        comparisons,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_run_as_a_spreadsheets_columns() {
        assert_eq!([0, 1, 25, 26, 27, 701, 702].map(letters), ["A", "B", "Z", "AA", "AB", "ZZ", "AAA"]);
    }

    #[test]
    fn groups_share_a_letter_exactly_when_their_difference_is_not_significant() {
        // Four means a step apart, each next pair not different, the others different.
        let means = [1.0, 2.0, 3.0, 4.0];
        let p = |i: usize, j: usize| if j - i == 1 { 0.5 } else { 0.001 };
        let pairs: Vec<(usize, usize, f64)> = (0..4).flat_map(|i| (i + 1..4).map(move |j| (i, j, p(i, j)))).collect();
        assert_eq!(grouping(&means, &pairs, 0.05).unwrap(), ["C", "BC", "AB", "A"]);
        let none: Vec<(usize, usize, f64)> = pairs.iter().map(|&(i, j, _)| (i, j, 0.9)).collect();
        assert_eq!(grouping(&means, &none, 0.05).unwrap(), ["A", "A", "A", "A"]);
    }

    #[test]
    fn values_that_cancel_add_no_noise_to_the_mean() {
        // 10¹⁶ − 1/3 rounds to 10¹⁶, so a correction from the deviations was 2/9 too large.
        let c = centred(&[1e16, 1.0, -1e16]);
        assert_eq!((c.mean, c.mean + c.correction), (1.0 / 3.0, 1.0 / 3.0));
        assert_eq!(crate::factor_plots::mean(&[1e16, 1.0, -1e16, 2.0]), Some(0.75));
        // Near 10¹⁵ the remainder keeps the last digits: the mean of 10¹⁵ + 1 and 10¹⁵ + 2.
        let c = centred(&[1e15 + 1.0, 1e15 + 2.0]);
        assert_eq!(c.mean + c.correction, 1e15 + 1.5);
    }

    #[test]
    fn past_26_columns_letters_are_separated() {
        // Thirty means a step apart, each next pair alike: 29 columns, so level 27 is in AA and AB.
        let means: Vec<f64> = (0..30).map(|i| -(i as f64)).collect();
        let pairs: Vec<(usize, usize, f64)> =
            (0..30).flat_map(|i| (i + 1..30).map(move |j| (i, j, if j - i == 1 { 0.5 } else { 0.001 }))).collect();
        let groups = grouping(&means, &pairs, 0.05).unwrap();
        assert_eq!([&groups[0], &groups[1], &groups[26], &groups[27], &groups[29]], ["A", "A B", "Z AA", "AA AB", "AC"]);
    }
}
