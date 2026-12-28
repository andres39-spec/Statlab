//! Stat › Predictive analytics › Random forest (P12). The builder writes Show-code Python that grows
//! the forest on NumPy alone, draw for draw as the Rust engine does (statlab-engine's
//! `random_forest.rs` on `statlab_core::trees`), the engine's input, and the reader that turns its
//! output into a "test" result with its charts.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{ColumnType, Worksheet};

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::data_decimals;
use super::descriptive::variable_name;
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, values_of};
use crate::views::plain::random_forest::{Forest, forest_details, forest_plain, forest_readings};

/// The most classes of the response.
pub const MOST_CLASSES: usize = 20;
/// The most levels of a categorical predictor.
pub const MOST_LEVELS: usize = 50;
/// The most predictors.
pub const MOST_PREDICTORS: usize = 200;
/// The most classes whose every share has a column, or a line, of its own.
const MOST_WIDE: usize = 6;
/// The most bars of the importance chart.
const MOST_BARS: usize = 20;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct RandomForestSettings {
    pub response: usize,
    /// Whether a response in numbers names classes; one in text always does.
    pub classes: bool,
    /// With two classes, the one whose chance the ROC curve scores; the last by default.
    pub event: Option<String>,
    pub continuous: Vec<usize>,
    pub categorical: Vec<usize>,
    pub groups: Option<usize>,
    pub trees: usize,
    pub tries: Option<usize>,
    pub min_leaf: Option<usize>,
    /// "data" or "equal".
    pub prior: String,
    /// "oob", "folds" or "held".
    pub validation: String,
    pub folds: usize,
    pub share: f64,
    pub seed: f64,
}

const HEADER: &str = r#"# Random forest, as computed by StatLab (https://statlab.cc).
# Needs NumPy, whose generator draws the samples, and SciPy. A forest of hundreds of trees takes Python a few
# minutes; StatLab grows the same one in moments.
import math

import numpy as np
from scipy.special import stdtr

"#;

pub(super) const CODE: &str = r#"
K, wanted, total = len(classes) if classes else 1, bool(classes), len(response)
known = [any(c[i] is not None for c in numbers) or any(c[i] is not None for c in categories) for i in range(total)]
used = [i for i in range(total) if response[i] is not None and known[i] and (groups is None or groups[i] is not None)]
new = [i for i in range(total) if response[i] is None and known[i]]
left, unpredicted, new = sum(v is not None for v in response) - len(used), len(new[1000:]), new[:1000]
n, p = len(used), len(numbers) + len(categories)
if n < 10:
    raise ValueError("A random forest needs at least 10 rows with a response and a predictor.")
tries = tries or (max(math.isqrt(p), 1) if wanted else max(p // 3, 1))
min_leaf = min_leaf or (1 if wanted else 5)

# The rows to learn from, then those to predict; a missing value is NaN.
order = used + new
X = [np.array([math.nan if c[i] is None else c[i] for i in order], float) for c in numbers + categories]
category = [False] * len(numbers) + [True] * len(categories)
if any(np.isnan(x[:n]).all() for x in X):
    raise ValueError("A predictor has no values in the rows with a response.")
values = np.array([response[i] for i in used], float)
if (values == values[0]).all():
    raise ValueError("Every value of the response is the same, so there is nothing to predict.")
shift, power = 0.0, 0
if wanted:
    y = values.astype(int)
else:
    # Numbers in units of a power of two and, where each difference is exact, less the first one.
    power = math.frexp(np.abs(values).max())[1] - 1
    y = np.ldexp(values, -power)
    if (y * y[0] > 0).all() and (abs(y) <= 2 * abs(y[0])).all() and (abs(y[0]) <= 2 * abs(y)).all():
        shift = y[0]
    y = y - shift
if groups is not None:
    group = np.unique([groups[i] for i in used], return_inverse=True)[1]
units = n if groups is None else group.max() + 1
if units < 3:
    raise ValueError("Choose a column of groups with at least 3 groups.")


def class_weights(rows):
    """What a row of each class weighs: 1, or N / (K Nk) for classes that count the same."""
    count = np.bincount(y[rows], minlength=K)
    return np.where(count > 0, len(rows) / K / np.maximum(count, 1), 1.0) if prior == "equal" else np.ones(K)


weights = class_weights(np.arange(n)) if wanted else None
TIE = 1e-10  # gains this near the largest, as a share of the node's impurity, tie with it


def node_of(rows, counts, weight):
    """A node: its rows, how many each counts for, their sums and what it answers."""
    c = counts[rows]
    if wanted:
        by = np.bincount(y[rows], c, K) * weight
        whole = by.sum()
        parts = np.zeros((len(rows), K))
        parts[np.arange(len(rows)), y[rows]] = c * weight[y[rows]]
        return {"rows": rows, "c": c, "parts": parts, "own": parts.sum(1), "sum": by, "weight": whole, "answer": by / whole,
                "impurity": (by * (whole - by)).sum() / whole, "pure": (by > 0).sum() <= 1}
    v, whole = y[rows], float(c.sum())
    pure = v.max() == v.min()
    mean = v[0] if pure else (c * v).sum() / whole
    d = v - mean
    off = (c * d).sum()
    impurity = max((c * d * d).sum() - off * off / whole, 0.0)
    return {"rows": rows, "c": c, "parts": (c * d)[:, None], "own": c.astype(float), "sum": np.array([off]), "weight": whole,
            "answer": np.array([mean + off / whole]), "impurity": impurity, "pure": pure or impurity == 0}


def gains(node, side, weighs, count):
    """The fall in impurity for each way of parting a node, from its left side's sums, weight and count; -1 where a side is too small."""
    rest = node["weight"] - weighs
    fine = (weighs > 0) & (rest > 0)
    apart = ((side * node["weight"] - node["sum"] * weighs[:, None]) ** 2).sum(1)
    gain = np.where(fine, apart / np.where(fine, node["weight"] * weighs * rest, 1.0), 0.0)
    return np.where((count >= min_leaf) & (node["c"].sum() - count >= min_leaf), gain, -1.0)


def thresholds(node, j):
    """Every question about a number: at most the midpoint of two neighbours, missing values right, then left; then recorded or not."""
    v = X[j][node["rows"]]
    gone = np.isnan(v)
    at = np.flatnonzero(~gone)
    at = at[np.argsort(v[at], kind="stable")]
    w = v[at]
    cut = np.flatnonzero(w[1:] > w[:-1])
    side, weighs, count = (np.cumsum(node[k][at], axis=0) for k in ("parts", "own", "c"))
    middle = w[cut] / 2 + w[cut + 1] / 2 if len(cut) and abs(w).max() > 1e300 else (w[cut] + w[cut + 1]) / 2
    middle = np.where((middle >= w[cut]) & (middle < w[cut + 1]), middle, w[cut])
    if not gone.any():
        return gains(node, side[cut], weighs[cut], count[cut]), lambda k: {"at": middle[k], "missing_left": None}
    lost = [node[k][gone].sum(0) for k in ("parts", "own", "c")]
    both = [np.concatenate([np.stack([s[cut], s[cut] + m], 1).reshape(-1, *s.shape[1:]), s[-1:]]) for s, m in zip((side, weighs, count), lost)]
    return gains(node, *both), lambda k: {"at": middle[k // 2] if k < 2 * len(cut) else math.inf, "missing_left": k < 2 * len(cut) and k % 2 == 1}


def subsets(node, j):
    """Every question about a category: which levels go left."""
    v = X[j][node["rows"]]
    levels, of = np.unique(np.where(np.isnan(v), math.inf, v), return_inverse=True)  # missing is a level, the last
    q = len(levels)
    side, weighs, count = np.zeros((q, node["parts"].shape[1])), np.zeros(q), np.zeros(q, int)
    for sums, key in ((side, "parts"), (weighs, "own"), (count, "c")):
        np.add.at(sums, of, node[key])
    if K > 2 and q <= 10:
        # Every subset with the first level on the left.
        masks = np.arange(2 ** (q - 1) - 1)
        inside = np.concatenate([np.ones((len(masks), 1), int), masks[:, None] >> np.arange(q - 1) & 1], 1)
    else:
        # Cuts along the levels in the order of their means, or of a class's share.
        inside = []
        for k in range(K if K > 2 else 1):
            place = side[:, 0] / weighs if not wanted else np.bincount(of, node["c"] * (y[node["rows"]] == 1), q) / count if K == 2 else side[:, k] / weighs
            same = TIE if wanted else TIE * math.sqrt(node["impurity"] / node["weight"])
            by = np.argsort(place, kind="stable")
            run = np.concatenate([[0], np.cumsum(np.diff(place[by]) > same)])
            by = by[np.lexsort((by, run))]
            for cut in range(1, q):
                chosen = np.zeros(q, int)
                chosen[by[:cut]] = 1
                inside.append(1 - chosen if K > 2 and not chosen[0] else chosen)
        inside = np.array(inside)
    present = levels[np.isfinite(levels)]
    missing = len(present) < q

    def question(k):
        return {"in": present[inside[k][:len(present)] == 1], "present": present, "missing_left": bool(inside[k][-1]) if missing else None}
    sums = inside[:, :, None] * side
    return gains(node, sums.sum(1), (inside * weighs).sum(1), (inside * count).sum(1)), question


def goes_left(question, v):
    """Which values go left; a level the node never saw goes to the larger side."""
    if "at" in question:
        left = v <= question["at"]
    else:
        left = np.isin(v, question["in"]) | (~np.isin(v, question["present"]) & question["larger_left"])
    return np.where(np.isnan(v), question["missing_left"], left)


def grow(rows, counts, rng):
    """A tree on the sample: its nodes in the order they are made, level by level."""
    order = rng.permutation(p)  # it meets the predictors in this order, and the first it meets wins a tie
    weight = class_weights(rows) if wanted else None
    nodes = [node_of(np.flatnonzero(counts), counts, weight)]
    k = 0
    while k < len(nodes):
        node = nodes[k]
        k += 1
        size = node["c"].sum()
        if node["pure"] or size < max(2, 2 * min_leaf):
            continue
        varies = [len(np.unique(x[node["rows"]])) > 1 for x in X]  # NaN is one value to np.unique
        drawn = range(p) if tries >= p else rng.permutation(p)
        found = [(j, *(subsets if category[j] else thresholds)(node, j)) for j in order[sorted([k for k in drawn if varies[order[k]]][:tries])]]
        gain = np.concatenate([g for _, g, _ in found]) if found else np.array([-1.0])
        best = int(np.argmax(gain >= gain.max() - TIE * node["impurity"]))
        if gain.max() <= TIE * node["impurity"] or gain[best] <= TIE * node["impurity"]:
            continue
        node["gain"] = gain[best]
        for j, g, question in found:
            if best < len(g):
                break
            best -= len(g)
        question = question(best)
        left = goes_left({**question, "larger_left": False}, X[j][node["rows"]]).astype(bool)
        question["larger_left"] = bool(node["c"][left].sum() >= node["c"][~left].sum())
        if question["missing_left"] is None:
            question["missing_left"] = question["larger_left"]
        node.update(predictor=int(j), question=question, children=(len(nodes), len(nodes) + 1))
        nodes += [node_of(node["rows"][side], counts, weight) for side in (left, ~left)]
    return nodes


def answers(tree, columns, rows):
    """What the tree answers for rows given by their values of each predictor."""
    out, at = np.empty((rows, K)), {0: np.arange(rows)}
    for k, node in enumerate(tree):
        here = at.pop(k)
        if "question" not in node:
            out[here] = node["answer"]
            continue
        left = goes_left(node["question"], columns[node["predictor"]][here]).astype(bool)
        at[node["children"][0]], at[node["children"][1]] = here[left], here[~left]
    return out


def sample(rows, rng):
    """A bootstrap sample as each row's count: as many rows, or whole groups, as there are, with replacement."""
    if groups is None:
        return np.bincount(np.array(rows)[rng.integers(0, len(rows), len(rows))], minlength=n)
    names = np.unique(group[rows])
    times = np.bincount(names[rng.integers(0, len(names), len(names))], minlength=units)
    counts = np.zeros(n, int)
    counts[rows] = times[group[rows]]
    return counts


def largest(shares):
    """The class with the largest share, the first of those as large."""
    return np.argmax(shares >= shares.max(1, keepdims=True) - 1e-9, axis=1)


def loss(rows, given):
    """Each row's squared miss, or its weight when its class is not the one predicted."""
    return (largest(given) != y[rows]) * weights[y[rows]] if wanted else (y[rows] - given[:, 0]) ** 2


def mean(values):
    return math.fsum(values) / len(values)


def size(v):
    return math.ldexp(v, power)


def back(v):
    return math.ldexp(v + shift, power)


def with_error(values, rows):
    """The mean and its standard error, whole groups varying together."""
    m = mean(values)
    apart = np.asarray(values) - m
    if groups is not None:
        codes = np.unique(group[rows], return_inverse=True)[1]
        apart = np.bincount(codes, apart)
    k = len(apart)
    return m, math.sqrt(k / (k - 1) * math.fsum(apart * apart)) / len(values) if k > 1 else None


def roc(rows, given):
    """The ROC curve of the event's share (shares of events and others at or above each score) and its area."""
    score, truth = np.round(given[:, event] * 1e12), y[rows] == event
    if truth.all() or not truth.any():
        return None
    cuts = np.unique(score)[::-1]
    hits, others = np.sort(score[truth]), np.sort(score[~truth])
    found = np.array([0] + [len(hits) - np.searchsorted(hits, c) for c in cuts])
    alarms = np.array([0] + [len(others) - np.searchsorted(others, c) for c in cuts])
    area = int((np.diff(alarms) * (found[1:] + found[:-1])).sum()) / 2 / (len(hits) * len(others))
    return alarms / len(others), found / len(hits), area


def fit(rows, given, score=True):
    """How answers for some rows did."""
    lost = loss(rows, given)
    if not wanted:
        center = y[rows] - mean(y[rows])
        center = center - mean(center)
        sse, sst = math.fsum(lost), math.fsum(center * center)
        return {"n": len(rows), "r2": 1 - sse / sst if sst > 0 else None, "rmse": size(math.sqrt(sse / len(rows))),
                "mae": size(mean(abs(y[rows] - given[:, 0])))}
    own = np.maximum(given[np.arange(len(rows)), y[rows]], 0.5 / len(rows))
    curve = roc(rows, given) if score and event is not None else None
    return {"n": len(rows), "wrong": int((lost > 0).sum()), "error": mean(lost), "logLoss": mean(-np.log(own)), "area": curve and curve[2]}


# The forest, from default_rng([seed, 1]): each tree's sample, its order of the predictors, what its nodes draw, then
# the trades of its left-out rows' values.
rng, everyone = np.random.default_rng([seed, 1]), np.arange(n)
out, every, seen = np.zeros((n, K)), np.zeros((n + len(new), K)), np.zeros(n, int)
traded, fall, alone, spread, forest, curve = np.zeros((p, n, K)), np.zeros(p), [], [], [], []
for t in range(1, trees + 1):
    counts = sample(everyone, rng)
    tree = grow(everyone, counts, rng)
    forest.append(tree)
    given = answers(tree, X, n + len(new))
    every += given
    spread.append(given[n:, 0])
    outside = np.flatnonzero(counts == 0)
    out[outside] += given[outside]
    seen[outside] += 1
    alone.extend(loss(outside, given[outside]))
    asked = sorted({node["predictor"] for node in tree if "question" in node})
    for node in tree:
        if "question" in node:
            fall[node["predictor"]] += node["gain"]
    for j in asked:
        columns = [x[outside] for x in X]
        columns[j] = columns[j][rng.permutation(len(outside))]
        traded[j][outside] += answers(tree, columns, len(outside)) - given[outside]
    if (trees <= 100 or t * 100 // trees > (t - 1) * 100 // trees) and seen.any():
        rows = np.flatnonzero(seen)
        error = mean(loss(rows, out[rows] / seen[rows, None]))
        curve.append((t, error if wanted else size(math.sqrt(error))))
every /= trees
rows_out = np.flatnonzero(seen)
if not len(rows_out):
    raise ValueError("Every tree's sample held every row, so none can judge the forest. Grow more trees.")
oob = out[rows_out] / seen[rows_out, None]

# The rows that judge it: those left out, or folds or a share dealt from default_rng(seed), each judged
# by a forest grown without them from default_rng([seed, 2 + k]).
rows, judged = rows_out, oob
if validation != "oob":
    dealer = np.random.default_rng(seed)
    if groups is None:
        dealt = dealer.permutation(n)
        if wanted:
            dealt = dealt[np.argsort(y[dealt], kind="stable")]
    fold = np.zeros(n, int)
    if validation == "folds":
        if not 2 <= folds <= units:
            raise ValueError("There are fewer rows, or groups of rows, than folds.")
        if groups is None:
            fold[dealt] = np.arange(n) % folds
        else:
            filled = np.zeros(folds, int)
            for g in dealer.permutation(units):
                least = np.argmin(filled)
                fold[group == g] = least
                filled[least] += (group == g).sum()
        parts = [np.flatnonzero(fold == k) for k in range(folds)]
    else:
        held = min(max(math.floor(share * n + 0.5), 1), n - 1)
        if groups is None:
            place = np.arange(n)
            fold[dealt] = (place + 1) * held // n > place * held // n
        else:
            for g in dealer.permutation(units)[:-1]:
                if fold.sum() < held:
                    fold[group == g] = 1
        parts = [np.flatnonzero(fold)]
    whole = np.zeros((n, K))
    for k, part in enumerate(parts):
        rng, learned = np.random.default_rng([seed, 2 + k]), np.setdiff1d(everyone, part)
        for _ in range(trees):
            whole[part] += answers(grow(learned, sample(learned, rng), rng), [x[part] for x in X], len(part))
    rows = np.sort(np.concatenate(parts))
    judged = whole[rows] / trees

# Against the simplest guess: the mean, or the commonest class.
if wanted:
    guess = np.eye(K)[largest((np.bincount(y[rows], minlength=K) * weights / len(rows))[None])]
    scale = 1.0
else:
    guess = np.array([[mean(y[rows])]])
    scale = mean((y[rows] - guess[0, 0]) ** 2)
same = np.repeat(guess, len(rows), 0)
gain = with_error(loss(rows, same) - loss(rows, judged), rows)

# What each predictor is worth: what R² or the average margin loses when its values are traded.
whole = 1.0 if wanted else mean((y[rows_out] - mean(y[rows_out])) ** 2)
importance = []


def margin(given):
    own = np.eye(K, dtype=bool)[y[rows_out]]
    return given[own] - np.where(own, -math.inf, given).max(1)


for j in range(p):
    other = oob + traded[j][rows_out] / seen[rows_out, None]
    if wanted:
        lost = weights[y[rows_out]] * (margin(oob) - margin(other))
    else:
        a, b = oob[:, 0], other[:, 0]
        lost = (a - b) * ((y[rows_out] - a) + (y[rows_out] - b))
    value, error = with_error(lost, rows_out)
    importance.append({"value": value / whole, "error": None if error is None else error / whole, "traded": fit(rows_out, other, False)})
most = max(0.0, *(i["value"] for i in importance))
for i, f in zip(importance, fall):
    i["relative"] = 100 * max(i["value"], 0.0) / most if most > 0 else None
    i["impurity"] = float(100 * f / fall.sum()) if fall.sum() > 0 else 0.0
    i["alone"], i["useful"] = i["value"] > 1e-9 and (i["error"] is None or i["value"] > 2 * i["error"]), False
# Which stand out with so many tried: each one's one-sided p-value, from Student's t on one less than the
# rows (or whole groups) it rests on, adjusted by Holm's method.
rests_on = len(rows_out) if groups is None else len(set(group[rows_out].tolist()))
tails = [1.0 if i["value"] <= 1e-9 else float(stdtr(rests_on - 1, -i["value"] / i["error"])) if i["error"] and rests_on > 1 else 0.0 for i in importance]
for at, j in enumerate(sorted(range(p), key=lambda j: (tails[j], j))):
    if tails[j] * (p - at) >= 0.025:
        break
    importance[j]["useful"] = True

# How the forest's answer moves with each predictor that matters: its mean over the rows if all of them
# had one value of it.
averaged = everyone if n <= 1000 else np.arange(1000) * n // 1000
dependence = []
for j in sorted((j for j in range(p) if importance[j]["useful"]), key=lambda j: (-importance[j]["value"], j))[:6]:
    have = np.sort(X[j][:n][~np.isnan(X[j][:n])])
    at = np.unique(have)
    if not category[j] and len(at) > 41:
        at = np.unique(have[np.arange(41) * (len(have) - 1) // 40])
    columns = [np.tile(x[averaged], len(at)) for x in X]
    columns[j] = np.repeat(at, len(averaged))
    line = np.zeros((len(at), K))
    for tree in forest:
        line += answers(tree, columns, len(columns[j])).reshape(len(at), len(averaged), K).mean(1)
    line /= trees
    dependence.append({"predictor": j, "at": [int(v) if category[j] else float(v) for v in at],
                       "lines": [[float(v) if wanted else back(v) for v in column] for column in line.T]})


def spread_out(count, most):
    return range(count) if count <= most else [i * count // most for i in range(most)]


# The largest misses.
if wanted:
    said = largest(judged)
    own = judged[np.arange(len(rows)), y[rows]]
    miss = np.where(said != y[rows], judged[np.arange(len(rows)), said] - own, -1.0)
    wrong = np.flatnonzero(said != y[rows])
else:
    miss = abs(y[rows] - judged[:, 0])
    wrong = np.arange(len(rows))
step = max(0.0, *miss) * 1e-9 or 1.0
worst = sorted(wrong, key=lambda i: (-round(miss[i] / step), i))
if wanted:
    misses = [{"row": used[rows[i]], "actual": int(y[rows[i]]), "predicted": int(said[i]), "own": float(own[i]), "said": float(judged[i, said[i]])} for i in worst[:10]]
else:
    misses = [{"row": used[rows[i]], "actual": back(y[rows[i]]), "predicted": back(judged[i, 0])} for i in worst[:10]]

# The rows with no response; the spread is of the trees' own answers, from their 5th to their 95th percentile.
predictions = []
for k, row in enumerate(new):
    past = [j for j in range(p) if not np.isnan(X[j][n + k]) and
            (not np.isin(X[j][n + k], X[j][:n]) if category[j] else not np.nanmin(X[j][:n]) <= X[j][n + k] <= np.nanmax(X[j][:n]))]
    if wanted:
        predictions.append({"row": row, "predicted": int(largest(every[[n + k]])[0]), "shares": every[n + k].tolist(), "beyond": past})
    else:
        low, high = np.quantile([s[k] for s in spread], [0.05, 0.95])
        predictions.append({"row": row, "predicted": back(every[n + k, 0]), "low": back(low), "high": back(high), "beyond": past})

curve_of = roc(rows, judged) if event is not None else None
if curve_of:
    last = len(curve_of[0]) - 1
    kept = list(range(last + 1)) if last < 200 else [i * last // 199 for i in range(200)]
leaves = [sum("question" not in node for node in tree) for tree in forest]


def depth(tree):
    deep = [0] * len(tree)
    for k, node in enumerate(tree):
        for child in node.get("children", ()):
            deep[child] = deep[k] + 1
    return max(deep)


shown = spread_out(len(rows), 2000)
result = {
    "n": n, "left": left, "predictors": p, "trees": trees, "tries": tries, "minLeaf": min_leaf, "groups": None if groups is None else int(units),
    "classRows": np.bincount(y, minlength=K).tolist() if wanted else [], "leaves": sum(leaves) / trees, "depth": max(map(depth, forest)),
    "outShare": len(alone) / (n * trees), "neverOut": n - len(rows_out),
    "own": fit(everyone, every[:n]), "outOfBag": fit(rows_out, oob), "judged": fit(rows, judged), "simple": fit(rows, same, False),
    "guess": int(guess.argmax()) if wanted else back(guess[0, 0]),
    "gain": {"value": gain[0] / scale, "error": None if gain[1] is None else gain[1] / scale},
    "alone": mean(alone) if wanted else size(math.sqrt(mean(alone))),
    "curve": {"trees": [t for t, _ in curve], "errors": [e for _, e in curve]},
    "importance": importance, "dependence": dependence, "averaged": len(averaged),
    "fit": None if wanted else {"rows": [used[rows[i]] for i in shown], "actual": [back(y[rows[i]]) for i in shown], "predicted": [back(judged[i, 0]) for i in shown]},
    "confusion": np.bincount(y[rows] * K + largest(judged), minlength=K * K).tolist() if wanted else None,
    "roc": {"falseAlarms": curve_of[0][kept].tolist(), "found": curve_of[1][kept].tolist()} if curve_of else None,
    "misses": misses, "missed": len(worst), "predictions": predictions, "unpredicted": unpredicted,
}
for name in ("own", "outOfBag", "judged", "simple"):
    print(f"{name:>9}: " + ", ".join(f"{k} {v:.6g}" for k, v in result[name].items() if v is not None))
print("What each predictor is worth, with its standard error:")
for name, i in sorted(zip(names, importance), key=lambda pair: -pair[1]["value"]):
    print(f"{name:>24}  {i['value']:9.4f}  {i['error'] or 0:9.4f}")
for row in predictions:
    print(f"Row {row['row'] + 1}: {classes[row['predicted']] if wanted else row['predicted']}")
"#;

/// A list of Python's literals, sixteen to a line.
fn literals(items: Vec<String>, indent: &str) -> String {
    let lines: Vec<String> = items.chunks(16).map(|chunk| chunk.join(", ")).collect();
    format!("[\n{indent}    {},\n{indent}]", lines.join(&format!(",\n{indent}    ")))
}

fn numbers_text(values: &[Option<f64>], indent: &str) -> String {
    literals(values.iter().map(|v| v.map_or_else(|| "None".to_owned(), js::number_to_string)).collect(), indent)
}

fn codes_text(values: &[Option<usize>], indent: &str) -> String {
    literals(values.iter().map(|v| v.map_or_else(|| "None".to_owned(), |k| k.to_string())).collect(), indent)
}

pub fn random_forest_script(
    worksheet: &Worksheet,
    settings: &RandomForestSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let response = worksheet.columns.get(settings.response).ok_or("Choose a response.")?;
    let predictors: Vec<usize> = settings.continuous.iter().chain(&settings.categorical).copied().collect();
    if !(1..=MOST_PREDICTORS).contains(&predictors.len()) {
        return Err(format!("Choose 1 to {MOST_PREDICTORS} predictors."));
    }
    if predictors.contains(&settings.response) {
        return Err("The response cannot be one of the predictors.".to_owned());
    }
    let named = settings.classes || response.kind != ColumnType::Numeric;
    let classes = if named {
        let classes = group_index(worksheet, Some(settings.response), regional, natural).ok_or("Choose a response.")?;
        if !(2..=MOST_CLASSES).contains(&classes.labels.len()) {
            return Err(format!("Choose a response with 2 to {MOST_CLASSES} classes."));
        }
        Some(classes)
    } else {
        None
    };
    // With two classes, the ROC curve scores one of them: the one named, else the last.
    let event = classes
        .as_ref()
        .filter(|classes| classes.labels.len() == 2)
        .map(|classes| settings.event.as_ref().and_then(|event| classes.labels.iter().position(|label| label == event)).unwrap_or(1));
    let columns: Vec<_> = settings
        .categorical
        .iter()
        .map(|&column| group_index(worksheet, Some(column), regional, natural))
        .collect::<Option<_>>()
        .ok_or("Choose a column.")?;
    if let Some(wide) = columns.iter().find(|column| column.labels.len() > MOST_LEVELS) {
        return Err(format!("A categorical predictor may have at most {MOST_LEVELS} levels, and {} has {}.", wide.name, wide.labels.len()));
    }
    let groups =
        settings.groups.map(|column| group_index(worksheet, Some(column), regional, natural).ok_or("Choose a column.")).transpose()?;
    let rows = predictors
        .iter()
        .chain([&settings.response])
        .chain(&settings.groups)
        .map(|&column| values_of(worksheet, column).len())
        .max()
        .unwrap_or(0);
    let codes = |of: &[Option<usize>]| -> Vec<Option<usize>> { (0..rows).map(|i| of.get(i).copied().flatten()).collect() };
    let floats = |column: usize| -> Vec<Option<f64>> {
        let values = values_of(worksheet, column);
        (0..rows).map(|i| values.get(i).and_then(finite)).collect()
    };
    let one_line = |text: &str| text.replace('\n', " ");

    let mut code = HEADER.to_owned();
    let answers = match &classes {
        Some(classes) => {
            let of = codes(&classes.of);
            code.push_str(&format!(
                "# The classes of {}, and each row's by its place among them (None for a row to predict); the place of\n\
                 # the class whose chance the ROC curve scores.\nclasses = {}\nresponse = {}\nevent = {}\n",
                one_line(&classes.name),
                json_texts(&classes.labels),
                codes_text(&of, ""),
                event.map_or_else(|| "None".to_owned(), |k| k.to_string()),
            ));
            json!(of)
        }
        None => {
            let values = floats(settings.response);
            code.push_str(&format!(
                "# {}, None for a row to predict: a number rather than classes.\nclasses = None\nresponse = {}\nevent = None\n",
                one_line(&variable_name(worksheet, settings.response)),
                numbers_text(&values, ""),
            ));
            json!(values)
        }
    };
    let names: Vec<String> = predictors.iter().map(|&column| variable_name(worksheet, column)).collect();
    code.push_str(&format!(
        "# The predictors: the columns of numbers, then the categories by the place of their levels (None marks a missing value).\n\
         names = {}\nnumbers = [\n",
        json_texts(&names)
    ));
    let numbers: Vec<Vec<Option<f64>>> = settings.continuous.iter().map(|&column| floats(column)).collect();
    for values in &numbers {
        code.push_str(&format!("    {},\n", numbers_text(values, "    ")));
    }
    code.push_str("]\ncategories = [\n");
    let categories: Vec<Vec<Option<usize>>> = columns.iter().map(|column| codes(&column.of)).collect();
    for values in &categories {
        code.push_str(&format!("    {},\n", codes_text(values, "    ")));
    }
    let group_codes = groups.as_ref().map(|groups| codes(&groups.of));
    let whole = |v: Option<usize>| v.map_or_else(|| "None".to_owned(), |v| v.to_string());
    code.push_str(&format!(
        "]\n# Rows that stay together, by their group (None when there are none).\ngroups = {}\n\
         # How many trees, how many predictors to try at each split and the smallest leaf (None for the usual\n\
         # ones); whether every row counts the same (\"data\") or every class (\"equal\"); what judges the forest\n\
         # (\"oob\", the rows out of each tree's sample; \"folds\", or \"held\" for a share held out); and the seed.\n\
         trees, tries, min_leaf = {}, {}, {}\nprior = {}\nvalidation, folds, share = {}, {}, {}\nseed = {}\n",
        group_codes.as_ref().map_or_else(|| "None".to_owned(), |codes| codes_text(codes, "")),
        settings.trees,
        whole(settings.tries),
        whole(settings.min_leaf),
        json_text(&settings.prior),
        json_text(&settings.validation),
        settings.folds,
        js::number_to_string(settings.share),
        js::number_to_string(settings.seed),
    ));
    code.push_str(CODE);

    let input = json!({
        "classes": classes.as_ref().map(|classes| classes.labels.len()),
        "response": answers,
        "event": event,
        "numbers": numbers,
        // A column with no value at all still has one level, never seen.
        "categories": columns.iter().zip(&categories).map(|(column, codes)| json!({ "codes": codes, "levels": column.labels.len().max(1) })).collect::<Vec<_>>(),
        "groups": group_codes,
        "trees": settings.trees,
        "tries": settings.tries,
        "minLeaf": settings.min_leaf,
        "prior": settings.prior,
        "validation": settings.validation,
        "folds": settings.folds,
        "share": settings.share,
        "seed": settings.seed as u64,
    });
    let levels: Vec<Option<&Vec<String>>> =
        settings.continuous.iter().map(|_| None).chain(columns.iter().map(|column| Some(&column.labels))).collect();
    let decimals = if classes.is_some() { 2 } else { data_decimals(values_of(worksheet, settings.response)) };
    let meta = json!({
        "response": variable_name(worksheet, settings.response),
        "classes": classes.as_ref().map(|classes| &classes.labels),
        "event": event,
        "names": names,
        "levels": levels,
        "group": groups.as_ref().map(|groups| &groups.name),
        "prior": if classes.is_some() { settings.prior.as_str() } else { "data" },
        "validation": settings.validation,
        "folds": settings.folds,
        "seed": settings.seed,
        "decimals": decimals,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn text(name: &Value) -> Value {
    m("testText", &[("text", name.clone())])
}

/// A share as a percentage.
fn hundred(v: &Value) -> Value {
    v.as_f64().map_or(Value::Null, |v| json!(100.0 * v))
}

/// The random forest's result, from the engine's output and the builder's meta.
pub fn read_random_forest(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let forest = Forest::new(&meta, &value)?;
    let number = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    let at = |v: &Value| v.as_u64().unwrap_or(0) as usize;
    let classes = forest.classes;
    let response = forest.response();
    let mut tables = vec![accuracy_table(&forest)];

    // Where it puts each class's rows.
    if let Some(classes) = classes {
        let k = classes.len();
        let count = |i: usize, j: usize| number(&value["confusion"][i * k + j]);
        let mut heads = vec![(p("rfActual"), "text")];
        heads.extend(classes.iter().map(|class| (m("rfSaid", &[("class", class.clone())]), "count")));
        heads.push((p("rfPercentRight"), "fixed1"));
        let mut rows: Vec<Vec<Value>> = (0..k)
            .map(|i| {
                let all: f64 = (0..k).map(|j| count(i, j)).sum();
                let mut row = vec![classes[i].clone()];
                row.extend((0..k).map(|j| json!(count(i, j))));
                row.push(if all > 0.0 { json!(100.0 * count(i, i) / all) } else { Value::Null });
                row
            })
            .collect();
        let mut total = vec![p("rfTotal")];
        total.extend((0..k).map(|j| json!((0..k).map(|i| count(i, j)).sum::<f64>())));
        let right: f64 = (0..k).map(|i| count(i, i)).sum();
        total.push(json!(100.0 * right / number(&value["judged"]["n"])));
        rows.push(total);
        tables.push(table(p("rfConfusion"), &heads, rows));
    }

    // What each predictor is worth.
    let ranked = forest.ranked();
    let mut heads = vec![
        (p("rfPredictor"), "text"),
        (p(if classes.is_some() { "rfFallMargin" } else { "rfFallR2" }), "fixed2"),
        (p("rfError"), "fixed2"),
        (p("rfRelative"), "fixed1"),
    ];
    if classes.is_some() {
        heads.push((p("rfWrongTraded"), "fixed1"));
    }
    heads.extend([(p("rfTells"), "text"), (p("rfImpurity"), "fixed1")]);
    let rows = ranked
        .iter()
        .map(|&j| {
            let own = &value["importance"][j];
            let mut row = vec![forest.names[j].clone(), hundred(&own["value"]), hundred(&own["error"]), own["relative"].clone()];
            if classes.is_some() {
                row.push(json!(100.0 * number(&own["traded"]["wrong"]) / number(&own["traded"]["n"])));
            }
            row.extend([
                p(if forest.useful(j) {
                    "rfTellsYes"
                } else if forest.perhaps(j) {
                    "rfTellsMaybe"
                } else {
                    "rfTellsNo"
                }),
                own["impurity"].clone(),
            ]);
            row
        })
        .collect();
    tables.push(table(p("rfImportance"), &heads, rows));

    // The rows with no response.
    let new = forest.predictions();
    if !new.is_empty() {
        let mut heads = vec![(p("rfRow"), "count"), (p("rfPrediction"), if classes.is_some() { "text" } else { "sig6" })];
        let wide = classes.filter(|classes| classes.len() <= MOST_WIDE);
        match (classes, wide) {
            (None, _) => heads.extend([(p("rfTreesFrom"), "sig6"), (p("rfTreesTo"), "sig6")]),
            (_, Some(classes)) => heads.extend(
                classes
                    .iter()
                    .map(|class| (m(if forest.weighted() { "rfScoreOf" } else { "rfShareOf" }, &[("class", class.clone())]), "fixed1")),
            ),
            _ => heads.push((p(if forest.weighted() { "rfSaidScore" } else { "rfSaidShare" }), "fixed1")),
        }
        heads.push((p("rfNote"), "text"));
        let rows = new
            .iter()
            .map(|row| {
                let mut out = vec![json!(number(&row["row"]) + 1.0)];
                match (classes, wide) {
                    (None, _) => out.extend([row["predicted"].clone(), row["low"].clone(), row["high"].clone()]),
                    (_, wide) => {
                        let said = at(&row["predicted"]);
                        out.push(forest.class(said));
                        match wide {
                            Some(classes) => out.extend((0..classes.len()).map(|k| hundred(&row["shares"][k]))),
                            None => out.push(hundred(&row["shares"][said])),
                        }
                    }
                }
                out.push(forest.beyond(row).map_or_else(|| json!(""), |names| m("rfBeyond", &[("names", names)])));
                out
            })
            .collect();
        let more = number(&value["unpredicted"]);
        let caption = if more > 0.0 {
            let shown = new.len() as f64;
            m("rfPredictionsFirst", &[("shown", num("count", &json!(shown))), ("all", num("count", &json!(shown + more)))])
        } else {
            p("rfPredictions")
        };
        tables.push(table(caption, &heads, rows));
    }

    // The largest misses.
    let misses = value["misses"].as_array()?;
    if !misses.is_empty() {
        let mut heads = vec![(p("rfRow"), "count")];
        heads.extend(if classes.is_some() {
            let (own, said) = if forest.weighted() { ("rfOwnScore", "rfSaidScore") } else { ("rfOwnShare", "rfSaidShare") };
            vec![(p("rfActual"), "text"), (p("rfPrediction"), "text"), (p(own), "fixed1"), (p(said), "fixed1")]
        } else {
            vec![(m("rfFitX", &[("response", response.clone())]), "typed"), (p("rfPrediction"), "sig6"), (p("rfMiss"), "sig4")]
        });
        let rows = misses
            .iter()
            .map(|miss| {
                let row = json!(number(&miss["row"]) + 1.0);
                if classes.is_some() {
                    let class = |key: &str| forest.class(at(&miss[key]));
                    vec![row, class("actual"), class("predicted"), hundred(&miss["own"]), hundred(&miss["said"])]
                } else {
                    vec![
                        row,
                        miss["actual"].clone(),
                        miss["predicted"].clone(),
                        json!(number(&miss["actual"]) - number(&miss["predicted"])),
                    ]
                }
            })
            .collect();
        let all = number(&value["missed"]);
        let caption = if all > misses.len() as f64 {
            m("rfMissesFirst", &[("shown", num("count", &json!(misses.len()))), ("all", num("count", &json!(all)))])
        } else {
            p("rfMissesAll")
        };
        tables.push(table(caption, &heads, rows));
    }

    // The importances as bars.
    let shown = &ranked[..ranked.len().min(MOST_BARS)];
    let effects = json!([{
        "kind": "pareto",
        "title": p("rfImportanceTitle"),
        "xTitle": p(if classes.is_some() { "rfImportanceAxisMargin" } else { "rfImportanceAxisR2" }),
        "yTitle": p("rfPredictor"),
        "labels": shown.iter().map(|&j| forest.names[j].clone()).collect::<Vec<_>>(),
        "values": shown.iter().map(|&j| 100.0 * forest.importance(j).max(0.0)).collect::<Vec<_>>(),
        "significant": shown.iter().map(|&j| forest.useful(j)).collect::<Vec<_>>(),
        "key": if shown.len() < ranked.len() {
            m("rfImportanceKeyFirst", &[("shown", num("count", &json!(shown.len()))), ("all", num("count", &json!(ranked.len())))])
        } else {
            p("rfImportanceKey")
        },
    }]);

    // The error as trees are added, against a tree's alone.
    let mut curves = vec![{
        let mut curve = json!({
            "title": p("rfCurveTitle"),
            "xTitle": p("rfCurveX"),
            "yTitle": p(if classes.is_none() { "rfCurveYNumbers" } else if forest.weighted() { "rfCurveYCost" } else { "rfCurveYClasses" }),
            "series": [{ "name": p("rfCurveLine"), "xs": value["curve"]["trees"], "ys": value["curve"]["errors"], "color": 0 }],
            "marks": [],
            "fitY": true,
            "key": p("rfCurveKey"),
        });
        if value["alone"].is_number() {
            curve["reference"] = value["alone"].clone();
            curve["referenceName"] = p("rfCurveAlone");
        }
        curve
    }];
    // Two classes: the event caught against the false alarms.
    if let (Some(event), true) = (forest.event(), value["roc"].is_object()) {
        let event = ("event", forest.class(event));
        curves.push(json!({
            "title": m("rfRocTitle", std::slice::from_ref(&event)),
            "xTitle": m("rfRocX", std::slice::from_ref(&event)),
            "yTitle": m("rfRocY", std::slice::from_ref(&event)),
            "series": [
                { "name": p("rfRocForest"), "xs": value["roc"]["falseAlarms"], "ys": value["roc"]["found"], "color": 0 },
                { "name": p("rfRocLuck"), "xs": [0.0, 1.0], "ys": [0.0, 1.0], "dashed": true, "color": 1 },
            ],
            "marks": [],
            "fitY": true,
            "key": m(if forest.weighted() { "rfRocKeyScore" } else { "rfRocKey" }, &[("area", num("fixed4", &value["judged"]["area"])), event]),
        }));
    }

    // How the prediction moves with each predictor that matters: a line over a number, a point or a
    // group of bars for each level.
    let (mut plots, mut bars) = (Vec::new(), Vec::new());
    let share = if forest.weighted() { "rfShapeScore" } else { "rfShapeShare" };
    for own in value["dependence"].as_array()? {
        let j = at(&own["predictor"]);
        let name = ("name", forest.names.get(j)?.clone());
        let title = m("rfShapeTitle", std::slice::from_ref(&name));
        let places = own["at"].as_array()?;
        // The lines: the number's, the event's chance, or the classes' (the commonest when there are many).
        let lines: Vec<(Value, &Value)> = match (classes, forest.event()) {
            (None, _) => vec![(p("rfShapeLine"), &own["lines"][0])],
            (_, Some(event)) => vec![(m(share, &[("class", forest.class(event))]), &own["lines"][event])],
            (Some(classes), None) => {
                let mut order: Vec<usize> = (0..classes.len()).collect();
                order.sort_by(|&a, &b| number(&value["classRows"][b]).total_cmp(&number(&value["classRows"][a])).then(a.cmp(&b)));
                order.truncate(MOST_WIDE);
                order.sort_unstable();
                order.into_iter().map(|k| (text(&classes[k]), &own["lines"][k])).collect()
            }
        };
        let y_title = match (classes, forest.event()) {
            (None, _) => m("rfShapeY", &[("response", response.clone())]),
            (_, Some(event)) => m(share, &[("class", forest.class(event))]),
            _ => p(if forest.weighted() { "rfShapeScores" } else { "rfShapeShares" }),
        };
        let key = m("rfShapeKey", std::slice::from_ref(&name));
        match forest.levels[j].as_array() {
            None => curves.push(json!({
                "title": title,
                "xTitle": text(&name.1),
                "yTitle": y_title,
                "series": lines.iter().enumerate().map(|(k, (name, ys))| json!({ "name": name, "xs": places, "ys": ys, "color": k })).collect::<Vec<_>>(),
                "marks": [],
                "fitY": true,
                "key": key,
            })),
            Some(levels) => {
                let labels: Vec<Value> = places.iter().map(|code| levels.get(at(code)).cloned().unwrap_or(json!(""))).collect();
                if classes.is_none() {
                    plots.push(json!({
                        "title": title,
                        "yTitle": y_title,
                        "reference": value["guess"],
                        "panels": [{ "labels": labels, "title": text(&name.1), "xTitle": text(&name.1), "series": [{ "name": null, "values": own["lines"][0] }] }],
                    }));
                } else {
                    bars.push(json!({
                        "title": title,
                        "yTitle": y_title,
                        "categories": labels.iter().map(text).collect::<Vec<_>>(),
                        "series": lines.iter().map(|(name, values)| json!({ "name": name, "values": values })).collect::<Vec<_>>(),
                    }));
                }
            }
        }
    }

    // A number: the predictions against what happened.
    let mut maps = Vec::new();
    if let Some(actual) = value["fit"]["actual"].as_array().filter(|actual| !actual.is_empty()) {
        let of = || ("response", response.clone());
        maps.push(json!({
            "title": p("rfFitTitle"),
            "xTitle": m("rfFitX", &[of()]),
            "yTitle": m("rfFitY", &[of()]),
            "square": false,
            "diagonal": true,
            "sets": [{
                "name": p("rfFitRows"),
                "points": actual.iter().zip(value["fit"]["predicted"].as_array()?).map(|(x, y)| json!([x, y])).collect::<Vec<_>>(),
                "rows": value["fit"]["rows"].as_array()?.iter().map(|row| number(row) + 1.0).collect::<Vec<_>>(),
            }],
            "key": p("rfFitKey"),
        }));
    }

    let mut words = vec![("rfOutWord", "glossaryRfOut")];
    match forest.validation() {
        "folds" => words.push(("rfHeldWord", "glossaryRfHeld")),
        "held" => words.push(("rfHeldOutWord", "glossaryRfHeldOut")),
        _ => {}
    }
    if classes.is_some() {
        words.extend([
            ("rfMarginWord", "glossaryRfMargin"),
            ("rfLogLoss", if forest.weighted() { "glossaryRfLogLossScore" } else { "glossaryRfLogLoss" }),
        ]);
    } else {
        words.extend([("rfR2", "glossaryRfR2"), ("rfRmse", "glossaryRfRmse")]);
    }
    words.extend([("rfPermutationWord", "glossaryRfPermutation"), ("rfImpurityWord", "glossaryRfImpurity")]);
    if curves.len() + plots.len() + bars.len() > 1 {
        words.push(("rfDependenceWord", "glossaryRfDependence"));
    }
    let mut terms = glossary(&words);
    if let (Some(event), true) = (forest.event(), value["roc"].is_object()) {
        terms.push(json!([
            p("rfArea"),
            m(if forest.weighted() { "glossaryRfAreaScore" } else { "glossaryRfArea" }, &[("event", forest.class(event))])
        ]));
    }
    let result = json!({
        "kind": "test",
        "command": "stat.predictive.random-forest",
        "plain": forest_plain(&forest),
        "details": forest_details(&forest),
        "decimals": meta["decimals"],
        "tables": tables,
        "effects": effects,
        "pointMaps": maps,
        "plots": plots,
        "curves": curves,
        "bars": bars,
        "readings": forest_readings(&forest),
        "glossary": terms,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// How well the forest predicts, on rows it had not seen, on its own and beside the simplest guess.
fn accuracy_table(forest: &Forest) -> Value {
    let value = forest.value;
    let number = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    let mut lines = Vec::new();
    match forest.validation() {
        "folds" => lines.push((p("rfOnFolds"), &value["judged"])),
        "held" => lines.push((p("rfOnHeld"), &value["judged"])),
        _ => {}
    }
    lines.push((p("rfOnOut"), &value["outOfBag"]));
    lines.push((p("rfOnOwn"), &value["own"]));
    // The commonest class, whatever the classes' weights make of the simplest guess.
    let (common, rows) = if forest.classes.is_some() { forest.commonest() } else { (0, 0.0) };
    let simple = if forest.classes.is_some() {
        let n = number(&value["judged"]["n"]);
        // With each class counted the same, one answer costs the share of the classes it misses.
        let cost = if forest.weighted() { value["simple"]["error"].clone() } else { json!((n - rows) / n) };
        json!({ "n": n, "wrong": n - rows, "error": cost, "area": value["simple"]["area"] })
    } else {
        value["simple"].clone()
    };
    let guess = if forest.classes.is_some() { forest.class(common) } else { forest.guess() };
    lines.push((m("rfOnGuess", &[("guess", guess)]), &simple));
    if forest.classes.is_none() {
        let heads = [(p("rfJudgedOn"), "text"), (p("rfRows"), "count"), (p("rfR2"), "fixed1"), (p("rfRmse"), "sig5"), (p("rfMae"), "sig5")];
        let rows =
            lines.into_iter().map(|(name, of)| vec![name, of["n"].clone(), hundred(&of["r2"]), of["rmse"].clone(), of["mae"].clone()]);
        return table(p("rfAccuracy"), &heads, rows.collect());
    }
    let mut heads = vec![(p("rfJudgedOn"), "text"), (p("rfRows"), "count"), (p("rfWrong"), "count"), (p("rfPercentWrong"), "fixed1")];
    if forest.weighted() {
        heads.push((p("rfCost"), "fixed4"));
    }
    heads.push((p("rfLogLoss"), "fixed4"));
    let area = value["judged"]["area"].is_number();
    if area {
        heads.push((p("rfArea"), "fixed4"));
    }
    let last = lines.len() - 1;
    let rows = lines
        .into_iter()
        .enumerate()
        .map(|(i, (name, of))| {
            let mut row = vec![name, of["n"].clone(), of["wrong"].clone(), json!(100.0 * number(&of["wrong"]) / number(&of["n"]))];
            if forest.weighted() {
                row.push(of["error"].clone());
            }
            // A sure guess has no chances to score.
            row.push(if i == last { Value::Null } else { of["logLoss"].clone() });
            if area {
                row.push(of["area"].clone());
            }
            row
        })
        .collect();
    table(p("rfAccuracy"), &heads, rows)
}
