//! `qualityResult.ts`: the checks of the run chart, Pareto chart, chunky-data check and
//! cause-and-effect diagram.

use super::control_chart::{is_decimals, is_name, is_rows, is_stats};
use crate::json::{Js, array, every, get, is_bool, is_count, is_null, is_number, is_one_of, is_record, is_stat, is_text, number, text};

pub const CHUNKY_VERDICTS: &[&str] = &["adequate", "borderline", "chunky", "severe"];

fn is_position(value: Option<&Js>, length: usize) -> bool {
    is_count(value) && number(value).is_some_and(|x| x < length as f64)
}

fn is_labels(value: Option<&Js>, length: usize) -> bool {
    is_null(value) || (array(value).is_some_and(|l| l.len() == length) && every(value, is_text))
}

fn is_probability(value: Option<&Js>) -> bool {
    is_null(value) || (is_number(value) && number(value).is_some_and(|p| (0.0..=1.0).contains(&p)))
}

/// `isBase`: a row's name, decimals and counts.
fn is_base(row: Option<&Js>) -> bool {
    is_text(get(row, "name")) && is_decimals(get(row, "decimals")) && is_count(get(row, "n")) && is_count(get(row, "missing"))
}

fn counts(value: Option<&Js>, keys: &[&str]) -> bool {
    keys.iter().all(|key| is_count(get(value, key)))
}

fn is_runs_about(value: Option<&Js>, length: usize) -> bool {
    is_record(value)
        && counts(value, &["runs", "above", "below", "onMedian", "longest"])
        && is_number(get(value, "expected"))
        && is_position(get(value, "first"), length)
        && is_position(get(value, "last"), length)
        && is_stat(get(value, "z"))
        && is_probability(get(value, "clustering"))
        && is_probability(get(value, "mixtures"))
}

fn is_runs_up_down(value: Option<&Js>, length: usize) -> bool {
    is_record(value)
        && counts(value, &["runs", "flat", "longest"])
        && is_number(get(value, "expected"))
        && is_position(get(value, "first"), length)
        && is_position(get(value, "last"), length)
        && is_stat(get(value, "z"))
        && is_probability(get(value, "trends"))
        && is_probability(get(value, "oscillation"))
}

fn is_run_chart_row(value: Option<&Js>) -> bool {
    if !is_record(value) || !is_base(value) || !is_bool(get(value, "grouped")) || !is_rows(get(value, "rows")) {
        return false;
    }
    let length = array(get(value, "rows")).map_or(0, <[Js]>::len);
    if !is_labels(get(value, "labels"), length) || !is_stats(get(value, "points"), length) || !is_stat(get(value, "median")) {
        return false;
    }
    let observations = get(value, "observations");
    if !(is_null(observations)
        || (array(observations).is_some_and(|o| o.len() == length) && every(observations, |group| every(group, is_stat))))
    {
        return false;
    }
    let (about, updown) = (get(value, "about"), get(value, "updown"));
    (is_null(about) || is_runs_about(about, length)) && (is_null(updown) || is_runs_up_down(updown, length))
}

pub fn is_run_chart_result(value: Option<&Js>) -> bool {
    is_record(value)
        && text(get(value, "kind")) == Some("run-chart")
        && is_one_of(get(value, "plot"), &["mean", "median"])
        && every(get(value, "rows"), is_run_chart_row)
}

fn is_pareto_bar(value: Option<&Js>) -> bool {
    is_record(value)
        && is_name(get(value, "label"))
        && is_number(get(value, "count"))
        && is_stat(get(value, "percent"))
        && is_stat(get(value, "cumulative"))
        && is_count(get(value, "combined"))
}

fn is_pareto_group(value: Option<&Js>) -> bool {
    is_record(value)
        && is_name(get(value, "name"))
        && is_number(get(value, "total"))
        && is_count(get(value, "missing"))
        && every(get(value, "bars"), is_pareto_bar)
}

/// `value === null || (isNumber(value) && value > 0 && value <= 100)`: a percent to combine below.
pub fn is_combine(value: Option<&Js>) -> bool {
    is_null(value) || (is_number(value) && number(value).is_some_and(|c| c > 0.0 && c <= 100.0))
}

pub fn is_pareto_result(value: Option<&Js>) -> bool {
    if !is_record(value) || text(get(value, "kind")) != Some("pareto") || !is_text(get(value, "defects")) {
        return false;
    }
    if !is_name(get(value, "frequencies")) || !is_name(get(value, "by")) {
        return false;
    }
    if !is_combine(get(value, "combine")) {
        return false;
    }
    is_decimals(get(value, "decimals")) && is_count(get(value, "missingBy")) && every(get(value, "groups"), is_pareto_group)
}

fn is_chunky_limits(value: Option<&Js>) -> bool {
    is_record(value)
        && is_count(get(value, "n"))
        && number(get(value, "n")).is_some_and(|n| n >= 2.0)
        && is_count(get(value, "ranges"))
        && is_count(get(value, "zeros"))
        && is_stat(get(value, "center"))
        && is_stat(get(value, "ucl"))
        && is_stat(get(value, "lcl"))
        && is_count(get(value, "values"))
        && is_one_of(get(value, "verdict"), CHUNKY_VERDICTS)
}

fn is_chunky_row(value: Option<&Js>) -> bool {
    if !is_record(value)
        || !is_base(value)
        || !is_bool(get(value, "individual"))
        || !is_bool(get(value, "given"))
        || !is_rows(get(value, "rows"))
    {
        return false;
    }
    let length = array(get(value, "rows")).map_or(0, <[Js]>::len);
    if !is_stat(get(value, "increment"))
        || !is_count(get(value, "distinct"))
        || !is_stat(get(value, "sigma"))
        || !is_labels(get(value, "labels"), length)
    {
        return false;
    }
    if !["ranges", "center", "ucl", "lcl"].iter().all(|key| is_stats(get(value, key), length)) {
        return false;
    }
    every(get(value, "limits"), is_chunky_limits)
}

pub fn is_chunky_result(value: Option<&Js>) -> bool {
    is_record(value) && text(get(value, "kind")) == Some("chunky") && every(get(value, "rows"), is_chunky_row)
}

pub fn is_cause_effect_result(value: Option<&Js>) -> bool {
    if !is_record(value)
        || text(get(value, "kind")) != Some("cause-effect")
        || !is_text(get(value, "effect"))
        || array(get(value, "branches")).is_none()
    {
        return false;
    }
    every(get(value, "branches"), |branch| is_record(branch) && is_text(get(branch, "label")) && every(get(branch, "causes"), is_text))
}
