//! Graph › Advanced plots › Heatmap and Correlogram, and Stat › Tables › Tabulated statistics (P10).

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::settings::TABULATED_STATISTICS;
use statlab_report::i18n::{Localized, dialogs as dl};
use statlab_report::scripts::{correlation_map, heatmap as map, tabulated as table};

use super::analyses::{group_count, hint, initial_columns, numeric_columns, selected, variable_name, words};
use super::association_dialogs::{field_of, level_of, read};
use super::tools::{Form, Tool, boxed, check, choice, column_choice, column_list, empty, radios};

type Hint = Option<Box<dyn Fn() -> String + Send + Sync>>;

/// The column in use, not one of `not`, to start a factor with: a selected one first, then one
/// with few categories (text, or the fewest different values), so a click on OK draws a map.
fn factor_of(tool: Tool, used: &[usize], not: &[i64]) -> i64 {
    let worksheet = tool.worksheet().worksheet.clone();
    let free = || used.iter().copied().filter(|&index| !not.contains(&(index as i64)));
    let chosen = free().find(|&index| selected(tool, index) && group_count(&worksheet, index as i64) <= map::MOST_LEVELS);
    chosen
        .or_else(|| {
            let mut best: Option<(usize, usize)> = None;
            for index in free() {
                let count = group_count(&worksheet, index as i64);
                if count >= 2 && best.is_none_or(|(_, fewest)| count < fewest) {
                    best = Some((index, count));
                }
            }
            best.map(|(index, _)| index)
        })
        .or_else(|| free().next())
        .map_or(-1, |index| index as i64)
}

/// The first of the numeric columns that is none of `not`, a selected one first; −1 if there is none.
fn value_of(tool: Tool, numeric: &[usize], not: &[i64]) -> i64 {
    let free = || numeric.iter().copied().filter(|&index| !not.contains(&(index as i64)));
    let most = free().max_by_key(|&index| group_count(&tool.worksheet().worksheet, index as i64));
    free().find(|&index| selected(tool, index)).or(most).map_or(-1, |index| index as i64)
}

/// Why a column can't be a factor: it has more categories than the map draws.
fn too_many(tool: Tool, column: i64, most: usize) -> Option<String> {
    let count = group_count(&tool.worksheet().worksheet, column);
    (column >= 0 && count > most).then(|| {
        let name = variable_name(tool, column);
        tool.say(dl::tablesTooManyLevels, &[("name", &name), ("count", &count.to_string()), ("max", &most.to_string())])
    })
}

const ORDERS: [(&str, Localized); 4] =
    [("data", dl::mapOrderData), ("natural", dl::mapOrderNatural), ("mean", dl::mapOrderMean), ("cluster", dl::mapOrderCluster)];

/// Heatmap: every pairing of two columns' categories, colored by a statistic of a third.
pub(crate) fn heatmap(tool: Tool) -> Form {
    let used = tool.used_columns();
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let first = factor_of(tool, &used, &[]);
    let second = factor_of(tool, &used, &[first]);
    let (rows, columns) = (tool.start("rowVariable", first), tool.start("columnVariable", second));
    let value = tool.start("value", value_of(tool, &numeric, &[first, second]));
    let statistic = tool.start("statistic", "mean");
    let (row_order, column_order) = (tool.start("rowOrder", "data"), tool.start("columnOrder", "data"));
    let scale = tool.start("scale", "sequential");
    let show = tool.start("show", true);
    let (center_text, low_text, high_text) =
        (tool.start("center", String::new()), tool.start("low", String::new()), tool.start("high", String::new()));
    let any = |value: f64| value.is_finite();
    let (center, low, high) = (
        read(tool, center_text, any, dl::capNumberInvalid),
        read(tool, low_text, any, dl::capNumberInvalid),
        read(tool, high_text, any, dl::capNumberInvalid),
    );
    let caps_crossed = Signal::derive(move || matches!((low.get().0, high.get().0), (Some(low), Some(high)) if low >= high));
    // The highest color's field also says when it does not lie above the lowest.
    let high_shown = Memo::new(move |_| {
        let (value, error) = high.get();
        if caps_crossed.get() { (value, Some(tool.t(dl::mapCapsOrder)().to_owned())) } else { (value, error) }
    });
    let same = Signal::derive(move || {
        let (rows, columns, value) = (rows.get(), columns.get(), value.get());
        (rows >= 0 && rows == columns) || (value >= 0 && (value == rows || value == columns))
    });
    let size_problem =
        Memo::new(move |_| too_many(tool, rows.get(), map::MOST_LEVELS).or_else(|| too_many(tool, columns.get(), map::MOST_LEVELS)));
    let diverging = Signal::derive(move || scale.get() == "diverging");
    let ready = Signal::derive(move || {
        let read = |field: Memo<super::association_dialogs::Read>| field.with(|(_, error)| error.is_none());
        rows.get() >= 0
            && columns.get() >= 0
            && !same.get()
            && size_problem.get().is_none()
            && (!diverging.get() || center.with(|(value, _)| value.is_some()))
            && read(low)
            && read(high_shown)
    });
    Form {
        wide: false,
        can_submit: ready,
        submit: Rc::new(move || {
            tool.run(json!({
                "rowVariable": rows.get_untracked(),
                "columnVariable": columns.get_untracked(),
                "value": value.get_untracked().max(-1),
                "statistic": statistic.get_untracked(),
                "rowOrder": row_order.get_untracked(),
                "columnOrder": column_order.get_untracked(),
                "scale": scale.get_untracked(),
                "center": if diverging.get_untracked() { center.get_untracked().0 } else { None },
                "low": low.get_untracked().0,
                "high": high.get_untracked().0,
                "show": show.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if used.len() < 2 {
                return empty(tool, dl::qtNoColumns);
            }
            let all = Signal::stored(used.clone());
            let numbers = Signal::stored(numeric.clone());
            let most = map::MOST_LEVELS.to_string();
            let rows_hint: Hint =
                Some(Box::new(move || size_problem.get().unwrap_or_else(|| tool.say(dl::mapRowsHint, &[("max", &most)]))));
            let columns_hint: Hint = Some(Box::new(move || tool.t(if same.get() { dl::mapSame } else { dl::mapColumnsHint })().to_owned()));
            let statistics = || {
                vec![
                    ("mean", dl::tabStatMean),
                    ("median", dl::tabStatMedian),
                    ("sum", dl::tabStatSum),
                    ("count", dl::tabStatCount),
                    ("minimum", dl::tabStatMinimum),
                    ("maximum", dl::tabStatMaximum),
                    ("stdev", dl::tabStatStdev),
                ]
            };
            view! {
                {column_choice(tool, words(tool, dl::mapRows), all, rows.into(), move |chosen| rows.set(chosen), false, rows_hint)}
                {column_choice(tool, words(tool, dl::mapColumns), all, columns.into(), move |chosen| columns.set(chosen), false, columns_hint)}
                {column_choice(
                    tool,
                    words(tool, dl::mapValue),
                    numbers,
                    value.into(),
                    move |chosen| value.set(chosen),
                    true,
                    hint(tool, dl::mapValueHint),
                )}
                {move || {
                    (value.get() >= 0)
                        .then(|| choice(tool, dl::mapStatistic, statistics, statistic.into(), move |chosen| statistic.set(chosen), || None))
                }}
                {radios(
                    tool,
                    "heatmap-scale",
                    dl::mapScale,
                    &[("sequential", dl::mapSequential), ("diverging", dl::mapDiverging)],
                    scale,
                )}
                {move || diverging.get().then(|| field_of(tool, dl::mapCenter, center_text, center, Some(dl::mapCenterHint), true))}
                {choice(tool, dl::mapRowOrder, || ORDERS.to_vec(), row_order.into(), move |chosen| row_order.set(chosen), || None)}
                {choice(tool, dl::mapColumnOrder, || ORDERS.to_vec(), column_order.into(), move |chosen| column_order.set(chosen), || None)}
                {field_of(tool, dl::mapLow, low_text, low, None, false)}
                {field_of(tool, dl::mapHigh, high_text, high_shown, Some(dl::mapCapsHint), false)}
                {check(tool, dl::mapShow, show)}
            }
            .into_any()
        }),
    }
}

/// Correlogram: the correlation of every pair of the chosen columns.
pub(crate) fn correlogram(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let start = initial_columns(&usable, tool);
    // One selected column, or none, starts with every numeric column, as far as the map goes.
    let start = if start.len() >= 2 { start } else { usable.clone() };
    let chosen = tool.start("columns", start.into_iter().take(correlation_map::MOST_COLUMNS).collect::<Vec<_>>());
    let method = tool.start("method", "pearson");
    let order = tool.start("order", "given");
    let shape = tool.start("shape", "triangle");
    let (level_text, level) = level_of(tool);
    let wrong = Signal::derive(move || chosen.with(|chosen| chosen.len() < 2 || chosen.len() > correlation_map::MOST_COLUMNS));
    let can_submit = Signal::derive(move || !wrong.get() && level.with(|(value, _)| value.is_some()));
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "method": method.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
                "order": order.get_untracked(),
                "shape": shape.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.len() < 2 {
                return view! { <p class="tool__empty">{move || tool.say(dl::graphNeedColumns, &[("n", "2")])}</p> }.into_any();
            }
            let list_hint: Hint = Some(Box::new(move || {
                let max = correlation_map::MOST_COLUMNS.to_string();
                let many = chosen.with(|chosen| chosen.len() > correlation_map::MOST_COLUMNS);
                tool.say(if many { dl::corrTooMany } else { dl::graphMatrixHint }, &[("max", &max)])
            }));
            view! {
                {column_list(tool, words(tool, dl::meansSamples), usable.clone(), chosen, list_hint, wrong)}
                {radios(tool, "correlogram-method", dl::basicMethod, &[("pearson", dl::assocPearson), ("spearman", dl::assocSpearman)], method)}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
                {radios(tool, "correlogram-order", dl::corrOrder, &[("given", dl::corrGiven), ("cluster", dl::corrCluster)], order)}
                {radios(tool, "correlogram-shape", dl::corrShape, &[("triangle", dl::corrTriangle), ("square", dl::corrSquare)], shape)}
            }
            .into_any()
        }),
    }
}

fn statistic_words(statistic: &str) -> Localized {
    match statistic {
        "count" => dl::tabStatCount,
        "missing" => dl::tabStatMissing,
        "sum" => dl::tabStatSum,
        "mean" => dl::tabStatMean,
        "stdev" => dl::tabStatStdev,
        "variance" => dl::tabStatVariance,
        "minimum" => dl::tabStatMinimum,
        "q1" => dl::tabStatQ1,
        "median" => dl::tabStatMedian,
        "q3" => dl::tabStatQ3,
        "maximum" => dl::tabStatMaximum,
        "rowPercent" => dl::tabStatRowPercent,
        "columnPercent" => dl::tabStatColumnPercent,
        _ => dl::tabStatTotalPercent,
    }
}

/// Tabulated statistics: chosen statistics of numeric columns by one to three factors.
pub(crate) fn tabulated(tool: Tool) -> Form {
    let used = tool.used_columns();
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let first = factor_of(tool, &used, &[]);
    let rows = tool.start("rowVariable", first);
    let columns = tool.start("columnVariable", -1_i64);
    let layers = tool.start("layerVariable", -1_i64);
    let start: Vec<usize> = numeric.iter().copied().filter(|&index| index as i64 != first && selected(tool, index)).collect();
    let start = if start.is_empty() {
        let value = value_of(tool, &numeric, &[first]);
        if value >= 0 { vec![value as usize] } else { Vec::new() }
    } else {
        start
    };
    let variables = tool.start("columns", start);
    let statistics: Vec<(&'static str, RwSignal<bool>)> = TABULATED_STATISTICS
        .iter()
        .map(|&name| {
            let usual = ["count", "mean", "stdev"].contains(&name);
            (name, tool.start_from(usual, |saved| Some(saved["statistics"].as_array()?.iter().any(|each| each.as_str() == Some(name)))))
        })
        .collect();
    let picked = {
        let statistics = statistics.clone();
        Signal::derive(move || statistics.iter().filter(|(_, on)| on.get()).map(|(name, _)| *name).collect::<Vec<_>>())
    };
    let same = Signal::derive(move || {
        let (rows, columns, layers) = (rows.get(), columns.get(), layers.get());
        (columns >= 0 && columns == rows) || (layers >= 0 && (layers == rows || layers == columns))
    });
    let wrong = Signal::derive(move || variables.with(|chosen| chosen.is_empty() || chosen.len() > table::MOST_VARIABLES));
    let can_submit = Signal::derive(move || rows.get() >= 0 && !same.get() && !wrong.get() && !picked.get().is_empty());
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let columns = columns.get_untracked().max(-1);
            tool.run(json!({
                "rowVariable": rows.get_untracked(),
                "columnVariable": columns,
                "layerVariable": if columns < 0 { -1 } else { layers.get_untracked().max(-1) },
                "columns": variables.get_untracked(),
                "statistics": picked.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if used.len() < 2 || numeric.is_empty() {
                return empty(tool, dl::qtNoColumns);
            }
            let all = Signal::stored(used.clone());
            let columns_hint: Hint = Some(Box::new(move || tool.t(if same.get() { dl::mapSame } else { dl::mapColumnsHint })().to_owned()));
            let list_hint: Hint = Some(Box::new(move || {
                let max = table::MOST_VARIABLES.to_string();
                let many = variables.with(|chosen| chosen.len() > table::MOST_VARIABLES);
                if many { tool.say(dl::corrTooMany, &[("max", &max)]) } else { tool.t(dl::tabVariablesHint)().to_owned() }
            }));
            let boxes = statistics.iter().map(|&(name, on)| boxed(words(tool, statistic_words(name)), on)).collect_view();
            view! {
                {column_choice(tool, words(tool, dl::mapRows), all, rows.into(), move |chosen| rows.set(chosen), false, None)}
                {column_choice(tool, words(tool, dl::tabColumnsOptional), all, columns.into(), move |chosen| columns.set(chosen), true, columns_hint)}
                {move || (columns.get() >= 0).then(|| {
                    column_choice(tool, words(tool, dl::tabLayer), all, layers.into(), move |chosen| layers.set(chosen), true, hint(tool, dl::tabLayerHint))
                })}
                {column_list(tool, words(tool, dl::tabVariables), numeric.clone(), variables, list_hint, wrong)}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::tabStatistics)}</legend>
                    {boxes}
                    {move || picked.get().is_empty().then(|| view! { <span class="field__hint" role="status">{tool.t(dl::tabNoStatistics)}</span> })}
                </fieldset>
            }
            .into_any()
        }),
    }
}
