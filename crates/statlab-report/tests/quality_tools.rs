//! The run chart, Pareto chart, chunky-data check and cause-and-effect diagram, as v1's
//! `src/analyses/qualityTools.test.ts` checked them: the project-file check, the Python, the views
//! and the drawings.

mod common;

use common::{build_in, checks, code, comma, en, es, point, sheet, with};
use serde_json::{Value, json};
use statlab_data::worksheet::Worksheet;
use statlab_report::charts::axes::{Decimal, text_width};
use statlab_report::charts::fishbone::{Branch, FishboneInput, fishbone_drawing};
use statlab_report::charts::pareto::{ParetoBarInput, ParetoInput, pareto_drawing};
use statlab_report::charts::shapes::{ColorRole, Kind};

fn run_result() -> Value {
    json!({ "kind": "run-chart", "plot": "mean", "rows": [{
        "name": "Cycle time", "decimals": 1, "n": 8, "missing": 1, "grouped": false, "labels": null,
        "rows": (1..=9).map(|i| [i, i]).collect::<Vec<_>>(),
        "points": [14.2, 13.8, 14.5, null, 14.1, 15.2, 15.0, 15.3, 15.1],
        "observations": null, "median": 14.75,
        "about": { "runs": 2, "expected": 5, "above": 4, "below": 4, "onMedian": 0, "longest": 4, "first": 0, "last": 4, "z": -2.29, "clustering": 0.011, "mixtures": 0.989 },
        "updown": { "runs": 5, "expected": 5, "flat": 0, "longest": 2, "first": 1, "last": 2, "z": 0, "trends": 0.5, "oscillation": 0.5 },
    }] })
}

fn pareto_result() -> Value {
    let bar = |label: Value, count: f64, cumulative: f64, combined: u32| json!({ "label": label, "count": count, "percent": count, "cumulative": cumulative, "combined": combined });
    json!({ "kind": "pareto", "defects": "Defect", "frequencies": null, "by": null, "combine": 95, "decimals": 0, "missingBy": 0, "groups": [{
        "name": null, "total": 100, "missing": 2,
        "bars": [bar(json!("Scratch"), 50.0, 50.0, 0), bar(json!("Dent"), 30.0, 80.0, 0), bar(json!("Burr"), 10.0, 90.0, 0), bar(json!("Porosity"), 6.0, 96.0, 0), bar(Value::Null, 4.0, 100.0, 3)],
    }] })
}

fn chunky_result() -> Value {
    json!({ "kind": "chunky", "rows": [{
        "name": "Pin", "decimals": 2, "n": 6, "missing": 0, "individual": true, "increment": 0.01, "given": false, "distinct": 3, "sigma": 0.004432,
        "labels": null, "rows": (1..=6).map(|i| [i, i]).collect::<Vec<_>>(),
        "ranges": [null, 0.01, 0, 0, 0.01, 0],
        "center": [null, 0.005, 0.005, 0.005, 0.005, 0.005],
        "ucl": [null, 0.01634, 0.01634, 0.01634, 0.01634, 0.01634],
        "lcl": [null, null, null, null, null, null],
        "limits": [{ "n": 2, "ranges": 5, "zeros": 3, "center": 0.005, "ucl": 0.01634, "lcl": null, "values": 2, "verdict": "severe" }],
    }] })
}

fn cause_result() -> Value {
    json!({ "kind": "cause-effect", "effect": "Shaft too large", "branches": [
        { "label": "Personnel", "causes": ["Training", "Fatigue"] },
        { "label": "Machines", "causes": ["Worn tool"] },
        { "label": "Methods", "causes": [] },
    ] })
}

/// The result with its first row changed.
fn first_row(result: &Value, change: Value) -> Value {
    with(result, json!({ "rows": [with(&result["rows"][0], change)] }))
}

#[test]
fn results_pass_the_project_file_check_when_whole_and_only_then() {
    for result in [run_result(), pareto_result(), chunky_result(), cause_result()] {
        assert!(checks(&result), "{result}");
    }
    let run = run_result();
    let about = with(&run["rows"][0]["about"], json!({ "first": 99 }));
    let pareto = pareto_result();
    let odd_bar = json!([{ "label": 3, "count": 1, "percent": 1, "cumulative": 1, "combined": 0 }]);
    let chunky = chunky_result();
    let verdict = with(&chunky["rows"][0]["limits"][0], json!({ "verdict": "fine" }));
    for broken in [
        first_row(&run, json!({ "points": [1, 2] })),
        first_row(&run, json!({ "about": about })),
        with(&run, json!({ "plot": "mode" })),
        with(&pareto, json!({ "combine": 120 })),
        with(&pareto, json!({ "groups": [with(&pareto["groups"][0], json!({ "bars": odd_bar }))] })),
        first_row(&chunky, json!({ "limits": [verdict] })),
        first_row(&chunky, json!({ "ranges": [0.01] })),
        with(&cause_result(), json!({ "branches": [{ "label": "A", "causes": [1] }] })),
    ] {
        assert!(!checks(&broken), "{broken}");
    }
}

fn worksheet() -> Worksheet {
    sheet(json!({ "columns": [
        { "name": "Diameter", "type": "numeric", "values": [10.01, 10.02, null, 10.0] },
        { "name": "Defect", "type": "text", "values": ["Dent", "  ", "Burr \"big\"", null] },
        { "name": "Cost", "type": "numeric", "values": [1.5, 2, null, 4] },
        { "name": "When", "type": "date", "values": [1_796_256_000_000.0, null, null, null] },
    ] }))
}

#[test]
fn scripts_write_single_values_or_subgroups_and_the_plotted_statistic() {
    let settings = |size: u32, plot: &str| json!({ "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": size }, "plot": plot });
    let single = build_in("stat.quality.run-chart", &worksheet(), settings(1, "median"), point());
    assert!(code(&single).contains("\"values\": [\n        10.01, 10.02, nan, 10,"), "{}", code(&single));
    assert!(code(&single).contains("plot = \"median\""));
    let chart = &single["meta"]["charts"][0];
    assert_eq!(
        (&chart["name"], &chart["grouped"], &chart["observations"], &chart["labels"]),
        (&json!("Diameter"), &json!(false), &Value::Null, &Value::Null)
    );
    let groups = build_in("stat.quality.run-chart", &worksheet(), settings(2, "mean"), point());
    assert!(code(&groups).contains("            [10.01, 10.02],\n            [nan, 10],"), "{}", code(&groups));
    assert_eq!(groups["meta"]["charts"][0]["observations"], json!([[10.01, 10.02], [null, 10.0]]));
}

#[test]
fn scripts_write_categories_as_the_worksheet_shows_them_blank_cells_as_none() {
    let run = build_in("stat.quality.pareto", &worksheet(), json!({ "defects": 1, "frequencies": 2, "by": 3, "combine": 90 }), comma());
    for line in [
        "defects = [\n    \"Dent\", None, \"Burr \\\"big\\\"\", None,\n]",
        "frequencies = [\n    1.5, 2, nan, 4,\n]",
        "groups = [\n    \"03/12/2026\", None, None, None,\n]",
        "combine = 90",
    ] {
        assert!(code(&run).contains(line), "{line}\n{}", code(&run));
    }
    assert_eq!(run["meta"], json!({ "defects": "Defect", "frequencies": "Cost", "by": "When", "combine": 90.0, "decimals": 1 }));
    let plain =
        build_in("stat.quality.pareto", &worksheet(), json!({ "defects": 1, "frequencies": -1, "by": -1, "combine": null }), point());
    assert!(code(&plain).contains("frequencies = None\n"));
}

#[test]
fn scripts_pass_the_increment_only_when_it_is_a_positive_number() {
    let settings = |increment: f64| json!({ "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 1 }, "increment": increment });
    assert!(code(&build_in("stat.quality.chunky-data", &worksheet(), settings(0.005), point())).contains("increment = 0.005\n"));
    let found = build_in("stat.quality.chunky-data", &worksheet(), settings(-1.0), point());
    assert!(code(&found).contains("increment = None\n"));
    assert_eq!(
        found["meta"],
        json!({ "given": false, "checks": [{ "name": "Diameter", "decimals": 2, "individual": true, "labels": null, "rows": [[1, 1], [2, 2], [3, 3], [4, 4]] }] })
    );
}

#[test]
fn scripts_name_a_branch_after_its_column_when_it_has_no_name_and_drop_branches_with_neither() {
    let settings = json!({ "effect": "Oversize", "branches": [{ "label": "", "column": 1 }, { "label": "  ", "column": -1 }, { "label": "Methods", "column": -1 }], "dropEmpty": true });
    let run = build_in("stat.quality.cause-effect", &worksheet(), settings, point());
    assert!(
        code(&run).contains("    (\"Defect\", [\n        \"Dent\", \"  \", \"Burr \\\"big\\\"\", None,\n    ]),\n    (\"Methods\", []),"),
        "{}",
        code(&run)
    );
    assert!(code(&run).contains("drop_empty = True"));
    assert_eq!(run["script"]["packages"], json!([]));
}

fn no_placeholder(text: &str) -> bool {
    !text
        .split('{')
        .skip(1)
        .any(|rest| rest.find('}').is_some_and(|end| end > 0 && rest[..end].chars().all(|c| c.is_alphanumeric() || c == '_')))
}

#[test]
fn the_run_chart_reads_the_runs_in_words_and_shows_both_tests() {
    let shown = en(&run_result());
    assert_eq!(shown.captions, [Some("Runs about the median".to_owned()), Some("Runs up or down".to_owned())]);
    assert_eq!(shown.tables[0].rows[0], ["Cycle time", "8", "14.750", "2", "5.000", "4", "0.011", "0.989"]);
    let text = shown.explain.join(" ");
    for words in [
        "fewer runs about the median than chance would give (2, where about 5.0 are expected; p = 0.011 for clustering)",
        "The longest run about the median has 4 points, from observation 1 to observation 5.",
        "no sign of trends or oscillation",
        "With fewer than 10 points",
    ] {
        assert!(text.contains(words), "{words}\n{text}");
    }
    assert_eq!(shown.graphs[0].title, "Run chart of Cycle time");
    assert!(shown.graphs[0].svg.contains("Median=14.750"));
    assert_eq!(shown.graphs[0].count("point"), 8);
}

#[test]
fn the_run_chart_draws_each_subgroups_values_behind_its_point_and_speaks_spanish() {
    let run = run_result();
    let observations: Vec<Value> = run["rows"][0]["points"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_f64().map_or(json!([]), |v| json!([v - 0.1, v + 0.1])))
        .collect();
    let shown = es(&first_row(&run, json!({ "grouped": true, "observations": observations })));
    assert_eq!(shown.graphs[0].count("observation"), 16);
    assert_eq!(shown.graphs[0].title, "Gráfica de corridas de Cycle time");
    let text = shown.explain.join(" ");
    assert!(text.contains("p = 0,011 para agrupamiento"));
    assert!(text.contains("Cada punto es la media de un subgrupo."));
    assert!(no_placeholder(&text), "{text}");
}

#[test]
fn the_pareto_chart_names_the_vital_few_and_what_other_holds() {
    let shown = en(&pareto_result());
    assert_eq!(shown.tables[0].rows.last().unwrap(), &["Other (3 categories)", "4", "4.0%", "100.0%"]);
    let text = shown.explain.join(" ");
    for words in [
        "7 categories, 100 in all. The largest, Scratch, accounts for 50.0% of the total.",
        "The first 2 of the 7 categories (Scratch, Dent) account for 80.0% of the total",
        "Other combines the 3 smallest categories (4.0% of the total), after the cumulative percent passed 95%.",
        "2 rows without a category",
    ] {
        assert!(text.contains(words), "{words}\n{text}");
    }
    let graph = &shown.graphs[0];
    assert_eq!((graph.count("bar"), graph.count("other")), (4, 1));
    assert!(graph.svg.contains(">100%<"));
}

#[test]
fn the_pareto_chart_says_when_no_few_categories_stand_out_and_titles_each_by_group() {
    let bars: Vec<Value> = ["P", "Q", "R", "S", "T"]
        .iter()
        .enumerate()
        .map(|(k, label)| json!({ "label": label, "count": 10, "percent": 20, "cumulative": 20 * (k + 1), "combined": 0 }))
        .collect();
    let flat = with(&pareto_result(), json!({ "by": "Shift", "groups": [{ "name": "A", "total": 50, "missing": 0, "bars": bars }] }));
    let shown = es(&flat);
    assert_eq!(shown.graphs[0].title, "Diagrama de Pareto de Defect, Shift = A");
    assert!(shown.explain.join(" ").contains("Se necesitan 4 de las 5 categorías para llegar al 80% del total"));
}

#[test]
fn the_pareto_chart_writes_long_category_names_upward() {
    let bars = (0..8)
        .map(|k| ParetoBarInput {
            label: format!("A rather long defect name {k}"),
            count: f64::from(8 - k),
            cumulative: None,
            other: false,
            tip: String::new(),
            cumulative_tip: String::new(),
        })
        .collect();
    let drawing = pareto_drawing(&ParetoInput {
        title: "T".into(),
        subtitle: None,
        label: "L".into(),
        y_title: "Count".into(),
        percent_title: "Percent".into(),
        bars,
        total: 0.0,
        decimal: Decimal::Point,
    });
    let ticks: Vec<&Kind> = drawing.shapes.iter().filter(|shape| shape.is_part("x-tick")).map(|shape| &shape.kind).collect();
    assert_eq!(ticks.len(), 8);
    assert!(ticks.iter().all(|kind| matches!(kind, Kind::Text { rotate: Some(r), .. } if *r == -90.0)));
    assert!(drawing.height > 380.0);
    // The names fit between the axis and the foot of the drawing.
    let axis = drawing
        .shapes
        .iter()
        .filter_map(|shape| if let Kind::Rect { y, h, .. } = shape.kind { Some(y + h) } else { None })
        .fold(f64::NEG_INFINITY, f64::max);
    for tick in ticks {
        let Kind::Text { y, text, size, .. } = tick else { continue };
        assert!(*y > axis);
        assert!(y + text_width(text, size.unwrap_or(12.0)) <= drawing.height);
    }
    // No percent axis without a total.
    assert!(!drawing.shapes.iter().any(|shape| shape.is_part("percent-tick")));
}

#[test]
fn the_chunky_data_check_gives_the_verdict_the_zero_ranges_and_the_rule_and_draws_the_possible_values() {
    let shown = en(&chunky_result());
    let text = shown.explain.join(" ");
    for words in [
        "Pin was recorded in steps of 0.01: 3 different values among 6.",
        "the range can take only 2 values: the data are severely chunky",
        "3 of the 5 ranges are zero.",
        "The rule (Wheeler)",
    ] {
        assert!(text.contains(words), "{words}\n{text}");
    }
    assert_eq!(shown.tables[1].rows[0], ["Pin", "moving ranges", "5", "3", "*", "0.0163", "2", "severely chunky"]);
    let graph = &shown.graphs[0];
    assert_eq!((graph.count("level"), graph.count("grid")), (2, 0));
    assert_eq!(graph.title, "Moving range chart of Pin with the possible ranges");
}

#[test]
fn the_chunky_data_check_says_when_every_value_is_equal_and_speaks_spanish() {
    let chunky = chunky_result();
    let constant = first_row(
        &chunky,
        json!({ "increment": null, "distinct": 1, "ranges": [null, 0, 0, 0, 0, 0], "limits": [with(&chunky["rows"][0]["limits"][0], json!({ "values": 1, "ucl": 0, "zeros": 5 }))] }),
    );
    assert!(en(&constant).explain[0].contains("All 6 values of Pin are equal"), "{}", en(&constant).explain[0]);
    let text = es(&chunky).explain.join(" ");
    assert!(text.contains("Pin se registró en pasos de 0,01"));
    assert!(no_placeholder(&text), "{text}");
}

#[test]
fn the_cause_and_effect_diagram_counts_the_causes_names_the_empty_branches_and_lists_them_all() {
    let shown = en(&cause_result());
    assert_eq!(
        shown.explain[0],
        "The diagram lists 3 possible causes of Shaft too large on 3 branches. The branch with the most is Personnel (2)."
    );
    assert_eq!(shown.explain[1], "No causes yet under: Methods.");
    assert_eq!(
        shown.tables[0].rows,
        [["Personnel", "2", "Training, Fatigue"], ["Machines", "1", "Worn tool"], ["Methods", "0", "(none yet)"]]
    );
    let graph = &shown.graphs[0];
    assert_eq!((graph.count("branch"), graph.count("cause")), (3, 3));
    assert!(graph.svg.contains("Shaft too large"));
}

#[test]
fn the_cause_and_effect_diagram_writes_up_to_12_causes_on_a_branch_and_counts_the_rest() {
    let more = |count: usize| format!("+{count} more");
    let drawing = fishbone_drawing(&FishboneInput {
        title: "T".into(),
        label: "L".into(),
        effect: String::new(),
        placeholder: "Effect".into(),
        branches: vec![Branch { label: "Methods".into(), causes: (1..=15).map(|k| format!("Cause {k}")).collect() }],
        more: &more,
    });
    assert_eq!(drawing.shapes.iter().filter(|shape| shape.is_part("cause")).count(), 12);
    let rest = drawing.shapes.iter().find(|shape| shape.is_part("cause-more")).unwrap();
    assert!(matches!(&rest.kind, Kind::Text { text, .. } if text == "+3 more"));
    assert_eq!(rest.tip.as_deref(), Some("Cause 13; Cause 14; Cause 15"));
    let effect = drawing.shapes.iter().find(|shape| shape.is_part("effect-text")).unwrap();
    assert!(matches!(&effect.kind, Kind::Text { text, color: ColorRole::Muted, .. } if text == "Effect"));
}
