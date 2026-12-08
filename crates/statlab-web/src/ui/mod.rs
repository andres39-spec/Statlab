//! The interface shell in Rust (R8): the app bar with the menus, the project's name and the
//! language picker, the status bar, the keyboard shortcuts, the page's language and title, and
//! the worksheet grid (R9, `grid.rs`). The page is still v1's React until R10 brings the dialogs and
//! the Output pane; React mounts these parts where v1's `App.tsx` drew them, through one `Shell`
//! (src/app/shell.tsx), and gets the commands chosen and the language back. Translated from v1's
//! `src/app/App.tsx` (the header, footer, shortcuts and title), `src/i18n/I18nProvider.tsx` and
//! `src/i18n/i18n.ts`; the menu bar is `menubar.rs`.

mod analyses;
mod autosave;
mod calc_tools;
mod capability_dialogs;
mod category_dialogs;
mod control_dialogs;
mod data_tools;
mod dialog;
mod distribution_dialogs;
mod graph_dialogs;
mod grid;
mod guide;
mod menubar;
mod output;
mod quality_dialogs;
mod relation_dialogs;
mod sheet;
mod super_calc;
mod tools;
mod updates;

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::OnceLock;

use leptos::ev;
use leptos::prelude::*;
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_report::examples::menus::{MENUS, MenuEntry, Submenu};
use statlab_report::i18n::{Lang, Localized, strings as ui, translate};
use wasm_bindgen::prelude::*;

use crate::shell::{Keys, is_mac, is_undo_redo, matches_shortcut, shortcuts};
use menubar::MenuBar;

/// Where the language chosen is kept in the browser, as v1 keeps it.
const LANG_STORAGE_KEY: &str = "statlab.lang";

const LANGS: [(Lang, &str, &str); 2] = [(Lang::En, "en", "English"), (Lang::Es, "es", "Español")];

fn code(lang: Lang) -> &'static str {
    LANGS.iter().find(|(each, ..)| *each == lang).map_or("en", |(_, code, _)| code)
}

fn lang_of(code: &str) -> Option<Lang> {
    LANGS.iter().find(|(_, each, _)| *each == code).map(|(lang, ..)| *lang)
}

/// The saved choice first, then the browser's language, then English.
fn initial_lang() -> Lang {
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

fn save_lang(lang: Lang) {
    // Not remembering the choice is harmless.
    if let Ok(Some(storage)) = window().local_storage() {
        _ = storage.set_item(LANG_STORAGE_KEY, code(lang));
    }
}

/// The top menus, as the menu bar walks them.
fn top_menus() -> &'static [Submenu] {
    static TOP: OnceLock<Vec<Submenu>> = OnceLock::new();
    TOP.get_or_init(|| MENUS.iter().filter_map(|entry| if let MenuEntry::Submenu(menu) = entry { Some(*menu) } else { None }).collect())
}

fn call(function: &js_sys::Function, value: &str) {
    _ = function.call1(&JsValue::NULL, &JsValue::from_str(value));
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

pub(crate) fn regional_of(value: &JsValue) -> Regional {
    Regional {
        decimal: if get(value, "decimal").as_string().as_deref() == Some(",") { Decimal::Comma } else { Decimal::Point },
        date_order: match get(value, "dateOrder").as_string().as_deref() {
            Some("dmy") => DateOrder::Dmy,
            Some("ymd") => DateOrder::Ymd,
            _ => DateOrder::Mdy,
        },
    }
}

pub(crate) fn regional_object(regional: Regional) -> JsValue {
    let decimal = if regional.decimal == Decimal::Comma { "," } else { "." };
    let order = match regional.date_order {
        DateOrder::Dmy => "dmy",
        DateOrder::Mdy => "mdy",
        DateOrder::Ymd => "ymd",
    };
    object(&[("decimal", decimal.into()), ("dateOrder", order.into())])
}

/// Download a file the browser saves where it keeps downloads: v1's `download`.
pub(crate) fn download(text: &str, mime: &str, name: &str) {
    let parts = js_sys::Array::of1(&JsValue::from_str(text));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type(mime);
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options) else { return };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else { return };
    let Ok(link) = document().create_element("a") else { return };
    let link: web_sys::HtmlAnchorElement = link.unchecked_into();
    link.set_href(&url);
    link.set_download(name);
    link.set_hidden(true);
    if let Some(body) = document().body() {
        _ = body.append_child(&link);
    }
    link.click();
    link.remove();
    set_timeout(move || _ = web_sys::Url::revoke_object_url(&url), std::time::Duration::from_secs(10));
}

/// Something mounted or listened for, until `unmount`. A part mounted in the page keeps the shell's
/// signals with it, so it goes on working if the page lets go of the shell first. Each part is
/// mounted under an owner of its own, not the shell's, which would keep a note of every part for
/// as long as the page lives.
#[wasm_bindgen]
pub struct Mounted(Option<Box<dyn Any>>);

#[wasm_bindgen]
impl Mounted {
    /// Take it out of the page, or stop listening.
    pub fn unmount(&mut self) {
        self.0 = None;
    }
}

/// The shell: its state, which the parts it mounts share, and what React reads back.
#[wasm_bindgen]
pub struct Shell {
    owner: Owner,
    lang: RwSignal<Lang>,
    /// The open project's name, if it has one, and whether it has unsaved changes.
    project: RwSignal<(Option<String>, bool)>,
    /// What the status bar says about updates: v1's `UpdateStatus`.
    update: RwSignal<String>,
    mac: bool,
    listeners: Rc<RefCell<Vec<(u32, js_sys::Function)>>>,
    next_listener: u32,
    next_id: u32,
}

impl Default for Shell {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl Shell {
    /// A shell in the language saved in this browser, or the browser's own.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Shell {
        let owner = Owner::new();
        let (lang, project, update) =
            owner.with(|| (RwSignal::new(initial_lang()), RwSignal::new((None::<String>, false)), RwSignal::new("off".to_owned())));
        show_lang(lang.get_untracked());
        let mac = window().navigator().user_agent().is_ok_and(|agent| is_mac(&agent));
        Shell { owner, lang, project, update, mac, listeners: Rc::default(), next_listener: 0, next_id: 0 }
    }

    /// The interface's language: "en" or "es".
    pub fn lang(&self) -> String {
        code(self.lang.get_untracked()).to_owned()
    }

    /// Change the language, remember it, and tell whoever listens.
    #[wasm_bindgen(js_name = setLang)]
    pub fn set_lang(&self, lang: &str) {
        let Some(lang) = lang_of(lang) else { return };
        set_language(self.lang, lang, &self.listeners);
    }

    /// Call `listener` after each change of language; `offLang` with what this returns stops it.
    #[wasm_bindgen(js_name = onLang)]
    pub fn on_lang(&mut self, listener: js_sys::Function) -> u32 {
        self.next_listener += 1;
        self.listeners.borrow_mut().push((self.next_listener, listener));
        self.next_listener
    }

    #[wasm_bindgen(js_name = offLang)]
    pub fn off_lang(&self, id: u32) {
        self.listeners.borrow_mut().retain(|(each, _)| *each != id);
    }

    /// The open project's name, or none, and whether it has unsaved changes: the app bar and the
    /// page's title show them.
    #[wasm_bindgen(js_name = setProject)]
    pub fn set_project(&self, name: Option<String>, dirty: bool) {
        let name = name.filter(|name| !name.is_empty());
        document().set_title(&match &name {
            Some(name) => format!("{}{name} — StatLab SPC", if dirty { "• " } else { "" }),
            None => "StatLab SPC".to_owned(),
        });
        self.project.set((name, dirty));
    }

    /// v1's update status: off, idle, checking, downloading, latest, failed or ready.
    #[wasm_bindgen(js_name = setUpdateStatus)]
    pub fn set_update_status(&self, status: String) {
        self.update.set(status);
    }

    /// Draw the app bar (the name, the menus, the project's name and the language picker) in
    /// `parent`; `on_command` gets the dotted id of each menu command chosen.
    #[wasm_bindgen(js_name = mountAppBar)]
    pub fn mount_app_bar(&mut self, parent: web_sys::HtmlElement, on_command: js_sys::Function) -> Mounted {
        self.next_id += 1;
        let id_base: &'static str = Box::leak(format!("shell{}", self.next_id).into_boxed_str());
        let (lang, project, mac, listeners) = (self.lang, self.project, self.mac, self.listeners.clone());
        let handle = leptos::mount::mount_to(parent, move || {
            let on_select = UnsyncCallback::new(move |id: String| call(&on_command, &id));
            app_bar(lang, project, mac, id_base, on_select, listeners)
        });
        Mounted(Some(Box::new((handle, self.owner.clone()))))
    }

    /// Draw the status bar in `parent`, for build `commit`; `check` looks for updates and `apply`
    /// switches to the one downloaded.
    #[wasm_bindgen(js_name = mountStatusBar)]
    pub fn mount_status_bar(
        &self,
        parent: web_sys::HtmlElement,
        commit: String,
        check: js_sys::Function,
        apply: js_sys::Function,
    ) -> Mounted {
        let (lang, update) = (self.lang, self.update);
        let handle = leptos::mount::mount_to(parent, move || status_bar(lang, update, commit, check, apply));
        Mounted(Some(Box::new((handle, self.owner.clone()))))
    }

    /// Draw the worksheet grid in `parent`, named by the element `labelled_by`, showing `worksheet`
    /// (v1's `Worksheet`) in the `regional` conventions; see `grid::mount` for the `handlers`.
    #[wasm_bindgen(js_name = mountGrid)]
    pub fn mount_grid(
        &mut self,
        parent: web_sys::HtmlElement,
        labelled_by: String,
        worksheet: JsValue,
        regional: JsValue,
        handlers: JsValue,
    ) -> grid::Grid {
        grid::mount(self, parent, labelled_by, &worksheet, &regional, &handlers)
    }

    /// Draw the Output pane in `parent`, in the `regional` conventions; see `output::mount` for the
    /// `handlers`.
    /// Opens a Data or Calc command's dialog (`ToolHost`) on the page's worksheet, with the
    /// selection it started from; `handlers` holds the page's `apply(change, log)`, `report(log)`,
    /// `close()`, `learnLink(tool, lang)` and `formulaLink(tool, lang)`. Nothing opens for a command
    /// without one.
    #[wasm_bindgen(js_name = openTool)]
    pub fn open_tool(
        &mut self,
        id: &str,
        title: String,
        worksheet: JsValue,
        regional: JsValue,
        selection: JsValue,
        handlers: JsValue,
    ) -> Mounted {
        Mounted(tools::open(self, id, title, &worksheet, regional_of(&regional), &selection, &handlers))
    }

    /// Open Help › How to use StatLab at `section` (such as "shortcuts"), if any; `guides` holds the
    /// guide's JSON in each language (`en`, `es`), and `on_close` is called when the user closes it.
    #[wasm_bindgen(js_name = openGuide)]
    pub fn open_guide(&mut self, section: Option<String>, guides: JsValue, on_close: js_sys::Function) -> Mounted {
        Mounted(Some(guide::open(self, section, &guides, on_close)))
    }

    /// Draw Calc › Super calculator in `parent`; `handlers` holds the page's `close()` and
    /// `openGuide(section)`.
    #[wasm_bindgen(js_name = mountCalculator)]
    pub fn mount_calculator(
        &mut self,
        parent: web_sys::HtmlElement,
        worksheet: JsValue,
        regional: JsValue,
        handlers: JsValue,
    ) -> super_calc::CalcPad {
        self.next_id += 1;
        super_calc::mount(self, format!("calcpad{}", self.next_id), parent, &worksheet, &regional, &handlers)
    }

    #[wasm_bindgen(js_name = mountOutput)]
    pub fn mount_output(&self, parent: web_sys::HtmlElement, regional: JsValue, handlers: JsValue) -> output::OutputPane {
        output::mount(self, parent, &regional, &handlers)
    }

    /// Open a modal dialog titled `title`, with these extra classes, at the end of the page;
    /// `on_close` is called when the user closes it, and the caller then calls its `close`.
    #[wasm_bindgen(js_name = openDialog)]
    pub fn open_dialog(&mut self, title: String, class_name: String, on_close: js_sys::Function) -> dialog::DialogFrame {
        self.next_id += 1;
        dialog::open(&self.owner, self.lang, format!("shell-dialog{}", self.next_id), title, class_name, on_close)
    }

    /// Listen for the keyboard shortcuts on the whole page: each command's (`on_command` gets its
    /// id), and undo and redo, which go to the worksheet unless focus is in a text field.
    #[wasm_bindgen(js_name = listenKeys)]
    pub fn listen_keys(&self, on_command: js_sys::Function, undo: js_sys::Function, redo: js_sys::Function) -> Mounted {
        let mac = self.mac;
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
                if target.is_some_and(|target| {
                    target.is_content_editable() || target.closest("input, textarea, select").ok().flatten().is_some()
                }) {
                    return;
                }
                event.prevent_default();
                let _ =
                    if key.to_lowercase() == "y" || event.shift_key() { redo.call0(&JsValue::NULL) } else { undo.call0(&JsValue::NULL) };
                return;
            }
            let Some((id, _)) = commands.iter().find(|(_, shortcut)| matches_shortcut(keys, *shortcut, mac)) else { return };
            event.prevent_default(); // Keep the browser's own Save page / Open file dialogs away.
            call(&on_command, id);
        });
        Mounted(Some(Box::new(Listener(Some(handle)))))
    }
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
fn show_lang(lang: Lang) {
    if let Some(root) = document().document_element() {
        _ = root.set_attribute("lang", code(lang));
    }
}

fn set_language(signal: RwSignal<Lang>, lang: Lang, listeners: &Rc<RefCell<Vec<(u32, js_sys::Function)>>>) {
    signal.set(lang);
    show_lang(lang);
    save_lang(lang);
    // Copied first, so a listener may stop listening.
    let current: Vec<js_sys::Function> = listeners.borrow().iter().map(|(_, listener)| listener.clone()).collect();
    for listener in current {
        _ = listener.call0(&JsValue::NULL);
    }
}

fn t(text: Localized, lang: RwSignal<Lang>) -> impl Fn() -> &'static str + Copy {
    move || text.get(lang.get())
}

fn app_bar(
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

fn status_bar(
    lang: RwSignal<Lang>,
    update: RwSignal<String>,
    commit: String,
    check: js_sys::Function,
    apply: js_sys::Function,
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
            </span>
        </footer>
    }
}
