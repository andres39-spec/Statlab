//! Cluster observations and Cluster variables (P9): hierarchical agglomerative clustering, as
//! Johnson and Wichern describe it (Applied Multivariate Statistical Analysis, 6th ed., 2007,
//! section 12.3), with the conventions common quality software's methods pages give.
//!
//! - The distance between observations: Euclidean, squared Euclidean, Manhattan, Pearson
//!   √Σ(xᵢⱼ − xₖⱼ)²/vⱼ (vⱼ the column's sample variance) or squared Pearson, on the columns as they
//!   are or standardized to z = (x − x̄)/s (s on n − 1). Between variables, 1 − r or 1 − |r|.
//! - The linkage by the Lance and Williams recursion on the chosen distance itself (single,
//!   complete, average, centroid, median, McQuitty, Ward); Ward's, centroid and median linkage are
//!   the textbook methods on squared Euclidean distances, and on others the recursion is what is
//!   computed, as common quality software computes it.
//! - At each step the two closest clusters join; distances within 1e-12·d_max of the smallest are
//!   tied, and the tie goes to the pair with the lowest numbers (the lower of the pair first). The
//!   new cluster keeps the smaller number. Observations are numbered by their worksheet row,
//!   variables by their place in the list.
//! - The similarity level 100·(1 − d/d_max): d_max the largest distance between two observations,
//!   for variables 2 (1 − r) or 1 (1 − |r|); 100 when every distance is 0.
//! - The final partition by a number of clusters k (the first n − k steps) or a similarity level
//!   (the steps in order while their similarity is at least the level), its clusters numbered by
//!   their smallest member, with each cluster's size, within-cluster sum of squares, average and
//!   largest distance from its centroid, the centroids and the distances between them.
//!
//! Each column is shifted by its first value and the shifted values, for the distances, scaled by
//! one power of two (exact), so values a billion off or near 1e±150 keep their digits; the
//! recursion is homogeneous in the distances, so it runs on the scaled ones and its levels are
//! scaled back. Between variables, the cross-products are summed in double-double.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::double_double::Dd;
use statlab_core::pymath::ldexp;
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::principal_components::cross_products;

/// The most observations Cluster observations takes (its distances fill n(n − 1)/2 doubles).
pub const MOST_OBSERVATIONS: usize = 2000;
/// The most columns either command takes.
pub const MOST_COLUMNS: usize = 50;
/// The most rows Cluster variables takes.
pub const MOST_ROWS: usize = 100_000;
/// Distances within this share of d_max of the smallest count as tied.
pub const TIE: f64 = 1e-12;

pub const LINKAGES: [&str; 7] = ["single", "complete", "average", "centroid", "median", "mcquitty", "ward"];
pub const DISTANCES: [&str; 5] = ["euclidean", "squaredEuclidean", "manhattan", "pearson", "squaredPearson"];

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

fn one() -> f64 {
    1.0
}

fn by_clusters() -> String {
    "clusters".to_owned()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObservationsInput {
    pub columns: Vec<Vec<Option<f64>>>,
    #[serde(default)]
    pub standardize: bool,
    pub distance: String,
    pub linkage: String,
    /// "clusters" or "similarity".
    #[serde(default = "by_clusters")]
    pub partition: String,
    #[serde(default = "one")]
    pub clusters: f64,
    #[serde(default)]
    pub similarity: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VariablesInput {
    pub columns: Vec<Vec<Option<f64>>>,
    /// "correlation" (1 − r) or "absolute" (1 − |r|).
    pub distance: String,
    pub linkage: String,
    #[serde(default = "by_clusters")]
    pub partition: String,
    #[serde(default = "one")]
    pub clusters: f64,
    #[serde(default)]
    pub similarity: Option<f64>,
}

/// A join: the two clusters by number (the lower first), their distance and the new cluster's size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Join {
    pub a: usize,
    pub b: usize,
    pub distance: f64,
    pub size: usize,
}

/// The distance from the new cluster m = k ∪ l to cluster j, by Lance and Williams's recursion.
pub fn lance_williams(linkage: &str, dkj: f64, dlj: f64, dkl: f64, nk: f64, nl: f64, nj: f64) -> f64 {
    let nm = nk + nl;
    match linkage {
        "single" => dkj.min(dlj),
        "complete" => dkj.max(dlj),
        "average" => (nk * dkj + nl * dlj) / nm,
        "mcquitty" => (dkj + dlj) / 2.0,
        "centroid" => (nk * dkj + nl * dlj) / nm - nk * nl * dkl / (nm * nm),
        "median" => (dkj + dlj) / 2.0 - dkl / 4.0,
        _ => ((nj + nk) * dkj + (nj + nl) * dlj - nj * dkl) / (nj + nm),
    }
}

/// The place of the pair i < j in a condensed matrix of n items.
fn at(n: usize, i: usize, j: usize) -> usize {
    let (i, j) = if i < j { (i, j) } else { (j, i) };
    i * (2 * n - i - 1) / 2 + (j - i - 1)
}

/// Every join of n items from their distances (condensed, the pairs i < j row by row), numbered
/// 0 to n − 1.
///
/// Each active item i keeps a lower bound of its nearest distance to the items after it, with the
/// item that gave it; the bound is exact when that item is active and still at that distance. A
/// join only removes items and changes distances to the cluster kept, so a bound stays a bound,
/// and a row is searched again only when its bound is needed and no longer exact. Many equal rows
/// then cost about n a step, where searching again every row whose nearest item joined cost n².
pub fn amalgamate(n: usize, mut d: Vec<f64>, linkage: &str) -> Vec<Join> {
    let dmax = d.iter().copied().fold(0.0f64, f64::max);
    let tol = TIE * dmax;
    let mut active = vec![true; n];
    let mut size = vec![1usize; n];
    let mut bound = vec![f64::INFINITY; n];
    let mut neighbour = vec![usize::MAX; n];
    // The nearest active item after i, the first of those equally near.
    let forward = |d: &[f64], active: &[bool], i: usize| -> (f64, usize) {
        let mut best = (f64::INFINITY, usize::MAX);
        for j in i + 1..n {
            if active[j] {
                let v = d[at(n, i, j)];
                if v < best.0 {
                    best = (v, j);
                }
            }
        }
        best
    };
    let exact = |d: &[f64], active: &[bool], bound: &[f64], neighbour: &[usize], i: usize| -> bool {
        neighbour[i] == usize::MAX || (active[neighbour[i]] && d[at(n, i, neighbour[i])] == bound[i])
    };
    for i in 0..n {
        (bound[i], neighbour[i]) = forward(&d, &active, i);
    }
    let mut joins = Vec::with_capacity(n.saturating_sub(1));
    for _ in 1..n {
        // The smallest distance: the least bound, once it is exact.
        let smallest = loop {
            let mut least = (f64::INFINITY, usize::MAX);
            for i in 0..n {
                if active[i] && bound[i] < least.0 {
                    least = (bound[i], i);
                }
            }
            let (value, i) = least;
            if i == usize::MAX || exact(&d, &active, &bound, &neighbour, i) {
                break value;
            }
            (bound[i], neighbour[i]) = forward(&d, &active, i);
        };
        let cut = smallest + tol;
        // The lowest pair within the tie of the smallest distance: the first row whose nearest
        // item after it lies within the cut, and the first such item.
        let mut pair = None;
        for i in 0..n {
            if !active[i] || bound[i] > cut {
                continue;
            }
            if !exact(&d, &active, &bound, &neighbour, i) {
                (bound[i], neighbour[i]) = forward(&d, &active, i);
                if bound[i] > cut {
                    continue;
                }
            }
            if let Some(j) = (i + 1..n).find(|&j| active[j] && d[at(n, i, j)] <= cut) {
                pair = Some((i, j));
                break;
            }
        }
        let Some((a, b)) = pair else { break };
        let dab = d[at(n, a, b)];
        let (na, nb) = (size[a] as f64, size[b] as f64);
        for j in 0..n {
            if active[j] && j != a && j != b {
                let new = lance_williams(linkage, d[at(n, a, j)], d[at(n, b, j)], dab, na, nb, size[j] as f64);
                d[at(n, a, j)] = new;
            }
        }
        active[b] = false;
        size[a] += size[b];
        joins.push(Join { a, b, distance: dab, size: size[a] });
        (bound[a], neighbour[a]) = forward(&d, &active, a);
        // A row before a whose distance to it fell below its bound: that distance is its nearest.
        for i in 0..a {
            if active[i] && d[at(n, i, a)] < bound[i] {
                bound[i] = d[at(n, i, a)];
                neighbour[i] = a;
            }
        }
    }
    joins
}

/// The dendrogram's order of the leaves: from the last join down, the cluster with the smaller
/// number on the left.
pub fn leaf_order(n: usize, joins: &[Join]) -> Vec<usize> {
    // Each join's children: the subtree each cluster number held before it.
    #[derive(Clone)]
    enum Node {
        Leaf(usize),
        Join(usize, usize),
    }
    let mut nodes: Vec<Node> = (0..n).map(Node::Leaf).collect();
    let mut holder: Vec<usize> = (0..n).collect();
    for join in joins {
        nodes.push(Node::Join(holder[join.a], holder[join.b]));
        holder[join.a] = nodes.len() - 1;
    }
    let mut out = Vec::with_capacity(n);
    let mut stack = vec![nodes.len() - 1];
    while let Some(node) = stack.pop() {
        match nodes[node] {
            Node::Leaf(i) => out.push(i),
            Node::Join(left, right) => {
                stack.push(right);
                stack.push(left);
            }
        }
    }
    out
}

fn similarity(distance: f64, dmax: f64) -> f64 {
    if dmax == 0.0 { 100.0 } else { 100.0 * (1.0 - distance / dmax) }
}

/// How many joins the final partition carries out.
fn steps_done(n: usize, similarities: &[f64], partition: &str, clusters: f64, level: Option<f64>) -> Result<usize, EngineError> {
    match partition {
        "clusters" => {
            if clusters.fract() != 0.0 || clusters < 1.0 {
                return Err(err("The final partition's number of clusters is a whole number, 1 or more."));
            }
            if clusters > n as f64 {
                return Err(EngineError::new(format!(
                    "The final partition asks for {clusters} clusters, but only {n} items have every value."
                )));
            }
            Ok(n - clusters as usize)
        }
        "similarity" => {
            let Some(level) = level.filter(|v| v.is_finite()) else {
                return Err(err("Give the final partition's similarity level."));
            };
            Ok(similarities.iter().take_while(|s| **s >= level).count())
        }
        _ => Err(err("The final partition is by a number of clusters or a similarity level.")),
    }
}

/// The final clusters' members (positions), numbered by their smallest member.
fn final_clusters(n: usize, joins: &[Join], done: usize) -> Vec<Vec<usize>> {
    let mut group: Vec<Option<Vec<usize>>> = (0..n).map(|i| Some(vec![i])).collect();
    for join in &joins[..done] {
        let b = group[join.b].take().unwrap_or_default();
        if let Some(a) = group[join.a].as_mut() {
            a.extend(b);
        }
    }
    group
        .into_iter()
        .flatten()
        .map(|mut members| {
            members.sort_unstable();
            members
        })
        .collect()
}

/// The power of two that brings the largest of the values into [1, 2) (0 when all are 0).
fn exponent(values: impl Iterator<Item = f64>) -> i32 {
    let largest = values.fold(0.0f64, |m, v| m.max(v.abs()));
    if largest == 0.0 { 0 } else { largest.log2().floor() as i32 }
}

/// The joins as the result gives them: numbers from 1 (`ids`), the distance in the data's units.
fn steps_json(joins: &[Join], ids: &[usize], scale: impl Fn(f64) -> f64, dmax: f64) -> (Vec<Value>, Vec<f64>) {
    let n = ids.len();
    let mut similarities = Vec::with_capacity(joins.len());
    let steps = joins
        .iter()
        .enumerate()
        .map(|(step, join)| {
            let s = similarity(join.distance, dmax);
            similarities.push(s);
            json!({
                "joined": [ids[join.a], ids[join.b]],
                "distance": scale(join.distance),
                "similarity": s,
                "clusters": n - step - 1,
                "size": join.size,
            })
        })
        .collect();
    (steps, similarities)
}

fn check_choices(linkage: &str, columns: usize) -> Result<(), EngineError> {
    if !LINKAGES.contains(&linkage) {
        return Err(err("The linkage is single, complete, average, centroid, median, McQuitty or Ward."));
    }
    if !(2..=MOST_COLUMNS).contains(&columns) {
        return Err(EngineError::new(format!("Clustering takes 2 to {MOST_COLUMNS} columns.")));
    }
    Ok(())
}

/// The rows with a finite value in every column, and those left out.
fn complete_rows(columns: &[Vec<Option<f64>>]) -> Result<(Vec<usize>, Vec<usize>), EngineError> {
    let n = columns[0].len();
    if columns.iter().any(|c| c.len() != n) {
        return Err(err("The columns must have the same number of rows."));
    }
    if columns.iter().flatten().any(|v| v.is_some_and(|x| !x.is_finite())) {
        return Err(err("Clustering needs finite values."));
    }
    let (used, left): (Vec<usize>, Vec<usize>) = (0..n).partition(|&i| columns.iter().all(|c| c[i].is_some()));
    Ok((used, left))
}

/// A column's departures from its first value, its mean, and its departures from the mean scaled
/// by a power of two with that power (None when it has no spread).
struct Column {
    first: f64,
    shifted: Vec<f64>,
    mean_shift: f64,
    scaled: Vec<f64>,
    power: i32,
    spread: bool,
}

fn column(values: &[f64]) -> Column {
    let n = values.len() as f64;
    let first = values[0];
    let shifted: Vec<f64> = values.iter().map(|x| x - first).collect();
    let mean_shift = fsum(shifted.iter().copied()) / n;
    let deviations: Vec<f64> = shifted.iter().map(|u| u - mean_shift).collect();
    let power = exponent(deviations.iter().copied());
    let spread = deviations.iter().any(|d| *d != 0.0);
    let scaled = deviations.iter().map(|d| ldexp(*d, -power)).collect();
    Column { first, shifted, mean_shift, scaled, power, spread }
}

/// The distance between two points of the coordinates, in their own units.
fn distance(kind: &str, a: &[f64], b: &[f64]) -> f64 {
    if kind == "manhattan" {
        let mut sum = 0.0;
        for (x, y) in a.iter().zip(b) {
            sum += (x - y).abs();
        }
        return sum;
    }
    let mut sum = 0.0;
    for (x, y) in a.iter().zip(b) {
        let d = x - y;
        sum += d * d;
    }
    if kind == "squaredEuclidean" || kind == "squaredPearson" { sum } else { sum.sqrt() }
}

pub fn cluster_observations(input: &ObservationsInput) -> Result<Value, EngineError> {
    check_choices(&input.linkage, input.columns.len())?;
    if !DISTANCES.contains(&input.distance.as_str()) {
        return Err(err("The distance is Euclidean, squared Euclidean, Manhattan, Pearson or squared Pearson."));
    }
    let (used, left_out) = complete_rows(&input.columns)?;
    let n = used.len();
    if n < 2 {
        return Err(err("Cluster observations needs at least 2 rows with a value in every column."));
    }
    if n > MOST_OBSERVATIONS {
        return Err(EngineError::new(format!("Cluster observations takes at most {MOST_OBSERVATIONS} observations; these data have {n}.")));
    }
    let p = input.columns.len();
    let data: Vec<Vec<f64>> = input.columns.iter().map(|c| used.iter().map(|&i| c[i].unwrap_or(0.0)).collect()).collect();
    let cols: Vec<Column> = data.iter().map(|c| column(c)).collect();
    let pearson = input.distance == "pearson" || input.distance == "squaredPearson";
    let z_units = input.standardize || pearson;
    if z_units && let Some(j) = cols.iter().position(|c| !c.spread) {
        let column = j + 1;
        return Err(EngineError::new(if input.standardize {
            format!("Standardizing needs every column to vary; column {column} has one value in every row used.")
        } else {
            format!("Pearson distance needs every column to vary; column {column} has one value in every row used.")
        }));
    }
    // The standardized values, each column's deviations over its standard deviation.
    let z: Vec<Vec<f64>> = cols
        .iter()
        .map(|c| {
            let sd = (fsum(c.scaled.iter().map(|d| d * d)) / (n as f64 - 1.0)).sqrt();
            c.scaled.iter().map(|d| d / sd).collect()
        })
        .collect();
    // The raw values' departures, all columns scaled by one power of two.
    let raw_power = exponent(cols.iter().flat_map(|c| c.shifted.iter().copied()));
    let raw: Vec<Vec<f64>> = cols.iter().map(|c| c.shifted.iter().map(|u| ldexp(*u, -raw_power)).collect()).collect();
    // The units clustered (standardized or the data's), and those the distances are taken in.
    let clustered = if input.standardize { &z } else { &raw };
    let measured = if pearson { &z } else { clustered };
    let point = |coords: &Vec<Vec<f64>>, i: usize| -> Vec<f64> { (0..p).map(|j| coords[j][i]).collect() };
    let points: Vec<Vec<f64>> = (0..n).map(|i| point(measured, i)).collect();
    let mut d = Vec::with_capacity(n * (n - 1) / 2);
    for i in 0..n {
        for j in i + 1..n {
            d.push(distance(&input.distance, &points[i], &points[j]));
        }
    }
    // The distances' unit: 2^power for the data's own, its square for squared ones; 1 standardized.
    let unit_power = if pearson || input.standardize { 0 } else { raw_power };
    let squared = input.distance.starts_with("squared");
    let scale_d = |v: f64| if squared { ldexp(ldexp(v, unit_power), unit_power) } else { ldexp(v, unit_power) };
    let dmax = d.iter().copied().fold(0.0f64, f64::max);
    if !dmax.is_finite() || !scale_d(dmax).is_finite() {
        return Err(err("The values are too far apart to measure distances between them; record them in other units."));
    }
    let joins = amalgamate(n, d, &input.linkage);
    let ids: Vec<usize> = used.iter().map(|i| i + 1).collect();
    let (steps, similarities) = steps_json(&joins, &ids, scale_d, dmax);
    let done = steps_done(n, &similarities, &input.partition, input.clusters, input.similarity)?;
    let groups = final_clusters(n, &joins, done);

    // The final partition, in the units clustered; WSS in their squares.
    let wss_unit = |v: f64| if input.standardize { v } else { ldexp(ldexp(v, raw_power), raw_power) };
    let clustered_value = |j: usize, v: f64| {
        if input.standardize { v } else { cols[j].first + ldexp(v, raw_power) }
    };
    let mean_of = |coords: &Vec<Vec<f64>>, members: &[usize], j: usize| fsum(members.iter().map(|&i| coords[j][i])) / members.len() as f64;
    let mut stats = Vec::new();
    let mut centroids = Vec::new();
    let mut means = Vec::new();
    let mut measured_centroids = Vec::new();
    for members in &groups {
        let c: Vec<f64> = (0..p).map(|j| mean_of(clustered, members, j)).collect();
        let cm: Vec<f64> = (0..p).map(|j| mean_of(measured, members, j)).collect();
        let wss = fsum(members.iter().flat_map(|&i| (0..p).map(move |j| (i, j))).map(|(i, j)| {
            let dev = clustered[j][i] - c[j];
            dev * dev
        }));
        let dists: Vec<f64> = members.iter().map(|&i| scale_d(distance(&input.distance, &points[i], &cm))).collect();
        stats.push(json!({
            "size": members.len(),
            "wss": wss_unit(wss),
            "average": fsum(dists.iter().copied()) / dists.len() as f64,
            "maximum": dists.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        }));
        centroids.push((0..p).map(|j| clustered_value(j, c[j])).collect::<Vec<f64>>());
        means.push((0..p).map(|j| cols[j].first + ldexp(mean_of(&raw, members, j), raw_power)).collect::<Vec<f64>>());
        measured_centroids.push(cm);
    }
    let between: Vec<Vec<f64>> =
        measured_centroids.iter().map(|a| measured_centroids.iter().map(|b| scale_d(distance(&input.distance, a, b))).collect()).collect();
    let all: Vec<usize> = (0..n).collect();
    let grand: Vec<f64> = (0..p).map(|j| clustered_value(j, mean_of(clustered, &all, j))).collect();
    let grand_means: Vec<f64> = cols.iter().map(|c| c.first + c.mean_shift).collect();
    let sds: Vec<f64> = cols.iter().map(|c| ldexp((fsum(c.scaled.iter().map(|d| d * d)) / (n as f64 - 1.0)).sqrt(), c.power)).collect();
    let monotone = joins.windows(2).all(|w| w[1].distance >= w[0].distance);
    Ok(json!({
        "n": n,
        "leftOut": left_out,
        "dMax": scale_d(dmax),
        "steps": steps,
        "done": done,
        "clusters": groups.iter().map(|g| g.iter().map(|&i| ids[i]).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "stats": stats,
        "centroids": centroids,
        "grand": grand,
        "means": means,
        "grandMeans": grand_means,
        "between": between,
        "order": leaf_order(n, &joins).into_iter().map(|i| ids[i]).collect::<Vec<_>>(),
        "sds": sds,
        "monotone": monotone,
    }))
}

pub fn cluster_variables(input: &VariablesInput) -> Result<Value, EngineError> {
    check_choices(&input.linkage, input.columns.len())?;
    let absolute = match input.distance.as_str() {
        "correlation" => false,
        "absolute" => true,
        _ => return Err(err("The distance between variables is 1 − r (correlation) or 1 − |r| (absolute correlation).")),
    };
    let (used, left_out) = complete_rows(&input.columns)?;
    let n = used.len();
    if n < 2 {
        return Err(err("Cluster variables needs at least 2 rows with a value in every column."));
    }
    if n > MOST_ROWS {
        return Err(EngineError::new(format!("Cluster variables takes at most {MOST_ROWS} rows; these data have {n}.")));
    }
    let p = input.columns.len();
    let cols: Vec<Column> =
        input.columns.iter().map(|c| column(&used.iter().map(|&i| c[i].unwrap_or(0.0)).collect::<Vec<f64>>())).collect();
    if let Some(j) = cols.iter().position(|c| !c.spread) {
        return Err(EngineError::new(format!(
            "A correlation needs every column to vary; column {} has one value in every row used.",
            j + 1
        )));
    }
    // The cross-products in double-double, four columns side by side, and r from them.
    let scaled: Vec<Vec<Dd>> = cols.iter().map(|c| c.scaled.iter().map(|&v| Dd::new(v)).collect()).collect();
    let products = cross_products(&scaled, Dd::ONE);
    let mut r = vec![vec![1.0; p]; p];
    for i in 0..p {
        for j in i + 1..p {
            let v = (products[i][j] / (products[i][i] * products[j][j]).sqrt()).to_f64().clamp(-1.0, 1.0);
            r[i][j] = v;
            r[j][i] = v;
        }
    }
    let mut d = Vec::with_capacity(p * (p - 1) / 2);
    for (i, row) in r.iter().enumerate() {
        for v in &row[i + 1..] {
            d.push(1.0 - if absolute { v.abs() } else { *v });
        }
    }
    let dmax = if absolute { 1.0 } else { 2.0 };
    let joins = amalgamate(p, d, &input.linkage);
    let ids: Vec<usize> = (1..=p).collect();
    let (steps, similarities) = steps_json(&joins, &ids, |d| d, dmax);
    let done = steps_done(p, &similarities, &input.partition, input.clusters, input.similarity)?;
    let groups = final_clusters(p, &joins, done);
    let monotone = joins.windows(2).all(|w| w[1].distance >= w[0].distance);
    Ok(json!({
        "n": n,
        "leftOut": left_out,
        "dMax": dmax,
        "correlations": r,
        "steps": steps,
        "done": done,
        "clusters": groups.iter().map(|g| g.iter().map(|&i| i + 1).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "order": leaf_order(p, &joins).into_iter().map(|i| i + 1).collect::<Vec<_>>(),
        "monotone": monotone,
    }))
}
