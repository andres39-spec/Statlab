//! `spreadGraphsResult.ts`: the checks of the dotplot and interval plot.

use super::control_chart::{is_decimals, is_name, is_numbers};
use crate::json::{Js, array, every, get, is_bool, is_count, is_null, is_one_of, is_record, is_stat, is_text, number, text};

fn is_spread_row(row: Option<&Js>) -> bool {
    is_record(row)
        && is_text(get(row, "variable"))
        && is_name(get(row, "group"))
        && is_decimals(get(row, "decimals"))
        && is_count(get(row, "n"))
        && is_count(get(row, "missing"))
        && is_stat(get(row, "mean"))
        && is_stat(get(row, "stdev"))
}

pub fn is_dotplot_result(value: Option<&Js>) -> bool {
    let width = number(get(value, "width"));
    if !is_record(value)
        || text(get(value, "kind")) != Some("dotplot")
        || !is_name(get(value, "groupName"))
        || !width.is_some_and(|w| w > 0.0)
    {
        return false;
    }
    every(get(value, "rows"), |row| {
        let (centers, counts) = (get(row, "centers"), get(row, "counts"));
        is_spread_row(row)
            && is_stat(get(row, "minimum"))
            && is_stat(get(row, "median"))
            && is_stat(get(row, "maximum"))
            && is_numbers(centers)
            && array(counts).map(<[Js]>::len) == array(centers).map(<[Js]>::len)
            && every(counts, |count| is_count(count) && number(count).is_some_and(|c| c > 0.0))
    })
}

pub fn is_interval_plot_result(value: Option<&Js>) -> bool {
    let v = |key| get(value, key);
    if !is_record(value) || text(v("kind")) != Some("interval-plot") || !is_name(v("groupName")) || !is_one_of(v("bars"), &["ci", "se"]) {
        return false;
    }
    let level = v("level");
    if !(is_null(level) || number(level).is_some_and(|l| l > 0.0 && l < 100.0)) || !is_bool(v("showData")) || array(v("rows")).is_none() {
        return false;
    }
    let pooled = v("pooled");
    let pooled_ok = is_null(pooled)
        || every(pooled, |p| is_record(p) && is_text(get(p, "variable")) && is_stat(get(p, "stdev")) && is_count(get(p, "df")));
    let show_data = matches!(v("showData"), Some(Js::Bool(true)));
    pooled_ok
        && every(v("rows"), |row| {
            let df = get(row, "df");
            is_spread_row(row)
                && is_stat(get(row, "se"))
                && (is_null(df) || is_count(df))
                && is_stat(get(row, "lower"))
                && is_stat(get(row, "upper"))
                && (!show_data || is_numbers(get(row, "values")))
        })
}
