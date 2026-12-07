//! v1's `src/output/entries.ts`: the Output pane's log as a project keeps it, read back field by
//! field. Entries that are damaged, or that a newer StatLab wrote in a form this one does not
//! know, are left out and counted.

use std::collections::HashSet;

use crate::files::xlsx::parse_iso_date;
use crate::js;
use crate::json::{Js, array, get, is, is_object, is_one_of, text};
use crate::results::{is_analysis_id, is_analysis_result};
use crate::source::read_source;

/// Notes and names longer than this are cut when a file is read, to keep a damaged file from stalling the app.
const MAX_TEXT: usize = 100_000;
const MAX_NAME: usize = 200;

/// `isText(value, max)`: a string of at most `max` UTF-16 units.
fn is_text(value: Option<&Js>, max: usize) -> bool {
    text(value).is_some_and(|text| text.len() <= max || js::length(text) <= max)
}

fn is_localized(value: Option<&Js>) -> bool {
    is_object(value) && is_text(get(value, "en"), MAX_TEXT) && is_text(get(value, "es"), MAX_TEXT)
}

/// `isTime`: a time `Date.parse` reads.
fn is_time(value: Option<&Js>) -> bool {
    is_text(value, 40) && !parse_iso_date(text(value).unwrap_or_default()).is_nan()
}

fn is_vars(value: Option<&Js>) -> bool {
    match value {
        Some(Js::Object(entries)) => entries.iter().all(|(_, item)| is_text(Some(item), MAX_TEXT)),
        _ => false,
    }
}

fn object(fields: Vec<(&str, Js)>) -> Js {
    Js::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

fn read_status(value: Option<&Js>) -> Option<Js> {
    if !is_object(value) {
        return None;
    }
    let state = get(value, "state");
    if is(state, "done") {
        let result = get(value, "result");
        return is_analysis_result(result)
            .then(|| object(vec![("state", Js::String("done".into())), ("result", result.cloned().unwrap_or(Js::Null))]));
    }
    if is(state, "failed") {
        let (reason, message) = (get(value, "reason"), get(value, "message"));
        if is_one_of(reason, &["start", "python", "result", "interrupted"]) && is_text(message, MAX_TEXT) {
            return Some(object(vec![("state", Js::String("failed".into())), ("reason", reason?.clone()), ("message", message?.clone())]));
        }
        return None;
    }
    if is(state, "running") {
        return Some(interrupted());
    }
    None
}

/// A result whose analysis was still running: `{ state: 'failed', reason: 'interrupted', message: '' }`.
fn interrupted() -> Js {
    object(vec![
        ("state", Js::String("failed".into())),
        ("reason", Js::String("interrupted".into())),
        ("message", Js::String(String::new())),
    ])
}

/// `readEntry`: one saved entry, checked field by field.
fn read_entry(value: Option<&Js>) -> Option<Js> {
    let id = get(value, "id");
    if !is_object(value) || !is_text(id, 100) || text(id) == Some("") || !is_time(get(value, "createdAt")) {
        return None;
    }
    let author = get(value, "author");
    if author.is_some() && !is_text(author, MAX_NAME) {
        return None;
    }
    let mut entry = vec![("id", id?.clone()), ("createdAt", get(value, "createdAt")?.clone())];
    if text(author).is_some_and(|author| !author.is_empty()) {
        entry.push(("author", author?.clone()));
    }
    let field = |key| get(value, key);
    match text(field("kind")) {
        Some("message") => {
            let (title, body, vars, tone) = (field("title"), field("text"), field("vars"), field("tone"));
            if !is_localized(title) || !is_localized(body) || !is_one_of(tone, &["info", "error"]) {
                return None;
            }
            if vars.is_some() && !is_vars(vars) {
                return None;
            }
            entry.extend([
                ("kind", Js::String("message".into())),
                ("title", title?.clone()),
                ("text", body?.clone()),
                ("tone", tone?.clone()),
            ]);
            if let Some(vars) = vars {
                entry.push(("vars", vars.clone()));
            }
        }
        Some("analysis") => {
            let (analysis, title, code, file_name, updated_at) =
                (field("analysis"), field("title"), field("code"), field("fileName"), field("updatedAt"));
            let status = read_status(field("status"));
            if !is_analysis_id(analysis)
                || !is_localized(title)
                || !is_text(code, 50_000_000)
                || !is_text(file_name, MAX_NAME)
                || status.is_none()
            {
                return None;
            }
            if updated_at.is_some() && !is_time(updated_at) {
                return None;
            }
            // A damaged source only means the result cannot follow its data any more.
            let source = field("source").and_then(|source| read_source(Some(source)));
            entry.extend([
                ("kind", Js::String("analysis".into())),
                ("analysis", analysis?.clone()),
                ("title", title?.clone()),
                ("code", code?.clone()),
                ("fileName", file_name?.clone()),
                ("status", status?),
            ]);
            if let Some(source) = source {
                entry.push(("source", source));
            }
            if text(updated_at).is_some_and(|time| !time.is_empty()) {
                entry.push(("updatedAt", updated_at?.clone()));
            }
        }
        Some("note") => {
            let (body, edited_at) = (field("text"), field("editedAt"));
            if !is_text(body, MAX_TEXT) {
                return None;
            }
            if edited_at.is_some() && !is_time(edited_at) {
                return None;
            }
            entry.extend([("kind", Js::String("note".into())), ("text", body?.clone())]);
            if text(edited_at).is_some_and(|time| !time.is_empty()) {
                entry.push(("editedAt", edited_at?.clone()));
            }
        }
        _ => return None,
    }
    Some(object(entry))
}

/// `readEntries`: the saved entries, in order, and how many were left out.
pub fn read_entries(data: Option<&Js>) -> (Vec<Js>, usize) {
    let Some(items) = array(data) else {
        return (Vec::new(), 0);
    };
    let mut entries = Vec::new();
    let mut seen = HashSet::new();
    let mut skipped = 0;
    for item in items {
        match read_entry(Some(item)) {
            Some(entry) if seen.insert(text(entry.get("id")).unwrap_or_default().to_owned()) => entries.push(entry),
            _ => skipped += 1,
        }
    }
    (entries, skipped)
}

/// `saveEntries`: the entries a project keeps, in order; an analysis still running is saved as
/// interrupted, since its result would arrive after the file was written.
pub fn save_entries(entries: &[Js]) -> Vec<Js> {
    entries
        .iter()
        .filter(|entry| {
            let kind = text(entry.get("kind"));
            kind != Some("planned") && !(kind == Some("message") && is_truthy(entry.get("transient")))
        })
        .map(|entry| match entry {
            Js::Object(fields) if is(entry.get("kind"), "analysis") && is(get(entry.get("status"), "state"), "running") => Js::Object(
                fields.iter().map(|(key, value)| (key.clone(), if key == "status" { interrupted() } else { value.clone() })).collect(),
            ),
            _ => entry.clone(),
        })
        .collect()
}

/// JavaScript's truthiness.
pub fn is_truthy(value: Option<&Js>) -> bool {
    match value {
        None | Some(Js::Null) => false,
        Some(Js::Bool(b)) => *b,
        Some(Js::Number(x)) => *x != 0.0 && !x.is_nan(),
        Some(Js::String(text)) => !text.is_empty(),
        Some(_) => true,
    }
}

/// `readInfo`: the project's title and description.
pub fn read_info(data: Option<&Js>) -> Js {
    let (title, description) = if is_object(data) {
        let (title, description) = (get(data, "title"), get(data, "description"));
        (if is_text(title, 500) { text(title) } else { None }, if is_text(description, MAX_TEXT) { text(description) } else { None })
    } else {
        (None, None)
    };
    object(vec![
        ("title", Js::String(title.unwrap_or_default().to_owned())),
        ("description", Js::String(description.unwrap_or_default().to_owned())),
    ])
}
