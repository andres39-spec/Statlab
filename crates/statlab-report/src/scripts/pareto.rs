//! v1's `pareto.ts`, its build half: Stat › Quality Tools › Pareto chart, the categories of defects
//! (or causes, or costs) from the largest down, with the cumulative percent.

use serde_json::json;
use statlab_data::format::display_value;
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, fill, finite, json_text, values_of};

/// `ParetoSettings`, with -1 (no column) as `None`.
#[derive(Clone, Debug)]
pub struct ParetoSettings {
    /// The column of categories: one row per defect, or one per category with frequencies.
    pub defects: usize,
    /// The column of counts (or costs) for each row; `None` counts each row once.
    pub frequencies: Option<usize>,
    /// One chart per value of this column; `None` for a single chart.
    pub by: Option<usize>,
    /// Once the cumulative percent passes this, the remaining categories go into Other; `None` keeps every category.
    pub combine: Option<f64>,
}

/// `labelOf`: a cell as a category label, as the worksheet shows it, trimmed; `None` for a blank or
/// missing cell. (Rust's text holds no half of a surrogate pair, so v1's U+FFFD replacement has
/// nothing to do here.)
fn label_of(worksheet: &Worksheet, column: usize, row: usize, regional: Regional) -> Option<String> {
    let source = worksheet.columns.get(column)?;
    let value = source.values.get(row).cloned().flatten();
    value.as_ref()?;
    let text = js::trim(&display_value(&value, source.kind, regional)).to_owned();
    (!text.is_empty()).then_some(text)
}

fn py_text(value: &Option<String>) -> String {
    value.as_deref().map_or_else(|| "None".to_owned(), json_text)
}

fn py_number(value: Option<f64>) -> String {
    value.map_or_else(|| "nan".to_owned(), js::number_to_string)
}

/// `pyList`: a Python list, a few items to a line.
fn py_list(items: &[String], per_line: usize) -> String {
    if items.is_empty() {
        return "[]".to_owned();
    }
    let lines: Vec<String> = items.chunks(per_line).map(|chunk| format!("    {},", chunk.join(", "))).collect();
    format!("[\n{}\n]", lines.join("\n"))
}

/// Placeholders: `defects`, `frequencies`, `groups`, `combine`.
pub const CODE: &str = r#"# Pareto chart, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3; with matplotlib installed, it also draws the chart.
import math

nan = float("nan")

# The category of each row (None for a row without one).
defects = ${defects}
# How much each row counts, such as a number of defects or a cost (nan for a missing value);
# None counts every row once.
frequencies = ${frequencies}
# One chart for each value of the By variable (None for a row without one); None for one chart.
groups = ${groups}
# Once the cumulative percent passes this, the remaining categories go into one bar, Other;
# None keeps every category.
combine = ${combine}


def pareto(labels, counts):
    """Counts per category, from the largest down (ties in the order the categories first appear),
    with the percent and the cumulative percent of the total. Once the cumulative percent passes
    `combine`, the remaining categories go into Other, placed last; a single category left over
    keeps its own name. Rows without a category, or with a missing or negative count, are left out."""
    totals, missing = {}, 0
    for label, count in zip(labels, counts):
        if label is None or not count >= 0:
            missing += 1
            continue
        totals[label] = totals.get(label, 0) + count
    order = sorted(totals.items(), key=lambda item: -item[1])  # a stable sort keeps ties in order
    total = math.fsum(count for _, count in order)
    share = lambda value: 100 * value / total if total > 0 else None
    bars, cumulative = [], 0.0
    for k, (label, count) in enumerate(order):
        if combine is not None and bars and total > 0 and 100 * cumulative / total > combine and len(order) - k > 1:
            rest = math.fsum(c for _, c in order[k:])
            cumulative += rest
            bars.append({"label": None, "count": rest, "percent": share(rest), "cumulative": share(cumulative), "combined": len(order) - k})
            break
        cumulative += count
        bars.append({"label": label, "count": count, "percent": share(count), "cumulative": share(cumulative), "combined": 0})
    return {"total": total, "missing": missing, "bars": bars}


counts = [1] * len(defects) if frequencies is None else frequencies
if groups is None:
    result = {"groups": [{"name": None, **pareto(defects, counts)}], "missing_by": 0}
else:
    names = list(dict.fromkeys(g for g in groups if g is not None))  # in the order they first appear
    result = {
        "groups": [
            {"name": name, **pareto([d for d, g in zip(defects, groups) if g == name], [c for c, g in zip(counts, groups) if g == name])}
            for name in names
        ],
        "missing_by": sum(1 for g in groups if g is None),
    }

for group in result["groups"]:
    if group["name"] is not None:
        print(group["name"])
    print(f"{'Category':24}{'Count':>12}{'Percent':>10}{'Cum %':>10}")
    for bar in group["bars"]:
        label = bar["label"] if bar["label"] is not None else f"Other ({bar['combined']})"
        percent = "*" if bar["percent"] is None else f"{bar['percent']:.1f}"
        cumulative = "*" if bar["cumulative"] is None else f"{bar['cumulative']:.1f}"
        print(f"{label[:23]:24}{bar['count']:>12.6g}{percent:>10}{cumulative:>10}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    for group in result["groups"]:
        bars = group["bars"]
        if not bars:
            continue
        fig, ax = plt.subplots()
        names = [b["label"] if b["label"] is not None else "Other" for b in bars]
        ax.bar(names, [b["count"] for b in bars], color="steelblue")
        right = ax.twinx()
        right.plot(names, [b["cumulative"] for b in bars], "o-", color="black")
        right.set_ylim(0, 100)
        ax.set_title("Pareto chart" + ("" if group["name"] is None else f" ({group['name']})"))
    plt.show()
"#;

/// `paretoScript`: the Python behind a Pareto chart, and the same data for the Rust engine.
pub fn pareto_script(worksheet: &Worksheet, settings: &ParetoSettings, regional: Regional) -> Built {
    let used = [Some(settings.defects), settings.frequencies, settings.by];
    let length = used.iter().flatten().map(|&index| values_of(worksheet, index).len()).max().unwrap_or(0);
    let frequency_values: Option<Vec<CellValue>> =
        settings.frequencies.map(|column| (0..length).map(|row| values_of(worksheet, column).get(row).cloned().flatten()).collect());
    let defects: Vec<Option<String>> = (0..length).map(|row| label_of(worksheet, settings.defects, row, regional)).collect();
    let frequencies: Option<Vec<Option<f64>>> = frequency_values.as_ref().map(|values| values.iter().map(finite).collect());
    let groups: Option<Vec<Option<String>>> = settings.by.map(|by| (0..length).map(|row| label_of(worksheet, by, row, regional)).collect());
    let defects_list = py_list(&defects.iter().map(py_text).collect::<Vec<_>>(), 6);
    let frequencies_list = frequencies
        .as_ref()
        .map_or_else(|| "None".to_owned(), |values| py_list(&values.iter().map(|&value| py_number(value)).collect::<Vec<_>>(), 10));
    let groups_list =
        groups.as_ref().map_or_else(|| "None".to_owned(), |values| py_list(&values.iter().map(py_text).collect::<Vec<_>>(), 6));
    let combine = settings.combine.map_or_else(|| "None".to_owned(), js::number_to_string);
    Built {
        script: PythonScript {
            code: fill(
                CODE,
                &[("defects", &defects_list), ("frequencies", &frequencies_list), ("groups", &groups_list), ("combine", &combine)],
            ),
            packages: vec![],
        },
        meta: json!({
            "defects": variable_name(worksheet, settings.defects),
            "frequencies": settings.frequencies.map(|index| variable_name(worksheet, index)),
            "by": settings.by.map(|index| variable_name(worksheet, index)),
            "combine": settings.combine,
            "decimals": frequency_values.as_ref().map_or(0, data_decimals),
        }),
        input: json!({
            "defects": defects,
            "frequencies": frequencies,
            "groups": groups,
            "combine": settings.combine,
        }),
    }
}
