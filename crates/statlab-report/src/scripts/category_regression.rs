//! Stat › Regression › Ordinal logistic regression and Nominal logistic regression (P11): the
//! Show-code Python that fits the same model by Newton's method in NumPy, on columns made orthogonal
//! in Python's exact fractions, and settles whether a finite fit exists by SciPy's linear program
//! (statlab-engine's `category_regression.rs` works in double-double arithmetic and by a
//! certificate), the same data for the engine, and the reader that turns the engine's output into a
//! "test" result: the response, the factors' levels, the coefficients, the odds ratios, the model
//! summary, the tests, the pairs, the fitted chances, the predictions and the plots of the chances
//! across each predictor.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::variable_name;
use super::fit_regression::{
    MOST_LEVELS, NewRows, coefficient_name, model_terms, new_rows, new_rows_json, new_rows_py, predictor_names, term_name,
};
use super::glm::ratio_name;
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, values_of};

/// The most categories of the response.
pub const MOST_CATEGORIES: usize = 20;

/// The settings of Ordinal logistic regression and Nominal logistic regression as the builder takes
/// them.
#[derive(Clone, Debug, PartialEq)]
pub struct CategorySettings {
    /// Ordinal (else nominal).
    pub ordinal: bool,
    /// The column of categories: text, or numbers taken as categories.
    pub response: usize,
    /// How many observations each row stands for (none: one).
    pub frequencies: Option<usize>,
    /// The categories from the first to the last (ordinal); none for their natural order.
    pub order: Option<Vec<String>>,
    /// The category the others are compared with (nominal); none for the last in natural order.
    pub reference: Option<String>,
    pub continuous: Vec<usize>,
    pub categorical: Vec<usize>,
    /// "linear", "interactions" or "quadratic", as Fit regression model takes it.
    pub model: String,
    /// "logit", "normit" or "gompit" (ordinal).
    pub link: String,
    /// The confidence level of the intervals, a fraction.
    pub level: f64,
    /// Predict at the rows that have every predictor but no response.
    pub predict: bool,
}

pub(crate) const SCRIPT: &str = r#"
ALIAS = Fraction(1, 10**18)  # (1e-9)^2: a column is aliased when what is left of it is this share of its spread
MOST_STEPS = 600
SETTLED = 1e-7  # moves of the linear predictors below this converge quadratically: one more step is rounding
FALL = 1e-12  # the share of the log-likelihood a step may lose to rounding
MOST_FITS = 30  # the most settings whose observed counts and fitted chances are listed
MOST_GROUPS, MOST_PROFILES, PROFILE_STEPS = 4, 4, 40
MOST_SCORES = 600
TIE = 1e-10  # two linear predictors this close are the same

ordinal = link is not None
K = len(categories)
cuts = K - 1
c, factors = len(continuous), len(categorical)
others = [o for o in range(K) if o != reference]


def finite(v):
    return float(v) if v is not None and math.isfinite(v) else None


def to_float(v):
    """A fraction rounded once to the nearest double, or None past the largest."""
    try:
        return finite(float(v))
    except OverflowError:
        return None


def deviance_term(x, m):
    """x ln(x/m) + m - x, by its series where x is near m."""
    if x == 0:
        return m
    if abs(x - m) < 0.1 * (x + m):
        v = (x - m) / (x + m)
        s, ej = (x - m) * v, 2 * x * v
        v *= v
        for j in range(1, 1000):
            ej *= v
            following = s + ej / (2 * j + 1)
            if following == s:
                return following
            s = following
    return x * math.log(x / m) + m - x


# The observations: rows of the same settings are one pattern, their frequencies added.
if not terms:
    raise ValueError("The model needs at least one term.")
m_rows = frequencies if frequencies is not None else [1.0] * len(y)
if any(not (math.isfinite(v) and v >= 0 and v == int(v)) for v in m_rows):
    raise ValueError("The frequencies must be whole numbers of at least 0.")
used = [i for i in range(len(y)) if m_rows[i] > 0]
totals = [sum(m_rows[i] for i in used if y[i] == o) for o in range(K)]
if 0 in totals:
    raise ValueError("Each category needs at least one observation.")
in_model = sorted({f for t in terms for f in t})
where, first, counts = {}, [], []
for i in used:
    key = tuple(continuous[f]["values"][i] + 0.0 if f < c else categorical[f - c]["codes"][i] for f in in_model)
    if key not in where:
        where[key] = len(first)
        first.append(i)
        counts.append([0.0] * K)
    counts[where[key]][y[i]] += m_rows[i]
N = np.array(counts)
M = N.sum(axis=1)
n = sum(totals)


def design(model, xs, codes):
    """The constant, then each term's columns at these settings (a categorical predictor's levels
    past its first as (1, 0) indicators, times the term's continuous values), in exact fractions."""
    size = len(xs[0]) if xs else len(codes[0])
    values = [[Fraction(v) for v in column] for column in xs]
    X, meta = [[Fraction(1)] * size], [(None, [])]
    for t in model:
        conts = [f for f in terms[t] if f < c]
        cats = [f - c for f in terms[t] if f >= c]
        for levels in itertools.product(*[range(1, len(categorical[g]["levels"])) for g in cats]):
            X.append([
                math.prod((values[f][i] for f in conts), start=Fraction(int(all(codes[g][i] == lv for g, lv in zip(cats, levels)))))
                for i in range(size)
            ])
            meta.append((t, list(levels)))
    return X, meta


def basis(X):
    """The columns that are not aliased, made orthogonal over the observations in exact fractions and
    scaled to a mean square of 1, so that the numbers below lose no digits however far from 0 the
    predictors lie: the columns kept, and each new column as a combination of the design's."""
    weights = [Fraction(v) for v in M]
    keep, combos, done = [], [], []
    for j, column in enumerate(X):
        left, combo = list(column), [Fraction(int(a == j)) for a in range(len(X))]
        spread = None
        for q, size, other in done:
            share = sum(w * u * v for w, u, v in zip(weights, q, left)) / size
            left = [v - share * u for u, v in zip(q, left)]
            combo = [a - share * b for a, b in zip(combo, other)]
            if spread is None:
                spread = sum(w * v * v for w, v in zip(weights, left))
        size = sum(w * v * v for w, v in zip(weights, left))
        if len(keep) >= len(M) or size == 0 or (done and size <= ALIAS * spread):
            continue
        keep.append(j)
        done.append((left, size, combo))
        mean_square = size / Fraction(n)
        e = (mean_square.numerator.bit_length() - mean_square.denominator.bit_length()) // 2
        scale = Fraction(1 / math.sqrt(float(mean_square / Fraction(4) ** e))) / Fraction(2) ** e if j else Fraction(1)
        combos.append([scale * a for a in combo])
    return keep, combos


def settings_of(X, combos):
    """Each setting's values of the orthogonal columns past the constant."""
    return np.array([[float(sum(a * x[i] for a, x in zip(combo, X) if a)) for combo in combos[1:]] for i in range(len(X[0]))])


def lines(Q, own_slopes=not ordinal):
    """Each cut's (or logit's) linear predictor by each coefficient, at each setting: one constant a
    cut and slopes they share (ordinal), or a constant and slopes for each (nominal)."""
    size, s = Q.shape
    if own_slopes:
        L = np.zeros((size, cuts, cuts * (s + 1)))
        for k in range(cuts):
            L[:, k, k * (s + 1)] = 1
            L[:, k, k * (s + 1) + 1 : (k + 1) * (s + 1)] = Q
        return L
    L = np.zeros((size, cuts, cuts + s))
    L[:, :, :cuts] = np.eye(cuts)
    L[:, :, cuts:] = Q[:, None, :]
    return L


def chances(b, L):
    """Every category's ln(chance) at each setting; for the ordinal model also the density at the
    cut below it and at the cut above it over the chance, each without cancellation."""
    eta = L @ b
    if not ordinal:
        full = np.insert(eta, reference, 0.0, axis=1)
        return eta, full - special.logsumexp(full, axis=1, keepdims=True), None, None
    size = len(eta)
    a = np.hstack([np.full((size, 1), -np.inf), eta])
    z = np.hstack([eta, np.full((size, 1), np.inf)])
    gap = np.hstack([np.inf, np.diff(b[:cuts]), np.inf])
    with np.errstate(all="ignore"):
        if link == "logit":
            width = -np.expm1(-gap)
            log_pi = -np.logaddexp(0, -z) - np.logaddexp(0, a) + np.log(width)
            below = np.exp(np.logaddexp(0, -z) - np.logaddexp(0, -a)) / width
            above = np.exp(np.logaddexp(0, a) - np.logaddexp(0, z)) / width
            below[:, 0], above[:, -1] = 0, 0
        elif link == "normit":
            flip = a + z < 0
            near, far = special.log_ndtr(np.where(flip, z, -a)), special.log_ndtr(np.where(flip, a, -z))
            log_pi = near + np.log1p(-np.exp(far - near))
            density = -0.5 * math.log(2 * math.pi) - log_pi
            below, above = np.exp(density - 0.5 * a * a), np.exp(density - 0.5 * z * z)
        else:
            rise = np.exp(a) * np.expm1(gap)
            rise[:, 0], rise[:, -1] = np.exp(z[:, 0]), np.inf
            width = -np.expm1(-rise)
            log_pi = -np.exp(a) + np.log(width)
            below, above = np.exp(a) / width, np.exp(z - rise) / width
            above[:, -1] = 0
    return eta, log_pi, below, above


def likelihood(log_pi):
    return math.fsum((N[N > 0] * log_pi[N > 0]).tolist())


def pulls(log_pi, below, above):
    """The gradient of the log-likelihood by each cut's (or logit's) linear predictor."""
    if ordinal:
        return N[:, :-1] * above[:, :-1] - N[:, 1:] * below[:, 1:]
    pi = np.exp(log_pi)
    rest = np.stack([np.delete(pi, o, axis=1).sum(axis=1) for o in range(K)], axis=1)
    return (N * rest - (M[:, None] - N) * pi)[:, others]


def weights(eta, log_pi, below, above, observed):
    """The observed or the expected information about the linear predictors at each setting."""
    pi = np.exp(log_pi)
    W = np.zeros((len(pi), cuts, cuts))
    at = np.arange(cuts)
    if not ordinal:
        P = pi[:, others]
        W = -M[:, None, None] * P[:, :, None] * P[:, None, :]
        W[:, at, at] = M[:, None] * P * np.stack([np.delete(pi, o, axis=1).sum(axis=1) for o in others], axis=1)
        return W
    A, B = below[:, 1:], above[:, :-1]  # each cut's density over the chance above it and the one below it
    if observed:
        slope = {"logit": lambda v: -np.tanh(0.5 * v), "normit": lambda v: -v, "gompit": lambda v: 1 - np.exp(v)}[link](eta)
        W[:, at, at] = N[:, :-1] * (B * B - B * slope) + N[:, 1:] * (A * A + A * slope)
        cross = N[:, 1:-1] * below[:, 1:-1] * above[:, 1:-1]
    else:
        W[:, at, at] = M[:, None] * (pi[:, :-1] * B * B + pi[:, 1:] * A * A)
        cross = M[:, None] * pi[:, 1:-1] * below[:, 1:-1] * above[:, 1:-1]
    W[:, at[:-1], at[1:]] = W[:, at[1:], at[:-1]] = -cross
    return W


def assemble(L, W):
    return np.einsum("jkp,jkl,jlq->pq", L, W, L, optimize=True)


def gradient(L, u):
    G = (L * u[:, :, None]).reshape(-1, L.shape[2])
    return np.array([math.fsum(column) for column in G.T.tolist()])


def separated(L):
    """Whether the predictors separate the categories, by a linear program: a direction of the
    coefficients that never lowers the chance of any observation, and raises one's, exists."""
    rows_ = []
    for j, o in zip(*np.nonzero(N)):
        if ordinal:
            if o < cuts:
                rows_.append(L[j, o])
            if o > 0:
                rows_.append(-L[j, o - 1])
        else:
            line = {q: L[j, l] for l, q in enumerate(others)} | {reference: np.zeros(L.shape[2])}
            rows_ += [line[o] - line[q] for q in range(K) if q != o]
    A = sparse.csr_matrix(np.array(rows_))
    p, r = A.shape[1], A.shape[0]
    found = optimize.linprog(
        np.concatenate([np.zeros(p), -np.ones(r)]), A_ub=sparse.hstack([-A, sparse.identity(r)]), b_ub=np.zeros(r),
        bounds=[(None, None)] * p + [(0, 1)] * r, method="highs",
    )
    return -found.fun > 0.5


def fit(model):
    """The maximum-likelihood fit of the model of these terms, by Newton's method on the analytic
    gradient and Hessian, each step halved while it lowers the likelihood."""
    X, meta = design(model, xs, codes)
    keep, combos = basis(X)
    Q = settings_of(X, combos) if len(keep) > 1 else np.zeros((len(M), 0))
    L = lines(Q)
    if len(model) == len(terms) and separated(L):
        raise ValueError("The predictors separate the categories (completely or nearly), so the coefficients run off without bound and the model cannot be fitted.")
    b = np.zeros(L.shape[2])
    if ordinal:
        start = {"logit": lambda v: math.log(v / (1 - v)), "normit": NormalDist().inv_cdf, "gompit": lambda v: math.log(-math.log1p(-v))}[link]
        b[:cuts] = [start(sum(totals[: k + 1]) / n) for k in range(cuts)]
    else:
        b[:: Q.shape[1] + 1] = [math.log(totals[o] / totals[reference]) for o in others]
    state = chances(b, L)
    current, last = likelihood(state[1]), math.inf
    for _ in range(MOST_STEPS):
        g = gradient(L, pulls(*state[1:]))
        step = None
        for observed in (True, False):
            try:
                factor = np.linalg.cholesky(assemble(L, weights(*state, observed)))
                step = np.linalg.solve(factor.T, np.linalg.solve(factor, g))
                break
            except np.linalg.LinAlgError:
                continue
        if step is None:
            break
        moved = float(np.abs(L @ step).max())
        if moved < SETTLED and moved >= 0.25 * last:
            return {"X": X, "meta": meta, "keep": keep, "combos": combos, "Q": Q, "L": L, "b": b, "state": state, "ll": current}
        last, scale = moved, 1.0
        while True:
            trial = b + scale * step
            if not ordinal or np.all(np.diff(trial[:cuts]) > 0):
                following = chances(trial, L)
                value = likelihood(following[1])
                if value >= current - FALL * abs(current):
                    break
            scale *= 0.5
            if scale < 1e-18:
                raise ValueError("The fit did not converge.")
        b, state, current = trial, following, value
    raise ValueError("The fit did not converge.")


xs = [[column["values"][i] for i in first] for column in continuous]
codes = [[factor["codes"][i] for i in first] for factor in categorical]
model = list(range(len(terms)))
fitted = fit(model)
keep, meta, combos, Q, L, b = (fitted[key] for key in ("keep", "meta", "combos", "Q", "L", "b"))
if len(keep) == 1:
    raise ValueError("None of the terms can be estimated from these data.")
eta, log_pi, below, above = fitted["state"]
pi = np.exp(log_pi)
s, rank = Q.shape[1], L.shape[2]
# The expected information, as binary logistic regression's standard errors take it.
information = assemble(L, weights(*fitted["state"], False))
covariance = np.linalg.inv(information)
zq = NormalDist().inv_cdf(0.5 + 0.5 * level)


def own(column, logit=0):
    """A coefficient of the design's own column as a combination of the ones fitted: the constant
    (column 0) of a cut or a logit, or a slope."""
    row = [Fraction(0)] * rank
    if ordinal:
        if column == 0:
            row[logit] = Fraction(1)
        for a in range(1, s + 1):
            row[cuts + a - 1] = combos[a][column]
    else:
        for a in range(s + 1):
            row[logit * (s + 1) + a] = combos[a][column]
    return row


def estimate(row):
    """The combination's value and its standard error."""
    value = sum(a * Fraction(v) for a, v in zip(row, b.tolist()) if a)
    biggest = max((abs(a) for a in row), default=Fraction(1)) or Fraction(1)
    scaled = np.array([float(a / biggest) for a in row])
    return value, Fraction(math.sqrt(float(scaled @ covariance @ scaled))) * biggest


def coefficient(column, logit=0):
    t, levels = meta[column]
    entry = {"term": t, "levels": levels}
    if column not in keep:
        return entry | {"coef": None, "se": None, "z": None, "p": None, "aliased": True}
    value, se = estimate(own(column, logit))
    z = to_float(value / se)
    return entry | {"coef": to_float(value), "se": to_float(se), "z": z, "p": None if z is None else float(2 * stats.norm.sf(abs(z))), "aliased": False}


def grow(v):
    try:
        return math.exp(v)
    except OverflowError:
        return math.inf


def ratios(logit=0):
    """The odds ratios of the predictors in no other term: a continuous one's by its step, and each
    pair of a categorical one's levels."""
    out = []
    if ordinal and link != "logit":
        return out

    def add(f, unit, a, z, row):
        value, se = (float(v) for v in estimate(row))
        out.append({
            "predictor": f, "unit": unit, "levelA": a, "levelB": z,
            "ratio": finite(grow(value)), "lower": finite(grow(value - zq * se)), "upper": finite(grow(value + zq * se)),
        })

    for f in range(c + factors):
        holding = [t for t in model if f in terms[t]]
        if len(holding) != 1 or len(terms[holding[0]]) != 1:
            continue
        columns = {tuple(levels): j for j, (t, levels) in enumerate(meta) if t == holding[0] and j in keep}
        if f < c:
            unit = units[f] if units else 1.0
            if () in columns:
                add(f, unit, None, None, [Fraction(unit) * a for a in own(columns[()], logit)])
            continue
        for a in range(1, len(categorical[f - c]["levels"])):
            for z in range(a):
                if (a,) in columns and (z == 0 or (z,) in columns):
                    base = own(columns[(z,)], logit) if z else [Fraction(0)] * rank
                    add(f, None, a, z, [u - v for u, v in zip(own(columns[(a,)], logit), base)])
    return out


def test(df, wald, lr):
    wald, lr = finite(wald), finite(lr)
    return {"df": df, "wald": wald, "waldP": None if wald is None else float(stats.chi2.sf(wald, df)),
            "lr": lr, "lrP": None if lr is None else float(stats.chi2.sf(lr, df))}


def wald(span):
    """b'V^-1 b over the coefficients whose combinations these rows span."""
    E = np.linalg.qr(np.array(span).T)[0].T
    v = E @ b
    return float(v @ np.linalg.solve(E @ covariance @ E.T, v))


null_ll = math.fsum(v * math.log(v / n) for v in totals)
logits = 1 if ordinal else cuts
slopes = np.eye(rank)[cuts:] if ordinal else np.eye(rank)[[a for a in range(rank) if a % (s + 1)]]
regression = test(len(slopes), wald(slopes), max(2 * (fitted["ll"] - null_ll), 0.0))
term_tests = []
for t in model:
    columns = [j for j in keep if meta[j][0] == t]
    if not columns:
        term_tests.append({"df": 0, "wald": None, "waldP": None, "lr": None, "lrP": None})
        continue
    span = []
    for logit in range(logits):
        for j in columns:
            row = own(j, logit)
            biggest = max(abs(a) for a in row)
            span.append([float(a / biggest) for a in row])
    rest = [u for u in model if u != t]
    without = fit(rest)["ll"] if rest else null_ll
    term_tests.append(test(len(span), wald(span), max(2 * (fitted["ll"] - without), 0.0)))

aic = -2 * fitted["ll"] + 2 * rank
aicc = finite(aic + 2 * rank * (rank + 1) / (n - rank - 1)) if n > rank + 1 else None

# The goodness of fit, on the settings.
expected = M[:, None] * pi
df_fit = max(len(M) * cuts - rank, 0)


def fit_test(chi):
    return {"df": df_fit, "chi": finite(chi), "p": float(stats.chi2.sf(chi, df_fit)) if df_fit > 0 else None}


seen, wanted = N.ravel().tolist(), expected.ravel().tolist()
goodness = {
    "pearson": fit_test(math.fsum((v - e) ** 2 / e for v, e in zip(seen, wanted) if e > 0)),
    "deviance": fit_test(math.fsum(2 * deviance_term(v, e) for v, e in zip(seen, wanted))),
}

association = proportional = None
if ordinal:
    # The pairs of observations in different categories: concordant when the one in the lower
    # category has the larger linear predictor.
    score = (Q @ b[cuts:]).tolist()
    order = sorted(range(len(score)), key=lambda j: score[j])
    smaller, concordant, ties, i = [0] * K, 0, 0, 0
    whole = [[int(v) for v in row] for row in counts]
    while i < len(order):
        j = i + 1
        while j < len(order) and score[order[j]] - score[order[j - 1]] <= TIE:
            j += 1
        group = [sum(whole[a][o] for a in order[i:j]) for o in range(K)]
        concordant += sum(group[lo] * smaller[hi] for lo in range(K) for hi in range(lo + 1, K))
        ties += sum(group[lo] * group[hi] for lo in range(K) for hi in range(lo + 1, K))
        smaller = [a + g for a, g in zip(smaller, group)]
        i = j
    every = sum(int(totals[lo]) * int(totals[hi]) for lo in range(K) for hi in range(lo + 1, K))
    discordant = every - concordant - ties
    gain = concordant - discordant
    association = {
        "concordant": concordant, "discordant": discordant, "ties": ties, "somersD": gain / every,
        "gamma": gain / (concordant + discordant) if concordant + discordant else None, "tauA": gain / (0.5 * n * (n - 1)),
    }
    if K > 2 and cuts * (s + 1) <= MOST_SCORES:
        # Proportional odds: the score of the model with its own slopes for every cut, at this fit.
        L_own = lines(Q, True)
        U = gradient(L_own, pulls(log_pi, below, above))
        chi = float(U @ np.linalg.solve(assemble(L_own, weights(*fitted["state"], False)), U))
        proportional = {"df": (cuts - 1) * s, "chi": finite(chi), "p": float(stats.chi2.sf(chi, (cuts - 1) * s))}


def chances_at(xs_new, codes_new):
    X_new = design(model, xs_new, codes_new)[0]
    Q_new = settings_of(X_new, combos)
    L_new = lines(Q_new)
    return Q_new, L_new, *chances(b, L_new)


predictions = None
if predict is not None:
    predictions = []
    Z = np.hstack([np.ones((len(M), 1)), Q])
    plain = np.linalg.inv(Z.T @ Z)
    most = max(float(z @ plain @ z) for z in Z)
    if predict["rows"]:
        Q_new, L_new, _, log_new, below_new, above_new = chances_at(predict["continuous"], predict["categorical"])
    for i, row in enumerate(predict["rows"]):
        p_new = np.exp(log_new[i])
        entry = []
        for o in range(K):
            rest = math.fsum(p_new[q] for q in range(K) if q != o)
            # The chance's logarithm by each linear predictor, then by each coefficient.
            if ordinal:
                by = np.zeros(cuts)
                if o < cuts:
                    by[o] = above_new[i, o]
                if o > 0:
                    by[o - 1] = -below_new[i, o]
            else:
                by = np.array([rest if q == o else -p_new[q] for q in others])
            g = by @ L_new[i]
            wide = math.sqrt(max(float(g @ covariance @ g), 0.0))
            logit, half = log_new[i, o] - math.log(rest), zq * wide / rest
            entry.append({"fit": float(p_new[o]), "se": float(p_new[o] * wide),
                          "lower": float(special.expit(logit - half)), "upper": float(special.expit(logit + half))})
        z = np.concatenate([[1.0], Q_new[i]])
        predictions.append({"row": row, "category": int(np.argmax(p_new)), "chances": entry, "beyond": float(z @ plain @ z) > most * (1 + 1e-9)})

fits = None
if len(M) <= MOST_FITS:
    fits = [
        {"row": rows[i], "xs": [column["values"][i] for column in continuous], "codes": [factor["codes"][i] for factor in categorical],
         "counts": counts[j], "chances": pi[j].tolist()}
        for j, i in enumerate(first)
    ]

# The chances across each predictor, the others at their means and first levels.
profiles = []
means = [float(sum(Fraction(column["values"][i]) * Fraction(m_rows[i]) for i in used) / Fraction(n)) for column in continuous]
present = [f - c for f in in_model if f >= c]
combinations = [[0] * factors]
if math.prod(len(categorical[g]["levels"]) for g in present) <= MOST_GROUPS:
    combinations = [
        [levels[present.index(g)] if g in present else 0 for g in range(factors)]
        for levels in itertools.product(*[range(len(categorical[g]["levels"])) for g in present])
    ]
for f in [f for f in in_model if f < c][:MOST_PROFILES]:
    values = [continuous[f]["values"][i] for i in used]
    low, high = min(values), max(values)
    across = [low + (high - low) * i / PROFILE_STEPS for i in range(PROFILE_STEPS + 1)]
    for combo in combinations:
        found = chances_at(
            [across if g == f else [means[g]] * len(across) for g in range(c)], [[combo[g]] * len(across) for g in range(factors)]
        )[3]
        profiles.append({"predictor": f, "levels": [combo[g] if g in present else None for g in range(factors)], "xs": across,
                         "chances": np.exp(found).tolist()})
for f in present[:MOST_PROFILES]:
    count = len(categorical[f]["levels"])
    found = chances_at([[v] * count for v in means], [list(range(count)) if g == f else [0] * count for g in range(factors)])[3]
    profiles.append({"predictor": c + f, "levels": [None] * factors, "xs": list(range(count)), "chances": np.exp(found).tolist()})

result = {
    "n": n, "rows": len(used), "patterns": len(M), "rank": rank, "counts": totals,
    "logLikelihood": finite(fitted["ll"]), "nullLogLikelihood": finite(null_ll), "regression": regression, "terms": term_tests,
    "rSquared": finite(1 - fitted["ll"] / null_ll), "aic": finite(aic), "aicc": aicc,
    "bic": finite(-2 * fitted["ll"] + rank * math.log(n)), "goodness": goodness,
    "predictions": predictions, "fits": fits, "profiles": profiles,
}
if ordinal:
    constants = [coefficient(0, k) for k in range(cuts)]
    result |= {
        "link": link, "constants": [{key: entry[key] for key in ("coef", "se", "z", "p")} for entry in constants],
        "coefficients": [coefficient(j) for j in range(1, len(meta))], "ratios": ratios(),
        "association": association, "proportional": proportional,
    }
else:
    result |= {
        "reference": reference,
        "logits": [
            {"category": o, "coefficients": [coefficient(j, l) for j in range(len(meta))], "ratios": ratios(l)} for l, o in enumerate(others)
        ],
    }
names = [column["name"] for column in continuous] + [factor["name"] for factor in categorical]


def show(entry):
    label = "Constant" if entry["term"] is None else "*".join(names[f] for f in terms[entry["term"]])
    if entry["levels"]:
        cats = [f - c for f in terms[entry["term"]] if f >= c]
        label += " (" + ", ".join(categorical[g]["levels"][lv] for g, lv in zip(cats, entry["levels"])) + ")"
    print(f"  {label}: " + ("aliased" if entry["aliased"] else f"{entry['coef']:.6g} (SE {entry['se']:.4g})"))


if ordinal:
    for k, entry in enumerate(constants):
        print(f"Constant, {categories[k]} or before: {entry['coef']:.6g} (SE {entry['se']:.4g})")
    for entry in result["coefficients"]:
        show(entry)
else:
    for entry in result["logits"]:
        print(f"{categories[entry['category']]} against {categories[reference]}:")
        for coefficient_ in entry["coefficients"]:
            show(coefficient_)
print(f"Log-likelihood = {fitted['ll']:.6g}, all slopes 0: chi-square {regression['lr']:.4f} on {regression['df']} DF, p = {regression['lrP']:.4g}")
"#;

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

fn py_whole(values: &[usize]) -> String {
    format!("[{}]", values.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))
}

/// A categorical predictor's levels in the rows used, in the column's natural order, and each
/// row's level.
struct Factor {
    name: String,
    levels: Vec<String>,
    codes: Vec<usize>,
}

/// The rows used: each one's category, how many observations it stands for, the predictors, the
/// rows' numbers, and the rows to predict at.
struct Observations {
    y: Vec<usize>,
    categories: Vec<String>,
    frequencies: Option<Vec<f64>>,
    x: Vec<Vec<f64>>,
    factors: Vec<Factor>,
    rows: Vec<usize>,
    new: Option<NewRows>,
}

/// The categories a response column has in natural order, for the dialogs: numbers by size, text as
/// in the alphabet.
pub fn response_categories(worksheet: &Worksheet, column: usize, regional: Regional, natural: Natural) -> Vec<String> {
    group_index(worksheet, Some(column), regional, natural).map(|group| group.labels).unwrap_or_default()
}

fn observations(worksheet: &Worksheet, settings: &CategorySettings, regional: Regional, natural: Natural) -> Result<Observations, String> {
    let response = group_index(worksheet, Some(settings.response), regional, natural).ok_or("The response is not in the worksheet.")?;
    let frequencies = settings.frequencies.map(|column| values_of(worksheet, column));
    let continuous: Vec<_> = settings.continuous.iter().map(|&column| values_of(worksheet, column)).collect();
    let groups: Vec<_> = settings
        .categorical
        .iter()
        .map(|&column| group_index(worksheet, Some(column), regional, natural).ok_or("A categorical predictor is not in the worksheet."))
        .collect::<Result<_, _>>()?;
    let mut used = Vec::new();
    'rows: for (i, category) in response.of.iter().enumerate() {
        if category.is_none() {
            continue;
        }
        // A row that stands for no observations says nothing.
        if frequencies.is_some_and(|f| f.get(i).and_then(finite).is_none_or(|v| v == 0.0)) {
            continue;
        }
        for column in &continuous {
            if column.get(i).and_then(finite).is_none() {
                continue 'rows;
            }
        }
        for group in &groups {
            if group.of.get(i).copied().flatten().is_none() {
                continue 'rows;
            }
        }
        used.push(i);
    }
    let present = |of: &[Option<usize>]| {
        let mut present: Vec<usize> = used.iter().filter_map(|&i| of[i]).collect();
        present.sort_unstable();
        present.dedup();
        present
    };
    if used.is_empty() {
        return Err("There are no rows to fit.".to_owned());
    }
    // The categories seen, in natural order or in the order given.
    let seen = present(&response.of);
    if !(2..=MOST_CATEGORIES).contains(&seen.len()) {
        return Err(format!("The response must have from 2 to {MOST_CATEGORIES} categories; {} has {}.", response.name, seen.len()));
    }
    let mut categories: Vec<usize> = seen.clone();
    if let Some(order) = settings.order.as_ref().filter(|order| settings.ordinal && !order.is_empty()) {
        let named: Vec<&str> = order.iter().map(|name| js::trim(name)).collect();
        if let Some(twice) = named.iter().enumerate().find(|(i, name)| named[..*i].contains(name)) {
            return Err(format!("The order of the categories names {} twice.", twice.1));
        }
        if let Some(&missing) = seen.iter().find(|&&g| !named.contains(&js::trim(&response.labels[g]))) {
            return Err(format!("The order of the categories leaves out {}.", response.labels[missing]));
        }
        // A category named that these rows lack, such as a grade no part got, is left out.
        categories = named.iter().filter_map(|name| seen.iter().copied().find(|&g| js::trim(&response.labels[g]) == *name)).collect();
    }
    let levels: Vec<Vec<usize>> = groups.iter().map(|group| present(&group.of)).collect();
    if levels.iter().any(|levels| levels.len() > MOST_LEVELS) {
        return Err(format!("A categorical predictor may have at most {MOST_LEVELS} levels."));
    }
    let place = |among: &[usize], g: usize| among.iter().position(|&q| q == g).unwrap_or(0);
    let factors = groups
        .iter()
        .zip(&levels)
        .map(|(group, levels)| Factor {
            name: group.name.clone(),
            levels: levels.iter().map(|&g| group.labels[g].clone()).collect(),
            codes: used.iter().filter_map(|&i| group.of[i]).map(|g| place(levels, g)).collect(),
        })
        .collect();
    let new = if settings.predict {
        Some(new_rows(|i| response.of.get(i).copied().flatten().is_some(), &continuous, &groups, &levels, |_| true)?)
    } else {
        None
    };
    Ok(Observations {
        y: used.iter().filter_map(|&i| response.of[i]).map(|g| place(&categories, g)).collect(),
        categories: categories.iter().map(|&g| response.labels[g].clone()).collect(),
        frequencies: frequencies.map(|column| used.iter().filter_map(|&i| finite(&column[i])).collect()),
        x: continuous.iter().map(|column| used.iter().filter_map(|&i| finite(&column[i])).collect()).collect(),
        factors,
        rows: used.iter().map(|i| i + 1).collect(),
        new,
    })
}

/// The run of Ordinal logistic regression or Nominal logistic regression: its Python, its meta and
/// the engine's input.
pub fn category_regression_script(
    worksheet: &Worksheet,
    settings: &CategorySettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let terms = model_terms(&settings.model, settings.continuous.len(), settings.categorical.len())
        .ok_or("The model must be linear, with interactions or quadratic.")?;
    if settings.continuous.is_empty() && settings.categorical.is_empty() {
        return Err("The model needs at least one predictor.".to_owned());
    }
    let obs = observations(worksheet, settings, regional, natural)?;
    let response = variable_name(worksheet, settings.response);
    // The reference event: the one named, or the last in natural order.
    let reference = if settings.ordinal {
        None
    } else {
        match settings.reference.as_deref().map(js::trim).filter(|name| !name.is_empty()) {
            Some(name) => Some(
                obs.categories
                    .iter()
                    .position(|category| js::trim(category) == name)
                    .ok_or_else(|| format!("The reference event, {name}, is not a category of the response."))?,
            ),
            None => Some(obs.categories.len() - 1),
        }
    };
    let names: Vec<String> = settings.continuous.iter().map(|&column| variable_name(worksheet, column)).collect();
    let continuous_py: Vec<String> = names
        .iter()
        .zip(&obs.x)
        .map(|(name, values)| format!("    {{\"name\": {}, \"values\": {}}},", json_text(name), py_list(values)))
        .collect();
    let categorical_py: Vec<String> = obs
        .factors
        .iter()
        .map(|f| {
            format!("    {{\"name\": {}, \"levels\": {}, \"codes\": {}}},", json_text(&f.name), json_texts(&f.levels), py_whole(&f.codes))
        })
        .collect();
    let title = if settings.ordinal { "Ordinal logistic regression" } else { "Nominal logistic regression" };
    let link_py = if settings.ordinal {
        format!("link = {}  # ordinal: logit, normit or gompit", json_text(&settings.link))
    } else {
        "link = None  # nominal: no order, so no link to choose".to_owned()
    };
    let mut code = format!(
        "# {title} of {response}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport itertools\nimport math\nfrom fractions import Fraction\nfrom statistics import NormalDist\n\nimport numpy as np\nfrom scipy import optimize, sparse, special, stats\n\ncategories = {}{}\n{link_py}\nreference = {}  # nominal: the category the others are compared with\n# Each row's category of {response}, and how many observations it stands for (None: one).\ny = {}\nfrequencies = {}\n# The continuous predictors.\ncontinuous = [\n{}\n]\n# The categorical predictors: their levels (the first the reference) and each row's level.\ncategorical = [\n{}\n]\n# The terms: each a list of predictors, the continuous first (0, 1, ...), then the categorical.\nterms = {}\nrows = {}  # each row's place in the worksheet\nlevel = {}  # the confidence level of the intervals\nunits = []  # each continuous predictor's step for its odds ratio (none: 1)\n# The rows to predict at (None: none): each continuous predictor's values and each categorical one's level.\npredict = {}\n",
        json_texts(&obs.categories),
        if settings.ordinal { "  # from the first to the last" } else { "" },
        reference.map_or_else(|| "None".to_owned(), |r| r.to_string()),
        py_whole(&obs.y),
        obs.frequencies.as_ref().map_or_else(|| "None".to_owned(), |f| py_list(f)),
        continuous_py.join("\n"),
        categorical_py.join("\n"),
        serde_json::to_string(&terms).unwrap_or_default(),
        py_whole(&obs.rows),
        js::number_to_string(settings.level),
        new_rows_py(obs.new.as_ref()),
    );
    code.push_str(SCRIPT);
    let levels: Vec<Vec<String>> = obs.factors.iter().map(|f| f.levels.clone()).collect();
    let predicted = obs.new.as_ref().map(|new| new_rows_json(new, &levels));
    let meta = json!({
        "ordinal": settings.ordinal,
        "response": response,
        "categories": obs.categories,
        "reference": reference,
        "frequencies": settings.frequencies.map(|column| variable_name(worksheet, column)),
        "continuous": names,
        "ranges": obs.x.iter().map(|values: &Vec<f64>| {
            let low = values.iter().copied().fold(f64::INFINITY, f64::min);
            let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            json!([low, high])
        }).collect::<Vec<_>>(),
        "categorical": obs.factors.iter().map(|f| json!({ "name": f.name, "levels": f.levels })).collect::<Vec<_>>(),
        "terms": terms,
        "model": settings.model,
        "link": if settings.ordinal { json!(settings.link) } else { Value::Null },
        "level": js::number(&js::to_precision(100.0 * settings.level, 12)),
        "predict": predicted.as_ref().map(|(_, shown)| shown.clone()),
    });
    let mut input = json!({
        "y": obs.y,
        "categories": obs.categories.len(),
        "continuous": obs.x,
        "categorical": obs.factors.iter().map(|f| json!({ "levels": f.levels, "codes": f.codes })).collect::<Vec<_>>(),
        "terms": terms,
        "rows": obs.rows,
        "level": settings.level,
    });
    if let Some(frequencies) = &obs.frequencies {
        input["frequencies"] = json!(frequencies);
    }
    if settings.ordinal {
        input["link"] = json!(settings.link);
    } else {
        input["reference"] = json!(reference);
    }
    if let Some((predict, _)) = predicted {
        input["predict"] = predict;
    }
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

/// The most categories whose observed counts and fitted chances are tabled side by side.
const MOST_SHOWN: usize = 6;

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// The predictors' columns of a table of settings: each name with its cells' format.
fn setting_columns(meta: &Value, columns: &mut Vec<(Value, &str)>) {
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    for (f, name) in predictor_names(meta).iter().enumerate() {
        columns.push((m("regName", &[("name", json!(name))]), if f < continuous { "sig6" } else { "text" }));
    }
}

/// Which predictors stand in the model with a profile's groups, as "Line = A, Shift = 2".
fn group_of(meta: &Value, profile: &Value) -> Option<Value> {
    let named: Vec<Value> = profile["levels"]
        .as_array()?
        .iter()
        .enumerate()
        .filter_map(|(g, level)| {
            let factor = &meta["categorical"][g];
            Some(m("catGroupIs", &[("name", factor["name"].clone()), ("level", factor["levels"][level.as_u64()? as usize].clone())]))
        })
        .collect();
    (!named.is_empty()).then(|| crate::views::plain::list(named))
}

/// The plots of the chances: a line per category across each continuous predictor, for each
/// combination of the groups; and a bar per category at each level of a categorical one.
fn chance_plots(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let categories = meta["categories"].as_array().cloned().unwrap_or_default();
    let names = predictor_names(meta);
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    let response = &meta["response"];
    let (mut curves, mut bars) = (Vec::new(), Vec::new());
    for profile in value["profiles"].as_array().into_iter().flatten() {
        let f = profile["predictor"].as_u64().unwrap_or(0) as usize;
        let Some(name) = names.get(f) else { continue };
        let of = |category: usize| -> Vec<Value> {
            profile["chances"].as_array().into_iter().flatten().map(|chances| chances[category].clone()).collect()
        };
        if f < continuous {
            let xs = &profile["xs"];
            // A predictor of one value has no line to draw.
            if xs[0] == xs[xs.as_array().map_or(0, |xs| xs.len().saturating_sub(1))] {
                continue;
            }
            let title = match group_of(meta, profile) {
                Some(groups) => m("catCurveTitleGroup", &[("response", response.clone()), ("predictor", json!(name)), ("groups", groups)]),
                None => m("catCurveTitle", &[("response", response.clone()), ("predictor", json!(name))]),
            };
            let series: Vec<Value> = categories
                .iter()
                .enumerate()
                .map(|(c, category)| json!({ "name": category, "xs": profile["xs"], "ys": of(c), "color": c }))
                .collect();
            curves.push(json!({
                "title": title,
                "xTitle": m("regName", &[("name", json!(name))]),
                "yTitle": p("catChance"),
                "series": series,
                "marks": [],
                "key": p("catCurveKey"),
            }));
        } else {
            let levels = meta["categorical"][f - continuous]["levels"].as_array().cloned().unwrap_or_default();
            bars.push(json!({
                "title": m("catCurveTitle", &[("response", response.clone()), ("predictor", json!(name))]),
                "yTitle": p("catChance"),
                "categories": levels.iter().map(|level| m("regName", &[("name", level.clone())])).collect::<Vec<_>>(),
                "series": categories
                    .iter()
                    .enumerate()
                    .map(|(c, category)| json!({ "name": m("regName", &[("name", category.clone())]), "values": of(c) }))
                    .collect::<Vec<_>>(),
            }));
        }
    }
    (curves, bars)
}

/// Ordinal logistic regression's or Nominal logistic regression's result, from the engine's output
/// and the builder's meta.
pub fn read_category_regression(
    id: &str,
    meta: &statlab_data::json::Js,
    value: Option<&statlab_data::json::Js>,
) -> Option<statlab_data::json::Js> {
    use crate::views::plain::category_regression as words;
    use crate::views::plain::list;
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let ordinal = meta["ordinal"].as_bool() == Some(true);
    let categories = meta["categories"].as_array()?.clone();
    let counts = value["counts"].as_array().filter(|counts| counts.len() == categories.len())?;
    let term_tests = value["terms"].as_array()?;
    let terms: Vec<Vec<usize>> = meta["terms"].as_array()?.iter().map(indices).collect();
    if term_tests.len() != terms.len() {
        return None;
    }
    let names = predictor_names(&meta);
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let reference = meta["reference"].as_u64().map(|r| r as usize);
    let category = |c: usize| categories.get(c).cloned().unwrap_or_default();
    let n = value["n"].as_f64()?;
    let mut tables = Vec::new();
    // The response.
    let mut rows: Vec<Vec<Value>> = categories
        .iter()
        .zip(counts)
        .enumerate()
        .map(|(c, (name, count))| {
            let name = if reference == Some(c) { m("catReferenceRow", &[("value", name.clone())]) } else { name.clone() };
            vec![name, count.clone()]
        })
        .collect();
    rows.push(vec![p("regTotal"), json!(n)]);
    tables.push(table(
        m("glmResponseCaption", &[("name", response.clone())]),
        &[(p(if ordinal { "catCategoryInOrder" } else { "glmValue" }), "text"), (p("glmCount"), "count")],
        rows,
    ));
    // The categorical predictors' levels.
    let factors = meta["categorical"].as_array().cloned().unwrap_or_default();
    if !factors.is_empty() {
        tables.push(table(
            p("fitFactorCaption"),
            &[(p("fitFactor"), "text"), (p("fitLevels"), "count"), (p("fitValues"), "text")],
            factors
                .iter()
                .map(|f| {
                    let levels: Vec<String> =
                        f["levels"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned)).collect();
                    vec![f["name"].clone(), json!(levels.len()), json!(levels.join(", "))]
                })
                .collect(),
        ));
    }
    // The coefficients, and the odds ratios.
    let figures = |c: &Value| vec![c["coef"].clone(), c["se"].clone(), c["z"].clone(), c["p"].clone()];
    let mut aliased: Vec<Value> = Vec::new();
    let mut note = |list: &[Value]| {
        aliased = list.iter().filter(|c| c["aliased"].as_bool() == Some(true)).map(|c| coefficient_name(&meta, c)).collect();
    };
    let against = |logit: &Value| {
        m(
            "catAgainst",
            &[("category", category(logit["category"].as_u64().unwrap_or(0) as usize)), ("reference", category(reference.unwrap_or(0)))],
        )
    };
    let mut coefficient_rows: Vec<Vec<Value>> = Vec::new();
    let mut ratio_rows: Vec<Vec<Value>> = Vec::new();
    let ratio = |r: &Value| vec![ratio_name(&meta, r), r["ratio"].clone(), r["lower"].clone(), r["upper"].clone()];
    if ordinal {
        for (c, constant) in value["constants"].as_array()?.iter().enumerate() {
            let mut row = vec![m("catConstant", &[("category", category(c))])];
            row.extend(figures(constant));
            coefficient_rows.push(row);
        }
        let coefficients = value["coefficients"].as_array()?;
        note(coefficients);
        coefficient_rows.extend(coefficients.iter().map(|c| [vec![coefficient_name(&meta, c)], figures(c)].concat()));
        ratio_rows.extend(value["ratios"].as_array().into_iter().flatten().map(ratio));
    } else {
        for logit in value["logits"].as_array()? {
            let coefficients = logit["coefficients"].as_array()?;
            note(coefficients);
            coefficient_rows.extend(coefficients.iter().map(|c| [vec![against(logit), coefficient_name(&meta, c)], figures(c)].concat()));
            ratio_rows.extend(logit["ratios"].as_array().into_iter().flatten().map(|r| [vec![against(logit)], ratio(r)].concat()));
        }
    }
    let mut columns =
        vec![(p("regTerm"), "text"), (p("regCoef"), "sig6"), (p("regSeCoef"), "sig4"), (p("glmZ"), "fixed2"), (p("regP"), "p")];
    if !ordinal {
        columns.insert(0, (p("catLogit"), "text"));
    }
    tables.push(table(p("regCoefCaption"), &columns, coefficient_rows));
    if !ratio_rows.is_empty() {
        let level = json!(meta["level"].as_f64().unwrap_or(95.0));
        let mut columns = vec![
            (p("glmComparison"), "text"),
            (p("glmOddsRatio"), "sig4"),
            (m("glmLower", &[("level", num("number", &level))]), "sig4"),
            (m("glmUpper", &[("level", num("number", &level))]), "sig4"),
        ];
        if !ordinal {
            columns.insert(0, (p("catLogit"), "text"));
        }
        tables.push(table(p("glmOddsCaption"), &columns, ratio_rows));
    }
    // The model summary.
    let r2 = value["rSquared"].as_f64();
    tables.push(table(
        p("regSummaryCaption"),
        &[
            (p("catLogLikelihood"), "sig6"),
            (p("catRsq"), "fixed2"),
            (p("glmAic"), "fixed2"),
            (p("fitAicc"), "fixed2"),
            (p("fitBic"), "fixed2"),
        ],
        vec![vec![
            value["logLikelihood"].clone(),
            r2.map_or(Value::Null, |r| json!(100.0 * r)),
            value["aic"].clone(),
            value["aicc"].clone(),
            value["bic"].clone(),
        ]],
    ));
    // The tests that every slope, and each term's, is 0.
    let line = |name: Value, test: &Value| {
        vec![name, test["df"].clone(), test["wald"].clone(), test["waldP"].clone(), test["lr"].clone(), test["lrP"].clone()]
    };
    let mut rows = vec![line(p("catAllSlopes"), &value["regression"])];
    for (term, test) in terms.iter().zip(term_tests) {
        rows.push(line(m("fitIndent", &[("name", json!(term_name(&names, term)))]), test));
    }
    tables.push(table(
        p("catTestsCaption"),
        &[
            (p("regSource"), "text"),
            (p("regDf"), "count"),
            (p("glmWald"), "fixed2"),
            (p("regP"), "p"),
            (p("catLr"), "fixed2"),
            (p("regP"), "p"),
        ],
        rows,
    ));
    // The goodness of fit, and the test of one slope for every cut.
    let goodness = &value["goodness"];
    let fit_line = |name: &str, test: &Value| vec![p(name), test["df"].clone(), test["chi"].clone(), test["p"].clone()];
    let mut rows = vec![fit_line("glmPearsonTest", &goodness["pearson"]), fit_line("glmDevianceTest", &goodness["deviance"])];
    if value["proportional"].is_object() {
        rows.push(fit_line("catProportionalTest", &value["proportional"]));
    }
    tables.push(table(
        p("glmGoodnessCaption"),
        &[(p("glmTest"), "text"), (p("regDf"), "count"), (p("glmChi"), "fixed2"), (p("regP"), "p")],
        rows,
    ));
    // The pairs of observations in different categories.
    let association = &value["association"];
    if association.is_object() {
        let of = |key: &str| association[key].as_f64().unwrap_or(f64::NAN);
        let every = of("concordant") + of("discordant") + of("ties");
        let row = |name: &str, key: &str| vec![p(name), association[key].clone(), json!(100.0 * of(key) / every)];
        tables.push(table(
            p("catPairsCaption"),
            &[(p("catPairs"), "text"), (p("catNumber"), "count"), (p("catPercent"), "fixed1")],
            vec![
                row("catConcordant", "concordant"),
                row("catDiscordant", "discordant"),
                row("catTies", "ties"),
                vec![p("regTotal"), json!(every), json!(100.0)],
            ],
        ));
        tables.push(table(
            p("catAssociationCaption"),
            &[(p("catSomers"), "fixed4"), (p("catGamma"), "fixed4"), (p("catTau"), "fixed4")],
            vec![vec![association["somersD"].clone(), association["gamma"].clone(), association["tauA"].clone()]],
        ));
    }
    // The settings' observed counts beside the fitted chances, where settings repeat.
    let fits = value["fits"].as_array().cloned().unwrap_or_default();
    let repeats = !fits.is_empty() && categories.len() <= MOST_SHOWN && 2.0 * fits.len() as f64 <= n;
    if repeats {
        let mut columns: Vec<(Value, &str)> = Vec::new();
        setting_columns(&meta, &mut columns);
        columns.extend(categories.iter().map(|c| (m("catSeenColumn", &[("category", c.clone())]), "count")));
        columns.extend(categories.iter().map(|c| (m("catChanceColumn", &[("category", c.clone())]), "fixed4")));
        let rows = fits
            .iter()
            .map(|fit| {
                let mut row: Vec<Value> = (0..continuous).map(|f| fit["xs"][f].clone()).collect();
                row.extend(factors.iter().enumerate().map(|(g, f)| f["levels"][fit["codes"][g].as_u64().unwrap_or(0) as usize].clone()));
                row.extend(fit["counts"].as_array().into_iter().flatten().cloned());
                row.extend(fit["chances"].as_array().into_iter().flatten().cloned());
                row
            })
            .collect();
        tables.push(table(p("catFitsCaption"), &columns, rows));
    }
    // The chances at each continuous predictor's lowest and highest value and at each level of a
    // categorical one, as the plots draw them (the first group's line); with one predictor the
    // table above already has them.
    let mut rows: Vec<Vec<Value>> = Vec::new();
    let mut told: Vec<usize> = Vec::new();
    for profile in value["profiles"].as_array().into_iter().flatten() {
        let f = profile["predictor"].as_u64().unwrap_or(0) as usize;
        let Some(name) = names.get(f) else { continue };
        if told.contains(&f) || categories.len() > MOST_SHOWN || (repeats && names.len() == 1) {
            continue;
        }
        told.push(f);
        let last = profile["chances"].as_array().map_or(0, |chances| chances.len().saturating_sub(1));
        let settings: Vec<(usize, Value)> = if f < continuous {
            [0, last].into_iter().map(|i| (i, num("sig6", &profile["xs"][i]))).collect()
        } else {
            factors[f - continuous]["levels"].as_array().into_iter().flatten().cloned().enumerate().collect()
        };
        for (i, setting) in settings {
            let mut row = vec![json!(name), m("regName", &[("name", setting)])];
            row.extend(profile["chances"][i].as_array().into_iter().flatten().cloned());
            rows.push(row);
        }
    }
    if !rows.is_empty() {
        let mut columns = vec![(p("catPredictor"), "text"), (p("catSetting"), "text")];
        columns.extend(categories.iter().map(|c| (m("catChanceColumn", &[("category", c.clone())]), "fixed4")));
        tables.push(table(p("catProfileCaption"), &columns, rows));
    }
    // The chances predicted at the rows with no response.
    let predictions = value["predictions"].as_array().cloned().unwrap_or_default();
    if !predictions.is_empty() {
        let shown = &meta["predict"];
        let mut columns = vec![(p("regObs"), "count")];
        setting_columns(&meta, &mut columns);
        columns.extend([
            (p("catCategory"), "text"),
            (p("catChance"), "sig4"),
            (p("regSeFit"), "sig4"),
            (p("regCiLower"), "sig4"),
            (p("regCiUpper"), "sig4"),
            (p("regNote"), "text"),
        ]);
        let mut rows = Vec::new();
        for (i, at) in predictions.iter().enumerate() {
            for (c, chance) in at["chances"].as_array()?.iter().enumerate() {
                let mut row = vec![at["row"].clone()];
                row.extend((0..names.len()).map(|f| {
                    if f < continuous { shown["continuous"][f][i].clone() } else { shown["categorical"][f - continuous][i].clone() }
                }));
                row.extend([category(c), chance["fit"].clone(), chance["se"].clone(), chance["lower"].clone(), chance["upper"].clone()]);
                row.push(p(if at["beyond"].as_bool() == Some(true) { "regBeyond" } else { "regEmpty" }));
                rows.push(row);
            }
        }
        tables.push(table(m("catPredictCaption", &[("level", num("number", &meta["level"]))]), &columns, rows));
    }
    // The readings.
    let mut readings = vec![words::equation_reading(&meta)];
    if let Some(p_value) = value["regression"]["lrP"].as_f64() {
        readings.push(m(if p_value < words::ALPHA { "glmModelShown" } else { "glmModelNone" }, &[("p", num("p", &json!(p_value)))]));
        let significant: Vec<Value> = terms
            .iter()
            .zip(term_tests)
            .filter(|(_, test)| test["lrP"].as_f64().or_else(|| test["waldP"].as_f64()).is_some_and(|p_value| p_value < words::ALPHA))
            .map(|(term, _)| json!(term_name(&names, term)))
            .collect();
        readings.push(if significant.is_empty() { p("fitTermsNone") } else { m("fitTermsShown", &[("terms", list(significant))]) });
    }
    if words::sparse(&value) {
        readings.push(p("catSparseReading"));
    } else if let Some(p_value) = goodness["deviance"]["p"].as_f64() {
        readings.push(m(
            if p_value < words::ALPHA { "glmFitShown" } else { "glmFitNone" },
            &[("test", p("glmDevianceTest")), ("p", num("p", &json!(p_value)))],
        ));
    }
    if let Some(p_value) = value["proportional"]["p"].as_f64() {
        readings.push(m(
            if p_value < words::ALPHA { "catProportionalShown" } else { "catProportionalNone" },
            &[("p", num("p", &json!(p_value)))],
        ));
    }
    if !aliased.is_empty() {
        readings.push(m("fitAliasedReading", &[("terms", list(aliased))]));
    }
    let (curves, bars) = chance_plots(&meta, &value);
    let (plain, details) = words::category_story(&meta, &value);
    let mut entries = Vec::new();
    if ordinal {
        entries.push(("catCumulativeTerm", "glossaryCatCumulative"));
        entries.push(("catProportionalTerm", "glossaryCatProportional"));
    } else {
        entries.push(("catReferenceTerm", "glossaryCatReference"));
    }
    if !ordinal || meta["link"] == "logit" {
        entries.push(("glmOddsTerm", "glossaryGlmOdds"));
    }
    entries.push(("catLogLikelihoodTerm", "glossaryCatLogLikelihood"));
    if ordinal {
        entries.push(("catConcordantTerm", "glossaryCatConcordant"));
    }
    finish(json!({
        "kind": "test",
        "command": id,
        "plain": plain,
        "details": details,
        "decimals": 0,
        "tables": tables,
        "curves": curves,
        "bars": bars,
        "readings": readings,
        "glossary": glossary(&entries),
    }))
}
