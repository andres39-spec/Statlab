//! The result views on small results made by hand; until R11 the differential tests
//! in `src/analyses/views.differential.test.ts` held every view to v1 in Node, on the reference
//! datasets and seeded random worksheets.

use serde_json::{Value, json};
use statlab_data::regional::Regional;
use statlab_report::i18n::Lang;
use statlab_report::views::distribution_plot::format_probability;
use statlab_report::views::results::AnalysisResult;
use statlab_report::views::{list_format, result_view};

fn regional(decimal: &str) -> Regional {
    serde_json::from_value(json!({ "decimal": decimal, "dateOrder": "mdy" })).unwrap()
}

fn words(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn lists_join_as_intl_list_format_does() {
    assert_eq!(list_format(&[], Lang::En), "");
    assert_eq!(list_format(&words(&["shape"]), Lang::En), "shape");
    assert_eq!(list_format(&words(&["shape", "scale"]), Lang::En), "shape and scale");
    assert_eq!(list_format(&words(&["a", "b", "c"]), Lang::En), "a, b, and c");
    assert_eq!(list_format(&words(&["a", "b", "c"]), Lang::Es), "a, b y c");
}

#[test]
fn spanish_writes_e_before_an_i_sound() {
    let es = |last: &str| list_format(&words(&["forma", last]), Lang::Es);
    assert_eq!(es("ubicación"), "forma y ubicación");
    assert_eq!(es("Inicio"), "forma e Inicio");
    assert_eq!(es("hilo"), "forma e hilo");
    assert_eq!(es("Hi"), "forma e Hi");
    // “hie” and “hia” sound like “ye” and “ya”: y.
    assert_eq!(es("hielo"), "forma y hielo");
    assert_eq!(es("HIA"), "forma y HIA");
    // As Node's ICU: a line break counts like any other letter, and “İ” is not “i”.
    assert_eq!(es("i\n"), "forma e i\n");
    assert_eq!(es("hi\n"), "forma e hi\n");
    assert_eq!(es("\u{130}"), "forma y \u{130}");
}

#[test]
fn probabilities_take_four_decimals_or_three_digits() {
    let dot = regional(".");
    assert_eq!(format_probability(0.0, dot), "0");
    assert_eq!(format_probability(1.0, dot), "1");
    assert_eq!(format_probability(0.99996, dot), ">0.9999");
    assert_eq!(format_probability(0.5, dot), "0.5000");
    assert_eq!(format_probability(0.000_123_45, dot), "0.000123");
    assert_eq!(format_probability(0.25, regional(",")), "0,2500");
}

fn view(result: Value, decimal: &str, lang: &str) -> Value {
    let input = json!({ "result": result, "regional": { "decimal": decimal, "dateOrder": "mdy" }, "lang": lang });
    serde_json::from_str(&statlab_report::run("view.result", &input.to_string()).unwrap()).unwrap()
}

fn descriptive() -> Value {
    let stats = json!({ "N": 5, "N*": 1, "Mean": 2.5, "SE Mean": 0.5, "StDev": 1.118, "Minimum": 1, "Q1": 1.5, "Median": 2.5, "Q3": 3.5, "Maximum": 4 });
    json!({ "kind": "descriptive", "rows": [{ "name": "Bore", "decimals": 1, "stats": stats }] })
}

#[test]
fn the_view_command_gives_tables_words_and_both_svgs() {
    let out = view(descriptive(), ".", "en");
    let table = &out["view"]["tables"][0]["table"];
    assert_eq!(table["head"][0], "Variable");
    assert_eq!(table["head"][3], "Mean");
    assert_eq!(table["rows"][0][0], "Bore");
    assert_eq!(table["rows"][0][3], "2.500");
    assert!(!out["view"]["explain"].as_array().unwrap().is_empty());
    let svgs = out["svgs"].as_array().unwrap();
    assert_eq!(svgs.len(), out["view"]["graphs"].as_array().unwrap().len());
    for svg in svgs {
        assert!(svg["svg"].as_str().unwrap().starts_with("<svg"));
        assert!(svg["print"].as_str().unwrap().starts_with("<svg"));
        assert_ne!(svg["svg"], svg["print"]);
    }
}

#[test]
fn speaks_spanish_with_decimal_commas() {
    let out = view(descriptive(), ",", "es");
    let table = &out["view"]["tables"][0]["table"];
    assert_eq!(table["head"][3], "Media");
    assert_eq!(table["rows"][0][3], "2,500");
}

#[test]
fn reads_each_result_by_its_kind() {
    let result: AnalysisResult = serde_json::from_value(
        json!({ "kind": "cause-effect", "effect": "Leaks", "branches": [{ "label": "Machine", "causes": ["Seal", "Torque"] }] }),
    )
    .unwrap();
    let shown = result_view(&result, regional("."), Lang::En);
    assert_eq!(shown.graphs.len(), 1);
    assert!(shown.explain[0].contains("Machine"));
    assert!(serde_json::from_value::<AnalysisResult>(json!({ "kind": "sankey" })).unwrap_err().to_string().contains("unknown variant"));
    assert!(serde_json::from_value::<AnalysisResult>(json!({ "rows": [] })).is_err());
    assert!(
        statlab_report::run("view.result", r#"{"result":{"kind":"descriptive"},"regional":{"decimal":".","dateOrder":"mdy"},"lang":"en"}"#)
            .is_err()
    );
}

#[test]
fn gives_the_words_of_every_result() {
    let strings: Value = serde_json::from_str(&statlab_report::run("view.strings", "{}").unwrap()).unwrap();
    let mean = strings.as_array().unwrap().iter().find(|entry| entry[0] == "statMean").unwrap();
    assert_eq!(mean[1], json!({ "en": "Mean", "es": "Media" }));
    let listed: String =
        serde_json::from_str(&statlab_report::run("view.listFormat", r#"{"items":["a","b"],"lang":"es"}"#).unwrap()).unwrap();
    assert_eq!(listed, "a y b");
}
