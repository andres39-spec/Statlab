//! Help › How to use StatLab, a translation of v1's `src/guide/GuideDialog.tsx`: the guide in the
//! interface's language, with a table of contents. Its text is rendered from Markdown at build time
//! (`crates/statlab-site/src/guide.rs`); until R10 moves the page's state into Rust, the page hands
//! both languages' JSON in when it opens the guide.

use std::any::Any;

use leptos::html;
use leptos::prelude::*;
use statlab_report::i18n::{Lang, strings as ui};
use wasm_bindgen::prelude::*;

use super::tools::Open;
use super::{dialog, get, object, t};

/// One language's guide: its HTML and the table of contents (heading ids and titles).
#[derive(Clone, Default, PartialEq)]
struct Guide {
    html: String,
    sections: Vec<(String, String)>,
}

impl Guide {
    fn read(value: &JsValue) -> Guide {
        let text = |value: &JsValue, key: &str| get(value, key).as_string().unwrap_or_default();
        let sections =
            js_sys::Array::from(&get(value, "sections")).iter().map(|section| (text(&section, "id"), text(&section, "title"))).collect();
        Guide { html: text(value, "html"), sections }
    }
}

/// Call `name` on `target` with `options` if the browser has it (jsdom has no `scrollIntoView`).
fn call(target: &JsValue, name: &str, options: &[(&str, JsValue)]) {
    if let Ok(method) = get(target, name).dyn_into::<js_sys::Function>() {
        _ = method.call1(target, &object(options));
    }
}

/// The heading `id` inside `content`.
fn heading(content: Option<web_sys::HtmlElement>, id: &str) -> Option<web_sys::HtmlElement> {
    let content = content?;
    let found = document().get_element_by_id(id)?;
    content.contains(Some(&found)).then_some(())?;
    found.dyn_into().ok()
}

fn scroll_to(element: &web_sys::HtmlElement) {
    call(element, "scrollIntoView", &[("block", "start".into())]);
}

/// Opens the guide at `section` (such as "shortcuts"), if any; `on_close` is called when the user
/// closes it, and the page then lets go of it.
pub(crate) fn open(shell: &mut super::Shell, section: Option<String>, guides: &JsValue, on_close: js_sys::Function) -> Box<dyn Any> {
    shell.next_id += 1;
    let lang = shell.lang;
    let guides = (Guide::read(&get(guides, "en")), Guide::read(&get(guides, "es")));
    let frame = dialog::open(
        &shell.owner,
        lang,
        format!("guide{}-title", shell.next_id),
        ui::guideTitle.get(lang.get_untracked()).to_owned(),
        "dialog--guide".to_owned(),
        on_close,
    );
    let owner = shell.owner.with(Owner::new);
    let content = owner.with(NodeRef::<html::Article>::new);
    let section = section.filter(|section| !section.is_empty()).map(|section| format!("guide-{section}"));
    let body = owner.with(|| {
        let guide = Memo::new(move |_| if lang.get() == Lang::Es { guides.1.clone() } else { guides.0.clone() });
        // Scroll a section into view and move focus to its heading, for keyboard and screen-reader users.
        let go_to = move |id: &str| {
            if let Some(heading) = heading(content.get_untracked(), id) {
                scroll_to(&heading);
                call(&heading, "focus", &[("preventScroll", true.into())]);
            }
        };
        // Links inside the guide jump within it instead of changing the page address.
        let on_link = move |event: web_sys::MouseEvent| {
            let link = event
                .target()
                .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                .and_then(|target| target.closest("a").ok().flatten());
            let Some(href) = link.and_then(|link| link.get_attribute("href")) else { return };
            if let Some(id) = href.strip_prefix('#') {
                event.prevent_default();
                go_to(id);
            }
        };
        // Open at the requested section again after a language switch redraws the text.
        if let Some(section) = section.clone() {
            Effect::new(move |_| {
                guide.track();
                if let Some(heading) = heading(content.get_untracked(), &section) {
                    scroll_to(&heading);
                }
            });
        }
        leptos::mount::mount_to(frame.body(), move || {
            view! {
                <div class="guide">
                    <nav class="guide__toc" aria-label=t(ui::guideContents, lang) on:click=on_link>
                        <ol>
                            {move || {
                                guide
                                    .with(|guide| guide.sections.clone())
                                    .into_iter()
                                    .map(|(id, title)| view! { <li><a href=format!("#{id}")>{title}</a></li> })
                                    .collect_view()
                            }}
                        </ol>
                    </nav>
                    // The guide is Markdown bundled with the app, not user input.
                    <article
                        node_ref=content
                        class="guide__content"
                        tabindex="0"
                        aria-label=t(ui::guideTitle, lang)
                        on:click=on_link
                        inner_html=move || guide.with(|guide| guide.html.clone())
                    ></article>
                </div>
            }
        })
    });
    // Open at the requested section.
    if let Some(section) = &section
        && let Some(heading) = heading(content.get_untracked(), section)
    {
        scroll_to(&heading);
    }
    Box::new(Open { frame, _mounted: vec![Box::new(body), Box::new(owner), Box::new(shell.owner.clone())] })
}
