//! Stat › Reliability/Survival › Cox regression (P11): its Python, its input to the engine and its
//! result.
//!
//! The Python works the partial likelihood from its definition, one risk set at a time: the design
//! in exact fractions, its columns combined into ones that hardly move together within the risk
//! sets, Newton's method in NumPy with correctly rounded sums, and every quadratic form of the
//! coefficients back in fractions, so that it reproduces the engine to 12 digits.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{glossary, label, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::fit_regression::{
    MOST_LEVELS, NewRows, coefficient_name, model_terms, new_rows, new_rows_json, new_rows_py, predictor_names, term_name,
};
use super::graphs::{GroupIndex, group_index};
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, values_of};

/// The most plots of the martingale residuals against a predictor, and of a coefficient's scaled
/// Schoenfeld residuals.
const MOST_PLOTS: usize = 4;

/// The settings of a Cox regression, by column.
#[derive(Debug, Clone)]
pub struct CoxSettings {
    pub time: usize,
    /// When each row came under observation (none: from 0).
    pub start: Option<usize>,
    /// The column that says whether the unit failed or was still running (none: every unit failed).
    pub status: Option<usize>,
    /// Its value for a unit still running (none: read from the values).
    pub censored: Option<String>,
    pub continuous: Vec<usize>,
    pub categorical: Vec<usize>,
    pub model: String,
    pub strata: Vec<usize>,
    pub cluster: Option<usize>,
    pub ties: String,
    pub level: f64,
    pub transform: String,
    pub times: Vec<f64>,
    pub residuals: bool,
    pub predict: bool,
}

/// Words that say a unit was still running, in either language.
pub(super) const RUNNING: &[&str] = &[
    "running",
    "still running",
    "censored",
    "suspended",
    "suspension",
    "working",
    "still working",
    "survived",
    "survivor",
    "alive",
    "unfailed",
    "not failed",
    "removed",
    "c",
    "s",
    "funciona",
    "funcionando",
    "sigue funcionando",
    "censurado",
    "censurada",
    "suspendido",
    "suspendida",
    "en marcha",
    "vivo",
    "viva",
    "sobrevivió",
    "no falló",
    "retirado",
    "retirada",
];

/// The value of a status column that means still running, when the settings name none: the lowest of
/// its numbers, or the one value that is a word for it.
pub fn running_value(labels: &[Option<String>]) -> Option<String> {
    let mut seen: Vec<&String> = labels.iter().flatten().collect();
    seen.sort();
    seen.dedup();
    if seen.is_empty() {
        return None;
    }
    if seen.iter().all(|text| js::number(text).is_finite()) {
        // A column of failures alone (all 1) holds no unit still running.
        let least = seen.iter().min_by(|a, b| js::number(a).total_cmp(&js::number(b))).map(|text| (*text).clone())?;
        return Some(if seen.len() == 1 && js::number(&least) == 1.0 { "0".to_owned() } else { least });
    }
    let mut known = seen.into_iter().filter(|text| RUNNING.contains(&text.to_lowercase().as_str()));
    let first = known.next()?;
    known.next().is_none().then(|| first.clone())
}

const SCRIPT: &str = r#"
MOST_STEPS = 200
CONVERGED = 1e-13
STAGNANT = 1e-9
SMALL_MOVE = 0.25  # steps that move no linear predictor by more than this are taken whole
ALIAS = Fraction(1, 10**18)
NOTHING_LEFT = 1e-12
MOST_POINTS = 400
MOST_EQUATIONS = 50
SEPARATED = "The predictors put every failure at the highest risk of the units at risk with it, so a coefficient runs off to infinity."


def finite(v):
    return float(v) if v is not None and math.isfinite(v) else None


def to_float(v):
    """A fraction rounded once to the nearest double, or None past the largest."""
    try:
        return finite(float(v))
    except OverflowError:
        return None


def root(v):
    """The square root of a fraction (at least 0)."""
    if v <= 0:
        return 0.0
    e = (v.numerator.bit_length() - v.denominator.bit_length()) // 2
    return math.ldexp(math.sqrt(float(v / Fraction(4) ** e)), e)


def exp(v):
    try:
        return math.exp(v)
    except OverflowError:
        return math.inf


def dot(a, b):
    return sum((x * y for x, y in zip(a, b)), Fraction(0))


def product(a, b):
    columns = list(zip(*b))
    return [[dot(row, column) for column in columns] for row in a]


def exactly(a):
    return [[Fraction(float(v)) for v in row] for row in a]


def inverse_form(a, v):
    """v' a^-1 v in exact fractions, or None where a is singular to rounding."""
    size = len(v)
    if size == 0 or any(a[i][i] <= 0 for i in range(size)):
        return None
    rows_ = [list(a[i]) + [v[i]] for i in range(size)]
    scale = [a[i][i] for i in range(size)]
    total = Fraction(0)
    for i in range(size):
        if rows_[i][i] <= Fraction(1, 10**18) * scale[i]:
            return None
        total += rows_[i][-1] ** 2 / rows_[i][i]
        for r in range(i + 1, size):
            factor = rows_[r][i] / rows_[i][i]
            rows_[r] = [p - factor * q for p, q in zip(rows_[r], rows_[i])]
    return to_float(total)


def chi_square(df, chi):
    chi = None if chi is None or df == 0 else finite(max(chi, 0.0))
    return {"df": df, "chi": chi, "p": None if chi is None else float(stats.chi2.sf(chi, df))}


n = len(time)
if not any(event):
    raise ValueError("No unit failed.")
if start is not None and any(a >= b for a, b in zip(start, time)):
    raise ValueError("Each start time must come before the time of the same row.")
stratum = strata["codes"] if strata else [0] * n
dead_ = np.array(event) == 1

# The design: each term's columns, a categorical predictor's levels past its first as (1, 0)
# indicators times the term's continuous values. There is no constant: the baseline takes its place.
c = len(continuous)
values = [[Fraction(v) for v in column["values"]] for column in continuous]
codes = [cat["codes"] for cat in categorical]
meta, X = [], []
for t, term in enumerate(terms):
    conts = [f for f in term if f < c]
    cats = [f - c for f in term if f >= c]
    for levels in itertools.product(*[range(1, len(categorical[g]["levels"])) for g in cats]):
        column = [Fraction(int(all(codes[g][i] == lv for g, lv in zip(cats, levels)))) for i in range(n)]
        for f in conts:
            column = [v * w for v, w in zip(column, values[f])]
        X.append(column)
        meta.append((t, list(levels), conts, cats))

# Each time at which units failed, in each stratum: the rows at risk then, and those that failed.
blocks = []
for s in sorted(set(stratum)):
    for t in sorted({time[i] for i in range(n) if event[i] and stratum[i] == s}):
        risk = [i for i in range(n) if stratum[i] == s and time[i] >= t and (start is None or start[i] < t)]
        blocks.append((s, t, risk, [i for i in risk if event[i] and time[i] == t]))
used = sorted({i for block in blocks for i in block[2]})

# Each column less its mean, and what the risk sets say of it: the columns that the ones before
# them determine within every risk set are aliased and left out.
centred = []
for column in X:
    mean = sum(column[i] for i in used) / len(used)
    centred.append([v - mean for v in column])


def spread_within():
    """Each pair of columns' covariance within the risk sets, a failure's each, and each column's size."""
    p = len(centred)
    sums, squares = [Fraction(0)] * p, [[Fraction(0)] * p for _ in range(p)]
    total, sizes = [[Fraction(0)] * p for _ in range(p)], [Fraction(0)] * p
    before = set()
    for _, _, risk, dead in reversed(blocks):
        now = set(risk)
        for i, sign in [(i, 1) for i in now - before] + [(i, -1) for i in before - now]:
            row = [column[i] for column in centred]
            for a in range(p):
                if row[a] != 0:
                    sums[a] += sign * row[a]
                    for b in range(a + 1):
                        squares[a][b] += sign * row[a] * row[b]
        before = now
        if ties == "exact" and len(dead) == len(risk):
            continue
        for a in range(p):
            sizes[a] += len(dead) * squares[a][a] / len(risk)
            for b in range(a + 1):
                total[a][b] += len(dead) * (squares[a][b] - sums[a] * sums[b] / len(risk)) / len(risk)
    return [[total[max(a, b)][min(a, b)] for b in range(p)] for a in range(p)], sizes


within, sizes = spread_within()
left = [list(row) for row in within]
kept = []
for j in range(len(X)):
    if left[j][j] <= ALIAS * sizes[j]:
        continue
    kept.append(j)
    for r in range(j + 1, len(X)):
        factor = left[r][j] / left[j][j]
        left[r] = [v - factor * w for v, w in zip(left[r], left[j])]
if not kept:
    raise ValueError("None of the terms can be estimated.")


def loosened(columns):
    """These columns combined into ones that hardly move together within the risk sets, which keeps
    the digits of the fit: the triangle M with z = Mx, in fractions, each row's z, and the way back to x
    (each in units of a power of two)."""
    p = len(columns)
    scale = [math.ldexp(1.0, -math.frexp(max(root(within[j][j]), 1e-300))[1]) for j in columns]
    a = np.array([[float(within[i][j] * Fraction(si) * Fraction(sj)) for j, sj in zip(columns, scale)] for i, si in zip(columns, scale)])
    back = np.linalg.cholesky(a) if p else np.zeros((0, 0))
    lower = np.linalg.inv(back)
    M = [[Fraction(float(lower[i][j])) * Fraction(scale[j]) if j <= i else Fraction(0) for j in range(p)] for i in range(p)]
    Z = np.array([[float(sum(M[a][b] * centred[columns[b]][i] for b in range(a + 1))) for a in range(p)] for i in range(n)]).reshape(n, p)
    return M, Z, back


def subsets(z, e, d):
    """Over the subsets of d of the rows at risk, each with the weight of its rows' product: ln of the
    weights' sum, and the mean and covariance of the subsets' sums of z."""
    r, p = z.shape
    if d == r:
        return math.fsum(e), np.array([math.fsum(column) for column in z.T]), np.zeros((p, p))
    top = e.max()
    odds = e - top
    # The odds' common factor that expects d of the rows, so that the recursion neither over- nor underflows.
    tilt = optimize.brentq(lambda x: special.expit(odds + x).sum() - d, -math.log(r) - 1, 40 + math.log(r) - odds.min(), xtol=1e-12)
    hit, miss = special.expit(odds + tilt), special.expit(-odds - tilt)
    centre = np.array([math.fsum(hit * column) for column in z.T]) / d
    for _ in range(2):
        f0, f1, f2 = np.zeros(d + 1), np.zeros((d + 1, p)), np.zeros((d + 1, p, p))
        f0[0] = 1.0
        for i in range(r):
            v = z[i] - centre
            moved = np.einsum("ka,b->kab", f1[:-1], v)
            f2[1:] = miss[i] * f2[1:] + hit[i] * (f2[:-1] + moved + moved.transpose(0, 2, 1) + np.multiply.outer(f0[:-1], np.outer(v, v)))
            f1[1:] = miss[i] * f1[1:] + hit[i] * (f1[:-1] + np.outer(f0[:-1], v))
            f0[1:] = miss[i] * f0[1:] + hit[i] * f0[:-1]
            f2[0], f1[0], f0[0] = miss[i] * f2[0], miss[i] * f1[0], miss[i] * f0[0]
        mean = f1[d] / f0[d]
        total = d * centre + mean
        cov = f2[d] / f0[d] - np.outer(mean, mean)
        centre = centre + mean / d
    log_sum = math.log(f0[d]) + math.fsum(np.logaddexp(0, odds + tilt)) - d * tilt + d * top
    return log_sum, total, cov


def draws(z, w, failed):
    """Each failure's draw at a time: the weights' sum and the mean and covariance of z, Efron's method
    lowering the weights of the units that fail together a step at each failure; and the mean less the
    first failure's z, which keeps its digits when that failure all but leads."""
    d = int(failed.sum())
    z, lead = z - z[failed][0], z[failed][0]
    for step in range(d):
        v = np.where(failed, w * (1 - step / d), w) if ties == "efron" else w
        s0 = math.fsum(v)
        mean = np.array([math.fsum(v * column) / s0 for column in z.T])
        gap = z - mean
        yield step, s0, lead + mean, (gap.T * v) @ gap / s0, mean


def moments(Z, eta, g=None):
    """ln L, its gradient and its information at the linear predictors eta; each time weighed by g and,
    for the test of proportional hazards, by its square too."""
    p = Z.shape[1]
    log_l, pull, first, second = [], [], [], []
    for k, (_, _, risk, dead) in enumerate(blocks):
        z, e = Z[risk], eta[risk]
        top = e.max()
        d = len(dead)
        if ties == "exact" and d > 1:
            log_sum, total, cov = subsets(z, e, d)
            log_l += [float(eta[i]) for i in dead] + [-log_sum]
            pulls, covs = [Z[i] for i in dead] + [-total], [cov]
        else:
            failed = dead_[risk] & (np.array(time)[risk] == blocks[k][1])
            pulls, covs = list(z[failed] - z[failed][0]), []
            log_l += [float(eta[i] - top) for i in dead]
            for _, s0, _, cov, behind in draws(z, np.exp(e - top), failed):
                log_l.append(-math.log(s0))
                pulls.append(-behind)
                covs.append(cov)
        weight = 1.0 if g is None else g[k]
        if weight != 0.0:
            pull += [weight * v for v in pulls]
            first += [weight * v for v in covs]
            if g is not None:
                second += [weight * weight * v for v in covs]

    def total(parts, shape):
        return np.array([math.fsum(column) for column in np.array(parts).reshape(len(parts), -1).T]).reshape(shape) if parts else np.zeros(shape)

    out = math.fsum(log_l), total(pull, p), total(first, (p, p))
    return out if g is None else out[1:] + (total(second, (p, p)),)


def ranked(moves, slack):
    """Whether a step raises every failure at least as much as every unit at risk with it (the exact
    method compares it only with those that did not fail then): the likelihood then rises for ever."""
    for _, _, risk, dead in blocks:
        others = [i for i in risk if i not in dead] if ties == "exact" else risk
        if others and min(moves[i] for i in dead) < max(moves[i] for i in others) - slack:
            return False
    return True


def fit(columns):
    """The coefficients of these columns that maximize the partial likelihood, by Newton's method."""
    M, Z, back = loosened(columns)
    b, eta = np.zeros(len(columns)), np.zeros(n)
    zero = now = moments(Z, eta)
    last = math.inf
    for step_number in range(1, MOST_STEPS + 1):
        if not columns:
            break
        step = np.linalg.solve(now[2], now[1])
        decrement = math.sqrt(max(float(step @ now[1]), 0.0))
        moves = Z @ step
        farthest = max(np.ptp(moves[[i for i in used if stratum[i] == s]]) for s in {stratum[i] for i in used})
        if step_number >= 6 and farthest > SMALL_MOVE and ranked(moves, 1e-7 * farthest):
            raise ValueError(SEPARATED)
        scale = 1.0
        while True:
            there = moments(Z, Z @ (b + scale * step))
            if farthest * scale <= SMALL_MOVE or there[0] >= now[0]:
                break
            scale /= 2
            if scale < 1e-18:
                raise ValueError("The fit did not converge.")
        b, now = b + scale * step, there
        if (decrement <= CONVERGED or STAGNANT > decrement > 0.5 * last) and farthest <= SMALL_MOVE:
            break
        last = decrement
    else:
        raise ValueError("The fit did not converge.")
    return {"M": M, "Z": Z, "back": back, "b": b, "eta": Z @ b, "zero": zero, "at": now}


full = fit(kept)
M, Z, eta = full["M"], full["Z"], full["eta"]
p = len(kept)
W = np.linalg.inv(full["at"][2]) if p else np.zeros((0, 0))
W = (W + W.T) / 2


def original(matrix):
    """A covariance of the combined columns' coefficients as the original ones', in fractions."""
    return product(product([list(column) for column in zip(*M)], exactly(matrix)), M)


beta = [sum(M[a][j] * Fraction(float(full["b"][a])) for a in range(p)) for j in range(p)]


def hazard_steps(eta):
    """Each time's rise in the cumulative hazard (Breslow's under the exact method), by its draws."""
    out = []
    for _, t, risk, dead in blocks:
        top = eta[risk].max()
        failed = np.array([i in dead for i in risk])
        out.append((top, [(step, s0, mean) for step, s0, mean, _, _ in draws(Z[risk], np.exp(eta[risk] - top), failed)]))
    return out


def residual_parts(eta):
    """Each row's fitted number of failures, that number up to its start, and its score residual."""
    expected, entry, score = [], [], []
    steps = hazard_steps(eta)
    for i in range(n):
        inside, before, pulls = [], [], []
        for (s, t, risk, dead), (top, parts) in zip(blocks, steps):
            if s != stratum[i] or t > time[i]:
                continue
            w = math.exp(eta[i] - top)
            if start is not None and t <= start[i]:
                before += [w / s0 for _, s0, _ in parts]
                continue
            own = event[i] and time[i] == t
            for step, s0, mean in parts:
                share = 1 - step / len(dead) if own and ties == "efron" else 1.0
                inside.append(w * share / s0)
                pulls.append(-(Z[i] - mean) * (w * share / s0))
                if own:
                    pulls.append((Z[i] - mean) / len(dead))
        expected.append(math.fsum(inside))
        entry.append(math.fsum(before))
        score.append([math.fsum(column) for column in np.array(pulls).reshape(-1, p).T] if pulls else [0.0] * p)
    return expected, entry, np.array(score)


expected, entry, scores = residual_parts(eta)


def middle(scores):
    """The clusters' sums of the score residuals, squared and added."""
    sums = [[math.fsum(scores[[i for i in range(n) if clusters[i] == g], a]) for a in range(p)] for g in sorted(set(clusters))]
    return product([list(row) for row in zip(*exactly(sums))], exactly(sums))


covariance = original(W)
if clusters is not None:
    bread = exactly(W)
    sandwich = product(product(bread, middle(scores)), bread)
    covariance = product(product([list(column) for column in zip(*M)], sandwich), M)

# The coefficients with their standard errors, z and two-sided p.
coefficients = []
for j, (t, levels, conts, cats) in enumerate(meta):
    entry_ = {"term": t, "levels": levels, "coef": None, "se": None, "z": None, "p": None, "aliased": j not in kept}
    if j in kept:
        a = kept.index(j)
        se = root(covariance[a][a])
        z = float(beta[a] / Fraction(se)) if se else None
        entry_.update({"coef": to_float(beta[a]), "se": se or None, "z": z, "p": None if z is None else float(2 * stats.norm.sf(abs(z)))})
    coefficients.append(entry_)


def wald(own):
    return inverse_form([[covariance[a][b] for b in own] for a in own], [beta[a] for a in own])


# Wald's, the likelihood-ratio and the score test of all the terms and of each. With clusters only
# Wald's and the robust score test of the model hold.
log_l, null_log_l = full["at"][0], full["zero"][0]
robust = clusters is not None
if robust:
    score_test = inverse_form(middle(residual_parts(np.zeros(n))[2]), [Fraction(float(v)) for v in full["zero"][1]])
else:
    score_test = float(full["zero"][1] @ np.linalg.solve(full["zero"][2], full["zero"][1]))
regression = {
    "wald": chi_square(p, wald(range(p))),
    "lr": chi_square(p, None if robust else 2 * (log_l - null_log_l)),
    "score": chi_square(p, score_test),
}
term_tests = []
for t in range(len(terms)):
    own = [a for a in range(p) if meta[kept[a]][0] == t]
    lr = score = None
    if own and not robust:
        try:
            less = fit([j for j in kept if meta[j][0] != t])
            lr = max(2 * (log_l - less["at"][0]), 0.0)
            there = moments(Z, less["eta"])
            score = float(there[1] @ np.linalg.solve(there[2], there[1]))
        except (ValueError, np.linalg.LinAlgError):
            pass
    term_tests.append({"wald": chi_square(len(own), wald(own)), "lr": chi_square(len(own), lr), "score": chi_square(len(own), score)})

failures = sum(event)
aic = -2 * log_l + 2 * p
aicc = aic + 2 * p * (p + 1) / (failures - p - 1) if failures > p + 1 else None
bic = -2 * log_l + p * math.log(failures)
denominator = math.expm1(2 * null_log_l / n)
r_squared = math.expm1(-2 * (log_l - null_log_l) / n) / denominator if denominator else None

# Harrell's concordance: every pair at risk together of which one failed first.
exact_eta = [sum(b * centred[j][i] for b, j in zip(beta, kept)) for i in range(n)]
order_ = {v: k for k, v in enumerate(sorted(set(exact_eta)))}
rank = np.array([order_[v] for v in exact_eta])
good = bad = same = 0
for i in range(n):
    if not event[i]:
        continue
    others = np.array([stratum[j] == stratum[i] and (time[j] > time[i] or (time[j] == time[i] and not event[j])) and (start is None or start[j] < time[i]) for j in range(n)])
    good += int((rank[others] < rank[i]).sum())
    bad += int((rank[others] > rank[i]).sum())
    same += int((rank[others] == rank[i]).sum())
pairs = good + bad + same
concordance = {"value": (good + 0.5 * same) / pairs if pairs else None, "concordant": good, "discordant": bad, "tied": same}

# The reference setting: the continuous predictors at their means, the categorical ones at their
# first level. A setting's place in the combined columns, less the reference's.
means = [sum(column, Fraction(0)) / n for column in values]


def setting(levels, conts_at):
    """Each kept column's value where the categorical predictors have these levels (None: the first)."""
    out = []
    for j in kept:
        _, lv, conts, cats = meta[j]
        v = Fraction(int(all(levels[g] == level for g, level in zip(cats, lv))))
        for f in conts:
            v *= conts_at[f]
        out.append(v)
    return out


reference = setting([0] * len(categorical), means)
middle_of = [sum(X[j][i] for i in used) / len(used) for j in kept]
eta_reference = float(sum(b * (r - m) for b, r, m in zip(beta, reference, middle_of)))
z_reference = np.array([float(sum(M[a][j] * (reference[j] - middle_of[j]) for j in range(a + 1))) for a in range(p)])
cov_z = W if clusters is None else np.array([[float(v) for v in row] for row in sandwich])
zq = NormalDist().inv_cdf(0.5 + 0.5 * level)


def against(row):
    """A setting's ln relative risk against the reference, and its standard error."""
    gap = [a - b for a, b in zip(row, reference)]
    var = sum(gap[a] * covariance[a][b] * gap[b] for a in range(p) for b in range(p))
    return float(sum(b * g for b, g in zip(beta, gap))), root(max(var, Fraction(0)))


# The cumulative hazard at the reference setting, with the variance of its logarithm.
base = []
running = {}
for (s, t, risk, dead), (top, parts) in zip(blocks, hazard_steps(eta)):
    rise, square, pull = running.setdefault(s, ([], [], []))
    lift = exp(eta_reference - top)
    for _, s0, mean in parts:
        rise.append(lift / s0)
        square.append((lift / s0) ** 2)
        pull.append(mean * (lift / s0))
    hazard = math.fsum(rise)
    gap = np.array([math.fsum(column) for column in np.array(pull).T]) / hazard - z_reference
    base.append((s, t, len(risk), hazard, math.fsum(square) / hazard**2 + float(gap @ cov_z @ gap)))


def line(s, t, at_risk, step):
    hazard, half = (0.0, 0.0) if step is None else (step[3], zq * math.sqrt(max(step[4], 0.0)))
    return {"stratum": s if strata else None, "time": t, "atRisk": at_risk, "hazard": finite(hazard), "survival": finite(exp(-hazard)),
            "lower": finite(exp(-hazard * exp(half))), "upper": finite(exp(-hazard * exp(-half)))}


def spread_out(count, most):
    if count <= most:
        return list(range(count))
    return sorted({math.floor(k * (count - 1) / (most - 1) + 0.5) for k in range(most)})


strata_levels = len(strata["levels"]) if strata else 1
counts = [{"n": stratum.count(s), "events": sum(event[i] for i in range(n) if stratum[i] == s)} for s in range(strata_levels)]
ends = [max((time[i] for i in range(n) if stratum[i] == s), default=0.0) for s in range(strata_levels)]
survival = []
for s in range(strata_levels):
    steps = [step for step in base if step[0] == s]
    if not steps:
        continue
    if not times:
        survival += [line(s, steps[k][1], steps[k][2], steps[k]) for k in spread_out(len(steps), 20)]
    for t in [t for t in times if t <= ends[s]]:
        at_risk = sum(stratum[i] == s and time[i] >= t and (start is None or start[i] < t) for i in range(n))
        before = [step for step in steps if step[1] <= t]
        survival.append(line(s, t, at_risk, before[-1] if before else None))


def median(steps, ratio):
    return next((step[1] for step in steps if step[3] * ratio >= math.log(2)), None)


def curve(s, lv, ratio):
    steps = [step for step in base if step[0] == s]
    drawn = [steps[k] for k in spread_out(len(steps), MOST_POINTS)]
    return {"stratum": s if strata else None, "level": lv, "median": median(steps, ratio), "times": [step[1] for step in drawn],
            "survival": [exp(-step[3] * ratio) for step in drawn], "end": ends[s]}


in_model = sorted({f for term in terms for f in term})
if strata:
    curves = [curve(s, None, 1.0) for s in range(strata_levels) if counts[s]["events"] > 0][:8]
elif categorical and c in in_model:
    curves = []
    for lv in range(min(len(categorical[0]["levels"]), 8)):
        curves.append(curve(0, lv, exp(against(setting([lv] + [0] * (len(categorical) - 1), means))[0])))
else:
    curves = [curve(0, None, 1.0)]

# The martingale, deviance and Cox-Snell residuals, and the rows far from what the model expects.
predictors = [float(sum(b * (centred[j][i] - r + m) for b, j, r, m in zip(beta, kept, reference, middle_of))) for i in range(n)]
martingale = [event[i] - expected[i] for i in range(n)]


def deviance_of(failed, e):
    if not failed:
        return -math.sqrt(2 * e)
    gap = 1 - e
    if abs(gap) < 0.05:
        half = math.fsum(gap**k / k for k in range(2, 24))
    else:
        half = -gap - math.log(e)
    return math.copysign(math.sqrt(2 * max(half, 0.0)), gap)


deviance = [deviance_of(event[i], expected[i]) for i in range(n)]
unusual = [
    {"row": rows[i] if rows else i + 1, "time": time[i], "event": bool(event[i]), "ratio": finite(exp(predictors[i])), "expected": expected[i],
     "martingale": martingale[i], "deviance": deviance[i]}
    for i in range(n) if abs(deviance[i]) > 2
]
stops = np.array(entry) + np.array(expected)
snell_x, snell_y = [], []
for v in sorted(float(stops[i]) for i in range(n) if event[i]):
    if snell_x and v <= snell_x[-1] * (1 + 1e-10):  # the same but for rounding
        continue
    from_here = v * (1 - 1e-10)
    at_risk = int((stops >= from_here).sum() - (np.array(entry) >= from_here).sum())
    alike = int(((stops >= v) & (stops <= v * (1 + 1e-10)) & dead_).sum())
    snell_x.append(v)
    snell_y.append((snell_y[-1] if snell_y else 0.0) + alike / max(at_risk, 1))
drawn = spread_out(len(snell_x), MOST_POINTS)
cox_snell = {"residuals": [snell_x[k] for k in drawn], "hazard": [snell_y[k] for k in drawn]}

# Grambsch and Therneau's test of proportional hazards: the score test of a slope of each coefficient
# in g(t), each time with its own information.
distinct = sorted({t for _, t, _, _ in blocks})
failing = {t: sum(len(dead) for _, u, _, dead in blocks if u == t) for t in distinct}
g_of, usable = {}, True
if transform == "identity":
    g_of = {t: Fraction(t) for t in distinct}
elif transform == "log":
    usable = distinct[0] > 0
    g_of = {t: math.log(t) if t > 0 else 0.0 for t in distinct}
elif transform == "rank":
    seen = 0
    for t in distinct:
        g_of[t] = seen + Fraction(failing[t] + 1, 2)
        seen += failing[t]
else:
    alive = Fraction(1)
    for t in distinct:
        at_risk = sum(time[i] >= t and (start is None or start[i] < t) for i in range(n))
        g_of[t] = 1 - alive
        alive *= Fraction(at_risk - failing[t], at_risk)
each = [None if j not in kept else chi_square(1, None) for j in range(len(meta))]
overall = chi_square(p, None)
schoenfeld = []
if usable:
    if transform == "log":
        scaled = {t: math.log1p((t - distinct[0]) / distinct[0]) if t < 1.5 * distinct[0] else math.log(t / distinct[0]) for t in distinct}
    else:
        scaled = {t: g_of[t] - g_of[distinct[0]] for t in distinct}
    average = sum(Fraction(scaled[t]) * failing[t] for t in distinct) / sum(failing.values())
    gaps = {t: Fraction(scaled[t]) - average for t in distinct}
    largest = max(abs(v) for v in gaps.values()) or Fraction(1)
    weights = [float(gaps[t] / largest) for _, t, _, _ in blocks]
    pull, once, twice = moments(Z, eta, weights)
    left_over = twice - once @ W @ once
    whole = inverse_form(exactly(left_over), [Fraction(float(v)) for v in pull])  # the same in any columns
    # In the original columns, whatever their units.
    back = full["back"]
    pull, twice, left_over = back @ pull, back @ twice @ back.T, back @ left_over @ back.T
    varies = [left_over[a][a] > NOTHING_LEFT * twice[a][a] for a in range(p)]
    for a, j in enumerate(kept):
        if varies[a]:
            each[j] = chi_square(1, float(pull[a] ** 2 / left_over[a][a]))
    if all(varies):
        overall = chi_square(p, whole)
    if any(varies):
        found = []
        for _, t, risk, dead in blocks:
            if ties == "exact" and len(dead) > 1:
                mean = subsets(Z[risk], eta[risk], len(dead))[1] / len(dead)
            else:
                failed = np.array([i in dead for i in risk])
                parts = [mean for _, _, mean, _, _ in draws(Z[risk], np.exp(eta[risk] - eta[risk].max()), failed)]
                mean = np.array([math.fsum(column) for column in np.array(parts).T]) / len(dead)
            found += [(float(g_of[t]), Z[i] - mean) for i in dead]
        found.sort(key=lambda pair: pair[0])
        found = [found[k] for k in spread_out(len(found), 5 * MOST_POINTS)]
        moved = [[float(sum(M[b][a] * Fraction(float(v)) for b, v in enumerate(W @ residual))) for a in range(p)] for _, residual in found]
        for a in range(min(p, 8)):
            schoenfeld.append({"coefficient": kept[a], "g": [g for g, _ in found], "values": [float(beta[a]) + failures * row[a] for row in moved]})
proportional = {"transform": transform, "each": each, "global": overall}

# The relative risks of the predictors in no other term, with their intervals.
ratios = []


def interval(est, se):
    return finite(exp(est)), finite(exp(est - zq * se)), finite(exp(est + zq * se))


for f in range(c + len(categorical)):
    holding = [t for t, term in enumerate(terms) if f in term]
    if len(holding) != 1 or len(terms[holding[0]]) != 1:
        continue
    own = [j for j in range(len(meta)) if meta[j][0] == holding[0]]
    if f < c:
        if own[0] in kept:
            a, u = kept.index(own[0]), units[f] if units else 1.0
            ratio, lower, upper = interval(float(beta[a] * Fraction(u)), root(covariance[a][a] * Fraction(u) ** 2))
            ratios.append({"predictor": f, "unit": u, "levelA": None, "levelB": None, "ratio": ratio, "lower": lower, "upper": upper})
        continue
    place = {meta[j][1][0]: kept.index(j) for j in own if j in kept}
    for la in range(1, len(categorical[f - c]["levels"])):
        for lb in range(la):
            if la not in place or (lb > 0 and lb not in place):
                continue
            a, est, var = place[la], beta[place[la]], covariance[place[la]][place[la]]
            if lb > 0:
                b = place[lb]
                est, var = est - beta[b], var + covariance[b][b] - 2 * covariance[a][b]
            ratio, lower, upper = interval(float(est), root(max(var, Fraction(0))))
            ratios.append({"predictor": f, "unit": None, "levelA": la, "levelB": lb, "ratio": ratio, "lower": lower, "upper": upper})

# ln(relative risk) at each combination of the levels of the categorical predictors in the model.
present = [g for g in range(len(categorical)) if c + g in in_model]
equations = []
if math.prod(len(categorical[g]["levels"]) for g in present) <= MOST_EQUATIONS:
    monomials = [[]]
    for _, _, conts, _ in meta:
        if sorted(conts) not in monomials:
            monomials.append(sorted(conts))
    for combo in itertools.product(*[range(len(categorical[g]["levels"])) for g in present]):
        at = [None] * len(categorical)
        for g, lv in zip(present, combo):
            at[g] = lv
        parts = [Fraction(0)] * len(monomials)
        for j, (_, levels, conts, cats) in enumerate(meta):
            if j in kept and all(at[g] == lv for g, lv in zip(cats, levels)):
                parts[monomials.index(sorted(conts))] += Fraction(to_float(beta[kept.index(j)]))
        equations.append({"levels": at, "terms": [{"monomial": mono, "coef": to_float(v)} for mono, v in zip(monomials, parts)]})

# The new settings: the relative risk of each against the reference setting and, without strata, when
# half of such units would have failed and how many would last to each time asked for.
predictions = None
if predict is not None:
    spanning, basis = [], []
    for column in [[Fraction(1)] * n] + X:
        rest = list(column)
        for unit in basis:
            along = dot(rest, unit) / dot(unit, unit)
            rest = [v - along * w for v, w in zip(rest, unit)]
        spanning.append(dot(rest, rest) > ALIAS * dot(column, column))
        if spanning[-1]:
            basis.append(rest)

    def reach(row):
        """x0'(X'X)^-1 x0 over the independent columns."""
        return inverse_form(gram, [v for v, inside in zip(row, spanning) if inside])

    span = [column for column, inside in zip([[Fraction(1)] * n] + X, spanning) if inside]
    gram = [[dot(a, b) for b in span] for a in span]
    most = max(reach([Fraction(1)] + [column[i] for column in X]) for i in range(n))
    predictions = []
    steps = base if not strata else []
    for r, row in enumerate(predict["rows"]):
        at = [Fraction(column[r]) for column in predict["continuous"]]
        levels = [column[r] for column in predict["categorical"]]
        whole = []
        for _, lv, conts, cats in meta:
            v = Fraction(int(all(levels[g] == q for g, q in zip(cats, lv))))
            for f in conts:
                v *= at[f]
            whole.append(v)
        est, se = against([whole[j] for j in kept])
        ratio, lower, upper = interval(est, se)
        lasting = []
        for t in times if steps else []:
            before = [step for step in steps if step[1] <= t]
            lasting.append(None if t > ends[0] else finite(exp(-before[-1][3] * exp(est))) if before else 1.0)
        predictions.append({"row": row, "ratio": ratio, "lower": lower, "upper": upper, "median": median(steps, exp(est)), "survival": lasting,
                            "beyond": reach([Fraction(1)] + whole) > most * (1 + 1e-9)})

result = {
    "n": n, "events": failures, "rank": p, "ties": ties, "tied": sum(len(dead) for *_, dead in blocks if len(dead) > 1), "strata": counts,
    "clusters": None if clusters is None else len(set(clusters)), "coefficients": coefficients, "ratios": ratios,
    "logLikelihood": log_l, "nullLogLikelihood": null_log_l, "rSquared": r_squared, "aic": aic, "aicc": aicc, "bic": bic,
    "concordance": concordance, "regression": regression, "terms": term_tests, "proportional": proportional, "equations": equations,
    "reference": [to_float(v) for v in means], "survival": survival, "curves": curves, "predictors": predictors, "martingale": martingale,
    "deviance": deviance, "coxSnell": cox_snell, "schoenfeld": schoenfeld, "unusual": unusual,
}
if predictions is not None:
    result["predictions"] = predictions
names = [column["name"] for column in continuous] + [cat["name"] for cat in categorical]
for entry_ in coefficients:
    label = "*".join(names[f] for f in terms[entry_["term"]])
    if entry_["levels"]:
        cats = [f - c for f in terms[entry_["term"]] if f >= c]
        label += " (" + ", ".join(categorical[g]["levels"][lv] for g, lv in zip(cats, entry_["levels"])) + ")"
    if entry_["aliased"]:
        print(f"{label}: aliased")
    else:
        print(f"{label}: coefficient {entry_['coef']:.6g}, relative risk {exp(entry_['coef']):.6g}")
print(f"Log-likelihood {log_l:.6g} against {null_log_l:.6g} without predictors")
"#;

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

fn py_whole(values: &[usize]) -> String {
    format!("[{}]", values.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))
}

/// A column of groups in the rows used: its name, its levels in their natural order and each row's.
struct Factor {
    name: String,
    levels: Vec<String>,
    codes: Vec<usize>,
}

struct Observations {
    time: Vec<f64>,
    event: Vec<usize>,
    start: Option<Vec<f64>>,
    x: Vec<Vec<f64>>,
    factors: Vec<Factor>,
    strata: Option<Factor>,
    clusters: Option<Vec<usize>>,
    rows: Vec<usize>,
    /// The status that means still running, as read.
    running: Option<String>,
    new: Option<NewRows>,
}

/// The groups of the rows used, those no row has left out.
fn factor_of(group: &GroupIndex, used: &[usize]) -> (Factor, Vec<usize>) {
    let mut present: Vec<usize> = used.iter().filter_map(|&i| group.of[i]).collect();
    present.sort_unstable();
    present.dedup();
    let factor = Factor {
        name: group.name.clone(),
        levels: present.iter().map(|&g| group.labels[g].clone()).collect(),
        codes: used.iter().filter_map(|&i| group.of[i]).map(|g| present.binary_search(&g).unwrap_or(0)).collect(),
    };
    (factor, present)
}

fn observations(worksheet: &Worksheet, settings: &CoxSettings, regional: Regional, natural: Natural) -> Result<Observations, String> {
    let time = values_of(worksheet, settings.time);
    let start = settings.start.map(|column| values_of(worksheet, column));
    let status: Option<Vec<Option<String>>> = settings.status.map(|column| values_of(worksheet, column).iter().map(label).collect());
    let continuous: Vec<&[CellValue]> = settings.continuous.iter().map(|&column| values_of(worksheet, column)).collect();
    let groups_of = |columns: &[usize]| -> Option<Vec<GroupIndex>> {
        columns.iter().map(|&column| group_index(worksheet, Some(column), regional, natural)).collect()
    };
    let groups = groups_of(&settings.categorical).ok_or("A categorical predictor is not in the worksheet.")?;
    let strata = groups_of(&settings.strata).ok_or("A column of strata is not in the worksheet.")?;
    let clusters = groups_of(&settings.cluster.into_iter().collect::<Vec<_>>()).ok_or("The column of clusters is not in the worksheet.")?;
    let present = |group: &GroupIndex, i: usize| group.of.get(i).copied().flatten().is_some();
    let used: Vec<usize> = (0..time.len())
        .filter(|&i| {
            finite(&time[i]).is_some()
                && start.is_none_or(|s| s.get(i).and_then(finite).is_some())
                && status.as_ref().is_none_or(|s| s.get(i).is_some_and(Option::is_some))
                && continuous.iter().all(|column| column.get(i).and_then(finite).is_some())
                && groups.iter().chain(&strata).chain(&clusters).all(|group| present(group, i))
        })
        .collect();
    if used.is_empty() {
        return Err("There are no rows to fit.".to_owned());
    }
    let labels: Option<Vec<Option<String>>> = status.map(|s| used.iter().map(|&i| s[i].clone()).collect());
    let running = match &labels {
        None => None,
        Some(labels) => {
            let mut seen: Vec<&String> = labels.iter().flatten().collect();
            seen.sort();
            seen.dedup();
            if seen.len() > 2 {
                return Err(format!(
                    "The status column has {} different values; it needs two, one for the units that failed and one for those still running.",
                    seen.len()
                ));
            }
            let given = settings.censored.as_deref().map(js::trim).filter(|text| !text.is_empty()).map(str::to_owned);
            Some(
                given
                    .or_else(|| running_value(labels))
                    .ok_or("Say which value of the status column means that a unit was still running.")?,
            )
        }
    };
    let event: Vec<usize> = match &labels {
        None => vec![1; used.len()],
        Some(labels) => labels.iter().map(|text| usize::from(*text != running)).collect(),
    };
    let (factors, levels): (Vec<Factor>, Vec<Vec<usize>>) = groups.iter().map(|group| factor_of(group, &used)).unzip();
    if factors.iter().any(|factor| factor.levels.len() > MOST_LEVELS) {
        return Err(format!("A categorical predictor may have at most {MOST_LEVELS} levels."));
    }
    // Two columns of strata make a stratum of each pair of their groups that a row has.
    let strata = match strata.as_slice() {
        [] => None,
        [one] => Some(factor_of(one, &used).0),
        many => {
            let parts: Vec<Factor> = many.iter().map(|group| factor_of(group, &used).0).collect();
            let keys: Vec<Vec<usize>> = (0..used.len()).map(|i| parts.iter().map(|part| part.codes[i]).collect()).collect();
            let mut present = keys.clone();
            present.sort_unstable();
            present.dedup();
            Some(Factor {
                name: parts.iter().map(|part| part.name.as_str()).collect::<Vec<_>>().join(", "),
                levels: present
                    .iter()
                    .map(|key| key.iter().zip(&parts).map(|(&k, part)| part.levels[k].as_str()).collect::<Vec<_>>().join(", "))
                    .collect(),
                codes: keys.iter().map(|key| present.binary_search(key).unwrap_or(0)).collect(),
            })
        }
    };
    if strata.as_ref().is_some_and(|factor| factor.levels.len() > MOST_LEVELS) {
        return Err(format!("There may be at most {MOST_LEVELS} strata."));
    }
    let new = if settings.predict {
        Some(new_rows(|i| time.get(i).and_then(finite).is_some(), &continuous, &groups, &levels, |_| true)?)
    } else {
        None
    };
    let numbers = |column: &[CellValue]| -> Vec<f64> { used.iter().filter_map(|&i| finite(&column[i])).collect() };
    Ok(Observations {
        time: numbers(time),
        event,
        start: start.map(numbers),
        x: continuous.iter().map(|column| numbers(column)).collect(),
        factors,
        strata,
        clusters: clusters.first().map(|group| factor_of(group, &used).0.codes),
        rows: used.iter().map(|i| i + 1).collect(),
        running,
        new,
    })
}

/// The run of Cox regression: its Python, its meta and the engine's input.
pub fn cox_script(worksheet: &Worksheet, settings: &CoxSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let terms = model_terms(&settings.model, settings.continuous.len(), settings.categorical.len())
        .ok_or("The model must be linear, with interactions or quadratic.")?;
    if settings.continuous.is_empty() && settings.categorical.is_empty() {
        return Err("The model needs at least one predictor.".to_owned());
    }
    let obs = observations(worksheet, settings, regional, natural)?;
    let time_name = variable_name(worksheet, settings.time);
    let name_of = |column: Option<usize>| column.map(|column| variable_name(worksheet, column));
    let continuous_names: Vec<String> = settings.continuous.iter().map(|&column| variable_name(worksheet, column)).collect();
    let continuous_py: Vec<String> = continuous_names
        .iter()
        .zip(&obs.x)
        .map(|(name, values)| format!("    {{\"name\": {}, \"values\": {}}},", json_text(name), py_list(values)))
        .collect();
    let factor_py = |f: &Factor| {
        format!("{{\"name\": {}, \"levels\": {}, \"codes\": {}}}", json_text(&f.name), json_texts(&f.levels), py_whole(&f.codes))
    };
    let categorical_py: Vec<String> = obs.factors.iter().map(|f| format!("    {},", factor_py(f))).collect();
    let none = || "None".to_owned();
    let event_note = match (&obs.running, name_of(settings.status)) {
        (Some(running), Some(status)) => format!("1 where it failed, 0 where it was still running ({status} is {})", json_text(running)),
        _ => "1: it failed".to_owned(),
    };
    let mut code = format!(
        "# Cox regression of {time_name}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport itertools\nimport math\nfrom fractions import Fraction\nfrom statistics import NormalDist\n\nimport numpy as np\nfrom scipy import optimize, special, stats\n\n# Each row's time, and how it ended: {event_note}.\ntime = {}\nevent = {}\nstart = {}  # when each row came under observation (None: from 0)\nstrata = {}  # each stratum has a baseline of its own (None: one for all)\nclusters = {}  # rows of the same unit share a number (None: every row is a unit)\n# The continuous predictors.\ncontinuous = [\n{}\n]\n# The categorical predictors: their levels (the first the reference) and each row's level.\ncategorical = [\n{}\n]\n# The terms: each a list of predictors, the continuous first (0, 1, ...), then the categorical.\nterms = {}\nties = {}  # units that fail together: efron, breslow or exact\nrows = {}  # each row's place in the worksheet\nlevel = {}  # the confidence level of the intervals\nunits = []  # each continuous predictor's step for its relative risk (none: 1)\ntransform = {}  # the time scale of the test of proportional hazards: km, identity, log or rank\ntimes = {}  # the times to give the survival at (none: those of the failures)\n# The settings to predict at (None: none): each continuous predictor's values and each categorical one's level.\npredict = {}\n",
        py_list(&obs.time),
        py_whole(&obs.event),
        obs.start.as_deref().map_or_else(none, py_list),
        obs.strata.as_ref().map_or_else(none, factor_py),
        obs.clusters.as_deref().map_or_else(none, py_whole),
        continuous_py.join("\n"),
        categorical_py.join("\n"),
        serde_json::to_string(&terms).unwrap_or_default(),
        json_text(&settings.ties),
        py_whole(&obs.rows),
        js::number_to_string(settings.level),
        json_text(&settings.transform),
        py_list(&settings.times),
        new_rows_py(obs.new.as_ref()),
    );
    code.push_str(SCRIPT);
    let levels: Vec<Vec<String>> = obs.factors.iter().map(|f| f.levels.clone()).collect();
    let predicted = obs.new.as_ref().map(|new| new_rows_json(new, &levels));
    let range = |values: &Vec<f64>| {
        json!([values.iter().copied().fold(f64::INFINITY, f64::min), values.iter().copied().fold(f64::NEG_INFINITY, f64::max)])
    };
    let meta = json!({
        "time": time_name,
        "start": name_of(settings.start),
        "status": name_of(settings.status),
        "running": obs.running,
        "continuous": continuous_names,
        "values": obs.x,
        "ranges": obs.x.iter().map(range).collect::<Vec<_>>(),
        "categorical": obs.factors.iter().map(|f| json!({ "name": f.name, "levels": f.levels })).collect::<Vec<_>>(),
        "strata": obs.strata.as_ref().map(|f| json!({ "name": f.name, "levels": f.levels })),
        "cluster": name_of(settings.cluster),
        "terms": terms,
        "model": settings.model,
        "level": js::number(&js::to_precision(100.0 * settings.level, 12)),
        "times": settings.times,
        "residuals": settings.residuals,
        "decimals": data_decimals(values_of(worksheet, settings.time).iter()),
        "predict": predicted.as_ref().map(|(_, shown)| shown.clone()),
    });
    let mut input = json!({
        "time": obs.time,
        "event": obs.event,
        "continuous": obs.x,
        "categorical": obs.factors.iter().map(|f| json!({ "levels": f.levels, "codes": f.codes })).collect::<Vec<_>>(),
        "terms": terms,
        "ties": settings.ties,
        "rows": obs.rows,
        "level": settings.level,
        "transform": settings.transform,
        "times": settings.times,
    });
    if let Some(start) = &obs.start {
        input["start"] = json!(start);
    }
    if let Some(strata) = &obs.strata {
        input["strata"] = json!({ "levels": strata.levels, "codes": strata.codes });
    }
    if let Some(clusters) = &obs.clusters {
        input["clusters"] = json!(clusters);
    }
    if let Some((predict, _)) = predicted {
        input["predict"] = predict;
    }
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().into_iter().flatten().filter_map(Value::as_f64).collect()
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// A survival curve as a line to draw: flat between failures, a step down at each.
fn stairs(curve: &Value) -> (Vec<f64>, Vec<f64>) {
    let (times, survival) = (numbers(&curve["times"]), numbers(&curve["survival"]));
    let (mut xs, mut ys) = (vec![0.0], vec![1.0]);
    let mut last = 1.0;
    for (&t, &s) in times.iter().zip(&survival) {
        xs.extend([t, t]);
        ys.extend([last, s]);
        last = s;
    }
    if let Some(end) = curve["end"].as_f64()
        && end > xs[xs.len() - 1]
    {
        xs.push(end);
        ys.push(last);
    }
    (xs, ys)
}

/// The graphs: the survival curves and, if asked, the residuals'.
fn graphs(meta: &Value, value: &Value) -> Vec<Value> {
    let mut curves = Vec::new();
    let time = m("regName", &[("name", meta["time"].clone())]);
    let lines: Vec<Value> = value["curves"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|curve| {
            let name = match (curve["stratum"].as_u64(), curve["level"].as_u64()) {
                (Some(s), _) => meta["strata"]["levels"][s as usize].clone(),
                (_, Some(level)) => meta["categorical"][0]["levels"][level as usize].clone(),
                _ => json!(""),
            };
            let (xs, ys) = stairs(curve);
            json!({ "name": name, "xs": xs, "ys": ys })
        })
        .collect();
    if !lines.is_empty() {
        let what = if meta["strata"].is_object() {
            m("coxSurvivalStrata", &[("name", meta["strata"]["name"].clone())])
        } else if lines.len() > 1 {
            m("coxSurvivalLevels", &[("name", meta["categorical"][0]["name"].clone())])
        } else {
            p("coxSurvivalTitle")
        };
        curves.push(json!({
            "title": what,
            "xTitle": time,
            "yTitle": p("coxSurvivalAxis"),
            "series": lines,
            "marks": [],
            "key": p("coxSurvivalKey"),
        }));
    }
    if meta["residuals"].as_bool() == Some(false) {
        return curves;
    }
    let (at, hazard) = (numbers(&value["coxSnell"]["residuals"]), numbers(&value["coxSnell"]["hazard"]));
    if let (Some(last), true) = (at.last(), at.len() == hazard.len()) {
        let top = last.max(hazard.iter().copied().fold(0.0, f64::max));
        curves.push(json!({
            "title": p("coxSnellTitle"),
            "xTitle": p("coxSnellResidual"),
            "yTitle": p("coxSnellHazard"),
            "series": [{ "name": "", "xs": [0.0, top], "ys": [0.0, top], "color": 1 }],
            "marks": at.iter().zip(&hazard).map(|(x, y)| json!([x, y])).collect::<Vec<_>>(),
            "fitY": true,
            "key": p("coxSnellKey"),
        }));
    }
    let scatter = |title: Value, x_title: Value, y_title: &str, xs: &Value, ys: &Value, key: &str| {
        let marks: Vec<Value> = xs
            .as_array()
            .into_iter()
            .flatten()
            .zip(ys.as_array().into_iter().flatten())
            .filter_map(|(x, y)| Some(json!([x.as_f64()?, y.as_f64()?])))
            .collect();
        json!({ "title": title, "xTitle": x_title, "yTitle": p(y_title), "series": [], "marks": marks, "fitY": true, "reference": 0, "key": p(key) })
    };
    curves.push(scatter(
        p("coxDevianceTitle"),
        p("coxPredictorAxis"),
        "coxDevianceResidual",
        &value["predictors"],
        &value["deviance"],
        "coxDevianceKey",
    ));
    for (name, xs) in
        meta["continuous"].as_array().into_iter().flatten().zip(meta["values"].as_array().into_iter().flatten()).take(MOST_PLOTS)
    {
        let axis = m("regName", &[("name", name.clone())]);
        curves.push(scatter(
            m("coxMartingaleTitle", &[("name", name.clone())]),
            axis,
            "coxMartingaleResidual",
            xs,
            &value["martingale"],
            "coxMartingaleKey",
        ));
    }
    let transform = value["proportional"]["transform"].as_str().unwrap_or("km");
    for plot in value["schoenfeld"].as_array().into_iter().flatten().take(MOST_PLOTS) {
        let coefficient = &value["coefficients"][plot["coefficient"].as_u64().unwrap_or(0) as usize];
        let name = coefficient_name(meta, coefficient);
        let mut drawn = scatter(
            m("coxSchoenfeldTitle", &[("name", name.clone())]),
            m(crate::views::plain::cox::transform_axis(transform), &[("time", meta["time"].clone())]),
            "coxSchoenfeldAxis",
            &plot["g"],
            &plot["values"],
            "coxSchoenfeldKey",
        );
        drawn["reference"] = coefficient["coef"].clone();
        curves.push(drawn);
    }
    curves
}

/// Cox regression's result, from the engine's output and the builder's meta.
pub fn read_cox(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::cox as words;
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let coefficients = value["coefficients"].as_array()?;
    let term_tests = value["terms"].as_array()?;
    let terms: Vec<Vec<usize>> = meta["terms"].as_array()?.iter().map(indices).collect();
    let counts = value["strata"].as_array()?;
    if coefficients.is_empty() || term_tests.len() != terms.len() || counts.is_empty() {
        return None;
    }
    let names = predictor_names(&meta);
    let robust = value["clusters"].is_u64();
    let strata = meta["strata"].is_object();
    let level = num("number", &meta["level"]);
    let mut tables = Vec::new();
    // What became of the units.
    let line = |name: Option<Value>, n: f64, events: f64| {
        let mut row: Vec<Value> = name.into_iter().collect();
        row.extend([json!(n), json!(events), json!(n - events), json!(100.0 * (n - events) / n)]);
        row
    };
    let mut rows: Vec<Vec<Value>> = Vec::new();
    if strata {
        for (s, count) in counts.iter().enumerate() {
            rows.push(line(Some(meta["strata"]["levels"][s].clone()), count["n"].as_f64()?, count["events"].as_f64()?));
        }
    }
    rows.push(line(strata.then(|| p("regTotal")), value["n"].as_f64()?, value["events"].as_f64()?));
    let mut columns = Vec::new();
    if strata {
        columns.push((m("regName", &[("name", meta["strata"]["name"].clone())]), "text"));
    }
    columns.extend([(p("coxRows"), "count"), (p("coxFailed"), "count"), (p("coxRunning"), "count"), (p("coxRunningShare"), "fixed2")]);
    tables.push(table(m("coxUnitsCaption", &[("name", meta["time"].clone())]), &columns, rows));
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
    tables.push(table(
        p("regCoefCaption"),
        &[
            (p("regTerm"), "text"),
            (p("regCoef"), "sig6"),
            (p(if robust { "coxRobustSe" } else { "regSeCoef" }), "sig4"),
            (p("glmZ"), "fixed2"),
            (p("regP"), "p"),
        ],
        coefficients
            .iter()
            .map(|c| vec![coefficient_name(&meta, c), c["coef"].clone(), c["se"].clone(), c["z"].clone(), c["p"].clone()])
            .collect(),
    ));
    let ratios = value["ratios"].as_array().cloned().unwrap_or_default();
    if !ratios.is_empty() {
        tables.push(table(
            p("coxRatioCaption"),
            &[
                (p("glmComparison"), "text"),
                (p("coxRatio"), "sig4"),
                (m("glmLower", &[("level", level.clone())]), "sig4"),
                (m("glmUpper", &[("level", level.clone())]), "sig4"),
            ],
            ratios
                .iter()
                .map(|r| vec![super::glm::ratio_name(&meta, r), r["ratio"].clone(), r["lower"].clone(), r["upper"].clone()])
                .collect(),
        ));
    }
    tables.push(table(
        p("regSummaryCaption"),
        &[
            (p("coxLogL"), "fixed2"),
            (p("coxNullLogL"), "fixed2"),
            (p("coxRsq"), "fixed2"),
            (p("glmAic"), "fixed2"),
            (p("fitAicc"), "fixed2"),
            (p("fitBic"), "fixed2"),
            (p("coxConcordance"), "fixed4"),
        ],
        vec![vec![
            value["logLikelihood"].clone(),
            value["nullLogLikelihood"].clone(),
            value["rSquared"].as_f64().map_or(Value::Null, |r| json!(100.0 * r)),
            value["aic"].clone(),
            value["aicc"].clone(),
            value["bic"].clone(),
            value["concordance"]["value"].clone(),
        ]],
    ));
    // The tests: with clusters the likelihood ratio does not hold, and only the model has a score test.
    let tested = |name: Value, test: &Value| {
        let mut row = vec![name, test["wald"]["df"].clone(), test["wald"]["chi"].clone(), test["wald"]["p"].clone()];
        for key in ["lr", "score"] {
            if !(robust && key == "lr") {
                row.extend([test[key]["chi"].clone(), test[key]["p"].clone()]);
            }
        }
        row
    };
    let mut rows = vec![tested(p("regRegression"), &value["regression"])];
    rows.extend(terms.iter().zip(term_tests).map(|(term, test)| tested(m("fitIndent", &[("name", json!(term_name(&names, term)))]), test)));
    let mut columns = vec![(p("regSource"), "text"), (p("regDf"), "count"), (p("glmWald"), "fixed2"), (p("regP"), "p")];
    if !robust {
        columns.extend([(p("coxLr"), "fixed2"), (p("regP"), "p")]);
    }
    columns.extend([(p(if robust { "coxRobustScore" } else { "coxScore" }), "fixed2"), (p("regP"), "p")]);
    tables.push(table(p("coxTestsCaption"), &columns, rows));
    // Proportional hazards.
    let proportional = &value["proportional"];
    let mut rows: Vec<Vec<Value>> = coefficients
        .iter()
        .zip(proportional["each"].as_array().into_iter().flatten())
        .filter(|(_, test)| test.is_object())
        .map(|(c, test)| vec![coefficient_name(&meta, c), test["df"].clone(), test["chi"].clone(), test["p"].clone()])
        .collect();
    let global = &proportional["global"];
    rows.push(vec![p("coxOverall"), global["df"].clone(), global["chi"].clone(), global["p"].clone()]);
    tables.push(table(
        p("coxProportionalCaption"),
        &[(p("regTerm"), "text"), (p("regDf"), "count"), (p("glmChi"), "fixed2"), (p("regP"), "p")],
        rows,
    ));
    // The survival at the reference setting.
    let survival = value["survival"].as_array().cloned().unwrap_or_default();
    if !survival.is_empty() {
        let mut columns = Vec::new();
        if strata {
            columns.push((m("regName", &[("name", meta["strata"]["name"].clone())]), "text"));
        }
        columns.extend([
            (m("regName", &[("name", meta["time"].clone())]), "data"),
            (p("coxAtRisk"), "count"),
            (p("coxHazard"), "sig4"),
            (p("coxSurvival"), "fixed4"),
            (m("glmLower", &[("level", level.clone())]), "fixed4"),
            (m("glmUpper", &[("level", level.clone())]), "fixed4"),
        ]);
        let rows = survival
            .iter()
            .map(|at| {
                let mut row = Vec::new();
                if strata {
                    row.push(meta["strata"]["levels"][at["stratum"].as_u64().unwrap_or(0) as usize].clone());
                }
                row.extend(["time", "atRisk", "hazard", "survival", "lower", "upper"].map(|key| at[key].clone()));
                row
            })
            .collect();
        tables.push(table(p("coxSurvivalCaption"), &columns, rows));
    }
    // The new settings.
    let predictions = value["predictions"].as_array().cloned().unwrap_or_default();
    if !predictions.is_empty() {
        let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
        let shown = &meta["predict"];
        let mut columns = vec![(p("regObs"), "count")];
        for (f, name) in names.iter().enumerate() {
            columns.push((m("regName", &[("name", json!(name))]), if f < continuous { "sig6" } else { "text" }));
        }
        columns.extend([
            (p("coxRatio"), "sig4"),
            (m("glmLower", &[("level", level.clone())]), "sig4"),
            (m("glmUpper", &[("level", level.clone())]), "sig4"),
        ]);
        if !strata {
            columns.push((p("coxHalf"), "data"));
            columns.extend(numbers(&meta["times"]).iter().map(|t| (m("coxSurvivalAt", &[("time", num("sig6", &json!(t)))]), "fixed4")));
        }
        columns.push((p("regNote"), "text"));
        let rows = predictions
            .iter()
            .enumerate()
            .map(|(i, at)| {
                let mut row = vec![at["row"].clone()];
                for f in 0..names.len() {
                    row.push(if f < continuous {
                        shown["continuous"][f][i].clone()
                    } else {
                        shown["categorical"][f - continuous][i].clone()
                    });
                }
                row.extend(["ratio", "lower", "upper"].map(|key| at[key].clone()));
                if !strata {
                    row.push(at["median"].clone());
                    row.extend(at["survival"].as_array().cloned().unwrap_or_default());
                }
                row.push(p(if at["beyond"].as_bool() == Some(true) { "regBeyond" } else { "regEmpty" }));
                row
            })
            .collect();
        tables.push(table(p("coxPredictCaption"), &columns, rows));
    }
    let unusual = value["unusual"].as_array().cloned().unwrap_or_default();
    if !unusual.is_empty() {
        tables.push(table(
            p("regUnusualCaption"),
            &[
                (p("regObs"), "count"),
                (m("regName", &[("name", meta["time"].clone())]), "data"),
                (p("coxEnd"), "text"),
                (p("coxRatio"), "sig4"),
                (p("coxExpected"), "sig4"),
                (p("coxMartingaleResidual"), "sig4"),
                (p("coxDevianceResidual"), "fixed2"),
            ],
            unusual
                .iter()
                .map(|u| {
                    let end = p(if u["event"].as_bool() == Some(true) { "coxEndFailed" } else { "coxEndRunning" });
                    vec![
                        u["row"].clone(),
                        u["time"].clone(),
                        end,
                        u["ratio"].clone(),
                        u["expected"].clone(),
                        u["martingale"].clone(),
                        u["deviance"].clone(),
                    ]
                })
                .collect(),
        ));
    }
    let readings = words::readings(&meta, &value);
    let (plain, details) = words::cox_story(&meta, &value);
    let mut entries = vec![
        ("coxHazardTerm", "glossaryCoxHazard"),
        ("coxRatioTerm", "glossaryCoxRatio"),
        ("coxCensoredTerm", "glossaryCoxCensored"),
        ("coxConcordanceTerm", "glossaryCoxConcordance"),
        ("coxProportionalTerm", "glossaryCoxProportional"),
    ];
    if meta["residuals"].as_bool() != Some(false) {
        entries.push(("coxSnellTerm", "glossaryCoxSnell"));
        entries.push(("coxMartingaleTerm", "glossaryCoxMartingale"));
        entries.push(("coxSchoenfeldTerm", "glossaryCoxSchoenfeld"));
    }
    let result = statlab_data::json::from_serde(&json!({
        "kind": "test",
        "command": "stat.reliability.cox",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": graphs(&meta, &value),
        "readings": readings,
        "glossary": glossary(&entries),
    }));
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_status_that_means_still_running() {
        let of = |values: &[&str]| running_value(&values.iter().map(|v| Some((*v).to_owned())).collect::<Vec<_>>());
        assert_eq!(of(&["1", "0", "1"]).as_deref(), Some("0"));
        assert_eq!(of(&["2", "1", "1"]).as_deref(), Some("1"));
        assert_eq!(of(&["1", "1"]).as_deref(), Some("0"));
        assert_eq!(of(&["Failed", "Running"]).as_deref(), Some("Running"));
        assert_eq!(of(&["Falló", "Funciona"]).as_deref(), Some("Funciona"));
        assert_eq!(of(&["Yes", "No"]), None);
    }
}
