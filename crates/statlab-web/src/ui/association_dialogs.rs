//! Stat › Basic Statistics › Correlation, Covariance, Outlier test and Goodness-of-fit test for
//! Poisson.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::js::trim;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{hint, initial_columns, number, numeric_columns, words};
use super::tools::{Form, Tool, choice, column_choice, column_list, empty, marked, radio, text_box};

/// A number field's value: none when empty; or the reason it cannot be used.
pub(crate) type Read = (Option<f64>, Option<String>);

/// A number field: empty is none; anything else must read as a number that `check` accepts.
pub(crate) fn read(tool: Tool, text: RwSignal<String>, check: fn(f64) -> bool, problem: Localized) -> Memo<Read> {
    Memo::new(move |_| -> Read {
        text.with(|text| {
            if trim(text).is_empty() {
                return (None, None);
            }
            let lang = tool.lang.get();
            match number(tool, text) {
                None => (None, Some(dl::capNumberInvalid.get(lang).to_owned())),
                Some(value) if check(value) => (Some(value), None),
                Some(_) => (None, Some(problem.get(lang).to_owned())),
            }
        })
    })
}

/// A text box for a number, showing its problem, or its hint, under it.
pub(crate) fn field_of(
    tool: Tool,
    label: Localized,
    text: RwSignal<String>,
    field: Memo<Read>,
    note: Option<Localized>,
    required: bool,
) -> AnyView {
    let missing = move || required && text.with(|text| trim(text).is_empty());
    let error = Signal::derive(move || {
        field.with(|(_, error)| error.clone()).or_else(|| {
            if missing() { Some(tool.t(dl::capNumberInvalid)().to_owned()) } else { note.map(|note| tool.t(note)().to_owned()) }
        })
    });
    let bad = Signal::derive(move || field.with(|(_, error)| error.is_some()) || missing());
    text_box(tool, words(tool, label), text, move || error.get(), bad, marked(false, bad), Some("decimal"))
}

/// The confidence level, in percent: its text and its value.
pub(crate) fn level_of(tool: Tool) -> (RwSignal<String>, Memo<Read>) {
    let text = tool.start_level("level");
    (text, read(tool, text, |value| (1.0..=99.99).contains(&value), dl::meansLevelInvalid))
}

/// Correlation and Covariance: columns, every pair of them.
fn pairs(tool: Tool, correlation: bool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&usable, tool));
    let method = tool.start("method", "pearson");
    let least = if correlation { 2 } else { 1 };
    let too_few = Signal::derive(move || chosen.with(|chosen| !chosen.is_empty() && chosen.len() < least));
    let (level_text, level) = level_of(tool);
    let can_submit =
        Signal::derive(move || chosen.with(|chosen| chosen.len() >= least) && (!correlation || level.with(|(value, _)| value.is_some())));
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let columns = chosen.get_untracked();
            if correlation {
                let level = level.get_untracked().0.unwrap_or(95.0);
                tool.run(json!({ "columns": columns, "method": method.get_untracked(), "level": level / 100.0 }));
            } else {
                tool.run(json!({ "columns": columns }));
            }
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let note = if correlation { dl::assocColumnsHint } else { dl::assocCovarianceHint };
            let list_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if too_few.get() { dl::assocTwoColumns } else { note })().to_owned()));
            let list = column_list(tool, words(tool, dl::meansSamples), usable.clone(), chosen, list_hint, too_few);
            let methods = correlation.then(|| {
                view! {
                    <fieldset class="field field--radios">
                        <legend class="field__label">{tool.t(dl::basicMethod)}</legend>
                        {radio(tool, "correlation-method", "pearson", dl::assocPearson, method)}
                        {radio(tool, "correlation-method", "spearman", dl::assocSpearman, method)}
                    </fieldset>
                }
            });
            let level_field = correlation.then(|| field_of(tool, dl::meansLevelField, level_text, level, None, true));
            view! { {list} {methods} {level_field} }.into_any()
        }),
    }
}

pub(crate) fn correlation(tool: Tool) -> Form {
    pairs(tool, true)
}

pub(crate) fn covariance(tool: Tool) -> Form {
    pairs(tool, false)
}

/// The outlier test: Grubbs' or Dixon's test of each column's smallest, largest or most extreme
/// value.
pub(crate) fn outlier(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&usable, tool));
    let method = tool.start("method", "grubbs");
    let alternative = tool.start("alternative", "either");
    let (level_text, level) = level_of(tool);
    let can_submit = Signal::derive(move || chosen.with(|chosen| !chosen.is_empty()) && level.with(|(value, _)| value.is_some()));
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "method": method.get_untracked(),
                "alternative": alternative.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let sides = || vec![("either", dl::outlierEither), ("smallest", dl::outlierSmallest), ("largest", dl::outlierLargest)];
            let methods = || {
                vec![
                    ("grubbs", dl::outlierGrubbs),
                    ("r10", dl::outlierR10),
                    ("r11", dl::outlierR11),
                    ("r12", dl::outlierR12),
                    ("r20", dl::outlierR20),
                    ("r21", dl::outlierR21),
                    ("r22", dl::outlierR22),
                ]
            };
            let method_hint = move || Some(tool.t(dl::outlierMethodHint)().to_owned());
            view! {
                {column_list(tool, words(tool, dl::meansSamples), usable.clone(), chosen, hint(tool, dl::outlierColumnsHint), Signal::stored(false))}
                {choice(tool, dl::outlierMethod, methods, method.into(), move |value| method.set(value), method_hint)}
                {choice(tool, dl::outlierSide, sides, alternative.into(), move |side| alternative.set(side), || None)}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
            }
            .into_any()
        }),
    }
}

/// The goodness-of-fit test for Poisson: a column of counts, perhaps with their frequencies, against
/// a Poisson distribution with the data's mean or a historical one.
pub(crate) fn poisson_fit(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let initial = initial_columns(&usable, tool);
    let column = tool.start("column", initial.first().map_or(-1, |&index| index as i64));
    let frequencies = tool.start("frequencies", initial.get(1).map_or(-1, |&index| index as i64));
    let historical_text = tool.start("historical", String::new());
    let historical = read(tool, historical_text, |value| value > 0.0 && value.is_finite(), dl::basicPositiveInvalid);
    let same = Signal::derive(move || column.get() >= 0 && column.get() == frequencies.get());
    let can_submit = Signal::derive(move || column.get() >= 0 && !same.get() && historical.with(|(_, error)| error.is_none()));
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let frequencies = frequencies.get_untracked();
            tool.run(json!({
                "column": column.get_untracked(),
                "frequencies": if frequencies < 0 { -1 } else { frequencies },
                "historical": historical.get_untracked().0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            let frequencies_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if same.get() { dl::poissonSameColumns } else { dl::poissonFrequenciesHint })().to_owned()));
            view! {
                {column_choice(tool, words(tool, dl::poissonCounts), columns, column.into(), move |chosen| column.set(chosen), true, hint(tool, dl::poissonCountsHint))}
                {column_choice(tool, words(tool, dl::poissonFrequencies), columns, frequencies.into(), move |chosen| frequencies.set(chosen), true, frequencies_hint)}
                {field_of(tool, dl::poissonHistorical, historical_text, historical, Some(dl::poissonHistoricalHint), false)}
            }
            .into_any()
        }),
    }
}
