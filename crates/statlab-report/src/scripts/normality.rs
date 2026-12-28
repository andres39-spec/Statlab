//! v1's `normality.ts`, its build half: Stat › Basic Statistics › Normality test, one column against
//! a normal distribution with its own mean and standard deviation, by Anderson-Darling, Ryan-Joiner
//! or Kolmogorov-Smirnov, with a normal probability plot.

use serde_json::json;
use statlab_data::worksheet::Worksheet;

use super::descriptive::{data_decimals, finite_or_null, python_values, variable_name};
use super::python_parts::anderson_darling_code;
use super::{Built, PythonScript, fill, json_text, values_of};

/// Placeholders: `name_json`, `values`, `test`, `ANDERSON_DARLING_CODE`.
pub const CODE: &str = r#"# Normality test, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy; draws the probability plot if Matplotlib is installed.
import math
from statistics import NormalDist

import numpy as np

nan = float("nan")
normal = NormalDist()

# The column tested; nan marks a missing value (*).
name = ${name_json}
values = [
${values}
]
# "ad" Anderson-Darling, "rj" Ryan-Joiner, "ks" Kolmogorov-Smirnov.
test = "${test}"


${ANDERSON_DARLING_CODE}

def ryan_joiner(x):
    """R, the correlation between the data in order and their normal scores Φ⁻¹((i − 3/8)/(n + 1/4)),
    where tied values share the average of their ranks i."""
    n = x.size
    rank = np.arange(1, n + 1, dtype=float)
    start = 0
    for end in range(1, n + 1):
        if end == n or x[end] != x[start]:
            rank[start:end] = (start + 1 + end) / 2
            start = end
    scores = np.array([normal.inv_cdf(p) for p in (rank - 0.375) / (n + 0.25)])
    return correlation(x, scores)


def correlation(x, y):
    """Pearson's r of the centered values, every sum by math.fsum, so r is correctly rounded and the
    same on every machine (np.corrcoef's dot product sums in an order that depends on the processor,
    and the p-value magnifies r's last digits several hundred times). No spread gives NaN."""
    dx = x - math.fsum(x) / x.size
    dy = y - math.fsum(y) / y.size
    denominator = math.sqrt(math.fsum(dx * dx)) * math.sqrt(math.fsum(dy * dy))
    if denominator == 0:
        return math.nan
    return min(1.0, max(-1.0, math.fsum(dx * dy) / denominator))


def ryan_joiner_p(r, n):
    """The p-value of R, interpolated between its critical values for 10%, 5% and 1%."""
    root = math.sqrt(n)
    if n < 50:
        # Ryan and Joiner (1976).
        c10 = 1.0071 - 0.1371 / root - 0.3682 / n + 0.7780 / n**2
        c05 = 1.0063 - 0.1288 / root - 0.6118 / n + 1.3505 / n**2
        c01 = 0.9963 - 0.0211 / root - 1.4106 / n + 3.1791 / n**2
    elif n <= 500:
        # For larger samples, where the first formulas drift (they pass 1 near n = 1000).
        c10 = 0.999878 - 0.0009991 / root - 1.26149 / n + 2.22173 / n**1.5
        c05 = 0.999494 + 0.0177805 / root - 1.77265 / n + 3.55823 / n**1.5
        c01 = 0.999040 + 0.0362180 / root - 2.52631 / n + 4.36612 / n**1.5
    else:
        # Past 500 values those formulas drift too (at 5000 the 5% test rejects 0.1% of normal
        # samples), so R² is taken as Shapiro and Francia's W', with ln(1 − W') normal (Royston, 1993).
        u = math.log(n)
        v = math.log(u)
        mu = -1.2725 + 1.0521 * (v - u)
        sigma = 1.0308 - 0.26758 * (v + 2 / u)
        c10, c05, c01 = (math.sqrt(-math.expm1(mu + sigma * z)) for z in (1.2815515655446004, 1.6448536269514722, 2.3263478740408408))
    if r > c10:
        return 0.10, ">"
    if r < c01:
        return 0.01, "<"
    if r >= c05:
        return 0.05 + 0.05 * (r - c05) / (c10 - c05), None
    return 0.01 + 0.04 * (r - c01) / (c05 - c01), None


def kolmogorov_smirnov(x, mean, sd):
    """D, the largest gap between the data's step function and the fitted normal (Lilliefors, 1967)."""
    n = x.size
    f, _ = tails((x - mean) / sd)
    i = np.arange(1, n + 1)
    return max(np.max(i / n - f), np.max(f - (i - 1) / n))


# Critical values of Stephens' modified D* = D (√n − 0.01 + 0.85/√n) for a normal with estimated
# mean and standard deviation (D'Agostino and Stephens, 1986, table 4.7).
KS_TABLE = [(0.15, 0.775), (0.10, 0.819), (0.05, 0.895), (0.025, 0.955), (0.01, 1.035)]


def kolmogorov_smirnov_p(d, n):
    """The p-value of D, interpolated in Stephens' table."""
    star = d * (math.sqrt(n) - 0.01 + 0.85 / math.sqrt(n))
    if star < KS_TABLE[0][1]:
        return KS_TABLE[0][0], ">"
    if star > KS_TABLE[-1][1]:
        return KS_TABLE[-1][0], "<"
    for (p1, c1), (p2, c2) in zip(KS_TABLE, KS_TABLE[1:]):
        if c1 <= star <= c2:
            return p1 + (p2 - p1) * (star - c1) / (c2 - c1), None


def in_square_range(values):
    """Values past 1e150 in size, or a spread below 1e-150, are refused: a standard deviation's
    squares would overflow or underflow, and the results would be noise."""
    finite = [v for v in values if math.isfinite(v)]
    if finite:
        low, high = min(finite), max(finite)
        if max(abs(low), abs(high)) > 1e150:
            raise ValueError("Values beyond 1e150 in size are too large to work with here: record them in larger units.")
        if high > low and high - low < 1e-150:
            raise ValueError("Values that differ by less than 1e-150 are too close to work with here: record them in smaller units.")


x = np.array(values, dtype=float)
data = np.sort(x[~np.isnan(x)])
in_square_range(data)
n = data.size
mean = data.mean() if n else nan
mean += (data - mean).mean() if n else 0
# Deviations past 2**128 or below 2**-128 in size are squared in units of a power of two (exact),
# so values near 1e300 or 1e-300 keep a standard deviation whose squares would overflow or underflow.
deviations = data - mean
largest = max((abs(v) for v in deviations if math.isfinite(v)), default=0.0)
k = -math.floor(math.log2(largest)) if largest and not 2.0 ** -128 <= largest <= 2.0 ** 128 else 0
sd = math.ldexp(math.sqrt(np.sum(np.ldexp(deviations, k) ** 2) / (n - 1)), -k) if n > 1 else nan
statistic, (p, bound) = nan, (nan, None)
if n >= 3 and sd > 0:
    if test == "ad":
        statistic = anderson_darling(data, mean, sd)
        p, bound = anderson_darling_p(statistic, n)
    elif test == "rj":
        statistic = ryan_joiner(data)
        p, bound = ryan_joiner_p(statistic, n)
    else:
        statistic = kolmogorov_smirnov(data, mean, sd)
        p, bound = kolmogorov_smirnov_p(statistic, n)

# The probability plot: each value at its median rank (i − 0.3)/(n + 0.4), on a normal scale.
percent = 100 * (np.arange(1, n + 1) - 0.3) / (n + 0.4)

result = {
    "N": n,
    "N*": x.size - n,
    "Mean": mean,
    "StDev": sd,
    "statistic": statistic,
    "p": p,
    "bound": bound,
    "sorted": data,
    "percent": percent,
}

label = {"ad": "AD", "rj": "RJ", "ks": "KS"}[test]
shown = "*" if math.isnan(p) else f"{bound or ''}{p:.3f}"
print(f"{name}: N {n}, mean {mean:.6g}, StDev {sd:.6g}, {label} {statistic:.4f}, P-value {shown}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None and n >= 3 and sd > 0:
    z = np.array([normal.inv_cdf(q / 100) for q in percent])
    fig, ax = plt.subplots()
    ax.plot(data, z, "o")
    ax.plot([data[0], data[-1]], [(data[0] - mean) / sd, (data[-1] - mean) / sd])
    ticks = [1, 5, 10, 20, 30, 50, 70, 80, 90, 95, 99]
    ax.set_yticks([normal.inv_cdf(t / 100) for t in ticks], [str(t) for t in ticks])
    ax.set_xlabel(name)
    ax.set_ylabel("Percent")
    ax.set_title(f"Probability plot of {name}")
    plt.show()
"#;

/// `normalityScript`: the Python that tests one column for normality (`test`: "ad", "rj" or "ks"),
/// with its data written in, and the same data for the Rust engine.
pub fn normality_script(worksheet: &Worksheet, column: usize, test: &str) -> Built {
    let name = variable_name(worksheet, column);
    let values = values_of(worksheet, column);
    let code = fill(
        CODE,
        &[
            ("name_json", &json_text(&name)),
            ("values", &python_values(values)),
            ("test", test),
            ("ANDERSON_DARLING_CODE", &anderson_darling_code()),
        ],
    );
    Built {
        script: PythonScript { code, packages: vec!["numpy"] },
        meta: json!({ "name": name, "decimals": data_decimals(values), "test": test }),
        input: json!({ "values": values.iter().map(finite_or_null).collect::<Vec<_>>(), "test": test }),
    }
}
