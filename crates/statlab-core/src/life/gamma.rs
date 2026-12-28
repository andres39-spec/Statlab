//! The gamma distribution, with or without a threshold, by maximum likelihood on complete data
//! (every time exact), for distribution identification.
//!
//! With d = x − λ and m the mean of d, the best shape k for a λ solves ln k − ψ(k) = A, where
//! A = ln m − mean(ln d) = mean(u − ln(1 + u)) with u = (x − x̄)/m, which keeps its digits when the
//! values lie far from λ; the best scale is m/k. The threshold is the highest interior maximum of
//! the profile likelihood, or by the first failure, as in `threshold`.

use super::estimates::Point;
use super::family::LifeError;
use super::fit::{ThresholdKind, invert, power_of_two};
use super::special::{gamma_peak, ln_less_digamma, trigamma_excess};
use super::threshold::{FARTHEST, NEAREST, near_side};
use crate::double_double::{Dd, sum};
use crate::incomplete::{gamma_inc, gamma_inc_inv};
use crate::roots::brentq;

/// A gamma fit: shape k, scale θ (the mean past λ is kθ), threshold λ (0 without one).
#[derive(Clone, Debug)]
pub struct GammaFit {
    pub shape: f64,
    pub scale: f64,
    pub threshold: f64,
    pub threshold_kind: ThresholdKind,
    /// The covariance of (ln k, ln m, λ/m), m = kθ; without the last unless λ is estimated.
    pub covariance: Vec<Vec<f64>>,
    pub log_likelihood: f64,
    pub units: f64,
}

struct Problem {
    x: Vec<f64>,
    w: Vec<f64>,
    n: f64,
    least: f64,
    /// The mean as an origin and the exact rest: u = ((x − origin) − rest)/m.
    origin: f64,
    rest: f64,
}

/// t − ln(1 + t), by its series near 0.
fn less_ln_1p(t: f64) -> f64 {
    if t.abs() > 0.1 {
        return t - t.ln_1p();
    }
    let (mut sum, mut power) = (0.0, t);
    for k in 2..40 {
        power *= -t;
        let term = -power / f64::from(k);
        sum += term;
        if term.abs() <= 1e-18 * f64::abs(sum) {
            break;
        }
    }
    sum
}

impl Problem {
    fn new(x: Vec<f64>, w: Vec<f64>) -> Problem {
        let n: f64 = w.iter().sum();
        let origin = x[x.len() / 2];
        let rest = sum(x.iter().zip(&w).map(|(x, w)| (Dd::new(*x) - Dd::new(origin)).mul_f64(*w))).to_f64() / n;
        let least = x.iter().copied().fold(f64::INFINITY, f64::min);
        Problem { x, w, n, least, origin, rest }
    }

    /// The mean less λ.
    fn mean(&self, lambda: f64) -> f64 {
        (self.origin - lambda) + self.rest
    }

    fn average(&self, f: impl Fn(f64) -> f64, m: f64) -> f64 {
        sum(self.x.iter().zip(&self.w).map(|(x, w)| Dd::product(f(((x - self.origin) - self.rest) / m), *w))).to_f64() / self.n
    }

    /// The best shape for a threshold.
    fn shape(&self, m: f64) -> f64 {
        solve_shape(self.average(less_ln_1p, m))
    }

    /// The profile likelihood's slope in λ, in units of n/m.
    fn slope(&self, m: f64, k: f64) -> f64 {
        1.0 - (k - 1.0) * self.average(|u| u * u / (1.0 + u), m)
    }

    fn done(&self, lambda: f64, kind: ThresholdKind, unit: f64) -> Option<GammaFit> {
        let m = self.mean(lambda);
        let k = self.shape(m);
        if !(k.is_finite() && k > 0.0) {
            return None;
        }
        let a = self.average(less_ln_1p, m);
        // Σ[(k − 1) ln d − kd/m] + nk ln k − nk ln m − n ln Γ(k), with mean ln d = ln m − A.
        let value = self.n * (gamma_peak(k) - (k - 1.0) * a - m.ln() - unit.ln());
        let mut information = vec![vec![k * trigamma_excess(k) * self.n, 0.0], vec![0.0, k * self.n]];
        if kind == ThresholdKind::Estimated {
            let v = self.average(|u| u * u / (1.0 + u), m);
            let s = self.average(|u| 1.0 / ((1.0 + u) * (1.0 + u)), m);
            information[0].push(k * v * self.n);
            information[1].push(k * self.n);
            information.push(vec![k * v * self.n, k * self.n, (k - 1.0) * s * self.n]);
        }
        Some(GammaFit {
            shape: k,
            scale: m / k * unit,
            threshold: lambda * unit,
            threshold_kind: kind,
            covariance: invert(&information)?,
            log_likelihood: value,
            units: self.n,
        })
    }
}

/// k with ln k − ψ(k) = a > 0, by Newton's method on ln k from Minka's start.
fn solve_shape(a: f64) -> f64 {
    if !(a > 0.0 && a.is_finite()) {
        return f64::NAN;
    }
    let mut k = (3.0 - a + ((a - 3.0) * (a - 3.0) + 24.0 * a).sqrt()) / (12.0 * a);
    for _ in 0..60 {
        // d(ln k − ψ(k))/d ln k = 1 − kψ′(k).
        let step = (ln_less_digamma(k) - a) / trigamma_excess(k);
        k *= step.clamp(-1.0, 1.0).exp();
        if step.abs() < 1e-15 {
            break;
        }
    }
    k
}

/// The maximum likelihood fit of a gamma to exact times with frequencies.
pub fn fit_gamma(times: &[f64], weights: &[f64], with_threshold: bool) -> Result<GammaFit, LifeError> {
    if times.len() != weights.len() || times.iter().any(|t| !t.is_finite()) || weights.iter().any(|w| !(w.is_finite() && *w >= 0.0)) {
        return Err(LifeError::BadValue);
    }
    let (x, w): (Vec<f64>, Vec<f64>) = times.iter().zip(weights).filter(|(_, w)| **w > 0.0).unzip();
    if x.is_empty() {
        return Err(LifeError::NoFailures);
    }
    let (lo, hi) = x.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), t| (a.min(*t), b.max(*t)));
    if !with_threshold && lo <= 0.0 {
        return Err(LifeError::Nonpositive);
    }
    if lo == hi {
        return Err(LifeError::PointMass);
    }
    let unit = power_of_two(if with_threshold { hi / 2.0 - lo / 2.0 } else { hi });
    let problem = Problem::new(x.iter().map(|x| x / unit).collect(), w);
    if !with_threshold {
        return problem.done(0.0, ThresholdKind::None, unit).ok_or(LifeError::NotConverged);
    }
    let range = (hi - lo) / unit;
    let first = problem.least;
    // s = first − λ.
    let at = |s: f64| {
        let m = problem.mean(first - s);
        let k = problem.shape(m);
        (k, problem.slope(m, k))
    };
    let near = near_side(&mut problem.x.clone(), first);
    let steps = (2.0 * (range / near * (FARTHEST / NEAREST)).ln()).ceil() as usize;
    let mut previous: Option<(f64, f64)> = None;
    let mut best: Option<GammaFit> = None;
    let mut falls = false;
    let mut far = f64::NEG_INFINITY;
    for i in 0..=steps {
        let s = range * FARTHEST * (-0.5 * i as f64).exp();
        if first - s == first {
            break;
        }
        let (k, slope) = at(s);
        if !slope.is_finite() || !k.is_finite() {
            continue;
        }
        if i == 0 {
            falls = slope < 0.0;
            far = problem.done(first - s, ThresholdKind::Given, 1.0).map_or(far, |f| f.log_likelihood);
        }
        if let Some((before, last)) = previous
            && last > 0.0
            && slope <= 0.0
            && let Ok(root) = brentq(|u: f64| at(u.exp()).1, s.ln(), before.ln(), 1e-15, 1e-15, 200)
            && let Some(fit) = problem.done(first - root.root.exp(), ThresholdKind::Estimated, unit)
            && fit.log_likelihood + problem.n * unit.ln() > far
            && best.as_ref().is_none_or(|b| fit.log_likelihood > b.log_likelihood)
        {
            best = Some(fit);
        }
        previous = Some((s, slope));
    }
    if let Some(best) = best {
        return Ok(best);
    }
    if falls {
        return Err(LifeError::ThresholdRunsOff);
    }
    // The first of n expected where the first was.
    let gap = |s: f64| {
        let m = problem.mean(first - s);
        let k = problem.shape(m);
        s.ln() - (m / k).ln() - ln_mean_first(k, problem.n)
    };
    let mut before: Option<(f64, f64)> = None;
    for i in 0..=(2.0 * (range / near * 1e10).ln()).ceil() as usize {
        // As in `threshold`.
        let s = near * 1e-6 * (0.5 * i as f64).exp();
        if first - s == first {
            continue;
        }
        let g = gap(s);
        if let Some((u, last)) = before
            && last < 0.0
            && g >= 0.0
        {
            let root = brentq(|u: f64| gap(u.exp()), u, s.ln(), 1e-15, 1e-15, 200).map_err(|_| LifeError::NotConverged)?;
            return problem.done(first - root.root.exp(), ThresholdKind::FirstFailure, unit).ok_or(LifeError::NotConverged);
        }
        if g.is_finite() {
            before = Some((s.ln(), g));
        }
    }
    Err(LifeError::ThresholdUnbounded)
}

/// ln E of the least of n standard gammas of shape k: ∫ Q(k, x)ⁿ dx in y = ln x.
fn ln_mean_first(k: f64, n: f64) -> f64 {
    let g = |y: f64| y + n * gamma_inc(k, y.exp(), true).ln();
    // About the peak, out to where it falls by e⁻⁴⁰.
    let (mut lo, mut hi) = (-60.0 - 60.0 / k.min(1.0), (k + 50.0 * k.sqrt() + 50.0).ln());
    let phi = 0.618_033_988_749_894_9;
    for _ in 0..200 {
        let (a, b) = (hi - phi * (hi - lo), lo + phi * (hi - lo));
        if g(a) > g(b) { hi = b } else { lo = a }
    }
    let peak = 0.5 * (lo + hi);
    let top = g(peak);
    let reach = |sign: f64| {
        let mut d = 0.25;
        while g(peak + sign * d) > top - 40.0 && d < 100.0 {
            d *= 1.3;
        }
        d
    };
    let (left, right) = (reach(-1.0), reach(1.0));
    let (x, w) = crate::quadrature::leggauss(30);
    let panels = 16;
    let mut total = 0.0;
    for i in 0..panels {
        let half = (left + right) / f64::from(panels) / 2.0;
        let middle = peak - left + half * (2.0 * f64::from(i) + 1.0);
        for (x, w) in x.iter().zip(&w) {
            total += w * half * (g(middle + half * x) - top).exp();
        }
    }
    top + total.ln()
}

impl GammaFit {
    fn error(&self, g: &[f64]) -> f64 {
        let c = &self.covariance;
        sum(g
            .iter()
            .take(c.len())
            .enumerate()
            .flat_map(|(i, a)| g.iter().take(c.len()).enumerate().map(move |(j, b)| Dd::product(a * c[i][j], *b))))
        .to_f64()
        .max(0.0)
        .sqrt()
    }

    /// A positive value from the gradient of its logarithm.
    fn scaled(&self, v: f64, g: &[f64], z: f64) -> Point {
        let se = self.error(g);
        Point { estimate: v, se: v * se, lower: v * (-z * se).exp(), upper: v * (z * se).exp() }
    }

    /// Shape, scale and threshold with their intervals (the threshold's plain).
    pub fn parameters(&self, z: f64) -> [Point; 3] {
        let m = self.shape * self.scale;
        let se = if self.threshold_kind == ThresholdKind::Estimated { m * self.error(&[0.0, 0.0, 1.0]) } else { 0.0 };
        [
            self.scaled(self.shape, &[1.0, 0.0, 0.0], z),
            self.scaled(self.scale, &[-1.0, 1.0, 0.0], z),
            Point { estimate: self.threshold, se, lower: self.threshold - z * se, upper: self.threshold + z * se },
        ]
    }

    /// The time by which a share p fail, q = 1 − p.
    pub fn percentile(&self, p: f64, q: f64, z: f64) -> Point {
        let quantile = |k: f64| if p < q { gamma_inc_inv(p, k, false) } else { gamma_inc_inv(q, k, true) };
        let k = self.shape;
        let v = quantile(k);
        // d ln Q/d ln k by a central difference of eighth order.
        let h = 0.02;
        let slope = [(1.0, 4.0 / 5.0), (2.0, -1.0 / 5.0), (3.0, 4.0 / 105.0), (4.0, -1.0 / 280.0)]
            .iter()
            .map(|(i, c)| c * ((quantile(k * f64::exp(i * h)) / quantile(k * f64::exp(-i * h))).ln()) / h)
            .sum::<f64>();
        let past = v * self.scale;
        // t = λ + (m/k)·Q(k).
        if self.threshold_kind != ThresholdKind::Estimated {
            let p = self.scaled(past, &[slope - 1.0, 1.0], z);
            let l = self.threshold;
            return Point { estimate: l + p.estimate, se: p.se, lower: l + p.lower, upper: l + p.upper };
        }
        let t = self.threshold + past;
        let se = self.error(&[past * (slope - 1.0), past, k * self.scale]);
        if t > 0.0 {
            Point { estimate: t, se, lower: t * (-z * se / t).exp(), upper: t * (z * se / t).exp() }
        } else {
            Point { estimate: t, se, lower: t - z * se, upper: t + z * se }
        }
    }

    /// The chance of failing by a time, and of outlasting it.
    pub fn chances(&self, t: f64) -> (f64, f64) {
        let x = (t - self.threshold) / self.scale;
        if x <= 0.0 { (0.0, 1.0) } else { (gamma_inc(self.shape, x, false), gamma_inc(self.shape, x, true)) }
    }

    /// The mean and the standard deviation.
    pub fn moments(&self) -> (f64, f64) {
        (self.threshold + self.shape * self.scale, self.shape.sqrt() * self.scale)
    }
}
