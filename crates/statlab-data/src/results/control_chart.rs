//! `controlChartResult.ts`: the check of a control chart result, and the helpers the other checks share.

use crate::json::{Js, array, every, get, is_count, is_null, is_number, is_one_of, is_record, is_stat, is_text, number, text};

pub const CONTROL_CHARTS: &[&str] = &["xbar-r", "xbar-s", "xbar", "r", "s", "i-mr", "i", "mr", "p", "np", "c", "u"];

/// `PANELS`: the panels of each chart, top to bottom.
pub fn panels(kind: &str) -> &'static [&'static str] {
    match kind {
        "xbar-r" => &["xbar", "r"],
        "xbar-s" => &["xbar", "s"],
        "xbar" => &["xbar"],
        "r" => &["r"],
        "s" => &["s"],
        "i-mr" => &["i", "mr"],
        "i" => &["i"],
        "mr" => &["mr"],
        "p" => &["p"],
        "np" => &["np"],
        "c" => &["c"],
        _ => &["u"],
    }
}

pub const SIGMA_METHODS: &[&str] = &["rbar", "sbar", "pooled"];

/// `test in TEST_K`: one of the 8 tests for special causes.
pub fn is_test(value: Option<&Js>) -> bool {
    is_count(value) && number(value).is_some_and(|test| (1.0..=8.0).contains(&test))
}

/// `isStats`: `length` numbers or nulls.
pub fn is_stats(value: Option<&Js>, length: usize) -> bool {
    array(value).is_some_and(|items| items.len() == length) && every(value, is_stat)
}

/// `isPoints`: positions, counting from 0, before `length`.
pub fn is_points(value: Option<&Js>, length: usize) -> bool {
    every(value, |point| is_count(point) && number(point).is_some_and(|p| p < length as f64))
}

/// `value === null || isText(value)`.
pub fn is_name(value: Option<&Js>) -> bool {
    is_null(value) || is_text(value)
}

/// `isCount(value) && value <= 10`.
pub fn is_decimals(value: Option<&Js>) -> bool {
    is_count(value) && number(value).is_some_and(|d| d <= 10.0)
}

/// `isRows`: the worksheet rows of each point, first and last.
pub fn is_rows(value: Option<&Js>) -> bool {
    every(value, |pair| array(pair).is_some_and(|pair| pair.len() == 2) && every(pair, is_count))
}

/// `isControlRow`: a complete chart row with these panels.
pub fn is_control_row(row: Option<&Js>, panels: &[&str]) -> bool {
    if !is_record(row)
        || !is_text(get(row, "name"))
        || !is_decimals(get(row, "decimals"))
        || !is_count(get(row, "n"))
        || !is_count(get(row, "missing"))
    {
        return false;
    }
    if !is_rows(get(row, "rows")) {
        return false;
    }
    let length = array(get(row, "rows")).map_or(0, <[Js]>::len);
    let labels = get(row, "labels");
    if !(is_null(labels) || (array(labels).is_some_and(|l| l.len() == length) && every(labels, is_text))) {
        return false;
    }
    let sizes = get(row, "sizes");
    if !(is_null(sizes) || is_stats(sizes, length)) {
        return false;
    }
    let stages = get(row, "stages");
    if array(stages).is_none_or(<[Js]>::is_empty) {
        return false;
    }
    let stages_ok = every(stages, |stage| {
        is_record(stage)
            && is_count(get(stage, "start"))
            && number(get(stage, "start")).is_some_and(|s| s <= length as f64)
            && is_name(get(stage, "name"))
            && is_stat(get(stage, "mean"))
            && is_stat(get(stage, "sigma"))
    });
    let row_panels = array(get(row, "panels"));
    if !stages_ok || row_panels.is_none_or(|p| p.len() != panels.len()) {
        return false;
    }
    row_panels.unwrap_or_default().iter().zip(panels).all(|(panel, statistic)| {
        let panel = Some(panel);
        if !is_record(panel) || text(get(panel, "statistic")) != Some(statistic) {
            return false;
        }
        if !["values", "center", "ucl", "lcl"].iter().all(|key| is_stats(get(panel, key), length)) {
            return false;
        }
        every(get(panel, "tests"), |entry| is_record(entry) && is_test(get(entry, "test")) && is_points(get(entry, "points"), length))
    })
}

pub fn is_control_chart_result(value: Option<&Js>) -> bool {
    if !is_record(value) || text(get(value, "kind")) != Some("control-chart") || !is_one_of(get(value, "chart"), CONTROL_CHARTS) {
        return false;
    }
    let kind = text(get(value, "chart")).unwrap_or_default();
    if !every(get(value, "tests"), is_test) {
        return false;
    }
    let sigma = get(value, "sigma");
    if !(is_null(sigma) || is_one_of(sigma, SIGMA_METHODS)) {
        return false;
    }
    let historical = get(value, "historical");
    if !is_record(historical) || !every(get(historical, "mean"), is_stat) || !every(get(historical, "sigma"), is_stat) {
        return false;
    }
    if !is_name(get(value, "stageName")) || array(get(value, "rows")).is_none() {
        return false;
    }
    every(get(value, "rows"), |row| is_control_row(row, panels(kind)))
}

/// `isNumber` items: `Array.isArray(value) && value.every(isNumber)`.
pub fn is_numbers(value: Option<&Js>) -> bool {
    every(value, is_number)
}
