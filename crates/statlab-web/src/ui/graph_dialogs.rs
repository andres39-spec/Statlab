//! The Graph menu's dialogs, a translation of v1's `src/analyses/GraphDialogs.tsx`: Histogram,
//! Boxplot, Individual value plot, Time series plot, Dotplot and Interval plot.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::worksheet::ColumnType;
use statlab_report::i18n::{dialogs as dl, strings as ui};
use statlab_report::scripts::graphs::MAX_BOXES;
use statlab_report::scripts::spread_graphs::MAX_ROWS;

use super::analyses::{as_i64, group_count, group_select, hint, initial_columns, number, numeric_columns, other_columns, words};
use super::tools::{Form, Tool, check, column_choice, column_list, empty, marked, radio, text_box};

/// Graph › Histogram: numeric columns, one histogram each, with or without a normal curve.
pub(crate) fn histogram(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&numeric, tool));
    let fit = tool.start("fit", false);
    Form {
        wide: false,
        can_submit: Signal::derive(move || chosen.with(|chosen| !chosen.is_empty())),
        submit: Rc::new(move || tool.run(json!({ "columns": chosen.get_untracked(), "fit": fit.get_untracked() }))),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            view! {
                {column_list(tool, words(tool, dl::analysisVariables), numeric, chosen, None, Signal::stored(false))}
                {check(tool, dl::graphFitNormal, fit)}
            }
            .into_any()
        }),
    }
}

/// Graph › Boxplot and Graph › Individual value plot: numeric columns, optionally split by a group
/// column (`GroupedGraphDialog`).
fn grouped_graph(tool: Tool) -> Form {
    let worksheet = &tool.worksheet().worksheet;
    let numeric = numeric_columns(worksheet);
    let chosen = tool.start("columns", initial_columns(&numeric, tool));
    let group = tool.start("group", -1);
    let show_mean = tool.start("showMean", false);
    let too_many = Memo::new(move |_| group_count(&tool.worksheet().worksheet, group.get()) > MAX_BOXES);
    Form {
        wide: false,
        can_submit: Signal::derive(move || chosen.with(|chosen| !chosen.is_empty()) && !too_many.get()),
        submit: Rc::new(move || {
            tool.run(json!({ "columns": chosen.get_untracked(), "group": group.get_untracked(), "showMean": show_mean.get_untracked() }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            view! {
                {column_list(tool, words(tool, dl::analysisVariables), numeric, chosen, None, Signal::stored(false))}
                {group_select(tool, move || as_i64(&chosen.get()), group, MAX_BOXES, words(tool, dl::graphGroupsHint))}
                {check(tool, dl::graphShowMean, show_mean)}
            }
            .into_any()
        }),
    }
}

pub(crate) fn boxplot(tool: Tool) -> Form {
    grouped_graph(tool)
}

pub(crate) fn individual_value(tool: Tool) -> Form {
    grouped_graph(tool)
}

/// Graph › Time series plot: numeric series in worksheet order, an optional stamp column, one graph
/// or one each.
pub(crate) fn time_series(tool: Tool) -> Form {
    let worksheet = &tool.worksheet().worksheet;
    let numeric = numeric_columns(worksheet);
    let chosen = tool.start("columns", initial_columns(&numeric, tool));
    // A date column is the usual time stamp; start with the first one.
    let dates = worksheet.columns.iter().position(|column| column.kind == ColumnType::Date && !column.values.is_empty());
    let stamp = tool.start("stamp", dates.map_or(-1, |index| index as i64));
    let overlay = tool.start("overlay", false);
    Form {
        wide: false,
        can_submit: Signal::derive(move || chosen.with(|chosen| !chosen.is_empty())),
        submit: Rc::new(move || {
            tool.run(json!({ "columns": chosen.get_untracked(), "stamp": stamp.get_untracked(), "overlay": overlay.get_untracked() }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let stamps = Signal::derive(move || other_columns(tool, &as_i64(&chosen.get())));
            let several = Memo::new(move |_| chosen.with(Vec::len) > 1);
            view! {
                {column_list(tool, words(tool, ui::graphSeries), numeric, chosen, None, Signal::stored(false))}
                {column_choice(
                    tool,
                    words(tool, dl::graphStamp),
                    stamps,
                    stamp.into(),
                    move |column| stamp.set(column),
                    true,
                    hint(tool, dl::graphStampHint),
                )}
                {move || several.get().then(|| check(tool, dl::graphOverlay, overlay))}
            }
            .into_any()
        }),
    }
}

/// Graph › Dotplot: numeric columns as stacks of dots, optionally split by a group column.
pub(crate) fn dotplot(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&numeric, tool));
    let group = tool.start("group", -1);
    Form {
        wide: false,
        can_submit: Signal::derive(move || {
            chosen.with(|chosen| !chosen.is_empty()) && group_count(&tool.worksheet().worksheet, group.get()) <= MAX_ROWS
        }),
        submit: Rc::new(move || tool.run(json!({ "columns": chosen.get_untracked(), "group": group.get_untracked() }))),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            view! {
                {column_list(tool, words(tool, dl::analysisVariables), numeric, chosen, None, Signal::stored(false))}
                {group_select(tool, move || as_i64(&chosen.get()), group, MAX_ROWS, words(tool, dl::graphGroupsHint))}
            }
            .into_any()
        }),
    }
}

/// Graph › Interval plot: each mean with a confidence interval or ±1 standard error, optionally by
/// group.
pub(crate) fn interval_plot(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&numeric, tool));
    let group = tool.start("group", -1);
    let bars = tool.start("bars", "ci");
    let level_text = tool.start_level("level");
    let pooled = tool.start("pooled", false);
    let show_data = tool.start("showData", false);
    let pooled_hint = format!("{}-hint", tool.field_id());
    let level = Memo::new(move |_| level_text.with(|text| number(tool, text)));
    let level_ok = Signal::derive(move || bars.get() == "se" || level.get().is_some_and(|level| (50.0..=99.9).contains(&level)));
    Form {
        wide: false,
        can_submit: Signal::derive(move || {
            chosen.with(|chosen| !chosen.is_empty()) && level_ok.get() && group_count(&tool.worksheet().worksheet, group.get()) <= MAX_ROWS
        }),
        submit: Rc::new(move || {
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "group": group.get_untracked(),
                "bars": bars.get_untracked(),
                // With standard-error bars the level is hidden and unchecked: send the default, which
                // the recipe rules accept, rather than whatever the hidden field holds (M4 review).
                "level": if bars.get_untracked() == "se" { 95.0 } else { level.get_untracked().unwrap_or(95.0) },
                "pooled": pooled.get_untracked(),
                "showData": show_data.get_untracked(),
            }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let level_field = move || {
                (bars.get() == "ci").then(|| {
                    text_box(
                        tool,
                        words(tool, dl::capLevel),
                        level_text,
                        move || (!level_ok.get()).then(|| tool.t(dl::capLevelInvalid)().to_owned()),
                        Signal::derive(move || !level_ok.get()),
                        marked(true, Signal::derive(move || !level_ok.get())),
                        Some("decimal"),
                    )
                })
            };
            let pooled_box = move || {
                let pooled_hint = pooled_hint.clone();
                (group.get() >= 0).then(|| {
                    view! {
                        <label class="field field--check field--check-hint">
                            <input
                                type="checkbox"
                                prop:checked=move || pooled.get()
                                on:change=move |event| pooled.set(event_target_checked(&event))
                                aria-describedby=pooled_hint.clone()
                            />
                            <span>
                                {tool.t(dl::graphPooled)} <span id=pooled_hint class="field__hint">
                                    {tool.t(dl::graphPooledHint)}
                                </span>
                            </span>
                        </label>
                    }
                })
            };
            view! {
                {column_list(tool, words(tool, dl::analysisVariables), numeric, chosen, None, Signal::stored(false))}
                {group_select(tool, move || as_i64(&chosen.get()), group, MAX_ROWS, words(tool, dl::graphGroupsHint))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::graphBars)}</legend>
                    {radio(tool, "ip-bars", "ci", dl::graphBarsCi, bars)}
                    {level_field}
                    {radio(tool, "ip-bars", "se", dl::graphBarsSe, bars)}
                </fieldset>
                {pooled_box}
                {check(tool, dl::graphShowData, show_data)}
            }
            .into_any()
        }),
    }
}
