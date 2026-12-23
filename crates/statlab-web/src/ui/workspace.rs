//! The project workspace (P4): the Project menu's commands, the workspace pane beside the Output and
//! the worksheet (the roadmap as a row of phases, and for the phase chosen its tollgate, its tools,
//! the analyses attached to it and the analyses it usually needs), and the New workspace and Tollgate
//! review dialogs. The tool editor is `workspace_tool.rs`. Everything here is drawn from
//! statlab-data's roadmaps and tool definitions, so a new roadmap or tool needs no change here.
//!
//! The workspace itself is the app's (`App::workspace`, saved in the project file and autosaved);
//! every change goes through `App::set_workspace`, so it marks the project unsaved and autosaves
//! like any other edit.

use std::any::Any;
use std::sync::Arc;

use leptos::html;
use leptos::prelude::*;
use statlab_data::json::{self, Js};
use statlab_data::workspace::{
    self as wsp, Family, PhaseDef, Roadmap, ToolDef, Words, link_entry, new_workspace, roadmap, roadmaps, tool, tools, update_phase,
    with_field, workspace_tools,
};
use statlab_report::examples::menus::command_title;
use statlab_report::i18n::workspace as words;
use statlab_report::i18n::{Lang, Localized, plural, strings as ui, translate};
use wasm_bindgen::JsCast;

use super::app::{App, command_phase, now_iso};
use super::dialog::{Content, show};
use super::tools::shows;

/// The workspace as the pane follows it: the same allocation is the same workspace.
#[derive(Clone, Debug)]
pub(crate) struct Shared(pub Arc<Js>);

impl PartialEq for Shared {
    fn eq(&self, other: &Shared) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// The workspace, followed.
pub(crate) fn followed(app: App) -> Memo<Shared> {
    Memo::new(move |_| app.output.with(|output| Shared(Arc::clone(&output.workspace))))
}

pub(crate) fn code(lang: Lang) -> &'static str {
    if lang == Lang::Es { "es" } else { "en" }
}

/// A roadmap's or tool's words in a language.
pub(crate) fn say(words: Words, lang: Lang) -> &'static str {
    words.get(code(lang))
}

fn tr(text: &Localized, lang: Lang, vars: &[(&str, &str)]) -> String {
    translate(text, lang, vars)
}

/// A fresh id for the page's elements.
pub(crate) fn next_id(app: App, prefix: &str) -> String {
    app.with_shell(|shell| {
        shell.next_id += 1;
        format!("{prefix}{}", shell.next_id)
    })
}

/// Whether the project has a workspace.
pub(crate) fn has_workspace(app: App) -> bool {
    !wsp::is_empty(&app.workspace())
}

/// The phases' saved state.
pub(crate) fn phases(workspace: &Js) -> &[Js] {
    json::array(workspace.get("phases")).unwrap_or_default()
}

fn phase_state<'a>(workspace: &'a Js, id: &str) -> Option<&'a Js> {
    phases(workspace).iter().find(|phase| json::text(phase.get("id")) == Some(id))
}

/// The current phase's id.
pub(crate) fn current(workspace: &Js) -> String {
    json::text(workspace.get("current")).unwrap_or_default().to_owned()
}

/// Whether the workspace's roadmap has a phase of this id.
pub(crate) fn has_phase(workspace: &Js, id: &str) -> bool {
    wsp::workspace_roadmap(workspace).is_some_and(|map| map.phases.iter().any(|phase| phase.id == id))
}

fn is_passed(workspace: &Js, id: &str) -> bool {
    phase_state(workspace, id).and_then(|phase| json::text(phase.get("status"))) == Some("passed")
}

fn field_text(item: Option<&Js>, key: &str) -> String {
    json::text(json::get(item, key)).unwrap_or_default().to_owned()
}

/// The phase the pane shows: the one chosen, or the current one.
fn viewed(app: App, workspace: &Js) -> Option<&'static PhaseDef> {
    let map = wsp::workspace_roadmap(workspace)?;
    let chosen = app.ws_phase.get_untracked();
    let find = |id: &str| map.phases.iter().find(|phase| phase.id == id);
    chosen.as_deref().and_then(find).or_else(|| find(&current(workspace))).or_else(|| map.phases.first())
}

/// The Project menu's command for a tool: `project.<family>.<kind>`.
pub(crate) fn menu_id(def: &ToolDef) -> String {
    format!("project.{}.{}", def.family.id(), def.kind)
}

fn tool_for_command(id: &str) -> Option<&'static ToolDef> {
    tools().find(|def| menu_id(def) == id)
}

/// A Project menu command; false when `id` is not one.
pub(crate) fn command(app: App, id: &str) -> bool {
    match id {
        "project.new" => new_dialog(app, None),
        "project.workspace" => {
            if has_workspace(app) {
                app.ws_open.update(|open| *open = !*open);
            } else {
                new_dialog(app, None);
            }
        }
        "project.tollgate" => {
            let workspace = app.workspace();
            if wsp::is_empty(&workspace) {
                new_dialog(app, None);
            } else {
                app.ws_open.set(true);
                review(app, current(&workspace));
            }
        }
        // The storyboard's own sections come with the report; until then File › Report holds them.
        "project.storyboard" => super::report_dialog::open(app),
        _ => {
            let Some(def) = tool_for_command(id) else { return false };
            if has_workspace(app) {
                add_tool(app, def.kind, &current(&app.workspace()));
            } else {
                new_dialog(app, Some(def.kind));
            }
        }
    }
    true
}

/// Add a tool of a kind to a phase, named in the interface's language, and open it.
pub(crate) fn add_tool(app: App, kind: &str, phase: &str) {
    let Some(def) = tool(kind) else { return };
    let title = say(def.name, app.lang.get_untracked());
    let Some((next, id)) = wsp::add_tool(&app.workspace(), kind, phase, title, &now_iso()) else { return };
    app.set_workspace(next);
    app.ws_phase.set(Some(phase.to_owned()));
    app.ws_open.set(true);
    super::workspace_tool::open(app, &id);
}

/// Today's date in the computer's time zone, as a date field writes it (YYYY-MM-DD).
pub(crate) fn today() -> String {
    let now = js_sys::Date::new_0();
    format!("{:04}-{:02}-{:02}", now.get_full_year(), now.get_month() + 1, now.get_date())
}

/// Move focus to the element with this id once it is drawn.
pub(crate) fn focus_later(id: String) {
    leptos::prelude::set_timeout(
        move || {
            if let Some(element) = document().get_element_by_id(&id).and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok()) {
                _ = element.focus();
            }
        },
        std::time::Duration::ZERO,
    );
}

/// Move focus to the first element `selector` finds, once the pane is drawn again.
fn focus_selector_later(selector: String) {
    leptos::prelude::set_timeout(
        move || {
            let found = document().query_selector(&selector).ok().flatten();
            if let Some(element) = found.and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok()) {
                _ = element.focus();
            }
        },
        std::time::Duration::from_millis(30),
    );
}

/// Move focus to the pane's chosen phase once it is drawn.
fn focus_selected_phase() {
    focus_selector_later(".projectpane .stepper__step[aria-selected='true']".to_owned());
}

/// Move focus to a tool's open button in the pane once it is drawn. Tool ids are letters, digits,
/// `-` and `_` (`is_id`), so they need no escaping in the selector.
fn focus_tool_later(tool_id: &str) {
    if wsp::is_id(tool_id) {
        focus_selector_later(format!(".projectpane .projectpane__open[data-tool='{tool_id}']"));
    }
}

// ---- Project › New workspace ----------------------------------------------------------------

/// Choose a roadmap and start a workspace on it, asking before one that exists is replaced; `then`
/// is a tool to add to its first phase.
pub(crate) fn new_dialog(app: App, then: Option<&'static str>) {
    let owner = app.new_owner();
    let id = next_id(app, "newws");
    let existing = {
        let workspace = app.workspace();
        wsp::workspace_roadmap(&workspace).map(|map| (map, workspace_tools(&workspace).len()))
    };
    let (chosen, confirming) = owner.with(|| (RwSignal::new(existing.map_or("dmaic", |(map, _)| map.id)), RwSignal::new(false)));
    let replace_id = format!("{id}-replace");
    let create = {
        let replace_id = replace_id.clone();
        move || {
            if existing.is_some() && !confirming.get_untracked() {
                confirming.set(true);
                focus_later(replace_id.clone());
                return;
            }
            let roadmap_id = chosen.get_untracked();
            app.close("workspace-new");
            let Some(next) = new_workspace(roadmap_id) else { return };
            app.set_workspace(next);
            app.ws_phase.set(None);
            app.ws_removed.set(None);
            app.ws_open.set(true);
            if let Some(kind) = then
                && let Some(first) = roadmap(roadmap_id).and_then(|map| map.phases.first())
            {
                add_tool(app, kind, first.id);
            }
        }
    };
    let form_id = format!("{id}-form");
    let lang = app.lang;
    let body = {
        let form_id = form_id.clone();
        let id = id.clone();
        Box::new(move || {
            let choices = roadmaps()
                .iter()
                .map(|map| {
                    let (input_id, hint_id) = (format!("{id}-{}", map.id), format!("{id}-{}-hint", map.id));
                    let map_id = map.id;
                    view! {
                        <div class="roadmaps__choice">
                            <label class="roadmaps__label">
                                <input
                                    type="radio"
                                    id=input_id
                                    name=format!("{id}-roadmap")
                                    value=map_id
                                    aria-describedby=hint_id.clone()
                                    prop:checked=move || chosen.get() == map_id
                                    on:change=move |_| {
                                        chosen.set(map_id);
                                        confirming.set(false);
                                    }
                                />
                                <span class="roadmaps__name">{move || say(map.name, lang.get())}</span>
                            </label>
                            <span id=hint_id class="field__hint roadmaps__hint">
                                {move || {
                                    let lang = lang.get();
                                    let names: Vec<&str> = map.phases.iter().map(|phase| say(phase.name, lang)).collect();
                                    format!("{} {}", say(map.purpose, lang), tr(&words::roadmapPhases, lang, &[("phases", &names.join(" · "))]))
                                }}
                            </span>
                        </div>
                    }
                })
                .collect_view();
            view! {
                <form
                    id=form_id
                    class="tool roadmaps"
                    on:submit=move |event| {
                        event.prevent_default();
                        create();
                    }
                >
                    {then.and_then(tool).map(|def| {
                        view! { <p class="roadmaps__intro">{move || tr(&words::newForTool, lang.get(), &[("tool", say(def.name, lang.get()))])}</p> }
                    })}
                    <p class="roadmaps__intro">{move || words::newIntro.get(lang.get())}</p>
                    <fieldset class="field field--radios roadmaps__list">
                        <legend class="field__label">{move || words::roadmap.get(lang.get())}</legend>
                        {choices}
                    </fieldset>
                    {move || {
                        (confirming.get())
                            .then(|| {
                                existing.map(|(map, count)| {
                                    let lang = lang.get();
                                    let tools = tr(&plural(count as f64, words::toolCountOne, words::toolCountMany), lang, &[("count", &count.to_string())]);
                                    view! {
                                        <p class="tool__refusal" role="alert">
                                            {tr(&words::replaceWarning, lang, &[("roadmap", say(map.name, lang)), ("tools", &tools)])}
                                        </p>
                                    }
                                })
                            })
                    }}
                </form>
            }
            .into_any()
        }) as Box<dyn FnOnce() -> AnyView>
    };
    let footer = Box::new(move || {
        view! {
            <button type="button" class="button" on:click=move |_| app.close("workspace-new")>{move || words::cancel.get(lang.get())}</button>
            <button type="submit" form=form_id id=replace_id class="button button--primary">
                {move || if confirming.get() { words::replace.get(lang.get()) } else { words::create.get(lang.get()) }}
            </button>
        }
        .into_any()
    }) as Box<dyn FnOnce() -> AnyView>;
    show(
        app,
        "workspace-new",
        owner,
        Content {
            title: Box::new(move || words::newTitle.get(lang.get()).to_owned()),
            class: "dialog--wide",
            focus_field: true,
            body,
            footer: Some(footer),
            on_close: std::rc::Rc::new(move || app.close("workspace-new")),
        },
    );
}

// ---- Project › Tollgate review --------------------------------------------------------------

/// A phase's state with its review's answers.
fn reviewed(phase: &Js, checks: &[bool], notes: &str, by: &str, at: &str, status: Option<&str>) -> Js {
    let mut next = with_field(phase, "checks", Js::Array(checks.iter().map(|&checked| Js::Bool(checked)).collect()));
    next = with_field(&next, "notes", Js::String(notes.to_owned()));
    next = with_field(&next, "signedBy", Js::String(by.to_owned()));
    next = with_field(&next, "signedAt", Js::String(at.to_owned()));
    if let Some(status) = status {
        next = with_field(&next, "status", Js::String(status.to_owned()));
    }
    next
}

/// The phase that becomes current once `passed` passes (`phases::next_current`).
fn next_current(map: &Roadmap, workspace: &Js, passed: &str) -> String {
    let at = map.phases.iter().position(|phase| phase.id == passed).unwrap_or(0);
    let done: Vec<bool> = map.phases.iter().map(|phase| is_passed(workspace, phase.id)).collect();
    map.phases[crate::phases::next_current(&done, at)].id.to_owned()
}

/// The tollgate review of a phase: its checklist, notes, the reviewer and the date; pass it (the
/// next open phase becomes current) or, once passed, reopen it.
pub(crate) fn review(app: App, phase_id: String) {
    let workspace = app.workspace();
    let Some(map) = wsp::workspace_roadmap(&workspace) else { return };
    let Some(def) = map.phases.iter().find(|phase| phase.id == phase_id) else { return };
    let saved = phase_state(&workspace, def.id).cloned();
    let passed = is_passed(&workspace, def.id);
    let owner = app.new_owner();
    let id = next_id(app, "review");
    let lang = app.lang;
    let saved_checks: Vec<bool> = json::array(json::get(saved.as_ref(), "checks"))
        .unwrap_or_default()
        .iter()
        .map(|value| matches!(value, Js::Bool(true)))
        .chain(std::iter::repeat(false))
        .take(def.checklist.len())
        .collect();
    let by = Some(field_text(saved.as_ref(), "signedBy")).filter(|name| !name.is_empty()).unwrap_or_else(|| app.author.get_untracked());
    let at = Some(field_text(saved.as_ref(), "signedAt")).filter(|date| !date.is_empty()).unwrap_or_else(today);
    let (checks, notes, reviewer, date) = owner
        .with(|| (RwSignal::new(saved_checks), RwSignal::new(field_text(saved.as_ref(), "notes")), RwSignal::new(by), RwSignal::new(at)));
    // Write the answers, and pass or reopen the phase.
    let write = move |status: Option<&'static str>| {
        let workspace = app.workspace();
        let (checks, notes, by, at) = (checks.get_untracked(), notes.get_untracked(), reviewer.get_untracked(), date.get_untracked());
        let mut next = update_phase(&workspace, def.id, |phase| reviewed(phase, &checks, &notes, by.trim(), at.trim(), status));
        match status {
            Some("passed") => {
                let current = next_current(map, &next, def.id);
                next = with_field(&next, "current", Js::String(current.clone()));
                app.ws_phase.set(Some(current));
            }
            Some(_) => {
                next = with_field(&next, "current", Js::String(def.id.to_owned()));
                app.ws_phase.set(Some(def.id.to_owned()));
            }
            None => {}
        }
        app.close("workspace-review");
        app.set_workspace(next);
        // The phase's panel is drawn again, so focus goes to the phase now shown, once the dialog
        // has given it back.
        if status.is_some() {
            focus_selected_phase();
        }
    };
    let form_id = format!("{id}-form");
    let body = {
        let (form_id, id) = (form_id.clone(), id.clone());
        Box::new(move || {
            let questions = def
                .checklist
                .iter()
                .enumerate()
                .map(|(index, question)| {
                    let input_id = format!("{id}-check{index}");
                    view! {
                        <div class="field field--check">
                            <input
                                type="checkbox"
                                id=input_id.clone()
                                prop:checked=move || checks.with(|checks| checks.get(index).copied().unwrap_or(false))
                                on:change=move |event| {
                                    let checked = event_target_checked(&event);
                                    checks.update(|checks| {
                                        if let Some(slot) = checks.get_mut(index) {
                                            *slot = checked;
                                        }
                                    });
                                }
                            />
                            <label for=input_id>{move || say(*question, lang.get())}</label>
                        </div>
                    }
                })
                .collect_view();
            let total = def.checklist.len();
            let [notes_id, notes_hint, reviewer_id, date_id] =
                ["notes", "notes-hint", "reviewer", "date"].map(|part| format!("{id}-{part}"));
            view! {
                <form
                    id=form_id
                    class="tool review"
                    on:submit=move |event| {
                        event.prevent_default();
                        write(if passed { None } else { Some("passed") });
                    }
                >
                    <p class="review__approves">{move || tr(&words::reviewApproves, lang.get(), &[("output", say(def.tollgate, lang.get()))])}</p>
                    <fieldset class="field review__checklist">
                        <legend class="field__label">{move || words::checklist.get(lang.get())}</legend>
                        {questions}
                        <p class="field__hint" role="status">
                            {move || {
                                let open = checks.with(|checks| checks.iter().filter(|checked| !**checked).count());
                                (open > 0).then(|| tr(&words::unticked, lang.get(), &[("count", &open.to_string()), ("total", &total.to_string())]))
                            }}
                        </p>
                    </fieldset>
                    <div class="field">
                        <label for=notes_id.clone() class="field__label">{move || words::notes.get(lang.get())}</label>
                        <textarea
                            id=notes_id
                            rows="4"
                            aria-describedby=notes_hint.clone()
                            use:shows=move || notes.get()
                            on:input=move |event| notes.set(event_target_value(&event))
                        ></textarea>
                        <span id=notes_hint class="field__hint">{move || words::notesHint.get(lang.get())}</span>
                    </div>
                    <div class="tool__row">
                        <div class="field">
                            <label for=reviewer_id.clone() class="field__label">{move || words::reviewer.get(lang.get())}</label>
                            <input
                                id=reviewer_id
                                maxlength="200"
                                autocomplete="name"
                                use:shows=move || reviewer.get()
                                on:input=move |event| reviewer.set(event_target_value(&event))
                            />
                        </div>
                        <div class="field">
                            <label for=date_id.clone() class="field__label">{move || words::reviewDate.get(lang.get())}</label>
                            <input
                                id=date_id
                                type="date"
                                use:shows=move || date.get()
                                on:input=move |event| date.set(event_target_value(&event))
                            />
                        </div>
                    </div>
                </form>
            }
            .into_any()
        }) as Box<dyn FnOnce() -> AnyView>
    };
    let footer = Box::new(move || {
        view! {
            <button type="button" class="button" on:click=move |_| app.close("workspace-review")>{move || words::cancel.get(lang.get())}</button>
            <button type="button" class="button" on:click=move |_| write(None)>{move || words::save.get(lang.get())}</button>
            {if passed {
                view! {
                    <button type="button" class="button button--primary" on:click=move |_| write(Some("open"))>
                        {move || words::reopen.get(lang.get())}
                    </button>
                }
                .into_any()
            } else {
                view! { <button type="submit" form=form_id class="button button--primary">{move || words::pass.get(lang.get())}</button> }.into_any()
            }}
        }
        .into_any()
    }) as Box<dyn FnOnce() -> AnyView>;
    show(
        app,
        "workspace-review",
        owner,
        Content {
            title: Box::new(move || tr(&words::reviewTitle, lang.get(), &[("phase", say(def.name, lang.get()))])),
            class: "",
            focus_field: true,
            body,
            footer: Some(footer),
            on_close: std::rc::Rc::new(move || app.close("workspace-review")),
        },
    );
}

// ---- The pane ---------------------------------------------------------------------------------

/// Scroll the Output pane to an entry and give it focus.
pub(crate) fn show_entry(entry: &str) {
    let Ok(found) = document().query_selector_all("[data-entry]") else { return };
    for index in 0..found.length() {
        let Some(element) = found.get(index).and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok()) else { continue };
        if element.get_attribute("data-entry").as_deref() == Some(entry) {
            element.scroll_into_view();
            _ = element.focus();
            return;
        }
    }
}

/// An Output entry's title in a language, if the log still holds it.
fn entry_title(app: App, entry: &str, lang: Lang) -> Option<String> {
    app.output.with(|output| {
        let found = output.entries.iter().find(|item| json::text(item.get("id")) == Some(entry))?;
        let title = found.get("title")?;
        json::text(title.get(code(lang))).or_else(|| json::text(title.get("en"))).map(str::to_owned)
    })
}

/// Draw the pane in `parent`; it stays while what this returns is kept.
pub(crate) fn mount(app: App, parent: web_sys::HtmlElement) -> Box<dyn Any> {
    let owner = app.new_owner();
    let handle = owner.with(|| leptos::mount::mount_to(parent, move || pane(app)));
    Box::new((handle, owner))
}

fn pane(app: App) -> impl IntoView {
    let lang = app.lang;
    let base = next_id(app, "wsp");
    let title_id = format!("{base}-title");
    let workspace = followed(app);
    let roadmap_id = Memo::new(move |_| workspace.with(|shared| wsp::workspace_roadmap(&shared.0).map(|map| map.id)));
    let phase_id = Memo::new(move |_| {
        app.ws_phase.track();
        workspace.with(|shared| viewed(app, &shared.0).map(|phase| phase.id))
    });
    // A tool removed from the pane, and where it was, while Undo can put it back.
    let removed = app.ws_removed;
    let undo_ref = NodeRef::<html::Button>::new();
    Effect::new(move |previous: Option<Option<web_sys::HtmlButtonElement>>| {
        let button = undo_ref.get();
        if let Some(button) = &button
            && previous.flatten().as_ref() != Some(button)
        {
            _ = button.focus();
        }
        button
    });
    let labelled = title_id.clone();
    view! {
        <section class="pane projectpane" aria-labelledby=labelled>
            <header class="pane__header">
                <h2 id=title_id class="pane__title">{move || words::paneTitle.get(lang.get())}</h2>
                <p class="pane__note">{move || roadmap_id.get().and_then(roadmap).map(|map| say(map.name, lang.get()))}</p>
                <button
                    type="button"
                    class="calcpad__close projectpane__close"
                    aria-label=move || words::paneClose.get(lang.get())
                    title=move || words::paneClose.get(lang.get())
                    on:click=move |_| app.ws_open.set(false)
                >
                    "×"
                </button>
            </header>
            <div class="projectpane__undo" role="status">
                {move || {
                    removed
                        .with(|removed| removed.as_ref().map(|(item, _)| field_text(Some(item), "title")))
                        .map(|title| {
                            view! {
                                <span>{move || tr(&words::removedTool, lang.get(), &[("title", &title)])}</span>
                                <button
                                    node_ref=undo_ref
                                    type="button"
                                    class="link-button"
                                    on:click=move |_| {
                                        let workspace = app.workspace();
                                        if let Some((item, at)) = removed.get_untracked()
                                            && !wsp::is_empty(&workspace)
                                        {
                                            // Another tool may have taken its id meanwhile: then it gets a new one.
                                            let (next, id) = crate::phases::restore_tool(&workspace, &item, at);
                                            let phase = field_text(Some(&item), "phase");
                                            app.set_workspace(next);
                                            if has_phase(&workspace, &phase) {
                                                app.ws_phase.set(Some(phase));
                                            }
                                            focus_tool_later(&id);
                                        }
                                        removed.set(None);
                                    }
                                >
                                    {move || ui::undoRemove.get(lang.get())}
                                </button>
                                <button
                                    type="button"
                                    class="output__dismiss"
                                    aria-label=move || ui::dismiss.get(lang.get())
                                    on:click=move |_| removed.set(None)
                                >
                                    "×"
                                </button>
                            }
                        })
                }}
            </div>
            <div class="pane__body projectpane__body">
                {move || match roadmap_id.get().and_then(roadmap) {
                    None => view! { <p class="output__empty">{move || words::noWorkspace.get(lang.get())}</p> }.into_any(),
                    Some(map) => {
                        let base = base.clone();
                        view! {
                            {stepper(app, map, workspace, phase_id, base.clone())}
                            {move || phase_id.get().and_then(|id| map.phases.iter().find(|phase| phase.id == id)).map(|phase| {
                                phase_panel(app, map, phase, workspace, removed, base.clone())
                            })}
                        }
                        .into_any()
                    }
                }}
            </div>
        </section>
    }
}

fn tab_id(base: &str, phase: &str) -> String {
    format!("{base}-tab-{phase}")
}

/// The roadmap as a row of phases: tabs, moved between with the arrow keys, Home and End.
fn stepper(app: App, map: &'static Roadmap, workspace: Memo<Shared>, phase_id: Memo<Option<&'static str>>, base: String) -> impl IntoView {
    let lang = app.lang;
    let count = map.phases.len();
    let choose = {
        let base = base.clone();
        move |id: &'static str| {
            app.ws_phase.set(Some(id.to_owned()));
            focus_later(tab_id(&base, id));
        }
    };
    let on_keydown = {
        let choose = choose.clone();
        move |event: web_sys::KeyboardEvent| {
            let at = phase_id.get_untracked().and_then(|id| map.phases.iter().position(|phase| phase.id == id)).unwrap_or(0);
            let Some(to) = crate::phases::step_key(&event.key(), at, count) else { return };
            event.prevent_default();
            choose(map.phases[to].id);
        }
    };
    let steps = map
        .phases
        .iter()
        .enumerate()
        .map(|(index, phase)| {
            let id = phase.id;
            let status = move || {
                workspace.with(|shared| {
                    if is_passed(&shared.0, id) {
                        "passed"
                    } else if current(&shared.0) == id {
                        "current"
                    } else {
                        "open"
                    }
                })
            };
            let choose = choose.clone();
            view! {
                <li class="stepper__item" role="presentation">
                    <button
                        type="button"
                        role="tab"
                        id=tab_id(&base, id)
                        class=move || format!("stepper__step stepper__step--{}", status())
                        aria-selected=move || (phase_id.get() == Some(id)).to_string()
                        aria-controls=format!("{base}-panel")
                        tabindex=move || if phase_id.get() == Some(id) { "0" } else { "-1" }
                        on:click=move |_| choose(id)
                    >
                        <span class="stepper__mark" aria-hidden="true">
                            {move || if status() == "passed" { "✓".to_owned() } else { (index + 1).to_string() }}
                        </span>
                        <span class="stepper__name">{move || say(phase.name, lang.get())}</span>
                        <span class="sr-only">
                            {move || {
                                let lang = lang.get();
                                let status = match status() {
                                    "passed" => words::phasePassed,
                                    "current" => words::phaseCurrent,
                                    _ => words::phaseOpen,
                                };
                                format!(
                                    ", {}",
                                    tr(&words::phaseStep, lang, &[("n", &(index + 1).to_string()), ("count", &count.to_string()), ("status", status.get(lang))])
                                )
                            }}
                        </span>
                    </button>
                </li>
            }
        })
        .collect_view();
    view! {
        <ol
            class="stepper"
            role="tablist"
            aria-label=move || tr(&words::panePhases, lang.get(), &[("roadmap", say(map.name, lang.get()))])
            on:keydown=on_keydown
        >
            {steps}
        </ol>
    }
}

/// The phase chosen: its tollgate and review, its tools, its analyses and the ones it suggests.
fn phase_panel(
    app: App,
    map: &'static Roadmap,
    phase: &'static PhaseDef,
    workspace: Memo<Shared>,
    removed: RwSignal<Option<(Js, usize)>>,
    base: String,
) -> impl IntoView {
    let lang = app.lang;
    let id = phase.id;
    let state = move || workspace.with(|shared| phase_state(&shared.0, id).cloned());
    let signed = move || {
        let lang = lang.get();
        let state = state();
        if field_text(state.as_ref(), "status") != "passed" {
            return None;
        }
        let (by, at) = (field_text(state.as_ref(), "signedBy"), field_text(state.as_ref(), "signedAt"));
        Some(match (by.is_empty(), at.is_empty()) {
            (false, false) => tr(&words::passedBy, lang, &[("date", &at), ("name", &by)]),
            (_, false) => tr(&words::passedOn, lang, &[("date", &at)]),
            _ => words::passedPlain.get(lang).to_owned(),
        })
    };
    let all_passed = move || workspace.with(|shared| map.phases.iter().all(|phase| is_passed(&shared.0, phase.id)));
    let tool_ids = Memo::new(move |_| {
        workspace.with(|shared| {
            workspace_tools(&shared.0)
                .iter()
                .filter(|item| json::text(item.get("phase")) == Some(id))
                .filter_map(|item| json::text(item.get("id")).map(str::to_owned))
                .collect::<Vec<_>>()
        })
    });
    let linked = Memo::new(move |_| {
        let entries: Vec<String> =
            app.output.with(|output| output.entries.iter().filter_map(|item| json::text(item.get("id")).map(str::to_owned)).collect());
        workspace.with(|shared| {
            json::array(shared.0.get("links"))
                .unwrap_or_default()
                .iter()
                .filter(|link| json::text(link.get("phase")) == Some(id))
                .filter_map(|link| json::text(link.get("entry")).map(str::to_owned))
                .filter(|entry| entries.contains(entry))
                .collect::<Vec<_>>()
        })
    });
    let tools_heading = format!("{base}-tools");
    let analyses_heading = format!("{base}-analyses");
    let suggested_heading = format!("{base}-suggested");
    let add_id = format!("{base}-add");
    view! {
        <div role="tabpanel" id=format!("{base}-panel") class="projectpane__phase" aria-labelledby=tab_id(&base, id)>
            <p class="projectpane__tollgate">{move || tr(&words::tollgate, lang.get(), &[("output", say(phase.tollgate, lang.get()))])}</p>
            <p class="projectpane__signed">{signed}</p>
            {move || all_passed().then(|| view! { <p class="projectpane__done">{move || words::allPassed.get(lang.get())}</p> })}
            <button type="button" class="button projectpane__review" on:click=move |_| review(app, id.to_owned())>
                {move || words::reviewButton.get(lang.get())}
            </button>

            <h3 id=tools_heading.clone() class="projectpane__heading">{move || words::tools.get(lang.get())}</h3>
            {move || tool_ids.with(Vec::is_empty).then(|| view! { <p class="projectpane__empty">{move || words::noTools.get(lang.get())}</p> })}
            <ul class="projectpane__list" aria-labelledby=tools_heading>
                <For
                    each=move || tool_ids.get()
                    key=|id| id.clone()
                    children=move |tool_id| tool_item(app, workspace, removed, tool_id)
                />
            </ul>
            {add_tool_view(app, phase, add_id)}

            <h3 id=analyses_heading.clone() class="projectpane__heading">{move || words::analyses.get(lang.get())}</h3>
            {move || linked.with(Vec::is_empty).then(|| view! { <p class="projectpane__empty">{move || words::noAnalyses.get(lang.get())}</p> })}
            <ul class="projectpane__list" aria-labelledby=analyses_heading>
                <For
                    each=move || linked.get()
                    key=|entry| entry.clone()
                    children=move |entry| {
                        let title = {
                            let entry = entry.clone();
                            move || entry_title(app, &entry, lang.get()).unwrap_or_default()
                        };
                        let label = {
                            let title = title.clone();
                            move || tr(&words::showEntry, lang.get(), &[("title", &title())])
                        };
                        view! {
                            <li class="projectpane__item">
                                <button type="button" class="link-button projectpane__open" aria-label=label on:click=move |_| show_entry(&entry)>
                                    {title}
                                </button>
                            </li>
                        }
                    }
                />
            </ul>

            {(!phase.analyses.is_empty()).then(|| {
                let items = phase
                    .analyses
                    .iter()
                    .map(|command| {
                        let title = command_title(command);
                        let name = move || if lang.get() == Lang::Es { title.es.clone() } else { title.en.clone() };
                        match command_phase(command) {
                            // Not built yet: named with the phase that brings it, as the menus show it,
                            // not offered as a button.
                            Some(planned) => view! {
                                <li class="projectpane__item projectpane__planned">
                                    <span class="projectpane__planned-name">{name}</span>
                                    <span class="menu__phase" aria-hidden="true">
                                        {move || if planned == "Later" { ui::laterBadge.get(lang.get()).to_owned() } else { planned.to_owned() }}
                                    </span>
                                    <span class="sr-only">
                                        ", "
                                        {move || {
                                            if planned == "Later" {
                                                ui::laterComing.get(lang.get()).to_owned()
                                            } else {
                                                translate(&ui::phaseComing, lang.get(), &[("phase", planned)])
                                            }
                                        }}
                                    </span>
                                </li>
                            }
                            .into_any(),
                            // Its result is attached to this phase, the one whose suggestion started it,
                            // even when another phase is current.
                            None => view! {
                                <li class="projectpane__item">
                                    <button
                                        type="button"
                                        class="link-button projectpane__open"
                                        on:click=move |_| {
                                            app.command(command);
                                            app.ws_attach.set_value(Some(((*command).to_owned(), id.to_owned())));
                                        }
                                    >
                                        {name}
                                    </button>
                                </li>
                            }
                            .into_any(),
                        }
                    })
                    .collect_view();
                view! {
                    <h3 id=suggested_heading.clone() class="projectpane__heading">{move || words::suggested.get(lang.get())}</h3>
                    <ul class="projectpane__list" aria-labelledby=suggested_heading.clone()>{items}</ul>
                }
            })}
        </div>
    }
}

/// A tool of the phase: open it, or remove it (with Undo).
fn tool_item(app: App, workspace: Memo<Shared>, removed: RwSignal<Option<(Js, usize)>>, tool_id: String) -> impl IntoView {
    let lang = app.lang;
    let item = {
        let tool_id = tool_id.clone();
        Memo::new(move |_| {
            workspace.with(|shared| {
                let found = workspace_tools(&shared.0).iter().find(|item| json::text(item.get("id")) == Some(tool_id.as_str()));
                (field_text(found, "title"), json::text(json::get(found, "kind")).and_then(tool).map(|def| def.kind))
            })
        })
    };
    let title = move || item.with(|(title, _)| title.clone());
    let kind_name = move || item.with(|(_, kind)| kind.and_then(tool).map(|def| say(def.name, lang.get())).unwrap_or_default());
    let (open_id, remove_id) = (tool_id.clone(), tool_id);
    view! {
        <li class="projectpane__item projectpane__tool">
            <button
                type="button"
                class="link-button projectpane__open"
                data-tool=open_id.clone()
                on:click=move |_| super::workspace_tool::open(app, &open_id)
            >
                {title}
            </button>
            <span class="projectpane__kind">{move || (kind_name() != title()).then(kind_name)}</span>
            <button
                type="button"
                class="output__remove projectpane__remove"
                aria-label=move || tr(&words::removeTool, lang.get(), &[("title", &title())])
                title=move || tr(&words::removeTool, lang.get(), &[("title", &title())])
                on:click=move |_| {
                    let workspace = app.workspace();
                    let items = workspace_tools(&workspace);
                    let Some(at) = items.iter().position(|item| json::text(item.get("id")) == Some(remove_id.as_str())) else { return };
                    let item = items[at].clone();
                    app.set_workspace(wsp::remove_tool(&workspace, &remove_id));
                    removed.set(Some((item, at)));
                }
            ></button>
        </li>
    }
}

/// Add a tool to the phase: its usual tools first, then every tool by family.
fn add_tool_view(app: App, phase: &'static PhaseDef, id: String) -> impl IntoView {
    let lang = app.lang;
    let usual: Vec<&'static ToolDef> = phase.tools.iter().filter_map(|kind| tool(kind)).collect();
    let first = usual.first().copied().or_else(|| tools().next()).map(|def| def.kind).unwrap_or_default();
    let chosen = RwSignal::new(first);
    let option = move |def: &'static ToolDef| {
        view! { <option value=def.kind prop:selected=move || chosen.get() == def.kind>{move || say(def.name, lang.get())}</option> }
    };
    let usual_group = (!usual.is_empty()).then(|| {
        let options = usual.iter().map(|def| option(def)).collect_view();
        view! { <optgroup label=move || words::usualTools.get(lang.get())>{options}</optgroup> }
    });
    // Each tool once: the phase's usual tools first, then the rest by family.
    let families = Family::ALL
        .iter()
        .filter_map(|family| {
            let members: Vec<&'static ToolDef> =
                tools().filter(|def| def.family == *family && !usual.iter().any(|usual| usual.kind == def.kind)).collect();
            (!members.is_empty()).then(|| {
                let options = members.into_iter().map(option).collect_view();
                let family = *family;
                view! { <optgroup label=move || say(family.name(), lang.get())>{options}</optgroup> }
            })
        })
        .collect_view();
    let select_id = format!("{id}-kind");
    view! {
        <div class="tool__insert projectpane__add">
            <div class="field">
                <label for=select_id.clone() class="field__label">{move || words::addTool.get(lang.get())}</label>
                <select id=select_id on:change=move |event| {
                    let value = event_target_value(&event);
                    if let Some(def) = tool(&value) {
                        chosen.set(def.kind);
                    }
                }>
                    {usual_group}
                    {families}
                </select>
            </div>
            <button type="button" class="button" on:click=move |_| add_tool(app, chosen.get_untracked(), phase.id)>
                {move || words::add.get(lang.get())}
            </button>
        </div>
    }
}

// ---- The Output pane's phase picker ---------------------------------------------------------------

/// The phase an analysis entry is attached to, to change it; shown only while there is a workspace.
pub(crate) fn entry_phase_picker(
    app: App,
    workspace: Memo<Shared>,
    entry: String,
    title: impl Fn() -> String + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let lang = app.lang;
    // Drawn again only when the roadmap changes, so the list keeps focus as it is used.
    let roadmap_id = Memo::new(move |_| workspace.with(|shared| wsp::workspace_roadmap(&shared.0).map(|map| map.id)));
    move || {
        let map = roadmap_id.get().and_then(roadmap)?;
        let entry_change = entry.clone();
        let attached = {
            let entry = entry.clone();
            Memo::new(move |_| workspace.with(|shared| wsp::entry_phase(&shared.0, &entry).unwrap_or_default().to_owned()))
        };
        let options = map
            .phases
            .iter()
            .map(|phase| {
                view! { <option value=phase.id prop:selected=move || attached.with(|id| id == phase.id)>{move || say(phase.name, lang.get())}</option> }
            })
            .collect_view();
        let label = move || tr(&words::entryPhaseFor, lang.get(), &[("title", &title())]);
        Some(view! {
            <label class="output__phase">
                <span aria-hidden="true">{move || words::entryPhase.get(lang.get())}</span>
                <select
                    aria-label=label
                    on:change=move |event| {
                        let value = event_target_value(&event);
                        let phase = (!value.is_empty()).then_some(value.as_str());
                        app.set_workspace(link_entry(&app.workspace(), &entry_change, phase));
                    }
                >
                    <option value="" prop:selected=move || attached.with(String::is_empty)>{move || words::noPhase.get(lang.get())}</option>
                    {options}
                </select>
            </label>
        })
    }
}
