//! The views and drawings of Graph › Scatterplot, Matrix plot and Bubble plot, as v1's
//! `src/analyses/relationGraphs.test.ts` checked them, from results built here (their numbers are
//! held to NIST's Norris data and textbook values in `relation_graphs` of statlab-engine).

mod common;

use common::{checks, en, es, view, with};
use serde_json::{Value, json};
use statlab_report::charts::scatter::{MarkerSymbol, group_style, key_sizes};
use statlab_report::charts::shapes::{ColorRole, Kind};
use statlab_report::i18n::Lang;
use std::collections::BTreeSet;

/// y = 0.05 + 1.99x through (1, 2.1), (2, 3.9), (3, 6.2), (4, 7.8), (5, 10.1): Sxx = 10,
/// Sxy = 19.9, Syy = 39.708, SSE = 0.107.
fn fit() -> Value {
    json!({ "r": 19.9 / (10.0_f64 * 39.708).sqrt(), "intercept": 0.05, "slope": 1.99, "s": (0.107_f64 / 3.0).sqrt(), "rsq": 39.601 / 39.708 })
}

fn plain() -> Value {
    json!({ "kind": "scatterplot", "groupName": null, "line": "linear", "pairs": [{
        "y": { "name": "Strength", "decimals": 1 }, "x": { "name": "Temp", "decimals": 0 }, "missing": 1,
        "groups": [{ "group": null, "x": [1, 2, 3, 4, 5], "y": [2.1, 3.9, 6.2, 7.8, 10.1], "fit": fit() }],
    }] })
}

fn grouped() -> Value {
    json!({ "kind": "scatterplot", "groupName": "Mold", "line": "connect", "pairs": [{
        "y": { "name": "Strength", "decimals": 1 }, "x": { "name": "Temp", "decimals": 0 }, "missing": 0,
        "groups": [
            { "group": "M1", "x": [1, 2, 3], "y": [2.1, 3.9, 6.2], "fit": { "r": 0.99, "intercept": 0, "slope": 2.05, "s": 0.2, "rsq": 0.98 } },
            { "group": "M2", "x": [5, 4], "y": [7.8, 7.8], "fit": { "r": null, "intercept": 7.8, "slope": 0, "s": null, "rsq": null } },
        ],
    }] })
}

fn fill_of(kind: &Kind) -> Option<ColorRole> {
    match kind {
        Kind::Circle { fill, .. } => *fill,
        Kind::Polygon { fill, .. } => Some(*fill),
        _ => None,
    }
}

fn color_of(kind: &Kind) -> Option<ColorRole> {
    match kind {
        Kind::Line { color, .. } | Kind::Circle { color, .. } | Kind::Path { color, .. } | Kind::Polygon { color, .. } => Some(*color),
        _ => None,
    }
}

#[test]
fn the_scatterplot_passes_the_project_file_check_when_whole_and_only_then() {
    assert!(checks(&plain()));
    assert!(checks(&grouped()));
    assert!(!checks(&with(&plain(), json!({ "line": "quadratic" }))));
    let pair = &plain()["pairs"][0];
    let short = with(pair, json!({ "groups": [with(&pair["groups"][0], json!({ "y": [1, 2] }))] }));
    assert!(!checks(&with(&plain(), json!({ "pairs": [short] }))));
}

#[test]
fn the_scatterplot_reads_the_correlation_and_the_least_squares_line_in_words_and_in_the_subtitle() {
    let shown = en(&plain());
    assert_eq!(shown.captions[0].as_deref(), Some("Correlation and least-squares line"));
    assert_eq!(shown.tables[0].rows, [["Strength", "Temp", "5", "0.999", "0.050000", "1.9900", "0.189", "99.7%"]]);
    assert_eq!(
        shown.explain[0],
        "5 points of Strength against Temp. r = 0.999: a very strong positive straight-line relationship. The least-squares line is Strength = 0.05 + 1.99 Temp: on average, Strength changes by 1.99 for each unit increase in Temp. It accounts for 99.7% of the variation in Strength, and the points scatter around it with a standard deviation of 0.189. 1 row was left out for a missing value."
    );
    let graph = &shown.graphs[0];
    assert_eq!(graph.title, "Scatterplot of Strength vs Temp");
    assert_eq!(graph.texts("subtitle"), ["Strength = 0.05 + 1.99 Temp · S 0.189 · R-sq 99.7%"]);
    assert_eq!(graph.shapes("point").len(), 5);
    assert_eq!(graph.shapes("point")[0].tip.as_deref(), Some("Temp: 1, Strength: 2.1"));
    assert_eq!(graph.shapes("fit").len(), 1);
    assert!(graph.shapes("legend").is_empty());
    assert_eq!(graph.label, "Scatterplot of Strength vs Temp: 5 points, r = 0.999.");
    assert_eq!(shown.glossary, ["r", "Least-squares line", "R-sq", "S"]);
}

#[test]
fn the_scatterplot_marks_groups_with_colors_and_symbols_and_joins_each_groups_points_in_x_order() {
    let shown = en(&grouped());
    assert_eq!(shown.captions[0].as_deref(), Some("Correlation"));
    assert_eq!(shown.tables[0].rows, [["Strength", "Temp", "M1", "3", "0.990"], ["Strength", "Temp", "M2", "2", "*"]]);
    assert_eq!(
        shown.explain[0],
        "3 points of Strength against Temp for M1. r = 0.990: a very strong positive straight-line relationship. 2 points of Strength against Temp for M2. Their correlation is undefined, since one of the two never changes."
    );
    let graph = &shown.graphs[0];
    assert!(graph.texts("subtitle").is_empty());
    let legend: Vec<_> = graph.shapes("legend").iter().map(|shape| fill_of(&shape.kind)).collect();
    assert_eq!(legend, [Some(group_style(0).0), Some(group_style(1).0)]);
    let connect = graph.shapes("connect");
    assert_eq!(connect.len(), 2);
    // M2's points come as x = 5, 4 and are joined from 4 to 5.
    let Kind::Path { points, .. } = &connect[1].kind else { panic!("{:?}", connect[1]) };
    assert!(points[0][0] < points[1][0]);
    assert_eq!(
        graph.key.as_deref(),
        Some(
            "Each point is one row of the worksheet. The line joins the points from the smallest x to the largest. Colors and symbols mark the groups of Mold."
        )
    );
}

#[test]
fn the_fifth_group_gets_the_first_color_with_a_new_symbol() {
    assert_eq!(group_style(4), (group_style(0).0, MarkerSymbol::Square));
    assert_eq!(group_style(9).1, MarkerSymbol::Triangle);
}

#[test]
fn the_scatterplot_speaks_spanish_with_decimal_commas() {
    let shown = es(&plain());
    assert!(shown.explain[0].contains(
        "La recta de mínimos cuadrados es Strength = 0,05 + 1,99 Temp: en promedio, Strength cambia 1,99 por cada unidad que aumenta Temp."
    ));
    assert_eq!(shown.graphs[0].title, "Gráfica de dispersión de Strength vs. Temp");
    assert_eq!(shown.graphs[0].shapes("point")[0].tip.as_deref(), Some("Temp: 1; Strength: 2,1"));
}

fn matrix() -> Value {
    json!({
        "kind": "matrix-plot", "layout": "full", "line": false, "groupName": null, "groupNames": [], "groups": null,
        "variables": [
            { "name": "A", "decimals": 0, "values": [1, 2, 3, 4, 5] },
            { "name": "B", "decimals": 1, "values": [2.1, 3.9, 6.2, 7.8, 10.1] },
            { "name": "C", "decimals": 0, "values": [5, 3, 4, 1, null] },
        ],
        "r": [[1, 0.999, -0.8], [0.999, 1, -0.79], [-0.8, -0.79, 1]],
        "n": [[5, 5, 4], [5, 5, 4], [4, 4, 4]],
        "fits": null,
    })
}

#[test]
fn the_matrix_plot_passes_the_project_file_check_when_whole_and_only_then() {
    let matrix = matrix();
    assert!(checks(&matrix));
    assert!(!checks(&with(&matrix, json!({ "r": [[0.999, 1, -0.79], [-0.8, -0.79, 1]] }))));
    assert!(!checks(&with(&matrix, json!({ "groups": [0, 0, 1, 1, 1], "groupNames": ["x"] }))));
    let fits = json!([[null, [fit()], [fit()]], [[fit()], null, [fit()]], [[fit()], [fit()], null]]);
    assert!(checks(&with(&matrix, json!({ "line": true, "fits": fits }))));
}

#[test]
fn the_matrix_plot_tabulates_the_correlations_below_the_diagonal_and_names_the_closest_pair_in_column_order() {
    let shown = en(&matrix());
    assert_eq!(shown.captions[0].as_deref(), Some("Pearson correlations (rows with both values)"));
    assert_eq!(shown.tables[0].head, ["", "A", "B"]);
    assert_eq!(shown.tables[0].rows, [["B", "0.999", ""], ["C", "-0.800", "-0.790"]]);
    // C has a missing value, so the pairs have different counts and get their own table.
    assert_eq!(shown.tables[1].rows, [["B", "5", ""], ["C", "4", "4"]]);
    assert_eq!(
        shown.explain[0],
        "A and B are the most closely related pair. r = 0.999: a very strong positive straight-line relationship. Other pairs with |r| of 0.5 or more: A – C (r = -0.80), B – C (r = -0.79)."
    );
}

#[test]
fn the_matrix_plot_draws_a_panel_for_every_pair_both_ways_or_each_pair_once() {
    let full = &en(&matrix()).graphs[0];
    assert_eq!(full.shapes("panel").len(), 6);
    assert_eq!(full.texts("name"), ["A", "B", "C"]);
    // C's missing value leaves 4 points in its panels; the others have 5.
    assert_eq!(full.shapes("point").len(), 5 + 4 + 5 + 4 + 4 + 4);
    assert_eq!(full.label, "Matrix plot of A, B, C: 3 variables in 6 panels.");
    let lower = &en(&with(&matrix(), json!({ "layout": "lower" }))).graphs[0];
    assert_eq!(lower.shapes("panel").len(), 3);
    assert_eq!(lower.label, "Matrix plot of A, B, C: 3 variables in 3 panels.");
    assert_eq!(lower.shapes("point")[0].tip.as_deref(), Some("B: 2.1, A: 1"));
}

#[test]
fn the_matrix_plot_colors_the_points_and_lines_by_group_and_draws_one_line_per_group() {
    // Level lines at each group's mean of the row variable, so every line lies inside its panel.
    let level = |intercept: f64| json!({ "r": 0, "intercept": intercept, "slope": 0, "s": 1, "rsq": 0 });
    let means = [[2.0, 4.5], [4.0667, 8.95], [4.0, 1.0]];
    let fits: Vec<Value> = (0..3)
        .map(|i| {
            Value::Array(
                (0..3).map(|j| if i == j { Value::Null } else { Value::Array(means[i].iter().map(|m| level(*m)).collect()) }).collect(),
            )
        })
        .collect();
    let grouped = with(
        &matrix(),
        json!({ "line": true, "groupName": "Shift", "groupNames": ["Day", "Night"], "groups": [0, 0, 0, 1, 1], "fits": fits }),
    );
    let shown = en(&grouped);
    let graph = &shown.graphs[0];
    assert_eq!(graph.shapes("legend").len(), 2);
    // Both groups in the A–B panels; only Day in C's, as Night has a single complete pair there.
    assert_eq!(graph.shapes("fit").len(), 2 * 2 + 4);
    let colors: BTreeSet<_> = graph.shapes("fit").iter().map(|shape| format!("{:?}", color_of(&shape.kind))).collect();
    assert_eq!(colors, [format!("{:?}", Some(group_style(0).0)), format!("{:?}", Some(group_style(1).0))].into_iter().collect());
    assert_eq!(graph.title, "Matrix plot of A, B, C by Shift");
    assert!(graph.key.as_deref().unwrap().contains("Lines are least-squares lines. Colors and symbols mark the groups of Shift."));
}

fn stats(name: &str, decimals: u32, mean: f64, stdev: f64, minimum: f64, maximum: f64) -> Value {
    json!({ "name": name, "decimals": decimals, "mean": mean, "stdev": stdev, "minimum": minimum, "maximum": maximum })
}

fn bubbles() -> Value {
    json!({
        "kind": "bubble-plot",
        "y": stats("Scrap", 1, 3.0, 1.0, 2.0, 4.0), "x": stats("Speed", 0, 20.0, 10.0, 10.0, 30.0), "size": stats("Cost", 0, 200.0, 100.0, 100.0, 300.0),
        "groupName": null, "groupNames": [], "labelName": "Press",
        "points": [
            { "x": 10, "y": 2, "size": 100, "group": null, "label": "P1" },
            { "x": 20, "y": 3, "size": 200, "group": null, "label": "P2" },
            { "x": 30, "y": 4, "size": 300, "group": null, "label": "P3" },
        ],
        "missing": 1, "negative": 1, "r": 1,
    })
}

fn points_with(result: &Value, change: impl Fn(usize, &Value) -> Value) -> Vec<Value> {
    result["points"].as_array().unwrap().iter().enumerate().map(|(i, point)| with(point, change(i, point))).collect()
}

#[test]
fn the_bubble_plot_passes_the_project_file_check_when_whole_and_only_then() {
    let bubbles = bubbles();
    assert!(checks(&bubbles));
    assert!(!checks(&with(&bubbles, json!({ "points": [with(&bubbles["points"][0], json!({ "group": 0 }))] }))));
    assert!(!checks(&with(&bubbles, json!({ "negative": -1 }))));
}

fn radius(kind: &Kind) -> f64 {
    let Kind::Circle { r, .. } = kind else { panic!("{kind:?}") };
    *r
}

#[test]
fn a_bubbles_area_not_its_radius_is_proportional_to_the_size() {
    let shown = en(&bubbles());
    let graph = &shown.graphs[0];
    let circles = graph.shapes("bubble");
    assert_eq!(circles.len(), 3);
    // Drawn largest first, so the small ones stay visible on top.
    let tips: Vec<_> = circles.iter().map(|shape| shape.tip.as_deref().unwrap()).collect();
    assert_eq!(
        tips,
        ["Speed: 30, Scrap: 4.0, Cost: 300 (P3)", "Speed: 20, Scrap: 3.0, Cost: 200 (P2)", "Speed: 10, Scrap: 2.0, Cost: 100 (P1)"]
    );
    assert!(((radius(&circles[0].kind) / radius(&circles[2].kind)).powi(2) - 3.0).abs() < 1e-10);
    assert_eq!(graph.texts("bubble-label"), ["P3", "P2", "P1"]);
    assert_eq!(graph.texts("subtitle"), ["Bubble area proportional to Cost"]);
    // The size key's circles match bubbles of their sizes.
    let key: Vec<f64> = graph
        .shapes("size-key")
        .iter()
        .filter(|shape| matches!(shape.kind, Kind::Circle { .. }))
        .map(|shape| radius(&shape.kind))
        .collect();
    assert_eq!(key, circles.iter().map(|shape| radius(&shape.kind)).collect::<Vec<_>>());
    assert_eq!(key_sizes(300.0), [300.0, 200.0, 100.0]);
}

#[test]
fn the_bubble_plot_says_which_bubbles_are_largest_and_what_was_left_out() {
    let shown = en(&bubbles());
    assert_eq!(shown.captions[0].as_deref(), Some("The plotted bubbles"));
    let firsts: Vec<_> = shown.tables[0].rows.iter().map(|row| row[0].as_str()).collect();
    assert_eq!(firsts, ["Speed", "Scrap", "Cost"]);
    assert_eq!(
        shown.explain[0],
        "3 bubbles. For Speed and Scrap, r = 1.000: a very strong positive straight-line relationship. The largest bubble is P3 (Cost 300) and the smallest P1 (Cost 100). 1 row was left out for a missing value. 1 row with a negative size was left out: an area cannot be negative."
    );
    let unnamed = with(&bubbles(), json!({ "labelName": null, "points": points_with(&bubbles(), |_, _| json!({ "label": null })) }));
    let shown = view(&unnamed, common::comma(), Lang::Es);
    assert!(shown.explain[0].contains("La burbuja más grande es la burbuja en (30; 4,0) (Cost 300)"), "{}", shown.explain[0]);
}

#[test]
fn the_bubble_plot_colors_bubbles_by_group_with_circles_in_the_legend() {
    let points = points_with(&bubbles(), |i, _| json!({ "group": if i < 2 { 0 } else { 1 } }));
    let grouped = with(&bubbles(), json!({ "groupName": "Plant", "groupNames": ["North", "South"], "points": points }));
    let shown = en(&grouped);
    let graph = &shown.graphs[0];
    assert!(graph.shapes("legend").iter().all(|shape| matches!(shape.kind, Kind::Circle { .. })));
    let colors: BTreeSet<_> = graph.shapes("bubble").iter().map(|shape| format!("{:?}", color_of(&shape.kind))).collect();
    assert_eq!(colors, [format!("{:?}", Some(group_style(0).0)), format!("{:?}", Some(group_style(1).0))].into_iter().collect());
}
