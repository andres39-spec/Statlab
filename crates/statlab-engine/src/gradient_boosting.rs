//! Gradient boosting (P12): a prediction built as a sum of small trees, each fitted to what the ones
//! before it get wrong, for a number or for classes, with the number of trees chosen on rows the
//! model did not learn from and the accuracy judged on rows that had no say in that choice. The
//! method and its rules are `statlab_core::boosting`'s and the trees `statlab_core::trees`'s.
//!
//! **The rows that judge.** Everything is drawn from one NumPy generator started from the seed, in
//! this order:
//!
//! - *Folds* (K of them, classes dealt evenly, groups kept whole). For each fold v a model learns
//!   from the other folds, and the loss on v after each round is added up over the folds into the
//!   validation curve, whose least chooses the number of trees of the model kept. That least
//!   flatters: it was picked for being low. So for each pair of folds u < v a model learns from the
//!   rest, and the number of trees that predicts fold v is chosen by the losses on the other folds of
//!   the models that never saw v (nested cross-validation; the pairs serve both ways, so it takes K +
//!   K(K − 1)/2 fits). Fold v's predictions, and every accuracy given, come from the model without v
//!   at that number.
//! - *A share held out*: half of it judges and is drawn first, the rest chooses. One model learns
//!   from the rows left, its number of trees is the least of its loss on the rows that choose, and
//!   its accuracy that on the rows that judge.
//! - With the number of trees given, nothing is chosen: every fold's model, or the whole share,
//!   judges it.
//!
//! The model kept then learns from every row. Its importance, dependence and predictions are its own;
//! the permutation importance is worked on the rows that judge, with the models that judged them.
//!
//! **Numbers** are worked as (y − c)/2^k, c the first and 2^k the power of two next to the largest
//! departure, so values a billion off or near 1e±150 keep their digits.
//!
//! **What stands out.** The model beats the simple guess, and a predictor tells something, when the rows'
//! falls in loss are clear of chance: a one-sided t test at 2.5% on one less than the rows that judge, or
//! than the whole groups, whose rows share their luck; the predictors' p-values adjusted over all of them
//! by Holm's method. For classes a chance below 1/(2n) counts as 1/(2n), so that one row all but ruled out
//! does not decide alone; a model that would lose to the guess with its chances as they are does not beat it.
//!
//! **Whether two predictors work together** is not read from Friedman and Popescu's H alone, which is well
//! above 0 for sums of one-predictor effects too, since the trees' own errors do not add up. When the
//! largest H² is 0.05 or more, a second model of one-question trees, which can only add one-predictor
//! effects (Hastie, Tibshirani and Friedman, The Elements of Statistical Learning, 2nd ed., section 10.11), is judged on the same rows
//! with its own number of rounds: only when the full model does better are the two said to work together.
//!
//! **Class weights**: by "equal" priors each class weighs as much as any other, whatever its rows
//! (N/(K·N_k) a row), in the trees, the steps, the losses and the shares of wrong predictions.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::boosting::{self, Booster, Response, Settings, best_round, boost, chances, likeliest};
use statlab_core::numpy_random::NumpyRandom;
use statlab_core::pymath::ldexp;
use statlab_core::sum::fsum;
use statlab_core::trees::{Column, MAX_LEVELS, MISSING, Options, Table, Workspace, accuracy, folds, unit};

use crate::EngineError;
use crate::anova::t_two_sided;
use crate::model_comparison::repeated;

/// The most rows the command takes.
pub const MOST_ROWS: usize = 100_000;
/// The most predictors.
pub const MOST_PREDICTORS: usize = 50;
/// The most classes.
pub const MOST_CLASSES: usize = 10;
/// The most rounds of trees.
pub const MOST_TREES: usize = 5000;
/// The rows up to which cross-validation is taken when the choice is left to StatLab; past them, a
/// share is held out.
pub const FOLDS_UP_TO: usize = 2000;
/// The most work, in rows × predictors × levels of the trees × trees × models fitted: about a
/// minute natively, and two or three times that in WebAssembly.
pub const MOST_WORK: f64 = 6e9;
/// How many times each predictor's values are shuffled for its permutation importance.
pub const SHUFFLES: usize = 10;
/// The most rows the dependence is averaged over, evenly spaced when there are more.
const DEPENDENCE_ROWS: usize = 1000;
/// The predictors whose dependence is worked out, and whose pairs are compared.
const TOP: usize = 4;
/// The level, one-sided, at which a fall in loss is told from none.
const TOLD: f64 = 0.025;
/// The least H² at which a pair is asked whether it works together.
const JOINT: f64 = 0.05;
/// How many times the most rounds the model of one-question trees may take: each does less.
const STUMPS: usize = 3;
/// The most rows Friedman and Popescu's H is worked over.
const PAIR_ROWS: usize = 200;
/// A predictor of this many values or fewer is shown at each of them, one of more at 31 places.
const FEW_VALUES: usize = 12;

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Predictor {
    Numbers { values: Vec<Option<f64>> },
    Levels { codes: Vec<Option<u32>>, levels: usize },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Answers {
    Numbers {
        values: Vec<Option<f64>>,
    },
    /// The classes' names, in order, and each row's class by its place among them.
    Classes {
        codes: Vec<Option<u32>>,
        names: Vec<String>,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoostingInput {
    pub response: Answers,
    pub predictors: Vec<Predictor>,
    /// Rows of one group are kept in one fold.
    #[serde(default)]
    pub groups: Option<Vec<Option<u32>>>,
    /// The most rounds, or their number when it is not to be chosen.
    pub trees: usize,
    pub rate: f64,
    /// "depth" or "leaves", and how many.
    pub limit: String,
    pub size: u32,
    pub min_leaf: u32,
    /// The share of the rows each round learns from.
    pub sample: f64,
    /// How many predictors, drawn at random, each split tries.
    #[serde(default)]
    pub tries: Option<usize>,
    /// Whether the number of trees is chosen on rows not learned from.
    pub choose: bool,
    /// "auto", "folds", "held" (a share held out) or "none".
    pub validation: String,
    pub folds: usize,
    /// The share of the rows held out.
    pub held: f64,
    /// "data" (each class as often as it comes) or "equal".
    pub prior: String,
    pub seed: u64,
}

fn err(message: impl Into<String>) -> EngineError {
    EngineError::new(message)
}

/// The data every fit shares.
struct Study<'a> {
    table: Table,
    response: Response<'a>,
    /// The rows with a response, in order.
    rows: Vec<usize>,
    settings: Settings,
    /// Whether the number of rounds is chosen, or given.
    choose: bool,
}

/// A row judged: its place in the table, its scores and the scores of the simple guess.
struct Judged {
    row: usize,
    scores: Vec<f64>,
    guess: Vec<f64>,
}

/// The models that judge, each with the rows it judges and its number of rounds.
struct Judge {
    model: Booster,
    rows: Vec<usize>,
    rounds: usize,
}

/// What validation finds.
struct Validation {
    judges: Vec<Judge>,
    /// The number of rounds chosen for the model kept.
    chosen: usize,
    /// The mean loss after each round, on the rows learned from and on those held out.
    learned: Vec<f64>,
    held: Vec<f64>,
    /// The rows that judge, that choose and, in a share held out, that the model learned from.
    judging: usize,
    choosing: usize,
}

impl Study<'_> {
    fn classes(&self) -> usize {
        self.response.classes()
    }

    /// The weighted sum of the rows' losses at the scores of every row of the table.
    fn loss(&self, scores: &[f64], rows: &[usize]) -> f64 {
        let n = self.table.rows();
        if let Response::Numbers(y) = self.response {
            return rows.iter().map(|&row| (y[row] - scores[row]) * (y[row] - scores[row])).sum();
        }
        let mut own = vec![0.0; self.response.outputs()];
        rows.iter()
            .map(|&row| {
                for (k, score) in own.iter_mut().enumerate() {
                    *score = scores[k * n + row];
                }
                self.response.weight(row) * self.response.loss(&own, row)
            })
            .sum()
    }

    fn weight(&self, rows: &[usize]) -> f64 {
        rows.iter().map(|&row| self.response.weight(row)).sum()
    }

    /// Fits a model and adds each round's loss on some sets of rows to their curves.
    fn fit(&self, learn: &[usize], rng: &mut NumpyRandom, work: &mut Workspace, curves: &mut [(&[usize], &mut [f64])]) -> Booster {
        boost(&self.table, &self.response, learn, &self.settings, rng, work, |round, scores| {
            for (rows, curve) in curves.iter_mut() {
                curve[round] += self.loss(scores, rows);
            }
        })
    }

    fn by_folds(&self, fold: &[u32], count: usize, rng: &mut NumpyRandom, work: &mut Workspace) -> Validation {
        let rounds = self.settings.rounds;
        let part = |keep: &dyn Fn(u32) -> bool| -> Vec<usize> {
            self.rows.iter().zip(fold).filter(|&(_, &f)| keep(f)).map(|(&row, _)| row).collect()
        };
        let (mut learned, mut held) = (vec![0.0; rounds + 1], vec![0.0; rounds + 1]);
        let mut models = Vec::with_capacity(count);
        for v in 0..count as u32 {
            let (rest, out) = (part(&|f| f != v), part(&|f| f == v));
            models.push(self.fit(&rest, rng, work, &mut [(&rest, &mut learned), (&out, &mut held)]));
        }
        let mut each = vec![rounds; count];
        if self.choose {
            // The losses on every other fold of the models without fold v.
            let mut without = vec![vec![0.0; rounds + 1]; count];
            for v in 1..count {
                for u in 0..v {
                    let rest = part(&|f| f != u as u32 && f != v as u32);
                    let (in_u, in_v) = (part(&|f| f == u as u32), part(&|f| f == v as u32));
                    let (low, high) = without.split_at_mut(v);
                    self.fit(&rest, rng, work, &mut [(&in_u, &mut high[0]), (&in_v, &mut low[u])]);
                }
            }
            each = without.iter().map(|losses| best_round(losses)).collect();
        }
        let all = self.weight(&self.rows);
        let chosen = if self.choose { best_round(&held) } else { rounds };
        // Each row is learned from by all the models but one.
        learned.iter_mut().for_each(|loss| *loss /= all * (count - 1) as f64);
        held.iter_mut().for_each(|loss| *loss /= all);
        let judges = models
            .into_iter()
            .zip(each)
            .enumerate()
            .map(|(v, (model, rounds))| Judge { model, rounds, rows: part(&|f| f == v as u32) })
            .collect();
        Validation { judges, chosen, learned, held, judging: self.rows.len(), choosing: if self.choose { self.rows.len() } else { 0 } }
    }

    fn by_share(&self, of: &[Held], rng: &mut NumpyRandom, work: &mut Workspace) -> Validation {
        let rounds = self.settings.rounds;
        let part = |what: Held| -> Vec<usize> { self.rows.iter().zip(of).filter(|&(_, &h)| h == what).map(|(&row, _)| row).collect() };
        let (learn, judge, choose) = (part(Held::No), part(Held::Judges), part(Held::Chooses));
        let watched = if self.choose { &choose } else { &judge };
        let (mut learned, mut held) = (vec![0.0; rounds + 1], vec![0.0; rounds + 1]);
        let model = self.fit(&learn, rng, work, &mut [(&learn, &mut learned), (watched, &mut held)]);
        let (all_learned, all_held) = (self.weight(&learn), self.weight(watched));
        learned.iter_mut().for_each(|loss| *loss /= all_learned);
        held.iter_mut().for_each(|loss| *loss /= all_held);
        let chosen = if self.choose { best_round(&held) } else { rounds };
        let (judging, choosing) = (judge.len(), choose.len());
        Validation { judges: vec![Judge { model, rounds: chosen, rows: judge }], chosen, learned, held, judging, choosing }
    }

    /// A row's loss as the accuracy counts it: a chance below 1/(2n) counts as that.
    fn judged_loss(&self, scores: &[f64], row: usize, n: usize) -> f64 {
        let loss = self.response.loss(scores, row);
        if self.classes() > 0 { loss.min((2.0 * n as f64).ln()) } else { loss }
    }

    /// The accuracy of the rows' scores: numbers in the working units, or classes, one of them named for
    /// every row if given.
    fn accuracy(&self, rows: &[(usize, &[f64])], names: Option<u32>) -> Value {
        match self.response {
            Response::Numbers(y) => {
                let (y, fit): (Vec<f64>, Vec<f64>) = rows.iter().map(|&(row, scores)| (y[row], scores[0])).unzip();
                let fit = accuracy::numbers(&y, &fit);
                json!({ "r2": fit.r2, "rmse": fit.rmse, "mae": fit.mae })
            }
            Response::Classes { y, weight } => {
                let n = rows.len();
                let truth: Vec<u32> = rows.iter().map(|&(row, _)| y[row]).collect();
                let predicted: Vec<u32> = rows.iter().map(|&(_, scores)| names.unwrap_or_else(|| likeliest(scores) as u32)).collect();
                let all = fsum(rows.iter().map(|&(row, _)| self.response.weight(row)));
                let wrong = fsum(truth.iter().zip(&predicted).filter(|(a, b)| a != b).map(|(&a, _)| weight[a as usize]));
                let loss = fsum(rows.iter().map(|&(row, scores)| self.response.weight(row) * self.judged_loss(scores, row, n)));
                let area = (weight.len() == 2).then(|| {
                    let event: Vec<bool> = truth.iter().map(|&k| k == 1).collect();
                    accuracy::roc(&event, &tied(rows.iter().map(|(_, scores)| scores[0]).collect()))
                });
                let table = accuracy::confusion(&truth, &predicted, weight.len());
                json!({
                    "wrong": wrong / all, "logLoss": loss / all, "area": area.flatten().map(|roc| roc.area),
                    "table": table.chunks(weight.len()).collect::<Vec<_>>(),
                })
            }
        }
    }

    /// The class with the most weight among some rows, the first of those alike: what guessing names in all
    /// of them. Named without each fold it would be that fold's rarer one whenever the classes are nearly
    /// even, and guessing would lose for it.
    fn commonest(&self, rows: &[usize]) -> Option<u32> {
        let Response::Classes { y, weight } = self.response else { return None };
        let mut of = vec![0.0; weight.len()];
        rows.iter().for_each(|&row| of[y[row] as usize] += weight[y[row] as usize]);
        let most = of.iter().copied().fold(0.0, f64::max);
        of.iter().position(|&w| w >= most * (1.0 - 1e-9)).map(|k| k as u32)
    }

    /// The weighted mean of the rows' falls in loss and what it says of them, whole groups varying
    /// together. A fall within 1e-12, where losses are of size 1, is rounding and counts as none.
    fn mean_fall(&self, falls: &[(usize, f64)], groups: Option<&[u32]>) -> Fall {
        let n = falls.len() as f64;
        let all = fsum(falls.iter().map(|&(row, _)| self.response.weight(row)));
        let weighed: Vec<f64> =
            falls.iter().map(|&(row, fall)| (if fall.abs() <= 1e-12 { 0.0 } else { fall }) * self.response.weight(row) * n / all).collect();
        let mean = fsum(weighed.iter().copied()) / n;
        let off: Vec<f64> = match groups {
            None => weighed.iter().map(|d| d - mean).collect(),
            Some(groups) => {
                let mut own: Vec<Vec<f64>> = vec![vec![]; groups.iter().max().map_or(0, |&g| g as usize + 1)];
                falls.iter().zip(&weighed).for_each(|(&(row, _), d)| own[groups[row] as usize].push(d - mean));
                own.into_iter().filter(|off| !off.is_empty()).map(fsum).collect()
            }
        };
        let units = off.len() as f64;
        let error = if units > 1.0 { (units / (units - 1.0) * fsum(off.iter().map(|v| v * v))).sqrt() / n } else { f64::NAN };
        let p = if !(mean > 0.0 && units > 1.0) {
            1.0
        } else if error > 1e-14 * mean {
            t_two_sided(mean / error, units - 1.0) / 2.0
        } else {
            0.5f64.powi(off.len().min(1000) as i32)
        };
        Fall { mean, error, p }
    }
}

/// A mean fall in loss, its standard error and the one-sided p-value that there is none.
struct Fall {
    mean: f64,
    error: f64,
    p: f64,
}

impl Fall {
    fn ratio(&self) -> Option<f64> {
        (self.error > 0.0).then(|| self.mean / self.error)
    }
}

/// How the rows were dealt to learn and to judge.
enum Dealt {
    Folds(Vec<u32>),
    Share(Vec<Held>),
}

#[derive(Clone, Copy, PartialEq)]
enum Held {
    No,
    Judges,
    Chooses,
}

/// The scores with those within 1e-12 of one another made the same: sums that would be equal without
/// rounding count as ties.
pub(crate) fn tied(mut scores: Vec<f64>) -> Vec<f64> {
    let mut order: Vec<usize> = (0..scores.len()).collect();
    order.sort_by(|&a, &b| scores[a].total_cmp(&scores[b]));
    for pair in order.windows(2) {
        if scores[pair[1]] - scores[pair[0]] <= 1e-12 {
            scores[pair[1]] = scores[pair[0]];
        }
    }
    scores
}

/// The codes numbered from 0 in their order, without gaps.
pub(crate) fn compact(codes: impl Iterator<Item = u32> + Clone) -> Vec<u32> {
    let mut seen: Vec<u32> = codes.clone().collect();
    seen.sort_unstable();
    seen.dedup();
    codes.map(|code| seen.binary_search(&code).unwrap_or(0) as u32).collect()
}

/// The rows held out: those that judge first, then those that choose from the rest.
fn hold(
    n: usize,
    share: f64,
    choose: bool,
    classes: Option<&[u32]>,
    groups: Option<&[u32]>,
    rng: &mut NumpyRandom,
) -> Result<Vec<Held>, EngineError> {
    let parts = 2 + usize::from(choose);
    if let Some(groups) = groups
        && groups.iter().max().map_or(0, |&g| g as usize + 1) < parts
    {
        return Err(err(format!("Holding a share of the rows out needs at least {parts} groups.")));
    }
    let out = ((share * n as f64 + 0.5).floor() as usize).clamp(parts - 1, n - 1);
    let judging = if choose { (out / 2).max(1) } else { out };
    let mut held: Vec<Held> =
        folds::hold_out(n, judging, classes, groups, rng).into_iter().map(|h| if h { Held::Judges } else { Held::No }).collect();
    if choose {
        let rest: Vec<usize> = (0..n).filter(|&i| held[i] == Held::No).collect();
        let classes = classes.map(|codes| rest.iter().map(|&i| codes[i]).collect::<Vec<_>>());
        let groups = groups.map(|codes| compact(rest.iter().map(|&i| codes[i])));
        let chosen = folds::hold_out(rest.len(), out - judging, classes.as_deref(), groups.as_deref(), rng);
        for (&i, chooses) in rest.iter().zip(chosen) {
            if chooses {
                held[i] = Held::Chooses;
            }
        }
    }
    Ok(held)
}

fn check(input: &BoostingInput, rows: usize) -> Result<(), EngineError> {
    if input.predictors.is_empty() || input.predictors.len() > MOST_PREDICTORS {
        return Err(err(format!("Choose 1 to {MOST_PREDICTORS} predictors.")));
    }
    if rows > MOST_ROWS {
        return Err(err(format!("Gradient boosting takes at most {MOST_ROWS} rows.")));
    }
    if input.predictors.iter().any(|p| matches!(p, Predictor::Levels { levels, .. } if *levels > MAX_LEVELS)) {
        return Err(err(format!("A categorical predictor may have at most {MAX_LEVELS} levels.")));
    }
    if !(1..=MOST_TREES).contains(&input.trees) {
        return Err(err(format!("Ask for 1 to {MOST_TREES} trees.")));
    }
    if !(input.rate >= 0.001 && input.rate <= 1.0) {
        return Err(err("The learning rate must be between 0.001 and 1."));
    }
    let most = match input.limit.as_str() {
        "depth" => 1..=10,
        "leaves" => 2..=64,
        _ => return Err(err("Limit each tree by its depth or by its leaves.")),
    };
    if !most.contains(&input.size) {
        return Err(err("Trees may be 1 to 10 questions deep, or have 2 to 64 leaves."));
    }
    if input.min_leaf == 0 {
        return Err(err("A leaf needs at least 1 row."));
    }
    if !(input.sample >= 0.1 && input.sample <= 1.0) {
        return Err(err("The share of the rows each tree learns from must be between 0.1 and 1."));
    }
    if input.tries.is_some_and(|tries| tries == 0 || tries > input.predictors.len()) {
        return Err(err("Each split may try 1 predictor up to all of them."));
    }
    if !(input.held >= 0.05 && input.held <= 0.8) {
        return Err(err("The share of the rows held out must be between 0.05 and 0.8."));
    }
    if !matches!(input.validation.as_str(), "auto" | "folds" | "held" | "none") || !matches!(input.prior.as_str(), "data" | "equal") {
        return Err(err("The settings are not ones this command takes."));
    }
    if input.choose && input.validation == "none" {
        return Err(err("Choosing the number of trees needs rows that were not learned from: cross-validate or hold a share out."));
    }
    Ok(())
}

/// Each predictor as the grower takes it, for the rows of the table.
fn columns(input: &BoostingInput, rows: &[usize]) -> Result<Vec<Column>, EngineError> {
    let mut out = Vec::new();
    for predictor in &input.predictors {
        out.push(match predictor {
            Predictor::Numbers { values } => {
                let values: Vec<f64> = rows.iter().map(|&i| values.get(i).copied().flatten().unwrap_or(f64::NAN)).collect();
                if values.iter().any(|v| v.abs() > 1e300) {
                    return Err(err("A value is too large to analyze."));
                }
                Column::Numbers(values)
            }
            Predictor::Levels { codes, levels } => {
                let codes: Vec<u32> = rows.iter().map(|&i| codes.get(i).copied().flatten().unwrap_or(MISSING)).collect();
                if codes.iter().any(|&code| code != MISSING && code as usize >= *levels) {
                    return Err(err("A level is not among its predictor's."));
                }
                Column::Levels { codes, levels: *levels }
            }
        });
    }
    Ok(out)
}

pub fn gradient_boosting(input: &BoostingInput) -> Result<Value, EngineError> {
    let answered: Vec<bool> = match &input.response {
        Answers::Numbers { values } => values.iter().map(Option::is_some).collect(),
        Answers::Classes { codes, .. } => codes.iter().map(Option::is_some).collect(),
    };
    let length = input.predictors.iter().map(|p| match p {
        Predictor::Numbers { values } => values.len(),
        Predictor::Levels { codes, .. } => codes.len(),
    });
    let given = length.chain([answered.len()]).max().unwrap_or(0);
    check(input, given)?;
    // The rows with a predictor at least: with a response they are learned from, without one predicted.
    let some_predictor = |i: usize| {
        input.predictors.iter().any(|p| match p {
            Predictor::Numbers { values } => values.get(i).is_some_and(Option::is_some),
            Predictor::Levels { codes, .. } => codes.get(i).is_some_and(Option::is_some),
        })
    };
    let has_answer = |i: usize| answered.get(i).copied().unwrap_or(false);
    let group_of = |i: usize| input.groups.as_ref().map(|groups| groups.get(i).copied().flatten());
    let used: Vec<usize> = (0..given).filter(|&i| has_answer(i) && some_predictor(i) && group_of(i) != Some(None)).collect();
    let open: Vec<usize> = (0..given).filter(|&i| !has_answer(i) && some_predictor(i)).collect();
    let left_out = (0..given).filter(|&i| has_answer(i)).count() - used.len();
    let n = used.len();
    if n < 10 {
        return Err(err(format!("Gradient boosting needs at least 10 rows with a response and a predictor: there are {n}.")));
    }
    // One table: the rows learned from, then those to predict.
    let of_table: Vec<usize> = used.iter().chain(&open).copied().collect();
    let table = Table::new(columns(input, &of_table)?);
    let varies = |p: usize| match table.column(p) {
        Column::Numbers(values) => values[1..n].iter().any(|v| *v != values[0] && !(v.is_nan() && values[0].is_nan())),
        Column::Levels { codes, .. } => codes[1..n].iter().any(|code| *code != codes[0]),
    };
    if !(0..table.predictors()).any(varies) {
        return Err(err("No predictor changes from row to row, so none can tell anything."));
    }

    // The response, in units of size 1 when it is a number.
    let (mut numbers, mut codes, mut weight, mut counts) = (vec![], vec![], vec![], vec![]);
    let (mut centre, mut power) = (0.0, 0);
    let mut names: &[String] = &[];
    match &input.response {
        Answers::Numbers { values } => {
            let y: Vec<f64> = used.iter().map(|&i| values[i].unwrap_or(f64::NAN)).collect();
            centre = y[0];
            let off: Vec<f64> = y.iter().map(|v| v - centre).collect();
            if y.iter().any(|v| v.abs() > 1e300) || off.iter().any(|v| !v.is_finite()) {
                return Err(err("A value is too large to analyze."));
            }
            if off.iter().all(|&v| v == 0.0) {
                return Err(err("The response is the same in every row, so there is nothing to predict."));
            }
            power = unit(off.iter().copied());
            numbers = off.iter().map(|&v| ldexp(v, -power)).collect();
            numbers.resize(of_table.len(), 0.0);
        }
        Answers::Classes { codes: given, names: all } => {
            let k = all.len();
            if !(2..=MOST_CLASSES).contains(&k) {
                return Err(err(format!("The response must have 2 to {MOST_CLASSES} classes.")));
            }
            names = all;
            codes = used.iter().map(|&i| given[i].unwrap_or(0)).collect();
            if codes.iter().any(|&code| code as usize >= k) {
                return Err(err("A class is not among the response's."));
            }
            counts = vec![0u32; k];
            for &code in &codes {
                counts[code as usize] += 1;
            }
            if let Some(few) = counts.iter().position(|&c| c < 2) {
                return Err(err(format!("Each class needs at least 2 rows: {} has {}.", all[few], counts[few])));
            }
            weight = match input.prior.as_str() {
                "equal" => counts.iter().map(|&c| n as f64 / (k as f64 * f64::from(c))).collect(),
                _ => vec![1.0; k],
            };
            codes.resize(of_table.len(), 0);
        }
    }
    let response = if names.is_empty() { Response::Numbers(&numbers) } else { Response::Classes { y: &codes, weight: &weight } };
    let k = response.classes();

    let kind = match input.validation.as_str() {
        "auto" if n <= FOLDS_UP_TO => "folds",
        "auto" => "held",
        kind => kind,
    };
    let least = if input.choose { 3 } else { 2 };
    if kind == "folds" && !(least..=20).contains(&input.folds) {
        return Err(err(if input.choose { "Ask for 3 to 20 folds." } else { "Ask for 2 to 20 folds." }));
    }
    let groups: Option<Vec<u32>> =
        input.groups.as_ref().map(|groups| compact(used.iter().map(|&i| groups[i].unwrap_or(0)).collect::<Vec<_>>().into_iter()));
    if kind == "folds" {
        if let Some(groups) = &groups {
            let there = groups.iter().max().map_or(0, |&g| g as usize + 1);
            if there < input.folds {
                return Err(err(format!("{} folds need at least as many groups: there are {there}.", input.folds)));
            }
        } else if n < input.folds {
            return Err(err(format!("{} folds need at least as many rows: there are {n}.", input.folds)));
        }
    }
    let fits = match (kind, input.choose) {
        ("folds", true) => input.folds + input.folds * (input.folds - 1) / 2 + 1,
        ("folds", false) => input.folds + 1,
        ("held", _) => 2,
        _ => 1,
    };
    let levels = if input.limit == "depth" { input.size } else { 32 - (input.size - 1).leading_zeros() + 1 };
    let work = [n + open.len(), table.predictors() + 2, levels as usize + 1, input.trees, response.outputs(), fits];
    if work.iter().map(|&v| v as f64).product::<f64>() > MOST_WORK {
        return Err(err(
            "This is too much work for one run: ask for fewer trees, fewer folds or smaller trees, or hold a share of the rows out instead of cross-validating.",
        ));
    }

    let mut limits = Options { min_leaf: input.min_leaf, tries: input.tries, ..Options::default() };
    if input.limit == "depth" {
        limits.max_depth = input.size;
    } else {
        limits.max_leaves = Some(input.size);
    }
    let mut study = Study {
        table,
        response,
        rows: (0..n).collect(),
        settings: Settings { rounds: input.trees, rate: input.rate, share: input.sample, tree: limits },
        choose: input.choose,
    };
    let mut rng = NumpyRandom::new(u128::from(input.seed));
    let mut room = Workspace::default();
    let stratify = (k > 0).then_some(&codes[..codes.len().min(n)]);
    let dealt = match kind {
        "folds" => Some(Dealt::Folds(folds::deal(n, input.folds, stratify, groups.as_deref(), &mut rng))),
        "held" => Some(Dealt::Share(hold(n, input.held, input.choose, stratify, groups.as_deref(), &mut rng)?)),
        _ => None,
    };
    let validate = |study: &Study, rng: &mut NumpyRandom, room: &mut Workspace| match &dealt {
        Some(Dealt::Folds(fold)) => Some(study.by_folds(fold, input.folds, rng, room)),
        Some(Dealt::Share(held)) => Some(study.by_share(held, rng, room)),
        None => None,
    };
    let validation = validate(&study, &mut rng, &mut room);

    let scale = |v: f64| ldexp(v, power);
    let shown = |scores: &[f64]| if k == 0 { json!(centre + scale(scores[0])) } else { json!(chances(scores)) };
    let scaled = |mut accuracy: Value| {
        if k == 0 {
            for key in ["rmse", "mae"] {
                accuracy[key] = json!(accuracy[key].as_f64().map(scale));
            }
        }
        accuracy
    };
    // A mean squared error as its root, in the response's units; a log loss as it is.
    let as_loss = |loss: f64| if k == 0 { scale(loss.max(0.0).sqrt()) } else { loss };

    // The rows that judge, and each predictor's importance on them.
    let mut judged: Vec<Judged> = Vec::new();
    let mut shuffled: Vec<Value> = Vec::new();
    if let Some(validation) = &validation {
        let judging = validation.judging;
        let mut falls: Vec<Vec<(usize, f64)>> = vec![Vec::with_capacity(judging); study.table.predictors()];
        for judge in &validation.judges {
            let m = judge.rows.len();
            let scores: Vec<Vec<f64>> = judge.rows.iter().map(|&row| judge.model.scores(&study.table, row, judge.rounds)).collect();
            for (predictor, falls) in falls.iter_mut().enumerate() {
                let mut fall = vec![0.0; m];
                for _ in 0..SHUFFLES {
                    let from: Vec<usize> = folds::permutation(m, &mut rng).into_iter().map(|i| judge.rows[i]).collect();
                    let change = judge.model.swapped(&study.table, &judge.rows, predictor, &from, judge.rounds);
                    for (i, &row) in judge.rows.iter().enumerate() {
                        let moved: Vec<f64> = scores[i].iter().enumerate().map(|(o, s)| s + change[o * m + i]).collect();
                        if moved != scores[i] {
                            fall[i] += study.judged_loss(&moved, row, judging) - study.judged_loss(&scores[i], row, judging);
                        }
                    }
                }
                falls.extend(judge.rows.iter().zip(fall).map(|(&row, fall)| (row, fall / SHUFFLES as f64)));
            }
            judged.extend(judge.rows.iter().zip(scores).map(|(&row, scores)| Judged { row, scores, guess: judge.model.start.clone() }));
        }
        judged.sort_by_key(|judged| judged.row);
        let base = fsum(judged.iter().map(|j| study.response.weight(j.row) * study.judged_loss(&j.scores, j.row, judging)))
            / fsum(judged.iter().map(|j| study.response.weight(j.row)));
        let falls: Vec<Fall> = falls.iter().map(|falls| study.mean_fall(falls, groups.as_deref())).collect();
        // Holm's method: the luckiest of several that tell nothing passes on its own too often.
        let mut order: Vec<usize> = (0..falls.len()).collect();
        order.sort_by(|&a, &b| falls[a].p.total_cmp(&falls[b].p).then(a.cmp(&b)));
        let mut tells = vec![false; falls.len()];
        let standing = |&(at, &j): &(usize, &usize)| falls[j].p * ((falls.len() - at) as f64) < TOLD;
        order.iter().enumerate().take_while(standing).for_each(|(_, &j)| tells[j] = true);
        for (fall, tells) in falls.iter().zip(tells) {
            // In squares of the units for a number; the loss with the predictor shuffled in its units.
            shuffled.push(json!({
                "loss": as_loss(base + fall.mean), "ratio": fall.ratio(), "tells": tells, "alone": fall.p < TOLD,
            }));
        }
    }

    // The model kept, from every row.
    let chosen = validation.as_ref().map_or(input.trees, |v| v.chosen);
    study.settings.rounds = chosen;
    let rows = study.rows.clone();
    let model = study.fit(&rows, &mut rng, &mut room, &mut []);
    let own: Vec<Vec<f64>> = (0..of_table.len()).map(|row| model.scores(&study.table, row, chosen)).collect();
    let own_accuracy = scaled(study.accuracy(&(0..n).map(|row| (row, &own[row][..])).collect::<Vec<_>>(), None));

    let mut beats = false;
    let held_accuracy = (!judged.is_empty()).then(|| {
        let m = judged.len();
        let of = |scores: fn(&Judged) -> &[f64]| judged.iter().map(|j| (j.row, scores(j))).collect::<Vec<_>>();
        let mean = |loss: &dyn Fn(&Judged) -> f64| {
            fsum(judged.iter().map(|j| study.response.weight(j.row) * loss(j))) / fsum(judged.iter().map(|j| study.response.weight(j.row)))
        };
        let falls: Vec<(usize, f64)> =
            judged.iter().map(|j| (j.row, study.judged_loss(&j.guess, j.row, m) - study.judged_loss(&j.scores, j.row, m))).collect();
        let fall = study.mean_fall(&falls, groups.as_deref());
        // The rows it all but ruled out, and its loss with their chances as they are.
        let ruled = judged.iter().filter(|j| k > 0 && study.response.loss(&j.scores, j.row) > (2.0 * m as f64).ln()).count();
        let bare = mean(&|j| study.response.loss(&j.scores, j.row));
        beats = fall.p < TOLD && (ruled == 0 || bare < mean(&|j| study.judged_loss(&j.guess, j.row, m)));
        let every: Vec<usize> = judged.iter().map(|j| j.row).collect();
        json!({
            "model": scaled(study.accuracy(&of(|j| &j.scores), None)),
            "guess": scaled(study.accuracy(&of(|j| &j.guess), study.commonest(&every))),
            "ratio": fall.ratio(),
            "p": fall.p,
            "beats": beats,
            "capped": (ruled > 0).then(|| json!({ "rows": ruled, "loss": bare })),
            "rows": judged.iter().map(|j| used[j.row]).collect::<Vec<_>>(),
            "fits": judged.iter().map(|j| shown(&j.scores)).collect::<Vec<_>>(),
        })
    });

    let importance = model.importance(study.table.predictors(), chosen);
    let top = importance.iter().copied().fold(0.0, f64::max);
    let relative: Vec<f64> = importance.iter().map(|gain| if top > 0.0 { 100.0 * gain / top } else { 0.0 }).collect();
    let (dependence, mut pair) =
        depend(&study, &model, chosen, &relative, &|scores| if k == 0 { vec![centre + scale(scores[0])] } else { chances(scores) }, scale);

    // Whether the pairs earn their keep: the same rows judged by trees of one question, which can only add
    // up what each predictor does alone.
    let largest = pair.as_ref().map_or(0.0, |pair| {
        let each = pair["pairs"].as_array().into_iter().flatten();
        let most = each.max_by(|a, b| a["size"].as_f64().unwrap_or(0.0).total_cmp(&b["size"].as_f64().unwrap_or(0.0)));
        most.and_then(|pair| pair["share"].as_f64()).unwrap_or(0.0)
    });
    let rounds = (STUMPS * input.trees).min(MOST_TREES);
    let more = [n, study.table.predictors() + 2, 2, rounds, fits].iter().map(|&v| v as f64).product::<f64>();
    let spent = work.iter().map(|&v| v as f64).product::<f64>();
    if let Some(pair) = pair.as_mut().filter(|_| beats && input.choose && largest >= JOINT && spent + more <= MOST_WORK) {
        study.settings.rounds = rounds;
        study.settings.tree = Options { max_depth: 1, max_leaves: None, ..study.settings.tree };
        if let Some(stumps) = validate(&study, &mut rng, &mut room) {
            let mut alone = vec![0.0; n];
            for judge in &stumps.judges {
                for &row in &judge.rows {
                    alone[row] = study.judged_loss(&judge.model.scores(&study.table, row, judge.rounds), row, judged.len());
                }
            }
            let falls: Vec<(usize, f64)> =
                judged.iter().map(|j| (j.row, alone[j.row] - study.judged_loss(&j.scores, j.row, judged.len()))).collect();
            let fall = study.mean_fall(&falls, groups.as_deref());
            let all = fsum(judged.iter().map(|j| study.response.weight(j.row)));
            let loss = fsum(judged.iter().map(|j| study.response.weight(j.row) * alone[j.row])) / all;
            // One still falling at its last round was cut short, and says nothing.
            let settled = stumps.judges.iter().all(|judge| judge.rounds < rounds);
            pair["alone"] = json!({
                "trees": stumps.chosen, "loss": as_loss(loss), "ratio": fall.ratio(), "p": fall.p, "together": settled && fall.p < TOLD,
            });
        }
    }

    let predicted: Vec<Value> = open
        .iter()
        .enumerate()
        .map(|(i, &row)| json!({ "row": row, "fit": shown(&own[n + i]), "beyond": beyond(&study.table, n, n + i) }))
        .collect();
    let judge_roc = |pairs: Vec<(usize, f64)>| {
        let event: Vec<bool> = pairs.iter().map(|&(row, _)| codes[row] == 1).collect();
        accuracy::roc(&event, &tied(pairs.iter().map(|&(_, score)| score).collect()))
            .map(|roc| roc.points.iter().map(|&(_, x, y)| [x, y]).collect::<Vec<_>>())
    };
    let roc = (k == 2)
        .then(|| {
            if judged.is_empty() {
                judge_roc((0..n).map(|row| (row, own[row][0])).collect())
            } else {
                judge_roc(judged.iter().map(|j| (j.row, j.scores[0])).collect())
            }
        })
        .flatten();
    let curve = |losses: &[f64]| losses.iter().map(|&loss| as_loss(loss)).collect::<Vec<_>>();
    Ok(json!({
        "n": n,
        "leftOut": left_out,
        "rows": used,
        "counts": counts,
        "validation": {
            "kind": kind,
            "folds": (kind == "folds").then_some(input.folds),
            "judging": validation.as_ref().map(|v| v.judging),
            "choosing": validation.as_ref().map(|v| v.choosing),
            "groups": groups.as_ref().map(|groups| groups.iter().max().map_or(0, |&g| g + 1)),
        },
        "trees": {
            "most": input.trees,
            "chosen": chosen,
            "each": validation.as_ref().map(|v| v.judges.iter().map(|j| j.rounds).collect::<Vec<_>>()),
        },
        "curve": validation.as_ref().map(|v| json!({ "learned": curve(&v.learned), "held": curve(&v.held) })),
        "repeats": if groups.is_none() { repeated(&study.table, n) } else { 0 },
        "own": own_accuracy,
        "held": held_accuracy,
        "fits": own[..n].iter().map(|scores| shown(scores)).collect::<Vec<_>>(),
        "importance": relative.iter().enumerate().map(|(j, r)| json!({ "relative": r, "shuffled": shuffled.get(j) })).collect::<Vec<_>>(),
        "dependence": dependence,
        "pair": pair,
        "roc": roc,
        "predicted": predicted,
    }))
}

// P12: model comparison.

/// The command's default model: the most rounds, each step's share, the questions of a tree, the smallest
/// leaf and the share of the rows each round learns from.
pub(crate) const DEFAULT: (usize, f64, u32, u32, f64) = (300, 0.1, 3, 5, 0.5);

/// What model comparison takes from a boosted model: the scores of the rows with a response from the model
/// that did not learn from their fold, its rounds chosen without them; every table row's scores from the
/// model of all the rows; and that model's rounds.
pub(crate) struct Compared {
    pub held: Vec<Vec<f64>>,
    pub own: Vec<Vec<f64>>,
    pub rounds: usize,
}

/// The command's default model judged by the folds given, the first draws of `rng`, on the first
/// `fold.len()` rows of the table, and then learned from all of them, with every draw the command makes.
pub(crate) fn by_folds(table: &Table, response: Response, fold: &[u32], folds: usize, rng: &mut NumpyRandom) -> Compared {
    let (rounds, rate, depth, min_leaf, share) = DEFAULT;
    let n = fold.len();
    let tree = Options { min_leaf, max_depth: depth, ..Options::default() };
    let settings = Settings { rounds, rate, share, tree };
    let mut study = Study { table: table.clone(), response, rows: (0..n).collect(), settings, choose: true };
    let mut room = Workspace::default();
    let validation = study.by_folds(fold, folds, rng, &mut room);
    let mut held = vec![Vec::new(); n];
    for judge in &validation.judges {
        for &row in &judge.rows {
            held[row] = judge.model.scores(&study.table, row, judge.rounds);
        }
        // The shuffles behind the command's importances, drawn before its last model.
        for _ in 0..study.table.predictors() * SHUFFLES {
            folds::permutation(judge.rows.len(), rng);
        }
    }
    study.settings.rounds = validation.chosen;
    let rows = study.rows.clone();
    let model = study.fit(&rows, rng, &mut room, &mut []);
    let own = (0..study.table.rows()).map(|row| model.scores(&study.table, row, validation.chosen)).collect();
    Compared { held, own, rounds: validation.chosen }
}

/// The predictors in which a row lies outside the rows learned from: below or above every value, or of
/// a level none had.
pub(crate) fn beyond(table: &Table, n: usize, row: usize) -> Vec<usize> {
    (0..table.predictors())
        .filter(|&p| match table.column(p) {
            Column::Numbers(values) => {
                let known = || values[..n].iter().copied().filter(|v| !v.is_nan());
                let (low, high) = (known().fold(f64::INFINITY, f64::min), known().fold(f64::NEG_INFINITY, f64::max));
                values[row] < low || values[row] > high
            }
            Column::Levels { codes, .. } => codes[row] != MISSING && !codes[..n].contains(&codes[row]),
        })
        .collect()
}

/// The places a predictor's dependence is worked at: each of its values when there are few, else 31
/// evenly from the lowest to the highest; or each level the rows have.
fn places(table: &Table, n: usize, predictor: usize) -> Vec<boosting::Value> {
    match table.column(predictor) {
        Column::Numbers(values) => {
            let mut known: Vec<f64> = values[..n].iter().copied().filter(|v| !v.is_nan()).collect();
            known.sort_by(f64::total_cmp);
            let (low, high) = (known[0], known[known.len() - 1]);
            known.dedup();
            if known.len() > FEW_VALUES {
                known = (0..=30).map(|i| if i == 30 { high } else { low + (high - low) * (f64::from(i) / 30.0) }).collect();
            }
            known.into_iter().map(boosting::Value::Number).collect()
        }
        Column::Levels { codes, levels } => {
            (0..*levels as u32).filter(|level| codes[..n].contains(level)).map(boosting::Value::Level).collect()
        }
    }
}

fn place_json(value: &boosting::Value) -> Value {
    match value {
        boosting::Value::Number(v) => json!(v),
        boosting::Value::Level(code) => json!(code),
    }
}

/// `count` of the rows 0..n, evenly spaced, or all of them.
fn spaced(n: usize, count: usize) -> Vec<usize> {
    if n <= count { (0..n).collect() } else { (0..count).map(|i| i * n / count).collect() }
}

/// The partial dependence of the predictors that matter most (Friedman 2001, section 8.2): the mean
/// prediction over the rows with the predictor set to each place in turn, and the pair of them that
/// works together most.
fn depend(
    study: &Study,
    model: &Booster,
    rounds: usize,
    relative: &[f64],
    shown: &dyn Fn(&[f64]) -> Vec<f64>,
    scale: impl Fn(f64) -> f64,
) -> (Vec<Value>, Option<Value>) {
    let (table, n, outputs) = (&study.table, study.rows.len(), study.response.outputs());
    let mut order: Vec<usize> = (0..relative.len()).filter(|&j| relative[j] > 0.0).collect();
    // Ties within rounding keep the predictors' own order.
    order.sort_by(|&a, &b| (relative[b] * 1e8).round().total_cmp(&(relative[a] * 1e8).round()).then(a.cmp(&b)));
    order.truncate(TOP);
    let rows = spaced(n, DEPENDENCE_ROWS);
    // The mean prediction at each point, a line for each number shown.
    let means = |fixed: &[usize], points: &[Vec<boosting::Value>]| -> Vec<Vec<f64>> {
        let scores = model.at(table, &rows, fixed, points, rounds);
        let size = points.len() * rows.len();
        let mut lines: Vec<Vec<f64>> = Vec::new();
        for p in 0..points.len() {
            let each: Vec<Vec<f64>> =
                (0..rows.len()).map(|i| shown(&(0..outputs).map(|o| scores[o * size + p * rows.len() + i]).collect::<Vec<_>>())).collect();
            lines.resize(each[0].len(), Vec::new());
            for (line, column) in lines.iter_mut().enumerate() {
                let first = each[0][line];
                column.push(first + fsum(each.iter().map(|shown| shown[line] - first)) / rows.len() as f64);
            }
        }
        lines
    };
    let dependence = order
        .iter()
        .map(|&j| {
            let at = places(table, n, j);
            let lines = means(&[j], &at.iter().map(|&v| vec![v]).collect::<Vec<_>>());
            json!({ "predictor": j, "at": at.iter().map(place_json).collect::<Vec<_>>(), "mean": lines })
        })
        .collect();
    if outputs > 1 || order.len() < 2 {
        return (dependence, None);
    }
    // Friedman and Popescu's H (Annals of Applied Statistics 2, 2008, section 8.1): what is left of the
    // pair's joint dependence, on the score's scale, once each one's own is taken off, at the rows' own
    // values.
    let some = spaced(n, PAIR_ROWS);
    let centred = |fixed: &[usize]| -> Vec<f64> {
        let points: Vec<Vec<boosting::Value>> =
            some.iter().map(|&i| fixed.iter().map(|&j| boosting::Value::of(table, j, i)).collect()).collect();
        let scores = model.at(table, &some, fixed, &points, rounds);
        let m = some.len() as f64;
        let mut at: Vec<f64> = scores.chunks(some.len()).map(|line| line.iter().map(|f| f - model.start[0]).sum::<f64>() / m).collect();
        let mean = at.iter().sum::<f64>() / m;
        at.iter_mut().for_each(|v| *v -= mean);
        at
    };
    let single: Vec<Vec<f64>> = order.iter().map(|&j| centred(&[j])).collect();
    let mut pairs = Vec::new();
    for a in 0..order.len() {
        for b in a + 1..order.len() {
            let both = centred(&[order[a], order[b]]);
            let left: f64 = (0..some.len()).map(|i| (both[i] - single[a][i] - single[b][i]).powi(2)).sum();
            let all: f64 = both.iter().map(|v| v * v).sum();
            // A pair no tree joins leaves only rounding.
            let left = if left <= 1e-20 * all { 0.0 } else { left };
            let size = (left / some.len() as f64).sqrt();
            pairs.push((order[a], order[b], if all > 0.0 { left / all } else { 0.0 }, size));
        }
    }
    let largest = pairs.iter().map(|pair| pair.3).fold(0.0, f64::max);
    let listed: Vec<Value> = pairs
        .iter()
        .map(|&(a, b, share, size)| json!({ "first": a, "second": b, "share": share, "size": if study.classes() == 0 { scale(size) } else { size } }))
        .collect();
    let mut drawn = json!(null);
    if let Some(&(a, b, ..)) = pairs.iter().find(|pair| pair.3 > 0.0 && pair.3 >= largest * (1.0 - 1e-8)) {
        // Numbers along the axis where there are any; the other at a low, a middle and a high value,
        // or at its commonest levels.
        let is_number = |j: usize| matches!(table.column(j), Column::Numbers(_));
        let (x, line) = if !is_number(a) && is_number(b) { (b, a) } else { (a, b) };
        let of: Vec<boosting::Value> = match table.column(line) {
            Column::Numbers(values) => {
                let mut known: Vec<f64> = values[..n].iter().copied().filter(|v| !v.is_nan()).collect();
                known.sort_by(f64::total_cmp);
                let mut at: Vec<f64> = [1, 5, 9].iter().map(|tenth| known[((known.len() - 1) * tenth + 5) / 10]).collect();
                at.dedup();
                at.into_iter().map(boosting::Value::Number).collect()
            }
            Column::Levels { codes, levels } => {
                let count = |level: u32| codes[..n].iter().filter(|&&code| code == level).count();
                let mut by: Vec<(usize, u32)> = (0..*levels as u32).map(|level| (count(level), level)).filter(|&(c, _)| c > 0).collect();
                by.sort_by_key(|&(count, level)| (std::cmp::Reverse(count), level));
                by.truncate(5);
                by.sort_by_key(|&(_, level)| level);
                by.into_iter().map(|(_, level)| boosting::Value::Level(level)).collect()
            }
        };
        let along = places(table, n, x);
        let points: Vec<Vec<boosting::Value>> = of.iter().flat_map(|&l| along.iter().map(move |&v| vec![v, l])).collect();
        // One number a row for a number; the second class's chance for two classes.
        let all = means(&[x, line], &points).pop().unwrap_or_default();
        drawn = json!({
            "x": x, "line": line,
            "at": along.iter().map(place_json).collect::<Vec<_>>(),
            "of": of.iter().map(place_json).collect::<Vec<_>>(),
            "mean": all.chunks(along.len()).collect::<Vec<_>>(),
        });
    }
    (dependence, Some(json!({ "pairs": listed, "drawn": drawn })))
}
