//! Charts as shapes (`src/charts/`), each module a translation of its TypeScript.

pub mod axes;
pub mod bar_chart;
// P10: the binned scatterplot.
pub mod binned;
pub mod capability;
pub mod category_map;
pub mod control_chart;
pub mod correlation_map;
pub mod dendrogram;
pub mod distribution_plot;
pub mod dotplot;
pub mod effects_plot;
pub mod fishbone;
pub mod geometry;
pub mod groups;
pub mod heatmap;
pub mod histogram;
pub mod levels;
pub mod matrix_plot;
pub mod means_plot;
pub mod panels;
// P10: the parallel coordinates plot.
pub mod parallel;
pub mod pareto;
pub mod pie_chart;
pub mod power_curve;
pub mod pre_control;
// P9: the correlogram of autocorrelation, partial autocorrelation and cross correlation.
pub mod correlogram;
pub mod probability_plot;
pub mod scatter;
pub mod shapes;
pub mod summary_plot;
pub mod surface_plot;
// P10: graphs of many thousands of points draw only what can be seen.
pub mod thin;
pub mod time_series;
pub mod variation_plot;
// P10: the wafer plot.
pub mod wafer;
