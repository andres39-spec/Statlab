//! Stat › Tables › Tabulated statistics (P10): the Show-code Python, Descriptive statistics' own
//! function on every cell and margin, as the Rust engine takes them (statlab-engine's
//! `tabulated.rs`), the same data for the engine, and the reader that turns the engine's output
//! into a "test" result.

use serde_json::{Value, json};
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, describe_code, python_values, variable_name};
use super::tables::{engine_factor, factor, python_factor};
use super::{Built, Natural, PythonScript, json_texts, values_of};

/// The statistics, in the order the tables take them.
pub const STATISTICS: [&str; 14] = [
    "count",
    "missing",
    "sum",
    "mean",
    "stdev",
    "variance",
    "minimum",
    "q1",
    "median",
    "q3",
    "maximum",
    "rowPercent",
    "columnPercent",
    "totalPercent",
];
/// The most variables.
pub const MOST_VARIABLES: usize = 20;

#[derive(Clone, Debug, PartialEq)]
pub struct TabulatedSettings {
    /// The rows, then the columns and the layers if there are any.
    pub factors: Vec<usize>,
    pub columns: Vec<usize>,
    pub statistics: Vec<String>,
}

const HEADER: &str = r#"# Tabulated statistics, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy.
import math

import numpy as np

nan = float("nan")
"#;

const CODE: &str = r#"


rows_of_data = max(len(of) for of in factors + variables)
at = lambda of, k: of[k] if k < len(of) else None
used, missing = [], 0
for k in range(rows_of_data):
    levels_here = [at(of, k) for of in factors]
    if None not in levels_here:
        used.append(k)
    elif any(level is not None for level in levels_here) or any(k < len(v) and not math.isnan(v[k]) for v in variables):
        missing += 1
if not used:
    raise ValueError("No row has a level of every factor.")
# The levels that have rows; None stands for all of them together, the margin.
levels = [sorted({of[k] for k in used}) for of in factors]
if len(levels[0]) > 1000 or any(len(f) > 50 for f in levels[1:]):
    raise ValueError("Tabulated statistics take at most 1000 rows, 50 columns and 50 layers.")
axes = [levels[f] + [None] if f < len(factors) else [None] for f in range(3)]
if len(axes[0]) * len(axes[1]) * len(axes[2]) * len(variables) > 20_000:
    raise ValueError("The tables would have more than 20000 cells; choose fewer factors or variables.")
tables = len(variables) * len(axes[2]) * (len(statistics) if len(factors) > 1 else 1)
if tables > 200:
    raise ValueError(f"These choices make {tables} tables, and a result holds at most 200; choose fewer.")


def percent(part, whole):
    return 100 * part / whole if whole else None


def tabulate(variable):
    """Every statistic asked for, of every layer, row and column and of their margins."""
    held = {}
    for k in used:
        value = variable[k] if k < len(variable) else nan
        here = [of[k] for of in factors] + [None] * (3 - len(factors))
        for i in {here[0], None}:
            for j in {here[1], None}:
                for l in {here[2], None}:
                    held.setdefault((l, i, j), []).append(value)
    count = {cell: sum(not math.isnan(v) for v in values) for cell, values in held.items()}

    def cell(l, i, j):
        values = held.get((l, i, j), [])
        found = describe(values)
        n = found["N"]
        try:
            total = math.fsum(v for v in values if not math.isnan(v))
        except OverflowError:
            raise ValueError("The values are too large to add up.")
        every = {
            "count": n, "missing": found["N*"], "sum": total if n else None, "mean": found["Mean"], "stdev": found["StDev"],
            "variance": found["StDev"] * found["StDev"], "minimum": found["Minimum"], "q1": found["Q1"], "median": found["Median"],
            "q3": found["Q3"], "maximum": found["Maximum"], "rowPercent": percent(n, count.get((l, i, None), 0)),
            "columnPercent": percent(n, count.get((l, None, j), 0)), "totalPercent": percent(n, count.get((l, None, None), 0)),
        }
        return [None if every[s] is None or not math.isfinite(every[s]) else float(every[s]) for s in statistics]

    return [[[cell(l, i, j) for j in axes[1]] for i in axes[0]] for l in axes[2]]


result = {"N": len(used), "missing": missing, "levels": levels, "cells": [tabulate(v) for v in variables]}
label = lambda f, level: "All" if level is None else level_names[f][level]
for name, tables in zip(variable_names, result["cells"]):
    for l, layer in zip(axes[2], tables):
        for s, statistic in enumerate(statistics):
            print(f"\n{name}: {statistic}" + (f", {factor_names[2]} {label(2, l)}" if len(factors) > 2 else ""))
            print("".ljust(16) + "".join(str(label(1, j) if len(factors) > 1 else statistic)[:11].rjust(12) for j in axes[1]))
            for i, line in zip(axes[0], layer):
                print(str(label(0, i))[:15].ljust(16) + "".join(("*" if c[s] is None else f"{c[s]:.6g}").rjust(12) for c in line))
"#;

/// Tabulated statistics: the Python, the meta and the engine's input.
pub fn tabulated_script(
    worksheet: &Worksheet,
    settings: &TabulatedSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    if settings.columns.is_empty() || settings.statistics.is_empty() || settings.factors.is_empty() {
        return Err("Choose at least one variable and one statistic.".to_owned());
    }
    let factors = settings.factors.iter().map(|&column| factor(worksheet, column, regional, natural)).collect::<Result<Vec<_>, _>>()?;
    // The statistics in the tables' own order, whatever order they were chosen in.
    let statistics: Vec<&str> = STATISTICS.into_iter().filter(|s| settings.statistics.iter().any(|chosen| chosen == s)).collect();
    let names: Vec<String> = settings.columns.iter().map(|&column| variable_name(worksheet, column)).collect();
    let values: Vec<_> = settings.columns.iter().map(|&column| values_of(worksheet, column)).collect();
    let (levels, of): (Vec<String>, Vec<String>) = factors.iter().map(python_factor).unzip();
    let factor_names: Vec<&str> = factors.iter().map(|index| index.name.as_str()).collect();
    let lines = |lines: &[String]| lines.iter().map(|line| format!("    {line},")).collect::<Vec<_>>().join("\n");
    let mut code = HEADER.to_owned();
    code.push_str(&format!(
        "\n# The factors (rows, columns, layers), their levels, and each row's level by its place among them\n# (None where the row has none).\nfactor_names = {}\nlevel_names = [\n{}\n]\nfactors = [\n{}\n]\n",
        json_texts(&factor_names),
        lines(&levels),
        lines(&of),
    ));
    code.push_str(&format!(
        "\n# The variables (nan marks a missing value) and the statistics of each.\nvariable_names = {}\nvariables = [\n{}\n]\nstatistics = {}\n\n\n",
        json_texts(&names),
        values.iter().map(|values| format!("    [\n{}\n    ],", python_values(values))).collect::<Vec<_>>().join("\n"),
        json_texts(&statistics),
    ));
    code.push_str(describe_code());
    code.push_str(CODE);
    let input = json!({
        "factors": factors.iter().map(engine_factor).collect::<Vec<_>>(),
        "variables": values.iter().map(|values| engine_values(values)).collect::<Vec<_>>(),
        "statistics": statistics,
    });
    let meta = json!({
        "factors": factor_names,
        "levels": factors.iter().map(|index| index.labels.clone()).collect::<Vec<_>>(),
        "names": names,
        "decimals": values.iter().map(|values| data_decimals(*values)).collect::<Vec<_>>(),
        "statistics": statistics,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A statistic's column heading, its meaning and its format for data of so many decimals, as
/// Descriptive statistics writes them.
fn statistic(name: &str, decimals: u64) -> Option<(&'static str, &'static str, String)> {
    let one_more = format!("fixed{}", (decimals + 1).min(9));
    let as_data = format!("fixed{}", decimals.min(9));
    Some(match name {
        "count" => ("testN", "glossaryTbCount", "count".to_owned()),
        "missing" => ("tbMissing", "glossaryTbMissing", "count".to_owned()),
        "sum" => ("hmSum", "glossaryTbSum", as_data),
        "mean" => ("hmMean", "glossaryTbMean", one_more),
        "stdev" => ("tbStdev", "glossaryTbStdev", one_more),
        "variance" => ("tbVariance", "glossaryTbVariance", format!("fixed{}", (2 * decimals + 1).min(9))),
        "minimum" => ("hmMinimum", "", as_data),
        "q1" => ("tbQ1", "glossaryTbQ1", one_more),
        "median" => ("hmMedian", "glossaryTbMedian", one_more),
        "q3" => ("tbQ3", "glossaryTbQ3", one_more),
        "maximum" => ("hmMaximum", "", as_data),
        "rowPercent" => ("tbRowPercent", "glossaryTbRowPercent", "fixed2".to_owned()),
        "columnPercent" => ("tbColumnPercent", "glossaryTbColumnPercent", "fixed2".to_owned()),
        "totalPercent" => ("tbTotalPercent", "glossaryTbTotalPercent", "fixed2".to_owned()),
        _ => return None,
    })
}

/// The format of a variable's means, for the stories.
pub(crate) fn mean_format(meta: &Value, variable: usize) -> String {
    format!("fixed{}", (meta["decimals"][variable].as_u64().unwrap_or(0) + 1).min(9))
}

/// Each factor's levels that have rows, as their labels.
pub(crate) fn labels(meta: &Value, value: &Value) -> Option<Vec<Vec<Value>>> {
    let levels = value["levels"].as_array()?;
    levels
        .iter()
        .enumerate()
        .map(|(f, places)| {
            let names = meta["levels"][f].as_array()?;
            places.as_array()?.iter().map(|at| names.get(at.as_u64()? as usize).cloned()).collect()
        })
        .collect()
}

pub fn read_tabulated(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let factors = meta["factors"].as_array()?;
    let names = meta["names"].as_array()?;
    let statistics: Vec<&str> = meta["statistics"].as_array()?.iter().map(Value::as_str).collect::<Option<_>>()?;
    let labels = labels(&meta, &value)?;
    let variables = value["cells"].as_array()?;
    if labels.len() != factors.len() || variables.len() != names.len() || factors.is_empty() {
        return None;
    }
    let text = |value: &Value| m("testText", &[("text", value.clone())]);
    // A line for each level, then every level together.
    let lines = |f: usize| -> Vec<Value> { labels[f].iter().map(text).chain([p("tablesAll")]).collect() };
    let mut tables = Vec::new();
    for (v, (name, layers)) in names.iter().zip(variables).enumerate() {
        let decimals = meta["decimals"][v].as_u64()?;
        let columns: Vec<(&str, &str, String)> = statistics.iter().map(|s| statistic(s, decimals)).collect::<Option<_>>()?;
        for (l, layer) in layers.as_array()?.iter().enumerate() {
            let layer = layer.as_array().filter(|rows| rows.len() == labels[0].len() + 1)?;
            // Which layer, in the caption: "Shift 1", or every layer together.
            let of_layer = |caption: Value| match labels.get(2) {
                None => caption,
                Some(levels) => m(
                    "tbLayerCaption",
                    &[("caption", caption), ("factor", factors[2].clone()), ("level", levels.get(l).map_or_else(|| p("tablesAll"), text))],
                ),
            };
            if factors.len() == 1 {
                let mut heads: Vec<(Value, &str)> = vec![(text(&factors[0]), "text")];
                heads.extend(columns.iter().map(|(head, _, format)| (p(head), format.as_str())));
                let rows = lines(0)
                    .into_iter()
                    .zip(layer)
                    .map(|(label, line)| {
                        let cell = line[0].as_array().filter(|cell| cell.len() == statistics.len())?;
                        Some([label].into_iter().chain(cell.iter().cloned()).collect())
                    })
                    .collect::<Option<Vec<Vec<Value>>>>()?;
                tables.push(table(m("tbCaptionOne", &[("name", name.clone()), ("rows", factors[0].clone())]), &heads, rows));
                continue;
            }
            for (s, (head, _, format)) in columns.iter().enumerate() {
                let corner = m("tablesRowsByColumns", &[("rows", factors[0].clone()), ("columns", factors[1].clone())]);
                let mut heads: Vec<(Value, &str)> = vec![(corner, "text")];
                heads.extend(lines(1).into_iter().map(|label| (label, format.as_str())));
                let rows = lines(0)
                    .into_iter()
                    .zip(layer)
                    .map(|(label, line)| {
                        let line = line.as_array().filter(|line| line.len() == labels[1].len() + 1)?;
                        let cells: Vec<Value> = line.iter().map(|cell| cell.get(s).cloned()).collect::<Option<_>>()?;
                        Some([label].into_iter().chain(cells).collect())
                    })
                    .collect::<Option<Vec<Vec<Value>>>>()?;
                tables.push(table(of_layer(m("hmStatisticOf", &[("statistic", p(head)), ("name", name.clone())])), &heads, rows));
            }
        }
    }

    let mut readings = Vec::new();
    readings.push(m("tbReadRows", &[("n", json!(value["N"].as_u64()?.to_string()))]));
    if let Some(at) = statistics.iter().position(|s| *s == "mean") {
        for (v, (name, layers)) in names.iter().zip(variables).enumerate() {
            let layer = layers.as_array()?.last()?.as_array()?;
            let format = mean_format(&meta, v);
            let overall = &layer.last()?.as_array()?.last()?[at];
            if let Some((high, low)) = extremes(layer, labels[0].len(), labels.get(1).map_or(1, Vec::len), at) {
                let place = |(i, j, mean): (usize, usize, f64)| {
                    let row = m("tbLevel", &[("factor", factors[0].clone()), ("level", labels[0][i].clone())]);
                    let place = match labels.get(1) {
                        Some(columns) => m(
                            "plainComma",
                            &[("a", row), ("b", m("tbLevel", &[("factor", factors[1].clone()), ("level", columns[j].clone())]))],
                        ),
                        None => row,
                    };
                    (place, num(&format, &json!(mean)))
                };
                let ((high, highest), (low, lowest)) = (place(high), place(low));
                readings.push(m(
                    "tbReadMeans",
                    &[
                        ("name", name.clone()),
                        ("overall", num(&format, overall)),
                        ("highest", highest),
                        ("high", high),
                        ("lowest", lowest),
                        ("low", low),
                    ],
                ));
            }
        }
    }
    match value["missing"].as_u64()? {
        0 => {}
        1 => readings.push(p("tbReadMissingOne")),
        k => readings.push(m("tbReadMissing", &[("k", json!(k.to_string()))])),
    }
    let mut terms = vec![("tablesAll", "glossaryTbAll")];
    for s in &statistics {
        let (term, text, _) = statistic(s, 0)?;
        if !text.is_empty() {
            terms.push((term, text));
        }
    }
    let (plain, details) = crate::views::plain::tabulated::tabulated_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.tables.tabulated",
        "decimals": 0,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&terms),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// A cell's row, column and mean.
type Extreme = (usize, usize, f64);

/// The cells with the highest and lowest value of a statistic, the margins aside; none when fewer
/// than two cells have one or they are all the same.
pub(crate) fn extremes(layer: &[Value], rows: usize, columns: usize, at: usize) -> Option<(Extreme, Extreme)> {
    let mut cells = Vec::new();
    for (i, line) in layer.iter().enumerate().take(rows) {
        for (j, cell) in line.as_array()?.iter().enumerate().take(columns) {
            if let Some(value) = cell.get(at).and_then(Value::as_f64) {
                cells.push((i, j, value));
            }
        }
    }
    let high = cells.iter().copied().reduce(|a, b| if b.2 > a.2 { b } else { a })?;
    let low = cells.iter().copied().reduce(|a, b| if b.2 < a.2 { b } else { a })?;
    (high.2 > low.2).then_some((high, low))
}
