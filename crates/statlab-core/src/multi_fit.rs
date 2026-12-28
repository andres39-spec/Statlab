//! Least squares of several responses on one design matrix, in double-double arithmetic, for
//! MANOVA (P11): Householder's QR of the design as `least_squares.rs` takes it (each column and
//! each response scaled by a power of two, columns aliased in order by the same tolerance), with
//! the error's sums of squares and cross products over the responses and, for any group of
//! columns, the hypothesis's: what the error's matrix would grow by without them.

use crate::double_double::{Dd, sum};
use crate::least_squares::ALIAS_TOLERANCE;
use crate::symmetric::cholesky;

/// The power of two near |x|'s size: 2^k ≤ |x| < 2^(k+1); 0 for 0.
fn binary_exponent(x: f64) -> i32 {
    if x == 0.0 || !x.is_finite() {
        return 0;
    }
    let bits = x.abs().to_bits();
    let raw = ((bits >> 52) & 0x7ff) as i32;
    if raw == 0 { -1074 + (63 - (bits & ((1 << 52) - 1)).leading_zeros() as i32) } else { raw - 1023 }
}

/// The fit of every response.
#[derive(Clone, Debug)]
pub struct MultiFit {
    /// Whether each column was left out, being (nearly) a combination of the ones before it.
    pub aliased: Vec<bool>,
    /// The number of columns kept.
    pub rank: usize,
    /// Each response's power-of-two scale: every sum below is of the responses times 2^shift.
    pub response_shift: Vec<i32>,
    /// Each response's residuals, in scaled units.
    pub residuals: Vec<Vec<Dd>>,
    /// Each response's sum of squares about its mean, in scaled units.
    pub total: Vec<Dd>,
    kept: Vec<usize>,
    column_shift: Vec<i32>,
    /// Each response's coefficients of the kept columns, in scaled units.
    coefficients: Vec<Vec<Dd>>,
    /// R⁻¹ over the kept columns, in scaled units (upper triangular).
    r_inverse: Vec<Vec<Dd>>,
}

/// Fits each response on the columns (each of the responses' length; the first the constant).
/// Values must be finite.
pub fn multi_fit(columns: &[Vec<Dd>], responses: &[Vec<f64>]) -> MultiFit {
    let n = responses.first().map_or(0, Vec::len);
    let p = columns.len();
    let column_shift: Vec<i32> = columns.iter().map(|c| -binary_exponent(c.iter().fold(0.0f64, |m, v| m.max(v.hi.abs())))).collect();
    let response_shift: Vec<i32> = responses.iter().map(|y| -binary_exponent(y.iter().fold(0.0f64, |m, v| m.max(v.abs())))).collect();
    let mut a: Vec<Vec<Dd>> = columns.iter().zip(&column_shift).map(|(c, &s)| c.iter().map(|v| v.scale(s)).collect()).collect();
    let ys: Vec<Vec<Dd>> = responses.iter().zip(&response_shift).map(|(y, &s)| y.iter().map(|&v| Dd::new(v).scale(s)).collect()).collect();
    let mut b = ys.clone();

    let centred = |values: &[Dd]| -> Dd {
        let mean = sum(values.iter().copied()) / Dd::new(n as f64);
        sum(values.iter().map(|v| (*v - mean).square()))
    };
    let sizes: Vec<f64> = a
        .iter()
        .map(|col| {
            let constant = col.iter().all(|v| *v == col[0]);
            (if constant { sum(col.iter().map(|v| v.square())) } else { centred(col) }).sqrt().hi
        })
        .collect();
    let total: Vec<Dd> = ys.iter().map(|y| centred(y)).collect();

    let mut aliased = vec![false; p];
    let mut kept = Vec::new();
    let mut rank = 0;
    for j in 0..p {
        let left = if rank < n { sum(a[j][rank..].iter().map(|v| v.square())).sqrt() } else { Dd::ZERO };
        if rank >= n || sizes[j] == 0.0 || left.hi <= ALIAS_TOLERANCE * sizes[j] {
            aliased[j] = true;
            continue;
        }
        let v0 = a[j][rank];
        let alpha = if v0.hi >= 0.0 { -left } else { left };
        let mut u: Vec<Dd> = a[j][rank..].to_vec();
        u[0] = v0 - alpha;
        let half = left * (left + v0.abs());
        for column in a.iter_mut().skip(j + 1).chain(b.iter_mut()) {
            let column = &mut column[rank..];
            let f = sum(u.iter().zip(column.iter()).map(|(x, y)| *x * *y)) / half;
            for (c, x) in column.iter_mut().zip(&u) {
                *c = *c - f * *x;
            }
        }
        a[j][rank] = alpha;
        kept.push(j);
        rank += 1;
    }

    let r: Vec<Vec<Dd>> = (0..rank).map(|i| kept.iter().map(|&j| a[j][i]).collect()).collect();
    let mut r_inverse = vec![vec![Dd::ZERO; rank]; rank];
    for k in (0..rank).rev() {
        let (above, below) = r_inverse.split_at_mut(k + 1);
        let row = &mut above[k];
        row[k] = Dd::ONE / r[k][k];
        for (j, cell) in row.iter_mut().enumerate().skip(k + 1) {
            let s = sum((k + 1..=j).map(|i| r[k][i] * below[i - k - 1][j]));
            *cell = -s / r[k][k];
        }
    }
    let coefficients: Vec<Vec<Dd>> = b
        .iter()
        .map(|b| {
            let mut out = vec![Dd::ZERO; rank];
            for k in (0..rank).rev() {
                let s = sum((k + 1..rank).map(|i| r[k][i] * out[i]));
                out[k] = (b[k] - s) / r[k][k];
            }
            out
        })
        .collect();
    let design: Vec<Vec<Dd>> = kept.iter().map(|&j| columns[j].iter().map(|v| v.scale(column_shift[j])).collect()).collect();
    let residuals: Vec<Vec<Dd>> = ys
        .iter()
        .zip(&coefficients)
        .map(|(y, b)| (0..n).map(|i| y[i] - sum(design.iter().zip(b).map(|(x, c)| x[i] * *c))).collect())
        .collect();
    MultiFit { aliased, rank, response_shift, residuals, total, kept, column_shift, coefficients, r_inverse }
}

impl MultiFit {
    /// The error's sums of squares and cross products over the responses, in scaled units.
    pub fn error(&self) -> Vec<Vec<Dd>> {
        let k = self.residuals.len();
        let mut out = vec![vec![Dd::ZERO; k]; k];
        for (a, first) in self.residuals.iter().enumerate() {
            for (b, second) in self.residuals.iter().enumerate().skip(a) {
                let s = sum(first.iter().zip(second).map(|(x, y)| *x * *y));
                out[a][b] = s;
                out[b][a] = s;
            }
        }
        out
    }

    /// The factor G (a row for each response, a column for each of these columns) of the
    /// hypothesis's sums of squares and cross products H = GGᵀ, in scaled units: bᵀV⁻¹b with V
    /// these columns' block of (XᵀX)⁻¹. None when a column is aliased or V is singular.
    pub fn hypothesis(&self, own: &[usize]) -> Option<Vec<Vec<Dd>>> {
        let places: Vec<usize> = own.iter().map(|j| self.kept.iter().position(|k| k == j)).collect::<Option<_>>()?;
        let block: Vec<Vec<Dd>> = places
            .iter()
            .map(|&a| places.iter().map(|&b| sum((a.max(b)..self.rank).map(|c| self.r_inverse[a][c] * self.r_inverse[b][c]))).collect())
            .collect();
        let factor = cholesky(&block, 0.0).ok()?;
        Some(self.coefficients.iter().map(|b| factor.forward(&places.iter().map(|&a| b[a]).collect::<Vec<_>>())).collect())
    }

    /// Each response's fit at a row of the design matrix (every column's value), in scaled units.
    pub fn predict(&self, row: &[Dd]) -> Vec<Dd> {
        let scaled: Vec<Dd> = self.kept.iter().map(|&j| row[j].scale(self.column_shift[j])).collect();
        self.coefficients.iter().map(|b| sum(scaled.iter().zip(b).map(|(x, c)| *x * *c))).collect()
    }

    /// xᵀ(XᵀX)⁻¹x at a row of the design matrix: the fit's variance there over the error's.
    pub fn unscaled_variance(&self, row: &[Dd]) -> Dd {
        let scaled: Vec<Dd> = self.kept.iter().map(|&j| row[j].scale(self.column_shift[j])).collect();
        sum((0..self.rank).map(|k| sum((0..=k).map(|m| scaled[m] * self.r_inverse[m][k])).square()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::least_squares::least_squares;

    #[test]
    fn agrees_with_one_response_at_a_time() {
        let x: Vec<Vec<Dd>> =
            [[1.0; 6], [1.0, 1.0, 0.0, 0.0, -1.0, -1.0], [0.0, 0.0, 1.0, 1.0, -1.0, -1.0], [2.0, 3.0, 5.0, 7.0, 11.0, 12.5]]
                .iter()
                .map(|c| c.iter().map(|&v| Dd::new(v)).collect())
                .collect();
        let ys =
            vec![vec![1e9, 1e9 + 2.0, 1e9 + 1.0, 1e9 + 5.0, 1e9 + 4.0, 1e9 + 4.5], vec![1e-150, 3e-150, 2e-150, 2.5e-150, 7e-150, 4e-150]];
        let fit = multi_fit(&x, &ys);
        assert_eq!(fit.rank, 4);
        for (k, y) in ys.iter().enumerate() {
            let one = least_squares(&x, y, None);
            let shift = -2 * fit.response_shift[k];
            let near = |a: f64, b: f64| assert!((a - b).abs() <= 1e-14 * b.abs(), "{a} {b}");
            near(fit.error()[k][k].scale(shift).to_f64(), one.sse);
            near(fit.total[k].scale(shift).to_f64(), one.sst);
            let g = fit.hypothesis(&[1, 2]).unwrap();
            near(sum(g[k].iter().map(|v| v.square())).scale(shift).to_f64(), one.adjusted_ss(&[1, 2]));
            let row = [Dd::ONE, Dd::ONE, Dd::ZERO, Dd::new(4.0)];
            near(fit.predict(&row)[k].scale(-fit.response_shift[k]).to_f64(), one.predict(&row).0);
            near(fit.unscaled_variance(&row).to_f64(), one.predict(&row).1);
        }
    }
}
