//! The grower: which rows a node holds, and the search for its split. Each predictor's rows are
//! sorted once, in the [`Table`], and split with their node, so a level of the tree costs one pass
//! over rows × predictors.

use super::{Column, EXHAUSTIVE_LEVELS, MISSING, NONE, Node, Rule, Split, TIE, Table, Tree};
use crate::numpy_random::NumpyRandom;
use std::collections::VecDeque;

/// What the tree predicts.
#[derive(Debug, Clone, Copy)]
pub enum Target<'a> {
    /// Each row's class, from 0 to `weight.len()` − 1, with each class's weight (1 each, or its prior
    /// chance over its share of the rows). Split by Gini's impurity.
    Classes { y: &'a [u32], weight: &'a [f64] },
    /// Each row's number (at most 1e100 in size: see [`super::unit`]) and, if they differ, its weight
    /// (0 or more). Split by squared error. A node whose numbers lie within `flat` of each other is
    /// not split: 0 for data, the size of rounding for boosting's residuals.
    Numbers { y: &'a [f64], weight: Option<&'a [f64]>, flat: f64 },
}

/// The limits on the tree. `Default` sets none.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    /// The most questions from the root to a leaf.
    pub max_depth: u32,
    /// The fewest rows a node needs to be split, and the fewest in each side; a row drawn twice
    /// counts twice.
    pub min_split: u32,
    pub min_leaf: u32,
    /// The most leaves. With a limit the tree grows best first: the leaf whose split gains most is
    /// split next (the first made of those within [`TIE`] times the root's impurity).
    pub max_leaves: Option<u32>,
    /// The least gain, in the units of the impurity.
    pub min_gain: f64,
    /// How many predictors, drawn at random, to try at each node; `None` tries them all.
    pub tries: Option<usize>,
}

impl Default for Options {
    fn default() -> Self {
        Self { max_depth: u32::MAX, min_split: 2, min_leaf: 1, max_leaves: None, min_gain: 0.0, tries: None }
    }
}

/// Room the grower uses again for each tree, and where each row of the last one ended.
#[derive(Debug, Default, Clone)]
pub struct Workspace {
    /// Each row's leaf in the last tree grown, [`NONE`] for the rows left out (count 0).
    pub leaf_of: Vec<u32>,
    /// Each predictor's rows, node after node, sorted within each.
    lists: Vec<Vec<u64>>,
    /// The rows in their own order, node after node.
    rows: Vec<u32>,
    left: Vec<bool>,
    spare: Vec<u64>,
    spare_rows: Vec<u32>,
}

/// The sums a side of a split is judged by.
trait Side: Clone {
    fn merge(&mut self, other: &Self);
    fn count(&self) -> u32;
}

/// A target with what its node's rows need.
trait Measure {
    type Side: Side;
    fn empty(&self) -> Self::Side;
    fn add(&self, side: &mut Self::Side, row: usize);
    /// Reads a node's rows and prepares them; its value, weight, impurity and whether it is pure.
    fn enter(&mut self, rows: &[u32]) -> Entered<Self::Side>;
    /// The gain of parting the node into this side and the rest, as a numerator and a denominator
    /// above 0, so that a split that is not the best yet costs no division.
    fn gain(&self, node: &Self::Side, weight: f64, left: &Self::Side) -> (f64, f64);
    /// A level's place in the order that finds the best subset, by one of [`Measure::orders`].
    fn place(&self, side: &Self::Side, order: usize) -> f64;
    /// How far apart two places must be to differ.
    fn same_place(&self, weight: f64, impurity: f64) -> f64;
    /// How many orders to cut along; 1 when it finds the best of all subsets.
    fn orders(&self) -> usize;
}

struct Entered<S> {
    side: S,
    weight: f64,
    value: f64,
    impurity: f64,
    pure: bool,
}

#[derive(Clone)]
struct ClassSide {
    counts: Vec<u32>,
    count: u32,
}

impl Side for ClassSide {
    fn merge(&mut self, other: &Self) {
        for (a, b) in self.counts.iter_mut().zip(&other.counts) {
            *a += b;
        }
        self.count += other.count;
    }

    fn count(&self) -> u32 {
        self.count
    }
}

struct Classes<'a> {
    y: &'a [u32],
    class_weight: &'a [f64],
    counts: Option<&'a [u32]>,
}

impl Classes<'_> {
    fn weight(&self, side: &ClassSide) -> f64 {
        side.counts.iter().zip(self.class_weight).map(|(&c, w)| f64::from(c) * w).sum()
    }
}

impl Measure for Classes<'_> {
    type Side = ClassSide;

    fn empty(&self) -> ClassSide {
        ClassSide { counts: vec![0; self.class_weight.len()], count: 0 }
    }

    #[inline]
    fn add(&self, side: &mut ClassSide, row: usize) {
        let count = self.counts.map_or(1, |counts| counts[row]);
        side.counts[self.y[row] as usize] += count;
        side.count += count;
    }

    fn enter(&mut self, rows: &[u32]) -> Entered<ClassSide> {
        let mut side = self.empty();
        for &row in rows {
            self.add(&mut side, row as usize);
        }
        let weight = self.weight(&side);
        let weighted = || side.counts.iter().zip(self.class_weight).map(|(&c, w)| f64::from(c) * w);
        let most = weighted().fold(0.0, f64::max);
        let value = weighted().position(|w| w >= most * (1.0 - 1e-12)).unwrap_or(0) as f64;
        // W·(1 − Σp²) as Σ wₖ(W − wₖ)/W, a sum of terms of one sign.
        let impurity = weighted().map(|w| w * (weight - w)).sum::<f64>() / weight;
        let pure = weighted().filter(|&w| w > 0.0).count() <= 1;
        Entered { weight, value, impurity, pure, side }
    }

    #[inline]
    fn gain(&self, node: &ClassSide, weight: f64, left: &ClassSide) -> (f64, f64) {
        let side = self.weight(left);
        let rest = weight - side;
        if !(side > 0.0 && rest > 0.0) {
            return (0.0, 1.0);
        }
        let mut sum = 0.0;
        for ((&l, &n), w) in left.counts.iter().zip(&node.counts).zip(self.class_weight) {
            let apart = w * (f64::from(l) * weight - f64::from(n) * side);
            sum += apart * apart;
        }
        (sum, weight * side * rest)
    }

    fn place(&self, side: &ClassSide, order: usize) -> f64 {
        // Two classes: the second's share of the rows, the same order as its share of the weight and
        // equal exactly when the counts say so.
        if self.class_weight.len() == 2 {
            return f64::from(side.counts[1]) / f64::from(side.count);
        }
        f64::from(side.counts[order]) * self.class_weight[order] / self.weight(side)
    }

    fn same_place(&self, _weight: f64, _impurity: f64) -> f64 {
        TIE
    }

    fn orders(&self) -> usize {
        if self.class_weight.len() <= 2 { 1 } else { self.class_weight.len() }
    }
}

#[derive(Clone, Copy)]
struct NumberSide {
    count: u32,
    weight: f64,
    sum: f64,
}

impl Side for NumberSide {
    fn merge(&mut self, other: &Self) {
        self.count += other.count;
        self.weight += other.weight;
        self.sum += other.sum;
    }

    fn count(&self) -> u32 {
        self.count
    }
}

struct Numbers<'a> {
    y: &'a [f64],
    flat: f64,
    /// Each row's count, weight times count, and that times its departure from its node's mean.
    rows: Vec<NumberSide>,
}

impl Measure for Numbers<'_> {
    type Side = NumberSide;

    fn empty(&self) -> NumberSide {
        NumberSide { count: 0, weight: 0.0, sum: 0.0 }
    }

    #[inline]
    fn add(&self, side: &mut NumberSide, row: usize) {
        side.merge(&self.rows[row]);
    }

    fn enter(&mut self, rows: &[u32]) -> Entered<NumberSide> {
        let (mut count, mut weight, mut sum) = (0, 0.0, 0.0);
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for &row in rows {
            let (y, r) = (self.y[row as usize], &self.rows[row as usize]);
            count += r.count;
            weight += r.weight;
            sum += r.weight * y;
            low = low.min(y);
            high = high.max(y);
        }
        if weight <= 0.0 {
            return Entered { side: NumberSide { count, weight, sum: 0.0 }, weight, value: 0.0, impurity: 0.0, pure: true };
        }
        // The departures from the mean, whose own rounding their sum then takes off.
        let mean = if high == low { low } else { sum / weight };
        let (mut off, mut squares) = (0.0, 0.0);
        for &row in rows {
            let r = &mut self.rows[row as usize];
            let d = self.y[row as usize] - mean;
            r.sum = r.weight * d;
            off += r.sum;
            squares += r.sum * d;
        }
        let impurity = (squares - off * off / weight).max(0.0);
        let pure = high - low <= self.flat || impurity == 0.0;
        Entered { side: NumberSide { count, weight, sum: off }, weight, value: mean + off / weight, impurity, pure }
    }

    #[inline]
    fn gain(&self, node: &NumberSide, weight: f64, left: &NumberSide) -> (f64, f64) {
        let rest = weight - left.weight;
        if !(left.weight > 0.0 && rest > 0.0) {
            return (0.0, 1.0);
        }
        // The left side's sum about the node's mean, times the node's weight.
        let apart = left.sum * weight - node.sum * left.weight;
        (apart * apart, weight * left.weight * rest)
    }

    fn place(&self, side: &NumberSide, _order: usize) -> f64 {
        if side.weight > 0.0 { side.sum / side.weight } else { 0.0 }
    }

    fn same_place(&self, weight: f64, impurity: f64) -> f64 {
        TIE * (impurity / weight).sqrt()
    }

    fn orders(&self) -> usize {
        1
    }
}

/// A split found: its gain, and what it asks.
#[derive(Debug, Clone, Copy)]
struct Found {
    gain: f64,
    predictor: u32,
    rule: Rule,
    missing_left: bool,
    /// Whether the node had rows with the value missing.
    some_missing: bool,
}

/// The splits that may still be the first within the tolerance of the largest gain: each gains more
/// than those before it, and all are within the tolerance of the last.
struct Best {
    tolerance: f64,
    largest: f64,
    kept: Vec<Found>,
}

impl Best {
    #[inline]
    fn try_split(&mut self, (over, under): (f64, f64), found: impl FnOnce(f64) -> Found) {
        if over > self.largest * under {
            self.largest = over / under;
            let least = self.largest - self.tolerance;
            self.kept.retain(|kept| kept.gain >= least);
            self.kept.push(found(self.largest));
        }
    }
}

/// A node waiting to be split, with its rows' place in the lists.
struct Open {
    node: usize,
    from: usize,
    to: usize,
    found: Found,
}

struct Grower<'a, M: Measure> {
    table: &'a Table,
    options: &'a Options,
    measure: M,
    rng: Option<&'a mut NumpyRandom>,
    work: &'a mut Workspace,
    nodes: Vec<Node>,
    sides: Vec<M::Side>,
    pure: Vec<bool>,
}

/// Grows a tree on the rows whose count is above 0 (`None`: every row once). At least one row must
/// count, and `rng` must be given when `options.tries` is below the number of predictors.
///
/// Nodes are searched in the order of their numbers, which is the order they are made in: level by
/// level, or best first when the leaves are limited. A node that is pure, at the depth limit, too
/// small, or past the last leaf allowed is not searched and draws nothing. When only some predictors
/// are tried, a node draws one permutation of them all (NumPy's `permutation`), and tries the first
/// `tries` in it whose value differs somewhere in the node, missing counting as a value.
pub fn grow(
    table: &Table,
    target: &Target,
    counts: Option<&[u32]>,
    options: &Options,
    rng: Option<&mut NumpyRandom>,
    work: &mut Workspace,
) -> Tree {
    let n = table.rows();
    let included = |row: usize| counts.is_none_or(|counts| counts[row] > 0);
    work.rows.clear();
    work.rows.extend((0..n as u32).filter(|&row| included(row as usize)));
    assert!(!work.rows.is_empty(), "a tree needs a row");
    work.lists.resize_with(table.predictors(), Vec::new);
    work.lists.truncate(table.predictors());
    for (list, sorted) in work.lists.iter_mut().zip(&table.sorted) {
        list.clear();
        list.extend(sorted.iter().filter(|&&entry| included(entry as u32 as usize)));
    }
    work.left.clear();
    work.left.resize(n, false);
    work.leaf_of.clear();
    work.leaf_of.resize(n, NONE);
    match *target {
        Target::Classes { y, weight } => {
            let measure = Classes { y, class_weight: weight, counts };
            let (nodes, sides) = Grower { table, options, measure, rng, work, nodes: vec![], sides: vec![], pure: vec![] }.run();
            Tree {
                nodes,
                classes: weight.len(),
                class_counts: sides.into_iter().flat_map(|side| side.counts).collect(),
                class_weight: weight.to_vec(),
            }
        }
        Target::Numbers { y, weight, flat } => {
            let rows = (0..n)
                .map(|row| {
                    let count = counts.map_or(1, |counts| counts[row]);
                    NumberSide { count, weight: f64::from(count) * weight.map_or(1.0, |w| w[row]), sum: 0.0 }
                })
                .collect();
            let measure = Numbers { y, flat, rows };
            let (nodes, _) = Grower { table, options, measure, rng, work, nodes: vec![], sides: vec![], pure: vec![] }.run();
            Tree { nodes, classes: 0, class_counts: vec![], class_weight: vec![] }
        }
    }
}

impl<M: Measure> Grower<'_, M> {
    fn run(mut self) -> (Vec<Node>, Vec<M::Side>) {
        let mut open = VecDeque::new();
        let n = self.work.rows.len();
        self.add_node(NONE, 0, 0, n);
        let most = self.options.max_leaves.map_or(usize::MAX, |most| most.max(1) as usize);
        if most > 1 {
            open.extend(self.search(0, 0, n));
        }
        let mut leaves = 1;
        while leaves < most {
            let next = if self.options.max_leaves.is_some() {
                // The first within the tolerance of the largest gain; they wait in number order.
                let largest = open.iter().map(|o| o.found.gain).fold(0.0, f64::max);
                let least = largest - TIE * self.nodes[0].impurity;
                open.iter().position(|o| o.found.gain >= least).and_then(|i| open.remove(i))
            } else {
                open.pop_front()
            };
            let Some(next) = next else { break };
            leaves += 1;
            let middle = self.part(&next);
            let children = [(next.from, middle), (middle, next.to)];
            let first = self.nodes.len();
            for (from, to) in children {
                self.add_node(next.node as u32, self.nodes[next.node].depth + 1, from, to);
            }
            let (left, right) = (self.nodes[first].count, self.nodes[first + 1].count);
            let larger_left = left >= right;
            let found = next.found;
            let node = &mut self.nodes[next.node];
            (node.left, node.right, node.gain) = (first as u32, first as u32 + 1, found.gain);
            let missing_left = if found.some_missing { found.missing_left } else { larger_left };
            node.split = Some(Split { predictor: found.predictor, rule: found.rule, missing_left, larger_left });
            if leaves < most && (self.may_split(first) || self.may_split(first + 1)) {
                self.part_lists(next.from, middle, next.to);
                for (i, (from, to)) in children.into_iter().enumerate() {
                    open.extend(self.search(first + i, from, to));
                }
            }
        }
        (self.nodes, self.sides)
    }

    fn add_node(&mut self, parent: u32, depth: u32, from: usize, to: usize) {
        let rows = &self.work.rows[from..to];
        let entered = self.measure.enter(rows);
        let id = self.nodes.len() as u32;
        for &row in rows {
            self.work.leaf_of[row as usize] = id;
        }
        self.nodes.push(Node {
            parent,
            left: NONE,
            right: NONE,
            depth,
            count: entered.side.count(),
            weight: entered.weight,
            value: entered.value,
            impurity: entered.impurity,
            gain: 0.0,
            split: None,
        });
        self.sides.push(entered.side);
        self.pure.push(entered.pure);
    }

    fn may_split(&self, node: usize) -> bool {
        let n = &self.nodes[node];
        !self.pure[node]
            && n.depth < self.options.max_depth
            && n.count >= self.options.min_split.max(2)
            && u64::from(n.count) >= 2 * u64::from(self.options.min_leaf.max(1))
    }

    /// The split a node's rows give, if one gains anything.
    fn search(&mut self, node: usize, from: usize, to: usize) -> Option<Open> {
        if !self.may_split(node) {
            return None;
        }
        let impurity = self.nodes[node].impurity;
        let lists = &self.work.lists;
        let varies = |p: usize| lists[p][from] >> 32 != lists[p][to - 1] >> 32;
        let p = self.table.predictors();
        let tries = self.options.tries.map_or(p, |m| m.max(1));
        let tried: Vec<usize> = if tries >= p {
            (0..p).filter(|&p| varies(p)).collect()
        } else {
            let mut order: Vec<usize> = (0..p).collect();
            self.rng.as_deref_mut().expect("a generator to draw predictors").shuffle(&mut order);
            let mut tried: Vec<usize> = order.into_iter().filter(|&p| varies(p)).take(tries).collect();
            tried.sort_unstable();
            tried
        };
        let mut best = Best { tolerance: TIE * impurity, largest: 0.0, kept: Vec::new() };
        for predictor in tried {
            let list = &self.work.lists[predictor][from..to];
            match self.table.column(predictor) {
                Column::Numbers(values) => self.thresholds(node, predictor, values, list, &mut best),
                Column::Levels { .. } => self.subsets(node, predictor, list, &mut best),
            }
        }
        let found = *best.kept.first()?;
        (found.gain > (TIE * impurity).max(self.options.min_gain)).then_some(Open { node, from, to, found })
    }

    /// Whether both sides have rows enough.
    #[inline]
    fn allowed(&self, node: usize, left: u32) -> bool {
        let least = self.options.min_leaf.max(1);
        left >= least && self.nodes[node].count - left >= least
    }

    fn thresholds(&self, node: usize, predictor: usize, values: &[f64], list: &[u64], best: &mut Best) {
        let (total, weight) = (&self.sides[node], self.nodes[node].weight);
        let present = list.partition_point(|&entry| entry >> 32 != u64::from(MISSING));
        let mut missing = self.measure.empty();
        for &entry in &list[present..] {
            self.measure.add(&mut missing, entry as u32 as usize);
        }
        let some_missing = present < list.len();
        let found = |gain, rule, missing_left| Found { gain, predictor: predictor as u32, rule, missing_left, some_missing };
        let mut left = self.measure.empty();
        for pair in list[..present].windows(2) {
            self.measure.add(&mut left, pair[0] as u32 as usize);
            if pair[0] >> 32 == pair[1] >> 32 {
                continue;
            }
            let rule = || Rule::AtMost(midpoint(values[pair[0] as u32 as usize], values[pair[1] as u32 as usize]));
            if self.allowed(node, left.count()) {
                let gain = self.measure.gain(total, weight, &left);
                best.try_split(gain, |gain| found(gain, rule(), false));
            }
            if some_missing {
                let mut with = left.clone();
                with.merge(&missing);
                if self.allowed(node, with.count()) {
                    let gain = self.measure.gain(total, weight, &with);
                    best.try_split(gain, |gain| found(gain, rule(), true));
                }
            }
        }
        if some_missing && present > 0 {
            self.measure.add(&mut left, list[present - 1] as u32 as usize);
            if self.allowed(node, left.count()) {
                let gain = self.measure.gain(total, weight, &left);
                best.try_split(gain, |gain| found(gain, Rule::Recorded, false));
            }
        }
    }

    fn subsets(&self, node: usize, predictor: usize, list: &[u64], best: &mut Best) {
        let (total, weight) = (&self.sides[node], self.nodes[node].weight);
        // The levels the node has, a missing value last, with their sums.
        let mut levels: Vec<(u32, M::Side)> = Vec::new();
        for &entry in list {
            let code = (entry >> 32) as u32;
            if levels.last().is_none_or(|(last, _)| *last != code) {
                levels.push((code, self.measure.empty()));
            }
            self.measure.add(&mut levels.last_mut().expect("a level").1, entry as u32 as usize);
        }
        let some_missing = levels.last().is_some_and(|(code, _)| *code == MISSING);
        let bit = |i: usize| if levels[i].0 == MISSING { 0 } else { 1u64 << levels[i].0 };
        let present = (0..levels.len()).map(bit).fold(0, |all, b| all | b);
        let found = |gain, left: u64, missing_left| Found {
            gain,
            predictor: predictor as u32,
            rule: Rule::In { left, present },
            missing_left,
            some_missing,
        };
        let q = levels.len();
        let orders = self.measure.orders();
        if orders > 1 && q <= EXHAUSTIVE_LEVELS {
            // Every subset with the first level on the left: bit j of the mask is level j + 1.
            let all = (1usize << (q - 1)) - 1;
            let mut sums: Vec<M::Side> = Vec::with_capacity(all);
            sums.push(levels[0].1.clone());
            for mask in 0..all {
                if mask > 0 {
                    let mut sum = sums[mask & (mask - 1)].clone();
                    sum.merge(&levels[mask.trailing_zeros() as usize + 1].1);
                    sums.push(sum);
                }
                if self.allowed(node, sums[mask].count()) {
                    let gain = self.measure.gain(total, weight, &sums[mask]);
                    best.try_split(gain, |gain| {
                        let left = (1..q).filter(|j| mask >> (j - 1) & 1 == 1).map(bit).fold(bit(0), |all, b| all | b);
                        found(gain, left, some_missing && mask >> (q - 2) & 1 == 1)
                    });
                }
            }
            return;
        }
        let same = self.measure.same_place(weight, self.nodes[node].impurity);
        for order in 0..orders {
            let places: Vec<f64> = levels.iter().map(|(_, side)| self.measure.place(side, order)).collect();
            let sorted = in_order(&places, same);
            let mut left = self.measure.empty();
            for cut in 1..q {
                left.merge(&levels[sorted[cut - 1]].1);
                if !self.allowed(node, left.count()) {
                    continue;
                }
                let gain = self.measure.gain(total, weight, &left);
                best.try_split(gain, |gain| {
                    // With one order the left side holds the lower levels; with several, the first level.
                    let flip = orders > 1 && !sorted[..cut].contains(&0);
                    let side = if flip { &sorted[cut..] } else { &sorted[..cut] };
                    let missing_left = some_missing && side.contains(&(q - 1));
                    found(gain, side.iter().map(|&i| bit(i)).fold(0, |all, b| all | b), missing_left)
                });
            }
        }
    }

    /// Parts a node's rows by its split, each side in its own order; where the right side starts.
    fn part(&mut self, open: &Open) -> usize {
        let Workspace { rows, left, spare_rows, .. } = &mut *self.work;
        let found = &open.found;
        let split = Split { predictor: found.predictor, rule: found.rule, missing_left: found.missing_left, larger_left: false };
        let column = self.table.column(found.predictor as usize);
        spare_rows.clear();
        let mut to = open.from;
        for i in open.from..open.to {
            let row = rows[i];
            let goes = super::goes_left(&split, column, row as usize);
            left[row as usize] = goes;
            if goes {
                rows[to] = row;
                to += 1;
            } else {
                spare_rows.push(row);
            }
        }
        rows[to..open.to].copy_from_slice(spare_rows);
        to
    }

    /// The same for every predictor's sorted list.
    fn part_lists(&mut self, from: usize, middle: usize, to: usize) {
        let Workspace { lists, left, spare, .. } = &mut *self.work;
        spare.resize(spare.len().max(to - middle), 0);
        for list in lists {
            let list = &mut list[from..to];
            let (mut l, mut r) = (0, 0);
            for i in 0..list.len() {
                let entry = list[i];
                // Written to both sides, moved on in one: no branch to guess.
                let goes = left[entry as u32 as usize];
                list[l] = entry;
                if let Some(slot) = spare.get_mut(r) {
                    *slot = entry;
                }
                l += usize::from(goes);
                r += usize::from(!goes);
            }
            list[l..].copy_from_slice(&spare[..r]);
        }
    }
}

/// The places' order from the lowest; places within `same` of the one before are in their own order,
/// since rounding would otherwise set it.
fn in_order(places: &[f64], same: f64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..places.len()).collect();
    order.sort_by(|&a, &b| places[a].total_cmp(&places[b]).then(a.cmp(&b)));
    let mut start = 0;
    for i in 1..=order.len() {
        if i == order.len() || places[order[i]] - places[order[i - 1]] > same {
            order[start..i].sort_unstable();
            start = i;
        }
    }
    order
}

/// Halfway between two neighbouring values, and never up to the higher one.
pub(super) fn midpoint(low: f64, high: f64) -> f64 {
    let sum = low + high;
    let middle = if sum.is_finite() { sum / 2.0 } else { low / 2.0 + high / 2.0 };
    if middle >= low && middle < high { middle } else { low }
}
