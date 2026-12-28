//! v1's `graphicalSummary.ts`, its build half: Stat › Basic Statistics › Graphical summary, for each
//! column the Anderson-Darling normality test, the usual statistics with skewness and kurtosis,
//! confidence intervals for the mean, median and standard deviation, and the histogram, boxplot and
//! interval plot that go with them.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::descriptive::{data_decimals, finite_or_null, python_values, variable_json, variable_name};
use super::python_parts::{BINS_CODE, BOX_CODE, MOMENTS_CODE, QUARTILES_CODE};
use super::{Built, PythonScript, fill, json_text, json_texts, values_of};

pub const SUMMARY_STATISTICS: &[&str] = &[
    "N",
    "N*",
    "A2",
    "P",
    "Mean",
    "StDev",
    "Variance",
    "Skewness",
    "Kurtosis",
    "Minimum",
    "Q1",
    "Median",
    "Q3",
    "Maximum",
    "Mean lower",
    "Mean upper",
    "Median lower",
    "Median upper",
    "StDev lower",
    "StDev upper",
    "Whisker low",
    "Whisker high",
];

/// Placeholders: `columns`, `decimals`, `confidence`, `MOMENTS_CODE`, `QUARTILES_CODE`, `BOX_CODE`, `BINS_CODE`, `SUMMARY_STATISTICS_json`.
pub const CODE: &str = r#"# Graphical summary, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import math

import numpy as np
from scipy import stats

nan = float("nan")

# The columns summarized; nan marks a missing value (*).
columns = {
${columns}
}
# Decimals each column is recorded to, which sets the narrowest histogram bar.
decimals = {${decimals}}
confidence = ${confidence}


${MOMENTS_CODE}

${QUARTILES_CODE}

${BOX_CODE}

${BINS_CODE}

def anderson_darling(data, mean, sd):
    """A² against a normal with the sample mean and standard deviation, and its p-value from
    A*² = A²(1 + 0.75/n + 2.25/n²) (D'Agostino and Stephens, 1986, table 4.9)."""
    n = data.size
    z = (data - mean) / sd
    i = np.arange(1, n + 1)
    a2 = -n - np.sum((2 * i - 1) * (stats.norm.logcdf(z) + stats.norm.logsf(z[::-1]))) / n
    a = a2 * (1 + 0.75 / n + 2.25 / n**2)
    if a >= 0.6:
        p = math.exp(1.2937 - 5.709 * a + 0.0186 * a**2)
    elif a > 0.34:
        p = math.exp(0.9177 - 4.279 * a - 1.38 * a**2)
    elif a > 0.2:
        p = 1 - math.exp(-8.318 + 42.796 * a - 59.938 * a**2)
    else:
        p = 1 - math.exp(-13.436 + 101.14 * a - 223.73 * a**2)
    # Below 0.005 the approximation is too rough to give more than a bound.
    return a2, (0.005, "<") if p < 0.005 else (min(p, 1.0), None)


def median_interval(data, level):
    """The median's interval by nonlinear interpolation between order statistics (Hettmansperger and
    Sheather, 1986): d is the deepest order statistic whose interval [x(d), x(n−d+1)] still covers the
    median with the confidence asked for. nan when even the minimum and maximum cover less."""
    n = data.size
    coverage = lambda d: 1 - 2 * stats.binom.cdf(d - 1, n, 0.5)
    if n < 2 or coverage(1) < level:
        return nan, nan
    d = 1
    while d + 1 <= n // 2 and coverage(d + 1) >= level:
        d += 1
    above, below = coverage(d), coverage(d + 1)
    share = (above - level) / (above - below)
    lam = (n - d) * share / (d + (n - 2 * d) * share)
    return data[d - 1] + lam * (data[d] - data[d - 1]), data[n - d] - lam * (data[n - d] - data[n - d - 1])


def summarize(values, resolution):
    x = np.array(values, dtype=float)
    data = np.sort(x[~np.isnan(x)])
    n = data.size
    s = dict.fromkeys(${SUMMARY_STATISTICS_json}, nan)
    s.update({"N": n, "N*": x.size - n})
    summary = {"stats": s, "bound": None, "outliers": [], "bins": histogram(data, resolution)}
    if n == 0:
        return summary
    mean, sd = mean_sd(data)
    q1, median, q3 = quartiles(data)
    whiskers = box(data, q1, q3)
    s.update({"Mean": mean, "StDev": sd, "Variance": sd**2, "Minimum": data[0], "Q1": q1, "Median": median, "Q3": q3, "Maximum": data[-1]})
    s.update({"Whisker low": whiskers["low"], "Whisker high": whiskers["high"]})
    summary["outliers"] = whiskers["outliers"]
    alpha = 1 - confidence
    if n >= 2:
        # Student's t interval for the mean; chi-square interval for the standard deviation.
        half = stats.t.ppf(1 - alpha / 2, n - 1) * sd / math.sqrt(n)
        s.update({"Mean lower": mean - half, "Mean upper": mean + half})
        s["StDev lower"] = sd * math.sqrt((n - 1) / stats.chi2.ppf(1 - alpha / 2, n - 1))
        s["StDev upper"] = sd * math.sqrt((n - 1) / stats.chi2.ppf(alpha / 2, n - 1))
        s["Median lower"], s["Median upper"] = median_interval(data, confidence)
    if n >= 3 and sd > 0:
        # Skewness and kurtosis with the usual small-sample adjustments (G1 and G2).
        s["Skewness"] = stats.skew(data, bias=False)
        s["Kurtosis"] = stats.kurtosis(data, bias=False) if n >= 4 else nan
        s["A2"], (s["P"], summary["bound"]) = anderson_darling(data, mean, sd)
    return summary


result = {name: summarize(values, 10.0 ** -decimals[name]) for name, values in columns.items()}

for name, summary in result.items():
    s = summary["stats"]
    p = "*" if math.isnan(s["P"]) else f"{summary['bound'] or ''}{s['P']:.3f}"
    print(f"{name}: N {s['N']}, mean {s['Mean']:.6g}, StDev {s['StDev']:.6g}, A² {s['A2']:.4f}, P-value {p}")
    print(f"  {confidence * 100:.12g}% CI: mean {s['Mean lower']:.6g} to {s['Mean upper']:.6g}, median {s['Median lower']:.6g} to {s['Median upper']:.6g}, StDev {s['StDev lower']:.6g} to {s['StDev upper']:.6g}")
"#;

/// `graphicalSummaryScript`: the Python that summarizes numeric columns, with their data written in.
pub fn graphical_summary_script(worksheet: &Worksheet, columns: &[usize], confidence: f64) -> Built {
    let variables: Vec<(String, usize)> =
        columns.iter().map(|&index| (variable_name(worksheet, index), data_decimals(values_of(worksheet, index)))).collect();
    let literal = columns
        .iter()
        .zip(&variables)
        .map(|(&index, (name, _))| format!("    {}: [\n{}\n    ],", json_text(name), python_values(values_of(worksheet, index))))
        .collect::<Vec<_>>()
        .join("\n");
    let decimals = variables.iter().map(|(name, decimals)| format!("{}: {decimals}", json_text(name))).collect::<Vec<_>>().join(", ");
    let input = json!({
        "columns": columns.iter().zip(&variables).map(|(&index, (name, decimals))| json!({
            "name": name,
            "values": values_of(worksheet, index).iter().map(finite_or_null).collect::<Vec<_>>(),
            "decimals": decimals,
        })).collect::<Vec<_>>(),
        "confidence": confidence,
    });
    let code = fill(
        CODE,
        &[
            ("columns", &literal),
            ("decimals", &decimals),
            ("confidence", &js::number_to_string(confidence)),
            ("MOMENTS_CODE", MOMENTS_CODE),
            ("QUARTILES_CODE", QUARTILES_CODE),
            ("BOX_CODE", BOX_CODE),
            ("BINS_CODE", BINS_CODE),
            ("SUMMARY_STATISTICS_json", &json_texts(SUMMARY_STATISTICS)),
        ],
    );
    Built {
        script: PythonScript { code, packages: vec!["numpy", "scipy"] },
        meta: json!({
            "variables": variables.iter().map(|(name, decimals)| variable_json(name, *decimals)).collect::<Vec<Value>>(),
            "confidence": confidence,
        }),
        input,
    }
}
