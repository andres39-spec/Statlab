//! Stat › Predictive Analytics › Gradient boosting (P12). The builder writes Show-code Python that
//! grows the same trees as the Rust engine (statlab-engine's `gradient_boosting.rs` on
//! statlab-core's `boosting.rs` and `trees`) from the same NumPy draws, with NumPy alone; also the
//! engine's input, and the reader that turns its output into a "test" result: the accuracy beside
//! the simple guess's, the loss by the number of trees, each predictor's importance and dependence,
//! the largest misses and the rows predicted.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{ColumnType, Worksheet};

use super::basic_tests::{default_event, glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, py_bool, values_of};
use crate::views::plain::gradient_boosting::{boosting_readings, boosting_story, value_of};

/// The most classes of a response.
pub const MOST_CLASSES: usize = 10;
/// The most predictors, and the most levels of a categorical one.
pub const MOST_PREDICTORS: usize = 50;
pub const MOST_LEVELS: usize = 50;
/// The rows with the largest misses listed.
const MISSES: usize = 10;
/// The most points of a drawn curve, of the fits against the response, and the most predictions listed.
const CURVE_POINTS: usize = 200;
const FIT_POINTS: usize = 2000;
const MOST_PREDICTED: usize = 1000;
/// The share of a pair's joint dependence past which its lines are drawn.
const JOINT: f64 = 0.01;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct BoostingSettings {
    pub response: usize,
    /// Whether a response in numbers names classes; one in text always does.
    pub classes: bool,
    /// The class whose chance is drawn when there are two; none for the default.
    pub event: Option<String>,
    pub continuous: Vec<usize>,
    pub categorical: Vec<usize>,
    /// Rows of one group are held out together.
    pub groups: Option<usize>,
    pub trees: usize,
    pub rate: f64,
    /// "depth" or "leaves".
    pub limit: String,
    pub size: usize,
    pub min_leaf: usize,
    /// The share of the rows each tree learns from.
    pub sample: f64,
    pub tries: Option<usize>,
    /// Whether the number of trees is chosen on rows held out, or is the one given.
    pub choose: bool,
    /// "auto", "folds", "held" or "none".
    pub validation: String,
    pub folds: usize,
    /// The share of the rows held out.
    pub share: f64,
    /// "data" or "equal".
    pub prior: String,
    pub seed: u64,
}

const HEADER: &str = r#"# Gradient boosting, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy: a sum of small trees, each fitted to what the ones before it
# still get wrong (Friedman, 2001 and 2002), with the number of trees chosen on rows held out.
import math

import numpy as np
from scipy import special

"#;

pub(super) const CODE: &str = r#"
rng = np.random.default_rng(seed)
given_rows = max(len(answers), *(len(p["values"]) for p in predictors))
answers = answers + [None] * (given_rows - len(answers))
P, K = len(predictors), len(classes)
some = [any(i < len(p["values"]) and p["values"][i] is not None for p in predictors) for i in range(given_rows)]
used = [i for i in range(given_rows) if answers[i] is not None and some[i] and (groups is None or groups[i] is not None)]
open_rows = [i for i in range(given_rows) if answers[i] is None and some[i]]
n, every = len(used), used + open_rows
if n < 10:
    raise ValueError(f"Gradient boosting needs at least 10 rows with a response and a predictor: there are {n}.")
# Each predictor by row: numbers with NaN where missing, or levels with their count for a missing one.
X = [np.array([p["values"][i] if i < len(p["values"]) and p["values"][i] is not None else p["levels"] or np.nan for i in every], float)
     for p in predictors]
LEVELS = [p["levels"] for p in predictors]
if all(np.all(x[:n] == x[0]) or np.all(np.isnan(x[:n])) for x in X):
    raise ValueError("No predictor changes from row to row, so none can tell anything.")

# The response: a number's departure from its first value, in units of a power of two near the largest.
centre, power, counts, weight = 0.0, 0, [], np.ones(len(every))
if K:
    y = np.array([answers[i] for i in used] + [0] * len(open_rows))
    counts = np.bincount(y[:n], minlength=K).tolist()
    if min(counts) < 2:
        raise ValueError(f"Each class needs at least 2 rows: {classes[int(np.argmin(np.minimum(counts, 2)))]} has {min(counts)}.")
    if prior == "equal":
        weight = np.array([n / (K * c) for c in counts])[y]
else:
    centre = float(answers[used[0]])
    y = np.array([answers[i] - centre for i in used] + [0.0] * len(open_rows))
    if not y[:n].any():
        raise ValueError("The response is the same in every row, so there is nothing to predict.")
    power = math.frexp(np.abs(y[:n]).max())[1] - 1
    y = np.ldexp(y, -power)
scores_a_row = K if K > 2 else 1


def chances(f):
    """The classes' chances, a column each, at the scores (a row for each row, a column a score)."""
    if K == 2:
        return np.column_stack([1 / (1 + np.exp(f[:, 0])), 1 / (1 + np.exp(-f[:, 0]))])
    part = np.exp(f - f.max(axis=1, keepdims=True))
    return part / part.sum(axis=1, keepdims=True)


def losses(f, rows):
    """Each row's loss: its squared error, or minus the logarithm of its own class's chance."""
    if not K:
        return (y[rows] - f[:, 0]) ** 2
    if K == 2:
        return np.logaddexp(0, np.where(y[rows] == 1, -f[:, 0], f[:, 0]))
    gap = f - f[np.arange(len(f)), y[rows]][:, None]
    most = gap.max(axis=1)
    return most + np.log(np.exp(gap - most[:, None]).sum(axis=1))


# ---- One tree, fitted by least squares to the pulls ----

def goes_left(node, x):
    """Which of the values x answer the node's question with yes."""
    if LEVELS[node["predictor"]]:
        return node["side"][x.astype(int)]
    known = x <= node["at"] if node["at"] is not None else ~np.isnan(x)
    return np.where(np.isnan(x), node["missing"], known)


def search(rows, g, w):
    """The question that lowers the squared error most: its fall, its predictor and its side."""
    m = len(rows)
    if m < 2 * smallest_leaf or np.ptp(g) <= 1e-12:
        return None
    varies = [j for j in range(P) if np.any(~((X[j][rows] == X[j][rows[0]]) | (np.isnan(X[j][rows]) & np.isnan(X[j][rows[0]]))))]
    if tries and tries < P:
        varies = sorted([j for j in rng.permutation(P) if j in varies][:tries])
    if not varies:
        return None
    total = w.sum()
    d = w * (g - (w * g).sum() / total)
    d -= w * (d.sum() / total)
    impurity = float((d * d / w).sum())
    v = np.array([X[j][rows] for j in varies])
    ranks = {}
    for at, j in enumerate(varies):
        if LEVELS[j]:
            # A category's levels in the order of their mean pulls, those alike in their own order.
            code = v[at].astype(int)
            there = np.flatnonzero(np.bincount(code))
            mean = np.array([d[code == k].sum() / w[code == k].sum() for k in there])
            by = np.argsort(mean, kind="stable")
            apart = np.concatenate([[0], np.cumsum(np.diff(mean[by]) > 1e-10 * math.sqrt(impurity / total))])
            ranks[at] = there[by[np.lexsort((there[by], apart))]]
            place = np.zeros(LEVELS[j] + 1)
            place[ranks[at]] = np.arange(len(there))
            v[at] = place[code]
    order = np.argsort(v, axis=1, kind="stable")  # missing values last
    v = np.take_along_axis(v, order, 1)
    d_left, w_left = d[order].cumsum(1)[:, :-1], w[order].cumsum(1)[:, :-1]
    missing = np.isnan(v)
    left = np.arange(1, m)
    gone = missing.sum(1)[:, None]
    d_gone, w_gone = (d[order] * missing).sum(1)[:, None], (w[order] * missing).sum(1)[:, None]
    cut = (v[:, 1:] > v[:, :-1])  # between two values
    last = missing[:, 1:] & ~missing[:, :-1]  # between the last value and the missing ones
    gain = np.full(v[:, 1:].shape + (2,), -1.0)
    for side, (allowed, dl, wl, inside) in enumerate([(cut | last, d_left, w_left, left + 0 * gone),
                                                    (cut & (gone > 0), d_left + d_gone, w_left + w_gone, left + gone)]):
        allowed = allowed & (inside >= smallest_leaf) & (m - inside >= smallest_leaf)
        gain[..., side][allowed] = dl[allowed] ** 2 * total / (wl[allowed] * (total - wl[allowed]))
    at, k, with_missing = np.unravel_index(np.argmax(gain >= gain.max() - 1e-10 * impurity), gain.shape)
    if not gain[at, k, with_missing] > 1e-10 * impurity:
        return None
    j = varies[at]
    node = {"predictor": j, "gain": float(gain[at, k, with_missing]), "impurity": impurity}
    if LEVELS[j]:
        chosen = np.zeros(LEVELS[j] + 1, bool)
        chosen[ranks[at][:int(v[at, k]) + 1]] = True
        larger = 2 * int(chosen[X[j][rows].astype(int)].sum()) >= m
        node["side"] = np.full(LEVELS[j] + 1, larger)
        node["side"][ranks[at]] = chosen[ranks[at]]
    elif last[at, k]:
        node.update(at=None, missing=False)
    else:
        low, high = v[at, k], v[at, k + 1]
        middle = low + (high - low) / 2 if np.isfinite(high - low) else low / 2 + high / 2
        node.update(at=float(middle if low <= middle < high else low), missing=bool(with_missing if gone[at, 0] else 2 * (k + 1) >= m))
    return node


def grow(rows, g, h, everyone):
    """A tree on the rows (the pulls g, the curvatures h), the step in each leaf, and every row's step."""
    nodes, places = [{}], [(rows, everyone, 0)]

    def look(k):
        inside, _, depth = places[k]
        return search(inside, g[inside], weight[inside]) if limit != "depth" or depth < size else None

    most = size if limit == "leaves" else math.inf
    found = look(0)
    waiting, leaves = [(0, found)] if found else [], 1
    root = found["impurity"] if found else 0
    while waiting and leaves < most:
        at = 0
        if limit == "leaves":
            largest = max(f["gain"] for _, f in waiting)
            at = next(i for i, (_, f) in enumerate(waiting) if f["gain"] >= largest - 1e-10 * root)
        k, node = waiting.pop(at)
        inside, all_there, depth = places[k]
        a, b = (goes_left(node, X[node["predictor"]][r]) for r in (inside, all_there))
        node["next"] = len(nodes)
        nodes[k] = node
        nodes += [{}, {}]
        places += [(inside[a], all_there[b], depth + 1), (inside[~a], all_there[~b], depth + 1)]
        leaves += 1
        if leaves < most:
            waiting += [(child, f) for child in (len(nodes) - 2, len(nodes) - 1) if (f := look(child))]
    out = np.zeros(len(every))
    for node, (inside, all_there, _) in zip(nodes, places):
        if "next" in node:
            continue
        gs, ws = g[inside], weight[inside]
        if K:
            # Newton's step for the log loss, kept within 4: a leaf of one class has no best step.
            top = float((ws * gs).sum())
            step = 0.0 if top == 0 else top / float((ws * h[inside]).sum()) * ((K - 1) / K if K > 2 else 1)
            node["step"] = rate * min(max(step, -4.0), 4.0)
        else:
            node["step"] = rate * float(gs.mean() + (gs - gs.mean()).mean())
        out[all_there] = node["step"]
    return nodes, out


# ---- A model: a start and rounds of trees ----

def fit(rows, rounds, watch=()):
    """A model learned from the rows; for each set of rows in watch, its loss summed after each round."""
    if K:
        share = np.array([max((y[rows] == k).sum(), 0.5) * (n / (K * counts[k]) if prior == "equal" else 1) for k in range(K)])
        start = np.log(share[1:] / share[0]) if K == 2 else np.log(share / share.sum())
    else:
        start = np.array([y[rows].mean()])
        start += (y[rows] - start).mean()
    f = np.tile(start, (len(every), 1))
    curves = [[float((weight[r] * losses(f[r], r)).sum())] for r in watch]
    taken = min(max(math.floor(sample * len(rows) + 0.5), 1), len(rows))
    trees = []
    for _ in range(rounds):
        some_rows = np.sort(rows[rng.permutation(len(rows))[:taken]]) if taken < len(rows) else rows
        if K:
            p = chances(f)
            rest = p[:, ::-1] if K == 2 else np.column_stack([np.delete(p, k, 1).sum(1) for k in range(K)])
        steps = []
        for k in range(scores_a_row):
            own = 1 if K == 2 else k
            g = np.where(y == own, rest[:, own], -p[:, own]) if K else y - f[:, 0]
            nodes, step = grow(some_rows, g, p[:, own] * rest[:, own] if K else None, np.arange(len(every)))
            trees.append(nodes)
            steps.append(step)
        f = f + np.column_stack(steps)
        for curve, r in zip(curves, watch):
            curve.append(float((weight[r] * losses(f[r], r)).sum()))
    return (start, trees), curves


def predict(model, rounds, value, size_, only=None):
    """The scores of size_ rows, value(j) giving predictor j's value in each; only the trees that ask
    about a predictor if one is given."""
    f = np.zeros((size_, scores_a_row)) + (model[0] if only is None else 0)
    asked = {}
    for at, nodes in enumerate(model[1][:rounds * scores_a_row]):
        if only is not None and not any(node.get("predictor") == only for node in nodes):
            continue
        places = {0: np.arange(size_)}
        for k, node in enumerate(nodes):
            rows = places.pop(k)
            if "next" not in node:
                f[rows, at % scores_a_row] += node["step"]
                continue
            j = node["predictor"]
            if j not in asked:
                asked[j] = value(j)
            a = goes_left(node, asked[j][rows])
            places[node["next"]], places[node["next"] + 1] = rows[a], rows[~a]
    return f


def of_rows(rows):
    return lambda j: X[j][rows]


def best_round(curve):
    """The first round within a billionth of the least loss."""
    curve = np.array(curve)
    return int(np.argmax(curve <= curve.min() + 1e-9 * curve[0]))


# ---- The rows that judge ----

def deal(count):
    """Each row's fold: groups kept whole, or classes dealt evenly."""
    fold = np.zeros(n, int)
    if group is not None:
        filled = np.zeros(count, int)
        for g in rng.permutation(group.max() + 1):
            fold[group == g] = np.argmin(filled)
            filled[np.argmin(filled)] += (group == g).sum()
        return fold
    order = rng.permutation(n)
    if K:
        order = order[np.argsort(y[order], kind="stable")]
    fold[order] = np.arange(n) % count
    return fold


def hold_out(rows, held_rows):
    """The rows held out: whole groups until there are enough, or as many of each class as its share."""
    m, out = len(rows), np.zeros(len(rows), bool)
    if group is not None:
        inside = np.unique(group[rows], return_inverse=True)[1]
        for g in rng.permutation(inside.max() + 1)[:-1]:
            if out.sum() >= held_rows:
                break
            out |= inside == g
        return out
    order = rng.permutation(m)
    if K:
        order = order[np.argsort(y[rows][order], kind="stable")]
    at = np.arange(m)
    out[order] = (at + 1) * held_rows // m > at * held_rows // m
    return out


group = None if groups is None else np.unique([groups[i] for i in used], return_inverse=True)[1]
rows, kind = np.arange(n), validation
if kind == "auto":
    kind = "folds" if n <= 2000 else "held"
if choose and kind == "none":
    raise ValueError("Choosing the number of trees needs rows that were not learned from: cross-validate or hold a share out.")
if kind == "folds" and (group.max() + 1 if group is not None else n) < folds:
    raise ValueError(f"{folds} folds need at least as many groups or rows.")
if kind == "held" and group is not None and group.max() + 1 < 2 + choose:
    raise ValueError(f"Holding a share of the rows out needs at least {2 + choose} groups.")
if kind == "folds":
    fold = deal(folds)
elif kind == "held":
    out = min(max(math.floor(held * n + 0.5), 1 + choose), n - 1)
    first = max(out // 2, 1) if choose else out
    judge = hold_out(rows, first)
    rest_rows = rows[~judge]
    chooses = hold_out(rest_rows, out - first) if choose else np.zeros(len(rest_rows), bool)
    learn, judge, choosers = rest_rows[~chooses], rows[judge], rest_rows[chooses]


def validated(most):
    """The models that judge, each with its rows and its number of rounds, up to the most; the mean loss after
    each round on the rows learned from and held out; the rounds chosen; and how many rows judge and choose."""
    judges, learned, held_curve, chosen, judging, choosing = [], None, None, most, None, None
    if kind == "folds":
        learned, held_curve, models = np.zeros(most + 1), np.zeros(most + 1), []
        for v in range(folds):
            model, (a, b) = fit(rows[fold != v], most, (rows[fold != v], rows[fold == v]))
            models.append(model)
            learned, held_curve = learned + a, held_curve + b
        each = [most] * folds
        if choose:
            # What each fold is judged with is chosen without it: by the other folds' losses under models
            # that saw neither them nor it.
            without = np.zeros((folds, most + 1))
            for v in range(1, folds):
                for u in range(v):
                    _, (a, b) = fit(rows[(fold != u) & (fold != v)], most, (rows[fold == u], rows[fold == v]))
                    without[v] += a
                    without[u] += b
            each = [best_round(curve) for curve in without]
            chosen = best_round(held_curve)
        learned, held_curve = learned / weight[:n].sum() / (folds - 1), held_curve / weight[:n].sum()
        judges = [(models[v], rows[fold == v], each[v]) for v in range(folds)]
        judging, choosing = n, n if choose else 0
    elif kind == "held":
        watched = choosers if choose else judge
        model, (a, b) = fit(learn, most, (learn, watched))
        learned, held_curve = np.array(a) / weight[learn].sum(), np.array(b) / weight[watched].sum()
        chosen = best_round(held_curve) if choose else most
        judges, judging, choosing = [(model, judge, chosen)], len(judge), len(choosers)
    return judges, learned, held_curve, chosen, judging, choosing


judges, learned, held_curve, chosen, judging, choosing = validated(trees)


def shown(f):
    """The predictions in the response's units, or the classes' chances."""
    return (centre + np.ldexp(f[:, 0], power)).tolist() if not K else chances(f).tolist()


def judged_loss(f, r, m):
    """The loss with a class's chance counted as 1/(2m) at least, so that one bad miss is not endless."""
    return np.minimum(losses(f, r), math.log(2 * m)) if K else losses(f, r)


def mean_fall(fall, r):
    """The weighted mean of the rows' falls in loss (one of rounding alone counts as 0), its ratio to its
    standard error and the one-sided p-value that there is none, by the t test over the rows, or over
    whole groups, whose rows' departures from the mean are added up before they are squared."""
    fall = np.where(abs(fall) <= 1e-12, 0, fall) * weight[r] * len(r) / math.fsum(weight[r])
    mean = math.fsum(fall) / len(r)
    off = fall - mean if group is None else np.array([math.fsum((fall - mean)[group[r] == g]) for g in np.unique(group[r])])
    m = len(off)
    error = math.sqrt(m / (m - 1) * math.fsum(off ** 2)) / len(r) if m > 1 else math.nan
    p = 1.0
    if mean > 0 and m > 1:
        p = float(special.betainc((m - 1) / 2, 0.5, (m - 1) / (m - 1 + (mean / error) ** 2))) / 2 if error > 1e-14 * mean else 0.5 ** min(m, 1000)
    return mean, mean / error if error > 0 else None, p


def roc_curve(f, r):
    """The shares of the first and of the second class given at least each chance, from the highest
    down; chances within rounding of one another count as one."""
    order = np.argsort(-f[:, 0], kind="stable")
    ones, zeros = np.cumsum(y[r][order] == 1), np.cumsum(y[r][order] == 0)
    if not ones[-1] or not zeros[-1]:
        return None
    last = np.append(np.diff(f[order, 0]) < -1e-12, True)
    return [[0.0, 0.0]] + [[a / zeros[-1], b / ones[-1]] for a, b in zip(zeros[last].tolist(), ones[last].tolist())]


def accuracy(f, r, names=None):
    """How well some scores do on the rows r, or the class named in all of them."""
    m = len(r)
    if not K:
        gap, about = y[r] - f[:, 0], y[r] - math.fsum(y[r]) / m
        sst = math.fsum((about - math.fsum(about) / m) ** 2)
        return {"r2": 1 - math.fsum(gap ** 2) / sst if sst else None, "rmse": math.ldexp(math.sqrt(math.fsum(gap ** 2) / m), power),
                "mae": math.ldexp(math.fsum(abs(gap)) / m, power)}
    into = (f[:, 0] > 1e-12).astype(int) if K == 2 else np.argmax(f >= f.max(1, keepdims=True) - 1e-12, axis=1)
    into = into if names is None else np.full(m, names)
    w, area = weight[r], None
    if K == 2 and (points := roc_curve(f, r)):
        area = math.fsum((x1 - x0) * (y0 + y1) / 2 for (x0, y0), (x1, y1) in zip(points, points[1:]))
    table = [[int(((y[r] == a) & (into == b)).sum()) for b in range(K)] for a in range(K)]
    return {"wrong": math.fsum(w[into != y[r]]) / math.fsum(w), "logLoss": math.fsum(w * judged_loss(f, r, m)) / math.fsum(w),
            "area": area, "table": table}


# Each row judged by a model that never saw it; then with each predictor's values shuffled ten times.
as_loss = (lambda v: math.ldexp(math.sqrt(max(v, 0)), power)) if not K else float
judged, shuffled = None, [None] * P
if judges:
    f = np.zeros((n, scores_a_row))
    guess, falls = f.copy(), np.zeros((P, n))
    for model, r, rounds in judges:
        f[r], guess[r] = predict(model, rounds, of_rows(r), len(r)), model[0]
        before = judged_loss(f[r], r, judging)
        for j in range(P):
            swap = np.concatenate([r[rng.permutation(len(r))] for _ in range(10)])
            ten = np.tile(r, 10)
            change = predict(model, rounds, lambda i: X[i][swap if i == j else ten], len(ten), j) - predict(model, rounds, of_rows(ten), len(ten), j)
            after = judged_loss(np.tile(f[r], (10, 1)) + change, ten, judging)
            falls[j][r] = ((after - np.tile(before, 10)) * (change != 0).any(1)).reshape(10, -1).sum(0) / 10
    r = np.sort(np.concatenate([r for _, r, _ in judges]))
    base = math.fsum(weight[r] * judged_loss(f[r], r, judging)) / math.fsum(weight[r])
    tests = [mean_fall(falls[j][r], r) for j in range(P)]
    standing = True
    for at, j in enumerate(sorted(range(P), key=lambda j: (tests[j][2], j))):
        # Holm's method: the luckiest of several that tell nothing passes on its own too often.
        standing = standing and tests[j][2] * (P - at) < 0.025
        shuffled[j] = {"loss": as_loss(base + tests[j][0]), "ratio": tests[j][1], "tells": standing, "alone": tests[j][2] < 0.025}
    _, ratio, p = mean_fall(judged_loss(guess[r], r, judging) - judged_loss(f[r], r, judging), r)
    beats, names, capped = p < 0.025, None, None
    if K:
        # Guessing names the class with the most weight in all of the rows judged.
        of = [math.fsum(weight[r][y[r] == k]) for k in range(K)]
        names = next(k for k in range(K) if of[k] >= max(of) * (1 - 1e-9))
        bare, ruled = losses(f[r], r), int((losses(f[r], r) > math.log(2 * judging)).sum())
        if ruled:
            # With its chances as they are it must do better too, not by the bound on the logarithm alone.
            capped = {"rows": ruled, "loss": math.fsum(weight[r] * bare) / math.fsum(weight[r])}
            beats = beats and capped["loss"] < math.fsum(weight[r] * judged_loss(guess[r], r, judging)) / math.fsum(weight[r])
    judged = {"model": accuracy(f[r], r), "guess": accuracy(guess[r], r, names), "ratio": ratio, "p": p, "beats": beats, "capped": capped,
              "rows": [used[i] for i in r], "fits": shown(f[r])}
    curve_points = roc_curve(f[r], r) if K == 2 else None

# ---- The model kept, learned from every row ----

model, _ = fit(rows, chosen)
own = predict(model, chosen, of_rows(np.arange(len(every))), len(every))
gains = np.zeros(P)
for nodes in model[1]:
    for node in nodes:
        if "next" in node:
            gains[node["predictor"]] += node["gain"]
relative = 100 * gains / gains.max() if gains.max() > 0 else gains


def places_of(j):
    """Where a predictor's dependence is worked: each of its values when there are few, else 31 places."""
    if LEVELS[j]:
        return [k for k in range(LEVELS[j]) if (X[j][:n] == k).any()]
    known = np.unique(X[j][:n][~np.isnan(X[j][:n])])
    if len(known) > 12:
        low, high = known[0], known[-1]
        return [float(high) if i == 30 else float(low + (high - low) * (i / 30)) for i in range(31)]
    return known.tolist()


def spaced(count):
    return np.arange(n) if n <= count else np.arange(count) * n // count


def at_points(points, r):
    """The scores of the rows r with some predictors set to each point's values: [point, row, score]."""
    where, who = np.repeat(np.arange(len(points)), len(r)), np.tile(r, len(points))
    lookup = {j: np.array([point[j] for point in points], float) for j in points[0]}
    return predict(model, chosen, lambda j: lookup[j][where] if j in lookup else X[j][who], len(where)).reshape(len(points), len(r), scores_a_row)


def mean_at(points):
    r = spaced(1000)
    f = at_points(points, r)
    values = chances(f.reshape(-1, scores_a_row)).reshape(len(points), len(r), K) if K else centre + np.ldexp(f, power)
    return [[float(line[0] + (line - line[0]).mean()) for line in values[:, :, k]] for k in range(values.shape[2])]


top = sorted((j for j in range(P) if relative[j] > 0), key=lambda j: (-math.floor(relative[j] * 1e8 + 0.5), j))[:4]
dependence = [{"predictor": j, "at": places_of(j), "mean": mean_at([{j: v} for v in places_of(j)])} for j in top]
pair = None
if scores_a_row == 1 and len(top) > 1:
    # Friedman and Popescu's H: what a pair's joint dependence keeps once each one's own is taken off.
    r = spaced(200)

    def centred(*fixed):
        line = at_points([{j: X[j][i] for j in fixed} for i in r], r)[:, :, 0]
        line = (line - model[0][0]).mean(1)
        return line - line.mean()

    single = {j: centred(j) for j in top}
    pairs = []
    for a, first in enumerate(top):
        for second in top[a + 1:]:
            both = centred(first, second)
            left, whole = float(((both - single[first] - single[second]) ** 2).sum()), float((both ** 2).sum())
            left = left if left > 1e-20 * whole else 0.0
            size_ = math.sqrt(left / len(r))
            pairs.append({"first": first, "second": second, "share": left / whole if whole else 0.0, "size": math.ldexp(size_, power)})
    most, drawn = max(q["size"] for q in pairs), None
    if most > 0:
        q = next(q for q in pairs if q["size"] >= most * (1 - 1e-8))
        x, line = q["first"], q["second"]
        if LEVELS[x] and not LEVELS[line]:
            x, line = line, x
        if LEVELS[line]:
            size_of = np.bincount(X[line][:n].astype(int), minlength=LEVELS[line] + 1)[:-1]
            of = sorted(sorted(np.flatnonzero(size_of).tolist(), key=lambda k: (-size_of[k], k))[:5])
        else:
            known = np.sort(X[line][:n][~np.isnan(X[line][:n])])
            of = sorted({float(known[((len(known) - 1) * tenth + 5) // 10]) for tenth in (1, 5, 9)})
        drawn = {"x": x, "line": line, "at": places_of(x), "of": of, "mean": [mean_at([{x: v, line: k} for v in places_of(x)])[-1] for k in of]}
    pair = {"pairs": pairs, "drawn": drawn}
    largest = next(q for q in reversed(pairs) if q["size"] == most)
    levels = size if limit == "depth" else (size - 1).bit_length() + 1
    fits = {"folds": folds + folds * (folds - 1) // 2 + 1, "held": 2}.get(kind, 1)
    rounds = min(3 * trees, 5000)
    work = (n + len(open_rows)) * (P + 2) * (levels + 1) * trees * fits + n * (P + 2) * 2 * rounds * fits
    if judged and judged["beats"] and choose and largest["share"] >= 0.05 and work <= 6e9:
        # H is above 0 for sums of one-predictor effects too. So the same rows are judged by trees of one
        # question, which can only add such effects up: the pair works together if they do worse.
        limit, size = "depth", 1
        stumps = validated(rounds)
        alone, r = np.zeros(n), np.array(sorted(i for _, part, _ in stumps[0] for i in part))
        for one, part, own_rounds in stumps[0]:
            alone[part] = judged_loss(predict(one, own_rounds, of_rows(part), len(part)), part, judging)
        _, ratio, p = mean_fall(alone[r] - judged_loss(f[r], r, judging), r)
        settled = all(own_rounds < rounds for *_, own_rounds in stumps[0])  # else they were cut short
        pair["alone"] = {"trees": stumps[3], "loss": as_loss(math.fsum(weight[r] * alone[r]) / math.fsum(weight[r])), "ratio": ratio, "p": p,
                         "together": settled and p < 0.025}


def beyond(i):
    """The predictors in which a row lies outside those learned from."""
    out = []
    for j in range(P):
        v, known = X[j][i], X[j][:n]
        if LEVELS[j]:
            if v < LEVELS[j] and v not in known:
                out.append(j)
        elif not np.isnan(v) and not (np.nanmin(known, initial=np.inf) <= v <= np.nanmax(known, initial=-np.inf)):
            out.append(j)
    return out


# Rows whose predictors are all another's: parts of one batch look so, and should then be kept together.
repeats = 0
if group is None and not all(LEVELS):
    _, which, times = np.unique(np.nan_to_num(np.column_stack([x[:n] for x in X]), nan=-math.inf) + 0.0, axis=0, return_inverse=True, return_counts=True)
    repeats = int((times[which.ravel()] > 1).sum())
result = {
    "n": n, "leftOut": sum(a is not None for a in answers) - n, "rows": used, "counts": counts,
    "validation": {"kind": kind, "folds": folds if kind == "folds" else None, "judging": judging, "choosing": choosing,
                   "groups": None if group is None else int(group.max()) + 1},
    "trees": {"most": trees, "chosen": chosen, "each": [rounds for *_, rounds in judges] or None},
    "curve": {"learned": [as_loss(v) for v in learned], "held": [as_loss(v) for v in held_curve]} if judges else None,
    "roc": (curve_points if judges else roc_curve(own[:n], rows)) if K == 2 else None,
    "repeats": repeats, "own": accuracy(own[:n], rows), "held": judged, "fits": shown(own[:n]),
    "importance": [{"relative": float(v), "shuffled": s} for v, s in zip(relative, shuffled)],
    "dependence": dependence, "pair": pair,
    "predicted": [{"row": i, "fit": fit_, "beyond": beyond(n + k)} for k, (i, fit_) in enumerate(zip(open_rows, shown(own[n:]) if open_rows else []))],
}
print(f"{n} rows, {chosen} rounds of trees")
if judged:
    for name in ("model", "guess"):
        print(f"{name:>8}: " + ", ".join(f"{key} {value:.6g}" for key, value in judged[name].items() if isinstance(value, float)))
for p, v, s in sorted(zip(predictors, relative, shuffled), key=lambda line: -line[1]):
    print(f"{p['name']:>16}  {v:6.1f}" + (f"  {s['loss']:.6g} with its values shuffled" if s else ""))
for row in result["predicted"]:
    print(f"Row {row['row'] + 1}: {row['fit']}")
"#;

/// A list as Python's literal, sixteen to a line.
pub(super) fn python_list(items: impl Iterator<Item = String>, indent: &str) -> String {
    let items: Vec<String> = items.collect();
    let lines: Vec<String> = items.chunks(16).map(|chunk| format!("{indent}    {},\n", chunk.join(", "))).collect();
    format!("[\n{}{indent}]", lines.concat())
}

pub(super) fn or_none<T>(value: Option<T>, write: impl Fn(T) -> String) -> String {
    value.map_or_else(|| "None".to_owned(), write)
}

/// A column of categories: each row's by its place among those that some row has, and their names.
pub(super) struct Categories {
    pub(super) codes: Vec<Option<usize>>,
    pub(super) names: Vec<String>,
}

pub(super) fn categories(worksheet: &Worksheet, column: usize, rows: usize, regional: Regional, natural: Natural) -> Option<Categories> {
    let index = group_index(worksheet, Some(column), regional, natural)?;
    // A text of spaces alone is no category.
    let of: Vec<Option<usize>> =
        (0..rows).map(|i| index.of.get(i).copied().flatten().filter(|&k| !js::trim(&index.labels[k]).is_empty())).collect();
    let mut there: Vec<usize> = of.iter().flatten().copied().collect();
    there.sort_unstable();
    there.dedup();
    Some(Categories {
        codes: of.iter().map(|k| k.and_then(|k| there.binary_search(&k).ok())).collect(),
        names: there.iter().map(|&k| index.labels[k].clone()).collect(),
    })
}

/// The run of a gradient boosting: its Python, its meta and the engine's input.
pub fn gradient_boosting_script(
    worksheet: &Worksheet,
    settings: &BoostingSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let chosen: Vec<usize> = settings.continuous.iter().chain(&settings.categorical).copied().collect();
    let rows = chosen.iter().chain([&settings.response]).map(|&c| values_of(worksheet, c).len()).max().unwrap_or(0);
    let is_number = !settings.classes && worksheet.columns.get(settings.response).is_none_or(|column| column.kind == ColumnType::Numeric);

    // The response: numbers, or classes with the event second when there are two.
    let mut classes = Categories { codes: Vec::new(), names: Vec::new() };
    let numbers: Vec<Option<f64>> = if is_number {
        let values = values_of(worksheet, settings.response);
        let numbers: Vec<Option<f64>> = (0..rows).map(|i| values.get(i).and_then(finite)).collect();
        if numbers.iter().all(Option::is_none) {
            return Err("The response has no numbers: choose Classes if it is a category.".to_owned());
        }
        numbers
    } else {
        classes =
            categories(worksheet, settings.response, rows, regional, natural).ok_or("The response column is not in the worksheet.")?;
        if !(2..=MOST_CLASSES).contains(&classes.names.len()) {
            return Err(format!("The response has {} classes: gradient boosting takes 2 to {MOST_CLASSES}.", classes.names.len()));
        }
        if classes.names.len() == 2 {
            let asked = settings.event.as_deref().map(js::trim).filter(|event| !event.is_empty());
            let labels: Vec<Option<String>> = classes.names.iter().cloned().map(Some).collect();
            let event = asked.map(str::to_owned).or_else(|| default_event(labels.iter())).unwrap_or_default();
            match classes.names.iter().position(|name| *name == event) {
                Some(0) => {
                    classes.names.swap(0, 1);
                    classes.codes.iter_mut().flatten().for_each(|code| *code = 1 - *code);
                }
                Some(_) => {}
                None => return Err(format!("The event {event} is not one of the response's classes.")),
            }
        }
        Vec::new()
    };

    // The predictors.
    let mut names = Vec::new();
    let mut input_predictors = Vec::new();
    let mut python = String::new();
    for &column in &settings.continuous {
        let values = values_of(worksheet, column);
        let values: Vec<Option<f64>> = (0..rows).map(|i| values.get(i).and_then(finite)).collect();
        let name = variable_name(worksheet, column);
        python.push_str(&format!(
            "    {{\"name\": {}, \"levels\": 0, \"values\": {}}},\n",
            json_text(&name),
            python_list(values.iter().map(|v| or_none(*v, js::number_to_string)), "    ")
        ));
        input_predictors.push(json!({ "values": values }));
        names.push(json!({ "name": name, "levels": null }));
    }
    for &column in &settings.categorical {
        let name = variable_name(worksheet, column);
        let of = categories(worksheet, column, rows, regional, natural).ok_or("A predictor is not in the worksheet.")?;
        if of.names.len() > MOST_LEVELS {
            return Err(format!("{name} has {} levels; a categorical predictor may have at most {MOST_LEVELS}.", of.names.len()));
        }
        python.push_str(&format!(
            "    # Its levels, by their place: {}.\n    {{\"name\": {}, \"levels\": {}, \"values\": {}}},\n",
            of.names.iter().map(|level| json_text(level)).collect::<Vec<_>>().join(", "),
            json_text(&name),
            of.names.len(),
            python_list(of.codes.iter().map(|code| or_none(*code, |k| k.to_string())), "    ")
        ));
        // A column with no level at all is one no split can use.
        input_predictors.push(json!({ "codes": of.codes, "levels": of.names.len().max(1) }));
        names.push(json!({ "name": name, "levels": of.names }));
    }
    let groups = settings
        .groups
        .map(|column| categories(worksheet, column, rows, regional, natural).ok_or("The group column is not in the worksheet."))
        .transpose()?;

    let mut code = HEADER.to_owned();
    code.push_str(&if is_number {
        format!(
            "# The response (None for a row to predict).\nclasses = []\nanswers = {}\n",
            python_list(numbers.iter().map(|v| or_none(*v, js::number_to_string)), "")
        )
    } else {
        format!(
            "# The response's classes, and each row's by its place among them (None for a row to predict).\nclasses = {}\nanswers = {}\n",
            json_texts(&classes.names),
            python_list(classes.codes.iter().map(|code| or_none(*code, |k| k.to_string())), "")
        )
    });
    code.push_str(&format!(
        "# The predictors: numbers (\"levels\" 0), or a category's level by its place (None marks a missing value).\npredictors = [\n{python}]\n"
    ));
    code.push_str(&format!(
        "# Rows of one group are held out together (None: no groups).\ngroups = {}\n",
        or_none(groups.as_ref(), |of| python_list(of.codes.iter().map(|code| or_none(*code, |k| k.to_string())), ""))
    ));
    let number = |v: f64| js::number_to_string(v);
    code.push_str(&format!(
        "# The most rounds of trees, or their number if it is not chosen on rows held out; the share of each\n\
         # tree's step taken; each tree's size, in questions one after another (\"depth\") or \"leaves\"; the\n\
         # fewest rows of a leaf; the share of the rows drawn for each round; and how many predictors each\n\
         # question tries (None: all).\n\
         trees, choose, rate = {}, {}, {}\nlimit, size, smallest_leaf = {}, {}, {}\nsample, tries = {}, {}\n",
        settings.trees,
        py_bool(settings.choose),
        number(settings.rate),
        json_text(&settings.limit),
        settings.size,
        settings.min_leaf,
        number(settings.sample),
        or_none(settings.tries, |k| k.to_string()),
    ));
    code.push_str(&format!(
        "# How the model is judged: \"folds\" (cross-validation), \"held\" (a share of the rows), \"none\", or\n\
         # \"auto\" (folds up to 2,000 rows); whether each class counts as often as it comes (\"data\") or\n\
         # \"equal\"; and the seed of every draw.\n\
         validation, folds, held = {}, {}, {}\nprior, seed = {}, {}\n",
        json_text(&settings.validation),
        settings.folds,
        number(settings.share),
        json_text(&settings.prior),
        settings.seed,
    ));
    code.push_str(CODE);

    let input = json!({
        "response": if is_number { json!({ "values": numbers }) } else { json!({ "codes": classes.codes, "names": classes.names }) },
        "predictors": input_predictors,
        "groups": groups.as_ref().map(|of| &of.codes),
        "trees": settings.trees,
        "rate": settings.rate,
        "limit": settings.limit,
        "size": settings.size,
        "minLeaf": settings.min_leaf,
        "sample": settings.sample,
        "tries": settings.tries,
        "choose": settings.choose,
        "validation": settings.validation,
        "folds": settings.folds,
        "held": settings.share,
        "prior": settings.prior,
        "seed": settings.seed,
    });
    let meta = json!({
        "response": variable_name(worksheet, settings.response),
        "classes": classes.names,
        "answers": if is_number { json!(numbers) } else { json!(classes.codes) },
        "predictors": names,
        "group": settings.groups.map(|column| variable_name(worksheet, column)),
        "decimals": if is_number { data_decimals(values_of(worksheet, settings.response)) } else { 3 },
        "rate": settings.rate,
        "limit": settings.limit,
        "size": settings.size,
        "minLeaf": settings.min_leaf,
        "sample": settings.sample,
        "tries": settings.tries,
        "choose": settings.choose,
        "prior": settings.prior,
        "seed": settings.seed,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// At most `most` of the places 0..n, evenly spaced, the first and the last among them.
fn thinned(n: usize, most: usize) -> Vec<usize> {
    if n <= most { (0..n).collect() } else { (0..most).map(|i| i * (n - 1) / (most - 1)).collect() }
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn count(n: usize) -> Value {
    num("count", &json!(n))
}

/// The class a row's chances put it in: the first of those within rounding of the largest.
fn placed(chances: &Value) -> usize {
    let chances: Vec<f64> = chances.as_array().map_or(Vec::new(), |list| list.iter().map(number).collect());
    let most = chances.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    chances.iter().position(|c| *c >= most - 1e-12).unwrap_or(0)
}

/// Gradient boosting's result, from the engine's output and the builder's meta.
pub fn read_gradient_boosting(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let predictors = meta["predictors"].as_array()?.clone();
    let classes = meta["classes"].as_array()?.clone();
    let k = classes.len();
    let rows = value["rows"].as_array()?.clone();
    let n = value["n"].as_u64()? as usize;
    if n == 0 || rows.len() != n || value["fits"].as_array()?.len() != n || value["importance"].as_array()?.len() != predictors.len() {
        return None;
    }
    let is_number = k == 0;
    let name = |j: usize| predictors[j]["name"].clone();
    let response = meta["response"].clone();
    let judged = value["held"].is_object();
    let kind = value["validation"]["kind"].as_str()?;
    let chosen = value["trees"]["chosen"].as_u64()? as usize;
    let choose = meta["choose"] == json!(true);
    let mut tables = Vec::new();

    // The model.
    let row = |key: &str, cell: Value| vec![p(key), cell];
    let mut model = vec![row("boostResponse", m("testText", &[("text", response.clone())]))];
    let left_out = value["leftOut"].as_u64().unwrap_or(0) as usize;
    model.push(row(
        "boostRows",
        if left_out > 0 { m("boostRowsLeft", &[("n", count(n)), ("left", count(left_out))]) } else { m("boostCount", &[("n", count(n))]) },
    ));
    let rounds = [("chosen", count(chosen)), ("most", value["trees"]["most"].clone())];
    let rounds = [rounds[0].clone(), ("most", num("count", &rounds[1].1))];
    model.push(row("boostTrees", m(if choose { "boostTreesChosen" } else { "boostTreesGiven" }, &rounds)));
    if k > 2 {
        model.push(row("boostTreesEach", m("boostCount", &[("n", count(chosen * k))])));
    }
    let size = [("k", num("count", &meta["size"]))];
    model.push(row("boostSize", m(if meta["limit"] == json!("depth") { "boostSizeDepth" } else { "boostSizeLeaves" }, &size)));
    model.push(row("boostRate", m("boostValue", &[("v", num("number", &meta["rate"]))])));
    model.push(row("boostSample", m("boostPercent", &[("v", num("sig3", &json!(100.0 * number(&meta["sample"]))))])));
    model.push(row("boostMinLeaf", m("boostCount", &[("n", num("count", &meta["minLeaf"]))])));
    model.push(row(
        "boostTries",
        if meta["tries"].is_null() {
            p("boostTriesAll")
        } else {
            m("boostTriesOf", &[("k", num("count", &meta["tries"])), ("p", count(predictors.len()))])
        },
    ));
    if k > 0 {
        model.push(row("boostPrior", p(if meta["prior"] == json!("equal") { "boostPriorEqual" } else { "boostPriorData" })));
    }
    let validation = &value["validation"];
    let (judging, choosing) = (num("count", &validation["judging"]), num("count", &validation["choosing"]));
    model.push(row(
        "boostJudged",
        match (kind, choose) {
            ("folds", true) => m("boostJudgedFoldsChosen", &[("k", num("count", &validation["folds"]))]),
            ("folds", false) => m("boostJudgedFolds", &[("k", num("count", &validation["folds"]))]),
            ("held", true) => m("boostJudgedHeldChosen", &[("n", judging), ("m", choosing)]),
            ("held", false) => m("boostJudgedHeld", &[("n", judging)]),
            _ => p("boostJudgedNone"),
        },
    ));
    if !meta["group"].is_null() {
        model
            .push(row("boostGroups", m("boostGroupsKept", &[("name", meta["group"].clone()), ("n", num("count", &validation["groups"]))])));
    }
    if kind == "folds" && choose {
        let each: Vec<Value> = value["trees"]["each"].as_array()?.iter().map(|v| num("count", v)).collect();
        model.push(row("boostEach", crate::views::plain::list(each)));
    }
    model.push(row("boostSeed", m("boostCount", &[("n", num("count", &meta["seed"]))])));
    tables.push(table(p("boostModel"), &[(p("boostSetting"), "text"), (p("boostValueHead"), "text")], model));

    // How well it predicts.
    let mut heads = vec![(p("boostMeasure"), "text")];
    if judged {
        heads.extend([(p("boostHeldHead"), "text"), (p("boostGuessHead"), "text")]);
    }
    heads.push((p("boostOwnHead"), "text"));
    let measures: &[(&str, &str, &str, f64)] = if is_number {
        &[("boostR2", "r2", "fixed2", 100.0), ("boostRmse", "rmse", "sig5", 1.0), ("boostMae", "mae", "sig5", 1.0)]
    } else {
        &[("boostWrong", "wrong", "fixed2", 100.0), ("boostLogLoss", "logLoss", "fixed4", 1.0), ("boostArea", "area", "fixed4", 1.0)]
    };
    let lines = measures
        .iter()
        .filter(|(_, key, ..)| *key != "area" || k == 2)
        .map(|(label, key, format, times)| {
            let cell = |of: &Value| match of[*key].as_f64() {
                Some(v) => m("boostValue", &[("v", num(format, &json!(v * times)))]),
                None => p("boostNone"),
            };
            let mut line = vec![p(label)];
            if judged {
                // The simple guess gives every row the same chance, so it ranks none above another.
                let guess = if *key == "area" { json!("–") } else { cell(&value["held"]["guess"]) };
                line.extend([cell(&value["held"]["model"]), guess]);
            }
            line.push(cell(&value["own"]));
            line
        })
        .collect();
    tables.push(table(p("boostAccuracy"), &heads, lines));

    // Where it puts the rows of each class.
    if k > 0 {
        let counted = if judged { &value["held"]["model"]["table"] } else { &value["own"]["table"] };
        let mut heads = vec![(p("boostTrue"), "text")];
        heads.extend(classes.iter().map(|class| (m("boostPutIn", &[("class", class.clone())]), "count")));
        heads.push((p("boostPercentRight"), "fixed1"));
        let rows = classes
            .iter()
            .enumerate()
            .map(|(a, class)| {
                let line: Vec<f64> = (0..k).map(|b| number(&counted[a][b])).collect();
                let all: f64 = line.iter().sum();
                let mut out = vec![class.clone()];
                out.extend(line.iter().map(|v| json!(v)));
                out.push(if all > 0.0 { json!(100.0 * line[a] / all) } else { Value::Null });
                out
            })
            .collect();
        tables.push(table(p(if judged { "boostConfusionHeld" } else { "boostConfusionOwn" }), &heads, rows));
    }

    // What the model leans on, most first.
    let importance = value["importance"].as_array()?;
    let mut order: Vec<usize> = (0..predictors.len()).collect();
    order.sort_by(|&a, &b| number(&importance[b]["relative"]).total_cmp(&number(&importance[a]["relative"])));
    let mut heads = vec![(p("boostPredictor"), "text"), (p("boostRelative"), "fixed1")];
    if judged {
        heads.extend([(p(if is_number { "boostShuffledRmse" } else { "boostShuffledLoss" }), "sig5"), (p("boostTells"), "text")]);
    }
    let lines = order
        .iter()
        .map(|&j| {
            let mut line = vec![name(j), importance[j]["relative"].clone()];
            if judged {
                let shuffled = &importance[j]["shuffled"];
                line.extend([
                    shuffled["loss"].clone(),
                    p(match (shuffled["tells"] == json!(true), shuffled["alone"] == json!(true)) {
                        (true, _) => "boostYes",
                        (_, true) => "boostPerhaps",
                        _ => "boostNotShown",
                    }),
                ]);
            }
            line
        })
        .collect();
    tables.push(table(p("boostImportance"), &heads, lines));

    // The pairs of the top predictors that work together.
    let pairs = value["pair"]["pairs"].as_array().cloned().unwrap_or_default();
    if !pairs.is_empty() {
        let mut lines: Vec<(f64, Vec<Value>)> = pairs
            .iter()
            .map(|pair| {
                let (a, b) = (number(&pair["first"]) as usize, number(&pair["second"]) as usize);
                let share = 100.0 * number(&pair["share"]);
                (number(&pair["size"]), vec![m("boostPair", &[("a", name(a)), ("b", name(b))]), pair["size"].clone(), json!(share)])
            })
            .collect();
        lines.sort_by(|a, b| b.0.total_cmp(&a.0));
        let heads = [
            (p("boostPairHead"), "text"),
            (p(if is_number { "boostPairSize" } else { "boostPairSizeOdds" }), "sig4"),
            (p("boostPairShare"), "fixed2"),
        ];
        tables.push(table(p("boostPairs"), &heads, lines.into_iter().map(|(_, line)| line).collect()));
    }

    // The fits of rows the model did not learn from, or its own.
    let (at, fits): (Vec<usize>, &Vec<Value>) = if judged {
        (value["held"]["rows"].as_array()?.iter().map(|v| number(v) as usize).collect(), value["held"]["fits"].as_array()?)
    } else {
        (rows.iter().map(|v| number(v) as usize).collect(), value["fits"].as_array()?)
    };
    if at.len() != fits.len() {
        return None;
    }
    let answers = meta["answers"].as_array()?;
    let answer = |i: usize| answers.get(at[i]).cloned().unwrap_or(Value::Null);

    // The largest misses.
    let mut misses: Vec<(f64, usize)> = (0..at.len())
        .filter_map(|i| {
            if is_number {
                return Some(((number(&answer(i)) - number(&fits[i])).abs(), i)).filter(|miss| miss.0 > 0.0);
            }
            let own = number(&answer(i)) as usize;
            (placed(&fits[i]) != own).then(|| (1.0 - number(&fits[i][own]), i))
        })
        .collect();
    misses.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let missed = misses.len();
    misses.truncate(MISSES);
    if !misses.is_empty() {
        let row_of = |i: usize| json!(at[i] + 1);
        let class = |c: usize| classes.get(c).cloned().unwrap_or(json!(""));
        let (heads, lines): (Vec<(Value, &str)>, Vec<Vec<Value>>) = if is_number {
            (
                vec![
                    (p("boostRow"), "count"),
                    (m("testText", &[("text", response.clone())]), "data"),
                    (p("boostFit"), "data"),
                    (p("boostMiss"), "data"),
                ],
                misses
                    .iter()
                    .map(|&(_, i)| vec![row_of(i), answer(i), fits[i].clone(), json!(number(&answer(i)) - number(&fits[i]))])
                    .collect(),
            )
        } else {
            (
                vec![(p("boostRow"), "count"), (p("boostTrue"), "text"), (p("boostPut"), "text"), (p("boostOwnChance"), "fixed3")],
                misses
                    .iter()
                    .map(|&(_, i)| {
                        let own = number(&answer(i)) as usize;
                        vec![row_of(i), class(own), class(placed(&fits[i])), fits[i][own].clone()]
                    })
                    .collect(),
            )
        };
        let caption =
            m(if judged { "boostMissesHeld" } else { "boostMissesOwn" }, &[("shown", count(misses.len())), ("all", count(missed))]);
        tables.push(table(caption, &heads, lines));
    }

    // The rows without a response.
    let predicted = value["predicted"].as_array()?;
    if !predicted.is_empty() {
        let mut heads = vec![(p("boostRow"), "count")];
        if is_number {
            heads.push((m("boostPredicted", &[("name", response.clone())]), "data"));
        } else {
            heads.push((p("boostPut"), "text"));
            heads.extend(classes.iter().map(|class| (m("boostChanceOf", &[("class", class.clone())]), "fixed3")));
        }
        heads.push((p("boostBeyond"), "text"));
        let lines = predicted
            .iter()
            .take(MOST_PREDICTED)
            .map(|row| {
                let mut line = vec![json!(number(&row["row"]) + 1.0)];
                if is_number {
                    line.push(row["fit"].clone());
                } else {
                    line.push(classes[placed(&row["fit"]).min(k - 1)].clone());
                    line.extend((0..k).map(|c| row["fit"][c].clone()));
                }
                let outside: Vec<Value> =
                    row["beyond"].as_array().map_or(Vec::new(), |list| list.iter().map(|j| name(number(j) as usize)).collect());
                line.push(if outside.is_empty() {
                    p("boostInside")
                } else {
                    m("boostOutside", &[("names", crate::views::plain::list(outside))])
                });
                line
            })
            .collect();
        let caption = if predicted.len() > MOST_PREDICTED {
            m("boostPredictionsFirst", &[("shown", count(MOST_PREDICTED)), ("all", count(predicted.len()))])
        } else {
            p("boostPredictions")
        };
        tables.push(table(caption, &heads, lines));
    }

    // The loss by the number of trees.
    let mut losses = Vec::new();
    if let Some(learned) = value["curve"]["learned"].as_array() {
        let held = value["curve"]["held"].as_array()?;
        let mut places = thinned(learned.len().min(held.len()), CURVE_POINTS);
        if chosen < held.len() {
            places.push(chosen);
            places.sort_unstable();
            places.dedup();
        }
        let line = |name: &str, color: usize, mark: &str, of: &[Value]| json!({ "name": p(name), "mark": mark, "color": color, "xs": places, "ys": places.iter().map(|&i| of[i].clone()).collect::<Vec<_>>() });
        losses.push(json!({
            "title": p("boostLossTitle"),
            "xTitle": p("boostLossX"),
            "yTitle": p(if is_number { "boostRmse" } else { "boostLogLoss" }),
            "x": "linear",
            "y": "linear",
            "series": [line("boostLossLearned", 1, "dashed", learned), line("boostLossHeld", 0, "line", held)],
            "guides": if choose { json!([{ "at": chosen, "name": m("boostLossChosen", &[("k", count(chosen))]) }]) } else { json!([]) },
            "key": p(if choose { "boostLossKey" } else { "boostLossKeyGiven" }),
        }));
    }

    // The importance as bars, the ones that tell in the darker color.
    let mut bars = Vec::new();
    if order.first().is_some_and(|&j| number(&importance[j]["relative"]) > 0.0) {
        let shown: Vec<usize> = order.iter().copied().take(20).collect();
        bars.push(json!({
            "title": p("boostImportanceTitle"),
            "xTitle": p("boostRelative"),
            "yTitle": p("boostPredictor"),
            "kind": "pareto",
            "labels": shown.iter().map(|&j| name(j)).collect::<Vec<_>>(),
            "values": shown.iter().map(|&j| importance[j]["relative"].clone()).collect::<Vec<_>>(),
            "significant": shown.iter().map(|&j| json!(!judged || importance[j]["shuffled"]["tells"] == json!(true))).collect::<Vec<_>>(),
            "key": p(if judged { "boostImportanceKey" } else { "boostImportanceKeyOwn" }),
        }));
    }

    // Each top predictor's dependence, and the strongest pair's.
    let y_title = if is_number {
        m("boostMeanFit", &[("name", response.clone())])
    } else if k == 2 {
        m("boostMeanChance", &[("class", classes[1].clone())])
    } else {
        p("boostMeanChances")
    };
    let lines_of = |mean: &Value| -> Vec<(Option<Value>, Value)> {
        let all = mean.as_array().cloned().unwrap_or_default();
        match k {
            0 => all.into_iter().map(|line| (None, line)).collect(),
            2 => all.into_iter().skip(1).map(|line| (None, line)).collect(),
            _ => classes.iter().cloned().map(Some).zip(all).collect(),
        }
    };
    let level = |j: usize, at: &Value| predictors[j]["levels"][number(at) as usize].clone();
    let is_level = |j: usize| predictors[j]["levels"].is_array();
    let axis = |j: usize| m("testText", &[("text", name(j))]);
    let mut curves = Vec::new();
    let mut panels = Vec::new();
    let mut plots = Vec::new();
    for one in value["dependence"].as_array()? {
        let j = number(&one["predictor"]) as usize;
        let at = one["at"].as_array()?;
        if is_level(j) {
            panels.push(json!({
                "title": axis(j),
                "xTitle": axis(j),
                "labels": at.iter().map(|v| level(j, v)).collect::<Vec<_>>(),
                "series": lines_of(&one["mean"]).into_iter().map(|(name, line)| json!({ "name": name, "values": line })).collect::<Vec<_>>(),
            }));
            continue;
        }
        let series: Vec<Value> = lines_of(&one["mean"])
            .into_iter()
            .map(|(class, line)| json!({ "name": class.unwrap_or_else(|| p("boostModelLine")), "xs": at, "ys": line }))
            .collect();
        curves.push(json!({
            "title": m("boostDependence", &[("name", name(j))]),
            "xTitle": axis(j),
            "yTitle": y_title,
            "series": series,
            "marks": [],
            "fitY": true,
            "key": p("boostDependenceKey"),
        }));
    }
    if !panels.is_empty() {
        plots.push(json!({ "title": p("boostDependenceLevels"), "yTitle": y_title, "reference": null, "panels": panels }));
    }
    let drawn = &value["pair"]["drawn"];
    if drawn.is_object() {
        let (x, line) = (number(&drawn["x"]) as usize, number(&drawn["line"]) as usize);
        let share = pairs
            .iter()
            .find(|pair| [&pair["first"], &pair["second"]].iter().all(|j| number(j) as usize == x || number(j) as usize == line))
            .map_or(0.0, |pair| number(&pair["share"]));
        let (at, of, mean) = (drawn["at"].as_array()?, drawn["of"].as_array()?, drawn["mean"].as_array()?);
        if share >= JOINT && of.len() == mean.len() {
            let title = m("boostJoint", &[("a", name(x)), ("b", name(line))]);
            if is_level(x) {
                let series: Vec<Value> = of.iter().zip(mean).map(|(v, line_)| json!({ "name": level(line, v), "values": line_ })).collect();
                let labels: Vec<Value> = at.iter().map(|v| level(x, v)).collect();
                plots.push(json!({
                    "title": title, "yTitle": y_title, "reference": null,
                    "panels": [{ "title": m("boostJointBy", &[("name", name(line))]), "xTitle": axis(x), "labels": labels, "series": series }],
                }));
            } else {
                let named = |v: &Value| {
                    let value = if is_level(line) { level(line, v) } else { num("sig4", v) };
                    m("boostAt", &[("name", name(line)), ("value", value)])
                };
                let series: Vec<Value> = of.iter().zip(mean).map(|(v, line_)| json!({ "name": named(v), "xs": at, "ys": line_ })).collect();
                curves.push(json!({
                    "title": title, "xTitle": axis(x), "yTitle": y_title, "series": series, "marks": [], "fitY": true, "key": p("boostJointKey"),
                }));
            }
        }
    }

    // The response against the fits, or the ROC curve.
    if is_number {
        let places = thinned(at.len(), FIT_POINTS);
        let marks: Vec<[f64; 2]> = places.iter().map(|&i| [number(&fits[i]), number(&answer(i))]).collect();
        let ends = |of: usize| marks.iter().map(move |mark| mark[of]);
        let low = ends(0).chain(ends(1)).fold(f64::INFINITY, f64::min);
        let high = ends(0).chain(ends(1)).fold(f64::NEG_INFINITY, f64::max);
        if low.is_finite() && high.is_finite() {
            curves.push(json!({
                "title": p(if judged { "boostFitsHeld" } else { "boostFitsOwn" }),
                "xTitle": m("boostPredicted", &[("name", response.clone())]),
                "yTitle": m("testText", &[("text", response.clone())]),
                "series": [{ "name": p("boostSameLine"), "xs": [low, high], "ys": [low, high], "dashed": true }],
                "marks": marks,
                "fitY": true,
                "key": p("boostFitsKey"),
            }));
        }
    } else if let Some(points) = value["roc"].as_array() {
        let shown: Vec<&Value> = thinned(points.len(), CURVE_POINTS).into_iter().map(|i| &points[i]).collect();
        let along = |of: usize| shown.iter().map(|point| point[of].clone()).collect::<Vec<_>>();
        curves.push(json!({
            "title": m(if judged { "boostRocHeld" } else { "boostRocOwn" }, &[("class", classes[1].clone())]),
            "xTitle": m("boostFalse", &[("class", classes[0].clone())]),
            "yTitle": m("boostCaught", &[("class", classes[1].clone())]),
            "series": [
                { "name": p("boostModelLine"), "xs": along(0), "ys": along(1) },
                { "name": p("boostGuessLine"), "xs": [0.0, 1.0], "ys": [0.0, 1.0], "dashed": true },
            ],
            "marks": [],
            "fitY": true,
            "key": p("boostRocKey"),
        }));
    }

    let (plain, details) = boosting_story(&meta, &value);
    let mut words =
        vec![("boostTrees", "glossaryBoostTrees"), ("boostRate", "glossaryBoostRate"), ("boostImportance", "glossaryBoostImportance")];
    words.push(if is_number { ("boostR2", "glossaryBoostR2") } else { ("boostLogLoss", "glossaryBoostLogLoss") });
    if judged {
        words.push(("boostGuessHead", "glossaryBoostGuess"));
        words.push(if is_number { ("boostShuffledRmse", "glossaryBoostShuffled") } else { ("boostShuffledLoss", "glossaryBoostShuffled") });
    }
    if k == 2 {
        words.push(("boostArea", "glossaryBoostArea"));
    }
    words.push(("boostDependenceWord", "glossaryBoostDependence"));
    if !pairs.is_empty() {
        words.push(("boostPairShare", "glossaryBoostPair"));
    }
    let result = json!({
        "kind": "test",
        "command": "stat.predictive.gradient-boosting",
        "plain": plain,
        "details": details,
        "decimals": value_of(&meta["decimals"], 3.0),
        "tables": tables,
        "stressPlots": losses,
        "effects": bars,
        "plots": plots,
        "curves": curves,
        "readings": boosting_readings(&meta, &value),
        "glossary": glossary(&words),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
