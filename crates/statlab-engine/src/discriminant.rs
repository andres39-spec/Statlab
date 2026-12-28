//! Discriminant analysis (P11): the rule that puts a row in the group its measurements look most
//! like, linear (one covariance matrix for every group) or quadratic (each group its own), on up
//! to 50 predictors and 20 groups.
//!
//! - Each predictor is shifted by its first value and scaled by a power of two, exactly, and every
//!   mean, covariance and distance is worked in double-double, so predictors a billion off or near
//!   1e±150 keep their digits.
//! - A row's score for a group is ln p_g − ½D²_g, less ½ln|S_g| by the quadratic rule, with D² the
//!   squared Mahalanobis distance from the group's mean; the row goes to the group with the highest
//!   score (the first of those alike), and its posterior probabilities are the scores' exponentials
//!   over their sum, worked from the scores' differences so that none overflows.
//! - The linear functions are fₘ(x) = x̄ₘᵀS⁻¹x − ½x̄ₘᵀS⁻¹x̄ₘ + ln pₘ.
//! - Leave-one-out needs no refitting: taking a row out of its group moves S⁻¹ by a matrix of rank
//!   one (Sherman and Morrison), so with d = x − x̄, q = dᵀS⁻¹d, n the group's rows, ν S's degrees
//!   of freedom and c = n/((n − 1)ν), the row's distance from its own group becomes
//!   (n/(n − 1))²·(ν − 1)/ν·q/(1 − cq), and from another, a = x − x̄ₘ away,
//!   (ν − 1)/ν·[aᵀS⁻¹a + c(aᵀS⁻¹d)²/(1 − cq)] (Lachenbruch and Mickey, 1968). By the quadratic rule only
//!   the row's own group changes, its ln|S| by p·ln(ν/(ν − 1)) + ln(1 − cq). Priors stay as they
//!   were with every row.
//! - The discriminant axes are the eigenvectors of W⁻¹B, W the scatter within the groups and B
//!   that between them, from a symmetric matrix as large as the groups are many; each is scaled to
//!   a standard deviation of 1 within the groups and turned so that its largest standardized
//!   coefficient is positive. Equal eigenvalues have no axes of their own, and none are given.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::double_double::{Dd, sum};
use statlab_core::pymath::ldexp;
use statlab_core::symmetric::{Cholesky, cholesky};

use crate::EngineError;
use crate::principal_components::{MOST_COLUMNS, MOST_ROWS, TIE_SHARE, ZERO_SHARE, binary_exponent, jacobi, must_turn};

/// The most groups taken.
pub const MOST_GROUPS: usize = 20;
/// The most rows given with every distance and probability.
pub const MOST_LISTED: usize = 1000;
/// Within this of the highest score, in units of its size (at least 1), a score is as high.
const ALIKE: f64 = 1e-20;
/// Rows × groups × predictors², past which the quadratic rule would take more than half a minute.
const MOST_WORK: usize = 2_000_000_000;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiscriminantInput {
    /// The groups' names.
    pub levels: Vec<String>,
    /// Each row's group, by its place in `levels`; none for a row to classify.
    pub codes: Vec<Option<usize>>,
    /// Each predictor's values, null where missing.
    pub columns: Vec<Vec<Option<f64>>>,
    /// "linear" or "quadratic".
    pub method: String,
    /// "equal", "proportional" (to the groups' rows) or "given".
    pub prior: String,
    /// The given priors, one a group; they are scaled to add up to 1.
    #[serde(default)]
    pub given: Option<Vec<f64>>,
    /// Whether to classify each row by the rule of all the others too.
    #[serde(default)]
    pub cross: bool,
    /// Whether to list every row's distances and probabilities, not only the misclassified ones'.
    #[serde(default)]
    pub every: bool,
}

fn err(message: impl Into<String>) -> EngineError {
    EngineError::new(message)
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// Σ (a − b)².
fn squared_gap(a: &[Dd], b: &[Dd]) -> Dd {
    sum(a.iter().zip(b).map(|(x, y)| (*x - *y).square()))
}

/// The scatter Σ d·dᵀ of rows of departures.
fn scatter(rows: &[Vec<Dd>], p: usize) -> Vec<Vec<Dd>> {
    // Its lower triangle, then the whole.
    let mut lower: Vec<Vec<Dd>> = (0..p).map(|i| vec![Dd::ZERO; i + 1]).collect();
    for row in rows {
        for (line, x) in lower.iter_mut().zip(row) {
            for (cell, y) in line.iter_mut().zip(row) {
                *cell = *cell + *x * *y;
            }
        }
    }
    (0..p).map(|i| (0..p).map(|j| lower[i.max(j)][i.min(j)]).collect()).collect()
}

/// A group's place in the rule: its mean seen through its covariance matrix's factor.
struct Seat {
    /// L⁻¹x̄.
    centre: Vec<Dd>,
    /// ln p, less ½ln|S| by the quadratic rule.
    base: f64,
    ln_determinant: f64,
}

/// The group the scores choose and the posterior probabilities.
fn choose(scores: &[Dd]) -> (usize, Vec<f64>) {
    let best = scores.iter().copied().fold(scores[0], |a, b| if (b - a).to_f64() > 0.0 { b } else { a });
    let slack = ALIKE * best.to_f64().abs().max(1.0);
    let placed = scores.iter().position(|s| (best - *s).to_f64() <= slack).unwrap_or(0);
    let weights: Vec<f64> = scores.iter().map(|s| (*s - best).to_f64().exp()).collect();
    let total: f64 = weights.iter().sum();
    (placed, weights.iter().map(|w| w / total).collect())
}

pub fn discriminant(input: &DiscriminantInput) -> Result<Value, EngineError> {
    let (g, p, rows) = (input.levels.len(), input.columns.len(), input.codes.len());
    if !(2..=MOST_GROUPS).contains(&g) {
        return Err(err(format!("Choose a group column with 2 to {MOST_GROUPS} groups.")));
    }
    if !(1..=MOST_COLUMNS).contains(&p) {
        return Err(err(format!("Choose 1 to {MOST_COLUMNS} predictor columns.")));
    }
    if rows > MOST_ROWS {
        return Err(err(format!("Discriminant analysis takes at most {MOST_ROWS} rows.")));
    }
    if input.columns.iter().any(|column| column.len() != rows) || input.codes.iter().flatten().any(|&code| code >= g) {
        return Err(err("Every column must have as many rows as the group column."));
    }
    let quadratic = match input.method.as_str() {
        "linear" => false,
        "quadratic" => true,
        other => return Err(err(format!("Unknown method: {other}."))),
    };

    // The rows with a group and every predictor, and those with every predictor but no group.
    let whole = |i: usize| input.columns.iter().all(|column| column[i].is_some_and(f64::is_finite));
    let used: Vec<usize> = (0..rows).filter(|&i| input.codes[i].is_some() && whole(i)).collect();
    let open: Vec<usize> = (0..rows).filter(|&i| input.codes[i].is_none() && whole(i)).collect();
    let left_out = input.codes.iter().flatten().count() - used.len();
    let n = used.len();
    let own: Vec<usize> = used.iter().map(|&i| input.codes[i].unwrap_or(0)).collect();
    let mut counts = vec![0usize; g];
    for &k in &own {
        counts[k] += 1;
    }
    for (level, &count) in input.levels.iter().zip(&counts) {
        if count < 2 {
            return Err(err(format!("Each group needs at least two rows with every predictor: {level} has {count}.")));
        }
        if quadratic && count < p + 1 {
            return Err(err(format!("The quadratic method needs at least {} rows in each group: {level} has {count}.", p + 1)));
        }
        if quadratic && input.cross && count < p + 2 {
            return Err(err(format!(
                "The quadratic method needs at least {} rows in each group to leave one out: {level} has {count}.",
                p + 2
            )));
        }
    }
    let nu = n - g;
    if nu < p + usize::from(input.cross) {
        return Err(err(format!(
            "There are too few rows for {p} predictors: {} or more are needed, and there are {n}.",
            g + p + usize::from(input.cross)
        )));
    }
    if quadratic && (n + open.len()).saturating_mul(g).saturating_mul(p * p) > MOST_WORK {
        return Err(err("The quadratic method would take too long on this many rows, groups and predictors: choose the linear one."));
    }
    let priors: Vec<f64> = match input.prior.as_str() {
        "equal" => vec![1.0 / g as f64; g],
        "proportional" => counts.iter().map(|&c| c as f64 / n as f64).collect(),
        "given" => {
            let given = input.given.as_deref().unwrap_or_default();
            let total: f64 = given.iter().sum();
            if given.len() != g || given.iter().any(|v| !v.is_finite() || *v <= 0.0) || !total.is_finite() {
                return Err(err("Give a prior probability above 0 for each group."));
            }
            given.iter().map(|v| v / total).collect()
        }
        other => return Err(err(format!("Unknown prior probabilities: {other}."))),
    };

    // Each predictor in units of a power of two about its first value: x = (origin + y)·2^(−shift).
    let mut shifts = Vec::with_capacity(p);
    let mut origins = Vec::with_capacity(p);
    let mut scaled: Vec<Vec<Dd>> = Vec::with_capacity(p); // by predictor, for the rows used and then the open ones
    for (j, column) in input.columns.iter().enumerate() {
        let values: Vec<f64> = used.iter().chain(&open).map(|&i| column[i].unwrap_or(0.0)).collect();
        let first = -binary_exponent(values.iter().fold(0.0f64, |m, v| m.max(v.abs())));
        let near: Vec<f64> = values.iter().map(|&v| ldexp(v, first)).collect();
        let origin = near[0];
        let moved: Vec<Dd> = near.iter().map(|&v| Dd::new(v) - Dd::new(origin)).collect();
        let spread = moved[..n].iter().fold(0.0f64, |m, v| m.max(v.to_f64().abs()));
        if spread == 0.0 {
            return Err(adds_nothing(j));
        }
        let second = -binary_exponent(spread);
        shifts.push(first + second);
        origins.push(Dd::new(origin).scale(second));
        scaled.push(moved.iter().map(|v| v.scale(second)).collect());
    }
    let row = |i: usize| -> Vec<Dd> { scaled.iter().map(|column| column[i]).collect() };

    // The groups' means and scatters.
    let means: Vec<Vec<Dd>> = (0..g)
        .map(|k| {
            let size = Dd::new(counts[k] as f64);
            scaled.iter().map(|column| sum(own.iter().zip(column).filter(|(c, _)| **c == k).map(|(_, v)| *v)) / size).collect()
        })
        .collect();
    let overall: Vec<Dd> = scaled.iter().map(|column| sum(column[..n].iter().copied()) / Dd::new(n as f64)).collect();
    let scatters: Vec<Vec<Vec<Dd>>> = (0..g)
        .map(|k| {
            let rows: Vec<Vec<Dd>> =
                (0..n).filter(|&i| own[i] == k).map(|i| row(i).iter().zip(&means[k]).map(|(x, m)| *x - *m).collect()).collect();
            scatter(&rows, p)
        })
        .collect();
    let over = |matrix: &[Vec<Dd>], divisor: usize| -> Vec<Vec<Dd>> {
        matrix.iter().map(|row| row.iter().map(|v| *v / Dd::new(divisor as f64)).collect()).collect()
    };
    let within: Vec<Vec<Dd>> = (0..p).map(|i| (0..p).map(|j| sum(scatters.iter().map(|s| s[i][j]))).collect()).collect();
    let pooled = over(&within, nu);
    let covariances: Vec<Vec<Vec<Dd>>> = scatters.iter().zip(&counts).map(|(s, &c)| over(s, c - 1)).collect();
    // A matrix's factor; a predictor flat but for rounding, or that follows from the others, is named.
    let factor = |matrix: &[Vec<Dd>]| -> Result<Cholesky, usize> {
        let flat = (0..p).find(|&j| matrix[j][j].to_f64() < 1e-40).unwrap_or(p);
        let lead: Vec<Vec<Dd>> = matrix[..flat].iter().map(|row| row[..flat].to_vec()).collect();
        let root = cholesky(&lead, ZERO_SHARE)?;
        if flat < p { Err(flat) } else { Ok(root) }
    };
    let root = factor(&pooled).map_err(adds_nothing)?;
    let roots: Vec<Cholesky> = if quadratic {
        let mut roots = Vec::with_capacity(g);
        for (k, matrix) in covariances.iter().enumerate() {
            roots.push(factor(matrix).map_err(|j| {
                err(format!(
                    "In group {}, predictor {} adds nothing: it does not vary there, or it follows exactly from the ones before it. The linear method does not need it to.",
                    input.levels[k],
                    j + 1
                ))
            })?);
        }
        roots
    } else {
        Vec::new()
    };
    let through = |k: usize| if quadratic { &roots[k] } else { &root };
    let seats: Vec<Seat> = (0..g)
        .map(|k| {
            let ln_determinant = if quadratic { roots[k].ln_determinant() } else { 0.0 };
            Seat { centre: through(k).forward(&means[k]), base: priors[k].ln() - 0.5 * ln_determinant, ln_determinant }
        })
        .collect();

    // A row seen through each factor, its distances and its scores.
    let seen =
        |x: &[Dd]| -> Vec<Vec<Dd>> { if quadratic { roots.iter().map(|root| root.forward(x)).collect() } else { vec![root.forward(x)] } };
    let measure = |z: &[Vec<Dd>]| -> Vec<Dd> { (0..g).map(|k| squared_gap(&z[if quadratic { k } else { 0 }], &seats[k].centre)).collect() };
    let score =
        |distances: &[Dd]| -> Vec<Dd> { distances.iter().zip(&seats).map(|(d, seat)| Dd::new(seat.base) - *d * Dd::new(0.5)).collect() };

    // The discriminant axes, from the group means seen through the pooled matrix's factor.
    let middle = root.forward(&overall);
    let lines: Vec<Vec<Dd>> = (0..g)
        .map(|k| {
            let size = Dd::new(counts[k] as f64).sqrt();
            root.forward(&means[k]).iter().zip(&middle).map(|(a, b)| (*a - *b) * size).collect()
        })
        .collect();
    let gram: Vec<Vec<Dd>> = lines.iter().map(|a| lines.iter().map(|b| sum(a.iter().zip(b).map(|(x, y)| *x * *y))).collect()).collect();
    let (values, vectors) = jacobi(&gram);
    let mut order: Vec<usize> = (0..g).collect();
    order.sort_by(|&a, &b| values[b].to_f64().total_cmp(&values[a].to_f64()));
    order.truncate(p.min(g - 1));
    let largest = values[order[0]].to_f64() / nu as f64;
    let eigenvalues: Vec<Dd> = order
        .iter()
        .map(|&c| {
            let value = values[c] / Dd::new(nu as f64);
            if value.to_f64() < 1e-20f64.max(1e-24 * largest) { Dd::ZERO } else { value }
        })
        .collect();
    let total = sum(eigenvalues.iter().copied());
    let sds: Vec<Dd> = (0..p).map(|j| pooled[j][j].sqrt()).collect();
    let mut directions: Vec<Option<Vec<Dd>>> = Vec::new();
    let mut standardized: Vec<Value> = Vec::new();
    for (at, &c) in order.iter().enumerate() {
        let value = eigenvalues[at];
        let tied =
            (0..order.len()).any(|other| other != at && (eigenvalues[other] - value).to_f64().abs() <= TIE_SHARE * eigenvalues[0].to_f64());
        if value == Dd::ZERO || tied {
            directions.push(None);
            standardized.push(Value::Null);
            continue;
        }
        let size = (value * Dd::new(nu as f64)).sqrt();
        let mut unit: Vec<Dd> = (0..p).map(|i| sum((0..g).map(|k| lines[k][i] * vectors[k][c])) / size).collect();
        let coefficients: Vec<f64> = root.backward(&unit).iter().zip(&sds).map(|(a, sd)| (*a * *sd).to_f64()).collect();
        let sign = if must_turn(&coefficients) { -1.0 } else { 1.0 };
        if sign < 0.0 {
            unit = unit.iter().map(|v| -*v).collect();
        }
        directions.push(Some(unit));
        standardized.push(json!(coefficients.iter().map(|v| sign * v).collect::<Vec<_>>()));
    }

    // Every row: its group by the rule, by the rule of the others, and its place on the first axes.
    let mut placed = Vec::with_capacity(n);
    let mut chances = Vec::with_capacity(n);
    let mut odds = Vec::with_capacity(n);
    let mut crossed: Vec<Option<usize>> = Vec::with_capacity(n);
    let mut table = vec![vec![0usize; g]; g];
    let mut cross_table = vec![vec![0usize; g]; g];
    let mut listed = Vec::new();
    let mut listed_of = 0;
    let mut scores: Vec<Vec<f64>> = vec![Vec::with_capacity(n); order.len().min(2)];
    let places = |distances: &[Dd]| distances.iter().map(|d| finite(d.to_f64())).collect::<Vec<_>>();
    for (i, &k) in own.iter().enumerate() {
        let x = row(i);
        let z = seen(&x);
        let distances = measure(&z);
        let ranks = score(&distances);
        let (into, posteriors) = choose(&ranks);
        table[k][into] += 1;
        placed.push(into);
        chances.push(posteriors[into]);
        if g == 2 {
            odds.push((ranks[0] - ranks[1]).to_f64());
        }
        let pooled_z = if quadratic { root.forward(&x) } else { z[0].clone() };
        for (c, scores) in scores.iter_mut().enumerate() {
            if let Some(unit) = &directions[c] {
                scores.push(sum(unit.iter().zip(&pooled_z).zip(&middle).map(|((u, v), m)| *u * (*v - *m))).to_f64());
            }
        }
        let mut without: Option<(Vec<Dd>, usize, Vec<f64>)> = None;
        if input.cross {
            let left =
                leave_out(&LeftRow { k, counts: &counts, nu, p, quadratic, seats: &seats, z: &z, distances: &distances, priors: &priors });
            if let Some((left, ranks)) = left {
                let (into, posteriors) = choose(&ranks);
                cross_table[k][into] += 1;
                without = Some((left, into, posteriors));
            }
            crossed.push(without.as_ref().map(|(_, into, _)| *into));
        }
        let missed = into != k || (input.cross && without.as_ref().is_none_or(|(_, into, _)| *into != k));
        if input.every || missed {
            listed_of += 1;
            if listed.len() < MOST_LISTED {
                listed.push(json!({
                    "at": i,
                    "group": k,
                    "distances": places(&distances),
                    "posteriors": posteriors,
                    "crossDistances": without.as_ref().map(|(distances, _, _)| places(distances)),
                    "crossPosteriors": without.as_ref().map(|(_, _, posteriors)| posteriors.clone()),
                }));
            }
        }
    }
    let predicted: Vec<Value> = open
        .iter()
        .enumerate()
        .map(|(at, &i)| {
            let distances = measure(&seen(&row(n + at)));
            let (into, posteriors) = choose(&score(&distances));
            json!({ "row": i, "placed": into, "distances": places(&distances), "posteriors": posteriors })
        })
        .collect();

    // Back in the predictors' own units.
    let natural = |v: Dd, j: usize| ldexp(v.to_f64(), -shifts[j]);
    let mean_of = |m: &[Dd]| -> Vec<Option<f64>> { (0..p).map(|j| finite(natural(origins[j] + m[j], j))).collect() };
    let matrix_of = |matrix: &[Vec<Dd>]| -> Vec<Vec<Option<f64>>> {
        (0..p).map(|i| (0..p).map(|j| finite(ldexp(natural(matrix[i][j], i), -shifts[j]))).collect()).collect()
    };
    let ln_units = -2.0 * shifts.iter().map(|&s| f64::from(s)).sum::<f64>() * std::f64::consts::LN_2;
    let functions = (!quadratic).then(|| {
        let slopes: Vec<(Vec<Dd>, Vec<Dd>)> = means
            .iter()
            .map(|m| {
                let whole: Vec<Dd> = origins.iter().zip(m).map(|(o, m)| *o + *m).collect();
                (root.solve(&whole), whole)
            })
            .collect();
        let constants: Vec<Option<f64>> = slopes
            .iter()
            .zip(&priors)
            .map(|((a, m), prior)| finite((Dd::new(prior.ln()) - sum(a.iter().zip(m).map(|(x, y)| *x * *y)) * Dd::new(0.5)).to_f64()))
            .collect();
        let coefficients: Vec<Vec<Option<f64>>> =
            slopes.iter().map(|(a, _)| (0..p).map(|j| finite(ldexp(a[j].to_f64(), shifts[j]))).collect()).collect();
        json!({ "constants": constants, "coefficients": coefficients })
    });
    let between: Vec<Vec<Option<f64>>> = (0..g)
        .map(|i| {
            let distances = measure(&seen(&means[i]));
            distances
                .iter()
                .zip(&seats)
                .map(|(d, seat)| finite(d.to_f64() + if quadratic { seat.ln_determinant + ln_units } else { 0.0 }))
                .collect()
        })
        .collect();
    Ok(json!({
        "n": n,
        "leftOut": left_out,
        "rows": used,
        "groups": own,
        "counts": counts,
        "priors": priors,
        "means": means.iter().map(|m| mean_of(m)).collect::<Vec<_>>(),
        "overall": mean_of(&overall),
        "sds": covariances.iter().map(|c| (0..p).map(|j| finite(natural(c[j][j].sqrt(), j))).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "pooledSds": (0..p).map(|j| finite(natural(sds[j], j))).collect::<Vec<_>>(),
        "pooled": matrix_of(&pooled),
        "covariances": covariances.iter().map(|c| matrix_of(c)).collect::<Vec<_>>(),
        "lnDeterminants": quadratic.then(|| seats.iter().map(|seat| seat.ln_determinant + ln_units).collect::<Vec<_>>()),
        "distances": between,
        "functions": functions,
        "placed": placed,
        "chances": chances,
        "odds": (g == 2).then_some(odds),
        "table": table,
        "cross": input.cross.then(|| json!({ "skipped": crossed.iter().filter(|c| c.is_none()).count(), "placed": crossed, "table": cross_table })),
        "axes": {
            "eigenvalues": eigenvalues.iter().map(|v| v.to_f64()).collect::<Vec<_>>(),
            "shares": eigenvalues.iter().map(|v| if total == Dd::ZERO { 0.0 } else { (*v / total).to_f64() }).collect::<Vec<_>>(),
            "standardized": standardized,
            "scores": scores.iter().zip(&directions).map(|(s, d)| d.as_ref().map(|_| s)).collect::<Vec<_>>(),
        },
        "listed": listed,
        "listedOf": listed_of,
        "predicted": predicted,
    }))
}

fn adds_nothing(j: usize) -> EngineError {
    err(format!("Predictor {} adds nothing: it does not vary within the groups, or it follows exactly from the ones before it.", j + 1))
}

/// A row to take out of the rule.
struct LeftRow<'a> {
    k: usize,
    counts: &'a [usize],
    nu: usize,
    p: usize,
    quadratic: bool,
    seats: &'a [Seat],
    z: &'a [Vec<Dd>],
    distances: &'a [Dd],
    priors: &'a [f64],
}

/// The row's distances and scores by the rule of all the other rows; none when they leave no such
/// rule (the row alone made a predictor vary).
fn leave_out(row: &LeftRow) -> Option<(Vec<Dd>, Vec<Dd>)> {
    let k = row.k;
    let size = Dd::new(row.counts[k] as f64);
    let nu = if row.quadratic { row.counts[k] - 1 } else { row.nu };
    let (whole, fewer) = (Dd::new(nu as f64), Dd::new(nu as f64 - 1.0));
    let c = size / ((size - Dd::ONE) * whole);
    let q = row.distances[k];
    let left = Dd::ONE - c * q;
    if left.to_f64() <= ZERO_SHARE {
        return None;
    }
    let shrink = fewer / whole;
    let mut distances = row.distances.to_vec();
    distances[k] = (size / (size - Dd::ONE)).square() * shrink * q / left;
    let mut scores: Vec<Dd> = Vec::with_capacity(distances.len());
    if row.quadratic {
        let ln = row.p as f64 * (nu as f64 / (nu as f64 - 1.0)).ln() + left.to_f64().ln();
        for (m, d) in distances.iter().enumerate() {
            let base = Dd::new(row.seats[m].base) - if m == k { Dd::new(0.5 * ln) } else { Dd::ZERO };
            scores.push(base - *d * Dd::new(0.5));
        }
    } else {
        let (z, own) = (&row.z[0], &row.seats[k].centre);
        for (m, distance) in distances.iter_mut().enumerate() {
            if m != k {
                let cross = sum(z.iter().zip(&row.seats[m].centre).zip(own).map(|((x, a), d)| (*x - *a) * (*x - *d)));
                *distance = shrink * (row.distances[m] + c * cross.square() / left);
            }
            scores.push(Dd::new(row.priors[m].ln()) - *distance * Dd::new(0.5));
        }
    }
    Some((distances, scores))
}
