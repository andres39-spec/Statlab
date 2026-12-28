//! Stat › Quality Tools › Gage study › Expanded gage R&R (P11): how much of a study's variation comes
//! from the measurement system when it has more factors than parts and operators (gauges, stations,
//! days), when some are fixed, crossed or nested, or when readings are missing. It follows the
//! general-linear-model analysis of variance common quality software's help describes:
//!
//! - Every factor is coded (1, 0, −1), within each combination of the factors it is nested in, and the
//!   terms are fitted together by least squares. Each term's sum of squares is its adjusted one, what
//!   it adds after every other term: bₛᵀ[(XᵀX)⁻¹ₛₛ]⁻¹bₛ.
//! - A term that holds a random factor is random. Its expected mean square is σ² + Σ cₛₜσₜ² over the
//!   random terms t, each with every one of its levels drawn on its own (the unrestricted model), and
//!   cₛₜ = tr(ZₜᵀHₛZₜ)/dfₛ, with Hₛ the projection of the term's sum of squares and Zₜ the marks of t's
//!   levels (Hartley's synthesis). A fixed term adds only to its own.
//! - The variance components solve the random terms' mean squares set equal to their expectations; a
//!   negative one is 0. A fixed term stands for the mean of its squared effects over its levels,
//!   Σα²/a, so its share says how much of the readings' variation its settings make.
//! - F compares a term's mean square with the combination of the random terms' that has its expectation
//!   when the term does nothing; when that takes more than one mean square its degrees of freedom are
//!   Satterthwaite's and the test is approximate.
//! - The interactions with p at least α in the table with every term are left out, unless a kept
//!   interaction holds them, and the rest are fitted again.
//! - The components' evaluation (%Contribution, %Study Var, %Tolerance, the historical standard
//!   deviation, the number of distinct categories) and the charts by operator are the crossed
//!   study's (`gage.rs`), whose numbers a balanced crossed study gives here too. The terms of the
//!   factors that belong to the process, the parts to begin with, make the part-to-part variation,
//!   the others the reproducibility.
//!
//! The readings enter through each combination's count, sum and spread. XᵀX holds whole numbers, so
//! it is exact; up to `mixed::MOST_DOUBLE_DOUBLE` columns the algebra is in double-double, beyond in
//! doubles with the coefficients refined. Readings past 2¹²⁸ or below 2⁻¹²⁸ in size are worked in
//! units of a power of two. scripts/references/gageExpanded.py holds the engine to exact fractions.

use serde::{Deserialize, Serialize};
use statlab_core::double_double::{Dd, sum};
use statlab_core::mixed::{MOST_DOUBLE_DOUBLE, Matrix, Real, inverse};
use statlab_core::pymath::ldexp;

use crate::EngineError;
use crate::anova::unit_shift;
use crate::basic_tests::f_tails;
use crate::fit_regression::finite;
use crate::gage::{ComponentRow, GageCharts, MOST_MEASUREMENTS, Mean, Spec, evaluate, operator_charts, tolerance_width};
use crate::mixed_model::{Factor, MOST_ORDER, MOST_TERMS, Part, coded, enclosing, own_columns, places, spans};

/// The most columns the terms may take, the constant among them.
pub const MOST_COLUMNS: usize = 600;

/// The most readings of a part by an operator that the range chart takes.
const MOST_IN_RANGE: usize = 100;

/// A column with this share of itself left after the ones before it is aliased.
const ALIAS: f64 = 1e-10;

/// Expected mean squares and their combinations are whole numbers in balanced studies; what rounding
/// leaves is taken off.
const TIDY: f64 = 1e-9;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ExpandedInput {
    pub y: Vec<f64>,
    /// The parts, the operators and the study's other factors, each fixed or random, with the
    /// factors it is nested in.
    pub factors: Vec<Factor>,
    /// The parts', by its place among the factors, and the operators'.
    pub part: usize,
    #[serde(default)]
    pub operator: Option<usize>,
    /// The factors whose differences are the process's own, the parts among them.
    pub process: Vec<usize>,
    /// The terms, each its factors in order.
    pub terms: Vec<Vec<usize>>,
    /// The terms' names, for the refusals that name one.
    #[serde(default)]
    pub names: Vec<String>,
    /// An interaction is left out when its p-value is at least α.
    pub alpha: f64,
    pub multiplier: f64,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub tolerance: Option<f64>,
    pub historical: Option<f64>,
}

/// A line of the analysis of variance: a term's, or the repeatability's or the total's (no term).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpandedRow {
    pub term: Option<usize>,
    pub source: &'static str,
    pub df: usize,
    pub ss: Option<f64>,
    pub ms: Option<f64>,
    pub f: Option<f64>,
    /// F's denominator's degrees of freedom, and whether it is one mean square (an exact test).
    pub den_df: Option<f64>,
    pub exact: bool,
    pub p: Option<f64>,
    /// The expected mean square: the coefficient of each random term's variance (σ²'s own is 1),
    /// in the terms' order, zeros left out, and whether the term's own fixed effects are in it.
    pub expected: Vec<(usize, f64)>,
    pub fixed: bool,
}

/// A term's variance, as estimated: below 0 when its mean square falls short of its expectation.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TermVariance {
    pub term: usize,
    pub fixed: bool,
    pub process: bool,
    pub levels: usize,
    pub estimate: Option<f64>,
    #[serde(flatten)]
    pub row: ComponentRow,
}

/// The mean reading at each level of a factor: the levels of the factors it is nested in and its own.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FactorMeans {
    pub factor: usize,
    pub levels: Vec<Vec<usize>>,
    pub counts: Vec<usize>,
    pub means: Vec<Option<f64>>,
}

/// The parts each operator measured, in the order of the charts by operator, and the charts.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpandedCharts {
    /// Each part by its level of each of `part_inside`: the factors it is nested in, but for the
    /// operators, and itself.
    pub part_inside: Vec<usize>,
    pub parts: Vec<Vec<Vec<usize>>>,
    /// Whether every operator measured the same parts.
    pub crossed: bool,
    pub size: usize,
    #[serde(flatten)]
    pub charts: GageCharts,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpandedOutput {
    pub n: usize,
    pub anova: Vec<ExpandedRow>,
    /// The table without the interactions left out, when some were.
    pub reduced: Option<Vec<ExpandedRow>>,
    /// The terms kept, by their places.
    pub kept: Vec<usize>,
    /// The gage's, the repeatability, the reproducibility, the part-to-part and the total variation.
    pub components: Vec<ComponentRow>,
    /// Each term's own; the process's are left out when a historical standard deviation set theirs
    /// together.
    pub terms: Vec<TermVariance>,
    pub historical_used: bool,
    pub ndc: Option<u64>,
    pub mean: Option<f64>,
    pub means: Vec<FactorMeans>,
    /// None when the operators read the parts unequally often, or once each.
    pub charts: Option<ExpandedCharts>,
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// The readings at one combination of the factors' levels, in the units and about the mean of the
/// fit: their number, their mean and their spread about it.
struct Cell {
    levels: Vec<usize>,
    count: f64,
    mean: Dd,
}

/// The study in the units of the fit.
struct Study<'a> {
    input: &'a ExpandedInput,
    /// Each term's factors and those they are nested in.
    inside: Vec<Vec<usize>>,
    random: Vec<bool>,
    cells: Vec<Cell>,
    n: usize,
    /// The spread within the cells and about the overall mean.
    within: Dd,
    total: Dd,
    /// A sum of squares no larger than this is rounding.
    noise: f64,
}

/// A table's numbers: each term's and the error's.
struct Table {
    terms: Vec<usize>,
    df: Vec<usize>,
    ss: Vec<Dd>,
    /// cₛₜ for each term s and each random one t, by places in `terms`.
    expected: Vec<Vec<f64>>,
    /// The mean of each fixed term's squared effects; nothing for a random one.
    effects: Vec<f64>,
    error_df: usize,
    error: Dd,
}

/// A cell's columns not at 0, each with its place and value.
type Marks = Vec<(usize, f64)>;

fn tidy(v: f64) -> f64 {
    if (v - v.round()).abs() <= TIDY * v.abs().max(1.0) { v.round() } else { v }
}

impl Study<'_> {
    /// Each term's columns at each cell, those not 0, and where each term's start (and the end).
    fn columns(&self, terms: &[usize]) -> Result<(Vec<Marks>, Vec<usize>), EngineError> {
        let factors = &self.input.factors;
        let nested: Vec<Vec<usize>> = factors.iter().map(|f| f.nested.clone()).collect();
        let above = enclosing(&nested).ok_or_else(|| err("A factor cannot be nested in itself."))?;
        let span = spans(&above);
        let own: Vec<Vec<(Part, usize)>> = (0..factors.len()).map(|f| own_columns(factors, f, &span[f])).collect();
        let mut rows: Vec<Marks> = vec![vec![(0, 1.0)]; self.cells.len()];
        let mut starts = vec![1];
        for &t in terms {
            let term = &self.input.terms[t];
            // The factors' own columns at each cell, then their products, each a place of its own.
            let width = term.iter().try_fold(1usize, |w, &f| w.checked_mul(own[f].len())).unwrap_or(usize::MAX);
            let start = starts[starts.len() - 1];
            // Combinations the study never ran leave their column empty, which takes no room.
            let mut place: std::collections::BTreeMap<usize, usize> = std::collections::BTreeMap::new();
            let mut found: Vec<Marks> = Vec::with_capacity(self.cells.len());
            if width == usize::MAX {
                return Err(too_many());
            }
            for cell in &self.cells {
                let mut products = vec![(0usize, 1.0)];
                for &f in term {
                    let marks: Marks = own[f]
                        .iter()
                        .enumerate()
                        .map(|(k, part)| (k, coded(part, |g| Some(cell.levels[g]))))
                        .filter(|&(_, v)| v != 0.0)
                        .collect();
                    products = products
                        .iter()
                        .flat_map(|&(at, v)| marks.iter().map(move |&(k, w)| (at, k, v * w)))
                        .map(|(at, k, v)| (at * own[f].len() + k, v))
                        .collect();
                }
                for &(at, _) in &products {
                    place.entry(at).or_insert(0);
                }
                if start + place.len() > MOST_COLUMNS {
                    return Err(too_many());
                }
                found.push(products);
            }
            for (k, (_, to)) in place.iter_mut().enumerate() {
                *to = start + k;
            }
            for (row, products) in rows.iter_mut().zip(found) {
                row.extend(products.into_iter().map(|(at, v)| (place[&at], v)));
            }
            starts.push(start + place.len());
        }
        Ok((rows, starts))
    }

    /// The analysis of variance of some of the terms.
    fn table(&self, terms: &[usize]) -> Result<Table, EngineError> {
        let (rows, starts) = self.columns(terms)?;
        let keep = independent(&rows, &self.cells, starts[starts.len() - 1]);
        if keep.len() <= MOST_DOUBLE_DOUBLE {
            self.fit::<Dd>(terms, &rows, &starts, &keep)
        } else {
            self.fit::<f64>(terms, &rows, &starts, &keep)
        }
    }

    fn fit<T: Real>(&self, terms: &[usize], rows: &[Vec<(usize, f64)>], starts: &[usize], keep: &[usize]) -> Result<Table, EngineError> {
        let p = keep.len();
        let mut place = vec![usize::MAX; starts[starts.len() - 1]];
        for (k, &column) in keep.iter().enumerate() {
            place[column] = k;
        }
        let rows: Vec<Vec<(usize, f64)>> =
            rows.iter().map(|row| row.iter().filter(|(c, _)| place[*c] != usize::MAX).map(|&(c, v)| (place[c], v)).collect()).collect();
        let blocks: Vec<std::ops::Range<usize>> =
            starts.windows(2).map(|ends| keep.partition_point(|&c| c < ends[0])..keep.partition_point(|&c| c < ends[1])).collect();
        let name = |t: usize| self.input.names.get(t).cloned().unwrap_or_else(|| (t + 1).to_string());
        if let Some(empty) = blocks.iter().position(std::ops::Range::is_empty) {
            return Err(EngineError::new(format!(
                "The term {} can't be told from the terms before it with these readings: leave it out, or run more of its combinations.",
                name(terms[empty])
            )));
        }
        if self.n <= p {
            return Err(no_error());
        }
        let mut gram: Matrix<T> = Matrix::zeros(p, p);
        {
            let mut whole = vec![0.0f64; p * p];
            for (row, cell) in rows.iter().zip(&self.cells) {
                for &(i, v) in row {
                    for &(j, w) in row {
                        whole[i * p + j] += v * w * cell.count;
                    }
                }
            }
            for i in 0..p {
                for j in 0..p {
                    gram.set(i, j, T::of(whole[i * p + j]));
                }
            }
        }
        let inv =
            inverse(&gram).ok_or_else(|| err("The study's terms could not be told apart with these readings: leave one of them out."))?;
        // b = (XᵀX)⁻¹Xᵀy, refined from the residuals.
        let mut b = vec![Dd::ZERO; p];
        let mut left: Vec<Dd> = self.cells.iter().map(|cell| cell.mean).collect();
        for _ in 0..3 {
            let mut right = vec![Dd::ZERO; p];
            for ((row, cell), &z) in rows.iter().zip(&self.cells).zip(&left) {
                for &(j, v) in row {
                    right[j] = right[j] + z.mul_f64(v * cell.count);
                }
            }
            let right: Vec<T> = right.into_iter().map(T::from_dd).collect();
            for (b, step) in b.iter_mut().zip(inv.apply(&right)) {
                *b = *b + step.dd();
            }
            for ((row, cell), z) in rows.iter().zip(&self.cells).zip(&mut left) {
                *z = cell.mean - sum(row.iter().map(|&(j, v)| b[j].mul_f64(v)));
            }
        }
        let quiet = |v: Dd| if v.to_f64() <= self.noise { Dd::ZERO } else { v };
        let lack = sum(self.cells.iter().zip(&left).map(|(cell, z)| z.square().mul_f64(cell.count)));
        let error = quiet(self.within + lack);
        let error_df = self.n - p;
        let k = terms.len();
        let (mut df, mut ss, mut effects) = (Vec::with_capacity(k), Vec::with_capacity(k), Vec::with_capacity(k));
        let mut expected = vec![vec![0.0; k]; k];
        // XᵀZ of each random term: its columns are the term's levels seen.
        let marks: Vec<Option<(usize, Vec<usize>)>> = terms
            .iter()
            .map(|&t| {
                self.random[t].then(|| {
                    let (seen, at) =
                        places(self.cells.iter().map(|cell| self.inside[t].iter().map(|&f| cell.levels[f]).collect()).collect());
                    (seen.len(), at)
                })
            })
            .collect();
        for (s, block) in blocks.iter().enumerate() {
            let size = block.len();
            let own = Matrix::from_fn(size, size, |i, j| inv.at(block.start + i, block.start + j));
            let middle = inverse(&own)
                .ok_or_else(|| err("The study's terms could not be told apart with these readings: leave one of them out."))?;
            let part: Vec<T> = b[block.clone()].iter().map(|&v| T::from_dd(v)).collect();
            let product = middle.apply(&part);
            ss.push(quiet(sum(part.iter().zip(&product).map(|(&a, &b)| (a * b).dd()))));
            df.push(size);
            effects.push(if self.random[terms[s]] {
                0.0
            } else {
                // The term's effect at each of its combinations seen.
                let (seen, at) =
                    places(self.cells.iter().map(|cell| self.inside[terms[s]].iter().map(|&f| cell.levels[f]).collect()).collect());
                let mut effect = vec![Dd::ZERO; seen.len()];
                for (row, &level) in rows.iter().zip(&at) {
                    effect[level] = sum(row.iter().filter(|(j, _)| block.contains(j)).map(|&(j, v)| b[j].mul_f64(v)));
                }
                (sum(effect.iter().map(|v| v.square())) / Dd::new(seen.len() as f64)).to_f64()
            });
            // Lₛ(XᵀX)⁻¹XᵀZₜ: a row for each of the term's columns, a column for each level of t.
            for (t, mark) in marks.iter().enumerate() {
                let Some((levels, at)) = mark else { continue };
                let mut across: Matrix<T> = Matrix::zeros(p, *levels);
                for ((row, cell), &level) in rows.iter().zip(&self.cells).zip(at) {
                    for &(j, v) in row {
                        across.set(j, level, across.at(j, level) + T::of(v * cell.count));
                    }
                }
                let lines = Matrix::from_fn(size, p, |i, j| inv.at(block.start + i, j));
                let reach = lines.times(&across);
                let turned = middle.times(&reach);
                let mut trace = T::ZERO;
                for i in 0..size {
                    for (&a, &b) in reach.row(i).iter().zip(turned.row(i)) {
                        trace = trace + a * b;
                    }
                }
                expected[s][t] = tidy(trace.value() / size as f64);
            }
        }
        Ok(Table { terms: terms.to_vec(), df, ss, expected, effects, error_df, error })
    }
}

fn too_many() -> EngineError {
    EngineError::new(format!(
        "The study's terms need more than {MOST_COLUMNS} coefficients; leave out its largest interactions, or take fewer parts."
    ))
}

fn no_error() -> EngineError {
    err(
        "The terms leave no readings to measure the repeatability by: leave out the largest interaction, or measure each part more than once.",
    )
}

/// The columns that are not combinations of the ones before them, by Cholesky's factor of the whole
/// numbers of XᵀX.
fn independent(rows: &[Vec<(usize, f64)>], cells: &[Cell], p: usize) -> Vec<usize> {
    let mut gram = vec![0.0f64; p * p];
    for (row, cell) in rows.iter().zip(cells) {
        for &(i, v) in row {
            for &(j, w) in row {
                gram[i * p + j] += v * w * cell.count;
            }
        }
    }
    let mut keep: Vec<usize> = Vec::new();
    let mut low: Vec<Vec<f64>> = Vec::new();
    for j in 0..p {
        let mut line: Vec<f64> = Vec::with_capacity(keep.len() + 1);
        for (k, &column) in keep.iter().enumerate() {
            let dot: f64 = line.iter().zip(&low[k]).map(|(a, b)| a * b).sum();
            line.push((gram[j * p + column] - dot) / low[k][k]);
        }
        let rest = gram[j * p + j] - line.iter().map(|v| v * v).sum::<f64>();
        if rest > ALIAS * gram[j * p + j] {
            line.push(rest.sqrt());
            low.push(line);
            keep.push(j);
        }
    }
    keep
}

/// The solution of a small square system by Gaussian elimination with row exchanges, or none.
fn solve(mut a: Vec<Vec<Dd>>, mut b: Vec<Dd>) -> Option<Vec<Dd>> {
    let k = b.len();
    let size = a.iter().flatten().map(|v| v.to_f64().abs()).fold(0.0, f64::max);
    for c in 0..k {
        let pivot = (c..k).max_by(|&i, &j| a[i][c].to_f64().abs().total_cmp(&a[j][c].to_f64().abs()))?;
        if a[pivot][c].to_f64().abs() <= 1e-9 * size {
            return None;
        }
        a.swap(c, pivot);
        b.swap(c, pivot);
        let (above, below) = a.split_at_mut(c + 1);
        for (row, i) in below.iter_mut().zip(c + 1..) {
            let factor = row[c] / above[c][c];
            if factor.to_f64() == 0.0 {
                continue;
            }
            for (v, &w) in row.iter_mut().zip(&above[c]).skip(c) {
                *v = *v - factor * w;
            }
            b[i] = b[i] - factor * b[c];
        }
    }
    for c in (0..k).rev() {
        let rest = sum((c + 1..k).map(|j| a[c][j] * b[j]));
        b[c] = (b[c] - rest) / a[c][c];
    }
    Some(b)
}

/// What a table gives besides its sums of squares: its tests and its variance components.
struct Evaluated {
    rows: Vec<ExpandedRow>,
    /// The error's variance and each term's, by its place in the table.
    error: Dd,
    variances: Vec<Dd>,
}

impl Table {
    fn mean_square(&self, s: usize) -> Dd {
        self.ss[s] / Dd::new(self.df[s] as f64)
    }

    fn evaluate(&self, study: &Study, total: Dd) -> Result<Evaluated, EngineError> {
        let random: Vec<usize> = (0..self.terms.len()).filter(|&s| study.random[self.terms[s]]).collect();
        let k = random.len();
        let error = self.error / Dd::new(self.error_df as f64);
        let apart = || err("The variances of the random terms can't be told apart with these readings: leave one of them out.");
        let matrix: Vec<Vec<Dd>> = random.iter().map(|&s| random.iter().map(|&t| Dd::new(self.expected[s][t])).collect()).collect();
        let found = solve(matrix.clone(), random.iter().map(|&s| self.mean_square(s) - error).collect()).ok_or_else(apart)?;
        let mut variances: Vec<Dd> = self.effects.iter().map(|&v| Dd::new(v)).collect();
        for (&s, &v) in random.iter().zip(&found) {
            variances[s] = v;
        }
        let mut rows = Vec::with_capacity(self.terms.len() + 2);
        for s in 0..self.terms.len() {
            let ms = self.mean_square(s);
            // The mean squares whose combination has this one's expectation without the term itself:
            // Σₛ′ aₛ′c(s′, t) = c(s, t) for every random t, but 0 for the term's own.
            let across: Vec<Vec<Dd>> = (0..k).map(|t| (0..k).map(|j| matrix[j][t]).collect()).collect();
            let aim: Vec<Dd> = random.iter().map(|&t| if t == s { Dd::ZERO } else { Dd::new(self.expected[s][t]) }).collect();
            let weights: Vec<f64> = solve(across, aim).ok_or_else(apart)?.into_iter().map(|a| tidy(a.to_f64())).collect();
            let rest = tidy(1.0 - weights.iter().sum::<f64>());
            let mut over: Vec<(Dd, f64)> = weights
                .iter()
                .zip(&random)
                .filter(|(a, _)| **a != 0.0)
                .map(|(&a, &t)| (self.mean_square(t).mul_f64(a), self.df[t] as f64))
                .collect();
            if rest != 0.0 {
                over.push((error.mul_f64(rest), self.error_df as f64));
            }
            let exact = over.len() == 1 && weights.iter().chain([&rest]).all(|&a| a == 0.0 || a == 1.0);
            let under = sum(over.iter().map(|(ms, _)| *ms));
            let itself = random.iter().position(|&t| t == s).is_some_and(|place| weights[place] != 0.0);
            let den_df = if exact {
                over[0].1
            } else {
                let square = under.to_f64().powi(2);
                square / over.iter().map(|(ms, df)| ms.to_f64().powi(2) / df).sum::<f64>()
            };
            let test = (under.to_f64() > 0.0 && !itself && den_df > 0.0).then(|| {
                let f = (ms / under).to_f64();
                (f, den_df, f_tails(f, self.df[s] as f64, den_df).1)
            });
            rows.push(ExpandedRow {
                term: Some(self.terms[s]),
                source: "term",
                df: self.df[s],
                ss: finite(self.ss[s].to_f64()),
                ms: finite(ms.to_f64()),
                f: test.and_then(|test| finite(test.0)),
                den_df: test.and_then(|test| finite(test.1)),
                exact,
                p: test.and_then(|test| finite(test.2)),
                expected: random.iter().filter(|&&t| self.expected[s][t] != 0.0).map(|&t| (self.terms[t], self.expected[s][t])).collect(),
                fixed: !study.random[self.terms[s]],
            });
        }
        let line = |source: &'static str, df: usize, ss: Dd, ms: Option<Dd>| ExpandedRow {
            term: None,
            source,
            df,
            ss: finite(ss.to_f64()),
            ms: ms.and_then(|ms| finite(ms.to_f64())),
            f: None,
            den_df: None,
            exact: true,
            p: None,
            expected: Vec::new(),
            fixed: false,
        };
        rows.push(line("repeatability", self.error_df, self.error, Some(error)));
        rows.push(line("total", study.n - 1, total, None));
        Ok(Evaluated { rows, error, variances })
    }
}

fn check(input: &ExpandedInput) -> Result<Vec<Vec<usize>>, EngineError> {
    let n = input.y.len();
    let factors = &input.factors;
    if n > MOST_MEASUREMENTS {
        return Err(EngineError::new(format!("A gage R&R study takes at most {MOST_MEASUREMENTS} measurements.")));
    }
    if input.y.iter().any(|v| !v.is_finite()) {
        return Err(err("Every measurement must be a number."));
    }
    let place = |f: usize| f < factors.len();
    if !place(input.part) || input.operator.is_some_and(|f| !place(f) || f == input.part) || input.process.iter().any(|&f| !place(f)) {
        return Err(err("The parts, the operators and the process's factors must be among the study's factors."));
    }
    if factors.iter().any(|f| f.codes.len() != n || f.codes.iter().any(|&code| code >= f.levels.len())) {
        return Err(err("Each measurement needs a level of every factor."));
    }
    let nested: Vec<Vec<usize>> = factors.iter().map(|f| f.nested.clone()).collect();
    let above = enclosing(&nested).ok_or_else(|| err("A factor cannot be nested in itself."))?;
    if input.terms.is_empty() || input.terms.len() > MOST_TERMS {
        return Err(EngineError::new(format!("An expanded gage R&R study takes from 1 to {MOST_TERMS} terms.")));
    }
    for (t, term) in input.terms.iter().enumerate() {
        let sorted = term.windows(2).all(|w| w[0] < w[1]);
        if term.is_empty() || term.len() > MOST_ORDER || !sorted || term.iter().any(|&f| !place(f)) || input.terms[..t].contains(term) {
            return Err(err("Each term must name from 1 to 4 different factors of the study, in order, and only once."));
        }
        if term.iter().any(|f| above[*f].iter().any(|g| term.contains(g))) {
            return Err(err("A factor and the one it is nested in make no interaction."));
        }
    }
    if !input.terms.contains(&vec![input.part]) {
        return Err(err("The parts must be among the study's terms."));
    }
    let used = |f: usize| input.terms.iter().flatten().any(|&g| g == f || above[g].contains(&f));
    if factors.iter().enumerate().any(|(f, factor)| used(f) && factor.codes.windows(2).all(|w| w[0] == w[1])) {
        return Err(err("Every factor of the study needs at least 2 levels."));
    }
    if !(input.alpha > 0.0 && input.alpha <= 1.0) {
        return Err(err("The significance level to remove the interaction must be above 0 and at most 1."));
    }
    Ok(above)
}

/// An expanded gage R&R study.
pub fn gage_expanded(input: &ExpandedInput) -> Result<ExpandedOutput, EngineError> {
    let above = check(input)?;
    let spec = Spec {
        multiplier: input.multiplier,
        lower: input.lower,
        upper: input.upper,
        tolerance: input.tolerance,
        historical: input.historical,
    };
    spec.check()?;
    let span = spans(&above);
    let factors = &input.factors;
    let inside: Vec<Vec<usize>> = input
        .terms
        .iter()
        .map(|term| {
            let mut all: Vec<usize> = term.iter().flat_map(|&f| span[f].iter().copied()).collect();
            all.sort_unstable();
            all.dedup();
            all
        })
        .collect();
    let random: Vec<bool> = inside.iter().map(|all| all.iter().any(|&f| factors[f].random)).collect();
    let n = input.y.len();
    let shift = unit_shift(&input.y);
    let y: Vec<f64> = input.y.iter().map(|&v| ldexp(v, shift)).collect();
    let spec = spec.scaled(shift);
    // The readings about their mean, exactly but for the mean's own rounding in double-double.
    let origin = Dd::new(y[0]);
    let mean = sum(y.iter().map(|&v| Dd::new(v) - origin)) / Dd::new(n as f64);
    let centred: Vec<Dd> = y.iter().map(|&v| Dd::new(v) - origin - mean).collect();
    // A factor no term uses is no part of the cells.
    let used = |f: usize| inside.iter().any(|all| all.contains(&f));
    let (seen, at) = places((0..n).map(|i| (0..factors.len()).map(|f| if used(f) { factors[f].codes[i] } else { 0 }).collect()).collect());
    let mut cells: Vec<Cell> = seen.into_iter().map(|levels| Cell { levels, count: 0.0, mean: Dd::ZERO }).collect();
    for (&v, &c) in centred.iter().zip(&at) {
        cells[c].count += 1.0;
        cells[c].mean = cells[c].mean + v;
    }
    for cell in &mut cells {
        cell.mean = cell.mean / Dd::new(cell.count);
    }
    let within = sum(centred.iter().zip(&at).map(|(&v, &c)| (v - cells[c].mean).square()));
    let total = sum(centred.iter().map(|v| v.square()));
    let largest = y.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let noise = n as f64 * (4.0 * f64::EPSILON * largest).powi(2);
    let study = Study { input, inside, random, cells, n, within, total, noise };
    let every: Vec<usize> = (0..input.terms.len()).collect();
    let full = study.table(&every)?;
    let mut now = full.evaluate(&study, study.total)?;
    // The interactions kept: those with p below α, or no test, and those a kept one holds.
    let telling: Vec<usize> =
        every.iter().copied().filter(|&t| input.terms[t].len() > 1 && now.rows[t].p.is_none_or(|p| p < input.alpha)).collect();
    let kept: Vec<usize> = every
        .iter()
        .copied()
        .filter(|&t| {
            let term = &input.terms[t];
            term.len() == 1 || telling.iter().any(|&s| term.iter().all(|f| input.terms[s].contains(f)))
        })
        .collect();
    let mut used_table = full;
    let anova = std::mem::take(&mut now.rows);
    let mut reduced = None;
    if kept.len() < every.len() {
        used_table = study.table(&kept)?;
        now = used_table.evaluate(&study, study.total)?;
        reduced = Some(std::mem::take(&mut now.rows));
    }
    // The components and their evaluation, as the crossed study's.
    let process: Vec<bool> = kept.iter().map(|&t| input.terms[t].iter().all(|f| *f == input.part || input.process.contains(f))).collect();
    let quiet = |v: Dd| if v.to_f64() * n as f64 <= noise { 0.0 } else { v.to_f64() };
    let variances: Vec<f64> = now.variances.iter().map(|&v| quiet(v)).collect();
    let share = |wanted: bool| variances.iter().zip(&process).filter(|(_, p)| **p == wanted).map(|(v, _)| *v).sum::<f64>();
    let mut components: Vec<(&'static str, f64)> = vec![("repeatability", now.error.to_f64())];
    if process.iter().any(|p| !p) {
        components.push(("reproducibility", share(false)));
    }
    components.push(("part", share(true)));
    let overall = origin + mean;
    let grand = Mean { value: overall.to_f64(), left: (overall - Dd::new(overall.to_f64())).to_f64() };
    let (rows, historical_used, ndc) = evaluate(components, &["gage", "repeatability", "reproducibility", "part", "total"], spec, grand);
    let several = process.iter().filter(|p| **p).count() > 1;
    let mut terms = Vec::new();
    for (s, &t) in kept.iter().enumerate() {
        if historical_used && process[s] && several {
            continue;
        }
        let row = if process[s] && !several {
            rows.iter().find(|row| row.source == "part").cloned()
        } else {
            term_row(variances[s], &rows, spec, tolerance_width(spec, grand))
        };
        let Some(mut row) = row else { continue };
        row.source = "term";
        let estimate = finite(ldexp(now.variances[s].to_f64(), -2 * shift));
        let levels = places(study.cells.iter().map(|cell| study.inside[t].iter().map(|&f| cell.levels[f]).collect()).collect()).0.len();
        terms.push(TermVariance { term: t, fixed: !study.random[t], process: process[s], levels, estimate, row });
    }
    let mut output = ExpandedOutput {
        n,
        anova,
        reduced,
        kept: used_table.terms,
        components: rows,
        terms,
        historical_used,
        ndc,
        mean: finite(ldexp(grand.value, -shift)),
        means: means(&study, &span, &y, shift),
        charts: charts(input, &span[input.part], &y, grand),
    };
    for row in output.anova.iter_mut().chain(output.reduced.iter_mut().flatten()) {
        row.ss = row.ss.and_then(|v| finite(ldexp(v, -2 * shift)));
        row.ms = row.ms.and_then(|v| finite(ldexp(v, -2 * shift)));
    }
    if shift != 0 {
        output.components.iter_mut().for_each(|row| row.unscale(shift));
        output.terms.iter_mut().for_each(|term| term.row.unscale(shift));
        if let Some(charts) = &mut output.charts {
            charts.charts.unscale(shift);
        }
    }
    Ok(output)
}

/// A term's own share, on the totals the components' rows give.
fn term_row(variance: f64, rows: &[ComponentRow], spec: Spec, tolerance: Option<f64>) -> Option<ComponentRow> {
    let total = rows.iter().find(|row| row.source == "total")?;
    let stdev = variance.sqrt();
    Some(ComponentRow {
        source: "term",
        variance,
        contribution: 100.0 * variance / total.variance,
        stdev,
        study: spec.multiplier * stdev,
        study_percent: 100.0 * stdev / total.stdev,
        tolerance_percent: tolerance.map(|t| 100.0 * spec.multiplier * stdev / t),
    })
}

/// Each factor's means, over the readings.
fn means(study: &Study, span: &[Vec<usize>], y: &[f64], shift: i32) -> Vec<FactorMeans> {
    let factors = &study.input.factors;
    (0..factors.len())
        .filter(|f| study.inside.iter().any(|all| all.contains(f)))
        .map(|f| {
            let order: Vec<usize> = span[f].iter().copied().filter(|&g| g != f).chain([f]).collect();
            let (levels, at) = places((0..y.len()).map(|i| order.iter().map(|&g| factors[g].codes[i]).collect()).collect());
            let mut groups: Vec<Vec<f64>> = vec![Vec::new(); levels.len()];
            for (&v, &level) in y.iter().zip(&at) {
                groups[level].push(v);
            }
            FactorMeans {
                factor: f,
                levels,
                counts: groups.iter().map(Vec::len).collect(),
                means: groups.iter().map(|group| finite(ldexp(Mean::of(group).value, -shift))).collect(),
            }
        })
        .collect()
}

/// The range and average charts by operator, when every operator read each of its parts the same
/// number of times, twice or more.
fn charts(input: &ExpandedInput, span: &[usize], y: &[f64], grand: Mean) -> Option<ExpandedCharts> {
    let operator = |i: usize| input.operator.map_or(0, |f| input.factors[f].codes[i]);
    let part_inside: Vec<usize> =
        span.iter().copied().filter(|&g| g != input.part && Some(g) != input.operator).chain([input.part]).collect();
    let key = |i: usize| [operator(i)].into_iter().chain(part_inside.iter().map(|&g| input.factors[g].codes[i])).collect();
    let (pairs, at) = places((0..y.len()).map(key).collect());
    let mut groups: Vec<Vec<f64>> = vec![Vec::new(); pairs.len()];
    for (&v, &pair) in y.iter().zip(&at) {
        groups[pair].push(v);
    }
    let size = groups[0].len();
    if !(2..=MOST_IN_RANGE).contains(&size) || groups.iter().any(|group| group.len() != size) {
        return None;
    }
    let mut parts: Vec<Vec<Vec<usize>>> = Vec::new();
    let mut by_operator: Vec<Vec<&[f64]>> = Vec::new();
    for (k, (pair, group)) in pairs.iter().zip(&groups).enumerate() {
        if k == 0 || pairs[k - 1][0] != pair[0] {
            parts.push(Vec::new());
            by_operator.push(Vec::new());
        }
        parts.last_mut()?.push(pair[1..].to_vec());
        by_operator.last_mut()?.push(group);
    }
    let own = input.operator.is_some_and(|f| span.contains(&f));
    let crossed = !own && parts.iter().all(|each| *each == parts[0]);
    let of = |rows: Vec<&&[f64]>| Mean::of(&rows.into_iter().flat_map(|group| group.iter().copied()).collect::<Vec<_>>());
    let part_means: Vec<Mean> = if crossed {
        (0..parts[0].len()).map(|i| of(by_operator.iter().map(|each| &each[i]).collect())).collect()
    } else {
        by_operator.iter().flatten().map(|group| Mean::of(group)).collect()
    };
    let operator_means: Vec<Mean> = by_operator.iter().map(|each| of(each.iter().collect())).collect();
    let charts = operator_charts(&by_operator, size, grand, &part_means, &operator_means);
    Some(ExpandedCharts { part_inside, parts, crossed, size, charts })
}
