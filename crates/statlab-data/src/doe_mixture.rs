//! Mixture designs (P7g): blends whose components add up to a fixed total, as Cornell describes
//! them (Experiments with Mixtures, 3rd ed.) and the NIST/SEMATECH e-Handbook's pages on mixture
//! designs: Scheffé's simplex lattice {q, m}, every blend whose shares are 0, 1/m, …, 1;
//! the simplex centroid, the equal blends of every subset of the components; and McLean and
//! Anderson's (1966) extreme vertices of the region the components' lower and upper limits leave,
//! with the centroids of its edges and faces up to the degree asked. A lattice or centroid design
//! with lower limits is laid out on the L-pseudo-components, x = L + (T − ΣL)·z, so it fills the
//! smaller simplex the limits leave. Any design may add the overall centroid and the axial check
//! blends, halfway between the centroid and each vertex.

use std::collections::HashSet;

use statlab_core::random::create_random;

use crate::doe_design::{MOST_DESIGN_RUNS, MOST_REPLICATES, shuffle};
use crate::operations::store_column;
use crate::worksheet::{Column, ColumnType, Value, Worksheet, used_column_count};

/// The components a mixture design may have.
pub const MIXTURE_COMPONENTS: std::ops::RangeInclusive<usize> = 2..=10;
/// The highest degree of a simplex lattice, and of an extreme vertices design.
pub const MOST_LATTICE_DEGREE: usize = 10;

/// How the blends are chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixtureKind {
    /// Scheffé's simplex lattice of this degree m: every share a multiple of 1/m.
    Lattice(usize),
    /// The simplex centroid: the equal blends of every subset of the components.
    Centroid,
    /// The extreme vertices of the region the limits leave, with the centroids of its faces of
    /// dimension 1 to degree − 1 (degree 1, the vertices alone; 2, the edges' midpoints too).
    ExtremeVertices(usize),
}

/// What a blend is, written in the design's point type column: 1 a vertex, k a blend that lies on
/// a face of dimension k − 1 (2 the middle of an edge, 3 of a two-dimensional face), 0 the overall
/// centroid, −1 an axial check blend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixturePoint {
    Vertex,
    Blend(usize),
    Center,
    Axial,
}

impl MixturePoint {
    pub fn code(self) -> f64 {
        match self {
            MixturePoint::Vertex => 1.0,
            MixturePoint::Blend(k) => k as f64,
            MixturePoint::Center => 0.0,
            MixturePoint::Axial => -1.0,
        }
    }
}

/// One run: its place in the standard order (from 0), its block (from 0), its kind and each
/// component's amount, in the units of the total.
#[derive(Clone, Debug, PartialEq)]
pub struct MixtureRun {
    pub standard: usize,
    pub block: usize,
    pub point: MixturePoint,
    pub amounts: Vec<f64>,
}

/// A mixture design: its kind, the total the components add up to, each component's lower limit
/// and, for extreme vertices, upper limit, and whether to add the overall centroid and the axial
/// check blends.
#[derive(Clone, Debug, PartialEq)]
pub struct Mixture {
    pub kind: MixtureKind,
    pub total: f64,
    pub lower: Vec<f64>,
    pub upper: Vec<f64>,
    pub center: bool,
    pub axial: bool,
}

/// Why a mixture design cannot be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixtureProblem {
    Components,
    Degree,
    Total,
    /// A lower limit below 0, an upper limit not above its lower one, or limits not finite.
    Limits,
    /// The lower limits add up to the total or more, or the upper ones to the total or less, so no
    /// region is left to design in.
    NoRegion,
    Replicates,
    TooManyRuns,
}

impl Mixture {
    pub fn q(&self) -> usize {
        self.lower.len()
    }

    fn check(&self) -> Result<(), MixtureProblem> {
        let q = self.q();
        if !MIXTURE_COMPONENTS.contains(&q) {
            return Err(MixtureProblem::Components);
        }
        match self.kind {
            MixtureKind::Lattice(m) | MixtureKind::ExtremeVertices(m) if !(1..=MOST_LATTICE_DEGREE).contains(&m) => {
                return Err(MixtureProblem::Degree);
            }
            _ => {}
        }
        if !(self.total.is_finite() && self.total > 0.0) {
            return Err(MixtureProblem::Total);
        }
        if self.lower.iter().any(|&low| !(low.is_finite() && low >= 0.0)) {
            return Err(MixtureProblem::Limits);
        }
        let low_sum: f64 = self.lower.iter().sum();
        if low_sum >= self.total * (1.0 - 1e-12) {
            return Err(MixtureProblem::NoRegion);
        }
        if let MixtureKind::ExtremeVertices(_) = self.kind {
            if self.upper.len() != q || self.upper.iter().zip(&self.lower).any(|(&high, &low)| !(high.is_finite() && high > low)) {
                return Err(MixtureProblem::Limits);
            }
            let high_sum: f64 = self.upper.iter().sum();
            if high_sum <= self.total * (1.0 + 1e-12) {
                return Err(MixtureProblem::NoRegion);
            }
        }
        Ok(())
    }

    /// The amounts of a blend given by its shares z of the pseudo-components (adding up to 1).
    fn pseudo(&self, z: &[f64]) -> Vec<f64> {
        let free = self.total - self.lower.iter().sum::<f64>();
        self.lower.iter().zip(z).map(|(&low, &share)| if share == 0.0 { low } else { low + free * share }).collect()
    }
}

/// The compositions of m into q parts as counts, largest first in each place.
fn compositions(q: usize, m: usize) -> Vec<Vec<usize>> {
    fn fill(q: usize, left: usize, prefix: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if prefix.len() + 1 == q {
            prefix.push(left);
            out.push(prefix.clone());
            prefix.pop();
            return;
        }
        for count in (0..=left).rev() {
            prefix.push(count);
            fill(q, left - count, prefix, out);
            prefix.pop();
        }
    }
    let mut out = Vec::new();
    fill(q, m, &mut Vec::new(), &mut out);
    out
}

/// The number of points of a simplex lattice {q, m}: C(q + m − 1, m), or `None` past the runs a
/// design may have.
pub fn lattice_points(q: usize, m: usize) -> Option<usize> {
    let mut count: u128 = 1;
    for i in 1..=m as u128 {
        count = count * (q as u128 - 1 + i) / i;
        if count > MOST_DESIGN_RUNS as u128 {
            return None;
        }
    }
    Some(count as usize)
}

/// The blends of one replicate in the standard order.
fn base_blends(design: &Mixture) -> Result<Vec<(MixturePoint, Vec<f64>)>, MixtureProblem> {
    let q = design.q();
    let mut blends: Vec<(MixturePoint, Vec<f64>)> = Vec::new();
    let simplex_kind = |nonzero: usize| match nonzero {
        1 => MixturePoint::Vertex,
        k if k == q => MixturePoint::Center,
        k => MixturePoint::Blend(k),
    };
    let vertices: Vec<Vec<f64>>;
    let centroid: Vec<f64>;
    match design.kind {
        MixtureKind::Lattice(m) => {
            lattice_points(q, m).ok_or(MixtureProblem::TooManyRuns)?;
            let mut points = compositions(q, m);
            points.sort_by_key(|counts| counts.iter().filter(|&&c| c > 0).count());
            for counts in points {
                let nonzero = counts.iter().filter(|&&c| c > 0).count();
                let z: Vec<f64> = counts.iter().map(|&c| c as f64 / m as f64).collect();
                let equal = counts.iter().all(|&c| c == counts[0]);
                let kind = if nonzero == q && !equal { MixturePoint::Blend(q) } else { simplex_kind(nonzero) };
                blends.push((kind, design.pseudo(&z)));
            }
            vertices = (0..q).map(|i| design.pseudo(&unit(q, i))).collect();
            centroid = design.pseudo(&vec![1.0 / q as f64; q]);
        }
        MixtureKind::Centroid => {
            if (1usize << q) - 1 > MOST_DESIGN_RUNS {
                return Err(MixtureProblem::TooManyRuns);
            }
            let mut subsets: Vec<u32> = (1u32..1 << q).collect();
            // By size, then with the first components first: (1, 1, 0) before (1, 0, 1).
            let bits = |subset: u32| (0..q).map(|i| subset >> i & 1).collect::<Vec<_>>();
            subsets.sort_by(|a, b| a.count_ones().cmp(&b.count_ones()).then_with(|| bits(*b).cmp(&bits(*a))));
            for subset in subsets {
                let size = subset.count_ones() as usize;
                let z: Vec<f64> = (0..q).map(|i| if subset >> i & 1 == 1 { 1.0 / size as f64 } else { 0.0 }).collect();
                blends.push((simplex_kind(size), design.pseudo(&z)));
            }
            vertices = (0..q).map(|i| design.pseudo(&unit(q, i))).collect();
            centroid = design.pseudo(&vec![1.0 / q as f64; q]);
        }
        MixtureKind::ExtremeVertices(degree) => {
            let found = extreme_vertices(&design.lower, &design.upper, design.total);
            let mut faces = Vec::new();
            if degree > 1 {
                faces = face_centroids(&found, q, degree - 1, design.total).ok_or(MixtureProblem::TooManyRuns)?;
            }
            vertices = found.iter().map(|(amounts, _)| amounts.clone()).collect();
            centroid = mean(&vertices);
            blends.extend(vertices.iter().map(|vertex| (MixturePoint::Vertex, vertex.clone())));
            blends.extend(faces.into_iter().map(|(dimension, amounts)| (MixturePoint::Blend(dimension + 1), amounts)));
        }
    }
    let has_center = blends.iter().any(|(point, _)| *point == MixturePoint::Center);
    if design.center && !has_center {
        blends.push((MixturePoint::Center, centroid.clone()));
    }
    if design.axial {
        for vertex in &vertices {
            blends.push((MixturePoint::Axial, vertex.iter().zip(&centroid).map(|(v, c)| (v + c) / 2.0).collect()));
        }
    }
    if blends.len() > MOST_DESIGN_RUNS {
        return Err(MixtureProblem::TooManyRuns);
    }
    Ok(blends)
}

fn unit(q: usize, i: usize) -> Vec<f64> {
    (0..q).map(|j| if j == i { 1.0 } else { 0.0 }).collect()
}

fn mean(points: &[Vec<f64>]) -> Vec<f64> {
    let q = points.first().map_or(0, Vec::len);
    (0..q).map(|j| statlab_core::sum::fsum(points.iter().map(|point| point[j])) / points.len() as f64).collect()
}

/// The extreme vertices of {L ≤ x ≤ U, Σx = T} by McLean and Anderson's method: each component in
/// turn left free and every other at its lower or upper limit, the free one taking what is left
/// when that lies within its own limits; repeats dropped. Each vertex comes with the limits it sits
/// on, a bit 2i for component i at its lower limit and 2i + 1 at its upper one.
pub fn extreme_vertices(lower: &[f64], upper: &[f64], total: f64) -> Vec<(Vec<f64>, u64)> {
    let q = lower.len();
    let tolerance = 1e-12 * total;
    let mut vertices: Vec<(Vec<f64>, u64)> = Vec::new();
    for free in 0..q {
        for mask in 0..1u32 << (q - 1) {
            let mut amounts = vec![0.0; q];
            let mut bit = 0;
            for (j, amount) in amounts.iter_mut().enumerate() {
                if j != free {
                    *amount = if mask >> bit & 1 == 1 { upper[j] } else { lower[j] };
                    bit += 1;
                }
            }
            let rest = statlab_core::sum::fsum(amounts.iter().copied());
            let value = total - rest;
            if value < lower[free] - tolerance || value > upper[free] + tolerance {
                continue;
            }
            amounts[free] = value.clamp(lower[free], upper[free]);
            if vertices.iter().any(|(other, _)| other.iter().zip(&amounts).all(|(a, b)| (a - b).abs() <= tolerance)) {
                continue;
            }
            let active = (0..q).fold(0u64, |acc, j| {
                let at_low = (amounts[j] - lower[j]).abs() <= tolerance;
                let at_high = (amounts[j] - upper[j]).abs() <= tolerance;
                acc | u64::from(at_low) << (2 * j) | u64::from(at_high) << (2 * j + 1)
            });
            vertices.push((amounts, active));
        }
    }
    vertices
}

/// The affine dimension of a set of points: the rank of their differences from the first.
fn affine_dimension(points: &[&Vec<f64>], scale: f64) -> usize {
    let Some(first) = points.first() else { return 0 };
    let mut rows: Vec<Vec<f64>> = points[1..].iter().map(|point| point.iter().zip(first.iter()).map(|(a, b)| a - b).collect()).collect();
    let columns = first.len();
    let tolerance = 1e-9 * scale;
    let mut rank = 0;
    for column in 0..columns {
        let Some(pivot) = (rank..rows.len()).max_by(|&a, &b| rows[a][column].abs().total_cmp(&rows[b][column].abs())) else { break };
        if rows[pivot][column].abs() <= tolerance {
            continue;
        }
        rows.swap(rank, pivot);
        let (done, rest) = rows.split_at_mut(rank + 1);
        let pivot_row = &done[rank];
        for row in rest {
            let factor = row[column] / pivot_row[column];
            for (value, above) in row[column..].iter_mut().zip(&pivot_row[column..]) {
                *value -= factor * above;
            }
        }
        rank += 1;
    }
    rank
}

/// The centroids (the means of their vertices) of the region's faces of dimension 1 to `most`,
/// lowest dimension first, each face once: a face is the set of vertices that share the limits
/// some vertices share, so the faces are the sets the vertices' active limits close to under
/// intersection. `None` when there are too many faces to list.
fn face_centroids(vertices: &[(Vec<f64>, u64)], q: usize, most: usize, total: f64) -> Option<Vec<(usize, Vec<f64>)>> {
    const MOST_FACES: usize = 20_000;
    // The sets in the order found, with a hash set beside them for membership: with nine or ten
    // components there are thousands, and a linear search made the closure cubic (seconds).
    let mut sets: Vec<u64> = Vec::new();
    let mut seen: HashSet<u64> = HashSet::new();
    for &(_, active) in vertices {
        if seen.insert(active) {
            sets.push(active);
        }
    }
    let mut start = 0;
    while start < sets.len() {
        let end = sets.len();
        for i in start..end {
            for j in 0..i {
                let common = sets[i] & sets[j];
                if common != 0 && seen.insert(common) {
                    sets.push(common);
                    if sets.len() > MOST_FACES {
                        return None;
                    }
                }
            }
        }
        start = end;
    }
    let mut faces: Vec<(usize, Vec<usize>)> = Vec::new();
    let mut listed: HashSet<Vec<usize>> = HashSet::new();
    for set in sets {
        let members: Vec<usize> = (0..vertices.len()).filter(|&v| vertices[v].1 & set == set).collect();
        if members.len() < 2 || !listed.insert(members.clone()) {
            continue;
        }
        let points: Vec<&Vec<f64>> = members.iter().map(|&v| &vertices[v].0).collect();
        let dimension = affine_dimension(&points, total);
        if (1..=most).contains(&dimension) && dimension < q - 1 {
            faces.push((dimension, members));
        }
    }
    // Lowest dimension first; within one, in the order of their first vertices.
    faces.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    Some(
        faces
            .into_iter()
            .map(|(dimension, members)| {
                let points: Vec<Vec<f64>> = members.iter().map(|&v| vertices[v].0.clone()).collect();
                (dimension, mean(&points))
            })
            .collect(),
    )
}

/// The runs of a mixture design: the blends of one replicate in the standard order (a lattice's
/// or centroid's by the number of components they hold; the extreme vertices, then the faces'
/// centroids by dimension), then the overall centroid and the axial check blends when asked;
/// replicates one after another, each its own block when `blocked`, shuffled within each block.
pub fn mixture_runs(
    design: &Mixture,
    replicates: usize,
    blocked: bool,
    randomize: bool,
    seed: u32,
) -> Result<Vec<MixtureRun>, MixtureProblem> {
    design.check()?;
    if !(1..=MOST_REPLICATES).contains(&replicates) {
        return Err(MixtureProblem::Replicates);
    }
    let blends = base_blends(design)?;
    if blends.len().checked_mul(replicates).is_none_or(|total| total > MOST_DESIGN_RUNS) {
        return Err(MixtureProblem::TooManyRuns);
    }
    let mut runs = Vec::with_capacity(blends.len() * replicates);
    for replicate in 0..replicates {
        let block = if blocked { replicate } else { 0 };
        for (point, amounts) in &blends {
            runs.push(MixtureRun { standard: runs.len(), block, point: *point, amounts: amounts.clone() });
        }
    }
    if randomize {
        let mut random = create_random(seed);
        let mut start = 0;
        while start < runs.len() {
            let block = runs[start].block;
            let end = runs[start..].iter().position(|run| run.block != block).map_or(runs.len(), |p| start + p);
            shuffle(&mut runs[start..end], &mut random);
            start = end;
        }
    }
    Ok(runs)
}

/// The names of a mixture design's own columns.
pub struct MixtureColumnNames<'a> {
    pub standard: &'a str,
    pub run: &'a str,
    pub point: &'a str,
    pub blocks: &'a str,
}

/// The worksheet with the design in new columns after its last used one: the standard order and
/// the run order (from 1), the point type, the block (from 1), and each component's amount.
pub fn add_mixture_worksheet(worksheet: &Worksheet, runs: &[MixtureRun], components: &[String], names: &MixtureColumnNames) -> Worksheet {
    let numeric = |name: &str, values: Vec<f64>| Column {
        name: name.to_owned(),
        kind: ColumnType::Numeric,
        values: values.into_iter().map(|value| Some(Value::Number(value))).collect(),
    };
    let mut columns = vec![
        numeric(names.standard, runs.iter().map(|run| (run.standard + 1) as f64).collect()),
        numeric(names.run, (1..=runs.len()).map(|i| i as f64).collect()),
        numeric(names.point, runs.iter().map(|run| run.point.code()).collect()),
        numeric(names.blocks, runs.iter().map(|run| (run.block + 1) as f64).collect()),
    ];
    for (j, name) in components.iter().enumerate() {
        columns.push(numeric(name, runs.iter().map(|run| run.amounts.get(j).copied().unwrap_or(0.0)).collect()));
    }
    let at = used_column_count(worksheet);
    columns.into_iter().enumerate().fold(worksheet.clone(), |sheet, (j, column)| store_column(&sheet, at + j, column))
}
