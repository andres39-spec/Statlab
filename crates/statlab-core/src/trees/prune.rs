//! Cost-complexity pruning (Breiman, Friedman, Olshen and Stone, Classification and Regression
//! Trees, 1984, section 3.3): for each price α of a leaf, the smallest subtree T with the lowest
//! R(T) + α·|T|. The subtrees are nested, so one number a node, the price at which its branch is cut,
//! holds them all.

use super::{NONE, Tree};

/// The nested subtrees of a tree, from the largest to the root alone.
#[derive(Debug, Clone)]
pub struct Pruning {
    /// The price α at which each node becomes a leaf: 0 where its branch lowers the risk by nothing,
    /// infinite in the tree's own leaves and in nodes that go with a cut above them.
    pub cut: Vec<f64>,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    /// The subtree is the best for prices from this one up to the next step's.
    pub alpha: f64,
    pub leaves: usize,
    /// How much lower its risk is than the root's alone.
    pub drop: f64,
}

/// How near the weakest link's price another's must be, as a share of it, to be cut with it.
const SAME: f64 = 1e-10;

/// The subtrees of a tree by weakest-link cutting. `drop[t]` is the fall in the risk R that node t's
/// own split brings (its gain, or the errors it saves), never below 0; anything in leaves is ignored.
/// The first step is the smallest subtree with the full tree's risk, at α = 0.
pub fn weakest_links(tree: &Tree, drop: &[f64]) -> Pruning {
    let nodes = &tree.nodes;
    let n = nodes.len();
    // Each branch's leaves and the fall in risk its splits bring together. Children come after
    // their parent.
    let mut leaves = vec![1usize; n];
    let mut below = vec![0.0f64; n];
    let total = nodes.iter().zip(drop).filter(|(node, _)| !node.is_leaf()).map(|(_, d)| d.max(0.0)).sum::<f64>();
    for t in (0..n).rev().filter(|&t| !nodes[t].is_leaf()) {
        let (l, r) = (nodes[t].left as usize, nodes[t].right as usize);
        leaves[t] = leaves[l] + leaves[r];
        below[t] = drop[t].max(0.0) + below[l] + below[r];
    }
    // Rounding in a risk the caller works out in doubles is not a gain.
    let nothing = total * 1e-14;
    let mut cut = vec![f64::INFINITY; n];
    let mut heap = std::collections::BinaryHeap::new();
    let price = |t: usize, leaves: &[usize], below: &[f64]| if below[t] <= nothing { 0.0 } else { below[t] / (leaves[t] - 1) as f64 };
    let mut stamp = vec![0u32; n];
    for t in (0..n).filter(|&t| !nodes[t].is_leaf()) {
        heap.push(Link { price: price(t, &leaves, &below), node: t, stamp: 0 });
    }
    let mut steps = vec![Step { alpha: 0.0, leaves: leaves[0], drop: below[0] }];
    let mut gone = vec![false; n];
    let mut alpha = 0.0f64;
    let mut stack = Vec::new();
    while let Some(link) = heap.pop() {
        let t = link.node;
        if gone[t] || stamp[t] != link.stamp {
            continue;
        }
        if link.price > alpha * (1.0 + SAME) {
            alpha = link.price;
            steps.push(Step { alpha, leaves: leaves[0], drop: below[0] });
        }
        // Cut the branch below t.
        cut[t] = alpha;
        gone[t] = true;
        stack.extend([nodes[t].left as usize, nodes[t].right as usize]);
        while let Some(s) = stack.pop() {
            if !gone[s] {
                gone[s] = true;
                if !nodes[s].is_leaf() {
                    stack.extend([nodes[s].left as usize, nodes[s].right as usize]);
                }
            }
        }
        leaves[t] = 1;
        below[t] = 0.0;
        let mut up = nodes[t].parent;
        while up != NONE {
            let p = up as usize;
            let (l, r) = (nodes[p].left as usize, nodes[p].right as usize);
            leaves[p] = leaves[l] + leaves[r];
            below[p] = drop[p].max(0.0) + below[l] + below[r];
            stamp[p] += 1;
            heap.push(Link { price: price(p, &leaves, &below), node: p, stamp: stamp[p] });
            up = nodes[p].parent;
        }
        let last = steps.last_mut().expect("a step");
        (last.leaves, last.drop) = (leaves[0], below[0]);
    }
    Pruning { cut, steps }
}

impl Pruning {
    /// Whether a node is a leaf of the best subtree at a price.
    pub fn stops(&self, tree: &Tree, node: usize, alpha: f64) -> bool {
        tree.nodes[node].is_leaf() || self.cut[node] <= alpha
    }

    /// The best subtree at a price as a tree of its own, numbered as the grower numbers nodes, with
    /// each of its nodes' number in the full tree.
    pub fn subtree(&self, tree: &Tree, alpha: f64) -> (Tree, Vec<usize>) {
        let mut kept = vec![0usize];
        let mut nodes = Vec::new();
        let mut counts = Vec::new();
        let mut parents = vec![NONE];
        let mut i = 0;
        while i < kept.len() {
            let from = kept[i];
            let mut node = tree.nodes[from].clone();
            node.parent = parents[i];
            if self.stops(tree, from, alpha) {
                (node.left, node.right, node.split, node.gain) = (NONE, NONE, None, 0.0);
            } else {
                kept.extend([node.left as usize, node.right as usize]);
                parents.extend([i as u32; 2]);
                (node.left, node.right) = (kept.len() as u32 - 2, kept.len() as u32 - 1);
            }
            counts.extend_from_slice(tree.class_counts(from));
            nodes.push(node);
            i += 1;
        }
        (Tree { nodes, classes: tree.classes, class_counts: counts, class_weight: tree.class_weight.clone() }, kept)
    }
}

/// A node with its price, the lowest first, then the node nearest the root.
struct Link {
    price: f64,
    node: usize,
    stamp: u32,
}

impl PartialEq for Link {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Link {}

impl PartialOrd for Link {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Link {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.price.total_cmp(&self.price).then(other.node.cmp(&self.node))
    }
}
