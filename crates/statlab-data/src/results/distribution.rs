//! `distributionResult.ts`: the checks of the probability plot and distribution plot.

use super::control_chart::{is_decimals, is_numbers, is_stats};
use crate::json::{Js, array, every, get, is_bool, is_count, is_null, is_number, is_one_of, is_record, is_stat, is_text, number, text};
use statlab_core::distribution_catalog::DistributionId;

pub const PLOT_DISTRIBUTIONS: &[&str] = &["normal", "lognormal", "exponential", "weibull"];
pub const SHADE_AREAS: &[&str] = &["right", "left", "both", "middle"];
/// `DISTRIBUTION_IDS` (`src/data/distributionIds.ts`).
pub const DISTRIBUTION_IDS: &[&str] =
    &["normal", "lognormal", "exponential", "weibull", "gamma", "beta", "uniform", "t", "chisquare", "f", "binomial", "poisson", "integer"];

/// `isNumbers(value, length)`.
fn is_numbers_of(value: Option<&Js>, length: f64) -> bool {
    is_numbers(value) && array(value).is_some_and(|items| items.len() as f64 == length)
}

fn len(value: Option<&Js>) -> usize {
    array(value).map_or(0, <[Js]>::len)
}

pub fn is_bound(value: Option<&Js>) -> bool {
    is_null(value) || is_one_of(value, &["<", ">"])
}

fn is_line(value: Option<&Js>) -> bool {
    if !is_record(value) || !is_numbers(get(value, "percent")) {
        return false;
    }
    let length = len(get(value, "percent"));
    is_numbers_of(get(value, "fit"), length as f64) && is_stats(get(value, "lower"), length) && is_stats(get(value, "upper"), length)
}

fn is_percentile(value: Option<&Js>) -> bool {
    is_record(value)
        && is_number(get(value, "percent"))
        && is_number(get(value, "value"))
        && is_stat(get(value, "lower"))
        && is_stat(get(value, "upper"))
}

fn is_column(value: Option<&Js>, distribution: &str) -> bool {
    if !is_record(value) {
        return false;
    }
    let v = |key| get(value, key);
    let problem = v("problem");
    if !is_text(v("name"))
        || !is_decimals(v("decimals"))
        || !is_count(v("n"))
        || !is_count(v("missing"))
        || !(is_null(problem) || is_one_of(problem, &["nonpositive", "few"]))
    {
        return false;
    }
    let n = number(v("n")).unwrap_or_default();
    if !is_numbers_of(v("sorted"), n) || !is_numbers_of(v("percent"), n) || !is_stat(v("ad")) || !every(v("percentiles"), is_percentile) {
        return false;
    }
    let p = v("p");
    if !is_null(p) && !(is_record(p) && is_number(get(p, "value")) && is_bound(get(p, "bound"))) {
        return false;
    }
    if !is_null(problem) {
        return is_null(v("line")) && array(v("params")).is_some_and(<[Js]>::is_empty);
    }
    let count = if distribution == "exponential" { 1.0 } else { 2.0 };
    is_numbers_of(v("params"), count) && is_line(v("line"))
}

pub fn is_probability_plot_result(value: Option<&Js>) -> bool {
    if !is_record(value) || text(get(value, "kind")) != Some("probability-plot") {
        return false;
    }
    let (distribution, level) = (get(value, "distribution"), get(value, "level"));
    if !is_one_of(distribution, PLOT_DISTRIBUTIONS) {
        return false;
    }
    if !is_null(level) && !(is_number(level) && number(level).is_some_and(|l| l > 0.0 && l < 100.0)) {
        return false;
    }
    let distribution = text(distribution).unwrap_or_default();
    every(get(value, "columns"), |column| is_column(column, distribution))
}

fn is_curve(value: Option<&Js>) -> bool {
    if !is_record(value)
        || !is_one_of(get(value, "id"), DISTRIBUTION_IDS)
        || !is_numbers(get(value, "values"))
        || !is_bool(get(value, "discrete"))
    {
        return false;
    }
    // As many values as the distribution has parameters: the view writes each one out.
    let parameters = text(get(value, "id")).and_then(DistributionId::parse).map(|id| id.spec().params.len());
    if parameters != Some(len(get(value, "values"))) {
        return false;
    }
    let (x, y) = (get(value, "x"), get(value, "y"));
    is_numbers(x)
        && array(y).is_some_and(|y| y.len() == len(x))
        && every(y, is_stat)
        && is_stat(get(value, "mean"))
        && is_stat(get(value, "sd"))
        && len(x) > 0
}

fn is_shade(value: Option<&Js>) -> bool {
    is_record(value)
        && is_one_of(get(value, "by"), &["x", "probability"])
        && is_one_of(get(value, "area"), SHADE_AREAS)
        && is_numbers(get(value, "values"))
        && is_numbers(get(value, "cuts"))
        && matches!(len(get(value, "cuts")), 1 | 2)
        && is_number(get(value, "probability"))
        && is_numbers(get(value, "pieces"))
}

pub fn is_distribution_plot_result(value: Option<&Js>) -> bool {
    if !is_record(value) || text(get(value, "kind")) != Some("distribution-plot") {
        return false;
    }
    let (curves, shade) = (get(value, "curves"), get(value, "shade"));
    (1..=4).contains(&len(curves)) && every(curves, is_curve) && (is_null(shade) || is_shade(shade))
}
