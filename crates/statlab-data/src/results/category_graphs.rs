//! `categoryGraphsResult.ts`: the checks of the bar chart and pie chart.

use super::control_chart::{is_decimals, is_name};
use super::quality::is_combine;
use crate::json::{Js, array, every, get, is_bool, is_count, is_null, is_number, is_one_of, is_record, is_stat, is_text, number, text};

pub const BAR_SOURCES: &[&str] = &["counts", "function", "table"];
pub const BAR_STATS: &[&str] = &["sum", "mean", "median", "minimum", "maximum", "stdev", "count", "missing"];
pub const BAR_LAYOUTS: &[&str] = &["cluster", "stack"];
pub const BAR_PERCENTS: &[&str] = &["none", "total", "category"];
pub const CATEGORY_ORDERS: &[&str] = &["alphabetical", "worksheet", "increasing", "decreasing"];
pub const PIE_SOURCES: &[&str] = &["counts", "table"];
pub const PIE_LABELS: &[&str] = &["percent", "count", "both"];

fn is_texts(value: Option<&Js>) -> bool {
    every(value, is_text)
}

/// `isGrid`: a table of rows × columns.
fn is_grid(value: Option<&Js>, rows: usize, columns: usize, cell: fn(Option<&Js>) -> bool) -> bool {
    array(value).is_some_and(|r| r.len() == rows) && every(value, |row| array(row).is_some_and(|c| c.len() == columns) && every(row, cell))
}

pub fn is_bar_chart_result(value: Option<&Js>) -> bool {
    let v = |key| get(value, key);
    if !is_record(value)
        || text(v("kind")) != Some("bar-chart")
        || !is_one_of(v("bars"), BAR_SOURCES)
        || !(is_null(v("stat")) || is_one_of(v("stat"), BAR_STATS))
    {
        return false;
    }
    if !is_texts(v("yNames"))
        || !is_texts(v("categoryNames"))
        || !is_one_of(v("layout"), BAR_LAYOUTS)
        || !is_one_of(v("percent"), BAR_PERCENTS)
    {
        return false;
    }
    if !is_one_of(v("order"), CATEGORY_ORDERS) || !is_bool(v("labels")) || !is_decimals(v("decimals")) || !is_count(v("missing")) {
        return false;
    }
    if !is_texts(v("outer")) || !(is_null(v("inner")) || is_texts(v("inner"))) {
        return false;
    }
    let rows = array(v("outer")).map_or(0, <[Js]>::len);
    let columns = array(v("inner")).map_or(1, <[Js]>::len);
    is_grid(v("values"), rows, columns, is_stat)
        && (is_null(v("percents")) || is_grid(v("percents"), rows, columns, is_stat))
        && (is_null(v("n")) || is_grid(v("n"), rows, columns, is_count))
}

fn is_share(value: Option<&Js>) -> bool {
    is_number(get(value, "count")) && number(get(value, "count")).is_some_and(|c| c >= 0.0) && is_stat(get(value, "percent"))
}

fn is_pie(value: Option<&Js>) -> bool {
    is_record(value)
        && is_text(get(value, "variable"))
        && is_name(get(value, "group"))
        && is_number(get(value, "total"))
        && is_count(get(value, "missing"))
        && every(get(value, "categories"), |category| is_record(category) && is_text(get(category, "label")) && is_share(category))
        && every(get(value, "slices"), |slice| {
            is_record(slice) && is_name(get(slice, "label")) && is_share(slice) && is_count(get(slice, "combined"))
        })
}

pub fn is_pie_chart_result(value: Option<&Js>) -> bool {
    let v = |key| get(value, key);
    if !is_record(value) || text(v("kind")) != Some("pie-chart") || !is_one_of(v("pies"), PIE_SOURCES) || !is_name(v("categoryName")) {
        return false;
    }
    if !is_name(v("byName")) || !is_one_of(v("order"), CATEGORY_ORDERS) || !is_one_of(v("labels"), PIE_LABELS) {
        return false;
    }
    if !is_combine(v("combine")) {
        return false;
    }
    is_decimals(v("decimals")) && is_count(v("missingBy")) && every(v("charts"), is_pie)
}
