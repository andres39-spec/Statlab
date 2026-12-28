//! Selecting points in a graph (P10): on every Help › Examples result, run in the Rust engine, each
//! point of a graph that can be selected leads to its worksheet row, and the row's own values are
//! the point's; and the files the graphs go into know nothing of it.

use std::collections::BTreeMap;

use serde_json::Value;
use statlab_data::json::{self, Js};
use statlab_data::worksheet::{Value as Cell, Worksheet};
use statlab_report::brush;
use statlab_report::charts::shapes::{Drawing, PRINT_PALETTE, drawing_to_svg};
use statlab_report::examples::build::example_regional;
use statlab_report::examples::examples;
use statlab_report::i18n::Lang;
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::scripts::readers;
use statlab_report::views::result_view;
use statlab_report::views::results::AnalysisResult;

use crate::build::run_example;

fn number(worksheet: &Worksheet, name: &str, row: u32) -> Option<f64> {
    let column = statlab_data::source::find_column(worksheet, name)?;
    match worksheet.columns[column].values.get(row as usize)? {
        Some(Cell::Number(value)) => Some(*value),
        _ => None,
    }
}

/// Each selectable point's rows, by the plot, series and place its shape gives.
fn points(drawing: &Drawing, result: &AnalysisResult, rows: &brush::Rows) -> Vec<((u32, u32, u32), Vec<u32>)> {
    let marks = drawing.shapes.iter().flat_map(|shape| &shape.marks).filter(|mark| brush::selectable(result, mark.plot));
    marks.map(|mark| ((mark.plot, mark.series, mark.index), rows.of(mark.plot, mark.series, mark.index))).collect()
}

#[test]
fn every_selectable_point_of_the_examples_leads_to_its_row() {
    let lang = Lang::En;
    let natural = |a: &str, b: &str| statlab_data::collate::natural_compare(a, b);
    let mut found: BTreeMap<String, usize> = BTreeMap::new();
    let mut failures = Vec::new();
    for example in examples() {
        let built = run_example(&example, lang).unwrap();
        let worksheet = &built.content.worksheet;
        let Js::Array(entries) = &built.content.output else { panic!("{}: no output", example.id) };
        for entry in entries {
            let shown = json::to_serde(entry);
            if shown["kind"] != "analysis" || shown["status"]["state"] != "done" {
                continue;
            }
            let command = shown["analysis"].as_str().unwrap_or_default().to_owned();
            let result = AnalysisResult::from_value(&shown["status"]["result"]).unwrap();
            let settings = entry.get("source").and_then(|source| source.get("settings")).cloned().unwrap_or(Js::Null);
            let regional = example_regional(lang);
            let rows = brush::rows(&command, &settings, worksheet, regional, &natural, &result);
            let view = result_view(&result, regional, lang);
            for graph in &view.graphs {
                let all = points(&graph.drawing, &result, &rows);
                let lost = all.iter().filter(|(_, rows)| rows.is_empty()).count();
                if lost > 0 {
                    failures.push(format!("{} {command} “{}”: {lost} of {} points without a row", example.id, graph.title, all.len()));
                }
                *found.entry(command.clone()).or_default() += all.len();
                let on_parts: usize = graph.parts.iter().map(|part| points(part, &result, &rows).len()).sum();
                assert!(graph.parts.is_empty() || on_parts == all.len(), "{command}: the parts' points are not the whole's");
                let mut bare = graph.drawing.clone();
                bare.shapes.iter_mut().for_each(|shape| shape.marks.clear());
                let files = [&graph.drawing, &bare].map(|drawing| drawing_to_svg(drawing, &PRINT_PALETTE));
                assert!(files[0] == files[1], "{command}: a file's graph holds its points' rows");
                assert!(!serde_json::to_string(&graph.drawing).unwrap().contains("\"marks\""), "{command}");
            }
            check(&command, &result, &rows, worksheet, &shown, &mut failures);
        }
    }
    assert!(failures.is_empty(), "{}\n{found:#?}", failures.join("\n"));
    let of = |command: &str| found.get(command).copied().unwrap_or(0);
    for command in [
        "graph.scatterplot",
        "graph.matrix",
        "graph.bubble",
        "graph.time-series",
        "graph.individual-value",
        "graph.dotplot",
        "graph.boxplot",
        "graph.probability",
        "graph.advanced.parallel",
        "graph.advanced.wafer",
        "stat.basic.normality",
        "stat.control-charts.individuals.i-mr",
        "stat.control-charts.subgroups.xbar-r",
        "stat.control-charts.attributes.laney-p",
        "stat.control-charts.time-weighted.ewma",
        "stat.quality.run-chart",
        "stat.quality.capability.summary",
        "stat.regression.fitted-line",
        "stat.regression.nonlinear",
        "stat.regression.orthogonal",
        "stat.regression.fit",
        "stat.doe.factorial.analyze",
        "stat.multivariate.principal-components",
        // P11: factor analysis.
        "stat.multivariate.factor",
        // P12: the decision tree of a number.
        "stat.predictive.decision-tree",
        // P11: discriminant analysis.
        "stat.multivariate.discriminant",
        // P12: the random forest of a number.
        "stat.predictive.random-forest",
        "stat.time-series.trend",
        "stat.time-series.arima",
        "stat.quality.gage.linearity-bias",
        "stat.dominant-cause.pre-control",
        "stat.dominant-cause.measurement-agreement",
        "stat.dominant-cause.tolerance-parallelogram",
    ] {
        assert!(of(command) > 0, "{command} has no point to select\n{found:#?}");
    }
}

/// The rows hold the values the points are drawn at, read from the worksheet again.
fn check(command: &str, result: &AnalysisResult, rows: &brush::Rows, worksheet: &Worksheet, shown: &Value, failures: &mut Vec<String>) {
    let mut same = |name: &str, plot: usize, series: usize, values: &[f64]| {
        for (i, value) in values.iter().enumerate() {
            let at = rows.of(plot as u32, series as u32, i as u32);
            if at.len() != 1 || number(worksheet, name, at[0]) != Some(*value) {
                failures.push(format!("{command}: point {} of {name} is not row {at:?}'s", i + 1));
                return;
            }
        }
    };
    match result {
        AnalysisResult::Scatterplot(result) => {
            for (plot, pair) in result.pairs.iter().enumerate() {
                for (k, group) in pair.groups.iter().filter(|group| !group.x.is_empty()).enumerate() {
                    same(&pair.x.name, plot, k, &group.x);
                    same(&pair.y.name, plot, k, &group.y);
                }
            }
        }
        AnalysisResult::IndividualValue(result) if result.group_name.is_none() => {
            for (k, row) in result.rows.iter().enumerate() {
                same(&row.variable, 0, k, row.values.as_deref().unwrap_or_default());
            }
        }
        AnalysisResult::Normality(result) => same(&result.name, 0, 0, &result.sorted),
        AnalysisResult::Test(result) if command == "stat.regression.fitted-line" => {
            let marks = &result.curves[0].marks;
            let settings = &shown["source"]["settings"];
            let column = |key: &str| settings[key].as_str().unwrap();
            same(column("predictor"), brush::CURVES, 0, &marks.iter().map(|(x, _)| *x).collect::<Vec<_>>());
            same(column("response"), brush::CURVES, 0, &marks.iter().map(|(_, y)| *y).collect::<Vec<_>>());
        }
        _ => {}
    }
}

/// A result of the engine on two columns, X and Y.
fn result_of(id: &str, columns: &[Vec<f64>], settings: Value) -> (AnalysisResult, Value) {
    let columns: Vec<Value> = ["X", "Y"]
        .iter()
        .zip(columns)
        .map(|(name, values)| serde_json::json!({ "name": name, "type": "numeric", "values": values }))
        .collect();
    let worksheet: Worksheet = serde_json::from_value(serde_json::json!({ "columns": columns })).unwrap();
    let natural = |a: &str, b: &str| statlab_data::collate::natural_compare(a, b);
    let run = analysis_run(id, &worksheet, &settings, example_regional(Lang::En), &natural).unwrap().to_json();
    let output = statlab_engine::run(run["rust"]["command"].as_str().unwrap(), &run["rust"]["input"].to_string()).unwrap();
    let output: Value = serde_json::from_str(&output).unwrap();
    let result = readers::read(id, &json::from_serde(&run["meta"]), Some(&json::from_serde(&output))).unwrap();
    (AnalysisResult::from_value(&json::to_serde(&result)).unwrap(), output)
}

/// 100,000 points: the graphs draw what can be seen of them and say how many, the statistics are of
/// them all, and each point's row is still behind the point drawn over it. Run with `--nocapture`
/// for the sizes.
#[test]
fn graphs_of_a_hundred_thousand_points_draw_what_can_be_seen() {
    let count = 100_000;
    let mut state = 11_u64;
    let mut noise = || {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 40) as f64 / f64::from(1 << 24)
    };
    // Sums of four, so the points crowd in the middle as measurements do.
    let mut bell = || (0..4).map(|_| noise()).sum::<f64>() - 2.0;
    let round = |v: f64| (v * 1e4).round() / 1e4;
    let x: Vec<f64> = (0..count).map(|_| round(bell())).collect();
    let y: Vec<f64> = x.iter().map(|x| round(0.6 * x + bell())).collect();
    let columns = [x, y];
    for (id, settings, most) in [
        ("graph.scatterplot", serde_json::json!({ "ys": [1], "x": 0, "group": -1, "line": "none" }), 1_500_000),
        ("graph.time-series", serde_json::json!({ "columns": [1], "stamp": -1, "overlay": false }), 1_500_000),
        ("graph.probability", serde_json::json!({ "columns": [1], "distribution": "normal", "level": 95 }), 700_000),
    ] {
        let (result, _) = result_of(id, &columns, settings);
        for lang in [Lang::En, Lang::Es] {
            let start = std::time::Instant::now();
            let view = result_view(&result, example_regional(lang), lang);
            let drawn = start.elapsed();
            let graph = &view.graphs[0];
            let svg = drawing_to_svg(&graph.drawing, &PRINT_PALETTE);
            let marks: usize = graph.drawing.shapes.iter().map(|shape| shape.marks.len()).sum();
            println!(
                "{id} {lang:?}: {} shapes, {} KB of SVG, {drawn:.1?}; {}",
                graph.drawing.shapes.len(),
                svg.len() / 1000,
                graph.drawing.label
            );
            assert!(svg.len() < most, "{id}: {} bytes", svg.len());
            assert_eq!(marks, count, "{id}");
            let says = if lang == Lang::En { ["100,000 values, ", " drawn."] } else { ["100,000 valores, ", " dibujados."] };
            let key = graph.key.clone().unwrap_or_default();
            assert!(says.iter().all(|word| graph.drawing.label.contains(word) && key.contains(word)), "{}\n{key}", graph.drawing.label);
        }
    }
    // A graph of a few thousand points is whole, and says nothing.
    let few: Vec<Vec<f64>> = columns.iter().map(|column| column[..5_000].to_vec()).collect();
    let (result, _) = result_of("graph.scatterplot", &few, serde_json::json!({ "ys": [1], "x": 0, "group": -1, "line": "none" }));
    let view = result_view(&result, example_regional(Lang::En), Lang::En);
    assert!(!view.graphs[0].drawing.label.contains(" drawn."));
    assert_eq!(view.graphs[0].drawing.shapes.iter().filter(|shape| !shape.marks.is_empty()).count(), 5_000);
}
