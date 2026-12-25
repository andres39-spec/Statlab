//! What the P9 gate review found in the readings of trend analysis, item analysis, principal
//! components and clustering, held: each branch says what the result shows, in both languages, and
//! In plain words keeps its rules.

use serde_json::{Value, json};
use statlab_data::json::{from_serde, to_serde};
use statlab_report::i18n::Lang;

fn texts(result: &Value, key: &str, lang: Lang) -> Vec<String> {
    let messages: Vec<Value> = result[key].as_array().cloned().unwrap_or_default();
    statlab_report::views::test_result::render(&messages, 0.0, statlab_data::regional::DEFAULT_REGIONAL, lang)
}

/// Every text of a result in both languages, with In plain words held to its rules.
fn all_texts(result: &Value) -> String {
    let mut out = String::new();
    for lang in [Lang::En, Lang::Es] {
        let plain = texts(result, "plain", lang);
        statlab_report::views::plain::check(&plain, lang).unwrap();
        for key in ["plain", "details", "readings"] {
            for text in texts(result, key, lang) {
                assert!(!text.contains('{'), "{text}");
                out.push_str(&text);
                out.push('\n');
            }
        }
    }
    out
}

fn trend(case: &str, change: impl Fn(&mut Value)) -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/trend-analysis.json");
    let refs: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let case = refs["cases"].as_array().unwrap().iter().find(|c| c["name"] == case).unwrap().clone();
    let mut value = case["output"].clone();
    let values = case["input"]["values"].clone();
    value["length"] = json!(values.as_array().unwrap().len());
    value["values"] = values;
    value["missing"] = json!(0);
    value["ceiling"] = json!(value["asymptote"].is_number());
    change(&mut value);
    let meta = json!({ "column": "Sales", "rows": value["length"], "decimals": 2 });
    to_serde(&statlab_report::scripts::trend_analysis::read_trend(&from_serde(&meta), Some(&from_serde(&value))).unwrap())
}

/// An S-curve with b₂ > 1 falls: 10ᵃ/b₀ is where it starts, not an asymptote it nears.
#[test]
fn a_falling_s_curve_labels_its_starting_level() {
    let falling = trend("A falling S-curve", |_| {});
    let tables = serde_json::to_string(&falling["tables"]).unwrap();
    assert!(tables.contains("trStartLevel") && !tables.contains("trAsymptote"), "{tables}");
    let text = all_texts(&falling);
    assert!(text.contains("10ᵃ/b₀ = 485.072 is the curve's starting level"), "{text}");
    assert!(text.contains("falls and levels off toward a floor near 0"), "{text}");
    assert!(!text.contains("Asymptote 10ᵃ/b₀"), "{text}");

    // A rising S-curve keeps its ceiling.
    let census = trend("The census of the United States, 1790 to 1950, S-curve", |_| {});
    let text = all_texts(&census);
    assert!(text.contains("Asymptote 10ᵃ/b₀ = 201.155") && text.contains("toward a ceiling of about 201.155"), "{text}");

    // b₁ < 0 with b₂ < 1: the curve falls toward 10ᵃ/b₀ from above.
    let from_above = trend("The census of the United States, 1790 to 1950, S-curve", |v| {
        v["coefficients"][1] = json!(-2.0);
    });
    let text = all_texts(&from_above);
    assert!(text.contains("falls and levels off toward a floor of about 201.155"), "{text}");

    // b₀ ≤ 0 with b₂ > 1: no starting level, a fall toward 0.
    let no_start = trend("A falling S-curve", |v| {
        v["coefficients"][0] = json!(-0.5);
        v["asymptote"] = Value::Null;
        v["ceiling"] = json!(false);
    });
    let text = all_texts(&no_start);
    assert!(text.contains("as t grows it falls toward 0") && text.contains("it falls toward 0 over these data"), "{text}");
    assert!(!text.contains("rises without a ceiling"), "{text}");
}
