//! How the app begins on the page, and takes the place of the first screen (`first`) when a first
//! visit opened with it. The app is drawn, given what the first screen held and put in its place within
//! one task and its microtasks, so the browser never draws anything in between: the two draw the
//! same elements, and the person sees one screen go on.

use leptos::prelude::*;
use leptos::task::tick;
use statlab_data::storage::deserialize;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use super::app::App;
use super::{PAGE, bars, get, stores};

/// Between two looks at whether the person's hands are off the first screen.
const LOOK_MS: i32 = 50;

/// How long the first screen may take to find whether an earlier visit left work.
const UNDRAWN_MS: f64 = 5_000.0;
/// How long the first screen stays for the browser to say whether it keeps StatLab for use offline.
const UPDATES_MS: f64 = 4_000.0;

/// Wait this long.
pub(crate) async fn pause(ms: i32) {
    let later = js_sys::Promise::new(&mut |resolve, _| {
        _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
    });
    _ = JsFuture::from(later).await;
}

/// The first screen, as `first/mod.rs` leaves it on the window.
fn first_screen() -> Option<JsValue> {
    Some(get(&window(), "statlabFirst")).filter(JsValue::is_object)
}

fn forget_first() {
    _ = js_sys::Reflect::delete_property(window().unchecked_ref::<js_sys::Object>(), &"statlabFirst".into());
}

/// Whether the browser has yet to say if it keeps StatLab for use offline (`updates.rs`).
fn updates_pending(options: &JsValue) -> bool {
    let updates = get(options, "updates");
    get(&updates, "subscribe").is_function() && get(&updates, "status").as_string().as_deref() == Some("off")
}

fn call(first: &JsValue, name: &str) -> JsValue {
    let method = get(first, name).dyn_into::<js_sys::Function>();
    method.ok().and_then(|method| method.call0(first).ok()).unwrap_or(JsValue::NULL)
}

/// Start the app on the page, at once or in the first screen's place.
pub(crate) async fn begin(options: JsValue) {
    let Some(root) = document().get_element_by_id("root") else { return };
    // The first screen and what it gives to go on from, once the person's hands are off it. One that
    // never got to be drawn is not waited for.
    let began = js_sys::Date::now();
    let taken = loop {
        let Some(first) = first_screen() else { break None };
        let waited = js_sys::Date::now() - began;
        if !get(&first, "leave").is_function() && waited > UNDRAWN_MS {
            // It finds itself gone, should it still come to draw.
            forget_first();
            break None;
        }
        // Until the updates are known, the status bar would lose its button for them for a moment.
        if updates_pending(&options) && waited < UPDATES_MS {
            pause(LOOK_MS).await;
            continue;
        }
        let state = call(&first, "take");
        if state.is_object() {
            break Some((first, state));
        }
        pause(LOOK_MS).await;
    };
    let place: web_sys::HtmlElement = match taken {
        // Beside the first screen, until it leaves.
        Some(_) => {
            let Ok(place) = document().create_element("div") else { return };
            // As high as the root, so that the grid measures itself as it will be.
            _ = place.set_attribute("style", "height: 100%");
            _ = root.after_with_node_1(&place);
            place.unchecked_into()
        }
        None => {
            root.set_text_content(None);
            root.clone().unchecked_into()
        }
    };
    let (app, mounted) = super::mount_app(place.clone(), options);
    PAGE.with(|page| *page.borrow_mut() = Some(super::Mounted(Some(mounted))));
    if let Some((first, state)) = &taken {
        go_on(app, &root, &place, &get(state, "state")).await;
        call(first, "leave");
        root.remove();
        place.set_id("root");
        _ = place.remove_attribute("style");
        forget_first();
    }
    bars::watch_welcome(move || {
        _ = app.preferences.try_update(|preferences| preferences.welcome = bars::stored_preferences().welcome);
    });
    // For the end-to-end tests: from here on the page is the app's.
    if let Some(page) = document().document_element() {
        _ = page.set_attribute("data-statlab", "ready");
    }
    if let Some((_, state)) = taken {
        run_waiting(app, &place, &get(&state, "waiting"));
    }
}

/// Where `element` is under `root`: which child, at each level.
fn path_to(root: &web_sys::Element, element: &web_sys::Element) -> Option<Vec<u32>> {
    let mut path = Vec::new();
    let mut at = element.clone();
    while &at != root {
        let parent = at.parent_element()?;
        let children = parent.children();
        path.push((0..children.length()).find(|i| children.item(*i).as_ref() == Some(&at))?);
        at = parent;
    }
    path.reverse();
    Some(path)
}

/// Give the app what the first screen held, and the page its scroll and focus.
async fn go_on(app: App, root: &web_sys::Element, place: &web_sys::Element, state: &JsValue) {
    let worksheet = |value: &JsValue| {
        let text = stores::js_text(value)?;
        deserialize(&serde_json::from_str(&text).ok()?)
    };
    let steps = get(state, "steps");
    if steps.is_object()
        && let Some(now) = worksheet(&get(&steps, "present"))
    {
        let list = |key: &str| js_sys::Array::from(&get(&steps, key)).iter().filter_map(|each| worksheet(&each)).collect();
        app.go_on(list("past"), now, list("future"));
    }
    // The browser keeps the language and the box for next time where it can; where it can't, they
    // come from here.
    if let Some(lang) = get(state, "lang").as_string().and_then(|lang| super::lang_of(&lang)) {
        app.lang.set(lang);
        super::show_lang(lang);
    }
    app.follow.set(get(state, "follow").as_bool().unwrap_or(true));
    app.notice.set(get(state, "notice").as_string().unwrap_or_default());
    let at: Vec<f64> = js_sys::Array::from(&get(state, "place")).iter().filter_map(|n| n.as_f64()).collect();
    let at: Option<[f64; 6]> = at.try_into().ok();
    let grid = app.grid.get_value();
    if let (Some(grid), Some(at)) = (grid, at) {
        grid.select(at);
    }
    // Every effect of the above runs in the microtasks these give way to, before the browser draws.
    for _ in 0..4 {
        tick().await;
    }
    if let (Some(grid), Some(at)) = (grid, at) {
        grid.scroll(at);
    }
    let focus = document().active_element().and_then(|focused| path_to(root, &focused));
    let page = (window().scroll_x().unwrap_or_default(), window().scroll_y().unwrap_or_default());
    // Out of the way, so that the app is where the first screen was as the focus and scroll return.
    _ = root.set_attribute("hidden", "");
    window().scroll_to_with_x_and_y(page.0, page.1);
    if let Some(path) = focus {
        let found = path.iter().try_fold(place.clone(), |at, i| at.children().item(*i));
        if let Some(found) = found.and_then(|found| found.dyn_into::<web_sys::HtmlElement>().ok()) {
            let options = web_sys::FocusOptions::new();
            options.set_prevent_scroll(true);
            _ = found.focus_with_options(&options);
        }
    }
    tick().await;
}

/// What the person asked for while the first screen was up, in the order asked.
fn run_waiting(app: App, place: &web_sys::Element, waiting: &JsValue) {
    for asked in js_sys::Array::from(waiting).iter() {
        if let Ok(file) = get(&asked, "file").dyn_into::<web_sys::File>() {
            super::project::open_file(app, file, get(&asked, "handle"));
        } else if let Some(id) = get(&asked, "command").as_string() {
            app.command(&id);
        } else if let Some(selector) = get(&asked, "click").as_string()
            && let Some(button) = place.query_selector(&selector).ok().flatten()
            && let Ok(button) = button.dyn_into::<web_sys::HtmlElement>()
        {
            button.click();
        }
    }
}
