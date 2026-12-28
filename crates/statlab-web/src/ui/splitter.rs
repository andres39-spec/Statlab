//! The bar between the Output pane and the worksheet (P10): dragged by a mouse or a finger, or
//! moved with the arrow keys, it shares the window's height between them; a double click puts it
//! back. It follows the WAI-ARIA window splitter pattern, and this browser remembers where it was
//! left. On narrow screens the panes stack and the page scrolls, so the stylesheet leaves it out.

use leptos::html;
use leptos::prelude::*;
use statlab_report::i18n::{brushing as words, translate};

use super::app::App;
use super::t;

const STORAGE_KEY: &str = "statlab.outputHeight";
/// The Output pane's share of the height, in percent: as drawn first, and how far it goes.
const START: f64 = 44.0;
const LEAST: f64 = 15.0;
const MOST: f64 = 85.0;
/// What an arrow key moves it.
const STEP: f64 = 4.0;

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn stored() -> Option<f64> {
    let share: f64 = storage()?.get_item(STORAGE_KEY).ok()??.parse().ok()?;
    (LEAST..=MOST).contains(&share).then_some(share)
}

/// The Output pane's share, as the layout begins.
pub(crate) fn share() -> RwSignal<f64> {
    RwSignal::new(stored().unwrap_or(START))
}

/// The panes' heights, for the layout's grid.
pub(crate) fn rows(share: RwSignal<f64>) -> impl Fn() -> String + Copy {
    move || format!("--output-share: {0}fr; --sheet-share: {1}fr;", share.get(), 100.0 - share.get())
}

pub(crate) fn view(app: App, share: RwSignal<f64>) -> impl IntoView {
    let lang = app.lang;
    let bar = NodeRef::<html::Div>::new();
    // Where in the bar the drag took hold, while there is one.
    let held = StoredValue::new(None::<f64>);
    let set = move |to: f64| {
        let to = to.clamp(LEAST, MOST).round();
        share.set(to);
        // Private windows may refuse storage; the bar still moves.
        if let Some(storage) = storage() {
            _ = if to == START { storage.remove_item(STORAGE_KEY) } else { storage.set_item(STORAGE_KEY, &to.to_string()) };
        }
    };
    // The height the two panes share, and where it begins.
    let room = move || {
        let parent = bar.get_untracked()?.parent_element()?.get_bounding_client_rect();
        let thick = bar.get_untracked()?.get_bounding_client_rect().height();
        (parent.height() > thick).then(|| (parent.top(), parent.height() - thick))
    };
    let on_key = move |event: web_sys::KeyboardEvent| {
        let now = share.get_untracked();
        set(match event.key().as_str() {
            "ArrowUp" => now - STEP,
            "ArrowDown" => now + STEP,
            "PageUp" => now - 4.0 * STEP,
            "PageDown" => now + 4.0 * STEP,
            "Home" => LEAST,
            "End" => MOST,
            "Enter" => START,
            _ => return,
        });
        event.prevent_default();
    };
    view! {
        <div
            node_ref=bar
            class="splitter"
            role="separator"
            tabindex="0"
            aria-orientation="horizontal"
            aria-label=t(words::splitter, lang)
            title=t(words::splitterTitle, lang)
            aria-valuemin=LEAST.to_string()
            aria-valuemax=MOST.to_string()
            aria-valuenow=move || share.get().to_string()
            aria-valuetext=move || translate(&words::splitterValue, lang.get(), &[("share", &share.get().to_string())])
            on:keydown=on_key
            on:dblclick=move |_| set(START)
            on:pointerdown=move |event: web_sys::PointerEvent| {
                if event.button() != 0 {
                    return;
                }
                if let Some(bar) = bar.get_untracked() {
                    _ = bar.set_pointer_capture(event.pointer_id());
                    held.set_value(Some(f64::from(event.client_y()) - bar.get_bounding_client_rect().top()));
                }
            }
            on:pointermove=move |event: web_sys::PointerEvent| {
                if let (Some(held), Some((top, height))) = (held.get_value(), room()) {
                    set(100.0 * (f64::from(event.client_y()) - held - top) / height);
                }
            }
            on:pointerup=move |_| held.set_value(None)
            on:pointercancel=move |_| held.set_value(None)
        ></div>
    }
}
