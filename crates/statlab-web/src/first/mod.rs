//! The first screen: the main screen a first visit opens with, in a small WebAssembly file of its own,
//! while the whole interface (`ui`), some twenty times its size, loads behind it. Its menus, worksheet
//! and undo work as the interface's do, since they are the interface's own files compiled again; the
//! interface then takes its place between two frames, with the cells typed, their undo steps, the
//! selection, the scroll and the focus as they were (`ui/takeover.rs`), so nobody sees it change.
//!
//! A command that needs the interface waits for it, and opens as soon as it has come. A visit
//! that finds a worksheet kept by an earlier one opens on it; one that finds results, notes or a
//! workspace too leaves the page to the interface, which alone can show them.

mod app;
#[path = "../ui/autosave.rs"]
mod autosave;
#[path = "../ui/bars.rs"]
mod bars;
#[path = "../ui/file_access.rs"]
#[allow(dead_code)]
mod file_access;
#[path = "../ui/grid.rs"]
mod grid;
mod layout;
#[path = "../ui/menubar.rs"]
mod menubar;
#[path = "../ui/splitter.rs"]
mod splitter;
#[path = "../ui/stores.rs"]
mod stores;

use bars::*;
use leptos::prelude::*;
use wasm_bindgen::prelude::*;

/// Where the interface finds this screen: `window.statlabFirst`, an object whose `take()` gives what
/// to go on from once the person's hands are off it (null until then), whose `leave()` takes it out of
/// the page, and whose `failed()` hears that the interface could not load yet.
const HANDLE: &str = "statlabFirst";

#[wasm_bindgen(start)]
pub fn start_page() {
    std::panic::set_hook(Box::new(|info| web_sys::console::error_1(&info.to_string().into())));
    let Some(page) = web_sys::window().and_then(|window| window.document()) else { return };
    let Some(root) = page.get_element_by_id("root").and_then(|root| root.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
    let settings = page
        .get_element_by_id("statlab-start")
        .and_then(|settings| js_sys::JSON::parse(&settings.text_content().unwrap_or_default()).ok())
        .unwrap_or(JsValue::NULL);
    let commit = get(&settings, "commit").as_string().unwrap_or_default();
    // The welcome page is up already: in the person's theme and language from here on.
    show_page(&stored_preferences());
    show_lang(initial_lang());
    let window: JsValue = window().into();
    // Undecided until the browser says what it keeps of an earlier visit.
    let nothing_yet = Closure::<dyn Fn() -> JsValue>::new(|| JsValue::NULL).into_js_value();
    let undecided = object(&[("take", nothing_yet)]);
    _ = js_sys::Reflect::set(&window, &HANDLE.into(), &undecided);
    wasm_bindgen_futures::spawn_local(async move {
        let kept = if update_waits().await { None } else { stores::kept_worksheet().await };
        // The interface gave this screen up meanwhile, and the page is its own.
        if get(&window, HANDLE) != undecided {
            return;
        }
        let Some(sheet) = kept else {
            _ = js_sys::Reflect::delete_property(window.unchecked_ref::<js_sys::Object>(), &HANDLE.into());
            return;
        };
        watch_welcome(|| ());
        root.set_text_content(None);
        let handle = app::start(root, commit, sheet);
        _ = js_sys::Reflect::set(&window, &HANDLE.into(), &handle);
    });
}

/// Whether a newer version waits to take over, which reloads the page as soon as the interface asks it
/// to (`ui/updates.rs`): nothing worth drawing for so short a while.
async fn update_waits() -> bool {
    let container = get(&window().navigator(), "serviceWorker");
    if !get(&container, "controller").is_truthy() {
        return false;
    }
    let Ok(ask) = get(&container, "getRegistration").dyn_into::<js_sys::Function>() else { return false };
    let Some(promise) = ask.call0(&container).ok().and_then(|promise| promise.dyn_into::<js_sys::Promise>().ok()) else { return false };
    wasm_bindgen_futures::JsFuture::from(promise).await.is_ok_and(|registration| get(&registration, "waiting").is_truthy())
}
