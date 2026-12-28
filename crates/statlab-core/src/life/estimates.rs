//! What a fit says about life: its parameters, percentiles, survival, hazard, mean, standard
//! deviation and quartiles, each with its standard error and interval by the delta method on the
//! scale where it stays valid: ln for whatever must be above 0, z = (y − μ)/σ for the chance of
//! surviving, the value itself for a location or a threshold.

use super::base::Base;
use super::family::{Data, Family, LifeError, Observation};
use super::fit::{Design, Fit, Model, Problem, ThresholdKind, ln_ratio};
use super::special::{digamma, ln_gamma_1p, ln_gamma_double};
use crate::double_double::Dd;

/// An estimate with its standard error and interval; NaN where there is none (no covariance), the
/// standard error and the interval's ends equal to the estimate where nothing is uncertain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub estimate: f64,
    pub se: f64,
    pub lower: f64,
    pub upper: f64,
}

/// One of a fit's parameters as the reader knows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parameter {
    /// "shape", "scale", "location" or "threshold".
    pub name: &'static str,
    pub point: Point,
    /// Given or held rather than estimated.
    pub fixed: bool,
}

impl Point {
    /// v ± z·se.
    fn plain(v: f64, se: f64, z: f64) -> Point {
        Point { estimate: v, se, lower: v - z * se, upper: v + z * se }
    }

    /// e^v, with v ± z·se inside the exponential.
    fn exp(v: f64, se: f64, z: f64) -> Point {
        let estimate = v.exp();
        if estimate > 0.0 && estimate.is_finite() {
            return Point::scaled(estimate, se, z);
        }
        // Past the doubles, where 0 times infinity would be no number, from the logarithm itself.
        Point { estimate, se: estimate * se, lower: (v - z * se).exp(), upper: (v + z * se).exp() }
    }

    /// A positive estimate whose logarithm has this standard error.
    fn scaled(estimate: f64, se: f64, z: f64) -> Point {
        Point { estimate, se: estimate * se, lower: estimate * (-z * se).exp(), upper: estimate * (z * se).exp() }
    }

    fn times(self, unit: f64) -> Point {
        Point { estimate: self.estimate * unit, se: self.se * unit, lower: self.lower * unit, upper: self.upper * unit }
    }
}

/// A chance with its complement, each kept to its own digits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chance {
    pub survival: Point,
    pub failure: Point,
}

/// A cumulative hazard with its slope in y and its gradient in the free parameters.
pub(super) struct Cumulative {
    pub hazard: f64,
    pub slope: f64,
    pub gradient: Vec<f64>,
    pub se: f64,
}

/// ln E[e^(σZ)] and its derivative in ln σ; infinity from σ = 1 on for the logistic.
fn ln_moment(base: Base, sigma: f64) -> (f64, f64) {
    match base {
        Base::SmallestExtreme => (ln_gamma_1p(sigma), sigma * digamma(1.0 + sigma)),
        Base::LargestExtreme => {
            if sigma >= 1.0 {
                (f64::INFINITY, f64::NAN)
            } else {
                (ln_gamma_1p(-sigma), -sigma * digamma(1.0 - sigma))
            }
        }
        Base::Normal => (0.5 * sigma * sigma, sigma * sigma),
        Base::Logistic => {
            if sigma >= 1.0 {
                return (f64::INFINITY, f64::NAN);
            }
            // Γ(1 + σ)Γ(1 − σ) = πσ/sin πσ.
            let x = std::f64::consts::PI * sigma;
            let slope = if x < 1e-4 { x * x / 3.0 } else { 1.0 - x / x.tan() };
            (ln_gamma_1p(sigma) + ln_gamma_1p(-sigma), slope)
        }
    }
}

/// D = ln E[e^(2σZ)] − 2 ln E[e^(σZ)], the logarithm of 1 plus the squared coefficient of
/// variation, and its derivative in ln σ; infinity where the variance is.
fn ln_spread(base: Base, sigma: f64) -> (f64, f64) {
    match base {
        Base::SmallestExtreme => {
            let slope = if sigma < 1e-3 {
                // 2σ(ψ(1 + 2σ) − ψ(1 + σ)) = 2σ(σψ′(1) + 3σ²ψ″(1)/2 + …).
                let s = sigma;
                2.0 * s * s * (1.644_934_066_848_226_4 - 3.606_170_709_478_783 * s + 7.575_752_635_994_712 * s * s)
            } else {
                2.0 * sigma * (digamma(1.0 + 2.0 * sigma) - digamma(1.0 + sigma))
            };
            (ln_gamma_double(sigma), slope)
        }
        Base::Normal => (sigma * sigma, 2.0 * sigma * sigma),
        Base::Logistic | Base::LargestExtreme => {
            if sigma >= 0.5 {
                return (f64::INFINITY, f64::NAN);
            }
            if base == Base::LargestExtreme {
                let slope = -2.0 * sigma * (digamma(1.0 - 2.0 * sigma) - digamma(1.0 - sigma));
                return (ln_gamma_1p(-2.0 * sigma) - 2.0 * ln_gamma_1p(-sigma), slope);
            }
            // ln(tan x/x), x = πσ.
            let x = std::f64::consts::PI * sigma;
            if x < 0.02 {
                let s = x * x;
                return (
                    s / 3.0 + 7.0 * s * s / 90.0 + 62.0 * s * s * s / 2835.0,
                    2.0 * s / 3.0 + 14.0 * s * s / 45.0 + 124.0 * s * s * s / 945.0,
                );
            }
            ((x.tan() / x).ln(), 2.0 * x / (2.0 * x).sin() - 1.0)
        }
    }
}

impl Fit {
    /// A fit whose parameters are given (historical estimates, or least squares): no covariance, so
    /// its standard errors are NaN. `location` is μ (ln of the scale for a Weibull or exponential).
    pub fn given(family: Family, location: f64, sigma: f64, threshold: f64) -> Fit {
        let log = family.is_log();
        Fit {
            family,
            unit: 1.0,
            origin: if log { location.exp() } else { location },
            location: vec![0.0],
            ln_sigma: vec![family.fixed_scale().unwrap_or(sigma).ln()],
            threshold: if family.has_threshold() { threshold } else { 0.0 },
            threshold_kind: if family.has_threshold() { ThresholdKind::Given } else { ThresholdKind::None },
            scale_fixed: true,
            covariance: None,
            log_likelihood: f64::NAN,
            units: 0.0,
            failures: 0.0,
            design: Design::default(),
        }
    }

    /// The scale σ of a group (0 without groups), in the times' units for a location family.
    pub fn sigma(&self, group: usize) -> f64 {
        self.ln_sigma[group].exp() * if self.family.is_log() { 1.0 } else { self.unit }
    }

    /// λ in the times' units.
    pub fn lambda(&self) -> f64 {
        self.threshold * self.unit
    }

    fn standardized_row(&self, x: &[f64]) -> Vec<f64> {
        self.design.row(|j| x[j])
    }

    /// The location of a row less the origin, in the fit's units.
    fn place(&self, q: &[f64]) -> f64 {
        self.location[0] + q.iter().zip(&self.location[1..]).map(|(q, b)| q * b).sum::<f64>()
    }

    /// The gradient's places: how many b's, whether σ and λ are estimated.
    fn sizes(&self) -> (usize, bool, bool) {
        let k = self.location.len();
        (k, !self.scale_fixed, self.threshold_kind == ThresholdKind::Estimated)
    }

    /// A gradient from its parts: in the location (times the row), in ln σ of a group, in λ/unit.
    fn gradient(&self, q: &[f64], group: usize, at_location: f64, at_scale: f64, at_threshold: f64) -> Vec<f64> {
        let (k, scale, threshold) = self.sizes();
        let mut g = Vec::with_capacity(k + self.ln_sigma.len() + 1);
        g.push(at_location);
        g.extend(q.iter().map(|q| q * at_location));
        if scale {
            g.extend((0..self.ln_sigma.len()).map(|i| if i == group { at_scale } else { 0.0 }));
        }
        if threshold {
            g.push(at_threshold);
        }
        g
    }

    /// √(gᵀCg); NaN without a covariance.
    fn error(&self, g: &[f64]) -> f64 {
        match &self.covariance {
            None => f64::NAN,
            Some(c) => {
                let mut sum = Dd::ZERO;
                for (a, row) in g.iter().zip(c) {
                    for (b, v) in g.iter().zip(row) {
                        sum = sum + Dd::product(a * v, *b);
                    }
                }
                // No number where a slope overflows, rather than an error of 0.
                let square = sum.to_f64();
                if square.is_nan() { f64::NAN } else { square.max(0.0).sqrt() }
            }
        }
    }

    /// (y − origin's y, z) for a time and a row; None at or below the threshold.
    fn z(&self, t: f64, q: &[f64], group: usize) -> Option<(f64, f64)> {
        let y = if self.family.is_log() {
            let past = t / self.unit - self.threshold;
            if past <= 0.0 {
                return None;
            }
            ln_ratio(past, self.origin)
        } else {
            t / self.unit - self.origin
        };
        Some((y, (y - self.place(q)) / self.ln_sigma[group].exp()))
    }

    /// z = (y − μ)/σ of a time (−∞ at or below the threshold), for residuals and plots.
    pub fn standardized(&self, t: f64, x: &[f64], group: usize) -> f64 {
        self.z(t, &self.standardized_row(x), group).map_or(f64::NEG_INFINITY, |(_, z)| z)
    }

    /// The chance of failing between two times (the second may be infinite).
    pub fn between(&self, a: f64, b: f64, x: &[f64], group: usize) -> f64 {
        let base = self.family.base();
        let (za, zb) = (self.standardized(a, x, group), if b.is_finite() { self.standardized(b, x, group) } else { f64::INFINITY });
        if zb == f64::NEG_INFINITY || zb <= za {
            return 0.0;
        }
        if za == f64::NEG_INFINITY {
            return if zb == f64::INFINITY { 1.0 } else { base.ln_cdf(zb).value.exp() };
        }
        if zb == f64::INFINITY {
            return base.ln_sf(za).value.exp();
        }
        let width = if self.family.is_log() {
            ln_ratio(b / self.unit - self.threshold, a / self.unit - self.threshold)
        } else {
            (b - a) / self.unit
        };
        base.interval(za, width / self.ln_sigma[group].exp()).value.exp()
    }

    /// ln f(t), −∞ outside its support.
    pub fn ln_pdf(&self, t: f64, x: &[f64], group: usize) -> f64 {
        let q = self.standardized_row(x);
        match self.z(t, &q, group) {
            None => f64::NEG_INFINITY,
            Some((y, z)) => {
                self.family.base().ln_pdf(z).value
                    - self.ln_sigma[group]
                    - self.unit.ln()
                    - if self.family.is_log() { y + self.origin.ln() } else { 0.0 }
            }
        }
    }

    /// μ of a row, in the times' units (ln of them for the families of log times).
    pub fn location(&self, x: &[f64], z: f64) -> Point {
        let q = self.standardized_row(x);
        let m = self.place(&q);
        let se = self.error(&self.gradient(&q, 0, 1.0, 0.0, 0.0));
        if self.family.is_log() {
            Point::plain(self.unit.ln() + self.origin.ln() + m, se, z)
        } else {
            Point::plain(self.origin + m, se, z).times(self.unit)
        }
    }

    /// β₀, then each covariate's coefficient, with their standard errors and intervals.
    pub fn coefficients(&self, z: f64) -> Vec<Point> {
        let k = self.location.len() - 1;
        let unit = if self.family.is_log() { 1.0 } else { self.unit };
        let zero = vec![0.0; k];
        let mut out = vec![self.location(&zero, z)];
        let raw = self.design.raw(&self.location[1..]);
        for (j, estimate) in raw.iter().enumerate() {
            // Its gradient: the j-th row of R⁻¹.
            let mut g = vec![0.0; self.covariance.as_ref().map_or(k + 1, Vec::len)];
            for i in 0..k {
                let mut e = vec![0.0; k];
                e[i] = 1.0;
                g[i + 1] = self.design.raw(&e)[j];
            }
            out.push(Point::plain(*estimate, self.error(&g), z).times(unit));
        }
        out
    }

    /// The covariance of β₀, the covariates' coefficients, ln σ (each group's, unless fixed) and λ
    /// (if estimated), in the reader's units.
    pub fn raw_covariance(&self) -> Option<Vec<Vec<f64>>> {
        let c = self.covariance.as_ref()?;
        let k = self.location.len() - 1;
        let p = c.len();
        let unit = if self.family.is_log() { 1.0 } else { self.unit };
        // The rows of the Jacobian.
        let mut j = vec![vec![0.0; p]; p];
        let zero = vec![0.0; k];
        j[0][0] = unit;
        for (slot, q) in j[0][1..].iter_mut().zip(self.standardized_row(&zero)) {
            *slot = q * unit;
        }
        for i in 0..k {
            let mut e = vec![0.0; k];
            e[i] = 1.0;
            for (row, v) in self.design.raw(&e).into_iter().enumerate() {
                j[row + 1][i + 1] = v * unit;
            }
        }
        for (i, row) in j.iter_mut().enumerate().skip(k + 1) {
            row[i] = 1.0;
        }
        if self.sizes().2 {
            j[p - 1][p - 1] = self.unit;
        }
        let half: Vec<Vec<f64>> = j.iter().map(|row| (0..p).map(|b| row.iter().zip(c).map(|(v, c)| v * c[b]).sum()).collect()).collect();
        Some(half.iter().map(|h| j.iter().map(|row| h.iter().zip(row).map(|(a, b)| a * b).sum()).collect()).collect())
    }

    /// The parameters as the reader knows them, at the covariates' row `x` and a group: shape and
    /// scale for a Weibull, scale for an exponential, location and scale for the rest, then the
    /// threshold.
    pub fn parameters(&self, x: &[f64], group: usize, z: f64) -> Vec<Parameter> {
        let q = self.standardized_row(x);
        let (_, scale_free, threshold_free) = self.sizes();
        let se_location = self.error(&self.gradient(&q, group, 1.0, 0.0, 0.0));
        let se_scale = if scale_free {
            self.error(&self.gradient(&vec![0.0; q.len()], group, 0.0, 1.0, 0.0))
        } else if self.covariance.is_some() {
            0.0
        } else {
            f64::NAN
        };
        let characteristic = Point::scaled(self.unit * self.origin * self.place(&q).exp(), se_location, z);
        let eta = self.ln_sigma[group];
        let mut out = Vec::new();
        if self.family.is_exponential() {
            out.push(Parameter { name: "scale", point: characteristic, fixed: false });
        } else if self.family.is_weibull() {
            out.push(Parameter { name: "shape", point: Point::exp(-eta, se_scale, z), fixed: !scale_free });
            out.push(Parameter { name: "scale", point: characteristic, fixed: false });
        } else {
            out.push(Parameter { name: "location", point: self.location(x, z), fixed: false });
            let unit = if self.family.is_log() { 1.0 } else { self.unit };
            out.push(Parameter { name: "scale", point: Point::exp(eta, se_scale, z).times(unit), fixed: !scale_free });
        }
        if self.family.has_threshold() {
            let se = if threshold_free {
                self.error(&self.gradient(&vec![0.0; q.len()], group, 0.0, 0.0, 1.0))
            } else if self.covariance.is_some() {
                0.0
            } else {
                f64::NAN
            };
            out.push(Parameter { name: "threshold", point: Point::plain(self.threshold, se, z).times(self.unit), fixed: !threshold_free });
        }
        out
    }

    /// A time λ + e^v from v with its gradient's parts. Its interval is in ln t when the threshold
    /// is estimated and the time is above 0 (plain below), and in ln(t − λ) when there is none or it
    /// is held.
    fn time(&self, q: &[f64], group: usize, v: f64, at_scale: f64, z: f64) -> Point {
        if !self.family.is_log() {
            let se = self.error(&self.gradient(q, group, 1.0, at_scale, 0.0));
            return Point::plain(self.origin + v, se, z).times(self.unit);
        }
        let past = self.origin * v.exp();
        if self.threshold_kind != ThresholdKind::Estimated {
            let p = Point::scaled(past, self.error(&self.gradient(q, group, 1.0, at_scale, 0.0)), z);
            let l = self.threshold;
            return Point { estimate: l + p.estimate, se: p.se, lower: l + p.lower, upper: l + p.upper }.times(self.unit);
        }
        let t = self.threshold + past;
        let se = self.error(&self.gradient(q, group, past, past * at_scale, 1.0));
        if t > 0.0 { Point { se, ..Point::scaled(t, se / t, z) } } else { Point::plain(t, se, z) }.times(self.unit)
    }

    /// The time by which a share `p` fail (`q` = 1 − p, given apart so both tails keep their digits).
    pub fn percentile(&self, p: f64, q: f64, x: &[f64], group: usize, z: f64) -> Point {
        let row = self.standardized_row(x);
        let s = self.ln_sigma[group].exp() * self.family.base().quantile(p, q);
        self.time(&row, group, self.place(&row) + s, s, z)
    }

    /// The chance of surviving past a time, and of failing by it.
    pub fn survival(&self, t: f64, x: &[f64], group: usize, z: f64) -> Chance {
        let q = self.standardized_row(x);
        let base = self.family.base();
        let Some((_, at)) = self.z(t, &q, group) else {
            let sure = |v: f64| Point { estimate: v, se: 0.0, lower: v, upper: v };
            return Chance { survival: sure(1.0), failure: sure(0.0) };
        };
        let phi = (-self.ln_sigma[group]).exp();
        let r = if self.family.is_log() { 1.0 / (t / self.unit - self.threshold) } else { 0.0 };
        let se = self.error(&self.gradient(&q, group, -phi, -at, -r * phi));
        let density = base.ln_pdf(at).value.exp();
        let survival = |z: f64| if z.is_nan() { f64::NAN } else { base.ln_sf(z).value.exp() };
        let failure = |z: f64| if z.is_nan() { f64::NAN } else { base.ln_cdf(z).value.exp() };
        Chance {
            survival: Point { estimate: survival(at), se: density * se, lower: survival(at + z * se), upper: survival(at - z * se) },
            failure: Point { estimate: failure(at), se: density * se, lower: failure(at - z * se), upper: failure(at + z * se) },
        }
    }

    /// The cumulative hazard −ln S at a place y (ln t, or t itself for a family of times as they
    /// are), without covariates or a threshold.
    pub(super) fn cumulative(&self, y: f64) -> Cumulative {
        let phi = (-self.ln_sigma[0]).exp();
        let (y, unit) =
            if self.family.is_log() { (y - self.unit.ln() - self.origin.ln(), 1.0) } else { (y / self.unit - self.origin, self.unit) };
        let z = (y - self.location[0]) * phi;
        let s = self.family.base().ln_sf(z);
        let gradient = if self.covariance.is_some() { self.gradient(&[], 0, s.d1 * phi, s.d1 * z, 0.0) } else { Vec::new() };
        let se = self.error(&gradient);
        Cumulative { hazard: -s.value, slope: -s.d1 * phi / unit, gradient, se }
    }

    /// The hazard f/S at a time: the rate at which units still running fail there. 0 at or below
    /// the threshold.
    pub fn hazard(&self, t: f64, x: &[f64], group: usize, z: f64) -> Point {
        let q = self.standardized_row(x);
        let base = self.family.base();
        let Some((y, at)) = self.z(t, &q, group) else {
            return Point { estimate: 0.0, se: 0.0, lower: 0.0, upper: 0.0 };
        };
        let phi = (-self.ln_sigma[group]).exp();
        let log = self.family.is_log();
        let r = if log { 1.0 / (t / self.unit - self.threshold) } else { 0.0 };
        let (ln_h, slope) = base.ln_hazard(at);
        let v = ln_h - self.ln_sigma[group] - if log { y + self.origin.ln() } else { 0.0 };
        let g = self.gradient(&q, group, -slope * phi, -slope * at - 1.0, r - slope * r * phi);
        Point::exp(v, self.error(&g), z).times(1.0 / self.unit)
    }

    /// The mean (MTTF); None when it is infinite (a loglogistic with σ ≥ 1).
    pub fn mean(&self, x: &[f64], group: usize, z: f64) -> Option<Point> {
        let q = self.standardized_row(x);
        let sigma = self.ln_sigma[group].exp();
        let base = self.family.base();
        let (shift, slope) = if self.family.is_log() {
            ln_moment(base, sigma)
        } else {
            let s = sigma * base.moments().0;
            (s, s)
        };
        shift.is_finite().then(|| self.time(&q, group, self.place(&q) + shift, slope, z))
    }

    /// The standard deviation; None when it is infinite (a loglogistic with σ ≥ ½).
    pub fn deviation(&self, x: &[f64], group: usize, z: f64) -> Option<Point> {
        let q = self.standardized_row(x);
        let eta = self.ln_sigma[group];
        let base = self.family.base();
        if !self.family.is_log() {
            let se = self.error(&self.gradient(&q, group, 0.0, 1.0, 0.0));
            return Some(Point::scaled(eta.exp() * base.moments().1.sqrt() * self.unit, se, z));
        }
        let (m, dm) = ln_moment(base, eta.exp());
        let (d, dd) = ln_spread(base, eta.exp());
        if !m.is_finite() || !d.is_finite() {
            return None;
        }
        let em = d.exp_m1();
        let v = self.place(&q) + m + 0.5 * em.ln();
        let se = self.error(&self.gradient(&q, group, 1.0, dm + 0.5 * dd * (1.0 + 1.0 / em), 0.0));
        Some(Point::scaled(self.unit * self.origin * v.exp(), se, z))
    }

    /// The interquartile range.
    pub fn quartile_range(&self, x: &[f64], group: usize, z: f64) -> Point {
        let q = self.standardized_row(x);
        let sigma = self.ln_sigma[group].exp();
        let base = self.family.base();
        let (z1, z3) = (base.quantile(0.25, 0.75), base.quantile(0.75, 0.25));
        let width = sigma * (z3 - z1);
        if !self.family.is_log() {
            let se = self.error(&self.gradient(&q, group, 0.0, 1.0, 0.0));
            return Point::scaled(width * self.unit, se, z);
        }
        let em = width.exp_m1();
        let v = self.place(&q) + sigma * z1;
        let se = self.error(&self.gradient(&q, group, 1.0, sigma * z1 + width * (1.0 + 1.0 / em), 0.0));
        Point::scaled(self.unit * self.origin * v.exp() * em, se, z)
    }

    /// The log-likelihood of observations under this fit, in the times' own units.
    pub fn log_likelihood_of(&self, data: &Data, covariates: &[Vec<f64>], groups: &[usize]) -> f64 {
        let base = self.family.base();
        let mut sum = Dd::ZERO;
        for (i, (o, w)) in data.iter().enumerate() {
            let x: Vec<f64> = covariates.iter().map(|c| c[i]).collect();
            let g = groups.get(i).copied().unwrap_or(0);
            let v = match o {
                Observation::Exact(t) => self.ln_pdf(t, &x, g),
                Observation::Right(t) => base.ln_sf(self.standardized(t, &x, g)).value,
                Observation::Left(t) => base.ln_cdf(self.standardized(t, &x, g)).value,
                Observation::Interval(a, b) => self.between(a, b, &x, g).ln(),
            };
            sum = sum + Dd::product(w, v);
        }
        sum.to_f64()
    }
}

impl Model<'_> {
    /// The gradient of the log-likelihood in (μ, ln σ, λ) at a fit of this model without
    /// covariates, against each parameter's standard error: near 0 at a maximum. For tests.
    pub fn gradient_at(&self, fit: &Fit) -> Result<Vec<f64>, LifeError> {
        let c = fit.covariance.as_ref().ok_or(LifeError::BadValue)?;
        let scaled: Vec<Observation> = self
            .data
            .observations
            .iter()
            .map(|o| match *o {
                Observation::Exact(t) => Observation::Exact(t / fit.unit),
                Observation::Right(t) => Observation::Right(t / fit.unit),
                Observation::Left(t) => Observation::Left(t / fit.unit),
                Observation::Interval(a, b) => Observation::Interval(a / fit.unit, b / fit.unit),
            })
            .collect();
        let problem = Problem {
            family: self.family,
            base: self.family.base(),
            log: self.family.is_log(),
            observations: scaled,
            weights: self.data.weights.clone(),
            groups: Vec::new(),
            scales: 1,
            fixed: fit.scale_fixed.then(|| fit.ln_sigma[0].exp()),
            q: Vec::new(),
            k: 0,
        };
        let free = fit.threshold_kind == ThresholdKind::Estimated;
        let mut theta = fit.location.clone();
        if !fit.scale_fixed {
            theta.push(fit.ln_sigma[0]);
        }
        if free {
            theta.push(fit.threshold);
        }
        let rows = problem.rows(fit.threshold, fit.origin);
        let (_, g, _) = problem.slopes(&rows, &theta, free);
        Ok(g.iter().enumerate().map(|(i, g)| g * c[i][i].sqrt()).collect())
    }
}
