//! v1's `commands.ts`, its build half: every Stat and Graph analysis as a command, from its id and
//! settings (columns by index, as a dialog fills them in) to its run: the Python script (Show code),
//! the Rust engine's command and input, the file name for "Download .py", and what it needs to run
//! again (`source`). The settings' shapes and the dialogs' rules are `statlab_data::settings`'s.

use serde_json::{Value, json};
use statlab_data::json::{Js, from_serde, to_serde};
use statlab_data::regional::Regional;
use statlab_data::settings::{Reading, read_settings, write_settings};
use statlab_data::source::data_fingerprint;
use statlab_data::worksheet::Worksheet;

use super::acceptance_chart::{AcceptanceChartSettings, acceptance_chart_script};
use super::anom::{AnomSettings, anom_script};
use super::anova::{AnovaSettings, anova_script};
use super::association::{AssociationSettings, association_script};
use super::attribute_agreement::{AttributeAgreementSettings, attribute_agreement_script};
use super::attribute_gage::{AttributeGageSettings, attribute_gage_script};
use super::basic_tests::{BasicSettings, basic_test_script};
use super::best_subsets::{BestSubsetsSettings, best_subsets_script};
use super::binary_factorial::{BinaryFactorialSettings, binary_factorial_script};
use super::capability::{CapabilitySettings, Confidence, capability_script};
use super::capability_more::{CapabilityMoreSettings, capability_more_script};
// P11: distribution identification, the Johnson transformation and automated capability.
use super::capability_automated::{AutomatedSettings, automated_script};
use super::category_graphs::{BarChartSettings, PieChartSettings, bar_chart_script, pie_chart_script};
use super::category_regression::{CategorySettings, category_regression_script};
use super::cause_effect::{CauseEffectBranchSetting, CauseEffectSettings, cause_effect_script};
use super::chunky::{ChunkySettings, chunky_script};
use super::concentration::{ConcentrationSettings, concentration_script};
use super::control_charts::{ControlChartSettings, Historical, control_chart_script, family_of};
use super::control_data::SubgroupSpec;
use super::descriptive::descriptive_script;
use super::design_power::{DesignPowerSettings, design_power_script};
use super::distribution_id::{DistributionIdSettings, JohnsonSettings, distribution_id_script, johnson_script};
use super::distribution_plot::{DistributionPlotSettings, distribution_plot_script};
use super::dominant_search::{SearchSettings, search_script};
use super::emp::{EmpSettings, emp_script};
use super::end_count::{
    BVsCSettings, EndCountSettings, SearchSettings as PairedSearchSettings, b_vs_c_script, end_count_script,
    search_script as paired_search_script,
};
use super::equal_variances::{EqualVariancesSettings, equal_variances_script};
use super::equivalence::{EquivalenceSettings, equivalence_script};
use super::factor_plots::{FactorPlotSettings, factor_plots_script};
use super::factorial::{FactorialSettings, factorial_script};
use super::fit_regression::{ControlSettings, FitRegressionSettings, fit_regression_script};
use super::gage::{GageSettings, gage_script};
use super::gage_accuracy::{LinearitySettings, Type1Settings, linearity_script, type1_script};
use super::gage_run::{GageRunSettings, gage_run_script};
use super::glm::{GlmSettings, glm_script};
use super::graphical_summary::graphical_summary_script;
use super::graphs::{grouped_script, grouped_series, histogram_script, time_series_script};
use super::means_tests::{MeansSettings, Stacked, means_test_script};
use super::measurement_agreement::{AgreementSettings, agreement_script};
use super::mixture::{MixtureModel, MixtureSettings, mixture_script};
use super::multi_vari::{VariationSettings, variation_script};
use super::multivariate::{MultivariateSettings, multivariate_script};
use super::nonparametrics::{NonparametricSettings, nonparametric_script};
use super::normality::normality_script;
use super::oee::{OeeNumbers, OeeSettings, oee_script};
use super::screening::{ScreeningSettings, screening_script};
use super::split_plot::{SplitPlotSettings, split_plot_script};
// P9: trend analysis and decomposition.
use super::decomposition::{DecompositionSettings, decomposition_script};
// P9: cluster observations and cluster variables.
use super::cluster::{ClusterSettings, cluster_script};
// P10: the heatmap, the correlogram and tabulated statistics.
use super::correlation_map::{CorrelationMapSettings, correlation_map_script};
use super::graph_builder::{Filter, GraphBuilderSettings, graph_builder_script};
use super::heatmap::{HeatmapSettings, heatmap_script};
// P10: the parallel coordinates, binned scatter and wafer plots.
use super::binned_scatter::{BinnedSettings, binned_scatter_script};
use super::nonlinear::{CurveParameter, NonlinearSettings, nonlinear_script};
use super::optimizer::{OptimizerGoal, OptimizerSettings, optimizer_script};
use super::orthogonal::{OrthogonalSettings, orthogonal_script};
use super::parallel_plot::{ParallelSettings, parallel_plot_script};
use super::pareto::{ParetoSettings, pareto_script};
use super::partial_least_squares::{PlsSettings, pls_script};
use super::power::{PowerSettings, power_script};
use super::pre_control::{PreControlSettings, pre_control_script};
use super::tabulated::{TabulatedSettings, tabulated_script};
use super::wafer::{WaferSettings, wafer_script};
// P9: the correlograms.
use super::correlogram::{CorrelogramSettings, CrossCorrelationSettings, correlogram_script, cross_correlation_script};
// P9: principal components and item analysis.
use super::item_analysis::{ItemAnalysisSettings, item_analysis_script};
// P11: MANOVA and the multivariate methods.
use super::correspondence::{CorrespondenceSettings, correspondence_script};
use super::decision_tree::{DecisionTreeSettings, decision_tree_script};
use super::discriminant::{DiscriminantSettings, discriminant_script};
// P12: gradient boosting.
use super::factor_analysis::{FactorSettings, factor_script};
use super::gradient_boosting::{BoostingSettings, gradient_boosting_script};
use super::manova::{ManovaSettings, manova_script};
use super::model_comparison::{ComparisonSettings, model_comparison_script};
use super::principal_components::{PrincipalComponentsSettings, principal_components_script};
use super::probability_plot::probability_plot_script;
use super::random_forest::{RandomForestSettings, random_forest_script};
use super::rare_events::{RareEventSettings, rare_event_script};
use super::readers::{finished_status, read};
use super::regression::{FittedLineSettings, fitted_line_script};
use super::relation_graphs::{BubbleSettings, MatrixSettings, ScatterSettings, bubble_script, matrix_script, scatter_script};
use super::resampling::{ResamplingSettings, resampling_script};
use super::response_surface::{SurfaceModel, SurfaceSettings, response_surface_script};
use super::run_chart::{RunChartSettings, run_chart_script};
use super::sample_size::{EstimationSettings, ToleranceSettings, estimation_script, tolerance_script};
use super::smoothing::{SmoothingSettings, smoothing_script};
use super::special_charts::{SpecialChartSettings, special_chart_script};
use super::spread_graphs::{IntervalSettings, dotplot_script, interval_script};
use super::surface_grid::{SurfacePlotKind, SurfacePlotSettings, surface_plot_script};
use super::tables::{CrossSettings, FitSettings, TallySettings, cross_script, fit_script, tally_script};
use super::taguchi::{TaguchiSettings, taguchi_script};
use super::time_weighted::{TimeWeightedSettings, time_weighted_script};
use super::tolerance_parallelogram::{ParallelogramSettings, parallelogram_script};
use super::tolerance_sampling::{AcceptanceSettings, ToleranceIntervalSettings, acceptance_script, tolerance_interval_script};
use super::trend_analysis::{TrendSettings, trend_script};
use super::vda5::{Vda5Component, Vda5Settings, vda5_script};
// P9: Winters' method.
use super::winters::{WintersSettings, winters_script};
// P11: the mixed effects model and the expanded gage R&R.
use super::gage_expanded::{ExpandedSettings, expanded_script};
use super::mixed_model::{MixedSettings, mixed_script};
// P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
use super::arima::{ArimaSettings, BestArimaSettings, arima_script, best_arima_script};
use super::dickey_fuller::{DickeyFullerSettings, dickey_fuller_script};
// P11: Cox regression and repairable systems.
use super::cox::{CoxSettings, cox_script};
use super::repairable::{RepairableSettings, repairable_script};
// P11: the distribution analysis of life data.
use super::life_distribution::{LifeDistributionSettings, life_distribution_script};
// P11: accelerated life testing, regression with life data and probit analysis.
use super::accelerated_life::{AltSettings, AltStress, accelerated_life_script};
use super::life_regression::{LifeRegressionSettings, life_regression_script};
use super::life_stress::LifeColumns;
use super::probit_analysis::{ProbitSettings, probit_script};
// P11: test plans, warranty analysis and the stability study.
use super::stability::{StabilitySettings, stability_script};
use super::test_plans::{TestPlanSettings, test_plans_script};
use super::warranty::{WarrantySettings, warranty_script};
use super::{Built, Natural, PythonScript};

/// Every analysis by its menu id, with its file name for "Download .py", in v1's order.
pub const ANALYSES: &[(&str, &str)] = &[
    ("stat.basic.descriptive", "descriptive_statistics.py"),
    ("stat.basic.graphical-summary", "graphical_summary.py"),
    ("stat.basic.normality", "normality_test.py"),
    ("stat.basic.one-z", "one_sample_z.py"),
    ("stat.basic.one-t", "one_sample_t.py"),
    ("stat.basic.two-t", "two_sample_t.py"),
    ("stat.basic.paired-t", "paired_t.py"),
    ("stat.basic.one-proportion", "one_proportion.py"),
    ("stat.basic.two-proportions", "two_proportions.py"),
    ("stat.basic.one-poisson", "one_sample_poisson_rate.py"),
    ("stat.basic.two-poisson", "two_sample_poisson_rate.py"),
    ("stat.basic.one-variance", "one_variance.py"),
    ("stat.basic.two-variances", "two_variances.py"),
    ("stat.basic.correlation", "correlation.py"),
    ("stat.basic.covariance", "covariance.py"),
    ("stat.basic.outlier", "outlier_test.py"),
    ("stat.basic.poisson-fit", "poisson_goodness_of_fit.py"),
    ("stat.anova.one-way", "one_way_anova.py"),
    ("stat.anova.means", "analysis_of_means.py"),
    ("stat.anova.equal-variances", "test_for_equal_variances.py"),
    ("stat.anova.main-effects", "main_effects_plot.py"),
    ("stat.anova.interaction", "interaction_plot.py"),
    ("stat.tables.tally", "tally.py"),
    ("stat.tables.cross-tabulation", "cross_tabulation.py"),
    ("stat.tables.chi-square-fit", "chi_square_goodness_of_fit.py"),
    ("stat.tables.tabulated", "tabulated_statistics.py"),
    ("stat.nonparametrics.sign", "sign_test.py"),
    ("stat.nonparametrics.wilcoxon", "wilcoxon_test.py"),
    ("stat.nonparametrics.mann-whitney", "mann_whitney_test.py"),
    ("stat.nonparametrics.kruskal-wallis", "kruskal_wallis_test.py"),
    ("stat.nonparametrics.mood-median", "moods_median_test.py"),
    ("stat.nonparametrics.friedman", "friedman_test.py"),
    ("stat.nonparametrics.runs", "runs_test.py"),
    ("stat.equivalence.one-sample", "equivalence_one_sample.py"),
    ("stat.equivalence.two-sample", "equivalence_two_sample.py"),
    ("stat.equivalence.paired", "equivalence_paired.py"),
    ("stat.equivalence.crossover", "equivalence_crossover.py"),
    ("stat.power.one-z", "power_one_z.py"),
    ("stat.power.one-t", "power_one_t.py"),
    ("stat.power.two-t", "power_two_t.py"),
    ("stat.power.paired-t", "power_paired_t.py"),
    ("stat.power.one-proportion", "power_one_proportion.py"),
    ("stat.power.two-proportions", "power_two_proportions.py"),
    ("stat.power.one-variance", "power_one_variance.py"),
    ("stat.power.two-variances", "power_two_variances.py"),
    ("stat.power.one-way", "power_one_way.py"),
    ("stat.power.estimation", "sample_size_estimation.py"),
    ("stat.power.tolerance-intervals", "sample_size_tolerance.py"),
    ("stat.power.factorial", "power_factorial_design.py"),
    ("stat.power.plackett-burman", "power_plackett_burman_design.py"),
    ("stat.resampling.bootstrap-one", "bootstrap_one_sample.py"),
    ("stat.resampling.bootstrap-two", "bootstrap_two_samples.py"),
    ("stat.resampling.randomization", "randomization_test.py"),
    ("graph.histogram", "histogram.py"),
    ("graph.boxplot", "boxplot.py"),
    ("graph.individual-value", "individual_value_plot.py"),
    ("graph.time-series", "time_series_plot.py"),
    ("graph.probability", "probability_plot.py"),
    ("graph.distribution", "distribution_plot.py"),
    ("graph.dotplot", "dotplot.py"),
    ("graph.interval", "interval_plot.py"),
    ("graph.scatterplot", "scatterplot.py"),
    ("graph.matrix", "matrix_plot.py"),
    ("graph.bubble", "bubble_plot.py"),
    ("graph.bar", "bar_chart.py"),
    ("graph.pie", "pie_chart.py"),
    ("graph.3d.contour", "contour_plot.py"),
    ("graph.3d.surface", "surface_plot.py"),
    ("graph.3d.wireframe", "wireframe_plot.py"),
    ("graph.advanced.heatmap", "heatmap.py"),
    ("graph.builder", "graph_builder.py"),
    ("graph.advanced.correlogram", "correlogram.py"),
    // P10: the parallel coordinates, binned scatter and wafer plots.
    ("graph.advanced.parallel", "parallel_coordinates_plot.py"),
    ("graph.advanced.binned-scatterplot", "binned_scatterplot.py"),
    ("graph.advanced.wafer", "wafer_plot.py"),
    ("stat.control-charts.subgroups.xbar-r", "xbar_r_chart.py"),
    ("stat.control-charts.subgroups.xbar-s", "xbar_s_chart.py"),
    ("stat.control-charts.subgroups.xbar", "xbar_chart.py"),
    ("stat.control-charts.subgroups.r", "r_chart.py"),
    ("stat.control-charts.subgroups.s", "s_chart.py"),
    ("stat.control-charts.individuals.i-mr", "i_mr_chart.py"),
    ("stat.control-charts.individuals.i", "individuals_chart.py"),
    ("stat.control-charts.individuals.mr", "moving_range_chart.py"),
    ("stat.control-charts.attributes.p", "p_chart.py"),
    ("stat.control-charts.attributes.np", "np_chart.py"),
    ("stat.control-charts.attributes.c", "c_chart.py"),
    ("stat.control-charts.attributes.u", "u_chart.py"),
    ("stat.quality.run-chart", "run_chart.py"),
    ("stat.quality.pareto", "pareto_chart.py"),
    ("stat.quality.cause-effect", "cause_and_effect.py"),
    ("stat.quality.chunky-data", "chunky_data_check.py"),
    ("stat.quality.gage.crossed", "gage_rr_crossed.py"),
    ("stat.quality.gage.nested", "gage_rr_nested.py"),
    ("stat.quality.gage.run-chart", "gage_run_chart.py"),
    ("stat.quality.gage.linearity-bias", "gage_linearity_bias.py"),
    ("stat.quality.gage.type-1", "gage_type_one.py"),
    ("stat.quality.gage.attribute", "attribute_gage_study.py"),
    ("stat.quality.gage.emp", "emp_crossed.py"),
    ("stat.quality.attribute-agreement", "attribute_agreement_analysis.py"),
    ("stat.regression.fitted-line", "fitted_line_plot.py"),
    ("stat.regression.fit", "fit_regression.py"),
    ("stat.anova.glm", "general_linear_model.py"),
    // P11: MANOVA.
    ("stat.anova.manova", "manova.py"),
    ("stat.regression.best-subsets", "best_subsets.py"),
    ("stat.regression.binary-logistic", "binary_logistic_regression.py"),
    ("stat.regression.poisson", "poisson_regression.py"),
    ("stat.regression.ordinal-logistic", "ordinal_logistic_regression.py"),
    ("stat.regression.nominal-logistic", "nominal_logistic_regression.py"),
    ("stat.regression.optimizer", "response_optimizer.py"),
    // P11: nonlinear, orthogonal and partial least squares regression.
    ("stat.regression.nonlinear", "nonlinear_regression.py"),
    ("stat.regression.orthogonal", "orthogonal_regression.py"),
    ("stat.regression.pls", "partial_least_squares.py"),
    ("stat.doe.factorial.analyze", "analyze_factorial_design.py"),
    ("stat.doe.factorial.binary", "analyze_binary_response.py"),
    ("stat.doe.screening.analyze", "analyze_screening_design.py"),
    ("stat.doe.factorial.analyze-split-plot", "analyze_split_plot_design.py"),
    ("stat.doe.response-surface.analyze", "analyze_response_surface_design.py"),
    ("stat.doe.mixture.analyze", "analyze_mixture_design.py"),
    ("stat.doe.taguchi.analyze", "analyze_taguchi_design.py"),
    ("stat.control-charts.time-weighted.moving-average", "moving_average_chart.py"),
    ("stat.control-charts.time-weighted.ewma", "ewma_chart.py"),
    ("stat.control-charts.time-weighted.cusum", "cusum_chart.py"),
    ("stat.control-charts.attributes.laney-p", "laney_p_chart.py"),
    ("stat.control-charts.attributes.laney-u", "laney_u_chart.py"),
    ("stat.control-charts.individuals.z-mr", "z_mr_chart.py"),
    ("stat.control-charts.subgroups.i-mr-r-s", "i_mr_r_s_chart.py"),
    ("stat.control-charts.subgroups.zone", "zone_chart.py"),
    ("stat.control-charts.rare-events.g", "g_chart.py"),
    ("stat.control-charts.rare-events.t", "t_chart.py"),
    ("stat.control-charts.multivariate.t-squared", "t_squared_chart.py"),
    ("stat.control-charts.multivariate.generalized-variance", "generalized_variance_chart.py"),
    ("stat.control-charts.multivariate.mewma", "mewma_chart.py"),
    ("stat.quality.capability.normal", "capability_analysis.py"),
    ("stat.quality.capability.summary", "capability_summary.py"),
    ("stat.quality.capability.nonnormal", "nonnormal_capability.py"),
    // P11: distribution identification, the Johnson transformation and automated capability.
    ("stat.quality.distribution-id", "distribution_identification.py"),
    ("stat.quality.johnson", "johnson_transformation.py"),
    ("stat.quality.capability.automated", "automated_capability.py"),
    ("stat.quality.capability.nonparametric", "nonparametric_capability.py"),
    ("stat.quality.capability.between-within", "between_within_capability.py"),
    ("stat.quality.capability.batch", "batch_capability.py"),
    ("stat.quality.capability.binomial", "binomial_capability.py"),
    ("stat.quality.capability.poisson", "poisson_capability.py"),
    ("stat.quality.box-cox", "box_cox.py"),
    ("stat.quality.tolerance-intervals", "tolerance_intervals.py"),
    ("stat.quality.acceptance-sampling", "acceptance_sampling.py"),
    ("stat.quality.gage.vda-5", "vda_study.py"),
    ("stat.control-charts.acceptance", "acceptance_control_chart.py"),
    ("stat.quality.multi-vari", "multi_vari_chart.py"),
    ("stat.quality.variability", "variability_chart.py"),
    ("stat.dominant-cause.measurement-agreement", "measurement_agreement_plot.py"),
    ("stat.dominant-cause.tolerance-parallelogram", "realistic_tolerance_parallelogram.py"),
    // P5's dominant-cause tools.
    ("stat.dominant-cause.components-search", "components_search.py"),
    ("stat.dominant-cause.variables-search", "variables_search.py"),
    ("stat.dominant-cause.concentration", "concentration_chart.py"),
    ("stat.dominant-cause.pre-control", "pre_control.py"),
    ("stat.quality.oee", "oee_calculator.py"),
    // P9: cluster observations and cluster variables.
    ("stat.multivariate.cluster-observations", "cluster_observations.py"),
    ("stat.multivariate.cluster-variables", "cluster_variables.py"),
    // P9: the correlograms.
    ("stat.time-series.autocorrelation", "autocorrelation.py"),
    ("stat.time-series.partial-autocorrelation", "partial_autocorrelation.py"),
    ("stat.time-series.cross-correlation", "cross_correlation.py"),
    // P11: correspondence analysis.
    ("stat.multivariate.correspondence", "correspondence.py"),
    // P12: the decision tree.
    ("stat.predictive.decision-tree", "decision_tree.py"),
    // P11: discriminant analysis.
    ("stat.multivariate.discriminant", "discriminant.py"),
    // P12: the random forest.
    ("stat.predictive.random-forest", "random_forest.py"),
    // P12: gradient boosting.
    ("stat.predictive.gradient-boosting", "gradient_boosting.py"),
    // P12: model comparison.
    ("stat.predictive.model-comparison", "model_comparison.py"),
    // P11: factor analysis.
    ("stat.multivariate.factor", "factor_analysis.py"),
    // P9: principal components and item analysis.
    ("stat.multivariate.principal-components", "principal_components.py"),
    ("stat.multivariate.item", "item_analysis.py"),
    ("stat.dominant-cause.end-count", "end_count_test.py"),
    ("stat.dominant-cause.b-vs-c", "b_vs_c_test.py"),
    ("stat.dominant-cause.paired-comparisons", "paired_comparisons.py"),
    ("stat.dominant-cause.product-process-search", "product_process_search.py"),
    // P9: trend analysis and decomposition.
    ("stat.time-series.trend", "trend_analysis.py"),
    ("stat.time-series.decomposition", "decomposition.py"),
    // P9's moving average, single and double exponential smoothing.
    ("stat.time-series.moving-average", "moving_average.py"),
    ("stat.time-series.single-exponential", "single_exponential_smoothing.py"),
    ("stat.time-series.double-exponential", "double_exponential_smoothing.py"),
    // P9: Winters' method.
    ("stat.time-series.winters", "winters_method.py"),
    // P11: the mixed effects model and the expanded gage R&R.
    ("stat.anova.mixed", "mixed_effects_model.py"),
    ("stat.quality.gage.expanded", "gage_rr_expanded.py"),
    // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
    ("stat.time-series.arima", "arima.py"),
    ("stat.time-series.best-arima", "best_arima.py"),
    ("stat.time-series.dickey-fuller", "dickey_fuller.py"),
    // P11: Cox regression and repairable systems.
    ("stat.reliability.cox", "cox_regression.py"),
    ("stat.reliability.repairable", "repairable_systems.py"),
    // P11: the distribution analysis of life data.
    ("stat.reliability.distribution", "life_distribution_analysis.py"),
    // P11: accelerated life testing, regression with life data and probit analysis.
    ("stat.reliability.accelerated-life", "accelerated_life_testing.py"),
    ("stat.reliability.life-regression", "regression_with_life_data.py"),
    ("stat.reliability.probit", "probit_analysis.py"),
    // P11: test plans, warranty analysis and the stability study.
    ("stat.reliability.test-plans", "test_plan.py"),
    ("stat.reliability.warranty", "warranty_analysis.py"),
    ("stat.reliability.stability", "stability_study.py"),
    // P10: the Assistant's report cards.
    ("assistant.msa", "report_card_measurement.py"),
    ("assistant.capability", "report_card_capability.py"),
    ("assistant.graphs", "report_card_graph.py"),
    ("assistant.tests", "report_card_comparison.py"),
    ("assistant.regression", "report_card_regression.py"),
    ("assistant.doe", "report_card_experiment.py"),
    ("assistant.control-charts", "report_card_control_chart.py"),
];

// ---- Settings as the builders take them ----

fn field<'a>(s: &'a Value, key: &str) -> Result<&'a Value, String> {
    s.get(key).ok_or_else(|| format!("The settings lack {key}."))
}

fn number(s: &Value, key: &str) -> Result<f64, String> {
    field(s, key)?.as_f64().ok_or_else(|| format!("The settings' {key} is not a number."))
}

/// A designed experiment's levels: each factor's [low, high] or null, an empty list when not given.
fn design_levels(s: &Value) -> Result<Vec<Option<[f64; 2]>>, String> {
    match s.get("levels") {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(levels)) => levels
            .iter()
            .map(|pair| match pair {
                Value::Null => Ok(None),
                Value::Array(pair) if pair.len() == 2 => match (pair[0].as_f64(), pair[1].as_f64()) {
                    (Some(low), Some(high)) => Ok(Some([low, high])),
                    _ => Err("The settings' levels are not numbers.".to_owned()),
                },
                _ => Err("The settings' levels are not pairs of numbers.".to_owned()),
            })
            .collect(),
        Some(_) => Err("The settings' levels are not a list.".to_owned()),
    }
}

fn nullable(s: &Value, key: &str) -> Result<Option<f64>, String> {
    match field(s, key)? {
        Value::Null => Ok(None),
        value => value.as_f64().map(Some).ok_or_else(|| format!("The settings' {key} is not a number.")),
    }
}

fn flag(s: &Value, key: &str) -> Result<bool, String> {
    field(s, key)?.as_bool().ok_or_else(|| format!("The settings' {key} is not true or false."))
}

fn text(s: &Value, key: &str) -> Result<String, String> {
    field(s, key)?.as_str().map(str::to_owned).ok_or_else(|| format!("The settings' {key} is not text."))
}

/// Text or none (null).
fn optional_text(s: &Value, key: &str) -> Result<Option<String>, String> {
    match field(s, key)? {
        Value::Null => Ok(None),
        _ => text(s, key).map(Some),
    }
}

/// Text, none, or not there at all, as in settings saved before a command had it.
fn later_text(s: &Value, key: &str) -> Result<Option<String>, String> {
    if s.get(key).is_none() { Ok(None) } else { optional_text(s, key) }
}

fn as_index(value: &Value, key: &str) -> Result<usize, String> {
    match value.as_f64() {
        Some(x) if x >= 0.0 && x.fract() == 0.0 && x < 1e15 => Ok(x as usize),
        _ => Err(format!("The settings' {key} is not a column.")),
    }
}

/// A list of texts (P11's order of the categories).
fn texts(s: &Value, key: &str) -> Result<Vec<String>, String> {
    field(s, key)?
        .as_array()
        .ok_or_else(|| format!("The settings' {key} is not a list."))?
        .iter()
        .map(|value| value.as_str().map(str::to_owned).ok_or_else(|| format!("The settings' {key} holds something other than text.")))
        .collect()
}

/// A whole number of 0 or more, or none (P11's ARIMA).
fn optional_count(s: &Value, key: &str) -> Result<Option<usize>, String> {
    if field(s, key)?.is_null() { Ok(None) } else { count(s, key).map(Some) }
}

/// A whole number of 0 or more (P9's Winters' method).
fn count(s: &Value, key: &str) -> Result<usize, String> {
    match field(s, key)?.as_f64() {
        Some(x) if x >= 0.0 && x.fract() == 0.0 && x < 1e15 => Ok(x as usize),
        _ => Err(format!("The settings' {key} is not a whole number.")),
    }
}

/// A column, by its index.
fn column(s: &Value, key: &str) -> Result<usize, String> {
    as_index(field(s, key)?, key)
}

/// A column or none (-1).
fn optional_column(s: &Value, key: &str) -> Result<Option<usize>, String> {
    let value = field(s, key)?;
    if value.as_f64().is_some_and(|x| x < 0.0) { Ok(None) } else { as_index(value, key).map(Some) }
}

fn columns(s: &Value, key: &str) -> Result<Vec<usize>, String> {
    field(s, key)?
        .as_array()
        .ok_or_else(|| format!("The settings' {key} is not a list."))?
        .iter()
        .map(|value| as_index(value, key))
        .collect()
}

fn numbers(s: &Value, key: &str) -> Result<Vec<f64>, String> {
    field(s, key)?
        .as_array()
        .ok_or_else(|| format!("The settings' {key} is not a list."))?
        .iter()
        .map(|value| value.as_f64().ok_or_else(|| format!("The settings' {key} holds something other than numbers.")))
        .collect()
}

/// Where the lives of a reliability command are (P11).
fn life_columns(s: &Value) -> Result<LifeColumns, String> {
    Ok(LifeColumns {
        times: column(s, "times")?,
        ends: optional_column(s, "ends")?,
        status: optional_column(s, "status")?,
        failed: optional_text(s, "failed")?,
        frequency: optional_column(s, "frequency")?,
    })
}

fn nullable_numbers(s: &Value, key: &str) -> Result<Vec<Option<f64>>, String> {
    field(s, key)?
        .as_array()
        .ok_or_else(|| format!("The settings' {key} is not a list."))?
        .iter()
        .map(|value| {
            if value.is_null() {
                Ok(None)
            } else {
                value.as_f64().map(Some).ok_or_else(|| format!("The settings' {key} holds something other than numbers."))
            }
        })
        .collect()
}

fn subgroup(s: &Value) -> Result<SubgroupSpec, String> {
    let spec = field(s, "subgroup")?;
    match spec.get("kind").and_then(Value::as_str) {
        Some("number") => Ok(SubgroupSpec::Number(number(spec, "value")?)),
        Some("column") => Ok(SubgroupSpec::Column(column(spec, "column")?)),
        _ => Err("The settings' subgroup is neither a size nor a column.".to_owned()),
    }
}

fn chart_settings(kind: &str, s: &Value) -> Result<ControlChartSettings, String> {
    let historical = field(s, "historical")?;
    Ok(ControlChartSettings {
        kind: kind.to_owned(),
        columns: columns(s, "columns")?,
        layout: text(s, "layout")?,
        subgroup: subgroup(s)?,
        stage: optional_column(s, "stage")?,
        tests: numbers(s, "tests")?,
        sigma: text(s, "sigma")?,
        historical: Historical { mean: nullable_numbers(historical, "mean")?, sigma: nullable_numbers(historical, "sigma")? },
    })
}

fn capability_settings(analysis: &str, s: &Value) -> Result<CapabilitySettings, String> {
    let historical = field(s, "historical")?;
    let confidence = match field(s, "confidence")? {
        Value::Null => None,
        confidence => Some(Confidence { level: number(confidence, "level")?, sides: text(confidence, "sides")? }),
    };
    Ok(CapabilitySettings {
        analysis: analysis.to_owned(),
        layout: text(s, "layout")?,
        columns: columns(s, "columns")?,
        subgroup: subgroup(s)?,
        lsl: nullable(s, "lsl")?,
        usl: nullable(s, "usl")?,
        target: nullable(s, "target")?,
        subgroup_method: text(s, "subgroupMethod")?,
        individual_method: text(s, "individualMethod")?,
        unbiased: flag(s, "unbiased")?,
        historical_mean: nullable(historical, "mean")?,
        historical_sigma: nullable(historical, "sigma")?,
        tolerance: number(s, "tolerance")?,
        confidence,
        z_values: flag(s, "zValues")?,
        tests: numbers(s, "tests")?,
    })
}

/// The settings of the capability analyses beyond the normal (P8d); each takes only its own.
fn capability_more_settings(analysis: &str, s: &Value) -> Result<CapabilityMoreSettings, String> {
    let get = |key: &str| s.get(key).filter(|v| !v.is_null());
    let word = |key: &str, default: &str| -> Result<String, String> { get(key).map_or(Ok(default.to_owned()), |_| text(s, key)) };
    let optional = |key: &str| -> Result<Option<f64>, String> { get(key).map_or(Ok(None), |_| number(s, key).map(Some)) };
    Ok(CapabilityMoreSettings {
        analysis: analysis.to_owned(),
        layout: word("layout", "column")?,
        columns: columns(s, "columns")?,
        subgroup: match (get("subgroup"), get("size")) {
            (Some(_), _) => subgroup(s)?,
            (None, Some(spec)) => match spec.get("kind").and_then(Value::as_str) {
                Some("number") => SubgroupSpec::Number(number(spec, "value")?),
                Some("column") => SubgroupSpec::Column(column(spec, "column")?),
                _ => return Err("The settings' size is neither a number nor a column.".to_owned()),
            },
            (None, None) => SubgroupSpec::Number(1.0),
        },
        lsl: optional("lsl")?,
        usl: optional("usl")?,
        distribution: word("distribution", "lognormal")?,
        confidence: optional("confidence")?.unwrap_or(0.95),
        lambda_choice: word("lambdaChoice", "rounded")?,
        lambda: optional("lambda")?,
        method: word("method", "pooled")?,
        unbiased: match get("unbiased") {
            Some(_) => flag(s, "unbiased")?,
            None => true,
        },
        opportunities: optional("opportunities")?,
    })
}

fn means_settings(test: &str, s: &Value) -> Result<MeansSettings, String> {
    let one = test.starts_with("one-");
    let summary = field(s, "summary")?;
    Ok(MeansSettings {
        test: test.to_owned(),
        columns: if one { columns(s, "columns")? } else { Vec::new() },
        first: if one { None } else { optional_column(s, "first")? },
        second: if one { None } else { optional_column(s, "second")? },
        summary: (!summary.is_null()).then(|| summary.clone()),
        sigma: if test == "one-z" { Some(number(s, "sigma")?) } else { None },
        hypothesized: nullable(s, "hypothesized")?,
        alternative: text(s, "alternative")?,
        level: number(s, "level")?,
        pooled: test == "two-t" && flag(s, "pooled")?,
        stacked: None,
    })
}

/// A 2-sample t's samples from one column split by a column of exactly two groups, in the order
/// the groups sort in.
fn stacked_samples(worksheet: &Worksheet, samples: usize, groups: usize, regional: Regional, natural: Natural) -> Result<Stacked, String> {
    let (series, _) = grouped_series(worksheet, &[samples], Some(groups), regional, natural);
    let found = series.len();
    let mut series = series.into_iter().map(|series| (series.group.unwrap_or_default(), series.values));
    match (series.next(), series.next(), found) {
        (Some(first), Some(second), 2) => Ok(Stacked { samples, groups, first, second }),
        _ => Err(format!(
            "A 2-sample t with a column of groups needs exactly 2 groups; {} has {found}.",
            statlab_data::source::column_ref(worksheet, groups)
        )),
    }
}

fn basic_settings(test: &str, s: &Value) -> Result<BasicSettings, String> {
    let one = test.starts_with("one-");
    let summary = field(s, "summary")?;
    let has = |key: &str| s.get(key).is_some_and(|value| !value.is_null());
    Ok(BasicSettings {
        test: test.to_owned(),
        columns: if one { columns(s, "columns")? } else { Vec::new() },
        first: if one { None } else { optional_column(s, "first")? },
        second: if one { None } else { optional_column(s, "second")? },
        summary: (!summary.is_null()).then(|| summary.clone()),
        event: if has("event") { Some(text(s, "event")?) } else { None },
        hypothesized: nullable(s, "hypothesized")?,
        alternative: text(s, "alternative")?,
        level: number(s, "level")?,
        method: if has("method") { text(s, "method")? } else { String::new() },
        pooled: has("pooled") && flag(s, "pooled")?,
        normal: has("normal") && flag(s, "normal")?,
        length: if has("length") { number(s, "length")? } else { 1.0 },
    })
}

fn association_settings(test: &str, s: &Value) -> Result<AssociationSettings, String> {
    let has = |key: &str| s.get(key).is_some_and(|value| !value.is_null());
    Ok(AssociationSettings {
        test: test.to_owned(),
        columns: if test == "poisson-fit" { Vec::new() } else { columns(s, "columns")? },
        column: if test == "poisson-fit" { Some(column(s, "column")?) } else { None },
        frequencies: if test == "poisson-fit" { optional_column(s, "frequencies")? } else { None },
        historical: if test == "poisson-fit" { nullable(s, "historical")? } else { None },
        method: if has("method") { text(s, "method")? } else { String::new() },
        alternative: if has("alternative") { text(s, "alternative")? } else { String::new() },
        level: if has("level") { number(s, "level")? } else { 0.95 },
    })
}

fn anova_settings(s: &Value) -> Result<AnovaSettings, String> {
    let comparisons = field(s, "comparisons")?
        .as_array()
        .ok_or("The settings' comparisons is not a list.")?
        .iter()
        .map(|value| {
            value.as_str().map(str::to_owned).ok_or_else(|| "The settings' comparisons holds something other than text.".to_owned())
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(AnovaSettings {
        columns: columns(s, "columns")?,
        factor: optional_column(s, "factor")?,
        equal_variances: flag(s, "equalVariances")?,
        level: number(s, "level")?,
        comparisons,
        control: later_text(s, "control")?,
        alternative: later_text(s, "alternative")?,
        best: later_text(s, "best")?,
    })
}

fn equal_variances_settings(s: &Value) -> Result<EqualVariancesSettings, String> {
    Ok(EqualVariancesSettings {
        columns: columns(s, "columns")?,
        factor: optional_column(s, "factor")?,
        level: number(s, "level")?,
        normal: flag(s, "normal")?,
    })
}

fn factor_plot_settings(s: &Value, pairs: bool) -> Result<FactorPlotSettings, String> {
    Ok(FactorPlotSettings { columns: columns(s, "columns")?, factors: columns(s, "factors")?, full: pairs && flag(s, "full")? })
}

fn nonparametric_settings(test: &str, s: &Value) -> Result<NonparametricSettings, String> {
    let has = |key: &str| s.get(key).is_some_and(|value| !value.is_null());
    let (one, two, groups) = (
        matches!(test, "sign" | "wilcoxon" | "runs"),
        test == "mann-whitney",
        !matches!(test, "sign" | "wilcoxon" | "runs" | "mann-whitney"),
    );
    Ok(NonparametricSettings {
        test: test.to_owned(),
        columns: if one { columns(s, "columns")? } else { Vec::new() },
        first: if two { Some(column(s, "first")?) } else { None },
        second: if two { Some(column(s, "second")?) } else { None },
        response: if groups { Some(column(s, "column")?) } else { None },
        factor: match test {
            "friedman" => Some(column(s, "treatment")?),
            _ if groups => Some(column(s, "factor")?),
            _ => None,
        },
        block: if test == "friedman" { Some(column(s, "block")?) } else { None },
        hypothesized: match test {
            "runs" => nullable(s, "above")?,
            _ if has("hypothesized") => nullable(s, "hypothesized")?,
            _ => None,
        },
        alternative: if has("alternative") { text(s, "alternative")? } else { "not-equal".to_owned() },
        level: if has("level") { number(s, "level")? } else { 0.95 },
    })
}

fn equivalence_settings(test: &str, s: &Value) -> Result<EquivalenceSettings, String> {
    let has = |key: &str| s.get(key).is_some_and(|value| !value.is_null());
    let (one, two, paired, crossover) = (test == "one-sample", test == "two-sample", test == "paired", test == "crossover");
    let summary = if one || two { field(s, "summary")?.clone() } else { Value::Null };
    Ok(EquivalenceSettings {
        test: test.to_owned(),
        column: if one { optional_column(s, "column")? } else { None },
        test_column: match () {
            _ if two => optional_column(s, "test")?,
            _ if paired => Some(column(s, "test")?),
            _ => None,
        },
        reference: match () {
            _ if two => optional_column(s, "reference")?,
            _ if paired => Some(column(s, "reference")?),
            _ => None,
        },
        summary: (!summary.is_null()).then_some(summary),
        target: if one { number(s, "target")? } else { 0.0 },
        multiply: one && flag(s, "multiply")?,
        form: if has("form") { text(s, "form")? } else { "difference".to_owned() },
        pooled: two && flag(s, "pooled")?,
        response: if crossover { Some(column(s, "column")?) } else { None },
        subject: if crossover { Some(column(s, "subject")?) } else { None },
        period: if crossover { Some(column(s, "period")?) } else { None },
        treatment: if crossover { Some(column(s, "treatment")?) } else { None },
        test_level: if crossover { text(s, "testLevel")? } else { String::new() },
        hypothesis: text(s, "hypothesis")?,
        lower: nullable(s, "lower")?,
        upper: nullable(s, "upper")?,
        level: number(s, "level")?,
    })
}

/// A power calculation's settings: the three lists (one of them empty), and what each test adds.
fn power_settings(test: &str, s: &Value) -> Result<PowerSettings, String> {
    let (proportion, ratio) =
        (test.ends_with("proportion") || test.ends_with("proportions"), test.ends_with("variance") || test.ends_with("variances"));
    Ok(PowerSettings {
        test: test.to_owned(),
        sizes: numbers(s, "sizes")?,
        effects: numbers(
            s,
            if proportion {
                "proportions"
            } else if ratio {
                "ratios"
            } else {
                "differences"
            },
        )?,
        powers: numbers(s, "powers")?,
        alternative: if test == "one-way" { "greater".to_owned() } else { text(s, "alternative")? },
        alpha: number(s, "alpha")?,
        sigma: if proportion || ratio { None } else { nullable(s, "sigma")? },
        hypothesized: match test {
            "one-proportion" => nullable(s, "hypothesized")?,
            "two-proportions" => nullable(s, "baseline")?,
            _ => None,
        },
        scale: if ratio { text(s, "scale")? } else { String::new() },
        method: if test == "two-variances" { text(s, "method")? } else { String::new() },
        levels: if test == "one-way" { nullable(s, "levels")? } else { None },
    })
}

/// The Graph builder's settings, as its picture (live, in the app) and its analysis read them.
pub fn builder_settings(s: &Value) -> Result<GraphBuilderSettings, String> {
    let filter = field(s, "filter")?;
    Ok(GraphBuilderSettings {
        kind: text(s, "type")?,
        ys: columns(s, "ys")?,
        x: optional_column(s, "x")?,
        color: optional_column(s, "color")?,
        panel: optional_column(s, "panel")?,
        size: optional_column(s, "size")?,
        statistic: text(s, "statistic")?,
        overlay: flag(s, "overlay")?,
        connect: flag(s, "connect")?,
        means: flag(s, "means")?,
        fit: flag(s, "fit")?,
        shared: flag(s, "shared")?,
        filter: if filter.is_null() {
            None
        } else {
            Some(Filter {
                column: column(filter, "column")?,
                levels: field(filter, "levels")?
                    .as_array()
                    .map(|levels| levels.iter().filter_map(|level| level.as_str().map(str::to_owned)).collect()),
                low: nullable(filter, "low")?,
                high: nullable(filter, "high")?,
            })
        },
        title: text(s, "title")?,
    })
}

fn anom_settings(s: &Value) -> Result<AnomSettings, String> {
    Ok(AnomSettings {
        column: column(s, "column")?,
        distribution: text(s, "distribution")?,
        factor: optional_column(s, "factor")?,
        factor2: optional_column(s, "factor2")?,
        size: nullable(s, "size")?,
        alpha: number(s, "alpha")?,
    })
}

/// `COMMANDS[id].build`: the script, its meta and input, and the Rust engine's command.
pub fn build(id: &str, worksheet: &Worksheet, s: &Value, regional: Regional, natural: Natural) -> Result<(Built, String), String> {
    let ws = worksheet;
    let built = match id {
        "stat.basic.descriptive" => descriptive_script(ws, &columns(s, "columns")?),
        "stat.basic.graphical-summary" => graphical_summary_script(ws, &columns(s, "columns")?, number(s, "confidence")?),
        "stat.basic.normality" => normality_script(ws, column(s, "column")?, &text(s, "test")?),
        "stat.basic.one-z" | "stat.basic.one-t" | "stat.basic.two-t" | "stat.basic.paired-t" => {
            let mut settings = means_settings(&id["stat.basic.".len()..], s)?;
            if settings.test == "two-t"
                && let (Some(samples), Some(groups)) =
                    (optional_column(s, "samples").ok().flatten(), optional_column(s, "groups").ok().flatten())
            {
                settings.stacked = Some(stacked_samples(ws, samples, groups, regional, natural)?);
            }
            means_test_script(ws, &settings)
        }
        "stat.basic.one-proportion"
        | "stat.basic.two-proportions"
        | "stat.basic.one-poisson"
        | "stat.basic.two-poisson"
        | "stat.basic.one-variance"
        | "stat.basic.two-variances" => basic_test_script(ws, &basic_settings(&id["stat.basic.".len()..], s)?),
        "stat.basic.correlation" | "stat.basic.covariance" | "stat.basic.outlier" | "stat.basic.poisson-fit" => {
            association_script(ws, &association_settings(&id["stat.basic.".len()..], s)?)
        }
        "stat.anova.one-way" => anova_script(ws, &anova_settings(s)?, regional, natural)?,
        "stat.anova.means" => anom_script(ws, &anom_settings(s)?, regional, natural)?,
        "stat.anova.equal-variances" => equal_variances_script(ws, &equal_variances_settings(s)?, regional, natural)?,
        "stat.anova.main-effects" => factor_plots_script(ws, &factor_plot_settings(s, false)?, false, regional, natural)?,
        "stat.anova.interaction" => factor_plots_script(ws, &factor_plot_settings(s, true)?, true, regional, natural)?,
        "stat.tables.tally" => {
            let settings =
                TallySettings { columns: columns(s, "columns")?, percents: flag(s, "percents")?, cumulative: flag(s, "cumulative")? };
            tally_script(ws, &settings, regional, natural)?
        }
        "stat.tables.cross-tabulation" => {
            let settings = CrossSettings {
                rows: column(s, "rowVariable")?,
                columns: column(s, "columnVariable")?,
                frequencies: optional_column(s, "frequencies")?,
                percents: text(s, "percents")?,
                expected: flag(s, "expected")?,
                contributions: flag(s, "contributions")?,
                residuals: flag(s, "residuals")?,
            };
            cross_script(ws, &settings, regional, natural)?
        }
        "stat.tables.chi-square-fit" => {
            let settings = FitSettings {
                column: column(s, "column")?,
                summarized: flag(s, "summarized")?,
                names: optional_column(s, "names")?,
                test: text(s, "test")?,
                proportions: optional_column(s, "proportions")?,
            };
            fit_script(ws, &settings, regional, natural)?
        }
        "stat.tables.tabulated" => {
            let mut factors = vec![column(s, "rowVariable")?];
            factors.extend(optional_column(s, "columnVariable")?);
            factors.extend(optional_column(s, "layerVariable")?);
            let statistics = field(s, "statistics")?.as_array().ok_or("The settings' statistics is not a list.")?;
            let settings = TabulatedSettings {
                factors,
                columns: columns(s, "columns")?,
                statistics: statistics.iter().filter_map(|name| name.as_str().map(str::to_owned)).collect(),
            };
            tabulated_script(ws, &settings, regional, natural)?
        }
        id if id.starts_with("stat.nonparametrics.") => {
            nonparametric_script(ws, &nonparametric_settings(&id["stat.nonparametrics.".len()..], s)?, regional, natural)?
        }
        id if id.starts_with("stat.equivalence.") => {
            equivalence_script(ws, &equivalence_settings(&id["stat.equivalence.".len()..], s)?, regional, natural)?
        }
        "stat.power.estimation" => estimation_script(&EstimationSettings {
            parameter: text(s, "parameter")?,
            planning: number(s, "planning")?,
            known: flag(s, "known")?,
            length: number(s, "length")?,
            margins: numbers(s, "margins")?,
            sizes: numbers(s, "sizes")?,
            interval: text(s, "interval")?,
            level: number(s, "level")?,
        })?,
        "stat.power.tolerance-intervals" => tolerance_script(&ToleranceSettings {
            coverage: number(s, "coverage")?,
            targets: numbers(s, "targets")?,
            sizes: numbers(s, "sizes")?,
            interval: text(s, "interval")?,
            level: number(s, "level")?,
            probability: number(s, "probability")?,
        })?,
        id if id.starts_with("stat.resampling.") => {
            let command = &id["stat.resampling.".len()..];
            let one = command == "bootstrap-one";
            let shuffles = command == "randomization";
            resampling_script(
                ws,
                &ResamplingSettings {
                    command: command.to_owned(),
                    columns: if one { columns(s, "columns")? } else { Vec::new() },
                    first: if one { None } else { Some(column(s, "first")?) },
                    second: if one { None } else { Some(column(s, "second")?) },
                    statistic: text(s, "statistic")?,
                    resamples: number(s, "resamples")?,
                    seed: number(s, "seed")?,
                    interval: if shuffles { "two-sided".to_owned() } else { text(s, "interval")? },
                    level: if shuffles { 0.95 } else { number(s, "level")? },
                    alternative: if shuffles { text(s, "alternative")? } else { "not-equal".to_owned() },
                    method: if shuffles { text(s, "method")? } else { "auto".to_owned() },
                },
            )?
        }
        "stat.power.factorial" | "stat.power.plackett-burman" => {
            let factorial = id == "stat.power.factorial";
            design_power_script(&DesignPowerSettings {
                design: if factorial { "factorial" } else { "plackett-burman" }.to_owned(),
                factors: number(s, "factors")?,
                corners: number(s, "corners")?,
                order: if factorial { number(s, "order")? } else { 1.0 },
                replicates: numbers(s, "replicates")?,
                effects: numbers(s, "effects")?,
                powers: numbers(s, "powers")?,
                centers: number(s, "centers")?,
                blocks: flag(s, "blocks")?,
                curvature: flag(s, "curvature")?,
                sigma: number(s, "sigma")?,
                alpha: number(s, "alpha")?,
            })?
        }
        id if id.starts_with("stat.power.") => power_script(&power_settings(&id["stat.power.".len()..], s)?)?,
        "graph.histogram" => histogram_script(ws, &columns(s, "columns")?, flag(s, "fit")?),
        "graph.boxplot" | "graph.individual-value" => {
            let kind = &id["graph.".len()..];
            let built =
                grouped_script(kind, ws, &columns(s, "columns")?, optional_column(s, "group")?, flag(s, "showMean")?, regional, natural);
            return Ok((built, format!("graph.{kind}")));
        }
        "graph.time-series" => time_series_script(ws, &columns(s, "columns")?, optional_column(s, "stamp")?, flag(s, "overlay")?, regional),
        "graph.probability" => probability_plot_script(ws, &columns(s, "columns")?, &text(s, "distribution")?, nullable(s, "level")?),
        "graph.distribution" => {
            let settings: DistributionPlotSettings = serde_json::from_value(s.clone()).map_err(|error| error.to_string())?;
            distribution_plot_script(&settings)
        }
        "graph.dotplot" => dotplot_script(ws, &columns(s, "columns")?, optional_column(s, "group")?, regional, natural),
        "graph.interval" => {
            let bars = text(s, "bars")?;
            let settings =
                IntervalSettings { bars: &bars, level: number(s, "level")?, pooled: flag(s, "pooled")?, show_data: flag(s, "showData")? };
            interval_script(ws, &columns(s, "columns")?, optional_column(s, "group")?, &settings, regional, natural)
        }
        "graph.scatterplot" => {
            let settings =
                ScatterSettings { ys: columns(s, "ys")?, x: column(s, "x")?, group: optional_column(s, "group")?, line: text(s, "line")? };
            scatter_script(ws, &settings, regional, natural)
        }
        "graph.matrix" => {
            let settings = MatrixSettings {
                columns: columns(s, "columns")?,
                group: optional_column(s, "group")?,
                layout: text(s, "layout")?,
                line: flag(s, "line")?,
            };
            matrix_script(ws, &settings, regional, natural)
        }
        "graph.3d.contour" | "graph.3d.surface" | "graph.3d.wireframe" => {
            let settings = SurfacePlotSettings {
                z: column(s, "z")?,
                y: column(s, "y")?,
                x: column(s, "x")?,
                mesh: number(s, "mesh")? as usize,
                levels: number(s, "levels")? as usize,
            };
            surface_plot_script(ws, &settings, SurfacePlotKind::of(id).ok_or("Unknown plot.")?)?
        }
        "graph.advanced.heatmap" => {
            let settings = HeatmapSettings {
                rows: column(s, "rowVariable")?,
                columns: column(s, "columnVariable")?,
                values: optional_column(s, "value")?,
                statistic: text(s, "statistic")?,
                row_order: text(s, "rowOrder")?,
                column_order: text(s, "columnOrder")?,
                scale: text(s, "scale")?,
                center: nullable(s, "center")?,
                low: nullable(s, "low")?,
                high: nullable(s, "high")?,
                show: flag(s, "show")?,
            };
            heatmap_script(ws, &settings, regional, natural)?
        }
        "graph.builder" => graph_builder_script(ws, &builder_settings(s)?, regional, natural)?,
        "graph.advanced.correlogram" => {
            let settings = CorrelationMapSettings {
                columns: columns(s, "columns")?,
                method: text(s, "method")?,
                level: number(s, "level")?,
                order: text(s, "order")?,
                shape: text(s, "shape")?,
            };
            correlation_map_script(ws, &settings)?
        }
        // P10: the parallel coordinates, binned scatter and wafer plots.
        "graph.advanced.parallel" => {
            let settings = ParallelSettings {
                columns: columns(s, "columns")?,
                scale: text(s, "scale")?,
                flipped: columns(s, "flipped")?,
                group: optional_column(s, "group")?,
                top: optional_text(s, "top")?,
            };
            parallel_plot_script(ws, &settings, regional, natural)?
        }
        "graph.advanced.binned-scatterplot" => {
            let settings = BinnedSettings {
                y: column(s, "y")?,
                x: column(s, "x")?,
                shape: text(s, "shape")?,
                rule: text(s, "rule")?,
                x_bins: nullable(s, "xBins")?,
                y_bins: nullable(s, "yBins")?,
                x_width: nullable(s, "xWidth")?,
                y_width: nullable(s, "yWidth")?,
                x_start: nullable(s, "xStart")?,
                y_start: nullable(s, "yStart")?,
                means: flag(s, "means")?,
                scale: text(s, "scale")?,
            };
            binned_scatter_script(ws, &settings)?
        }
        "graph.advanced.wafer" => {
            let settings = WaferSettings {
                x: column(s, "x")?,
                y: column(s, "y")?,
                measure: text(s, "measure")?,
                value: column(s, "value")?,
                pass: optional_text(s, "pass")?,
                wafer: optional_column(s, "wafer")?,
                layout: text(s, "layout")?,
                diameter: nullable(s, "diameter")?,
                notch: text(s, "notch")?,
                exclusion: number(s, "exclusion")?,
                rings: number(s, "rings")?,
                scale: text(s, "scale")?,
                target: nullable(s, "target")?,
                smooth: flag(s, "smooth")?,
            };
            wafer_script(ws, &settings, regional, natural)?
        }
        "graph.bubble" => {
            let settings = BubbleSettings {
                y: column(s, "y")?,
                x: column(s, "x")?,
                size: column(s, "size")?,
                group: optional_column(s, "group")?,
                label: optional_column(s, "label")?,
            };
            bubble_script(ws, &settings, regional, natural)
        }
        "graph.bar" => {
            let settings = BarChartSettings {
                bars: text(s, "bars")?,
                ys: columns(s, "ys")?,
                stat: text(s, "stat")?,
                categories: columns(s, "categories")?,
                layout: text(s, "layout")?,
                percent: text(s, "percent")?,
                order: text(s, "order")?,
                labels: flag(s, "labels")?,
            };
            bar_chart_script(ws, &settings, regional, natural)
        }
        "graph.pie" => {
            let settings = PieChartSettings {
                pies: text(s, "pies")?,
                columns: columns(s, "columns")?,
                categories: optional_column(s, "categories")?,
                by: optional_column(s, "by")?,
                order: text(s, "order")?,
                combine: nullable(s, "combine")?,
                labels: text(s, "labels")?,
            };
            pie_chart_script(ws, &settings, regional, natural)
        }
        "stat.quality.run-chart" => {
            let settings = RunChartSettings {
                layout: text(s, "layout")?,
                columns: columns(s, "columns")?,
                subgroup: subgroup(s)?,
                plot: text(s, "plot")?,
            };
            run_chart_script(ws, &settings, regional)
        }
        "stat.quality.pareto" => {
            let settings = ParetoSettings {
                defects: column(s, "defects")?,
                frequencies: optional_column(s, "frequencies")?,
                by: optional_column(s, "by")?,
                combine: nullable(s, "combine")?,
            };
            pareto_script(ws, &settings, regional)
        }
        "stat.quality.cause-effect" => {
            let branches = field(s, "branches")?
                .as_array()
                .ok_or("The settings' branches is not a list.")?
                .iter()
                .map(|branch| Ok(CauseEffectBranchSetting { label: text(branch, "label")?, column: optional_column(branch, "column")? }))
                .collect::<Result<Vec<_>, String>>()?;
            let settings = CauseEffectSettings { effect: text(s, "effect")?, branches, drop_empty: flag(s, "dropEmpty")? };
            cause_effect_script(ws, &settings, regional)
        }
        "stat.quality.chunky-data" => {
            let settings = ChunkySettings {
                layout: text(s, "layout")?,
                columns: columns(s, "columns")?,
                subgroup: subgroup(s)?,
                increment: nullable(s, "increment")?,
            };
            chunky_script(ws, &settings, regional)
        }
        "stat.quality.gage.crossed" => {
            let settings = GageSettings {
                part: column(s, "part")?,
                operator: optional_column(s, "operator")?,
                column: column(s, "column")?,
                method: text(s, "method")?,
                alpha: number(s, "alpha")?,
                multiplier: number(s, "multiplier")?,
                lower: nullable(s, "lower")?,
                upper: nullable(s, "upper")?,
                tolerance: nullable(s, "tolerance")?,
                historical: nullable(s, "historical")?,
            };
            gage_script(ws, &settings, regional, natural)?
        }
        "stat.quality.gage.nested" => {
            let settings = GageSettings {
                part: column(s, "part")?,
                operator: Some(column(s, "operator")?),
                column: column(s, "column")?,
                method: "nested".to_owned(),
                alpha: 0.05,
                multiplier: number(s, "multiplier")?,
                lower: nullable(s, "lower")?,
                upper: nullable(s, "upper")?,
                tolerance: nullable(s, "tolerance")?,
                historical: nullable(s, "historical")?,
            };
            gage_script(ws, &settings, regional, natural)?
        }
        "stat.quality.gage.run-chart" => {
            let settings =
                GageRunSettings { part: column(s, "part")?, operator: optional_column(s, "operator")?, column: column(s, "column")? };
            gage_run_script(ws, &settings, regional, natural)?
        }
        "stat.quality.gage.linearity-bias" => {
            let settings = LinearitySettings {
                reference: column(s, "reference")?,
                column: column(s, "column")?,
                variation: nullable(s, "variation")?,
                method: text(s, "method")?,
            };
            linearity_script(ws, &settings)
        }
        "stat.quality.gage.type-1" => {
            let settings = Type1Settings {
                column: column(s, "column")?,
                reference: number(s, "reference")?,
                lower: nullable(s, "lower")?,
                upper: nullable(s, "upper")?,
                tolerance: nullable(s, "tolerance")?,
                percent: number(s, "percent")?,
                multiplier: number(s, "multiplier")?,
                resolution: nullable(s, "resolution")?,
            };
            type1_script(ws, &settings)?
        }
        "stat.quality.gage.attribute" => {
            let settings = AttributeGageSettings {
                part: column(s, "part")?,
                reference: column(s, "reference")?,
                column: column(s, "column")?,
                data: text(s, "data")?,
                trials: nullable(s, "trials")?,
                accept: text(s, "accept")?,
                side: text(s, "side")?,
                limit: number(s, "limit")?,
                method: text(s, "method")?,
            };
            attribute_gage_script(ws, &settings, regional, natural)?
        }
        "stat.quality.gage.emp" => {
            let settings = EmpSettings {
                part: column(s, "part")?,
                operator: column(s, "operator")?,
                column: column(s, "column")?,
                method: text(s, "method")?,
                alpha: number(s, "alpha")?,
                decision: number(s, "decision")?,
                increment: nullable(s, "increment")?,
            };
            emp_script(ws, &settings, regional, natural)?
        }
        "stat.regression.fitted-line" => {
            let settings = FittedLineSettings {
                response: column(s, "response")?,
                predictor: column(s, "predictor")?,
                model: text(s, "model")?,
                level: number(s, "level")?,
                predict: numbers(s, "predict")?,
                show_ci: flag(s, "showCi")?,
                show_pi: flag(s, "showPi")?,
                residuals: flag(s, "residuals")?,
            };
            fitted_line_script(ws, &settings)?
        }
        "stat.regression.fit" => {
            let settings = FitRegressionSettings {
                response: column(s, "response")?,
                continuous: columns(s, "continuous")?,
                categorical: columns(s, "categorical")?,
                model: text(s, "model")?,
                weights: optional_column(s, "weights")?,
                residuals: flag(s, "residuals")?,
                selection: text(s, "selection")?,
                alpha_enter: nullable(s, "alphaEnter")?,
                alpha_remove: nullable(s, "alphaRemove")?,
                hierarchical: flag(s, "hierarchical")?,
                // Settings saved before predictions predict nothing, at 95%.
                predict: s.get("predict").is_some() && flag(s, "predict")?,
                level: if s.get("level").is_some_and(|v| !v.is_null()) { number(s, "level")? } else { 0.95 },
                effects: false,
                means: false,
                comparisons: false,
                control: None,
            };
            fit_regression_script(ws, &settings, regional, natural)?
        }
        "stat.anova.glm" => {
            let settings = FitRegressionSettings {
                response: column(s, "response")?,
                continuous: columns(s, "covariates")?,
                categorical: columns(s, "factors")?,
                model: text(s, "model")?,
                weights: None,
                residuals: flag(s, "residuals")?,
                selection: "none".to_owned(),
                alpha_enter: None,
                alpha_remove: None,
                hierarchical: true,
                predict: flag(s, "predict")?,
                level: number(s, "level")?,
                effects: true,
                means: flag(s, "means")?,
                comparisons: flag(s, "comparisons")?,
                // Settings saved before Dunnett's comparisons have none.
                control: match s.get("controlFactor").filter(|factor| !factor.is_null()) {
                    None => None,
                    Some(_) => match optional_column(s, "controlFactor")? {
                        None => None,
                        Some(factor) => Some(ControlSettings {
                            factor,
                            level: later_text(s, "control")?,
                            alternative: later_text(s, "alternative")?.unwrap_or_else(|| "not-equal".to_owned()),
                        }),
                    },
                },
            };
            fit_regression_script(ws, &settings, regional, natural)?
        }
        // P11: MANOVA.
        "stat.anova.manova" => {
            let settings = ManovaSettings {
                responses: columns(s, "responses")?,
                continuous: columns(s, "covariates")?,
                categorical: columns(s, "factors")?,
                model: text(s, "model")?,
                means: flag(s, "means")?,
                anovas: flag(s, "anovas")?,
                matrices: flag(s, "matrices")?,
            };
            manova_script(ws, &settings, regional, natural)?
        }
        "stat.regression.best-subsets" => {
            let settings = BestSubsetsSettings {
                response: column(s, "response")?,
                free: columns(s, "free")?,
                always: columns(s, "always")?,
                best: number(s, "best")? as usize,
            };
            best_subsets_script(ws, &settings)?
        }
        "stat.regression.binary-logistic" | "stat.regression.poisson" => {
            let binary = id == "stat.regression.binary-logistic";
            let has = |key: &str| s.get(key).is_some_and(|value| !value.is_null());
            let settings = GlmSettings {
                binary,
                response: column(s, "response")?,
                extra: optional_column(s, if binary { "trials" } else { "exposure" })?,
                event: if binary && has("event") { Some(text(s, "event")?) } else { None },
                continuous: columns(s, "continuous")?,
                categorical: columns(s, "categorical")?,
                model: text(s, "model")?,
                link: if binary { text(s, "link")? } else { "log".to_owned() },
                level: number(s, "level")?,
                residuals: flag(s, "residuals")?,
                predict: s.get("predict").is_some() && flag(s, "predict")?,
            };
            glm_script(ws, &settings, regional, natural)?
        }
        "stat.regression.ordinal-logistic" | "stat.regression.nominal-logistic" => {
            let ordinal = id == "stat.regression.ordinal-logistic";
            let has = |key: &str| s.get(key).is_some_and(|value| !value.is_null());
            let settings = CategorySettings {
                ordinal,
                response: column(s, "response")?,
                frequencies: optional_column(s, "frequencies")?,
                order: if ordinal && has("order") { Some(texts(s, "order")?) } else { None },
                reference: if !ordinal && has("reference") { Some(text(s, "reference")?) } else { None },
                continuous: columns(s, "continuous")?,
                categorical: columns(s, "categorical")?,
                model: text(s, "model")?,
                link: if ordinal { text(s, "link")? } else { "logit".to_owned() },
                level: number(s, "level")?,
                predict: flag(s, "predict")?,
            };
            category_regression_script(ws, &settings, regional, natural)?
        }
        // P11: Cox regression.
        "stat.reliability.cox" => {
            let settings = CoxSettings {
                time: column(s, "time")?,
                start: optional_column(s, "start")?,
                status: optional_column(s, "status")?,
                censored: optional_text(s, "censored")?,
                continuous: columns(s, "continuous")?,
                categorical: columns(s, "categorical")?,
                model: text(s, "model")?,
                strata: columns(s, "strata")?,
                cluster: optional_column(s, "cluster")?,
                ties: text(s, "ties")?,
                level: number(s, "level")?,
                transform: text(s, "transform")?,
                times: numbers(s, "times")?,
                residuals: flag(s, "residuals")?,
                predict: flag(s, "predict")?,
            };
            cox_script(ws, &settings, regional, natural)?
        }
        "stat.reliability.repairable" => {
            let settings = RepairableSettings {
                time: column(s, "time")?,
                status: optional_column(s, "status")?,
                ended: optional_text(s, "ended")?,
                system: optional_column(s, "system")?,
                group: optional_column(s, "group")?,
                cost: optional_column(s, "cost")?,
                model: text(s, "model")?,
                method: text(s, "method")?,
                level: number(s, "level")?,
                at: numbers(s, "at")?,
                ahead: nullable(s, "ahead")?,
            };
            repairable_script(ws, &settings, regional, natural)?
        }
        "stat.regression.optimizer" => {
            let responses = field(s, "responses")?
                .as_array()
                .ok_or("The settings' responses is not a list.")?
                .iter()
                .map(|goal| {
                    Ok(OptimizerGoal {
                        response: column(goal, "response")?,
                        goal: text(goal, "goal")?,
                        lower: nullable(goal, "lower")?,
                        target: number(goal, "target")?,
                        upper: nullable(goal, "upper")?,
                        weight: number(goal, "weight")?,
                        importance: number(goal, "importance")?,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            let settings = OptimizerSettings {
                responses,
                continuous: columns(s, "continuous")?,
                categorical: columns(s, "categorical")?,
                model: text(s, "model")?,
                level: number(s, "level")?,
            };
            optimizer_script(ws, &settings, regional, natural)?
        }
        // P11: nonlinear, orthogonal and partial least squares regression.
        "stat.regression.nonlinear" => {
            let parameters = field(s, "parameters")?
                .as_array()
                .ok_or("The settings' parameters is not a list.")?
                .iter()
                .map(|own| {
                    Ok(CurveParameter {
                        name: text(own, "name")?,
                        start: nullable(own, "start")?,
                        lower: nullable(own, "lower")?,
                        upper: nullable(own, "upper")?,
                        locked: flag(own, "locked")?,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            let settings = NonlinearSettings {
                response: column(s, "response")?,
                predictors: columns(s, "predictors")?,
                curve: text(s, "curve")?,
                formula: text(s, "formula")?,
                parameters,
                method: text(s, "method")?,
                predict: numbers(s, "predict")?,
                predict_rows: flag(s, "predictRows")?,
                level: number(s, "level")?,
                show_ci: flag(s, "showCi")?,
                show_pi: flag(s, "showPi")?,
                residuals: flag(s, "residuals")?,
            };
            nonlinear_script(ws, &settings)?
        }
        "stat.regression.orthogonal" => {
            let settings = OrthogonalSettings {
                response: columns(s, "response")?,
                predictor: columns(s, "predictor")?,
                ratio: nullable(s, "ratio")?,
                compare: flag(s, "compare")?,
                at: numbers(s, "at")?,
                level: number(s, "level")?,
                least_squares: flag(s, "leastSquares")?,
                residuals: flag(s, "residuals")?,
            };
            orthogonal_script(ws, &settings)?
        }
        "stat.regression.pls" => {
            let settings = PlsSettings {
                responses: columns(s, "responses")?,
                continuous: columns(s, "continuous")?,
                categorical: columns(s, "categorical")?,
                components: nullable(s, "components")?.map(|k: f64| k as usize),
                validation: text(s, "validation")?,
                size: count(s, "size")?,
                groups: optional_column(s, "groups")?,
                predict: flag(s, "predict")?,
                level: number(s, "level")?,
                listed: flag(s, "listed")?,
                residuals: flag(s, "residuals")?,
            };
            pls_script(ws, &settings, regional, natural)?
        }
        "stat.doe.factorial.analyze" => {
            let settings = FactorialSettings {
                response: column(s, "response")?,
                factors: columns(s, "factors")?,
                levels: design_levels(s)?,
                blocks: optional_column(s, "blocks")?,
                order: number(s, "order")? as usize,
                curvature: flag(s, "curvature")?,
                alpha: number(s, "alpha")?,
                residuals: flag(s, "residuals")?,
            };
            factorial_script(ws, &settings, regional, natural)?
        }
        "stat.doe.factorial.binary" => {
            let has = |key: &str| s.get(key).is_some_and(|value| !value.is_null());
            let settings = BinaryFactorialSettings {
                response: column(s, "response")?,
                trials: optional_column(s, "trials")?,
                event: if has("event") { Some(text(s, "event")?) } else { None },
                factors: columns(s, "factors")?,
                levels: design_levels(s)?,
                blocks: optional_column(s, "blocks")?,
                order: number(s, "order")? as usize,
                curvature: flag(s, "curvature")?,
                link: text(s, "link")?,
                alpha: number(s, "alpha")?,
                residuals: flag(s, "residuals")?,
            };
            binary_factorial_script(ws, &settings, regional, natural)?
        }
        // P11: screening and split-plot designs.
        "stat.doe.screening.analyze" => {
            let settings = ScreeningSettings {
                response: column(s, "response")?,
                factors: columns(s, "factors")?,
                levels: design_levels(s)?,
                blocks: optional_column(s, "blocks")?,
                terms: text(s, "terms")?,
                selection: text(s, "selection")?,
                alpha_enter: nullable(s, "alphaEnter")?,
                alpha_remove: nullable(s, "alphaRemove")?,
                hierarchical: flag(s, "hierarchical")?,
                alpha: number(s, "alpha")?,
                residuals: flag(s, "residuals")?,
            };
            screening_script(ws, &settings, regional, natural)?
        }
        "stat.doe.factorial.analyze-split-plot" => {
            let settings = SplitPlotSettings {
                response: column(s, "response")?,
                hard: columns(s, "hard")?,
                easy: columns(s, "easy")?,
                plots: optional_column(s, "plots")?,
                blocks: optional_column(s, "blocks")?,
                order: number(s, "order")? as usize,
                alpha: number(s, "alpha")?,
                residuals: flag(s, "residuals")?,
            };
            split_plot_script(ws, &settings, regional, natural)?
        }
        "stat.doe.response-surface.analyze" => {
            let model = text(s, "model")?;
            let settings = SurfaceSettings {
                response: column(s, "response")?,
                factors: columns(s, "factors")?,
                levels: design_levels(s)?,
                blocks: optional_column(s, "blocks")?,
                model: SurfaceModel::parse(&model).ok_or_else(|| format!("Unknown model: {model}."))?,
                alpha: number(s, "alpha")?,
                residuals: flag(s, "residuals")?,
            };
            response_surface_script(ws, &settings, regional, natural)?
        }
        "stat.doe.mixture.analyze" => {
            let model = text(s, "model")?;
            let settings = MixtureSettings {
                response: column(s, "response")?,
                components: columns(s, "components")?,
                blocks: optional_column(s, "blocks")?,
                model: MixtureModel::parse(&model).ok_or_else(|| format!("Unknown model: {model}."))?,
                pseudo: flag(s, "pseudo")?,
                alpha: number(s, "alpha")?,
                trace: flag(s, "trace")?,
                residuals: flag(s, "residuals")?,
            };
            mixture_script(ws, &settings, regional, natural)?
        }
        "stat.control-charts.time-weighted.moving-average"
        | "stat.control-charts.time-weighted.ewma"
        | "stat.control-charts.time-weighted.cusum" => {
            let chart = id.rsplit('.').next().unwrap_or("ewma").to_owned();
            let default = |key: &str, value: f64| -> Result<f64, String> {
                match s.get(key) {
                    None | Some(Value::Null) => Ok(value),
                    Some(_) => number(s, key),
                }
            };
            let optional = |key: &str| -> Result<Option<f64>, String> {
                match s.get(key) {
                    None | Some(Value::Null) => Ok(None),
                    Some(_) => number(s, key).map(Some),
                }
            };
            let settings = TimeWeightedSettings {
                columns: columns(s, "columns")?,
                layout: text(s, "layout")?,
                subgroup: subgroup(s)?,
                target: optional("target")?,
                sigma: optional("sigma")?,
                sigma_method: match s.get("sigmaMethod") {
                    None | Some(Value::Null) => "pooled".to_owned(),
                    Some(_) => text(s, "sigmaMethod")?,
                },
                span: default("span", 3.0)? as usize,
                lambda: default("lambda", 0.2)?,
                width: default("width", 3.0)?,
                k: default("k", 0.5)?,
                h: default("h", 4.0)?,
                chart,
            };
            time_weighted_script(ws, &settings, regional)?
        }
        "stat.control-charts.attributes.laney-p"
        | "stat.control-charts.attributes.laney-u"
        | "stat.control-charts.individuals.z-mr"
        | "stat.control-charts.subgroups.i-mr-r-s"
        | "stat.control-charts.subgroups.zone" => {
            let chart = id.rsplit('.').next().unwrap_or("zone").to_owned();
            let or_text = |key: &str, value: &str| -> Result<String, String> {
                match s.get(key) {
                    None | Some(Value::Null) => Ok(value.to_owned()),
                    Some(_) => text(s, key),
                }
            };
            let optional = |key: &str| -> Result<Option<f64>, String> {
                match s.get(key) {
                    None | Some(Value::Null) => Ok(None),
                    Some(_) => number(s, key).map(Some),
                }
            };
            let maybe_column = |key: &str| -> Result<Option<usize>, String> {
                match s.get(key) {
                    None | Some(Value::Null) => Ok(None),
                    Some(_) => optional_column(s, key),
                }
            };
            let laney_or_zmr = matches!(chart.as_str(), "laney-p" | "laney-u" | "z-mr");
            let settings = SpecialChartSettings {
                columns: columns(s, "columns")?,
                layout: if laney_or_zmr { "column".to_owned() } else { or_text("layout", "column")? },
                subgroup: if chart == "z-mr" { SubgroupSpec::Number(1.0) } else { subgroup(s)? },
                part: if chart == "z-mr" { Some(column(s, "part")?) } else { None },
                means: maybe_column("means")?,
                sigmas: maybe_column("sigmas")?,
                sigma_by: or_text("sigmaBy", "constant")?,
                sigma_method: or_text("sigmaMethod", if chart == "i-mr-r-s" { "rbar" } else { "pooled" })?,
                within: or_text("within", "r")?,
                mean: optional("mean")?,
                sigma: optional("sigma")?,
                weights: match s.get("weights") {
                    None | Some(Value::Null) => vec![0.0, 2.0, 4.0, 8.0],
                    Some(_) => numbers(s, "weights")?,
                },
                reset: match s.get("reset") {
                    None | Some(Value::Null) => true,
                    Some(_) => flag(s, "reset")?,
                },
                tests: match s.get("tests") {
                    None | Some(Value::Null) => vec![1],
                    Some(_) => numbers(s, "tests")?.into_iter().map(|t| t as u32).collect(),
                },
                chart,
            };
            special_chart_script(ws, &settings, regional)?
        }
        "stat.control-charts.rare-events.g" | "stat.control-charts.rare-events.t" => {
            let optional = |key: &str| -> Result<Option<f64>, String> {
                match s.get(key) {
                    None | Some(Value::Null) => Ok(None),
                    Some(_) => number(s, key).map(Some),
                }
            };
            let chosen = columns(s, "columns")?;
            let settings = RareEventSettings {
                chart: id.rsplit('.').next().unwrap_or("g").to_owned(),
                column: *chosen.first().ok_or("Choose a column.")?,
                baseline: optional("baseline")?.map(|m| m as usize),
                distribution: match s.get("distribution") {
                    None | Some(Value::Null) => "weibull".to_owned(),
                    Some(_) => text(s, "distribution")?,
                },
                p: optional("p")?,
                scale: optional("scale")?,
                shape: optional("shape")?,
                k: optional("k")?.unwrap_or(3.0),
                tests: match s.get("tests") {
                    None | Some(Value::Null) => vec![1, 2],
                    Some(_) => numbers(s, "tests")?.into_iter().map(|t| t as u32).collect(),
                },
                run: optional("run")?.unwrap_or(9.0) as u32,
            };
            rare_event_script(ws, &settings)?
        }
        "stat.control-charts.multivariate.t-squared"
        | "stat.control-charts.multivariate.generalized-variance"
        | "stat.control-charts.multivariate.mewma" => {
            let optional = |key: &str| -> Result<Option<f64>, String> {
                match s.get(key) {
                    None | Some(Value::Null) => Ok(None),
                    Some(_) => number(s, key).map(Some),
                }
            };
            let optional_list = |key: &str| -> Result<Option<Vec<f64>>, String> {
                match s.get(key) {
                    None | Some(Value::Null) => Ok(None),
                    Some(_) => numbers(s, key).map(Some),
                }
            };
            let chart = id.rsplit('.').next().unwrap_or("t-squared").to_owned();
            let settings = MultivariateSettings {
                columns: columns(s, "columns")?,
                size: optional("size")?.unwrap_or(if chart == "generalized-variance" { 5.0 } else { 1.0 }) as usize,
                baseline: optional("baseline")?.map(|m| m as usize),
                mean: optional_list("mean")?,
                covariance: optional_list("covariance")?,
                estimated_from: optional("estimatedFrom")?.map(|m| m as usize),
                determinant: optional("determinant")?,
                alpha: optional("alpha")?.unwrap_or(0.00135),
                k: optional("k")?.unwrap_or(3.0),
                lambda: optional("lambda")?.unwrap_or(0.1),
                h: optional("h")?,
                arl: optional("arl")?.unwrap_or(200.0),
                chart,
            };
            multivariate_script(ws, &settings)?
        }
        "stat.doe.taguchi.analyze" => {
            let settings = TaguchiSettings {
                responses: columns(s, "responses")?,
                factors: columns(s, "factors")?,
                signal: text(s, "signal")?,
                alpha: number(s, "alpha")?,
            };
            taguchi_script(ws, &settings, regional, natural)?
        }
        "stat.quality.attribute-agreement" => {
            let settings = AttributeAgreementSettings {
                rating: column(s, "rating")?,
                sample: column(s, "sample")?,
                appraiser: column(s, "appraiser")?,
                standard: optional_column(s, "standard")?,
                ordered: flag(s, "ordered")?,
                level: number(s, "level")?,
            };
            attribute_agreement_script(ws, &settings, regional, natural)?
        }
        "stat.quality.capability.normal" | "stat.quality.capability.summary" => {
            let analysis = &id["stat.quality.capability.".len()..];
            capability_script(ws, &capability_settings(analysis, s)?, regional)
        }
        "stat.quality.capability.nonnormal"
        | "stat.quality.capability.nonparametric"
        | "stat.quality.capability.between-within"
        | "stat.quality.capability.batch"
        | "stat.quality.capability.binomial"
        | "stat.quality.capability.poisson"
        | "stat.quality.box-cox" => {
            let analysis = id.rsplit('.').next().unwrap_or_default();
            capability_more_script(ws, &capability_more_settings(analysis, s)?, regional)?
        }
        // P11: distribution identification, the Johnson transformation and automated capability.
        "stat.quality.distribution-id" => distribution_id_script(
            ws,
            &DistributionIdSettings {
                columns: columns(s, "columns")?,
                families: field(s, "families")?
                    .as_array()
                    .map(|ids| ids.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                    .unwrap_or_default(),
                percents: numbers(s, "percents")?,
                confidence: number(s, "confidence")?,
                lambda: text(s, "lambda")?,
                criterion: number(s, "criterion")?,
            },
        )?,
        "stat.quality.johnson" => johnson_script(
            ws,
            &JohnsonSettings { columns: columns(s, "columns")?, criterion: number(s, "criterion")?, store: flag(s, "store")? },
        )?,
        "stat.quality.capability.automated" => automated_script(
            ws,
            &AutomatedSettings {
                layout: text(s, "layout")?,
                columns: columns(s, "columns")?,
                subgroup: subgroup(s)?,
                lsl: nullable(s, "lsl")?,
                usl: nullable(s, "usl")?,
                alpha: number(s, "alpha")?,
                confidence: number(s, "confidence")?,
            },
            regional,
        )?,
        "stat.quality.tolerance-intervals" => {
            let summary = field(s, "summary")?;
            tolerance_interval_script(
                ws,
                &ToleranceIntervalSettings {
                    columns: columns(s, "columns")?,
                    summary: if summary.is_null() {
                        None
                    } else {
                        Some((number(summary, "n")?, number(summary, "mean")?, number(summary, "stdev")?))
                    },
                    coverage: number(s, "coverage")?,
                    confidence: number(s, "confidence")?,
                    interval: text(s, "interval")?,
                },
            )?
        }
        "stat.quality.acceptance-sampling" => acceptance_script(&AcceptanceSettings {
            kind: text(s, "kind")?,
            mode: text(s, "mode")?,
            distribution: text(s, "distribution")?,
            sigma: text(s, "sigma")?,
            aql: number(s, "aql")?,
            rql: number(s, "rql")?,
            alpha: number(s, "alpha")?,
            beta: number(s, "beta")?,
            lot: nullable(s, "lot")?,
            sizes: numbers(s, "sizes")?,
            acceptance: numbers(s, "acceptance")?,
        })?,
        "stat.quality.gage.vda-5" => {
            let items = field(s, "components")?.as_array().ok_or("components must be a list")?;
            let mut components = Vec::with_capacity(items.len());
            for item in items {
                components.push(Vda5Component {
                    name: text(item, "name")?,
                    stage: text(item, "stage")?,
                    kind: text(item, "kind")?,
                    value: number(item, "value")?,
                    k: match item.get("k") {
                        None | Some(Value::Null) => None,
                        Some(_) => Some(number(item, "k")?),
                    },
                });
            }
            vda5_script(
                ws,
                &Vda5Settings {
                    components,
                    readings: optional_column(s, "readings")?,
                    reference: nullable(s, "reference")?,
                    lsl: nullable(s, "lsl")?,
                    usl: nullable(s, "usl")?,
                    tolerance: nullable(s, "tolerance")?,
                    k: number(s, "k")?,
                    q_ms_limit: number(s, "qMsLimit")?,
                    q_mp_limit: number(s, "qMpLimit")?,
                    resolution_limit: number(s, "resolutionLimit")?,
                },
            )?
        }
        "stat.control-charts.acceptance" => acceptance_chart_script(
            ws,
            &AcceptanceChartSettings {
                columns: columns(s, "columns")?,
                layout: text(s, "layout")?,
                subgroup: subgroup(s)?,
                lsl: nullable(s, "lsl")?,
                usl: nullable(s, "usl")?,
                sigma: nullable(s, "sigma")?,
                sigma_method: text(s, "sigmaMethod")?,
                p1: number(s, "p1")?,
                alpha: number(s, "alpha")?,
                p2: nullable(s, "p2")?,
                beta: number(s, "beta")?,
            },
            regional,
        )?,
        // P5's dominant-cause tools.
        "stat.dominant-cause.components-search" | "stat.dominant-cause.variables-search" => search_script(
            ws,
            &SearchSettings {
                kind: if id.ends_with("variables-search") { "variables" } else { "components" }.to_owned(),
                stage: column(s, "stage")?,
                name: column(s, "name")?,
                best: column(s, "best")?,
                worst: column(s, "worst")?,
            },
        )?,
        "stat.dominant-cause.concentration" => {
            let range = |from: &str, to: &str| -> Result<Option<[f64; 2]>, String> {
                Ok(match (nullable(s, from)?, nullable(s, to)?) {
                    (Some(a), Some(b)) => Some([a, b]),
                    (None, None) => None,
                    _ => return Err("Give both ends of the part's extent, or neither.".to_owned()),
                })
            };
            concentration_script(
                ws,
                &ConcentrationSettings {
                    layout: text(s, "layout")?,
                    zones: optional_column(s, "zones")?,
                    x: optional_column(s, "x")?,
                    y: optional_column(s, "y")?,
                    counts: optional_column(s, "counts")?,
                    areas: optional_column(s, "areas")?,
                    columns: number(s, "columns")? as usize,
                    rows: number(s, "rows")? as usize,
                    x_range: range("xFrom", "xTo")?,
                    y_range: range("yFrom", "yTo")?,
                    seed: number(s, "seed")?,
                    simulations: number(s, "simulations")?,
                },
                regional,
                natural,
            )?
        }
        "stat.dominant-cause.pre-control" => pre_control_script(
            ws,
            &PreControlSettings {
                column: column(s, "column")?,
                lsl: nullable(s, "lsl")?,
                usl: nullable(s, "usl")?,
                target: nullable(s, "target")?,
            },
        )?,
        // P11: correspondence analysis.
        "stat.multivariate.correspondence" => correspondence_script(
            ws,
            &CorrespondenceSettings {
                data: text(s, "data")?,
                rows: optional_column(s, "rowVariable")?,
                columns: optional_column(s, "columnVariable")?,
                frequencies: optional_column(s, "frequencies")?,
                counts: columns(s, "counts")?,
                variables: columns(s, "variables")?,
                extra_variables: columns(s, "extraVariables")?,
                extra_rows: text(s, "extraRows")?,
                extra_columns: text(s, "extraColumns")?,
                components: count(s, "components")?,
                map: text(s, "map")?,
                tables: flag(s, "tables")?,
            },
            regional,
            natural,
        )?,
        // P12: the decision tree.
        "stat.predictive.decision-tree" => decision_tree_script(
            ws,
            &DecisionTreeSettings {
                response: column(s, "response")?,
                classes: flag(s, "classes")?,
                continuous: columns(s, "continuous")?,
                categorical: columns(s, "categorical")?,
                prior: text(s, "prior")?,
                priors: match s.get("priors") {
                    None | Some(Value::Null) => None,
                    Some(_) => Some(numbers(s, "priors")?),
                },
                max_depth: optional_count(s, "maxDepth")?.map(|depth| depth as f64),
                min_split: number(s, "minSplit")?,
                min_leaf: number(s, "minLeaf")?,
                validation: text(s, "validation")?,
                folds: number(s, "folds")?,
                share: number(s, "share")?,
                groups: optional_column(s, "groups")?,
                seed: number(s, "seed")?,
                size: text(s, "size")?,
                leaves: optional_count(s, "leaves")?.map(|leaves| leaves as f64),
            },
            regional,
            natural,
        )?,
        // P11: discriminant analysis.
        "stat.multivariate.discriminant" => discriminant_script(
            ws,
            &DiscriminantSettings {
                groups: column(s, "groups")?,
                predictors: columns(s, "predictors")?,
                method: text(s, "method")?,
                prior: text(s, "prior")?,
                priors: match s.get("priors") {
                    None | Some(Value::Null) => None,
                    Some(_) => Some(numbers(s, "priors")?),
                },
                cross: flag(s, "cross")?,
                every: flag(s, "every")?,
                summary: flag(s, "summary")?,
            },
            regional,
            natural,
        )?,
        // P12: the random forest.
        "stat.predictive.random-forest" => random_forest_script(
            ws,
            &RandomForestSettings {
                response: column(s, "response")?,
                classes: flag(s, "classes")?,
                event: optional_text(s, "event")?,
                continuous: columns(s, "continuous")?,
                categorical: columns(s, "categorical")?,
                groups: optional_column(s, "groups")?,
                trees: count(s, "trees")?,
                tries: optional_count(s, "tries")?,
                min_leaf: optional_count(s, "minLeaf")?,
                prior: text(s, "prior")?,
                validation: text(s, "validation")?,
                folds: count(s, "folds")?,
                share: number(s, "share")?,
                seed: number(s, "seed")?,
            },
            regional,
            natural,
        )?,
        // P12: gradient boosting.
        "stat.predictive.gradient-boosting" => gradient_boosting_script(
            ws,
            &BoostingSettings {
                response: column(s, "response")?,
                classes: flag(s, "classes")?,
                event: optional_text(s, "event")?,
                continuous: columns(s, "continuous")?,
                categorical: columns(s, "categorical")?,
                groups: optional_column(s, "groups")?,
                trees: count(s, "trees")?,
                rate: number(s, "rate")?,
                limit: text(s, "limit")?,
                size: count(s, "size")?,
                min_leaf: count(s, "minLeaf")?,
                sample: number(s, "sample")?,
                tries: nullable(s, "tries")?.map(|tries| tries as usize),
                choose: flag(s, "choose")?,
                validation: text(s, "validation")?,
                folds: count(s, "folds")?,
                share: number(s, "share")?,
                prior: text(s, "prior")?,
                seed: number(s, "seed")? as u64,
            },
            regional,
            natural,
        )?,
        // P12: model comparison.
        "stat.predictive.model-comparison" => model_comparison_script(
            ws,
            &ComparisonSettings {
                response: column(s, "response")?,
                classes: flag(s, "classes")?,
                event: optional_text(s, "event")?,
                continuous: columns(s, "continuous")?,
                categorical: columns(s, "categorical")?,
                groups: optional_column(s, "groups")?,
                candidates: texts(s, "candidates")?,
                measure: text(s, "measure")?,
                folds: count(s, "folds")?,
                alpha: number(s, "alpha")?,
                seed: number(s, "seed")? as u64,
            },
            regional,
            natural,
        )?,
        // P11: factor analysis.
        "stat.multivariate.factor" => factor_script(
            ws,
            &FactorSettings {
                columns: columns(s, "columns")?,
                typed: text(s, "source")? == "matrix",
                n: nullable(s, "n")?,
                matrix: text(s, "matrix")?,
                method: text(s, "method")?,
                factors: nullable(s, "factors")?.map(|k| k.max(0.0) as usize),
                rotation: text(s, "rotation")?,
                gamma: nullable(s, "gamma")?,
                normalize: flag(s, "normalize")?,
                sort: flag(s, "sort")?,
                scores: flag(s, "scores")?,
                residuals: flag(s, "residuals")?,
            },
        )?,
        // P9: principal components and item analysis.
        "stat.multivariate.principal-components" => principal_components_script(
            ws,
            &PrincipalComponentsSettings {
                columns: columns(s, "columns")?,
                matrix: text(s, "matrix")?,
                components: nullable(s, "components")?.map(|k| k.max(0.0) as usize),
                scores: flag(s, "scores")?,
            },
        )?,
        "stat.multivariate.item" => {
            item_analysis_script(ws, &ItemAnalysisSettings { columns: columns(s, "columns")?, standardize: flag(s, "standardize")? })?
        }
        "stat.quality.oee" => {
            let typed = field(s, "numbers")?;
            oee_script(
                ws,
                &OeeSettings {
                    entry: text(s, "entry")?,
                    labels: optional_column(s, "labels")?,
                    planned: optional_column(s, "planned")?,
                    downtime: optional_column(s, "downtime")?,
                    breakdowns: optional_column(s, "breakdowns")?,
                    setups: optional_column(s, "setups")?,
                    small_stops: optional_column(s, "smallStops")?,
                    cycle: optional_column(s, "cycle")?,
                    cycle_value: nullable(s, "cycleValue")?,
                    total: optional_column(s, "total")?,
                    good: optional_column(s, "good")?,
                    startup_rejects: optional_column(s, "startupRejects")?,
                    numbers: OeeNumbers {
                        planned: nullable(typed, "planned")?,
                        downtime: nullable(typed, "downtime")?,
                        breakdowns: nullable(typed, "breakdowns")?,
                        setups: nullable(typed, "setups")?,
                        small_stops: nullable(typed, "smallStops")?,
                        total: nullable(typed, "total")?,
                        good: nullable(typed, "good")?,
                        startup_rejects: nullable(typed, "startupRejects")?,
                    },
                    time_unit: text(s, "timeUnit")?,
                    cycle_unit: text(s, "cycleUnit")?,
                },
            )?
        }
        // P9: cluster observations and cluster variables.
        "stat.multivariate.cluster-observations" | "stat.multivariate.cluster-variables" => {
            let variables = id.ends_with("variables");
            cluster_script(
                ws,
                &ClusterSettings {
                    variables,
                    columns: columns(s, "columns")?,
                    labels: if variables { None } else { optional_column(s, "labels").ok().flatten() },
                    standardize: !variables && flag(s, "standardize")?,
                    distance: text(s, "distance")?,
                    linkage: text(s, "linkage")?,
                    partition: text(s, "partition")?,
                    clusters: number(s, "clusters")?,
                    similarity: nullable(s, "similarity")?,
                },
            )?
        }
        // P9: the correlograms.
        "stat.time-series.autocorrelation" | "stat.time-series.partial-autocorrelation" => correlogram_script(
            ws,
            &CorrelogramSettings { column: column(s, "column")?, lags: nullable(s, "lags")?, difference: number(s, "difference")? },
            id == "stat.time-series.partial-autocorrelation",
        )?,
        "stat.time-series.cross-correlation" => cross_correlation_script(
            ws,
            &CrossCorrelationSettings {
                x: column(s, "x")?,
                y: column(s, "y")?,
                lags: nullable(s, "lags")?,
                difference: number(s, "difference")?,
            },
        )?,
        "stat.dominant-cause.end-count" => end_count_script(
            ws,
            &EndCountSettings {
                first: optional_column(s, "first").ok().flatten(),
                second: optional_column(s, "second").ok().flatten(),
                samples: optional_column(s, "samples").ok().flatten(),
                groups: optional_column(s, "groups").ok().flatten(),
            },
            regional,
            natural,
        )?,
        "stat.dominant-cause.b-vs-c" => b_vs_c_script(
            ws,
            &BVsCSettings { better: column(s, "better")?, current: column(s, "current")?, higher: text(s, "direction")? != "lower" },
        )?,
        "stat.dominant-cause.paired-comparisons" | "stat.dominant-cause.product-process-search" => paired_search_script(
            ws,
            &PairedSearchSettings {
                columns: columns(s, "columns")?,
                status: column(s, "status")?,
                good: text(s, "good")?,
                process: id == "stat.dominant-cause.product-process-search",
            },
            regional,
            natural,
        )?,
        // P11: the mixed effects model.
        "stat.anova.mixed" => {
            let pairs = field(s, "nested")?.as_array().ok_or("The settings' nested is not a list.")?;
            let terms = field(s, "terms")?.as_array().ok_or("The settings' terms is not a list.")?;
            let settings = MixedSettings {
                response: column(s, "response")?,
                fixed: columns(s, "fixed")?,
                random: columns(s, "random")?,
                covariates: columns(s, "covariates")?,
                nested: pairs.iter().map(|pair| Ok((column(pair, "factor")?, column(pair, "within")?))).collect::<Result<_, String>>()?,
                model: text(s, "model")?,
                terms: terms.iter().map(|term| columns(&serde_json::json!({ "terms": term }), "terms")).collect::<Result<_, String>>()?,
                method: text(s, "method")?,
                test: text(s, "test")?,
                means: flag(s, "means")?,
                comparisons: flag(s, "comparisons")?,
                level: number(s, "level")?,
                residuals: flag(s, "residuals")?,
                predict: flag(s, "predict")?,
            };
            mixed_script(ws, &settings, regional, natural)?
        }
        // P11: the expanded gage R&R.
        "stat.quality.gage.expanded" => {
            let pairs = field(s, "nested")?.as_array().ok_or("The settings' nested is not a list.")?;
            let terms = field(s, "terms")?.as_array().ok_or("The settings' terms is not a list.")?;
            let settings = ExpandedSettings {
                part: column(s, "part")?,
                operator: optional_column(s, "operator")?,
                factors: columns(s, "factors")?,
                column: column(s, "column")?,
                fixed: columns(s, "fixed")?,
                process: columns(s, "process")?,
                nested: pairs.iter().map(|pair| Ok((column(pair, "factor")?, column(pair, "within")?))).collect::<Result<_, String>>()?,
                model: text(s, "model")?,
                terms: terms.iter().map(|term| columns(&serde_json::json!({ "terms": term }), "terms")).collect::<Result<_, String>>()?,
                alpha: number(s, "alpha")?,
                multiplier: number(s, "multiplier")?,
                lower: nullable(s, "lower")?,
                upper: nullable(s, "upper")?,
                tolerance: nullable(s, "tolerance")?,
                historical: nullable(s, "historical")?,
            };
            expanded_script(ws, &settings, regional, natural)?
        }
        // P11: test plans, warranty analysis and the stability study.
        "stat.reliability.test-plans" => test_plans_script(&TestPlanSettings { input: s.clone() })?,
        "stat.reliability.stability" => stability_script(
            ws,
            &StabilitySettings {
                response: column(s, "response")?,
                time: column(s, "time")?,
                batch: optional_column(s, "batch")?,
                rest: s.clone(),
            },
            regional,
            natural,
        )?,
        "stat.reliability.warranty" => warranty_script(
            ws,
            &WarrantySettings {
                layout: text(s, "layout")?,
                shipments: optional_column(s, "shipments")?,
                returns: columns(s, "returns")?,
                start: optional_column(s, "start")?,
                end: optional_column(s, "end")?,
                frequency: optional_column(s, "frequency")?,
                rest: s.clone(),
            },
        )?,
        // P9: Winters' method.
        "stat.time-series.winters" => winters_script(
            ws,
            &WintersSettings {
                column: column(s, "column")?,
                length: count(s, "length")?,
                model: text(s, "model")?,
                level: number(s, "level")?,
                trend: number(s, "trend")?,
                seasonal: number(s, "seasonal")?,
                optimize: flag(s, "optimize")?,
                forecasts: count(s, "forecasts")?,
                origin: match field(s, "origin")? {
                    Value::Null => None,
                    _ => Some(count(s, "origin")?),
                },
                confidence: number(s, "confidence")?,
            },
        )?,
        // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
        "stat.time-series.arima" => arima_script(
            ws,
            &ArimaSettings {
                column: column(s, "column")?,
                ar: count(s, "ar")?,
                difference: count(s, "difference")?,
                ma: count(s, "ma")?,
                seasonal_ar: count(s, "seasonalAr")?,
                seasonal_difference: count(s, "seasonalDifference")?,
                seasonal_ma: count(s, "seasonalMa")?,
                period: count(s, "period")?,
                constant: flag(s, "constant")?,
                method: text(s, "method")?,
                start: match field(s, "start")? {
                    Value::Null => None,
                    Value::Array(values) => Some(
                        values
                            .iter()
                            .map(|v| v.as_f64().ok_or("The settings' start is not a list of numbers."))
                            .collect::<Result<_, _>>()?,
                    ),
                    _ => return Err("The settings' start is not a list of numbers.".to_owned()),
                },
                forecasts: count(s, "forecasts")?,
                origin: optional_count(s, "origin")?,
                confidence: number(s, "confidence")?,
                residuals: flag(s, "residuals")?,
            },
        )?,
        "stat.time-series.best-arima" => best_arima_script(
            ws,
            &BestArimaSettings {
                column: column(s, "column")?,
                difference: count(s, "difference")?,
                seasonal_difference: count(s, "seasonalDifference")?,
                period: count(s, "period")?,
                most_ar: count(s, "mostAr")?,
                most_ma: count(s, "mostMa")?,
                most_seasonal_ar: count(s, "mostSeasonalAr")?,
                most_seasonal_ma: count(s, "mostSeasonalMa")?,
                most_terms: count(s, "mostTerms")?,
                constant: text(s, "constant")?,
                criterion: text(s, "criterion")?,
                forecasts: count(s, "forecasts")?,
                origin: optional_count(s, "origin")?,
                confidence: number(s, "confidence")?,
                residuals: flag(s, "residuals")?,
            },
        )?,
        "stat.time-series.dickey-fuller" => dickey_fuller_script(
            ws,
            &DickeyFullerSettings {
                column: column(s, "column")?,
                terms: text(s, "terms")?,
                choice: text(s, "choice")?,
                lags: optional_count(s, "lags")?,
                difference: count(s, "difference")?,
                alpha: number(s, "alpha")?,
            },
        )?,
        // P11: the distribution analysis of life data.
        "stat.reliability.distribution" => life_distribution_script(
            ws,
            &LifeDistributionSettings {
                time: column(s, "time")?,
                end: optional_column(s, "end")?,
                status: optional_column(s, "status")?,
                censored: optional_text(s, "censored")?,
                stop_time: nullable(s, "stopTime")?,
                stop_failures: match field(s, "stopFailures")? {
                    Value::Null => None,
                    _ => Some(count(s, "stopFailures")?),
                },
                frequencies: optional_column(s, "frequencies")?,
                group: optional_column(s, "group")?,
                mode: optional_column(s, "mode")?,
                analysis: text(s, "analysis")?,
                distribution: text(s, "distribution")?,
                distributions: field(s, "distributions")?
                    .as_array()
                    .ok_or("The settings' distributions is not a list.")?
                    .iter()
                    .map(|id| id.as_str().map(str::to_owned).ok_or("The settings' distributions holds something other than text."))
                    .collect::<Result<_, _>>()?,
                method: text(s, "method")?,
                assumed: nullable(s, "assumed")?,
                positions: text(s, "positions")?,
                estimate: text(s, "estimate")?,
                cuts: numbers(s, "cuts")?,
                percents: numbers(s, "percents")?,
                times: numbers(s, "times")?,
                confidence: number(s, "confidence")?,
            },
            regional,
            natural,
        )?,
        // P11: accelerated life testing, regression with life data and probit analysis.
        "stat.reliability.accelerated-life" => {
            let mut stresses =
                vec![AltStress { column: column(s, "stress")?, relation: text(s, "relation")?, design: numbers(s, "design")? }];
            if let Some(second) = optional_column(s, "stress2")? {
                stresses.push(AltStress { column: second, relation: text(s, "relation2")?, design: numbers(s, "design2")? });
            }
            let settings = AltSettings {
                life: life_columns(s)?,
                family: text(s, "family")?,
                stresses,
                interaction: flag(s, "interaction")?,
                given: nullable(s, "given")?,
                percents: numbers(s, "percents")?,
                survival_at: numbers(s, "survivalAt")?,
                level: number(s, "level")?,
                residuals: flag(s, "residuals")?,
            };
            accelerated_life_script(ws, &settings)?
        }
        "stat.reliability.life-regression" => {
            let settings = LifeRegressionSettings {
                life: life_columns(s)?,
                family: text(s, "family")?,
                continuous: columns(s, "continuous")?,
                categorical: columns(s, "categorical")?,
                model: text(s, "model")?,
                given: nullable(s, "given")?,
                percents: numbers(s, "percents")?,
                survival_at: numbers(s, "survivalAt")?,
                level: number(s, "level")?,
                predict: flag(s, "predict")?,
                residuals: flag(s, "residuals")?,
            };
            life_regression_script(ws, &settings, regional, natural)?
        }
        "stat.reliability.probit" => {
            let settings = ProbitSettings {
                response: column(s, "response")?,
                trials: optional_column(s, "trials")?,
                event: optional_text(s, "event")?,
                stress: column(s, "stress")?,
                group: optional_column(s, "group")?,
                family: text(s, "family")?,
                natural: number(s, "natural")?,
                estimate_natural: flag(s, "estimateNatural")?,
                percents: numbers(s, "percents")?,
                stresses: numbers(s, "stresses")?,
                level: number(s, "level")?,
            };
            probit_script(ws, &settings, regional, natural)?
        }
        "stat.quality.multi-vari" | "stat.quality.variability" => {
            let variability = id == "stat.quality.variability";
            let settings = VariationSettings {
                response: column(s, "response")?,
                factors: columns(s, "factors")?,
                center: if variability { "mean".to_owned() } else { text(s, "center")? },
                model: if variability { text(s, "model")? } else { "nested".to_owned() },
                sd_chart: variability && flag(s, "sdChart")?,
            };
            variation_script(ws, &settings, variability, regional, natural)?
        }
        "stat.dominant-cause.measurement-agreement" => agreement_script(
            ws,
            &AgreementSettings {
                first: column(s, "first")?,
                second: column(s, "second")?,
                band: text(s, "band")?,
                level: number(s, "level")?,
                guide: number(s, "guide")?,
            },
        )?,
        // P9: trend analysis and decomposition.
        "stat.time-series.trend" => trend_script(
            ws,
            &TrendSettings {
                column: column(s, "column")?,
                model: text(s, "model")?,
                forecasts: number(s, "forecasts")?,
                origin: nullable(s, "origin")?,
            },
        )?,
        "stat.time-series.decomposition" => decomposition_script(
            ws,
            &DecompositionSettings {
                column: column(s, "column")?,
                length: number(s, "length")?,
                model: text(s, "model")?,
                components: text(s, "components")?,
                first: number(s, "first")?,
                forecasts: number(s, "forecasts")?,
                origin: nullable(s, "origin")?,
            },
        )?,
        "stat.time-series.moving-average" | "stat.time-series.single-exponential" | "stat.time-series.double-exponential" => {
            let method = match id {
                "stat.time-series.moving-average" => "moving-average",
                "stat.time-series.double-exponential" => "double",
                _ => "single",
            };
            let whole = |key: &str| -> Result<usize, String> {
                match number(s, key)? {
                    x if x >= 0.0 && x.fract() == 0.0 && x < 1e15 => Ok(x as usize),
                    _ => Err(format!("The settings' {key} is not a whole number.")),
                }
            };
            let moving = method == "moving-average";
            smoothing_script(
                ws,
                &SmoothingSettings {
                    method: method.to_owned(),
                    column: column(s, "column")?,
                    length: if moving { whole("length")? } else { 0 },
                    centered: moving && flag(s, "centered")?,
                    optimal: !moving && flag(s, "optimal")?,
                    alpha: if moving { 0.0 } else { number(s, "alpha")? },
                    gamma: if method == "double" { number(s, "gamma")? } else { 0.0 },
                    forecasts: whole("forecasts")?,
                    origin: match field(s, "origin")? {
                        Value::Null => None,
                        _ => Some(whole("origin")?),
                    },
                },
            )?
        }
        "stat.dominant-cause.tolerance-parallelogram" => parallelogram_script(
            ws,
            &ParallelogramSettings {
                x: column(s, "x")?,
                y: column(s, "y")?,
                lsl: nullable(s, "lsl")?,
                usl: nullable(s, "usl")?,
                band: text(s, "band")?,
                k: number(s, "k")?,
                level: number(s, "level")?,
            },
        )?,
        // P10: the Assistant's report cards.
        _ if id.starts_with("assistant.") => super::assistant::assistant_script(id, ws, s, regional, natural)?,
        _ if id.starts_with("stat.control-charts.") && ANALYSES.iter().any(|(known, _)| *known == id) => {
            let kind = id.rsplit('.').next().unwrap_or_default();
            let built = control_chart_script(ws, &chart_settings(kind, s)?, regional);
            return Ok((built, format!("stat.control-charts.{}.{kind}", family_of(kind))));
        }
        _ => return Err(format!("Unknown analysis: {id}")),
    };
    Ok((built, id.to_owned()))
}

/// v1's `AnalysisRun`: the Python (Show code), the Rust engine's command and input, the file name
/// for "Download .py", what the run needs to run again (`source`, its fields in v1's order, since it
/// goes into project files as it is), and what its result is read with (`meta`).
#[derive(Clone, Debug, PartialEq)]
pub struct AnalysisRun {
    pub id: String,
    pub script: PythonScript,
    /// The Rust engine's command and its input.
    pub command: String,
    pub input: Value,
    pub file_name: &'static str,
    pub source: Js,
    pub meta: Value,
}

impl AnalysisRun {
    /// `run.read(value)`: the result from the engine's output, or `None` if it is not what the
    /// script returns.
    pub fn read(&self, value: Option<&Js>) -> Option<Js> {
        read(&self.id, &from_serde(&self.meta), value)
    }

    /// `finishedStatus(run, value)`.
    pub fn finished_status(&self, value: Option<&Js>) -> Js {
        finished_status(&self.id, &from_serde(&self.meta), value)
    }

    /// The run as JSON: `{script, rust, fileName, source}`, and the builder's `meta`.
    pub fn to_json(&self) -> Value {
        json!({
            "script": self.script,
            "rust": { "command": self.command, "input": self.input },
            "fileName": self.file_name,
            "source": to_serde(&self.source),
            "meta": self.meta,
        })
    }
}

/// `analysisRun`: the run of an analysis with these settings on this worksheet, with what it needs
/// to run again.
pub fn analysis_run(
    id: &str,
    worksheet: &Worksheet,
    settings: &Value,
    regional: Regional,
    natural: Natural,
) -> Result<AnalysisRun, String> {
    let file_name =
        ANALYSES.iter().find(|(known, _)| *known == id).map(|(_, file)| *file).ok_or_else(|| format!("Unknown analysis: {id}"))?;
    let (json, refs) = write_settings(id, &from_serde(settings), worksheet).ok_or_else(|| format!("Unknown analysis: {id}"))?;
    let data = data_fingerprint(worksheet, &refs).unwrap_or_default();
    let (built, command) = build(id, worksheet, settings, regional, natural)?;
    let source = Js::Object(vec![
        ("settings".to_owned(), json),
        ("columns".to_owned(), Js::Array(refs.into_iter().map(Js::String).collect())),
        ("data".to_owned(), Js::String(data)),
    ]);
    Ok(AnalysisRun { id: id.to_owned(), script: built.script, command, input: built.input, file_name, source, meta: built.meta })
}

/// v1's `Rerun`.
pub enum Rerun {
    Run(Box<AnalysisRun>),
    Missing(Vec<String>),
    Invalid,
}

/// `rerun`: the run of a result's saved settings on the worksheet as it is now, its columns found by
/// name; or the columns the worksheet lacks; or invalid, for settings that are not of the command's
/// shape or break its rules.
pub fn rerun(id: &str, saved: &Js, worksheet: &Worksheet, regional: Regional, natural: Natural) -> Result<Rerun, String> {
    if !ANALYSES.iter().any(|(known, _)| *known == id) {
        return Err(format!("Unknown analysis: {id}"));
    }
    Ok(match read_settings(id, saved, worksheet) {
        Reading::Settings(settings) => Rerun::Run(Box::new(analysis_run(id, worksheet, &to_serde(&settings), regional, natural)?)),
        Reading::Wrong { missing, .. } if !missing.is_empty() => Rerun::Missing(missing),
        Reading::Wrong { .. } => Rerun::Invalid,
    })
}
