//! Help › Examples and the file for AI assistants on JSON, as the differential tests that held
//! them to v1's TypeScript called them (`src/examples/examples.differential.test.ts` and
//! `src/recipes/aiFile.differential.test.ts`, in git history until R11). Commands are named `example.…` and `aiFile.…`.
//!
//! `example.project` builds an example with the analyses' entries given in order, as v1 made them,
//! in place of running each analysis; `example.build` runs each analysis itself
//! (`crate::scripts::steps`), with the engine's outputs given in order, since the engine is not part
//! of this crate.

use serde::Deserialize;
use serde_json::{Map, Value, json};
use statlab_data::files::project::project_to_json;
use statlab_data::js;
use statlab_data::json::{self, Js};
use statlab_data::recipe::recipe_text;
use statlab_data::results::ANALYSIS_IDS;
use statlab_data::worksheet::Worksheet;

use super::ai_example::ai_example;
use super::ai_file::{AiFileOptions, LearnSummary, PARAMETER_IDS, Via, ai_file, fill_template, parameter_label};
use super::build::{BuiltExample, EXAMPLE_AUTHOR, StepRun, build_example, example_paper, example_regional, example_worksheet};
use super::docs::{self, Text};
use super::example::{ColumnValues, EXTENSIONS, Example, ExampleItem, example_path, lang_code};
use super::menus::{MENUS, MenuEntry};
use super::number_format::format_number;
use super::recipe_strings::RECIPES;
use super::{examples, examples_date};
use crate::i18n::{Lang, Localized};
use crate::scripts::analyses::AnalysisRun;
use crate::scripts::commands::{EngineOutput, natural_order};
use crate::scripts::steps::{StepRunOptions, run_analysis_entry};
use std::collections::HashMap;

/// The commands, by name.
pub const COMMANDS: &[&str] = &[
    "example.list",
    "example.worksheet",
    "example.project",
    "example.build",
    "aiFile.write",
    "aiFile.fillTemplate",
    "aiFile.example",
    "aiFile.docs",
    "aiFile.menus",
    "aiFile.words",
    "aiFile.numberFormat",
];

/// Run a command on its input, or `None` when it is not one of these.
pub fn run(command: &str, input: &Value) -> Option<Result<Value, String>> {
    Some(match command {
        "example.list" => Ok(list()),
        "example.worksheet" => parse::<ExampleIn>(input).and_then(|input| worksheet(&input)),
        "example.project" => parse::<ProjectIn>(input).and_then(|input| project(&input)),
        "example.build" => parse::<BuildIn>(input).and_then(|input| build(&input)),
        "aiFile.write" => parse::<AiFileIn>(input).and_then(|input| write(&input)),
        "aiFile.fillTemplate" => parse::<TemplateIn>(input).and_then(|input| template(&input)),
        "aiFile.example" => parse::<LangIn>(input).map(|input| json!(recipe_text(&ai_example(input.lang)))),
        "aiFile.docs" => Ok(docs()),
        "aiFile.menus" => Ok(Value::Array(MENUS.iter().map(menu_json).collect())),
        "aiFile.words" => Ok(words()),
        "aiFile.numberFormat" => parse::<NumbersIn>(input).map(|input| numbers(&input)),
        _ => return None,
    })
}

fn parse<T: for<'de> Deserialize<'de>>(input: &Value) -> Result<T, String> {
    T::deserialize(input).map_err(|error| error.to_string())
}

fn localized(text: Localized) -> Value {
    json!({ "en": text.en, "es": text.es })
}

fn text(text: &Text) -> Value {
    json!({ "en": text.en, "es": text.es })
}

fn js_value(value: &Js) -> Value {
    json::to_serde(value)
}

fn find_example(id: &str) -> Result<Example, String> {
    examples().into_iter().find(|example| example.id == id).ok_or_else(|| format!("No example “{id}”"))
}

const LANGS: [Lang; 2] = [Lang::En, Lang::Es];

/// Every example as v1 describes it: its files, its columns with their values in each language,
/// and its items, each step's settings in each language.
fn list() -> Value {
    let all = examples();
    let described: Vec<Value> = all
        .iter()
        .map(|example| {
            let columns: Vec<Value> = example
                .columns
                .iter()
                .map(|column| {
                    let values = match &column.values {
                        None => Value::Null,
                        Some(ColumnValues::Same(values)) => json!({ "en": values, "es": values }),
                        Some(ColumnValues::ByLang(values)) => json!({ "en": values(Lang::En), "es": values(Lang::Es) }),
                    };
                    let formula = match &column.formula {
                        None => Value::Null,
                        Some(formula) => {
                            let per = |lang| formula(&super::build::column_names(example, lang));
                            json!({ "en": per(Lang::En), "es": per(Lang::Es) })
                        }
                    };
                    json!({ "key": column.key, "name": localized(column.name), "type": column.kind, "values": values, "formula": formula })
                })
                .collect();
            let items: Vec<Value> = example
                .items
                .iter()
                .map(|item| match item {
                    ExampleItem::Note(note) => json!({ "kind": "note", "text": localized(*note) }),
                    ExampleItem::Calculation(column) => json!({ "kind": "calculation", "column": column }),
                    ExampleItem::Step { command, settings } => {
                        let per = |lang| js_value(&settings(&super::build::column_names(example, lang), lang));
                        json!({ "kind": "step", "command": command, "settings": { "en": per(Lang::En), "es": per(Lang::Es) } })
                    }
                })
                .collect();
            let paths: Map<String, Value> = LANGS
                .iter()
                .map(|&lang| (lang_code(lang).to_owned(), json!(EXTENSIONS.map(|extension| example_path(example.file, lang, extension)))))
                .collect();
            json!({
                "id": example.id,
                "file": localized(example.file),
                "title": localized(example.title),
                "summary": localized(example.summary),
                "columns": columns,
                "items": items,
                "givens": example.givens,
                "paths": paths,
            })
        })
        .collect();
    json!({ "examples": described, "date": examples_date(), "author": EXAMPLE_AUTHOR })
}

#[derive(Deserialize)]
struct ExampleIn {
    example: String,
    lang: Lang,
}

fn worksheet(input: &ExampleIn) -> Result<Value, String> {
    let example = find_example(&input.example)?;
    let (worksheet, formulas) = example_worksheet(&example, input.lang)?;
    let formulas: Map<String, Value> =
        formulas.into_iter().map(|(key, made)| (key.to_owned(), json!({ "formula": made.formula, "index": made.index }))).collect();
    Ok(json!({
        "worksheet": worksheet,
        "formulas": formulas,
        "regional": example_regional(input.lang),
        "paper": example_paper(input.lang),
    }))
}

#[derive(Deserialize)]
struct ProjectIn {
    example: String,
    lang: Lang,
    /// The analyses' entries, in the order of the example's steps, as v1 made them: their JSON
    /// text, which keeps their fields in order, as the project file does.
    entries: String,
    /// When, in milliseconds (the examples' date if none).
    now: Option<f64>,
    /// The commit the project file says it was saved with; no file without one.
    app: Option<String>,
}

fn project(input: &ProjectIn) -> Result<Value, String> {
    let example = find_example(&input.example)?;
    let now = input.now.unwrap_or_else(examples_date);
    let Js::Array(entries) = json::parse(&input.entries)? else {
        return Err("The entries are not a list".to_owned());
    };
    let mut given = entries.into_iter();
    // Each step's entry is the next one given, whatever it was asked: the step's check and the
    // order are this crate's, the result is the engine's.
    let mut run_step = |_: StepRun| given.next().ok_or_else(|| "Too few entries for the example's steps".to_owned());
    let built = build_example(&example, input.lang, &mut run_step, now)?;
    project_json(built, input.lang, now, input.app.as_deref())
}

#[derive(Deserialize)]
struct BuildIn {
    example: String,
    lang: Lang,
    /// What the engine gave for each analysis, in the order of the example's steps.
    outputs: Vec<EngineOutput>,
    /// The browser's text order (see `crate::scripts::commands`).
    #[serde(default)]
    ranks: HashMap<String, f64>,
    now: Option<f64>,
    app: Option<String>,
}

/// `buildExample` with v1's `runAnalysisEntry` as each step's runner, the engine's outputs given.
fn build(input: &BuildIn) -> Result<Value, String> {
    let example = find_example(&input.example)?;
    let now = input.now.unwrap_or_else(examples_date);
    let natural = natural_order(&input.ranks);
    let mut given = input.outputs.iter();
    let mut failure = None;
    let mut engine = |_: &AnalysisRun| match given.next().map(EngineOutput::outcome) {
        Some(Ok(outcome)) => outcome,
        Some(Err(error)) => {
            failure = Some(error.clone());
            Err(error)
        }
        None => {
            failure = Some("Too few engine outputs for the example's steps".to_owned());
            Err(String::new())
        }
    };
    let mut run_step = |step: StepRun| {
        let options = StepRunOptions {
            worksheet: step.worksheet,
            regional: step.regional,
            natural: &natural,
            now: step.now,
            author: Some(step.author),
        };
        // The example gives each entry an id of its own afterwards.
        run_analysis_entry(step.id, step.settings, &options, &mut engine, "")
    };
    let built = build_example(&example, input.lang, &mut run_step, now);
    if let Some(failure) = failure {
        return Err(failure);
    }
    project_json(built?, input.lang, now, input.app.as_deref())
}

/// A built example as JSON: the project, the report's input, the paper and the project file.
fn project_json(built: BuiltExample, lang: Lang, now: f64, app: Option<&str>) -> Result<Value, String> {
    let BuiltExample { content, report } = built;
    let file = match app {
        Some(app) => Value::String(project_to_json(&content, now, EXAMPLE_AUTHOR, app)?),
        None => Value::Null,
    };
    Ok(json!({
        "content": {
            "worksheet": content.worksheet,
            "info": js_value(&content.info),
            "output": js_value(&content.output),
            "report": js_value(&content.report),
        },
        "report": {
            "info": js_value(&report.info),
            "entries": report.entries.iter().map(js_value).collect::<Vec<_>>(),
            "worksheet": report.worksheet,
            "author": report.author,
            "fileName": report.file_name,
            "regional": report.regional,
            "lang": lang_code(report.lang),
            "now": js::to_iso_string(report.now),
        },
        "paper": example_paper(lang),
        "file": file,
    }))
}

#[derive(Deserialize)]
struct SummaryIn {
    path: String,
    description: String,
}

#[derive(Deserialize)]
struct AiFileIn {
    worksheet: Worksheet,
    lang: Lang,
    statistics: bool,
    build: String,
    date: String,
    via: Option<String>,
    /// `virtual:learn-summaries`: for each menu tool id, its Learn article in each language.
    #[serde(default)]
    summaries: std::collections::HashMap<String, std::collections::HashMap<String, SummaryIn>>,
}

fn write(input: &AiFileIn) -> Result<Value, String> {
    let via = match input.via.as_deref() {
        None | Some("chat") => Via::Chat,
        Some("mcp") => Via::Mcp,
        Some(other) => return Err(format!("Unknown via: {other}")),
    };
    let summaries = |id: &str, lang: Lang| {
        let summary = input.summaries.get(id)?.get(lang_code(lang))?;
        Some(LearnSummary { path: summary.path.clone(), description: summary.description.clone() })
    };
    let options = AiFileOptions {
        worksheet: &input.worksheet,
        lang: input.lang,
        statistics: input.statistics,
        build: &input.build,
        date: &input.date,
        via,
        summaries: &summaries,
    };
    ai_file(&options).map(Value::String)
}

#[derive(Deserialize)]
struct TemplateIn {
    template: String,
    flags: Vec<(String, bool)>,
    values: Vec<(String, String)>,
}

fn template(input: &TemplateIn) -> Result<Value, String> {
    let flags: Vec<(&str, bool)> = input.flags.iter().map(|(name, flag)| (name.as_str(), *flag)).collect();
    let values: Vec<(&str, String)> = input.values.iter().map(|(name, value)| (name.as_str(), value.clone())).collect();
    fill_template(&input.template, &flags, &values).map(Value::String)
}

#[derive(Deserialize)]
struct LangIn {
    lang: Lang,
}

/// Every command's notes and rules, and the words for one without rules.
fn docs() -> Value {
    let commands: Map<String, Value> = ANALYSIS_IDS
        .iter()
        .map(|&id| {
            let notes: Map<String, Value> = docs::notes(id).iter().map(|(key, note)| ((*key).to_owned(), text(note))).collect();
            (id.to_owned(), json!({ "notes": notes, "rules": docs::rules(id).as_ref().map(text) }))
        })
        .collect();
    json!({ "commands": commands, "noRules": text(&docs::no_rules()) })
}

fn menu_json(entry: &MenuEntry) -> Value {
    match entry {
        MenuEntry::Separator => json!({ "kind": "separator" }),
        MenuEntry::Leaf(leaf) => {
            let mut out = json!({ "kind": "leaf", "id": leaf.id, "label": localized(leaf.label) });
            if let Some(phase) = leaf.phase {
                out["phase"] = json!(phase);
            }
            out
        }
        MenuEntry::Submenu(submenu) => json!({
            "kind": "submenu",
            "id": submenu.id,
            "label": localized(submenu.label),
            "children": submenu.children.iter().map(menu_json).collect::<Vec<_>>(),
        }),
    }
}

/// The words of recipes, and the distributions' parameter names.
fn words() -> Value {
    json!({
        "recipes": RECIPES.iter().map(|(key, text)| json!([key, localized(*text)])).collect::<Vec<_>>(),
        "parameterLabels": PARAMETER_IDS.iter().map(|id| json!([id, parameter_label(id).map(localized)])).collect::<Vec<_>>(),
    })
}

#[derive(Deserialize)]
#[serde(untagged)]
enum NumberIn {
    Number(f64),
    /// Numbers JSON cannot write: "NaN", "Infinity", "-Infinity", "-0".
    Text(String),
}

#[derive(Deserialize)]
struct NumbersIn {
    lang: Lang,
    values: Vec<NumberIn>,
}

fn numbers(input: &NumbersIn) -> Value {
    let formatted: Vec<String> = input
        .values
        .iter()
        .map(|value| {
            let value = match value {
                NumberIn::Number(x) => *x,
                NumberIn::Text(text) if text == "NaN" => f64::NAN,
                NumberIn::Text(text) => js::number(text),
            };
            format_number(value, input.lang)
        })
        .collect();
    json!(formatted)
}
