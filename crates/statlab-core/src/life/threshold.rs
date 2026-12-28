//! The threshold λ of the three-parameter Weibull, lognormal and loglogistic and the two-parameter
//! exponential.
//!
//! With exact failure times the likelihood of these families has no global maximum: with a small
//! enough shape it grows without end as λ nears the first failure. The estimate is its highest
//! interior maximum, as usual (Harter and Moore, 1966; Smith, 1985): the profile likelihood's slope
//! in λ (the slope of the likelihood itself at the best μ and σ for that λ) is scanned from far
//! below the data up to the first failure, each fall from positive to negative refined by Brent's
//! method, and the best polished by Newton's method in all the parameters. Two things can go wrong:
//!
//! - The likelihood keeps rising as λ falls: the family tends to the one without logarithms (the
//!   smallest extreme value, normal or logistic), which fits as well (`ThresholdRunsOff`).
//! - It keeps rising up to the first failure, with no maximum on the way. Then λ is the one whose
//!   own fit expects the first of the units on test to fail when the first did,
//!   t₍₁₎ = λ + E[T₍₁₎ − λ], and is held fixed (`first_failure`). For the exponential without
//!   censoring this is the usual unbiased λ = (n·t₍₁₎ − t̄)/(n − 1).

use super::base::Base;
use super::family::{LifeError, Observation};
use super::fit::{Kind, Problem, Row, ThresholdKind, middle, start};
use crate::double_double::Dd;
use crate::pymath::lgamma;
use crate::quadrature::leggauss;
use crate::roots::brentq;

/// (θ, the value, the covariance, λ, the origin of y, how λ came about).
type Outcome = (Vec<f64>, f64, Vec<Vec<f64>>, f64, f64, ThresholdKind);

/// The scan's reach: the distance of λ below the first failure, from 10⁻⁹ of the way from there to
/// the middle time (so a far value in a long tail does not coarsen it) to 10⁴ of the data's range,
/// two steps for each factor of e.
pub(super) const NEAREST: f64 = 1e-9;
pub(super) const FARTHEST: f64 = 1e4;

/// From the first failure to the middle of the times past it, for the scan's near end.
pub(super) fn near_side(times: &mut Vec<f64>, first: f64) -> f64 {
    times.retain(|t| *t > first);
    times.sort_by(f64::total_cmp);
    times.get(times.len() / 2).map_or(0.0, |t| t - first)
}

/// The best (γ, φ) at a threshold, its value and the likelihood's slope in λ there.
struct Inner {
    gamma: Vec<f64>,
    phi: f64,
    slope: f64,
}

struct Scan<'a> {
    problem: &'a Problem,
    /// The smallest time by which some unit had failed.
    first: f64,
}

impl Scan<'_> {
    fn rows(&self, lambda: f64) -> (Vec<Row>, f64) {
        let origin = middle(self.problem, lambda);
        (self.problem.rows(lambda, origin), origin)
    }

    /// The best fit with λ = first − s, from a warm start.
    fn inner(&self, s: f64, warm: Option<(&[f64], f64)>) -> Option<Inner> {
        let (rows, _) = self.rows(self.first - s);
        let begin = match warm {
            Some((gamma, phi)) => (gamma.to_vec(), phi),
            None => start(self.problem, &rows),
        };
        let (gamma, phi) = self.problem.climb(&rows, begin).or_else(|| self.problem.climb(&rows, start(self.problem, &rows)))?;
        let slope = self.slope(&rows, gamma[0], phi);
        slope.is_finite().then_some(Inner { gamma, phi, slope })
    }

    /// The likelihood's slope in λ at (γ, φ) (so the profile's, at the best of them).
    fn slope(&self, rows: &[Row], gamma: f64, phi: f64) -> f64 {
        let base = self.problem.base;
        let mut sum = Dd::ZERO;
        for row in rows {
            let z = phi * row.y - gamma;
            let v = match row.kind {
                Kind::Nothing => continue,
                Kind::Exact => row.r * (1.0 - phi * base.ln_pdf(z).d1),
                Kind::Right => -row.r * phi * base.ln_sf(z).d1,
                Kind::Left => -row.r * phi * base.ln_cdf(z).d1,
                Kind::Interval => {
                    let j = base.interval(z, phi * row.d);
                    -phi * (j.da * row.r + j.dd * row.rd)
                }
            };
            sum = sum + Dd::product(row.w, v);
        }
        sum.to_f64()
    }
}

/// The threshold's fit.
pub(super) fn fit(problem: &Problem) -> Result<Outcome, LifeError> {
    let (mut first, mut lo, mut hi) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    let mut exact_first = false;
    for o in &problem.observations {
        let end = match *o {
            Observation::Exact(t) | Observation::Left(t) => Some(t),
            Observation::Interval(_, b) => Some(b),
            Observation::Right(_) => None,
        };
        if let Some(end) = end
            && (end < first || (end == first && matches!(o, Observation::Exact(_))))
        {
            first = end;
            exact_first = matches!(o, Observation::Exact(_));
        }
        for t in o.times().into_iter().flatten() {
            (lo, hi) = (lo.min(t), hi.max(t));
        }
    }
    let range = hi - lo;
    if !(range.is_finite() && range > 0.0) {
        return Err(LifeError::PointMass);
    }
    let scan = Scan { problem, first };
    let near = match near_side(&mut problem.observations.iter().flat_map(|o| o.times()).flatten().collect(), first) {
        0.0 => range,
        near => near,
    };
    let steps = (2.0 * (range / near * (FARTHEST / NEAREST)).ln()).ceil() as usize;
    let at = |i: usize| range * FARTHEST * (-0.5 * i as f64).exp();
    let mut previous: Option<(f64, Inner)> = None;
    let mut peaks: Vec<f64> = Vec::new();
    let (mut falls_at_far_end, mut far_value) = (false, f64::NEG_INFINITY);
    let exact = exacts(problem);
    // A value without the origin of its log times.
    let total = |value: f64, origin: f64| value - exact * origin.ln();
    for i in 0..=steps {
        let s = at(i);
        if scan.first - s == scan.first {
            break;
        }
        let warm = previous.as_ref().map(|(_, p)| (p.gamma.as_slice(), p.phi));
        let Some(inner) = scan.inner(s, warm) else { continue };
        if i == 0 {
            falls_at_far_end = inner.slope < 0.0;
            let (rows, origin) = scan.rows(first - s);
            let theta: Vec<f64> =
                std::iter::once(inner.gamma[0] / inner.phi).chain(problem.fixed.is_none().then(|| -inner.phi.ln())).collect();
            far_value = total(problem.slopes(&rows, &theta, false).0, origin);
        }
        if let Some((before, p)) = &previous
            && p.slope > 0.0
            && inner.slope <= 0.0
        {
            let (gamma, phi) = (p.gamma.clone(), p.phi);
            let slope = |u: f64| scan.inner(u.exp(), Some((&gamma, phi))).map_or(f64::NAN, |i| i.slope);
            if let Ok(root) = brentq(slope, s.ln(), before.ln(), 1e-9, 1e-12, 60) {
                peaks.push(root.root.exp());
            }
        }
        previous = Some((s, inner));
    }
    // The best of the interior maxima.
    let mut best: Option<Outcome> = None;
    for s in peaks {
        let lambda = first - s;
        let Some(inner) = scan.inner(s, None) else { continue };
        let origin = middle(problem, lambda);
        let mut theta = vec![inner.gamma[0] / inner.phi];
        if problem.fixed.is_none() {
            theta.push(-inner.phi.ln());
        }
        theta.push(lambda);
        let rows_at = |lambda: f64| (lambda < first).then(|| problem.rows(lambda, origin));
        if let Some(p) = problem.polish(theta, true, &rows_at) {
            let lambda = p.theta[p.theta.len() - 1];
            let value = total(p.value, origin);
            if value > far_value && best.as_ref().is_none_or(|b| value > total(b.1, b.4)) {
                best = Some((p.theta, p.value, p.covariance, lambda, origin, ThresholdKind::Estimated));
            }
        }
    }
    if let Some(best) = best {
        return Ok(best);
    }
    if falls_at_far_end || !exact_first {
        return Err(LifeError::ThresholdRunsOff);
    }
    first_failure(&scan, near, range).ok_or(LifeError::ThresholdUnbounded)
}

fn exacts(problem: &Problem) -> f64 {
    problem.observations.iter().zip(&problem.weights).filter(|(o, _)| matches!(o, Observation::Exact(_))).map(|(_, w)| w).sum()
}

/// The λ with t₍₁₎ = λ + E[T₍₁₎ − λ] at its own fit, the nearest to the first failure.
fn first_failure(scan: &Scan, near: f64, range: f64) -> Option<Outcome> {
    let problem = scan.problem;
    // The units on test when the first failed.
    let n: f64 = problem
        .observations
        .iter()
        .zip(&problem.weights)
        .filter(|(o, _)| !matches!(o, Observation::Right(t) if *t < scan.first))
        .map(|(_, w)| w)
        .sum();
    // s less the expected first failure's distance from λ, against s.
    let gap = |s: f64| -> f64 {
        let (_, origin) = scan.rows(scan.first - s);
        match scan.inner(s, None) {
            Some(inner) => {
                let ln_first = origin.ln() + inner.gamma[0] / inner.phi + ln_mean_first(problem.base, 1.0 / inner.phi, n);
                s.ln() - ln_first
            }
            None => f64::NAN,
        }
    };
    let mut before: Option<(f64, f64)> = None;
    // Nearer than a millionth of the way to the middle, the first failures are the threshold itself.
    for i in 0..=(2.0 * (range / near * 1e10).ln()).ceil() as usize {
        let s = near * 1e-6 * (0.5 * i as f64).exp();
        if scan.first - s == scan.first {
            continue;
        }
        let g = gap(s);
        if g.is_nan() {
            continue;
        }
        if let Some((u, last)) = before
            && last < 0.0
            && g >= 0.0
        {
            let root = brentq(|u: f64| gap(u.exp()), u, s.ln(), 1e-14, 1e-15, 200).ok()?;
            let s = root.root.exp();
            let lambda = scan.first - s;
            let origin = middle(problem, lambda);
            let rows = problem.rows(lambda, origin);
            let (gamma, phi) = problem.climb(&rows, start(problem, &rows))?;
            let mut theta = vec![gamma[0] / phi];
            if problem.fixed.is_none() {
                theta.push(-phi.ln());
            }
            let p = problem.polish(theta, false, &|_| Some(rows.clone()))?;
            return Some((p.theta, p.value, p.covariance, lambda, origin, ThresholdKind::FirstFailure));
        }
        before = Some((s.ln(), g));
    }
    None
}

/// ln E[exp(σ·Z₍₁₎)], Z₍₁₎ the least of n standard values: σ-dependent closed forms for the
/// smallest extreme value (n^(−σ)·Γ(1 + σ)) and the logistic (Γ(1 + σ)Γ(n − σ)/Γ(n), infinite from
/// σ = n on), and Gauss and Legendre's rule for the normal.
pub fn ln_mean_first(base: Base, sigma: f64, n: f64) -> f64 {
    match base {
        Base::SmallestExtreme => lgamma(1.0 + sigma) - sigma * n.ln(),
        Base::Logistic => {
            if sigma >= n {
                f64::INFINITY
            } else {
                lgamma(1.0 + sigma) + lgamma(n - sigma) - lgamma(n)
            }
        }
        _ => {
            // ∫ n f(z) S(z)^(n−1) e^(σz) dz in logarithms, about the integrand's peak.
            let g = |z: f64| n.ln() + base.ln_pdf(z).value + (n - 1.0) * base.ln_sf(z).value + sigma * z;
            let slope = |z: f64| base.ln_pdf(z).d1 + (n - 1.0) * base.ln_sf(z).d1 + sigma;
            let (mut lo, mut hi) = (-40.0 - sigma, 40.0 + sigma);
            for _ in 0..80 {
                let mid = 0.5 * (lo + hi);
                if slope(mid) > 0.0 { lo = mid } else { hi = mid }
            }
            let peak = 0.5 * (lo + hi);
            let top = g(peak);
            // Out to where the integrand falls by e⁻⁴⁰ on each side.
            let reach = |sign: f64| {
                let mut d = 0.5;
                while g(peak + sign * d) > top - 40.0 && d < 200.0 {
                    d *= 1.25;
                }
                d
            };
            let (left, right) = (reach(-1.0), reach(1.0));
            let (x, w) = leggauss(40);
            let mut sum = 0.0;
            for panel in 0..8 {
                let a = peak - left + (left + right) * f64::from(panel) / 8.0;
                let half = (left + right) / 16.0;
                for (x, w) in x.iter().zip(&w) {
                    sum += w * half * (g(a + half * (1.0 + x)) - top).exp();
                }
            }
            top + sum.ln()
        }
    }
}
