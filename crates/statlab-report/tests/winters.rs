//! Winters' method (P9) through the report: the reader makes a "test" result of each reference
//! case's output (`src/analyses/references/winters.json`, which the engine's tests hold it to), and
//! In plain words keeps its rules in both languages on every branch they take.

use serde_json::{Value, json};
use statlab_data::json::{from_serde, to_serde};
use statlab_report::i18n::Lang;
use statlab_report::scripts::winters::read_winters;

fn cases() -> Vec<Value> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/winters.json");
    let text = std::fs::read_to_string(path).unwrap();
    let refs: Value = serde_json::from_str(&text).unwrap();
    refs["cases"].as_array().unwrap().clone()
}

/// The engine's output for a reference case: the reference's numbers with the settings it echoes.
fn output(case: &Value) -> Value {
    let input = &case["input"];
    let mut value = case["output"].clone();
    value["length"] = input["length"].clone();
    value["model"] = input["model"].clone();
    value["optimized"] = json!(case["optimize"] == json!(true));
    value["confidence"] = json!(input.get("confidence").and_then(Value::as_f64).unwrap_or(0.95));
    value
}

fn read(case: &Value) -> Value {
    let meta = json!({ "name": "Shipments", "decimals": 0 });
    let read = read_winters(&from_serde(&meta), Some(&from_serde(&output(case))));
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
            let readings = texts(&result, "readings", lang);
            assert!(!details.is_empty() && !readings.is_empty(), "{}", case["name"]);
            assert!(details.iter().chain(&plain).chain(&readings).all(|text| !text.contains('{')), "{}: {details:?}", case["name"]);
        }
    }
}

#[test]
fn says_what_the_forecasts_promise_and_where_they_held() {
    let cases = cases();
    let find = |name: &str| cases.iter().find(|case| case["name"] == name).unwrap();

    // The coffee roastery: the total for 2027, December's forecast and its limits.
    let coffee = read(find("The coffee roastery"));
    let plain = texts(&coffee, "plain", Lang::En).join(" ");
    assert!(plain.contains("From period 60 it forecasts the next 12 periods, adding up to about 29800."), "{plain}");
    assert!(plain.contains("For period 72 it expects 3762, and the range from 3511 to 4013"), "{plain}");
    assert!(plain.contains("missed by 4.79% of the actual value on average"), "{plain}");
    assert_eq!(coffee["tables"].as_array().unwrap().len(), 5);
    assert_eq!(coffee["curves"][0]["series"].as_array().unwrap().len(), 5);

    // From an origin inside the series, the values after it check the forecasts.
    let inside = read(find("The coffee roastery from an origin inside, at 99%"));
    let plain = texts(&inside, "plain", Lang::En).join(" ");
    assert!(plain.contains("the 10 values after period 50 show how they would have done"), "{plain}");

    // A series with a 0 takes MAPE over the rest, and says so in The details.
    let zero = read(find("A zero in an additive series"));
    let details = texts(&zero, "details", Lang::En).join(" ");
    assert!(details.contains("values that are not 0 (where common quality software"), "{details}");

    // The weights searched for are named as such.
    let optimal = read(find("Optimal weights: compressor shipments"));
    let plain = texts(&optimal, "plain", Lang::En).join(" ");
    assert!(plain.contains("were chosen to make the misses one period ahead as small as they can be"), "{plain}");

    // A level weight of 0 leaves the trend's weight with no effect, and says so.
    let zero = read(find("Every weight 0"));
    let plain = texts(&zero, "plain", Lang::En).join(" ");
    assert!(plain.contains("The weight for the level is 0, so the level never follows new values"), "{plain}");
    assert!(plain.contains("so its weight, 0, makes no difference"), "{plain}");
    let details = texts(&zero, "details", Lang::En).join(" ");
    assert!(details.contains("γ = 0 has no effect on the fits"), "{details}");

    // An optimal level weight of 0: the trend's weight is shown as 0 and said not to matter.
    let mut flat = find("Optimal weights: compressor shipments").clone();
    flat["output"]["weights"] = json!({ "level": 0.0, "trend": 0.0, "seasonal": 0.25 });
    let result = read(&flat);
    for lang in [Lang::En, Lang::Es] {
        let words = texts(&result, "plain", lang);
        statlab_report::views::plain::check(&words, lang).unwrap();
        let words = words.join(" ");
        assert!(
            words.contains(if lang == Lang::En {
                "the best weight for the level came out as 0"
            } else {
                "la mejor ponderación del nivel resultó ser 0"
            }),
            "{words}"
        );
    }
    let details = texts(&result, "details", Lang::En).join(" ");
    assert!(details.contains("the search gives it as 0"), "{details}");
}
