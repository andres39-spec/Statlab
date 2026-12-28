//! Stat › Predictive Analytics › Automated model comparison (P12). The builder writes Show-code Python
//! that fits the same candidates as the Rust engine (statlab-engine's `model_comparison.rs`) on the same
//! folds from the same NumPy draws: the tree, the forest and the boosted trees by the very functions
//! their own commands' Show code has, each in a scope of its own, and the regressions by Gram and Schmidt
//! in pairs of doubles, since a thousand rows by sixty terms in exact fractions would take hours. Only
//! the candidates asked for are written. Also the engine's input, and the reader that turns its output
//! into a "test" result: the candidates' accuracy on rows held out, what tells them from guessing and
//! from the best, the one suggested, its predictions, and each fold's accuracy drawn.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{ColumnType, Worksheet};

use super::basic_tests::{default_event, glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::gradient_boosting::{self, Categories, MOST_CLASSES, MOST_LEVELS, categories, or_none, python_list};
use super::{Built, Natural, PythonScript, decision_tree, finite, json_text, json_texts, random_forest, values_of};
use crate::views::plain::gradient_boosting::value_of;
use crate::views::plain::model_comparison::{Study, comparison_readings, comparison_story, likeliest};

/// The candidates besides guessing, from the simplest, as the settings and the engine name them.
pub const CANDIDATES: [&str; 6] = ["linear", "interactions", "quadratic", "tree", "forest", "boosting"];
const CURVE_POINTS: usize = 200;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct ComparisonSettings {
    pub response: usize,
    /// Whether a response in numbers names classes; one in text always does.
    pub classes: bool,
    /// The class whose chance is drawn when there are two; none for the default.
    pub event: Option<String>,
    pub continuous: Vec<usize>,
    pub categorical: Vec<usize>,
    /// Rows of one group are held out together.
    pub groups: Option<usize>,
    pub candidates: Vec<String>,
    /// "loss" or "wrong"; a number is always ranked by its error.
    pub measure: String,
    pub folds: usize,
    pub alpha: f64,
    pub seed: u64,
}

// ---- The Python ---------------------------------------------------------------------------------

const HEADER: &str = r#"# Automated model comparison, as computed by StatLab (https://statlab.cc).
# Needs NumPy, whose generator deals the folds and draws the samples, and SciPy. Forests and boosted
# trees for every fold take Python minutes; StatLab grows the same ones in seconds.
import math

import numpy as np
from scipy import optimize, sparse, special

"#;

/// The rows, the response and the folds.
const ROWS: &str = r#"
P, K = len(predictors), len(classes)
given = max(len(answers), *(len(x["values"]) for x in predictors))
known = [[i < len(x["values"]) and x["values"][i] is not None for x in predictors] for i in range(given)]
answers = answers + [None] * (given - len(answers))
used = [i for i in range(given) if answers[i] is not None and any(known[i]) and (groups is None or groups[i] is not None)]
left_out, gaps = sum(v is not None for v in answers) - len(used), 0
if set(candidates) & {"linear", "interactions", "quadratic"}:
    # A regression needs every predictor, and every candidate is judged on the same rows.
    gaps = sum(not all(known[i]) for i in used)
    used = [i for i in used if all(known[i])]
n = len(used)
if n < 10 and gaps:
    raise ValueError(f"There are too few rows with every predictor, which a regression needs: 10 or more are needed, and there are {n}. Leave the regressions out, or the predictors with gaps.")
if n < 10:
    raise ValueError(f"There are too few rows with a response and a predictor: 10 or more are needed, and there are {n}.")
open_rows = [i for i in range(given) if answers[i] is None and any(known[i])]
predicted_of, open_rows = len(open_rows), open_rows[:1000]
every = used + open_rows
# Each predictor by row: numbers with NaN where missing, or levels with their count for a missing one.
LEVELS = [x["levels"] for x in predictors]
X = [np.array([x["values"][i] if known[i][j] else x["levels"] or math.nan for i in every], float) for j, x in enumerate(predictors)]
if any(np.nanmax(abs(x), initial=0) > 1e300 for x in X):
    raise ValueError("Values past 1e300 in size cannot be used.")
if any(not any(known[i][j] for i in used) for j in range(P)):
    raise ValueError("A predictor has no values in the rows with a response.")
if all(np.array_equal(x[:n], np.full(n, x[0]), equal_nan=True) for x in X):
    raise ValueError("No predictor changes from row to row, so none can tell anything.")

# The response: a number's departure from its first value, in units of a power of two near the largest.
centre, power, counts, weight, prior = 0.0, 0, [], np.ones(len(every)), "data"
raw = [answers[i] for i in used]
if K:
    y = np.array(raw + [0] * len(open_rows))
    counts = np.bincount(y[:n], minlength=K).tolist()
    if min(counts) < 2:
        raise ValueError("Every class needs at least 2 rows with a response and the predictors.")
else:
    if max(map(abs, raw)) > 1e300:
        raise ValueError("Values past 1e300 in size cannot be used.")
    centre = float(raw[0])
    y = np.array([v - centre for v in raw] + [0.0] * len(open_rows))
    if not y.any():
        raise ValueError("Every value of the response is the same, so there is nothing to predict.")
    power = math.frexp(np.abs(y).max())[1] - 1
    y = np.ldexp(y, -power)
group = None if groups is None else np.unique([groups[i] for i in used], return_inverse=True)[1]
units = n if group is None else int(group.max()) + 1
if units < folds:
    raise ValueError(f"There are {units} {'rows' if group is None else 'groups'}, too few for {folds} folds.")


"#;

const GUESS: &str = r#"
# The folds, the same for every candidate.
rng = np.random.default_rng(seed)
fold = deal(folds)
rows, parts = np.arange(n), [np.flatnonzero(fold == k) for k in range(folds)]
found = []
# A regression has no answer for a level only the rows held out have: when the rows of such levels are few,
# they judge no model, and every model is still judged on the same rows.
unseen, spare = [], np.zeros(n, bool)
for j in range(P):
    there = np.unique(X[j][:n])
    if LEVELS[j] and len(there) > 1 and set(candidates) & {"linear", "interactions", "quadratic"}:
        for level in there:
            its = X[j][:n] == level
            if len(set(fold[its])) == 1:
                unseen.append({"predictor": j, "level": int(level), "rows": int(its.sum())})
                spare |= its
aside = bool(spare.any() and 10 * spare.sum() <= n and all((~spare[part]).sum() > 1 for part in parts)
             and (group is None or len(set(group[~spare])) > 1))
judging = rows[~spare] if aside else rows
judged_parts = [part[~spare[part]] if aside else part for part in parts]
# Rows whose predictors are all another's: parts of one batch look so, and should then be kept together.
repeats = 0
if group is None and not all(LEVELS):
    _, which, times = np.unique(np.nan_to_num(np.column_stack([x[:n] for x in X]), nan=-math.inf) + 0.0, axis=0, return_inverse=True, return_counts=True)
    repeats = int((times[which.ravel()] > 1).sum())


def candidate(kind, **more):
    """A candidate: what it says of each row from the model that did not learn from the row's fold
    ("held"), and from the model of all the rows ("own"); a number, or each class's chance. An answer within
    rounding of the row's own number is that number, so that exact models are not ranked on rounding."""
    if not K and more.get("held") is not None:
        for answer in (more["held"], more["own"]):
            exact = np.abs(answer[:n, 0] - y[:n]) <= 5e-14
            answer[:n, 0][exact] = y[:n][exact]
    found.append({"kind": kind, "status": "ok", "same": None, "failed": [], "size": None, "held": None, "own": None, **more})
    return found[-1]


# ---- Guessing: the mean, or each class's share, of the rows learned from ----

def guess(learned):
    return np.bincount(y[learned], minlength=K) / len(learned) if K else np.array([math.fsum(y[learned]) / len(learned)])


candidate("guess", held=np.array([guess(rows[fold != k]) for k in range(folds)])[fold], own=np.tile(guess(rows), (len(every), 1)))
"#;

const REGRESSION: &str = r#"

# ---- The regressions ----
# A column is a pair of doubles, the value rounded and what was lost, about 32 digits together, so that
# predictors far from 0 and nearly dependent ones lose none that matter.

def two_sum(a, b):
    s = a + b
    t = s - a
    return s, (a - (s - t)) + (b - t)


def two_product(a, b):
    """a b and what its rounding lost (Dekker)."""
    s, c, d = a * b, 134217729.0 * a, 134217729.0 * b
    ah, bh = c - (c - a), d - (d - b)
    al, bl = a - ah, b - bh
    return s, ((ah * bh - s) + ah * bl + al * bh) + al * bl


def dot(u, v, learned):
    (a, al), (b, bl) = ((x[0][learned], x[1][learned]) for x in (u, v))
    s, e = two_product(a, b)
    return math.fsum(np.concatenate([s, e, a * bl, al * b]).tolist())


def less(u, share, v):
    """u - share v."""
    s, e = two_product(np.full(len(v[0]), -share), v[0])
    s, t = two_sum(u[0], s)
    return two_sum(s, t + e - share * v[1] + u[1])


class Failed(Exception):
    pass


# The predictors as columns: a number in units of a power of two, and a 0 or 1 for each level but the first
# of a category, of those the rows learned from have.
numbers, categories, complete = [], [], np.ones(len(every), bool)
for x, levels in zip(X, LEVELS):
    if levels:
        there = np.unique(x[:n])
        complete &= np.isin(x, there)
        if len(there) > 1:
            categories.append((x, [(np.where(np.isin(x, there), x == level, math.nan).astype(float), np.zeros(len(x))) for level in there[1:]]))
    else:
        complete &= ~np.isnan(x)
        numbers.append([(np.ldexp(x, -math.frexp(np.nanmax(abs(x[:n]), initial=0) or 1)[1]), np.zeros(len(x)))])
effects = numbers + [columns for _, columns in categories]


def design(kind):
    """The constant, each predictor, every pair's products and the numbers' squares, each exact."""
    out = [(np.ones(len(every)), np.zeros(len(every)))] + [column for columns in effects for column in columns]
    pairs = [(a, b) for a in range(len(effects)) for b in range(a + 1, len(effects))] if kind != "linear" else []
    pairs += [(a, a) for a in range(len(numbers))] if kind == "quadratic" else []
    return out + [two_product(u[0], v[0]) for a, b in pairs for u in effects[a] for v in effects[b]]


def orthogonal(columns, learned):
    """The columns that do not depend on those before them, each made orthogonal to them over the rows
    learned from (Gram and Schmidt, twice), with its sum of squares there."""
    out = []
    for column in columns:
        if len(out) >= len(learned):
            break
        whole = None
        for _ in range(2):
            for q, size in out:
                column = less(column, dot(column, q, learned) / size, q)
                if whole is None:
                    whole = dot(column, column, learned)  # about its mean
        size = dot(column, column, learned)
        if size > 0 and (not out or size > 1e-18 * whole):
            out.append((column, size))
    return out


def least_squares(q, learned):
    if len(q) + 1 > len(learned):
        raise Failed("rows")
    fits = np.zeros(len(every))
    for _ in range(2):
        rest = (y - fits, np.zeros(len(every)))
        for column, size in q:
            fits = fits + dot(rest, column, learned) / size * column[0]
    return fits[:, None]


def logistic(q, learned):
    """Every row's chances by nominal logistic regression against the first class (with two classes,
    binary logistic regression), by Newton's method, each step halved while it lowers the likelihood."""
    Q = np.column_stack([column[0] / math.sqrt(size / len(learned)) for column, size in q])
    A, own = Q[learned], np.eye(K)[y[learned]]
    s = A.shape[1]
    # A direction of the coefficients that lowers no row's chance and raises one's: none is best then.
    apart = []
    for k in range(K):
        for other in (o for o in range(K) if o != k):
            line = np.zeros((int(own[:, k].sum()), K, s))
            line[:, k] += A[own[:, k] == 1]
            line[:, other] -= A[own[:, k] == 1]
            apart.append(line[:, 1:].reshape(len(line), -1))
    apart = sparse.csr_matrix(np.vstack(apart))
    r, size = apart.shape
    direction = optimize.linprog(
        np.concatenate([np.zeros(size), -np.ones(r)]), A_ub=sparse.hstack([-apart, sparse.identity(r)]), b_ub=np.zeros(r),
        bounds=[(None, None)] * size + [(0, 1)] * r, method="highs",
    )
    if -direction.fun > 0.5:
        raise Failed("separated")

    def log_chances(b, at):
        scores = np.column_stack([np.zeros(len(at)), at @ b.reshape(K - 1, s).T])
        return scores - special.logsumexp(scores, axis=1, keepdims=True)

    b = np.zeros(size)
    b[::s] = np.log(own.sum(0)[1:] / own.sum(0)[0])
    now, last = log_chances(b, A), math.inf
    likelihood = math.fsum(now[own == 1].tolist())
    for _ in range(600):
        pi = np.exp(now)
        rest = np.column_stack([np.delete(pi, k, axis=1).sum(axis=1) for k in range(K)])
        pull = (own * rest - (1 - own) * pi)[:, 1:]
        gradient = np.array([math.fsum((pull[:, k] * A[:, j]).tolist()) for k in range(K - 1) for j in range(s)])
        bend = -pi[:, 1:, None] * pi[:, None, 1:]
        bend[:, np.arange(K - 1), np.arange(K - 1)] = (pi * rest)[:, 1:]
        information = np.einsum("ia,ikl,ib->kalb", A, bend, A, optimize=True).reshape(size, size)
        step = np.linalg.solve(information, gradient)
        moved = float(abs(A @ step.reshape(K - 1, s).T).max())
        if moved < 1e-7 and moved >= 0.25 * last:
            return np.exp(log_chances(b, Q))
        last, share = moved, 1.0
        while True:
            then = log_chances(b + share * step, A)
            value = math.fsum(then[own == 1].tolist())
            if value >= likelihood - 1e-12 * abs(likelihood):
                break
            share /= 2
            if share < 1e-18:
                raise Failed("settle")
        b, now, likelihood = b + share * step, then, value
    raise Failed("settle")


def regress(columns, learned, asked):
    """How many coefficients the regression keeps and every row's answer, learned from some rows."""
    if any(np.setdiff1d(x[asked], x[learned]).size for x, _ in categories):
        raise Failed("level")
    if K and len(np.unique(y[learned])) < K:
        raise Failed("class")
    q = orthogonal(columns, learned)
    if len(q) == 1:
        raise Failed("flat")
    return len(q), (logistic if K else least_squares)(q, learned)


for kind in (kind for kind in ("linear", "interactions", "quadratic") if kind in candidates):
    if not effects:
        candidate(kind, status="failed", failed=[{"why": "flat", "folds": 0}])
        continue
    widths = [len(columns) for columns in effects]
    wide = 1 + sum(widths) + (sum(widths) ** 2 - sum(w * w for w in widths)) // 2 * (kind != "linear") + len(numbers) * (kind == "quadratic")
    if wide > 300:
        candidate(kind, status="columns", size=wide)
        continue
    columns = design(kind)
    try:
        size, own = regress(columns, rows, rows)
    except Failed as why:
        candidate(kind, status="failed", failed=[{"why": str(why), "folds": 0}])
        continue
    same = next((c["kind"] for c in found[1:] if c["status"] == "ok" and c["size"] == size), None)
    if same:
        candidate(kind, status="same", same=same, size=size)  # it adds no coefficient to a simpler one
        continue
    own[~complete] = math.nan
    held, failed = np.zeros((n, max(K, 1))), {}
    for k, part in enumerate(judged_parts):
        try:
            held[part] = regress(columns, rows[fold != k], part)[1][part]
        except Failed as why:
            failed[str(why)] = failed.get(str(why), 0) + 1
    candidate(kind, status="failed" if failed else "ok", failed=[{"why": why, "folds": count} for why, count in failed.items()], size=size, held=held, own=own)
"#;

const TREE_OPEN: &str = r#"

# ---- The decision tree ----

def tree_tools():
    """Decision tree's own code, at its defaults."""
    TIE, min_split, min_leaf, max_depth, p = 1e-10, 10, 3, None, P
    columns = [np.where(x == levels, -1, x).astype(int) if levels else x for x, levels in zip(X, LEVELS)]  # -1 is missing

"#;

const TREE_CLOSE: &str = r#"
    return Tree


Tree, grown = tree_tools(), {}


def without(*out):
    """The tree grown without some folds, with its nested smaller ones."""
    key = tuple(sorted(set(out)))
    if key not in grown:
        grown[key] = Tree(np.flatnonzero(~np.isin(fold, key)))
        grown[key].prune()
    return grown[key]


def planted(*out):
    """The tree Decision tree keeps on the rows of the other folds, its size chosen among them by the
    one-standard-error rule: its leaves, and every row's answer."""
    tree = without(*out)
    steps = [step for step in tree.steps if step[1] <= 200]
    prices, judged = [step[0] for step in steps], rows[~np.isin(fold, out)]
    between = [math.sqrt(a / tree.weight * (b / tree.weight)) * (1 + 1e-9) for a, b in zip(prices, prices[1:])] + [math.inf]
    losses = np.empty((len(steps), n))
    for u in (u for u in range(folds) if u not in out):
        other = without(u, *out)
        ends = other.ends(parts[u], [price * other.weight for price in between])
        values = np.array([node["value"] for node in other.nodes])[ends]
        losses[:, parts[u]] = values != y[parts[u]] if K else (y[parts[u]] - values) ** 2
    losses = losses[:, judged]
    errors = [math.fsum(line) / len(judged) for line in losses]
    # A group's rows vary together: their departures add up before they are squared.
    off = [line - e if group is None else np.bincount(group[judged], weights=line - e) for line, e in zip(losses, errors)]
    ses = [math.sqrt(math.fsum(line ** 2)) / len(judged) for line in off]
    chosen = len(steps) - 1
    if K or errors[-1] > 0:
        whole = 1.0 if K else errors[-1]
        slack = 1e-12 * max(errors[-1] / whole, 1e-3) * whole
        best = max(i for i, e in enumerate(errors) if e <= min(errors) + slack)
        chosen = max(i for i, e in enumerate(errors) if e <= errors[best] + ses[best] + slack)
    ends = tree.ends(np.arange(len(every)), [prices[chosen]])[0]
    return steps[chosen][1], np.array([tree.shares(k) if K else [tree.nodes[k]["value"]] for k in ends])


held = np.zeros((n, max(K, 1)))
for k, part in enumerate(parts):
    held[part] = planted(k)[1][part]
size, own = planted()
candidate("tree", held=held, own=own, size=size)
"#;

const FOREST_OPEN: &str = r#"

# ---- The random forest ----

def forest_tools(columns):
    """Random forest's own code, at its defaults."""
    wanted, p, TIE = bool(classes), P, 1e-10
    K = len(classes) or 1
    tries, min_leaf = (max(math.isqrt(p), 1), 1) if wanted else (max(p // 3, 1), 5)
    category = [levels > 0 for levels in LEVELS]
    X = [np.where(x == levels, math.nan, x) if levels else x for x, levels in zip(columns, LEVELS)]

"#;

const FOREST_CLOSE: &str = r#"
    def forest(learned, asked, draws, trades=False):
        """The mean of 300 trees' answers for some rows."""
        out = np.zeros((len(asked), K))
        for _ in range(300):
            counts = sample(learned, draws)
            tree = grow(learned, counts, draws)
            out += answers(tree, [x[asked] for x in X], len(asked))
            if trades:
                # The command trades each predictor's values among the rows left out: the draws alone.
                for _ in {node["predictor"] for node in tree if "question" in node}:
                    draws.permutation(int((counts == 0).sum()))
        return out / 300
    return forest


forest = forest_tools(X)
held = np.zeros((n, max(K, 1)))
for k, part in enumerate(parts):
    held[part] = forest(rows[fold != k], part, np.random.default_rng([seed, 2 + k]))
candidate("forest", held=held, own=forest(rows, np.arange(len(every)), np.random.default_rng([seed, 1]), True), size=300)
"#;

const BOOSTING_OPEN: &str = r#"

# ---- Gradient boosting ----

def boosting_tools():
    """Gradient boosting's own code, at its defaults."""
    limit, size, smallest_leaf, rate, sample, tries = "depth", 3, 5, 0.1, 0.5, None
    scores_a_row = K if K > 2 else 1

"#;

const BOOSTING_CLOSE: &str = r#"
    return fit, predict, of_rows, best_round, chances


fit, predict, of_rows, best_round, chances = boosting_tools()
trees, models, held_curve, others = 300, [], np.zeros(301), np.zeros((folds, 301))
for k, part in enumerate(parts):
    model, (curve,) = fit(rows[fold != k], trees, (part,))
    models.append(model)
    held_curve = held_curve + curve
# The rounds each fold is judged with are chosen without it, by the other folds' losses under models that
# saw neither them nor it.
for v in range(1, folds):
    for u in range(v):
        _, (a, b) = fit(rows[(fold != u) & (fold != v)], trees, (parts[u], parts[v]))
        others[v] += a
        others[u] += b
held = np.zeros((n, K if K > 2 else 1))
for k, part in enumerate(parts):
    held[part] = predict(models[k], best_round(others[k]), of_rows(part), len(part))
    for _ in range(10 * P):
        rng.permutation(len(part))  # the draws behind the command's importances
rounds = best_round(held_curve)
model, _ = fit(rows, rounds)
own = predict(model, rounds, of_rows(np.arange(len(every))), len(every))
candidate("boosting", held=chances(held) if K else held, own=chances(own) if K else own, size=rounds)
"#;

const JUDGE: &str = r#"

# ---- The comparison ----

def largest(shares):
    """The likeliest class, the first of those as likely."""
    return np.argmax(shares >= shares.max(axis=1, keepdims=True) - 1e-9, axis=1)


def named(c, answer):
    """The class a candidate names at some of its answers; guessing the commonest of all the rows judged, whose rarer
    one in each fold would else count against it whenever the classes are nearly even."""
    if found[c]["kind"] == "guess":
        return np.full(len(answer), np.argmax(np.bincount(y[judging], minlength=K)))
    return largest(answer)


def loss(c):
    """Each row's loss: its squared error, minus the logarithm of its class's chance (at least 1/(2n)), or 1
    when another class is named; 0 where the row does not judge."""
    out, answer = np.zeros(n), found[c]["held"][judging]
    if not K:
        out[judging] = (y[judging] - answer[:, 0]) ** 2
    elif measure == "wrong":
        out[judging] = named(c, answer) != y[judging]
    else:
        out[judging] = -np.log(np.maximum(answer[np.arange(len(judging)), y[judging]], 0.5 / len(judging)))
    return out


def roc(answer, at):
    """The shares of the first and of the second class given at least each chance, from the highest
    down, and the area under them; chances within rounding of one another count as one."""
    score, truth = answer[at, 1].copy(), y[at]
    order = np.argsort(score, kind="stable")
    for a, b in zip(order, order[1:]):
        if score[b] - score[a] <= 1e-12:
            score[b] = score[a]
    cuts = np.unique(score)[::-1]
    caught = [0] + [int((truth[score >= c] == 1).sum()) for c in cuts]
    false = [0] + [int((truth[score >= c] == 0).sum()) for c in cuts]
    twice = sum((b - a) * (c + d) for a, b, c, d in zip(false, false[1:], caught, caught[1:]))
    ones = int(truth.sum())
    zeros = len(at) - ones
    each = -(-len(caught) // 500)
    return twice / 2 / (ones * zeros) if ones * zeros else None, [[false[i] / zeros, caught[i] / ones] for i in range(len(caught)) if i % each == 0 or i + 1 == len(caught)] if ones * zeros else None


def accuracy(c, every, at):
    n, answer, own = len(at), every[at], y[at]
    if not K:
        off = own - answer[:, 0]
        about = own - math.fsum(own) / n
        sse, sst = math.fsum(off ** 2), math.fsum((about - math.fsum(about) / n) ** 2)
        return {"r2": 1 - sse / sst, "rmse": math.ldexp(math.sqrt(sse / n), power), "mae": math.ldexp(math.fsum(abs(off)) / n, power)}
    wrong = int((named(c, answer) != own).sum())
    logs = -np.log(np.maximum(answer[np.arange(n), own], 0.5 / n))
    return {"wrong": wrong, "error": wrong / n, "logLoss": math.fsum(logs) / n, "auc": roc(every, at)[0] if K == 2 else None}


def differ(first, second, at, beats):
    """The paired t test of two candidates' losses over the rows that judge, or over whole groups, whose rows'
    departures from the mean are added up before they are squared: two-sided, with Nadeau and Bengio's
    (2003) correction for models that learned from nearly the same rows; or one-sided and without it,
    whether the first is better."""
    room = 1e-12 * (1 + first + second) if K else 1e-12 * (first + second) + 1e-13 * np.sqrt(np.maximum(first, second))
    d = np.where(abs(first - second) > room, first - second, 0.0)
    n, mean = len(at), math.fsum(d[at]) / len(at)
    if group is None:
        off, apart = d[at] - mean, np.count_nonzero(d[at])
    else:
        its = [at[group[at] == g] for g in np.unique(group[at])]
        off, apart = np.array([math.fsum(d[i] - mean) for i in its]), sum(bool(d[i].any()) for i in its)
    m, here = len(off), len(set(fold[at]))
    se = math.sqrt((1 if beats else 1 + here / (folds - 1)) * (m / (m - 1)) * math.fsum(off ** 2)) / n
    se = se if se > 1e-14 * abs(mean) else 0.0
    t = mean / se if se > 0 else None
    p = float(special.betainc((m - 1) / 2, 0.5, (m - 1) / (m - 1 + t * t))) if t is not None else float(mean == 0)
    # What the rows that differ could say at most, all of them on one side.
    floor = 0.5 ** min(apart, 1000)
    if beats:
        p = max(p / 2, floor) if mean < 0 else 1 - p / 2
    else:
        p = max(p, min(2 * floor, 1.0))
    return {"mean": mean, "se": se, "t": t, "p": p, "better": sum(math.fsum(d[at[fold[at] == k]]) < 0 for k in range(folds))}


def against(other, at, beats):
    """Every candidate's test against one, with Holm's adjusted p-values."""
    out = [differ(losses[c], losses[other], at, beats) if c != other and c in judged else None for c in range(len(found))]
    order, most = sorted((c for c in range(len(found)) if out[c]), key=lambda c: out[c]["p"]), 0.0
    for place, c in enumerate(order):
        most = max(most, min((len(order) - place) * out[c]["p"], 1.0))
        out[c]["adjusted"] = most
    return out


def verdict(at):
    """What some rows say: the best candidate, the simplest of those alike; the tests against it and against
    guessing; and the one suggested once a model beats guessing, the simplest that does and is not told
    from the best, or the best itself."""
    total = {c: math.fsum(losses[c][at]) for c in judged}
    best = next(c for c in judged if total[c] <= min(total.values()) * (1 + 1e-12))
    of_best, of_guess = against(best, at, False), against(0, at, True)
    # Nor by the bound on the logarithm alone: with its chances as they are it must do better too.
    beats = [bool(d and d["adjusted"] < alpha and (measure == "wrong" or not capped[c] or capped[c]["loss"] < total[0] / len(at))) for c, d in enumerate(of_guess)]
    told = [bool(d and d["adjusted"] < alpha) for d in of_best]
    suggested = next(c for c in judged if c == best or (beats[c] and not told[c])) if any(beats) else None
    return total, best, of_best, of_guess, beats, told, suggested


judged = [c for c, one in enumerate(found) if one["status"] == "ok"]
# The rows whose class a formula all but ruled out, and its log loss with those chances as they are.
capped = [None] * len(found)
for c in judged:
    if K and found[c]["kind"] in ("linear", "interactions", "quadratic", "boosting"):
        chance = found[c]["held"][judging, y[judging]]
        if (chance < 0.5 / len(judging)).any():
            capped[c] = {"rows": int((chance < 0.5 / len(judging)).sum()), "loss": -math.fsum(np.log(np.maximum(chance, np.finfo(float).tiny))) / len(judging)}
losses = {c: loss(c) for c in judged}
total, best, of_best, of_guess, beats, told, suggested = verdict(judging)
order = [best] + sorted((c for c in judged if c != best), key=lambda c: total[c])
# When no model's chances beat guessing's: the one this rule suggests by the classes they name, if any.
by_class = None
if K and measure != "wrong" and suggested is None:
    kept, measure = losses, "wrong"
    losses = {c: loss(c) for c in judged}
    by_class, losses, measure = verdict(judging)[-1], kept, "loss"
# The choice judged itself: each fold by the candidate this very rule suggests on the others.
picks = [verdict(judging[fold[judging] != v])[-1] or 0 for v in range(folds)]
as_loss = float if K else (lambda v: math.ldexp(math.sqrt(v), power))
square = 1.0 if K else math.ldexp(1.0, power)
for d in of_best + of_guess:
    if d:
        d.update(mean=d["mean"] * square * square, se=d["se"] * square * square)

shown = suggested if suggested is not None else next((c for c in order if c), None)
drawn = None
if shown is not None:
    held = found[shown]["held"]
    if K:
        put, own = largest(held[judging]), y[judging]
        drawn = {"of": shown, "table": [[int(((own == a) & (put == b)).sum()) for b in range(K)] for a in range(K)], "roc": roc(held, judging)[1] if K == 2 else None}
    else:
        each = -(-len(judging) // 2000)
        drawn = {"of": shown, "every": each, "at": [[used[i], raw[i], centre + math.ldexp(held[i, 0], power)] for i in judging[::each]]}


def told_of(c, i):
    """What a candidate says of a row with no response."""
    answer = found[c]["own"][i] if c is not None else [math.nan]
    return None if math.isnan(answer[0]) else answer.tolist() if K else centre + math.ldexp(answer[0], power)


"#;

const RESULT: &str = r#"
result = {
    "n": n, "leftOut": left_out, "gaps": gaps, "counts": counts, "judged": len(judging), "folds": [len(part) for part in judged_parts],
    "groups": None if group is None else units, "units": len(judging) if group is None else len(set(group[judging])),
    "unseen": {"aside": aside, "rows": int(spare.sum()), "of": unseen} if unseen else None, "repeats": repeats,
    "candidates": [{
        **{key: one[key] for key in ("kind", "status", "same", "failed", "size")},
        "own": accuracy(c, one["own"], rows) if c in judged else None, "held": accuracy(c, one["held"], judging) if c in judged else None,
        "folds": [as_loss(math.fsum(losses[c][part]) / len(part)) for part in judged_parts] if c in judged else None,
        "loss": as_loss(total[c] / len(judging)) if c in judged else None,
        "best": of_best[c], "guess": of_guess[c], "beats": beats[c] if c in judged else None, "told": told[c] if c in judged else None,
        "capped": capped[c],
    } for c, one in enumerate(found)],
    "order": order, "best": best, "suggested": suggested,
    "byClass": by_class,
    "picked": {"loss": as_loss(math.fsum(losses[c][i] for part, c in zip(judged_parts, picks) for i in part) / len(judging)), "picks": [picks.count(c) for c in range(len(found))]},
    "drawn": drawn, "predictedOf": predicted_of,
    "predicted": [{"row": i, "suggested": told_of(suggested, n + k), "best": told_of(best, n + k), "beyond": beyond(n + k)} for k, i in enumerate(open_rows)],
}
print(f"{len(judging)} rows in {folds} folds; the {'share wrong' if measure == 'wrong' else 'log loss' if K else 'root mean squared error'} on rows held out:")
for c in order + [c for c in range(len(found)) if c not in judged]:
    one = result["candidates"][c]
    note = "  suggested" * (c == suggested) + "  best" * (c == best)
    print(f"{one['kind']:>13}  {one['loss']:.6g}{note}" if one["loss"] is not None else f"{one['kind']:>13}  {one['status']}: {one['same'] or one['failed'] or one['size']}")
for row in result["predicted"]:
    print(f"Row {row['row'] + 1}: {row['suggested'] if suggested is not None else row['best']}")
"#;

/// The functions of another command's Show code from one line up to another, set in by some spaces.
fn piece(code: &str, from: &str, to: &str, spaces: usize) -> String {
    let start = code.find(from).expect("the first line of the piece");
    let end = start + code[start..].find(to).expect("the line after the piece");
    let pad = " ".repeat(spaces);
    let lines = code[start..end].trim_end().lines();
    lines.map(|line| if line.is_empty() { "\n".to_owned() } else { format!("{pad}{line}\n") }).collect()
}

/// The program after its data: the parts of the candidates asked for.
fn program(on: &dyn Fn(&str) -> bool) -> String {
    let (tree, forest, boosting) = (decision_tree::CODE, random_forest::CODE, gradient_boosting::CODE);
    let mut code = ROWS.to_owned();
    code.push_str(&piece(boosting, "def deal(count):", "def hold_out(", 0));
    code.push('\n');
    code.push_str(GUESS);
    if CANDIDATES[..3].iter().any(|kind| on(kind)) {
        code.push_str(REGRESSION);
    }
    if on("tree") {
        code.push_str(TREE_OPEN);
        code.push_str(&piece(tree, "def class_weights(counts):", "row_weight = ", 4));
        code.push('\n');
        code.push_str(&piece(tree, "def missing(j, rows):", "def renumbered(", 4));
        code.push_str(TREE_CLOSE);
    }
    if on("forest") {
        code.push_str(FOREST_OPEN);
        code.push_str(&piece(forest, "def class_weights(rows):", "weights = class_weights", 4));
        code.push('\n');
        code.push_str(&piece(forest, "def node_of(", "def largest(", 4));
        code.push_str(FOREST_CLOSE);
    }
    if on("boosting") {
        code.push_str(BOOSTING_OPEN);
        code.push_str(&piece(boosting, "def chances(f):", "# ---- The rows that judge", 4));
        code.push_str(BOOSTING_CLOSE);
    }
    code.push_str(JUDGE);
    code.push_str(&piece(boosting, "def beyond(i):", "result = {", 0));
    code.push('\n');
    code.push_str(RESULT);
    code
}

/// The run of a model comparison: its Python, its meta and the engine's input.
pub fn model_comparison_script(
    worksheet: &Worksheet,
    settings: &ComparisonSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let chosen: Vec<usize> = settings.continuous.iter().chain(&settings.categorical).copied().collect();
    let rows = chosen.iter().chain([&settings.response]).map(|&c| values_of(worksheet, c).len()).max().unwrap_or(0);
    let is_number = !settings.classes && worksheet.columns.get(settings.response).is_none_or(|column| column.kind == ColumnType::Numeric);

    // The response: numbers, or classes with the event second when there are two.
    let mut classes = Categories { codes: Vec::new(), names: Vec::new() };
    let mut numbers: Vec<Option<f64>> = Vec::new();
    if is_number {
        let values = values_of(worksheet, settings.response);
        numbers = (0..rows).map(|i| values.get(i).and_then(finite)).collect();
        if numbers.iter().all(Option::is_none) {
            return Err("The response has no numbers: choose Classes if it is a category.".to_owned());
        }
    } else {
        classes =
            categories(worksheet, settings.response, rows, regional, natural).ok_or("The response column is not in the worksheet.")?;
        if !(2..=MOST_CLASSES).contains(&classes.names.len()) {
            return Err(format!("The response has {} classes: automated model comparison takes 2 to {MOST_CLASSES}.", classes.names.len()));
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
    }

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
        let levels = of.names.len().max(1);
        python.push_str(&format!(
            "    # Its levels, by their place: {}.\n    {{\"name\": {}, \"levels\": {levels}, \"values\": {}}},\n",
            of.names.iter().map(|level| json_text(level)).collect::<Vec<_>>().join(", "),
            json_text(&name),
            python_list(of.codes.iter().map(|code| or_none(*code, |k| k.to_string())), "    ")
        ));
        input_predictors.push(json!({ "codes": of.codes, "levels": levels }));
        names.push(json!({ "name": name, "levels": of.names }));
    }
    let groups = settings
        .groups
        .map(|column| categories(worksheet, column, rows, regional, natural).ok_or("The group column is not in the worksheet."))
        .transpose()?;
    let on = |kind: &str| settings.candidates.iter().any(|other| other == kind);
    let candidates: Vec<String> = CANDIDATES.iter().filter(|kind| on(kind)).map(|kind| (*kind).to_owned()).collect();
    // A number is ranked by its error, whatever the settings keep for classes.
    let measure = if is_number { "loss" } else { settings.measure.as_str() };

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
    code.push_str(&format!(
        "# The models compared with guessing; what ranks them (\"loss\": the squared error or the log loss, or \"wrong\":\n\
         # the share misclassified); the folds; the level at which two are told apart; and the seed of every draw.\n\
         candidates = {}\nmeasure, folds, alpha, seed = {}, {}, {}, {}\n",
        json_texts(&candidates),
        json_text(measure),
        settings.folds,
        js::number_to_string(settings.alpha),
        settings.seed,
    ));
    code.push_str(&program(&on));

    let mut input = json!({
        "predictors": input_predictors,
        "groups": groups.as_ref().map(|of| &of.codes),
        "candidates": candidates,
        "measure": measure,
        "folds": settings.folds,
        "alpha": settings.alpha,
        "seed": settings.seed,
    });
    if is_number {
        input["numbers"] = json!(numbers);
    } else {
        input["classes"] = json!(classes.codes);
        input["classCount"] = json!(classes.names.len());
    }
    let meta = json!({
        "response": variable_name(worksheet, settings.response),
        "classes": classes.names,
        "predictors": names,
        "group": settings.groups.map(|column| variable_name(worksheet, column)),
        "decimals": if is_number { data_decimals(values_of(worksheet, settings.response)) } else { 3 },
        "measure": measure,
        "alpha": settings.alpha,
        "seed": settings.seed,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- The reader ---------------------------------------------------------------------------------

/// A reading of how a candidate failed: its cause and in how many folds.
fn why(study: &Study, c: usize) -> Value {
    let candidate = &study.candidates[c];
    match candidate["status"].as_str() {
        Some("same") => {
            let other = study.candidates.iter().position(|one| one["kind"] == candidate["same"]).unwrap_or(0);
            m("cmpWhySame", &[("other", study.name(other))])
        }
        Some("columns") => m("cmpWhyColumns", &[("n", num("count", &candidate["size"]))]),
        _ => {
            let causes = candidate["failed"].as_array().map_or(&[][..], Vec::as_slice);
            let said = causes.iter().map(|one| {
                let why = if one["why"] == json!("level") {
                    m("cmpWhyLevels", &[("levels", study.alone("cmpLevelOf"))])
                } else {
                    p(match one["why"].as_str() {
                        Some("separated") => "cmpWhySeparated",
                        Some("rows") => "cmpWhyRows",
                        Some("class") => "cmpWhyClass",
                        Some("flat") => "cmpWhyFlat",
                        _ => "cmpWhySettle",
                    })
                };
                match one["folds"].as_u64() {
                    Some(folds) if folds > 0 => {
                        m("cmpWhyFolds", &[("n", num("count", &json!(folds))), ("k", num("count", &json!(study.folds()))), ("why", why)])
                    }
                    _ => m("cmpWhyAll", &[("why", why)]),
                }
            });
            crate::views::plain::list(said.collect())
        }
    }
}

/// Automated model comparison's result, from the engine's output and the builder's meta.
pub fn read_model_comparison(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let study = Study::new(&meta, &value);
    let (classes, order) = (study.classes, study.order());
    let k = classes.len();
    let folds = value["folds"].as_array()?.len();
    if study.n < 1.0 || order.is_empty() || !study.judged(0) || study.best() >= study.candidates.len() {
        return None;
    }
    let is_number = study.is_number();
    let by_wrong = study.by_wrong();
    let response = meta["response"].clone();
    let count = |v: &Value| num("count", v);
    let row = |key: &str, cell: Value| vec![p(key), cell];
    let mut tables = Vec::new();

    // The comparison.
    let left_out = value["leftOut"].as_f64()? + value["gaps"].as_f64()?;
    let mut lines = vec![row("cmpResponse", m("testText", &[("text", response.clone())]))];
    lines.push(row(
        "cmpRows",
        if left_out > 0.0 {
            m("cmpRowsLeft", &[("n", count(&value["n"])), ("left", count(&json!(left_out)))])
        } else {
            m("cmpCount", &[("n", count(&value["n"]))])
        },
    ));
    if study.aside() > 0.0 {
        let left = ("left", count(&json!(study.aside())));
        lines.push(row("cmpJudged", m("cmpJudgedLess", &[("n", count(&json!(study.judging()))), left])));
    }
    lines.push(row("cmpFolds", m("cmpCount", &[("n", count(&json!(folds)))])));
    if !meta["group"].is_null() {
        lines.push(row("cmpGroups", m("cmpGroupsKept", &[("n", count(&value["groups"])), ("name", meta["group"].clone())])));
    }
    lines.push(row(
        "cmpMeasure",
        if is_number || by_wrong {
            p(if is_number { "cmpMeasureError" } else { "cmpMeasureWrong" })
        } else {
            m("cmpMeasureLossFrom", &[("floor", study.floor())])
        },
    ));
    lines.push(row("cmpAlpha", m("cmpAlphaP", &[("v", num("number", &meta["alpha"]))])));
    lines.push(row("cmpSeed", m("cmpCount", &[("n", count(&meta["seed"]))])));
    if order.len() > 2 {
        let picked = m(if by_wrong { "boostPercent" } else { "cmpValue" }, &[("v", study.picked())]);
        lines.push(row("cmpPicked", picked));
    }
    tables.push(table(p("cmpStudy"), &[(p("cmpSetting"), "text"), (p("cmpValueHead"), "text")], lines));

    // The ranking.
    let percent = |v: &Value| v.as_f64().map_or(Value::Null, |v| json!(100.0 * v));
    let verdict = |c: usize| {
        p(match (study.suggested() == Some(c), study.best() == c) {
            (true, true) => "cmpNoteBoth",
            (true, false) => "cmpNoteSuggested",
            (false, true) => "cmpNoteBest",
            _ if study.told(c) => "cmpNoteWorse",
            _ => "cmpNoteAlike",
        })
    };
    let mut heads = vec![(p("cmpModel"), "text"), (p("cmpNote"), "text")];
    if is_number {
        heads.extend([(p("cmpRmse"), "sig4"), (p("cmpR2"), "fixed2"), (p("cmpMae"), "sig4"), (p("cmpOwnRmse"), "sig4")]);
    } else {
        heads.extend([(p("cmpLogLoss"), "fixed4"), (p("cmpWrong"), "fixed2")]);
        if k == 2 {
            heads.push((p("cmpArea"), "fixed4"));
        }
        heads.extend([(p("cmpOwnLoss"), "fixed4"), (p("cmpOwnWrong"), "fixed2")]);
    }
    let lines = order
        .iter()
        .map(|&c| {
            let (held, own) = (&study.candidates[c]["held"], &study.candidates[c]["own"]);
            let mut line = vec![study.name(c), verdict(c)];
            if is_number {
                line.extend([held["rmse"].clone(), percent(&held["r2"]), held["mae"].clone(), own["rmse"].clone()]);
            } else {
                line.extend([held["logLoss"].clone(), percent(&held["error"])]);
                if k == 2 {
                    // Guessing gives every row the same chance, so it ranks none above another.
                    line.push(if c == 0 { Value::Null } else { held["auc"].clone() });
                }
                line.extend([own["logLoss"].clone(), percent(&own["error"])]);
            }
            line
        })
        .collect();
    tables.push(table(p("cmpRanking"), &heads, lines));

    // What the folds say.
    let of_folds =
        |c: usize| -> Vec<f64> { study.candidates[c]["folds"].as_array().into_iter().flatten().map(|v| value_of(v, f64::NAN)).collect() };
    let fold_format = if is_number {
        "sig4"
    } else if by_wrong {
        "fixed3"
    } else {
        "fixed4"
    };
    let guess = of_folds(0);
    let lines = order
        .iter()
        .map(|&c| {
            let (own, one) = (of_folds(c), &study.candidates[c]);
            let wins = own.iter().zip(&guess).filter(|(a, b)| a < b).count();
            vec![
                study.name(c),
                json!(own.iter().copied().fold(f64::INFINITY, f64::min)),
                json!(own.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
                if c == 0 { json!("–") } else { m("cmpOf", &[("k", count(&json!(wins))), ("n", count(&json!(folds)))]) },
                one["guess"]["adjusted"].clone(),
                one["best"]["adjusted"].clone(),
            ]
        })
        .collect();
    let heads = [
        (p("cmpModel"), "text"),
        (p("cmpLow"), fold_format),
        (p("cmpHigh"), fold_format),
        (p("cmpGuessWins"), "text"),
        (p("cmpGuessP"), "p"),
        (p("cmpBestP"), "p"),
    ];
    tables.push(table(p(if study.grouped() { "cmpTestsGroups" } else { "cmpTests" }), &heads, lines));

    // The models with no place.
    let unranked: Vec<usize> = (0..study.candidates.len()).filter(|&c| !study.judged(c)).collect();
    if !unranked.is_empty() {
        let lines = unranked.iter().map(|&c| vec![study.name(c), why(&study, c)]).collect();
        tables.push(table(p("cmpUnranked"), &[(p("cmpModel"), "text"), (p("cmpWhy"), "text")], lines));
    }

    // Where the one drawn put the rows of each class.
    let drawn = &value["drawn"];
    let shown = drawn["of"].as_u64().map(|c| c as usize).filter(|&c| c < study.candidates.len());
    if let (Some(c), false) = (shown, is_number) {
        let mut heads = vec![(p("cmpTrue"), "text")];
        heads.extend(classes.iter().map(|class| (m("cmpPutIn", &[("class", class.clone())]), "count")));
        heads.push((p("cmpPercentRight"), "fixed1"));
        let lines = classes
            .iter()
            .enumerate()
            .map(|(a, class)| {
                let line: Vec<f64> = (0..k).map(|b| value_of(&drawn["table"][a][b], 0.0)).collect();
                let all: f64 = line.iter().sum();
                let mut out = vec![class.clone()];
                out.extend(line.iter().map(|v| json!(v)));
                out.push(if all > 0.0 { json!(100.0 * line[a] / all) } else { Value::Null });
                out
            })
            .collect();
        tables.push(table(m("cmpConfusion", &[("name", study.name(c))]), &heads, lines));
    }

    // The rows without a response, by the one suggested and by the best.
    let predicted = value["predicted"].as_array()?;
    if !predicted.is_empty() {
        let suggested = study.suggested();
        let mut by = Vec::new();
        if let Some(c) = suggested {
            by.push(("suggested", m("cmpBySuggested", &[("name", study.name(c))])));
        }
        if suggested != Some(study.best()) {
            by.push(("best", m("cmpByBest", &[("name", study.name(study.best()))])));
        }
        // With two classes, the chance of the event; with more, that of the class each is put in.
        let chance = |key: &str| {
            let of = if k == 2 { classes[1].clone() } else { p("cmpChanceOwn") };
            (m(if key == "best" { "cmpChanceBest" } else { "cmpChanceSuggested" }, &[("class", of)]), "fixed1")
        };
        let mut heads = vec![(p("cmpRow"), "count")];
        for (key, head) in &by {
            if is_number {
                heads.push((head.clone(), "data"));
            } else {
                heads.extend([(head.clone(), "text"), chance(key)]);
            }
        }
        heads.push((p("cmpBeyond"), "text"));
        let lines = predicted
            .iter()
            .map(|one| {
                let mut line = vec![json!(value_of(&one["row"], 0.0) + 1.0)];
                for (key, _) in &by {
                    let fit = &one[*key];
                    if is_number {
                        line.push(fit.clone());
                    } else if fit.is_null() {
                        line.extend([json!("–"), Value::Null]);
                    } else {
                        let (class, most) = likeliest(fit);
                        line.extend([
                            classes[class.min(k - 1)].clone(),
                            json!(100.0 * if k == 2 { value_of(&fit[1], f64::NAN) } else { most }),
                        ]);
                    }
                }
                let outside: Vec<Value> =
                    one["beyond"].as_array().map_or(Vec::new(), |list| list.iter().map(|j| study.predictor(j)).collect());
                line.push(if outside.is_empty() {
                    p("cmpInside")
                } else {
                    m("cmpOutside", &[("names", crate::views::plain::list(outside))])
                });
                line
            })
            .collect();
        let all = value["predictedOf"].as_u64()? as usize;
        let caption = if all > predicted.len() {
            m("cmpPredictionsFirst", &[("shown", count(&json!(predicted.len()))), ("all", count(&json!(all)))])
        } else {
            p("cmpPredictions")
        };
        tables.push(table(caption, &heads, lines));
    }

    // Each fold's error, a dot a fold and the mean marked, from the simplest model to the last.
    let judged: Vec<usize> = (0..study.candidates.len()).filter(|&c| study.judged(c)).collect();
    let dots: Vec<Value> = judged
        .iter()
        .enumerate()
        .map(|(x, &c)| {
            let values = of_folds(c);
            let mean = values.iter().sum::<f64>() / folds as f64;
            json!({ "x": x, "N": folds, "mean": mean, "values": values })
        })
        .collect();
    let panels = json!([{
        "kind": "individual",
        "title": p("cmpFoldsTitle"),
        "xTitle": p("cmpModel"),
        "labels": [],
        "labelNames": judged.iter().map(|&c| study.name(c)).collect::<Vec<_>>(),
        "colors": [],
        "shared": true,
        "connect": false,
        "means": true,
        "fit": false,
        "panels": [{
            "yTitle": p(if is_number { "cmpFoldsRmse" } else if by_wrong { "cmpFoldsWrong" } else { "cmpFoldsLoss" }),
            "y": 0,
            "format": "sig4",
            "groups": dots,
        }],
        "key": p("cmpFoldsKey"),
    }]);

    // What happened against what was predicted, or the ROC curve.
    let mut curves = Vec::new();
    if let Some(c) = shown {
        let name = study.name(c);
        if let Some(at) = drawn["at"].as_array() {
            let marks: Vec<[f64; 2]> = at.iter().map(|one| [value_of(&one[2], f64::NAN), value_of(&one[1], f64::NAN)]).collect();
            let ends = || marks.iter().flatten().copied();
            let (low, high) = (ends().fold(f64::INFINITY, f64::min), ends().fold(f64::NEG_INFINITY, f64::max));
            if ends().all(f64::is_finite) {
                curves.push(json!({
                    "title": m("cmpFitsTitle", &[("name", name)]),
                    "xTitle": m("cmpPredicted", &[("name", response.clone())]),
                    "yTitle": m("testText", &[("text", response.clone())]),
                    "series": [{ "name": p("cmpSameLine"), "xs": [low, high], "ys": [low, high], "dashed": true }],
                    "marks": marks,
                    "fitY": true,
                    "key": p("cmpFitsKey"),
                }));
            }
        } else if let Some(points) = drawn["roc"].as_array() {
            let along = |of: usize| {
                let step = |i: usize| if points.len() <= CURVE_POINTS { i } else { i * (points.len() - 1) / (CURVE_POINTS - 1) };
                (0..points.len().min(CURVE_POINTS)).map(|i| points[step(i)][of].clone()).collect::<Vec<_>>()
            };
            curves.push(json!({
                "title": m("cmpRocTitle", &[("name", name), ("class", classes[1].clone())]),
                "xTitle": m("cmpFalse", &[("class", classes[0].clone())]),
                "yTitle": m("cmpCaught", &[("class", classes[1].clone())]),
                "series": [
                    { "name": p("cmpRocLine"), "xs": along(0), "ys": along(1) },
                    { "name": p("cmpGuessLine"), "xs": [0.0, 1.0], "ys": [0.0, 1.0], "dashed": true },
                ],
                "marks": [],
                "fitY": true,
                "key": p("cmpRocKey"),
            }));
        }
    }

    let (plain, details) = comparison_story(&meta, &value);
    let mut words = vec![(if is_number { "cmpGuess" } else { "cmpGuessClass" }, "glossaryCmpGuess"), ("cmpFolds", "glossaryCmpFolds")];
    if is_number {
        words.extend([("cmpRmse", "glossaryCmpRmse"), ("cmpR2", "glossaryCmpR2")]);
    } else {
        words.push(("cmpLogLoss", "glossaryCmpLogLoss"));
        if k == 2 {
            words.push(("cmpArea", "glossaryCmpArea"));
        }
    }
    words.extend([("cmpGuessP", "glossaryCmpGuessP"), ("cmpBestP", "glossaryCmpBestP")]);
    let result = json!({
        "kind": "test",
        "command": "stat.predictive.model-comparison",
        "plain": plain,
        "details": details,
        "decimals": value_of(&meta["decimals"], 3.0),
        "tables": tables,
        "panels": panels,
        "curves": curves,
        "readings": comparison_readings(&meta, &value),
        "glossary": glossary(&words),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
