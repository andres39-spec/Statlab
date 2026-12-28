//! Stat › Dominant-Cause Tools › Tukey end-count test, B vs C test, Paired comparisons and
//! Product/process search: two groups in two columns or stacked, B against C with the better
//! direction, and characteristics or process parameters against a good/bad column.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::js::{number_to_string, trim};
use statlab_data::worksheet::{ColumnType, Value as Cell, Worksheet};
use statlab_report::i18n::dialogs as dl;

use super::analyses::{hint, initial_columns, numeric_columns, words};
use super::remember::{either, given};
use super::tools::{Form, Tool, column_choice, column_list, empty, marked, radio, text_box};

/// A column's index as the dialogs keep it, -1 for none.
fn index(column: Option<&usize>) -> i64 {
    column.map_or(-1, |&index| index as i64)
}

/// Two numeric columns to start from: the ones selected, else the first two.
fn two_columns(tool: Tool, numeric: &[usize]) -> (i64, i64) {
    let initial = initial_columns(numeric, tool);
    let chosen = if initial.len() >= 2 { initial } else { numeric.to_vec() };
    (index(chosen.first()), index(chosen.get(1)))
}

pub(crate) fn end_count(tool: Tool) -> Form {
    let sheet = &tool.worksheet().worksheet;
    let numeric = numeric_columns(sheet);
    let all_columns: Vec<usize> = (0..sheet.columns.len()).collect();
    let (start_first, start_second) = two_columns(tool, &numeric);
    let layout = tool.start_from("columns", |saved| either(given(saved, "samples"), "stacked", "columns"));
    let first = tool.start("first", start_first);
    let second = tool.start("second", start_second);
    let samples = tool.start("samples", index(numeric.first()));
    let groups = tool.start(
        "groups",
        index(
            all_columns
                .iter()
                .find(|&&i| sheet.columns[i].kind == ColumnType::Text)
                .or(all_columns.iter().find(|&&i| Some(&i) != numeric.first())),
        ),
    );
    let same = Signal::derive(move || first.get() >= 0 && first.get() == second.get());
    let stacked_same = Signal::derive(move || samples.get() >= 0 && samples.get() == groups.get());
    let can_submit = Signal::derive(move || {
        if layout.get() == "stacked" {
            samples.get() >= 0 && groups.get() >= 0 && !stacked_same.get()
        } else {
            first.get() >= 0 && second.get() >= 0 && !same.get()
        }
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let stacked = layout.get_untracked() == "stacked";
            let pick = |on: bool, column: RwSignal<i64>| if on { column.get_untracked() } else { -1 };
            tool.run(json!({
                "first": pick(!stacked, first),
                "second": pick(!stacked, second),
                "samples": pick(stacked, samples),
                "groups": pick(stacked, groups),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(numeric.clone());
            let two = move || {
                let second_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                    Some(Box::new(move || if same.get() { tool.t(dl::ecdSame)().to_owned() } else { tool.t(dl::ecdTwoHint)().to_owned() }));
                view! {
                    {column_choice(tool, words(tool, dl::ecdFirst), columns, first.into(), move |column| first.set(column), true, None)}
                    {column_choice(tool, words(tool, dl::ecdSecond), columns, second.into(), move |column| second.set(column), true, second_hint)}
                }
                .into_any()
            };
            let all = Signal::stored(all_columns.clone());
            let stacked = move || {
                let groups_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                    if stacked_same.get() { tool.t(dl::ecdSame)().to_owned() } else { tool.t(dl::ecdGroupsHint)().to_owned() }
                }));
                view! {
                    {column_choice(tool, words(tool, dl::ecdSamples), columns, samples.into(), move |column| samples.set(column), true, None)}
                    {column_choice(tool, words(tool, dl::ecdGroups), all, groups.into(), move |column| groups.set(column), true, groups_hint)}
                }
                .into_any()
            };
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::ecdData)}</legend>
                    {radio(tool, "end-count-data", "columns", dl::ecdTwoColumns, layout)}
                    {radio(tool, "end-count-data", "stacked", dl::ecdStacked, layout)}
                </fieldset>
                {move || if layout.get() == "stacked" { stacked() } else { two() }}
            }
            .into_any()
        }),
    }
}

pub(crate) fn b_vs_c(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let (start_better, start_current) = two_columns(tool, &numeric);
    let better = tool.start("better", start_better);
    let current = tool.start("current", start_current);
    let direction = tool.start("direction", "higher");
    let same = Signal::derive(move || better.get() >= 0 && better.get() == current.get());
    let can_submit = Signal::derive(move || better.get() >= 0 && current.get() >= 0 && !same.get());
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(
                json!({ "better": better.get_untracked(), "current": current.get_untracked(), "direction": direction.get_untracked() }),
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(numeric.clone());
            let current_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || if same.get() { tool.t(dl::ecdSame)().to_owned() } else { tool.t(dl::bcdHint)().to_owned() }));
            view! {
                {column_choice(tool, words(tool, dl::bcdBetter), columns, better.into(), move |column| better.set(column), true, None)}
                {column_choice(tool, words(tool, dl::bcdCurrent), columns, current.into(), move |column| current.set(column), true, current_hint)}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::bcdDirection)}</legend>
                    {radio(tool, "b-vs-c-direction", "higher", dl::bcdHigher, direction)}
                    {radio(tool, "b-vs-c-direction", "lower", dl::bcdLower, direction)}
                </fieldset>
            }
            .into_any()
        }),
    }
}

/// A column's different values as the worksheet writes them, in the order they first appear.
fn values_of(worksheet: &Worksheet, column: i64) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let Some(column) = usize::try_from(column).ok().and_then(|column| worksheet.columns.get(column)) else { return found };
    for cell in &column.values {
        let text = match cell {
            Some(Cell::Text(text)) => trim(text).to_owned(),
            Some(Cell::Number(x)) if x.is_finite() => number_to_string(*x),
            _ => continue,
        };
        if !text.is_empty() && !found.contains(&text) {
            found.push(text);
        }
        if found.len() > 50 {
            break;
        }
    }
    found
}

/// The value of a good/bad column that most likely means good: one that reads as good, pass or OK
/// in either language, else the first.
fn guess_good(worksheet: &Worksheet, column: i64) -> String {
    let values = values_of(worksheet, column);
    const GOOD: [&str; 8] = ["good", "bueno", "buena", "pass", "ok", "passed", "pasa", "conforme"];
    values.iter().find(|value| GOOD.contains(&value.to_lowercase().as_str())).or(values.first()).cloned().unwrap_or_default()
}

/// Paired comparisons (`process` false) or product/process search (`process` true).
fn search(tool: Tool, process: bool) -> Form {
    let sheet = tool.worksheet();
    let numeric = numeric_columns(&sheet.worksheet);
    let all_columns: Vec<usize> = (0..sheet.worksheet.columns.len()).collect();
    let status = tool.start("status", index(all_columns.iter().find(|&&i| sheet.worksheet.columns[i].kind == ColumnType::Text)));
    let chosen = tool.start("columns", {
        let initial = initial_columns(&numeric, tool);
        if initial.is_empty() { numeric.clone() } else { initial }
    });
    let good = tool.start("good", guess_good(&sheet.worksheet, status.get_untracked()));
    let among = Signal::derive(move || chosen.with(|chosen| usize::try_from(status.get()).is_ok_and(|s| chosen.contains(&s))));
    let good_empty = Signal::derive(move || good.with(|text| trim(text).is_empty()));
    let can_submit =
        Signal::derive(move || chosen.with(|chosen| !chosen.is_empty()) && status.get() >= 0 && !among.get() && !good_empty.get());
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({ "columns": chosen.get_untracked(), "status": status.get_untracked(), "good": trim(&good.get_untracked()) }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let (label, list_hint) = if process { (dl::psdColumns, dl::psdColumnsHint) } else { (dl::pcdColumns, dl::pcdColumnsHint) };
            let status_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(
                    move || {
                        if among.get() { tool.t(dl::pcdStatusAmong)().to_owned() } else { tool.t(dl::pcdStatusHint)().to_owned() }
                    },
                ));
            let set_status = move |column: i64| {
                status.set(column);
                good.set(guess_good(&tool.worksheet().worksheet, column));
            };
            let good_hint = move || {
                let values = values_of(&tool.worksheet().worksheet, status.get());
                Some(if good_empty.get() {
                    tool.t(dl::pcdGoodMissing)().to_owned()
                } else {
                    tool.say(dl::pcdGoodHint, &[("values", &values.join(", "))])
                })
            };
            view! {
                {column_list(tool, words(tool, label), numeric.clone(), chosen, hint(tool, list_hint), Signal::stored(false))}
                {column_choice(tool, words(tool, dl::pcdStatus), Signal::stored(all_columns.clone()), status.into(), set_status, true, status_hint)}
                {text_box(tool, words(tool, dl::pcdGood), good, good_hint, good_empty, marked(false, good_empty), None)}
            }
            .into_any()
        }),
    }
}

pub(crate) fn paired_comparisons(tool: Tool) -> Form {
    search(tool, false)
}

pub(crate) fn product_process_search(tool: Tool) -> Form {
    search(tool, true)
}
