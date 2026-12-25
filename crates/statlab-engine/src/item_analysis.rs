//! Item analysis (P9): whether 2 to 50 items (questions, checks, ratings) meant to measure one
//! thing hang together well enough to be added into one score, by Cronbach's (1951) alpha.
//!
//! - Rows with a missing value in any item are left out (listwise).
//! - Each item is centred as principal components centre their columns (shifted by its first
//!   value, departures in double-double), and the covariances are taken in double-double on
//!   departures scaled by one power of two, so items a billion off or near 1e±150 keep their
//!   digits.
//! - With "standardize", each item is first replaced by its z-scores, so the covariance matrix is
//!   the correlation matrix and alpha is the standardized alpha.
//! - Alpha = k/(k − 1)·(1 − Σ s²ᵢ/s²_T), s²_T = ΣΣ s_ij the total's variance; standardized
//!   alpha = k·r̄/(1 + (k − 1)·r̄), r̄ the mean correlation between distinct items.
//! - For each item left out: the adjusted total's mean Σ_{j≠i} x̄_j and standard deviation
//!   √(ΣΣ_{j,l≠i} s_jl); the item-adjusted total correlation Σ_{j≠i} s_ij / √(s_ii·s²_{T−i});
//!   the squared multiple correlation, the R² of the item on the others by least squares (the
//!   double-double QR, so items that are exact combinations of others give 1); and alpha with the
//!   item left out (none when one item is left).
//! - An item whose removal raises alpha by more than 10⁻¹² of max(1, |α|) is flagged.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::double_double::{Dd, sum};
use statlab_core::least_squares::least_squares;
use statlab_core::pymath::ldexp;

use crate::EngineError;
use crate::principal_components::{binary_exponent, centre, cross};

/// The most rows taken.
pub const MOST_ROWS: usize = 100_000;
/// The most items taken.
pub const MOST_ITEMS: usize = 50;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemAnalysisInput {
    /// Each item's values, null where missing.
    pub columns: Vec<Vec<Option<f64>>>,
    /// Whether to standardize each item first.
    #[serde(default)]
    pub standardize: bool,
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// Alpha of the items in `items`, from their covariance matrix (in any common units): none with
/// fewer than two items or a total with no spread.
fn alpha_of(c: &[Vec<Dd>], items: &[usize]) -> Option<Dd> {
    let k = items.len();
    if k < 2 {
        return None;
    }
    let total = sum(items.iter().flat_map(|&a| items.iter().map(move |&b| c[a][b])));
    if total.hi <= 0.0 {
        return None;
    }
    let diagonal = sum(items.iter().map(|&a| c[a][a]));
    Some(Dd::new(k as f64) / Dd::new((k - 1) as f64) * (Dd::ONE - diagonal / total))
}

#[allow(clippy::needless_range_loop, reason = "an item's index reads several matrices and lists at once")]
pub fn item_analysis(input: &ItemAnalysisInput) -> Result<Value, EngineError> {
    let k = input.columns.len();
    if !(2..=MOST_ITEMS).contains(&k) {
        return Err(EngineError::new(format!("Item analysis takes 2 to {MOST_ITEMS} items.")));
    }
    if input.columns.iter().any(|c| c.len() > MOST_ROWS) {
        return Err(EngineError::new(format!("Item analysis takes at most {MOST_ROWS} rows.")));
    }
    let centred = centre(&input.columns);
    let n = centred.rows.len();
    if n < 2 {
        return Err(err("Item analysis needs at least two rows with a value in every item."));
    }
    // One power of two for every item, so sums across items stay in the same units.
    let size = centred.departures.iter().flatten().fold(0.0f64, |m, d| m.max(d.hi.abs()));
    let shift = -binary_exponent(size);
    let scaled: Vec<Vec<Dd>> = centred.departures.iter().map(|c| c.iter().map(|d| d.scale(shift)).collect()).collect();
    let divisor = Dd::new((n - 1) as f64);
    let cov: Vec<Vec<Dd>> = (0..k).map(|a| (0..k).map(|b| cross(&scaled[a], &scaled[b]) / divisor).collect()).collect();
    let mut sds = Vec::with_capacity(k);
    for j in 0..k {
        let sd = ldexp(cov[j][j].sqrt().to_f64(), -shift);
        if sd.partial_cmp(&(4.0 * f64::EPSILON * centred.largest[j])) != Some(std::cmp::Ordering::Greater) {
            return Err(EngineError::new(format!("Every item needs some spread: item {} has the same value in every row used.", j + 1)));
        }
        sds.push(sd);
    }
    let unscale = |x: Dd| ldexp(x.to_f64(), -2 * shift);
    if !standardize_ok(&cov, &unscale, input.standardize) {
        return Err(err(
            "The values are too large or too small for their variances to be worked out: record them in other units, or standardize them.",
        ));
    }
    let corr: Vec<Vec<Dd>> =
        (0..k).map(|a| (0..k).map(|b| if a == b { Dd::ONE } else { cov[a][b] / (cov[a][a] * cov[b][b]).sqrt() }).collect()).collect();
    let pairs = (k * (k - 1)) as f64;
    let rbar = sum((0..k).flat_map(|a| (0..k).filter(move |&b| b != a).map(move |b| (a, b))).map(|(a, b)| corr[a][b])) / Dd::new(pairs);
    let standardized_alpha = Dd::new(k as f64) * rbar / (Dd::ONE + Dd::new((k - 1) as f64) * rbar);

    // The matrix the analysis works on, and the items' means and standard deviations in it.
    let c = if input.standardize { &corr } else { &cov };
    let (means, item_sds): (Vec<f64>, Vec<f64>) =
        if input.standardize { (vec![0.0; k], vec![1.0; k]) } else { (centred.means.clone(), sds.clone()) };
    let to_units = |x: Dd| if input.standardize { x.to_f64() } else { unscale(x) };
    let every: Vec<usize> = (0..k).collect();
    let total_var = sum(every.iter().flat_map(|&a| every.iter().map(move |&b| c[a][b])));
    if total_var.hi.is_nan() || total_var.hi <= 0.0 || total_var.to_f64() <= 1e-24 * sum(every.iter().map(|&a| c[a][a])).to_f64() {
        return Err(err(
            "The total of the items has no spread, so alpha cannot be worked out: some items cancel others (check for items scored the other way round).",
        ));
    }
    let alpha = alpha_of(c, &every).unwrap_or(Dd::new(f64::NAN));
    let total_mean = sum(means.iter().map(|&m| Dd::new(m)));

    // The squared multiple correlations: each item on the others by least squares, on the
    // scaled departures (the R² is the same for z-scores).
    let constant = vec![Dd::ONE; n];
    let mut omitted = Vec::with_capacity(k);
    let mut raise = Vec::new();
    for i in 0..k {
        let rest: Vec<usize> = every.iter().copied().filter(|&j| j != i).collect();
        let var = sum(rest.iter().flat_map(|&a| rest.iter().map(move |&b| c[a][b])));
        let crossed = sum(rest.iter().map(|&j| c[i][j]));
        let correlation = if var.hi > 0.0 { Some((crossed / (c[i][i] * var).sqrt()).to_f64()) } else { None };
        let mut columns = vec![constant.clone()];
        columns.extend(rest.iter().map(|&j| scaled[j].clone()));
        let y: Vec<f64> = scaled[i].iter().map(|d| d.to_f64()).collect();
        let fit = least_squares(&columns, &y, None);
        let smc = if fit.sst > 0.0 { (1.0 - fit.sse / fit.sst).clamp(0.0, 1.0) } else { 0.0 };
        let without = alpha_of(c, &rest);
        if let Some(without) = without
            && (without - alpha).to_f64() > 1e-12 * alpha.to_f64().abs().max(1.0)
        {
            raise.push(i);
        }
        omitted.push(json!({
            "mean": (total_mean - Dd::new(means[i])).to_f64(),
            "sd": if var.hi >= 0.0 { Some(to_units(var).sqrt()) } else { None },
            "correlation": correlation,
            "smc": smc,
            "alpha": without.map(Dd::to_f64),
        }));
    }
    Ok(json!({
        "n": n,
        "leftOut": centred.left_out,
        "k": k,
        "alpha": alpha.to_f64(),
        "standardizedAlpha": standardized_alpha.to_f64(),
        "meanCorrelation": rbar.to_f64(),
        "means": means,
        "sds": item_sds,
        "totalMean": total_mean.to_f64(),
        "totalSd": to_units(total_var).sqrt(),
        "covariance": (0..k).map(|a| (0..k).map(|b| unscale(cov[a][b])).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "correlation": (0..k).map(|a| (0..k).map(|b| corr[a][b].to_f64()).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "omitted": omitted,
        "raise": raise,
        "standardize": input.standardize,
    }))
}

/// Whether the variances (and the total's) can be written in the items' units: always for
/// z-scores, else when none overflows or falls below the smallest normal double.
fn standardize_ok(cov: &[Vec<Dd>], unscale: &dyn Fn(Dd) -> f64, standardize: bool) -> bool {
    if standardize {
        return true;
    }
    let k = cov.len();
    let total = sum((0..k).flat_map(|a| (0..k).map(move |b| (a, b))).map(|(a, b)| cov[a][b]));
    (0..k).all(|j| {
        let v = unscale(cov[j][j]);
        v.is_finite() && v >= f64::MIN_POSITIVE
    }) && unscale(total).is_finite()
}
