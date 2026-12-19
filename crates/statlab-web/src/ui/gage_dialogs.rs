//! Stat › Quality Tools › Gage study › Gage R&R (crossed): each part measured the same number of
//! times by each operator, its variation split into the gage's (repeatability and
//! reproducibility) and the parts', by ANOVA or by Xbar and R; and Gage R&R (nested), each operator
//! measuring parts of their own, by the nested ANOVA.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::js::trim;
use statlab_report::i18n::Localized;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::gage::{MOST_OPERATORS, MOST_PARTS};

use super::analyses::{group_count, labelled_group_select, number, numeric_columns, words};
use super::tools::{Form, Tool, column_choice, empty, marked, radios, text_box};

/// A number field's value and its problem: empty is none.
type Read = (Option<f64>, Option<String>);

pub(crate) fn crossed(tool: Tool) -> Form {
    study(tool, false)
}

pub(crate) fn nested(tool: Tool) -> Form {
    study(tool, true)
}

fn study(tool: Tool, nested: bool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let first = usable.iter().copied().find(|&index| super::analyses::selected(tool, index)).or_else(|| usable.first().copied());
    let column = RwSignal::new(first.map_or(-1, |index| index as i64));
    let part = RwSignal::new(-1i64);
    let operator = RwSignal::new(-1i64);
    let method = RwSignal::new("anova");
    let alpha_text = RwSignal::new("0.05".to_owned());
    let multiplier_text = RwSignal::new("6".to_owned());
    let lower_text = RwSignal::new(String::new());
    let upper_text = RwSignal::new(String::new());
    let tolerance_text = RwSignal::new(String::new());
    let historical_text = RwSignal::new(String::new());

    let read = move |text: RwSignal<String>, check: fn(f64) -> Option<Localized>| {
        Memo::new(move |_| -> Read {
            text.with(|text| {
                if trim(text).is_empty() {
                    return (None, None);
                }
                let lang = tool.lang.get();
                match number(tool, text) {
                    None => (None, Some(dl::gageNumberInvalid.get(lang).to_owned())),
                    Some(value) => match check(value) {
                        Some(problem) => (None, Some(problem.get(lang).to_owned())),
                        None => (Some(value), None),
                    },
                }
            })
        })
    };
    let any = |_: f64| None;
    let positive = |value: f64| (value <= 0.0).then_some(dl::gagePositive);
    let alpha = read(alpha_text, |value| (!(0.000_001..=0.5).contains(&value)).then_some(dl::gageAlphaInvalid));
    let multiplier = read(multiplier_text, positive);
    let lower = read(lower_text, any);
    let upper = read(upper_text, any);
    let tolerance = read(tolerance_text, positive);
    let historical = read(historical_text, positive);
    let anova = Signal::derive(move || method.get() == "anova");
    // The limits' and the tolerance's problems together, shown under the tolerance.
    let specs_error = Memo::new(move |_| {
        let ((lower, _), (upper, _), (tolerance, tolerance_error)) = (lower.get(), upper.get(), tolerance.get());
        if tolerance_error.is_some() {
            return tolerance_error;
        }
        match (lower, upper, tolerance) {
            (Some(lower), Some(upper), _) if upper <= lower => Some(tool.t(dl::gageSpecsOrder)().to_owned()),
            (Some(_), _, Some(_)) | (_, Some(_), Some(_)) => Some(tool.t(dl::gageToleranceAndLimits)().to_owned()),
            _ => None,
        }
    });
    let counts_ok = Memo::new(move |_| {
        let sheet = &tool.worksheet().worksheet;
        // A nested study's parts are counted when it runs: each operator's are its own.
        (nested || group_count(sheet, part.get()) <= MOST_PARTS)
            && (operator.get() < 0 || group_count(sheet, operator.get()) <= MOST_OPERATORS)
    });
    let needs_operator = Signal::derive(move || (nested || !anova.get()) && operator.get() < 0);
    let can_submit = Signal::derive(move || {
        let (column, part, operator) = (column.get(), part.get(), operator.get());
        column >= 0
            && part >= 0
            && part != column
            && (operator < 0 || (operator != column && operator != part))
            && counts_ok.get()
            && !needs_operator.get()
            && (nested || !anova.get() || alpha.with(|(value, _)| value.is_some()))
            && multiplier.with(|(value, _)| value.is_some())
            && [lower, upper, historical].iter().all(|field| field.with(|(_, error)| error.is_none()))
            && specs_error.with(Option::is_none)
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let value = |field: Memo<Read>| field.get_untracked().0;
            if nested {
                tool.run(json!({
                    "part": part.get_untracked(),
                    "operator": operator.get_untracked(),
                    "column": column.get_untracked(),
                    "multiplier": value(multiplier).unwrap_or(6.0),
                    "lower": value(lower),
                    "upper": value(upper),
                    "tolerance": value(tolerance),
                    "historical": value(historical),
                }));
                return;
            }
            tool.run(json!({
                "part": part.get_untracked(),
                "operator": operator.get_untracked(),
                "column": column.get_untracked(),
                "method": method.get_untracked(),
                "alpha": value(alpha).unwrap_or(0.05),
                "multiplier": value(multiplier).unwrap_or(6.0),
                "lower": value(lower),
                "upper": value(upper),
                "tolerance": value(tolerance),
                "historical": value(historical),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            let number_field = move |label: Localized, text: RwSignal<String>, error: Signal<Option<String>>, hint: Option<Localized>| {
                let bad = Signal::derive(move || error.with(Option::is_some));
                let shown = move || error.get().or_else(|| hint.map(|hint| tool.t(hint)().to_owned()));
                text_box(tool, words(tool, label), text, shown, bad, marked(false, bad), Some("decimal"))
            };
            let error_of = |field: Memo<Read>| Signal::derive(move || field.with(|(_, error)| error.clone()));
            let required = move |field: Memo<Read>, text: RwSignal<String>| {
                Signal::derive(move || {
                    field
                        .with(|(_, error)| error.clone())
                        .or_else(|| text.with(|text| trim(text).is_empty()).then(|| tool.t(dl::gageNumberInvalid)().to_owned()))
                })
            };
            let operator_hint = move || {
                if nested {
                    tool.t(dl::gageOperatorNestedHint)().to_owned()
                } else if needs_operator.get() {
                    tool.t(dl::gageXbarRNeedsOperator)().to_owned()
                } else {
                    tool.t(dl::gageOperatorHint)().to_owned()
                }
            };
            let part_hint = if nested { dl::gagePartNestedHint } else { dl::gagePartHint };
            let operator_label = if nested { dl::gageOperatorNested } else { dl::gageOperator };
            let alpha_field =
                move || (!nested && anova.get()).then(|| number_field(dl::gageAlpha, alpha_text, required(alpha, alpha_text), None));
            let method_field = (!nested)
                .then(|| radios(tool, "gage-method", dl::gageMethod, &[("anova", dl::gageAnova), ("xbarR", dl::gageXbarR)], method));
            view! {
                {labelled_group_select(tool, dl::gagePart, move || vec![column.get(), operator.get()], part, MOST_PARTS, move || {
                    tool.t(part_hint)().to_owned()
                })}
                {labelled_group_select(tool, operator_label, move || vec![column.get(), part.get()], operator, MOST_OPERATORS, operator_hint)}
                {column_choice(tool, words(tool, dl::gageMeasurement), columns, column.into(), move |chosen| column.set(chosen), false, None)}
                {method_field}
                {alpha_field}
                {number_field(dl::gageMultiplier, multiplier_text, required(multiplier, multiplier_text), Some(dl::gageMultiplierHint))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::gageSpecs)}</legend>
                    {number_field(dl::gageLower, lower_text, error_of(lower), None)}
                    {number_field(dl::gageUpper, upper_text, error_of(upper), None)}
                    {number_field(dl::gageTolerance, tolerance_text, specs_error.into(), Some(dl::gageSpecsHint))}
                </fieldset>
                {number_field(dl::gageHistorical, historical_text, error_of(historical), Some(dl::gageHistoricalHint))}
            }
            .into_any()
        }),
    }
}
