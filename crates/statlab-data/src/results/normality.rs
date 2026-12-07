//! `normality.ts`: the check of a normality test result.

use super::control_chart::{is_decimals, is_numbers};
use super::distribution::is_bound;
use crate::json::{Js, array, get, is_count, is_null, is_number, is_one_of, is_record, is_stat, is_text, number, text};

pub const NORMALITY_TESTS: &[&str] = &["ad", "rj", "ks"];

pub fn is_normality_result(value: Option<&Js>) -> bool {
    if !is_record(value) || text(get(value, "kind")) != Some("normality") {
        return false;
    }
    let v = |key| get(value, key);
    let p = v("p");
    let p_ok = is_null(p) || (is_record(p) && is_number(get(p, "value")) && is_bound(get(p, "bound")));
    let n = number(v("n"));
    let has_n = |key| array(v(key)).is_some_and(|items| Some(items.len() as f64) == n);
    is_one_of(v("test"), NORMALITY_TESTS)
        && is_text(v("name"))
        && is_decimals(v("decimals"))
        && is_count(v("n"))
        && is_count(v("missing"))
        && is_stat(v("mean"))
        && is_stat(v("stdev"))
        && is_stat(v("statistic"))
        && p_ok
        && is_numbers(v("sorted"))
        && is_numbers(v("percent"))
        && has_n("sorted")
        && has_n("percent")
}
