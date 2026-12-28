//! The readings of the distribution analysis of life data (P11): every reference case
//! (`src/analyses/references/life-distribution.json`) through the engine and the reader as the app
//! runs them, with each message known in both languages, In plain words keeping its rules on every
//! branch the cases take, and every graph drawn without a gap in its numbers; and damaged results
//! read as none or as a sound one, never as a panic.

use serde_json::{Value, json};
use statlab_data::json::{from_serde, to_serde};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_report::i18n::Lang;
use statlab_report::scripts::life_distribution::read_life_distribution;
use statlab_report::views::plain::check;
use statlab_report::views::results::TestResult;
use statlab_report::views::test_result::{known, render, test_view};

fn cases() -> Vec<Value> {
    let path = crate::root().join("src/analyses/references/life-distribution.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// The builder's meta for a case, and the engine's output, or none when it refuses the data.
fn output(case: &Value) -> Option<(Value, Value)> {
    let mut input = case["input"].clone();
    let defaults = json!({
        "analysis": "fit", "families": ["weibull"], "method": "ml", "assumed": null, "positions": "median", "estimate": "kaplan-meier",
        "cuts": [], "percents": [10], "times": [], "confidence": 0.95, "modes": 0,
    });
    for (key, value) in defaults.as_object().unwrap() {
        if input[key].is_null() {
            input[key] = value.clone();
        }
    }
    let value: Value = serde_json::from_str(&statlab_engine::run("stat.reliability.distribution", &input.to_string()).ok()?).unwrap();
    let samples = value["samples"].as_array().unwrap().len();
    let named = |i: usize| if samples == 1 { Value::Null } else { json!(["Current", "New", "Third", "Fourth"][i % 4]) };
    let meta = json!({
        "name": "Hours on test", "end": null, "status": "Status", "group": null, "decimals": 0,
        "samples": (0..samples).map(named).collect::<Vec<_>>(),
        "modeName": "What failed", "modes": ["Capacitor", "Solder joint", "Transistor", "Fan"],
        "analysis": input["analysis"], "distribution": input["families"][0], "method": input["method"], "assumed": input["assumed"],
        "positions": input["positions"], "estimate": input["estimate"], "stopTime": 3000, "stopFailures": 7, "running": ["Running"],
        "confidence": input["confidence"],
    });
    Some((meta, value))
}

fn read(meta: &Value, value: &Value) -> Option<Value> {
    read_life_distribution(&from_serde(meta), Some(&from_serde(value))).map(|result| to_serde(&result))
}

fn texts(result: &Value, key: &str, lang: Lang) -> Vec<String> {
    render(&result[key].as_array().cloned().unwrap_or_default(), 0.0, DEFAULT_REGIONAL, lang)
}

#[test]
fn reads_every_reference_case_in_both_languages() {
    let mut checked = 0;
    let mut wrong = Vec::new();
    for case in cases() {
        let name = case["name"].as_str().unwrap();
        let Some((meta, value)) = output(&case) else { continue };
        let result = read(&meta, &value).unwrap_or_else(|| panic!("{name}: no result"));
        let typed: TestResult = serde_json::from_value(result.clone()).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert!(known(&typed), "{name}: a message without words");
        // Values past 1e12 or below 1e-4 print in scientific notation, and those below 0 with a
        // minus, both of which the check reads as symbols.
        let ordinary = |v: &Value| v.as_f64().is_none_or(|t| t == 0.0 || (1e-4..1e12).contains(&t));
        let input = case["input"]["samples"].as_array().unwrap();
        let ordinary = input.iter().all(|s| ["start", "end"].iter().all(|key| s[*key].as_array().unwrap().iter().all(ordinary)));
        for lang in [Lang::En, Lang::Es] {
            let plain = texts(&result, "plain", lang);
            if ordinary && let Err(error) = check(&plain, lang) {
                wrong.push(format!("{name}: {error}"));
            }
            let view = test_view(&typed, DEFAULT_REGIONAL, lang);
            assert!(!view.tables.is_empty() && !view.graphs.is_empty() && !plain.is_empty() && !view.details.is_empty(), "{name}");
            let words = plain.iter().chain(&view.details).chain(&view.explain);
            for text in words.filter(|text| text.contains('{') || text.contains("NaN") || text.contains("  ")) {
                wrong.push(format!("{name}: {text}"));
            }
            for graph in &view.graphs {
                let shapes = format!("{:?}", graph.drawing.shapes);
                assert!(!shapes.contains("NaN") && !shapes.contains("inf"), "{name}: {}", graph.title);
            }
        }
        checked += 1;
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(checked >= 60, "{checked}");
}

#[test]
fn a_damaged_result_never_breaks_the_reader() {
    let mut some = 0;
    for case in cases().iter().step_by(6) {
        let Some((meta, value)) = output(case) else { continue };
        let paths = paths_of(&value, String::new());
        for (i, path) in paths.iter().step_by(1 + paths.len() / 40).enumerate() {
            let mut broken = value.clone();
            *broken.pointer_mut(path).unwrap() = [Value::Null, json!("x"), json!(-1), json!([])][i % 4].clone();
            if let Some(result) = read(&meta, &broken) {
                let typed: TestResult = serde_json::from_value(result).unwrap();
                test_view(&typed, DEFAULT_REGIONAL, Lang::En);
                some += 1;
            }
        }
    }
    assert!(some > 100, "{some}");
}

fn paths_of(value: &Value, at: String) -> Vec<String> {
    let inner: Vec<(String, &Value)> = match value {
        Value::Object(map) => map.iter().map(|(key, v)| (format!("{at}/{key}"), v)).collect(),
        Value::Array(items) => items.iter().enumerate().take(3).map(|(i, v)| (format!("{at}/{i}"), v)).collect(),
        _ => Vec::new(),
    };
    let mut out: Vec<String> = inner.iter().map(|(path, _)| path.clone()).collect();
    out.extend(inner.into_iter().flat_map(|(path, v)| paths_of(v, path)));
    out
}
