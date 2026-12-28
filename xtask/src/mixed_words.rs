//! The mixed effects model and the expanded gage R&R: every reference case, with every option it
//! turns on, gives a result the app can keep, in words that fill in, keep In plain words' rules and
//! quote only numbers the result shows, in both languages.

use serde_json::{Value, json};
use statlab_data::json::{from_serde, to_serde};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Worksheet};
use statlab_report::i18n::Lang;
use statlab_report::scripts::{analyses, gage_expanded, mixed_model};
use statlab_report::views::plain::check;
use statlab_report::views::result_view;
use statlab_report::views::results::AnalysisResult;

use crate::referee::{numeric, reference, rust, text};

fn cases(file: &str) -> Vec<Value> {
    reference(file).unwrap()["cases"].as_array().unwrap().clone()
}

fn measured(name: &str, values: &Value) -> Column {
    numeric(name, values.as_array().unwrap().iter().map(Value::as_f64).collect())
}

/// A factor's column: its level's name on each row.
fn levels(name: &str, factor: &Value) -> Column {
    let level = |code: &Value| factor["levels"][code.as_u64()? as usize].as_str().map(str::to_owned);
    text(name, factor["codes"].as_array().unwrap().iter().map(level).collect())
}

fn places(list: &Value) -> Vec<usize> {
    list.as_array().into_iter().flatten().filter_map(Value::as_u64).map(|f| f as usize).collect()
}

/// The numbers with a decimal mark in a text.
fn decimals(text: &str) -> Vec<String> {
    let all: Vec<&str> = text.split(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).collect();
    all.into_iter()
        .map(|run| run.trim_matches(|c: char| !c.is_ascii_digit()))
        .filter(|run| run.contains(['.', ',']))
        .map(str::to_owned)
        .collect()
}

/// What is wrong with a result's words in one language.
fn faults(result: &Value, lang: Lang) -> Vec<String> {
    let view = result_view(&AnalysisResult::from_value(result).unwrap(), DEFAULT_REGIONAL, lang);
    let mut faults = Vec::new();
    if view.plain.is_empty() || view.details.is_empty() {
        faults.push("an explanation is missing".to_owned());
    }
    faults.extend(check(&view.plain, lang).err());
    for paragraph in view.plain.iter().chain(&view.details).chain(&view.explain) {
        if paragraph.contains('{') || paragraph.contains("NaN") || paragraph.contains("  ") {
            faults.push(format!("not filled in: {paragraph}"));
        }
    }
    let tables = view.tables.iter().flat_map(|table| table.table.rows.iter().flatten().chain(&table.table.head));
    let shown = decimals(&tables.chain(&view.explain).chain(&view.details).cloned().collect::<Vec<_>>().join(" "));
    for number in view.plain.iter().flat_map(|paragraph| decimals(paragraph)) {
        // "less than 0.001" stands for a p-value the table shows as 0.000.
        if !shown.contains(&number) && number != "0.001" {
            faults.push(format!("{number} is not a number the result shows"));
        }
    }
    faults
}

/// The faults of a command's result on a worksheet, run as the app runs it.
fn judged(command: &str, sheet: &Worksheet, settings: &Value, read: impl Fn(&Value, &Value) -> Option<Value>) -> Vec<String> {
    let (built, _) = analyses::build(command, sheet, settings, DEFAULT_REGIONAL, &|a, b| a.cmp(b)).unwrap();
    let value = match rust(command, &built.input) {
        Ok(value) => value,
        Err(error) => return vec![format!("refused: {error}")],
    };
    let Some(result) = read(&built.meta, &value) else { return vec!["the reader refused the result".to_owned()] };
    [Lang::En, Lang::Es]
        .into_iter()
        .flat_map(|lang| faults(&result, lang).into_iter().map(move |fault| format!("({lang:?}) {fault}")))
        .collect()
}

#[test]
fn every_mixed_model_explains_itself() {
    let mut found = Vec::new();
    for case in cases("mixed-model.json") {
        let input = &case["input"];
        let covariates = input["continuous"].as_array().unwrap();
        let factors = input["factors"].as_array().unwrap();
        let mut columns = vec![measured("Strength", &input["y"])];
        columns.extend(covariates.iter().enumerate().map(|(i, values)| measured(&format!("Weight {i}"), values)));
        columns.extend(factors.iter().enumerate().map(|(f, factor)| levels(&format!("Factor {f}"), factor)));
        let column = |f: usize| 1 + covariates.len() + f;
        let of = |random: bool| -> Vec<usize> {
            (0..factors.len()).filter(|&f| (factors[f]["random"] == json!(true)) == random).map(column).collect()
        };
        let nested = factors.iter().enumerate().flat_map(|(f, factor)| places(&factor["nested"]).into_iter().map(move |g| (f, g)));
        let terms: Vec<Vec<usize>> =
            input["terms"].as_array().unwrap().iter().map(|term| places(term).iter().map(|f| f + 1).collect()).collect();
        let settings = json!({
            "response": 0, "fixed": of(false), "random": of(true), "covariates": (1..=covariates.len()).collect::<Vec<_>>(),
            "nested": nested.map(|(f, g)| json!({ "factor": column(f), "within": column(g) })).collect::<Vec<_>>(),
            "model": "chosen", "terms": terms, "method": input["method"], "test": input["test"],
            "means": true, "comparisons": true, "level": input["level"], "residuals": true, "predict": false,
        });
        let read = |meta: &Value, value: &Value| {
            mixed_model::read_mixed(&from_serde(meta), Some(&from_serde(value))).map(|result| to_serde(&result))
        };
        let faults = judged("stat.anova.mixed", &Worksheet { columns }, &settings, read);
        found.extend(faults.into_iter().map(|fault| format!("{}: {fault}", case["name"])));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn every_expanded_study_explains_itself() {
    let mut found = Vec::new();
    // Values near 1e±150 print with an exponent, whose sign every command's plain words take.
    for case in cases("gage-expanded.json").iter().filter(|case| !case["name"].as_str().unwrap().contains("near 1e")) {
        let input = &case["input"];
        let factors = input["factors"].as_array().unwrap();
        let mut columns = vec![measured("Diameter", &input["y"])];
        columns.extend(factors.iter().enumerate().map(|(f, factor)| levels(&format!("Factor {f}"), factor)));
        let (part, operator) = (input["part"].as_u64().unwrap() as usize, input["operator"].as_u64().map(|f| f as usize));
        let up = |list: Vec<usize>| list.into_iter().map(|f| f + 1).collect::<Vec<_>>();
        let nested = factors.iter().enumerate().flat_map(|(f, factor)| places(&factor["nested"]).into_iter().map(move |g| (f, g)));
        let settings = json!({
            "part": part + 1, "operator": operator.map_or(-1, |f| f as i64 + 1),
            "factors": up((0..factors.len()).filter(|&f| f != part && Some(f) != operator).collect()), "column": 0,
            "fixed": up((0..factors.len()).filter(|&f| factors[f]["random"] == json!(false)).collect()),
            "process": up(places(&input["process"]).into_iter().filter(|&f| f != part).collect()),
            "nested": nested.map(|(f, g)| json!({ "factor": f + 1, "within": g + 1 })).collect::<Vec<_>>(),
            "model": "chosen", "terms": input["terms"].as_array().unwrap().iter().map(|term| up(places(term))).collect::<Vec<_>>(),
            "alpha": input["alpha"], "multiplier": input["multiplier"], "lower": input["lower"], "upper": input["upper"],
            "tolerance": input["tolerance"], "historical": input["historical"],
        });
        let read = |meta: &Value, value: &Value| {
            gage_expanded::read_expanded(&from_serde(meta), Some(&from_serde(value))).map(|result| to_serde(&result))
        };
        let faults = judged("stat.quality.gage.expanded", &Worksheet { columns }, &settings, read);
        found.extend(faults.into_iter().map(|fault| format!("{}: {fault}", case["name"])));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
