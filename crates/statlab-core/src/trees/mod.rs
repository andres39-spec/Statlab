//! Decision trees, grown by exact greedy search: the one tree grower behind the decision tree, the
//! random forest, gradient boosting and the model comparison (P12).
//!
//! A [`Table`] holds the predictors, each sorted once and shared by every tree; [`grow`] grows a
//! [`Tree`] for classes (Gini) or numbers (squared error) on the rows whose count is above 0, so a
//! bootstrap sample, a fold left out and rows still to be predicted are all counts on one table;
//! [`prune::weakest_links`] orders its subtrees by cost and complexity; [`folds`] deals rows into
//! folds and [`accuracy`] judges predictions.
//!
//! **Which split wins.** Every threshold between two consecutive distinct values of the node's rows
//! is tried, at their midpoint, with the rows whose value is missing sent right and then left, and at
//! the end the split of the recorded values from the missing ones. The gain of a split is the fall in
//! the node's weighted impurity, worked without cancellation as Σₖ(LₖW − NₖW_L)²/(W·W_L·W_R) for the
//! class weights L and N and (S_L·W − S·W_L)²/(W·W_L·W_R) for the sums about the node's mean. The
//! split taken is the first whose gain is within [`TIE`] times the node's impurity of the largest:
//! predictors in the order given, then thresholds from the lowest, then missing values right before
//! left. Gains equal in exact arithmetic part in their last bits, and in different last bits in
//! NumPy; taking the first within the tolerance gives one tree everywhere. A split whose gain is
//! itself within that tolerance of 0 is not made.
//!
//! **Categories** split by sets of levels. For numbers and for two classes the levels are put in the
//! order of their mean (or of the second class's share) and cut along it, which finds the best of
//! every subset (Fisher 1958; Breiman, Friedman, Olshen and Stone 1984, section 4.2.2). For three
//! classes or more every subset is tried up to [`EXHAUSTIVE_LEVELS`] levels in the node; past them
//! the levels are ordered by each class's share in turn and cut along each order, which can miss the
//! best subset. Missing values are a level of their own, so they too go to whichever side is better.

pub mod accuracy;
pub mod folds;
pub mod forest;
mod grow;
pub mod prune;

pub use grow::{Options, Target, Workspace, grow};

/// How near the largest gain a split's must be, as a share of the node's impurity, to tie with it.
pub const TIE: f64 = 1e-10;

/// With three classes or more, every subset of this many levels (a missing value counts as one) is
/// tried; past it, the cuts along each class's share.
pub const EXHAUSTIVE_LEVELS: usize = 10;

/// The most levels a categorical predictor may have.
pub const MAX_LEVELS: usize = 64;

/// A code for a level that is missing.
pub const MISSING: u32 = u32::MAX;

/// No node: a leaf's children, the root's parent.
pub const NONE: u32 = u32::MAX;

/// One predictor's values, a row each.
#[derive(Debug, Clone)]
pub enum Column {
    /// Finite numbers; NaN is missing.
    Numbers(Vec<f64>),
    /// Codes from 0 to `levels` − 1, at most [`MAX_LEVELS`] levels; [`MISSING`] is missing.
    Levels { codes: Vec<u32>, levels: usize },
}

impl Column {
    pub fn len(&self) -> usize {
        match self {
            Column::Numbers(values) => values.len(),
            Column::Levels { codes, .. } => codes.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether the row's value is missing.
    pub fn missing(&self, row: usize) -> bool {
        match self {
            Column::Numbers(values) => values[row].is_nan(),
            Column::Levels { codes, .. } => codes[row] == MISSING,
        }
    }
}

/// The predictors, each sorted once. Every tree grown on it, whatever its rows, shares the sort.
#[derive(Debug, Clone)]
pub struct Table {
    columns: Vec<Column>,
    /// For each predictor, its rows in rising order of value (rows of the same value in their own
    /// order, missing ones last), each packed as (rank of its value) · 2³² + row.
    sorted: Vec<Vec<u64>>,
    rows: usize,
}

impl Table {
    /// Panics when the columns differ in length, a code is past its levels or a predictor has more
    /// than [`MAX_LEVELS`] levels: the caller checks its data first.
    pub fn new(columns: Vec<Column>) -> Self {
        let rows = columns.first().map_or(0, Column::len);
        let sorted = columns
            .iter()
            .map(|column| {
                assert_eq!(column.len(), rows, "predictors of one length");
                match column {
                    Column::Numbers(values) => rank(values),
                    Column::Levels { codes, levels } => {
                        assert!(*levels <= MAX_LEVELS, "at most {MAX_LEVELS} levels");
                        assert!(codes.iter().all(|&code| code == MISSING || (code as usize) < *levels), "a level's code");
                        let mut packed: Vec<u64> = codes.iter().enumerate().map(|(i, &code)| pack(code, i)).collect();
                        packed.sort_unstable();
                        packed
                    }
                }
            })
            .collect();
        Self { columns, sorted, rows }
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn predictors(&self) -> usize {
        self.columns.len()
    }

    pub fn column(&self, predictor: usize) -> &Column {
        &self.columns[predictor]
    }
}

fn pack(rank: u32, row: usize) -> u64 {
    (u64::from(rank) << 32) | row as u64
}

/// The rows by rising value, each with the rank of its value among the distinct ones.
fn rank(values: &[f64]) -> Vec<u64> {
    let mut order: Vec<u32> = (0..values.len() as u32).filter(|&i| !values[i as usize].is_nan()).collect();
    order.sort_unstable_by(|&a, &b| {
        let (x, y) = (values[a as usize], values[b as usize]);
        x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal).then(a.cmp(&b))
    });
    let mut packed = Vec::with_capacity(values.len());
    let mut code = 0;
    for (i, &row) in order.iter().enumerate() {
        if i > 0 && values[row as usize] != values[order[i - 1] as usize] {
            code += 1;
        }
        packed.push(pack(code, row as usize));
    }
    packed.extend((0..values.len()).filter(|&i| values[i].is_nan()).map(|i| pack(MISSING, i)));
    packed
}

/// The question a node asks; a row for which it is true goes left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Rule {
    /// The value is at most this: the midpoint of the two neighbouring values of the node's rows.
    AtMost(f64),
    /// The level is one of the bits of `left`; `present` are the levels the node's rows had.
    In { left: u64, present: u64 },
    /// The value was recorded; a missing one goes right.
    Recorded,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Split {
    pub predictor: u32,
    pub rule: Rule,
    /// Where a missing value goes: where it did better when the node had some, else to the side with
    /// more rows (left when both have as many).
    pub missing_left: bool,
    /// Whether the left side has at least as many rows; a level the node never saw goes to that side.
    pub larger_left: bool,
}

/// A node of the tree. Weights are the rows' counts times their row or class weights.
#[derive(Debug, Clone)]
pub struct Node {
    pub parent: u32,
    /// The children, or [`NONE`] in a leaf.
    pub left: u32,
    pub right: u32,
    pub depth: u32,
    /// The rows, a row drawn twice counting twice.
    pub count: u32,
    pub weight: f64,
    /// The mean, or the predicted class (the first of those with the largest weight).
    pub value: f64,
    /// The sum of squares about the mean, or the weight times Gini's impurity.
    pub impurity: f64,
    /// The fall in impurity its split brings, 0 in a leaf.
    pub gain: f64,
    pub split: Option<Split>,
}

impl Node {
    pub fn is_leaf(&self) -> bool {
        self.split.is_none()
    }
}

/// A tree. Node 0 is the root; children come after their parent, the left one just before the right.
#[derive(Debug, Clone)]
pub struct Tree {
    pub nodes: Vec<Node>,
    /// The number of classes, 0 for numbers.
    pub classes: usize,
    /// Each node's count of each class, a node after another.
    class_counts: Vec<u32>,
    class_weight: Vec<f64>,
}

impl Tree {
    pub fn leaves(&self) -> usize {
        self.nodes.len().div_ceil(2)
    }

    pub fn depth(&self) -> u32 {
        self.nodes.iter().map(|node| node.depth).max().unwrap_or(0)
    }

    /// The node's count of each class.
    pub fn class_counts(&self, node: usize) -> &[u32] {
        &self.class_counts[node * self.classes..(node + 1) * self.classes]
    }

    /// The node's share of each class, by weight: the chances its rows predict.
    pub fn shares(&self, node: usize) -> impl Iterator<Item = f64> + '_ {
        let weight = self.nodes[node].weight;
        self.class_counts(node).iter().zip(&self.class_weight).map(move |(&count, w)| f64::from(count) * w / weight)
    }

    /// The child a row of the table goes to from a node, or `None` in a leaf.
    pub fn child(&self, table: &Table, node: usize, row: usize) -> Option<usize> {
        let split = self.nodes[node].split.as_ref()?;
        let left = goes_left(split, &table.columns[split.predictor as usize], row);
        Some(if left { self.nodes[node].left } else { self.nodes[node].right } as usize)
    }

    /// The leaf a row of the table comes to.
    pub fn leaf(&self, table: &Table, row: usize) -> usize {
        let mut node = 0;
        while let Some(next) = self.child(table, node, row) {
            node = next;
        }
        node
    }

    /// Each predictor's share of the fall in impurity: the sum of the gains of its splits.
    pub fn importance(&self, predictors: usize) -> Vec<f64> {
        let mut total = vec![0.0; predictors];
        for node in &self.nodes {
            if let Some(split) = &node.split {
                total[split.predictor as usize] += node.gain;
            }
        }
        total
    }
}

fn goes_left(split: &Split, column: &Column, row: usize) -> bool {
    match (column, split.rule) {
        (Column::Numbers(values), Rule::AtMost(threshold)) => {
            if values[row].is_nan() {
                split.missing_left
            } else {
                values[row] <= threshold
            }
        }
        (Column::Levels { codes, .. }, Rule::In { left, present }) => {
            let code = codes[row];
            if code == MISSING {
                split.missing_left
            } else if present >> code & 1 == 1 {
                left >> code & 1 == 1
            } else {
                split.larger_left
            }
        }
        (column, _) => !column.missing(row),
    }
}

/// The power of two that brings the largest of the values to between 1 and 2 (0 when all are 0): the
/// grower squares its numbers, so a caller whose numbers pass 1e±100 works them in this unit.
pub fn unit(values: impl IntoIterator<Item = f64>) -> i32 {
    let largest = values.into_iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    if largest == 0.0 {
        return 0;
    }
    // Subnormals carry their exponent in their digits.
    let (scaled, shift) = if largest < f64::MIN_POSITIVE { (largest * 2f64.powi(54), 54) } else { (largest, 0) };
    ((scaled.to_bits() >> 52 & 0x7ff) as i32 - 1023) - shift
}
