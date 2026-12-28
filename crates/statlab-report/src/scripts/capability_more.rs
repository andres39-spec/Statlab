//! Stat › Quality Tools › Capability analysis beyond the normal (P8d): nonnormal, nonparametric,
//! between/within, batch, binomial and Poisson capability, and the Box-Cox transformation. The
//! Show-code Python that computes each step for step as the Rust engine does (statlab-engine's
//! `capability_more.rs`), the same data for the engine, and the reader that turns the engine's output
//! into a "test" result: tables, histograms with the limits and the fit, and charts.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::control_data::{SubgroupSpec, column_subgroups, row_subgroups};
use super::control_python::{C4, RANGE_CONSTANTS, WITHIN_SIGMA};
use super::descriptive::{data_decimals, variable_name};
use super::python_parts::{BINS_CODE, anderson_darling_code};
use super::{Built, PythonScript, finite, values_of};

/// The most values an analysis takes, as the engine's `MOST_VALUES`.
pub const MOST_VALUES: usize = 1_000_000;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct CapabilityMoreSettings {
    /// "nonnormal", "nonparametric", "box-cox", "between-within", "batch", "binomial" or "poisson".
    pub analysis: String,
    /// Between/within and batch: "column" (one column with a subgroup size or ID column) or "rows".
    pub layout: String,
    pub columns: Vec<usize>,
    /// Between/within and batch: the subgroups or batches; binomial and Poisson: each sample's size
    /// or units, a number for all or a column.
    pub subgroup: SubgroupSpec,
    pub lsl: Option<f64>,
    pub usl: Option<f64>,
    pub distribution: String,
    /// A fraction, 0.95 for 95%.
    pub confidence: f64,
    pub lambda_choice: String,
    pub lambda: Option<f64>,
    pub method: String,
    pub unbiased: bool,
    pub opportunities: Option<f64>,
}

const SCRIPT: &str = r#"
EPS = 2.0 ** -52
TAIL = float(special.ndtr(-3.0))  # each tail beyond the percentile method's limits, Φ(−3)


def total(v):
    return math.fsum(v)


def mean(v):
    return math.fsum(v) / len(v)


def sd(v):
    """The sample standard deviation, from the deviations about the mean corrected once."""
    m = mean(v)
    m2 = m + mean([x - m for x in v])
    return math.sqrt(math.fsum((x - m2) * (x - m2) for x in v) / (len(v) - 1))


def inv(p):
    """Φ⁻¹(p), or None at 0 and 1."""
    return NormalDist().inv_cdf(p) if 0 < p < 1 else None


def present(values):
    x = [v for v in values if v is not None]
    if any(not math.isfinite(v) for v in x):
        raise ValueError("A value is too large to analyze.")
    return x


def check_limits(needed):
    if lsl is not None and usl is not None and lsl >= usl:
        raise ValueError("The lower specification limit is below the upper one.")
    if needed and lsl is None and usl is None:
        raise ValueError("Give a lower specification limit, an upper one or both.")


def sides(low, high, s):
    """The indices of one spread s about a center, from (center − LSL, USL − center)."""
    lower = None if low is None else low / (3 * s)
    upper = None if high is None else high / (3 * s)
    spread = (low + high) / (6 * s) if low is not None and high is not None else None
    k = min(lower, upper) if lower is not None and upper is not None else (lower if lower is not None else upper)
    return {"spread": spread, "lower": lower, "upper": upper, "k": k,
            "below": None if lower is None else float(special.ndtr(-3 * lower)),
            "above": None if upper is None else float(special.ndtr(-3 * upper))}


def bars(data, low, high):
    """A histogram whose range reaches the limits too: the bars of the values with the limits, less
    the limits' own counts."""
    extra = [v for v in (low, high) if v is not None]
    bins = histogram(np.sort(np.array(list(data) + extra, dtype=float)), 0)
    edges, counts = list(map(float, bins["edges"])), [int(c) for c in bins["counts"]]
    for limit in extra:
        i = min(max(int(np.searchsorted(edges, limit, side="right")) - 1, 0), len(counts) - 1)
        counts[i] -= 1
    return {"edges": edges, "counts": counts}


def density_curve(b, density, n):
    """The density over the histogram's range at 121 points, in values per bar."""
    edges = b["edges"]
    if len(edges) < 2:
        return []
    lo, hi, width = edges[0], edges[-1], edges[1] - edges[0]
    points = []
    for i in range(121):
        v = lo + (hi - lo) * i / 120
        d = density(v)
        points.append([v, d * n * width if math.isfinite(d) else 0.0])
    return points


def exp(t):
    """eᵗ, infinite rather than an error past the largest double."""
    with np.errstate(over="ignore"):
        return float(np.exp(t))


def log(x):
    """ln x, −∞ rather than an error at 0."""
    with np.errstate(divide="ignore"):
        return float(np.log(x))


def raised(x, p):
    """x to the power p, infinite rather than an error past the largest double."""
    with np.errstate(over="ignore"):
        return float(np.power(x, p))


def ln_one_minus_exp(u):
    """ln(1 − eᵘ) for u < 0, without cancellation."""
    return log(-math.expm1(u)) if u > -math.log(2) else math.log1p(-exp(u))


def d_less_ln1p(d, v, xbar):
    # d − ln(1 + d) for d = (v − x̄)/x̄: its series near 0, ln(v/x̄) itself far below x̄.
    if abs(d) < 0.125:
        total, power, j = 0.0, d * d, 2
        while True:
            term = power / j
            total += term
            if abs(term) <= abs(total) * 1e-17 or j > 60:
                return total
            power *= -d
            j += 1
    return d - math.log(v / xbar) if d < -0.5 else d - math.log1p(d)


def gamma_c(x, xbar):
    # c = ln x̄ − mean ln x = mean(dᵢ − ln(1 + dᵢ)) − δ + ln(1 + δ), δ the departures' mean.
    g = [d_less_ln1p((v - xbar) / xbar, v, xbar) for v in x]
    delta = math.fsum(v - xbar for v in x) / len(x) / xbar
    return math.fsum(g) / len(g) - d_less_ln1p(delta, xbar * (1 + delta), xbar)


def large_gamma_tails(k, t):
    """(P, Q) of a gamma of shape k at k(1 + t), by the first terms of Temme's uniform expansion
    (DLMF 8.12.3 to 8.12.8), within about 1e-10 from k = 1e5 up: SciPy's gammainc loses the lower
    tail there (85% of it at 1e-8 for k = 5e9)."""
    eta = math.copysign(math.sqrt(2 * d_less_ln1p(t, 1 + t, 1)), t)
    c0 = -1 / 3 + eta / 12 - 2 * eta * eta / 135 if abs(eta) < 1e-3 else 1 / t - 1 / eta
    r = math.exp(-k * eta * eta / 2) / math.sqrt(2 * math.pi * k) * c0
    root = math.sqrt(k)
    return float(special.ndtr(eta * root)) - r, float(special.ndtr(-eta * root)) + r


def large_gamma_t(k, p, lower):
    """The t with P (or Q) at k(1 + t) equal to p."""
    z = float(special.ndtri(p if lower else 1 - p))
    side = 0 if lower else 1
    return brent(lambda t: math.log(large_gamma_tails(k, t)[side]) - math.log(p), (z - 3) / math.sqrt(k), (z + 3) / math.sqrt(k))


def ln_minus_digamma(k):
    """ln k − ψ(k), by its asymptotic series from 15 up and f(k) = f(k + 1) + 1/k − ln(1 + 1/k) below."""
    if k < 15:
        return ln_minus_digamma(k + 1) + 1 / k - math.log1p(1 / k)
    z = 1 / (k * k)
    return 1 / (2 * k) + z * (1 / 12 - z * (1 / 120 - z * (1 / 252 - z * (1 / 240 - z * (1 / 132 - z * (691 / 32760 - z / 12))))))


def brent(f, a, b):
    return optimize.brentq(f, a, b, xtol=1e-300, rtol=4 * EPS, maxiter=300)


def weibull_fit(x):
    """The maximum likelihood shape solves Σ yᵏ ln y / Σ yᵏ − 1/k − mean(ln y) = 0, y = x / max(x)."""
    x = np.sort(np.array(x, dtype=float))
    y = x / x[-1]
    ln = np.log(y)
    ln_mean = np.mean(ln)
    score = lambda b: np.sum(y ** b * ln) / np.sum(y ** b) - 1 / b - ln_mean
    lo, hi = 0.01, 1.0
    while score(hi) < 0:
        lo, hi = hi, hi * 2
    while score(lo) > 0:
        lo /= 2
    beta = optimize.brentq(score, lo, hi, xtol=1e-14, rtol=1e-15, maxiter=100)
    return beta, x[-1] * np.mean(y ** beta) ** (1 / beta)


def smallest_extreme_fit(y):
    """The smallest extreme value fit of y, worked about its mean: (location, scale)."""
    ybar = mean(y)
    c = [v - ybar for v in y]
    top = max(c)
    s0 = sd(y)
    if not s0 > 0:
        raise ValueError("The values do not vary, so no extreme value distribution fits them.")

    def h(b):
        w = [math.exp((v - top) / b) for v in c]
        return total([v * wi for v, wi in zip(c, w)]) / total(w) - b

    lo, hi = s0 * 1e-3, s0
    while h(hi) > 0:
        hi *= 2
    while h(lo) < 0:
        lo /= 2
    b = optimize.brentq(h, lo, hi, xtol=1e-300, rtol=4 * EPS, maxiter=200)
    return ybar + top + b * math.log(mean([math.exp((v - top) / b) for v in c])), b


def fit(x, dist):
    """The fit's parameters, density, ln F and ln(1 − F), and its 0.135th, 50th and 99.865th
    percentiles as (origin, each less the origin), so differences with the limits keep their digits."""
    n = len(x)
    ln_q = [math.log1p(-TAIL), math.log(0.5), math.log(TAIL)]
    ln_p = [math.log(TAIL), math.log(0.5), math.log1p(-TAIL)]
    if dist != "smallest-extreme" and dist != "largest-extreme" and any(v <= 0 for v in x):
        raise ValueError("This distribution takes values above 0; choose an extreme value distribution, or the nonparametric method.")
    if dist == "lognormal":
        ln = [math.log(v) for v in x]
        mu0 = mean(ln)
        mu = mu0 + mean([v - mu0 for v in ln])
        s = math.sqrt(total([(v - mu) * (v - mu) for v in ln]) / n)
        if not s > 0:
            raise ValueError("The values do not vary, so no lognormal fits them.")
        origin = math.exp(mu - 3 * s)
        return ({"location": mu, "scale": s},
                lambda v: math.exp(-0.5 * ((math.log(v) - mu) / s) ** 2) / (v * s * math.sqrt(2 * math.pi)) if v > 0 else 0.0,
                lambda v: float(special.log_ndtr((math.log(v) - mu) / s)) if v > 0 else -math.inf,
                lambda v: float(special.log_ndtr(-(math.log(v) - mu) / s)) if v > 0 else 0.0,
                origin, [0.0, origin * math.expm1(3 * s), origin * math.expm1(6 * s)])
    if dist in ("weibull", "exponential"):
        if dist == "weibull":
            if min(x) == max(x):
                raise ValueError("The values do not vary, so no Weibull fits them.")
            beta, eta = weibull_fit(x)
            beta, eta = float(beta), float(eta)
            parameters = {"shape": beta, "scale": eta}
        else:
            beta, eta = 1.0, mean(x)
            parameters = {"scale": eta}
        q = lambda l: eta * (-l) ** (1 / beta)  # the quantile from ln(1 − P)
        origin = q(ln_q[0])
        return (parameters,
                lambda v: beta / eta * raised(v / eta, beta - 1) * exp(-raised(v / eta, beta)) if v > 0 else 0.0,
                lambda v: ln_one_minus_exp(-raised(v / eta, beta)) if v > 0 else -math.inf,
                lambda v: -raised(v / eta, beta) if v > 0 else 0.0,
                origin, [0.0, q(ln_q[1]) - origin, q(ln_q[2]) - origin])
    if dist == "gamma":
        xbar = mean(x)
        c = gamma_c(x, xbar)
        if not c > 0:
            raise ValueError("The values do not vary, so no gamma fits them.")
        lo, hi = 1e-8, 1.0
        while ln_minus_digamma(hi) > c:
            hi *= 2
        while ln_minus_digamma(lo) < c:
            lo /= 2
        k = brent(lambda k: ln_minus_digamma(k) - c, lo, hi)
        theta = xbar / k
        if k > 1e5:
            # Each value as t = v/x̄ − 1, so the shape's size costs no digits; ln f from Stirling's series.
            t_of = lambda v: (v - xbar) / xbar
            ln_f0 = 0.5 * math.log(k / (2 * math.pi)) - 1 / (12 * k) + 1 / (360 * k ** 3) - math.log(xbar)
            q = lambda p, lower: xbar * (1 + large_gamma_t(k, p, lower))
            origin = q(TAIL, True)
            return ({"shape": k, "scale": theta},
                    lambda v: exp(ln_f0 - k * d_less_ln1p(t_of(v), v, xbar) - math.log1p(t_of(v))) if v > 0 else 0.0,
                    lambda v: log(large_gamma_tails(k, t_of(v))[0]) if v > 0 else -math.inf,
                    lambda v: log(large_gamma_tails(k, t_of(v))[1]) if v > 0 else 0.0,
                    origin, [0.0, q(0.5, True) - origin, q(TAIL, False) - origin])
        origin = theta * float(special.gammaincinv(k, TAIL))
        lg = math.lgamma(k)
        return ({"shape": k, "scale": theta},
                lambda v: exp((k - 1) * math.log(v / theta) - v / theta - lg) / theta if v > 0 else 0.0,
                lambda v: log(special.gammainc(k, v / theta)) if v > 0 else -math.inf,
                lambda v: log(special.gammaincc(k, v / theta)) if v > 0 else 0.0,
                origin, [0.0, theta * float(special.gammaincinv(k, 0.5)) - origin, theta * float(special.gammainccinv(k, TAIL)) - origin])
    if dist in ("smallest-extreme", "largest-extreme"):
        smallest = dist == "smallest-extreme"
        # Fit the smallest extreme value distribution to x, or to −x for the largest, about the mean.
        xbar = mean(x)
        a, b = smallest_extreme_fit([v - xbar if smallest else xbar - v for v in x])
        location, w = (a, [math.log(-l) for l in ln_q]) if smallest else (-a, [-math.log(-l) for l in ln_p])
        z = lambda v: ((v - xbar) - location) / b
        cdf = (lambda v: ln_one_minus_exp(-exp(z(v)))) if smallest else (lambda v: -exp(-z(v)))
        sf = (lambda v: -exp(z(v))) if smallest else (lambda v: ln_one_minus_exp(-exp(-z(v))))
        u = (lambda v: z(v)) if smallest else (lambda v: -z(v))
        return ({"location": xbar + location, "scale": b}, lambda v: exp(u(v) - exp(u(v))) / b, cdf, sf,
                xbar + location + b * w[0], [0.0, b * (w[1] - w[0]), b * (w[2] - w[0])])
    raise ValueError("Choose the lognormal, Weibull, gamma, exponential or an extreme value distribution.")


def percentile_indices(origin, p):
    """The percentile method's indices from the three percentiles less the origin."""
    ppl = None if lsl is None else ((origin - lsl) + p[1]) / (p[1] - p[0])
    ppu = None if usl is None else ((usl - origin) - p[1]) / (p[2] - p[1])
    pp = (usl - lsl) / (p[2] - p[0]) if lsl is not None and usl is not None else None
    ppk = min(ppl, ppu) if ppl is not None and ppu is not None else (ppl if ppl is not None else ppu)
    return {"pp": pp, "ppl": ppl, "ppu": ppu, "ppk": ppk}


def ad_p(a2, n):
    p, bound = anderson_darling_p(a2, n)
    return {"value": p, "bound": bound}


def nonnormal():
    x = present(values)
    check_limits(True)
    if len(x) < 2:
        raise ValueError("The fit needs at least two values.")
    parameters, density, ln_cdf, ln_sf, origin, p = fit(x, distribution)
    out = {"n": len(x), "mean": mean(x), "sd": sd(x), "distribution": distribution, "parameters": parameters,
           "percentiles": [origin + p[0], origin + p[1], origin + p[2]]}
    out.update(percentile_indices(origin, p))
    below = None if lsl is None else exp(ln_cdf(lsl))
    above = None if usl is None else exp(ln_sf(usl))
    z_side = lambda q: None if inv(q) is None else -inv(q) / 3  # Φ⁻¹(1 − p)/3
    zl = None if below is None else z_side(below)
    zu = None if above is None else z_side(above)
    zk = min(zl, zu) if zl is not None and zu is not None else (zl if zl is not None else zu)
    beyond = (below or 0.0) + (above or 0.0)
    out.update({"below": below, "above": above, "zl": zl, "zu": zu, "zk": zk,
                "zbench": None if zk is None or inv(beyond) is None else -inv(beyond),
                "observedBelow": 0 if lsl is None else sum(v < lsl for v in x),
                "observedAbove": 0 if usl is None else sum(v > usl for v in x)})
    s = sorted(x)
    if distribution == "lognormal":
        ln = np.sort(np.log(np.array(s)))
        a2 = float(anderson_darling(ln, mean(list(ln)), sd(list(ln))))
        p_value = ad_p(a2, len(ln))
    else:
        k = len(s)
        a2 = -k - total([(2 * i + 1) * (ln_cdf(s[i]) + ln_sf(s[k - 1 - i])) for i in range(k)]) / k
        p_value = None
    b = bars(s, lsl, usl)
    out.update({"ad": a2, "adP": p_value, "bins": b, "curve": density_curve(b, density, len(x))})
    return out


def rank_percentile(s, p):
    """The percentile at rank (n + 1)p of sorted values, interpolated, within the first and last."""
    n = len(s)
    r = (n + 1) * p
    if r <= 1:
        return s[0]
    if r >= n:
        return s[-1]
    i = math.floor(r)
    return s[i - 1] + (r - i) * (s[i] - s[i - 1])


def nonparametric():
    x = present(values)
    check_limits(True)
    if len(x) < 2:
        raise ValueError("The percentiles need at least two values.")
    s = sorted(x)
    q = [rank_percentile(s, TAIL), rank_percentile(s, 0.5), rank_percentile(s, 1 - TAIL)]
    if not q[2] > q[0]:
        raise ValueError("The values do not vary, so their percentiles set no spread.")
    out = {"n": len(x), "percentiles": q}
    out.update(percentile_indices(q[0], [0.0, q[1] - q[0], q[2] - q[0]]))
    below = 0 if lsl is None else sum(v < lsl for v in x)
    above = 0 if usl is None else sum(v > usl for v in x)
    k, n = below + above, len(x)
    # The one-sided Clopper-Pearson bound on the share beyond the limits: I_b(k + 1, n − k) = confidence.
    bound = 1.0 if k >= n else brent(lambda b: special.betainc(k + 1, n - k, b) - confidence, 0.0, 1.0)
    m, s_all = mean(x), sd(x)
    normal = sides(None if lsl is None else m - lsl, None if usl is None else usl - m, s_all)
    out.update({"observedBelow": below, "observedAbove": above, "bound": bound, "mean": m, "sd": s_all,
                "normal": {"pp": normal["spread"], "ppl": normal["lower"], "ppu": normal["upper"], "ppk": normal["k"]},
                "bins": bars(s, lsl, usl)})
    return out


def box_cox_variance(w, lam):
    """The variance (by n) of (e^(λw) − 1)/λ, w the centered logs, and Σ(v − v̄)·dv/dλ."""
    t = lam * w
    v = w if lam == 0 else np.expm1(t) / lam
    # dv/dλ = w²·h(λw), h(t) = (t eᵗ − eᵗ + 1)/t², by its series Σ t^(k−2)(k − 1)/k! near 0.
    series = np.zeros_like(t)
    term, factorial = np.ones_like(t), 1.0
    for k in range(2, 20):
        factorial *= k
        series += term * (k - 1) / factorial
        term = term * t
    with np.errstate(all="ignore"):
        h = np.where(np.abs(t) < 0.1, series, (t * np.exp(t) - np.expm1(t)) / (t * t))
    dv = w * w * h
    m = math.fsum(v) / len(v)
    d = v - m
    m2 = math.fsum(d) / len(d)
    return math.fsum((d - m2) * (d - m2)) / len(v), math.fsum((d - m2) * dv)


HALF_CHI = 1.920729410347062  # χ²₁(0.95)/2, the drop in the log-likelihood at the interval's ends


def box_cox():
    x = present(values)
    check_limits(False)
    if len(x) < 3:
        raise ValueError("The transformation needs at least three values.")
    if any(v <= 0 for v in x) or (lsl is not None and lsl <= 0) or (usl is not None and usl <= 0):
        raise ValueError("The Box-Cox transformation takes values and limits above 0.")
    n = len(x)
    ln = [math.log(v) for v in x]
    lm0 = mean(ln)
    lm = lm0 + mean([v - lm0 for v in ln])
    w = np.array([v - lm for v in ln])
    if np.all(w == 0):
        raise ValueError("The values do not vary, so no λ can be chosen.")
    var = lambda l: box_cox_variance(w, l)[0]
    score = lambda l: box_cox_variance(w, l)[1]
    # λ̂ maximizes ℓ(λ) = −(n/2) ln V(λ): the grid's best point, then the root of the score.
    grid = [i / 100 for i in range(-500, 501)]
    values_ = [var(l) for l in grid]
    best = 0
    for i in range(1, len(grid)):
        if values_[i] < values_[best]:
            best = i
    lam = grid[best]
    if 0 < best < len(grid) - 1 and score(grid[best - 1]) < 0 < score(grid[best + 1]):
        lam = optimize.brentq(score, grid[best - 1], grid[best + 1], xtol=1e-300, rtol=4 * EPS, maxiter=200)
    top = var(lam)
    drop = lambda l: -0.5 * n * math.log(var(l) / top)
    cut = lambda l: drop(l) + HALF_CHI

    def end(a, b):
        try:
            return optimize.brentq(cut, a, b, xtol=1e-300, rtol=4 * EPS, maxiter=200)
        except (ValueError, RuntimeError):
            return None

    lower = end(-5.0, lam) if cut(-5.0) < 0 else None
    upper = end(lam, 5.0) if cut(5.0) < 0 else None
    if lambda_choice == "optimal":
        used = lam
    elif lambda_choice == "given":
        if given_lambda is None or not -5 <= given_lambda <= 5:
            raise ValueError("Give a λ between −5 and 5.")
        used = given_lambda
    else:
        used = round(lam * 2) / 2  # to the nearest 0.5, ties to even
    transform = lambda v: math.log(v) if used == 0 else v ** used
    y = [transform(v) for v in x]
    if any(not math.isfinite(v) or (v == 0 and used != 0) for v in y):  # ln 1 = 0 is a value like any other
        raise ValueError("This λ takes the values out of the range of numbers; choose a λ nearer 0.")
    m, s = mean(y), sd(y)
    ys = sorted(y)
    a2 = float(anderson_darling(np.array(ys), m, s))
    tl = None if lsl is None else transform(lsl)
    tu = None if usl is None else transform(usl)
    sign = -1 if used < 0 else 1  # a negative λ reverses the order of the values
    ind = sides(None if tl is None else sign * (m - tl), None if tu is None else sign * (tu - m), s)
    tlo, thi = (tu, tl) if tl is not None and tu is not None and tl > tu else (tl, tu)
    return {"n": n, "lambda": lam, "lower": lower, "upper": upper, "used": used, "mean": m, "sd": s,
            "ad": a2, "adP": ad_p(a2, n), "curve": [[k / 10, drop(k / 10)] for k in range(-20, 31)], "tl": tl, "tu": tu,
            "ppl": ind["lower"], "ppu": ind["upper"], "pp": ind["spread"], "ppk": ind["k"],
            "below": ind["below"], "above": ind["above"],
            "bins": bars(sorted(x), lsl, usl), "transformedBins": bars(ys, tlo, thi)}


def groups_of():
    """The subgroups or batches with values, shifted by the first value so values far from 0 keep
    the digits that differ; and that first value."""
    groups = [g for g in (present(g) for g in subgroups) if g]
    origin = groups[0][0] if groups else 0.0
    return [[v - origin for v in g] for g in groups], origin


def offsets(origin, m):
    return (None if lsl is None else (origin - lsl) + m, None if usl is None else (usl - origin) - m)


def between_within():
    check_limits(True)
    groups, origin = groups_of()
    if len(groups) < 2:
        raise ValueError("Between/within capability needs at least two subgroups.")
    usable = [np.array(g) for g in groups if len(g) >= 2]
    if not usable:
        raise ValueError("At least one subgroup needs two or more values to show the variation within.")
    if method in ("rbar", "sbar") or unbiased:
        within = within_sigma(usable, method)
    else:
        dof = sum(len(g) - 1 for g in usable)
        squares = []
        for g in usable:
            mg = mean(list(g))
            squares.append(total([(v - mg) * (v - mg) for v in g]))
        within = math.sqrt(total(squares) / dof)
    means = [mean(g) for g in groups]
    # Moving ranges of consecutive subgroups only: an empty subgroup breaks the sequence.
    kept = [i for i, g in enumerate(subgroups) if present(g)]
    ranges = [abs(b - a) for a, b, i, j in zip(means, means[1:], kept, kept[1:]) if j == i + 1]
    if not ranges:
        raise ValueError("Between/within capability needs at least two subgroups in a row.")
    of_means = mean(ranges) / 1.1283791670955126  # d₂(2) = 2/√π
    between2 = of_means * of_means - within * within * mean([1 / len(g) for g in groups])
    between = math.sqrt(between2) if between2 > 0 else 0.0
    bw = math.hypot(between, within)
    every = [v for g in groups for v in g]
    m = mean(every)
    overall = sd(every)
    off = offsets(origin, m)
    return {"mean": origin + m, "within": within, "means": of_means, "between": between, "bw": bw, "overall": overall,
            "w": sides(*off, within), "b": sides(*off, bw), "o": sides(*off, overall),
            "observedBelow": 0 if lsl is None else sum(origin + v < lsl for v in every),
            "observedAbove": 0 if usl is None else sum(origin + v > usl for v in every),
            "subgroupMeans": [origin + v for v in means], "subgroups": len(groups), "n": len(every),
            "bins": bars(sorted(origin + v for v in every), lsl, usl)}


def batch():
    check_limits(True)
    groups, origin = groups_of()
    k = len(groups)
    if k < 2:
        raise ValueError("Batch capability needs at least two batches.")
    every = [v for g in groups for v in g]
    count = len(every)
    if count <= k:
        raise ValueError("At least one batch needs two or more values to show the variation within.")
    gm = mean(every)
    means = [mean(g) for g in groups]
    # The one-way random-effects analysis of variance of the batches.
    ssb = total([len(g) * (mi - gm) * (mi - gm) for g, mi in zip(groups, means)])
    ssw = total([(v - mi) * (v - mi) for g, mi in zip(groups, means) for v in g])
    df_b, df_w = k - 1, count - k
    msb, msw = ssb / df_b, ssw / df_w
    if not msw > 0:
        raise ValueError("The values within every batch are equal, so the variation within cannot be estimated.")
    n0 = (count - total([len(g) ** 2 for g in groups]) / count) / df_b
    between2 = (msb - msw) / n0
    between = math.sqrt(between2) if between2 > 0 else 0.0
    within = math.sqrt(msw)
    total_sd = math.hypot(between, within)
    f = msb / msw
    p = float(special.betainc(df_w / 2, df_b / 2, df_w / (df_w + df_b * f)))
    each = []
    for g, mi in zip(groups, means):
        s = sides(*offsets(origin, mi), within)
        each.append({"mean": origin + mi, "sd": sd(g) if len(g) > 1 else None, "n": len(g), "k": s["k"],
                     "out": (s["below"] or 0.0) + (s["above"] or 0.0)})
    off = offsets(origin, gm)
    return {"mean": origin + gm, "ssb": ssb, "ssw": ssw, "msb": msb, "msw": msw, "f": f, "p": p, "n0": n0,
            "within": within, "between": between, "total": total_sd,
            "w": sides(*off, within), "t": sides(*off, total_sd), "batches": each, "n": count}


def counts_check(whole):
    if not counts or len(counts) != len(sizes):
        raise ValueError("Give a count and a size for each sample.")
    for c, n in zip(counts, sizes):
        if not (math.isfinite(c) and c >= 0 and c == int(c)):
            raise ValueError("The counts are whole numbers, 0 or more.")
        if not (math.isfinite(n) and n > 0) or (whole and n != int(n)):
            raise ValueError("The sample sizes are whole numbers above 0." if whole else "The units inspected are above 0.")
        if whole and c > n:
            raise ValueError("A sample has more defectives than items.")


def cumulative():
    """The running ratio of the counts to the sizes, each running sum with Neumaier's compensation."""
    def add(state, x):
        s, carry = state
        t = s + x
        return t, carry + ((s - t) + x if abs(s) >= abs(x) else (x - t) + s)
    c, n, out = (0.0, 0.0), (0.0, 0.0), []
    for ci, ni in zip(counts, sizes):
        c, n = add(c, ci), add(n, ni)
        out.append((c[0] + c[1]) / (n[0] + n[1]))
    return out


def binomial():
    counts_check(True)
    d, n = total(counts), total(sizes)
    p = d / n
    a = (1 - confidence) / 2
    # Clopper and Pearson's interval, each end a root of the incomplete beta function.
    lower = 0.0 if d == 0 else brent(lambda q: special.betainc(d, n - d + 1, q) - a, 0.0, 1.0)
    upper = 1.0 if d == n else brent(lambda q: special.betaincc(d + 1, n - d, q) - a, 0.0, 1.0)
    z = lambda q: -inv(q) if inv(q) is not None else None
    limits = []
    for ni in sizes:
        h = 3 * math.sqrt(p * (1 - p) / ni)
        limits.append([max(p - h, 0.0), min(p + h, 1.0)])
    return {"p": p, "lower": lower, "upper": upper, "z": z(p), "zLower": z(upper), "zUpper": z(lower),
            "limits": limits, "cumulative": cumulative(), "points": [c / s for c, s in zip(counts, sizes)],
            "defectives": d, "total": n, "samples": len(counts)}


def poisson():
    counts_check(False)
    c, n = total(counts), total(sizes)
    u = c / n
    a = (1 - confidence) / 2
    # The exact interval from the gamma distribution's quantiles.
    lower = 0.0 if c == 0 else float(special.gammaincinv(c, a)) / n
    upper = float(special.gammainccinv(c + 1, a)) / n
    limits = []
    for ni in sizes:
        h = 3 * math.sqrt(u / ni)
        limits.append([max(u - h, 0.0), u + h])
    out = {"dpu": u, "lower": lower, "upper": upper, "yield": math.exp(-u), "yieldLower": math.exp(-upper),
           "yieldUpper": math.exp(-lower), "limits": limits, "cumulative": cumulative(),
           "points": [ci / s for ci, s in zip(counts, sizes)], "defects": c, "total": n, "samples": len(counts)}
    if opportunities is not None:
        if not (math.isfinite(opportunities) and opportunities > 0):
            raise ValueError("The opportunities for a defect on each unit are above 0.")
        out.update({"dpmo": u / opportunities * 1e6, "dpmoLower": lower / opportunities * 1e6,
                    "dpmoUpper": upper / opportunities * 1e6})
    return out


result = {"nonnormal": nonnormal, "nonparametric": nonparametric, "box-cox": box_cox, "between-within": between_within,
          "batch": batch, "binomial": binomial, "poisson": poisson}[analysis]()
result.update({"analysis": analysis, "lsl": lsl, "usl": usl})
"#;

/// The Python functions of the analyses of one sample, for automated capability's Show code (P11).
pub(super) fn one_sample_functions() -> &'static str {
    SCRIPT.split("\ndef groups_of():").next().unwrap_or(SCRIPT)
}

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

pub(super) fn list(values: &[Option<f64>]) -> String {
    format!("[{}]", values.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", "))
}

fn numbers(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

/// What each analysis is called in the title of its Show code.
fn title(analysis: &str) -> &'static str {
    match analysis {
        "nonnormal" => "Nonnormal capability analysis",
        "nonparametric" => "Nonparametric capability analysis",
        "box-cox" => "Box-Cox transformation",
        "between-within" => "Between/within capability analysis",
        "batch" => "Batch capability analysis",
        "binomial" => "Binomial capability analysis",
        _ => "Poisson capability analysis",
    }
}

/// The run of one of these analyses: its Python, its meta and the engine's input.
pub fn capability_more_script(worksheet: &Worksheet, settings: &CapabilityMoreSettings, regional: Regional) -> Result<Built, String> {
    let analysis = settings.analysis.as_str();
    let first = *settings.columns.first().ok_or("Choose a column.")?;
    let rows = settings.layout == "rows";
    let name = if rows && matches!(analysis, "between-within" | "batch") {
        settings.columns.iter().map(|&index| variable_name(worksheet, index)).collect::<Vec<_>>().join(", ")
    } else {
        variable_name(worksheet, first)
    };
    let mut values: Vec<Option<f64>> = Vec::new();
    let mut groups: Vec<Vec<Option<f64>>> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    let (mut counts, mut sizes): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    let mut decimals_from: Vec<usize> = vec![first];
    match analysis {
        "between-within" | "batch" => {
            let data = if rows {
                row_subgroups(worksheet, &settings.columns)
            } else {
                column_subgroups(worksheet, first, settings.subgroup, regional)
            };
            for (i, group) in data.subgroups.iter().enumerate() {
                let group: Vec<Option<f64>> = group.iter().map(finite).collect();
                // As the engine does, a subgroup with no value is left out.
                if group.iter().any(Option::is_some) {
                    labels.push(data.labels.as_ref().and_then(|l| l.get(i).cloned()).unwrap_or_else(|| (i + 1).to_string()));
                    groups.push(group);
                }
            }
            if rows {
                decimals_from = settings.columns.clone();
            }
        }
        "binomial" | "poisson" => {
            let column = values_of(worksheet, first);
            let size_column = match settings.subgroup {
                SubgroupSpec::Column(c) => Some(values_of(worksheet, c)),
                SubgroupSpec::Number(_) => None,
            };
            let length = size_column.as_ref().map_or(column.len(), |s| column.len().max(s.len()));
            for i in 0..length {
                let count = column.get(i).and_then(finite);
                let size = match (&size_column, settings.subgroup) {
                    (Some(s), _) => s.get(i).and_then(finite),
                    (None, SubgroupSpec::Number(v)) => Some(v),
                    _ => None,
                };
                // A sample is a row with both its count and its size.
                if let (Some(c), Some(n)) = (count, size) {
                    counts.push(c);
                    sizes.push(n);
                    labels.push((i + 1).to_string());
                }
            }
        }
        _ => values = values_of(worksheet, first).iter().map(finite).collect(),
    }
    let total = values.len() + groups.iter().map(Vec::len).sum::<usize>() + counts.len();
    if total > MOST_VALUES {
        return Err(format!("The analysis takes at most {MOST_VALUES} values; this one has {total}."));
    }
    let mut code = format!(
        "# {}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\nfrom statistics import NormalDist\n\nimport numpy as np\nfrom scipy import optimize, special\n\nnan = math.nan\n\nanalysis = {}\n",
        title(analysis),
        super::json_text(analysis),
    );
    match analysis {
        "between-within" | "batch" => code.push_str(&format!(
            "# {}: the {}, None where a value is missing.\nsubgroups = [{}]\nvalues = counts = sizes = []\n",
            name.replace('\n', " "),
            if analysis == "batch" { "batches" } else { "subgroups" },
            groups.iter().map(|g| list(g)).collect::<Vec<_>>().join(", "),
        )),
        "binomial" | "poisson" => code.push_str(&format!(
            "# {}: each sample's {} and its {}.\ncounts = {}\nsizes = {}\nvalues = subgroups = []\n",
            name.replace('\n', " "),
            if analysis == "binomial" { "defectives" } else { "defects" },
            if analysis == "binomial" { "size" } else { "units inspected" },
            numbers(&counts),
            numbers(&sizes),
        )),
        _ => code.push_str(&format!(
            "# {}, None where a value is missing.\nvalues = {}\nsubgroups = counts = sizes = []\n",
            name.replace('\n', " "),
            list(&values)
        )),
    }
    code.push_str(&format!(
        "lsl, usl = {}, {}  # the specification limits, None where there is none\ndistribution = {}  # the nonnormal fit\nconfidence = {}\nlambda_choice, given_lambda = {}, {}  # Box-Cox: \"optimal\", \"rounded\" or \"given\"\nmethod, unbiased = {}, {}  # between/within: σ within by \"pooled\", \"rbar\" or \"sbar\"\nopportunities = {}  # Poisson: the opportunities for a defect on each unit\n\n",
        number_or_none(settings.lsl),
        number_or_none(settings.usl),
        super::json_text(&settings.distribution),
        js::number_to_string(settings.confidence),
        super::json_text(&settings.lambda_choice),
        number_or_none(settings.lambda),
        super::json_text(&settings.method),
        if settings.unbiased { "True" } else { "False" },
        number_or_none(settings.opportunities),
    ));
    code.push_str(BINS_CODE);
    code.push_str("\n\n");
    code.push_str(&anderson_darling_code());
    code.push_str("\n\n");
    code.push_str(RANGE_CONSTANTS);
    code.push_str("\n\n\n");
    code.push_str(C4);
    code.push_str("\n\n\n");
    code.push_str(WITHIN_SIGMA);
    code.push('\n');
    code.push_str(SCRIPT);
    let input = json!({
        "analysis": analysis, "values": values, "subgroups": groups, "counts": counts, "sizes": sizes,
        "lsl": settings.lsl, "usl": settings.usl, "distribution": settings.distribution, "confidence": settings.confidence,
        "lambdaChoice": settings.lambda_choice, "lambda": settings.lambda, "method": settings.method,
        "unbiased": settings.unbiased, "opportunities": settings.opportunities,
    });
    let decimals = decimals_from.iter().map(|&c| data_decimals(values_of(worksheet, c).iter())).max().unwrap_or(0);
    let meta = json!({
        "analysis": analysis, "name": name, "labels": labels, "decimals": decimals,
        "confidence": settings.confidence, "method": settings.method, "unbiased": settings.unbiased,
        "opportunities": settings.opportunities,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

fn f(value: &Value, key: &str) -> Option<f64> {
    value[key].as_f64()
}

/// A row of an item and its value, left out when the value is missing.
pub(super) fn item(rows: &mut Vec<Vec<Value>>, key: &str, value: Option<f64>) {
    if let Some(v) = value {
        rows.push(vec![p(key), json!(v)]);
    }
}

pub(super) fn items_table(caption: &str, rows: Vec<Vec<Value>>) -> Value {
    table(p(caption), &[(p("cmItem"), "text"), (p("cmValue"), "sig6")], rows)
}

/// The vertical lines of a histogram at the limits that are given.
pub(super) fn limit_lines(lsl: Option<f64>, usl: Option<f64>) -> Vec<Value> {
    let mut lines = Vec::new();
    if let Some(l) = lsl {
        lines.push(json!({ "at": l, "name": p("cmLslLine") }));
    }
    if let Some(u) = usl {
        lines.push(json!({ "at": u, "name": p("cmUslLine") }));
    }
    lines
}

pub(super) fn histogram(bins: &Value, title: Value, x_title: Value, lines: Vec<Value>, curve: Option<&Value>) -> Option<Value> {
    let edges = bins["edges"].as_array()?;
    if edges.len() < 2 {
        return None;
    }
    let mut histogram = json!({
        "title": title, "xTitle": x_title, "yTitle": p("cmCount"), "edges": edges, "counts": bins["counts"], "lines": lines,
        "key": p("cmHistogramKey"),
    });
    if let Some(curve) = curve.filter(|c| c.as_array().is_some_and(|c| c.len() > 1)) {
        histogram["curve"] = curve.clone();
    }
    Some(histogram)
}

/// The rows of a set of indices: the spread, each side, the smaller and the parts per million.
pub(super) fn index_rows(sides: &[&Value], keys: [&str; 5]) -> Vec<Vec<Value>> {
    let mut rows = Vec::new();
    for (i, key) in ["spread", "lower", "upper", "k"].iter().enumerate() {
        if sides.iter().any(|s| s[*key].is_number()) {
            let mut row = vec![p(keys[i])];
            row.extend(sides.iter().map(|s| s[*key].clone()));
            rows.push(row);
        }
    }
    let mut row = vec![p(keys[4])];
    row.extend(sides.iter().map(|s| json!((f(s, "below").unwrap_or(0.0) + f(s, "above").unwrap_or(0.0)) * 1e6)));
    rows.push(row);
    rows
}

/// The parts per million observed below, above and outside the limits.
pub(super) fn observed_table(value: &Value, n: f64) -> Value {
    let (below, above) = (f(value, "observedBelow").unwrap_or(0.0), f(value, "observedAbove").unwrap_or(0.0));
    let mut rows = Vec::new();
    if value["lsl"].is_number() {
        rows.push(vec![p("cmBelowLsl"), json!(below), json!(below / n * 1e6)]);
    }
    if value["usl"].is_number() {
        rows.push(vec![p("cmAboveUsl"), json!(above), json!(above / n * 1e6)]);
    }
    rows.push(vec![p("cmOutside"), json!(below + above), json!((below + above) / n * 1e6)]);
    table(p("cmObservedTable"), &[(p("cmItem"), "text"), (p("cmCountHead"), "count"), (p("cmPpmObserved"), "sig6")], rows)
}

pub(super) fn limits_rows(rows: &mut Vec<Vec<Value>>, value: &Value) {
    item(rows, "cmLsl", f(value, "lsl"));
    item(rows, "cmUsl", f(value, "usl"));
}

fn percentile_table(value: &Value) -> Value {
    let q: Vec<Option<f64>> = value["percentiles"].as_array().map(|a| a.iter().map(Value::as_f64).collect()).unwrap_or_default();
    let mut rows = Vec::new();
    for (key, v) in ["cmP00135", "cmP50", "cmP99865"].iter().zip(q) {
        item(&mut rows, key, v);
    }
    items_table("cmPercentileTable", rows)
}

pub(super) fn nonnormal_tables(value: &Value, out: &mut Vec<Value>) {
    let n = f(value, "n").unwrap_or(0.0);
    let dist = value["distribution"].as_str().unwrap_or("lognormal");
    let parameters = &value["parameters"];
    let mut rows = vec![vec![p("cmN"), json!(n)]];
    item(&mut rows, "cmMean", f(value, "mean"));
    item(&mut rows, "cmSd", f(value, "sd"));
    limits_rows(&mut rows, value);
    match dist {
        "lognormal" => {
            item(&mut rows, "cmLogLocation", f(parameters, "location"));
            item(&mut rows, "cmLogScale", f(parameters, "scale"));
        }
        "weibull" | "gamma" => {
            item(&mut rows, "cmShape", f(parameters, "shape"));
            item(&mut rows, "cmScale", f(parameters, "scale"));
        }
        "exponential" => item(&mut rows, "cmExpMean", f(parameters, "scale")),
        _ => {
            item(&mut rows, "cmLocation", f(parameters, "location"));
            item(&mut rows, "cmScale", f(parameters, "scale"));
        }
    }
    item(&mut rows, "cmAd", f(value, "ad"));
    if value["adP"]["bound"].is_null() {
        item(&mut rows, "cmAdP", f(&value["adP"], "value"));
    }
    out.push(items_table("cmFitTable", rows));
    out.push(table(
        p("cmMethodTable"),
        &[(p("cmItem"), "text"), (p("cmValue"), "text")],
        vec![vec![p("cmDistribution"), p(&format!("cmDist_{}", dist.replace('-', "_")))]],
    ));
    fitted_tables(value, out);
}

/// The percentiles of a fitted distribution with the capability they give, by both methods, and the
/// parts outside.
pub(super) fn fitted_tables(value: &Value, out: &mut Vec<Value>) {
    let n = f(value, "n").unwrap_or(0.0);
    out.push(percentile_table(value));
    let mut rows = Vec::new();
    for (key, name) in [("pp", "cmPp"), ("ppl", "cmPpl"), ("ppu", "cmPpu"), ("ppk", "cmPpk")] {
        item(&mut rows, name, f(value, key));
    }
    out.push(items_table("cmPercentileIndices", rows));
    let mut rows = Vec::new();
    for (key, name) in [("zl", "cmZLsl"), ("zu", "cmZUsl"), ("zk", "cmPpkZ"), ("zbench", "cmZBench")] {
        item(&mut rows, name, f(value, key));
    }
    if !rows.is_empty() {
        out.push(items_table("cmZIndices", rows));
    }
    let (below, above) = (f(value, "below"), f(value, "above"));
    let mut rows = Vec::new();
    if let Some(b) = below {
        rows.push(vec![p("cmBelowLsl"), json!(f(value, "observedBelow").unwrap_or(0.0) / n * 1e6), json!(b * 1e6)]);
    }
    if let Some(a) = above {
        rows.push(vec![p("cmAboveUsl"), json!(f(value, "observedAbove").unwrap_or(0.0) / n * 1e6), json!(a * 1e6)]);
    }
    let observed = f(value, "observedBelow").unwrap_or(0.0) + f(value, "observedAbove").unwrap_or(0.0);
    rows.push(vec![p("cmOutside"), json!(observed / n * 1e6), json!((below.unwrap_or(0.0) + above.unwrap_or(0.0)) * 1e6)]);
    out.push(table(p("cmPerformance"), &[(p("cmItem"), "text"), (p("cmPpmObserved"), "sig6"), (p("cmPpmExpected"), "sig6")], rows));
}

pub(super) fn nonparametric_tables(value: &Value, out: &mut Vec<Value>, meta: &Value) {
    let n = f(value, "n").unwrap_or(0.0);
    let mut rows = vec![vec![p("cmN"), json!(n)]];
    item(&mut rows, "cmMean", f(value, "mean"));
    item(&mut rows, "cmSd", f(value, "sd"));
    limits_rows(&mut rows, value);
    out.push(items_table("cmSummary", rows));
    out.push(percentile_table(value));
    let normal = &value["normal"];
    let mut rows = Vec::new();
    for (key, name) in [("pp", "cmPp"), ("ppl", "cmPpl"), ("ppu", "cmPpu"), ("ppk", "cmPpk")] {
        if value[key].is_number() {
            rows.push(vec![p(name), value[key].clone(), normal[key].clone()]);
        }
    }
    out.push(table(p("cmIndices"), &[(p("cmIndex"), "text"), (p("cmFromPercentiles"), "sig6"), (p("cmIfNormal"), "sig6")], rows));
    out.push(observed_table(value, n));
    out.push(items_table(
        "cmBoundTable",
        vec![vec![
            m("cmBoundPpm", &[("level", json!({ "f": "percent", "v": meta["confidence"] }))]),
            json!(f(value, "bound").unwrap_or(f64::NAN) * 1e6),
        ]],
    ));
}

pub(super) fn box_cox_tables(value: &Value, out: &mut Vec<Value>) {
    let mut rows = Vec::new();
    item(&mut rows, "cmLambdaHat", f(value, "lambda"));
    item(&mut rows, "cmLambdaLower", f(value, "lower"));
    item(&mut rows, "cmLambdaUpper", f(value, "upper"));
    item(&mut rows, "cmLambdaUsed", f(value, "used"));
    out.push(items_table("cmLambdaTable", rows));
    let mut rows = vec![vec![p("cmN"), value["n"].clone()]];
    item(&mut rows, "cmTMean", f(value, "mean"));
    item(&mut rows, "cmTSd", f(value, "sd"));
    item(&mut rows, "cmTLsl", f(value, "tl"));
    item(&mut rows, "cmTUsl", f(value, "tu"));
    item(&mut rows, "cmAd", f(value, "ad"));
    if value["adP"]["bound"].is_null() {
        item(&mut rows, "cmAdP", f(&value["adP"], "value"));
    }
    out.push(items_table("cmTransformedTable", rows));
    if value["lsl"].is_number() || value["usl"].is_number() {
        let sides = json!({ "spread": value["pp"], "lower": value["ppl"], "upper": value["ppu"], "k": value["ppk"], "below": value["below"], "above": value["above"] });
        out.push(table(
            p("cmIndices"),
            &[(p("cmIndex"), "text"), (p("cmValue"), "sig6")],
            index_rows(&[&sides], ["cmPp", "cmPpl", "cmPpu", "cmPpk", "cmPpmExpectedRow"]),
        ));
    }
}

const SPREAD_KEYS: [&str; 5] = ["cmSpreadRow", "cmLowerRow", "cmUpperRow", "cmKRow", "cmPpmExpectedRow"];

fn between_within_tables(value: &Value, out: &mut Vec<Value>) {
    let mut rows = vec![vec![p("cmN"), value["n"].clone()], vec![p("cmSubgroups"), value["subgroups"].clone()]];
    item(&mut rows, "cmMean", f(value, "mean"));
    limits_rows(&mut rows, value);
    item(&mut rows, "cmSdWithin", f(value, "within"));
    item(&mut rows, "cmSdOfMeans", f(value, "means"));
    item(&mut rows, "cmSdBetween", f(value, "between"));
    item(&mut rows, "cmSdBw", f(value, "bw"));
    item(&mut rows, "cmSdOverall", f(value, "overall"));
    out.push(items_table("cmSpreads", rows));
    out.push(table(
        p("cmIndices"),
        &[(p("cmIndex"), "text"), (p("cmBwHead"), "sig6"), (p("cmOverallHead"), "sig6"), (p("cmWithinHead"), "sig6")],
        index_rows(&[&value["b"], &value["o"], &value["w"]], SPREAD_KEYS),
    ));
    out.push(observed_table(value, f(value, "n").unwrap_or(0.0)));
}

fn batch_tables(value: &Value, out: &mut Vec<Value>, meta: &Value) {
    let count = f(value, "n").unwrap_or(0.0);
    let k = value["batches"].as_array().map_or(0, Vec::len) as f64;
    let rows = vec![
        vec![p("cmBetweenBatches"), json!(k - 1.0), value["ssb"].clone(), value["msb"].clone(), value["f"].clone(), value["p"].clone()],
        vec![p("cmWithinBatches"), json!(count - k), value["ssw"].clone(), value["msw"].clone(), Value::Null, Value::Null],
        vec![
            p("cmTotalRow"),
            json!(count - 1.0),
            json!(f(value, "ssb").unwrap_or(0.0) + f(value, "ssw").unwrap_or(0.0)),
            Value::Null,
            Value::Null,
            Value::Null,
        ],
    ];
    out.push(table(
        p("cmAnovaTable"),
        &[(p("cmSource"), "text"), (p("cmDf"), "count"), (p("cmSs"), "sig6"), (p("cmMs"), "sig6"), (p("cmF"), "sig6"), (p("cmP"), "sig6")],
        rows,
    ));
    let mut rows = vec![vec![p("cmN"), json!(count)], vec![p("cmBatches"), json!(k)]];
    item(&mut rows, "cmMean", f(value, "mean"));
    limits_rows(&mut rows, value);
    item(&mut rows, "cmSdWithin", f(value, "within"));
    item(&mut rows, "cmSdBetween", f(value, "between"));
    item(&mut rows, "cmSdTotal", f(value, "total"));
    item(&mut rows, "cmN0", f(value, "n0"));
    out.push(items_table("cmSpreads", rows));
    out.push(table(
        p("cmIndices"),
        &[(p("cmIndex"), "text"), (p("cmWithinBatchHead"), "sig6"), (p("cmTotalHead"), "sig6")],
        index_rows(&[&value["w"], &value["t"]], SPREAD_KEYS),
    ));
    let labels = meta["labels"].as_array().cloned().unwrap_or_default();
    let rows: Vec<Vec<Value>> = value["batches"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, b)| {
            vec![
                labels.get(i).cloned().unwrap_or_else(|| json!((i + 1).to_string())),
                b["n"].clone(),
                b["mean"].clone(),
                b["sd"].clone(),
                b["k"].clone(),
                json!(f(b, "out").unwrap_or(0.0) * 1e6),
            ]
        })
        .collect();
    out.push(table(
        p("cmBatchTable"),
        &[
            (p("cmBatch"), "text"),
            (p("cmN"), "count"),
            (p("cmMean"), "sig6"),
            (p("cmSd"), "sig6"),
            (p("cmKRow"), "sig6"),
            (p("cmPpmExpectedRow"), "sig6"),
        ],
        rows,
    ));
}

fn rate_tables(value: &Value, out: &mut Vec<Value>, meta: &Value, binomial: bool) {
    let level = json!({ "f": "percent", "v": meta["confidence"] });
    let head = [
        (p("cmItem"), "text"),
        (p("cmEstimate"), "sig6"),
        (m("cmLowerCi", &[("level", level.clone())]), "sig6"),
        (m("cmUpperCi", &[("level", level)]), "sig6"),
    ];
    if binomial {
        out.push(items_table(
            "cmCounts",
            vec![
                vec![p("cmDefectives"), value["defectives"].clone()],
                vec![p("cmItems"), value["total"].clone()],
                vec![p("cmSamples"), value["samples"].clone()],
            ],
        ));
        let (pv, lo, hi) =
            (f(value, "p").unwrap_or(f64::NAN), f(value, "lower").unwrap_or(f64::NAN), f(value, "upper").unwrap_or(f64::NAN));
        out.push(table(
            p("cmEstimates"),
            &head,
            vec![
                vec![p("cmPercentDefective"), json!(pv * 100.0), json!(lo * 100.0), json!(hi * 100.0)],
                vec![p("cmPpmDefective"), json!(pv * 1e6), json!(lo * 1e6), json!(hi * 1e6)],
                vec![p("cmProcessZ"), value["z"].clone(), value["zLower"].clone(), value["zUpper"].clone()],
            ],
        ));
    } else {
        let mut counts = vec![
            vec![p("cmDefects"), value["defects"].clone()],
            vec![p("cmUnits"), value["total"].clone()],
            vec![p("cmSamples"), value["samples"].clone()],
        ];
        if let Some(o) = meta["opportunities"].as_f64() {
            counts.push(vec![p("cmOpportunities"), json!(o)]);
        }
        out.push(items_table("cmCounts", counts));
        let mut rows = vec![
            vec![p("cmDpu"), value["dpu"].clone(), value["lower"].clone(), value["upper"].clone()],
            vec![
                p("cmYield"),
                json!(f(value, "yield").unwrap_or(f64::NAN) * 100.0),
                json!(f(value, "yieldLower").unwrap_or(f64::NAN) * 100.0),
                json!(f(value, "yieldUpper").unwrap_or(f64::NAN) * 100.0),
            ],
        ];
        if value["dpmo"].is_number() {
            rows.push(vec![p("cmDpmo"), value["dpmo"].clone(), value["dpmoLower"].clone(), value["dpmoUpper"].clone()]);
        }
        out.push(table(p("cmEstimates"), &head, rows));
    }
}

fn readings(analysis: &str, value: &Value) -> Vec<Value> {
    let num = |key: &str| json!({ "f": "sig6", "v": value[key] });
    match analysis {
        "nonnormal" | "nonparametric" if value["ppk"].is_number() => vec![m("cmReadPpk", &[("ppk", num("ppk"))])],
        "box-cox" => {
            let mut out = vec![m("cmReadLambda", &[("lambda", num("lambda")), ("used", num("used"))])];
            if value["ppk"].is_number() {
                out.push(m("cmReadPpk", &[("ppk", num("ppk"))]));
            }
            out
        }
        "between-within" => vec![m(
            "cmReadBw",
            &[("cpk", json!({ "f": "sig6", "v": value["b"]["k"] })), ("ppk", json!({ "f": "sig6", "v": value["o"]["k"] }))],
        )],
        "batch" => vec![m(
            "cmReadBatch",
            &[
                ("within", json!({ "f": "sig6", "v": value["w"]["k"] })),
                ("total", json!({ "f": "sig6", "v": value["t"]["k"] })),
                ("p", num("p")),
            ],
        )],
        "binomial" => {
            vec![m("cmReadBinomial", &[("percent", json!({ "f": "sig6", "v": f(value, "p").map(|v| v * 100.0) })), ("z", num("z"))])]
        }
        "poisson" => vec![m("cmReadPoisson", &[("dpu", num("dpu"))])],
        _ => vec![p("cmReadNone")],
    }
}

/// A capability result, from the engine's output and the builder's meta.
pub fn read_capability_more(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let analysis = meta["analysis"].as_str()?.to_owned();
    if value["analysis"].as_str() != Some(analysis.as_str()) {
        return None;
    }
    let name = meta["name"].clone();
    let (lsl, usl) = (f(&value, "lsl"), f(&value, "usl"));
    let mut tables = Vec::new();
    let mut histograms = Vec::new();
    let mut charts = Vec::new();
    let mut curves = Vec::new();
    let labels: Vec<String> = meta["labels"].as_array().into_iter().flatten().filter_map(|l| l.as_str().map(str::to_owned)).collect();
    let x_title = m("cmValueOf", &[("name", name.clone())]);
    match analysis.as_str() {
        "nonnormal" => {
            nonnormal_tables(&value, &mut tables);
            histograms.extend(histogram(
                &value["bins"],
                m("cmHistogramFit", &[("name", name.clone())]),
                x_title,
                limit_lines(lsl, usl),
                Some(&value["curve"]),
            ));
        }
        "nonparametric" => {
            nonparametric_tables(&value, &mut tables, &meta);
            let mut lines = limit_lines(lsl, usl);
            if let Some(q) = value["percentiles"].as_array() {
                lines.push(json!({ "at": q[0], "name": p("cmLowPctLine") }));
                lines.push(json!({ "at": q[2], "name": p("cmHighPctLine") }));
            }
            histograms.extend(histogram(&value["bins"], m("cmHistogram", &[("name", name.clone())]), x_title, lines, None));
        }
        "box-cox" => {
            box_cox_tables(&value, &mut tables);
            let curve = value["curve"].as_array()?;
            let lambda = f(&value, "lambda")?;
            curves.push(json!({
                "title": m("cmProfileTitle", &[("name", name.clone())]),
                "xTitle": p("cmLambdaAxis"),
                "yTitle": p("cmProfileAxis"),
                "series": [{
                    "name": p("cmProfileLine"),
                    "xs": curve.iter().map(|pt| pt[0].clone()).collect::<Vec<_>>(),
                    "ys": curve.iter().map(|pt| pt[1].clone()).collect::<Vec<_>>(),
                }],
                "marks": [[lambda, 0.0]],
                "fitY": true,
                "reference": -1.920_729_410_347_062,
                "referenceName": p("cmProfileCut"),
                "key": p("cmProfileKey"),
            }));
            histograms.extend(histogram(&value["bins"], m("cmHistogram", &[("name", name.clone())]), x_title, limit_lines(lsl, usl), None));
            let (tl, tu) = (f(&value, "tl"), f(&value, "tu"));
            let mut lines = Vec::new();
            if let Some(t) = tl {
                lines.push(json!({ "at": t, "name": p("cmLslLine") }));
            }
            if let Some(t) = tu {
                lines.push(json!({ "at": t, "name": p("cmUslLine") }));
            }
            histograms.extend(histogram(
                &value["transformedBins"],
                m("cmHistogramTransformed", &[("name", name.clone())]),
                p("cmTransformedAxis"),
                lines,
                None,
            ));
        }
        "between-within" => {
            between_within_tables(&value, &mut tables);
            let points: Vec<Value> = value["subgroupMeans"].as_array()?.clone();
            let (center, spread) = (f(&value, "mean")?, f(&value, "means")?);
            let k = points.len();
            charts.push(json!({
                "title": m("cmMeansChart", &[("name", name.clone())]),
                "xTitle": p("cmSubgroup"),
                "yTitle": p("cmSubgroupMean"),
                "labels": labels,
                "points": points,
                "center": center,
                "lower": vec![center - 3.0 * spread; k],
                "upper": vec![center + 3.0 * spread; k],
                "key": p("cmMeansKey"),
                "lines": [p("cmUclLine"), p("cmMeanLine"), p("cmLclLine")],
            }));
            histograms.extend(histogram(&value["bins"], m("cmHistogram", &[("name", name.clone())]), x_title, limit_lines(lsl, usl), None));
        }
        "batch" => {
            batch_tables(&value, &mut tables, &meta);
            let points: Vec<Value> = value["batches"].as_array()?.iter().map(|b| b["mean"].clone()).collect();
            let k = points.len();
            charts.push(json!({
                "title": m("cmBatchChart", &[("name", name.clone())]),
                "xTitle": p("cmBatch"),
                "yTitle": p("cmBatchMean"),
                "labels": labels,
                "points": points,
                "center": f(&value, "mean")?,
                "lower": vec![lsl; k],
                "upper": vec![usl; k],
                "key": p("cmBatchKey"),
                "lines": [p("cmUslLine"), p("cmMeanLine"), p("cmLslLine")],
            }));
        }
        "binomial" | "poisson" => {
            let binomial = analysis == "binomial";
            rate_tables(&value, &mut tables, &meta, binomial);
            let scale = if binomial { 100.0 } else { 1.0 };
            let points: Vec<f64> = value["points"].as_array()?.iter().filter_map(Value::as_f64).map(|v| v * scale).collect();
            let limits = value["limits"].as_array()?;
            let center = f(&value, if binomial { "p" } else { "dpu" })? * scale;
            charts.push(json!({
                "title": m(if binomial { "cmPChart" } else { "cmUChart" }, &[("name", name.clone())]),
                "xTitle": p("cmSample"),
                "yTitle": p(if binomial { "cmPercentAxis" } else { "cmDpuAxis" }),
                "labels": labels,
                "points": points,
                "center": center,
                "lower": limits.iter().map(|l| l[0].as_f64().map(|v| v * scale)).collect::<Vec<_>>(),
                "upper": limits.iter().map(|l| l[1].as_f64().map(|v| v * scale)).collect::<Vec<_>>(),
                "key": p("cmRateKey"),
                "lines": [p("cmUclLine"), p(if binomial { "cmMeanPercentLine" } else { "cmMeanDpuLine" }), p("cmLclLine")],
            }));
            let cumulative: Vec<f64> = value["cumulative"].as_array()?.iter().filter_map(Value::as_f64).map(|v| v * scale).collect();
            curves.push(json!({
                "title": m(if binomial { "cmCumulativeP" } else { "cmCumulativeU" }, &[("name", name.clone())]),
                "xTitle": p("cmSample"),
                "yTitle": p(if binomial { "cmPercentAxis" } else { "cmDpuAxis" }),
                "series": [{
                    "name": p("cmCumulativeLine"),
                    "xs": (1..=cumulative.len()).map(|i| i as f64).collect::<Vec<_>>(),
                    "ys": cumulative,
                }],
                "marks": [],
                "fitY": true,
                "reference": center,
                "referenceName": p(if binomial { "cmMeanPercentLine" } else { "cmMeanDpuLine" }),
                "key": p("cmCumulativeKey"),
            }));
        }
        _ => return None,
    }
    let (plain, details) = crate::views::plain::capability_more::story(&meta, &value);
    let terms: &[(&str, &str)] = match analysis.as_str() {
        "binomial" => &[("cmDefectivesTerm", "glossaryCmDefective"), ("cmProcessZ", "glossaryCmProcessZ")],
        "poisson" => &[("cmDpu", "glossaryCmDpu"), ("cmYield", "glossaryCmYield")],
        "box-cox" => &[("cmLambdaTerm", "glossaryCmLambda")],
        "between-within" => &[("cmSdBetween", "glossaryCmBetween")],
        "batch" => &[("cmSdBetween", "glossaryCmBetweenBatch")],
        "nonparametric" => &[("cmPercentileTerm", "glossaryCmPercentile")],
        _ => &[("cmPercentileTerm", "glossaryCmPercentile"), ("cmZBench", "glossaryCmZBench")],
    };
    let mut result = json!({
        "kind": "test",
        "command": if analysis == "box-cox" { "stat.quality.box-cox".to_owned() } else { format!("stat.quality.capability.{analysis}") },
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "readings": readings(&analysis, &value),
        "glossary": glossary(terms),
    });
    if !histograms.is_empty() {
        result["histograms"] = json!(histograms);
    }
    if !charts.is_empty() {
        result["charts"] = json!(charts);
    }
    if !curves.is_empty() {
        result["curves"] = json!(curves);
    }
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
