//! v1's `relationGraphs.ts`, its build half: Graph › Scatterplot, Matrix plot and Bubble plot, how
//! variables move together.

use serde_json::{Value, json};
use statlab_data::format::display_value;
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Value as Cell, Worksheet};

use super::descriptive::{data_decimals, finite_or_null, python_values, variable_json, variable_name};
use super::graphs::group_index;
use super::python_parts::MOMENTS_CODE;
use super::{Built, Natural, PythonScript, fill, json_text, py_bool, values_of};

/// More groups than this run out of distinct colors and symbols.
pub const MAX_GROUPS: usize = 16;
/// More variables than this make a matrix plot's panels too small to read.
pub const MAX_MATRIX: usize = 10;
/// Bubbles tell groups apart by color alone, and the palette has four.
pub const MAX_BUBBLE_GROUPS: usize = 4;

/// Placeholders: `title`.
pub const HEADER: &str = r#"# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy; with matplotlib installed, it also draws the graph.
import math

import numpy as np

nan = float("nan")
"#;

pub const LINE_CODE: &str = r#"def line_fit(x, y):
    """The least-squares line y = b0 + b1·x, its residual standard deviation S = √(SSE / (n − 2)),
    R² = 1 − SSE / Syy and Pearson's r, worked out from the deviations from the means."""
    out = {"r": nan, "Intercept": nan, "Slope": nan, "S": nan, "R-sq": nan}
    n = x.size
    if n < 2:
        return out
    xm, _ = mean_sd(x)
    ym, _ = mean_sd(y)
    dx, dy = x - xm, y - ym
    sxx, syy, sxy = np.sum(dx * dx), np.sum(dy * dy), np.sum(dx * dy)
    if sxx > 0:
        b1 = sxy / sxx
        e = dy - b1 * dx
        sse = np.sum(e * e)
        out.update({"Intercept": ym - b1 * xm, "Slope": b1})
        if n > 2:
            out["S"] = math.sqrt(sse / (n - 2))
        if syy > 0:
            out["R-sq"] = 1 - sse / syy
            out["r"] = sxy / math.sqrt(sxx * syy)
    return out
"#;

/// Placeholders: `header`, `group_note`, `plots`, `line`, `MOMENTS_CODE`, `LINE_CODE`.
pub const SCATTER_CODE: &str = r#"${header}
# Each graph: y against x${group_note}, row by row; nan marks a missing value (*).
plots = [
${plots}
]
# "none", "linear" (the least-squares line) or "connect" (the points joined from the smallest x).
line = "${line}"


${MOMENTS_CODE}

${LINE_CODE}

def pairs(g):
    x, y = np.array(g["x"], dtype=float), np.array(g["y"], dtype=float)
    keep = ~np.isnan(x) & ~np.isnan(y)
    return x[keep], y[keep], int(x.size - keep.sum())


result = []
for plot in plots:
    groups, missing = [], 0
    for g in plot["groups"]:
        x, y, left_out = pairs(g)
        missing += left_out
        groups.append({"x": x, "y": y, "fit": line_fit(x, y)})
    result.append({"N*": missing, "groups": groups})

for plot, out in zip(plots, result):
    for g, row in zip(plot["groups"], out["groups"]):
        name = plot["y"] if g["group"] is None else f"{plot['y']}, {g['group']}"
        fit = row["fit"]
        print(f"{name} = {fit['Intercept']:.6g} + {fit['Slope']:.6g} {plot['x']} (N {row['x'].size}, r {fit['r']:.4f})")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    for plot, out in zip(plots, result):
        fig, ax = plt.subplots()
        for g, row in zip(plot["groups"], out["groups"]):
            ax.plot(row["x"], row["y"], "o", label=g["group"])
            if line == "linear" and not math.isnan(row["fit"]["Slope"]):
                xs = np.array([row["x"].min(), row["x"].max()])
                ax.plot(xs, row["fit"]["Intercept"] + row["fit"]["Slope"] * xs)
            elif line == "connect":
                order = np.argsort(row["x"], kind="stable")
                ax.plot(row["x"][order], row["y"][order])
        ax.set_xlabel(plot["x"])
        ax.set_ylabel(plot["y"])
    plt.show()
"#;

/// Placeholders: `header`, `group_note`, `columns`, `group_label`, `groups`, `line`, `MOMENTS_CODE`, `LINE_CODE`.
pub const MATRIX_CODE: &str = r#"${header}
# The variables, row by row${group_note}; nan marks a missing value (*).
columns = {
${columns}
}
# Each row's group (${group_label}), numbered from 0.
groups = ${groups}
fit_lines = ${line}


${MOMENTS_CODE}

${LINE_CODE}

names = list(columns)
data = [np.array(columns[name], dtype=float) for name in names]
k = len(names)
group_ids = sorted(set(groups)) if groups is not None else [None]
labels = np.array(groups) if groups is not None else None


def both(i, j, g=None):
    keep = ~np.isnan(data[i]) & ~np.isnan(data[j])
    if g is not None:
        keep &= labels == g
    return data[j][keep], data[i][keep]


# Pearson's r of each pair of variables over the rows that have both (pairwise deletion), and the
# least-squares line of the row variable on the column variable in each group.
result = {"r": [[nan] * k for _ in range(k)], "N": [[0] * k for _ in range(k)], "fits": None}
for i in range(k):
    for j in range(k):
        x, y = both(i, j)
        result["N"][i][j] = x.size
        result["r"][i][j] = 1.0 if i == j and x.size > 1 and np.ptp(x) > 0 else line_fit(x, y)["r"]
if fit_lines:
    result["fits"] = [[None if i == j else [line_fit(*both(i, j, g)) for g in group_ids] for j in range(k)] for i in range(k)]

for i in range(1, k):
    print("  ".join(f"r({names[i]}, {names[j]}) = {result['r'][i][j]:.4f}" for j in range(i)))

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    fig, axes = plt.subplots(k, k, squeeze=False)
    for i in range(k):
        for j in range(k):
            if i == j:
                axes[i][j].text(0.5, 0.5, names[i], ha="center", va="center", transform=axes[i][j].transAxes)
            else:
                axes[i][j].plot(data[j], data[i], "o", markersize=3)
    plt.show()
"#;

/// Placeholders: `header`, `data`, `group_label`, `groups`, `MOMENTS_CODE`, `LINE_CODE`.
pub const BUBBLE_CODE: &str = r#"${header}
# The bubbles, row by row: their position (x, y) and size; nan marks a missing value (*).
${data}
# Each row's group (${group_label}), numbered from 0; None for a row with no group.
groups = ${groups}


${MOMENTS_CODE}

${LINE_CODE}

x, y, size = (np.array(v, dtype=float) for v in (x, y, size))
grouped = groups is not None
has_group = np.array([g is not None for g in groups]) if grouped else np.ones(x.size, dtype=bool)
complete = ~np.isnan(x) & ~np.isnan(y) & ~np.isnan(size) & has_group
# A bubble's area is proportional to its size, so a size must be 0 or more.
keep = complete & (size >= 0)


def describe(v):
    mean, sd = mean_sd(v)
    return {"Mean": mean, "StDev": sd, "Minimum": v.min() if v.size else nan, "Maximum": v.max() if v.size else nan}


result = {
    "rows": np.flatnonzero(keep),
    "x": x[keep],
    "y": y[keep],
    "size": size[keep],
    "N*": int((~complete).sum()),
    "negative": int((complete & ~keep).sum()),
    "r": line_fit(x[keep], y[keep])["r"],
    "stats": {"x": describe(x[keep]), "y": describe(y[keep]), "size": describe(size[keep])},
}

print(f"{keep.sum()} bubbles, {result['N*']} rows with a missing value, {result['negative']} with a negative size; r(x, y) = {result['r']:.4f}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    fig, ax = plt.subplots()
    biggest = result["size"].max() if keep.any() else 1
    order = np.argsort(-result["size"])
    # Marker areas in points², proportional to the size.
    ax.scatter(result["x"][order], result["y"][order], s=900 * result["size"][order] / biggest, alpha=0.5)
    plt.show()
"#;

fn header(title: &str) -> String {
    fill(HEADER, &[("title", title)])
}

/// `variable`: a plotted column's name and decimals.
fn variable(worksheet: &Worksheet, index: usize) -> Value {
    variable_json(&variable_name(worksheet, index), data_decimals(values_of(worksheet, index)))
}

/// `valuesOf`: a column's first `rows` cells, missing past its end.
fn values_up_to(worksheet: &Worksheet, index: usize, rows: usize) -> Vec<CellValue> {
    let values = values_of(worksheet, index);
    (0..rows).map(|row| values.get(row).cloned().flatten()).collect()
}

/// `rowCount`: the length of the longest of the columns.
fn row_count(worksheet: &Worksheet, columns: &[usize]) -> usize {
    columns.iter().map(|&index| values_of(worksheet, index).len()).max().unwrap_or(0)
}

/// `list`: a Python list of values.
fn list(values: &[CellValue]) -> String {
    format!("[\n{}\n    ]", python_values(values))
}

/// `groups.of[row] ?? null`.
fn group_of(of: &[Option<usize>], row: usize) -> Option<usize> {
    of.get(row).copied().flatten()
}

// ——— Scatterplot ———

#[derive(Clone, Debug)]
pub struct ScatterSettings {
    /// The Y columns, each plotted against the X column on its own graph.
    pub ys: Vec<usize>,
    pub x: usize,
    pub group: Option<usize>,
    /// "none", "linear" or "connect".
    pub line: String,
}

/// `scatterScript`: the Python behind Graph › Scatterplot, its meta and the Rust engine's input.
pub fn scatter_script(worksheet: &Worksheet, settings: &ScatterSettings, regional: Regional, natural: Natural) -> Built {
    let groups = group_index(worksheet, settings.group, regional, natural);
    let x = variable(worksheet, settings.x);
    let x_name = variable_name(worksheet, settings.x);
    struct Plot {
        y: Value,
        y_name: String,
        sets: Vec<(Option<String>, Vec<usize>)>,
        xs: Vec<CellValue>,
        ys: Vec<CellValue>,
        ungrouped: usize,
    }
    let plots: Vec<Plot> = settings
        .ys
        .iter()
        .map(|&y_index| {
            let rows = row_count(worksheet, &[y_index, settings.x]);
            let xs = values_up_to(worksheet, settings.x, rows);
            let ys = values_up_to(worksheet, y_index, rows);
            let in_group = |g: Option<usize>| {
                (0..rows).filter(|&row| groups.as_ref().is_none_or(|groups| group_of(&groups.of, row) == g)).collect::<Vec<_>>()
            };
            let sets = match &groups {
                Some(groups) => groups.labels.iter().enumerate().map(|(g, label)| (Some(label.clone()), in_group(Some(g)))).collect(),
                None => vec![(None, in_group(None))],
            };
            let ungrouped = groups.as_ref().map_or(0, |groups| (0..rows).filter(|&row| group_of(&groups.of, row).is_none()).count());
            Plot { y: variable(worksheet, y_index), y_name: variable_name(worksheet, y_index), sets, xs, ys, ungrouped }
        })
        .collect();
    let pick = |values: &[CellValue], rows: &[usize]| rows.iter().map(|&row| values[row].clone()).collect::<Vec<_>>();
    let literal = plots
        .iter()
        .map(|plot| {
            let sets = plot
                .sets
                .iter()
                .map(|(label, rows)| {
                    format!(
                        "        {{\"group\": {}, \"x\": {}, \"y\": {}}},",
                        label.as_deref().map_or_else(|| "None".to_owned(), json_text),
                        list(&pick(&plot.xs, rows)),
                        list(&pick(&plot.ys, rows)),
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            format!("    {{\"y\": {}, \"x\": {}, \"groups\": [\n{sets}\n    ]}},", json_text(&plot.y_name), json_text(&x_name))
        })
        .collect::<Vec<_>>()
        .join("\n");
    let group_name = groups.as_ref().map(|groups| groups.name.clone());
    let code = fill(
        SCATTER_CODE,
        &[
            ("header", &header("Scatterplot")),
            ("group_note", &group_name.as_ref().map_or_else(String::new, |name| format!(", by {name}"))),
            ("plots", &literal),
            ("line", &settings.line),
            ("MOMENTS_CODE", MOMENTS_CODE),
            ("LINE_CODE", LINE_CODE),
        ],
    );
    Built {
        script: PythonScript { code, packages: vec!["numpy"] },
        meta: json!({
            "groupName": group_name,
            "line": settings.line,
            "pairs": plots.iter().map(|plot| json!({
                "y": plot.y,
                "x": x,
                "groups": plot.sets.iter().map(|(label, _)| label.clone()).collect::<Vec<_>>(),
                "ungrouped": plot.ungrouped,
            })).collect::<Vec<_>>(),
        }),
        input: json!({
            "plots": plots.iter().map(|plot| json!({
                "y": plot.y_name,
                "x": x_name,
                "groups": plot.sets.iter().map(|(label, rows)| json!({
                    "group": label,
                    "x": rows.iter().map(|&row| finite_or_null(&plot.xs[row])).collect::<Vec<_>>(),
                    "y": rows.iter().map(|&row| finite_or_null(&plot.ys[row])).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "line": settings.line,
        }),
    }
}

// ——— Matrix plot ———

#[derive(Clone, Debug)]
pub struct MatrixSettings {
    pub columns: Vec<usize>,
    pub group: Option<usize>,
    /// "full" or "lower".
    pub layout: String,
    pub line: bool,
}

/// `matrixScript`: the Python behind Graph › Matrix plot, its meta and the Rust engine's input.
pub fn matrix_script(worksheet: &Worksheet, settings: &MatrixSettings, regional: Regional, natural: Natural) -> Built {
    let groups = group_index(worksheet, settings.group, regional, natural);
    let rows: Vec<usize> = (0..row_count(worksheet, &settings.columns))
        .filter(|&row| groups.as_ref().is_none_or(|groups| group_of(&groups.of, row).is_some()))
        .collect();
    let variables: Vec<(String, usize, Vec<CellValue>)> = settings
        .columns
        .iter()
        .map(|&index| {
            let values = values_of(worksheet, index);
            let numbers =
                rows.iter().map(|&row| values.get(row).cloned().flatten().filter(|value| matches!(value, Cell::Number(_)))).collect();
            (variable_name(worksheet, index), data_decimals(values), numbers)
        })
        .collect();
    let columns =
        variables.iter().map(|(name, _, values)| format!("    {}: {},", json_text(name), list(values))).collect::<Vec<_>>().join("\n");
    let ids: Option<Vec<usize>> =
        groups.as_ref().map(|groups| rows.iter().map(|&row| group_of(&groups.of, row).unwrap_or_default()).collect());
    let group_name = groups.as_ref().map(|groups| groups.name.clone());
    let code = fill(
        MATRIX_CODE,
        &[
            ("header", &header("Matrix plot")),
            ("group_note", &group_name.as_ref().map_or_else(String::new, |name| format!(" (rows with no {name} left out)"))),
            ("columns", &columns),
            ("group_label", group_name.as_deref().unwrap_or("none")),
            (
                "groups",
                &ids.as_ref().map_or_else(
                    || "None".to_owned(),
                    |ids| format!("[{}]", ids.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")),
                ),
            ),
            ("line", py_bool(settings.line)),
            ("MOMENTS_CODE", MOMENTS_CODE),
            ("LINE_CODE", LINE_CODE),
        ],
    );
    let number = |value: &CellValue| match value {
        Some(Cell::Number(x)) => json!(x),
        _ => Value::Null,
    };
    Built {
        script: PythonScript { code, packages: vec!["numpy"] },
        meta: json!({
            "layout": settings.layout,
            "line": settings.line,
            "groupName": group_name,
            "groupNames": groups.as_ref().map_or_else(Vec::new, |groups| groups.labels.clone()),
            "groups": ids,
            "variables": variables.iter().map(|(name, decimals, values)| json!({
                "name": name,
                "decimals": decimals,
                "values": values.iter().map(number).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        }),
        input: json!({
            "columns": variables.iter().map(|(name, _, values)| json!({ "name": name, "values": values.iter().map(finite_or_null).collect::<Vec<_>>() })).collect::<Vec<_>>(),
            "groups": ids,
            "fit_lines": settings.line,
        }),
    }
}

// ——— Bubble plot ———

#[derive(Clone, Debug)]
pub struct BubbleSettings {
    pub y: usize,
    pub x: usize,
    pub size: usize,
    pub group: Option<usize>,
    /// A column that names each bubble.
    pub label: Option<usize>,
}

/// `bubbleScript`: the Python behind Graph › Bubble plot, its meta and the Rust engine's input.
pub fn bubble_script(worksheet: &Worksheet, settings: &BubbleSettings, regional: Regional, natural: Natural) -> Built {
    let groups = group_index(worksheet, settings.group, regional, natural);
    let rows = row_count(worksheet, &[settings.y, settings.x, settings.size]);
    let data = [("x", settings.x), ("y", settings.y), ("size", settings.size)]
        .iter()
        .map(|(key, index)| format!("{key} = {}", list(&values_up_to(worksheet, *index, rows))))
        .collect::<Vec<_>>()
        .join("\n");
    let ids: Option<Vec<Option<usize>>> = groups.as_ref().map(|groups| (0..rows).map(|row| group_of(&groups.of, row)).collect());
    let label_column = settings.label.and_then(|index| worksheet.columns.get(index));
    let labels = label_column.map(|column| {
        (0..rows)
            .map(|row| {
                let value = column.values.get(row).cloned().flatten();
                value.is_some().then(|| display_value(&value, column.kind, regional))
            })
            .collect::<Vec<_>>()
    });
    let group_name = groups.as_ref().map(|groups| groups.name.clone());
    let python_ids = ids.as_ref().map_or_else(
        || "None".to_owned(),
        |ids| {
            format!(
                "[{}]",
                ids.iter()
                    .map(|id| id.map_or_else(|| "None".to_owned(), |id| js::number_to_string(id as f64)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        },
    );
    let code = fill(
        BUBBLE_CODE,
        &[
            ("header", &header("Bubble plot")),
            ("data", &data),
            ("group_label", group_name.as_deref().unwrap_or("none")),
            ("groups", &python_ids),
            ("MOMENTS_CODE", MOMENTS_CODE),
            ("LINE_CODE", LINE_CODE),
        ],
    );
    let finite_values = |index: usize| values_up_to(worksheet, index, rows).iter().map(finite_or_null).collect::<Vec<_>>();
    Built {
        script: PythonScript { code, packages: vec!["numpy"] },
        meta: json!({
            "y": variable(worksheet, settings.y),
            "x": variable(worksheet, settings.x),
            "size": variable(worksheet, settings.size),
            "groupName": group_name,
            "groupNames": groups.as_ref().map_or_else(Vec::new, |groups| groups.labels.clone()),
            "groups": ids,
            "labelName": label_column.map(|_| variable_name(worksheet, settings.label.unwrap_or_default())),
            "labels": labels,
        }),
        input: json!({
            "x": finite_values(settings.x),
            "y": finite_values(settings.y),
            "size": finite_values(settings.size),
            "groups": ids,
        }),
    }
}
