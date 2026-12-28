//! `capabilityResult.ts`: the check of a capability analysis or summary.

use super::control_chart::{is_control_row, is_decimals, is_numbers, is_test};
use crate::json::{Js, array, every, get, is_bool, is_count, is_null, is_number, is_one_of, is_record, is_stat, is_text, number, text};

const WITHIN_METHODS: &[&str] = &["pooled", "rbar", "sbar", "average-mr", "median-mr", "mssd"];
pub const SUMMARY_CHARTS: &[&str] = &["xbar-r", "xbar-s", "i-mr"];
pub const INDEX_NAMES: &[&str] = &["Cp", "CPL", "CPU", "Cpk", "Pp", "PPL", "PPU", "Ppk", "Cpm"];
pub const INTERVAL_NAMES: &[&str] = &["Cp", "Cpk", "Pp", "Ppk", "Cpm"];

/// `SUMMARY_PANELS`.
fn summary_panels(chart: &str) -> &'static [&'static str] {
    match chart {
        "xbar-r" => &["xbar", "r"],
        "xbar-s" => &["xbar", "s"],
        _ => &["i", "mr"],
    }
}

/// `isBins`: histogram edges and the counts between them.
pub fn is_bins(value: Option<&Js>) -> bool {
    let (edges, counts) = (get(value, "edges"), get(value, "counts"));
    is_record(value)
        && is_numbers(edges)
        && every(counts, is_count)
        && match (array(edges), array(counts)) {
            (Some(edges), Some(counts)) => {
                if edges.is_empty() {
                    counts.is_empty()
                } else {
                    edges.len() == counts.len() + 1
                }
            }
            _ => false,
        }
}

fn stats(value: Option<&Js>, keys: &[&str]) -> bool {
    is_record(value) && keys.iter().all(|key| is_stat(get(value, key)))
}

fn is_pair(value: Option<&Js>) -> bool {
    array(value).is_some_and(|p| p.len() == 2) && every(value, is_stat)
}

fn is_intervals(value: Option<&Js>) -> bool {
    is_record(value) && INTERVAL_NAMES.iter().all(|name| is_null(get(value, name)) || is_pair(get(value, name)))
}

fn is_confidence(value: Option<&Js>) -> bool {
    is_null(value)
        || (is_record(value)
            && is_number(get(value, "level"))
            && number(get(value, "level")).is_some_and(|l| l > 0.0 && l < 1.0)
            && is_one_of(get(value, "sides"), &["two", "lower"]))
}

fn is_summary(value: Option<&Js>) -> bool {
    if !is_record(value) || !is_one_of(get(value, "chart"), SUMMARY_CHARTS) {
        return false;
    }
    if !every(get(value, "tests"), is_test) {
        return false;
    }
    if !is_control_row(get(value, "row"), summary_panels(text(get(value, "chart")).unwrap_or_default())) {
        return false;
    }
    let (normality, sorted, percent, last) = (get(value, "normality"), get(value, "sorted"), get(value, "percent"), get(value, "last"));
    if !is_record(normality) || !is_stat(get(normality, "a2")) {
        return false;
    }
    let p = get(normality, "p");
    if !(is_null(p) || (is_record(p) && is_number(get(p, "value")) && (is_null(get(p, "bound")) || text(get(p, "bound")) == Some("<")))) {
        return false;
    }
    if !is_numbers(sorted) || !is_numbers(percent) || array(sorted).map(<[Js]>::len) != array(percent).map(<[Js]>::len) {
        return false;
    }
    is_record(last) && is_count(get(last, "start")) && every(get(last, "subgroups"), is_numbers)
}

/// `isCapabilityResult`.
pub fn is_capability_result(value: Option<&Js>) -> bool {
    let v = |key| get(value, key);
    if !is_record(value) || text(v("kind")) != Some("capability") || !is_one_of(v("analysis"), &["normal", "summary"]) {
        return false;
    }
    if !is_text(v("name")) || !is_decimals(v("decimals")) {
        return false;
    }
    if !is_stat(v("lsl")) || !is_stat(v("usl")) || !is_stat(v("target")) || (is_null(v("lsl")) && is_null(v("usl"))) {
        return false;
    }
    if !is_one_of(v("method"), WITHIN_METHODS) || !is_bool(v("unbiased")) || !is_bool(v("zValues")) {
        return false;
    }
    if !stats(v("historical"), &["mean", "sigma"]) {
        return false;
    }
    if !is_number(v("tolerance")) || number(v("tolerance")).is_some_and(|t| t <= 0.0) || !is_confidence(v("confidence")) {
        return false;
    }
    if !is_count(v("n")) || !is_count(v("missing")) || !is_count(v("subgroups")) || !is_bool(v("individuals")) || !is_stat(v("mean")) {
        return false;
    }
    if !stats(v("sigma"), &["within", "overall"]) || !stats(v("dof"), &["within", "overall"]) {
        return false;
    }
    if !stats(v("indices"), INDEX_NAMES) || !(is_null(v("intervals")) || is_intervals(v("intervals"))) {
        return false;
    }
    let (z, ppm) = (v("z"), v("ppm"));
    let zs = ["bench", "lsl", "usl"];
    if !is_record(z) || !stats(get(z, "within"), &zs) || !stats(get(z, "overall"), &zs) {
        return false;
    }
    let ppms = ["below", "above", "total"];
    if !is_record(ppm)
        || !stats(get(ppm, "observed"), &ppms)
        || !stats(get(ppm, "within"), &ppms)
        || !stats(get(ppm, "overall"), &ppms)
        || !is_bins(v("bins"))
    {
        return false;
    }
    if text(v("analysis")) == Some("normal") { is_null(v("summary")) } else { is_summary(v("summary")) }
}
