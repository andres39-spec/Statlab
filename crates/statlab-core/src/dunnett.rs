//! The distribution of the largest of p Student's t statistics that share one control, behind
//! Dunnett's comparisons with a control and Hsu's with the best. With n₀ values of the control and
//! nᵢ of treatment i, the statistics Tᵢ = (ȳᵢ − ȳ₀)/(S√(1/nᵢ + 1/n₀)) are
//!
//! Tᵢ = (λᵢZ₀ + √(1 − λᵢ²)·Zᵢ)/s,  λᵢ = √(nᵢ/(nᵢ + n₀)),
//!
//! with Z₀, Z₁, …, Z_p independent standard normal values and s = √(χ²_ν/ν), so the correlation of
//! Tᵢ and Tⱼ is the product λᵢλⱼ, whatever the sizes, and given Z₀ and s they are independent. The
//! chance that the largest Tᵢ (or |Tᵢ|) passes c is then exactly the double integral
//!
//! ∫₀^∞ f_ν(s) M(c·s) ds,  M(w) = ∫ φ(z) [1 − Π(1 − qᵢ(z))] dz,
//! qᵢ(z) = Φ̄((w − λᵢz)/√(1 − λᵢ²))  (two-sided: also Φ̄((w + λᵢz)/√(1 − λᵢ²))).
//!
//! It is the upper tail that is integrated, with 1 − Π(1 − qᵢ) from the logarithms of the 1 − qᵢ, so
//! nothing cancels and a p-value of 1e-100 keeps its digits; the integrand is worked times e^{w²/2},
//! which its peaks have as a factor, near λᵢw. The inner integral is the trapezoidal rule, which
//! converges faster than any power of its step for a function as smooth as this one, or, when a
//! treatment is so much larger than the control that its peak is a needle, adaptive Gauss-Kronrod
//! quadrature broken at each peak; and ln M + w²/2, smooth, is
//! fitted by Chebyshev series on each piece of w the outer integral visits, once for all the
//! p-values and critical values of the same sizes. The outer integral is `range`'s, over ln s. The
//! critical value is found by Brent's method on the logarithm of the tail, between those of one
//! comparison alone and of Bonferroni's bound, which hold it. One comparison is Student's t exactly.
//! Checked against mpmath's Gauss-Legendre quadrature at 40 digits (`scripts/references/dunnettTests.py`)
//! within about 1e-14 of the tail, and against Dunnett's tables (Journal of the American Statistical
//! Association 50, 1955, and Biometrics 20, 1964).

use std::cell::RefCell;

use crate::anom::kronrod;
use crate::range::{Rule, log_studentized_over, t_isf, t_sf};
use crate::roots::brentq;
use crate::scipy::{log_ndtr, ndtr};

/// How far the fits reach either way: at w = 40 the tail is about e^−800.
const FIT_TOP: i32 = 40;
/// The nodes of each piece of the fit.
const FIT_NODES: usize = 24;
/// How many of a peak's own widths from it the integrand is dropped: e^(−9.5²/2) is about 1e-20.
const REACH: f64 = 9.5;
/// ln √(2π).
const LN_SQRT_2PI: f64 = 0.918_938_533_204_672_741_780_329_736_406;

/// Which way the comparisons look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The largest |Tᵢ|.
    Two,
    /// The largest Tᵢ.
    One,
}

/// Comparisons with the same λ.
struct Group {
    lambda: f64,
    /// √(1 − λ²).
    rest: f64,
    count: f64,
}

/// The upper tail of the largest of several t statistics with one control, for many p-values and
/// critical values with the same sizes.
pub struct Dunnett {
    groups: Vec<Group>,
    count: f64,
    side: Side,
    pieces: RefCell<Vec<Option<Vec<f64>>>>,
    rule: Rule,
}

impl Dunnett {
    /// For treatments of these sizes against a control of `control` values. Sizes need not be
    /// whole: they are 1/variance of each mean in units of σ².
    pub fn new(control: f64, treatments: &[f64], side: Side) -> Dunnett {
        Dunnett::with_loadings(treatments.iter().map(|size| (size / (size + control), control / (size + control))).collect(), side)
    }

    /// For comparisons with these correlations (a full matrix), as the differences of a linear
    /// model's fitted means from a control's have: none unless they are products λᵢλⱼ, which one
    /// control's independent means, a balanced design and nearly any two or three comparisons give.
    /// λᵢ² is ρᵢⱼρᵢₖ/ρⱼₖ, taken from the j and k most correlated, and every product is then held to
    /// its correlation within 1e-12. |T| does not know its statistic's sign, so two-sided comparisons
    /// may have a negative λ; one-sided ones may not.
    pub fn with_correlations(correlations: &[Vec<f64>], side: Side) -> Option<Dunnett> {
        const GAP: f64 = 1e-12;
        let m = correlations.len();
        let rho = |i: usize, j: usize| correlations[i][j];
        if (0..m).any(|i| (0..i).any(|j| !rho(i, j).is_finite() || (side == Side::One && rho(i, j) < 0.0))) {
            return None;
        }
        let squares: Vec<f64> = match m {
            0 => return None,
            1 => vec![0.5],
            2 => vec![rho(0, 1).abs(); 2],
            _ => (0..m)
                .map(|i| {
                    let others = || (0..m).filter(move |&j| j != i);
                    let (j, k) = others()
                        .flat_map(|j| others().filter(move |&k| k < j).map(move |k| (j, k)))
                        .max_by(|a, b| rho(a.0, a.1).abs().total_cmp(&rho(b.0, b.1).abs()))?;
                    let square = rho(i, j) * rho(i, k) / rho(j, k);
                    (0.0..1.0).contains(&square).then_some(square)
                })
                .collect::<Option<_>>()?,
        };
        // The signs, from the comparison with the largest λ.
        let first = (0..m).max_by(|&a, &b| squares[a].total_cmp(&squares[b]))?;
        let lambda = |i: usize| if i != first && rho(i, first) < 0.0 { -squares[i].sqrt() } else { squares[i].sqrt() };
        if squares.iter().any(|square| *square >= 1.0 - GAP)
            || (0..m).any(|i| (0..i).any(|j| (rho(i, j) - lambda(i) * lambda(j)).abs() > GAP))
        {
            return None;
        }
        Some(Dunnett::with_loadings(squares.into_iter().map(|square| (square, 1.0 - square)).collect(), side))
    }

    /// From each comparison's λ² and 1 − λ².
    fn with_loadings(mut loadings: Vec<(f64, f64)>, side: Side) -> Dunnett {
        let count = loadings.len() as f64;
        loadings.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut groups: Vec<Group> = Vec::new();
        let mut last = f64::NAN;
        for (square, rest) in loadings {
            match groups.last_mut() {
                // The same but for the rounding of the correlations they came from.
                Some(group) if (square - last).abs() <= 1e-14 * rest => group.count += 1.0,
                _ => {
                    groups.push(Group { lambda: square.sqrt(), rest: rest.sqrt(), count: 1.0 });
                    last = square;
                }
            }
        }
        Dunnett { groups, count, side, pieces: RefCell::new((0..2 * FIT_TOP).map(|_| None).collect()), rule: Rule::new() }
    }

    /// Whether the sizes and ν are ones the distribution has.
    fn valid(&self, nu: f64) -> bool {
        self.count >= 1.0 && nu > 0.0 && self.groups.iter().all(|g| g.lambda >= 0.0 && g.rest > 0.0)
    }

    /// ln[1 − Π(1 − qᵢ(z))], the chance given the control's z that some comparison passes w.
    fn log_passes(&self, w: f64, z: f64) -> f64 {
        let two = self.side == Side::Two;
        let ends = |g: &Group| ((g.lambda * z - w) / g.rest, (-g.lambda * z - w) / g.rest);
        let nearest = self.groups.iter().map(|g| if two { ends(g).0.max(ends(g).1) } else { ends(g).0 }).fold(f64::NEG_INFINITY, f64::max);
        if nearest > -30.0 {
            // −Σ ln(1 − qᵢ).
            let sum: f64 = self
                .groups
                .iter()
                .map(|g| {
                    let (up, down) = ends(g);
                    // The far side of a two-sided comparison, unless it is below 1e-17 of the near.
                    let far = if two && (down > -9.0 || down * down - up * up < 80.0) { ndtr(down) } else { 0.0 };
                    let q = ndtr(up) + far;
                    let log = if q > 0.5 { (ndtr(-up) - far).max(0.0).ln() } else { (-q).ln_1p() };
                    -g.count * log
                })
                .sum();
            return (-(-sum).exp_m1()).ln();
        }
        // All of them so small that they add (their products are below 1e-190 of them), and may be
        // too small for a double.
        let logs: Vec<f64> = self
            .groups
            .iter()
            .flat_map(|g| {
                let (up, down) = ends(g);
                [log_ndtr(up) + g.count.ln(), if two { log_ndtr(down) + g.count.ln() } else { f64::NEG_INFINITY }]
            })
            .collect();
        let top = logs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if top.is_finite() { top + logs.iter().map(|log| (log - top).exp()).sum::<f64>().ln() } else { top }
    }

    /// ln M(w) + ½w² for w > 0, ln M(w) for w <= 0, by the inner integral itself.
    fn direct(&self, w: f64) -> f64 {
        let half = if w > 0.0 { 0.5 * w * w } else { 0.0 };
        let mut f = |z: f64| {
            let scale = if w > 0.0 { 0.5 * (w - z) * (w + z) } else { -0.5 * z * z };
            (scale - LN_SQRT_2PI + self.log_passes(w, z)).exp()
        };
        // Where the integrand is: for w > 0 a treatment's term is at most e^(−(z − λw)²/2(1 − λ²)) of
        // e^(−w²/2) while λz < w, and beyond that φ(z) itself, past √(w² + 90) below 1e-20 of it.
        let (mut lo, mut hi) = (-REACH, REACH);
        let mut breaks: Vec<f64> = Vec::new();
        if w > 0.0 {
            (lo, hi) = (f64::INFINITY, (w * w + 2.0 * 45.0).sqrt());
            for g in &self.groups {
                let peak = g.lambda * w;
                lo = lo.min(peak - REACH * g.rest);
                hi = hi.max(peak + REACH * g.rest);
                breaks.extend([peak - g.rest, peak, peak + g.rest, w / g.lambda]);
            }
        }
        if self.side == Side::Two {
            // Even in z: twice the integral over z >= 0.
            lo = lo.max(0.0);
        }
        let narrowest = self.groups.iter().map(|g| g.rest).fold(1.0, f64::min);
        let twice = if self.side == Side::Two { 2.0 } else { 1.0 };
        if let Some(total) = trapezoid(&mut f, lo, hi, 0.9 * narrowest) {
            return (total * twice).ln().min(half);
        }
        breaks.retain(|z| *z > lo && *z < hi);
        breaks.push(lo);
        breaks.push(hi);
        breaks.sort_by(f64::total_cmp);
        // Neighbouring sizes put their breaks almost together: one is enough.
        breaks.dedup_by(|b, a| *b < hi && *b - *a < 0.3 * narrowest);
        let total = integral(&mut f, &breaks);
        (total * twice).ln().min(half)
    }

    /// ln M(w), for the outer integral on ν degrees of freedom: from the fit within 40 of 0, directly
    /// beyond.
    fn log_normal_sf(&self, w: f64, nu: f64) -> f64 {
        if w.is_nan() {
            return f64::NAN;
        }
        if self.side == Side::Two && w <= 0.0 || w <= -f64::from(FIT_TOP) {
            return 0.0;
        }
        let half = if w > 0.0 { 0.5 * w * w } else { 0.0 };
        if w >= f64::from(FIT_TOP) {
            // The outer integral's mass is at w < √ν (its w²(1 + ν/c²) is ν there), so with few
            // degrees of freedom a bound does this far out.
            return if nu <= 800.0 { (2.0 * self.count).ln() + log_ndtr(-w) } else { self.direct(w) - half };
        }
        // The largest |Tᵢ| of treatments far larger than the control bends within √(1 − λ²) of 0, so
        // there the pieces halve: [½, 1), [¼, ½) and so on, kept where the other side has its
        // negative w.
        let near = self.side == Side::Two && w < 1.0;
        let from = if near { (w.log2().floor()).exp2() } else { w.floor() };
        let width = if near { from } else { 1.0 };
        let index = if near { from.log2() as i32 + FIT_TOP } else { from as i32 + FIT_TOP };
        if index < 0 {
            return self.direct(w) - half;
        }
        let index = index as usize;
        let mut pieces = self.pieces.borrow_mut();
        let coefficients = pieces[index].get_or_insert_with(|| {
            let n = FIT_NODES as f64;
            let angle = |j: usize| std::f64::consts::PI * (j as f64 + 0.5) / n;
            let values: Vec<f64> = (0..FIT_NODES).map(|j| self.direct(from + 0.5 * width * (angle(j).cos() + 1.0))).collect();
            (0..FIT_NODES)
                .map(|i| {
                    let sum = crate::fsum(values.iter().enumerate().map(|(j, value)| value * (i as f64 * angle(j)).cos()));
                    sum * if i == 0 { 1.0 } else { 2.0 } / n
                })
                .collect()
        });
        let x = (2.0 * (w - from) / width - 1.0).clamp(-1.0, 1.0);
        // Clenshaw's recurrence.
        let (mut b1, mut b2) = (0.0, 0.0);
        for c in coefficients.iter().skip(1).rev() {
            (b1, b2) = (2.0 * x * b1 - b2 + c, b1);
        }
        (x * b1 - b2 + coefficients[0] - half).min(0.0)
    }

    fn log_sf(&self, c: f64, nu: f64) -> f64 {
        log_studentized_over(c, nu, &mut |w| self.log_normal_sf(w, nu), &self.rule)
    }

    /// P(max Tᵢ > c), or P(max |Tᵢ| > c), on ν degrees of freedom (∞: σ known), to its last digits
    /// however small: Dunnett's adjusted p-value.
    pub fn sf(&self, c: f64, nu: f64) -> f64 {
        if c.is_nan() || !self.valid(nu) {
            return f64::NAN;
        }
        if c == f64::INFINITY {
            return 0.0;
        }
        let two = self.side == Side::Two;
        if c == f64::NEG_INFINITY || (two && c <= 0.0) {
            return 1.0;
        }
        if self.count == 1.0 {
            return if two {
                2.0 * t_sf(c, nu)
            } else if c >= 0.0 {
                t_sf(c, nu)
            } else {
                1.0 - t_sf(-c, nu)
            };
        }
        self.log_sf(c, nu).exp()
    }

    /// The c with P(max Tᵢ > c), or P(max |Tᵢ| > c), = `upper` on ν degrees of freedom: Dunnett's
    /// critical value.
    pub fn isf(&self, upper: f64, nu: f64) -> f64 {
        if !(upper > 0.0 && upper < 1.0) || !self.valid(nu) {
            return f64::NAN;
        }
        // One comparison's c at a tail `a`.
        let one = |a: f64| match self.side {
            Side::Two => t_isf(0.5 * a, nu),
            Side::One if a < 0.5 => t_isf(a, nu),
            Side::One if a > 0.5 => -t_isf(1.0 - a, nu),
            Side::One => 0.0,
        };
        let low = one(upper);
        if self.count == 1.0 {
            return low;
        }
        let high = one(upper / self.count);
        let target = upper.ln();
        let gap = |c: f64| self.log_sf(c, nu) - target;
        let margin = |c: f64| 1e-9 * (1.0 + c.abs());
        let (mut low, mut high) = (low - margin(low), high + margin(high));
        // They hold it, but for their own rounding.
        let mut step = margin(high);
        while gap(low) < 0.0 && step < 1e12 {
            low -= step;
            step *= 8.0;
        }
        step = margin(high);
        while gap(high) > 0.0 && step < 1e12 {
            high += step;
            step *= 8.0;
        }
        brentq(gap, low, high, 1e-300, 4.0 * f64::EPSILON, 200).map(|root| root.root).unwrap_or(f64::NAN)
    }
}

/// ∫ f over [lo, hi] by the trapezoidal rule at multiples of a step, halved until two steps agree
/// within 1e-9: for an analytic f that falls like a normal density of width b, a step h leaves about
/// e^(−2π²b²/h²), so a half step then has no error left. f is even about 0 when lo is 0, and next to
/// nothing at the other ends. None when it takes too many points.
fn trapezoid(f: &mut impl FnMut(f64) -> f64, lo: f64, hi: f64, step: f64) -> Option<f64> {
    let mut step = step;
    let mut at = |step: f64, from: f64| -> f64 {
        // Multiples of the step, past `from` of one.
        let first = (lo / step - from).ceil().max(if lo == 0.0 { 0.0 } else { f64::NEG_INFINITY });
        let last = (hi / step - from).floor();
        crate::fsum((0..=(last - first).max(0.0) as usize).map(|j| {
            let k = first + j as f64 + from;
            f(k * step) * if k == 0.0 && lo == 0.0 { 0.5 } else { 1.0 }
        }))
    };
    if (hi - lo) / step > 1500.0 {
        return None;
    }
    let mut sum = at(step, 0.0);
    while (hi - lo) / step <= 6000.0 {
        let middles = at(step, 0.5);
        if (sum - middles).abs() <= 1e-9 * (sum + middles) {
            return Some(0.5 * step * (sum + middles));
        }
        sum += middles;
        step *= 0.5;
    }
    None
}

/// ∫ f over the pieces between `breaks`, bisecting the piece with the largest error until the
/// errors add to 1e-15 of the total.
fn integral(f: &mut impl FnMut(f64) -> f64, breaks: &[f64]) -> f64 {
    let mut parts: Vec<(f64, f64, f64, f64)> = breaks
        .windows(2)
        .map(|ends| {
            let (value, error) = kronrod(f, ends[0], ends[1]);
            (ends[0], ends[1], value, error)
        })
        .collect();
    loop {
        let total = crate::fsum(parts.iter().map(|part| part.2));
        let error: f64 = parts.iter().map(|part| part.3).sum();
        if error <= 1e-15 * total.abs() || error < 1e-300 || parts.len() >= 2000 {
            return total;
        }
        let worst = (0..parts.len()).max_by(|&i, &j| parts[i].3.total_cmp(&parts[j].3)).unwrap_or(0);
        let (lo, hi, _, _) = parts.swap_remove(worst);
        let middle = 0.5 * (lo + hi);
        for (from, to) in [(lo, middle), (middle, hi)] {
            let (value, error) = kronrod(f, from, to);
            parts.push((from, to, value, error));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The trapezoidal rule against Gauss-Kronrod quadrature.
    #[test]
    fn both_rules_give_the_same_integral() {
        for (control, sizes) in [(5.0, vec![5.0; 9]), (3.0, vec![2.0, 40.0, 40.0, 7.0]), (60.0, vec![2.0, 3.0])] {
            for side in [Side::Two, Side::One] {
                let tail = Dunnett::new(control, &sizes, side);
                for w in [0.03, 0.5, 2.0, 4.0, 9.0, 25.0] {
                    let mut f = |z: f64| (0.5 * (w - z) * (w + z) - LN_SQRT_2PI + tail.log_passes(w, z)).exp();
                    let (lo, hi) = if side == Side::Two { (0.0, 60.0) } else { (-60.0, 60.0) };
                    let peaks = [lo, 0.2 * w, 0.5 * w, 0.8 * w, w, w + 10.0, hi];
                    let twice = if side == Side::Two { 2.0 } else { 1.0 };
                    let gap = tail.direct(w) - (twice * integral(&mut f, &peaks)).ln();
                    assert!(gap.abs() <= 1e-15 * (10.0 + 0.5 * w * w), "{control} {sizes:?} {side:?}, w {w}: {gap:e}");
                }
            }
        }
    }

    /// The fits of ln M against the inner integral itself, relative to 1 + |ln M|.
    #[test]
    fn the_fit_follows_the_direct_values() {
        for (control, sizes) in [(5.0, vec![5.0; 3]), (3.0, vec![2.0, 40.0, 40.0, 7.0]), (400.0, vec![2.0, 3.0]), (2.0, vec![900.0, 4.0])] {
            for side in [Side::Two, Side::One] {
                let tail = Dunnett::new(control, &sizes, side);
                let ws = (-100..400).map(|j| f64::from(j) * 0.0996).chain((1..60).map(|j| 1.3f64.powi(-j)));
                for w in ws.filter(|w| side == Side::One || *w > 0.0) {
                    let direct = tail.direct(w) - if w > 0.0 { 0.5 * w * w } else { 0.0 };
                    let gap = (tail.log_normal_sf(w, f64::INFINITY) - direct).abs() / (1.0 + direct.abs());
                    assert!(gap <= 1e-14, "{control} {sizes:?} {side:?}, w {w}: {gap:e}");
                }
            }
        }
    }
}
