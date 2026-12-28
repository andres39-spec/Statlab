//! StatLab's Stat and Graph analyses. Each command takes its input as JSON, in the shape of the
//! variables v1's Python script for it starts with (see the command's module), and gives back the
//! JSON that script's `result` is, so the app reads a Rust result exactly as a Python one.
//!
//! Calc › Random data and Calc › Probability distributions are the exception: v1 computes them in
//! TypeScript, so their inputs are the arguments of its functions (see `calc`).
//!
//! During R0 to R11 a command moves here from Python only when it passes its reference tests and
//! agrees with the Python engine to 12 significant digits (src/engine/differential.ts).

use std::fmt;

use serde::Serialize;
use serde::de::DeserializeOwned;

// P11: lives at accelerated stresses and on predictors, and strengths.
pub mod accelerated_life;
pub mod life_regression;
mod life_shared;
pub mod probit_analysis;

pub mod acceptance_chart;
pub mod anom;
pub mod anova;
// P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
pub mod arima;
pub mod assistant;
pub mod association;
pub mod attribute_agreement;
pub mod attribute_gage;
pub mod basic_tests;
pub mod binary_factorial;
pub mod binned_scatter;
pub mod calc;
pub mod capability;
pub mod capability_more;
pub mod category_graphs;
pub mod category_regression;
pub mod cluster;
pub mod concentration;
pub mod control_charts;
pub mod correlation_map;
pub mod correspondence;
pub mod cox;
pub mod decision_tree;
pub mod descriptive;
pub mod design_power;
pub mod dickey_fuller;
pub mod discriminant;
pub mod distribution_plot;
pub mod dominant_search;
pub mod emp;
pub mod end_count;
pub mod equal_variances;
pub mod equivalence;
pub mod factor_analysis;
pub mod factor_plots;
pub mod factorial;
pub mod fit_regression;
pub mod gage;
pub mod gage_accuracy;
pub mod gage_expanded;
pub mod gage_run;
pub mod glm;
pub mod gradient_boosting;
// P12: model comparison.
pub mod graph_builder;
pub mod graphical_summary;
pub mod graphs;
pub mod heatmap;
pub mod item_analysis;
pub mod manova;
pub mod means_tests;
pub mod measurement_agreement;
pub mod mixed_model;
pub mod mixture;
pub mod model_comparison;
// P11: nonlinear, orthogonal and partial least squares regression.
pub mod multi_vari;
pub mod multivariate;
pub mod nonlinear;
pub mod nonparametrics;
pub mod normality;
pub mod oee;
pub mod orthogonal;
pub mod partial_least_squares;
// P9: autocorrelation, partial autocorrelation and cross correlation.
pub mod correlogram;
pub mod optimizer;
pub mod parallel_plot;
pub mod pareto;
pub mod parts;
pub mod power;
pub mod pre_control;
pub mod principal_components;
pub mod probability_plot;
pub mod quality_tools;
pub mod random_forest;
pub mod rare_events;
pub mod regression;
pub mod relation_graphs;
pub mod repairable;
pub mod resampling;
pub mod response_surface;
pub mod sample_size;
pub mod screening;
pub mod smoothing;
pub mod special_charts;
pub mod split_plot;
pub mod spread_graphs;
pub mod surface_grid;
pub mod tables;
pub mod tabulated;
pub mod taguchi;
pub mod time_weighted;
pub mod tolerance_parallelogram;
pub mod tolerance_sampling;
// P9: trend analysis and decomposition.
pub mod decomposition;
pub mod trend_analysis;
pub mod vda5;
// P9: Winters' method.
pub mod wafer;
pub mod winters;
// P11: distribution analysis of life data.
pub mod life_distribution;
// P11: test plans, warranty analysis and the stability study.
pub mod stability;
pub mod test_plans;
pub mod warranty;

// P11: identifying a distribution, Johnson's transformation and automated capability.
pub mod capability_automated;
pub mod distribution_id;
pub mod johnson;

/// Why a command gave no result: its input was not of its shape, or the command does not exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineError(String);

impl EngineError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for EngineError {}

/// The commands this engine runs, by their menu id.
pub const COMMANDS: &[&str] = &[
    "calc.random",
    "calc.distributions",
    "graph.bar",
    "graph.boxplot",
    "graph.distribution",
    "graph.bubble",
    "graph.dotplot",
    "graph.histogram",
    "graph.individual-value",
    "graph.interval",
    "graph.matrix",
    "graph.pie",
    "graph.probability",
    "graph.scatterplot",
    "graph.time-series",
    "graph.3d.contour",
    "graph.3d.surface",
    "graph.3d.wireframe",
    "graph.advanced.heatmap",
    "graph.advanced.correlogram",
    // P10: advanced graphs.
    "graph.advanced.parallel",
    "graph.advanced.binned-scatterplot",
    "graph.advanced.wafer",
    "graph.builder",
    "stat.basic.descriptive",
    "stat.basic.graphical-summary",
    "stat.basic.normality",
    "stat.basic.one-z",
    "stat.basic.one-t",
    "stat.basic.two-t",
    "stat.basic.paired-t",
    "stat.basic.one-proportion",
    "stat.basic.two-proportions",
    "stat.basic.one-poisson",
    "stat.basic.two-poisson",
    "stat.basic.one-variance",
    "stat.basic.two-variances",
    "stat.basic.correlation",
    "stat.basic.covariance",
    "stat.basic.outlier",
    "stat.basic.poisson-fit",
    "stat.anova.one-way",
    "stat.anova.means",
    "stat.anova.equal-variances",
    "stat.anova.main-effects",
    "stat.anova.interaction",
    "stat.tables.tally",
    "stat.tables.cross-tabulation",
    "stat.tables.chi-square-fit",
    "stat.tables.tabulated",
    "stat.nonparametrics.sign",
    "stat.nonparametrics.wilcoxon",
    "stat.nonparametrics.mann-whitney",
    "stat.nonparametrics.kruskal-wallis",
    "stat.nonparametrics.mood-median",
    "stat.nonparametrics.friedman",
    "stat.nonparametrics.runs",
    "stat.equivalence.one-sample",
    "stat.equivalence.two-sample",
    "stat.equivalence.paired",
    "stat.equivalence.crossover",
    "stat.power.one-z",
    "stat.power.one-t",
    "stat.power.two-t",
    "stat.power.paired-t",
    "stat.power.one-proportion",
    "stat.power.two-proportions",
    "stat.power.one-variance",
    "stat.power.two-variances",
    "stat.power.one-way",
    "stat.power.estimation",
    "stat.power.tolerance-intervals",
    "stat.power.factorial",
    "stat.power.plackett-burman",
    "stat.resampling.bootstrap-one",
    "stat.resampling.bootstrap-two",
    "stat.resampling.randomization",
    "stat.control-charts.subgroups.xbar-r",
    "stat.control-charts.subgroups.xbar-s",
    "stat.control-charts.subgroups.xbar",
    "stat.control-charts.subgroups.r",
    "stat.control-charts.subgroups.s",
    "stat.control-charts.individuals.i-mr",
    "stat.control-charts.individuals.i",
    "stat.control-charts.individuals.mr",
    "stat.control-charts.attributes.p",
    "stat.control-charts.attributes.np",
    "stat.control-charts.attributes.c",
    "stat.control-charts.attributes.u",
    "stat.quality.capability.normal",
    "stat.quality.capability.summary",
    "stat.quality.capability.nonnormal",
    "stat.quality.capability.nonparametric",
    "stat.quality.capability.between-within",
    "stat.quality.capability.batch",
    "stat.quality.capability.binomial",
    "stat.quality.capability.poisson",
    "stat.quality.box-cox",
    "stat.quality.tolerance-intervals",
    "stat.quality.acceptance-sampling",
    "stat.quality.gage.vda-5",
    "stat.control-charts.acceptance",
    // P5: Pre-Control.
    "stat.dominant-cause.pre-control",
    // P5: the OEE calculator.
    "stat.quality.oee",
    // P9: trend analysis and decomposition.
    "stat.time-series.trend",
    "stat.time-series.decomposition",
    // P9: cluster observations and cluster variables.
    "stat.multivariate.cluster-observations",
    "stat.multivariate.cluster-variables",
    // P9: autocorrelation, partial autocorrelation and cross correlation.
    "stat.time-series.autocorrelation",
    "stat.time-series.partial-autocorrelation",
    "stat.time-series.cross-correlation",
    // P9: moving average, single and double exponential smoothing.
    "stat.time-series.moving-average",
    "stat.time-series.single-exponential",
    "stat.time-series.double-exponential",
    "stat.quality.cause-effect",
    "stat.quality.chunky-data",
    "stat.quality.pareto",
    "stat.quality.run-chart",
    "stat.quality.gage.crossed",
    "stat.quality.gage.nested",
    "stat.quality.gage.run-chart",
    "stat.quality.gage.linearity-bias",
    "stat.quality.gage.type-1",
    "stat.quality.gage.attribute",
    "stat.quality.gage.emp",
    "stat.quality.attribute-agreement",
    "stat.quality.multi-vari",
    "stat.quality.variability",
    "stat.dominant-cause.measurement-agreement",
    "stat.dominant-cause.tolerance-parallelogram",
    "stat.regression.fitted-line",
    "stat.regression.fit",
    "stat.anova.glm",
    "stat.regression.best-subsets",
    "stat.regression.binary-logistic",
    "stat.regression.poisson",
    // P11: ordinal and nominal logistic regression.
    "stat.regression.ordinal-logistic",
    "stat.regression.nominal-logistic",
    "stat.regression.optimizer",
    // P11: nonlinear, orthogonal and partial least squares regression.
    "stat.regression.nonlinear",
    "stat.regression.orthogonal",
    "stat.regression.pls",
    "stat.doe.factorial.analyze",
    "stat.doe.factorial.binary",
    // P11: definitive screening and split-plot designs.
    "stat.doe.screening.analyze",
    "stat.doe.factorial.analyze-split-plot",
    "stat.doe.response-surface.analyze",
    "stat.doe.mixture.analyze",
    "stat.doe.taguchi.analyze",
    "stat.control-charts.time-weighted.moving-average",
    "stat.control-charts.time-weighted.ewma",
    "stat.control-charts.time-weighted.cusum",
    "stat.control-charts.attributes.laney-p",
    "stat.control-charts.attributes.laney-u",
    "stat.control-charts.individuals.z-mr",
    "stat.control-charts.subgroups.i-mr-r-s",
    "stat.control-charts.subgroups.zone",
    "stat.control-charts.rare-events.g",
    "stat.control-charts.rare-events.t",
    "stat.control-charts.multivariate.t-squared",
    "stat.control-charts.multivariate.generalized-variance",
    "stat.control-charts.multivariate.mewma",
    // P9: principal components and item analysis.
    "stat.multivariate.principal-components",
    "stat.multivariate.item",
    // P5's dominant-cause tools.
    "stat.dominant-cause.components-search",
    "stat.dominant-cause.variables-search",
    "stat.dominant-cause.concentration",
    "stat.dominant-cause.end-count",
    "stat.dominant-cause.b-vs-c",
    "stat.dominant-cause.paired-comparisons",
    "stat.dominant-cause.product-process-search",
    // P9: Winters' method.
    "stat.time-series.winters",
    // P11: the mixed effects model and the expanded gage R&R.
    "stat.anova.mixed",
    "stat.quality.gage.expanded",
    // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
    "stat.time-series.arima",
    "stat.time-series.best-arima",
    "stat.time-series.dickey-fuller",
    "stat.reliability.cox",
    "stat.reliability.repairable",
    // P11: accelerated life testing, regression with life data and probit analysis.
    "stat.reliability.accelerated-life",
    "stat.reliability.life-regression",
    "stat.reliability.probit",
    // P11: identifying a distribution, Johnson's transformation and automated capability.
    "stat.quality.distribution-id",
    "stat.quality.johnson",
    "stat.quality.capability.automated",
    // P11: distribution analysis of life data.
    "stat.reliability.distribution",
    // P11: test plans, warranty analysis and the stability study.
    "stat.reliability.test-plans",
    "stat.reliability.warranty",
    "stat.reliability.stability",
    // P10: the Assistant's report cards.
    "assistant.msa",
    "assistant.capability",
    "assistant.graphs",
    "assistant.tests",
    "assistant.regression",
    "assistant.doe",
    "assistant.control-charts",
    // P11: MANOVA.
    "stat.anova.manova",
    // P11: factor analysis.
    "stat.multivariate.factor",
    "stat.multivariate.discriminant",
    "stat.multivariate.correspondence",
    // P12: the decision tree.
    "stat.predictive.decision-tree",
    // P12: the random forest.
    "stat.predictive.random-forest",
    // P12: gradient boosting.
    "stat.predictive.gradient-boosting",
    // P12: model comparison.
    "stat.predictive.model-comparison",
];

/// The P8 charts that are not one of R3's control charts, though their ids share its families.
const SPECIAL_CHARTS: [&str; 5] = [
    "stat.control-charts.attributes.laney-p",
    "stat.control-charts.attributes.laney-u",
    "stat.control-charts.individuals.z-mr",
    "stat.control-charts.subgroups.i-mr-r-s",
    "stat.control-charts.subgroups.zone",
];

/// Run a command on its JSON input and give back its result as JSON.
pub fn run(command: &str, input: &str) -> Result<String, EngineError> {
    match command {
        "calc.random" => run_with(input, |input| calc::random_columns(&input)),
        "calc.distributions" => run_with(input, |input| calc::probabilities(&input)),
        "graph.bar" => run_with(input, |input| category_graphs::bar_chart(&input)),
        "graph.pie" => run_with(input, |input| category_graphs::pie_chart(&input)),
        "graph.distribution" => run_with(input, |input| distribution_plot::distribution_plot(&input)),
        "graph.probability" => run_with(input, |input| probability_plot::probability_plot(&input)),
        "graph.histogram" => run_with(input, |input| graphs::histogram_graph(&input)),
        "graph.boxplot" | "graph.individual-value" => run_with(input, |input| Ok(graphs::grouped_graph(&input))),
        "graph.dotplot" => run_with(input, |input| spread_graphs::dotplot(&input)),
        "graph.interval" => run_with(input, |input| Ok(spread_graphs::interval_plot(&input))),
        "graph.bubble" => run_with(input, |input| Ok(relation_graphs::bubble_plot(&input))),
        "graph.matrix" => run_with(input, |input| Ok(relation_graphs::matrix_plot(&input))),
        "graph.scatterplot" => run_with(input, |input| Ok(relation_graphs::scatterplot(&input))),
        "graph.time-series" => run_with(input, |input| Ok(graphs::time_series_graph(&input))),
        "graph.3d.contour" | "graph.3d.surface" | "graph.3d.wireframe" => run_with(input, |input| surface_grid::surface_grid(&input)),
        "graph.builder" => run_with(input, |input| graph_builder::graph_builder(&input)),
        "graph.advanced.heatmap" => run_with(input, |input| heatmap::heatmap(&input)),
        "graph.advanced.correlogram" => run_with(input, |input| correlation_map::correlation_map(&input)),
        // P10: advanced graphs.
        "graph.advanced.parallel" => run_with(input, |input| parallel_plot::parallel_plot(&input)),
        "graph.advanced.binned-scatterplot" => run_with(input, |input| binned_scatter::binned_scatterplot(&input)),
        "graph.advanced.wafer" => run_with(input, |input| wafer::wafer_plot(&input)),
        "stat.basic.descriptive" => run_with(input, |input| Ok(descriptive::descriptive_statistics(&input))),
        "stat.basic.graphical-summary" => run_with(input, |input| graphical_summary::graphical_summary(&input)),
        "stat.basic.normality" => run_with(input, |input: normality::NormalityInput| {
            parts::in_square_range(input.values.iter().flatten())?;
            Ok(normality::normality_test(&input))
        }),
        "stat.basic.one-z" => run_with(input, |input| means_tests::one_sample(&input, true)),
        "stat.basic.one-t" => run_with(input, |input| means_tests::one_sample(&input, false)),
        "stat.basic.two-t" => run_with(input, |input| means_tests::two_sample(&input)),
        "stat.basic.paired-t" => run_with(input, |input| means_tests::paired(&input)),
        "stat.basic.one-proportion" => run_with(input, |input| basic_tests::one_proportion(&input)),
        "stat.basic.two-proportions" => run_with(input, |input| basic_tests::two_proportions(&input)),
        "stat.basic.one-poisson" => run_with(input, |input| basic_tests::one_poisson(&input)),
        "stat.basic.two-poisson" => run_with(input, |input| basic_tests::two_poisson(&input)),
        "stat.basic.one-variance" => run_with(input, |input| basic_tests::one_variance(&input)),
        "stat.basic.two-variances" => run_with(input, |input| basic_tests::two_variances(&input)),
        "stat.basic.correlation" => run_with(input, |input| association::correlation(&input)),
        "stat.basic.covariance" => run_with(input, |input| association::covariance(&input)),
        "stat.basic.outlier" => run_with(input, |input| association::outlier(&input)),
        "stat.basic.poisson-fit" => run_with(input, |input| association::poisson_fit(&input)),
        "stat.anova.one-way" => run_with(input, |input| anova::one_way(&input)),
        "stat.anova.means" => run_with(input, |input| anom::analysis_of_means(&input)),
        "stat.anova.equal-variances" => run_with(input, |input| equal_variances::equal_variances(&input)),
        "stat.anova.main-effects" => run_with(input, |input| factor_plots::factor_plots(&input, false)),
        "stat.anova.interaction" => run_with(input, |input| factor_plots::factor_plots(&input, true)),
        "stat.tables.tally" => run_with(input, |input| tables::tally(&input)),
        "stat.tables.cross-tabulation" => run_with(input, |input| tables::cross_tabulation(&input)),
        "stat.tables.chi-square-fit" => run_with(input, |input| tables::chi_square_fit(&input)),
        "stat.tables.tabulated" => run_with(input, |input| tabulated::tabulated(&input)),
        "stat.nonparametrics.sign" => run_with(input, |input| nonparametrics::sign(&input)),
        "stat.nonparametrics.wilcoxon" => run_with(input, |input| nonparametrics::wilcoxon(&input)),
        "stat.nonparametrics.mann-whitney" => run_with(input, |input| nonparametrics::mann_whitney(&input)),
        "stat.nonparametrics.kruskal-wallis" => run_with(input, |input| nonparametrics::kruskal_wallis(&input)),
        "stat.nonparametrics.mood-median" => run_with(input, |input| nonparametrics::mood_median(&input)),
        "stat.nonparametrics.friedman" => run_with(input, |input| nonparametrics::friedman(&input)),
        "stat.nonparametrics.runs" => run_with(input, |input| nonparametrics::runs(&input)),
        "stat.equivalence.one-sample" => run_with(input, |input| equivalence::one_sample(&input)),
        "stat.equivalence.two-sample" => run_with(input, |input| equivalence::two_sample(&input)),
        "stat.equivalence.paired" => run_with(input, |input| equivalence::paired(&input)),
        "stat.equivalence.crossover" => run_with(input, |input| equivalence::crossover(&input)),
        "stat.power.estimation" => run_with(input, |input| sample_size::estimation(&input)),
        "stat.power.tolerance-intervals" => run_with(input, |input| sample_size::tolerance(&input)),
        "stat.power.factorial" | "stat.power.plackett-burman" => run_with(input, |input| design_power::design_power(&input)),
        "stat.resampling.bootstrap-one" => run_with(input, |input| resampling::bootstrap_one(&input)),
        "stat.resampling.bootstrap-two" => run_with(input, |input| resampling::bootstrap_two(&input)),
        "stat.resampling.randomization" => run_with(input, |input| resampling::randomization(&input)),
        command if command.starts_with("stat.power.") && COMMANDS.contains(&command) => {
            run_with(input, |input| power::power(&command["stat.power.".len()..], &input))
        }
        command
            if command.starts_with("stat.control-charts.")
                && !command.starts_with("stat.control-charts.time-weighted.")
                && !SPECIAL_CHARTS.contains(&command)
                && !command.starts_with("stat.control-charts.rare-events.")
                && !command.starts_with("stat.control-charts.multivariate.")
                && command != "stat.control-charts.acceptance"
                && COMMANDS.contains(&command) =>
        {
            run_with(input, |input: control_charts::ControlChartInput| {
                // The chart in the input is the one the command names.
                if command.rsplit('.').next() != Some(input.chart.as_str()) {
                    return Err(EngineError::new(format!("The input is for a {} chart, not {command}.", input.chart)));
                }
                control_charts::control_charts(&input)
            })
        }
        "stat.quality.capability.nonnormal"
        | "stat.quality.capability.nonparametric"
        | "stat.quality.capability.between-within"
        | "stat.quality.capability.batch"
        | "stat.quality.capability.binomial"
        | "stat.quality.capability.poisson"
        | "stat.quality.box-cox" => run_with(input, |input: capability_more::CapabilityMoreInput| {
            // The analysis in the input is the one the command names.
            if command.rsplit('.').next() != Some(input.analysis.as_str()) {
                return Err(EngineError::new("The input's analysis is not the one this command runs."));
            }
            capability_more::capability_more(&input)
        }),
        "stat.quality.capability.normal" | "stat.quality.capability.summary" => run_with(input, |input: capability::CapabilityInput| {
            // A summary, and only a summary, has its control chart.
            if input.summary.is_some() != (command == "stat.quality.capability.summary") {
                return Err(EngineError::new(format!("The input is not what {command} takes.")));
            }
            capability::capability_analysis(&input)
        }),
        "stat.quality.tolerance-intervals" => run_with(input, |input| tolerance_sampling::tolerance(&input)),
        "stat.quality.acceptance-sampling" => run_with(input, |input| tolerance_sampling::acceptance_sampling(&input)),
        "stat.quality.gage.vda-5" => run_with(input, |input| vda5::vda5(&input)),
        "stat.quality.multi-vari" => run_with(input, |input| multi_vari::multi_vari(&input)),
        "stat.quality.variability" => run_with(input, |input| multi_vari::variability(&input)),
        "stat.dominant-cause.measurement-agreement" => run_with(input, |input| measurement_agreement::measurement_agreement(&input)),
        "stat.dominant-cause.tolerance-parallelogram" => run_with(input, |input| tolerance_parallelogram::tolerance_parallelogram(&input)),
        "stat.control-charts.acceptance" => run_with(input, |input| acceptance_chart::acceptance_chart(&input)),
        "stat.dominant-cause.pre-control" => run_with(input, |input| pre_control::pre_control(&input)),
        "stat.quality.oee" => run_with(input, |input| oee::oee(&input)),
        // P9: trend analysis and decomposition.
        "stat.time-series.trend" => run_with(input, |input| trend_analysis::trend_analysis(&input)),
        "stat.time-series.decomposition" => run_with(input, |input| decomposition::decomposition(&input)),
        // P9: cluster observations and cluster variables.
        "stat.multivariate.cluster-observations" => run_with(input, |input| cluster::cluster_observations(&input)),
        "stat.multivariate.cluster-variables" => run_with(input, |input| cluster::cluster_variables(&input)),
        // P9: autocorrelation, partial autocorrelation and cross correlation.
        "stat.time-series.autocorrelation" => run_with(input, |input| correlogram::autocorrelation(&input)),
        "stat.time-series.partial-autocorrelation" => run_with(input, |input| correlogram::partial_autocorrelation(&input)),
        "stat.time-series.cross-correlation" => run_with(input, |input| correlogram::cross_correlation(&input)),
        // P9: principal components and item analysis.
        // P11: MANOVA.
        "stat.anova.manova" => run_with(input, |input| manova::manova(&input)),
        "stat.multivariate.discriminant" => run_with(input, |input| discriminant::discriminant(&input)),
        "stat.multivariate.correspondence" => run_with(input, |input| correspondence::correspondence(&input)),
        "stat.multivariate.factor" => run_with(input, |input| factor_analysis::factor_analysis(&input)),
        // P12: the decision tree.
        "stat.predictive.decision-tree" => run_with(input, |input| decision_tree::decision_tree(&input)),
        "stat.multivariate.principal-components" => run_with(input, |input| principal_components::principal_components(&input)),
        "stat.multivariate.item" => run_with(input, |input| item_analysis::item_analysis(&input)),
        "stat.time-series.moving-average" | "stat.time-series.single-exponential" | "stat.time-series.double-exponential" => {
            run_with(input, |input: smoothing::SmoothingInput| {
                // The method in the input is the one the command names.
                let method = match command {
                    "stat.time-series.moving-average" => "moving-average",
                    "stat.time-series.single-exponential" => "single",
                    _ => "double",
                };
                if input.method != method {
                    return Err(EngineError::new("The input's method is not the one this command runs."));
                }
                smoothing::smoothing(&input)
            })
        }
        "stat.quality.cause-effect" => run_with(input, |input| Ok(quality_tools::cause_effect(&input))),
        "stat.quality.chunky-data" => run_with(input, |input| quality_tools::chunky_check(&input)),
        "stat.quality.pareto" => run_with(input, |input| Ok(pareto::pareto_chart(&input))),
        "stat.quality.run-chart" => run_with(input, |input| quality_tools::run_chart(&input)),
        "stat.quality.gage.crossed" => run_with(input, |input| gage::gage_crossed(&input)),
        "stat.quality.gage.nested" => run_with(input, |input| gage::gage_nested(&input)),
        "stat.quality.gage.run-chart" => run_with(input, |input| gage_run::gage_run_chart(&input)),
        "stat.quality.gage.linearity-bias" => run_with(input, |input| gage_accuracy::gage_linearity(&input)),
        "stat.quality.gage.type-1" => run_with(input, |input| gage_accuracy::gage_type1(&input)),
        "stat.quality.gage.attribute" => run_with(input, |input| attribute_gage::attribute_gage(&input)),
        "stat.quality.gage.emp" => run_with(input, |input| emp::emp_crossed(&input)),
        "stat.dominant-cause.end-count" => run_with(input, |input| end_count::end_count(&input)),
        "stat.dominant-cause.b-vs-c" => run_with(input, |input| end_count::b_vs_c(&input)),
        "stat.dominant-cause.paired-comparisons" | "stat.dominant-cause.product-process-search" => {
            run_with(input, |input| end_count::search(&input))
        }
        "stat.quality.attribute-agreement" => run_with(input, |input| attribute_agreement::attribute_agreement(&input)),
        "stat.regression.fitted-line" => run_with(input, |input| regression::fitted_line(&input)),
        "stat.regression.fit" => run_with(input, |input| fit_regression::fit_regression(&input)),
        "stat.anova.glm" => run_with(input, |input| fit_regression::general_linear_model(&input)),
        "stat.regression.best-subsets" => run_with(input, |input| fit_regression::best_subsets(&input)),
        "stat.regression.binary-logistic" => run_with(input, |input| glm::binary_logistic(&input)),
        "stat.regression.poisson" => run_with(input, |input| glm::poisson_regression(&input)),
        "stat.regression.ordinal-logistic" => run_with(input, |input| category_regression::ordinal_logistic(&input)),
        "stat.regression.nominal-logistic" => run_with(input, |input| category_regression::nominal_logistic(&input)),
        "stat.regression.optimizer" => run_with(input, |input| optimizer::response_optimizer(&input)),
        // P11: nonlinear, orthogonal and partial least squares regression.
        "stat.regression.nonlinear" => run_with(input, |input| nonlinear::nonlinear(&input)),
        "stat.regression.orthogonal" => run_with(input, |input| orthogonal::orthogonal(&input)),
        "stat.regression.pls" => run_with(input, |input| partial_least_squares::partial_least_squares(&input)),
        "stat.doe.factorial.analyze" => run_with(input, |input| factorial::analyze_factorial(&input)),
        "stat.doe.factorial.binary" => run_with(input, |input| binary_factorial::analyze_binary(&input)),
        "stat.doe.screening.analyze" => run_with(input, |input| screening::analyze_screening(&input)),
        "stat.doe.factorial.analyze-split-plot" => run_with(input, |input| split_plot::analyze_split_plot(&input)),
        "stat.control-charts.time-weighted.moving-average"
        | "stat.control-charts.time-weighted.ewma"
        | "stat.control-charts.time-weighted.cusum" => run_with(input, |input| time_weighted::time_weighted(&input)),
        command if SPECIAL_CHARTS.contains(&command) => run_with(input, |input: special_charts::SpecialChartInput| {
            // The chart in the input is the one the command names.
            if command.rsplit('.').next() != Some(input.chart.as_str()) {
                return Err(EngineError::new(format!("This command draws a {} chart.", command.rsplit('.').next().unwrap_or(""))));
            }
            special_charts::special_chart(&input)
        }),
        "stat.control-charts.rare-events.g" | "stat.control-charts.rare-events.t" => {
            run_with(input, |input: rare_events::RareEventInput| {
                if command.rsplit('.').next() != Some(input.chart.as_str()) {
                    return Err(EngineError::new("The input's chart is not the one this command draws."));
                }
                rare_events::rare_event_chart(&input)
            })
        }
        "stat.control-charts.multivariate.t-squared"
        | "stat.control-charts.multivariate.generalized-variance"
        | "stat.control-charts.multivariate.mewma" => run_with(input, |input: multivariate::MultivariateInput| {
            if command.rsplit('.').next() != Some(input.chart.as_str()) {
                return Err(EngineError::new("The input's chart is not the one this command draws."));
            }
            multivariate::multivariate_chart(&input)
        }),
        "stat.doe.response-surface.analyze" => run_with(input, |input| response_surface::analyze_response_surface(&input)),
        "stat.doe.mixture.analyze" => run_with(input, |input| mixture::analyze_mixture(&input)),
        "stat.doe.taguchi.analyze" => run_with(input, |input| taguchi::analyze_taguchi(&input)),
        // P5's dominant-cause tools.
        "stat.dominant-cause.components-search" | "stat.dominant-cause.variables-search" => {
            run_with(input, |input: dominant_search::SearchInput| {
                if !command.ends_with(&format!(".{}-search", input.kind)) {
                    return Err(EngineError::new("The input's search is not the one this command runs."));
                }
                dominant_search::search(&input)
            })
        }
        "stat.dominant-cause.concentration" => run_with(input, |input| concentration::concentration(&input)),
        // P9: Winters' method.
        "stat.time-series.winters" => run_with(input, |input| winters::winters(&input)),
        // P11: the mixed effects model and the expanded gage R&R.
        "stat.anova.mixed" => run_with(input, |input| mixed_model::mixed_model(&input)),
        "stat.quality.gage.expanded" => run_with(input, |input| gage_expanded::gage_expanded(&input)),
        // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
        "stat.time-series.arima" => run_with(input, |input| arima::arima(&input)),
        "stat.time-series.best-arima" => run_with(input, |input| arima::best_arima(&input)),
        "stat.time-series.dickey-fuller" => run_with(input, |input| dickey_fuller::dickey_fuller(&input)),
        "stat.reliability.cox" => run_with(input, |input| cox::cox_regression(&input)),
        "stat.reliability.repairable" => run_with(input, |input| repairable::repairable_systems(&input)),
        // P11: accelerated life testing, regression with life data and probit analysis.
        "stat.reliability.accelerated-life" => run_with(input, |input| accelerated_life::accelerated_life(&input)),
        "stat.reliability.life-regression" => run_with(input, |input| life_regression::life_regression(&input)),
        "stat.reliability.probit" => run_with(input, |input| probit_analysis::probit_analysis(&input)),
        // P11: identifying a distribution, Johnson's transformation and automated capability.
        "stat.quality.distribution-id" => run_with(input, |input| distribution_id::distribution_id(&input)),
        "stat.quality.johnson" => run_with(input, |input| johnson::johnson(&input)),
        "stat.quality.capability.automated" => run_with(input, |input| capability_automated::automated(&input)),
        // P11: distribution analysis of life data.
        "stat.reliability.distribution" => run_with(input, |input| life_distribution::life_distribution(&input)),
        // P11: test plans, warranty analysis and the stability study.
        "stat.reliability.test-plans" => run_with(input, |input| test_plans::test_plans(&input)),
        "stat.reliability.warranty" => run_with(input, |input| warranty::warranty(&input)),
        "stat.reliability.stability" => run_with(input, |input| stability::stability(&input)),
        // P12: the random forest.
        "stat.predictive.random-forest" => run_with(input, |input| random_forest::random_forest(&input)),
        // P12: gradient boosting.
        "stat.predictive.gradient-boosting" => run_with(input, |input| gradient_boosting::gradient_boosting(&input)),
        // P12: model comparison.
        "stat.predictive.model-comparison" => run_with(input, |input| model_comparison::model_comparison(&input)),
        // P10: the Assistant's report cards.
        area if area.starts_with("assistant.") && COMMANDS.contains(&area) => run_with(input, |input| assistant::report_card(area, &input)),
        _ => Err(EngineError::new(format!("The Rust engine has no command named {command}."))),
    }
}

fn run_with<I, O>(input: &str, command: impl FnOnce(I) -> Result<O, EngineError>) -> Result<String, EngineError>
where
    I: DeserializeOwned,
    O: Serialize,
{
    // A lone surrogate in a name, which JavaScript's text can hold, becomes U+FFFD rather than refusing the input.
    let input: I = serde_json::from_str(&statlab_core::json_text::without_lone_surrogates(input))
        .map_err(|error| EngineError::new(format!("The input is not what this command takes: {error}.")))?;
    let output = command(input)?;
    // Non-finite numbers become null, as v1's engine writes them (src/engine/run.ts).
    serde_json::to_string(&output).map_err(|error| EngineError::new(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_an_unknown_command() {
        assert_eq!(run("stat.basic.nothing", "{}"), Err(EngineError::new("The Rust engine has no command named stat.basic.nothing.")));
    }

    #[test]
    fn refuses_input_of_the_wrong_shape() {
        let error = run("stat.quality.pareto", r#"{"defects": 3}"#).unwrap_err();
        assert!(error.to_string().starts_with("The input is not what this command takes"), "{error}");
    }

    #[test]
    fn lists_every_command_it_runs() {
        for command in COMMANDS {
            assert!(run(command, "null").unwrap_err().to_string().starts_with("The input"), "{command}");
        }
    }
}

/// The README's example, run as a doctest.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
