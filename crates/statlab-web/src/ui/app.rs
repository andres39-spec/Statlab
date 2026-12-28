//! The app (R10), a translation of v1's `src/app/App.tsx` with the state its hooks kept:
//! `useWorksheet` (the worksheet with undo, autosaved), `useOutput` (the Output pane's log, the
//! project's details and report settings, autosaved), `useAuthor` and `useFollowData`. The parts
//! it lays out are the app bar and status bar (`mod.rs`), the Output pane (`output.rs`), the
//! worksheet (`grid.rs`, inside `worksheet_pane`), the super calculator (`super_calc.rs`) and the
//! dialogs; the files are `project.rs`, live results `live.rs`.

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use js_sys::Function;
use leptos::html;
use leptos::prelude::*;
use statlab_data::entries::{read_entries, read_info, save_entries};
use statlab_data::format::column_label;
use statlab_data::history::History;
use statlab_data::json::{self, Js};
use statlab_data::operations::{delete_columns, delete_rows, insert_columns, insert_rows};
use statlab_data::plant_floor::checked_station;
use statlab_data::regional::Regional;
use statlab_data::report_settings::read_report_settings;
use statlab_data::storage::{deserialize, serialize};
use statlab_data::worksheet::{Column, EditResult, Range, Worksheet, row_count, used_column_count};
use statlab_data::workspace::read_workspace;
use statlab_report::examples::menus::{MENUS, MenuEntry, Title, command_title, result_title};
use statlab_report::i18n::{Lang, Localized, plural, strings as ui, translate};
use statlab_report::scripts::analyses::AnalysisRun;
use wasm_bindgen::prelude::*;

use super::engine::Engine;
use super::live::Freshness;
use super::remember::Remembered;
use super::tools::LogText;
use super::{Shell, code, get, object};
use crate::preferences::{self, Preferences};
use crate::session_history::{Done, SessionHistory, Undone};
use statlab_data::data_steps::{ChangeProblem, Orders, change, data_step};
use statlab_report::scripts::data_log::data_log;
use statlab_report::scripts::distribution_id::{stored_columns, with_stored};

const SAVE_DELAY_MS: u64 = 300;
pub(crate) const AUTHOR_STORAGE_KEY: &str = "statlab.author";
pub(crate) const MAX_AUTHOR: usize = 80;
const FOLLOW_STORAGE_KEY: &str = "statlab.followData";

pub(crate) fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

/// The undo shortcut, for help texts (v1's `undoKeys`).
pub(crate) fn undo_keys(mac: bool) -> &'static str {
    if mac { "⌘Z" } else { "Ctrl+Z" }
}

/// Now, as `new Date().toISOString()`.
pub(crate) fn now_iso() -> String {
    js_sys::Date::new_0().to_iso_string().as_string().unwrap_or_default()
}

/// `newEntryId`: unique across computers, so merged and shared logs never collide.
fn new_entry_id() -> String {
    let crypto = get(&js_sys::global(), "crypto");
    let uuid = get(&crypto, "randomUUID")
        .dyn_into::<Function>()
        .ok()
        .and_then(|random| random.call0(&crypto).ok())
        .and_then(|uuid| uuid.as_string());
    let random = uuid.unwrap_or_else(|| {
        let now = js_sys::Number::from(js_sys::Date::now()).to_string_with_radix(36).map(String::from).unwrap_or_default();
        let random = js_sys::Number::from(js_sys::Math::random()).to_string_with_radix(36).map(String::from).unwrap_or_default();
        format!("{now}-{}", random.get(2..).unwrap_or_default())
    });
    format!("e-{random}")
}

pub(crate) fn text(value: impl Into<String>) -> Js {
    Js::String(value.into())
}

pub(crate) fn fields(pairs: Vec<(&str, Js)>) -> Js {
    Js::Object(pairs.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

pub(crate) fn localized(words: &Localized) -> Js {
    fields(vec![("en", text(words.en)), ("es", text(words.es))])
}

fn done(command: Option<&str>, said: [String; 2], step: Option<Js>) -> Done {
    Done { command: command.map(str::to_owned), said, step, changes: false, undone: Undone::No, entry: None }
}

pub(crate) fn title_of(title: &Title) -> Js {
    fields(vec![("en", text(&title.en)), ("es", text(&title.es))])
}

pub(crate) fn vars_of(vars: &[(&str, String)]) -> Js {
    fields(vars.iter().map(|(name, value)| (*name, text(value))).collect())
}

impl Default for Output {
    fn default() -> Output {
        Output {
            entries: Vec::new(),
            info: Arc::new(fields(Vec::new())),
            report: Arc::new(Js::Null),
            workspace: Arc::new(Js::Null),
            plant_floor: Arc::new(Js::Null),
            revision: 0,
            removed: Vec::new(),
            edited: Vec::new(),
        }
    }
}

/// `isSaved`: what a project keeps, as opposed to messages about this session's files.
fn is_saved(entry: &Js) -> bool {
    let kind = json::text(entry.get("kind"));
    kind != Some("planned") && !(kind == Some("message") && statlab_data::entries::is_truthy(entry.get("transient")))
}

/// A worksheet as undo keeps it: its columns shared with the states before and after it, as v1's
/// operations keep the columns they leave as they were, so a hundred steps of a large worksheet
/// do not hold a hundred copies of it.
#[derive(Clone, Debug)]
struct Snapshot(Vec<Arc<Column>>);

impl PartialEq for Snapshot {
    fn eq(&self, other: &Snapshot) -> bool {
        self.0.len() == other.0.len() && self.0.iter().zip(&other.0).all(|(a, b)| Arc::ptr_eq(a, b))
    }
}

impl Snapshot {
    /// `worksheet`'s columns, each the one `before` already holds when it is the same.
    fn of(worksheet: &Worksheet, before: &Snapshot) -> Snapshot {
        Snapshot(
            worksheet
                .columns
                .iter()
                .enumerate()
                .map(|(index, column)| {
                    let same = |kept: &&Arc<Column>| kept.values.len() == column.values.len() && ***kept == *column;
                    before
                        .0
                        .get(index)
                        .filter(same)
                        .or_else(|| before.0.iter().find(same))
                        .cloned()
                        .unwrap_or_else(|| Arc::new(column.clone()))
                })
                .collect(),
        )
    }

    fn worksheet(&self) -> Worksheet {
        Worksheet { columns: self.0.iter().map(|column| (**column).clone()).collect() }
    }
}

/// The Output pane's log, the project's details and its report settings (v1's `OutputState`).
#[derive(Clone, Debug)]
pub(crate) struct Output {
    pub entries: Vec<Arc<Js>>,
    pub info: Arc<Js>,
    pub report: Arc<Js>,
    /// The project workspace (P4): its roadmap, phases, tools and attached results; `null` for none.
    pub workspace: Arc<Js>,
    /// The plant-floor station (P10, statlab-data's `plant_floor`); `null` for none.
    pub plant_floor: Arc<Js>,
    /// Counts changes to what the project saves, to tell whether there are unsaved changes.
    pub revision: u64,
    /// The entries last removed and where they were, for Undo.
    pub removed: Vec<(Arc<Js>, usize)>,
    /// The result last changed by Edit settings, as it was, for Undo.
    pub edited: Vec<Arc<Js>>,
}

/// The project's title and description, as `ProjectInfo`.
pub(crate) fn info_text(info: &Js, key: &str) -> String {
    json::text(info.get(key)).unwrap_or_default().to_owned()
}

/// Where something is kept between visits (v1's `RecordStore`): an object with `load()`, `save(value)`
/// and, optionally, `flush(value)`, in v1's shapes.
pub(crate) struct Store(JsValue);

impl Store {
    async fn load(&self) -> Option<JsValue> {
        let load = get(&self.0, "load").dyn_into::<Function>().ok()?;
        let promise = load.call0(&self.0).ok()?.dyn_into::<js_sys::Promise>().ok()?;
        let value = wasm_bindgen_futures::JsFuture::from(promise).await.ok()?;
        (!value.is_null() && !value.is_undefined()).then_some(value)
    }

    fn save(&self, value: &JsValue) {
        if let Ok(save) = get(&self.0, "save").dyn_into::<Function>() {
            _ = save.call1(&self.0, value);
        }
    }

    fn flush(&self, value: &JsValue) {
        match get(&self.0, "flush").dyn_into::<Function>() {
            Ok(flush) => _ = flush.call1(&self.0, value),
            Err(_) => self.save(value),
        }
    }
}

/// A Rust value as the JavaScript `JSON.parse` would give for its JSON.
fn to_js(text: &str) -> JsValue {
    js_sys::JSON::parse(text).unwrap_or(JsValue::NULL)
}

fn js_text(value: &JsValue) -> Option<String> {
    js_sys::JSON::stringify(value).ok()?.as_string()
}

fn worksheet_js(worksheet: &Worksheet) -> JsValue {
    to_js(&serde_json::to_string(&serialize(worksheet)).unwrap_or_default())
}

fn worksheet_from_js(value: &JsValue) -> Option<Worksheet> {
    deserialize(&serde_json::from_str(&js_text(value)?).ok()?)
}

/// A stored session: the details, the entries, the report settings, the workspace and the
/// plant-floor station.
type StoredSession = (Js, Vec<Js>, Js, Js, Js);

/// `readSession`: a stored session, or none.
fn session_from_js(value: &JsValue) -> Option<StoredSession> {
    let data = json::parse(&js_text(value)?).ok()?;
    if !json::is_record(Some(&data)) {
        return None;
    }
    Some((
        read_info(data.get("info")),
        read_entries(data.get("output")).0,
        read_report_settings(data.get("report")),
        read_workspace(data.get("workspace")),
        checked_station(data.get("plantFloor")).0,
    ))
}

/// A session as autosave writes it.
fn session_fields(info: Js, output: Vec<Js>, report: Js, workspace: Js, plant_floor: Js) -> Js {
    fields(vec![("info", info), ("output", Js::Array(output)), ("report", report), ("workspace", workspace), ("plantFloor", plant_floor)])
}

/// What the app was started with, besides its state.
pub(crate) struct Env {
    pub shell: Rc<RefCell<Shell>>,
    pub engine: Engine,
    store: Store,
    session: Store,
    /// The guide's JSON in each language (`en`, `es`).
    pub guides: JsValue,
    /// The Learn articles by tool and language (`virtual:learn-links`), their formulas' sections
    /// (`virtual:learn-formulas`) and summaries (`virtual:learn-summaries`).
    learn: JsValue,
    formulas: JsValue,
    pub summaries: JsValue,
    pub commit: String,
    /// The engine's own Rust for Show code (`revision`, `commands` and `files`).
    pub rust_source: JsValue,
    pub updates: JsValue,
    /// The open dialogs by kind, and the timers and listeners that save.
    dialogs: Vec<(&'static str, Box<dyn Any>)>,
    saving: Vec<Box<dyn Any>>,
}

/// The open project file (v1's `Project`).
#[derive(Clone)]
pub(crate) struct Project {
    pub name: String,
    /// Where Save writes without asking, when the browser allows it.
    pub handle: JsValue,
    /// The worksheet and output revision as last saved or opened.
    pub saved: (Arc<Worksheet>, u64),
}

/// The app's state, shared by its parts.
#[derive(Clone, Copy)]
pub(crate) struct App {
    pub lang: RwSignal<Lang>,
    pub mac: bool,
    pub regional: RwSignal<Regional>,
    /// The worksheet as it is now.
    pub sheet: RwSignal<Arc<Worksheet>>,
    history: StoredValue<History<Snapshot>>,
    /// Whether the user has changed the worksheet or the output yet: a stored one loads only before.
    sheet_touched: StoredValue<bool>,
    output_touched: StoredValue<bool>,
    pub output: RwSignal<Output>,
    pub author: RwSignal<String>,
    pub follow: RwSignal<bool>,
    pub freshness: RwSignal<HashMap<String, Freshness>>,
    /// The worksheet selection, which tools start from and row and column commands act on.
    pub selection: StoredValue<Range>,
    pub project: RwSignal<Option<Project>, LocalStorage>,
    /// Whether the super calculator is open; the count brings focus back to it when asked again.
    pub pad: RwSignal<(bool, u32)>,
    /// Help › Simulators' panel, likewise; it and the calculator take the same place.
    pub sim: RwSignal<(bool, u32)>,
    /// Whether the project workspace's pane is open (P4).
    pub ws_open: RwSignal<bool>,
    /// The phase the workspace's pane shows, when not the current one.
    pub ws_phase: RwSignal<Option<String>>,
    /// A tool removed from the workspace's pane, and where it was, while Undo can put it back; cleared
    /// whenever the workspace is replaced, so Undo never brings one project's tool into another. A
    /// tool added meanwhile may take its id, so Undo gives it a new one then (`workspace::restore_tool`).
    pub ws_removed: RwSignal<Option<(Js, usize)>>,
    /// An analysis started from a phase's suggestions, and that phase: the result it runs is
    /// attached there rather than to the current phase. Any other command clears it.
    pub ws_attach: StoredValue<Option<(String, String)>>,
    /// Bumped to show the Output pane from its first entry.
    pub from_top: RwSignal<u32>,
    /// The rows selected in the graphs (P10).
    pub brush: super::brush::Brushing,
    /// What the worksheet's header says about the last edit (a conversion, a duplicate name).
    pub notice: RwSignal<String>,
    /// The user's preferences (P10), kept in this browser.
    pub preferences: RwSignal<Preferences>,
    /// The last settings of each command in this project's session, for the dialogs that remember.
    pub remembered: StoredValue<HashMap<&'static str, Remembered>>,
    /// What was run since the project was opened, for File › Command history.
    pub ran: StoredValue<SessionHistory>,
    /// The command whose change to the worksheet comes next, for the history.
    running: StoredValue<Option<Done>>,
    pub env: StoredValue<Env, LocalStorage>,
}

impl App {
    pub fn t(self, words: Localized) -> impl Fn() -> &'static str + Copy + Send + Sync + 'static {
        let lang = self.lang;
        move || words.get(lang.get())
    }

    pub fn say(self, words: &Localized, vars: &[(&str, &str)]) -> String {
        translate(words, self.lang.get_untracked(), vars)
    }

    /// `new Intl.NumberFormat(lang).format(n)`.
    pub fn count(self, n: f64) -> String {
        super::tools::count_in(n, self.lang.get_untracked())
    }

    pub fn worksheet(self) -> Arc<Worksheet> {
        self.sheet.get_untracked()
    }

    // ---- The worksheet (useWorksheet) ------------------------------------------------

    fn set_history(self, history: History<Snapshot>) {
        // v1's undo gave back the very worksheet object it had saved, so undoing to the saved state left
        // the project unchanged; here a step is rebuilt from its columns, so the saved worksheet is reused
        // when the one restored equals it, and the project reads as saved again.
        let worksheet = history.present.worksheet();
        let saved = self.project.with_untracked(|project| project.as_ref().map(|project| project.saved.0.clone()));
        let present = saved.filter(|saved| **saved == worksheet).unwrap_or_else(|| Arc::new(worksheet));
        self.history.set_value(history);
        self.sheet.set(present);
    }

    /// Change the worksheet as one undo step; what the change says back (conversions, an error).
    pub fn edit(self, change: impl FnOnce(&Worksheet) -> EditResult) -> EditResult {
        let current = self.worksheet();
        let result = change(&current);
        let running = self.running.try_update_value(Option::take).flatten();
        if result.worksheet == *current {
            if let Some(done) = running {
                self.ran.update_value(|ran| ran.push(done));
            }
        } else {
            let done = running.unwrap_or_else(|| done(None, [String::new(), String::new()], None));
            self.ran.update_value(|ran| ran.push(Done { changes: true, ..done }));
            self.sheet_touched.set_value(true);
            let history = self.history.with_value(|history| {
                let next = Snapshot::of(&result.worksheet, &history.present);
                history.clone().push(next)
            });
            self.history.set_value(history);
            self.sheet.set(Arc::new(result.worksheet.clone()));
            self.schedule_save();
        }
        result
    }

    /// Replace the worksheet as one undo step.
    pub fn replace_worksheet(self, worksheet: Worksheet) {
        self.edit(|_| EditResult { worksheet, conversions: vec![], error: None });
    }

    pub fn undo(self) {
        // Nothing to undo changes nothing: saving here would write the empty worksheet over the stored one
        // when Ctrl+Z comes before it has loaded.
        if !self.history.with_value(History::can_undo) {
            return;
        }
        self.sheet_touched.set_value(true);
        self.ran.update_value(SessionHistory::undo);
        let history = self.history.with_value(|history| history.clone().undo());
        self.set_history(history);
        self.schedule_save();
    }

    pub fn redo(self) {
        // Nothing to redo changes nothing: saving here would write the empty worksheet over the stored one
        // when Ctrl+Y comes before it has loaded.
        if !self.history.with_value(History::can_redo) {
            return;
        }
        self.sheet_touched.set_value(true);
        self.ran.update_value(SessionHistory::redo);
        let history = self.history.with_value(|history| history.clone().redo());
        self.set_history(history);
        self.schedule_save();
    }

    // ---- The output (useOutput) -------------------------------------------------------

    fn set_output(self, saved: bool, change: impl FnOnce(&mut Output)) {
        self.output.update(|output| {
            change(output);
            if saved {
                output.revision += 1;
            }
        });
        if saved {
            self.output_touched.set_value(true);
            self.schedule_save();
        }
    }

    /// Add an entry at the end, stamped with its id and time and signed by the author when the
    /// project keeps it; its id.
    pub fn log(self, mut pairs: Vec<(&str, Js)>) -> String {
        let id = new_entry_id();
        pairs.push(("id", text(&id)));
        pairs.push(("createdAt", text(now_iso())));
        let mut entry = fields(pairs);
        let saved = is_saved(&entry);
        let name = self.author.get_untracked().trim().to_owned();
        if saved
            && !name.is_empty()
            && let Js::Object(entry_fields) = &mut entry
        {
            entry_fields.push(("author".to_owned(), text(name)));
        }
        self.set_output(saved, |output| output.entries.push(Arc::new(entry)));
        id
    }

    /// Log a message: `transient` ones are about this session only, so a project does not keep them.
    pub fn message(self, title: Js, words: &Localized, vars: &[(&str, String)], tone: &str, transient: bool) {
        let mut pairs = vec![("kind", text("message")), ("title", title), ("text", localized(words))];
        if !vars.is_empty() {
            pairs.push(("vars", vars_of(vars)));
        }
        pairs.push(("tone", text(tone)));
        if transient {
            pairs.push(("transient", Js::Bool(true)));
        }
        self.log(pairs);
    }

    /// A Data or Calc command's line in the log.
    pub fn log_text(self, id: &str, log: &LogText) {
        let mut pairs = vec![("kind", text("message")), ("title", title_of(&command_title(id)))];
        match log {
            LogText::Text(words, vars) => {
                pairs.push(("text", localized(words)));
                pairs.push(("vars", vars_of(vars)));
            }
            LogText::Filled(en, es) => pairs.push(("text", fields(vec![("en", text(en)), ("es", text(es))]))),
        }
        pairs.push(("tone", text("info")));
        self.log(pairs);
    }

    /// Change one entry, such as an analysis getting its result or a note being edited.
    pub fn update(self, id: &str, change: impl FnOnce(&Js) -> Js) {
        let Some(index) =
            self.output.with_untracked(|output| output.entries.iter().position(|entry| json::text(entry.get("id")) == Some(id)))
        else {
            // Removed while it ran: change the copy Undo would put back, so a result removed and
            // restored is not left "Calculating…" for ever (M4 review).
            self.output.update_untracked(|output| {
                if let Some((entry, _)) = output.removed.iter_mut().find(|(entry, _)| json::text(entry.get("id")) == Some(id)) {
                    *entry = Arc::new(change(entry));
                }
            });
            return;
        };
        let (saved, next) = self.output.with_untracked(|output| {
            let entry = &output.entries[index];
            (is_saved(entry), change(entry))
        });
        self.set_output(saved, |output| output.entries[index] = Arc::new(next));
    }

    fn remove_where(self, test: impl Fn(&Js) -> bool) {
        let removed: Vec<(Arc<Js>, usize)> = self.output.with_untracked(|output| {
            output.entries.iter().enumerate().filter(|(_, entry)| test(entry)).map(|(index, entry)| (Arc::clone(entry), index)).collect()
        });
        if removed.is_empty() {
            return;
        }
        let saved = removed.iter().any(|(entry, _)| is_saved(entry));
        self.set_output(saved, |output| {
            output.entries.retain(|entry| !test(entry));
            output.removed = removed;
            output.edited.clear();
        });
    }

    pub fn remove(self, id: &str) {
        self.remove_where(|entry| json::text(entry.get("id")) == Some(id));
    }

    pub fn clear(self) {
        self.remove_where(|_| true);
    }

    pub fn undo_remove(self) {
        if self.output.with_untracked(|output| output.removed.is_empty()) {
            return;
        }
        self.set_output(true, |output| {
            for (entry, index) in std::mem::take(&mut output.removed) {
                let at = index.min(output.entries.len());
                output.entries.insert(at, entry);
            }
        });
    }

    pub fn dismiss_removed(self) {
        self.set_output(false, |output| {
            output.removed.clear();
            output.edited.clear();
        });
    }

    /// Keep a result, and the report card beside it, as they are before Edit settings changes them,
    /// for Undo.
    pub fn keep_for_undo(self, ids: &[&str]) {
        self.set_output(false, |output| {
            let kept = |entry: &&Arc<Js>| json::text(entry.get("id")).is_some_and(|id| ids.contains(&id));
            output.edited = output.entries.iter().filter(kept).cloned().collect();
            output.removed.clear();
        });
    }

    /// Put back the result Edit settings last changed, as it was.
    pub fn undo_edit(self) {
        let before = self.output.with_untracked(|output| output.edited.clone());
        if before.is_empty() {
            return;
        }
        for entry in &before {
            self.ran.update_value(|ran| ran.put_back(json::text(entry.get("id")).unwrap_or_default()));
        }
        self.set_output(true, |output| {
            output.edited.clear();
            for before in before {
                let id = json::text(before.get("id"));
                if let Some(entry) = output.entries.iter_mut().find(|entry| json::text(entry.get("id")) == id) {
                    *entry = before.clone();
                }
            }
        });
    }

    pub fn set_info(self, title: String, description: String) {
        self.set_output(true, |output| output.info = Arc::new(fields(vec![("title", text(title)), ("description", text(description))])));
    }

    pub fn set_report(self, report: Js) {
        self.set_output(true, |output| output.report = Arc::new(report));
    }

    /// The project workspace, `null` when the project has none.
    pub fn workspace(self) -> Arc<Js> {
        self.output.with_untracked(|output| Arc::clone(&output.workspace))
    }

    /// Replace the project workspace (an edit to it is a change the project saves).
    pub fn set_workspace(self, workspace: Js) {
        self.set_output(true, |output| output.workspace = Arc::new(workspace));
    }

    /// The plant-floor station, `null` when the project has none.
    pub fn plant_floor(self) -> Arc<Js> {
        self.output.with_untracked(|output| Arc::clone(&output.plant_floor))
    }

    /// Replace the plant-floor station. Whether its screen is open is remembered for a reload but is
    /// no change to the project (`saved` false).
    pub fn set_plant_floor(self, station: Js, saved: bool) {
        self.output.update(|output| {
            output.plant_floor = Arc::new(station);
            output.revision += u64::from(saved);
        });
        self.output_touched.set_value(true);
        self.schedule_save();
    }

    /// Start over with another project's output, workspace and station; the new revision.
    pub fn replace_output(self, info: Js, entries: Vec<Js>, report: Js, workspace: Js, plant_floor: Js) -> u64 {
        self.set_output(true, |output| {
            output.entries = entries.into_iter().map(Arc::new).collect();
            output.info = Arc::new(info);
            output.report = Arc::new(report);
            output.workspace = Arc::new(workspace);
            output.plant_floor = Arc::new(plant_floor);
            output.removed.clear();
            output.edited.clear();
        });
        // A new project's dialogs start afresh.
        self.remembered.update_value(HashMap::clear);
        self.ran.update_value(SessionHistory::clear);
        self.show_workspace();
        self.output.with_untracked(|output| output.revision)
    }

    /// Open the workspace's pane at the current phase when the project has a workspace, and close
    /// it when it has none.
    pub fn show_workspace(self) {
        let Some(has) = self.output.try_with_untracked(|output| !statlab_data::workspace::is_empty(&output.workspace)) else { return };
        self.ws_phase.set(None);
        self.ws_removed.set(None);
        self.ws_open.set(has);
    }

    /// What the project saves now: its details, its entries and its report settings.
    pub fn session(self) -> (Js, Vec<Js>, Js) {
        self.output.with_untracked(|output| {
            let entries: Vec<Js> = output.entries.iter().map(|entry| (**entry).clone()).collect();
            ((*output.info).clone(), save_entries(&entries), (*output.report).clone())
        })
    }

    pub fn revision(self) -> u64 {
        self.output.with_untracked(|output| output.revision)
    }

    // ---- Autosave -------------------------------------------------------------------------

    /// Save after a short pause, and right away when the page is hidden or closed.
    fn schedule_save(self) {
        let sheet_touched = self.sheet_touched.get_value();
        let output_touched = self.output_touched.get_value();
        let save = move |flush: bool| {
            self.env.with_value(|env| {
                if sheet_touched {
                    let value = worksheet_js(&self.worksheet());
                    if flush { env.store.flush(&value) } else { env.store.save(&value) }
                }
                if output_touched {
                    let (info, output, report) = self.session();
                    let (workspace, plant_floor) = ((*self.workspace()).clone(), (*self.plant_floor()).clone());
                    let session = session_fields(info, output, report, workspace, plant_floor);
                    let value = to_js(&json::stringify(&session));
                    if flush { env.session.flush(&value) } else { env.session.save(&value) }
                }
            });
        };
        // The timer and listeners of the last change go; these take their place.
        let timer = set_timeout_with_handle(move || save(false), std::time::Duration::from_millis(SAVE_DELAY_MS)).ok();
        let flush = Closure::<dyn Fn()>::new(move || {
            if document().visibility_state() == web_sys::VisibilityState::Hidden {
                save(true);
            }
        });
        let hide = Closure::<dyn Fn()>::new(move || save(true));
        _ = document().add_event_listener_with_callback("visibilitychange", flush.as_ref().unchecked_ref());
        _ = window().add_event_listener_with_callback("pagehide", hide.as_ref().unchecked_ref());
        struct Saving(Option<TimeoutHandle>, Closure<dyn Fn()>, Closure<dyn Fn()>);
        impl Drop for Saving {
            fn drop(&mut self) {
                if let Some(timer) = self.0.take() {
                    timer.clear();
                }
                _ = document().remove_event_listener_with_callback("visibilitychange", self.1.as_ref().unchecked_ref());
                _ = window().remove_event_listener_with_callback("pagehide", self.2.as_ref().unchecked_ref());
            }
        }
        let saving: Box<dyn Any> = Box::new(Saving(timer, flush, hide));
        let previous = self.env.try_update_value(|env| std::mem::replace(&mut env.saving, vec![saving]));
        drop(previous);
    }

    // ---- Author and follow ------------------------------------------------------------------

    pub fn set_author(self, name: &str) {
        let clean: String = name.trim().chars().take(MAX_AUTHOR).collect();
        if let Some(storage) = storage() {
            _ = if clean.is_empty() { storage.remove_item(AUTHOR_STORAGE_KEY) } else { storage.set_item(AUTHOR_STORAGE_KEY, &clean) };
        }
        self.author.set(clean);
    }

    pub fn set_follow(self, on: bool) {
        if let Some(storage) = storage() {
            _ = if on { storage.remove_item(FOLLOW_STORAGE_KEY) } else { storage.set_item(FOLLOW_STORAGE_KEY, "off") };
        }
        self.follow.set(on);
    }

    // ---- Links and dialogs --------------------------------------------------------------------

    /// The Learn article about a tool, in this language or else English: its address and title.
    pub fn learn_link(self, tool: &str, lang: Lang) -> Option<(String, String)> {
        self.env.with_value(|env| {
            let for_tool = get(&env.learn, tool);
            let link = Some(get(&for_tool, code(lang))).filter(|link| link.is_object()).unwrap_or_else(|| get(&for_tool, "en"));
            Some((get(&link, "path").as_string()?, get(&link, "title").as_string().unwrap_or_default()))
        })
    }

    /// The section of the formulas page about a tool.
    pub fn formula_link(self, tool: &str, lang: Lang) -> Option<String> {
        self.env.with_value(|env| {
            let for_tool = get(&env.formulas, tool);
            get(&for_tool, code(lang)).as_string().or_else(|| get(&for_tool, "en").as_string())
        })
    }

    /// Show a dialog of this kind, closing the one of the same kind that was open.
    pub fn show(self, kind: &'static str, dialog: Box<dyn Any>) {
        let previous = self.env.try_update_value(|env| {
            let previous = env.dialogs.iter().position(|(each, _)| *each == kind).map(|index| env.dialogs.remove(index).1);
            env.dialogs.push((kind, dialog));
            previous
        });
        close_later(previous.flatten());
    }

    /// Close the dialog of this kind. It goes once the event that closes it is handled, since that
    /// may run inside the dialog itself.
    pub fn close(self, kind: &'static str) {
        if kind == "tool" {
            // An analysis's dialog closed: a suggestion's phase no longer waits for its result.
            self.ws_attach.set_value(None);
        }
        let previous = self
            .env
            .try_update_value(|env| env.dialogs.iter().position(|(each, _)| *each == kind).map(|index| env.dialogs.remove(index).1));
        close_later(previous.flatten());
    }

    /// An owner for a dialog or panel: under the app's, so that whatever owner was current when the
    /// user asked for it (the menu that just closed, say) does not take its state with it.
    pub fn new_owner(self) -> Owner {
        self.with_shell(|shell| shell.owner.clone()).with(Owner::new)
    }

    pub fn with_shell<T>(self, use_shell: impl FnOnce(&mut Shell) -> T) -> T {
        let shell = self.env.with_value(|env| Rc::clone(&env.shell));
        let mut shell = shell.borrow_mut();
        use_shell(&mut shell)
    }

    // ---- Commands ---------------------------------------------------------------------------

    /// Apply a Data or Calc change as one undo step, and say what it did in the Output pane.
    pub fn apply_change(self, id: &str, change: impl FnOnce(&Worksheet) -> Worksheet, log: &LogText) {
        self.announce(id, log.said(), None);
        self.edit(|worksheet| EditResult { worksheet: change(worksheet), conversions: vec![], error: None });
        self.log_text(id, log);
    }

    /// The next change to the worksheet comes from this command, for the history.
    pub fn announce(self, id: &str, said: [String; 2], step: Option<Js>) {
        self.running.set_value(Some(done(Some(id), said, step)));
    }

    /// Run a Data or Calc command on the worksheet as it is now, as one undo step, with its settings
    /// by position (`statlab_data::data_steps`), and say what it did; or why it could not.
    pub fn run_step(self, id: &str, settings: &Js) -> Result<(), ChangeProblem> {
        let natural = super::sheet::natural_order();
        let orders = Orders { natural: &natural, text: &super::sheet::locale_compare };
        let before = self.worksheet();
        let after = change(id, settings, &before, orders)?;
        let [en, es] = data_log(id, settings, &before, &after, self.regional.get_untracked());
        self.announce(id, [en.clone(), es.clone()], data_step(id, settings, &before));
        self.edit(|_| EditResult { worksheet: after.worksheet, conversions: vec![], error: None });
        self.log_text(id, &LogText::Filled(en, es));
        Ok(())
    }

    /// Insert or delete the rows or columns the selection covers.
    fn rows_and_columns(self, id: &str) {
        let Range { top, bottom, left, right } = self.selection.get_value();
        let (first, last) = (top.max(0) as usize, bottom.max(0) as usize);
        let current = self.worksheet();
        match id {
            "data.insert-rows" => {
                let count = last - first + 1;
                let log = LogText::Text(
                    plural(count as f64, ui::logInsertedRow, ui::logInsertedRows),
                    vec![("count", count.to_string()), ("row", (first + 1).to_string())],
                );
                self.apply_change(id, |worksheet| insert_rows(worksheet, first, count), &log);
            }
            "data.delete-rows" => {
                let rows = row_count(&current);
                if first >= rows {
                    return;
                }
                let end = last.min(rows - 1);
                let words = if end == first { ui::logDeletedRow } else { ui::logDeletedRows };
                let log = LogText::Text(words, vec![("first", (first + 1).to_string()), ("last", (end + 1).to_string())]);
                self.apply_change(id, |worksheet| delete_rows(worksheet, first, last), &log);
            }
            "data.insert-columns" => {
                let count = right - left + 1;
                let log = LogText::Text(
                    plural(count as f64, ui::logInsertedColumn, ui::logInsertedColumns),
                    vec![("count", count.to_string()), ("column", column_label(left, None))],
                );
                self.apply_change(id, |worksheet| insert_columns(worksheet, left, count), &log);
            }
            _ => {
                let columns = current.columns.len();
                if left >= columns {
                    return;
                }
                let end = right.min(columns - 1);
                let words = if end == left { ui::logDeletedColumn } else { ui::logDeletedColumns };
                let log = LogText::Text(words, vec![("first", column_label(left, None)), ("last", column_label(end, None))]);
                self.apply_change(id, |worksheet| delete_columns(worksheet, left, right), &log);
            }
        }
    }

    /// An analysis in the history: its columns, its settings as a recipe's step and its result's entry.
    pub fn ran_analysis(self, id: &str, source: &Js, entry: &str) {
        let columns: Vec<&str> =
            json::array(source.get("columns")).unwrap_or_default().iter().filter_map(|column| json::text(Some(column))).collect();
        let settings = source.get("settings").cloned().unwrap_or(Js::Null);
        let step = fields(vec![("command", text(id)), ("settings", settings)]);
        let columns = columns.join(", ");
        let done = Done { entry: Some(entry.to_owned()), ..done(Some(id), [columns.clone(), columns], Some(step)) };
        self.ran.update_value(|ran| ran.push(done));
    }

    /// Run an analysis and show it in the Output pane, first as running, then with its result.
    pub fn run_analysis(self, id: &str, run: AnalysisRun) {
        let entry = self.log(vec![
            ("kind", text("analysis")),
            ("analysis", text(id)),
            ("title", title_of(&result_title(id))),
            ("code", text(&run.script.code)),
            ("fileName", text(run.file_name)),
            ("status", fields(vec![("state", text("running"))])),
            ("source", run.source.clone()),
        ]);
        self.ran_analysis(id, &run.source, &entry);
        // A result run while the project's workspace has a current phase belongs to that phase, or
        // to the phase whose suggestions started it.
        let workspace = self.workspace();
        let asked = self.ws_attach.try_update_value(Option::take).flatten().filter(|(command, _)| command == id).map(|(_, phase)| phase);
        if !statlab_data::workspace::is_empty(&workspace) {
            let phase = asked
                .filter(|phase| super::workspace::has_phase(&workspace, phase))
                .unwrap_or_else(|| super::workspace::current(&workspace));
            if !phase.is_empty() {
                self.set_workspace(statlab_data::workspace::link_entry(&workspace, &entry, Some(&phase)));
            }
        }
        let engine = self.env.with_value(|env| env.engine.clone());
        let (command, input) = (run.command.clone(), run.input.clone());
        engine.run_rust(&command, &input, move |outcome| {
            // The columns an analysis was asked to keep (P11: Johnson's transformed values), written
            // once, when it is run, while its result is still in the Output pane.
            let mut stored = Vec::new();
            let status = match outcome {
                Ok(value) => {
                    if self.output.with_untracked(|output| output.entries.iter().any(|item| json::text(item.get("id")) == Some(&entry))) {
                        stored = stored_columns(&run.id, &run.meta, &value);
                    }
                    run.finished_status(Some(&value))
                }
                Err(error) => failed(&error),
            };
            self.update(&entry, |item| with_field(item, "status", status));
            if !stored.is_empty() {
                self.edit(|worksheet| EditResult { worksheet: with_stored(worksheet, stored), conversions: Vec::new(), error: None });
            }
        });
    }

    /// A menu command, chosen from the menus or by its shortcut.
    pub fn command(self, id: &str) {
        // An analysis chosen from a phase's suggestions is marked again after this; one chosen from
        // the menus or a shortcut goes to the current phase.
        self.ws_attach.set_value(None);
        match id {
            "file.new" => super::project::new_project(self),
            "file.open" => super::project::open(self),
            "file.save" => super::project::save_command(self, false),
            "file.save-as" => super::project::save_command(self, true),
            "file.share" => super::project::download_copy(self),
            "file.details" => super::file_dialogs::details(self),
            "file.report" => super::report_dialog::open(self),
            "file.run-recipe" => super::recipe_dialogs::run(self, None),
            "file.save-recipe" => super::recipe_dialogs::save(self),
            "file.import" => super::project::import_data(self),
            "file.export.csv" => super::project::export(self, false),
            "file.export.xlsx" => super::project::export(self, true),
            "file.history" => super::history_dialog::open(self),
            "file.preferences" => super::preferences_dialog::open(self),
            "data.insert-rows" | "data.delete-rows" | "data.insert-columns" | "data.delete-columns" => self.rows_and_columns(id),
            "data.plant-floor" => super::plant_floor::set_up(self),
            "calc.super" => {
                self.sim.update(|(open, _)| *open = false);
                self.pad.update(|(open, focus)| {
                    *open = true;
                    *focus += 1;
                });
            }
            "help.simulators" => {
                self.pad.update(|(open, _)| *open = false);
                self.sim.update(|(open, focus)| {
                    *open = true;
                    *focus += 1;
                });
            }
            "help.guide" => self.open_guide(None),
            "help.shortcuts" => self.open_guide(Some("shortcuts".to_owned())),
            "help.about" => self.open_guide(Some("about".to_owned())),
            "help.report" => super::report_problem::open(self),
            "help.examples" => super::examples::open(self),
            "assistant.start" => super::recipe_dialogs::ai(self),
            // The Learn articles are web pages, so they open beside the app.
            "help.learn" | "help.paths" => {
                let path = match (id, self.lang.get_untracked() == Lang::Es) {
                    ("help.paths", true) => "/es/aprende/rutas/",
                    ("help.paths", false) => "/learn/paths/",
                    (_, true) => "/es/aprende/",
                    (_, false) => "/learn/",
                };
                _ = window().open_with_url_and_target_and_features(path, "_blank", "noopener");
            }
            _ if id.starts_with("project.") && super::workspace::command(self, id) => {}
            _ => {
                if !super::tools::open(self, id) {
                    self.planned(id);
                }
            }
        }
    }

    /// A command not built yet says when it comes.
    fn planned(self, id: &str) {
        let Some(trail) = menu_trail(id) else { return };
        let Some((leaf_id, label, phase)) = trail.last().cloned() else { return };
        let Some(phase) = phase else { return };
        let node = |id: &str, label: &Localized| fields(vec![("id", text(id)), ("label", localized(label))]);
        let leaf = fields(vec![("id", text(leaf_id)), ("label", localized(&label)), ("phase", text(phase))]);
        let trail = Js::Array(trail.iter().map(|(id, label, _)| node(id, label)).collect());
        self.log(vec![("kind", text("planned")), ("leaf", leaf), ("trail", trail)]);
    }

    pub fn open_guide(self, section: Option<String>) {
        let on_close = Closure::<dyn Fn()>::new(move || self.close("guide"));
        let guides = self.env.with_value(|env| env.guides.clone());
        let opened = self.with_shell(|shell| super::guide::open(shell, section, &guides, on_close.as_ref().clone().unchecked_into()));
        self.show("guide", Box::new((opened, on_close)));
    }
}

/// `{ ...item, [key]: value }`.
pub(crate) fn with_field(item: &Js, key: &str, value: Js) -> Js {
    let mut out = item.clone();
    if let Js::Object(entry) = &mut out {
        match entry.iter_mut().find(|(name, _)| name == key) {
            Some((_, slot)) => *slot = value,
            None => entry.push((key.to_owned(), value)),
        }
    }
    out
}

/// A failed run's status: the engine could not start, or the command reported an error.
pub(crate) fn failed(error: &super::engine::EngineError) -> Js {
    fields(vec![("state", text("failed")), ("reason", text(error.reason)), ("message", text(&error.message))])
}

/// Drop a closed dialog once the event that closed it is handled.
fn close_later(dialog: Option<Box<dyn Any>>) {
    if let Some(dialog) = dialog {
        let held = RefCell::new(Some(dialog));
        request_animation_frame_or_soon(move || drop(held.take()));
    }
}

/// Run `then` once the current task and its microtasks are done.
fn request_animation_frame_or_soon(then: impl FnOnce() + 'static) {
    wasm_bindgen_futures::spawn_local(async move { then() });
}

/// The build phase that delivers a command not built yet (as the menus badge it), or `None` for one
/// that works.
pub(crate) fn command_phase(id: &str) -> Option<&'static str> {
    menu_trail(id)?.last()?.2
}

/// `menuTrail`: the menus that lead to a command, with their labels and the leaf's phase.
fn menu_trail(id: &str) -> Option<Vec<(&'static str, Localized, Option<&'static str>)>> {
    fn walk(entries: &[MenuEntry], parts: &[&str]) -> Option<Vec<(&'static str, Localized, Option<&'static str>)>> {
        let (head, rest) = parts.split_first()?;
        for entry in entries {
            match entry {
                MenuEntry::Leaf(leaf) if leaf.id == *head && rest.is_empty() => return Some(vec![(leaf.id, leaf.label, leaf.phase)]),
                MenuEntry::Submenu(menu) if menu.id == *head && !rest.is_empty() => {
                    if let Some(mut below) = walk(menu.children, rest) {
                        below.insert(0, (menu.id, menu.label, None));
                        return Some(below);
                    }
                }
                _ => {}
            }
        }
        None
    }
    walk(MENUS, &id.split('.').collect::<Vec<_>>())
}

/// What `startApp` takes, besides where to draw.
pub(crate) struct Options {
    pub store: Option<JsValue>,
    pub session: Option<JsValue>,
    pub author: Option<String>,
    pub regional: Option<Regional>,
    pub make_worker: Function,
    pub updates: JsValue,
    pub follow: Option<bool>,
    pub guides: JsValue,
    pub learn: JsValue,
    pub formulas: JsValue,
    pub summaries: JsValue,
    pub commit: String,
    pub rust_source: JsValue,
}

/// The default stores: autosave in this browser (`autosave.rs`).
fn browser_stores() -> (JsValue, JsValue) {
    // The worksheet's record keeps it as `{ savedAt, worksheet }`, the session's as `{ savedAt, value }`.
    let write_sheet = Closure::<dyn Fn(JsValue, JsValue) -> JsValue>::new(|value: JsValue, saved_at: JsValue| {
        object(&[("savedAt", saved_at), ("worksheet", value)])
    });
    let read_sheet = Closure::<dyn Fn(JsValue) -> JsValue>::new(|data: JsValue| {
        let read = || -> Option<JsValue> {
            let text = js_text(&data)?;
            let saved = statlab_data::storage::read_autosave(&serde_json::from_str(&text).ok()?)?;
            Some(object(&[("savedAt", saved.saved_at.into()), ("value", worksheet_js(&saved.worksheet))]))
        };
        read().unwrap_or(JsValue::NULL)
    });
    let write_record = Closure::<dyn Fn(JsValue, JsValue) -> JsValue>::new(|value: JsValue, saved_at: JsValue| {
        object(&[("savedAt", saved_at), ("value", value)])
    });
    let read_session = Closure::<dyn Fn(JsValue) -> JsValue>::new(|data: JsValue| {
        let saved_at = get(&data, "savedAt");
        if saved_at.as_f64().is_none() {
            return JsValue::NULL;
        }
        let Some((info, output, report, workspace, plant_floor)) = session_from_js(&get(&data, "value")) else { return JsValue::NULL };
        let session = session_fields(info, output, report, workspace, plant_floor);
        object(&[("savedAt", saved_at), ("value", to_js(&json::stringify(&session)))])
    });
    let sheet = super::autosave::record_store(
        "worksheet".to_owned(),
        "statlab.worksheetBackup".to_owned(),
        write_sheet.into_js_value().unchecked_into(),
        read_sheet.into_js_value().unchecked_into(),
    );
    let session = super::autosave::record_store(
        "session".to_owned(),
        "statlab.sessionBackup".to_owned(),
        write_record.into_js_value().unchecked_into(),
        read_session.into_js_value().unchecked_into(),
    );
    (sheet.into(), session.into())
}

/// The browser's number and date conventions (v1's `regionalFor(navigator.language)`).
pub(crate) fn browser_regional() -> Regional {
    use statlab_data::regional::{DEFAULT_REGIONAL, DateOrder, Decimal};
    let locales = js_sys::Array::of1(&JsValue::from_str(&window().navigator().language().unwrap_or_default()));
    let parts = |formatter: JsValue, value: JsValue| -> Vec<(String, String)> {
        let Ok(format) = get(&formatter, "formatToParts").dyn_into::<Function>() else { return Vec::new() };
        let parts = format.call1(&formatter, &value).ok().map(|parts| js_sys::Array::from(&parts)).unwrap_or_default();
        parts
            .iter()
            .map(|part| (get(&part, "type").as_string().unwrap_or_default(), get(&part, "value").as_string().unwrap_or_default()))
            .collect()
    };
    let number = js_sys::Intl::NumberFormat::new(&locales, &js_sys::Object::new());
    let decimal = parts(number.into(), 1.5.into()).into_iter().find(|(kind, _)| kind == "decimal").map(|(_, value)| value);
    let options = object(&[("year", "numeric".into()), ("month", "2-digit".into()), ("day", "2-digit".into()), ("timeZone", "UTC".into())]);
    let dates = js_sys::Intl::DateTimeFormat::new(&locales, &options.unchecked_into());
    let order: String = parts(dates.into(), js_sys::Date::new(&(js_sys::Date::utc(2026.0, 10.0) + 29.0 * 86_400_000.0).into()).into())
        .into_iter()
        .filter(|(kind, _)| kind == "day" || kind == "month" || kind == "year")
        .filter_map(|(kind, _)| kind.chars().next())
        .collect();
    Regional {
        decimal: if decimal.as_deref() == Some(",") { Decimal::Comma } else { Decimal::Point },
        date_order: match order.as_str() {
            "dmy" => DateOrder::Dmy,
            "mdy" => DateOrder::Mdy,
            "ymd" => DateOrder::Ymd,
            _ => DEFAULT_REGIONAL.date_order,
        },
    }
}

/// Start the app in `parent`.
pub(crate) fn start(shell: Shell, parent: web_sys::HtmlElement, options: Options) -> Box<dyn Any> {
    let owner = shell.owner.clone();
    let (lang, mac) = (shell.lang, shell.mac);
    let (store, session) = match (options.store, options.session) {
        (Some(store), Some(session)) => (store, session),
        (store, session) => {
            let (sheet, record) = browser_stores();
            (store.unwrap_or(sheet), session.unwrap_or(record))
        }
    };
    let author = options.author.unwrap_or_else(|| {
        storage()
            .and_then(|storage| storage.get_item(AUTHOR_STORAGE_KEY).ok().flatten())
            .map(|name| name.chars().take(MAX_AUTHOR).collect())
            .unwrap_or_default()
    });
    let follow = options
        .follow
        .unwrap_or_else(|| storage().and_then(|storage| storage.get_item(FOLLOW_STORAGE_KEY).ok().flatten()).as_deref() != Some("off"));
    let preferences = storage()
        .and_then(|storage| storage.get_item(preferences::STORAGE_KEY).ok().flatten())
        .map(|text| Preferences::read(&text))
        .unwrap_or_default();
    super::preferences_dialog::show_page(&preferences);
    let env = Env {
        shell: Rc::new(RefCell::new(shell)),
        engine: Engine::new(options.make_worker),
        store: Store(store),
        session: Store(session),
        guides: options.guides,
        learn: options.learn,
        formulas: options.formulas,
        summaries: options.summaries,
        commit: options.commit,
        rust_source: options.rust_source,
        updates: options.updates,
        dialogs: Vec::new(),
        saving: Vec::new(),
    };
    let empty = Worksheet::default();
    let app = owner.with(|| App {
        lang,
        mac,
        regional: RwSignal::new(options.regional.unwrap_or_else(|| preferences.regional(browser_regional()))),
        sheet: RwSignal::new(Arc::new(empty)),
        history: StoredValue::new(History::new(Snapshot(Vec::new()))),
        sheet_touched: StoredValue::new(false),
        output_touched: StoredValue::new(false),
        output: RwSignal::new(Output {
            info: Arc::new(read_info(None)),
            report: Arc::new(read_report_settings(None)),
            ..Output::default()
        }),
        author: RwSignal::new(author),
        follow: RwSignal::new(follow),
        freshness: RwSignal::new(HashMap::new()),
        selection: StoredValue::new(Range { top: 0, left: 0, bottom: 0, right: 0 }),
        project: RwSignal::new_local(None),
        pad: RwSignal::new((false, 0)),
        sim: RwSignal::new((false, 0)),
        ws_open: RwSignal::new(false),
        ws_phase: RwSignal::new(None),
        ws_removed: RwSignal::new(None),
        ws_attach: StoredValue::new(None),
        from_top: RwSignal::new(0),
        brush: super::brush::Brushing::new(),
        notice: RwSignal::new(String::new()),
        preferences: RwSignal::new(preferences),
        remembered: StoredValue::new(HashMap::new()),
        ran: StoredValue::new(SessionHistory::default()),
        running: StoredValue::new(None),
        env: StoredValue::new_local(env),
    });
    // Restore the last worksheet and output, unless the user has already started.
    // Then the project the page's address asks for, once both are back, so it asks before replacing them.
    let restoring = Rc::new(std::cell::Cell::new(2));
    let restored = move || {
        restoring.set(restoring.get() - 1);
        if restoring.get() == 0 {
            super::open_link::open(app);
        }
    };
    let (sheet_store, session_store) = app.env.with_value(|env| (Store(env.store.0.clone()), Store(env.session.0.clone())));
    let sheet_restored = restored.clone();
    wasm_bindgen_futures::spawn_local(async move {
        if let Some(saved) = sheet_store.load().await.and_then(|value| worksheet_from_js(&value))
            && app.sheet_touched.try_get_value() == Some(false)
        {
            let snapshot = Snapshot::of(&saved, &Snapshot(Vec::new()));
            app.set_history(History::new(snapshot));
        }
        sheet_restored();
    });
    wasm_bindgen_futures::spawn_local(async move {
        if let Some((info, output, report, workspace, plant_floor)) = session_store.load().await.and_then(|value| session_from_js(&value))
            && app.output_touched.try_get_value() == Some(false)
        {
            // Anything logged before it loaded stays, after the restored entries.
            _ = app.output.try_update(|current| {
                let logged = std::mem::take(&mut current.entries);
                current.entries = output.into_iter().map(Arc::new).chain(logged).collect();
                current.info = Arc::new(info);
                current.report = Arc::new(report);
                current.workspace = Arc::new(workspace);
                current.plant_floor = Arc::new(plant_floor);
            });
            app.show_workspace();
            super::plant_floor::resume(app);
        }
        restored();
    });
    let mounted = owner.with(|| super::layout::mount(app, parent));
    Box::new((mounted, owner, app.env))
}

/// The update status the status bar shows, followed from the page's `updates` (`subscribe`,
/// `status`, `check`, `apply`).
pub(crate) fn follow_updates(app: App, update: RwSignal<String>) -> Option<Function> {
    let updates = app.env.with_value(|env| env.updates.clone());
    let status = move || get(&updates, "status").as_string().unwrap_or_else(|| "off".to_owned());
    update.set(status());
    let subscribe = get(&app.env.with_value(|env| env.updates.clone()), "subscribe").dyn_into::<Function>().ok()?;
    let updates = app.env.with_value(|env| env.updates.clone());
    let listener = Closure::<dyn Fn()>::new(move || _ = update.try_set(status()));
    let stop = subscribe.call1(&updates, listener.as_ref()).ok()?.dyn_into::<Function>().ok();
    listener.forget();
    stop
}

/// A node reference to draw a part into once the view is in the page.
pub(crate) fn host() -> NodeRef<html::Div> {
    NodeRef::new()
}

/// Whether the worksheet holds data, as the Import dialog asks.
pub(crate) fn has_data(app: App) -> bool {
    used_column_count(&app.worksheet()) > 0
}
