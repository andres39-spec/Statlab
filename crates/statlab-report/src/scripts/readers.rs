//! The analyses' readers, translated from v1's `read…(value, meta)` functions in `src/analyses/`:
//! the engine's output and the builder's meta in, the result the app stores out, or `None` when the
//! output is not what the script returns. A result keeps v1's fields in v1's order, since it goes
//! into project files as it is; the meta comes from serde_json, whose objects are sorted, so where v1
//! copies a meta object into a result its fields are put back in v1's order.

use statlab_data::json::{Js, array, every, is_count, is_null, is_number, is_record, is_stat, number, text};
use statlab_data::results::capability::is_bins;
use statlab_data::results::category_graphs::{is_bar_chart_result, is_pie_chart_result};
use statlab_data::results::control_chart::{is_numbers, is_points, is_stats};
use statlab_data::results::distribution::{is_distribution_plot_result, is_probability_plot_result};
use statlab_data::results::quality::{is_cause_effect_result, is_chunky_result, is_pareto_result, is_run_chart_result};
use statlab_data::results::relation_graphs::is_line_fit;

use super::control_charts::{family_of, panels};
use super::graphical_summary::SUMMARY_STATISTICS;

// ---- JavaScript's objects ----

/// `value[key]` for a value read from JSON: an object's own field, or an array's item at a key
/// that names its index. (An array's `length`, and the fields objects inherit, are never what a
/// reader accepts where it asks for them, so they read as undefined here.)
pub(crate) fn at<'a>(value: Option<&'a Js>, key: &str) -> Option<&'a Js> {
    match value? {
        Js::Object(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
        Js::Array(items) => {
            let index: u32 = key.parse().ok()?;
            (index != u32::MAX && index.to_string() == key).then(|| items.get(index as usize)).flatten()
        }
        _ => None,
    }
}

/// An object literal being written, field by field: a field set again keeps its first place, and
/// an undefined one is left out (as `JSON.stringify` leaves it out, and the checks read it as
/// undefined either way).
#[derive(Default)]
struct Obj(Vec<(String, Js)>);

impl Obj {
    fn new() -> Self {
        Obj(Vec::new())
    }

    fn put(&mut self, key: &str, value: Option<Js>) -> &mut Self {
        match (self.0.iter().position(|(k, _)| k == key), value) {
            (Some(i), Some(value)) => self.0[i].1 = value,
            (Some(i), None) => {
                self.0.remove(i);
            }
            (None, Some(value)) => self.0.push((key.to_owned(), value)),
            (None, None) => {}
        }
        self
    }

    fn set(&mut self, key: &str, value: Js) -> &mut Self {
        self.put(key, Some(value))
    }

    /// `...value`: an object's fields, the ones v1 wrote first in v1's order.
    fn spread(&mut self, value: Option<&Js>, order: &[&str]) -> &mut Self {
        if let Some(Js::Object(fields)) = value {
            for key in order {
                if let Some((_, v)) = fields.iter().find(|(k, _)| k == key) {
                    self.set(key, v.clone());
                }
            }
            for (key, v) in fields {
                if !order.contains(&key.as_str()) {
                    self.set(key, v.clone());
                }
            }
        }
        self
    }

    fn done(&mut self) -> Js {
        Js::Object(std::mem::take(&mut self.0))
    }
}

/// A copy of a meta object with v1's order of fields.
fn ordered(value: Option<&Js>, order: &[&str]) -> Option<Js> {
    match value {
        Some(Js::Object(_)) => Some(Obj::new().spread(value, order).done()),
        other => other.cloned(),
    }
}

fn s(text: &str) -> Js {
    Js::String(text.to_owned())
}

fn num(x: f64) -> Js {
    Js::Number(x)
}

fn list(items: Vec<Js>) -> Js {
    Js::Array(items)
}

fn cloned(value: Option<&Js>) -> Option<Js> {
    value.cloned()
}

fn items(value: Option<&Js>) -> &[Js] {
    array(value).unwrap_or(&[])
}

fn length_is(value: Option<&Js>, length: f64) -> bool {
    array(value).is_some_and(|items| items.len() as f64 == length)
}

/// `a === b` for two values that are numbers or anything else.
fn same(a: Option<&Js>, b: Option<&Js>) -> bool {
    match (a, b) {
        (Some(Js::Number(x)), Some(Js::Number(y))) => x == y,
        (Some(Js::String(x)), Some(Js::String(y))) => x == y,
        (Some(Js::Bool(x)), Some(Js::Bool(y))) => x == y,
        (Some(Js::Null), Some(Js::Null)) | (None, None) => true,
        _ => false,
    }
}

const VARIABLE: &[&str] = &["name", "decimals"];
const SERIES: &[&str] = &["variable", "group", "decimals"];

// ---- descriptive.ts ----

const STATISTICS: &[&str] = &["N", "N*", "Mean", "SE Mean", "StDev", "Minimum", "Q1", "Median", "Q3", "Maximum"];

/// `readDescriptive`.
pub fn read_descriptive(value: Option<&Js>, variables: Option<&Js>) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let mut rows = Vec::new();
    for variable in items(variables) {
        let stats = at(value, text(at(Some(variable), "name")).unwrap_or_default());
        if !is_record(stats) {
            return None;
        }
        if !STATISTICS.iter().all(|statistic| is_stat(at(stats, statistic))) {
            return None;
        }
        let mut entries = Obj::new();
        for statistic in STATISTICS {
            entries.put(statistic, cloned(at(stats, statistic)));
        }
        rows.push(Obj::new().spread(Some(variable), VARIABLE).set("stats", entries.done()).done());
    }
    Some(Obj::new().set("kind", s("descriptive")).set("rows", list(rows)).done())
}

// ---- graphicalSummary.ts ----

fn is_summary_stats(value: Option<&Js>) -> bool {
    is_record(value)
        && SUMMARY_STATISTICS.iter().all(|statistic| is_stat(at(value, statistic)))
        && is_count(at(value, "N"))
        && is_count(at(value, "N*"))
}

/// `readGraphicalSummary`.
pub fn read_graphical_summary(value: Option<&Js>, meta: &Js) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let mut rows = Vec::new();
    for variable in items(meta.get("variables")) {
        let summary = at(value, text(variable.get("name")).unwrap_or_default());
        if !is_record(summary)
            || !is_summary_stats(at(summary, "stats"))
            || !is_numbers(at(summary, "outliers"))
            || !is_bins(at(summary, "bins"))
        {
            return None;
        }
        let bound = at(summary, "bound");
        if !is_null(bound) && !matches!(bound, Some(Js::String(b)) if b == "<") {
            return None;
        }
        let mut stats = Obj::new();
        for statistic in SUMMARY_STATISTICS {
            stats.put(statistic, cloned(at(at(summary, "stats"), statistic)));
        }
        let stats = stats.done();
        let p = match stats.get("P") {
            Some(Js::Null) => Js::Null,
            p => Obj::new().put("value", p.cloned()).put("bound", bound.cloned()).done(),
        };
        rows.push(
            Obj::new()
                .spread(Some(variable), VARIABLE)
                .set("stats", stats)
                .set("p", p)
                .put("outliers", cloned(at(summary, "outliers")))
                .put("bins", cloned(at(summary, "bins")))
                .done(),
        );
    }
    Some(Obj::new().set("kind", s("graphical-summary")).put("confidence", cloned(meta.get("confidence"))).set("rows", list(rows)).done())
}

// ---- normality.ts ----

/// `readNormality`.
pub fn read_normality(value: Option<&Js>, meta: &Js) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let (n, missing, mean, stdev) = (at(value, "N"), at(value, "N*"), at(value, "Mean"), at(value, "StDev"));
    let (statistic, p, bound, sorted, percent) =
        (at(value, "statistic"), at(value, "p"), at(value, "bound"), at(value, "sorted"), at(value, "percent"));
    if !is_count(n) || !is_count(missing) || !is_stat(mean) || !is_stat(stdev) || !is_stat(statistic) || !is_stat(p) {
        return None;
    }
    if !is_null(bound) && !matches!(bound, Some(Js::String(b)) if b == "<" || b == ">") {
        return None;
    }
    let count = number(n).unwrap_or_default();
    if !is_numbers(sorted) || !is_numbers(percent) || !length_is(sorted, count) || !length_is(percent, count) {
        return None;
    }
    let none = is_null(statistic) || is_null(p);
    Some(
        Obj::new()
            .set("kind", s("normality"))
            .spread(Some(meta), &["name", "decimals", "test"])
            .put("n", n.cloned())
            .put("missing", missing.cloned())
            .put("mean", mean.cloned())
            .put("stdev", stdev.cloned())
            .set("statistic", if none { Js::Null } else { statistic.cloned().unwrap_or(Js::Null) })
            .set("p", if none { Js::Null } else { Obj::new().put("value", p.cloned()).put("bound", bound.cloned()).done() })
            .put("sorted", sorted.cloned())
            .put("percent", percent.cloned())
            .done(),
    )
}

// ---- Tests of means ----

/// The engine's statistics of a sample as a row of the result.
fn means_row(name: Js, stats: Option<&Js>) -> Option<Js> {
    let f = |key| at(stats, key);
    let ok = is_record(stats)
        && is_count(f("N"))
        && (is_count(f("N*")) || is_null(f("N*")) || f("N*").is_none())
        && is_stat(f("Mean"))
        && is_stat(f("StDev"))
        && is_stat(f("SE Mean"));
    ok.then(|| {
        Obj::new()
            .set("name", name)
            .put("n", cloned(f("N")))
            .set("missing", f("N*").cloned().unwrap_or(Js::Null))
            .put("mean", cloned(f("Mean")))
            .put("stdev", cloned(f("StDev")))
            .put("se", cloned(f("SE Mean")))
            .done()
    })
}

/// An estimate with its interval and test, from the engine's fields.
fn means_estimate(name: Js, estimate: Option<&Js>, se: Option<&Js>, test: Option<&Js>) -> Option<Js> {
    let f = |key| at(test, key);
    let fields = [estimate, se, f("lower"), f("upper"), f("statistic"), f("df"), f("p")];
    // An end of a one-sided interval is null; so is anything that could not be worked out.
    fields.iter().all(|field| is_stat(*field)).then(|| {
        let value = |field: Option<&Js>| field.cloned().unwrap_or(Js::Null);
        Obj::new()
            .set("name", name)
            .set("estimate", value(estimate))
            .set("se", value(se))
            .set("lower", value(f("lower")))
            .set("upper", value(f("upper")))
            .set("statistic", value(f("statistic")))
            .set("df", value(f("df")))
            .set("p", value(f("p")))
            .done()
    })
}

/// A 1-sample Z, 1-sample t, 2-sample t or paired t, from the engine's output and the builder's meta.
pub fn read_means_test(value: Option<&Js>, meta: &Js) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let names = items(meta.get("names"));
    let name = |index: usize| names.get(index).cloned().unwrap_or(Js::Null);
    let (mut rows, mut estimates) = (Vec::new(), Vec::new());
    let (mut pooled, mut missing_pairs) = (Js::Null, Js::Null);
    match text(meta.get("test")) {
        Some("one-z" | "one-t") => {
            let samples = items(at(value, "samples"));
            if samples.len() != names.len() {
                return None;
            }
            for (index, sample) in samples.iter().enumerate() {
                rows.push(means_row(name(index), Some(sample))?);
                estimates.push(means_estimate(name(index), at(Some(sample), "Mean"), at(Some(sample), "SE Mean"), Some(sample))?);
            }
        }
        Some("two-t") => {
            rows.push(means_row(name(0), at(value, "first"))?);
            rows.push(means_row(name(1), at(value, "second"))?);
            estimates.push(means_estimate(Js::Null, at(value, "difference"), at(value, "SE"), value)?);
            pooled = at(value, "pooled").cloned().unwrap_or(Js::Null);
        }
        Some("paired-t") => {
            for (index, key) in ["first", "second"].iter().enumerate() {
                if !is_null(at(value, key)) {
                    rows.push(means_row(name(index), at(value, key))?);
                }
            }
            let difference = at(value, "difference");
            rows.push(means_row(Js::Null, difference)?);
            estimates.push(means_estimate(Js::Null, at(difference, "Mean"), at(difference, "SE Mean"), value)?);
            missing_pairs = at(value, "missing").cloned().unwrap_or(Js::Null);
        }
        _ => return None,
    }
    let result = Obj::new()
        .set("kind", s("means-test"))
        .spread(Some(meta), &["test", "names", "summarized", "decimals", "hypothesized", "alternative", "level", "sigma", "pooled"])
        .set("rows", list(rows))
        .set("estimates", list(estimates))
        .set("pooledStDev", pooled)
        .set("missingPairs", missing_pairs)
        .done();
    statlab_data::results::means_test::is_means_test_result(Some(&result)).then_some(result)
}

// ---- graphs.ts ----

/// `readHistogram`.
pub fn read_histogram(value: Option<&Js>, meta: &Js) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let mut rows = Vec::new();
    for variable in items(meta.get("variables")) {
        let row = at(value, text(variable.get("name")).unwrap_or_default());
        let f = |key: &str| at(row, key);
        if !is_record(row)
            || !is_count(f("N"))
            || !is_count(f("N*"))
            || !is_stat(f("Mean"))
            || !is_stat(f("StDev"))
            || !is_stat(f("Skewness"))
            || !is_bins(f("bins"))
        {
            return None;
        }
        rows.push(
            Obj::new()
                .spread(Some(variable), VARIABLE)
                .put("n", cloned(f("N")))
                .put("missing", cloned(f("N*")))
                .put("mean", cloned(f("Mean")))
                .put("stdev", cloned(f("StDev")))
                .put("skewness", cloned(f("Skewness")))
                .put("bins", cloned(f("bins")))
                .done(),
        );
    }
    Some(Obj::new().set("kind", s("histogram")).put("fit", cloned(meta.get("fit"))).set("rows", list(rows)).done())
}

const GROUPED_STATS: &[&str] = &["N", "N*", "Mean", "StDev", "Minimum", "Q1", "Median", "Q3", "Maximum", "Whisker low", "Whisker high"];

fn is_group_stats(row: Option<&Js>) -> bool {
    is_count(at(row, "N"))
        && is_count(at(row, "N*"))
        && GROUPED_STATS.iter().all(|s| is_stat(at(row, s)))
        && is_numbers(at(row, "outliers"))
}

/// `readGrouped`.
pub fn read_grouped(value: Option<&Js>, meta: &Js) -> Option<Js> {
    let series = items(meta.get("series"));
    if !array(value).is_some_and(|rows| rows.len() == series.len()) {
        return None;
    }
    let individual = matches!(meta.get("kind"), Some(Js::String(kind)) if kind == "individual-value");
    let mut rows = Vec::new();
    for (i, entry) in series.iter().enumerate() {
        let row = array(value).and_then(|rows| rows.get(i));
        if !is_record(row) || !is_group_stats(row) {
            return None;
        }
        if individual && !is_numbers(at(row, "values")) {
            return None;
        }
        let stat = |name: &str| cloned(at(row, name));
        let mut out = Obj::new();
        out.spread(Some(entry), SERIES)
            .put("n", stat("N"))
            .put("missing", stat("N*"))
            .put("mean", stat("Mean"))
            .put("stdev", stat("StDev"))
            .put("minimum", stat("Minimum"))
            .put("q1", stat("Q1"))
            .put("median", stat("Median"))
            .put("q3", stat("Q3"))
            .put("maximum", stat("Maximum"))
            .put("low", stat("Whisker low"))
            .put("high", stat("Whisker high"))
            .put("outliers", stat("outliers"));
        if individual {
            out.put("values", stat("values"));
        }
        rows.push(out.done());
    }
    Some(
        Obj::new()
            .put("kind", cloned(meta.get("kind")))
            .put("groupName", cloned(meta.get("groupName")))
            .put("showMean", cloned(meta.get("showMean")))
            .set("rows", list(rows))
            .done(),
    )
}

/// `readTimeSeries`.
pub fn read_time_series(value: Option<&Js>, meta: &Js) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let mut rows = Vec::new();
    for variable in items(meta.get("variables")) {
        let row = at(value, text(variable.get("name")).unwrap_or_default());
        let f = |key: &str| at(row, key);
        if !is_record(row) || !is_count(f("N")) || !is_count(f("N*")) || !every(f("values"), is_stat) {
            return None;
        }
        if !["Mean", "StDev", "Minimum", "Maximum"].iter().all(|key| is_stat(f(key))) {
            return None;
        }
        rows.push(
            Obj::new()
                .spread(Some(variable), VARIABLE)
                .put("n", cloned(f("N")))
                .put("missing", cloned(f("N*")))
                .put("mean", cloned(f("Mean")))
                .put("stdev", cloned(f("StDev")))
                .put("minimum", cloned(f("Minimum")))
                .put("maximum", cloned(f("Maximum")))
                .put("values", cloned(f("values")))
                .done(),
        );
    }
    Some(
        Obj::new()
            .set("kind", s("time-series"))
            .put("overlay", cloned(meta.get("overlay")))
            .put("stampName", cloned(meta.get("stampName")))
            .put("stamps", cloned(meta.get("stamps")))
            .set("rows", list(rows))
            .done(),
    )
}

// ---- controlChartResult.ts and controlCharts.ts ----

/// `testsFor`: the tests a panel's statistic takes.
fn tests_for(statistic: &str) -> &'static [f64] {
    if statistic == "xbar" || statistic == "i" { &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0] } else { &[1.0, 2.0, 3.0, 4.0] }
}

/// `readPanel`: a panel's points, limits and the points each chosen test flags.
pub fn read_panel(value: Option<&Js>, statistic: &str, length: usize, chosen: &[Js]) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let (values, center, ucl, lcl, tests) =
        (at(value, "values"), at(value, "center"), at(value, "ucl"), at(value, "lcl"), at(value, "tests"));
    if !is_stats(values, length) || !is_stats(center, length) || !is_stats(ucl, length) || !is_stats(lcl, length) || !is_record(tests) {
        return None;
    }
    let mut failed = Vec::new();
    for test in chosen {
        let Js::Number(test) = test else { continue };
        if !tests_for(statistic).contains(test) {
            continue;
        }
        let points = at(tests, &statlab_data::js::number_to_string(*test));
        if !is_points(points, length) {
            return None;
        }
        failed.push(Obj::new().set("test", num(*test)).put("points", points.cloned()).done());
    }
    Some(
        Obj::new()
            .set("statistic", s(statistic))
            .put("values", values.cloned())
            .put("center", center.cloned())
            .put("ucl", ucl.cloned())
            .put("lcl", lcl.cloned())
            .set("tests", list(failed))
            .done(),
    )
}

const HISTORICAL: &[&str] = &["mean", "sigma"];

/// `readControlChart`.
pub fn read_control_chart(value: Option<&Js>, meta: &Js) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let settings = meta.get("settings");
    let kind = text(at(settings, "kind")).unwrap_or_default();
    let chosen = items(at(settings, "tests"));
    let mut rows = Vec::new();
    for chart in items(meta.get("charts")) {
        let row = at(value, text(chart.get("name")).unwrap_or_default());
        let f = |key: &str| at(row, key);
        if !is_record(row) || !is_count(f("N")) || !is_count(f("N*")) || array(f("stages")).is_none() || !is_record(f("panels")) {
            return None;
        }
        let points = number(chart.get("points")).unwrap_or_default() as usize;
        if !(is_null(f("sizes")) || is_stats(f("sizes"), points)) {
            return None;
        }
        let first = [Obj::new().set("start", num(0.0)).set("name", Js::Null).done()];
        let stage_names = match chart.get("stages") {
            Some(Js::Array(stages)) if !stages.is_empty() => stages.as_slice(),
            _ => &first,
        };
        if items(f("stages")).len() != stage_names.len() {
            return None;
        }
        let mut stages = Vec::new();
        for (k, stage) in items(f("stages")).iter().enumerate() {
            let stage = Some(stage);
            if !is_record(stage)
                || !same(at(stage, "start"), stage_names[k].get("start"))
                || !is_stat(at(stage, "mean"))
                || !is_stat(at(stage, "sigma"))
            {
                return None;
            }
            stages.push(
                Obj::new()
                    .put("start", cloned(at(stage, "start")))
                    .put("name", cloned(stage_names[k].get("name")))
                    .put("mean", cloned(at(stage, "mean")))
                    .put("sigma", cloned(at(stage, "sigma")))
                    .done(),
            );
        }
        let mut panel_results = Vec::new();
        for statistic in panels(kind) {
            panel_results.push(read_panel(at(f("panels"), statistic), statistic, points, chosen)?);
        }
        rows.push(
            Obj::new()
                .put("name", cloned(chart.get("name")))
                .put("decimals", cloned(chart.get("decimals")))
                .put("n", cloned(f("N")))
                .put("missing", cloned(f("N*")))
                .put("labels", cloned(chart.get("labels")))
                .put("sizes", cloned(f("sizes")))
                .put("rows", cloned(chart.get("rows")))
                .set("stages", list(stages))
                .set("panels", list(panel_results))
                .done(),
        );
    }
    Some(
        Obj::new()
            .set("kind", s("control-chart"))
            .set("chart", s(kind))
            .put("tests", cloned(at(settings, "tests")))
            .set("sigma", if family_of(kind) == "subgroups" { at(settings, "sigma").cloned().unwrap_or(Js::Null) } else { Js::Null })
            .put("historical", ordered(at(settings, "historical"), HISTORICAL))
            .put("stageName", cloned(meta.get("stageName")))
            .set("rows", list(rows))
            .done(),
    )
}

// ---- capability.ts and capabilityResult.ts ----

const INDEX_NAMES: &[&str] = &["Cp", "CPL", "CPU", "Cpk", "Pp", "PPL", "PPU", "Ppk", "Cpm"];
const INTERVAL_NAMES: &[&str] = &["Cp", "Cpk", "Pp", "Ppk", "Cpm"];

fn stats_of(value: Option<&Js>, keys: &[&str]) -> bool {
    is_record(value) && keys.iter().all(|key| is_stat(at(value, key)))
}

fn is_pair(value: Option<&Js>) -> bool {
    array(value).is_some_and(|pair| pair.len() == 2) && every(value, is_stat)
}

fn is_intervals(value: Option<&Js>) -> bool {
    is_record(value) && INTERVAL_NAMES.iter().all(|name| is_null(at(value, name)) || is_pair(at(value, name)))
}

fn summary_panels(chart: &str) -> &'static [&'static str] {
    match chart {
        "xbar-r" => &["xbar", "r"],
        "xbar-s" => &["xbar", "s"],
        _ => &["i", "mr"],
    }
}

/// `readSummary`: the capability summary's charts, normality test and last subgroups.
fn read_summary(value: Option<&Js>, meta: &Js, n: &Js, missing: &Js) -> Option<Js> {
    let stages = at(value, "stages");
    if !is_record(value) || !is_record(at(value, "panels")) || !array(stages).is_some_and(|stages| stages.len() == 1) {
        return None;
    }
    let points = items(meta.get("rows")).len();
    let chart = text(meta.get("chart")).unwrap_or_default();
    let chosen = items(at(meta.get("settings"), "tests"));
    let mut panel_results = Vec::new();
    for statistic in summary_panels(chart) {
        panel_results.push(read_panel(at(at(value, "panels"), statistic), statistic, points, chosen)?);
    }
    let stage = array(stages).and_then(|stages| stages.first());
    if !is_record(stage) || !same(at(stage, "start"), Some(&num(0.0))) || !is_stat(at(stage, "mean")) || !is_stat(at(stage, "sigma")) {
        return None;
    }
    let sizes = at(value, "sizes");
    if !(is_null(sizes) || is_stats(sizes, points)) {
        return None;
    }
    let (a2, p, bound, sorted, percent, last) =
        (at(value, "A2"), at(value, "P"), at(value, "bound"), at(value, "sorted"), at(value, "percent"), at(value, "last"));
    if !is_stat(a2) || !is_stat(p) || !(is_null(bound) || matches!(bound, Some(Js::String(b)) if b == "<")) {
        return None;
    }
    let count = number(Some(n)).unwrap_or_default();
    if !is_numbers(sorted) || !is_numbers(percent) || !length_is(sorted, count) || !length_is(percent, count) {
        return None;
    }
    if !is_record(last) || !is_count(at(last, "start")) || !every(at(last, "subgroups"), is_numbers) {
        return None;
    }
    let none = is_null(a2) || is_null(p);
    let row = Obj::new()
        .put("name", cloned(meta.get("name")))
        .put("decimals", cloned(meta.get("decimals")))
        .set("n", n.clone())
        .set("missing", missing.clone())
        .put("labels", cloned(meta.get("labels")))
        .put("sizes", sizes.cloned())
        .put("rows", cloned(meta.get("rows")))
        .set(
            "stages",
            list(vec![
                Obj::new()
                    .set("start", num(0.0))
                    .set("name", Js::Null)
                    .put("mean", cloned(at(stage, "mean")))
                    .put("sigma", cloned(at(stage, "sigma")))
                    .done(),
            ]),
        )
        .set("panels", list(panel_results))
        .done();
    let normality = Obj::new()
        .set("a2", if none { Js::Null } else { a2.cloned().unwrap_or(Js::Null) })
        .set("p", if none { Js::Null } else { Obj::new().put("value", p.cloned()).put("bound", bound.cloned()).done() })
        .done();
    Some(
        Obj::new()
            .set("chart", s(chart))
            .put("tests", cloned(at(meta.get("settings"), "tests")))
            .set("row", row)
            .set("normality", normality)
            .put("sorted", sorted.cloned())
            .put("percent", percent.cloned())
            .set("last", Obj::new().put("start", cloned(at(last, "start"))).put("subgroups", cloned(at(last, "subgroups"))).done())
            .done(),
    )
}

/// `readCapability`.
pub fn read_capability(value: Option<&Js>, meta: &Js) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let f = |key: &str| at(value, key);
    let (n, missing, subgroups, individuals, mean) = (f("N"), f("N*"), f("subgroups"), f("individuals"), f("mean"));
    let (sigma, dof, indices, intervals, z, ppm, bins) = (f("sigma"), f("dof"), f("indices"), f("intervals"), f("z"), f("ppm"), f("bins"));
    if !is_count(n) || !is_count(missing) || !is_count(subgroups) || !matches!(individuals, Some(Js::Bool(_))) || !is_stat(mean) {
        return None;
    }
    if !is_record(sigma)
        || !is_stat(at(sigma, "within"))
        || !is_stat(at(sigma, "overall"))
        || !is_record(dof)
        || !is_stat(at(dof, "within"))
        || !is_stat(at(dof, "overall"))
    {
        return None;
    }
    if !stats_of(indices, INDEX_NAMES) || !(is_null(intervals) || is_intervals(intervals)) {
        return None;
    }
    let is_z = |value: Option<&Js>| stats_of(value, &["bench", "lsl", "usl"]);
    let is_ppm = |value: Option<&Js>| stats_of(value, &["below", "above", "total"]);
    if !is_record(z) || !is_z(at(z, "within")) || !is_z(at(z, "overall")) || !is_record(ppm) {
        return None;
    }
    if !is_ppm(at(ppm, "observed")) || !is_ppm(at(ppm, "within")) || !is_ppm(at(ppm, "overall")) || !is_bins(bins) {
        return None;
    }
    let settings = meta.get("settings");
    let (n, missing) = (n.cloned().unwrap_or(Js::Null), missing.cloned().unwrap_or(Js::Null));
    let mut summary = Js::Null;
    if text(at(settings, "analysis")) == Some("summary") {
        summary = read_summary(f("summary"), meta, &n, &missing)?;
    }
    let mut index_values = Obj::new();
    for name in INDEX_NAMES {
        index_values.put(name, cloned(at(indices, name)));
    }
    let pair = |value: Option<&Js>, keys: [&str; 2]| {
        Obj::new().put(keys[0], cloned(at(value, keys[0]))).put(keys[1], cloned(at(value, keys[1]))).done()
    };
    Some(
        Obj::new()
            .set("kind", s("capability"))
            .put("analysis", cloned(at(settings, "analysis")))
            .put("name", cloned(meta.get("name")))
            .put("decimals", cloned(meta.get("decimals")))
            .put("lsl", cloned(at(settings, "lsl")))
            .put("usl", cloned(at(settings, "usl")))
            .put("target", cloned(at(settings, "target")))
            .put("method", cloned(meta.get("method")))
            .put("unbiased", cloned(at(settings, "unbiased")))
            .put("historical", ordered(at(settings, "historical"), HISTORICAL))
            .put("tolerance", cloned(at(settings, "tolerance")))
            .put("confidence", ordered(at(settings, "confidence"), &["level", "sides"]))
            .put("zValues", cloned(at(settings, "zValues")))
            .set("n", n)
            .set("missing", missing)
            .put("subgroups", subgroups.cloned())
            .put("individuals", individuals.cloned())
            .put("mean", mean.cloned())
            .set("sigma", pair(sigma, ["within", "overall"]))
            .set("dof", pair(dof, ["within", "overall"]))
            .set("indices", index_values.done())
            .put("intervals", intervals.cloned())
            .set("z", pair(z, ["within", "overall"]))
            .set(
                "ppm",
                Obj::new()
                    .put("observed", cloned(at(ppm, "observed")))
                    .put("within", cloned(at(ppm, "within")))
                    .put("overall", cloned(at(ppm, "overall")))
                    .done(),
            )
            .put("bins", bins.cloned())
            .set("summary", summary)
            .done(),
    )
}

// ---- runChart.ts ----

fn is_probability(value: Option<&Js>) -> bool {
    is_null(value) || (is_number(value) && number(value).is_some_and(|p| (0.0..=1.0).contains(&p)))
}

fn is_position(value: Option<&Js>, length: usize) -> bool {
    is_count(value) && number(value).is_some_and(|x| x < length as f64)
}

/// `readAbout`: `Some(None)` for null, `None` for undefined (not what the script returns).
fn read_about(value: Option<&Js>, length: usize) -> Option<Js> {
    if is_null(value) {
        return Some(Js::Null);
    }
    if !is_record(value) {
        return None;
    }
    let f = |key: &str| at(value, key);
    if !["runs", "above", "below", "on_median", "longest"].iter().all(|key| is_count(f(key))) || number(f("expected")).is_none() {
        return None;
    }
    if !is_position(f("first"), length) || !is_position(f("last"), length) {
        return None;
    }
    if !is_stat(f("z")) || !is_probability(f("clustering")) || !is_probability(f("mixtures")) {
        return None;
    }
    let mut out = Obj::new();
    for (key, from) in [
        ("runs", "runs"),
        ("expected", "expected"),
        ("above", "above"),
        ("below", "below"),
        ("onMedian", "on_median"),
        ("longest", "longest"),
        ("first", "first"),
        ("last", "last"),
        ("z", "z"),
        ("clustering", "clustering"),
        ("mixtures", "mixtures"),
    ] {
        out.put(key, cloned(f(from)));
    }
    Some(out.done())
}

fn read_up_down(value: Option<&Js>, length: usize) -> Option<Js> {
    if is_null(value) {
        return Some(Js::Null);
    }
    if !is_record(value) {
        return None;
    }
    let f = |key: &str| at(value, key);
    if !["runs", "flat", "longest"].iter().all(|key| is_count(f(key))) || number(f("expected")).is_none() {
        return None;
    }
    if !is_position(f("first"), length) || !is_position(f("last"), length) {
        return None;
    }
    if !is_stat(f("z")) || !is_probability(f("trends")) || !is_probability(f("oscillation")) {
        return None;
    }
    let mut out = Obj::new();
    for key in ["runs", "expected", "flat", "longest", "first", "last", "z", "trends", "oscillation"] {
        out.put(key, cloned(f(key)));
    }
    Some(out.done())
}

/// `readRunChart`.
pub fn read_run_chart(value: Option<&Js>, meta: &Js) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let mut rows = Vec::new();
    for chart in items(meta.get("charts")) {
        let row = at(value, text(chart.get("name")).unwrap_or_default());
        let length = items(chart.get("rows")).len();
        let f = |key: &str| at(row, key);
        if !is_record(row) || !is_count(f("N")) || !is_count(f("N*")) || !is_stats(f("points"), length) || !is_stat(f("median")) {
            return None;
        }
        let about = read_about(f("about"), length);
        let updown = read_up_down(f("updown"), length);
        let (Some(about), Some(updown)) = (about, updown) else { return None };
        rows.push(
            Obj::new()
                .spread(Some(chart), &["name", "decimals", "grouped", "labels", "rows", "observations"])
                .put("n", cloned(f("N")))
                .put("missing", cloned(f("N*")))
                .put("points", cloned(f("points")))
                .put("median", cloned(f("median")))
                .set("about", about)
                .set("updown", updown)
                .done(),
        );
    }
    let result = Obj::new().set("kind", s("run-chart")).put("plot", cloned(meta.get("plot"))).set("rows", list(rows)).done();
    is_run_chart_result(Some(&result)).then_some(result)
}

// ---- pareto.ts, causeEffect.ts and chunky.ts ----

/// `readPareto`.
pub fn read_pareto(value: Option<&Js>, meta: &Js) -> Option<Js> {
    if !is_record(value) || array(at(value, "groups")).is_none() || !is_count(at(value, "missing_by")) {
        return None;
    }
    let result = Obj::new()
        .set("kind", s("pareto"))
        .spread(Some(meta), &["defects", "frequencies", "by", "combine", "decimals"])
        .put("missingBy", cloned(at(value, "missing_by")))
        .put("groups", cloned(at(value, "groups")))
        .done();
    is_pareto_result(Some(&result)).then_some(result)
}

/// `readCauseEffect`.
pub fn read_cause_effect(value: Option<&Js>) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let result = Obj::new()
        .set("kind", s("cause-effect"))
        .put("effect", cloned(at(value, "effect")))
        .put("branches", cloned(at(value, "branches")))
        .done();
    is_cause_effect_result(Some(&result)).then_some(result)
}

/// `readChunky`.
pub fn read_chunky(value: Option<&Js>, meta: &Js) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let mut rows = Vec::new();
    for check in items(meta.get("checks")) {
        let row = at(value, text(check.get("name")).unwrap_or_default());
        let length = items(check.get("rows")).len();
        let f = |key: &str| at(row, key);
        if !is_record(row)
            || !is_count(f("N"))
            || !is_count(f("N*"))
            || !is_stat(f("increment"))
            || !is_count(f("distinct"))
            || !is_stat(f("sigma"))
        {
            return None;
        }
        if !["ranges", "center", "ucl", "lcl"].iter().all(|key| is_stats(f(key), length)) || array(f("limits")).is_none() {
            return None;
        }
        rows.push(
            Obj::new()
                .spread(Some(check), &["name", "decimals", "individual", "labels", "rows"])
                .put("n", cloned(f("N")))
                .put("missing", cloned(f("N*")))
                .put("increment", cloned(f("increment")))
                .put("given", cloned(meta.get("given")))
                .put("distinct", cloned(f("distinct")))
                .put("sigma", cloned(f("sigma")))
                .put("ranges", cloned(f("ranges")))
                .put("center", cloned(f("center")))
                .put("ucl", cloned(f("ucl")))
                .put("lcl", cloned(f("lcl")))
                .put("limits", cloned(f("limits")))
                .done(),
        );
    }
    let result = Obj::new().set("kind", s("chunky")).set("rows", list(rows)).done();
    is_chunky_result(Some(&result)).then_some(result)
}

// ---- probabilityPlot.ts and distributionPlot.ts ----

/// `readProbabilityPlot`.
pub fn read_probability_plot(value: Option<&Js>, meta: &Js) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let mut columns = Vec::new();
    for column in items(meta.get("columns")) {
        let name = column.get("name");
        let row = at(value, text(name).unwrap_or_default());
        if !is_record(row) {
            return None;
        }
        let f = |key: &str| at(row, key);
        let (n, missing, problem, p, bound, percentiles) = (f("N"), f("N*"), f("problem"), f("p"), f("bound"), f("percentiles"));
        let is_problem = is_null(problem) || matches!(problem, Some(Js::String(p)) if p == "nonpositive" || p == "few");
        let is_bound = is_null(bound) || matches!(bound, Some(Js::String(b)) if b == "<" || b == ">");
        if !is_count(n) || !is_count(missing) || !is_problem || !is_stat(p) || !is_bound || array(percentiles).is_none() {
            return None;
        }
        let table = items(percentiles)
            .iter()
            .map(|entry| match entry {
                Js::Array(entry) if entry.len() == 4 => Obj::new()
                    .set("percent", entry[0].clone())
                    .set("value", entry[1].clone())
                    .set("lower", entry[2].clone())
                    .set("upper", entry[3].clone())
                    .done(),
                _ => Js::Null,
            })
            .collect();
        columns.push(
            Obj::new()
                .put("name", name.cloned())
                .put("decimals", cloned(column.get("decimals")))
                .put("n", n.cloned())
                .put("missing", missing.cloned())
                .put("problem", problem.cloned())
                .put("params", cloned(f("params")))
                .put("ad", cloned(f("ad")))
                .set("p", if is_null(p) { Js::Null } else { Obj::new().put("value", p.cloned()).put("bound", bound.cloned()).done() })
                .put("sorted", cloned(f("sorted")))
                .put("percent", cloned(f("percent")))
                .put("line", cloned(f("line")))
                .set("percentiles", list(table))
                .done(),
        );
    }
    let result = Obj::new()
        .set("kind", s("probability-plot"))
        .put("distribution", cloned(meta.get("distribution")))
        .put("level", cloned(meta.get("level")))
        .set("columns", list(columns))
        .done();
    is_probability_plot_result(Some(&result)).then_some(result)
}

/// `readDistributionPlot`.
pub fn read_distribution_plot(value: Option<&Js>, meta: &Js) -> Option<Js> {
    let distributions = items(meta.get("distributions"));
    let curves = at(value, "curves");
    if !is_record(value) || !array(curves).is_some_and(|curves| curves.len() == distributions.len()) {
        return None;
    }
    let curves: Vec<Js> = items(curves)
        .iter()
        .enumerate()
        .map(|(i, curve)| {
            let curve = Some(curve);
            if !is_record(curve) {
                return Js::Null;
            }
            let mut out = Obj::new();
            out.spread(distributions.get(i), &["id", "values"]);
            for key in ["discrete", "x", "y", "mean", "sd"] {
                out.put(key, cloned(at(curve, key)));
            }
            out.done()
        })
        .collect();
    let given = meta.get("shade").filter(|shade| !is_null(Some(shade)));
    let shade = match given {
        Some(shade) if is_record(at(value, "shade")) => {
            let mut out = Obj::new();
            out.spread(Some(shade), &["by", "area", "values"]);
            for key in ["cuts", "probability", "pieces"] {
                out.put(key, cloned(at(at(value, "shade"), key)));
            }
            out.done()
        }
        _ => Js::Null,
    };
    if given.is_some() && shade == Js::Null {
        return None;
    }
    let result = Obj::new().set("kind", s("distribution-plot")).set("curves", list(curves)).set("shade", shade).done();
    is_distribution_plot_result(Some(&result)).then_some(result)
}

// ---- spreadGraphs.ts ----

fn is_rows(value: Option<&Js>, length: usize) -> bool {
    array(value).is_some_and(|rows| rows.len() == length) && every(value, is_record)
}

/// `readDotplot`.
pub fn read_dotplot(value: Option<&Js>, meta: &Js) -> Option<Js> {
    let series = items(meta.get("series"));
    let width = at(value, "width");
    if !is_record(value) || !number(width).is_some_and(|w| w > 0.0) || !is_rows(at(value, "rows"), series.len()) {
        return None;
    }
    let mut rows = Vec::new();
    for (i, entry) in series.iter().enumerate() {
        let row = items(at(value, "rows")).get(i);
        let f = |key: &str| at(row, key);
        if !is_count(f("N")) || !is_count(f("N*")) || !["Mean", "StDev", "Minimum", "Median", "Maximum"].iter().all(|key| is_stat(f(key))) {
            return None;
        }
        if !is_numbers(f("centers")) || !every(f("counts"), is_count) || items(f("counts")).len() != items(f("centers")).len() {
            return None;
        }
        rows.push(
            Obj::new()
                .spread(Some(entry), SERIES)
                .put("n", cloned(f("N")))
                .put("missing", cloned(f("N*")))
                .put("mean", cloned(f("Mean")))
                .put("stdev", cloned(f("StDev")))
                .put("minimum", cloned(f("Minimum")))
                .put("median", cloned(f("Median")))
                .put("maximum", cloned(f("Maximum")))
                .put("centers", cloned(f("centers")))
                .put("counts", cloned(f("counts")))
                .done(),
        );
    }
    Some(
        Obj::new()
            .set("kind", s("dotplot"))
            .put("groupName", cloned(meta.get("groupName")))
            .put("width", width.cloned())
            .set("rows", list(rows))
            .done(),
    )
}

/// `readInterval`.
pub fn read_interval(value: Option<&Js>, meta: &Js) -> Option<Js> {
    let series = items(meta.get("series"));
    if !is_record(value) || !is_rows(at(value, "rows"), series.len()) {
        return None;
    }
    let show_data = matches!(meta.get("showData"), Some(Js::Bool(true)));
    let mut rows = Vec::new();
    for (i, entry) in series.iter().enumerate() {
        let row = items(at(value, "rows")).get(i);
        let f = |key: &str| at(row, key);
        if !is_count(f("N")) || !is_count(f("N*")) || !["Mean", "StDev", "SE Mean", "Lower", "Upper"].iter().all(|key| is_stat(f(key))) {
            return None;
        }
        if !(is_null(f("DF")) || is_count(f("DF"))) {
            return None;
        }
        if show_data && !is_numbers(f("values")) {
            return None;
        }
        let mut out = Obj::new();
        out.spread(Some(entry), SERIES)
            .put("n", cloned(f("N")))
            .put("missing", cloned(f("N*")))
            .put("mean", cloned(f("Mean")))
            .put("stdev", cloned(f("StDev")))
            .put("se", cloned(f("SE Mean")))
            .put("df", cloned(f("DF")))
            .put("lower", cloned(f("Lower")))
            .put("upper", cloned(f("Upper")));
        if show_data {
            out.put("values", cloned(f("values")));
        }
        rows.push(out.done());
    }
    let mut pooled = Js::Null;
    if matches!(meta.get("pooled"), Some(Js::Bool(true))) {
        if !is_record(at(value, "pooled")) {
            return None;
        }
        let mut variables: Vec<&str> = Vec::new();
        for entry in series {
            let variable = text(entry.get("variable")).unwrap_or_default();
            if !variables.contains(&variable) {
                variables.push(variable);
            }
        }
        let mut list_of = Vec::new();
        for variable in variables {
            let entry = at(at(value, "pooled"), variable);
            if !is_record(entry) || !is_stat(at(entry, "StDev")) || !is_count(at(entry, "DF")) {
                return None;
            }
            list_of.push(
                Obj::new().set("variable", s(variable)).put("stdev", cloned(at(entry, "StDev"))).put("df", cloned(at(entry, "DF"))).done(),
            );
        }
        pooled = list(list_of);
    }
    Some(
        Obj::new()
            .set("kind", s("interval-plot"))
            .put("groupName", cloned(meta.get("groupName")))
            .put("bars", cloned(meta.get("bars")))
            .put("level", cloned(meta.get("level")))
            .set("pooled", pooled)
            .put("showData", cloned(meta.get("showData")))
            .set("rows", list(rows))
            .done(),
    )
}

// ---- relationGraphs.ts ----

/// `readFit`: a fitted line, or `None`.
fn read_fit(value: Option<&Js>) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let fit = Obj::new()
        .put("r", cloned(at(value, "r")))
        .put("intercept", cloned(at(value, "Intercept")))
        .put("slope", cloned(at(value, "Slope")))
        .put("s", cloned(at(value, "S")))
        .put("rsq", cloned(at(value, "R-sq")))
        .done();
    is_line_fit(Some(&fit)).then_some(fit)
}

/// `readScatter`.
pub fn read_scatter(value: Option<&Js>, meta: &Js) -> Option<Js> {
    let meta_pairs = items(meta.get("pairs"));
    if !array(value).is_some_and(|pairs| pairs.len() == meta_pairs.len()) {
        return None;
    }
    let mut pairs = Vec::new();
    for (i, pair) in meta_pairs.iter().enumerate() {
        let out = array(value).and_then(|outs| outs.get(i));
        let labels = items(pair.get("groups"));
        if !is_record(out) || !is_count(at(out, "N*")) || !array(at(out, "groups")).is_some_and(|groups| groups.len() == labels.len()) {
            return None;
        }
        let mut groups = Vec::new();
        for (g, label) in labels.iter().enumerate() {
            let row = items(at(out, "groups")).get(g);
            if !is_record(row)
                || !is_numbers(at(row, "x"))
                || !is_numbers(at(row, "y"))
                || items(at(row, "x")).len() != items(at(row, "y")).len()
            {
                return None;
            }
            let fit = read_fit(at(row, "fit"))?;
            groups.push(
                Obj::new().set("group", label.clone()).put("x", cloned(at(row, "x"))).put("y", cloned(at(row, "y"))).set("fit", fit).done(),
            );
        }
        let missing = number(at(out, "N*")).unwrap_or_default() + number(pair.get("ungrouped")).unwrap_or_default();
        pairs.push(
            Obj::new()
                .put("y", ordered(pair.get("y"), VARIABLE))
                .put("x", ordered(pair.get("x"), VARIABLE))
                .set("missing", num(missing))
                .set("groups", list(groups))
                .done(),
        );
    }
    Some(
        Obj::new()
            .set("kind", s("scatterplot"))
            .put("groupName", cloned(meta.get("groupName")))
            .put("line", cloned(meta.get("line")))
            .set("pairs", list(pairs))
            .done(),
    )
}

/// `readMatrix`.
pub fn read_matrix(value: Option<&Js>, meta: &Js) -> Option<Js> {
    let k = items(meta.get("variables")).len();
    if !is_record(value) || array(at(value, "r")).is_none() || array(at(value, "N")).is_none() {
        return None;
    }
    let square = |rows: Option<&Js>, cell: fn(Option<&Js>) -> bool| {
        array(rows).is_some_and(|rows| rows.len() == k)
            && every(rows, |row| array(row).is_some_and(|row| row.len() == k) && every(row, cell))
    };
    if !square(at(value, "r"), is_stat) || !square(at(value, "N"), is_count) {
        return None;
    }
    let mut fits = Js::Null;
    if matches!(meta.get("line"), Some(Js::Bool(true))) {
        let given = at(value, "fits");
        if !array(given).is_some_and(|rows| rows.len() == k) {
            return None;
        }
        let mut rows = Vec::new();
        for (i, row) in items(given).iter().enumerate() {
            let Js::Array(row) = row else { return None };
            if row.len() != k {
                return None;
            }
            let mut cells = Vec::new();
            for (j, cell) in row.iter().enumerate() {
                if i == j || *cell == Js::Null {
                    cells.push(Js::Null);
                    continue;
                }
                let Js::Array(cell) = cell else { return None };
                let parsed: Option<Vec<Js>> = cell.iter().map(|fit| read_fit(Some(fit))).collect();
                cells.push(list(parsed?));
            }
            rows.push(list(cells));
        }
        fits = list(rows);
    }
    let variables = items(meta.get("variables"))
        .iter()
        .map(|variable| ordered(Some(variable), &["name", "decimals", "values"]).unwrap_or(Js::Null))
        .collect();
    Some(
        Obj::new()
            .set("kind", s("matrix-plot"))
            .put("layout", cloned(meta.get("layout")))
            .put("line", cloned(meta.get("line")))
            .put("groupName", cloned(meta.get("groupName")))
            .put("groupNames", cloned(meta.get("groupNames")))
            .put("groups", cloned(meta.get("groups")))
            .set("variables", list(variables))
            .put("r", cloned(at(value, "r")))
            .put("n", cloned(at(value, "N")))
            .set("fits", fits)
            .done(),
    )
}

/// `readBubble`.
pub fn read_bubble(value: Option<&Js>, meta: &Js) -> Option<Js> {
    let f = |key: &str| at(value, key);
    if !is_record(value) || !every(f("rows"), is_count) || !is_numbers(f("x")) || !is_numbers(f("y")) || !is_numbers(f("size")) {
        return None;
    }
    let n = items(f("rows")).len();
    if items(f("x")).len() != n || items(f("y")).len() != n || items(f("size")).len() != n {
        return None;
    }
    if !is_count(f("N*")) || !is_count(f("negative")) || !is_stat(f("r")) || !is_record(f("stats")) {
        return None;
    }
    let stats = |key: &str| -> Option<Js> {
        let stat = at(f("stats"), key);
        if !is_record(stat) || !["Mean", "StDev", "Minimum", "Maximum"].iter().all(|k| is_stat(at(stat, k))) {
            return None;
        }
        Some(
            Obj::new()
                .spread(meta.get(key), VARIABLE)
                .put("mean", cloned(at(stat, "Mean")))
                .put("stdev", cloned(at(stat, "StDev")))
                .put("minimum", cloned(at(stat, "Minimum")))
                .put("maximum", cloned(at(stat, "Maximum")))
                .done(),
        )
    };
    let (x, y, size) = (stats("x")?, stats("y")?, stats("size")?);
    // `meta.groups[row] ?? null`: a row's group, or null past the list.
    let pick = |list: Option<&Js>, row: f64| -> Js {
        match list {
            Some(Js::Array(items)) => items.get(row as usize).filter(|_| row < items.len() as f64).cloned().unwrap_or(Js::Null),
            _ => Js::Null,
        }
    };
    let points = items(f("rows"))
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let row = number(Some(row)).unwrap_or_default();
            let groups = meta.get("groups").filter(|groups| !is_null(Some(groups)));
            let labels = meta.get("labels").filter(|labels| !is_null(Some(labels)));
            Obj::new()
                .put("x", items(f("x")).get(i).cloned())
                .put("y", items(f("y")).get(i).cloned())
                .put("size", items(f("size")).get(i).cloned())
                .set("group", if groups.is_some() { pick(groups, row) } else { Js::Null })
                .set("label", if labels.is_some() { pick(labels, row) } else { Js::Null })
                .done()
        })
        .collect();
    Some(
        Obj::new()
            .set("kind", s("bubble-plot"))
            .set("y", y)
            .set("x", x)
            .set("size", size)
            .put("groupName", cloned(meta.get("groupName")))
            .put("groupNames", cloned(meta.get("groupNames")))
            .put("labelName", cloned(meta.get("labelName")))
            .set("points", list(points))
            .put("missing", cloned(f("N*")))
            .put("negative", cloned(f("negative")))
            .put("r", cloned(f("r")))
            .done(),
    )
}

// ---- categoryGraphs.ts ----

/// `readBarChart`.
pub fn read_bar_chart(value: Option<&Js>, meta: &Js) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let mut result = Obj::new();
    result
        .set("kind", s("bar-chart"))
        .spread(Some(meta), &["bars", "stat", "yNames", "categoryNames", "layout", "percent", "order", "labels", "decimals"]);
    for key in ["outer", "inner", "values", "percents", "n", "missing"] {
        result.put(key, cloned(at(value, key)));
    }
    let result = result.done();
    is_bar_chart_result(Some(&result)).then_some(result)
}

/// `readPieChart`.
pub fn read_pie_chart(value: Option<&Js>, meta: &Js) -> Option<Js> {
    if !is_record(value) {
        return None;
    }
    let result = Obj::new()
        .set("kind", s("pie-chart"))
        .spread(Some(meta), &["pies", "categoryName", "byName", "order", "combine", "labels", "decimals"])
        .put("charts", cloned(at(value, "pies")))
        .put("missingBy", cloned(at(value, "missing_by")))
        .done();
    is_pie_chart_result(Some(&result)).then_some(result)
}

// ---- commands.ts ----

/// `run.read(value)`: the result of the analysis `id` from the engine's output, with the meta its
/// builder gave; `None` if the output is not what the script returns.
pub fn read(id: &str, meta: &Js, value: Option<&Js>) -> Option<Js> {
    match id {
        "stat.basic.descriptive" => read_descriptive(value, Some(meta)),
        "stat.basic.graphical-summary" => read_graphical_summary(value, meta),
        "stat.basic.normality" => read_normality(value, meta),
        "stat.basic.one-z" | "stat.basic.one-t" | "stat.basic.two-t" | "stat.basic.paired-t" => read_means_test(value, meta),
        "stat.basic.one-proportion"
        | "stat.basic.two-proportions"
        | "stat.basic.one-poisson"
        | "stat.basic.two-poisson"
        | "stat.basic.one-variance"
        | "stat.basic.two-variances" => super::basic_tests::read_basic_test(meta, value),
        "stat.basic.correlation" | "stat.basic.covariance" | "stat.basic.outlier" | "stat.basic.poisson-fit" => {
            super::association::read_association(meta, value)
        }
        "stat.anova.one-way" => super::anova::read_anova(meta, value),
        "stat.anova.means" => super::anom::read_anom(meta, value),
        "stat.anova.equal-variances" => super::equal_variances::read_equal_variances(meta, value),
        "stat.quality.gage.crossed" | "stat.quality.gage.nested" => super::gage::read_gage(meta, value),
        "stat.quality.gage.run-chart" => super::gage_run::read_gage_run(meta, value),
        "stat.quality.gage.linearity-bias" => super::gage_accuracy::read_linearity(meta, value),
        "stat.quality.gage.type-1" => super::gage_accuracy::read_type1(meta, value),
        "stat.quality.gage.attribute" => super::attribute_gage::read_attribute_gage(meta, value),
        "stat.quality.gage.emp" => super::emp::read_emp(meta, value),
        "stat.dominant-cause.end-count" => super::end_count::read_end_count(meta, value),
        "stat.dominant-cause.b-vs-c" => super::end_count::read_b_vs_c(meta, value),
        "stat.dominant-cause.paired-comparisons" => super::end_count::read_search(meta, value, false),
        "stat.dominant-cause.product-process-search" => super::end_count::read_search(meta, value, true),
        // P11: the mixed effects model.
        "stat.anova.mixed" => super::mixed_model::read_mixed(meta, value),
        "stat.quality.gage.expanded" => super::gage_expanded::read_expanded(meta, value),
        // P9: Winters' method.
        "stat.time-series.winters" => super::winters::read_winters(meta, value),
        // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
        "stat.time-series.arima" | "stat.time-series.best-arima" => super::arima::read_arima(meta, value),
        "stat.time-series.dickey-fuller" => super::dickey_fuller::read_dickey_fuller(meta, value),
        // P11: Cox regression and repairable systems.
        "stat.reliability.cox" => super::cox::read_cox(meta, value),
        "stat.reliability.repairable" => super::repairable::read_repairable(meta, value),
        // P11: the distribution analysis of life data.
        "stat.reliability.distribution" => super::life_distribution::read_life_distribution(meta, value),
        // P11: accelerated life testing, regression with life data and probit analysis.
        "stat.reliability.accelerated-life" => super::accelerated_life::read_accelerated_life(id, meta, value),
        "stat.reliability.life-regression" => super::life_regression::read_life_regression(id, meta, value),
        "stat.reliability.probit" => super::probit_analysis::read_probit(id, meta, value),
        // P11: test plans, warranty analysis and the stability study.
        "stat.reliability.test-plans" => super::test_plans::read_test_plans(meta, value),
        "stat.reliability.warranty" => super::warranty::read_warranty(meta, value),
        "stat.reliability.stability" => super::stability::read_stability(meta, value),
        // P10: the Assistant's report cards.
        area if area.starts_with("assistant.") => super::assistant_card::read_card(area, meta, value),
        "stat.quality.attribute-agreement" => super::attribute_agreement::read_attribute_agreement(meta, value),
        "stat.quality.multi-vari" | "stat.quality.variability" => super::multi_vari::read_variation(meta, value),
        "stat.dominant-cause.measurement-agreement" => super::measurement_agreement::read_agreement(meta, value),
        "stat.dominant-cause.tolerance-parallelogram" => super::tolerance_parallelogram::read_parallelogram(meta, value),
        "stat.regression.fitted-line" => super::regression::read_fitted_line(meta, value),
        "stat.regression.fit" | "stat.anova.glm" => super::fit_regression::read_fit_regression(meta, value),
        // P11: MANOVA.
        "stat.anova.manova" => super::manova::read_manova(meta, value),
        "stat.multivariate.factor" => super::factor_analysis::read_factor(meta, value),
        // P12: the decision tree.
        "stat.predictive.decision-tree" => super::decision_tree::read_decision_tree(meta, value),
        "stat.multivariate.discriminant" => super::discriminant::read_discriminant(meta, value),
        // P12: the random forest.
        "stat.predictive.random-forest" => super::random_forest::read_random_forest(meta, value),
        // P12: gradient boosting.
        "stat.predictive.gradient-boosting" => super::gradient_boosting::read_gradient_boosting(meta, value),
        // P12: model comparison.
        "stat.predictive.model-comparison" => super::model_comparison::read_model_comparison(meta, value),
        "stat.multivariate.correspondence" => super::correspondence::read_correspondence(meta, value),
        "stat.regression.best-subsets" => super::best_subsets::read_best_subsets(meta, value),
        "stat.regression.binary-logistic" | "stat.regression.poisson" => super::glm::read_glm(id, meta, value),
        "stat.regression.ordinal-logistic" | "stat.regression.nominal-logistic" => {
            super::category_regression::read_category_regression(id, meta, value)
        }
        "stat.regression.optimizer" => super::optimizer::read_optimizer(meta, value),
        // P11: nonlinear, orthogonal and partial least squares regression.
        "stat.regression.nonlinear" => super::nonlinear::read_nonlinear(meta, value),
        "stat.regression.orthogonal" => super::orthogonal::read_orthogonal(meta, value),
        "stat.regression.pls" => super::partial_least_squares::read_pls(meta, value),
        "stat.doe.factorial.analyze" => super::factorial::read_factorial(meta, value),
        "stat.doe.factorial.binary" => super::binary_factorial::read_binary_factorial(meta, value),
        // P11: screening and split-plot designs.
        "stat.doe.screening.analyze" => super::screening::read_screening(meta, value),
        "stat.doe.factorial.analyze-split-plot" => super::split_plot::read_split_plot(meta, value),
        "stat.doe.response-surface.analyze" => super::response_surface::read_response_surface(meta, value),
        "stat.doe.mixture.analyze" => super::mixture::read_mixture(meta, value),
        "stat.doe.taguchi.analyze" => super::taguchi::read_taguchi(meta, value),
        "stat.control-charts.time-weighted.moving-average"
        | "stat.control-charts.time-weighted.ewma"
        | "stat.control-charts.time-weighted.cusum" => super::time_weighted::read_time_weighted(meta, value),
        "stat.control-charts.attributes.laney-p"
        | "stat.control-charts.attributes.laney-u"
        | "stat.control-charts.individuals.z-mr"
        | "stat.control-charts.subgroups.i-mr-r-s"
        | "stat.control-charts.subgroups.zone" => super::special_charts::read_special_chart(meta, value),
        "stat.control-charts.rare-events.g" | "stat.control-charts.rare-events.t" => super::rare_events::read_rare_event(meta, value),
        "stat.control-charts.multivariate.t-squared"
        | "stat.control-charts.multivariate.generalized-variance"
        | "stat.control-charts.multivariate.mewma" => super::multivariate::read_multivariate(meta, value),
        "stat.anova.main-effects" => super::factor_plots::read_factor_plots(meta, value, false),
        "stat.anova.interaction" => super::factor_plots::read_factor_plots(meta, value, true),
        "stat.tables.tally" | "stat.tables.cross-tabulation" | "stat.tables.chi-square-fit" => super::tables::read_tables(id, meta, value),
        "stat.nonparametrics.sign"
        | "stat.nonparametrics.wilcoxon"
        | "stat.nonparametrics.mann-whitney"
        | "stat.nonparametrics.kruskal-wallis"
        | "stat.nonparametrics.mood-median"
        | "stat.nonparametrics.friedman"
        | "stat.nonparametrics.runs" => super::nonparametrics::read_nonparametric(id, meta, value),
        "stat.equivalence.one-sample" | "stat.equivalence.two-sample" | "stat.equivalence.paired" | "stat.equivalence.crossover" => {
            super::equivalence::read_equivalence(meta, value)
        }
        "stat.power.estimation" => super::sample_size::read_estimation(meta, value),
        "stat.power.tolerance-intervals" => super::sample_size::read_tolerance(meta, value),
        id if id.starts_with("stat.resampling.") => super::resampling::read_resampling(meta, value),
        "stat.power.factorial" | "stat.power.plackett-burman" => super::design_power::read_design_power(meta, value),
        id if id.starts_with("stat.power.") => super::power::read_power(meta, value),
        "graph.histogram" => read_histogram(value, meta),
        "graph.boxplot" | "graph.individual-value" => read_grouped(value, meta),
        "graph.time-series" => read_time_series(value, meta),
        "graph.probability" => read_probability_plot(value, meta),
        "graph.distribution" => read_distribution_plot(value, meta),
        "graph.dotplot" => read_dotplot(value, meta),
        "graph.interval" => read_interval(value, meta),
        "graph.scatterplot" => read_scatter(value, meta),
        "graph.matrix" => read_matrix(value, meta),
        "graph.bubble" => read_bubble(value, meta),
        "graph.3d.contour" | "graph.3d.surface" | "graph.3d.wireframe" => super::surface_grid::read_surface_plot(meta, value),
        "graph.advanced.heatmap" => super::heatmap::read_heatmap(meta, value),
        "graph.builder" => super::graph_builder::read_graph_builder(meta, value),
        "graph.advanced.correlogram" => super::correlation_map::read_correlation_map(meta, value),
        "stat.tables.tabulated" => super::tabulated::read_tabulated(meta, value),
        // P10: the parallel coordinates, binned scatter and wafer plots.
        "graph.advanced.parallel" => super::parallel_plot::read_parallel_plot(meta, value),
        "graph.advanced.binned-scatterplot" => super::binned_scatter::read_binned_scatter(meta, value),
        "graph.advanced.wafer" => super::wafer::read_wafer(meta, value),
        "graph.bar" => read_bar_chart(value, meta),
        "graph.pie" => read_pie_chart(value, meta),
        "stat.quality.run-chart" => read_run_chart(value, meta),
        "stat.quality.pareto" => read_pareto(value, meta),
        "stat.quality.cause-effect" => read_cause_effect(value),
        "stat.quality.chunky-data" => read_chunky(value, meta),
        "stat.quality.capability.normal" | "stat.quality.capability.summary" => read_capability(value, meta),
        "stat.quality.capability.nonnormal"
        | "stat.quality.capability.nonparametric"
        | "stat.quality.capability.between-within"
        | "stat.quality.capability.batch"
        | "stat.quality.capability.binomial"
        | "stat.quality.capability.poisson"
        | "stat.quality.box-cox" => super::capability_more::read_capability_more(meta, value),
        // P11: distribution identification, the Johnson transformation and automated capability.
        "stat.quality.distribution-id" => super::distribution_id::read_distribution_id(meta, value),
        "stat.quality.johnson" => super::distribution_id::read_johnson(meta, value),
        "stat.quality.capability.automated" => super::capability_automated::read_automated(meta, value),
        "stat.quality.tolerance-intervals" => super::tolerance_sampling::read_tolerance_intervals(meta, value),
        "stat.quality.acceptance-sampling" => super::tolerance_sampling::read_acceptance(meta, value),
        "stat.quality.gage.vda-5" => super::vda5::read_vda5(meta, value),
        "stat.control-charts.acceptance" => super::acceptance_chart::read_acceptance_chart(meta, value),
        // P5's dominant-cause tools.
        "stat.dominant-cause.components-search" | "stat.dominant-cause.variables-search" => {
            super::dominant_search::read_search(meta, value)
        }
        "stat.dominant-cause.concentration" => super::concentration::read_concentration(meta, value),
        "stat.dominant-cause.pre-control" => super::pre_control::read_pre_control(meta, value),
        "stat.quality.oee" => super::oee::read_oee(meta, value),
        // P9: trend analysis and decomposition.
        "stat.time-series.trend" => super::trend_analysis::read_trend(meta, value),
        "stat.time-series.decomposition" => super::decomposition::read_decomposition(meta, value),
        // P9: cluster observations and cluster variables.
        "stat.multivariate.cluster-observations" | "stat.multivariate.cluster-variables" => super::cluster::read_cluster(meta, value),
        // P9: the correlograms.
        "stat.time-series.autocorrelation" => super::correlogram::read_autocorrelation(meta, value),
        "stat.time-series.partial-autocorrelation" => super::correlogram::read_partial_autocorrelation(meta, value),
        "stat.time-series.cross-correlation" => super::correlogram::read_cross_correlation(meta, value),
        // P9: principal components and item analysis.
        "stat.multivariate.principal-components" => super::principal_components::read_principal_components(meta, value),
        "stat.multivariate.item" => super::item_analysis::read_item_analysis(meta, value),
        "stat.time-series.moving-average" | "stat.time-series.single-exponential" | "stat.time-series.double-exponential" => {
            super::smoothing::read_smoothing(meta, value)
        }
        id if id.starts_with("stat.control-charts.") => read_control_chart(value, meta),
        _ => None,
    }
}

/// `finishedStatus`: done with the result, or failed if the script returned something else.
pub fn finished_status(id: &str, meta: &Js, value: Option<&Js>) -> Js {
    match read(id, meta, value) {
        Some(result) => Obj::new().set("state", s("done")).set("result", result).done(),
        None => Obj::new().set("state", s("failed")).set("reason", s("result")).set("message", s("")).done(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fields_as_javascript_does() {
        let object = Js::Object(vec![("a".to_owned(), num(1.0))]);
        let items = list(vec![num(5.0), num(6.0)]);
        assert_eq!(at(Some(&object), "a"), Some(&num(1.0)));
        assert_eq!(at(Some(&items), "1"), Some(&num(6.0)));
        assert_eq!(at(Some(&items), "01"), None);
        assert_eq!(at(Some(&items), "length"), None);
        assert_eq!(at(Some(&s("text")), "0"), None);
        let mut obj = Obj::new();
        obj.set("b", num(1.0)).set("a", num(2.0)).set("b", num(3.0)).put("a", None);
        assert_eq!(obj.done(), Js::Object(vec![("b".to_owned(), num(3.0))]));
    }
}
