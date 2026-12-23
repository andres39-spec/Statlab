//! v1's `runChart.ts`, its build half: Stat › Quality Tools › Run chart, the data in time order
//! around their median, with the tests for runs about the median and runs up or down.

use serde_json::{Value, json};
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::control_data::{SubgroupData, SubgroupSpec, column_subgroups, row_subgroups};
use super::descriptive::{data_decimals, python_number, python_values, variable_name};
use super::{Built, PythonScript, fill, finite, json_text, values_of};

/// `RunChartSettings`.
#[derive(Clone, Debug)]
pub struct RunChartSettings {
    /// "column" or "rows".
    pub layout: String,
    /// Column layout: one chart per column. Rows layout: the columns that hold one subgroup per row (one chart).
    pub columns: Vec<usize>,
    /// Column layout: the subgroup size (1 for single values) or a subgroup ID column.
    pub subgroup: SubgroupSpec,
    /// "mean" or "median".
    pub plot: String,
}

/// A number or null, as the Rust engine reads it (`asNumber`).
pub(crate) fn as_number(value: &CellValue) -> Value {
    finite(value).map_or(Value::Null, |x| json!(x))
}

/// The sets a run chart or chunky-data check draws from: each column, or the columns across rows.
pub(crate) fn sets_of(
    worksheet: &Worksheet,
    layout: &str,
    columns: &[usize],
    subgroup: SubgroupSpec,
    regional: Regional,
) -> Vec<(String, Vec<CellValue>, SubgroupData)> {
    if layout == "rows" {
        vec![(
            columns.iter().map(|&index| variable_name(worksheet, index)).collect::<Vec<_>>().join(", "),
            columns.iter().flat_map(|&index| values_of(worksheet, index).iter().cloned()).collect(),
            row_subgroups(worksheet, columns),
        )]
    } else {
        columns
            .iter()
            .map(|&index| {
                (
                    variable_name(worksheet, index),
                    values_of(worksheet, index).to_vec(),
                    column_subgroups(worksheet, index, subgroup, regional),
                )
            })
            .collect()
    }
}

/// A chart's subgroups as a Python dictionary entry.
pub(crate) fn subgroups_literal(name: &str, subgroups: &[Vec<CellValue>]) -> String {
    let groups = subgroups
        .iter()
        .map(|group| format!("            [{}],", group.iter().map(python_number).collect::<Vec<_>>().join(", ")))
        .collect::<Vec<_>>()
        .join("\n");
    format!("    {}: {{\n        \"subgroups\": [\n{groups}\n        ],\n    }},", json_text(name))
}

/// A chart's single values (each subgroup's first) as a Python dictionary entry.
pub(crate) fn values_literal(name: &str, subgroups: &[Vec<CellValue>]) -> String {
    let values: Vec<CellValue> = subgroups.iter().map(|group| group.first().cloned().flatten()).collect();
    format!("    {}: {{\n        \"values\": [\n{}\n        ],\n    }},", json_text(name), python_values(&values))
}

/// The chart's data as plain values, for the Rust engine (`QualitySeries`).
pub(crate) fn quality_series(name: &str, subgroups: &[Vec<CellValue>], grouped: bool) -> Value {
    if grouped {
        json!({ "name": name, "subgroups": subgroups.iter().map(|group| group.iter().map(as_number).collect::<Vec<_>>()).collect::<Vec<_>>() })
    } else {
        json!({ "name": name, "values": subgroups.iter().map(|group| as_number(&group.first().cloned().flatten())).collect::<Vec<_>>() })
    }
}

/// Placeholders: `data`, `plot_comment`, `plot_json`.
pub const CODE: &str = r#"# Run chart, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy; with matplotlib installed, it also draws the chart.
import math

import numpy as np

nan = float("nan")

# Each chart's data in time order: single values, or subgroups (nan marks a missing value).
charts = {
${data}
}
${plot_comment}
plot = ${plot_json}


def phi(z):
    """P(Z <= z) for a standard normal Z."""
    return 0.5 * math.erfc(-z / math.sqrt(2))


def points_of(chart):
    """The points: each value, or each subgroup's mean or median (nan for a subgroup with no values),
    and the observations behind them."""
    if "values" in chart:
        x = np.array(chart["values"], dtype=float)
        return x, x
    points = []
    for group in chart["subgroups"]:
        g = np.array(group, dtype=float)
        g = g[~np.isnan(g)]
        if g.size == 0:
            points.append(nan)
        elif plot == "median":
            points.append(float(np.median(g)))
        else:
            points.append(math.fsum(g) / g.size)
    return np.array(points), np.array([v for group in chart["subgroups"] for v in group], dtype=float)


def stretches(flags):
    """Runs of equal flags, each as [flag, first, last] (positions counting from 0)."""
    out = []
    for k, flag in enumerate(flags):
        if out and out[-1][0] == flag:
            out[-1][2] = k
        else:
            out.append([flag, k, k])
    return out


def runs_about_median(x, where, median):
    """Runs above and below the median: m points above it, n on or below it (a point on the median
    belongs to the run below), N = m + n, E(R) = 1 + 2mn/N and
    Var(R) = 2mn(2mn − N) / (N²(N − 1)). Fewer runs than expected suggest clustering (p = Φ(Z)),
    more suggest mixtures (p = 1 − Φ(Z))."""
    above = x > median
    N, m = x.size, int(np.sum(above))
    n = N - m
    runs = stretches(above.tolist())
    _, first, last = max(runs, key=lambda run: run[2] - run[1])  # the first of the longest
    expected = 1 + 2 * m * n / N
    variance = 2 * m * n * (2 * m * n - N) / (N * N * (N - 1)) if N > 1 else 0.0
    z = (len(runs) - expected) / math.sqrt(variance) if variance > 0 else None
    return {
        "runs": len(runs),
        "expected": expected,
        "above": m,
        "below": n,
        "on_median": int(np.sum(x == median)),
        "longest": last - first + 1,
        "first": int(where[first]),
        "last": int(where[last]),
        "z": z,
        "clustering": None if z is None else phi(z),
        "mixtures": None if z is None else phi(-z),
    }


def runs_up_down(x, where):
    """Runs up and runs down. A step to an equal value neither rises nor falls, so it is left out:
    the test runs on the points with each repeat of the value before it dropped, N of them.
    E(V) = (2N − 1)/3 and Var(V) = (16N − 29)/90. Fewer runs than expected suggest trends
    (p = Φ(Z)), more suggest oscillation (p = 1 − Φ(Z)). The longest run counts its points, one more
    than its steps. With fewer than two distinct neighbours there is no step to test."""
    if x.size < 2:
        return None
    keep = np.concatenate(([True], np.diff(x) != 0))
    flat = int(np.sum(~keep))
    kept, at = x[keep], where[keep]
    N = kept.size
    if N < 2:
        return {"runs": 0, "expected": 0.0, "flat": flat, "longest": int(x.size), "first": int(where[0]),
                "last": int(where[-1]), "z": None, "trends": None, "oscillation": None}
    runs = stretches((np.diff(kept) > 0).tolist())
    _, first, last = max(runs, key=lambda run: run[2] - run[1])
    expected = (2 * N - 1) / 3
    z = (len(runs) - expected) / math.sqrt((16 * N - 29) / 90)
    return {
        "runs": len(runs),
        "expected": expected,
        "flat": flat,
        "longest": last - first + 2,
        "first": int(at[first]),
        "last": int(at[last + 1]),
        "z": z,
        "trends": phi(z),
        "oscillation": phi(-z),
    }


def run_chart(chart):
    """The points, their median (the center line) and both tests, over the points there are."""
    points, observations = points_of(chart)
    where = np.flatnonzero(~np.isnan(points))
    x = points[where]
    out = {"N": int(np.sum(~np.isnan(observations))), "N*": int(np.sum(np.isnan(observations))), "points": points}
    if x.size == 0:
        return out | {"median": None, "about": None, "updown": None}
    median = float(np.median(x))
    return out | {"median": median, "about": runs_about_median(x, where, median), "updown": runs_up_down(x, where)}


result = {name: run_chart(chart) for name, chart in charts.items()}

p_value = lambda p: "*" if p is None else f"{p:.3f}"
for name, row in result.items():
    about, updown = row["about"], row["updown"]
    if about is None:
        print(f"{name}: no values to plot")
        continue
    print(f"{name}: median {row['median']:.6g}")
    print(f"  Runs about the median: {about['runs']} (expected {about['expected']:.4g}), longest {about['longest']}")
    print(f"    p for clustering {p_value(about['clustering'])}, for mixtures {p_value(about['mixtures'])}")
    if updown is not None:
        print(f"  Runs up or down: {updown['runs']} (expected {updown['expected']:.4g}), longest {updown['longest']}")
        print(f"    p for trends {p_value(updown['trends'])}, for oscillation {p_value(updown['oscillation'])}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    for name, row in result.items():
        fig, ax = plt.subplots()
        x = np.arange(1, row["points"].size + 1)
        ax.plot(x, row["points"], "o-", color="black", markersize=3)
        if row["median"] is not None:
            ax.axhline(row["median"], color="green")
        ax.set_title(f"Run chart of {name}")
    plt.show()
"#;

/// `runChartScript`: the Python behind a run chart.
pub fn run_chart_script(worksheet: &Worksheet, settings: &RunChartSettings, regional: Regional) -> Built {
    let charts: Vec<(String, Vec<CellValue>, SubgroupData, bool)> =
        sets_of(worksheet, &settings.layout, &settings.columns, settings.subgroup, regional)
            .into_iter()
            .map(|(name, values, data)| {
                let grouped = data.subgroups.iter().any(|group| group.len() > 1);
                (name, values, data, grouped)
            })
            .collect();
    let any_grouped = charts.iter().any(|(_, _, _, grouped)| *grouped);
    let data = charts
        .iter()
        .map(
            |(name, _, data, grouped)| {
                if *grouped { subgroups_literal(name, &data.subgroups) } else { values_literal(name, &data.subgroups) }
            },
        )
        .collect::<Vec<_>>()
        .join("\n");
    let plot_comment = if any_grouped {
        r#"# A subgroup's point: its "mean" or its "median"."#
    } else {
        r#"# A subgroup's point: its "mean" or its "median" (single values are plotted as they are)."#
    };
    Built {
        script: PythonScript {
            code: fill(CODE, &[("data", &data), ("plot_comment", plot_comment), ("plot_json", &json_text(&settings.plot))]),
            packages: vec!["numpy"],
        },
        input: json!({
            "charts": charts.iter().map(|(name, _, data, grouped)| quality_series(name, &data.subgroups, *grouped)).collect::<Vec<_>>(),
            "plot": settings.plot,
        }),
        meta: json!({
            "plot": settings.plot,
            "charts": charts.iter().map(|(name, values, data, grouped)| json!({
                "name": name,
                "decimals": data_decimals(values),
                "grouped": grouped,
                "labels": data.labels,
                "rows": data.rows,
                "observations": grouped.then(|| data.subgroups.iter().map(|group| group.iter().map(as_number).collect::<Vec<_>>()).collect::<Vec<_>>()),
            })).collect::<Vec<_>>(),
        }),
    }
}
