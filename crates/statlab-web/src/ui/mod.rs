//! The interface in Rust: the shell (R8: the app bar with the menus, the project's name and the
//! language picker, the status bar, the keyboard shortcuts, the page's language and title), the
//! worksheet grid (R9, `grid.rs`), and since R10 the whole app (`app.rs` and `layout.rs`) with the
//! Output pane, every dialog, the super calculator, live results, reports, recipes and examples,
//! started on the page by `start_page`, with the settings `cargo xtask build` writes into it (a
//! translation of v1's `src/main.ts`), and in the tests by `startApp` (src/app/shell.ts). Translated from v1's
//! `src/app/App.tsx` (the header, footer, shortcuts and title), `src/i18n/I18nProvider.tsx` and
//! `src/i18n/i18n.ts`; the menu bar is `menubar.rs`.

mod advanced_dialogs;
mod advanced_graph_dialogs;
mod analyses;
mod anom_dialogs;
mod anova_dialogs;
mod app;
mod assistant;
mod association_dialogs;
mod autosave;
mod basic_dialogs;
mod brush;
mod calc_tools;
mod capability_dialogs;
mod capability_more_dialogs;
mod category_dialogs;
mod category_regression_dialogs;
mod cluster_dialogs;
mod control_dialogs;
mod data_tools;
mod design_analysis_dialogs;
mod design_power_dialogs;
mod designs_dialogs;
mod dialog;
mod distribution_dialogs;
mod doe_dialogs;
mod dominant_cause_dialogs;
mod end_count_dialogs;
mod engine;
mod equal_variances_dialogs;
mod equivalence_dialogs;
mod examples;
mod factor_plots_dialogs;
mod file_access;
mod file_dialogs;
// P12: the random forest.
mod forest_dialogs;
mod gage_dialogs;
mod graph_builder;
mod graph_dialogs;
mod grid;
mod guide;
mod history_dialog;
mod layout;
mod live;
mod means_dialogs;
mod menubar;
mod mixture_dialogs;
mod nonparametrics_dialogs;
mod open_link;
mod output;
mod plant_floor;
mod plant_floor_setup;
mod power_dialogs;
mod pre_control_oee_dialogs;
mod preferences_dialog;
mod remember;
// P9: trend analysis and decomposition.
// P9: the correlograms.
mod correlogram_dialogs;
mod project;
mod quality_dialogs;
mod rare_events_dialogs;
mod recipe_dialogs;
mod regression_dialogs;
// P11: nonlinear, orthogonal and partial least squares regression.
mod curve_dialogs;
mod relation_dialogs;
mod report_dialog;
mod report_problem;
mod resampling_dialogs;
mod sample_size_dialogs;
mod sheet;
mod simulators;
mod smoothing_dialogs;
mod special_charts_dialogs;
mod splitter;
mod super_calc;
mod surface_dialogs;
mod tables_dialogs;
mod taguchi_dialogs;
mod time_series_trend_dialogs;
// P9: principal components and item analysis.
mod principal_components_item_dialogs;
// P11: MANOVA and the multivariate methods.
mod multi_dialogs;
// P12: the decision tree.
// P12: gradient boosting.
mod boosting_dialogs;
// P12: model comparison.
mod comparison_dialogs;
mod time_weighted_dialogs;
mod tolerance_sampling_dialogs;
mod tools;
mod tree_dialogs;
mod updates;
mod variation_dialogs;
mod vda5_acceptance_dialogs;
mod workspace;
mod workspace_tool;
// P9: Winters' method.
mod winters_dialogs;
// P11: the mixed effects model and the expanded gage R&R.
mod gage_expanded_dialogs;
mod mixed_dialogs;
// P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
mod arima_dialogs;
// P11: Cox regression and repairable systems.
mod cox_dialogs;
mod repairable_dialogs;
// P11: the distribution analysis of life data.
mod life_distribution_dialogs;
// P11: accelerated life testing, regression with life data and probit analysis.
mod life_stress_dialogs;
// P11: test plans, warranty analysis and the stability study.
mod reliability_plans_dialogs;
// P11: distribution identification, Johnson and automated capability.
mod fits_dialogs;

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::OnceLock;

use leptos::ev;
use leptos::prelude::*;
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_report::examples::menus::{MENUS, MenuEntry, Submenu};
use statlab_report::i18n::{Lang, Localized, report_problem as report_words, strings as ui, translate};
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

/// The shell: its state, which the parts it mounts share, and what JavaScript reads back.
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
        let listener = listen_keys(
            self.mac,
            Rc::new(move |id: &str| call(&on_command, id)),
            Rc::new(move || _ = undo.call0(&JsValue::NULL)),
            Rc::new(move || _ = redo.call0(&JsValue::NULL)),
        );
        Mounted(Some(Box::new(listener)))
    }
}

thread_local! {
    /// The app the page started, kept for the page's life: were it dropped, the app would leave
    /// the page.
    static PAGE: RefCell<Option<Mounted>> = const { RefCell::new(None) };
}

/// The page's start, a translation of v1's `src/main.ts`: when the page holds the build's settings
/// (`<script type="application/json" id="statlab-start">`, which `cargo xtask build` writes), start
/// the app in `#root` with them: `commit`, `worker` (the engine's worker script), `serviceWorker`
/// (whether to register /sw.js, as only the production build has one), `guides`, `learnLinks`,
/// `formulaLinks`, `learnSummaries` and `rustSource`. Without them (the tests) it does nothing.
#[wasm_bindgen(start)]
pub fn start_page() {
    // In Node (the tests) there is no window or document, and outside StatLab's page no settings.
    let Some(page) = web_sys::window().and_then(|window| window.document()) else { return };
    let Some(settings) = page.get_element_by_id("statlab-start") else { return };
    let Some(root) = page.get_element_by_id("root").and_then(|root| root.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
    let settings = js_sys::JSON::parse(&settings.text_content().unwrap_or_default()).unwrap_or(JsValue::NULL);
    // The service worker that keeps StatLab working offline exists only in the production build.
    let container = get(&window().navigator(), "serviceWorker");
    let updates = if get(&settings, "serviceWorker").is_truthy() && !container.is_undefined() {
        JsValue::from(updates::register_updates(container, JsValue::UNDEFINED))
    } else {
        object(&[("status", "off".into())])
    };
    let worker = get(&settings, "worker").as_string().unwrap_or_default();
    let make_worker = Closure::<dyn Fn() -> JsValue>::new(move || {
        let options = web_sys::WorkerOptions::new();
        options.set_type(web_sys::WorkerType::Module);
        options.set_name("StatLab engine");
        web_sys::Worker::new_with_options(&worker, &options).map(JsValue::from).unwrap_or(JsValue::NULL)
    });
    let options = object(&[
        ("updates", updates),
        ("makeWorker", make_worker.into_js_value()),
        ("guides", get(&settings, "guides")),
        ("learnLinks", get(&settings, "learnLinks")),
        ("formulaLinks", get(&settings, "formulaLinks")),
        ("learnSummaries", get(&settings, "learnSummaries")),
        ("commit", get(&settings, "commit")),
        ("rustSource", get(&settings, "rustSource")),
    ]);
    // The page's own first screen (index.html) has done its work.
    if let Some(welcome) = page.get_element_by_id("welcome") {
        welcome.remove();
    }
    let mounted = start_app(root, options);
    PAGE.with(|page| *page.borrow_mut() = Some(mounted));
}

/// Start the app in `parent`. `options` may hold `store` and `session` (where the worksheet and the
/// rest of the project are kept between visits: objects with `load()`, `save(value)` and
/// `flush(value)`; by default this browser's), `author`, `regional` (v1's `Regional`), `follow`,
/// `makeWorker` (the engine's worker, made when first needed), `updates` (`subscribe`, `status`,
/// `check` and `apply`), `guides` (the guide's JSON by language), `learnLinks`, `formulaLinks`,
/// `learnSummaries`, `commit` and `rustSource` (the engine's own Rust for Show code: `revision`,
/// the files of each `commands` and where `files` are).
#[wasm_bindgen(js_name = startApp)]
pub fn start_app(parent: web_sys::HtmlElement, options: JsValue) -> Mounted {
    // A bug's message, in the console, before the WebAssembly stops.
    std::panic::set_hook(Box::new(|info| web_sys::console::error_1(&info.to_string().into())));
    let option = |key: &str| Some(get(&options, key)).filter(|value| !value.is_undefined() && !value.is_null());
    let options = app::Options {
        store: option("store"),
        session: option("session"),
        author: option("author").and_then(|value| value.as_string()),
        regional: option("regional").map(|value| regional_of(&value)),
        make_worker: get(&options, "makeWorker").dyn_into().unwrap_or_else(|_| js_sys::Function::new_no_args("")),
        updates: option("updates").unwrap_or_else(|| object(&[("status", "off".into())])),
        follow: option("follow").and_then(|value| value.as_bool()),
        guides: get(&options, "guides"),
        learn: get(&options, "learnLinks"),
        formulas: get(&options, "formulaLinks"),
        summaries: get(&options, "learnSummaries"),
        commit: get(&options, "commit").as_string().unwrap_or_default(),
        rust_source: get(&options, "rustSource"),
    };
    Mounted(Some(app::start(Shell::new(), parent, options)))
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

fn status_bar(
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
