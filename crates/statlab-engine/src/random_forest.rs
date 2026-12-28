//! Random forest (P12): many trees, each grown on a bootstrap sample of the rows with a few of the
//! predictors, drawn at random, tried at each split, averaged (Breiman, "Random forests", Machine
//! Learning 45, 2001, pp. 5-32). For a number the forest answers the mean of its trees' answers; for
//! classes the mean of their shares, and predicts the class with the largest.
//!
//! - The trees are [`statlab_core::trees`]'s, grown without limits but the smallest leaf. Each is
//!   used and dropped, so a forest needs no more room than its data.
//! - A row's out-of-bag answer is the mean over the trees whose sample left the row out. Those rows
//!   are new to these trees, so their error is an honest one. Folds or held-out rows, when asked for,
//!   judge forests grown without them.
//! - Permutation importance: in each tree, the left-out rows trade a predictor's values among
//!   themselves; the forest's out-of-bag answers are worked again from those, and the importance is
//!   what R² loses, or the average margin (the share of a row's own class less the largest other
//!   share). Its standard error comes from the rows' own losses, so a predictor of no use can be told
//!   from one of little.
//! - Partial dependence (Friedman, "Greedy function approximation: a gradient boosting machine", The
//!   Annals of Statistics 29, 2001, pp. 1189-1232): the forest's mean answer if every row had the
//!   same value of one predictor.
//! - Every draw is NumPy's: the folds from `default_rng(seed)`, the forest from
//!   `default_rng([seed, 1])` and the forest without fold k from `default_rng([seed, 2 + k])`.
//! - Numbers are worked in units of a power of two, and less their first value where every
//!   difference from it is exact, so that values near 1e±150 or a billion off keep their digits.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::numpy_random::NumpyRandom;
use statlab_core::pymath::ldexp;
use statlab_core::sum::fsum;
use statlab_core::trees::accuracy::{self, confusion, log_loss, roc};
use statlab_core::trees::forest::{
    Answers, Average, Dependence, Forest, Grid, MOST_GRID, Path, Reach, grow_forest, largest, leaf_of, leaf_with, left_out, margin,
};
use statlab_core::trees::{Column, MAX_LEVELS, MISSING, Table, Target, Workspace, folds, unit};

use crate::EngineError;
use crate::anova::t_two_sided;

/// The most trees.
pub const MOST_TREES: usize = 3000;
/// The most predictors.
pub const MOST_PREDICTORS: usize = 200;
/// The most classes.
pub const MOST_CLASSES: usize = 20;
/// The fewest rows to grow a forest on.
pub const FEWEST_ROWS: usize = 10;
/// The most rows, those to predict included.
pub const MOST_ROWS: usize = 100_000;
/// The most work, about a minute of it: the rows of every forest grown × their trees × what a
/// row costs a tree, the predictors (each node parts its rows in every predictor's order), those tried
/// at a split and 10 for its way down and back.
pub const MOST_WORK: f64 = 2.5e8;
const WAY_DOWN: usize = 10;
/// Rows × predictors × numbers in an answer, past which the importances need too much room.
const MOST_CELLS: usize = 10_000_000;
/// The most rows without a response predicted.
pub const MOST_NEW: usize = 1000;
/// The most points of the plot of predictions against what happened.
pub const MOST_POINTS: usize = 2000;
/// The most predictors whose partial dependence is given.
pub const MOST_SHAPES: usize = 6;
/// The most rows partial dependence is averaged over.
pub const MOST_AVERAGED: usize = 1000;
/// The most points of a line of partial dependence.
const LINE: usize = 41;
/// The most points of the chart of the error by trees.
const CURVE: usize = 100;
/// The most points of the ROC curve given; its area is from them all.
const ROC_POINTS: usize = 200;
/// How many of the largest misses are listed.
const MISSES: usize = 10;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RandomForestInput {
    /// The response's classes; none for a number.
    #[serde(default)]
    pub classes: Option<usize>,
    /// Each row's number, or its class's place; null in a row to predict.
    pub response: Vec<Option<f64>>,
    /// With two classes, the place of the one whose chance the ROC curve scores.
    #[serde(default)]
    pub event: Option<usize>,
    /// The predictors: numbers first, then categories.
    #[serde(default)]
    pub numbers: Vec<Vec<Option<f64>>>,
    #[serde(default)]
    pub categories: Vec<Categories>,
    /// Rows of the same group stay together in the samples and folds.
    #[serde(default)]
    pub groups: Option<Vec<Option<u32>>>,
    pub trees: usize,
    /// The predictors tried at each split; null for √p with classes and p/3 with a number.
    #[serde(default)]
    pub tries: Option<usize>,
    /// The smallest leaf; null for 1 with classes and 5 with a number.
    #[serde(default)]
    pub min_leaf: Option<u32>,
    /// With classes: "data", every row counting the same, or "equal", every class: a row then weighs
    /// N/(K·Nₖ), in the trees and in the errors alike.
    pub prior: String,
    /// "oob", "folds" or "held" (a share held out).
    pub validation: String,
    pub folds: usize,
    pub share: f64,
    pub seed: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Categories {
    pub codes: Vec<Option<u32>>,
    pub levels: usize,
}

fn err(message: impl Into<String>) -> EngineError {
    EngineError::new(message)
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// The default number of predictors to try: √p for classes and p/3 for a number, rounded down, at
/// least 1.
pub fn default_tries(predictors: usize, classes: bool) -> usize {
    if classes { predictors.isqrt().max(1) } else { (predictors / 3).max(1) }
}

/// The response on the scale the trees work in.
struct Response {
    /// Each table row's number less `shift`, over 2^`power`; 0 in a row to predict.
    y: Vec<f64>,
    shift: f64,
    power: i32,
    /// Each table row's class.
    codes: Vec<u32>,
    classes: usize,
    equal: bool,
    /// What a row of each class weighs in the errors.
    weight: Vec<f64>,
}

impl Response {
    fn width(&self) -> usize {
        self.classes.max(1)
    }

    /// A number back in its own units.
    fn back(&self, v: f64) -> f64 {
        ldexp(v + self.shift, self.power)
    }

    /// A distance back in its own units.
    fn size(&self, v: f64) -> f64 {
        ldexp(v, self.power)
    }

    /// Each class's weight from the rows a forest is grown on.
    fn weights(&self, rows: &[u32]) -> Vec<f64> {
        let mut counts = vec![0u32; self.classes];
        for &row in rows.iter().filter(|_| self.classes > 0) {
            counts[self.codes[row as usize] as usize] += 1;
        }
        let share = rows.len() as f64 / self.classes.max(1) as f64;
        counts.iter().map(|&count| if self.equal && count > 0 { share / f64::from(count) } else { 1.0 }).collect()
    }

    fn target<'a>(&'a self, weight: &'a [f64]) -> Target<'a> {
        if self.classes > 0 { Target::Classes { y: &self.codes, weight } } else { Target::Numbers { y: &self.y, weight: None, flat: 0.0 } }
    }

    /// What a row loses by an answer: its squared miss, or its weight when its class is not the one
    /// predicted.
    fn loss(&self, row: usize, answer: &[f64]) -> f64 {
        if self.classes > 0 {
            let own = self.codes[row] as usize;
            if largest(answer) == own { 0.0 } else { self.weight[own] }
        } else {
            (self.y[row] - answer[0]) * (self.y[row] - answer[0])
        }
    }
}

/// How an answer for each of some rows did.
struct Judged {
    rows: Vec<usize>,
    answers: Vec<Vec<f64>>,
}

impl Judged {
    fn fit(&self, response: &Response, event: Option<usize>) -> Value {
        let n = self.rows.len();
        if n == 0 {
            return Value::Null;
        }
        if response.classes == 0 {
            let y: Vec<f64> = self.rows.iter().map(|&row| response.y[row]).collect();
            let fit: Vec<f64> = self.answers.iter().map(|answer| answer[0]).collect();
            let fit = accuracy::numbers(&y, &fit);
            return json!({
                "n": n,
                "r2": finite(fit.r2),
                "rmse": finite(response.size(fit.rmse)),
                "mae": finite(response.size(fit.mae)),
            });
        }
        let own: Vec<f64> = self.rows.iter().zip(&self.answers).map(|(&row, answer)| answer[response.codes[row] as usize]).collect();
        let losses: Vec<f64> = self.rows.iter().zip(&self.answers).map(|(&row, answer)| response.loss(row, answer)).collect();
        let wrong = losses.iter().filter(|loss| **loss > 0.0).count();
        let error = fsum(losses) / n as f64;
        let area = event.and_then(|event| self.roc(response, event)).map(|curve| curve.area);
        json!({ "n": n, "wrong": wrong, "error": error, "logLoss": log_loss(&own), "area": area })
    }

    fn roc(&self, response: &Response, event: usize) -> Option<accuracy::Roc> {
        let truth: Vec<bool> = self.rows.iter().map(|&row| response.codes[row] as usize == event).collect();
        // Shares alike in exact arithmetic can part in their last bits.
        let score: Vec<f64> = self.answers.iter().map(|answer| (answer[event] * 1e12).round_ties_even()).collect();
        roc(&truth, &score)
    }
}

/// The mean of some rows' numbers and its standard error, whole groups varying together.
pub(crate) fn mean_with_error(values: &[f64], groups: Option<&[u32]>) -> (f64, Option<f64>) {
    let n = values.len() as f64;
    let mean = fsum(values.iter().copied()) / n;
    let mut sums: Vec<f64> = Vec::new();
    match groups {
        Some(groups) => {
            sums.resize(groups.iter().max().map_or(0, |&g| g as usize + 1), 0.0);
            for (v, &g) in values.iter().zip(groups) {
                sums[g as usize] += v - mean;
            }
            let mut seen = vec![false; sums.len()];
            groups.iter().for_each(|&g| seen[g as usize] = true);
            sums = sums.into_iter().zip(seen).filter(|(_, seen)| *seen).map(|(sum, _)| sum).collect();
        }
        None => sums.extend(values.iter().map(|v| v - mean)),
    }
    let units = sums.len() as f64;
    let error = (units > 1.0).then(|| (units / (units - 1.0) * fsum(sums.iter().map(|s| s * s))).sqrt() / n);
    (mean, error)
}

/// NumPy's quantile (its default, linear) of numbers sorted already.
fn quantile(sorted: &[f64], q: f64) -> f64 {
    let place = (sorted.len() - 1) as f64 * q;
    let (low, part) = (place.floor(), place - place.floor());
    let (a, b) = (sorted[low as usize], sorted[(low as usize + 1).min(sorted.len() - 1)]);
    if part >= 0.5 { b - (b - a) * (1.0 - part) } else { a + (b - a) * part }
}

/// The values of a predictor its dependence is worked at: numbers at evenly spaced ranks among the
/// rows' values, the first and last among them, each once; or every level the rows have.
fn grid(table: &Table, predictor: usize, rows: &[u32]) -> Grid {
    match table.column(predictor) {
        Column::Numbers(values) => {
            let mut have: Vec<f64> = rows.iter().map(|&row| values[row as usize]).filter(|v| !v.is_nan()).collect();
            have.sort_unstable_by(f64::total_cmp);
            let mut distinct = have.clone();
            distinct.dedup();
            if distinct.len() > LINE {
                let last = have.len() - 1;
                distinct = (0..LINE).map(|i| have[i * last / (LINE - 1)]).collect();
                distinct.dedup();
            }
            Grid::Numbers(distinct)
        }
        Column::Levels { codes, levels } => {
            let mut seen = vec![false; *levels];
            rows.iter().map(|&row| codes[row as usize]).filter(|&code| code != MISSING).for_each(|code| seen[code as usize] = true);
            Grid::Levels((0..*levels as u32).filter(|&code| seen[code as usize]).collect())
        }
    }
}

/// At most `most` of n places, evenly spaced from the first on.
fn spread_out(n: usize, most: usize) -> Vec<usize> {
    if n <= most { (0..n).collect() } else { (0..most).map(|i| i * n / most).collect() }
}

/// What the main forest is asked, added up tree by tree.
struct Gathered {
    /// The rows out of each tree's sample, and all the rows by every tree.
    out: Average,
    every: Average,
    /// For each predictor, what trading its values adds to each row's out-of-bag total.
    traded: Vec<Vec<f64>>,
    /// The fall in impurity each predictor's splits brought.
    impurity: Vec<f64>,
    curve: Vec<(usize, f64)>,
    /// The left-out rows' losses in each tree alone, and how many there were.
    alone: (f64, u64),
    leaves: u64,
    depth: u32,
    /// Each new row's answer by each tree, for numbers.
    spread: Vec<Vec<f64>>,
}

/// Adds the answers of the forest grown on the `learned` rows, those outside fold k, for the `judged`
/// ones to `into`, tree by tree.
#[allow(clippy::too_many_arguments)]
fn grown_without(
    table: &Table,
    response: &Response,
    learned: &[u32],
    judged: &[u32],
    groups: Option<&[u32]>,
    forest: &Forest,
    seed: u32,
    k: usize,
    work: &mut Workspace,
    into: &mut Average,
) {
    let mut rng = NumpyRandom::new(u128::from(seed) + (2 + k as u128) * (1 << 32));
    let weight = response.weights(learned);
    let target = response.target(&weight);
    grow_forest(table, &target, learned, groups, forest, &mut rng, work, |_, tree, _, _, _| {
        let answers = Answers::of(tree);
        for &row in judged {
            into.add(row as usize, answers.at(tree.leaf(table, row as usize)));
        }
    });
}

// P12: model comparison.

/// The trees of a forest by the command's default.
pub(crate) const DEFAULT_TREES: usize = 300;

/// The command's default forest judged by the folds given, and grown on every row: each table row's answer
/// (a number, or the classes' shares) from the forest that did not learn from its fold, for the rows with
/// a response, and from the forest of all of them, for every row. `values` are those rows' numbers or
/// class codes.
pub(crate) fn by_folds(
    table: &Table,
    values: &[f64],
    classes: usize,
    groups: Option<&[u32]>,
    fold: &[u32],
    folds: usize,
    seed: u32,
) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let (n, p) = (values.len(), table.predictors());
    let response = respond(values, table.rows(), classes, false);
    let forest = Forest { trees: DEFAULT_TREES, tries: default_tries(p, classes > 0), min_leaf: if classes > 0 { 1 } else { 5 } };
    let mut work = Workspace::default();
    let rows: Vec<u32> = (0..n as u32).collect();
    let mut judged = Average::new(n, response.width());
    for k in 0..folds {
        let (out, learned): (Vec<u32>, Vec<u32>) = rows.iter().partition(|&&row| fold[row as usize] == k as u32);
        grown_without(table, &response, &learned, &out, groups, &forest, seed, k, &mut work, &mut judged);
    }
    // The forest of all the rows, with the draws the command makes to trade the left-out rows' values
    // for its importances, so that it is the command's own.
    let mut every = Average::new(table.rows(), response.width());
    let weight = response.weights(&rows);
    let mut rng = NumpyRandom::new(u128::from(seed) + (1 << 32));
    grow_forest(table, &response.target(&weight), &rows, groups, &forest, &mut rng, &mut work, |_, tree, counts, work, rng| {
        let answers = Answers::of(tree);
        for row in 0..table.rows() {
            every.add(row, answers.at(leaf_of(tree, table, work, row)));
        }
        let out = left_out(&rows, counts).len();
        let mut asked = vec![false; p];
        tree.nodes.iter().filter_map(|node| node.split.as_ref()).for_each(|split| asked[split.predictor as usize] = true);
        for _ in asked.iter().filter(|asked| **asked) {
            folds::permutation(out, rng);
        }
    });
    let answers = |average: &Average| -> Vec<Vec<f64>> {
        (0..average.trees.len())
            .map(|row| {
                let mean = average.mean(row).expect("every tree answers");
                if classes > 0 { mean } else { vec![response.back(mean[0])] }
            })
            .collect()
    };
    (answers(&judged), answers(&every))
}

pub fn random_forest(input: &RandomForestInput) -> Result<Value, EngineError> {
    let total = input.response.len();
    let p = input.numbers.len() + input.categories.len();
    let classes = input.classes.unwrap_or(0);
    if input.classes.is_some() && !(2..=MOST_CLASSES).contains(&classes) {
        return Err(err(format!("Choose a response with 2 to {MOST_CLASSES} classes.")));
    }
    if !(1..=MOST_PREDICTORS).contains(&p) {
        return Err(err(format!("Choose 1 to {MOST_PREDICTORS} predictors.")));
    }
    if total > MOST_ROWS {
        return Err(err(format!("A random forest takes at most {MOST_ROWS} rows.")));
    }
    let long = |len: usize| len != total;
    if input.numbers.iter().any(|v| long(v.len()))
        || input.categories.iter().any(|c| long(c.codes.len()))
        || input.groups.as_ref().is_some_and(|g| long(g.len()))
    {
        return Err(err("Every column must have as many rows as the response."));
    }
    if input.categories.iter().any(|c| c.levels > MAX_LEVELS || c.codes.iter().flatten().any(|&code| code as usize >= c.levels)) {
        return Err(err(format!("A categorical predictor has at most {MAX_LEVELS} levels.")));
    }
    if !(1..=MOST_TREES).contains(&input.trees) {
        return Err(err(format!("Give 1 to {MOST_TREES} trees.")));
    }
    let tries = input.tries.unwrap_or_else(|| default_tries(p, classes > 0));
    if !(1..=p).contains(&tries) {
        return Err(err("Try at least 1 predictor at each split, and no more than there are."));
    }
    let min_leaf = input.min_leaf.unwrap_or(if classes > 0 { 1 } else { 5 });
    if min_leaf == 0 {
        return Err(err("The smallest leaf must have at least 1 row."));
    }
    let equal = match input.prior.as_str() {
        "data" => false,
        "equal" => true,
        other => return Err(err(format!("Unknown prior chances: {other}."))),
    };
    if input.event.is_some_and(|event| classes != 2 || event > 1) {
        return Err(err("The event is one of two classes."));
    }
    if classes > 0 && input.response.iter().flatten().any(|&v| !(v >= 0.0 && v < classes as f64 && v.fract() == 0.0)) {
        return Err(err("Every column must have as many rows as the response."));
    }

    // The rows to learn from, and those to predict; a row needs one predictor's value at least.
    let number = |v: &Option<f64>| v.filter(|v| v.is_finite());
    let known = |i: usize| input.numbers.iter().any(|v| number(&v[i]).is_some()) || input.categories.iter().any(|c| c.codes[i].is_some());
    let grouped = |i: usize| input.groups.as_ref().is_none_or(|g| g[i].is_some());
    let used: Vec<usize> = (0..total).filter(|&i| number(&input.response[i]).is_some() && known(i) && grouped(i)).collect();
    let open: Vec<usize> = (0..total).filter(|&i| number(&input.response[i]).is_none() && known(i)).collect();
    let left = input.response.iter().filter(|v| number(v).is_some()).count() - used.len();
    let n = used.len();
    if n < FEWEST_ROWS {
        return Err(err(format!("A random forest needs at least {FEWEST_ROWS} rows with a response and a predictor.")));
    }
    let new = &open[..open.len().min(MOST_NEW)];

    // One table: the rows to learn from, 0 to n − 1, then the new ones.
    let order: Vec<usize> = used.iter().chain(new).copied().collect();
    let mut columns: Vec<Column> =
        input.numbers.iter().map(|v| Column::Numbers(order.iter().map(|&i| number(&v[i]).unwrap_or(f64::NAN)).collect())).collect();
    columns.extend(
        input
            .categories
            .iter()
            .map(|c| Column::Levels { codes: order.iter().map(|&i| c.codes[i].unwrap_or(MISSING)).collect(), levels: c.levels }),
    );
    if columns.iter().any(|column| (0..n).all(|row| column.missing(row))) {
        return Err(err("A predictor has no values in the rows with a response."));
    }
    let values: Vec<f64> = used.iter().map(|&i| number(&input.response[i]).unwrap_or(0.0)).collect();
    if values.iter().all(|v| *v == values[0]) {
        return Err(err("Every value of the response is the same, so there is nothing to predict."));
    }
    let response = respond(&values, order.len(), classes, equal);

    // Groups' codes among the rows to learn from, from 0 in rising order.
    let groups: Option<Vec<u32>> = input.groups.as_ref().map(|g| {
        let own: Vec<u32> = used.iter().map(|&i| g[i].unwrap_or(0)).collect();
        let mut names = own.clone();
        names.sort_unstable();
        names.dedup();
        own.iter().map(|code| names.partition_point(|name| name < code) as u32).collect()
    });
    let units = groups.as_ref().map_or(n, |g| g.iter().max().map_or(0, |&g| g as usize + 1));
    if units < 3 {
        return Err(err("Choose a column of groups with at least 3 groups."));
    }

    // The forests to grow: the one described, and one for each fold or for the rows held out.
    let judges: Vec<Vec<bool>> = match input.validation.as_str() {
        "oob" => Vec::new(),
        "folds" => {
            if !(2..=50).contains(&input.folds) {
                return Err(err("Choose 2 to 50 folds."));
            }
            if input.folds > units {
                return Err(err("There are fewer rows, or groups of rows, than folds."));
            }
            let codes = (classes > 0).then(|| &response.codes[..n]);
            let of = folds::deal(n, input.folds, codes, groups.as_deref(), &mut NumpyRandom::new(input.seed.into()));
            (0..input.folds as u32).map(|k| of.iter().map(|&fold| fold == k).collect()).collect()
        }
        "held" => {
            if !(input.share > 0.0 && input.share < 1.0) {
                return Err(err("The share of rows held out must be between 0 and 1."));
            }
            let held = ((input.share * n as f64 + 0.5).floor() as usize).clamp(1, n - 1);
            let codes = (classes > 0).then(|| &response.codes[..n]);
            vec![folds::hold_out(n, held, codes, groups.as_deref(), &mut NumpyRandom::new(input.seed.into()))]
        }
        other => return Err(err(format!("Unknown validation: {other}."))),
    };
    let grown: usize = n + judges.iter().map(|judge| judge.iter().filter(|out| !**out).count()).sum::<usize>();
    if grown as f64 * input.trees as f64 * (p + tries + WAY_DOWN) as f64 > MOST_WORK {
        return Err(err(
            "This forest would take too long here. Grow fewer trees, use fewer rows or predictors, or judge it on the rows its trees left out.",
        ));
    }
    if n * p * response.width() > MOST_CELLS {
        return Err(err("This forest would need too much memory here. Use fewer rows or predictors."));
    }

    let table = Table::new(columns);
    let forest = Forest { trees: input.trees, tries, min_leaf };
    let rows: Vec<u32> = (0..n as u32).collect();
    let mut work = Workspace::default();

    // The forest described: its rows are all of them.
    let averaged: Vec<u32> = spread_out(n, MOST_AVERAGED).into_iter().map(|i| i as u32).collect();
    let grids: Vec<Grid> = (0..p).map(|j| grid(&table, j, &rows)).collect();
    debug_assert!(grids.iter().all(|g| g.len() <= MOST_GRID));
    let mut shapes = Dependence::new(grids, response.width());
    let gathered = gather(&table, &response, &rows, groups.as_deref(), &forest, input.seed, &mut shapes, &averaged, &mut work);

    // How it did: on its own rows, out of bag, and on the rows folds or a held-out share judged.
    let judge = |average: &Average| {
        let (rows, answers) = (0..n).filter_map(|row| Some((row, average.mean(row)?))).unzip();
        Judged { rows, answers }
    };
    let out = judge(&gathered.out);
    if out.rows.is_empty() {
        return Err(err("Every tree's sample held every row, so none can judge the forest. Grow more trees."));
    }
    let mut validated = Average::new(n, response.width());
    for (k, held) in judges.iter().enumerate() {
        let (judged, learned): (Vec<u32>, Vec<u32>) = rows.iter().partition(|&&row| held[row as usize]);
        if judged.is_empty() || learned.is_empty() {
            return Err(err("There are fewer rows, or groups of rows, than folds."));
        }
        grown_without(&table, &response, &learned, &judged, groups.as_deref(), &forest, input.seed, k, &mut work, &mut validated);
    }
    let judged = if judges.is_empty() { judge(&gathered.out) } else { judge(&validated) };

    // Against the simplest guess: the mean, or the commonest class (the first of those alike), of
    // the rows judged.
    let m = judged.rows.len();
    let guess: Vec<f64> = if classes > 0 {
        let mut counts = vec![0u32; classes];
        judged.rows.iter().for_each(|&row| counts[response.codes[row] as usize] += 1);
        let weighed: Vec<f64> = counts.iter().zip(&response.weight).map(|(&count, weight)| f64::from(count) * weight).collect();
        let first = largest(&weighed.iter().map(|v| v / m as f64).collect::<Vec<_>>());
        (0..classes).map(|k| f64::from(k == first)).collect()
    } else {
        vec![fsum(judged.rows.iter().map(|&row| response.y[row])) / m as f64]
    };
    let gains: Vec<f64> =
        judged.rows.iter().zip(&judged.answers).map(|(&row, answer)| response.loss(row, &guess) - response.loss(row, answer)).collect();
    let judged_groups: Option<Vec<u32>> = groups.as_ref().map(|g| judged.rows.iter().map(|&row| g[row]).collect());
    let (gain, gain_error) = mean_with_error(&gains, judged_groups.as_deref());
    let simple = Judged { rows: judged.rows.clone(), answers: vec![guess.clone(); m] };
    let spread = if classes > 0 { 1.0 } else { fsum(judged.rows.iter().map(|&row| (response.y[row] - guess[0]).powi(2))) / m as f64 };

    // The importances, from the out-of-bag answers with a predictor's values traded.
    let out_groups: Option<Vec<u32>> = groups.as_ref().map(|g| out.rows.iter().map(|&row| g[row]).collect());
    let whole = {
        let mean = fsum(out.rows.iter().map(|&row| response.y[row])) / out.rows.len() as f64;
        fsum(out.rows.iter().map(|&row| (response.y[row] - mean).powi(2))) / out.rows.len() as f64
    };
    let width = response.width();
    let mut importance: Vec<Importance> = (0..p)
        .map(|j| {
            let traded = Judged {
                rows: out.rows.clone(),
                answers: out
                    .rows
                    .iter()
                    .zip(&out.answers)
                    .map(|(&row, answer)| {
                        let trees = f64::from(gathered.out.trees[row]);
                        let moved = &gathered.traded[j][row * width..(row + 1) * width];
                        answer.iter().zip(moved).map(|(v, d)| v + d / trees).collect()
                    })
                    .collect(),
            };
            let losses: Vec<f64> = out
                .rows
                .iter()
                .zip(out.answers.iter().zip(&traded.answers))
                .map(|(&row, (own, other))| {
                    if classes > 0 {
                        let class = response.codes[row] as usize;
                        response.weight[class] * (margin(own, class) - margin(other, class))
                    } else {
                        // (y − b)² − (y − a)² = (a − b)(2y − a − b)
                        (own[0] - other[0]) * ((response.y[row] - own[0]) + (response.y[row] - other[0]))
                    }
                })
                .collect();
            let (mean, error) = mean_with_error(&losses, out_groups.as_deref());
            let scale = if classes > 0 { 1.0 } else { whole };
            Importance { value: mean / scale, error: error.map(|e| e / scale), traded: traded.fit(&response, None), useful: false }
        })
        .collect();
    let rested_on = match &out_groups {
        Some(own) => own.iter().collect::<std::collections::HashSet<_>>().len(),
        None => out.rows.len(),
    };
    stand_out(&mut importance, rested_on);
    let most = importance.iter().map(|i| i.value).fold(0.0, f64::max);
    let fell: f64 = gathered.impurity.iter().sum();
    let importances: Vec<Value> = importance
        .iter()
        .zip(&gathered.impurity)
        .map(|(own, fall)| {
            json!({
                "value": own.value,
                "error": own.error,
                "relative": if most > 0.0 { Some(100.0 * own.value.max(0.0) / most) } else { None },
                "traded": own.traded,
                "impurity": if fell > 0.0 { 100.0 * fall / fell } else { 0.0 },
                "useful": own.useful,
                "alone": own.alone(),
            })
        })
        .collect();

    // The shapes of the predictors that matter, the most important first.
    let mut ranked: Vec<usize> = (0..p).filter(|&j| importance[j].useful).collect();
    ranked.sort_by(|&a, &b| importance[b].value.total_cmp(&importance[a].value).then(a.cmp(&b)));
    let dependence: Vec<Value> = ranked
        .iter()
        .take(MOST_SHAPES)
        .map(|&j| {
            let answers = shapes.of(j);
            let lines: Vec<Vec<f64>> = (0..width)
                .map(|k| {
                    let line = answers.iter().skip(k).step_by(width);
                    line.map(|&v| if classes > 0 { v } else { response.back(v) }).collect()
                })
                .collect();
            let at = match shapes.grid(j) {
                Grid::Numbers(values) => json!(values),
                Grid::Levels(codes) => json!(codes),
            };
            json!({ "predictor": j, "at": at, "lines": lines })
        })
        .collect();

    // What happened against what was predicted, and the largest misses.
    let shown = |v: f64| if classes > 0 { v } else { response.back(v) };
    let points = spread_out(m, MOST_POINTS);
    let fit = (classes == 0).then(|| {
        json!({
            "rows": points.iter().map(|&i| used[judged.rows[i]]).collect::<Vec<_>>(),
            "actual": points.iter().map(|&i| shown(response.y[judged.rows[i]])).collect::<Vec<_>>(),
            "predicted": points.iter().map(|&i| shown(judged.answers[i][0])).collect::<Vec<_>>(),
        })
    });
    let counted = (classes > 0).then(|| {
        let truth: Vec<u32> = judged.rows.iter().map(|&row| response.codes[row]).collect();
        let predicted: Vec<u32> = judged.answers.iter().map(|answer| largest(answer) as u32).collect();
        confusion(&truth, &predicted, classes)
    });
    let curve = input.event.and_then(|event| judged.roc(&response, event)).map(|curve| {
        let last = curve.points.len() - 1;
        let kept: Vec<usize> =
            if last < ROC_POINTS { (0..=last).collect() } else { (0..ROC_POINTS).map(|i| i * last / (ROC_POINTS - 1)).collect() };
        json!({
            "falseAlarms": kept.iter().map(|&i| curve.points[i].1).collect::<Vec<_>>(),
            "found": kept.iter().map(|&i| curve.points[i].2).collect::<Vec<_>>(),
        })
    });
    let size = |i: usize| {
        let (row, answer) = (judged.rows[i], &judged.answers[i]);
        if classes > 0 { answer[largest(answer)] - answer[response.codes[row] as usize] } else { (response.y[row] - answer[0]).abs() }
    };
    let mut worst: Vec<(usize, f64)> =
        (0..m).filter(|&i| classes == 0 || response.loss(judged.rows[i], &judged.answers[i]) > 0.0).map(|i| (i, size(i))).collect();
    // Misses within 1e-9 of each other stay in the order of their rows.
    let step = worst.iter().map(|(_, size)| *size).fold(0.0, f64::max) * 1e-9;
    let place = |size: f64| if step > 0.0 { (size / step).round_ties_even() } else { 0.0 };
    worst.sort_by(|a, b| place(b.1).total_cmp(&place(a.1)).then(a.0.cmp(&b.0)));
    let misses: Vec<Value> = worst
        .iter()
        .take(MISSES)
        .map(|&(i, _)| {
            let (row, answer) = (judged.rows[i], &judged.answers[i]);
            if classes > 0 {
                let said = largest(answer);
                let own = response.codes[row] as usize;
                json!({ "row": used[row], "actual": own, "predicted": said, "own": answer[own], "said": answer[said] })
            } else {
                json!({ "row": used[row], "actual": shown(response.y[row]), "predicted": shown(answer[0]) })
            }
        })
        .collect();

    // The rows with no response.
    let reach: Vec<Reach> = (0..p).map(|j| Reach::of(&table, j, &rows)).collect();
    let predictions: Vec<Value> = new
        .iter()
        .enumerate()
        .map(|(i, &at)| {
            let answer = gathered.every.mean(n + i).unwrap_or_default();
            let past: Vec<usize> = (0..p).filter(|&j| reach[j].beyond(&table, j, n + i)).collect();
            if classes > 0 {
                return json!({ "row": at, "predicted": largest(&answer), "shares": answer, "beyond": past });
            }
            let mut each = gathered.spread[i].clone();
            each.sort_unstable_by(f64::total_cmp);
            json!({
                "row": at,
                "predicted": finite(shown(answer[0])),
                "low": finite(shown(quantile(&each, 0.05))),
                "high": finite(shown(quantile(&each, 0.95))),
                "beyond": past,
            })
        })
        .collect();

    let trees = input.trees as f64;
    let mut class_rows = vec![0u32; classes];
    (0..n).filter(|_| classes > 0).for_each(|row| class_rows[response.codes[row] as usize] += 1);
    let (alone, looks) = (gathered.alone.0 / gathered.alone.1.max(1) as f64, gathered.alone.1);
    Ok(json!({
        "n": n,
        "left": left,
        "predictors": p,
        "trees": input.trees,
        "tries": tries,
        "minLeaf": min_leaf,
        "groups": groups.as_ref().map(|_| units),
        "classRows": class_rows,
        "leaves": gathered.leaves as f64 / trees,
        "depth": gathered.depth,
        "outShare": looks as f64 / (n as f64 * trees),
        "neverOut": n - out.rows.len(),
        "own": judge(&gathered.every).fit(&response, input.event),
        "outOfBag": out.fit(&response, input.event),
        "judged": judged.fit(&response, input.event),
        "simple": simple.fit(&response, None),
        "guess": if classes > 0 { json!(largest(&guess)) } else { json!(finite(response.back(guess[0]))) },
        "gain": { "value": gain / spread, "error": gain_error.map(|e| e / spread) },
        "alone": finite(if classes > 0 { alone } else { response.size(alone.sqrt()) }),
        "curve": {
            "trees": gathered.curve.iter().map(|c| c.0).collect::<Vec<_>>(),
            "errors": gathered.curve.iter().map(|c| finite(if classes > 0 { c.1 } else { response.size(c.1) })).collect::<Vec<_>>(),
        },
        "importance": importances,
        "dependence": dependence,
        "averaged": averaged.len(),
        "fit": fit,
        "confusion": counted,
        "roc": curve,
        "misses": misses,
        "missed": worst.len(),
        "predictions": predictions,
        "unpredicted": open.len() - new.len(),
    }))
}

struct Importance {
    value: f64,
    error: Option<f64>,
    traded: Value,
    /// Whether the loss stands out from the scatter of the rows' own once every predictor's has been
    /// weighed: [`stand_out`].
    useful: bool,
}

impl Importance {
    /// Whether it would stand out if it were the only predictor: past twice its standard error.
    fn alone(&self) -> bool {
        self.value > 1e-9 && self.error.is_none_or(|error| self.value > 2.0 * error)
    }
}

/// The level at which a predictor's loss is told from none, one side.
const TOLD: f64 = 0.025;

/// Marks the predictors whose loss is past what luck gives among as many: each one's one-sided p-value
/// from Student's t on one less than the rows (or whole groups) it rests on, adjusted by Holm's method.
/// Taken one by one, the least likely of ten predictors of pure noise passed twice its standard error in
/// up to a third of the forests of classes simulated; so adjusted, in a few in a hundred (docs/p12.md).
fn stand_out(importance: &mut [Importance], units: usize) {
    let mut tails: Vec<(f64, usize)> = importance
        .iter()
        .enumerate()
        .map(|(j, own)| {
            let tail = match own.error {
                _ if own.value <= 1e-9 => 1.0,
                Some(error) if error > 0.0 && units > 1 => t_two_sided(own.value / error, (units - 1) as f64) / 2.0,
                _ => 0.0,
            };
            (tail, j)
        })
        .collect();
    tails.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let m = tails.len();
    for (_, j) in tails.into_iter().enumerate().take_while(|(i, (tail, _))| tail * ((m - i) as f64) < TOLD).map(|(_, own)| own) {
        importance[j].useful = true;
    }
}

fn respond(values: &[f64], rows: usize, classes: usize, equal: bool) -> Response {
    let mut codes = vec![0u32; rows];
    let mut y = vec![0.0; rows];
    let (mut shift, mut power) = (0.0, 0);
    if classes > 0 {
        codes.iter_mut().zip(values).for_each(|(code, v)| *code = *v as u32);
    } else {
        power = unit(values.iter().copied());
        let scaled: Vec<f64> = values.iter().map(|v| ldexp(*v, -power)).collect();
        // A difference of two numbers within twice of each other is exact (Sterbenz).
        let first = scaled[0];
        if scaled.iter().all(|v| v * first > 0.0 && v.abs() <= 2.0 * first.abs() && first.abs() <= 2.0 * v.abs()) {
            shift = first;
        }
        y.iter_mut().zip(&scaled).for_each(|(slot, v)| *slot = v - shift);
    }
    let mut response = Response { y, shift, power, codes, classes, equal, weight: Vec::new() };
    response.weight = response.weights(&(0..values.len() as u32).collect::<Vec<_>>());
    response
}

#[allow(clippy::too_many_arguments)]
fn gather(
    table: &Table,
    response: &Response,
    rows: &[u32],
    groups: Option<&[u32]>,
    forest: &Forest,
    seed: u32,
    shapes: &mut Dependence,
    averaged: &[u32],
    work: &mut Workspace,
) -> Gathered {
    let (n, p, width) = (rows.len(), table.predictors(), response.width());
    let new = table.rows() - n;
    let mut all = Gathered {
        out: Average::new(n, width),
        every: Average::new(table.rows(), width),
        traded: vec![vec![0.0; n * width]; p],
        impurity: vec![0.0; p],
        curve: Vec::new(),
        alone: (0.0, 0),
        leaves: 0,
        depth: 0,
        spread: vec![Vec::with_capacity(forest.trees); if response.classes > 0 { 0 } else { new }],
    };
    let weight = response.weights(rows);
    let target = response.target(&weight);
    let mut rng = NumpyRandom::new(u128::from(seed) + (1 << 32));
    let mut paths: Vec<Path> = Vec::new();
    grow_forest(table, &target, rows, groups, forest, &mut rng, work, |t, tree, counts, work, rng| {
        let answers = Answers::of(tree);
        all.leaves += tree.leaves() as u64;
        all.depth = all.depth.max(tree.depth());
        for (sum, fall) in all.impurity.iter_mut().zip(tree.importance(p)) {
            *sum += fall;
        }
        for row in 0..table.rows() {
            let answer = answers.at(leaf_of(tree, table, work, row));
            all.every.add(row, answer);
            if row >= n && width == 1 {
                all.spread[row - n].push(answer[0]);
            }
        }
        let out = left_out(rows, counts);
        paths.resize_with(paths.len().max(out.len()), Path::default);
        for (path, &row) in paths.iter_mut().zip(&out) {
            path.follow(tree, table, row as usize);
            let answer = answers.at(path.leaf);
            all.out.add(row as usize, answer);
            all.alone.0 += response.loss(row as usize, answer);
            all.alone.1 += 1;
        }
        // The predictors the tree asks, in the order given, each trading its left-out rows' values.
        let mut asked = vec![false; p];
        tree.nodes.iter().filter_map(|node| node.split.as_ref()).for_each(|split| asked[split.predictor as usize] = true);
        for j in (0..p).filter(|&j| asked[j]) {
            let traded = folds::permutation(out.len(), rng);
            for ((path, &row), &other) in paths.iter().zip(&out).zip(&traded) {
                let Some(&(_, from)) = path.asked.iter().find(|(predictor, _)| *predictor as usize == j) else { continue };
                let leaf = leaf_with(tree, table, from as usize, row as usize, j as u32, out[other] as usize);
                if leaf != path.leaf {
                    let sums = &mut all.traded[j][row as usize * width..(row as usize + 1) * width];
                    for ((sum, a), b) in sums.iter_mut().zip(answers.at(leaf)).zip(answers.at(path.leaf)) {
                        *sum += a - b;
                    }
                }
            }
        }
        shapes.add(tree, &answers, table, averaged);
        let t = t + 1;
        if forest.trees <= CURVE || (t * CURVE) / forest.trees > ((t - 1) * CURVE) / forest.trees {
            let losses: Vec<f64> = (0..n).filter_map(|row| Some(response.loss(row, &all.out.mean(row)?))).collect();
            if !losses.is_empty() {
                let mean = fsum(losses.iter().copied()) / losses.len() as f64;
                all.curve.push((t, if response.classes > 0 { mean } else { mean.sqrt() }));
            }
        }
    });
    all
}
