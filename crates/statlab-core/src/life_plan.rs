//! The information a life test is expected to give, for planning one (P11): the expected (Fisher)
//! information a unit gives on the location μ and scale σ of a life distribution when its test ends
//! at a set time, or its failures are found at inspections (Meeker and Escobar, Statistical
//! Methods for Reliability Data, Wiley, 1998, sections 10.2 to 10.5); the variance of an estimate
//! from it; and the shares of the units at each stress level that make that variance least in an
//! accelerated test (its chapter 20), by the convexity of c'M⁻¹c in the shares.
//!
//! Everything is in units of σ: z = (y − μ)/σ, and a variance is σ² times the one given here.
//!
//! The information is taken about an origin o, that is, on (μ + oσ, σ) rather than (μ, σ): near the
//! time the test ends the two estimates hang together least, so nothing cancels when few units are
//! expected to fail. A unit that fails at z has the score (−ψ, −1 − (z − o)ψ), ψ = d ln f/dz; one
//! still running at ζ (h, (ζ − o)h), h the hazard there; and one found failed between two
//! inspections the derivative of ln P of its interval.

use std::sync::LazyLock;

use crate::life::Base;
use crate::quadrature::leggauss;

/// How a unit's test ends, on the scale of z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ending<'a> {
    /// At its failure, however long it takes.
    Failure,
    /// At its failure or at this time.
    Time(f64),
    /// At these inspections, in rising order: a failure is only known to lie between two of them.
    Inspections(&'a [f64]),
}

/// The information a unit gives on (μ + oσ, σ), in units of σ⁻².
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Information {
    pub origin: f64,
    pub location: f64,
    pub cross: f64,
    pub scale: f64,
}

/// Nodes and weights on [0, 1].
static NODES: LazyLock<(Vec<f64>, Vec<f64>)> = LazyLock::new(|| {
    let (x, w) = leggauss(20);
    (x.iter().map(|x| 0.5 * (x + 1.0)).collect(), w.iter().map(|w| 0.5 * w).collect())
});

/// Where the standard density is below about 1e-20 of its largest on either side.
fn support(base: Base) -> (f64, f64) {
    match base {
        Base::SmallestExtreme => (-50.0, 6.5),
        Base::LargestExtreme => (-6.5, 50.0),
        Base::Normal => (-13.0, 13.0),
        Base::Logistic => (-50.0, 50.0),
    }
}

/// An interval between inspections: ln P and its derivatives as both ends move together, and those
/// of (location, scale) scores.
struct Piece {
    p: f64,
    /// d ln P/ds as the ends shift by s.
    shift: f64,
    d: [f64; 2],
    /// The scores' derivatives in s.
    dd: [f64; 2],
}

fn pieces(base: Base, cuts: &[f64], origin: f64) -> Vec<Piece> {
    let mut out = Vec::with_capacity(cuts.len() + 1);
    let one_end = |jet: crate::life::base::Jet, at: f64| {
        let w = at - origin;
        Piece { p: jet.value.exp(), shift: jet.d1, d: [-jet.d1, -w * jet.d1], dd: [-jet.d2, -(jet.d1 + w * jet.d2)] }
    };
    let (Some(&first), Some(&last)) = (cuts.first(), cuts.last()) else { return out };
    out.push(one_end(base.ln_cdf(first), first));
    for pair in cuts.windows(2) {
        let (a, d) = (pair[0], pair[1] - pair[0]);
        let jet = base.interval(a, d);
        let w = a - origin;
        out.push(Piece {
            p: jet.value.exp(),
            shift: jet.da,
            d: [-jet.da, -(w * jet.da + d * jet.dd)],
            dd: [-jet.daa, -(jet.da + w * jet.daa + d * jet.dad)],
        });
    }
    out.push(one_end(base.ln_sf(last), last));
    // A chance too small for a double says nothing.
    out.retain(|piece| piece.p > 0.0 && piece.d.iter().chain(&piece.dd).all(|v| v.is_finite()));
    out
}

impl Information {
    /// What a unit is expected to give.
    pub fn expected(base: Base, ending: Ending) -> Information {
        let (lowest, highest) = support(base);
        let (end, running) = match ending {
            Ending::Failure => (highest, None),
            Ending::Time(z) if z >= highest => (highest, None),
            Ending::Time(z) => (z, Some(z)),
            Ending::Inspections(cuts) => {
                let origin = cuts.last().map_or(0.0, |z| z.min(highest));
                let mut info = Information { origin, location: 0.0, cross: 0.0, scale: 0.0 };
                for piece in pieces(base, cuts, origin) {
                    info.location += piece.p * piece.d[0] * piece.d[0];
                    info.cross += piece.p * piece.d[0] * piece.d[1];
                    info.scale += piece.p * piece.d[1] * piece.d[1];
                }
                return info;
            }
        };
        let origin = running.unwrap_or(0.0);
        let mut info = Information { origin, location: 0.0, cross: 0.0, scale: 0.0 };
        // The failures: ∫ score·scoreᵀ f, by Gauss and Legendre's rule on panels half a unit wide.
        let lowest = lowest.min(end - if lowest < -20.0 { 45.0 } else { 0.0 });
        let panels = ((end - lowest) / 0.5).ceil().max(1.0);
        let width = (end - lowest) / panels;
        let (nodes, weights) = &*NODES;
        for k in 0..panels as usize {
            let from = lowest + width * k as f64;
            for (u, w) in nodes.iter().zip(weights) {
                let z = from + width * u;
                let jet = base.ln_pdf(z);
                let f = jet.value.exp() * w * width;
                if f > 0.0 {
                    let (a, b) = (-jet.d1, -1.0 - (z - origin) * jet.d1);
                    info.location += f * a * a;
                    info.cross += f * a * b;
                    info.scale += f * b * b;
                }
            }
        }
        if let Some(z) = running {
            // The units still running, whose score at the origin is (h, 0).
            let jet = base.ln_sf(z);
            let term = jet.value.exp() * jet.d1 * jet.d1;
            if term.is_finite() {
                info.location += term;
            }
        }
        info
    }

    /// The variance, in units of σ², of the estimate of μ + zσ from one unit; `known` when σ is known.
    pub fn variance(&self, z: f64, known: bool) -> f64 {
        if known {
            // What a unit gives on μ alone, wherever the origin.
            return 1.0 / (self.location);
        }
        let c = z - self.origin;
        // The Schur complement of σ, then the rest: (a + (c − b)²/d), with a = 1/i₁₁, b = −i₁₂/i₁₁ and
        // d = i₂₂ − i₁₂²/i₁₁.
        let slope = -self.cross / self.location;
        let left = self.scale - self.cross * self.cross / self.location;
        1.0 / self.location + (c + slope) * (c + slope) / left
    }

    /// The triangular root R of the information, RᵀR, on (σ, μ + oσ): the first row (r₁₁, r₁₂) and r₂₂.
    fn root(&self) -> (f64, f64, f64) {
        let r11 = self.scale.sqrt();
        let r12 = self.cross / r11;
        (r11, r12, (self.location - r12 * r12).max(0.0).sqrt())
    }
}

/// How v'Kv changes as a unit's z shifts by s (its location moving by −sσ), K its information about
/// `info.origin` and v = (v₁ on the location there, v₂ on the scale).
fn drift(base: Base, ending: Ending, info: &Information, v: [f64; 2]) -> f64 {
    match ending {
        Ending::Failure => 0.0,
        Ending::Time(z) if z >= support(base).1 => 0.0,
        Ending::Time(z) => {
            // Running a moment longer gives f(ζ)·(ψ + h, 1)(ψ + h, 1)ᵀ.
            let along = base.ln_hazard(z).1 * v[0] + v[1];
            base.ln_pdf(z).value.exp() * along * along
        }
        Ending::Inspections(cuts) => pieces(base, cuts, info.origin)
            .iter()
            .map(|piece| {
                let (at, slope) = (piece.d[0] * v[0] + piece.d[1] * v[1], piece.dd[0] * v[0] + piece.dd[1] * v[1]);
                piece.p * at * (piece.shift * at + 2.0 * slope)
            })
            .sum(),
    }
}

/// A stress level of an accelerated test: how far its x is from the design level's, and what a unit
/// there gives.
#[derive(Clone, Copy, Debug)]
pub struct Level {
    pub distance: f64,
    pub information: Information,
}

/// An accelerated test's design: the levels, on μ = μ₀ + β·distance with a common σ (known, for the
/// exponential), and the estimate of μ₀ + zσ at the design level.
#[derive(Clone, Debug)]
pub struct Accelerated {
    pub levels: Vec<Level>,
    pub z: f64,
    pub known: bool,
}

/// The variance of the estimate, V = c'M⁻¹c, and what it rests on: d_j = u'M_ju with u = M⁻¹c, so that
/// dV/dw_j = −d_j and Σ w_jd_j = V.
struct State {
    variance: f64,
    u: Vec<f64>,
    d: Vec<f64>,
    /// R⁻¹, by rows, to give M⁻¹ = R⁻¹R⁻ᵀ.
    inverse: Vec<Vec<f64>>,
}

impl Accelerated {
    /// The rows of level j's root information on (σ, β, μ₀ + zσ).
    fn rows(&self, j: usize) -> Vec<Vec<f64>> {
        let Level { distance, information } = self.levels[j];
        // Distances are scaled by the largest, so β's column is of size 1.
        let x = distance / self.reach();
        if self.known {
            let r = information.location.sqrt();
            return vec![vec![r * x, r]];
        }
        let (r11, r12, r22) = information.root();
        // μ_j + oσ = (μ₀ + zσ) + βx + (o − z)σ.
        let gap = information.origin - self.z;
        vec![vec![r11 + r12 * gap, r12 * x, r12], vec![r22 * gap, r22 * x, r22]]
    }

    fn reach(&self) -> f64 {
        self.levels.iter().fold(0.0, |m: f64, level| m.max(level.distance.abs())).max(f64::MIN_POSITIVE)
    }

    fn state(&self, shares: &[f64]) -> Option<State> {
        let k = if self.known { 2 } else { 3 };
        let rows: Vec<Vec<Vec<f64>>> = (0..self.levels.len()).map(|j| self.rows(j)).collect();
        let mut a: Vec<Vec<f64>> = Vec::new();
        for (level, &share) in rows.iter().zip(shares) {
            if share > 0.0 {
                let w = share.sqrt();
                a.extend(level.iter().map(|row| row.iter().map(|v| v * w).collect()));
            }
        }
        if a.len() < k {
            return None;
        }
        // Householder's QR of the stacked roots.
        for c in 0..k {
            let norm = a[c..].iter().map(|row| row[c] * row[c]).sum::<f64>().sqrt();
            if !(norm > 0.0 && norm.is_finite()) {
                return None;
            }
            let alpha = if a[c][c] > 0.0 { -norm } else { norm };
            let mut v: Vec<f64> = a[c..].iter().map(|row| row[c]).collect();
            v[0] -= alpha;
            let size = v.iter().map(|x| x * x).sum::<f64>();
            for col in c..k {
                let dot = v.iter().zip(&a[c..]).map(|(x, row)| x * row[col]).sum::<f64>() * 2.0 / size;
                for (x, row) in v.iter().zip(a[c..].iter_mut()) {
                    row[col] -= dot * x;
                }
            }
            a[c][c] = alpha;
        }
        // Fewer than two levels leave a zero (or rounding) on the diagonal.
        let largest = (0..k).fold(0.0, |m: f64, c| m.max(a[c][c].abs()));
        if (0..k).any(|c| a[c][c].abs() <= 1e-13 * largest) {
            return None;
        }
        let mut inverse = vec![vec![0.0; k]; k];
        #[allow(clippy::needless_range_loop, reason = "back substitution reads the rows below the one it writes")]
        for c in (0..k).rev() {
            for col in c..k {
                let unit = if col == c { 1.0 } else { 0.0 };
                let rest: f64 = (c + 1..k).map(|m| a[c][m] * inverse[m][col]).sum();
                inverse[c][col] = (unit - rest) / a[c][c];
            }
        }
        // c = (0, 0, 1): V = 1/r_kk² and u = R⁻¹R⁻ᵀc.
        let last = inverse[k - 1][k - 1];
        let u: Vec<f64> = (0..k).map(|c| inverse[c][k - 1] * last).collect();
        let d = rows.iter().map(|level| level.iter().map(|row| dot(row, &u).powi(2)).sum()).collect();
        Some(State { variance: last * last, u, d, inverse })
    }

    /// The variance of the estimate for these shares, in units of σ² for one unit; none when they
    /// leave fewer than two levels.
    pub fn variance(&self, shares: &[f64]) -> Option<f64> {
        self.state(shares).map(|state| state.variance)
    }

    /// The shares that make the variance least. The variance is convex in them, so the answer is
    /// where u'M_ju equals it at every level in use and is no larger elsewhere (the equivalence
    /// theorem of c-optimality): the multiplicative algorithm to come near, then Newton's method on
    /// the levels in use.
    pub fn best_shares(&self) -> Option<Vec<f64>> {
        let n = self.levels.len();
        let mut w = vec![1.0 / n as f64; n];
        for _ in 0..150 {
            let state = self.state(&w)?;
            for (share, d) in w.iter_mut().zip(&state.d) {
                *share *= (d / state.variance).sqrt();
            }
            let total: f64 = w.iter().sum();
            w.iter_mut().for_each(|share| *share /= total);
        }
        for share in &mut w {
            if *share < 1e-4 {
                *share = 0.0;
            }
        }
        normalize(&mut w);
        let mut last = f64::INFINITY;
        for _ in 0..200 {
            let state = self.state(&w)?;
            let used: Vec<usize> = (0..n).filter(|&j| w[j] > 0.0).collect();
            let off = used.iter().map(|&j| (state.d[j] / state.variance - 1.0).abs()).fold(0.0, f64::max);
            if off < 1e-13 || (off < 1e-9 && off >= last) {
                // Is any level left out worth more?
                match (0..n).filter(|&j| w[j] == 0.0).max_by(|&a, &b| state.d[a].total_cmp(&state.d[b])) {
                    Some(j) if state.d[j] > state.variance * (1.0 + 1e-9) => {
                        w[j] = 1e-3;
                        normalize(&mut w);
                        last = f64::INFINITY;
                        continue;
                    }
                    _ => return Some(w),
                }
            }
            last = off;
            // Newton's step on V over the levels in use, their shares' sum held at 1.
            let m = used.len();
            let rows: Vec<Vec<Vec<f64>>> = used.iter().map(|&j| self.rows(j)).collect();
            // M_ju, then R⁻ᵀM_ju: H_jk = 2 (M_ju)'M⁻¹(M_ku).
            let half: Vec<Vec<f64>> = rows
                .iter()
                .map(|level| {
                    let k = state.u.len();
                    let mut mu = vec![0.0; k];
                    for row in level {
                        let along = dot(row, &state.u);
                        for (m, r) in mu.iter_mut().zip(row) {
                            *m += along * r;
                        }
                    }
                    (0..k).map(|c| (0..=c).map(|r| state.inverse[r][c] * mu[r]).sum()).collect()
                })
                .collect();
            let mut system = vec![vec![0.0; m + 2]; m + 1];
            for a in 0..m {
                for b in 0..m {
                    system[a][b] = 2.0 * dot(&half[a], &half[b]) / state.variance;
                }
                system[a][m] = 1.0;
                system[m][a] = 1.0;
                system[a][m + 1] = state.d[used[a]] / state.variance;
            }
            let Some(step) = solve(system) else {
                // The levels in use give more than they need: leave out the one with the least share.
                let least = used.iter().copied().min_by(|&a, &b| w[a].total_cmp(&w[b]))?;
                w[least] = 0.0;
                normalize(&mut w);
                last = f64::INFINITY;
                continue;
            };
            let mut size = 1.0;
            let mut out = None;
            for (a, &j) in used.iter().enumerate() {
                if w[j] + step[a] <= 0.0 && -w[j] / step[a] < size {
                    size = -w[j] / step[a];
                    out = Some(j);
                }
            }
            for (a, &j) in used.iter().enumerate() {
                w[j] += size * step[a];
            }
            if let Some(j) = out {
                w[j] = 0.0;
                last = f64::INFINITY;
            }
            normalize(&mut w);
        }
        None
    }
}

fn normalize(w: &mut [f64]) {
    let total: f64 = w.iter().sum();
    w.iter_mut().for_each(|share| *share /= total);
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Gaussian elimination with partial pivoting on an augmented system; none when it is singular.
#[allow(clippy::needless_range_loop, reason = "row operations read one row while writing another")]
fn solve(mut a: Vec<Vec<f64>>) -> Option<Vec<f64>> {
    let n = a.len();
    for c in 0..n {
        let pivot = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[pivot][c].abs() < 1e-12 || a[pivot][c].is_nan() {
            return None;
        }
        a.swap(c, pivot);
        for r in c + 1..n {
            let f = a[r][c] / a[c][c];
            for k in c..=n {
                a[r][k] -= f * a[c][k];
            }
        }
    }
    let mut x = vec![0.0; n];
    for r in (0..n).rev() {
        x[r] = (a[r][n] - (r + 1..n).map(|k| a[r][k] * x[k]).sum::<f64>()) / a[r][r];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// The best plan of two levels: the low one, its share, and the variance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pair {
    /// Where the low level lies, from 0 at the design level to 1 at the high one.
    pub place: f64,
    pub share: f64,
    pub variance: f64,
}

/// The best plan of two levels with the high one fixed, for μ = μ₀ + β·distance: the low level and
/// its share that make the variance of μ₀ + zσ least. `ending` gives how a test at a location ends in
/// its z, from (μ₀ − μ)/σ added to the design level's own; `reach` is the high level's distance and
/// `slope` β·reach/σ. None when testing at the design level itself is best.
pub fn best_pair(base: Base, ending: Ending, z: f64, known: bool, slope: f64) -> Option<Pair> {
    const STEPS: usize = 60;
    let plan = |place: f64| -> Option<(Accelerated, Vec<f64>, f64)> {
        let shifted = shift(ending, -slope * place);
        let high = shift(ending, -slope);
        let levels = vec![
            Level { distance: place, information: Information::expected(base, shifted.as_ending()) },
            Level { distance: 1.0, information: Information::expected(base, high.as_ending()) },
        ];
        let plan = Accelerated { levels, z, known };
        let shares = plan.best_shares()?;
        let variance = plan.variance(&shares)?;
        Some((plan, shares, variance))
    };
    // dV/dplace over the best shares, which do not move it to first order.
    let slope_at = |place: f64| -> f64 {
        let Some((plan, shares, variance)) = plan(place) else { return f64::NAN };
        let Some(state) = plan.state(&shares) else { return f64::NAN };
        let info = plan.levels[0].information;
        let (us, ub, u0) = if known { (0.0, state.u[0], state.u[1]) } else { (state.u[0], state.u[1], state.u[2]) };
        let v = [u0 + ub * place + (info.origin - z) * us, us];
        let v = if known { [v[0], 0.0] } else { v };
        let kv = info.location * v[0] + info.cross * v[1];
        let shifted = shift(ending, -slope * place);
        let changes = 2.0 * ub * kv - slope * drift(base, shifted.as_ending(), &info, v);
        -shares[0] * changes / variance
    };
    let mut best: Option<(usize, f64)> = None;
    for k in 1..STEPS {
        if let Some((_, _, v)) = plan(k as f64 / STEPS as f64)
            && v.is_finite()
            && best.is_none_or(|(_, least)| v < least)
        {
            best = Some((k, v));
        }
    }
    let (k, least) = best?;
    let alone = Information::expected(base, ending).variance(z, known);
    let alone = if alone.is_nan() { f64::INFINITY } else { alone };
    if k == 1 || k == STEPS - 1 || least >= alone {
        return None;
    }
    let (lo, mid, hi) = ((k - 1) as f64 / STEPS as f64, k as f64 / STEPS as f64, (k + 1) as f64 / STEPS as f64);
    let (at_lo, at_mid, at_hi) = (slope_at(lo), slope_at(mid), slope_at(hi));
    let (from, to) = if at_lo < 0.0 && at_mid >= 0.0 {
        (lo, mid)
    } else if at_mid <= 0.0 && at_hi > 0.0 {
        (mid, hi)
    } else {
        return None;
    };
    let place = crate::roots::brentq(slope_at, from, to, 1e-15, 4.0 * f64::EPSILON, 200).ok()?.root;
    let (_, shares, variance) = plan(place)?;
    Some(Pair { place, share: shares[0], variance })
}

/// An ending with its z moved, holding its own inspections.
enum Shifted {
    Failure,
    Time(f64),
    Inspections(Vec<f64>),
}

impl Shifted {
    fn as_ending(&self) -> Ending<'_> {
        match self {
            Shifted::Failure => Ending::Failure,
            Shifted::Time(z) => Ending::Time(*z),
            Shifted::Inspections(cuts) => Ending::Inspections(cuts),
        }
    }
}

fn shift(ending: Ending, by: f64) -> Shifted {
    match ending {
        Ending::Failure => Shifted::Failure,
        Ending::Time(z) => Shifted::Time(z + by),
        Ending::Inspections(cuts) => Shifted::Inspections(cuts.iter().map(|z| z + by).collect()),
    }
}
