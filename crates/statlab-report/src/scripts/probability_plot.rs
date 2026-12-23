//! v1's `probabilityPlot.ts`, its build half: Graph › Probability plot, each column's values against
//! the percentiles of a fitted normal, lognormal, exponential or Weibull distribution, with confidence
//! intervals for the fitted percentiles and the Anderson-Darling statistic.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::descriptive::{data_decimals, finite_or_null, python_values, variable_json, variable_name};
use super::python_parts::ANDERSON_DARLING_P_CODE;
use super::{Built, PythonScript, fill, json_text, values_of};

/// The percents of the fitted percentiles the table lists.
pub const TABLE_PERCENTS: &[f64] = &[1.0, 5.0, 10.0, 50.0, 90.0, 95.0, 99.0];

/// Placeholders: `data`, `distribution_json`, `level`, `TABLE_PERCENTS_json`, `ANDERSON_DARLING_P_CODE`.
pub const CODE: &str = r#"# Probability plot, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy; with matplotlib installed, it also draws the plots.
import math

import numpy as np
from scipy import optimize, stats

nan = float("nan")

# Each column plotted; nan marks a missing value (*).
columns = {
${data}
}
# "normal", "lognormal", "exponential" or "weibull".
distribution = ${distribution_json}
# The confidence level of the intervals for the fitted percentiles.
level = ${level}
z_level = stats.norm.ppf(0.5 + level / 2)

# Asymptotic n·Cov/b² of the maximum likelihood estimates (u, b) of the smallest extreme value
# distribution, the Weibull on the log scale (u = ln scale, b = 1/shape): the inverse of its Fisher
# information, [[1, 1 − γ], [1 − γ, π²/6 + (1 − γ)²]].
GAMMA = 0.5772156649015329
V_UU = 1 + 6 * (1 - GAMMA) ** 2 / math.pi**2
V_UB = -6 * (1 - GAMMA) / math.pi**2
V_BB = 6 / math.pi**2

# Percents the fitted line and its interval are given at: every 0.05 of the standard normal score
# from −4.5 to 4.5, enough for either kind of axis.
LINE = 100 * stats.norm.cdf(np.linspace(-4.5, 4.5, 181))
TABLE = np.array(${TABLE_PERCENTS_json}, dtype=float)


${ANDERSON_DARLING_P_CODE}

def weibull_fit(x):
    """Maximum likelihood shape and scale: the shape k solves
    Σ xᵏ ln x / Σ xᵏ − 1/k − mean(ln x) = 0 (x divided by its largest value, for safety)."""
    y = x / x.max()
    ln = np.log(y)

    def score(k):
        w = y**k
        return np.sum(w * ln) / np.sum(w) - 1 / k - ln.mean()

    lo, hi = 0.01, 1.0
    while score(hi) < 0:
        lo, hi = hi, hi * 2
    while score(lo) > 0:
        lo /= 2
    k = optimize.brentq(score, lo, hi, xtol=1e-14, rtol=1e-15)
    return k, x.max() * np.mean(y**k) ** (1 / k)


def fit(x):
    """The parameters; the lower- and upper-tail probabilities of the sorted data; and the fitted
    percentiles at the given percents with their confidence limits."""
    n = x.size
    if distribution in ("normal", "lognormal"):
        y = np.log(x) if distribution == "lognormal" else x
        m = y.mean()
        m += (y - m).mean()
        s = math.sqrt(np.sum((y - m) ** 2) / (n - 1))
        z = (y - m) / s
        back = np.exp if distribution == "lognormal" else (lambda v: v)

        def percentiles(p):
            zp = stats.norm.ppf(p / 100)
            yp = m + s * zp
            se = s * np.sqrt(1 / n + zp**2 / (2 * n))
            return back(yp), back(yp - z_level * se), back(yp + z_level * se)

        return [m, s], stats.norm.cdf(z), stats.norm.sf(z), percentiles
    if distribution == "weibull":
        k, scale = weibull_fit(x)
        u, b = math.log(scale), 1 / k
        h = (x / scale) ** k

        def percentiles(p):
            w = np.log(-np.log1p(-p / 100))
            yp = u + b * w
            se = b * np.sqrt((V_UU + 2 * V_UB * w + V_BB * w**2) / n)
            return np.exp(yp), np.exp(yp - z_level * se), np.exp(yp + z_level * se)

        return [k, scale], -np.expm1(-h), np.exp(-h), percentiles
    scale = x.mean()
    h = x / scale

    def percentiles(p):
        xp = -scale * np.log1p(-p / 100)
        spread = math.exp(z_level / math.sqrt(n))
        return xp, xp / spread, xp * spread

    return [scale], -np.expm1(-h), np.exp(-h), percentiles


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


def plot(values):
    """Plotting positions, the fit, the Anderson-Darling statistic A² against the fitted distribution
    (with a p-value for the normal and lognormal) and the fitted percentiles."""
    x = np.array(values, dtype=float)
    data = np.sort(x[~np.isnan(x)])
    if distribution in ("normal", "exponential"):
        in_square_range(data)
    n = data.size
    # Median ranks (Benard): (i − 0.3)/(n + 0.4).
    percent = 100 * (np.arange(1, n + 1) - 0.3) / (n + 0.4)
    out = {"N": n, "N*": x.size - n, "sorted": data, "percent": percent, "problem": None, "params": [],
           "ad": None, "p": None, "bound": None, "line": None, "percentiles": []}
    if distribution != "normal" and n and data[0] <= 0:
        return out | {"problem": "nonpositive"}
    if n < 2 or data[0] == data[-1]:
        return out | {"problem": "few"}
    params, lower, upper, percentiles = fit(data)
    i = np.arange(1, n + 1)
    ad = -n - np.sum((2 * i - 1) * (np.log(lower) + np.log(upper[::-1]))) / n
    p, bound = anderson_darling_p(ad, n) if distribution in ("normal", "lognormal") and n >= 3 else (None, None)
    fitted, low, high = percentiles(LINE)
    t_fit, t_low, t_high = percentiles(TABLE)
    return out | {
        "params": params,
        "ad": ad,
        "p": p,
        "bound": bound,
        "line": {"percent": LINE, "fit": fitted, "lower": low, "upper": high},
        "percentiles": [[float(q), float(v), float(a), float(b)] for q, v, a, b in zip(TABLE, t_fit, t_low, t_high)],
    }


result = {name: plot(values) for name, values in columns.items()}

names = {"normal": ["Mean", "StDev"], "lognormal": ["Location", "Scale"], "exponential": ["Scale"], "weibull": ["Shape", "Scale"]}[distribution]
for name, row in result.items():
    if row["problem"]:
        print(f"{name}: no fit ({row['problem']})")
        continue
    estimates = ", ".join(f"{label} {value:.6g}" for label, value in zip(names, row["params"]))
    shown = "" if row["p"] is None else f", P-value {row['bound'] or ''}{row['p']:.3f}"
    print(f"{name}: N {row['N']}, {estimates}, AD {row['ad']:.3f}{shown}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    for name, row in result.items():
        if row["problem"]:
            continue
        scale = (lambda q: stats.norm.ppf(q / 100)) if distribution in ("normal", "lognormal") else (lambda q: np.log(-np.log1p(-q / 100)))
        fig, ax = plt.subplots()
        line = row["line"]
        ax.plot(line["fit"], scale(line["percent"]), color="red")
        ax.plot(line["lower"], scale(line["percent"]), color="red", linestyle="--", linewidth=0.8)
        ax.plot(line["upper"], scale(line["percent"]), color="red", linestyle="--", linewidth=0.8)
        ax.plot(row["sorted"], scale(row["percent"]), "o")
        if distribution != "normal":
            ax.set_xscale("log")
        ticks = [1, 5, 10, 20, 30, 50, 70, 80, 90, 95, 99]
        ax.set_yticks([scale(t) for t in ticks], [str(t) for t in ticks])
        ax.set_ylim(scale(0.5), scale(99.5))
        ax.set_xlabel(name)
        ax.set_ylabel("Percent")
        ax.set_title(f"Probability plot of {name} ({distribution})")
    plt.show()
"#;

/// `probabilityPlotScript`: the Python behind a probability plot, with the data written in. `level`
/// is the confidence level of the intervals in percent; `None` hides them.
pub fn probability_plot_script(worksheet: &Worksheet, columns: &[usize], distribution: &str, level: Option<f64>) -> Built {
    let columns: Vec<(String, &[_])> =
        columns.iter().map(|&index| (variable_name(worksheet, index), values_of(worksheet, index))).collect();
    let data = columns
        .iter()
        .map(|(name, values)| format!("    {}: [\n{}\n    ],", json_text(name), python_values(values)))
        .collect::<Vec<_>>()
        .join("\n");
    let fraction = level.unwrap_or(95.0) / 100.0;
    let table = format!("[{}]", TABLE_PERCENTS.iter().map(|&p| js::number_to_string(p)).collect::<Vec<_>>().join(","));
    let code = fill(
        CODE,
        &[
            ("data", &data),
            ("distribution_json", &json_text(distribution)),
            ("level", &js::number_to_string(fraction)),
            ("TABLE_PERCENTS_json", &table),
            ("ANDERSON_DARLING_P_CODE", ANDERSON_DARLING_P_CODE),
        ],
    );
    Built {
        script: PythonScript { code, packages: vec!["numpy", "scipy"] },
        meta: json!({
            "distribution": distribution,
            "level": level,
            "columns": columns.iter().map(|(name, values)| variable_json(name, data_decimals(*values))).collect::<Vec<Value>>(),
        }),
        input: json!({
            "columns": columns.iter().map(|(name, values)| json!({ "name": name, "values": values.iter().map(finite_or_null).collect::<Vec<_>>() })).collect::<Vec<_>>(),
            "distribution": distribution,
            "level": fraction,
        }),
    }
}
