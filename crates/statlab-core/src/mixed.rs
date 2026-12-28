//! Linear mixed models with variance components (P11): y = Xβ + ΣZᵣuᵣ + ε with independent
//! uᵣ ~ N(0, σᵣ²I) and ε ~ N(0, σ²I), each Zᵣ marking the level of a random term each row has, by
//! restricted or ordinary maximum likelihood, for data of any balance.
//!
//! Everything is worked on cross products no larger than the number of random levels q, so the cost
//! grows with q³, not with the number of rows cubed:
//!
//! - X = QR by Gram and Schmidt twice in double-double, a column with nothing left after the ones
//!   before it left out; G = Zᵀ(I − QQᵀ)Z, B = QᵀZ, e₀ = (I − QQᵀ)y, c = Zᵀe₀ and s₀ = e₀ᵀe₀.
//! - With θᵣ = σᵣ²/σ², D = diag(θ) and M = I + D^½GD^½ (Cholesky), the projection
//!   P = H⁻¹ − H⁻¹X(XᵀH⁻¹X)⁻¹XᵀH⁻¹ of H = I + ZDZᵀ enters only through T = ZᵀPZ = G(I + DG)⁻¹,
//!   u = ZᵀPy = (I + GD)⁻¹c and yᵀPy = s₀ − cᵀD^½M⁻¹D^½c, and ln|H| + ln|XᵀH⁻¹X| = ln|M| + ln|XᵀX|.
//! - −2 ln L, profiled over σ² (σ̂² = yᵀPy/ν, ν = n − p, or n for maximum likelihood), is
//!   ν ln(yᵀPy) + ln|M| (maximum likelihood takes ln|I + D^½ZᵀZD^½|), with derivatives in θ from ‖uᵣ‖²,
//!   tr Tᵣᵣ, uᵣᵀTᵣₛuₛ and ‖Tᵣₛ‖². It is minimized over θ ≥ 0 from several starts by Newton's method in ln θ
//!   with step halving; a component whose likelihood falls as it leaves 0 is 0. The optimum is
//!   accepted only when the gradient is 0 to rounding and the Hessian positive definite.
//! - The powers Zᵀ P² Z = T − TDT and Zᵀ P³ Z come from PHP = P, so the error's part of the information
//!   and of Kenward and Roger's matrices needs no n × n matrix.
//!
//! In double-double up to `MOST_DOUBLE_DOUBLE` random levels (doubles search first when there are
//! many), and beyond too when a random term's variance is so far above the error's that doubles
//! would lose their digits (θᵣ times a level's rows past 10⁵); in doubles otherwise, where the
//! random levels' predictions and yᵀPy still come from double-double corrections.

use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::double_double::{Dd, sum};

/// The most random levels worked in double-double.
pub const MOST_DOUBLE_DOUBLE: usize = 220;

/// The most random levels, over every random term.
pub const MOST_LEVELS: usize = 600;

/// A column is aliased when what is left of it after the ones before it is at most this share of
/// its spread about its mean.
const ALIAS: f64 = 1e-9;

/// A real number of either precision.
pub trait Real:
    Copy + PartialEq + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + Neg<Output = Self>
{
    const ZERO: Self;
    const ONE: Self;
    fn of(v: f64) -> Self;
    fn from_dd(v: Dd) -> Self;
    fn dd(self) -> Dd;
    fn value(self) -> f64;
    fn root(self) -> Self;
}

impl Real for f64 {
    const ZERO: f64 = 0.0;
    const ONE: f64 = 1.0;
    fn of(v: f64) -> f64 {
        v
    }
    fn from_dd(v: Dd) -> f64 {
        v.to_f64()
    }
    fn dd(self) -> Dd {
        Dd::new(self)
    }
    fn value(self) -> f64 {
        self
    }
    fn root(self) -> f64 {
        self.sqrt()
    }
}

impl Real for Dd {
    const ZERO: Dd = Dd::ZERO;
    const ONE: Dd = Dd::ONE;
    fn of(v: f64) -> Dd {
        Dd::new(v)
    }
    fn from_dd(v: Dd) -> Dd {
        v
    }
    fn dd(self) -> Dd {
        self
    }
    fn value(self) -> f64 {
        self.to_f64()
    }
    fn root(self) -> Dd {
        self.sqrt()
    }
}

/// A matrix by rows.
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix<T> {
    pub rows: usize,
    pub cols: usize,
    data: Vec<T>,
}

impl<T: Real> Matrix<T> {
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Matrix { rows, cols, data: vec![T::ZERO; rows * cols] }
    }

    pub fn from_fn(rows: usize, cols: usize, f: impl Fn(usize, usize) -> T) -> Self {
        let mut data = Vec::with_capacity(rows * cols);
        for i in 0..rows {
            for j in 0..cols {
                data.push(f(i, j));
            }
        }
        Matrix { rows, cols, data }
    }

    #[inline]
    pub fn at(&self, i: usize, j: usize) -> T {
        self.data[i * self.cols + j]
    }

    #[inline]
    pub fn set(&mut self, i: usize, j: usize, v: T) {
        self.data[i * self.cols + j] = v;
    }

    #[inline]
    pub fn row(&self, i: usize) -> &[T] {
        &self.data[i * self.cols..(i + 1) * self.cols]
    }

    fn to<U: Real>(&self) -> Matrix<U> {
        Matrix { rows: self.rows, cols: self.cols, data: self.data.iter().map(|v| U::from_dd(v.dd())).collect() }
    }

    /// self·other.
    pub fn times(&self, other: &Matrix<T>) -> Matrix<T> {
        let mut out = Matrix::zeros(self.rows, other.cols);
        for i in 0..self.rows {
            for k in 0..self.cols {
                let v = self.at(i, k);
                if v == T::ZERO {
                    continue;
                }
                let line = &mut out.data[i * other.cols..(i + 1) * other.cols];
                for (o, &w) in line.iter_mut().zip(other.row(k)) {
                    *o = *o + v * w;
                }
            }
        }
        out
    }

    pub fn transpose(&self) -> Matrix<T> {
        Matrix::from_fn(self.cols, self.rows, |i, j| self.at(j, i))
    }

    /// self·x.
    pub fn apply(&self, x: &[T]) -> Vec<T> {
        (0..self.rows).map(|i| dot(self.row(i), x)).collect()
    }
}

#[inline]
fn dot<T: Real>(a: &[T], b: &[T]) -> T {
    let mut s = T::ZERO;
    for (&x, &y) in a.iter().zip(b) {
        s = s + x * y;
    }
    s
}

/// The Cholesky factor (lower) of a symmetric positive definite matrix, or none.
fn cholesky<T: Real>(a: &Matrix<T>) -> Option<Matrix<T>> {
    let k = a.rows;
    let mut low = Matrix::zeros(k, k);
    for i in 0..k {
        for j in 0..=i {
            let rest = a.at(i, j) - dot(&low.row(i)[..j], &low.row(j)[..j]);
            if i == j {
                if !(rest.value() > 0.0 && rest.value().is_finite()) {
                    return None;
                }
                low.set(i, i, rest.root());
            } else {
                low.set(i, j, rest / low.at(j, j));
            }
        }
    }
    Some(low)
}

/// L⁻¹ of a lower triangular L.
fn inverse_lower<T: Real>(low: &Matrix<T>) -> Matrix<T> {
    let k = low.rows;
    // By rows: row i of L⁻¹ is −(Σ_{m<i} L[i][m]·row m)/L[i][i], then 1/L[i][i].
    let mut inv: Matrix<T> = Matrix::zeros(k, k);
    for i in 0..k {
        let mut line = vec![T::ZERO; i + 1];
        for m in 0..i {
            let factor = low.at(i, m);
            if factor == T::ZERO {
                continue;
            }
            for (v, &w) in line.iter_mut().zip(&inv.row(m)[..=m]) {
                *v = *v - factor * w;
            }
        }
        let lead = T::ONE / low.at(i, i);
        for (j, v) in line.iter().enumerate().take(i) {
            inv.set(i, j, *v * lead);
        }
        inv.set(i, i, lead);
    }
    inv
}

/// A⁻¹ from its Cholesky factor.
fn inverse_from<T: Real>(low: &Matrix<T>) -> Matrix<T> {
    let k = low.rows;
    let inv = inverse_lower(low);
    let mut out: Matrix<T> = Matrix::zeros(k, k);
    for m in 0..k {
        for i in 0..=m {
            let factor = inv.at(m, i);
            if factor == T::ZERO {
                continue;
            }
            for j in 0..=i {
                let v = out.at(i, j) + factor * inv.at(m, j);
                out.set(i, j, v);
            }
        }
    }
    for i in 0..k {
        for j in 0..i {
            let v = out.at(i, j);
            out.set(j, i, v);
        }
    }
    out
}

/// The inverse of a small symmetric positive definite matrix, scaled to a unit diagonal first.
pub fn inverse<T: Real>(a: &Matrix<T>) -> Option<Matrix<T>> {
    let k = a.rows;
    let scale: Vec<T> = (0..k).map(|i| a.at(i, i)).collect();
    if scale.iter().any(|s| !(s.value() > 0.0 && s.value().is_finite())) {
        return None;
    }
    let scale: Vec<T> = scale.into_iter().map(|s| T::ONE / s.root()).collect();
    let unit = Matrix::from_fn(k, k, |i, j| scale[i] * a.at(i, j) * scale[j]);
    let inv = inverse_from(&cholesky(&unit)?);
    Some(Matrix::from_fn(k, k, |i, j| scale[i] * inv.at(i, j) * scale[j]))
}

/// The eigenvalues of a symmetric matrix and their vectors (by columns), by Jacobi's rotations.
fn eigen<T: Real>(a: &Matrix<T>) -> (Vec<T>, Matrix<T>) {
    let k = a.rows;
    let mut m = a.clone();
    let mut v = Matrix::from_fn(k, k, |i, j| if i == j { T::ONE } else { T::ZERO });
    let size: f64 = (0..k).map(|i| m.at(i, i).value().abs()).fold(0.0, f64::max);
    for _ in 0..60 {
        let off = (0..k).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| m.at(i, j).value().abs()).fold(0.0, f64::max);
        if off <= 1e-30 * size {
            break;
        }
        for p in 0..k {
            for q in p + 1..k {
                let apq = m.at(p, q);
                if apq.value().abs() <= 1e-32 * size {
                    continue;
                }
                let tau = (m.at(q, q) - m.at(p, p)) / (apq + apq);
                let root = (T::ONE + tau * tau).root();
                let t = if tau.value() >= 0.0 { T::ONE / (tau + root) } else { -(T::ONE / (root - tau)) };
                let c = T::ONE / (T::ONE + t * t).root();
                let s = t * c;
                for i in 0..k {
                    let (x, y) = (m.at(i, p), m.at(i, q));
                    m.set(i, p, c * x - s * y);
                    m.set(i, q, s * x + c * y);
                }
                for i in 0..k {
                    let (x, y) = (m.at(p, i), m.at(q, i));
                    m.set(p, i, c * x - s * y);
                    m.set(q, i, s * x + c * y);
                }
                for i in 0..k {
                    let (x, y) = (v.at(i, p), v.at(i, q));
                    v.set(i, p, c * x - s * y);
                    v.set(i, q, s * x + c * y);
                }
            }
        }
    }
    ((0..k).map(|i| m.at(i, i)).collect(), v)
}

/// Why a model has no fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The fixed part leaves no row to estimate the variances from.
    NoRows,
    /// The random term (by its place) lies within the fixed part.
    WithinFixed(usize),
    /// The random term's levels can't be told from the error (one row each, or as good as).
    LikeError(usize),
    /// The random term's component can't be told from those of the terms before it.
    LikeOthers(usize),
    /// The model fits every row exactly, so there is no error to estimate.
    NoError,
    /// The search found no optimum it could check.
    NotFound,
}

/// The data of a mixed model reduced to its cross products.
pub struct Cross {
    pub n: usize,
    /// The columns of X kept, by their places.
    pub keep: Vec<usize>,
    /// Q's columns.
    q: Vec<Vec<Dd>>,
    /// R's columns over the columns kept (upper triangular).
    r: Vec<Vec<Dd>>,
    /// Where each random term's levels start among all of them, and the total at the end.
    pub starts: Vec<usize>,
    /// Each random term's level of each row.
    levels: Vec<Vec<usize>>,
    /// ZᵀZ.
    counts: Matrix<f64>,
    /// QᵀZ, p × q.
    b: Matrix<Dd>,
    /// Zᵀ(I − QQᵀ)Z.
    g: Matrix<Dd>,
    /// Zᵀe₀ and e₀ᵀe₀.
    c: Vec<Dd>,
    s0: Dd,
    e0: Vec<Dd>,
    /// Qᵀy.
    gamma0: Vec<Dd>,
    /// Σ(y − ȳ)².
    pub sst: f64,
}

impl Cross {
    /// The cross products of the columns of X, the response, and each random term's level (from 0,
    /// each seen) of each row.
    pub fn new(x: &[Vec<Dd>], y: &[Dd], levels: Vec<Vec<usize>>) -> Cross {
        let n = y.len();
        let nf = Dd::new(n as f64);
        let product = |a: &[Dd], b: &[Dd]| sum(a.iter().zip(b).map(|(&u, &v)| u * v));
        let (mut keep, mut q, mut r) = (Vec::new(), Vec::<Vec<Dd>>::new(), Vec::<Vec<Dd>>::new());
        for (j, column) in x.iter().enumerate() {
            let size = if j == 0 {
                product(column, column)
            } else {
                let mean = sum(column.iter().copied()) / nf;
                sum(column.iter().map(|&v| (v - mean).square()))
            };
            if size.to_f64() <= 0.0 || q.len() >= n {
                continue;
            }
            let (left, into) = project(column, &q);
            let rest = product(&left, &left);
            if rest.to_f64() <= ALIAS * ALIAS * size.to_f64() {
                continue;
            }
            let length = rest.sqrt();
            let mut into = into;
            into.push(length);
            q.push(left.into_iter().map(|v| v / length).collect());
            r.push(into);
            keep.push(j);
        }
        let (e0, gamma0) = project(y, &q);
        let s0 = product(&e0, &e0);
        let mean = sum(y.iter().copied()) / nf;
        let sst = sum(y.iter().map(|&v| (v - mean).square())).to_f64();
        let mut starts = vec![0];
        for term in &levels {
            let last = starts.last().copied().unwrap_or(0);
            starts.push(last + term.iter().max().map_or(0, |m| m + 1));
        }
        let total = starts.last().copied().unwrap_or(0);
        let p = q.len();
        let mut counts = Matrix::zeros(total, total);
        let mut b: Matrix<Dd> = Matrix::zeros(p, total);
        let mut c = vec![Dd::ZERO; total];
        for i in 0..n {
            for (term, &start) in levels.iter().zip(&starts) {
                let j = start + term[i];
                c[j] = c[j] + e0[i];
                for (a, column) in q.iter().enumerate() {
                    let v = b.at(a, j) + column[i];
                    b.set(a, j, v);
                }
                for (other, &from) in levels.iter().zip(&starts) {
                    let k = from + other[i];
                    counts.set(j, k, counts.at(j, k) + 1.0);
                }
            }
        }
        let mut g: Matrix<Dd> = Matrix::zeros(total, total);
        for i in 0..total {
            for j in 0..=i {
                let v = Dd::new(counts.at(i, j)) - sum((0..p).map(|a| b.at(a, i) * b.at(a, j)));
                g.set(i, j, v);
                g.set(j, i, v);
            }
        }
        Cross { n, keep, q, r, starts, levels, counts, b, g, c, s0, e0, gamma0, sst }
    }

    /// The columns of X kept.
    pub fn p(&self) -> usize {
        self.q.len()
    }

    fn terms(&self) -> usize {
        self.levels.len()
    }

    /// Whether the variances can be told apart, and there is an error to estimate: more of it than
    /// `floor`, the sum of squares that rounding the response to doubles may leave.
    pub fn check(&self, floor: f64) -> Result<(), Refusal> {
        let nu = self.n - self.p();
        if nu == 0 {
            return Err(Refusal::NoRows);
        }
        let terms = self.terms();
        // The inner products tr(AᵣAₛ) of A₀ = I and Aᵣ = KᵀZᵣZᵣᵀK, K the space the fixed part leaves.
        let block = |r: usize| self.starts[r]..self.starts[r + 1];
        let mut gram: Matrix<f64> = Matrix::zeros(terms + 1, terms + 1);
        gram.set(0, 0, nu as f64);
        for r in 0..terms {
            let trace = sum(block(r).map(|j| self.g.at(j, j))).to_f64();
            if trace <= 1e-12 * self.n as f64 {
                return Err(Refusal::WithinFixed(r));
            }
            gram.set(0, r + 1, trace);
            gram.set(r + 1, 0, trace);
            for s in 0..=r {
                let v: f64 = block(r).map(|i| block(s).map(|j| self.g.at(i, j).to_f64().powi(2)).sum::<f64>()).sum();
                gram.set(r + 1, s + 1, v);
                gram.set(s + 1, r + 1, v);
            }
        }
        // Each term's part after the error's and the terms' before it.
        let k = terms + 1;
        let mut low = Matrix::<f64>::zeros(k, k);
        for i in 0..k {
            let size = gram.at(i, i).sqrt();
            for j in 0..i {
                let rest = gram.at(i, j) / (size * gram.at(j, j).sqrt()) - dot(&low.row(i)[..j], &low.row(j)[..j]);
                low.set(i, j, rest / low.at(j, j));
            }
            let rest = 1.0 - dot(&low.row(i)[..i], &low.row(i)[..i]);
            if rest <= 1e-10 {
                let alone = gram.at(i, 0).powi(2) / (gram.at(i, i) * gram.at(0, 0));
                return Err(if 1.0 - alone <= 1e-10 { Refusal::LikeError(i - 1) } else { Refusal::LikeOthers(i - 1) });
            }
            low.set(i, i, rest.sqrt());
        }
        // What is left of the response, and of the rows, after the fixed part and every random level.
        let (rank, left) = self.saturated();
        if rank >= nu || left <= floor || self.s0.to_f64() <= floor {
            return Err(Refusal::NoError);
        }
        Ok(())
    }

    /// The rank of G and the error left when every random level is fitted as if it were fixed, by
    /// elimination with diagonal pivots.
    fn saturated(&self) -> (usize, f64) {
        let k = self.g.rows;
        let mut left: Vec<usize> = (0..k).collect();
        let size: Vec<f64> = (0..k).map(|j| self.g.at(j, j).to_f64()).collect();
        let most = size.iter().copied().fold(0.0, f64::max);
        let (mut chosen, mut rows): (Vec<usize>, Vec<Vec<Dd>>) = (Vec::new(), Vec::new());
        let mut diagonal: Vec<Dd> = (0..k).map(|j| self.g.at(j, j)).collect();
        let mut c = self.c.clone();
        let mut error = self.s0;
        while let Some(place) = (0..left.len())
            .max_by(|&a, &b| diagonal[left[a]].hi.total_cmp(&diagonal[left[b]].hi))
            .filter(|&a| diagonal[left[a]].hi > 1e-12 * most)
        {
            let j = left.swap_remove(place);
            let root = diagonal[j].sqrt();
            // This pivot's column of the factor at the levels left.
            let mut column = vec![Dd::ZERO; k];
            for &i in &left {
                let done = sum(rows.iter().map(|row: &Vec<Dd>| row[i] * row[j]));
                column[i] = (self.g.at(i, j) - done) / root;
                diagonal[i] = diagonal[i] - column[i].square();
            }
            let w = c[j] / root;
            for &i in &left {
                c[i] = c[i] - column[i] * w;
            }
            error = error - w.square();
            column[j] = root;
            chosen.push(j);
            rows.push(column);
        }
        (chosen.len(), error.to_f64())
    }

    /// The model fitted.
    pub fn fit(&self, reml: bool) -> Result<Fit, Refusal> {
        let total = self.g.rows;
        let rough = if total <= 60 { search::<Dd>(self, reml)? } else { search::<f64>(self, reml)? };
        // M's inverse loses about this share of a double's digits.
        let spread = (0..self.terms())
            .map(|r| (self.starts[r]..self.starts[r + 1]).map(|j| rough[r] * self.counts.at(j, j)).fold(1.0, f64::max))
            .fold(1.0, f64::max);
        if total <= MOST_DOUBLE_DOUBLE || spread > 1e5 {
            Fit::new::<Dd>(self, reml, &finish::<Dd>(self, reml, rough)?)
        } else {
            Fit::new::<f64>(self, reml, &finish::<f64>(self, reml, rough)?)
        }
    }
}

/// A column less its projection on the orthonormal columns, twice, and the projections.
fn project(column: &[Dd], q: &[Vec<Dd>]) -> (Vec<Dd>, Vec<Dd>) {
    let mut left = column.to_vec();
    let mut into = vec![Dd::ZERO; q.len()];
    for _ in 0..2 {
        for (basis, total) in q.iter().zip(&mut into) {
            let r = sum(left.iter().zip(basis).map(|(&a, &b)| a * b));
            *total = *total + r;
            for (v, &b) in left.iter_mut().zip(basis) {
                *v = *v - r * b;
            }
        }
    }
    (left, into)
}

/// The cross products in the precision of the work.
struct Work<'a, T> {
    cross: &'a Cross,
    nu: f64,
    /// n − p.
    contrasts: f64,
    reml: bool,
    starts: Vec<usize>,
    g: Matrix<T>,
    counts: Matrix<T>,
}

/// The likelihood at θ and what its derivatives take: yᵀPy, the factor of M over the active levels
/// and the levels' predictions.
struct Point<T> {
    /// ν ln(yᵀPy) + ln|M| (or ln|I + D^½ZᵀZD^½|).
    value: f64,
    quad: T,
    /// The columns of the levels with θ > 0, and each one's √θ.
    active: Vec<usize>,
    roots: Vec<T>,
    /// Those levels' predictions, b = DZᵀPy.
    effects: Vec<Dd>,
    /// The Cholesky factors of M and of maximum likelihood's I + D^½ZᵀZD^½.
    low: Matrix<T>,
    low_ml: Option<Matrix<T>>,
}

impl<'a, T: Real> Work<'a, T> {
    fn new(cross: &'a Cross, reml: bool) -> Self {
        let contrasts = (cross.n - cross.p()) as f64;
        Work {
            cross,
            nu: if reml { contrasts } else { cross.n as f64 },
            contrasts,
            reml,
            starts: cross.starts.clone(),
            g: cross.g.to(),
            counts: Matrix::from_fn(cross.counts.rows, cross.counts.cols, |i, j| T::of(cross.counts.at(i, j))),
        }
    }

    fn terms(&self) -> usize {
        self.starts.len() - 1
    }

    fn block(&self, r: usize) -> std::ops::Range<usize> {
        self.starts[r]..self.starts[r + 1]
    }

    /// The factor of I + D^½AD^½ over the active levels, and its determinant's logarithm.
    fn factor(&self, a: &Matrix<T>, active: &[usize], roots: &[T]) -> Option<(Matrix<T>, f64)> {
        let k = active.len();
        let mut m = Matrix::zeros(k, k);
        for i in 0..k {
            for j in 0..=i {
                let v = roots[i] * a.at(active[i], active[j]) * roots[j];
                m.set(i, j, if i == j { T::ONE + v } else { v });
            }
        }
        let low = cholesky(&m)?;
        let log = (0..k).map(|i| low.at(i, i).value().ln()).sum::<f64>() * 2.0;
        Some((low, log))
    }

    fn at(&self, theta: &[f64]) -> Option<Point<T>> {
        let mut active = Vec::new();
        let mut roots = Vec::new();
        for (r, &t) in theta.iter().enumerate() {
            if t > 0.0 {
                let root = T::of(t).root();
                for j in self.block(r) {
                    active.push(j);
                    roots.push(root);
                }
            }
        }
        let (low, log) = self.factor(&self.g, &active, &roots)?;
        let (effects, quad) = self.effects(&active, &roots, &low);
        let quad = T::from_dd(quad);
        if !(quad.value() > 0.0 && quad.value().is_finite()) {
            return None;
        }
        let (low_ml, log) = if self.reml {
            (None, log)
        } else {
            let (low, log) = self.factor(&self.counts, &active, &roots)?;
            (Some(low), log)
        };
        let value = self.nu * quad.value().ln() + log;
        value.is_finite().then_some(Point { value, quad, active, roots, effects, low, low_ml })
    }

    /// The random levels' predictions b = D^½M⁻¹D^½c and yᵀPy, the least of
    /// ‖e₀ − (I − QQᵀ)Zb‖² + bᵀD⁻¹b = s₀ − cᵀb − bᵀr with r = c − Gb − D⁻¹b. When the error is small
    /// beside the random terms both cancel, so the factor only gives the corrections to b, and each r
    /// is worked in double-double.
    fn effects(&self, active: &[usize], roots: &[T], low: &Matrix<T>) -> (Vec<Dd>, Dd) {
        let k = active.len();
        let cross = self.cross;
        let ratio: Vec<Dd> = roots.iter().map(|&v| v.dd().square()).collect();
        let mut b = vec![Dd::ZERO; k];
        let mut left: Vec<Dd> = active.iter().map(|&j| cross.c[j]).collect();
        for _ in 0..4 {
            // b + D^½(LLᵀ)⁻¹D^½r.
            let mut w: Vec<T> = Vec::with_capacity(k);
            for i in 0..k {
                let v = (roots[i] * T::from_dd(left[i]) - dot(&low.row(i)[..i], &w)) / low.at(i, i);
                w.push(v);
            }
            for i in (0..k).rev() {
                let v = w[i] / low.at(i, i);
                w[i] = v;
                for (x, &l) in w[..i].iter_mut().zip(low.row(i)) {
                    *x = *x - v * l;
                }
            }
            let (mut moved, mut most) = (0.0f64, 0.0f64);
            for ((b, &w), &root) in b.iter_mut().zip(&w).zip(roots) {
                let step = (root * w).dd();
                *b = *b + step;
                moved = moved.max(step.to_f64().abs());
                most = most.max(b.to_f64().abs());
            }
            left = (0..k)
                .map(|i| {
                    let row = cross.g.row(active[i]);
                    cross.c[active[i]] - sum(active.iter().zip(&b).map(|(&j, &v)| row[j] * v)) - b[i] / ratio[i]
                })
                .collect();
            if moved <= 1e-20 * most {
                break;
            }
        }
        let quad = cross.s0 - sum(active.iter().zip(&b).map(|(&j, &v)| cross.c[j] * v)) - dot(&b, &left);
        (b, quad)
    }

    /// T = ZᵀPZ over the active levels, from M⁻¹: D^(−½)(I − M⁻¹)D^(−½).
    fn middle(&self, point: &Point<T>, inv: &Matrix<T>) -> Matrix<T> {
        let k = point.active.len();
        Matrix::from_fn(k, k, |i, j| {
            let one = if i == j { T::ONE } else { T::ZERO };
            (one - inv.at(i, j)) / (point.roots[i] * point.roots[j])
        })
    }

    /// (I − ZᵀPZ·D)A = D^(−½)M⁻¹D^½A, which takes ZᵀPZ to ZᵀP²Z and that to ZᵀP³Z with no difference
    /// of nearly equal numbers.
    fn once(&self, point: &Point<T>, inv: &Matrix<T>, a: &Matrix<T>) -> Matrix<T> {
        let k = point.active.len();
        Matrix::from_fn(k, k, |i, j| inv.at(i, j) * point.roots[j] / point.roots[i]).times(a)
    }

    /// u = ZᵀPy over the active levels: D⁻¹b.
    fn scores(&self, point: &Point<T>) -> Vec<T> {
        point.effects.iter().zip(&point.roots).map(|(&b, &r)| T::from_dd(b / r.dd().square())).collect()
    }

    /// The gradient and Hessian of the value in θ over the active terms (`on`, by their places),
    /// with the Hessian's expected value, which is positive definite.
    fn derivatives(&self, point: &Point<T>, theta: &[f64]) -> Derivatives<T> {
        let on: Vec<usize> = (0..self.terms()).filter(|&r| theta[r] > 0.0).collect();
        let inv = inverse_from(&point.low);
        let t = self.middle(point, &inv);
        let u = self.scores(point);
        let w = point.low_ml.as_ref().map(|low| self.middle(point, &inverse_from(low)));
        let for_trace = w.as_ref().unwrap_or(&t);
        let blocks = ranges(&on, &self.starts);
        let k = on.len();
        let nu = T::of(self.nu);
        let sizes: Vec<T> = blocks.iter().map(|b| dot(&u[b.clone()], &u[b.clone()])).collect();
        let traces: Vec<T> = blocks.iter().map(|b| b.clone().fold(T::ZERO, |s, j| s + for_trace.at(j, j))).collect();
        let gradient = (0..k).map(|r| traces[r] - nu * sizes[r] / point.quad).collect();
        let mut hessian = Matrix::zeros(k, k);
        let mut expected = Matrix::zeros(k, k);
        for r in 0..k {
            for s in 0..=r {
                let mut cross = T::ZERO;
                let mut square = T::ZERO;
                for i in blocks[r].clone() {
                    let row = &t.row(i)[blocks[s].clone()];
                    cross = cross + u[i] * dot(row, &u[blocks[s].clone()]);
                    let row = &for_trace.row(i)[blocks[s].clone()];
                    square = square + dot(row, row);
                }
                let h = nu * (cross + cross) / point.quad - nu * sizes[r] * sizes[s] / (point.quad * point.quad) - square;
                let e = square - traces[r] * traces[s] / nu;
                for (i, j) in [(r, s), (s, r)] {
                    hessian.set(i, j, h);
                    expected.set(i, j, e);
                }
            }
        }
        Derivatives { on, gradient, hessian, expected }
    }

    /// The value's derivative as a term now at 0 leaves it, over its largest part: tr Tᵣᵣ − ν‖uᵣ‖²/yᵀPy.
    fn slope_at_zero(&self, point: &Point<T>, r: usize) -> f64 {
        // With E = L⁻¹D^½, over the active levels: T = G − (EG)ᵀ(EG); and u = c − Gb.
        let k = point.active.len();
        let half = |source: &dyn Fn(usize) -> T, low: &Matrix<T>| {
            let mut w: Vec<T> = Vec::with_capacity(k);
            for i in 0..k {
                let v = (point.roots[i] * source(point.active[i]) - dot(&low.row(i)[..i], &w)) / low.at(i, i);
                w.push(v);
            }
            w
        };
        let (mut trace, mut size, mut whole) = (T::ZERO, T::ZERO, T::ZERO);
        for j in self.block(r) {
            let g = half(&|i| self.g.at(i, j), &point.low);
            let row = self.cross.g.row(j);
            let u = T::from_dd(self.cross.c[j] - sum(point.active.iter().zip(&point.effects).map(|(&i, &b)| row[i] * b)));
            size = size + u * u;
            let (a, w) = match &point.low_ml {
                None => (self.g.at(j, j), g),
                Some(low) => (self.counts.at(j, j), half(&|i| self.counts.at(i, j), low)),
            };
            whole = whole + a;
            trace = trace + a - dot(&w, &w);
        }
        ((trace - T::of(self.nu) * size / point.quad) / whole).value()
    }
}

/// The derivatives of the value in θ over the terms not at 0.
struct Derivatives<T> {
    on: Vec<usize>,
    gradient: Vec<T>,
    hessian: Matrix<T>,
    expected: Matrix<T>,
}

/// Where the levels of these terms lie among the active ones.
fn ranges(on: &[usize], starts: &[usize]) -> Vec<std::ops::Range<usize>> {
    let mut from = 0;
    on.iter()
        .map(|&r| {
            let to = from + starts[r + 1] - starts[r];
            let range = from..to;
            from = to;
            range
        })
        .collect()
}

/// Solves a·x = b for a small symmetric positive definite a, or none.
fn solve<T: Real>(a: &Matrix<T>, b: &[T]) -> Option<Vec<T>> {
    let low = cholesky(a)?;
    let k = b.len();
    let mut w: Vec<T> = Vec::with_capacity(k);
    for (i, &right) in b.iter().enumerate() {
        let v = (right - dot(&low.row(i)[..i], &w)) / low.at(i, i);
        w.push(v);
    }
    for i in (0..k).rev() {
        let v = w.iter().enumerate().skip(i + 1).fold(w[i], |v, (m, &x)| v - low.at(m, i) * x);
        w[i] = v / low.at(i, i);
    }
    Some(w)
}

/// The gradient and Hessian in ln θ over the terms not at 0.
fn in_logs<T: Real>(d: &Derivatives<T>, theta: &[f64], second: &Matrix<T>, bend: bool) -> (Vec<T>, Matrix<T>) {
    let scale: Vec<T> = d.on.iter().map(|&r| T::of(theta[r])).collect();
    let g: Vec<T> = d.gradient.iter().zip(&scale).map(|(&g, &s)| g * s).collect();
    let h = Matrix::from_fn(scale.len(), scale.len(), |i, j| {
        let v = scale[i] * second.at(i, j) * scale[j];
        if bend && i == j { v + g[i] } else { v }
    });
    (g, h)
}

/// Newton's method in ln θ from a start until its steps stop mattering, a term dropped to 0 when
/// the likelihood falls as it leaves 0; the θ reached and its value.
fn descend<T: Real>(work: &Work<T>, start: &[f64], natural: &[f64]) -> Option<(Vec<f64>, f64)> {
    let mut theta = start.to_vec();
    let mut point = work.at(&theta)?;
    let mut before = f64::INFINITY;
    for _ in 0..200 {
        // A term near 0 goes to 0 when nothing is gained by keeping it.
        let mut dropped = false;
        for r in 0..theta.len() {
            if theta[r] > 0.0 && theta[r] * natural[r] < 1e-3 {
                let mut without = theta.clone();
                without[r] = 0.0;
                if let Some(at) = work.at(&without)
                    && at.value <= point.value + 1e-9
                    && work.slope_at_zero(&at, r) >= -1e-13
                {
                    theta = without;
                    point = at;
                    dropped = true;
                    break;
                }
            }
        }
        if dropped {
            continue;
        }
        let d = work.derivatives(&point, &theta);
        if d.on.is_empty() {
            break;
        }
        let (g, h) = in_logs(&d, &theta, &d.hessian, true);
        let minus: Vec<T> = g.iter().map(|&v| -v).collect();
        let step = solve(&h, &minus).or_else(|| {
            // Fisher's scoring where the surface bends the wrong way.
            let (_, e) = in_logs(&d, &theta, &d.expected, false);
            let lift = (0..e.rows).map(|i| e.at(i, i).value()).fold(1e-8, f64::max) * 1e-8;
            let e = Matrix::from_fn(e.rows, e.cols, |i, j| if i == j { e.at(i, j) + T::of(lift) } else { e.at(i, j) });
            solve(&e, &minus)
        })?;
        let mut step: Vec<f64> = step.iter().map(|v| v.value()).collect();
        let largest = step.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        if !largest.is_finite() {
            return None;
        }
        if largest > 3.0 {
            step.iter_mut().for_each(|v| *v *= 3.0 / largest);
        }
        let slope: f64 = g.iter().zip(&step).map(|(g, s)| g.value() * s).sum();
        let mut factor = 1.0;
        let mut moved = None;
        for _ in 0..40 {
            let mut trial = theta.clone();
            for (&r, s) in d.on.iter().zip(&step) {
                trial[r] = (theta[r] * (factor * s).exp()).clamp(1e-14 / natural[r], 1e24);
            }
            if let Some(at) = work.at(&trial)
                && at.value <= point.value + 1e-4 * factor * slope
            {
                moved = Some((trial, at));
                break;
            }
            factor *= 0.5;
        }
        let Some((trial, at)) = moved else { break };
        let gained = point.value - at.value;
        theta = trial;
        point = at;
        // Steps that no longer shrink are rounding's; the last digits come from `finish`.
        if gained.abs() < 1e-9 && (largest < 1e-7 || (largest < 1e-3 && largest >= 0.5 * before)) {
            break;
        }
        before = largest;
    }
    Some((theta, point.value))
}

/// The optimum over θ ≥ 0, from several starts.
fn search<T: Real>(cross: &Cross, reml: bool) -> Result<Vec<f64>, Refusal> {
    let work = Work::<T>::new(cross, reml);
    let terms = work.terms();
    if terms == 0 {
        return Ok(Vec::new());
    }
    // θᵣ·natural is of the order of 1 when the term matters as much as the error.
    let natural: Vec<f64> = (0..terms)
        .map(|r| {
            let block = work.block(r);
            let k = block.len() as f64;
            block.map(|j| work.g.at(j, j).value()).sum::<f64>() / k
        })
        .collect();
    let grid: &[f64] = match terms {
        1 => &[0.0, 0.03, 0.3, 3.0, 30.0, 300.0, 1e4, 1e6, 1e10],
        2 => &[0.0, 0.1, 1.0, 10.0, 300.0],
        3 => &[0.0, 0.3, 10.0],
        _ => &[0.1, 10.0],
    };
    // Every combination of the grid, up to 256 of them (32 with many levels): the best few are where
    // Newton's method starts.
    let large = cross.g.rows > 250;
    let combos = grid.len().pow(terms.min(8) as u32).min(if large { 32 } else { 256 });
    let mut starts: Vec<(f64, Vec<f64>)> = Vec::new();
    for combo in 0..combos {
        let mut rest = combo;
        let theta: Vec<f64> = natural
            .iter()
            .map(|scale| {
                let v = grid[rest % grid.len()];
                rest /= grid.len();
                v / scale
            })
            .collect();
        if let Some(point) = work.at(&theta) {
            starts.push((point.value, theta));
        }
    }
    starts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut chosen: Vec<Vec<f64>> = Vec::new();
    for (_, theta) in starts {
        // A term at 0 in a start is given a little, so that the search can move it.
        chosen.push(theta.iter().zip(&natural).map(|(&t, scale)| if t > 0.0 { t } else { 0.01 / scale }).collect());
        if chosen.len() >= if large { 2 } else { 4 } {
            break;
        }
    }
    let mut best: Option<(Vec<f64>, f64)> = None;
    for start in chosen {
        let Some((mut theta, mut value)) = descend(&work, &start, &natural) else { continue };
        // A term at 0 whose likelihood rises as it leaves 0 comes back in.
        for _ in 0..2 * terms {
            let Some(point) = work.at(&theta) else { break };
            let lift = (0..terms).filter(|&r| theta[r] == 0.0).find(|&r| work.slope_at_zero(&point, r) < -1e-13);
            let Some(r) = lift else { break };
            let mut raised: Option<(Vec<f64>, f64)> = None;
            for power in -28..=8 {
                let mut trial = theta.clone();
                trial[r] = 10f64.powf(power as f64 / 2.0) / natural[r];
                if let Some(at) = work.at(&trial)
                    && at.value < value
                    && raised.as_ref().is_none_or(|(_, v)| at.value < *v)
                {
                    raised = Some((trial, at.value));
                }
            }
            let Some((start, _)) = raised else { break };
            let Some((to, at)) = descend(&work, &start, &natural) else { break };
            if at >= value {
                break;
            }
            (theta, value) = (to, at);
        }
        if best.as_ref().is_none_or(|(_, v)| value < *v - 1e-10) {
            best = Some((theta, value));
        }
    }
    best.map(|(theta, _)| theta).ok_or(Refusal::NotFound)
}

/// The optimum to rounding, by Newton steps on the Hessian itself, checked: the gradient 0 to
/// rounding, the Hessian positive definite, and each term at 0 better there.
fn finish<T: Real>(cross: &Cross, reml: bool, mut theta: Vec<f64>) -> Result<Vec<f64>, Refusal> {
    let work = Work::<T>::new(cross, reml);
    let mut before = f64::INFINITY;
    for _ in 0..30 {
        let point = work.at(&theta).ok_or(Refusal::NotFound)?;
        let d = work.derivatives(&point, &theta);
        if d.on.is_empty() {
            break;
        }
        let (g, h) = in_logs(&d, &theta, &d.hessian, true);
        let minus: Vec<T> = g.iter().map(|&v| -v).collect();
        let step = solve(&h, &minus).ok_or(Refusal::NotFound)?;
        let largest = step.iter().fold(0.0f64, |m, v| m.max(v.value().abs()));
        // θ is a double: a step below half its last place no longer moves it.
        if largest < 1.2e-16 || (largest < 1e-11 && largest >= 0.5 * before) {
            break;
        }
        if largest > 0.1 || largest.is_nan() {
            return Err(Refusal::NotFound);
        }
        before = largest;
        for (&r, s) in d.on.iter().zip(&step) {
            theta[r] = (T::of(theta[r]) + T::of(theta[r]) * *s).value();
        }
    }
    let point = work.at(&theta).ok_or(Refusal::NotFound)?;
    let d = work.derivatives(&point, &theta);
    let (g, h) = in_logs(&d, &theta, &d.hessian, true);
    if cholesky(&h).is_none() || g.iter().any(|v| v.value().abs() > 1e-9 * work.nu) {
        return Err(Refusal::NotFound);
    }
    if (0..theta.len()).any(|r| theta[r] == 0.0 && work.slope_at_zero(&point, r) < -1e-7) {
        return Err(Refusal::NotFound);
    }
    Ok(theta)
}

/// A combination of the model's effects: its value, its variance, and Satterthwaite's degrees of
/// freedom for that variance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Estimate {
    pub value: f64,
    pub variance: f64,
    pub df: f64,
}

/// A test of a fixed term: its numerator degrees of freedom, the denominator's, and F (scaled by
/// Kenward and Roger's λ).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FixedTest {
    pub df: usize,
    pub den_df: f64,
    pub f: f64,
}

/// What a random term's level adds to a prediction: one of the levels seen, by its place in the
/// term, or a new one, of the term's own variance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Seen(usize),
    New,
}

/// A mixed model fitted, everything in units of the error's variance but the components.
pub struct Fit {
    pub reml: bool,
    /// The error's variance.
    pub error: f64,
    /// Each random term's variance over the error's, 0 at the boundary.
    pub theta: Vec<f64>,
    /// −2 ln L.
    pub minus_two_log_l: f64,
    /// The random terms not at 0.
    pub on: Vec<usize>,
    /// The components' covariance over the error's variance squared: the error's first, then the
    /// terms not at 0.
    pub covariance: Matrix<Dd>,
    /// Where each of those terms' levels lie among the active ones.
    blocks: Vec<std::ops::Range<usize>>,
    /// The active levels among all of them.
    active: Vec<usize>,
    /// S = D^½M⁻¹D^½ over the active levels.
    s: Matrix<Dd>,
    /// B over the active levels.
    b: Matrix<Dd>,
    counts: Matrix<Dd>,
    /// (QᵀH⁻¹Q)⁻¹ = I + BSBᵀ, and Kenward and Roger's adjustment of it.
    c: Matrix<Dd>,
    adjusted: Matrix<Dd>,
    /// AᵣAᵣᵀ for the error and each term not at 0 (−ΦPᵣΦ).
    spreads: Vec<Matrix<Dd>>,
    /// The generalized least squares coefficients of Q's columns.
    gamma: Vec<Dd>,
    /// The predictions of the active levels.
    effects: Vec<Dd>,
}

impl Fit {
    fn new<T: Real>(cross: &Cross, reml: bool, theta: &[f64]) -> Result<Fit, Refusal> {
        let work = Work::<T>::new(cross, reml);
        let point = work.at(theta).ok_or(Refusal::NotFound)?;
        let on: Vec<usize> = (0..work.terms()).filter(|&r| theta[r] > 0.0).collect();
        let blocks = ranges(&on, &work.starts);
        let k = point.active.len();
        let p = cross.p();
        let inv = inverse_from(&point.low);
        let t = work.middle(&point, &inv);
        let u = work.scores(&point);
        let ratio: Vec<T> = point.roots.iter().map(|&r| r * r).collect();
        // ZᵀP²Z, ZᵀP³Z and ZᵀP²y.
        let t2 = work.once(&point, &inv, &t);
        let t3 = work.once(&point, &inv, &t2);
        let u2 = work.once(&point, &inv, &Matrix { rows: k, cols: 1, data: u.clone() }).data;
        let nu = T::of(work.nu);
        let sigma2 = point.quad / nu;
        let trace_over = |m: &Matrix<T>, r: usize| blocks[r].clone().fold(T::ZERO, |s, j| s + m.at(j, j));
        let theta_t: Vec<T> = on.iter().map(|&r| T::of(theta[r])).collect();
        let weighted = |f: &dyn Fn(usize) -> T| (0..on.len()).fold(T::ZERO, |s, r| s + theta_t[r] * f(r));

        // The observed information of the components, times σ⁴: the quadratic parts, then the traces'.
        let quad2 = point.quad - weighted(&|r| dot(&u[blocks[r].clone()], &u[blocks[r].clone()]));
        let quad3 = quad2 - weighted(&|r| dot(&u2[blocks[r].clone()], &u[blocks[r].clone()]));
        let m = on.len() + 1;
        let mut information = Matrix::<T>::zeros(m, m);
        let half = T::of(0.5);
        let ml = point.low_ml.as_ref().map(|low| {
            let inv = inverse_from(low);
            let w = work.middle(&point, &inv);
            let w2 = work.once(&point, &inv, &w);
            (w, w2)
        });
        let (w1, w2, size) = match &ml {
            None => (&t, &t2, work.contrasts),
            Some((w, w2)) => (w, w2, cross.n as f64),
        };
        let trace1 = T::of(size) - weighted(&|r| trace_over(w1, r));
        let trace2 = trace1 - weighted(&|r| trace_over(w2, r));
        information.set(0, 0, quad3 / sigma2 - half * trace2);
        for r in 0..on.len() {
            let v = dot(&u2[blocks[r].clone()], &u[blocks[r].clone()]) / sigma2 - half * trace_over(w2, r);
            information.set(0, r + 1, v);
            information.set(r + 1, 0, v);
            for s in 0..=r {
                let (mut quadratic, mut square) = (T::ZERO, T::ZERO);
                for i in blocks[r].clone() {
                    quadratic = quadratic + u[i] * dot(&t.row(i)[blocks[s].clone()], &u[blocks[s].clone()]);
                    let row = &w1.row(i)[blocks[s].clone()];
                    square = square + dot(row, row);
                }
                let v = quadratic / sigma2 - half * square;
                information.set(r + 1, s + 1, v);
                information.set(s + 1, r + 1, v);
            }
        }
        let covariance = inverse(&information).ok_or(Refusal::NotFound)?;

        // The fixed part: S, (QᵀH⁻¹Q)⁻¹ = I + BSBᵀ, A = BSD⁻¹ and each AᵣAᵣᵀ.
        let s = Matrix::from_fn(k, k, |i, j| point.roots[i] * inv.at(i, j) * point.roots[j]);
        let b: Matrix<T> = Matrix::from_fn(p, k, |a, j| T::from_dd(cross.b.at(a, point.active[j])));
        let bs = b.times(&s);
        let bt = b.transpose();
        let one = |i: usize, j: usize| if i == j { T::ONE } else { T::ZERO };
        let bsb = bs.times(&bt);
        let c = Matrix::from_fn(p, p, |i, j| one(i, j) + bsb.at(i, j));
        let a = Matrix::from_fn(p, k, |i, j| bs.at(i, j) / ratio[j]);
        let bd = Matrix::from_fn(p, k, |i, j| b.at(i, j) * ratio[j]);
        let bd_t2 = bd.times(&t2);
        let error_spread = {
            let m = bd_t2.times(&bd.transpose());
            Matrix::from_fn(p, p, |i, j| one(i, j) + m.at(i, j))
        };
        let mut spreads = vec![error_spread];
        for block in &blocks {
            spreads.push(Matrix::from_fn(p, p, |i, j| dot(&a.row(i)[block.clone()], &a.row(j)[block.clone()])));
        }
        // Kenward and Roger's Φ_A = Φ + 2ΣΣ w_rs AᵣTᵣₛAₛᵀ, the error's parts through ZᵀP²Z and ZᵀP³Z.
        let mut added = Matrix::<T>::zeros(p, p);
        let mut include = |m: &Matrix<T>, w: T| {
            for i in 0..p {
                for j in 0..p {
                    let v = added.at(i, j) + w * m.at(i, j);
                    added.set(i, j, v);
                }
            }
        };
        include(&bd.times(&t3).times(&bd.transpose()), covariance.at(0, 0));
        for (s_, block) in blocks.iter().enumerate() {
            let part = |m: &Matrix<T>| Matrix::from_fn(p, p, |i, j| dot(&m.row(i)[block.clone()], &a.row(j)[block.clone()]));
            let error_part = part(&bd_t2);
            let both = Matrix::from_fn(p, p, |i, j| -(error_part.at(i, j) + error_part.at(j, i)));
            include(&both, covariance.at(0, s_ + 1));
            for (r_, other) in blocks.iter().enumerate() {
                // AᵣTᵣₛAₛᵀ.
                let left = Matrix::from_fn(p, k, |i, j| {
                    if block.contains(&j) { other.clone().fold(T::ZERO, |v, l| v + a.at(i, l) * t.at(l, j)) } else { T::ZERO }
                });
                include(&part(&left), covariance.at(r_ + 1, s_ + 1));
            }
        }
        let adjusted = Matrix::from_fn(p, p, |i, j| c.at(i, j) + added.at(i, j) + added.at(j, i));
        let gamma = (0..p).map(|i| cross.gamma0[i] - sum((0..k).map(|j| cross.b.at(i, point.active[j]) * point.effects[j]))).collect();
        let log_r: f64 = cross.r.iter().filter_map(|col| col.last()).map(|v| v.to_f64().ln()).sum::<f64>() * 2.0;
        let log_m = point.value - work.nu * point.quad.value().ln();
        let error = sigma2.value();
        let minus_two_log_l = work.nu * (error.ln() + 1.0 + (2.0 * std::f64::consts::PI).ln()) + log_m + if reml { log_r } else { 0.0 };
        Ok(Fit {
            reml,
            error,
            theta: theta.to_vec(),
            minus_two_log_l,
            on,
            covariance: covariance.to(),
            blocks,
            active: point.active.clone(),
            s: s.to(),
            b: b.to(),
            counts: Matrix::from_fn(k, k, |i, j| Dd::new(cross.counts.at(point.active[i], point.active[j]))),
            c: c.to(),
            adjusted: adjusted.to(),
            spreads: spreads.iter().map(Matrix::to).collect(),
            gamma,
            effects: point.effects.clone(),
        })
    }

    /// Satterthwaite's 2v²/(gᵀWg) for a variance v with these derivatives in the components.
    fn df(&self, variance: Dd, g: &[Dd]) -> f64 {
        let spread = sum((0..g.len()).flat_map(|i| (0..g.len()).map(move |j| (i, j))).map(|(i, j)| g[i] * self.covariance.at(i, j) * g[j]));
        (Dd::new(2.0) * variance.square() / spread).to_f64()
    }

    /// lᵀγ̂ for a combination of Q's columns: its value, its variance by (QᵀH⁻¹Q)⁻¹ or Kenward and
    /// Roger's adjustment of it, and its degrees of freedom.
    pub fn fixed(&self, l: &[Dd], adjusted: bool) -> Estimate {
        let form = |m: &Matrix<Dd>| dot(l, &m.apply(l));
        let variance = form(&self.c);
        let g: Vec<Dd> = self.spreads.iter().map(form).collect();
        let shown = if adjusted { form(&self.adjusted) } else { variance };
        Estimate { value: dot(l, &self.gamma).to_f64(), variance: self.error * shown.to_f64(), df: self.df(variance, &g) }
    }

    /// The prediction lᵀγ̂ plus the effects of a level of each random term (none for a term left
    /// out), with the variance of its error, and, if `single`, that of a single new value.
    pub fn predict(&self, l: &[Dd], levels: &[Option<Level>], single: bool) -> Estimate {
        let k = self.active.len();
        let mut w: Vec<Dd> = (0..k).map(|j| -sum((0..l.len()).map(|a| self.b.at(a, j) * l[a]))).collect();
        let mut value = dot(l, &self.gamma);
        let mut variance = dot(l, l);
        let mut g = vec![Dd::ZERO; self.on.len() + 1];
        for (place, &r) in self.on.iter().enumerate() {
            match levels.get(r).copied().flatten() {
                Some(Level::Seen(level)) => {
                    let j = self.blocks[place].start + level;
                    w[j] = w[j] + Dd::ONE;
                    value = value + self.effects[j];
                }
                Some(Level::New) => {
                    variance = variance + Dd::new(self.theta[r]);
                    g[place + 1] = Dd::ONE;
                }
                None => {}
            }
        }
        let mu = self.s.apply(&w);
        variance = variance + dot(&w, &mu);
        let fixed: Vec<Dd> = (0..l.len()).map(|a| l[a] - dot(self.b.row(a), &mu)).collect();
        for (place, block) in self.blocks.iter().enumerate() {
            let size = dot(&mu[block.clone()], &mu[block.clone()]);
            g[place + 1] = g[place + 1] + size / Dd::new(self.theta[self.on[place]]).square();
        }
        let through: Vec<Dd> = (0..k).map(|j| sum((0..l.len()).map(|a| self.b.at(a, j) * fixed[a]))).collect();
        g[0] = dot(&fixed, &fixed) + Dd::new(2.0) * dot(&through, &mu) + dot(&mu, &self.counts.apply(&mu));
        if single {
            variance = variance + Dd::ONE;
            g[0] = g[0] + Dd::ONE;
        }
        Estimate { value: value.to_f64(), variance: self.error * variance.to_f64(), df: self.df(variance, &g) }
    }

    /// The prediction of a level of a random term not at 0.
    pub fn effect(&self, term: usize, level: usize) -> Option<Estimate> {
        self.on.contains(&term).then(|| {
            let mut levels = vec![None; self.theta.len()];
            levels[term] = Some(Level::Seen(level));
            self.predict(&vec![Dd::ZERO; self.gamma.len()], &levels, false)
        })
    }

    /// The F test that these combinations of Q's columns are all 0, by Kenward and Roger's method or
    /// Satterthwaite's.
    pub fn test(&self, rows: &[Vec<Dd>], kenward_roger: bool) -> Option<FixedTest> {
        let l = rows.len();
        let p = self.gamma.len();
        if l == 0 {
            return None;
        }
        let rows = Matrix::from_fn(l, p, |i, j| rows[i][j]);
        let across = rows.transpose();
        let inside = |m: &Matrix<Dd>| rows.times(m).times(&across);
        let b = rows.apply(&self.gamma);
        let (phi, shown) = (inside(&self.c), inside(if kenward_roger { &self.adjusted } else { &self.c }));
        let scale = Dd::new(self.error) * Dd::new(l as f64);
        let f = (dot(&b, &solve_scaled(&shown, &b)?) / scale).to_f64();
        let k = self.spreads.len();
        let lf = Dd::new(l as f64);
        if !kenward_roger {
            let (values, vectors) = eigen(&phi);
            let mut total = 0.0;
            let mut first = f64::NAN;
            for (m, &v) in values.iter().enumerate() {
                let direction: Vec<Dd> = (0..l).map(|i| vectors.at(i, m)).collect();
                let combined: Vec<Dd> = (0..p).map(|a| sum((0..l).map(|i| direction[i] * rows.at(i, a)))).collect();
                let g: Vec<Dd> = self.spreads.iter().map(|s| dot(&combined, &s.apply(&combined))).collect();
                let nu = self.df(v, &g);
                first = nu;
                if nu > 2.0 {
                    total += nu / (nu - 2.0);
                }
            }
            let size = l as f64;
            let den_df = if l == 1 {
                first
            } else if total > size {
                2.0 * total / (total - size)
            } else {
                // E of the F statistic is not to be had: its directions' degrees of freedom are too few.
                f64::NAN
            };
            return Some(FixedTest { df: l, den_df, f });
        }
        // tr(ΘΦPᵣΦ) = −tr Gᵣ with Gᵣ = L⁻¹(rows·AᵣAᵣᵀ·rowsᵀ)L⁻ᵀ, LLᵀ = rows·Φ·rowsᵀ.
        let low = inverse_lower(&cholesky(&phi)?);
        let parts: Vec<Matrix<Dd>> = self.spreads.iter().map(|s| low.times(&inside(s)).times(&low.transpose())).collect();
        let traces: Vec<Dd> = parts.iter().map(|m| sum((0..l).map(|i| m.at(i, i)))).collect();
        let (mut a1, mut a2) = (Dd::ZERO, Dd::ZERO);
        for i in 0..k {
            for j in 0..k {
                let w = self.covariance.at(i, j);
                a1 = a1 + w * traces[i] * traces[j];
                a2 = a2 + w * sum((0..l).map(|r| dot(parts[i].row(r), parts[j].row(r))));
            }
        }
        if l == 1 {
            // m = 2/A₁ and λ = 1: Satterthwaite's degrees of freedom.
            return Some(FixedTest { df: 1, den_df: (Dd::new(2.0) / a2).to_f64(), f });
        }
        let of = |v: f64| Dd::new(v);
        let one = Dd::ONE;
        let b_ = (a1 + of(6.0) * a2) / (of(2.0) * lf);
        let g = ((lf + one) * a1 - (lf + of(4.0)) * a2) / ((lf + of(2.0)) * a2);
        let under = of(3.0) * lf + of(2.0) * (one - g);
        let (c1, c2, c3) = (g / under, (lf - g) / under, (lf + of(2.0) - g) / under);
        // lρ, with ρ = V*/(2E*²) = (1/l)(1 − A₂/l)²(1 + c₁B)/((1 − c₂B)²(1 − c₃B)).
        let top = (one - a2 / lf).square() * (one + c1 * b_);
        let bottom = (one - c2 * b_).square() * (one - c3 * b_);
        let den_df = (of(4.0) + (lf + of(2.0)) * bottom / (top - bottom)).to_f64();
        let share = (one - a2 / lf).to_f64();
        let lambda = if den_df > 2.0 && share > 0.0 { share * den_df / (den_df - 2.0) } else { 1.0 };
        Some(FixedTest { df: l, den_df, f: lambda * f })
    }

    /// Each row's residual from its conditional fit and the variance of it, and its residual from
    /// the fixed part alone.
    pub fn rows(&self, cross: &Cross) -> Vec<Row> {
        let p = cross.p();
        let bs = self.b.times(&self.s);
        let bsb = bs.times(&self.b.transpose());
        let through: Vec<Dd> = (0..p).map(|a| dot(self.b.row(a), &self.effects)).collect();
        (0..cross.n)
            .map(|i| {
                let q: Vec<Dd> = cross.q.iter().map(|column| column[i]).collect();
                let places: Vec<usize> = self.on.iter().zip(&self.blocks).map(|(&r, block)| block.start + cross.levels[r][i]).collect();
                let own = sum(places.iter().map(|&j| self.effects[j]));
                let marginal = cross.e0[i] + dot(&q, &through);
                let residual = marginal - own;
                // Pᵢᵢ = 1 − ‖qᵢ‖² − (zᵢ − Bᵀqᵢ)ᵀS(zᵢ − Bᵀqᵢ).
                let zz = sum(places.iter().flat_map(|&a| places.iter().map(move |&b| (a, b))).map(|(a, b)| self.s.at(a, b)));
                let zq = sum(places.iter().map(|&j| sum((0..p).map(|a| bs.at(a, j) * q[a]))));
                let qq = dot(&q, &bsb.apply(&q));
                let left = Dd::ONE - dot(&q, &q) - (zz - Dd::new(2.0) * zq + qq);
                Row { residual: residual.to_f64(), marginal: marginal.to_f64(), left: left.to_f64() }
            })
            .collect()
    }
}

/// A row of the model: y less its conditional fit, y less the fixed part's fit, and the variance
/// of the first over the error's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Row {
    pub residual: f64,
    pub marginal: f64,
    pub left: f64,
}

/// a⁻¹b for a symmetric positive definite a scaled to a unit diagonal.
fn solve_scaled(a: &Matrix<Dd>, b: &[Dd]) -> Option<Vec<Dd>> {
    let k = b.len();
    let scale: Vec<Dd> = (0..k).map(|i| Dd::ONE / a.at(i, i).sqrt()).collect();
    let unit = Matrix::from_fn(k, k, |i, j| scale[i] * a.at(i, j) * scale[j]);
    let right: Vec<Dd> = b.iter().zip(&scale).map(|(&v, &s)| v * s).collect();
    Some(solve(&unit, &right)?.into_iter().zip(&scale).map(|(v, &s)| v * s).collect())
}

impl Cross {
    /// The combination of Q's columns that gives x₀ᵀβ, x₀ over the columns of X kept: R⁻ᵀx₀.
    pub fn combination(&self, x0: &[Dd]) -> Vec<Dd> {
        let mut l: Vec<Dd> = Vec::with_capacity(x0.len());
        for (j, column) in self.r.iter().enumerate() {
            let v = (x0[j] - sum((0..j).map(|i| column[i] * l[i]))) / column[j];
            l.push(v);
        }
        l
    }

    /// The combination that gives the coefficient of a column kept: that row of R⁻¹.
    pub fn coefficient(&self, place: usize) -> Vec<Dd> {
        let unit: Vec<Dd> = (0..self.p()).map(|j| if j == place { Dd::ONE } else { Dd::ZERO }).collect();
        self.combination(&unit)
    }

    /// How far a setting is from the data's center, x₀ᵀ(XᵀX)⁻¹x₀, and the farthest row's.
    pub fn reach(&self, l: &[Dd]) -> f64 {
        dot(l, l).to_f64()
    }

    pub fn farthest(&self) -> f64 {
        (0..self.n).map(|i| self.q.iter().map(|column| column[i].to_f64().powi(2)).sum::<f64>()).fold(0.0, f64::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A seeded study of `a` batches over the whole of a run and `b` days crossed with them, a
    /// covariate and a factor of three settings, the batches' standard deviation `ratio` times the
    /// error's.
    fn study(a: usize, b: usize, runs: usize, ratio: f64) -> Cross {
        let mut state = 88172645463325252u64;
        let mut uniform = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut normal = || (0..12).map(|_| uniform()).sum::<f64>() - 6.0;
        let batches: Vec<f64> = (0..a).map(|_| normal() * ratio).collect();
        let days: Vec<f64> = (0..b).map(|_| normal() * ratio.sqrt()).collect();
        let (mut x, mut y, mut levels) = (vec![Vec::new(); 4], Vec::new(), vec![Vec::new(); 2]);
        for i in 0..a * runs {
            let (batch, day) = (i % a, (i / 3 + i % 7) % b);
            let setting = i % 3;
            let slope = normal();
            x[0].push(Dd::ONE);
            x[1].push(Dd::new([1.0, 0.0, -1.0][setting]));
            x[2].push(Dd::new([0.0, 1.0, -1.0][setting]));
            x[3].push(Dd::new(slope));
            y.push(Dd::new(50.0 + setting as f64 + 0.3 * slope + batches[batch] + days[day] + normal()));
            levels[0].push(batch);
            levels[1].push(day);
        }
        Cross::new(&x, &y, levels)
    }

    /// What a fit prints: the variances, the test of a factor, a coefficient, a level's prediction,
    /// the components' covariance and a row.
    fn numbers(cross: &Cross, f: &Fit) -> Vec<f64> {
        let test = f.test(&[cross.coefficient(1), cross.coefficient(2)], true).unwrap();
        let effect = f.effect(0, 3).unwrap();
        let slope = f.fixed(&cross.coefficient(3), true);
        let row = f.rows(cross)[5];
        vec![
            f.error,
            f.theta[0],
            f.theta[1],
            f.minus_two_log_l,
            test.den_df,
            test.f,
            slope.value,
            slope.variance,
            slope.df,
            effect.value,
            effect.variance,
            effect.df,
            f.covariance.at(0, 0).to_f64(),
            f.covariance.at(1, 1).to_f64(),
            row.residual,
            row.left,
        ]
    }

    #[test]
    fn doubles_keep_their_digits_as_the_error_shrinks() {
        for (ratio, tolerance) in [(0.3, 1e-13), (3.0, 1e-13), (30.0, 1e-12), (140.0, 1e-11)] {
            for reml in [true, false] {
                let cross = study(40, 12, 5, ratio);
                cross.check(0.0).unwrap();
                let rough = search::<f64>(&cross, reml).unwrap();
                let exact = Fit::new::<Dd>(&cross, reml, &finish::<Dd>(&cross, reml, rough.clone()).unwrap()).unwrap();
                let doubles = Fit::new::<f64>(&cross, reml, &finish::<f64>(&cross, reml, rough).unwrap()).unwrap();
                for (place, (a, b)) in numbers(&cross, &doubles).into_iter().zip(numbers(&cross, &exact)).enumerate() {
                    assert!((a - b).abs() <= tolerance * b.abs(), "{ratio} {reml} {place}: {a} {b}");
                }
            }
        }
    }

    #[test]
    fn a_term_far_above_the_error_is_fitted() {
        // The balanced one-way study's ANOVA estimates, exactly: the error's variance the mean square
        // within, the term's the mean square between less it over the 2 rows of each level.
        // Double-double's 32 digits less those of θ, past 10²¹ in the last, are left.
        for (levels, size, tolerance) in [(8, 1e8, 1e-14), (70, 1e6, 1e-14), (70, 1e10, 1e-9)] {
            let y: Vec<Dd> = (0..2 * levels).map(|i| Dd::new(size * (i / 2 * 7 % 11) as f64 + [0.0, 1.0][i % 2])).collect();
            let term = (0..2 * levels).map(|i| i / 2).collect();
            let cross = Cross::new(&[vec![Dd::ONE; 2 * levels]], &y, vec![term]);
            cross.check(0.0).unwrap();
            let fit = cross.fit(true).unwrap();
            let means: Vec<f64> = (0..levels).map(|i| (i * 7 % 11) as f64).collect();
            let mean = means.iter().sum::<f64>() / levels as f64;
            let between = 2.0 * size * size * means.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (levels - 1) as f64;
            assert!((fit.error - 0.5).abs() < tolerance, "{}", fit.error);
            let wanted = (between - 0.5) / 2.0 / 0.5;
            assert!((fit.theta[0] - wanted).abs() < tolerance * wanted, "{} {wanted}", fit.theta[0]);
        }
    }
}
