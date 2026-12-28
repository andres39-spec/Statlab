//! The first screen's state: what the worksheet, the menus and the bars need of the app's
//! (`ui/app.rs`), under the same names, since the grid and the bars are the same files.

use std::any::Any;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use js_sys::JSON;
use leptos::ev;
use leptos::prelude::*;
use statlab_data::history::History;
use statlab_data::regional::Regional;
use statlab_data::storage::serialize;
use statlab_data::worksheet::{EditResult, Range, Worksheet};
use statlab_report::examples::menus::command_title;
use statlab_report::i18n::{Lang, Localized, strings as ui, translate};
use wasm_bindgen::prelude::*;

pub(crate) use super::bars::undo_keys;
use super::file_access::{choose_file, kind};
use super::stores::{Store, browser_regional, sheet_store, worksheet_js};
use super::{initial_lang, object, storage, stored_preferences};

/// As the app's autosave.
const SAVE_DELAY: Duration = Duration::from_millis(300);
/// How long the page must have been left alone before the interface takes over.
const STILL_MS: f64 = 250.0;
/// How long the language list may stay open: on a phone the page hears nothing of it meanwhile.
const LIST_MS: f64 = 10_000.0;
/// A command waits this long before the page says so.
const PATIENCE: Duration = Duration::from_millis(500);

/// The rows selected in graphs, which this screen has none of.
#[derive(Clone, Default)]
pub(crate) struct Brush {
    pub rows: Arc<BTreeSet<u32>>,
}

#[derive(Clone, Copy)]
pub(crate) struct Brushing {
    pub state: RwSignal<Brush>,
    pub show_row: RwSignal<(u32, u32)>,
}

/// What the person asked for that only the interface can do.
#[derive(Clone)]
pub(crate) enum Waiting {
    /// A menu command, by its id.
    Command(String),
    /// A click on a button, found again by this selector.
    Click(&'static str),
    /// A file to open, and the handle to save back to it.
    File(JsValue, JsValue),
}

struct Env {
    store: Store,
    /// The timer and the listener of the last change, which save it.
    saving: Option<Box<dyn Any>>,
}

#[derive(Clone, Copy)]
pub(crate) struct App {
    pub lang: RwSignal<Lang>,
    pub mac: bool,
    pub regional: RwSignal<Regional>,
    pub sheet: RwSignal<Arc<Worksheet>>,
    history: StoredValue<History<Arc<Worksheet>>>,
    pub selection: StoredValue<Range>,
    pub brush: Brushing,
    pub grid: StoredValue<Option<super::grid::GridPlace>, LocalStorage>,
    pub notice: RwSignal<String>,
    /// Whether results follow their data, as the Output pane's box says.
    pub follow: RwSignal<bool>,
    waiting: StoredValue<Vec<Waiting>, LocalStorage>,
    /// What the page says of what waits: nothing at first.
    pub says: RwSignal<String>,
    /// Whether the interface could not load the last time it was tried.
    failed: RwSignal<bool>,
    env: StoredValue<Env, LocalStorage>,
}

impl App {
    pub fn say(self, words: &Localized, vars: &[(&str, &str)]) -> String {
        translate(words, self.lang.get_untracked(), vars)
    }

    /// Change the worksheet as one undo step; what the change says back.
    pub fn edit(self, change: impl FnOnce(&Worksheet) -> EditResult) -> EditResult {
        let current = self.sheet.get_untracked();
        let result = change(&current);
        if result.worksheet != *current {
            let next = Arc::new(result.worksheet.clone());
            self.keep(|history| history.push(next));
        }
        result
    }

    pub fn undo(self) {
        if self.history.with_value(History::can_undo) {
            self.keep(History::undo);
        }
    }

    pub fn redo(self) {
        if self.history.with_value(History::can_redo) {
            self.keep(History::redo);
        }
    }

    fn keep(self, change: impl FnOnce(History<Arc<Worksheet>>) -> History<Arc<Worksheet>>) {
        let history = change(self.history.get_value());
        self.sheet.set(Arc::clone(&history.present));
        self.history.set_value(history);
        self.schedule_save();
    }

    /// Save after a short pause, and right away when the page is closed, as the app does.
    fn schedule_save(self) {
        let save = move |flush: bool| {
            self.env.with_value(|env| {
                let value = worksheet_js(&self.sheet.get_untracked());
                if flush { env.store.flush(&value) } else { env.store.save(&value) }
            });
        };
        let timer = set_timeout_with_handle(move || save(false), SAVE_DELAY).ok();
        let hide = window_event_listener(ev::pagehide, move |_| save(true));
        struct Saving(Option<TimeoutHandle>, Option<WindowListenerHandle>);
        impl Drop for Saving {
            fn drop(&mut self) {
                if let Some(timer) = self.0.take() {
                    timer.clear();
                }
                if let Some(hide) = self.1.take() {
                    hide.remove();
                }
            }
        }
        self.env.update_value(|env| env.saving = Some(Box::new(Saving(timer, Some(hide)))));
    }

    pub fn set_follow(self, on: bool) {
        if let Some(storage) = storage() {
            _ = if on { storage.remove_item("statlab.followData") } else { storage.set_item("statlab.followData", "off") };
        }
        self.follow.set(on);
    }

    /// Keep what the person asked for until the interface has come. The page says that it is opening
    /// if that takes more than a moment.
    pub fn wait(self, asked: Waiting) {
        self.waiting.update_value(|waiting| waiting.push(asked));
        self.says.set(String::new());
        set_timeout(move || self.tell(), PATIENCE);
    }

    fn tell(self) {
        let says = self.waiting.try_with_value(|waiting| {
            let waiting = waiting.last()?;
            if self.failed.get_untracked() {
                return Some(self.say(&ui::openingFailed, &[]));
            }
            let lang = self.lang.get_untracked();
            Some(match waiting {
                Waiting::Command(id) => {
                    let title = command_title(id);
                    self.say(&ui::openingCommand, &[("name", if lang == Lang::Es { &title.es } else { &title.en })])
                }
                _ => self.say(&ui::openingMore, &[]),
            })
        });
        if let Some(Some(says)) = says {
            self.says.set(says);
        }
    }

    /// A menu command, chosen from the menus or by its shortcut. The ones a browser allows only
    /// just after a click, opening a page or choosing a file, are done here at once.
    pub fn command(self, id: &str) {
        if super::open_lessons(id, self.lang.get_untracked()) {
            return;
        }
        let kinds: &[&str] = match id {
            "file.open" => &["project", "recipe"],
            "file.import" => &["data"],
            _ => return self.wait(Waiting::Command(id.to_owned())),
        };
        let kinds: Vec<_> = kinds.iter().map(|which| kind(self, which)).collect();
        wasm_bindgen_futures::spawn_local(async move {
            if let Some((file, handle)) = choose_file(&kinds).await {
                self.wait(Waiting::File(file.into(), handle));
            }
        });
    }

    /// What the interface goes on from (`ui/takeover.rs` reads it).
    fn state(self) -> JsValue {
        let sheets = |sheets: &[Arc<Worksheet>]| sheets.iter().map(|sheet| serialize(sheet)).collect::<Vec<_>>();
        let steps = self.history.with_value(|history| {
            let blank = history.past.is_empty() && history.future.is_empty() && *history.present == Worksheet::default();
            (!blank).then(|| {
                serde_json::json!({
                    "past": sheets(&history.past), "present": serialize(&history.present), "future": sheets(&history.future),
                })
            })
        });
        let waiting: js_sys::Array = self.waiting.with_value(|waiting| {
            let asked = waiting.iter().map(|asked| match asked {
                Waiting::Command(id) => object(&[("command", id.as_str().into())]),
                Waiting::Click(selector) => object(&[("click", (*selector).into())]),
                Waiting::File(file, handle) => object(&[("file", file.clone()), ("handle", handle.clone())]),
            });
            asked.collect()
        });
        let state = serde_json::json!({
            "lang": super::code(self.lang.get_untracked()),
            "steps": steps,
            "place": self.grid.with_value(|grid| grid.map(super::grid::GridPlace::now)),
            "notice": self.notice.get_untracked(),
            "follow": self.follow.get_untracked(),
        });
        object(&[("state", JSON::parse(&state.to_string()).unwrap_or(JsValue::NULL)), ("waiting", waiting.into())])
    }
}

/// What the person's hands are doing, by the clock.
#[derive(Default)]
struct Hands {
    down: bool,
    last: f64,
    /// When the language list was opened, while it may be.
    list: Option<f64>,
}

/// Follow the person's hands on the whole page, and say whether they are off it: no button or finger
/// down, no key, turn of the wheel or scroll for a moment, no menu or list open, no cell being edited.
fn follow_hands(app: App) -> (impl Fn() -> bool + 'static, Vec<WindowListenerHandle>) {
    let hands = Rc::new(RefCell::new(Hands::default()));
    let on = |change: fn(&mut Hands, &web_sys::Event)| {
        let hands = Rc::clone(&hands);
        move |event: web_sys::Event| {
            let mut hands = hands.borrow_mut();
            hands.last = js_sys::Date::now();
            change(&mut hands, &event);
        }
    };
    /// The language list may have opened, or closed: with a key it opens on all but Tab and Escape.
    fn opened(hands: &mut Hands, event: &web_sys::Event) {
        let list = event.target().is_some_and(|target| target.dyn_into::<web_sys::HtmlSelectElement>().is_ok());
        let passes = event.dyn_ref::<web_sys::KeyboardEvent>().is_some_and(|event| ["Tab", "Escape"].contains(&event.key().as_str()));
        hands.list = (list && !passes).then_some(hands.last);
    }
    fn pressed(hands: &mut Hands, event: &web_sys::Event) {
        hands.down = true;
        opened(hands, event);
    }
    fn released(hands: &mut Hands, _: &web_sys::Event) {
        hands.down = false;
    }
    fn closed(hands: &mut Hands, _: &web_sys::Event) {
        hands.list = None;
    }
    fn moved(_: &mut Hands, _: &web_sys::Event) {}
    let (down, up, cancelled, key, key_up) = (on(pressed), on(released), on(released), on(opened), on(moved));
    let (wheel, scroll, change, blur) = (on(moved), on(moved), on(closed), on(closed));
    let listeners = vec![
        window_event_listener(ev::pointerdown, move |event| down(event.into())),
        window_event_listener(ev::pointerup, move |event| up(event.into())),
        window_event_listener(ev::pointercancel, move |event| cancelled(event.into())),
        window_event_listener(ev::keydown, move |event| key(event.into())),
        window_event_listener(ev::keyup, move |event| key_up(event.into())),
        window_event_listener(ev::wheel, move |event| wheel(event.into())),
        window_event_listener(ev::change, change),
        window_event_listener(ev::focusout, move |event| blur(event.into())),
        window_event_listener(ev::scroll, scroll),
    ];
    let place = StoredValue::new((0.0, 0.0));
    let off = move || {
        let now = js_sys::Date::now();
        // A grid's own scrolling does not reach the window, so where it is tells.
        let at = app.grid.with_value(|grid| grid.map(super::grid::GridPlace::now)).map_or((0.0, 0.0), |at| (at[4], at[5]));
        if place.get_value() != at {
            place.set_value(at);
            hands.borrow_mut().last = now;
        }
        let hands = hands.borrow();
        !hands.down
            && now - hands.last >= STILL_MS
            && hands.list.is_none_or(|opened| now - opened >= LIST_MS)
            && !app.grid.with_value(|grid| grid.is_some_and(super::grid::GridPlace::busy))
            && document().query_selector("[role=menubar] [aria-expanded=true]").ok().flatten().is_none()
    };
    (off, listeners)
}

/// Draw the screen in `parent`, and what the interface takes it over by (`HANDLE`).
pub(crate) fn start(parent: web_sys::HtmlElement, commit: String, sheet: Worksheet) -> JsValue {
    let owner = Owner::new();
    let preferences = stored_preferences();
    let lang = initial_lang();
    document().set_title("StatLab SPC");
    let mac = window().navigator().user_agent().is_ok_and(|agent| crate::shell::is_mac(&agent));
    let follow = storage().and_then(|storage| storage.get_item("statlab.followData").ok().flatten()).as_deref() != Some("off");
    let sheet = Arc::new(sheet);
    let app = owner.with(|| App {
        lang: RwSignal::new(lang),
        mac,
        regional: RwSignal::new(preferences.regional(browser_regional())),
        sheet: RwSignal::new(Arc::clone(&sheet)),
        history: StoredValue::new(History::new(sheet)),
        selection: StoredValue::new(Range { top: 0, left: 0, bottom: 0, right: 0 }),
        brush: Brushing { state: RwSignal::new(Brush::default()), show_row: RwSignal::new((0, 0)) },
        grid: StoredValue::new_local(None),
        notice: RwSignal::new(String::new()),
        follow: RwSignal::new(follow),
        waiting: StoredValue::new_local(Vec::new()),
        says: RwSignal::new(String::new()),
        failed: RwSignal::new(false),
        env: StoredValue::new_local(Env { store: Store(sheet_store()), saving: None }),
    });
    let mounted = owner.with(|| super::layout::mount(app, parent, commit));
    let (off, listeners) = owner.with(|| follow_hands(app));
    let take = Closure::<dyn Fn() -> JsValue>::new(move || if off() { app.state() } else { JsValue::NULL });
    let held = RefCell::new(Some((mounted, listeners, owner)));
    let leave = Closure::<dyn Fn()>::new(move || {
        if let Some((mounted, listeners, owner)) = held.take() {
            // The interface saves from here on.
            app.env.update_value(|env| env.saving = None);
            for listener in listeners {
                listener.remove();
            }
            drop(mounted);
            drop(owner);
        }
    });
    let failed = Closure::<dyn Fn()>::new(move || {
        if app.failed.try_set(true).is_none() {
            app.tell();
        }
    });
    object(&[("take", take.into_js_value()), ("leave", leave.into_js_value()), ("failed", failed.into_js_value())])
}
