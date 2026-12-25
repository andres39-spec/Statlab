//! Calc › Calculator, Random data and Probability distributions, translations of v1's
//! `src/tools/CalculatorTool.tsx`, `DistributionTools.tsx`, `DistributionFields.tsx`,
//! `distributionState.ts` and `probability.ts`.

use std::rc::Rc;

use leptos::html;
use leptos::prelude::*;
use statlab_core::distribution_catalog::{
    DISTRIBUTION_IDS, DistributionId, ParameterKind, parameter_accepts, random_values, valid_parameters,
};
use statlab_core::random::{MAX_SEED, create_random, is_seed};
use statlab_data::format::{column_label, display_number, display_value, format_number};
use statlab_data::formula::{evaluate_formula, formula_functions};
use statlab_data::js::is_space;
use statlab_data::operations::store_column;
use statlab_data::parse::parse_number;
use statlab_data::regional::{Decimal, Regional};
use statlab_data::worksheet::{CellValue, Column, ColumnType, Value, Worksheet, row_count, used_column_count};
use statlab_report::i18n::{Lang, Localized, plural, strings as ui, translate};
use statlab_report::views::distribution_text::{describe_distribution, distribution_name, parameter_label};
use wasm_bindgen::JsCast;

use super::sheet::locale_compare;
use super::tools::{Form, LogText, Tool, column_select, count_in, field, formula_message, shows, type_label};

const LANGS: [Lang; 2] = [Lang::En, Lang::Es];

/// The new column, in the Calculator's "Store in" list.
const NEW: i64 = -1;

/// How the calculator refers to a column: its quoted name ('Wall thickness'), or C3 if it has none
/// (`columnReference`).
fn column_reference(worksheet: &Worksheet, index: usize) -> String {
    match worksheet.columns.get(index) {
        Some(column) if !column.name.is_empty() => format!("'{}'", column.name.replace('\'', "''")),
        _ => format!("C{}", index + 1),
    }
}

/// `text.slice(start, end)` in UTF-16 units, as a text field's selection counts.
fn utf16_splice(text: &str, start: u32, end: u32, insert: &str) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let (start, end) = ((start as usize).min(units.len()), (end as usize).min(units.len()));
    let (start, end) = (start.min(end), end.max(start));
    let mut out = String::from_utf16_lossy(&units[..start]);
    out.push_str(insert);
    out.push_str(&String::from_utf16_lossy(&units[end..]));
    out
}

/// Calc › Calculator: a formula over columns, stored in a new or existing column.
pub(crate) fn calculator(tool: Tool) -> Form {
    let sheet = tool.worksheet();
    let columns = tool.used_columns();
    let next_column = used_column_count(&sheet.worksheet);
    let formula = tool.start("formula", String::new());
    let store = tool.start_column("store", NEW);
    let name = tool.start("name", String::new());
    let pick_column = RwSignal::new(columns.first().copied().unwrap_or(0) as i64);
    let pick_function = RwSignal::new("MEAN".to_owned());
    let editor = NodeRef::<html::Textarea>::new();
    let outcome = Memo::new(move |_| {
        let text = formula.get();
        if text.trim().is_empty() {
            return None;
        }
        Some(evaluate_formula(&text, &tool.worksheet().worksheet, &locale_compare))
    });
    let regional = tool.regional;
    Form {
        wide: true,
        can_submit: Signal::derive(move || outcome.with(|outcome| matches!(outcome, Some(Ok(_))))),
        submit: Rc::new(move || {
            let Some(Ok(result)) = outcome.get_untracked() else { return };
            let store = store.get_untracked();
            let target = if store == NEW { next_column } else { store as usize };
            let name = (store == NEW).then(|| name.get_untracked().trim().to_owned());
            let log = LogText::Text(
                ui::logCalculated,
                vec![("formula", formula.get_untracked().trim().to_owned()), ("target", column_label(target, None))],
            );
            tool.apply(
                move |worksheet| {
                    let name =
                        name.clone().unwrap_or_else(|| worksheet.columns.get(target).map(|column| column.name.clone()).unwrap_or_default());
                    store_column(worksheet, target, Column { name, kind: result.kind, values: result.values.clone() })
                },
                log,
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            // Put the text in at the caret, replacing any selection, then the caret after it.
            let insert = move |text: String| {
                let Some(field) = editor.get_untracked() else { return };
                let current = field.value();
                let length = current.encode_utf16().count() as u32;
                let start = field.selection_start().ok().flatten().unwrap_or(length);
                let end = field.selection_end().ok().flatten().unwrap_or(length);
                let changed = utf16_splice(&current, start, end, &text);
                let caret = start + text.encode_utf16().count() as u32;
                field.set_value(&changed);
                formula.set(changed);
                _ = field.focus();
                _ = field.set_selection_range(caret, caret);
            };
            let store_field = field(tool, move || tool.t(ui::storeIn)().to_owned(), None, "", {
                let columns = columns.clone();
                move |id, _| {
                    let options = columns
                        .into_iter()
                        .map(|index| view! { <option value=index.to_string() prop:selected=move || store.get() == index as i64>{tool.column_title(index)}</option> })
                        .collect_view();
                    view! {
                        <select id=id on:change=move |event| store.set(event_target_value(&event).parse().unwrap_or(NEW))>
                            <option value=NEW.to_string() prop:selected=move || store.get() == NEW>
                                {move || {
                                    let label = column_label(next_column, None);
                                    tool.say(ui::newColumn, &[("label", &label)])
                                }}
                            </option>
                            {options}
                        </select>
                    }
                    .into_any()
                }
            });
            let name_field = move || {
                (store.get() == NEW).then(|| {
                    field(tool, move || tool.t(ui::newColumnName)().to_owned(), None, "", move |id, _| {
                        view! { <input id=id use:shows=move || name.get() on:input=move |event| name.set(event_target_value(&event)) /> }.into_any()
                    })
                })
            };
            let formula_field = field(
                tool,
                move || tool.t(ui::formula)().to_owned(),
                Some(Box::new(move || tool.t(ui::formulaHint)().to_owned())),
                "field--wide",
                move |id, described_by| {
                    view! {
                        <textarea
                            id=id
                            node_ref=editor
                            data-autofocus=""
                            aria-describedby=described_by
                            class="tool__code"
                            rows="3"
                            spellcheck="false"
                            autocapitalize="off"
                            autocomplete="off"
                            on:input=move |event| formula.set(event_target_value(&event))
                            on:keydown=move |event: web_sys::KeyboardEvent| {
                                // Enter runs the formula, as in the other dialogs; Shift+Enter starts a new line.
                                if event.key() == "Enter" && !event.shift_key() && !event.is_composing() {
                                    event.prevent_default();
                                    if let Some(form) = editor.get_untracked().and_then(|field| field.form()) {
                                        _ = form.request_submit();
                                    }
                                }
                            }
                        ></textarea>
                    }
                    .into_any()
                },
            );
            let insert_column = (!columns.is_empty()).then(|| {
                let columns = columns.clone();
                let pick = field(tool, move || tool.t(ui::insertColumn)().to_owned(), None, "", move |id, _| {
                    let options = columns
                        .into_iter()
                        .map(|index| view! { <option value=index.to_string() prop:selected=move || pick_column.get() == index as i64>{tool.column_title(index)}</option> })
                        .collect_view();
                    view! {
                        <select id=id on:change=move |event| pick_column.set(event_target_value(&event).parse().unwrap_or(0))>
                            {options}
                        </select>
                    }
                    .into_any()
                });
                view! {
                    <div class="tool__insert">
                        {pick}
                        <button
                            type="button"
                            class="button"
                            aria-label=move || format!("{} {}", tool.t(ui::insert)(), tool.column_title(pick_column.get() as usize))
                            on:click=move |_| insert(column_reference(&tool.worksheet().worksheet, pick_column.get_untracked() as usize))
                        >
                            {tool.t(ui::insert)}
                        </button>
                    </div>
                }
            });
            let mut functions = formula_functions();
            functions.sort_unstable();
            let pick = field(
                tool,
                move || tool.t(ui::insertFunction)().to_owned(),
                None,
                "",
                move |id, _| {
                    let options = functions
                    .into_iter()
                    .map(|function| view! { <option value=function prop:selected=move || pick_function.with(|pick| pick == function)>{function}</option> })
                    .collect_view();
                    view! {
                        <select id=id on:change=move |event| pick_function.set(event_target_value(&event))>
                            {options}
                        </select>
                    }
                    .into_any()
                },
            );
            let preview = move || {
                let lang = tool.lang.get();
                outcome.with(|outcome| match outcome {
                    None => String::new(),
                    Some(Err(error)) => formula_message(error, lang),
                    Some(Ok(result)) => {
                        let shown: Vec<String> = result
                            .values
                            .iter()
                            .take(8)
                            .map(|value| {
                                let text = display_value(value, result.kind, regional);
                                if text.is_empty() { "\"\"".to_owned() } else { text }
                            })
                            .collect();
                        let sample = shown.join(", ") + if result.values.len() > 8 { ", …" } else { "" };
                        let count = count_in(result.values.len() as f64, lang);
                        translate(
                            &plural(result.values.len() as f64, ui::previewValue, ui::previewValues),
                            lang,
                            &[("type", type_label(result.kind).get(lang)), ("count", &count), ("sample", &sample)],
                        )
                    }
                })
            };
            let failed = move || outcome.with(|outcome| matches!(outcome, Some(Err(_))));
            view! {
                <div class="tool__row">{store_field} {name_field}</div>
                {formula_field}
                <div class="tool__row">
                    {insert_column}
                    <div class="tool__insert">
                        {pick}
                        <button
                            type="button"
                            class="button"
                            aria-label=move || format!("{} {}", tool.t(ui::insert)(), pick_function.get())
                            on:click=move |_| insert(format!("{}(", pick_function.get_untracked()))
                        >
                            {tool.t(ui::insert)}
                        </button>
                    </div>
                </div>
                <div class="tool__preview-box">
                    <span class="field__label">{tool.t(ui::preview)}</span>
                    <p class=move || if failed() { "tool__preview tool__preview--error" } else { "tool__preview" } role="status">
                        {preview}
                    </p>
                </div>
            }
            .into_any()
        }),
    }
}

// ---- The distribution and its parameters (distributionState.ts, DistributionFields.tsx) ------

/// A line about what the parameters mean, for the distributions that need one (`DISTRIBUTION_HINTS`).
fn distribution_hint(id: DistributionId) -> Option<Localized> {
    Some(match id.as_str() {
        "lognormal" => ui::distHintLognormal,
        "exponential" => ui::distHintExponential,
        "weibull" => ui::distHintWeibull,
        "gamma" => ui::distHintGamma,
        "beta" => ui::distHintBeta,
        "binomial" => ui::distHintBinomial,
        "poisson" => ui::distHintPoisson,
        "integer" => ui::distHintInteger,
        _ => return None,
    })
}

fn label_of(param: &str) -> Localized {
    parameter_label(param).unwrap_or(ui::distribution)
}

/// A distribution and its parameters as a dialog holds them: the parameters as typed.
#[derive(Clone, Copy)]
pub(crate) struct DistributionState {
    pub id: RwSignal<DistributionId>,
    pub texts: RwSignal<Vec<String>>,
}

/// The parameters' defaults, as typed (`startState`).
fn start_texts(id: DistributionId, regional: Regional) -> Vec<String> {
    id.spec().params.iter().map(|param| format_number(param.default, regional)).collect()
}

impl DistributionState {
    pub fn new(id: DistributionId, regional: Regional) -> DistributionState {
        DistributionState { id: RwSignal::new(id), texts: RwSignal::new(start_texts(id, regional)) }
    }

    /// The dialog's one distribution: the normal, or the one it was last run with.
    pub fn start(tool: Tool) -> DistributionState {
        let id = tool.start("distribution", DistributionId::Normal);
        DistributionState { id, texts: tool.start("parameters", start_texts(id.get_untracked(), tool.regional)) }
    }

    /// A distribution as settings hold it: its id and its parameters.
    pub fn of(id: &str, values: &serde_json::Value, regional: Regional) -> Option<DistributionState> {
        let id = DISTRIBUTION_IDS.into_iter().find(|each| each.as_str() == id)?;
        let texts: Option<Vec<String>> =
            values.as_array()?.iter().map(|value| Some(super::remember::number_words(value.as_f64()?, regional.decimal))).collect();
        Some(DistributionState { id: RwSignal::new(id), texts: RwSignal::new(texts?) })
    }

    /// The parameters as numbers, or the first problem with them and the place of the parameter to
    /// mark as wrong, −1 for a pair (`readParameters`).
    pub fn read(self, regional: Regional, lang: Lang) -> Result<Vec<f64>, (String, i64)> {
        let id = self.id.get();
        let spec = id.spec();
        self.texts.with(|texts| {
            let mut values = Vec::new();
            for (i, param) in spec.params.iter().enumerate() {
                let label = label_of(param.id).get(lang);
                let Some(value) = parse_number(texts.get(i).map_or("", String::as_str), regional.decimal) else {
                    return Err((translate(&ui::paramReal, lang, &[("label", label)]), i as i64));
                };
                if !parameter_accepts(param.kind, value) {
                    let problem = match param.kind {
                        ParameterKind::Real => ui::paramReal,
                        ParameterKind::Positive => ui::paramPositive,
                        ParameterKind::Probability => ui::paramProbabilityRange,
                        ParameterKind::Count => ui::paramCount,
                        ParameterKind::Whole => ui::paramWhole,
                    };
                    return Err((translate(&problem, lang, &[("label", label)]), i as i64));
                }
                values.push(value);
            }
            if !valid_parameters(spec, &values) {
                let problem = if id == DistributionId::Uniform { ui::paramUniformOrder } else { ui::paramIntegerOrder };
                return Err((problem.get(lang).to_owned(), -1));
            }
            Ok(values)
        })
    }
}

/// The distribution picker and its parameter fields (`DistributionFields`); `bad` is the place of
/// the parameter to mark as wrong.
pub(crate) fn distribution_fields(tool: Tool, state: DistributionState, bad: Signal<i64>) -> impl IntoView {
    let regional = tool.regional;
    let hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
        Some(Box::new(move || distribution_hint(state.id.get()).map(|hint| hint.get(tool.lang.get()).to_owned()).unwrap_or_default()));
    let picker = field(
        tool,
        move || tool.t(ui::distribution)().to_owned(),
        hint,
        "",
        move |id, described_by| {
            let options = DISTRIBUTION_IDS
                .iter()
                .map(|&each| {
                    let name = distribution_name(each.as_str()).unwrap_or(ui::distribution);
                    view! { <option value=each.as_str() prop:selected=move || state.id.get() == each>{tool.t(name)}</option> }
                })
                .collect_view();
            view! {
                <select
                    id=id
                    aria-describedby=described_by
                    on:change=move |event| {
                        if let Some(id) = DistributionId::parse(&event_target_value(&event)) {
                            state.texts.set(start_texts(id, regional));
                            state.id.set(id);
                        }
                    }
                >
                    {options}
                </select>
            }
            .into_any()
        },
    );
    view! {
        {picker}
        <div class="tool__row">
            {move || {
                state
                    .id
                    .get()
                    .spec()
                    .params
                    .iter()
                    .enumerate()
                    .map(|(i, param)| {
                        let label = label_of(param.id);
                        field(tool, move || tool.t(label)().to_owned(), None, "", move |id, _| {
                            view! {
                                <input
                                    id=id
                                    inputmode="decimal"
                                    aria-invalid=move || (bad.get() == i as i64).then_some("true")
                                    use:shows=move || state.texts.with(|texts| texts.get(i).cloned().unwrap_or_default())
                                    on:input=move |event| {
                                        let text = event_target_value(&event);
                                        state.texts.update(|texts| {
                                            if let Some(each) = texts.get_mut(i) {
                                                *each = text;
                                            }
                                        });
                                    }
                                />
                            }
                            .into_any()
                        })
                    })
                    .collect_view()
            }}
        </div>
    }
}

/// The distribution in one line, in every language (`describeDistributionAll`).
fn describe_all(id: DistributionId, values: &[f64], regional: Regional) -> [String; 2] {
    let params: Vec<&str> = id.spec().params.iter().map(|param| param.id).collect();
    LANGS.map(|lang| describe_distribution(id.as_str(), &params, values, lang, &|value| display_number(value, regional)))
}

/// A template filled in every language (`fillAll`); a value may differ by language.
pub(crate) fn fill_all(template: Localized, vars: &[(&str, [String; 2])]) -> LogText {
    let [en, es] = [0, 1].map(|i| {
        let vars: Vec<(&str, &str)> = vars.iter().map(|(name, values)| (*name, values[i].as_str())).collect();
        translate(&template, LANGS[i], &vars)
    });
    LogText::Filled(en, es)
}

pub(crate) fn same(text: String) -> [String; 2] {
    [text.clone(), text]
}

pub(crate) fn count_all(n: f64) -> [String; 2] {
    LANGS.map(|lang| count_in(n, lang))
}

// ---- Calc › Random data ------------------------------------------------------------------

/// Values in one go, at most; the same limit as patterned data (`MAX_RANDOM_VALUES`).
const MAX_RANDOM_VALUES: f64 = 1_000_000.0;

/// A whole number from 1 to MAX_SEED, from the browser's cryptographic generator when it has one
/// (`newSeed`).
pub(crate) fn new_seed() -> u32 {
    let crypto =
        web_sys::window().and_then(|window| js_sys::Reflect::get(&window, &"crypto".into()).ok()).filter(|crypto| crypto.is_object());
    if let Some(crypto) = crypto
        && let Ok(get) = js_sys::Reflect::get(&crypto, &"getRandomValues".into())
        && let Ok(get) = get.dyn_into::<js_sys::Function>()
    {
        let array = js_sys::Uint32Array::new_with_length(1);
        if get.call1(&crypto, &array).is_ok() {
            let value = array.get_index(0);
            return if value == 0 { 1 } else { value };
        }
    }
    1 + (js_sys::Math::random() * MAX_SEED).floor() as u32
}

/// Columns of random values, `rows` each, drawn in order from one generator (`randomColumns`).
fn random_columns(id: DistributionId, values: &[f64], seed: u32, rows: usize, columns: usize) -> Option<Vec<Vec<f64>>> {
    let all = random_values(id.spec(), values, &mut create_random(seed), rows * columns)?;
    Some((0..columns).map(|j| all[j * rows..(j + 1) * rows].to_vec()).collect())
}

pub(crate) fn random_data(tool: Tool) -> Form {
    let regional = tool.regional;
    let state = DistributionState::start(tool);
    let rows_count = row_count(&tool.worksheet().worksheet);
    let rows_text = tool.start("rows", if rows_count == 0 { "100".to_owned() } else { rows_count.to_string() });
    let columns_text = tool.start("columns", "1".to_owned());
    let name = tool.start("name", String::new());
    let seed_text = RwSignal::new(new_seed().to_string());
    let whole = move |text: &str| parse_number(text, regional.decimal).filter(|value| value.fract() == 0.0 && *value >= 1.0);
    let parameters = Memo::new(move |_| state.read(regional, tool.lang.get()));
    let rows = Memo::new(move |_| rows_text.with(|text| whole(text)));
    let columns = Memo::new(move |_| columns_text.with(|text| whole(text)));
    let size_ok = Memo::new(move |_| matches!((rows.get(), columns.get()), (Some(r), Some(c)) if r * c <= MAX_RANDOM_VALUES));
    let seed = Memo::new(move |_| seed_text.with(|text| parse_number(text, regional.decimal)).filter(|seed| is_seed(*seed)));
    // What OK would make: the parameters, the size and the seed.
    let valid = Memo::new(move |_| {
        let values = parameters.get().ok()?;
        if !size_ok.get() {
            return None;
        }
        Some((values, rows.get()? as usize, columns.get()? as usize, seed.get()? as u32))
    });
    // The first values of the first column: the same draws OK stores, since the column starts the
    // sequence. None for parameters too large to sample.
    let first = Memo::new(move |_| {
        let (values, rows, _, seed) = valid.get()?;
        random_columns(state.id.get(), &values, seed, rows.min(8), 1).map(|mut columns| columns.remove(0))
    });
    let too_large = move || valid.with(Option::is_some) && first.with(Option::is_none);
    let ready = move || if too_large() { None } else { valid.get() };
    let problem = Memo::new(move |_| {
        let lang = tool.lang.get();
        if let Err((problem, _)) = parameters.get() {
            Some(problem)
        } else if !size_ok.get() {
            let max = count_in(MAX_RANDOM_VALUES, lang);
            Some(translate(&ui::randomSizeInvalid, lang, &[("max", &max)]))
        } else if seed.get().is_none() {
            Some(translate(&ui::randomSeedInvalid, lang, &[("max", &(MAX_SEED as u64).to_string())]))
        } else if too_large() {
            Some(ui::randomTooLarge.get(lang).to_owned())
        } else {
            None
        }
    });
    Form {
        wide: true,
        can_submit: Signal::derive(move || ready().is_some()),
        submit: Rc::new(move || {
            let Some((values, rows, columns, seed)) = untrack(ready) else { return };
            let id = state.id.get_untracked();
            let Some(data) = random_columns(id, &values, seed, rows, columns) else { return };
            let target = used_column_count(&tool.worksheet().worksheet);
            let name = name.get_untracked().trim().to_owned();
            let named = move |j: usize| {
                if name.is_empty() {
                    String::new()
                } else if columns > 1 {
                    format!("{name} {}", j + 1)
                } else {
                    name.clone()
                }
            };
            let template = if columns > 1 { ui::logRandomColumns } else { ui::logRandom };
            let log = fill_all(
                template,
                &[
                    ("rows", count_all(rows as f64)),
                    ("columns", count_all(columns as f64)),
                    ("target", same(column_label(target, None))),
                    ("first", same(column_label(target, None))),
                    ("last", same(column_label(target + columns - 1, None))),
                    ("seed", same(seed.to_string())),
                    ("distribution", describe_all(id, &values, regional)),
                ],
            );
            tool.apply(
                move |worksheet| {
                    let at = used_column_count(worksheet);
                    data.iter().enumerate().fold(worksheet.clone(), |sheet, (j, values)| {
                        let values = values.iter().map(|x| Some(Value::Number(*x))).collect();
                        store_column(&sheet, at + j, Column { name: named(j), kind: ColumnType::Numeric, values })
                    })
                },
                log,
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            let bad = Signal::derive(move || parameters.with(|read| read.as_ref().err().map_or(-2, |(_, bad)| *bad)));
            let number = move |label: Localized, value: RwSignal<String>, invalid: Signal<bool>, hint: Option<Localized>| {
                let hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                    hint.map(|hint| Box::new(move || tool.t(hint)().to_owned()) as Box<_>);
                field(
                    tool,
                    move || tool.t(label)().to_owned(),
                    hint,
                    "",
                    move |id, described_by| {
                        view! {
                            <input
                                id=id
                                inputmode="numeric"
                                aria-describedby=described_by
                                aria-invalid=move || invalid.get().then_some("true")
                                use:shows=move || value.get()
                                on:input=move |event| value.set(event_target_value(&event))
                            />
                        }
                        .into_any()
                    },
                )
            };
            let name_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || tool.t(ui::randomNameHint)().to_owned()));
            let name_field = field(
                tool,
                move || tool.t(ui::randomName)().to_owned(),
                name_hint,
                "",
                move |id, described_by| {
                    view! { <input id=id aria-describedby=described_by use:shows=move || name.get() on:input=move |event| name.set(event_target_value(&event)) /> }
                    .into_any()
                },
            );
            let preview = move || {
                problem.get().unwrap_or_else(|| {
                    let separator = if regional.decimal == Decimal::Comma { "; " } else { ", " };
                    let shown: Vec<String> = first.get().unwrap_or_default().iter().map(|x| display_number(*x, regional)).collect();
                    let more = ready().is_some_and(|(_, rows, ..)| rows > 8);
                    let sample = shown.join(separator) + if more { ", …" } else { "" };
                    tool.say(ui::randomPreview, &[("sample", &sample)])
                })
            };
            view! {
                {distribution_fields(tool, state, bad)}
                <div class="tool__row">
                    {number(ui::randomRows, rows_text, Signal::derive(move || rows.get().is_none() || !size_ok.get()), None)}
                    {number(ui::randomColumns, columns_text, Signal::derive(move || columns.get().is_none() || !size_ok.get()), None)}
                </div>
                {name_field}
                {number(ui::randomSeed, seed_text, Signal::derive(move || seed.get().is_none()), Some(ui::randomSeedHint))}
                <div class="tool__preview-box">
                    <span class="field__label">{tool.t(ui::preview)}</span>
                    <p class=move || if problem.with(Option::is_some) { "tool__preview tool__preview--error" } else { "tool__preview" } role="status">
                        {preview}
                    </p>
                </div>
            }
            .into_any()
        }),
    }
}

// ---- Calc › Probability distributions ----------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Pdf,
    Cdf,
    Inv,
}

/// The mode, with the density called mass for a discrete distribution.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Pdf,
    Pmf,
    Cdf,
    Inv,
}

/// The chosen function of one value: none where it has no value, such as an infinite density
/// (`probabilityOf`).
fn probability_of(mode: Mode, id: DistributionId, values: &[f64], x: f64) -> Option<f64> {
    let spec = id.spec();
    let result = match mode {
        Mode::Pdf => spec.pdf(x, values),
        Mode::Cdf => spec.cdf(x, values),
        Mode::Inv => spec.inv(x, values),
    };
    result.filter(|value| value.is_finite())
}

/// Numbers separated by spaces (or semicolons), or none if any is not a number (`readList`).
fn read_list(text: &str, regional: Regional) -> Option<Vec<f64>> {
    let parts: Vec<&str> = text.split(|c: char| c == ';' || is_space(c)).filter(|part| !part.is_empty()).collect();
    if parts.is_empty() {
        return None;
    }
    parts.iter().map(|part| parse_number(part, regional.decimal)).collect()
}

#[derive(Clone, PartialEq)]
enum Outcome {
    Problem(String),
    Inputs(Vec<f64>),
    Column(Vec<Option<f64>>),
}

pub(crate) fn probability(tool: Tool) -> Form {
    let regional = tool.regional;
    let sheet = tool.worksheet();
    let numeric: Vec<usize> = tool.used_columns().into_iter().filter(|i| sheet.worksheet.columns[*i].kind == ColumnType::Numeric).collect();
    let state = DistributionState::start(tool);
    let mode = tool.start("mode", Mode::Cdf);
    let from_column = tool.start("fromColumn", false);
    let typed = tool.start("typed", String::new());
    let column = tool
        .start_column("column", if numeric.contains(&tool.left) { tool.left as i64 } else { numeric.first().map_or(-1, |i| *i as i64) });
    let name = tool.start("name", String::new());
    let discrete = move || state.id.get().spec().discrete;
    let kind = move || match mode.get() {
        Mode::Pdf if discrete() => Kind::Pmf,
        Mode::Pdf => Kind::Pdf,
        Mode::Cdf => Kind::Cdf,
        Mode::Inv => Kind::Inv,
    };
    let parameters = Memo::new(move |_| state.read(regional, tool.lang.get()));
    let show = move |value: f64| display_number(value, regional);
    let source_name = move || {
        let column = column.get();
        if column < 0 {
            return String::new();
        }
        let sheet = tool.worksheet();
        sheet
            .worksheet
            .columns
            .get(column as usize)
            .map(|each| each.name.clone())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| column_label(column as usize, None))
    };
    // A whole column can be long: compute it again only when its inputs change.
    let column_results = Memo::new(move |_| {
        let (index, values) = (column.get(), parameters.get().ok()?);
        if !from_column.get() || index < 0 {
            return None;
        }
        let (mode, id) = (mode.get(), state.id.get());
        let sheet = tool.worksheet();
        let cells: &[CellValue] = sheet.worksheet.columns.get(index as usize).map_or(&[], |column| &column.values);
        Some(
            cells
                .iter()
                .map(|cell| match cell {
                    Some(Value::Number(x)) => probability_of(mode, id, &values, *x),
                    _ => None,
                })
                .collect::<Vec<_>>(),
        )
    });
    let outcome = Memo::new(move |_| {
        let lang = tool.lang.get();
        if let Err((problem, _)) = parameters.get() {
            return Outcome::Problem(problem);
        }
        if from_column.get() {
            return column_results.get().map_or_else(|| Outcome::Problem(ui::probNoColumns.get(lang).to_owned()), Outcome::Column);
        }
        let text = typed.get();
        if text.trim().is_empty() {
            return Outcome::Problem(String::new());
        }
        let Some(inputs) = read_list(&text, regional) else { return Outcome::Problem(ui::probValuesInvalid.get(lang).to_owned()) };
        if mode.get() == Mode::Inv && inputs.iter().any(|p| !(*p >= 0.0 && *p <= 1.0)) {
            return Outcome::Problem(ui::probProbabilitiesInvalid.get(lang).to_owned());
        }
        Outcome::Inputs(inputs)
    });
    // One result in a language, such as “P(X ≤ 1.96) = 0.975002104852”.
    let result_line = move |x: f64, lang: Lang, values: &[f64]| {
        let (mode, id, kind) = (mode.get(), state.id.get(), kind());
        let Some(result) = probability_of(mode, id, values, x) else { return translate(&ui::probResultNone, lang, &[("x", &show(x))]) };
        let (x, value) = (show(x), show(result));
        match kind {
            Kind::Pdf => translate(&ui::probResultDensity, lang, &[("x", &x), ("value", &value)]),
            Kind::Pmf => translate(&ui::probResultMass, lang, &[("x", &x), ("value", &value)]),
            Kind::Cdf => translate(&ui::probResultCumulative, lang, &[("x", &x), ("value", &value)]),
            Kind::Inv if !id.spec().discrete => translate(&ui::probResultInverse, lang, &[("value", &value), ("p", &x)]),
            Kind::Inv => {
                let reached = id.spec().cdf(result, values).filter(|reached| reached.is_finite()).map_or_else(|| "*".to_owned(), show);
                translate(&ui::probResultInverseDiscrete, lang, &[("value", &value), ("p", &x), ("reached", &reached)])
            }
        }
    };
    let separator = if regional.decimal == Decimal::Comma { " · " } else { "; " };
    let results = move |lang: Lang, values: &[f64], inputs: &[f64]| {
        inputs.iter().map(|x| result_line(*x, lang, values)).collect::<Vec<_>>().join(separator)
    };
    let column_name = move |kind: Kind| match kind {
        Kind::Pdf => ui::probColumnDensity,
        Kind::Pmf => ui::probColumnMass,
        Kind::Cdf => ui::probColumnCumulative,
        Kind::Inv => ui::probColumnInverse,
    };
    let auto_name = move || {
        let source = source_name();
        tool.say(column_name(kind()), &[("name", &source)])
    };
    Form {
        wide: true,
        can_submit: Signal::derive(move || !matches!(outcome.get(), Outcome::Problem(_))),
        submit: Rc::new(move || {
            let (Ok(values), outcome) = (parameters.get_untracked(), outcome.get_untracked()) else { return };
            let id = state.id.get_untracked();
            let distribution = describe_all(id, &values, regional);
            match outcome {
                Outcome::Problem(_) => {}
                Outcome::Inputs(inputs) => {
                    let lines = untrack(|| LANGS.map(|lang| results(lang, &values, &inputs)));
                    tool.report(fill_all(ui::logProbability, &[("distribution", distribution), ("results", lines)]));
                }
                Outcome::Column(cells) => {
                    let target = used_column_count(&tool.worksheet().worksheet);
                    let kind = untrack(kind);
                    let what = match kind {
                        Kind::Pdf => ui::probWhatDensity,
                        Kind::Pmf => ui::probWhatMass,
                        Kind::Cdf => ui::probWhatCumulative,
                        Kind::Inv => ui::probWhatInverse,
                    };
                    let typed_name = name.get_untracked().trim().to_owned();
                    let column_name = if typed_name.is_empty() { untrack(auto_name) } else { typed_name };
                    let log = fill_all(
                        ui::logProbabilityColumn,
                        &[
                            ("what", [what.en.to_owned(), what.es.to_owned()]),
                            ("source", same(untrack(source_name))),
                            ("target", same(column_label(target, None))),
                            ("distribution", distribution),
                        ],
                    );
                    let values: Vec<CellValue> = cells.iter().map(|cell| cell.map(Value::Number)).collect();
                    tool.apply(
                        move |worksheet| {
                            let at = used_column_count(worksheet);
                            store_column(
                                worksheet,
                                at,
                                Column { name: column_name.clone(), kind: ColumnType::Numeric, values: values.clone() },
                            )
                        },
                        log,
                    );
                }
            }
        }),
        submit_label: None,
        body: Box::new(move || {
            let bad = Signal::derive(move || parameters.with(|read| read.as_ref().err().map_or(-2, |(_, bad)| *bad)));
            let mode_radio = move |each: Mode, label: Box<dyn Fn() -> &'static str + Send + Sync>| {
                view! {
                    <label>
                        <input type="radio" prop:checked=move || mode.get() == each on:change=move |_| mode.set(each) />
                        {move || label()}
                    </label>
                }
            };
            let typed_field = move || {
                (!from_column.get()).then(|| {
                    let hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                        Some(Box::new(move || tool.t(ui::probValuesHint)().to_owned()));
                    let label = move || tool.t(if mode.get() == Mode::Inv { ui::probValuesP } else { ui::probValuesX })().to_owned();
                    field(tool, label, hint, "field--nested", move |id, described_by| {
                        view! {
                            <input
                                id=id
                                inputmode="decimal"
                                aria-describedby=described_by
                                use:shows=move || typed.get()
                                on:input=move |event| typed.set(event_target_value(&event))
                            />
                        }
                        .into_any()
                    })
                })
            };
            let column_fields = {
                let numeric = numeric.clone();
                move || {
                    from_column.get().then(|| {
                        let name_field = field(tool, move || tool.t(ui::newColumnName)().to_owned(), None, "", move |id, _| {
                            view! {
                                <input id=id placeholder=auto_name use:shows=move || name.get() on:input=move |event| name.set(event_target_value(&event)) />
                            }
                            .into_any()
                        });
                        view! {
                            <div class="field--nested tool__row">
                                {column_select(tool, move || tool.t(ui::probInputColumn)().to_owned(), numeric.clone(), column, false, None)}
                                {name_field}
                            </div>
                        }
                    })
                }
            };
            let no_numeric = numeric.is_empty();
            let preview = move || {
                let lang = tool.lang.get();
                match outcome.get() {
                    Outcome::Problem(problem) => problem,
                    Outcome::Inputs(inputs) => parameters.get().map(|values| results(lang, &values, &inputs)).unwrap_or_default(),
                    Outcome::Column(cells) => {
                        let shown: Vec<String> = cells.iter().take(8).map(|cell| cell.map_or_else(|| "*".to_owned(), show)).collect();
                        let sample = shown.join(separator) + if cells.len() > 8 { ", …" } else { "" };
                        let count = count_in(cells.len() as f64, lang);
                        translate(
                            &plural(cells.len() as f64, ui::previewValue, ui::previewValues),
                            lang,
                            &[("type", ui::typeNumeric.get(lang)), ("count", &count), ("sample", &sample)],
                        )
                    }
                }
            };
            let failed = move || matches!(outcome.get(), Outcome::Problem(problem) if !problem.is_empty());
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(ui::probCalculate)}</legend>
                    {mode_radio(Mode::Pdf, Box::new(move || if discrete() { ui::probMass.get(tool.lang.get()) } else { ui::probDensity.get(tool.lang.get()) }))}
                    {mode_radio(Mode::Cdf, Box::new(tool.t(ui::probCumulative)))}
                    {mode_radio(Mode::Inv, Box::new(tool.t(ui::probInverse)))}
                </fieldset>
                {distribution_fields(tool, state, bad)}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(ui::probInput)}</legend>
                    <label>
                        <input type="radio" prop:checked=move || !from_column.get() on:change=move |_| from_column.set(false) />
                        {tool.t(ui::probTyped)}
                    </label>
                    {typed_field}
                    <label>
                        <input type="radio" prop:checked=move || from_column.get() disabled=no_numeric on:change=move |_| from_column.set(true) />
                        {tool.t(ui::probColumn)}
                    </label>
                    {column_fields}
                </fieldset>
                <div class="tool__preview-box">
                    <span class="field__label">{tool.t(ui::preview)}</span>
                    <p class=move || if failed() { "tool__preview tool__preview--error" } else { "tool__preview" } role="status">
                        {preview}
                    </p>
                </div>
            }
            .into_any()
        }),
    }
}
