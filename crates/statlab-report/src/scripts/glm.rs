//! Stat › Regression › Binary logistic regression and Poisson regression: the Show-code Python
//! that fits the same generalized linear model by Fisher's scoring, each step's weighted least
//! squares solved exactly in Python's fractions and rounded once, with Loader's saddle-point terms
//! for the likelihood (statlab-engine's `glm.rs` solves each step in double-double arithmetic), the
//! same data for the engine, and the reader that turns the engine's output into a "test" result:
//! the response, the factors' levels, the coefficients, the odds or rate ratios, the model
//! summary, the deviance table, the goodness-of-fit tests, the unusual patterns, the equations and
//! the plots of the deviance residuals.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{default_event, glossary, label, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::fit_regression::{
    MOST_LEVELS, NewRows, coefficient_name, model_terms, new_rows, new_rows_json, new_rows_py, predictions_table, predictor_names,
    term_name,
};
use super::graphs::group_index;
use super::regression::residual_plots;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, values_of};

/// The settings of Binary logistic regression and Poisson regression as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct GlmSettings {
    /// Binary logistic regression (else Poisson).
    pub binary: bool,
    pub response: usize,
    /// The trials of each row (binary: the response is then its events) or the exposure (Poisson).
    pub extra: Option<usize>,
    /// The value of a one-trial-a-row response that is the event; none for the default.
    pub event: Option<String>,
    pub continuous: Vec<usize>,
    pub categorical: Vec<usize>,
    /// "linear", "interactions" or "quadratic", as Fit regression model takes it.
    pub model: String,
    /// "logit", "normit" or "gompit" (binary); "log" (Poisson).
    pub link: String,
    /// The confidence level of the ratios' intervals, a fraction.
    pub level: f64,
    /// Draw the plots of the deviance residuals.
    pub residuals: bool,
    /// Predict at the rows that have every predictor (and, for Poisson regression with an exposure,
    /// their exposure) but no response.
    pub predict: bool,
}

/// Loader's binomial and Poisson terms of the script below, for probit analysis (P11): its
/// constants and Stirling's error up to `finite`, and the functions from `stirling_error` up to
/// `poisson_log_pmf`.
pub(crate) fn loader() -> String {
    let part = |from: &str, to: &str| {
        let start = SCRIPT.find(from).unwrap_or(0);
        let end = SCRIPT[start..].find(to).map_or(SCRIPT.len(), |k| start + k);
        SCRIPT[start..end].trim_end().to_owned()
    };
    format!("{}\n\n\n{}\n", part("# Stirling's error ln n!", "def finite(v):"), part("def stirling_error(n):", "def poisson_log_pmf"))
}

pub(crate) const SCRIPT: &str = r#"EPS = 2.0 ** -52
ALIAS = Fraction(1, 10**18)  # (1e-9)^2: a column is aliased when what is left of it is this share of its spread
MOST_EQUATIONS = 64
MOST_STEPS = 100
CONVERGED = 1e-12  # a step this small against each coefficient's standard error ends the scoring
STAGNANT = 1e-9  # steps below this share that no longer shrink are rounding
STALLED = 0.8  # the normit and gompit converge only linearly, so a step shrinking less than this has stalled
SEPARATED = 1e-13
MOVING = 1e-6  # a separated row's linear predictor keeps running off by about 1 a step; at an optimum it barely moves
ROUNDING = 1e-13  # a step may raise the deviance by this share of it and still count as no rise
MOST_HALVINGS = 60
LEVERAGE_ONE = 1e-12
ROOT_TWO_PI = math.sqrt(2 * math.pi)
# Stirling's error ln n! - (n + 1/2) ln n + n - ln(2 pi)/2 at the half-integers to 15 (mpmath).
HALVES = [
    0.0, 0.1534264097200273452913839, 0.08106146679532725821967026, 0.0548141210519176538961387,
    0.04134069595540929409382208, 0.03316287351993628748511051, 0.02767792568499833914878929,
    0.02374616365629749597133028, 0.02079067210376509311152277, 0.01848845053267318523077936,
    0.01664469118982119216319487, 0.01513497322191737887351384, 0.01387612882307074799874573,
    0.01281046524292022692425066, 0.01189670994589177009505572, 0.01110455975820691732663076,
    0.01041126526197209649747857, 0.009799416126158803298390373, 0.009255462182712732917728637,
    0.008768700134139385462955047, 0.008330563433362871256469319, 0.007934114564314020547249562,
    0.007573675487951840794972024, 0.007244554301320383179546197, 0.006942840107209529865664153,
    0.006665247032707682442356181, 0.006408994188004207068439631, 0.006171712263039457647534605,
    0.005951370112758847735624416, 0.005746216513010115682026102, 0.00555473355196280137103869,
]


def finite(v):
    return v if v is not None and math.isfinite(v) else None


def to_float(v):
    """A fraction rounded once to the nearest double, or None past the largest."""
    try:
        f = float(v)
    except OverflowError:
        return None
    return f if math.isfinite(f) else None


def root(v):
    """The square root of a fraction (at least 0), to the doubles' last bits."""
    if v <= 0:
        return 0.0
    e = (v.numerator.bit_length() - v.denominator.bit_length()) // 2
    try:
        f = math.ldexp(math.sqrt(float(v / Fraction(4) ** e)), e)
    except OverflowError:
        return None
    return f if math.isfinite(f) else None


def stirling_error(n):
    if n <= 15:
        if (2 * n) % 1 == 0:
            return HALVES[int(2 * n)]
        return math.lgamma(n + 1) - (n + 0.5) * math.log(n) + n - 0.5 * math.log(2 * math.pi)
    nn = n * n
    s0, s1, s2, s3, s4 = 1 / 12, 1 / 360, 1 / 1260, 1 / 1680, 1 / 1188
    if n > 500:
        return (s0 - s1 / nn) / n
    if n > 80:
        return (s0 - (s1 - s2 / nn) / nn) / n
    if n > 35:
        return (s0 - (s1 - (s2 - s3 / nn) / nn) / nn) / n
    return (s0 - (s1 - (s2 - (s3 - s4 / nn) / nn) / nn) / nn) / n


def bd0(x, m):
    """x ln(x/m) + m - x by its series where x is near m (Loader's deviance term)."""
    if abs(x - m) < 0.1 * (x + m):
        v = (x - m) / (x + m)
        s = (x - m) * v
        if abs(s) < sys.float_info.min:
            return s
        ej = 2 * x * v
        v *= v
        for j in range(1, 1000):
            ej *= v
            following = s + ej / (2 * j + 1)
            if following == s:
                return following
            s = following
    return x * math.log(x / m) + m - x


def deviance_term(x, m):
    return m if x == 0 else bd0(x, m)


def binomial_log_pmf(k, n, p, q):
    """ln P(X = k) for a binomial X by Loader's saddle-point terms (q = 1 - p given apart)."""
    if k == 0:
        return -math.inf if q == 0 else -bd0(n, n * q) - n * p if p < 0.1 else n * math.log(q)
    if k == n:
        return -math.inf if p == 0 else -bd0(n, n * p) - n * q if q < 0.1 else n * math.log(p)
    if p == 0 or q == 0:
        return -math.inf
    lc = stirling_error(n) - stirling_error(k) - stirling_error(n - k) - bd0(k, n * p) - bd0(n - k, n * q)
    lf = math.log(2 * math.pi) + math.log(k) + math.log1p(-k / n)
    return lc - 0.5 * lf


def poisson_log_pmf(k, m):
    if k == 0:
        return -m
    return -stirling_error(k) - bd0(k, m) - 0.5 * math.log(2 * math.pi * k)


def mean_at(hi, lo, how=None):
    """The mean, its complement (binomial links) and dmu/deta at eta = hi + lo."""
    how = how or link
    if how == "logit":
        down = math.exp(-hi) * (1 - lo) if -hi < 709.78 else math.inf
        up = math.exp(hi) * (1 + lo) if hi < 709.78 else math.inf
        mu, rest = 1 / (1 + down), 1 / (1 + up)
        return mu, rest, mu * rest
    if how == "normit":
        density = math.exp(-0.5 * hi * hi) / ROOT_TWO_PI
        return float(special.ndtr(hi)) + density * lo, float(special.ndtr(-hi)) - density * lo, density
    if how == "gompit":
        e = (math.exp(hi) if hi < 709.78 else math.inf) * (1 + lo)
        return -math.expm1(-e), math.exp(-e), (math.exp(hi - e) if hi - e < 709.78 else math.inf) * (1 + lo)
    mu = (math.exp(hi) if hi < 709.78 else math.inf) * (1 + lo)
    return mu, math.nan, mu


def eta_of(mu, rest, how=None):
    how = how or link
    if how == "logit":
        return math.log(mu / rest)
    if how == "normit":
        return -NormalDist().inv_cdf(rest)
    if how == "gompit":
        return math.log(-math.log(rest))
    return math.log(mu)


def weight(how, hi, mi, mu, rest):
    """A binomial pattern's weight m (dmu/deta)^2 / (mu (1 - mu)), in logarithms for the normit and
    gompit links so that it neither overflows nor turns 0/0 far in a tail."""
    if how == "logit":
        return mi * mu * rest
    if how == "normit":
        log_density = -0.5 * hi * hi - math.log(ROOT_TWO_PI)
        return mi * math.exp(2 * log_density - float(special.log_ndtr(hi)) - float(special.log_ndtr(-hi)))
    e = math.exp(hi) if hi < 709.78 else math.inf
    log_mu = math.log(-math.expm1(-e)) if e > 0 else hi
    return mi * math.exp(2 * hi - e - log_mu) if math.isfinite(e) else 0.0


def solve(a):
    """The inverse of a by Gauss-Jordan elimination in exact fractions."""
    k = len(a)
    rows_ = [list(a[i]) + [Fraction(int(i == j)) for j in range(k)] for i in range(k)]
    for col in range(k):
        pivot = next(r for r in range(col, k) if rows_[r][col] != 0)
        rows_[col], rows_[pivot] = rows_[pivot], rows_[col]
        lead = rows_[col][col]
        rows_[col] = [v / lead for v in rows_[col]]
        for r in range(k):
            if r != col and rows_[r][col] != 0:
                factor = rows_[r][col]
                rows_[r] = [v - factor * w for v, w in zip(rows_[r], rows_[col])]
    return [row[k:] for row in rows_]


def weighted(X, target, w):
    """Weighted least squares in exact fractions: the coefficients rounded once, and (X'WX)^-1."""
    W = [Fraction(v) for v in w]
    T = [Fraction(v) for v in target]
    xtx = [[sum(wi * a[i] * b[i] for i, wi in enumerate(W)) for b in X] for a in X]
    inverse = solve(xtx)
    xty = [sum(wi * a[i] * T[i] for i, wi in enumerate(W)) for a in X]
    return [float(sum(inverse[i][j] * xty[j] for j in range(len(X)))) for i in range(len(X))], inverse


def spread(values, w):
    total = sum(w)
    mean = sum(wi * v for wi, v in zip(w, values)) / total
    return sum(wi * (v - mean) ** 2 for wi, v in zip(w, values))


c, k_cats = len(continuous), len(categorical)
n = len(y)
if not terms:
    raise ValueError("The model needs at least one term.")
if n == 0:
    raise ValueError("There are no rows to fit.")
m_rows = trials if trials is not None else [1.0] * n


def whole(v):
    return math.isfinite(v) and v >= 0 and v == int(v) and v <= 2.0**53


if binomial:
    if any(not (whole(t) and t >= 1) for t in m_rows):
        raise ValueError("The trials must be whole numbers of at least 1.")
    if any(not whole(v) or v > t for v, t in zip(y, m_rows)):
        raise ValueError("The events must be whole numbers from 0 to the trials.")
else:
    if any(not whole(v) for v in y):
        raise ValueError("The counts must be whole numbers of at least 0.")
    if exposure is not None and any(not (math.isfinite(v) and v > 0) for v in exposure):
        raise ValueError("The exposure must be above 0.")
events_all, total_all = sum(y), sum(m_rows)
if binomial and (events_all == 0 or events_all == total_all):
    raise ValueError("The response needs both events and nonevents.")
if not binomial and events_all == 0:
    raise ValueError("The counts are all 0.")

# The covariate patterns: binomial rows with the same value of every predictor in the model are one.
in_model = sorted({f for t in terms for f in t})
members = []
if binomial:
    where = {}
    for i in range(n):
        key = tuple(continuous[f]["values"][i] + 0.0 if f < c else categorical[f - c]["codes"][i] for f in in_model)
        if key in where:
            members[where[key]].append(i)
        else:
            where[key] = len(members)
            members.append([i])
else:
    members = [[i] for i in range(n)]
first = [g[0] for g in members]
k = len(members)
Y = [sum(y[i] for i in g) for g in members]
M = [sum(m_rows[i] for i in g) for g in members]
offset = [0.0 if exposure is None else math.log(exposure[i]) for i in first]
values = [[Fraction(col["values"][i]) for i in first] for col in continuous]
codes = [[cat["codes"][i] for i in first] for cat in categorical]


def design(model):
    """The constant, then each term's columns (a categorical predictor's levels past its first as
    (1, 0) indicators, times the term's continuous values)."""
    X = [[Fraction(1)] * k]
    meta = [(None, [], [], [])]
    for t in model:
        term = terms[t]
        conts = [f for f in term if f < c]
        cats = [f - c for f in term if f >= c]
        for levels in itertools.product(*[range(1, len(categorical[g]["levels"])) for g in cats]):
            column = []
            for i in range(k):
                v = Fraction(1)
                for f in conts:
                    v *= values[f][i]
                if any(codes[g][i] != level for g, level in zip(cats, levels)):
                    v = Fraction(0)
                column.append(v)
            X.append(column)
            meta.append((t, list(levels), conts, cats))
    return X, meta


def unit_deviance(yi, mi, mu, rest):
    if binomial:
        return 2 * (deviance_term(yi, mi * mu) + deviance_term(mi - yi, mi * rest))
    return 2 * deviance_term(yi, mu)


def means(X, b, how):
    mu, rest, d, w = [], [], [], []
    for i in range(k):
        eta = Fraction(offset[i]) + sum(X[j][i] * Fraction(bj) for j, bj in enumerate(b))
        hi = float(eta)
        lo = float(eta - Fraction(hi)) if math.isfinite(hi) else 0.0
        mi, ri, di = mean_at(hi, lo, how)
        mu.append(mi)
        rest.append(ri)
        d.append(di)
        w.append(weight(how, hi, M[i], mi, ri) if binomial else mi)
    return mu, rest, d, w


def working(mu, rest, d):
    """Each pattern's working residual: above a mean of one half from 1 - mu, so a pattern with every
    trial an event keeps its digits; 0 where dmu/deta underflows (its weight is 0 there too)."""
    out = []
    for i in range(k):
        if not binomial:
            gap, slope = Y[i] - mu[i], d[i]
        else:
            gap = (Y[i] - M[i]) + M[i] * rest[i] if mu[i] > 0.5 else Y[i] - M[i] * mu[i]
            slope = M[i] * d[i]
        out.append(0.0 if slope == 0 else gap / slope)
    return out


SEPARATED_EVENTS = "The predictors separate the events from the nonevents (completely or nearly), so the coefficients run off without bound and the model cannot be fitted."
SEPARATED_COUNTS = "Some fitted means run to 0 where the counts are all 0, so the coefficients run off without bound and the model cannot be fitted."


def full_rank(rows):
    """Whether these columns are independent, in exact fractions."""
    keep = []
    for column in rows:
        left = list(column)
        for other in keep:
            size = sum(v * v for v in other)
            share = sum(a * b for a, b in zip(left, other)) / size
            left = [a - share * b for a, b in zip(left, other)]
        if all(v == 0 for v in left):
            return False
        keep.append(left)
    return True


def no_rise(trial, current):
    """Whether a step's deviance is no higher than the last, to rounding."""
    return math.isfinite(trial) and (math.isnan(current) or trial <= current + ROUNDING * max(abs(current), 1.0))


def newton(X, start, how, deviance_at):
    """Newton's method on the observed information from start, each step halved while the deviance
    rises: the coefficients and the ones before the last step, or None if it does not settle."""
    p = len(start)
    b = list(start)
    current = deviance_at(b)
    last = math.inf
    for _ in range(MOST_STEPS):
        score = [Fraction(0)] * p
        information = [[Fraction(0)] * p for _ in range(p)]
        for i in range(k):
            eta = Fraction(offset[i]) + sum(X[j][i] * Fraction(bj) for j, bj in enumerate(b))
            hi = float(eta)
            lo = float(eta - Fraction(hi)) if math.isfinite(hi) else 0.0
            mu, rest, d = mean_at(hi, lo, how)
            if how == "gompit":
                e = math.exp(hi) if hi < 709.78 else math.inf
                r, slope = (e / mu if mu > 0 else math.inf), 1 - e
            else:
                r, slope = (d / (mu * rest) if mu * rest > 0 else math.inf), -hi
            if d == 0 or not (math.isfinite(r) and math.isfinite(slope)):
                continue
            gap = (Y[i] - M[i]) + M[i] * rest if mu > 0.5 else Y[i] - M[i] * mu
            q = r * (slope - r * (rest - mu))
            u = Fraction(gap * r)
            v = Fraction(M[i] * d * r - gap * q)
            for a in range(p):
                score[a] += X[a][i] * u
                for c in range(a + 1):
                    information[a][c] += X[a][i] * X[c][i] * v
        for a in range(p):
            for c in range(a):
                information[c][a] = information[a][c]
        try:
            inverse = solve(information)
        except (StopIteration, ZeroDivisionError):
            return None
        step = [float(sum(inverse[a][c] * score[c] for c in range(p))) for a in range(p)]
        worst = 0.0
        for a in range(p):
            se = float(inverse[a][a])
            if not se > 0 or not math.isfinite(step[a]):
                return None
            worst = max(worst, abs(step[a]) / math.sqrt(se))
        scale, halvings = 1.0, 0
        following = [bj + sj for bj, sj in zip(b, step)]
        trial = deviance_at(following)
        while not no_rise(trial, current) and halvings < MOST_HALVINGS:
            scale *= 0.5
            halvings += 1
            following = [bj + scale * sj for bj, sj in zip(b, step)]
            trial = deviance_at(following)
        if not no_rise(trial, current):
            return None
        previous, b, current = b, following, trial
        if scale * worst <= CONVERGED or (worst < STAGNANT and worst > STALLED * last):
            return b, previous
        last = worst
    return None


def fit(model, how=None):
    """The maximum-likelihood fit of the model of these terms, by Fisher's scoring. The normit's and
    gompit's tails fall far faster than the logit's, so a mean within 1e-13 of 0 or 1 need not mean
    separation; whether the optimum exists does not depend on the link, so the logit's fit decides."""
    how = how or link
    X_all, meta = design(model)
    # The aliased columns: what is left of each after the ones kept before it.
    keep, aliased = [], []
    ones = [Fraction(1)] * k
    for j, column in enumerate(X_all):
        size = sum(v * v for v in column) if j == 0 else spread(column, ones)
        if len(keep) >= k or size == 0:
            aliased.append(True)
            continue
        if keep:
            inverse = solve([[sum(X_all[a][i] * X_all[b][i] for i in range(k)) for b in keep] for a in keep])
            xty = [sum(X_all[a][i] * column[i] for i in range(k)) for a in keep]
            coef = [sum(inverse[r][s] * xty[s] for s in range(len(keep))) for r in range(len(keep))]
            left = [column[i] - sum(coef[r] * X_all[keep[r]][i] for r in range(len(keep))) for i in range(k)]
            if sum(v * v for v in left) <= ALIAS * size:
                aliased.append(True)
                continue
        aliased.append(False)
        keep.append(j)
    p = len(keep)
    if p <= 1 and model:
        raise ValueError("None of the terms can be estimated from these data.")
    if k < p:
        raise ValueError(f"A model with {p} coefficients needs at least {p} different settings of the predictors.")
    X = [X_all[j] for j in keep]
    # The start: each pattern's own chance moved half an event toward the middle (a count plus a tenth).
    start = [((Y[i] + 0.5) / (M[i] + 1), (M[i] - Y[i] + 0.5) / (M[i] + 1)) if binomial else (Y[i] + 0.1, math.nan) for i in range(k)]
    eta0 = [eta_of(mu, rest, how) - o for (mu, rest), o in zip(start, offset)]
    w0 = []
    for (mu, rest), mi in zip(start, M):
        eta = eta_of(mu, rest, how)
        mean, r, _ = mean_at(eta, 0.0, how)
        w0.append(weight(how, eta, mi, mean, r) if binomial else mean)
    b = [v if math.isfinite(v) else 0.0 for v in weighted(X, eta0, w0)[0]]

    def deviance_at(b):
        mu, rest, _, w = means(X, b, how)
        if any(not (v >= 0 and math.isfinite(v)) for v in w):
            return math.nan
        return sum(unit_deviance(Y[i], M[i], mu[i], rest[i]) for i in range(k))

    last, converged = math.inf, False
    before = list(b)
    current = deviance_at(b)
    for _ in range(MOST_STEPS):
        mu, rest, d, w = means(X, b, how)
        if any(not (v >= 0 and math.isfinite(v)) for v in w):
            break
        steps, inverse = weighted(X, working(mu, rest, d), w)
        step = [v if math.isfinite(v) else 0.0 for v in steps]
        # Full scoring steps overshoot on a model that fits badly, so a step that raises the
        # deviance is halved until it does not.
        scale, halvings = 1.0, 0
        following = [bj + sj for bj, sj in zip(b, step)]
        trial = deviance_at(following)
        while not no_rise(trial, current) and halvings < MOST_HALVINGS:
            scale *= 0.5
            halvings += 1
            following = [bj + scale * sj for bj, sj in zip(b, step)]
            trial = deviance_at(following)
        if not no_rise(trial, current):
            break
        worst = 0.0
        for j, sj in enumerate(step):
            se = math.sqrt(float(inverse[j][j]))
            if se > 0:
                worst = max(worst, abs(scale * sj) / se)
        before, b, current = b, following, trial
        if worst <= CONVERGED or (worst < STAGNANT and worst > STALLED * last):
            converged = True
            break
        last = worst
    # Steps still shrinking slowly at rounding's level when the steps run out are as close as it gets.
    converged = converged or last < STAGNANT
    if not converged and how in ("normit", "gompit"):
        # Fisher's scoring need not settle for the normit and gompit, whose expected information can
        # differ from the observed so far that its steps circle the optimum or creep away from it;
        # Newton's method on the observed information settles there.
        polished = newton(X, b, how, deviance_at)
        if polished is not None:
            b, before = polished
            converged = True
    mu, rest, d, w = means(X, b, how)
    rate = sum(Y) / sum(math.exp(o) for o in offset)

    def moving(i):
        """A row whose chance runs to 0 or 1 is separated only while its linear predictor still runs off."""
        if not converged:
            return True
        now = float(sum(X[j][i] * Fraction(bj) for j, bj in enumerate(b)))
        then = float(sum(X[j][i] * Fraction(bj) for j, bj in enumerate(before)))
        return abs(now - then) > MOVING

    separated = any(
        ((Y[i] == 0 and mu[i] < SEPARATED) or (Y[i] == M[i] and rest[i] < SEPARATED)) and moving(i) if binomial
        else Y[i] == 0 and mu[i] / math.exp(offset[i]) < SEPARATED * rate
        for i in range(k)
    )
    if not separated and binomial:
        # Quasi-complete separation can settle too: the optimum exists only if the rows whose
        # chance stays inside (0, 1) fix every coefficient.
        def extreme(i):
            return (Y[i] == 0 and mu[i] < SEPARATED) or (Y[i] == M[i] and rest[i] < SEPARATED)
        if any(extreme(i) for i in range(len(Y))):
            inside = [i for i in range(len(Y)) if not extreme(i)]
            separated = len(inside) < p or not full_rank([[column[i] for i in inside] for column in X])
    if separated and not binomial:
        # The counts' optimum exists when the rows with a count above 0 alone fix every
        # coefficient (Haberman, 1974), however small the means of the zeros come out.
        positive = [i for i in range(k) if Y[i] > 0]
        separated = len(positive) < p or not full_rank([[column[i] for i in positive] for column in X])
    if separated and binomial and how != "logit":
        try:
            fit(model, "logit")
            separated = False
        except ValueError as error:
            if str(error) != SEPARATED_EVENTS:
                raise
    if separated or any(not (v >= 0 and math.isfinite(v)) for v in w):
        raise ValueError(SEPARATED_EVENTS if binomial else SEPARATED_COUNTS)
    if not converged:
        raise ValueError("The fit did not converge.")
    inverse = weighted(X, working(mu, rest, d), w)[1]
    W = [Fraction(v) for v in w]
    leverage = [float(W[i] * sum(X[a][i] * inverse[a][bb] * X[bb][i] for a in range(p) for bb in range(p))) for i in range(k)]
    deviance = 0.0
    for i in range(k):
        deviance += unit_deviance(Y[i], M[i], mu[i], rest[i])
    return {"X": X_all, "meta": meta, "keep": keep, "aliased": aliased, "b": b, "mu": mu, "rest": rest, "w": w,
            "inverse": inverse, "leverage": leverage, "deviance": deviance}


def wald(fitted, own):
    """b'V^-1 b over these kept coefficients."""
    block = [[fitted["inverse"][a][bb] for bb in own] for a in own]
    bs = [Fraction(fitted["b"][a]) for a in own]
    inv = solve(block)
    return max(float(sum(bs[r] * inv[r][s] * bs[s] for r in range(len(own)) for s in range(len(own)))), 0.0)


def test(df, w_value, lr):
    w_value, lr = finite(w_value), finite(lr)
    return {"df": df, "wald": w_value, "waldP": None if w_value is None else float(stats.chi2.sf(w_value, df)),
            "lr": lr, "lrP": None if lr is None else float(stats.chi2.sf(lr, df))}


model = list(range(len(terms)))
fitted = fit(model)
null = fit([])
keep, meta, b, inverse = fitted["keep"], fitted["meta"], fitted["b"], fitted["inverse"]
p = len(keep)
W = [Fraction(v) for v in fitted["w"]]

# The coefficients with their standard errors, z, two-sided p and VIF.
coefficients = []
for j, (t, levels, conts, cats) in enumerate(meta):
    entry = {"term": t, "levels": levels}
    if fitted["aliased"][j]:
        entry.update({"coef": None, "se": None, "z": None, "p": None, "vif": None, "aliased": True})
    else:
        a = keep.index(j)
        se = root(inverse[a][a])
        z = finite(b[a] / se) if se else None
        entry.update({
            "coef": finite(b[a]), "se": se, "z": z, "p": None if z is None else float(2 * stats.norm.sf(abs(z))),
            "vif": None if j == 0 else to_float(inverse[a][a] * spread(fitted["X"][j], W)), "aliased": False,
        })
    coefficients.append(entry)

# Wald and likelihood-ratio tests of all the terms and of each.
own_all = [a for a in range(p) if keep[a] > 0]
regression = test(len(own_all), wald(fitted, own_all), max(null["deviance"] - fitted["deviance"], 0.0)) if own_all else test(0, math.nan, math.nan)
term_tests = []
for t in model:
    own = [a for a in range(p) if meta[keep[a]][0] == t]
    if not own:
        term_tests.append({"df": 0, "wald": None, "waldP": None, "lr": None, "lrP": None})
        continue
    # A reduced model that cannot be fitted leaves this term without its likelihood-ratio test.
    try:
        lr = max(fit([u for u in model if u != t])["deviance"] - fitted["deviance"], 0.0)
    except (ValueError, StopIteration, ZeroDivisionError):
        lr = math.nan
    term_tests.append(test(len(own), wald(fitted, own), lr))

# The deviance and the log-likelihood on the rows as given.
pattern_of = [0] * n
for g, group in enumerate(members):
    for i in group:
        pattern_of[i] = g


def row_sums(fit_):
    deviance, log_l = [], []
    for i in range(n):
        g = pattern_of[i]
        mu, rest = fit_["mu"][g], fit_["rest"][g]
        deviance.append(unit_deviance(y[i], m_rows[i], mu, rest))
        log_l.append(binomial_log_pmf(y[i], m_rows[i], mu, rest) if binomial else poisson_log_pmf(y[i], mu))
    return math.fsum(deviance), math.fsum(log_l)


row_deviance, log_l = row_sums(fitted)
null_deviance = row_sums(null)[0]
if null_deviance > 0:
    r_squared = 1 - row_deviance / null_deviance
    r_squared_adj = max(1 - (row_deviance + (p - 1)) / null_deviance, 0.0)
else:
    r_squared = r_squared_adj = None
aic = -2 * log_l + 2 * p
aicc = finite(aic + 2 * p * (p + 1) / (n - p - 1)) if n > p + 1 else None
bic = -2 * log_l + p * math.log(n)

# The goodness of fit, on the patterns.
mu_f, rest_f = fitted["mu"], fitted["rest"]
expected = [M[i] * mu_f[i] if binomial else mu_f[i] for i in range(k)]
pearson = 0.0
for i in range(k):
    v = expected[i] * rest_f[i] if binomial else expected[i]
    pearson += (Y[i] - expected[i]) ** 2 / v
df_fit = max(k - p, 0)


def fit_test(chi):
    return {"df": df_fit, "chi": finite(chi), "p": finite(float(stats.chi2.sf(chi, df_fit))) if df_fit > 0 else None}


goodness = {"deviance": fit_test(fitted["deviance"]), "pearson": fit_test(pearson), "hosmerLemeshow": None}
auc = None
if binomial:
    order = sorted(range(k), key=lambda i: (mu_f[i], first[i]))
    groups, cumulative = [], 0
    for i in order:
        cumulative += int(M[i])
        g = -(-10 * cumulative // int(total_all))
        if groups and groups[-1][0] == g:
            groups[-1][1].append(i)
        else:
            groups.append((g, [i]))
    if len(groups) >= 3:
        chi, listed = [], []
        for _, members_g in groups:
            ev = sum(Y[i] for i in members_g)
            tr = sum(M[i] for i in members_g)
            e = float(sum(Fraction(M[i]) * Fraction(mu_f[i]) for i in members_g))
            e_rest = float(sum(Fraction(M[i]) * Fraction(rest_f[i]) for i in members_g))
            chi.append((ev - e) ** 2 / (e * e_rest / tr))
            listed.append({"events": ev, "trials": tr, "expected": finite(e)})
        chi_total = 0.0
        for v in chi:
            chi_total += v
        df_hl = len(groups) - 2
        goodness["hosmerLemeshow"] = {"df": df_hl, "chi": finite(chi_total), "p": finite(float(stats.chi2.sf(chi_total, df_hl))), "groups": listed}
    # The area under the ROC curve: each event against each nonevent of a smaller fitted chance, ties half.
    below, concordant, i = 0.0, Fraction(0), 0
    while i < len(order):
        j = i
        while j < len(order) and mu_f[order[j]] == mu_f[order[i]]:
            j += 1
        tie_events = sum(Y[a] for a in order[i:j])
        tie_nonevents = sum(M[a] - Y[a] for a in order[i:j])
        concordant += Fraction(tie_events) * Fraction(below + 0.5 * tie_nonevents)
        below += tie_nonevents
        i = j
    auc = to_float(concordant / (Fraction(events_all) * Fraction(total_all - events_all)))

# Odds ratios (logit) or rate ratios (log) for the predictors in no other term.
ratios = []
if link in ("logit", "log"):
    zq = NormalDist().inv_cdf(0.5 + 0.5 * level)

    def grow(v):
        try:
            return math.exp(v)
        except OverflowError:
            return math.inf

    def interval(est, se):
        return finite(grow(est)), finite(grow(est - zq * se)), finite(grow(est + zq * se))

    def place(j):
        return keep.index(j) if j in keep else None

    for f in range(c + k_cats):
        holding = [t for t in model if f in terms[t]]
        if len(holding) != 1 or len(terms[holding[0]]) != 1:
            continue
        t = holding[0]
        own = [j for j in range(len(meta)) if meta[j][0] == t]
        if f < c:
            a = place(own[0])
            if a is None:
                continue
            u = units[f] if units else 1.0
            ratio, lower, upper = interval(b[a] * u, math.sqrt(float(inverse[a][a])) * abs(u))
            ratios.append({"predictor": f, "unit": u, "levelA": None, "levelB": None, "ratio": ratio, "lower": lower, "upper": upper})
        else:
            count = len(categorical[f - c]["levels"])
            column_of = {meta[j][1][0]: j for j in own}
            for la in range(1, count):
                for lb in range(la):
                    a = place(column_of[la]) if la in column_of else None
                    bb = place(column_of[lb]) if lb in column_of else None
                    if a is None or (lb > 0 and bb is None):
                        continue
                    if bb is None:
                        est, var = b[a], float(inverse[a][a])
                    else:
                        est = b[a] - b[bb]
                        var = float(inverse[a][a]) + float(inverse[bb][bb]) - 2 * float(inverse[a][bb])
                    ratio, lower, upper = interval(est, math.sqrt(max(var, 0.0)))
                    ratios.append({"predictor": f, "unit": None, "levelA": la, "levelB": lb, "ratio": ratio, "lower": lower, "upper": upper})

# Each pattern's fit, deviance residual, standardized residual and leverage, and the unusual ones.
fits, residuals, standardized = [], [], []
limit = min(3 * p / k, 0.99)
unusual = []
for i in range(k):
    dv = max(unit_deviance(Y[i], M[i], mu_f[i], rest_f[i]), 0.0)
    r = math.sqrt(dv) if Y[i] >= expected[i] else -math.sqrt(dv)
    h = fitted["leverage"][i]
    s = finite(r / math.sqrt(1 - h)) if 1 - h > LEVERAGE_ONE else None
    fits.append(finite(mu_f[i]))
    residuals.append(finite(r))
    standardized.append(s)
    large, far = s is not None and abs(s) > 2, h > limit
    if large or far:
        unusual.append({"row": rows[first[i]], "y": Y[i], "trials": M[i] if binomial else None, "fit": finite(mu_f[i]),
                        "residual": finite(r), "standardized": s, "largeResidual": large, "unusualX": far})

# The equation at each combination of the levels of the categorical predictors in the model.
present = [g for g in range(k_cats) if c + g in in_model]
equations = []
if math.prod(len(categorical[g]["levels"]) for g in present) <= MOST_EQUATIONS:
    monomials = []
    for _, _, conts, _ in meta:
        if sorted(conts) not in monomials:
            monomials.append(sorted(conts))
    for combo in itertools.product(*[range(len(categorical[g]["levels"])) for g in present]):
        at = [None] * k_cats
        for g, lv in zip(present, combo):
            at[g] = lv
        parts = [Fraction(0)] * len(monomials)
        for j, (_, levels, conts, cats) in enumerate(meta):
            if not fitted["aliased"][j] and all(at[g] == lv for g, lv in zip(cats, levels)):
                parts[monomials.index(sorted(conts))] += Fraction(b[keep.index(j)])
        equations.append({"levels": at, "terms": [{"monomial": mono, "coef": to_float(v)} for mono, v in zip(monomials, parts)]})

# Predictions at the new settings: the linear predictor x0'b (plus ln exposure), its standard error
# sqrt(x0' V x0), the mean there and its interval through the link, and dmu/deta times the standard error.
predictions = None
if predict is not None:
    zp = NormalDist().inv_cdf(1 - (1 - level) / 2)
    X_all = fitted["X"]
    plain = solve([[sum(X_all[a][i] * X_all[bb][i] for i in range(k)) for bb in keep] for a in keep])

    def quadratic(v, x):
        return sum(x[a] * v[a][bb] * x[bb] for a in range(p) for bb in range(p))

    most = max(quadratic(plain, [X_all[j][i] for j in keep]) for i in range(k))
    predictions = []
    for r, row in enumerate(predict["rows"]):
        x0 = []
        for j in keep:
            _, levels, conts, cats = meta[j]
            v = Fraction(1)
            for f in conts:
                v *= Fraction(predict["continuous"][f][r])
            if any(predict["categorical"][g][r] != lv for g, lv in zip(cats, levels)):
                v = Fraction(0)
            x0.append(v)
        eta = Fraction(0.0 if predict.get("exposure") is None else math.log(predict["exposure"][r]))
        eta += sum(x0[a] * Fraction(b[a]) for a in range(p))
        se_eta = math.sqrt(max(float(quadratic(inverse, x0)), 0.0))

        def at(e):
            hi = float(e)
            return mean_at(hi, float(e - Fraction(hi)) if math.isfinite(hi) else 0.0)

        mu, _, d = at(eta)
        wide = Fraction(zp * se_eta)
        predictions.append({
            "row": row, "fit": finite(mu), "se": finite(d * se_eta),
            "lower": finite(at(eta - wide)[0]), "upper": finite(at(eta + wide)[0]),
            "beyond": quadratic(plain, x0) > most * (1 + Fraction(1, 10**9)),
        })

result = {
    "n": n, "patterns": k, "rank": p, "link": link,
    "events": events_all if binomial else None, "trials": total_all if binomial else None,
    "coefficients": coefficients, "ratios": ratios,
    "deviance": finite(row_deviance), "nullDeviance": finite(null_deviance),
    "devianceRSquared": finite(r_squared), "devianceRSquaredAdj": finite(r_squared_adj),
    "logLikelihood": finite(log_l), "aic": finite(aic), "aicc": aicc, "bic": finite(bic), "auc": auc,
    "regression": regression, "terms": term_tests, "goodness": goodness, "equations": equations,
    "fits": fits, "residuals": residuals, "standardized": standardized,
    "leverage": [finite(h) for h in fitted["leverage"]], "unusual": unusual,
}
if predictions is not None:
    result["predictions"] = predictions
names = [col["name"] for col in continuous] + [cat["name"] for cat in categorical]
for entry in coefficients:
    label = "Constant" if entry["term"] is None else "*".join(names[f] for f in terms[entry["term"]])
    if entry["levels"]:
        cats = [f - c for f in terms[entry["term"]] if f >= c]
        label += " (" + ", ".join(categorical[g]["levels"][lv] for g, lv in zip(cats, entry["levels"])) + ")"
    shown = "aliased" if entry["aliased"] else format(entry["coef"], ".6g") if entry["coef"] is not None else "beyond the doubles"
    print(f"{label}: {shown}")
print(f"Deviance R-sq = {100 * r_squared:.2f}%, AIC = {aic:.6g}" if r_squared is not None else f"AIC = {aic:.6g}")
for entry in predictions or []:
    shown = "beyond the doubles" if entry["fit"] is None else format(entry["fit"], ".6g")
    print(f"Row {entry['row']}: fit {shown}" + (" (beyond the data)" if entry["beyond"] else ""))
"#;

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

/// A categorical predictor's levels in the rows used, in the column's natural order, and each
/// row's level.
struct Factor {
    name: String,
    levels: Vec<String>,
    codes: Vec<usize>,
}

/// The rows used: each one's events or count, its trials or exposure, the continuous predictors,
/// the categorical ones, the rows' numbers, and the event (a one-trial-a-row binary response).
struct Observations {
    y: Vec<f64>,
    extra: Option<Vec<f64>>,
    x: Vec<Vec<f64>>,
    factors: Vec<Factor>,
    rows: Vec<usize>,
    event: Option<String>,
    /// The rows to predict at, with their exposures when the counts have one.
    new: Option<(NewRows, Option<Vec<f64>>)>,
}

fn observations(worksheet: &Worksheet, settings: &GlmSettings, regional: Regional, natural: Natural) -> Result<Observations, String> {
    let response = values_of(worksheet, settings.response);
    // A binary response of one trial a row is read as text: the event or not.
    let labelled = settings.binary && settings.extra.is_none();
    let labels: Vec<Option<String>> = if labelled { response.iter().map(label).collect() } else { Vec::new() };
    let extra = settings.extra.map(|column| values_of(worksheet, column));
    let continuous: Vec<_> = settings.continuous.iter().map(|&column| values_of(worksheet, column)).collect();
    let groups: Vec<_> = settings
        .categorical
        .iter()
        .map(|&column| group_index(worksheet, Some(column), regional, natural).ok_or("A categorical predictor is not in the worksheet."))
        .collect::<Result<_, _>>()?;
    let mut used = Vec::new();
    'rows: for (i, value) in response.iter().enumerate() {
        let present = if labelled { labels[i].is_some() } else { finite(value).is_some() };
        if !present || extra.is_some_and(|e| e.get(i).and_then(finite).is_none()) {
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
    let (y, event) = if labelled {
        let mut seen: Vec<&String> = used.iter().filter_map(|&i| labels[i].as_ref()).collect();
        seen.sort();
        seen.dedup();
        if seen.len() > 2 {
            return Err(format!(
                "The response has {} different values; binary logistic regression needs two, the event and the other (or give the trials, with the response as each row's events).",
                seen.len()
            ));
        }
        let event = settings
            .event
            .as_deref()
            .map(js::trim)
            .filter(|event| !event.is_empty())
            .map(str::to_owned)
            .or_else(|| default_event(used.iter().map(|&i| &labels[i])))
            .ok_or("There are no rows to fit.")?;
        if !seen.iter().any(|value| **value == event) {
            return Err(format!("The event, {event}, is not a value of the response."));
        }
        (used.iter().map(|&i| if labels[i].as_deref() == Some(event.as_str()) { 1.0 } else { 0.0 }).collect(), Some(event))
    } else {
        (used.iter().filter_map(|&i| finite(&response[i])).collect(), None)
    };
    let present: Vec<Vec<usize>> = groups
        .iter()
        .map(|group| {
            let mut present: Vec<usize> = used.iter().filter_map(|&i| group.of[i]).collect();
            present.sort_unstable();
            present.dedup();
            present
        })
        .collect();
    if present.iter().any(|levels| levels.len() > MOST_LEVELS) {
        return Err(format!("A categorical predictor may have at most {MOST_LEVELS} levels."));
    }
    let factors = groups
        .iter()
        .zip(&present)
        .map(|(group, present)| Factor {
            name: group.name.clone(),
            levels: present.iter().map(|&g| group.labels[g].clone()).collect(),
            codes: used.iter().filter_map(|&i| group.of[i]).map(|g| present.iter().position(|&q| q == g).unwrap_or(0)).collect(),
        })
        .collect();
    // The rows to predict at: no response, and, for counts over an exposure, an exposure.
    let exposure = extra.filter(|_| !settings.binary);
    let new = if settings.predict {
        let rows = new_rows(
            |i| if labelled { labels.get(i).is_some_and(Option::is_some) } else { response.get(i).and_then(finite).is_some() },
            &continuous,
            &groups,
            &present,
            |i| exposure.is_none_or(|e| e.get(i).and_then(finite).is_some()),
        )?;
        let exposures = exposure.map(|e| rows.rows.iter().filter_map(|&r| finite(&e[r - 1])).collect());
        Some((rows, exposures))
    } else {
        None
    };
    Ok(Observations {
        y,
        extra: extra.map(|column| used.iter().filter_map(|&i| finite(&column[i])).collect()),
        x: continuous.iter().map(|column| used.iter().filter_map(|&i| finite(&column[i])).collect()).collect(),
        factors,
        rows: used.iter().map(|i| i + 1).collect(),
        event,
        new,
    })
}

/// The run of Binary logistic regression or Poisson regression: its Python, its meta and the
/// engine's input.
pub fn glm_script(worksheet: &Worksheet, settings: &GlmSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let terms = model_terms(&settings.model, settings.continuous.len(), settings.categorical.len())
        .ok_or("The model must be linear, with interactions or quadratic.")?;
    if settings.continuous.is_empty() && settings.categorical.is_empty() {
        return Err("The model needs at least one predictor.".to_owned());
    }
    let link = if settings.binary { settings.link.as_str() } else { "log" };
    let obs = observations(worksheet, settings, regional, natural)?;
    let response = variable_name(worksheet, settings.response);
    let extra_name = settings.extra.map(|column| variable_name(worksheet, column));
    let continuous_names: Vec<String> = settings.continuous.iter().map(|&column| variable_name(worksheet, column)).collect();
    let continuous_py: Vec<String> = continuous_names
        .iter()
        .zip(&obs.x)
        .map(|(name, values)| format!("    {{\"name\": {}, \"values\": {}}},", json_text(name), py_list(values)))
        .collect();
    let categorical_py: Vec<String> = obs
        .factors
        .iter()
        .map(|f| {
            format!(
                "    {{\"name\": {}, \"levels\": {}, \"codes\": [{}]}},",
                json_text(&f.name),
                json_texts(&f.levels),
                f.codes.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")
            )
        })
        .collect();
    let level = settings.level;
    let (title, what) = if settings.binary {
        let what = match &obs.event {
            Some(event) => format!("Each row's event: 1 where {response} is {}, else 0.", json_text(event)),
            None => format!("Each row's events ({response})."),
        };
        ("Binary logistic regression", what)
    } else {
        ("Poisson regression", format!("Each row's count ({response})."))
    };
    let extra_py = |is: bool| match (&obs.extra, is) {
        (Some(values), true) => py_list(values),
        _ => "None".to_owned(),
    };
    let levels: Vec<Vec<String>> = obs.factors.iter().map(|f| f.levels.clone()).collect();
    let predicted = obs.new.as_ref().map(|(new, exposures)| {
        let (mut input, mut shown) = new_rows_json(new, &levels);
        if let Some(exposures) = exposures {
            input["exposure"] = json!(exposures);
            shown["exposure"] = json!(exposures);
        }
        (input, shown)
    });
    let predict_py = match &obs.new {
        Some((new, exposures)) => {
            let base = new_rows_py(Some(new));
            let exposure = exposures.as_ref().map_or_else(|| "None".to_owned(), |e| py_list(e));
            format!("{}, \"exposure\": {exposure}}}", &base[..base.len() - 1])
        }
        None => "None".to_owned(),
    };
    let mut code = format!(
        "# {title} of {response}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport itertools\nimport math\nimport sys\nfrom fractions import Fraction\nfrom statistics import NormalDist\n\nfrom scipy import special, stats\n\nbinomial = {}\nlink = {}  # logit, normit or gompit for events; log for counts\n# {what}\ny = {}\ntrials = {}  # each row's trials (None: one a row)\nexposure = {}  # each row's exposure (None: 1)\n# The continuous predictors.\ncontinuous = [\n{}\n]\n# The categorical predictors: their levels (the first the reference) and each row's level.\ncategorical = [\n{}\n]\n# The terms: each a list of predictors, the continuous first (0, 1, ...), then the categorical.\nterms = {}\nrows = [{}]  # each row's place in the worksheet\nlevel = {}  # the confidence level of the ratios' intervals\nunits = []  # each continuous predictor's step for its ratio (none: 1)\n# The rows to predict at (None: none): each continuous predictor's values, each categorical one's level and each exposure.\npredict = {}\n",
        if settings.binary { "True" } else { "False" },
        json_text(link),
        py_list(&obs.y),
        extra_py(settings.binary),
        extra_py(!settings.binary),
        continuous_py.join("\n"),
        categorical_py.join("\n"),
        serde_json::to_string(&terms).unwrap_or_default(),
        obs.rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
        js::number_to_string(level),
        predict_py,
    );
    code.push('\n');
    code.push_str(SCRIPT);
    let meta = json!({
        "binary": settings.binary,
        "response": response,
        "event": obs.event,
        "trials": if settings.binary { extra_name.clone() } else { None },
        "exposure": if settings.binary { None } else { extra_name },
        "continuous": continuous_names,
        "ranges": obs.x.iter().map(|values: &Vec<f64>| {
            let low = values.iter().copied().fold(f64::INFINITY, f64::min);
            let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            json!([low, high])
        }).collect::<Vec<_>>(),
        "categorical": obs.factors.iter().map(|f| json!({ "name": f.name, "levels": f.levels })).collect::<Vec<_>>(),
        "terms": terms,
        "model": settings.model,
        "link": link,
        "level": js::number(&js::to_precision(100.0 * settings.level, 12)),
        "residuals": settings.residuals,
        "decimals": if obs.event.is_some() { 0 } else { data_decimals(values_of(worksheet, settings.response).iter()) },
        "predict": predicted.as_ref().map(|(_, shown)| shown.clone()),
    });
    let mut input = json!({
        "y": obs.y,
        "link": link,
        "continuous": obs.x,
        "categorical": obs.factors.iter().map(|f| json!({ "levels": f.levels, "codes": f.codes })).collect::<Vec<_>>(),
        "terms": terms,
        "rows": obs.rows,
        "level": level,
    });
    if let Some(values) = &obs.extra {
        input[if settings.binary { "trials" } else { "exposure" }] = json!(values);
    }
    if let Some((predict, _)) = predicted {
        input["predict"] = predict;
    }
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// An odds or rate ratio's row name: a continuous predictor per its step, or level A against B.
pub fn ratio_name(meta: &Value, ratio: &Value) -> Value {
    let names = predictor_names(meta);
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    let f = ratio["predictor"].as_u64().unwrap_or(0) as usize;
    let name = json!(names.get(f).cloned().unwrap_or_default());
    if f < continuous {
        return m("glmPerUnit", &[("name", name), ("unit", num("number", &ratio["unit"]))]);
    }
    let levels = &meta["categorical"][f - continuous]["levels"];
    let level = |key: &str| levels[ratio[key].as_u64().unwrap_or(0) as usize].clone();
    m("glmLevelPair", &[("name", name), ("a", level("levelA")), ("b", level("levelB"))])
}

/// Binary logistic regression's or Poisson regression's result, from the engine's output and the
/// builder's meta.
pub fn read_glm(id: &str, meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::glm as words;
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let binary = meta["binary"].as_bool() == Some(true);
    let coefficients = value["coefficients"].as_array()?;
    let term_tests = value["terms"].as_array()?;
    let terms: Vec<Vec<usize>> = meta["terms"].as_array()?.iter().map(indices).collect();
    if coefficients.is_empty() || term_tests.len() != terms.len() {
        return None;
    }
    let names = predictor_names(&meta);
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let mut tables = Vec::new();
    // The response.
    if binary {
        let events = value["events"].as_f64().unwrap_or(f64::NAN);
        let trials = value["trials"].as_f64().unwrap_or(f64::NAN);
        let (event_row, other_row) = match meta["event"].as_str() {
            Some(event) => (m("glmEventRow", &[("value", json!(event))]), p("glmOtherRow")),
            None => (p("glmEventsRow"), p("glmNoneventsRow")),
        };
        tables.push(table(
            m("glmResponseCaption", &[("name", response.clone())]),
            &[(p("glmValue"), "text"), (p("glmCount"), "count")],
            vec![vec![event_row, json!(events)], vec![other_row, json!(trials - events)], vec![p("regTotal"), json!(trials)]],
        ));
    }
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
    // The coefficients.
    tables.push(table(
        p("regCoefCaption"),
        &[
            (p("regTerm"), "text"),
            (p("regCoef"), "sig6"),
            (p("regSeCoef"), "sig4"),
            (p("glmZ"), "fixed2"),
            (p("regP"), "p"),
            (p("fitVif"), "fixed2"),
        ],
        coefficients
            .iter()
            .map(|c| vec![coefficient_name(&meta, c), c["coef"].clone(), c["se"].clone(), c["z"].clone(), c["p"].clone(), c["vif"].clone()])
            .collect(),
    ));
    // The odds or rate ratios.
    let ratios = value["ratios"].as_array().cloned().unwrap_or_default();
    if !ratios.is_empty() {
        let level = json!(meta["level"].as_f64().unwrap_or(95.0));
        tables.push(table(
            p(if binary { "glmOddsCaption" } else { "glmRateCaption" }),
            &[
                (p("glmComparison"), "text"),
                (p(if binary { "glmOddsRatio" } else { "glmRateRatio" }), "sig4"),
                (m("glmLower", &[("level", num("number", &level))]), "sig4"),
                (m("glmUpper", &[("level", num("number", &level))]), "sig4"),
            ],
            ratios.iter().map(|r| vec![ratio_name(&meta, r), r["ratio"].clone(), r["lower"].clone(), r["upper"].clone()]).collect(),
        ));
    }
    // The model summary.
    let pct = |key: &str| value[key].as_f64().map_or(Value::Null, |r| json!(100.0 * r));
    let mut summary_columns = vec![
        (p("glmDevRsq"), "fixed2"),
        (p("glmDevRsqAdj"), "fixed2"),
        (p("glmAic"), "fixed2"),
        (p("fitAicc"), "fixed2"),
        (p("fitBic"), "fixed2"),
    ];
    let mut summary =
        vec![pct("devianceRSquared"), pct("devianceRSquaredAdj"), value["aic"].clone(), value["aicc"].clone(), value["bic"].clone()];
    if binary {
        summary_columns.push((p("glmAuc"), "fixed4"));
        summary.push(value["auc"].clone());
    }
    tables.push(table(p("regSummaryCaption"), &summary_columns, vec![summary]));
    // The deviance table: Wald and likelihood-ratio tests.
    let line = |name: Value, test: &Value| {
        vec![name, test["df"].clone(), test["wald"].clone(), test["waldP"].clone(), test["lr"].clone(), test["lrP"].clone()]
    };
    let mut rows = vec![line(p("regRegression"), &value["regression"])];
    for (term, test) in terms.iter().zip(term_tests) {
        rows.push(line(m("fitIndent", &[("name", json!(term_name(&names, term)))]), test));
    }
    let n = value["n"].as_u64().unwrap_or(0);
    let rank = value["rank"].as_u64().unwrap_or(0);
    rows.push(vec![p("regError"), json!(n.saturating_sub(rank)), Value::Null, Value::Null, value["deviance"].clone(), Value::Null]);
    rows.push(vec![p("regTotal"), json!(n.saturating_sub(1)), Value::Null, Value::Null, value["nullDeviance"].clone(), Value::Null]);
    tables.push(table(
        p("glmDevianceCaption"),
        &[
            (p("regSource"), "text"),
            (p("regDf"), "count"),
            (p("glmWald"), "fixed2"),
            (p("regP"), "p"),
            (p("glmLr"), "fixed2"),
            (p("regP"), "p"),
        ],
        rows,
    ));
    // The goodness-of-fit tests.
    let goodness = &value["goodness"];
    let fit_line = |name: &str, test: &Value| vec![p(name), test["df"].clone(), test["chi"].clone(), test["p"].clone()];
    let mut fit_rows = vec![fit_line("glmDevianceTest", &goodness["deviance"]), fit_line("glmPearsonTest", &goodness["pearson"])];
    if goodness["hosmerLemeshow"].is_object() {
        fit_rows.push(fit_line("glmHosmerTest", &goodness["hosmerLemeshow"]));
    }
    tables.push(table(
        p("glmGoodnessCaption"),
        &[(p("glmTest"), "text"), (p("regDf"), "count"), (p("glmChi"), "fixed2"), (p("regP"), "p")],
        fit_rows,
    ));
    // The predictions at the rows with no response.
    if let Some(table) = predictions_table(&meta, &value, false) {
        tables.push(table);
    }
    // The unusual patterns.
    let unusual = value["unusual"].as_array().cloned().unwrap_or_default();
    if !unusual.is_empty() {
        let note = |u: &Value| {
            p(match (u["largeResidual"].as_bool() == Some(true), u["unusualX"].as_bool() == Some(true)) {
                (true, true) => "regNoteBoth",
                (true, false) => "regNoteR",
                _ => "regNoteX",
            })
        };
        let rows: Vec<Vec<Value>> = unusual
            .iter()
            .map(|u| {
                let mut row = vec![u["row"].clone(), u["y"].clone()];
                if binary {
                    row.push(u["trials"].clone());
                }
                row.extend([u["fit"].clone(), u["residual"].clone(), u["standardized"].clone(), note(u)]);
                row
            })
            .collect();
        let mut columns = vec![(p("regObs"), "count"), (p(if binary { "glmEvents" } else { "glmCountColumn" }), "count")];
        if binary {
            columns.push((p("glmTrials"), "count"));
        }
        columns.extend([
            (p(if binary { "glmFitChance" } else { "regFit" }), "sig6"),
            (p("regResid"), "sig4"),
            (p("regStdResid"), "fixed2"),
            (p("regNote"), "text"),
        ]);
        tables.push(table(p("regUnusualCaption"), &columns, rows));
    }
    // The readings.
    let mut readings = Vec::new();
    if let Some(event) = meta["event"].as_str() {
        readings.push(m("glmEventIs", &[("response", response.clone()), ("event", json!(event))]));
    }
    readings.extend(words::equation_readings(&meta, &value));
    if let Some(p_value) = value["regression"]["lrP"].as_f64() {
        readings.push(m(if p_value < words::ALPHA { "glmModelShown" } else { "glmModelNone" }, &[("p", num("p", &json!(p_value)))]));
        let significant: Vec<Value> = terms
            .iter()
            .zip(term_tests)
            .filter(|(_, test)| test["lrP"].as_f64().or_else(|| test["waldP"].as_f64()).is_some_and(|p_value| p_value < words::ALPHA))
            .map(|(term, _)| json!(term_name(&names, term)))
            .collect();
        readings.push(if significant.is_empty() {
            p("fitTermsNone")
        } else {
            m("fitTermsShown", &[("terms", crate::views::plain::list(significant))])
        });
    }
    if let Some(r2) = value["devianceRSquared"].as_f64() {
        readings.push(m("glmRsqReading", &[("rsq", num("fixed2", &json!(100.0 * r2)))]));
    }
    // With one trial a row the deviance and Pearson tests have no χ² to follow, so Hosmer and
    // Lemeshow's groups stand in; with trials or counts a row the deviance test holds.
    let (fit_name, fit_test) = if meta["trials"].is_null() && goodness["hosmerLemeshow"].is_object() {
        ("glmHosmerTest", &goodness["hosmerLemeshow"])
    } else {
        ("glmDevianceTest", &goodness["deviance"])
    };
    if let Some(p_value) = fit_test["p"].as_f64() {
        readings.push(m(
            if p_value < words::ALPHA { "glmFitShown" } else { "glmFitNone" },
            &[("test", p(fit_name)), ("p", num("p", &json!(p_value)))],
        ));
    }
    let aliased: Vec<Value> =
        coefficients.iter().filter(|c| c["aliased"].as_bool() == Some(true)).map(|c| coefficient_name(&meta, c)).collect();
    if !aliased.is_empty() {
        readings.push(m("fitAliasedReading", &[("terms", crate::views::plain::list(aliased))]));
    }
    if !unusual.is_empty() {
        readings.push(m("regUnusualReading", &[("count", num("count", &json!(unusual.len())))]));
    }
    // The plots of the deviance residuals.
    let (curves, histograms) = if meta["residuals"].as_bool() != Some(false) { residual_plots(&value) } else { (Vec::new(), Vec::new()) };
    let (plain, details) = words::glm_story(&meta, &value);
    let mut entries = vec![
        ("glmDevianceTerm", "glossaryGlmDeviance"),
        ("glmLinkTerm", "glossaryGlmLink"),
        ("fitVifTerm", "glossaryFitVif"),
        ("glmResidTerm", "glossaryGlmResid"),
    ];
    if binary {
        if meta["link"] == "logit" {
            entries.push(("glmOddsTerm", "glossaryGlmOdds"));
        }
        entries.push(("glmHosmerTerm", "glossaryGlmHosmer"));
        entries.push(("glmAucTerm", "glossaryGlmAuc"));
    } else {
        entries.push(("glmRateTerm", "glossaryGlmRate"));
    }
    finish(json!({
        "kind": "test",
        "command": id,
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": curves,
        "histograms": histograms,
        "readings": readings,
        "glossary": glossary(&entries),
    }))
}
