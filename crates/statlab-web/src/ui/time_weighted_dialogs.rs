//! Stat › Control Charts › Time-weighted charts: the moving average, EWMA and CUSUM dialogs (P8a).
//! One column in subgroups (of a size, or marked by an ID column; a size of 1 charts individual
//! values) or a subgroup per row across columns, the target and the standard deviation if known,
//! how σ is estimated within subgroups, and each chart's own numbers.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{as_i64, initial_columns, numeric_columns, other_columns, whole_number, words};
use super::control_dialogs::sigma_words;
use super::gage_dialogs::{number_box, number_reader, required};
use super::tools::{Form, Tool, choice, column_choice, column_list, empty, radio, text_box};

/// A field's check: its problem, or none.
type Check = fn(f64) -> Option<Localized>;

/// How σ is estimated within subgroups, the pooled standard deviation first.
const METHODS: [&str; 3] = ["pooled", "sbar", "rbar"];

fn positive(value: f64) -> Option<Localized> {
    (!(value > 0.0 && value.is_finite())).then_some(dl::twdPositive)
}

fn weight(value: f64) -> Option<Localized> {
    (!(value > 0.0 && value <= 1.0)).then_some(dl::twdLambdaInvalid)
}

fn width(value: f64) -> Option<Localized> {
    (!(value > 0.0 && value <= 10.0)).then_some(dl::twdWidthInvalid)
}

fn allowance(value: f64) -> Option<Localized> {
    (!(0.0..=10.0).contains(&value)).then_some(dl::twdKInvalid)
}

fn interval(value: f64) -> Option<Localized> {
    (!(value > 0.0 && value <= 100.0)).then_some(dl::twdHInvalid)
}

fn span(value: f64) -> Option<Localized> {
    (!(value.fract() == 0.0 && (2.0..=100.0).contains(&value))).then_some(dl::twdSpanInvalid)
}

fn any(_: f64) -> Option<Localized> {
    None
}

fn time_weighted(tool: Tool, chart: &'static str) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let layout = tool.start("layout", "column");
    let chosen = tool.start("columns", initial_columns(&numeric, tool).into_iter().take(1).collect::<Vec<usize>>());
    let size_mode = tool.start("subgroup.kind", "number");
    let size_text = tool.start("subgroup.value", "1".to_owned());
    let size_column = tool.start("subgroup.column", -1);
    let method = tool.start("sigmaMethod", "pooled");
    let target_text = tool.start("target", String::new());
    let sigma_text = tool.start("sigma", String::new());
    let (first_text, second_text) = match chart {
        "moving-average" => (tool.start("span", "3".to_owned()), tool.start("width", "3".to_owned())),
        "ewma" => (tool.start("lambda", "0.2".to_owned()), tool.start("width", "3".to_owned())),
        _ => (tool.start("k", "0.5".to_owned()), tool.start("h", "4".to_owned())),
    };
    let target = number_reader(tool, target_text, any);
    let sigma = number_reader(tool, sigma_text, positive);
    let (first_check, second_check): (Check, Check) = match chart {
        "moving-average" => (span, width),
        "ewma" => (weight, width),
        _ => (allowance, interval),
    };
    let first = number_reader(tool, first_text, first_check);
    let second = number_reader(tool, second_text, second_check);
    let others = Signal::derive(move || other_columns(tool, &as_i64(&chosen.get())));
    let size_number = Memo::new(move |_| size_text.with(|text| whole_number(text, 1.0)));
    let size_ok = Signal::derive(move || {
        layout.get() == "rows" || if size_mode.get() == "number" { size_number.get().is_some() } else { size_column.get() >= 0 }
    });
    let columns_ok = Signal::derive(move || {
        let count = chosen.with(Vec::len);
        if layout.get() == "rows" { count >= 2 } else { count == 1 }
    });
    let can_submit = Signal::derive(move || {
        columns_ok.get()
            && size_ok.get()
            && target.with(|(_, error)| error.is_none())
            && sigma.with(|(_, error)| error.is_none())
            && first.with(|(value, _)| value.is_some())
            && second.with(|(value, _)| value.is_some())
    });
    let (first_label, first_hint, second_label, second_hint) = match chart {
        "moving-average" => (dl::twdSpan, dl::twdSpanHint, dl::twdWidth, dl::twdWidthHint),
        "ewma" => (dl::twdLambda, dl::twdLambdaHint, dl::twdWidth, dl::twdWidthHint),
        _ => (dl::twdK, dl::twdKHint, dl::twdH, dl::twdHHint),
    };
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let subgroup = match (size_mode.get_untracked(), size_column.get_untracked()) {
                ("column", column) if column >= 0 => json!({ "kind": "column", "column": column }),
                _ => json!({ "kind": "number", "value": size_number.get_untracked().unwrap_or(1.0) }),
            };
            let (a, b) = (first.get_untracked().0.unwrap_or(f64::NAN), second.get_untracked().0.unwrap_or(f64::NAN));
            let mut settings = json!({
                "columns": chosen.get_untracked(),
                "layout": layout.get_untracked(),
                "subgroup": subgroup,
                "target": target.get_untracked().0,
                "sigma": sigma.get_untracked().0,
                "sigmaMethod": method.get_untracked(),
            });
            match chart {
                "moving-average" => (settings["span"], settings["width"]) = (json!(a), json!(b)),
                "ewma" => (settings["lambda"], settings["width"]) = (json!(a), json!(b)),
                _ => (settings["k"], settings["h"]) = (json!(a), json!(b)),
            }
            tool.run(settings)
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let variables_label = move || tool.t(if layout.get() == "rows" { dl::ccRowColumns } else { dl::twdColumn })().to_owned();
            let sizes = move || {
                (layout.get() == "column").then(|| {
                    let size_field = move || {
                        (size_mode.get() == "number").then(|| {
                            let hint = move || {
                                if size_text.with(|text| !statlab_data::js::trim(text).is_empty()) && size_number.get().is_none() {
                                    return Some(tool.say(dl::ccSizeInvalid, &[("min", "1")]));
                                }
                                Some(tool.t(dl::twdSizeHint)().to_owned())
                            };
                            text_box(tool, words(tool, dl::ccSubgroupSize), size_text, hint, Signal::stored(false), || "field--nested".to_owned(), Some("numeric"))
                        })
                    };
                    let column_field = move || {
                        (size_mode.get() == "column").then(|| {
                            view! {
                                <div class="field--nested">
                                    {column_choice(tool, words(tool, dl::ccIdColumn), others, size_column.into(), move |column| size_column.set(column), true, Some(Box::new(words(tool, dl::ccIdColumnHint))))}
                                </div>
                            }
                        })
                    };
                    view! {
                        <fieldset class="field field--radios">
                            <legend class="field__label">{tool.t(dl::ccSubgroups)}</legend>
                            {radio(tool, "tw-size", "number", dl::ccSubgroupSize, size_mode)}
                            {size_field}
                            {radio(tool, "tw-size", "column", dl::ccSubgroupIds, size_mode)}
                            {column_field}
                        </fieldset>
                    }
                })
            };
            let methods = || METHODS.iter().map(|&method| (method, sigma_words(method))).collect();
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ccLayout)}</legend>
                    {radio(tool, "tw-layout", "column", dl::ccLayoutColumn, layout)}
                    {radio(tool, "tw-layout", "rows", dl::ccLayoutRows, layout)}
                </fieldset>
                {column_list(tool, variables_label, numeric.clone(), chosen, None, Signal::stored(false))}
                {sizes}
                {number_box(tool, first_label, first_text, required(tool, first, first_text), Some(first_hint))}
                {number_box(tool, second_label, second_text, required(tool, second, second_text), Some(second_hint))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ccKnown)}</legend>
                    {number_box(tool, dl::twdTarget, target_text, Signal::derive(move || target.with(|(_, error)| error.clone())), Some(dl::twdTargetHint))}
                    {number_box(tool, dl::twdSigma, sigma_text, Signal::derive(move || sigma.with(|(_, error)| error.clone())), Some(dl::twdSigmaHint))}
                </fieldset>
                {choice(tool, dl::ccSigmaMethod, methods, method.into(), move |chosen| method.set(chosen), move || Some(tool.t(dl::twdMethodHint)().to_owned()))}
            }
            .into_any()
        }),
    }
}

pub(crate) fn moving_average(tool: Tool) -> Form {
    time_weighted(tool, "moving-average")
}

pub(crate) fn ewma(tool: Tool) -> Form {
    time_weighted(tool, "ewma")
}

pub(crate) fn cusum(tool: Tool) -> Form {
    time_weighted(tool, "cusum")
}
