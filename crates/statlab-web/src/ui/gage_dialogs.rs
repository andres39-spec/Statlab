//! Stat › Quality Tools › Gage study › Gage R&R (crossed): each part measured the same number of
//! times by each operator, its variation split into the gage's (repeatability and
//! reproducibility) and the parts', by ANOVA or by Xbar and R; and Gage R&R (nested), each operator
//! measuring parts of their own, by the nested ANOVA; the Gage run chart, every reading by part;
//! Gage linearity and bias and the Type 1 gage study, a gage against reference parts; the Attribute
//! gage study, a pass or fail gauge against parts of known value; EMP crossed, a crossed study
//! judged by Wheeler's method; and Create
//! gage R&R study worksheet, the run sheet of a crossed study.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::js::trim;
use statlab_report::i18n::Localized;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::attribute_agreement::{MOST_CATEGORIES, MOST_RATINGS, MOST_SAMPLES};
use statlab_report::scripts::attribute_gage::MOST_PARTS as MOST_PARTS_ATTRIBUTE;
use statlab_report::scripts::gage::{MOST_OPERATORS, MOST_PARTS};

use super::analyses::{group_count, labelled_group_select, number, numeric_columns, words};
use super::tools::{Form, Tool, check, column_choice, empty, marked, radios, text_box};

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
    let column = tool.start("column", first.map_or(-1, |index| index as i64));
    let part = tool.start("part", -1i64);
    let operator = tool.start("operator", -1i64);
    let method = tool.start("method", "anova");
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let multiplier_text = tool.start("multiplier", "6".to_owned());
    let lower_text = tool.start("lower", String::new());
    let upper_text = tool.start("upper", String::new());
    let tolerance_text = tool.start("tolerance", String::new());
    let historical_text = tool.start("historical", String::new());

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

/// EMP crossed: a crossed study judged by Wheeler's method, with the method, the level for removing
/// the interaction, the decision charts' chance of a false alarm and the measurement increment.
pub(crate) fn emp(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let first = usable.iter().copied().find(|&index| super::analyses::selected(tool, index)).or_else(|| usable.first().copied());
    let column = tool.start("column", first.map_or(-1, |index| index as i64));
    let part = tool.start("part", -1i64);
    let operator = tool.start("operator", -1i64);
    let method = tool.start("method", "anova");
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let decision_text = tool.start("decision", "0.05".to_owned());
    let increment_text = tool.start("increment", String::new());
    let level = |value: f64| (!(0.000_001..=0.5).contains(&value)).then_some(dl::gageAlphaInvalid);
    let alpha = number_reader(tool, alpha_text, level);
    let decision = number_reader(tool, decision_text, level);
    let increment = number_reader(tool, increment_text, positive);
    let anova = Signal::derive(move || method.get() == "anova");
    let counts_ok = Memo::new(move |_| {
        let sheet = &tool.worksheet().worksheet;
        group_count(sheet, part.get()) <= MOST_PARTS && group_count(sheet, operator.get()) <= MOST_OPERATORS
    });
    let can_submit = Signal::derive(move || {
        let (column, part, operator) = (column.get(), part.get(), operator.get());
        column >= 0
            && part >= 0
            && operator >= 0
            && part != column
            && operator != column
            && operator != part
            && counts_ok.get()
            && (!anova.get() || alpha.with(|(value, _)| value.is_some()))
            && decision.with(|(value, _)| value.is_some())
            && increment.with(|(_, error)| error.is_none())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "part": part.get_untracked(),
                "operator": operator.get_untracked(),
                "column": column.get_untracked(),
                "method": method.get_untracked(),
                "alpha": alpha.get_untracked().0.unwrap_or(0.05),
                "decision": decision.get_untracked().0.unwrap_or(0.05),
                "increment": increment.get_untracked().0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            let alpha_field =
                move || anova.get().then(|| number_box(tool, dl::gageAlpha, alpha_text, required(tool, alpha, alpha_text), None));
            let increment_error = Signal::derive(move || increment.with(|(_, error)| error.clone()));
            view! {
                {labelled_group_select(tool, dl::gagePart, move || vec![column.get(), operator.get()], part, MOST_PARTS, move || {
                    tool.t(dl::gagePartHint)().to_owned()
                })}
                {labelled_group_select(tool, dl::gageOperatorNested, move || vec![column.get(), part.get()], operator, MOST_OPERATORS, move || {
                    tool.t(dl::empOperatorHint)().to_owned()
                })}
                {column_choice(tool, words(tool, dl::gageMeasurement), columns, column.into(), move |chosen| column.set(chosen), false, None)}
                {radios(tool, "emp-method", dl::gageMethod, &[("anova", dl::gageAnova), ("xbarR", dl::gageXbarR)], method)}
                {alpha_field}
                {number_box(tool, dl::empDecision, decision_text, required(tool, decision, decision_text), Some(dl::empDecisionHint))}
                {number_box(tool, dl::empIncrement, increment_text, increment_error, Some(dl::empIncrementHint))}
            }
            .into_any()
        }),
    }
}

/// The Gage run chart: a part column, an optional operator column and the readings.
pub(crate) fn run_chart(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let first = usable.iter().copied().find(|&index| super::analyses::selected(tool, index)).or_else(|| usable.first().copied());
    let column = tool.start("column", first.map_or(-1, |index| index as i64));
    let part = tool.start("part", -1i64);
    let operator = tool.start("operator", -1i64);
    let counts_ok = Memo::new(move |_| {
        let sheet = &tool.worksheet().worksheet;
        group_count(sheet, part.get()) <= MOST_PARTS && (operator.get() < 0 || group_count(sheet, operator.get()) <= MOST_OPERATORS)
    });
    let can_submit = Signal::derive(move || {
        let (column, part, operator) = (column.get(), part.get(), operator.get());
        column >= 0 && part >= 0 && part != column && (operator < 0 || (operator != column && operator != part)) && counts_ok.get()
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({ "part": part.get_untracked(), "operator": operator.get_untracked(), "column": column.get_untracked() }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            view! {
                {labelled_group_select(tool, dl::gagePart, move || vec![column.get(), operator.get()], part, MOST_PARTS, move || {
                    tool.t(dl::gageRunPartHint)().to_owned()
                })}
                {labelled_group_select(tool, dl::gageOperator, move || vec![column.get(), part.get()], operator, MOST_OPERATORS, move || {
                    tool.t(dl::gageOperatorHint)().to_owned()
                })}
                {column_choice(tool, words(tool, dl::gageMeasurement), columns, column.into(), move |chosen| column.set(chosen), false, None)}
            }
            .into_any()
        }),
    }
}

/// A number field read on each change: empty is none, a number that fails `check` its problem.
pub(crate) fn number_reader(tool: Tool, text: RwSignal<String>, check: fn(f64) -> Option<Localized>) -> Memo<Read> {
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
}

/// A labelled number field with its problem, or its hint when it has none.
pub(crate) fn number_box(
    tool: Tool,
    label: Localized,
    text: RwSignal<String>,
    error: Signal<Option<String>>,
    hint: Option<Localized>,
) -> AnyView {
    let bad = Signal::derive(move || error.with(Option::is_some));
    let shown = move || error.get().or_else(|| hint.map(|hint| tool.t(hint)().to_owned()));
    text_box(tool, words(tool, label), text, shown, bad, marked(false, bad), Some("decimal")).into_any()
}

/// A field's problem, or "Enter a number." when it is required and empty.
pub(crate) fn required(tool: Tool, field: Memo<Read>, text: RwSignal<String>) -> Signal<Option<String>> {
    Signal::derive(move || {
        field
            .with(|(_, error)| error.clone())
            .or_else(|| text.with(|text| trim(text).is_empty()).then(|| tool.t(dl::gageNumberInvalid)().to_owned()))
    })
}

pub(crate) fn positive(value: f64) -> Option<Localized> {
    (value <= 0.0).then_some(dl::gagePositive)
}

/// Gage linearity and bias: a column of reference values, a column of readings, and the process
/// variation if known.
pub(crate) fn linearity(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let reference = tool.start("reference", usable.first().map_or(-1, |&index| index as i64));
    let column = tool.start("column", usable.get(1).map_or(-1, |&index| index as i64));
    let variation_text = tool.start("variation", String::new());
    let variation = number_reader(tool, variation_text, positive);
    let method = tool.start("method", "range");
    let can_submit = Signal::derive(move || {
        let (reference, column) = (reference.get(), column.get());
        reference >= 0 && column >= 0 && reference != column && variation.with(|(_, error)| error.is_none())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "reference": reference.get_untracked(),
                "column": column.get_untracked(),
                "variation": variation.get_untracked().0,
                "method": method.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.len() < 2 {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            let hint = |text: Localized| -> super::tools::Hint { Some(Box::new(move || tool.t(text)().to_owned())) };
            view! {
                {column_choice(tool, words(tool, dl::gageLinReference), columns, reference.into(), move |chosen| reference.set(chosen), false, hint(dl::gageLinReferenceHint))}
                {column_choice(tool, words(tool, dl::gageLinReadings), columns, column.into(), move |chosen| column.set(chosen), false, hint(dl::gageLinReadingsHint))}
                {number_box(tool, dl::gageVariation, variation_text, Signal::derive(move || variation.with(|(_, error)| error.clone())), Some(dl::gageVariationHint))}
                {radios(tool, "linearity-method", dl::gageLinMethod, &[("range", dl::gageLinMethodRange), ("sd", dl::gageLinMethodSd)], method)}
            }
            .into_any()
        }),
    }
}

/// Type 1 gage study: the readings of one reference part, its true value, the tolerance (both
/// limits or its width), K and L, and the gage's resolution if known.
pub(crate) fn type1(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let first = usable.iter().copied().find(|&index| super::analyses::selected(tool, index)).or_else(|| usable.first().copied());
    let column = tool.start("column", first.map_or(-1, |index| index as i64));
    let reference_text = tool.start("reference", String::new());
    let lower_text = tool.start("lower", String::new());
    let upper_text = tool.start("upper", String::new());
    let tolerance_text = tool.start("tolerance", String::new());
    let percent_text = tool.start("percent", "20".to_owned());
    let multiplier_text = tool.start("multiplier", "6".to_owned());
    let resolution_text = tool.start("resolution", String::new());
    let any = |_: f64| None;
    let reference = number_reader(tool, reference_text, any);
    let lower = number_reader(tool, lower_text, any);
    let upper = number_reader(tool, upper_text, any);
    let tolerance = number_reader(tool, tolerance_text, positive);
    let percent = number_reader(tool, percent_text, |value| (!(value > 0.0 && value <= 100.0)).then_some(dl::gageT1PercentInvalid));
    let multiplier = number_reader(tool, multiplier_text, positive);
    let resolution = number_reader(tool, resolution_text, positive);
    // The limits' and the tolerance's problems together, shown under the tolerance.
    let specs_error = Memo::new(move |_| {
        let ((lower, lower_error), (upper, upper_error), (tolerance, tolerance_error)) = (lower.get(), upper.get(), tolerance.get());
        if tolerance_error.is_some() || lower_error.is_some() || upper_error.is_some() {
            return tolerance_error.or(lower_error).or(upper_error);
        }
        match (lower, upper, tolerance) {
            (Some(lower), Some(upper), None) if upper <= lower => Some(tool.t(dl::gageSpecsOrder)().to_owned()),
            (Some(_), Some(_), None) | (None, None, Some(_)) => None,
            (None, None, None) | (Some(_), None, None) | (None, Some(_), None) => Some(tool.t(dl::gageT1NeedsTolerance)().to_owned()),
            _ => Some(tool.t(dl::gageToleranceAndLimits)().to_owned()),
        }
    });
    let can_submit = Signal::derive(move || {
        column.get() >= 0
            && reference.with(|(value, _)| value.is_some())
            && percent.with(|(value, _)| value.is_some())
            && multiplier.with(|(value, _)| value.is_some())
            && resolution.with(|(_, error)| error.is_none())
            && specs_error.with(Option::is_none)
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let value = |field: Memo<Read>| field.get_untracked().0;
            tool.run(json!({
                "column": column.get_untracked(),
                "reference": value(reference),
                "lower": value(lower),
                "upper": value(upper),
                "tolerance": value(tolerance),
                "percent": value(percent).unwrap_or(20.0),
                "multiplier": value(multiplier).unwrap_or(6.0),
                "resolution": value(resolution),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            let hint: super::tools::Hint = Some(Box::new(move || tool.t(dl::gageT1ReadingsHint)().to_owned()));
            let error_of = |field: Memo<Read>| Signal::derive(move || field.with(|(_, error)| error.clone()));
            view! {
                {column_choice(tool, words(tool, dl::gageT1Readings), columns, column.into(), move |chosen| column.set(chosen), false, hint)}
                {number_box(tool, dl::gageT1Reference, reference_text, required(tool, reference, reference_text), Some(dl::gageT1ReferenceHint))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::gageT1Specs)}</legend>
                    {number_box(tool, dl::gageLower, lower_text, Signal::derive(|| None), None)}
                    {number_box(tool, dl::gageUpper, upper_text, Signal::derive(|| None), None)}
                    {number_box(tool, dl::gageTolerance, tolerance_text, specs_error.into(), Some(dl::gageT1SpecsHint))}
                </fieldset>
                {number_box(tool, dl::gageT1Percent, percent_text, required(tool, percent, percent_text), Some(dl::gageT1PercentHint))}
                {number_box(tool, dl::gageT1Multiplier, multiplier_text, required(tool, multiplier, multiplier_text), Some(dl::gageT1MultiplierHint))}
                {number_box(tool, dl::gageT1Resolution, resolution_text, error_of(resolution), Some(dl::gageT1ResolutionHint))}
            }
            .into_any()
        }),
    }
}

/// Attribute gage study: each part's reference value and its acceptances (one row a part) or each
/// check's answer (one row a check), the limit the gauge checks and its side, and the bias test.
pub(crate) fn attribute(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let part = tool.start("part", -1i64);
    let reference = tool.start("reference", usable.first().map_or(-1, |&index| index as i64));
    let counts = tool.start_from(usable.get(1).map_or(-1, |&index| index as i64), |saved| {
        (saved.get("data")? == "summarized").then(|| saved.get("column")?.as_i64())?
    });
    let answers = tool.start_from(-1i64, |saved| (saved.get("data")? == "raw").then(|| saved.get("column")?.as_i64())?);
    let data = tool.start("data", "summarized");
    let side = tool.start("side", "lower");
    let method = tool.start("method", "aiag");
    let trials_text = tool.start("trials", "20".to_owned());
    let accept_text = tool.start("accept", String::new());
    let limit_text = tool.start("limit", String::new());
    let whole = |value: f64| (!(value >= 1.0 && value.fract() == 0.0 && value <= 1e9)).then_some(dl::gageAgTrialsInvalid);
    let trials = number_reader(tool, trials_text, whole);
    let limit = number_reader(tool, limit_text, |_| None);
    let raw = Signal::derive(move || data.get() == "raw");
    let column = Signal::derive(move || if raw.get() { answers.get() } else { counts.get() });
    let accept_missing = Signal::derive(move || raw.get() && accept_text.with(|text| trim(text).is_empty()));
    let can_submit = Signal::derive(move || {
        let (part, reference, column) = (part.get(), reference.get(), column.get());
        part >= 0
            && reference >= 0
            && column >= 0
            && part != reference
            && part != column
            && reference != column
            && limit.with(|(value, _)| value.is_some())
            && (raw.get() || trials.with(|(value, _)| value.is_some()))
            && !accept_missing.get()
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let raw = raw.get_untracked();
            tool.run(json!({
                "part": part.get_untracked(),
                "reference": reference.get_untracked(),
                "column": if raw { answers.get_untracked() } else { counts.get_untracked() },
                "data": data.get_untracked(),
                "trials": if raw { None } else { trials.get_untracked().0 },
                "accept": if raw { trim(&accept_text.get_untracked()).to_owned() } else { String::new() },
                "side": side.get_untracked(),
                "limit": limit.get_untracked().0,
                "method": method.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            let hint = move |text: Localized| -> super::tools::Hint { Some(Box::new(move || tool.t(text)().to_owned())) };
            let counts_field = move || {
                (!raw.get()).then(|| {
                    view! {
                        {column_choice(tool, words(tool, dl::gageAgCounts), columns, counts.into(), move |chosen| counts.set(chosen), false, hint(dl::gageAgCountsHint))}
                        {number_box(tool, dl::gageAgTrials, trials_text, required(tool, trials, trials_text), Some(dl::gageAgTrialsHint))}
                    }
                })
            };
            let answers_field = move || {
                raw.get().then(|| {
                    let accept_error = Signal::derive(move || accept_missing.get().then(|| tool.t(dl::gageAgAcceptMissing)().to_owned()));
                    let bad = Signal::derive(move || accept_error.with(Option::is_some));
                    let shown = move || accept_error.get().or_else(|| Some(tool.t(dl::gageAgAcceptHint)().to_owned()));
                    view! {
                        {labelled_group_select(tool, dl::gageAgAnswers, move || vec![part.get(), reference.get()], answers, 2, move || {
                            tool.t(dl::gageAgAnswersHint)().to_owned()
                        })}
                        {text_box(tool, words(tool, dl::gageAgAccept), accept_text, shown, bad, marked(false, bad), None)}
                    }
                })
            };
            view! {
                {labelled_group_select(tool, dl::gagePart, move || vec![reference.get(), column.get()], part, MOST_PARTS_ATTRIBUTE, move || {
                    tool.t(dl::gagePartHint)().to_owned()
                })}
                {column_choice(tool, words(tool, dl::gageAgReference), columns, reference.into(), move |chosen| reference.set(chosen), false, hint(dl::gageAgReferenceHint))}
                {radios(tool, "gage-attribute-data", dl::gageAgData, &[("summarized", dl::gageAgSummarized), ("raw", dl::gageAgRaw)], data)}
                {counts_field}
                {answers_field}
                {radios(tool, "gage-attribute-side", dl::gageAgSide, &[("lower", dl::gageAgLowerSide), ("upper", dl::gageAgUpperSide)], side)}
                {number_box(tool, dl::gageAgLimit, limit_text, required(tool, limit, limit_text), Some(dl::gageAgLimitHint))}
                {radios(tool, "gage-attribute-method", dl::gageAgMethod, &[("aiag", dl::gageAgAiag), ("regression", dl::gageAgRegression)], method)}
            }
            .into_any()
        }),
    }
}

/// Attribute agreement analysis: the ratings, the samples, the appraisers and, if known, each
/// sample's standard rating, with whether the categories are ordered and the confidence level.
pub(crate) fn agreement(tool: Tool) -> Form {
    use super::association_dialogs::{field_of, level_of};

    let rating = tool.start("rating", -1i64);
    let sample = tool.start("sample", -1i64);
    let appraiser = tool.start("appraiser", -1i64);
    let standard = tool.start("standard", -1i64);
    let ordered = tool.start("ordered", false);
    let (level_text, level) = level_of(tool);
    let counts_ok = Memo::new(move |_| {
        let sheet = &tool.worksheet().worksheet;
        group_count(sheet, rating.get()) <= MOST_CATEGORIES
            && group_count(sheet, sample.get()) <= MOST_SAMPLES
            && group_count(sheet, appraiser.get()) <= MOST_RATINGS
            && (standard.get() < 0 || group_count(sheet, standard.get()) <= MOST_CATEGORIES)
    });
    let can_submit = Signal::derive(move || {
        let (rating, sample, appraiser, standard) = (rating.get(), sample.get(), appraiser.get(), standard.get());
        rating >= 0
            && sample >= 0
            && appraiser >= 0
            && rating != sample
            && rating != appraiser
            && sample != appraiser
            && (standard < 0 || ![rating, sample, appraiser].contains(&standard))
            && level.with(|(value, _)| value.is_some())
            && counts_ok.get()
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "rating": rating.get_untracked(),
                "sample": sample.get_untracked(),
                "appraiser": appraiser.get_untracked(),
                "standard": standard.get_untracked(),
                "ordered": ordered.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if statlab_data::worksheet::used_column_count(&tool.worksheet().worksheet) == 0 {
                return empty(tool, dl::qtNoColumns);
            }
            view! {
                {labelled_group_select(tool, dl::agreeRating, move || vec![sample.get(), appraiser.get(), standard.get()], rating, MOST_CATEGORIES, move || {
                    tool.t(dl::agreeRatingHint)().to_owned()
                })}
                {labelled_group_select(tool, dl::agreeSample, move || vec![rating.get(), appraiser.get(), standard.get()], sample, MOST_SAMPLES, move || {
                    tool.t(dl::agreeSampleHint)().to_owned()
                })}
                {labelled_group_select(tool, dl::agreeAppraiser, move || vec![rating.get(), sample.get(), standard.get()], appraiser, MOST_RATINGS, move || {
                    tool.t(dl::agreeAppraiserHint)().to_owned()
                })}
                {labelled_group_select(tool, dl::agreeStandard, move || vec![rating.get(), sample.get(), appraiser.get()], standard, MOST_CATEGORIES, move || {
                    tool.t(dl::agreeStandardHint)().to_owned()
                })}
                {check(tool, dl::agreeOrdered, ordered)}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
            }
            .into_any()
        }),
    }
}

/// Create gage R&R study worksheet: the run sheet of a crossed study, written into six new columns.
pub(crate) fn worksheet(tool: Tool) -> Form {
    use statlab_core::random::{MAX_SEED, is_seed};
    use statlab_data::format::column_label;
    use statlab_data::gage_worksheet::{
        GageColumnNames, MOST_OPERATORS as MOST_OPERATORS_HERE, MOST_PARTS as MOST_PARTS_HERE, MOST_RUNS, MOST_TRIALS, RunOrder,
        add_gage_worksheet, gage_runs, operator_letters, study_size_ok,
    };
    use statlab_data::parse::parse_number;
    use statlab_data::worksheet::used_column_count;
    use statlab_report::i18n::{Lang, strings as ui};

    use super::calc_tools::{count_all, fill_all, new_seed, same};

    let regional = tool.regional;
    let parts_text = tool.start("parts", "10".to_owned());
    let operators_text = tool.start("operators", "3".to_owned());
    let trials_text = tool.start("trials", "2".to_owned());
    let names_text = tool.start("names", String::new());
    let measurement = tool.start("measurement", dl::gageWsMeasurementDefault.get(tool.lang.get_untracked()).to_owned());
    let order = tool.start("order", RunOrder::WithinOperators);
    let seed_text = RwSignal::new(new_seed().to_string());
    let whole = move |text: RwSignal<String>| {
        Memo::new(move |_| {
            text.with(|text| parse_number(trim(text), regional.decimal))
                .filter(|value| value.fract() == 0.0 && *value >= 0.0 && *value <= 1e9)
        })
    };
    let (parts, operators, trials) = (whole(parts_text), whole(operators_text), whole(trials_text));
    let size = Memo::new(move |_| {
        let (parts, operators, trials) = (parts.get()? as usize, operators.get()? as usize, trials.get()? as usize);
        study_size_ok(parts, operators, trials).then_some((parts, operators, trials))
    });
    // The operators' names: as many as there are operators, or A, B, C and on when none are given.
    let names = Memo::new(move |_| -> Option<Vec<String>> {
        let operators = operators.get()? as usize;
        let given: Vec<String> =
            names_text.with(|text| text.split(',').map(|name| trim(name).to_owned()).filter(|name| !name.is_empty()).collect());
        if given.is_empty() { Some(operator_letters(operators)) } else { (given.len() == operators).then_some(given) }
    });
    let seed = Memo::new(move |_| seed_text.with(|text| parse_number(trim(text), regional.decimal)).filter(|seed| is_seed(*seed)));
    let ready = Memo::new(move |_| Some((size.get()?, names.get()?, seed.get()? as u32)));
    let problem = Memo::new(move |_| {
        let lang = tool.lang.get();
        if size.get().is_none() {
            let vars = [
                ("parts", MOST_PARTS_HERE.to_string()),
                ("operators", MOST_OPERATORS_HERE.to_string()),
                ("trials", MOST_TRIALS.to_string()),
                ("runs", tool.count(MOST_RUNS as f64)),
            ];
            let vars: Vec<(&str, &str)> = vars.iter().map(|(name, value)| (*name, value.as_str())).collect();
            Some(translate_in(dl::gageWsSizeInvalid, lang, &vars))
        } else if names.get().is_none() {
            let count = operators.get().unwrap_or_default().to_string();
            Some(translate_in(dl::gageWsNamesCount, lang, &[("count", &count)]))
        } else if seed.get().is_none() {
            Some(translate_in(ui::randomSeedInvalid, lang, &[("max", &(MAX_SEED as u64).to_string())]))
        } else {
            None
        }
    });
    fn translate_in(text: Localized, lang: Lang, vars: &[(&str, &str)]) -> String {
        statlab_report::i18n::translate(&text, lang, vars)
    }
    Form {
        wide: false,
        can_submit: Signal::derive(move || ready.with(Option::is_some)),
        submit: Rc::new(move || {
            let Some(((parts, operators, trials), names, seed)) = ready.get_untracked() else { return };
            let runs = gage_runs(parts, operators, trials, order.get_untracked(), seed);
            let lang = tool.lang.get_untracked();
            let target = used_column_count(&tool.worksheet().worksheet);
            let measurement = trim(&measurement.get_untracked()).to_owned();
            let measurement = if measurement.is_empty() { dl::gageWsMeasurementDefault.get(lang).to_owned() } else { measurement };
            let log = fill_all(
                dl::gageWsLog,
                &[
                    ("parts", count_all(parts as f64)),
                    ("operators", count_all(operators as f64)),
                    ("trials", count_all(trials as f64)),
                    ("runs", count_all(runs.len() as f64)),
                    ("first", same(column_label(target, None))),
                    ("last", same(column_label(target + 5, None))),
                    ("seed", same(seed.to_string())),
                ],
            );
            tool.apply(
                move |worksheet| {
                    let column_names = GageColumnNames {
                        run: dl::gageWsColumnRun.get(lang),
                        standard: dl::gageWsColumnStandard.get(lang),
                        part: dl::gageWsColumnPart.get(lang),
                        operator: dl::gageWsColumnOperator.get(lang),
                        trial: dl::gageWsColumnTrial.get(lang),
                        measurement: &measurement,
                    };
                    add_gage_worksheet(worksheet, &runs, &names, &column_names)
                },
                log,
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            let number_field = move |label: Localized, text: RwSignal<String>, value: Memo<Option<f64>>, hint: Option<Localized>| {
                let bad = Signal::derive(move || value.with(Option::is_none) || size.with(Option::is_none));
                let shown = move || hint.map(|hint| tool.t(hint)().to_owned());
                text_box(tool, words(tool, label), text, shown, bad, marked(false, bad), Some("numeric"))
            };
            let names_bad = Signal::derive(move || names.with(Option::is_none));
            let seed_bad = Signal::derive(move || seed.with(Option::is_none));
            let preview = move || {
                problem.get().unwrap_or_else(|| {
                    let Some(((parts, operators, trials), names, seed)) = ready.get() else { return String::new() };
                    let runs = gage_runs(parts, operators, trials, order.get(), seed);
                    let first: Vec<String> = runs
                        .iter()
                        .take(3)
                        .map(|run| {
                            let (part, trial) = ((run.part + 1).to_string(), (run.trial + 1).to_string());
                            tool.say(dl::gageWsPreviewRun, &[("operator", &names[run.operator]), ("part", &part), ("trial", &trial)])
                        })
                        .collect();
                    let first = first.join("; ") + if runs.len() > 3 { "; …" } else { "" };
                    tool.say(dl::gageWsPreview, &[("runs", &tool.count(runs.len() as f64)), ("first", &first)])
                })
            };
            view! {
                {number_field(dl::gageWsParts, parts_text, parts, Some(dl::gageWsPartsHint))}
                {number_field(dl::gageWsOperators, operators_text, operators, None)}
                {number_field(dl::gageWsTrials, trials_text, trials, Some(dl::gageWsTrialsHint))}
                {text_box(tool, words(tool, dl::gageWsNames), names_text, move || Some(tool.t(dl::gageWsNamesHint)().to_owned()), names_bad, marked(false, names_bad), None)}
                {text_box(tool, words(tool, dl::gageWsMeasurement), measurement, || None, Signal::stored(false), marked(false, Signal::stored(false)), None)}
                {radios(tool, "gage-ws-order", dl::gageWsOrder, &[(RunOrder::WithinOperators, dl::gageWsWithin), (RunOrder::All, dl::gageWsAll), (RunOrder::Standard, dl::gageWsStandard)], order)}
                {text_box(tool, words(tool, ui::randomSeed), seed_text, move || Some(tool.t(ui::randomSeedHint)().to_owned()), seed_bad, marked(false, seed_bad), Some("numeric"))}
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
