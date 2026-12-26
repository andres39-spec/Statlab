//! An example made real (v1's `src/examples/build.ts`): its worksheet, every analysis run, the notes
//! between them, and the report a user would download, in one language. The site's build does this
//! (`cargo xtask build`, with the Rust engine) and the tests do it too, so an example that stops working fails
//! CI.
//!
//! Running an analysis is a parameter here (`run_step`), since the analyses' builders and the
//! engine are not part of this crate: it takes a step that passed its check and gives back the
//! entry the app would log for it (v1's `runAnalysisEntry`).

use statlab_data::files::project::ProjectContent;
use statlab_data::format::column_label;
use statlab_data::formula::evaluate_formula;
use statlab_data::js;
use statlab_data::json::{self, Js};
use statlab_data::operations::store_column;
use statlab_data::recipe::{StepCheck, check_step};
use statlab_data::recipe_json::step_check_json;
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_data::worksheet::{Column, Worksheet, row_count, used_column_count};

use super::example::{ColumnValues, Example, ExampleItem, lang_code};
use super::menus::command_title;
use crate::i18n::{Lang, strings as ui};

/// Who signs the examples' notes and results.
pub const EXAMPLE_AUTHOR: &str = "StatLab";

/// `EXAMPLE_LOCALE`: the region each language's examples are written for: numbers, dates and paper size.
pub fn example_locale(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "en-US",
        Lang::Es => "es-MX",
    }
}

/// `exampleRegional`: `regionalFor` the example's locale, as the browser's `Intl` reads it: both
/// write 1.5, en-US dates as 11/30/2026 and es-MX as 30/11/2026. v1's differential test held this
/// to v1, which asks `Intl`.
pub fn example_regional(lang: Lang) -> Regional {
    match example_locale(lang) {
        "en-US" => Regional { decimal: Decimal::Point, date_order: DateOrder::Mdy },
        _ => Regional { decimal: Decimal::Point, date_order: DateOrder::Dmy },
    }
}

/// Regions that use US Letter paper; the rest of the world uses A4 (v1's `src/report/settings.ts`).
const LETTER_REGIONS: [&str; 16] = ["US", "CA", "MX", "PH", "CL", "CO", "VE", "CR", "GT", "PR", "PA", "SV", "DO", "NI", "HN", "BO"];

/// `resolvePaper('auto', languages)`: the page size the first browser language that names a region
/// asks for.
fn resolve_auto_paper(languages: &[&str]) -> &'static str {
    for language in languages {
        let region = language.split(['-', '_']).nth(1);
        if let Some(region) = region
            && region.len() == 2
            && region.bytes().all(|b| b.is_ascii_alphabetic())
        {
            return if LETTER_REGIONS.contains(&region.to_ascii_uppercase().as_str()) { "letter" } else { "a4" };
        }
    }
    if languages.first().is_some_and(|language| language.to_lowercase().starts_with("en")) { "letter" } else { "a4" }
}

/// `examplePaper`: the paper each language's reports are printed on.
pub fn example_paper(lang: Lang) -> &'static str {
    resolve_auto_paper(&[example_locale(lang)])
}

/// `columnNames`: an example's column names in one language, by key. A key the example does not
/// have is a mistake in the example itself, which the tests run in full, so it stops the build
/// as v1's throw does.
pub fn column_names(example: &Example, lang: Lang) -> impl Fn(&str) -> String + '_ {
    move |key| match example.columns.iter().find(|column| column.key == key) {
        Some(column) => column.name.get(lang).to_owned(),
        None => panic!("Example {} has no column “{key}”.", example.id),
    }
}

/// A formula column: its formula and where it went.
#[derive(Clone, Debug, PartialEq)]
pub struct Made {
    pub formula: String,
    pub index: usize,
}

/// Each calculated column's key, with its formula and place.
pub type Formulas = Vec<(&'static str, Made)>;

/// `exampleWorksheet`: the worksheet, with formula columns calculated as Calc › Calculator would,
/// and the formula of each, by key in column order.
pub fn example_worksheet(example: &Example, lang: Lang) -> Result<(Worksheet, Formulas), String> {
    let column = column_names(example, lang);
    let mut worksheet = Worksheet {
        columns: example
            .columns
            .iter()
            .map(|c| Column {
                name: c.name.get(lang).to_owned(),
                kind: c.kind,
                values: match (&c.formula, &c.values) {
                    (Some(_), _) | (None, None) => Vec::new(),
                    (None, Some(ColumnValues::Same(values))) => values.clone(),
                    (None, Some(ColumnValues::ByLang(values))) => values(lang),
                },
            })
            .collect(),
    };
    let mut formulas = Vec::new();
    for (index, c) in example.columns.iter().enumerate() {
        let Some(make) = &c.formula else { continue };
        let formula = make(&column);
        // Text order does not enter these formulas; the code-point order stands in for the browser's.
        let outcome = evaluate_formula(&formula, &worksheet, &|a: &str, b: &str| a.cmp(b));
        let result = outcome.map_err(|error| {
            let code = serde_json::to_value(error.code).ok().and_then(|code| code.as_str().map(str::to_owned)).unwrap_or_default();
            format!("Example {}: the formula {formula} failed ({code}).", example.id)
        })?;
        worksheet = store_column(&worksheet, index, Column { name: c.name.get(lang).to_owned(), kind: result.kind, values: result.values });
        formulas.push((c.key, Made { formula, index }));
    }
    Ok((worksheet, formulas))
}

/// What running one step needs: v1's `runAnalysisEntry` arguments.
pub struct StepRun<'a> {
    /// The command, an analysis id.
    pub id: &'a str,
    /// Its settings as the step's check gives them (columns by position).
    pub settings: &'a Js,
    pub worksheet: &'a Worksheet,
    pub regional: Regional,
    /// When the entry is made, in milliseconds.
    pub now: f64,
    pub author: &'a str,
}

/// Runs one analysis to the end and gives back its entry, done with its result or failed with the reason.
pub type RunStep<'a> = dyn FnMut(StepRun) -> Result<Js, String> + 'a;

/// `ReportInput`: what the report is made of, but for v1's `learnLink`, which the report's writer
/// finds itself.
#[derive(Clone, Debug, PartialEq)]
pub struct ReportInput {
    pub info: Js,
    pub entries: Vec<Js>,
    pub worksheet: Worksheet,
    pub author: String,
    pub file_name: String,
    pub regional: Regional,
    pub lang: Lang,
    pub now: f64,
}

pub struct BuiltExample {
    pub content: ProjectContent,
    pub report: ReportInput,
}

/// `DATA_DEFAULT_CELLS` (v1's `src/report/document.ts`): a worksheet up to this many cells opens the report.
const DATA_DEFAULT_CELLS: usize = 1_000;

/// `exampleReportSettings`: an example's report tells the story: the data stay in the project file
/// rather than opening the report, and the messages that the notes refer to, such as the
/// calculator's formula, are included. v1 flips every piece of `reportItems` whose default is not
/// that: the data when they are on by default, and every message, which is off by default; the
/// cover, the analyses and the notes are on by default and stay on.
fn example_report_settings(report: &ReportInput) -> Js {
    let mut toggled = Vec::new();
    let columns = used_column_count(&report.worksheet);
    if columns > 0 && columns * row_count(&report.worksheet) <= DATA_DEFAULT_CELLS {
        toggled.push(Js::String("data".to_owned()));
    }
    for entry in &report.entries {
        // `reportable`: a message that is not transient.
        let message = matches!(entry.get("kind"), Some(Js::String(kind)) if kind == "message");
        if message && !statlab_data::entries::is_truthy(entry.get("transient")) {
            toggled.push(entry.get("id").cloned().unwrap_or(Js::Null));
        }
    }
    // `{ ...DEFAULT_REPORT, toggled }`.
    Js::Object(vec![("toggled".to_owned(), Js::Array(toggled)), ("paper".to_owned(), Js::String("auto".to_owned()))])
}

fn s(text: &str) -> Js {
    Js::String(text.to_owned())
}

fn localized(en: &str, es: &str) -> Js {
    Js::Object(vec![("en".to_owned(), s(en)), ("es".to_owned(), s(es))])
}

/// `{ ...entry, id }`: the entry with its id replaced, where it was, or added at the end.
fn with_id(entry: Js, id: &str) -> Js {
    match entry {
        Js::Object(mut fields) => {
            match fields.iter_mut().find(|(key, _)| key == "id") {
                Some(field) => field.1 = s(id),
                None => fields.push(("id".to_owned(), s(id))),
            }
            Js::Object(fields)
        }
        _ => Js::Object(vec![("id".to_owned(), s(id))]),
    }
}

/// `buildExample`: run an example's analyses in order, between its notes, as a finished project and its report.
pub fn build_example(example: &Example, lang: Lang, run_step: &mut RunStep, now: f64) -> Result<BuiltExample, String> {
    let (worksheet, formulas) = example_worksheet(example, lang)?;
    let column = column_names(example, lang);
    let regional = example_regional(lang);
    let created_at = js::to_iso_string(now).ok_or("Invalid time value")?;
    let stamp = || vec![("createdAt".to_owned(), s(&created_at)), ("author".to_owned(), s(EXAMPLE_AUTHOR))];
    // Ids that stay the same from build to build, so the published files change only when an example does.
    let id = |index: usize| format!("e-example-{}-{}-{:02}", example.id, lang_code(lang), index + 1);
    let mut output: Vec<Js> = Vec::new();
    for (index, item) in example.items.iter().enumerate() {
        match item {
            ExampleItem::Note(text) => {
                let mut fields = stamp();
                fields.extend([("id".to_owned(), s(&id(index))), ("kind".to_owned(), s("note")), ("text".to_owned(), s(text.get(lang)))]);
                output.push(Js::Object(fields));
            }
            ExampleItem::Calculation(key) => {
                let made = formulas
                    .iter()
                    .find(|(known, _)| known == key)
                    .map(|(_, made)| made)
                    .ok_or_else(|| format!("Example {}: column “{key}” has no formula.", example.id))?;
                let title = command_title("calc.calculator");
                let vars =
                    Js::Object(vec![("formula".to_owned(), s(&made.formula)), ("target".to_owned(), s(&column_label(made.index, None)))]);
                let mut fields = stamp();
                fields.extend([
                    ("id".to_owned(), s(&id(index))),
                    ("kind".to_owned(), s("message")),
                    ("title".to_owned(), localized(&title.en, &title.es)),
                    ("text".to_owned(), localized(ui::logCalculated.en, ui::logCalculated.es)),
                    ("vars".to_owned(), vars),
                    ("tone".to_owned(), s("info")),
                ]);
                output.push(Js::Object(fields));
            }
            ExampleItem::Step { command, settings } => {
                let step = Js::Object(vec![("command".to_owned(), s(command)), ("settings".to_owned(), settings(&column, lang))]);
                let check = check_step(&step, &worksheet);
                let StepCheck::Analysis { id: checked, settings, .. } = &check else {
                    let check = json::from_serde(&step_check_json(&check));
                    return Err(format!(
                        "Example {} ({}): the {command} step does not check: {}",
                        example.id,
                        lang_code(lang),
                        json::stringify(&check)
                    ));
                };
                let entry = run_step(StepRun { id: checked, settings, worksheet: &worksheet, regional, now, author: EXAMPLE_AUTHOR })?;
                let status = entry.get("status");
                if !matches!(json::get(status, "state"), Some(Js::String(state)) if state == "done") {
                    let status = status.map_or_else(|| "undefined".to_owned(), json::stringify);
                    return Err(format!("Example {} ({}): {command} failed: {status}", example.id, lang_code(lang)));
                }
                output.push(with_id(entry, &id(index)));
            }
        }
    }
    let info = Js::Object(vec![("title".to_owned(), s(example.title.get(lang))), ("description".to_owned(), s(example.summary.get(lang)))]);
    let report = ReportInput {
        info: info.clone(),
        entries: output.clone(),
        worksheet: worksheet.clone(),
        author: EXAMPLE_AUTHOR.to_owned(),
        file_name: format!("{}.statlab", example.file.get(lang)),
        regional,
        lang,
        now,
    };
    let workspace = super::workspace::example_workspace(example.id, lang, &output, &created_at);
    let content = ProjectContent {
        worksheet,
        info,
        output: Js::Array(output),
        report: example_report_settings(&report),
        workspace,
        plant_floor: Js::Null,
    };
    Ok(BuiltExample { content, report })
}
