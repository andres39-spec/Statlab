//! Automated model comparison (P12): one response, numbers or classes, predicted by several kinds of
//! model from the same predictors, each judged on the same rows that it did not learn from.
//!
//! - **The candidates**, from the simplest: guessing (the mean, or each class's share, of the rows learned
//!   from), always in; regression on each predictor's own effect, with every pair's interaction, and with
//!   the squares of the numbers too, by Fit regression model's least squares for a number and Nominal
//!   logistic regression's maximum likelihood for classes (binary logistic regression for two); Decision
//!   tree, Random forest and Gradient boosting by those commands' own fits and defaults. A model that adds
//!   no coefficient to a simpler one is that one, and is not fitted again.
//! - **The folds** are dealt once, from NumPy's generator started from the seed, as the three tree commands
//!   deal theirs: classes evenly, groups whole. Whatever a model chooses for itself (the tree's size, the
//!   number of boosted trees) is chosen inside the rows it learns from: with fold v out, by judging on every
//!   other fold u the model grown without both. With the same folds and seed the three commands give the
//!   figures given here.
//! - **The same rows** judge every model. A regression needs every predictor, so while one is among the
//!   candidates only the rows with all of them are used.
//! - A regression has no answer for a level only the fold held out has. When the rows of such levels are a
//!   tenth of all or fewer, they judge no model (they are still learned from), and are named; else the
//!   regressions fail.
//! - A regression that a fold makes impossible (such a level, classes a predictor separates, more
//!   coefficients than rows) is reported with the folds and the reason, and not ranked.
//! - **The ranking** is by the mean loss over the rows held out: the squared error, −ln of the chance given
//!   to what happened (a chance below 1/(2n) counting as that), or the share of rows misclassified, for
//!   which guessing names the commonest class of all the rows.
//! - **How sure it is** rests on the rows held out, or on whole groups of them: the paired t test of a
//!   model's losses less another's, on one less than the rows or groups. Against guessing one-sided, with
//!   the plain standard error: where there is nothing to find a model does worse than guessing, since it
//!   learns the noise. Against the best two-sided, with Nadeau and Bengio's correction for models that
//!   learned from nearly the same rows ("Inference for the generalization error", Machine Learning 52, 2003,
//!   pp. 239-281), a variance 1 + K/(K − 1) times as large: without it one of several lines equally good
//!   was told from the best in up to 11.6% of simulated data sets at a level of 5%, and with it in at most
//!   1%. It speaks of the models as learned from these rows: trees as good as each other on average are
//!   told apart more often, when one of them did learn better. The p-values are adjusted by Holm's method. The folds' own means, few and uneven, would find a
//!   plain relation with 10 folds and miss it with 3 (docs/p12.md has the simulations).
//! - A model whose chances are a formula's does not beat guessing when it would lose to it with its chances
//!   as they are, without the bound of 1/(2n).
//! - **The suggestion**, once some model beats guessing, is the simplest that does and is not told from the
//!   best, or the best when that is simpler. A model picked for its figure flatters itself: the figure of
//!   this very rule is given too, each fold judged by what it suggests on the others, guessing included.
//!   When no model's chances beat guessing's, the model the same rule suggests by the share of rows
//!   misclassified is told of as well (`byClass`): one may name the classes and yet be too sure of them.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::boosting;
use statlab_core::numpy_random::NumpyRandom;
use statlab_core::pymath::ldexp;
use statlab_core::sum::fsum;
use statlab_core::trees::forest::largest;
use statlab_core::trees::{Column, MISSING, Table, accuracy, folds, unit};

use crate::EngineError;
use crate::anova::t_two_sided;
use crate::decision_tree::{Folds, Predictor, curve, plant_by_default, response_of};
use crate::fit_regression::{Categorical, FitRegressionInput, MOST_COLUMNS, Predict, fits_at};
use crate::gradient_boosting::{beyond, compact, tied};
use crate::{category_regression, gradient_boosting, random_forest};

pub const MOST_ROWS: usize = 100_000;
pub const MOST_PREDICTORS: usize = 50;
pub const MOST_LEVELS: usize = 50;
pub const MOST_CLASSES: usize = 10;
pub const FEWEST_ROWS: usize = 10;
/// The most rows without a response predicted.
pub const MOST_NEW: usize = 1000;
/// The most points of the plot of predictions against what happened.
const MOST_POINTS: usize = 2000;
/// The largest number taken.
const LARGEST: f64 = 1e300;
/// Two mean losses this close, against their size, are the same but for rounding.
const ALIKE: f64 = 1e-12;
/// An answer this close to a row's own number, both in units of the largest departure from the first
/// (between 1 and 2 of them), is that number: what is left of an exact fit is rounding, and two exact
/// models would else be ranked and tested on it.
const EXACT: f64 = 5e-14;

/// The candidates besides guessing, from the simplest.
pub const CANDIDATES: [&str; 6] = ["linear", "interactions", "quadratic", "tree", "forest", "boosting"];
const REGRESSIONS: usize = 3;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ComparisonInput {
    /// The response's numbers, null where missing; or each row's class.
    #[serde(default)]
    pub numbers: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub classes: Option<Vec<Option<u32>>>,
    /// How many classes there are.
    #[serde(default)]
    pub class_count: usize,
    pub predictors: Vec<Predictor>,
    /// Rows of one group are kept in one fold.
    #[serde(default)]
    pub groups: Option<Vec<Option<u32>>>,
    /// Which of [`CANDIDATES`] to compare with guessing.
    pub candidates: Vec<String>,
    /// "loss" (the root mean squared error or the log loss) or "wrong" (the share misclassified).
    pub measure: String,
    pub folds: usize,
    /// The level at which two models are told apart.
    pub alpha: f64,
    pub seed: u32,
}

fn err(message: impl Into<String>) -> EngineError {
    EngineError::new(message)
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// Every model's answers have one number for a response of numbers and one for each class's chance.
type Answer = Vec<f64>;

/// What a candidate came to.
struct Candidate {
    kind: &'static str,
    /// "ok", "same" (as a simpler one), "columns" (too many) or "failed".
    status: &'static str,
    /// The simpler model it is the same as.
    same: Option<&'static str>,
    /// Why it could not be fitted, with how many folds each reason took; on all the rows, 0 folds.
    failed: Vec<(&'static str, usize)>,
    /// Each row's answer from the model that did not learn from its fold.
    held: Vec<Answer>,
    /// Each table row's answer from the model of all the rows; none where it cannot give one.
    own: Vec<Option<Answer>>,
    /// Its coefficients (for each class but one), leaves, trees or rounds.
    size: Option<usize>,
    /// The class it names in every row, for guessing: the commonest of all the rows judged. Learned
    /// without a fold it would be that fold's rarer one whenever the classes are nearly even, and
    /// guessing would lose for it.
    names: Option<usize>,
}

impl Candidate {
    fn new(kind: &'static str) -> Self {
        Candidate { kind, status: "ok", same: None, failed: vec![], held: vec![], own: vec![], size: None, names: None }
    }
}

/// The rows every candidate learns from and is judged on.
struct Study {
    table: Table,
    /// The numbers, as departures from the first in units of 2^unit, or the classes' codes.
    y: Vec<f64>,
    codes: Vec<u32>,
    classes: usize,
    /// The rows learned from, and those of them that judge: all but the ones a regression has no answer for.
    n: usize,
    judged: Vec<usize>,
    groups: Option<Vec<u32>>,
    fold: Vec<u32>,
    folds: usize,
    seed: u32,
}

impl Study {
    fn mean_of(&self, rows: impl Iterator<Item = usize> + Clone) -> Answer {
        let count = rows.clone().count() as f64;
        if self.classes == 0 {
            return vec![fsum(rows.map(|i| self.y[i])) / count];
        }
        let mut of = vec![0.0; self.classes];
        rows.for_each(|i| of[self.codes[i] as usize] += 1.0);
        of.into_iter().map(|c| c / count).collect()
    }

    fn guess(&self) -> Candidate {
        let mut out = Candidate::new("guess");
        let each: Vec<Answer> = (0..self.folds as u32).map(|k| self.mean_of((0..self.n).filter(move |&i| self.fold[i] != k))).collect();
        out.held = self.fold.iter().map(|&k| each[k as usize].clone()).collect();
        let all = self.mean_of(0..self.n);
        out.names = (self.classes > 0).then(|| largest(&self.mean_of(self.judged.iter().copied())));
        out.own = vec![Some(all); self.table.rows()];
        out
    }

    fn tree(&self) -> Candidate {
        let mut out = Candidate::new("tree");
        let response = response_of(&self.y, &self.codes, self.classes);
        let planted =
            plant_by_default(&self.table, &response, &Folds { of: &self.fold, count: self.folds, groups: self.groups.as_deref() });
        let answer = |tree: &statlab_core::trees::Tree, row: usize| -> Answer {
            let leaf = tree.leaf(&self.table, row);
            if self.classes == 0 { vec![tree.nodes[leaf].value] } else { tree.shares(leaf).collect() }
        };
        out.held = (0..self.n).map(|row| answer(&planted.nested[self.fold[row] as usize], row)).collect();
        let tree = planted.tree;
        out.own = (0..self.table.rows()).map(|row| Some(answer(&tree, row))).collect();
        out.size = Some(tree.leaves());
        out
    }

    fn forest(&self) -> Candidate {
        let mut out = Candidate::new("forest");
        let codes: Vec<f64> = self.codes.iter().map(|&c| f64::from(c)).collect();
        let values = if self.classes == 0 { &self.y } else { &codes };
        let (held, own) = random_forest::by_folds(
            &self.table,
            &values[..self.n],
            self.classes,
            self.groups.as_deref(),
            &self.fold,
            self.folds,
            self.seed,
        );
        out.held = held;
        out.own = own.into_iter().map(Some).collect();
        out.size = Some(random_forest::DEFAULT_TREES);
        out
    }

    /// `rng` has dealt the folds.
    fn boosted(&self, rng: &mut NumpyRandom) -> Candidate {
        let mut out = Candidate::new("boosting");
        let weight = vec![1.0; self.classes];
        let response = if self.classes == 0 {
            boosting::Response::Numbers(&self.y)
        } else {
            boosting::Response::Classes { y: &self.codes, weight: &weight }
        };
        let found = gradient_boosting::by_folds(&self.table, response, &self.fold, self.folds, rng);
        let answer = |scores: Vec<f64>| if self.classes == 0 { scores } else { boosting::chances(&scores) };
        out.held = found.held.into_iter().map(answer).collect();
        out.own = found.own.into_iter().map(|scores| Some(answer(scores))).collect();
        out.size = Some(found.rounds);
        out
    }
}

/// The predictors as the regressions take them: a category of one level, which can tell nothing, left out,
/// and the levels numbered among those the rows learned from have.
struct Design {
    continuous: Vec<Vec<f64>>,
    /// Each category's code in every row of the table, none for a level no row learned from has.
    codes: Vec<Vec<Option<usize>>>,
    levels: Vec<usize>,
    /// Which predictor each category is, and its levels' own codes.
    of: Vec<(usize, Vec<u32>)>,
    /// The rows with every predictor, at a level the rows learned from have.
    complete: Vec<bool>,
}

impl Design {
    fn new(table: &Table, n: usize) -> Self {
        let mut design = Design { continuous: vec![], codes: vec![], levels: vec![], of: vec![], complete: vec![true; table.rows()] };
        for j in 0..table.predictors() {
            match table.column(j) {
                Column::Numbers(values) => {
                    values.iter().zip(&mut design.complete).for_each(|(v, whole)| *whole &= !v.is_nan());
                    design.continuous.push(values.clone());
                }
                Column::Levels { codes, .. } => {
                    let mut there: Vec<u32> = codes[..n].iter().copied().filter(|&c| c != MISSING).collect();
                    there.sort_unstable();
                    there.dedup();
                    let own: Vec<Option<usize>> = codes.iter().map(|c| there.binary_search(c).ok()).collect();
                    own.iter().zip(&mut design.complete).for_each(|(code, whole)| *whole &= code.is_some());
                    if there.len() > 1 {
                        design.codes.push(own);
                        design.levels.push(there.len());
                        design.of.push((j, there));
                    }
                }
            }
        }
        design
    }

    /// The levels whose rows all fell in one fold, so that no regression learned without it has an answer
    /// for them: the predictor, the level's own code, and its rows.
    fn unseen(&self, fold: &[u32]) -> Vec<(usize, u32, Vec<usize>)> {
        let mut out = Vec::new();
        for (codes, (predictor, own)) in self.codes.iter().zip(&self.of) {
            let mut rows: Vec<Vec<usize>> = vec![Vec::new(); own.len()];
            for (row, code) in codes[..fold.len()].iter().enumerate() {
                if let Some(code) = code {
                    rows[*code].push(row);
                }
            }
            for (code, rows) in rows.into_iter().enumerate() {
                if rows.iter().all(|&row| fold[row] == fold[rows[0]]) {
                    out.push((*predictor, own[code], rows));
                }
            }
        }
        out
    }

    /// The terms of the regression of a kind: each predictor, every pair, the squares of the numbers.
    fn terms(&self, kind: &str) -> Vec<Vec<usize>> {
        let (c, p) = (self.continuous.len(), self.continuous.len() + self.levels.len());
        let mut terms: Vec<Vec<usize>> = (0..p).map(|j| vec![j]).collect();
        if kind != "linear" {
            terms.extend((0..p).flat_map(|a| (a + 1..p).map(move |b| vec![a, b])));
        }
        if kind == "quadratic" {
            terms.extend((0..c).map(|j| vec![j, j]));
        }
        terms
    }

    fn columns(&self, terms: &[Vec<usize>]) -> usize {
        let c = self.continuous.len();
        let of = |j: &usize| if *j < c { 1 } else { self.levels[j - c] - 1 };
        1 + terms.iter().map(|term| term.iter().map(of).product::<usize>()).sum::<usize>()
    }
}

/// The reason behind a regression's refusal, by a short name.
fn why(error: &EngineError) -> &'static str {
    let text = error.to_string();
    let says = |part: &str| text.contains(part);
    if says("separate") {
        "separated"
    } else if says("needs at least") && says("coefficients") {
        "rows"
    } else if says("Each category needs") {
        "class"
    } else if says("None of the terms") {
        "flat"
    } else {
        "settle"
    }
}

impl Study {
    /// A regression fitted to some rows: how many coefficients it keeps and its answers for others.
    fn regress(
        &self,
        design: &Design,
        terms: &[Vec<usize>],
        learned: &[usize],
        asked: &[usize],
    ) -> Result<(usize, Vec<Answer>), &'static str> {
        for codes in &design.codes {
            let mut seen = vec![false; learned.len().max(1)];
            learned.iter().filter_map(|&i| codes[i]).for_each(|code| {
                if code >= seen.len() {
                    seen.resize(code + 1, false);
                }
                seen[code] = true;
            });
            if asked.iter().any(|&i| codes[i].is_none_or(|code| !seen.get(code).copied().unwrap_or(false))) {
                return Err("level");
            }
        }
        let pick = |rows: &[usize], codes: &[Option<usize>]| rows.iter().map(|&i| codes[i].unwrap_or(0)).collect::<Vec<_>>();
        let input = FitRegressionInput {
            y: learned.iter().map(|&i| if self.classes == 0 { self.y[i] } else { 0.0 }).collect(),
            continuous: design.continuous.iter().map(|values| learned.iter().map(|&i| values[i]).collect()).collect(),
            categorical: design
                .codes
                .iter()
                .zip(&design.levels)
                .map(|(codes, &levels)| Categorical { levels: vec![String::new(); levels], codes: pick(learned, codes) })
                .collect(),
            terms: terms.to_vec(),
            weights: None,
            rows: vec![],
            selection: None,
            predict: Some(Predict {
                continuous: design.continuous.iter().map(|values| asked.iter().map(|&i| values[i]).collect()).collect(),
                categorical: design.codes.iter().map(|codes| pick(asked, codes)).collect(),
                rows: vec![],
                exposure: None,
            }),
            level: 0.95,
            effects: false,
            means: false,
            comparisons: false,
        };
        let (kept, answers) = if self.classes == 0 {
            let (kept, fits) = fits_at(&input).map_err(|error| why(&error))?;
            (kept, fits.into_iter().map(|fit| vec![fit]).collect::<Vec<_>>())
        } else {
            let codes: Vec<usize> = learned.iter().map(|&i| self.codes[i] as usize).collect();
            category_regression::chances_at(&input, &codes, self.classes).map_err(|error| why(&error))?
        };
        if answers.iter().flatten().any(|v| !v.is_finite()) { Err("settle") } else { Ok((kept, answers)) }
    }

    fn regression(&self, kind: &'static str, design: &Design, simpler: &[Candidate]) -> Candidate {
        let mut out = Candidate::new(kind);
        let terms = design.terms(kind);
        if design.columns(&terms) > MOST_COLUMNS {
            out.status = "columns";
            out.size = Some(design.columns(&terms));
            return out;
        }
        let same = |size: usize| {
            simpler.iter().find(|other| CANDIDATES[..REGRESSIONS].contains(&other.kind) && other.status == "ok" && other.size == Some(size))
        };
        if terms.is_empty() {
            out.status = "failed";
            out.failed.push(("flat", 0));
            return out;
        }
        let every: Vec<usize> = (0..self.n).collect();
        let asked: Vec<usize> = (0..self.table.rows()).filter(|&i| design.complete[i]).collect();
        match self.regress(design, &terms, &every, &asked) {
            Err(reason) => {
                out.status = "failed";
                out.failed.push((reason, 0));
                return out;
            }
            Ok((kept, answers)) => {
                out.size = Some(kept);
                if let Some(other) = same(kept) {
                    out.status = "same";
                    out.same = Some(other.kind);
                    return out;
                }
                out.own = vec![None; self.table.rows()];
                for (&row, answer) in asked.iter().zip(answers) {
                    out.own[row] = Some(answer);
                }
            }
        }
        out.held = vec![vec![]; self.n];
        for k in 0..self.folds as u32 {
            let learned: Vec<usize> = (0..self.n).filter(|&i| self.fold[i] != k).collect();
            let asked: Vec<usize> = self.judged.iter().copied().filter(|&i| self.fold[i] == k).collect();
            match self.regress(design, &terms, &learned, &asked) {
                Ok((_, answers)) => asked.iter().zip(answers).for_each(|(&row, answer)| out.held[row] = answer),
                Err(reason) => match out.failed.iter_mut().find(|(seen, _)| *seen == reason) {
                    Some((_, folds)) => *folds += 1,
                    None => out.failed.push((reason, 1)),
                },
            }
        }
        if !out.failed.is_empty() {
            out.status = "failed";
        }
        out
    }

    /// A row's loss: its squared error, −ln of its class's chance, or 1 when it is put in another class.
    fn loss(&self, candidate: &Candidate, row: usize, wrong: bool) -> f64 {
        let answer = &candidate.held[row];
        if self.classes == 0 {
            return (self.y[row] - answer[0]) * (self.y[row] - answer[0]);
        }
        let own = self.codes[row] as usize;
        if wrong {
            f64::from(u8::from(candidate.names.unwrap_or_else(|| largest(answer)) != own))
        } else {
            -answer[own].max(0.5 / self.judged.len() as f64).ln()
        }
    }

    /// How well answers for some rows did, numbers in units of 2^unit.
    fn accuracy(&self, rows: &[usize], answers: &[&[f64]], names: Option<usize>, power: i32) -> Value {
        if self.classes == 0 {
            let (y, fit): (Vec<f64>, Vec<f64>) = rows.iter().zip(answers).map(|(&row, a)| (self.y[row], a[0])).unzip();
            let fit = accuracy::numbers(&y, &fit);
            return json!({ "r2": finite(fit.r2), "rmse": finite(ldexp(fit.rmse, power)), "mae": finite(ldexp(fit.mae, power)) });
        }
        let own: Vec<f64> = rows.iter().zip(answers).map(|(&row, a)| a[self.codes[row] as usize]).collect();
        let wrong = rows.iter().zip(answers).filter(|(row, a)| names.unwrap_or_else(|| largest(a)) != self.codes[**row] as usize).count();
        json!({
            "wrong": wrong, "error": wrong as f64 / rows.len() as f64, "logLoss": accuracy::log_loss(&own),
            "auc": self.roc(rows, answers).map(|roc| roc.area),
        })
    }

    fn roc(&self, rows: &[usize], answers: &[&[f64]]) -> Option<accuracy::Roc> {
        if self.classes != 2 {
            return None;
        }
        let event: Vec<bool> = rows.iter().map(|&row| self.codes[row] == 1).collect();
        accuracy::roc(&event, &tied(answers.iter().map(|a| a[1]).collect()))
    }
}

/// The losses of a candidate less another's, row by row, and what they say.
struct Difference {
    /// The mean over the rows judged, its standard error and t; the p-value, and Holm's.
    mean: f64,
    se: f64,
    t: Option<f64>,
    p: f64,
    adjusted: f64,
    /// The folds in which the first did better.
    better: usize,
}

/// What a comparison asks: whether two models differ, two-sided and with Nadeau and Bengio's correction; or
/// whether the first beats guessing, one-sided and without it.
#[derive(Clone, Copy, PartialEq)]
enum Asks {
    Differ,
    Beats,
}

/// Who judges: the rows with their fold, and the rows that count as one, since a group's rows share their
/// luck.
struct Judges<'a> {
    rows: &'a [usize],
    fold: &'a [u32],
    folds: usize,
    groups: Option<&'a [u32]>,
}

impl Judges<'_> {
    /// The rows by group, or each on its own.
    fn units(&self) -> Vec<Vec<usize>> {
        let Some(groups) = self.groups else { return self.rows.iter().map(|&row| vec![row]).collect() };
        let mut out: Vec<Vec<usize>> = Vec::new();
        for &row in self.rows {
            let group = groups[row] as usize;
            if group >= out.len() {
                out.resize(group + 1, vec![]);
            }
            out[group].push(row);
        }
        out.retain(|rows| !rows.is_empty());
        out
    }

    fn of_fold(&self, fold: usize) -> impl Iterator<Item = usize> + '_ {
        self.rows.iter().copied().filter(move |&row| self.fold[row] as usize == fold)
    }

    /// The folds with a row judged.
    fn there(&self) -> usize {
        (0..self.folds).filter(|&k| self.of_fold(k).next().is_some()).count()
    }

    /// The paired t test of two candidates' losses, one for each row: t = d̄/SE(d̄) on a degree of freedom
    /// less than the rows, or than the groups, whose rows' departures are added up before they are squared.
    ///
    /// The models learned from nearly the same rows, so what one deal of the folds says of two of them is
    /// less sure than its rows alone make it: Nadeau and Bengio's factor for J folds judged of the K dealt,
    /// 1/J + 1/(K − 1) in place of 1/J, is 1 + J/(K − 1) on the variance of a mean of rows.
    ///
    /// No p-value is below what the units that differ could say were every one of them on the same side,
    /// 1/2ᵐ (twice that for two sides): the t test has no answer for differences all alike, and promises
    /// too much on a handful of them.
    fn differ(&self, first: &[f64], second: &[f64], alike: &dyn Fn(f64, f64) -> bool, asks: Asks) -> Difference {
        let d = |row: usize| if alike(first[row], second[row]) { 0.0 } else { first[row] - second[row] };
        let n = self.rows.len() as f64;
        let mean = fsum(self.rows.iter().map(|&row| d(row))) / n;
        let (off, apart): (Vec<f64>, usize) = if self.groups.is_none() {
            let apart = self.rows.iter().filter(|&&row| d(row) != 0.0).count();
            (self.rows.iter().map(|&row| d(row) - mean).collect(), apart)
        } else {
            let units = self.units();
            let apart = units.iter().filter(|rows| rows.iter().any(|&row| d(row) != 0.0)).count();
            (units.iter().map(|rows| fsum(rows.iter().map(|&row| d(row) - mean))).collect(), apart)
        };
        let of = off.len() as f64;
        let shared = if asks == Asks::Differ { self.there() as f64 / (self.folds as f64 - 1.0) } else { 0.0 };
        let se = ((1.0 + shared) * of / (of - 1.0) * fsum(off.iter().map(|v| v * v))).sqrt() / n;
        // Differences all alike leave only their rounding.
        let se = if se <= 1e-14 * mean.abs() { 0.0 } else { se };
        let t = (se > 0.0).then(|| mean / se);
        let either = match t {
            Some(t) => t_two_sided(t.abs(), of - 1.0).min(1.0),
            None => f64::from(u8::from(mean == 0.0)),
        };
        let floor = 0.5f64.powi(apart.min(5000) as i32);
        let p = match asks {
            Asks::Differ => either.max((2.0 * floor).min(1.0)),
            Asks::Beats if mean < 0.0 => (either / 2.0).max(floor),
            Asks::Beats => 1.0 - either / 2.0,
        };
        let better = (0..self.folds).filter(|&k| fsum(self.of_fold(k).map(d)) < 0.0).count();
        Difference { mean, se, t, p, adjusted: p, better }
    }
}

/// The candidates' losses, one for each row learned from, and the choice they lead to.
struct Losses<'a> {
    /// Empty for a candidate not judged.
    of: Vec<Vec<f64>>,
    /// The mean loss of a formula's chances as they are, for one that said something all but impossible
    /// happened: a chance below 1/(2n) counts as that, which must not be what makes it beat guessing.
    bare: Vec<Option<f64>>,
    alike: &'a dyn Fn(f64, f64) -> bool,
    alpha: f64,
}

/// What some judges say of the candidates.
struct Verdict {
    best: usize,
    of_best: Vec<Option<Difference>>,
    of_guess: Vec<Option<Difference>>,
    beats: Vec<bool>,
    told: Vec<bool>,
    suggested: Option<usize>,
}

impl Losses<'_> {
    fn ranked(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.of.len()).filter(|&c| !self.of[c].is_empty())
    }

    fn total(&self, c: usize, rows: &[usize]) -> f64 {
        fsum(rows.iter().map(|&row| self.of[c][row]))
    }

    fn judge(&self, judges: &Judges) -> Verdict {
        // The first of those with the least loss but for rounding is the simplest.
        let totals: Vec<(usize, f64)> = self.ranked().map(|c| (c, self.total(c, judges.rows))).collect();
        let low = totals.iter().map(|(_, total)| *total).fold(f64::INFINITY, f64::min);
        let best = totals.iter().find(|(_, total)| *total <= low * (1.0 + ALIKE)).map_or(0, |(c, _)| *c);
        let against = |other: usize, asks: Asks| {
            let mut out: Vec<Option<Difference>> = (0..self.of.len())
                .map(|c| (c != other && !self.of[c].is_empty()).then(|| judges.differ(&self.of[c], &self.of[other], self.alike, asks)))
                .collect();
            holm(&mut out);
            out
        };
        let (of_best, of_guess) = (against(best, Asks::Differ), against(0, Asks::Beats));
        let sure = |found: &[Option<Difference>], c: usize| found[c].as_ref().is_some_and(|d| d.adjusted < self.alpha);
        let guess = self.total(0, judges.rows) / judges.rows.len() as f64;
        let beats: Vec<bool> = (0..self.of.len()).map(|c| sure(&of_guess, c) && self.bare[c].is_none_or(|bare| bare < guess)).collect();
        let told: Vec<bool> = (0..self.of.len()).map(|c| sure(&of_best, c)).collect();
        // The simplest that did as well as the best as far as can be told, once something beats guessing: one
        // that beats guessing itself, or the best.
        let suggested = if beats.contains(&true) { self.ranked().find(|&c| c == best || (beats[c] && !told[c])) } else { None };
        Verdict { best, of_best, of_guess, beats, told, suggested }
    }
}

/// Holm's adjusted p-values.
fn holm(found: &mut [Option<Difference>]) {
    let mut order: Vec<usize> = (0..found.len()).filter(|&i| found[i].is_some()).collect();
    order.sort_by(|&a, &b| found[a].as_ref().map(|d| d.p).unwrap_or(1.0).total_cmp(&found[b].as_ref().map(|d| d.p).unwrap_or(1.0)));
    let m = order.len();
    let mut most = 0.0f64;
    for (place, i) in order.into_iter().enumerate() {
        if let Some(d) = &mut found[i] {
            most = most.max(((m - place) as f64 * d.p).min(1.0));
            d.adjusted = most;
        }
    }
}

/// About how many seconds the candidates take in the browser, for refusing what would take too long.
fn work(n: usize, predictors: usize, classes: usize, folds: usize, design: Option<&Design>, on: &dyn Fn(&str) -> bool) -> f64 {
    let (n, p, k) = (n as f64, predictors as f64, folds as f64);
    let outputs = if classes > 2 { classes as f64 } else { 1.0 };
    let mut total = 0.0;
    if let Some(design) = design {
        let fits = if classes == 0 { 1.0 } else { 2.0 + 2.0 * (classes as f64 - 1.0).powi(2) };
        for kind in CANDIDATES[..REGRESSIONS].iter().filter(|kind| on(kind)) {
            let columns = design.columns(&design.terms(kind));
            if columns <= MOST_COLUMNS {
                total += 3e-8 * (k + 1.0) * n * (columns * columns) as f64 * fits;
            }
        }
    }
    let trees = k * (k - 1.0) / 2.0 + k + 1.0;
    if on("tree") {
        total += 3e-7 * trees * n * p;
    }
    if on("forest") {
        total += 4.5e-8 * (k + 1.0) * n * random_forest::DEFAULT_TREES as f64 * (p + 10.0);
    }
    if on("boosting") {
        total += 4e-8 * trees * n * gradient_boosting::DEFAULT.0 as f64 * (p + 2.0) * outputs;
    }
    total
}

/// The most of it.
const MOST_WORK: f64 = 90.0;

/// The largest share of the rows left out of judging because no other fold has their level.
const MOST_ASIDE: f64 = 0.1;

/// The rows among the first n whose predictors are all another's to the last digit, when one of the
/// predictors is a number: parts of one batch look so, and must then be kept together.
pub(crate) fn repeated(table: &Table, n: usize) -> usize {
    if (0..table.predictors()).all(|j| matches!(table.column(j), Column::Levels { .. })) {
        return 0;
    }
    let key = |j: usize, row: usize| match table.column(j) {
        Column::Numbers(values) if values[row].is_nan() => u64::MAX,
        Column::Numbers(values) => (values[row] + 0.0).to_bits(),
        Column::Levels { codes, .. } => u64::from(codes[row]),
    };
    let compare = |a: &usize, b: &usize| {
        (0..table.predictors()).map(|j| key(j, *a).cmp(&key(j, *b))).find(|order| order.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
    };
    let mut rows: Vec<usize> = (0..n).collect();
    rows.sort_by(compare);
    rows.chunk_by(|a, b| compare(a, b).is_eq()).filter(|alike| alike.len() > 1).map(<[usize]>::len).sum()
}

pub fn model_comparison(input: &ComparisonInput) -> Result<Value, EngineError> {
    let p = input.predictors.len();
    if !(1..=MOST_PREDICTORS).contains(&p) {
        return Err(err(format!("Choose 1 to {MOST_PREDICTORS} predictors.")));
    }
    let given: Vec<bool> = match (&input.numbers, &input.classes) {
        (Some(numbers), None) => numbers.iter().map(Option::is_some).collect(),
        (None, Some(classes)) => classes.iter().map(Option::is_some).collect(),
        _ => return Err(err("Give the response as numbers or as classes.")),
    };
    let rows = given.len();
    let lengths = input.predictors.iter().map(|predictor| match predictor {
        Predictor::Numbers { values } => values.len(),
        Predictor::Levels { codes, .. } => codes.len(),
    });
    if lengths.chain(input.groups.iter().map(Vec::len)).any(|length| length != rows) {
        return Err(err("The columns differ in length."));
    }
    let classes = if input.classes.is_some() { input.class_count } else { 0 };
    if input.classes.is_some() && !(2..=MOST_CLASSES).contains(&classes) {
        return Err(err(format!("Choose a response with 2 to {MOST_CLASSES} classes.")));
    }
    if input.candidates.is_empty() || input.candidates.iter().any(|kind| !CANDIDATES.contains(&kind.as_str())) {
        return Err(err("Choose at least one kind of model to compare with guessing."));
    }
    let on = |kind: &str| input.candidates.iter().any(|other| other == kind);
    let wrong = match input.measure.as_str() {
        "loss" => false,
        "wrong" if classes > 0 => true,
        _ => return Err(err("Rank numbers by their error, and classes by the log loss or the share wrong.")),
    };
    if !(3..=20).contains(&input.folds) {
        return Err(err("Ask for 3 to 20 folds."));
    }
    if !(input.alpha > 0.0 && input.alpha < 0.5) {
        return Err(err("The level at which models are told apart must be above 0 and below 0.5."));
    }

    // The rows: with a response and a predictor, or every one of them while a regression is compared.
    let regressing = CANDIDATES[..REGRESSIONS].iter().any(|kind| on(kind));
    let has = |j: usize, i: usize| match &input.predictors[j] {
        Predictor::Numbers { values } => values[i].is_some(),
        Predictor::Levels { codes, .. } => codes[i].is_some(),
    };
    let some: Vec<bool> = (0..rows).map(|i| (0..p).any(|j| has(j, i))).collect();
    let whole: Vec<bool> = (0..rows).map(|i| (0..p).all(|j| has(j, i))).collect();
    let grouped = |i: usize| input.groups.as_ref().is_none_or(|groups| groups[i].is_some());
    let mut used: Vec<usize> = (0..rows).filter(|&i| given[i] && some[i] && grouped(i)).collect();
    let left_out = given.iter().filter(|g| **g).count() - used.len();
    let before = used.len();
    if regressing {
        used.retain(|&i| whole[i]);
    }
    let gaps = before - used.len();
    let n = used.len();
    if n < FEWEST_ROWS {
        return Err(err(if gaps > 0 {
            format!(
                "There are too few rows with every predictor, which a regression needs: {FEWEST_ROWS} or more are needed, and there are {n}. Leave the regressions out, or the predictors with gaps."
            )
        } else {
            format!("There are too few rows with a response and a predictor: {FEWEST_ROWS} or more are needed, and there are {n}.")
        }));
    }
    if n > MOST_ROWS {
        return Err(err(format!("Automated model comparison takes at most {MOST_ROWS} rows.")));
    }
    let open: Vec<usize> = (0..rows).filter(|&i| !given[i] && some[i]).collect();
    let predicted_of = open.len();
    let of_table: Vec<usize> = used.iter().chain(open.iter().take(MOST_NEW)).copied().collect();
    let table = Table::new(crate::decision_tree::columns(&input.predictors, &of_table)?);
    let empty = |j: usize| (0..n).all(|row| table.column(j).missing(row));
    if (0..p).any(empty) {
        return Err(err("A predictor has no values in the rows with a response."));
    }
    let varies = |j: usize| match table.column(j) {
        Column::Numbers(values) => values[1..n].iter().any(|v| v.to_bits() != values[0].to_bits() && *v != values[0]),
        Column::Levels { codes, .. } => codes[1..n].iter().any(|code| *code != codes[0]),
    };
    if !(0..p).any(varies) {
        return Err(err("No predictor changes from row to row, so none can tell anything."));
    }

    // The response.
    let (mut y, mut codes, mut counts, mut origin, mut power) = (vec![], vec![], vec![], 0.0, 0);
    if let Some(numbers) = &input.numbers {
        y = used.iter().map(|&i| numbers[i].unwrap_or(0.0)).collect();
        if y.iter().any(|v| !v.is_finite() || v.abs() > LARGEST) {
            return Err(err("Values past 1e300 in size cannot be used."));
        }
        origin = y[0];
        if y.iter().all(|v| *v == origin) {
            return Err(err("Every value of the response is the same, so there is nothing to predict."));
        }
        y.iter_mut().for_each(|v| *v -= origin);
        power = unit(y.iter().copied());
        y.iter_mut().for_each(|v| *v = ldexp(*v, -power));
        y.resize(of_table.len(), 0.0);
    }
    if let Some(classes_of) = &input.classes {
        codes = used.iter().map(|&i| classes_of[i].unwrap_or(0)).collect();
        if codes.iter().any(|&code| code as usize >= classes) {
            return Err(err("The response has a class that is not among its classes."));
        }
        counts = vec![0u32; classes];
        codes.iter().for_each(|&code| counts[code as usize] += 1);
        if counts.iter().any(|&c| c < 2) {
            return Err(err("Every class needs at least 2 rows with a response and the predictors."));
        }
        codes.resize(of_table.len(), 0);
    }

    // The folds.
    let groups: Option<Vec<u32>> =
        input.groups.as_ref().map(|groups| compact(used.iter().map(|&i| groups[i].unwrap_or(0)).collect::<Vec<_>>().into_iter()));
    let group_count = groups.as_ref().map(|groups| groups.iter().max().map_or(0, |&g| g as usize + 1));
    let units = group_count.unwrap_or(n);
    if units < input.folds {
        let what = if groups.is_some() { "groups" } else { "rows" };
        return Err(err(format!("There are {units} {what}, too few for {} folds.", input.folds)));
    }
    let design = regressing.then(|| Design::new(&table, n));
    if work(n, p, classes, input.folds, design.as_ref(), &on) > MOST_WORK {
        return Err(err(
            "Comparing these models would take too long here. Ask for fewer folds, use fewer rows or predictors, or leave out Gradient boosting, Random forest or the regressions with interactions.",
        ));
    }
    let mut rng = NumpyRandom::new(input.seed.into());
    let fold = folds::deal(n, input.folds, (classes > 0).then(|| &codes[..n]), groups.as_deref(), &mut rng);
    // The rows whose level no other fold has: a regression has no answer for them, so when they are few they
    // judge no model, and every model is still judged on the same rows.
    let unseen = design.as_ref().map(|design| design.unseen(&fold)).unwrap_or_default();
    let mut aside = vec![false; n];
    unseen.iter().flat_map(|(_, _, rows)| rows).for_each(|&row| aside[row] = true);
    let aside_of = aside.iter().filter(|a| **a).count();
    let judged_of: Vec<usize> = (0..n).filter(|&row| !aside[row]).collect();
    let set_aside = aside_of > 0
        && aside_of as f64 <= MOST_ASIDE * n as f64
        && (0..input.folds as u32).all(|k| judged_of.iter().filter(|&&row| fold[row] == k).count() > 1)
        && groups.as_ref().is_none_or(|groups| judged_of.iter().any(|&row| groups[row] != groups[judged_of[0]]));
    let judged = if set_aside { judged_of } else { (0..n).collect() };
    let repeats = if groups.is_none() { repeated(&table, n) } else { 0 };
    let study = Study { table, y, codes, classes, n, judged, groups, fold, folds: input.folds, seed: input.seed };

    // The candidates, from the simplest.
    let mut found = vec![study.guess()];
    if let Some(design) = &design {
        for kind in CANDIDATES[..REGRESSIONS].iter().filter(|kind| on(kind)) {
            let next = study.regression(kind, design, &found);
            found.push(next);
        }
    }
    if on("tree") {
        found.push(study.tree());
    }
    if on("forest") {
        found.push(study.forest());
    }
    if on("boosting") {
        found.push(study.boosted(&mut rng));
    }
    if classes == 0 {
        // What is left of an exact fit. The rows without a response come after the others.
        let settle = |answer: Option<&mut f64>, y: f64| {
            if let Some(v) = answer.filter(|v| (**v - y).abs() <= EXACT) {
                *v = y;
            }
        };
        for candidate in &mut found {
            candidate.held.iter_mut().zip(&study.y[..n]).for_each(|(answer, y)| settle(answer.first_mut(), *y));
            candidate.own.iter_mut().zip(&study.y[..n]).for_each(|(answer, y)| settle(answer.as_mut().and_then(|a| a.first_mut()), *y));
        }
    }

    // Each one's losses, and what they say.
    let judged = &study.judged;
    let m = judged.len() as f64;
    let least = 0.5 / m;
    let formula = |c: usize| CANDIDATES[..REGRESSIONS].contains(&found[c].kind) || found[c].kind == "boosting";
    // The rows a formula all but ruled out, and its mean loss with those chances as they are.
    let capped: Vec<Option<(usize, f64)>> = (0..found.len())
        .map(|c| {
            if classes == 0 || found[c].status != "ok" || !formula(c) {
                return None;
            }
            let own = |row: usize| found[c].held[row][study.codes[row] as usize];
            let rows = judged.iter().filter(|&&row| own(row) < least).count();
            (rows > 0).then(|| (rows, fsum(judged.iter().map(|&row| -own(row).max(f64::MIN_POSITIVE).ln())) / m))
        })
        .collect();
    let close = |a: f64, b: f64| {
        let room = if classes == 0 { ALIKE * (a + b) + 2.0 * EXACT * a.max(b).sqrt() } else { ALIKE * (1.0 + a + b) };
        (a - b).abs() <= room
    };
    let losses_by = |wrong: bool| Losses {
        of: found
            .iter()
            .map(|candidate| {
                if candidate.status != "ok" {
                    return vec![];
                }
                let mut each = vec![0.0; n];
                judged.iter().for_each(|&row| each[row] = study.loss(candidate, row, wrong));
                each
            })
            .collect(),
        bare: capped.iter().map(|capped| capped.filter(|_| !wrong).map(|(_, bare)| bare)).collect(),
        alike: &close,
        alpha: input.alpha,
    };
    let losses = losses_by(wrong);
    let every = Judges { rows: judged, fold: &study.fold, folds: study.folds, groups: study.groups.as_deref() };
    let units = every.units().len();
    let verdict = losses.judge(&every);
    let Verdict { best, suggested, .. } = verdict;
    // When no model's chances beat guessing's: the one this rule suggests by the classes they name, if any.
    let by_class = if classes > 0 && !wrong && suggested.is_none() { losses_by(true).judge(&every).suggested } else { None };
    let total = |c: usize| losses.total(c, judged);
    let mut order: Vec<usize> = losses.ranked().collect();
    order.sort_by(|&a, &b| total(a).total_cmp(&total(b)));
    if let Some(at) = order.iter().position(|&c| c == best) {
        order.remove(at);
        order.insert(0, best);
    }
    let by_fold: Vec<Vec<usize>> = (0..study.folds).map(|k| every.of_fold(k).collect()).collect();

    // The choice judged itself: each fold by the model this very rule suggests on the others.
    let picks: Vec<usize> = (0..study.folds)
        .map(|v| {
            let rows: Vec<usize> = judged.iter().copied().filter(|&row| study.fold[row] as usize != v).collect();
            losses.judge(&Judges { rows: &rows, ..every }).suggested.unwrap_or(0)
        })
        .collect();
    let mean = fsum(picks.iter().zip(&by_fold).map(|(&c, rows)| losses.total(c, rows))) / m;
    let as_loss = |loss: f64| if classes == 0 { finite(ldexp(loss.sqrt(), power)) } else { finite(loss) };

    let difference = |d: &Option<Difference>| {
        d.as_ref().map(|d| {
            // In squares of the response's units for a number.
            let scale = |v: f64| if classes == 0 { finite(ldexp(v, 2 * power)) } else { finite(v) };
            json!({ "mean": scale(d.mean), "se": scale(d.se), "t": d.t, "p": d.p, "adjusted": d.adjusted, "better": d.better })
        })
    };
    let candidates: Vec<Value> = found
        .iter()
        .enumerate()
        .map(|(c, candidate)| {
            let ok = candidate.status == "ok";
            let own: Option<Vec<&[f64]>> = ok.then(|| candidate.own[..n].iter().map(|a| a.as_deref().unwrap_or(&[])).collect());
            let held: Option<Vec<&[f64]>> = ok.then(|| judged.iter().map(|&row| candidate.held[row].as_slice()).collect());
            json!({
                "kind": candidate.kind,
                "status": candidate.status,
                "same": candidate.same,
                "failed": candidate.failed.iter().map(|(why, folds)| json!({ "why": why, "folds": folds })).collect::<Vec<_>>(),
                "size": candidate.size,
                "own": own.map(|own| study.accuracy(&(0..n).collect::<Vec<_>>(), &own, candidate.names, power)),
                "held": held.map(|held| study.accuracy(judged, &held, candidate.names, power)),
                "folds": ok.then(|| by_fold.iter().map(|rows| as_loss(losses.total(c, rows) / rows.len() as f64)).collect::<Vec<_>>()),
                "loss": ok.then(|| as_loss(total(c) / m)),
                "best": difference(&verdict.of_best[c]),
                "guess": difference(&verdict.of_guess[c]),
                "beats": ok.then(|| verdict.beats[c]),
                "told": ok.then(|| verdict.told[c]),
                "capped": capped[c].map(|(rows, bare)| json!({ "rows": rows, "loss": bare })),
            })
        })
        .collect();

    // The predictions of the one suggested, or of the best but guessing, on the rows it did not learn from.
    let shown = suggested.or_else(|| order.iter().copied().find(|&c| c != 0));
    let restore = |v: f64| origin + ldexp(v, power);
    let drawn = shown.map(|c| {
        let held: Vec<&[f64]> = judged.iter().map(|&row| found[c].held[row].as_slice()).collect();
        if classes == 0 {
            let numbers = input.numbers.as_ref().expect("numbers");
            let every = held.len().div_ceil(MOST_POINTS);
            let at: Vec<Value> = judged
                .iter()
                .zip(&held)
                .step_by(every)
                .map(|(&row, answer)| json!([used[row], numbers[used[row]], restore(answer[0])]))
                .collect();
            json!({ "of": c, "every": every, "at": at })
        } else {
            let put: Vec<u32> = held.iter().map(|a| largest(a) as u32).collect();
            let own: Vec<u32> = judged.iter().map(|&row| study.codes[row]).collect();
            let table = accuracy::confusion(&own, &put, classes);
            json!({ "of": c, "table": table.chunks(classes).collect::<Vec<_>>(), "roc": study.roc(judged, &held).map(curve) })
        }
    });

    // The rows with no response.
    let answer =
        |c: usize, row: usize| found[c].own[row].as_ref().map(|a| if classes == 0 { json!(finite(restore(a[0]))) } else { json!(a) });
    let predicted: Vec<Value> = (n..of_table.len())
        .map(|row| {
            json!({
                "row": of_table[row],
                "suggested": suggested.and_then(|c| answer(c, row)),
                "best": answer(best, row),
                "beyond": beyond(&study.table, n, row),
            })
        })
        .collect();
    Ok(json!({
        "n": n,
        "leftOut": left_out,
        "gaps": gaps,
        "counts": counts,
        "judged": judged.len(),
        "folds": by_fold.iter().map(Vec::len).collect::<Vec<_>>(),
        "groups": group_count,
        "units": units,
        "unseen": (!unseen.is_empty()).then(|| json!({
            "aside": set_aside, "rows": aside_of,
            "of": unseen.iter().map(|(j, level, rows)| json!({ "predictor": j, "level": level, "rows": rows.len() })).collect::<Vec<_>>(),
        })),
        "repeats": repeats,
        "candidates": candidates,
        "order": order,
        "best": best,
        "suggested": suggested,
        "byClass": by_class,
        "picked": { "loss": as_loss(mean), "picks": (0..found.len()).map(|c| picks.iter().filter(|&&d| d == c).count()).collect::<Vec<_>>() },
        "drawn": drawn,
        "predicted": predicted,
        "predictedOf": predicted_of,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use statlab_core::pymath::normal_inv_cdf;

    fn normal(rng: &mut NumpyRandom) -> f64 {
        normal_inv_cdf((rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64 + 1.0 / (1u64 << 54) as f64)
    }

    /// A line's out-of-fold squared errors, or with a slope of 0 the mean's.
    fn line(x: Option<&[f64]>, y: &[f64], fold: &[u32], folds: usize) -> Vec<f64> {
        let mut out = vec![0.0; y.len()];
        for k in 0..folds as u32 {
            let learned = || (0..y.len()).filter(|&i| fold[i] != k);
            let m = learned().count() as f64;
            let my = learned().map(|i| y[i]).sum::<f64>() / m;
            let (mx, slope) = x.map_or((0.0, 0.0), |x| {
                let mx = learned().map(|i| x[i]).sum::<f64>() / m;
                let sxy: f64 = learned().map(|i| (x[i] - mx) * (y[i] - my)).sum();
                let sxx: f64 = learned().map(|i| (x[i] - mx) * (x[i] - mx)).sum();
                (mx, sxy / sxx)
            });
            for i in (0..y.len()).filter(|&i| fold[i] == k) {
                out[i] = (y[i] - my - slope * (x.map_or(0.0, |x| x[i]) - mx)).powi(2);
            }
        }
        out
    }

    /// One data set: rows (in groups of 5 that share part of their predictors and their noise, if asked),
    /// folds and models, the response the sum of each model's own predictor by its slope, and noise.
    struct Setting {
        slopes: Vec<f64>,
        n: usize,
        folds: usize,
        noise: f64,
        groups: bool,
        heavy: bool,
    }

    fn setting(slopes: &[f64], n: usize, folds: usize) -> Setting {
        Setting { slopes: slopes.to_vec(), n, folds, noise: 1.0, groups: false, heavy: false }
    }

    /// The shares of data sets in which some line is told from the best, in which one is said to beat
    /// guessing, and in which the last is told from the first, all at 5%.
    fn said(of: &Setting, runs: usize) -> [f64; 3] {
        let mut rng = NumpyRandom::new(7);
        let mut said = [0u32; 3];
        let groups: Option<Vec<u32>> = of.groups.then(|| (0..of.n as u32).map(|i| i / 5).collect());
        for _ in 0..runs {
            let draw = |rng: &mut NumpyRandom| -> Vec<f64> {
                let shared: Vec<f64> = (0..of.n / 5 + 1).map(|_| normal(rng)).collect();
                (0..of.n).map(|i| if of.groups { 0.8 * shared[i / 5] + 0.6 * normal(rng) } else { normal(rng) }).collect()
            };
            let x: Vec<Vec<f64>> = of.slopes.iter().map(|_| draw(&mut rng)).collect();
            let noise = draw(&mut rng);
            let y: Vec<f64> = (0..of.n)
                .map(|i| {
                    let tail = if of.heavy { ((0..3).map(|_| normal(&mut rng).powi(2)).sum::<f64>() / 3.0).sqrt() } else { 1.0 };
                    x.iter().zip(&of.slopes).map(|(x, slope)| slope * x[i]).sum::<f64>() + of.noise * noise[i] / tail
                })
                .collect();
            let fold = folds::deal(of.n, of.folds, None, groups.as_deref(), &mut rng);
            let mut every = vec![line(None, &y, &fold, of.folds)];
            every.extend(x.iter().map(|x| line(Some(x), &y, &fold, of.folds)));
            let losses = Losses { bare: vec![None; every.len()], of: every, alike: &|a, b| a == b, alpha: 0.05 };
            let rows: Vec<usize> = (0..of.n).collect();
            let judges = Judges { rows: &rows, fold: &fold, folds: of.folds, groups: groups.as_deref() };
            let verdict = losses.judge(&judges);
            said[0] += u32::from(verdict.told[1..].contains(&true));
            said[1] += u32::from(verdict.beats.contains(&true));
            said[2] += u32::from(verdict.told[of.slopes.len()]);
        }
        said.map(|times| f64::from(times) / runs as f64)
    }

    #[test]
    fn equally_good_models_are_seldom_told_apart() {
        for (models, n, folds) in [(2, 30, 3), (2, 60, 10), (3, 100, 5), (6, 60, 3), (6, 100, 10)] {
            let [told, ..] = said(&setting(&vec![1.0; models], n, folds), 1000);
            assert!(told <= 0.05, "{models} models, {n} rows, {folds} folds: {told}");
        }
        let of = Setting { groups: true, heavy: true, ..setting(&[1.0; 3], 100, 5) };
        assert!(said(&of, 1000)[0] <= 0.05);
    }

    #[test]
    fn a_model_of_noise_seldom_beats_guessing() {
        for (models, n, folds) in [(1, 20, 3), (6, 30, 3), (6, 60, 5), (6, 60, 10), (3, 200, 10)] {
            let [_, beats, _] = said(&setting(&vec![0.0; models], n, folds), 1000);
            assert!(beats <= 0.05, "{models} models, {n} rows, {folds} folds: {beats}");
        }
        let of = Setting { groups: true, heavy: true, ..setting(&[0.0; 3], 100, 5) };
        assert!(said(&of, 1000)[1] <= 0.05);
    }

    /// A line that explains 78% of the spread beats guessing with 3 folds, and is told from one that misses
    /// by twice as much.
    #[test]
    fn a_plain_difference_is_found_with_few_folds() {
        for (n, folds) in [(100, 3), (200, 3), (100, 5)] {
            let [_, beats, _] = said(&setting(&[1.9], n, folds), 300);
            assert!(beats > 0.97, "{n} rows, {folds} folds: {beats}");
            let [.., told] = said(&setting(&[1.9, 0.0], n, folds), 300);
            assert!(told > 0.9, "{n} rows, {folds} folds: {told}");
        }
    }

    #[test]
    fn no_p_value_is_zero_for_want_of_a_spread() {
        let (rows, fold) = ((0..12).collect::<Vec<usize>>(), (0..12).map(|i| i % 3).collect::<Vec<u32>>());
        let judges = Judges { rows: &rows, fold: &fold, folds: 3, groups: None };
        let same = |a: f64, b: f64| a == b;
        let all = judges.differ(&[1.0; 12], &[2.0; 12], &same, Asks::Beats);
        assert_eq!((all.t, all.p, all.better), (None, 0.5f64.powi(12), 3));
        assert_eq!(judges.differ(&[1.0; 12], &[2.0; 12], &same, Asks::Differ).p, 0.5f64.powi(11));
        assert_eq!(judges.differ(&[1.0; 12], &[1.0; 12], &same, Asks::Differ).p, 1.0);
        // Three rows that differ, all on one side, cannot say more than 1 in 8.
        let few: Vec<f64> = (0..12).map(|i| f64::from(u8::from(i > 2))).collect();
        assert_eq!(judges.differ(&few, &[1.0; 12], &same, Asks::Beats).p, 0.125);
        // Four groups of three rows alike say what four rows would.
        let groups: Vec<u32> = (0..12).map(|i| i / 3).collect();
        let whole = Judges { groups: Some(&groups), ..judges };
        assert_eq!(whole.differ(&[1.0; 12], &[2.0; 12], &same, Asks::Beats).p, 0.0625);
    }

    /// The figures the documentation quotes:
    /// `cargo test -p statlab-engine --release simulated_at_length -- --ignored --nocapture`.
    #[test]
    #[ignore = "takes minutes"]
    fn simulated_at_length() {
        let mut most = [0.0f64; 2];
        for (groups, heavy) in [(false, false), (false, true), (true, false)] {
            for models in [2, 3, 6] {
                for n in [30, 60, 100, 300] {
                    for folds in [3, 5, 10] {
                        let of = |slope: f64| Setting { groups, heavy, ..setting(&vec![slope; models], n, folds) };
                        let (told, beats) = (said(&of(1.0), 2000)[0], said(&of(0.0), 2000)[1]);
                        println!(
                            "groups {groups}, heavy {heavy}, {models} models, {n} rows, {folds} folds: told {told:.4}, beats {beats:.4}"
                        );
                        most = [most[0].max(told), most[1].max(beats)];
                    }
                }
            }
        }
        println!("at most: told {:.4}, beats {:.4}", most[0], most[1]);
        for n in [30, 60, 100, 200] {
            for folds in [3, 5, 10] {
                let found = [0.5, 1.0, 1.9].map(|slope| said(&setting(&[slope, 0.0], n, folds), 2000));
                println!(
                    "{n} rows, {folds} folds: beats {:.3?}, told from guessing's equal {:.3?}",
                    found.map(|f| f[1]),
                    found.map(|f| f[2])
                );
            }
        }
    }
}
