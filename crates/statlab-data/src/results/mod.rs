//! The checks that a result read back from a project file has the shape its views expect, from
//! v1's `src/analyses/*Result.ts`, `descriptive.ts`, `graphicalSummary.ts` and `normality.ts`. A
//! file may come from anyone, so every field is checked; the result itself is kept as it was read.

pub mod capability;
pub mod category_graphs;
pub mod control_chart;
pub mod descriptive;
pub mod distribution;
pub mod graphical_summary;
pub mod graphs;
pub mod means_test;
pub mod normality;
pub mod quality;
pub mod relation_graphs;
pub mod spread_graphs;
pub mod test;

use crate::json::Js;

/// `ANALYSIS_IDS`: the Stat and Graph commands that run an analysis.
pub const ANALYSIS_IDS: &[&str] = &[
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
    "graph.histogram",
    "graph.boxplot",
    "graph.individual-value",
    "graph.time-series",
    "graph.probability",
    "graph.distribution",
    "graph.dotplot",
    "graph.interval",
    "graph.scatterplot",
    "graph.matrix",
    "graph.bubble",
    "graph.bar",
    "graph.pie",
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
    "stat.quality.run-chart",
    "stat.quality.pareto",
    "stat.quality.cause-effect",
    "stat.quality.chunky-data",
    "stat.quality.gage.crossed",
    "stat.quality.gage.nested",
    "stat.quality.gage.run-chart",
    "stat.quality.gage.linearity-bias",
    "stat.quality.gage.type-1",
    "stat.quality.gage.attribute",
    "stat.quality.gage.emp",
    "stat.quality.attribute-agreement",
    "stat.regression.fitted-line",
    "stat.regression.fit",
    "stat.anova.glm",
    // P11: MANOVA.
    "stat.anova.manova",
    "stat.regression.best-subsets",
    "stat.regression.binary-logistic",
    "stat.regression.ordinal-logistic",
    "stat.regression.nominal-logistic",
    "stat.regression.poisson",
    "stat.regression.optimizer",
    // P11: nonlinear, orthogonal and partial least squares regression.
    "stat.regression.nonlinear",
    "stat.regression.orthogonal",
    "stat.regression.pls",
    "stat.doe.factorial.analyze",
    "stat.doe.factorial.binary",
    "stat.doe.screening.analyze",
    "stat.doe.factorial.analyze-split-plot",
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
    "stat.doe.response-surface.analyze",
    "stat.doe.mixture.analyze",
    "stat.doe.taguchi.analyze",
    "graph.3d.contour",
    "graph.3d.surface",
    "graph.3d.wireframe",
    "graph.advanced.heatmap",
    "graph.advanced.correlogram",
    // P10: the parallel coordinates, binned scatter and wafer plots.
    "graph.advanced.parallel",
    "graph.advanced.binned-scatterplot",
    "graph.advanced.wafer",
    "graph.builder",
    "stat.quality.capability.normal",
    "stat.quality.capability.summary",
    "stat.quality.capability.nonnormal",
    "stat.quality.capability.nonparametric",
    "stat.quality.capability.between-within",
    "stat.quality.capability.batch",
    "stat.quality.capability.binomial",
    "stat.quality.capability.poisson",
    "stat.quality.box-cox",
    // P11: distribution identification, the Johnson transformation and automated capability.
    "stat.quality.distribution-id",
    "stat.quality.johnson",
    "stat.quality.capability.automated",
    "stat.quality.tolerance-intervals",
    "stat.quality.acceptance-sampling",
    "stat.quality.gage.vda-5",
    "stat.control-charts.acceptance",
    "stat.quality.multi-vari",
    "stat.quality.variability",
    "stat.dominant-cause.measurement-agreement",
    "stat.dominant-cause.tolerance-parallelogram",
    // P5's dominant-cause tools.
    "stat.dominant-cause.components-search",
    "stat.dominant-cause.variables-search",
    "stat.dominant-cause.concentration",
    // P5: Pre-Control.
    "stat.dominant-cause.pre-control",
    // P5: the OEE calculator.
    "stat.quality.oee",
    // P9: cluster observations and cluster variables.
    "stat.multivariate.cluster-observations",
    "stat.multivariate.cluster-variables",
    // P9: principal components and item analysis.
    "stat.multivariate.principal-components",
    // P11: correspondence analysis.
    "stat.multivariate.correspondence",
    // P12: the decision tree.
    "stat.predictive.decision-tree",
    // P11: discriminant analysis.
    "stat.multivariate.discriminant",
    // P12: the random forest.
    "stat.predictive.random-forest",
    // P12: gradient boosting.
    "stat.predictive.gradient-boosting",
    // P12: model comparison.
    "stat.predictive.model-comparison",
    // P11: factor analysis.
    "stat.multivariate.factor",
    "stat.multivariate.item",
    "stat.dominant-cause.end-count",
    "stat.dominant-cause.b-vs-c",
    "stat.dominant-cause.paired-comparisons",
    "stat.dominant-cause.product-process-search",
    // P9: trend analysis and decomposition.
    "stat.time-series.trend",
    "stat.time-series.decomposition",
    // P9: the correlograms.
    "stat.time-series.autocorrelation",
    "stat.time-series.partial-autocorrelation",
    "stat.time-series.cross-correlation",
    // P9: moving average, single and double exponential smoothing.
    "stat.time-series.moving-average",
    "stat.time-series.single-exponential",
    "stat.time-series.double-exponential",
    // P9: Winters' method.
    "stat.time-series.winters",
    // P11: the mixed effects model and the expanded gage R&R.
    "stat.anova.mixed",
    "stat.quality.gage.expanded",
    // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
    "stat.time-series.arima",
    "stat.time-series.best-arima",
    "stat.time-series.dickey-fuller",
    // P11: Cox regression and repairable systems.
    "stat.reliability.cox",
    "stat.reliability.repairable",
    // P11: the distribution analysis of life data.
    "stat.reliability.distribution",
    // P11: accelerated life testing, regression with life data and probit analysis.
    "stat.reliability.accelerated-life",
    "stat.reliability.life-regression",
    "stat.reliability.probit",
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
];

/// `isAnalysisId`.
pub fn is_analysis_id(value: Option<&Js>) -> bool {
    crate::json::is_one_of(value, ANALYSIS_IDS)
}

/// `isAnalysisResult`: whether a value read from a project file is a complete result of any analysis.
pub fn is_analysis_result(value: Option<&Js>) -> bool {
    descriptive::is_descriptive_result(value)
        || graphical_summary::is_graphical_summary_result(value)
        || normality::is_normality_result(value)
        || means_test::is_means_test_result(value)
        || test::is_test_result(value)
        || graphs::is_histogram_result(value)
        || graphs::is_grouped_result(value)
        || graphs::is_time_series_result(value)
        || control_chart::is_control_chart_result(value)
        || capability::is_capability_result(value)
        || quality::is_run_chart_result(value)
        || quality::is_pareto_result(value)
        || quality::is_cause_effect_result(value)
        || quality::is_chunky_result(value)
        || distribution::is_probability_plot_result(value)
        || distribution::is_distribution_plot_result(value)
        || spread_graphs::is_dotplot_result(value)
        || spread_graphs::is_interval_plot_result(value)
        || relation_graphs::is_scatterplot_result(value)
        || relation_graphs::is_matrix_plot_result(value)
        || relation_graphs::is_bubble_plot_result(value)
        || category_graphs::is_bar_chart_result(value)
        || category_graphs::is_pie_chart_result(value)
}
