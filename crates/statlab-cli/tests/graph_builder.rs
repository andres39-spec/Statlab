//! The Graph builder (P10): the picture, the tables and the two explanations of the Learn article's
//! coating thickness, every kind of picture in panels, what a filter and too many panels leave out,
//! and what the builder refuses. Here because this crate has both the engine and the views.

#[path = "../../statlab-report/tests/common/mod.rs"]
mod common;

use common::{build, checks, natural, point, read, sheet, with};
use serde_json::{Value, json};
use statlab_data::regional::Regional;
use statlab_report::charts::shapes::{ColorRole, Drawing, Kind, PRINT_PALETTE, drawing_to_svg};
use statlab_report::i18n::Lang;
use statlab_report::scripts::analyses::{analysis_run, builder_settings};
use statlab_report::scripts::graph_builder::graph_builder_preview;
use statlab_report::views::plain;
use statlab_report::views::results::AnalysisResult;
use statlab_report::views::{ResultView, result_view};

const KINDS: [&str; 10] = ["histogram", "dotplot", "boxplot", "individual", "interval", "bar", "scatter", "series", "means", "map"];

/// The article's 24 panels: thickness, line, shift, oven temperature, and a weight for sizes.
fn coating() -> statlab_data::worksheet::Worksheet {
    let thickness = [
        51.7, 49.8, 50.2, 52.1, 52.2, 51.0, 51.9, 50.7, 50.4, 51.2, 50.8, 50.9, 52.0, 53.1, 54.5, 51.2, 53.6, 53.3, 53.2, 51.3, 55.4, 55.5,
        57.1, 54.5,
    ];
    let oven = [
        182.8, 181.9, 182.6, 183.4, 183.2, 182.4, 181.5, 181.1, 180.9, 181.5, 181.6, 181.1, 184.0, 188.0, 185.9, 184.5, 185.4, 189.1,
        186.9, 185.1, 187.5, 186.4, 188.8, 184.3,
    ];
    let line: Vec<&str> = (0..24).map(|k| if k < 12 { "A" } else { "B" }).collect();
    let shift: Vec<f64> = (0..24).map(|k| f64::from(k / 4 % 3 + 1)).collect();
    let weight: Vec<f64> = (0..24).map(|k| f64::from(k % 5)).collect();
    sheet(json!({ "columns": [
        { "name": "Thickness", "type": "numeric", "values": thickness },
        { "name": "Line", "type": "text", "values": line },
        { "name": "Shift", "type": "numeric", "values": shift },
        { "name": "Oven", "type": "numeric", "values": oven },
        { "name": "Weight", "type": "numeric", "values": weight },
    ] }))
}

fn settings(change: Value) -> Value {
    let base = json!({
        "type": "boxplot", "ys": [0], "x": 1, "color": -1, "panel": -1, "size": -1, "statistic": "mean", "overlay": false,
        "connect": false, "means": false, "fit": false, "shared": true, "filter": null, "title": "",
    });
    with(&base, change)
}

fn result(change: Value) -> Value {
    let run = build("graph.builder", &coating(), settings(change));
    let output: Value =
        serde_json::from_str(&statlab_engine::run(run["rust"]["command"].as_str().unwrap(), &run["rust"]["input"].to_string()).unwrap())
            .unwrap();
    let result = read("graph.builder", &run["meta"], &output).unwrap_or_else(|| panic!("no result from {output}"));
    assert!(checks(&result));
    result
}

fn view(result: &Value, regional: Regional, lang: Lang) -> ResultView {
    let read: AnalysisResult = serde_json::from_value(result.clone()).unwrap();
    result_view(&read, regional, lang)
}

fn parts<'a>(drawing: &'a Drawing, part: &str) -> Vec<&'a statlab_report::charts::shapes::Shape> {
    drawing.shapes.iter().filter(|shape| shape.is_part(part)).collect()
}

/// Every shape lies on the drawing.
fn inside(name: &str, drawing: &Drawing) {
    for shape in &drawing.shapes {
        let ends = match &shape.kind {
            Kind::Line { x1, y1, x2, y2, .. } => vec![[*x1, *y1], [*x2, *y2]],
            Kind::Rect { x, y, w, h, .. } => vec![[*x, *y], [x + w, y + h]],
            Kind::Polygon { points, .. } | Kind::Path { points, .. } => points.clone(),
            Kind::Circle { cx, cy, .. } => vec![[*cx, *cy]],
            Kind::Text { x, y, .. } => vec![[*x, *y]],
        };
        for [x, y] in ends {
            let within = x >= -0.5 && x <= drawing.width + 0.5 && y >= -0.5 && y <= drawing.height + 0.5;
            assert!(within, "{name}: {shape:?} on {} × {}", drawing.width, drawing.height);
        }
    }
}

/// Each kind's settings, plain and with every role it takes.
fn pictures() -> Vec<(String, Value)> {
    let mut out = Vec::new();
    for kind in KINDS {
        let x = match kind {
            "histogram" => -1,
            "scatter" => 3,
            "map" => 2,
            _ => 1,
        };
        let map = kind == "map";
        out.push((format!("{kind}"), json!({ "type": kind, "x": x, "color": if map { 1 } else { -1 } })));
        out.push((
            format!("{kind} in panels"),
            json!({ "type": kind, "x": if map { 4 } else { x }, "color": if map { 1 } else { 4 }, "panel": 2, "connect": true, "means": true, "fit": true }),
        ));
        out.push((
            format!("{kind} of two columns"),
            json!({ "type": kind, "ys": if x == 3 { json!([0, 4]) } else { json!([0, 3]) }, "x": x, "color": if map { 1 } else { -1 }, "panel": if x == 1 || map { -1 } else { 1 }, "shared": false }),
        ));
        if !map {
            let across = if x == 1 || kind == "histogram" { -1 } else { x };
            out.push((
                format!("{kind} laid together"),
                json!({ "type": kind, "ys": if x == 3 { json!([0, 4]) } else { json!([0, 3]) }, "x": if matches!(kind, "bar" | "means") { 1 } else { across }, "overlay": true, "means": true }),
            ));
        }
    }
    out.push(("scatter with sizes".to_owned(), json!({ "type": "scatter", "x": 3, "color": 1, "size": 4 })));
    out.push(("bar of counts".to_owned(), json!({ "type": "bar", "ys": [], "statistic": "count", "x": 2, "color": 1 })));
    out.push(("map of counts".to_owned(), json!({ "type": "map", "ys": [], "statistic": "count", "x": 2, "color": 1, "panel": 4 })));
    out.push(("dotplot alone".to_owned(), json!({ "type": "dotplot", "x": -1, "color": 1 })));
    out.push(("boxplot by color".to_owned(), json!({ "type": "boxplot", "x": -1, "color": 1 })));
    out.push(("means of spread".to_owned(), json!({ "type": "means", "x": 2, "color": 1, "statistic": "stdev", "connect": true })));
    out
}

#[test]
fn draws_every_kind_with_both_explanations_in_both_languages() {
    let folder = std::env::var("STATLAB_DRAWINGS").ok();
    for (name, change) in pictures() {
        let saved = result(change);
        for (lang, regional) in [(Lang::En, point()), (Lang::Es, common::comma())] {
            let view = view(&saved, regional, lang);
            let [graph] = view.graphs.as_slice() else { panic!("{name}: {} graphs", view.graphs.len()) };
            inside(&name, &graph.drawing);
            assert!(graph.key.as_ref().is_some_and(|key| !key.is_empty()), "{name}");
            assert!(view.plain.len() >= 2 && view.details.len() >= 2, "{name}");
            plain::check(&view.plain, lang).unwrap_or_else(|error| panic!("{name}: {error}"));
            for text in view.plain.iter().chain(&view.details).chain(&view.explain).chain(graph.key.as_ref()) {
                assert!(!text.contains('{') && !text.contains("NaN"), "{name}: {text}");
            }
            for shape in &graph.drawing.shapes {
                assert!(shape.tip.as_ref().is_none_or(|tip| !tip.contains('{') && !tip.contains("NaN")), "{name}: {:?}", shape.tip);
            }
            if let (Some(folder), Lang::En) = (&folder, lang) {
                std::fs::write(format!("{folder}/{}.svg", name.replace(' ', "-")), drawing_to_svg(&graph.drawing, &PRINT_PALETTE)).unwrap();
                std::fs::write(
                    format!("{folder}/{}.txt", name.replace(' ', "-")),
                    [view.plain.join("\n"), view.details.join("\n"), view.explain.join("\n")].join("\n\n"),
                )
                .unwrap();
            }
        }
    }
}

#[test]
fn reads_the_article_s_lines_and_shifts() {
    // The two lines differ: the picture says so, with the table's numbers.
    let boxes = result(json!({}));
    let shown = view(&boxes, point(), Lang::En);
    let rows = &shown.tables[0].table.rows;
    assert_eq!(rows[0], ["A", "12", "51.08", "50.95", "0.77"]);
    assert_eq!(rows[1], ["B", "12", "53.73", "53.45", "1.77"]);
    let told = shown.plain.join(" ");
    assert!(told.contains("Line B averages highest, 53.73, and Line A lowest, 51.08"), "{told}");
    assert!(told.contains("good reason to conclude that they really differ"), "{told}");
    assert_eq!(parts(&shown.graphs[0].drawing, "box").len(), 2);

    // The shifts alone do not: some shift is always highest, and the story does not read into it.
    let shifts = view(&result(json!({ "type": "interval", "x": 2 })), point(), Lang::En);
    let told = shifts.plain.join(" ");
    assert!(told.contains("do not read anything into them yet") && !told.contains("really differ"), "{told}");

    // Both at once: two comparisons, so each is read against 0.05/2, and a caution about tangles.
    let both = view(&result(json!({ "type": "means", "x": 2, "color": 1, "connect": true })), point(), Lang::En);
    let details = both.details.join(" ");
    assert!(details.contains("0.05/2 = 0.025"), "{details}");
    assert!(both.plain.join(" ").contains("may belong to another"));
    let drawing = &both.graphs[0].drawing;
    assert_eq!((parts(drawing, "point").len(), parts(drawing, "connect").len(), parts(drawing, "legend").len()), (6, 2, 2));

    // The oven: a slope for each line in the second table, and the common rise inside the lines.
    let oven = view(&result(json!({ "type": "scatter", "x": 3, "color": 1, "fit": true })), point(), Lang::En);
    let lines = &oven.tables[1].table.rows;
    assert_eq!((lines[0][0].as_str(), &lines[0][2][..4]), ("Line A", "0.46"));
    assert_eq!((lines[1][0].as_str(), &lines[1][2][..4]), ("Line B", "0.52"));
    assert_eq!(parts(&oven.graphs[0].drawing, "fit").len(), 2);
}

#[test]
fn panels_share_their_scales_unless_told_not_to() {
    let ticks = |shared: bool| {
        let saved = result(json!({ "type": "individual", "x": 2, "panel": 1, "shared": shared }));
        let drawing = view(&saved, point(), Lang::En).graphs.remove(0).drawing;
        assert_eq!(parts(&drawing, "panel-title").len(), 2);
        let text = |part: &str| -> Vec<(i64, String)> {
            parts(&drawing, part)
                .iter()
                .filter_map(|shape| match &shape.kind {
                    Kind::Text { x, text, .. } => Some((*x as i64, text.clone())),
                    _ => None,
                })
                .collect()
        };
        let labels = text("y-tick");
        let first = labels[0].0;
        let (left, right): (Vec<_>, Vec<_>) = labels.into_iter().partition(|(x, _)| *x == first);
        (left.into_iter().map(|t| t.1).collect::<Vec<_>>(), right.into_iter().map(|t| t.1).collect::<Vec<_>>())
    };
    let (left, right) = ticks(true);
    assert_eq!(left, right);
    let (left, right) = ticks(false);
    assert_ne!(left, right);
}

#[test]
fn a_filter_keeps_some_rows_and_says_so() {
    let only = |filter: Value| view(&result(json!({ "type": "histogram", "x": -1, "filter": filter })), point(), Lang::En);
    // Levels match as numbers in their shortest form or as the worksheet shows them.
    let shifts = only(json!({ "column": 2, "levels": ["1", "3"], "low": null, "high": null }));
    assert_eq!(shifts.tables[0].table.rows[0][0], "16");
    assert!(shifts.explain[0].contains("Filter: Shift is 1 and 3; rows it leaves out: 8."), "{:?}", shifts.explain);
    let hot = only(json!({ "column": 3, "levels": null, "low": 184, "high": null }));
    assert_eq!(hot.tables[0].table.rows[0][0], "12");
    assert!(hot.explain[0].contains("Oven at 184 or above"), "{:?}", hot.explain);
    assert!(hot.plain.join(" ").contains("say what was left out"));

    let refused = analysis_run(
        "graph.builder",
        &coating(),
        &settings(json!({ "filter": { "column": 1, "levels": ["C"], "low": null, "high": null } })),
        point(),
        &natural,
    );
    assert_eq!(refused.err().as_deref(), Some("The filter leaves no rows to draw."));
}

#[test]
fn a_picture_with_too_many_panels_names_what_it_leaves_out() {
    let mut columns = json!([
        { "name": "Y", "type": "numeric", "values": (0..90).map(|k| f64::from(k % 7)).collect::<Vec<_>>() },
        { "name": "Cavity", "type": "numeric", "values": (0..90).map(|k| f64::from(k % 30 + 1)).collect::<Vec<_>>() },
    ]);
    columns[0]["values"][3] = Value::Null;
    let sheet = sheet(json!({ "columns": columns }));
    let run = build("graph.builder", &sheet, settings(json!({ "type": "histogram", "x": -1, "panel": 1 })));
    let output = statlab_engine::run("graph.builder", &run["rust"]["input"].to_string()).unwrap();
    let saved = read("graph.builder", &run["meta"], &serde_json::from_str(&output).unwrap()).unwrap();
    let view = view(&saved, point(), Lang::En);
    assert_eq!(parts(&view.graphs[0].drawing, "panel-title").len(), 24);
    assert!(view.explain[0].contains("at most 24 panels") && view.explain[0].contains("25, 26, 27, 28, 29 and 30"), "{:?}", view.explain);
    inside("24 panels", &view.graphs[0].drawing);
}

#[test]
fn the_live_picture_is_the_one_the_result_keeps() {
    let change = json!({ "type": "bar", "x": 2, "color": 1 });
    let run = build("graph.builder", &coating(), settings(change.clone()));
    let live = graph_builder_preview(&coating(), &builder_settings(&settings(change)).unwrap(), point(), &natural).unwrap();
    assert_eq!((&live.input, &live.meta), (&run["rust"]["input"], &run["meta"]));
    assert!(live.script.code.is_empty());
}

#[test]
fn colored_groups_keep_their_colors_in_every_panel() {
    // Weight 4 appears four times; whichever panel a group is in, its color is its level's.
    let saved = result(json!({ "type": "individual", "x": -1, "color": 1, "panel": 2 }));
    let drawing = view(&saved, point(), Lang::En).graphs.remove(0).drawing;
    let mut colors: Vec<ColorRole> = parts(&drawing, "point")
        .iter()
        .filter_map(|shape| match &shape.kind {
            Kind::Circle { fill, .. } => *fill,
            _ => None,
        })
        .collect();
    assert_eq!(colors.len(), 24);
    colors.sort_by_key(|color| *color as usize);
    colors.dedup();
    assert_eq!(colors, [ColorRole::Point, ColorRole::Series2]);
}
