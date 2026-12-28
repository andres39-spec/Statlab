//! Linear least squares by Householder's QR decomposition in double-double arithmetic
//! (`double_double.rs`), for every regression of P6: the fitted line plot, regression with
//! continuous and categorical terms, and the general linear model.
//!
//! - Each column of the design matrix, and the response, is first scaled by a power of two
//!   (exactly) so that its largest value is near 1, so values near 1e±200 neither overflow nor
//!   underflow; with weights, each row is multiplied by √wᵢ.
//! - The columns are reduced in the order given (no pivoting, so the sequential sums of squares
//!   are each column's own, after the columns before it). A column is aliased, and left out, when
//!   what remains of it after the columns kept before it is at most `ALIAS_TOLERANCE` of its size
//!   about its mean (when the model has a constant column; of its size, otherwise): then
//!   1 − R² of that column on the ones before it is below 10⁻¹⁸, a variance inflation factor past
//!   10¹⁸. NIST's Filip, the hardest of its certified linear regressions, keeps each of its eleven
//!   columns at 6·10⁻⁸ or more.
//! - The coefficients solve R·b = Qᵀy; fits and residuals are taken from the design matrix itself,
//!   in double-double, so the error sum of squares keeps its digits when the fit is near exact;
//!   (XᵀWX)⁻¹ = R⁻¹R⁻ᵀ gives the standard errors, and each row's leverage is ‖R⁻ᵀxᵢ‖².
//!
//! Double-double keeps about 32 digits, so results lose digits only past a condition number of
//! about 10¹⁶: NIST's Filip (about 10¹⁵ in its raw powers) and Wampler 1 to 5 keep every digit
//! printed, where a double-precision QR keeps 7 or fewer of Filip's.

use crate::double_double::Dd;
use crate::pymath::ldexp;

/// A column is aliased when what remains of it is at most this share of its size (about its mean
/// when the model has a constant).
pub const ALIAS_TOLERANCE: f64 = 1e-9;

/// A least-squares fit.
#[derive(Clone, Debug)]
pub struct LeastSquares {
    /// Each column's coefficient; NaN for an aliased column.
    pub coefficients: Vec<f64>,
    /// Whether each column was left out, being (nearly) a combination of the ones before it.
    pub aliased: Vec<bool>,
    /// The number of columns kept.
    pub rank: usize,
    /// The (weighted) error sum of squares, Σwᵢeᵢ².
    pub sse: f64,
    /// The (weighted) sum of squares about the (weighted) mean of the response.
    pub sst: f64,
    /// Each column's sequential sum of squares: what it adds to the fit after the columns before
    /// it (0 for an aliased column).
    pub sequential: Vec<f64>,
    pub fitted: Vec<f64>,
    /// yᵢ − ŷᵢ.
    pub residuals: Vec<f64>,
    /// Each row's leverage, wᵢ·xᵢᵀ(XᵀWX)⁻¹xᵢ.
    pub leverage: Vec<f64>,
    /// Each row's 1 − leverage, taken in double-double before rounding, so a leverage near 1 (a
    /// run far from the rest) keeps its distance from 1.
    pub unleveraged: Vec<f64>,
    /// The kept columns' indices, in order.
    kept: Vec<usize>,
    /// Each column's power-of-two scale, and the response's.
    column_shift: Vec<i32>,
    response_shift: i32,
    /// The weights' power-of-four scale (each wᵢ times 4^weight_shift).
    weight_shift: i32,
    /// The kept columns' coefficients in scaled units.
    scaled_coefficients: Vec<Dd>,
    /// R⁻¹ over the kept columns, in scaled units (upper triangular, row-major).
    r_inverse: Vec<Vec<Dd>>,
}

/// The power of two near |x|'s size: 2^k ≤ |x| < 2^(k+1); 0 for 0.
fn binary_exponent(x: f64) -> i32 {
    if x == 0.0 || !x.is_finite() {
        return 0;
    }
    let bits = x.abs().to_bits();
    let raw = ((bits >> 52) & 0x7ff) as i32;
    if raw == 0 {
        // A subnormal: its leading bit's place.
        -1074 + (63 - (bits & ((1 << 52) - 1)).leading_zeros() as i32)
    } else {
        raw - 1023
    }
}

/// Fits y on the columns (each of y's length) by least squares, with optional weights.
///
/// Values must be finite; weights finite and positive (a row of weight 0 should be left out by
/// the caller).
pub fn least_squares(columns: &[Vec<Dd>], y: &[f64], weights: Option<&[f64]>) -> LeastSquares {
    let n = y.len();
    let p = columns.len();

    // Scales by powers of two.
    let column_shift: Vec<i32> = columns.iter().map(|c| -binary_exponent(c.iter().fold(0.0f64, |m, v| m.max(v.hi.abs())))).collect();
    let response_shift = -binary_exponent(y.iter().fold(0.0f64, |m, v| m.max(v.abs())));
    let weight_shift = weights.map_or(0, |w| -binary_exponent(w.iter().fold(0.0f64, |m, v| m.max(*v))).div_euclid(2));
    let root_weights: Vec<Dd> = match weights {
        Some(w) => w.iter().map(|&w| Dd::new(ldexp(w, 2 * weight_shift)).sqrt()).collect(),
        None => vec![Dd::ONE; n],
    };

    // The scaled, weighted design matrix by columns, and response.
    let mut a: Vec<Vec<Dd>> =
        columns.iter().zip(&column_shift).map(|(c, &s)| c.iter().zip(&root_weights).map(|(v, w)| v.scale(s) * *w).collect()).collect();
    let mut b: Vec<Dd> = y.iter().zip(&root_weights).map(|(&v, w)| Dd::new(ldexp(v, response_shift)) * *w).collect();

    // Whether the model has a constant column, and each column's size to judge aliasing by.
    let constant = columns.iter().any(|c| !c.is_empty() && c[0] != Dd::ZERO && c.iter().all(|v| *v == c[0]));
    let total_weight = crate::double_double::sum(root_weights.iter().map(|w| w.square()));
    let centred_norm = |values: &[Dd]| -> Dd {
        // values are already weighted by √w; the weighted mean is Σ√w·(√w·x)/Σw.
        let mean = crate::double_double::sum(values.iter().zip(&root_weights).map(|(v, w)| *v * *w)) / total_weight;
        crate::double_double::sum(values.iter().zip(&root_weights).map(|(v, w)| (*v - mean * *w).square())).sqrt()
    };
    let sizes: Vec<Dd> = a
        .iter()
        .zip(columns)
        .map(|(col, raw)| {
            let is_constant = !raw.is_empty() && raw.iter().all(|v| *v == raw[0]);
            if constant && !is_constant { centred_norm(col) } else { crate::double_double::sum(col.iter().map(|v| v.square())).sqrt() }
        })
        .collect();
    let sst = if constant {
        let centred = centred_norm(&b);
        ldexp(centred.square().to_f64(), -2 * response_shift - 2 * weight_shift)
    } else {
        ldexp(crate::double_double::sum(b.iter().map(|v| v.square())).to_f64(), -2 * response_shift - 2 * weight_shift)
    };

    // Householder's reflections, column by column.
    let mut aliased = vec![false; p];
    let mut kept = Vec::new();
    let mut rank = 0;
    for j in 0..p {
        if rank >= n {
            aliased[j] = true;
            continue;
        }
        let norm = crate::double_double::sum(a[j][rank..].iter().map(|v| v.square())).sqrt();
        if sizes[j].hi == 0.0 || norm.hi <= ALIAS_TOLERANCE * sizes[j].hi {
            aliased[j] = true;
            continue;
        }
        let v0 = a[j][rank];
        let alpha = if v0.hi >= 0.0 { -norm } else { norm };
        let mut u: Vec<Dd> = a[j][rank..].to_vec();
        u[0] = v0 - alpha;
        // uᵀu/2 = ‖v‖(‖v‖ + |v₀|).
        let half = norm * (norm + v0.abs());
        let reflect = |column: &mut [Dd]| {
            let s = crate::double_double::sum(u.iter().zip(column.iter()).map(|(x, y)| *x * *y));
            let f = s / half;
            for (c, x) in column.iter_mut().zip(&u) {
                *c = *c - f * *x;
            }
        };
        for column in a.iter_mut().skip(j + 1) {
            reflect(&mut column[rank..]);
        }
        reflect(&mut b[rank..]);
        a[j][rank] = alpha;
        for v in a[j][rank + 1..].iter_mut() {
            *v = Dd::ZERO;
        }
        kept.push(j);
        rank += 1;
    }

    // R over the kept columns, its inverse, and the coefficients.
    let r: Vec<Vec<Dd>> = (0..rank).map(|i| kept.iter().map(|&j| a[j][i]).collect()).collect();
    let mut r_inverse = vec![vec![Dd::ZERO; rank]; rank];
    for k in (0..rank).rev() {
        // Row k from the rows below it, already inverted.
        let (above, below) = r_inverse.split_at_mut(k + 1);
        let row = &mut above[k];
        row[k] = Dd::ONE / r[k][k];
        for (j, cell) in row.iter_mut().enumerate().skip(k + 1) {
            let s = crate::double_double::sum((k + 1..=j).map(|i| r[k][i] * below[i - k - 1][j]));
            *cell = -s / r[k][k];
        }
    }
    let mut scaled_coefficients = vec![Dd::ZERO; rank];
    for k in (0..rank).rev() {
        let s = crate::double_double::sum((k + 1..rank).map(|i| r[k][i] * scaled_coefficients[i]));
        scaled_coefficients[k] = (b[k] - s) / r[k][k];
    }
    let mut coefficients = vec![f64::NAN; p];
    let mut sequential = vec![0.0; p];
    for (k, &j) in kept.iter().enumerate() {
        coefficients[j] = ldexp(scaled_coefficients[k].to_f64(), column_shift[j] - response_shift);
        sequential[j] = ldexp(b[k].square().to_f64(), -2 * response_shift - 2 * weight_shift);
    }

    // Fits, residuals and leverages from the design matrix itself.
    let mut fitted = Vec::with_capacity(n);
    let mut residuals = Vec::with_capacity(n);
    let mut leverage = Vec::with_capacity(n);
    let mut unleveraged = Vec::with_capacity(n);
    let mut sse = Dd::ZERO;
    for i in 0..n {
        let row: Vec<Dd> = kept.iter().map(|&j| columns[j][i].scale(column_shift[j])).collect();
        let fit = crate::double_double::sum(row.iter().zip(&scaled_coefficients).map(|(x, c)| *x * *c));
        let e = Dd::new(ldexp(y[i], response_shift)) - fit;
        sse = sse + (e * root_weights[i]).square();
        fitted.push(ldexp(fit.to_f64(), -response_shift));
        residuals.push(ldexp(e.to_f64(), -response_shift));
        let h = (0..rank).fold(Dd::ZERO, |h, k| h + crate::double_double::sum((0..=k).map(|m| row[m] * r_inverse[m][k])).square());
        let h = h * root_weights[i].square();
        leverage.push(h.to_f64());
        unleveraged.push((Dd::new(1.0) - h).to_f64());
    }
    let sse = ldexp(sse.to_f64(), -2 * response_shift - 2 * weight_shift);

    LeastSquares {
        coefficients,
        aliased,
        rank,
        sse,
        sst,
        sequential,
        fitted,
        residuals,
        leverage,
        unleveraged,
        kept,
        column_shift,
        response_shift,
        weight_shift,
        scaled_coefficients,
        r_inverse,
    }
}

impl LeastSquares {
    /// (XᵀWX)⁻¹ over all the columns, NaN in an aliased column's row and column: the
    /// coefficients' covariance is this times the error mean square.
    pub fn inverse(&self) -> Vec<Vec<f64>> {
        let p = self.aliased.len();
        let mut out = vec![vec![f64::NAN; p]; p];
        let rank = self.kept.len();
        for (a, &i) in self.kept.iter().enumerate() {
            for (b, &j) in self.kept.iter().enumerate() {
                let s = crate::double_double::sum((a.max(b)..rank).map(|k| self.r_inverse[a][k] * self.r_inverse[b][k]));
                out[i][j] = ldexp(s.to_f64(), self.column_shift[i] + self.column_shift[j] + 2 * self.weight_shift);
            }
        }
        out
    }

    /// b'V⁻¹b over these columns (each one kept; V their block of (XᵀWX)⁻¹): what the error sum of
    /// squares would grow by without them, a group's adjusted sum of squares. Worked in
    /// double-double from R⁻¹ and the coefficients, so columns nearly aliased with others, whose
    /// block of the inverse rounded to doubles would cost digits, keep theirs; NaN when a column is
    /// aliased or the block is singular.
    pub fn adjusted_ss(&self, own: &[usize]) -> f64 {
        let Some(places) = own.iter().map(|j| self.kept.iter().position(|k| k == j)).collect::<Option<Vec<usize>>>() else {
            return f64::NAN;
        };
        let rank = self.kept.len();
        let k = places.len();
        // [S | b] in scaled units, S the block of (XₛᵀWₛXₛ)⁻¹ = R⁻¹R⁻ᵀ.
        let mut m: Vec<Vec<Dd>> = places
            .iter()
            .map(|&a| {
                places
                    .iter()
                    .map(|&b| crate::double_double::sum((a.max(b)..rank).map(|c| self.r_inverse[a][c] * self.r_inverse[b][c])))
                    .chain([self.scaled_coefficients[a]])
                    .collect()
            })
            .collect();
        for col in 0..k {
            let pivot = (col..k).max_by(|&i, &j| m[i][col].hi.abs().total_cmp(&m[j][col].hi.abs())).unwrap_or(col);
            m.swap(col, pivot);
            if m[col][col].hi == 0.0 {
                return f64::NAN;
            }
            let (above, below) = m.split_at_mut(col + 1);
            let pivot_row = &above[col];
            for row in below {
                let factor = row[col] / pivot_row[col];
                for (value, &top) in row.iter_mut().zip(pivot_row).skip(col) {
                    *value = *value - factor * top;
                }
            }
        }
        let mut solution = vec![Dd::ZERO; k];
        for i in (0..k).rev() {
            let s = crate::double_double::sum((i + 1..k).map(|j| m[i][j] * solution[j]));
            solution[i] = (m[i][k] - s) / m[i][i];
        }
        let form = crate::double_double::sum(places.iter().zip(&solution).map(|(&a, &c)| self.scaled_coefficients[a] * c));
        ldexp(form.to_f64(), -2 * self.response_shift - 2 * self.weight_shift)
    }

    /// y less the fit at a row of the design matrix, in double-double: a split-plot design's whole
    /// plots take the mean of their residuals, which may cancel (`split_plot.rs`).
    pub fn residual(&self, row: &[Dd], y: f64) -> Dd {
        let scaled = self.kept.iter().zip(&self.scaled_coefficients).map(|(&j, c)| row[j].scale(self.column_shift[j]) * *c);
        (Dd::new(ldexp(y, self.response_shift)) - crate::double_double::sum(scaled)).scale(-self.response_shift)
    }

    /// The fit at a row of the design matrix (every column's value, aliased ones too) and
    /// xᵀ(XᵀWX)⁻¹x, which times the error mean square is the fit's variance.
    pub fn predict(&self, row: &[Dd]) -> (f64, f64) {
        let scaled: Vec<Dd> = self.kept.iter().map(|&j| row[j].scale(self.column_shift[j])).collect();
        let fit = crate::double_double::sum(scaled.iter().zip(&self.scaled_coefficients).map(|(x, c)| *x * *c));
        let mut h = Dd::ZERO;
        for k in 0..self.kept.len() {
            let z = crate::double_double::sum((0..=k).map(|m| scaled[m] * self.r_inverse[m][k]));
            h = h + z.square();
        }
        (ldexp(fit.to_f64(), -self.response_shift), ldexp(h.to_f64(), 2 * self.weight_shift))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column(values: &[f64]) -> Vec<Dd> {
        values.iter().map(|&v| Dd::new(v)).collect()
    }

    #[test]
    fn fits_a_line_exactly() {
        let x = [1.0, 2.0, 3.0, 4.0];
        let y = [3.0, 5.0, 7.0, 9.0];
        let fit = least_squares(&[column(&[1.0; 4]), column(&x)], &y, None);
        assert_eq!(fit.rank, 2);
        assert!((fit.coefficients[0] - 1.0).abs() < 1e-15 && (fit.coefficients[1] - 2.0).abs() < 1e-15);
        assert_eq!(fit.sse, 0.0);
        assert!((fit.sst - 20.0).abs() < 1e-13);
        // Leverages of 1, 2, 3, 4: 1/4 + (x − 2.5)²/5.
        for (h, x) in fit.leverage.iter().zip(x) {
            assert!((h - (0.25 + (x - 2.5) * (x - 2.5) / 5.0)).abs() < 1e-15);
        }
    }

    #[test]
    fn leaves_out_an_aliased_column() {
        let x = [1.0, 2.0, 4.0, 7.0];
        let doubled: Vec<f64> = x.iter().map(|v| 2.0 * v + 1.0).collect();
        let fit = least_squares(&[column(&[1.0; 4]), column(&x), column(&doubled)], &[1.0, 3.0, 2.0, 5.0], None);
        assert_eq!(fit.aliased, vec![false, false, true]);
        assert!(fit.coefficients[2].is_nan());
        assert_eq!(fit.sequential[2], 0.0);
    }

    #[test]
    fn keeps_far_magnitudes() {
        let x = [1.0, 2.0, 4.0, 7.0, 8.0];
        let y = [1.0, 3.0, 2.0, 5.0, 4.5];
        let base = least_squares(&[column(&[1.0; 5]), column(&x)], &y, None);
        for k in [-500, 500] {
            let xs: Vec<f64> = x.iter().map(|v| ldexp(*v, k)).collect();
            let ys: Vec<f64> = y.iter().map(|v| ldexp(*v, k)).collect();
            let fit = least_squares(&[column(&[1.0; 5]), column(&xs)], &ys, None);
            assert_eq!(fit.coefficients[0], ldexp(base.coefficients[0], k));
            assert_eq!(fit.coefficients[1], base.coefficients[1]);
            assert_eq!(fit.sse, ldexp(base.sse, 2 * k));
            assert_eq!(fit.leverage, base.leverage);
        }
    }
}
