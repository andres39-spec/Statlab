//! Ordinal and nominal logistic regression (P11) through the report: the reader makes a "test"
//! result of each reference case's output (`src/analyses/references/category-regression.json`,
//! which the engine's tests hold it to), and In plain words keeps its rules in both languages on
//! every branch they take.

use serde_json::{Value, json};
use statlab_data::json::{from_serde, to_serde};
use statlab_report::i18n::Lang;
use statlab_report::scripts::category_regression::read_category_regression;

fn cases() -> Vec<Value> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/category-regression.json");
    let refs: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    refs["cases"].as_array().unwrap().clone()
}

/// A factor's levels, named without the symbols some of the reference cases use.
fn levels(factor: &Value) -> Vec<String> {
    (1..=factor["levels"].as_array().unwrap().len()).map(|i| format!("Level {i}")).collect()
}

/// The builder's meta for a reference case, its names given.
fn meta(case: &Value, categories: &[&str], continuous: &[&str]) -> Value {
    let input = &case["input"];
    let ordinal = case["kind"] == "ordinal";
    let count = input["categories"].as_u64().unwrap() as usize;
    let named = |given: &[&str], i: usize, other: &str| given.get(i).map_or_else(|| format!("{other} {}", i + 1), |&name| name.to_owned());
    let columns = input["continuous"].as_array().cloned().unwrap_or_default();
    let factors = input["categorical"].as_array().cloned().unwrap_or_default();
    let predict = &input["predict"];
    json!({
        "ordinal": ordinal,
        "response": "Grade",
        "categories": (0..count).map(|k| named(categories, k, "Grade")).collect::<Vec<_>>(),
        "reference": if ordinal { Value::Null } else { input["reference"].clone() },
        "frequencies": null,
        "continuous": (0..columns.len()).map(|i| named(continuous, i, "Dial")).collect::<Vec<_>>(),
        "ranges": [],
        "categorical": factors.iter().enumerate().map(|(i, f)| json!({ "name": format!("Machine {}", i + 1), "levels": levels(f) })).collect::<Vec<_>>(),
        "terms": input["terms"],
        "model": if input["terms"].as_array().unwrap().iter().any(|term| term[0] == term[1]) { "quadratic" } else { "linear" },
        "link": if ordinal { input["link"].as_str().map_or(json!("logit"), |link| json!(link)) } else { Value::Null },
        "level": 100.0 * input["level"].as_f64().unwrap_or(0.95),
        "predict": if predict.is_object() {
            json!({
                "continuous": predict["continuous"],
                "categorical": predict["categorical"].as_array().into_iter().flatten().map(|codes| {
                    codes.as_array().unwrap().iter().map(|c| json!(format!("Level {}", c.as_u64().unwrap() + 1))).collect::<Vec<_>>()
                }).collect::<Vec<_>>(),
            })
        } else { Value::Null },
    })
}

fn read(case: &Value, meta: &Value) -> Value {
    let id = if case["kind"] == "ordinal" { "stat.regression.ordinal-logistic" } else { "stat.regression.nominal-logistic" };
    let read = read_category_regression(id, &from_serde(meta), Some(&from_serde(&case["output"])));
    to_serde(&read.unwrap_or_else(|| panic!("{}: no result", case["name"])))
}

fn texts(result: &Value, key: &str, lang: Lang) -> Vec<String> {
    let messages: Vec<Value> = result[key].as_array().cloned().unwrap_or_default();
    statlab_report::views::test_result::render(&messages, 0.0, statlab_data::regional::DEFAULT_REGIONAL, lang)
}

#[test]
fn reads_every_reference_case_and_keeps_plain_words_plain() {
    let cases = cases();
    assert!(cases.len() >= 27);
    for case in &cases {
        let result = read(case, &meta(case, &[], &[]));
        // Values past 1e15 or below 1e-6 print in scientific notation, whose + and − the check
        // reads as symbols; their plain words are held to the rest.
        let columns = case["input"]["continuous"].as_array().unwrap();
        let ordinary = columns
            .iter()
            .flat_map(|c| c.as_array().unwrap())
            .filter_map(Value::as_f64)
            .all(|y| y == 0.0 || (1e-6..1e15).contains(&y.abs()));
        for lang in [Lang::En, Lang::Es] {
            let plain = texts(&result, "plain", lang);
            if std::env::var("SHOW").is_ok() {
                println!(
                    "\n==== {} ({lang:?})\n{}\n---- details\n{}\n---- readings\n{}",
                    case["name"],
                    plain.join("\n"),
                    texts(&result, "details", lang).join("\n"),
                    texts(&result, "readings", lang).join("\n")
                );
            }
            if ordinary {
                statlab_report::views::plain::check(&plain, lang).unwrap_or_else(|error| panic!("{}: {error}", case["name"]));
            }
            let details = texts(&result, "details", lang);
            assert!(details.len() >= 6, "{}", case["name"]);
            assert!(
                details.iter().chain(&plain).chain(&texts(&result, "readings", lang)).all(|text| !text.contains('{')),
                "{}: {details:?}",
                case["name"]
            );
        }
    }
}
