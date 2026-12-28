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
mod bars;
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
mod stores;
mod super_calc;
mod surface_dialogs;
mod tables_dialogs;
mod taguchi_dialogs;
mod takeover;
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

use leptos::prelude::*;
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_report::i18n::Lang;
use wasm_bindgen::prelude::*;

use crate::shell::is_mac;
use bars::*;

fn call(function: &js_sys::Function, value: &str) {
    _ = function.call1(&JsValue::NULL, &JsValue::from_str(value));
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
/// (whether to register /sw.js, as only the production build has one) and `more`, the file with
/// the rest (`guides`, `learnLinks`, `formulaLinks`, `learnSummaries` and `rustSource`), which would
/// make the page itself slow to load. Without them (the tests) it does nothing. Where the first screen
/// (`first`) is up, the app takes its place once the person's hands are off it (`takeover.rs`).
#[wasm_bindgen(start)]
pub fn start_page() {
    // In Node (the tests) there is no window or document, and outside StatLab's page no settings.
    let Some(page) = web_sys::window().and_then(|window| window.document()) else { return };
    let Some(settings) = page.get_element_by_id("statlab-start") else { return };
    let settings = js_sys::JSON::parse(&settings.text_content().unwrap_or_default()).unwrap_or(JsValue::NULL);
    // Registered while the first screen is still up, so that the status bar is the same once it leaves.
    let updates = page_updates(&settings);
    wasm_bindgen_futures::spawn_local(async move {
        let more = match get(&settings, "more").as_string() {
            Some(path) => more_settings(&path).await,
            None => JsValue::NULL,
        };
        takeover::begin(page_options(&settings, updates, &more)).await;
    });
}

/// The settings kept in a file of their own. The app starts without them if they can't be had, its
/// links to the lessons and its guide then missing until the next visit.
async fn more_settings(path: &str) -> JsValue {
    for wait in [0, 1000, 4000] {
        if wait > 0 {
            takeover::pause(wait).await;
        }
        if let Ok(text) = examples::fetch_text(path).await
            && let Ok(more) = js_sys::JSON::parse(&text)
        {
            return more;
        }
    }
    JsValue::NULL
}

/// The service worker that keeps StatLab working offline, which exists only in the production build.
fn page_updates(settings: &JsValue) -> JsValue {
    let container = get(&window().navigator(), "serviceWorker");
    if get(settings, "serviceWorker").is_truthy() && !container.is_undefined() {
        JsValue::from(updates::register_updates(container, JsValue::UNDEFINED))
    } else {
        object(&[("status", "off".into())])
    }
}

/// What `start_app` takes, from the page's settings.
fn page_options(settings: &JsValue, updates: JsValue, more: &JsValue) -> JsValue {
    let worker = get(settings, "worker").as_string().unwrap_or_default();
    let make_worker = Closure::<dyn Fn() -> JsValue>::new(move || {
        let options = web_sys::WorkerOptions::new();
        options.set_type(web_sys::WorkerType::Module);
        options.set_name("StatLab engine");
        web_sys::Worker::new_with_options(&worker, &options).map(JsValue::from).unwrap_or(JsValue::NULL)
    });
    object(&[
        ("updates", updates),
        ("makeWorker", make_worker.into_js_value()),
        ("guides", get(more, "guides")),
        ("learnLinks", get(more, "learnLinks")),
        ("formulaLinks", get(more, "formulaLinks")),
        ("learnSummaries", get(more, "learnSummaries")),
        ("commit", get(settings, "commit")),
        ("rustSource", get(more, "rustSource")),
    ])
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
    Mounted(Some(mount_app(parent, options).1))
}

fn mount_app(parent: web_sys::HtmlElement, options: JsValue) -> (app::App, Box<dyn Any>) {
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
    app::start(Shell::new(), parent, options)
}
