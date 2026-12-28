//! The check of a test of means' result (1-sample Z, 1-sample t, 2-sample t, Paired t): the
//! samples' statistics (`rows`, a row named null being the paired differences) and each estimate
//! with its interval and test (`estimates`).

use super::control_chart::is_decimals;
use crate::json::{Js, array, every, get, is_bool, is_count, is_null, is_number, is_one_of, is_record, is_stat, is_text, text};

pub const MEANS_TESTS: &[&str] = &["one-z", "one-t", "two-t", "paired-t"];
pub const ALTERNATIVES: &[&str] = &["not-equal", "less", "greater"];

fn is_name(value: Option<&Js>) -> bool {
    is_text(value) || is_null(value)
}

fn is_row(row: Option<&Js>) -> bool {
    let v = |key| get(row, key);
    is_record(row)
        && is_name(v("name"))
        && is_count(v("n"))
        && (is_count(v("missing")) || is_null(v("missing")))
        && is_stat(v("mean"))
        && is_stat(v("stdev"))
        && is_stat(v("se"))
}

fn is_estimate(estimate: Option<&Js>) -> bool {
    let v = |key| get(estimate, key);
    is_record(estimate)
        && is_name(v("name"))
        && ["estimate", "se", "lower", "upper", "statistic", "df", "p"].iter().all(|key| is_stat(v(key)))
}

/// Whether a value read from a project file is a complete result of a test of means.
pub fn is_means_test_result(value: Option<&Js>) -> bool {
    if !is_record(value) || text(get(value, "kind")) != Some("means-test") {
        return false;
    }
    let v = |key| get(value, key);
    let level = crate::json::number(v("level"));
    let filled = |key| array(v(key)).is_some_and(|items| !items.is_empty());
    is_one_of(v("test"), MEANS_TESTS)
        && every(v("names"), is_text)
        && is_bool(v("summarized"))
        && is_decimals(v("decimals"))
        && (is_number(v("hypothesized")) || is_null(v("hypothesized")))
        && is_one_of(v("alternative"), ALTERNATIVES)
        && level.is_some_and(|level| level > 0.0 && level < 1.0)
        && (is_number(v("sigma")) || is_null(v("sigma")))
        && is_bool(v("pooled"))
        && filled("rows")
        && filled("estimates")
        && every(v("rows"), is_row)
        && every(v("estimates"), is_estimate)
        && is_stat(v("pooledStDev"))
        && (is_count(v("missingPairs")) || is_null(v("missingPairs")))
}
