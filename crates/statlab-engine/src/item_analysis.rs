//! Item analysis (P9): whether 2 to 50 items (questions, checks, ratings) meant to measure one
//! thing hang together well enough to be added into one score, by Cronbach's (1951) alpha.
//!
//! - Rows with a missing value in any item are left out (listwise).
//! - Each item is centred as principal components centre their columns (shifted by its first
//!   value, departures in double-double), and the cross-products are taken in double-double on
//!   each item's departures scaled by its own power of two, then brought to one scale for all, so
//!   items a billion off, near 1e±150 or of very different sizes keep their digits.
//! - With "standardize", each item is first replaced by its z-scores, so the covariance matrix is
//!   the correlation matrix and alpha is the standardized alpha.
//! - Alpha = k/(k − 1)·(1 − Σ s²ᵢ/s²_T), s²_T = ΣΣ s_ij the total's variance; standardized
//!   alpha = k·r̄/(1 + (k − 1)·r̄), r̄ the mean correlation between distinct items.
//! - For each item left out: the adjusted total's mean Σ_{j≠i} x̄_j and standard deviation
//!   √(ΣΣ_{j,l≠i} s_jl); the item-adjusted total correlation Σ_{j≠i} s_ij / √(s_ii·s²_{T−i});
//!   the squared multiple correlation, the R² of the item on the others by least squares (the
//!   double-double QR on the rows of the correlation matrix's Cholesky factor, whose
//!   cross-products are the standardized rows', so one k × k factor serves every item and items
//!   that are exact combinations of others give 1); and alpha with the item left out (none when
//!   one item is left).
//! - An item whose removal raises alpha by more than 10⁻¹² of max(1, |α|) is flagged.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::double_double::{Dd, sum};
use statlab_core::least_squares::least_squares;
use statlab_core::pymath::ldexp;

use crate::EngineError;
use crate::principal_components::{binary_exponent, centre, cross_products};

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
    // Each item's departures scaled by its own power of two, and their cross-products, for each
    // item's spread and the correlations; then the covariances in one scale for all, the largest
    // item's, so sums across items stay in the same units.
    let size = |j: usize| centred.departures[j].iter().fold(0.0f64, |m, d| m.max(d.hi.abs()));
    let own: Vec<i32> = (0..k).map(|j| -binary_exponent(size(j))).collect();
    let shift = own.iter().copied().min().unwrap_or(0);
    let own_scaled: Vec<Vec<Dd>> = (0..k).map(|j| centred.departures[j].iter().map(|d| d.scale(own[j])).collect()).collect();
    let divisor = Dd::new((n - 1) as f64);
    let own_cov = cross_products(&own_scaled, divisor);
    let mut sds = Vec::with_capacity(k);
    for j in 0..k {
        let sd = ldexp(own_cov[j][j].sqrt().to_f64(), -own[j]);
        if sd.partial_cmp(&(4.0 * f64::EPSILON * centred.largest[j])) != Some(std::cmp::Ordering::Greater) {
            return Err(EngineError::new(format!("Every item needs some spread: item {} has the same value in every row used.", j + 1)));
        }
        sds.push(sd);
    }
    let cov = symmetric(k, |a, b| own_cov[a][b].scale(shift - own[a] + shift - own[b]));
    let unscale = |x: Dd| ldexp(x.to_f64(), -2 * shift);
    if !input.standardize
        && !((0..k).all(|j| {
            let v = ldexp(own_cov[j][j].to_f64(), -2 * own[j]);
            v.is_finite() && v >= f64::MIN_POSITIVE
        }) && unscale(sum(cov.iter().flatten().copied())).is_finite())
    {
        return Err(err(
            "The values are too large or too small for their variances to be worked out: record them in other units, or standardize them.",
        ));
    }
    let corr = symmetric(k, |a, b| if a == b { Dd::ONE } else { own_cov[a][b] / (own_cov[a][a] * own_cov[b][b]).sqrt() });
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

    // The squared multiple correlations: each item's R² on the others, by least squares on the
    // rows of the correlation matrix's factor (UᵀU = R, so every cross-product, and with them
    // each least squares, is the one on the standardized rows), once for all items.
    let factor = cholesky(&corr);
    let mut omitted = Vec::with_capacity(k);
    let mut raise = Vec::new();
    for i in 0..k {
        let rest: Vec<usize> = every.iter().copied().filter(|&j| j != i).collect();
        // The other items' matrix in their own largest item's scale (so items far smaller than
        // the one left out keep their digits), the adjusted total's variance in it, and
        // Σ_{j≠i} s_ij/√(s_ii·s²_{T−i}) as Σ r_ij·√s_jj/√s²_{T−i}.
        let own_rest = rest.iter().map(|&j| own[j]).min().unwrap_or(0);
        let entry =
            |a: usize, b: usize| if input.standardize { corr[a][b] } else { own_cov[a][b].scale(own_rest - own[a] + own_rest - own[b]) };
        let var = sum(rest.iter().flat_map(|&a| rest.iter().map(move |&b| entry(a, b))));
        let crossed = sum(rest.iter().map(|&j| corr[i][j] * entry(j, j).sqrt()));
        let correlation = if var.hi > 0.0 { Some((crossed / var.sqrt()).to_f64()) } else { None };
        let rest_sd = if input.standardize { var.to_f64().sqrt() } else { ldexp(var.to_f64(), -2 * own_rest).sqrt() };
        let columns: Vec<Vec<Dd>> = rest.iter().map(|&j| factor.iter().map(|row| row[j]).collect()).collect();
        let y: Vec<f64> = factor.iter().map(|row| row[i].to_f64()).collect();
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
            "sd": if var.hi >= 0.0 { Some(rest_sd) } else { None },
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
        "covariance": (0..k).map(|a| (0..k).map(|b| ldexp(own_cov[a][b].to_f64(), -own[a] - own[b])).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "correlation": (0..k).map(|a| (0..k).map(|b| corr[a][b].to_f64()).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "omitted": omitted,
        "raise": raise,
        "standardize": input.standardize,
    }))
}

/// A symmetric k × k matrix from its entries on and above the diagonal.
#[allow(clippy::needless_range_loop, reason = "each entry is written at (a, b) and at (b, a)")]
fn symmetric(k: usize, entry: impl Fn(usize, usize) -> Dd) -> Vec<Vec<Dd>> {
    let mut matrix = vec![vec![Dd::ZERO; k]; k];
    for a in 0..k {
        for b in a..k {
            let value = entry(a, b);
            matrix[a][b] = value;
            matrix[b][a] = value;
        }
    }
    matrix
}

/// The upper-triangular factor U of a correlation matrix, UᵀU = R, by Cholesky's method in
/// double-double, its rows as the second index's columns. A pivot at the level of rounding (an item
/// an exact combination of the ones before it, or fewer rows than items) leaves a row of zeros, so
/// the least squares on U find that item aliased, as on the rows themselves.
fn cholesky(r: &[Vec<Dd>]) -> Vec<Vec<Dd>> {
    let k = r.len();
    let mut u = vec![vec![Dd::ZERO; k]; k];
    for j in 0..k {
        let pivot = r[j][j] - sum((0..j).map(|m| u[m][j].square()));
        if pivot.hi <= 1e-28 * r[j][j].hi {
            continue;
        }
        let root = pivot.sqrt();
        u[j][j] = root;
        for l in j + 1..k {
            u[j][l] = (r[j][l] - sum((0..j).map(|m| u[m][j] * u[m][l]))) / root;
        }
    }
    u
}
