//! The analyses' builders, translated from v1's script builders in `src/analyses/` (with `pythonParts.ts`,
//! `controlPython.ts`, `capabilityPython.ts` and `controlData.ts`): settings and a worksheet in, the
//! Show-code Python and the engine's input out. Each module is a translation of its TypeScript file,
//! its Python kept as v1 writes it (`${name}` marks where a builder fills something in), and
//! `analyses.rs` is `commands.ts`, from a command's id and settings to its run.

pub mod acceptance_chart;
pub mod analyses;
pub mod anom;
pub mod anova;
pub mod association;
pub mod attribute_agreement;
pub mod attribute_gage;
pub mod basic_tests;
pub mod best_subsets;
pub mod binary_factorial;
pub mod capability;
pub mod capability_more;
pub mod capability_python;
pub mod category_graphs;
pub mod category_regression;
pub mod cause_effect;
pub mod chunky;
pub mod cluster;
pub mod commands;
pub mod concentration;
pub mod control_charts;
pub mod control_data;
pub mod control_python;
pub mod descriptive;
pub mod design_power;
pub mod distribution_plot;
// P11: MANOVA and the multivariate methods.
pub mod correspondence;
pub mod decimal_eigen;
// P12: the decision tree.
pub mod decision_tree;
pub mod discriminant;
// P12: gradient boosting.
pub mod dominant_search;
pub mod emp;
// P12: the random forest.
pub mod end_count;
pub mod equal_variances;
pub mod equivalence;
pub mod factor_analysis;
pub mod factor_plots;
pub mod factorial;
pub mod fit_regression;
pub mod gage;
pub mod gage_accuracy;
pub mod gage_run;
pub mod glm;
pub mod gradient_boosting;
pub mod graph_builder;
pub mod graphical_summary;
pub mod graphs;
pub mod heatmap;
pub mod item_analysis;
pub mod manova;
pub mod means_tests;
pub mod measurement_agreement;
pub mod random_forest;
// P11: the mixed effects model and the expanded gage R&R.
pub mod gage_expanded;
pub mod mixed_model;
pub mod mixture;
// P12: model comparison.
pub mod model_comparison;
pub mod multi_vari;
pub mod multivariate;
pub mod nonparametrics;
pub mod normality;
pub mod oee;
pub mod optimizer;
// P11: nonlinear, orthogonal and partial least squares regression.
pub mod nonlinear;
pub mod orthogonal;
pub mod pareto;
pub mod partial_least_squares;
pub mod power;
pub mod pre_control;
pub mod screening;
pub mod split_plot;
// P9: autocorrelation, partial autocorrelation and cross correlation.
pub mod correlogram;
pub mod principal_components;
pub mod probability_plot;
pub mod python_parts;
pub mod rare_events;
pub mod readers;
pub mod regression;
pub mod relation_graphs;
pub mod resampling;
pub mod response_surface;
pub mod run_chart;
pub mod rust_program;
pub mod sample_size;
pub mod smoothing;
pub mod special_charts;
pub mod spread_graphs;
pub mod steps;
pub mod surface_grid;
pub mod tables;
pub mod tabulated;
pub mod taguchi;
pub mod time_weighted;
pub mod tolerance_parallelogram;
pub mod tolerance_sampling;
// P9: trend analysis and decomposition.
pub mod correlation_map;
pub mod data_log;
pub mod decomposition;
pub mod trend_analysis;
pub mod vda5;
// P10: the parallel coordinates, binned scatter and wafer plots.
pub mod binned_scatter;
pub mod parallel_plot;
pub mod wafer;
// P9: Winters' method.
pub mod winters;
// P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
pub mod arima;
pub mod dickey_fuller;
// P11: Cox regression and repairable systems.
pub mod cox;
pub mod repairable;
// P11: the distribution analysis of life data.
pub mod life_distribution;
// P11: accelerated life testing, regression with life data and probit analysis.
pub mod accelerated_life;
pub mod life_python;
pub mod life_regression;
pub mod life_stress;
pub mod probit_analysis;
// P11: test plans, warranty analysis and the stability study.
pub mod stability;
pub mod test_plans;
pub mod warranty;
// P11: distribution identification, the Johnson transformation and automated capability.
pub mod capability_automated;
pub mod distribution_id;
mod fits_python;
// P10: the Assistant's report cards.
pub mod assistant;
pub mod assistant_card;
pub mod assistant_python;

use serde::Serialize;
use serde_json::Value;
use statlab_data::json::write_string;
use statlab_data::worksheet::{CellValue, Worksheet};
use std::cmp::Ordering;

/// v1's `PythonScript`: the code, and the Pyodide packages it loads first.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PythonScript {
    pub code: String,
    pub packages: Vec<&'static str>,
}

/// What a builder gives back: the Python (Show code), what the result is read with (`meta`), and
/// the variables the Python starts with, as plain data for the Rust engine (`input`).
#[derive(Clone, Debug, PartialEq)]
pub struct Built {
    pub script: PythonScript,
    pub meta: Value,
    pub input: Value,
}

/// How text is put in order where v1 uses `Intl.Collator(undefined, { numeric: true, sensitivity:
/// 'base' })`: the browser's collation, which the caller supplies.
pub type Natural<'a> = &'a dyn Fn(&str, &str) -> Ordering;

/// A template with its `${name}` placeholders filled in, in one pass, so text filled in is never
/// read for placeholders itself.
pub(crate) fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len() + values.iter().map(|(_, value)| value.len()).sum::<usize>());
    let mut rest = template;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let end = after.find('}').expect("a placeholder ends with }");
        let name = &after[..end];
        let (_, value) = values.iter().find(|(key, _)| *key == name).unwrap_or_else(|| panic!("no value for ${{{name}}}"));
        out.push_str(value);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

/// `JSON.stringify` of a string.
pub(crate) fn json_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    write_string(&mut out, text);
    out
}

/// `JSON.stringify` of a list of strings.
pub(crate) fn json_texts<S: AsRef<str>>(texts: &[S]) -> String {
    format!("[{}]", texts.iter().map(|text| json_text(text.as_ref())).collect::<Vec<_>>().join(","))
}

/// A Python boolean.
pub(crate) fn py_bool(value: bool) -> &'static str {
    if value { "True" } else { "False" }
}

/// `worksheet.columns[index]?.values ?? []`.
pub(crate) fn values_of(worksheet: &Worksheet, index: usize) -> &[CellValue] {
    worksheet.columns.get(index).map_or(&[], |column| &column.values)
}

/// A finite number, or `None` for anything else (text, a missing value, NaN or ±∞).
pub(crate) fn finite(value: &CellValue) -> Option<f64> {
    match value {
        Some(statlab_data::worksheet::Value::Number(x)) if x.is_finite() => Some(*x),
        _ => None,
    }
}
