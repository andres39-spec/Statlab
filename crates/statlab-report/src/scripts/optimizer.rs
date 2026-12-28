//! Stat › Regression › Response optimizer: the Show-code Python that fits each response exactly, in
//! Python's fractions, on the continuous predictors coded to [−1, 1], and searches the composite
//! desirability as the engine does (statlab-engine's `optimizer.rs`: the grid, Nelder and Mead's
//! simplex, then Newton's method on the active pieces); the same data for the engine; and the reader
//! that turns the engine's output into a "test" result: the settings, each response at them, the
//! models, each categorical predictor's levels and each continuous predictor's curves of desirability.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::fit_regression::{MOST_LEVELS, model_terms};
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, values_of};

/// A response and its goal, as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct OptimizerGoal {
    pub response: usize,
    /// "maximize", "minimize" or "target".
    pub goal: String,
    pub lower: Option<f64>,
    pub target: f64,
    pub upper: Option<f64>,
    pub weight: f64,
    pub importance: f64,
}

/// The settings of the Response optimizer as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct OptimizerSettings {
    pub responses: Vec<OptimizerGoal>,
    pub continuous: Vec<usize>,
    pub categorical: Vec<usize>,
    /// "linear", "interactions" or "quadratic", as Fit regression model takes it.
    pub model: String,
    /// The confidence level of the intervals at the solution, as a fraction.
    pub level: f64,
}

/// The goals' words, as the settings name them.
pub const GOALS: [&str; 3] = ["maximize", "minimize", "target"];

const SCRIPT: &str = r#"
EPS = Fraction(1, 2**52)
ROUNDING = (8 * EPS) ** 2
ALIAS = Fraction(1, 10**18)  # (1e-9)^2: a column is aliased when what is left of it is this share of its spread
GRID_POINTS, GRID_MOST = 20000, 101  # the grid: at most this many points in all, and along a predictor
STARTS_EACH, STARTS = 3, 20  # grid maxima searched from each combination of levels, and in all
NEAR = 1e-7  # this near a target's corner or an end of a range counts as at it
CURVE_POINTS = 41


def to_float(v):
    """A fraction rounded once to the nearest double, or None past the largest."""
    try:
        f = float(v)
    except OverflowError:
        return None
    return f if math.isfinite(f) else None


def root(v):
    """The square root of a fraction (at least 0), to the doubles' last bits, or None past the largest."""
    if v == 0:
        return 0.0
    e = (v.numerator.bit_length() - v.denominator.bit_length()) // 2
    try:
        f = math.ldexp(math.sqrt(float(v / Fraction(4) ** e)), e)
    except OverflowError:
        return None
    return f if math.isfinite(f) else None


def solve_exact(a, b):
    """a·c = b by Gauss-Jordan elimination in exact fractions; with b the identity's columns, the inverse."""
    k = len(a)
    rows = [list(a[i]) + list(b[i]) for i in range(k)]
    for col in range(k):
        pivot = next(r for r in range(col, k) if rows[r][col] != 0)
        rows[col], rows[pivot] = rows[pivot], rows[col]
        lead = rows[col][col]
        rows[col] = [v / lead for v in rows[col]]
        for r in range(k):
            if r != col and rows[r][col] != 0:
                factor = rows[r][col]
                rows[r] = [v - factor * w for v, w in zip(rows[r], rows[col])]
    return [row[k:] for row in rows]


# ---- The models: each response by least squares, the continuous predictors coded to [-1, 1] ----------
k = len(continuous)
n = len(rows)
low = [min(col["values"]) for col in continuous]
high = [max(col["values"]) for col in continuous]
middle = [lo + (hi - lo) / 2 for lo, hi in zip(low, high)]
half = [(hi - lo) / 2 for lo, hi in zip(low, high)]
U = [[Fraction((x - middle[j]) / half[j]) for x in col["values"]] for j, col in enumerate(continuous)]
counts = [len(cat["levels"]) for cat in categorical]
codes = [cat["codes"] for cat in categorical]

# Each column of the design: its continuous predictors and its categorical (predictor, level) pairs,
# a categorical predictor's levels past its first as (1, 0) indicators.
COLUMNS = [([], [])]
for term in terms:
    conts = [f for f in term if f < k]
    cats = [f - k for f in term if f >= k]
    for levels in itertools.product(*[range(1, counts[g]) for g in cats]):
        COLUMNS.append((conts, list(zip(cats, levels))))


def column_value(column, u, combo):
    conts, cats = column
    if any(combo[g] != level for g, level in cats):
        return Fraction(0)
    v = Fraction(1)
    for f in conts:
        v *= u[f]
    return v


X = [[column_value(col, [U[j][i] for j in range(k)], [codes[g][i] for g in range(len(categorical))]) for i in range(n)] for col in COLUMNS]


def spread(values):
    mean = sum(values) / len(values)
    return sum((v - mean) ** 2 for v in values)


def least_squares(keep, target):
    """Least squares of target on the kept columns: the coefficients, (X'X)^-1 and the residuals."""
    if not keep:
        return [], [], list(target)
    p = len(keep)
    xtx = [[sum(X[a][i] * X[b][i] for i in range(n)) for b in keep] for a in keep]
    xty = [sum(X[a][i] * target[i] for i in range(n)) for a in keep]
    inverse = solve_exact(xtx, [[Fraction(int(i == j)) for j in range(p)] for i in range(p)])
    b = [sum(inverse[i][j] * xty[j] for j in range(p)) for i in range(p)]
    e = [target[i] - sum(b[a] * X[keep[a]][i] for a in range(p)) for i in range(n)]
    return b, inverse, e


# Aliased columns, in order: what is left of each after the ones kept before it.
KEEP = []
for j, column in enumerate(X):
    size = Fraction(n) if j == 0 else spread(column)
    if len(KEEP) >= n or size == 0:
        continue
    left = least_squares(KEEP, column)[2]
    if sum(v * v for v in left) <= ALIAS * size:
        continue
    KEEP.append(j)
p = len(KEEP)
if n <= p:
    raise ValueError(f"A model with {p} coefficients needs at least {p + 1} rows.")
COMBOS = list(itertools.product(*[range(c) for c in counts]))


def fit_model(response):
    Y = [Fraction(v) for v in response["y"]]
    b, inverse, e = least_squares(KEEP, Y)
    sst = spread(Y)
    sse_raw = sum(v * v for v in e)
    sse = Fraction(0) if sse_raw <= ROUNDING * sst or sst == 0 else sse_raw
    mse = sse / (n - p)
    rows_x = [[X[j][i] for j in KEEP] for i in range(n)]
    leverage = [sum(rows_x[i][a] * inverse[a][c] * rows_x[i][c] for a in range(p) for c in range(p)) for i in range(n)]
    fixed = any(1 - h <= Fraction(1, 10**12) for h in leverage)
    press = None if fixed else Fraction(0) if sse == 0 else sum((ei / (1 - h)) ** 2 for ei, h in zip(e, leverage))
    # The equation at each combination of the levels: c + b'u + u'Qu, each monomial's coefficient rounded once.
    quads = []
    for combo in COMBOS:
        monomials = {}
        for a, j in enumerate(KEEP):
            conts, cats = COLUMNS[j]
            if all(combo[g] == level for g, level in cats):
                key = tuple(sorted(conts))
                monomials[key] = monomials.get(key, Fraction(0)) + b[a]
        c, lin, Q = 0.0, [0.0] * k, [[0.0] * k for _ in range(k)]
        for key, coef in monomials.items():
            coef = float(coef)
            if not key:
                c += coef
            elif len(key) == 1:
                lin[key[0]] += coef
            elif key[0] == key[1]:
                Q[key[0]][key[0]] += coef
            else:
                Q[key[0]][key[1]] += coef / 2
                Q[key[1]][key[0]] += coef / 2
        quads.append((c, lin, Q))
    return {
        "b": b, "inverse": inverse, "mse": mse, "df": n - p, "quads": quads,
        "s": root(mse), "rSquared": to_float(1 - sse / sst) if sst > 0 else None,
        "rSquaredAdj": to_float(1 - mse / (sst / (n - 1))) if sst > 0 else None,
        "rSquaredPred": to_float(1 - press / sst) if press is not None and sst > 0 else None,
    }


models = [fit_model(r) for r in responses]


# ---- Desirability -----------------------------------------------------------------------------
def value(q, u):
    c, lin, Q = q
    total = c
    for j in range(len(u)):
        inner = lin[j]
        for l in range(len(u)):
            inner += Q[j][l] * u[l]
        total += u[j] * inner
    return total


def gradient(q, u):
    c, lin, Q = q
    out = []
    for j in range(len(u)):
        g = lin[j]
        for l in range(len(u)):
            g += 2.0 * Q[j][l] * u[l]
        out.append(g)
    return out


def desirability(r, y):
    lower, target, upper, w = r["lower"], r["target"], r["upper"], r["weight"]
    rising = lambda y: 0.0 if y <= lower else ((y - lower) / (target - lower)) ** w
    falling = lambda y: 0.0 if y >= upper else ((upper - y) / (upper - target)) ** w
    if y != y:
        return 0.0
    if r["goal"] == "maximize":
        return 1.0 if y >= target else rising(y)
    if r["goal"] == "minimize":
        return 1.0 if y <= target else falling(y)
    return 1.0 if y == target else rising(y) if y < target else falling(y)


def span(r):
    if r["goal"] == "maximize":
        return r["target"] - r["lower"]
    if r["goal"] == "minimize":
        return r["upper"] - r["target"]
    return max(r["target"] - r["lower"], r["upper"] - r["target"])


TOTAL = sum(r["importance"] for r in responses)


def composite(ds):
    """D = (prod d^w)^(1/sum w), 0 when any d is 0."""
    if any(d <= 0 for d in ds):
        return 0.0
    log = 0.0
    for d, r in zip(ds, responses):
        log += r["importance"] * math.log(d)
    return math.exp(log / TOTAL)


def mean_desirability(ds):
    total = 0.0
    for d, r in zip(ds, responses):
        total += r["importance"] * d
    return total / TOTAL


def margin(r, y):
    """How far a fit is inside the limits, as a share of the way to the target (at most 1): d is this
    share raised to the weight, so it is above 0 exactly where the margin is."""
    rising = (y - r["lower"]) / (r["target"] - r["lower"]) if r["lower"] is not None else math.inf
    falling = (r["upper"] - y) / (r["upper"] - r["target"]) if r["upper"] is not None else math.inf
    m = rising if r["goal"] == "maximize" else falling if r["goal"] == "minimize" else min(rising, falling)
    return -math.inf if m != m else min(m, 1.0)


def score(quads, u, objective):
    """D; the smallest margin, while looking for a setting inside every limit; or the mean of the d's."""
    fits = [value(q, u) for q in quads]
    if objective == "margin":
        return min(margin(r, y) for r, y in zip(responses, fits))
    ds = [desirability(r, y) for r, y in zip(responses, fits)]
    return mean_desirability(ds) if objective == "mean" else composite(ds)


def clamp(u):
    return [min(max(v, -1.0), 1.0) for v in u]


# ---- The search ---------------------------------------------------------------------------------
def nelder_mead(quads, objective, start, h):
    """Nelder and Mead's simplex, maximizing the score inside [-1, 1]^k."""
    f = lambda u: -score(quads, u, objective)
    vertices = [list(start)]
    for j in range(k):
        v = list(start)
        v[j] = v[j] + h if v[j] + h <= 1.0 else v[j] - h
        vertices.append(clamp(v))
    values = [f(v) for v in vertices]
    for _ in range(2000 + 500 * k):
        order = sorted(range(k + 1), key=lambda i: values[i])
        vertices = [vertices[i] for i in order]
        values = [values[i] for i in order]
        diameter = max((abs(a - b) for v in vertices[1:] for a, b in zip(v, vertices[0])), default=0.0)
        if diameter <= 1e-11:
            break
        centroid = [0.0] * k
        for v in vertices[:k]:
            centroid = [c + x for c, x in zip(centroid, v)]
        centroid = [c / k for c in centroid]
        worst = vertices[k]
        toward = lambda t: clamp([c + t * (c - w) for c, w in zip(centroid, worst)])
        reflected = toward(1.0)
        fr = f(reflected)
        replace = None
        if fr < values[0]:
            expanded = toward(2.0)
            fe = f(expanded)
            replace = (expanded, fe) if fe < fr else (reflected, fr)
        elif fr < values[k - 1]:
            replace = (reflected, fr)
        elif fr < values[k]:
            outside = toward(0.5)
            fo = f(outside)
            if fo <= fr:
                replace = (outside, fo)
        else:
            inside = toward(-0.5)
            fi = f(inside)
            if fi < values[k]:
                replace = (inside, fi)
        if replace is not None:
            vertices[k], values[k] = replace
        else:
            for i in range(1, k + 1):
                vertices[i] = clamp([b + 0.5 * (x - b) for b, x in zip(vertices[0], vertices[i])])
                values[i] = f(vertices[i])
    best = 0
    for i in range(k + 1):
        if values[i] < values[best]:
            best = i
    return vertices[best], -values[best]


def solve(a, b):
    """a·x = b by Gaussian elimination with partial pivoting; None when a pivot is below 1e-13 of the largest entry."""
    n_ = len(b)
    a = [list(row) for row in a]
    b = list(b)
    scale = max((abs(v) for row in a for v in row), default=0.0)
    if not (scale > 0 and math.isfinite(scale)):
        return None
    for col in range(n_):
        pivot = col
        for r in range(col, n_):
            if abs(a[r][col]) > abs(a[pivot][col]):
                pivot = r
        if abs(a[pivot][col]) <= 1e-13 * scale:
            return None
        a[col], a[pivot] = a[pivot], a[col]
        b[col], b[pivot] = b[pivot], b[col]
        for r in range(col + 1, n_):
            factor = a[r][col] / a[col][col]
            if factor != 0:
                for c in range(col, n_):
                    a[r][c] -= factor * a[col][c]
                b[r] -= factor * b[col]
    x = [0.0] * n_
    for i in range(n_ - 1, -1, -1):
        s = b[i]
        for j in range(i + 1, n_):
            s -= a[i][j] * x[j]
        x[i] = s / a[i][i]
    return x


def piece(r, y):
    """Where a response stands: at its target's corner, at 0, fully met, or on the rising or falling side."""
    if abs(y - r["target"]) <= NEAR * span(r):
        return "corner"
    d = desirability(r, y)
    if d <= 0:
        return "zero"
    if d >= 1:
        return "met"
    return "rising" if y < r["target"] else "falling"


def polish(quads, u):
    """The exact optimum of the pieces active at u: Newton's method on the conditions of Karush, Kuhn and
    Tucker for the sum of w ln d, each response at its target's corner and each predictor at an end of its
    range held there; None when the system is singular, a step leaves the pieces, or a condition fails."""
    pieces = [piece(r, value(q, u)) for q, r in zip(quads, responses)]
    if "zero" in pieces:
        return None
    fixed = [1.0 if v >= 1.0 - NEAR else -1.0 if v <= -1.0 + NEAR else None for v in u]
    free = [j for j in range(k) if fixed[j] is None]
    corners = [i for i in range(len(pieces)) if pieces[i] == "corner"]
    x = [f if f is not None else v for v, f in zip(u, fixed)]
    nf, nc = len(free), len(corners)
    if nc > nf:
        return None
    lam = [0.0] * nc
    previous = math.inf
    settled = nf == 0

    def slopes(i, q, r):
        w = r["importance"] * r["weight"]
        if pieces[i] == "rising":
            gap = value(q, x) - r["lower"]
            return w / gap, -w / (gap * gap)
        if pieces[i] == "falling":
            gap = r["upper"] - value(q, x)
            return -w / gap, -w / (gap * gap)
        return None

    for _ in range(100):
        if settled:
            break
        grad = [0.0] * nf
        hess = [[0.0] * nf for _ in range(nf)]
        for i, (q, r) in enumerate(zip(quads, responses)):
            got = slopes(i, q, r)
            if got is None:
                continue
            slope, curve = got
            g = gradient(q, x)
            for a, ja in enumerate(free):
                grad[a] += slope * g[ja]
                for c, jb in enumerate(free):
                    hess[a][c] += curve * g[ja] * g[jb] + slope * 2.0 * q[2][ja][jb]
        size_ = nf + nc
        system = [[0.0] * size_ for _ in range(size_)]
        rhs = [0.0] * size_
        for a in range(nf):
            rhs[a] = -grad[a]
            for c in range(nf):
                system[a][c] = hess[a][c]
        for ci, i in enumerate(corners):
            q = quads[i]
            g = gradient(q, x)
            for a, ja in enumerate(free):
                rhs[a] += lam[ci] * g[ja]
                for c, jb in enumerate(free):
                    system[a][c] -= lam[ci] * 2.0 * q[2][ja][jb]
                system[a][nf + ci] = -g[ja]
                system[nf + ci][a] = g[ja]
            rhs[nf + ci] = -(value(q, x) - responses[i]["target"])
        step = solve(system, rhs)
        if step is None:
            return None
        size = max((abs(v) for v in step[:nf]), default=0.0)
        for a, j in enumerate(free):
            x[j] += step[a]
        for ci in range(nc):
            lam[ci] += step[nf + ci]
        if not all(math.isfinite(v) for v in x):
            return None
        if size <= 4.0 * sys.float_info.epsilon or (size >= previous and previous <= 1e-10):
            settled = True
        previous = size
    if not settled or any(abs(v) > 1.0 + 1e-12 for v in x):
        return None
    x = clamp(x)
    for i, (q, r) in enumerate(zip(quads, responses)):
        if piece(r, value(q, x)) != pieces[i]:
            return None
    for ci, i in enumerate(corners):
        r = responses[i]
        w = r["importance"] * r["weight"]
        lo = 0.0 if r["goal"] == "minimize" else -w / (r["target"] - r["lower"])
        hi = 0.0 if r["goal"] == "maximize" else w / (r["upper"] - r["target"])
        slack = 1e-9 * (abs(lo) + abs(hi))
        if lam[ci] < lo - slack or lam[ci] > hi + slack:
            return None
    grad = [0.0] * k
    for i, (q, r) in enumerate(zip(quads, responses)):
        w = r["importance"] * r["weight"]
        if pieces[i] == "rising":
            slope = w / (value(q, x) - r["lower"])
        elif pieces[i] == "falling":
            slope = -w / (r["upper"] - value(q, x))
        elif pieces[i] == "corner":
            slope = -lam[corners.index(i)]
        else:
            continue
        grad = [g + slope * v for g, v in zip(grad, gradient(q, x))]
    largest = max((abs(v) for v in grad), default=0.0)
    for j in range(k):
        if fixed[j] is not None and grad[j] * fixed[j] < -1e-9 * max(largest, sys.float_info.min):
            return None
    return x


def grid_point(index, g):
    u = [0.0] * k
    for j in range(k - 1, -1, -1):
        i = index % g
        index //= g
        u[j] = -1.0 + 2.0 * i / (g - 1)
    return u


g = GRID_MOST
while g > 2 and g ** k > GRID_POINTS:
    g -= 1
points = 1 if k == 0 else g**k
quads_at = lambda combo: [m["quads"][combo] for m in models]


def grid(objective):
    return [[score(quads_at(c), grid_point(i, g), objective) for i in range(points)] for c in range(len(COMBOS))]


def maxima(scores):
    """Each combination's best local maxima of the grid (against its neighbors along each axis), and the best of all."""
    starts = []
    for combo, row in enumerate(scores):
        found = []
        for i in range(points):
            stride, local = 1, True
            for _ in range(k):
                place = (i // stride) % g
                if (place > 0 and row[i - stride] > row[i]) or (place + 1 < g and row[i + stride] > row[i]):
                    local = False
                    break
                stride *= g
            if local:
                found.append((row[i], i))
        found.sort(key=lambda m: -m[0])
        starts += [(s, combo, i) for s, i in found[:STARTS_EACH]]
    starts.sort(key=lambda s: -s[0])
    return [(combo, grid_point(i, g)) for _, combo, i in starts[:STARTS]]


step = 2.0 / (g - 1) if g > 1 else 1.0


def climb(quads, objective, start):
    u1, _ = nelder_mead(quads, objective, start, step)
    return nelder_mead(quads, objective, u1, min(step, 1e-3))


# Where some point of the grid has D above 0 the search starts there. Where none has, a goal may still be
# met in a band narrower than the grid's step: climb the smallest margin from the grid's best points, and
# start from each setting found inside every limit; failing that, maximize the mean of the d's instead.
objective = "D"
scores = grid("D")
starts = maxima(scores) if any(s > 0 for row in scores for s in row) else []
if not starts:
    if k > 0:
        for combo, start in maxima(grid("margin")):
            u, m = climb(quads_at(combo), "margin", start)
            if m > 0 and score(quads_at(combo), u, "D") > 0:
                starts.append((combo, u))
    if not starts:
        objective = "mean"
        starts = maxima(grid("mean"))
mean = objective == "mean"

found = []
for combo, start in starts:
    quads = quads_at(combo)
    u, value_, exact = start, score(quads, start, objective), k == 0 and not mean
    if k > 0:
        u2, s2 = climb(quads, objective, start)
        if s2 >= value_:
            u, value_ = u2, s2
        if not mean and value_ > 0:
            point = polish(quads, u)
            if point is not None:
                s = score(quads, point, "D")
                if s >= value_ * (1.0 - 1e-13):
                    u, value_, exact = point, s, True
    found.append((value_, combo, u, exact))
best = None
for f in found:
    if best is None or f[0] > best[0]:
        best = f
if best is None:
    best = (0.0, 0, [0.0] * k, False)
# The only best point when exact and no other start reached as high a score elsewhere (y = x^2 aimed at 0.25: x = +-0.5).
unique = best[3] and not any(
    s >= best[0] * (1.0 - 1e-9) and (c != best[1] or any(abs(a - b) > 1e-6 for a, b in zip(v, best[2])))
    for s, c, v, _ in found
)
_, combo, u, _ = best
levels = list(COMBOS[combo])


def natural(j, v):
    return low[j] if v == -1.0 else high[j] if v == 1.0 else middle[j] + half[j] * v


# ---- The responses at the solution: each fit with its intervals -------------------------------------
u_exact = [Fraction(v) for v in u]
x0 = [column_value(COLUMNS[j], u_exact, levels) for j in KEEP]
out = []
for model in models:
    fit = sum(b * x for b, x in zip(model["b"], x0))
    h0 = sum(x0[a] * model["inverse"][a][c] * x0[c] for a in range(p) for c in range(p))
    t = stats.t.ppf(1 - (1 - confidence) / 2, model["df"])
    se = root(model["mse"] * h0)
    pi = root(model["mse"] * (1 + h0))
    y = float(fit)
    out.append({
        "n": n, "s": model["s"], "rSquared": model["rSquared"], "rSquaredAdj": model["rSquaredAdj"],
        "rSquaredPred": model["rSquaredPred"], "fit": y, "se": se,
        "lower": None if se is None else y - t * se, "upper": None if se is None else y + t * se,
        "piLower": None if pi is None else y - t * pi, "piUpper": None if pi is None else y + t * pi,
    })
ds = [desirability(r, o["fit"]) for r, o in zip(responses, out)]
for o, d in zip(out, ds):
    o["desirability"] = d
D = composite(ds)

# Each continuous predictor's curves across its range, and each categorical predictor's levels, the rest at the solution.
quads = quads_at(combo)
curves = []
for j in range(k):
    curve = {"xs": [], "fits": [[] for _ in responses], "desirabilities": [[] for _ in responses], "composite": []}
    for t_ in range(CURVE_POINTS):
        point = list(u)
        point[j] = -1.0 + 2.0 * t_ / (CURVE_POINTS - 1)
        curve["xs"].append(natural(j, point[j]))
        fits = [value(q, point) for q in quads]
        ds_ = [desirability(r, y) for r, y in zip(responses, fits)]
        curve["composite"].append(composite(ds_))
        for i in range(len(responses)):
            curve["fits"][i].append(fits[i])
            curve["desirabilities"][i].append(ds_[i])
    curves.append(curve)
categories = []
for f in range(len(counts)):
    entry = {"fits": [[] for _ in responses], "composite": []}
    for level in range(counts[f]):
        these = list(levels)
        these[f] = level
        fits = [value(q, u) for q in quads_at(COMBOS.index(tuple(these)))]
        entry["composite"].append(composite([desirability(r, y) for r, y in zip(responses, fits)]))
        for i, y in enumerate(fits):
            entry["fits"][i].append(y)
    categories.append(entry)

result = {
    "settings": [natural(j, u[j]) for j in range(k)], "low": low, "high": high, "levels": levels,
    "composite": D, "met": not mean and D > 0, "unique": unique, "responses": out,
    "curves": curves, "categories": categories,
}

for j, col in enumerate(continuous):
    print(f"{col['name']} = {result['settings'][j]:.6g}  (from {low[j]:.6g} to {high[j]:.6g})")
for f, cat in enumerate(categorical):
    print(f"{cat['name']} = {cat['levels'][levels[f]]}")
for r, o in zip(responses, out):
    print(f"{r['name']}: fit {o['fit']:.6g}, desirability {o['desirability']:.4f}")
print(f"Composite desirability D = {D:.4f}" + ("" if result["met"] else " (no setting meets every goal)"))
"#;

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

fn py_number(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// The run of the Response optimizer: its Python, its meta and the engine's input.
pub fn optimizer_script(
    worksheet: &Worksheet,
    settings: &OptimizerSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    if settings.responses.is_empty() {
        return Err("Choose at least one response.".to_owned());
    }
    if settings.continuous.is_empty() && settings.categorical.is_empty() {
        return Err("Choose at least one predictor.".to_owned());
    }
    let terms = model_terms(&settings.model, settings.continuous.len(), settings.categorical.len())
        .ok_or("The model must be linear, with interactions or quadratic.")?;
    let responses: Vec<_> = settings.responses.iter().map(|goal| values_of(worksheet, goal.response)).collect();
    let continuous: Vec<_> = settings.continuous.iter().map(|&column| values_of(worksheet, column)).collect();
    let groups: Vec<_> = settings
        .categorical
        .iter()
        .map(|&column| group_index(worksheet, Some(column), regional, natural).ok_or("A categorical predictor is not in the worksheet."))
        .collect::<Result<_, _>>()?;
    // The rows where every response and every predictor have a value.
    let end = responses.iter().map(|column| column.len()).max().unwrap_or(0);
    let used: Vec<usize> = (0..end)
        .filter(|&i| {
            responses.iter().chain(&continuous).all(|column| column.get(i).and_then(finite).is_some())
                && groups.iter().all(|group| group.of.get(i).copied().flatten().is_some())
        })
        .collect();
    let take = |column: &[super::CellValue]| -> Vec<f64> { used.iter().filter_map(|&i| finite(&column[i])).collect() };
    let ys: Vec<Vec<f64>> = responses.iter().map(|column| take(column)).collect();
    let xs: Vec<Vec<f64>> = continuous.iter().map(|column| take(column)).collect();
    // Each categorical predictor's levels in the rows used, in the column's order, and each row's level.
    let mut factors = Vec::new();
    for group in &groups {
        let mut present: Vec<usize> = used.iter().filter_map(|&i| group.of[i]).collect();
        present.sort_unstable();
        present.dedup();
        if present.len() > MOST_LEVELS {
            return Err(format!("A categorical predictor may have at most {MOST_LEVELS} levels."));
        }
        let levels: Vec<String> = present.iter().map(|&g| group.labels[g].clone()).collect();
        let codes: Vec<usize> =
            used.iter().filter_map(|&i| group.of[i]).map(|g| present.iter().position(|&q| q == g).unwrap_or(0)).collect();
        factors.push((group.name.clone(), levels, codes));
    }
    let rows: Vec<usize> = used.iter().map(|i| i + 1).collect();
    let response_names: Vec<String> = settings.responses.iter().map(|goal| variable_name(worksheet, goal.response)).collect();
    let continuous_names: Vec<String> = settings.continuous.iter().map(|&column| variable_name(worksheet, column)).collect();

    let responses_py: Vec<String> = settings
        .responses
        .iter()
        .zip(&response_names)
        .zip(&ys)
        .map(|((goal, name), y)| {
            format!(
                "    {{\"name\": {}, \"y\": {}, \"goal\": {}, \"lower\": {}, \"target\": {}, \"upper\": {}, \"weight\": {}, \"importance\": {}}},",
                json_text(name),
                py_list(y),
                json_text(&goal.goal),
                py_number(goal.lower),
                js::number_to_string(goal.target),
                py_number(goal.upper),
                js::number_to_string(goal.weight),
                js::number_to_string(goal.importance),
            )
        })
        .collect();
    let continuous_py: Vec<String> = continuous_names
        .iter()
        .zip(&xs)
        .map(|(name, values)| format!("    {{\"name\": {}, \"values\": {}}},", json_text(name), py_list(values)))
        .collect();
    let categorical_py: Vec<String> = factors
        .iter()
        .map(|(name, levels, codes)| {
            format!(
                "    {{\"name\": {}, \"levels\": {}, \"codes\": [{}]}},",
                json_text(name),
                json_texts(levels),
                codes.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")
            )
        })
        .collect();
    let title = response_names.join(", ");
    let mut code = format!(
        "# Response optimizer for {title}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport itertools\nimport math\nimport sys\nfrom fractions import Fraction\n\nfrom scipy import stats\n\n# Each response in the rows where every value is present, with its goal: maximize, minimize or hit the target;\n# lower and upper the limits past which it is no good, weight the shape of its desirability between them\n# and importance how much it counts in the composite.\nresponses = [\n{}\n]\n# The continuous predictors.\ncontinuous = [\n{}\n]\n# The categorical predictors: their levels (the first the reference) and each row's level.\ncategorical = [\n{}\n]\n# Every response's terms: each a list of predictors, the continuous first (0, 1, ...), then the categorical.\nterms = {}\nrows = [{}]  # each row's place in the worksheet\nconfidence = {}  # the confidence level of the intervals at the solution\n",
        responses_py.join("\n"),
        continuous_py.join("\n"),
        categorical_py.join("\n"),
        serde_json::to_string(&terms).unwrap_or_default(),
        rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
        js::number_to_string(settings.level),
    );
    code.push_str(SCRIPT);
    let meta = json!({
        "responses": settings.responses.iter().zip(&response_names).zip(&responses).map(|((goal, name), column)| json!({
            "name": name,
            "goal": goal.goal,
            "lower": goal.lower,
            "target": goal.target,
            "upper": goal.upper,
            "weight": goal.weight,
            "importance": goal.importance,
            "decimals": data_decimals(column.iter()),
        })).collect::<Vec<_>>(),
        "continuous": continuous_names,
        "categorical": factors.iter().map(|(name, levels, _)| json!({ "name": name, "levels": levels })).collect::<Vec<_>>(),
        "terms": terms,
        "model": settings.model,
        "level": js::number(&js::to_precision(100.0 * settings.level, 12)),
    });
    let input = json!({
        "responses": settings.responses.iter().zip(&ys).map(|(goal, y)| json!({
            "y": y,
            "goal": goal.goal,
            "lower": goal.lower,
            "target": goal.target,
            "upper": goal.upper,
            "weight": goal.weight,
            "importance": goal.importance,
        })).collect::<Vec<_>>(),
        "continuous": xs,
        "categorical": factors.iter().map(|(_, levels, codes)| json!({ "levels": levels, "codes": codes })).collect::<Vec<_>>(),
        "terms": terms,
        "rows": rows,
        "level": settings.level,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// The responses' names, from the meta.
pub fn response_names(meta: &Value) -> Vec<String> {
    meta["responses"].as_array().into_iter().flatten().map(|r| r["name"].as_str().unwrap_or_default().to_owned()).collect()
}

/// The continuous predictors' names, from the meta.
pub fn continuous_names(meta: &Value) -> Vec<String> {
    meta["continuous"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned)).collect()
}

/// The goal's word for a table.
pub fn goal_word(goal: &str) -> Value {
    p(match goal {
        "maximize" => "optMaximize",
        "minimize" => "optMinimize",
        _ => "optTarget",
    })
}

/// The Response optimizer's result, from the engine's output and the builder's meta.
pub fn read_optimizer(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::optimizer as words;
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let goals = meta["responses"].as_array()?.clone();
    let out = value["responses"].as_array()?.clone();
    let names = continuous_names(&meta);
    let factors = meta["categorical"].as_array().cloned().unwrap_or_default();
    let settings = value["settings"].as_array()?.clone();
    let levels = value["levels"].as_array()?.clone();
    if goals.len() != out.len() || goals.is_empty() || settings.len() != names.len() || levels.len() != factors.len() {
        return None;
    }
    let level_name = |f: usize| -> Option<Value> {
        let l = levels.get(f)?.as_u64()? as usize;
        Some(factors.get(f)?["levels"].get(l)?.clone())
    };
    let percent = num("number", &meta["level"]);
    let mut tables = Vec::new();

    // The settings.
    let rows: Vec<Vec<Value>> = names
        .iter()
        .enumerate()
        .map(|(j, name)| vec![json!(name), settings[j].clone(), value["low"][j].clone(), value["high"][j].clone()])
        .collect();
    if !rows.is_empty() {
        tables.push(table(
            p("optSolutionCaption"),
            &[(p("optPredictor"), "text"), (p("optSetting"), "sig6"), (p("optLow"), "sig6"), (p("optHigh"), "sig6")],
            rows,
        ));
    }
    // The groups chosen.
    if !factors.is_empty() {
        let rows = (0..factors.len()).map(|f| Some(vec![factors[f]["name"].clone(), level_name(f)?])).collect::<Option<Vec<_>>>()?;
        tables.push(table(p("optGroupsCaption"), &[(p("optPredictor"), "text"), (p("optLevel"), "text")], rows));
    }

    // Each response at the settings.
    let rows: Vec<Vec<Value>> = goals
        .iter()
        .zip(&out)
        .map(|(goal, at)| {
            let pair = |a: &str, b: &str| if at[a].is_number() && at[b].is_number() { json!([at[a], at[b]]) } else { Value::Null };
            vec![
                goal["name"].clone(),
                goal_word(goal["goal"].as_str().unwrap_or_default()),
                goal["lower"].clone(),
                goal["target"].clone(),
                goal["upper"].clone(),
                goal["weight"].clone(),
                goal["importance"].clone(),
                at["fit"].clone(),
                at["se"].clone(),
                pair("lower", "upper"),
                pair("piLower", "piUpper"),
                at["desirability"].clone(),
            ]
        })
        .collect();
    tables.push(table(
        p("optResponsesCaption"),
        &[
            (p("optResponse"), "text"),
            (p("optGoal"), "text"),
            (p("optLower"), "sig6"),
            (p("optTargetHead"), "sig6"),
            (p("optUpper"), "sig6"),
            (p("optWeight"), "number"),
            (p("optImportance"), "number"),
            (p("regFit"), "sig6"),
            (p("regSeFit"), "sig6"),
            (m("regCi", &[("percent", percent.clone())]), "interval:sig6"),
            (m("regPi", &[("percent", percent.clone())]), "interval:sig6"),
            (p("optD"), "fixed4"),
        ],
        rows,
    ));
    tables.push(table(p("optCompositeCaption"), &[(p("optComposite"), "fixed4")], vec![vec![value["composite"].clone()]]));

    // Each response's model.
    let pct = |at: &Value, key: &str| at[key].as_f64().map_or(Value::Null, |r| json!(100.0 * r));
    let rows: Vec<Vec<Value>> = goals
        .iter()
        .zip(&out)
        .map(|(goal, at)| {
            vec![
                goal["name"].clone(),
                at["n"].clone(),
                at["s"].clone(),
                pct(at, "rSquared"),
                pct(at, "rSquaredAdj"),
                pct(at, "rSquaredPred"),
            ]
        })
        .collect();
    tables.push(table(
        p("optModelsCaption"),
        &[
            (p("optResponse"), "text"),
            (p("optN"), "count"),
            (p("regS"), "sig6"),
            (p("regRsq"), "fixed2"),
            (p("regRsqAdj"), "fixed2"),
            (p("regRsqPred"), "fixed2"),
        ],
        rows,
    ));

    // Each categorical predictor at each of its levels.
    let categories = value["categories"].as_array().cloned().unwrap_or_default();
    for (factor, entry) in factors.iter().zip(&categories) {
        let level_names = factor["levels"].as_array()?;
        let mut columns = vec![(p("optLevel"), "text")];
        columns.extend(goals.iter().map(|goal| (m("regName", &[("name", goal["name"].clone())]), "sig6")));
        columns.push((p("optComposite"), "fixed4"));
        let rows: Vec<Vec<Value>> = level_names
            .iter()
            .enumerate()
            .map(|(l, name)| {
                let mut row = vec![name.clone()];
                row.extend((0..goals.len()).map(|i| entry["fits"][i][l].clone()));
                row.push(entry["composite"][l].clone());
                row
            })
            .collect();
        tables.push(table(m("optLevelsCaption", &[("factor", factor["name"].clone())]), &columns, rows));
    }

    // Each continuous predictor's curves of desirability, the rest at the solution.
    let curves: Vec<Value> = value["curves"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .zip(&names)
        .enumerate()
        .map(|(j, (curve, name))| {
            let mut series = vec![json!({ "name": p("optComposite"), "xs": curve["xs"], "ys": curve["composite"] })];
            for (i, goal) in goals.iter().enumerate() {
                series.push(json!({ "name": goal["name"], "xs": curve["xs"], "ys": curve["desirabilities"][i], "dashed": true, "color": (i + 1) % 64 }));
            }
            json!({
                "title": m("optCurveTitle", &[("name", json!(name))]),
                "xTitle": m("regName", &[("name", json!(name))]),
                "yTitle": p("optD"),
                "series": series,
                "marks": [[settings[j], value["composite"]]],
                "key": p("optCurveKey"),
            })
        })
        .collect();

    let readings = words::readings(&meta, &value);
    let (plain, details) = words::optimizer_story(&meta, &value);
    let mut result = json!({
        "kind": "test",
        "command": "stat.regression.optimizer",
        "decimals": goals.iter().filter_map(|goal| goal["decimals"].as_u64()).max().unwrap_or(0).min(20),
        "plain": plain,
        "details": details,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&[("optTerm", "glossaryOptimizer"), ("optDTerm", "glossaryDesirability"), ("regRsqTerm", "glossaryRegRsq")]),
    });
    if !curves.is_empty() {
        result["curves"] = json!(curves);
    }
    finish(result)
}
