//! The random forest (P12) through the report: the reader makes a "test" result of each reference
//! case (`src/analyses/references/random-forest.json`, which the engine's tests hold it to) and of
//! cases changed to take every other branch, its view draws in both languages, and In plain words
//! keeps its rules.

mod common;

use common::{checks, en, es, point, read, with};
use serde_json::{Value, json};
use statlab_report::i18n::Lang;

const ID: &str = "stat.predictive.random-forest";

fn cases() -> Vec<Value> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/random-forest.json");
    let refs: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    refs["cases"].as_array().unwrap().clone()
}

/// The builder's meta and the engine's output for a reference case, what the script leaves out put in.
fn whole(case: &Value) -> (Value, Value) {
    const CLASSES: [&str; 3] = ["Good", "Leaks", "Porous"];
    const DIALS: [&str; 6] = ["Pressure", "Speed", "Dwell", "Metal", "Dye", "Humidity"];
    let input = &case["input"];
    let classes = input["classes"].as_u64().map(|k| &CLASSES[..k as usize]);
    let numbers = input["numbers"].as_array().unwrap().len();
    let categories = input["categories"].as_array().unwrap();
    let mut names: Vec<String> = DIALS[..numbers].iter().map(|name| (*name).to_owned()).collect();
    names.extend((0..categories.len()).map(|i| format!("Machine {}", i + 1)));
    let mut levels = vec![Value::Null; numbers];
    levels.extend(
        categories.iter().map(|c| json!((1..=c["levels"].as_u64().unwrap()).map(|level| format!("Level {level}")).collect::<Vec<_>>())),
    );
    let event = classes.filter(|k| k.len() == 2).map(|_| input["event"].as_u64().unwrap_or(1));
    let meta = json!({
        "response": if classes.is_some() { "Verdict" } else { "Porosity" }, "classes": classes, "event": event, "names": names,
        "levels": levels, "group": input["groups"].is_array().then_some("Melt"), "prior": input["prior"],
        "validation": input["validation"], "folds": input["folds"], "seed": input["seed"], "decimals": 2,
    });
    let response = input["response"].as_array().unwrap();
    let rows = |k: usize| response.iter().filter(|v| v.as_f64() == Some(k as f64)).count();
    let value = with(
        &case["expected"],
        json!({
            "trees": input["trees"], "predictors": names.len(), "averaged": case["expected"]["n"], "unpredicted": 0,
            "classRows": (0..classes.map_or(0, <[_]>::len)).map(rows).collect::<Vec<_>>(),
        }),
    );
    (meta, value)
}

fn texts(result: &Value, key: &str, lang: Lang) -> Vec<String> {
    let messages: Vec<Value> = result[key].as_array().cloned().unwrap_or_default();
    statlab_report::views::test_result::render(&messages, 2.0, point(), lang)
}

/// The result read, drawn in both languages and its plain words checked.
fn hold(label: &str, meta: &Value, value: &Value) -> Value {
    let result = read(ID, meta, value).unwrap_or_else(|| panic!("{label}: no result"));
    assert!(checks(&result), "{label}");
    for lang in [Lang::En, Lang::Es] {
        let shown = if lang == Lang::En { en(&result) } else { es(&result) };
        assert!(
            shown.tables.len() >= 3 && shown.graphs.len() >= 2,
            "{label}: {} tables, {} graphs",
            shown.tables.len(),
            shown.graphs.len()
        );
        assert!(shown.graphs.iter().all(|graph| !graph.svg.contains("NaN")), "{label}: a graph with NaN");
        let plain = texts(&result, "plain", lang);
        if std::env::var("SHOW").is_ok() {
            println!("\n==== {label} ({lang:?})\n{}", plain.join("\n"));
            for table in &shown.tables {
                println!("-- {}\n{}", table.head.join(" | "), table.rows.iter().map(|r| r.join(" | ")).collect::<Vec<_>>().join("\n"));
            }
            println!("-- graphs: {}", shown.graphs.iter().map(|g| g.title.clone()).collect::<Vec<_>>().join("; "));
            println!("---- details\n{}", texts(&result, "details", lang).join("\n"));
            println!("---- readings\n{}", texts(&result, "readings", lang).join("\n"));
        }
        // Past 1e15 or below 1e-6 numbers print in scientific notation, whose signs the check reads as symbols.
        let size = value["simple"]["rmse"].as_f64().unwrap_or(1.0);
        if (1e-4..1e9).contains(&size) && value["guess"].as_f64().unwrap_or(1.0).abs() < 1e8 {
            statlab_report::views::plain::check(&plain, lang).unwrap_or_else(|error| panic!("{label}: {error}\n{}", plain.join("\n")));
        }
        for text in plain.iter().chain(&texts(&result, "details", lang)).chain(&texts(&result, "readings", lang)) {
            assert!(!text.contains('{') && !text.contains("NaN") && !text.is_empty(), "{label}: {text}");
        }
    }
    result
}

#[test]
fn reads_every_reference_case_in_both_languages() {
    let cases = cases();
    assert!(cases.len() >= 25);
    for case in &cases {
        let (meta, value) = whole(case);
        hold(case["name"].as_str().unwrap(), &meta, &value);
    }
}

fn named(name: &str) -> (Value, Value) {
    whole(cases().iter().find(|case| case["name"] == name).unwrap_or_else(|| panic!("no case {name}")))
}

#[test]
fn every_other_branch_keeps_plain_words_plain() {
    let (meta, value) = named("two classes, every predictor tried");
    let hold_with = |label: &str, meta: &Value, value: &Value, change: Value| hold(label, meta, &with(value, change));
    // No better than the guess, better by less than twice its error, and by chance the same.
    hold_with("worse than the guess", &meta, &value, json!({ "gain": { "value": -0.02, "error": 0.03 } }));
    hold_with("as good as the guess", &meta, &value, json!({ "gain": { "value": 0.0, "error": null } }));
    hold_with("hardly better", &meta, &value, json!({ "gain": { "value": 0.03, "error": 0.03 } }));
    // Poor verdicts from a forest that ranks the rows no better than chance.
    let flat = with(&value["judged"], json!({ "area": 0.5 }));
    hold_with("no use at all", &meta, &value, json!({ "gain": { "value": -0.02, "error": 0.03 }, "judged": flat }));
    let equal = with(&meta, json!({ "prior": "equal" }));
    hold_with("equal priors, worse", &equal, &value, json!({ "gain": { "value": -0.02, "error": 0.03 } }));
    // Nothing matters; one thing does.
    let mut useless = value.clone();
    useless["importance"].as_array_mut().unwrap().iter_mut().for_each(|own| own["useful"] = json!(false));
    hold("nothing matters", &meta, &useless);
    useless["importance"][0]["useful"] = json!(true);
    hold("one thing matters", &meta, &useless);
    // One that would stand out only if it were alone.
    useless["importance"][1]["alone"] = json!(true);
    let text = texts(&hold("one is a hint", &meta, &useless), "plain", Lang::En).join("\n");
    assert!(text.contains("no more than the luckiest of as many columns that say nothing might"), "{text}");
    // One or many rows left out, never judged, and more to predict than are shown.
    for (many, count) in [("one", 1), ("three", 3)] {
        hold_with(&format!("{many} left out"), &meta, &value, json!({ "left": count, "neverOut": count, "n": 30 }));
    }
    let new: Vec<Value> = (0..12)
        .map(|i| json!({ "row": 100 + i, "predicted": i % 2, "shares": if i % 2 == 0 { [0.55, 0.45] } else { [0.1, 0.9] }, "beyond": if i % 3 == 0 { vec![0, 1] } else { vec![] } }))
        .collect();
    hold_with("twelve new rows", &meta, &value, json!({ "predictions": new, "unpredicted": 40 }));
    hold_with(
        "a dozen for a forest of no use",
        &meta,
        &value,
        json!({ "predictions": new, "gain": { "value": -0.1, "error": 0.03 }, "judged": flat }),
    );

    let (meta, value) = named("a number on numbers");
    hold_with(
        "a number, worse than the mean",
        &meta,
        &value,
        json!({ "gain": { "value": -0.1, "error": 0.1 }, "judged": with(&value["judged"], json!({ "r2": -0.1 })) }),
    );
    hold_with("a number, hardly better", &meta, &value, json!({ "gain": { "value": 0.05, "error": 0.1 } }));
    let new: Vec<Value> = (0..12)
        .map(|i| json!({ "row": 100 + i, "predicted": 5.0, "low": 4.0, "high": 6.5, "beyond": if i == 1 { vec![2] } else { vec![] } }))
        .collect();
    hold_with("a dozen numbers", &meta, &value, json!({ "predictions": new }));
    hold_with(
        "still falling",
        &meta,
        &value,
        json!({ "trees": 40, "curve": { "trees": [10, 20, 30, 40], "errors": [4.0, 3.0, 2.5, 2.0] } }),
    );
    // Many predictors, most of them of no use.
    let own = value["importance"][0].clone();
    let many: Vec<Value> = (0..30).map(|j| with(&own, json!({ "useful": j < 12, "value": 0.3 - f64::from(j) / 200.0 }))).collect();
    let names: Vec<String> = (1..=30).map(|j| format!("Sensor {j}")).collect();
    let meta = with(&meta, json!({ "names": names, "levels": vec![Value::Null; 30] }));
    hold_with("thirty predictors", &meta, &value, json!({ "importance": many, "predictors": 30 }));
}

#[test]
fn what_does_not_belong_together_is_not_read() {
    let (meta, value) = named("two classes, every predictor tried");
    assert!(read(ID, &meta, &Value::Null).is_none());
    assert!(read(ID, &json!({}), &value).is_none());
    assert!(read(ID, &meta, &with(&value, json!({ "confusion": [1, 2] }))).is_none());
    assert!(read(ID, &meta, &with(&value, json!({ "importance": [] }))).is_none());
}

/// With each class counted the same, a share is a score, for the rows to predict and the curves too;
/// and what always answering the commonest class gets right is told whatever the classes weigh.
#[test]
fn a_weighted_share_is_a_score() {
    let (meta, value) = named("two classes, every predictor tried");
    let new = json!([{ "row": 100, "predicted": 1, "shares": [0.1, 0.9], "beyond": [] }, { "row": 101, "predicted": 0, "shares": [0.55, 0.45], "beyond": [] }]);
    let value = with(&value, json!({ "predictions": new }));
    for (prior, score) in [("data", false), ("equal", true)] {
        let result = hold(prior, &with(&meta, json!({ "prior": prior })), &value);
        let all =
            |lang| [texts(&result, "readings", lang), texts(&result, "plain", lang), texts(&result, "details", lang)].concat().join("\n");
        let (english, spanish) = (all(Lang::En), all(Lang::Es));
        assert_eq!(english.contains("the trees give 90% of the chance"), !score, "{english}");
        assert_eq!(english.contains("with a score of 90 out of 100"), score, "{english}");
        assert_eq!(english.contains("A score is not how often that happens"), score, "{english}");
        assert_eq!(spanish.contains("con una puntuación de 90 sobre 100"), score, "{spanish}");
        assert!(english.contains("would be right") && spanish.contains("acertaría"), "{english}\n{spanish}");
    }
}

/// A result saved before a message was reworded names the message as it was: each still reads.
#[test]
fn messages_no_longer_written_still_read() {
    for key in [
        "plainTreSized",
        "plainTreBarely",
        "plainTreRightCost",
        "detailsTreFlatters",
        "detailsTreHeld",
        "treHeldError",
        "treLineHeld",
        "plainRfRightCost",
        "plainRfNoVerdictDo",
    ] {
        for lang in [Lang::En, Lang::Es] {
            let text = statlab_report::views::test_result::render(&[json!({ "key": key, "values": {} })], 2.0, point(), lang).join(" ");
            assert!(text.len() > 3 && !text.contains(key), "{key}: {text}");
        }
    }
}
