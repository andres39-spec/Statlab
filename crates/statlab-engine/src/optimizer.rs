//! Stat › Regression › Response optimizer (P6): the settings of the predictors that best meet a
//! goal for each of one or more responses, by Derringer and Suich's desirability (Journal of
//! Quality Technology 12, 1980), as common quality software's help describes it:
//!
//! - Each response is fitted by least squares on the same terms (`fit_regression`), its continuous
//!   predictors coded to [−1, 1] over the data's range, u = (x − m)/h with m the middle of the
//!   range and h half its width; a model's equation at each combination of the categorical
//!   predictors' levels is then a quadratic ŷ = c + bᵀu + uᵀQu.
//! - Each response's desirability d: to maximize, 0 at or below its lower limit L, 1 at or above
//!   its target T and ((ŷ − L)/(T − L))ʳ between; to minimize, 1 at or below T, 0 at or above its
//!   upper limit U and ((U − ŷ)/(U − T))ʳ between; to hit a target, the rising side below T and
//!   the falling side above it; r is the response's weight (0.1 to 10).
//! - The composite desirability D = (Π dᵢ^wᵢ)^(1/Σwᵢ), wᵢ each response's importance (0.1 to 10),
//!   0 when any dᵢ is 0.
//! - The search, within the data's range of each continuous predictor and over every combination
//!   of the categorical predictors' levels: D on a grid of g points a predictor (the most up to
//!   101 with g^k ≤ 20,000, at least 2); from each combination's best three local maxima of the
//!   grid (by their neighbors along each axis), the 20 best overall, Nelder and Mead's simplex
//!   (reflection 1, expansion 2, contractions and shrink ½, each point held inside the range) from
//!   a simplex of one grid step, then again from its best point with a step of at most 10⁻³; and
//!   then, at the point it ends on, the exact optimum of the pieces active there: Newton's method
//!   on the conditions of Karush, Kuhn and Tucker for Σ wᵢ ln dᵢ over the responses strictly
//!   between their limits, with each response at its target (where d has a corner) and each
//!   predictor at an end of its range held there, kept when every condition checks and D is no
//!   lower. The best point found is the solution; it is unique when that last step solved a
//!   nonsingular system, else (a flat optimum, every response fully met) one of many.
//! - When no point of the grid has D above 0, the search maximizes the mean of the dᵢ weighed by
//!   their importance instead, and says that no setting meets every goal.
//! - At the solution, each response's fit with its standard error, confidence and prediction
//!   intervals (`fit_regression`'s predictions); each continuous predictor's curves of the fits,
//!   the dᵢ and D across its range with the others held at the solution; and D at each level of
//!   each categorical predictor.
//!
//! The Show-code Python (statlab-report's `scripts/optimizer.rs`) fits the models exactly in
//! fractions and searches the same way, and scripts/references/responseOptimizer.py finds each
//! optimum independently, by a finer grid and its own Newton steps in mpmath.

use serde::{Deserialize, Serialize};

use crate::EngineError;
use crate::fit_regression::{Categorical, FitRegressionInput, FitRegressionOutput, Predict, fit_regression};

/// The most responses, continuous predictors and combinations of the categorical predictors' levels.
pub const MOST_RESPONSES: usize = 25;
pub const MOST_CONTINUOUS: usize = 10;
pub const MOST_COMBINATIONS: usize = 64;
/// The most points of the grid for one combination, and the most a predictor.
const GRID_POINTS: usize = 20_000;
const GRID_MOST: usize = 101;
/// Grid maxima searched from each combination, and in all.
const STARTS_EACH: usize = 3;
const STARTS: usize = 20;
/// How near (as a share of a response's span, or of a predictor's coded range) a point counts as
/// at a corner of its desirability or an end of its range.
const NEAR: f64 = 1e-7;
/// The points of each curve across a predictor's range.
const CURVE_POINTS: usize = 41;

/// A response and its goal.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Goal {
    pub y: Vec<f64>,
    /// "maximize", "minimize" or "target".
    pub goal: String,
    #[serde(default)]
    pub lower: Option<f64>,
    pub target: f64,
    #[serde(default)]
    pub upper: Option<f64>,
    /// The shape r of the desirability between the limits.
    #[serde(default = "one")]
    pub weight: f64,
    /// How much the response counts in the composite.
    #[serde(default = "one")]
    pub importance: f64,
}

fn one() -> f64 {
    1.0
}

fn default_level() -> f64 {
    0.95
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct OptimizerInput {
    pub responses: Vec<Goal>,
    #[serde(default)]
    pub continuous: Vec<Vec<f64>>,
    #[serde(default)]
    pub categorical: Vec<Categorical>,
    /// The terms of every response's model, as Fit regression model takes them.
    pub terms: Vec<Vec<usize>>,
    #[serde(default)]
    pub rows: Vec<usize>,
    /// The confidence level of the intervals at the solution.
    #[serde(default = "default_level")]
    pub level: f64,
}

/// A response at the solution: its model's summary, its fit with the intervals, and its
/// desirability.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResponseOptimum {
    pub n: usize,
    pub s: Option<f64>,
    pub r_squared: Option<f64>,
    pub r_squared_adj: Option<f64>,
    pub r_squared_pred: Option<f64>,
    pub fit: Option<f64>,
    pub se: Option<f64>,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub pi_lower: Option<f64>,
    pub pi_upper: Option<f64>,
    pub desirability: f64,
}

/// A continuous predictor's curves across its range, the others held at the solution: its values,
/// each response's fit and desirability, and the composite.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Curves {
    pub xs: Vec<f64>,
    pub fits: Vec<Vec<f64>>,
    pub desirabilities: Vec<Vec<f64>>,
    pub composite: Vec<f64>,
}

/// A categorical predictor at each of its levels, the others held at the solution: each
/// response's fit and the composite.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Levels {
    pub fits: Vec<Vec<f64>>,
    pub composite: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimizerOutput {
    /// Each continuous predictor's setting and its range in the data.
    pub settings: Vec<f64>,
    pub low: Vec<f64>,
    pub high: Vec<f64>,
    /// Each categorical predictor's level at the solution.
    pub levels: Vec<usize>,
    pub composite: f64,
    /// Whether some setting gives every response a desirability above 0.
    pub met: bool,
    /// Whether the solution is the only best point.
    pub unique: bool,
    pub responses: Vec<ResponseOptimum>,
    pub curves: Vec<Curves>,
    pub categories: Vec<Levels>,
}

/// A model's equation at one combination of the levels: ŷ = c + bᵀu + uᵀQu, Q symmetric.
#[derive(Clone)]
struct Quadratic {
    c: f64,
    b: Vec<f64>,
    q: Vec<Vec<f64>>,
}

impl Quadratic {
    fn value(&self, u: &[f64]) -> f64 {
        let mut total = self.c;
        for j in 0..u.len() {
            let mut inner = self.b[j];
            for (q, ul) in self.q[j].iter().zip(u) {
                inner += q * ul;
            }
            total += u[j] * inner;
        }
        total
    }

    fn gradient(&self, u: &[f64]) -> Vec<f64> {
        (0..u.len())
            .map(|j| {
                let mut g = self.b[j];
                for (q, ul) in self.q[j].iter().zip(u) {
                    g += 2.0 * q * ul;
                }
                g
            })
            .collect()
    }
}

/// A response's goal as the desirability reads it.
#[derive(Clone, Copy)]
struct Want {
    kind: Kind,
    lower: f64,
    target: f64,
    upper: f64,
    weight: f64,
    importance: f64,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Maximize,
    Minimize,
    Target,
}

impl Want {
    /// d at a fit, and the logarithm of the ratio it raises to its weight (none at 0 or 1).
    fn desirability(&self, y: f64) -> f64 {
        let (lower, target, upper, r) = (self.lower, self.target, self.upper, self.weight);
        let rising = |y: f64| if y <= lower { 0.0 } else { ((y - lower) / (target - lower)).powf(r) };
        let falling = |y: f64| if y >= upper { 0.0 } else { ((upper - y) / (upper - target)).powf(r) };
        if y.is_nan() {
            return 0.0;
        }
        match self.kind {
            Kind::Maximize => {
                if y >= target {
                    1.0
                } else {
                    rising(y)
                }
            }
            Kind::Minimize => {
                if y <= target {
                    1.0
                } else {
                    falling(y)
                }
            }
            Kind::Target => {
                if y == target {
                    1.0
                } else if y < target {
                    rising(y)
                } else {
                    falling(y)
                }
            }
        }
    }

    /// How far a fit is inside the limits, as a share of the way to the target (at most 1): d is
    /// this share raised to the weight, so it is above 0 exactly where the margin is.
    fn margin(&self, y: f64) -> f64 {
        let rising = (y - self.lower) / (self.target - self.lower);
        let falling = (self.upper - y) / (self.upper - self.target);
        let m = match self.kind {
            Kind::Maximize => rising,
            Kind::Minimize => falling,
            Kind::Target => rising.min(falling),
        };
        if m.is_nan() { f64::NEG_INFINITY } else { m.min(1.0) }
    }

    /// The width of the side of the target a fit is on, for telling a corner by.
    fn span(&self) -> f64 {
        match self.kind {
            Kind::Maximize => self.target - self.lower,
            Kind::Minimize => self.upper - self.target,
            Kind::Target => (self.target - self.lower).max(self.upper - self.target),
        }
    }
}

/// D from the dᵢ: (Π dᵢ^wᵢ)^(1/Σwᵢ), as exp(Σ wᵢ ln dᵢ / Σwᵢ).
fn composite(ds: &[f64], wants: &[Want]) -> f64 {
    if ds.iter().any(|&d| d <= 0.0) {
        return 0.0;
    }
    let total: f64 = wants.iter().map(|w| w.importance).sum();
    let mut log = 0.0;
    for (d, want) in ds.iter().zip(wants) {
        log += want.importance * d.ln();
    }
    (log / total).exp()
}

/// The mean of the dᵢ weighed by their importance, the score when no point has D above 0.
fn mean_desirability(ds: &[f64], wants: &[Want]) -> f64 {
    let total: f64 = wants.iter().map(|w| w.importance).sum();
    let mut sum = 0.0;
    for (d, want) in ds.iter().zip(wants) {
        sum += want.importance * d;
    }
    sum / total
}

/// What the search maximizes: D; the smallest margin, while looking for a setting where every d
/// is above 0; or the mean of the dᵢ, when there is none.
#[derive(Clone, Copy, PartialEq)]
enum Objective {
    Composite,
    Margin,
    Mean,
}

/// What the search maximizes at one combination.
struct Problem<'a> {
    models: Vec<&'a Quadratic>,
    wants: &'a [Want],
    objective: Objective,
}

impl Problem<'_> {
    fn fits(&self, u: &[f64]) -> Vec<f64> {
        self.models.iter().map(|m| m.value(u)).collect()
    }

    fn desirabilities(&self, u: &[f64]) -> Vec<f64> {
        self.models.iter().zip(self.wants).map(|(m, w)| w.desirability(m.value(u))).collect()
    }

    fn score(&self, u: &[f64]) -> f64 {
        match self.objective {
            Objective::Composite => composite(&self.desirabilities(u), self.wants),
            Objective::Mean => mean_desirability(&self.desirabilities(u), self.wants),
            Objective::Margin => self.models.iter().zip(self.wants).map(|(m, w)| w.margin(m.value(u))).fold(f64::INFINITY, f64::min),
        }
    }
}

fn clamp(u: &mut [f64]) {
    for v in u {
        *v = v.clamp(-1.0, 1.0);
    }
}

/// Nelder and Mead's simplex, maximizing `score` inside the cube [−1, 1]^k from `start` with a
/// first step `h` along each axis (inward at an end of the range).
fn nelder_mead(problem: &Problem, start: &[f64], h: f64) -> (Vec<f64>, f64) {
    let k = start.len();
    let f = |u: &[f64]| -problem.score(u);
    let mut vertices: Vec<Vec<f64>> = vec![start.to_vec()];
    for j in 0..k {
        let mut v = start.to_vec();
        v[j] = if v[j] + h <= 1.0 { v[j] + h } else { v[j] - h };
        clamp(&mut v);
        vertices.push(v);
    }
    let mut values: Vec<f64> = vertices.iter().map(|v| f(v)).collect();
    let most = 2000 + 500 * k;
    for _ in 0..most {
        let mut order: Vec<usize> = (0..=k).collect();
        order.sort_by(|&a, &b| values[a].partial_cmp(&values[b]).unwrap_or(std::cmp::Ordering::Equal));
        vertices = order.iter().map(|&i| vertices[i].clone()).collect();
        values = order.iter().map(|&i| values[i]).collect();
        let diameter = vertices[1..].iter().flat_map(|v| v.iter().zip(&vertices[0]).map(|(a, b)| (a - b).abs())).fold(0.0, f64::max);
        if diameter <= 1e-11 {
            break;
        }
        let mut centroid = vec![0.0; k];
        for v in &vertices[..k] {
            for (c, x) in centroid.iter_mut().zip(v) {
                *c += x;
            }
        }
        for c in &mut centroid {
            *c /= k as f64;
        }
        let worst = vertices[k].clone();
        let toward = |t: f64| {
            let mut p: Vec<f64> = centroid.iter().zip(&worst).map(|(c, w)| c + t * (c - w)).collect();
            clamp(&mut p);
            p
        };
        let reflected = toward(1.0);
        let fr = f(&reflected);
        let mut replace = None;
        if fr < values[0] {
            let expanded = toward(2.0);
            let fe = f(&expanded);
            replace = Some(if fe < fr { (expanded, fe) } else { (reflected, fr) });
        } else if fr < values[k - 1] {
            replace = Some((reflected, fr));
        } else if fr < values[k] {
            let outside = toward(0.5);
            let fo = f(&outside);
            if fo <= fr {
                replace = Some((outside, fo));
            }
        } else {
            let inside = toward(-0.5);
            let fi = f(&inside);
            if fi < values[k] {
                replace = Some((inside, fi));
            }
        }
        match replace {
            Some((point, value)) => {
                vertices[k] = point;
                values[k] = value;
            }
            None => {
                for i in 1..=k {
                    let mut v: Vec<f64> = vertices[0].iter().zip(&vertices[i]).map(|(b, x)| b + 0.5 * (x - b)).collect();
                    clamp(&mut v);
                    values[i] = f(&v);
                    vertices[i] = v;
                }
            }
        }
    }
    let best = (0..=k).fold(0, |best, i| if values[i] < values[best] { i } else { best });
    (vertices[best].clone(), -values[best])
}

/// Solve a·x = b by Gaussian elimination with partial pivoting; none when a pivot is below 10⁻¹³
/// of the matrix's largest entry.
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    let scale = a.iter().flatten().fold(0.0_f64, |m, v| m.max(v.abs()));
    if !(scale > 0.0 && scale.is_finite()) {
        return None;
    }
    for col in 0..n {
        let pivot = (col..n).fold(col, |p, r| if a[r][col].abs() > a[p][col].abs() { r } else { p });
        if a[pivot][col].abs() <= 1e-13 * scale {
            return None;
        }
        a.swap(col, pivot);
        b.swap(col, pivot);
        for r in col + 1..n {
            let factor = a[r][col] / a[col][col];
            if factor != 0.0 {
                let (above, below) = a.split_at_mut(r);
                for (x, p) in below[0][col..n].iter_mut().zip(&above[col][col..n]) {
                    *x -= factor * p;
                }
                b[r] -= factor * b[col];
            }
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut s = b[i];
        for j in i + 1..n {
            s -= a[i][j] * x[j];
        }
        x[i] = s / a[i][i];
    }
    Some(x)
}

/// How a response stands at a point: strictly between its limits on the rising or the falling
/// side, at its target's corner, or fully met beyond it.
#[derive(Clone, Copy, PartialEq)]
enum Piece {
    Rising,
    Falling,
    Corner,
    Met,
    Zero,
}

fn piece(want: &Want, y: f64) -> Piece {
    if (y - want.target).abs() <= NEAR * want.span() {
        return Piece::Corner;
    }
    let d = want.desirability(y);
    if d <= 0.0 {
        return Piece::Zero;
    }
    if d >= 1.0 {
        return Piece::Met;
    }
    if y < want.target { Piece::Rising } else { Piece::Falling }
}

/// The exact optimum of the pieces active at `u`: Newton's method on the conditions of Karush,
/// Kuhn and Tucker for Σ wᵢ ln dᵢ, each response at a corner held at its target and each predictor
/// at an end of its range held there. None when the system is singular, the steps leave the
/// pieces, or a condition fails.
fn polish(problem: &Problem, u: &[f64]) -> Option<Vec<f64>> {
    let k = u.len();
    let fits = problem.fits(u);
    let pieces: Vec<Piece> = problem.wants.iter().zip(&fits).map(|(w, &y)| piece(w, y)).collect();
    if pieces.contains(&Piece::Zero) {
        return None;
    }
    let fixed: Vec<Option<f64>> = u
        .iter()
        .map(|&v| {
            if v >= 1.0 - NEAR {
                Some(1.0)
            } else if v <= -1.0 + NEAR {
                Some(-1.0)
            } else {
                None
            }
        })
        .collect();
    let free: Vec<usize> = (0..k).filter(|&j| fixed[j].is_none()).collect();
    let corners: Vec<usize> = (0..pieces.len()).filter(|&i| pieces[i] == Piece::Corner).collect();
    let mut x: Vec<f64> = u.iter().zip(&fixed).map(|(&v, f)| f.unwrap_or(v)).collect();
    let (nf, nc) = (free.len(), corners.len());
    if nc > nf {
        return None;
    }
    let mut lambda = vec![0.0; nc];
    let mut previous = f64::INFINITY;
    let mut settled = nf == 0;
    for _ in 0..100 {
        if settled {
            break;
        }
        // The gradient and Hessian of the objective on the free predictors.
        let mut grad = vec![0.0; nf];
        let mut hess = vec![vec![0.0; nf]; nf];
        for (i, (model, want)) in problem.models.iter().zip(problem.wants).enumerate() {
            let (slope, curve) = match pieces[i] {
                Piece::Rising => {
                    let gap = model.value(&x) - want.lower;
                    (want.importance * want.weight / gap, -want.importance * want.weight / (gap * gap))
                }
                Piece::Falling => {
                    let gap = want.upper - model.value(&x);
                    (-want.importance * want.weight / gap, -want.importance * want.weight / (gap * gap))
                }
                _ => continue,
            };
            let g = model.gradient(&x);
            for (a, &ja) in free.iter().enumerate() {
                grad[a] += slope * g[ja];
                for (b, &jb) in free.iter().enumerate() {
                    hess[a][b] += curve * g[ja] * g[jb] + slope * 2.0 * model.q[ja][jb];
                }
            }
        }
        // The corners: ŷⱼ − Tⱼ = 0, with their multipliers.
        let mut system = vec![vec![0.0; nf + nc]; nf + nc];
        let mut rhs = vec![0.0; nf + nc];
        for a in 0..nf {
            rhs[a] = -grad[a];
            for b in 0..nf {
                system[a][b] = hess[a][b];
            }
        }
        for (c, &i) in corners.iter().enumerate() {
            let model = problem.models[i];
            let g = model.gradient(&x);
            for (a, &ja) in free.iter().enumerate() {
                rhs[a] += lambda[c] * g[ja];
                for (b, &jb) in free.iter().enumerate() {
                    system[a][b] -= lambda[c] * 2.0 * model.q[ja][jb];
                }
                system[a][nf + c] = -g[ja];
                system[nf + c][a] = g[ja];
            }
            rhs[nf + c] = -(model.value(&x) - problem.wants[i].target);
        }
        let step = solve(system, rhs)?;
        let size = step[..nf].iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        for (a, &j) in free.iter().enumerate() {
            x[j] += step[a];
        }
        for c in 0..nc {
            lambda[c] += step[nf + c];
        }
        if !x.iter().all(|v| v.is_finite()) {
            return None;
        }
        if size <= 4.0 * f64::EPSILON || (size >= previous && previous <= 1e-10) {
            settled = true;
        }
        previous = size;
    }
    if !settled || x.iter().any(|v| v.abs() > 1.0 + 1e-12) {
        return None;
    }
    clamp(&mut x);
    // Every response still on its piece, and every multiplier and held end on the right side.
    let fits = problem.fits(&x);
    for (i, (want, &y)) in problem.wants.iter().zip(&fits).enumerate() {
        let now = piece(want, y);
        if now != pieces[i] {
            return None;
        }
    }
    for (c, &i) in corners.iter().enumerate() {
        let want = &problem.wants[i];
        let (low, high) = match want.kind {
            Kind::Maximize => (-want.importance * want.weight / (want.target - want.lower), 0.0),
            Kind::Minimize => (0.0, want.importance * want.weight / (want.upper - want.target)),
            Kind::Target => {
                (-want.importance * want.weight / (want.target - want.lower), want.importance * want.weight / (want.upper - want.target))
            }
        };
        let slack = 1e-9 * (low.abs() + high.abs());
        if lambda[c] < low - slack || lambda[c] > high + slack {
            return None;
        }
    }
    // At each held end, the objective would not rise by moving inward.
    let mut grad = vec![0.0; k];
    for (i, (model, want)) in problem.models.iter().zip(problem.wants).enumerate() {
        let slope = match pieces[i] {
            Piece::Rising => want.importance * want.weight / (model.value(&x) - want.lower),
            Piece::Falling => -want.importance * want.weight / (want.upper - model.value(&x)),
            Piece::Corner => -lambda[corners.iter().position(|&c| c == i).unwrap_or(0)],
            _ => continue,
        };
        for (g, v) in grad.iter_mut().zip(model.gradient(&x)) {
            *g += slope * v;
        }
    }
    let largest = grad.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    for j in 0..k {
        if let Some(end) = fixed[j]
            && grad[j] * end < -1e-9 * largest.max(f64::MIN_POSITIVE)
        {
            return None;
        }
    }
    Some(x)
}

/// The grid's values along a predictor.
fn grid_size(k: usize) -> usize {
    let mut g = GRID_MOST;
    while g > 2 && g.checked_pow(k as u32).is_none_or(|n| n > GRID_POINTS) {
        g -= 1;
    }
    g
}

/// The grid point of an index, the first predictor varying slowest.
fn grid_point(mut index: usize, k: usize, g: usize) -> Vec<f64> {
    let mut u = vec![0.0; k];
    for j in (0..k).rev() {
        let i = index % g;
        index /= g;
        u[j] = -1.0 + 2.0 * i as f64 / (g - 1) as f64;
    }
    u
}

fn check(input: &OptimizerInput) -> Result<Vec<Want>, EngineError> {
    if input.responses.is_empty() {
        return Err(EngineError::new("Choose at least one response."));
    }
    if input.responses.len() > MOST_RESPONSES {
        return Err(EngineError::new(format!("The optimizer takes at most {MOST_RESPONSES} responses.")));
    }
    if input.continuous.is_empty() && input.categorical.is_empty() {
        return Err(EngineError::new("Choose at least one predictor."));
    }
    if input.continuous.len() > MOST_CONTINUOUS {
        return Err(EngineError::new(format!("The optimizer takes at most {MOST_CONTINUOUS} continuous predictors.")));
    }
    let combinations = input.categorical.iter().try_fold(1_usize, |acc, cat| acc.checked_mul(cat.levels.len()));
    if combinations.is_none_or(|c| c > MOST_COMBINATIONS) {
        return Err(EngineError::new(format!(
            "The categorical predictors may have at most {MOST_COMBINATIONS} combinations of their levels."
        )));
    }
    if input.terms.iter().any(|term| term.iter().filter(|&&f| f < input.continuous.len()).count() > 2) {
        return Err(EngineError::new("Each term may hold at most two continuous predictors."));
    }
    // A predictor in no term would leave its setting or level to chance.
    if (0..input.continuous.len() + input.categorical.len()).any(|f| !input.terms.iter().any(|term| term.contains(&f))) {
        return Err(EngineError::new("Each predictor must be in a term of the model."));
    }
    if !(input.level > 0.0 && input.level < 1.0) {
        return Err(EngineError::new("The confidence level must be between 0 and 100."));
    }
    for column in &input.continuous {
        if column.iter().any(|v| !v.is_finite()) {
            return Err(EngineError::new("The predictors must be numbers."));
        }
        let low = column.iter().copied().fold(f64::INFINITY, f64::min);
        let high = column.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if high.partial_cmp(&low) != Some(std::cmp::Ordering::Greater) || !(high - low).is_finite() {
            return Err(EngineError::new("Each continuous predictor must take at least two values, within the doubles' range."));
        }
    }
    input
        .responses
        .iter()
        .map(|r| {
            let kind = match r.goal.as_str() {
                "maximize" => Kind::Maximize,
                "minimize" => Kind::Minimize,
                "target" => Kind::Target,
                _ => return Err(EngineError::new("A goal must be to maximize, minimize or hit a target.")),
            };
            let lower = r.lower.unwrap_or(f64::NEG_INFINITY);
            let upper = r.upper.unwrap_or(f64::INFINITY);
            let ok = r.target.is_finite()
                && match kind {
                    Kind::Maximize => lower.is_finite() && lower < r.target,
                    Kind::Minimize => upper.is_finite() && r.target < upper,
                    Kind::Target => lower.is_finite() && upper.is_finite() && lower < r.target && r.target < upper,
                };
            if !ok {
                return Err(EngineError::new(
                    "Each goal needs its limits in order: lower below the target to maximize, the target below upper to minimize, and both for a target.",
                ));
            }
            if !(0.1..=10.0).contains(&r.weight) || !(0.1..=10.0).contains(&r.importance) {
                return Err(EngineError::new("Each weight and importance must be from 0.1 to 10."));
            }
            Ok(Want { kind, lower, target: r.target, upper, weight: r.weight, importance: r.importance })
        })
        .collect()
}

/// A model's quadratic at each combination of the levels of every categorical predictor (`counts`
/// levels each), from its equations in coded units; a predictor the model leaves out has none of
/// its own, so each combination takes the equation that agrees with it on those the model holds.
fn quadratics(output: &FitRegressionOutput, k: usize, counts: &[usize]) -> Result<Vec<Quadratic>, EngineError> {
    let combinations: usize = counts.iter().product();
    (0..combinations)
        .map(|combo| {
            let mut levels = vec![0; counts.len()];
            let mut rest = combo;
            for (f, &count) in counts.iter().enumerate().rev() {
                levels[f] = rest % count;
                rest /= count;
            }
            let equation = output
                .equations
                .iter()
                .find(|equation| equation.levels.iter().zip(&levels).all(|(at, &l)| at.is_none_or(|at| at == l)))
                .ok_or_else(|| EngineError::new("A model has too many combinations of its groups to optimize."))?;
            let mut quad = Quadratic { c: 0.0, b: vec![0.0; k], q: vec![vec![0.0; k]; k] };
            for term in &equation.terms {
                let Some(coef) = term.coef else {
                    return Err(EngineError::new("A model's coefficients are too large to optimize."));
                };
                match term.monomial.as_slice() {
                    [] => quad.c += coef,
                    [j] => quad.b[*j] += coef,
                    [j, l] if j == l => quad.q[*j][*j] += coef,
                    [j, l] => {
                        quad.q[*j][*l] += coef / 2.0;
                        quad.q[*l][*j] += coef / 2.0;
                    }
                    _ => return Err(EngineError::new("Each term may hold at most two continuous predictors.")),
                }
            }
            Ok(quad)
        })
        .collect()
}

pub fn response_optimizer(input: &OptimizerInput) -> Result<OptimizerOutput, EngineError> {
    let wants = check(input)?;
    let k = input.continuous.len();
    let low: Vec<f64> = input.continuous.iter().map(|c| c.iter().copied().fold(f64::INFINITY, f64::min)).collect();
    let high: Vec<f64> = input.continuous.iter().map(|c| c.iter().copied().fold(f64::NEG_INFINITY, f64::max)).collect();
    let middle: Vec<f64> = low.iter().zip(&high).map(|(l, h)| l + (h - l) / 2.0).collect();
    let half: Vec<f64> = low.iter().zip(&high).map(|(l, h)| (h - l) / 2.0).collect();
    let coded: Vec<Vec<f64>> =
        input.continuous.iter().enumerate().map(|(j, column)| column.iter().map(|x| (x - middle[j]) / half[j]).collect()).collect();
    let natural = |j: usize, u: f64| {
        if u == -1.0 {
            low[j]
        } else if u == 1.0 {
            high[j]
        } else {
            middle[j] + half[j] * u
        }
    };
    let fit_input = |y: &[f64], predict: Option<Predict>| FitRegressionInput {
        y: y.to_vec(),
        continuous: coded.clone(),
        categorical: input.categorical.clone(),
        terms: input.terms.clone(),
        weights: None,
        rows: input.rows.clone(),
        selection: None,
        predict,
        level: input.level,
        effects: false,
        means: false,
        comparisons: false,
    };
    let counts: Vec<usize> = input.categorical.iter().map(|c| c.levels.len()).collect();
    let mut models: Vec<Vec<Quadratic>> = Vec::new();
    for response in &input.responses {
        let output = fit_regression(&fit_input(&response.y, None))?;
        models.push(quadratics(&output, k, &counts)?);
    }
    let combinations: usize = counts.iter().product();
    let levels_of = |combo: usize| {
        let mut levels = vec![0; counts.len()];
        let mut rest = combo;
        for (f, &count) in counts.iter().enumerate().rev() {
            levels[f] = rest % count;
            rest /= count;
        }
        levels
    };
    let problem =
        |combo: usize, objective: Objective| Problem { models: models.iter().map(|m| &m[combo]).collect(), wants: &wants, objective };

    // The grid's scores at each combination by an objective.
    let g = grid_size(k);
    let points = if k == 0 { 1 } else { g.pow(k as u32) };
    let grid = |objective: Objective| -> Vec<Vec<f64>> {
        (0..combinations)
            .map(|combo| {
                let p = problem(combo, objective);
                (0..points).map(|i| p.score(&grid_point(i, k, g))).collect()
            })
            .collect()
    };
    // Each combination's best local maxima of the grid, and the best of them all.
    let maxima = |scores: &[Vec<f64>]| -> Vec<(usize, Vec<f64>)> {
        let mut starts: Vec<(f64, usize, usize)> = Vec::new();
        for (combo, score) in scores.iter().enumerate() {
            let mut local_maxima: Vec<(f64, usize)> = Vec::new();
            for i in 0..points {
                let mut stride = 1;
                let mut local = true;
                for _ in 0..k {
                    let place = (i / stride) % g;
                    if (place > 0 && score[i - stride] > score[i]) || (place + 1 < g && score[i + stride] > score[i]) {
                        local = false;
                        break;
                    }
                    stride *= g;
                }
                if local {
                    local_maxima.push((score[i], i));
                }
            }
            local_maxima.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
            starts.extend(local_maxima.into_iter().take(STARTS_EACH).map(|(s, i)| (s, combo, i)));
        }
        starts.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        starts.truncate(STARTS);
        starts.into_iter().map(|(_, combo, i)| (combo, grid_point(i, k, g))).collect()
    };
    let step = if g > 1 { 2.0 / (g - 1) as f64 } else { 1.0 };
    let climb = |p: &Problem, start: &[f64]| -> (Vec<f64>, f64) {
        let (u1, _) = nelder_mead(p, start, step);
        nelder_mead(p, &u1, step.min(1e-3))
    };

    // Where some point of the grid has D above 0, the search starts there. Where none has, a goal
    // may still be met in a band narrower than the grid's step: the search climbs the smallest
    // margin from the grid's best points, and starts from each setting it finds inside every limit.
    let mut objective = Objective::Composite;
    let scores = grid(Objective::Composite);
    let mut starts = if scores.iter().flatten().any(|&s| s > 0.0) { maxima(&scores) } else { Vec::new() };
    if starts.is_empty() {
        if k > 0 {
            for (combo, start) in maxima(&grid(Objective::Margin)) {
                let (u, margin) = climb(&problem(combo, Objective::Margin), &start);
                if margin > 0.0 && problem(combo, Objective::Composite).score(&u) > 0.0 {
                    starts.push((combo, u));
                }
            }
        }
        if starts.is_empty() {
            // No setting meets every goal: the mean of the desirabilities, weighed by importance.
            objective = Objective::Mean;
            starts = maxima(&grid(Objective::Mean));
        }
    }
    let mean = objective == Objective::Mean;

    // Each start climbed, and polished to the exact optimum where it can be.
    let mut found: Vec<(f64, usize, Vec<f64>, bool)> = Vec::new();
    for (combo, start) in starts {
        let p = problem(combo, objective);
        let (mut u, mut score) = (start.clone(), p.score(&start));
        let mut exact = k == 0 && !mean;
        if k > 0 {
            let (u2, s2) = climb(&p, &start);
            if s2 >= score {
                (u, score) = (u2, s2);
            }
            if !mean
                && score > 0.0
                && let Some(point) = polish(&p, &u)
            {
                let s = p.score(&point);
                if s >= score * (1.0 - 1e-13) {
                    (u, score, exact) = (point, s, true);
                }
            }
        }
        found.push((score, combo, u, exact));
    }
    let best = found.iter().enumerate().fold(None, |best: Option<usize>, (i, f)| match best {
        Some(b) if found[b].0 >= f.0 => Some(b),
        _ => Some(i),
    });
    let (best_score, combo, u, exact) = best.map(|b| found[b].clone()).unwrap_or((0.0, 0, vec![0.0; k], false));
    // The solution is the only best point when it is exact and no other start reached as high a
    // score at another combination or another setting (as y = x² aimed at 0.25 is at x = ±0.5).
    let unique = exact
        && !found
            .iter()
            .any(|(s, c, v, _)| *s >= best_score * (1.0 - 1e-9) && (*c != combo || v.iter().zip(&u).any(|(a, b)| (a - b).abs() > 1e-6)));
    let levels = levels_of(combo);

    // The fits and their intervals at the solution.
    let predict = Predict {
        continuous: u.iter().map(|&v| vec![v]).collect(),
        categorical: levels.iter().map(|&l| vec![l]).collect(),
        rows: vec![0],
        exposure: None,
    };
    let mut responses = Vec::new();
    for response in &input.responses {
        let output = fit_regression(&fit_input(&response.y, Some(predict.clone())))?;
        let prediction = output.predictions.as_ref().and_then(|p| p.first()).cloned();
        let fit = prediction.as_ref().and_then(|p| p.fit);
        responses.push(ResponseOptimum {
            n: output.n,
            s: output.s,
            r_squared: output.r_squared,
            r_squared_adj: output.r_squared_adj,
            r_squared_pred: output.r_squared_pred,
            fit,
            se: prediction.as_ref().and_then(|p| p.se),
            lower: prediction.as_ref().and_then(|p| p.lower),
            upper: prediction.as_ref().and_then(|p| p.upper),
            pi_lower: prediction.as_ref().and_then(|p| p.pi_lower),
            pi_upper: prediction.as_ref().and_then(|p| p.pi_upper),
            desirability: 0.0,
        });
    }
    let ds: Vec<f64> = responses.iter().zip(&wants).map(|(r, w)| w.desirability(r.fit.unwrap_or(f64::NAN))).collect();
    for (r, d) in responses.iter_mut().zip(&ds) {
        r.desirability = *d;
    }
    let d_total = composite(&ds, &wants);

    // The curves across each continuous predictor, and each categorical predictor's levels.
    let at = problem(combo, Objective::Composite);
    let curves = (0..k)
        .map(|j| {
            let mut curve = Curves {
                xs: Vec::new(),
                fits: vec![Vec::new(); wants.len()],
                desirabilities: vec![Vec::new(); wants.len()],
                composite: Vec::new(),
            };
            for t in 0..CURVE_POINTS {
                let mut point = u.clone();
                point[j] = -1.0 + 2.0 * t as f64 / (CURVE_POINTS - 1) as f64;
                curve.xs.push(natural(j, point[j]));
                let fits = at.fits(&point);
                let ds: Vec<f64> = fits.iter().zip(&wants).map(|(&y, w)| w.desirability(y)).collect();
                curve.composite.push(composite(&ds, &wants));
                for i in 0..wants.len() {
                    curve.fits[i].push(fits[i]);
                    curve.desirabilities[i].push(ds[i]);
                }
            }
            curve
        })
        .collect();
    let categories = (0..counts.len())
        .map(|f| {
            let mut out = Levels { fits: vec![Vec::new(); wants.len()], composite: Vec::new() };
            for level in 0..counts[f] {
                let mut these = levels.clone();
                these[f] = level;
                let combo = these.iter().zip(&counts).fold(0, |acc, (&l, &c)| acc * c + l);
                let fits = problem(combo, Objective::Composite).fits(&u);
                let ds: Vec<f64> = fits.iter().zip(&wants).map(|(&y, w)| w.desirability(y)).collect();
                out.composite.push(composite(&ds, &wants));
                for (i, y) in fits.into_iter().enumerate() {
                    out.fits[i].push(y);
                }
            }
            out
        })
        .collect();
    Ok(OptimizerOutput {
        settings: (0..k).map(|j| natural(j, u[j])).collect(),
        low,
        high,
        levels,
        composite: d_total,
        met: !mean && d_total > 0.0,
        unique,
        responses,
        curves,
        categories,
    })
}
