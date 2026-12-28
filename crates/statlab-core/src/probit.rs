//! Probit analysis (P11): the chance that a unit gives way at a stress, P = C + (1 − C)F(η) with
//! η = a + bx, by maximum likelihood on events and trials: an intercept for each group, one slope
//! or a slope for each, F the standard normal, logistic or an extreme value distribution, and C
//! the share that gives way whatever the stress (Abbott's natural response), given or estimated.
//!
//! - With C given and 0 the likelihood is concave, and its maximum exists unless the events and
//!   the nonevents are apart (Silvapulle, 1981), which with one stress is checked exactly: a group
//!   all events or all nonevents, or every group's events at stresses no lower (or no higher) than
//!   its nonevents.
//! - Damped Newton steps climb from a weighted line through the empirical scores; undamped ones
//!   finish, with every sum in double-double, until a step moves no parameter by 10⁻¹³ of its
//!   standard error. With C estimated the climb starts from a grid of values of C, each fit started
//!   from the last, and the highest maximum is kept: C = 0 when the likelihood falls from there.
//! - The covariance is the inverse of the expected information, Σ n·∇P∇Pᵀ/(PQ), as Finney's
//!   weights and generalized linear models give it.
//! - Intervals for a stress are fiducial (Fieller's theorem; Finney, Probit Analysis, 3rd ed.).

use crate::double_double::{Dd, sum};
use crate::life::Base;
use crate::scipy::deviance_term;

/// The units tried at one stress in one group. `x` is the stress as the model takes it (its
/// logarithm, −∞ for no stress at all, or the stress itself).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tried {
    pub x: f64,
    pub group: usize,
    pub events: f64,
    pub trials: f64,
}

/// The share that gives way whatever the stress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Natural {
    Given(f64),
    Estimated,
}

/// Why a model could not be fitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbitError {
    /// Every unit gave way, or none did.
    OneOutcome,
    /// A group whose units all gave way, or none did.
    GroupOneOutcome,
    /// One stress only.
    OneStress,
    /// Every unit held below some stress and gave way above it.
    Separated,
    /// The chance of giving way does not rise with the stress.
    NoTrend,
    /// With a share that gives way anyway, a sudden step is more likely than any curve.
    Step,
    /// Units gave way at no stress, and the share that does so was given as 0.
    ResponseAtNothing,
    /// The search did not settle on a maximum.
    NotConverged,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProbitFit {
    pub base: Base,
    /// u = (x − center)/spread.
    pub center: f64,
    pub spread: f64,
    /// Each group's intercept at the center, and the slope (or each group's) in u.
    pub a: Vec<f64>,
    pub b: Vec<f64>,
    pub natural: f64,
    /// Whether C was estimated and lies above 0.
    pub natural_free: bool,
    /// Whether C was asked to be estimated and the best value is 0.
    pub natural_at_zero: bool,
    /// Of (a…, b…, C if free).
    pub covariance: Vec<Vec<f64>>,
    /// Σ r ln P + (n − r) ln Q, without the binomial coefficients.
    pub log_likelihood: f64,
}

/// An estimate, its standard error and its interval (infinite where Fieller's has no end).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Estimate {
    pub value: f64,
    pub se: f64,
    pub lower: f64,
    pub upper: f64,
}

/// Pearson's and the deviance chi-square of a fit, on the stresses that say something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goodness {
    pub pearson: f64,
    pub deviance: f64,
    pub cells: usize,
}

/// ln P and ln Q at η with their slopes in η and C.
struct At {
    p: f64,
    q: f64,
    ln_p: f64,
    ln_q: f64,
    /// ∂P/∂η and ∂²P/∂η².
    d: f64,
    dd: f64,
    /// 1 − F.
    s: f64,
    /// f and f′, without C.
    f1: f64,
    /// (ln F)′, (ln F)″, (ln S)′ and (ln S)″.
    lf: (f64, f64),
    ls: (f64, f64),
}

fn at(base: Base, eta: f64, c: f64) -> At {
    if eta == f64::NEG_INFINITY {
        return At { p: c, q: 1.0 - c, ln_p: c.ln(), ln_q: (-c).ln_1p(), d: 0.0, dd: 0.0, s: 1.0, f1: 0.0, lf: (0.0, 0.0), ls: (0.0, 0.0) };
    }
    let (lf, ls, lp) = (base.ln_cdf(eta), base.ln_sf(eta), base.ln_pdf(eta));
    let (f, s, f1) = (lf.value.exp(), ls.value.exp(), lp.value.exp());
    let f2 = f1 * lp.d1;
    let p = c + (1.0 - c) * f;
    let ln_p = if c == 0.0 { lf.value } else { p.ln() };
    let (q, ln_q) = ((1.0 - c) * s, ls.value + (-c).ln_1p());
    At { p, q, ln_p, ln_q, d: (1.0 - c) * f1, dd: (1.0 - c) * f2, s, f1, lf: (lf.d1, lf.d2), ls: (ls.d1, ls.d2) }
}

struct Problem<'a> {
    base: Base,
    cells: &'a [Tried],
    /// The cells' places in units of the spread.
    u: Vec<f64>,
    groups: usize,
    slopes: usize,
}

/// L, its gradient, the observed information and the expected, over (a…, b…, C).
struct Slopes {
    value: f64,
    gradient: Vec<f64>,
    observed: Vec<Vec<f64>>,
    expected: Vec<Vec<f64>>,
}

/// The solution of a symmetric positive definite system by Cholesky, each unknown in units of its
/// own diagonal; none when it is not positive definite.
fn solve(m: &[Vec<f64>], rhs: &[f64]) -> Option<Vec<f64>> {
    let (l, d) = cholesky(m)?;
    let n = rhs.len();
    let mut y = vec![0.0; n];
    for i in 0..n {
        y[i] = (rhs[i] * d[i] - (0..i).map(|j| l[i][j] * y[j]).sum::<f64>()) / l[i][i];
    }
    for i in (0..n).rev() {
        y[i] = (y[i] - (i + 1..n).map(|j| l[j][i] * y[j]).sum::<f64>()) / l[i][i];
    }
    Some(y.iter().zip(&d).map(|(v, d)| v * d).collect())
}

fn cholesky(m: &[Vec<f64>]) -> Option<(Vec<Vec<f64>>, Vec<f64>)> {
    let n = m.len();
    let mut d = vec![0.0; n];
    for i in 0..n {
        let positive = m[i][i] > 0.0 && m[i][i].is_finite();
        if !positive {
            return None;
        }
        d[i] = 1.0 / m[i][i].sqrt();
    }
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let v = m[i][j] * d[i] * d[j] - (0..j).map(|k| l[i][k] * l[j][k]).sum::<f64>();
            if i == j {
                if v.is_nan() || v <= 1e-14 {
                    return None;
                }
                l[i][i] = v.sqrt();
            } else {
                l[i][j] = v / l[j][j];
            }
        }
    }
    Some((l, d))
}

fn inverse(m: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = m.len();
    let mut out = vec![vec![0.0; n]; n];
    for j in 0..n {
        let mut e = vec![0.0; n];
        e[j] = 1.0;
        for (i, v) in solve(m, &e)?.into_iter().enumerate() {
            out[i][j] = v;
        }
    }
    Some(out)
}

impl Problem<'_> {
    fn eta(&self, theta: &[f64], i: usize) -> f64 {
        if self.u[i] == f64::NEG_INFINITY {
            return f64::NEG_INFINITY;
        }
        let g = self.cells[i].group;
        (theta[g] + theta[self.groups + if self.slopes > 1 { g } else { 0 }] * self.u[i]).clamp(-1e290, 1e290)
    }

    /// L alone; −∞ where the model gives no chance to what was seen.
    fn value(&self, theta: &[f64], c: f64) -> f64 {
        let v = sum((0..self.cells.len()).map(|i| {
            let a = at(self.base, self.eta(theta, i), c);
            let (r, m) = (self.cells[i].events, self.cells[i].trials - self.cells[i].events);
            let of = |w: f64, l: f64| if w == 0.0 { Dd::ZERO } else { Dd::product(w, l) };
            of(r, a.ln_p) + of(m, a.ln_q)
        }))
        .to_f64();
        if v.is_nan() { f64::NEG_INFINITY } else { v }
    }

    /// L's slopes at a point where L is `value`.
    fn slopes(&self, theta: &[f64], c: f64, free: bool, value: f64) -> Slopes {
        let k = self.groups + self.slopes;
        let size = k + usize::from(free);
        let mut gradient = vec![Dd::ZERO; size];
        let mut observed = vec![vec![Dd::ZERO; size]; size];
        let mut expected = observed.clone();
        let add = |into: &mut Dd, x: f64, w: f64| {
            if x != 0.0 && w != 0.0 {
                *into = *into + Dd::product(x, w);
            }
        };
        for (i, cell) in self.cells.iter().enumerate() {
            let eta = self.eta(theta, i);
            let a = at(self.base, eta, c);
            let (r, m, t) = (cell.events, cell.trials - cell.events, cell.trials);
            // ln Q = ln(1 − C) + ln S(η).
            let (q1, q2) = a.ls;
            let (p1, p2) = if eta == f64::NEG_INFINITY || a.p == 0.0 && c > 0.0 {
                (0.0, 0.0)
            } else if c == 0.0 {
                a.lf
            } else {
                let g = a.d / a.p;
                (g, a.dd / a.p - g * g)
            };
            let of = |w: f64, v: f64| if w == 0.0 { 0.0 } else { w * v };
            // The expected: n·P′²/(PQ), from the slopes of the logarithms, which stay finite. Far
            // out one of them is 0 and the other infinite, and their product 0.
            let both = |a: f64, b: f64| if a == 0.0 || b == 0.0 { 0.0 } else { -t * a * b };
            // dL/dη, −d²L/dη² and the expected, for the parameters η moves with in this row: its
            // group's intercept, and its slope by u.
            let (g_eta, o_eta, e_eta) = (of(r, p1) + of(m, q1), -(of(r, p2) + of(m, q2)), both(p1, q1));
            let (g, b, u) = (cell.group, self.groups + if self.slopes > 1 { cell.group } else { 0 }, self.u[i]);
            let real = u != f64::NEG_INFINITY;
            if real {
                add(&mut gradient[g], 1.0, g_eta);
                add(&mut gradient[b], u, g_eta);
                for (matrix, w) in [(&mut observed, o_eta), (&mut expected, e_eta)] {
                    add(&mut matrix[g][g], 1.0, w);
                    add(&mut matrix[b][g], u, w);
                    add(&mut matrix[b][b], u * u, w);
                }
            }
            if free {
                let (pc, qc) = (a.s / a.p, -1.0 / (1.0 - c));
                let cross = -a.f1 / a.p - a.s * a.d / (a.p * a.p);
                add(&mut gradient[k], 1.0, of(r, pc) + of(m, qc));
                add(&mut observed[k][k], 1.0, of(r, pc * pc) + of(m, qc * qc));
                add(&mut expected[k][k], 1.0, both(pc, qc));
                if real {
                    for (matrix, w) in [(&mut observed, -of(r, cross)), (&mut expected, both(p1, qc))] {
                        add(&mut matrix[k][g], 1.0, w);
                        add(&mut matrix[k][b], u, w);
                    }
                }
            }
        }
        // The lower triangles, mirrored.
        let whole = |m: Vec<Vec<Dd>>| (0..size).map(|i| (0..size).map(|j| m[i.max(j)][i.min(j)].to_f64()).collect()).collect();
        Slopes { value, gradient: gradient.into_iter().map(Dd::to_f64).collect(), observed: whole(observed), expected: whole(expected) }
    }

    /// The climb from a start: Newton's steps where the information is positive definite, else
    /// Fisher's, halved until L rises. `free` moves C too, within (0, 1). None when it does not end
    /// at a maximum.
    fn climb(&self, theta: &[f64], c: f64, free: bool) -> Option<(Vec<f64>, f64, f64)> {
        let k = theta.len();
        let (mut theta, mut c) = (theta.to_vec(), c);
        let mut s = self.slopes(&theta, c, free, self.value(&theta, c));
        let mut last = f64::INFINITY;
        let mut stalls = 0;
        for _ in 0..300 {
            if !s.value.is_finite() {
                return None;
            }
            let newton = solve(&s.observed, &s.gradient);
            let definite = newton.is_some();
            let step = newton.or_else(|| solve(&s.expected, &s.gradient)).filter(|v| v.iter().all(|x| x.is_finite()))?;
            // The step in standard errors.
            let size = step.iter().enumerate().map(|(j, d)| d.abs() * s.expected[j][j].max(0.0).sqrt()).fold(0.0, f64::max);
            if definite && (size < 1e-13 || size < 1e-9 && size > 0.25 * last) {
                stalls += 1;
                if size < 1e-13 || stalls > 1 {
                    return Some((theta, c, s.value));
                }
            }
            last = size;
            let mut t: f64 = 1.0;
            // C moves at most halfway to its ends.
            if free {
                let d = step[k];
                let room = if d < 0.0 { 0.5 * c } else { 0.5 * (1.0 - c) };
                if d.abs() > room {
                    t = room / d.abs();
                }
            }
            let moved = loop {
                let next: Vec<f64> = theta.iter().zip(&step).map(|(a, d)| a + t * d).collect();
                let nc = if free { c + t * step[k] } else { c };
                let value = self.value(&next, nc);
                if value >= s.value - 1e-13 * s.value.abs().max(1.0) * f64::from(u8::from(size < 1e-3)) {
                    break Some((next, nc, value));
                }
                t *= 0.5;
                if t < 1e-12 {
                    break None;
                }
            };
            let (next, nc, value) = moved?;
            theta = next;
            c = nc;
            if free && c < 1e-14 {
                return None;
            }
            s = self.slopes(&theta, c, free, value);
        }
        None
    }

    /// Whether a line has run off: its chance steps from C to 1 between two stresses.
    fn run_off(&self) -> impl Fn(&[f64]) -> bool + use<> {
        let mut u: Vec<f64> = self.u.iter().copied().filter(|v| v.is_finite()).collect();
        u.sort_by(f64::total_cmp);
        let gap = u.windows(2).map(|w| w[1] - w[0]).filter(|d| *d > 0.0).fold(f64::INFINITY, f64::min);
        let groups = self.groups;
        move |theta| theta[groups..].iter().any(|b| b.abs() * gap > 60.0)
    }

    /// The tops that climbs with C free end at, from a grid of C, each line climbed at that C first.
    fn tops(&self) -> Vec<(Vec<f64>, f64, f64)> {
        let run_off = self.run_off();
        let most = self.cells.iter().map(|t| (t.events + 0.5) / (t.trials + 1.0)).fold(0.0, f64::max).min(0.98);
        let mut found = Vec::new();
        for i in 1..=24 {
            let c = most * (f64::from(i) / 25.0).powi(2);
            for start in [self.start(c), self.start(0.0)] {
                let Some((line, _, _)) = self.climb(&start, c, false).filter(|(line, ..)| !run_off(line)) else { continue };
                if let Some(fit) = self.climb(&line, c, true).filter(|(line, ..)| !run_off(line)) {
                    found.push(fit);
                }
            }
        }
        found
    }

    /// Neighbouring stresses of each group pooled together at their mean, about 200 in all (at
    /// least 8 a group), when there are more than 400: enough to see where the likelihood's tops
    /// lie, not to place them.
    fn pooled(&self) -> Option<(Vec<Tried>, Vec<f64>)> {
        if self.cells.len() <= 400 {
            return None;
        }
        let each = (200 / self.groups).max(8) as f64;
        let mut order: Vec<usize> = (0..self.cells.len()).collect();
        order.sort_by(|&i, &j| self.cells[i].group.cmp(&self.cells[j].group).then(self.u[i].total_cmp(&self.u[j])));
        let mut total = vec![0.0; self.groups];
        for cell in self.cells {
            total[cell.group] += cell.trials;
        }
        let (mut cells, mut u): (Vec<Tried>, Vec<f64>) = (Vec::new(), Vec::new());
        // The group, the part of its units and the kind (no stress at all, or some) being filled.
        let mut filling: Option<(usize, usize, bool)> = None;
        let mut seen = 0.0;
        for i in order {
            let cell = self.cells[i];
            if filling.is_none_or(|(group, ..)| group != cell.group) {
                seen = 0.0;
            }
            let part = (cell.group, (seen / total[cell.group] * each).floor() as usize, self.u[i] == f64::NEG_INFINITY);
            seen += cell.trials;
            if filling == Some(part)
                && let (Some(last), Some(place)) = (cells.last_mut(), u.last_mut())
            {
                last.events += cell.events;
                last.trials += cell.trials;
                if !part.2 {
                    *place += (self.u[i] - *place) * (cell.trials / last.trials);
                }
            } else {
                filling = Some(part);
                cells.push(cell);
                u.push(self.u[i]);
            }
        }
        Some((cells, u))
    }

    /// A weighted line through the empirical scores of what C leaves. A stress more than 5 spreads
    /// off the middle counts as 5: its unit's score says too little to pull the line there.
    fn start(&self, c: f64) -> Vec<f64> {
        let mut rows = Vec::new();
        for (i, cell) in self.cells.iter().enumerate() {
            if self.u[i] == f64::NEG_INFINITY {
                continue;
            }
            let p = (((cell.events + 0.5) / (cell.trials + 1.0) - c) / (1.0 - c)).clamp(0.01, 0.99);
            rows.push((self.u[i].clamp(-5.0, 5.0), cell.group, self.base.quantile(p, 1.0 - p), cell.trials * p * (1.0 - p)));
        }
        let of = |g: usize| rows.iter().filter(move |r| r.1 == g);
        let mean = |g: usize| {
            let w: f64 = of(g).map(|r| r.3).sum();
            (of(g).map(|r| r.0 * r.3).sum::<f64>() / w, of(g).map(|r| r.2 * r.3).sum::<f64>() / w)
        };
        let means: Vec<(f64, f64)> = (0..self.groups).map(mean).collect();
        let line = |rows: &mut dyn Iterator<Item = &(f64, usize, f64, f64)>| {
            let (mut xy, mut xx) = (0.0, 0.0);
            for r in rows {
                let (mx, my) = means[r.1];
                xy += r.3 * (r.0 - mx) * (r.2 - my);
                xx += r.3 * (r.0 - mx) * (r.0 - mx);
            }
            if xx > 0.0 { xy / xx } else { 0.0 }
        };
        let b: Vec<f64> =
            if self.slopes == 1 { vec![line(&mut rows.iter())] } else { (0..self.groups).map(|g| line(&mut of(g))).collect() };
        let a = means.iter().enumerate().map(|(g, (x, y))| y - b[if self.slopes > 1 { g } else { 0 }] * x);
        a.chain(b.iter().copied()).collect()
    }
}

/// Whether the chance C = 0 leaves the likelihood without a maximum.
fn no_maximum(cells: &[Tried], groups: usize, slopes: usize) -> Option<ProbitError> {
    let of = |g: usize| cells.iter().filter(move |t| t.group == g && t.x > f64::NEG_INFINITY);
    for g in 0..groups {
        if of(g).all(|t| t.events == 0.0) || of(g).all(|t| t.events == t.trials) {
            return Some(if groups == 1 { ProbitError::OneOutcome } else { ProbitError::GroupOneOutcome });
        }
    }
    // Each group's lowest event against its highest nonevent, and the other way round.
    let apart = |g: usize, sign: f64| {
        let events = of(g).filter(|t| t.events > 0.0).map(|t| sign * t.x).fold(f64::INFINITY, f64::min);
        let holds = of(g).filter(|t| t.events < t.trials).map(|t| sign * t.x).fold(f64::NEG_INFINITY, f64::max);
        holds <= events
    };
    let any = |sign: f64| if slopes == 1 { (0..groups).all(|g| apart(g, sign)) } else { (0..groups).any(|g| apart(g, sign)) };
    if any(1.0) {
        Some(ProbitError::Separated)
    } else if any(-1.0) {
        Some(ProbitError::NoTrend)
    } else {
        None
    }
}

/// The value L nears as the slope grows without end, for a share C given or the best one: in each
/// group a step from C to 1 at the highest stress a unit held at, whose own chance is free from C
/// up. A curve less likely than that is a lesser top, or none, and the likelihood has no maximum.
fn step(cells: &[Tried], groups: usize, given: Option<f64>) -> f64 {
    // The events and units below each group's step, which give way by C alone, and those at it.
    let mut below = (0.0, 0.0);
    let mut at: Vec<(f64, f64)> = Vec::new();
    for g in 0..groups {
        let own = || cells.iter().filter(move |t| t.group == g);
        let held = own().filter(|t| t.events < t.trials).map(|t| t.x).fold(f64::NEG_INFINITY, f64::max);
        for t in own().filter(|t| t.x < held || t.x == f64::NEG_INFINITY) {
            below = (below.0 + t.events, below.1 + t.trials);
        }
        if held > f64::NEG_INFINITY {
            at.push(own().filter(|t| t.x == held).fold((0.0, 0.0), |a, t| (a.0 + t.events, a.1 + t.trials)));
        }
    }
    at.sort_by(|a, b| (a.0 / a.1).total_cmp(&(b.0 / b.1)));
    // L is concave in C: the best is the least of the shares with none, one, two… of the steps'
    // own stresses, from the one least given way, taken in.
    let c = given.unwrap_or_else(|| {
        let mut seen = below;
        let mut least = if seen.1 > 0.0 { seen.0 / seen.1 } else { 0.0 };
        if seen.1 > 0.0 {
            for t in &at {
                seen = (seen.0 + t.0, seen.1 + t.1);
                least = least.min(seen.0 / seen.1);
            }
        }
        least
    });
    let of = |r: f64, n: f64, p: f64| (if r == 0.0 { 0.0 } else { r * p.ln() }) + (if n == r { 0.0 } else { (n - r) * (-p).ln_1p() });
    of(below.0, below.1, c) + at.iter().map(|t| of(t.0, t.1, c.max(t.0 / t.1))).sum::<f64>()
}

/// Whether a curve is likelier than the step, past rounding.
fn beats(curve: f64, step: f64) -> bool {
    curve > step + 1e-9 * step.abs().max(1.0)
}

/// The fit with one slope, or one for each group.
pub fn fit_probit(base: Base, cells: &[Tried], groups: usize, separate: bool, natural: Natural) -> Result<ProbitFit, ProbitError> {
    let slopes = if separate { groups } else { 1 };
    let cells: Vec<Tried> = cells.iter().copied().filter(|t| t.trials > 0.0).collect();
    let events: f64 = cells.iter().map(|t| t.events).sum();
    let trials: f64 = cells.iter().map(|t| t.trials).sum();
    if cells.is_empty() || events == 0.0 || events == trials {
        return Err(ProbitError::OneOutcome);
    }
    let real: Vec<&Tried> = cells.iter().filter(|t| t.x > f64::NEG_INFINITY).collect();
    let lo = real.iter().map(|t| t.x).fold(f64::INFINITY, f64::min);
    let hi = real.iter().map(|t| t.x).fold(f64::NEG_INFINITY, f64::max);
    if real.is_empty() || lo == hi {
        return Err(ProbitError::OneStress);
    }
    // Each group needs a stress of its own to have an intercept, and two for a slope.
    for g in 0..groups {
        let mut own: Vec<f64> = real.iter().filter(|t| t.group == g).map(|t| t.x).collect();
        own.sort_by(f64::total_cmp);
        own.dedup();
        if own.is_empty() {
            return Err(ProbitError::GroupOneOutcome);
        }
        if separate && own.len() < 2 {
            return Err(ProbitError::OneStress);
        }
    }
    let at_nothing = cells.iter().any(|t| t.x == f64::NEG_INFINITY && t.events > 0.0);
    // The spread's units come from the stresses where the outcome changes, from the lowest event to
    // the highest nonevent, so that a stress far from them (one typed without its decimal point)
    // leaves the rest their digits; from every stress where that is no stretch.
    let first = real.iter().filter(|t| t.events > 0.0).map(|t| t.x).fold(f64::INFINITY, f64::min);
    let last = real.iter().filter(|t| t.events < t.trials).map(|t| t.x).fold(f64::NEG_INFINITY, f64::max);
    let (real, lo, hi) = if first < last && (hi - lo) / (last - first) < 1e150 {
        (real.into_iter().filter(|t| (first..=last).contains(&t.x)).collect(), first, last)
    } else {
        (real, lo, hi)
    };
    let w: f64 = real.iter().map(|t| t.trials).sum();
    let center = lo + sum(real.iter().map(|t| Dd::product(t.trials / w, t.x - lo))).to_f64();
    let spread = (real.iter().map(|t| t.trials / w * ((t.x - center) / (hi - lo)).powi(2)).sum::<f64>()).sqrt() * (hi - lo);
    let u = cells.iter().map(|t| (t.x - center) / spread).collect();
    let problem = Problem { base, cells: &cells, u, groups, slopes };

    let zero = |problem: &Problem| -> Result<(Vec<f64>, f64, f64), ProbitError> {
        if at_nothing {
            return Err(ProbitError::ResponseAtNothing);
        }
        if let Some(e) = no_maximum(&cells, groups, slopes) {
            return Err(e);
        }
        problem.climb(&problem.start(0.0), 0.0, false).ok_or(ProbitError::NotConverged)
    };
    let run_off = problem.run_off();
    let falls = |theta: &[f64]| slopes == 1 && theta[groups] <= 0.0;
    let (theta, c, value, free, at_zero) = match natural {
        Natural::Given(0.0) => {
            let (theta, c, value) = zero(&problem)?;
            (theta, c, value, false, false)
        }
        Natural::Given(c) => {
            // The likelihood need not be concave, so the climb starts from several lines.
            let starts = [0.0, 0.5 * c, 0.9 * c, c].map(|d| problem.start(d));
            let best = starts
                .iter()
                .filter_map(|s| problem.climb(s, c, false))
                .filter(|(theta, ..)| !run_off(theta))
                .max_by(|a, b| a.2.total_cmp(&b.2));
            let highest = best.as_ref().map_or(f64::NEG_INFINITY, |fit| fit.2);
            let falls = best.as_ref().is_some_and(|fit| falls(&fit.0));
            let (theta, c, value) = best.filter(|_| beats(highest, step(&cells, groups, Some(c)))).ok_or_else(|| {
                if falls { ProbitError::NoTrend } else { no_maximum(&cells, groups, slopes).unwrap_or(ProbitError::Step) }
            })?;
            (theta, c, value, false, false)
        }
        Natural::Estimated => {
            let at_zero = zero(&problem);
            // With many stresses the grid is climbed on neighbours pooled together, and only the
            // few different tops it finds on every stress.
            let pooled = problem.pooled();
            let found = match &pooled {
                None => problem.tops(),
                Some((cells, u)) => {
                    let few = Problem { base, cells, u: u.clone(), groups, slopes };
                    let mut tops = few.tops();
                    tops.sort_by(|a, b| b.2.total_cmp(&a.2));
                    let mut apart: Vec<(Vec<f64>, f64, f64)> = Vec::new();
                    for top in tops {
                        let near = |a: f64, b: f64| (a - b).abs() <= 1e-4 * (1.0 + a.abs());
                        let same = |t: &(Vec<f64>, f64, f64)| near(t.1, top.1) && t.0.iter().zip(&top.0).all(|(a, b)| near(*a, *b));
                        if apart.len() < 4 && !apart.iter().any(same) {
                            apart.push(top);
                        }
                    }
                    let climbs = apart.iter().filter_map(|(line, c, _)| problem.climb(line, *c, true));
                    climbs.filter(|(line, ..)| !run_off(line)).collect()
                }
            };
            let inside = found.into_iter().max_by(|a, b| a.2.total_cmp(&b.2));
            let highest = inside.as_ref().map(|fit| fit.2).into_iter().chain(at_zero.as_ref().ok().map(|edge| edge.2));
            if !beats(highest.fold(f64::NEG_INFINITY, f64::max), step(&cells, groups, None)) {
                return Err(match at_zero {
                    Err(e) if e != ProbitError::ResponseAtNothing => e,
                    Ok(edge) if falls(&edge.0) => ProbitError::NoTrend,
                    _ => ProbitError::Step,
                });
            }
            match (inside, at_zero) {
                (Some(fit), Ok(edge)) if edge.2 >= fit.2 - 1e-12 * fit.2.abs() => (edge.0, 0.0, edge.2, false, true),
                (Some(fit), _) => (fit.0, fit.1, fit.2, true, false),
                (None, Ok(edge)) => (edge.0, 0.0, edge.2, false, true),
                (None, Err(_)) => return Err(ProbitError::NotConverged),
            }
        }
    };
    if theta[groups..].iter().any(|b| b.is_nan() || *b <= 0.0) && !separate {
        return Err(ProbitError::NoTrend);
    }
    let covariance = inverse(&problem.slopes(&theta, c, free, value).expected).ok_or(ProbitError::NotConverged)?;
    Ok(ProbitFit {
        base,
        center,
        spread,
        a: theta[..groups].to_vec(),
        b: theta[groups..].to_vec(),
        natural: c,
        natural_free: free,
        natural_at_zero: at_zero,
        covariance,
        log_likelihood: value,
    })
}

impl ProbitFit {
    /// (z − a)/b in units of the spread with its delta-method error and Fieller's interval, from
    /// the variances of a and b and their covariance.
    fn fieller(top: f64, b: f64, vaa: f64, vab: f64, vbb: f64, z: f64) -> Estimate {
        let m = top / b;
        let v = (vaa + 2.0 * m * vab + m * m * vbb).max(0.0);
        let g = z * z * vbb / (b * b);
        let se = v.sqrt() / b;
        if g.is_nan() || g >= 1.0 {
            return Estimate { value: m, se, lower: f64::NEG_INFINITY, upper: f64::INFINITY };
        }
        let middle = m + g / (1.0 - g) * (m + vab / vbb);
        let half = z / (b * (1.0 - g)) * (v - g * (vaa - vab * vab / vbb)).max(0.0).sqrt();
        Estimate { value: m, se, lower: middle - half, upper: middle + half }
    }

    /// The share of the slope's square its error takes, z²V(b)/b²: Fieller's interval has ends only
    /// below 1.
    pub fn g(&self, z: f64) -> f64 {
        let k = self.a.len();
        z * z * self.covariance[k][k] / (self.b[0] * self.b[0])
    }

    /// The stress (as the model takes it) at which a share p of a group gives way because of it, q
    /// = 1 − p.
    pub fn percentile(&self, p: f64, q: f64, group: usize, z: f64) -> Estimate {
        let k = self.a.len();
        let v = &self.covariance;
        let e = Self::fieller(self.base.quantile(p, q) - self.a[group], self.b[0], v[group][group], v[group][k], v[k][k], z);
        let own = |u: f64| self.center + self.spread * u;
        Estimate { value: own(e.value), se: self.spread * e.se, lower: own(e.lower), upper: own(e.upper) }
    }

    /// How much more stress (as the model takes it) a group withstands than another, with Fieller's
    /// interval.
    pub fn shift(&self, group: usize, against: usize, z: f64) -> Estimate {
        let k = self.a.len();
        let v = &self.covariance;
        let vaa = v[group][group] + v[against][against] - 2.0 * v[group][against];
        let e = Self::fieller(self.a[against] - self.a[group], self.b[0], vaa, v[group][k] - v[against][k], v[k][k], z);
        Estimate { value: self.spread * e.value, se: self.spread * e.se, lower: self.spread * e.lower, upper: self.spread * e.upper }
    }

    /// μ = −a/b, a group's place in the stress's own units, with a normal interval.
    pub fn location(&self, group: usize, z: f64) -> Estimate {
        let k = self.a.len();
        let v = &self.covariance;
        let m = -self.a[group] / self.b[0];
        let se = (v[group][group] + 2.0 * m * v[group][k] + m * m * v[k][k]).max(0.0).sqrt() / self.b[0] * self.spread;
        let value = self.center + self.spread * m;
        Estimate { value, se, lower: value - z * se, upper: value + z * se }
    }

    /// σ = 1/b in the stress's own units, its interval on ln.
    pub fn scale(&self, z: f64) -> Estimate {
        let k = self.a.len();
        let value = self.spread / self.b[0];
        let relative = self.covariance[k][k].sqrt() / self.b[0];
        Estimate { value, se: value * relative, lower: value * (-z * relative).exp(), upper: value * (z * relative).exp() }
    }

    /// The constant of each group and the slope at a stress of 0, with their covariance: (a…, b).
    pub fn raw(&self) -> (Vec<f64>, Vec<Vec<f64>>) {
        let k = self.a.len();
        let b = self.b[0] / self.spread;
        let mut coefficients: Vec<f64> = self.a.iter().map(|a| a - b * self.center).collect();
        coefficients.push(b);
        // The Jacobian: a_raw = a − b·center/spread, b_raw = b/spread.
        let r = self.center / self.spread;
        let c = &self.covariance;
        let half = |i: usize, j: usize| c[i][j] - if i < k { r * c[k][j] } else { 0.0 };
        let one = |i: usize, j: usize| {
            let (si, sj) = (if i == k { 1.0 / self.spread } else { 1.0 }, if j == k { 1.0 / self.spread } else { 1.0 });
            let sum = if i == k {
                c[k][j] - if j < k { r * c[k][k] } else { 0.0 }
            } else {
                half(i, j) - if j < k { r * half(i, k) } else { 0.0 }
            };
            sum * si * sj
        };
        let v = (0..=k).map(|i| (0..=k).map(|j| one(i, j)).collect()).collect();
        (coefficients, v)
    }

    /// The natural response with its interval on its logit (none for a value given).
    pub fn natural_estimate(&self, z: f64) -> Estimate {
        let c = self.natural;
        if !self.natural_free {
            return Estimate { value: c, se: f64::NAN, lower: f64::NAN, upper: f64::NAN };
        }
        let k = self.covariance.len() - 1;
        let se = self.covariance[k][k].sqrt();
        let d = z * se / (c * (1.0 - c));
        let odds = c / (1.0 - c);
        let of = |o: f64| o / (1.0 + o);
        Estimate { value: c, se, lower: of(odds * (-d).exp()), upper: of(odds * d.exp()) }
    }

    fn eta(&self, x: f64, group: usize) -> (f64, f64) {
        if x == f64::NEG_INFINITY {
            return (f64::NEG_INFINITY, 0.0);
        }
        let k = self.a.len();
        let u = (x - self.center) / self.spread;
        let v = &self.covariance;
        let eta = self.a[group] + self.b[0] * u;
        (eta, (v[group][group] + 2.0 * u * v[group][k] + u * u * v[k][k]).max(0.0).sqrt())
    }

    /// The chance of giving way at a stress (as the model takes it) and of holding, each with its
    /// interval: η ± z·se(η) through F with C given, and on the logit when C is estimated.
    pub fn chance(&self, x: f64, group: usize, z: f64) -> (Estimate, Estimate) {
        let (eta, se) = self.eta(x, group);
        let here = at(self.base, eta, self.natural);
        if !self.natural_free {
            let (low, high) = (at(self.base, eta - z * se, self.natural), at(self.base, eta + z * se, self.natural));
            let e = here.d * se;
            return (
                Estimate { value: here.p, se: e, lower: low.p, upper: high.p },
                Estimate { value: here.q, se: e, lower: high.q, upper: low.q },
            );
        }
        let k = self.a.len();
        let u = (x - self.center) / self.spread;
        let mut gradient = vec![0.0; self.covariance.len()];
        if u.is_finite() {
            gradient[group] = here.d;
            gradient[k] = here.d * u;
        }
        gradient[k + 1] = here.s;
        let variance: f64 = crate::fsum(
            gradient
                .iter()
                .enumerate()
                .flat_map(|(i, a)| gradient.iter().enumerate().map(move |(j, b)| (a * b, i, j)))
                .map(|(g, i, j)| g * self.covariance[i][j]),
        );
        let e = variance.max(0.0).sqrt();
        let d = (z * e / (here.p * here.q)).exp();
        let odds = here.p / here.q;
        let of = |o: f64| (o / (1.0 + o), 1.0 / (1.0 + o));
        let (low, high) = (of(odds / d), of(odds * d));
        (Estimate { value: here.p, se: e, lower: low.0, upper: high.0 }, Estimate { value: here.q, se: e, lower: high.1, upper: low.1 })
    }

    /// Pearson's and the deviance chi-square. A stress of nothing where nothing can happen says
    /// nothing and is not counted.
    pub fn goodness(&self, cells: &[Tried]) -> Goodness {
        let mut pearson = Vec::new();
        let mut deviance = Vec::new();
        for t in cells.iter().filter(|t| t.trials > 0.0) {
            if t.x == f64::NEG_INFINITY && self.natural == 0.0 {
                continue;
            }
            let here = at(self.base, self.eta(t.x, t.group).0, self.natural);
            let (r, m) = (t.events, t.trials - t.events);
            let (er, em) = (t.trials * here.p, t.trials * here.q);
            // (r − nP)²/(nPQ) from the smaller expected count, whose difference keeps its digits.
            let d = if here.p < here.q { r - er } else { em - m };
            pearson.push(d / er * (d / em) * t.trials);
            deviance.push(2.0 * (deviance_term(r, er) + deviance_term(m, em)));
        }
        Goodness { pearson: crate::fsum(pearson.iter().copied()), deviance: crate::fsum(deviance.iter().copied()), cells: pearson.len() }
    }

    /// The chance of giving way and of holding at a tried stress.
    pub fn fitted(&self, x: f64, group: usize) -> (f64, f64) {
        let here = at(self.base, self.eta(x, group).0, self.natural);
        (here.p, here.q)
    }
}
