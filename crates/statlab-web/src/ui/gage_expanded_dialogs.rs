//! Stat › Quality Tools › Gage study › Expanded gage R&R (P11): the parts, the operators if any, the
//! study's other factors, which are fixed, which are the process's own and which is nested in which,
//! the terms, and the crossed study's level for removing an interaction, study variation,
//! specification and historical standard deviation.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::Localized;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::gage::{MOST_OPERATORS, MOST_PARTS};
use statlab_report::scripts::gage_expanded::MOST_FACTOR_LEVELS;

use super::analyses::{group_count, hint, labelled_group_select, numeric_columns, selected, words};
use super::gage_dialogs::{number_box, number_reader, positive, required};
use super::mixed_dialogs::{above_of, nested_pairs, nested_rows, nested_settings, nested_view, ticked, ticked_view};
use super::tools::{Form, Tool, column_choice, column_picks, empty, radios};

/// The most factors besides the parts and the operators.
const MOST_OTHERS: usize = 8;

/// Stat › Quality Tools › Gage study › Expanded gage R&R.
pub(crate) fn expanded(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let first = usable.iter().copied().find(|&index| selected(tool, index)).or_else(|| usable.first().copied());
    let column = tool.start("column", first.map_or(-1, |index| index as i64));
    let part = tool.start("part", -1i64);
    let operator = tool.start("operator", -1i64);
    let others = tool.start("factors", Vec::<usize>::new());
    let fixed = tool.start("fixed", Vec::<usize>::new());
    let process = tool.start("process", Vec::<usize>::new());
    let nested = nested_rows(tool);
    let model = tool.start("model", "twoWay");
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let multiplier_text = tool.start("multiplier", "6".to_owned());
    let lower_text = tool.start("lower", String::new());
    let upper_text = tool.start("upper", String::new());
    let tolerance_text = tool.start("tolerance", String::new());
    let historical_text = tool.start("historical", String::new());
    let any = |_: f64| None;
    let alpha = number_reader(tool, alpha_text, |value| (!(0.000_001..=1.0).contains(&value)).then_some(dl::gxAlphaInvalid));
    let multiplier = number_reader(tool, multiplier_text, positive);
    let lower = number_reader(tool, lower_text, any);
    let upper = number_reader(tool, upper_text, any);
    let tolerance = number_reader(tool, tolerance_text, positive);
    let historical = number_reader(tool, historical_text, positive);

    // The study's factors in order: the parts, the operators and the others.
    let factors = Memo::new(move |_| {
        let named = [part.get(), operator.get()].into_iter().filter_map(|column| usize::try_from(column).ok());
        let mut factors: Vec<usize> = Vec::new();
        for column in named.chain(others.get()) {
            if !factors.contains(&column) {
                factors.push(column);
            }
        }
        factors
    });
    let among = move |picks: RwSignal<Vec<usize>>, offered: Memo<Vec<usize>>| {
        offered.with_untracked(|offered| {
            picks.with_untracked(|picks| picks.iter().copied().filter(|column| offered.contains(column)).collect::<Vec<_>>())
        })
    };
    let extra = Memo::new(move |_| others.get());
    let pairs = Memo::new(move |_| factors.with(|factors| nested_pairs(nested, factors)));
    let circular = Signal::derive(move || factors.with(|factors| pairs.with(|pairs| above_of(factors, pairs).is_none())));
    let lists = Memo::new(move |_| (factors.get(), Vec::new(), Vec::new()));
    let ticked = ticked(tool, model, lists, pairs, true);
    // A column taken as the readings, the parts or the operators leaves the other factors.
    Effect::new(move |_| {
        let taken = [column.get(), part.get(), operator.get()];
        if others.with_untracked(|others| others.iter().any(|&index| taken.contains(&(index as i64)))) {
            others.update(|others| others.retain(|&index| !taken.contains(&(index as i64))));
        }
    });
    let too_many = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        others.with(|others| {
            others.iter().find_map(|&column| {
                let count = group_count(worksheet, column as i64);
                (count > MOST_FACTOR_LEVELS).then(|| (worksheet.columns[column].name.clone(), count))
            })
        })
    });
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
        group_count(sheet, part.get()) <= MOST_PARTS && (operator.get() < 0 || group_count(sheet, operator.get()) <= MOST_OPERATORS)
    });
    let can_submit = Signal::derive(move || {
        let (column, part, operator) = (column.get(), part.get(), operator.get());
        column >= 0
            && part >= 0
            && part != column
            && (operator < 0 || (operator != column && operator != part))
            && counts_ok.get()
            && too_many.with(Option::is_none)
            && others.with(Vec::len) <= MOST_OTHERS
            && !circular.get()
            && (model.get() != "chosen" || ticked.terms().contains(&vec![part as usize]))
            && alpha.with(|(value, _)| value.is_some())
            && multiplier.with(|(value, _)| value.is_some())
            && [lower, upper, historical].iter().all(|field| field.with(|(_, error)| error.is_none()))
            && specs_error.with(Option::is_none)
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "part": part.get_untracked(),
                "operator": operator.get_untracked(),
                "factors": others.get_untracked(),
                "column": column.get_untracked(),
                "fixed": among(fixed, factors),
                "process": among(process, extra),
                "nested": nested_settings(&pairs.get_untracked()),
                "model": model.get_untracked(),
                "terms": if model.get_untracked() == "chosen" { untrack(|| ticked.terms()) } else { Vec::new() },
                "alpha": alpha.get_untracked().0.unwrap_or(0.05),
                "multiplier": multiplier.get_untracked().0.unwrap_or(6.0),
                "lower": lower.get_untracked().0,
                "upper": upper.get_untracked().0,
                "tolerance": tolerance.get_untracked().0,
                "historical": historical.get_untracked().0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            let offered = {
                let all = all.clone();
                Signal::derive(move || {
                    let taken = [column.get(), part.get(), operator.get()];
                    all.iter().copied().filter(|&index| !taken.contains(&(index as i64))).collect::<Vec<_>>()
                })
            };
            let crowded = Signal::derive(move || others.with(Vec::len) > MOST_OTHERS || too_many.with(Option::is_some));
            let others_hint: super::tools::Hint = Some(Box::new(move || {
                too_many.get().map_or_else(
                    || tool.t(dl::gxFactorsHint)().to_owned(),
                    |(name, count)| {
                        tool.say(
                            dl::frTooManyLevels,
                            &[("name", &name), ("count", &count.to_string()), ("max", &MOST_FACTOR_LEVELS.to_string())],
                        )
                    },
                )
            }));
            let error_of = |field: Memo<(Option<f64>, Option<String>)>| Signal::derive(move || field.with(|(_, error)| error.clone()));
            let number = move |label: Localized, text: RwSignal<String>, error: Signal<Option<String>>, hint: Option<Localized>| {
                number_box(tool, label, text, error, hint)
            };
            let some_factors = Memo::new(move |_| factors.with(|factors| !factors.is_empty()));
            let some_others = Memo::new(move |_| others.with(|others| !others.is_empty()));
            let fixed_field = move || {
                some_factors.get().then(|| {
                    column_picks(
                        tool,
                        words(tool, dl::mmFixed),
                        factors.into(),
                        fixed.into(),
                        move |picked| fixed.set(picked),
                        hint(tool, dl::gxFixedHint),
                        Signal::stored(false),
                    )
                })
            };
            let process_field = move || {
                some_others.get().then(|| {
                    column_picks(
                        tool,
                        words(tool, dl::gxProcess),
                        extra.into(),
                        process.into(),
                        move |picked| process.set(picked),
                        hint(tool, dl::gxProcessHint),
                        Signal::stored(false),
                    )
                })
            };
            view! {
                {labelled_group_select(tool, dl::gagePart, move || vec![column.get(), operator.get()], part, MOST_PARTS, move || {
                    tool.t(dl::gageRunPartHint)().to_owned()
                })}
                {labelled_group_select(tool, dl::gageOperator, move || vec![column.get(), part.get()], operator, MOST_OPERATORS, move || {
                    tool.t(dl::gageOperatorHint)().to_owned()
                })}
                {column_choice(tool, words(tool, dl::gageMeasurement), columns, column.into(), move |chosen| column.set(chosen), false, None)}
                {column_picks(tool, words(tool, dl::gxFactors), offered, others.into(), move |picked| others.set(picked), others_hint, crowded)}
                {fixed_field}
                {process_field}
                {nested_view(tool, nested, factors.into(), circular)}
                {radios(tool, "gage-model", dl::flModel, &[("main", dl::gxMain), ("twoWay", dl::gmTwoWay), ("full", dl::gmFull), ("chosen", dl::mmChosen)], model)}
                {ticked_view(tool, model, ticked, dl::gxTermsHint)}
                {number(dl::gageAlpha, alpha_text, required(tool, alpha, alpha_text), Some(dl::gxAlphaHint))}
                {number(dl::gageMultiplier, multiplier_text, required(tool, multiplier, multiplier_text), Some(dl::gageMultiplierHint))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::gageSpecs)}</legend>
                    {number(dl::gageLower, lower_text, error_of(lower), None)}
                    {number(dl::gageUpper, upper_text, error_of(upper), None)}
                    {number(dl::gageTolerance, tolerance_text, specs_error.into(), Some(dl::gageSpecsHint))}
                </fieldset>
                {number(dl::gageHistorical, historical_text, error_of(historical), Some(dl::gageHistoricalHint))}
            }
            .into_any()
        }),
    }
}
