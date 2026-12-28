//! v1's `src/recipes/runSteps.ts`: running a recipe where there is no Output pane to show each
//! result as it comes (the examples, the command line and its MCP server). Each step that passed its
//! check runs in turn and becomes the entry the app would log for it: an analysis with its result,
//! a Data or Calc command with what it did to the worksheet, which the steps after it work on, or a note.
//!
//! What v1 takes from its surroundings is a parameter here: the engine (in the browser the
//! WebAssembly's caller hands it over, on the command line `statlab_engine`), each new entry's id
//! (v1's `newEntryId` is random) and the time.

use std::borrow::Cow;

use statlab_data::data_steps::{Orders, change, plain_orders};
use statlab_data::js;
use statlab_data::json::{Js, to_serde};
use statlab_data::recipe::StepCheck;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::Natural;
use super::analyses::{ANALYSES, AnalysisRun, analysis_run};
use super::data_log::data_log;
use super::distribution_id::{stored_columns, with_stored};
use crate::examples::menus::{command_title, result_title};
use crate::examples::recipe_texts::change_text;
use crate::i18n::Lang;

/// Runs one analysis in the engine: its output, or the error the engine stopped with.
pub type Engine<'a> = dyn FnMut(&AnalysisRun) -> Result<Js, String> + 'a;

/// `StepRunOptions`, but for the engine and the ids, which are parameters of their own.
#[derive(Clone, Copy)]
pub struct StepRunOptions<'a> {
    pub worksheet: &'a Worksheet,
    pub regional: Regional,
    /// The browser's text order (see `Natural`).
    pub natural: Natural<'a>,
    /// When each entry is made, in milliseconds.
    pub now: f64,
    /// Who signs the entries, if anyone.
    pub author: Option<&'a str>,
}

/// `pythonErrorMessage`: an error's last line, which says what went wrong.
pub fn python_error_message(text: &str) -> String {
    let last = js::trim(text).split('\n').next_back().unwrap_or_default();
    if last.is_empty() { text.to_owned() } else { last.to_owned() }
}

fn s(text: &str) -> Js {
    Js::String(text.to_owned())
}

/// The fields every entry starts with: its id, when it was made, and who signs it.
fn stamp(id: &str, options: &StepRunOptions) -> Result<Vec<(String, Js)>, String> {
    let created_at = js::to_iso_string(options.now).ok_or("Invalid time value")?;
    let mut fields = vec![("id".to_owned(), s(id)), ("createdAt".to_owned(), s(&created_at))];
    if let Some(author) = options.author.filter(|author| !author.is_empty()) {
        fields.push(("author".to_owned(), s(author)));
    }
    Ok(fields)
}

/// `runAnalysisEntry`: one analysis, run to the end: done with its result, or failed with the reason.
pub fn run_analysis_entry(id: &str, settings: &Js, options: &StepRunOptions, engine: &mut Engine, entry_id: &str) -> Result<Js, String> {
    let title = result_title(id);
    let run = match analysis_run(id, options.worksheet, &to_serde(settings), options.regional, options.natural) {
        Ok(run) => run,
        // Refused before it could start, for a reason in the data (a factor of 51 levels): a
        // failed entry, so the other steps still run and the report says why (M4 review).
        Err(message) => {
            let Some(&(_, file_name)) = ANALYSES.iter().find(|(known, _)| *known == id) else { return Err(message) };
            let mut fields = stamp(entry_id, options)?;
            fields.extend([
                ("kind".to_owned(), s("analysis")),
                ("analysis".to_owned(), s(id)),
                ("title".to_owned(), Js::Object(vec![("en".to_owned(), s(&title.en)), ("es".to_owned(), s(&title.es))])),
                ("code".to_owned(), s("")),
                ("fileName".to_owned(), s(file_name)),
                (
                    "status".to_owned(),
                    Js::Object(vec![
                        ("state".to_owned(), s("failed")),
                        ("reason".to_owned(), s("python")),
                        ("message".to_owned(), s(&message)),
                    ]),
                ),
            ]);
            return Ok(Js::Object(fields));
        }
    };
    let mut fields = stamp(entry_id, options)?;
    fields.extend([
        ("kind".to_owned(), s("analysis")),
        ("analysis".to_owned(), s(id)),
        ("title".to_owned(), Js::Object(vec![("en".to_owned(), s(&title.en)), ("es".to_owned(), s(&title.es))])),
        ("code".to_owned(), s(&run.script.code)),
        ("fileName".to_owned(), s(run.file_name)),
    ]);
    let status = match engine(&run) {
        Ok(value) => run.finished_status(Some(&value)),
        Err(error) => Js::Object(vec![
            ("state".to_owned(), s("failed")),
            ("reason".to_owned(), s("python")),
            ("message".to_owned(), s(&python_error_message(&error))),
        ]),
    };
    fields.push(("status".to_owned(), status));
    fields.push(("source".to_owned(), run.source));
    Ok(Js::Object(fields))
}

/// `runSteps`: the steps that passed their check, in recipe order: each analysis run to the end,
/// each Data or Calc command done, each note as it was written; and the worksheet they leave. `new_id` gives each entry its id, in the order they are made, and
/// `on_entry` hears of each entry as it is made, to say how the run is going.
pub fn run_steps(
    checks: &[StepCheck],
    options: &StepRunOptions,
    engine: &mut Engine,
    new_id: &mut dyn FnMut() -> String,
    on_entry: &mut dyn FnMut(&Js),
) -> Result<(Vec<Js>, Worksheet), String> {
    let mut entries = Vec::new();
    let mut worksheet = Cow::Borrowed(options.worksheet);
    for check in checks {
        let entry = match check {
            StepCheck::Bad { .. } => continue,
            StepCheck::Note(text) => {
                let mut fields = stamp(&new_id(), options)?;
                fields.extend([("kind".to_owned(), s("note")), ("text".to_owned(), s(text))]);
                Js::Object(fields)
            }
            StepCheck::Analysis { id, settings, .. } => {
                let options = StepRunOptions { worksheet: &worksheet, ..*options };
                let mut stored = Vec::new();
                let entry = {
                    // The columns an analysis was asked to keep (P11: Johnson's transformed values).
                    let mut engine = |run: &AnalysisRun| {
                        let value = engine(run)?;
                        stored = stored_columns(&run.id, &run.meta, &value);
                        Ok(value)
                    };
                    run_analysis_entry(id, settings, &options, &mut engine, &new_id())?
                };
                if !stored.is_empty() {
                    worksheet = Cow::Owned(with_stored(&worksheet, stored));
                }
                entry
            }
            StepCheck::Data { id, settings, .. } => {
                let orders = Orders { natural: options.natural, ..plain_orders() };
                let mut fields = stamp(&new_id(), options)?;
                let title = command_title(id);
                let (said, tone) = match change(id, settings, &worksheet, orders) {
                    Ok(change) => {
                        let said = data_log(id, settings, &worksheet, &change, options.regional);
                        worksheet = Cow::Owned(change.worksheet);
                        (said, "info")
                    }
                    // Not after a check, unless a step before it failed: the worksheet stays as it is.
                    Err(problem) => ([Lang::En, Lang::Es].map(|lang| change_text(&problem, lang)), "error"),
                };
                fields.extend([
                    ("kind".to_owned(), s("message")),
                    ("title".to_owned(), Js::Object(vec![("en".to_owned(), s(&title.en)), ("es".to_owned(), s(&title.es))])),
                    ("text".to_owned(), Js::Object(vec![("en".to_owned(), s(&said[0])), ("es".to_owned(), s(&said[1]))])),
                    ("tone".to_owned(), s(tone)),
                ]);
                Js::Object(fields)
            }
        };
        on_entry(&entry);
        entries.push(entry);
    }
    Ok((entries, worksheet.into_owned()))
}

#[cfg(test)]
mod tests {
    use super::python_error_message;

    #[test]
    fn keeps_the_last_line_of_an_error() {
        assert_eq!(python_error_message("Traceback\n  line 3\nValueError: no data\n"), "ValueError: no data");
        assert_eq!(python_error_message("  \n "), "  \n ");
        assert_eq!(python_error_message("one"), "one");
    }
}
