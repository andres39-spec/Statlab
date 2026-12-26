//! The Assistant menu (P10): one dialog that asks an area's questions in everyday words, one at a
//! time with a way back, then offers the columns the chosen analysis needs, says what is wrong with
//! them before anything runs, and runs the analysis with its report card beside it. The questions,
//! the checks and the settings are statlab-report's `assistant`; this only draws them.

use std::rc::Rc;

use leptos::html;
use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_data::js::{number_to_string, trim};
use statlab_data::regional::Decimal;
use statlab_report::assistant::{Area, Field, Filled, Kind, Leaf, Next, area, columns_offered, first_guess, steps, troubles};
use statlab_report::examples::menus::command_title;
use statlab_report::i18n::dialogs as dl;
use statlab_report::i18n::{Lang, Localized, translate};
use statlab_report::scripts::analyses::analysis_run;
use wasm_bindgen::JsCast;

use super::analyses::number;
use super::app::App;
use super::tools::{BuildLabelled, Form, Tool, column_choice, column_picks, field, open_labelled, text_box};

/// Opens area `id`'s dialog; false for a command that is not the Assistant's.
pub(crate) fn open(app: App, id: &str) -> bool {
    let Some(area) = area(id) else { return false };
    let build: BuildLabelled = Box::new(move |tool| assistant(tool, area));
    open_labelled(app, area.id, build);
    true
}

/// Where the interview stands.
#[derive(Clone, Copy)]
struct Interview {
    tool: Tool,
    area: &'static Area,
    /// The questions answered, each with its answer's place.
    path: RwSignal<Vec<(&'static str, usize)>>,
    at: RwSignal<Next>,
    /// The answer marked in the question asked now.
    marked: RwSignal<Option<usize>>,
    /// What is filled in for the analysis the answers led to, and which one that is.
    filled: RwSignal<Filled>,
    filled_for: StoredValue<&'static str>,
}

impl Interview {
    fn leaf(self) -> Option<&'static Leaf> {
        match self.at.get() {
            Next::Do(id) => self.area.leaf(id),
            Next::Ask(_) => None,
        }
    }

    /// Go on: to the next question, or to what the answers led to.
    fn advance(self) {
        let Next::Ask(id) = self.at.get_untracked() else { return };
        let (Some(question), Some(chosen)) = (self.area.question(id), self.marked.get_untracked()) else { return };
        let Some(answer) = question.answers.get(chosen) else { return };
        self.path.update(|path| path.push((question.id, chosen)));
        self.marked.set(None);
        if let Next::Do(id) = answer.next
            && self.filled_for.get_value() != id
            && let Some(leaf) = self.area.leaf(id)
        {
            self.filled.set(first_guess(leaf, &self.tool.worksheet().worksheet));
            self.filled_for.set_value(id);
        }
        self.at.set(answer.next);
    }

    /// Back to the question before, its answer still marked.
    fn back(self) {
        if let Some((question, chosen)) = self.path.try_update(Vec::pop).flatten() {
            self.marked.set(Some(chosen));
            self.at.set(Next::Ask(question));
        }
    }

    /// Run the analysis and its report card, both or neither: a refusal keeps the dialog open.
    fn run(self, leaf: &'static Leaf) {
        let tool = self.tool;
        let worksheet = tool.app.worksheet();
        let natural = super::sheet::natural_order();
        let runs = steps(leaf, &worksheet, &self.filled.get_untracked()).and_then(|steps| {
            steps
                .into_iter()
                .map(|(id, settings)| analysis_run(&id, &worksheet, &settings, tool.regional, &natural).map(|run| (id, run)))
                .collect::<Result<Vec<_>, String>>()
        });
        match runs {
            Ok(runs) => {
                for (id, run) in runs {
                    tool.app.run_analysis(&id, run);
                }
                tool.close();
            }
            Err(error) => tool.refuse(&error),
        }
    }

    fn troubles(self) -> Vec<statlab_report::assistant::Trouble> {
        self.leaf().map_or_else(Vec::new, |leaf| self.filled.with(|filled| troubles(leaf, &self.tool.worksheet().worksheet, filled)))
    }
}

fn assistant(tool: Tool, area: &'static Area) -> (Form, Option<Signal<String>>) {
    let state = Interview {
        tool,
        area,
        path: RwSignal::new(Vec::new()),
        at: RwSignal::new(Next::Ask(area.start)),
        marked: RwSignal::new(None),
        filled: RwSignal::new(Filled::new()),
        filled_for: StoredValue::new(""),
    };
    let nothing = columns_offered(&tool.worksheet().worksheet).is_empty();
    let can_submit = Signal::derive(move || match state.leaf() {
        None => state.marked.get().is_some(),
        Some(leaf) => leaf.opens() || state.troubles().is_empty(),
    });
    // A question waits for its answer, not for a field.
    let waits = tool.waits.get_untracked();
    Effect::new(move |_| tool.waits.set(if state.leaf().is_none() { dl::asstChoose } else { waits }));
    let words = Signal::derive(move || {
        let text = match state.leaf() {
            None => dl::asstNext,
            Some(leaf) if leaf.opens() => dl::asstOpen,
            Some(leaf) if leaf.has_card() => dl::asstRunCard,
            Some(_) => dl::asstRun,
        };
        tool.t(text)().to_owned()
    });
    let form = Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || match state.at.get_untracked() {
            Next::Ask(_) => state.advance(),
            Next::Do(id) => match area.leaf(id) {
                Some(leaf) if leaf.opens() => _ = super::tools::open(tool.app, leaf.command),
                Some(leaf) => state.run(leaf),
                None => {}
            },
        }),
        submit_label: None,
        body: Box::new(move || body(state, nothing)),
    };
    (form, Some(words))
}

fn body(state: Interview, nothing: bool) -> AnyView {
    let tool = state.tool;
    let frame = NodeRef::<html::Div>::new();
    // A new step takes focus, so the keyboard goes on from it and a screen reader reads it.
    let first = StoredValue::new(true);
    Effect::new(move |_| {
        state.at.track();
        if first.get_value() {
            first.set_value(false);
            return;
        }
        request_animation_frame(move || {
            let target = frame.get_untracked().and_then(|frame| frame.query_selector("[data-autofocus]").ok().flatten());
            if let Some(target) = target.and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok()) {
                _ = target.focus();
            }
        });
    });
    let progress = move || {
        let done = state.path.with(Vec::len);
        match state.at.get() {
            Next::Do(id) => {
                let opens = state.area.leaf(id).is_some_and(Leaf::opens);
                tool.t(if opens { dl::asstReady } else { dl::asstLast })().to_owned()
            }
            at => {
                let total = done + state.area.questions_left(at);
                tool.say(dl::asstProgress, &[("n", &(done + 1).to_string()), ("total", &total.to_string())])
            }
        }
    };
    let back = move || {
        state.path.with(|path| !path.is_empty()).then(|| {
            view! {
                <button type="button" class="button assistant__back" on:click=move |_| state.back()>
                    <span aria-hidden="true">"← "</span>
                    {tool.t(dl::asstBack)}
                </button>
            }
        })
    };
    let step = move || match state.at.get() {
        Next::Ask(id) => question(state, id),
        Next::Do(id) => state.area.leaf(id).map_or_else(|| ().into_any(), |leaf| analysis(state, leaf, nothing)),
    };
    view! {
        <div class="assistant" node_ref=frame>
            <div class="assistant__bar">
                <p class="assistant__progress" role="status">{progress}</p>
                {back}
            </div>
            {step}
        </div>
    }
    .into_any()
}

/// A question: its answers, each with what it means.
fn question(state: Interview, id: &'static str) -> AnyView {
    let tool = state.tool;
    let Some(question) = state.area.question(id) else { return ().into_any() };
    let name = tool.field_id();
    let hint_id = format!("{name}-hint");
    let marked = state.marked.get_untracked();
    let answers = question
        .answers
        .iter()
        .enumerate()
        .map(|(index, answer)| {
            let focus = (index == marked.unwrap_or(0)).then_some("");
            view! {
                <label class="assistant__answer">
                    <input
                        type="radio"
                        name=name.clone()
                        value=index.to_string()
                        data-autofocus=focus
                        prop:checked=move || state.marked.get() == Some(index)
                        on:change=move |_| state.marked.set(Some(index))
                    />
                    <span class="assistant__words">
                        <span class="assistant__label">{tool.t(answer.label)}</span>
                        <span class="assistant__meaning">{tool.t(answer.meaning)}</span>
                    </span>
                </label>
            }
        })
        .collect_view();
    let described = question.hint.is_some().then(|| hint_id.clone());
    view! {
        <fieldset class="assistant__question" aria-describedby=described>
            <legend class="assistant__asks">{tool.t(question.text)}</legend>
            {question.hint.map(|hint| view! { <p id=hint_id class="assistant__hint">{tool.t(hint)}</p> })}
            {answers}
        </fieldset>
    }
    .into_any()
}

/// What the answers led to: the command, why it fits, and the data it needs.
fn analysis(state: Interview, leaf: &'static Leaf, nothing: bool) -> AnyView {
    let tool = state.tool;
    let title = command_title(leaf.command);
    let title = move || {
        let command = if tool.lang.get() == Lang::Es { &title.es } else { &title.en };
        tool.say(dl::asstSuggests, &[("command", command)])
    };
    let answers = state.path.with_untracked(|path| {
        path.iter()
            .filter_map(|(id, chosen)| {
                let question = state.area.question(id)?;
                let answer = question.answers.get(*chosen)?;
                Some(view! {
                    <div>
                        <dt>{tool.t(question.text)}</dt>
                        <dd>{tool.t(answer.label)}</dd>
                    </div>
                })
            })
            .collect_view()
    });
    let data = if leaf.opens() {
        ().into_any()
    } else if nothing {
        view! { <p class="tool__empty">{tool.t(dl::asstNoData)}</p> }.into_any()
    } else {
        let fields = leaf.fields.iter().map(|each| entry(state, each)).collect_view();
        view! { {fields} {wrong(state, leaf)} }.into_any()
    };
    view! {
        <h3 class="assistant__asks" tabindex="-1" data-autofocus="">{title}</h3>
        <p class="assistant__why">{tool.t(leaf.why)}</p>
        {leaf.has_card().then(|| view! { <p class="assistant__why">{tool.t(dl::asstCard)}</p> })}
        <details class="assistant__answers">
            <summary>{tool.t(dl::asstAnswers)}</summary>
            <dl>{answers}</dl>
        </details>
        {data}
    }
    .into_any()
}

/// What must be put right before it can run, as the choices stand now.
fn wrong(state: Interview, leaf: &'static Leaf) -> AnyView {
    let tool = state.tool;
    let list = move || {
        let lang = tool.lang.get();
        let items: Vec<String> = state
            .troubles()
            .into_iter()
            .map(|trouble| {
                let vars: Vec<(&str, &str)> = trouble.vars.iter().map(|(name, value)| (*name, value.as_str())).collect();
                let label = leaf.fields.iter().find(|each| each.key == trouble.field).map_or("", |each| each.label.get(lang));
                translate(&dl::asstFixOne, lang, &[("field", label), ("problem", &translate(&trouble.text, lang, &vars))])
            })
            .collect();
        (!items.is_empty()).then(|| {
            view! {
                <p>{dl::asstFix.get(lang)}</p>
                <ul>{items.into_iter().map(|item| view! { <li>{item}</li> }).collect_view()}</ul>
            }
        })
    };
    view! { <div class="assistant__wrong" role="status">{list}</div> }.into_any()
}

/// A column's place in what is filled in, -1 for none.
fn place(value: &Value) -> i64 {
    value.as_i64().unwrap_or(-1)
}

/// One of the analysis's fields.
fn entry(state: Interview, each: &'static Field) -> AnyView {
    let tool = state.tool;
    let key = each.key;
    let set = move |value: Value| {
        state.filled.update(|filled| {
            filled.insert(key.to_owned(), value);
        });
    };
    let get = move || state.filled.with(|filled| filled.get(key).cloned().unwrap_or(Value::Null));
    let offered = Signal::stored(columns_offered(&tool.worksheet().worksheet));
    let said = move |text: Localized| move || tool.t(text)().to_owned();
    // Marks the field its trouble is in.
    let bad = Signal::derive(move || state.troubles().iter().any(|trouble| trouble.field == key));
    match each.kind {
        Kind::Column(_) | Kind::One(_) | Kind::Optional(_) => {
            // "(none)" is there when nothing is chosen yet too, so an empty choice reads as one.
            column_choice(
                tool,
                said(each.label),
                offered,
                Signal::derive(move || place(&get())),
                move |column| set(json!(column)),
                true,
                Some(Box::new(said(each.hint))),
            )
        }
        Kind::Columns(..) => column_picks(
            tool,
            said(each.label),
            offered,
            Signal::derive(move || get().as_array().into_iter().flatten().filter_map(Value::as_u64).map(|index| index as usize).collect()),
            move |chosen| set(json!(chosen)),
            Some(Box::new(said(each.hint))),
            bad,
        ),
        Kind::Number | Kind::MaybeNumber => {
            let text = number_text(tool, &state.filled.with_untracked(|filled| filled.get(key).cloned().unwrap_or(Value::Null)));
            Effect::new(move |_| text.with(|text| set(read_number(tool, text))));
            text_box(tool, said(each.label), text, move || Some(tool.t(each.hint)().to_owned()), bad, String::new, Some("decimal"))
        }
        Kind::Size(_) => size(state, key, each, offered, bad),
        Kind::Choice(choices) => {
            let options = move || {
                choices
                    .iter()
                    .map(|(value, text)| view! { <option value=*value prop:selected=move || get() == *value>{tool.t(*text)}</option> })
                    .collect_view()
            };
            field(tool, said(each.label), Some(Box::new(said(each.hint))), "", move |id, described_by| {
                view! {
                    <select id=id aria-describedby=described_by on:change=move |event| set(json!(event_target_value(&event)))>
                        {options}
                    </select>
                }
                .into_any()
            })
        }
        Kind::Tick(_) => {
            let hint_id = format!("{}-hint", tool.field_id());
            view! {
                <div class="field field--radios field--check-hint">
                    <label>
                        <input
                            type="checkbox"
                            aria-describedby=hint_id.clone()
                            prop:checked=move || get() == true
                            on:change=move |event| set(json!(event_target_checked(&event)))
                        />
                        {tool.t(each.label)}
                    </label>
                    <span id=hint_id class="field__hint">{tool.t(each.hint)}</span>
                </div>
            }
            .into_any()
        }
    }
}

/// How many are taken each time: the same number, or the column that says it.
fn size(state: Interview, key: &'static str, each: &'static Field, offered: Signal<Vec<usize>>, bad: Signal<bool>) -> AnyView {
    let tool = state.tool;
    let part = move |name: &'static str| state.filled.with(|filled| filled.get(key).map_or(Value::Null, |size| size[name].clone()));
    let set = move |name: &'static str, value: Value| {
        state.filled.update(|filled| {
            if let Some(size) = filled.get_mut(key) {
                size[name] = value;
            }
        });
    };
    let text = number_text(tool, &untrack(|| part("value")));
    Effect::new(move |_| text.with(|text| set("value", read_number(tool, text))));
    let options = move || {
        offered
            .get()
            .into_iter()
            .map(|index| {
                view! { <option value=index.to_string() prop:selected=move || place(&part("column")) == index as i64>{tool.column_title(index)}</option> }
            })
            .collect_view()
    };
    let same = move || place(&part("column")) < 0;
    let same = Memo::new(move |_| same());
    view! {
        {field(
            tool,
            move || tool.t(each.label)().to_owned(),
            Some(Box::new(move || tool.t(each.hint)().to_owned())),
            "",
            move |id, described_by| {
                view! {
                    <select
                        id=id
                        aria-describedby=described_by
                        on:change=move |event| set("column", json!(event_target_value(&event).parse::<i64>().unwrap_or(-1)))
                    >
                        <option value="-1" prop:selected=move || same.get()>{tool.t(dl::asstSame)}</option>
                        {options}
                    </select>
                }
                .into_any()
            },
        )}
        {move || {
            same.get().then(|| {
                text_box(
                    tool,
                    move || tool.t(dl::asstHowMany)().to_owned(),
                    text,
                    || None,
                    bad,
                    || "field--nested".to_owned(),
                    Some("numeric"),
                )
            })
        }}
    }
    .into_any()
}

/// A number as its box shows it, in the worksheet's own decimal mark.
fn number_text(tool: Tool, value: &Value) -> RwSignal<String> {
    let text = match value {
        Value::String(text) => text.clone(),
        value => value.as_f64().map(number_to_string).unwrap_or_default(),
    };
    RwSignal::new(if tool.regional.decimal == Decimal::Comma { text.replace('.', ",") } else { text })
}

/// What a box holds: a number, null when it is empty, or the text itself when it is no number.
fn read_number(tool: Tool, text: &str) -> Value {
    let text = trim(text);
    if text.is_empty() {
        return Value::Null;
    }
    number(tool, text).map_or_else(|| json!(text), |value| json!(value))
}
