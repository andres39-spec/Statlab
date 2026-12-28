//! Gradient boosting (P12): a prediction built as a sum of small trees, each fitted to what the ones
//! before it still get wrong (Friedman, "Greedy function approximation: a gradient boosting
//! machine", Annals of Statistics 29, 2001, and "Stochastic gradient boosting", Computational
//! Statistics & Data Analysis 38, 2002), on the tree grower of [`crate::trees`].
//!
//! A model gives a row one score for a number (the number itself, in the caller's units) and for two
//! classes (the log-odds of the second), and one a class for three classes or more, whose
//! exponentials over their sum are the classes' chances. It starts from the best constant: the mean,
//! the log-odds of the classes' shares, or each share's logarithm. Each round then
//!
//! 1. takes a random share of the rows it learns from, without putting any back (`permutation(n)` of
//!    NumPy's generator, its first ⌊share·n + ½⌋ places; none is drawn when that is every row);
//! 2. works out each row's pull g, the loss's fall as its score rises: y − F for the squared error, y −
//!    p for the log loss, with y 1 for the row's own class and 0 for the others;
//! 3. grows a tree on the rows taken that fits g by least squares, for each score in turn (all from
//!    the scores the round began with);
//! 4. gives each leaf the loss's own step over the leaf's rows: the mean of g for the squared error;
//!    Newton's step Σg/Σp(1 − p) for two classes, and (K − 1)/K times that for K classes (Friedman
//!    2001, algorithms 5 and 6);
//! 5. adds the learning rate times its leaf's step to the score of every row, learned from or not.
//!
//! **Where a leaf holds one class only** the log loss has no least: the leaf's best step is infinite,
//! and Newton's grows as one over the chance the rows were given. A leaf's step for the log loss is
//! kept within ±[`LARGEST_STEP`], the bound Friedman, Hastie and Tibshirani set on the working
//! responses this step is the weighted mean of ("Additive logistic regression", Annals of Statistics
//! 28, 2000, who found 2 to 4 to work well). Every score then stays finite, and so does the log loss,
//! which is worked from the scores rather than from chances that round to 0 or 1.
//!
//! g and p(1 − p) are worked as products and sums of numbers of one sign, so they keep their digits
//! when a chance is all but 1.

use crate::numpy_random::NumpyRandom;
use crate::trees::folds::permutation;
use crate::trees::{Column, MISSING, Options, Rule, Split, Table, Target, Tree, Workspace, grow};

/// The largest step a leaf takes in the log-odds, before the learning rate.
pub const LARGEST_STEP: f64 = 4.0;

/// A spread of the pulls below which a node is not split again: the caller's numbers are of size 1,
/// so what is left there is rounding.
pub const FLAT: f64 = 1e-12;

/// What is predicted. A row no model learns from may hold anything.
#[derive(Debug, Clone, Copy)]
pub enum Response<'a> {
    /// Numbers of size about 1 (divide by 2^[`crate::trees::unit`] first).
    Numbers(&'a [f64]),
    /// Classes from 0 to `weight.len()` − 1, with the weight of each one's rows.
    Classes { y: &'a [u32], weight: &'a [f64] },
}

impl Response<'_> {
    /// The scores a row has.
    pub fn outputs(&self) -> usize {
        match self {
            Response::Numbers(_) => 1,
            Response::Classes { weight, .. } => outputs_of(weight.len()),
        }
    }

    /// The classes, 0 for numbers.
    pub fn classes(&self) -> usize {
        match self {
            Response::Numbers(_) => 0,
            Response::Classes { weight, .. } => weight.len(),
        }
    }

    /// The row's weight in every sum.
    pub fn weight(&self, row: usize) -> f64 {
        match self {
            Response::Numbers(_) => 1.0,
            Response::Classes { y, weight } => weight[y[row] as usize],
        }
    }

    /// The row's loss at its scores: the squared error, or minus the logarithm of the chance its own
    /// class is given.
    pub fn loss(&self, scores: &[f64], row: usize) -> f64 {
        match self {
            Response::Numbers(y) => (y[row] - scores[0]) * (y[row] - scores[0]),
            Response::Classes { y, .. } => log_loss(scores, y[row] as usize),
        }
    }
}

fn outputs_of(classes: usize) -> usize {
    if classes > 2 { classes } else { 1 }
}

/// Minus the logarithm of the chance the scores give a class.
pub fn log_loss(scores: &[f64], class: usize) -> f64 {
    if scores.len() == 1 {
        // ln(1 + e^z), z the log-odds against the class.
        let z = if class == 1 { -scores[0] } else { scores[0] };
        return z.max(0.0) + (-z.abs()).exp().ln_1p();
    }
    let own = scores[class];
    let others = || scores.iter().enumerate().filter(|&(k, _)| k != class).map(|(_, f)| f - own);
    let most = others().fold(0.0, f64::max);
    if most == 0.0 {
        return others().map(f64::exp).sum::<f64>().ln_1p();
    }
    most + ((-most).exp() + others().map(|d| (d - most).exp()).sum::<f64>()).ln()
}

/// Each class's chance at the scores.
pub fn chances(scores: &[f64]) -> Vec<f64> {
    if scores.len() == 1 {
        return vec![1.0 / (1.0 + scores[0].exp()), 1.0 / (1.0 + (-scores[0]).exp())];
    }
    let most = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let parts: Vec<f64> = scores.iter().map(|f| (f - most).exp()).collect();
    let all: f64 = parts.iter().sum();
    parts.into_iter().map(|p| p / all).collect()
}

/// The class with the best chance, the first of those within 1e-12 of it in score.
pub fn likeliest(scores: &[f64]) -> usize {
    if scores.len() == 1 {
        return usize::from(scores[0] > 1e-12);
    }
    let most = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    scores.iter().position(|&f| f >= most - 1e-12).unwrap_or(0)
}

/// How a model is built.
#[derive(Debug, Clone, Copy)]
pub struct Settings {
    /// The rounds: trees for a number or two classes, trees a class for more.
    pub rounds: usize,
    /// The share of each leaf's step taken, above 0 and at most 1.
    pub rate: f64,
    /// The share of the rows each round learns from, above 0 and at most 1.
    pub share: f64,
    /// The limits on each tree, and how many predictors a split draws.
    pub tree: Options,
}

/// A value put in a predictor's place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    /// NaN is missing.
    Number(f64),
    /// [`MISSING`] is missing.
    Level(u32),
}

impl Value {
    /// The value a row of the table has.
    pub fn of(table: &Table, predictor: usize, row: usize) -> Value {
        match table.column(predictor) {
            Column::Numbers(values) => Value::Number(values[row]),
            Column::Levels { codes, .. } => Value::Level(codes[row]),
        }
    }

    /// Whether the value answers a split's question with yes, by the rules of [`crate::trees`].
    fn goes_left(self, split: &Split) -> bool {
        match (self, split.rule) {
            (Value::Number(value), Rule::AtMost(threshold)) => {
                if value.is_nan() {
                    split.missing_left
                } else {
                    value <= threshold
                }
            }
            (Value::Level(code), Rule::In { left, present }) => {
                if code == MISSING {
                    split.missing_left
                } else if present >> code & 1 == 1 {
                    left >> code & 1 == 1
                } else {
                    split.larger_left
                }
            }
            (Value::Number(value), _) => !value.is_nan(),
            (Value::Level(code), _) => code != MISSING,
        }
    }
}

/// One tree and what each of its nodes adds to a score (0 in the nodes that are split).
#[derive(Debug, Clone)]
pub struct Stage {
    pub tree: Tree,
    pub step: Vec<f64>,
}

/// A model: its start and its trees, a round after another, one a score in each round.
#[derive(Debug, Clone)]
pub struct Booster {
    pub start: Vec<f64>,
    pub stages: Vec<Stage>,
}

/// Builds a model on the rows of `learn` (in rising order, at least one), and calls `each` with the
/// round and every row's scores (a score after another, each a number for every row of the table),
/// first for the start alone, as round 0.
pub fn boost(
    table: &Table,
    response: &Response,
    learn: &[usize],
    settings: &Settings,
    rng: &mut NumpyRandom,
    work: &mut Workspace,
    mut each: impl FnMut(usize, &[f64]),
) -> Booster {
    let n = table.rows();
    let outputs = response.outputs();
    let start = start(response, learn);
    let mut scores: Vec<f64> = start.iter().flat_map(|&f| std::iter::repeat_n(f, n)).collect();
    each(0, &scores);
    let taken = ((settings.share * learn.len() as f64 + 0.5).floor() as usize).clamp(1, learn.len());
    let mut counts = vec![0u32; n];
    for &row in learn {
        counts[row] = 1;
    }
    // Weights only when they differ from 1, which costs the grower nothing.
    let weights: Option<Vec<f64>> = match response {
        Response::Classes { y, weight } if weight.iter().any(|&w| w != 1.0) => {
            Some((0..n).map(|row| weight.get(y[row] as usize).copied().unwrap_or(0.0)).collect())
        }
        _ => None,
    };
    let mut pull = vec![vec![0.0; n]; outputs];
    let mut curve = vec![vec![0.0; if response.classes() > 0 { n } else { 0 }]; outputs];
    let mut stages = Vec::with_capacity(settings.rounds * outputs);
    for round in 1..=settings.rounds {
        if taken < learn.len() {
            let order = permutation(learn.len(), rng);
            for (place, &i) in order.iter().enumerate() {
                counts[learn[i]] = u32::from(place < taken);
            }
        }
        pulls(response, &scores, learn, &mut pull, &mut curve);
        for k in 0..outputs {
            let target = Target::Numbers { y: &pull[k], weight: weights.as_deref(), flat: FLAT };
            let tree = grow(table, &target, Some(&counts), &settings.tree, Some(&mut *rng), work);
            let step = steps(&tree, response, &pull[k], &curve[k], learn, work, settings.rate);
            for (row, score) in scores[k * n..(k + 1) * n].iter_mut().enumerate() {
                let leaf = match work.leaf_of[row] {
                    crate::trees::NONE => tree.leaf(table, row),
                    leaf => leaf as usize,
                };
                *score += step[leaf];
            }
            stages.push(Stage { tree, step });
        }
        each(round, &scores);
    }
    Booster { start, stages }
}

/// The scores of the best constant. A class none of the rows have counts half a row, so that its
/// share is not 0.
fn start(response: &Response, learn: &[usize]) -> Vec<f64> {
    match response {
        Response::Numbers(y) => {
            let n = learn.len() as f64;
            let mean = learn.iter().map(|&row| y[row]).sum::<f64>() / n;
            vec![mean + learn.iter().map(|&row| y[row] - mean).sum::<f64>() / n]
        }
        Response::Classes { y, weight } => {
            let mut counts = vec![0u32; weight.len()];
            for &row in learn {
                counts[y[row] as usize] += 1;
            }
            let shares: Vec<f64> = counts.iter().zip(*weight).map(|(&c, w)| f64::from(c).max(0.5) * w).collect();
            if shares.len() == 2 {
                return vec![(shares[1] / shares[0]).ln()];
            }
            let all: f64 = shares.iter().sum();
            shares.iter().map(|s| (s / all).ln()).collect()
        }
    }
}

/// Each row's pull on each score, and for classes the loss's curvature p(1 − p) there.
fn pulls(response: &Response, scores: &[f64], learn: &[usize], pull: &mut [Vec<f64>], curve: &mut [Vec<f64>]) {
    let n = pull[0].len();
    match response {
        Response::Numbers(y) => {
            for &row in learn {
                pull[0][row] = y[row] - scores[row];
            }
        }
        Response::Classes { y, .. } if pull.len() == 1 => {
            for &row in learn {
                let odds = scores[row].exp();
                let (against, with) = (1.0 / (1.0 + odds), 1.0 / (1.0 + (-scores[row]).exp()));
                pull[0][row] = if y[row] == 1 { against } else { -with };
                curve[0][row] = with * against;
            }
        }
        Response::Classes { y, .. } => {
            let k = pull.len();
            let mut own = vec![0.0; k];
            for &row in learn {
                for (j, f) in own.iter_mut().enumerate() {
                    *f = scores[j * n + row];
                }
                let p = chances(&own);
                for j in 0..k {
                    // 1 − p as the sum of the others' chances.
                    let rest: f64 = p.iter().enumerate().filter(|&(i, _)| i != j).map(|(_, p)| p).sum();
                    pull[j][row] = if y[row] as usize == j { rest } else { -p[j] };
                    curve[j][row] = p[j] * rest;
                }
            }
        }
    }
}

/// What each leaf adds to the score, the learning rate included.
fn steps(tree: &Tree, response: &Response, pull: &[f64], curve: &[f64], learn: &[usize], work: &Workspace, rate: f64) -> Vec<f64> {
    let Response::Classes { weight, .. } = response else {
        return tree.nodes.iter().map(|node| if node.is_leaf() { rate * node.value } else { 0.0 }).collect();
    };
    let mut sums = vec![(0.0, 0.0); tree.nodes.len()];
    for &row in learn {
        if let Some(sum) = sums.get_mut(work.leaf_of[row] as usize) {
            let w = response.weight(row);
            sum.0 += w * pull[row];
            sum.1 += w * curve[row];
        }
    }
    let classes = weight.len() as f64;
    let share = if classes > 2.0 { (classes - 1.0) / classes } else { 1.0 };
    let step = |(g, h): (f64, f64)| if g == 0.0 { 0.0 } else { rate * (share * g / h).clamp(-LARGEST_STEP, LARGEST_STEP) };
    tree.nodes.iter().zip(sums).map(|(node, sum)| if node.is_leaf() { step(sum) } else { 0.0 }).collect()
}

/// The first round whose loss is within 1e-9 times round 0's of the least: rounding does not choose.
pub fn best_round(losses: &[f64]) -> usize {
    let least = losses.iter().copied().fold(f64::INFINITY, f64::min);
    let near = 1e-9 * losses.first().copied().unwrap_or(0.0);
    losses.iter().position(|&loss| loss <= least + near).unwrap_or(0)
}

impl Booster {
    pub fn outputs(&self) -> usize {
        self.start.len()
    }

    /// The trees of the first `rounds` rounds, with the score each adds to.
    fn stages_to(&self, rounds: usize) -> impl Iterator<Item = (usize, &Stage)> {
        let k = self.outputs();
        self.stages[..rounds * k].iter().enumerate().map(move |(i, stage)| (i % k, stage))
    }

    /// A row's scores after a number of rounds.
    pub fn scores(&self, table: &Table, row: usize, rounds: usize) -> Vec<f64> {
        let mut scores = self.start.clone();
        for (k, stage) in self.stages_to(rounds) {
            scores[k] += stage.step[stage.tree.leaf(table, row)];
        }
        scores
    }

    /// Each predictor's share of the fall in the squared error of the pulls: the gains of its splits,
    /// added over the trees (Friedman 2001, section 8.1, whose relative influence squared this is).
    pub fn importance(&self, predictors: usize, rounds: usize) -> Vec<f64> {
        let mut total = vec![0.0; predictors];
        for (_, stage) in self.stages_to(rounds) {
            for (sum, gain) in total.iter_mut().zip(stage.tree.importance(predictors)) {
                *sum += gain;
            }
        }
        total
    }

    /// How the scores of some rows change when a predictor takes, in each, the value another row has:
    /// `from[i]` lends its value to `rows[i]`. A score after another, each for every one of the rows.
    /// Only the trees that use the predictor are followed, so a row that keeps its leaves changes by 0
    /// exactly.
    pub fn swapped(&self, table: &Table, rows: &[usize], predictor: usize, from: &[usize], rounds: usize) -> Vec<f64> {
        let mut change = vec![0.0; rows.len() * self.outputs()];
        for (k, stage) in self.stages_to(rounds) {
            if !stage.tree.nodes.iter().any(|node| node.split.is_some_and(|split| split.predictor as usize == predictor)) {
                continue;
            }
            for (i, (&row, &lender)) in rows.iter().zip(from).enumerate() {
                let value = Value::of(table, predictor, lender);
                let (old, new) = (stage.tree.leaf(table, row), leaf_with(&stage.tree, table, row, predictor, value));
                if old != new {
                    change[k * rows.len() + i] += stage.step[new] - stage.step[old];
                }
            }
        }
        change
    }

    /// The scores of each of the rows with the predictors `fixed` set to each point's values, one
    /// value for each of them: `[score][point][row]`, flat. Each tree is walked once for all of them.
    pub fn at(&self, table: &Table, rows: &[usize], fixed: &[usize], points: &[Vec<Value>], rounds: usize) -> Vec<f64> {
        let size = points.len() * rows.len();
        let mut scores: Vec<f64> = self.start.iter().flat_map(|&f| std::iter::repeat_n(f, size)).collect();
        let every_row: Vec<u32> = (0..rows.len() as u32).collect();
        let every_point: Vec<u32> = (0..points.len() as u32).collect();
        for (k, stage) in self.stages_to(rounds) {
            let scores = &mut scores[k * size..(k + 1) * size];
            let mut open = vec![(0usize, every_point.clone(), every_row.clone())];
            while let Some((node, at, of)) = open.pop() {
                let Some(split) = stage.tree.nodes[node].split else {
                    for &p in &at {
                        let line = &mut scores[p as usize * rows.len()..(p as usize + 1) * rows.len()];
                        for &i in &of {
                            line[i as usize] += stage.step[node];
                        }
                    }
                    continue;
                };
                let predictor = split.predictor as usize;
                let (left, right) = (stage.tree.nodes[node].left as usize, stage.tree.nodes[node].right as usize);
                if let Some(place) = fixed.iter().position(|&f| f == predictor) {
                    let (yes, no) = at.into_iter().partition::<Vec<u32>, _>(|&p| points[p as usize][place].goes_left(&split));
                    open.extend([(left, yes, of.clone()), (right, no, of)].into_iter().filter(|(_, at, _)| !at.is_empty()));
                } else {
                    let (yes, no) =
                        of.into_iter().partition::<Vec<u32>, _>(|&i| Value::of(table, predictor, rows[i as usize]).goes_left(&split));
                    open.extend([(left, at.clone(), yes), (right, at, no)].into_iter().filter(|(_, _, of)| !of.is_empty()));
                }
            }
        }
        scores
    }
}

/// The leaf a row comes to with one predictor's value replaced.
fn leaf_with(tree: &Tree, table: &Table, row: usize, predictor: usize, value: Value) -> usize {
    let mut node = 0;
    while let Some(split) = &tree.nodes[node].split {
        let asked = split.predictor as usize;
        let value = if asked == predictor { value } else { Value::of(table, asked, row) };
        node = if value.goes_left(split) { tree.nodes[node].left } else { tree.nodes[node].right } as usize;
    }
    node
}
