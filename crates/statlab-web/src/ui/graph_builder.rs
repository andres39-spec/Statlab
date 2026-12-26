//! Graph › Graph builder (P10): columns put in roles by dragging, by each column's menu or by each
//! role's list, with the picture drawn as they move. The engine works the picture out in its worker,
//! one at a time: while one is on its way only the latest choice waits, so a stale answer is never
//! drawn. Its logic is `crate::builder`; Keep it runs the command as every dialog does, and the
//! picture on screen is the kept result's own.

use std::collections::HashSet;
use std::rc::Rc;

use leptos::ev;
use leptos::prelude::*;
use statlab_data::format::display_value;
use statlab_data::json::{Js, from_serde, to_serde};
use statlab_data::parse::{ParsedCell, parse_input};
use statlab_data::worksheet::{ColumnType, Value as Cell};
use statlab_report::examples::menus::command_title;
use statlab_report::i18n::engine_errors::engine_error;
use statlab_report::i18n::{Lang, Localized, builder as words, dialogs as dl, strings as ui};
use statlab_report::scripts::analyses::{analysis_run, builder_settings};
use statlab_report::scripts::graph_builder::{Filter, GraphBuilderSettings, graph_builder_preview, level_text, read_graph_builder};
use statlab_report::views::results::AnalysisResult;
use statlab_report::views::{ViewGraph, ViewTable, result_view};
use wasm_bindgen::JsCast;

use super::tools::{Form, Tool, type_label};
use crate::builder::{Draft, Facts, KINDS, ROLES, Refused, Role, Steps, Why, connects, marks_means, open_in, settings_json, summarizes};

/// The most values a filter lists to choose from; a longer column of numbers takes a range.
const MOST_LISTED: usize = 200;
/// Up to this many different numbers start as a list of values rather than a range.
const FEW_NUMBERS: usize = 20;
/// How far the pointer moves before a press becomes a drag.
const DRAG_FROM: f64 = 6.0;

/// The picture as it stands on the screen.
#[derive(Clone)]
enum Picture {
    Empty,
    Drawn(Rc<(ViewGraph, Option<ViewTable>)>),
    Refused(String),
}

/// A column being dragged, and where the pointer is.
#[derive(Clone, Copy, PartialEq)]
struct Drag {
    column: usize,
    x: f64,
    y: f64,
    over: Option<Role>,
}

/// The engine's turn: whether it is at work, and the latest choice waiting for it.
#[derive(Default)]
struct Turn {
    busy: bool,
    waiting: Option<GraphBuilderSettings>,
}

#[derive(Clone, Copy)]
struct Builder {
    tool: Tool,
    steps: RwSignal<Steps>,
    facts: StoredValue<Vec<Option<Facts>>>,
    picture: RwSignal<Picture, LocalStorage>,
    drawing: RwSignal<bool>,
    turn: StoredValue<Turn>,
    /// What changed, for screen readers.
    said: RwSignal<String>,
    /// The column whose menu is open.
    menu: RwSignal<Option<usize>>,
    drag: RwSignal<Option<Drag>>,
    /// The press that may become a drag: its column and where it began.
    pressed: StoredValue<Option<(usize, f64, f64)>>,
    /// A drag just ended, so the click that follows it opens no menu.
    dragged: StoredValue<bool>,
    /// The kind whose reason shows under the gallery.
    asked: RwSignal<Option<&'static str>>,
}

fn role_key(role: Role) -> &'static str {
    match role {
        Role::Y => "y",
        Role::X => "x",
        Role::Color => "color",
        Role::Panel => "panel",
        Role::Size => "size",
    }
}

fn kind_words(kind: &str) -> Localized {
    KINDS.iter().find(|(each, _)| *each == kind).map_or(words::bldHistogram, |(_, name)| *name)
}

impl Builder {
    fn facts(self, column: usize) -> Facts {
        if let Some(Some(known)) = self.facts.with_value(|facts| facts.get(column).copied()) {
            return known;
        }
        let sheet = self.tool.worksheet();
        let found = sheet.worksheet.columns.get(column).map_or(Facts { kind: ColumnType::Text, levels: 0, values: 0 }, |column| {
            let present = column.values.iter().flatten();
            let levels = present.clone().map(level_key).collect::<HashSet<_>>().len();
            Facts { kind: column.kind, levels, values: present.count() }
        });
        self.facts.update_value(|facts| {
            if let Some(slot) = facts.get_mut(column) {
                *slot = Some(found);
            }
        });
        found
    }

    fn name(self, column: usize) -> String {
        statlab_report::scripts::descriptive::variable_name(&self.tool.worksheet().worksheet, column)
    }

    fn draft(self) -> Draft {
        self.steps.with(|steps| steps.now().clone())
    }

    fn draft_now(self) -> Draft {
        self.steps.with_untracked(|steps| steps.now().clone())
    }

    fn kind_of(self, draft: &Draft) -> Option<&'static str> {
        draft.kind(&|column| self.facts(column))
    }

    fn say(self, text: String) {
        // The same words twice are said twice: a live region speaks only when its text changes.
        self.said.update(|said| *said = if *said == text { format!("{text}\u{a0}") } else { text });
    }

    fn t(self, text: Localized, vars: &[(&str, &str)]) -> String {
        statlab_report::i18n::translate(&text, self.tool.lang.get_untracked(), vars)
    }

    /// The role's name; the color's rows in a heat map say so.
    fn role_words(self, role: Role) -> Localized {
        let map = role == Role::Color && self.steps.with(|steps| self.kind_of(steps.now())) == Some("map");
        if map { words::bldColorRows } else { role.words() }
    }

    /// Go on to `next`, saying what changed, and the kind of picture if that changed with it.
    fn go(self, next: Draft, say: String) {
        let before = self.kind_of(&self.draft_now());
        let after = self.kind_of(&next);
        let changed = self.steps.try_update(|steps| steps.go(next)).unwrap_or(false);
        if !changed {
            return;
        }
        let kind = after.filter(|_| after != before).map(|kind| {
            let kind = self.t(kind_words(kind), &[]);
            self.t(words::bldNowKind, &[("kind", &kind)])
        });
        self.say([Some(say).filter(|say| !say.is_empty()), kind].into_iter().flatten().collect::<Vec<_>>().join(" "));
    }

    fn change(self, change: impl FnOnce(&mut Draft)) {
        let mut next = self.draft_now();
        change(&mut next);
        self.go(next, String::new());
    }

    fn refusal(self, column: usize, role: Role) -> Option<String> {
        let refused = self.steps.with(|steps| steps.now().refuses(column, role, self.facts(column).kind))?;
        Some(match refused {
            Refused::NotNumbers => self.t(words::bldNeedsNumbers, &[("role", &self.t(role.words(), &[])), ("column", &self.name(column))]),
            Refused::Full => self.t(words::bldFull, &[("most", &statlab_data::settings::MOST_BUILDER_COLUMNS.to_string())]),
        })
    }

    fn put(self, column: usize, role: Role) {
        if let Some(why) = untrack(|| self.refusal(column, role)) {
            self.say(why);
            return;
        }
        let (name, role_name) = (self.name(column), self.t(role.words(), &[]));
        self.go(self.draft_now().with(column, role), self.t(words::bldNow, &[("column", &name), ("role", &role_name)]));
    }

    fn take(self, column: usize) {
        let draft = self.draft_now();
        let Some(role) = draft.role_of(column) else { return };
        let (name, role_name) = (self.name(column), self.t(role.words(), &[]));
        self.go(draft.without(column), self.t(words::bldGone, &[("column", &name), ("role", &role_name)]));
    }

    fn undo(self) {
        if self.steps.try_update(Steps::undo) == Some(true) {
            self.say(self.t(words::bldUndone, &[]));
        }
    }

    fn redo(self) {
        if self.steps.try_update(Steps::redo) == Some(true) {
            self.say(self.t(words::bldRedone, &[]));
        }
    }

    /// Why a kind does not fit, in words.
    fn why(self, kind: &str) -> Option<String> {
        let why = self.steps.with(|steps| steps.now().why_not(kind, &|column| self.facts(column)))?;
        let name = self.tool.say(kind_words(kind), &[]);
        let say = |text: Localized, vars: &[(&str, &str)]| self.tool.say(text, vars);
        let of = [("kind", name.as_str())];
        Some(match why {
            Why::NeedsY => say(words::bldWhyY, &of),
            Why::NoX => say(words::bldWhyNoX, &of),
            Why::NeedsX => say(words::bldWhyX, &of),
            Why::NeedsNumbersInX => say(words::bldWhyXNumbers, &of),
            Why::NeedsXAndColor => say(words::bldWhyMap, &of),
            Why::ManyAcross(n) => say(words::bldWhyXMany, &[("n", &self.tool.count(n as f64)), ("most", "50")]),
            Why::ManyColors(n, most) => say(words::bldWhyColorMany, &[("n", &self.tool.count(n as f64)), ("most", &most.to_string())]),
            Why::ManyValues(most) => say(words::bldWhyRows, &[("kind", &name), ("most", &self.tool.count(most as f64))]),
        })
    }

    /// Why the filter cannot be used as it stands.
    fn filter_problem(self) -> Option<Localized> {
        self.steps.with(|steps| {
            let filter = steps.now().settings.filter.as_ref()?;
            match (&filter.levels, filter.low, filter.high) {
                (Some(levels), ..) if levels.is_empty() => Some(words::bldFilterPick),
                (None, Some(low), Some(high)) if low > high => Some(words::bldFilterOrder),
                _ => None,
            }
        })
    }

    /// The picture's settings, once there is one to draw.
    fn settings(self) -> Option<GraphBuilderSettings> {
        if self.filter_problem().is_some() {
            return None;
        }
        let draft = self.draft();
        let mut settings = draft.settings_for(self.kind_of(&draft)?);
        // A range with neither end filters nothing.
        settings.filter = settings.filter.filter(|filter| filter.levels.is_some() || filter.low.is_some() || filter.high.is_some());
        Some(settings)
    }

    /// Draw these settings, or let them wait for the picture on its way.
    fn draw(self, settings: GraphBuilderSettings) {
        let started = self.turn.try_update_value(|turn| {
            if turn.busy {
                turn.waiting = Some(settings.clone());
                return false;
            }
            turn.busy = true;
            true
        });
        if started != Some(true) {
            return;
        }
        self.drawing.set(true);
        let natural = super::sheet::natural_order();
        let sheet = self.tool.worksheet();
        let built = match graph_builder_preview(&sheet.worksheet, &settings, self.tool.regional, &natural) {
            Ok(built) => built,
            Err(why) => {
                self.finish(Err(why));
                return;
            }
        };
        let meta = from_serde(&built.meta);
        let engine = self.tool.app.env.with_value(|env| env.engine.clone());
        engine.run_rust("graph.builder", &built.input, move |outcome| {
            self.finish(match outcome {
                Ok(value) => Ok((meta, value)),
                Err(error) => Err(error.message),
            });
        });
    }

    /// The engine's answer: drawn unless a later choice waits, whose turn it is then.
    fn finish(self, outcome: Result<(Js, Js), String>) {
        // The builder may have closed meanwhile.
        let Some(next) = self.turn.try_update_value(|turn| {
            turn.busy = false;
            turn.waiting.take()
        }) else {
            return;
        };
        if let Some(settings) = next {
            self.draw(settings);
            return;
        }
        let Some(lang) = self.tool.lang.try_get_untracked() else { return };
        let picture = match outcome {
            Err(why) => Picture::Refused(engine_error(&why, lang)),
            Ok((meta, value)) => match self.view_of(&meta, &value, lang) {
                Some(view) => Picture::Drawn(Rc::new(view)),
                None => Picture::Refused(ui::analysisBadResult.get(lang).to_owned()),
            },
        };
        _ = self.drawing.try_set(false);
        _ = self.picture.try_set(picture);
    }

    fn view_of(self, meta: &Js, value: &Js, lang: Lang) -> Option<(ViewGraph, Option<ViewTable>)> {
        let result = read_graph_builder(meta, Some(value))?;
        let result = AnalysisResult::from_value(&to_serde(&result)).ok()?;
        let view = result_view(&result, self.tool.regional, lang);
        Some((view.graphs.into_iter().next()?, view.tables.into_iter().next()))
    }

    // ---- Dragging --------------------------------------------------------------------------------

    fn press(self, column: usize, event: &web_sys::PointerEvent) {
        self.dragged.set_value(false);
        let target = event.target().and_then(|target| target.dyn_into::<web_sys::Element>().ok());
        let on = |selector: &str| target.as_ref().is_some_and(|target| target.closest(selector).ok().flatten().is_some());
        // A finger scrolls the list, so it drags by the grip; a mouse drags the column from anywhere.
        if event.button() != 0 || on("[role=menu]") || (event.pointer_type() != "mouse" && !on(".builder__grip")) {
            return;
        }
        self.pressed.set_value(Some((column, f64::from(event.client_x()), f64::from(event.client_y()))));
    }

    fn move_to(self, event: &web_sys::PointerEvent) {
        let Some(Some((column, from_x, from_y))) = self.pressed.try_get_value() else { return };
        let (x, y) = (f64::from(event.client_x()), f64::from(event.client_y()));
        if self.drag.get_untracked().is_none() && (x - from_x).hypot(y - from_y) < DRAG_FROM {
            return;
        }
        event.prevent_default();
        self.menu.set(None);
        let over = document()
            .element_from_point(x as f32, y as f32)
            .and_then(|element| element.closest("[data-well]").ok().flatten())
            .and_then(|well| well.get_attribute("data-well"))
            .and_then(|key| ROLES.iter().map(|(role, ..)| *role).find(|role| role_key(*role) == key));
        self.drag.set(Some(Drag { column, x, y, over }));
    }

    fn drop_here(self) {
        self.pressed.set_value(None);
        let Some(Some(drag)) = self.drag.try_update(Option::take) else { return };
        self.dragged.set_value(true);
        if let Some(role) = drag.over {
            self.put(drag.column, role);
        }
    }

    fn cancel_drag(self) -> bool {
        self.pressed.set_value(None);
        self.drag.try_update(Option::take).flatten().is_some()
    }
}

/// A value as a set tells it from the others: a number by its bits (0 and −0 are one), a text itself.
fn level_key(value: &Cell) -> (u64, &str) {
    match value {
        Cell::Number(x) => (if *x == 0.0 { 0 } else { x.to_bits() }, ""),
        Cell::Text(text) => (0, text),
    }
}

fn focus(id: &str) {
    if let Some(element) = document().get_element_by_id(id).and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok()) {
        _ = element.focus();
    }
}

/// Give focus once the change is on the page.
fn focus_soon(id: String) {
    set_timeout(move || focus(&id), std::time::Duration::ZERO);
}

/// A draft from the columns selected in the worksheet, else its first column of numbers in Y.
fn first_draft(tool: Tool, used: &[usize]) -> Draft {
    let sheet = tool.worksheet();
    let numeric = |column: &usize| sheet.worksheet.columns.get(*column).is_some_and(|column| column.kind == ColumnType::Numeric);
    let selected: Vec<usize> = used.iter().copied().filter(|column| (tool.left..=tool.right).contains(column)).collect();
    let mut draft = Draft::default();
    if let Some(y) = selected.iter().copied().find(|column| numeric(column)).or_else(|| used.iter().copied().find(|column| numeric(column)))
    {
        draft = draft.with(y, Role::Y);
        if selected.contains(&y)
            && let Some(x) = selected.iter().copied().find(|column| *column != y)
        {
            draft = draft.with(x, Role::X);
        }
    }
    draft
}

/// The picture the settings a dialog opened with describe, its kind as one the user picked.
fn draft_of(saved: &serde_json::Value) -> Option<Draft> {
    let settings = builder_settings(saved).ok()?;
    let picked = KINDS.iter().map(|(kind, _)| *kind).find(|kind| *kind == settings.kind);
    Some(Draft { settings, picked })
}

pub(crate) fn graph_builder(tool: Tool) -> Form {
    let used = tool.used_columns();
    let first = tool.start_from(first_draft(tool, &used), draft_of).get_untracked();
    let columns = tool.worksheet().worksheet.columns.len();
    let builder = Builder {
        tool,
        steps: RwSignal::new(Steps::new(first)),
        facts: StoredValue::new(vec![None; columns]),
        picture: RwSignal::new_local(Picture::Empty),
        drawing: RwSignal::new(false),
        turn: StoredValue::new(Turn::default()),
        said: RwSignal::new(String::new()),
        menu: RwSignal::new(None),
        drag: RwSignal::new(None),
        pressed: StoredValue::new(None),
        dragged: StoredValue::new(false),
        asked: RwSignal::new(None),
    };
    let settings = Memo::new(move |_| builder.settings());
    Effect::new(move |_| {
        // The picture's words follow the language.
        tool.lang.track();
        match settings.get() {
            Some(settings) => builder.draw(settings),
            None => {
                _ = builder.turn.try_update_value(|turn| turn.waiting = None);
                if untrack(|| builder.filter_problem()).is_none() {
                    builder.picture.set(Picture::Empty);
                }
            }
        }
    });

    let listeners = StoredValue::new_local(vec![
        window_event_listener(ev::pointermove, move |event| builder.move_to(&event)),
        window_event_listener(ev::pointerup, move |_| builder.drop_here()),
        window_event_listener(ev::pointercancel, move |_| _ = builder.cancel_drag()),
        // Escape while dragging lets go of the column, not of the builder.
        window_event_listener(ev::keydown, move |event| {
            if event.key() == "Escape" && builder.cancel_drag() {
                event.prevent_default();
            }
        }),
    ]);
    on_cleanup(move || {
        for listener in listeners.try_update_value(std::mem::take).unwrap_or_default() {
            listener.remove();
        }
    });

    Form {
        wide: true,
        can_submit: Signal::derive(move || {
            settings.with(Option::is_some) && builder.picture.with(|picture| !matches!(picture, Picture::Refused(_)))
        }),
        submit: Rc::new(move || {
            if let Some(settings) = settings.get_untracked() {
                tool.run(settings_json(&settings));
            }
        }),
        submit_label: Some(words::bldKeep),
        body: Box::new(move || {
            if used.is_empty() {
                return view! { <p class="tool__empty">{tool.t(words::bldNoColumns)}</p> }.into_any();
            }
            let used = StoredValue::new(used);
            view! {
                <div class="builder" on:keydown=move |event| keys(builder, &event)>
                    {columns_list(builder, used)}
                    <div class="builder__roles">
                        {wells(builder, used)}
                        {gallery(builder)}
                        {options(builder, used)}
                    </div>
                    {picture(builder, settings)}
                    <p class="sr-only" role="status">{move || builder.said.get()}</p>
                    {move || {
                        builder
                            .drag
                            .get()
                            .map(|drag| {
                                let refused = drag.over.is_some_and(|role| builder.refusal(drag.column, role).is_some());
                                view! {
                                    <span
                                        class="builder__ghost"
                                        class:builder__ghost--no=refused
                                        style=format!("left: {}px; top: {}px;", drag.x + 12.0, drag.y + 8.0)
                                        aria-hidden="true"
                                    >
                                        {builder.name(drag.column)}
                                    </span>
                                }
                            })
                    }}
                </div>
            }
            .into_any()
        }),
    }
}

/// Ctrl+Z and Ctrl+Y (or Ctrl+Shift+Z) step through the builder's changes, but in a text box undo
/// what was typed there.
fn keys(builder: Builder, event: &web_sys::KeyboardEvent) {
    let typing = event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .is_some_and(|input| !matches!(input.type_().as_str(), "checkbox" | "radio"));
    if typing || !(event.ctrl_key() || event.meta_key()) || event.alt_key() {
        return;
    }
    match (event.key().to_lowercase().as_str(), event.shift_key()) {
        ("z", false) => builder.undo(),
        ("y", _) | ("z", true) => builder.redo(),
        _ => return,
    }
    event.prevent_default();
}

// ---- The columns -------------------------------------------------------------------------------------

fn columns_list(builder: Builder, used: StoredValue<Vec<usize>>) -> AnyView {
    let tool = builder.tool;
    let heading = tool.field_id();
    let hint = tool.field_id();
    let items = used.get_value().into_iter().enumerate().map(|(at, column)| column_item(builder, column, at == 0)).collect_view();
    view! {
        <section class="builder__columns" aria-labelledby=heading.clone()>
            <h3 id=heading.clone() class="builder__heading">{tool.t(words::bldColumns)}</h3>
            <p id=hint.clone() class="field__hint">{tool.t(words::bldColumnsHint)}</p>
            <ul class="builder__list" aria-describedby=hint.clone()>{items}</ul>
        </section>
    }
    .into_any()
}

fn column_item(builder: Builder, column: usize, first: bool) -> AnyView {
    let tool = builder.tool;
    let id = tool.field_id();
    let menu_id = format!("{id}-menu");
    let kind = builder.facts(column).kind;
    let title = tool.column_title(column);
    let role = Memo::new(move |_| builder.steps.with(|steps| steps.now().role_of(column)));
    let open = Signal::derive(move || builder.menu.get() == Some(column));
    let toggle = {
        let menu_id = menu_id.clone();
        move |_| {
            if builder.dragged.get_value() {
                builder.dragged.set_value(false);
                return;
            }
            let show = builder.menu.get_untracked() != Some(column);
            builder.menu.set(show.then_some(column));
            if show {
                focus_soon(format!("{menu_id}-0"));
            }
        }
    };
    // Escape with the menu open but the focus still on the button closes the menu, not the builder.
    let escape = {
        let id = id.clone();
        move |event: web_sys::KeyboardEvent| {
            if event.key() == "Escape" && open.get_untracked() {
                event.prevent_default();
                event.stop_propagation();
                builder.menu.set(None);
                focus(&id);
            }
        }
    };
    let menu = {
        let (id, menu_id) = (id.clone(), menu_id.clone());
        move || open.get().then(|| column_menu(builder, column, id.clone(), menu_id.clone()))
    };
    view! {
        <li
            class="builder__column"
            class:builder__column--used=move || role.with(Option::is_some)
            on:pointerdown=move |event| builder.press(column, &event)
            on:keydown=escape
        >
            <div class="builder__handle">
                <span class="builder__grip" aria-hidden="true">"⠿"</span>
                <button
                    type="button"
                    id=id
                    class="builder__pick"
                    data-autofocus=first
                    aria-haspopup="menu"
                    aria-expanded=move || open.get().to_string()
                    aria-controls=move || open.get().then(|| menu_id.clone())
                    on:click=toggle
                >
                    <span class="builder__name">{title}</span>
                    <span class="builder__kind">
                        {move || {
                            let kind = type_label(kind).get(tool.lang.get());
                            role.get().map_or_else(|| kind.to_owned(), |role| format!("{kind} · {}", role.words().get(tool.lang.get())))
                        }}
                    </span>
                </button>
            </div>
            {menu}
        </li>
    }
    .into_any()
}

/// "Put in Y", "Put in X"… and, for a column in a role, "Take out of X": a menu under its button.
fn column_menu(builder: Builder, column: usize, button: String, id: String) -> AnyView {
    let tool = builder.tool;
    let draft = untrack(|| builder.draft());
    let current = draft.role_of(column);
    let scatter = untrack(|| builder.kind_of(&draft)) == Some("scatter");
    let roles: Vec<Role> =
        ROLES.iter().map(|(role, ..)| *role).filter(|role| Some(*role) != current && (*role != Role::Size || scatter)).collect();
    let count = roles.len() + usize::from(current.is_some());
    let done = {
        let button = button.clone();
        move || {
            builder.menu.set(None);
            focus(&button);
        }
    };
    let item = |at: usize, text: String, why: Option<String>, act: Box<dyn Fn()>| {
        let done = done.clone();
        let off = why.is_some();
        view! {
            <button
                type="button"
                role="menuitem"
                tabindex="-1"
                id=format!("{id}-{at}")
                class="builder__put"
                aria-disabled=off.then_some("true")
                on:click=move |_| {
                    if !off {
                        done();
                        act();
                    }
                }
            >
                {text}
                {why.map(|why| view! { <span class="builder__why">{why}</span> })}
            </button>
        }
    };
    let mut items: Vec<_> = roles
        .iter()
        .enumerate()
        .map(|(at, &role)| {
            let text = tool.say(words::bldPutIn, &[("role", role.words().get(tool.lang.get_untracked()))]);
            let why = untrack(|| builder.refusal(column, role));
            item(at, text, why, Box::new(move || builder.put(column, role)))
        })
        .collect();
    if let Some(role) = current {
        let text = tool.say(words::bldTakeOut, &[("role", role.words().get(tool.lang.get_untracked()))]);
        items.push(item(roles.len(), text, None, Box::new(move || builder.take(column))));
    }
    let keys = {
        let id = id.clone();
        move |event: web_sys::KeyboardEvent| {
            let at = document()
                .active_element()
                .and_then(|element| element.id().rsplit_once('-').and_then(|(_, at)| at.parse::<usize>().ok()))
                .unwrap_or(0);
            let to = match event.key().as_str() {
                "ArrowDown" => (at + 1) % count,
                "ArrowUp" => (at + count - 1) % count,
                "Home" => 0,
                "End" => count - 1,
                "Escape" => {
                    event.prevent_default();
                    event.stop_propagation();
                    done();
                    return;
                }
                "Tab" => {
                    builder.menu.set(None);
                    focus(&button);
                    return;
                }
                _ => return,
            };
            event.prevent_default();
            focus(&format!("{id}-{to}"));
        }
    };
    let label = tool.say(words::bldPutMenu, &[("column", &builder.name(column))]);
    view! {
        <div role="menu" id=id.clone() class="builder__menu" aria-label=label on:keydown=keys>
            {items}
        </div>
    }
    .into_any()
}

// ---- The roles ---------------------------------------------------------------------------------------

fn wells(builder: Builder, used: StoredValue<Vec<usize>>) -> AnyView {
    let tool = builder.tool;
    let heading = tool.field_id();
    let can = move |test: fn(&Steps) -> bool| move || !builder.steps.with(test);
    let sizes = Memo::new(move |_| builder.steps.with(|steps| builder.kind_of(steps.now())) == Some("scatter"));
    view! {
        <section aria-labelledby=heading.clone()>
            <div class="builder__bar">
                <h3 id=heading.clone() class="builder__heading">{tool.t(words::bldRoles)}</h3>
                <button type="button" class="button builder__small" disabled=can(Steps::can_undo) on:click=move |_| builder.undo()>
                    {tool.t(words::bldUndo)}
                </button>
                <button type="button" class="button builder__small" disabled=can(Steps::can_redo) on:click=move |_| builder.redo()>
                    {tool.t(words::bldRedo)}
                </button>
            </div>
            <div class="builder__wells">
                {well(builder, used, Role::Y)}
                {well(builder, used, Role::X)}
                {well(builder, used, Role::Color)}
                {well(builder, used, Role::Panel)}
                {move || sizes.get().then(|| well(builder, used, Role::Size))}
            </div>
        </section>
    }
    .into_any()
}

fn well(builder: Builder, used: StoredValue<Vec<usize>>, role: Role) -> AnyView {
    let tool = builder.tool;
    let id = tool.field_id();
    let hint_id = format!("{id}-hint");
    let label_id = format!("{id}-label");
    let hint = ROLES.iter().find(|(each, ..)| *each == role).map_or(words::bldYHint, |(.., hint)| *hint);
    let inside = Memo::new(move |_| builder.steps.with(|steps| steps.now().columns(role)));
    let several = role == Role::Y;
    let fits = move |column: &usize| !matches!(role, Role::Y | Role::Size) || builder.facts(*column).kind == ColumnType::Numeric;
    // Y's list adds a column; another role's shows the one it has.
    let options = move || {
        let inside = inside.get();
        let first = if several { words::bldAdd } else { ui::none };
        let chosen = if several { None } else { inside.first().copied() };
        view! {
            <option value="-1" prop:selected=chosen.is_none()>{tool.t(first)}</option>
            {used
                .get_value()
                .into_iter()
                .filter(fits)
                .filter(|column| !several || !inside.contains(column))
                .map(|column| {
                    view! { <option value=column.to_string() prop:selected=chosen == Some(column)>{tool.column_title(column)}</option> }
                })
                .collect_view()}
        }
    };
    let choose = move |event: web_sys::Event| {
        let chosen = event_target_value(&event).parse::<usize>().ok();
        match chosen {
            Some(column) => builder.put(column, role),
            None if !several => clear(builder, role),
            None => {}
        }
        if several {
            // Back to "Add a column…", should the column not go in.
            event_target::<web_sys::HtmlSelectElement>(&event).set_selected_index(0);
        }
    };
    let chips = move || {
        several.then(|| {
            inside.with(|columns| {
                (!columns.is_empty()).then(|| {
                    let chips = columns
                        .iter()
                        .map(|&column| {
                            let label = tool.say(words::bldRemove, &[("column", &builder.name(column))]);
                            let back = id_of_select(role);
                            view! {
                                <li class="builder__chip">
                                    <span>{tool.column_title(column)}</span>
                                    <button
                                        type="button"
                                        class="builder__clear"
                                        aria-label=label
                                        on:click=move |_| {
                                            builder.take(column);
                                            focus_soon(back.clone());
                                        }
                                    >
                                        "×"
                                    </button>
                                </li>
                            }
                        })
                        .collect_view();
                    view! { <ul class="builder__chips">{chips}</ul> }
                })
            })
        })
    };
    let over = move || builder.drag.get().filter(|drag| drag.over == Some(role)).map(|drag| builder.refusal(drag.column, role).is_none());
    let select_id = id_of_select(role);
    view! {
        <div
            class="builder__well"
            class:builder__well--over=move || over() == Some(true)
            class:builder__well--no=move || over() == Some(false)
            class:builder__well--waiting=move || builder.drag.with(Option::is_some)
            data-well=role_key(role)
            role="group"
            aria-labelledby=label_id.clone()
        >
            <label id=label_id.clone() for=select_id.clone() class="field__label">
                {move || builder.role_words(role).get(tool.lang.get())}
            </label>
            {chips}
            <div class="builder__choice">
                <select id=select_id.clone() aria-describedby=hint_id.clone() on:change=choose>{options}</select>
                <button
                    type="button"
                    class="builder__clear"
                    disabled=move || inside.with(Vec::is_empty)
                    aria-label=move || tool.say(words::bldClear, &[("role", role.words().get(tool.lang.get()))])
                    on:click=move |_| {
                        clear(builder, role);
                        focus_soon(select_id.clone());
                    }
                >
                    "×"
                </button>
            </div>
            <span id=hint_id class="field__hint">{tool.t(hint)}</span>
        </div>
    }
    .into_any()
}

/// The id of a role's list; one builder is open at a time.
fn id_of_select(role: Role) -> String {
    format!("builder-{}", role_key(role))
}

fn clear(builder: Builder, role: Role) {
    let name = builder.t(role.words(), &[]);
    builder.go(builder.draft_now().cleared(role), builder.t(words::bldCleared, &[("role", &name)]));
}

// ---- The kinds of picture ----------------------------------------------------------------------------

/// Each kind's sketch on a 48 × 30 drawing: what is filled, then what is a line.
fn sketch(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "histogram" => ("M5 28v-7h7v7zM13 28v-15h7v15zM21 28v-23h7v23zM29 28v-12h7v12zM37 28v-5h7v5z", ""),
        "dotplot" => (
            "M8 24h4v4h-4zM16 24h4v4h-4zM16 18h4v4h-4zM24 24h4v4h-4zM24 18h4v4h-4zM24 12h4v4h-4zM24 6h4v4h-4zM32 24h4v4h-4zM32 18h4v4h-4zM40 24h4v4h-4z",
            "",
        ),
        "boxplot" => ("", "M9 13h10v9h-10zM9 17h10M14 13v-6M14 22v5M29 8h10v11h-10zM29 13h10M34 8v-5M34 19v6"),
        "individual" => {
            ("M11 8h4v4h-4zM11 15h4v4h-4zM11 22h4v4h-4zM17 18h4v4h-4zM31 3h4v4h-4zM31 10h4v4h-4zM37 12h4v4h-4zM31 18h4v4h-4z", "")
        }
        "interval" => ("M12 15h4v4h-4zM32 9h4v4h-4z", "M14 9v16M10 9h8M10 25h8M34 3v16M30 3h8M30 19h8"),
        "bar" => ("M6 28v-12h9v12zM19 28v-22h9v22zM32 28v-17h9v17z", ""),
        "means" => ("M6 19h4v4h-4zM22 7h4v4h-4zM38 13h4v4h-4z", "M8 21L24 9L40 15"),
        "scatter" => ("M6 22h4v4h-4zM12 17h4v4h-4zM19 19h4v4h-4zM23 12h4v4h-4zM30 13h4v4h-4zM34 6h4v4h-4zM40 4h4v4h-4z", ""),
        "series" => ("", "M4 20L10 12L16 17L22 7L28 14L34 9L40 21L45 13"),
        _ => ("M4 4h12v10h-12zM31 4h12v10h-12zM17 15h13v11h-13z", "M4 4h39v22h-39zM17 4v22M30 4v22M4 15h39"),
    }
}

fn gallery(builder: Builder) -> AnyView {
    let tool = builder.tool;
    let (heading, why_id) = (tool.field_id(), tool.field_id());
    let shown = Memo::new(move |_| builder.steps.with(|steps| builder.kind_of(steps.now())));
    let items = KINDS
        .iter()
        .map(|&(kind, name)| {
            let why = Memo::new(move |_| builder.why(kind));
            let (fill, line) = sketch(kind);
            let ask = move || builder.asked.set(why.with_untracked(Option::is_some).then_some(kind));
            view! {
                <button
                    type="button"
                    class="builder__sketch"
                    aria-pressed=move || (shown.get() == Some(kind)).to_string()
                    aria-disabled=move || why.with(Option::is_some).then_some("true")
                    title=move || why.get()
                    aria-description=move || why.get()
                    on:mouseenter=move |_| ask()
                    on:focus=move |_| ask()
                    on:click=move |_| {
                        ask();
                        match why.get_untracked() {
                            Some(why) => builder.say(why),
                            None => builder.go(Draft { picked: Some(kind), ..builder.draft_now() }, String::new()),
                        }
                    }
                >
                    <svg viewBox="0 0 48 30" width="48" height="30" aria-hidden="true">
                        <path d=fill fill="currentColor"></path>
                        <path d=line fill="none" stroke="currentColor" stroke-width="1.6"></path>
                    </svg>
                    <span>{tool.t(name)}</span>
                </button>
            }
        })
        .collect_view();
    view! {
        <section aria-labelledby=heading.clone()>
            <h3 id=heading.clone() class="builder__heading">{tool.t(words::bldKinds)}</h3>
            <div class="builder__gallery" role="group" aria-labelledby=heading.clone()>{items}</div>
            <p id=why_id.clone() class="field__hint builder__reason">{move || builder.asked.get().and_then(|kind| builder.why(kind))}</p>
        </section>
    }
    .into_any()
}

// ---- The options -------------------------------------------------------------------------------------

/// A check box that is one of the builder's steps.
fn toggle(builder: Builder, label: Localized, on: fn(&GraphBuilderSettings) -> bool, set: fn(&mut GraphBuilderSettings, bool)) -> AnyView {
    view! {
        <label class="field field--check">
            <input
                type="checkbox"
                prop:checked=move || builder.steps.with(|steps| on(&steps.now().settings))
                on:change=move |event| {
                    let checked = event_target_checked(&event);
                    builder.change(|draft| set(&mut draft.settings, checked));
                }
            />
            <span>{builder.tool.t(label)}</span>
        </label>
    }
    .into_any()
}

fn options(builder: Builder, used: StoredValue<Vec<usize>>) -> AnyView {
    let tool = builder.tool;
    let heading = tool.field_id();
    let title_id = tool.field_id();
    let kind = Memo::new(move |_| builder.steps.with(|steps| builder.kind_of(steps.now())).unwrap_or(""));
    // Which options this picture has; Memos, so that a change elsewhere leaves them on the page.
    let has = move |test: fn(&Draft, &str) -> bool| Memo::new(move |_| builder.steps.with(|steps| test(steps.now(), kind.get())));
    let statistic = has(|draft, kind| summarizes(kind) && !draft.settings.ys.is_empty());
    let overlay = has(|draft, kind| draft.can_overlay(kind));
    let connect = has(|draft, kind| connects(kind, &draft.settings));
    let means = has(|_, kind| marks_means(kind));
    let fit = has(|_, kind| kind == "scatter");
    let shared = has(|draft, kind| !kind.is_empty() && draft.settings.panel.is_some());
    let statistics = || {
        vec![
            ("mean", dl::tabStatMean),
            ("median", dl::tabStatMedian),
            ("sum", dl::tabStatSum),
            ("count", dl::tabStatCount),
            ("minimum", dl::tabStatMinimum),
            ("maximum", dl::tabStatMaximum),
            ("stdev", dl::tabStatStdev),
        ]
    };
    let chosen = Signal::derive(move || {
        let now = builder.steps.with(|steps| steps.now().settings.statistic.clone());
        statistics().into_iter().map(|(id, _)| id).find(|id| *id == now).unwrap_or("mean")
    });
    view! {
        <section aria-labelledby=heading.clone()>
            <h3 id=heading.clone() class="builder__heading">{tool.t(words::bldOptions)}</h3>
            {move || {
                statistic
                    .get()
                    .then(|| {
                        super::tools::choice(
                            tool,
                            words::bldStatistic,
                            statistics,
                            chosen,
                            move |id| builder.change(|draft| draft.settings.statistic = id.to_owned()),
                            || None,
                        )
                    })
            }}
            {move || overlay.get().then(|| toggle(builder, words::bldOverlay, |s| s.overlay, |s, on| s.overlay = on))}
            {move || {
                connect
                    .get()
                    .then(|| {
                        let label = if kind.get() == "scatter" { words::bldConnectPoints } else { words::bldConnectMeans };
                        toggle(builder, label, |s| s.connect, |s, on| s.connect = on)
                    })
            }}
            {move || means.get().then(|| toggle(builder, words::bldMeansMark, |s| s.means, |s, on| s.means = on))}
            {move || fit.get().then(|| toggle(builder, words::bldFit, |s| s.fit, |s, on| s.fit = on))}
            {move || shared.get().then(|| toggle(builder, words::bldShared, |s| s.shared, |s, on| s.shared = on))}
            {filter(builder, used)}
            <div class="field">
                <label for=title_id.clone() class="field__label">{tool.t(words::bldTitle)}</label>
                <input
                    id=title_id
                    maxlength="200"
                    prop:value=move || builder.steps.with(|steps| steps.now().settings.title.clone())
                    on:change=move |event| {
                        let title = event_target_value(&event).trim().to_owned();
                        builder.change(|draft| draft.settings.title = title);
                    }
                />
            </div>
        </section>
    }
    .into_any()
}

/// The different values of a column in order, each as the filter keeps it and as the worksheet shows it.
fn listed(builder: Builder, column: usize) -> Vec<(String, String)> {
    let tool = builder.tool;
    let sheet = tool.worksheet();
    let Some(data) = sheet.worksheet.columns.get(column) else { return Vec::new() };
    let mut seen = HashSet::new();
    let mut values: Vec<Cell> = data.values.iter().flatten().filter(|value| seen.insert(level_key(value))).cloned().collect();
    let natural = super::sheet::natural_order();
    values.sort_by(|a, b| match (a, b) {
        (Cell::Number(a), Cell::Number(b)) => a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal),
        (Cell::Text(a), Cell::Text(b)) => natural(a, b),
        (Cell::Number(_), Cell::Text(_)) => std::cmp::Ordering::Less,
        (Cell::Text(_), Cell::Number(_)) => std::cmp::Ordering::Greater,
    });
    values.into_iter().map(|value| (level_text(&value), display_value(&Some(value), data.kind, tool.regional))).collect()
}

fn filter(builder: Builder, used: StoredValue<Vec<usize>>) -> AnyView {
    let tool = builder.tool;
    let column = Memo::new(move |_| builder.steps.with(|steps| steps.now().settings.filter.as_ref().map(|filter| filter.column)));
    let by_values =
        Memo::new(move |_| builder.steps.with(|steps| steps.now().settings.filter.as_ref().is_some_and(|filter| filter.levels.is_some())));
    // A filter's start: every value of a short column, or an open range of numbers.
    let start = move |column: usize, values: bool| Filter {
        column,
        levels: values.then(|| {
            if builder.facts(column).levels > MOST_LISTED {
                Vec::new()
            } else {
                listed(builder, column).into_iter().map(|(value, _)| value).collect()
            }
        }),
        low: None,
        high: None,
    };
    let choose = move |chosen: i64| {
        let filter = usize::try_from(chosen).ok().map(|column| {
            let facts = builder.facts(column);
            start(column, facts.kind == ColumnType::Text || facts.levels <= FEW_NUMBERS)
        });
        builder.change(|draft| draft.settings.filter = filter);
    };
    let body = move || {
        let column = column.get()?;
        let facts = builder.facts(column);
        let how = (facts.kind != ColumnType::Text && facts.levels <= MOST_LISTED).then(|| {
            super::tools::choice(
                tool,
                words::bldFilterHow,
                || vec![("values", words::bldFilterValues), ("range", words::bldFilterRange)],
                Signal::derive(move || if by_values.get() { "values" } else { "range" }),
                move |id| builder.change(|draft| draft.settings.filter = Some(start(column, id == "values"))),
                || None,
            )
        });
        Some(view! {
            {how}
            {move || if by_values.get() { filter_values(builder, column) } else { filter_range(builder, column) }}
        })
    };
    view! {
        {super::tools::column_choice(
            tool,
            move || tool.say(words::bldFilter, &[]),
            Signal::stored(used.get_value()),
            Signal::derive(move || column.get().map_or(-1, |column| column as i64)),
            choose,
            true,
            None,
        )}
        {body}
        {move || builder.filter_problem().map(|why| view! { <p class="builder__problem" role="alert">{tool.say(why, &[])}</p> })}
    }
    .into_any()
}

fn filter_values(builder: Builder, column: usize) -> AnyView {
    let tool = builder.tool;
    let count = builder.facts(column).levels;
    if count > MOST_LISTED {
        let many = tool.count(count as f64);
        return view! { <p class="field__hint">{move || tool.say(words::bldFilterMany, &[("n", &many)])}</p> }.into_any();
    }
    let all = listed(builder, column);
    let values: Vec<String> = all.iter().map(|(value, _)| value.clone()).collect();
    let set = move |levels: Vec<String>| {
        builder.change(|draft| {
            if let Some(filter) = &mut draft.settings.filter {
                filter.levels = Some(levels);
            }
        });
    };
    let boxes = all
        .into_iter()
        .map(|(value, shown)| {
            let (held, values) = (value.clone(), values.clone());
            let on = move || {
                builder.steps.with(|steps| {
                    steps
                        .now()
                        .settings
                        .filter
                        .as_ref()
                        .and_then(|filter| filter.levels.as_ref())
                        .is_some_and(|levels| levels.contains(&held))
                })
            };
            view! {
                <label>
                    <input
                        type="checkbox"
                        prop:checked=on
                        on:change=move |event| {
                            let checked = event_target_checked(&event);
                            let now = builder.draft_now().settings.filter.and_then(|filter| filter.levels).unwrap_or_default();
                            // In the column's order, whatever the order they were ticked in.
                            set(values.iter().filter(|each| if **each == value { checked } else { now.contains(each) }).cloned().collect());
                        }
                    />
                    {shown}
                </label>
            }
        })
        .collect_view();
    view! {
        <fieldset class="field builder__levels">
            <legend class="field__label">{tool.t(words::bldFilterKeep)}</legend>
            <div class="builder__bar">
                <button type="button" class="button builder__small" on:click=move |_| set(values.clone())>
                    {tool.t(words::bldFilterAll)}
                </button>
                <button type="button" class="button builder__small" on:click=move |_| set(Vec::new())>
                    {tool.t(words::bldFilterNone)}
                </button>
            </div>
            <div class="builder__scroll">{boxes}</div>
        </fieldset>
    }
    .into_any()
}

fn filter_range(builder: Builder, column: usize) -> AnyView {
    let tool = builder.tool;
    let kind = builder.facts(column).kind;
    let end = move |label: Localized, low: bool| {
        let id = tool.field_id();
        let hint = format!("{id}-hint");
        let described = hint.clone();
        let wrong = RwSignal::new(false);
        let shown = move || {
            let value = builder
                .steps
                .with(|steps| steps.now().settings.filter.as_ref().and_then(|filter| if low { filter.low } else { filter.high }));
            value.map(|value| display_value(&Some(Cell::Number(value)), kind, tool.regional)).unwrap_or_default()
        };
        view! {
            <div class="field" class:field--error=wrong>
                <label for=id.clone() class="field__label">{tool.t(label)}</label>
                <input
                    id=id
                    inputmode=if kind == ColumnType::Numeric { "decimal" } else { "text" }
                    prop:value=shown
                    aria-invalid=move || wrong.get().then_some("true")
                    aria-describedby=move || wrong.get().then(|| described.clone())
                    on:change=move |event| {
                        let value = match parse_input(&event_target_value(&event), tool.regional) {
                            ParsedCell::Missing => None,
                            ParsedCell::Number(value) | ParsedCell::Date(value) => Some(value),
                            ParsedCell::Text(_) => {
                                wrong.set(true);
                                return;
                            }
                        };
                        wrong.set(false);
                        builder.change(|draft| {
                            if let Some(filter) = &mut draft.settings.filter {
                                *(if low { &mut filter.low } else { &mut filter.high }) = value;
                            }
                        });
                    }
                />
                {move || wrong.get().then(|| view! { <span id=hint.clone() class="field__hint">{tool.t(words::bldFilterNumber)}</span> })}
            </div>
        }
        .into_any()
    };
    view! { <div class="tool__row">{end(words::bldFilterFrom, true)} {end(words::bldFilterTo, false)}</div> }.into_any()
}

// ---- The picture -------------------------------------------------------------------------------------

fn picture(builder: Builder, settings: Memo<Option<GraphBuilderSettings>>) -> AnyView {
    let tool = builder.tool;
    let heading = tool.field_id();
    let label = heading.clone();
    let shown = move || match builder.picture.get() {
        Picture::Empty => view! { <p class="builder__empty">{tool.t(words::bldEmpty)}</p> }.into_any(),
        Picture::Refused(why) => view! { <p class="tool__refusal" role="alert">{why}</p> }.into_any(),
        Picture::Drawn(view) => {
            let (graph, table) = view.as_ref().clone();
            view! {
                <div class="builder__view" role="region" aria-labelledby=label.clone() tabindex="0">{super::output::graph_view(graph, None)}</div>
                {table.map(|table| {
                    view! {
                        <details class="builder__numbers" open=true>
                            <summary>{tool.t(words::bldNumbers)}</summary>
                            {super::output::stats_table(tool.lang, table)}
                        </details>
                    }
                })}
            }
            .into_any()
        }
    };
    view! {
        <section class="builder__picture" aria-labelledby=heading.clone() aria-busy=move || builder.drawing.get().to_string()>
            <div class="builder__bar">
                <h3 id=heading.clone() class="builder__heading">{tool.t(words::bldPicture)}</h3>
                <span class="builder__drawing" aria-hidden="true">
                    {move || builder.drawing.get().then(|| tool.t(words::bldDrawing)())}
                </span>
            </div>
            {shown}
            {open_buttons(builder, settings)}
        </section>
    }
    .into_any()
}

/// The dedicated graphs that draw this very picture: each runs its own command and closes the builder.
fn open_buttons(builder: Builder, settings: Memo<Option<GraphBuilderSettings>>) -> AnyView {
    let tool = builder.tool;
    let hint = tool.field_id();
    let name = tool.field_id();
    let found = Memo::new(move |_| settings.with(|settings| settings.as_ref().map(|s| open_in(s, &|column| builder.facts(column)))));
    let body = move || {
        found.get().map(|found| {
            if found.is_empty() {
                return view! { <p class="field__hint">{tool.t(words::bldOpenNone)}</p> }.into_any();
            }
            let buttons = found
                .into_iter()
                .map(|(id, settings)| {
                    let title = command_title(id);
                    let name = move || if tool.lang.get() == Lang::Es { title.es.clone() } else { title.en.clone() };
                    view! {
                        <button
                            type="button"
                            class="button builder__small"
                            aria-describedby=hint.clone()
                            on:click=move |_| {
                                let natural = super::sheet::natural_order();
                                match analysis_run(id, &tool.app.worksheet(), &settings, tool.regional, &natural) {
                                    Ok(run) => {
                                        tool.app.run_analysis(id, run);
                                        tool.close();
                                    }
                                    Err(why) => tool.refuse(&why),
                                }
                            }
                        >
                            {name}
                        </button>
                    }
                })
                .collect_view();
            view! {
                <div class="builder__open" role="group" aria-labelledby=name.clone()>
                    <span id=name.clone() class="field__label">{tool.t(words::bldOpenIn)}</span>
                    {buttons}
                </div>
                <p id=hint.clone() class="field__hint">{tool.t(words::bldOpenInHint)}</p>
            }
            .into_any()
        })
    };
    view! { {body} }.into_any()
}
