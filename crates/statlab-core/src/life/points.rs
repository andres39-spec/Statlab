//! A distribution's line through the points of a probability plot, by least squares, and how far
//! any fitted distribution lies from those points.
//!
//! Least squares (rank regression) regresses the times on the plot's scores, y = μ + σ·z(p), since
//! the times are what varies: y the time, its logarithm, or the logarithm past the threshold, p each
//! failure's plotting position. With σ held (an exponential's 1, or an assumed shape) μ is the mean
//! of y − σz. A threshold is the one with the straightest plot, the highest correlation between y
//! and z; for the two-parameter exponential t = λ + θ·(−ln(1 − p)) is a line already.

use super::base::Base;
use super::family::{Family, LifeError};
use super::fit::{Fit, ln_ratio};
use super::nonparametric::Plotted;
use super::threshold::{FARTHEST, NEAREST, near_side};
use crate::double_double::{Dd, sum};
use crate::roots::brentq;

/// Means and sums of squares and products about them.
struct Moments {
    y: f64,
    z: f64,
    yy: f64,
    yz: f64,
    zz: f64,
}

impl Moments {
    fn of(y: &[f64], z: &[f64]) -> Moments {
        let n = Dd::new(y.len() as f64);
        let mean = |v: &[f64]| sum(v.iter().map(|v| Dd::new(*v))) / n;
        let (my, mz) = (mean(y), mean(z));
        let cross =
            |a: &[f64], ma: Dd, b: &[f64], mb: Dd| sum(a.iter().zip(b).map(|(a, b)| (Dd::new(*a) - ma) * (Dd::new(*b) - mb))).to_f64();
        Moments { y: my.to_f64(), z: mz.to_f64(), yy: cross(y, my, y, my), yz: cross(y, my, z, mz), zz: cross(z, mz, z, mz) }
    }

    fn correlation(&self) -> f64 {
        (self.yz / (self.yy.sqrt() * self.zz.sqrt())).clamp(-1.0, 1.0)
    }
}

/// The least-squares line of a family through the points of a probability plot, with σ held if
/// given, and the correlation of the points. The fit has no covariance: its standard errors are NaN.
pub fn least_squares(family: Family, points: &[Plotted], sigma: Option<f64>) -> Result<(Fit, f64), LifeError> {
    let sigma = family.fixed_scale().or(sigma);
    // Any threshold puts two different times on a line.
    let differ = |n: usize| {
        let mut seen: Vec<f64> = Vec::new();
        points.iter().any(|p| {
            if !seen.contains(&p.time) {
                seen.push(p.time);
            }
            seen.len() == n
        })
    };
    let times: Vec<f64> = points.iter().map(|p| p.time).collect();
    let Some(first) = times.iter().copied().reduce(f64::min) else { return Err(LifeError::NoFailures) };
    let last = times.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let flat = first == last;
    if flat && (sigma.is_none() || family.has_threshold()) {
        return Err(LifeError::PointMass);
    }
    if family.is_log() && !family.has_threshold() && first <= 0.0 {
        return Err(LifeError::Nonpositive);
    }
    if family.has_threshold() && !differ(3) {
        return Err(LifeError::ThresholdUnbounded);
    }
    let z: Vec<f64> = points.iter().map(|p| family.base().quantile(p.p, p.q)).collect();
    let mut sorted = times.clone();
    sorted.sort_by(f64::total_cmp);
    let middle = sorted[sorted.len() / 2];
    if family == Family::Exponential2 {
        // From the first time, so a threshold far from 0 keeps its digits.
        let e: Vec<f64> = points.iter().map(|p| if p.p < 0.5 { -(-p.p).ln_1p() } else { -p.q.ln() }).collect();
        let t: Vec<f64> = times.iter().map(|t| t - first).collect();
        let m = Moments::of(&t, &e);
        let theta = m.yz / m.zz;
        let lambda = first + (m.y - theta * m.z);
        let fit = Fit { origin: theta, location: vec![0.0], ..Fit::given(family, theta.ln(), 1.0, lambda) };
        return Ok((fit, m.correlation()));
    }
    let lambda = if family.has_threshold() { straightest(&times, &z, first, last)? } else { 0.0 };
    let origin = middle - lambda;
    let y: Vec<f64> = times.iter().map(|t| if family.is_log() { ln_ratio(t - lambda, origin) } else { t - origin }).collect();
    let m = Moments::of(&y, &z);
    let s = sigma.unwrap_or(m.yz / m.zz);
    if !(s > 0.0 && s.is_finite()) {
        return Err(LifeError::PointMass);
    }
    let fit = Fit { origin, location: vec![m.y - s * m.z], ..Fit::given(family, 0.0, s, lambda) };
    Ok((fit, if flat || times.len() < 2 { f64::NAN } else { m.correlation() }))
}

/// The threshold with the highest correlation between ln(t − λ) and z: the best of the interior
/// maxima, as for the likelihood's.
fn straightest(times: &[f64], z: &[f64], first: f64, last: f64) -> Result<f64, LifeError> {
    let range = last - first;
    let logs = |s: f64| -> Vec<f64> { times.iter().map(|t| ((t - first) / s).ln_1p()).collect() };
    // The slope of ln r in λ.
    let slope = |s: f64| -> f64 {
        let y = logs(s);
        let u: Vec<f64> = times.iter().map(|t| -s / ((t - first) + s)).collect();
        let m = Moments::of(&y, z);
        Moments::of(&u, z).yz / m.yz - Moments::of(&u, &y).yz / m.yy
    };
    let r = |s: f64| Moments::of(&logs(s), z).correlation();
    let near = match near_side(&mut times.to_vec(), first) {
        0.0 => range,
        near => near,
    };
    let steps = (2.0 * (range / near * (FARTHEST / NEAREST)).ln()).ceil() as usize;
    let far = Moments::of(times, z).correlation();
    let mut best: Option<(f64, f64)> = None;
    let mut before: Option<(f64, f64)> = None;
    let mut rises = false;
    for i in 0..=steps {
        let s = range * FARTHEST * (-0.5 * i as f64).exp();
        let d = slope(s);
        if !d.is_finite() {
            continue;
        }
        if let Some((u, last)) = before
            && last > 0.0
            && d <= 0.0
            && let Ok(root) = brentq(|v: f64| slope(v.exp()), s.ln(), u, 1e-14, 1e-15, 200)
        {
            let s = root.root.exp();
            let value = r(s);
            if value > far && best.is_none_or(|(_, b)| value > b) {
                best = Some((s, value));
            }
        }
        rises = d > 0.0;
        before = Some((s.ln(), d));
    }
    match best {
        Some((s, _)) => Ok(first - s),
        None if rises => Err(LifeError::ThresholdUnbounded),
        None => Err(LifeError::ThresholdRunsOff),
    }
}

/// The adjusted Anderson-Darling statistic: how far a fitted distribution lies from the points of
/// the probability plot, weighing the tails, so the smaller the better. With z the fitted chance of
/// failing by each point's time (0 before the first and 1 − 10⁻¹² after the last) and F the point's
/// plotting position (0 before the first), it is n times the sum over the points and that last end
/// of
///
///   −zᵢ − ln(1 − zᵢ) + zᵢ₋₁ + ln(1 − zᵢ₋₁)
///   + 2·Fᵢ₋₁·(ln(1 − zᵢ) − ln(1 − zᵢ₋₁))
///   + Fᵢ₋₁²·(ln zᵢ − ln(1 − zᵢ) − ln zᵢ₋₁ + ln(1 − zᵢ₋₁)),
///
/// the integral of (F − z)²/(z(1 − z)) with the plotting positions as the distribution of the data
/// (D'Agostino and Stephens, Goodness-of-Fit Techniques, 1986, ch. 4, give the usual statistic). None
/// when a point lies at or below the fit's threshold.
pub fn adjusted_anderson_darling(points: &[Plotted], fit: &Fit) -> Option<f64> {
    let base: Base = fit.family.base();
    let mut total = Dd::ZERO;
    // z, 1 − z and their logarithms before this point, and F.
    let (mut chance, mut ln_z, mut ln_rest, mut f) = (0.0, 0.0, 0.0, 0.0);
    let end = 1e-12f64;
    for i in 0..=points.len() {
        let (z, lz, lr) = match points.get(i) {
            Some(p) => {
                let at = fit.standardized(p.time, &[], 0);
                if at == f64::NEG_INFINITY {
                    return None;
                }
                let (lz, lr) = (base.ln_cdf(at).value, base.ln_sf(at).value);
                (lz.exp(), lz, lr)
            }
            None => (1.0 - end, (-end).ln_1p(), end.ln()),
        };
        let a = Dd::new(chance) - Dd::new(z) - Dd::new(lr) + Dd::new(ln_rest);
        let b = (Dd::new(lr) - Dd::new(ln_rest)).mul_f64(2.0 * f);
        let c = if f == 0.0 { Dd::ZERO } else { (Dd::new(lz) - Dd::new(lr) - Dd::new(ln_z) + Dd::new(ln_rest)).mul_f64(f).mul_f64(f) };
        total = total + a + b + c;
        (chance, ln_z, ln_rest) = (z, lz, lr);
        f = points.get(i).map_or(f, |p| p.p);
    }
    let value = points.len() as f64 * total.to_f64();
    value.is_finite().then_some(value)
}
