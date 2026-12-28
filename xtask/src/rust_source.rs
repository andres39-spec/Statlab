//! The engine's own Rust for Show code: for each of the engine's commands, the module that computes
//! it and the modules of statlab-engine and statlab-core it calls on directly, which `cargo xtask
//! build` publishes under /assets/ so the app shows them beside the Python, offline too.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The module of statlab-engine that computes a command.
pub fn module_of(command: &str) -> Option<&'static str> {
    Some(match command {
        "calc.random" | "calc.distributions" => "calc",
        "graph.bar" | "graph.pie" => "category_graphs",
        "graph.distribution" => "distribution_plot",
        "graph.probability" => "probability_plot",
        "graph.histogram" | "graph.boxplot" | "graph.individual-value" | "graph.time-series" => "graphs",
        "graph.dotplot" | "graph.interval" => "spread_graphs",
        "graph.bubble" | "graph.matrix" | "graph.scatterplot" => "relation_graphs",
        "graph.advanced.parallel" => "parallel_plot",
        "graph.advanced.binned-scatterplot" => "binned_scatter",
        "graph.advanced.wafer" => "wafer",
        "graph.3d.contour" | "graph.3d.surface" | "graph.3d.wireframe" => "surface_grid",
        "graph.builder" => "graph_builder",
        "graph.advanced.heatmap" => "heatmap",
        "graph.advanced.correlogram" => "correlation_map",
        "stat.tables.tabulated" => "tabulated",
        "stat.basic.descriptive" => "descriptive",
        "stat.basic.graphical-summary" => "graphical_summary",
        "stat.basic.normality" => "normality",
        "stat.basic.one-z" | "stat.basic.one-t" | "stat.basic.two-t" | "stat.basic.paired-t" => "means_tests",
        "stat.basic.correlation" | "stat.basic.covariance" | "stat.basic.outlier" | "stat.basic.poisson-fit" => "association",
        "stat.anova.one-way" => "anova",
        "stat.anova.means" => "anom",
        "stat.anova.equal-variances" => "equal_variances",
        "stat.anova.main-effects" | "stat.anova.interaction" => "factor_plots",
        "stat.power.estimation" | "stat.power.tolerance-intervals" => "sample_size",
        "stat.quality.capability.normal" | "stat.quality.capability.summary" => "capability",
        "stat.quality.capability.nonnormal"
        | "stat.quality.capability.nonparametric"
        | "stat.quality.capability.between-within"
        | "stat.quality.capability.batch"
        | "stat.quality.capability.binomial"
        | "stat.quality.capability.poisson"
        | "stat.quality.box-cox" => "capability_more",
        // P11: distribution identification, the Johnson transformation and automated capability.
        "stat.quality.distribution-id" => "distribution_id",
        "stat.quality.johnson" => "johnson",
        "stat.quality.capability.automated" => "capability_automated",
        "stat.quality.tolerance-intervals" | "stat.quality.acceptance-sampling" => "tolerance_sampling",
        "stat.quality.gage.vda-5" => "vda5",
        "stat.control-charts.acceptance" => "acceptance_chart",
        // P5's dominant-cause tools.
        "stat.dominant-cause.components-search" | "stat.dominant-cause.variables-search" => "dominant_search",
        "stat.dominant-cause.concentration" => "concentration",
        "stat.dominant-cause.pre-control" => "pre_control",
        "stat.quality.oee" => "oee",
        // P9: trend analysis and decomposition.
        "stat.time-series.trend" => "trend_analysis",
        "stat.time-series.decomposition" => "decomposition",
        // P9: cluster observations and cluster variables.
        "stat.multivariate.cluster-observations" | "stat.multivariate.cluster-variables" => "cluster",
        // P9: the correlograms.
        "stat.time-series.autocorrelation" | "stat.time-series.partial-autocorrelation" | "stat.time-series.cross-correlation" => {
            "correlogram"
        }
        // P9: principal components and item analysis.
        "stat.multivariate.principal-components" => "principal_components",
        "stat.multivariate.item" => "item_analysis",
        // P9: moving average, single and double exponential smoothing.
        "stat.time-series.moving-average" | "stat.time-series.single-exponential" | "stat.time-series.double-exponential" => "smoothing",
        // P11: the mixed effects model and the expanded gage R&R.
        "stat.anova.mixed" => "mixed_model",
        "stat.quality.gage.expanded" => "gage_expanded",
        // P9: Winters' method.
        "stat.time-series.winters" => "winters",
        // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
        "stat.time-series.arima" | "stat.time-series.best-arima" => "arima",
        "stat.time-series.dickey-fuller" => "dickey_fuller",
        // P11: Cox regression and repairable systems.
        "stat.reliability.cox" => "cox",
        "stat.reliability.repairable" => "repairable",
        // P11: distribution analysis of life data.
        "stat.reliability.distribution" => "life_distribution",
        // P11: accelerated life testing, regression with life data and probit analysis.
        "stat.reliability.accelerated-life" => "accelerated_life",
        "stat.reliability.life-regression" => "life_regression",
        "stat.reliability.probit" => "probit_analysis",
        // P11: test plans, warranty analysis and the stability study.
        "stat.reliability.test-plans" => "test_plans",
        "stat.reliability.warranty" => "warranty",
        "stat.reliability.stability" => "stability",
        // P10: the report cards.
        area if area.starts_with("assistant.") => "assistant",
        "stat.dominant-cause.end-count"
        | "stat.dominant-cause.b-vs-c"
        | "stat.dominant-cause.paired-comparisons"
        | "stat.dominant-cause.product-process-search" => "end_count",
        "stat.quality.cause-effect" | "stat.quality.chunky-data" | "stat.quality.run-chart" => "quality_tools",
        "stat.quality.pareto" => "pareto",
        "stat.quality.gage.run-chart" => "gage_run",
        "stat.quality.gage.linearity-bias" | "stat.quality.gage.type-1" => "gage_accuracy",
        "stat.quality.gage.attribute" => "attribute_gage",
        "stat.quality.gage.emp" => "emp",
        "stat.quality.attribute-agreement" => "attribute_agreement",
        "stat.quality.multi-vari" | "stat.quality.variability" => "multi_vari",
        "stat.dominant-cause.measurement-agreement" => "measurement_agreement",
        "stat.dominant-cause.tolerance-parallelogram" => "tolerance_parallelogram",
        "stat.regression.fitted-line" => "regression",
        "stat.regression.fit" | "stat.anova.glm" => "fit_regression",
        "stat.regression.best-subsets" => "fit_regression",
        // P11: MANOVA and the multivariate methods.
        "stat.anova.manova" => "manova",
        "stat.multivariate.factor" => "factor_analysis",
        // P12: the decision tree.
        "stat.predictive.decision-tree" => "decision_tree",
        "stat.multivariate.discriminant" => "discriminant",
        // P12: gradient boosting.
        "stat.predictive.gradient-boosting" => "gradient_boosting",
        // P12: model comparison.
        "stat.predictive.model-comparison" => "model_comparison",
        "stat.multivariate.correspondence" => "correspondence",
        // P12: the random forest.
        "stat.predictive.random-forest" => "random_forest",
        "stat.regression.optimizer" => "optimizer",
        // P11: nonlinear, orthogonal and partial least squares regression.
        "stat.regression.nonlinear" => "nonlinear",
        "stat.regression.orthogonal" => "orthogonal",
        "stat.regression.pls" => "partial_least_squares",
        "stat.doe.factorial.analyze" => "factorial",
        "stat.doe.factorial.binary" => "binary_factorial",
        "stat.doe.screening.analyze" => "screening",
        "stat.doe.factorial.analyze-split-plot" => "split_plot",
        "stat.control-charts.time-weighted.moving-average"
        | "stat.control-charts.time-weighted.ewma"
        | "stat.control-charts.time-weighted.cusum" => "time_weighted",
        "stat.control-charts.attributes.laney-p"
        | "stat.control-charts.attributes.laney-u"
        | "stat.control-charts.individuals.z-mr"
        | "stat.control-charts.subgroups.i-mr-r-s"
        | "stat.control-charts.subgroups.zone" => "special_charts",
        "stat.control-charts.rare-events.g" | "stat.control-charts.rare-events.t" => "rare_events",
        "stat.control-charts.multivariate.t-squared"
        | "stat.control-charts.multivariate.generalized-variance"
        | "stat.control-charts.multivariate.mewma" => "multivariate",
        "stat.doe.response-surface.analyze" => "response_surface",
        "stat.doe.mixture.analyze" => "mixture",
        "stat.doe.taguchi.analyze" => "taguchi",
        "stat.regression.binary-logistic" | "stat.regression.poisson" => "glm",
        "stat.regression.ordinal-logistic" | "stat.regression.nominal-logistic" => "category_regression",
        _ if command.starts_with("stat.quality.gage.") => "gage",
        _ if command.starts_with("stat.basic.") => "basic_tests",
        _ if command.starts_with("stat.tables.") => "tables",
        _ if command.starts_with("stat.nonparametrics.") => "nonparametrics",
        _ if command.starts_with("stat.equivalence.") => "equivalence",
        _ if command.starts_with("stat.power.") => "power",
        _ if command.starts_with("stat.resampling.") => "resampling",
        _ if command.starts_with("stat.control-charts.") => "control_charts",
        _ => return None,
    })
}

/// The modules a source names by path after `prefix` (`crate::` or `statlab_core::`), including
/// those inside braces (`statlab_core::{sum::np_sum, pymath}`).
fn named_after(source: &str, prefix: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let ident = |text: &str| text.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<String>();
    let mut rest = source;
    while let Some(at) = rest.find(prefix) {
        // `statlab_core::` inside a longer name (`my_statlab_core::`) is not a path to the crate.
        let before = rest[..at].chars().next_back();
        rest = &rest[at + prefix.len()..];
        if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        if let Some(inner) = rest.strip_prefix('{') {
            // Each item of the braces, at the top level, starts with a module (or an item of the
            // crate's root, which has no file and is dropped later).
            let mut depth = 0usize;
            let mut item = String::new();
            for c in inner.chars() {
                match c {
                    '{' => {
                        depth += 1;
                        item.push(c);
                    }
                    '}' if depth == 0 => break,
                    '}' => {
                        depth -= 1;
                        item.push(c);
                    }
                    ',' if depth == 0 => {
                        found.insert(ident(item.trim()));
                        item.clear();
                    }
                    c => item.push(c),
                }
            }
            found.insert(ident(item.trim()));
        } else {
            found.insert(ident(rest));
        }
    }
    found.remove("");
    found
}

/// Each command's files, from the workspace's root: its module first, then the engine's modules and
/// statlab-core's that it names; and every file named.
pub struct Sources {
    pub commands: BTreeMap<String, Vec<String>>,
    pub files: BTreeSet<String>,
}

pub fn sources(root: &Path) -> Result<Sources, String> {
    let engine = |module: &str| format!("crates/statlab-engine/src/{module}.rs");
    let core = |module: &str| format!("crates/statlab-core/src/{module}.rs");
    let read = |path: &str| std::fs::read_to_string(root.join(path)).map_err(|error| format!("{path}: {error}"));
    let mut commands = BTreeMap::new();
    let mut files = BTreeSet::new();
    for command in statlab_engine::COMMANDS {
        let module = module_of(command).ok_or_else(|| format!("No module for the engine's command {command}"))?;
        let path = engine(module);
        let source = read(&path)?;
        let mut list = vec![path];
        for named in named_after(&source, "crate::") {
            let file = engine(&named);
            if named != module && root.join(&file).is_file() {
                list.push(file);
            }
        }
        for named in named_after(&source, "statlab_core::") {
            let file = core(&named);
            if root.join(&file).is_file() {
                list.push(file);
            }
        }
        files.extend(list.iter().cloned());
        commands.insert((*command).to_owned(), list);
    }
    Ok(Sources { commands, files })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_modules_a_source_names() {
        let source = "use crate::descriptive::{mean, sd};\nuse statlab_core::{pymath::erfc, sum::{np_sum, fsum}, Thing};\n\
                      let x = statlab_core::scipy::ndtr(1.0); my_statlab_core::no();";
        assert_eq!(named_after(source, "crate::").into_iter().collect::<Vec<_>>(), ["descriptive"]);
        assert_eq!(named_after(source, "statlab_core::").into_iter().collect::<Vec<_>>(), ["Thing", "pymath", "scipy", "sum"]);
    }

    #[test]
    fn every_engine_command_has_its_module_and_files() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let sources = sources(root).unwrap();
        assert_eq!(sources.commands.len(), statlab_engine::COMMANDS.len());
        let resampling = &sources.commands["stat.resampling.bootstrap-one"];
        assert_eq!(resampling[0], "crates/statlab-engine/src/resampling.rs");
        assert!(resampling.contains(&"crates/statlab-core/src/numpy_random.rs".to_owned()));
        assert!(resampling.contains(&"crates/statlab-engine/src/descriptive.rs".to_owned()));
        assert_eq!(sources.commands["stat.control-charts.subgroups.xbar-r"][0], "crates/statlab-engine/src/control_charts.rs");
        assert_eq!(sources.commands["stat.power.two-t"][0], "crates/statlab-engine/src/power.rs");
        for file in &sources.files {
            assert!(root.join(file).is_file(), "{file}");
        }
    }
}
