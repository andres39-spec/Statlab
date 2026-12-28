//! v1's `capability.ts`, its build half: Stat › Quality Tools › Capability analysis, the normal
//! capability analysis and the capability summary. Each builds a Python script with the data written
//! in (what Show code shows).

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::capability_python::{CapabilityCodeParts, SummaryParts, capability_code};
use super::control_charts::{chosen_tests, subgroup_json, test_k, tests_dictionary};
use super::control_data::{SubgroupSpec, column_subgroups, row_subgroups};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};

/// Confidence intervals for the indices: a level in percent, and "two" for two-sided intervals or
/// "lower" for lower bounds.
#[derive(Clone, Debug)]
pub struct Confidence {
    pub level: f64,
    pub sides: String,
}

/// `CapabilitySettings`.
#[derive(Clone, Debug)]
pub struct CapabilitySettings {
    /// "normal" or "summary".
    pub analysis: String,
    /// "column" or "rows".
    pub layout: String,
    pub columns: Vec<usize>,
    pub subgroup: SubgroupSpec,
    pub lsl: Option<f64>,
    pub usl: Option<f64>,
    pub target: Option<f64>,
    pub subgroup_method: String,
    pub individual_method: String,
    pub unbiased: bool,
    pub historical_mean: Option<f64>,
    pub historical_sigma: Option<f64>,
    pub tolerance: f64,
    pub confidence: Option<Confidence>,
    pub z_values: bool,
    pub tests: Vec<f64>,
}

/// `py`: a number, or None.
fn py(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// `capabilityScript`: the Python behind a capability analysis or summary.
pub fn capability_script(worksheet: &Worksheet, settings: &CapabilitySettings, regional: Regional) -> Built {
    let rows = settings.layout == "rows";
    let first = settings.columns.first().copied().unwrap_or_default();
    let data =
        if rows { row_subgroups(worksheet, &settings.columns) } else { column_subgroups(worksheet, first, settings.subgroup, regional) };
    let name = if rows {
        settings.columns.iter().map(|&index| variable_name(worksheet, index)).collect::<Vec<_>>().join(", ")
    } else {
        variable_name(worksheet, first)
    };
    let used: &[usize] = if rows { &settings.columns } else { &settings.columns[..settings.columns.len().min(1)] };
    let counts: Vec<usize> = data.subgroups.iter().map(|group| group.iter().filter(|value| finite(value).is_some()).count()).collect();
    let individuals = counts.iter().all(|&count| count <= 1);
    let chart = if individuals {
        "i-mr"
    } else if counts.iter().copied().max().unwrap_or(0) <= 8 {
        "xbar-r"
    } else {
        "xbar-s"
    };
    let method = if individuals { &settings.individual_method } else { &settings.subgroup_method };
    let decimals = data_decimals(used.iter().flat_map(|&index| values_of(worksheet, index)));
    let tests = chosen_tests(&settings.tests);
    let summary = settings.analysis == "summary";
    let subgroups = data
        .subgroups
        .iter()
        .map(|group| {
            format!(
                "    [{}],",
                group
                    .iter()
                    .map(|value| finite(value).map_or_else(|| "nan".to_owned(), js::number_to_string))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let tests_text = tests_dictionary(&tests);
    let code = capability_code(&CapabilityCodeParts {
        title: if summary { "Capability summary (normal)" } else { "Capability analysis (normal)" },
        name: &name,
        subgroups: &subgroups,
        decimals,
        lsl: &py(settings.lsl),
        usl: &py(settings.usl),
        target: &py(settings.target),
        method,
        unbiased: settings.unbiased,
        mean: &py(settings.historical_mean),
        sigma: &py(settings.historical_sigma),
        tolerance: &js::number_to_string(settings.tolerance),
        confidence: &settings.confidence.as_ref().map_or_else(|| "None".to_owned(), |confidence| js::number_to_string(confidence.level)),
        sides: settings.confidence.as_ref().map_or("two", |confidence| &confidence.sides),
        summary: summary.then_some(SummaryParts { chart, tests: &tests_text }),
    });
    let sides = settings.confidence.as_ref().map_or("two", |confidence| confidence.sides.as_str());
    let input = json!({
        "name": name,
        "subgroups": data.subgroups.iter().map(|group| group.iter().map(|value| finite(value).map_or(Value::Null, |x| json!(x))).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "decimals": decimals,
        "lsl": settings.lsl,
        "usl": settings.usl,
        "target": settings.target,
        "method": method,
        "unbiased": settings.unbiased,
        "historical": { "mean": settings.historical_mean, "sigma": settings.historical_sigma },
        "tolerance": settings.tolerance,
        "confidence": settings.confidence.as_ref().map(|confidence| confidence.level),
        "sides": sides,
        "summary": summary.then(|| json!({ "chart": chart, "tests": tests.iter().map(|&test| json!([test, test_k(test)])).collect::<Vec<_>>() })),
    });
    Built {
        script: PythonScript { code, packages: if settings.confidence.is_some() { vec!["numpy", "scipy"] } else { vec!["numpy"] } },
        meta: json!({
            "settings": {
                "analysis": settings.analysis,
                "layout": settings.layout,
                "columns": settings.columns,
                "subgroup": subgroup_json(settings.subgroup),
                "lsl": settings.lsl,
                "usl": settings.usl,
                "target": settings.target,
                "subgroupMethod": settings.subgroup_method,
                "individualMethod": settings.individual_method,
                "unbiased": settings.unbiased,
                "historical": { "mean": settings.historical_mean, "sigma": settings.historical_sigma },
                "tolerance": settings.tolerance,
                "confidence": settings.confidence.as_ref().map(|confidence| json!({ "level": confidence.level, "sides": confidence.sides })),
                "zValues": settings.z_values,
                "tests": if summary { tests } else { Vec::new() },
            },
            "name": name,
            "decimals": decimals,
            "labels": data.labels,
            "rows": data.rows,
            "chart": chart,
            "method": method,
        }),
        input,
    }
}
