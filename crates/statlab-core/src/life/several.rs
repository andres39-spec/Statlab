//! What takes more than one fit: whether samples share their parameters, a system that fails when
//! the first of its failure modes strikes; and what a test promises with the shape assumed, even
//! with no failure at all.

use super::estimates::{Chance, Point};
use super::family::{Data, Family, Observation};
use super::fit::{Fit, ThresholdKind, ln_ratio};
use crate::double_double::{Dd, sum};
use crate::incomplete::gamma_inc_inv;
use crate::roots::brentq;

/// A parameter compared between samples: μ (ln of the scale, for a Weibull or exponential), ln σ
/// (whose difference is a shape's, turned over), or λ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compared {
    Location,
    Spread,
    Threshold,
}

/// A chi-square statistic and its degrees of freedom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Equality {
    pub chi_square: f64,
    pub df: usize,
}

/// The parameters of a fit less those of `from`, in `from`'s units, so what they share cancels
/// before it is rounded; and their covariance. None when one of them is held or given.
fn relative(fit: &Fit, from: &Fit, which: &[Compared]) -> Option<(Vec<f64>, Vec<Vec<f64>>)> {
    let covariance = fit.covariance.as_ref()?;
    let unit = fit.unit / from.unit;
    let log = fit.family.is_log();
    let mut places = Vec::new();
    let mut values = Vec::new();
    let mut scales = Vec::new();
    let ln_sigma = fit.ln_sigma[0] + if log { 0.0 } else { unit.ln() };
    for w in which {
        let (place, value, scale) = match w {
            Compared::Location if log => (0, ln_ratio(fit.origin * unit, from.origin) + fit.location[0] - from.location[0], 1.0),
            Compared::Location => (0, (fit.origin * unit - from.origin) + fit.location[0] * unit - from.location[0], unit),
            Compared::Spread if fit.scale_fixed => return None,
            Compared::Spread => (1, ln_sigma - from.ln_sigma[0], 1.0),
            Compared::Threshold if fit.threshold_kind != ThresholdKind::Estimated => return None,
            Compared::Threshold => (covariance.len() - 1, fit.threshold * unit - from.threshold, unit),
        };
        places.push(place);
        values.push(value);
        scales.push(scale);
    }
    let c =
        places.iter().zip(&scales).map(|(i, a)| places.iter().zip(&scales).map(|(j, b)| covariance[*i][*j] * a * b).collect()).collect();
    Some((values, c))
}

/// The inverse of a small positive definite matrix by Gauss and Jordan's elimination in Dd.
fn inverse(m: &[Vec<f64>]) -> Option<Vec<Vec<Dd>>> {
    let n = m.len();
    let mut a: Vec<Vec<Dd>> = m.iter().map(|row| row.iter().map(|v| Dd::new(*v)).collect()).collect();
    for (i, row) in a.iter_mut().enumerate() {
        row.extend((0..n).map(|j| Dd::new(if i == j { 1.0 } else { 0.0 })));
    }
    for i in 0..n {
        let pivot = a[i][i];
        let ok = pivot.to_f64() > 0.0 && pivot.is_finite();
        if !ok {
            return None;
        }
        let row: Vec<Dd> = a[i].iter().map(|v| *v / pivot).collect();
        for (k, other) in a.iter_mut().enumerate() {
            if k != i {
                let factor = other[i];
                for (x, y) in other.iter_mut().zip(&row) {
                    *x = *x - factor * *y;
                }
            }
        }
        a[i] = row;
    }
    Some(a.into_iter().map(|row| row[n..].to_vec()).collect())
}

/// Wald's test that samples fitted apart share these parameters: Σ (θ − θ̄)ᵀV⁻¹(θ − θ̄), θ̄ their mean
/// weighted by V⁻¹. None unless every fit estimates them.
pub fn equal(fits: &[&Fit], which: &[Compared]) -> Option<Equality> {
    let from = fits.first()?;
    let k = which.len();
    let parts: Vec<(Vec<f64>, Vec<Vec<Dd>>)> = fits
        .iter()
        .map(|fit| {
            let (values, covariance) = relative(fit, from, which)?;
            Some((values, inverse(&covariance)?))
        })
        .collect::<Option<_>>()?;
    let apply = |m: &[Vec<Dd>], v: &[Dd]| -> Vec<Dd> { m.iter().map(|row| sum(row.iter().zip(v).map(|(a, b)| *a * *b))).collect() };
    let mut weight = vec![vec![Dd::ZERO; k]; k];
    let mut pull = vec![Dd::ZERO; k];
    for (values, w) in &parts {
        for i in 0..k {
            for j in 0..k {
                weight[i][j] = weight[i][j] + w[i][j];
                pull[i] = pull[i] + w[i][j] * Dd::new(values[j]);
            }
        }
    }
    let total: Vec<Vec<f64>> = weight.iter().map(|row| row.iter().map(|v| v.to_f64()).collect()).collect();
    let mean = apply(&inverse(&total)?, &pull);
    let chi_square = sum(parts.iter().map(|(values, w)| {
        let d: Vec<Dd> = values.iter().zip(&mean).map(|(v, m)| Dd::new(*v) - *m).collect();
        sum(apply(w, &d).into_iter().zip(&d).map(|(a, b)| a * *b))
    }));
    Some(Equality { chi_square: chi_square.to_f64().max(0.0), df: k * (fits.len() - 1) })
}

/// The parameter of `b` less that of `a` and its standard error, in the reader's units.
pub fn difference(a: &Fit, b: &Fit, which: Compared) -> Option<(f64, f64)> {
    let (d, vb) = relative(b, a, &[which])?;
    let (_, va) = relative(a, a, &[which])?;
    let unit = if which == Compared::Spread || a.family.is_log() && which == Compared::Location { 1.0 } else { a.unit };
    Some((d[0] * unit, (va[0][0] + vb[0][0]).sqrt() * unit))
}

/// The least life a test supports with the confidence `level`, σ assumed: the fit whose location is
/// the lower confidence bound.
///
/// For the Weibull (and exponential and smallest extreme value) 2Σ(t/α)^β over every unit is
/// chi-square, on 2r degrees of freedom when the test ends at the r-th failure and between 2r and
/// 2r + 2 when it ends at a time, so α ≥ (2Σt^β/χ²(level; 2r + 2))^(1/β) errs on the safe side
/// (the NIST/SEMATECH e-Handbook, section 8.4.5.1, for the exponential; Nelson, 1985, for an assumed
/// shape). With no failure, any family's bound is the location that leaves the chance 1 − level of
/// seeing none. None for a record of another kind, or failures with another family.
pub fn least_life(family: Family, data: &Data, sigma: f64, level: f64) -> Option<Fit> {
    let sigma = family.fixed_scale().unwrap_or(sigma);
    let failures: f64 = data.iter().filter(|(o, _)| o.failed()).map(|(_, w)| w).sum();
    let times: Vec<(f64, f64)> = data
        .iter()
        .filter(|(_, w)| *w > 0.0)
        .map(|(o, w)| match o {
            Observation::Exact(t) | Observation::Right(t) => Some((t, w)),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let last = times.iter().map(|(t, _)| *t).fold(f64::NEG_INFINITY, f64::max);
    if family.has_threshold() || !last.is_finite() || family.is_log() && last <= 0.0 {
        return None;
    }
    // Everything against the longest time.
    let y = |t: f64| {
        if family.is_log() { if t > 0.0 { ln_ratio(t, last) } else { f64::NEG_INFINITY } } else { t - last }
    };
    let base = family.base();
    let place = if base == super::Base::SmallestExtreme {
        let total = sum(times.iter().map(|(t, w)| Dd::product(*w, (y(*t) / sigma).exp()))).to_f64();
        let least = if failures == 0.0 { -(-level).ln_1p() } else { gamma_inc_inv(level, failures + 1.0, false) };
        sigma * (total / least).ln()
    } else {
        if failures > 0.0 {
            return None;
        }
        let ln_alpha = (-level).ln_1p();
        let gap = |m: f64| {
            sum(times.iter().filter(|(t, _)| y(*t).is_finite()).map(|(t, w)| Dd::product(*w, base.ln_sf((y(*t) - m) / sigma).value)))
                .to_f64()
                - ln_alpha
        };
        // Every unit as old as the oldest gives a location no lower; the oldest alone one no higher.
        let units: f64 = times.iter().map(|(_, w)| w).sum();
        let of = |n: f64| {
            let q = (ln_alpha / n).exp();
            -sigma * base.quantile(-(ln_alpha / n).exp_m1(), q)
        };
        let (lo, hi) = (of(1.0f64.min(units)) - sigma, of(units) + sigma);
        brentq(gap, lo, hi, 1e-15 * sigma.min(1.0), 1e-15, 200).ok()?.root
    };
    Some(Fit { origin: last, location: vec![place], ..Fit::given(family, 0.0, sigma, 0.0) })
}

/// A unit with several ways to fail, each with a life of its own, independent of the rest: it lasts
/// until the first strikes, so its cumulative hazard is the sum of theirs. The modes' fits share a
/// family without a threshold or covariates.
pub struct System<'a> {
    pub modes: Vec<&'a Fit>,
}

/// The system at a place y (ln t, or t): the cumulative hazard, its slope in y, its error, and the
/// modes' gradients in their own parameters.
struct At {
    hazard: f64,
    slope: f64,
    se: f64,
}

impl System<'_> {
    fn log(&self) -> bool {
        self.modes[0].family.is_log()
    }

    fn at(&self, v: f64) -> At {
        let (mut hazard, mut slope, mut variance) = (0.0, 0.0, 0.0);
        for fit in &self.modes {
            let c = fit.cumulative(v);
            hazard += c.hazard;
            slope += c.slope;
            variance += c.se * c.se;
        }
        At { hazard, slope, se: variance.sqrt() }
    }

    fn place(&self, t: f64) -> f64 {
        if !self.log() {
            t
        } else if t > 0.0 {
            t.ln()
        } else {
            f64::NEG_INFINITY
        }
    }

    /// Survival past a time and failure by it, with intervals for the logarithm of the cumulative
    /// hazard (for a Weibull mode alone, the same as its own).
    pub fn survival(&self, t: f64, z: f64) -> Chance {
        let v = self.place(t);
        let at = if v == f64::NEG_INFINITY { At { hazard: 0.0, slope: 0.0, se: 0.0 } } else { self.at(v) };
        let survival = |h: f64| (-h).exp();
        let failure = |h: f64| -(-h).exp_m1();
        let step = if at.hazard > 0.0 { (z * at.se / at.hazard).exp() } else { 1.0 };
        let (low, high) = (at.hazard / step, at.hazard * step);
        let se = survival(at.hazard) * at.se;
        Chance {
            survival: Point { estimate: survival(at.hazard), se, lower: survival(high), upper: survival(low) },
            failure: Point { estimate: failure(at.hazard), se, lower: failure(low), upper: failure(high) },
        }
    }

    /// The time by which a share `p` of the systems fail.
    pub fn percentile(&self, p: f64, q: f64, z: f64) -> Point {
        let target = if p < 0.5 { -(-p).ln_1p() } else { -q.ln() };
        // Between every mode sharing the hazard and the first mode reaching it alone.
        let own = |h: f64| {
            self.modes
                .iter()
                .map(|fit| self.place(fit.percentile(-(-h).exp_m1(), (-h).exp(), &[], 0, 0.0).estimate))
                .fold(f64::INFINITY, f64::min)
        };
        let (lo, hi) = (own(target / self.modes.len() as f64), own(target));
        let gap = |v: f64| (self.at(v).hazard / target).ln();
        let v = if hi - lo <= 1e-14 * hi.abs().max(1e-300) {
            hi
        } else {
            let pad = 1e-9 * (hi - lo) + 1e-15 * hi.abs();
            brentq(gap, lo - pad, hi + pad, 1e-16, 1e-15, 200).map_or(f64::NAN, |r| r.root)
        };
        let at = self.at(v);
        let se = at.se / at.slope;
        if self.log() {
            let t = v.exp();
            Point { estimate: t, se: t * se, lower: t * (-z * se).exp(), upper: t * (z * se).exp() }
        } else {
            Point { estimate: v, se, lower: v - z * se, upper: v + z * se }
        }
    }

    /// The rate at which running systems fail at a time: the sum of the modes' hazards.
    pub fn hazard(&self, t: f64, z: f64) -> Point {
        let parts: Vec<Point> = self.modes.iter().map(|fit| fit.hazard(t, &[], 0, z)).collect();
        let estimate: f64 = parts.iter().map(|p| p.estimate).sum();
        let se = parts.iter().map(|p| p.se * p.se).sum::<f64>().sqrt();
        let step = if estimate > 0.0 { (z * se / estimate).exp() } else { 1.0 };
        Point { estimate, se, lower: estimate / step, upper: estimate * step }
    }

    /// The mean life; None when it is infinite (loglogistic modes whose 1/σ add to 1 or less) or as
    /// good as infinite (to 1.02 or less, where it rests on lives past e^50 times the median).
    ///
    /// The integral of t against the system's density over y, and of its slopes in each parameter,
    /// by the trapezoidal rule, whose error falls off exponentially for functions as smooth as
    /// these, halved until it settles.
    pub fn mean(&self, z: f64) -> Option<Point> {
        let log = self.log();
        let sigmas: Vec<f64> = self.modes.iter().map(|f| f.sigma(0)).collect();
        if self.modes[0].family == Family::Loglogistic && sigmas.iter().map(|s| 1.0 / s).sum::<f64>() <= 1.02 {
            return None;
        }
        let middle = self.place(self.percentile(0.5, 0.5, z).estimate);
        let (narrow, wide) = (sigmas.iter().copied().fold(f64::INFINITY, f64::min), sigmas.iter().copied().fold(0.0, f64::max));
        let widest = if log { 1.0 } else { wide };
        // The value weighed, times the survival e^−h: t less the middle, over the middle time (or the
        // widest scale); in one exponent, since far out t overflows where the product is nothing.
        let weigh = |v: f64, h: f64| if log { (v - middle - h).exp() - (-h).exp() } else { (v - middle) / wide * (-h).exp() };
        // [E, then for each mode ∂E/∂(its free parameters)].
        let terms = |v: f64| -> Vec<f64> {
            let parts: Vec<_> = self.modes.iter().map(|fit| fit.cumulative(v)).collect();
            let hazard: f64 = parts.iter().map(|c| c.hazard).sum();
            let mut out = vec![weigh(v, hazard) * parts.iter().map(|c| c.slope).sum::<f64>()];
            let rate = if log { (v - middle - hazard).exp() } else { (-hazard).exp() / wide };
            for c in &parts {
                out.extend(c.gradient.iter().map(|g| -g * rate));
            }
            out
        };
        let reach = |sign: f64| {
            let mut d = wide;
            let mut quiet = 0;
            let mut largest = 0.0f64;
            while quiet < 3 && d < 1e4 * wide + 800.0 * widest {
                let size = terms(middle + sign * d).iter().fold(0.0f64, |m, v| m.max(v.abs()));
                largest = largest.max(size);
                quiet = if size <= 1e-19 * largest.max(1.0) { quiet + 1 } else { 0 };
                d += wide;
            }
            d
        };
        let (left, right) = (reach(-1.0), reach(1.0));
        let count = 1 + self.modes.iter().map(|f| f.covariance.as_ref().map_or(0, Vec::len)).sum::<usize>();
        let mut n = ((left + right) / narrow).ceil().clamp(16.0, 262_144.0) as usize;
        let start = middle - left;
        let width = left + right;
        let mut sums = vec![Dd::ZERO; count];
        let add = |sums: &mut Vec<Dd>, v: f64| {
            for (s, t) in sums.iter_mut().zip(terms(v)) {
                *s = *s + Dd::new(t);
            }
        };
        for i in 0..=n {
            add(&mut sums, start + width * i as f64 / n as f64);
        }
        let mut before: Vec<f64> = sums.iter().map(|s| s.to_f64() * width / n as f64).collect();
        for _ in 0..12 {
            for i in 0..n {
                add(&mut sums, start + width * (2 * i + 1) as f64 / (2 * n) as f64);
            }
            n *= 2;
            let now: Vec<f64> = sums.iter().map(|s| s.to_f64() * width / n as f64).collect();
            let settled = now.iter().zip(&before).all(|(a, b)| (a - b).abs() <= 1e-13 * a.abs().max(1e-3));
            before = now;
            if settled || n > 2_000_000 {
                break;
            }
        }
        // The error: √(Σ gᵀCg) over the modes.
        let mut variance = 0.0;
        let mut place = 1;
        for fit in &self.modes {
            let Some(c) = &fit.covariance else {
                variance = f64::NAN;
                break;
            };
            let g = &before[place..place + c.len()];
            variance += sum(g.iter().zip(c).flat_map(|(a, row)| g.iter().zip(row).map(move |(b, v)| Dd::product(a * v, *b)))).to_f64();
            place += c.len();
        }
        let se = variance.sqrt();
        Some(if log {
            let t = middle.exp() * (1.0 + before[0]);
            let relative = se / (1.0 + before[0]);
            Point { estimate: t, se: t * relative, lower: t * (-z * relative).exp(), upper: t * (z * relative).exp() }
        } else {
            let (t, se) = (middle + wide * before[0], wide * se);
            Point { estimate: t, se, lower: t - z * se, upper: t + z * se }
        })
    }
}
