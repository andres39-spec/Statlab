//! The result views' commands, on JSON in v1's shapes: `view.result` gives a result's view (with
//! every drawing's SVG in the app's colors and in the colors of files), `view.strings` the words of
//! `resultStrings.ts`, and `view.listFormat` the lists `Intl.ListFormat` writes.

use super::result_strings::RESULTS;
use super::results::AnalysisResult;
use super::{list_format, result_view};
use crate::charts::shapes::{APP_PALETTE, Drawing, PRINT_PALETTE, drawing_to_svg};
use crate::i18n::Lang;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use statlab_data::regional::Regional;

pub const COMMANDS: &[&str] = &["view.result", "view.strings", "view.listFormat"];

fn parse<T: DeserializeOwned>(input: &Value) -> Result<T, String> {
    T::deserialize(input).map_err(|error| error.to_string())
}

#[derive(Deserialize)]
struct ResultInput {
    result: Value,
    regional: Regional,
    lang: Lang,
}

#[derive(Deserialize)]
struct ListInput {
    items: Vec<String>,
    lang: Lang,
}

fn svgs(drawing: &Drawing) -> Value {
    json!({ "svg": drawing_to_svg(drawing, &APP_PALETTE), "print": drawing_to_svg(drawing, &PRINT_PALETTE) })
}

fn view(input: &Value) -> Result<Value, String> {
    let input: ResultInput = parse(input)?;
    let result = AnalysisResult::from_value(&input.result)?;
    let view = result_view(&result, input.regional, input.lang);
    let pictures: Vec<Value> = view
        .graphs
        .iter()
        .map(|graph| {
            let mut out = svgs(&graph.drawing);
            out["parts"] = graph.parts.iter().map(svgs).collect();
            out
        })
        .collect();
    Ok(json!({ "view": serde_json::to_value(&view).map_err(|error| error.to_string())?, "svgs": pictures }))
}

pub fn run(command: &str, input: &Value) -> Option<Result<Value, String>> {
    Some(match command {
        "view.result" => view(input),
        "view.strings" => Ok(RESULTS.iter().map(|(key, text)| json!([key, { "en": text.en, "es": text.es }])).collect()),
        "view.listFormat" => parse::<ListInput>(input).map(|input| Value::String(list_format(&input.items, input.lang))),
        _ => return None,
    })
}
