//! Stat › Quality Tools › Gage Study › Gage run chart: the Show-code Python that computes it step
//! for step as the Rust engine does (statlab-engine's `gage_run.rs`), the same data for the
//! engine, and the reader that turns the engine's output into a "test" result: tables by part, by
//! operator and by trial, readings, and the chart itself, every reading by part in the order taken.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::control_python::RANGE_CONSTANTS;
use super::descriptive::{data_decimals, variable_name};
use super::gage::{GageSettings, gage_data};
use super::{Built, Natural, PythonScript, json_texts};

/// The most readings a run chart takes, so its chart stays drawable.
pub const MOST_READINGS: usize = 10_000;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct GageRunSettings {
    pub part: usize,
    /// None for a study with one operator.
    pub operator: Option<usize>,
    pub column: usize,
}

const CODE: &str = r#"

${RANGE_CONSTANTS}


def remainder(data, m):
    """(sum(data) - n*m)/n, the sum taken exactly: what rounding m leaves of the mean."""
    return math.fsum([*data, *[-m] * len(data)]) / len(data)


def mean_of(data):
    """The mean, rounded and then corrected once by what that rounding leaves; None for no data."""
    if not data:
        return None
    rough = math.fsum(data) / len(data)
    return rough + remainder(data, rough)


n = sum(len(trials) for part in cells for trials in part)
if n == 0:
    raise ValueError("A gage run chart needs at least one measurement.")

# Values past 2^128 or below 2^-128 are worked in units of a power of two (exact); every result
# is scaled back at the end.
largest = max(abs(y) for part in cells for trials in part for y in trials)
shift = 0 if largest == 0 or 2.0**-128 <= largest <= 2.0**128 else -math.floor(math.log2(largest))
cells = [[[math.ldexp(y, shift) for y in trials] for trials in part] for part in cells]
b = len(cells[0])

everything = [y for part in cells for trials in part for y in trials]
part_values = [[y for trials in part for y in trials] for part in cells]
operator_values = [[y for part in cells for y in part[j]] for j in range(b)]

# Each operator's range on each part (with 2 readings or more), and their average.
ranges = [[max(trials) - min(trials) if len(trials) >= 2 else None for trials in part] for part in cells]
r_bar = mean_of([r for row in ranges for r in row if r is not None])

# The range chart's upper limit D4·R̄ needs one number of readings for every part an operator measured.
counts = [len(trials) for part in cells for trials in part if trials]
trials = counts[0] if counts[0] >= 2 and all(c == counts[0] for c in counts) else None
r_upper = None
if trials is not None and r_bar is not None:
    d2, d3 = range_constants(trials)
    r_upper = (1 + 3 * d3 / d2) * r_bar

# The mean of each part's first reading by each operator, of the second, ...: drift between rounds.
most = max(len(trials) for part in cells for trials in part)
by_trial = [[t[k] for part in cells for t in part if len(t) > k] for k in range(most)]


def unit(v):
    return None if v is None else math.ldexp(v, -shift)


result = {
    "n": n,
    "mean": unit(mean_of(everything)),
    "partCounts": [len(values) for values in part_values],
    "partMeans": [unit(mean_of(values)) for values in part_values],
    "operatorCounts": [len(values) for values in operator_values],
    "operatorMeans": [unit(mean_of(values)) for values in operator_values],
    "ranges": [[unit(r) for r in row] for row in ranges],
    "rBar": unit(r_bar),
    "trials": trials,
    "rUpper": unit(r_upper),
    "trialMeans": [unit(mean_of(values)) for values in by_trial],
    "trialCounts": [len(values) for values in by_trial],
}
print(f"Mean of all {n} readings: {result['mean']:.6g}")
if result["rBar"] is not None:
    print(f"Average range R-bar: {result['rBar']:.6g}")
if result["rUpper"] is not None:
    print(f"Upper range limit D4*R-bar: {result['rUpper']:.6g}")
"#;

/// The run of a gage run chart: its Python, its meta and the engine's input.
pub fn gage_run_script(worksheet: &Worksheet, settings: &GageRunSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let gage = GageSettings {
        part: settings.part,
        operator: settings.operator,
        column: settings.column,
        method: "anova".to_owned(),
        alpha: 0.05,
        multiplier: 6.0,
        lower: None,
        upper: None,
        tolerance: None,
        historical: None,
    };
    let data = gage_data(worksheet, &gage, regional, natural)?;
    let count: usize = data.cells.iter().flatten().map(Vec::len).sum();
    if count > MOST_READINGS {
        return Err(format!("A gage run chart takes at most {MOST_READINGS} readings; this one has {count}."));
    }
    let values = |trials: &Vec<f64>| trials.iter().map(|y| js::number_to_string(*y)).collect::<Vec<_>>().join(", ");
    let operators: Vec<String> = if data.operators.is_empty() { vec![String::new()] } else { data.operators.clone() };
    let lines: Vec<String> = data
        .parts
        .iter()
        .zip(&data.cells)
        .map(|(part, row)| {
            let trials: Vec<String> = row
                .iter()
                .zip(&operators)
                .map(|(trials, operator)| {
                    if operator.is_empty() {
                        format!("        [{}],", values(trials))
                    } else {
                        format!("        [{}],  # {operator}", values(trials))
                    }
                })
                .collect();
            format!("    [  # {part}\n{}\n    ],", trials.join("\n"))
        })
        .collect();
    let mut code = String::from(
        "# Gage run chart, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and NumPy.\nimport math\n\nimport numpy as np\n",
    );
    code.push_str(&format!(
        "\n# Each part's readings by each operator, in the order of the rows.\nparts = {}\noperators = {}\ncells = [\n{}\n]\n",
        json_texts(&data.parts),
        json_texts(&data.operators),
        lines.join("\n")
    ));
    code.push_str(&super::fill(CODE, &[("RANGE_CONSTANTS", RANGE_CONSTANTS)]));
    let measured: Vec<statlab_data::worksheet::CellValue> =
        data.cells.iter().flatten().flatten().map(|y| Some(statlab_data::worksheet::Value::Number(*y))).collect();
    let input = json!({ "cells": data.cells });
    let meta = json!({
        "parts": data.parts,
        "operators": data.operators,
        "part": variable_name(worksheet, settings.part),
        "operator": settings.operator.map(|column| variable_name(worksheet, column)),
        "measurement": variable_name(worksheet, settings.column),
        "cells": data.cells,
        "decimals": data_decimals(measured.iter()),
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// The (part, operator) pairs whose range is above the upper limit, with the range.
pub(crate) fn flagged(value: &Value) -> Vec<(usize, usize, f64)> {
    let Some(limit) = value["rUpper"].as_f64() else { return Vec::new() };
    let mut out = Vec::new();
    for (i, row) in value["ranges"].as_array().into_iter().flatten().enumerate() {
        for (j, range) in row.as_array().into_iter().flatten().enumerate() {
            // A range a hair above the limit only by rounding is not flagged.
            if let Some(range) = range.as_f64().filter(|range| *range > limit * (1.0 + 1e-12)) {
                out.push((i, j, range));
            }
        }
    }
    out
}

/// A gage run chart result, from the engine's output and the builder's meta.
pub fn read_gage_run(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let strings =
        |key: &str| -> Option<Vec<String>> { meta[key].as_array()?.iter().map(|name| name.as_str().map(str::to_owned)).collect() };
    let (parts, operators) = (strings("parts")?, strings("operators")?);
    let cells = meta["cells"].as_array()?;
    let b = operators.len().max(1);
    let ranges = value["ranges"].as_array()?;
    if parts.is_empty()
        || cells.len() != parts.len()
        || ranges.len() != parts.len()
        || value["partMeans"].as_array()?.len() != parts.len()
        || value["operatorMeans"].as_array()?.len() != b
        || cells.iter().any(|row| row.as_array().is_none_or(|row| row.len() != b))
        || ranges.iter().any(|row| row.as_array().is_none_or(|row| row.len() != b))
    {
        return None;
    }
    let measurement = json!(meta["measurement"].as_str().unwrap_or_default());
    let part_name = json!(meta["part"].as_str().unwrap_or_default());
    let operator_name = json!(meta["operator"].as_str().unwrap_or_default());
    let named = !operators.is_empty();
    let mut tables = Vec::new();
    // By part: its readings, mean and each operator's range.
    let any_range = ranges.iter().flat_map(|row| row.as_array().into_iter().flatten()).any(|range| !range.is_null());
    let head = |name: &Value| m("anomName", &[("name", name.clone())]);
    let mut columns = vec![(head(&part_name), "text"), (p("gageRunN"), "count"), (p("gageRunMean"), "stat")];
    if any_range {
        if named {
            columns.extend(operators.iter().map(|name| (m("gageRunRangeOf", &[("name", json!(name))]), "stat")));
        } else {
            columns.push((p("gageRange"), "stat"));
        }
    }
    let rows: Vec<Vec<Value>> = parts
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let mut row = vec![json!(name), value["partCounts"][i].clone(), value["partMeans"][i].clone()];
            if any_range {
                row.extend(ranges[i].as_array().into_iter().flatten().cloned());
            }
            row
        })
        .collect();
    tables.push(table(m("gageByName", &[("name", part_name.clone())]), &columns, rows));
    if named {
        let rows: Vec<Vec<Value>> = operators
            .iter()
            .enumerate()
            .map(|(j, name)| vec![json!(name), value["operatorCounts"][j].clone(), value["operatorMeans"][j].clone()])
            .collect();
        tables.push(table(
            m("gageByName", &[("name", operator_name.clone())]),
            &[(head(&operator_name), "text"), (p("gageRunN"), "count"), (p("gageRunMean"), "stat")],
            rows,
        ));
    }
    let trial_means = value["trialMeans"].as_array()?;
    if trial_means.len() >= 2 {
        let rows: Vec<Vec<Value>> =
            trial_means.iter().enumerate().map(|(k, mean)| vec![json!(k + 1), value["trialCounts"][k].clone(), mean.clone()]).collect();
        tables.push(table(
            p("gageRunByTrial"),
            &[(p("gageRunTrial"), "count"), (p("gageRunN"), "count"), (p("gageRunMean"), "stat")],
            rows,
        ));
    }
    // The readings.
    let mut readings = vec![m("gageRunOverall", &[("n", num("count", &value["n"])), ("mean", num("stat", &value["mean"]))])];
    match (value["rBar"].as_f64(), value["rUpper"].as_f64()) {
        (None, _) => readings.push(p("gageRunNoRanges")),
        (Some(_), None) => {
            readings.push(m("gageRunRBar", &[("rbar", num("stat", &value["rBar"]))]));
            readings.push(p("gageRunNoLimit"));
        }
        (Some(_), Some(_)) => {
            readings.push(m(
                "gageRunLimit",
                &[
                    ("rbar", num("stat", &value["rBar"])),
                    ("trials", num("count", &value["trials"])),
                    ("upper", num("stat", &value["rUpper"])),
                ],
            ));
            let found = flagged(&value);
            readings.push(if found.is_empty() {
                p("gageRunNoneAbove")
            } else {
                let pairs: Vec<Value> = found
                    .iter()
                    .map(|&(i, j, range)| {
                        let who = if named {
                            m("gageRunPair", &[("part", json!(parts[i])), ("operator", json!(operators[j]))])
                        } else {
                            json!(parts[i])
                        };
                        m("gageRunAbove", &[("who", who), ("range", num("stat", &json!(range)))])
                    })
                    .collect();
                m("gageRunAboveList", &[("list", crate::views::plain::list(pairs))])
            });
        }
    }
    readings.push(p("gageRunNoTest"));
    // The chart: every reading by part, each operator's in the order taken, with a gap between parts.
    let mut labels = Vec::new();
    let mut lines: Vec<Vec<Value>> = vec![Vec::new(); b];
    for (i, row) in cells.iter().enumerate() {
        let row = row.as_array()?;
        let most = row.iter().map(|trials| trials.as_array().map_or(0, Vec::len)).max().unwrap_or(0);
        if i > 0 {
            labels.push(String::new());
            lines.iter_mut().for_each(|line| line.push(Value::Null));
        }
        for k in 0..most {
            labels.push(if most > 1 { format!("{} · {}", parts[i], k + 1) } else { parts[i].clone() });
            for (j, line) in lines.iter_mut().enumerate() {
                line.push(row[j].as_array().and_then(|trials| trials.get(k)).cloned().unwrap_or(Value::Null));
            }
        }
    }
    let series: Vec<Value> = lines
        .into_iter()
        .enumerate()
        .map(|(j, values)| json!({ "name": operators.get(j).map_or(Value::Null, |name| json!(name)), "values": values }))
        .collect();
    let plot = json!({
        "title": m("gageRunTitle", &[("name", measurement.clone())]),
        "yTitle": m("anomName", &[("name", measurement)]),
        "reference": value["mean"],
        "panels": [{
            "title": if named { m("gageRunPanelBy", &[("part", part_name.clone()), ("operator", operator_name)]) } else { m("gageRunPanel", &[("part", part_name.clone())]) },
            "xTitle": m("gageRunAxis", &[("part", part_name)]),
            "labels": labels,
            "series": series,
        }],
    });
    let (plain, details) = crate::views::plain::gage_run::run_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.quality.gage.run-chart",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "plots": [plot],
        "readings": readings,
        "glossary": glossary(&[("gageRunRangeTerm", "glossaryGageRunRange"), ("gageRunLimitTerm", "glossaryGageRunLimit")]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
