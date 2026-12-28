//! Graph › Advanced › Correlogram: the correlation of every pair of columns at once.
//!
//! - Each pair's r, N, interval and p-value are `association::correlation`'s: Pearson's, or
//!   Spearman's on the ranks, over the rows where both columns have a value.
//! - Holm's step-down p-values, for the family of the m pairs that have a p-value: with the
//!   p-values sorted, p̃₍ᵢ₎ = max over j ≤ i of min(1, (m − j + 1)·p₍ⱼ₎), so that a pair with p̃ < α
//!   keeps the chance of even one false alarm among them all at or below α.
//! - The critical |r| of the level for a pair of N rows, t/√(t² + N − 2) with t = t(1 − α/2; N − 2):
//!   the plain p-value is below α exactly when |r| passes it.
//! - The false alarms to expect if no pair were related: m·α.
//! - Order: as given, or by average linkage (`cluster::amalgamate`) on 1 − r, a pair with no r at a
//!   distance of 1.
//!
//! The Show-code Python (statlab-report's `scripts/correlation_map.rs`) computes the same with
//! SciPy, and scripts/references/correlationMap.py holds both to mpmath.

use serde::{Deserialize, Serialize};
use statlab_core::scipy::t_quantile;

use crate::EngineError;
use crate::association::{CorrelationInput, CorrelationMethod, correlation};
use crate::cluster::{amalgamate, leaf_order};

/// The most columns a correlogram takes.
pub const MOST_COLUMNS: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ColumnOrder {
    Given,
    Cluster,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorrelationMapInput {
    pub columns: Vec<Vec<Option<f64>>>,
    pub method: CorrelationMethod,
    pub level: f64,
    pub order: ColumnOrder,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MapPair {
    pub first: usize,
    pub second: usize,
    #[serde(rename = "N")]
    pub n: usize,
    pub r: f64,
    pub lower: f64,
    pub upper: f64,
    pub p: f64,
    pub holm: f64,
    pub critical: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CorrelationMapOutput {
    /// The columns in the order drawn.
    pub order: Vec<usize>,
    pub pairs: Vec<MapPair>,
    /// The pairs with a p-value, and the false alarms to expect among them were none related.
    pub tested: usize,
    pub expected: f64,
    /// The pairs whose plain p-value, and whose Holm's, is below α.
    pub significant: usize,
    pub holm_significant: usize,
    /// The fewest and most rows behind a pair.
    pub fewest: usize,
    pub most: usize,
}

/// The |r| at which the p-value of r = 0 on n rows is α.
pub fn critical_r(n: usize, alpha: f64) -> f64 {
    if n < 3 {
        return f64::NAN;
    }
    let nu = (n - 2) as f64;
    let t = t_quantile(alpha / 2.0, nu).abs();
    // t/√(t² + ν), as 1/√(1 + ν/t²) so that a large t keeps its digits.
    1.0 / (1.0 + nu / t / t).sqrt()
}

/// Holm's step-down adjusted p-values, NaN where there is no p-value.
pub fn holm(p: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..p.len()).filter(|&i| !p[i].is_nan()).collect();
    order.sort_by(|&a, &b| p[a].total_cmp(&p[b]));
    let mut out = vec![f64::NAN; p.len()];
    let mut reached = 0.0f64;
    for (j, &i) in order.iter().enumerate() {
        reached = reached.max(((order.len() - j) as f64 * p[i]).min(1.0));
        out[i] = reached;
    }
    out
}

pub fn correlation_map(input: &CorrelationMapInput) -> Result<CorrelationMapOutput, EngineError> {
    let k = input.columns.len();
    if !(2..=MOST_COLUMNS).contains(&k) {
        return Err(EngineError::new(format!("A correlogram takes 2 to {MOST_COLUMNS} columns.")));
    }
    let plain = correlation(&CorrelationInput { columns: input.columns.clone(), method: input.method, level: input.level })?.pairs;
    if plain.iter().all(|pair| pair.r.is_nan()) {
        return Err(EngineError::new("No pair of columns has two rows with different values in both."));
    }
    // The level of significance as the level gives it (0.95 gives 0.05, not 0.050000000000000044).
    let alpha: f64 = format!("{:.12}", 1.0 - input.level).parse().unwrap_or(1.0 - input.level);
    let adjusted = holm(&plain.iter().map(|pair| pair.p).collect::<Vec<f64>>());
    let order = match input.order {
        ColumnOrder::Given => (0..k).collect(),
        ColumnOrder::Cluster if k < 3 => (0..k).collect(),
        // The pairs come in the condensed order the clustering takes.
        ColumnOrder::Cluster => {
            let d = plain.iter().map(|pair| if pair.r.is_nan() { 1.0 } else { 1.0 - pair.r }).collect();
            leaf_order(k, &amalgamate(k, d, "average"))
        }
    };
    let pairs: Vec<MapPair> = plain
        .iter()
        .zip(&adjusted)
        .map(|(pair, &holm)| MapPair {
            first: pair.first,
            second: pair.second,
            n: pair.n,
            r: pair.r,
            lower: pair.lower,
            upper: pair.upper,
            p: pair.p,
            holm,
            critical: if pair.p.is_nan() { f64::NAN } else { critical_r(pair.n, alpha) },
        })
        .collect();
    let tested = pairs.iter().filter(|pair| !pair.p.is_nan()).count();
    Ok(CorrelationMapOutput {
        order,
        tested,
        expected: tested as f64 * alpha,
        significant: pairs.iter().filter(|pair| pair.p < alpha).count(),
        holm_significant: pairs.iter().filter(|pair| pair.holm < alpha).count(),
        fewest: pairs.iter().map(|pair| pair.n).min().unwrap_or(0),
        most: pairs.iter().map(|pair| pair.n).max().unwrap_or(0),
        pairs,
    })
}
