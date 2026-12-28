//! Maximum likelihood for the life-data families with exact, right-, left- and interval-censored
//! observations and frequencies, a linear predictor in the location if there are covariates, and a
//! scale that is estimated, given or one for each group.
//!
//! - In the parameters γ = β/σ and φ = 1/σ every one of these log-likelihoods is concave (Burridge,
//!   1981: the standard densities are log-concave and z = φy − xγ is linear in them), so Newton's
//!   method with step halving climbs to the one maximum from anywhere; then Newton's method in β
//!   and ln σ, its gradient summed in double-double, polishes it until the steps are rounding.
//! - Without covariates, whether a maximum exists is settled before the search: some unit failed,
//!   no single moment agrees with every record (else σ runs to 0) and, when the records are only
//!   "failed by" and "still running at", the first are older on average than the second (else σ
//!   runs to infinity). With covariates a search that does not settle is refused.
//! - Times are fitted in units of a power of two about an origin among them, and covariates about
//!   their means, orthogonalized in double-double, so values a billion off or near 1e±150 keep
//!   their digits.
//! - The covariance is the inverse of the observed information at the maximum, for β, ln σ and λ.

use super::base::Base;
use super::family::{Data, Family, LifeError, Observation};
use super::threshold;
use crate::double_double::Dd;

/// How the scale σ is had.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale<'a> {
    Estimated,
    /// Given (Weibayes gives 1/shape).
    Fixed(f64),
    /// One for each group of observations, numbered from 0.
    ByGroup(&'a [usize]),
}

/// How the threshold λ is had, for a family with one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Threshold {
    Estimated,
    Given(f64),
}

/// A model to fit. `Model::new` gives the plain one: no covariates, everything estimated.
#[derive(Clone, Copy, Debug)]
pub struct Model<'a> {
    pub family: Family,
    pub data: &'a Data,
    /// Columns of covariates, one value an observation, without a constant (the intercept is
    /// always there): μ = β₀ + Σ βⱼxⱼ.
    pub covariates: &'a [Vec<f64>],
    pub scale: Scale<'a>,
    pub threshold: Threshold,
}

impl<'a> Model<'a> {
    pub fn new(family: Family, data: &'a Data) -> Model<'a> {
        Model { family, data, covariates: &[], scale: Scale::Estimated, threshold: Threshold::Estimated }
    }

    pub fn fit(&self) -> Result<Fit, LifeError> {
        fit(self)
    }
}

/// How a fit's threshold came about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThresholdKind {
    /// The family has none.
    None,
    /// The likelihood's own maximum, with a standard error.
    Estimated,
    /// The likelihood has no maximum inside; the threshold is the one whose fit puts the first
    /// failure where the first of so many units is expected to fail (`threshold::first_failure`),
    /// held fixed.
    FirstFailure,
    Given,
}

/// A fitted model. Its parameters are b (the location's coefficients on the centred, orthogonal
/// covariates), ln σ for each scale and λ, in the fit's own units; the methods in `estimates.rs`
/// give the reader's.
#[derive(Clone, Debug)]
pub struct Fit {
    pub family: Family,
    /// Times are fitted as t/unit, a power of two.
    pub unit: f64,
    /// y = ln((t/unit − λ)/origin) for the families of log times, t/unit − origin for the others.
    pub origin: f64,
    /// b₀ and the coefficients of the orthogonal covariates.
    pub location: Vec<f64>,
    /// ln σ, one for each scale.
    pub ln_sigma: Vec<f64>,
    /// λ/unit; 0 for a family without one.
    pub threshold: f64,
    pub threshold_kind: ThresholdKind,
    pub scale_fixed: bool,
    /// The covariance of b, then ln σ (unless fixed), then λ (if estimated); None for a fit whose
    /// parameters were given or came from least squares.
    pub covariance: Option<Vec<Vec<f64>>>,
    /// The log-likelihood in the times' own units (−∞ to ∞).
    pub log_likelihood: f64,
    /// Units, and units that failed.
    pub units: f64,
    pub failures: f64,
    pub(super) design: Design,
}

/// The covariates' centres and the triangular matrix R with x − c = q·R, q orthogonal with mean
/// square 1.
#[derive(Clone, Debug, Default)]
pub(super) struct Design {
    pub center: Vec<f64>,
    pub r: Vec<Vec<Dd>>,
}

impl Design {
    /// The orthogonal covariates of a row.
    pub fn row(&self, x: impl Fn(usize) -> f64) -> Vec<f64> {
        let k = self.center.len();
        let mut q = vec![Dd::ZERO; k];
        for j in 0..k {
            let mut v = Dd::new(x(j)) - Dd::new(self.center[j]);
            for (i, qi) in q.iter().enumerate().take(j) {
                v = v - *qi * self.r[i][j];
            }
            q[j] = v / self.r[j][j];
        }
        q.into_iter().map(Dd::to_f64).collect()
    }

    fn new(columns: &[Vec<f64>], weights: &[f64]) -> Result<Design, LifeError> {
        let k = columns.len();
        let total: f64 = weights.iter().sum();
        let mut design = Design { center: Vec::with_capacity(k), r: vec![vec![Dd::ZERO; k]; k] };
        let mut q: Vec<Vec<Dd>> = Vec::with_capacity(k);
        for (j, column) in columns.iter().enumerate() {
            if column.len() != weights.len() || column.iter().any(|v| !v.is_finite()) {
                return Err(LifeError::BadValue);
            }
            let first = column.first().copied().unwrap_or(0.0);
            let center = first
                + crate::double_double::sum(column.iter().zip(weights).map(|(v, w)| (Dd::new(*v) - Dd::new(first)).mul_f64(*w))).to_f64()
                    / total;
            design.center.push(center);
            let mut v: Vec<Dd> = column.iter().map(|x| Dd::new(*x) - Dd::new(center)).collect();
            let largest = v.iter().fold(0.0f64, |m, x| m.max(x.hi.abs()));
            if largest == 0.0 || !largest.is_finite() || largest <= 1e-14 * center.abs() {
                return Err(LifeError::Aliased(j));
            }
            let norm = |v: &[Dd]| {
                let sum = crate::double_double::sum(v.iter().zip(weights).map(|(x, w)| (*x / Dd::new(largest)).square().mul_f64(*w)));
                (sum / Dd::new(total)).sqrt() * Dd::new(largest)
            };
            let size = norm(&v).to_f64();
            // Twice, so what the first pass leaves of the earlier columns goes too.
            for _ in 0..2 {
                for (i, qi) in q.iter().enumerate() {
                    let along =
                        crate::double_double::sum(v.iter().zip(qi).zip(weights).map(|((x, q), w)| (*x * *q).mul_f64(*w))) / Dd::new(total);
                    design.r[i][j] = design.r[i][j] + along;
                    for (x, q) in v.iter_mut().zip(qi) {
                        *x = *x - along * *q;
                    }
                }
            }
            let rest = norm(&v);
            if rest.to_f64() <= 1e-9 * size {
                return Err(LifeError::Aliased(j));
            }
            design.r[j][j] = rest;
            q.push(v.into_iter().map(|x| x / rest).collect());
        }
        Ok(design)
    }

    /// R⁻¹·v: the raw coefficients from the orthogonal ones.
    pub fn raw(&self, v: &[f64]) -> Vec<f64> {
        let k = self.center.len();
        let mut out = vec![Dd::ZERO; k];
        for j in (0..k).rev() {
            let mut s = Dd::new(v[j]);
            for (i, o) in out.iter().enumerate().skip(j + 1) {
                s = s - self.r[j][i] * *o;
            }
            out[j] = s / self.r[j][j];
        }
        out.into_iter().map(Dd::to_f64).collect()
    }
}

/// One observation ready for the likelihood, for one threshold.
#[derive(Clone, Copy, Debug)]
pub(super) struct Row {
    pub kind: Kind,
    /// y, or the interval's start.
    pub y: f64,
    /// An interval's width in y.
    pub d: f64,
    /// 1/(t − λ) at y, and what it changes by over the interval (families with a threshold).
    pub r: f64,
    pub rd: f64,
    pub w: f64,
    pub group: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Exact,
    Right,
    Left,
    Interval,
    /// Says nothing (still running at a time before the threshold).
    Nothing,
}

/// The observations in the fit's units.
pub(super) struct Problem {
    pub family: Family,
    pub base: Base,
    pub log: bool,
    pub observations: Vec<Observation>,
    pub weights: Vec<f64>,
    pub groups: Vec<usize>,
    pub scales: usize,
    pub fixed: Option<f64>,
    /// The orthogonal covariates, row after row.
    pub q: Vec<f64>,
    pub k: usize,
}

/// ln(a/b) without cancellation when they are close.
pub(super) fn ln_ratio(a: f64, b: f64) -> f64 {
    let rel = (a - b) / b;
    if rel.abs() < 0.5 { rel.ln_1p() } else { a.ln() - b.ln() }
}

impl Problem {
    /// The rows for a threshold and an origin.
    pub fn rows(&self, lambda: f64, origin: f64) -> Vec<Row> {
        let at = |t: f64| if self.log { ln_ratio(t - lambda, origin) } else { t - origin };
        self.observations
            .iter()
            .zip(&self.weights)
            .enumerate()
            .map(|(i, (o, &w))| {
                let mut row =
                    Row { kind: Kind::Nothing, y: 0.0, d: 0.0, r: 0.0, rd: 0.0, w, group: self.groups.get(i).copied().unwrap_or(0) };
                let single = |row: &mut Row, kind: Kind, t: f64| {
                    row.kind = kind;
                    row.y = at(t);
                    row.r = 1.0 / (t - lambda);
                };
                match *o {
                    Observation::Exact(t) => single(&mut row, Kind::Exact, t),
                    Observation::Right(t) if !self.log || t > lambda => single(&mut row, Kind::Right, t),
                    Observation::Right(_) => {}
                    Observation::Left(t) => single(&mut row, Kind::Left, t),
                    Observation::Interval(a, b) if self.log && a <= lambda => single(&mut row, Kind::Left, b.max(a)),
                    Observation::Interval(a, b) => {
                        single(&mut row, Kind::Interval, a);
                        row.d = if self.log { ln_ratio(b - lambda, a - lambda) } else { b - a };
                        row.rd = (a - b) / ((a - lambda) * (b - lambda));
                    }
                }
                row
            })
            .collect()
    }

    fn q_row(&self, i: usize) -> &[f64] {
        &self.q[i * self.k..(i + 1) * self.k]
    }

    /// The log-likelihood at γ = b/σ and φ = 1/σ, less Σ y for the exact failures of log times.
    fn natural_value(&self, rows: &[Row], gamma: &[f64], phi: f64) -> f64 {
        let mut sum = Dd::ZERO;
        let ln_phi = phi.ln();
        for (i, row) in rows.iter().enumerate() {
            let m = gamma[0] + self.q_row(i).iter().zip(&gamma[1..]).map(|(q, g)| q * g).sum::<f64>();
            let z = phi * row.y - m;
            let v = match row.kind {
                Kind::Nothing => continue,
                Kind::Exact => self.base.ln_pdf(z).value + ln_phi,
                Kind::Right => self.base.ln_sf(z).value,
                Kind::Left => self.base.ln_cdf(z).value,
                Kind::Interval => self.base.interval(z, phi * row.d).value,
            };
            sum = sum + Dd::product(row.w, v);
        }
        let v = sum.to_f64();
        if v.is_nan() { f64::NEG_INFINITY } else { v }
    }

    /// The gradient and the negative Hessian there, φ last (left out when it is fixed).
    fn natural_slopes(&self, rows: &[Row], gamma: &[f64], phi: f64, free_phi: bool) -> (Vec<f64>, Vec<Vec<f64>>) {
        let p = self.k + 1 + usize::from(free_phi);
        let mut g = vec![Dd::ZERO; p];
        let mut h = vec![vec![Dd::ZERO; p]; p];
        let mut v = vec![0.0; p];
        for (i, row) in rows.iter().enumerate() {
            if row.kind == Kind::Nothing {
                continue;
            }
            v[0] = -1.0;
            let mut m = gamma[0];
            for ((slot, q), gj) in v[1..].iter_mut().zip(self.q_row(i)).zip(&gamma[1..]) {
                *slot = -q;
                m += q * gj;
            }
            if free_phi {
                v[self.k + 1] = row.y;
            }
            let z = phi * row.y - m;
            let (d1, d2) = match row.kind {
                Kind::Interval => {
                    let j = self.base.interval(z, phi * row.d);
                    if free_phi {
                        let f = self.k + 1;
                        g[f] = g[f] + Dd::product(row.w, j.dd * row.d);
                        for (slot, vj) in h.iter_mut().zip(&v) {
                            slot[f] = slot[f] - Dd::product(row.w, j.dad * vj * row.d);
                        }
                        h[f][f] = h[f][f] - Dd::product(row.w, (j.dad * row.y + j.ddd * row.d) * row.d);
                    }
                    (j.da, j.daa)
                }
                Kind::Exact => {
                    let j = self.base.ln_pdf(z);
                    if free_phi {
                        let f = self.k + 1;
                        g[f] = g[f] + Dd::new(row.w / phi);
                        h[f][f] = h[f][f] + Dd::new(row.w / phi / phi);
                    }
                    (j.d1, j.d2)
                }
                Kind::Right => {
                    let j = self.base.ln_sf(z);
                    (j.d1, j.d2)
                }
                _ => {
                    let j = self.base.ln_cdf(z);
                    (j.d1, j.d2)
                }
            };
            for a in 0..p {
                g[a] = g[a] + Dd::product(row.w * d1, v[a]);
                for b in a..p {
                    h[a][b] = h[a][b] - Dd::product(row.w * d2 * v[a], v[b]);
                }
            }
        }
        finish(g, h)
    }

    /// Newton's method on the concave problem from (gamma, phi): the maximum within the reach of
    /// the polishing steps, or None if it does not settle.
    pub fn climb(&self, rows: &[Row], start: (Vec<f64>, f64)) -> Option<(Vec<f64>, f64)> {
        let (mut gamma, mut phi) = start;
        let free_phi = self.fixed.is_none();
        let mut value = self.natural_value(rows, &gamma, phi);
        // If the start is out of reach of the tails, spread out until it is not.
        for _ in 0..60 {
            if value.is_finite() || !free_phi {
                break;
            }
            phi *= 0.5;
            gamma.iter_mut().for_each(|g| *g *= 0.5);
            value = self.natural_value(rows, &gamma, phi);
        }
        for _ in 0..400 {
            let (g, h) = self.natural_slopes(rows, &gamma, phi, free_phi);
            let step = solve(&h, &g)?;
            let decrement: f64 = step.iter().zip(&g).map(|(s, g)| s * g).sum();
            if !decrement.is_finite() {
                return None;
            }
            // φ stays above 0, and moves at most by a factor of 10 at a time.
            let mut t = 1.0;
            if free_phi {
                let d = step[self.k + 1];
                if phi + d < 0.1 * phi {
                    t = 0.9 * phi / -d;
                } else if phi + d > 10.0 * phi {
                    t = 9.0 * phi / d;
                }
            }
            let mut moved = false;
            for _ in 0..80 {
                let next: Vec<f64> = gamma.iter().zip(&step).map(|(g, s)| g + t * s).collect();
                let next_phi = if free_phi { phi + t * step[self.k + 1] } else { phi };
                let next_value = self.natural_value(rows, &next, next_phi);
                if next_value >= value + 1e-4 * t * decrement || (decrement < 1e-9 && next_value.is_finite()) {
                    (gamma, phi, value) = (next, next_phi, next_value);
                    moved = true;
                    break;
                }
                t *= 0.5;
            }
            if !moved {
                // Rounding hides what the step would gain.
                return (decrement < 1e-6).then_some((gamma, phi));
            }
            if decrement < 1e-9 && t == 1.0 {
                return Some((gamma, phi));
            }
            if phi > 1e13 || !phi.is_finite() {
                return None;
            }
        }
        None
    }

    /// The log-likelihood, its gradient and the negative Hessian at θ = (b, ln σ (unless fixed),
    /// λ (if free)). `rows` were made for this λ. The value leaves out the times' units.
    pub fn slopes(&self, rows: &[Row], theta: &[f64], free_threshold: bool) -> (f64, Vec<f64>, Vec<Vec<f64>>) {
        let s0 = self.k + 1;
        let scales = if self.fixed.is_some() { 0 } else { self.scales };
        let p = s0 + scales + usize::from(free_threshold);
        let l0 = p - 1;
        let mut value = Dd::ZERO;
        let mut g = vec![Dd::ZERO; p];
        let mut h = vec![vec![Dd::ZERO; p]; p];
        // First derivatives of z and of δ in θ (sparse in the scales).
        let mut dz = vec![0.0; p];
        let mut active: Vec<usize> = Vec::with_capacity(p);
        for (i, row) in rows.iter().enumerate() {
            if row.kind == Kind::Nothing {
                continue;
            }
            let eta = match self.fixed {
                Some(sigma) => sigma.ln(),
                None => theta[s0 + row.group],
            };
            let phi = (-eta).exp();
            let mut m = theta[0];
            active.clear();
            dz[0] = -phi;
            active.push(0);
            for (j, q) in self.q_row(i).iter().enumerate() {
                m += q * theta[j + 1];
                dz[j + 1] = -q * phi;
                active.push(j + 1);
            }
            let z = (row.y - m) * phi;
            let e = s0 + row.group;
            if scales > 0 {
                dz[e] = -z;
                active.push(e);
            }
            if free_threshold {
                dz[l0] = -row.r * phi;
                active.push(l0);
            }
            let (v, d1, d2) = match row.kind {
                Kind::Exact => {
                    let j = self.base.ln_pdf(z);
                    if scales > 0 {
                        g[e] = g[e] - Dd::new(row.w);
                    }
                    if free_threshold {
                        // −y's own derivatives in λ.
                        g[l0] = g[l0] + Dd::product(row.w, row.r);
                        h[l0][l0] = h[l0][l0] - Dd::product(row.w * row.r, row.r);
                    }
                    (j.value - eta - if self.log { row.y } else { 0.0 }, j.d1, j.d2)
                }
                Kind::Right => {
                    let j = self.base.ln_sf(z);
                    (j.value, j.d1, j.d2)
                }
                Kind::Interval => {
                    let delta = row.d * phi;
                    let j = self.base.interval(z, delta);
                    // δ = d·e^(−η): δ_η = −δ, δ_ηη = δ; δ_λ = −rd·φ, δ_λη = rd·φ, δ_λλ = −rd(2r + rd)φ.
                    let mut dd = [(e, 0.0), (l0, 0.0)];
                    let mut count = 0;
                    if scales > 0 {
                        dd[count] = (e, -delta);
                        count += 1;
                        h[e][e] = h[e][e] - Dd::product(row.w * j.dd, delta);
                    }
                    if free_threshold {
                        dd[count] = (l0, -row.rd * phi);
                        count += 1;
                        h[l0][l0] = h[l0][l0] + Dd::product(row.w * j.dd * phi, row.rd * (2.0 * row.r + row.rd));
                        if scales > 0 {
                            h[e][l0] = h[e][l0] - Dd::product(row.w * j.dd, row.rd * phi);
                        }
                    }
                    for (a, (ia, da)) in dd[..count].iter().enumerate() {
                        g[*ia] = g[*ia] + Dd::product(row.w * j.dd, *da);
                        for (ib, db) in &dd[a..count] {
                            h[*ia][*ib] = h[*ia][*ib] - Dd::product(row.w * j.ddd * da, *db);
                        }
                        // The mixed term, once each way.
                        for &c in &active {
                            let term = row.w * j.dad * da * dz[c];
                            let (lo, hi) = (c.min(*ia), c.max(*ia));
                            h[lo][hi] = h[lo][hi] - Dd::new(if c == *ia { 2.0 * term } else { term });
                        }
                    }
                    (j.value, j.da, j.daa)
                }
                _ => {
                    let j = self.base.ln_cdf(z);
                    (j.value, j.d1, j.d2)
                }
            };
            value = value + Dd::product(row.w, v);
            for (n, &a) in active.iter().enumerate() {
                g[a] = g[a] + Dd::product(row.w * d1, dz[a]);
                for &b in &active[n..] {
                    h[a][b] = h[a][b] - Dd::product(row.w * d2 * dz[a], dz[b]);
                }
            }
            // The second derivatives of z times ln L's first: z_bη = φx, z_ηη = z, z_ηλ = rφ, z_λλ = −r²φ.
            let w1 = row.w * d1;
            if scales > 0 {
                for a in 0..s0 {
                    h[a][e] = h[a][e] + Dd::product(w1, dz[a]);
                }
                h[e][e] = h[e][e] - Dd::product(w1, z);
                if free_threshold {
                    h[e][l0] = h[e][l0] - Dd::product(w1 * phi, row.r);
                }
            }
            if free_threshold {
                h[l0][l0] = h[l0][l0] + Dd::product(w1 * phi * row.r, row.r);
            }
        }
        let (g, h) = finish(g, h);
        (value.to_f64(), g, h)
    }

    /// Newton's method in θ from a point near a maximum until the steps are rounding: the maximum
    /// with its covariance, or None if this is no maximum. `rows_at` gives the rows for a λ.
    pub fn polish(&self, mut theta: Vec<f64>, free_threshold: bool, rows_at: &dyn Fn(f64) -> Option<Vec<Row>>) -> Option<Polished> {
        let lambda = |theta: &[f64]| if free_threshold { theta[theta.len() - 1] } else { 0.0 };
        let rows = rows_at(lambda(&theta))?;
        let (mut value, mut g, mut h) = self.slopes(&rows, &theta, free_threshold);
        let mut last = f64::INFINITY;
        for round in 0..200 {
            let inverse = invert(&h);
            let step = match &inverse {
                Some(inverse) => multiply(inverse, &g),
                None => ridge(&h, &g)?,
            };
            // Each step against its parameter's standard error.
            let size = match &inverse {
                Some(inverse) => step.iter().enumerate().map(|(i, s)| s.abs() / inverse[i][i].sqrt()).fold(0.0, f64::max),
                None => f64::INFINITY,
            };
            if size.is_nan() {
                return None;
            }
            // Down to rounding: the steps stopped shrinking, or do not matter.
            if size <= 1e-15 || (size < 1e-9 && size >= 0.25 * last) || (size < 1e-9 && round > 30) {
                return Some(Polished { theta, value, covariance: inverse? });
            }
            last = size;
            let mut t = 1.0;
            let mut moved = false;
            for _ in 0..60 {
                let next: Vec<f64> = theta.iter().zip(&step).map(|(a, s)| a + t * s).collect();
                if let Some(next_rows) = rows_at(lambda(&next)) {
                    let (v, ng, nh) = self.slopes(&next_rows, &next, free_threshold);
                    if v.is_finite() && (v >= value || size < 1e-5) {
                        (theta, value, g, h) = (next, v, ng, nh);
                        moved = true;
                        break;
                    }
                }
                t *= 0.5;
            }
            if !moved {
                return if size < 1e-7 { Some(Polished { theta, value, covariance: inverse? }) } else { None };
            }
        }
        None
    }
}

/// A maximum: θ, the log-likelihood (without the times' units) and the covariance.
pub(super) struct Polished {
    pub theta: Vec<f64>,
    pub value: f64,
    pub covariance: Vec<Vec<f64>>,
}

/// The sums as doubles, the matrix's lower half copied from its upper one.
fn finish(g: Vec<Dd>, h: Vec<Vec<Dd>>) -> (Vec<f64>, Vec<Vec<f64>>) {
    let p = g.len();
    let mut full = vec![vec![0.0; p]; p];
    for a in 0..p {
        for b in a..p {
            let v = h[a][b].to_f64();
            full[a][b] = v;
            full[b][a] = v;
        }
    }
    (g.into_iter().map(Dd::to_f64).collect(), full)
}

/// Cholesky's factor of a symmetric matrix scaled to a unit diagonal, with the scales; None when
/// it is not positive definite.
fn cholesky(a: &[Vec<f64>]) -> Option<(Vec<Vec<f64>>, Vec<f64>)> {
    let p = a.len();
    let scale: Vec<f64> = (0..p).map(|i| 1.0 / a[i][i].sqrt()).collect();
    if scale.iter().any(|s| !s.is_finite() || *s <= 0.0) {
        return None;
    }
    let mut l = vec![vec![0.0; p]; p];
    for i in 0..p {
        for j in 0..=i {
            let mut s = Dd::new(a[i][j] * scale[i] * scale[j]);
            for (x, y) in l[i][..j].iter().zip(&l[j][..j]) {
                s = s - Dd::product(*x, *y);
            }
            let s = s.to_f64();
            if i == j {
                if s.is_nan() || s <= 1e-14 * p as f64 {
                    return None;
                }
                l[i][i] = s.sqrt();
            } else {
                l[i][j] = s / l[j][j];
            }
        }
    }
    Some((l, scale))
}

fn solve(a: &[Vec<f64>], b: &[f64]) -> Option<Vec<f64>> {
    let (l, scale) = cholesky(a)?;
    let p = b.len();
    let mut x: Vec<f64> = b.iter().zip(&scale).map(|(b, s)| b * s).collect();
    for i in 0..p {
        for j in 0..i {
            x[i] -= l[i][j] * x[j];
        }
        x[i] /= l[i][i];
    }
    for i in (0..p).rev() {
        for j in i + 1..p {
            x[i] -= l[j][i] * x[j];
        }
        x[i] /= l[i][i];
    }
    Some(x.iter().zip(&scale).map(|(x, s)| x * s).collect())
}

/// The inverse of a positive definite matrix.
#[allow(clippy::needless_range_loop)]
pub(super) fn invert(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let (l, scale) = cholesky(a)?;
    let p = a.len();
    // L⁻¹, then L⁻ᵀL⁻¹.
    let mut inv = vec![vec![0.0; p]; p];
    for j in 0..p {
        for i in j..p {
            let mut s = Dd::new(if i == j { 1.0 } else { 0.0 });
            for m in j..i {
                s = s - Dd::product(l[i][m], inv[m][j]);
            }
            inv[i][j] = s.to_f64() / l[i][i];
        }
    }
    let mut out = vec![vec![0.0; p]; p];
    for i in 0..p {
        for j in 0..=i {
            let s = crate::double_double::sum((i..p).map(|m| Dd::product(inv[m][i], inv[m][j]))).to_f64() * scale[i] * scale[j];
            out[i][j] = s;
            out[j][i] = s;
        }
    }
    Some(out)
}

fn multiply(a: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    a.iter().map(|row| crate::double_double::sum(row.iter().zip(b).map(|(x, y)| Dd::product(*x, *y))).to_f64()).collect()
}

/// An uphill step where the likelihood is not concave: the Hessian's diagonal raised until it is.
fn ridge(h: &[Vec<f64>], g: &[f64]) -> Option<Vec<f64>> {
    let p = g.len();
    let size: Vec<f64> = (0..p).map(|i| h[i][i].abs().max(1e-300)).collect();
    let mut tau = 1e-3;
    for _ in 0..40 {
        let mut a = h.to_vec();
        for i in 0..p {
            a[i][i] = h[i][i] + tau * size[i];
        }
        if let Some(step) = solve(&a, g) {
            return Some(step);
        }
        tau *= 4.0;
    }
    None
}

/// The power of two at or below |x| (1 for 0).
pub(super) fn power_of_two(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return 1.0;
    }
    let e = x.abs().log2().floor().clamp(-1000.0, 1000.0) as i32;
    crate::pymath::ldexp(1.0, e)
}

/// Whether a maximum exists without covariates, for σ to be estimated (`free`) or given. Times are
/// compared as they are, so ties are exact.
fn check(problem: &Problem, free: bool) -> Result<(), LifeError> {
    let (mut exact, mut low, mut high) = ((f64::INFINITY, f64::NEG_INFINITY), f64::NEG_INFINITY, f64::INFINITY);
    let (mut exacts, mut rights, mut lefts, mut intervals) = (0usize, 0usize, 0usize, 0usize);
    for o in &problem.observations {
        match *o {
            Observation::Exact(t) => {
                exacts += 1;
                exact = (exact.0.min(t), exact.1.max(t));
            }
            Observation::Right(t) => {
                rights += 1;
                low = low.max(t);
            }
            Observation::Left(t) => {
                lefts += 1;
                high = high.min(t);
            }
            Observation::Interval(a, b) => {
                intervals += 1;
                low = low.max(a);
                high = high.min(b);
            }
        }
    }
    if exacts + lefts + intervals == 0 {
        return Err(LifeError::NoFailures);
    }
    if exacts + intervals == 0 && rights == 0 {
        return Err(LifeError::OnlyLeft);
    }
    if !free {
        return Ok(());
    }
    if exacts > 0 {
        if exact.0 == exact.1 && low <= exact.0 && exact.0 <= high {
            return Err(LifeError::PointMass);
        }
        return Ok(());
    }
    if low <= high {
        return Err(LifeError::PointMass);
    }
    if intervals == 0 {
        let origin = problem.observations.iter().find_map(|o| o.times()[0]).unwrap_or(1.0);
        let logs = problem.log && !problem.family.has_threshold();
        let at = |t: f64| if logs { ln_ratio(t, origin) } else { t - origin };
        let mean = |left: bool| {
            let (mut sum, mut weight) = (Dd::ZERO, 0.0);
            for (o, &w) in problem.observations.iter().zip(&problem.weights) {
                if let (Observation::Left(t), true) | (Observation::Right(t), false) = (*o, left) {
                    sum = sum + Dd::product(w, at(t));
                    weight += w;
                }
            }
            sum.to_f64() / weight
        };
        if mean(true) <= mean(false) {
            return Err(LifeError::NoTrend);
        }
    }
    Ok(())
}

/// A start for the climb: the failures' middle and a generous spread.
pub(super) fn start(problem: &Problem, rows: &[Row]) -> (Vec<f64>, f64) {
    let (mut lo, mut hi, mut sum, mut weight) = (f64::INFINITY, f64::NEG_INFINITY, 0.0, 0.0);
    for row in rows {
        let (a, b) = match row.kind {
            Kind::Nothing => continue,
            Kind::Interval => (row.y, row.y + row.d),
            _ => (row.y, row.y),
        };
        lo = lo.min(a);
        hi = hi.max(b);
        sum += row.w * 0.5 * (a + b);
        weight += row.w;
    }
    let sigma = problem.fixed.unwrap_or(if hi > lo { 0.4 * (hi - lo) } else { 1.0 });
    let mut gamma = vec![0.0; problem.k + 1];
    gamma[0] = sum / weight / sigma;
    (gamma, 1.0 / sigma)
}

/// The fit of a model.
fn fit(model: &Model) -> Result<Fit, LifeError> {
    let family = model.family;
    let (log, fixed) = match model.scale {
        Scale::Fixed(sigma) => (family.is_log(), Some(sigma)),
        _ => (family.is_log(), family.fixed_scale()),
    };
    if fixed.is_some_and(|s| !(s.is_finite() && s > 0.0)) || model.data.weights.len() != model.data.observations.len() {
        return Err(LifeError::BadValue);
    }
    let by_group = match model.scale {
        Scale::ByGroup(groups) if fixed.is_none() => Some(groups),
        _ => None,
    };
    if by_group.is_some_and(|g| g.len() != model.data.observations.len())
        || model.covariates.iter().any(|c| c.len() != model.data.observations.len())
    {
        return Err(LifeError::BadValue);
    }
    // The observations that say something, in units of a power of two.
    let (mut least, mut largest) = (f64::INFINITY, 0.0f64);
    for (o, w) in model.data.iter() {
        if !(w.is_finite() && w >= 0.0) || o.times().iter().flatten().any(|t| !t.is_finite()) {
            return Err(LifeError::BadValue);
        }
        if w > 0.0 {
            for t in o.times().into_iter().flatten().filter(|t| *t != 0.0) {
                (least, largest) = (least.min(t.abs()), largest.max(t.abs()));
            }
        }
    }
    let given = match model.threshold {
        Threshold::Given(lambda) if family.has_threshold() => Some(lambda),
        _ => None,
    };
    let floor = given.unwrap_or(if log && !family.has_threshold() { 0.0 } else { f64::NEG_INFINITY });
    let mut kept = Vec::new();
    let mut observations = Vec::new();
    let mut weights = Vec::new();
    let mut groups = Vec::new();
    // Log times: units of their geometric middle, so neither end leaves the doubles.
    let mut unit =
        if log && !family.has_threshold() && largest > 0.0 { power_of_two(least.sqrt() * largest.sqrt()) } else { power_of_two(largest) };
    if !log {
        // Location families: units of the times' own spread about one of them.
        let times: Vec<f64> = model.data.iter().filter(|(_, w)| *w > 0.0).flat_map(|(o, _)| o.times()).flatten().collect();
        let (lo, hi) = times.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), t| (a.min(*t), b.max(*t)));
        if hi > lo {
            unit = power_of_two(hi / 2.0 - lo / 2.0);
        }
    }
    // A threshold to estimate far from 0 against the times' spread: the times less the first, which
    // is exact when both have one sign and neither is over twice the other, or the search would stop at the times' rounding.
    let mut far = 0.0;
    if family.has_threshold() && given.is_none() {
        let times = model.data.iter().filter(|(_, w)| *w > 0.0).flat_map(|(o, _)| o.times()).flatten();
        let (lo, hi) = times.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), t| (a.min(t), b.max(t)));
        if lo < hi && ((0.0 < lo && hi <= 2.0 * lo) || (hi < 0.0 && lo >= 2.0 * hi)) {
            far = lo;
            unit = power_of_two(hi - lo);
        }
    }
    let (mut units, mut failures) = (0.0, 0.0);
    for (i, (o, w)) in model.data.iter().enumerate() {
        if w == 0.0 {
            continue;
        }
        units += w;
        if o.failed() {
            failures += w;
        }
        let scaled = match o {
            Observation::Exact(t) | Observation::Left(t) if t <= floor => {
                return Err(if given.is_some() { LifeError::ThresholdUnbounded } else { LifeError::Nonpositive });
            }
            Observation::Interval(a, b) if a > b => return Err(LifeError::BadValue),
            Observation::Interval(_, b) if b <= floor => {
                return Err(if given.is_some() { LifeError::ThresholdUnbounded } else { LifeError::Nonpositive });
            }
            // Before life can end these say nothing.
            Observation::Right(t) if t <= floor => continue,
            Observation::Exact(t) => Observation::Exact((t - far) / unit),
            Observation::Right(t) => Observation::Right((t - far) / unit),
            Observation::Left(t) => Observation::Left((t - far) / unit),
            Observation::Interval(a, b) if a == b => Observation::Exact((a - far) / unit),
            Observation::Interval(a, b) if a <= floor => Observation::Left((b - far) / unit),
            Observation::Interval(a, b) => Observation::Interval((a - far) / unit, (b - far) / unit),
        };
        kept.push(i);
        observations.push(scaled);
        weights.push(w);
        if let Some(g) = by_group {
            groups.push(g[i]);
        }
    }
    if failures == 0.0 {
        return Err(LifeError::NoFailures);
    }
    let columns: Vec<Vec<f64>> = model.covariates.iter().map(|c| kept.iter().map(|&i| c[i]).collect()).collect();
    let design = Design::new(&columns, &weights)?;
    let k = columns.len();
    let q = (0..observations.len()).flat_map(|i| design.row(|j| columns[j][i])).collect();
    let scales = groups.iter().max().map_or(1, |g| g + 1);
    // A given scale of a location family is in the times' units.
    let fixed = fixed.map(|s| if log { s } else { s / unit });
    let mut problem = Problem { family, base: family.base(), log, observations, weights, groups: Vec::new(), scales: 1, fixed, q, k };
    if k == 0 && scales == 1 {
        // A threshold and a small mean make a point mass of the exponential too.
        check(&problem, fixed.is_none() || family.has_threshold() && given.is_none())?;
    }

    let (theta, value, covariance, lambda, origin, kind) = if family.has_threshold() && given.is_none() {
        if k > 0 || scales > 1 {
            // A threshold with covariates is not estimated: give one.
            return Err(LifeError::NotConverged);
        }
        threshold::fit(&problem)?
    } else {
        let lambda = given.map_or(0.0, |v| v / unit);
        let origin = middle(&problem, lambda);
        let rows = problem.rows(lambda, origin);
        let none = if k == 0 { LifeError::NotConverged } else { LifeError::NoMaximum };
        let (gamma, phi) = problem.climb(&rows, start(&problem, &rows)).ok_or(none)?;
        let mut theta: Vec<f64> = gamma.iter().map(|g| g / phi).collect();
        if fixed.is_none() {
            theta.extend(std::iter::repeat_n(-phi.ln(), scales));
        }
        let rows = if scales > 1 {
            problem.groups = groups;
            problem.scales = scales;
            problem.rows(lambda, origin)
        } else {
            rows
        };
        let best = problem.polish(theta, false, &|_| Some(rows.clone())).ok_or(none)?;
        let kind = if family.has_threshold() { ThresholdKind::Given } else { ThresholdKind::None };
        (best.theta, best.value, best.covariance, lambda, origin, kind)
    };

    // The value in the times' own units: each exact density loses ln(unit), and in log families
    // the origin of y too.
    let exact: f64 =
        problem.observations.iter().zip(&problem.weights).filter(|(o, _)| matches!(o, Observation::Exact(_))).map(|(_, w)| w).sum();
    let shift = unit.ln() + if log { origin.ln() } else { 0.0 };
    let location = theta[..=k].to_vec();
    let ln_sigma = match fixed {
        Some(_) => vec![problem.fixed.unwrap_or(1.0).ln()],
        None => theta[k + 1..k + 1 + scales].to_vec(),
    };
    Ok(Fit {
        family,
        unit,
        origin,
        location,
        ln_sigma,
        threshold: lambda + far / unit,
        threshold_kind: kind,
        scale_fixed: fixed.is_some(),
        covariance: Some(covariance),
        log_likelihood: value - exact * shift,
        units,
        failures,
        design,
    })
}

/// A time among the observations to measure y from: the weighted median of the times named, less
/// the threshold for log times.
pub(super) fn middle(problem: &Problem, lambda: f64) -> f64 {
    let mut times: Vec<(f64, f64)> = problem
        .observations
        .iter()
        .zip(&problem.weights)
        .flat_map(|(o, w)| o.times().into_iter().flatten().map(|t| (t, *w)))
        .filter(|(t, _)| !problem.log || *t > lambda)
        .collect();
    times.sort_by(|a, b| a.0.total_cmp(&b.0));
    let half: f64 = 0.5 * times.iter().map(|(_, w)| w).sum::<f64>();
    let mut below = 0.0;
    for (t, w) in &times {
        below += w;
        if below >= half {
            return if problem.log { t - lambda } else { *t };
        }
    }
    1.0
}
