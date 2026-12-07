//! v1's `categoryGraphs.ts`, its build half: Graph › Bar chart and Graph › Pie chart, counts, totals
//! or other statistics by category.

use serde_json::{Value, json};
use statlab_data::format::display_value;
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, ColumnType, Value as Cell, Worksheet};
use std::collections::HashMap;

use super::descriptive::{data_decimals, finite_or_null, python_number, variable_name};
use super::graphs::sign_order;
use super::{Built, Natural, PythonScript, fill, json_text, values_of};

/// At most this many slices keep their own name (`MAX_NAMED_SLICES`, `categoryGraphsResult.ts`).
pub const MAX_NAMED_SLICES: usize = 7;

#[derive(Clone, Debug)]
pub struct BarChartSettings {
    /// "counts", "function" or "table".
    pub bars: String,
    /// The variables: summarized (a function) or plotted as they are (a table); none for counts.
    pub ys: Vec<usize>,
    /// The statistic of a function of a variable.
    pub stat: String,
    /// Up to two category columns: the first sets the bars along the axis, the second the bars within each.
    pub categories: Vec<usize>,
    pub layout: String,
    pub percent: String,
    pub order: String,
    /// Write each bar's value on it.
    pub labels: bool,
}

#[derive(Clone, Debug)]
pub struct PieChartSettings {
    /// "counts" or "table".
    pub pies: String,
    /// Columns of categories to count, or columns of values: a pie each.
    pub columns: Vec<usize>,
    /// For values from a table, the column naming each row's slice.
    pub categories: Option<usize>,
    /// One pie per value of this column.
    pub by: Option<usize>,
    pub order: String,
    /// Slices under this percent of the pie go into Other; `None` keeps them.
    pub combine: Option<f64>,
    pub labels: String,
}

// ——— Categories ———

/// `labelOf`: a cell as a category, as the worksheet shows it, trimmed; `None` for a blank or
/// missing cell.
fn label_of(value: &CellValue, kind: ColumnType, regional: Regional) -> Option<String> {
    value.as_ref()?;
    let text = js::trim(&display_value(value, kind, regional)).to_owned();
    (!text.is_empty()).then_some(text)
}

/// A category column: its name, each row's category, and the categories in order.
pub struct CategoryColumn {
    pub name: String,
    pub labels: Vec<Option<String>>,
    /// As they first appear for "worksheet"; otherwise numbers and dates ascending and text
    /// alphabetically, with numbers inside text compared as numbers.
    pub levels: Vec<String>,
}

/// `Number(value)`.
fn number_of(value: &CellValue) -> f64 {
    match value {
        Some(Cell::Number(x)) => *x,
        Some(Cell::Text(text)) => js::number(text),
        None => 0.0,
    }
}

/// `categoryColumn`.
pub fn category_column(worksheet: &Worksheet, index: usize, regional: Regional, order: &str, natural: Natural) -> CategoryColumn {
    let column = worksheet.columns.get(index);
    let values = values_of(worksheet, index);
    let kind = column.map_or(ColumnType::Text, |column| column.kind);
    let labels: Vec<Option<String>> = values.iter().map(|value| label_of(value, kind, regional)).collect();
    let mut first: HashMap<&str, &CellValue> = HashMap::new();
    let mut levels: Vec<String> = Vec::new();
    for (row, value) in values.iter().enumerate() {
        if let Some(label) = &labels[row]
            && !first.contains_key(label.as_str())
        {
            first.insert(label, value);
            levels.push(label.clone());
        }
    }
    if order != "worksheet" {
        if kind == ColumnType::Text {
            levels.sort_by(|a, b| natural(a, b));
        } else {
            levels.sort_by(|a, b| sign_order(number_of(first[a.as_str()]) - number_of(first[b.as_str()])));
        }
    }
    CategoryColumn { name: variable_name(worksheet, index), labels, levels }
}

// ——— Python literals ———

fn py_text(value: Option<&str>) -> String {
    value.map_or_else(|| "None".to_owned(), json_text)
}

/// `pyList`: a Python list, a few items to a line, indented under its parent.
fn py_list(items: &[String], per_line: usize, indent: &str) -> String {
    if items.is_empty() {
        return "[]".to_owned();
    }
    let lines = items.chunks(per_line).map(|chunk| format!("{indent}    {},", chunk.join(", "))).collect::<Vec<_>>();
    format!("[\n{}\n{indent}]", lines.join("\n"))
}

fn py_labels(labels: &[Option<String>], indent: &str) -> String {
    py_list(&labels.iter().map(|label| py_text(label.as_deref())).collect::<Vec<_>>(), 6, indent)
}

fn py_category(c: &CategoryColumn, indent: &str) -> String {
    let levels = c.levels.iter().map(|level| py_text(Some(level))).collect::<Vec<_>>();
    format!("({}, {}, {})", json_text(&c.name), py_labels(&c.labels, indent), py_list(&levels, 6, indent))
}

fn py_values(values: &[CellValue], indent: &str) -> String {
    py_list(&values.iter().map(python_number).collect::<Vec<_>>(), 10, indent)
}

// ——— Rust inputs ———

fn category_input(c: &CategoryColumn) -> Value {
    json!({ "name": c.name, "labels": c.labels, "levels": c.levels })
}

fn values_input(worksheet: &Worksheet, index: usize) -> Value {
    json!({ "name": variable_name(worksheet, index), "values": values_of(worksheet, index).iter().map(finite_or_null).collect::<Vec<_>>() })
}

/// Placeholders: `bars_json`, `stat_json`, `ys`, `categories`, `order_json`, `percent_json`, `layout_json`.
pub const BAR_CODE: &str = r#"# Bar chart, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3; with matplotlib installed, it also draws the chart.
import math
import statistics

nan = float("nan")

# What the bars show: "counts" of the rows in each category, a "function" (statistic) of each
# variable, or the values of a "table" as they are (added up when a category has several rows).
bars = ${bars_json}
# The statistic: sum, mean, median, minimum, maximum, stdev (the sample standard deviation),
# count (of values) or missing (the number of missing values).
stat = ${stat_json}
# The variables: each one's name and values (nan for a missing value).
ys = ${ys}
# The category variables, the first for the bars along the axis and the second for the bars
# within each: each one's name, each row's category (None for a row without one) and the order
# of the categories.
categories = ${categories}
# "increasing" or "decreasing" sort the bars along the axis by size (by the total of the bars
# within each), ties in the order above; anything else keeps the order above.
order = ${order_json}
# "total": each bar as a percent of all bars; "category": as a percent of its category's bars.
percent = ${percent_json}
# The bars within each category side by side ("cluster") or stacked ("stack"); for the drawing.
layout = ${layout_json}


def statistic(values):
    """The statistic of one bar's values; None when there is none."""
    present = [v for v in values if not math.isnan(v)]
    if stat == "count":
        return len(present)
    if stat == "missing":
        return len(values) - len(present)
    if not present:
        return None
    if stat == "sum":
        return math.fsum(present)
    if stat == "mean":
        return math.fsum(present) / len(present)
    if stat == "median":
        return statistics.median(present)
    if stat == "minimum":
        return min(present)
    if stat == "maximum":
        return max(present)
    return statistics.stdev(present) if len(present) > 1 else None


def at(values, row, missing=None):
    return values[row] if row < len(values) else missing


length = max(len(values) for values in [y for _, y in ys] + [labels for _, labels, _ in categories])
# Rows without a category are left out.
rows = [r for r in range(length) if all(at(labels, r) is not None for _, labels, _ in categories)]
missing = length - len(rows)
present = [{at(labels, r) for r in rows} for _, labels, _ in categories]
used = [[level for level in levels if level in seen] for (_, _, levels), seen in zip(categories, present)]
names = [name for name, _ in ys]

# Each bar's values (or rows, for counts), by the bar along the axis and the bar within it.
groups = {}
add = lambda o, i, value: groups.setdefault((o, i), []).append(value)
if bars == "counts" or categories:
    first = categories[0][1]
    outer = used[0]
    if len(ys) > 1:
        inner, inner_keys = names, list(range(len(ys)))
        for r in rows:
            for k, (_, y) in enumerate(ys):
                add(first[r], k, at(y, r, nan))
    else:
        inner = used[1] if len(categories) > 1 else None
        inner_keys = inner or [None]
        second = categories[1][1] if inner else None
        for r in rows:
            add(first[r], second[r] if inner else None, 1 if bars == "counts" else at(ys[0][1], r, nan))
    outer_keys = outer
elif bars == "function":
    # No category: one bar per variable.
    outer, outer_keys, inner, inner_keys = names, list(range(len(ys))), None, [None]
    for k, (_, y) in enumerate(ys):
        for r in rows:
            add(k, None, at(y, r, nan))
else:
    # A table without a category: a bar for each row (a cluster, with several variables).
    outer = [str(r + 1) for r in rows]
    outer_keys = rows
    inner = names if len(ys) > 1 else None
    inner_keys = list(range(len(ys))) if inner else [None]
    for r in rows:
        for k, (_, y) in enumerate(ys):
            add(r, k if inner else None, at(y, r, nan))

if bars == "counts":
    values = [[len(groups.get((o, i), [])) for i in inner_keys] for o in outer_keys]
    n = None
else:
    values = [[statistic(groups.get((o, i), [])) for i in inner_keys] for o in outer_keys]
    n = [[sum(1 for v in groups.get((o, i), []) if not math.isnan(v)) for i in inner_keys] for o in outer_keys] if bars == "function" else None

if order in ("increasing", "decreasing"):
    sign = 1 if order == "increasing" else -1
    totals = [math.fsum(v for v in row if v is not None) if any(v is not None for v in row) else None for row in values]
    # Bars without a value go last; the sort is stable, so ties keep their order.
    ranked = sorted(range(len(outer)), key=lambda k: (totals[k] is None, 0 if totals[k] is None else sign * totals[k]))
    outer = [outer[k] for k in ranked]
    values = [values[k] for k in ranked]
    n = None if n is None else [n[k] for k in ranked]


def percents_of(row_values, total):
    return [None if v is None or total == 0 else 100 * v / total for v in row_values]


if percent == "total":
    grand = math.fsum(v for row in values for v in row if v is not None)
    percents = [percents_of(row, grand) for row in values]
elif percent == "category":
    percents = [percents_of(row, math.fsum(v for v in row if v is not None)) for row in values]
else:
    percents = None

result = {"outer": outer, "inner": inner, "values": values, "percents": percents, "n": n, "missing": missing}

shown = percents if percents is not None else values
print(f"{'':24}" + "".join(f"{str(name)[:13]:>14}" for name in (inner or ["Value" if percents is None else "Percent"])))
for name, row in zip(outer, shown):
    print(f"{name[:23]:24}" + "".join(f"{'*' if v is None else f'{v:.6g}':>14}" for v in row))
if missing:
    print(f"{missing} rows without a category were left out.")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None and outer:
    fig, ax = plt.subplots()
    k = len(inner or [None])
    width = 0.8 / k
    bottom = [0.0] * len(outer)
    for j, name in enumerate(inner or [None]):
        heights = [0 if row[j] is None else row[j] for row in shown]
        if k == 1 or layout == "stack":
            ax.bar(range(len(outer)), heights, 0.8, bottom=bottom, label=name)
            bottom = [b + h for b, h in zip(bottom, heights)]
        else:
            ax.bar([x - 0.4 + width * (j + 0.5) for x in range(len(outer))], heights, width, label=name)
    ax.set_xticks(range(len(outer)), outer)
    if inner:
        ax.legend()
    ax.set_title("Bar chart")
    plt.show()
"#;

/// Placeholders: `pies_json`, `columns`, `categories`, `by`, `order_json`, `combine`, `MAX_NAMED_SLICES`.
pub const PIE_CODE: &str = r#"# Pie chart, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3; with matplotlib installed, it also draws the charts.
import math

nan = float("nan")

# "counts": a pie for each column of categories, counting its rows; "table": a pie for each
# column of values, adding up the values of each category of the column of labels below.
pies = ${pies_json}
# For counts, each column's name, each row's category (None for a row without one) and the
# order of the categories; for a table, each column's name and values (nan for a missing one).
columns = ${columns}
# For a table, the column of labels: its name, each row's category and their order.
categories = ${categories}
# One pie per value of the By variable, in the order given; None for one pie per column.
by = ${by}
# "increasing" or "decreasing" sort the slices by size, ties in the order of the categories.
order = ${order_json}
# Slices under this percent of the pie go into one slice, Other (unless only one would);
# None keeps them.
combine = ${combine}
# At most this many slices keep their own name: the smallest of the rest go into Other, which
# always holds at least two categories.
MAX_NAMED = ${MAX_NAMED_SLICES}


def at(values, row, missing=None):
    return values[row] if row < len(values) else missing


def pie(labels, counts, levels):
    """Every category's count and percent, and the slices drawn: in order, with Other last.
    Rows without a category, or with a missing or negative value, are left out."""
    parts, missing = {}, 0
    for label, count in zip(labels, counts):
        if label is None or not count >= 0:
            missing += 1
            continue
        parts.setdefault(label, []).append(count)
    totals = {label: math.fsum(values) for label, values in parts.items()}
    names = [level for level in levels if level in totals]
    if order in ("increasing", "decreasing"):
        names.sort(key=lambda name: totals[name] if order == "increasing" else -totals[name])
    total = math.fsum(totals.values())
    share = lambda value: 100 * value / total if total > 0 else None
    every = [{"label": name, "count": totals[name], "percent": share(totals[name])} for name in names]

    named = [name for name in names if totals[name] > 0]
    small = [name for name in named if combine is not None and total > 0 and share(totals[name]) < combine]
    other = small if len(small) > 1 else []
    named = [name for name in named if name not in other]
    if len(named) > MAX_NAMED:
        extra = len(named) - MAX_NAMED if other else max(2, len(named) - MAX_NAMED)
        # The smallest go into Other; of equal ones, the later one first.
        smallest = set(sorted(range(len(named)), key=lambda k: (totals[named[k]], -k))[:extra])
        other = other + [name for k, name in enumerate(named) if k in smallest]
        named = [name for k, name in enumerate(named) if k not in smallest]
    slices = [{"label": name, "count": totals[name], "percent": share(totals[name]), "combined": 0} for name in named]
    if other:
        rest = math.fsum(totals[name] for name in other)
        slices.append({"label": None, "count": rest, "percent": share(rest), "combined": len(other)})
    return {"total": total, "missing": missing, "categories": every, "slices": slices}


charts, length_by = [], 0
for column in columns:
    if pies == "counts":
        name, labels, levels = column
        counts = [1] * len(labels)
    else:
        name, counts = column
        _, labels, levels = categories
    length = max(len(labels), len(counts), len(by[1]) if by else 0)
    length_by = max(length_by, length)
    groups = [None] if by is None else by[2]
    for group in groups:
        rows = [r for r in range(length) if by is None or at(by[1], r) == group]
        one = pie([at(labels, r) for r in rows], [at(counts, r, nan) for r in rows], levels)
        charts.append({"variable": name, "group": group, **one})
missing_by = 0 if by is None else sum(1 for r in range(length_by) if at(by[1], r) is None)
result = {"pies": charts, "missing_by": missing_by}

for chart in charts:
    print(chart["variable"] + ("" if chart["group"] is None else f", {chart['group']}"))
    for s in chart["slices"]:
        label = s["label"] if s["label"] is not None else f"Other ({s['combined']})"
        percent = "*" if s["percent"] is None else f"{s['percent']:.1f}%"
        print(f"  {label[:30]:32}{s['count']:>12.6g}{percent:>10}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    for chart in charts:
        if not chart["slices"]:
            continue
        fig, ax = plt.subplots()
        ax.pie(
            [s["count"] for s in chart["slices"]],
            labels=[s["label"] if s["label"] is not None else "Other" for s in chart["slices"]],
            autopct="%.1f%%",
            startangle=90,
            counterclock=False,
        )
        ax.set_title(chart["variable"] + ("" if chart["group"] is None else f", {chart['group']}"))
    plt.show()
"#;

// ——— Bar chart ———

/// `barChartScript`: the Python behind a bar chart, its meta and the Rust engine's input.
pub fn bar_chart_script(worksheet: &Worksheet, settings: &BarChartSettings, regional: Regional, natural: Natural) -> Built {
    let ys: &[usize] = if settings.bars == "counts" { &[] } else { &settings.ys };
    let categories: Vec<CategoryColumn> =
        settings.categories.iter().map(|&index| category_column(worksheet, index, regional, &settings.order, natural)).collect();
    let y_list = ys
        .iter()
        .map(|&index| format!("    ({}, {}),", json_text(&variable_name(worksheet, index)), py_values(values_of(worksheet, index), "    ")))
        .collect::<Vec<_>>();
    let category_list = categories.iter().map(|c| format!("    {},", py_category(c, "    "))).collect::<Vec<_>>();
    let stat = match settings.bars.as_str() {
        "counts" => "count",
        "table" => "sum",
        _ => settings.stat.as_str(),
    };
    let code = fill(
        BAR_CODE,
        &[
            ("bars_json", &json_text(&settings.bars)),
            ("stat_json", &json_text(stat)),
            ("ys", &if y_list.is_empty() { "[]".to_owned() } else { format!("[\n{}\n]", y_list.join("\n")) }),
            ("categories", &if category_list.is_empty() { "[]".to_owned() } else { format!("[\n{}\n]", category_list.join("\n")) }),
            ("order_json", &json_text(&settings.order)),
            ("percent_json", &json_text(&settings.percent)),
            ("layout_json", &json_text(&settings.layout)),
        ],
    );
    Built {
        script: PythonScript { code, packages: vec![] },
        meta: json!({
            "bars": settings.bars,
            "stat": if settings.bars == "function" { Some(&settings.stat) } else { None },
            "yNames": ys.iter().map(|&index| variable_name(worksheet, index)).collect::<Vec<_>>(),
            "categoryNames": categories.iter().map(|c| c.name.clone()).collect::<Vec<_>>(),
            "layout": settings.layout,
            "percent": settings.percent,
            "order": settings.order,
            "labels": settings.labels,
            "decimals": data_decimals(ys.iter().flat_map(|&index| values_of(worksheet, index))),
        }),
        input: json!({
            "bars": settings.bars,
            "stat": stat,
            "ys": ys.iter().map(|&index| values_input(worksheet, index)).collect::<Vec<_>>(),
            "categories": categories.iter().map(category_input).collect::<Vec<_>>(),
            "order": settings.order,
            "percent": settings.percent,
            "layout": settings.layout,
        }),
    }
}

// ——— Pie chart ———

/// `pieChartScript`: the Python behind a pie chart, its meta and the Rust engine's input.
pub fn pie_chart_script(worksheet: &Worksheet, settings: &PieChartSettings, regional: Regional, natural: Natural) -> Built {
    let table = settings.pies == "table";
    let counted: Vec<CategoryColumn> = if table {
        Vec::new()
    } else {
        settings.columns.iter().map(|&index| category_column(worksheet, index, regional, &settings.order, natural)).collect()
    };
    let columns = settings
        .columns
        .iter()
        .enumerate()
        .map(|(i, &index)| {
            if table {
                format!("    ({}, {}),", json_text(&variable_name(worksheet, index)), py_values(values_of(worksheet, index), "    "))
            } else {
                format!("    {},", py_category(&counted[i], "    "))
            }
        })
        .collect::<Vec<_>>();
    let labels = settings.categories.filter(|_| table).map(|index| category_column(worksheet, index, regional, &settings.order, natural));
    let by = settings.by.map(|index| category_column(worksheet, index, regional, "alphabetical", natural));
    let code = fill(
        PIE_CODE,
        &[
            ("pies_json", &json_text(&settings.pies)),
            ("columns", &format!("[\n{}\n]", columns.join("\n"))),
            ("categories", &labels.as_ref().map_or_else(|| "None".to_owned(), |labels| py_category(labels, ""))),
            ("by", &by.as_ref().map_or_else(|| "None".to_owned(), |by| py_category(by, ""))),
            ("order_json", &json_text(&settings.order)),
            ("combine", &settings.combine.map_or_else(|| "None".to_owned(), js::number_to_string)),
            ("MAX_NAMED_SLICES", &MAX_NAMED_SLICES.to_string()),
        ],
    );
    Built {
        script: PythonScript { code, packages: vec![] },
        meta: json!({
            "pies": settings.pies,
            "categoryName": labels.as_ref().map(|labels| labels.name.clone()),
            "byName": by.as_ref().map(|by| by.name.clone()),
            "order": settings.order,
            "combine": settings.combine,
            "labels": settings.labels,
            "decimals": if table { data_decimals(settings.columns.iter().flat_map(|&index| values_of(worksheet, index))) } else { 0 },
        }),
        input: json!({
            "pies": settings.pies,
            "columns": if table {
                settings.columns.iter().map(|&index| values_input(worksheet, index)).collect::<Vec<_>>()
            } else {
                counted.iter().map(category_input).collect::<Vec<_>>()
            },
            "categories": labels.as_ref().map(category_input),
            "by": by.as_ref().map(category_input),
            "order": settings.order,
            "combine": settings.combine,
        }),
    }
}
