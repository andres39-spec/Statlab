//! Cox's partial likelihood (P11): its maximum over the coefficients of a proportional hazards
//! model, for rows at risk from a start time to a stop time in strata of their own, with tied events
//! by Efron's, Breslow's or Cox's own (exact) method.
//!
//! - An event time t of a stratum draws its d events from the rows at risk there (start < t ≤ stop),
//!   each with the weight r = e^η. The sums over the rows at risk come from a tree over the stratum's
//!   event times: a row adds its weight to the few nodes that cover the times it is at risk, and an
//!   event time adds up the nodes above it, so nothing is ever subtracted and the work is
//!   n log n in the rows. Each weight is a double times a power of two and each node keeps an
//!   exponent of its own, so that no η over- or underflows; the predictors' sums are in
//!   double-double, so what doubles round is only the weights themselves.
//! - The information is Σ mⱼxⱼxⱼ' less each draw's mean by its mean, mⱼ the row's fitted number of
//!   events (its weight times the baseline hazard over the times it is at risk).
//! - The exact method's sum over the subsets of d of the rows at risk is the chance that d of
//!   independent trials succeed, the trials' odds scaled so that d is what they expect, with the
//!   subsets' mean and covariance carried along; no term is negative and none overflows.
//! - ln L is concave: Newton's method with step halving finds its maximum when it has one. It has
//!   none (the coefficients run off to infinity) exactly when some direction c ranks every event at or
//!   above every row at risk with it: c'xᵢ ≥ c'xⱼ. Newton's steps then settle on such a direction,
//!   and the fit is refused only once one of them passes that test, row by row.
//! - A column that the ones before it determine within every risk set is aliased, and left out.
//!
//! Held to mpmath at 40 digits, from the definitions (`scripts/references/coxRegression.py`).

#![allow(clippy::needless_range_loop, reason = "matrices, read by row and column as their formulas are")]

use crate::double_double::{Dd, sum};
use crate::least_squares::ALIAS_TOLERANCE;
use crate::pymath::ldexp;

/// ln 2, to 32 digits.
const LN_2: Dd = Dd { hi: std::f64::consts::LN_2, lo: 2.319_046_813_846_299_6e-17 };

/// The most Newton steps: a fit that has a maximum takes about 6, or one for every e-fold of a
/// relative risk that only a sliver of the data bounds.
const MOST_STEPS: usize = 200;

/// The most halvings of a step.
const MOST_HALVINGS: usize = 60;

/// The Newton decrement (the last step in standard errors) that ends the fit.
const CONVERGED: f64 = 1e-13;

/// A decrement below this that no longer halves is rounding.
const STAGNANT: f64 = 1e-9;

/// Steps that move no x'b by more than this against another are safe to take whole.
const SMALL_MOVE: f64 = 0.25;

/// The first steps at which a runaway direction is looked for, and how far one may rank a row at
/// risk above an event (in units of x'b a step) and still count as ranking it no higher: the parts
/// of a step that still settle shrink by e a step.
const LOOK_FROM: usize = 6;
const LEVEL: f64 = 1e-10;

/// Rows a step moves this near each other, of the farthest it moves two apart, may be meant to stay
/// level: the exact method's information keeps fewer digits as the odds grow lopsided.
const NEARLY: f64 = 1e-6;

/// The most products an evaluation of the exact method may take.
pub const MOST_EXACT: f64 = 3e7;

/// How tied events share the rows at risk with them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ties {
    Efron,
    Breslow,
    Exact,
}

/// Why a fit cannot be given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoxError {
    /// No row has an event.
    NoEvents,
    /// No column varies among the rows at risk together.
    NothingToCompare,
    /// Some direction ranks every event at or above every row at risk with it.
    Separated,
    /// The exact method would take too long.
    TooManyTies,
    NotConverged,
}

/// The rows: when each comes under observation (from the beginning when not given), when it leaves,
/// whether with an event, and its stratum, 0, 1, ….
pub struct Rows<'a> {
    pub start: Option<&'a [f64]>,
    pub stop: &'a [f64],
    pub event: &'a [bool],
    pub stratum: &'a [usize],
}

/// A stratum's event times and the times each of its rows is at risk.
#[derive(Clone)]
struct Stratum {
    /// Its number among the strata given.
    place: usize,
    times: Vec<f64>,
    /// (row, first event time at risk, one past the last), rows never at risk left out.
    spans: Vec<(usize, usize, usize)>,
    /// The rows with an event at each time.
    dead: Vec<Vec<usize>>,
    at_risk: Vec<usize>,
}

/// An event time of a stratum.
#[derive(Debug, Clone, PartialEq)]
pub struct EventTime {
    pub stratum: usize,
    pub time: f64,
    pub events: usize,
    pub at_risk: usize,
}

/// A value kept as a mantissa and a power of two.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scaled {
    pub value: Dd,
    pub exponent: i64,
}

impl Scaled {
    const ZERO: Scaled = Scaled { value: Dd::ZERO, exponent: 0 };

    pub fn to_f64(self) -> f64 {
        ldexp(self.value.to_f64(), self.exponent.clamp(-5000, 5000) as i32)
    }

    fn add(self, other: Scaled) -> Scaled {
        if self.value == Dd::ZERO {
            return other;
        }
        if other.value == Dd::ZERO {
            return self;
        }
        let exponent = self.exponent.max(other.exponent);
        let value = shifted(self.value, self.exponent - exponent) + shifted(other.value, other.exponent - exponent);
        Scaled { value, exponent }
    }

    fn times(self, m: f64, exponent: i64) -> Dd {
        shifted(self.value.mul_f64(m), self.exponent.saturating_add(exponent))
    }
}

/// v·2^k.
fn shifted(v: Dd, k: i64) -> Dd {
    if k == 0 {
        v
    } else if (-1000..=1000).contains(&k) {
        let factor = f64::from_bits(((1023 + k) as u64) << 52);
        Dd { hi: v.hi * factor, lo: v.lo * factor }
    } else {
        v.scale(k.clamp(-5000, 5000) as i32)
    }
}

/// e^η as a double times a power of two.
fn weight(eta: Dd) -> (f64, i64) {
    let k = (eta.hi / std::f64::consts::LN_2).round();
    // Past any risk a fit passes through, where a step this far is halved.
    if k.is_nan() || k.abs() >= 1e12 {
        return (f64::NAN, 0);
    }
    let rest = eta - LN_2.mul_f64(k);
    (rest.hi.exp() * (1.0 + rest.lo), k as i64)
}

/// Rows of `width` sums, each row with its exponent.
struct Sums {
    width: usize,
    exponent: Vec<i64>,
    values: Vec<Dd>,
}

const EMPTY: i64 = i64::MIN;

impl Sums {
    fn new(count: usize, width: usize) -> Sums {
        Sums { width, exponent: vec![EMPTY; count], values: vec![Dd::ZERO; count * width] }
    }

    fn row(&self, at: usize) -> &[Dd] {
        &self.values[at * self.width..(at + 1) * self.width]
    }

    /// Readies a row for values of this exponent; what they must be scaled by.
    fn ready(&mut self, at: usize, exponent: i64) -> i64 {
        let own = self.exponent[at];
        if own == EMPTY {
            self.exponent[at] = exponent;
            return 0;
        }
        if exponent > own {
            let down = own - exponent;
            for v in &mut self.values[at * self.width..(at + 1) * self.width] {
                *v = shifted(*v, down);
            }
            self.exponent[at] = exponent;
            return 0;
        }
        exponent - own
    }

    /// Adds m·2^exponent·(1, x).
    fn add_weighted(&mut self, at: usize, m: f64, exponent: i64, x: &[Dd]) {
        let down = self.ready(at, exponent);
        let m = shifted(Dd::new(m), down).hi;
        let row = &mut self.values[at * self.width..(at + 1) * self.width];
        row[0] = row[0] + Dd::new(m);
        for (sum, &v) in row[1..].iter_mut().zip(x) {
            *sum = *sum + v.mul_f64(m);
        }
    }

    /// Adds another of its own rows to a row.
    fn add_row(&mut self, to: usize, from: usize) {
        if self.exponent[from] == EMPTY {
            return;
        }
        let down = self.ready(to, self.exponent[from]);
        for j in 0..self.width {
            let v = shifted(self.values[from * self.width + j], down);
            let into = &mut self.values[to * self.width + j];
            *into = *into + v;
        }
    }
}

/// The nodes that cover [lo, hi) in a tree whose leaves start at `size`.
fn cover(size: usize, lo: usize, hi: usize, mut each: impl FnMut(usize)) {
    let (mut lo, mut hi) = (lo + size, hi + size);
    while lo < hi {
        if lo & 1 == 1 {
            each(lo);
            lo += 1;
        }
        if hi & 1 == 1 {
            hi -= 1;
            each(hi);
        }
        lo >>= 1;
        hi >>= 1;
    }
}

/// ln L, its gradient and the information (the negative of its second derivatives).
#[derive(Debug, Clone)]
pub struct Moments {
    pub log_likelihood: Dd,
    pub score: Vec<Dd>,
    pub information: Vec<Vec<Dd>>,
}

/// An event time's part of the baseline: Σ 1/φ over its draws, for rows without an event there and
/// for those with one (Efron's draw l counts those by 1 − l/d), Σ 1/φ², and Σ x̄/φ for each.
struct Jump {
    all: Scaled,
    dead: Scaled,
    squares: Scaled,
    means: Vec<Scaled>,
    dead_means: Vec<Scaled>,
    /// The mean of the draws' x̄.
    average: Vec<Dd>,
}

/// The rows' design, ready to fit.
#[derive(Clone)]
pub struct Cox {
    n: usize,
    p: usize,
    ties: Ties,
    event: Vec<bool>,
    strata: Vec<Stratum>,
    /// Row by row, each column less its mean and in units of a power of two.
    x: Vec<Dd>,
    /// Each kept column's place among those given, mean and power of two.
    kept: Vec<usize>,
    means: Vec<Dd>,
    shifts: Vec<i32>,
    /// The columns' covariance within the risk sets, and, for the exact method, its lower root L and
    /// each row's L⁻¹x.
    within: Vec<Vec<Dd>>,
    root: Vec<Vec<Dd>>,
    apart: Vec<Dd>,
}

/// A fit: the coefficients in the columns' own units, and what the partial likelihood says there
/// and at 0.
#[derive(Debug, Clone)]
pub struct CoxFit {
    /// In the fit's units: see `Cox::coefficient`.
    pub beta: Vec<Dd>,
    pub at_zero: Moments,
    pub at_maximum: Moments,
    /// The inverse of the information, in the fit's units.
    pub inverse: Vec<Vec<Dd>>,
    pub steps: usize,
}

/// The rows of the residuals: each row's fitted number of events and the part of the score's
/// gradient that is its own.
pub struct RowParts {
    pub expected: Vec<f64>,
    /// H₀ at the row's start times e^η (0 without start times).
    pub entry: Vec<f64>,
    /// The score residuals, row by row, in the fit's units.
    pub score: Vec<Vec<Dd>>,
}

/// An event's Schoenfeld residual: its row, its place among `Cox::event_times`, and its x less the
/// mean its time's draws expect, in the fit's units.
#[derive(Debug, Clone, PartialEq)]
pub struct Schoenfeld {
    pub row: usize,
    pub time: usize,
    pub residual: Vec<Dd>,
}

/// The baseline hazard for a setting x: at each event time, H, the variance of ln H, and what
/// both rest on.
#[derive(Debug, Clone, PartialEq)]
pub struct BaselineStep {
    pub at: EventTime,
    pub hazard: f64,
    pub log_variance: f64,
}

impl Cox {
    /// Reads the rows and the columns of the design (without a constant), and leaves out the
    /// columns aliased with the ones before them.
    pub fn new(rows: &Rows, columns: &[Vec<Dd>], ties: Ties) -> Result<Cox, CoxError> {
        let n = rows.stop.len();
        if !rows.event.iter().any(|&e| e) {
            return Err(CoxError::NoEvents);
        }
        let strata = strata(rows);
        let mut risk: Vec<usize> = strata.iter().flat_map(|s| s.spans.iter().map(|span| span.0)).collect();
        risk.sort_unstable();
        let p = columns.len();
        let (mut x, mut means, mut shifts) = (vec![Dd::ZERO; n * p], Vec::new(), Vec::new());
        for (j, column) in columns.iter().enumerate() {
            let mean = sum(risk.iter().map(|&i| column[i])) / Dd::new(risk.len() as f64);
            // The mean again, of what is left, so that columns far from 0 keep their digits.
            let mean = mean + sum(risk.iter().map(|&i| column[i] - mean)) / Dd::new(risk.len() as f64);
            let most = risk.iter().map(|&i| (column[i] - mean).abs().hi).fold(0.0, f64::max);
            let shift = if most > 0.0 && most.is_finite() { -(most.log2().floor() as i32) } else { 0 };
            for i in 0..n {
                x[i * p + j] = (column[i] - mean).scale(shift);
            }
            means.push(mean);
            shifts.push(shift);
        }
        let (within, root, apart) = (Vec::new(), Vec::new(), Vec::new());
        let mut all = Cox { n, p, ties, event: rows.event.to_vec(), strata, x, kept: (0..p).collect(), means, shifts, within, root, apart };
        let kept = all.unaliased();
        if p > 0 && kept.is_empty() {
            return Err(CoxError::NothingToCompare);
        }
        if ties == Ties::Exact && all.exact_cost(kept.len()) > MOST_EXACT {
            return Err(CoxError::TooManyTies);
        }
        Ok(all.only(&kept))
    }

    /// The model of some of its columns, by their places among those kept.
    pub fn only(&self, columns: &[usize]) -> Cox {
        let p = columns.len();
        let x: Vec<Dd> = (0..self.n).flat_map(|i| columns.iter().map(move |&j| self.x[i * self.p + j])).collect();
        let within: Vec<Vec<Dd>> = columns.iter().map(|&a| columns.iter().map(|&b| self.within[a][b]).collect()).collect();
        // The exact method works in doubles, on columns that hardly move together, so that those that
        // nearly do (x and x², far from 0) keep their digits.
        let (mut root, mut apart) = (Vec::new(), Vec::new());
        if self.ties == Ties::Exact {
            root = cholesky(&within)
                .unwrap_or_else(|| (0..p).map(|a| (0..p).map(|b| Dd::new(f64::from(u8::from(a == b)))).collect()).collect());
            apart = x.chunks(p.max(1)).flat_map(|row| forward(&root, row)).collect();
        }
        Cox {
            p,
            x,
            within,
            root,
            apart,
            kept: columns.iter().map(|&j| self.kept[j]).collect(),
            means: columns.iter().map(|&j| self.means[j]).collect(),
            shifts: columns.iter().map(|&j| self.shifts[j]).collect(),
            event: self.event.clone(),
            strata: self.strata.clone(),
            ..*self
        }
    }

    /// The columns kept, by their places among those given.
    pub fn kept(&self) -> &[usize] {
        &self.kept
    }

    /// A kept column's coefficient in its own units, from the fit's.
    pub fn coefficient(&self, j: usize, value: Dd) -> f64 {
        value.scale(self.shifts[j]).to_f64()
    }

    /// The power of two between a kept column's units and the fit's.
    pub fn shift(&self, j: usize) -> i32 {
        self.shifts[j]
    }

    /// A setting (a row of the columns given) in the fit's units.
    pub fn setting(&self, row: &[Dd]) -> Vec<Dd> {
        self.kept.iter().enumerate().map(|(j, &from)| (row[from] - self.means[j]).scale(self.shifts[j])).collect()
    }

    /// Every event time, stratum by stratum.
    pub fn event_times(&self) -> Vec<EventTime> {
        self.strata
            .iter()
            .flat_map(|s| {
                (0..s.times.len()).map(|k| EventTime { stratum: s.place, time: s.times[k], events: s.dead[k].len(), at_risk: s.at_risk[k] })
            })
            .collect()
    }

    fn row(&self, i: usize) -> &[Dd] {
        &self.x[i * self.p..(i + 1) * self.p]
    }

    /// x'b of a row or a setting in the fit's units.
    pub fn predictor(&self, x: &[Dd], b: &[Dd]) -> Dd {
        x.iter().zip(b).fold(Dd::ZERO, |acc, (&v, &b)| acc + v * b)
    }

    /// Each row's x'b.
    pub fn predictors(&self, b: &[Dd]) -> Vec<Dd> {
        (0..self.n).map(|i| self.predictor(self.row(i), b)).collect()
    }

    /// The columns no earlier ones determine within every risk set: what is left of a column's
    /// sum of squares there, after the columns before it, against its spread over all the rows.
    fn unaliased(&mut self) -> Vec<usize> {
        let p = self.p;
        let zero = vec![Dd::ZERO; p];
        let (moments, sizes) = self.evaluate_with(&zero, Ties::Breslow, None, self.ties == Ties::Exact);
        let mut a = moments.information;
        self.within = a.clone();
        let mut kept = Vec::new();
        for j in 0..p {
            if a[j][j].hi.is_nan() || a[j][j].hi <= ALIAS_TOLERANCE * ALIAS_TOLERANCE * sizes[j] {
                continue;
            }
            kept.push(j);
            for r in j + 1..p {
                let factor = a[r][j] / a[j][j];
                for c in j + 1..p {
                    let v = a[j][c];
                    a[r][c] = a[r][c] - factor * v;
                }
            }
        }
        kept
    }

    /// The products an evaluation of the exact method takes at its tied times.
    fn exact_cost(&self, p: usize) -> f64 {
        let p = p as f64;
        let each = 1.0 + p + 0.5 * p * (p + 1.0);
        self.strata
            .iter()
            .flat_map(|s| s.dead.iter().zip(&s.at_risk))
            .filter(|(dead, _)| dead.len() > 1)
            .map(|(dead, &r)| r as f64 * dead.len().min(r - dead.len()) as f64 * each)
            .sum()
    }

    /// ln L with its derivatives at b.
    pub fn moments(&self, b: &[Dd]) -> Moments {
        self.evaluate_with(b, self.ties, None, false).0
    }

    /// The score and the information with each event time weighed by `g`, one value for each of
    /// `event_times`.
    pub fn weighed(&self, b: &[Dd], g: &[Dd]) -> Moments {
        self.evaluate_with(b, self.ties, Some(g), false).0
    }

    /// The moments, and each column's Σ mⱼxⱼ²; `skip_whole` leaves out the times where every row at
    /// risk has the event, which say nothing under the exact method.
    fn evaluate_with(&self, b: &[Dd], ties: Ties, g: Option<&[Dd]>, skip_whole: bool) -> (Moments, Vec<f64>) {
        let p = self.p;
        let mut value = Dd::ZERO;
        let mut score = vec![Dd::ZERO; p];
        let mut info = vec![Dd::ZERO; p * p];
        let mut sizes = vec![Dd::ZERO; p];
        let mut offset = 0;
        let mut mean = vec![Dd::ZERO; p];
        for stratum in &self.strata {
            let m = stratum.times.len();
            let size = m.next_power_of_two();
            let eta: Vec<Dd> = stratum.spans.iter().map(|&(i, ..)| self.predictor(self.row(i), b)).collect();
            let weights: Vec<(f64, i64)> = eta.iter().map(|&e| weight(e)).collect();
            let (at_risk, dead) = self.risk_sums(stratum, size, &weights);
            // Each time's Σ 1/φ, and its part for the rows with an event there.
            let mut hazard = vec![Scaled::ZERO; 2 * size];
            let mut own = vec![Scaled::ZERO; m];
            for k in 0..m {
                let d = stratum.dead[k].len();
                if skip_whole && d == stratum.at_risk[k] {
                    continue;
                }
                let w = g.map_or(Dd::ONE, |g| g[offset + k]);
                for &i in &stratum.dead[k] {
                    for (s, &v) in score.iter_mut().zip(self.row(i)) {
                        *s = *s + w * v;
                    }
                }
                if ties == Ties::Exact && d > 1 {
                    let (log_sum, centre, cov) = self.subsets(stratum, k, &eta);
                    value = value - log_sum;
                    for a in 0..p {
                        score[a] = score[a] - w * centre[a];
                        for c in a..p {
                            info[a * p + c] = info[a * p + c] + w * cov[a * p + c];
                        }
                    }
                    continue;
                }
                let exponent = at_risk.exponent[size + k];
                let sums = at_risk.row(size + k);
                let theirs = dead.row(k);
                let down = dead.exponent[k] - exponent;
                for l in 0..d {
                    let share = if ties == Ties::Efron && l > 0 { Dd::new(l as f64) / Dd::new(d as f64) } else { Dd::ZERO };
                    let less = |v: Dd, t: Dd| if l > 0 && ties == Ties::Efron { v - share * shifted(t, down) } else { v };
                    let phi = less(sums[0], theirs[0]);
                    let inverse = Dd::ONE / phi;
                    value = value - (Dd::new(phi.hi.ln()) + Dd::new(phi.lo / phi.hi) + LN_2.mul_f64(exponent as f64));
                    for a in 0..p {
                        mean[a] = less(sums[a + 1], theirs[a + 1]) * inverse;
                    }
                    for a in 0..p {
                        let t = w * mean[a];
                        score[a] = score[a] - t;
                        for c in a..p {
                            info[a * p + c] = info[a * p + c] - t * mean[c];
                        }
                    }
                    let step = Scaled { value: w * inverse, exponent: -exponent };
                    hazard[size + k] = hazard[size + k].add(step);
                    own[k] = own[k].add(Scaled { value: step.value * (Dd::ONE - share), ..step });
                }
            }
            value = value
                + sum(stratum
                    .spans
                    .iter()
                    .zip(&eta)
                    .filter(|((i, _, hi), _)| self.event[*i] && !(skip_whole && stratum.dead[hi - 1].len() == stratum.at_risk[hi - 1]))
                    .map(|(_, &e)| e));
            for node in (1..size).rev() {
                hazard[node] = hazard[2 * node].add(hazard[2 * node + 1]);
            }
            for (&(i, lo, hi), &(m, k)) in stratum.spans.iter().zip(&weights) {
                let mut total = Scaled::ZERO;
                let to = if self.event[i] { hi - 1 } else { hi };
                cover(size, lo, to, |node| total = total.add(hazard[node]));
                if self.event[i] {
                    total = total.add(own[hi - 1]);
                }
                let mass = total.times(m, k);
                if mass == Dd::ZERO {
                    continue;
                }
                let x = self.row(i);
                for a in 0..p {
                    if x[a] == Dd::ZERO {
                        continue;
                    }
                    let t = mass * x[a];
                    sizes[a] = sizes[a] + t * x[a];
                    for c in a..p {
                        info[a * p + c] = info[a * p + c] + t * x[c];
                    }
                }
            }
            offset += m;
        }
        let information = (0..p).map(|a| (0..p).map(|c| info[a.min(c) * p + a.max(c)]).collect()).collect();
        (Moments { log_likelihood: value, score, information }, sizes.iter().map(|v| v.to_f64()).collect())
    }

    /// Σ r(1, x) over the rows at risk at each event time (at the leaves from `size` on), and over
    /// the events there.
    fn risk_sums(&self, stratum: &Stratum, size: usize, weights: &[(f64, i64)]) -> (Sums, Sums) {
        let p = self.p;
        let mut at_risk = Sums::new(2 * size, p + 1);
        let mut dead = Sums::new(stratum.times.len(), p + 1);
        for (&(i, lo, hi), &(m, k)) in stratum.spans.iter().zip(weights) {
            cover(size, lo, hi, |node| at_risk.add_weighted(node, m, k, self.row(i)));
            if self.event[i] {
                dead.add_weighted(hi - 1, m, k, self.row(i));
            }
        }
        for node in 1..size {
            at_risk.add_row(2 * node, node);
            at_risk.add_row(2 * node + 1, node);
        }
        (at_risk, dead)
    }

    /// Over the subsets of d of the rows at risk at an event time, each with the weight of its rows'
    /// product: ln of the weights' sum, and the mean and covariance of the subsets' sums of x.
    fn subsets(&self, stratum: &Stratum, k: usize, eta: &[Dd]) -> (Dd, Vec<Dd>, Vec<Dd>) {
        let p = self.p;
        let members: Vec<usize> = (0..stratum.spans.len()).filter(|&s| stratum.spans[s].1 <= k && k < stratum.spans[s].2).collect();
        let r = members.len();
        let d = stratum.dead[k].len();
        // A subset of d leaves one of r − d out: the smaller of the two is drawn.
        let out = 2 * d > r;
        let (sign, size) = if out { (-1.0, r - d) } else { (1.0, d) };
        let total_eta = sum(members.iter().map(|&s| eta[s]));
        let total_x: Vec<Dd> = (0..p).map(|a| sum(members.iter().map(|&s| self.row(stratum.spans[s].0)[a]))).collect();
        if size == 0 {
            return (total_eta, total_x, vec![Dd::ZERO; p * p]);
        }
        let top = members.iter().map(|&s| sign * eta[s].hi).fold(f64::NEG_INFINITY, f64::max);
        let odds: Vec<f64> = members.iter().map(|&s| (sign * eta[s].hi - top) + sign * eta[s].lo).collect();
        // The odds' common factor e^tilt that expects `size` successes, by bisection.
        let expected = |tilt: f64| odds.iter().map(|&o| 1.0 / (1.0 + (-(tilt + o)).exp())).sum::<f64>();
        let least = odds.iter().copied().fold(f64::INFINITY, f64::min);
        let (mut low, mut high) = (-(r as f64).ln() - 1.0, 40.0 + (r as f64).ln() - least);
        for _ in 0..60 {
            let middle = 0.5 * (low + high);
            if expected(middle) < size as f64 { low = middle } else { high = middle }
        }
        let tilt = 0.5 * (low + high);
        let chance: Vec<f64> = odds.iter().map(|&o| 1.0 / (1.0 + (-(tilt + o)).exp())).collect();
        let miss: Vec<f64> = odds.iter().map(|&o| 1.0 / (1.0 + (tilt + o).exp())).collect();
        let weight = chance.iter().sum::<f64>();
        // On the rows' L⁻¹x, taken back to x at the end.
        let y = |s: usize, a: usize| self.apart[stratum.spans[s].0 * p + a];
        let centre: Vec<Dd> =
            (0..p).map(|a| sum(members.iter().zip(&chance).map(|(&s, &c)| y(s, a).mul_f64(c))) / Dd::new(weight)).collect();
        let width = 1 + p + p * (p + 1) / 2;
        let mut table = vec![0.0; (size + 1) * width];
        table[0] = 1.0;
        let mut v = vec![0.0; p];
        for (j, &s) in members.iter().enumerate() {
            for (a, v) in v.iter_mut().enumerate() {
                *v = (y(s, a) - centre[a]).to_f64();
            }
            let (hit, miss) = (chance[j], miss[j]);
            for count in (0..=size.min(j + 1)).rev() {
                let (before, now) = table.split_at_mut(count * width);
                let now = &mut now[..width];
                if count == 0 {
                    now[0] *= miss;
                    continue;
                }
                let from = &before[(count - 1) * width..];
                now[0] = miss * now[0] + hit * from[0];
                for a in 0..p {
                    now[1 + a] = miss * now[1 + a] + hit * (from[1 + a] + v[a] * from[0]);
                }
                let mut at = 1 + p;
                for a in 0..p {
                    for c in a..p {
                        now[at] = miss * now[at] + hit * (from[at] + v[a] * from[1 + c] + v[c] * from[1 + a] + v[a] * v[c] * from[0]);
                        at += 1;
                    }
                }
            }
        }
        let last = &table[size * width..];
        let chance_of = last[0];
        let softplus = |z: f64| if z > 0.0 { z + (-z).exp().ln_1p() } else { z.exp().ln_1p() };
        let log_sum = Dd::new(chance_of.ln()) + sum(odds.iter().map(|&o| Dd::new(softplus(tilt + o)))) - Dd::product(size as f64, tilt)
            + Dd::product(size as f64, top);
        let means: Vec<f64> = (0..p).map(|a| last[1 + a] / chance_of).collect();
        let mut own = vec![Dd::ZERO; p * p];
        let mut at = 1 + p;
        for a in 0..p {
            for c in a..p {
                own[a * p + c] = Dd::new(last[at] / chance_of - means[a] * means[c]);
                own[c * p + a] = own[a * p + c];
                at += 1;
            }
        }
        let back = |v: &dyn Fn(usize) -> Dd, a: usize| (0..=a).fold(Dd::ZERO, |acc, k| acc + self.root[a][k] * v(k));
        let mean: Vec<Dd> = (0..p).map(|a| back(&|k| centre[k].mul_f64(size as f64) + Dd::new(means[k]), a)).collect();
        let half: Vec<Dd> = (0..p * p).map(|at| back(&|k| own[k * p + at % p], at / p)).collect();
        let cov: Vec<Dd> = (0..p * p).map(|at| back(&|k| half[at / p * p + k], at % p)).collect();
        if out { (total_eta + log_sum, (0..p).map(|a| total_x[a] - mean[a]).collect(), cov) } else { (log_sum, mean, cov) }
    }

    /// The maximum of the partial likelihood.
    pub fn fit(&self) -> Result<CoxFit, CoxError> {
        let p = self.p;
        let mut b = vec![Dd::ZERO; p];
        let at_zero = self.moments(&b);
        let mut now = at_zero.clone();
        let mut last = f64::INFINITY;
        let mut steps = 0;
        loop {
            if p == 0 {
                break;
            }
            steps += 1;
            if steps > MOST_STEPS {
                return Err(CoxError::NotConverged);
            }
            let Some(root) = cholesky(&now.information) else { return Err(CoxError::NotConverged) };
            let step = solve(&root, &now.score);
            let decrement = step.iter().zip(&now.score).fold(Dd::ZERO, |acc, (&s, &u)| acc + s * u).to_f64().max(0.0).sqrt();
            if !decrement.is_finite() {
                return Err(CoxError::NotConverged);
            }
            let moves: Vec<f64> = self.predictors(&step).iter().map(|v| v.to_f64()).collect();
            let farthest = self.farthest(&moves);
            if steps >= LOOK_FROM && farthest > SMALL_MOVE && self.certain(&step, &moves, farthest) {
                return Err(CoxError::Separated);
            }
            let mut scale = 1.0;
            let mut halvings = 0;
            let (next, there) = loop {
                let next: Vec<Dd> = b.iter().zip(&step).map(|(&b, &s)| b + s.mul_f64(scale)).collect();
                let there = self.moments(&next);
                let rise = (there.log_likelihood - now.log_likelihood).to_f64();
                if farthest * scale <= SMALL_MOVE || rise >= 0.0 {
                    break (next, there);
                }
                halvings += 1;
                if halvings > MOST_HALVINGS {
                    return Err(CoxError::NotConverged);
                }
                scale *= 0.5;
            };
            b = next;
            now = there;
            let done = decrement <= CONVERGED || (decrement < STAGNANT && decrement > 0.5 * last);
            if done && farthest <= SMALL_MOVE {
                break;
            }
            last = decrement;
        }
        let inverse = if p == 0 { Vec::new() } else { inverse(&now.information).ok_or(CoxError::NotConverged)? };
        Ok(CoxFit { beta: b, at_zero, at_maximum: now, inverse, steps })
    }

    /// The farthest a step moves two rows of a stratum apart.
    fn farthest(&self, moves: &[f64]) -> f64 {
        self.strata
            .iter()
            .map(|s| {
                let (lo, hi) =
                    s.spans.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &(i, ..)| (lo.min(moves[i]), hi.max(moves[i])));
                if lo <= hi { hi - lo } else { 0.0 }
            })
            .fold(0.0, f64::max)
    }

    /// Whether the step shows that ln L rises without end: as it is, or, since rounding can leave
    /// rows it should hold level a little apart, once the rows it moves nearly alike are held level
    /// exactly (what is left of the step at right angles to their differences).
    fn certain(&self, step: &[Dd], moves: &[f64], farthest: f64) -> bool {
        if self.runs_off(moves, LEVEL) {
            return true;
        }
        if !self.runs_off(moves, NEARLY * farthest) {
            return false;
        }
        let mut basis: Vec<Vec<Dd>> = Vec::new();
        let dot = |a: &[Dd], b: &[Dd]| a.iter().zip(b).fold(Dd::ZERO, |acc, (&a, &b)| acc + a * b);
        let clear = |v: &mut [Dd], basis: &[Vec<Dd>]| {
            for u in basis {
                let along = dot(v, u);
                v.iter_mut().zip(u).for_each(|(v, &u)| *v = *v - along * u);
            }
        };
        for s in &self.strata {
            let mut order: Vec<usize> = s.spans.iter().map(|&(i, ..)| i).collect();
            order.sort_by(|&a, &b| moves[a].total_cmp(&moves[b]));
            for pair in order.windows(2) {
                if basis.len() == self.p {
                    return false;
                }
                if moves[pair[1]] - moves[pair[0]] > NEARLY * farthest {
                    continue;
                }
                let mut gap: Vec<Dd> = self.row(pair[1]).iter().zip(self.row(pair[0])).map(|(&a, &b)| a - b).collect();
                let size = dot(&gap, &gap).hi.sqrt();
                clear(&mut gap, &basis);
                clear(&mut gap, &basis);
                let left = dot(&gap, &gap).sqrt();
                if left.hi > (1e-12 * size).max(1e-14) {
                    basis.push(gap.into_iter().map(|v| v / left).collect());
                }
            }
        }
        let mut level = step.to_vec();
        clear(&mut level, &basis);
        clear(&mut level, &basis);
        let moves: Vec<f64> = self.predictors(&level).iter().map(|v| v.to_f64()).collect();
        self.farthest(&moves) > 0.1 * farthest && self.runs_off(&moves, LEVEL)
    }

    /// Whether a direction ranks every event at or above every row at risk with it (under the exact
    /// method, every row that has no event then), so that ln L rises along it without end.
    fn runs_off(&self, moves: &[f64], level: f64) -> bool {
        self.strata.iter().all(|s| {
            let m = s.times.len();
            let size = m.next_power_of_two();
            let mut most = vec![f64::NEG_INFINITY; 2 * size];
            for &(i, lo, hi) in &s.spans {
                let to = if self.event[i] && self.ties == Ties::Exact { hi - 1 } else { hi };
                cover(size, lo, to, |node| most[node] = most[node].max(moves[i]));
            }
            for node in 1..size {
                most[2 * node] = most[2 * node].max(most[node]);
                most[2 * node + 1] = most[2 * node + 1].max(most[node]);
            }
            (0..m).all(|k| s.dead[k].iter().all(|&i| moves[i] >= most[size + k] - level))
        })
    }

    /// Each event time's part of the baseline, at b.
    fn jumps(&self, stratum: &Stratum, b: &[Dd]) -> (Vec<Jump>, Vec<(f64, i64)>) {
        let p = self.p;
        let m = stratum.times.len();
        let size = m.next_power_of_two();
        let weights: Vec<(f64, i64)> = stratum.spans.iter().map(|&(i, ..)| weight(self.predictor(self.row(i), b))).collect();
        let (at_risk, dead) = self.risk_sums(stratum, size, &weights);
        let jumps = (0..m)
            .map(|k| {
                let d = stratum.dead[k].len();
                let exponent = at_risk.exponent[size + k];
                let sums = at_risk.row(size + k);
                let theirs = dead.row(k);
                let down = dead.exponent[k] - exponent;
                let mut jump = Jump {
                    all: Scaled::ZERO,
                    dead: Scaled::ZERO,
                    squares: Scaled::ZERO,
                    means: vec![Scaled::ZERO; p],
                    dead_means: vec![Scaled::ZERO; p],
                    average: vec![Dd::ZERO; p],
                };
                let count = Dd::new(d as f64);
                for l in 0..d {
                    let share = if self.ties == Ties::Efron { Dd::new(l as f64) / count } else { Dd::ZERO };
                    let inverse = Dd::ONE / (sums[0] - share * shifted(theirs[0], down));
                    let whole = Dd::ONE - share;
                    let scaled = |value: Dd| Scaled { value, exponent: -exponent };
                    jump.all = jump.all.add(scaled(inverse));
                    jump.dead = jump.dead.add(scaled(inverse * whole));
                    jump.squares = jump.squares.add(Scaled { value: inverse.square(), exponent: -2 * exponent });
                    for a in 0..p {
                        let mean = (sums[a + 1] - share * shifted(theirs[a + 1], down)) * inverse;
                        jump.average[a] = jump.average[a] + mean / count;
                        jump.means[a] = add_signed(jump.means[a], scaled(mean * inverse));
                        jump.dead_means[a] = add_signed(jump.dead_means[a], scaled(mean * inverse * whole));
                    }
                }
                jump
            })
            .collect();
        (jumps, weights)
    }

    /// Each row's fitted number of events and score residual at b (with Breslow's hazard under the
    /// exact method, whose own is not a sum over the rows).
    pub fn row_parts(&self, b: &[Dd]) -> RowParts {
        let p = self.p;
        let mut parts = RowParts { expected: vec![0.0; self.n], entry: vec![0.0; self.n], score: vec![vec![Dd::ZERO; p]; self.n] };
        for stratum in &self.strata {
            let m = stratum.times.len();
            let size = m.next_power_of_two();
            let (jumps, weights) = self.jumps(stratum, b);
            let mut hazard = vec![Scaled::ZERO; 2 * size];
            let mut means = vec![Scaled::ZERO; 2 * size * p];
            for (k, jump) in jumps.iter().enumerate() {
                hazard[size + k] = jump.all;
                means[(size + k) * p..(size + k + 1) * p].copy_from_slice(&jump.means);
            }
            for node in (1..size).rev() {
                hazard[node] = hazard[2 * node].add(hazard[2 * node + 1]);
                for a in 0..p {
                    means[node * p + a] = add_signed(means[2 * node * p + a], means[(2 * node + 1) * p + a]);
                }
            }
            for (&(i, lo, hi), &(w, e)) in stratum.spans.iter().zip(&weights) {
                let event = self.event[i];
                let to = if event { hi - 1 } else { hi };
                let mut total = Scaled::ZERO;
                let mut pull = vec![Scaled::ZERO; p];
                cover(size, lo, to, |node| {
                    total = total.add(hazard[node]);
                    for a in 0..p {
                        pull[a] = add_signed(pull[a], means[node * p + a]);
                    }
                });
                if event {
                    let own = &jumps[hi - 1];
                    total = total.add(own.dead);
                    for a in 0..p {
                        pull[a] = add_signed(pull[a], own.dead_means[a]);
                    }
                }
                let mass = total.times(w, e);
                parts.expected[i] = mass.to_f64();
                if lo > 0 {
                    let mut before = Scaled::ZERO;
                    cover(size, 0, lo, |node| before = before.add(hazard[node]));
                    parts.entry[i] = before.times(w, e).to_f64();
                }
                let x = self.row(i);
                for a in 0..p {
                    let mut own = pull[a].times(w, e) - mass * x[a];
                    if event {
                        own = own + (x[a] - jumps[hi - 1].average[a]);
                    }
                    parts.score[i][a] = own;
                }
            }
        }
        parts
    }

    /// Each event's Schoenfeld residual at b, time by time.
    pub fn schoenfeld(&self, b: &[Dd]) -> Vec<Schoenfeld> {
        let mut out = Vec::new();
        let mut offset = 0;
        for stratum in &self.strata {
            let (jumps, _) = self.jumps(stratum, b);
            let eta: Vec<Dd> = if self.ties == Ties::Exact {
                stratum.spans.iter().map(|&(i, ..)| self.predictor(self.row(i), b)).collect()
            } else {
                Vec::new()
            };
            for (k, jump) in jumps.iter().enumerate() {
                let dead = &stratum.dead[k];
                let mean = if self.ties == Ties::Exact && dead.len() > 1 {
                    let count = Dd::new(dead.len() as f64);
                    self.subsets(stratum, k, &eta).1.into_iter().map(|v| v / count).collect()
                } else {
                    jump.average.clone()
                };
                out.extend(dead.iter().map(|&i| Schoenfeld {
                    row: i,
                    time: offset + k,
                    residual: self.row(i).iter().zip(&mean).map(|(&v, &m)| v - m).collect(),
                }));
            }
            offset += jumps.len();
        }
        out
    }

    /// The cumulative hazard at a setting in the fit's units, at each event time, with the variance
    /// of its logarithm by Tsiatis's and Link's two terms, `covariance` that of the coefficients.
    pub fn baseline(&self, b: &[Dd], covariance: &[Vec<Dd>], setting: &[Dd]) -> Vec<BaselineStep> {
        let p = self.p;
        let (w, e) = weight(self.predictor(setting, b));
        let mut out = Vec::new();
        for stratum in &self.strata {
            let (jumps, _) = self.jumps(stratum, b);
            let (mut hazard, mut squares) = (Scaled::ZERO, Scaled::ZERO);
            let mut means = vec![Scaled::ZERO; p];
            for (k, jump) in jumps.iter().enumerate() {
                hazard = hazard.add(jump.all);
                squares = squares.add(jump.squares);
                for a in 0..p {
                    means[a] = add_signed(means[a], jump.means[a]);
                }
                // q/H: the hazard-weighted mean of the draws' x̄, less the setting.
                let gap: Vec<Dd> =
                    (0..p).map(|a| shifted(means[a].value / hazard.value, means[a].exponent - hazard.exponent) - setting[a]).collect();
                let first = shifted(squares.value / hazard.value.square(), squares.exponent - 2 * hazard.exponent);
                let variance = first + quadratic(covariance, &gap);
                out.push(BaselineStep {
                    at: EventTime {
                        stratum: stratum.place,
                        time: stratum.times[k],
                        events: stratum.dead[k].len(),
                        at_risk: stratum.at_risk[k],
                    },
                    hazard: hazard.times(w, e).to_f64(),
                    log_variance: variance.to_f64(),
                });
            }
        }
        out
    }
}

/// A sum of two values of either sign.
fn add_signed(a: Scaled, b: Scaled) -> Scaled {
    a.add(b)
}

/// The strata with an event, their event times and the times each row is at risk.
fn strata(rows: &Rows) -> Vec<Stratum> {
    let count = rows.stratum.iter().max().map_or(0, |m| m + 1);
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); count];
    for (i, &s) in rows.stratum.iter().enumerate() {
        members[s].push(i);
    }
    let mut out = Vec::new();
    for (place, members) in members.into_iter().enumerate() {
        let mut times: Vec<f64> = members.iter().filter(|&&i| rows.event[i]).map(|&i| rows.stop[i]).collect();
        times.sort_by(f64::total_cmp);
        times.dedup();
        if times.is_empty() {
            continue;
        }
        let m = times.len();
        let mut dead = vec![Vec::new(); m];
        let mut changes = vec![0i64; m + 1];
        let mut spans = Vec::new();
        for i in members {
            let lo = rows.start.map_or(0, |start| times.partition_point(|&t| t <= start[i]));
            let hi = times.partition_point(|&t| t <= rows.stop[i]);
            if lo < hi {
                spans.push((i, lo, hi));
                changes[lo] += 1;
                changes[hi] -= 1;
                if rows.event[i] {
                    dead[hi - 1].push(i);
                }
            }
        }
        let mut now = 0;
        let at_risk = changes[..m]
            .iter()
            .map(|c| {
                now += c;
                now as usize
            })
            .collect();
        out.push(Stratum { place, times, spans, dead, at_risk });
    }
    out
}

/// The lower root L of a symmetric positive definite matrix, LL' = a; none when it is not one.
#[allow(clippy::needless_range_loop, reason = "the root is read and written by row and column")]
pub fn cholesky(a: &[Vec<Dd>]) -> Option<Vec<Vec<Dd>>> {
    let p = a.len();
    let mut root = vec![vec![Dd::ZERO; p]; p];
    for j in 0..p {
        for i in j..p {
            let mut v = a[i][j];
            for k in 0..j {
                v = v - root[i][k] * root[j][k];
            }
            if i == j {
                if !(v.hi > 0.0 && v.is_finite()) {
                    return None;
                }
                root[j][j] = v.sqrt();
            } else {
                root[i][j] = v / root[j][j];
            }
        }
    }
    Some(root)
}

/// a⁻¹v from a's root.
pub fn solve(root: &[Vec<Dd>], v: &[Dd]) -> Vec<Dd> {
    let mut x = forward(root, v);
    for i in (0..x.len()).rev() {
        for k in i + 1..x.len() {
            x[i] = x[i] - root[k][i] * x[k];
        }
        x[i] = x[i] / root[i][i];
    }
    x
}

/// L⁻¹v.
fn forward(root: &[Vec<Dd>], v: &[Dd]) -> Vec<Dd> {
    let mut x = v.to_vec();
    for i in 0..x.len() {
        for k in 0..i {
            x[i] = x[i] - root[i][k] * x[k];
        }
        x[i] = x[i] / root[i][i];
    }
    x
}

/// v'a⁻¹v for a symmetric positive definite a; none when it is not one.
pub fn inverse_form(a: &[Vec<Dd>], v: &[Dd]) -> Option<f64> {
    let root = cholesky(a)?;
    Some(forward(&root, v).iter().fold(Dd::ZERO, |acc, x| acc + x.square()).to_f64())
}

/// v'av.
pub fn quadratic(a: &[Vec<Dd>], v: &[Dd]) -> Dd {
    a.iter().zip(v).fold(Dd::ZERO, |acc, (row, &v_i)| acc + v_i * row.iter().zip(v).fold(Dd::ZERO, |inner, (&a, &v_j)| inner + a * v_j))
}

/// a⁻¹ of a symmetric positive definite matrix.
pub fn inverse(a: &[Vec<Dd>]) -> Option<Vec<Vec<Dd>>> {
    let root = cholesky(a)?;
    let p = a.len();
    let mut out = vec![vec![Dd::ZERO; p]; p];
    for j in 0..p {
        let unit: Vec<Dd> = (0..p).map(|i| if i == j { Dd::ONE } else { Dd::ZERO }).collect();
        for (i, v) in solve(&root, &unit).into_iter().enumerate() {
            out[i][j] = v;
        }
    }
    for i in 0..p {
        for j in 0..i {
            let v = (out[i][j] + out[j][i]).scale(-1);
            out[i][j] = v;
            out[j][i] = v;
        }
    }
    Some(out)
}
