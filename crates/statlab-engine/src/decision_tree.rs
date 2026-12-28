//! A decision tree (P12): one response, numbers or classes, on up to 50 predictors, numbers or
//! categories, by Breiman, Friedman, Olshen and Stone's method (Classification and Regression Trees,
//! 1984) on `statlab_core::trees`.
//!
//! - The tree is grown as far as its limits let it, splitting by squared error or by Gini's impurity,
//!   and pruned back by weakest-link cutting (their section 3.3) on the squared error or on the
//!   share of rows misclassified, which gives a nested sequence of smaller trees. Those of more than
//!   [`MOST_LEAVES`] leaves are not judged: nobody can read them.
//! - Each size is judged on rows that had no part in it, by folds of the rows learned from: a tree is
//!   grown and pruned without each fold in turn and the fold's rows are run down it. The k-th tree of
//!   the sequence, best for prices of a leaf from αₖ up to αₖ₊₁, is stood in for by the fold's best tree
//!   at √(αₖαₖ₊₁) a row (section 3.4.2).
//! - The size taken is the smallest within one standard error of the least error (section 3.4.3), or
//!   the one of the least error, or the largest of at most a given number of leaves. Rows that come in
//!   groups vary together, so the standard error adds up each group's rows before it squares them.
//! - The tree is judged by rows its choice of size did not touch either, since the best of several
//!   sizes flatters itself. By folds, each fold is set aside while the same choice is made among the
//!   others: with fold v out, every other fold u judges the trees grown without both, and each tree
//!   grown without two folds serves both. By rows held out, those rows judge and nothing else.
//! - What it gains over one simple guess for every row, the mean or the commonest class, is the mean of
//!   the rows' differences in loss with its standard error, over whole groups when there are groups.
//!   Past twice that error it is taken as more than luck (the simulations are in docs/p12.md).
//! - With prior chances πₖ each row of class k weighs πₖN/Nₖ, in the splits, the errors and the
//!   predicted class alike.
//! - Numbers are worked as departures from the first one, in units of a power of two.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::numpy_random::NumpyRandom;
use statlab_core::pymath::ldexp;
use statlab_core::sum::fsum;
use statlab_core::trees::accuracy::{self, Roc};
use statlab_core::trees::prune::{Pruning, Step, weakest_links};
use statlab_core::trees::{Column, MISSING, Options, Rule, Table, Target, Tree, Workspace, folds, grow, unit};

use crate::EngineError;
use crate::random_forest::mean_with_error;

pub const MOST_PREDICTORS: usize = 50;
pub const MOST_ROWS: usize = 100_000;
/// The most levels of a categorical predictor.
pub const MOST_LEVELS: usize = 50;
pub const MOST_CLASSES: usize = 20;
/// The largest tree judged and shown.
pub const MOST_LEAVES: usize = 200;
/// The most rows without a response listed with their prediction.
pub const MOST_PREDICTED: usize = 1000;
/// The most points of the fit against the response, and of the ROC curve.
const MOST_POINTS: usize = 2000;
const MOST_ROC: usize = 500;
/// Rows × predictors × trees, past which the work would take more than about half a minute.
const MOST_WORK: usize = 20_000_000;
/// The largest number taken.
const LARGEST: f64 = 1e300;
/// How near two prices or errors are the same, as a share of their size.
const ALIKE: f64 = 1e-9;

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Predictor {
    /// Numbers, null where missing.
    Numbers { values: Vec<Option<f64>> },
    /// A category's level in each row, by its place among `levels` of them.
    Levels { codes: Vec<Option<u32>>, levels: usize },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DecisionTreeInput {
    /// The response's numbers, null where missing; or each row's class.
    #[serde(default)]
    pub numbers: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub classes: Option<Vec<Option<u32>>>,
    /// How many classes there are.
    #[serde(default)]
    pub class_count: usize,
    pub predictors: Vec<Predictor>,
    /// "data" (each class as often as it comes), "equal" or "given".
    pub prior: String,
    #[serde(default)]
    pub given: Option<Vec<f64>>,
    #[serde(default)]
    pub max_depth: Option<u32>,
    pub min_split: u32,
    pub min_leaf: u32,
    /// "folds", "held" (a share held out) or "none".
    pub validation: String,
    pub folds: usize,
    pub share: f64,
    /// Rows of one group stay together when rows are held out.
    #[serde(default)]
    pub groups: Option<Vec<Option<u32>>>,
    pub seed: f64,
    /// "one-se", "smallest" or "leaves".
    pub size: String,
    #[serde(default)]
    pub leaves: Option<usize>,
}

fn err(message: impl Into<String>) -> EngineError {
    EngineError::new(message)
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// The response of the rows used and what each row's error weighs.
pub(crate) enum Response {
    /// Departures from the origin, in units of 2^unit.
    Numbers { y: Vec<f64>, origin: f64, unit: i32 },
    /// The rows' classes, each one's prior chance and the weight of a row of it (1 when the chances
    /// are the data's own).
    Classes { y: Vec<u32>, chances: Vec<f64>, weight: Vec<f64>, as_data: bool },
}

impl Response {
    fn classes(&self) -> Option<&[u32]> {
        match self {
            Response::Numbers { .. } => None,
            Response::Classes { y, .. } => Some(y),
        }
    }

    /// The error of predicting a node's value for a row.
    fn loss(&self, row: usize, value: f64) -> f64 {
        match self {
            Response::Numbers { y, .. } => (y[row] - value) * (y[row] - value),
            Response::Classes { y, weight, .. } => {
                if f64::from(y[row]) == value {
                    0.0
                } else {
                    weight[y[row] as usize]
                }
            }
        }
    }
}

/// The weight of a row of each class: its chance over its share of the rows.
fn class_weights(chances: &[f64], counts: &[u32]) -> Vec<f64> {
    let n = f64::from(counts.iter().sum::<u32>());
    chances.iter().zip(counts).map(|(p, &c)| if c > 0 { p * (n / f64::from(c)) } else { 0.0 }).collect()
}

/// A tree grown and pruned on some of the rows.
struct Grown {
    tree: Tree,
    pruning: Pruning,
    /// The weight of its rows: errors and prices are per unit of it.
    weight: f64,
}

/// A tree with, for each node, the first step of the sequence at which it is a leaf.
struct Judge {
    tree: Tree,
    from: Vec<usize>,
}

struct Fitter<'a> {
    table: &'a Table,
    response: &'a Response,
    options: Options,
    work: Workspace,
}

impl Fitter<'_> {
    fn fit(&mut self, counts: &[u32]) -> Grown {
        let tree = match self.response {
            Response::Numbers { y, .. } => {
                let target = Target::Numbers { y, weight: None, flat: 0.0 };
                grow(self.table, &target, Some(counts), &self.options, None, &mut self.work)
            }
            Response::Classes { y, chances, as_data, .. } => {
                let mut of = vec![0u32; chances.len()];
                for (&k, &count) in y.iter().zip(counts) {
                    of[k as usize] += count;
                }
                let weight = if *as_data { vec![1.0; chances.len()] } else { class_weights(chances, &of) };
                grow(self.table, &Target::Classes { y, weight: &weight }, Some(counts), &self.options, None, &mut self.work)
            }
        };
        let drop: Vec<f64> = if tree.classes == 0 {
            tree.nodes.iter().map(|node| node.gain).collect()
        } else {
            // The weight each split takes off the misclassified.
            let wrong: Vec<f64> = (0..tree.nodes.len()).map(|t| missed(&tree, t)).collect();
            tree.nodes
                .iter()
                .enumerate()
                .map(|(t, node)| if node.is_leaf() { 0.0 } else { wrong[t] - wrong[node.left as usize] - wrong[node.right as usize] })
                .collect()
        };
        let pruning = weakest_links(&tree, &drop);
        let weight = tree.nodes[0].weight;
        Grown { tree, pruning, weight }
    }
}

/// The weight of a node's rows of other classes than the one it predicts.
fn missed(tree: &Tree, t: usize) -> f64 {
    let own = tree.nodes[t].value as usize;
    let weight = tree.nodes[t].weight;
    fsum(tree.shares(t).enumerate().filter(|(k, _)| *k != own).map(|(_, share)| share * weight))
}

/// What a node adds to the error of a tree that ends there.
fn risk(tree: &Tree, t: usize) -> f64 {
    if tree.classes == 0 { tree.nodes[t].impurity } else { missed(tree, t) }
}

/// The prices at which another part's trees stand in for each of the sequence: √(αᵢαᵢ₊₁) a row, the last
/// tree at any price.
fn between(alphas: &[f64], weight: f64) -> Vec<f64> {
    let k = alphas.len();
    (0..k).map(|i| if i + 1 < k { (alphas[i] / weight * (alphas[i + 1] / weight)).sqrt() * (1.0 + ALIKE) } else { f64::INFINITY }).collect()
}

/// Each size's mean error on the rows judged, each with the judge of its fold, and its standard error,
/// over whole groups when rows come in them.
fn losses(
    table: &Table,
    response: &Response,
    judges: &[Judge],
    judged: &[(usize, usize)],
    groups: Option<&[u32]>,
    k: usize,
) -> Vec<(f64, f64)> {
    let m = judged.len() as f64;
    let mut mean = vec![0.0; k];
    let each = |rows: &mut dyn Iterator<Item = (usize, usize)>, add: &mut dyn FnMut(usize, f64)| {
        for (row, f) in rows {
            judges[f].walk(table, row, k, |node, steps| {
                let loss = response.loss(row, judges[f].tree.nodes[node].value);
                steps.for_each(|step| add(step, loss));
            });
        }
    };
    each(&mut judged.iter().copied(), &mut |step, loss| mean[step] += loss);
    mean.iter_mut().for_each(|v| *v /= m);
    let mut spread = vec![0.0; k];
    match groups {
        None => each(&mut judged.iter().copied(), &mut |step, loss| spread[step] += (loss - mean[step]) * (loss - mean[step])),
        Some(groups) => {
            // A group's rows add up before they are squared.
            let mut order = judged.to_vec();
            order.sort_by_key(|&(row, _)| groups[row]);
            for group in order.chunk_by(|a, b| groups[a.0] == groups[b.0]) {
                let mut sums = vec![0.0; k];
                each(&mut group.iter().copied(), &mut |step, loss| sums[step] += loss - mean[step]);
                spread.iter_mut().zip(&sums).for_each(|(s, sum)| *s += sum * sum);
            }
        }
    }
    mean.iter().zip(&spread).map(|(e, s)| (*e, (s / m).sqrt() / m.sqrt())).collect()
}

/// The smallest tree of the least error, or within one of its standard errors of it.
fn smallest(errors: &[(f64, f64)], one_error: bool) -> usize {
    let k = errors.len();
    let alike = ALIKE * 1e-3 * errors[k - 1].0.max(1e-3);
    let least = |limit: f64| (0..k).rev().find(|&i| errors[i].0 <= limit).expect("the least error is within the limit");
    let best = least(errors.iter().map(|e| e.0).fold(f64::INFINITY, f64::min) + alike);
    if one_error { least(errors[best].0 + errors[best].1 + alike) } else { best }
}

impl Judge {
    /// The best trees at each price of a leaf, in units of the tree's own error, as one tree with the
    /// step each node stops at.
    fn new(grown: &Grown, prices: &[f64]) -> Judge {
        let (tree, kept) = grown.pruning.subtree(&grown.tree, prices[0]);
        let from = kept
            .iter()
            .enumerate()
            .map(|(new, &old)| if tree.nodes[new].is_leaf() { 0 } else { prices.partition_point(|price| *price < grown.pruning.cut[old]) })
            .collect();
        Judge { tree, from }
    }

    /// Calls `at` with each node where the row stops and the steps for which it does.
    fn walk(&self, table: &Table, row: usize, steps: usize, mut at: impl FnMut(usize, std::ops::Range<usize>)) {
        let (mut node, mut end) = (0, steps);
        loop {
            let from = self.from[node].min(end);
            if from < end {
                at(node, from..end);
            }
            end = from;
            if end == 0 {
                return;
            }
            node = self.tree.child(table, node, row).expect("a leaf stops every step");
        }
    }
}

/// How well predictions did, in the measures of the response.
fn measures(response: &Response, rows: &[usize], values: &[f64], shares: &[Vec<f64>]) -> Value {
    match response {
        Response::Numbers { y, unit, .. } => {
            let own: Vec<f64> = rows.iter().map(|&i| y[i]).collect();
            let fit = accuracy::numbers(&own, values);
            json!({
                "r2": finite(fit.r2), "rmse": finite(ldexp(fit.rmse, *unit)), "mae": finite(ldexp(fit.mae, *unit)),
            })
        }
        Response::Classes { y, chances, weight, .. } => {
            let own: Vec<u32> = rows.iter().map(|&i| y[i]).collect();
            let put: Vec<u32> = values.iter().map(|&v| v as u32).collect();
            let k = chances.len();
            let table = accuracy::confusion(&own, &put, k);
            let wrong = own.iter().zip(&put).filter(|(a, b)| a != b).count();
            let error = fsum(own.iter().zip(&put).map(|(a, b)| if a == b { 0.0 } else { weight[*a as usize] })) / rows.len() as f64;
            let of_own: Vec<f64> = own.iter().zip(shares).map(|(&a, s)| s[a as usize]).collect();
            let roc = if k == 2 {
                let event: Vec<bool> = own.iter().map(|&a| a == 1).collect();
                // Chances alike in exact arithmetic part in their last bits from fold to fold.
                let score: Vec<f64> = shares.iter().map(|s| (s[1] * 1e12).round()).collect();
                accuracy::roc(&event, &score)
            } else {
                None
            };
            json!({
                "table": table.chunks(k).collect::<Vec<_>>(), "wrong": wrong, "error": error,
                "logLoss": accuracy::log_loss(&of_own), "auc": roc.as_ref().map(|r| r.area), "roc": roc.map(curve),
            })
        }
    }
}

/// What each row's tree predicts for it, and how well.
fn answered<'a>(table: &Table, response: &Response, rows: &[usize], tree_of: &dyn Fn(usize) -> &'a Tree) -> (Value, Vec<f64>) {
    let ends: Vec<(&Tree, usize)> = rows.iter().map(|&row| (tree_of(row), tree_of(row).leaf(table, row))).collect();
    let values: Vec<f64> = ends.iter().map(|(tree, node)| tree.nodes[*node].value).collect();
    let shares: Vec<Vec<f64>> = match response {
        Response::Numbers { .. } => vec![],
        Response::Classes { .. } => ends.iter().map(|(tree, node)| tree.shares(*node).collect()).collect(),
    };
    (measures(response, rows, &values, &shares), values)
}

/// The ROC curve's points: at most about [`MOST_ROC`] of them, evenly taken, and the last.
pub(crate) fn curve(roc: Roc) -> Vec<[f64; 2]> {
    let n = roc.points.len();
    let every = n.div_ceil(MOST_ROC);
    (0..n).filter(|i| i % every == 0 || i + 1 == n).map(|i| [roc.points[i].1, roc.points[i].2]).collect()
}

/// The predictors as the grower takes them, or what is wrong with them.
pub(crate) fn columns(predictors: &[Predictor], used: &[usize]) -> Result<Vec<Column>, EngineError> {
    predictors
        .iter()
        .enumerate()
        .map(|(j, predictor)| {
            Ok(match predictor {
                Predictor::Numbers { values } => {
                    if values.iter().flatten().any(|v| v.is_nan() || v.abs() > LARGEST) {
                        return Err(err("Values past 1e300 in size cannot be used."));
                    }
                    Column::Numbers(used.iter().map(|&i| values[i].unwrap_or(f64::NAN)).collect())
                }
                Predictor::Levels { codes, levels } => {
                    if *levels > MOST_LEVELS {
                        return Err(err(format!("A categorical predictor may have at most {MOST_LEVELS} levels.")));
                    }
                    if codes.iter().flatten().any(|&code| code as usize >= *levels) {
                        return Err(err(format!("Predictor {} has a level that is not among its levels.", j + 1)));
                    }
                    Column::Levels { codes: used.iter().map(|&i| codes[i].unwrap_or(MISSING)).collect(), levels: *levels }
                }
            })
        })
        .collect()
}

/// The response of the first `n` rows of `used`.
fn response(input: &DecisionTreeInput, used: &[usize]) -> Result<Response, EngineError> {
    if let Some(numbers) = &input.numbers {
        let y: Vec<f64> = used.iter().map(|&i| numbers[i].unwrap_or(0.0)).collect();
        if y.iter().any(|v| !v.is_finite() || v.abs() > LARGEST) {
            return Err(err("Values past 1e300 in size cannot be used."));
        }
        if y.iter().all(|v| *v == y[0]) {
            return Err(err("Every value of the response is the same, so there is nothing to predict."));
        }
        let origin = y[0];
        let mut y: Vec<f64> = y.iter().map(|v| v - origin).collect();
        let unit = unit(y.iter().copied());
        for v in &mut y {
            *v = ldexp(*v, -unit);
        }
        return Ok(Response::Numbers { y, origin, unit });
    }
    let codes = input.classes.as_ref().expect("checked");
    let k = input.class_count;
    let y: Vec<u32> = used.iter().map(|&i| codes[i].unwrap_or(0)).collect();
    if y.iter().any(|&code| code as usize >= k) {
        return Err(err("The response has a class that is not among its classes."));
    }
    let mut counts = vec![0u32; k];
    for &code in &y {
        counts[code as usize] += 1;
    }
    if counts.iter().filter(|&&c| c > 0).count() < 2 {
        return Err(err("Every row has the same class, so there is nothing to predict."));
    }
    if counts.contains(&0) {
        return Err(err("Every class needs a row with a response and a predictor."));
    }
    let n = y.len() as f64;
    let chances: Vec<f64> = match input.prior.as_str() {
        "data" => counts.iter().map(|&c| f64::from(c) / n).collect(),
        "equal" => vec![1.0 / k as f64; k],
        "given" => {
            let given = input.given.as_deref().unwrap_or(&[]);
            // As shares of the largest first, whose sum no chances can take past the largest number.
            let most = given.iter().copied().fold(0.0, f64::max);
            let shares: Vec<f64> = given.iter().map(|p| p / most).collect();
            let total = fsum(shares.iter().copied());
            if given.len() != k || !shares.iter().all(|p| p / total > 0.0) {
                return Err(err("Give a chance above 0 for each class."));
            }
            shares.iter().map(|p| p / total).collect()
        }
        other => return Err(err(format!("Unknown prior chances: {other}."))),
    };
    let as_data = input.prior == "data";
    let weight = if as_data { vec![1.0; k] } else { class_weights(&chances, &counts) };
    Ok(Response::Classes { y, chances, weight, as_data })
}

/// Group codes renumbered from 0 in rising order.
fn renumbered(groups: &[u32]) -> Vec<u32> {
    let mut all = groups.to_vec();
    all.sort_unstable();
    all.dedup();
    groups.iter().map(|g| all.binary_search(g).expect("a group") as u32).collect()
}

/// How the size of a tree is chosen from its errors on rows that had no part in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Choice {
    /// The smallest within one standard error of the least error, or the one of the least.
    OneError,
    Least,
    /// The largest of at most so many leaves.
    Leaves(usize),
}

/// A tree of some rows with what choosing its size among folds of them came to.
pub(crate) struct Planted {
    full: Grown,
    /// The first step of `full`'s sequence judged, that of the first tree of at most [`MOST_LEAVES`] leaves.
    first: usize,
    /// Each step's error on the folds' rows, by the trees grown without each, with its standard error.
    losses: Vec<(f64, f64)>,
    /// The step chosen, counted from `first`.
    chosen: usize,
    /// The tree chosen.
    pub(crate) tree: Tree,
    /// For each fold, the tree the same choice makes of the other folds' rows alone: what judges the
    /// tree and its choice of size alike.
    pub(crate) nested: Vec<Tree>,
}

/// The rows with a response that a tree learns from, dealt into folds; [`OUT`] marks a row that has no
/// part in it.
pub(crate) struct Folds<'a> {
    pub(crate) of: &'a [u32],
    pub(crate) count: usize,
    /// Rows of one group vary together.
    pub(crate) groups: Option<&'a [u32]>,
}

const OUT: u32 = u32::MAX;

/// A tree cut back to its first step judged, with the prices its steps stand for: what is kept of a
/// tree grown without one fold.
struct Kept {
    grown: Grown,
    alphas: Vec<f64>,
    prices: Vec<f64>,
}

impl Kept {
    fn new(grown: Grown) -> Self {
        let first = first_judged(&grown);
        let alphas: Vec<f64> = grown.pruning.steps[first..].iter().map(|step| step.alpha).collect();
        let prices = between(&alphas, grown.weight);
        let (tree, kept) = grown.pruning.subtree(&grown.tree, alphas[0]);
        let pruning = Pruning {
            cut: kept
                .iter()
                .enumerate()
                .map(|(new, &old)| if tree.nodes[new].is_leaf() { f64::INFINITY } else { grown.pruning.cut[old] })
                .collect(),
            steps: grown.pruning.steps[first..].to_vec(),
        };
        Kept { grown: Grown { tree, pruning, weight: grown.weight }, alphas, prices }
    }

    fn at(&self, step: usize) -> Tree {
        self.grown.pruning.subtree(&self.grown.tree, self.alphas[step]).0
    }
}

fn first_judged(grown: &Grown) -> usize {
    grown.pruning.steps.iter().position(|step| step.leaves <= MOST_LEAVES).expect("the root alone is a tree")
}

/// The step a choice takes. A number's errors are told against that of guessing the mean, the root's;
/// rows it guesses exactly leave the root alone.
fn choose(choice: Choice, losses: &[(f64, f64)], steps: &[Step], numbers: bool) -> usize {
    let guess = if numbers { losses.last().map_or(1.0, |last| last.0) } else { 1.0 };
    match choice {
        Choice::Leaves(most) => steps.iter().position(|step| step.leaves <= most).expect("the root alone is a tree"),
        _ if guess == 0.0 => steps.len() - 1,
        _ => smallest(&losses.iter().map(|(e, se)| (e / guess, se / guess)).collect::<Vec<_>>(), choice == Choice::OneError),
    }
}

/// How many trees [`Fitter::plant`] grows.
pub(crate) fn trees_grown(folds: usize, choice: Choice, nested: bool) -> usize {
    let pairs = if nested && !matches!(choice, Choice::Leaves(_)) { folds * (folds - 1) / 2 } else { 0 };
    pairs + folds + 1
}

/// The trees model comparison fits, each by the command's own defaults: at least 10 rows to split and 3 a
/// leaf, and the size by the one-standard-error rule on the folds the tree learns from.
pub(crate) fn plant_by_default(table: &Table, response: &Response, folds: &Folds) -> Planted {
    let options = Options { min_split: 10, min_leaf: 3, ..Options::default() };
    Fitter { table, response, options, work: Workspace::default() }.plant(folds, Choice::OneError, true)
}

/// Numbers, already departures in units of size 1, or the codes of `classes` classes.
pub(crate) fn response_of(numbers: &[f64], codes: &[u32], classes: usize) -> Response {
    if classes == 0 {
        Response::Numbers { y: numbers.to_vec(), origin: 0.0, unit: 0 }
    } else {
        Response::Classes { y: codes.to_vec(), chances: vec![1.0 / classes as f64; classes], weight: vec![1.0; classes], as_data: true }
    }
}

impl Fitter<'_> {
    fn without(&mut self, folds: &Folds, a: u32, b: u32) -> Grown {
        let counts: Vec<u32> =
            (0..self.table.rows()).map(|i| folds.of.get(i).map_or(0, |&f| u32::from(f != OUT && f != a && f != b))).collect();
        self.fit(&counts)
    }

    /// The tree of every fold's rows, its size chosen among the folds. With `nested`, each fold's
    /// rows are also set aside while a tree is grown and its size chosen among the other folds: with
    /// fold v out, every other fold u judges the trees grown without both, and a tree grown without
    /// two folds serves both.
    pub(crate) fn plant(&mut self, folds: &Folds, choice: Choice, nested: bool) -> Planted {
        let numbers = self.response.classes().is_none();
        let count = folds.count as u32;
        let full = self.without(folds, OUT, OUT);
        let first = first_judged(&full);
        let steps = full.pruning.steps[first..].to_vec();
        let alphas: Vec<f64> = steps.iter().map(|step| step.alpha).collect();
        let prices = between(&alphas, full.weight);
        let judge = |part: &Grown, prices: &[f64]| Judge::new(part, &prices.iter().map(|price| price * part.weight).collect::<Vec<_>>());
        let mut judges = Vec::with_capacity(folds.count);
        let mut kept = Vec::new();
        for v in 0..count {
            let part = self.without(folds, v, v);
            judges.push(judge(&part, &prices));
            if nested {
                kept.push(Kept::new(part));
            }
        }
        // Which of its judges each row meets when fold v is out; the folds past it move up by one.
        let losses_of = |out: u32, judges: &[Judge], steps: usize| {
            let judged: Vec<(usize, usize)> = (0..folds.of.len())
                .filter(|&i| folds.of[i] != out && folds.of[i] != OUT)
                .map(|i| (i, (folds.of[i] - u32::from(folds.of[i] > out)) as usize))
                .collect();
            losses(self.table, self.response, judges, &judged, folds.groups, steps)
        };
        let losses = losses_of(OUT, &judges, steps.len());
        let chosen = choose(choice, &losses, &steps, numbers);
        let nested = if matches!(choice, Choice::Leaves(_)) {
            kept.into_iter().map(|kept| kept.at(choose(choice, &[], &kept.grown.pruning.steps, numbers))).collect()
        } else {
            let mut inner: Vec<Vec<Judge>> = kept.iter().map(|_| Vec::with_capacity(folds.count - 1)).collect();
            // Without `nested` there is none to judge.
            for a in 0..inner.len() as u32 {
                for b in a + 1..count {
                    let part = self.without(folds, a, b);
                    for v in [a, b] {
                        inner[v as usize].push(judge(&part, &kept[v as usize].prices));
                    }
                }
            }
            (0..)
                .zip(kept)
                .map(|(v, kept)| {
                    let losses = losses_of(v, &inner[v as usize], kept.alphas.len());
                    kept.at(choose(choice, &losses, &kept.grown.pruning.steps, numbers))
                })
                .collect()
        };
        let tree = full.pruning.subtree(&full.tree, alphas[chosen]).0;
        Planted { full, first, losses, chosen, tree, nested }
    }

    /// The tree of every row, judged by none: as it was grown, or cut back to at most so many leaves.
    fn whole(&mut self, rows: &Folds, choice: Choice) -> Planted {
        let full = self.without(rows, OUT, OUT);
        let first = first_judged(&full);
        let steps = &full.pruning.steps[first..];
        let chosen = if matches!(choice, Choice::Leaves(_)) { choose(choice, &[], steps, false) } else { 0 };
        let tree = full.pruning.subtree(&full.tree, steps[chosen].alpha).0;
        Planted { full, first, losses: vec![], chosen, tree, nested: vec![] }
    }
}

pub fn decision_tree(input: &DecisionTreeInput) -> Result<Value, EngineError> {
    let p = input.predictors.len();
    if !(1..=MOST_PREDICTORS).contains(&p) {
        return Err(err(format!("Choose 1 to {MOST_PREDICTORS} predictors.")));
    }
    let given = match (&input.numbers, &input.classes) {
        (Some(numbers), None) => numbers.iter().map(Option::is_some).collect::<Vec<_>>(),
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
    if input.classes.is_some() && !(2..=MOST_CLASSES).contains(&input.class_count) {
        return Err(err(format!("Choose a response with 2 to {MOST_CLASSES} classes.")));
    }
    if input.min_leaf < 1 || input.min_split < 2 || input.max_depth == Some(0) {
        return Err(err("A leaf needs at least 1 row, a split at least 2, and the tree at least 1 question."));
    }
    if !(input.seed.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(&input.seed)) {
        return Err(err("The seed must be a whole number from 0 to 9007199254740991."));
    }
    let has = |j: usize, i: usize| match &input.predictors[j] {
        Predictor::Numbers { values } => values[i].is_some(),
        Predictor::Levels { codes, .. } => codes[i].is_some(),
    };
    let some: Vec<bool> = (0..rows).map(|i| (0..p).any(|j| has(j, i))).collect();
    let judged_by_groups = input.validation != "none" && input.groups.is_some();
    let grouped = |i: usize| !judged_by_groups || input.groups.as_ref().is_some_and(|groups| groups[i].is_some());
    let mut used: Vec<usize> = (0..rows).filter(|&i| given[i] && some[i] && grouped(i)).collect();
    let n = used.len();
    let left_out = given.iter().filter(|g| **g).count() - n;
    if n < 4 {
        return Err(err(format!("There are too few rows with a response and a predictor: 4 or more are needed, and there are {n}.")));
    }
    if n > MOST_ROWS {
        return Err(err(format!("A decision tree takes at most {MOST_ROWS} rows.")));
    }
    let choice = match input.size.as_str() {
        "one-se" => Choice::OneError,
        "smallest" => Choice::Least,
        "leaves" => match input.leaves.filter(|leaves| (1..=MOST_LEAVES).contains(leaves)) {
            Some(most) => Choice::Leaves(most),
            None => return Err(err(format!("Choose 1 to {MOST_LEAVES} leaves."))),
        },
        other => return Err(err(format!("Unknown way to choose the size: {other}."))),
    };
    if input.validation != "none" && !(3..=50).contains(&input.folds) {
        return Err(err("Choose 3 to 50 folds."));
    }
    let trees = if input.validation == "none" { 1 } else { trees_grown(input.folds, choice, input.validation == "folds") };
    // Every subset of a category's levels is tried for three classes or more.
    let heavy = if input.class_count > 2 { 8 } else { 1 };
    let weigh = |predictor: &Predictor| if matches!(predictor, Predictor::Levels { .. }) { heavy } else { 1 };
    if n * input.predictors.iter().map(weigh).sum::<usize>() * trees > MOST_WORK {
        return Err(err("That is too much work: use fewer rows, predictors or folds."));
    }
    let groups: Option<Vec<u32>> = input
        .groups
        .as_ref()
        .filter(|_| judged_by_groups)
        .map(|groups| renumbered(&used.iter().filter_map(|&i| groups[i]).collect::<Vec<_>>()));

    let response = response(input, &used)?;
    let open: Vec<usize> = (0..rows).filter(|&i| !given[i] && some[i]).collect();
    let predicted_of = open.len();
    used.extend(open.iter().take(MOST_PREDICTED));
    let table = Table::new(columns(&input.predictors, &used)?);
    let everyone = table.rows();

    // The folds that choose the size, on the rows the tree is grown on, and the rows that judge it.
    let seed = &mut NumpyRandom::new(input.seed as u128);
    let group_count = groups.as_ref().map_or(n, |g| g.iter().max().map_or(0, |&g| g as usize + 1));
    let what = if groups.is_some() { "groups" } else { "rows" };
    let mut fold = vec![0; n];
    let mut inner = 0;
    match input.validation.as_str() {
        "none" => {}
        "folds" => {
            if group_count < input.folds {
                return Err(err(format!("There are {group_count} {what}, too few for {} folds.", input.folds)));
            }
            fold = folds::deal(n, input.folds, response.classes(), groups.as_deref(), seed);
            inner = input.folds;
        }
        "held" => {
            if !(input.share > 0.0 && input.share < 1.0) {
                return Err(err("The share of rows held out must be between 0 and 1."));
            }
            if group_count < 3 {
                return Err(err("Holding rows out by group needs at least 3 groups."));
            }
            let held = ((input.share * n as f64 + 0.5).floor() as usize).clamp(1, n - 2);
            let out = folds::hold_out(n, held, response.classes(), groups.as_deref(), seed);
            // Folds of what is left choose the size, so that the rows held out judge and no more.
            let stay: Vec<usize> = (0..n).filter(|&i| !out[i]).collect();
            let of = |codes: &[u32]| stay.iter().map(|&i| codes[i]).collect::<Vec<_>>();
            let their_groups = groups.as_ref().map(|groups| renumbered(&of(groups)));
            let units = their_groups.as_ref().map_or(stay.len(), |g| g.iter().max().map_or(0, |&g| g as usize + 1));
            if units < 2 {
                return Err(err("Too few groups are left to grow the tree on: hold out fewer rows, or take folds."));
            }
            inner = input.folds.min(units);
            let dealt = folds::deal(stay.len(), inner, response.classes().map(of).as_deref(), their_groups.as_deref(), seed);
            fold = vec![OUT; n];
            stay.iter().zip(dealt).for_each(|(&i, f)| fold[i] = f);
        }
        other => return Err(err(format!("Unknown validation: {other}."))),
    }
    let grown_on: Vec<usize> = (0..n).filter(|&i| fold[i] != OUT).collect();
    let alike = match &response {
        Response::Numbers { y, .. } => grown_on.iter().all(|&i| y[i] == y[grown_on[0]]),
        Response::Classes { y, .. } => grown_on.iter().all(|&i| y[i] == y[grown_on[0]]),
    };
    if alike {
        return Err(err("The rows left to grow the tree on all have the same response: hold out fewer rows, or take folds."));
    }

    // The tree, the smaller ones it prunes back to and each size's error on the rows that had no part in it.
    let options = Options {
        max_depth: input.max_depth.unwrap_or(u32::MAX),
        min_split: input.min_split,
        min_leaf: input.min_leaf,
        ..Options::default()
    };
    let mut fitter = Fitter { table: &table, response: &response, options, work: Workspace::default() };
    let by = Folds { of: &fold, count: inner, groups: groups.as_deref() };
    let planted = if inner > 0 { fitter.plant(&by, choice, input.validation == "folds") } else { fitter.whole(&by, choice) };
    let Planted { full, first, losses, chosen, tree, nested } = planted;
    let steps = &full.pruning.steps[first..];
    let alphas: Vec<f64> = steps.iter().map(|step| step.alpha).collect();
    let own_judge = Judge::new(&full, &alphas);
    let k = steps.len();
    // A number's errors are told against that of guessing the mean, the tree of one leaf.
    let mut errors: Option<Vec<(f64, f64)>> = None;
    if inner > 0 {
        let guess = if response.classes().is_none() { losses[k - 1].0 } else { 1.0 };
        if guess == 0.0 {
            return Err(err("The rows held out all have the value guessing the mean gives, so they cannot judge a tree."));
        }
        errors = Some(losses.iter().map(|(e, se)| (e / guess, se / guess)).collect());
    }
    let best = errors.as_ref().map(|errors| smallest(errors, false));
    let limit = best.zip(errors.as_ref()).map(|(best, errors)| errors[best].0 + errors[best].1);

    // How the chosen tree does on its own rows, and on rows that had no part in it or in its size: each
    // fold's by the tree the same choice makes without them, or those held out.
    let (fitted, own_values) = answered(&table, &response, &grown_on, &|_| &tree);
    let judged: Vec<usize> = match input.validation.as_str() {
        "none" => vec![],
        "folds" => (0..n).collect(),
        _ => (0..n).filter(|&i| fold[i] == OUT).collect(),
    };
    let (mut tested, mut test_values, mut gain) = (Value::Null, vec![], Value::Null);
    if !judged.is_empty() {
        let of = |row: usize| if nested.is_empty() { &tree } else { &nested[fold[row] as usize] };
        (tested, test_values) = answered(&table, &response, &judged, &of);
        // Beside one simple guess for them all, the mean or the commonest class of the rows the tree is
        // grown on. Each fold's own would be drawn away from the very rows it is judged on: with as many
        // of one class as of the other, the folds left always have fewer of the class the fold out has more of.
        let guess = tree.nodes[0].value;
        let theirs: Vec<f64> = judged.iter().map(|&row| response.loss(row, guess)).collect();
        let less: Vec<f64> =
            judged.iter().zip(&theirs).zip(&test_values).map(|((&row, theirs), &own)| theirs - response.loss(row, own)).collect();
        let theirs = fsum(theirs.iter().copied()) / judged.len() as f64;
        if response.classes().is_none() && theirs == 0.0 {
            return Err(err("The rows held out all have the value guessing the mean gives, so they cannot judge a tree."));
        }
        let of_judged: Option<Vec<u32>> = groups.as_ref().map(|groups| judged.iter().map(|&row| groups[row]).collect());
        let (value, error) = mean_with_error(&less, of_judged.as_deref());
        // A number's as a share of the error of guessing.
        let whole = if response.classes().is_none() { theirs } else { 1.0 };
        gain = json!({ "value": value / whole, "error": error.map(|e| e / whole) });
    }
    let restore = |v: f64| match &response {
        Response::Numbers { origin, unit, .. } => origin + ldexp(v, *unit),
        Response::Classes { .. } => v,
    };
    let points = match &response {
        Response::Numbers { .. } => {
            let (rows, values) = if judged.is_empty() { (&grown_on, &own_values) } else { (&judged, &test_values) };
            let numbers = input.numbers.as_ref().expect("numbers");
            let every = rows.len().div_ceil(MOST_POINTS);
            let points: Vec<Value> =
                (0..rows.len()).step_by(every).map(|i| json!([used[rows[i]], numbers[used[rows[i]]], restore(values[i])])).collect();
            json!({ "every": every, "at": points })
        }
        Response::Classes { .. } => Value::Null,
    };

    // The values on either side of each question, and how many rows lack one.
    let mut sides = vec![(f64::NEG_INFINITY, f64::INFINITY, 0usize); tree.nodes.len()];
    for &row in &grown_on {
        let mut node = 0;
        while let Some(next) = tree.child(&table, node, row) {
            let split = tree.nodes[node].split.as_ref().expect("a split");
            let column = table.column(split.predictor as usize);
            if column.missing(row) {
                sides[node].2 += 1;
            } else if let (Column::Numbers(values), Rule::AtMost(at)) = (column, split.rule) {
                if values[row] <= at {
                    sides[node].0 = sides[node].0.max(values[row]);
                } else {
                    sides[node].1 = sides[node].1.min(values[row]);
                }
            }
            node = next;
        }
    }
    let nodes: Vec<Value> = tree
        .nodes
        .iter()
        .enumerate()
        .map(|(t, node)| {
            let question = node.split.as_ref().map(|split| {
                let mut question = json!({
                    "predictor": split.predictor, "left": node.left, "right": node.right, "missingLeft": split.missing_left,
                    "missing": sides[t].2, "gain": node.gain / tree.nodes[0].impurity,
                });
                match split.rule {
                    Rule::AtMost(at) => {
                        question["at"] = json!(at);
                        question["below"] = json!(sides[t].0);
                        question["above"] = json!(sides[t].1);
                    }
                    Rule::In { left, present } => {
                        let bits = |set: u64| (0..64).filter(|k| set >> k & 1 == 1).collect::<Vec<_>>();
                        question["in"] = json!(bits(left & present));
                        question["present"] = json!(bits(present));
                        question["othersLeft"] = json!(split.larger_left);
                    }
                    Rule::Recorded => question["recorded"] = json!(true),
                }
                question
            });
            let mut out =
                json!({ "parent": (t > 0).then_some(node.parent), "depth": node.depth, "count": node.count, "question": question });
            match &response {
                Response::Numbers { unit, .. } => {
                    out["mean"] = json!(finite(restore(node.value)));
                    out["sd"] = json!(finite(ldexp((node.impurity / f64::from(node.count)).sqrt(), *unit)));
                }
                Response::Classes { .. } => {
                    out["class"] = json!(node.value as usize);
                    out["counts"] = json!(tree.class_counts(t));
                    out["shares"] = json!(tree.shares(t).collect::<Vec<_>>());
                }
            }
            out
        })
        .collect();

    // What each predictor's questions explain.
    let importance = tree.importance(p);
    let total = fsum(importance.iter().copied());
    let importance: Vec<f64> = importance.iter().map(|v| if total > 0.0 { v / total } else { 0.0 }).collect();

    // The rows to predict, and which of their values the tree's rows never came near.
    let known: Vec<(f64, f64, u64)> = (0..p)
        .map(|j| match table.column(j) {
            Column::Numbers(values) => grown_on
                .iter()
                .map(|&i| values[i])
                .filter(|v| !v.is_nan())
                .fold((f64::INFINITY, f64::NEG_INFINITY, 0), |(lo, hi, _), v| (lo.min(v), hi.max(v), 0)),
            Column::Levels { codes, .. } => {
                (0.0, 0.0, grown_on.iter().map(|&i| codes[i]).filter(|&c| c != MISSING).fold(0, |set, c| set | 1 << c))
            }
        })
        .collect();
    let predicted: Vec<Value> = (n..everyone)
        .map(|row| {
            let leaf = tree.leaf(&table, row);
            let beyond: Vec<usize> = (0..p)
                .filter(|&j| match table.column(j) {
                    Column::Numbers(values) => values[row] < known[j].0 || values[row] > known[j].1,
                    Column::Levels { codes, .. } => codes[row] != MISSING && known[j].2 >> codes[row] & 1 == 0,
                })
                .collect();
            json!({ "row": used[row], "leaf": leaf, "beyond": beyond })
        })
        .collect();

    // Each size's error on the tree's own rows, from its leaves.
    let mut own_error = vec![0.0; k];
    for (t, &from) in own_judge.from.iter().enumerate() {
        // A node is a leaf from its own step until a node above it is one.
        let mut up = own_judge.tree.nodes[t].parent;
        let mut end = k;
        while up != statlab_core::trees::NONE {
            end = end.min(own_judge.from[up as usize]);
            up = own_judge.tree.nodes[up as usize].parent;
        }
        let own = risk(&own_judge.tree, t);
        own_error[from.min(end)..end].iter_mut().for_each(|sum| *sum += own);
    }
    let whole = if tree.classes == 0 { full.tree.nodes[0].impurity } else { full.weight };
    let table_of: Vec<Value> = (0..k)
        .map(|i| {
            let alpha = alphas[i] / whole;
            json!({
                "leaves": steps[i].leaves, "alpha": alpha, "own": own_error[i] / whole,
                "error": errors.as_ref().map(|e| e[i].0), "se": errors.as_ref().map(|e| e[i].1),
            })
        })
        .collect();
    let (chances, weights, class_counts) = match &response {
        Response::Numbers { .. } => (Value::Null, Value::Null, Value::Null),
        Response::Classes { y, chances, weight, .. } => {
            let mut of = vec![0u32; chances.len()];
            y.iter().for_each(|&c| of[c as usize] += 1);
            (json!(chances), json!(weight), json!(of))
        }
    };
    Ok(json!({
        "n": n,
        "leftOut": left_out,
        "grownOn": grown_on.len(),
        "judgedOn": judged.len(),
        "folds": (inner > 0).then_some(inner),
        "classCounts": class_counts,
        "chances": chances,
        "weights": weights,
        "full": { "leaves": full.pruning.steps[0].leaves, "grown": full.tree.leaves(), "depth": full.tree.depth(), "sizes": full.pruning.steps.len() },
        "sizes": table_of,
        "best": best,
        "limit": limit,
        "chosen": chosen,
        "nodes": nodes,
        "importance": importance,
        "fitted": fitted,
        "tested": tested,
        "gain": gain,
        "points": points,
        "predicted": predicted,
        "predictedOf": predicted_of,
    }))
}
