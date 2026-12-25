//! Principal components (P9): the eigenvalues and eigenvectors of the correlation or covariance
//! matrix of 2 to 50 columns, with each row's scores.
//!
//! - Rows with a missing value in any column are left out (listwise).
//! - Each column is shifted by its first value used, its mean taken as that value plus the mean of
//!   the exact departures, and each row's departure from the mean held in double-double
//!   arithmetic, so columns a billion off keep the digits that differ; the departures are scaled by
//!   a power of two (each column its own for the correlation matrix, one for all for the
//!   covariance), so values near 1e±150 neither overflow nor underflow.
//! - Covariance S = Σ(x − x̄)(x − x̄)ᵀ/(n − 1); correlation R_ij = S_ij/√(S_ii·S_jj), in
//!   double-double.
//! - The eigenvalues and eigenvectors by Jacobi's cyclic rotations in double-double (about 32
//!   digits), so the smallest eigenvalues keep their digits; largest first, with each eigenvalue's
//!   proportion λ_k/Σλ and the cumulative proportion.
//! - An eigenvalue at or below 10⁻¹² of the largest is 0: no spread at all in that direction (a
//!   column an exact combination of others, or fewer rows than columns). Eigenvalues within 10⁻⁹
//!   of the largest of each other are tied (runs of neighbours, zeros included); a tied
//!   component's eigenvector is not unique (any turn within their plane serves), so it is not
//!   given, nor its scores.
//! - Each eigenvector is turned so that its largest coefficient is positive, the first of those
//!   within 10⁻⁹ of the largest in size (so (a, −a) reads (+, −)): an eigenvector's sign is
//!   arbitrary, and other programs may show a component with every sign reversed.
//! - Scores: each row's standardized values (correlation) or departures from the means (covariance)
//!   times the eigenvector, so each component's scores average 0 and have its eigenvalue as their
//!   variance; a component whose eigenvalue is 0 scores 0 everywhere.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::double_double::{Dd, sum};
use statlab_core::pymath::ldexp;

use crate::EngineError;

/// The most rows taken.
pub const MOST_ROWS: usize = 100_000;
/// The most columns taken.
pub const MOST_COLUMNS: usize = 50;
/// An eigenvalue at or below this share of the largest is 0.
pub const ZERO_SHARE: f64 = 1e-12;
/// Eigenvalues within this share of the largest of each other are tied.
pub const TIE_SHARE: f64 = 1e-9;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrincipalComponentsInput {
    /// Each column's values, null where missing.
    pub columns: Vec<Vec<Option<f64>>>,
    /// "correlation" or "covariance".
    #[serde(default = "correlation")]
    pub matrix: String,
    /// How many components to give eigenvectors (and scores) for; all when null.
    #[serde(default)]
    pub components: Option<usize>,
    /// Whether to give every component's scores, rather than the first two's (for the score plot).
    #[serde(default)]
    pub scores: bool,
}

fn correlation() -> String {
    "correlation".to_owned()
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// The power of two near |x|'s size: 2^k ≤ |x| < 2^(k+1); 0 for 0.
pub(crate) fn binary_exponent(x: f64) -> i32 {
    if x == 0.0 || !x.is_finite() {
        return 0;
    }
    let bits = x.abs().to_bits();
    let raw = ((bits >> 52) & 0x7ff) as i32;
    if raw == 0 { -1074 + (63 - (bits & ((1 << 52) - 1)).leading_zeros() as i32) } else { raw - 1023 }
}

/// The columns' complete rows, their means, and each row's departure from its column's mean in
/// double-double (unscaled), for principal components and item analysis.
pub(crate) struct Centred {
    /// The rows used, by their index in the columns.
    pub rows: Vec<usize>,
    /// How many rows had a missing value.
    pub left_out: usize,
    pub means: Vec<f64>,
    /// Each column's departures, one per row used.
    pub departures: Vec<Vec<Dd>>,
    /// Each column's largest size among the rows used.
    pub largest: Vec<f64>,
}

/// The complete rows of the columns (each value finite), centred in double-double.
pub(crate) fn centre(columns: &[Vec<Option<f64>>]) -> Centred {
    let length = columns.iter().map(Vec::len).max().unwrap_or(0);
    let cell = |c: &Vec<Option<f64>>, i: usize| c.get(i).copied().flatten().filter(|x| x.is_finite());
    let rows: Vec<usize> = (0..length).filter(|&i| columns.iter().all(|c| cell(c, i).is_some())).collect();
    let n = rows.len();
    let mut means = Vec::new();
    let mut departures = Vec::new();
    let mut largest = Vec::new();
    for column in columns {
        let values: Vec<f64> = rows.iter().map(|&i| cell(column, i).unwrap_or(0.0)).collect();
        let origin = values.first().copied().unwrap_or(0.0);
        let shifted: Vec<Dd> = values.iter().map(|&x| Dd::new(x) - Dd::new(origin)).collect();
        let mean_shift = if n > 0 { sum(shifted.iter().copied()) / Dd::new(n as f64) } else { Dd::ZERO };
        means.push((Dd::new(origin) + mean_shift).to_f64());
        departures.push(shifted.iter().map(|&d| d - mean_shift).collect());
        largest.push(values.iter().fold(0.0f64, |m, x| m.max(x.abs())));
    }
    Centred { rows, left_out: length - n, means, departures, largest }
}

/// Σ a·b over two columns of departures, in double-double.
pub(crate) fn cross(a: &[Dd], b: &[Dd]) -> Dd {
    sum(a.iter().zip(b).map(|(x, y)| *x * *y))
}

/// Σ a·bₘ for each of several columns bₘ, each summed in order exactly as [`cross`] sums it, four
/// at a time side by side, which the processor adds at once.
pub(crate) fn crosses(a: &[Dd], bs: &[&[Dd]]) -> Vec<Dd> {
    let mut out = Vec::with_capacity(bs.len());
    for group in bs.chunks(4) {
        if group.len() < 4 {
            out.extend(group.iter().map(|b| cross(a, b)));
            continue;
        }
        let mut sums = [Dd::ZERO; 4];
        for (i, x) in a.iter().enumerate() {
            for (sum, b) in sums.iter_mut().zip(group) {
                *sum = *sum + *x * b[i];
            }
        }
        out.extend(sums);
    }
    out
}

/// The symmetric matrix of Σ a·b/divisor over every pair of columns, each pair's sum as [`cross`]
/// gives it, worked once for each pair.
pub(crate) fn cross_products(columns: &[Vec<Dd>], divisor: Dd) -> Vec<Vec<Dd>> {
    let k = columns.len();
    let mut matrix = vec![vec![Dd::ZERO; k]; k];
    for a in 0..k {
        let later: Vec<&[Dd]> = columns[a..].iter().map(Vec::as_slice).collect();
        for (offset, value) in crosses(&columns[a], &later).into_iter().enumerate() {
            matrix[a][a + offset] = value / divisor;
            matrix[a + offset][a] = value / divisor;
        }
    }
    matrix
}

/// The eigenvalues and eigenvectors (as columns of the second) of a symmetric matrix, by Jacobi's
/// cyclic rotations in double-double, in no particular order.
#[allow(clippy::needless_range_loop, reason = "each rotation reads and writes two rows and two columns of the matrix at once")]
pub(crate) fn jacobi(matrix: &[Vec<Dd>]) -> (Vec<Dd>, Vec<Vec<Dd>>) {
    let p = matrix.len();
    let mut a: Vec<Vec<Dd>> = matrix.to_vec();
    let mut v: Vec<Vec<Dd>> = (0..p).map(|i| (0..p).map(|j| if i == j { Dd::ONE } else { Dd::ZERO }).collect()).collect();
    for sweep in 0..100 {
        let mut off = 0.0;
        let mut all = 0.0;
        for i in 0..p {
            for j in 0..p {
                let s = a[i][j].hi * a[i][j].hi;
                all += s;
                if i != j {
                    off += s;
                }
            }
        }
        if off <= 1e-68 * all || off == 0.0 {
            break;
        }
        for i in 0..p {
            for j in i + 1..p {
                let aij = a[i][j];
                if aij.hi == 0.0 {
                    continue;
                }
                // Once the rotations have settled, an element too small to move either diagonal
                // element in its 33rd digit is set to 0.
                if sweep > 3 && aij.hi.abs() <= 1e-34 * a[i][i].hi.abs().min(a[j][j].hi.abs()) {
                    a[i][j] = Dd::ZERO;
                    a[j][i] = Dd::ZERO;
                    continue;
                }
                let theta = (a[j][j] - a[i][i]) / (aij + aij);
                let t = if theta.hi.abs() > 1e30 {
                    Dd::ONE / (theta + theta)
                } else {
                    let root = (theta.square() + Dd::ONE).sqrt();
                    if theta.hi >= 0.0 { Dd::ONE / (theta + root) } else { -(Dd::ONE / (root - theta)) }
                };
                let c = Dd::ONE / (t.square() + Dd::ONE).sqrt();
                let s = t * c;
                for row in a.iter_mut() {
                    let (x, y) = (row[i], row[j]);
                    row[i] = c * x - s * y;
                    row[j] = s * x + c * y;
                }
                for k in 0..p {
                    let (x, y) = (a[i][k], a[j][k]);
                    a[i][k] = c * x - s * y;
                    a[j][k] = s * x + c * y;
                }
                a[i][j] = Dd::ZERO;
                a[j][i] = Dd::ZERO;
                for row in v.iter_mut() {
                    let (x, y) = (row[i], row[j]);
                    row[i] = c * x - s * y;
                    row[j] = s * x + c * y;
                }
            }
        }
    }
    ((0..p).map(|i| a[i][i]).collect(), v)
}

/// Whether an eigenvector must be turned so that its largest coefficient (the first within 10⁻⁹
/// of the largest in size) is positive.
pub(crate) fn must_turn(vector: &[f64]) -> bool {
    let big = vector.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    vector.iter().position(|x| x.abs() >= big * (1.0 - TIE_SHARE)).is_some_and(|first| vector[first] < 0.0)
}

#[allow(clippy::needless_range_loop, reason = "a column's index reads several matrices and lists at once")]
pub fn principal_components(input: &PrincipalComponentsInput) -> Result<Value, EngineError> {
    let p = input.columns.len();
    if !(2..=MOST_COLUMNS).contains(&p) {
        return Err(EngineError::new(format!("Principal components take 2 to {MOST_COLUMNS} columns.")));
    }
    let covariance = match input.matrix.as_str() {
        "correlation" => false,
        "covariance" => true,
        _ => return Err(err("The matrix is the correlation or the covariance matrix.")),
    };
    if input.columns.iter().any(|c| c.len() > MOST_ROWS) {
        return Err(EngineError::new(format!("Principal components take at most {MOST_ROWS} rows.")));
    }
    let k = input.components.unwrap_or(p);
    if !(1..=p).contains(&k) {
        return Err(err("The number of components is from 1 to the number of columns."));
    }
    let centred = centre(&input.columns);
    let n = centred.rows.len();
    if n < 2 {
        return Err(err("Principal components need at least two rows with a value in every column."));
    }

    // Each column's scale: its own power of two for the correlation matrix, one for all for the
    // covariance matrix.
    let size = |j: usize| centred.departures[j].iter().fold(0.0f64, |m, d| m.max(d.hi.abs()));
    let own: Vec<i32> = (0..p).map(|j| -binary_exponent(size(j))).collect();
    let common = own.iter().copied().min().unwrap_or(0);
    // Each column's departures and covariances in its own scale first, for its spread.
    let own_scaled: Vec<Vec<Dd>> = (0..p).map(|j| centred.departures[j].iter().map(|d| d.scale(own[j])).collect()).collect();
    let divisor = Dd::new((n - 1) as f64);
    let own_cov = cross_products(&own_scaled, divisor);
    let mut sds = Vec::with_capacity(p);
    for j in 0..p {
        let sd = ldexp(own_cov[j][j].sqrt().to_f64(), -own[j]);
        // A spread within a few units in the last place of the values is rounding, none at all.
        if sd.partial_cmp(&(4.0 * f64::EPSILON * centred.largest[j])) != Some(std::cmp::Ordering::Greater) {
            return Err(EngineError::new(format!(
                "Every column needs some spread: column {} has the same value in every row used.",
                j + 1
            )));
        }
        sds.push(sd);
    }
    if covariance
        && (0..p).any(|j| {
            let variance = ldexp(own_cov[j][j].to_f64(), -2 * own[j]);
            !variance.is_finite() || variance < f64::MIN_POSITIVE
        })
    {
        return Err(err(
            "The values are too large or too small for their variances to be worked out: record them in other units, or use the correlation matrix.",
        ));
    }
    // The covariance matrix in one scale for all, the largest column's.
    let shift: Vec<i32> = if covariance { vec![common; p] } else { own.clone() };
    let scaled: Vec<Vec<Dd>> = (0..p).map(|j| own_scaled[j].iter().map(|d| d.scale(shift[j] - own[j])).collect()).collect();
    let cov: Vec<Vec<Dd>> = (0..p).map(|a| (0..p).map(|b| own_cov[a][b].scale(shift[a] - own[a] + shift[b] - own[b])).collect()).collect();
    let matrix: Vec<Vec<Dd>> = if covariance {
        cov.clone()
    } else {
        (0..p)
            .map(|a| (0..p).map(|b| if a == b { Dd::ONE } else { own_cov[a][b] / (own_cov[a][a] * own_cov[b][b]).sqrt() }).collect())
            .collect()
    };

    let (values, vectors) = jacobi(&matrix);
    let mut order: Vec<usize> = (0..p).collect();
    order.sort_by(|&x, &y| (values[y] - values[x]).hi.total_cmp(&0.0).then(x.cmp(&y)));
    let top = values[order[0]].to_f64();
    let unscale = |x: f64| if covariance { ldexp(x, -2 * common) } else { x };
    // In scaled units, each eigenvalue (0 at or below its share of the largest) and its vector.
    let kept: Vec<Dd> = order.iter().map(|&c| if values[c].to_f64() <= ZERO_SHARE * top { Dd::ZERO } else { values[c] }).collect();
    let mut tied = vec![false; p];
    let mut ties: Vec<[usize; 2]> = Vec::new();
    let mut c = 0;
    while c < p {
        let mut m = c;
        while m + 1 < p && (kept[m] - kept[m + 1]).to_f64() <= TIE_SHARE * top {
            m += 1;
        }
        if m > c {
            ties.push([c, m]);
            for flag in tied.iter_mut().take(m + 1).skip(c) {
                *flag = true;
            }
        }
        c = m + 1;
    }
    // Each eigenvector in double-double, turned by the convention, and rounded.
    let exact: Vec<Vec<Dd>> = order
        .iter()
        .map(|&c| {
            let column: Vec<Dd> = (0..p).map(|j| vectors[j][c]).collect();
            let rounded: Vec<f64> = column.iter().map(|x| x.to_f64()).collect();
            if must_turn(&rounded) { column.iter().map(|x| -*x).collect() } else { column }
        })
        .collect();
    let unit_vectors: Vec<Vec<f64>> = exact.iter().map(|v| v.iter().map(|x| x.to_f64()).collect()).collect();
    let total = sum(kept.iter().copied());
    let average = total.to_f64() / p as f64;
    let mut running = Dd::ZERO;
    let mut proportion = Vec::with_capacity(p);
    let mut cumulative = Vec::with_capacity(p);
    for value in &kept {
        running = running + *value;
        proportion.push((*value / total).to_f64());
        cumulative.push((running / total).to_f64());
    }

    // The scores, in double-double from the scaled departures.
    let shown = if input.scores { k } else { k.min(2) };
    // The standardized values (correlation) or scaled departures (covariance).
    let standard: Vec<Vec<Dd>> = if covariance {
        scaled.clone()
    } else {
        (0..p)
            .map(|j| {
                let sd = cov[j][j].sqrt();
                scaled[j].iter().map(|x| *x / sd).collect()
            })
            .collect()
    };
    let scores: Vec<Vec<Option<f64>>> = (0..n)
        .map(|i| {
            // The row's values side by side, and its dot product with each eigenvector.
            let row: Vec<Dd> = standard.iter().map(|column| column[i]).collect();
            let vectors: Vec<&[Dd]> = exact[..shown].iter().map(Vec::as_slice).collect();
            let dots = crosses(&row, &vectors);
            (0..shown)
                .map(|c| {
                    if tied[c] {
                        return None;
                    }
                    if kept[c] == Dd::ZERO {
                        return Some(0.0);
                    }
                    let s = dots[c];
                    Some(if covariance { ldexp(s.to_f64(), -common) } else { s.to_f64() })
                })
                .collect()
        })
        .collect();

    let matrix_out: Vec<Vec<f64>> = (0..p)
        .map(|a| (0..p).map(|b| if covariance { ldexp(cov[a][b].to_f64(), -2 * common) } else { matrix[a][b].to_f64() }).collect())
        .collect();
    let vectors_out: Vec<Value> = (0..k).map(|c| if tied[c] { Value::Null } else { json!(unit_vectors[c]) }).collect();
    Ok(json!({
        "n": n,
        "leftOut": centred.left_out,
        "rows": centred.rows,
        "means": centred.means,
        "sds": sds,
        "matrix": matrix_out,
        "eigenvalues": kept.iter().map(|v| unscale(v.to_f64())).collect::<Vec<_>>(),
        "proportion": proportion,
        "cumulative": cumulative,
        "vectors": vectors_out,
        "ties": ties,
        "zeros": kept.iter().filter(|v| **v == Dd::ZERO).count(),
        "above": kept.iter().filter(|v| v.to_f64() > average * (1.0 + TIE_SHARE)).count(),
        "scores": scores,
        "covariance": covariance,
        "components": k,
    }))
}
