//! What accelerated life testing and regression with life data share (P11): how a worksheet records
//! lives and what was still running, the tables of the units, of estimates with their intervals and
//! of chi-square checks, and the probability plots of the residuals.

use serde_json::{Value, json};
use statlab_core::life::{Base, Family};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{label, m, num, p, table};
use super::descriptive::variable_name;
use super::trend_analysis::py_list;
use super::{finite, json_text, values_of};

/// The distributions these commands take, as the settings name them.
pub const LIFE_FAMILIES: &[&str] =
    &["weibull", "lognormal", "exponential", "loglogistic", "normal", "logistic", "smallest-extreme", "largest-extreme"];

/// The most units a relation plot draws one by one.
const MOST_DRAWN: usize = 3000;

/// Where the lives are: a column of times with, if some units were still running, a column that
/// says which failed; or, for units seen only now and then, the last time each was seen working and
/// the first time it was seen failed. Alike units may share a row with their number.
#[derive(Clone, Debug, PartialEq)]
pub struct LifeColumns {
    /// Each unit's time, or the last time it was seen working (blank: it had failed by the first look).
    pub times: usize,
    /// The first time it was seen failed (blank: still working at the last look).
    pub ends: Option<usize>,
    pub status: Option<usize>,
    /// The status of a unit that failed; none for the default (`failed_by_default`).
    pub failed: Option<String>,
    pub frequency: Option<usize>,
}

/// The rows an analysis of lives uses.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct LifeRows {
    pub start: Vec<Option<f64>>,
    pub end: Vec<Option<f64>>,
    pub units: Option<Vec<f64>>,
    /// Each row's place from 0.
    pub rows: Vec<usize>,
    pub failed: Option<String>,
}

/// The status that means a failure when none is named: the larger of two numbers (1 and 0), or the
/// one word that begins like "failed" in either language.
pub fn failed_by_default(labels: &[String]) -> Option<String> {
    if !labels.is_empty() && labels.iter().all(|text| js::number(text).is_finite()) {
        return labels.iter().max_by(|a, b| js::number(a).total_cmp(&js::number(b))).cloned();
    }
    let mut words = labels.iter().filter(|text| {
        let text = text.to_lowercase();
        text == "f" || ["fail", "fall", "dead", "broke"].iter().any(|start| text.starts_with(start))
    });
    words.next().filter(|_| words.next().is_none()).cloned()
}

/// The different values of a status column.
pub fn status_labels(worksheet: &Worksheet, column: usize) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for text in values_of(worksheet, column).iter().filter_map(label) {
        if !seen.contains(&text) {
            seen.push(text);
        }
    }
    seen
}

/// The rows with a life and whatever else the model needs (`keep`).
pub(crate) fn life_rows(worksheet: &Worksheet, settings: &LifeColumns, keep: impl Fn(usize) -> bool) -> Result<LifeRows, String> {
    let times = values_of(worksheet, settings.times);
    let ends = settings.ends.map(|c| values_of(worksheet, c));
    let status = settings.status.filter(|_| settings.ends.is_none()).map(|c| values_of(worksheet, c));
    let frequency = settings.frequency.map(|c| values_of(worksheet, c));
    let failed = match (status, settings.status) {
        (Some(_), Some(column)) => {
            let labels = status_labels(worksheet, column);
            let failed = settings.failed.as_deref().map(js::trim).filter(|text| !text.is_empty()).map(str::to_owned);
            let failed = failed.or_else(|| failed_by_default(&labels)).ok_or("Say which status means that the unit failed.")?;
            if !labels.contains(&failed) {
                return Err(format!("No unit has the status {failed}, which means failed."));
            }
            Some(failed)
        }
        _ => None,
    };
    let at = |column: &[super::CellValue], i: usize| column.get(i).and_then(finite);
    let mut out = LifeRows { units: frequency.map(|_| Vec::new()), failed, ..LifeRows::default() };
    for i in 0..times.len().max(ends.map_or(0, <[_]>::len)) {
        let (start, end) = match (ends, status) {
            (Some(ends), _) => match (at(times, i), at(ends, i)) {
                (None, None) => continue,
                (Some(a), Some(b)) if a > b => {
                    return Err(format!("Row {} was seen failed before it was last seen working.", i + 1));
                }
                pair => pair,
            },
            (None, Some(status)) => match (at(times, i), status.get(i).and_then(label)) {
                (Some(t), Some(text)) => (Some(t), (out.failed.as_ref() == Some(&text)).then_some(t)),
                _ => continue,
            },
            (None, None) => match at(times, i) {
                Some(t) => (Some(t), Some(t)),
                None => continue,
            },
        };
        if !keep(i) {
            continue;
        }
        if let (Some(frequency), Some(units)) = (frequency, out.units.as_mut()) {
            let Some(n) = at(frequency, i) else { continue };
            if n < 0.0 || n.fract() != 0.0 {
                return Err("The numbers of units must be whole numbers of at least 0.".to_owned());
            }
            if n == 0.0 {
                continue;
            }
            units.push(n);
        }
        out.start.push(start);
        out.end.push(end);
        out.rows.push(i);
    }
    if out.rows.is_empty() {
        return Err("There are no rows to fit.".to_owned());
    }
    Ok(out)
}

/// A flat list of Python numbers.
pub(crate) fn py_row(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|&v| js::number_to_string(v)).collect::<Vec<_>>().join(", "))
}

/// The head of the script that both commands share: the distribution, the lives and the level.
pub(crate) fn life_head(rows: &LifeRows, family: &str, given: Option<f64>, level: f64, percents: &[f64], times: &[f64]) -> String {
    let units = match &rows.units {
        Some(units) => format!("[\n{}\n]", py_list(&units.iter().map(|&n| Some(n)).collect::<Vec<_>>())),
        None => "[1] * len(start)".to_owned(),
    };
    format!(
        "family = {}\n# Each record's start and end: the same for a failure at a known time, no end (None) while still running,\n# no start when found failed at its first look, and two times when it failed between them.\nstart = [\n{}\n]\nend = [\n{}\n]\nunits = {units}  # how many units each record stands for\ngiven = {}  # the shape (Weibull) or scale held, or None to estimate it\nlevel = {}  # of the confidence intervals\npercents = {}  # the percents failed to give the times of\ntimes = {}  # the times to give the chances of survival at\n",
        json_text(family),
        py_list(&rows.start),
        py_list(&rows.end),
        given.map_or_else(|| "None".to_owned(), js::number_to_string),
        js::number_to_string(level),
        py_row(percents),
        py_row(times),
    )
}

/// The engine's input that both commands share.
pub(crate) fn life_input(rows: &LifeRows, family: &str, given: Option<f64>, level: f64, percents: &[f64], times: &[f64]) -> Value {
    let mut input = json!({ "family": family, "start": rows.start, "end": rows.end, "level": level, "percents": percents, "times": times });
    if let Some(units) = &rows.units {
        input["weights"] = json!(units);
    }
    if let Some(given) = given {
        input["given"] = json!(given);
    }
    input
}

/// The columns' names, for the readers.
pub(crate) fn life_meta(worksheet: &Worksheet, settings: &LifeColumns, rows: &LifeRows) -> Value {
    let name = |column: Option<usize>| column.map(|c| variable_name(worksheet, c));
    json!({
        "times": variable_name(worksheet, settings.times),
        "ends": name(settings.ends),
        "status": name(settings.status.filter(|_| settings.ends.is_none())),
        "failed": rows.failed,
        "frequency": name(settings.frequency),
    })
}

/// A level as the tables' headings show it: 95.
pub(crate) fn percent_of(level: f64) -> f64 {
    js::number(&js::to_precision(100.0 * level, 12))
}

/// The heads of an interval's two ends.
pub(crate) fn ends_of(meta: &Value) -> [(Value, &'static str); 2] {
    let level = num("number", &meta["level"]);
    [(m("lstLower", &[("level", level.clone())]), "sig6"), (m("lstUpper", &[("level", level)]), "sig6")]
}

/// The distribution's name.
pub(crate) fn family_name(meta: &Value) -> Value {
    p(match meta["family"].as_str().unwrap_or_default() {
        "exponential" => "lstExponential",
        "lognormal" => "lstLognormal",
        "loglogistic" => "lstLoglogistic",
        "normal" => "lstNormal",
        "logistic" => "lstLogistic",
        "smallest-extreme" => "lstSmallest",
        "largest-extreme" => "lstLargest",
        _ => "lstWeibull",
    })
}

/// Whether the distribution is one of the logarithm of time.
pub(crate) fn of_logs(meta: &Value) -> bool {
    Family::from_id(meta["family"].as_str().unwrap_or_default()).is_some_and(Family::is_log)
}

pub(crate) fn base_of(meta: &Value) -> Base {
    Family::from_id(meta["family"].as_str().unwrap_or_default()).map_or(Base::SmallestExtreme, Family::base)
}

/// The scale of the percents on which the distribution is a straight line.
pub(crate) fn percent_scale(base: Base) -> &'static str {
    match base {
        Base::Normal => "normal",
        Base::Logistic => "logistic",
        Base::LargestExtreme => "largest",
        Base::SmallestExtreme => "smallest",
    }
}

/// A parameter's name as the tables give it.
pub(crate) fn parameter_name(name: &Value) -> Value {
    p(match name.as_str().unwrap_or_default() {
        "shape" => "lstShape",
        "location" => "lstLocation",
        _ => "lstScale",
    })
}

/// How the units ended: at a known time, still running, or seen only between looks.
pub(crate) fn units_table(caption: Value, first: Vec<(Value, &'static str)>, rows: Vec<(Vec<Value>, &Value, Value)>) -> Value {
    let seen = |counts: &Value| counts["left"].as_f64().unwrap_or(0.0) + counts["interval"].as_f64().unwrap_or(0.0);
    let between = rows.iter().any(|(_, counts, _)| seen(counts) > 0.0);
    let longest = rows.iter().any(|(_, _, longest)| !longest.is_null());
    let mut columns = first;
    columns.extend([(p("lstUnits"), "count"), (p("lstFailed"), "count")]);
    if between {
        columns.push((p("lstBetween"), "count"));
    }
    columns.push((p("lstRunning"), "count"));
    if longest {
        columns.push((p("lstLongest"), "sig6"));
    }
    let rows = rows
        .into_iter()
        .map(|(mut row, counts, last)| {
            row.extend([counts["units"].clone(), counts["failures"].clone()]);
            if between {
                row.push(json!(seen(counts)));
            }
            row.push(counts["right"].clone());
            if longest {
                row.push(last);
            }
            row
        })
        .collect();
    table(caption, &columns, rows)
}

/// The model's checks: name, degrees of freedom, chi-square, p.
pub(crate) fn checks_table(rows: Vec<(Value, &Value)>) -> Option<Value> {
    let rows: Vec<Vec<Value>> = rows
        .into_iter()
        .filter(|(_, test)| test.is_object())
        .map(|(name, test)| vec![name, test["df"].clone(), test["chi"].clone(), test["p"].clone()])
        .collect();
    (!rows.is_empty()).then(|| {
        table(p("lstChecksCaption"), &[(p("lstCheck"), "text"), (p("lstDf"), "count"), (p("lstChi"), "fixed2"), (p("lstP"), "p")], rows)
    })
}

/// A series of a stress plot; none without two places for a line or one for points.
pub(crate) fn series(name: Value, mark: &str, color: usize, points: Vec<(f64, f64)>) -> Option<Value> {
    let points: Vec<_> = points.into_iter().filter(|(x, y)| x.is_finite() && y.is_finite()).take(MOST_DRAWN).collect();
    let (xs, ys): (Vec<f64>, Vec<f64>) = points.into_iter().unzip();
    let least = if matches!(mark, "line" | "dashed") { 2 } else { 1 };
    (xs.len() >= least).then(|| json!({ "name": name, "mark": mark, "color": color, "xs": xs, "ys": ys }))
}

/// The numbers of a list, a missing one as NaN.
pub(crate) fn floats(value: &Value) -> Vec<f64> {
    value.as_array().into_iter().flatten().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect()
}

/// The line of a distribution on its probability plot: times (or logarithms' exponentials) at two
/// percents, past the points on both sides.
pub(crate) fn fitted_line(base: Base, location: f64, sigma: f64, logs: bool, points: &[f64]) -> Vec<(f64, f64)> {
    let low = points.iter().copied().fold(1.0, f64::min).max(0.01);
    let high = points.iter().copied().fold(99.0, f64::max).min(99.99);
    // Many places rather than two: a line's ends may leave the axis, whatever its scale.
    (0..=24)
        .map(|i| {
            let z = base.quantile(low / 100.0, 1.0 - low / 100.0);
            let z = z + (base.quantile(high / 100.0, 1.0 - high / 100.0) - z) * f64::from(i) / 24.0;
            let y = location + sigma * z;
            (if logs { y.exp() } else { y }, 100.0 * base.ln_cdf(z).value.exp())
        })
        .collect()
}

/// The two probability plots of the residuals: the standardized ones on the distribution's own
/// scale, and Cox and Snell's against the exponential of mean 1.
pub(crate) fn residual_plots(meta: &Value, value: &Value) -> Vec<Value> {
    let base = base_of(meta);
    let shares: Vec<f64> = floats(&value["residuals"]["p"]).iter().map(|v| 100.0 * v).collect();
    let mut plots = Vec::new();
    let mut add = |title: &str, x_title: &str, key: &str, x: &str, y: Base, xs: Vec<f64>, line: Vec<(f64, f64)>| {
        let points = series(p("lstResiduals"), "points", 0, xs.into_iter().zip(shares.iter().copied()).collect());
        let series: Vec<Value> = [points, series(p("lstModel"), "line", 0, line)].into_iter().flatten().collect();
        if series.len() == 2 {
            plots.push(json!({
                "title": p(title), "xTitle": p(x_title), "yTitle": p("lstPercent"), "key": p(key),
                "x": x, "y": percent_scale(y), "series": series,
            }));
        }
    };
    let line = fitted_line(base, 0.0, 1.0, false, &shares);
    add("lstStandardizedTitle", "lstStandardized", "lstStandardizedKey", "linear", base, floats(&value["residuals"]["standardized"]), line);
    let unit = fitted_line(Base::SmallestExtreme, 0.0, 1.0, true, &shares);
    add("lstCoxSnellTitle", "lstCoxSnell", "lstCoxSnellKey", "log", Base::SmallestExtreme, floats(&value["residuals"]["coxSnell"]), unit);
    plots
}
