//! Factor analysis (P11): the common factors behind 3 to 50 variables, from their rows or from a
//! correlation or covariance matrix, by principal components or maximum likelihood, rotated by the
//! orthomax family, with each row's scores.
//!
//! - From rows, the correlation or covariance matrix is worked as `principal_components.rs` works
//!   it, in double-double and in scaled units; rows with a missing value are left out.
//! - Principal components: the loadings are √λⱼ·eⱼ of the first m eigenvalues.
//! - Maximum likelihood fits the correlation matrix R (the covariance matrix has the same solution,
//!   its loadings times the standard deviations). With θ₁ ≥ … ≥ θ_p the eigenvalues of
//!   Ψ^(−½)RΨ^(−½), the discrepancy at the best loadings for Ψ is F = Σ_{k>m}(θₖ − ln θₖ − 1)
//!   (Jöreskog, 1967; Lawley and Maxwell, 1971). F is minimized over ln ψ by Newton's method with
//!   its exact second derivatives, steps shortened until F falls, from several starts, and finished
//!   with the gradient in double-double, so the solution is right to rounding.
//! - A Heywood case, a specific variance of 0, is solved for what it is rather than bounded away
//!   from 0: with ψ = 0 for the variables of a set B, F is that of m − |B| factors on the partial
//!   correlations of the others given B, and it is a minimum when F's derivative in each of those
//!   ψ is not below 0 there.
//! - The test of fit is Bartlett's: (n − 1 − (2p + 4m + 5)/6)·F on ((p − m)² − p − m)/2 degrees of
//!   freedom.
//! - Whether the variables move together at all is Bartlett's (1950) test of sphericity:
//!   −(n − 1 − (2p + 5)/6)·ln |R| on p(p − 1)/2 degrees of freedom, none when R is singular.
//! - The rotation maximizes the orthomax criterion (`statlab-core`'s `orthomax.rs`), on rows scaled
//!   to communality 1 when asked (Kaiser's normalization). Rotated factors are listed by the
//!   variance they explain, the largest first, and every factor is turned so that its largest
//!   loading is positive.
//! - Score coefficients are the regression ones, R⁻¹L, which for principal components are
//!   L(LᵀL)⁻¹; the scores are the standardized values (or, with the covariance matrix, the
//!   departures from the means) times them.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::double_double::{Dd, sum};
use statlab_core::orthomax::orthomax;
use statlab_core::pymath::ldexp;
use statlab_core::symmetric::{cholesky, eigen};

use crate::EngineError;
use crate::basic_tests::chi2_ge;
use crate::principal_components::{
    MOST_COLUMNS, MOST_ROWS, TIE_SHARE, ZERO_SHARE, binary_exponent, centre, cross_products, jacobi, must_turn,
};

/// A specific variance below this in the search is tried as 0.
const LOW: f64 = 1e-3;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FactorInput {
    /// The variables' values, a list for each; none when `given` holds their matrix.
    #[serde(default)]
    pub columns: Option<Vec<Vec<Option<f64>>>>,
    /// A correlation or covariance matrix, row by row; a missing element takes its mirror's value.
    #[serde(default)]
    pub given: Option<Vec<Vec<Option<f64>>>>,
    /// How many rows a given matrix comes from, for the test of fit.
    #[serde(default)]
    pub n: Option<f64>,
    /// "correlation" or "covariance": what the factors explain.
    pub matrix: String,
    /// "principal" or "ml".
    pub method: String,
    /// The number of factors; as many as eigenvalues above the average when none.
    #[serde(default)]
    pub factors: Option<usize>,
    /// "none", "varimax", "quartimax", "equimax" or "orthomax".
    pub rotation: String,
    /// The orthomax rotation's γ.
    #[serde(default)]
    pub gamma: Option<f64>,
    /// Kaiser's normalization.
    #[serde(default)]
    pub normalize: bool,
    /// Whether to give every factor's scores (else the first two's, for the plot).
    #[serde(default)]
    pub scores: bool,
}

fn err(message: impl Into<String>) -> EngineError {
    EngineError::new(message)
}

/// A matrix read from its cells: square, symmetric, with a diagonal above 0.
fn read_matrix(cells: &[Vec<Option<f64>>]) -> Result<Vec<Vec<f64>>, EngineError> {
    let p = cells.len();
    if cells.iter().any(|row| row.len() != p) {
        return Err(err("The matrix must be square: as many rows as columns."));
    }
    let at = |i: usize, j: usize| cells[i][j].filter(|v| v.is_finite());
    // Its lower triangle, then the whole.
    let mut lower: Vec<Vec<f64>> = Vec::with_capacity(p);
    for i in 0..p {
        let mut row = Vec::with_capacity(i + 1);
        for j in 0..=i {
            row.push(match (at(i, j), at(j, i)) {
                (Some(a), Some(b)) => {
                    let size = (at(i, i).unwrap_or(0.0).abs().sqrt() * at(j, j).unwrap_or(0.0).abs().sqrt()).max(a.abs());
                    if (a - b).abs() > 1e-6 * size {
                        return Err(err(format!("The matrix must be symmetric: rows {} and {} disagree.", j + 1, i + 1)));
                    }
                    a
                }
                (Some(a), None) | (None, Some(a)) => a,
                (None, None) => return Err(err(format!("The matrix is missing its value at row {}, column {}.", i + 1, j + 1))),
            });
        }
        if row[i] <= 0.0 {
            return Err(err(format!("The matrix's diagonal must be above 0: row {} is not.", i + 1)));
        }
        lower.push(row);
    }
    Ok((0..p).map(|i| (0..p).map(|j| lower[i.max(j)][i.min(j)]).collect()).collect())
}

/// The loadings turned: with T the turn, whether it is the only best, and whether every direction of it
/// is fixed by the criterion.
struct Rotated {
    loadings: Vec<Vec<Dd>>,
    turn: Vec<Vec<Dd>>,
    unique: bool,
    fixed: bool,
}

/// θ − ln θ − 1, which is near (θ − 1)²/2 where θ is near 1.
fn gap(theta: Dd) -> f64 {
    let t = (theta - Dd::ONE).to_f64();
    if t.abs() > 0.05 {
        return t - t.ln_1p();
    }
    // Σ_{k≥2} (−t)^k/k.
    let (mut term, mut out) = (-t, 0.0);
    for k in 2..40 {
        term *= -t;
        out += term / f64::from(k);
        if term.abs() < 1e-20 * out.abs() {
            break;
        }
    }
    out
}

/// F, its gradient and its second derivatives in ln ψ, at given ln ψ, in doubles.
struct Surface {
    f: f64,
    gradient: Vec<f64>,
    hessian: Vec<Vec<f64>>,
}

/// Ψ^(−½)RΨ^(−½) at these ψ.
fn scaled(r: &[Vec<f64>], psi: &[f64]) -> Vec<Vec<f64>> {
    let root: Vec<f64> = psi.iter().map(|v| v.sqrt()).collect();
    r.iter().enumerate().map(|(i, row)| row.iter().enumerate().map(|(j, v)| v / (root[i] * root[j])).collect()).collect()
}

fn discrepancy(theta: &[f64], m: usize) -> f64 {
    if theta.last().is_none_or(|v| *v <= 0.0) {
        return f64::INFINITY;
    }
    theta[m..].iter().map(|&v| gap(Dd::new(v))).sum()
}

fn second_derivatives(theta: &[f64], omega: &[Vec<f64>], m: usize) -> Vec<Vec<f64>> {
    let p = theta.len();
    let mut out = vec![vec![0.0; p]; p];
    let mut add = |weight: f64, v: &[f64]| {
        for i in 0..p {
            let w = weight * v[i];
            for (x, y) in out[i].iter_mut().zip(v) {
                *x += w * y;
            }
        }
    };
    for k in m..p {
        for l in 0..m {
            let v: Vec<f64> = (0..p).map(|i| omega[k][i] * omega[l][i]).collect();
            // θₖ < θₗ, and at a tie the direction is flat to first order: bounded.
            let apart = (theta[k] - theta[l]).min(-1e-12 * theta[l]);
            add((theta[k] - 1.0) * (theta[k] + theta[l]) / apart, &v);
        }
    }
    for i in 0..p {
        for j in 0..p {
            let along = |weight: &dyn Fn(usize) -> f64| -> f64 { (m..p).map(|k| weight(k) * omega[k][i] * omega[k][j]).sum() };
            out[i][j] += along(&|k| theta[k]) * along(&|_| 1.0);
        }
    }
    out
}

fn surface(r: &[Vec<f64>], psi: &[f64], m: usize) -> Surface {
    let (theta, omega) = eigen(&scaled(r, psi));
    let p = psi.len();
    let gradient = (0..p).map(|i| (m..p).map(|k| (1.0 - theta[k]) * omega[k][i] * omega[k][i]).sum()).collect();
    Surface { f: discrepancy(&theta, m), gradient, hessian: second_derivatives(&theta, &omega, m) }
}

/// The step that solves H·δ = −g, each direction of H taken by the size of its bend.
fn newton(hessian: &[Vec<f64>], gradient: &[f64]) -> Vec<f64> {
    let (values, vectors) = eigen(hessian);
    let top = values.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(1e-300);
    let mut step = vec![0.0; gradient.len()];
    for (value, vector) in values.iter().zip(&vectors) {
        let along: f64 = vector.iter().zip(gradient).map(|(v, g)| v * g).sum();
        // A direction that does not bend up is taken by its size, so every step goes down.
        let bend = value.abs().max(1e-10 * top);
        for (s, v) in step.iter_mut().zip(vector) {
            *s -= along / bend * v;
        }
    }
    step
}

/// A solution: the variables whose specific variance is 0, every specific variance, and F.
#[derive(Clone, Debug)]
struct Solution {
    zero: Vec<usize>,
    psi: Vec<f64>,
    f: f64,
}

/// The partial covariances of the variables outside B given those in B, or none when B's own
/// correlations are singular.
fn partial(r: &[Vec<Dd>], zero: &[usize], rest: &[usize]) -> Option<Vec<Vec<Dd>>> {
    let inner: Vec<Vec<Dd>> = zero.iter().map(|&i| zero.iter().map(|&j| r[i][j]).collect()).collect();
    let factor = cholesky(&inner, ZERO_SHARE).ok()?;
    let half: Vec<Vec<Dd>> = rest.iter().map(|&i| factor.forward(&zero.iter().map(|&j| r[i][j]).collect::<Vec<_>>())).collect();
    Some(
        rest.iter()
            .enumerate()
            .map(|(a, &i)| {
                rest.iter().enumerate().map(|(b, &j)| r[i][j] - sum(half[a].iter().zip(&half[b]).map(|(x, y)| *x * *y))).collect()
            })
            .collect(),
    )
}

fn rounded(matrix: &[Vec<Dd>]) -> Vec<Vec<f64>> {
    matrix.iter().map(|row| row.iter().map(|v| v.to_f64()).collect()).collect()
}

fn others(p: usize, zero: &[usize]) -> Vec<usize> {
    (0..p).filter(|i| !zero.contains(i)).collect()
}

/// F's derivatives in the specific variances held at 0: the diagonal of Σ⁻¹(Σ − R)Σ⁻¹.
fn pull(r: &[Vec<Dd>], solution: &Solution, m: usize) -> Option<Vec<f64>> {
    let p = r.len();
    let loadings = loadings(r, solution, m)?;
    let sigma: Vec<Vec<Dd>> = (0..p)
        .map(|i| {
            (0..p)
                .map(|j| {
                    let common = sum(loadings[i].iter().zip(&loadings[j]).map(|(x, y)| *x * *y));
                    if i == j { common + Dd::new(solution.psi[i]) } else { common }
                })
                .collect()
        })
        .collect();
    let inverse = cholesky(&sigma, 0.0).ok()?.inverse();
    let apart: Vec<Vec<Dd>> = (0..p).map(|i| (0..p).map(|j| sigma[i][j] - r[i][j]).collect()).collect();
    Some(
        solution
            .zero
            .iter()
            .map(|&i| sum((0..p).map(|a| inverse[i][a] * sum((0..p).map(|b| apart[a][b] * inverse[b][i])))).to_f64())
            .collect(),
    )
}

/// The loadings that go with a solution's specific variances: with none at 0, the canonical ones,
/// Ψ^½Ω(Θ − I)^½; with some, first the principal axes of those variables, on which every other is
/// regressed, then the canonical loadings of the rest's partial correlations.
fn loadings(r: &[Vec<Dd>], solution: &Solution, m: usize) -> Option<Vec<Vec<Dd>>> {
    let exact: Vec<Dd> = solution.psi.iter().map(|&v| Dd::new(v)).collect();
    loadings_at(r, &solution.zero, &exact, m)
}

fn loadings_at(r: &[Vec<Dd>], zero: &[usize], psi: &[Dd], m: usize) -> Option<Vec<Vec<Dd>>> {
    let p = r.len();
    let b = zero.len();
    let mut out = vec![vec![Dd::ZERO; m]; p];
    if b > 0 {
        let inner: Vec<Vec<Dd>> = zero.iter().map(|&i| zero.iter().map(|&j| r[i][j]).collect()).collect();
        let (values, vectors) = jacobi(&inner);
        let mut order: Vec<usize> = (0..b).collect();
        order.sort_by(|&x, &y| values[y].hi.total_cmp(&values[x].hi).then(x.cmp(&y)));
        for (k, &c) in order.iter().enumerate() {
            let root = values[c].sqrt();
            for (i, row) in out.iter_mut().enumerate() {
                row[k] = sum(zero.iter().enumerate().map(|(a, &j)| r[i][j] * vectors[a][c])) / root;
            }
        }
    }
    let rest = others(p, zero);
    if m > b {
        let inner = partial(r, zero, &rest)?;
        let (theta, omega) = canonical(&inner, &rest.iter().map(|&i| psi[i]).collect::<Vec<_>>());
        for k in 0..m - b {
            let over = theta[k] - Dd::ONE;
            let root = if over.hi > 0.0 { over.sqrt() } else { Dd::ZERO };
            for (a, &i) in rest.iter().enumerate() {
                out[i][b + k] = psi[i].sqrt() * omega[a][k] * root;
            }
        }
    }
    Some(out)
}

/// The eigenvalues of Ψ^(−½)RΨ^(−½), largest first, and its eigenvectors as columns.
fn canonical(r: &[Vec<Dd>], psi: &[Dd]) -> (Vec<Dd>, Vec<Vec<Dd>>) {
    let p = r.len();
    let root: Vec<Dd> = psi.iter().map(|v| v.sqrt()).collect();
    let star: Vec<Vec<Dd>> = (0..p).map(|i| (0..p).map(|j| r[i][j] / (root[i] * root[j])).collect()).collect();
    let (values, vectors) = jacobi(&star);
    let mut order: Vec<usize> = (0..p).collect();
    order.sort_by(|&x, &y| values[y].hi.total_cmp(&values[x].hi).then(x.cmp(&y)));
    (order.iter().map(|&c| values[c]).collect(), vectors.iter().map(|row| order.iter().map(|&c| row[c]).collect()).collect())
}

/// Maximum likelihood with these variables' specific variances at 0, from a start, or none when it
/// does not settle. `r` is a correlation matrix.
fn descend(r: &[Vec<Dd>], zero: &[usize], m: usize, start: &[f64], depth: usize) -> Option<Solution> {
    let p = r.len();
    let rest = others(p, zero);
    let inner = partial(r, zero, &rest)?;
    if inner.iter().enumerate().any(|(i, row)| row[i].hi <= ZERO_SHARE) {
        return None;
    }
    let free = m - zero.len();
    let plain = rounded(&inner);
    let whole = |psi: &[f64], f: f64| {
        let mut all = vec![0.0; p];
        for (&i, v) in rest.iter().zip(psi) {
            all[i] = *v;
        }
        Solution { zero: zero.to_vec(), psi: all, f }
    };
    if free == 0 {
        // No factor left: each specific variance is the whole partial variance.
        let psi: Vec<f64> = (0..rest.len()).map(|i| plain[i][i]).collect();
        let f = discrepancy(&eigen(&scaled(&plain, &psi)).0, 0);
        return Some(whole(&psi, f));
    }
    let mut psi: Vec<f64> = rest.iter().enumerate().map(|(a, &i)| (start[i] * plain[a][a]).max(LOW)).collect();
    let mut tried: Vec<Vec<usize>> = Vec::new();
    let mut now = surface(&plain, &psi, free);
    for _ in 0..200 {
        // Specific variances near 0: the minimum may have them at 0.
        let mut low: Vec<usize> = (0..rest.len()).filter(|&a| psi[a] < LOW * plain[a][a]).collect();
        low.sort_by(|&a, &b| psi[a].total_cmp(&psi[b]));
        low.truncate(free);
        low.sort_unstable();
        if !low.is_empty() && !tried.contains(&low) && depth < 6 {
            let mut more: Vec<usize> = zero.iter().copied().chain(low.iter().map(|&a| rest[a])).collect();
            more.sort_unstable();
            tried.push(low);
            let share: Vec<f64> = (0..p).map(|i| rest.iter().position(|&x| x == i).map_or(0.5, |a| psi[a] / plain[a][a])).collect();
            if let Some(found) = descend(r, &more, m, &share, depth + 1)
                && pull(r, &found, m).is_some_and(|pulls| pulls.iter().all(|v| *v >= -1e-10))
            {
                return Some(found);
            }
        }
        let step = newton(&now.hessian, &now.gradient);
        let most = step.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        if most < 1e-9 {
            return Some(whole(&psi, now.f));
        }
        let mut share = (1.5 / most).min(1.0);
        let slope: f64 = step.iter().zip(&now.gradient).map(|(s, g)| s * g).sum();
        let mut moved = false;
        for _ in 0..50 {
            let next: Vec<f64> = psi.iter().zip(&step).map(|(v, s)| (v * (share * s).exp()).max(1e-14)).collect();
            let there = surface(&plain, &next, free);
            if there.f <= now.f + 1e-4 * share * slope || (share == 1.0 && most < 1e-5 && there.f <= now.f + 1e-13 * now.f.max(1e-3)) {
                psi = next;
                now = there;
                moved = true;
                break;
            }
            share /= 2.0;
        }
        if !moved {
            // F no longer falls beyond its rounding: a minimum if the step is small.
            return (most < 1e-5).then(|| whole(&psi, now.f));
        }
    }
    None
}

/// The specific variances of a solution to the last digit of double-double: Newton's steps with
/// the gradient in double-double. Also F, and whether F bends up in every direction there.
fn finish(r: &[Vec<Dd>], solution: &Solution, m: usize) -> Option<(Vec<Dd>, f64, bool, f64)> {
    let p = r.len();
    let rest = others(p, &solution.zero);
    let inner = partial(r, &solution.zero, &rest)?;
    let free = m - solution.zero.len();
    let k = rest.len();
    let mut psi: Vec<Dd> = rest.iter().enumerate().map(|(a, &i)| if free == 0 { inner[a][a] } else { Dd::new(solution.psi[i]) }).collect();
    let (mut bends, mut ways): (Vec<f64>, Vec<Vec<f64>>) = (Vec::new(), Vec::new());
    let mut f = 0.0;
    let mut least = f64::INFINITY;
    for at in 0..10 {
        let (theta, omega) = canonical(&inner, &psi);
        f = theta[free..].iter().map(|v| gap(*v)).sum();
        least = if free > 0 { (theta[free - 1] - Dd::ONE).to_f64() } else { f64::INFINITY };
        if free == 0 {
            break;
        }
        if at == 0 {
            let near: Vec<f64> = theta.iter().map(|v| v.to_f64()).collect();
            let rows: Vec<Vec<f64>> = (0..k).map(|c| omega.iter().map(|row| row[c].to_f64()).collect()).collect();
            (bends, ways) = eigen(&second_derivatives(&near, &rows, free));
        }
        let gradient: Vec<Dd> = (0..k).map(|i| sum((free..k).map(|c| (Dd::ONE - theta[c]) * omega[i][c].square()))).collect();
        let mut step = vec![Dd::ZERO; k];
        for (bend, way) in bends.iter().zip(&ways) {
            if *bend <= 1e-12 * bends[0] {
                continue;
            }
            let along = sum(way.iter().zip(&gradient).map(|(w, g)| g.mul_f64(*w))) / Dd::new(*bend);
            for (s, w) in step.iter_mut().zip(way) {
                *s = *s - along.mul_f64(*w);
            }
        }
        // ψ·e^δ, δ small.
        for (v, s) in psi.iter_mut().zip(&step) {
            *v = *v * (Dd::ONE + *s + s.square().scale(-1));
        }
        if step.iter().all(|s| s.hi.abs() < 1e-28) {
            break;
        }
    }
    let bends_up = free == 0 || bends.last().is_some_and(|last| *last > 1e-10 * bends[0]);
    let mut all = vec![Dd::ZERO; p];
    for (&i, v) in rest.iter().zip(&psi) {
        all[i] = *v;
    }
    Some((all, f, bends_up, least))
}

struct MaximumLikelihood {
    loadings: Vec<Vec<Dd>>,
    psi: Vec<Dd>,
    zero: Vec<usize>,
    f: f64,
    /// The local minima the starts found, F at each, the best first.
    minima: usize,
}

fn maximum_likelihood(r: &[Vec<Dd>], m: usize) -> Result<MaximumLikelihood, EngineError> {
    let p = r.len();
    let factor = cholesky(r, ZERO_SHARE).map_err(|j| {
        err(format!("Maximum likelihood needs variables that are not combinations of each other: leave out variable {}, or use principal components.", j + 1))
    })?;
    let inverse = factor.inverse();
    let share = 1.0 - m as f64 / (2.0 * p as f64);
    let usual: Vec<f64> = (0..p).map(|i| share / inverse[i][i].to_f64()).collect();
    let mut starts = vec![usual.clone(), vec![0.5; p], vec![0.9; p]];
    // One variable at a time taken as nearly all common, where a Heywood case would lie.
    if p <= 15 {
        for i in 0..p {
            let mut start = usual.clone();
            start[i] = 0.02;
            starts.push(start);
        }
    }
    let mut found: Vec<Solution> = starts.iter().filter_map(|start| descend(r, &[], m, start, 0)).collect();
    found.sort_by(|a, b| a.f.total_cmp(&b.f));
    let not_found = || err("Maximum likelihood did not settle on a solution for these data: try fewer factors, or principal components.");
    let best = found.first().ok_or_else(not_found)?.clone();
    let mut minima = 1;
    let mut last = best.f;
    for other in &found {
        if other.f > last + 1e-7 * last.max(1e-3) {
            minima += 1;
            last = other.f;
        }
    }
    let (psi, f, bends_up, least) = finish(r, &best, m).ok_or_else(not_found)?;
    if !bends_up || least < 1e-9 {
        return Err(err(
            "The maximum likelihood solution is not unique: other loadings fit these correlations equally well, as when fewer factors already explain them. Ask for fewer factors, or use principal components.",
        ));
    }
    let loadings = loadings_at(r, &best.zero, &psi, m).ok_or_else(not_found)?;
    Ok(MaximumLikelihood { loadings, psi, zero: best.zero, f, minima })
}

/// The matrix the factors explain, in scaled units: element (i, j) is `matrix[i][j]`·2^(−sᵢ − sⱼ)
/// of the real one, with the variables' standard deviations and, from rows, their departures.
struct Study {
    matrix: Vec<Vec<Dd>>,
    correlations: Vec<Vec<Dd>>,
    /// Each variable's standard deviation, in scaled units.
    sds: Vec<Dd>,
    shift: Vec<i32>,
    n: Option<usize>,
    left_out: usize,
    rows: Vec<usize>,
    means: Option<Vec<f64>>,
    departures: Vec<Vec<Dd>>,
}

fn correlations_of(covariance: &[Vec<Dd>]) -> Vec<Vec<Dd>> {
    let p = covariance.len();
    (0..p)
        .map(|a| (0..p).map(|b| if a == b { Dd::ONE } else { covariance[a][b] / (covariance[a][a] * covariance[b][b]).sqrt() }).collect())
        .collect()
}

fn from_rows(columns: &[Vec<Option<f64>>], covariance: bool) -> Result<Study, EngineError> {
    let p = columns.len();
    if columns.iter().any(|c| c.len() > MOST_ROWS) {
        return Err(err(format!("Factor analysis takes at most {MOST_ROWS} rows.")));
    }
    let centred = centre(columns);
    let n = centred.rows.len();
    if n < 3 {
        return Err(err("Factor analysis needs at least three rows with a value in every column."));
    }
    let size = |j: usize| centred.departures[j].iter().fold(0.0f64, |m, d| m.max(d.hi.abs()));
    let own: Vec<i32> = (0..p).map(|j| -binary_exponent(size(j))).collect();
    let common = own.iter().copied().min().unwrap_or(0);
    let scaled: Vec<Vec<Dd>> = (0..p).map(|j| centred.departures[j].iter().map(|d| d.scale(own[j])).collect()).collect();
    let cov = cross_products(&scaled, Dd::new((n - 1) as f64));
    for j in 0..p {
        let sd = ldexp(cov[j][j].sqrt().to_f64(), -own[j]);
        // A spread within a few units in the last place of the values is rounding, none at all.
        if sd.partial_cmp(&(4.0 * f64::EPSILON * centred.largest[j])) != Some(std::cmp::Ordering::Greater) {
            return Err(err(format!("Every column needs some spread: column {} has the same value in every row used.", j + 1)));
        }
        let variance = ldexp(cov[j][j].to_f64(), -2 * own[j]);
        if covariance && (!variance.is_finite() || variance < f64::MIN_POSITIVE) {
            return Err(err(
                "The values are too large or too small for their variances to be worked out: record them in other units, or use the correlation matrix.",
            ));
        }
    }
    // With the covariance matrix, one scale for every column, the largest's.
    let shift: Vec<i32> = if covariance { vec![common; p] } else { own.clone() };
    let matrix: Vec<Vec<Dd>> = (0..p).map(|a| (0..p).map(|b| cov[a][b].scale(shift[a] - own[a] + shift[b] - own[b])).collect()).collect();
    let departures = (0..p).map(|j| scaled[j].iter().map(|d| d.scale(shift[j] - own[j])).collect()).collect();
    Ok(Study {
        correlations: correlations_of(&cov),
        sds: (0..p).map(|j| matrix[j][j].sqrt()).collect(),
        matrix,
        shift,
        n: Some(n),
        left_out: centred.left_out,
        rows: centred.rows,
        means: Some(centred.means),
        departures,
    })
}

fn from_matrix(given: &[Vec<Option<f64>>], n: Option<f64>) -> Result<Study, EngineError> {
    let values = read_matrix(given)?;
    let p = values.len();
    let n = match n {
        None => None,
        Some(n) if n >= 3.0 && n.fract() == 0.0 && n <= 1e15 => Some(n as usize),
        Some(_) => return Err(err("The number of rows behind the matrix must be a whole number of 3 or more.")),
    };
    let top = values.iter().enumerate().fold(0.0f64, |m, (i, row)| m.max(row[i]));
    // An even power of two, so that the standard deviations scale exactly too.
    let half = -(binary_exponent(top).div_euclid(2));
    let matrix: Vec<Vec<Dd>> = values.iter().map(|row| row.iter().map(|&v| Dd::new(v).scale(2 * half)).collect()).collect();
    if (0..p).any(|j| matrix[j][j].hi < 1e-200) {
        return Err(err(
            "The values are too large or too small for their variances to be worked out: record them in other units, or use the correlation matrix.",
        ));
    }
    let correlations = correlations_of(&matrix);
    let (roots, _) = eigen(&rounded(&correlations));
    if roots.last().is_some_and(|v| *v < -1e-6 * roots[0]) {
        return Err(err("No data can have this matrix: it has a negative eigenvalue. Check its values, or type them with more digits."));
    }
    Ok(Study {
        sds: (0..p).map(|j| matrix[j][j].sqrt()).collect(),
        matrix,
        correlations,
        shift: vec![half; p],
        n,
        left_out: 0,
        rows: Vec::new(),
        means: None,
        departures: Vec::new(),
    })
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// Bartlett's test that the variables are uncorrelated, from the rows behind the correlations.
fn sphericity(correlations: &[Vec<Dd>], n: Option<usize>) -> Option<Value> {
    let p = correlations.len();
    let factor = n.map(|n| n as f64 - 1.0 - (2 * p + 5) as f64 / 6.0).filter(|v| *v > 0.0)?;
    let (roots, _) = jacobi(correlations);
    let top = roots.iter().fold(0.0f64, |m, v| m.max(v.to_f64()));
    if roots.iter().any(|v| v.to_f64() <= ZERO_SHARE * top) {
        return None;
    }
    let log = sum(roots.iter().map(|v| Dd::new((*v - Dd::ONE).to_f64().ln_1p())));
    let (chi, df) = ((-factor * log.to_f64()).max(0.0), p * (p - 1) / 2);
    Some(json!({ "chi": chi, "df": df, "p": finite(chi2_ge(chi, df as f64)) }))
}

/// Each factor's variance: the sum of its squared loadings.
fn explained(loadings: &[Vec<Dd>], m: usize) -> Vec<Dd> {
    (0..m).map(|j| sum(loadings.iter().map(|row| row[j].square()))).collect()
}

/// The factor analysis.
#[allow(clippy::needless_range_loop, reason = "a variable's index reads several matrices and lists at once")]
pub fn factor_analysis(input: &FactorInput) -> Result<Value, EngineError> {
    let covariance = match input.matrix.as_str() {
        "correlation" => false,
        "covariance" => true,
        _ => return Err(err("The matrix is the correlation or the covariance matrix.")),
    };
    let ml = match input.method.as_str() {
        "principal" => false,
        "ml" => true,
        _ => return Err(err("The method is principal components or maximum likelihood.")),
    };
    let p = match (&input.columns, &input.given) {
        (Some(columns), None) => columns.len(),
        (None, Some(given)) => given.len(),
        _ => return Err(err("Give the variables' values or their matrix, one of the two.")),
    };
    if !(3..=MOST_COLUMNS).contains(&p) {
        return Err(err(format!("Factor analysis takes 3 to {MOST_COLUMNS} variables.")));
    }
    let mut study = match (&input.columns, &input.given) {
        (Some(columns), _) => from_rows(columns, covariance)?,
        (_, Some(given)) => from_matrix(given, input.n)?,
        _ => return Err(err("Give the variables' values or their matrix, one of the two.")),
    };
    if !covariance {
        // The factors explain the correlations: standardized variables, in units of their own.
        study.matrix = study.correlations.clone();
        for (column, sd) in study.departures.iter_mut().zip(&study.sds) {
            for v in column.iter_mut() {
                *v = *v / *sd;
            }
        }
    }
    let real_sds: Vec<f64> = (0..p).map(|j| ldexp(study.sds[j].to_f64(), -study.shift[j])).collect();
    // One unit for every loading: 2^(−unit) of the scaled one.
    let unit = if covariance { study.shift[0] } else { 0 };

    // The matrix's own eigenvalues, for the scree plot and the number of factors.
    let (values, vectors) = jacobi(&study.matrix);
    let mut order: Vec<usize> = (0..p).collect();
    order.sort_by(|&x, &y| (values[y] - values[x]).hi.total_cmp(&0.0).then(x.cmp(&y)));
    let top = values[order[0]].to_f64();
    let kept: Vec<Dd> = order.iter().map(|&c| if values[c].to_f64() <= ZERO_SHARE * top { Dd::ZERO } else { values[c] }).collect();
    let whole = sum((0..p).map(|j| study.matrix[j][j]));
    let average = whole.to_f64() / p as f64;
    let above = kept.iter().filter(|v| v.to_f64() > average * (1.0 + TIE_SHARE)).count();
    let rank = kept.iter().filter(|v| **v != Dd::ZERO).count();

    let most_ml = (1..p).take_while(|&m| (p - m) * (p - m) >= p + m).last().unwrap_or(0);
    let m = match input.factors {
        Some(m) => m,
        None => above.max(1).min(if ml { most_ml.max(1) } else { p }),
    };
    if !(1..=p).contains(&m) {
        return Err(err("The number of factors is from 1 to the number of variables."));
    }
    if ml && m > most_ml {
        return Err(err(format!(
            "Maximum likelihood can fit at most {most_ml} factors to {p} variables: with more, the correlations do not fix the loadings."
        )));
    }

    let (mut loadings, specific, heywood, fit, ties) = if ml {
        let found = maximum_likelihood(&study.correlations, m)?;
        let mut loadings = found.loadings;
        let mut specific = found.psi;
        if covariance {
            for j in 0..p {
                for v in &mut loadings[j] {
                    *v = *v * study.sds[j];
                }
                specific[j] = specific[j] * study.matrix[j][j];
            }
        }
        (loadings, specific, found.zero, Some((found.f, found.minima)), Vec::new())
    } else {
        if m > rank {
            return Err(err(format!("Only {rank} eigenvalues are above 0, so there are at most {rank} factors to extract.")));
        }
        if m < p && (kept[m - 1] - kept[m]).to_f64() <= TIE_SHARE * top {
            return Err(err(format!(
                "Eigenvalues {m} and {} are the same, so {m} factors are not fixed by the data: ask for one fewer or one more.",
                m + 1
            )));
        }
        let loadings: Vec<Vec<Dd>> = (0..p).map(|j| (0..m).map(|k| vectors[j][order[k]] * kept[k].sqrt()).collect()).collect();
        let specific: Vec<Dd> = (0..p)
            .map(|j| {
                let left = study.matrix[j][j] - sum(loadings[j].iter().map(|v| v.square()));
                if left.hi <= 1e-28 * study.matrix[j][j].hi { Dd::ZERO } else { left }
            })
            .collect();
        // Runs of equal eigenvalues among the factors kept: their unrotated axes are not fixed.
        let mut tied = vec![false; m];
        for k in 1..m {
            if (kept[k - 1] - kept[k]).to_f64() <= TIE_SHARE * top {
                tied[k - 1] = true;
                tied[k] = true;
            }
        }
        (loadings, specific, Vec::new(), None, (0..m).filter(|&k| tied[k]).collect())
    };
    let flip = |rows: &mut Vec<Vec<Dd>>, k: usize| -> bool {
        let column: Vec<f64> = rows.iter().map(|row| row[k].to_f64()).collect();
        let turn = must_turn(&column);
        if turn {
            for row in rows.iter_mut() {
                row[k] = -row[k];
            }
        }
        turn
    };
    for k in 0..m {
        flip(&mut loadings, k);
    }
    let communality: Vec<Dd> = loadings.iter().map(|row| sum(row.iter().map(|v| v.square()))).collect();

    // The rotation.
    let gamma = match input.rotation.as_str() {
        "none" => None,
        "varimax" => Some(1.0),
        "quartimax" => Some(0.0),
        "equimax" => Some(m as f64 / 2.0),
        "orthomax" => match input.gamma {
            Some(gamma) if (0.0..=10.0).contains(&gamma) => Some(gamma),
            _ => return Err(err("The rotation's gamma is a number from 0 to 10.")),
        },
        _ => return Err(err("The rotation is none, varimax, quartimax, equimax or orthomax.")),
    };
    let mut rotated: Option<Rotated> = None;
    if let Some(gamma) = gamma.filter(|_| m > 1) {
        // Rows of communality 1 (Kaiser), or all over the largest standard deviation.
        let size = if covariance { Dd::new(study.sds.iter().fold(0.0f64, |m, v| m.max(v.hi))) } else { Dd::ONE };
        let rows: Vec<Vec<Dd>> = loadings
            .iter()
            .zip(&communality)
            .map(|(row, h)| {
                let by = if input.normalize { h.sqrt() } else { size };
                if by.hi > 0.0 { row.iter().map(|v| *v / by).collect() } else { row.clone() }
            })
            .collect();
        let found = orthomax(&rows, gamma);
        let mut turn = found.turn;
        let product = |turn: &[Vec<Dd>]| -> Vec<Vec<Dd>> {
            loadings.iter().map(|row| (0..m).map(|j| sum(row.iter().zip(turn).map(|(x, t)| *x * t[j]))).collect()).collect()
        };
        // The factors by the variance they explain; equal ones by the first variable they weigh most on.
        let before = product(&turn);
        let variance: Vec<f64> = explained(&before, m).iter().map(|v| v.to_f64()).collect();
        let lead = |k: usize| {
            let big = before.iter().fold(0.0f64, |m, row| m.max(row[k].hi.abs()));
            before.iter().position(|row| row[k].hi.abs() >= big * (1.0 - TIE_SHARE)).unwrap_or(0)
        };
        let total: f64 = variance.iter().sum();
        let mut by: Vec<usize> = (0..m).collect();
        by.sort_by(|&x, &y| {
            if (variance[x] - variance[y]).abs() <= TIE_SHARE * total { lead(x).cmp(&lead(y)) } else { variance[y].total_cmp(&variance[x]) }
        });
        turn = turn.iter().map(|row| by.iter().map(|&k| row[k]).collect()).collect();
        let mut after = product(&turn);
        for k in 0..m {
            if flip(&mut after, k) {
                for row in &mut turn {
                    row[k] = -row[k];
                }
            }
        }
        rotated = Some(Rotated { loadings: after, turn, unique: found.unique, fixed: found.fixed });
    }

    // The score coefficients, from the unrotated loadings and then turned with them.
    let mut coefficients: Vec<Vec<Dd>> = if ml {
        // M⁻¹L with M = D·R·D: D⁻¹R⁻¹(D⁻¹L).
        let factor = cholesky(&study.correlations, ZERO_SHARE).map_err(|_| err("The correlations are singular."))?;
        let columns: Vec<Vec<Dd>> = (0..m)
            .map(|k| {
                let standard: Vec<Dd> = (0..p).map(|j| if covariance { loadings[j][k] / study.sds[j] } else { loadings[j][k] }).collect();
                factor.solve(&standard)
            })
            .collect();
        (0..p).map(|j| (0..m).map(|k| if covariance { columns[k][j] / study.sds[j] } else { columns[k][j] }).collect()).collect()
    } else {
        (0..p).map(|j| (0..m).map(|k| loadings[j][k] / kept[k]).collect()).collect()
    };
    if let Some(Rotated { turn, .. }) = &rotated {
        coefficients = coefficients.iter().map(|row| (0..m).map(|j| sum(row.iter().zip(turn).map(|(x, t)| *x * t[j]))).collect()).collect();
    }

    // Unrotated axes that are not fixed are not given, nor what depends on them.
    let free: Vec<bool> = (0..m).map(|k| rotated.is_none() && ties.contains(&k)).collect();
    let shown = if input.scores { m } else { m.min(2) };
    let scores: Vec<Vec<Option<f64>>> = (0..study.rows.len())
        .map(|i| {
            (0..shown)
                .map(|k| if free[k] { None } else { finite(sum((0..p).map(|j| study.departures[j][i] * coefficients[j][k])).to_f64()) })
                .collect()
        })
        .collect();

    // What the factors leave: the largest off-diagonal residual, as a correlation, and their root
    // mean square.
    let mut largest: Option<(usize, usize, f64)> = None;
    let mut squares = Dd::ZERO;
    let mut residual = vec![vec![0.0; p]; p];
    for i in 0..p {
        for j in 0..p {
            let fitted = sum(loadings[i].iter().zip(&loadings[j]).map(|(x, y)| *x * *y));
            let left = if i == j { study.matrix[i][i] - fitted - specific[i] } else { study.matrix[i][j] - fitted };
            let size = (study.matrix[i][i] * study.matrix[j][j]).sqrt();
            let share = (left / size).to_f64();
            let share = if share.abs() < 1e-24 { 0.0 } else { share };
            residual[i][j] = ldexp(share * size.to_f64(), -2 * unit);
            if i < j {
                squares = squares + Dd::new(share).square();
                if largest.is_none_or(|(_, _, most)| share.abs() > most.abs() * (1.0 + 1e-9)) {
                    largest = Some((i, j, share));
                }
            }
        }
    }
    let pairs = (p * (p - 1) / 2) as f64;

    let test = fit.map(|(f, minima)| {
        let df = ((p - m) * (p - m) - p - m) / 2;
        let factor = study.n.map(|n| n as f64 - 1.0 - (2 * p + 4 * m + 5) as f64 / 6.0).filter(|v| *v > 0.0);
        let chi = factor.map(|v| v * f);
        json!({
            "f": f,
            "df": df,
            "factor": factor,
            "chi": chi,
            "p": chi.filter(|_| df > 0).and_then(|chi| finite(chi2_ge(chi, df as f64))),
            "minima": minima,
        })
    });
    let units = |v: Dd| ldexp(v.to_f64(), -unit);
    let square_units = |v: Dd| ldexp(v.to_f64(), -2 * unit);
    let table = |rows: &[Vec<Dd>], hide: bool| -> Vec<Vec<Option<f64>>> {
        rows.iter()
            .map(|row| row.iter().enumerate().map(|(k, v)| if hide && ties.contains(&k) { None } else { Some(units(*v)) }).collect())
            .collect()
    };
    let shares = |variance: &[Dd]| -> Vec<f64> { variance.iter().map(|v| (*v / whole).to_f64()).collect() };
    let variance = explained(&loadings, m);
    let final_variance = rotated.as_ref().map_or_else(|| variance.clone(), |turned| explained(&turned.loadings, m));
    let tiny = |v: Dd| if v.hi.abs() < 1e-25 { 0.0 } else { v.to_f64() };
    Ok(json!({
        "n": study.n,
        "leftOut": study.left_out,
        "rows": study.rows,
        "means": study.means,
        "sds": real_sds,
        "matrix": study.matrix.iter().map(|row| row.iter().map(|v| square_units(*v)).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "eigenvalues": kept.iter().map(|v| square_units(*v)).collect::<Vec<_>>(),
        "above": above,
        "factors": m,
        "total": square_units(whole),
        "loadings": table(&loadings, true),
        "variance": variance.iter().map(|v| square_units(*v)).collect::<Vec<_>>(),
        "share": shares(&variance),
        "ties": ties,
        "communality": communality.iter().map(|v| square_units(*v)).collect::<Vec<_>>(),
        "specific": specific.iter().map(|v| square_units(*v)).collect::<Vec<_>>(),
        "rotated": rotated.as_ref().map(|Rotated { loadings: after, turn, unique, fixed }| json!({
            "loadings": table(after, false),
            "variance": final_variance.iter().map(|v| square_units(*v)).collect::<Vec<_>>(),
            "share": shares(&final_variance),
            "turn": turn.iter().map(|row| row.iter().map(|v| tiny(*v)).collect::<Vec<_>>()).collect::<Vec<_>>(),
            "gamma": gamma,
            "unique": unique,
            "fixed": fixed,
        })),
        "coefficients": coefficients
            .iter()
            .map(|row| row.iter().enumerate().map(|(k, v)| if free[k] { None } else { finite(ldexp(v.to_f64(), unit)) }).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        "scores": scores,
        "residual": residual,
        "rms": (squares.to_f64() / pairs).sqrt(),
        "largest": largest.map(|(i, j, v)| json!({ "i": i, "j": j, "value": v })),
        "heywood": heywood,
        "test": test,
        "sphericity": sphericity(&study.correlations, study.n),
    }))
}
