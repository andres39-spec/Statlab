//! v1's `capabilityPython.ts`: the Python behind Stat › Quality Tools › Capability analysis, the
//! normal capability analysis and the capability summary. One script per run, written out whole so
//! Show code runs on its own with Python 3 and NumPy (SciPy too when confidence intervals are asked
//! for). The capability summary adds the control chart code of Stat › Control Charts, unchanged.

use super::control_python::{C4, INDIVIDUALS_CHART, PANEL, RANGE_CONSTANTS, SPECIAL_CAUSES, STAGE_BOUNDS, SUBGROUP_CHART, WITHIN_SIGMA};
use super::python_parts::{BINS_CODE, MOMENTS_CODE, anderson_darling_code};
use super::{fill, json_text, json_texts, py_bool};

/// The last subgroups the capability summary shows (`LAST_SUBGROUPS`, `capabilityResult.ts`).
pub const LAST_SUBGROUPS: usize = 25;

/// The capability summary's control chart ("xbar-r", "xbar-s" or "i-mr") and tests, such as {1: 3}.
pub struct SummaryParts<'a> {
    pub chart: &'a str,
    pub tests: &'a str,
}

/// `CapabilityCodeParts`.
pub struct CapabilityCodeParts<'a> {
    pub title: &'a str,
    pub name: &'a str,
    /// The `subgroups` list's entries, one subgroup per line.
    pub subgroups: &'a str,
    pub decimals: usize,
    pub lsl: &'a str,
    pub usl: &'a str,
    pub target: &'a str,
    pub method: &'a str,
    pub unbiased: bool,
    pub mean: &'a str,
    pub sigma: &'a str,
    pub tolerance: &'a str,
    pub confidence: &'a str,
    /// "two" or "lower".
    pub sides: &'a str,
    pub summary: Option<SummaryParts<'a>>,
}

pub const C4_MSSD: &str = r#"def c4_mssd(runs):
    """E[√MSSD]/σ for runs of consecutive values of these lengths, where MSSD is half the mean
    squared successive difference inside the runs. ½Σd²/m (m differences) is a sum of independent
    χ²₁ terms weighted by (1 − cos(πk/L))/m, k = 1…L − 1, for each run of length L, and
    E[√Q] = (1/(2√π)) ∫ (1 − E[e^(−tQ)]) t^(−3/2) dt, integrated here over ln t (c4'(2) = √(2/π))."""
    m = sum(L - 1 for L in runs)
    weights = np.concatenate([1 - np.cos(np.pi * np.arange(1, L) / L) for L in runs]) / m
    if m >= 5000:
        # From the cumulants of Q, whose mean is 1: √(1 + X) to X⁶, every term of order m⁻³ or more.
        k2, k3, k4 = (c * math.fsum(weights**r) for c, r in ((2, 2), (8, 3), (48, 4)))
        return 1 - k2 / 8 + k3 / 16 - 5 * (k4 + 3 * k2 * k2) / 128 + 70 * k2 * k3 / 256 - 315 * k2**3 / 1024
    h = 0.05
    total = 0.0
    for s in np.arange(-60, 60 + h / 2, h):
        # 1 − E[e^(−tQ)], without losing digits when it is small.
        total += -math.expm1(-0.5 * float(np.sum(np.log1p(2 * math.exp(s) * weights)))) * math.exp(-s / 2)
    return h * total / (2 * math.sqrt(math.pi))"#;

pub const SIGMA_WITHIN: &str = r#"# The factor f(n) in the degrees of freedom of Sbar, ν = f(n)·k·(n − 1).
SBAR_FACTOR = {2: 0.88, 3: 0.92, 4: 0.94, 5: 0.95, 6: 0.96, 7: 0.96, 8: 0.97, 9: 0.97}


def sigma_within_and_dof(groups, values):
    """σ within, by within_method, and its degrees of freedom ν for the confidence intervals.
    groups holds each subgroup's values; values, for single values, the values in time order with
    nan where one is missing. A moving range or successive difference needs both of its values."""
    if within_method in ("pooled", "rbar", "sbar"):
        usable = [g for g in groups if g.size >= 2]
        if not usable:
            return nan, nan
        k = len(usable)
        n_bar = sum(g.size for g in usable) / k
        if within_method == "rbar":
            return within_sigma(usable, "rbar"), 0.9 * k * (n_bar - 1)
        if within_method == "sbar":
            n = round(n_bar)
            factor = SBAR_FACTOR.get(n, 0.98 if n <= 17 else 0.99 if n <= 64 else 1.0)
            sigma = within_sigma(usable, "sbar") if unbiased else float(np.mean([g.std(ddof=1) for g in usable]))
            return sigma, factor * k * (n_bar - 1)
        dof = sum(g.size - 1 for g in usable)
        pooled = math.sqrt(sum(np.sum((g - g.mean()) ** 2) for g in usable) / dof)
        return (pooled / c4(dof + 1) if unbiased else pooled), dof
    differences = np.diff(values)
    differences = differences[~np.isnan(differences)]
    if differences.size == 0:
        return nan, nan
    ranges = np.abs(differences)
    if within_method == "average-mr":
        return ranges.mean() / range_constants(2)[0], ranges.size
    if within_method == "median-mr":
        # d4(2), the median range of 2 standard normal values: √2·Φ⁻¹(0.75) = 0.953873…
        return float(np.median(ranges)) / (math.sqrt(2) * normal.inv_cdf(0.75)), ranges.size
    root = math.sqrt(np.sum(differences**2) / (2 * differences.size))
    if not unbiased:
        return root, differences.size
    runs, length = [], 0
    for present in list(~np.isnan(values)) + [False]:
        if present:
            length += 1
            continue
        if length >= 2:
            runs.append(length)
        length = 0
    return root / c4_mssd(runs), differences.size"#;

pub const CAPABILITY: &str = r#"def tail(z):
    """P(Z > z) for a standard normal Z, accurate far out in the tail."""
    return 0.5 * math.erfc(z / math.sqrt(2))


def capability(mu, sigma):
    """For a normal distribution with mean mu and standard deviation sigma: the indices (the
    tolerance over the spread, each limit's distance over half the spread, and the smaller of the
    two), the expected parts per million beyond each limit, and the Z values."""
    none = {"below": nan, "above": nan, "total": nan}
    if not sigma > 0 or math.isnan(mu):
        return {"spread": nan, "lower": nan, "upper": nan, "k": nan}, none, {"bench": nan, "lsl": nan, "usl": nan}
    half = tolerance / 2
    lower = (mu - lsl) / (half * sigma) if lsl is not None else nan
    upper = (usl - mu) / (half * sigma) if usl is not None else nan
    spread = (usl - lsl) / (tolerance * sigma) if lsl is not None and usl is not None else nan
    sides = [x for x in (lower, upper) if not math.isnan(x)]
    below = tail((mu - lsl) / sigma) if lsl is not None else nan
    above = tail((usl - mu) / sigma) if usl is not None else nan
    p = sum(x for x in (below, above) if not math.isnan(x))
    z = {
        "bench": -normal.inv_cdf(p) if 0 < p < 1 else nan,
        "lsl": (mu - lsl) / sigma if lsl is not None else nan,
        "usl": (usl - mu) / sigma if usl is not None else nan,
    }
    return {"spread": spread, "lower": lower, "upper": upper, "k": min(sides)}, {"below": 1e6 * below, "above": 1e6 * above, "total": 1e6 * p}, z


def cpm_of(data):
    """Cpm: the distance from the target to the nearer limit over half the spread, the spread
    measured around the target as √(Σ(x − T)²/N)."""
    if target is None or data.size == 0:
        return nan
    tau = math.sqrt(np.sum((data - target) ** 2) / data.size)
    room = [d for d in ((target - lsl) if lsl is not None else None, (usl - target) if usl is not None else None) if d is not None]
    return min(room) / (tolerance / 2 * tau) if tau > 0 else nan"#;

pub const INTERVALS: &str = r#"def intervals(indices, dof, n, mean, sd):
    """Confidence intervals (or lower bounds): chi-square for Cp and Pp, and for Cpm with
    ν = N(1 + a²)²/(1 + 2a²), a = (x̄ − T)/s; the normal approximation of Bissell (1990) for Cpk and
    Ppk, ± z·√(1/((K/2)²N) + C²/(2ν)). ν is set by how σ within was estimated, and is N − 1 overall."""
    alpha = (1 - confidence) / (2 if sides == "two" else 1)
    z = normal.inv_cdf(1 - alpha)

    def spread(value, nu):
        if math.isnan(value) or not nu > 0:
            return None
        upper = value * math.sqrt(stats.chi2.ppf(1 - alpha, nu) / nu) if sides == "two" else nan
        return [value * math.sqrt(stats.chi2.ppf(alpha, nu) / nu), upper]

    def nearer(value, nu):
        if math.isnan(value) or not nu > 0:
            return None
        e = z * math.sqrt(1 / ((tolerance / 2) ** 2 * n) + value**2 / (2 * nu))
        return [value - e, value + e if sides == "two" else nan]

    estimated = historical["sigma"] is None
    out = {
        "Cp": spread(indices["Cp"], dof["within"]) if estimated else None,
        "Cpk": nearer(indices["Cpk"], dof["within"]) if estimated else None,
        "Pp": spread(indices["Pp"], dof["overall"]),
        "Ppk": nearer(indices["Ppk"], dof["overall"]),
        "Cpm": None,
    }
    if not math.isnan(indices["Cpm"]) and sd > 0:
        a2 = ((mean - target) / sd) ** 2
        out["Cpm"] = spread(indices["Cpm"], n * (1 + a2) ** 2 / (1 + 2 * a2))
    return out"#;

pub const KNOWN_FOR_CHARTS: &str = r#"def known(name, stage):
    """The charts use the same historical mean and σ as the indices."""
    return historical[name]


def tests_for(statistic):
    """All 8 tests on Xbar and I charts; tests 1 to 4 on the others."""
    return {test: k for test, k in tests.items() if statistic in ("xbar", "i") or test <= 4}"#;

/// Placeholders: `data`, `panels_json`, `LAST_SUBGROUPS`.
pub const SUMMARY_TEMPLATE: &str = r#"
# ——— The capability summary ———
# The control charts, as Stat › Control Charts draws them.
panels, stages, sizes, _, _ = chart_of(${data})
charts = {}
for statistic in ${panels_json}:
    p = panels[statistic]
    failed = special_causes(p, [0], tests_for(statistic))
    charts[statistic] = {"values": p["values"], "center": p["center"], "ucl": p["ucl"], "lcl": p["lcl"], "tests": failed}
# The normality test and the probability plot: each value at its median rank (i − 0.3)/(n + 0.4).
a2, (p_value, bound) = nan, (nan, None)
if N >= 3 and sd_overall > 0:
    a2 = anderson_darling(data, mean, sd_overall)
    p_value, bound = anderson_darling_p(a2, N)
result["summary"] = {
    "panels": charts,
    "stages": stages,
    "sizes": sizes,
    "A2": a2,
    "P": p_value,
    "bound": bound,
    "sorted": data,
    "percent": 100 * (np.arange(1, N + 1) - 0.3) / (N + 0.4),
    "last": {"start": max(0, len(groups) - ${LAST_SUBGROUPS}), "subgroups": groups[-${LAST_SUBGROUPS}:]},
}
for statistic, chart in charts.items():
    for test, points in chart["tests"].items():
        if points:
            print(f"  {statistic.upper()} chart, test {test} failed at points: {', '.join(str(i + 1) for i in points)}")
print(f"  Anderson-Darling: A² {a2:.4f}, P-value {'*' if math.isnan(p_value) else (bound or '') + format(p_value, '.3f')}")
"#;

/// Placeholders: `estimate`, `chart_name`, `sigma_line`, `tests`.
pub const CHART_SETTINGS: &str = r#"# The summary's control charts estimate σ ${estimate}, as
# an ${chart_name} chart would; tests for special causes, with their K (Minitab's numbering).
${sigma_line}tests = ${tests}
"#;

/// Placeholders: `title`, `scipy_note`, `scipy_import`, `name`, `name_json`, `subgroups`, `decimals`, `lsl`, `usl`, `target`, `method_json`, `unbiased`, `mean`, `sigma`, `tolerance`, `confidence`, `sides_json`, `chartSettings`, `functions`, `intervals_call`, `summary`.
pub const CAPABILITY_CODE: &str = r#"# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy${scipy_note}; with matplotlib installed, it also draws the histogram.
import math
from statistics import NormalDist

import numpy as np
${scipy_import}
nan = float("nan")
normal = NormalDist()

# The measurements of ${name}, in subgroups in time order; nan marks a missing value (*).
name = ${name_json}
subgroups = [
${subgroups}
]
# Decimals the data are recorded to, which sets the narrowest histogram bar.
decimals = ${decimals}
# Specification limits and target; None where there is none.
lsl, usl, target = ${lsl}, ${usl}, ${target}
# How σ within is estimated: "pooled", "rbar" or "sbar" from subgroups; from single values in time
# order, "average-mr", "median-mr" or "mssd" (moving ranges and successive differences of 2).
within_method = ${method_json}
# Divide by the unbiasing constants: c4 for the pooled standard deviation and Sbar, c4' for MSSD.
unbiased = ${unbiased}
# Known values to use instead of the estimates (None estimates them): the mean for every index,
# σ for the within indices.
historical = {"mean": ${mean}, "sigma": ${sigma}}
# The process spread, in standard deviations, that the indices compare with the tolerance.
tolerance = ${tolerance}
# Confidence intervals for the indices: a level (None for none), and "two" for two-sided
# intervals or "lower" for lower bounds.
confidence, sides = ${confidence}, ${sides_json}
${chartSettings}

${functions}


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


groups = [np.array([v for v in g if not math.isnan(v)]) for g in subgroups]
in_square_range([v for g in groups for v in g])
if target is not None and ((lsl is not None and target < lsl) or (usl is not None and target > usl)):
    raise ValueError(f"The target, {target}, lies outside the specification limits: Cpm measures how close the process stays to a target between them.")
individuals = all(g.size <= 1 for g in groups)
values = np.array([g[0] if g.size else nan for g in groups])
data = np.sort(np.concatenate([np.array([])] + groups))
N = data.size
mean, sd_overall = mean_sd(data)
sd_within, dof_within = sigma_within_and_dof(groups, values)
mu = mean if historical["mean"] is None else historical["mean"]
if historical["sigma"] is not None:
    sd_within = historical["sigma"]
within, ppm_within, z_within = capability(mu, sd_within)
overall, ppm_overall, z_overall = capability(mu, sd_overall)
indices = {
    "Cp": within["spread"], "CPL": within["lower"], "CPU": within["upper"], "Cpk": within["k"],
    "Pp": overall["spread"], "PPL": overall["lower"], "PPU": overall["upper"], "Ppk": overall["k"],
    "Cpm": cpm_of(data),
}
# Observed: values beyond a limit; a value equal to a limit is within the specification.
observed = {
    "below": 1e6 * np.sum(data < lsl) / N if lsl is not None and N else nan,
    "above": 1e6 * np.sum(data > usl) / N if usl is not None and N else nan,
}
observed["total"] = sum(v for v in observed.values() if not math.isnan(v)) if N else nan
dof = {"within": dof_within, "overall": N - 1 if N > 1 else nan}

result = {
    "N": N,
    "N*": sum(len(g) for g in subgroups) - N,
    "subgroups": len(groups),
    "individuals": individuals,
    "mean": mean,
    "sigma": {"within": sd_within, "overall": sd_overall},
    "dof": dof,
    "indices": indices,
    "intervals": ${intervals_call},
    "z": {"within": z_within, "overall": z_overall},
    "ppm": {"observed": observed, "within": ppm_within, "overall": ppm_overall},
    "bins": histogram(data, 10.0**-decimals),
}

print(f"{name}: N {N}, mean {mean:.6g}, StDev(Within) {sd_within:.6g}, StDev(Overall) {sd_overall:.6g}")
print("  " + ", ".join(f"{key} {value:.2f}" for key, value in indices.items() if not math.isnan(value)))
print(f"  PPM total: observed {observed['total']:.2f}, expected overall {ppm_overall['total']:.2f}, expected within {ppm_within['total']:.2f}")
${summary}
try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None and N > 1:
    edges = result["bins"]["edges"]
    width = edges[1] - edges[0]
    fig, ax = plt.subplots()
    ax.bar(edges[:-1], result["bins"]["counts"], width=width, align="edge", edgecolor="white")
    marks = [v for v in (lsl, usl, target) if v is not None]
    lo, hi = min([data[0]] + marks), max([data[-1]] + marks)
    x = np.linspace(lo - 0.05 * (hi - lo), hi + 0.05 * (hi - lo), 400)
    for sigma, style, label in ((sd_overall, "-", "Overall"), (sd_within, "--", "Within")):
        if sigma > 0:
            ax.plot(x, N * width * np.exp(-0.5 * ((x - mu) / sigma) ** 2) / (sigma * math.sqrt(2 * math.pi)), style, label=label)
    for value, label in ((lsl, "LSL"), (target, "Target"), (usl, "USL")):
        if value is not None:
            ax.axvline(value, linestyle=":", color="green" if label == "Target" else "red")
            ax.annotate(label, (value, 1), xycoords=("data", "axes fraction"), ha="center", va="bottom")
    ax.set_xlabel(name)
    ax.legend()
    ax.set_title(f"Capability histogram of {name}", pad=18)
    plt.show()
"#;

/// `SUMMARY`: the capability summary's charts and normality test.
fn summary_code(chart: &str) -> String {
    let panels: [&str; 2] = if chart == "i-mr" { ["i", "mr"] } else { ["xbar", if chart == "xbar-r" { "r" } else { "s" }] };
    let data = if chart == "i-mr" { r#"{"values": values, "stages": [0]}"# } else { r#"{"subgroups": subgroups, "stages": [0]}"# };
    fill(SUMMARY_TEMPLATE, &[("data", data), ("panels_json", &json_texts(&panels)), ("LAST_SUBGROUPS", &LAST_SUBGROUPS.to_string())])
}

/// `capabilityCode`.
pub fn capability_code(parts: &CapabilityCodeParts) -> String {
    let intervals = parts.confidence != "None";
    let summary = parts.summary.as_ref();
    let charts = summary.map(|summary| {
        [
            STAGE_BOUNDS,
            KNOWN_FOR_CHARTS,
            PANEL,
            SPECIAL_CAUSES,
            if summary.chart == "i-mr" { INDIVIDUALS_CHART } else { SUBGROUP_CHART },
            anderson_darling_code().trim_end(),
        ]
        .join("\n\n\n")
    });
    let functions = [
        RANGE_CONSTANTS,
        C4,
        WITHIN_SIGMA,
        C4_MSSD,
        SIGMA_WITHIN,
        MOMENTS_CODE.trim_end(),
        BINS_CODE.trim_end(),
        CAPABILITY,
        if intervals { INTERVALS } else { "" },
        charts.as_deref().unwrap_or(""),
    ]
    .into_iter()
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join("\n\n\n");
    let chart_settings = summary.map_or_else(String::new, |summary| {
        let i_mr = summary.chart == "i-mr";
        let xbar_r = summary.chart == "xbar-r";
        let estimate = if i_mr {
            "by the average moving range".to_owned()
        } else {
            format!("by {}", if xbar_r { r#""rbar" (subgroups of up to 8 values)"# } else { r#""sbar" (subgroups of more than 8 values)"# })
        };
        fill(
            CHART_SETTINGS,
            &[
                ("estimate", &estimate),
                (
                    "chart_name",
                    if i_mr {
                        "I-MR"
                    } else if xbar_r {
                        "Xbar-R"
                    } else {
                        "Xbar-S"
                    },
                ),
                (
                    "sigma_line",
                    &if i_mr { String::new() } else { format!("sigma_method = {}\n", json_text(if xbar_r { "rbar" } else { "sbar" })) },
                ),
                ("tests", summary.tests),
            ],
        )
    });
    fill(
        CAPABILITY_CODE,
        &[
            ("title", parts.title),
            ("scipy_note", if intervals { " (and SciPy, for the confidence intervals)" } else { "" }),
            ("scipy_import", if intervals { "from scipy import stats\n" } else { "" }),
            ("name", parts.name),
            ("name_json", &json_text(parts.name)),
            ("subgroups", parts.subgroups),
            ("decimals", &parts.decimals.to_string()),
            ("lsl", parts.lsl),
            ("usl", parts.usl),
            ("target", parts.target),
            ("method_json", &json_text(parts.method)),
            ("unbiased", py_bool(parts.unbiased)),
            ("mean", parts.mean),
            ("sigma", parts.sigma),
            ("tolerance", parts.tolerance),
            ("confidence", parts.confidence),
            ("sides_json", &json_text(parts.sides)),
            ("chartSettings", &chart_settings),
            ("functions", &functions),
            ("intervals_call", if intervals { "intervals(indices, dof, N, mean, sd_overall)" } else { "None" }),
            ("summary", &summary.map_or_else(String::new, |summary| summary_code(summary.chart))),
        ],
    )
}
