//! v1's `controlPython.ts`: the Python behind the control charts. One script per run, holding only
//! the parts its chart needs, so Show code stays readable and runs on its own with Python 3 and NumPy.

use super::{fill, json_text, json_texts};

/// `ControlCodeParts`.
pub struct ControlCodeParts<'a> {
    pub title: &'a str,
    pub chart: &'a str,
    /// "subgroups", "individuals" or "attributes".
    pub family: &'a str,
    pub panels: &'a [&'a str],
    /// The `charts` dictionary's entries.
    pub data: &'a str,
    /// The `tests` dictionary, such as {1: 3, 2: 9}.
    pub tests: &'a str,
    pub sigma: &'a str,
    /// Python lists of historical values, one for all stages or one per stage (None to estimate).
    pub mean: &'a str,
    pub sd: &'a str,
}

pub const RANGE_CONSTANTS: &str = r#"def range_constants(n, _cache={}):
    """d2 and d3: the mean and standard deviation of the range of n values from a normal distribution
    with standard deviation 1. With Φ the normal CDF, E[W] = ∫ 1 − Φ(x)ⁿ − (1 − Φ(x))ⁿ dx and
    E[W²] = 2 ∫∫ 1 − Φ(x + w)ⁿ − (1 − Φ(x))ⁿ + (Φ(x + w) − Φ(x))ⁿ dw dx over w > 0 (Tippett, 1925),
    worked out on a grid fine enough for 12 significant digits (d2(2) = 2/√π = 1.128379…)."""
    if n not in _cache:
        cdf = np.vectorize(lambda t: 0.5 * math.erfc(-t / math.sqrt(2)), otypes=[float])
        h = 0.1
        x = np.arange(-12, 12 + h / 2, h)
        F, S = cdf(x), cdf(-x)
        d2 = h * np.sum(1 - F**n - S**n)
        nodes, weights = np.polynomial.legendre.leggauss(100)
        w, weights = (nodes + 1) * 10, weights * 10
        Fw = cdf(x[None, :] + w[:, None])
        ew2 = 2 * np.sum(weights * h * np.sum(1 - Fw**n - S**n + (Fw - F) ** n, axis=1))
        _cache[n] = (float(d2), math.sqrt(ew2 - d2 * d2))
    return _cache[n]"#;

pub const C4: &str = r#"def c4(n):
    """E[S]/σ for samples of n values from a normal distribution. Past 1,000 values the two
    log-gammas would cancel, so Γ(a + ½)/Γ(a), a = (n − 1)/2, is taken from its asymptotic series."""
    if n > 1000:
        a = (n - 1) / 2
        w = 1 / (a * a)
        series = (-1 / 8 + w * (1 / 192 + w * (-1 / 640 + w * (17 / 14336 + w * (-31 / 18432 + w * (691 / 180224)))))) / a
        return math.sqrt(1 / a) * math.exp(0.5 * math.log(a) + series)
    return math.sqrt(2 / (n - 1)) * math.exp(math.lgamma(n / 2) - math.lgamma((n - 1) / 2))"#;

pub const WITHIN_SIGMA: &str = r#"def within_sigma(groups, method):
    """σ within subgroups from the subgroups with 2 or more values, each subgroup weighted as in
    common quality software's methods for unequal sizes: Rbar (weights d2²/d3²), Sbar (weights c4²/(1 − c4²)) or
    the pooled standard deviation divided by c4(d + 1), d its degrees of freedom."""
    groups = [g for g in groups if g.size >= 2]
    if not groups:
        return nan
    n = np.array([g.size for g in groups])
    if method == "rbar":
        d2, d3 = np.array([range_constants(k) for k in n]).T
        ranges = np.array([np.ptp(g) for g in groups])
        f = d2**2 / d3**2
        return float(np.sum(f * ranges / d2) / np.sum(f))
    if method == "sbar":
        c = np.array([c4(k) for k in n])
        s = np.array([g.std(ddof=1) for g in groups])
        h = c**2 / (1 - c**2)
        return float(np.sum(h * s / c) / np.sum(h))
    dof = int(np.sum(n - 1))
    pooled = math.sqrt(sum(np.sum((g - g.mean()) ** 2) for g in groups) / dof)
    return pooled / c4(dof + 1)"#;

pub const STAGE_BOUNDS: &str = r#"def stage_bounds(starts, length):
    """Each stage's points, as (first, past the last)."""
    edges = list(starts) + [length]
    return list(zip(edges[:-1], edges[1:]))"#;

pub const KNOWN: &str = r#"def known(name, stage):
    """The historical value for a stage: one value for all stages or one per stage; None to estimate."""
    values = historical[name]
    value = values[stage] if len(values) > 1 else values[0]
    return None if value is None else float(value)"#;

pub const PANEL: &str = r#"def panel(values, center, sd, lower=None, upper=None):
    """A chart's points with the center line and 3-sigma limits, sd being each point's standard
    deviation. Limits stop where the statistic cannot go: 0 for ranges and counts, 1 for a proportion."""
    values, center, sd = (np.asarray(a, dtype=float) for a in (values, center, sd))
    ucl, lcl = center + 3 * sd, center - 3 * sd
    if lower is not None:
        lcl = np.maximum(lcl, lower)
    if upper is not None:
        ucl = np.minimum(ucl, upper)
    return {"values": values, "center": center, "ucl": ucl, "lcl": lcl, "sd": sd}"#;

pub const SPECIAL_CAUSES: &str = r#"def special_causes(p, starts, chosen):
    """The points (counting from 0) that fail each chosen test, stage by stage. A point fails when it
    completes the pattern, and every later point fails while the pattern goes on. z is a point's
    distance from the center line in standard deviations; missing points are passed over. A point
    on the center line is on neither side, and equal neighbours neither rise nor fall."""
    values = p["values"]
    with np.errstate(invalid="ignore", divide="ignore"):
        z = (values - p["center"]) / p["sd"]
    failed = {test: [] for test in chosen}
    for a, b in stage_bounds(starts, values.size):
        points = [i for i in range(a, b) if math.isfinite(z[i])]
        for k, i in enumerate(points):
            for test, K in chosen.items():
                window = K + 1 if test in (3, 4, 5, 6) else K
                last = points[max(0, k - window + 1) : k + 1]
                zs = np.array([z[j] for j in last])
                steps = np.diff([values[j] for j in last])
                if test == 1:  # 1 point more than K standard deviations from the center line
                    hit = abs(z[i]) > K
                elif test in (5, 6):  # K out of K + 1 points more than 2 (test 5) or 1 (test 6) σ away, same side
                    zone = 2 if test == 5 else 1
                    hit = any(side * z[i] > zone and np.sum(side * zs > zone) >= K for side in (1, -1))
                elif len(last) < window:
                    hit = False
                elif test == 2:  # K points in a row on the same side of the center line
                    hit = bool(np.all(zs > 0) or np.all(zs < 0))
                elif test == 3:  # K points in a row, each increasing (or each decreasing) from the one before
                    hit = bool(np.all(steps > 0) or np.all(steps < 0))
                elif test == 4:  # K points in a row, each turning the other way from the one before
                    hit = bool(np.all(steps != 0) and np.all(np.sign(steps[1:]) == -np.sign(steps[:-1])))
                elif test == 7:  # K points in a row within 1 σ of the center line, either side
                    hit = bool(np.all(np.abs(zs) < 1))
                else:  # test 8: K points in a row more than 1 σ from the center line, either side
                    hit = bool(np.all(np.abs(zs) > 1))
                if hit:
                    failed[test].append(i)
    return failed"#;

pub const SUBGROUP_CHART: &str = r#"def chart_of(data):
    """Xbar, R and S points, with μ and σ worked out stage by stage. The Xbar center line is the mean
    of all observations; its limits are μ ± 3σ/√n. The R chart's are d2·σ ± 3·d3·σ and the S
    chart's c4·σ ± 3·σ·√(1 − c4²), both for each subgroup's own size n."""
    groups = [np.array([v for v in g if not math.isnan(v)]) for g in data["subgroups"]]
    sizes = np.array([g.size for g in groups])
    count = len(groups)
    values = {key: np.full(count, nan) for key in ("xbar", "r", "s")}
    center = {key: np.full(count, nan) for key in ("xbar", "r", "s")}
    sd = {key: np.full(count, nan) for key in ("xbar", "r", "s")}
    stages = []
    for k, (a, b) in enumerate(stage_bounds(data["stages"], count)):
        observations = np.concatenate([np.array([])] + groups[a:b])
        mu = known("mean", k)
        if mu is None:
            mu = observations.mean() if observations.size else nan
        sigma = known("sigma", k)
        if sigma is None:
            sigma = within_sigma(groups[a:b], sigma_method)
        stages.append({"start": a, "mean": mu, "sigma": sigma})
        for i in range(a, b):
            n, g = sizes[i], groups[i]
            if n == 0:
                continue
            values["xbar"][i], center["xbar"][i], sd["xbar"][i] = g.mean(), mu, sigma / math.sqrt(n)
            if n >= 2:
                d2, d3 = range_constants(n)
                values["r"][i], center["r"][i], sd["r"][i] = np.ptp(g), d2 * sigma, d3 * sigma
                values["s"][i], center["s"][i], sd["s"][i] = g.std(ddof=1), c4(n) * sigma, sigma * math.sqrt(1 - c4(n) ** 2)
    panels = {
        "xbar": panel(values["xbar"], center["xbar"], sd["xbar"]),
        "r": panel(values["r"], center["r"], sd["r"], lower=0),
        "s": panel(values["s"], center["s"], sd["s"], lower=0),
    }
    observed = int(sizes.sum())
    return panels, stages, sizes, observed, sum(len(g) for g in data["subgroups"]) - observed"#;

pub const INDIVIDUALS_CHART: &str = r#"def chart_of(data):
    """Individual values and moving ranges of 2, with μ and σ worked out stage by stage: σ is the
    average moving range divided by d2(2). A moving range needs both of its values, in one stage.
    The I chart's limits are μ ± 3σ; the MR chart's d2·σ ± 3·d3·σ, with d2 and d3 for 2 values."""
    x = np.array(data["values"], dtype=float)
    mr = np.full(x.size, nan)
    center = {key: np.full(x.size, nan) for key in ("i", "mr")}
    sd = {key: np.full(x.size, nan) for key in ("i", "mr")}
    d2, d3 = range_constants(2)
    stages = []
    for k, (a, b) in enumerate(stage_bounds(data["stages"], x.size)):
        mr[a + 1 : b] = np.abs(np.diff(x[a:b]))
        values, ranges = x[a:b][~np.isnan(x[a:b])], mr[a:b][~np.isnan(mr[a:b])]
        mu = known("mean", k)
        if mu is None:
            mu = values.mean() if values.size else nan
        sigma = known("sigma", k)
        if sigma is None:
            sigma = ranges.mean() / d2 if ranges.size else nan
        stages.append({"start": a, "mean": mu, "sigma": sigma})
        center["i"][a:b], sd["i"][a:b] = mu, sigma
        center["mr"][a + 1 : b], sd["mr"][a + 1 : b] = d2 * sigma, d3 * sigma
    panels = {"i": panel(x, center["i"], sd["i"]), "mr": panel(mr, center["mr"], sd["mr"], lower=0)}
    observed = int(np.sum(~np.isnan(x)))
    return panels, stages, None, observed, x.size - observed"#;

pub const POINT_P: &str = r#"            # Proportion defective: p ± 3·√(p(1 − p)/n), between 0 and 1.
            values[i], center[i], sd[i], upper[i] = x[i] / n[i], rate, math.sqrt(rate * (1 - rate) / n[i]), 1"#;

pub const POINT_NP: &str = r#"            # Number defective: n·p ± 3·√(n·p(1 − p)), between 0 and n.
            values[i], center[i], sd[i], upper[i] = x[i], n[i] * rate, math.sqrt(n[i] * rate * (1 - rate)), n[i]"#;

pub const POINT_C: &str = r#"            # Defects per subgroup: c ± 3·√c, from 0.
            values[i], center[i], sd[i] = x[i], rate, math.sqrt(rate)"#;

pub const POINT_U: &str = r#"            # Defects per unit: u ± 3·√(u/n), from 0.
            values[i], center[i], sd[i] = x[i] / n[i], rate, math.sqrt(rate / n[i])"#;

/// Placeholders: `chart_upper`, `rateName`, `sizes_note`, `point`, `chart_json`, `upper_arg`.
pub const ATTRIBUTE_CHART_TEMPLATE: &str = r#"def chart_of(data):
    """${chart_upper} chart points, with the ${rateName} worked out stage by stage from all
    the stage's counts${sizes_note}."""
    x = np.array(data["counts"], dtype=float)
    n = np.array(data["sizes"], dtype=float) if "sizes" in data else np.ones(x.size)
    usable = ~np.isnan(x) & ~np.isnan(n) & (n > 0)
    # A count is never below 0, and a P or NP chart's defectives never more than the items inspected.
    for i in np.flatnonzero(usable):
        if x[i] < 0:
            raise ValueError(f"Subgroup {i + 1} has a count of {x[i]:g}, below 0: a count of defectives or defects can't be negative.")
        if ${chart_json} in ("p", "np") and x[i] > n[i]:
            raise ValueError(f"Subgroup {i + 1} counts {x[i]:g} defectives out of {n[i]:g} items: a P or NP chart's count can't be larger than its subgroup size.")
    values, center, sd, upper = (np.full(x.size, nan) for _ in range(4))
    stages = []
    for k, (a, b) in enumerate(stage_bounds(data["stages"], x.size)):
        ok = usable[a:b]
        rate = known("mean", k)
        if rate is None:
            units = n[a:b][ok].sum()
            rate = x[a:b][ok].sum() / units if units > 0 else nan
        stages.append({"start": a, "mean": rate, "sigma": nan})
        for i in range(a, b):
            if not usable[i]:
                continue
${point}
    panels = {${chart_json}: panel(values, center, sd, lower=0${upper_arg})}
    observed = int(np.sum(usable))
    return panels, stages, (n if "sizes" in data else None), observed, x.size - observed"#;

/// Placeholders: `title`, `dataComment`, `data`, `tests`, `sigma_method`, `historicalComment`, `mean`, `sigma_entry`, `functions`, `panels_json`, `names_json`.
pub const CONTROL_CODE: &str = r#"# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy; with matplotlib installed, it also draws the chart.
import math

import numpy as np

nan = float("nan")

${dataComment}
# "stages" lists where each stage starts, counting points from 0.
charts = {
${data}
}
# Tests for special causes, with their K: test 1 flags a point more than K standard deviations
# from the center line, test 2 K points in a row on one side, and so on (the usual numbering).
tests = ${tests}
${sigma_method}${historicalComment}
historical = {"mean": ${mean}${sigma_entry}}


${functions}


def tests_for(statistic):
    """All 8 tests on Xbar and I charts; tests 1 to 4 on the others."""
    return {test: K for test, K in tests.items() if statistic in ("xbar", "i") or test <= 4}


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


result = {}
for name, data in charts.items():
    if "subgroups" in data:
        in_square_range([v for g in data["subgroups"] for v in g if v is not None])
    elif "values" in data:
        in_square_range([v for v in data["values"] if v is not None])
    panels, stages, sizes, observed, missing = chart_of(data)
    shown = {}
    for statistic in ${panels_json}:
        p = panels[statistic]
        failed = special_causes(p, data["stages"], tests_for(statistic))
        shown[statistic] = {"values": p["values"], "center": p["center"], "ucl": p["ucl"], "lcl": p["lcl"], "tests": failed}
    result[name] = {"N": observed, "N*": missing, "sizes": sizes, "stages": stages, "panels": shown}

names = ${names_json}
for name, row in result.items():
    for stage in row["stages"]:
        estimate = f"center {stage['mean']:.6g}" + (f", sigma {stage['sigma']:.6g}" if math.isfinite(stage["sigma"]) else "")
        print(f"{name}, from point {stage['start'] + 1}: {estimate}")
    for statistic, p in row["panels"].items():
        for test, points in p["tests"].items():
            if points:
                print(f"  {names[statistic]}, test {test} failed at points: {', '.join(str(i + 1) for i in points)}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    for name, row in result.items():
        fig, axes = plt.subplots(len(row["panels"]), 1, squeeze=False, sharex=True)
        for ax, (statistic, p) in zip(axes[:, 0], row["panels"].items()):
            x = np.arange(1, p["values"].size + 1)
            ax.plot(x, p["values"], "o-", color="black", markersize=3)
            for line, color in ((p["ucl"], "red"), (p["center"], "green"), (p["lcl"], "red")):
                ax.step(x, line, where="mid", color=color)
            flagged = sorted({i for points in p["tests"].values() for i in points})
            ax.plot(x[flagged], p["values"][flagged], "s", color="red")
            ax.set_ylabel(names[statistic])
        axes[0, 0].set_title(f"${title} of {name}")
    plt.show()
"#;

/// `COMMON`.
fn common() -> String {
    [STAGE_BOUNDS, KNOWN, PANEL, SPECIAL_CAUSES].join("\n\n\n")
}

/// `ATTRIBUTE_CHART`: the points of a P, NP, C or U chart.
pub fn attribute_chart(chart: &str) -> String {
    let point = match chart {
        "p" => POINT_P,
        "np" => POINT_NP,
        "c" => POINT_C,
        _ => POINT_U,
    };
    let rate_name = match chart {
        "p" | "np" => "proportion defective",
        "c" => "mean count",
        _ => "mean count per unit",
    };
    fill(
        ATTRIBUTE_CHART_TEMPLATE,
        &[
            ("chart_upper", &chart.to_uppercase()),
            ("rateName", rate_name),
            ("sizes_note", if chart == "c" { "" } else { " and subgroup sizes" }),
            ("point", point),
            ("chart_json", &json_text(chart)),
            ("upper_arg", if chart == "p" || chart == "np" { ", upper=upper" } else { "" }),
        ],
    )
}

/// `NAMES`: each panel's name.
fn panel_name(panel: &str) -> &'static str {
    match panel {
        "xbar" => "Xbar chart",
        "r" => "R chart",
        "s" => "S chart",
        "i" => "I chart",
        "mr" => "MR chart",
        "p" => "P chart",
        "np" => "NP chart",
        "c" => "C chart",
        _ => "U chart",
    }
}

/// `controlCode`.
pub fn control_code(parts: &ControlCodeParts) -> String {
    let (family, chart) = (parts.family, parts.chart);
    let data_comment = match family {
        "subgroups" => "# Each chart's subgroups in time order; nan marks a missing value (*).".to_owned(),
        "individuals" => "# Each chart's values in time order; nan marks a missing value (*).".to_owned(),
        _ => format!(
            "# Each chart's counts{} in time order; nan marks a missing value (*).",
            if chart == "c" { "" } else { " and subgroup sizes" }
        ),
    };
    let historical_comment = if family == "attributes" {
        format!(
            "# A known {} to use instead of the estimate: one value for all stages, or one per stage (None estimates it).",
            if chart == "p" || chart == "np" { "proportion defective" } else { "mean count" }
        )
    } else {
        "# Known values to use instead of estimates: one value for all stages, or one per stage (None estimates it).".to_owned()
    };
    let chart_code = match family {
        "subgroups" => SUBGROUP_CHART.to_owned(),
        "individuals" => INDIVIDUALS_CHART.to_owned(),
        _ => attribute_chart(chart),
    };
    let functions = [
        if family != "attributes" { RANGE_CONSTANTS } else { "" },
        if family == "subgroups" { C4 } else { "" },
        if family == "subgroups" { WITHIN_SIGMA } else { "" },
        &common(),
        &chart_code,
    ]
    .into_iter()
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join("\n\n\n");
    let sigma_method = if family == "subgroups" {
        format!("# How σ within subgroups is estimated: \"rbar\", \"sbar\" or \"pooled\".\nsigma_method = {}\n", json_text(parts.sigma))
    } else {
        String::new()
    };
    let sigma_entry = if family == "attributes" { String::new() } else { format!(", \"sigma\": {}", parts.sd) };
    let names = format!(
        "{{{}}}",
        parts.panels.iter().map(|panel| format!("{}:{}", json_text(panel), json_text(panel_name(panel)))).collect::<Vec<_>>().join(",")
    );
    fill(
        CONTROL_CODE,
        &[
            ("title", parts.title),
            ("dataComment", &data_comment),
            ("data", parts.data),
            ("tests", parts.tests),
            ("sigma_method", &sigma_method),
            ("historicalComment", &historical_comment),
            ("mean", parts.mean),
            ("sigma_entry", &sigma_entry),
            ("functions", &functions),
            ("panels_json", &json_texts(parts.panels)),
            ("names_json", &names),
        ],
    )
}
