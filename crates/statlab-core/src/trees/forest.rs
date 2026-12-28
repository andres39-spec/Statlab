//! A random forest (Breiman, "Random forests", Machine Learning 45, 2001, pp. 5-32): trees each
//! grown on a bootstrap sample of the rows with a few predictors, drawn at random, tried at each
//! split, whose answers are averaged. A tree is used and dropped, never kept: what a forest is asked
//! (the rows it was not grown on, what shuffling a predictor costs, how its prediction moves with
//! one predictor) is added up tree by tree.
//!
//! Every draw comes from one stream of NumPy's generator, in this order for each tree: the sample
//! ([`bootstrap`]), the order the tree meets the predictors in, the predictors tried at each node
//! ([`super::grow`]), and whatever the caller draws in [`grow_forest`]'s `each`.
//!
//! A tree gives a tie between two predictors to the one it meets first. Were that always the first
//! column, two predictors that part a node's rows alike would share the work by where they stand in
//! the worksheet; an order of its own for each tree shares it by chance.

use super::{Column, MISSING, NONE, Options, Rule, Table, Target, Tree, Workspace, grow};
use crate::numpy_random::NumpyRandom;

/// How to grow the trees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Forest {
    pub trees: usize,
    /// How many predictors, drawn at random, to try at each split.
    pub tries: usize,
    /// The fewest rows in a leaf, a row drawn twice counting twice.
    pub min_leaf: u32,
}

/// Draws a bootstrap sample of `rows`: as many as there are, with replacement (NumPy's
/// `integers(0, n, n)`), as each table row's count. With `groups` (each table row's code) whole
/// groups are drawn instead, as many as `rows` hold, in the order of their codes, so that no row out
/// of the sample has a row of its own group in it.
pub fn bootstrap(rows: &[u32], groups: Option<&[u32]>, rng: &mut NumpyRandom, counts: &mut Vec<u32>, table_rows: usize) {
    counts.clear();
    counts.resize(table_rows, 0);
    let Some(groups) = groups else {
        for _ in 0..rows.len() {
            counts[rows[rng.below(rows.len() as u64) as usize] as usize] += 1;
        }
        return;
    };
    let mut units: Vec<u32> = rows.iter().map(|&row| groups[row as usize]).collect();
    units.sort_unstable();
    units.dedup();
    let mut times = vec![0u32; units.last().map_or(0, |&g| g as usize + 1)];
    for _ in 0..units.len() {
        times[units[rng.below(units.len() as u64) as usize] as usize] += 1;
    }
    for &row in rows {
        counts[row as usize] = times[groups[row as usize] as usize];
    }
}

/// A table whose predictors stand in an order that changes from tree to tree.
struct Turned {
    table: Table,
    /// The predictor at each place.
    order: Vec<usize>,
}

impl Turned {
    fn new(table: &Table) -> Self {
        Self { table: table.clone(), order: (0..table.predictors()).collect() }
    }

    /// Draws a new order (NumPy's `permutation`) and moves the predictors to it.
    fn turn(&mut self, rng: &mut NumpyRandom) {
        let mut order: Vec<usize> = (0..self.order.len()).collect();
        rng.shuffle(&mut order);
        let mut place = vec![0; order.len()];
        order.iter().enumerate().for_each(|(at, &predictor)| place[predictor] = at);
        for at in 0..order.len() {
            // Each swap puts one predictor in its place for good.
            while place[self.order[at]] != at {
                let to = place[self.order[at]];
                self.table.columns.swap(at, to);
                self.table.sorted.swap(at, to);
                self.order.swap(at, to);
            }
        }
    }
}

/// Grows a forest on `rows` of the table, giving each tree to `each` with the sample's counts, the
/// workspace (whose `leaf_of` holds each sampled row's leaf) and the generator, then dropping it.
#[allow(clippy::too_many_arguments)]
pub fn grow_forest(
    table: &Table,
    target: &Target,
    rows: &[u32],
    groups: Option<&[u32]>,
    forest: &Forest,
    rng: &mut NumpyRandom,
    work: &mut Workspace,
    mut each: impl FnMut(usize, &Tree, &[u32], &Workspace, &mut NumpyRandom),
) {
    let options = Options { min_leaf: forest.min_leaf, tries: Some(forest.tries), ..Options::default() };
    let mut counts = Vec::new();
    let mut turned = Turned::new(table);
    for t in 0..forest.trees {
        bootstrap(rows, groups, rng, &mut counts, table.rows());
        turned.turn(rng);
        let mut tree = grow(&turned.table, target, Some(&counts), &options, Some(rng), work);
        for split in tree.nodes.iter_mut().filter_map(|node| node.split.as_mut()) {
            split.predictor = turned.order[split.predictor as usize] as u32;
        }
        each(t, &tree, &counts, work, rng);
    }
}

/// What a tree answers at each node: the mean, or the share of each class.
#[derive(Debug, Clone, Default)]
pub struct Answers {
    /// How many numbers an answer has: 1 for a mean, else the classes.
    pub width: usize,
    values: Vec<f64>,
}

impl Answers {
    pub fn of(tree: &Tree) -> Self {
        if tree.classes == 0 {
            return Self { width: 1, values: tree.nodes.iter().map(|node| node.value).collect() };
        }
        let values = (0..tree.nodes.len()).flat_map(|node| tree.shares(node).collect::<Vec<_>>()).collect();
        Self { width: tree.classes, values }
    }

    #[inline]
    pub fn at(&self, node: usize) -> &[f64] {
        &self.values[node * self.width..(node + 1) * self.width]
    }
}

/// The answers of many trees for each row, added up: their mean is the forest's.
#[derive(Debug, Clone)]
pub struct Average {
    pub width: usize,
    total: Vec<f64>,
    /// How many trees answered for each row.
    pub trees: Vec<u32>,
}

impl Average {
    pub fn new(rows: usize, width: usize) -> Self {
        Self { width, total: vec![0.0; rows * width], trees: vec![0; rows] }
    }

    #[inline]
    pub fn add(&mut self, row: usize, answer: &[f64]) {
        for (sum, v) in self.total[row * self.width..(row + 1) * self.width].iter_mut().zip(answer) {
            *sum += v;
        }
        self.trees[row] += 1;
    }

    /// The mean of the answers for a row; `None` when no tree gave one.
    pub fn mean(&self, row: usize) -> Option<Vec<f64>> {
        let trees = f64::from(self.trees[row]);
        (trees > 0.0).then(|| self.total[row * self.width..(row + 1) * self.width].iter().map(|sum| sum / trees).collect())
    }

    /// The first of a row's mean answers, for numbers.
    pub fn number(&self, row: usize) -> Option<f64> {
        (self.trees[row] > 0).then(|| self.total[row * self.width] / f64::from(self.trees[row]))
    }
}

/// The class with the largest share, the first of those within 1e-9 of it: a forest's shares are
/// fractions of its trees, and two classes can have as many.
pub fn largest(shares: &[f64]) -> usize {
    let most = shares.iter().copied().fold(0.0, f64::max);
    shares.iter().position(|&share| share >= most - 1e-9).unwrap_or(0)
}

/// The share of row's own class less the largest of the others': 1 when every tree is right, −1 when
/// every tree says one other class (Breiman's margin).
pub fn margin(shares: &[f64], own: usize) -> f64 {
    let other = shares.iter().enumerate().filter(|(k, _)| *k != own).map(|(_, &share)| share).fold(0.0, f64::max);
    shares[own] - other
}

/// A row's way down a tree: its leaf, and each predictor asked on the way with the node that first
/// asked it. Until that node the row goes the same way whatever its value of that predictor, so what
/// changing it would do starts there.
#[derive(Debug, Clone, Default)]
pub struct Path {
    pub leaf: usize,
    pub asked: Vec<(u32, u32)>,
}

impl Path {
    pub fn follow(&mut self, tree: &Tree, table: &Table, row: usize) {
        self.asked.clear();
        let mut node = 0;
        while let Some(split) = &tree.nodes[node].split {
            if !self.asked.iter().any(|(predictor, _)| *predictor == split.predictor) {
                self.asked.push((split.predictor, node as u32));
            }
            node = tree.child(table, node, row).expect("a split has children");
        }
        self.leaf = node;
    }
}

/// The leaf a row would come to from a node if its value of one predictor were another row's.
pub fn leaf_with(tree: &Tree, table: &Table, from: usize, row: usize, predictor: u32, other: usize) -> usize {
    let mut node = from;
    while let Some(split) = &tree.nodes[node].split {
        let of = if split.predictor == predictor { other } else { row };
        node = tree.child(table, node, of).expect("a split has children");
    }
    node
}

/// The values of a predictor at which its partial dependence is worked: at most 64.
#[derive(Debug, Clone, PartialEq)]
pub enum Grid {
    /// Rising numbers.
    Numbers(Vec<f64>),
    /// Levels' codes, each below the predictor's levels.
    Levels(Vec<u32>),
}

/// The most values of a [`Grid`].
pub const MOST_GRID: usize = 64;

impl Grid {
    pub fn len(&self) -> usize {
        match self {
            Grid::Numbers(values) => values.len(),
            Grid::Levels(codes) => codes.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Which of its values go left, a bit each.
    fn left(&self, tree: &Tree, node: usize) -> u64 {
        let split = tree.nodes[node].split.as_ref().expect("a split");
        let bits = |goes: &mut dyn FnMut(usize) -> bool| (0..self.len()).filter(|&i| goes(i)).fold(0u64, |all, i| all | 1 << i);
        match (self, split.rule) {
            (Grid::Numbers(values), Rule::AtMost(threshold)) => first_bits(values.partition_point(|&v| v <= threshold)),
            (Grid::Levels(codes), Rule::In { left, present }) => {
                bits(&mut |i| if present >> codes[i] & 1 == 1 { left >> codes[i] & 1 == 1 } else { split.larger_left })
            }
            // Every value of the grid is a recorded one.
            _ => u64::MAX,
        }
    }
}

/// A mask of the first `count` of a grid's values.
fn first_bits(count: usize) -> u64 {
    if count >= MOST_GRID { u64::MAX } else { (1 << count) - 1 }
}

/// Friedman's partial dependence (2001) of each predictor, added up tree by tree: the forest's mean
/// answer over the rows given if all of them had one value of the predictor.
///
/// A row that is never asked the predictor on its way answers the same for the whole grid; one that
/// is goes on from the node that first asks it, the grid's values parting where that predictor is
/// asked and staying together elsewhere. The values that come to a leaf are the same for every row
/// that comes there, those every question about the predictor on the leaf's path lets by, so each
/// leaf's rows are counted and its answer added once. That gives the average of the definition
/// exactly, at about the cost of the rows' own ways down.
#[derive(Debug, Clone)]
pub struct Dependence {
    grids: Vec<Grid>,
    width: usize,
    /// For each predictor, a mean answer for each value of its grid, over the trees so far.
    total: Vec<Vec<f64>>,
    trees: usize,
    /// For the tree being added, how many rows come to each node by some value of each predictor,
    /// a node after another; all 0 between trees.
    arrived: Vec<u32>,
}

impl Dependence {
    pub fn new(grids: Vec<Grid>, width: usize) -> Self {
        assert!(grids.iter().all(|grid| grid.len() <= MOST_GRID), "at most {MOST_GRID} values");
        let total = grids.iter().map(|grid| vec![0.0; grid.len() * width]).collect();
        Self { grids, width, total, trees: 0, arrived: Vec::new() }
    }

    pub fn add(&mut self, tree: &Tree, answers: &Answers, table: &Table, rows: &[u32]) {
        let width = self.width;
        // What the rows not asked a predictor answer, in all and for each predictor what is asked.
        let mut whole = vec![0.0; width];
        let mut asked: Vec<Vec<f64>> = self.grids.iter().map(|_| vec![0.0; width]).collect();
        let mut parted: Vec<Vec<f64>> = self.grids.iter().map(|grid| vec![0.0; grid.len() * width]).collect();
        // Which of its own grid's values each node sends left.
        let left: Vec<u64> = tree
            .nodes
            .iter()
            .enumerate()
            .map(|(k, node)| node.split.as_ref().map_or(0, |split| self.grids[split.predictor as usize].left(tree, k)))
            .collect();
        let p = self.grids.len();
        self.arrived.resize(self.arrived.len().max(tree.nodes.len() * p), 0);
        // The leaves with rows by some value of a predictor, and which of its values.
        let mut reached: Vec<(u32, u32, u64)> = Vec::new();
        let mut path = Path::default();
        let mut waiting: Vec<(usize, u64)> = Vec::new();
        for &row in rows {
            let row = row as usize;
            path.follow(tree, table, row);
            let own = answers.at(path.leaf);
            for (sum, v) in whole.iter_mut().zip(own) {
                *sum += v;
            }
            for &(predictor, node) in &path.asked {
                let j = predictor as usize;
                for (sum, v) in asked[j].iter_mut().zip(own) {
                    *sum += v;
                }
                waiting.push((node as usize, first_bits(self.grids[j].len())));
                while let Some((mut node, mut mask)) = waiting.pop() {
                    while let Some(split) = &tree.nodes[node].split {
                        if split.predictor == predictor {
                            let (goes, stays) = (mask & left[node], mask & !left[node]);
                            let (a, b) = (tree.nodes[node].left as usize, tree.nodes[node].right as usize);
                            if goes == 0 {
                                node = b;
                            } else {
                                if stays != 0 {
                                    waiting.push((b, stays));
                                }
                                (node, mask) = (a, goes);
                            }
                        } else {
                            node = tree.child(table, node, row).expect("a split has children");
                        }
                    }
                    let count = &mut self.arrived[node * p + j];
                    if *count == 0 {
                        reached.push((node as u32, predictor, mask));
                    }
                    *count += 1;
                }
            }
        }
        for (node, predictor, mut mask) in reached {
            let (node, j) = (node as usize, predictor as usize);
            let count = f64::from(std::mem::take(&mut self.arrived[node * p + j]));
            let answer = answers.at(node);
            while mask != 0 {
                let i = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                for (sum, v) in parted[j][i * width..(i + 1) * width].iter_mut().zip(answer) {
                    *sum += count * v;
                }
            }
        }
        let n = rows.len() as f64;
        for ((total, asked), parted) in self.total.iter_mut().zip(&asked).zip(&parted) {
            for (i, sum) in total.iter_mut().enumerate() {
                let k = i % width;
                *sum += ((whole[k] - asked[k]) + parted[i]) / n;
            }
        }
        self.trees += 1;
    }

    pub fn grid(&self, predictor: usize) -> &Grid {
        &self.grids[predictor]
    }

    /// The mean answer at each value of a predictor's grid, a value after another.
    pub fn of(&self, predictor: usize) -> Vec<f64> {
        self.total[predictor].iter().map(|sum| sum / self.trees as f64).collect()
    }
}

/// What a predictor's values span among some rows: the lowest and highest number, or which levels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reach {
    Numbers(f64, f64),
    Levels(u64),
}

impl Reach {
    pub fn of(table: &Table, predictor: usize, rows: &[u32]) -> Self {
        match table.column(predictor) {
            Column::Numbers(values) => {
                let present = rows.iter().map(|&row| values[row as usize]).filter(|v| !v.is_nan());
                let (low, high) = present.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| (low.min(v), high.max(v)));
                Reach::Numbers(low, high)
            }
            Column::Levels { codes, .. } => {
                let present = rows.iter().map(|&row| codes[row as usize]).filter(|&code| code != MISSING);
                Reach::Levels(present.fold(0, |all, code| all | 1 << code))
            }
        }
    }

    /// Whether a row's value lies beyond them; a missing one does not.
    pub fn beyond(self, table: &Table, predictor: usize, row: usize) -> bool {
        match (self, table.column(predictor)) {
            (Reach::Numbers(low, high), Column::Numbers(values)) => values[row] < low || values[row] > high,
            (Reach::Levels(levels), Column::Levels { codes, .. }) => codes[row] != MISSING && levels >> codes[row] & 1 == 0,
            _ => false,
        }
    }
}

/// The rows of `rows` a sample left out.
pub fn left_out(rows: &[u32], counts: &[u32]) -> Vec<u32> {
    rows.iter().copied().filter(|&row| counts[row as usize] == 0).collect()
}

/// A sampled row's leaf in the tree just grown, or the one a row left out comes to.
#[inline]
pub fn leaf_of(tree: &Tree, table: &Table, work: &Workspace, row: usize) -> usize {
    match work.leaf_of[row] {
        NONE => tree.leaf(table, row),
        leaf => leaf as usize,
    }
}
