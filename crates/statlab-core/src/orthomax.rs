//! Orthogonal rotation of factor loadings by the orthomax family (P11): the rotation T that
//! maximizes Q = Σⱼ [Σᵢ bᵢⱼ⁴ − (γ/p)(Σᵢ bᵢⱼ²)²] over B = L·T, varimax for γ = 1, quartimax for
//! γ = 0 and equimax for γ = m/2.
//!
//! - Each start turns the columns two at a time by the angle that maximizes Q in their plane, which
//!   has a closed form (Kaiser, 1958), until no plane turns; Q can have more than one local
//!   maximum, so it starts from the loadings as they come and from fixed turns of them, and keeps
//!   the first of the best.
//! - The best is finished by Newton's method on the m(m − 1)/2 plane angles, the gradient in
//!   double-double and the Hessian's eigenvalues in doubles, so the angles are right to rounding.
//! - A direction in which Q does not bend (the Hessian's eigenvalue is 0 to rounding) leaves the
//!   rotation free, and another start as good with other axes means that it is not the only best;
//!   both are said.

use crate::double_double::{Dd, sum};
use crate::symmetric::eigen;

/// A share of Q's scale below which two values of Q, or a bend of it, are the same as 0.
const FLAT: f64 = 1e-9;

/// The rotation found.
#[derive(Clone, Debug)]
pub struct Rotation {
    /// T, m × m, orthogonal: the rotated loadings are L·T.
    pub turn: Vec<Vec<Dd>>,
    /// Q at the rotation.
    pub criterion: f64,
    /// Whether no other start reached as good a rotation with other axes.
    pub unique: bool,
    /// Whether Q bends down in every direction, so the axes are fixed.
    pub fixed: bool,
}

/// Turns columns j and k of every row by an angle whose cosine is c and sine s:
/// (bⱼ, bₖ) → (c·bⱼ + s·bₖ, c·bₖ − s·bⱼ).
fn turn64(rows: &mut [Vec<f64>], j: usize, k: usize, c: f64, s: f64) {
    for row in rows {
        let (x, y) = (row[j], row[k]);
        row[j] = c * x + s * y;
        row[k] = c * y - s * x;
    }
}

fn turn(rows: &mut [Vec<Dd>], j: usize, k: usize, c: Dd, s: Dd) {
    for row in rows {
        let (x, y) = (row[j], row[k]);
        row[j] = c * x + s * y;
        row[k] = c * y - s * x;
    }
}

fn criterion(b: &[Vec<f64>], m: usize, gamma: f64) -> f64 {
    let p = b.len() as f64;
    (0..m)
        .map(|j| {
            let squares: f64 = b.iter().map(|row| row[j] * row[j]).sum();
            b.iter().map(|row| row[j].powi(4)).sum::<f64>() - gamma / p * squares * squares
        })
        .sum()
}

/// Turns pairs of columns to their best angle until none turns: B and T.
fn climb(b: &mut [Vec<f64>], t: &mut [Vec<f64>], gamma: f64) {
    let (p, m) = (b.len() as f64, t.len());
    let scale: f64 = b.iter().map(|row| row.iter().map(|v| v * v).sum::<f64>().powi(2)).sum();
    for _ in 0..1000 {
        let mut most = 0.0f64;
        for j in 0..m {
            for k in j + 1..m {
                let (mut su, mut sv, mut sc, mut sd) = (0.0, 0.0, 0.0, 0.0);
                for row in b.iter() {
                    let (x, y) = (row[j], row[k]);
                    let (u, v) = (x * x - y * y, 2.0 * x * y);
                    su += u;
                    sv += v;
                    sc += u * u - v * v;
                    sd += 2.0 * u * v;
                }
                let (num, den) = (sd - 2.0 * gamma * su * sv / p, sc - gamma * (su * su - sv * sv) / p);
                if num.hypot(den) <= 1e-13 * scale {
                    continue; // Q does not change in this plane
                }
                let angle = num.atan2(den) / 4.0;
                most = most.max(angle.abs());
                let (s, c) = angle.sin_cos();
                turn64(b, j, k, c, s);
                turn64(t, j, k, c, s);
            }
        }
        if most < 1e-14 {
            break;
        }
    }
}

/// Start number `at`: no turn for 0, else every plane turned by a fixed angle of its own, the
/// fractional parts of multiples of the golden ratio over a half turn.
fn start(b: &mut [Vec<f64>], t: &mut [Vec<f64>], at: usize) {
    const GOLDEN: f64 = 0.618_033_988_749_894_9;
    let m = t.len();
    let mut plane = 0;
    for j in 0..m {
        for k in j + 1..m {
            plane += 1;
            let angle = std::f64::consts::PI * ((at * (2 * plane + 1)) as f64 * GOLDEN).fract();
            let (s, c) = angle.sin_cos();
            turn64(b, j, k, c, s);
            turn64(t, j, k, c, s);
        }
    }
}

/// The derivative of Q along the turn of each pair of columns, in double-double.
fn gradient(b: &[Vec<Dd>], pairs: &[(usize, usize)], gamma: f64) -> Vec<Dd> {
    let share = Dd::new(gamma) / Dd::new(b.len() as f64);
    let four = Dd::new(4.0);
    pairs
        .iter()
        .map(|&(j, k)| {
            let cubes = sum(b.iter().map(|row| row[j] * row[k] * (row[j].square() - row[k].square())));
            let apart = sum(b.iter().map(|row| row[j].square() - row[k].square()));
            let cross = sum(b.iter().map(|row| row[j] * row[k]));
            four * (cubes - share * apart * cross)
        })
        .collect()
}

/// Q's second derivatives along the turns: the derivative of `gradient` as another pair turns.
fn hessian(b: &[Vec<f64>], pairs: &[(usize, usize)], gamma: f64) -> Vec<Vec<f64>> {
    let share = gamma / b.len() as f64;
    let mut out = vec![vec![0.0; pairs.len()]; pairs.len()];
    for (at, &(j, k)) in pairs.iter().enumerate() {
        let apart: f64 = b.iter().map(|row| row[j] * row[j] - row[k] * row[k]).sum();
        let cross: f64 = b.iter().map(|row| row[j] * row[k]).sum();
        for (by, &(r, s)) in pairs.iter().enumerate() {
            if ![r, s].iter().any(|x| [j, k].contains(x)) {
                continue;
            }
            let (mut d_cubes, mut d_apart, mut d_cross) = (0.0, 0.0, 0.0);
            for row in b {
                // The change of columns r and s as they turn: (bᵣ, bₛ) → (bₛ, −bᵣ).
                let change = |x: usize| {
                    if x == r {
                        row[s]
                    } else if x == s {
                        -row[r]
                    } else {
                        0.0
                    }
                };
                let (x, y, dx, dy) = (row[j], row[k], change(j), change(k));
                d_cubes += (dx * y + x * dy) * (x * x - y * y) + x * y * 2.0 * (x * dx - y * dy);
                d_apart += 2.0 * (x * dx - y * dy);
                d_cross += dx * y + x * dy;
            }
            out[at][by] = 4.0 * (d_cubes - share * (d_apart * cross + apart * d_cross));
        }
    }
    out
}

/// The rotation of p × m loadings that maximizes the orthomax criterion with this γ. Every row must
/// be finite, near 1 in size at most.
pub fn orthomax(loadings: &[Vec<Dd>], gamma: f64) -> Rotation {
    let m = loadings.first().map_or(0, Vec::len);
    let identity = |one: f64| -> Vec<Vec<f64>> { (0..m).map(|i| (0..m).map(|j| if i == j { one } else { 0.0 }).collect()).collect() };
    let rounded: Vec<Vec<f64>> = loadings.iter().map(|row| row.iter().map(|v| v.to_f64()).collect()).collect();
    let mut turned: Vec<Vec<Dd>> = identity(1.0).iter().map(|row| row.iter().map(|&v| Dd::new(v)).collect()).collect();
    if m < 2 {
        return Rotation { turn: turned, criterion: criterion(&rounded, m, gamma), unique: true, fixed: true };
    }
    let scale: f64 = rounded.iter().map(|row| row.iter().map(|v| v * v).sum::<f64>().powi(2)).sum::<f64>().max(f64::MIN_POSITIVE);
    let starts = if m == 2 { 4 } else { 24.min(6 + 2 * m) };
    let found: Vec<(f64, Vec<Vec<f64>>)> = (0..starts)
        .map(|at| {
            let (mut b, mut t) = (rounded.clone(), identity(1.0));
            if at > 0 {
                start(&mut b, &mut t, at);
            }
            climb(&mut b, &mut t, gamma);
            (criterion(&b, m, gamma), t)
        })
        .collect();
    let top = found.iter().fold(f64::NEG_INFINITY, |best, (q, _)| best.max(*q));
    let good: Vec<&Vec<Vec<f64>>> = found.iter().filter(|(q, _)| *q >= top - FLAT * scale).map(|(_, t)| t).collect();
    let best = good[0].clone();
    // The same axes up to order and sign: T'ᵀT has one ±1 in every row.
    let same =
        |other: &[Vec<f64>]| (0..m).all(|j| (0..m).any(|k| (0..m).map(|i| best[i][j] * other[i][k]).sum::<f64>().abs() > 1.0 - 1e-6));
    let unique = good.iter().all(|t| same(t));

    // The best turn again in double-double, orthogonal to its last digit, then Newton's method.
    let mut b: Vec<Vec<Dd>> = loadings.to_vec();
    orthogonal(&best, &mut turned, &mut b, loadings);
    let pairs: Vec<(usize, usize)> = (0..m).flat_map(|j| (j + 1..m).map(move |k| (j, k))).collect();
    let near: Vec<Vec<f64>> = b.iter().map(|row| row.iter().map(|v| v.to_f64()).collect()).collect();
    let (bends, ways) = eigen(&hessian(&near, &pairs, gamma));
    let fixed = bends.iter().all(|v| *v < -FLAT * scale);
    for _ in 0..12 {
        let slope = gradient(&b, &pairs, gamma);
        let mut step = vec![Dd::ZERO; pairs.len()];
        for (bend, way) in bends.iter().zip(&ways) {
            if *bend >= -FLAT * scale {
                continue; // no bend: this way stays where the start left it
            }
            let along = sum(way.iter().zip(&slope).map(|(w, g)| g.mul_f64(*w))) / Dd::new(-bend);
            for (s, w) in step.iter_mut().zip(way) {
                *s = *s + along.mul_f64(*w);
            }
        }
        for (&(j, k), &s) in pairs.iter().zip(&step) {
            let c = (Dd::ONE - s.square()).sqrt();
            turn(&mut b, j, k, c, s);
            turn(&mut turned, j, k, c, s);
        }
        if step.iter().all(|s| s.hi.abs() < 1e-29) {
            break;
        }
    }
    let last: Vec<Vec<f64>> = b.iter().map(|row| row.iter().map(|v| v.to_f64()).collect()).collect();
    Rotation { turn: turned, criterion: criterion(&last, m, gamma), unique, fixed }
}

/// A turn found in doubles, made orthogonal in double-double (Gram and Schmidt), and L turned by it.
fn orthogonal(found: &[Vec<f64>], turned: &mut Vec<Vec<Dd>>, b: &mut Vec<Vec<Dd>>, loadings: &[Vec<Dd>]) {
    let m = found.len();
    let mut columns: Vec<Vec<Dd>> = (0..m).map(|j| found.iter().map(|row| Dd::new(row[j])).collect()).collect();
    for j in 0..m {
        for _ in 0..2 {
            for k in 0..j {
                let along = sum(columns[j].iter().zip(&columns[k]).map(|(x, y)| *x * *y));
                let other = columns[k].clone();
                for (x, y) in columns[j].iter_mut().zip(&other) {
                    *x = *x - along * *y;
                }
            }
        }
        let length = sum(columns[j].iter().map(|x| x.square())).sqrt();
        for x in &mut columns[j] {
            *x = *x / length;
        }
    }
    *turned = (0..m).map(|i| columns.iter().map(|column| column[i]).collect()).collect();
    *b = loadings.iter().map(|row| columns.iter().map(|column| sum(row.iter().zip(column).map(|(x, y)| *x * *y))).collect()).collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(values: &[&[f64]]) -> Vec<Vec<Dd>> {
        values.iter().map(|row| row.iter().map(|&v| Dd::new(v)).collect()).collect()
    }

    fn turned(l: &[Vec<Dd>], t: &[Vec<Dd>]) -> Vec<Vec<f64>> {
        l.iter().map(|row| (0..t.len()).map(|j| sum(row.iter().zip(t).map(|(x, r)| *x * r[j])).to_f64()).collect()).collect()
    }

    #[test]
    fn turns_a_mixed_simple_structure_back() {
        // Two clean factors turned by 0.6: varimax and quartimax both find the axes again.
        let (s, c) = 0.6f64.sin_cos();
        let clean = [[0.9, 0.0], [0.8, 0.0], [0.7, 0.0], [0.0, 0.8], [0.0, 0.6], [0.0, 0.7]];
        let mixed: Vec<Vec<Dd>> = clean
            .iter()
            .map(|[x, y]| vec![Dd::new(*x).mul_f64(c) + Dd::new(*y).mul_f64(s), Dd::new(*y).mul_f64(c) - Dd::new(*x).mul_f64(s)])
            .collect();
        for gamma in [0.0, 1.0] {
            let found = orthomax(&mixed, gamma);
            assert!(found.unique && found.fixed);
            let b = turned(&mixed, &found.turn);
            for row in &b {
                assert!(row.iter().filter(|v| v.abs() < 1e-15).count() == 1, "{b:?}");
            }
        }
    }

    #[test]
    fn the_gradient_is_zero_and_the_turn_orthogonal() {
        let l = rows(&[
            &[0.8, 0.2, 0.1],
            &[0.7, -0.3, 0.2],
            &[0.6, 0.5, -0.2],
            &[0.5, -0.4, 0.4],
            &[0.3, 0.6, 0.3],
            &[0.4, 0.1, -0.6],
            &[0.65, 0.15, 0.35],
        ]);
        for gamma in [0.0, 0.5, 1.0, 1.5] {
            let found = orthomax(&l, gamma);
            let b: Vec<Vec<Dd>> =
                l.iter().map(|row| (0..3).map(|j| sum(row.iter().zip(&found.turn).map(|(x, r)| *x * r[j]))).collect()).collect();
            for g in gradient(&b, &[(0, 1), (0, 2), (1, 2)], gamma) {
                assert!(g.hi.abs() < 1e-28, "{gamma}: {g:?}");
            }
            for j in 0..3 {
                for k in 0..3 {
                    let dot = sum(found.turn.iter().map(|row| row[j] * row[k])) - Dd::new(if j == k { 1.0 } else { 0.0 });
                    assert!(dot.hi.abs() < 1e-29);
                }
            }
        }
    }

    #[test]
    fn says_when_the_axes_are_free() {
        // Loadings evenly spread on a circle: with enough of them Q is the same at every angle.
        let l: Vec<Vec<Dd>> =
            (0..8).map(|i| (std::f64::consts::PI * f64::from(i) / 8.0).sin_cos()).map(|(s, c)| vec![Dd::new(c), Dd::new(s)]).collect();
        assert!(!orthomax(&l, 1.0).fixed);
        assert!(orthomax(&l[..3], 1.0).fixed);
    }
}
