//! v1's `graphs.ts`, its build half: the Graph menu's core graphs, Histogram, Boxplot, Individual
//! value plot and Time series plot. Each builds a Python script with the data written in (what Show
//! code shows) and the same variables as plain data for the Rust engine.

use serde_json::{Value, json};
use statlab_data::format::display_value;
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, ColumnType, Value as Cell, Worksheet};
use std::cmp::Ordering;
use std::collections::HashMap;

use super::descriptive::{data_decimals, finite_or_null, python_values, variable_json, variable_name};
use super::python_parts::{BINS_CODE, BOX_CODE, MOMENTS_CODE, QUARTILES_CODE};
use super::{Built, Natural, PythonScript, fill, json_text, json_texts, py_bool, values_of};

/// More boxes than this make a graph unreadable; the dialogs ask for a column with fewer groups.
pub const MAX_BOXES: usize = 50;

/// `literal`: a column's values as an entry of the script's dictionary.
pub(crate) fn literal(name: &str, values: &[CellValue]) -> String {
    format!("    {}: [\n{}\n    ],", json_text(name), python_values(values))
}

/// Placeholders: `title`.
pub const HEADER: &str = r#"# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy; with matplotlib installed, it also draws the graph.
import math

import numpy as np

nan = float("nan")
"#;

/// Placeholders: `header`, `columns`, `decimals`, `fit`, `MOMENTS_CODE`, `BINS_CODE`.
pub const HISTOGRAM_CODE: &str = r#"${header}
# The columns drawn; nan marks a missing value (*).
columns = {
${columns}
}
# Decimals each column is recorded to, which sets the narrowest bar.
decimals = {${decimals}}
fit_normal = ${fit}


${MOMENTS_CODE}

${BINS_CODE}

def skewness(data, mean, sd):
    """Skewness with the usual small-sample adjustment (G1, as Excel's SKEW)."""
    n = data.size
    if n < 3 or not sd > 0:
        return nan
    return n / ((n - 1) * (n - 2)) * np.sum(((data - mean) / sd) ** 3)


def describe(values, resolution):
    x = np.array(values, dtype=float)
    data = np.sort(x[~np.isnan(x)])
    mean, sd = mean_sd(data)
    return {"N": data.size, "N*": x.size - data.size, "Mean": mean, "StDev": sd, "Skewness": skewness(data, mean, sd), "bins": histogram(data, resolution)}


result = {name: describe(values, 10.0 ** -decimals[name]) for name, values in columns.items()}

for name, row in result.items():
    print(f"{name}: N {row['N']}, mean {row['Mean']:.6g}, StDev {row['StDev']:.6g}, {len(row['bins']['counts'])} bars")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    for name, row in result.items():
        edges, counts = row["bins"]["edges"], row["bins"]["counts"]
        if len(counts) == 0:
            continue
        fig, ax = plt.subplots()
        ax.stairs(counts, edges, fill=True)
        if fit_normal and row["StDev"] > 0:
            x = np.linspace(edges[0], edges[-1], 121)
            width = edges[1] - edges[0]
            pdf = np.exp(-0.5 * ((x - row["Mean"]) / row["StDev"]) ** 2) / (row["StDev"] * math.sqrt(2 * math.pi))
            ax.plot(x, pdf * row["N"] * width)
        ax.set_xlabel(name)
        ax.set_ylabel("Frequency")
        ax.set_title(f"Histogram of {name}")
    plt.show()
"#;

/// Placeholders: `header`, `what`, `group_note`, `boxes`, `showMean`, `MOMENTS_CODE`, `QUARTILES_CODE`, `BOX_CODE`, `GROUPED_STATS_json`, `values_entry`, `plot_code`.
pub const GROUPED_CODE: &str = r#"${header}
# The values of each ${what}${group_note}; nan marks a missing value (*).
boxes = [
${boxes}
]
show_mean = ${showMean}


${MOMENTS_CODE}

${QUARTILES_CODE}

${BOX_CODE}

def describe(values):
    x = np.array(values, dtype=float)
    data = np.sort(x[~np.isnan(x)])
    n = data.size
    row = dict.fromkeys(${GROUPED_STATS_json}, nan)
    row.update({"N": n, "N*": x.size - n, "outliers": []${values_entry}})
    if n == 0:
        return row
    mean, sd = mean_sd(data)
    q1, median, q3 = quartiles(data)
    whiskers = box(data, q1, q3)
    row.update({"Mean": mean, "StDev": sd, "Minimum": data[0], "Q1": q1, "Median": median, "Q3": q3, "Maximum": data[-1]})
    row.update({"Whisker low": whiskers["low"], "Whisker high": whiskers["high"], "outliers": whiskers["outliers"]})
    return row


result = [describe(b["values"]) for b in boxes]

for b, row in zip(boxes, result):
    name = b["variable"] if b["group"] is None else f"{b['variable']}, {b['group']}"
    print(f"{name}: N {row['N']}, Q1 {row['Q1']:.6g}, median {row['Median']:.6g}, Q3 {row['Q3']:.6g}, {len(row['outliers'])} outliers")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    fig, ax = plt.subplots()
    labels = [b["variable"] if b["group"] is None else b["group"] for b in boxes]
    data = [np.array(b["values"], dtype=float) for b in boxes]
    data = [d[~np.isnan(d)] for d in data]
${plot_code}
    plt.show()
"#;

pub const INDIVIDUAL_PLOT: &str = r#"    for i, d in enumerate(data):
        ax.plot(np.full(d.size, i + 1), d, "o", alpha=0.6)
        if show_mean and d.size:
            ax.plot(i + 1, d.mean(), "D")
    ax.set_xticks(range(1, len(labels) + 1), labels)"#;

/// Placeholders: `header`, `columns`, `overlay`, `MOMENTS_CODE`.
pub const TIME_SERIES_CODE: &str = r#"${header}
# The series, in time order as in the worksheet; nan marks a missing value (*).
series = {
${columns}
}
overlay = ${overlay}


${MOMENTS_CODE}

def describe(values):
    x = np.array(values, dtype=float)
    data = x[~np.isnan(x)]
    mean, sd = mean_sd(data)
    low, high = (data.min(), data.max()) if data.size else (nan, nan)
    return {"N": data.size, "N*": x.size - data.size, "Mean": mean, "StDev": sd, "Minimum": low, "Maximum": high, "values": x}


result = {name: describe(values) for name, values in series.items()}

for name, row in result.items():
    print(f"{name}: N {row['N']}, mean {row['Mean']:.6g}, from {row['Minimum']:.6g} to {row['Maximum']:.6g}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    names = list(result)
    for group in [names] if overlay else [[name] for name in names]:
        fig, ax = plt.subplots()
        for name in group:
            y = result[name]["values"]
            ax.plot(np.arange(1, y.size + 1), y, "o-", label=name)
        ax.set_xlabel("Index")
        if len(group) > 1:
            ax.legend()
        ax.set_title(f"Time series plot of {', '.join(group)}")
    plt.show()
"#;

/// `HEADER`: the start of a graph's script.
fn header(title: &str) -> String {
    fill(HEADER, &[("title", title)])
}

// ——— Histogram ———

/// `histogramScript`: the Python behind Graph › Histogram, one histogram per column.
pub fn histogram_script(worksheet: &Worksheet, columns: &[usize], fit: bool) -> Built {
    let variables: Vec<(String, usize)> =
        columns.iter().map(|&index| (variable_name(worksheet, index), data_decimals(values_of(worksheet, index)))).collect();
    let data =
        columns.iter().zip(&variables).map(|(&index, (name, _))| literal(name, values_of(worksheet, index))).collect::<Vec<_>>().join("\n");
    let decimals = variables.iter().map(|(name, decimals)| format!("{}: {decimals}", json_text(name))).collect::<Vec<_>>().join(", ");
    let input = json!({
        "columns": columns.iter().zip(&variables).map(|(&index, (name, decimals))| json!({
            "name": name,
            "values": values_of(worksheet, index).iter().map(finite_or_null).collect::<Vec<_>>(),
            "decimals": decimals,
        })).collect::<Vec<_>>(),
    });
    let code = fill(
        HISTOGRAM_CODE,
        &[
            ("header", &header("Histogram")),
            ("columns", &data),
            ("decimals", &decimals),
            ("fit", py_bool(fit)),
            ("MOMENTS_CODE", MOMENTS_CODE),
            ("BINS_CODE", BINS_CODE),
        ],
    );
    Built {
        script: PythonScript { code, packages: vec!["numpy"] },
        meta: json!({ "variables": variables.iter().map(|(name, decimals)| variable_json(name, *decimals)).collect::<Vec<Value>>(), "fit": fit }),
        input,
    }
}

// ——— Boxplot and individual value plot ———

/// One box (or column of points): a variable, or a variable's values in one group.
pub struct GraphSeries {
    pub variable: String,
    pub group: Option<String>,
    pub decimals: usize,
    pub values: Vec<CellValue>,
}

/// A group column's groups in order (numbers and dates ascending, text alphabetically), and each
/// row's group.
pub struct GroupIndex {
    pub name: String,
    /// Each group's value as the worksheet shows it.
    pub labels: Vec<String>,
    /// Each row's group, as an index into labels; `None` for a row with no group.
    pub of: Vec<Option<usize>>,
}

/// A value as a key of JavaScript's `Set` and `Map` (SameValueZero: 0 and −0 are one key).
#[derive(PartialEq, Eq, Hash)]
enum Key<'a> {
    Number(u64),
    Text(&'a str),
}

fn key_of(value: &Cell) -> Key<'_> {
    match value {
        Cell::Number(x) => Key::Number(if *x == 0.0 { 0 } else { x.to_bits() }),
        Cell::Text(text) => Key::Text(text),
    }
}

/// `String(value)`.
fn string_of(value: &Cell) -> String {
    match value {
        Cell::Number(x) => js::number_to_string(*x),
        Cell::Text(text) => text.clone(),
    }
}

/// `Number(value)`.
fn number_of(value: &Cell) -> f64 {
    match value {
        Cell::Number(x) => *x,
        Cell::Text(text) => js::number(text),
    }
}

/// A comparator's result as `Array.prototype.sort` reads it: NaN counts as equal.
pub(crate) fn sign_order(difference: f64) -> Ordering {
    if difference < 0.0 {
        Ordering::Less
    } else if difference > 0.0 {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

/// `groupIndex`: the groups of a column, or `None` for no column.
pub fn group_index(worksheet: &Worksheet, group_column: Option<usize>, regional: Regional, natural: Natural) -> Option<GroupIndex> {
    let group = worksheet.columns.get(group_column?)?;
    let mut keys: Vec<&Cell> = Vec::new();
    let mut seen: HashMap<Key<'_>, ()> = HashMap::new();
    for value in group.values.iter().flatten() {
        if seen.insert(key_of(value), ()).is_none() {
            keys.push(value);
        }
    }
    if group.kind == ColumnType::Text {
        keys.sort_by(|a, b| natural(&string_of(a), &string_of(b)));
    } else {
        keys.sort_by(|a, b| sign_order(number_of(a) - number_of(b)));
    }
    let position: HashMap<Key<'_>, usize> = keys.iter().enumerate().map(|(i, key)| (key_of(key), i)).collect();
    Some(GroupIndex {
        name: variable_name(worksheet, group_column?),
        labels: keys.iter().map(|key| display_value(&Some((*key).clone()), group.kind, regional)).collect(),
        of: group.values.iter().map(|value| value.as_ref().and_then(|value| position.get(&key_of(value)).copied())).collect(),
    })
}

/// `groupedSeries`: the variables' values, split by the group column when there is one: one series
/// per variable and group, groups in order. Rows with no group are left out.
pub fn grouped_series(
    worksheet: &Worksheet,
    columns: &[usize],
    group_column: Option<usize>,
    regional: Regional,
    natural: Natural,
) -> (Vec<GraphSeries>, Option<String>) {
    let Some(groups) = group_index(worksheet, group_column, regional, natural) else {
        let series = columns
            .iter()
            .map(|&index| {
                let values = values_of(worksheet, index);
                GraphSeries {
                    variable: variable_name(worksheet, index),
                    group: None,
                    decimals: data_decimals(values),
                    values: values.to_vec(),
                }
            })
            .collect();
        return (series, None);
    };
    let mut series = Vec::new();
    for &index in columns {
        let values = values_of(worksheet, index);
        let variable = variable_name(worksheet, index);
        let decimals = data_decimals(values);
        for (g, label) in groups.labels.iter().enumerate() {
            series.push(GraphSeries {
                variable: variable.clone(),
                group: Some(label.clone()),
                decimals,
                values: groups
                    .of
                    .iter()
                    .enumerate()
                    .filter(|(_, of)| **of == Some(g))
                    .map(|(row, _)| values.get(row).cloned().flatten())
                    .collect(),
            });
        }
    }
    (series, Some(groups.name))
}

/// The series' variable, group and decimals, as the metas hold them.
pub(crate) fn series_meta(series: &[GraphSeries]) -> Vec<Value> {
    series.iter().map(|s| json!({ "variable": s.variable, "group": s.group, "decimals": s.decimals })).collect()
}

/// The rows of a script: each variable, or each variable's values in one group (`rowsLiteral`).
pub(crate) fn rows_literal(series: &[GraphSeries]) -> String {
    series
        .iter()
        .map(|s| {
            let group = s.group.as_deref().map_or_else(|| "None".to_owned(), json_text);
            format!(
                "    {{\"variable\": {}, \"group\": {group}, \"values\": [\n{}\n    ]}},",
                json_text(&s.variable),
                python_values(&s.values)
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The rows as plain data: the Rust engine's input (`rowsInput`).
pub(crate) fn rows_input(series: &[GraphSeries]) -> Vec<Value> {
    series
        .iter()
        .map(|s| json!({ "variable": s.variable, "group": s.group, "values": s.values.iter().map(finite_or_null).collect::<Vec<_>>() }))
        .collect()
}

const GROUPED_STATS: &[&str] = &["N", "N*", "Mean", "StDev", "Minimum", "Q1", "Median", "Q3", "Maximum", "Whisker low", "Whisker high"];

/// `groupedScript`: the Python behind Graph › Boxplot and Graph › Individual value plot (`kind`:
/// "boxplot" or "individual-value").
pub fn grouped_script(
    kind: &str,
    worksheet: &Worksheet,
    columns: &[usize],
    group_column: Option<usize>,
    show_mean: bool,
    regional: Regional,
    natural: Natural,
) -> Built {
    let (series, group_name) = grouped_series(worksheet, columns, group_column, regional, natural);
    let boxplot = kind == "boxplot";
    let group_note = group_name.as_ref().map_or_else(String::new, |name| format!(", split by {name}"));
    let code = fill(
        GROUPED_CODE,
        &[
            ("header", &header(if boxplot { "Boxplot" } else { "Individual value plot" })),
            ("what", if boxplot { "box" } else { "column of points" }),
            ("group_note", &group_note),
            ("boxes", &rows_literal(&series)),
            ("showMean", py_bool(show_mean)),
            ("MOMENTS_CODE", MOMENTS_CODE),
            ("QUARTILES_CODE", QUARTILES_CODE),
            ("BOX_CODE", BOX_CODE),
            ("GROUPED_STATS_json", &json_texts(GROUPED_STATS)),
            ("values_entry", if kind == "individual-value" { ", \"values\": data" } else { "" }),
            ("plot_code", if boxplot { "    ax.boxplot(data, tick_labels=labels, showmeans=show_mean)" } else { INDIVIDUAL_PLOT }),
        ],
    );
    Built {
        script: PythonScript { code, packages: vec!["numpy"] },
        meta: json!({ "kind": kind, "groupName": group_name, "showMean": show_mean, "series": series_meta(&series) }),
        input: json!({ "boxes": rows_input(&series), "individual": kind == "individual-value" }),
    }
}

// ——— Time series plot ———

/// `timeSeriesScript`: the Python behind Graph › Time series plot; `stamp_column` labels the time axis.
pub fn time_series_script(
    worksheet: &Worksheet,
    columns: &[usize],
    stamp_column: Option<usize>,
    overlay: bool,
    regional: Regional,
) -> Built {
    let variables: Vec<(String, usize)> =
        columns.iter().map(|&index| (variable_name(worksheet, index), data_decimals(values_of(worksheet, index)))).collect();
    let data =
        columns.iter().zip(&variables).map(|(&index, (name, _))| literal(name, values_of(worksheet, index))).collect::<Vec<_>>().join("\n");
    let stamp = stamp_column.and_then(|index| worksheet.columns.get(index));
    let stamps = stamp.map(|stamp| {
        stamp
            .values
            .iter()
            .map(|value| if value.is_none() { String::new() } else { display_value(value, stamp.kind, regional) })
            .collect::<Vec<_>>()
    });
    let overlay = overlay && columns.len() > 1;
    let code = fill(
        TIME_SERIES_CODE,
        &[("header", &header("Time series plot")), ("columns", &data), ("overlay", py_bool(overlay)), ("MOMENTS_CODE", MOMENTS_CODE)],
    );
    Built {
        script: PythonScript { code, packages: vec!["numpy"] },
        meta: json!({
            "overlay": overlay,
            "stampName": stamp.map(|_| variable_name(worksheet, stamp_column.unwrap_or_default())),
            "stamps": stamps,
            "variables": variables.iter().map(|(name, decimals)| variable_json(name, *decimals)).collect::<Vec<Value>>(),
        }),
        input: json!({
            "series": columns.iter().zip(&variables).map(|(&index, (name, _))| json!({
                "name": name,
                "values": values_of(worksheet, index).iter().map(finite_or_null).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        }),
    }
}
