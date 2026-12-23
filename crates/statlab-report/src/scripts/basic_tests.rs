//! Stat › Basic Statistics › 1 Proportion, 2 Proportions, 1-Sample Poisson Rate, 2-Sample Poisson
//! Rate, 1 Variance and 2 Variances: the Show-code Python that computes each with SciPy, step for
//! step as the Rust engine does (statlab-engine's `basic_tests.rs`), and the same data for the
//! engine. Data come from columns or as a summary.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::{CellValue, Value as Cell, Worksheet};

use super::descriptive::{data_decimals, finite_or_null, python_values, variable_name};
use super::{Built, PythonScript, fill, json_text, json_texts, py_bool, values_of};

/// A test's settings as the builder takes them: columns by index, or a summary.
#[derive(Clone, Debug, PartialEq)]
pub struct BasicSettings {
    /// The command's name after `stat.basic.`: `one-proportion`, `two-proportions`, `one-poisson`,
    /// `two-poisson`, `one-variance` or `two-variances`.
    pub test: String,
    /// The samples of a 1-sample test.
    pub columns: Vec<usize>,
    /// The two columns of a 2-sample test.
    pub first: Option<usize>,
    pub second: Option<usize>,
    pub summary: Option<Value>,
    /// The value that counts as the event (proportions); none for the default.
    pub event: Option<String>,
    pub hypothesized: Option<f64>,
    pub alternative: String,
    pub level: f64,
    /// `exact`, `wilson`, `agresti-coull` or `normal` (1 Proportion); `exact` or `normal` (1-Sample
    /// Poisson Rate).
    pub method: String,
    /// The pooled estimate (2 Proportions, 2-Sample Poisson Rate).
    pub pooled: bool,
    /// The F test for normal data (2 Variances).
    pub normal: bool,
    /// The length of observation of each count (Poisson rates).
    pub length: f64,
}

fn title(test: &str) -> &'static str {
    match test {
        "one-proportion" => "1 Proportion",
        "two-proportions" => "2 Proportions",
        "one-poisson" => "1-Sample Poisson Rate",
        "two-poisson" => "2-Sample Poisson Rate",
        "one-variance" => "1 Variance",
        _ => "2 Variances",
    }
}

const HEADER: &str = r#"# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import math
import sys
from statistics import NormalDist

import numpy as np
from scipy import optimize, special, stats

nan = float("nan")
TINY = 1e-300  # the smallest level an interval is searched from
TIE = 1e-12  # two probabilities this close, relatively, are a tie
"#;

const HELPERS: &str = r#"

def z_upper(gamma):
    """The z with P(Z > z) = gamma."""
    return -NormalDist().inv_cdf(gamma)


def tail_level():
    """The one-sided level of each end: alpha/2 for a two-sided interval, alpha for a bound."""
    return (1 - level) / 2 if alternative == "not-equal" else 1 - level


def sided(lower, upper):
    """The interval, with None for the end a one-sided alternative does not have."""
    return (None if alternative == "less" else lower), (None if alternative == "greater" else upper)


def normal_p(z):
    """The p-value of a standard normal statistic."""
    if alternative == "less":
        return special.ndtr(z)
    if alternative == "greater":
        return special.ndtr(-z)
    return min(2 * special.ndtr(-abs(z)), 1.0)


def tails_p(below, above):
    """The p-value from the two tails of the statistic's distribution."""
    if alternative == "less":
        return below
    if alternative == "greater":
        return above
    return min(2 * min(below, above), 1.0)


def solve(f, a, b):
    """A root of f between a and b, to the last bit."""
    return optimize.brentq(f, a, b, xtol=TINY, rtol=4 * np.finfo(float).eps, maxiter=500)


def one_sided_pair(alpha_l, alpha_u):
    """The p-value from the one-sided levels at which the interval's lower end (alpha_l) and upper
    end (alpha_u) reach the hypothesized value; on the other side of the estimate each is 1/2."""
    if alternative == "greater":
        return alpha_l if alpha_l < 0.5 or alpha_u == 0.5 else 1 - alpha_u
    if alternative == "less":
        return alpha_u if alpha_u < 0.5 or alpha_l == 0.5 else 1 - alpha_l
    return min(2 * min(alpha_l, alpha_u), 1.0)


def level_reaching(reach, start):
    """The one-sided level in (start, 1/2) where reach, rising with it, reaches 0, solved in its
    logarithm; 0 when reach is above 0 already at start."""
    if reach(start) >= 0:
        return 0.0
    return math.exp(solve(lambda u: reach(math.exp(u)), math.log(start), math.log(0.5)))


def binom_le(k, n, p):
    """P(X <= k) for X binomial(n, p)."""
    return 0.0 if k < 0 else 1.0 if k >= n else stats.binom.cdf(k, n, p)


def binom_ge(k, n, p):
    """P(X >= k)."""
    return 1.0 if k <= 0 else 0.0 if k > n else stats.binom.sf(k - 1, n, p)
"#;

const PROPORTION_COUNTS: &str = r#"

def counted(values):
    """A column's events and trials; a missing value (None) is not a trial."""
    present = [value for value in values if value is not None]
    if len(set(present)) > 2:
        raise ValueError("A sample's column holds more than two different values; each value is either the event or not.")
    if not present:
        raise ValueError("A sample needs at least one trial, and as many events as trials or fewer, in whole numbers.")
    return float(sum(value == event for value in present)), float(len(present))
"#;

const ONE_PROPORTION: &str = r#"

def acceptability(x, n, p):
    """The adjusted (unimodal) Blaker acceptability of p: the observed tail and the other tail's
    less probable outcomes, raised to its largest value on the far side of p."""
    if p > x / n:
        x, p = n - x, 1 - p
    p1 = binom_ge(x, n, p)
    # q1: the largest count below x whose lower tail is no more than the observed upper tail.
    low, high = -1.0, x
    while high - low > 1:
        mid = math.floor((low + high) / 2)
        if binom_le(mid, n, p) <= p1 * (1 + TIE):
            low = mid
        else:
            high = mid
    q1 = low
    lower_tail = binom_le(q1, n, p)
    a = min(p1 + lower_tail, 1.0)
    # At a tie the two tails are equal at p itself, and the value there is already counted.
    if q1 >= 0 and p > 0 and lower_tail < p1:
        star = solve(lambda t: binom_ge(x, n, t) - binom_le(q1, n, t), 0.0, p)
        a = max(a, min(2 * binom_ge(x, n, star), 1.0))
    return a


def blaker_lower(x, n, alpha):
    """The lower end of the adjusted Blaker interval: where the acceptability rises past alpha."""
    if x == 0:
        return 0.0
    low, high = stats.beta.ppf(alpha / 2, x, n - x + 1), x / n
    while True:
        mid = (low + high) / 2
        if mid <= low or mid >= high:
            return mid
        if acceptability(x, n, mid) > alpha:
            high = mid
        else:
            low = mid


def row(x, n):
    phat = x / n
    alpha, gamma = 1 - level, tail_level()
    statistic = p = None
    if method == "exact":
        if alternative == "not-equal":
            # The adjusted Blaker interval and test.
            lower, upper = blaker_lower(x, n, alpha), 1 - blaker_lower(n - x, n, alpha)
            if hypothesized is not None:
                p = acceptability(x, n, hypothesized)
        else:
            # Clopper-Pearson's bound and the exact tail.
            lower = 0.0 if x == 0 else stats.beta.ppf(alpha, x, n - x + 1)
            upper = 1.0 if x == n else stats.beta.ppf(1 - alpha, x + 1, n - x)
            if hypothesized is not None:
                p = binom_ge(x, n, hypothesized) if alternative == "greater" else binom_le(x, n, hypothesized)
    else:
        def ends(z):
            if method == "wilson":
                centre = (phat + z * z / (2 * n)) / (1 + z * z / n)
                half = z * math.sqrt(phat * (1 - phat) / n + z * z / (4 * n * n)) / (1 + z * z / n)
                return centre - half, centre + half
            if method == "agresti-coull":
                nt = n + z * z
                pt = (x + z * z / 2) / nt
                half = z * math.sqrt(pt * (1 - pt) / nt)
                return max(pt - half, 0.0), min(pt + half, 1.0)
            half = z * math.sqrt(phat * (1 - phat) / n)
            return max(phat - half, 0.0), min(phat + half, 1.0)

        lower, upper = ends(z_upper(gamma))
        if x == 0:
            lower = 0.0
        if x == n:
            upper = 1.0
        if hypothesized is not None:
            p0 = hypothesized
            if method == "agresti-coull":
                # The p-value that inverts the interval.
                alpha_l = level_reaching(lambda g: ends(z_upper(g))[0] - p0, TINY) if p0 < phat else 0.5
                alpha_u = level_reaching(lambda g: p0 - ends(z_upper(g))[1], TINY) if p0 > phat else 0.5
                p = one_sided_pair(alpha_l, alpha_u)
            else:
                # The score test.
                statistic = (phat - p0) / math.sqrt(p0 * (1 - p0) / n)
                p = normal_p(statistic)
    lower, upper = sided(lower, upper)
    return {"N": n, "events": x, "proportion": phat, "lower": lower, "upper": upper, "statistic": statistic, "p": p}


result = {"samples": [row(x, n) for x, n in samples]}

for name, r in zip(names, result["samples"]):
    print(f"{name}: {r['events']:.0f} events in {r['N']:.0f} trials, p = {r['proportion']:.6f}, P-value {r['p']}")
"#;

/// Fisher's exact test in Python, which 2 Proportions and Cross tabulation share; it reads the
/// globals `alternative` and `TIE`.
pub(super) const FISHER: &str = r#"

def fisher(x1, n1, x2, n2):
    """Fisher's exact test: the hypergeometric distribution of x1 given the events' total, whose
    two-sided p-value adds the other side of the mode from the first count no more probable than
    x1 (ties counted). Each tail is summed outward until its terms stop mattering."""
    total, events = n1 + n2, x1 + x2
    low, high = max(events - n2, 0.0), min(n1, events)
    q = events / total
    whole = stats.binom.pmf(events, total, q)
    f = lambda k: stats.binom.pmf(k, n1, q) * stats.binom.pmf(events - k, n2, q) / whole
    mode = min(max(math.floor((events + 1) * (n1 + 1) / (total + 2)), low), high)
    if mode > low and f(mode - 1) >= f(mode):
        mode -= 1

    def outward(k, step):
        # The terms from k outward, a block at a time (each block twice the last), until they stop
        # mattering; near 10^10 a tail holds hundreds of thousands of terms, which math.fsum adds
        # exactly, block by block.
        sums, size = [], 64
        while low <= k <= high:
            end = min(k + step * size, high + 1) if step > 0 else max(k + step * size, low - 1)
            terms = f(np.arange(k, end, step, dtype=float))
            sums.append(math.fsum(terms))
            if terms[-1] <= math.fsum(sums) * 1e-18:
                break
            k, size = end, size * 2
        return math.fsum(sums)

    def cdf(k):
        if k < low:
            return 0.0
        return outward(k, -1) if k < mode else max(1.0 - outward(k + 1, 1), 0.0)

    def sf(k):
        if k > high:
            return 0.0
        return outward(k, 1) if k > mode else max(1.0 - outward(k - 1, -1), 0.0)

    if alternative == "less":
        return min(cdf(x1), 1.0)
    if alternative == "greater":
        return min(sf(x1), 1.0)
    bound = f(x1) * (1 + TIE)
    if f(mode) <= bound:
        return 1.0
    inside, outside = mode, (high + 1 if x1 < mode else low - 1)
    while abs(outside - inside) > 1:
        middle = math.floor((inside + outside) / 2)
        if f(middle) <= bound:
            outside = middle
        else:
            inside = middle
    other = sf(outside) if x1 < mode else cdf(outside)
    return min((cdf(x1) if x1 < mode else sf(x1)) + other, 1.0)
"#;

const TWO_PROPORTIONS: &str = r#"

(x1, n1), (x2, n2) = first, second
with np.errstate(divide="ignore", invalid="ignore"):
    p1, p2 = np.float64(x1) / n1, np.float64(x2) / n2
    difference = p1 - p2
    se = np.sqrt(p1 * (1 - p1) / n1 + p2 * (1 - p2) / n2)
    half = z_upper(tail_level()) * se
    lower, upper = sided(difference - half, difference + half)
    if pooled:
        pool = (x1 + x2) / (n1 + n2)
        statistic = difference / np.sqrt(pool * (1 - pool) * (1 / n1 + 1 / n2))
    else:
        statistic = (difference - hypothesized) / se
statistic = statistic if math.isfinite(statistic) else None
result = {
    "first": {"N": n1, "events": x1, "proportion": p1},
    "second": {"N": n2, "events": x2, "proportion": p2},
    "difference": difference, "lower": lower, "upper": upper, "statistic": statistic,
    "p": None if statistic is None else normal_p(statistic),
    "fisher": fisher(x1, n1, x2, n2) if hypothesized == 0 else None,
}

print(f"{names[0]} - {names[1]}: difference {difference:.6f}, Z {statistic}, P-value {result['p']}, Fisher {result['fisher']}")
"#;

const POISSON_COUNTS: &str = r#"

def counted(values):
    """A column's total occurrences and number of counts; nan marks a missing value."""
    data = [value for value in values if not math.isnan(value)]
    if any(value < 0 or value != math.floor(value) for value in data):
        raise ValueError("A Poisson sample's counts are whole numbers, 0 or more.")
    if not data:
        raise ValueError("A sample needs at least one count, and a total of 0 or more, in whole numbers.")
    return float(sum(data)), float(len(data))
"#;

const ONE_POISSON: &str = r#"

def poisson_le(k, mean):
    """P(X <= k) for X Poisson with this mean."""
    return 0.0 if k < 0 else stats.poisson.cdf(k, mean)


def poisson_ge(k, mean):
    """P(X >= k)."""
    return 1.0 if k <= 0 else stats.poisson.sf(k - 1, mean)


def two_sided(s, mean):
    """The exact two-sided p-value: the likelihood ratio G(y) = (y/(e mean))^y e^mean equal on both
    sides; one-sided above e times the mean."""
    e = math.e
    if s == mean:
        return 1.0
    if s > e * mean:
        return poisson_ge(s, mean)
    def log_g(y):
        # mean·((1 + d) ln(1 + d) − d), d = y/mean − 1, by its series near d = 0, where
        # y ln(y/(e mean)) + mean would cancel.
        d = (y - mean) / mean
        if d <= -1:
            return mean
        if abs(d) < 0.1:
            total, power, k = 0.0, d, 1
            while True:
                power *= -d
                k += 1
                term = -power / (k * (k - 1))
                total += term
                if abs(term) <= sys.float_info.epsilon * abs(total) * 0.25:
                    return mean * total
        return mean * ((1 + d) * math.log1p(d) - d)
    target = log_g(s)
    # The other side's first count at most as probable as s, settled on whole counts.
    if s < mean:
        # With no occurrences the root is e·mean itself, the bracket's end, where rounding can
        # leave no change of sign: then the end is the root.
        f = lambda y: log_g(y) - target
        y = math.ceil(solve(f, mean, e * mean) if f(mean) * f(e * mean) < 0 else e * mean)
        if log_g(y - 1) >= target and y - 1 > mean:
            y -= 1
        elif log_g(y) < target:
            y += 1
        p = poisson_le(s, mean) + poisson_ge(y, mean)
    else:
        f = lambda y: target - log_g(y)
        y = math.floor(solve(f, 0.0, mean) if f(0.0) * f(mean) < 0 else 0.0)
        if log_g(y + 1) >= target and y + 1 < mean:
            y += 1
        elif y >= 0 and log_g(y) < target:
            y -= 1
        p = poisson_le(y, mean) + poisson_ge(s, mean)
    return min(p, 1.0)


def row(s, n):
    t = length
    rate = s / (n * t)
    gamma = tail_level()
    if method == "exact":
        # Garwood's interval, from the chi-square distribution.
        lower = 0.0 if s == 0 else stats.chi2.ppf(gamma, 2 * s) / (2 * n * t)
        upper = stats.chi2.ppf(1 - gamma, 2 * s + 2) / (2 * n * t)
    else:
        half = z_upper(gamma) * math.sqrt(rate / (n * t))
        lower, upper = rate - half, rate + half
    statistic = p = None
    if hypothesized is not None:
        mean = n * hypothesized * t
        if method == "exact":
            p = {"greater": poisson_ge, "less": poisson_le}.get(alternative, two_sided)(s, mean)
        else:
            statistic = (rate - hypothesized) / math.sqrt(hypothesized / (n * t))
            p = normal_p(statistic)
    lower, upper = sided(lower, upper)
    return {"N": n, "total": s, "rate": rate, "mean": s / n, "lower": lower, "upper": upper, "statistic": statistic, "p": p}


result = {"samples": [row(s, n) for s, n in samples]}

for name, r in zip(names, result["samples"]):
    print(f"{name}: {r['total']:.0f} occurrences in {r['N']:.0f}, rate {r['rate']:.6g}, P-value {r['p']}")
"#;

const TWO_POISSON: &str = r#"
(s, m), (u, n) = first, second
t = length
with np.errstate(divide="ignore", invalid="ignore"):
    rx, ry = np.float64(s) / (m * t), np.float64(u) / (n * t)
    difference = rx - ry
    se = np.sqrt(rx / (m * t) + ry / (n * t))
    half = z_upper(tail_level()) * se
    lower, upper = sided(difference - half, difference + half)
    if pooled:
        pool = (s + u) / ((m + n) * t)
        statistic = difference / np.sqrt(pool * (1 / (m * t) + 1 / (n * t)))
    else:
        statistic = (difference - hypothesized) / se
statistic = statistic if math.isfinite(statistic) else None
exact = None
if hypothesized == 0:
    # The exact test: the first sample's occurrences given their total are binomial.
    w, q = s + u, m / (m + n)
    below, above = binom_le(s, w, q), binom_ge(s, w, q)
    exact = tails_p(below, above) if alternative != "not-equal" or min(below, above) <= 0.5 else 1.0
result = {
    "first": {"N": m, "total": s, "rate": rx, "mean": s / m},
    "second": {"N": n, "total": u, "rate": ry, "mean": u / n},
    "difference": difference, "lower": lower, "upper": upper, "statistic": statistic,
    "p": None if statistic is None else normal_p(statistic), "exact": exact,
}

print(f"{names[0]} - {names[1]}: difference {difference:.6g}, Z {statistic}, P-value {result['p']}, exact {exact}")
"#;

const VARIANCE_PARTS: &str = r#"

def present(values):
    """A column's values without the missing ones (nan)."""
    return [value for value in values if not math.isnan(value)]


def mean_of(data):
    return math.fsum(data) / len(data)


def variance_of(data):
    if len(data) < 2:
        return math.nan
    mean = mean_of(data)
    return math.fsum((v - mean) * (v - mean) for v in data) / (len(data) - 1)


def unit_shift(values):
    """The power of two k that brings the largest finite value into [1, 2) when it lies outside
    [2**-128, 2**128], where squares and fourth powers would leave the doubles; else 0."""
    largest = max((abs(v) for v in values if math.isfinite(v)), default=0.0)
    if largest == 0 or 2.0 ** -128 <= largest <= 2.0 ** 128:
        return 0
    return -math.floor(math.log2(largest))


def variance_shift(columns, stdevs):
    """The samples are worked in units of 2**-k, k from their deviations from each mean (or the
    standard deviations given), or from the values themselves when that would take one past the
    largest double. Scaling by a power of two is exact, so the results scaled back are those of an
    exponent range wide enough."""
    spreads, values = list(stdevs), []
    for column in columns:
        if column:
            mean = mean_of(column)
            spreads += [v - mean for v in column]
        values += column
    k = unit_shift(spreads)
    if any(not math.isfinite(math.ldexp(v, k)) for v in values):
        k = unit_shift(values)
    return k


def back(value, k):
    """A standard deviation in units of 2**-k back in the data's own (infinite past the largest
    double)."""
    return None if value is None else np.ldexp(value, -k)


def checked(n, variance):
    if not (n >= 2 and n == math.floor(n) and 0 < variance < math.inf):
        raise ValueError("A sample needs at least two values, and a standard deviation above 0.")
    return np.float64(n), np.float64(variance)


def trimmed_mean(data):
    """The mean trimmed of g = n/(2 sqrt(n - 4)) values at each end, with the fraction of the last
    one; the plain mean for 5 values or fewer."""
    n, xs = len(data), sorted(data)
    if n <= 5:
        return mean_of(xs)
    g = n / (2 * math.sqrt(n - 4))
    k = math.floor(g)
    fraction = g - k
    last = n - k - 1
    ends = [(1 - fraction) * xs[k], (1 - fraction) * xs[last]]
    return math.fsum(xs[k + 1:last] + ends) / (n - 2 * g)


def fourth_moment(data):
    """The sum of (v - m)**4 about the trimmed mean m: about its rounded value, corrected once by the
    trimmed mean of the deviations from it, which the rounding leaves."""
    rough = trimmed_mean(data)
    deviations = [v - rough for v in data]
    correction = trimmed_mean(deviations)
    return math.fsum((d - correction) ** 4 for d in deviations)


def bonett(data, sigma0):
    """Bonett's interval for sigma and the p-value of sigma = sigma0, which inverts it; None when n
    is not above z."""
    n = np.float64(len(data))
    s2 = variance_of(data)
    kurtosis = n * fourth_moment(data) / ((n - 1) * s2) ** 2
    se = np.sqrt((kurtosis - (n - 3) / n) / (n - 1))

    def ends(gamma):
        z = z_upper(gamma)
        c = n / (n - z)
        return np.sqrt(c * s2 * np.exp(-c * z * se)), np.sqrt(c * s2 * np.exp(c * z * se))

    gamma = tail_level()
    if n <= z_upper(gamma) or not np.isfinite(se):
        return None
    lower, upper = ends(gamma)
    p = None
    if sigma0 is not None:
        smallest = special.ndtr(-n) * (1 + 1e-9) + TINY
        s = np.sqrt(s2)
        alpha_l = level_reaching(lambda g: ends(g)[0] - sigma0, smallest) if sigma0 < s else 0.5
        alpha_u = level_reaching(lambda g: sigma0 - ends(g)[1], smallest) if sigma0 > s else 0.5
        p = one_sided_pair(alpha_l, alpha_u)
    lower, upper = sided(lower, upper)
    return {"lower": lower, "upper": upper, "p": p}


def chi_square(n, s2, sigma0):
    """The chi-square interval for sigma and the test of sigma = sigma0."""
    df = n - 1
    gamma = tail_level()
    lower = np.sqrt(df * s2 / stats.chi2.ppf(1 - gamma, df))
    upper = np.sqrt(df * s2 / stats.chi2.ppf(gamma, df))
    statistic = p = None
    if sigma0 is not None:
        statistic = df * s2 / (sigma0 * sigma0)
        p = tails_p(stats.chi2.cdf(statistic, df), stats.chi2.sf(statistic, df))
    lower, upper = sided(lower, upper)
    return {"lower": lower, "upper": upper, "statistic": statistic, "df": df, "p": p}
"#;

const ONE_VARIANCE: &str = r#"
rows = []
sigma0 = None if hypothesized is None else math.ldexp(hypothesized, k)
with np.errstate(divide="ignore", invalid="ignore", over="ignore"):
    for data, (n, s2) in samples:
        b = None if data is None else bonett(data, sigma0)
        if b is not None:
            b["lower"], b["upper"] = back(b["lower"], k), back(b["upper"], k)
        c = chi_square(n, s2, sigma0)
        c["lower"], c["upper"] = back(c["lower"], k), back(c["upper"], k)
        rows.append({"N": n, "StDev": np.ldexp(np.sqrt(s2), -k), "Variance": np.ldexp(s2, -2 * k), "bonett": b, "chisquare": c})
result = {"samples": rows}

for name, r in zip(names, rows):
    print(f"{name}: N {r['N']:.0f}, StDev {r['StDev']:.6g}, Bonett {r['bonett']}, chi-square {r['chisquare']}")
"#;

const TWO_VARIANCES: &str = r#"

def median(data):
    xs = sorted(data)
    k = len(xs)
    return xs[k // 2] if k % 2 == 1 else (xs[k // 2 - 1] + xs[k // 2]) / 2


def bonett_root(na, nb, log_ratio, se):
    """The smallest root of Bonett's L(z) = ln(na/nb) + ln((nb - z)/(na - z)) - z*se + log_ratio,
    or None when it has none. With na > nb it is solved in u = ln(nb - z), in which L rises, so a
    root a hair below nb is found."""
    if na < nb:
        L = lambda z: math.log(na / nb) + math.log((nb - z) / (na - z)) - z * se + log_ratio
        high = (na + nb - math.sqrt((na - nb) * (na - nb - 4 / se))) / 2
        if L(high) > 0:
            return None
        low = high - 1
        while L(low) <= 0:
            low = high - 2 * (high - low)
        return solve(lambda z: -L(z), low, high)
    gap, shift = na - nb, math.log(na / nb) + log_ratio
    L = lambda u: shift + u - math.log(gap + math.exp(u)) - (nb - math.exp(u)) * se
    low = high = math.log(nb)
    step = 1.0
    if L(low) > 0:
        while L(low) > 0:
            low -= step
            step *= 2
    else:
        while L(high) <= 0:
            if high >= 709:
                return nb - math.exp(high)
            high = min(high + step, 709.0)
            step *= 2
    return nb - math.exp(solve(L, low, high))


def bonett_two(x1, x2):
    """Bonett's interval and test of the ratio of standard deviations."""
    n1, n2 = np.float64(len(x1)), np.float64(len(x2))
    v1, v2 = variance_of(x1), variance_of(x2)
    q1, q2 = fourth_moment(x1), fourth_moment(x2)
    r1, r2 = (n1 - 3) / n1, (n2 - 3) / n2

    def se(rho):
        kurtosis = (n1 + n2) * (q1 + rho ** 4 * q2) / ((n1 - 1) * v1 + rho * rho * (n2 - 1) * v2) ** 2
        return np.sqrt((kurtosis - r1) / (n1 - 1) + (kurtosis - r2) / (n2 - 1))

    z = z_upper(tail_level())
    lower = upper = None
    if n1 > z and n2 > z:  # Bonett's factor needs more values than z in each sample
        equalizer = n1 / (n1 - z) * (n2 - z) / n2
        centre = np.log(equalizer * v1 / v2)
        middle = centre / 2
        lower = np.exp(solve(lambda r: centre - 2 * r - z * se(np.exp(r)), middle - 50, middle))
        upper = np.exp(solve(lambda r: centre - 2 * r + z * se(np.exp(r)), middle, middle + 50))
    se0 = se(rho0)

    def tail(na, nb, va, vb, rho):
        """The one-sided level at which the interval's end reaches rho: P(Z > z), z the smallest
        root of L (with equal sizes a line, whose root is Bonett's Z)."""
        if na == nb:
            return special.ndtr(-(np.log(va / vb) - np.log(rho * rho)) / se0)
        root = bonett_root(na, nb, np.log(va / vb) - np.log(rho * rho), se0)
        return 0.0 if root is None else special.ndtr(-root)

    alpha_l = tail(n1, n2, v1, v2, rho0)
    alpha_u = tail(n2, n1, v2, v1, 1 / rho0)
    p = {"greater": alpha_l, "less": alpha_u}.get(alternative, min(2 * min(alpha_l, alpha_u), 1.0))
    statistic = df1 = None
    if n1 == n2:
        zz = (np.log(v1 / v2) - np.log(rho0 * rho0)) / se0
        statistic, df1 = (zz * zz, 1.0) if alternative == "not-equal" else (zz, None)
    lower, upper = sided(lower, upper)
    return {"lower": lower, "upper": upper, "statistic": statistic, "df1": df1, "df2": None, "p": p}


def levene(x1, x2):
    """Levene's test on the absolute deviations from the medians (the second's scaled by rho0),
    with its interval for the ratio."""
    n1, n2 = np.float64(len(x1)), np.float64(len(x2))
    e1, e2 = median(x1), median(x2)
    z1 = [abs(v - e1) for v in x1]
    z2 = [abs(v - e2) for v in x2]
    scaled = [rho0 * v for v in z2]
    ma, mb = mean_of(z1), mean_of(scaled)
    df2 = n1 + n2 - 2
    pooled = (variance_of(z1) * (n1 - 1) + variance_of(scaled) * (n2 - 1)) / df2
    t = (ma - mb) / np.sqrt(pooled * (1 / n1 + 1 / n2))
    if alternative == "not-equal":
        statistic, df1, p = t * t, 1.0, stats.f.sf(t * t, 1, df2)
    else:
        statistic, df1, p = t, None, stats.t.sf(t, df2) if alternative == "greater" else stats.t.cdf(t, df2)
    m1, m2 = mean_of(z1), mean_of(z2)
    share = (1 / n1 + 1 / n2) / df2
    w1, w2 = (n1 - 1) * share * variance_of(z1), (n2 - 1) * share * variance_of(z2)
    tq = stats.t.ppf(1 - tail_level(), df2)
    inner = w2 * m1 * m1 + w1 * m2 * m2 - tq * tq * w1 * w2
    root = np.sqrt(inner) if inner >= 0 and (w1 > 0 or w2 > 0) else None
    denominator = m2 * m2 - tq * tq * w2
    lower = (m1 * m2 - tq * root) / denominator if root is not None and tq < m1 / np.sqrt(w1) else None
    upper = (m1 * m2 + tq * root) / denominator if root is not None and tq < m2 / np.sqrt(w2) else None
    lower, upper = sided(lower, upper)
    return {"lower": lower, "upper": upper, "statistic": statistic, "df1": df1, "df2": df2, "p": p}


(d1, (n1, v1)), (d2, (n2, v2)) = first, second
with np.errstate(divide="ignore", invalid="ignore", over="ignore"):
    ratio = np.sqrt(v1 / v2)
    data = (d1, d2) if d1 is not None and d2 is not None and not normal else None

    def summary(n, v, values):
        if values is not None:
            b = bonett(values, None)
            lower, upper = (b["lower"], b["upper"]) if b is not None else (None, None)
        else:
            c = chi_square(n, v, None)
            lower, upper = c["lower"], c["upper"]
        return {"N": n, "StDev": np.ldexp(np.sqrt(v), -k), "Variance": np.ldexp(v, -2 * k), "lower": back(lower, k), "upper": back(upper, k)}

    result = {"first": summary(n1, v1, None if data is None else d1), "second": summary(n2, v2, None if data is None else d2),
              "ratio": ratio, "bonett": None, "levene": None, "f": None}
    if data is not None:
        result["bonett"], result["levene"] = bonett_two(d1, d2), levene(d1, d2)
    else:
        # The F test, for normal data.
        statistic = (v1 / v2) / (rho0 * rho0)
        p = tails_p(stats.f.cdf(statistic, n1 - 1, n2 - 1), stats.f.sf(statistic, n1 - 1, n2 - 1))
        gamma = tail_level()
        lower = ratio / np.sqrt(stats.f.ppf(1 - gamma, n1 - 1, n2 - 1))
        upper = ratio / np.sqrt(stats.f.ppf(gamma, n1 - 1, n2 - 1))
        lower, upper = sided(lower, upper)
        result["f"] = {"lower": lower, "upper": upper, "statistic": statistic, "df1": n1 - 1, "df2": n2 - 1, "p": p}

print(f"{names[0]} / {names[1]}: ratio of standard deviations {ratio:.6g}, Bonett {result['bonett']}, Levene {result['levene']}, F {result['f']}")
"#;

/// A number as Python reads it back exactly, or None.
fn py_number(value: Option<f64>) -> String {
    value.filter(|v| v.is_finite()).map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// A summary's field, or nan.
fn field(summary: &Value, key: &str) -> f64 {
    summary.get(key).and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// A cell as a label of a category: a number in its shortest form, a text trimmed; none for a
/// missing value or an empty text.
pub(crate) fn label(cell: &CellValue) -> Option<String> {
    match cell {
        Some(Cell::Number(x)) if x.is_finite() => Some(js::number_to_string(*x)),
        Some(Cell::Text(text)) => Some(js::trim(text).to_owned()).filter(|text| !text.is_empty()),
        _ => None,
    }
}

/// The event by default: the largest number if every value is one, else the last text in order.
pub(crate) fn default_event<'a>(labels: impl Iterator<Item = &'a Option<String>> + Clone) -> Option<String> {
    let present: Vec<&String> = labels.flatten().collect();
    if !present.is_empty() && present.iter().all(|text| js::number(text).is_finite()) {
        present.into_iter().max_by(|a, b| js::number(a).total_cmp(&js::number(b))).cloned()
    } else {
        present.into_iter().max().cloned()
    }
}

/// A list of labels as Python's literal, ten to a line.
fn python_labels(labels: &[Option<String>]) -> String {
    labels
        .chunks(10)
        .map(|chunk| {
            let items: Vec<String> = chunk.iter().map(|label| label.as_deref().map_or_else(|| "None".to_owned(), json_text)).collect();
            format!("        {},", items.join(", "))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A column's values for the engine: finite numbers or null.
pub(super) fn engine_values(values: &[CellValue]) -> Vec<Value> {
    values.iter().map(finite_or_null).collect()
}

/// The columns or summaries of a test: the names, the Python's data lines, the engine's samples
/// (as each test takes them) and the columns used.
struct Samples {
    names: Vec<Option<String>>,
    python: String,
    engine: Vec<Value>,
    used: Vec<usize>,
}

/// The columns a test reads: a 1-sample test's list, or a 2-sample test's two.
fn columns_of(settings: &BasicSettings) -> Vec<usize> {
    if settings.test.starts_with("one-") { settings.columns.clone() } else { settings.first.into_iter().chain(settings.second).collect() }
}

/// A summary's samples: a 1-sample test's one, or a 2-sample test's `first` and `second`.
fn summaries(settings: &BasicSettings) -> Vec<Value> {
    match &settings.summary {
        Some(summary) if settings.test.starts_with("one-") => vec![summary.clone()],
        Some(summary) => vec![summary["first"].clone(), summary["second"].clone()],
        None => Vec::new(),
    }
}

/// The Python's list of samples, or a 2-sample test's `first` and `second`.
fn python_samples(settings: &BasicSettings, items: &[String]) -> String {
    if settings.test.starts_with("one-") {
        format!("samples = [\n{}\n]\n", items.iter().map(|item| format!("    {item},")).collect::<Vec<_>>().join("\n"))
    } else {
        format!("first = {}\nsecond = {}\n", items[0], items[1])
    }
}

fn proportion_samples(worksheet: &Worksheet, settings: &BasicSettings) -> (Samples, Option<String>) {
    let summaries = summaries(settings);
    if !summaries.is_empty() {
        let items: Vec<String> = summaries
            .iter()
            .map(|summary| {
                format!("({}, {})", js::number_to_string(field(summary, "events")), js::number_to_string(field(summary, "trials")))
            })
            .collect();
        let python = format!("\n# Each sample's events and trials, as summarized.\n{}", python_samples(settings, &items));
        let engine =
            summaries.iter().map(|summary| json!({ "events": field(summary, "events"), "trials": field(summary, "trials") })).collect();
        return (Samples { names: vec![None; summaries.len()], python, engine, used: Vec::new() }, None);
    }
    let used = columns_of(settings);
    let labels: Vec<Vec<Option<String>>> = used.iter().map(|&column| values_of(worksheet, column).iter().map(label).collect()).collect();
    let event = settings.event.clone().filter(|event| !event.is_empty()).or_else(|| default_event(labels.iter().flatten()));
    let event_text = event.clone().unwrap_or_default();
    let names: Vec<String> = used.iter().map(|&column| variable_name(worksheet, column)).collect();
    let items: Vec<String> = labels.iter().map(|labels| format!("counted([\n{}\n    ])", python_labels(labels))).collect();
    let python = format!(
        "\n# The value that is the event; every other value is not.\nevent = {}\n{PROPORTION_COUNTS}\n# Each sample's events and trials, from its column (None marks a missing value).\nnames = {}\n{}",
        json_text(&event_text),
        json_texts(&names),
        python_samples(settings, &items)
    );
    let engine = labels
        .iter()
        .map(|labels| json!({ "values": labels.iter().map(|label| label.as_ref().map_or(Value::Null, |text| json!(text))).collect::<Vec<_>>(), "event": event_text }))
        .collect();
    (Samples { names: names.into_iter().map(Some).collect(), python, engine, used }, event)
}

fn poisson_samples(worksheet: &Worksheet, settings: &BasicSettings) -> Samples {
    let summaries = summaries(settings);
    if !summaries.is_empty() {
        let items: Vec<String> = summaries
            .iter()
            .map(|summary| format!("({}, {})", js::number_to_string(field(summary, "total")), js::number_to_string(field(summary, "n"))))
            .collect();
        let python =
            format!("\n# Each sample's total occurrences and number of counts, as summarized.\n{}", python_samples(settings, &items));
        let engine = summaries.iter().map(|summary| json!({ "total": field(summary, "total"), "n": field(summary, "n") })).collect();
        return Samples { names: vec![None; summaries.len()], python, engine, used: Vec::new() };
    }
    let used = columns_of(settings);
    let names: Vec<String> = used.iter().map(|&column| variable_name(worksheet, column)).collect();
    let items: Vec<String> =
        used.iter().map(|&column| format!("counted([\n{}\n    ])", python_values(values_of(worksheet, column)))).collect();
    let python = format!(
        "{POISSON_COUNTS}\n# Each sample's total occurrences and number of counts, from its column (nan marks a missing value).\nnames = {}\n{}",
        json_texts(&names),
        python_samples(settings, &items)
    );
    let engine = used.iter().map(|&column| json!({ "values": engine_values(values_of(worksheet, column)) })).collect();
    Samples { names: names.into_iter().map(Some).collect(), python, engine, used }
}

fn variance_samples(worksheet: &Worksheet, settings: &BasicSettings) -> Samples {
    let summaries = summaries(settings);
    if !summaries.is_empty() {
        let items: Vec<String> = summaries
            .iter()
            .map(|summary| {
                let (n, stdev) = (js::number_to_string(field(summary, "n")), js::number_to_string(field(summary, "stdev")));
                format!("(None, checked({n}, math.ldexp({stdev}, k) * math.ldexp({stdev}, k)))")
            })
            .collect();
        let stdevs: Vec<String> = summaries.iter().map(|summary| js::number_to_string(field(summary, "stdev"))).collect();
        let python = format!(
            "\n# Worked in units of 2**-k (see variance_shift), scaled back at the end.\nk = variance_shift([], [{}])\n# Each sample's values (None for summarized data), its size and its variance, as summarized.\n{}",
            stdevs.join(", "),
            python_samples(settings, &items)
        );
        let engine = summaries.iter().map(|summary| json!({ "n": field(summary, "n"), "stdev": field(summary, "stdev") })).collect();
        return Samples { names: vec![None; summaries.len()], python, engine, used: Vec::new() };
    }
    let used = columns_of(settings);
    let names: Vec<String> = used.iter().map(|&column| variable_name(worksheet, column)).collect();
    let items: Vec<String> =
        (0..used.len()).map(|index| format!("(data[{index}], checked(len(data[{index}]), variance_of(data[{index}])))")).collect();
    let columns: Vec<String> =
        used.iter().map(|&column| format!("    present([\n{}\n    ]),", python_values(values_of(worksheet, column)))).collect();
    let python = format!(
        "\n# Each column's values (nan marks a missing value), worked in units of 2**-k (see variance_shift)\n# and scaled back at the end, then each sample's values, size and variance.\nnames = {}\ndata = [\n{}\n]\nk = variance_shift(data, [])\ndata = [[math.ldexp(v, k) for v in column] for column in data]\n{}",
        json_texts(&names),
        columns.join("\n"),
        python_samples(settings, &items)
    );
    let engine = used.iter().map(|&column| json!({ "values": engine_values(values_of(worksheet, column)) })).collect();
    Samples { names: names.into_iter().map(Some).collect(), python, engine, used }
}

/// A 2-sample test's hypothesized value: a difference, 0 by default, or a ratio, 1 by default.
fn two_sample_hypothesis(settings: &BasicSettings) -> f64 {
    settings.hypothesized.unwrap_or(if settings.test == "two-variances" { 1.0 } else { 0.0 })
}

/// The run of a test: its Python, its meta and the engine's input.
pub fn basic_test_script(worksheet: &Worksheet, settings: &BasicSettings) -> Built {
    let test = settings.test.as_str();
    let one = test.starts_with("one-");
    let mut code = fill(HEADER, &[("title", title(test))]);
    let (samples, event) = match test {
        "one-proportion" | "two-proportions" => proportion_samples(worksheet, settings),
        "one-poisson" | "two-poisson" => (poisson_samples(worksheet, settings), None),
        _ => (variance_samples(worksheet, settings), None),
    };
    // The settings first, then the helpers and the data, which the helpers read.
    let hypothesis = match test {
        "one-proportion" => "hypothesized proportion (None for no test)",
        "two-proportions" => "hypothesized difference of the proportions",
        "one-poisson" => "hypothesized rate (None for no test)",
        "two-poisson" => "hypothesized difference of the rates",
        "one-variance" => "hypothesized standard deviation (None for no test)",
        _ => "hypothesized ratio of the standard deviations",
    };
    let hypothesized = if one { py_number(settings.hypothesized) } else { js::number_to_string(two_sample_hypothesis(settings)) };
    code.push_str(&format!(
        "\n# The {hypothesis}, the alternative (\"not-equal\", \"less\" or \"greater\") and the\n# confidence level.\n{} = {hypothesized}\nalternative = \"{}\"\nlevel = {}\n",
        if test == "two-variances" { "rho0" } else { "hypothesized" },
        settings.alternative,
        js::number_to_string(settings.level)
    ));
    match test {
        "one-proportion" => code.push_str(&format!(
            "# The method: \"exact\", \"wilson\", \"agresti-coull\" or \"normal\" (Wald's interval and the score test).\nmethod = \"{}\"\n",
            settings.method
        )),
        "two-proportions" | "two-poisson" => {
            code.push_str(&format!("# Whether the test uses the pooled estimate.\npooled = {}\n", py_bool(settings.pooled)))
        }
        "two-variances" => code.push_str(&format!(
            "# Whether to use the F test for normal data.\nnormal = {}\n",
            py_bool(settings.normal || settings.summary.is_some())
        )),
        _ => {}
    }
    if test == "one-poisson" {
        code.push_str(&format!("# The method: \"exact\" or \"normal\".\nmethod = \"{}\"\n", settings.method));
    }
    if test.ends_with("poisson") {
        code.push_str(&format!(
            "# The length of observation (time, area, items) of each count.\nlength = {}\n",
            js::number_to_string(settings.length)
        ));
    }
    code.push_str(HELPERS);
    if test.contains("variance") {
        code.push_str(VARIANCE_PARTS);
    }
    code.push_str(&samples.python);
    if samples.names.iter().all(Option::is_none) {
        let names: Vec<String> = if one { vec!["Sample".to_owned()] } else { vec!["Sample 1".to_owned(), "Sample 2".to_owned()] };
        code.push_str(&format!("names = {}\n", json_texts(&names)));
    }
    if test == "two-proportions" {
        code.push_str(FISHER);
    }
    code.push_str(match test {
        "one-proportion" => ONE_PROPORTION,
        "two-proportions" => TWO_PROPORTIONS,
        "one-poisson" => ONE_POISSON,
        "two-poisson" => TWO_POISSON,
        "one-variance" => ONE_VARIANCE,
        _ => TWO_VARIANCES,
    });
    let shared = |mut input: Value| {
        input["alternative"] = json!(settings.alternative);
        input["level"] = json!(settings.level);
        input
    };
    let two = |samples: &[Value]| (samples.first().cloned().unwrap_or(Value::Null), samples.get(1).cloned().unwrap_or(Value::Null));
    let (first, second) = two(&samples.engine);
    let input = shared(match test {
        "one-proportion" => json!({ "samples": samples.engine, "hypothesized": settings.hypothesized, "method": settings.method }),
        "two-proportions" => {
            json!({ "first": first, "second": second, "hypothesized": two_sample_hypothesis(settings), "pooled": settings.pooled })
        }
        "one-poisson" => {
            json!({ "samples": samples.engine, "length": settings.length, "hypothesized": settings.hypothesized, "method": settings.method })
        }
        "two-poisson" => {
            json!({ "first": first, "second": second, "length": settings.length, "hypothesized": two_sample_hypothesis(settings), "pooled": settings.pooled })
        }
        "one-variance" => json!({ "samples": samples.engine, "hypothesized": settings.hypothesized }),
        _ => {
            json!({ "first": first, "second": second, "hypothesized": two_sample_hypothesis(settings), "normal": settings.normal || settings.summary.is_some() })
        }
    });
    let decimals = match &settings.summary {
        Some(_) if test.contains("variance") => {
            let cells: Vec<CellValue> = summaries(settings).iter().map(|summary| Some(Cell::Number(field(summary, "stdev")))).collect();
            data_decimals(cells.iter())
        }
        _ if test.contains("variance") => data_decimals(samples.used.iter().flat_map(|&column| values_of(worksheet, column).iter())),
        _ => 0,
    };
    let meta = json!({
        "test": test,
        "names": samples.names,
        "summarized": settings.summary.is_some(),
        "decimals": decimals,
        "hypothesized": settings.hypothesized,
        "alternative": settings.alternative,
        "level": settings.level,
        "method": settings.method,
        "pooled": settings.pooled,
        "normal": settings.normal || (test == "two-variances" && settings.summary.is_some()),
        "length": settings.length,
        "event": event,
    });
    Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input }
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A message: a text by its key with its values.
pub(super) fn m(key: &str, values: &[(&str, Value)]) -> Value {
    let values: serde_json::Map<String, Value> = values.iter().map(|(name, value)| ((*name).to_owned(), value.clone())).collect();
    json!({ "key": key, "values": values })
}

/// A message with no values.
pub(super) fn p(key: &str) -> Value {
    m(key, &[])
}

/// A number with its format.
pub(super) fn num(format: &str, value: &Value) -> Value {
    json!({ "f": format, "v": value })
}

/// A table from its caption, its columns (heading and format) and its rows.
pub(super) fn table(caption: Value, columns: &[(Value, &str)], rows: Vec<Vec<Value>>) -> Value {
    json!({
        "caption": caption,
        "head": columns.iter().map(|(head, _)| head.clone()).collect::<Vec<_>>(),
        "titles": columns.iter().map(|_| Value::Null).collect::<Vec<_>>(),
        "formats": columns.iter().map(|(_, format)| *format).collect::<Vec<_>>(),
        "rows": rows,
    })
}

/// What every reading of a test needs from the meta.
pub(super) struct Reading<'a> {
    pub(super) meta: &'a Value,
    pub(super) alternative: &'a str,
    pub(super) level: f64,
}

impl Reading<'_> {
    /// The heading of an interval's column: its level and parameter, and the method if given.
    pub(super) fn interval_head(&self, symbol: &str, method: Option<Value>) -> Value {
        let key = match (self.alternative, method.is_some()) {
            ("less", false) => "testUpperBound",
            ("greater", false) => "testLowerBound",
            (_, false) => "testCi",
            ("less", true) => "testUpperUsing",
            ("greater", true) => "testLowerUsing",
            (_, true) => "testCiUsing",
        };
        let mut values = vec![("level", num("percent", &json!(self.level))), ("symbol", json!(symbol))];
        if let Some(method) = method {
            values.push(("method", method));
        }
        m(key, &values)
    }

    /// The name of sample `index` of `count`: its column's, or Sample (1, 2) for summarized data.
    pub(super) fn name(&self, index: usize, count: usize) -> Value {
        match self.meta["names"].get(index) {
            Some(Value::String(name)) => json!(name),
            _ if count == 1 => p("testSample"),
            _ => m("testSampleNumber", &[("k", json!((index + 1).to_string()))]),
        }
    }

    fn op(&self) -> &'static str {
        match self.alternative {
            "less" => "<",
            "greater" => ">",
            _ => "≠",
        }
    }

    pub(super) fn alpha(&self) -> Value {
        json!(js::number(&js::to_precision(1.0 - self.level, 12)))
    }

    fn hypotheses(&self, symbol: &str, h: f64) -> Value {
        m("testHypotheses", &[("symbol", json!(symbol)), ("h", num("number", &json!(h))), ("op", json!(self.op()))])
    }

    /// The interval's reading for a sample or a difference.
    pub(super) fn interval(&self, name: Value, symbol: &str, lower: &Value, upper: &Value, format: &str) -> Value {
        let level = num("percent", &json!(self.level));
        let (symbol, lower_value, upper_value) = (json!(symbol), num(format, lower), num(format, upper));
        match (lower.is_null(), upper.is_null()) {
            (false, false) => {
                m("testInterval", &[("name", name), ("level", level), ("symbol", symbol), ("lower", lower_value), ("upper", upper_value)])
            }
            (true, false) => m("testAtMost", &[("name", name), ("level", level), ("symbol", symbol), ("upper", upper_value)]),
            (false, true) => m("testAtLeast", &[("name", name), ("level", level), ("symbol", symbol), ("lower", lower_value)]),
            (true, true) => m("testNoInterval", &[("name", name)]),
        }
    }

    /// The p-value's reading, by method or sample; `doubt` notes a p-value at or above α.
    pub(super) fn evidence(&self, method: Value, value: &Value, symbol: &str, h: f64, doubt: &mut bool) -> Value {
        let Some(pv) = value.as_f64() else { return p("testNoP") };
        let below = pv < crate::views::plain::alpha_of(self.level);
        *doubt |= !below;
        m(
            if below { "testMethodEvidence" } else { "testMethodNoEvidence" },
            &[
                ("method", method),
                ("p", num(&format!("sig{}", crate::views::p_digits(pv, 1.0 - self.level)), value)),
                ("alpha", num("number", &self.alpha())),
                ("symbol", json!(symbol)),
                ("op", json!(self.op())),
                ("h", num("number", &json!(h))),
            ],
        )
    }

    /// The closing reminder when some p-value gave no evidence against a two-sided H₀.
    fn shown(&self, doubt: bool, symbol: &str, h: f64) -> Option<Value> {
        (doubt && self.alternative == "not-equal")
            .then(|| m("testNotEqualShown", &[("symbol", json!(symbol)), ("h", num("number", &json!(h)))]))
    }
}

pub(super) fn glossary(pairs: &[(&str, &str)]) -> Vec<Value> {
    pairs.iter().map(|(term, text)| json!([p(term), p(text)])).collect()
}

/// A 1 Proportion, 2 Proportions, 1- or 2-Sample Poisson Rate, 1 or 2 Variances result, from the
/// engine's output and the builder's meta: tables of typed cells and readings as messages.
pub fn read_basic_test(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    if !value.is_object() {
        return None;
    }
    let test = meta["test"].as_str()?;
    let reading = Reading { meta: &meta, alternative: meta["alternative"].as_str()?, level: meta["level"].as_f64()? };
    let hypothesized = meta["hypothesized"].as_f64();
    let summarized = meta["summarized"].as_bool().unwrap_or(false);
    let (mut tables, mut readings, mut terms) = (Vec::new(), Vec::new(), Vec::new());
    let mut doubt = false;
    let interval = |row: &Value| json!([row["lower"], row["upper"]]);
    match test {
        "one-proportion" | "one-poisson" => {
            let proportion = test == "one-proportion";
            let samples = value["samples"].as_array()?;
            let count = meta["names"].as_array()?.len();
            if samples.len() != count {
                return None;
            }
            let method = meta["method"].as_str()?;
            let z = matches!(method, "wilson" | "normal");
            let (symbol, format) = if proportion { ("p", "fixed6") } else { ("λ", "sig6") };
            let head = reading.interval_head(symbol, None);
            let rows = samples
                .iter()
                .enumerate()
                .map(|(index, row)| {
                    let mut cells = vec![reading.name(index, count), row["N"].clone()];
                    if proportion {
                        cells.extend([row["events"].clone(), row["proportion"].clone()]);
                    } else {
                        cells.extend([row["total"].clone(), row["mean"].clone(), row["rate"].clone()]);
                    }
                    cells.push(interval(row));
                    cells
                })
                .collect();
            let columns: Vec<(Value, &str)> = if proportion {
                vec![
                    (p("testSample"), "text"),
                    (p("testN"), "count"),
                    (p("testEvents"), "count"),
                    (p("testSampleP"), format),
                    (head, "interval:fixed6"),
                ]
            } else {
                vec![
                    (p("testSample"), "text"),
                    (p("testN"), "count"),
                    (p("testTotal"), "count"),
                    (p("testMeanOccurrences"), format),
                    (p("testRate"), format),
                    (head, "interval:sig6"),
                ]
            };
            tables.push(table(p("testStatistics"), &columns, rows));
            readings.push(p(match (test, method, reading.alternative) {
                ("one-proportion", "exact", "not-equal") => "testExactBlaker",
                ("one-proportion", "exact", _) => "testExactClopper",
                ("one-proportion", "wilson", _) => "testWilsonMethod",
                ("one-proportion", "agresti-coull", _) => "testAgrestiMethod",
                ("one-proportion", _, _) => "testNormalMethod",
                (_, "exact", _) => "testRateExactMethod",
                _ => "testRateNormalMethod",
            }));
            if proportion {
                if let Some(event) = meta["event"].as_str().filter(|_| !summarized) {
                    readings.push(m("testEventIs", &[("event", json!(event))]));
                }
                if method == "normal"
                    && samples.iter().any(|row| {
                        let (x, n) = (row["events"].as_f64().unwrap_or(0.0), row["N"].as_f64().unwrap_or(0.0));
                        x < 5.0 || n - x < 5.0
                    })
                {
                    readings.push(p("testNormalSmall"));
                }
            } else if let Some(length) = meta["length"].as_f64().filter(|length| *length != 1.0) {
                readings.push(m("testPerLength", &[("length", num("number", &json!(length)))]));
            }
            if let Some(h) = hypothesized {
                let mut columns = vec![(p("testSample"), "text")];
                if z {
                    columns.push((p("testZValue"), "fixed2"));
                }
                columns.push((p("testPValue"), "p"));
                let rows = samples
                    .iter()
                    .enumerate()
                    .map(|(index, row)| {
                        let mut cells = vec![reading.name(index, count)];
                        if z {
                            cells.push(row["statistic"].clone());
                        }
                        cells.push(row["p"].clone());
                        cells
                    })
                    .collect();
                tables.push(table(p("testTest"), &columns, rows));
                readings.push(reading.hypotheses(symbol, h));
            }
            for (index, row) in samples.iter().enumerate() {
                readings.push(reading.interval(reading.name(index, count), symbol, &row["lower"], &row["upper"], format));
            }
            if let Some(h) = hypothesized {
                for (index, row) in samples.iter().enumerate() {
                    readings.push(reading.evidence(reading.name(index, count), &row["p"], symbol, h, &mut doubt));
                }
                readings.extend(reading.shown(doubt, symbol, h));
            }
            terms.push(if proportion { ("testSampleP", "glossaryTestSampleP") } else { ("testRate", "glossaryTestRate") });
            terms.push(("testCiTerm", "glossaryTestCi"));
            if hypothesized.is_some() {
                terms.push(("testPValue", "glossaryTestP"));
                if z {
                    terms.push(("testZValue", "glossaryTestZ"));
                }
            }
        }
        "two-proportions" | "two-poisson" => {
            let proportion = test == "two-proportions";
            let (symbol, format) = if proportion { ("p₁ − p₂", "fixed6") } else { ("λ₁ − λ₂", "sig6") };
            let h = hypothesized.unwrap_or(0.0);
            let rows = ["first", "second"]
                .iter()
                .enumerate()
                .map(|(index, key)| {
                    let row = &value[*key];
                    if proportion {
                        vec![reading.name(index, 2), row["N"].clone(), row["events"].clone(), row["proportion"].clone()]
                    } else {
                        vec![reading.name(index, 2), row["N"].clone(), row["total"].clone(), row["rate"].clone()]
                    }
                })
                .collect();
            let columns: Vec<(Value, &str)> = if proportion {
                vec![(p("testSample"), "text"), (p("testN"), "count"), (p("testEvents"), "count"), (p("testSampleP"), format)]
            } else {
                vec![(p("testSample"), "text"), (p("testN"), "count"), (p("testTotal"), "count"), (p("testRate"), format)]
            };
            tables.push(table(p("testStatistics"), &columns, rows));
            tables.push(table(
                p("testEstimation"),
                &[(p("testDifference"), format), (reading.interval_head(symbol, None), &format!("interval:{format}"))],
                vec![vec![value["difference"].clone(), interval(&value)]],
            ));
            let (exact_key, exact_value) = if proportion { ("testFisher", &value["fisher"]) } else { ("testExact", &value["exact"]) };
            let mut rows = vec![vec![p("testNormal"), value["statistic"].clone(), value["p"].clone()]];
            if !exact_value.is_null() {
                rows.push(vec![p(exact_key), Value::Null, exact_value.clone()]);
            }
            tables.push(table(p("testTest"), &[(p("testMethod"), "text"), (p("testZValue"), "fixed2"), (p("testPValue"), "p")], rows));
            if proportion
                && !summarized
                && let Some(event) = meta["event"].as_str()
            {
                readings.push(m("testEventIs", &[("event", json!(event))]));
            }
            if !proportion && let Some(length) = meta["length"].as_f64().filter(|length| *length != 1.0) {
                readings.push(m("testPerLength", &[("length", num("number", &json!(length)))]));
            }
            readings.push(reading.hypotheses(symbol, h));
            if meta["pooled"].as_bool().unwrap_or(false) {
                readings.push(p(if proportion { "testPooledProportion" } else { "testPooledRate" }));
            } else {
                readings.push(p(if proportion { "testSeparateProportions" } else { "testSeparateRates" }));
            }
            readings.push(reading.interval(p("testDifference"), symbol, &value["lower"], &value["upper"], format));
            readings.push(reading.evidence(p("testNormal"), &value["p"], symbol, h, &mut doubt));
            if !exact_value.is_null() {
                readings.push(p(if proportion { "testFisherNote" } else { "testRateExactTwo" }));
                readings.push(reading.evidence(p(exact_key), exact_value, symbol, h, &mut doubt));
            }
            readings.extend(reading.shown(doubt, symbol, h));
            terms.push(if proportion { ("testSampleP", "glossaryTestSampleP") } else { ("testRate", "glossaryTestRate") });
            terms.extend([("testCiTerm", "glossaryTestCi"), ("testPValue", "glossaryTestP"), ("testZValue", "glossaryTestZ")]);
        }
        "one-variance" => {
            let samples = value["samples"].as_array()?;
            let count = meta["names"].as_array()?.len();
            if samples.len() != count {
                return None;
            }
            let bonett = !summarized;
            let mut columns = vec![(p("testSample"), "text"), (p("testN"), "count"), (p("testStDev"), "stat"), (p("testVariance"), "sig6")];
            if bonett {
                columns.push((reading.interval_head("σ", Some(p("testBonett"))), "interval:stat"));
            }
            columns.push((reading.interval_head("σ", Some(p("testChiSquareMethod"))), "interval:stat"));
            let rows = samples
                .iter()
                .enumerate()
                .map(|(index, row)| {
                    let mut cells = vec![reading.name(index, count), row["N"].clone(), row["StDev"].clone(), row["Variance"].clone()];
                    if bonett {
                        cells.push(if row["bonett"].is_null() { Value::Null } else { interval(&row["bonett"]) });
                    }
                    cells.push(interval(&row["chisquare"]));
                    cells
                })
                .collect();
            tables.push(table(p("testStatistics"), &columns, rows));
            if bonett {
                readings.push(p("testBonettNote"));
            }
            readings.push(p("testChiSquareNote"));
            if let Some(h) = hypothesized {
                let mut rows = Vec::new();
                for (index, row) in samples.iter().enumerate() {
                    if bonett {
                        rows.push(vec![reading.name(index, count), p("testBonett"), Value::Null, Value::Null, row["bonett"]["p"].clone()]);
                    }
                    let chi = &row["chisquare"];
                    rows.push(vec![
                        reading.name(index, count),
                        p("testChiSquareMethod"),
                        chi["statistic"].clone(),
                        chi["df"].clone(),
                        chi["p"].clone(),
                    ]);
                }
                tables.push(table(
                    p("testTest"),
                    &[
                        (p("testSample"), "text"),
                        (p("testMethod"), "text"),
                        (p("testStatisticHead"), "fixed2"),
                        (p("testDf"), "df"),
                        (p("testPValue"), "p"),
                    ],
                    rows,
                ));
                readings.push(reading.hypotheses("σ", h));
            }
            for (index, row) in samples.iter().enumerate() {
                let ends = if bonett && !row["bonett"].is_null() { &row["bonett"] } else { &row["chisquare"] };
                readings.push(reading.interval(reading.name(index, count), "σ", &ends["lower"], &ends["upper"], "stat"));
            }
            if let Some(h) = hypothesized {
                for (index, row) in samples.iter().enumerate() {
                    let named = |method: &str| m("testNameMethod", &[("name", reading.name(index, count)), ("method", p(method))]);
                    if bonett {
                        readings.push(reading.evidence(named("testBonett"), &row["bonett"]["p"], "σ", h, &mut doubt));
                    }
                    readings.push(reading.evidence(named("testChiSquareMethod"), &row["chisquare"]["p"], "σ", h, &mut doubt));
                }
                readings.extend(reading.shown(doubt, "σ", h));
            }
            terms.extend([("testVariance", "glossaryTestVariance"), ("testCiTerm", "glossaryTestCi")]);
            if hypothesized.is_some() {
                terms.extend([("testPValue", "glossaryTestP"), ("testDf", "glossaryTestDf")]);
            }
        }
        "two-variances" => {
            let normal = meta["normal"].as_bool().unwrap_or(false);
            let symbol = "σ₁/σ₂";
            let h = hypothesized.unwrap_or(1.0);
            let sample_method = p(if normal { "testChiSquareMethod" } else { "testBonett" });
            let rows = ["first", "second"]
                .iter()
                .enumerate()
                .map(|(index, key)| {
                    let row = &value[*key];
                    vec![reading.name(index, 2), row["N"].clone(), row["StDev"].clone(), row["Variance"].clone(), interval(row)]
                })
                .collect();
            tables.push(table(
                p("testStatistics"),
                &[
                    (p("testSample"), "text"),
                    (p("testN"), "count"),
                    (p("testStDev"), "stat"),
                    (p("testVariance"), "sig6"),
                    (reading.interval_head("σ", Some(sample_method)), "interval:stat"),
                ],
                rows,
            ));
            let methods: Vec<(&str, &Value)> = if normal {
                vec![("testFTest", &value["f"])]
            } else {
                vec![("testBonett", &value["bonett"]), ("testLevene", &value["levene"])]
            };
            if methods.iter().any(|(_, test)| !test.is_object()) {
                return None;
            }
            let mut columns = vec![(p("testRatio"), "sig6")];
            let mut cells = vec![value["ratio"].clone()];
            for (key, test) in &methods {
                columns.push((reading.interval_head(symbol, Some(p(key))), "interval:sig6"));
                cells.push(interval(test));
            }
            tables.push(table(p("testEstimation"), &columns, vec![cells]));
            let rows = methods
                .iter()
                .map(|(key, test)| vec![p(key), test["df1"].clone(), test["df2"].clone(), test["statistic"].clone(), test["p"].clone()])
                .collect();
            tables.push(table(
                p("testTest"),
                &[
                    (p("testMethod"), "text"),
                    (p("testDf1"), "df"),
                    (p("testDf2"), "df"),
                    (p("testStatisticHead"), "fixed2"),
                    (p("testPValue"), "p"),
                ],
                rows,
            ));
            if normal {
                readings.push(p("testFNote"));
            } else {
                readings.extend([p("testBonettNote"), p("testLeveneNote")]);
            }
            readings.push(reading.hypotheses(symbol, h));
            let (_, first) = methods[0];
            readings.push(reading.interval(p("testRatio"), symbol, &first["lower"], &first["upper"], "sig6"));
            for (key, test) in &methods {
                readings.push(reading.evidence(p(key), &test["p"], symbol, h, &mut doubt));
            }
            readings.extend(reading.shown(doubt, symbol, h));
            terms.extend([("testVariance", "glossaryTestVariance"), ("testCiTerm", "glossaryTestCi"), ("testPValue", "glossaryTestP")]);
        }
        _ => return None,
    }
    let (plain, details) = crate::views::plain::basic::basic_story(test, &meta, &value);
    let result = json!({
        "kind": "test",
        "command": format!("stat.basic.{test}"),
        "decimals": meta["decimals"],
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&terms),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
