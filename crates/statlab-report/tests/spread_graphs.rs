//! The views and drawings of Graph › Dotplot and Graph › Interval plot, as v1's
//! `src/analyses/spreadGraphs.test.ts` checked them, from results built here (their numbers are
//! held to NIST and textbook values in `spread_graphs` of statlab-engine).

mod common;

use common::{checks, en, es, with};
use serde_json::{Value, json};
use statlab_report::charts::axes::Decimal;
use statlab_report::charts::dotplot::{DotStacks, DotplotInput, dotplot_drawing};
use statlab_report::charts::shapes::Kind;
use std::collections::BTreeMap;

fn gap() -> Value {
    json!({ "kind": "dotplot", "groupName": null, "width": 0.1, "rows": [
        { "variable": "Gap", "group": null, "decimals": 1, "n": 5, "missing": 1, "mean": 1.38, "stdev": 0.164317, "minimum": 1.2, "median": 1.3, "maximum": 1.6, "centers": [1.2, 1.3, 1.5, 1.6], "counts": [1, 2, 1, 1] },
    ] })
}

fn by_shift() -> Value {
    json!({ "kind": "dotplot", "groupName": "Shift", "width": 0.1, "rows": [
        { "variable": "Gap", "group": "A", "decimals": 1, "n": 3, "missing": 0, "mean": 1.3, "stdev": 0.1, "minimum": 1.2, "median": 1.3, "maximum": 1.4, "centers": [1.2, 1.3, 1.4], "counts": [1, 1, 1] },
        { "variable": "Gap", "group": "B", "decimals": 1, "n": 2, "missing": 0, "mean": 1.55, "stdev": 0.0707107, "minimum": 1.5, "median": 1.55, "maximum": 1.6, "centers": [1.5, 1.6], "counts": [1, 1] },
    ] })
}

/// The result with its first row changed.
fn first_row(result: &Value, change: Value) -> Value {
    with(result, json!({ "rows": [with(&result["rows"][0], change)] }))
}

/// A circle's (cx, cy, r).
fn circle(kind: &Kind) -> (f64, f64, f64) {
    let Kind::Circle { cx, cy, r, .. } = kind else { panic!("{kind:?}") };
    (*cx, *cy, *r)
}

#[test]
fn the_dotplot_passes_the_project_file_check_when_whole_and_only_then() {
    assert!(checks(&gap()));
    assert!(checks(&by_shift()));
    assert!(!checks(&with(&gap(), json!({ "width": 0 }))));
    assert!(!checks(&first_row(&gap(), json!({ "counts": [1, 2, 1] }))));
    assert!(!checks(&first_row(&gap(), json!({ "counts": [1, 0, 1, 1] }))));
}

#[test]
fn the_dotplot_stacks_one_dot_per_value_at_the_datas_resolution_and_says_so() {
    let shown = en(&gap());
    assert_eq!(shown.tables[0].rows, [["Gap", "5", "1", "1.380", "0.164", "1.200", "1.300", "1.600"]]);
    assert_eq!(
        shown.explain,
        [
            "Gap: 5 values from 1.2 to 1.6, with median 1.300; the tallest stack holds 2 values at 1.3. 1 empty cell was left out.",
            "Dots stack in intervals of 0.1, the finest step the data are recorded to, so each possible value has its own column. Regular columns with empty ones between them come from rounding or a coarse gage, not from the process.",
        ]
    );
    let graph = &shown.graphs[0];
    assert_eq!(graph.title, "Dotplot of Gap");
    assert_eq!(graph.key.as_deref(), Some("Each dot is one value; values in the same interval, 0.1 wide, stack up."));
    let dots = graph.shapes("dot");
    assert_eq!(dots.len(), 5);
    // The two values at 1.3 stack in one column, one above the other.
    let at13: Vec<_> = dots.iter().filter(|dot| dot.tip.as_deref() == Some("Gap: 2 values at 1.3")).map(|dot| circle(&dot.kind)).collect();
    assert_eq!(at13.len(), 2);
    assert_eq!(at13[0].0, at13[1].0);
    assert!(at13[0].1 > at13[1].1);
    assert_eq!(dots[0].tip.as_deref(), Some("Gap: 1 value at 1.2"));
    // One row: no row labels.
    assert!(graph.shapes("row-label").is_empty());
}

#[test]
fn the_dotplot_gives_each_group_a_labelled_row_on_one_scale_and_compares_their_medians() {
    let shown = en(&by_shift());
    assert_eq!(shown.tables[0].head[..3], ["Variable", "Shift", "N"]);
    assert_eq!(
        shown.explain[0],
        "Gap, A: 3 values from 1.2 to 1.4, with median 1.300; no two share an interval. Gap, B: 2 values from 1.5 to 1.6, with median 1.550; no two share an interval. The medians run from 1.300 (A) to 1.550 (B)."
    );
    let graph = &shown.graphs[0];
    assert_eq!(graph.title, "Dotplot of Gap by Shift");
    assert_eq!(graph.texts("row-label"), ["A", "B"]);
    assert_eq!(graph.shapes("row-line").len(), 1);
    assert_eq!(graph.label, "Dotplot of Gap by Shift. A: 3 values from 1.2 to 1.4; B: 2 values from 1.5 to 1.6.");
}

#[test]
fn a_dot_stands_for_several_values_when_a_stack_would_not_fit() {
    let centers: Vec<f64> = (0..21).map(f64::from).collect();
    let counts: Vec<f64> = centers.iter().map(|c| if *c == 10.0 { 200.0 } else { 3.0 }).collect();
    let tip = |_: f64, _: f64| String::new();
    let (drawing, per_dot) = dotplot_drawing(&DotplotInput {
        title: "T".into(),
        x_title: "X".into(),
        label: "L".into(),
        width: 1.0,
        rows: vec![DotStacks { name: "X".into(), centers: centers.clone(), counts: counts.clone(), tip: &tip }],
        decimal: Decimal::Point,
    });
    assert!(per_dot > 1.0);
    // The tallest stack fits the plot.
    let dots: Vec<_> = drawing.shapes.iter().filter(|shape| shape.is_part("dot")).map(|shape| circle(&shape.kind)).collect();
    assert!(dots.iter().map(|(_, cy, r)| cy - r).fold(f64::INFINITY, f64::min) > 30.0);
    let mut columns: BTreeMap<u64, usize> = BTreeMap::new();
    for (cx, _, _) in &dots {
        *columns.entry(cx.to_bits()).or_default() += 1;
    }
    assert_eq!(*columns.values().max().unwrap() as f64, (200.0 / per_dot).ceil());
    let result = json!({ "kind": "dotplot", "groupName": null, "width": 1, "rows": [
        { "variable": "X", "group": null, "decimals": 0, "n": 260, "missing": 0, "mean": 10, "stdev": 3, "minimum": 0, "median": 10, "maximum": 20, "centers": centers, "counts": counts },
    ] });
    assert_eq!(
        en(&result).graphs[0].key,
        Some(format!("Each dot stands for up to {per_dot} values; values in the same interval, 1 wide, stack up."))
    );
}

#[test]
fn the_dotplot_says_when_the_intervals_are_wider_than_the_datas_resolution_in_spanish_too() {
    let wide = first_row(&with(&gap(), json!({ "width": 0.5 })), json!({ "decimals": 2, "centers": [1, 1.5], "counts": [2, 3] }));
    let shown = es(&wide);
    assert_eq!(
        shown.explain[1],
        "Los puntos se apilan en intervalos de 0,5, así que valores más cercanos que eso pueden compartir columna."
    );
    assert_eq!(shown.graphs[0].title, "Gráfica de puntos de Gap");
    assert_eq!(shown.glossary, ["Gráfica de puntos", "Ancho del intervalo", "Mediana"]);
}

fn ci() -> Value {
    json!({ "kind": "interval-plot", "groupName": "Line", "bars": "ci", "level": 95, "pooled": null, "showData": true, "rows": [
        { "variable": "Torque", "group": "A", "decimals": 0, "n": 3, "missing": 0, "mean": 10, "stdev": 1, "se": 0.57735, "df": 2, "lower": 7.51586, "upper": 12.48414, "values": [9, 10, 11] },
        { "variable": "Torque", "group": "B", "decimals": 0, "n": 3, "missing": 0, "mean": 16, "stdev": 1, "se": 0.57735, "df": 2, "lower": 13.51586, "upper": 18.48414, "values": [15, 16, 17] },
    ] })
}

fn se() -> Value {
    let rows: Vec<Value> = ci()["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let mut row = row.clone();
            row.as_object_mut().unwrap().remove("values");
            let mean = row["mean"].as_f64().unwrap();
            with(&row, json!({ "df": 4, "lower": mean - 0.57735, "upper": mean + 0.57735 }))
        })
        .collect();
    with(
        &ci(),
        json!({ "bars": "se", "level": null, "showData": false, "pooled": [{ "variable": "Torque", "stdev": 1, "df": 4 }], "rows": rows }),
    )
}

#[test]
fn the_interval_plot_passes_the_project_file_check_when_whole_and_only_then() {
    assert!(checks(&ci()));
    assert!(checks(&se()));
    assert!(!checks(&with(&ci(), json!({ "level": 100 }))));
    let mut without = ci();
    without["rows"][0].as_object_mut().unwrap().remove("values");
    assert!(!checks(&with(&ci(), json!({ "rows": [without["rows"][0].clone()] }))));
    assert!(!checks(&with(&se(), json!({ "pooled": [{ "variable": "Torque", "stdev": 1, "df": -1 }] }))));
}

#[test]
fn the_interval_plot_draws_each_mean_with_its_confidence_interval_and_the_data_and_reads_the_gap_between_them() {
    let shown = en(&ci());
    assert_eq!(shown.captions[0].as_deref(), Some("95% confidence intervals for the mean"));
    assert_eq!(shown.tables[0].head, ["Variable", "Line", "N", "N*", "Mean", "StDev", "SE Mean", "Lower", "Upper"]);
    assert_eq!(shown.tables[0].rows[0], ["Torque", "A", "3", "0", "10.00", "1.00", "0.58", "7.52", "12.48"]);
    assert_eq!(
        shown.explain[0],
        "Torque, A: mean 10.00, with a 95% confidence interval from 7.52 to 12.48 (N = 3). Torque, B: mean 16.00, with a 95% confidence interval from 13.52 to 18.48 (N = 3). The intervals of A and B, the lowest and highest means, do not overlap, which points to a real difference between those means."
    );
    let graph = &shown.graphs[0];
    assert_eq!(graph.texts("subtitle"), ["95% CI for the mean"]);
    assert_eq!(graph.shapes("mean").len(), 2);
    assert_eq!(graph.shapes("interval").len(), 2);
    assert_eq!(graph.shapes("cap").len(), 4);
    assert_eq!(graph.shapes("value").len(), 6);
    assert_eq!(graph.shapes("mean")[0].tip.as_deref(), Some("Torque, A: mean 10.00, interval 7.52 to 12.48"));
    assert_eq!(
        graph.key.as_deref(),
        Some("Dots are the means; bars are 95% confidence intervals for the mean. Light points beside them are the values.")
    );
}

#[test]
fn the_interval_plot_shows_standard_error_bars_with_the_pooled_standard_deviation_and_warns_they_are_not_intervals() {
    let shown = en(&se());
    assert_eq!(shown.captions[0].as_deref(), Some("Mean ± 1 standard error, with the pooled standard deviation"));
    assert_eq!(shown.captions[1].as_deref(), Some("Pooled standard deviation"));
    assert_eq!(shown.tables[1].rows, [["Torque", "1.00", "4"]]);
    assert!(shown.explain[0].contains("The intervals use the groups’ pooled standard deviation, 1.00, on 4 degrees of freedom"));
    assert!(shown.explain[0].contains("Standard error bars are not confidence intervals; judge a difference with a test."));
    assert_eq!(shown.graphs[0].texts("subtitle"), ["Mean ± 1 SE · pooled StDev 1.00"]);
    assert!(shown.graphs[0].shapes("value").is_empty());
    assert_eq!(shown.glossary, ["Standard error bar", "SE Mean", "Pooled StDev"]);
}

#[test]
fn the_interval_plot_warns_that_overlapping_intervals_prove_nothing_in_spanish() {
    let rows = [ci()["rows"][0].clone(), with(&ci()["rows"][1], json!({ "mean": 14, "lower": 11.51586, "upper": 16.48414 }))];
    let shown = es(&with(&ci(), json!({ "rows": rows })));
    assert!(shown.explain[0].contains("Los intervalos de A y B, la media más baja y la más alta, se traslapan. Eso no prueba que las medias sean iguales: prueba la diferencia."));
    assert_eq!(shown.captions[0].as_deref(), Some("Intervalos de confianza de 95 % para la media"));
    assert_eq!(shown.tables[0].rows[1], ["Torque", "B", "3", "0", "14,00", "1,00", "0,58", "11,52", "16,48"]);
}
