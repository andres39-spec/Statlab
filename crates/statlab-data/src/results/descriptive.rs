//! `descriptive.ts`: the check of a descriptive statistics result.

use crate::json::{Js, every, get, is_record, is_stat, is_text, number, text};

pub const STATISTICS: &[&str] = &["N", "N*", "Mean", "SE Mean", "StDev", "Minimum", "Q1", "Median", "Q3", "Maximum"];

pub fn is_descriptive_result(value: Option<&Js>) -> bool {
    if !is_record(value) || text(get(value, "kind")) != Some("descriptive") {
        return false;
    }
    every(get(value, "rows"), |row| {
        let stats = get(row, "stats");
        is_record(row)
            && is_text(get(row, "name"))
            && number(get(row, "decimals")).is_some_and(|d| d.is_finite() && d.trunc() == d && (0.0..=10.0).contains(&d))
            && is_record(stats)
            && STATISTICS.iter().all(|statistic| is_stat(get(stats, statistic)))
    })
}
