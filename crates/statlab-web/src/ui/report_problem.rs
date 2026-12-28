//! Help › Report a problem, which the Beta label and the status bar's button open too: what beta
//! means, a place to say what went wrong, and the details that help to find it (the build, the
//! browser and the language, never the worksheet), shown before they go anywhere. GitHub's own form
//! sends the report, or the person copies it and sends it as they like.

use std::rc::Rc;

use leptos::prelude::*;
use statlab_report::i18n::report_problem as words;

use super::app::App;
use super::code;
use super::recipe_dialogs::copy_button;
use super::tools::{Form, Tool, open_form, shows};
use crate::report_problem::{issue_address, report};

pub(crate) fn open(app: App) {
    open_form(app, "help.report", Box::new(dialog));
}

fn dialog(tool: Tool) -> Form {
    let app = tool.app;
    let typed = RwSignal::new(String::new());
    // In the language now, for the person to read as well as whoever gets the report.
    let details = move || {
        let build = app.env.with_value(|env| env.commit.clone());
        let browser = window().navigator().user_agent().unwrap_or_default();
        app.say(&words::details, &[("build", &build), ("browser", &browser), ("language", code(app.lang.get()))])
    };
    let submit = Rc::new(move || {
        let address = issue_address(&typed.get_untracked(), &untrack(details));
        _ = window().open_with_url_and_target_and_features(&address, "_blank", "noopener");
        tool.close();
    });
    let body = Box::new(move || {
        let text = Rc::new(move || report(&typed.get_untracked(), &untrack(details)));
        view! {
            <p class="tool__note">{tool.t(words::beta)}</p>
            <label class="field">
                <span class="field__label">{tool.t(words::what)}</span>
                <textarea data-autofocus rows="5" use:shows=move || typed.get() on:input=move |event| typed.set(event_target_value(&event))></textarea>
                <span class="field__hint">{tool.t(words::whatHint)}</span>
            </label>
            <p class="tool__note">{tool.t(words::sent)}</p>
            <pre class="report-problem__details">{details}</pre>
            <p class="tool__note">{tool.t(words::privacy)}</p>
            {copy_button(tool, text)}
        }
        .into_any()
    });
    Form { wide: false, can_submit: Signal::stored(true), submit, submit_label: Some(words::openGithub), body }
}
