//! Dialogs that remember (P10): the sweep that opens every Stat and Graph command's dialog on the
//! settings of its results in Help › Examples, and on each of those settings with one choice changed,
//! and checks that it gives them back; and what a person sees of it.
//!
//! A command that fails here has a dialog whose signals do not start from its settings: make each with
//! `tool.start("<where the settings keep it>", default)` (`crates/statlab-web/src/ui/remember.rs`).

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use serde_json::{Value, json};
use statlab_data::json::{self as js, Js, from_serde, to_serde};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::settings::{Reading, read_settings, shape_of};
use statlab_data::shape::Shape;
use statlab_data::source::column_ref;
use statlab_data::worksheet::Worksheet;
use statlab_report::scripts::analyses::analysis_run;

use super::grid::header;
use super::projects::project_file;
use super::{
    El, Name, Page, Site, Test, column, entries, finished_entry, open_dialog, output, press_button, requests, type_into, us, wait_column,
};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("remember: every dialog gives back its settings (1 of 6)", |site| sweep(site, 0)),
    ("remember: every dialog gives back its settings (2 of 6)", |site| sweep(site, 1)),
    ("remember: every dialog gives back its settings (3 of 6)", |site| sweep(site, 2)),
    ("remember: every dialog gives back its settings (4 of 6)", |site| sweep(site, 3)),
    ("remember: every dialog gives back its settings (5 of 6)", |site| sweep(site, 4)),
    ("remember: every dialog gives back its settings (6 of 6)", |site| sweep(site, 5)),
    ("remember: a command opens with its last settings, and Reset puts back the first ones", last_settings),
    ("remember: a dialog starts afresh when its column is gone or holds text", column_changed),
    ("remember: a dialog that changes the worksheet keeps its choices", data_dialogs),
    ("remember: editing a result's settings updates it in place, and Undo puts it back", edits_in_place),
    ("remember: an edited result can go in a new one", adds_new),
    ("remember: says so when an edited result's column is gone", edit_without_column),
];

const PARTS: usize = 6;
/// Results in one project of the sweep: more make the page slow to draw.
const BATCH: usize = 60;

// ---- The sweep --------------------------------------------------------------------------------

/// A value a shape takes, where it has a simple one.
fn sample(shape: &Shape, numeric: &[String]) -> Option<Value> {
    Some(match shape {
        Shape::Bool => json!(true),
        Shape::Num { min, max, integer } => {
            let usual = if *integer { [2.0, 1.0, *min] } else { [0.5, 1.0, *min] };
            json!(usual.into_iter().find(|x| x >= min && x <= max)?)
        }
        Shape::Percent { .. } => json!(90),
        Shape::Text(_) => json!("x"),
        Shape::Choice(values) => to_serde(values.first()?),
        Shape::Nullable(inner) => sample(inner, numeric)?,
        Shape::List { item, min, .. } => Value::Array(std::iter::repeat_n(sample(item, numeric)?, (*min).max(1)).collect()),
        Shape::Obj(fields) => {
            Value::Object(fields.iter().map(|(key, shape)| Some(((*key).to_owned(), sample(shape, numeric)?))).collect::<Option<_>>()?)
        }
        Shape::Tagged { .. } | Shape::Step(_) => return None,
        Shape::Column | Shape::OptionalColumn => json!(numeric.first()?),
    })
}

/// A value of settings (as a recipe writes them) with one choice changed, every way there is a simple
/// one: each with where it changed.
fn changes(shape: &Shape, value: &Value, names: &[String], path: &str) -> Vec<(String, Value)> {
    let one = |value: Value| (path.to_owned(), value);
    match shape {
        Shape::Bool => vec![one(json!(!value.as_bool().unwrap_or_default()))],
        Shape::Num { min, max, integer } => {
            let x = value.as_f64().unwrap_or_default();
            let other = if *integer { [x + 1.0, x - 1.0] } else { [x * 0.75, x + 0.25] };
            other.into_iter().find(|other| *other != x && other >= min && other <= max).map(|x| one(json!(x))).into_iter().collect()
        }
        Shape::Percent { min, max } => {
            let x = value.as_f64().unwrap_or_default();
            [90.0, 97.5].into_iter().find(|other| *other != x && other >= min && other <= max).map(|x| one(json!(x))).into_iter().collect()
        }
        Shape::Text(_) => vec![one(json!(format!("{}x", value.as_str().unwrap_or_default())))],
        Shape::Choice(values) => values.iter().map(to_serde).filter(|other| other != value).map(one).collect(),
        Shape::Nullable(inner) if value.is_null() => sample(inner, names).map(one).into_iter().collect(),
        Shape::Nullable(inner) => {
            let mut all = changes(inner, value, names, path);
            all.push(one(Value::Null));
            all
        }
        Shape::List { item, min, max } => {
            let items = value.as_array().cloned().unwrap_or_default();
            let mut all = Vec::new();
            for i in 0..items.len().min(2) {
                for (path, changed) in changes(item, &items[i], names, &format!("{path}.{i}")) {
                    let mut items = items.clone();
                    items[i] = changed;
                    all.push((path, Value::Array(items)));
                }
            }
            if items.len() > *min {
                all.push(one(Value::Array(items[..items.len() - 1].to_vec())));
            }
            if items.len() < *max {
                let more = if matches!(**item, Shape::Column) {
                    names.iter().map(|name| json!(name)).find(|name| !items.contains(name))
                } else {
                    sample(item, names).filter(|more| !items.contains(more))
                };
                all.extend(more.map(|more| one(Value::Array(items.iter().cloned().chain([more]).collect()))));
            }
            all
        }
        Shape::Obj(fields) => fields
            .iter()
            .flat_map(|(key, shape)| {
                let path = if path.is_empty() { (*key).to_owned() } else { format!("{path}.{key}") };
                changes(shape, &value[*key], names, &path).into_iter().map(move |(path, changed)| {
                    let mut all = value.clone();
                    all[*key] = changed;
                    (path, all)
                })
            })
            .collect(),
        Shape::Tagged { key, variants } => {
            let now = value[*key].as_str().unwrap_or_default();
            let mut all = Vec::new();
            for (word, shape) in variants {
                if *word == now {
                    all.extend(changes(shape, value, names, path));
                } else if let Some(mut other) = sample(shape, names) {
                    other[*key] = json!(word);
                    all.push(one(other));
                }
            }
            all
        }
        // A report card has no dialog of its own: the Assistant sets it up.
        Shape::Step(_) => Vec::new(),
        Shape::Column | Shape::OptionalColumn => {
            let mut all: Vec<_> = names.iter().map(|name| json!(name)).find(|name| name != value).map(one).into_iter().collect();
            if matches!(shape, Shape::OptionalColumn) && !value.is_null() {
                all.push(one(Value::Null));
            }
            all
        }
    }
}

/// Settings a recipe may give that a command does not use, or that its dialog does not offer, by the end
/// a part of the command and where they are: the dialog leaves them out, which changes nothing it can show.
const LEFT_OUT: &[(&str, &str, &str)] = &[
    ("graph.3d.wireframe", "levels", "a wireframe has no levels"),
    // Charts that take one historical value ignore the other.
    ("individuals.mr", "historical.mean", "a chart of spread has only sigma"),
    ("subgroups.r", "historical.mean", "a chart of spread has only sigma"),
    ("subgroups.s", "historical.mean", "a chart of spread has only sigma"),
    ("attributes.np", "historical.sigma", "a counts chart has only its proportion or mean"),
    ("attributes.p", "historical.sigma", "a counts chart has only its proportion or mean"),
    ("attributes.c", "historical.sigma", "a counts chart has only its proportion or mean"),
    ("attributes.u", "historical.sigma", "a counts chart has only its proportion or mean"),
    ("rare-events.t", "p", "a T chart has a scale and a shape"),
    // One-sided tests use one limit, and a goal its own.
    ("stat.equivalence.", "hypothesis", "the limit the other side needs"),
    ("multivariate.cluster-", "similarity", "the partition is by the number of clusters"),
    ("gage.vda-5", "k", "only an expanded uncertainty has a k, 2 when none is given"),
    ("gage.vda-5", "kind", "only an expanded uncertainty has a k"),
    ("gage.vda-5", "components", "only an expanded uncertainty has a k"),
    ("gage.vda-5", "tolerance", "the limits give the tolerance"),
    ("box-cox", "lambda", "the lambda is worked out"),
    ("regression.optimizer", "upper", "a response to maximize has no upper limit"),
];

/// A result of the sweep: its command, where its settings differ from the example's, and them.
struct Case {
    id: String,
    path: String,
    entry: Value,
}

/// What the engine is asked, its command and its input, with the settings as read; or none when the settings are refused.
fn asked(id: &str, settings: &Value, worksheet: &Worksheet) -> Option<(Value, Value)> {
    let Reading::Settings(read) = read_settings(id, &from_serde(settings), worksheet) else { return None };
    let natural = |a: &str, b: &str| statlab_data::collate::natural_compare(a, b);
    let run = analysis_run(id, worksheet, &to_serde(&read), DEFAULT_REGIONAL, &natural).ok()?;
    Some((json!([run.command, run.input]), to_serde(run.source.get("settings")?)))
}

/// Whether two settings give the same result, though the engine is asked for something else: a choice
/// that only counts with another (the number of bins when their width is worked out).
fn same_result(before: &Option<Value>, after: &Option<Value>) -> bool {
    let run = |asked: &Option<Value>| statlab_engine::run(asked.as_ref()?[0].as_str()?, &asked.as_ref()?[1].to_string()).ok();
    run(before).is_some_and(|result| run(after) == Some(result))
}

/// Each command of a part: its results in Help › Examples, and the first of them with each of its
/// choices changed.
fn sweep(site: &Site, part: usize) -> Result<()> {
    let folder = crate::root().join(crate::build::DIST).join("examples/en");
    let mut files: Vec<_> = std::fs::read_dir(&folder)
        .map_err(|error| error.to_string())?
        .filter_map(|file| Some(file.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "statlab"))
        .collect();
    files.sort();
    let mut ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut failures = BTreeSet::new();
    for file in files {
        let text = std::fs::read_to_string(&file).map_err(|error| error.to_string())?;
        let project = statlab_data::files::project::parse_project(&text).map_err(|error| error.code().to_owned())?;
        let worksheet = project.content.worksheet;
        let Js::Array(output) = project.content.output else { continue };
        let mut cases = Vec::new();
        for entry in output.iter().map(to_serde).filter(|entry| entry["kind"] == "analysis") {
            let id = entry["analysis"].as_str().unwrap_or_default().to_owned();
            let next = ids.len();
            let first = !ids.contains_key(&id);
            let number = *ids.entry(id.clone()).or_insert(next);
            // The Assistant's questions set up a report card, so it has no dialog to edit.
            if number % PARTS != part || id.starts_with("assistant.") {
                continue;
            }
            let settings = entry["source"]["settings"].clone();
            if first {
                cases.extend(changed_cases(&id, &settings, &entry, &worksheet));
            }
            cases.push(Case { id, path: String::new(), entry });
        }
        let columns = to_serde(&js::parse(&serde_json::to_string(&worksheet).map_err(|error| error.to_string())?)?)["columns"].clone();
        for batch in cases.chunks(BATCH) {
            run_batch(site, columns.clone(), batch, &worksheet, &mut failures)?;
        }
    }
    let failures: Vec<String> = failures.into_iter().collect();
    assert!(failures.is_empty(), "{} settings a dialog does not give back:\n{}", failures.len(), failures.join("\n"));
    Ok(())
}

/// The names among these a value holds, wherever they are.
fn columns_in(value: &Value, names: &[String], out: &mut Vec<String>) {
    match value {
        Value::String(text) if names.contains(text) => out.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| columns_in(item, names, out)),
        Value::Object(fields) => fields.values().for_each(|item| columns_in(item, names, out)),
        _ => {}
    }
}

fn repeats(names: &[String]) -> usize {
    names.len() - names.iter().collect::<BTreeSet<_>>().len()
}

/// An example's result with each of its choices changed, where the rules still take the settings.
fn changed_cases(id: &str, settings: &Value, entry: &Value, worksheet: &Worksheet) -> Vec<Case> {
    let Some(shape) = shape_of(id) else { return Vec::new() };
    let numeric: Vec<String> = (0..worksheet.columns.len())
        .filter(|&index| worksheet.columns[index].kind == statlab_data::worksheet::ColumnType::Numeric)
        .map(|index| column_ref(worksheet, index))
        .collect();
    let mut seen = BTreeSet::from([settings.to_string()]);
    changes(&shape, settings, &numeric, "")
        .into_iter()
        .filter_map(|(path, changed)| {
            // One column in two places, which the dialogs do not offer, is no case.
            let (mut before, mut after) = (Vec::new(), Vec::new());
            columns_in(settings, &numeric, &mut before);
            columns_in(&changed, &numeric, &mut after);
            if repeats(&after) > repeats(&before) {
                return None;
            }
            let (_, changed) = asked(id, &changed, worksheet)?;
            if !seen.insert(changed.to_string()) {
                return None;
            }
            let mut entry = entry.clone();
            entry["source"]["settings"] = changed;
            Some(Case { id: id.to_owned(), path, entry })
        })
        .collect()
}

/// Open a project of these results, edit the settings of each and submit them as they come, then save
/// it and compare.
fn run_batch(site: &Site, columns: Value, batch: &[Case], worksheet: &Worksheet, failures: &mut BTreeSet<String>) -> Result<()> {
    let output: Vec<Value> = batch
        .iter()
        .enumerate()
        .map(|(i, case)| {
            let mut entry = case.entry.clone();
            entry["id"] = json!(format!("case-{i}"));
            // The result is not read here, and a small one draws sooner.
            entry["status"] = json!({ "state": "failed", "reason": "python", "message": "swept" });
            entry
        })
        .collect();
    let project = project_file(columns, json!(output), "", "Sweep")?;
    let mut page = site.open(us())?;
    page.find(None, "grid", Name::Is("Worksheet"))?;
    let file = page.file("sweep.statlab", project.as_bytes())?;
    page.menu(&["File", "Open project"])?;
    page.choose_files(&[file])?;
    page.wait_eq(json!(batch.len()), |page| page.eval("document.querySelectorAll('article[data-entry^=case-]').length"))?;
    // In the page: a click at a time, each once the page shows what it waits for.
    page.eval(
        "window.swept = null; (async () => {
           const until = async (ready) => { for (let i = 0; i < 400; i++) { const found = ready(); if (found) return found; await new Promise((next) => setTimeout(next, 5)) } return null };
           const out = [];
           for (const entry of document.querySelectorAll('article[data-entry^=case-]')) {
             const edit = await until(() => entry.querySelector('.code__edit'));
             if (!edit) { out.push('no Edit settings button'); continue }
             edit.click();
             const submit = await until(() => document.querySelector('dialog[open] button[type=submit], [role=dialog] button[type=submit]'));
             if (!submit) { out.push('no dialog'); continue }
             await new Promise((next) => setTimeout(next, 20));
             if (submit.disabled) {
               out.push('refused: ' + [...document.querySelectorAll('[role=dialog] .field--error .field__hint, dialog[open] .field--error .field__hint, .tool__notice')].map((e) => e.textContent).join(' | '));
               document.querySelector('.dialog__close')?.click();
             } else { submit.click(); out.push('') }
             const closed = await until(() => !document.querySelector('form.tool'));
             if (!closed) { out[out.length - 1] = 'the dialog stayed open: ' + (document.querySelector('.dialog [role=alert]')?.textContent ?? ''); document.querySelector('.dialog__close')?.click(); await until(() => !document.querySelector('form.tool')) }
           }
           window.swept = out;
         })().catch((error) => { window.swept = ['' + error] }); true",
    )?;
    let mut told = Value::Null;
    page.wait_until(Duration::from_secs(300), |page| {
        told = page.eval("window.swept")?;
        Ok(!told.is_null())
    })?;
    let idle =
        page.wait_until(Duration::from_secs(300), |page| Ok(page.eval("!document.querySelector('article[aria-busy=true]')")? == true))?;
    assert!(idle, "analyses still running");
    page.menu(&["File"])?;
    let save = page.find(None, "menuitem", Name::Is("Save project"))?;
    page.click(save)?;
    let (_, bytes) = page.download()?;
    let saved: Value = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    let entries = saved["output"].as_array().cloned().unwrap_or_default();
    for (i, case) in batch.iter().enumerate() {
        let told = told[i].as_str().unwrap_or("not reached");
        let place = if case.path.is_empty() { "as in the example".to_owned() } else { format!("with {} changed", case.path) };
        if !told.is_empty() {
            // A choice the rules take but the dialog does not (a group column of a hundred values).
            if told.starts_with("refused") && !case.path.is_empty() {
                if std::env::var_os("STATLAB_SWEEP_REFUSED").is_some() {
                    println!("{} {place}: {told}", case.id);
                }
                continue;
            }
            failures.insert(format!("{} {place}: {told}", case.id));
            continue;
        }
        let before = &case.entry["source"]["settings"];
        let after = entries
            .iter()
            .find(|entry| entry["id"] == json!(format!("case-{i}")))
            .map_or(Value::Null, |entry| entry["source"]["settings"].clone());
        // A choice the others leave without effect may be dropped: what counts is what the engine is asked.
        let (asked_before, asked_after) = (asked(&case.id, before, worksheet), asked(&case.id, &after, worksheet));
        let (asked_before, asked_after) = (asked_before.map(|(input, _)| input), asked_after.map(|(input, _)| input));
        if *before != after && (asked_after.is_none() || asked_before != asked_after) {
            let left_out = |(id, path, _): &(&str, &str, &str)| !case.path.is_empty() && case.id.contains(id) && case.path.ends_with(path);
            if LEFT_OUT.iter().any(left_out) && before["hypothesis"] == after["hypothesis"] {
                continue;
            }
            if !case.path.is_empty() && same_result(&asked_before, &asked_after) {
                continue;
            }
            failures.insert(format!("{} {place}:\n    {before}\n    {after}", case.id));
        }
    }
    page.no_errors()
}

// ---- What a person sees -----------------------------------------------------------------------

fn sheet() -> Value {
    json!([
        { "name": "Diameter", "type": "numeric", "values": [25.1, 24.9, 25.0, 25.2, 24.8, 25.3] },
        { "name": "Weight", "type": "numeric", "values": [5.0, 5.2, 4.9, 5.1, 5.3, 5.0] },
        { "name": "Line", "type": "text", "values": ["A", "B", "A", "B", "A", "B"] },
    ])
}

fn start(site: &Site) -> Result<Page> {
    let mut page = site.open(us().worksheet(sheet()))?;
    page.find(None, "grid", Name::Is("Worksheet"))?;
    wait_column(&mut page, 0, &["25.1"])?;
    Ok(page)
}

const ONE_T: &[&str] = &["Stat", "Basic Statistics", "1-sample t"];

/// Run a 1-sample t test of Weight against 5 at 90%.
fn run_one_t(page: &mut Page) -> Result<()> {
    let dialog = open_dialog(page, ONE_T, "1-sample t")?;
    let list = page.find(Some(dialog), "listbox", Name::Any)?;
    page.pick_options(list, &["C1 Diameter"], false)?;
    page.pick_options(list, &["C2 Weight"], true)?;
    type_into(page, dialog, "Hypothesized mean", "5")?;
    type_into(page, dialog, "Confidence level (%)", "90")?;
    press_button(page, Some(dialog), "OK")?;
    finished_entry(page)?;
    Ok(())
}

fn value_of(page: &mut Page, dialog: El, name: &str) -> Result<String> {
    let field = page.find(Some(dialog), "textbox", Name::Is(name))?;
    Ok(page.prop(field, "value")?.as_str().unwrap_or_default().to_owned())
}

fn picked(page: &mut Page, dialog: El) -> Result<Vec<String>> {
    let list = page.find(Some(dialog), "listbox", Name::Any)?;
    page.selected(list)
}

fn last_settings(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    run_one_t(&mut page)?;
    let dialog = open_dialog(&mut page, ONE_T, "1-sample t")?;
    assert_eq!(picked(&mut page, dialog)?, ["C2 Weight"]);
    assert_eq!(value_of(&mut page, dialog, "Hypothesized mean")?, "5");
    assert_eq!(value_of(&mut page, dialog, "Confidence level (%)")?, "90");
    press_button(&mut page, Some(dialog), "Reset")?;
    let dialog = page.find(None, "dialog", Name::Is("1-sample t"))?;
    page.wait_eq(String::new(), |page| value_of(page, dialog, "Hypothesized mean"))?;
    assert_eq!(value_of(&mut page, dialog, "Confidence level (%)")?, "95");
    assert!(page.query(Some(dialog), "button", Name::Is("Reset"))?.is_none());
    press_button(&mut page, Some(dialog), "Cancel")?;
    // Reset forgot them for good.
    let dialog = open_dialog(&mut page, ONE_T, "1-sample t")?;
    assert_eq!(value_of(&mut page, dialog, "Confidence level (%)")?, "95");
    page.no_errors()
}

fn column_changed(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    run_one_t(&mut page)?;
    let dialog = open_dialog(&mut page, &["Data", "Change data type"], "Change data type")?;
    let column = page.find(Some(dialog), "combobox", Name::Is("Column"))?;
    page.select(column, "1")?;
    let to = page.find(Some(dialog), "combobox", Name::Is("Change to"))?;
    page.select(to, "text")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let dialog = open_dialog(&mut page, ONE_T, "1-sample t")?;
    assert_eq!(value_of(&mut page, dialog, "Confidence level (%)")?, "95");
    assert_eq!(picked(&mut page, dialog)?, ["C1 Diameter"]);
    page.no_errors()
}

fn data_dialogs(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    let dialog = open_dialog(&mut page, &["Calc", "Calculator"], "Calculator")?;
    let formula = page.find(Some(dialog), "textbox", Name::Is("Formula"))?;
    page.fill(formula, "'Weight' * 2")?;
    type_into(&mut page, dialog, "Name of the new column (optional)", "Double")?;
    press_button(&mut page, Some(dialog), "OK")?;
    wait_column(&mut page, 3, &["10", "10.4"])?;
    let dialog = open_dialog(&mut page, &["Calc", "Calculator"], "Calculator")?;
    assert_eq!(value_of(&mut page, dialog, "Formula")?, "'Weight' * 2");
    assert_eq!(value_of(&mut page, dialog, "Name of the new column (optional)")?, "Double");
    press_button(&mut page, Some(dialog), "Cancel")?;
    let dialog = open_dialog(&mut page, &["Data", "Sort"], "Sort")?;
    let by = page.find(Some(dialog), "combobox", Name::Is("Sort by"))?;
    page.select(by, "1")?;
    press_button(&mut page, Some(dialog), "OK")?;
    page.wait_eq(vec!["4.9".to_owned()], |page| column(page, 1, 1))?;
    let dialog = open_dialog(&mut page, &["Data", "Sort"], "Sort")?;
    let by = page.find(Some(dialog), "combobox", Name::Is("Sort by"))?;
    assert_eq!(page.selected(by)?, ["C2 Weight"]);
    page.no_errors()
}

/// The button that edits the last result.
fn press_edit(page: &mut Page) -> Result<El> {
    let entry = finished_entry(page)?;
    press_button(page, Some(entry), "Edit settings…")?;
    page.find(None, "dialog", Name::Is("1-sample t"))
}

fn edits_in_place(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    run_one_t(&mut page)?;
    let dialog = press_edit(&mut page)?;
    assert_eq!(value_of(&mut page, dialog, "Hypothesized mean")?, "5");
    type_into(&mut page, dialog, "Hypothesized mean", "4.5")?;
    press_button(&mut page, Some(dialog), "Update result")?;
    let log = output(&mut page)?;
    page.wait_for("the new result", |page| Ok(page.text(log)?.contains("4.5")))?;
    finished_entry(&mut page)?;
    assert_eq!(entries(&mut page)?.len(), 1);
    assert_eq!(requests(&mut page)?.len(), 2);
    let pane = page.css_one(None, ".output__undo")?.ok_or("no Undo")?;
    page.wait_for("Undo", |page| Ok(page.text(pane)?.contains("updated with its new settings")))?;
    press_button(&mut page, Some(pane), "Undo")?;
    page.wait_for("the old result", |page| Ok(!page.text(log)?.contains("4.5")))?;
    let dialog = press_edit(&mut page)?;
    assert_eq!(value_of(&mut page, dialog, "Hypothesized mean")?, "5");
    page.no_errors()
}

fn adds_new(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    run_one_t(&mut page)?;
    let dialog = press_edit(&mut page)?;
    type_into(&mut page, dialog, "Hypothesized mean", "4.5")?;
    press_button(&mut page, Some(dialog), "Add as new result")?;
    page.wait_eq(2, |page| Ok(entries(page)?.len()))?;
    finished_entry(&mut page)?;
    page.no_errors()
}

fn edit_without_column(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    run_one_t(&mut page)?;
    // The column takes another name, so the result no longer finds the one it read.
    let first = super::cell_el(&mut page, 0, 1)?;
    page.click(first)?;
    page.press("ArrowUp")?;
    page.type_text("Mass\n")?;
    page.wait_eq("Mass".to_owned(), |page| header(page, -1, 1))?;
    let dialog = press_edit(&mut page)?;
    page.wait_for("the notice", |page| Ok(page.text(dialog)?.contains("columns the worksheet no longer has (“Weight”)")))?;
    assert_eq!(value_of(&mut page, dialog, "Confidence level (%)")?, "95");
    assert!(page.query(Some(dialog), "button", Name::Is("Reset"))?.is_none());
    page.no_errors()
}
