//! Stat › Nonparametrics: the 1-sample sign test, 1-sample Wilcoxon, Mann-Whitney, Kruskal-Wallis,
//! Mood's median test, Friedman test and runs test. The Show-code Python computes each step for
//! step as the Rust engine does (statlab-engine's `nonparametrics.rs`): ranks from exact fractions,
//! the exact distributions counted with NumPy, the Walsh averages' and differences' order
//! statistics found by halving the doubles, and SciPy's binomial, hypergeometric and chi-square
//! tails. Also the same data for the engine, and the reader that turns the engine's output into a
//! "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{Reading, engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, python_values, variable_name};
use super::tables::{engine_factor, factor, python_factor};
use super::{Built, Natural, PythonScript, fill, json_texts, values_of};

/// The settings of the seven tests as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct NonparametricSettings {
    /// The command's name after `stat.nonparametrics.`: `sign`, `wilcoxon`, `mann-whitney`,
    /// `kruskal-wallis`, `mood-median`, `friedman` or `runs`.
    pub test: String,
    /// The columns of a sign test, Wilcoxon or runs test.
    pub columns: Vec<usize>,
    /// The two samples of a Mann-Whitney.
    pub first: Option<usize>,
    pub second: Option<usize>,
    /// The response of a Kruskal-Wallis, Mood's median or Friedman test.
    pub response: Option<usize>,
    /// Its factor (Kruskal-Wallis, Mood) or treatment (Friedman).
    pub factor: Option<usize>,
    /// The Friedman test's blocks.
    pub block: Option<usize>,
    /// The hypothesized median (sign test, Wilcoxon; none for only the interval), difference
    /// (Mann-Whitney) or the value runs are counted about (runs test; none for each column's mean).
    pub hypothesized: Option<f64>,
    pub alternative: String,
    pub level: f64,
}

fn title(test: &str) -> &'static str {
    match test {
        "sign" => "1-sample sign test",
        "wilcoxon" => "1-sample Wilcoxon test",
        "mann-whitney" => "Mann-Whitney test",
        "kruskal-wallis" => "Kruskal-Wallis test",
        "mood-median" => "Mood's median test",
        "friedman" => "Friedman test",
        _ => "Runs test",
    }
}

const HEADER: &str = r#"# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import math
import struct
from fractions import Fraction
from statistics import NormalDist

import numpy as np
from scipy import special, stats

nan = float("nan")
WILCOXON_EXACT = 400  # up to how many values other than h the Wilcoxon's exact distribution is counted
MANN_WHITNEY_EXACT = 100  # up to how many values in both samples the Mann-Whitney's is counted
"#;

const PARTS: &str = r#"

def present(values):
    """A column's values without the missing ones (nan)."""
    return [v for v in values if not math.isnan(v)]


def median(data):
    xs = sorted(data)
    k = len(xs)
    return xs[k // 2] if k % 2 == 1 else (xs[k // 2 - 1] + xs[k // 2]) / 2


def binom_le(k, n, p):
    """P(B <= k) for B binomial(n, p)."""
    return 0.0 if k < 0 else 1.0 if k >= n else stats.binom.cdf(k, n, p)


def binom_ge(k, n, p):
    """P(B >= k)."""
    return 1.0 if k <= 0 else 0.0 if k > n else stats.binom.sf(k - 1, n, p)


def chi2_ge(x, df):
    return special.gammaincc(df / 2, x / 2)


def unit_shift(values):
    """The shift that brings values past 2**128 or below 2**-128 in size into [1, 2): worked in
    units of 2**-shift, their sums neither overflow nor underflow, and scaling by a power of two is
    exact. 0 for ordinary values."""
    largest = max((abs(v) for v in values), default=0.0)
    return -math.floor(math.log2(largest)) if largest and not 2.0 ** -128 <= largest <= 2.0 ** 128 else 0


def written(x):
    """x exactly as it is written: its shortest digits that read back as the same double, as a
    fraction, so 0.8 - 0.1 is 0.7 as on paper."""
    return Fraction(repr(float(x)))


def midranks(keys):
    """Each key's rank from 1, doubled so that a tie's average rank is whole, and the sum of
    t**3 - t over the sets of t tied keys. The keys are exact (fractions of the values as written),
    so values a unit in the last place apart never tie, and those equal as written always do."""
    order = sorted(range(len(keys)), key=lambda i: keys[i])
    doubled, tied, i = [0] * len(keys), 0, 0
    while i < len(order):
        j = i
        while j + 1 < len(order) and keys[order[j + 1]] == keys[order[i]]:
            j += 1
        for k in order[i:j + 1]:
            doubled[k] = i + j + 2
        t = j - i + 1
        tied += t ** 3 - t
        i = j + 1
    return doubled, tied


def normal_p(w, mean, variance, total):
    """The normal approximation with a continuity correction of 0.5; for "not-equal" the smaller of
    w and total - w."""
    if not variance > 0:
        return None
    sd = math.sqrt(variance)
    if alternative == "greater":
        return special.ndtr(-((w - 0.5 - mean) / sd))
    if alternative == "less":
        return special.ndtr((w + 0.5 - mean) / sd)
    return min(2 * special.ndtr((min(w, total - w) + 0.5 - mean) / sd), 1.0)
"#;

/// The exact distributions and the intervals of order statistics (Wilcoxon, Mann-Whitney).
const EXACT: &str = r#"

def subset_sums(weights):
    """How many of the 2**n subsets of the weights add up to each total."""
    counts = np.zeros(sum(weights) + 1)
    counts[0] = 1.0
    reach = 0
    for w in weights:
        counts[w:reach + w + 1] += counts[:reach + 1]  # NumPy reads the right side before it writes
        reach += w
    return counts


def chosen_sums(weights, r):
    """How many subsets of r of the weights add up to each total."""
    width = sum(sorted(weights)[::-1][:r]) + 1
    counts = np.zeros((r + 1, width))
    counts[0, 0] = 1.0
    for seen, w in enumerate(weights):
        for c in range(min(r, seen + 1), 0, -1):
            counts[c, w:] += counts[c - 1, :width - w]
    return counts[r]


def exact_p(counts, observed):
    """The p-value from the statistic's counts: P(T <= t) and P(T >= t), each summed exactly."""
    counts = counts.tolist()
    whole = math.fsum(counts)
    below = math.fsum(counts[:observed + 1]) / whole
    above = math.fsum(counts[observed:]) / whole
    if alternative == "greater":
        return above
    if alternative == "less":
        return below
    return min(2 * min(below, above), 1.0)


def interval_index(counts, level, total, variance):
    """The largest k, with 2k <= M + 1, whose interval of order statistics k and M + 1 - k has an
    achieved confidence 1 - 2·P(T <= k - 1) of at least the level, and that confidence: from T's
    counts without ties (T from 0 to M), or without them by the normal approximation with a
    continuity correction."""
    fits = lambda k: 2 * k <= total + 1
    if counts is not None:
        counts = counts.tolist()
        whole = math.fsum(counts)
        achieved = lambda below, carry: 1.0 - 2.0 * ((below + carry) / whole)
        # P(T <= k - 1)'s count, summed with Neumaier's compensation as k grows.
        k, below, carry = 1, counts[0], 0.0
        while fits(k + 1):
            term = counts[k]
            s = below + term
            lost = (below - s) + term if abs(below) >= abs(term) else (term - s) + below
            if achieved(s, carry + lost) < level:
                break
            below, carry, k = s, carry + lost, k + 1
        return k, achieved(below, carry)
    sd, mean = math.sqrt(variance), total / 2
    confidence = lambda k: 1.0 - 2.0 * special.ndtr((k - 0.5 - mean) / sd)
    k = max(math.floor(mean + 0.5 + sd * NormalDist().inv_cdf((1 - level) / 2)), 1)
    while k > 1 and confidence(k) < level:
        k -= 1
    while fits(k + 1) and confidence(k + 1) >= level:
        k += 1
    return k, confidence(k)


def order_key(x):
    """A double's place in the order of the doubles, as a whole number."""
    bits = struct.unpack("<Q", struct.pack("<d", x))[0]
    return ~bits & (2 ** 64 - 1) if bits >> 63 else bits | 1 << 63


def from_order_key(key):
    bits = key & ~(1 << 63) if key >> 63 else ~key & (2 ** 64 - 1)
    return struct.unpack("<d", struct.pack("<Q", bits))[0]


def kth(k, low, high, count):
    """The smallest double t in [low, high] with at least k of the values at or below it, by
    halving the doubles between: the k-th smallest of the values count counts."""
    lo, hi = order_key(low), order_key(high)
    while lo < hi:
        mid = lo + (hi - lo) // 2
        if count(from_order_key(mid)) >= k:
            hi = mid
        else:
            lo = mid + 1
    return from_order_key(lo) + 0.0


def walsh_kth(xs, k):
    """The k-th smallest Walsh average (x[i] + x[j])/2, i <= j, of sorted values."""
    n = len(xs)

    def count(t):
        j, c = n, 0
        for i in range(n):
            while j > i and (xs[i] + xs[j - 1]) * 0.5 > t:
                j -= 1
            if j <= i:
                break
            c += j - i
        return c

    return kth(k, xs[0], xs[-1], count)


def difference_kth(xs, ys, k):
    """The k-th smallest difference x[i] - y[j] of sorted samples."""
    m = len(ys)

    def count(t):
        j, c = 0, 0
        for x in xs:
            while j < m and x - ys[j] > t:
                j += 1
            c += m - j
        return c

    return kth(k, xs[0] - ys[-1], xs[-1] - ys[0], count)


def middle(total, kth_of):
    """The median of M ordered values from their k-th."""
    return kth_of((total + 1) // 2) if total % 2 == 1 else (kth_of(total // 2) + kth_of(total // 2 + 1)) * 0.5
"#;

/// The sign test's three intervals (sign test, Mood's median test).
const SIGN_INTERVALS: &str = r#"

def half_cdf(j, n):
    return 0.0 if j < 0 else binom_le(j, n, 0.5)


def sign_intervals(xs, level):
    """The exact intervals of order statistics just below and above the level, and Hettmansperger
    and Sheather's nonlinear interpolation between them, from the sorted values."""
    n = len(xs)
    target = (1 - level) / 2
    # d, the largest whole number with P(B <= d - 1) below (1 - level)/2.
    lo, hi = 0, n
    while lo < hi:
        mid = lo + (hi - lo + 1) // 2
        if half_cdf(mid - 1, n) < target:
            lo = mid
        else:
            hi = mid - 1
    d = lo
    first = 1.0 - 2.0 * half_cdf(d, n)
    if d == 0:
        return [{"lower": xs[0], "upper": xs[-1], "confidence": first, "kind": "lower"}]
    third = 1.0 - 2.0 * half_cdf(d - 1, n)
    # I = (third - level)/(third - first): its numerator from 1 - level and its denominator the
    # binomial probability of d, so neither cancels.
    i = ((1.0 - level) - 2.0 * half_cdf(d - 1, n)) / (2.0 * stats.binom.pmf(d, n, 0.5))
    lam = (n - d) * i / (d + (n - 2 * d) * i)
    shift = unit_shift(xs)
    x = lambda k: math.ldexp(xs[k - 1], shift)
    lower = math.ldexp(x(d) + lam * (x(d + 1) - x(d)), -shift)
    upper = math.ldexp(x(n - d + 1) - lam * (x(n - d + 1) - x(n - d)), -shift)
    return [
        {"lower": xs[d], "upper": xs[n - d - 1], "confidence": first, "kind": "lower"},
        {"lower": lower, "upper": upper, "confidence": level, "kind": "interpolated"},
        {"lower": xs[d - 1], "upper": xs[n - d], "confidence": third, "kind": "upper"},
    ]
"#;

const ONE_SAMPLE_CHECKS: &str = r#"

if not 0.5 <= level < 1:
    raise ValueError("The confidence level must be from 50% to below 100%.")
if hypothesized is not None and not math.isfinite(hypothesized):
    raise ValueError("The hypothesized median must be a number.")
samples = []
for values in columns:
    xs = sorted(present(values))
    if not xs or any(math.isinf(x) for x in xs):
        raise ValueError("Each column needs at least one value, and every value must be finite.")
    samples.append((xs, sum(math.isnan(v) for v in values)))
"#;

const SIGN: &str = r#"
result = {"samples": []}
for name, (xs, missing) in zip(names, samples):
    row = {"N": len(xs), "missing": missing, "median": median(xs), "below": None, "equal": None, "above": None,
           "p": None, "normalP": None, "intervals": sign_intervals(xs, level)}
    if hypothesized is not None:
        below = sum(x < hypothesized for x in xs)
        above = sum(x > hypothesized for x in xs)
        n = below + above
        row.update(below=below, equal=len(xs) - n, above=above)
        if n > 0:
            # The exact binomial(n, 1/2) tail; common quality software's own p-value from n = 51 on is the normal one.
            if alternative == "greater":
                row["p"] = binom_ge(above, n, 0.5)
            elif alternative == "less":
                row["p"] = binom_le(above, n, 0.5)
            else:
                row["p"] = min(2 * binom_le(min(above, n - above), n, 0.5), 1.0)
            row["normalP"] = normal_p(above, n / 2, n / 4, n)
    result["samples"].append(row)
    print(f"{name}: N {len(xs)}, median {row['median']:.6g}, P-value {row['p']}")
"#;

const WILCOXON: &str = r#"
result = {"samples": []}
for name, (xs, missing) in zip(names, samples):
    n_all = len(xs)
    shift = unit_shift(xs)
    scaled = [math.ldexp(x, shift) for x in xs]
    back = lambda v: math.ldexp(v, -shift)
    m_all = n_all * (n_all + 1) // 2
    # The interval: order statistics of the Walsh averages, from the signed-rank statistic's
    # distribution without ties.
    counts = subset_sums(list(range(1, n_all + 1))) if n_all <= WILCOXON_EXACT else None
    k, confidence = interval_index(counts, level, m_all, n_all * (n_all + 1.0) * (2.0 * n_all + 1.0) / 24.0)
    row = {"N": n_all, "missing": missing, "nTest": None, "statistic": None,
           "median": back(middle(m_all, lambda j: walsh_kth(scaled, j))), "p": None, "normalP": None,
           "lower": back(walsh_kth(scaled, k)), "upper": back(walsh_kth(scaled, m_all + 1 - k)), "confidence": confidence}
    if hypothesized is not None:
        # W: the ranks of |x - h| summed over the values above h, the values equal to h left out.
        deviations = [d for d in (written(x) - written(hypothesized) for x in xs) if d != 0]
        n = len(deviations)
        ranks, _ = midranks([abs(d) for d in deviations])
        w2 = sum(r for r, d in zip(ranks, deviations) if d > 0)
        row.update(nTest=n, statistic=w2 / 2)
        if n > 0:
            total = n * (n + 1.0) / 2.0
            row["normalP"] = normal_p(w2 / 2, total / 2, n * (n + 1.0) * (2.0 * n + 1.0) / 24.0, total)
            if n <= WILCOXON_EXACT:
                # The exact distribution given the ties: subsets of the doubled ranks.
                row["p"] = exact_p(subset_sums(ranks), w2)
    result["samples"].append(row)
    print(f"{name}: estimated median {row['median']:.6g}, W {row['statistic']}, P-value {row['p']}")
"#;

const MANN_WHITNEY: &str = r#"

if not 0.5 <= level < 1:
    raise ValueError("The confidence level must be from 50% to below 100%.")
xs, ys = sorted(present(first)), sorted(present(second))
if not xs or not ys or any(math.isinf(v) for v in xs + ys):
    raise ValueError("Each sample needs at least one value, and every value must be finite.")
if not math.isfinite(hypothesized):
    raise ValueError("The hypothesized difference must be a number.")
n, m = len(xs), len(ys)
N = n + m

# The test: the ranks of x - delta and y together, compared exactly as written.
keys = [written(x) - written(hypothesized) for x in xs] + [written(y) for y in ys]
ranks, tied = midranks(keys)
w2 = sum(ranks[:n])
w = w2 / 2
mean, total = n * (N + 1.0) / 2.0, n * (N + 1.0)
variance = n * m * (N + 1.0) / 12.0
adjusted = n * m / 12.0 * ((N + 1.0) - tied / (N * (N - 1.0)))
exact = N <= MANN_WHITNEY_EXACT
p = None
if exact:
    # The smaller sample's rank sum is counted; the first's is the whole less it.
    if n <= m:
        p = exact_p(chosen_sums(ranks, n), w2)
    else:
        flip = {"greater": "less", "less": "greater", "not-equal": "not-equal"}
        alternative, asked = flip[alternative], alternative
        p = exact_p(chosen_sums(ranks, m), N * (N + 1) - w2)
        alternative = asked

# The estimate and interval from the differences x - y.
shift = unit_shift(xs + ys)
sx, sy = [math.ldexp(x, shift) for x in xs], [math.ldexp(y, shift) for y in ys]
back = lambda v: math.ldexp(v, -shift)
pairs = n * m
counts = None
if exact:
    r = min(n, m)
    counts = chosen_sums(list(range(1, N + 1)), r)[r * (r + 1) // 2:]
k, confidence = interval_index(counts, level, pairs, variance)
try:
    estimate = back(middle(pairs, lambda j: difference_kth(sx, sy, j)))
    lower, upper = back(difference_kth(sx, sy, k)), back(difference_kth(sx, sy, pairs + 1 - k))
except OverflowError:
    # A difference past the largest double, such as 1.7e308 - (-1e308), has no value to show.
    raise ValueError("The differences between the samples are too large to work out.") from None
result = {
    "first": {"N": n, "missing": sum(math.isnan(v) for v in first), "median": median(xs)},
    "second": {"N": m, "missing": sum(math.isnan(v) for v in second), "median": median(ys)},
    "estimate": estimate,
    "lower": lower,
    "upper": upper,
    "confidence": confidence,
    "statistic": w,
    "p": p,
    "normalP": normal_p(w, mean, variance, total),
    "adjustedP": normal_p(w, mean, adjusted, total) if tied > 0 else None,
}
print(f"W {w}, estimate {result['estimate']:.6g}, P-values {p}, {result['normalP']}, {result['adjustedP']}")
"#;

const GROUPS: &str = r#"

# Each level's values; rows missing the response or the level are left out.
groups = [[] for _ in levels]
lost = 0
for i in range(max(len(response), len(of))):
    value = response[i] if i < len(response) and not math.isnan(response[i]) else None
    level = of[i] if i < len(of) else None
    if value is None or level is None:
        lost += 1
        continue
    if math.isinf(value):
        raise ValueError("Every value must be finite.")
    groups[level].append(value)
kept = [j for j in range(len(levels)) if groups[j]]
if len(kept) < 2:
    raise ValueError("The test needs at least two levels with values.")
values = [v for j in kept for v in groups[j]]
N = len(values)
"#;

const KRUSKAL_WALLIS: &str = r#"
ranks, tied = midranks(values)
rows, terms, start = [], [], 0
for j in kept:
    nj = len(groups[j])
    r2 = sum(ranks[start:start + nj])
    start += nj
    # 2·nj·(mean rank - (N + 1)/2) = 2·Rj - nj·(N + 1), a whole number.
    d = r2 - nj * (N + 1)
    terms.append(float(d * d) / nj)
    rows.append({"level": j, "N": nj, "median": median(groups[j]), "meanRank": r2 / (2.0 * nj),
                 "z": (d / (2.0 * nj)) / math.sqrt((N + 1.0) * (N - nj) / (12.0 * nj))})
# H = 12/(N(N + 1))·Σ nj(Rj/nj - (N + 1)/2)² = 3/(N(N + 1))·Σ (2Rj - nj(N + 1))²/nj.
h = 3.0 * math.fsum(terms) / (N * (N + 1.0))
df = len(kept) - 1
cubes = N ** 3 - N
h_adjusted = h * (cubes / (cubes - tied)) if 0 < tied < cubes else None
result = {"N": N, "missing": lost, "levels": rows, "h": h, "df": df, "p": chi2_ge(h, df),
          "hAdjusted": h_adjusted, "pAdjusted": None if h_adjusted is None else chi2_ge(h_adjusted, df)}
print(f"H {h:.6g} (adjusted for ties {h_adjusted}), DF {df}, P-value {result['p']:.6g}")
"#;

const MOOD: &str = r#"
overall = median(values)
rows = []
for j in kept:
    xs = sorted(groups[j])
    below = sum(x <= overall for x in xs)
    intervals = sign_intervals(xs, 0.95)
    chosen = intervals[1] if len(intervals) == 3 else intervals[0]
    rows.append({"level": j, "N": len(xs), "median": median(xs), "below": below, "above": len(xs) - below,
                 "iqr": np.quantile(xs, 0.75, method="weibull") - np.quantile(xs, 0.25, method="weibull"),
                 "lower": chosen["lower"], "upper": chosen["upper"], "confidence": chosen["confidence"]})
totals = [sum(r["below"] for r in rows), sum(r["above"] for r in rows)]
statistic = None
if totals[0] > 0 and totals[1] > 0:
    # (O - E)²/E = (O·N - R·C)²/(N·R·C), its numerator a whole number.
    cells = []
    for r in rows:
        for o, t in ((r["below"], totals[0]), (r["above"], totals[1])):
            deviation = float(o * N - t * r["N"])
            cells.append(deviation * deviation / (float(N) * t * r["N"]))
    statistic = math.fsum(cells)
df = len(kept) - 1
result = {"N": N, "missing": lost, "overall": overall, "levels": rows, "statistic": statistic, "df": df,
          "p": None if statistic is None else chi2_ge(statistic, df)}
print(f"Overall median {overall:.6g}, chi-square {statistic}, DF {df}, P-value {result['p']}")
"#;

const FRIEDMAN: &str = r#"

# Each block's value for each treatment.
cells = [[None] * len(treatments) for _ in blocks]
lost = 0
for i in range(max(len(response), len(treatment_of), len(block_of))):
    value = response[i] if i < len(response) and not math.isnan(response[i]) else None
    t = treatment_of[i] if i < len(treatment_of) else None
    b = block_of[i] if i < len(block_of) else None
    if value is None or t is None or b is None:
        lost += 1
        continue
    if math.isinf(value):
        raise ValueError("Every value must be finite.")
    if cells[b][t] is not None:
        raise ValueError("Each block may have only one value for each treatment.")
    cells[b][t] = value
used = [t for t in range(len(treatments)) if any(row[t] is not None for row in cells)]
present_blocks = [b for b in range(len(blocks)) if any(v is not None for v in cells[b])]
# A block missing a used treatment is left out.
kept = [[cells[b][t] for t in used] for b in present_blocks if all(cells[b][t] is not None for t in used)]
k, nb = len(used), len(kept)
if k < 2 or nb < 2:
    raise ValueError("The test needs at least two treatments and two blocks with a value for every treatment.")
sums, tied = [0] * k, 0
for row in kept:
    ranks, t = midranks(row)
    sums = [s + r for s, r in zip(sums, ranks)]
    tied += t
# S = 12/(bk(k + 1))·Σ(Rj - b(k + 1)/2)² = 3/(bk(k + 1))·Σ(2Rj - b(k + 1))², the doubled sums whole.
s = 3.0 * math.fsum(float(r - nb * (k + 1)) ** 2 for r in sums) / (nb * k * (k + 1.0))
whole = nb * (k ** 3 - k)
s_adjusted = s * (whole / (whole - tied)) if 0 < tied < whole else None
# Doksum's estimates: each treatment's effect is the mean of its pairwise median differences.
effects = [math.fsum(median([row[t] - row[u] for row in kept]) for u in range(k)) / k for t in range(k)]
grand = median([median([x - e for x, e in zip(row, effects)]) for row in kept])
df = k - 1
result = {"blocks": nb, "dropped": len(present_blocks) - nb, "missing": lost, "grandMedian": grand,
          "treatments": [{"level": level, "N": nb, "median": effects[j] + grand, "rankSum": sums[j] / 2}
                         for j, level in enumerate(used)],
          "s": s, "df": df, "p": chi2_ge(s, df), "sAdjusted": s_adjusted,
          "pAdjusted": None if s_adjusted is None else chi2_ge(s_adjusted, df)}
print(f"S {s:.6g} (adjusted for ties {s_adjusted}), DF {df}, P-value {result['p']:.6g}")
"#;

const RUNS: &str = r#"

def remainder(data, m):
    """(sum(data) - n*m)/n, the sum taken exactly: what rounding m leaves of the mean."""
    return math.fsum([*data, *[-m] * len(data)]) / len(data)


def hypergeometric(k, n1, n2, events):
    """C(n1, k)·C(n2, events - k)/C(n1 + n2, events), as binomial probabilities' ratio."""
    q = events / (n1 + n2)
    return stats.binom.pmf(k, n1, q) * stats.binom.pmf(events - k, n2, q) / stats.binom.pmf(events, n1 + n2, q)


def runs_probability(r, a, b):
    """P(R = r) for R runs of a values above K and b at or below it, both at least 1."""
    n, s = a + b, r // 2
    pairs = n * (n - 1.0)
    if a == 1 or b == 1:
        return 2.0 / n if r == 2 else (n - 2.0) / n if r == 3 else 0.0
    if r % 2 == 0:
        # 2·C(a - 1, s - 1)·C(b - 1, s - 1)/C(n, a).
        return 2.0 * (a * b / pairs) * hypergeometric(s - 1.0, a - 1.0, b - 1.0, b - 1.0)
    # [C(a - 1, s)·C(b - 1, s - 1) + C(a - 1, s - 1)·C(b - 1, s)]/C(n, a).
    return (a * (a - 1.0) / pairs * hypergeometric(s, a - 1.0, b - 1.0, b)
            + b * (b - 1.0) / pairs * hypergeometric(s, b - 1.0, a - 1.0, a))


if above is not None and not math.isfinite(above):
    raise ValueError("The value to count runs about must be a number.")
result = {"samples": []}
for name, values in zip(names, columns):
    xs = present(values)
    if not xs or any(math.isinf(x) for x in xs):
        raise ValueError("Each column needs at least one value, and every value must be finite.")
    n = len(xs)
    if above is None:
        rough = math.fsum(xs) / n
        K = rough + remainder(xs, rough)
    else:
        K = above
    signs = [x > K for x in xs]
    a = sum(signs)
    b = n - a
    runs = 1 + sum(signs[i] != signs[i + 1] for i in range(n - 1))
    row = {"N": n, "missing": sum(math.isnan(v) for v in values), "k": K, "runs": runs, "above": a, "below": b,
           "expected": (2.0 * a * b + n) / n, "p": None, "normalP": None}
    if a > 0 and b > 0:
        # R - E = (N·R - 2AB - N)/N, its numerator whole, and Var·N² = 2AB(2AB - N)/(N - 1).
        product = 2 * a * b
        centre = product + n
        numerator = n * runs - centre
        spread = float(product) * float(product - n) / (n - 1.0)
        if spread > 0:
            row["normalP"] = 2 * special.ndtr(-abs(numerator / math.sqrt(spread)))
        far = abs(numerator)
        row["p"] = math.fsum(runs_probability(r, a, b) for r in range(2, 2 * min(a, b) + 2) if abs(n * r - centre) >= far)
    result["samples"].append(row)
    print(f"{name}: K {K:.6g}, {runs} runs (expected {row['expected']:.6g}), P-value {row['p']}")
"#;

fn column_lines(worksheet: &Worksheet, used: &[usize]) -> String {
    used.iter().map(|&column| format!("    [\n{}\n    ],", python_values(values_of(worksheet, column)))).collect::<Vec<_>>().join("\n")
}

fn python_number(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

fn needed(column: Option<usize>) -> Result<usize, String> {
    column.ok_or_else(|| "The command needs its columns.".to_owned())
}

/// A nonparametric test: its Python, its meta and the engine's input.
pub fn nonparametric_script(
    worksheet: &Worksheet,
    settings: &NonparametricSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let test = settings.test.as_str();
    let mut code = fill(HEADER, &[("title", title(test))]);
    code.push_str(PARTS);
    let (input, meta);
    match test {
        "sign" | "wilcoxon" | "runs" => {
            if settings.columns.is_empty() {
                return Err("Choose at least one column.".to_owned());
            }
            let names: Vec<String> = settings.columns.iter().map(|&column| variable_name(worksheet, column)).collect();
            let samples: Vec<Value> = settings.columns.iter().map(|&column| json!(engine_values(values_of(worksheet, column)))).collect();
            let decimals = data_decimals(settings.columns.iter().flat_map(|&column| values_of(worksheet, column).iter()));
            if test == "runs" {
                code.push_str(&format!(
                    "\n# The value runs are counted about (above it, and at or below it), or None for each column's\n# mean.\nabove = {}\n",
                    python_number(settings.hypothesized)
                ));
            } else {
                code.push_str(&format!(
                    "\n# The hypothesized median (None for only the interval), the alternative (\"not-equal\", \"less\" or\n# \"greater\") and the confidence level.\nhypothesized = {}\nalternative = \"{}\"\nlevel = {}\n",
                    python_number(settings.hypothesized),
                    settings.alternative,
                    js::number_to_string(settings.level)
                ));
            }
            code.push_str(&format!(
                "\n# Each column's values (nan marks a missing value).\nnames = {}\ncolumns = [\n{}\n]\n",
                json_texts(&names),
                column_lines(worksheet, &settings.columns)
            ));
            match test {
                "sign" => {
                    code.push_str(SIGN_INTERVALS);
                    code.push_str(ONE_SAMPLE_CHECKS);
                    code.push_str(SIGN);
                }
                "wilcoxon" => {
                    code.push_str(EXACT);
                    code.push_str(ONE_SAMPLE_CHECKS);
                    code.push_str(WILCOXON);
                }
                _ => code.push_str(RUNS),
            }
            input = if test == "runs" {
                json!({ "samples": samples, "above": settings.hypothesized })
            } else {
                json!({ "samples": samples, "median": settings.hypothesized, "alternative": settings.alternative, "level": settings.level })
            };
            meta = json!({
                "test": test,
                "names": names,
                "decimals": decimals,
                "hypothesized": settings.hypothesized,
                "alternative": settings.alternative,
                "level": settings.level,
            });
        }
        "mann-whitney" => {
            let (first, second) = (needed(settings.first)?, needed(settings.second)?);
            let hypothesized = settings.hypothesized.unwrap_or(0.0);
            let names = vec![variable_name(worksheet, first), variable_name(worksheet, second)];
            code.push_str(&format!(
                "\n# The hypothesized difference of the medians (first less second), the alternative (\"not-equal\",\n# \"less\" or \"greater\") and the confidence level.\nhypothesized = {}\nalternative = \"{}\"\nlevel = {}\n",
                js::number_to_string(hypothesized),
                settings.alternative,
                js::number_to_string(settings.level)
            ));
            code.push_str(&format!(
                "\n# The two samples (nan marks a missing value).\nnames = {}\nfirst = [\n{}\n]\nsecond = [\n{}\n]\n",
                json_texts(&names),
                python_values(values_of(worksheet, first)),
                python_values(values_of(worksheet, second))
            ));
            code.push_str(EXACT);
            code.push_str(MANN_WHITNEY);
            input = json!({
                "first": engine_values(values_of(worksheet, first)),
                "second": engine_values(values_of(worksheet, second)),
                "hypothesized": hypothesized,
                "alternative": settings.alternative,
                "level": settings.level,
            });
            meta = json!({
                "test": test,
                "names": names,
                "decimals": data_decimals(values_of(worksheet, first).iter().chain(values_of(worksheet, second))),
                "hypothesized": hypothesized,
                "alternative": settings.alternative,
                "level": settings.level,
            });
        }
        "kruskal-wallis" | "mood-median" => {
            let response = needed(settings.response)?;
            let index = factor(worksheet, needed(settings.factor)?, regional, natural)?;
            let (levels, of) = python_factor(&index);
            code.push_str(&format!(
                "\n# The response (nan marks a missing value), the factor's levels, and each row's level by its\n# place in that list (None where the row has none).\nresponse = [\n{}\n]\nlevels = {levels}\nof = {of}\n",
                python_values(values_of(worksheet, response))
            ));
            code.push_str(GROUPS);
            if test == "mood-median" {
                code.push_str(SIGN_INTERVALS);
                code.push_str(MOOD);
            } else {
                code.push_str(KRUSKAL_WALLIS);
            }
            input = json!({ "response": engine_values(values_of(worksheet, response)), "factor": engine_factor(&index) });
            meta = json!({
                "test": test,
                "response": variable_name(worksheet, response),
                "factor": index.name,
                "levels": index.labels,
                "decimals": data_decimals(values_of(worksheet, response)),
            });
        }
        "friedman" => {
            let response = needed(settings.response)?;
            let treatment = factor(worksheet, needed(settings.factor)?, regional, natural)?;
            let block = factor(worksheet, needed(settings.block)?, regional, natural)?;
            let ((treatments, treatment_of), (blocks, block_of)) = (python_factor(&treatment), python_factor(&block));
            code.push_str(&format!(
                "\n# The response (nan marks a missing value), the treatments and blocks, and each row's\n# treatment and block by their places in those lists (None where the row has none).\nresponse = [\n{}\n]\ntreatments = {treatments}\ntreatment_of = {treatment_of}\nblocks = {blocks}\nblock_of = {block_of}\n",
                python_values(values_of(worksheet, response))
            ));
            code.push_str(FRIEDMAN);
            input = json!({
                "response": engine_values(values_of(worksheet, response)),
                "treatment": engine_factor(&treatment),
                "block": engine_factor(&block),
            });
            meta = json!({
                "test": test,
                "response": variable_name(worksheet, response),
                "factor": treatment.name,
                "block": block.name,
                "levels": treatment.labels,
                "decimals": data_decimals(values_of(worksheet, response)),
            });
        }
        _ => return Err(format!("There is no nonparametric test {test}.")),
    }
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

const ALPHA: f64 = 0.05;

fn text(value: &Value) -> Value {
    m("testText", &[("text", value.clone())])
}

/// A p-value with as many digits as tell it from α.
fn p_value(value: &Value, alpha: f64) -> Value {
    let digits = value.as_f64().map_or(3, |pv| crate::views::p_digits(pv, alpha));
    num(&format!("sig{digits}"), value)
}

fn interval(lower: &Value, upper: &Value) -> Value {
    json!([lower, upper])
}

/// The sign test's and Wilcoxon's readings of a sample's p-value and interval.
fn one_sample(
    reading: &Reading,
    value: &Value,
    tables: &mut Vec<Value>,
    readings: &mut Vec<Value>,
    wilcoxon: bool,
) -> Option<Vec<(&'static str, &'static str)>> {
    let samples = value["samples"].as_array()?;
    let count = reading.meta["names"].as_array()?.len();
    if samples.len() != count {
        return None;
    }
    let hypothesized = reading.meta["hypothesized"].as_f64();
    let symbol = "η";
    let level = num("percent", &json!(reading.level));
    let names: Vec<Value> = (0..count).map(|index| reading.name(index, count)).collect();

    // The interval.
    let percent = |confidence: &Value| confidence.as_f64().map_or(Value::Null, |c| json!(c * 100.0));
    let mut rows = Vec::new();
    let mut said = Vec::new();
    if !wilcoxon {
        tables.push(table(
            p("testStatistics"),
            &[(p("analysisVariable"), "text"), (p("testN"), "count"), (p("npMissing"), "count"), (p("statMedian"), "data")],
            names
                .iter()
                .zip(samples)
                .map(|(name, sample)| vec![name.clone(), sample["N"].clone(), sample["missing"].clone(), sample["median"].clone()])
                .collect(),
        ));
    }
    for (name, sample) in names.iter().zip(samples) {
        if wilcoxon {
            rows.push(vec![
                name.clone(),
                sample["N"].clone(),
                sample["median"].clone(),
                percent(&sample["confidence"]),
                interval(&sample["lower"], &sample["upper"]),
            ]);
            said.push(m(
                "npWalshInterval",
                &[
                    ("name", name.clone()),
                    ("confidence", num("fixed2", &percent(&sample["confidence"]))),
                    ("lower", num("data", &sample["lower"])),
                    ("upper", num("data", &sample["upper"])),
                ],
            ));
        } else {
            let intervals = sample["intervals"].as_array()?;
            for chosen in intervals {
                let kind = match chosen["kind"].as_str()? {
                    "lower" => "npLowerAchieved",
                    "interpolated" => "npInterpolation",
                    _ => "npUpperAchieved",
                };
                rows.push(vec![name.clone(), percent(&chosen["confidence"]), interval(&chosen["lower"], &chosen["upper"]), p(kind)]);
            }
            let chosen = intervals.iter().find(|chosen| chosen["kind"] == "interpolated").or(intervals.first())?;
            said.push(reading.interval(name.clone(), symbol, &chosen["lower"], &chosen["upper"], "data"));
        }
    }
    let ci = m("npCiHead", &[("symbol", json!(symbol))]);
    if wilcoxon {
        tables.push(table(
            p("npEstimation"),
            &[
                (p("analysisVariable"), "text"),
                (p("testN"), "count"),
                (p("npEstimatedMedian"), "data"),
                (p("npAchieved"), "fixed2"),
                (ci, "interval:data"),
            ],
            rows,
        ));
    } else {
        tables.push(table(
            m("npSignCiCaption", &[("level", level.clone())]),
            &[(p("analysisVariable"), "text"), (p("npAchieved"), "fixed2"), (ci, "interval:data"), (p("npPosition"), "text")],
            rows,
        ));
    }

    // The test.
    let mut terms = vec![("npAchieved", "glossaryNpAchieved")];
    if let Some(h) = hypothesized {
        let mut rows = Vec::new();
        let mut tested = Vec::new();
        let mut doubt = false;
        for (name, sample) in names.iter().zip(samples) {
            if wilcoxon {
                rows.push(vec![
                    name.clone(),
                    sample["nTest"].clone(),
                    sample["statistic"].clone(),
                    sample["p"].clone(),
                    sample["normalP"].clone(),
                ]);
            } else {
                rows.push(vec![
                    name.clone(),
                    sample["below"].clone(),
                    sample["equal"].clone(),
                    sample["above"].clone(),
                    sample["p"].clone(),
                    sample["normalP"].clone(),
                ]);
            }
            let best = if sample["p"].is_number() { &sample["p"] } else { &sample["normalP"] };
            tested.push(reading.evidence(name.clone(), best, symbol, h, &mut doubt));
            if wilcoxon && sample["p"].is_null() && sample["normalP"].is_number() {
                tested.push(m("npWilcoxonLarge", &[("name", name.clone())]));
            }
        }
        let heads: Vec<(Value, &str)> = if wilcoxon {
            vec![
                (p("analysisVariable"), "text"),
                (p("npNTest"), "count"),
                (p("npWilcoxonStatistic"), "number"),
                (p("npExactP"), "p"),
                (p("npNormalP"), "p"),
            ]
        } else {
            vec![
                (p("analysisVariable"), "text"),
                (p("npBelow"), "count"),
                (p("npEqual"), "count"),
                (p("npAbove"), "count"),
                (p("npExactP"), "p"),
                (p("npNormalP"), "p"),
            ]
        };
        tables.push(table(p("testTest"), &heads, rows));
        readings.push(m(
            "testHypotheses",
            &[("symbol", json!(symbol)), ("h", num("number", &json!(h))), ("op", json!(op(reading.alternative)))],
        ));
        readings.extend(tested);
        readings.extend(said);
        if doubt && reading.alternative == "not-equal" {
            readings.push(m("testNotEqualShown", &[("symbol", json!(symbol)), ("h", num("number", &json!(h)))]));
        }
        readings.push(p(if wilcoxon { "npWilcoxonNote" } else { "npSignNote" }));
        terms.push(("npExactP", "glossaryNpExactP"));
        terms.push(("npNormalP", "glossaryNpNormalP"));
        terms.push(("testPValue", "glossaryTestP"));
    } else {
        readings.extend(said);
        readings.push(p(if wilcoxon { "npWilcoxonIntervalNote" } else { "npSignIntervalNote" }));
    }
    Some(terms)
}

fn op(alternative: &str) -> &'static str {
    match alternative {
        "less" => "<",
        "greater" => ">",
        _ => "≠",
    }
}

fn read_mann_whitney(
    reading: &Reading,
    value: &Value,
    tables: &mut Vec<Value>,
    readings: &mut Vec<Value>,
) -> Option<Vec<(&'static str, &'static str)>> {
    let names = reading.meta["names"].as_array()?;
    if names.len() != 2 {
        return None;
    }
    let h = reading.meta["hypothesized"].as_f64()?;
    let symbol = "η₁ − η₂";
    let samples = [&value["first"], &value["second"]];
    tables.push(table(
        p("testStatistics"),
        &[(p("testSample"), "text"), (p("testN"), "count"), (p("statMedian"), "data")],
        names.iter().zip(samples).map(|(name, sample)| vec![text(name), sample["N"].clone(), sample["median"].clone()]).collect(),
    ));
    tables.push(table(
        p("npEstimation"),
        &[
            (p("testDifference"), "text"),
            (p("npEstimate"), "data"),
            (p("npAchieved"), "fixed2"),
            (m("npCiHead", &[("symbol", json!(symbol))]), "interval:data"),
        ],
        vec![vec![
            json!("η₁ − η₂"),
            value["estimate"].clone(),
            value["confidence"].as_f64().map_or(Value::Null, |c| json!(c * 100.0)),
            interval(&value["lower"], &value["upper"]),
        ]],
    ));
    let mut rows = Vec::new();
    if value["p"].is_number() {
        rows.push(vec![p("npExact"), value["statistic"].clone(), value["p"].clone()]);
    }
    rows.push(vec![p("npNormalApprox"), value["statistic"].clone(), value["normalP"].clone()]);
    if value["adjustedP"].is_number() {
        rows.push(vec![p("npAdjustedTies"), value["statistic"].clone(), value["adjustedP"].clone()]);
    }
    tables.push(table(p("testTest"), &[(p("testMethod"), "text"), (p("npWStatistic"), "number"), (p("testPValue"), "p")], rows));
    readings
        .push(m("testHypotheses", &[("symbol", json!(symbol)), ("h", num("number", &json!(h))), ("op", json!(op(reading.alternative)))]));
    let (method, best) = if value["p"].is_number() {
        (p("npExact"), &value["p"])
    } else if value["adjustedP"].is_number() {
        (p("npAdjustedTies"), &value["adjustedP"])
    } else {
        (p("npNormalApprox"), &value["normalP"])
    };
    let mut doubt = false;
    readings.push(reading.evidence(method, best, symbol, h, &mut doubt));
    readings.push(m(
        "npDifferenceInterval",
        &[
            ("confidence", num("fixed2", &json!(value["confidence"].as_f64()? * 100.0))),
            ("estimate", num("data", &value["estimate"])),
            ("lower", num("data", &value["lower"])),
            ("upper", num("data", &value["upper"])),
        ],
    ));
    if doubt && reading.alternative == "not-equal" {
        readings.push(m("testNotEqualShown", &[("symbol", json!(symbol)), ("h", num("number", &json!(h)))]));
    }
    readings.push(p("npMannWhitneyNote"));
    Some(vec![
        ("npWStatistic", "glossaryNpW"),
        ("npAchieved", "glossaryNpAchieved"),
        ("npExact", "glossaryNpExactP"),
        ("npAdjustedTies", "glossaryNpAdjusted"),
        ("testPValue", "glossaryTestP"),
    ])
}

/// The names of the levels the engine kept, by their indices.
fn level_names(meta: &Value, rows: &[Value]) -> Option<Vec<Value>> {
    let labels = meta["levels"].as_array()?;
    rows.iter().map(|row| labels.get(row["level"].as_u64()? as usize).cloned()).collect()
}

/// The reading of a test of the levels' medians by its p-value.
fn medians_evidence(pv: &Value, readings: &mut Vec<Value>) {
    match pv.as_f64() {
        Some(value) => readings.push(m(
            if value < ALPHA { "npMediansEvidence" } else { "npMediansNoEvidence" },
            &[("p", p_value(pv, ALPHA)), ("alpha", num("number", &json!(ALPHA)))],
        )),
        None => readings.push(p("testNoP")),
    }
}

fn read_kruskal(
    meta: &Value,
    value: &Value,
    tables: &mut Vec<Value>,
    readings: &mut Vec<Value>,
) -> Option<Vec<(&'static str, &'static str)>> {
    let rows = value["levels"].as_array()?;
    let names = level_names(meta, rows)?;
    tables.push(table(
        p("testStatistics"),
        &[
            (text(&meta["factor"]), "text"),
            (p("testN"), "count"),
            (p("statMedian"), "data"),
            (p("npMeanRank"), "fixed1"),
            (p("testZValue"), "fixed2"),
        ],
        names
            .iter()
            .zip(rows)
            .map(|(name, row)| vec![text(name), row["N"].clone(), row["median"].clone(), row["meanRank"].clone(), row["z"].clone()])
            .collect(),
    ));
    let mut tests = vec![vec![p("npNotAdjusted"), value["df"].clone(), value["h"].clone(), value["p"].clone()]];
    if value["hAdjusted"].is_number() {
        tests.push(vec![p("npAdjustedTies"), value["df"].clone(), value["hAdjusted"].clone(), value["pAdjusted"].clone()]);
    }
    tables.push(table(
        p("testTest"),
        &[(p("testMethod"), "text"), (p("testDf"), "df"), (p("npHValue"), "fixed2"), (p("testPValue"), "p")],
        tests,
    ));
    readings.push(m("npMediansHypotheses", &[("factor", meta["factor"].clone())]));
    medians_evidence(if value["pAdjusted"].is_number() { &value["pAdjusted"] } else { &value["p"] }, readings);
    readings.push(p("npKruskalNote"));
    if value["missing"].as_f64()? > 0.0 {
        readings.push(m("tablesMissingRows", &[("k", num("count", &value["missing"]))]));
    }
    Some(vec![
        ("npMeanRank", "glossaryNpMeanRank"),
        ("testZValue", "glossaryNpZ"),
        ("npHValue", "glossaryNpH"),
        ("npAdjustedTies", "glossaryNpAdjusted"),
        ("testPValue", "glossaryTestP"),
    ])
}

fn read_mood(meta: &Value, value: &Value, tables: &mut Vec<Value>, readings: &mut Vec<Value>) -> Option<Vec<(&'static str, &'static str)>> {
    let rows = value["levels"].as_array()?;
    let names = level_names(meta, rows)?;
    tables.push(table(
        m("npMoodCaption", &[("overall", num("data", &value["overall"]))]),
        &[
            (text(&meta["factor"]), "text"),
            (p("npAtOrBelow"), "count"),
            (p("npAboveOverall"), "count"),
            (p("statMedian"), "data"),
            (p("npIqr"), "data"),
            (p("npMoodCi"), "interval:data"),
        ],
        names
            .iter()
            .zip(rows)
            .map(|(name, row)| {
                vec![
                    text(name),
                    row["below"].clone(),
                    row["above"].clone(),
                    row["median"].clone(),
                    row["iqr"].clone(),
                    interval(&row["lower"], &row["upper"]),
                ]
            })
            .collect(),
    ));
    tables.push(table(
        p("testTest"),
        &[(p("testChiSquare"), "fixed2"), (p("testDf"), "df"), (p("testPValue"), "p")],
        vec![vec![value["statistic"].clone(), value["df"].clone(), value["p"].clone()]],
    ));
    readings.push(m("npMediansHypotheses", &[("factor", meta["factor"].clone())]));
    medians_evidence(&value["p"], readings);
    readings.push(p("npMoodNote"));
    if value["missing"].as_f64()? > 0.0 {
        readings.push(m("tablesMissingRows", &[("k", num("count", &value["missing"]))]));
    }
    Some(vec![
        ("npAtOrBelow", "glossaryNpAtOrBelow"),
        ("npIqr", "glossaryNpIqr"),
        ("npMoodCi", "glossaryNpMoodCi"),
        ("testPValue", "glossaryTestP"),
    ])
}

fn read_friedman(
    meta: &Value,
    value: &Value,
    tables: &mut Vec<Value>,
    readings: &mut Vec<Value>,
) -> Option<Vec<(&'static str, &'static str)>> {
    let rows = value["treatments"].as_array()?;
    let names = level_names(meta, rows)?;
    tables.push(table(
        m("npFriedmanCaption", &[("grand", num("data", &value["grandMedian"]))]),
        &[(text(&meta["factor"]), "text"), (p("testN"), "count"), (p("npEstimatedMedian"), "data"), (p("npRankSum"), "number")],
        names
            .iter()
            .zip(rows)
            .map(|(name, row)| vec![text(name), row["N"].clone(), row["median"].clone(), row["rankSum"].clone()])
            .collect(),
    ));
    let mut tests = vec![vec![p("npNotAdjusted"), value["df"].clone(), value["s"].clone(), value["p"].clone()]];
    if value["sAdjusted"].is_number() {
        tests.push(vec![p("npAdjustedTies"), value["df"].clone(), value["sAdjusted"].clone(), value["pAdjusted"].clone()]);
    }
    tables.push(table(
        p("testTest"),
        &[(p("testMethod"), "text"), (p("testDf"), "df"), (p("npSValue"), "fixed2"), (p("testPValue"), "p")],
        tests,
    ));
    readings.push(m("npFriedmanHypotheses", &[("factor", meta["factor"].clone()), ("block", meta["block"].clone())]));
    medians_evidence(if value["pAdjusted"].is_number() { &value["pAdjusted"] } else { &value["p"] }, readings);
    readings.push(p("npFriedmanNote"));
    if value["dropped"].as_f64()? > 0.0 {
        readings.push(m("npFriedmanDropped", &[("k", num("count", &value["dropped"]))]));
    }
    if value["missing"].as_f64()? > 0.0 {
        readings.push(m("tablesMissingRows", &[("k", num("count", &value["missing"]))]));
    }
    Some(vec![
        ("npEstimatedMedian", "glossaryNpDoksum"),
        ("npRankSum", "glossaryNpRankSum"),
        ("npSValue", "glossaryNpS"),
        ("npAdjustedTies", "glossaryNpAdjusted"),
        ("testPValue", "glossaryTestP"),
    ])
}

fn read_runs(
    reading: &Reading,
    value: &Value,
    tables: &mut Vec<Value>,
    readings: &mut Vec<Value>,
) -> Option<Vec<(&'static str, &'static str)>> {
    let samples = value["samples"].as_array()?;
    let count = reading.meta["names"].as_array()?.len();
    if samples.len() != count {
        return None;
    }
    let mut rows = Vec::new();
    let mut said = Vec::new();
    for (index, sample) in samples.iter().enumerate() {
        let name = reading.name(index, count);
        rows.push(vec![
            name.clone(),
            sample["N"].clone(),
            sample["k"].clone(),
            sample["runs"].clone(),
            sample["expected"].clone(),
            sample["above"].clone(),
            sample["below"].clone(),
            sample["p"].clone(),
            sample["normalP"].clone(),
        ]);
        let pv = &sample["p"];
        said.push(match pv.as_f64() {
            Some(value) => m(
                if value < ALPHA { "npRunsEvidence" } else { "npRunsNoEvidence" },
                &[
                    ("name", name),
                    ("runs", num("count", &sample["runs"])),
                    ("expected", num("fixed2", &sample["expected"])),
                    ("p", p_value(pv, ALPHA)),
                    ("alpha", num("number", &json!(ALPHA))),
                ],
            ),
            None => m("npRunsNoTest", &[("name", name)]),
        });
    }
    tables.push(table(
        p("testTest"),
        &[
            (p("analysisVariable"), "text"),
            (p("testN"), "count"),
            (p("npK"), "stat"),
            (p("npRuns"), "count"),
            (p("npExpectedRuns"), "fixed3"),
            (p("npAboveK"), "count"),
            (p("npAtOrBelowK"), "count"),
            (p("npExactP"), "p"),
            (p("npNormalP"), "p"),
        ],
        rows,
    ));
    readings.push(p(if reading.meta["hypothesized"].is_number() { "npRunsHypothesesValue" } else { "npRunsHypothesesMean" }));
    readings.extend(said);
    readings.push(p("npRunsNote"));
    Some(vec![
        ("npK", "glossaryNpK"),
        ("npExpectedRuns", "glossaryNpExpectedRuns"),
        ("npExactP", "glossaryNpExactP"),
        ("npNormalP", "glossaryNpNormalP"),
        ("testPValue", "glossaryTestP"),
    ])
}

/// A nonparametric test's result, from the engine's output and the builder's meta.
pub fn read_nonparametric(
    command: &str,
    meta: &statlab_data::json::Js,
    value: Option<&statlab_data::json::Js>,
) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    if !value.is_object() {
        return None;
    }
    let reading = Reading {
        meta: &meta,
        alternative: meta["alternative"].as_str().unwrap_or("not-equal"),
        level: meta["level"].as_f64().unwrap_or(1.0 - ALPHA),
    };
    let (mut tables, mut readings) = (Vec::new(), Vec::new());
    let terms = match command {
        "stat.nonparametrics.sign" => one_sample(&reading, &value, &mut tables, &mut readings, false)?,
        "stat.nonparametrics.wilcoxon" => one_sample(&reading, &value, &mut tables, &mut readings, true)?,
        "stat.nonparametrics.mann-whitney" => read_mann_whitney(&reading, &value, &mut tables, &mut readings)?,
        "stat.nonparametrics.kruskal-wallis" => read_kruskal(&meta, &value, &mut tables, &mut readings)?,
        "stat.nonparametrics.mood-median" => read_mood(&meta, &value, &mut tables, &mut readings)?,
        "stat.nonparametrics.friedman" => read_friedman(&meta, &value, &mut tables, &mut readings)?,
        "stat.nonparametrics.runs" => read_runs(&reading, &value, &mut tables, &mut readings)?,
        _ => return None,
    };
    let (plain, details) = crate::views::plain::nonparametrics::nonparametric_story(command, &meta, &value);
    let result = json!({
        "kind": "test",
        "command": command,
        "decimals": meta["decimals"].as_u64().unwrap_or(0),
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&terms),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
