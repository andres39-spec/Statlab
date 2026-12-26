//! Help › Examples, a translation of v1's `src/examples/ExamplesDialog.tsx`: the finished example
//! projects, each with a button that opens it in StatLab and links to its report as a PDF and as a
//! web page. The site publishes the files, so they download from statlab.cc like the Learn
//! articles; the app itself works without them.

use std::rc::Rc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use statlab_report::examples::example::{Example, ExampleItem, example_path};
use statlab_report::examples::examples;
use statlab_report::examples::menus::{command_title, result_title};
use statlab_report::examples::recipe_strings as words;
use statlab_report::i18n::{Lang, strings as ui};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use super::app::App;
use super::dialog::{Content, show};

/// The commands an example runs, in the order it first runs them.
fn commands_of(example: &Example) -> Vec<&'static str> {
    let mut commands = Vec::new();
    for item in &example.items {
        if let ExampleItem::Step { command, .. } = item
            && !commands.contains(command)
        {
            commands.push(*command);
        }
    }
    commands
}

/// The text at `path` on this site.
pub(crate) async fn fetch_text(path: &str) -> Result<String, String> {
    let response = JsFuture::from(window().fetch_with_str(path)).await.map_err(|error| describe(&error))?;
    let response: web_sys::Response = response.dyn_into().map_err(|_| "No response".to_owned())?;
    if !response.ok() {
        return Err(format!("HTTP {}", response.status()));
    }
    let text = JsFuture::from(response.text().map_err(|error| describe(&error))?).await.map_err(|error| describe(&error))?;
    Ok(text.as_string().unwrap_or_default())
}

/// `error instanceof Error ? error.message : String(error)`.
fn describe(error: &JsValue) -> String {
    match error.dyn_ref::<js_sys::Error>() {
        Some(error) => error.message().into(),
        None => js_sys::JsString::from(error.clone()).into(),
    }
}

pub(crate) fn open(app: App) {
    let owner = app.new_owner();
    let (opening, failed) = owner.with(|| (RwSignal::new(None::<&'static str>), RwSignal::new(None::<(&'static str, String)>)));
    let open_example = move |id: &'static str, file: statlab_report::i18n::Localized| {
        opening.set(Some(id));
        failed.set(None);
        let lang = app.lang.get_untracked();
        spawn_local(async move {
            match fetch_text(&example_path(file, lang, ".statlab")).await {
                Ok(text) => {
                    app.close("examples");
                    super::project::open_text(app, format!("{}.statlab", file.get(lang)), text, move || app.from_top.update(|n| *n += 1));
                }
                Err(detail) => {
                    _ = failed.try_set(Some((id, detail)));
                    _ = opening.try_set(None);
                }
            }
        });
    };
    let body = Box::new(move || {
        let lang = app.lang;
        let items = move || {
            let lang_now = lang.get();
            examples()
                .into_iter()
                .map(|example| {
                    let (id, file) = (example.id, example.file);
                    let tools: Vec<String> = commands_of(&example)
                        .into_iter()
                        .map(|command| {
                            let title = result_title(command);
                            if lang_now == Lang::Es { title.es } else { title.en }
                        })
                        .collect();
                    let title_id = format!("example-{id}");
                    let labelled = title_id.clone();
                    let count = tools.len().to_string();
                    view! {
                        <li class="examples__item" aria-labelledby=labelled>
                            <h3 id=title_id class="examples__title">{example.title.get(lang_now)}</h3>
                            <p class="examples__summary">{example.summary.get(lang_now)}</p>
                            <details class="examples__tools">
                                <summary>{app.say(&words::examplesTools, &[("count", &count)])}</summary>
                                <p>{tools.join(", ")}</p>
                            </details>
                            <div class="examples__actions">
                                <button
                                    type="button"
                                    class="button button--primary"
                                    disabled=move || opening.get().is_some()
                                    on:click=move |_| open_example(id, file)
                                >
                                    {move || app.t(if opening.get() == Some(id) { words::examplesOpening } else { words::examplesOpen })()}
                                </button>
                                <a class="button" href=example_path(file, lang_now, ".pdf") download=format!("{}.pdf", file.get(lang_now))>
                                    {app.t(words::examplesPdf)}
                                </a>
                                <a class="button" href=example_path(file, lang_now, ".html") target="_blank" rel="noopener">
                                    {app.t(words::examplesWeb)}
                                </a>
                            </div>
                            {move || {
                                failed.get().filter(|(failed, _)| *failed == id).map(|(_, detail)| {
                                    view! {
                                        <p class="examples__error" role="alert">
                                            {app.say(&words::examplesFailed, &[("detail", &detail)])}
                                        </p>
                                    }
                                })
                            }}
                        </li>
                    }
                })
                .collect_view()
        };
        view! {
            <p class="examples__intro">{app.t(words::examplesIntro)}</p>
            <ul class="examples__list">{items}</ul>
        }
        .into_any()
    }) as Box<dyn FnOnce() -> AnyView>;
    let footer = Box::new(move || {
        view! { <button type="button" class="button" on:click=move |_| app.close("examples")>{app.t(ui::close)}</button> }.into_any()
    }) as Box<dyn FnOnce() -> AnyView>;
    let title = command_title("help.examples");
    show(
        app,
        "examples",
        owner,
        Content {
            title: Box::new(move || if app.lang.get() == Lang::Es { title.es.clone() } else { title.en.clone() }),
            class: "dialog--wide examples",
            focus_field: false,
            body,
            footer: Some(footer),
            on_close: Rc::new(move || app.close("examples")),
        },
    );
}
