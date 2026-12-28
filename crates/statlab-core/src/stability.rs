//! The straight lines of a stability study (P11): a response against time in several batches, and
//! the time at which a confidence bound of a line first reaches a limit, as the ICH guideline Q1E
//! (Evaluation of Stability Data, 2003) takes the shelf life.
//!
//! - `lines`: each batch's own line, lines of one slope, and one line for all, in double-double from
//!   each batch's means and sums of products. In all three a line is ȳ + b(x − x̄) with the variance
//!   σ²[1/m + (x − x̄)²/S] at x, so one crossing serves them all.
//! - `mean_crossing`: where ŷ − t·s·√h first meets the limit, a quadratic.
//! - `first_crossing`: the like for a bound of a percentile, by Brent's method on the noncentral t.
//! - `random`: batches as a random sample, y = β₀ + β₁x + bᵢ + dᵢx + ε with independent bᵢ ~ N(0, σ_b²),
//!   dᵢ ~ N(0, σ_d²) and ε ~ N(0, σ²), by restricted maximum likelihood. With θ = (σ_b², σ_d²)/σ²,
//!   D = diag θ, G = XᵢᵀXᵢ and Kᵢ = I + GD of 2 × 2, V⁻¹ enters only through W = K⁻¹G, u = K⁻¹Xᵢᵀy and
//!   yᵀy − (Xᵢᵀy)ᵀD·u, and ln|V| through ln|Kᵢ|. Values carry their first and second derivatives
//!   with them (`Jet`), so Newton's method and the observed information have no formula of their own.

use crate::double_double::{Dd, sum};
use crate::noncentral::nct_sf;
use crate::roots::brentq;
use crate::scipy::t_quantile;

/// A batch's times and responses.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Batch {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
}

/// A line ȳ + slope·(x − center), whose value at x has the variance σ²·(1/units + (x − center)²/spread).
#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub mean: Dd,
    pub center: Dd,
    pub slope: Dd,
    pub units: f64,
    pub spread: Dd,
}

impl Line {
    pub fn at(&self, x: f64) -> Dd {
        self.mean + self.slope * (Dd::new(x) - self.center)
    }

    /// The variance of the line at x, over σ².
    pub fn variance(&self, x: f64) -> Dd {
        Dd::ONE / Dd::new(self.units) + (Dd::new(x) - self.center).square() / self.spread
    }
}

/// Straight lines fitted to batches, with their error.
#[derive(Clone, Debug)]
pub struct Lines {
    /// One for each batch, or a single one for all.
    pub lines: Vec<Line>,
    pub error: Dd,
    pub df: usize,
}

impl Lines {
    pub fn line(&self, batch: usize) -> &Line {
        &self.lines[if self.lines.len() == 1 { 0 } else { batch }]
    }
}

/// Each batch's own line, lines of one slope, and one line for all.
#[derive(Clone, Debug)]
pub struct AllLines {
    pub separate: Lines,
    pub parallel: Lines,
    pub pooled: Lines,
    /// The sum of squares about the mean of all.
    pub total: Dd,
}

struct Sums {
    n: f64,
    x: Dd,
    y: Dd,
    xx: Dd,
    xy: Dd,
    yy: Dd,
}

impl Sums {
    fn of(x: &[f64], y: &[f64]) -> Sums {
        let n = Dd::new(x.len() as f64);
        let mean = |v: &[f64]| sum(v.iter().map(|v| Dd::new(*v))) / n;
        let (mx, my) = (mean(x), mean(y));
        let cross = |a: &[f64], ma: Dd, b: &[f64], mb: Dd| sum(a.iter().zip(b).map(|(a, b)| (Dd::new(*a) - ma) * (Dd::new(*b) - mb)));
        Sums { n: x.len() as f64, x: mx, y: my, xx: cross(x, mx, x, mx), xy: cross(x, mx, y, my), yy: cross(y, my, y, my) }
    }
}

/// The error left about lines, at most a rounding of the responses' own counted as none.
fn error(batches: &[Batch], lines: &[Line]) -> Dd {
    let left = sum(batches.iter().enumerate().flat_map(|(i, batch)| {
        let line = lines[if lines.len() == 1 { 0 } else { i }];
        batch.x.iter().zip(&batch.y).map(move |(x, y)| (Dd::new(*y) - line.at(*x)).square())
    }));
    let size: f64 = batches.iter().flat_map(|b| &b.y).map(|y| y * y).sum();
    if left.to_f64() <= size * (4.0 * f64::EPSILON).powi(2) { Dd::ZERO } else { left }
}

/// The lines of batches that each have at least two different times.
pub fn lines(batches: &[Batch]) -> AllLines {
    let k = batches.len();
    let all = Batch { x: batches.iter().flat_map(|b| b.x.clone()).collect(), y: batches.iter().flat_map(|b| b.y.clone()).collect() };
    let n = all.x.len();
    let each: Vec<Sums> = batches.iter().map(|b| Sums::of(&b.x, &b.y)).collect();
    let line = |s: &Sums, slope: Dd, spread: Dd| Line { mean: s.y, center: s.x, slope, units: s.n, spread };
    let fitted = |lines: Vec<Line>, used: usize| Lines { error: error(batches, &lines), lines, df: n.saturating_sub(used) };
    let separate = each.iter().map(|s| line(s, s.xy / s.xx, s.xx)).collect();
    let (xx, xy) = (sum(each.iter().map(|s| s.xx)), sum(each.iter().map(|s| s.xy)));
    let parallel = each.iter().map(|s| line(s, xy / xx, xx)).collect();
    let whole = Sums::of(&all.x, &all.y);
    let pooled = vec![line(&whole, whole.xy / whole.xx, whole.xx)];
    AllLines { separate: fitted(separate, 2 * k), parallel: fitted(parallel, k + 1), pooled: fitted(pooled, 2), total: whole.yy }
}

/// When a line's bound leaves its limit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Crossing {
    /// It first meets the limit here.
    At(f64),
    /// It never does.
    Never,
    /// It is past the limit at time 0 already.
    Outside,
}

/// Where the lower confidence bound ŷ − t·s·√h of a line's mean first meets `limit`, or the upper one
/// ŷ + t·s·√h if `upper`; `spread` is s² and t the one-sided value.
pub fn mean_crossing(line: &Line, spread: Dd, t: f64, limit: f64, upper: bool) -> Crossing {
    let flip = |v: Dd| if upper { -v } else { v };
    let gap = flip(line.mean - Dd::new(limit));
    let slope = flip(line.slope);
    let reach = Dd::product(t, t) * spread;
    let start = flip(line.at(0.0) - Dd::new(limit)) - (reach * line.variance(0.0)).sqrt();
    if start.to_f64() < 0.0 {
        return Crossing::Outside;
    }
    // The bound is concave in x: it leaves for good, or not at all if it does not fall far out.
    let a = slope.square() - reach / line.spread;
    if slope.to_f64() >= 0.0 && a.to_f64() >= 0.0 {
        return Crossing::Never;
    }
    let b = slope * gap;
    let c = gap.square() - reach / Dd::new(line.units);
    let root = (b.square() - a * c).sqrt();
    let root = if root.is_finite() { root } else { Dd::ZERO };
    let q = -(if b.to_f64() < 0.0 { b - root } else { b + root });
    // Of the two, the one where the line is on the good side of the limit, and the later of them.
    let far = [q / a, c / q]
        .into_iter()
        .filter(|u| u.is_finite() && (gap + slope * *u).to_f64() >= -1e-20 * gap.abs().to_f64())
        .map(|u| (u + line.center).to_f64())
        .fold(f64::NAN, f64::max);
    if far.is_finite() { Crossing::At(far.max(0.0)) } else { Crossing::Never }
}

/// What a bound of a percentile is made of at a time: how far the line is from the limit, on the
/// good side, over its standard error; its degrees of freedom; and the percentile's distance from
/// the mean over the line's standard error.
#[derive(Clone, Copy, Debug)]
pub struct Standing {
    pub gap: f64,
    pub df: f64,
    pub shift: f64,
}

/// ln P(T′ > gap) − ln miss, below 0 where the percentile is inside the limit with the confidence
/// 1 − miss: exact when the variance has a chi-square's distribution, as in a fixed-batch fit.
fn past(at: Standing, miss: f64) -> f64 {
    nct_sf(at.gap, at.df, at.shift).ln() - miss.ln()
}

/// The first time at which a percentile's bound meets its limit, looking from 0 in steps of `step`
/// over a hundred of them and then in doubling ones, a thousand times as far.
pub fn first_crossing(standing: impl Fn(f64) -> Standing, miss: f64, step: f64) -> Crossing {
    let out = |x: f64| {
        let v = past(standing(x), miss);
        if v.is_nan() { f64::INFINITY } else { v.clamp(-1e300, 1e300) }
    };
    // Far from the bound, which side is told by the approximate factor.
    let crossed = |x: f64| {
        let at = standing(x);
        match roughly(at.df, at.shift, miss) {
            Some(near) if at.gap > 1.5 * near + 5.0 => false,
            Some(near) if at.gap < near / 1.5 - 5.0 => true,
            _ => out(x) > 0.0,
        }
    };
    if crossed(0.0) {
        return Crossing::Outside;
    }
    let mut before = 0.0;
    let mut k = 1.0;
    while k <= 1e5 {
        let x = step * k;
        if crossed(x) {
            return brentq(out, before, x, 1e-300, 4.0 * f64::EPSILON, 200).map_or(Crossing::Never, |root| Crossing::At(root.root));
        }
        before = x;
        k = if k < 100.0 { k + 1.0 } else { k * 2.0 };
    }
    Crossing::Never
}

/// Johnson and Welch's normal approximation to the noncentral t's upper `miss` quantile, where it
/// is worth something.
fn roughly(df: f64, shift: f64, miss: f64) -> Option<f64> {
    let z = -crate::pymath::normal_inv_cdf(miss);
    let shrunk = 1.0 - z * z / (2.0 * df);
    let guess = (shift + z * (shrunk + shift * shift / (2.0 * df)).max(0.0).sqrt()) / shrunk;
    (shrunk > 0.4 && guess.is_finite()).then_some(guess)
}

/// The one-sided factor k with P(ŷ − k·se ≤ percentile) = 1 − miss: the noncentral t's upper `miss`
/// quantile, Student's for a shift of 0.
pub fn factor(df: f64, shift: f64, miss: f64) -> f64 {
    let central = -t_quantile(miss, df);
    if shift == 0.0 {
        return central;
    }
    let f = |t: f64| (nct_sf(t, df, shift).ln() - miss.ln()).clamp(-1e300, 1e300);
    // The secant method on ln P(T > t), nearly straight, from the approximate one and its slope.
    if let (Some(first), Some(near)) = (roughly(df, shift, miss), roughly(df, shift, 0.99 * miss)) {
        let (mut a, mut fa) = (first, f(first));
        let mut b = first + fa * (near - first) / -0.99_f64.ln();
        for _ in 0..12 {
            let fb = f(b);
            let step = fb * (b - a) / (fb - fa);
            if fb == 0.0 || (step.is_finite() && step.abs() <= 1e-14 * b.abs()) {
                return if fb == 0.0 { b } else { b - step };
            }
            if !step.is_finite() || step.abs() > 1.0 + b.abs() {
                break;
            }
            ((a, fa), b) = ((b, fb), b - step);
        }
    }
    // Else outward from there until the ends hold it.
    let guess = roughly(df, shift, miss).unwrap_or(shift + central.abs());
    let mut width = 0.02 * (1.0 + guess.abs());
    let (mut low, mut high) = (guess - width, guess + width);
    for _ in 0..400 {
        let (under, over) = (f(low) > 0.0, f(high) < 0.0);
        if under && over {
            break;
        }
        width *= 2.0;
        if !under {
            (low, high) = (low - width, if over { low } else { high });
        } else {
            (low, high) = (high, high + width);
        }
    }
    brentq(f, low, high, 1e-300, 4.0 * f64::EPSILON, 200).map_or(f64::NAN, |root| root.root)
}

/// A value with its gradient and Hessian in N variables.
#[derive(Clone, Copy, Debug)]
struct Jet<const N: usize> {
    v: Dd,
    g: [Dd; N],
    h: [[Dd; N]; N],
}

impl<const N: usize> Jet<N> {
    fn of(v: Dd) -> Self {
        Jet { v, g: [Dd::ZERO; N], h: [[Dd::ZERO; N]; N] }
    }

    fn variable(v: Dd, place: usize) -> Self {
        let mut out = Jet::of(v);
        out.g[place] = Dd::ONE;
        out
    }

    /// f(self) from f, f′ and f″ there.
    fn through(self, f: Dd, d: Dd, dd: Dd) -> Self {
        let mut out = Jet::of(f);
        for i in 0..N {
            out.g[i] = d * self.g[i];
            for j in 0..N {
                out.h[i][j] = d * self.h[i][j] + dd * self.g[i] * self.g[j];
            }
        }
        out
    }

    /// ln, its value as a double knows it and its slopes in full.
    fn ln(self) -> Self {
        let one = Dd::ONE / self.v;
        self.through(Dd::new(self.v.to_f64().ln()), one, -one.square())
    }

    fn inverse(self) -> Self {
        let one = Dd::ONE / self.v;
        self.through(one, -one.square(), Dd::new(2.0) * one * one.square())
    }

    fn times(self, k: Dd) -> Self {
        self.through(self.v * k, k, Dd::ZERO)
    }
}

impl<const N: usize> std::ops::Add for Jet<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        let mut out = self;
        out.v = self.v + o.v;
        for i in 0..N {
            out.g[i] = self.g[i] + o.g[i];
            for j in 0..N {
                out.h[i][j] = self.h[i][j] + o.h[i][j];
            }
        }
        out
    }
}

impl<const N: usize> std::ops::Sub for Jet<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        self + o.times(-Dd::ONE)
    }
}

impl<const N: usize> std::ops::Mul for Jet<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let mut out = Jet::of(self.v * o.v);
        for i in 0..N {
            out.g[i] = self.g[i] * o.v + self.v * o.g[i];
            for j in 0..N {
                out.h[i][j] = self.h[i][j] * o.v + self.v * o.h[i][j] + self.g[i] * o.g[j] + self.g[j] * o.g[i];
            }
        }
        out
    }
}

/// A batch's cross products, times in units of a power of two and responses less a center.
struct Cross {
    n: Dd,
    x: Dd,
    xx: Dd,
    y: Dd,
    xy: Dd,
    yy: Dd,
}

/// The parts of the likelihood at θ: yᵀPy, Σ ln|Kᵢ|, W = ΣWᵢ and β̂.
struct Parts<const N: usize> {
    quad: Jet<N>,
    logs: Jet<N>,
    w: [Jet<N>; 3],
    det: Jet<N>,
    beta: [Jet<N>; 2],
}

fn parts<const N: usize>(cross: &[Cross], a: Jet<N>, b: Jet<N>) -> Parts<N> {
    let zero = Jet::of(Dd::ZERO);
    let one = Jet::of(Dd::ONE);
    let (mut w, mut u, mut quad, mut logs) = ([zero; 3], [zero; 2], zero, zero);
    for c in cross {
        let of = |v: Dd| Jet::of(v);
        let (ka, kb) = (one + a.times(c.n), one + b.times(c.xx));
        let det = ka * kb - (a * b).times(c.x.square());
        let over = det.inverse();
        w[0] = w[0] + over * (kb.times(c.n) - b.times(c.x.square()));
        w[1] = w[1] + over.times(c.x);
        w[2] = w[2] + over * (ka.times(c.xx) - a.times(c.x.square()));
        let u0 = over * (kb.times(c.y) - b.times(c.x * c.xy));
        let u1 = over * (ka.times(c.xy) - a.times(c.x * c.y));
        u[0] = u[0] + u0;
        u[1] = u[1] + u1;
        quad = quad + of(c.yy) - (a * u0).times(c.y) - (b * u1).times(c.xy);
        logs = logs + det.ln();
    }
    let det = w[0] * w[2] - w[1] * w[1];
    let over = det.inverse();
    let beta = [over * (w[2] * u[0] - w[1] * u[1]), over * (w[0] * u[1] - w[1] * u[0])];
    let quad = quad - beta[0] * u[0] - beta[1] * u[1];
    Parts { quad, logs, w, det, beta }
}

/// Batches fitted as a random sample.
#[derive(Clone, Debug)]
pub struct Random {
    /// σ², σ_b² and σ_d²; the last two 0 when left out or at 0.
    pub components: [f64; 3],
    /// −2 ln L, restricted.
    pub minus_two_log_l: f64,
    /// β̂₀ and β̂₁.
    pub beta: [f64; 2],
    /// Each batch's predicted departures of intercept and slope.
    pub effects: Vec<[f64; 2]>,
    /// (XᵀV⁻¹X)⁻¹ in the units fitted in: the variances of β̂₀ and of β̂₁, and their covariance.
    fixed: [Dd; 3],
    /// The covariance of the components, 0 for those at 0.
    covariance: [[Dd; 3]; 3],
    scaled: [Dd; 3],
    beta_scaled: [Dd; 2],
    center: Dd,
    unit: f64,
}

impl Random {
    /// The mean line at x, its variance, the variance of a response there over batches and errors, and
    /// Satterthwaite's degrees of freedom for that.
    pub fn at(&self, x: f64) -> (f64, f64, f64, f64) {
        let x = Dd::new(x / self.unit);
        let two = Dd::new(2.0);
        let mean = self.center + self.beta_scaled[0] + self.beta_scaled[1] * x;
        let line = self.fixed[0] + two * x * self.fixed[1] + x.square() * self.fixed[2];
        let g = [Dd::ONE, Dd::ONE, x.square()];
        let all = sum((0..3).map(|i| g[i] * self.scaled[i]));
        let spread = sum((0..3).flat_map(|i| (0..3).map(move |j| (i, j))).map(|(i, j)| g[i] * self.covariance[i][j] * g[j]));
        (mean.to_f64(), line.to_f64(), all.to_f64(), (two * all.square() / spread).to_f64())
    }

    /// The standard errors of β̂₀, β̂₁ and the components.
    pub fn errors(&self) -> [f64; 5] {
        let square = self.unit * self.unit;
        let c = |i: usize| self.covariance[i][i].sqrt().to_f64();
        [self.fixed[0].sqrt().to_f64(), self.fixed[2].sqrt().to_f64() / self.unit, c(0), c(1), c(2) / square]
    }
}

/// The most rounds of Newton's method.
const ROUNDS: usize = 60;

/// −2 ln L less a constant, at θ.
fn deviance<const N: usize>(cross: &[Cross], nu: Dd, theta: [Jet<N>; 2]) -> Jet<N> {
    let p = parts(cross, theta[0], theta[1]);
    p.quad.ln().times(nu) + p.logs + p.det.ln()
}

/// The same with its slopes in θ.
fn profile(cross: &[Cross], nu: Dd, theta: [Dd; 2]) -> Jet<2> {
    deviance(cross, nu, [Jet::variable(theta[0], 0), Jet::variable(theta[1], 1)])
}

/// Newton's method in ln θ over the components in `on`, from a start: the θ where the slopes are 0
/// and the curvature that of a minimum, or none if a component runs off to 0 or the search fails.
fn descend(cross: &[Cross], nu: Dd, start: [f64; 2], on: [bool; 2]) -> Option<([Dd; 2], f64)> {
    let mut theta = [0, 1].map(|i| if on[i] { Dd::new(start[i].exp()) } else { Dd::ZERO });
    let mut here = profile(cross, nu, theta);
    for _ in 0..ROUNDS {
        // The gradient and Hessian in ln θ, a component left out a 0 and a 1.
        let g = [0, 1].map(|i| if on[i] { theta[i] * here.g[i] } else { Dd::ZERO });
        let h = |i: usize, j: usize| {
            let own = if i == j { g[i] } else { Dd::ZERO };
            if on[i] && on[j] { theta[i] * theta[j] * here.h[i][j] + own } else { Dd::new(f64::from(u8::from(i == j))) }
        };
        let (h00, h01, h11) = (h(0, 0), h(0, 1), h(1, 1));
        let det = h00 * h11 - h01.square();
        let rising = h00.to_f64() > 0.0 && det.to_f64() > 1e-20 * (h00 * h11).to_f64();
        let step = if rising {
            [(h01 * g[1] - h11 * g[0]) / det, (h01 * g[0] - h00 * g[1]) / det]
        } else {
            // Down the slope, in the curvatures' own units.
            [(g[0], h00), (g[1], h11)].map(|(g, h)| -g / Dd::new(h.to_f64().abs().max(g.to_f64().abs()).max(1e-300)))
        };
        let largest = step.iter().map(|s| s.to_f64().abs()).fold(0.0, f64::max);
        if rising && largest < 1e-26 {
            return Some((theta, here.v.to_f64()));
        }
        let mut scale = (3.0 / largest).min(1.0);
        loop {
            let next = [0, 1].map(|i| theta[i] * exp(step[i].mul_f64(scale)));
            let there = profile(cross, nu, next);
            // Near the bottom the value says nothing more, and the full step is Newton's.
            if there.v.to_f64() <= here.v.to_f64() + 1e-9 * (largest < 1e-3) as u8 as f64 {
                (theta, here) = (next, there);
                break;
            }
            scale *= 0.5;
            if scale < 1e-12 {
                return None;
            }
        }
        if (0..2).any(|i| on[i] && !(1e-24..1e24).contains(&theta[i].to_f64())) {
            return None;
        }
    }
    let settled = (0..2).all(|i| !on[i] || (theta[i] * here.g[i]).to_f64().abs() < 1e-14 * nu.to_f64());
    settled.then(|| (theta, here.v.to_f64()))
}

/// e^x in double-double for a step of Newton's method.
fn exp(x: Dd) -> Dd {
    let k = x.to_f64().round();
    let r = (x - Dd::new(k)).scale(-6);
    let mut term = Dd::ONE;
    let mut total = Dd::ONE;
    for i in 1..14 {
        term = term * r / Dd::new(f64::from(i));
        total = total + term;
    }
    for _ in 0..6 {
        total = total.square();
    }
    total.mul_f64(k.exp())
}

/// The batches as a random sample, with a component for their slopes too if `slopes`: the highest
/// restricted likelihood over σ_b², σ_d² ≥ 0, sought from every hollow of a grid and at the edges.
pub fn random(batches: &[Batch], slopes: bool) -> Option<Random> {
    let n: usize = batches.iter().map(|b| b.x.len()).sum();
    let nu = Dd::new(n as f64 - 2.0);
    let largest = batches.iter().flat_map(|b| &b.x).fold(0.0_f64, |m, x| m.max(x.abs()));
    let unit = crate::pymath::ldexp(1.0, largest.log2().ceil() as i32);
    let center = sum(batches.iter().flat_map(|b| &b.y).map(|y| Dd::new(*y))) / Dd::new(n as f64);
    let cross: Vec<Cross> = batches
        .iter()
        .map(|b| {
            let x = |i: usize| Dd::new(b.x[i] / unit);
            let y = |i: usize| Dd::new(b.y[i]) - center;
            let over = |f: &dyn Fn(usize) -> Dd| sum((0..b.x.len()).map(f));
            Cross {
                n: Dd::new(b.x.len() as f64),
                x: over(&x),
                xx: over(&|i| x(i).square()),
                y: over(&y),
                xy: over(&|i| x(i) * y(i)),
                yy: over(&|i| y(i).square()),
            }
        })
        .collect();

    let none = [Dd::ZERO; 2];
    let mut best = (none, profile(&cross, nu, none).v.to_f64());
    if !best.1.is_finite() {
        return None;
    }
    let grid: Vec<f64> = (-10..=20).map(|k| 1.5 * f64::from(k)).collect();
    let value = |a: Option<f64>, b: Option<f64>| {
        // The value alone, with no slopes.
        let theta = [a, b].map(|t| Jet::<0>::of(t.map_or(Dd::ZERO, |t| Dd::new(t.exp()))));
        let v = deviance(&cross, nu, theta).v.to_f64();
        if v.is_nan() { f64::INFINITY } else { v }
    };
    let edges: &[usize] = if slopes { &[0, 1] } else { &[0] };
    for &edge in edges {
        let at = |t: f64| if edge == 0 { value(Some(t), None) } else { value(None, Some(t)) };
        let along: Vec<f64> = grid.iter().map(|t| at(*t)).collect();
        for k in 0..grid.len() {
            let lowest = (k == 0 || along[k] <= along[k - 1]) && (k + 1 == grid.len() || along[k] <= along[k + 1]);
            if lowest && let Some(found) = descend(&cross, nu, [grid[k]; 2], [edge == 0, edge == 1]).filter(|found| found.1 < best.1) {
                best = found;
            }
        }
    }
    if slopes {
        let plane: Vec<Vec<f64>> = grid.iter().map(|a| grid.iter().map(|b| value(Some(*a), Some(*b))).collect()).collect();
        for i in 0..grid.len() {
            for j in 0..grid.len() {
                let near = |i: usize, j: usize| plane.get(i).and_then(|row| row.get(j)).copied().unwrap_or(f64::INFINITY);
                let around = [(i.wrapping_sub(1), j), (i + 1, j), (i, j.wrapping_sub(1)), (i, j + 1)];
                if around.iter().all(|(a, b)| plane[i][j] <= near(*a, *b))
                    && let Some(found) = descend(&cross, nu, [grid[i], grid[j]], [true; 2]).filter(|found| found.1 < best.1)
                {
                    best = found;
                }
            }
        }
    }
    let theta = best.0;
    // The optimum checked: a component at 0 is worse off above it.
    let here = profile(&cross, nu, theta);
    if edges.iter().any(|&i| theta[i].hi == 0.0 && here.g[i].to_f64() < -1e-12 * nu.to_f64()) {
        return None;
    }

    let p = parts::<2>(&cross, Jet::of(theta[0]), Jet::of(theta[1]));
    let error = p.quad.v / nu;
    let scaled = [error, error * theta[0], error * theta[1]];
    // The observed information of the components: half the Hessian of −2 ln L in them.
    let variable = |i: usize| Jet::<3>::variable(scaled[i], i);
    let over = variable(0).inverse();
    let full = parts(&cross, variable(1) * over, variable(2) * over);
    let whole = variable(0).ln().times(nu) + full.quad * over + full.logs + full.det.ln();
    let on: Vec<usize> = (0..3).filter(|&i| scaled[i].hi > 0.0).collect();
    let covariance = invert(&on, |i, j| whole.h[i][j].scale(-1))?;
    let over = error / p.det.v;
    let fixed = [p.w[2].v * over, -p.w[1].v * over, p.w[0].v * over];
    let beta = [p.beta[0].v, p.beta[1].v];
    let effects = cross
        .iter()
        .map(|c| {
            // D(I + GD)⁻¹Xᵀ(y − Xβ̂).
            let r = [c.y - c.n * beta[0] - c.x * beta[1], c.xy - c.x * beta[0] - c.xx * beta[1]];
            let (ka, kb) = (Dd::ONE + theta[0] * c.n, Dd::ONE + theta[1] * c.xx);
            let det = ka * kb - theta[0] * theta[1] * c.x.square();
            let a = theta[0] * (kb * r[0] - theta[1] * c.x * r[1]) / det;
            let b = theta[1] * (ka * r[1] - theta[0] * c.x * r[0]) / det;
            [a.to_f64(), b.to_f64() / unit]
        })
        .collect();
    let two_pi = (2.0 * std::f64::consts::PI).ln();
    let nu = nu.to_f64();
    Some(Random {
        components: [scaled[0].to_f64(), scaled[1].to_f64(), scaled[2].to_f64() / unit / unit],
        minus_two_log_l: best.1 - nu * nu.ln() + nu * (1.0 + two_pi) + 2.0 * unit.ln(),
        beta: [(center + beta[0]).to_f64(), beta[1].to_f64() / unit],
        effects,
        fixed,
        covariance,
        scaled,
        beta_scaled: beta,
        center,
        unit,
    })
}

/// The inverse of a symmetric positive definite matrix over the places in `on`, 0 elsewhere.
fn invert(on: &[usize], at: impl Fn(usize, usize) -> Dd) -> Option<[[Dd; 3]; 3]> {
    let k = on.len();
    let mut m: Vec<Vec<Dd>> = (0..k)
        .map(|i| {
            (0..2 * k)
                .map(|j| {
                    if j < k {
                        at(on[i], on[j])
                    } else if j - k == i {
                        Dd::ONE
                    } else {
                        Dd::ZERO
                    }
                })
                .collect()
        })
        .collect();
    for i in 0..k {
        let pivot = m[i][i];
        if !(pivot.to_f64() > 0.0 && pivot.is_finite()) {
            return None;
        }
        m[i].iter_mut().for_each(|v| *v = *v / pivot);
        let row = m[i].clone();
        for (r, other) in m.iter_mut().enumerate() {
            if r != i {
                let by = other[i];
                other.iter_mut().zip(&row).for_each(|(v, w)| *v = *v - by * *w);
            }
        }
    }
    let mut out = [[Dd::ZERO; 3]; 3];
    for i in 0..k {
        for j in 0..k {
            out[on[i]][on[j]] = m[i][k + j];
        }
    }
    Some(out)
}
