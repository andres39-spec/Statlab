//! Capability analysis and summary, as v1's `src/analyses/capability.test.ts` checked them: the
//! Python, reading the engine's output, the project-file check, the views and the graphs.

mod common;

use common::{build, checks, code, en, es, read, sheet, with};
use serde_json::{Value, json};
use statlab_data::worksheet::{Value as Cell, Worksheet};
use statlab_report::charts::axes::Decimal;
use statlab_report::charts::capability::{
    CapabilityHistogramInput, CapabilityPlotInput, HistogramNames, LastSubgroupsInput, PlotTexts, SpecLimits, capability_histogram,
    capability_plot, last_subgroups_plot,
};
use statlab_report::charts::histogram::Bins;
use statlab_report::charts::shapes::{Drawing, Kind};

const PINS: [f64; 30] = [
    8.011, 8.007, 8.012, 7.995, 8.017, 8.01, 8.016, 8.01, 8.009, 8.014, 8.016, 8.009, 8.01, 8.015, 8.005, 7.996, 8.008, 8.001, 7.993, 8.0,
    8.003, 7.998, 7.996, 8.006, 8.012, 8.004, 8.001, 8.008, 8.01, 8.003,
];

fn worksheet() -> Worksheet {
    let mut diameter: Vec<Value> = PINS.iter().map(|&x| json!(x)).collect();
    diameter.push(Value::Null);
    let shifts: Vec<String> = (0..30).map(|i| format!("S{}", i / 5 + 1)).collect();
    sheet(json!({ "columns": [
        { "name": "Diameter", "type": "numeric", "values": diameter },
        { "name": "Shift", "type": "text", "values": shifts },
    ] }))
}

fn settings(change: Value) -> Value {
    with(
        &json!({
            "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 5 }, "lsl": 7.97, "usl": 8.03, "target": 8,
            "subgroupMethod": "pooled", "individualMethod": "average-mr", "unbiased": true, "historical": { "mean": null, "sigma": null },
            "tolerance": 6, "confidence": { "level": 0.95, "sides": "two" }, "zValues": true, "tests": [1],
        }),
        change,
    )
}

const NORMAL: &str = "stat.quality.capability.normal";
const SUMMARY: &str = "stat.quality.capability.summary";

/// The valve pins as the engine returns them (scripts/references/capability.py, case valve-pins).
fn raw() -> Value {
    json!({
        "N": 30, "N*": 1, "subgroups": 6, "individuals": false, "mean": 8.0065,
        "sigma": { "within": 0.005618481126789613, "overall": 0.0067197598479255 },
        "dof": { "within": 24, "overall": 29 },
        "indices": { "Cp": 1.7798404540897537, "CPL": 2.16547255247584, "CPU": 1.394208355703667, "Cpk": 1.394208355703667, "Pp": 1.488148419930081, "PPL": 1.8105805775815762, "PPU": 1.165716262278586, "Ppk": 1.165716262278586, "Cpm": 1.0789552140380343 },
        "intervals": { "Cp": [1.2794, 2.2794], "Cpk": [0.98215, 1.80627], "Pp": [1.10699, 1.86858], "Ppk": [0.84287, 1.48856], "Cpm": [0.84073, 1.3167] },
        "z": { "within": { "bench": 4.1826, "lsl": 6.4964, "usl": 4.1826 }, "overall": { "bench": 3.4971, "lsl": 5.4317, "usl": 3.4971 } },
        "ppm": { "observed": { "below": 0, "above": 0, "total": 0 }, "within": { "below": 0.0000411, "above": 14.408, "total": 14.408 }, "overall": { "below": 0.0279, "above": 235.13, "total": 235.158 } },
        "bins": { "edges": [7.99, 7.995, 8, 8.005, 8.01, 8.015, 8.02], "counts": [2, 4, 4, 7, 8, 5] },
    })
}

fn valve_pins(change: Value) -> Value {
    let meta = build(NORMAL, &worksheet(), settings(change))["meta"].clone();
    read(NORMAL, &meta, &raw()).expect("the valve pins read")
}

fn rows_contain(rows: &[Vec<String>], row: &[&str]) -> bool {
    rows.iter().any(|r| r == row)
}

#[test]
fn scripts_write_the_data_in_subgroups_the_specification_and_the_options_into_the_python() {
    let run = build(NORMAL, &worksheet(), settings(json!({})));
    assert_eq!(run["script"]["packages"], json!(["numpy", "scipy"]));
    for line in [
        "# Capability analysis (normal), as computed by StatLab",
        "    [8.011, 8.007, 8.012, 7.995, 8.017],",
        "    [nan],",
        "lsl, usl, target = 7.97, 8.03, 8",
        "confidence, sides = 0.95, \"two\"",
        "within_method = \"pooled\"",
    ] {
        assert!(code(&run).contains(line), "{line}");
    }
    let meta = &run["meta"];
    assert_eq!((&meta["name"], &meta["decimals"], &meta["chart"]), (&json!("Diameter"), &json!(3), &json!("xbar-r")));
    assert_eq!((&meta["method"], &meta["labels"]), (&json!("pooled"), &Value::Null));
    // A normal analysis runs no tests and draws no control charts.
    assert_eq!(meta["settings"]["tests"], json!([]));
    assert!(!code(&run).contains("def chart_of"));
}

#[test]
fn scripts_choose_the_summary_charts_by_subgroup_size_i_mr_for_single_values_xbar_s_above_8() {
    let single = build(
        SUMMARY,
        &worksheet(),
        settings(json!({ "subgroup": { "kind": "number", "value": 1 }, "individualMethod": "mssd", "confidence": null })),
    );
    assert_eq!((&single["meta"]["chart"], &single["meta"]["method"]), (&json!("i-mr"), &json!("mssd")));
    assert_eq!(single["script"]["packages"], json!(["numpy"]));
    assert!(code(&single).contains("tests = {1: 3}"));
    assert_eq!(build(SUMMARY, &worksheet(), settings(json!({ "subgroup": { "kind": "number", "value": 10 } })))["meta"]["chart"], "xbar-s");
    let ids = build(SUMMARY, &worksheet(), settings(json!({ "subgroup": { "kind": "column", "column": 1 } })));
    assert_eq!(ids["meta"]["labels"].as_array().unwrap()[..2], [json!("S1"), json!("S2")]);
}

#[test]
fn results_keep_the_settings_beside_the_numbers_and_pass_the_project_file_check() {
    let result = valve_pins(json!({}));
    let expected = json!({ "kind": "capability", "analysis": "normal", "name": "Diameter", "lsl": 7.97, "usl": 8.03, "target": 8, "method": "pooled", "n": 30, "missing": 1, "summary": null });
    for (key, value) in expected.as_object().unwrap() {
        assert_eq!(&result[key], value, "{key}");
    }
    assert!(checks(&result));
}

#[test]
fn results_refuse_a_result_that_is_not_whole() {
    let result = valve_pins(json!({}));
    for change in [
        json!({ "lsl": null, "usl": null }),
        json!({ "method": "guess" }),
        json!({ "indices": with(&result["indices"], json!({ "Cpk": "1.4" })) }),
        json!({ "confidence": { "level": 95, "sides": "two" } }),
        json!({ "bins": { "edges": [1, 2], "counts": [1, 2] } }),
        json!({ "analysis": "summary" }),
    ] {
        assert!(!checks(&with(&result, change.clone())), "{change}");
    }
    let meta = build(NORMAL, &worksheet(), settings(json!({})))["meta"].clone();
    assert_eq!(read(NORMAL, &meta, &with(&raw(), json!({ "indices": { "Cp": 1 } }))), None);
    assert_eq!(read(NORMAL, &meta, &with(&raw(), json!({ "ppm": with(&raw()["ppm"], json!({ "within": null })) }))), None);
}

#[test]
fn the_view_shows_the_process_data_both_sets_of_indices_with_their_intervals_ppm_and_z() {
    let shown = en(&valve_pins(json!({})));
    let captions: Vec<&str> = shown.captions.iter().map(|caption| caption.as_deref().unwrap()).collect();
    assert_eq!(
        captions,
        [
            "Process data",
            "Potential (within) capability",
            "Overall capability",
            "Performance (parts per million)",
            "Benchmark Z (sigma level)"
        ]
    );
    let [data, within, overall, ppm, z] = &shown.tables[..] else { panic!("five tables") };
    for row in [["LSL", "7.97"], ["Sample mean", "8.00650"], ["N*", "1"], ["Subgroups", "6"], ["StDev (within)", "0.00562"]] {
        assert!(rows_contain(&data.rows, &row), "{row:?}");
    }
    assert_eq!(within.head, ["Index", "Value", "95% CI lower", "95% CI upper"]);
    assert_eq!(
        within.rows,
        [["Cp", "1.78", "1.28", "2.28"], ["CPL", "2.17", "*", "*"], ["CPU", "1.39", "*", "*"], ["Cpk", "1.39", "0.98", "1.81"]]
    );
    assert_eq!(overall.rows.iter().map(|row| row[0].as_str()).collect::<Vec<_>>(), ["Pp", "PPL", "PPU", "Ppk", "Cpm"]);
    assert_eq!(overall.rows[3], ["Ppk", "1.17", "0.84", "1.49"]);
    // Full precision for files.
    assert_eq!(within.data.sheet.columns[1].values[0], Some(Cell::Number(1.7798404540897537)));
    assert_eq!(ppm.head, ["Item", "Observed", "Expected overall", "Expected within"]);
    assert_eq!(ppm.rows[2], ["PPM total", "0.00", "235.16", "14.41"]);
    assert_eq!(z.rows[0], ["Z.Bench", "3.50", "4.18"]);
}

#[test]
fn the_view_reads_the_indices_in_words() {
    let text = en(&valve_pins(json!({}))).explain.join("\n");
    for words in [
        "Cpk is 1.39: the nearer limit (USL) is 4.18 standard deviations within subgroups from the mean. Ppk, the same with the overall standard deviation, is 1.17.",
        "Cp is 1.78, higher than Cpk: the spread would fit better if the process were centered. The mean is 0.00650 from the middle of the tolerance, toward the upper limit",
        "Ppk (1.17) is clearly below Cpk (1.39)",
        "Ppk is below 1.33",
        "With 95% confidence, the process’s Ppk is between 0.84 and 1.49",
        "about 235 parts per million would fall outside the specification with the overall standard deviation, and 14.41 with",
        "None of the 30 values is outside the specification",
        "comes from the pooled standard deviation divided by c4",
        "1 empty cell was left out.",
    ] {
        assert!(text.contains(words), "{words}\n{text}");
    }
}

#[test]
fn the_view_marks_historical_values_and_leaves_out_what_was_not_asked_for() {
    let change =
        json!({ "historical": { "mean": 8, "sigma": 0.005 }, "confidence": null, "zValues": false, "target": null, "tolerance": 8 });
    let shown = en(&valve_pins(change));
    assert_eq!(shown.tables.len(), 4);
    let data = &shown.tables[0];
    assert!(rows_contain(&data.rows, &["Historical mean", "8.00000"]));
    assert_eq!(data.row("StDev (within)")[1], "0.00562 (historical)");
    assert_eq!(shown.tables[1].head, ["Index", "Value"]);
    assert!(!shown.tables[2].rows.iter().any(|row| row[0] == "Cpm"));
    let text = shown.explain.join(" ");
    assert!(text.contains("Where you gave a historical mean or standard deviation"));
    assert!(text.contains("a process spread of 8 standard deviations"));
    assert!(!text.contains("comes from"));
    assert!(!shown.glossary.iter().any(|term| term == "Cpm"));
}

#[test]
fn the_view_writes_lower_bounds_when_asked_for_one_sided_intervals() {
    let shown = en(&valve_pins(json!({ "confidence": { "level": 0.9, "sides": "lower" } })));
    assert_eq!(shown.tables[1].head, ["Index", "Value", "90% lower bound"]);
    assert!(shown.explain.join(" ").contains("With 90% confidence, the process’s Ppk is at least 0.84."));
}

fn parts<'a>(drawing: &'a Drawing, part: &str) -> Vec<&'a statlab_report::charts::shapes::Shape> {
    drawing.shapes.iter().filter(|shape| shape.is_part(part)).collect()
}

#[test]
fn the_view_draws_the_capability_histogram_with_both_curves_and_the_specification() {
    let shown = en(&valve_pins(json!({})));
    assert_eq!(shown.graphs.len(), 1);
    let graph = &shown.graphs[0];
    assert!(graph.label.contains("Capability histogram of Diameter: 30 values; specification 7.97 to 8.03"), "{}", graph.label);
    assert_eq!((graph.count("bar"), graph.count("within"), graph.count("overall")), (6, 1, 1));
    assert!(graph.svg.starts_with("<svg"));
    let result = statlab_report::views::results::AnalysisResult::from_value(&valve_pins(json!({}))).unwrap();
    let view = statlab_report::views::result_view(&result, common::point(), statlab_report::i18n::Lang::En);
    let labels: Vec<&str> = parts(&view.graphs[0].drawing, "spec-label")
        .iter()
        .map(|shape| if let Kind::Text { text, .. } = &shape.kind { text.as_str() } else { "" })
        .collect();
    assert_eq!(labels, ["LSL", "Target", "USL"]);
}

#[test]
fn the_view_speaks_spanish() {
    let shown = es(&valve_pins(json!({})));
    assert_eq!(shown.captions[0].as_deref(), Some("Datos del proceso"));
    assert!(rows_contain(&shown.tables[0].rows, &["LIE", "7,97"]));
    assert_eq!(shown.tables[1].rows[0], ["Cp", "1,78", "1,28", "2,28"]);
    assert!(shown.explain[0].contains("Cpk es 1,39: el límite más cercano (LSE)"), "{}", shown.explain[0]);
    assert_eq!(shown.graphs[0].title, "Histograma de capacidad de Diameter");
}

#[test]
fn the_view_says_why_there_are_no_indices_for_too_little_data_or_data_without_spread() {
    let few = valve_pins(json!({}));
    assert_eq!(
        en(&with(&few, json!({ "n": 1, "sigma": { "within": null, "overall": null } }))).explain,
        ["Diameter has too few values to estimate the process spread: a capability analysis needs at least 2."]
    );
    assert!(en(&with(&few, json!({ "sigma": { "within": 0, "overall": 0 } }))).explain[0].contains("do not vary"));
}

#[test]
fn the_capability_plot_runs_a_one_sided_specification_to_the_edge() {
    let texts =
        |within: &str, overall: &str, specs: &str| PlotTexts { within: within.into(), overall: overall.into(), specs: specs.into() };
    let drawing = capability_plot(&CapabilityPlotInput {
        spec: SpecLimits { lsl: None, usl: Some(11.0), target: None },
        title: "Capability plot".into(),
        label: String::new(),
        mean: Some(10.0),
        within: Some(0.1),
        overall: Some(0.2),
        half: 3.0,
        names: texts("Within", "Overall", "Specs"),
        tip: texts("w", "o", "s"),
        decimal: Decimal::Point,
        width: None,
    });
    let lines: Vec<(f64, f64)> = parts(&drawing, "interval")
        .iter()
        .filter_map(|shape| if let Kind::Line { x1, x2, .. } = shape.kind { Some((x1, x2)) } else { None })
        .collect();
    assert_eq!(lines.len(), 3);
    let [within, overall, specs] = [lines[0], lines[1], lines[2]];
    // Overall (±0.6) is wider than within (±0.3), both centered on the mean.
    assert!(((overall.1 - overall.0) - 2.0 * (within.1 - within.0)).abs() < 1e-6);
    assert!(specs.0 < overall.0);
}

#[test]
fn the_capability_histogram_leaves_out_a_curve_without_a_spread_and_the_legend_with_no_curve() {
    let tip = |_: f64, _: f64, _: f64| String::new();
    let names = HistogramNames {
        lsl: "LSL".into(),
        usl: "USL".into(),
        target: "Target".into(),
        within: "Within".into(),
        overall: "Overall".into(),
    };
    let drawing = capability_histogram(&CapabilityHistogramInput {
        spec: SpecLimits { lsl: Some(0.0), usl: None, target: None },
        title: "T".into(),
        x_title: None,
        y_title: "Frequency".into(),
        label: String::new(),
        bins: Bins { edges: &[1.0, 2.0, 3.0], counts: &[2.0, 1.0] },
        n: 3.0,
        mean: Some(1.5),
        within: None,
        overall: Some(0.0),
        names,
        tip: &tip,
        decimal: Decimal::Point,
        width: None,
        height: None,
    });
    let counts: Vec<usize> = ["within", "overall", "legend", "spec-label"].iter().map(|part| parts(&drawing, part).len()).collect();
    assert_eq!(counts, [0, 0, 0, 1]);
}

#[test]
fn the_last_subgroups_join_single_values_by_a_line_broken_where_one_is_missing() {
    let tip = |i: f64, value: f64| format!("{i}: {value}");
    let drawing = last_subgroups_plot(&LastSubgroupsInput {
        title: "Last 5 observations".into(),
        x_title: "Observation".into(),
        y_title: "Values".into(),
        label: String::new(),
        first: 6.0,
        subgroups: vec![vec![1.0], vec![2.0], vec![], vec![3.0], vec![4.0]],
        individuals: true,
        center: Some(2.5),
        x_labels: None,
        tip: &tip,
        decimal: Decimal::Point,
        width: None,
        height: None,
        left_room: None,
    });
    assert_eq!(parts(&drawing, "series").len(), 2);
    let points = parts(&drawing, "point");
    assert_eq!(points.len(), 4);
    assert_eq!(points[0].tip.as_deref(), Some("6: 1"));
    assert_eq!(parts(&drawing, "center").len(), 1);
}
