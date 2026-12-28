//! Moving average, single and double exponential smoothing (P9) through the report: the reader
//! makes a "test" result of each reference case's output (`src/analyses/references/smoothing.json`,
//! which the engine's tests hold it to), In plain words keeps its rules in both languages on every
//! branch they take, and a weight of 0 is told as the part that never moves.

use serde_json::{Value, json};
use statlab_data::json::{from_serde, to_serde};
use statlab_report::i18n::Lang;
use statlab_report::scripts::smoothing::read_smoothing;

fn cases() -> Vec<Value> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/smoothing.json");
    let refs: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    refs["cases"].as_array().unwrap().clone()
}

fn read(case: &Value) -> Value {
    let meta = json!({ "name": "Demand", "values": case["input"]["values"], "decimals": 2 });
    let read = read_smoothing(&from_serde(&meta), Some(&from_serde(&case["output"])));
    to_serde(&read.unwrap_or_else(|| panic!("{}: no result", case["name"])))
}

fn texts(result: &Value, key: &str, lang: Lang) -> Vec<String> {
    let messages: Vec<Value> = result[key].as_array().cloned().unwrap_or_default();
    statlab_report::views::test_result::render(&messages, 0.0, statlab_data::regional::DEFAULT_REGIONAL, lang)
}

#[test]
fn reads_every_reference_case_and_keeps_plain_words_plain() {
    let cases = cases();
    assert!(cases.len() >= 30);
    for case in &cases {
        let result = read(case);
        // Values past 1e15 or below 1e-6 print in scientific notation, whose + and − the check
        // reads as symbols; their plain words are held to the rest.
        let values = case["input"]["values"].as_array().unwrap();
        let ordinary = values.iter().filter_map(Value::as_f64).all(|y| y == 0.0 || (1e-6..1e15).contains(&y.abs()));
        for lang in [Lang::En, Lang::Es] {
            let plain = texts(&result, "plain", lang);
            if ordinary {
                statlab_report::views::plain::check(&plain, lang).unwrap_or_else(|error| panic!("{}: {error}", case["name"]));
            }
            let details = texts(&result, "details", lang);
            assert!(!details.is_empty(), "{}", case["name"]);
            assert!(details.iter().chain(&plain).all(|text| !text.contains('{')), "{}: {details:?}", case["name"]);
        }
    }
}

#[test]
fn tells_a_weight_of_zero_as_the_part_that_never_moves() {
    let cases = cases();
    let find = |name: &str| cases.iter().find(|case| case["name"] == name).unwrap();
    let plain = |name: &str, lang| texts(&read(find(name)), "plain", lang).join(" ");
    let details = |name: &str| texts(&read(find(name)), "details", Lang::En).join(" ");

    assert!(plain("The inserts, α = 0", Lang::En).contains("the running average never moves from where it starts"));
    assert!(plain("The inserts, α = 0", Lang::Es).contains("el promedio continuo nunca se mueve de donde empieza"));
    let level = plain("The fittings, α = 0, γ = 0.4", Lang::En);
    assert!(level.contains("so the share for the climb, 40%, makes no difference"), "{level}");
    assert!(details("The fittings, α = 0, γ = 0.4").contains("whatever γ"));
    assert!(details("The fittings, α = 0, γ = 0.4").contains("from 0 to 1"));
    // A trend weight of 0 alone keeps the usual words: the climb moves none of the way.
    let trend = plain("The fittings, α = 0.3, γ = 0", Lang::En);
    assert!(trend.contains("Each new value moves the level 30% of the way"), "{trend}");

    // An optimal level weight of 0, with γ given as 0: the starting line alone.
    let mut best = find("The Learn article’s fittings, optimal").clone();
    best["output"]["alpha"] = json!(0.0);
    best["output"]["gamma"] = json!(0.0);
    let result = read(&best);
    for lang in [Lang::En, Lang::Es] {
        let words = texts(&result, "plain", lang);
        statlab_report::views::plain::check(&words, lang).unwrap();
        assert!(words.join(" ").contains(if lang == Lang::En {
            "by the starting straight line alone"
        } else {
            "solo con la recta inicial"
        }));
    }
}
