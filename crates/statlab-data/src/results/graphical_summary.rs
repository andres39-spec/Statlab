//! `graphicalSummary.ts`: the check of a graphical summary result.

use super::capability::is_bins;
use super::control_chart::{is_decimals, is_numbers};
use crate::json::{Js, every, get, is_count, is_null, is_number, is_record, is_stat, is_text, number, text};

pub const SUMMARY_STATISTICS: &[&str] = &[
    "N",
    "N*",
    "A2",
    "P",
    "Mean",
    "StDev",
    "Variance",
    "Skewness",
    "Kurtosis",
    "Minimum",
    "Q1",
    "Median",
    "Q3",
    "Maximum",
    "Mean lower",
    "Mean upper",
    "Median lower",
    "Median upper",
    "StDev lower",
    "StDev upper",
    "Whisker low",
    "Whisker high",
];

fn is_stats(value: Option<&Js>) -> bool {
    is_record(value) && SUMMARY_STATISTICS.iter().all(|s| is_stat(get(value, s))) && is_count(get(value, "N")) && is_count(get(value, "N*"))
}

pub fn is_graphical_summary_result(value: Option<&Js>) -> bool {
    let confidence = get(value, "confidence");
    if !is_record(value)
        || text(get(value, "kind")) != Some("graphical-summary")
        || !is_number(confidence)
        || !number(confidence).is_some_and(|c| c > 0.0 && c < 1.0)
    {
        return false;
    }
    every(get(value, "rows"), |row| {
        let p = get(row, "p");
        is_record(row)
            && is_text(get(row, "name"))
            && is_decimals(get(row, "decimals"))
            && is_stats(get(row, "stats"))
            && (is_null(p)
                || (is_record(p) && is_number(get(p, "value")) && (is_null(get(p, "bound")) || text(get(p, "bound")) == Some("<"))))
            && is_numbers(get(row, "outliers"))
            && is_bins(get(row, "bins"))
    })
}
