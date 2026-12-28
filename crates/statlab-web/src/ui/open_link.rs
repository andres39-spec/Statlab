//! A visit to `/?open=<project>` (`links.rs`): the project the Learn site's exercises and paths link
//! to, opened as Help › Examples opens one, once the work kept from the last visit is back, so
//! StatLab asks before replacing it.

use leptos::prelude::*;
use leptos::task::spawn_local;
use statlab_report::i18n::strings as ui;
use wasm_bindgen::JsValue;

use super::app::App;

/// Open the project the page's address asks for, if it does.
pub(crate) fn open(app: App) {
    let Ok(query) = window().location().search() else { return };
    let Some(path) = crate::links::project_to_open(&query) else { return };
    // Off the address, so reloading the page keeps the work done since.
    if let Ok(history) = window().history() {
        _ = history.replace_state_with_url(&JsValue::NULL, "", Some("/"));
    }
    let name = path.rsplit('/').next().unwrap_or_default().to_owned();
    spawn_local(async move {
        match super::examples::fetch_text(&path).await {
            Ok(text) => super::project::open_text(app, name, text, move || app.from_top.update(|n| *n += 1)),
            Err(_) => app.message(super::app::localized(&ui::logOpenTitle), &ui::errorRead, &[("name", name)], "error", true),
        }
    });
}
