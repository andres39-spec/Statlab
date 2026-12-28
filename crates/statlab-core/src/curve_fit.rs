//! Nonlinear least squares (P11): the parameters of a curve (`expression.rs`) that leave the least
//! sum of squared residuals, found from starting values, held to be a minimum, and each
//! parameter's profile likelihood limits.
//!
//! - **The search** runs in doubles from the starting values: Gauss-Newton's steps, halved while
//!   they do not lower the sum of squares, or Levenberg and Marquardt's, damped by each
//!   parameter's own curvature. The products of derivatives behind each step are summed in
//!   double-double, so a step is as good as a QR decomposition of the doubles would give. Limits
//!   on the parameters are kept by an active set: a parameter at its limit stays there while the
//!   sum of squares would fall beyond it.
//! - **The finish** is Newton's method with the residuals and first derivatives in double-double
//!   and the second derivatives exact, so the estimates keep about 15 digits even where the
//!   residuals are 10⁻¹³ of the response (NIST's Lanczos1). A point is accepted as the least
//!   squares only when Bates and Watts's relative offset is below 10⁻⁸ (in practice 10⁻¹⁴ or
//!   less) and the full matrix of second derivatives, JᵀJ − Σeᵢ∇²fᵢ, is positive definite over
//!   the parameters that are free: a minimum, not a saddle or a slope running off.
//! - **The profile likelihood limits** of a parameter are where the least sum of squares with it
//!   held there reaches SSE + t²·s². Each is traced outward from the estimate (Newton's method on
//!   the signed root of the rise, the other parameters fitted again at each step) and finished by
//!   Venzon and Moolgavkar's equations in double-double. A side where the sum of squares never
//!   rises that far has no limit.

use crate::double_double::Dd;
use crate::elementary::{Real, as_written};
use crate::expression::{BLOCK, Block, Expression, Jet, Order};
use crate::least_squares::{ALIAS_TOLERANCE, LeastSquares, least_squares};

const EPS: f64 = f64::EPSILON;
/// A sum of squares at most this share of the response's own is rounding: the curve is exact.
const ROUNDING: f64 = 64.0 * EPS * EPS;
/// The largest relative offset a least-squares point may have.
const MOST_OFFSET: f64 = 1e-8;
/// Rows times parameters up to which the finish works in double-double; past it doubles, whose
/// errors average out over so many rows.
const WIDE_WORK: usize = 60_000;
/// Rows past which a search first looks at an even sample of them.
const SAMPLE: usize = 4_000;
/// How far Marquardt's steps are damped at first, as a share of each parameter's own curvature.
pub const DAMPING: f64 = 1e-3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algorithm {
    GaussNewton,
    LevenbergMarquardt,
}

/// A curve to fit: its rows, its response, and each parameter's limits.
#[derive(Clone)]
pub struct CurveProblem<'a> {
    pub expression: &'a Expression,
    /// Each row's predictors.
    pub rows: &'a [Vec<f64>],
    pub y: &'a [f64],
    /// The same numbers in double-double, as they were written.
    wide_rows: Vec<Vec<Dd>>,
    wide_y: Vec<Dd>,
    /// Each parameter's limits, infinite where it has none; equal where it is locked.
    pub lower: Vec<f64>,
    pub upper: Vec<f64>,
}

/// Where a search ended.
#[derive(Clone, Debug)]
pub struct Search {
    pub parameters: Vec<f64>,
    pub sse: f64,
    pub iterations: usize,
}

/// Sums over the rows at one point: the squares of the residuals, Jᵀe, JᵀJ and Σeᵢ∇²fᵢ.
struct Moments {
    sse: Dd,
    g: Vec<Dd>,
    a: Vec<Vec<Dd>>,
    s: Vec<Vec<f64>>,
}

impl Moments {
    /// Each sum's two parts put together, after `tally`.
    fn settle(&mut self) {
        for own in self.g.iter_mut().chain(self.a.iter_mut().flatten()).chain([&mut self.sse]) {
            *own = Dd::new(own.hi) + Dd::new(own.lo);
        }
    }

    /// JᵀJ from its lower half, and the sums if every one is finite.
    fn whole(mut self) -> Option<Moments> {
        for i in 0..self.a.len() {
            for j in i + 1..self.a.len() {
                self.a[i][j] = self.a[j][i];
            }
        }
        let sound = self.sse.is_finite()
            && self.g.iter().chain(self.a.iter().flatten()).all(|v| v.is_finite())
            && self.s.iter().flatten().all(|v| v.is_finite());
        sound.then_some(self)
    }
}

/// The least-squares point.
#[derive(Clone, Debug)]
pub struct CurveFit {
    pub parameters: Vec<f64>,
    wide: Vec<Dd>,
    pub sse: f64,
    sse_wide: Dd,
    pub fitted: Vec<f64>,
    pub residuals: Vec<f64>,
    /// Bates and Watts's relative offset there.
    pub offset: f64,
    /// Each parameter at one of its limits: −1 the lower, 1 the upper, 0 neither.
    pub at_limit: Vec<i8>,
    /// The parameters estimated: neither locked nor at a limit.
    pub free: Vec<usize>,
    /// The least squares of the curve's own linear approximation there, over the free parameters:
    /// (JᵀJ)⁻¹, leverages and the variance of a fit.
    pub linear: LeastSquares,
    pub steps: usize,
}

/// Where the fit came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// The starting values, by the algorithm asked for.
    Start,
    /// The starting values, by the other algorithm.
    Other,
    /// The starting values with the parameters that enter linearly fitted first.
    Linear,
    /// Starting values the search tried on its own.
    Own,
}

/// Why a point is not the least squares.
#[derive(Clone, Debug, PartialEq)]
pub enum FitProblem {
    /// The curve has no value at some row there.
    Undefined,
    /// These parameters cannot be told apart: the curve moves the same way with each.
    Aliased(Vec<usize>),
    /// The search did not settle.
    Unsettled,
}

/// The solution of A·x = b for a symmetric positive definite A, with the least pivot of A scaled
/// to 1s on its diagonal; none when a pivot is not above `least`.
fn solve(a: &[Vec<Dd>], b: &[Dd], least: f64) -> Option<(Vec<Dd>, f64)> {
    let p = b.len();
    let scale: Vec<Dd> = (0..p).map(|i| a[i][i].sqrt()).collect();
    if scale.iter().any(|s| !(s.hi > 0.0 && s.hi.is_finite())) {
        return None;
    }
    let mut l = vec![vec![Dd::ZERO; p]; p];
    let mut smallest = f64::INFINITY;
    for i in 0..p {
        for j in 0..=i {
            let mut v = a[i][j] / (scale[i] * scale[j]);
            for (x, y) in l[i][..j].iter().zip(&l[j][..j]) {
                v = v - *x * *y;
            }
            if i == j {
                if !(v.hi > least && v.hi.is_finite()) {
                    return None;
                }
                smallest = smallest.min(v.hi);
                l[i][i] = v.sqrt();
            } else {
                l[i][j] = v / l[j][j];
            }
        }
    }
    let mut x: Vec<Dd> = b.iter().zip(&scale).map(|(v, s)| *v / *s).collect();
    for i in 0..p {
        for j in 0..i {
            x[i] = x[i] - l[i][j] * x[j];
        }
        x[i] = x[i] / l[i][i];
    }
    for i in (0..p).rev() {
        for j in i + 1..p {
            x[i] = x[i] - l[j][i] * x[j];
        }
        x[i] = x[i] / l[i][i];
    }
    let x: Vec<Dd> = x.iter().zip(&scale).map(|(v, s)| *v / *s).collect();
    x.iter().all(|v| v.is_finite()).then_some((x, smallest))
}

/// Adds a double to a sum, what rounding loses gathered in its lower part (Neumaier).
#[inline]
fn tally(sum: &mut Dd, v: f64) {
    let s = sum.hi + v;
    let back = s - sum.hi;
    sum.lo += (sum.hi - (s - back)) + (v - back);
    sum.hi = s;
}

/// The rows and columns of a matrix, or the entries of a vector, that these indices name.
fn part(a: &[Vec<Dd>], own: &[usize]) -> Vec<Vec<Dd>> {
    own.iter().map(|&i| own.iter().map(|&j| a[i][j]).collect()).collect()
}

fn entries(b: &[Dd], own: &[usize]) -> Vec<Dd> {
    own.iter().map(|&i| b[i]).collect()
}

fn dot(a: &[Dd], b: &[Dd]) -> Dd {
    a.iter().zip(b).fold(Dd::ZERO, |sum, (x, y)| sum + *x * *y)
}

impl<'a> CurveProblem<'a> {
    pub fn new(expression: &'a Expression, rows: &'a [Vec<f64>], y: &'a [f64]) -> CurveProblem<'a> {
        let mut out = CurveProblem::plain(expression, rows, y);
        if rows.len() * expression.parameters.len() <= WIDE_WORK {
            out.wide_rows = rows.iter().map(|row| row.iter().map(|&v| as_written(v)).collect()).collect();
            out.wide_y = y.iter().map(|&v| as_written(v)).collect();
        }
        out
    }

    /// The same, to be worked in doubles alone.
    pub fn plain(expression: &'a Expression, rows: &'a [Vec<f64>], y: &'a [f64]) -> CurveProblem<'a> {
        let p = expression.parameters.len();
        let (lower, upper) = (vec![f64::NEG_INFINITY; p], vec![f64::INFINITY; p]);
        CurveProblem { expression, rows, y, wide_rows: Vec::new(), wide_y: Vec::new(), lower, upper }
    }

    /// A row's predictors in double-double.
    fn wide_row(&self, i: usize) -> Vec<Dd> {
        self.wide_rows.get(i).cloned().unwrap_or_else(|| self.rows[i].iter().map(|&v| Dd::new(v)).collect())
    }

    fn response(&self, i: usize) -> Dd {
        self.wide_y.get(i).copied().unwrap_or(Dd::new(self.y[i]))
    }

    fn p(&self) -> usize {
        self.lower.len()
    }

    fn locked(&self, k: usize) -> bool {
        self.lower[k] == self.upper[k]
    }

    /// Whether the finish works in double-double.
    fn wide(&self) -> bool {
        !self.wide_rows.is_empty()
    }

    fn clip(&self, parameters: &mut [f64]) {
        for (k, v) in parameters.iter_mut().enumerate() {
            *v = v.clamp(self.lower[k], self.upper[k]);
        }
    }

    /// The sums at a point, with JᵀJ when `order` asks for derivatives and Σeᵢ∇²fᵢ when it asks
    /// for the second; none where the curve has no value.
    fn moments<R: Real>(&self, parameters: &[Dd], order: Order) -> Option<Moments> {
        if !R::WIDE && order < Order::Hessian {
            return self.block_moments(parameters, order == Order::Gradient);
        }
        let p = self.p();
        let theta: Vec<R> = parameters.iter().map(|&v| R::round(v)).collect();
        let plain: Vec<f64> = parameters.iter().map(|v| v.to_f64()).collect();
        let mut jet = Jet::<R>::new(self.expression);
        let mut bends = Jet::<f64>::new(self.expression);
        let first = order.min(Order::Gradient);
        let mut out = Moments { sse: Dd::ZERO, g: vec![Dd::ZERO; p], a: vec![vec![Dd::ZERO; p]; p], s: vec![vec![0.0; p]; p] };
        let mut own: Vec<R> = Vec::new();
        for (i, row) in self.rows.iter().enumerate() {
            own.clear();
            if R::WIDE {
                own.extend(self.wide_row(i).into_iter().map(R::round));
            } else {
                own.extend(row.iter().map(|&v| R::of(v)));
            }
            self.expression.evaluate(&own, &theta, first, &mut jet);
            let y = if R::WIDE { self.response(i) } else { Dd::new(self.y[i]) };
            let e = y - jet.value().wide();
            if !e.is_finite() {
                return None;
            }
            if R::WIDE {
                out.sse = out.sse + e.square();
            } else {
                tally(&mut out.sse, e.hi * e.hi);
            }
            if order == Order::Value {
                continue;
            }
            for (i, gi) in jet.gradient().iter().enumerate() {
                let gi = gi.wide();
                if !gi.is_finite() {
                    return None;
                }
                if R::WIDE {
                    out.g[i] = out.g[i] + gi * e;
                    for (j, gj) in jet.gradient()[..=i].iter().enumerate() {
                        out.a[i][j] = out.a[i][j] + gi * gj.wide();
                    }
                } else {
                    // The derivatives are doubles, so their products need no more.
                    tally(&mut out.g[i], gi.hi * e.hi);
                    for (cell, gj) in out.a[i].iter_mut().zip(&jet.gradient()[..=i]) {
                        tally(cell, gi.hi * gj.wide().hi);
                    }
                }
            }
            if order == Order::Hessian {
                self.expression.evaluate(row, &plain, Order::Hessian, &mut bends);
                let e = e.to_f64();
                for (i, line) in out.s.iter_mut().enumerate() {
                    for (cell, h) in line.iter_mut().zip(&bends.hessian()[i * p..(i + 1) * p]) {
                        *cell += e * h;
                    }
                }
            }
        }
        if !R::WIDE {
            out.settle();
        }
        out.whole()
    }

    /// The same sums in doubles, the second derivatives' left out, a block of rows at a time: the
    /// many passes a search makes over many rows take a fraction of the time.
    fn block_moments(&self, parameters: &[Dd], first: bool) -> Option<Moments> {
        let p = self.p();
        let theta: Vec<f64> = parameters.iter().map(|v| v.to_f64()).collect();
        let mut block = Block::new(self.expression);
        let mut out = Moments { sse: Dd::ZERO, g: vec![Dd::ZERO; p], a: vec![vec![Dd::ZERO; p]; p], s: vec![vec![0.0; p]; p] };
        let mut errors = [0.0; BLOCK];
        for (rows, y) in self.rows.chunks(BLOCK).zip(self.y.chunks(BLOCK)) {
            self.expression.evaluate_block(rows, &theta, first, &mut block);
            let errors = &mut errors[..rows.len()];
            for ((e, y), value) in errors.iter_mut().zip(y).zip(block.values()) {
                *e = y - value;
                tally(&mut out.sse, *e * *e);
            }
            if errors.iter().any(|e| !e.is_finite()) {
                return None;
            }
            for i in (0..p).filter(|_| first) {
                let own = &block.gradient(i)[..rows.len()];
                if own.iter().any(|g| !g.is_finite()) {
                    return None;
                }
                own.iter().zip(&*errors).for_each(|(g, e)| tally(&mut out.g[i], g * e));
                for j in 0..=i {
                    own.iter().zip(block.gradient(j)).for_each(|(a, b)| tally(&mut out.a[i][j], a * b));
                }
            }
        }
        out.settle();
        out.whole()
    }

    fn sums(&self, parameters: &[Dd], order: Order) -> Option<Moments> {
        if self.wide() { self.moments::<Dd>(parameters, order) } else { self.moments::<f64>(parameters, order) }
    }

    /// The parameters that may move: not locked, nor at a limit the sum of squares falls beyond.
    fn moving(&self, parameters: &[f64], g: &[Dd]) -> Vec<usize> {
        (0..self.p())
            .filter(|&k| {
                !(self.locked(k)
                    || (parameters[k] <= self.lower[k] && g[k].hi <= 0.0)
                    || (parameters[k] >= self.upper[k] && g[k].hi >= 0.0))
            })
            .collect()
    }

    /// What is left of the response's own size in rounding.
    fn floor(&self) -> f64 {
        let largest = self.y.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        ROUNDING * largest * largest * self.y.len() as f64
    }

    /// Runs the algorithm from the starting values until the relative offset is small, no step
    /// lowers the sum of squares, or it has taken `most` iterations; none when the curve has no
    /// value at some row at the start. With `linear`, the parameters that enter linearly are fitted
    /// anew after every step (Golub and Pereyra's variable projection, by Kaufman's step), which
    /// takes the long curved valleys such curves have (NIST's MGH10) in a few steps.
    pub fn search(&self, start: &[f64], algorithm: Algorithm, linear: Option<&[bool]>, first: f64, most: usize) -> Option<Search> {
        let n = self.rows.len();
        let mut theta = start.to_vec();
        self.clip(&mut theta);
        if let Some(settled) = linear.and_then(|own| self.settle_linear(&theta, own)) {
            theta = settled.parameters;
        }
        let wide = |theta: &[f64]| -> Vec<Dd> { theta.iter().map(|&v| Dd::new(v)).collect() };
        let mut now = self.moments::<f64>(&wide(&theta), Order::Gradient)?;
        let mut damping = first;
        let mut iterations = 0;
        let floor = self.floor();
        'steps: while iterations < most && now.sse.hi > floor * 1e-3 {
            let own = self.moving(&theta, &now.g);
            if own.is_empty() {
                break;
            }
            let (a, g) = (part(&now.a, &own), entries(&now.g, &own));
            let newton = solve(&a, &g, 1e-30);
            if let Some((step, _)) = &newton {
                let along = dot(&g, step).hi;
                let left = (now.sse.hi - along).max(0.0) / (n as f64 - own.len() as f64).max(1.0);
                if along / own.len() as f64 <= (1e-9f64).powi(2) * left {
                    break;
                }
            }
            iterations += 1;
            let mut tries = 0;
            // A step from Gauss and Newton's equations halved, or from Marquardt's damped.
            let plain = if algorithm == Algorithm::GaussNewton { newton.map(|(step, _)| step) } else { None };
            loop {
                let step: Vec<f64> = if let Some(step) = &plain {
                    let share = 0.5f64.powi(tries);
                    step.iter().map(|v| v.to_f64() * share).collect()
                } else {
                    let mut damped = a.clone();
                    for (i, row) in damped.iter_mut().enumerate() {
                        row[i] = row[i] + row[i].mul_f64(damping);
                    }
                    match solve(&damped, &g, 0.0) {
                        Some((step, _)) => step.iter().map(|v| v.to_f64()).collect(),
                        None => vec![f64::NAN; own.len()],
                    }
                };
                let mut next = theta.clone();
                for (&k, v) in own.iter().zip(&step) {
                    next[k] += v;
                }
                if next.iter().all(|v| v.is_finite()) {
                    self.clip(&mut next);
                    if let Some(settled) = linear.and_then(|own| self.settle_linear(&next, own)) {
                        next = settled.parameters;
                    }
                    if next == theta {
                        break 'steps;
                    }
                    if let Some(there) = self.moments::<f64>(&wide(&next), Order::Gradient)
                        && (there.sse - now.sse).hi < 0.0
                    {
                        theta = next;
                        now = there;
                        damping = (damping * 0.1).max(1e-14);
                        break;
                    }
                }
                tries += 1;
                damping *= 10.0;
                if tries > 40 || damping > 1e20 {
                    break 'steps;
                }
            }
        }
        Some(Search { parameters: theta, sse: now.sse.to_f64(), iterations })
    }

    /// The same search on an even sample of the rows when there are many, then on them all.
    pub fn search_all(&self, start: &[f64], algorithm: Algorithm, linear: Option<&[bool]>, first: f64, most: usize) -> Option<Search> {
        let n = self.rows.len();
        if n <= SAMPLE {
            return self.search(start, algorithm, linear, first, most);
        }
        let every = n.div_ceil(SAMPLE);
        let rows: Vec<Vec<f64>> = self.rows.iter().step_by(every).cloned().collect();
        let y: Vec<f64> = self.y.iter().step_by(every).copied().collect();
        let mut sample = CurveProblem::plain(self.expression, &rows, &y);
        (sample.lower, sample.upper) = (self.lower.clone(), self.upper.clone());
        let near = sample.search(start, algorithm, linear, first, most)?;
        let last = self.search(&near.parameters, algorithm, linear, first, 100)?;
        Some(Search { iterations: near.iterations + last.iterations, ..last })
    }

    /// The least-squares point nearest a search's end, by Newton's method in double-double, or
    /// why there is none.
    pub fn finish(&self, end: &[f64]) -> Result<CurveFit, FitProblem> {
        let n = self.rows.len();
        let p = self.p();
        let mut theta: Vec<Dd> = end.iter().map(|&v| Dd::new(v)).collect();
        let rounded = |theta: &[Dd]| -> Vec<f64> { theta.iter().map(|v| v.to_f64()).collect() };
        let mut now = self.sums(&theta, Order::Hessian).ok_or(FitProblem::Undefined)?;
        let floor = self.floor();
        // What rounding alone moves the sum of squares by: residuals are differences of numbers as
        // large as the response.
        let largest = self.y.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let grain = (if self.wide() { 1e-30 } else { 1e-15 }) * largest * (n as f64).sqrt();
        let mut steps = 0;
        let mut damping = 1e-4;
        let mut before = f64::INFINITY;
        while steps < 100 {
            let own = self.moving(&rounded(&theta), &now.g);
            if own.is_empty() {
                break;
            }
            let g = entries(&now.g, &own);
            let gauss = part(&now.a, &own);
            let newton = self.curvature(&now, &own);
            // Newton's step where the surface curves up, else Marquardt's.
            let step = match solve(&newton, &g, 1e-28) {
                Some((step, _)) => step,
                None => {
                    let mut damped = gauss.clone();
                    for (i, row) in damped.iter_mut().enumerate() {
                        row[i] = row[i] + row[i].mul_f64(damping);
                    }
                    match solve(&damped, &g, 0.0) {
                        Some((step, _)) => step,
                        None => return Err(FitProblem::Unsettled),
                    }
                }
            };
            steps += 1;
            // How far the step lowers the sum of squares: near the end it falls by the square of
            // itself each time, until rounding is all that is left of it.
            let gain = dot(&g, &step).hi.abs();
            let settled = gain <= 1e-16 * now.sse.hi && gain >= 0.01 * before;
            before = gain;
            let mut share = 1.0;
            let mut moved = false;
            for _ in 0..40 {
                let mut next = theta.clone();
                for (&k, v) in own.iter().zip(&step) {
                    next[k] = next[k] + v.mul_f64(share);
                    if next[k].hi < self.lower[k] || next[k].hi == self.lower[k] && next[k].lo < 0.0 {
                        next[k] = Dd::new(self.lower[k]);
                    }
                    if next[k].hi > self.upper[k] || next[k].hi == self.upper[k] && next[k].lo > 0.0 {
                        next[k] = Dd::new(self.upper[k]);
                    }
                }
                let small = own.iter().all(|&k| (next[k] - theta[k]).abs().hi <= 1e-30 * theta[k].abs().hi);
                match self.sums(&next, Order::Hessian) {
                    Some(there) if (there.sse - now.sse).hi <= grain * now.sse.hi.sqrt() => {
                        theta = next;
                        now = there;
                        moved = !small;
                        damping = (damping * 0.1).max(1e-14);
                        break;
                    }
                    _ if small => break,
                    _ => {
                        share *= 0.5;
                        damping *= 10.0;
                    }
                }
            }
            if !moved || settled || now.sse.hi <= floor * 1e-6 {
                break;
            }
        }

        let parameters = rounded(&theta);
        let own = self.moving(&parameters, &now.g);
        let at_limit: Vec<i8> = (0..p)
            .map(|k| if self.locked(k) || own.contains(&k) { 0 } else { if parameters[k] <= self.lower[k] { -1 } else { 1 } })
            .collect();
        let exact = now.sse.hi <= floor;
        let (fitted, residuals, columns) = self.table(&theta, &own).ok_or(FitProblem::Undefined)?;
        let linear = least_squares(&columns, &residuals, None);
        if linear.aliased.iter().any(|&a| a) {
            // The parameters the aliased one cannot be told from, by what its column is made of.
            let mut names = Vec::new();
            for (place, &k) in own.iter().enumerate() {
                if linear.aliased[place] {
                    let kept: Vec<usize> = (0..place).filter(|&c| !linear.aliased[c]).collect();
                    let target: Vec<f64> = columns[place].iter().map(|v| v.to_f64()).collect();
                    let others: Vec<Vec<Dd>> = kept.iter().map(|&c| columns[c].clone()).collect();
                    let mix = least_squares(&others, &target, None);
                    let size = target.iter().fold(0.0f64, |m, v| m.max(v.abs()));
                    for (&c, b) in kept.iter().zip(&mix.coefficients) {
                        let largest = columns[c].iter().fold(0.0f64, |m, v| m.max(v.hi.abs()));
                        if (b * largest).abs() > 1e-6 * size && !names.contains(&own[c]) {
                            names.push(own[c]);
                        }
                    }
                    if !names.contains(&k) {
                        names.push(k);
                    }
                }
            }
            names.sort_unstable();
            return Err(FitProblem::Aliased(names));
        }
        let g = entries(&now.g, &own);
        let mut offset = 0.0;
        if !exact && !own.is_empty() {
            // The point must be flat, and curve up in every direction.
            let (step, _) = solve(&part(&now.a, &own), &g, 0.0).ok_or(FitProblem::Unsettled)?;
            let along = dot(&g, &step).hi.max(0.0);
            let left = ((now.sse.hi - along) / (n as f64 - own.len() as f64).max(1.0)).max(f64::MIN_POSITIVE);
            offset = (along / own.len() as f64 / left).sqrt();
            if offset.is_nan() || offset > MOST_OFFSET || solve(&self.curvature(&now, &own), &g, 0.0).is_none() {
                return Err(FitProblem::Unsettled);
            }
        }
        Ok(CurveFit {
            parameters,
            sse: if exact { 0.0 } else { now.sse.to_f64() },
            sse_wide: now.sse,
            wide: theta,
            fitted,
            residuals,
            offset,
            at_limit,
            free: own,
            linear,
            steps,
        })
    }

    /// JᵀJ − Σeᵢ∇²fᵢ over these parameters: half the second derivatives of the sum of squares.
    fn curvature(&self, now: &Moments, own: &[usize]) -> Vec<Vec<Dd>> {
        own.iter().map(|&i| own.iter().map(|&j| now.a[i][j] - Dd::new(0.5 * (now.s[i][j] + now.s[j][i]))).collect()).collect()
    }

    /// Each row's fit, residual and derivatives by these parameters.
    #[allow(clippy::type_complexity)]
    fn table(&self, theta: &[Dd], own: &[usize]) -> Option<(Vec<f64>, Vec<f64>, Vec<Vec<Dd>>)> {
        let mut jet = Jet::<Dd>::new(self.expression);
        let n = self.rows.len();
        let (mut fitted, mut residuals) = (Vec::with_capacity(n), Vec::with_capacity(n));
        let mut columns = vec![Vec::with_capacity(n); own.len()];
        for i in 0..n {
            self.expression.evaluate(&self.wide_row(i), theta, Order::Gradient, &mut jet);
            if !jet.value().is_finite() {
                return None;
            }
            fitted.push(jet.value().to_f64());
            residuals.push((self.response(i) - jet.value()).to_f64());
            for (column, &k) in columns.iter_mut().zip(own) {
                column.push(jet.gradient()[k]);
            }
        }
        Some((fitted, residuals, columns))
    }

    /// The curve at another row: its value and x₀ᵀ(JᵀJ)⁻¹x₀ of its derivatives there, which times
    /// s² is the fit's variance; none where it has no value.
    pub fn predict(&self, fit: &CurveFit, row: &[f64]) -> Option<(f64, f64)> {
        let mut jet = Jet::<Dd>::new(self.expression);
        let row: Vec<Dd> = row.iter().map(|&v| as_written(v)).collect();
        self.expression.evaluate(&row, &fit.wide, Order::Gradient, &mut jet);
        let slopes: Vec<Dd> = fit.free.iter().map(|&k| jet.gradient()[k]).collect();
        (jet.value().is_finite() && slopes.iter().all(|v| v.is_finite())).then(|| (jet.value().to_f64(), fit.linear.predict(&slopes).1))
    }

    /// The least squares with one parameter held at a value, from a point nearby.
    fn hold(&self, k: usize, value: f64, near: &[f64]) -> Option<(Vec<f64>, Dd, f64)> {
        let mut held = self.clone();
        held.lower[k] = value;
        held.upper[k] = value;
        let mut start = near.to_vec();
        start[k] = value;
        held.clip(&mut start);
        let end = held.search(&start, Algorithm::LevenbergMarquardt, None, DAMPING, 200)?;
        let theta: Vec<Dd> = end.parameters.iter().map(|&v| Dd::new(v)).collect();
        let there = held.moments::<f64>(&theta, Order::Gradient)?;
        Some((end.parameters, there.sse, there.g[k].to_f64()))
    }

    /// A parameter's profile likelihood limit on one side (−1 below, 1 above): where the least sum
    /// of squares with it held there is `rise` above the least of all. None when it never rises
    /// that far.
    pub fn profile_limit(&self, fit: &CurveFit, k: usize, side: f64, rise: f64) -> Option<f64> {
        if rise <= 0.0 || !fit.free.contains(&k) {
            return None;
        }
        let place = fit.free.iter().position(|&own| own == k)?;
        let base = fit.sse_wide;
        let target = base + Dd::new(rise);
        let root = rise.sqrt();
        // The first guess is the linear approximation's.
        let inverse = fit.linear.inverse();
        let half = (inverse[place][place] * rise).sqrt();
        let centre = fit.parameters[k];
        let edge = if side < 0.0 { self.lower[k] } else { self.upper[k] };
        // The others move with it as the linear approximation says.
        let drift: Vec<f64> = inverse[place].iter().map(|v| v / inverse[place][place]).collect();
        // A profile close to the approximation's parabola is finished at once from its guess.
        let inside = |value: f64| side * (value - centre) > 0.0 && side * (edge - value) >= 0.0;
        let guess = centre + side * half;
        if inside(guess) {
            let mut near = fit.parameters.clone();
            for (&own, d) in fit.free.iter().zip(&drift) {
                near[own] += d * side * half;
            }
            near[k] = guess;
            if let Some(limit) = self.settle_limit(k, &near, target, half)
                && inside(limit)
                && (0.75..1.33).contains(&((limit - centre).abs() / half))
            {
                return Some(limit);
            }
        }
        // Else it is followed outward, never far at once, so that the first place where the sum
        // of squares reaches the target is the one found and not one past where the curve breaks.
        let mut inner = (0.0, 0.0, fit.parameters.clone());
        let mut outer: Option<f64> = None;
        let mut distance = half / 32.0;
        let mut last = None;
        for _ in 0..200 {
            let value = centre + side * distance;
            let capped = if side * (value - edge) >= 0.0 { edge } else { value };
            let mut near = inner.2.clone();
            for (&own, d) in fit.free.iter().zip(&drift) {
                near[own] += d * (capped - near[k]);
            }
            near[k] = capped;
            let there = self.hold(k, capped, &near).or_else(|| self.hold(k, capped, &inner.2));
            let at = side * (capped - centre);
            match there {
                Some((point, sse, slope)) => {
                    let up = (sse - base).to_f64().max(0.0).sqrt();
                    if (up - root).abs() <= 1e-7 * root {
                        last = Some(point);
                        break;
                    }
                    // How fast the root of the rise grows with the distance.
                    let speed = -side * slope / up;
                    let guess = at + (root - up) / speed;
                    if up < root {
                        if capped == edge {
                            return None;
                        }
                        let most = 2.0 * at;
                        let step = at + 0.25 * root / speed;
                        inner = (at, up, point);
                        distance = match outer {
                            Some(out) if guess > at && guess < out => guess,
                            Some(out) => 0.5 * (at + out),
                            None if step > at => step.min(guess).min(most),
                            None => most,
                        };
                    } else {
                        outer = Some(at);
                        distance = if guess > inner.0 && guess < at { guess } else { 0.5 * (inner.0 + at) };
                        last = Some(point);
                    }
                }
                None => {
                    // Past where the curve has values.
                    outer = Some(at);
                    distance = 0.5 * (inner.0 + at);
                    last = None;
                }
            }
            if outer.is_some_and(|out| out - inner.0 <= 1e-12 * (out + centre.abs())) {
                break;
            }
            if !distance.is_finite() || distance > 1e6 * (half + centre.abs()) {
                return None;
            }
        }
        let point = last?;
        self.settle_limit(k, &point, target, half).filter(|&v| inside(v))
    }

    /// Venzon and Moolgavkar's equations, solved by Newton's method from a point near the limit:
    /// the sum of squares at its target and flat in every other parameter.
    fn settle_limit(&self, k: usize, near: &[f64], target: Dd, half: f64) -> Option<f64> {
        let mut theta: Vec<Dd> = near.iter().map(|&v| Dd::new(v)).collect();
        let rounded = |theta: &[Dd]| -> Vec<f64> { theta.iter().map(|v| v.to_f64()).collect() };
        let mut bends: Option<Vec<Vec<f64>>> = None;
        let mut before = f64::INFINITY;
        for _ in 0..40 {
            // Over many rows the second derivatives near the limit serve for every step.
            let order = if self.wide() || bends.is_none() { Order::Hessian } else { Order::Gradient };
            let mut now = self.sums(&theta, order)?;
            match &bends {
                Some(own) if order == Order::Gradient => now.s = own.clone(),
                _ => bends = Some(now.s.clone()),
            }
            let others: Vec<usize> = self.moving(&rounded(&theta), &now.g).into_iter().filter(|&j| j != k).collect();
            // The step of θₖ and, for each unit of it, the others': H₋ₖδ₋ₖ = g₋ₖ − H₋ₖₖδₖ, and
            // 2gᵀδ = SSE − target.
            let h = self.curvature(&now, &(0..self.p()).collect::<Vec<_>>());
            let block = part(&h, &others);
            let (rest, coupled) = if others.is_empty() {
                (Vec::new(), Vec::new())
            } else {
                let g = entries(&now.g, &others);
                let cross: Vec<Dd> = others.iter().map(|&j| h[j][k]).collect();
                (solve(&block, &g, 0.0)?.0, solve(&block, &cross, 0.0)?.0)
            };
            let g = entries(&now.g, &others);
            let slope = now.g[k] - dot(&g, &coupled);
            let want = (now.sse - target).scale(-1) - dot(&g, &rest);
            let own = want / slope;
            if !own.is_finite() || own.abs().hi > half {
                return None;
            }
            theta[k] = theta[k] + own;
            for ((&j, r), c) in others.iter().zip(&rest).zip(&coupled) {
                theta[j] = theta[j] + *r - *c * own;
            }
            let size = own.abs().hi;
            if size <= 1e-18 * theta[k].abs().hi || (size <= 1e-13 * half && size >= 0.5 * before) {
                break;
            }
            before = size;
        }
        Some(theta[k].to_f64())
    }

    /// Fits the curve's linear parameters (`linear`) by least squares with the others as they
    /// are; the starting values unchanged where that cannot be done.
    pub fn settle_linear(&self, start: &[f64], linear: &[bool]) -> Option<Search> {
        let own: Vec<usize> = (0..self.p()).filter(|&k| linear[k] && !self.locked(k)).collect();
        let mut theta = start.to_vec();
        self.clip(&mut theta);
        let point: Vec<Dd> = theta.iter().map(|&v| Dd::new(v)).collect();
        let now = self.moments::<f64>(&point, Order::Gradient)?;
        if own.is_empty() {
            return Some(Search { parameters: theta, sse: now.sse.to_f64(), iterations: 0 });
        }
        let (step, _) = solve(&part(&now.a, &own), &entries(&now.g, &own), ALIAS_TOLERANCE * ALIAS_TOLERANCE)?;
        for (&k, v) in own.iter().zip(&step) {
            theta[k] += v.to_f64();
        }
        self.clip(&mut theta);
        let point: Vec<Dd> = theta.iter().map(|&v| Dd::new(v)).collect();
        let now = self.moments::<f64>(&point, Order::Value)?;
        Some(Search { parameters: theta, sse: now.sse.to_f64(), iterations: 0 })
    }

    /// The least squares from these starting values: by the algorithm asked for, else by the
    /// other, else with the parameters that enter linearly fitted first, else from each of
    /// `others`. The first that ends at a minimum is it.
    pub fn fit(&self, start: &[f64], algorithm: Algorithm, others: &[Vec<f64>]) -> Result<(CurveFit, usize, Route), FitProblem> {
        // A search may take thousands of steps along a curved valley when each is quick.
        let most = (2_000_000 / (self.rows.len().min(SAMPLE) * (self.p() + 1)).max(1)).clamp(300, 20_000);
        let second = match algorithm {
            Algorithm::GaussNewton => Algorithm::LevenbergMarquardt,
            Algorithm::LevenbergMarquardt => Algorithm::GaussNewton,
        };
        let mut problem = FitProblem::Undefined;
        let mut iterations = 0;
        let linear = self.expression.linear_parameters();
        let some = linear.iter().any(|&own| own);
        let mut attempt = |point: &[f64], algorithm, route| -> Option<(CurveFit, usize, Route)> {
            let projected = (some && matches!(route, Route::Linear | Route::Own)).then_some(&linear[..]);
            let end = self.search_all(point, algorithm, projected, DAMPING, most)?;
            iterations += end.iterations;
            match self.finish(&end.parameters) {
                Ok(fit) => Some((fit, iterations, route)),
                Err(why) => {
                    // That the data cannot tell parameters apart says more than that a search
                    // did not settle.
                    if !matches!(problem, FitProblem::Aliased(_)) {
                        problem = why;
                    }
                    None
                }
            }
        };
        if let Some(found) = attempt(start, algorithm, Route::Start).or_else(|| attempt(start, second, Route::Other)) {
            return Ok(found);
        }
        if some {
            let found = attempt(start, Algorithm::LevenbergMarquardt, Route::Linear)
                .or_else(|| attempt(start, Algorithm::GaussNewton, Route::Linear));
            if let Some(found) = found {
                return Ok(found);
            }
        }
        for point in others {
            if let Some(found) = attempt(point, Algorithm::LevenbergMarquardt, Route::Own) {
                return Ok(found);
            }
        }
        Err(problem)
    }
}
