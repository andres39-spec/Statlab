//! `graphsResult.ts`: the checks of the histogram, boxplot, individual value plot and time series plot.

use super::capability::is_bins;
use super::control_chart::{is_decimals, is_name, is_numbers};
use crate::json::{Js, every, get, is_bool, is_count, is_one_of, is_record, is_stat, is_text, text};

pub fn is_histogram_result(value: Option<&Js>) -> bool {
    if !is_record(value) || text(get(value, "kind")) != Some("histogram") || !is_bool(get(value, "fit")) {
        return false;
    }
    every(get(value, "rows"), |row| {
        is_record(row)
            && is_text(get(row, "name"))
            && is_decimals(get(row, "decimals"))
            && is_count(get(row, "n"))
            && is_count(get(row, "missing"))
            && is_stat(get(row, "mean"))
            && is_stat(get(row, "stdev"))
            && is_stat(get(row, "skewness"))
            && is_bins(get(row, "bins"))
    })
}

pub fn is_grouped_result(value: Option<&Js>) -> bool {
    if !is_record(value) || !is_one_of(get(value, "kind"), &["boxplot", "individual-value"]) {
        return false;
    }
    if !is_name(get(value, "groupName")) || !is_bool(get(value, "showMean")) {
        return false;
    }
    let boxplot = text(get(value, "kind")) == Some("boxplot");
    every(get(value, "rows"), |row| {
        is_record(row)
            && is_text(get(row, "variable"))
            && is_name(get(row, "group"))
            && is_decimals(get(row, "decimals"))
            && is_count(get(row, "n"))
            && is_count(get(row, "missing"))
            && ["mean", "stdev", "minimum", "q1", "median", "q3", "maximum", "low", "high"].iter().all(|key| is_stat(get(row, key)))
            && is_numbers(get(row, "outliers"))
            && (boxplot || is_numbers(get(row, "values")))
    })
}

pub fn is_time_series_result(value: Option<&Js>) -> bool {
    if !is_record(value) || text(get(value, "kind")) != Some("time-series") || !is_bool(get(value, "overlay")) {
        return false;
    }
    if !is_name(get(value, "stampName")) {
        return false;
    }
    let stamps = get(value, "stamps");
    if !(crate::json::is_null(stamps) || every(stamps, is_text)) {
        return false;
    }
    every(get(value, "rows"), |row| {
        is_record(row)
            && is_text(get(row, "name"))
            && is_decimals(get(row, "decimals"))
            && is_count(get(row, "n"))
            && is_count(get(row, "missing"))
            && ["mean", "stdev", "minimum", "maximum"].iter().all(|key| is_stat(get(row, key)))
            && every(get(row, "values"), is_stat)
    })
}
