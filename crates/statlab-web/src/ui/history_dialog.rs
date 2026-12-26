//! File › Command history (P10): what was run since the project was opened, in order. The commands
//! ticked run again on the worksheet as it is now, are copied as a recipe, or are saved as one:
//! StatLab's saved script. What a script leaves out is said in the list and beneath it.

use std::rc::Rc;
use std::sync::Arc;

use leptos::prelude::*;
use statlab_data::json::Js;
use statlab_data::recipe::{MAX_STEPS, Recipe, StepCheck, check_steps, recipe_text};
use statlab_report::examples::menus::command_title;
use statlab_report::examples::recipe_strings as words;
use statlab_report::i18n::{Lang, plural, preferences as pf};

use super::app::{App, title_of};
use super::code;
use super::recipe_dialogs::{copy_button, default_recipe_name, items_of, run_items, save_recipe_file};
use super::tools::{Form, Tool, open_labelled, shows};
use crate::session_history::{Line, Undone};

pub(crate) fn open(app: App) {
    open_labelled(app, "file.history", Box::new(dialog));
}

fn dialog(tool: Tool) -> (Form, Option<Signal<String>>) {
    let app = tool.app;
    // The history as it was when the dialog opened.
    let history = Arc::new(app.ran.with_value(Clone::clone));
    let chosen = RwSignal::new(history.usual());
    let name = RwSignal::new(default_recipe_name(app));
    let steps_of = {
        let history = Arc::clone(&history);
        move |chosen: &[usize]| -> Vec<Js> { chosen.iter().filter_map(|&index| history.get(index)?.step.clone()).collect() }
    };
    let count = Signal::derive(move || chosen.with(Vec::len));
    let fits = Signal::derive(move || (1..=MAX_STEPS).contains(&count.get()));
    let text = {
        let steps_of = steps_of.clone();
        Memo::new(move |_| {
            let steps = chosen.with(|chosen| steps_of(chosen));
            recipe_text(&Recipe { name: name.get().trim().to_owned(), description: String::new(), steps, data: None })
        })
    };
    let submit = Rc::new(move || {
        if !fits.get_untracked() {
            return;
        }
        let steps = chosen.with_untracked(|chosen| steps_of(chosen));
        let checks = check_steps(&steps, &app.worksheet());
        // A step the worksheet no longer allows: Run recipe shows each step and says why.
        if checks.iter().any(|check| matches!(check, StepCheck::Bad { .. })) {
            let text = text.get_untracked();
            tool.close();
            return super::recipe_dialogs::run(app, Some((String::new(), text)));
        }
        tool.close();
        let count = steps.len();
        let words = plural(count as f64, pf::historyLogOne, pf::historyLog);
        app.message(title_of(&command_title("file.history")), &words, &[("count", count.to_string())], "info", false);
        run_items(app, items_of(&checks));
    });
    let submit_text = Signal::derive(move || match count.get() {
        0 => tool.t(pf::historyRunNone)().to_owned(),
        n => tool.say(plural(n as f64, pf::historyRunOne, pf::historyRun), &[("count", &n.to_string())]),
    });
    let body = Box::new(move || {
        let lines = history.lines();
        if lines.is_empty() {
            return view! { <p class="tool__note">{tool.t(pf::historyEmpty)}</p> }.into_any();
        }
        let (name_id, list_id) = (tool.field_id(), tool.field_id());
        let list_label = list_id.clone();
        let usual = history.usual();
        let list = lines
            .into_iter()
            .map(|line| match line {
                Line::ByHand(n) => {
                    let words = plural(n as f64, pf::historyByHandOne, pf::historyByHand);
                    view! {
                        <li class="history__out">
                            {move || tool.say(words, &[("count", &n.to_string())])}
                            <span class="recipe__columns">" · " {tool.t(pf::historyNotStep)}</span>
                        </li>
                    }
                    .into_any()
                }
                Line::Command(index) => command_line(tool, &history, index, chosen),
            })
            .collect_view();
        let warning = move || {
            let n = count.get();
            (n > MAX_STEPS)
                .then(|| view! { <p class="recipe__error">{tool.say(pf::historyTooMany, &[("max", &MAX_STEPS.to_string()), ("count", &n.to_string())])}</p> })
        };
        let save = move |_| {
            if fits.get_untracked() {
                save_recipe_file(tool, "file.history", text.get_untracked(), name.get_untracked());
            }
        };
        view! {
            <p class="tool__note">{tool.t(pf::historyIntro)}</p>
            <fieldset class="field recipe__results" aria-labelledby=list_label>
                <legend id=list_id class="field__label">{tool.t(pf::historyCommands)}</legend>
                <div class="history__pick">
                    <button type="button" class="link-button" on:click=move |_| chosen.set(usual.clone())>{tool.t(pf::historyAll)}</button>
                    <button type="button" class="link-button" on:click=move |_| chosen.set(Vec::new())>{tool.t(pf::historyNone)}</button>
                </div>
                <ol class="recipe__choices history__list">{list}</ol>
            </fieldset>
            <div aria-live="polite">{warning}</div>
            <p class="field__hint">{tool.t(pf::historyLeavesOut)}</p>
            <div class="field ">
                <label for=name_id.clone() class="field__label">{tool.t(words::saveRecipeName)}</label>
                <input id=name_id maxlength="200" use:shows=move || name.get() on:input=move |event| name.set(event_target_value(&event)) />
            </div>
            <div class="history__save">
                <button type="button" class="button" disabled=move || !fits.get() on:click=save>{tool.t(pf::historySave)}</button>
                {copy_button(tool, Rc::new(move || text.get_untracked()))}
            </div>
        }
        .into_any()
    });
    (Form { wide: true, can_submit: fits, submit, submit_label: None, body }, Some(submit_text))
}

/// A command of the history: its name and what it did, with a box to tick when a recipe can hold it.
fn command_line(tool: Tool, history: &crate::session_history::SessionHistory, index: usize, chosen: RwSignal<Vec<usize>>) -> AnyView {
    let Some(done) = history.get(index).cloned() else { return ().into_any() };
    let lang = tool.lang;
    let title = command_title(done.command.as_deref().unwrap_or_default());
    let name = move || if lang.get() == Lang::Es { title.es.clone() } else { title.en.clone() };
    let said = done.said.clone();
    let has_said = !said[0].is_empty();
    let undone = match done.undone {
        Undone::No => None,
        Undone::Replaced => Some(pf::historyReplaced),
        Undone::Yes | Undone::ForGood => Some(pf::historyUndone),
    };
    let about = view! {
        <span>
            {name}
            {has_said.then(|| view! { <span class="recipe__columns">" · " {move || said[usize::from(code(lang.get()) == "es")].clone()}</span> })}
            {undone.map(|words| view! { <span class="recipe__columns">" · " {tool.t(words)}</span> })}
            {done.step.is_none().then(|| view! { <span class="recipe__columns">" · " {tool.t(pf::historyNotStep)}</span> })}
        </span>
    };
    if done.step.is_none() {
        return view! { <li class="history__out">{about}</li> }.into_any();
    }
    view! {
        <li>
            <label class="field--check">
                <input
                    type="checkbox"
                    prop:checked=move || chosen.with(|chosen| chosen.contains(&index))
                    on:change=move |event| {
                        let on = event_target_checked(&event);
                        chosen.update(|chosen| {
                            chosen.retain(|each| *each != index);
                            if on {
                                chosen.push(index);
                                chosen.sort_unstable();
                            }
                        });
                    }
                />
                {about}
            </label>
        </li>
    }
    .into_any()
}
