//! The report writers on JSON, for the differential tests that held them to v1's TypeScript
//! (`src/report/report.differential.test.ts`, in git history until R11) and for the Rust tests. Commands are named `report.…`. Each takes its input as
//! the TypeScript function takes it, with dates as milliseconds since 1970, bytes as base64, and
//! these in place of what the TypeScript computes or looks up itself:
//!
//! - `views`: each entry's result view (null for entries that are not finished analyses), as v1's
//!   `resultView` gives it, so the tests can give both sides the same views, altered ones too; left
//!   out, the views are `crate::views`' own, as v1's `viewOf` makes them.
//! - `learnLinks`: the Learn article of each tool, in the report's language (v1's `learnLink`).
//! - `timeZoneOffset`: the local time's offset from UTC in minutes east, 0 when left out.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::bundle::{BundleOptions, report_bundle, report_zip};
use super::document::{
    AnalysisEntry, LearnLink, OutputEntry, ProjectInfo, ReportDoc, ReportInput, ReportItem, ReportSettings, build_report, file_slug,
    report_items, toggle,
};
use super::html::{Paper, report_html};
use super::intl::{DateStyle, format_date};
use super::markdown::{MarkdownImages, report_markdown};
use super::normalize::{nfc, nfd};
use super::notebook::{NotebookResult, notebook};
use super::pdf::{report_pdf, win_ansi};
use super::zip::{ZipFile, zip};
use super::{base64, from_base64};
use crate::i18n::Lang;
use crate::views::results::AnalysisResult;
use crate::views::{ResultView, result_view};

/// The commands, by name.
pub const COMMANDS: &[&str] = &[
    "report.items",
    "report.build",
    "report.toggle",
    "report.fileSlug",
    "report.normalize",
    "report.winAnsi",
    "report.dateFormat",
    "report.html",
    "report.markdown",
    "report.pdf",
    "report.notebook",
    "report.zip",
    "report.bundle",
    "report.reportZip",
];

fn parse<T: DeserializeOwned>(input: &Value) -> Result<T, String> {
    T::deserialize(input).map_err(|error| error.to_string())
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|error| error.to_string())
}

/// `ReportInput` as JSON, with the views and Learn links v1 would compute.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReportJson {
    info: ProjectInfo,
    entries: Vec<OutputEntry>,
    worksheet: Worksheet,
    author: String,
    file_name: Option<String>,
    regional: Regional,
    lang: Lang,
    now: f64,
    #[serde(default)]
    time_zone_offset: f64,
    #[serde(default)]
    learn_links: BTreeMap<String, LearnLink>,
    #[serde(default)]
    views: Option<Vec<Option<ResultView>>>,
    /// The project workspace (P4), for the storyboard; left out or null for none.
    #[serde(default)]
    workspace: Option<Value>,
}

/// A view with nothing in it, for an entry without one.
fn empty_view() -> ResultView {
    ResultView { plain: Vec::new(), details: Vec::new(), tables: Vec::new(), graphs: Vec::new(), explain: Vec::new(), glossary: Vec::new() }
}

/// The view of an entry: the one given for it, found by where it is among the entries, or else
/// v1's `viewOf`, the result view of its result.
fn view_in(json: &ReportJson, entries: &[OutputEntry], entry: &AnalysisEntry) -> ResultView {
    let Some(views) = &json.views else {
        let result = entry.status.get("result").map(AnalysisResult::from_value);
        return match result {
            Some(Ok(result)) => result_view(&result, json.regional, json.lang),
            _ => empty_view(),
        };
    };
    let at = entries.iter().position(|candidate| matches!(candidate, OutputEntry::Analysis(analysis) if std::ptr::eq(analysis, entry)));
    at.and_then(|at| views.get(at).cloned().flatten()).unwrap_or_else(empty_view)
}

/// Run `f` on the report input the JSON describes.
fn with_input<T>(value: &Value, f: impl FnOnce(&ReportInput) -> Result<T, String>) -> Result<T, String> {
    let json: ReportJson = parse(value)?;
    let learn = |tool: &str, _: Lang| json.learn_links.get(tool).cloned();
    let view_of = |entry: &AnalysisEntry| view_in(&json, &json.entries, entry);
    let workspace =
        json.workspace.as_ref().map(statlab_data::json::from_serde).filter(|workspace| !matches!(workspace, statlab_data::json::Js::Null));
    f(&ReportInput {
        info: json.info.clone(),
        entries: &json.entries,
        worksheet: json.worksheet.clone(),
        author: json.author.clone(),
        file_name: json.file_name.clone(),
        regional: json.regional,
        lang: json.lang,
        now: json.now,
        time_zone_offset: json.time_zone_offset,
        learn_link: Some(&learn),
        view_of: &view_of,
        workspace: workspace.as_ref(),
    })
}

#[derive(Deserialize)]
struct Texts {
    texts: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DateInput {
    times: Vec<f64>,
    lang: Lang,
    style: String,
    #[serde(default)]
    time_zone_offset: f64,
}

#[derive(Deserialize)]
struct FileJson {
    name: String,
    data: String,
}

fn files_json(files: Vec<ZipFile>) -> Value {
    Value::Array(files.into_iter().map(|file| json!({ "name": file.name, "data": base64(&file.data) })).collect())
}

fn bundle_options(input: &Value) -> Result<BundleOptions, String> {
    let paper: Paper = parse(&input["paper"])?;
    let project = match input.get("project") {
        Some(project) if !project.is_null() => {
            let file: FileJson = parse(project)?;
            Some(ZipFile { name: file.name, data: from_base64(&file.data)? })
        }
        _ => None,
    };
    Ok(BundleOptions { paper, project })
}

fn run_command(command: &str, input: &Value) -> Result<Value, String> {
    match command {
        "report.items" => with_input(&input["input"], |report| to_json(&report_items(report))),
        "report.build" => {
            let settings: ReportSettings = parse(&input["settings"])?;
            with_input(&input["input"], |report| to_json(&build_report(report, &settings)))
        }
        "report.toggle" => {
            let settings: ReportSettings = parse(&input["settings"])?;
            let key: String = parse(&input["key"])?;
            let items: Vec<ReportItem> = parse(&input["items"])?;
            to_json(&toggle(&settings, &key, &items))
        }
        "report.fileSlug" => {
            let Texts { texts } = parse(input)?;
            Ok(texts.iter().map(|text| file_slug(text)).collect())
        }
        "report.normalize" => {
            let Texts { texts } = parse(input)?;
            Ok(json!({
                "nfc": texts.iter().map(|text| nfc(text)).collect::<Vec<_>>(),
                "nfd": texts.iter().map(|text| nfd(text)).collect::<Vec<_>>(),
            }))
        }
        "report.winAnsi" => {
            let Texts { texts } = parse(input)?;
            Ok(texts.iter().map(|text| win_ansi(text)).collect())
        }
        "report.dateFormat" => {
            let date: DateInput = parse(input)?;
            let style = match date.style.as_str() {
                "medium-short" => DateStyle::MediumShort,
                "long" => DateStyle::Long,
                "long-short" => DateStyle::LongShort,
                other => return Err(format!("Unknown date style: {other}")),
            };
            Ok(date.times.iter().map(|&time| format_date(time, date.time_zone_offset, date.lang, style)).collect())
        }
        "report.html" => {
            let doc: ReportDoc = parse(&input["doc"])?;
            let paper: Paper = parse(&input["paper"])?;
            let empty: Option<String> = parse(input.get("empty").unwrap_or(&Value::Null))?;
            Ok(Value::String(report_html(&doc, paper, empty.as_deref())))
        }
        "report.markdown" => {
            let doc: ReportDoc = parse(&input["doc"])?;
            let images: MarkdownImages = parse(&input["images"])?;
            Ok(Value::String(report_markdown(&doc, images)))
        }
        "report.pdf" => {
            let doc: ReportDoc = parse(&input["doc"])?;
            let paper: Paper = parse(&input["paper"])?;
            let now: f64 = parse(&input["now"])?;
            Ok(Value::String(base64(&report_pdf(&doc, paper, now)?)))
        }
        "report.notebook" => {
            let results: Vec<NotebookResult> = parse(&input["results"])?;
            let lang: Lang = parse(&input["lang"])?;
            let title: Option<String> = parse(input.get("title").unwrap_or(&Value::Null))?;
            let offset: f64 = parse(input.get("timeZoneOffset").unwrap_or(&json!(0)))?;
            Ok(Value::String(notebook(&results, lang, title.as_deref(), offset)))
        }
        "report.zip" => {
            let files: Vec<FileJson> = parse(&input["files"])?;
            let files = files
                .into_iter()
                .map(|file| Ok(ZipFile { name: file.name, data: from_base64(&file.data)? }))
                .collect::<Result<Vec<_>, String>>()?;
            let date: f64 = parse(&input["date"])?;
            let offset: f64 = parse(input.get("timeZoneOffset").unwrap_or(&json!(0)))?;
            Ok(Value::String(base64(&zip(&files, date, offset))))
        }
        "report.bundle" => {
            let settings: ReportSettings = parse(&input["settings"])?;
            let options = bundle_options(input)?;
            with_input(&input["input"], |report| Ok(files_json(report_bundle(report, &settings, options)?)))
        }
        "report.reportZip" => {
            let settings: ReportSettings = parse(&input["settings"])?;
            let options = bundle_options(input)?;
            with_input(&input["input"], |report| Ok(Value::String(base64(&report_zip(report, &settings, options)?))))
        }
        _ => Err(format!("Unknown command: {command}")),
    }
}

/// Run a command on its input, or `None` when it is not one of these.
pub fn run(command: &str, input: &Value) -> Option<Result<Value, String>> {
    COMMANDS.contains(&command).then(|| run_command(command, input))
}
