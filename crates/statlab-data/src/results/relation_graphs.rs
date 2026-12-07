//! `relationGraphsResult.ts`: the checks of the scatterplot, matrix plot and bubble plot.

use super::control_chart::{is_decimals, is_name, is_numbers};
use crate::json::{Js, array, every, get, is_bool, is_count, is_null, is_one_of, is_record, is_stat, is_text, number, text};

fn is_names(value: Option<&Js>) -> bool {
    every(value, is_text)
}

pub fn is_line_fit(value: Option<&Js>) -> bool {
    is_record(value) && ["r", "intercept", "slope", "s", "rsq"].iter().all(|key| is_stat(get(value, key)))
}

fn is_variable(value: Option<&Js>) -> bool {
    is_record(value) && is_text(get(value, "name")) && is_decimals(get(value, "decimals"))
}

fn len(value: Option<&Js>) -> Option<usize> {
    array(value).map(<[Js]>::len)
}

pub fn is_scatterplot_result(value: Option<&Js>) -> bool {
    if !is_record(value)
        || text(get(value, "kind")) != Some("scatterplot")
        || !is_name(get(value, "groupName"))
        || !is_one_of(get(value, "line"), &["none", "linear", "connect"])
    {
        return false;
    }
    every(get(value, "pairs"), |pair| {
        is_record(pair)
            && is_variable(get(pair, "y"))
            && is_variable(get(pair, "x"))
            && is_count(get(pair, "missing"))
            && every(get(pair, "groups"), |group| {
                is_record(group)
                    && is_name(get(group, "group"))
                    && is_numbers(get(group, "x"))
                    && is_numbers(get(group, "y"))
                    && len(get(group, "x")) == len(get(group, "y"))
                    && is_line_fit(get(group, "fit"))
            })
    })
}

/// `isSquare`: k × k cells.
fn is_square(value: Option<&Js>, k: usize, cell: impl Fn(Option<&Js>) -> bool) -> bool {
    len(value) == Some(k) && every(value, |row| len(row) == Some(k) && every(row, &cell))
}

pub fn is_matrix_plot_result(value: Option<&Js>) -> bool {
    let v = |key| get(value, key);
    if !is_record(value) || text(v("kind")) != Some("matrix-plot") || !is_one_of(v("layout"), &["full", "lower"]) || !is_bool(v("line")) {
        return false;
    }
    if !is_name(v("groupName")) || !is_names(v("groupNames")) || len(v("variables")).is_none() {
        return false;
    }
    let variables = array(v("variables")).unwrap_or_default();
    let k = variables.len();
    // `value.variables[0]?.values?.length ?? 0`: anything but an array of values fails below.
    let rows = variables.first().and_then(|first| len(first.get("values"))).unwrap_or(0);
    let group_count = len(v("groupNames")).unwrap_or(0);
    if !variables.iter().all(|variable| {
        let values = variable.get("values");
        is_variable(Some(variable)) && len(values) == Some(rows) && every(values, is_stat)
    }) {
        return false;
    }
    let groups = v("groups");
    if !(is_null(groups)
        || (len(groups) == Some(rows) && every(groups, |g| is_count(g) && number(g).is_some_and(|g| g < group_count as f64))))
    {
        return false;
    }
    if !is_square(v("r"), k, is_stat) || !is_square(v("n"), k, is_count) {
        return false;
    }
    let is_fits = |cell: Option<&Js>| is_null(cell) || every(cell, is_line_fit);
    is_null(v("fits")) || is_square(v("fits"), k, is_fits)
}

fn is_stats(value: Option<&Js>) -> bool {
    is_variable(value) && ["mean", "stdev", "minimum", "maximum"].iter().all(|key| is_stat(get(value, key)))
}

pub fn is_bubble_plot_result(value: Option<&Js>) -> bool {
    let v = |key| get(value, key);
    if !is_record(value) || text(v("kind")) != Some("bubble-plot") || !is_stats(v("y")) || !is_stats(v("x")) || !is_stats(v("size")) {
        return false;
    }
    if !is_name(v("groupName"))
        || !is_names(v("groupNames"))
        || !is_name(v("labelName"))
        || !is_count(v("missing"))
        || !is_count(v("negative"))
        || !is_stat(v("r"))
    {
        return false;
    }
    let groups = len(v("groupNames")).unwrap_or(0);
    every(v("points"), |point| {
        let group = get(point, "group");
        is_record(point)
            && ["x", "y", "size"].iter().all(|key| crate::json::is_number(get(point, key)))
            && number(get(point, "size")).is_some_and(|s| s >= 0.0)
            && (is_null(group) || (is_count(group) && number(group).is_some_and(|g| g < groups as f64)))
            && is_name(get(point, "label"))
    })
}
