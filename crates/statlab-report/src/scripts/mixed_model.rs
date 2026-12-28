//! Stat › ANOVA › Mixed effects model (P11): its terms from the dialog's choices, the Show-code
//! Python that fits the same model (the fixed part and the cross products exactly in Python's
//! fractions, then the likelihood and its derivatives in NumPy, where statlab-engine's
//! `mixed_model.rs` works in double-double), the same data for the engine, and the reader that turns
//! the engine's output into a "test" result: the variance components with their chart, the tests of
//! the fixed terms, the coefficients, the random effects, the fitted means with Tukey's comparisons,
//! the predictions, the unusual rows and the four plots of the residuals.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::fit_regression::predictions_table;
use super::graphs::group_index;
use super::regression::residual_plots;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, py_bool, values_of};

/// The settings of the mixed effects model as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct MixedSettings {
    pub response: usize,
    pub fixed: Vec<usize>,
    pub random: Vec<usize>,
    pub covariates: Vec<usize>,
    /// Pairs of a factor and one it is nested in, by their columns.
    pub nested: Vec<(usize, usize)>,
    /// "main" (the predictors alone), "twoWay" (and every two-way interaction of the factors),
    /// "full" (every interaction up to four factors) or "chosen" (`terms`).
    pub model: String,
    /// The terms chosen, each its predictors' columns.
    pub terms: Vec<Vec<usize>>,
    /// "reml" or "ml".
    pub method: String,
    /// "kenwardRoger" or "satterthwaite".
    pub test: String,
    pub means: bool,
    pub comparisons: bool,
    pub level: f64,
    pub residuals: bool,
    pub predict: bool,
}

/// The most levels a fixed factor may have.
const MOST_FIXED_LEVELS: usize = 50;

/// The most levels a random factor may have (statlab-core's `mixed::MOST_LEVELS`).
const MOST_RANDOM_LEVELS: usize = 600;

/// The most random effects the table lists.
const MOST_EFFECTS: usize = 200;

/// The factors each factor is nested in, directly or through another, in order (`nested` gives each
/// one's own); none when a factor would be nested in itself.
pub fn enclosing(nested: &[Vec<usize>]) -> Option<Vec<Vec<usize>>> {
    (0..nested.len())
        .map(|f| {
            let mut seen: Vec<usize> = Vec::new();
            let mut waiting = nested[f].clone();
            while let Some(g) = waiting.pop() {
                if g == f || g >= nested.len() {
                    return None;
                }
                if !seen.contains(&g) {
                    seen.push(g);
                    waiting.extend(&nested[g]);
                }
            }
            seen.sort_unstable();
            Some(seen)
        })
        .collect()
}

/// The terms of a model that is not chosen term by term: the covariates (0, 1, …), then the factors,
/// then the interactions of up to 2 or 4 factors, the smaller first; a factor and one it is nested in
/// (`above`) make no interaction.
pub fn mixed_terms(model: &str, covariates: usize, above: &[Vec<usize>]) -> Option<Vec<Vec<usize>>> {
    let most = match model {
        "main" => 1,
        "twoWay" => 2,
        "full" => 4,
        _ => return None,
    };
    let mut terms: Vec<Vec<usize>> = (0..covariates + above.len()).map(|f| vec![f]).collect();
    let mut sets: Vec<Vec<usize>> = (0..above.len()).map(|f| vec![f]).collect();
    for _ in 1..most {
        sets = sets
            .iter()
            .flat_map(|set| {
                let last = set[set.len() - 1];
                (last + 1..above.len())
                    .filter(|f| set.iter().all(|g| !above[*g].contains(f) && !above[*f].contains(g)))
                    .map(|f| set.iter().copied().chain([f]).collect::<Vec<_>>())
            })
            .collect();
        terms.extend(sets.iter().map(|set| set.iter().map(|&f| covariates + f).collect()));
    }
    Some(terms)
}

/// A factor's name with the ones it is nested in: "Lot(Supplier)".
pub(crate) fn factor_label(meta: &Value, f: usize) -> String {
    let name = |f: usize| meta["categorical"][f]["name"].as_str().unwrap_or_default().to_owned();
    let above = indices(&meta["above"][f]);
    if above.is_empty() { name(f) } else { format!("{}({})", name(f), above.iter().map(|&g| name(g)).collect::<Vec<_>>().join(" ")) }
}

/// A term's name: "Temp*Lot(Supplier)".
pub fn term_label(meta: &Value, term: &[usize]) -> String {
    let covariates = meta["continuous"].as_array().map_or(0, Vec::len);
    term.iter()
        .map(|&f| {
            if f < covariates { meta["continuous"][f].as_str().unwrap_or_default().to_owned() } else { factor_label(meta, f - covariates) }
        })
        .collect::<Vec<_>>()
        .join("*")
}

/// The levels of a term's factors in words, those they are nested in first: "North: 3", "150, 2".
pub fn level_label(meta: &Value, term: &[usize], inside: &[usize], levels: &[usize]) -> String {
    let covariates = meta["continuous"].as_array().map_or(0, Vec::len);
    let name = |f: usize, level: usize| meta["categorical"][f]["levels"][level].as_str().unwrap_or_default().to_owned();
    let (own, outer): (Vec<_>, Vec<_>) = inside.iter().zip(levels).partition(|(f, _)| term.contains(&(**f + covariates)));
    let words = |pairs: &[(&usize, &usize)]| pairs.iter().map(|(f, level)| name(**f, **level)).collect::<Vec<_>>().join(", ");
    if outer.is_empty() { words(&own) } else { format!("{}: {}", words(&outer), words(&own)) }
}

const SCRIPT: &str = r#"
EPS = Fraction(1, 2**52)
ALIAS = Fraction(1, 10**18)  # (1e-9)^2: a column is aliased when what is left of it is this share of its spread
root2 = math.sqrt(2)


def to_float(v):
    """A fraction rounded once to the nearest double, or None past the largest."""
    try:
        f = float(v)
    except OverflowError:
        return None
    return f if math.isfinite(f) else None


def finite(v):
    return float(v) if v is not None and math.isfinite(v) else None


def root(v):
    """The square root of a fraction (at least 0), to the doubles' last bits."""
    if v == 0:
        return 0.0
    e = (v.numerator.bit_length() - v.denominator.bit_length()) // 2
    return math.ldexp(math.sqrt(float(v / Fraction(4) ** e)), e)


def scale_of(column):
    """The power of two that brings the largest value near 1, when it is past 2^128 or below 2^-128."""
    largest = max(abs(v) for v in column)
    return 0 if largest == 0 or 2.0**-128 <= largest <= 2.0**128 else -math.floor(math.log2(largest))


n, c = len(y), len(continuous)
if not 0 < confidence < 1:
    raise ValueError("The confidence level must lie between 0 and 1.")

# ---- The model: which terms are random, the fixed part's columns and the random terms' levels ----


def above(f):
    """The factors f is nested in, directly or through another."""
    seen, waiting = [], list(factors[f]["nested"])
    while waiting:
        g = waiting.pop()
        if g not in seen:
            seen.append(g)
            waiting += factors[g]["nested"]
    return sorted(seen)


span = [sorted(above(f) + [f]) for f in range(len(factors))]
inside = [sorted({g for f in term if f >= c for g in span[f - c]}) for term in terms]
random = [t for t in range(len(terms)) if any(factors[g]["random"] for g in inside[t])]
fixed = [t for t in range(len(terms)) if t not in random]


def own_columns(f):
    """A fixed factor's columns, coded (1, 0, -1): each level but the last, within each combination of
    the factors it is nested in, as (factor, level, the last level, [(outer factor, its level), ...])."""
    outer = above(f)
    out = []
    for at in sorted({tuple(factors[g]["codes"][i] for g in outer) for i in range(n)}):
        levels = sorted({factors[f]["codes"][i] for i in range(n) if all(factors[g]["codes"][i] == v for g, v in zip(outer, at))})
        out += [(f, level, levels[-1], list(zip(outer, at))) for level in levels[:-1]]
    return out


def value(column, level_of, value_of):
    """A column of the fixed part at a setting."""
    _, parts, covariates = column
    v = Fraction(1)
    for f, level, last, within in parts:
        at = level_of(f)
        v *= 0 if any(level_of(g) != lv for g, lv in within) else 1 if at == level else -1 if at == last else 0
    for f in covariates:
        v *= value_of(f)
    return v


# The values exactly as the doubles they are, scaled by powers of two when very large or small, and
# the response less its first value, so that values far from 0 lose no digits.
sy = scale_of(y)
sx = [scale_of(col["values"]) for col in continuous]
origin = Fraction(y[0])
Y = [(Fraction(v) - origin) * Fraction(2) ** sy for v in y]
X = [[Fraction(v) * Fraction(2) ** k for v in col["values"]] for col, k in zip(continuous, sx)]
columns = [(None, [], [])]
for t in fixed:
    for parts in itertools.product(*[own_columns(f - c) for f in terms[t] if f >= c]):
        columns.append((t, list(parts), [f for f in terms[t] if f < c]))
design = [[value(col, lambda f: factors[f]["codes"][i], lambda f: X[f][i]) for i in range(n)] for col in columns]
columns, design = zip(*[(col, v) for col, v in zip(columns, design) if any(v)])

# The fixed part made orthogonal, column by column, in exact fractions (Gram and Schmidt): each column
# less its projections on the ones before it, d their squared lengths; an aliased column is left out.
keep, basis, d, into = [], [], [], []
for j, column in enumerate(design):
    mean = sum(column) / n
    size = sum(v * v for v in column) if j == 0 else sum((v - mean) ** 2 for v in column)
    shares = [sum(v * w for v, w in zip(column, b)) / length for b, length in zip(basis, d)]
    left = [v - sum(r * b[i] for r, b in zip(shares, basis)) for i, v in enumerate(column)]
    rest = sum(v * v for v in left)
    if size == 0 or rest <= ALIAS * size:
        continue
    keep.append(j)
    basis.append(left)
    d.append(rest)
    into.append(shares)
p = len(keep)
nu = n - p
lengths = [root(v) for v in d]


def combination(x0):
    """The combination of the orthogonal, unit columns that gives x0'b, x0 over the columns kept."""
    l = []
    for j in range(p):
        l.append(Fraction(x0[j]) - sum(into[j][i] * l[i] for i in range(j)))
    return np.array([float(v) / length for v, length in zip(l, lengths)])


# The random terms' levels in the data, and each row's (all the terms' levels numbered through).
levels, of, starts = [], [], [0]
for t in random:
    rows_t = [tuple(factors[g]["codes"][i] for g in inside[t]) for i in range(n)]
    levels.append(sorted(set(rows_t)))
    of.append([starts[-1] + levels[-1].index(r) for r in rows_t])
    starts.append(starts[-1] + len(levels[-1]))
q, R = starts[-1], len(random)

# What is left of y after the fixed part, and the cross products, exact and then rounded once:
# e0 = (I - QQ')y, B = Q'Z, Zs = (I - QQ')Z and G = Zs'Zs, with N = Z'Z.
gamma0 = [sum(v * w for v, w in zip(Y, b)) / length for b, length in zip(basis, d)]  # on the unscaled columns
e0 = np.array([float(v - sum(g * b[i] for g, b in zip(gamma0, basis))) for i, v in enumerate(Y)])
sums = [[Fraction(0)] * q for _ in range(p)]
N = np.zeros((q, q))
for i in range(n):
    at = [column[i] for column in of]
    for j in at:
        for a in range(p):
            sums[a][j] += basis[a][i]
        for k in at:
            N[j, k] += 1
shares = [[v / length for v in row] for row, length in zip(sums, d)]
G = np.array([[float(int(N[j, k]) - sum(shares[a][j] * sums[a][k] for a in range(p))) for k in range(q)] for j in range(q)])
B = np.array([[float(v) / length for v in row] for row, length in zip(sums, lengths)])
Q = np.array([[float(b[i]) / length for b, length in zip(basis, lengths)] for i in range(n)])
Zs = -Q @ B
for i in range(n):
    Zs[i, [column[i] for column in of]] += 1
size = nu if method == "reml" else n


# ---- The likelihood, profiled over the error's variance -------------------------------------------


def working(theta):
    """The random levels of the terms above 0, the roots of their ratios to the error's variance, and
    where each such term's levels lie among them."""
    active = np.concatenate([np.arange(starts[r], starts[r + 1]) for r in range(R) if theta[r] > 0] or [np.zeros(0, int)]).astype(int)
    ratio = np.concatenate([np.full(starts[r + 1] - starts[r], theta[r]) for r in range(R) if theta[r] > 0] or [np.zeros(0)])
    blocks, at = [], 0
    for r in range(R):
        if theta[r] > 0:
            blocks.append(slice(at, at + starts[r + 1] - starts[r]))
            at += starts[r + 1] - starts[r]
    return active, ratio, blocks


def middle(A, active, ratio):
    """(I + D^½AD^½)^-1 and ln|I + D^½AD^½|."""
    half = np.sqrt(ratio)
    M = np.eye(len(active)) + half[:, None] * A[np.ix_(active, active)] * half
    low = np.linalg.cholesky(M)
    inv_low = np.linalg.inv(low)
    return inv_low.T @ inv_low, 2 * math.fsum(np.log(np.diag(low)))


def shrunk(active, ratio, inv):
    """The random effects b = DZs'Py and the residuals Py = e0 - Zs b they leave, corrected twice, so
    that y'Py = |Py|^2 + b'D^-1b, a sum of squares, keeps its digits when the error is small."""
    half, Z_on = np.sqrt(ratio), Zs[:, active]
    b, left = np.zeros(len(active)), e0
    for _ in range(3):
        b = b + half * (inv @ (half * (Z_on.T @ left - b / ratio)))
        left = e0 - Z_on @ b
    return b, left


def profile(theta, derivatives=False):
    """size·ln(y'Py) + ln|H| + ln|X'H^-1X| (maximum likelihood leaves the last out), up to a constant,
    with its gradient and Hessian in theta over the terms above 0."""
    active, ratio, blocks = working(theta)
    half = np.sqrt(ratio)
    inv, log_det = middle(G, active, ratio)
    b, left = shrunk(active, ratio, inv)
    quad = left @ left + b @ (b / ratio)
    if method == "ml":
        inv_ml, log_det = middle(N, active, ratio)
    f = size * math.log(quad) + log_det
    if not derivatives:
        return f
    eye = np.eye(len(active))
    T = (eye - inv) / half[:, None] / half
    u = b / ratio
    traced = T if method == "reml" else (eye - inv_ml) / half[:, None] / half
    k = len(blocks)
    lengths_u = [u[b] @ u[b] for b in blocks]
    gradient = np.array([np.trace(traced[b, b]) - size * v / quad for b, v in zip(blocks, lengths_u)])
    hessian = np.array([[2 * size * (u[a] @ T[a, b] @ u[b]) / quad - size * lengths_u[i] * lengths_u[j] / quad**2 - np.sum(traced[a, b] ** 2)
                         for j, b in enumerate(blocks)] for i, a in enumerate(blocks)]).reshape(k, k)
    return f, gradient, hessian


def optimum():
    """The ratios of the random terms' variances to the error's with the largest likelihood: from many
    starts by L-BFGS-B, the terms whose variance is worth nothing set to 0, then Newton's method in
    their logarithms down to rounding."""
    natural = np.array([np.trace(G[starts[r]:starts[r + 1], starts[r]:starts[r + 1]]) / (starts[r + 1] - starts[r]) for r in range(R)])

    def target(v):
        theta = np.maximum(v, 1e-12) / natural
        f, gradient, _ = profile(theta, True)
        return f, gradient / natural

    best = None
    grid = [1e-2, 1.0, 100.0] if R <= 3 else [0.1, 10.0]
    for start in itertools.islice(itertools.product(grid, repeat=R), 64):
        found = optimize.minimize(target, start, jac=True, method="L-BFGS-B", bounds=[(0, None)] * R)
        if best is None or found.fun < best.fun - 1e-9:
            best = found
    theta = newton(np.maximum(best.x, 1e-12) / natural)
    for r in range(R):
        without = theta.copy()
        without[r] = 0
        if theta[r] > 0 and profile(without) <= profile(theta) + 1e-8:
            theta = newton(without)
    return theta


def newton(theta):
    f = profile(theta)
    before = math.inf
    for _ in range(100):
        on = np.flatnonzero(theta > 0)
        if len(on) == 0:
            break
        _, gradient, hessian = profile(theta, True)
        t = theta[on]
        slope = gradient * t
        bend = hessian * np.outer(t, t) + np.diag(slope)
        values, vectors = np.linalg.eigh(bend)
        step = -vectors @ (vectors.T @ slope / np.maximum(np.abs(values), 1e-8))
        step *= min(1, 3 / max(np.max(np.abs(step)), 1e-300))
        largest = np.max(np.abs(step))
        if largest < 1e-6:  # near the optimum the steps shrink to rounding, which f no longer shows
            if largest >= 0.5 * before or largest == 0:
                break
            before = largest
            theta = theta.copy()
            theta[on] = t * np.exp(step)
            continue
        while True:
            trial = theta.copy()
            trial[on] = np.clip(t * np.exp(step), 1e-14, None)
            value_there = profile(trial)
            if value_there <= f + 1e-10 or np.max(np.abs(step)) < 1e-9:
                break
            step /= 2
        theta, f = trial, value_there
    return theta


theta = optimum()

# ---- The fitted model, in units of the error's variance -------------------------------------------
active, ratio, blocks = working(theta)
on = [r for r in range(R) if theta[r] > 0]
inv, log_det = middle(G, active, ratio)
half = np.sqrt(ratio)
eye = np.eye(len(active))
effects, left = shrunk(active, ratio, inv)
quad = left @ left + effects @ (effects / ratio)  # y'Py, and with P² and P³ below (PHP = P)
error = quad / size
once = inv * half / half[:, None]  # I - Z'PZD, which takes Z'PZ and Z'Py to Z'P²Z and Z'P²y
T = (eye - inv) / half[:, None] / half  # Z'PZ
T2 = once @ T
T3 = once @ T2
u = effects / ratio  # Z'Py
u2 = once @ u
quad2 = left @ left
quad3 = quad2 - u2 @ effects
traced, traced2 = T, T2
if method == "ml":
    inv_ml, log_det = middle(N, active, ratio)
    traced = (eye - inv_ml) / half[:, None] / half
    traced2 = inv_ml * half / half[:, None] @ traced
minus_two_log_l = size * (math.log(error) + 1 + math.log(2 * math.pi)) + log_det + (math.fsum(math.log(v) for v in lengths) * 2 if method == "reml" else 0)
# The observed information of the components (the error's first), times the error's variance squared.
k = len(on) + 1
information = np.zeros((k, k))
trace1 = size - sum(theta[r] * np.trace(traced[b, b]) for r, b in zip(on, blocks))
trace2 = trace1 - sum(theta[r] * np.trace(traced2[b, b]) for r, b in zip(on, blocks))
information[0, 0] = quad3 / error - trace2 / 2
for i, a in enumerate(blocks, 1):
    information[0, i] = information[i, 0] = u2[a] @ u[a] / error - np.trace(traced2[a, a]) / 2
    for j, b in enumerate(blocks, 1):
        information[i, j] = u[a] @ T[a, b] @ u[b] / error - np.sum(traced[a, b] ** 2) / 2
unit = 1 / np.sqrt(np.diag(information))
covariance = np.linalg.inv(information * np.outer(unit, unit)) * np.outer(unit, unit)

# The fixed part: the coefficients of the orthogonal columns, their covariance C, its derivatives in
# the components (spreads), and Kenward and Roger's adjustment of it.
BA = B[:, active]
S = half[:, None] * inv * half
C = np.eye(p) + BA @ S @ BA.T
A = BA @ S / ratio
BD = BA * ratio
gamma = np.array([float(g) * length for g, length in zip(gamma0, lengths)]) - BA @ effects
spreads = [np.eye(p) + BD @ T2 @ BD.T] + [A[:, b] @ A[:, b].T for b in blocks]
extra = covariance[0, 0] * (BD @ T3 @ BD.T)
for i, a in enumerate(blocks, 1):
    part = BD @ T2[:, a] @ A[:, a].T
    extra = extra - covariance[0, i] * (part + part.T)
    for j, b in enumerate(blocks, 1):
        extra = extra + covariance[i, j] * (A[:, a] @ T[a, b] @ A[:, b].T)
C_adjusted = C + extra + extra.T if test == "kenwardRoger" else C


def back(v, power=0):
    """A value in the units the data were given in."""
    return finite(math.ldexp(float(v), power - sy)) if math.isfinite(v) else None


def level_back(v):
    """A fitted value: the response's first value put back."""
    return to_float(Fraction(float(v)) * Fraction(2) ** -sy + origin) if math.isfinite(v) else None


def satterthwaite(variance, g):
    """2v²/(g'Wg), the degrees of freedom of a variance v with the derivatives g in the components."""
    return 2 * variance**2 / (g @ covariance @ g)


def fixed_estimate(l):
    """A combination of the orthogonal columns: its value, standard error and degrees of freedom."""
    variance = l @ C @ l
    g = np.array([l @ s @ l for s in spreads])
    return l @ gamma, math.sqrt(error * (l @ C_adjusted @ l)), satterthwaite(variance, g)


def predict_at(l, at, single=False):
    """The fixed combination plus the effects of the random levels `at` (one of a term's levels in the
    data, by its place, "new", or None to leave the term out): the value, the standard error of its
    prediction (of a single new value if asked) and its degrees of freedom."""
    z = -(BA.T @ l)
    variance, total = l @ l, l @ gamma
    g = np.zeros(k)
    for i, (r, b) in enumerate(zip(on, blocks), 1):
        if at[r] == "new":
            variance += theta[r]
            g[i] = 1
        elif at[r] is not None:
            z[b.start + at[r]] += 1
            total += effects[b.start + at[r]]
    mu = S @ z
    variance += z @ mu
    for i, (r, b) in enumerate(zip(on, blocks), 1):
        g[i] += mu[b] @ mu[b] / theta[r] ** 2
    kept = l - BA @ mu
    g[0] = kept @ kept + 2 * (BA.T @ kept) @ mu + mu @ N[np.ix_(active, active)] @ mu
    if single:
        variance += 1
        g[0] += 1
    return total, math.sqrt(error * variance), satterthwaite(variance, g)


def summary(value_, se, df):
    t = value_ / se if se > 0 else None
    half_ = -stats.t.ppf((1 - confidence) / 2, df) * se
    return t, None if t is None else float(2 * stats.t.sf(abs(t), df)), half_


# ---- What the analysis reports --------------------------------------------------------------------
z95 = stats.norm.ppf(1 - (1 - confidence) / 2)
total_ratio = 1 + math.fsum(theta)


def component(v, place):
    """A variance component, v its ratio to the error's variance."""
    se = math.sqrt(covariance[place, place])
    share = z95 * se / v
    unscaled = lambda x: back(math.ldexp(x, -sy))
    return {"variance": unscaled(error * v), "share": float(v / total_ratio), "se": unscaled(error * se), "z": float(v / se), "p": float(stats.norm.sf(v / se)),
            "lower": unscaled(error * v * math.exp(-share)), "upper": unscaled(error * v * math.exp(share))}


zero = {"variance": 0.0, "share": 0.0, "se": None, "z": None, "p": None, "lower": None, "upper": None}
random_terms = [{"term": t, "factors": inside[t], "levels": len(levels[r]), **(component(theta[r], on.index(r) + 1) if r in on else zero)} for r, t in enumerate(random)]

# −2 ln L in the data's own units, AICc and BIC (a component at 0 is not counted).
shifts = [sum(sx[f] for f in columns[j][2]) for j in keep]
minus_two_log_l += -2 * math.log(2) * (size * sy + (sum(shifts) if method == "reml" else 0))
count = len(on) + 1 + (0 if method == "reml" else p)
aicc = minus_two_log_l + 2 * count * size / (size - count - 1) if size - count - 1 > 0 else None
bic = minus_two_log_l + count * math.log(size)

# The coefficients of the columns as they are.
coefficients = []
for j, (t, parts, _) in enumerate(columns):
    entry = {"term": t, "parts": [{"factor": f, "level": level, "within": [list(pair) for pair in within]} for f, level, _, within in parts], "aliased": j not in keep}
    if j in keep:
        value_, se, df = fixed_estimate(combination([int(a == keep.index(j)) for a in range(p)]))
        power = sum(sx[f] for f in columns[j][2])
        if j == 0:  # the constant, against 0: the response's first value put back
            whole = float(Fraction(value_) + origin * Fraction(2) ** sy)
            t_, p_, half_ = summary(whole, se, df)
            entry.update({"coef": level_back(value_), "se": back(se), "df": finite(df), "t": t_, "p": p_, "lower": level_back(value_ - half_), "upper": level_back(value_ + half_)})
        else:
            t_, p_, half_ = summary(value_, se, df)
            entry.update({"coef": back(value_, power), "se": back(se, power), "df": finite(df), "t": t_, "p": p_, "lower": back(value_ - half_, power), "upper": back(value_ + half_, power)})
    else:
        entry.update(dict.fromkeys(["coef", "se", "df", "t", "p", "lower", "upper"]))
    coefficients.append(entry)


def f_test(t):
    """A fixed term's F test, by Kenward and Roger's method or Satterthwaite's."""
    own = [keep.index(j) for j in keep if columns[j][0] == t]
    l = len(own)
    if l == 0:
        return {"term": t, "df": 0, "denDf": None, "f": None, "p": None}
    L = np.array([combination([int(a == place) for a in range(p)]) for place in own])
    phi, shown, b = L @ C @ L.T, L @ C_adjusted @ L.T, L @ gamma
    unit_ = 1 / np.sqrt(np.diag(shown))
    F = (b * unit_) @ np.linalg.solve(shown * np.outer(unit_, unit_), b * unit_) / (error * l)
    if test == "satterthwaite" or l == 1:
        values, vectors = np.linalg.eigh(phi)
        dfs = [satterthwaite(v, np.array([x @ L @ s @ L.T @ x for s in spreads])) for v, x in zip(values, vectors.T)]
        expected = sum(v / (v - 2) for v in dfs if v > 2)
        m = dfs[0] if l == 1 else 2 * expected / (expected - l) if expected > l else math.nan
    else:
        inv_low = np.linalg.inv(np.linalg.cholesky(phi))
        parts = [inv_low @ L @ s @ L.T @ inv_low.T for s in spreads]
        a1 = sum(covariance[i, j] * np.trace(parts[i]) * np.trace(parts[j]) for i in range(k) for j in range(k))
        a2 = sum(covariance[i, j] * np.sum(parts[i] * parts[j]) for i in range(k) for j in range(k))
        g = ((l + 1) * a1 - (l + 4) * a2) / ((l + 2) * a2)
        under = 3 * l + 2 * (1 - g)
        c1, c2, c3 = g / under, (l - g) / under, (l + 2 - g) / under
        bb = (a1 + 6 * a2) / (2 * l)
        # ρ is the ratio of V*/(2E*²), E* = 1/(1 - A₂/l), and m = 4 + (l + 2)/(lρ - 1).
        top, bottom = (1 - a2 / l) ** 2 * (1 + c1 * bb), (1 - c2 * bb) ** 2 * (1 - c3 * bb)
        m = 4 + (l + 2) * bottom / (top - bottom)
        F *= (1 - a2 / l) * m / (m - 2) if m > 2 and a2 < l else 1.0
    m = float(m)
    if not m > 0:
        # Too few degrees of freedom in every direction for an F distribution to be matched.
        return {"term": t, "df": l, "denDf": None, "f": float(F), "p": None}
    return {"term": t, "df": l, "denDf": m, "f": float(F), "p": float(stats.f.sf(F, l, m))}


tests = [f_test(t) for t in fixed]

# The best linear unbiased predictions of the random levels.
blups = []
for r, t in enumerate(random):
    for place, own in enumerate(levels[r]):
        entry = {"term": t, "levels": list(own), "effect": 0.0, **dict.fromkeys(["se", "df", "t", "p", "lower", "upper"])}
        if r in on:
            value_, se, df = predict_at(np.zeros(p), [place if s == r else None for s in range(R)])
            t_, p_, half_ = summary(value_, se, df)
            entry.update({"effect": back(value_), "se": back(se), "df": finite(df), "t": t_, "p": p_, "lower": back(value_ - half_), "upper": back(value_ + half_)})
        blups.append(entry)

# Each row: what is left after the fixed part and the random levels, and after the fixed part alone.
marginal = e0 + Q @ (BA @ effects)
Z = np.zeros((n, len(active)))
for r, b in zip(on, blocks):
    for i in range(n):
        Z[i, b.start + of[r][i] - starts[r]] = 1
residual = marginal - Z @ effects
D = Z - Q @ BA
left = 1 - np.sum(Q * Q, axis=1) - np.sum(D @ S * D, axis=1)
standardized = [float(e / math.sqrt(error * v)) if v > 1e-12 else None for e, v in zip(residual, left)]
mean = sum(Y) / n
ratio_left = math.fsum(residual**2) / float(sum((v - mean) ** 2 for v in Y))
if abs(ratio_left - 1) < 1e-14:  # fits that are the mean itself explain nothing
    ratio_left = 1.0
fits = [to_float(Fraction(v) - Fraction(float(e)) * Fraction(2) ** -sy) for v, e in zip(y, residual)]
unusual = [{"row": rows[i], "value": y[i], "fit": fits[i], "residual": back(residual[i]), "standardized": standardized[i]}
           for i in range(n) if standardized[i] is not None and abs(standardized[i]) > 2]



# ---- The studentized range, for Tukey's comparisons ------------------------------------------------


def range_tail(w, k):
    """P(R > w) for the range of k standard normal values, its upper tail integrated directly."""
    if w <= 0:
        return 1.0

    def f(z_):
        up = special.ndtr(-z_)
        if up == 0:
            return 0.0
        r = special.ndtr(-z_ - w) / up
        spread = 1.0 if r >= 1 else -math.expm1((k - 1) * math.log1p(-r))
        return math.exp(-z_ * z_ / 2) / math.sqrt(2 * math.pi) * up ** (k - 1) * spread

    middle_ = -w / 2
    edges = [-math.inf, middle_ - 8, middle_, middle_ + 8, math.inf]
    return k * math.fsum(integrate.quad(f, a, b, epsabs=0, epsrel=2e-14, limit=200, full_output=1)[0] for a, b in zip(edges, edges[1:]))


def range_sf(q_, k, df):
    """P(Q > q) for the studentized range of k means; with 2 means Q is |T|*sqrt(2) exactly. Integrated
    over the scale's density here, since SciPy's studentized_range.sf, 1 minus its distribution function,
    loses digits in the far tail."""
    if k == 2:
        return 2 * stats.t.sf(q_ / root2, df)
    if q_ <= 0:
        return 1.0
    half_ = df / 2
    log_c = math.log(2) + half_ * math.log(half_) - special.gammaln(half_)

    def g(s_):
        if s_ <= 0:
            return 0.0
        return math.exp(log_c + (df - 1) * math.log(s_) - half_ * s_ * s_) * range_tail(q_ * s_, k)

    sd = 1 / math.sqrt(2 * df)
    points = sorted({m / q_ for m in (1, 2, 4, 8, 16)} | {1 + j * sd for j in (-6, -3, -1, 0, 1, 3, 6, 12) if 1 + j * sd > 0})
    edges = [0.0] + points + [math.inf]
    return math.fsum(integrate.quad(g, a, b, epsabs=0, epsrel=2e-14, limit=200, full_output=1)[0] for a, b in zip(edges, edges[1:]))


@functools.cache
def range_isf(tail, k, df):
    """Tukey's critical value, the q with P(Q > q) = tail: a Newton step on range_sf from SciPy's."""
    if k == 2:
        return root2 * -stats.t.ppf(tail / 2, df)
    q_ = float(stats.studentized_range.ppf(1 - tail, k, df))
    return q_ + (range_sf(q_, k, df) - tail) / float(stats.studentized_range.pdf(q_, k, df))


def letters(index):
    """A, B, ..., Z, AA, AB, ... as a spreadsheet's columns."""
    out = ""
    index += 1
    while index:
        index, rest_ = divmod(index - 1, 26)
        out = chr(65 + rest_) + out
    return out


def grouping(means_, pairs, alpha):
    """Each level's letters (Piepho's insert-and-absorb algorithm): two levels share a letter
    exactly when their difference is not significant at alpha. None past 200 columns of letters."""
    order = sorted(range(len(means_)), key=lambda i: (-means_[i], i))
    rank = {level: r for r, level in enumerate(order)}
    significant = sorted((min(rank[i], rank[j]), max(rank[i], rank[j])) for i, j, pv in pairs if pv < alpha)
    kept = [list(range(len(means_)))]
    for a, b in significant:
        split = []
        for column in kept:
            if a in column and b in column:
                split += [[x for x in column if x != b], [x for x in column if x != a]]
            else:
                split.append(column)
        kept = [col for i, col in enumerate(split)
                if not any(set(col) <= set(o) and (len(col) < len(o) or j < i) for j, o in enumerate(split) if j != i)]
        if len(kept) > 200:
            return None
    kept.sort()
    separator = " " if len(kept) > 26 else ""
    return [separator.join(letters(col) for col, column in enumerate(kept) if rank[level] in column) for level in range(len(means_))]


# The fitted means of the fixed terms with no covariate: at each combination of their factors' levels
# in the data, the other factors' columns at 0 (their levels weighed alike), each covariate at its mean.
means = comparisons = None
if (want_means or want_comparisons) and p == len(columns):
    centers = [sum(col) / n for col in X]
    means, comparisons = [], []
    for t in fixed:
        if terms[t][0] < c:
            continue
        own = inside[t]
        seen = {f: {tuple(factors[g]["codes"][i] for g in span[f]) for i in range(n)} for f in own}
        entries, combos = [], []
        for at in itertools.product(*[range(len(factors[f]["levels"])) for f in own]):
            level_of = dict(zip(own, at))
            if any(tuple(level_of[g] for g in span[f]) not in seen[f] for f in own):
                continue
            l = combination([value(columns[j], level_of.get, centers.__getitem__) for j in keep])
            value_, se, df = fixed_estimate(l)
            half_ = summary(value_, se, df)[2]
            entries.append({"levels": list(at), "mean": level_back(value_), "se": back(se), "df": finite(df), "lower": level_back(value_ - half_), "upper": level_back(value_ + half_)})
            combos.append(l)
        if len(entries) > 200:
            continue
        means.append({"term": t, "factors": own, "means": entries})
        if len(own) != 1:
            continue
        pairs = []
        for i in range(len(combos)):
            for j in range(i + 1, len(combos)):
                diff, se, df = fixed_estimate(combos[j] - combos[i])
                half_ = range_isf(1 - confidence, len(combos), df) * se / root2
                pairs.append({"i": i, "j": j, "diff": back(diff), "se": back(se), "lower": back(diff - half_), "upper": back(diff + half_),
                              "t": float(diff / se), "p": range_sf(abs(diff / se) * root2, len(combos), df), "df": finite(df)})
        comparisons.append({"term": t, "factor": own[0], "pairs": pairs,
                            "grouping": grouping([entry["mean"] for entry in entries], [(pair["i"], pair["j"], pair["p"]) for pair in pairs], 1 - confidence)})

# The rows to predict: with the random levels the data have, and a new level's own variance added.
predictions = None
if predict is not None:
    farthest = max(np.sum(Q * Q, axis=1))
    predictions = []
    for i, row in enumerate(predict["rows"]):
        level_of = lambda f: predict["factors"][f][i]
        l = combination([value(columns[j], level_of, lambda f: Fraction(predict["continuous"][f][i]) * Fraction(2) ** sx[f]) for j in keep])
        at = []
        for r, t in enumerate(random):
            own = tuple(level_of(g) for g in inside[t])
            at.append(levels[r].index(own) if own in levels[r] else "new")
        value_, se, df = predict_at(l, at)
        half_ = summary(value_, se, df)[2]
        wide = summary(value_, *predict_at(l, at, single=True)[1:])[2]
        predictions.append({"row": row, "fit": level_back(value_), "marginal": level_back(l @ gamma), "se": back(se), "df": finite(df),
                            "lower": level_back(value_ - half_), "upper": level_back(value_ + half_),
                            "piLower": level_back(value_ - wide), "piUpper": level_back(value_ + wide),
                            "newLevel": "new" in at, "beyond": bool(l @ l > farthest * (1 + 1e-9))})

result = {
    "n": n, "rank": p, "random": random_terms, "error": component(1.0, 0), "total": back(math.ldexp(error * total_ratio, -sy)),
    "minusTwoLogL": float(minus_two_log_l), "aicc": aicc, "bic": bic,
    "s": back(math.sqrt(error)), "rSquared": float(1 - ratio_left), "rSquaredAdj": float(1 - ratio_left * (n - 1) / nu),
    "tests": tests, "coefficients": coefficients, "effects": blups,
    "fits": fits, "residuals": [back(e) for e in residual], "standardized": standardized,
    "marginal": [to_float(Fraction(v) - Fraction(float(e)) * Fraction(2) ** -sy) for v, e in zip(y, marginal)],
    "unusual": unusual, "means": means if want_means else None, "comparisons": comparisons if want_comparisons else None, "predictions": predictions,
}
names = [col["name"] for col in continuous] + [f["name"] for f in factors]
for entry in random_terms:
    shown = "beyond the doubles" if entry["variance"] is None else format(entry["variance"], ".6g")
    print(f"Variance of {'*'.join(names[f] for f in terms[entry['term']])}: {shown} ({100 * entry['share']:.2f}%)")
print(f"S = {result['s']:.6g}" if result["s"] is not None else "S is beyond the doubles")
for entry in tests:
    if entry["p"] is not None:
        print(f"{'*'.join(names[f] for f in terms[entry['term']])}: F = {entry['f']:.6g} on {entry['df']} and {entry['denDf']:.4g}, p = {entry['p']:.4g}")
"#;

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

fn py_whole(values: &[usize]) -> String {
    format!("[{}]", values.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))
}

/// The rows to predict at: each covariate's values, each factor's level among those fitted (none for
/// a random factor's level the rows fitted do not have) with its name, and the rows' numbers.
struct New {
    x: Vec<Vec<f64>>,
    codes: Vec<Vec<Option<usize>>>,
    names: Vec<Vec<String>>,
    rows: Vec<usize>,
}

/// The run of the mixed effects model: its Python, its meta and the engine's input.
pub fn mixed_script(worksheet: &Worksheet, settings: &MixedSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let c = settings.covariates.len();
    let columns: Vec<usize> = settings.fixed.iter().chain(&settings.random).copied().collect();
    if settings.random.is_empty() {
        return Err(
            "A mixed effects model needs at least one random factor; with fixed factors alone, use the general linear model.".to_owned()
        );
    }
    // The nesting, by the factors' places.
    let place = |column: usize| columns.iter().position(|&c| c == column);
    let mut nested = vec![Vec::new(); columns.len()];
    for &(factor, within) in &settings.nested {
        let (Some(f), Some(g)) = (place(factor), place(within)) else {
            return Err("Each nested factor, and the one it is nested in, must be among the factors.".to_owned());
        };
        if !nested[f].contains(&g) {
            nested[f].push(g);
        }
    }
    let above = enclosing(&nested).ok_or("A factor cannot be nested in itself, directly or through another.")?;
    let groups: Vec<_> = columns
        .iter()
        .map(|&column| group_index(worksheet, Some(column), regional, natural).ok_or("A factor is not in the worksheet."))
        .collect::<Result<_, _>>()?;
    let names: Vec<String> = groups.iter().map(|group| group.name.clone()).collect();
    let covariate_names: Vec<String> = settings.covariates.iter().map(|&column| variable_name(worksheet, column)).collect();
    // The terms: a chosen one's predictors in the model's order.
    let terms = if settings.model == "chosen" {
        let mut terms: Vec<Vec<usize>> = Vec::new();
        for term in &settings.terms {
            let mut places = term
                .iter()
                .map(|&column| settings.covariates.iter().position(|&v| v == column).or_else(|| place(column).map(|f| c + f)))
                .collect::<Option<Vec<usize>>>()
                .ok_or("Each term chosen must be of the model's own factors and covariates.")?;
            places.sort_unstable();
            places.dedup();
            let of: Vec<usize> = places.iter().filter(|&&f| f >= c).map(|&f| f - c).collect();
            if of.iter().any(|f| of.iter().any(|g| above[*f].contains(g))) {
                return Err("A factor and one it is nested in make no interaction: leave that term out.".to_owned());
            }
            let random = |f: usize| settings.random.contains(&columns[f]);
            if places.len() > of.len() && of.iter().any(|&f| random(f) || above[f].iter().any(|&g| random(g))) {
                return Err("A covariate cannot cross a random factor here: leave that term out.".to_owned());
            }
            if !terms.contains(&places) {
                terms.push(places);
            }
        }
        // The smaller terms first, each size in the predictors' order.
        terms.sort_by(|a, b| a.len().cmp(&b.len()).then(a.cmp(b)));
        terms
    } else {
        mixed_terms(&settings.model, c, &above)
            .ok_or("The model must be the main effects, two-way interactions, every interaction or the terms chosen.")?
    };
    if terms.is_empty() {
        return Err("Choose at least one term.".to_owned());
    }

    // The rows with every value.
    let response = values_of(worksheet, settings.response);
    let covariates: Vec<_> = settings.covariates.iter().map(|&column| values_of(worksheet, column)).collect();
    let complete = |i: usize| {
        covariates.iter().all(|column| column.get(i).and_then(finite).is_some())
            && groups.iter().all(|group| group.of.get(i).copied().flatten().is_some())
    };
    let used: Vec<usize> = (0..response.len()).filter(|&i| response.get(i).and_then(finite).is_some() && complete(i)).collect();
    let y: Vec<f64> = used.iter().filter_map(|&i| finite(&response[i])).collect();
    let x: Vec<Vec<f64>> = covariates.iter().map(|column| used.iter().filter_map(|&i| finite(&column[i])).collect()).collect();
    let present: Vec<Vec<usize>> = groups
        .iter()
        .map(|group| {
            let mut present: Vec<usize> = used.iter().filter_map(|&i| group.of[i]).collect();
            present.sort_unstable();
            present.dedup();
            present
        })
        .collect();
    for (f, present) in present.iter().enumerate() {
        let most = if f < settings.fixed.len() { MOST_FIXED_LEVELS } else { MOST_RANDOM_LEVELS };
        if present.len() > most {
            return Err(format!("{} has {} levels, and here a factor may have at most {most}.", names[f], present.len()));
        }
    }
    let codes: Vec<Vec<usize>> = groups
        .iter()
        .zip(&present)
        .map(|(group, present)| used.iter().filter_map(|&i| group.of[i]).map(|g| present.binary_search(&g).unwrap_or(0)).collect())
        .collect();
    let levels: Vec<Vec<String>> =
        groups.iter().zip(&present).map(|(group, present)| present.iter().map(|&g| group.labels[g].clone()).collect()).collect();
    let is_random: Vec<bool> = (0..columns.len()).map(|f| f >= settings.fixed.len()).collect();
    let mut meta = json!({
        "response": variable_name(worksheet, settings.response),
        "continuous": covariate_names,
        "categorical": (0..columns.len()).map(|f| json!({ "name": names[f], "levels": levels[f], "random": is_random[f] })).collect::<Vec<_>>(),
        "above": above,
        "terms": terms,
        "model": settings.model,
        "method": settings.method,
        "test": settings.test,
        "means": settings.means,
        "comparisons": settings.comparisons,
        "residuals": settings.residuals,
        "decimals": data_decimals(response.iter()),
        "level": js::number(&js::to_precision(100.0 * settings.level, 12)),
    });
    let labels: Vec<String> = terms.iter().map(|term| term_label(&meta, term)).collect();
    // A random term with a row for each of its levels is the error itself: said here, so that the dialog
    // can say it before anything runs.
    for (term, label) in terms.iter().zip(&labels) {
        let mut inside: Vec<usize> = term.iter().filter(|&&f| f >= c).flat_map(|&f| above[f - c].iter().copied().chain([f - c])).collect();
        inside.sort_unstable();
        inside.dedup();
        if !inside.iter().any(|&f| is_random[f]) || used.is_empty() {
            continue;
        }
        let mut seen: Vec<Vec<usize>> = (0..used.len()).map(|i| inside.iter().map(|&f| codes[f][i]).collect()).collect();
        seen.sort_unstable();
        seen.dedup();
        if seen.len() == used.len() {
            return Err(format!(
                "Each level of the random term {label} has a single row, so its variance can't be told from the error's: choose the terms and leave it out, or repeat its settings."
            ));
        }
    }

    // The rows to predict at.
    let new = settings.predict.then(|| {
        let end = covariates.iter().map(|column| column.len()).chain(groups.iter().map(|group| group.of.len())).max().unwrap_or(0);
        let mut new = New {
            x: vec![Vec::new(); c],
            codes: vec![Vec::new(); columns.len()],
            names: vec![Vec::new(); columns.len()],
            rows: Vec::new(),
        };
        for i in (0..end).filter(|&i| response.get(i).and_then(finite).is_none() && complete(i)) {
            for (to, column) in new.x.iter_mut().zip(&covariates) {
                to.extend(finite(&column[i]));
            }
            for (f, group) in groups.iter().enumerate() {
                let g = group.of[i].unwrap_or(0);
                let code = present[f].binary_search(&g).ok();
                if code.is_none() && !is_random[f] {
                    return Err(format!(
                        "Row {} has {} = {}, a level not in the rows fitted, so the model cannot predict there.",
                        i + 1,
                        names[f],
                        group.labels[g]
                    ));
                }
                new.codes[f].push(code);
                new.names[f].push(group.labels[g].clone());
            }
            new.rows.push(i + 1);
        }
        Ok(new)
    });
    let new = new.transpose()?;
    let rows: Vec<usize> = used.iter().map(|i| i + 1).collect();
    let optional = |codes: &Vec<Option<usize>>| {
        format!(
            "[{}]",
            codes.iter().map(|code| code.map_or_else(|| "None".to_owned(), |code| code.to_string())).collect::<Vec<_>>().join(", ")
        )
    };
    let predict_py = new.as_ref().map_or_else(
        || "None".to_owned(),
        |new| {
            format!(
                "{{\"continuous\": [{}], \"factors\": [{}], \"rows\": {}}}",
                new.x.iter().map(|values| py_list(values)).collect::<Vec<_>>().join(", "),
                new.codes.iter().map(optional).collect::<Vec<_>>().join(", "),
                py_whole(&new.rows)
            )
        },
    );
    let name = variable_name(worksheet, settings.response);
    let mut code = format!(
        "# Mixed effects model of {name}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport functools\nimport itertools\nimport math\nfrom fractions import Fraction\n\nimport numpy as np\nfrom scipy import integrate, optimize, special, stats\n\n# The response ({name}) in the rows where every value is present, and each row's place in the worksheet.\ny = {}\nrows = {}\n# The covariates.\ncontinuous = [\n{}\n]\n# The factors: their levels, each row's level, whether they are random and the factors they are nested in.\nfactors = [\n{}\n]\n# The terms: each a list of predictors, the covariates first (0, 1, ...), then the factors.\nterms = {}\nmethod = {}  # restricted maximum likelihood (\"reml\") or maximum likelihood (\"ml\")\ntest = {}  # the fixed terms' tests: \"kenwardRoger\" or \"satterthwaite\"\nconfidence = {}\nwant_means = {}\nwant_comparisons = {}\n# The rows to predict at (None: none): each covariate's values and each factor's level (None: a new one).\npredict = {}\n",
        py_list(&y),
        py_whole(&rows),
        covariate_names
            .iter()
            .zip(&x)
            .map(|(name, values)| format!("    {{\"name\": {}, \"values\": {}}},", json_text(name), py_list(values)))
            .collect::<Vec<_>>()
            .join("\n"),
        (0..columns.len())
            .map(|f| {
                format!(
                    "    {{\"name\": {}, \"levels\": {}, \"codes\": {}, \"random\": {}, \"nested\": {}}},",
                    json_text(&names[f]),
                    json_texts(&levels[f]),
                    py_whole(&codes[f]),
                    py_bool(is_random[f]),
                    py_whole(&nested[f])
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
        serde_json::to_string(&terms).unwrap_or_default(),
        json_text(&settings.method),
        json_text(&settings.test),
        js::number_to_string(settings.level),
        py_bool(settings.means),
        py_bool(settings.comparisons),
        predict_py,
    );
    code.push_str(SCRIPT);
    let mut input = json!({
        "y": y,
        "continuous": x,
        "factors": (0..columns.len())
            .map(|f| json!({ "levels": levels[f], "codes": codes[f], "random": is_random[f], "nested": nested[f] }))
            .collect::<Vec<_>>(),
        "terms": terms,
        "names": labels,
        "method": settings.method,
        "test": settings.test,
        "level": settings.level,
        "means": settings.means,
        "comparisons": settings.comparisons,
        "rows": rows,
    });
    if let Some(new) = &new {
        input["predict"] = json!({ "continuous": new.x, "factors": new.codes, "rows": new.rows });
        meta["predict"] = json!({ "rows": new.rows, "continuous": new.x, "categorical": new.names });
    }
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

pub(crate) fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// A coefficient's name: its term, with the levels of its factors.
pub fn coefficient_label(meta: &Value, coefficient: &Value) -> Value {
    let Some(t) = coefficient["term"].as_u64() else { return p("regConstant") };
    let covariates = meta["continuous"].as_array().map_or(0, Vec::len);
    let term = indices(&meta["terms"][t as usize]);
    let label = term_label(meta, &term);
    let mut own: Vec<(usize, usize)> = Vec::new();
    let mut outer: Vec<(usize, usize)> = Vec::new();
    for part in coefficient["parts"].as_array().into_iter().flatten() {
        own.push((part["factor"].as_u64().unwrap_or(0) as usize, part["level"].as_u64().unwrap_or(0) as usize));
        for pair in part["within"].as_array().into_iter().flatten() {
            if let [f, level] = indices(pair)[..]
                && !outer.contains(&(f, level))
                && !term.contains(&(f + covariates))
            {
                outer.push((f, level));
            }
        }
    }
    if own.is_empty() {
        return json!(label);
    }
    let (inside, levels): (Vec<usize>, Vec<usize>) = outer.into_iter().chain(own).unzip();
    json!(format!("{label} ({})", level_label(meta, &term, &inside, &levels)))
}

/// The mixed effects model's result, from the engine's output and the builder's meta.
pub fn read_mixed(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let random = value["random"].as_array()?;
    let coefficients = value["coefficients"].as_array()?;
    let terms: Vec<Vec<usize>> = meta["terms"].as_array()?.iter().map(indices).collect();
    if random.is_empty() || coefficients.is_empty() {
        return None;
    }
    let label = |t: &Value| t.as_u64().and_then(|t| terms.get(t as usize)).map(|term| term_label(&meta, term)).unwrap_or_default();
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let level = num("number", &meta["level"]);
    let mut tables = Vec::new();

    // The factors: fixed or random, their levels and what they are nested in.
    let factors = meta["categorical"].as_array().cloned().unwrap_or_default();
    tables.push(table(
        p("fitFactorCaption"),
        &[(p("fitFactor"), "text"), (p("mixType"), "text"), (p("fitLevels"), "count"), (p("fitValues"), "text")],
        factors
            .iter()
            .enumerate()
            .map(|(f, factor)| {
                let levels: Vec<String> =
                    factor["levels"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned)).collect();
                let shown = if levels.len() > 30 { format!("{}, …", levels[..30].join(", ")) } else { levels.join(", ") };
                vec![
                    json!(factor_label(&meta, f)),
                    p(if factor["random"].as_bool() == Some(true) { "mixRandom" } else { "mixFixed" }),
                    json!(levels.len()),
                    json!(shown),
                ]
            })
            .collect(),
    ));

    // The variance components.
    let deviation = |variance: &Value| variance.as_f64().map_or(Value::Null, |v| json!(v.sqrt()));
    let component = |name: Value, levels: Value, c: &Value| {
        vec![
            name,
            levels,
            c["variance"].clone(),
            c["share"].as_f64().map_or(Value::Null, |share| json!(100.0 * share)),
            deviation(&c["variance"]),
            c["se"].clone(),
            json!([c["lower"], c["upper"]]),
            c["z"].clone(),
            c["p"].clone(),
        ]
    };
    let mut lines: Vec<Vec<Value>> =
        random.iter().map(|entry| component(json!(label(&entry["term"])), entry["levels"].clone(), entry)).collect();
    lines.push(component(p("regError"), Value::Null, &value["error"]));
    let total = &value["total"];
    lines.push(vec![
        p("regTotal"),
        Value::Null,
        total.clone(),
        json!(100.0),
        deviation(total),
        Value::Null,
        json!([null, null]),
        Value::Null,
        Value::Null,
    ]);
    tables.push(table(
        p("mixedComponentsCaption"),
        &[
            (p("regSource"), "text"),
            (p("fitLevels"), "count"),
            (p("mixVariance"), "sig6"),
            (p("mixedShare"), "fixed2"),
            (p("mixDeviation"), "sig6"),
            (p("mixSeVariance"), "sig4"),
            (m("glmCiHead", &[("level", level.clone())]), "interval:sig6"),
            (p("mixZ"), "fixed2"),
            (p("regP"), "p"),
        ],
        lines,
    ));

    // The model summary.
    let pct = |key: &str| value[key].as_f64().map_or(Value::Null, |r| json!(100.0 * r.max(0.0)));
    tables.push(table(
        p("regSummaryCaption"),
        &[
            (p("regS"), "sig6"),
            (p("regRsq"), "fixed2"),
            (p("regRsqAdj"), "fixed2"),
            (p("mixLogL"), "fixed2"),
            (p("fitAicc"), "fixed2"),
            (p("fitBic"), "fixed2"),
        ],
        vec![vec![
            value["s"].clone(),
            pct("rSquared"),
            pct("rSquaredAdj"),
            value["minusTwoLogL"].clone(),
            value["aicc"].clone(),
            value["bic"].clone(),
        ]],
    ));

    // The fixed terms' tests and the coefficients.
    let tests = value["tests"].as_array().cloned().unwrap_or_default();
    if !tests.is_empty() {
        tables.push(table(
            p("mixTestsCaption"),
            &[(p("regTerm"), "text"), (p("mixNumDf"), "count"), (p("mixDenDf"), "fixed2"), (p("regF"), "fixed2"), (p("regP"), "p")],
            tests
                .iter()
                .map(|t| vec![json!(label(&t["term"])), t["df"].clone(), t["denDf"].clone(), t["f"].clone(), t["p"].clone()])
                .collect(),
        ));
    }
    tables.push(table(
        p("regCoefCaption"),
        &[
            (p("regTerm"), "text"),
            (p("regCoef"), "sig6"),
            (p("regSeCoef"), "sig4"),
            (p("regDf"), "fixed2"),
            (p("regT"), "fixed2"),
            (p("regP"), "p"),
            (m("glmCiHead", &[("level", level.clone())]), "interval:sig6"),
        ],
        coefficients
            .iter()
            .map(|c| {
                vec![
                    coefficient_label(&meta, c),
                    c["coef"].clone(),
                    c["se"].clone(),
                    c["df"].clone(),
                    c["t"].clone(),
                    c["p"].clone(),
                    json!([c["lower"], c["upper"]]),
                ]
            })
            .collect(),
    ));

    // The random effects.
    let inside_of = |t: &Value| random.iter().find(|entry| entry["term"] == *t).map(|entry| indices(&entry["factors"])).unwrap_or_default();
    let effects = value["effects"].as_array().cloned().unwrap_or_default();
    let shown: Vec<&Value> = effects.iter().filter(|e| e["se"].is_number()).collect();
    if !shown.is_empty() {
        tables.push(table(
            p("mixEffectsCaption"),
            &[
                (p("regTerm"), "text"),
                (p("anovaLevel"), "text"),
                (p("mixEffect"), "sig6"),
                (p("mixSeEffect"), "sig4"),
                (p("regDf"), "fixed2"),
                (p("regT"), "fixed2"),
                (p("regP"), "p"),
                (m("glmCiHead", &[("level", level.clone())]), "interval:sig6"),
            ],
            shown
                .iter()
                .take(MOST_EFFECTS)
                .map(|e| {
                    let term = e["term"].as_u64().and_then(|t| terms.get(t as usize)).cloned().unwrap_or_default();
                    vec![
                        json!(label(&e["term"])),
                        json!(level_label(&meta, &term, &inside_of(&e["term"]), &indices(&e["levels"]))),
                        e["effect"].clone(),
                        e["se"].clone(),
                        e["df"].clone(),
                        e["t"].clone(),
                        e["p"].clone(),
                        json!([e["lower"], e["upper"]]),
                    ]
                })
                .collect(),
        ));
    }

    // The fitted means and Tukey's comparisons.
    let mut mean_readings = Vec::new();
    mean_tables(&meta, &value, &mut tables, &mut mean_readings);
    if let Some(mut predicted) = predictions_table(&meta, &value, true) {
        // A row at a new level of a random factor says so in its note.
        for (row, at) in predicted["rows"].as_array_mut().into_iter().flatten().zip(value["predictions"].as_array().into_iter().flatten()) {
            if at["newLevel"].as_bool() == Some(true)
                && let Some(note) = row.as_array_mut().and_then(|row| row.last_mut())
            {
                *note = p(if at["beyond"].as_bool() == Some(true) { "mixBeyondNew" } else { "mixNewLevel" });
            }
        }
        tables.push(predicted);
    }
    let unusual = value["unusual"].as_array().cloned().unwrap_or_default();
    if !unusual.is_empty() {
        tables.push(table(
            p("regUnusualCaption"),
            &[
                (p("regObs"), "count"),
                (m("regName", &[("name", response.clone())]), "sig6"),
                (p("regFit"), "sig6"),
                (p("regResid"), "sig4"),
                (p("regStdResid"), "fixed2"),
            ],
            unusual
                .iter()
                .map(|u| vec![u["row"].clone(), u["value"].clone(), u["fit"].clone(), u["residual"].clone(), u["standardized"].clone()])
                .collect(),
        ));
    }

    // The readings.
    let alpha = crate::views::plain::fit_regression::ALPHA;
    let mut readings = vec![p(if meta["method"] == "ml" { "mixMlNote" } else { "mixRemlNote" })];
    let share = |c: &Value| num("fixed2", &json!(100.0 * c["share"].as_f64().unwrap_or(f64::NAN)));
    for entry in random {
        let name = json!(label(&entry["term"]));
        readings.push(match entry["p"].as_f64() {
            None => m("mixAtZero", &[("term", name)]),
            Some(p_value) => m(
                if p_value < alpha { "mixShown" } else { "mixNotShown" },
                &[("term", name), ("share", share(entry)), ("p", num("p", &json!(p_value)))],
            ),
        });
    }
    let kenward = meta["test"] == "kenwardRoger";
    if !tests.is_empty() {
        readings.push(p(if kenward { "mixKrNote" } else { "mixSatNote" }));
        let significant: Vec<Value> =
            tests.iter().filter(|t| t["p"].as_f64().is_some_and(|p_value| p_value < alpha)).map(|t| json!(label(&t["term"]))).collect();
        readings.push(if significant.is_empty() {
            p("mixFixedNone")
        } else {
            m("mixFixedShown", &[("terms", crate::views::plain::list(significant))])
        });
    }
    let aliased: Vec<Value> =
        coefficients.iter().filter(|c| c["aliased"].as_bool() == Some(true)).map(|c| coefficient_label(&meta, c)).collect();
    if !aliased.is_empty() {
        readings.push(m("fitAliasedReading", &[("terms", crate::views::plain::list(aliased))]));
    }
    if shown.len() > MOST_EFFECTS {
        readings.push(m("mixEffectsMore", &[("count", num("count", &json!(shown.len() - MOST_EFFECTS)))]));
    }
    if !unusual.is_empty() {
        readings.push(m("regUnusualReading", &[("count", num("count", &json!(unusual.len())))]));
    }
    readings.extend(mean_readings);

    // Each component's part of the total, as bars.
    let mut categories: Vec<Value> = random.iter().map(|entry| m("regName", &[("name", json!(label(&entry["term"])))])).collect();
    categories.push(p("regError"));
    let shares: Vec<Value> =
        random.iter().chain([&value["error"]]).map(|c| c["share"].as_f64().map_or(Value::Null, |share| json!(100.0 * share))).collect();
    let bars = json!({
        "title": m("mixBarsTitle", &[("response", response)]),
        "yTitle": p("mixedShare"),
        "categories": categories,
        "series": [{ "name": p("mixedShare"), "values": shares }],
    });
    let (curves, histograms) = if meta["residuals"].as_bool() != Some(false) { residual_plots(&value) } else { (Vec::new(), Vec::new()) };
    let (plain, details) = crate::views::plain::mixed_model::mixed_story(&meta, &value);
    let mut entries =
        vec![("mixComponentTerm", "glossaryMixComponent"), ("mixEffectTerm", "glossaryMixEffect"), ("regSTerm", "glossaryMixS")];
    if !tests.is_empty() {
        entries.push(if kenward { ("mixKrTerm", "glossaryMixKr") } else { ("mixSatTerm", "glossaryMixSat") });
    }
    if value["means"].is_array() {
        entries.push(("glmTermsMeans", "glossaryGlmMean"));
    }
    let result = statlab_data::json::from_serde(&json!({
        "kind": "test",
        "command": "stat.anova.mixed",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": curves,
        "histograms": histograms,
        "bars": [bars],
        "readings": readings,
        "glossary": glossary(&entries),
    }));
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// The fixed terms' fitted means, and each fixed factor's Tukey comparisons with their grouping, every
/// one on its own degrees of freedom.
fn mean_tables(meta: &Value, value: &Value, tables: &mut Vec<Value>, readings: &mut Vec<Value>) {
    let terms: Vec<Vec<usize>> = meta["terms"].as_array().into_iter().flatten().map(indices).collect();
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let level = num("number", &meta["level"]);
    let level_name = |factor: usize, level: usize| meta["categorical"][factor]["levels"][level].clone();
    let factor_name = |factor: usize| meta["categorical"][factor]["name"].clone();
    let asked = |key: &str| meta[key].as_bool() == Some(true);
    let any_fixed = value["tests"].as_array().is_some_and(|tests| !tests.is_empty());
    if any_fixed && (asked("means") || asked("comparisons")) && value["means"].is_null() && value["comparisons"].is_null() {
        readings.push(p("glmNoMeans"));
        return;
    }
    let means = value["means"].as_array().cloned().unwrap_or_default();
    for entry in &means {
        let Some(term) = entry["term"].as_u64().and_then(|t| terms.get(t as usize)) else { continue };
        let inside = indices(&entry["factors"]);
        let mut columns: Vec<(Value, &str)> = inside.iter().map(|&f| (m("regName", &[("name", factor_name(f))]), "text")).collect();
        columns.extend([
            (p("glmMean"), "sig6"),
            (p("glmSeMean"), "sig4"),
            (p("regDf"), "fixed2"),
            (m("glmCiHead", &[("level", level.clone())]), "interval:sig6"),
        ]);
        let rows = entry["means"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|at| {
                let mut row: Vec<Value> = inside.iter().zip(indices(&at["levels"])).map(|(&f, l)| level_name(f, l)).collect();
                row.extend([at["mean"].clone(), at["se"].clone(), at["df"].clone(), json!([at["lower"], at["upper"]])]);
                row
            })
            .collect();
        tables.push(table(
            m("glmMeansCaption", &[("response", response.clone()), ("term", json!(term_label(meta, term)))]),
            &columns,
            rows,
        ));
    }
    if !means.is_empty() {
        readings.push(p("glmMeansNote"));
    }
    let level_value = meta["level"].as_f64().unwrap_or(95.0) / 100.0;
    let alpha = crate::views::plain::alpha_of(level_value);
    let mut grouped = false;
    for comparison in value["comparisons"].as_array().into_iter().flatten() {
        let factor = comparison["factor"].as_u64().unwrap_or(0) as usize;
        let name = factor_name(factor);
        let pairs = comparison["pairs"].as_array().cloned().unwrap_or_default();
        let fitted = means
            .iter()
            .find(|entry| entry["term"] == comparison["term"])
            .and_then(|entry| entry["means"].as_array().cloned())
            .unwrap_or_default();
        if let Some(groups) = comparison["grouping"].as_array().filter(|groups| groups.len() == fitted.len()) {
            let mean_of = |i: usize| fitted[i]["mean"].as_f64().unwrap_or(f64::NAN);
            let mut order: Vec<usize> = (0..fitted.len()).collect();
            order.sort_by(|&a, &b| mean_of(b).total_cmp(&mean_of(a)).then(a.cmp(&b)));
            tables.push(table(
                m("glmGroupingCaption", &[("factor", name.clone()), ("level", level.clone())]),
                &[(p("anovaLevel"), "text"), (p("glmMean"), "sig6"), (p("anovaGrouping"), "text")],
                order.iter().map(|&i| vec![level_name(factor, i), fitted[i]["mean"].clone(), groups[i].clone()]).collect(),
            ));
            grouped = true;
        }
        let at = |pair: &Value, key: &str| level_name(factor, pair[key].as_u64().unwrap_or(0) as usize);
        tables.push(table(
            m("glmTukeyCaption", &[("factor", name.clone())]),
            &[
                (p("anovaPairs"), "text"),
                (p("anovaDifference"), "sig6"),
                (p("anovaSeDifference"), "sig4"),
                (p("regDf"), "fixed2"),
                (m("glmSimultaneousHead", &[("level", level.clone())]), "interval:sig6"),
                (p("anovaTValue"), "fixed2"),
                (p("anovaAdjustedP"), "p"),
            ],
            pairs
                .iter()
                .map(|pair| {
                    vec![
                        m("anovaPairName", &[("first", at(pair, "j")), ("second", at(pair, "i"))]),
                        pair["diff"].clone(),
                        pair["se"].clone(),
                        pair["df"].clone(),
                        json!([pair["lower"], pair["upper"]]),
                        pair["t"].clone(),
                        pair["p"].clone(),
                    ]
                })
                .collect(),
        ));
        if pairs.iter().all(|pair| pair["p"].is_number()) {
            let significant = pairs.iter().filter(|pair| pair["p"].as_f64().is_some_and(|pv| pv < alpha)).count();
            readings.push(m(
                match (significant, pairs.len()) {
                    (0, _) => "mixTukeyNone",
                    (_, 1) => "glmTukeyDifferOne",
                    _ => "mixTukeyDiffer",
                },
                &[
                    ("factor", name),
                    ("alpha", num("number", &json!(alpha))),
                    ("level", num("percent", &json!(level_value))),
                    ("count", json!(significant.to_string())),
                    ("pairs", json!(pairs.len().to_string())),
                ],
            ));
        }
    }
    if grouped {
        readings.push(p("anovaGroupingNote"));
    }
}
