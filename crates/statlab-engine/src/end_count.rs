//! The dominant-cause tests of two groups (P5): Tukey's end-count test, the B vs C test, paired
//! comparisons and product/process search.
//!
//! - **The end count** (Tukey, "A quick, compact, two-sample test to Duckworth's specifications",
//!   Technometrics 1(1), 1959): when one group holds the highest value and the other the lowest, the
//!   values of the high group above every value of the other plus the values of the low group below
//!   every value of the first. The high group must hold the highest value alone and the low group
//!   the lowest alone, else the count is 0; a value tied with the other group's extreme counts one
//!   half. Tukey's critical counts 7, 10 and 13 give about 5%, 1% and 0.1% two-sided for groups of
//!   similar size. With n values in the smaller group and N in the larger, Tukey's correction takes
//!   one off the count when 3 + 4n/3 < N < 2n and ⌊(N − n + 1)/n⌋ when N ≥ 2n (as Sachs gives it),
//!   which keeps the chance of a corrected 7 near 5% (0.050 to 0.057 at N = 3n to 8n); the verdict
//!   itself takes the exact chance below.
//! - **The exact chance** of a count at least this large, both groups' ways, when the labels fall on
//!   the pooled values at random: each way of placing the high group's labels over the blocks of tied
//!   values is counted from the first block holding a value of the low group and the last block
//!   holding one of the high group, with binomial coefficients of each block and of the blocks
//!   between (Pascal's triangle in doubles, within about 1e-13 of the exact fraction to 500 values).
//!   Past 500 values the chance is Tukey's for large groups, 2pq·Σ_{s ≥ t} Σ_{a=1}^{s−1} pᵃq^{s−a}
//!   with p and q the groups' shares, t/2ᵗ for equal groups, which ignores ties.
//! - **Bhote's confidence** (World Class Quality, 2nd ed., 2000): an end count of 6 gives 90%
//!   confidence, 7 gives 95%, 10 gives 99% and 13 gives 99.9%, Tukey's counts with one more below,
//!   read from the corrected count.
//! - **B vs C**: when every unit of B outranks every unit of C, the chance of that by luck is
//!   1/C(n_B + n_C, n_B); with overlap, the exact one-sided Mann-Whitney test of B's rank sum
//!   (`nonparametrics.rs`), in the direction that is better.
//! - **Paired comparisons and product/process search**: the end count of each characteristic or
//!   process parameter between good and bad units, ranked by count.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::sum::np_median;

use crate::EngineError;
use crate::means_tests::Alternative;
use crate::nonparametrics::{MannWhitneyInput, mann_whitney};

/// Up to how many pooled values the end count's chance is counted exactly.
pub const EXACT_MOST: usize = 500;
/// The most units a B vs C test takes, the most the exact Mann-Whitney test counts.
pub const B_VS_C_MOST: usize = 100;
/// The most characteristics or parameters paired comparisons and product/process search take.
pub const MOST_FEATURES: usize = 200;
/// The most values an end-count test takes.
pub const MOST_VALUES: usize = 100_000;

fn present(values: &[Option<f64>]) -> Vec<f64> {
    values.iter().flatten().copied().collect()
}

fn sorted(mut values: Vec<f64>) -> Vec<f64> {
    values.sort_by(f64::total_cmp);
    values
}

/// A group's size, missing values, median and extremes, from its sorted values.
fn summary(values: &[f64], missing: usize) -> Value {
    json!({
        "n": values.len(),
        "missing": missing,
        "median": np_median(values),
        "min": values.first(),
        "max": values.last(),
    })
}

/// The top and bottom counts when `high` holds the highest value alone and `low` the lowest alone.
fn one_way(high: &[f64], low: &[f64]) -> Option<(f64, f64)> {
    let (high_min, high_max) = (high[0], high[high.len() - 1]);
    let (low_min, low_max) = (low[0], low[low.len() - 1]);
    if !(high_max > low_max && low_min < high_min) {
        return None;
    }
    let side = |values: &[f64], beyond: &dyn Fn(f64) -> bool, edge: f64| -> f64 {
        values
            .iter()
            .map(|&v| {
                if beyond(v) {
                    1.0
                } else if v == edge {
                    0.5
                } else {
                    0.0
                }
            })
            .sum()
    };
    Some((side(high, &|v| v > low_max, low_max), side(low, &|v| v < high_min, high_min)))
}

/// The end count of two sorted groups: its top and bottom parts and which group (0 or 1) holds the
/// top, or a count of 0 with neither.
fn ends(first: &[f64], second: &[f64]) -> (f64, f64, Option<usize>) {
    if let Some((top, bottom)) = one_way(first, second) {
        (top, bottom, Some(0))
    } else if let Some((top, bottom)) = one_way(second, first) {
        (top, bottom, Some(1))
    } else {
        (0.0, 0.0, None)
    }
}

/// Binomial coefficients C(n, k) for n up to a size, by Pascal's rule in doubles.
struct Pascal {
    rows: Vec<f64>,
}

impl Pascal {
    fn new(size: usize) -> Pascal {
        let mut rows = Vec::with_capacity((size + 1) * (size + 2) / 2);
        for n in 0..=size {
            let start = rows.len();
            for k in 0..=n {
                rows.push(if k == 0 || k == n { 1.0 } else { rows[start - n + k - 1] + rows[start - n + k] });
            }
        }
        Pascal { rows }
    }

    fn c(&self, n: usize, k: usize) -> f64 {
        if k > n { 0.0 } else { self.rows[n * (n + 1) / 2 + k] }
    }
}

/// A sum of positive terms with Neumaier's compensation.
#[derive(Default)]
struct Sum {
    total: f64,
    lost: f64,
}

impl Sum {
    fn add(&mut self, x: f64) {
        let t = self.total + x;
        self.lost += if self.total.abs() >= x.abs() { (self.total - t) + x } else { (x - t) + self.total };
        self.total = t;
    }

    fn value(&self) -> f64 {
        self.total + self.lost
    }
}

/// How many ways of placing `m` labels of the high group over the tied blocks (sizes from the
/// highest value down) give twice the end count, with that group on top, at least `t2`.
fn high_ways(blocks: &[usize], m: usize, t2: usize, pascal: &Pascal) -> f64 {
    let k = blocks.len();
    let total: usize = blocks.iter().sum();
    let mut pre = vec![0; k + 1];
    for (b, &size) in blocks.iter().enumerate() {
        pre[b + 1] = pre[b] + size;
    }
    let mut ways = Sum::default();
    // Every high label above every low one: the count is every value.
    if 2 * total >= t2 && (1..k).any(|b| pre[b] == m) {
        ways.add(1.0);
    }
    // i: the first block holding a low label; kx: the high labels in it, each tied with the low
    // group's highest value, a half each.
    for i in 1..k {
        let before = pre[i];
        if before > m {
            break;
        }
        let si = blocks[i];
        for kx in 0..si {
            let used = before + kx;
            if used > m {
                break;
            }
            let top2 = 2 * before + kx;
            let head = pascal.c(si, kx);
            // Block i also holds the last high label.
            if kx >= 1 && used == m && i + 1 < k && top2 + 2 * (total - pre[i + 1]) + (si - kx) >= t2 {
                ways.add(head);
            }
            // j: the last block holding a high label, before the last block; ky: the low labels in it.
            for j in i + 1..k - 1 {
                let sj = blocks[j];
                let middle = pre[j] - pre[i + 1];
                let after = total - pre[j + 1];
                for ky in 0..sj {
                    let last = sj - ky;
                    if used + last > m {
                        continue;
                    }
                    let rest = m - used - last;
                    if rest > middle || top2 + 2 * after + ky < t2 {
                        continue;
                    }
                    ways.add(head * pascal.c(sj, ky) * pascal.c(middle, rest));
                }
            }
        }
    }
    ways.value()
}

/// The sizes of the blocks of tied values of both groups pooled, from the highest value down.
fn tied_blocks(first: &[f64], second: &[f64]) -> Vec<usize> {
    let mut pooled: Vec<f64> = first.iter().chain(second).copied().collect();
    pooled.sort_by(|a, b| b.total_cmp(a));
    let mut blocks: Vec<usize> = Vec::new();
    for (i, v) in pooled.iter().enumerate() {
        if i > 0 && *v == pooled[i - 1] {
            *blocks.last_mut().expect("a block") += 1;
        } else {
            blocks.push(1);
        }
    }
    blocks
}

/// Tukey's chance for large groups of an end count of at least `count`, either group on top, with
/// `p` the first group's share of the values.
fn large_sample_tail(count: f64, p: f64) -> f64 {
    let q = 1.0 - p;
    let t = count.ceil().max(2.0) as u64;
    // g(s) = Σ_{a=1}^{s−1} pᵃq^{s−a}: g(2) = pq, g(s + 1) = q·g(s) + pˢq.
    let (mut g, mut power, mut sum) = (p * q, p * p, Sum::default());
    let mut s = 2;
    loop {
        if s >= t {
            sum.add(g);
            if g < 1e-18 * sum.value() || g == 0.0 {
                break;
            }
        }
        g = q * g + power * q;
        power *= p;
        s += 1;
        if s > 10_000_000 {
            break;
        }
    }
    (2.0 * p * q * sum.value()).min(1.0)
}

/// The chance, both groups' ways, of an end count of at least `count` when the groups do not
/// differ, and whether it is exact.
fn tail(first: &[f64], second: &[f64], count: f64) -> (f64, bool) {
    if count <= 0.0 {
        return (1.0, true);
    }
    let total = first.len() + second.len();
    if total > EXACT_MOST {
        return (large_sample_tail(count, first.len() as f64 / total as f64), false);
    }
    let blocks = tied_blocks(first, second);
    let pascal = Pascal::new(total);
    let t2 = (2.0 * count).round() as usize;
    let ways = high_ways(&blocks, first.len(), t2, &pascal) + high_ways(&blocks, second.len(), t2, &pascal);
    ((ways / pascal.c(total, first.len())).min(1.0), true)
}

/// Tukey's correction for unequal sizes and Bhote's confidence: what comes off the count (none
/// while the larger group holds at most 3 + 4n/3 values, n the smaller's; one up to 2n; past that
/// ⌊(N − n + 1)/n⌋), whether the second form applies, the count compared, and the confidence it
/// reaches (none below 6).
fn levels(n1: usize, n2: usize, count: f64) -> (usize, bool, f64, Option<f64>) {
    let (small, large) = (n1.min(n2), n1.max(n2));
    let past = 3 * large > 9 + 4 * small;
    let beyond = past && large >= 2 * small;
    let correction = if !past {
        0
    } else if beyond {
        (large - small + 1) / small
    } else {
        1
    };
    let effective = (count - correction as f64).max(0.0);
    let confidence = if effective >= 13.0 {
        Some(0.999)
    } else if effective >= 10.0 {
        Some(0.99)
    } else if effective >= 7.0 {
        Some(0.95)
    } else if effective >= 6.0 {
        Some(0.90)
    } else {
        None
    };
    (correction, beyond, effective, confidence)
}

/// The end-count test of two sorted groups, without their summaries.
fn end_count_of(first: &[f64], second: &[f64]) -> Value {
    let (top, bottom, high) = ends(first, second);
    let count = top + bottom;
    let (p, exact) = tail(first, second, count);
    let (correction, beyond, effective, confidence) = levels(first.len(), second.len(), count);
    json!({
        "high": high,
        "top": top,
        "bottom": bottom,
        "count": count,
        "p": p,
        "exact": exact,
        "adjusted": correction > 0,
        "beyond": beyond,
        "correction": correction,
        "effective": effective,
        "confidence": confidence,
        "medianDiff": np_median(first) - np_median(second),
    })
}

fn check_values(values: &[f64]) -> Result<(), EngineError> {
    if values.iter().any(|v| !v.is_finite()) {
        return Err(EngineError::new("Every value must be a finite number."));
    }
    Ok(())
}

// ---- The end-count test --------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EndCountInput {
    pub first: Vec<Option<f64>>,
    pub second: Vec<Option<f64>>,
}

pub fn end_count(input: &EndCountInput) -> Result<Value, EngineError> {
    let (first, second) = (sorted(present(&input.first)), sorted(present(&input.second)));
    if first.is_empty() || second.is_empty() {
        return Err(EngineError::new("Each group needs at least one value."));
    }
    check_values(&first)?;
    check_values(&second)?;
    if first.len() + second.len() > MOST_VALUES {
        return Err(EngineError::new(format!("The end-count test takes at most {MOST_VALUES} values.")));
    }
    let mut out = end_count_of(&first, &second);
    out["first"] = summary(&first, input.first.len() - first.len());
    out["second"] = summary(&second, input.second.len() - second.len());
    Ok(out)
}

// ---- The B vs C test -----------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BVsCInput {
    pub better: Vec<Option<f64>>,
    pub current: Vec<Option<f64>>,
    /// Whether a higher value is better.
    pub higher: bool,
}

/// 1/C(n, k), C(n, k) by its factors, exact while it is below 2⁵³.
fn inverse_choose(n: usize, k: usize) -> f64 {
    let k = k.min(n - k);
    1.0 / (1..=k).fold(1.0, |acc, i| acc * (n - k + i) as f64 / i as f64)
}

pub fn b_vs_c(input: &BVsCInput) -> Result<Value, EngineError> {
    let (better, current) = (sorted(present(&input.better)), sorted(present(&input.current)));
    if better.is_empty() || current.is_empty() {
        return Err(EngineError::new("B and C each need at least one unit."));
    }
    check_values(&better)?;
    check_values(&current)?;
    let total = better.len() + current.len();
    if total > B_VS_C_MOST {
        return Err(EngineError::new(format!("A B vs C test takes at most {B_VS_C_MOST} units; for more, use the Mann-Whitney test.")));
    }
    let test = mann_whitney(&MannWhitneyInput {
        first: better.iter().map(|&v| Some(v)).collect(),
        second: current.iter().map(|&v| Some(v)).collect(),
        hypothesized: 0.0,
        alternative: if input.higher { Alternative::Greater } else { Alternative::Less },
        level: 0.95,
    })?;
    // The worst B and the best C, and how far the worst B sits beyond the best C.
    let (worst_better, best_current) =
        if input.higher { (better[0], current[current.len() - 1]) } else { (better[better.len() - 1], current[0]) };
    let gap = if input.higher { worst_better - best_current } else { best_current - worst_better };
    let as_good = |c: f64| if input.higher { c >= worst_better } else { c <= worst_better };
    let overlap = current.iter().filter(|&&c| as_good(c)).count();
    Ok(json!({
        "better": summary(&better, input.better.len() - better.len()),
        "current": summary(&current, input.current.len() - current.len()),
        "higher": input.higher,
        "allOutrank": gap > 0.0,
        "pAll": inverse_choose(total, better.len()),
        "worstBetter": worst_better,
        "bestCurrent": best_current,
        "gap": gap,
        "overlap": overlap,
        "medianDiff": np_median(&better) - np_median(&current),
        "rankSum": test.statistic,
        "p": test.p,
    }))
}

// ---- Paired comparisons and product/process search -----------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchInput {
    /// Each characteristic's or parameter's value for each unit, None where one is missing.
    pub features: Vec<Vec<Option<f64>>>,
    /// Whether each unit is bad, None where its status is missing.
    pub bad: Vec<Option<bool>>,
}

pub fn search(input: &SearchInput) -> Result<Value, EngineError> {
    if input.features.is_empty() {
        return Err(EngineError::new("Choose at least one characteristic to compare."));
    }
    if input.features.len() > MOST_FEATURES {
        return Err(EngineError::new(format!("At most {MOST_FEATURES} characteristics can be compared at once.")));
    }
    let units = input.bad.len();
    if input.features.iter().any(|feature| feature.len() != units) {
        return Err(EngineError::new("Every characteristic needs one value a unit, as the good/bad column has."));
    }
    let (good_units, bad_units) =
        (input.bad.iter().filter(|&&b| b == Some(false)).count(), input.bad.iter().filter(|&&b| b == Some(true)).count());
    if good_units == 0 || bad_units == 0 {
        return Err(EngineError::new("The comparison needs at least one good unit and one bad unit."));
    }
    if units > MOST_VALUES {
        return Err(EngineError::new(format!("The comparison takes at most {MOST_VALUES} units.")));
    }
    let mut features = Vec::with_capacity(input.features.len());
    for (index, feature) in input.features.iter().enumerate() {
        let of = |wanted: bool| -> Vec<Option<f64>> {
            feature.iter().zip(&input.bad).filter(|(_, b)| **b == Some(wanted)).map(|(v, _)| *v).collect()
        };
        let (good_cells, bad_cells) = (of(false), of(true));
        let (good, bad) = (sorted(present(&good_cells)), sorted(present(&bad_cells)));
        if good.is_empty() || bad.is_empty() {
            return Err(EngineError::new(format!(
                "Characteristic {} needs a value for at least one good unit and one bad unit.",
                index + 1
            )));
        }
        check_values(&good)?;
        check_values(&bad)?;
        let mut row = end_count_of(&good, &bad);
        row["good"] = summary(&good, good_cells.len() - good.len());
        row["bad"] = summary(&bad, bad_cells.len() - bad.len());
        features.push(row);
    }
    // Ranked by end count, then by the chance, then as given.
    let mut order: Vec<usize> = (0..features.len()).collect();
    let key = |i: usize, field: &str| features[i][field].as_f64().unwrap_or(f64::NAN);
    order.sort_by(|&a, &b| key(b, "count").total_cmp(&key(a, "count")).then(key(a, "p").total_cmp(&key(b, "p"))).then(a.cmp(&b)));
    Ok(json!({
        "features": features,
        "order": order,
        "good": good_units,
        "bad": bad_units,
        "unclassified": units - good_units - bad_units,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_the_article_example_and_its_chance() {
        let a = sorted(vec![14.2, 15.1, 13.8, 14.6, 15.4, 14.0, 14.9, 13.5]);
        let b = sorted(vec![15.8, 16.3, 14.8, 15.6, 16.9, 15.2, 16.1, 14.1]);
        let (top, bottom, high) = ends(&a, &b);
        assert_eq!((top, bottom, high), (5.0, 3.0, Some(1)));
        let (p, exact) = tail(&a, &b, 8.0);
        assert!(exact);
        assert!((p - 0.0198912198912199).abs() < 1e-15, "{p}");
    }

    #[test]
    fn tukeys_correction_follows_the_sizes() {
        // n = 6: none to N = 11 (3 + 4n/3 = 11), one at 12, then ⌊(N − n + 1)/n⌋; n = 8: one at 14.
        assert_eq!(levels(6, 11, 7.0), (0, false, 7.0, Some(0.95)));
        assert_eq!(levels(12, 6, 7.0), (1, true, 6.0, Some(0.90)));
        assert_eq!(levels(6, 18, 9.0), (2, true, 7.0, Some(0.95)));
        assert_eq!(levels(6, 24, 9.0), (3, true, 6.0, Some(0.90)));
        assert_eq!(levels(8, 14, 7.0), (1, false, 6.0, Some(0.90)));
        assert_eq!(levels(3, 20, 23.0), (6, true, 17.0, Some(0.999)));
        // At N = 3n two come off and at 4n three: a corrected 7 keeps its chance near 5%.
        // Distinct values: the chance depends only on the sizes.
        let values = |n: i32, shift: f64| -> Vec<f64> { (0..n).map(|i| f64::from(i) + shift).collect() };
        let (p, _) = tail(&values(10, 0.0), &values(30, 0.5), 9.0);
        assert!((p - 0.054182270476088513).abs() < 1e-14, "{p}");
        let (p, _) = tail(&values(6, 0.0), &values(24, 0.5), 10.0);
        assert!((p - 0.05612900509452234).abs() < 1e-14, "{p}");
    }

    #[test]
    fn large_groups_give_tukeys_t_over_two_to_the_t() {
        for t in [7.0, 10.0, 13.0] {
            let p = large_sample_tail(t, 0.5);
            assert!((p - t / 2f64.powf(t)).abs() < 1e-15 * p.max(1e-300), "{t}: {p}");
        }
    }
}
