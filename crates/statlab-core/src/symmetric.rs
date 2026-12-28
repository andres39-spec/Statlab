//! Small symmetric positive matrices in double-double arithmetic (`double_double.rs`), for the
//! multivariate methods of P11 (MANOVA, factor and discriminant analysis): Cholesky's factor
//! A = LLᵀ, solving with it, the inverse and the logarithm of the determinant.
//!
//! A matrix whose pivot falls to a given share of its own diagonal element is refused, with the
//! place of the pivot: a variable (nearly) an exact combination of the ones before it, as
//! 1 − R² of it on them is that share.

use crate::double_double::{Dd, sum};

/// Cholesky's lower triangle L of A = LLᵀ, row by row (row i holds i + 1 elements).
#[derive(Clone, Debug)]
pub struct Cholesky {
    pub lower: Vec<Vec<Dd>>,
}

/// L with A = LLᵀ, or the first variable whose pivot is at most `share` of its diagonal element
/// (or not above 0).
pub fn cholesky(a: &[Vec<Dd>], share: f64) -> Result<Cholesky, usize> {
    let p = a.len();
    let mut lower: Vec<Vec<Dd>> = Vec::with_capacity(p);
    for (i, given) in a.iter().enumerate() {
        let mut row: Vec<Dd> = Vec::with_capacity(i + 1);
        for (j, above) in lower.iter().enumerate() {
            let s = sum((0..j).map(|k| row[k] * above[k]));
            row.push((given[j] - s) / above[j]);
        }
        let pivot = given[i] - sum(row.iter().map(|v| v.square()));
        if given[i].hi.is_nan() || pivot.hi.is_nan() || pivot.hi <= 0.0 || pivot.hi <= share * given[i].hi {
            return Err(i);
        }
        row.push(pivot.sqrt());
        lower.push(row);
    }
    Ok(Cholesky { lower })
}

impl Cholesky {
    /// L⁻¹b.
    pub fn forward(&self, b: &[Dd]) -> Vec<Dd> {
        let mut out: Vec<Dd> = Vec::with_capacity(b.len());
        for (row, &value) in self.lower.iter().zip(b) {
            let i = out.len();
            let s = sum(row[..i].iter().zip(&out).map(|(l, x)| *l * *x));
            out.push((value - s) / row[i]);
        }
        out
    }

    /// L⁻ᵀb.
    pub fn backward(&self, b: &[Dd]) -> Vec<Dd> {
        let p = b.len();
        let mut out = vec![Dd::ZERO; p];
        for i in (0..p).rev() {
            let s = sum((i + 1..p).map(|k| self.lower[k][i] * out[k]));
            out[i] = (b[i] - s) / self.lower[i][i];
        }
        out
    }

    /// A⁻¹b.
    pub fn solve(&self, b: &[Dd]) -> Vec<Dd> {
        self.backward(&self.forward(b))
    }

    /// A⁻¹.
    pub fn inverse(&self) -> Vec<Vec<Dd>> {
        let p = self.lower.len();
        let mut out: Vec<Vec<Dd>> =
            (0..p).map(|j| self.solve(&(0..p).map(|i| if i == j { Dd::ONE } else { Dd::ZERO }).collect::<Vec<_>>())).collect();
        // The two halves agree to rounding; keep one.
        let halves = out.clone();
        for (i, row) in out.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate().take(i) {
                *cell = halves[j][i];
            }
        }
        out
    }

    /// ln|A| = 2Σ ln Lᵢᵢ.
    pub fn ln_determinant(&self) -> f64 {
        2.0 * self.lower.iter().enumerate().map(|(i, row)| row[i].to_f64().ln()).sum::<f64>()
    }
}

/// The eigenvalues of a symmetric matrix of doubles, largest first, and their unit eigenvectors
/// (one a row), by Jacobi's rotations.
pub fn eigen(matrix: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let p = matrix.len();
    let mut a = matrix.to_vec();
    // The eigenvectors as rows, so that each turn runs along two of them.
    let mut v: Vec<Vec<f64>> = (0..p).map(|i| (0..p).map(|j| if i == j { 1.0 } else { 0.0 }).collect()).collect();
    for _ in 0..60 {
        let (mut all, mut off) = (0.0, 0.0);
        for (i, row) in a.iter().enumerate() {
            for (j, x) in row.iter().enumerate() {
                all += x * x;
                off += if i == j { 0.0 } else { x * x };
            }
        }
        if off <= 1e-36 * all {
            break;
        }
        for i in 0..p {
            for j in i + 1..p {
                let aij = a[i][j];
                if aij == 0.0 {
                    continue;
                }
                let theta = (a[j][j] - a[i][i]) / (2.0 * aij);
                let t = theta.signum() / (theta.abs() + theta.hypot(1.0));
                let c = 1.0 / t.hypot(1.0);
                let s = t * c;
                for row in &mut a {
                    let (x, y) = (row[i], row[j]);
                    row[i] = c * x - s * y;
                    row[j] = s * x + c * y;
                }
                turn_rows(&mut a, i, j, c, s);
                a[i][j] = 0.0;
                a[j][i] = 0.0;
                turn_rows(&mut v, i, j, c, s);
            }
        }
    }
    let mut order: Vec<usize> = (0..p).collect();
    order.sort_by(|&x, &y| a[y][y].total_cmp(&a[x][x]).then(x.cmp(&y)));
    (order.iter().map(|&i| a[i][i]).collect(), order.iter().map(|&i| v[i].clone()).collect())
}

fn turn_rows(rows: &mut [Vec<f64>], i: usize, j: usize, c: f64, s: f64) {
    let (head, tail) = rows.split_at_mut(j);
    for (x, y) in head[i].iter_mut().zip(&mut tail[0]) {
        (*x, *y) = (c * *x - s * *y, s * *x + c * *y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matrix(rows: &[&[f64]]) -> Vec<Vec<Dd>> {
        rows.iter().map(|row| row.iter().map(|&v| Dd::new(v)).collect()).collect()
    }

    #[test]
    fn factors_solves_and_inverts() {
        // Hilbert's 4 × 4 matrix times 420, whose inverse is Hilbert's integers over 420.
        let a =
            matrix(&[&[420.0, 210.0, 140.0, 105.0], &[210.0, 140.0, 105.0, 84.0], &[140.0, 105.0, 84.0, 70.0], &[105.0, 84.0, 70.0, 60.0]]);
        let factor = cholesky(&a, 1e-12).unwrap();
        let hilbert = [
            [16.0, -120.0, 240.0, -140.0],
            [-120.0, 1200.0, -2700.0, 1680.0],
            [240.0, -2700.0, 6480.0, -4200.0],
            [-140.0, 1680.0, -4200.0, 2800.0],
        ];
        for (row, exact) in factor.inverse().iter().zip(hilbert) {
            for (cell, exact) in row.iter().zip(exact) {
                assert!((cell.to_f64() * 420.0 - exact).abs() <= 1e-13 * exact.abs(), "{} {exact}", cell.to_f64() * 420.0);
            }
        }
        // |H₄| = 1/6048000, so |420·H₄| = 420⁴/6048000 = 5145.
        assert!((factor.ln_determinant() - 5145f64.ln()).abs() < 1e-14);
        let x = factor.solve(&[Dd::new(875.0), Dd::new(539.0), Dd::new(399.0), Dd::new(319.0)]);
        for v in x {
            assert!((v.to_f64() - 1.0).abs() < 1e-15);
        }
    }

    #[test]
    fn names_the_combination() {
        let a = matrix(&[&[1.0, 0.0, 1.0], &[0.0, 1.0, 1.0], &[1.0, 1.0, 2.0]]);
        assert_eq!(cholesky(&a, 1e-12).unwrap_err(), 2);
        assert_eq!(cholesky(&matrix(&[&[0.0]]), 1e-12).unwrap_err(), 0);
    }
}
