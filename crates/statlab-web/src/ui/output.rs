//! The Output pane: the running log of results, notes and actions, a translation of v1's
//! `src/app/OutputPane.tsx`, `src/analyses/AnalysisOutput.tsx`, `ResultBody.tsx` and
//! `LearnLink.tsx`. A finished result is drawn from statlab-report's views and charts, the same
//! pieces File › Report lays out.
//!
//! The log itself is the app's (`app.rs`, v1's `useOutput`); the pane reads each entry from it as
//! it changes and sends what the user does (remove, add or change a note, update a result) to it.

use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

use js_sys::Reflect;
use leptos::html;
use leptos::prelude::*;
use serde_json::Value;
use statlab_data::json::{self, Js};
use statlab_data::regional::Regional;
use statlab_report::charts::shapes::{APP_PALETTE, Drawing, drawing_to_svg};
use statlab_report::i18n::engine_errors::engine_error;
use statlab_report::i18n::{Lang, Localized, preferences as pf, strings as ui, translate};
use statlab_report::scripts::rust_program::rust_program;
use statlab_report::views::result_strings as results;
use statlab_report::views::results::AnalysisResult;
use statlab_report::views::{ResultView, ViewGraph, ViewTable, is_long, result_view};
use statlab_report::writers::notebook::{NotebookResult, notebook, notebook_name};
use wasm_bindgen::prelude::*;

use super::app::{App, now_iso, text as text_js, with_field};
use super::brush::Source;
use super::live::Freshness;
use super::tools::shows;
use super::{download, t};

/// Text an entry keeps in both languages.
#[derive(Clone, Debug, Default, PartialEq)]
struct Text {
    en: String,
    es: String,
}

impl Text {
    fn read(value: Option<&Value>) -> Text {
        let text = |lang: &str| value.and_then(|value| value.get(lang)).and_then(Value::as_str).unwrap_or_default().to_owned();
        Text { en: text("en"), es: text("es") }
    }

    /// v1's `t(text, vars)`: the language's text with its `{name}` placeholders filled, in order.
    fn say(&self, lang: Lang, vars: &[(String, String)]) -> String {
        let mut out = match lang {
            Lang::En => self.en.clone(),
            Lang::Es => self.es.clone(),
        };
        for (name, value) in vars {
            out = out.replace(&format!("{{{name}}}"), value);
        }
        out
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Status {
    Running,
    Failed { reason: String, message: String },
    Done(Value),
}

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    /// A command not built yet: its menu path and the phase that brings it.
    Planned {
        trail: Vec<(String, Text)>,
        phase: Option<String>,
    },
    Analysis {
        analysis: String,
        title: Text,
        updated_at: Option<String>,
        status: Status,
        code: String,
        file_name: String,
    },
    Note {
        text: String,
        edited_at: Option<String>,
    },
    Message {
        title: Text,
        text: Text,
        vars: Vec<(String, String)>,
        tone: String,
    },
}

/// One entry of the log, as the page keeps it.
#[derive(Clone, Debug, PartialEq)]
struct Entry {
    id: String,
    author: Option<String>,
    created_at: String,
    kind: Kind,
}

fn text_of(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

impl Entry {
    fn read(value: &Value) -> Option<Entry> {
        let string = |key| text_of(value, key);
        let kind = match value.get("kind")?.as_str()? {
            "planned" => Kind::Planned {
                trail: value
                    .get("trail")
                    .and_then(Value::as_array)
                    .map(|nodes| {
                        nodes.iter().map(|node| (text_of(node, "id").unwrap_or_default(), Text::read(node.get("label")))).collect()
                    })
                    .unwrap_or_default(),
                phase: value.get("leaf").and_then(|leaf| text_of(leaf, "phase")),
            },
            "analysis" => {
                let status = value.get("status");
                let state = status.and_then(|status| text_of(status, "state"));
                Kind::Analysis {
                    analysis: string("analysis").unwrap_or_default(),
                    title: Text::read(value.get("title")),
                    updated_at: string("updatedAt"),
                    status: match state.as_deref() {
                        Some("done") => Status::Done(status.and_then(|status| status.get("result")).cloned().unwrap_or(Value::Null)),
                        Some("failed") => Status::Failed {
                            reason: status.and_then(|status| text_of(status, "reason")).unwrap_or_default(),
                            message: status.and_then(|status| text_of(status, "message")).unwrap_or_default(),
                        },
                        _ => Status::Running,
                    },
                    code: string("code").unwrap_or_default(),
                    file_name: string("fileName").unwrap_or_default(),
                }
            }
            "note" => Kind::Note { text: string("text").unwrap_or_default(), edited_at: string("editedAt") },
            "message" => Kind::Message {
                title: Text::read(value.get("title")),
                text: Text::read(value.get("text")),
                vars: value
                    .get("vars")
                    .and_then(Value::as_object)
                    .map(|vars| vars.iter().map(|(name, value)| (name.clone(), value.as_str().unwrap_or_default().to_owned())).collect())
                    .unwrap_or_default(),
                tone: string("tone").unwrap_or_else(|| "info".to_owned()),
            },
            _ => return None,
        };
        Some(Entry {
            id: string("id")?,
            author: string("author").filter(|name| !name.is_empty()),
            created_at: string("createdAt").unwrap_or_default(),
            kind,
        })
    }

    fn title(&self, lang: Lang) -> String {
        match &self.kind {
            Kind::Planned { trail, .. } => trail.iter().map(|(_, label)| label.say(lang, &[])).collect::<Vec<_>>().join(" › "),
            Kind::Note { .. } => ui::note.get(lang).to_owned(),
            Kind::Analysis { title, .. } | Kind::Message { title, .. } => title.say(lang, &[]),
        }
    }

    fn tone(&self) -> &str {
        match &self.kind {
            Kind::Message { tone, .. } => tone,
            _ => "",
        }
    }
}

/// An entry as the pane keeps it: the same entry keeps the same allocation, so telling a changed
/// one from the rest is a pointer comparison.
#[derive(Clone, Debug)]
struct Shared(Arc<Entry>);

impl PartialEq for Shared {
    fn eq(&self, other: &Shared) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

fn lang_code(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "en",
        Lang::Es => "es",
    }
}

/// v1's `onEditNote`: a note's new text, and when it changed.
fn edit_note(app: App, id: &str, text: String) {
    app.update(id, |entry| {
        if json::text(entry.get("kind")) == Some("note") {
            with_field(&with_field(entry, "text", text_js(text)), "editedAt", text_js(now_iso()))
        } else {
            entry.clone()
        }
    });
}

/// The pane's state, shared by its parts: the app's, with the entries read for drawing.
#[derive(Clone, Copy)]
struct Pane {
    app: App,
    lang: RwSignal<Lang>,
    regional: RwSignal<Regional>,
    /// The entries, in order.
    entries: Memo<Vec<Shared>>,
    freshness: RwSignal<HashMap<String, Freshness>>,
    /// How many entries the last removal took out, while Undo can put them back.
    removed: Memo<usize>,
    /// Whether Edit settings last changed a result, while Undo can put it back.
    edited: Memo<bool>,
    follow: RwSignal<bool>,
    from_top: RwSignal<u32>,
    mac: bool,
    /// For ids unique to this pane.
    serial: StoredValue<u32>,
}

impl Pane {
    fn id(self, name: &str) -> String {
        let serial = self.serial.get_value() + 1;
        self.serial.set_value(serial);
        format!("output-{name}{serial}")
    }

    /// The Learn article about a tool, in the interface's language.
    fn learn_link(self, tool: &str, lang: Lang) -> Option<(String, String)> {
        self.app.learn_link(tool, lang)
    }

    fn formula_link(self, tool: &str, lang: Lang) -> Option<String> {
        self.app.formula_link(tool, lang)
    }
}

/// `Intl.DateTimeFormat(lang, { dateStyle: 'medium', timeStyle: 'short' })`, or nothing for a time
/// that is not one.
pub(crate) fn when(iso: &str, lang: Lang) -> String {
    let date = js_sys::Date::new(&JsValue::from_str(iso));
    if date.get_time().is_nan() {
        return String::new();
    }
    let options = js_sys::Object::new();
    _ = Reflect::set(&options, &"dateStyle".into(), &"medium".into());
    _ = Reflect::set(&options, &"timeStyle".into(), &"short".into());
    let locales = js_sys::Array::of1(&JsValue::from_str(lang_code(lang)));
    let format = js_sys::Intl::DateTimeFormat::new(&locales, &options).format();
    format.call1(&JsValue::NULL, &date).ok().and_then(|text| text.as_string()).unwrap_or_default()
}

/// Draw the pane in `parent`, for as long as what this returns is kept.
pub(crate) fn mount(app: App, parent: web_sys::HtmlElement) -> Box<dyn Any> {
    let owner = Owner::new();
    let pane = owner.with(|| {
        // Each log entry read once: an entry the log still holds keeps what it drew.
        let read: StoredValue<Vec<(Arc<Js>, Shared)>> = StoredValue::new(Vec::new());
        let entries = Memo::new(move |_| {
            app.output.with(|output| {
                let before = read.get_value();
                let next: Vec<(Arc<Js>, Shared)> = output
                    .entries
                    .iter()
                    .filter_map(|item| {
                        if let Some((_, shared)) = before.iter().find(|(kept, _)| Arc::ptr_eq(kept, item)) {
                            return Some((item.clone(), shared.clone()));
                        }
                        let entry = Entry::read(&json::to_serde(item))?;
                        Some((item.clone(), Shared(Arc::new(entry))))
                    })
                    .collect();
                let shown = next.iter().map(|(_, shared)| shared.clone()).collect();
                read.set_value(next);
                shown
            })
        });
        Pane {
            app,
            lang: app.lang,
            regional: app.regional,
            entries,
            freshness: app.freshness,
            removed: Memo::new(move |_| app.output.with(|output| output.removed.len())),
            edited: Memo::new(move |_| app.output.with(|output| !output.edited.is_empty())),
            follow: app.follow,
            from_top: app.from_top,
            mac: app.mac,
            serial: StoredValue::new(0),
        }
    });
    let handle = owner.with(|| leptos::mount::mount_to(parent, move || view(pane)));
    Box::new((handle, owner))
}

/// The log's last entry, to tell a new one and one whose result has arrived.
#[derive(Default)]
struct Newest {
    count: usize,
    id: Option<String>,
    running: bool,
    composing: bool,
}

/// Scroll the pane once the page has been drawn, and keep where it came to rest.
fn to_view(target: impl Fn() -> Option<(web_sys::HtmlDivElement, i32)> + 'static, placed: StoredValue<i32>) {
    request_animation_frame(move || {
        if let Some((body, top)) = target() {
            body.set_scroll_top(top);
            _ = placed.try_set_value(body.scroll_top());
        }
    });
}

fn view(pane: Pane) -> impl IntoView {
    let lang = pane.lang;
    let title_id = pane.id("title");
    let body_ref = NodeRef::<html::Div>::new();
    let undo_ref = NodeRef::<html::Button>::new();
    let composing = RwSignal::new(false);
    let editing = RwSignal::new(None::<String>);

    // Bring the newest entry into view from its start: when it is added, and again when its result
    // arrives, unless the reader has scrolled meanwhile. The note being written stays at the end.
    let placed = StoredValue::new(0);
    Effect::new(move |before: Option<Newest>| {
        let newest = pane.entries.with(|entries| Newest {
            count: entries.len(),
            id: entries.last().map(|entry| entry.0.id.clone()),
            running: entries.last().is_some_and(|entry| matches!(&entry.0.kind, Kind::Analysis { status: Status::Running, .. })),
            composing: composing.get(),
        });
        let was = before.unwrap_or_default();
        let body = move || body_ref.get_untracked();
        if newest.composing && !was.composing {
            to_view(move || body().map(|body| (body.clone(), body.scroll_height())), placed);
        } else if let Some(id) = newest.id.clone() {
            let added = newest.count > was.count && newest.id != was.id;
            let arrived = newest.id == was.id && was.running && !newest.running;
            let still = body().is_some_and(|body| (body.scroll_top() - placed.get_value()).abs() <= 2);
            if added || (arrived && still) {
                to_view(
                    move || {
                        let body = body()?;
                        let entry = body.query_selector(&format!("[data-entry=\"{id}\"]")).ok()??;
                        let above = entry.get_bounding_client_rect().top() - body.get_bounding_client_rect().top();
                        Some((body.clone(), body.scroll_top() + above as i32 - 8))
                    },
                    placed,
                );
            }
        }
        newest
    });
    // Or start from the first entry, to read a project from its beginning (after the effect above).
    Effect::new(move |previous: Option<u32>| {
        let count = pane.from_top.get();
        if count != 0
            && previous.is_some_and(|previous| previous != count)
            && let Some(body) = body_ref.get_untracked()
        {
            body.set_scroll_top(0);
        }
        count
    });
    // The Remove button that had focus is gone: offer Undo in its place. The Undo button is drawn
    // anew each time entries are removed after none were.
    let has_removed = Memo::new(move |_| pane.removed.get() > 0);
    Effect::new(move |previous: Option<Option<web_sys::HtmlButtonElement>>| {
        let button = undo_ref.get();
        if let Some(button) = &button
            && previous.flatten().as_ref() != Some(button)
        {
            _ = button.focus();
        }
        button
    });

    let (labelled, section_label) = (title_id.clone(), title_id.clone());
    view! {
        <section class="pane pane--output" aria-labelledby=section_label>
            <header class="pane__header">
                <h2 id=title_id class="pane__title">{t(ui::output, lang)}</h2>
                <span class="pane__actions">
                    <label class="pane__toggle" title=t(ui::followDataTitle, lang)>
                        <input
                            type="checkbox"
                            prop:checked=move || pane.follow.get()
                            on:change=move |event| {
                                let checked = event_target_checked(&event);
                                pane.app.set_follow(checked);
                            }
                        />
                        {t(ui::followData, lang)}
                    </label>
                    <button
                        type="button"
                        class="pane__action"
                        title=t(ui::addNoteTitle, lang)
                        on:click=move |_| composing.set(true)
                        disabled=move || composing.get()
                    >
                        {t(ui::addNote, lang)}
                    </button>
                    <button
                        type="button"
                        class="pane__action"
                        title=t(ui::clearOutputTitle, lang)
                        on:click=move |_| pane.app.clear()
                        disabled=move || pane.entries.with(Vec::is_empty)
                    >
                        {t(ui::clearOutput, lang)}
                    </button>
                </span>
            </header>
            <div class="output__undo" role="status">
                {move || {
                    has_removed
                        .get()
                        .then(|| {
                            view! {
                                <span>
                                    {move || {
                                        let removed = pane.removed.get();
                                        if removed == 1 {
                                            ui::removedOne.get(lang.get()).to_owned()
                                        } else {
                                            translate(&ui::removedMany, lang.get(), &[("count", &removed.to_string())])
                                        }
                                    }}
                                </span>
                                <button
                                    node_ref=undo_ref
                                    type="button"
                                    class="link-button"
                                    on:click=move |_| pane.app.undo_remove()
                                >
                                    {t(ui::undoRemove, lang)}
                                </button>
                                <button
                                    type="button"
                                    class="output__dismiss"
                                    aria-label=t(ui::dismiss, lang)
                                    on:click=move |_| pane.app.dismiss_removed()
                                >
                                    "×"
                                </button>
                            }
                        })
                }}
                {move || {
                    pane.edited
                        .get()
                        .then(|| {
                            view! {
                                <span>{t(pf::edited, lang)}</span>
                                <button type="button" class="link-button" on:click=move |_| pane.app.undo_edit()>
                                    {t(ui::undoRemove, lang)}
                                </button>
                                <button
                                    type="button"
                                    class="output__dismiss"
                                    aria-label=t(ui::dismiss, lang)
                                    on:click=move |_| pane.app.dismiss_removed()
                                >
                                    "×"
                                </button>
                            }
                        })
                }}
            </div>
            // The panel of the rows selected goes after the results, so that a graph stays where it is as
            // its points are selected.
            <div class="output__main">
            <div node_ref=body_ref class="pane__body output" role="log" aria-labelledby=labelled tabindex="0">
                {move || {
                    (pane.entries.with(Vec::is_empty) && !composing.get())
                        .then(|| view! { <p class="output__empty">{t(ui::outputEmpty, lang)}</p> })
                }}
                <For
                    each=move || pane.entries.with(|entries| entries.iter().map(|entry| entry.0.id.clone()).collect::<Vec<_>>())
                    key=|id| id.clone()
                    children=move |id| entry_view(pane, id, editing)
                />
                {move || {
                    composing
                        .get()
                        .then(|| {
                            view! {
                                <article class="output__entry output__entry--note">
                                    <h3 class="output__title">{t(ui::note, lang)}</h3>
                                    <NoteEditor
                                        pane=pane
                                        initial=String::new()
                                        on_save=Callback::new(move |text: String| {
                                            _ = pane.app.log(vec![("kind", text_js("note")), ("text", text_js(text))]);
                                            composing.set(false);
                                        })
                                        on_cancel=Callback::new(move |()| composing.set(false))
                                    />
                                </article>
                            }
                        })
                }}
            </div>
            {super::brush::panel(pane.app)}
            </div>
        </section>
    }
}

/// The entry with this id, as it changes; none once it has gone.
type EntryMemo = Memo<Option<Shared>>;

fn entry_view(pane: Pane, id: String, editing: RwSignal<Option<String>>) -> impl IntoView {
    let lang = pane.lang;
    let entry: EntryMemo = {
        let id = id.clone();
        Memo::new(move |_| pane.entries.with(|entries| entries.iter().find(|entry| entry.0.id == id).cloned()))
    };
    let read = move |f: &dyn Fn(&Entry) -> String| entry.with(|entry| entry.as_ref().map(|entry| f(&entry.0)).unwrap_or_default());
    let busy = {
        let id = id.clone();
        move || {
            entry.with(|entry| entry.as_ref().is_some_and(|entry| matches!(&entry.0.kind, Kind::Analysis { status: Status::Running, .. })))
                || pane.freshness.with(|freshness| matches!(freshness.get(&id), Some(Freshness::Updating)))
        }
    };
    let class = move || {
        read(&|entry| match &entry.kind {
            Kind::Message { .. } => format!("output__entry output__entry--{}", entry.tone()),
            Kind::Note { .. } => "output__entry output__entry--note".to_owned(),
            _ => "output__entry".to_owned(),
        })
    };
    let title = move || read(&|entry| entry.title(lang.get()));
    let remove_label = move || translate(&ui::removeEntry, lang.get(), &[("title", &title())]);
    // The body is drawn once for the entry's kind; its parts follow the entry as it changes.
    let kind = Memo::new(move |_| {
        entry.with(|entry| {
            entry.as_ref().map(|entry| match entry.0.kind {
                Kind::Planned { .. } => 0,
                Kind::Analysis { .. } => 1,
                Kind::Note { .. } => 2,
                Kind::Message { .. } => 3,
            })
        })
    });
    let body = move || kind.get().map(|kind| body_view(pane, kind, entry, editing));
    // An analysis can be attached to a phase of the project's workspace (P4).
    let phase = {
        let id = id.clone();
        move || {
            (kind.get() == Some(1)).then(|| {
                let workspace = super::workspace::followed(pane.app);
                super::workspace::entry_phase_picker(pane.app, workspace, id.clone(), title)
            })
        }
    };
    let entry_id = id.clone();
    view! {
        <article class=class aria-busy=move || busy().to_string() data-entry=entry_id tabindex="-1">
            <header class="output__head">
                <h3 class="output__title">{title}</h3>
                {phase}
                <button
                    type="button"
                    class="output__remove"
                    aria-label=remove_label
                    title=remove_label
                    on:click=move |_| pane.app.remove(&id)
                ></button>
            </header>
            {move || meta_view(pane, entry)}
            {body}
        </article>
    }
}

/// Who added an entry and when; shown for results, notes and anything a named person did.
fn meta_view(pane: Pane, entry: EntryMemo) -> Option<impl IntoView> {
    let shown = entry.with(|entry| {
        entry.as_ref().is_some_and(|entry| {
            let entry = &entry.0;
            !(matches!(entry.kind, Kind::Planned { .. }) || (matches!(entry.kind, Kind::Message { .. }) && entry.author.is_none()))
        })
    });
    if !shown {
        return None;
    }
    let lang = pane.lang;
    let text = move || {
        let lang = lang.get();
        entry.with(|entry| {
            let Some(Shared(entry)) = entry else { return String::new() };
            let mut parts = vec![
                entry.author.as_deref().map(|name| translate(&ui::entryBy, lang, &[("name", name)])).unwrap_or_default(),
                when(&entry.created_at, lang),
            ];
            match &entry.kind {
                Kind::Note { edited_at: Some(_), .. } => parts.push(ui::noteEdited.get(lang).to_owned()),
                Kind::Analysis { updated_at: Some(updated), .. } => {
                    parts.push(translate(&ui::entryUpdated, lang, &[("when", &when(updated, lang))]))
                }
                _ => {}
            }
            parts.retain(|part| !part.is_empty());
            parts.join(" · ")
        })
    };
    Some(view! { <p class="output__meta">{text}</p> })
}

fn body_view(pane: Pane, kind: u8, entry: EntryMemo, editing: RwSignal<Option<String>>) -> AnyView {
    let lang = pane.lang;
    let field = move |f: fn(&Entry) -> Option<String>| entry.with(|entry| entry.as_ref().and_then(|entry| f(&entry.0)));
    match kind {
        0 => {
            let phase = move || {
                field(|entry| match &entry.kind {
                    Kind::Planned { phase, .. } => phase.clone(),
                    _ => None,
                })
            };
            let tool = field(|entry| match &entry.kind {
                Kind::Planned { trail, .. } => Some(trail.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>().join(".")),
                _ => None,
            })
            .unwrap_or_default();
            view! {
                <p class="output__text">
                    {t(ui::notBuilt, lang)}
                    " "
                    {move || match phase().as_deref() {
                        None | Some("Later") => ui::plannedLater.get(lang.get()).to_owned(),
                        Some(phase) => translate(&ui::plannedFor, lang.get(), &[("phase", phase)]),
                    }}
                </p>
                {learn_link(pane, tool, ui::learnAboutTool, false)}
            }
            .into_any()
        }
        1 => analysis_view(pane, entry).into_any(),
        2 => {
            let text = Memo::new(move |_| {
                field(|entry| match &entry.kind {
                    Kind::Note { text, .. } => Some(text.clone()),
                    _ => None,
                })
                .unwrap_or_default()
            });
            let id = field(|entry| Some(entry.id.clone())).unwrap_or_default();
            let is_editing = {
                let id = id.clone();
                Memo::new(move |_| editing.with(|editing| editing.as_deref() == Some(id.as_str())))
            };
            (move || {
                let id = id.clone();
                if is_editing.get() {
                    view! {
                        <NoteEditor
                            pane=pane
                            initial=text.get_untracked()
                            on_save=Callback::new(move |text: String| {
                                edit_note(pane.app, &id, text);
                                editing.set(None);
                            })
                            on_cancel=Callback::new(move |()| editing.set(None))
                        />
                    }
                    .into_any()
                } else {
                    view! {
                        <p class="output__note">{move || text.get()}</p>
                        <button type="button" class="link-button output__edit" on:click=move |_| editing.set(Some(id.clone()))>
                            {t(ui::noteEdit, lang)}
                        </button>
                    }
                    .into_any()
                }
            })
            .into_any()
        }
        _ => {
            let text = move || {
                entry.with(|entry| match entry.as_ref().map(|entry| &entry.0.kind) {
                    Some(Kind::Message { text, vars, .. }) => text.say(lang.get(), vars),
                    _ => String::new(),
                })
            };
            view! { <p class="output__text">{text}</p> }.into_any()
        }
    }
}

/// A link to the Learn article about a tool, and to its formulas when asked, opening in a new tab.
fn learn_link(pane: Pane, tool: String, lead: Localized, formulas: bool) -> impl IntoView {
    let lang = pane.lang;
    move || {
        let lang_now = lang.get();
        let (path, title) = pane.learn_link(&tool, lang_now)?;
        let formulas = formulas.then(|| pane.formula_link(&tool, lang_now)).flatten();
        Some(view! {
            <p class="output__learn">
                {lead.get(lang_now)}
                " "
                <a href=path target="_blank" rel="noopener">
                    {title}
                    <span class="sr-only">" " {ui::opensInNewTab.get(lang_now)}</span>
                </a>
                {formulas
                    .map(|formulas| {
                        view! {
                            " · "
                            <a href=formulas target="_blank" rel="noopener">
                                {ui::formulasLink.get(lang_now)}
                                <span class="sr-only">" " {ui::opensInNewTab.get(lang_now)}</span>
                            </a>
                        }
                    })}
            </p>
        })
    }
}

/// Ctrl+Enter (⌘+Return on a Mac) saves a note; Enter alone starts a new line.
fn is_save_key(event: &web_sys::KeyboardEvent) -> bool {
    event.key() == "Enter" && (event.ctrl_key() || event.meta_key())
}

/// Writing a new note or changing one.
#[component]
fn NoteEditor(pane: Pane, initial: String, on_save: Callback<String>, on_cancel: Callback<()>) -> impl IntoView {
    let lang = pane.lang;
    let text = RwSignal::new(initial);
    let hint_id = pane.id("note-hint");
    let field = NodeRef::<html::Textarea>::new();
    field.on_load(|field| {
        _ = field.focus();
        let end = field.value().encode_utf16().count() as u32;
        _ = field.set_selection_range(end, end);
    });
    let save = move || {
        let value = text.get_untracked();
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            on_save.run(trimmed.to_owned());
        }
    };
    let keys = if pane.mac { "⌘+Return" } else { "Ctrl+Enter" };
    view! {
        <form
            class="note-editor"
            on:submit=move |event| {
                event.prevent_default();
                save();
            }
        >
            <textarea
                node_ref=field
                class="note-editor__text"
                aria-label=t(ui::noteLabel, lang)
                aria-describedby=hint_id.clone()
                placeholder=t(ui::notePlaceholder, lang)
                use:shows=move || text.get()
                rows="3"
                maxlength="20000"
                on:input=move |event| text.set(event_target_value(&event))
                on:keydown=move |event| {
                    if is_save_key(&event) {
                        event.prevent_default();
                        save();
                    } else if event.key() == "Escape" {
                        event.prevent_default();
                        on_cancel.run(());
                    }
                }
            ></textarea>
            <div class="note-editor__actions">
                <span id=hint_id class="note-editor__hint">{move || translate(&ui::noteHint, lang.get(), &[("keys", keys)])}</span>
                <button type="button" class="button" on:click=move |_| on_cancel.run(())>{t(ui::noteCancel, lang)}</button>
                <button type="submit" class="button button--primary" disabled=move || text.with(|text| text.trim().is_empty())>
                    {t(ui::noteSave, lang)}
                </button>
            </div>
        </form>
    }
}

/// An analysis's parts that change as it runs again.
#[derive(Clone, Debug, PartialEq)]
struct AnalysisParts {
    analysis: String,
    title: Text,
    status: Status,
    code: String,
    file_name: String,
    author: Option<String>,
    /// When it ran, or last ran again.
    when: String,
}

/// An analysis in the pane: running, its result, or what went wrong; and its code.
fn analysis_view(pane: Pane, entry: EntryMemo) -> impl IntoView {
    let lang = pane.lang;
    let parts = Memo::new(move |_| {
        entry.with(|entry| {
            let Shared(entry) = entry.as_ref()?;
            let Kind::Analysis { analysis, title, updated_at, status, code, file_name } = &entry.kind else { return None };
            Some(AnalysisParts {
                analysis: analysis.clone(),
                title: title.clone(),
                status: status.clone(),
                code: code.clone(),
                file_name: file_name.clone(),
                author: entry.author.clone(),
                when: updated_at.clone().unwrap_or_else(|| entry.created_at.clone()),
            })
        })
    });
    let id = entry.with_untracked(|entry| entry.as_ref().map(|entry| entry.0.id.clone()).unwrap_or_default());
    let (code_entry, body_entry) = (id.clone(), id.clone());
    let freshness = move || {
        let freshness = pane.freshness.with(|freshness| freshness.get(&id).cloned())?;
        let lang = lang.get();
        let id = id.clone();
        Some(match freshness {
            Freshness::Updating => view! { <p class="output__text output__running">{ui::resultUpdating.get(lang)}</p> }.into_any(),
            Freshness::Changed => {
                let title = parts.with(|parts| parts.as_ref().map(|parts| parts.title.say(lang, &[])).unwrap_or_default());
                view! {
                    <p class="output__stale">
                        {ui::resultChanged.get(lang)}
                        " "
                        <button
                            type="button"
                            class="link-button"
                            title=translate(&ui::resultUpdateTitle, lang, &[("title", &title)])
                            on:click=move |_| super::live::rerun_entry(pane.app, &id)
                        >
                            {ui::resultUpdate.get(lang)}
                        </button>
                    </p>
                }
                .into_any()
            }
            Freshness::Missing(columns) => {
                let columns = columns.iter().map(|name| format!("“{name}”")).collect::<Vec<_>>().join(", ");
                view! { <p class="output__stale">{translate(&ui::resultMissing, lang, &[("columns", &columns)])}</p> }.into_any()
            }
            Freshness::Invalid => view! { <p class="output__stale">{ui::resultInvalid.get(lang)}</p> }.into_any(),
        })
    };
    let status = Memo::new(move |_| parts.with(|parts| parts.as_ref().map(|parts| (parts.status.clone(), parts.analysis.clone()))));
    let state = move || {
        let (status, analysis) = status.get()?;
        Some(match status {
            Status::Running => view! { <p class="output__text output__running">{t(ui::analysisRunning, lang)}</p> }.into_any(),
            Status::Failed { reason, message } => view! {
                <p class="output__text output__failure" role="alert">
                    {move || match reason.as_str() {
                        "start" => translate(&ui::analysisStartFailed, lang.get(), &[("message", &message)]),
                        "python" => translate(&ui::analysisPythonFailed, lang.get(), &[("message", &engine_error(&message, lang.get()))]),
                        "interrupted" => ui::analysisInterrupted.get(lang.get()).to_owned(),
                        _ => ui::analysisBadResult.get(lang.get()).to_owned(),
                    }}
                </p>
            }
            .into_any(),
            Status::Done(result) => result_body(pane, body_entry.clone(), result, analysis).into_any(),
        })
    };
    view! {
        {freshness}
        {state}
        <ShowCode pane=pane parts=parts entry=code_entry />
    }
}

/// The language Show code shows: the Python that reproduces a result, or the Rust that computed it.
#[derive(Clone, Copy, PartialEq)]
enum CodeLanguage {
    Python,
    Rust,
}

/// The engine's own Rust for Show code, from the build's settings: the program that runs it on a
/// result's input, and the files of each command.
struct RustSource {
    revision: Option<String>,
    /// For a command: each file's path in the repository and where the site keeps it.
    files: Vec<(String, String)>,
}

fn rust_source(app: App, command: &str) -> RustSource {
    let settings = app.env.with_value(|env| env.rust_source.clone());
    let get = |value: &JsValue, key: &str| Reflect::get(value, &key.into()).unwrap_or(JsValue::UNDEFINED);
    let revision = get(&settings, "revision").as_string();
    let commands = get(&settings, "commands");
    let urls = get(&settings, "files");
    let files = if commands.is_object() { get(&commands, command) } else { JsValue::UNDEFINED };
    let files = files
        .dyn_into::<js_sys::Array>()
        .map(|files| {
            files
                .iter()
                .filter_map(|path| path.as_string())
                .filter_map(|path| get(&urls, &path).as_string().map(|url| (path, url)))
                .collect()
        })
        .unwrap_or_default();
    RustSource { revision, files }
}

/// One file of the engine's source, read when it is first opened.
#[component]
fn SourceFile(pane: Pane, path: String, url: String) -> impl IntoView {
    let lang = pane.lang;
    // None while loading, then the text or a failure.
    let text = RwSignal::new(None::<Result<String, ()>>);
    let started = StoredValue::new(false);
    let on_toggle = move |event: leptos::ev::Event| {
        let open =
            event.target().and_then(|target| target.dyn_into::<web_sys::HtmlDetailsElement>().ok()).is_some_and(|details| details.open());
        if !open || started.get_value() {
            return;
        }
        started.set_value(true);
        let url = url.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let loaded = super::examples::fetch_text(&url).await.map_err(|_| ());
            if loaded.is_err() {
                // Opened again, it tries again.
                _ = started.try_set_value(false);
            }
            _ = text.try_set(Some(loaded));
        });
    };
    let name = path.trim_start_matches("crates/").to_owned();
    let label = name.clone();
    view! {
        <details class="code__source" on:toggle=on_toggle>
            <summary>{name}</summary>
            {move || match text.get() {
                None => view! { <p class="code__note">{t(ui::rustLoading, lang)}</p> }.into_any(),
                Some(Err(())) => view! { <p class="code__note" role="alert">{t(ui::rustLoadFailed, lang)}</p> }.into_any(),
                Some(Ok(source)) => view! {
                    <pre class="code__block" tabindex="0" aria-label=label.clone()>
                        <code>{source}</code>
                    </pre>
                }
                .into_any(),
            }}
        </details>
    }
}

#[component]
fn ShowCode(pane: Pane, parts: Memo<Option<AnalysisParts>>, entry: String) -> impl IntoView {
    let lang = pane.lang;
    let code = move || parts.with(|parts| parts.as_ref().map(|parts| parts.code.clone()).unwrap_or_default());
    let file_name = move || parts.with_untracked(|parts| parts.as_ref().map(|parts| parts.file_name.clone()).unwrap_or_default());
    let id = pane.id("code");
    let open = RwSignal::new(false);
    let language = RwSignal::new(CodeLanguage::Python);
    // The Rust program and the engine's files, worked out when the Rust is shown.
    let rust = RwSignal::new(None::<(Option<String>, Vec<(String, String)>)>);
    let entry = StoredValue::new(entry);
    let show_rust = move || {
        let (command, input) = match entry.with_value(|entry| super::live::engine_input(pane.app, entry)) {
            Some((command, input)) => (command, Some(input)),
            // Without the input, the files still show, by the analysis's own command.
            None => (parts.with_untracked(|parts| parts.as_ref().map(|parts| parts.analysis.clone()).unwrap_or_default()), None),
        };
        let source = rust_source(pane.app, &command);
        let program = input.map(|input| rust_program(&command, &input, source.revision.as_deref()));
        rust.set(Some((program, source.files)));
        language.set(CodeLanguage::Rust);
    };
    let shown = move || match language.get() {
        CodeLanguage::Python => Some(code()),
        CodeLanguage::Rust => rust.with(|rust| rust.as_ref().and_then(|(program, _)| program.clone())),
    };
    let copied = RwSignal::new(None::<bool>);
    // The note that the code was copied goes after two seconds.
    let timer = StoredValue::new_local(None::<TimeoutHandle>);
    let set_copied = move |value: bool| {
        // The entry may have gone while the clipboard was busy, taking these with it.
        if copied.try_set(Some(value)).is_some() {
            return;
        }
        if let Some(previous) = timer.try_get_value().flatten() {
            previous.clear();
        }
        _ = timer.try_set_value(set_timeout_with_handle(move || _ = copied.try_set(None), std::time::Duration::from_millis(2000)).ok());
    };
    on_cleanup(move || {
        if let Some(previous) = timer.get_value() {
            previous.clear();
        }
    });
    let copy = move |_| {
        let Some(text) = shown() else { return };
        let promise = window().navigator().clipboard().write_text(&text);
        wasm_bindgen_futures::spawn_local(async move {
            let ok = wasm_bindgen_futures::JsFuture::from(promise).await.is_ok();
            set_copied(ok);
        });
    };
    let script = move |_| match language.get_untracked() {
        CodeLanguage::Python => download(&code(), "text/x-python", &file_name()),
        CodeLanguage::Rust => {
            if let Some(program) = shown() {
                download(&program, "text/x-rust", "main.rs");
            }
        }
    };
    let save_notebook = move |_| {
        let lang = lang.get_untracked();
        let Some(parts) = parts.get_untracked() else { return };
        let result = NotebookResult { title: parts.title.say(lang, &[]), author: parts.author, when: parts.when, code: parts.code };
        // Times in the notebook are local, as the browser's clock keeps them.
        let offset = -js_sys::Date::new_0().get_timezone_offset();
        download(&notebook(&[result], lang, None, offset), "application/x-ipynb+json", &notebook_name(&parts.file_name));
    };
    let controls = id.clone();
    // Edit settings opens the command's dialog with the result's own; once it has a result to change.
    let editable = Memo::new(move |_| {
        parts
            .with(|parts| parts.as_ref().is_some_and(|parts| parts.status != Status::Running && super::remember::editable(&parts.analysis)))
    });
    let edit_label = move || {
        let title = parts.with(|parts| parts.as_ref().map(|parts| parts.title.say(lang.get(), &[])).unwrap_or_default());
        translate(&pf::editSettingsOf, lang.get(), &[("title", &title)])
    };
    view! {
        <div class="code">
            <div class="code__actions">
                {move || {
                    editable
                        .get()
                        .then(|| {
                            view! {
                                <button
                                    type="button"
                                    class="link-button code__edit"
                                    title=edit_label
                                    on:click=move |_| entry.with_value(|entry| super::remember::edit(pane.app, entry))
                                >
                                    {t(pf::editSettings, lang)}
                                </button>
                            }
                        })
                }}
                <button
                    type="button"
                    class="link-button"
                    aria-expanded=move || open.get().to_string()
                    aria-controls=move || open.get().then(|| controls.clone())
                    on:click=move |_| open.update(|open| *open = !*open)
                >
                    {move || if open.get() { ui::hideCode.get(lang.get()) } else { ui::showCode.get(lang.get()) }}
                </button>
                {move || {
                    open.get()
                        .then(|| {
                            view! {
                                <span class="code__languages" role="group" aria-label=t(ui::codeLanguage, lang)>
                                    <button
                                        type="button"
                                        class="link-button"
                                        aria-pressed=move || (language.get() == CodeLanguage::Python).to_string()
                                        on:click=move |_| language.set(CodeLanguage::Python)
                                    >
                                        "Python"
                                    </button>
                                    <button
                                        type="button"
                                        class="link-button"
                                        aria-pressed=move || (language.get() == CodeLanguage::Rust).to_string()
                                        on:click=move |_| show_rust()
                                    >
                                        "Rust"
                                    </button>
                                </span>
                                {move || {
                                    shown()
                                        .is_some()
                                        .then(|| {
                                            view! {
                                                <button type="button" class="link-button" on:click=copy>
                                                    {move || {
                                                        if copied.get() == Some(true) { ui::codeCopied.get(lang.get()) } else { ui::copyCode.get(lang.get()) }
                                                    }}
                                                </button>
                                                <button type="button" class="link-button" on:click=script>
                                                    {move || match language.get() {
                                                        CodeLanguage::Python => ui::downloadCode.get(lang.get()),
                                                        CodeLanguage::Rust => ui::downloadRust.get(lang.get()),
                                                    }}
                                                </button>
                                            }
                                        })
                                }}
                                {move || {
                                    (language.get() == CodeLanguage::Python)
                                        .then(|| {
                                            view! {
                                                <button type="button" class="link-button" title=t(ui::downloadNotebookTitle, lang) on:click=save_notebook>
                                                    {t(ui::downloadNotebook, lang)}
                                                </button>
                                            }
                                        })
                                }}
                            }
                        })
                }}
                <span class="sr-only" role="status">
                    {move || match copied.get() {
                        None => "",
                        Some(true) => ui::codeCopied.get(lang.get()),
                        Some(false) => ui::codeCopyFailed.get(lang.get()),
                    }}
                </span>
            </div>
            {move || {
                open.get()
                    .then(|| {
                        let body = match language.get() {
                            CodeLanguage::Python => view! {
                                <p class="code__note">{t(ui::codeNote, lang)}</p>
                                <pre class="code__block" tabindex="0" aria-label=t(ui::codeLabel, lang)>
                                    <code>{code}</code>
                                </pre>
                            }
                            .into_any(),
                            CodeLanguage::Rust => {
                                let (program, files) = rust.get().unwrap_or_default();
                                view! {
                                    <p class="code__note">{t(ui::rustNote, lang)}</p>
                                    {match program {
                                        Some(program) => view! {
                                            <pre class="code__block" tabindex="0" aria-label=t(ui::rustLabel, lang)>
                                                <code>{program}</code>
                                            </pre>
                                        }
                                        .into_any(),
                                        None => view! { <p class="code__note">{t(ui::rustNoProgram, lang)}</p> }.into_any(),
                                    }}
                                    {(!files.is_empty())
                                        .then(|| {
                                            view! {
                                                <p class="code__sources">{t(ui::rustSources, lang)}</p>
                                                {files
                                                    .into_iter()
                                                    .map(|(path, url)| view! { <SourceFile pane=pane path=path url=url /> })
                                                    .collect_view()}
                                            }
                                        })}
                                }
                                .into_any()
                            }
                        };
                        view! { <div id=id.clone()>{body}</div> }
                    })
            }}
        </div>
    }
}

/// A finished result: its tables, graphs and reading, in the reader's language and numbers.
fn result_body(pane: Pane, id: String, result: Value, analysis: String) -> impl IntoView {
    let result = AnalysisResult::from_value(&result).ok().map(Arc::new);
    let source = result.clone().map(|result| Source::new(pane.app, id, result));
    move || {
        let Some(view) = result.as_ref().map(|result| Arc::new(result_view(result, pane.regional.get(), pane.lang.get()))) else {
            return view! { <p class="output__text output__failure" role="alert">{t(ui::analysisBadResult, pane.lang)}</p> }.into_any();
        };
        let ResultView { tables, graphs, .. } = &*view;
        view! {
            {tables.iter().map(|table| stats_table(pane.lang, table.clone())).collect_view()}
            {graphs.iter().zip(std::iter::repeat(source)).map(|(graph, source)| graph_view(graph.clone(), source)).collect_view()}
            {explanation(pane, view.clone(), analysis.clone())}
        }
        .into_any()
    }
}

/// A results table: the first column names the rows; headings with a meaning explain it on hover.
pub(super) fn stats_table(lang: RwSignal<Lang>, view: ViewTable) -> impl IntoView {
    let ViewTable { table, titles, caption } = view;
    let label = caption.clone().unwrap_or_else(|| results::analysisTable.get(lang.get_untracked()).to_owned());
    let numeric = table.numeric.clone();
    view! {
        <div class="stats" role="region" aria-label=label tabindex="0">
            <table class="stats__table">
                {caption.map(|caption| view! { <caption class="stats__caption">{caption}</caption> })}
                <thead>
                    <tr>
                        {table
                            .head
                            .iter()
                            .enumerate()
                            .map(|(i, head)| {
                                let title = titles.as_ref().and_then(|titles| titles.get(i).cloned().flatten());
                                view! {
                                    <th scope="col">
                                        {match title {
                                            Some(title) => view! { <abbr title=title>{head.clone()}</abbr> }.into_any(),
                                            None => head.clone().into_any(),
                                        }}
                                    </th>
                                }
                            })
                            .collect_view()}
                    </tr>
                </thead>
                <tbody>
                    {table
                        .rows
                        .into_iter()
                        .map(|row| {
                            let mut cells = row.into_iter();
                            let first = cells.next().unwrap_or_default();
                            view! {
                                <tr>
                                    <th scope="row">{first}</th>
                                    {cells
                                        .enumerate()
                                        .map(|(i, cell)| {
                                            let numeric = numeric.get(i + 1) == Some(&true);
                                            let long = !numeric && is_long(&cell);
                                            view! { <td class=(!numeric).then_some("stats__text") class:stats__long=long>{cell}</td> }
                                        })
                                        .collect_view()}
                                </tr>
                            }
                        })
                        .collect_view()}
                </tbody>
            </table>
        </div>
    }
}

/// A graph in the app's colors, in pieces when it has them so each scales on its own; with how to read it.
pub(super) fn graph_view(graph: ViewGraph, source: Option<Source>) -> impl IntoView {
    let pieces = if graph.parts.is_empty() { vec![graph.drawing] } else { graph.parts };
    let picture = |piece: &Drawing| {
        // drawing_to_svg escapes every piece of text it writes.
        let svg = drawing_to_svg(piece, &APP_PALETTE);
        view! { <div class="chart__picture" style=format!("max-width: {0}px; --chart-width: {0}px;", piece.width) inner_html=svg></div> }
            .into_any()
    };
    let pieces = match source {
        Some(source) => super::brush::graph(source, graph.title.clone(), pieces, picture),
        None => pieces.iter().map(picture).collect_view().into_any(),
    };
    view! {
        <figure class="chart">
            {pieces}
            {graph.key.map(|key| {
                view! {
                    <figcaption class="chart__key">
                        <strong>{format!("{}.", graph.title)}</strong>
                        " "
                        {key}
                    </figcaption>
                }
            })}
        </figure>
    }
}

/// Whether the reader keeps a section open, remembered in this browser for the next results.
fn remembered_open(key: &str, initial: bool) -> (RwSignal<bool>, impl Fn(web_sys::Event) + Copy) {
    let storage_key: &'static str = match key {
        "plain" => "statlab.open.plain",
        "explain" => "statlab.open.explain",
        _ => "statlab.open.glossary",
    };
    let storage = || window().local_storage().ok().flatten();
    let stored = storage().and_then(|storage| storage.get_item(storage_key).ok().flatten());
    let open = RwSignal::new(stored.map_or(initial, |stored| stored == "1"));
    let on_toggle = move |event: web_sys::Event| {
        let next = event
            .current_target()
            .and_then(|target| target.dyn_into::<web_sys::HtmlDetailsElement>().ok())
            .is_some_and(|details| details.open());
        open.set(next);
        // Private windows may refuse storage; the section still opens and closes.
        if let Some(storage) = storage() {
            _ = storage.set_item(storage_key, if next { "1" } else { "0" });
        }
    };
    (open, on_toggle)
}

/// What the results say twice, in plain words and in the details, what each term means, and where to learn more.
fn explanation(pane: Pane, view: Arc<ResultView>, analysis: String) -> impl IntoView {
    let lang = pane.lang;
    let (plain_open, on_plain) = remembered_open("plain", true);
    // With no plain words (a result saved before them), the details open as the reading used to.
    let (explain_open, on_explain) = remembered_open("explain", view.plain.is_empty());
    let (glossary_open, on_glossary) = remembered_open("glossary", false);
    let plain = (!view.plain.is_empty()).then(|| {
        let paragraphs = view.plain.clone();
        view! {
            <details class="explain__section explain__section--plain" prop:open=move || plain_open.get() on:toggle=on_plain>
                <summary>{t(ui::plainTitle, lang)}</summary>
                {paragraphs.into_iter().map(|paragraph| view! { <p class="explain__text">{paragraph}</p> }).collect_view()}
            </details>
        }
    });
    let explain = (!view.explain.is_empty() || !view.details.is_empty()).then(|| {
        let paragraphs: Vec<String> = view.explain.iter().chain(&view.details).cloned().collect();
        view! {
            <details class="explain__section" prop:open=move || explain_open.get() on:toggle=on_explain>
                <summary>{t(ui::explainTitle, lang)}</summary>
                {paragraphs.into_iter().map(|paragraph| view! { <p class="explain__text">{paragraph}</p> }).collect_view()}
            </details>
        }
    });
    let glossary = (!view.glossary.is_empty()).then(|| {
        let entries = view.glossary.clone();
        view! {
            <details class="explain__section" prop:open=move || glossary_open.get() on:toggle=on_glossary>
                <summary>{t(results::glossaryTitle, lang)}</summary>
                <dl class="explain__glossary">
                    {entries
                        .into_iter()
                        .map(|entry| {
                            view! {
                                <div>
                                    <dt>{entry.term}</dt>
                                    <dd>{entry.text}</dd>
                                </div>
                            }
                        })
                        .collect_view()}
                </dl>
            </details>
        }
    });
    view! {
        <div class="explain">
            {plain}
            {explain}
            {glossary}
            {learn_link(pane, analysis, ui::learnMore, true)}
        </div>
    }
}
