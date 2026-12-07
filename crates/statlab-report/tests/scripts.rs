//! The analyses' builders (`scripts`): every command builds its Show-code Python with every
//! placeholder filled in, its engine input and its saved settings; a saved result runs again, or
//! names its missing columns, or is refused. src/analyses/builders.differential.test.ts holds them
//! to v1's TypeScript byte for byte.

use serde_json::{Value, json};
use statlab_report::run;
use statlab_report::scripts::analyses::ANALYSES;

fn call(command: &str, input: &Value) -> Result<Value, String> {
    run(command, &input.to_string()).map(|output| serde_json::from_str(&output).unwrap())
}

fn worksheet() -> Value {
    let width: Vec<Value> = (0..20)
        .map(|i| if i == 7 { Value::Null } else { json!(10.0 + f64::from((i * 7) % 5) * 0.25 - f64::from(i % 3) * 0.125) })
        .collect();
    let machine: Vec<Value> = (0..20).map(|i| json!(if i < 10 { "Lot 10" } else { "Lot 9" })).collect();
    let count: Vec<Value> = (0..20).map(|i| json!((i * 3) % 7)).collect();
    let size: Vec<Value> = (0..20).map(|_| json!(50)).collect();
    json!({ "columns": [
        { "name": "Width \"mm\"", "type": "numeric", "values": width },
        { "name": "Machine", "type": "text", "values": machine },
        { "name": "Count", "type": "numeric", "values": count },
        { "name": "Size", "type": "numeric", "values": size },
    ] })
}

/// Settings for each command, as its dialog would fill them in.
fn settings(id: &str) -> Value {
    let chart = |subgroup: Value| json!({ "columns": [0], "layout": "column", "subgroup": subgroup, "stage": -1, "tests": [1, 2, 5], "sigma": "rbar", "historical": { "mean": [], "sigma": [] } });
    let capability = json!({
        "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 4 }, "lsl": 9.5, "usl": 11, "target": null,
        "subgroupMethod": "pooled", "individualMethod": "average-mr", "unbiased": true, "historical": { "mean": null, "sigma": null },
        "tolerance": 6, "confidence": { "level": 0.95, "sides": "two" }, "zValues": true, "tests": [1, 2],
    });
    match id {
        "stat.basic.descriptive" => json!({ "columns": [0, 2] }),
        "stat.basic.graphical-summary" => json!({ "columns": [0], "confidence": 0.95 }),
        "stat.basic.normality" => json!({ "column": 0, "test": "ad" }),
        "graph.histogram" => json!({ "columns": [0], "fit": true }),
        "graph.boxplot" | "graph.individual-value" => json!({ "columns": [0], "group": 1, "showMean": true }),
        "graph.time-series" => json!({ "columns": [0, 2], "stamp": -1, "overlay": false }),
        "graph.probability" => json!({ "columns": [0], "distribution": "weibull", "level": 95 }),
        "graph.distribution" => {
            json!({ "distributions": [{ "id": "normal", "values": [0, 1] }], "shade": { "by": "x", "area": "middle", "values": [-1, 1] } })
        }
        "graph.dotplot" => json!({ "columns": [0], "group": 1 }),
        "graph.interval" => json!({ "columns": [0], "group": 1, "bars": "ci", "level": 95, "pooled": true, "showData": true }),
        "graph.scatterplot" => json!({ "ys": [0], "x": 2, "group": 1, "line": "linear" }),
        "graph.matrix" => json!({ "columns": [0, 2, 3], "group": -1, "layout": "lower", "line": true }),
        "graph.bubble" => json!({ "y": 0, "x": 2, "size": 3, "group": 1, "label": -1 }),
        "graph.bar" => {
            json!({ "bars": "counts", "ys": [], "stat": "sum", "categories": [1], "layout": "cluster", "percent": "none", "order": "alphabetical", "labels": true })
        }
        "graph.pie" => {
            json!({ "pies": "counts", "columns": [1], "categories": -1, "by": -1, "order": "worksheet", "combine": null, "labels": "percent" })
        }
        "stat.quality.run-chart" => {
            json!({ "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 1 }, "plot": "mean" })
        }
        "stat.quality.pareto" => json!({ "defects": 1, "frequencies": 2, "by": -1, "combine": 95 }),
        "stat.quality.cause-effect" => {
            json!({ "effect": " Wide parts ", "branches": [{ "label": "", "column": 1 }, { "label": "Methods", "column": -1 }], "dropEmpty": false })
        }
        "stat.quality.chunky-data" => {
            json!({ "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 1 }, "increment": null })
        }
        "stat.quality.capability.normal" | "stat.quality.capability.summary" => capability,
        id if id.starts_with("stat.control-charts.subgroups.") => chart(json!({ "kind": "number", "value": 4 })),
        id if id.starts_with("stat.control-charts.individuals.") => chart(json!({ "kind": "number", "value": 1 })),
        id if id.ends_with(".p") || id.ends_with(".np") || id.ends_with(".u") => {
            let mut chart = chart(json!({ "kind": "column", "column": 3 }));
            chart["columns"] = json!([2]);
            chart
        }
        _ => {
            let mut chart = chart(json!({ "kind": "number", "value": 1 }));
            chart["columns"] = json!([2]);
            chart
        }
    }
}

#[test]
fn every_command_builds_its_python_and_engine_input() {
    assert_eq!(ANALYSES.len(), 34);
    for (id, file_name) in ANALYSES {
        let output = call(
            "build.run",
            &json!({ "id": id, "settings": settings(id), "worksheet": worksheet(), "regional": { "decimal": ".", "dateOrder": "mdy" } }),
        )
        .unwrap();
        let code = output["script"]["code"].as_str().unwrap();
        assert!(code.contains("StatLab (https://statlab.cc)"), "{id}");
        assert!(!code.contains("${"), "{id}: a placeholder is left in its Python");
        assert_eq!(output["fileName"], json!(file_name), "{id}");
        assert_eq!(output["rust"]["command"], json!(id), "{id}");
        assert!(output["rust"]["input"].is_object(), "{id}");
        // The saved settings name their columns, and the data's fingerprint is taken.
        assert!(output["source"]["settings"].is_object(), "{id}");
        if *id != "graph.distribution" {
            assert!(!output["source"]["columns"].as_array().unwrap().is_empty(), "{id}");
            assert!(!output["source"]["data"].as_str().unwrap().is_empty(), "{id}");
        }
        // And it runs again, the same, from them.
        let again = call("build.rerun", &json!({ "id": id, "settings": output["source"]["settings"], "worksheet": worksheet() })).unwrap();
        assert_eq!(again["run"], output, "{id}");
    }
}

#[test]
fn writes_the_data_into_the_python_as_v1_does() {
    let pareto =
        call("build.run", &json!({ "id": "stat.quality.pareto", "settings": settings("stat.quality.pareto"), "worksheet": worksheet() }))
            .unwrap();
    let code = pareto["script"]["code"].as_str().unwrap();
    assert!(code.contains("defects = [\n    \"Lot 10\", \"Lot 10\", \"Lot 10\", \"Lot 10\", \"Lot 10\", \"Lot 10\",\n"), "{code}");
    assert!(code.contains("frequencies = [\n    0, 3, 6, 2, 5, 1, 4, 0, 3, 6,\n"), "{code}");
    assert!(code.contains("combine = 95\n"), "{code}");
    assert_eq!(pareto["meta"], json!({ "defects": "Machine", "frequencies": "Count", "by": null, "combine": 95.0, "decimals": 0 }));

    let fishbone = call(
        "build.run",
        &json!({ "id": "stat.quality.cause-effect", "settings": settings("stat.quality.cause-effect"), "worksheet": worksheet() }),
    )
    .unwrap();
    let code = fishbone["script"]["code"].as_str().unwrap();
    assert!(code.contains("effect = \"Wide parts\"\n"), "{code}");
    assert!(code.contains("    (\"Machine\", [\n        \"Lot 10\", "), "{code}");
    assert!(code.contains("    (\"Methods\", []),\n"), "{code}");
    assert!(code.contains("drop_empty = False\n"), "{code}");
    assert_eq!(fishbone["rust"]["input"]["effect"], json!("Wide parts"));

    let descriptive = call(
        "build.run",
        &json!({ "id": "stat.basic.descriptive", "settings": settings("stat.basic.descriptive"), "worksheet": worksheet() }),
    )
    .unwrap();
    assert_eq!(descriptive["meta"][0]["name"], json!("Width \"mm\""));
    assert_eq!(descriptive["meta"][0]["decimals"], json!(3));
    assert!(descriptive["script"]["code"].as_str().unwrap().contains("nan"));
}

#[test]
fn puts_text_in_the_browsers_order_from_its_ranks() {
    let input =
        |ranks: Value| json!({ "id": "graph.boxplot", "settings": settings("graph.boxplot"), "worksheet": worksheet(), "ranks": ranks });
    // Numeric collation puts "Lot 9" before "Lot 10"; code-unit order puts it after.
    let natural = call("build.run", &input(json!({ "Lot 9": 0, "Lot 10": 1 }))).unwrap();
    let plain = call("build.run", &input(json!({}))).unwrap();
    let groups =
        |run: &Value| run["meta"]["series"].as_array().unwrap().iter().map(|s| s["group"].as_str().unwrap().to_owned()).collect::<Vec<_>>();
    assert_eq!(groups(&natural), ["Lot 9", "Lot 10"]);
    assert_eq!(groups(&plain), ["Lot 10", "Lot 9"]);
}

#[test]
fn names_missing_columns_and_refuses_settings_out_of_shape() {
    let sheet = worksheet();
    assert_eq!(
        call(
            "build.rerun",
            &json!({ "id": "stat.basic.descriptive", "settings": { "columns": ["Gone", "Machine", "Gone"] }, "worksheet": sheet })
        )
        .unwrap(),
        json!({ "missing": ["Gone"] })
    );
    assert_eq!(
        call("build.rerun", &json!({ "id": "stat.basic.descriptive", "settings": { "columns": 3 }, "worksheet": sheet })).unwrap(),
        json!({ "invalid": true })
    );
    // A Pareto chart combining at 100% or more breaks the dialog's rule.
    assert_eq!(call("build.rerun", &json!({ "id": "stat.quality.pareto", "settings": { "defects": "Machine", "frequencies": null, "by": null, "combine": 100 }, "worksheet": sheet })).unwrap(), json!({ "invalid": true }));
    assert_eq!(
        call("build.run", &json!({ "id": "stat.nothing", "settings": {}, "worksheet": sheet })),
        Err("Unknown analysis: stat.nothing".to_owned())
    );
    assert_eq!(
        call("build.run", &json!({ "id": "graph.histogram", "settings": { "columns": [0] }, "worksheet": sheet })),
        Err("The settings lack fit.".to_owned())
    );
}
