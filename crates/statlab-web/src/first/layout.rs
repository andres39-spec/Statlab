//! The first screen's layout: the interface's (`ui/layout.rs`) as it is with nothing in the project
//! yet, element for element; the end-to-end tests compare the two, and a picture of each.

use std::any::Any;
use std::rc::Rc;

use leptos::html;
use leptos::prelude::*;
use statlab_report::i18n::{brushing, strings as ui};
use wasm_bindgen::prelude::*;

use super::app::{App, Waiting};
use super::t;

/// The interface's first shell numbers itself so (`ui/layout.rs`): the same ids here, so labels and
/// the focus find their elements in either.
const ID_BASE: &str = "shell1";

/// The Output pane with no results.
fn output_pane(app: App) -> impl IntoView {
    let lang = app.lang;
    view! {
        <section class="pane pane--output" aria-labelledby="output-title1">
            <header class="pane__header">
                <h2 id="output-title1" class="pane__title">{t(ui::output, lang)}</h2>
                <span class="pane__actions">
                    <label class="pane__toggle" title=t(ui::followDataTitle, lang)>
                        <input
                            type="checkbox"
                            prop:checked=move || app.follow.get()
                            on:change=move |event| app.set_follow(event_target_checked(&event))
                        />
                        {t(ui::followData, lang)}
                    </label>
                    <button
                        type="button"
                        class="pane__action"
                        title=t(ui::addNoteTitle, lang)
                        on:click=move |_| app.wait(Waiting::Click(".pane__action"))
                    >
                        {t(ui::addNote, lang)}
                    </button>
                    <button type="button" class="pane__action" title=t(ui::clearOutputTitle, lang) disabled=true>
                        {t(ui::clearOutput, lang)}
                    </button>
                </span>
            </header>
            <div class="output__undo" role="status"></div>
            <div class="output__main">
                <div class="pane__body output" role="log" aria-labelledby="output-title1" tabindex="0">
                    <p class="output__empty">{t(ui::outputEmpty, lang)}</p>
                </div>
                <section class="brush" aria-label=t(brushing::panelTitle, lang)>
                    <div class="brush__top">
                        <p class="brush__said" role="status"></p>
                    </div>
                </section>
            </div>
        </section>
    }
}

/// Draw the screen in `parent`; what keeps it there.
pub(crate) fn mount(app: App, parent: web_sys::HtmlElement, commit: String) -> Box<dyn Any> {
    let (lang, mac) = (app.lang, app.mac);
    let grid = NodeRef::<html::Div>::new();
    let share = super::splitter::share();
    let title_id = format!("{ID_BASE}-worksheet");
    let grid_title = title_id.clone();
    let project = RwSignal::new((None::<String>, false));
    let has_updates = !js_sys::Reflect::get(&window().navigator(), &"serviceWorker".into()).is_ok_and(|worker| worker.is_undefined());
    let update = RwSignal::new(if has_updates { "idle" } else { "off" }.to_owned());
    let handle = leptos::mount::mount_to(parent, move || {
        let on_select = UnsyncCallback::new(move |id: String| {
            leptos::prelude::set_timeout(move || app.command(&id), std::time::Duration::ZERO);
        });
        let check = Closure::<dyn Fn()>::new(move || app.wait(Waiting::Click("button.statusbar__check[aria-disabled]"))).into_js_value();
        // No update waits yet: its button is not drawn.
        let apply = Closure::<dyn Fn()>::new(|| ()).into_js_value();
        view! {
            <div class="app">
                <div class="shell-part">{super::app_bar(lang, project, mac, ID_BASE, on_select, Rc::default())}</div>
                <main class="workspace" style=super::splitter::rows(share)>
                    <div class="shell-part">{output_pane(app)}</div>
                    {super::splitter::view(app, share)}
                    {super::worksheet_pane(lang, mac, title_id, app.notice, grid, move |file| {
                        app.wait(Waiting::File(file.into(), JsValue::NULL));
                    })}
                    <div class="shell-part"></div>
                    <div class="shell-part"></div>
                    <div class="shell-part"></div>
                </main>
                <div class="shell-part">{super::status_bar(lang, update, commit, check.unchecked_into(), apply.unchecked_into(), on_select)}</div>
            </div>
            {move || {
                let says = app.says.get();
                (!says.is_empty()).then(|| view! { <p class="opening" role="status">{says}</p> })
            }}
        }
    });
    let mut parts: Vec<Box<dyn Any>> = vec![Box::new(handle)];
    if let Some(parent) = grid.get_untracked() {
        parts.push(super::grid::mount(app, parent.into(), grid_title));
    }
    let keys = super::listen_keys(mac, Rc::new(move |id: &str| app.command(id)), Rc::new(move || app.undo()), Rc::new(move || app.redo()));
    parts.push(Box::new(keys));
    Box::new(parts)
}
