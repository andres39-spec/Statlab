//! The File menu, a translation of v1's `src/files/useProject.ts`: project files (worksheet, output
//! and details together), data import and export, sharing a copy, and the project's name and saved
//! state.

use std::sync::Arc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use statlab_data::entries::read_info;
use statlab_data::files::csv::{csv_options_for, worksheet_to_csv};
use statlab_data::files::detect::decode_text;
use statlab_data::files::import_data::{ImportOptions, count_data, import_rows};
use statlab_data::files::project::{PROJECT_EXTENSION, ProjectContent, ProjectError, parse_project, project_to_json};
use statlab_data::files::xlsx::{read_workbook, worksheet_to_xlsx};
use statlab_data::json::{self, Js};
use statlab_data::report_settings::read_report_settings;
use statlab_data::worksheet::{Worksheet, row_count, used_column_count};
use statlab_report::i18n::{Localized, strings as ui};
use wasm_bindgen::prelude::*;

use super::app::{App, Project, info_text, localized, undo_keys};
use super::file_access::{FileKind, SaveResult, choose_file, download, download_name, file_bytes, file_text, save_file};
use super::file_dialogs::{ImportSource, Unsaved};
use super::layout::commit_pending_edit;

const TEXT_EXTENSIONS: [&str; 5] = [".csv", ".tsv", ".txt", ".tab", ".dat"];
const WORKBOOK_EXTENSIONS: [&str; 2] = [".xlsx", ".xlsm"];

fn extension_of(name: &str) -> String {
    name.rfind('.').map_or(String::new(), |dot| name[dot..].to_lowercase())
}

/// A NUL byte in the first few kilobytes means a binary file (images, PDFs...), unless it is UTF-16.
fn looks_binary(bytes: &[u8]) -> bool {
    let utf16 = matches!(bytes, [0xff, 0xfe, ..] | [0xfe, 0xff, ..]);
    !utf16 && bytes.iter().take(8192).any(|byte| *byte == 0)
}

/// `looksLikeRecipeText`: whether a file's text is a recipe rather than a project file or data. A
/// light look only: Run recipe reads it properly.
fn looks_like_recipe_text(text: &str) -> bool {
    let Ok(value) = json::parse(text) else {
        // An assistant's answer saved as a file: the recipe is in it somewhere.
        return has_recipe_format(text);
    };
    let Js::Object(pairs) = &value else { return false };
    match value.get("format") {
        Some(Js::String(format)) if format == "statlab-recipe" => true,
        None => pairs.iter().any(|(key, _)| key == "steps" || key == "data"),
        _ => false,
    }
}

/// `/"format"\s*:\s*"statlab-recipe"/`.
fn has_recipe_format(text: &str) -> bool {
    let is_space = |c: char| c.is_whitespace() || c == '\u{feff}';
    text.match_indices("\"format\"").any(|(at, key)| {
        let rest = text[at + key.len()..].trim_start_matches(is_space);
        rest.strip_prefix(':').is_some_and(|rest| rest.trim_start_matches(is_space).starts_with("\"statlab-recipe\""))
    })
}

fn project_error(error: ProjectError) -> Localized {
    match error {
        ProjectError::NotAProject => ui::errorNotProject,
        ProjectError::NewerVersion => ui::errorNewerProject,
        ProjectError::Damaged => ui::errorDamagedProject,
    }
}

/// The kinds of file the pickers offer.
pub(crate) fn kind(app: App, which: &str) -> FileKind {
    let description = |words: Localized| app.say(&words, &[]);
    match which {
        "project" => {
            FileKind { description: description(ui::fileKindProject), mime: "application/json", extensions: vec![PROJECT_EXTENSION] }
        }
        "data" => FileKind {
            description: description(ui::fileKindData),
            mime: "text/plain",
            extensions: TEXT_EXTENSIONS.iter().chain(&WORKBOOK_EXTENSIONS).copied().collect(),
        },
        "csv" => FileKind { description: description(ui::fileKindCsv), mime: "text/csv", extensions: vec![".csv"] },
        "xlsx" => FileKind {
            description: description(ui::fileKindXlsx),
            mime: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            extensions: vec![".xlsx"],
        },
        _ => FileKind { description: description(ui::fileKindRecipe), mime: "application/json", extensions: vec![".json"] },
    }
}

/// Log a message about files: about this session only, so not kept with the project.
fn message(app: App, title: Localized, words: Localized, vars: &[(&str, String)], tone: &str) {
    app.message(localized(&title), &words, vars, tone, true);
}

/// `Intl.DateTimeFormat(lang, { dateStyle: 'medium', timeStyle: 'short' })`.
fn date_time(app: App, iso: &str) -> String {
    super::output::when(iso, app.lang.get_untracked())
}

/// The file's name, or one made from the project title, or Untitled.
pub(crate) fn current_name(app: App) -> String {
    if let Some(name) = app.project.with_untracked(|project| project.as_ref().map(|project| project.name.clone())) {
        return name;
    }
    let title = app.output.with_untracked(|output| info_text(&output.info, "title"));
    let cleaned: String = title.chars().map(|c| if "/\\:*?\"<>|".contains(c) { ' ' } else { c }).collect();
    let cleaned = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let cleaned: String = cleaned.chars().take(80).collect::<String>().trim().to_owned();
    let base = if cleaned.is_empty() { app.say(&ui::untitled, &[]) } else { cleaned };
    format!("{base}{PROJECT_EXTENSION}")
}

/// Whether there is work that replacing the project would lose.
fn has_unsaved_work(app: App) -> bool {
    if let Some((worksheet, revision)) = app.project.with_untracked(|project| project.as_ref().map(|project| project.saved.clone())) {
        return !Arc::ptr_eq(&worksheet, &app.worksheet()) || revision != app.revision();
    }
    let (info, output, _) = app.session();
    used_column_count(&app.worksheet()) > 0
        || !output.is_empty()
        || !info_text(&info, "title").is_empty()
        || !info_text(&info, "description").is_empty()
}

/// Run a step that replaces the project, after asking to save unsaved work.
fn after_saving(app: App, opening: bool, run: impl Fn() + 'static) {
    if !has_unsaved_work(app) {
        run();
        return;
    }
    let run = std::rc::Rc::new(run);
    let (on_save, on_discard) = (std::rc::Rc::clone(&run), run);
    super::file_dialogs::unsaved(
        app,
        Unsaved {
            opening,
            name: current_name(app),
            save: Box::new(move || {
                let run = std::rc::Rc::clone(&on_save);
                spawn_local(async move {
                    if save(app, false).await {
                        run();
                    }
                });
            }),
            discard: Box::new(move || on_discard()),
        },
    );
}

fn start_new(app: App) {
    if !app.worksheet().columns.is_empty() {
        app.replace_worksheet(Worksheet::default());
    }
    app.replace_output(read_info(None), Vec::new(), read_report_settings(None));
    app.project.set(None);
    message(app, ui::logNewTitle, ui::logNew, &[("undo", undo_keys(app.mac).to_owned())], "info");
}

pub(crate) fn new_project(app: App) {
    after_saving(app, false, move || start_new(app));
}

/// Open a project file's text; false if it isn't one, after saying why.
fn open_project_text(app: App, name: &str, text: &str, handle: JsValue) -> bool {
    let opened = match parse_project(text) {
        Ok(opened) => opened,
        Err(error) => {
            message(app, ui::logOpenTitle, project_error(error), &[("name", name.to_owned())], "error");
            return false;
        }
    };
    let ProjectContent { worksheet, info, output, report } = opened.content;
    let entries = json::array(Some(&output)).unwrap_or_default().to_vec();
    let results = entries.len();
    let (columns, rows) = (used_column_count(&worksheet), row_count(&worksheet));
    app.replace_worksheet(worksheet);
    let revision = app.replace_output(info, entries, report);
    app.project.set(Some(Project { name: name.to_owned(), handle, saved: (app.worksheet(), revision) }));
    let mut vars = vec![
        ("name", name.to_owned()),
        ("columns", app.count(columns as f64)),
        ("rows", app.count(rows as f64)),
        ("results", app.count(results as f64)),
    ];
    match (opened.saved_by, opened.saved_at) {
        (Some(by), Some(at)) if !by.is_empty() && !at.is_empty() => {
            vars.push(("by", by));
            vars.push(("when", date_time(app, &at)));
            message(app, ui::logOpenTitle, ui::logOpenedBy, &vars, "info");
        }
        _ => message(app, ui::logOpenTitle, ui::logOpened, &vars, "info"),
    }
    if opened.skipped > 0 {
        message(app, ui::logOpenTitle, ui::logSkipped, &[("name", name.to_owned()), ("count", app.count(opened.skipped as f64))], "error");
    }
    true
}

/// Open a project from text fetched from elsewhere, such as an example, after asking to save
/// unsaved work.
pub(crate) fn open_text(app: App, name: String, text: String, on_opened: impl Fn() + 'static) {
    after_saving(app, true, move || {
        if open_project_text(app, &name, &text, JsValue::NULL) {
            on_opened();
        }
    });
}

/// Start a new project with these data and details, after asking to save unsaved work, then call
/// `then` to fill its output (a recipe that brings its own data).
pub(crate) fn start_project(app: App, worksheet: Worksheet, title: String, description: String, then: impl Fn() + 'static) {
    after_saving(app, true, move || {
        app.replace_worksheet(worksheet.clone());
        let info = super::app::fields(vec![("title", super::app::text(&title)), ("description", super::app::text(&description))]);
        app.replace_output(info, Vec::new(), read_report_settings(None));
        app.project.set(None);
        then();
    });
}

/// Open whatever file the user picked or dropped: a project opens, a recipe (or a project an AI
/// assistant wrote as one) goes to Run recipe, data files go to the import dialog.
pub(crate) fn open_file(app: App, file: web_sys::File, handle: JsValue) {
    spawn_local(async move {
        let name = file.name();
        let extension = extension_of(&name);
        let read = async {
            if extension == PROJECT_EXTENSION || extension == ".json" {
                let text = file_text(&file).await?;
                if looks_like_recipe_text(&text) {
                    super::recipe_dialogs::run(app, Some((name.clone(), text)));
                } else {
                    let (name, handle) = (name.clone(), handle.clone());
                    after_saving(app, true, move || _ = open_project_text(app, &name, &text, handle.clone()));
                }
            } else if extension == ".xls" {
                message(app, ui::logImportTitle, ui::errorLegacyXls, &[("name", name.clone())], "error");
            } else if WORKBOOK_EXTENSIONS.contains(&extension.as_str()) {
                let sheets = read_workbook(&file_bytes(&file).await?).ok()?;
                super::file_dialogs::import(app, ImportSource::Workbook { name: name.clone(), sheets });
            } else {
                let bytes = file_bytes(&file).await?;
                if looks_binary(&bytes) {
                    message(app, ui::logImportTitle, ui::errorUnsupported, &[("name", name.clone())], "error");
                } else {
                    let text = decode_text(&bytes).0;
                    if looks_like_recipe_text(&text) {
                        super::recipe_dialogs::run(app, Some((name.clone(), text)));
                    } else {
                        super::file_dialogs::import(app, ImportSource::Text { name: name.clone(), text });
                    }
                }
            }
            Some(())
        };
        if read.await.is_none() {
            message(app, ui::logImportTitle, ui::errorRead, &[("name", name)], "error");
        }
    });
}

pub(crate) fn open(app: App) {
    spawn_local(async move {
        if let Some((file, handle)) = choose_file(&[kind(app, "project"), kind(app, "recipe")]).await {
            open_file(app, file, handle);
        }
    });
}

pub(crate) fn import_data(app: App) {
    spawn_local(async move {
        if let Some((file, _)) = choose_file(&[kind(app, "data")]).await {
            open_file(app, file, JsValue::NULL);
        }
    });
}

/// Read the file's rows into the worksheet, as the Import dialog chose.
pub(crate) fn apply_import(app: App, name: &str, rows: &[Vec<String>], options: &ImportOptions) {
    app.edit(|worksheet| import_rows(worksheet, rows, options));
    let (data_rows, columns) = count_data(rows, options.header);
    app.message(
        localized(&ui::logImportTitle),
        &ui::logImported,
        &[("name", name.to_owned()), ("columns", app.count(columns as f64)), ("rows", app.count(data_rows as f64))],
        "info",
        false,
    );
}

fn report_save(app: App, result: &SaveResult, title: Localized, done: Localized, downloaded: Localized, name: &str) {
    match result {
        SaveResult::Saved { name, downloaded: was_downloaded, .. } => {
            message(app, title, if *was_downloaded { downloaded } else { done }, &[("name", name.clone())], "info");
        }
        SaveResult::Failed => message(app, title, ui::errorSave, &[("name", name.to_owned())], "error"),
        SaveResult::Cancelled => {}
    }
}

/// What a save records as saved: the worksheet and the output's revision.
type SavedState = (Arc<Worksheet>, u64);

/// The project file as it would be saved right now, and what it saved; or why it can't be written,
/// rather than an empty file over the user's project.
pub(crate) fn project_bytes(app: App) -> Result<(Vec<u8>, SavedState), String> {
    commit_pending_edit();
    let worksheet = app.worksheet();
    let revision = app.revision();
    let (info, output, report) = app.session();
    let content = ProjectContent { worksheet: (*worksheet).clone(), info, output: Js::Array(output), report };
    let commit = app.env.with_value(|env| env.commit.clone());
    let text = project_to_json(&content, js_sys::Date::now(), &app.author.get_untracked(), &commit)?;
    Ok((text.into_bytes(), (worksheet, revision)))
}

/// Save the project; whether it was saved.
async fn save(app: App, save_as: bool) -> bool {
    let name = current_name(app);
    let Ok((bytes, saved)) = project_bytes(app) else {
        report_save(app, &SaveResult::Failed, ui::logSaveTitle, ui::logSaved, ui::logSavedDownload, &name);
        return false;
    };
    let handle = if save_as {
        JsValue::NULL
    } else {
        app.project.with_untracked(|project| project.as_ref().map_or(JsValue::NULL, |project| project.handle.clone()))
    };
    let result = save_file(&bytes, &name, &kind(app, "project"), &handle).await;
    if let SaveResult::Saved { name, handle, .. } = &result {
        app.project.set(Some(Project { name: name.clone(), handle: handle.clone(), saved }));
    }
    report_save(app, &result, ui::logSaveTitle, ui::logSaved, ui::logSavedDownload, &name);
    matches!(result, SaveResult::Saved { .. })
}

pub(crate) fn save_command(app: App, save_as: bool) {
    spawn_local(async move {
        save(app, save_as).await;
    });
}

/// Download the project as a file to send to someone, without changing where Save writes.
pub(crate) fn download_copy(app: App) {
    let name = download_name(&current_name(app));
    let Ok((bytes, _)) = project_bytes(app) else {
        message(app, ui::logCopyTitle, ui::errorSave, &[("name", name)], "error");
        return;
    };
    download(&bytes, "application/json", &name);
    message(app, ui::logCopyTitle, ui::logCopied, &[("name", name)], "info");
}

/// The project file as it would be downloaded now, for the report's ZIP.
pub(crate) fn project_file(app: App) -> Result<(String, Vec<u8>), String> {
    Ok((download_name(&current_name(app)), project_bytes(app)?.0))
}

pub(crate) fn export(app: App, xlsx: bool) {
    spawn_local(async move {
        commit_pending_edit();
        let worksheet = app.worksheet();
        if used_column_count(&worksheet) == 0 {
            message(app, ui::logExportTitle, ui::errorEmptyExport, &[], "error");
            return;
        }
        let current = current_name(app);
        let base = if current.to_lowercase().ends_with(".statlab") { &current[..current.len() - 8] } else { current.as_str() };
        let name = format!("{base}.{}", if xlsx { "xlsx" } else { "csv" });
        let bytes = if xlsx {
            worksheet_to_xlsx(&worksheet)
        } else {
            // With a byte order mark, so Excel reads it as UTF-8.
            let mut bytes = "\u{feff}".as_bytes().to_vec();
            bytes.extend(worksheet_to_csv(&worksheet, csv_options_for(app.regional.get_untracked())).into_bytes());
            bytes
        };
        let result = save_file(&bytes, &name, &kind(app, if xlsx { "xlsx" } else { "csv" }), &JsValue::NULL).await;
        report_save(app, &result, ui::logExportTitle, ui::logExported, ui::logExportedDownload, &name);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_recipes_from_projects() {
        assert!(looks_like_recipe_text(r#"{"format":"statlab-recipe","steps":[]}"#));
        assert!(looks_like_recipe_text(r#"{"steps":[]}"#));
        assert!(!looks_like_recipe_text(r#"{"format":"statlab-project"}"#));
        assert!(!looks_like_recipe_text("[1]"));
        assert!(looks_like_recipe_text("Here it is:\n```json\n{ \"format\" :\n \"statlab-recipe\", \"steps\": [ ] }\n```"));
        assert!(!looks_like_recipe_text("plain words"));
    }
}
