//! What the whole interface (`ui`) and its first screen (`first`) share, so that one can take the
//! other's place without anyone seeing it: the app bar with the menus, the worksheet's pane, the
//! status bar, the keyboard shortcuts, the page's language, theme and text size, and the welcome
//! page. Each of the two compiles this file, the grid, the menu bar and the bar between the panes
//! as its own (`first/mod.rs`).

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::OnceLock;

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use statlab_report::examples::menus::{MENUS, MenuEntry, Submenu};
use statlab_report::i18n::{Lang, Localized, report_problem as report_words, strings as ui, translate};
use wasm_bindgen::prelude::*;

use super::menubar::MenuBar;
use crate::preferences::{Preferences, STORAGE_KEY};
use crate::shell::{Keys, is_undo_redo, matches_shortcut, shortcuts};

/// The undo shortcut, for help texts (v1's `undoKeys`).
pub(crate) fn undo_keys(mac: bool) -> &'static str {
    if mac { "⌘Z" } else { "Ctrl+Z" }
}

pub(crate) fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

/// Where the language chosen is kept in the browser, as v1 keeps it.
pub(crate) const LANG_STORAGE_KEY: &str = "statlab.lang";

pub(crate) const LANGS: [(Lang, &str, &str); 2] = [(Lang::En, "en", "English"), (Lang::Es, "es", "Español")];

pub(crate) fn code(lang: Lang) -> &'static str {
    LANGS.iter().find(|(each, ..)| *each == lang).map_or("en", |(_, code, _)| code)
}

pub(crate) fn lang_of(code: &str) -> Option<Lang> {
    LANGS.iter().find(|(_, each, _)| *each == code).map(|(lang, ..)| *lang)
}

/// The saved choice first, then the browser's language, then English.
pub(crate) fn initial_lang() -> Lang {
    let window = window();
    // Storage can be blocked (private windows, site policies): fall through.
    if let Ok(Some(storage)) = window.local_storage()
        && let Ok(Some(saved)) = storage.get_item(LANG_STORAGE_KEY)
        && let Some(lang) = lang_of(&saved)
    {
        return lang;
    }
    if window.navigator().language().is_some_and(|language| language.to_lowercase().starts_with("es")) { Lang::Es } else { Lang::En }
}

pub(crate) fn save_lang(lang: Lang) {
    // Not remembering the choice is harmless.
    if let Ok(Some(storage)) = window().local_storage() {
        _ = storage.set_item(LANG_STORAGE_KEY, code(lang));
    }
}

/// The top menus, as the menu bar walks them.
pub(crate) fn top_menus() -> &'static [Submenu] {
    static TOP: OnceLock<Vec<Submenu>> = OnceLock::new();
    TOP.get_or_init(|| MENUS.iter().filter_map(|entry| if let MenuEntry::Submenu(menu) = entry { Some(*menu) } else { None }).collect())
}

pub(crate) fn get(target: &JsValue, key: &str) -> JsValue {
    js_sys::Reflect::get(target, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED)
}

pub(crate) fn object(pairs: &[(&str, JsValue)]) -> JsValue {
    let object = js_sys::Object::new();
    for (key, value) in pairs {
        _ = js_sys::Reflect::set(&object, &JsValue::from_str(key), value);
    }
    object.into()
}

/// Listen for the keyboard shortcuts on the whole page: each command's (`on_command` gets its id),
/// and undo and redo, which go to the worksheet unless focus is in a text field.
pub(crate) fn listen_keys(mac: bool, on_command: Rc<dyn Fn(&str)>, undo: Rc<dyn Fn()>, redo: Rc<dyn Fn()>) -> impl Any {
    let commands = shortcuts(MENUS);
    let handle = window_event_listener(ev::keydown, move |event| {
        if event.default_prevented() || document().query_selector("dialog[open]").ok().flatten().is_some() {
            return;
        }
        let key = event.key();
        let keys = Keys { key: &key, ctrl: event.ctrl_key(), meta: event.meta_key(), alt: event.alt_key(), shift: event.shift_key() };
        if is_undo_redo(keys) {
            // The grid handles these itself; elsewhere (the menu bar after a command, say) they
            // still undo the worksheet, unless focus is in a text field, which has its own undo.
            let target = event.target().and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok());
            if target
                .is_some_and(|target| target.is_content_editable() || target.closest("input, textarea, select").ok().flatten().is_some())
            {
                return;
            }
            event.prevent_default();
            if key.to_lowercase() == "y" || event.shift_key() {
                redo()
            } else {
                undo()
            }
            return;
        }
        let Some((id, _)) = commands.iter().find(|(_, shortcut)| matches_shortcut(keys, *shortcut, mac)) else { return };
        event.prevent_default(); // Keep the browser's own Save page / Open file dialogs away.
        on_command(id);
    });
    Listener(Some(handle))
}

/// A window listener, removed when dropped.
struct Listener(Option<WindowListenerHandle>);

impl Drop for Listener {
    fn drop(&mut self) {
        if let Some(handle) = self.0.take() {
            handle.remove();
        }
    }
}

/// Screen readers and the browser's spell checking and hyphenation follow <html lang>.
pub(crate) fn show_lang(lang: Lang) {
    if let Some(root) = document().document_element() {
        _ = root.set_attribute("lang", code(lang));
    }
}

pub(crate) fn set_language(signal: RwSignal<Lang>, lang: Lang, listeners: &Rc<RefCell<Vec<(u32, js_sys::Function)>>>) {
    signal.set(lang);
    show_lang(lang);
    save_lang(lang);
    // Copied first, so a listener may stop listening.
    let current: Vec<js_sys::Function> = listeners.borrow().iter().map(|(_, listener)| listener.clone()).collect();
    for listener in current {
        _ = listener.call0(&JsValue::NULL);
    }
}

pub(crate) fn t(text: Localized, lang: RwSignal<Lang>) -> impl Fn() -> &'static str + Copy {
    move || text.get(lang.get())
}

pub(crate) fn app_bar(
    lang: RwSignal<Lang>,
    project: RwSignal<(Option<String>, bool)>,
    mac: bool,
    id_base: &'static str,
    on_select: UnsyncCallback<String>,
    listeners: Rc<RefCell<Vec<(u32, js_sys::Function)>>>,
) -> impl IntoView {
    let lang_id = format!("{id_base}-lang");
    // Memos, so the project's name is drawn again only when it changes.
    let name = Memo::new(move |_| project.with(|(name, _)| name.clone()));
    let dirty = Memo::new(move |_| project.with(|(_, dirty)| *dirty));
    view! {
        <header class="appbar">
            <h1 class="brand">
                <img class="brand__logo" src="/favicon.svg" alt="" width="24" height="24" />
                <span class="brand__name">{t(ui::appName, lang)}</span>
                <span class="brand__edition">{t(ui::appEdition, lang)}</span>
            </h1>
            <button
                type="button"
                class="brand__beta"
                title=t(report_words::betaTitle, lang)
                aria-label=t(report_words::betaTitle, lang)
                on:click=move |_| on_select.run("help.report".to_owned())
            >
                {t(report_words::betaLabel, lang)}
            </button>
            <MenuBar menus=top_menus() label=Signal::derive(move || t(ui::mainMenu, lang)().to_owned()) lang=lang.into() mac=mac id_base=id_base on_select=on_select />
            <div class="appbar__tools">
                {move || {
                    name
                        .get()
                        .map(|name| {
                            view! {
                                <span class="appbar__project" title=name.clone()>
                                    {name.clone()}
                                    {move || {
                                        dirty
                                            .get()
                                            .then(|| {
                                                view! {
                                                    <span class="appbar__dirty" aria-hidden="true">"•"</span>
                                                    <span class="sr-only">", " {t(ui::unsavedChanges, lang)}</span>
                                                }
                                            })
                                    }}
                                </span>
                            }
                        })
                }}
                <label for=lang_id.clone() class="sr-only">{t(ui::language, lang)}</label>
                <select
                    id=lang_id
                    class="lang-select"
                    on:change=move |event| {
                        if let Some(next) = lang_of(&event_target_value(&event)) {
                            set_language(lang, next, &listeners);
                        }
                    }
                >
                    {LANGS
                        .iter()
                        .map(|(each, code, name)| {
                            let each = *each;
                            view! { <option value=*code lang=*code prop:selected=move || lang.get() == each>{*name}</option> }
                        })
                        .collect_view()}
                </select>
            </div>
        </header>
    }
}

pub(crate) fn status_bar(
    lang: RwSignal<Lang>,
    update: RwSignal<String>,
    commit: String,
    check: js_sys::Function,
    apply: js_sys::Function,
    on_select: UnsyncCallback<String>,
) -> impl IntoView {
    let message = move || {
        Some(match update.get().as_str() {
            "checking" => ui::updateChecking,
            "downloading" => ui::updateDownloading,
            "latest" => ui::updateLatest,
            "failed" => ui::updateFailed,
            _ => return None,
        })
        .map(|text| text.get(lang.get()))
    };
    // Memos, so the Reload and Check buttons stay put (and keep focus) while the status changes.
    let ready = Memo::new(move |_| update.with(|status| status == "ready"));
    let busy = move || update.with(|status| status == "checking" || status == "downloading");
    let show_check = Memo::new(move |_| update.with(|status| status != "off" && status != "ready"));
    view! {
        <footer class="statusbar">
            <span>{t(ui::dataStaysLocal, lang)}</span>
            <span class="statusbar__end">
                <span role="status" class="statusbar__update">
                    {move || {
                        if ready.get() {
                            let apply = apply.clone();
                            view! {
                                {t(ui::updateReady, lang)}
                                " "
                                <button
                                    type="button"
                                    class="statusbar__reload"
                                    title=t(ui::updateReloadTitle, lang)
                                    on:click=move |_| {
                                        _ = apply.call0(&JsValue::NULL);
                                    }
                                >
                                    {t(ui::updateReload, lang)}
                                </button>
                            }
                                .into_any()
                        } else {
                            message().into_any()
                        }
                    }}
                </span>
                <span class="statusbar__build">{move || translate(&ui::build, lang.get(), &[("commit", &commit)])}</span>
                // Stays put while a check runs, so keyboard focus is not lost; the status says what is happening.
                {move || {
                    show_check
                        .get()
                        .then(|| {
                            let check = check.clone();
                            view! {
                                <button
                                    type="button"
                                    class="statusbar__check"
                                    title=t(ui::updateCheckTitle, lang)
                                    aria-disabled=move || busy().to_string()
                                    on:click=move |_| {
                                        _ = check.call0(&JsValue::NULL);
                                    }
                                >
                                    {t(ui::updateCheck, lang)}
                                </button>
                            }
                        })
                }}
                <button type="button" class="statusbar__check" on:click=move |_| on_select.run("help.report".to_owned())>
                    {t(report_words::button, lang)}
                </button>
            </span>
        </footer>
    }
}

/// A page's style sheets' rules for dark mode apply by the system's setting, or always or never
/// for a theme of one's own. The rules themselves change, so each style has one dark version
/// whoever wrote it.
pub(crate) fn show_theme(theme: &str) {
    let get = |object: &JsValue, key: &str| js_sys::Reflect::get(object, &key.into()).unwrap_or(JsValue::UNDEFINED);
    let count = |list: &JsValue| get(list, "length").as_f64().unwrap_or(0.0) as u32;
    let each = |list: &JsValue, i: u32| js_sys::Reflect::get_u32(list, i).unwrap_or(JsValue::UNDEFINED);
    let page = document();
    let sheets = get(&page, "styleSheets");
    let media = match theme {
        "dark" => "all",
        "light" => "not all",
        _ => "(prefers-color-scheme: dark)",
    };
    for i in 0..count(&sheets) {
        // A style sheet from elsewhere (a browser's extension) keeps its rules to itself.
        let rules = get(&each(&sheets, i), "cssRules");
        if rules.is_undefined() {
            continue;
        }
        for j in 0..count(&rules) {
            let rule = each(&rules, j);
            let list = get(&rule, "media");
            let text = get(&list, "mediaText").as_string().unwrap_or_default();
            let marked = get(&rule, "statlabDark").is_truthy();
            if marked || text.contains("prefers-color-scheme: dark") {
                _ = js_sys::Reflect::set(&rule, &"statlabDark".into(), &true.into());
                _ = js_sys::Reflect::set(&list, &"mediaText".into(), &media.into());
            }
        }
    }
    let Some(root) = page.document_element().and_then(|root| root.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
    // Form fields and scroll bars follow the color scheme.
    _ = match theme {
        "system" => root.style().remove_property("color-scheme").map(|_| ()),
        theme => root.style().set_property("color-scheme", theme),
    };
}

/// The whole interface larger, its text with it.
pub(crate) fn show_text_size(size: u32) {
    let Some(root) = document().document_element().and_then(|root| root.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
    _ = if size == 100 { root.style().remove_property("zoom").map(|_| ()) } else { root.style().set_property("zoom", &format!("{size}%")) };
}

/// Shows the page as the preferences say.
pub(crate) fn show_page(preferences: &Preferences) {
    show_theme(preferences.theme);
    show_text_size(preferences.text_size);
}

/// The preferences this browser keeps.
pub(crate) fn stored_preferences() -> Preferences {
    storage().and_then(|storage| storage.get_item(STORAGE_KEY).ok().flatten()).map(|text| Preferences::read(&text)).unwrap_or_default()
}

/// Keep these preferences in this browser; not remembering them is harmless.
pub(crate) fn store_preferences(preferences: &Preferences) {
    if let Some(storage) = storage() {
        _ = match preferences.write() {
            Some(text) => storage.set_item(STORAGE_KEY, &text),
            None => storage.remove_item(STORAGE_KEY),
        };
    }
}

/// Help › Learn statistics and Learning paths: web pages, so they open beside the app; whether the
/// command was one of them.
pub(crate) fn open_lessons(id: &str, lang: Lang) -> bool {
    let path = match (id, lang == Lang::Es) {
        ("help.paths", true) => "/es/aprende/rutas/",
        ("help.paths", false) => "/learn/paths/",
        ("help.learn", true) => "/es/aprende/",
        ("help.learn", false) => "/learn/",
        _ => return false,
    };
    _ = window().open_with_url_and_target_and_features(path, "_blank", "noopener");
    true
}

/// Whether a drag carries files (v1's `carriesFiles`).
fn carries_files(event: &web_sys::DragEvent) -> bool {
    event.data_transfer().is_some_and(|transfer| transfer.types().iter().any(|kind| kind.as_string().as_deref() == Some("Files")))
}

/// The worksheet's pane (v1's `WorksheetPane.tsx`): its title, its hint, what it says of the last
/// edit, the place the grid is drawn in, and files dropped on it.
pub(crate) fn worksheet_pane(
    lang: RwSignal<Lang>,
    mac: bool,
    title_id: String,
    notice: RwSignal<String>,
    grid: NodeRef<html::Div>,
    on_file: impl Fn(web_sys::File) + 'static,
) -> impl IntoView {
    let dropping = RwSignal::new(false);
    let labelled = title_id.clone();
    view! {
        <section
            class=move || if dropping.get() { "pane pane--dropping" } else { "pane" }
            aria-labelledby=labelled
            on:dragover=move |event: web_sys::DragEvent| {
                if !carries_files(&event) {
                    return;
                }
                event.prevent_default();
                if let Some(transfer) = event.data_transfer() {
                    transfer.set_drop_effect("copy");
                }
                dropping.set(true);
            }
            on:dragleave=move |event: web_sys::DragEvent| {
                let section = event.current_target().and_then(|target| target.dyn_into::<web_sys::Node>().ok());
                let related = event.related_target().and_then(|target| target.dyn_into::<web_sys::Node>().ok());
                if !section.is_some_and(|section| section.contains(related.as_ref())) {
                    dropping.set(false);
                }
            }
            on:drop=move |event: web_sys::DragEvent| {
                if !carries_files(&event) {
                    return;
                }
                event.prevent_default();
                dropping.set(false);
                if let Some(file) = event.data_transfer().and_then(|transfer| transfer.files()).and_then(|files| files.get(0)) {
                    on_file(file);
                }
            }
        >
            <header class="pane__header">
                <h2 id=title_id class="pane__title">{t(ui::worksheet, lang)}</h2>
                <p class="pane__note">{move || translate(&ui::worksheetHint, lang.get(), &[("undo", undo_keys(mac))])}</p>
                <p class="pane__notice" role="status">{move || notice.get()}</p>
            </header>
            <div class="pane__body pane__body--grid">
                <div class="shell-part" node_ref=grid></div>
                {move || dropping.get().then(|| view! { <div class="pane__drop" aria-hidden="true">{t(ui::dropHint, lang)}</div> })}
            </div>
        </section>
    }
}

/// Leave the welcome page out of this visit: a station that was running goes on where it was.
#[cfg_attr(feature = "first", allow(dead_code))]
pub(crate) fn skip_welcome() {
    if let Some(page) = document().get_element_by_id("welcome") {
        page.remove();
    }
}

/// The welcome page (index.html), which stays until the person chooses OK. The browser itself closes
/// it, so OK works before any WebAssembly has loaded; once one has, it covers the page as a modal
/// dialog, which Escape closes too. Unticked, "Show this page each time" is a preference; `closed`
/// hears that it is kept (both the first screen and the app that took its place may be listening).
pub(crate) fn watch_welcome(closed: impl Fn() + 'static) {
    let Some(page) = document().get_element_by_id("welcome").and_then(|page| page.dyn_into::<web_sys::HtmlDialogElement>().ok()) else {
        return closed();
    };
    let finish = move |page: &web_sys::HtmlDialogElement| {
        if page.is_connected() {
            let again = page.query_selector("input").ok().flatten().and_then(|input| input.dyn_into::<web_sys::HtmlInputElement>().ok());
            if again.is_some_and(|again| !again.checked()) {
                store_preferences(&Preferences { welcome: false, ..stored_preferences() });
            }
            page.remove();
        }
        closed();
    };
    if document().document_element().is_some_and(|root| root.class_list().contains("no-welcome")) {
        page.remove();
        return;
    }
    if !page.open() {
        return finish(&page);
    }
    if !page.matches(":modal").unwrap_or(false) {
        // What the browser drew of it becomes a dialog over the app, scrolled as it was.
        let text = page.query_selector(".welcome__text").ok().flatten();
        let top = text.as_ref().map(web_sys::Element::scroll_top);
        let focus = document().active_element().filter(|focus| page.contains(Some(focus)));
        page.close();
        _ = page.show_modal();
        if let (Some(text), Some(top)) = (text, top) {
            text.set_scroll_top(top);
        }
        // Opening gives OK the focus; someone may have moved on from it.
        if let Some(focus) = focus.and_then(|focus| focus.dyn_into::<web_sys::HtmlElement>().ok()) {
            let options = web_sys::FocusOptions::new();
            options.set_prevent_scroll(true);
            _ = focus.focus_with_options(&options);
        }
    }
    let on_close = {
        let page = page.clone();
        // Closing it to open it over the app says so too, once it is open again.
        Closure::<dyn Fn()>::new(move || {
            if !page.open() {
                finish(&page);
            }
        })
    };
    _ = page.add_event_listener_with_callback("close", on_close.as_ref().unchecked_ref());
    // It closes once, and the page forgets it then.
    on_close.forget();
}
