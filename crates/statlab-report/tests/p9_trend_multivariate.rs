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

fn reference(file: &str, case: &str) -> Value {
    let path = format!("{}/../../src/analyses/references/{file}", env!("CARGO_MANIFEST_DIR"));
    let refs: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    refs["cases"].as_array().unwrap().iter().find(|c| c["name"] == case).unwrap().clone()
}

fn item(case: &str, change: impl Fn(&mut Value)) -> Value {
    let mut value = reference("item-analysis.json", case)["output"].clone();
    change(&mut value);
    let k = value["k"].as_u64().unwrap() as usize;
    let meta = json!({ "names": (1..=k).map(|i| format!("q{i}")).collect::<Vec<_>>() });
    to_serde(&statlab_report::scripts::item_analysis::read_item_analysis(&from_serde(&meta), Some(&from_serde(&value))).unwrap())
}

/// Items that have nothing to do with each other give correlations a little below 0 by chance:
/// they do not hang together, but nothing says to reverse them; only a clearly negative item is
/// read as scored the other way round.
#[test]
fn item_analysis_reverses_only_a_clearly_negative_item() {
    // Four unrelated items in 40 rows, as the gate review found them: alpha −0.386, three items
    // a little below 0.
    let unrelated = item("Seeded random, 4 items, 17 answers", |v| {
        v["n"] = json!(40);
        v["alpha"] = json!(-0.386);
        v["standardize"] = json!(false);
        for (i, r) in [0.05, -0.12, -0.21, -0.09].into_iter().enumerate() {
            v["omitted"][i]["correlation"] = json!(r);
        }
        v["raise"] = json!([1, 2, 3]);
    });
    let text = all_texts(&unrelated);
    assert!(!text.contains("reverse its scale") && !text.contains("reverse-scored"), "{text}");
    assert!(text.contains("the items do not hang together at all"), "{text}");
    assert!(text.contains("q3 does not follow the other items") && text.contains("it sits at -0.2100"), "{text}");
    assert!(text.contains("turning an item's scale round will not change that"), "{text}");
    assert!(text.contains("q2, q3 and q4: item-adjusted total correlation below 0 but within chance"), "{text}");

    // The Learn article as entered: Q5 at −0.821 in 8 rows is clearly scored the other way round.
    let entered = item("The Learn article, as entered", |_| {});
    let text = all_texts(&entered);
    assert!(text.contains("q5 runs against the other items") && text.contains("reverse its scale"), "{text}");
    assert!(!text.contains("does not follow the other items"), "{text}");
}

fn pca(case: &str) -> Value {
    let value = reference("principal-components.json", case)["output"].clone();
    let p = value["eigenvalues"].as_array().unwrap().len();
    let meta = json!({ "names": (1..=p).map(|i| format!("x{i}")).collect::<Vec<_>>() });
    to_serde(
        &statlab_report::scripts::principal_components::read_principal_components(&from_serde(&meta), Some(&from_serde(&value))).unwrap(),
    )
}

/// The first two components' share is said once, and the next step names as many components as
/// pass Kaiser's line, not two when only one does.
#[test]
fn principal_components_say_what_fits() {
    let two = pca("The coffee roastery: 18 coffees, six attributes");
    let text = all_texts(&two);
    let english = text.split("Los componentes principales").next().unwrap();
    assert_eq!(english.matches("together").count(), 1, "{english}");
    assert!(english.contains("so those two are the ones to keep") && english.contains("give the first 2 components names"), "{english}");

    let one = pca("e-Handbook 6.5.5.2: wafers, correlation matrix");
    let text = all_texts(&one);
    assert!(text.contains("Only the first component carries more") && text.contains("give the first component a name"), "{text}");
    assert!(!text.contains("the first 2 components"), "{text}");

    let three = pca("Seeded random, 9 columns, 23 rows");
    let text = all_texts(&three);
    assert!(text.contains("the first 3 together carry") && text.contains("give the first 3 components names"), "{text}");
}
