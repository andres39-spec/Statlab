//! Stat › Predictive analytics › Decision tree (P12). The builder writes Show-code Python that grows,
//! prunes and judges the tree with NumPy by the engine's own rules, draw for draw (statlab-engine's
//! `decision_tree.rs` on statlab-core's `trees`); also the engine's input, and the reader that turns
//! its output into a "test" result with the tree drawn as an outline.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{ColumnType, Worksheet};

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, values_of};
use crate::views::plain::decision_tree::{Study, decision_tree_readings, decision_tree_story};

/// The most classes, predictors and levels of one predictor, as the engine takes them.
pub const MOST_CLASSES: usize = 20;
pub const MOST_LEVELS: usize = 50;
pub const MOST_PREDICTORS: usize = 50;
/// The leaves drawn before the rest is folded, and the sizes and importances listed.
const MOST_DRAWN: usize = 20;
const MOST_SIZES: usize = 40;
const MOST_BARS: usize = 12;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct DecisionTreeSettings {
    pub response: usize,
    /// Whether a response in numbers names classes; one in text always does.
    pub classes: bool,
    pub continuous: Vec<usize>,
    pub categorical: Vec<usize>,
    /// "data", "equal" or "given", with the chances given in the classes' order.
    pub prior: String,
    pub priors: Option<Vec<f64>>,
    pub max_depth: Option<f64>,
    pub min_split: f64,
    pub min_leaf: f64,
    /// "folds", "held" or "none".
    pub validation: String,
    pub folds: f64,
    pub share: f64,
    pub groups: Option<usize>,
    pub seed: f64,
    /// "one-se", "smallest" or "leaves".
    pub size: String,
    pub leaves: Option<f64>,
}

const HEADER: &str = r#"# Decision tree, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy.
import math

import numpy as np

"#;

pub(super) const CODE: &str = r#"TIE = 1e-10  # gains this near the largest, as a share of the node's impurity, are the same but for rounding
MOST_LEAVES = 200  # larger trees are not judged

p, rows_given = len(predictors), len(response)
if not 1 <= p <= 50:
    raise ValueError("Choose 1 to 50 predictors.")
if classes and not 2 <= len(classes) <= 20:
    raise ValueError("Choose a response with 2 to 20 classes.")
if min_leaf < 1 or min_split < 2 or max_depth == 0:
    raise ValueError("A leaf needs at least 1 row, a split at least 2, and the tree at least 1 question.")
some = [any(x["values"][i] is not None for x in predictors) for i in range(rows_given)]
by_group = groups if validation != "none" else None
used = [i for i in range(rows_given) if response[i] is not None and some[i] and (by_group is None or by_group[i] is not None)]
open_rows = [i for i in range(rows_given) if response[i] is None and some[i]]
n = len(used)
left_out = sum(v is not None for v in response) - n
if n < 4:
    raise ValueError(f"There are too few rows with a response and a predictor: 4 or more are needed, and there are {n}.")
if n > 100000:
    raise ValueError("A decision tree takes at most 100000 rows.")
if validation != "none" and not 3 <= folds <= 50:
    raise ValueError("Choose 3 to 50 folds.")
heavy = 8 if classes and len(classes) > 2 else 1
grown = 1 if validation == "none" else folds + 1 + (folds * (folds - 1) // 2 if validation == "folds" and size != "leaves" else 0)
if n * sum(heavy if x["levels"] else 1 for x in predictors) * grown > 20000000:
    raise ValueError("That is too much work: use fewer rows, predictors or folds.")
predicted_of, open_rows = len(open_rows), open_rows[:1000]
taken = used + open_rows
columns = []  # NaN is missing in a column of numbers, -1 in one of levels
for x in predictors:
    if x["levels"]:
        if len(x["levels"]) > 50:
            raise ValueError("A categorical predictor may have at most 50 levels.")
        columns.append(np.array([-1 if x["values"][i] is None else x["values"][i] for i in taken]))
    else:
        columns.append(np.array([math.nan if x["values"][i] is None else x["values"][i] for i in taken], dtype=float))
raw = [response[i] for i in used]
if not classes and max(map(abs, raw)) > 1e300 or any(not x["levels"] and any(v is not None and abs(v) > 1e300 for v in x["values"]) for x in predictors):
    raise ValueError("Values past 1e300 in size cannot be used.")

if classes:
    y = np.array(raw + [0] * len(open_rows))
    class_counts = np.bincount(y[:n], minlength=len(classes))
    if (class_counts > 0).sum() < 2:
        raise ValueError("Every row has the same class, so there is nothing to predict.")
    if (class_counts == 0).any():
        raise ValueError("Every class needs a row with a response and a predictor.")
    if prior == "data":
        chances = class_counts / n
    elif prior == "equal":
        chances = np.full(len(classes), 1 / len(classes))
    else:
        # As shares of the largest first, whose sum no chances can take past the largest number.
        chances = np.array(given) / max(given)
        chances = chances / math.fsum(chances)
        if len(given) != len(classes) or min(chances) <= 0:
            raise ValueError("Give a chance above 0 for each class.")
else:
    if len(set(raw)) == 1:
        raise ValueError("Every value of the response is the same, so there is nothing to predict.")
    # The numbers as departures from the first, in units of a power of two.
    origin = raw[0]
    y = np.array([v - origin for v in raw] + [0.0] * len(open_rows))
    unit = math.frexp(np.abs(y).max())[1] - 1
    y = np.ldexp(y, -unit)


def class_weights(counts):
    """The weight of a row of each class: its prior chance over its share of the rows."""
    if prior == "data":
        return np.ones(len(classes))
    return np.array([c * (counts.sum() / k) if k else 0.0 for c, k in zip(chances, counts)])


row_weight = class_weights(class_counts) if classes else None


def missing(j, rows):
    return np.isnan(columns[j][rows]) if not predictors[j]["levels"] else columns[j][rows] < 0


class Tree:
    """A tree grown on some rows, level by level, by trying every question at every node."""

    def __init__(self, rows):
        if classes:
            self.weights = class_weights(np.bincount(y[rows], minlength=len(classes)))
        self.nodes = [self.node(rows, 0, None)]
        at = 0
        while at < len(self.nodes):
            node = self.nodes[at]
            node["question"] = q = self.search(node)
            if q:
                left = self.goes_left(q, node["rows"])
                q["left"] = len(self.nodes)
                self.nodes += [self.node(node["rows"][side], node["depth"] + 1, at) for side in (left, ~left)]
            at += 1
        self.weight = self.nodes[0]["weight"]

    def node(self, rows, depth, parent):
        out = {"rows": rows, "depth": depth, "parent": parent}
        if classes:
            counts = np.bincount(y[rows], minlength=len(classes))
            by = counts * self.weights
            w = math.fsum(by)
            value = int(np.argmax(by >= by.max() * (1 - 1e-12)))
            out.update(counts=counts, weight=w, value=value, impurity=math.fsum(by * (w - by)) / w, risk=math.fsum(np.delete(by, value)))
        else:
            mean = math.fsum(y[rows]) / len(rows)
            squares = math.fsum((y[rows] - mean) ** 2) if np.ptp(y[rows]) else 0.0
            out.update(weight=float(len(rows)), value=mean, impurity=squares, risk=squares)
        return out

    def search(self, node):
        """The question that takes most off the node's impurity, the first of those alike."""
        rows, size = node["rows"], len(node["rows"])
        if node["impurity"] == 0 or (max_depth is not None and node["depth"] >= max_depth) or size < max(min_split, 2 * min_leaf):
            return None
        # What each row adds to a side: its class's counts, or its departure from the node's mean.
        add = np.eye(len(classes))[y[rows]] if classes else (y[rows] - node["value"])[:, None]
        total, found, best = add.sum(axis=0), [], 0.0
        for j in range(p):
            sides, sizes, asked = (self.subsets if predictors[j]["levels"] else self.thresholds)(j, rows, add, node)
            if not len(sizes):
                continue
            if classes:
                w = sides @ self.weights
                over = ((self.weights * (sides * node["weight"] - total * w[:, None])) ** 2).sum(axis=1)
            else:
                w = sizes
                over = (sides[:, 0] * size - total[0] * w) ** 2
            rest = node["weight"] - w
            fits = (sizes >= min_leaf) & (size - sizes >= min_leaf) & (w > 0) & (rest > 0)
            gain = np.where(fits, over / np.where(fits, node["weight"] * w * rest, 1), 0)
            best = max(best, gain.max())
            found.append((gain, asked, j))
        for gain, asked, j in found:
            near = np.flatnonzero(gain >= best - TIE * node["impurity"])
            if len(near):
                k = near[0]
                if gain[k] <= TIE * node["impurity"]:
                    return None
                q = dict(asked(k), predictor=j, gain=gain[k])
                left = self.goes_left(q, rows)
                q["largerLeft"] = bool(2 * left.sum() >= size)
                if not missing(j, rows).any():
                    q["missingLeft"] = q["largerLeft"]
                return q
        return None

    def thresholds(self, j, rows, add, node):
        """Every threshold between two values, with the missing ones right and then left; then
        "recorded or missing"."""
        x = columns[j][rows]
        gone = np.isnan(x)
        order = np.argsort(x, kind="stable")[: len(x) - gone.sum()]
        v, run = x[order], np.cumsum(add[order], axis=0)
        ends = np.flatnonzero(v[1:] > v[:-1])
        sides, sizes, missed = run[ends], ends + 1.0, gone.sum()
        if missed:
            sides = np.stack([sides, sides + add[gone].sum(axis=0)], axis=1).reshape(-1, add.shape[1])
            sizes = np.stack([sizes, sizes + missed], axis=1).ravel()
            if len(v):
                sides, sizes = np.vstack([sides, run[-1]]), np.append(sizes, len(v))

        def asked(k):
            if missed and k == 2 * len(ends):
                return {"recorded": True, "missingLeft": False}
            low, high = (float(x) for x in v[ends[k // 2 if missed else k] + np.array([0, 1])])
            middle = low / 2 + high / 2 if math.isinf(low + high) else (low + high) / 2
            return {"at": middle if low <= middle < high else low, "missingLeft": bool(missed and k % 2)}
        return sides, sizes, asked

    def subsets(self, j, rows, add, node):
        """Sets of levels, a missing value being the last level: with three classes or more every one up
        to 10 levels, past it the cuts along each class's share; else the cuts along the levels' means."""
        x = columns[j][rows]
        levels = sorted(set(x.tolist()), key=lambda v: (v < 0, v))
        if len(levels) < 2:
            return None, [], None
        sums = np.array([add[x == v].sum(axis=0) for v in levels])
        sizes = np.array([(x == v).sum() for v in levels], dtype=float)
        if classes and len(classes) > 2 and len(levels) <= 10:
            masks = np.arange(2 ** (len(levels) - 1) - 1)
            holds = np.column_stack([np.ones(len(masks), int)] + [masks >> b & 1 for b in range(len(levels) - 1)])
            sets = [[levels[i] for i in np.flatnonzero(line)] for line in holds] if len(masks) < 64 else None
            chosen = lambda k: sets[k] if sets else [levels[i] for i in np.flatnonzero(holds[k])]
        else:
            holds, chosen_sets, same = [], [], TIE
            for k in range(len(classes) if classes and len(classes) > 2 else 1):
                if not classes:
                    place, same = sums[:, 0] / sizes, TIE * math.sqrt(node["impurity"] / node["weight"])
                elif len(classes) == 2:
                    place = sums[:, 1] / sizes
                else:
                    place = sums[:, k] * self.weights[k] / (sums @ self.weights)
                order, at = np.argsort(place, kind="stable").tolist(), 0
                for i in range(1, len(order) + 1):  # places alike keep the levels' own order
                    if i == len(order) or place[order[i]] - place[order[i - 1]] > same:
                        order[at:i] = sorted(order[at:i])
                        at = i
                for cut in range(1, len(order)):
                    holds.append(np.isin(np.arange(len(levels)), order[:cut]).astype(int))
                    side = order[cut:] if classes and len(classes) > 2 and 0 not in order[:cut] else order[:cut]
                    chosen_sets.append([levels[i] for i in side])
            holds, chosen = np.array(holds), lambda k: chosen_sets[k]

        def asked(k):
            side = chosen(k)
            return {"in": sorted(v for v in side if v >= 0), "present": [v for v in levels if v >= 0], "missingLeft": -1 in side}
        return holds @ sums, holds @ sizes, asked

    def goes_left(self, q, rows):
        """Which rows answer yes."""
        x, gone = columns[q["predictor"]][rows], missing(q["predictor"], rows)
        if "recorded" in q:
            return ~gone
        yes = x <= q["at"] if "at" in q else np.where(np.isin(x, q["present"]), np.isin(x, q["in"]), q.get("largerLeft", False))
        return np.where(gone, q["missingLeft"], yes)

    def prune(self):
        """The nested smaller trees, one price of a leaf after another: each step cuts the branches that
        earn the least per leaf. `cut` is the price at which each node becomes a leaf."""
        nodes, inf = self.nodes, math.inf
        splits = [k for k, node in enumerate(nodes) if node["question"]]
        saved = [0.0] * len(nodes)
        for k in splits:
            left = nodes[k]["question"]["left"]
            fall = nodes[k]["risk"] - nodes[left]["risk"] - nodes[left + 1]["risk"] if classes else nodes[k]["question"]["gain"]
            saved[k] = max(fall, 0.0)
        nothing = sum(saved) * 1e-14
        self.cut, self.steps, price = [inf] * len(nodes), [[0.0, 0]], 0.0
        alive = set(splits)
        while True:
            # Each branch's leaves and what its questions save together, from the bottom up.
            leaves, below = [1] * len(nodes), [0.0] * len(nodes)
            for k in reversed(splits):
                if k in alive:
                    left = nodes[k]["question"]["left"]
                    leaves[k] = leaves[left] + leaves[left + 1]
                    below[k] = saved[k] + below[left] + below[left + 1]
            self.steps[-1][1] = leaves[0]
            if not alive:
                return
            costs = {k: 0.0 if below[k] <= nothing else below[k] / (leaves[k] - 1) for k in alive}
            if min(costs.values()) > price * (1 + TIE):
                price = min(costs.values())
                self.steps.append([price, 0])
            for k in sorted(k for k in alive if costs[k] <= price * (1 + TIE)):
                if k in alive:
                    self.cut[k] = price
                    branch = [k]
                    while branch:
                        t = branch.pop()
                        if t in alive:
                            alive.discard(t)
                            branch += [nodes[t]["question"]["left"], nodes[t]["question"]["left"] + 1]

    def ends(self, rows, prices):
        """The node each row stops at in the best tree at each price: a list for each price."""
        out = np.empty((len(prices), len(rows)), dtype=int)

        def walk(k, at, inside, last):
            # The first price at which the node is a leaf.
            node = self.nodes[k]
            first = next((i for i in range(last) if self.cut[k] <= prices[i]), last) if node["question"] else 0
            out[first:last, at] = k
            if first and len(at):
                left = self.goes_left(node["question"], inside)
                child = node["question"]["left"]
                walk(child, at[left], inside[left], first)
                walk(child + 1, at[~left], inside[~left], first)
        walk(0, np.arange(len(rows)), rows, len(prices))
        return out

    def shares(self, k):
        return self.nodes[k]["counts"] * self.weights / self.nodes[k]["weight"]


def renumbered(values):
    names = sorted(set(values))
    return np.array([names.index(v) for v in values])


def shuffled(rng, rows):
    """The places of some rows shuffled, and then sorted by class so that each fold gets its share of each."""
    order = rng.permutation(len(rows))
    return order[np.argsort(y[rows][order], kind="stable")] if classes else order


def dealt(rng, rows, codes, folds):
    """The fold of each of some rows, whole groups to one fold."""
    fold = np.zeros(len(rows), dtype=int)
    if codes is None:
        fold[shuffled(rng, rows)] = np.arange(len(rows)) % folds
        return fold
    filled = np.zeros(folds, dtype=int)
    for g in rng.permutation(codes.max() + 1):  # each group into the fold with the fewest rows
        f = np.argmin(filled)
        fold[codes == g] = f
        filled[f] += (codes == g).sum()
    return fold


# The folds that choose the size, on the rows the tree is grown on, and the rows held out, if any.
rng = np.random.default_rng(seed)
codes = renumbered([by_group[i] for i in used]) if by_group else None
units = codes.max() + 1 if by_group else n
grown_on, fold, out = np.arange(n), np.zeros(n, dtype=int), np.zeros(n, dtype=bool)
if validation == "folds":
    if units < folds:
        raise ValueError(f"There are {units} {'groups' if by_group else 'rows'}, too few for {folds} folds.")
    fold = dealt(rng, grown_on, codes, folds)
elif validation == "held":
    if units < 3:
        raise ValueError("Holding rows out by group needs at least 3 groups.")
    held = min(max(math.floor(share * n + 0.5), 1), n - 2)
    if by_group:
        for g in rng.permutation(units)[:-1]:
            if out.sum() >= held:
                break
            out |= codes == g
    else:
        at = np.arange(n)
        out[shuffled(rng, at)] = (at + 1) * held // n > at * held // n
    # Folds of what is left choose the size, so that the rows held out judge and no more.
    grown_on = np.flatnonzero(~out)
    left = renumbered(codes[grown_on].tolist()) if by_group else None
    units = left.max() + 1 if by_group else len(grown_on)
    if units < 2:
        raise ValueError("Too few groups are left to grow the tree on: hold out fewer rows, or take folds.")
    folds = min(folds, units)
    fold[grown_on] = dealt(rng, grown_on, left, folds)
if len(set(y[grown_on].tolist())) == 1:
    raise ValueError("The rows left to grow the tree on all have the same response: hold out fewer rows, or take folds.")
parts = {}


def without(*aside):
    """The tree of the rows of every other fold, pruned."""
    key = tuple(sorted(aside))
    if key not in parts:
        parts[key] = Tree(grown_on[~np.isin(fold[grown_on], key)])
        parts[key].prune()
    return parts[key]


def loss(rows, trees, of, line):
    """The error of the nodes the rows stop at: each row's tree is trees[of]."""
    values = np.array([trees[f].nodes[node]["value"] for f, node in zip(of, line)])
    return (y[rows] - values) ** 2 if not classes else np.where(y[rows] == values, 0.0, row_weight[y[rows]])


def scatter(off, rows):
    """The sum of squared departures from the mean, a group's added up first: its rows vary together."""
    if by_group:
        off = np.bincount(codes[rows], weights=off)
    return math.fsum(off ** 2)


def sizes_of(*aside):
    """The sizes of the tree of every other fold's rows, each with its error and standard error on those
    rows by trees grown without the fold each is in, and the place of the size chosen."""
    whole = without(*aside)
    steps = [step for step in whole.steps if step[1] <= MOST_LEAVES]
    if size == "leaves" and aside:
        return whole, steps, None, None, next(i for i, step in enumerate(steps) if step[1] <= leaves)
    rows = grown_on[~np.isin(fold[grown_on], aside)]
    # A tree grown without a fold is taken at the price between each size's and the next one's.
    prices = [step[0] / whole.weight for step in steps]
    between = [math.sqrt(a * b) * (1 + 1e-9) for a, b in zip(prices, prices[1:])] + [math.inf]
    losses = np.empty((len(steps), len(rows)))
    for f in range(folds):
        if f not in aside:
            part, own = without(f, *aside), fold[rows] == f
            line = part.ends(rows[own], [price * part.weight for price in between])
            losses[:, own] = [loss(rows[own], [part], np.zeros(own.sum(), dtype=int), ends) for ends in line]
    errors = [math.fsum(line) / len(rows) for line in losses]
    guess = errors[-1] if not classes else 1.0  # numbers' errors are told against that of guessing the mean
    if guess == 0:
        return whole, steps, None, None, len(steps) - 1
    ses = [math.sqrt(scatter(line - e, rows)) / len(rows) / guess for line, e in zip(losses, errors)]
    errors = [e / guess for e in errors]
    # The size: within one standard error of the least error, the least itself, or the leaves given.
    slack = 1e-12 * max(errors[-1], 1e-3)
    least = max(i for i, e in enumerate(errors) if e <= min(errors) + slack)
    if size == "leaves":
        return whole, steps, errors, ses, next(i for i, step in enumerate(steps) if step[1] <= leaves)
    limit = errors[least] + (ses[least] if size == "one-se" else 0.0)
    return whole, steps, errors, ses, max(i for i, e in enumerate(errors) if e <= limit + slack)


best = limit = errors = ses = None
if validation == "none":
    tree = without()
    steps = [step for step in tree.steps if step[1] <= MOST_LEAVES]
    chosen = next(i for i, step in enumerate(steps) if step[1] <= leaves) if size == "leaves" else 0
else:
    tree, steps, errors, ses, chosen = sizes_of()
    if errors is None:
        raise ValueError("The rows held out all have the value guessing the mean gives, so they cannot judge a tree.")
    slack = 1e-12 * max(errors[-1], 1e-3)
    best = max(i for i, e in enumerate(errors) if e <= min(errors) + slack)
    limit = errors[best] + ses[best]

# What judges the tree: rows that had no part in it nor in its size. Each fold is judged by the tree the
# same choice makes of the other folds' rows alone; rows held out, by the tree itself.
judged, trees, of, line, gain = np.flatnonzero(out), [tree], np.zeros(n, dtype=int), None, None
if validation == "folds":
    judged, of, line = np.arange(n), fold, np.empty(n, dtype=int)
    trees = []
    for f in range(folds):
        part, theirs, _, _, at = sizes_of(f)
        line[fold == f] = part.ends(np.flatnonzero(fold == f), [theirs[at][0]])[0]
        trees.append(part)
elif validation == "held":
    line, of = tree.ends(judged, [steps[chosen][0]])[0], of[judged]
if len(judged):
    # Beside one simple guess for them all: the mean or commonest class of the rows the tree is grown on.
    guessed = loss(judged, [tree], np.zeros(len(judged), dtype=int), np.zeros(len(judged), dtype=int))
    whole, m = math.fsum(guessed) / len(judged) if not classes else 1.0, len(judged)
    if whole == 0:
        raise ValueError("The rows held out all have the value guessing the mean gives, so they cannot judge a tree.")
    less = guessed - loss(judged, trees, of, line)
    mean, units = math.fsum(less) / m, len(set(codes[judged].tolist())) if by_group else m
    error = math.sqrt(scatter(less - mean, judged) * units / (units - 1)) / m / whole if units > 1 else None
    gain = {"value": mean / whole, "error": error}


def measures(rows, trees, of, line):
    """How well the nodes the rows stop at predict them."""
    own, m = y[rows], len(rows)
    values = np.array([trees[f].nodes[node]["value"] for f, node in zip(of, line)])
    if not classes:
        off = own - values
        mean = math.fsum(own) / m
        sse, sst = math.fsum(off ** 2), math.fsum((own - mean) ** 2)
        return {"r2": 1 - sse / sst if sst else None, "rmse": math.ldexp(math.sqrt(sse / m), unit), "mae": math.ldexp(math.fsum(abs(off)) / m, unit)}
    table = [[int(((own == a) & (values == b)).sum()) for b in range(len(classes))] for a in range(len(classes))]
    chance = np.array([trees[f].shares(node) for f, node in zip(of, line)])
    given = np.maximum(chance[np.arange(m), own], 0.5 / m)
    out = {"table": table, "wrong": int((own != values).sum()), "error": math.fsum(np.where(own == values, 0.0, row_weight[own])) / m,
           "logLoss": math.fsum(-np.log(given)) / m, "auc": None, "roc": None}
    if len(classes) == 2 and 0 < own.sum() < m:
        # The rows caught and the false alarms as the chance that raises the alarm falls.
        score = np.round(chance[:, 1] * 1e12)
        cuts = np.unique(score)[::-1]
        caught = [0] + [int((own[score >= c] == 1).sum()) for c in cuts]
        false = [0] + [int((own[score >= c] == 0).sum()) for c in cuts]
        events, others = caught[-1], false[-1]
        out["auc"] = sum((b - a) * (c + d) for a, b, c, d in zip(false, false[1:], caught, caught[1:])) / 2 / (events * others)
        every = -(-len(caught) // 500)
        out["roc"] = [[false[i] / others, caught[i] / events] for i in range(len(caught)) if i % every == 0 or i + 1 == len(caught)]
    return out


# The chosen tree, its nodes numbered level by level.
price = steps[chosen][0]
order = [0]
for t in order:
    if tree.cut[t] > price and tree.nodes[t]["question"]:
        order += [tree.nodes[t]["question"]["left"], tree.nodes[t]["question"]["left"] + 1]
place = {t: i for i, t in enumerate(order)}
restore = (lambda v: float(v)) if classes else (lambda v: origin + math.ldexp(v, unit))
nodes, importance = [], [0.0] * p
for t in order:
    node, q = tree.nodes[t], tree.nodes[t]["question"]
    entry = {"count": len(node["rows"]), "depth": node["depth"], "parent": place.get(node["parent"]), "question": None}
    if classes:
        entry.update({"class": node["value"], "counts": node["counts"].tolist(), "shares": tree.shares(t).tolist()})
    else:
        entry.update(mean=restore(node["value"]), sd=math.ldexp(math.sqrt(node["impurity"] / len(node["rows"])), unit))
    if q and tree.cut[t] > price:
        importance[q["predictor"]] += q["gain"]
        gone = missing(q["predictor"], node["rows"])
        entry["question"] = ask = {"predictor": q["predictor"], "left": place[q["left"]], "right": place[q["left"]] + 1,
                                   "missingLeft": bool(q["missingLeft"]), "missing": int(gone.sum()), "gain": q["gain"] / tree.nodes[0]["impurity"]}
        if "at" in q:
            x = columns[q["predictor"]][node["rows"]]
            ask.update(at=q["at"], below=float(x[x <= q["at"]].max()), above=float(x[x > q["at"]].min()))
        elif "in" in q:
            ask.update({"in": q["in"], "present": q["present"], "othersLeft": q["largerLeft"]})
        else:
            ask["recorded"] = True
    nodes.append(entry)
total = math.fsum(importance)
importance = [v / total if total else 0.0 for v in importance]

own_line = tree.ends(grown_on, [price])[0]
fitted = measures(grown_on, [tree], np.zeros(len(grown_on), dtype=int), own_line)
tested = measures(judged, trees, of, line) if errors else None
points = None
if not classes:
    shown = [(i, trees[f].nodes[node]["value"]) for i, f, node in zip(judged, of, line)] if errors else [(i, tree.nodes[t]["value"]) for i, t in zip(grown_on, own_line)]
    every = -(-len(shown) // 2000)
    points = {"every": every, "at": [[used[i], raw[i], restore(v)] for i, v in shown[::every]]}

# The rows with no response, and their predictors beyond what the tree's rows had.
predicted = []
for i, t in zip(range(n, len(taken)), tree.ends(np.arange(n, len(taken)), [price])[0]):
    beyond = []
    for j, x in enumerate(columns):
        seen = x[grown_on][~missing(j, grown_on)]
        if not missing(j, np.array([i]))[0] and (not len(seen) or (x[i] not in seen if predictors[j]["levels"] else not seen.min() <= x[i] <= seen.max())):
            beyond.append(j)
    predicted.append({"row": taken[i], "leaf": place[int(t)], "beyond": beyond})

root = tree.nodes[0]
sizes = []
for i, (at, count) in enumerate(steps):
    ended = set(tree.ends(grown_on, [at])[0].tolist())
    whole = tree.weight if classes else root["impurity"]
    sizes.append({"leaves": count, "alpha": at / whole, "own": math.fsum(tree.nodes[t]["risk"] for t in ended) / whole,
                  "error": errors[i] if errors else None, "se": ses[i] if errors else None})
result = {
    "n": n, "leftOut": left_out, "grownOn": len(grown_on), "judgedOn": len(judged), "folds": None if validation == "none" else int(folds),
    "classCounts": class_counts.tolist() if classes else None, "chances": chances.tolist() if classes else None,
    "weights": row_weight.tolist() if classes else None,
    "full": {"leaves": tree.steps[0][1], "grown": (len(tree.nodes) + 1) // 2, "depth": max(node["depth"] for node in tree.nodes), "sizes": len(tree.steps)},
    "sizes": sizes, "best": best, "limit": limit, "chosen": chosen, "nodes": nodes, "importance": importance,
    "fitted": fitted, "tested": tested, "gain": gain, "points": points, "predicted": predicted, "predictedOf": predicted_of,
}


def question(q):
    name = predictors[q["predictor"]]["name"]
    if "at" in q:
        return f"{name} <= {q['at']:.6g}"
    return f"{name} is recorded" if "recorded" in q else f"{name} in {', '.join(predictors[q['predictor']]['levels'][v] for v in q['in'])}"


def show(t, indent=""):
    """The tree as an outline: each question, then what follows a yes and a no."""
    node, q = nodes[t], nodes[t]["question"]
    says = classes[node["class"]] if classes else f"{node['mean']:.6g}"
    print(f"{indent}{says} ({node['count']} rows)" + (f"; {question(q)}?" if q else ""))
    if q:
        show(q["left"], indent + "  yes: ")
        show(q["right"], indent + "  no: ")


show(0)
if errors:
    print("leaves  error on the folds")
    for i, one in enumerate(sizes):
        print(f"{one['leaves']:>6}  {one['error']:.4f} +/- {one['se']:.4f}{'  chosen' if i == chosen else ''}")
    print(f"better than the simple guess on rows not seen, nor used to choose the size, by {gain['value']:.4f}" + (f" +/- {gain['error']:.4f}" if gain["error"] is not None else ""))
"#;

/// The run of a decision tree: its Python, its meta and the engine's input.
pub fn decision_tree_script(
    worksheet: &Worksheet,
    settings: &DecisionTreeSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let response = worksheet.columns.get(settings.response).ok_or("Choose a response.")?;
    let predictors: Vec<usize> = settings.continuous.iter().chain(&settings.categorical).copied().collect();
    if predictors.contains(&settings.response) {
        return Err("The response cannot be one of the predictors.".to_owned());
    }
    let named = settings.classes || response.kind != ColumnType::Numeric;
    let classes = named.then(|| group_index(worksheet, Some(settings.response), regional, natural)).flatten();
    if classes.as_ref().is_some_and(|classes| !(2..=MOST_CLASSES).contains(&classes.labels.len())) {
        return Err(format!("Choose a response with 2 to {MOST_CLASSES} classes."));
    }
    let given = settings.priors.as_ref().filter(|_| settings.prior == "given" && classes.is_some());
    if let (Some(classes), "given") = (&classes, settings.prior.as_str())
        && given.is_none_or(|given| given.len() != classes.labels.len())
    {
        return Err(format!("Give one chance for each class: there are {} classes.", classes.labels.len()));
    }
    let numbers = |column: usize| values_of(worksheet, column);
    let levels: Vec<_> = settings
        .categorical
        .iter()
        .map(|&column| group_index(worksheet, Some(column), regional, natural))
        .collect::<Option<_>>()
        .ok_or("Choose a column.")?;
    if let Some(wide) = levels.iter().find(|groups| groups.labels.len() > MOST_LEVELS) {
        return Err(format!("A categorical predictor may have at most {MOST_LEVELS} levels, and {} has {}.", wide.name, wide.labels.len()));
    }
    let groups = settings.groups.and_then(|column| group_index(worksheet, Some(column), regional, natural));
    let rows = predictors
        .iter()
        .chain([&settings.response])
        .chain(&settings.groups)
        .map(|&column| values_of(worksheet, column).len())
        .max()
        .unwrap_or(0);
    let codes = |of: &[Option<usize>]| -> Vec<Option<usize>> { (0..rows).map(|i| of.get(i).copied().flatten()).collect() };
    let floats = |column: usize| -> Vec<Option<f64>> { (0..rows).map(|i| numbers(column).get(i).and_then(finite)).collect() };

    // A list of Python's literals, sixteen to a line.
    let list = |items: Vec<String>, indent: &str| {
        let lines: Vec<String> = items.chunks(16).map(|chunk| chunk.join(", ")).collect();
        format!("[\n{indent}    {},\n{indent}]", lines.join(&format!(",\n{indent}    ")))
    };
    let of_numbers = |values: &[Option<f64>], indent: &str| {
        list(values.iter().map(|v| v.map_or_else(|| "None".to_owned(), js::number_to_string)).collect(), indent)
    };
    let of_codes = |values: &[Option<usize>], indent: &str| {
        list(values.iter().map(|v| v.map_or_else(|| "None".to_owned(), |k| k.to_string())).collect(), indent)
    };
    let mut code = HEADER.to_owned();
    match &classes {
        Some(classes) => code.push_str(&format!(
            "# The classes of {}, and each row's by its place among them (None for a row to predict).\nclasses = {}\nresponse = {}\n",
            classes.name.replace('\n', " "),
            json_texts(&classes.labels),
            of_codes(&codes(&classes.of), ""),
        )),
        None => code.push_str(&format!(
            "# {} (None for a row to predict), a number rather than classes.\nclasses = None\nresponse = {}\n",
            variable_name(worksheet, settings.response).replace('\n', " "),
            of_numbers(&floats(settings.response), ""),
        )),
    }
    code.push_str("# The predictors: numbers, or levels by their place (None marks a missing value).\npredictors = [\n");
    let mut inputs = Vec::new();
    for &column in &settings.continuous {
        let values = floats(column);
        code.push_str(&format!(
            "    {{\"name\": {}, \"levels\": None, \"values\": {}}},\n",
            json_text(&variable_name(worksheet, column)),
            of_numbers(&values, "    ")
        ));
        inputs.push(json!({ "values": values }));
    }
    for column in &levels {
        let values = codes(&column.of);
        code.push_str(&format!(
            "    {{\"name\": {}, \"levels\": {}, \"values\": {}}},\n",
            json_text(&column.name),
            json_texts(&column.labels),
            of_codes(&values, "    ")
        ));
        // A column with no value at all still has one level, never seen.
        inputs.push(json!({ "codes": values, "levels": column.labels.len().max(1) }));
    }
    let group_codes = groups.as_ref().map(|groups| codes(&groups.of));
    let whole = |v: f64| js::number_to_string(v);
    let optional = |v: Option<f64>| v.map_or_else(|| "None".to_owned(), whole);
    code.push_str(&format!(
        "]\n# The classes' chances (\"data\", \"equal\" or \"given\"); the most questions in a row, the fewest rows to ask\n\
         # another and the fewest in a leaf; what judges the tree (\"folds\", \"held\" for a share held out, or\n\
         # \"none\"), by whole groups of rows if there are any; and the size (\"one-se\", \"smallest\" or \"leaves\").\n\
         prior = {}\ngiven = {}\nmax_depth = {}\nmin_split = {}\nmin_leaf = {}\nvalidation = {}\nfolds = {}\nshare = {}\ngroups = {}\nseed = {}\nsize = {}\nleaves = {}\n\n",
        json_text(&settings.prior),
        given.map_or_else(|| "None".to_owned(), |given| format!("[{}]", given.iter().map(|v| whole(*v)).collect::<Vec<_>>().join(", "))),
        optional(settings.max_depth),
        whole(settings.min_split),
        whole(settings.min_leaf),
        json_text(&settings.validation),
        whole(settings.folds),
        whole(settings.share),
        group_codes.as_ref().map_or_else(|| "None".to_owned(), |codes| of_codes(codes, "")),
        whole(settings.seed),
        json_text(&settings.size),
        optional(settings.leaves),
    ));
    code.push_str(CODE);

    let names: Vec<String> = predictors.iter().map(|&column| variable_name(worksheet, column)).collect();
    let level_names: Vec<Option<&Vec<String>>> =
        settings.continuous.iter().map(|_| None).chain(levels.iter().map(|column| Some(&column.labels))).collect();
    let mut input = json!({
        "predictors": inputs,
        "prior": settings.prior,
        "given": given,
        "maxDepth": settings.max_depth.map(|v| v as u64),
        "minSplit": settings.min_split as u64,
        "minLeaf": settings.min_leaf as u64,
        "validation": settings.validation,
        "folds": settings.folds as u64,
        "share": settings.share,
        "groups": group_codes,
        "seed": settings.seed as u64,
        "size": settings.size,
        "leaves": settings.leaves.map(|v| v as u64),
    });
    match &classes {
        Some(classes) => {
            input["classes"] = json!(codes(&classes.of));
            input["classCount"] = json!(classes.labels.len());
        }
        None => input["numbers"] = json!(floats(settings.response)),
    }
    let meta = json!({
        "response": variable_name(worksheet, settings.response),
        "classes": classes.as_ref().map(|classes| &classes.labels),
        "names": names,
        "levels": level_names,
        "prior": settings.prior,
        "maxDepth": settings.max_depth,
        "minSplit": settings.min_split,
        "minLeaf": settings.min_leaf,
        "validation": settings.validation,
        "folds": settings.folds,
        "share": settings.share,
        "groups": groups.as_ref().map(|groups| &groups.name),
        "seed": settings.seed,
        "size": settings.size,
        "decimals": if named { 0 } else { data_decimals(numbers(settings.response)) },
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn count(n: usize) -> Value {
    num("count", &json!(n))
}

/// The nodes the outline draws, depth first: the questions that tell most opened first, until
/// `MOST_DRAWN` leaves are shown, and what a closed one holds folded under it.
fn drawn(study: &Study) -> Vec<(usize, Option<usize>, usize)> {
    let mut open = vec![false; study.nodes.len()];
    let mut edge = vec![0];
    while edge.len() < MOST_DRAWN {
        let best = edge.iter().enumerate().filter(|(_, k)| study.question(**k).is_some()).fold(None::<(usize, f64)>, |best, (at, &k)| {
            let gain = study.gain(k);
            if best.is_none_or(|(_, least)| gain > least) { Some((at, gain)) } else { best }
        });
        let Some((at, _)) = best else { break };
        let k = edge.swap_remove(at);
        open[k] = true;
        edge.extend(study.children(k));
    }
    // Each node drawn: its place in the tree, its parent among those drawn, and the leaves folded.
    let mut out = Vec::new();
    let mut waiting = vec![(0, None)];
    while let Some((k, parent)) = waiting.pop() {
        let place = out.len();
        out.push((k, parent, if open[k] { 0 } else { study.leaves_under(k) }));
        if open[k] {
            let [left, right] = study.children(k);
            waiting.extend([(right, Some(place)), (left, Some(place))]);
        }
    }
    out
}

/// The tree as an outline.
fn outline(study: &Study) -> Value {
    let drawn = drawn(study);
    let means: Vec<f64> = drawn.iter().map(|&(k, ..)| study.mean(k)).collect();
    let (low, high) = means.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), &v| (low.min(v), high.max(v)));
    let folded: usize = drawn.iter().map(|&(_, _, under)| under.saturating_sub(1)).sum();
    let nodes: Vec<Value> = drawn
        .iter()
        .map(|&(k, parent, under)| {
            let mut node = json!({
                "parent": parent,
                "test": study.short_test(k),
                "says": study.says(k),
                "leaf": study.question(k).is_none(),
            });
            if under > 1 {
                node["note"] = m("treNodeFolded", &[("leaves", count(under))]);
            }
            if study.classes.is_some() {
                node["shares"] = json!(study.shares_of_rows(k));
            } else {
                // The halves first, since the spread of two means may pass the largest number.
                let wide = high / 2.0 - low / 2.0;
                node["at"] = json!(if wide > 0.0 { ((study.mean(k) / 2.0 - low / 2.0) / wide).clamp(0.0, 1.0) } else { 0.5 });
            }
            node
        })
        .collect();
    let key = match (study.classes.is_some(), folded) {
        (true, 0) => p("treKeyClasses"),
        (false, 0) => p("treKeyNumbers"),
        (true, _) => m("treKeyClassesFolded", &[("leaves", count(MOST_DRAWN)), ("all", count(study.leaves_under(0)))]),
        (false, _) => m("treKeyNumbersFolded", &[("leaves", count(MOST_DRAWN)), ("all", count(study.leaves_under(0)))]),
    };
    json!({
        "title": m("treTitle", &[("response", study.response())]),
        "classes": study.classes.cloned().unwrap_or_default(),
        "nodes": nodes,
        "key": key,
    })
}

/// A decision tree's result, from the engine's output and the builder's meta.
pub fn read_decision_tree(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let study = Study::new(&meta, &value)?;
    let number = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    let digits = study.digits();
    let mut tables = Vec::new();

    // How well it predicts, on rows it had no part in and on its own.
    let tested = value["tested"].is_object();
    let seen: Vec<(&str, &Value, &Value)> = if tested {
        vec![("treOnOthers", &value["tested"], &value["judgedOn"]), ("treOnOwn", &value["fitted"], &value["grownOn"])]
    } else {
        vec![("treOnOwn", &value["fitted"], &value["grownOn"])]
    };
    if let Some(classes) = study.classes {
        let weighted = study.weighted();
        let judged = if tested { &value["tested"] } else { &value["fitted"] };
        let area = value["fitted"]["auc"].is_number();
        let mut heads =
            vec![(p("treJudgedOn"), "text"), (p("treRows"), "count"), (p("treWrong"), "count"), (p("trePercentWrong"), "fixed1")];
        if weighted {
            heads.push((p("treCost"), "fixed4"));
        }
        heads.push((p("treLogLoss"), "fixed4"));
        if area {
            heads.push((p("treArea"), "fixed4"));
        }
        let mut rows: Vec<Vec<Value>> = seen
            .iter()
            .map(|(what, of, n)| {
                let mut row = vec![p(what), (*n).clone(), of["wrong"].clone(), json!(100.0 * number(&of["wrong"]) / number(n))];
                if weighted {
                    row.push(of["error"].clone());
                }
                row.push(of["logLoss"].clone());
                if area {
                    row.push(of["auc"].clone());
                }
                row
            })
            .collect();
        // What always answering the commonest class gets wrong of the rows judged.
        let (common, right, of) = study.commonest(judged);
        let mut base =
            vec![m("treOnCommonest", &[("class", study.class(common))]), json!(of), json!(of - right), json!(100.0 * (1.0 - right / of))];
        if weighted {
            let cost =
                (0..classes.len()).filter(|&k| k != common).map(|k| number(&value["weights"][k]) * study.rows_of(judged, k)).sum::<f64>();
            base.push(json!(cost / of));
        }
        base.push(Value::Null);
        if area {
            base.push(Value::Null);
        }
        rows.insert(1, base);
        tables.push(table(p("treAccuracy"), &heads, rows));

        // Where it puts each class's rows.
        let counted = if tested { &value["tested"]["table"] } else { &value["fitted"]["table"] };
        let mut heads = vec![(p("treActual"), "text")];
        heads.extend(classes.iter().map(|class| (m("trePredicted", &[("class", class.clone())]), "count")));
        heads.push((p("trePercentRight"), "fixed1"));
        let rows = classes
            .iter()
            .enumerate()
            .map(|(k, class)| {
                let line: Vec<f64> = (0..classes.len()).map(|j| number(&counted[k][j])).collect();
                let of: f64 = line.iter().sum();
                let mut row = vec![class.clone()];
                row.extend((0..classes.len()).map(|j| counted[k][j].clone()));
                row.push(if of > 0.0 { json!(100.0 * line[k] / of) } else { Value::Null });
                row
            })
            .collect();
        tables.push(table(p(if tested { "treConfusionOthers" } else { "treConfusionOwn" }), &heads, rows));
    } else {
        let rows = seen
            .iter()
            .map(|(what, of, n)| {
                let share = of["r2"].as_f64().map(|v| json!(100.0 * v)).unwrap_or(Value::Null);
                vec![p(what), (*n).clone(), share, of["rmse"].clone(), of["mae"].clone()]
            })
            .collect();
        tables.push(table(
            p("treAccuracy"),
            &[(p("treJudgedOn"), "text"), (p("treRows"), "count"), (p("treR2"), "fixed1"), (p("treRmse"), "sig4"), (p("treMae"), "sig4")],
            rows,
        ));
    }

    // Each leaf as a rule, in the outline's order.
    let leaves = study.leaves();
    let mut heads = vec![
        (p("treLeaf"), "count"),
        (p("treRule"), "text"),
        (p("treRows"), "count"),
        (p("trePrediction"), if study.classes.is_some() { "text" } else { digits.as_str() }),
    ];
    heads.extend(if study.classes.is_some() { vec![(p("treShare"), "fixed1")] } else { vec![(p("treSd"), "sig4")] });
    let rows = leaves
        .iter()
        .enumerate()
        .map(|(at, &k)| {
            let node = &study.nodes[k];
            let mut row = vec![json!(at + 1), study.rule(k), node["count"].clone()];
            if study.classes.is_some() {
                let class = study.class_of(k);
                row.extend([study.class(class), json!(100.0 * study.shares_of_rows(k)[class])]);
            } else {
                row.extend([node["mean"].clone(), node["sd"].clone()]);
            }
            row
        })
        .collect();
    tables.push(table(p("treLeaves"), &heads, rows));

    // The importances.
    let ranked = study.ranked();
    if !ranked.is_empty() {
        let rows = ranked.iter().map(|&(j, share)| vec![study.names[j].clone(), json!(100.0 * share)]).collect();
        tables.push(table(p("treImportance"), &[(p("trePredictor"), "text"), (p("treImportanceShare"), "fixed1")], rows));
    }

    // Each size's error.
    let sizes = value["sizes"].as_array()?.clone();
    let chosen = value["chosen"].as_u64()? as usize;
    let best = value["best"].as_u64().map(|best| best as usize);
    let from = sizes.len().saturating_sub(MOST_SIZES).min(chosen).min(best.unwrap_or(chosen));
    let mut heads = vec![(p("treLeafCount"), "count"), (p("trePrice"), "sig4"), (p("treOwnError"), "fixed4")];
    if tested {
        heads.extend([(p("treCrossError"), "fixed4"), (p("treErrorSe"), "fixed4")]);
    }
    heads.push((p("treMark"), "text"));
    let rows = sizes
        .iter()
        .enumerate()
        .skip(from)
        .map(|(i, size)| {
            let mut row = vec![size["leaves"].clone(), size["alpha"].clone(), size["own"].clone()];
            if tested {
                row.extend([size["error"].clone(), size["se"].clone()]);
            }
            row.push(match (i == chosen, Some(i) == best) {
                (true, true) => p("treMarkBoth"),
                (true, false) => p("treMarkChosen"),
                (false, true) => p("treMarkLeast"),
                _ => json!(""),
            });
            row
        })
        .collect();
    let caption =
        if from > 0 { m("treSizesFrom", &[("shown", count(sizes.len() - from)), ("all", count(sizes.len()))]) } else { p("treSizes") };
    tables.push(table(caption, &heads, rows));

    // The rows with no response.
    let predicted = value["predicted"].as_array()?;
    if !predicted.is_empty() {
        let mut heads = vec![(p("treRow"), "count"), (p("trePrediction"), if study.classes.is_some() { "text" } else { digits.as_str() })];
        heads.push(if study.classes.is_some() { (p("treShare"), "fixed1") } else { (p("treSd"), "sig4") });
        heads.extend([(p("treLeaf"), "count"), (p("treNote"), "text")]);
        let rows = predicted
            .iter()
            .map(|row| {
                let k = row["leaf"].as_u64().unwrap_or(0) as usize;
                let node = &study.nodes[k.min(study.nodes.len() - 1)];
                let mut out = vec![json!(number(&row["row"]) + 1.0)];
                if study.classes.is_some() {
                    let class = study.class_of(k);
                    out.extend([study.class(class), json!(100.0 * study.shares_of_rows(k)[class])]);
                } else {
                    out.extend([node["mean"].clone(), node["sd"].clone()]);
                }
                out.push(json!(leaves.iter().position(|&leaf| leaf == k).map_or(0, |at| at + 1)));
                out.push(study.beyond(row).map_or_else(|| json!(""), |names| m("treBeyond", &[("names", names)])));
                out
            })
            .collect();
        let of = number(&value["predictedOf"]);
        let caption = if of > predicted.len() as f64 {
            m("trePredictionsFirst", &[("shown", count(predicted.len())), ("all", num("count", &json!(of)))])
        } else {
            p("trePredictions")
        };
        tables.push(table(caption, &heads, rows));
    }

    // The error against the size.
    let mut curves = Vec::new();
    if sizes.len() > 1 {
        let xs: Vec<f64> = sizes.iter().rev().map(|size| number(&size["leaves"])).collect();
        let line = |key: &str| -> Vec<Value> { sizes.iter().rev().map(|size| size[key].clone()).collect() };
        let mut series = Vec::new();
        if tested {
            series.push(json!({ "name": p("treLineCross"), "xs": xs, "ys": line("error"), "color": 0 }));
        }
        series.push(json!({ "name": p("treLineOwn"), "xs": xs, "ys": line("own"), "dashed": true, "color": 1 }));
        let mut curve = json!({
            "title": p("treSizeTitle"),
            "xTitle": p("treSizeAxis"),
            "yTitle": p(if study.classes.is_none() { "treErrorAxisNumbers" } else if study.weighted() { "treErrorAxisCost" } else { "treErrorAxisClasses" }),
            "series": series,
            "marks": [[sizes[chosen]["leaves"], if tested { sizes[chosen]["error"].clone() } else { sizes[chosen]["own"].clone() }]],
            "fitY": true,
            "key": m("treSizeKey", &[("leaves", num("count", &sizes[chosen]["leaves"]))]),
        });
        if value["limit"].is_number() && meta["size"] == json!("one-se") {
            curve["reference"] = value["limit"].clone();
            curve["referenceName"] = p("treLimitName");
        }
        curves.push(curve);
    }
    // Two classes: the alarms caught against the false ones.
    let judged = if tested { &value["tested"] } else { &value["fitted"] };
    if let Some(roc) = judged["roc"].as_array() {
        let ends = |k: usize| -> Vec<Value> { roc.iter().map(|point| point[k].clone()).collect() };
        let event = study.class(1);
        curves.push(json!({
            "title": p("treRocTitle"),
            "xTitle": m("treRocX", &[("event", event.clone())]),
            "yTitle": m("treRocY", &[("event", event.clone())]),
            "series": [
                { "name": p("treRocTree"), "xs": ends(0), "ys": ends(1), "color": 0 },
                { "name": p("treRocLuck"), "xs": [0.0, 1.0], "ys": [0.0, 1.0], "dashed": true, "color": 1 },
            ],
            "marks": [],
            "fitY": true,
            "key": m("treRocKey", &[("area", num("fixed4", &judged["auc"])), ("event", event)]),
        }));
    }
    // A number: the prediction against the value.
    let mut maps = Vec::new();
    if let Some(points) = value["points"]["at"].as_array().filter(|points| !points.is_empty()) {
        maps.push(json!({
            "title": p(if tested { "treFitTitle" } else { "treFitOwnTitle" }),
            "xTitle": m("treFitX", &[("response", study.response())]),
            "yTitle": m("treFitY", &[("response", study.response())]),
            "square": false,
            "diagonal": true,
            "sets": [{
                "name": p("treFitRows"),
                "points": points.iter().map(|point| json!([point[1], point[2]])).collect::<Vec<_>>(),
                "rows": points.iter().map(|point| number(&point[0]) + 1.0).collect::<Vec<_>>(),
            }],
            "key": p("treFitKey"),
        }));
    }
    let mut bars = Vec::new();
    if ranked.len() > 1 {
        let shown = &ranked[..ranked.len().min(MOST_BARS)];
        bars.push(json!({
            "title": p("treImportance"),
            "yTitle": p("treImportanceShare"),
            "categories": shown.iter().map(|&(j, _)| m("testText", &[("text", study.names[j].clone())])).collect::<Vec<_>>(),
            "series": [{ "name": p("treImportanceName"), "values": shown.iter().map(|&(_, share)| 100.0 * share).collect::<Vec<_>>() }],
        }));
    }

    let (plain, details) = decision_tree_story(&study);
    let mut words = vec![("treLeafWord", "glossaryTreLeaf"), ("trePriceWord", "glossaryTrePrice")];
    if tested {
        words.push(("treCrossWord", "glossaryTreCross"));
        words.extend((!study.folded()).then_some(("treHeldWord", "glossaryTreHeld")));
    }
    if study.classes.is_some() {
        words.push(("treLogLoss", "glossaryTreLogLoss"));
        if judged["auc"].is_number() {
            words.push(("treArea", "glossaryTreArea"));
        }
    } else {
        words.extend([("treR2Word", "glossaryTreR2"), ("treRmse", "glossaryTreRmse"), ("treMae", "glossaryTreMae")]);
    }
    if !ranked.is_empty() {
        words.push(("treImportance", "glossaryTreImportance"));
    }
    let result = json!({
        "kind": "test",
        "command": "stat.predictive.decision-tree",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "outlines": [outline(&study)],
        "pointMaps": maps,
        "curves": curves,
        "bars": bars,
        "readings": decision_tree_readings(&study),
        "glossary": glossary(&words),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
