//! The Stat and Graph dialogs (R10c), translations of v1's `src/analyses/*Dialog*.tsx`: this file
//! holds what they share (v1's `dialogColumns.ts`) and the Basic Statistics dialogs
//! (`DescriptiveDialog.tsx`, `NormalityDialog.tsx`, `GraphicalSummaryDialog.tsx`); the others are
//! `graph_dialogs.rs`, `distribution_dialogs.rs`, `relation_dialogs.rs`, `category_dialogs.rs`,
//! `control_dialogs.rs`, `quality_dialogs.rs` and `capability_dialogs.rs`.
//!
//! A dialog runs its analysis by handing the page its settings, in v1's shapes, as JSON
//! (`Tool::run`); until R10e the page builds the run from them with v1's `analysisRun`, on the
//! worksheet the dialog opened on.

use std::collections::HashSet;
use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::parse::parse_number;
use statlab_data::settings::NORMALITY_TESTS;
use statlab_data::worksheet::{ColumnType, Value, Worksheet};
use statlab_report::i18n::{Localized, dialogs as dl, strings as ui};
use statlab_report::scripts::descriptive;
use statlab_report::views::normality::test_name;

use super::tools::{Form, Tool, column_choice, column_list, column_select, empty, field, radios};

/// A label or hint in the language now.
pub(crate) fn words(tool: Tool, text: Localized) -> impl Fn() -> String + Copy + Send + Sync + 'static {
    move || tool.t(text)().to_owned()
}

/// The same, as a field's hint.
pub(crate) fn hint(tool: Tool, text: Localized) -> Option<Box<dyn Fn() -> String + Send + Sync>> {
    Some(Box::new(words(tool, text)))
}

/// The numeric columns that hold data (`numericColumns`).
pub(crate) fn numeric_columns(worksheet: &Worksheet) -> Vec<usize> {
    let columns = worksheet.columns.iter().enumerate();
    columns.filter(|(_, column)| column.kind == ColumnType::Numeric && !column.values.is_empty()).map(|(index, _)| index).collect()
}

/// Whether a column is in the selection the dialog opened with.
pub(crate) fn selected(tool: Tool, index: usize) -> bool {
    index >= tool.left && index <= tool.right
}

/// The numeric columns selected in the worksheet, or the only one there is (`initialColumns`).
pub(crate) fn initial_columns(numeric: &[usize], tool: Tool) -> Vec<usize> {
    let chosen: Vec<usize> = numeric.iter().copied().filter(|&index| selected(tool, index)).collect();
    if !chosen.is_empty() {
        chosen
    } else if numeric.len() == 1 {
        numeric.to_vec()
    } else {
        Vec::new()
    }
}

/// How many groups a column splits the data into: its different values, as a JavaScript `Set`
/// tells them apart (0 for no column) (`groupCount`).
pub(crate) fn group_count(worksheet: &Worksheet, column: i64) -> usize {
    let Some(column) = usize::try_from(column).ok().and_then(|column| worksheet.columns.get(column)) else {
        return 0;
    };
    let mut seen: HashSet<Result<u64, &str>> = HashSet::new();
    for value in column.values.iter().flatten() {
        seen.insert(match value {
            // SameValueZero: -0 is 0, and every NaN is one value.
            Value::Number(n) if n.is_nan() => Ok(f64::NAN.to_bits()),
            Value::Number(n) => Ok((n + 0.0).to_bits()),
            Value::Text(text) => Err(text.as_str()),
        });
    }
    seen.len()
}

/// `variableName`: a column's name, or C3 when it has none.
pub(crate) fn variable_name(tool: Tool, column: i64) -> String {
    descriptive::variable_name(&tool.worksheet().worksheet, column.max(0) as usize)
}

/// The columns in use other than `not` (`usedColumns(worksheet).filter(…)`).
pub(crate) fn other_columns(tool: Tool, not: &[i64]) -> Vec<usize> {
    tool.used_columns().into_iter().filter(|&index| !not.contains(&(index as i64))).collect()
}

/// A number typed in the dialog's regional settings (`parseNumber`).
pub(crate) fn number(tool: Tool, text: &str) -> Option<f64> {
    parse_number(text, tool.regional.decimal)
}

/// A whole number from `min` up, or none (`wholeNumber`): `Number(text.trim())`, so 1e3 and 0x10
/// count, as in v1.
pub(crate) fn whole_number(text: &str, min: f64) -> Option<f64> {
    let trimmed = statlab_data::js::trim(text);
    let value = statlab_data::js::number(trimmed);
    (!trimmed.is_empty() && value.is_finite() && value.fract() == 0.0 && value >= min).then_some(value)
}

/// Stat › Basic Statistics › Descriptive statistics: pick numeric columns, get the conventional
/// default statistics.
pub(crate) fn descriptive(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&numeric, tool));
    Form {
        wide: false,
        can_submit: Signal::derive(move || chosen.with(|chosen| !chosen.is_empty())),
        submit: Rc::new(move || tool.run(json!({ "columns": chosen.get_untracked() }))),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            column_list(tool, words(tool, dl::analysisVariables), numeric, chosen, None, Signal::stored(false))
        }),
    }
}

/// Stat › Basic Statistics › Normality test: one numeric column and the test to run.
pub(crate) fn normality(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let first = numeric.iter().copied().find(|&index| selected(tool, index)).or(numeric.first().copied());
    let column = tool.start("column", first.map_or(-1, |index| index as i64));
    let test = tool.start("test", "ad");
    Form {
        wide: false,
        can_submit: Signal::derive(move || column.get() >= 0),
        submit: Rc::new(move || tool.run(json!({ "column": column.get_untracked(), "test": test.get_untracked() }))),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let tests: Vec<(&'static str, Localized)> = NORMALITY_TESTS.iter().map(|&each| (each, test_name(each))).collect();
            view! {
                {column_select(tool, words(tool, ui::normalityVariable), numeric, column, false, None)}
                {radios(tool, "normality-test", dl::normalityTest, &tests, test)}
            }
            .into_any()
        }),
    }
}

/// The graphical summary's confidence levels (`CONFIDENCE_LEVELS`).
const CONFIDENCE_LEVELS: [f64; 3] = [0.9, 0.95, 0.99];

/// Stat › Basic Statistics › Graphical summary: numeric columns and the confidence level of the
/// intervals.
pub(crate) fn graphical_summary(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&numeric, tool));
    let confidence = tool.start("confidence", 0.95);
    // 95% where the region writes 0.5, 95 % where it writes 0,5.
    let comma = tool.regional.decimal == statlab_data::regional::Decimal::Comma;
    let percent = move |level: f64| format!("{}{}", (level * 100.0).round(), if comma { " %" } else { "%" });
    Form {
        wide: false,
        can_submit: Signal::derive(move || chosen.with(|chosen| !chosen.is_empty())),
        submit: Rc::new(move || tool.run(json!({ "columns": chosen.get_untracked(), "confidence": confidence.get_untracked() }))),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let level = field(tool, words(tool, dl::confidenceLevel), None, "", move |id, _| {
                let options = CONFIDENCE_LEVELS
                    .iter()
                    .map(|&level| {
                        let value = statlab_data::js::number_to_string(level);
                        view! { <option value=value prop:selected=move || confidence.get() == level>{percent(level)}</option> }
                    })
                    .collect_view();
                view! {
                    <select id=id on:change=move |event| confidence.set(event_target_value(&event).parse().unwrap_or(0.95))>
                        {options}
                    </select>
                }
                .into_any()
            });
            view! {
                {column_list(tool, words(tool, dl::analysisVariables), numeric, chosen, None, Signal::stored(false))}
                {level}
            }
            .into_any()
        }),
    }
}

/// The group column, with its limit on the number of groups (`GroupSelect`, and v1's
/// `GroupPicker`): the columns in use but `exclude`, and `usual` as the hint until the column has
/// more than `max` groups.
pub(crate) fn group_select(
    tool: Tool,
    exclude: impl Fn() -> Vec<i64> + Send + Sync + 'static,
    value: RwSignal<i64>,
    max: usize,
    usual: impl Fn() -> String + Send + Sync + 'static,
) -> AnyView {
    labelled_group_select(tool, dl::graphGroups, exclude, value, max, usual)
}

/// `group_select` under another label, such as ANOVA's factor.
pub(crate) fn labelled_group_select(
    tool: Tool,
    label: Localized,
    exclude: impl Fn() -> Vec<i64> + Send + Sync + 'static,
    value: RwSignal<i64>,
    max: usize,
    usual: impl Fn() -> String + Send + Sync + 'static,
) -> AnyView {
    let groups = Memo::new(move |_| group_count(&tool.worksheet().worksheet, value.get()));
    let hint = move || {
        let count = groups.get();
        if count > max {
            let name = variable_name(tool, value.get());
            tool.say(dl::graphTooManyGroups, &[("name", &name), ("count", &count.to_string()), ("max", &max.to_string())])
        } else {
            usual()
        }
    };
    let columns = Signal::derive(move || other_columns(tool, &exclude()));
    column_choice(tool, words(tool, label), columns, value.into(), move |column| value.set(column), true, Some(Box::new(hint)))
}

/// The chosen columns as `exclude` takes them.
pub(crate) fn as_i64(columns: &[usize]) -> Vec<i64> {
    columns.iter().map(|&index| index as i64).collect()
}
