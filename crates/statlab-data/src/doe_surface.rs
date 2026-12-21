//! Response surface designs (P7d): central composite designs, a 2-level factorial or a fraction
//! of resolution V or more (the cube) with 2k axial points at ±α and center points, as the
//! NIST/SEMATECH e-Handbook describes them (section 5.3.3.6.1, its tables 3.23 to 3.32), and the
//! Box-Behnken designs of 3 to 7 factors that Box and Behnken (1960) tabulate, each factor at three
//! levels, as the e-Handbook's table 3.24 gives the design for three. Each run is coded: the cube
//! at ±1, the axial points at ±α, the edges' points at ±1 and 0, the center at 0; an inscribed
//! design divides every coded value by α, so that the axial points fall on the factors' limits.

use statlab_core::random::create_random;

use crate::doe_design::{MOST_CENTER_POINTS, MOST_DESIGN_RUNS, MOST_REPLICATES, TwoLevel, shuffle};
use crate::operations::store_column;
use crate::worksheet::{Column, ColumnType, Value, Worksheet, used_column_count};

/// The factors a central composite design may have, and a Box-Behnken design.
pub const COMPOSITE_FACTORS: std::ops::RangeInclusive<usize> = 2..=10;
pub const BOX_BEHNKEN_FACTORS: std::ops::RangeInclusive<usize> = 3..=7;

/// The kind of a run, written in the design's point type column as the e-Handbook's and common
/// practice code it: 1 a cube point, −1 an axial point, 2 the midpoint of an edge (Box-Behnken), 0
/// a center point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointType {
    Cube,
    Axial,
    Edge,
    Center,
}

impl PointType {
    pub fn code(self) -> f64 {
        match self {
            PointType::Cube => 1.0,
            PointType::Axial => -1.0,
            PointType::Edge => 2.0,
            PointType::Center => 0.0,
        }
    }
}

/// One run of a response surface design: its place in the standard order (from 0), its block
/// (from 0), its kind and each factor's coded level.
#[derive(Clone, Debug, PartialEq)]
pub struct SurfaceRun {
    pub standard: usize,
    pub block: usize,
    pub point: PointType,
    pub coded: Vec<f64>,
}

/// Why a response surface design cannot be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceProblem {
    Factors,
    Cube,
    Blocks,
    Alpha,
    CenterPoints,
    Replicates,
    TooManyRuns,
}

/// The cubes a central composite design of k factors may have: the full factorial and each
/// fraction of resolution V or more, by their runs, fewest first.
pub fn composite_cubes(k: usize) -> Vec<usize> {
    if !COMPOSITE_FACTORS.contains(&k) {
        return Vec::new();
    }
    TwoLevel::run_choices(k)
        .into_iter()
        .filter(|&runs| TwoLevel::of(k, runs).is_some_and(|design| design.resolution().is_none_or(|resolution| resolution >= 5)))
        .filter(|&runs| runs + 2 * k <= MOST_DESIGN_RUNS)
        .collect()
}

/// The base effects that split the cube into 2^m blocks (m = 1 or 2) with no block effect aliased
/// with a main effect or a two-factor interaction, so that the blocks are orthogonal to the
/// quadratic model's linear and interaction terms; none when the cube cannot be split so.
pub fn cube_block_generators(cube: &TwoLevel, m: usize) -> Option<Vec<u32>> {
    let generators = cube.block_generators(m)?;
    let orthogonal = (1u32..1 << m).all(|subset| {
        let effect = (0..m).filter(|g| subset >> g & 1 == 1).fold(0, |acc, g| acc ^ generators[g]);
        effect != 0 && cube.lowest_alias(effect).is_some_and(|alias| alias.count_ones() >= 3)
    });
    orthogonal.then_some(generators)
}

/// The blocks a replicate of a central composite design may have: 1, or the cube in 1, 2 or 4
/// blocks and the axial points in one more.
pub fn composite_block_choices(cube: &TwoLevel) -> Vec<usize> {
    let mut choices = vec![1, 2];
    for m in 1..=2 {
        if cube_block_generators(cube, m).is_some() {
            choices.push((1 << m) + 1);
        }
    }
    choices
}

/// How α is chosen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Alpha {
    /// The cube's runs to the power ¼: every point at the same distance from the center is
    /// predicted as precisely (the e-Handbook's table 3.23).
    Rotatable,
    /// The blocks orthogonal to the model's terms: α² = F(2k + n_a0) / (2(F + n_c0)), with F the
    /// cube's runs, n_c0 its center points in all and n_a0 the axial block's (the e-Handbook's
    /// tables 3.29 to 3.31).
    Orthogonal,
    /// α = 1: the axial points on the cube's faces, three levels a factor.
    FaceCentered,
    Custom(f64),
}

/// A central composite design: its cube, the blocks of each replicate, the center points of each
/// cube block and of the axial block (when blocked; unblocked, `cube_centers` is every center
/// point), α, and whether it is inscribed.
#[derive(Clone, Debug, PartialEq)]
pub struct Composite {
    pub cube: TwoLevel,
    pub blocks: usize,
    pub cube_centers: usize,
    pub axial_centers: usize,
    pub alpha: Alpha,
    pub inscribed: bool,
}

impl Composite {
    pub fn k(&self) -> usize {
        self.cube.k
    }

    /// The cube's blocks in a replicate (1 when the design is not blocked).
    fn cube_blocks(&self) -> usize {
        if self.blocks <= 2 { 1 } else { self.blocks - 1 }
    }

    /// The value of α; `None` when it is not positive and finite, or when orthogonal blocks are
    /// asked of an unblocked design.
    pub fn alpha_value(&self) -> Option<f64> {
        let f = self.cube.runs() as f64;
        let k = self.k() as f64;
        let value = match self.alpha {
            Alpha::Rotatable => f.sqrt().sqrt(),
            Alpha::Orthogonal => {
                if self.blocks < 2 {
                    return None;
                }
                let cube_centers = (self.cube_blocks() * self.cube_centers) as f64;
                (f * (2.0 * k + self.axial_centers as f64) / (2.0 * (f + cube_centers))).sqrt()
            }
            Alpha::FaceCentered => 1.0,
            Alpha::Custom(alpha) => alpha,
        };
        (value.is_finite() && value > 0.0).then_some(value)
    }

    /// The runs of one replicate and of the whole design.
    pub fn runs_per_replicate(&self) -> usize {
        let centers = if self.blocks == 1 { self.cube_centers } else { self.cube_blocks() * self.cube_centers + self.axial_centers };
        self.cube.runs() + 2 * self.k() + centers
    }
}

/// The runs of a central composite design laid out as asked: in the standard order each cube
/// block's corner runs (in the factorial's standard order) and its center points, then the axial
/// points (factor by factor, −α before +α) and the axial block's center points; unblocked, the
/// cube, the axial points and then every center point.
pub fn composite_runs(design: &Composite, replicates: usize, randomize: bool, seed: u32) -> Result<Vec<SurfaceRun>, SurfaceProblem> {
    let k = design.k();
    if !COMPOSITE_FACTORS.contains(&k) {
        return Err(SurfaceProblem::Factors);
    }
    if design.cube.resolution().is_some_and(|resolution| resolution < 5) {
        return Err(SurfaceProblem::Cube);
    }
    if !composite_block_choices(&design.cube).contains(&design.blocks) {
        return Err(SurfaceProblem::Blocks);
    }
    let alpha = design.alpha_value().ok_or(SurfaceProblem::Alpha)?;
    if design.cube_centers > MOST_CENTER_POINTS
        || design.axial_centers > MOST_CENTER_POINTS
        || (design.blocks == 1 && design.axial_centers > 0)
    {
        return Err(SurfaceProblem::CenterPoints);
    }
    if !(1..=MOST_REPLICATES).contains(&replicates) {
        return Err(SurfaceProblem::Replicates);
    }
    if design.runs_per_replicate().checked_mul(replicates).is_none_or(|total| total > MOST_DESIGN_RUNS) {
        return Err(SurfaceProblem::TooManyRuns);
    }
    let scale = if design.inscribed { 1.0 / alpha } else { 1.0 };
    let cube_blocks = design.cube_blocks();
    let generators = if cube_blocks > 1 {
        cube_block_generators(&design.cube, cube_blocks.trailing_zeros() as usize).ok_or(SurfaceProblem::Blocks)?
    } else {
        Vec::new()
    };
    let block_of = |i: usize| generators.iter().enumerate().fold(0, |acc, (g, &word)| acc | usize::from(TwoLevel::sign(i, word) == 1) << g);
    let center = |block: usize| SurfaceRun { standard: 0, block, point: PointType::Center, coded: vec![0.0; k] };
    let mut runs = Vec::with_capacity(design.runs_per_replicate() * replicates);
    for replicate in 0..replicates {
        let first = if design.blocks == 1 { 0 } else { replicate * design.blocks };
        for within in 0..cube_blocks {
            let block = if design.blocks == 1 { 0 } else { first + within };
            for i in 0..design.cube.runs() {
                if block_of(i) == within {
                    let coded = design.cube.run(i).iter().map(|&level| f64::from(level) * scale).collect();
                    runs.push(SurfaceRun { standard: 0, block, point: PointType::Cube, coded });
                }
            }
            if design.blocks > 1 {
                runs.extend((0..design.cube_centers).map(|_| center(block)));
            }
        }
        let axial_block = if design.blocks == 1 { 0 } else { first + cube_blocks };
        for j in 0..k {
            for sign in [-1.0, 1.0] {
                let mut coded = vec![0.0; k];
                coded[j] = sign * alpha * scale;
                runs.push(SurfaceRun { standard: 0, block: axial_block, point: PointType::Axial, coded });
            }
        }
        let centers = if design.blocks == 1 { design.cube_centers } else { design.axial_centers };
        runs.extend((0..centers).map(|_| center(axial_block)));
    }
    Ok(finish(runs, randomize, seed))
}

/// The factors Box and Behnken (1960) set at ±1 together in each part of their designs, the
/// others at 0 (numbered from 0): every pair for three, four (in their three orthogonal blocks of
/// two pairs) and five factors, and their sets of three for six and seven.
fn box_behnken_sets(k: usize) -> Option<&'static [&'static [usize]]> {
    Some(match k {
        3 => &[&[0, 1], &[0, 2], &[1, 2]],
        4 => &[&[0, 1], &[2, 3], &[0, 3], &[1, 2], &[0, 2], &[1, 3]],
        5 => &[&[0, 1], &[0, 2], &[0, 3], &[0, 4], &[1, 2], &[1, 3], &[1, 4], &[2, 3], &[2, 4], &[3, 4]],
        6 => &[&[0, 1, 3], &[1, 2, 4], &[2, 3, 5], &[0, 3, 4], &[1, 4, 5], &[0, 2, 5]],
        7 => &[&[3, 4, 5], &[0, 5, 6], &[1, 4, 6], &[0, 1, 3], &[2, 3, 6], &[0, 2, 4], &[1, 2, 5]],
        _ => return None,
    })
}

/// The center points Box and Behnken give their designs: 3 for three and four factors, 6 for five
/// to seven (the e-Handbook's table 3.28).
pub fn box_behnken_centers(k: usize) -> usize {
    if k <= 4 { 3 } else { 6 }
}

/// The center points a central composite design starts with, as the e-Handbook's table 3.28
/// counts them for two to six factors (5, 6, 6, 7 or 10, and 10 or 15 for the fraction or the full
/// factorial), and 10 beyond; with blocks, 2 in each cube block and 2 in the axial block (3 and 3
/// for two factors, as its table 3.29).
pub fn composite_centers(k: usize, cube_runs: usize, blocks: usize) -> (usize, usize) {
    if blocks > 1 {
        return if k == 2 { (3, 3) } else { (2, 2) };
    }
    let full = cube_runs == 1 << k;
    let centers = match (k, full) {
        (2, _) => 5,
        (3, _) | (4, _) => 6,
        (5, false) => 7,
        (5, true) | (6, false) => 10,
        (6, true) => 15,
        _ => 10,
    };
    (centers, 0)
}

/// The runs of a Box-Behnken design: each set's factors at every combination of ±1 (the first
/// factor changing fastest) with the others at 0, set by set, then the center points; replicates
/// one after another, each its own block when `blocked`.
pub fn box_behnken_runs(
    k: usize,
    centers: usize,
    replicates: usize,
    blocked: bool,
    randomize: bool,
    seed: u32,
) -> Result<Vec<SurfaceRun>, SurfaceProblem> {
    let sets = box_behnken_sets(k).ok_or(SurfaceProblem::Factors)?;
    if centers > MOST_CENTER_POINTS {
        return Err(SurfaceProblem::CenterPoints);
    }
    if !(1..=MOST_REPLICATES).contains(&replicates) {
        return Err(SurfaceProblem::Replicates);
    }
    let per_replicate: usize = sets.iter().map(|set| 1 << set.len()).sum::<usize>() + centers;
    if per_replicate * replicates > MOST_DESIGN_RUNS {
        return Err(SurfaceProblem::TooManyRuns);
    }
    let mut runs = Vec::with_capacity(per_replicate * replicates);
    for replicate in 0..replicates {
        let block = if blocked { replicate } else { 0 };
        for set in sets {
            for i in 0..1usize << set.len() {
                let mut coded = vec![0.0; k];
                for (bit, &j) in set.iter().enumerate() {
                    coded[j] = if i >> bit & 1 == 1 { 1.0 } else { -1.0 };
                }
                runs.push(SurfaceRun { standard: 0, block, point: PointType::Edge, coded });
            }
        }
        runs.extend((0..centers).map(|_| SurfaceRun { standard: 0, block, point: PointType::Center, coded: vec![0.0; k] }));
    }
    Ok(finish(runs, randomize, seed))
}

/// Numbers the runs in the standard order and shuffles them within each block.
fn finish(mut runs: Vec<SurfaceRun>, randomize: bool, seed: u32) -> Vec<SurfaceRun> {
    for (i, run) in runs.iter_mut().enumerate() {
        run.standard = i;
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
    runs
}

/// The names of a response surface design's own columns.
pub struct SurfaceColumnNames<'a> {
    pub standard: &'a str,
    pub run: &'a str,
    pub point: &'a str,
    pub blocks: &'a str,
}

/// The worksheet with the design in new columns after its last used one: the standard order and
/// the run order (from 1), the point type, the block (from 1), and each factor in its own units,
/// the coded −1 and +1 at its low and high levels (the cube's, or an inscribed design's axial
/// points').
pub fn add_surface_worksheet(
    worksheet: &Worksheet,
    runs: &[SurfaceRun],
    factors: &[(String, f64, f64)],
    names: &SurfaceColumnNames,
) -> Worksheet {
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
    for (j, (name, low, high)) in factors.iter().enumerate() {
        let (middle, half) = (low + (high - low) / 2.0, (high - low) / 2.0);
        let value = |coded: f64| {
            // The low, high and middle levels exactly as given.
            if coded == -1.0 {
                *low
            } else if coded == 1.0 {
                *high
            } else if coded == 0.0 {
                middle
            } else {
                middle + coded * half
            }
        };
        columns.push(numeric(name, runs.iter().map(|run| value(run.coded.get(j).copied().unwrap_or(0.0))).collect()));
    }
    let at = used_column_count(worksheet);
    columns.into_iter().enumerate().fold(worksheet.clone(), |sheet, (j, column)| store_column(&sheet, at + j, column))
}
