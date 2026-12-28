//! v1's `controlCharts.ts`, its build half: Stat › Control Charts, the Xbar-R, Xbar-S, Xbar, R, S,
//! I-MR, I, MR, P, NP, C and U charts with the tests for special causes, stages and historical
//! values. Each builds a Python script with the data written in (what Show code shows).

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Value as Cell, Worksheet};

use super::control_data::{Stage, SubgroupSpec, attribute_sizes, column_subgroups, row_subgroups, stages_of};
use super::control_python::{ControlCodeParts, control_code};
use super::descriptive::{data_decimals, python_values, variable_name};
use super::{Built, PythonScript, finite, json_text, values_of};

/// `familyOf`: "subgroups", "individuals" or "attributes".
pub fn family_of(kind: &str) -> &'static str {
    match kind {
        "i-mr" | "i" | "mr" => "individuals",
        "p" | "np" | "c" | "u" => "attributes",
        _ => "subgroups",
    }
}

/// `PANELS`: the panels of each chart, top to bottom.
pub fn panels(kind: &str) -> &'static [&'static str] {
    match kind {
        "xbar-r" => &["xbar", "r"],
        "xbar-s" => &["xbar", "s"],
        "xbar" => &["xbar"],
        "r" => &["r"],
        "s" => &["s"],
        "i-mr" => &["i", "mr"],
        "i" => &["i"],
        "mr" => &["mr"],
        "p" => &["p"],
        "np" => &["np"],
        "c" => &["c"],
        _ => &["u"],
    }
}

/// `TEST_K`: the tests for special causes and their usual K.
pub fn test_k(test: f64) -> Option<f64> {
    const K: [f64; 8] = [3.0, 9.0, 6.0, 14.0, 2.0, 4.0, 15.0, 8.0];
    (test.fract() == 0.0 && (1.0..=8.0).contains(&test)).then(|| K[test as usize - 1])
}

/// `[...new Set(tests)].filter((test) => test in TEST_K).sort((a, b) => a - b)`.
pub fn chosen_tests(tests: &[f64]) -> Vec<f64> {
    let mut chosen: Vec<f64> = Vec::new();
    for &test in tests {
        if test_k(test).is_some() && !chosen.contains(&test) {
            chosen.push(test);
        }
    }
    chosen.sort_by(f64::total_cmp);
    chosen
}

/// The `tests` dictionary of a script, such as {1: 3, 2: 9}.
pub fn tests_dictionary(tests: &[f64]) -> String {
    let entries =
        tests.iter().map(|&test| format!("{}: {}", js::number_to_string(test), js::number_to_string(test_k(test).unwrap_or(f64::NAN))));
    format!("{{{}}}", entries.collect::<Vec<_>>().join(", "))
}

/// Known values to use instead of estimates (`historical`), one for all stages or one per stage.
#[derive(Clone, Debug)]
pub struct Historical {
    pub mean: Vec<Option<f64>>,
    pub sigma: Vec<Option<f64>>,
}

/// `ControlChartSettings`.
#[derive(Clone, Debug)]
pub struct ControlChartSettings {
    pub kind: String,
    /// One chart each; with the "rows" layout, the columns that hold one subgroup per row (one chart).
    pub columns: Vec<usize>,
    /// "column" or "rows".
    pub layout: String,
    /// Subgroup charts: the subgroup size or ID column. P, NP and U charts: the subgroup sizes.
    pub subgroup: SubgroupSpec,
    pub stage: Option<usize>,
    pub tests: Vec<f64>,
    /// "rbar", "sbar" or "pooled".
    pub sigma: String,
    pub historical: Historical,
}

/// A subgroup spec as the settings write it.
pub fn subgroup_json(spec: SubgroupSpec) -> Value {
    match spec {
        SubgroupSpec::Number(value) => json!({ "kind": "number", "value": value }),
        SubgroupSpec::Column(column) => json!({ "kind": "column", "column": column }),
    }
}

/// The stages as the metas hold them.
pub(crate) fn stages_json(stages: &[Stage]) -> Vec<Value> {
    stages.iter().map(|stage| json!({ "start": stage.start, "name": stage.name })).collect()
}

struct PreparedChart {
    name: String,
    decimals: usize,
    labels: Option<Vec<String>>,
    rows: Vec<[usize; 2]>,
    stages: Vec<Stage>,
    /// The data as written into the script.
    literal: String,
    /// The same data as plain values, for the Rust engine.
    data: Value,
    points: usize,
}

/// A number or null, as the Rust engine reads it.
fn finite_json(value: &CellValue) -> Value {
    finite(value).map_or(Value::Null, |x| json!(x))
}

/// `pyList`.
fn py_list(values: &[CellValue]) -> String {
    format!("[\n{}\n        ]", python_values(values))
}

/// `pyNumbers`: a Python list of historical values, None for one to estimate.
fn py_numbers(values: &[Option<f64>]) -> String {
    let values: &[Option<f64>] = if values.is_empty() { &[None] } else { values };
    format!("[{}]", values.iter().map(|value| value.map_or_else(|| "None".to_owned(), js::number_to_string)).collect::<Vec<_>>().join(", "))
}

/// `prepare`: each chart's data, subgroups, individual values, or counts with sizes.
fn prepare(worksheet: &Worksheet, settings: &ControlChartSettings, regional: Regional) -> Vec<PreparedChart> {
    let family = family_of(&settings.kind);
    let stage_for =
        |rows: &[[usize; 2]]| stages_of(worksheet, settings.stage, &rows.iter().map(|[first, _]| *first).collect::<Vec<_>>(), regional);
    let start_list = |stages: &[Stage]| if stages.is_empty() { vec![0] } else { stages.iter().map(|stage| stage.start).collect() };
    let starts = |stages: &[Stage]| format!("[{}]", start_list(stages).iter().map(usize::to_string).collect::<Vec<_>>().join(", "));
    if family == "subgroups" {
        let sets: Vec<(String, Vec<CellValue>, _)> = if settings.layout == "rows" {
            vec![(
                settings.columns.iter().map(|&index| variable_name(worksheet, index)).collect::<Vec<_>>().join(", "),
                settings.columns.iter().flat_map(|&index| values_of(worksheet, index).iter().cloned()).collect(),
                row_subgroups(worksheet, &settings.columns),
            )]
        } else {
            settings
                .columns
                .iter()
                .map(|&index| {
                    (
                        variable_name(worksheet, index),
                        values_of(worksheet, index).to_vec(),
                        column_subgroups(worksheet, index, settings.subgroup, regional),
                    )
                })
                .collect()
        };
        return sets
            .into_iter()
            .map(|(name, values, data)| {
                let stages = stage_for(&data.rows);
                let groups = data
                    .subgroups
                    .iter()
                    .map(|group| format!("            [{}],", group.iter().map(|value| finite(value).map_or_else(|| "nan".to_owned(), js::number_to_string)).collect::<Vec<_>>().join(", ")))
                    .collect::<Vec<_>>()
                    .join("\n");
                let literal = format!("    {}: {{\n        \"subgroups\": [\n{groups}\n        ],\n        \"stages\": {},\n    }},", json_text(&name), starts(&stages));
                PreparedChart {
                    decimals: data_decimals(&values),
                    labels: data.labels,
                    rows: data.rows,
                    points: data.subgroups.len(),
                    data: json!({
                        "name": name,
                        "subgroups": data.subgroups.iter().map(|group| group.iter().map(finite_json).collect::<Vec<_>>()).collect::<Vec<_>>(),
                        "stages": start_list(&stages),
                    }),
                    stages,
                    literal,
                    name,
                }
            })
            .collect();
    }
    settings
        .columns
        .iter()
        .map(|&index| {
            let name = variable_name(worksheet, index);
            let values = values_of(worksheet, index);
            let rows: Vec<[usize; 2]> = (0..values.len()).map(|row| [row + 1, row + 1]).collect();
            let stages = stage_for(&rows);
            let needs_sizes = family == "attributes" && settings.kind != "c";
            let size_values = needs_sizes.then(|| attribute_sizes(worksheet, values.len(), settings.subgroup));
            let size_cells = size_values.as_ref().map(|sizes| sizes.iter().map(|size| size.map(Cell::Number)).collect::<Vec<CellValue>>());
            let sizes = size_cells.as_ref().map_or_else(String::new, |sizes| format!("\n        \"sizes\": {},", py_list(sizes)));
            let key = if family == "individuals" { "values" } else { "counts" };
            let mut data = serde_json::Map::new();
            data.insert("name".to_owned(), json!(name));
            data.insert(key.to_owned(), Value::Array(values.iter().map(finite_json).collect()));
            if let Some(sizes) = &size_cells {
                data.insert("sizes".to_owned(), Value::Array(sizes.iter().map(finite_json).collect()));
            }
            data.insert("stages".to_owned(), json!(start_list(&stages)));
            let literal = format!(
                "    {}: {{\n        \"{key}\": {},{sizes}\n        \"stages\": {},\n    }},",
                json_text(&name),
                py_list(values),
                starts(&stages)
            );
            PreparedChart {
                decimals: data_decimals(values),
                labels: None,
                points: values.len(),
                rows,
                stages,
                literal,
                data: Value::Object(data),
                name,
            }
        })
        .collect()
}

/// `TITLES`.
fn title(kind: &str) -> &'static str {
    match kind {
        "xbar-r" => "Xbar-R chart",
        "xbar-s" => "Xbar-S chart",
        "xbar" => "Xbar chart",
        "r" => "R chart",
        "s" => "S chart",
        "i-mr" => "I-MR chart",
        "i" => "Individuals chart",
        "mr" => "Moving range chart",
        "p" => "P chart",
        "np" => "NP chart",
        "c" => "C chart",
        _ => "U chart",
    }
}

/// `controlChartScript`: the Python behind a control chart.
pub fn control_chart_script(worksheet: &Worksheet, settings: &ControlChartSettings, regional: Regional) -> Built {
    let charts = prepare(worksheet, settings, regional);
    let family = family_of(&settings.kind);
    let tests = chosen_tests(&settings.tests);
    let data = charts.iter().map(|chart| chart.literal.as_str()).collect::<Vec<_>>().join("\n");
    let code = control_code(&ControlCodeParts {
        title: title(&settings.kind),
        chart: &settings.kind,
        family,
        panels: panels(&settings.kind),
        data: &data,
        tests: &tests_dictionary(&tests),
        sigma: &settings.sigma,
        mean: &py_numbers(&settings.historical.mean),
        sd: &py_numbers(&settings.historical.sigma),
    });
    let or_none = |values: &[Option<f64>]| if values.is_empty() { vec![None] } else { values.to_vec() };
    Built {
        script: PythonScript { code, packages: vec!["numpy"] },
        input: json!({
            "chart": settings.kind,
            "charts": charts.iter().map(|chart| chart.data.clone()).collect::<Vec<_>>(),
            "tests": tests.iter().map(|&test| json!([test, test_k(test)])).collect::<Vec<_>>(),
            "sigma": settings.sigma,
            "historical": { "mean": or_none(&settings.historical.mean), "sigma": or_none(&settings.historical.sigma) },
        }),
        meta: json!({
            "settings": {
                "kind": settings.kind,
                "columns": settings.columns,
                "layout": settings.layout,
                "subgroup": subgroup_json(settings.subgroup),
                "stage": settings.stage.map_or(-1, |stage| stage as i64),
                "tests": tests,
                "sigma": settings.sigma,
                "historical": { "mean": settings.historical.mean, "sigma": settings.historical.sigma },
            },
            "stageName": settings.stage.map(|stage| variable_name(worksheet, stage)),
            "charts": charts.iter().map(|chart| json!({
                "name": chart.name,
                "decimals": chart.decimals,
                "labels": chart.labels,
                "rows": chart.rows,
                "stages": stages_json(&chart.stages),
                "points": chart.points,
            })).collect::<Vec<_>>(),
        }),
    }
}
