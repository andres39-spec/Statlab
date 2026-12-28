//! Optimal designs (P11): the runs that make a chosen model as precise as they can, picked by the
//! computer from a set of candidate settings, for the odd run budgets, forbidden corners and mixes
//! of factor types that the standard designs leave out.
//!
//! The D-optimal criterion looks for the largest |X′X| of the model matrix X. Up to
//! `MOST_LISTED` candidates it is searched by Fedorov's (1972) exchange, run by run as Cook and
//! Nachtsheim (1980) modify it: each run in turn is swapped for the candidate that raises |X′X|
//! most, (1 + d(new))(1 − d(old)) + d(new, old)² times, with d(x, y) = x′(X′X)⁻¹y. A finer grid is
//! searched by Meyer and Nachtsheim's (1995) coordinate exchange, one factor of one run at a time.
//! Each search starts from many designs, the first one built greedily and the others partly at
//! random from a seed, and the best is kept with how many starts reached it. Runs already done
//! can be kept, so that a design is augmented.
//!
//! The distance criterion needs no model: from the candidate farthest from the center (for a
//! mixture, the one nearest a pure component), it adds the candidate farthest from every run
//! chosen, never the same settings twice.
//!
//! Each numeric factor is coded −1 to +1 over its range; a categorical factor of L levels takes
//! L − 1 orthogonal contrasts whose squares sum to L, so that a balanced orthogonal design of
//! factors at two levels, or of categories, has a D-efficiency of 100%.

use statlab_core::double_double::Dd;
use statlab_core::random::{Random, create_random};

use crate::doe_design::{factor_letters, shuffle};
use crate::format::column_label;
use crate::formula::{FormulaError, code_points, evaluate_formula};
use crate::js::trim;
use crate::operations::store_column;
use crate::parse::parse_number;
use crate::regional::Decimal;
use crate::worksheet::{Column, ColumnType, Value, Worksheet, cell_at, row_count, used_column_count};

/// The factors a design may have.
pub const OPTIMAL_FACTORS: std::ops::RangeInclusive<usize> = 1..=10;
/// The most candidates searched by exchanging whole runs; a finer grid goes factor by factor.
pub const MOST_LISTED: usize = 3_000;
/// The most points of a grid (3 levels of 10 factors are 59,049), and rows of candidates.
pub const MOST_GRID: usize = 60_000;
pub const MOST_ROWS: usize = 10_000;
/// The most runs chosen, coefficients in the model and starts.
pub const MOST_OPTIMAL_RUNS: usize = 500;
pub const MOST_COEFFICIENTS: usize = 100;
pub const MOST_STARTS: usize = 1_000;
/// The work one search may take, in products: a couple of seconds in a browser. The search stops
/// there, once its first start is done, and says how many starts it made.
const BUDGET: u64 = 800_000_000;
/// The least gain worth an exchange, and the share by which two designs' ln |X′X| are the same.
const GAIN: f64 = 1e-9;
/// What is added to X′X's diagonal while a start is still too small to fix every coefficient.
const RIDGE: f64 = 1e-5;
/// The share of a column's size, once the columns before it are taken out, that counts as none.
const ALIASED: f64 = 1e-9;
const MOST_SWEEPS: usize = 100;

/// How a factor enters the model: a number on its coded scale, or one of L categories, whose coded
/// value is its index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coding {
    Numeric,
    Category(usize),
}

/// A term of the model: the factors it multiplies, in order, one repeated for its square.
pub type Term = Vec<usize>;

/// The models a design is asked for. A mixture's have no constant, so its quadratic model is
/// Scheffé's: the components and their products.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptimalModel {
    Linear,
    Interactions,
    Quadratic,
    /// A mixture's special cubic: the products of three components too.
    SpecialCubic,
}

/// The model's terms, without its constant: by order, squares before products.
pub fn model_terms(model: OptimalModel, factors: &[Coding], mixture: bool) -> Vec<Term> {
    let k = factors.len();
    let mut terms: Vec<Term> = (0..k).map(|j| vec![j]).collect();
    if model == OptimalModel::Quadratic && !mixture {
        terms.extend((0..k).filter(|&j| factors[j] == Coding::Numeric).map(|j| vec![j, j]));
    }
    if model != OptimalModel::Linear {
        terms.extend((0..k).flat_map(|i| (i + 1..k).map(move |j| vec![i, j])));
    }
    if model == OptimalModel::SpecialCubic {
        terms.extend((0..k).flat_map(|h| (h + 1..k).flat_map(move |i| (i + 1..k).map(move |j| vec![h, i, j]))));
    }
    terms
}

/// Whether a term can be in the model: one to three factors in order, and no category squared.
pub fn valid_term(term: &[usize], factors: &[Coding]) -> bool {
    (1..=3).contains(&term.len())
        && term.windows(2).all(|pair| pair[0] <= pair[1])
        && term.iter().all(|&j| j < factors.len())
        && term.windows(2).all(|pair| pair[0] != pair[1] || factors[pair[0]] == Coding::Numeric)
}

/// Where the runs may come from: the points listed, or every point of a grid of the factors'
/// coded levels, the first factor changing slowest, but those not allowed.
#[derive(Clone, Debug, PartialEq)]
pub enum Candidates {
    Listed(Vec<Vec<f64>>),
    Grid { levels: Vec<Vec<f64>>, allowed: Option<Vec<bool>> },
}

impl Candidates {
    pub fn len(&self) -> usize {
        match self {
            Candidates::Listed(points) => points.len(),
            Candidates::Grid { levels, .. } => levels.iter().map(Vec::len).product(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn allows(&self, index: usize) -> bool {
        match self {
            Candidates::Grid { allowed: Some(allowed), .. } => allowed.get(index).copied().unwrap_or(false),
            _ => true,
        }
    }

    /// A point's coded levels.
    pub fn point(&self, mut index: usize) -> Vec<f64> {
        match self {
            Candidates::Listed(points) => points[index].clone(),
            Candidates::Grid { levels, .. } => {
                let mut point = vec![0.0; levels.len()];
                for (x, levels) in point.iter_mut().zip(levels).rev() {
                    *x = levels[index % levels.len()];
                    index /= levels.len();
                }
                point
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Criterion {
    D,
    Distance,
}

/// What is asked for.
#[derive(Clone, Debug, PartialEq)]
pub struct OptimalDesign {
    pub factors: Vec<Coding>,
    /// Whether the factors are a mixture's proportions: the model then has no constant.
    pub mixture: bool,
    pub terms: Vec<Term>,
    /// Whether the runs added are a block apart from the runs kept, with a term of its own.
    pub block: bool,
    pub candidates: Candidates,
    /// The runs already done, as coded levels.
    pub kept: Vec<Vec<f64>>,
    /// The runs to choose, beside those kept.
    pub runs: usize,
    pub criterion: Criterion,
    pub starts: usize,
    pub seed: u32,
}

/// Why a design cannot be chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OptimalProblem {
    Factors,
    Terms,
    /// More coefficients than `MOST_COEFFICIENTS`.
    Coefficients,
    Runs,
    Starts,
    NoCandidates,
    TooManyCandidates,
    /// The runs to choose are fewer than this, the least that fix every coefficient.
    TooFewRuns(usize),
    /// The candidates cannot tell this coefficient's term from those before it: `None` for the
    /// constant or the block.
    Aliased(Option<Term>),
    /// The distance criterion has only this many different settings to choose.
    TooFewPoints(usize),
    /// No start fixed every coefficient.
    NoDesign,
}

/// How good a design is for its model, on the coded scale.
#[derive(Clone, Debug, PartialEq)]
pub struct Metrics {
    /// The runs in all, those kept among them, and the model's coefficients.
    pub runs: usize,
    pub coefficients: usize,
    /// |X′X| and its D-efficiency |X′X|^(1/p)/N.
    pub determinant: f64,
    pub d_efficiency: f64,
    /// The trace of (X′X)⁻¹ and its A-efficiency p/(N·trace).
    pub trace: f64,
    pub a_efficiency: f64,
    /// p/(N·d) with d the largest x′(X′X)⁻¹x of any candidate. No design from these candidates,
    /// of any size, can be more D-efficient than this one divided by it (Kiefer and Wolfowitz's
    /// equivalence theorem: |M⁻¹M*|^(1/p) ≤ tr(M⁻¹M*)/p ≤ d/p).
    pub g_efficiency: f64,
    /// The mean of x′(X′X)⁻¹x over the candidates: a mean's variance there, in units of σ².
    pub prediction: f64,
    /// The runs' leverages: their mean p/N and the largest.
    pub average_leverage: f64,
    pub largest_leverage: f64,
    /// X′X's largest eigenvalue over its smallest: 1 when the terms are orthogonal and alike.
    pub condition: f64,
    /// The different settings among the runs.
    pub distinct: usize,
}

/// The design chosen.
#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
    /// Each run's candidate, in the candidates' order.
    pub chosen: Vec<usize>,
    /// The starts made and, of them, how many reached this design's |X′X|.
    pub starts: usize,
    pub reached: usize,
    /// `None` when the runs do not fix every coefficient (the distance criterion's may not).
    pub metrics: Option<Metrics>,
}

impl OptimalDesign {
    /// The model's coefficients: the constant, the block and each term's columns.
    pub fn coefficients(&self) -> usize {
        usize::from(!self.mixture) + usize::from(self.block) + self.terms.iter().map(|term| self.columns(term)).sum::<usize>()
    }

    fn columns(&self, term: &[usize]) -> usize {
        term.iter()
            .map(|&j| match self.factors[j] {
                Coding::Numeric => 1,
                Coding::Category(levels) => levels - 1,
            })
            .product()
    }

    /// The term each coefficient belongs to: `None` for the constant and the block.
    fn owners(&self) -> Vec<Option<Term>> {
        let mut owners = vec![None; usize::from(!self.mixture) + usize::from(self.block)];
        for term in &self.terms {
            owners.extend(std::iter::repeat_n(Some(term.clone()), self.columns(term)));
        }
        owners
    }

    /// A run's row of the model matrix, from its coded levels.
    fn row(&self, point: &[f64], kept: bool, out: &mut Vec<f64>) {
        out.clear();
        if !self.mixture {
            out.push(1.0);
        }
        if self.block {
            out.push(if kept { -1.0 } else { 1.0 });
        }
        for term in &self.terms {
            let start = out.len();
            out.push(1.0);
            for &j in term {
                match self.factors[j] {
                    Coding::Numeric => out[start..].iter_mut().for_each(|x| *x *= point[j]),
                    Coding::Category(levels) => {
                        let made: Vec<f64> = out.drain(start..).collect();
                        for x in made {
                            out.extend((1..levels).map(|c| x * contrast(point[j] as usize, c, levels)));
                        }
                    }
                }
            }
        }
    }

    fn rows(&self, points: impl Iterator<Item = Vec<f64>>, kept: bool) -> Vec<f64> {
        let mut out = Vec::new();
        let mut row = Vec::new();
        for point in points {
            self.row(&point, kept, &mut row);
            out.extend_from_slice(&row);
        }
        out
    }

    fn check(&self) -> Result<(), OptimalProblem> {
        let k = self.factors.len();
        let factors = OPTIMAL_FACTORS.contains(&k)
            && self.factors.iter().all(|factor| !matches!(factor, Coding::Category(levels) if *levels < 2))
            && !(self.mixture && self.factors.iter().any(|factor| *factor != Coding::Numeric));
        if !factors {
            return Err(OptimalProblem::Factors);
        }
        let terms = !self.terms.is_empty()
            && self.terms.iter().enumerate().all(|(i, term)| valid_term(term, &self.factors) && !self.terms[..i].contains(term));
        if !terms {
            return Err(OptimalProblem::Terms);
        }
        if self.coefficients() > MOST_COEFFICIENTS {
            return Err(OptimalProblem::Coefficients);
        }
        if !(1..=MOST_OPTIMAL_RUNS).contains(&self.runs) || self.kept.len() > MOST_ROWS {
            return Err(OptimalProblem::Runs);
        }
        if !(1..=MOST_STARTS).contains(&self.starts) {
            return Err(OptimalProblem::Starts);
        }
        let n = self.candidates.len();
        let most = if matches!(self.candidates, Candidates::Listed(_)) { MOST_ROWS } else { MOST_GRID };
        if n > most {
            return Err(OptimalProblem::TooManyCandidates);
        }
        if (0..n).all(|i| !self.candidates.allows(i)) {
            return Err(OptimalProblem::NoCandidates);
        }
        let fits = |point: &Vec<f64>| {
            point.len() == k
                && point.iter().zip(&self.factors).all(|(x, factor)| match factor {
                    Coding::Numeric => x.is_finite() && x.abs() <= 1e6,
                    Coding::Category(levels) => x.fract() == 0.0 && *x >= 0.0 && *x < *levels as f64,
                })
        };
        let points = match &self.candidates {
            Candidates::Listed(points) => points.iter().all(fits),
            Candidates::Grid { levels, .. } => {
                levels.len() == k
                    && (0..levels.iter().map(Vec::len).max().unwrap_or(0))
                        .all(|i| fits(&levels.iter().map(|levels| levels[i.min(levels.len() - 1)]).collect()))
            }
        };
        if !points || !self.kept.iter().all(fits) { Err(OptimalProblem::Factors) } else { Ok(()) }
    }
}

/// Contrast c (from 1) of a category of `levels`, at level i (from 0): the first c levels against
/// level c, scaled so that its squares over the levels sum to their number. With two levels, −1
/// and +1.
fn contrast(i: usize, c: usize, levels: usize) -> f64 {
    let size = (levels as f64 / (c * (c + 1)) as f64).sqrt();
    match i.cmp(&c) {
        std::cmp::Ordering::Less => -size,
        std::cmp::Ordering::Equal => c as f64 * size,
        std::cmp::Ordering::Greater => 0.0,
    }
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    let mut total = 0.0;
    for i in 0..a.len().min(b.len()) {
        total += a[i] * b[i];
    }
    total
}

/// Σ x·x′ over rows of p values, added to a p × p matrix.
fn add_products(matrix: &mut [f64], rows: &[f64], p: usize) {
    for row in rows.chunks_exact(p) {
        for i in 0..p {
            let x = row[i];
            if x != 0.0 {
                for j in 0..p {
                    matrix[i * p + j] += x * row[j];
                }
            }
        }
    }
}

/// The inverse of a positive definite matrix and ln of its determinant; `Err(j)` when column j
/// follows from those before it.
fn invert(matrix: &[f64], p: usize) -> Result<(Vec<f64>, f64), usize> {
    let mut l = vec![0.0; p * p];
    let mut log = 0.0;
    for j in 0..p {
        let pivot = matrix[j * p + j] - dot(&l[j * p..j * p + j], &l[j * p..j * p + j]);
        if pivot.is_nan() || pivot <= ALIASED * matrix[j * p + j] {
            return Err(j);
        }
        log += pivot.ln();
        let root = pivot.sqrt();
        l[j * p + j] = root;
        for i in j + 1..p {
            l[i * p + j] = (matrix[i * p + j] - dot(&l[i * p..i * p + j], &l[j * p..j * p + j])) / root;
        }
    }
    // L⁻¹ by rows, and (LL′)⁻¹ = L⁻ᵀL⁻¹.
    let mut inverse_l = vec![0.0; p * p];
    for i in 0..p {
        inverse_l[i * p + i] = 1.0 / l[i * p + i];
        for j in 0..i {
            let mut total = 0.0;
            for h in j..i {
                total += l[i * p + h] * inverse_l[h * p + j];
            }
            inverse_l[i * p + j] = -total / l[i * p + i];
        }
    }
    let mut inverse = vec![0.0; p * p];
    for h in 0..p {
        for i in 0..=h {
            let x = inverse_l[h * p + i];
            for j in 0..=h {
                inverse[i * p + j] += x * inverse_l[h * p + j];
            }
        }
    }
    Ok((inverse, log))
}

fn times(matrix: &[f64], x: &[f64], out: &mut [f64]) {
    for (row, out) in matrix.chunks_exact(x.len()).zip(out) {
        *out = dot(row, x);
    }
}

/// Adds share·u·u′.
fn add_outer(matrix: &mut [f64], u: &[f64], share: f64) {
    let p = u.len();
    for i in 0..p {
        let x = share * u[i];
        for j in 0..p {
            matrix[i * p + j] += x * u[j];
        }
    }
}

/// A search under way: the information of the runs kept and the work done so far.
struct Search<'a> {
    design: &'a OptimalDesign,
    p: usize,
    kept: Vec<f64>,
    work: u64,
}

impl Search<'_> {
    fn over(&self) -> bool {
        self.work > BUDGET
    }

    /// The information of the runs kept with a ridge, to start from.
    fn start(&self, ridge: f64) -> Vec<f64> {
        let mut matrix = self.kept.clone();
        for j in 0..self.p {
            matrix[j * self.p + j] += ridge;
        }
        matrix
    }

    /// A design from listed candidates, whose rows of the model matrix are `x`: a start with
    /// `random` runs drawn and the rest chosen greedily, improved by exchanging runs. `None` when it
    /// does not fix every coefficient.
    fn exchange(&mut self, x: &[f64], pool: &[usize], drawn: usize, random: &mut impl Random) -> Option<(Vec<usize>, f64)> {
        let (p, n) = (self.p, self.design.runs);
        let rows = x.len() / p;
        let row = |i: usize| &x[i * p..(i + 1) * p];
        let mut chosen: Vec<usize> = (0..drawn).map(|_| pool[pick(random, pool.len())]).collect();
        let mut matrix = self.start(RIDGE);
        chosen.iter().for_each(|&i| add_products(&mut matrix, row(i), p));
        let (mut inverse, _) = invert(&matrix, p).ok()?;
        let mut d = vec![0.0; rows];
        let mut u = vec![0.0; p];
        self.variances(x, &inverse, &mut d);
        while chosen.len() < n {
            let best = largest(&d)?;
            times(&inverse, row(best), &mut u);
            let share = 1.0 / (1.0 + d[best]);
            add_outer(&mut inverse, &u, -share);
            for (d, x) in d.iter_mut().zip(x.chunks_exact(p)) {
                *d -= share * dot(x, &u).powi(2);
            }
            self.work += (rows * p) as u64;
            chosen.push(best);
        }
        let mut cross = vec![0.0; rows];
        // Once without the ridge when the start fixes every coefficient, or as soon as it does.
        let mut ridge = RIDGE;
        for _ in 0..MOST_SWEEPS {
            let information = |ridge: f64, chosen: &[usize]| {
                let mut matrix = self.start(ridge);
                chosen.iter().for_each(|&i| add_products(&mut matrix, row(i), p));
                invert(&matrix, p)
            };
            let made = information(0.0, &chosen);
            ridge = if made.is_ok() { 0.0 } else { ridge };
            (inverse, _) = made.or_else(|_| information(ridge, &chosen)).ok()?;
            self.work += (p * p * p + n * p * p) as u64;
            self.variances(x, &inverse, &mut d);
            let mut moved = false;
            for run in chosen.iter_mut() {
                let old = *run;
                times(&inverse, row(old), &mut u);
                let own = d[old];
                let (mut best, mut ratio) = (old, 1.0 + GAIN);
                for (j, x) in x.chunks_exact(p).enumerate() {
                    cross[j] = dot(x, &u);
                    let gain = (1.0 + d[j]) * (1.0 - own) + cross[j] * cross[j];
                    if gain > ratio {
                        (best, ratio) = (j, gain);
                    }
                }
                self.work += (rows * p) as u64;
                if best == old {
                    continue;
                }
                moved = true;
                *run = best;
                for (new, sign) in [(best, 1.0), (old, -1.0)] {
                    times(&inverse, row(new), &mut u);
                    let share = sign / (1.0 + sign * dot(row(new), &u));
                    add_outer(&mut inverse, &u, -share);
                    for (d, x) in d.iter_mut().zip(x.chunks_exact(p)) {
                        *d -= share * dot(x, &u).powi(2);
                    }
                    self.work += (rows * p) as u64;
                }
            }
            if !moved && ridge == 0.0 || self.over() {
                break;
            }
            if !moved {
                return None;
            }
        }
        chosen.sort_unstable();
        let mut matrix = self.start(0.0);
        chosen.iter().for_each(|&i| add_products(&mut matrix, row(i), p));
        let (_, log) = invert(&matrix, p).ok()?;
        Some((chosen, log))
    }

    /// x′(X′X)⁻¹x of each row.
    fn variances(&mut self, x: &[f64], inverse: &[f64], d: &mut [f64]) {
        let mut u = vec![0.0; self.p];
        for (d, x) in d.iter_mut().zip(x.chunks_exact(self.p)) {
            times(inverse, x, &mut u);
            *d = dot(x, &u);
        }
        self.work += (d.len() * self.p * self.p) as u64;
    }

    /// A design on a grid by coordinate exchange: from runs drawn at random, each factor of each run
    /// in turn is set to the allowed level that raises |X′X| most.
    fn coordinates(&mut self, sizes: &[usize], pool: &[usize], random: &mut impl Random) -> Option<(Vec<usize>, f64)> {
        let (p, n) = (self.p, self.design.runs);
        let candidates = &self.design.candidates;
        // How far a step of each factor's level moves the index.
        let mut stride = vec![1; sizes.len()];
        for j in (0..sizes.len().saturating_sub(1)).rev() {
            stride[j] = stride[j + 1] * sizes[j + 1];
        }
        let mut chosen: Vec<usize> = (0..n).map(|_| pool[pick(random, pool.len())]).collect();
        let mut row = Vec::with_capacity(p);
        let mut u = vec![0.0; p];
        let mut ridge = RIDGE;
        let mut log = None;
        for _ in 0..MOST_SWEEPS {
            let rows = self.design.rows(chosen.iter().map(|&i| candidates.point(i)), false);
            let information = |ridge: f64| {
                let mut matrix = self.start(ridge);
                add_products(&mut matrix, &rows, p);
                invert(&matrix, p)
            };
            let made = information(0.0);
            ridge = if made.is_ok() { 0.0 } else { ridge };
            log = made.as_ref().ok().map(|(_, log)| *log);
            let (mut inverse, _) = made.or_else(|_| information(ridge)).ok()?;
            self.work += (p * p * p + n * p * p) as u64;
            let mut moved = false;
            for run in chosen.iter_mut() {
                for j in 0..sizes.len() {
                    let old = *run;
                    let level = old / stride[j] % sizes[j];
                    self.design.row(&candidates.point(old), false, &mut row);
                    let x = row.clone();
                    times(&inverse, &x, &mut u);
                    let mut w = vec![0.0; p];
                    let own = dot(&x, &u);
                    let (mut best, mut ratio) = (old, 1.0 + GAIN);
                    for other in (0..sizes[j]).filter(|&other| other != level) {
                        let index = old - level * stride[j] + other * stride[j];
                        if !candidates.allows(index) {
                            continue;
                        }
                        self.design.row(&candidates.point(index), false, &mut row);
                        times(&inverse, &row, &mut w);
                        let gain = (1.0 + dot(&row, &w)) * (1.0 - own) + dot(&row, &u).powi(2);
                        if gain > ratio {
                            (best, ratio) = (index, gain);
                        }
                    }
                    self.work += (sizes[j] * p * p) as u64;
                    if best == old {
                        continue;
                    }
                    moved = true;
                    *run = best;
                    self.design.row(&candidates.point(best), false, &mut row);
                    for (row, sign) in [(&row, 1.0), (&x, -1.0)] {
                        times(&inverse, row, &mut u);
                        let share = sign / (1.0 + sign * dot(row, &u));
                        add_outer(&mut inverse, &u, -share);
                    }
                }
            }
            if !moved {
                break;
            }
            if self.over() {
                let rows = self.design.rows(chosen.iter().map(|&i| candidates.point(i)), false);
                let mut matrix = self.start(0.0);
                add_products(&mut matrix, &rows, p);
                log = invert(&matrix, p).ok().map(|(_, log)| log);
                break;
            }
        }
        chosen.sort_unstable();
        log.map(|log| (chosen, log))
    }
}

fn pick(random: &mut impl Random, n: usize) -> usize {
    ((random.next() * n as f64).floor() as usize).min(n - 1)
}

/// The first of the largest values.
fn largest(values: &[f64]) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (i, &x) in values.iter().enumerate() {
        // A gain within rounding is a tie, which the first keeps on every machine.
        if best.is_none_or(|(_, most)| x > most + GAIN * most.abs()) && !x.is_nan() {
            best = Some((i, x));
        }
    }
    best.map(|(i, _)| i)
}

/// The design with the largest |X′X| the search finds, or the most spread out one.
pub fn select_optimal(design: &OptimalDesign) -> Result<Selection, OptimalProblem> {
    design.check()?;
    let p = design.coefficients();
    let pool: Vec<usize> = (0..design.candidates.len()).filter(|&i| design.candidates.allows(i)).collect();
    if design.criterion == Criterion::Distance {
        let chosen = spread_out(design, &pool)?;
        let metrics = design_metrics(design, &chosen);
        return Ok(Selection { chosen, starts: 1, reached: 1, metrics });
    }
    // What the runs kept already fix, and whether the candidates can fix the rest.
    let kept_rows = design.rows(design.kept.iter().cloned(), true);
    let mut kept = vec![0.0; p * p];
    add_products(&mut kept, &kept_rows, p);
    let mut all = kept.clone();
    let mut row = Vec::with_capacity(p);
    for &i in &pool {
        design.row(&design.candidates.point(i), false, &mut row);
        add_products(&mut all, &row, p);
    }
    if let Err(j) = invert(&all, p) {
        return Err(OptimalProblem::Aliased(design.owners()[j].clone()));
    }
    let needed = p - rank(&kept, p);
    if design.runs < needed {
        return Err(OptimalProblem::TooFewRuns(needed));
    }
    let mut search = Search { design, p, kept, work: 0 };
    let mut random = create_random(design.seed);
    let mut best: Option<(Vec<usize>, f64)> = None;
    let (mut starts, mut reached) = (0, 0);
    let grid = match &design.candidates {
        Candidates::Grid { levels, .. } if pool.len() > MOST_LISTED => Some(levels.iter().map(Vec::len).collect::<Vec<_>>()),
        _ => None,
    };
    let x = if grid.is_none() { design.rows(pool.iter().map(|&i| design.candidates.point(i)), false) } else { Vec::new() };
    let listed: Vec<usize> = (0..pool.len()).collect();
    while starts < design.starts && !(starts > 0 && search.over()) {
        let made = match &grid {
            Some(sizes) => search.coordinates(sizes, &pool, &mut random),
            None => {
                let drawn = if starts == 0 { 0 } else { pick(&mut random, design.runs + 1) };
                search.exchange(&x, &listed, drawn, &mut random).map(|(chosen, log)| (chosen.into_iter().map(|i| pool[i]).collect(), log))
            }
        };
        starts += 1;
        let Some((chosen, log)) = made else { continue };
        let same = GAIN * p as f64;
        match &best {
            Some((_, most)) if (log - most).abs() <= same => reached += 1,
            Some((_, most)) if log < *most => {}
            _ => {
                best = Some((chosen, log));
                reached = 1;
            }
        }
    }
    let (chosen, _) = best.ok_or(OptimalProblem::NoDesign)?;
    let metrics = design_metrics(design, &chosen).ok_or(OptimalProblem::NoDesign)?;
    Ok(Selection { chosen, starts, reached, metrics: Some(metrics) })
}

/// The rank of a matrix of sums of products.
fn rank(matrix: &[f64], p: usize) -> usize {
    let mut a = matrix.to_vec();
    let size: Vec<f64> = (0..p).map(|j| a[j * p + j]).collect();
    let mut rank = 0;
    for j in 0..p {
        let pivot = a[j * p + j];
        if pivot.is_nan() || pivot <= ALIASED * size[j] || size[j] == 0.0 {
            continue;
        }
        rank += 1;
        for i in j + 1..p {
            let share = a[i * p + j] / pivot;
            for h in j..p {
                a[i * p + h] -= share * a[j * p + h];
            }
        }
    }
    rank
}

/// The squared distance between two points on the coded scale.
fn distance(factors: &[Coding], a: &[f64], b: &[f64]) -> f64 {
    factors
        .iter()
        .zip(a.iter().zip(b))
        .map(|(factor, (a, b))| match factor {
            Coding::Numeric => (a - b) * (a - b),
            Coding::Category(_) if a == b => 0.0,
            Coding::Category(levels) => 2.0 * *levels as f64,
        })
        .sum()
}

/// The candidates chosen one at a time, each as far as can be from those before it.
fn spread_out(design: &OptimalDesign, pool: &[usize]) -> Result<Vec<usize>, OptimalProblem> {
    let points: Vec<Vec<f64>> = pool.iter().map(|&i| design.candidates.point(i)).collect();
    let from = |point: &[f64]| points.iter().map(|other| distance(&design.factors, point, other)).collect::<Vec<f64>>();
    let mut chosen: Vec<usize> = Vec::with_capacity(design.runs);
    let mut nearest = vec![f64::INFINITY; points.len()];
    for run in &design.kept {
        nearest.iter_mut().zip(from(run)).for_each(|(nearest, d)| *nearest = nearest.min(d));
    }
    while chosen.len() < design.runs {
        let next = if chosen.is_empty() && design.kept.is_empty() {
            let sizes: Vec<f64> = points
                .iter()
                .map(|point| {
                    if design.mixture {
                        point.iter().copied().fold(0.0, f64::max)
                    } else {
                        let size = |(x, factor): (&f64, &Coding)| match factor {
                            Coding::Numeric => x * x,
                            Coding::Category(levels) => (levels - 1) as f64,
                        };
                        point.iter().zip(&design.factors).map(size).sum()
                    }
                })
                .collect();
            largest(&sizes)
        } else {
            largest(&nearest).filter(|&i| nearest[i] > 0.0)
        };
        let Some(next) = next else { return Err(OptimalProblem::TooFewPoints(chosen.len())) };
        nearest.iter_mut().zip(from(&points[next])).for_each(|(nearest, d)| *nearest = nearest.min(d));
        nearest[next] = 0.0;
        chosen.push(next);
    }
    let mut chosen: Vec<usize> = chosen.into_iter().map(|i| pool[i]).collect();
    chosen.sort_unstable();
    Ok(chosen)
}

/// How good the runs chosen, with those kept, are for the model: `None` when they do not fix every
/// coefficient.
pub fn design_metrics(design: &OptimalDesign, chosen: &[usize]) -> Option<Metrics> {
    let p = design.coefficients();
    let mut rows = design.rows(design.kept.iter().cloned(), true);
    rows.extend(design.rows(chosen.iter().map(|&i| design.candidates.point(i)), false));
    let n = rows.len() / p;
    // X′X and its Cholesky factor in double-double, for a determinant with every digit.
    let mut matrix = vec![Dd::ZERO; p * p];
    for row in rows.chunks_exact(p) {
        for i in 0..p {
            for j in 0..=i {
                matrix[i * p + j] = matrix[i * p + j] + Dd::product(row[i], row[j]);
            }
        }
    }
    let plain: Vec<f64> = (0..p * p).map(|at| matrix[(at / p).max(at % p) * p + (at / p).min(at % p)].to_f64()).collect();
    let mut l = vec![Dd::ZERO; p * p];
    let mut determinant = Dd::ONE;
    let mut root = 1.0;
    for j in 0..p {
        let mut pivot = matrix[j * p + j];
        for h in 0..j {
            pivot = pivot - l[j * p + h].square();
        }
        if pivot.to_f64().is_nan() || pivot.to_f64() <= ALIASED * plain[j * p + j] {
            return None;
        }
        determinant = determinant * pivot;
        root *= pivot.to_f64().powf(1.0 / p as f64);
        l[j * p + j] = pivot.sqrt();
        for i in j + 1..p {
            let mut total = matrix[i * p + j];
            for h in 0..j {
                total = total - l[i * p + h] * l[j * p + h];
            }
            l[i * p + j] = total / l[j * p + j];
        }
    }
    let mut inverse_l = vec![Dd::ZERO; p * p];
    for i in 0..p {
        inverse_l[i * p + i] = Dd::ONE / l[i * p + i];
        for j in 0..i {
            let mut total = Dd::ZERO;
            for h in j..i {
                total = total + l[i * p + h] * inverse_l[h * p + j];
            }
            inverse_l[i * p + j] = -(total / l[i * p + i]);
        }
    }
    let trace = inverse_l.iter().fold(Dd::ZERO, |total, x| total + x.square()).to_f64();
    let half: Vec<f64> = inverse_l.iter().map(|x| x.to_f64()).collect();
    let variance = |row: &[f64]| (0..p).map(|i| dot(&half[i * p..i * p + i + 1], &row[..=i]).powi(2)).sum::<f64>();
    let largest_leverage = rows.chunks_exact(p).map(variance).fold(0.0, f64::max).min(1.0);
    let (mut most, mut total, mut count) = (0.0f64, 0.0, 0usize);
    let mut row = Vec::with_capacity(p);
    for i in (0..design.candidates.len()).filter(|&i| design.candidates.allows(i)) {
        design.row(&design.candidates.point(i), false, &mut row);
        let d = variance(&row);
        most = most.max(d);
        total += d;
        count += 1;
    }
    let mut settings: Vec<Vec<f64>> = design.kept.clone();
    settings.extend(chosen.iter().map(|&i| design.candidates.point(i)));
    settings.sort_by(|a, b| a.iter().zip(b).map(|(a, b)| a.total_cmp(b)).find(|order| order.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
    settings.dedup();
    let (coefficients, size) = (p as f64, n as f64);
    Some(Metrics {
        runs: n,
        coefficients: p,
        determinant: determinant.to_f64(),
        d_efficiency: root / size,
        trace,
        a_efficiency: coefficients / (size * trace),
        g_efficiency: coefficients / (size * most),
        prediction: total / count as f64,
        average_leverage: coefficients / size,
        largest_leverage,
        condition: condition(plain, p),
        distinct: settings.len(),
    })
}

/// A symmetric matrix's largest eigenvalue over its smallest, by Jacobi's rotations.
fn condition(mut a: Vec<f64>, p: usize) -> f64 {
    for _ in 0..60 {
        let off: f64 = (0..p).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| a[i * p + j].powi(2)).sum();
        let size: f64 = (0..p).map(|i| a[i * p + i].powi(2)).sum();
        if off <= 1e-32 * size {
            break;
        }
        for i in 0..p {
            for j in i + 1..p {
                let x = a[i * p + j];
                if x == 0.0 {
                    continue;
                }
                let theta = (a[j * p + j] - a[i * p + i]) / (2.0 * x);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let t = if theta == 0.0 { 1.0 } else { t };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for h in 0..p {
                    let (u, v) = (a[h * p + i], a[h * p + j]);
                    a[h * p + i] = c * u - s * v;
                    a[h * p + j] = s * u + c * v;
                }
                for h in 0..p {
                    let (u, v) = (a[i * p + h], a[j * p + h]);
                    a[i * p + h] = c * u - s * v;
                    a[j * p + h] = s * u + c * v;
                }
            }
        }
    }
    let values = || (0..p).map(|i| a[i * p + i]);
    values().fold(0.0, f64::max) / values().fold(f64::INFINITY, f64::min)
}

/// A factor as the worksheet shows it: a number's range, −1 to +1 on the coded scale, with the
/// levels a grid takes; or the categories.
#[derive(Clone, Debug, PartialEq)]
pub enum OptimalLevels {
    Numeric { low: f64, high: f64, levels: Vec<f64> },
    Category(Vec<Value>),
}

impl OptimalLevels {
    /// A numeric factor over the range of its levels, which must hold two different ones.
    pub fn numeric(levels: Vec<f64>) -> Option<OptimalLevels> {
        let low = levels.iter().copied().fold(f64::INFINITY, f64::min);
        let high = levels.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        (low < high && (high - low).is_finite()).then_some(OptimalLevels::Numeric { low, high, levels })
    }

    pub fn coding(&self) -> Coding {
        match self {
            OptimalLevels::Numeric { .. } => Coding::Numeric,
            OptimalLevels::Category(levels) => Coding::Category(levels.len()),
        }
    }

    fn len(&self) -> usize {
        match self {
            OptimalLevels::Numeric { levels, .. } => levels.len(),
            OptimalLevels::Category(levels) => levels.len(),
        }
    }

    fn coded(&self, x: f64) -> f64 {
        match self {
            OptimalLevels::Numeric { low, .. } if x == *low => -1.0,
            OptimalLevels::Numeric { high, .. } if x == *high => 1.0,
            OptimalLevels::Numeric { low, high, .. } => ((x - low) - (high - x)) / (high - low),
            OptimalLevels::Category(_) => x,
        }
    }

    /// The levels of the factor's grid, coded.
    pub fn grid(&self) -> Vec<f64> {
        match self {
            OptimalLevels::Numeric { levels, .. } => levels.iter().map(|&x| self.coded(x)).collect(),
            OptimalLevels::Category(levels) => (0..levels.len()).map(|i| i as f64).collect(),
        }
    }

    /// The cell of the grid's level i.
    fn cell(&self, i: usize) -> Option<Value> {
        match self {
            OptimalLevels::Numeric { levels, .. } => levels.get(i).map(|&x| Value::Number(x)),
            OptimalLevels::Category(levels) => levels.get(i).cloned(),
        }
    }

    /// A cell's coded value: `None` when it is missing or no category of the factor.
    pub fn code(&self, cell: Option<&Value>) -> Option<f64> {
        match (self, cell) {
            (OptimalLevels::Numeric { .. }, Some(Value::Number(x))) => Some(self.coded(*x)),
            (OptimalLevels::Category(levels), Some(cell)) => levels.iter().position(|level| level == cell).map(|i| i as f64),
            _ => None,
        }
    }
}

/// The most levels a factor's grid may list.
pub const MOST_LEVELS: usize = 200;

/// A factor's levels as typed, with semicolons between them: numbers, each a number or a run of
/// them as `160:200/5` (from, to, step); or else categories, all different. `categories` takes
/// numbers as categories too. `None` unless there are at least two.
pub fn read_levels(text: &str, decimal: Decimal, categories: bool) -> Option<OptimalLevels> {
    let parts: Vec<&str> = text.split(';').map(trim).filter(|part| !part.is_empty()).collect();
    let mut numbers = Vec::new();
    let read = |part: &str| parse_number(trim(part), decimal).filter(|x| x.is_finite());
    let all_numbers = parts.iter().all(|part| {
        if let Some(x) = read(part) {
            numbers.push(x);
            return true;
        }
        let run = part.split_once(':').and_then(|(from, rest)| rest.split_once('/').map(|(to, step)| (from, to, step)));
        let Some((Some(from), Some(to), Some(step))) = run.map(|(from, to, step)| (read(from), read(to), read(step))) else {
            return false;
        };
        let steps = ((to - from) / step + 1e-9).floor();
        if !(step > 0.0 && steps >= 0.0 && steps < MOST_LEVELS as f64) {
            return false;
        }
        // Each level to 12 digits, so that a step of 0.1 reads 0.3 rather than 0.30000000000000004.
        let level = |i: usize| {
            let x = from + step * i as f64;
            crate::js::to_precision(x, 12).parse().unwrap_or(x)
        };
        numbers.extend((0..=steps as usize).map(level));
        true
    });
    if all_numbers {
        let mut seen: Vec<f64> = Vec::new();
        numbers.into_iter().for_each(|x| {
            if !seen.contains(&x) {
                seen.push(x);
            }
        });
        if !(2..=MOST_LEVELS).contains(&seen.len()) {
            return None;
        }
        return if categories {
            Some(OptimalLevels::Category(seen.into_iter().map(Value::Number).collect()))
        } else {
            OptimalLevels::numeric(seen)
        };
    }
    let different = parts.iter().enumerate().all(|(i, part)| !parts[..i].contains(part));
    (different && (2..=MOST_LEVELS).contains(&parts.len()))
        .then(|| OptimalLevels::Category(parts.into_iter().map(|part| Value::Text(part.to_owned())).collect()))
}

/// The model's terms as typed, with semicolons between them and `*` inside a product or a square
/// (`A; B; A*B; A*A`), each factor by its letter or its name; in the model's usual order. `Err` has
/// the first piece that is no term.
pub fn read_terms(text: &str, names: &[String], factors: &[Coding]) -> Result<Vec<Term>, String> {
    let letters = factor_letters(names.len());
    let factor = |part: &str| {
        names.iter().position(|name| name == part).or_else(|| letters.iter().position(|letter| letter.eq_ignore_ascii_case(part)))
    };
    let mut terms: Vec<Term> = Vec::new();
    for piece in text.split(';').map(trim).filter(|piece| !piece.is_empty()) {
        // A name may hold a * itself, so the whole piece is tried first.
        let term = factor(piece).map(|j| vec![j]).or_else(|| piece.split('*').map(|part| factor(trim(part))).collect::<Option<Term>>());
        let mut term = term.ok_or_else(|| piece.to_owned())?;
        term.sort_unstable();
        if !valid_term(&term, factors) {
            return Err(piece.to_owned());
        }
        if !terms.contains(&term) {
            terms.push(term);
        }
    }
    let squares = |term: &Term| term.windows(2).filter(|pair| pair[0] == pair[1]).count();
    terms.sort_by(|a, b| a.len().cmp(&b.len()).then(squares(b).cmp(&squares(a))).then(a.cmp(b)));
    Ok(terms)
}

/// The names of a term's factors, joined by `*`.
pub fn term_name(term: &[usize], names: &[String]) -> String {
    term.iter().filter_map(|&j| names.get(j).map(String::as_str)).collect::<Vec<_>>().join("*")
}

/// Where a design's runs come from, read from what the dialog has: the factors, the candidates and
/// the runs kept.
#[derive(Clone, Debug, PartialEq)]
pub struct OptimalPlan {
    pub factors: Vec<(String, OptimalLevels)>,
    pub candidates: Candidates,
    /// The runs kept, coded, and their cells.
    pub kept: Vec<Vec<f64>>,
    kept_cells: Vec<Vec<Option<Value>>>,
    /// Listed candidates' rows in the worksheet and cells, and the times each is kept.
    listed: Vec<(usize, Vec<Option<Value>>, usize)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PlanProblem {
    /// This factor has fewer than two different levels, or more than `MOST_LEVELS`.
    Levels(usize),
    /// The condition on the settings cannot be read, or is no test.
    Condition(FormulaError),
    NoTest,
    /// The grid has this many points, past `MOST_GRID`, or the rows are more than `MOST_ROWS`.
    TooMany(usize),
    /// No settings meet the condition, or no row has every factor.
    None,
    /// A row's count of runs kept is not a whole number from 0 to `MOST_OPTIMAL_RUNS`.
    Count(usize),
}

/// The points a grid of these factors has.
fn grid_size(factors: &[(String, OptimalLevels)]) -> usize {
    factors.iter().map(|(_, levels)| levels.len()).fold(1usize, usize::saturating_mul)
}

/// Every setting of the factors' levels that meets a condition written as a formula of their names
/// (`Temperature + 2 * Time <= 240`), if any.
pub fn grid_candidates(factors: &[(String, OptimalLevels)], condition: &str) -> Result<Candidates, PlanProblem> {
    let size = grid_size(factors);
    if size > MOST_GRID {
        return Err(PlanProblem::TooMany(size));
    }
    let allowed = if trim(condition).is_empty() {
        None
    } else {
        let result = evaluate_formula(condition, &grid_worksheet(factors), &code_points).map_err(PlanProblem::Condition)?;
        if result.kind != ColumnType::Numeric || !matches!(result.values.len(), 1) && result.values.len() != size {
            return Err(PlanProblem::NoTest);
        }
        let holds = |value: &Option<Value>| matches!(value, Some(Value::Number(x)) if *x != 0.0);
        let allowed: Vec<bool> = (0..size).map(|i| result.values.get(i).or(result.values.first()).is_some_and(holds)).collect();
        if !allowed.contains(&true) {
            return Err(PlanProblem::None);
        }
        Some(allowed)
    };
    Ok(Candidates::Grid { levels: factors.iter().map(|(_, levels)| levels.grid()).collect(), allowed })
}

/// A new design's plan, from factors typed with the levels they may take.
pub fn plan_new(factors: Vec<(String, OptimalLevels)>, condition: &str) -> Result<OptimalPlan, PlanProblem> {
    let candidates = grid_candidates(&factors, condition)?;
    Ok(OptimalPlan { factors, candidates, kept: Vec::new(), kept_cells: Vec::new(), listed: Vec::new() })
}

/// What the worksheet's rows give: the runs already done, to which settings of a grid with this many
/// evenly spaced levels of each number are added; or the candidates themselves, with a column of
/// how many times each is kept, as a mixture's amounts if they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowsAre {
    Done { levels: usize },
    Candidates { kept: Option<usize>, mixture: bool },
}

/// A design's plan from columns of the worksheet, `categories` those among them taken as categories
/// (a text column always is). Rows without every factor are left out.
pub fn plan_from_rows(
    worksheet: &Worksheet,
    columns: &[usize],
    categories: &[usize],
    rows_are: RowsAre,
    condition: &str,
) -> Result<OptimalPlan, PlanProblem> {
    let name = |&index: &usize| {
        let column = worksheet.columns.get(index);
        column.map(|column| column.name.clone()).filter(|name| !name.is_empty()).unwrap_or_else(|| column_label(index, column))
    };
    let names: Vec<String> = columns.iter().map(name).collect();
    let mixture = matches!(rows_are, RowsAre::Candidates { mixture: true, .. });
    let count = row_count(worksheet);
    let cells = |row: usize| columns.iter().map(|&column| cell_at(worksheet, row, column)).collect::<Vec<_>>();
    // A mixture's rows must have amounts of at least 0 that add up to more than 0.
    let usable = |cells: &[Option<Value>]| {
        cells.iter().all(|cell| !matches!(cell, None | Some(Value::Text(_)) if mixture) && cell.is_some())
            && (!mixture || {
                let amounts: Vec<f64> = cells.iter().filter_map(number_of).collect();
                amounts.iter().all(|x| *x >= 0.0) && amounts.iter().sum::<f64>() > 0.0
            })
    };
    let rows: Vec<(usize, Vec<Option<Value>>)> = (0..count).map(|row| (row, cells(row))).filter(|(_, cells)| usable(cells)).collect();
    if rows.is_empty() {
        return Err(PlanProblem::None);
    }
    if rows.len() > MOST_ROWS {
        return Err(PlanProblem::TooMany(rows.len()));
    }
    let mut factors: Vec<(String, OptimalLevels)> = Vec::with_capacity(columns.len());
    for (j, (name, &index)) in names.into_iter().zip(columns).enumerate() {
        let numeric = worksheet.columns.get(index).is_some_and(|column| column.kind == ColumnType::Numeric) && !categories.contains(&index);
        let levels = if mixture {
            Some(OptimalLevels::Numeric { low: 0.0, high: 1.0, levels: vec![0.0, 1.0] })
        } else if numeric {
            let values: Vec<f64> = rows.iter().filter_map(|(_, cells)| number_of(&cells[j])).collect();
            OptimalLevels::numeric(values).map(|levels| match (levels, rows_are) {
                (OptimalLevels::Numeric { low, high, .. }, RowsAre::Done { levels }) => {
                    let last = levels.saturating_sub(1).max(1) as f64;
                    let level = |i: usize| {
                        if i + 1 == levels.max(2) {
                            return high;
                        }
                        let x = low + (high - low) * (i as f64 / last);
                        if i == 0 { low } else { crate::js::to_precision(x, 12).parse().unwrap_or(x) }
                    };
                    OptimalLevels::Numeric { low, high, levels: (0..levels.max(2)).map(level).collect() }
                }
                (levels, _) => levels,
            })
        } else {
            let mut seen: Vec<Value> = Vec::new();
            for (_, cells) in &rows {
                if let Some(cell) = &cells[j]
                    && !seen.contains(cell)
                {
                    if seen.len() == MOST_LEVELS {
                        return Err(PlanProblem::Levels(j + 1));
                    }
                    seen.push(cell.clone());
                }
            }
            (seen.len() >= 2).then_some(OptimalLevels::Category(seen))
        };
        factors.push((name, levels.ok_or(PlanProblem::Levels(j + 1))?));
    }
    let coded = |cells: &[Option<Value>]| -> Vec<f64> {
        if mixture {
            let amounts: Vec<f64> = cells.iter().filter_map(number_of).collect();
            let total: f64 = amounts.iter().sum();
            return amounts.into_iter().map(|x| x / total).collect();
        }
        cells.iter().zip(&factors).filter_map(|(cell, (_, levels))| levels.code(cell.as_ref())).collect()
    };
    match rows_are {
        RowsAre::Done { .. } => {
            let candidates = grid_candidates(&factors, condition)?;
            let kept = rows.iter().map(|(_, cells)| coded(cells)).collect();
            Ok(OptimalPlan {
                candidates,
                kept,
                kept_cells: rows.into_iter().map(|(_, cells)| cells).collect(),
                listed: Vec::new(),
                factors,
            })
        }
        RowsAre::Candidates { kept, .. } => {
            let mut listed = Vec::with_capacity(rows.len());
            for (row, cells) in rows {
                let times = match kept.and_then(|column| cell_at(worksheet, row, column)) {
                    None => 0,
                    Some(Value::Number(x)) if x.fract() == 0.0 && (0.0..=MOST_OPTIMAL_RUNS as f64).contains(&x) => x as usize,
                    Some(_) => return Err(PlanProblem::Count(row + 1)),
                };
                listed.push((row, cells, times));
            }
            let points: Vec<Vec<f64>> = listed.iter().map(|(_, cells, _)| coded(cells)).collect();
            let again = |i: usize| std::iter::repeat_n(i, listed[i].2);
            let runs: Vec<usize> = (0..listed.len()).flat_map(again).collect();
            Ok(OptimalPlan {
                kept: runs.iter().map(|&i| points[i].clone()).collect(),
                kept_cells: runs.iter().map(|&i| listed[i].1.clone()).collect(),
                candidates: Candidates::Listed(points),
                listed,
                factors,
            })
        }
    }
}

fn number_of(cell: &Option<Value>) -> Option<f64> {
    match cell {
        Some(Value::Number(x)) => Some(*x),
        _ => None,
    }
}

impl OptimalPlan {
    pub fn codings(&self) -> Vec<Coding> {
        self.factors.iter().map(|(_, levels)| levels.coding()).collect()
    }

    /// The settings the runs may take.
    pub fn count(&self) -> usize {
        match &self.candidates {
            Candidates::Grid { allowed: Some(allowed), .. } => allowed.iter().filter(|allowed| **allowed).count(),
            candidates => candidates.len(),
        }
    }

    fn cells(&self, mut index: usize) -> Vec<Option<Value>> {
        if !self.listed.is_empty() {
            return self.listed[index].1.clone();
        }
        let mut cells = vec![None; self.factors.len()];
        for (cell, (_, levels)) in cells.iter_mut().zip(&self.factors).rev() {
            *cell = levels.cell(index % levels.len());
            index /= levels.len();
        }
        cells
    }

    /// The runs of a design chosen among the plan's candidates, those kept first.
    pub fn runs(&self, chosen: &[usize], randomize: bool, seed: u32) -> Vec<OptimalRun> {
        optimal_runs(self.kept_cells.clone(), chosen.iter().map(|&i| self.cells(i)).collect(), randomize, seed)
    }

    /// How many times the design has each row of the worksheet, when its rows are the candidates.
    pub fn times(&self, chosen: &[usize]) -> Option<Vec<Option<Value>>> {
        let last = self.listed.last()?.0;
        let mut times = vec![None; last + 1];
        for (i, (row, _, kept)) in self.listed.iter().enumerate() {
            let count = kept + chosen.iter().filter(|&&at| at == i).count();
            times[*row] = Some(Value::Number(count as f64));
        }
        Some(times)
    }

    /// Each factor's name and kind of column.
    pub fn columns(&self) -> Vec<(String, ColumnType)> {
        self.factors.iter().map(|(name, levels)| (name.clone(), column_kind(levels))).collect()
    }
}

/// A grid's points in the factors' own units, one row a point: what a condition on the settings
/// reads.
pub fn grid_worksheet(factors: &[(String, OptimalLevels)]) -> Worksheet {
    let points = grid_size(factors);
    let mut stride = points;
    let columns = factors
        .iter()
        .map(|(name, levels)| {
            stride /= levels.len().max(1);
            Column {
                name: name.clone(),
                kind: column_kind(levels),
                values: (0..points).map(|i| levels.cell(i / stride.max(1) % levels.len())).collect(),
            }
        })
        .collect();
    Worksheet { columns }
}

fn column_kind(levels: &OptimalLevels) -> ColumnType {
    match levels {
        OptimalLevels::Category(levels) if levels.iter().any(|level| matches!(level, Value::Text(_))) => ColumnType::Text,
        _ => ColumnType::Numeric,
    }
}

/// One run of the design as it is written: its place in the standard order (from 0), whether it
/// was already done, and each factor's cell.
#[derive(Clone, Debug, PartialEq)]
pub struct OptimalRun {
    pub standard: usize,
    pub kept: bool,
    pub cells: Vec<Option<Value>>,
}

/// The runs in the order to do them: those kept first, as they were, then those chosen, shuffled
/// when asked.
pub fn optimal_runs(kept: Vec<Vec<Option<Value>>>, chosen: Vec<Vec<Option<Value>>>, randomize: bool, seed: u32) -> Vec<OptimalRun> {
    let done = kept.len();
    let mut runs: Vec<OptimalRun> =
        kept.into_iter().chain(chosen).enumerate().map(|(standard, cells)| OptimalRun { standard, kept: standard < done, cells }).collect();
    if randomize {
        // A stream of its own, so that the order is not the search's random starts again.
        let mut random = create_random(seed.wrapping_add(1));
        shuffle(&mut runs[done..], &mut random);
    }
    runs
}

/// The names of an optimal design's own columns.
pub struct OptimalColumnNames<'a> {
    pub standard: &'a str,
    pub run: &'a str,
    pub blocks: &'a str,
    pub chosen: &'a str,
}

/// The worksheet with the design in new columns after its last used one: how many times each row
/// was chosen, when the candidates are the worksheet's rows; then the standard order and the run
/// order (from 1), the block when runs were kept (1 those done, 2 those added), and each factor.
pub fn add_optimal_worksheet(
    worksheet: &Worksheet,
    runs: &[OptimalRun],
    factors: &[(String, ColumnType)],
    times_chosen: Option<Vec<Option<Value>>>,
    names: &OptimalColumnNames,
) -> Worksheet {
    let numeric = |name: &str, values: Vec<Option<Value>>| Column { name: name.to_owned(), kind: ColumnType::Numeric, values };
    let number = |x: usize| Some(Value::Number(x as f64));
    let mut columns: Vec<Column> = times_chosen.map(|times| numeric(names.chosen, times)).into_iter().collect();
    columns.push(numeric(names.standard, runs.iter().map(|run| number(run.standard + 1)).collect()));
    columns.push(numeric(names.run, (1..=runs.len()).map(number).collect()));
    if runs.iter().any(|run| run.kept) {
        columns.push(numeric(names.blocks, runs.iter().map(|run| number(if run.kept { 1 } else { 2 })).collect()));
    }
    for (j, (name, kind)) in factors.iter().enumerate() {
        let values = runs.iter().map(|run| run.cells.get(j).cloned().flatten()).collect();
        columns.push(Column { name: name.clone(), kind: *kind, values });
    }
    let at = used_column_count(worksheet);
    columns.into_iter().enumerate().fold(worksheet.clone(), |sheet, (j, column)| store_column(&sheet, at + j, column))
}
