//! Graph › Scatterplot, Matrix plot and Bubble plot, a translation of v1's
//! `src/analyses/RelationGraphDialogs.tsx`: graphs of two or more numeric columns against each
//! other, optionally marked by the groups of another column.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::settings::MAX_MATRIX;
use statlab_report::i18n::{Localized, dialogs as dl};
use statlab_report::scripts::relation_graphs::{MAX_BUBBLE_GROUPS, MAX_GROUPS};

use super::analyses::{as_i64, group_count, group_select, hint, initial_columns, numeric_columns, words};
use super::tools::{Form, Tool, check, column_choice, column_picks, empty, radios};

/// The form, or a note when the worksheet has too few numeric columns (`NumericForm`).
fn numeric_form(tool: Tool, count: usize, need: usize, form: impl FnOnce() -> AnyView) -> AnyView {
    if count >= need {
        return form();
    }
    if count == 0 {
        return empty(tool, dl::analysisNoNumeric);
    }
    view! { <p class="tool__empty">{move || tool.say(dl::graphNeedColumns, &[("n", &need.to_string())])}</p> }.into_any()
}

/// The numeric column other than `not` to start with: the first of `preferred`, else the first
/// (`another`).
fn another(numeric: &[usize], not: &[i64], preferred: &[usize]) -> i64 {
    let free = |index: &&usize| !not.contains(&(**index as i64));
    preferred.iter().find(free).or_else(|| numeric.iter().find(free)).map_or(-1, |&index| index as i64)
}

const LINES: [(&str, Localized); 3] = [("none", dl::graphLineNone), ("linear", dl::graphLineLinear), ("connect", dl::graphLineConnect)];

/// The numeric columns but `not`.
fn numeric_but(numeric: &[usize], not: &[i64]) -> Vec<usize> {
    numeric.iter().copied().filter(|&index| !not.contains(&(index as i64))).collect()
}

/// Graph › Scatterplot: one or more Y columns, each against one X column.
pub(crate) fn scatterplot(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    // With two columns selected, the second is Y against the first, as they usually sit.
    let start = initial_columns(&numeric, tool);
    let first_x = if start.len() >= 2 { start[0] as i64 } else { another(&numeric, &[], &start) };
    let first_ys: Vec<usize> = if start.len() >= 2 {
        start[1..].to_vec()
    } else {
        let y = another(&numeric, &[first_x], &start);
        if y >= 0 { vec![y as usize] } else { Vec::new() }
    };
    let x = tool.start("x", first_x);
    let ys = tool.start("ys", first_ys);
    let group = tool.start("group", -1);
    let line = tool.start("line", "none");
    let chosen_ys = Memo::new(move |_| {
        let x = x.get();
        ys.with(|ys| ys.iter().copied().filter(|&index| index as i64 != x).collect::<Vec<usize>>())
    });
    let all = numeric.clone();
    Form {
        wide: false,
        can_submit: Signal::derive(move || {
            chosen_ys.with(|ys| !ys.is_empty()) && x.get() >= 0 && group_count(&tool.worksheet().worksheet, group.get()) <= MAX_GROUPS
        }),
        submit: Rc::new(move || {
            tool.run(json!({ "ys": chosen_ys.get_untracked(), "x": x.get_untracked(), "group": group.get_untracked(), "line": line.get_untracked() }))
        }),
        submit_label: None,
        body: Box::new(move || {
            numeric_form(tool, numeric.len(), 2, move || {
                let y_choices = {
                    let numeric = numeric.clone();
                    Signal::derive(move || numeric_but(&numeric, &[x.get()]))
                };
                view! {
                    {column_picks(
                        tool,
                        words(tool, dl::graphYVariables),
                        y_choices,
                        chosen_ys.into(),
                        move |chosen| ys.set(chosen),
                        hint(tool, dl::graphYHint),
                        Signal::stored(false),
                    )}
                    {column_choice(tool, words(tool, dl::graphXVariable), Signal::stored(all), x.into(), move |column| x.set(column), false, None)}
                    {group_select(
                        tool,
                        move || {
                            let mut exclude = as_i64(&chosen_ys.get());
                            exclude.push(x.get());
                            exclude
                        },
                        group,
                        MAX_GROUPS,
                        words(tool, dl::graphColorGroupsHint),
                    )}
                    {radios(tool, "scatter-line", dl::graphLine, &LINES, line)}
                }
                .into_any()
            })
        }),
    }
}

/// Graph › Matrix plot: every pair of 2 to 10 columns.
pub(crate) fn matrix_plot(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let start = initial_columns(&numeric, tool);
    let chosen = tool.start(
        "columns",
        if start.len() >= 2 {
            start
        } else if numeric.len() <= MAX_MATRIX {
            numeric.clone()
        } else {
            Vec::new()
        },
    );
    let group = tool.start("group", -1);
    let layout = tool.start("layout", "full");
    let lines = tool.start("line", false);
    let too_many = Signal::derive(move || chosen.with(Vec::len) > MAX_MATRIX);
    let max = MAX_MATRIX.to_string();
    Form {
        wide: false,
        can_submit: Signal::derive(move || {
            chosen.with(Vec::len) >= 2 && !too_many.get() && group_count(&tool.worksheet().worksheet, group.get()) <= MAX_GROUPS
        }),
        submit: Rc::new(move || {
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "group": group.get_untracked(),
                "layout": layout.get_untracked(),
                "line": lines.get_untracked(),
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            numeric_form(tool, numeric.len(), 2, move || {
                let matrix_hint = move || {
                    let text = if too_many.get() { dl::graphMatrixTooMany } else { dl::graphMatrixHint };
                    tool.say(text, &[("max", &max)])
                };
                view! {
                    {column_picks(
                        tool,
                        words(tool, dl::analysisVariables),
                        Signal::stored(numeric),
                        chosen.into(),
                        move |columns| chosen.set(columns),
                        Some(Box::new(matrix_hint)),
                        too_many,
                    )}
                    {group_select(tool, move || as_i64(&chosen.get()), group, MAX_GROUPS, words(tool, dl::graphColorGroupsHint))}
                    {radios(tool, "matrix-layout", dl::graphMatrixLayout, &[("full", dl::graphMatrixFull), ("lower", dl::graphMatrixLower)], layout)}
                    {check(tool, dl::graphMatrixLines, lines)}
                }
                .into_any()
            })
        }),
    }
}

/// Graph › Bubble plot: Y against X, with each bubble's area proportional to a third column.
pub(crate) fn bubble_plot(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let start = initial_columns(&numeric, tool);
    // Selected columns fill X, Y and size in that order.
    let first_x = another(&numeric, &[], &start);
    let first_y = another(&numeric, &[first_x], &start);
    let first_size = another(&numeric, &[first_x, first_y], &start);
    let (x, y, size) = (tool.start("x", first_x), tool.start("y", first_y), tool.start("size", first_size));
    let group = tool.start("group", -1);
    let label = tool.start("label", -1);
    let ready = Signal::derive(move || {
        let (x, y, size) = (x.get(), y.get(), size.get());
        x >= 0 && y >= 0 && size >= 0 && x != y && x != size && y != size
    });
    Form {
        wide: false,
        can_submit: Signal::derive(move || ready.get() && group_count(&tool.worksheet().worksheet, group.get()) <= MAX_BUBBLE_GROUPS),
        submit: Rc::new(move || {
            tool.run(json!({
                "y": y.get_untracked(),
                "x": x.get_untracked(),
                "size": size.get_untracked(),
                "group": group.get_untracked(),
                "label": label.get_untracked(),
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            numeric_form(tool, numeric.len(), 3, move || {
                let but = |a: RwSignal<i64>, b: RwSignal<i64>| {
                    let numeric = numeric.clone();
                    Signal::derive(move || numeric_but(&numeric, &[a.get(), b.get()]))
                };
                let max = MAX_BUBBLE_GROUPS.to_string();
                view! {
                    {column_choice(tool, words(tool, dl::graphYVariable), but(x, size), y.into(), move |column| y.set(column), false, None)}
                    {column_choice(tool, words(tool, dl::graphXVariable), but(y, size), x.into(), move |column| x.set(column), false, None)}
                    {column_choice(
                        tool,
                        words(tool, dl::graphBubbleSize),
                        but(x, y),
                        size.into(),
                        move |column| size.set(column),
                        false,
                        hint(tool, dl::graphBubbleSizeHint),
                    )}
                    {group_select(
                        tool,
                        move || vec![x.get(), y.get(), size.get()],
                        group,
                        MAX_BUBBLE_GROUPS,
                        move || tool.say(dl::graphBubbleGroupsHint, &[("max", &max)]),
                    )}
                    {column_choice(
                        tool,
                        words(tool, dl::graphBubbleLabel),
                        Signal::stored(tool.used_columns()),
                        label.into(),
                        move |column| label.set(column),
                        true,
                        hint(tool, dl::graphBubbleLabelHint),
                    )}
                }
                .into_any()
            })
        }),
    }
}
