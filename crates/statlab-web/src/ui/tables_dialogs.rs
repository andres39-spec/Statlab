//! Stat › Tables › Tally individual variables, Cross tabulation and chi-square, and Chi-square
//! goodness-of-fit test.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::tables::{MOST_CELLS, MOST_LEVELS};

use super::analyses::{group_count, hint, numeric_columns, selected, variable_name, words};
use super::remember::either;
use super::tools::{Form, Tool, check, choice, column_choice, column_list, empty, radio};

/// The columns in use, the selected ones first chosen.
fn starting(tool: Tool, used: &[usize]) -> Vec<usize> {
    let chosen: Vec<usize> = used.iter().copied().filter(|&index| selected(tool, index)).collect();
    if chosen.is_empty() { used.iter().copied().take(1).collect() } else { chosen }
}

/// Tally individual variables: each column's counts by category.
pub(crate) fn tally(tool: Tool) -> Form {
    let used = tool.used_columns();
    let chosen = tool.start("columns", starting(tool, &used));
    let percents = tool.start("percents", true);
    let cumulative = tool.start("cumulative", false);
    let can_submit = Signal::derive(move || chosen.with(|chosen| !chosen.is_empty()));
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "percents": percents.get_untracked(),
                "cumulative": cumulative.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if used.is_empty() {
                return empty(tool, dl::qtNoColumns);
            }
            view! {
                {column_list(tool, words(tool, dl::tablesVariables), used.clone(), chosen, hint(tool, dl::tablesVariablesHint), Signal::stored(false))}
                {check(tool, dl::tablesPercents, percents)}
                {check(tool, dl::tablesCumulative, cumulative)}
            }
            .into_any()
        }),
    }
}

/// Cross tabulation and chi-square: the counts of two columns' categories together, perhaps
/// weighted by a column of frequencies, with the chi-square tests of independence.
pub(crate) fn cross_tabulation(tool: Tool) -> Form {
    let used = tool.used_columns();
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let start = starting(tool, &used);
    let first = start.first().copied().or(used.first().copied());
    let second = start.get(1).copied().or_else(|| used.iter().copied().find(|&index| Some(index) != first));
    let rows = tool.start("rowVariable", first.map_or(-1, |index| index as i64));
    let columns = tool.start("columnVariable", second.map_or(-1, |index| index as i64));
    let frequencies = tool.start("frequencies", -1_i64);
    let percents = tool.start("percents", "none");
    let expected = tool.start("expected", true);
    let contributions = tool.start("contributions", false);
    let residuals = tool.start("residuals", false);
    let same = Signal::derive(move || {
        let (rows, columns, frequencies) = (rows.get(), columns.get(), frequencies.get());
        (rows >= 0 && rows == columns) || (frequencies >= 0 && (frequencies == rows || frequencies == columns))
    });
    // What keeps the table from being drawn: a variable with too many categories, or too many cells.
    let size_problem = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        let (rows, columns) = (rows.get(), columns.get());
        let (row_levels, column_levels) = (group_count(worksheet, rows), group_count(worksheet, columns));
        for (column, count) in [(rows, row_levels), (columns, column_levels)] {
            if count > MOST_LEVELS {
                let name = variable_name(tool, column);
                return Some(
                    tool.say(dl::tablesTooManyLevels, &[("name", &name), ("count", &count.to_string()), ("max", &MOST_LEVELS.to_string())]),
                );
            }
        }
        let cells = row_levels.saturating_mul(column_levels);
        (cells > MOST_CELLS).then(|| tool.say(dl::tablesTooManyCells, &[("count", &cells.to_string()), ("max", &MOST_CELLS.to_string())]))
    });
    let can_submit = Signal::derive(move || rows.get() >= 0 && columns.get() >= 0 && !same.get() && size_problem.get().is_none());
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let frequencies = frequencies.get_untracked();
            tool.run(json!({
                "rowVariable": rows.get_untracked(),
                "columnVariable": columns.get_untracked(),
                "frequencies": frequencies.max(-1),
                "percents": percents.get_untracked(),
                "expected": expected.get_untracked(),
                "contributions": contributions.get_untracked(),
                "residuals": residuals.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if used.len() < 2 {
                return empty(tool, dl::qtNoColumns);
            }
            let all = Signal::stored(used.clone());
            let weights = Signal::stored(numeric.clone());
            let rows_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || size_problem.get().unwrap_or_else(|| tool.t(dl::tablesRowsHint)().to_owned())));
            let columns_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if same.get() { dl::tablesSame } else { dl::tablesColumnsHint })().to_owned()));
            let frequencies_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if same.get() { dl::tablesSame } else { dl::tablesFrequenciesHint })().to_owned()));
            let options = || {
                vec![
                    ("none", dl::tablesPercentsNone),
                    ("row", dl::tablesPercentsRow),
                    ("column", dl::tablesPercentsColumn),
                    ("total", dl::tablesPercentsTotal),
                ]
            };
            view! {
                {column_choice(tool, words(tool, dl::tablesRows), all, rows.into(), move |chosen| rows.set(chosen), false, rows_hint)}
                {column_choice(tool, words(tool, dl::tablesColumns), all, columns.into(), move |chosen| columns.set(chosen), false, columns_hint)}
                {column_choice(tool, words(tool, dl::tablesFrequencies), weights, frequencies.into(), move |chosen| frequencies.set(chosen), true, frequencies_hint)}
                {choice(tool, dl::tablesShowPercents, options, percents.into(), move |chosen| percents.set(chosen), || None)}
                {check(tool, dl::tablesExpected, expected)}
                {check(tool, dl::tablesContributions, contributions)}
                {check(tool, dl::tablesResiduals, residuals)}
            }
            .into_any()
        }),
    }
}

/// Chi-square goodness-of-fit test: observed counts, or a column of categories, against equal
/// proportions, given ones or historical counts.
pub(crate) fn chi_square_fit(tool: Tool) -> Form {
    let used = tool.used_columns();
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let start = starting(tool, &used);
    let summarized_start = start.first().is_none_or(|index| numeric.contains(index));
    let data = tool.start_from(if summarized_start { "summarized" } else { "raw" }, |saved| {
        either(saved.get("summarized")?.as_bool()?, "summarized", "raw")
    });
    let column = tool.start("column", start.first().map_or(-1, |&index| index as i64));
    let names = tool.start("names", -1_i64);
    let test = tool.start("test", "equal");
    let proportions = tool.start("proportions", -1_i64);
    let summarized = Signal::derive(move || data.get() == "summarized");
    // The counts must be numbers; categories may be anything.
    let column_ok = {
        let numeric = numeric.clone();
        Signal::derive(move || {
            let column = column.get();
            column >= 0 && (!summarized.get() || numeric.contains(&(column as usize)))
        })
    };
    let same = Signal::derive(move || {
        let (column, names, proportions) = (column.get(), names.get(), proportions.get());
        (proportions >= 0 && proportions == column) || (summarized.get() && names >= 0 && (names == column || names == proportions))
    });
    let needs_proportions = Signal::derive(move || test.get() != "equal" && proportions.get() < 0);
    let can_submit = Signal::derive(move || column_ok.get() && !same.get() && !needs_proportions.get());
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let summarized = summarized.get_untracked();
            let names = names.get_untracked();
            let proportions = proportions.get_untracked();
            let test = test.get_untracked();
            tool.run(json!({
                "column": column.get_untracked(),
                "summarized": summarized,
                "names": if summarized { names.max(-1) } else { -1 },
                "test": test,
                "proportions": if test == "equal" { -1 } else { proportions.max(-1) },
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if used.is_empty() {
                return empty(tool, dl::qtNoColumns);
            }
            let counts = Signal::stored(numeric.clone());
            let all = Signal::stored(used.clone());
            let shown = Signal::derive(move || if summarized.get() { counts.get() } else { all.get() });
            let column_label = move || tool.t(if summarized.get() { dl::tablesObserved } else { dl::tablesCategories })().to_owned();
            let tests =
                || vec![("equal", dl::tablesTestEqual), ("specific", dl::tablesTestSpecific), ("historical", dl::tablesTestHistorical)];
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::tablesFitData)}</legend>
                    {radio(tool, "fit-data", "summarized", dl::tablesFitSummarized, data)}
                    {radio(tool, "fit-data", "raw", dl::tablesFitRaw, data)}
                </fieldset>
                {column_choice(tool, column_label, shown, column.into(), move |chosen| column.set(chosen), false, None)}
                {move || summarized.get().then(|| {
                    let names_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                        Some(Box::new(move || tool.t(if same.get() { dl::tablesSame } else { dl::tablesNamesHint })().to_owned()));
                    column_choice(tool, words(tool, dl::tablesNames), all, names.into(), move |chosen| names.set(chosen), true, names_hint)
                })}
                {choice(tool, dl::tablesTest, tests, test.into(), move |chosen| test.set(chosen), || None)}
                {move || (test.get() != "equal").then(|| {
                    let proportions_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                        let words = if same.get() {
                            dl::tablesSame
                        } else if needs_proportions.get() {
                            dl::tablesProportionsNeeded
                        } else {
                            dl::tablesProportionsHint
                        };
                        tool.t(words)().to_owned()
                    }));
                    column_choice(tool, words(tool, dl::tablesProportions), counts, proportions.into(), move |chosen| proportions.set(chosen), true, proportions_hint)
                })}
            }
            .into_any()
        }),
    }
}
