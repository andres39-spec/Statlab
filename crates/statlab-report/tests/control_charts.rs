//! The 12 control charts, as v1's `src/analyses/controlCharts.test.ts` checked them: the Python,
//! reading the engine's output, the project-file check, the view and the drawing. The dialog's
//! helpers (σ by chart, known values, stages) are tested in statlab-web's `control_fields.rs`.

mod common;

use common::{build, checks, code, en, es, point, read, sheet, with};
use serde_json::{Value, json};
use statlab_data::worksheet::Worksheet;
use statlab_report::charts::axes::Decimal;
use statlab_report::charts::control_chart::{ControlChartInput, ControlPanel, LineLabels, Stage, control_chart_panels};
use statlab_report::charts::shapes::{Drawing, Kind};

fn worksheet() -> Worksheet {
    sheet(json!({ "columns": [
        { "name": "Width", "type": "numeric", "values": [10.1, 10.3, 9.9, 10.0, 10.2, 10.4, 9.8, 10.1] },
        { "name": "Phase", "type": "text", "values": ["A", "A", "A", "A", "B", "B", "B", "B"] },
        { "name": "Size", "type": "numeric", "values": [50, 50, 60, 60, 50, 50, 60, 60] },
    ] }))
}

fn settings(change: Value) -> Value {
    with(
        &json!({ "columns": [0], "layout": "column", "subgroup": { "kind": "number", "value": 2 }, "stage": -1, "tests": [1, 2], "sigma": "rbar", "historical": { "mean": [], "sigma": [] } }),
        change,
    )
}

const IMR: &str = "stat.control-charts.individuals.i-mr";

#[test]
fn scripts_write_the_data_the_tests_and_the_options_into_the_python() {
    let historical = json!({ "historical": { "mean": [10, null], "sigma": [] }, "stage": 1 });
    let run = build("stat.control-charts.subgroups.xbar-r", &worksheet(), settings(historical));
    assert_eq!(run["script"]["packages"], json!(["numpy"]));
    for line in [
        "# Xbar-R chart, as computed by StatLab",
        "\"subgroups\": [\n            [10.1, 10.3],",
        "\"stages\": [0, 2],",
        "tests = {1: 3, 2: 9}",
        "sigma_method = \"rbar\"",
        "historical = {\"mean\": [10, None], \"sigma\": [None]}",
        "def range_constants(n",
    ] {
        assert!(code(&run).contains(line), "{line}\n{}", code(&run));
    }
    let chart = &run["meta"]["charts"][0];
    assert_eq!((&chart["name"], &chart["points"]), (&json!("Width"), &json!(4)));
    assert_eq!(chart["stages"], json!([{ "start": 0, "name": "A" }, { "start": 2, "name": "B" }]));
}

#[test]
fn scripts_leave_out_what_a_chart_does_not_need() {
    let c = build("stat.control-charts.attributes.c", &worksheet(), settings(json!({ "subgroup": { "kind": "number", "value": 1 } })));
    let c = code(&c);
    assert!(!c.contains("range_constants") && !c.contains("\"sizes\": [") && !c.contains("sigma_method"), "{c}");
    assert!(c.contains("historical = {\"mean\": [None]}"));
    let p = build("stat.control-charts.attributes.p", &worksheet(), settings(json!({ "subgroup": { "kind": "column", "column": 2 } })));
    assert!(code(&p).contains("\"sizes\": [\n        50, 50, 60, 60, 50, 50, 60, 60,\n        ],"), "{}", code(&p));
    assert!(code(&p).contains("upper=upper"));
}

/// An I-MR result as the script returns it: 8 points, point 4 above the I chart's limit.
fn output() -> Value {
    let flat = |value: f64| vec![json!(value); 8];
    let after_first = |value: f64| std::iter::once(Value::Null).chain(std::iter::repeat_n(json!(value), 7)).collect::<Vec<_>>();
    json!({ "Width": {
        "N": 8, "N*": 0, "sizes": null,
        "stages": [{ "start": 0, "mean": 10, "sigma": 0.1 }],
        "panels": {
            "i": { "values": [10, 10.1, 9.9, 10.5, 10, 10.1, 9.9, 10], "center": flat(10.0), "ucl": flat(10.3), "lcl": flat(9.7), "tests": { "1": [3], "2": [] } },
            "mr": { "values": [null, 0.1, 0.2, 0.6, 0.5, 0.1, 0.2, 0.1], "center": after_first(0.1128), "ucl": after_first(0.3686), "lcl": after_first(0.0), "tests": { "1": [3, 4], "2": [] } },
        },
    } })
}

fn meta() -> Value {
    build(IMR, &worksheet(), settings(json!({})))["meta"].clone()
}

fn result() -> Value {
    read(IMR, &meta(), &output()).unwrap()
}

#[test]
fn reading_keeps_what_the_script_returns_with_each_chosen_test_the_chart_runs() {
    let result = result();
    assert_eq!(result["kind"], "control-chart");
    let statistics: Vec<&Value> = result["rows"][0]["panels"].as_array().unwrap().iter().map(|panel| &panel["statistic"]).collect();
    assert_eq!(statistics, [&json!("i"), &json!("mr")]);
    assert_eq!(result["rows"][0]["panels"][1]["tests"], json!([{ "test": 1, "points": [3, 4] }, { "test": 2, "points": [] }]));
    assert!(checks(&result));
}

#[test]
fn reading_refuses_results_that_do_not_fit_the_data() {
    let mut short = output();
    short["Width"]["panels"]["i"]["values"].as_array_mut().unwrap().pop();
    assert_eq!(read(IMR, &meta(), &short), None);
    let mut outside = output();
    outside["Width"]["panels"]["i"]["tests"]["1"] = json!([8]);
    assert_eq!(read(IMR, &meta(), &outside), None);
    assert!(!checks(&with(&result(), json!({ "chart": "zone" }))));
    let mut bad_stage = result();
    bad_stage["rows"][0]["stages"][0]["start"] = json!(99);
    assert!(!checks(&bad_stage));
}

#[test]
fn the_view_shows_the_estimates_the_limits_and_the_failing_points_and_says_which_points_fail() {
    let shown = en(&result());
    assert_eq!(
        shown.captions,
        [Some("Estimates".to_owned()), Some("Control limits".to_owned()), Some("Tests for special causes".to_owned())]
    );
    assert_eq!(shown.tables[0].rows, [["Width", "All", "8", "10.000", "0.100"]]);
    assert_eq!(shown.tables[1].rows[0], ["Width", "I chart", "All", "9.700", "10.000", "10.300"]);
    assert_eq!(
        shown.tables[2].rows[0],
        ["Width", "I chart", "Test 1", "1 point more than 3 standard deviations from the center line", "4"]
    );
    assert_eq!(shown.tables[2].rows[1][4], "none");
    assert_eq!(
        shown.explain[0],
        "On the I chart of Width, 1 point fails a test for special causes: observation 4 (test 1). It is a sign that something was different at that time; find out what."
    );
    assert!(
        shown.explain[1]
            .contains("On the MR chart of Width, 2 points fail tests for special causes: observation 4 (test 1), observation 5 (test 1).")
    );
    assert!(shown.explain.last().unwrap().contains("not from the specification"));
    assert!(shown.glossary.iter().any(|term| term == "Moving range"));
}

#[test]
fn the_view_draws_both_panels_with_labelled_limits_and_the_failing_points_in_red() {
    let shown = en(&result());
    let graph = &shown.graphs[0];
    assert_eq!(graph.title, "I-MR chart of Width");
    assert_eq!(graph.parts.len(), 2);
    for label in [">UCL=10.300<", ">LCL=9.700<", ">CL=10.000<", "Observation 4 (row 4): 10.500. Fails test 1"] {
        assert!(graph.svg.contains(label), "{label}");
    }
    assert_eq!(graph.count("alarm"), 3);
}

#[test]
fn the_view_speaks_spanish_with_its_names_for_the_limits() {
    let shown = es(&result());
    assert!(shown.graphs[0].svg.contains(">LCS=10,300<"));
    assert!(shown.graphs[0].svg.contains(">LCI=9,700<"));
    assert_eq!(shown.tables[1].head, ["Variable", "Gráfica", "Etapa", "LCI", "Línea central", "LCS"]);
    assert!(
        shown.explain[0].contains("En la gráfica I de Width, 1 punto falla una prueba de causas especiales: observación 4 (la prueba 1).")
    );
}

#[test]
fn the_view_says_the_process_looks_stable_when_nothing_fails() {
    let mut calm = output();
    calm["Width"]["panels"]["i"]["tests"]["1"] = json!([]);
    calm["Width"]["panels"]["mr"]["tests"]["1"] = json!([]);
    assert_eq!(
        common::view(&read(IMR, &meta(), &calm).unwrap(), point(), statlab_report::i18n::Lang::En).explain[0],
        "No point of the I chart of Width fails tests 1 and 2: over these 8 points the variation looks like common causes only, which is what \"in statistical control\" means."
    );
}

fn some(values: &[f64]) -> Vec<Option<f64>> {
    values.iter().copied().map(Some).collect()
}

fn panel<'a>(
    values: &[f64],
    center: &[f64],
    ucl: &[f64],
    lcl: &[f64],
    label: &str,
    tip: &'a dyn Fn(usize, f64) -> String,
) -> ControlPanel<'a> {
    ControlPanel {
        y_title: "Value".to_owned(),
        values: some(values),
        center: some(center),
        ucl: some(ucl),
        lcl: some(lcl),
        failures: vec![Vec::new(); values.len()],
        labels: LineLabels { ucl: Some(label.to_owned()), center: None, lcl: None },
        tip,
        observations: None,
        levels: None,
    }
}

fn stages() -> Vec<Stage> {
    vec![Stage { start: 0, name: "Before".to_owned() }, Stage { start: 2, name: "After".to_owned() }]
}

fn parts<'a>(drawing: &'a Drawing, part: &str) -> Vec<&'a Kind> {
    drawing.shapes.iter().filter(|shape| shape.is_part(part)).map(|shape| &shape.kind).collect()
}

#[test]
fn the_drawing_steps_the_limits_where_they_change_and_separates_the_stages() {
    let tip = |_: usize, _: f64| String::new();
    let mut only = panel(&[0.1, 0.2, 0.15, 0.3], &[0.2, 0.2, 0.25, 0.25], &[0.4, 0.45, 0.5, 0.5], &[0.0, 0.0, 0.01, 0.01], "UCL=0.5", &tip);
    only.labels = LineLabels { ucl: Some("UCL=0.5".into()), center: Some("CL=0.25".into()), lcl: Some("LCL=0.01".into()) };
    only.y_title = "Proportion".into();
    let drawings = control_chart_panels(&ControlChartInput {
        title: "P chart".into(),
        subtitle: None,
        label: "P chart".into(),
        x_title: "Sample".into(),
        panels: vec![only],
        stages: stages(),
        x_labels: None,
        decimal: Decimal::Point,
    });
    let drawing = &drawings[0];
    // One path per stage; the first steps once (0.4 to 0.45), the second is flat.
    let ucl: Vec<usize> =
        parts(drawing, "ucl").iter().map(|kind| if let Kind::Path { points, .. } = kind { points.len() } else { 0 }).collect();
    assert_eq!(ucl, [4, 2]);
    assert_eq!(parts(drawing, "stage").len(), 1);
    let names: Vec<&str> =
        parts(drawing, "stage-name").iter().map(|kind| if let Kind::Text { text, .. } = kind { text.as_str() } else { "" }).collect();
    assert_eq!(names, ["Before", "After"]);
}

#[test]
fn the_drawing_lines_up_stacked_panels_on_one_time_axis_naming_the_stages_once() {
    let tip = |_: usize, _: f64| String::new();
    let stacked = |values: &[f64], label: &str| {
        let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let min = values.iter().copied().fold(f64::INFINITY, f64::min);
        let n = values.len();
        (values.to_vec(), vec![values[0]; n], vec![max; n], vec![min; n], label.to_owned())
    };
    // Long tick labels on top, short ones below; a long limit label below, a short one on top.
    let top = stacked(&[20.0312, 20.0456, 20.0123], "UCL=20.05");
    let bottom = stacked(&[0.1, 0.2, 0.3], "UCL=0.300000000");
    let drawings = control_chart_panels(&ControlChartInput {
        title: "Xbar-R chart".into(),
        subtitle: None,
        label: "Xbar-R chart".into(),
        x_title: "Sample".into(),
        panels: [&top, &bottom].iter().map(|(v, c, u, l, label)| panel(v, c, u, l, label, &tip)).collect(),
        stages: stages(),
        x_labels: None,
        decimal: Decimal::Point,
    });
    let edges: Vec<(f64, f64)> = drawings
        .iter()
        .map(|drawing| {
            let axes = parts(drawing, "axis");
            let (Kind::Line { x1, .. }, Kind::Line { x2, .. }) = (axes[0], axes[1]) else { panic!("the axes are lines") };
            (*x1, *x2)
        })
        .collect();
    assert_eq!(edges[1], edges[0]);
    let separators: Vec<f64> =
        drawings.iter().map(|drawing| if let Kind::Line { x1, .. } = parts(drawing, "stage")[0] { *x1 } else { f64::NAN }).collect();
    assert_eq!(separators[0], separators[1]);
    assert_eq!(drawings.iter().map(|drawing| parts(drawing, "stage-name").len()).collect::<Vec<_>>(), [2, 0]);
}
