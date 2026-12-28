//! Capability results as views (`capabilityView.ts`). The normal capability analysis: the process
//! data, the within and overall indices (with confidence intervals when asked), parts per million
//! out of specification, optional benchmark Z values and the capability histogram. The capability
//! summary adds its control charts, the latest subgroups, a normal probability plot and the
//! capability plot, stacked in one picture whose pieces a report can place on separate pages.

use super::control_chart::{DrawnPanel, Family, drawn_panel};
use super::descriptive::statistic;
use super::normality::{format_p, p_in_words, significant};
use super::result_strings as results;
use super::results::{CapabilityResult, Ppm, stat};
use super::{
    Cell, GlossaryEntry, NumberRow, ResultView, Say, TableData, ViewGraph, ViewTable, capitalized, chart_decimal, entry, number_table,
    numeric_column, text_column, tick,
};
use crate::charts::capability::{
    CapabilityHistogramInput, CapabilityPlotInput, HistogramNames, LastSubgroupsInput, PlotTexts, SpecLimits, capability_histogram,
    capability_plot, last_subgroups_plot,
};
use crate::charts::control_chart::{ControlChartInput, control_chart_panels};
use crate::charts::histogram::Bins;
use crate::charts::probability_plot::{ProbabilityPlotInput, ProbabilityScale, probability_plot_drawing};
use crate::charts::shapes::{Drawing, stack_drawings};
use crate::i18n::{Lang, Localized};
use statlab_data::format::display_number;
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

/// `METHOD`: how σ within was estimated, with and without the unbiasing constant.
fn method(method: &str) -> (Localized, Localized) {
    match method {
        "pooled" => (results::capMethodPooled, results::capMethodPooledBiased),
        "rbar" => (results::capMethodRbar, results::capMethodRbar),
        "sbar" => (results::capMethodSbar, results::capMethodSbarBiased),
        "average-mr" => (results::capMethodAverageMr, results::capMethodAverageMr),
        "median-mr" => (results::capMethodMedianMr, results::capMethodMedianMr),
        _ => (results::capMethodMssd, results::capMethodMssdBiased),
    }
}

/// The width every piece of the summary shares, so their axes line up when stacked.
const SUMMARY_WIDTH: f64 = 680.0;

fn fixed(value: Option<f64>, decimals: f64, regional: Regional) -> String {
    value.map_or_else(|| "*".to_owned(), |value| tick(value, decimals, regional))
}

fn number(value: f64) -> String {
    js::number_to_string(value)
}

/// The mean and σ within the indices use: the historical values where they were given.
fn mean_used(result: &CapabilityResult) -> Option<f64> {
    result.historical.mean.or(result.mean)
}

/// JavaScript's truthiness of `x % 1`.
fn fractional(value: f64) -> bool {
    let rest = value % 1.0;
    rest != 0.0 && !rest.is_nan()
}

/// The confidence level as a percent: whole, or to one decimal.
fn level_text(level: f64, regional: Regional) -> String {
    let percent = level * 100.0;
    tick(percent, if percent == js::round(percent) { 0.0 } else { 1.0 }, regional)
}

fn spec_text(result: &CapabilityResult, regional: Regional, t: Say) -> String {
    let lsl = result.lsl.map_or_else(String::new, |value| display_number(value, regional));
    let usl = result.usl.map_or_else(String::new, |value| display_number(value, regional));
    if result.lsl.is_some() && result.usl.is_some() {
        return t.v(results::capSpecBoth, &[("lsl", &lsl), ("usl", &usl)]);
    }
    if result.lsl.is_some() { t.v(results::capSpecLower, &[("lsl", &lsl)]) } else { t.v(results::capSpecUpper, &[("usl", &usl)]) }
}

fn tables(result: &CapabilityResult, regional: Regional, t: Say) -> Vec<ViewTable> {
    let data = |value: Option<f64>| statistic(value, result.decimals, regional);
    let spec = |value: Option<f64>| Cell { shown: value.map_or_else(|| "*".to_owned(), |value| display_number(value, regional)), value };
    let mark = |text: String, given: bool| if given && text != "*" { t.v(results::capHistorical, &[("value", &text)]) } else { text };
    let row = |name: Localized, cells: Vec<Cell>| NumberRow { name: t.t(name), cells };
    let head = vec![t.t(results::capItem), t.t(results::capValue)];
    let mut process_rows = vec![
        row(results::capLsl, vec![spec(result.lsl)]),
        row(results::capTarget, vec![spec(result.target)]),
        row(results::capUsl, vec![spec(result.usl)]),
        row(results::capSampleMean, vec![Cell { shown: data(result.mean), value: result.mean }]),
    ];
    if result.historical.mean.is_some() {
        process_rows
            .push(row(results::capHistoricalMean, vec![Cell { shown: data(result.historical.mean), value: result.historical.mean }]));
    }
    process_rows.push(row(results::capSampleN, vec![Cell { shown: number(result.n), value: Some(result.n) }]));
    process_rows.push(row(results::statNMissing, vec![Cell { shown: number(result.missing), value: Some(result.missing) }]));
    if !result.individuals {
        process_rows.push(row(results::capSubgroups, vec![Cell { shown: number(result.subgroups), value: Some(result.subgroups) }]));
    }
    process_rows.push(row(results::capStDevOverall, vec![Cell { shown: data(result.sigma.overall), value: result.sigma.overall }]));
    process_rows.push(row(
        results::capStDevWithin,
        vec![Cell { shown: mark(data(result.sigma.within), result.historical.sigma.is_some()), value: result.sigma.within }],
    ));

    // The indices, with their intervals (two-sided, or lower bounds) when asked for.
    let confidence = result.confidence.as_ref();
    let level = confidence.map_or_else(String::new, |confidence| level_text(confidence.level, regional));
    let interval_head: Vec<String> = match confidence {
        None => Vec::new(),
        Some(confidence) if confidence.sides == "two" => {
            vec![t.v(results::capLower, &[("level", &level)]), t.v(results::capUpper, &[("level", &level)])]
        }
        Some(_) => vec![t.v(results::capLowerBound, &[("level", &level)])],
    };
    let index_table = |names: &[&str]| {
        let mut head = vec![t.t(results::capIndex), t.t(results::capValue)];
        head.extend(interval_head.iter().cloned());
        let rows: Vec<NumberRow> = names
            .iter()
            .map(|&name| {
                let value = stat(&result.indices, name);
                let interval = result.intervals.as_ref().and_then(|intervals| intervals.get(name).copied().flatten());
                let ends: Vec<Option<f64>> = if interval_head.is_empty() {
                    Vec::new()
                } else if confidence.is_some_and(|confidence| confidence.sides == "two") {
                    vec![interval.and_then(|ends| ends.0), interval.and_then(|ends| ends.1)]
                } else {
                    vec![interval.and_then(|ends| ends.0)]
                };
                let cells = std::iter::once(value).chain(ends).map(|v| Cell { shown: fixed(v, 2.0, regional), value: v }).collect();
                NumberRow { name: name.to_owned(), cells }
            })
            .collect();
        number_table(head, &rows)
    };
    let mut overall_names = vec!["Pp", "PPL", "PPU", "Ppk"];
    if result.target.is_some() {
        overall_names.push("Cpm");
    }

    let ppm = |value: Option<f64>| Cell { shown: fixed(value, 2.0, regional), value };
    let ppm_row = |name: Localized, key: fn(&Ppm) -> Option<f64>| NumberRow {
        name: t.t(name),
        cells: vec![ppm(key(&result.ppm.observed)), ppm(key(&result.ppm.overall)), ppm(key(&result.ppm.within))],
    };
    let mut out = vec![
        ViewTable { caption: Some(t.t(results::capProcessData)), table: number_table(head, &process_rows), titles: None },
        ViewTable { caption: Some(t.t(results::capPotential)), table: index_table(&["Cp", "CPL", "CPU", "Cpk"]), titles: None },
        ViewTable { caption: Some(t.t(results::capOverallCapability)), table: index_table(&overall_names), titles: None },
        ViewTable {
            caption: Some(t.t(results::capPerformance)),
            table: number_table(
                vec![t.t(results::capItem), t.t(results::capObserved), t.t(results::capExpectedOverall), t.t(results::capExpectedWithin)],
                &[
                    ppm_row(results::capPpmBelow, |ppm| ppm.below),
                    ppm_row(results::capPpmAbove, |ppm| ppm.above),
                    ppm_row(results::capPpmTotal, |ppm| ppm.total),
                ],
            ),
            titles: None,
        },
    ];
    if result.z_values {
        let z = |value: Option<f64>| Cell { shown: fixed(value, 2.0, regional), value };
        out.push(ViewTable {
            caption: Some(t.t(results::capZTable)),
            table: number_table(
                vec![t.t(results::capIndex), t.t(results::capOverall), t.t(results::capWithin)],
                &[
                    row(results::capZBench, vec![z(result.z.overall.bench), z(result.z.within.bench)]),
                    row(results::capZLsl, vec![z(result.z.overall.lsl), z(result.z.within.lsl)]),
                    row(results::capZUsl, vec![z(result.z.overall.usl), z(result.z.within.usl)]),
                ],
            ),
            titles: None,
        });
    }
    if let Some(summary) = &result.summary {
        let a2 = summary.normality.a2;
        let p = format_p(summary.normality.p.as_ref(), regional);
        out.push(ViewTable {
            caption: Some(t.t(results::capNormality)),
            table: TableData {
                head: vec![t.t(results::capA2), t.t(results::normalityPValue)],
                rows: vec![vec![fixed(a2, 3.0, regional), p.clone()]],
                numeric: vec![true, true],
                sheet: Worksheet {
                    columns: vec![
                        numeric_column(&t.t(results::capA2), [a2]),
                        // As shown, so a bound stays a bound.
                        text_column(&t.t(results::normalityPValue), [p]),
                    ],
                },
            },
            titles: None,
        });
    }
    out
}

fn histogram(result: &CapabilityResult, regional: Regional, t: Say, width: Option<f64>, height: Option<f64>) -> Drawing {
    let edge = |value: f64| super::graphs::edge_text(value, result.decimals, regional);
    let data = |value: Option<f64>| statistic(value, result.decimals, regional);
    let tip =
        |low: f64, high: f64, count: f64| t.v(results::barTip, &[("low", &edge(low)), ("high", &edge(high)), ("count", &number(count))]);
    capability_histogram(&CapabilityHistogramInput {
        title: t.v(results::capHistogramTitle, &[("name", &result.name)]),
        x_title: None,
        y_title: t.t(results::frequency),
        label: t.v(
            results::capHistogramLabel,
            &[
                ("name", &result.name),
                ("n", &number(result.n)),
                ("spec", &spec_text(result, regional, t)),
                ("mean", &data(mean_used(result))),
                ("within", &data(result.sigma.within)),
                ("overall", &data(result.sigma.overall)),
                ("cpk", &fixed(stat(&result.indices, "Cpk"), 2.0, regional)),
                ("ppk", &fixed(stat(&result.indices, "Ppk"), 2.0, regional)),
            ],
        ),
        bins: Bins { edges: &result.bins.edges, counts: &result.bins.counts },
        n: result.n,
        mean: mean_used(result),
        within: result.sigma.within,
        overall: result.sigma.overall,
        spec: SpecLimits { lsl: result.lsl, usl: result.usl, target: result.target },
        names: HistogramNames {
            lsl: t.t(results::capLsl),
            usl: t.t(results::capUsl),
            target: t.t(results::capTarget),
            within: t.t(results::capWithin),
            overall: t.t(results::capOverall),
        },
        tip: &tip,
        decimal: chart_decimal(regional),
        width,
        height,
    })
}

/// The capability summary's picture, piece by piece, and the readings of its control charts.
fn summary_graph(result: &CapabilityResult, regional: Regional, t: Say) -> Option<(ViewGraph, Vec<String>)> {
    let summary = result.summary.as_ref()?;
    if result.n == 0.0 {
        return None;
    }
    let row = &summary.row;
    let family = if summary.chart == "i-mr" { Family::Individuals } else { Family::Subgroups };
    let data = |value: Option<f64>| statistic(value, result.decimals, regional);
    let title = t.v(results::capTitleSummary, &[("name", &result.name)]);
    let mut drawn: Vec<DrawnPanel> = Vec::new();
    let mut readings: Vec<String> = Vec::new();
    for panel in &row.panels {
        let panel = drawn_panel(panel, row, family, regional, t);
        if let Some(reading) = &panel.reading {
            readings.push(reading.clone());
        }
        drawn.push(panel);
    }
    let charts = control_chart_panels(&ControlChartInput {
        title: title.clone(),
        subtitle: None,
        label: String::new(),
        x_title: t.t(if family == Family::Individuals { results::ccObservation } else { results::ccSample }),
        panels: drawn.iter().map(DrawnPanel::panel).collect(),
        stages: Vec::new(),
        x_labels: row.labels.clone(),
        decimal: chart_decimal(regional),
    });

    let count = summary.last.subgroups.len();
    let last_title =
        t.v(if result.individuals { results::capLastObservations } else { results::capLastSubgroups }, &[("count", &count.to_string())]);
    let point_name = |i: f64| match &row.labels {
        Some(labels) => labels.get((i - 1.0) as usize).filter(|label| !label.is_empty()).cloned().unwrap_or_else(|| "*".to_owned()),
        None => t.v(if result.individuals { results::ccPointObservation } else { results::ccPointSample }, &[("i", &number(i))]),
    };
    let center = row.stages.first().and_then(|stage| stage.mean).or_else(|| mean_used(result));
    let last_tip = |i: f64, value: f64| {
        t.v(results::capLastTip, &[("At", &capitalized(&point_name(i))), ("value", &tick(value, result.decimals, regional))])
    };
    let last = last_subgroups_plot(&LastSubgroupsInput {
        title: last_title.clone(),
        x_title: t.t(if family == Family::Individuals { results::ccObservation } else { results::ccSample }),
        y_title: t.t(results::capValues),
        label: t.v(results::capLastLabel, &[("title", &last_title), ("mean", &data(center))]),
        first: summary.last.start + 1.0,
        subgroups: summary.last.subgroups.clone(),
        individuals: result.individuals,
        center,
        x_labels: row.labels.clone(),
        tip: &last_tip,
        decimal: chart_decimal(regional),
        width: Some(SUMMARY_WIDTH),
        height: Some(240.0),
        left_room: None,
    });

    let a2_text = fixed(summary.normality.a2, 3.0, regional);
    let p_text = format_p(summary.normality.p.as_ref(), regional);
    let probability_tip = |value: f64, percent: f64| {
        t.v(results::normalityPointTip, &[("value", &tick(value, result.decimals, regional)), ("percent", &tick(percent, 1.0, regional))])
    };
    let probability = probability_plot_drawing(&ProbabilityPlotInput {
        title: t.v(results::normalityPlotTitle, &[("name", &result.name)]),
        subtitle: t.v(results::summarySubtitle, &[("a2", &a2_text), ("p", &p_text)]),
        x_title: result.name.clone(),
        y_title: t.t(results::normalityPercent),
        label: String::new(),
        sorted: summary.sorted.clone(),
        percent: summary.percent.clone(),
        scale: ProbabilityScale::Normal,
        log_x: false,
        mean: result.mean,
        stdev: result.sigma.overall,
        line: None,
        band: false,
        tip: &probability_tip,
        decimal: chart_decimal(regional),
        width: Some(SUMMARY_WIDTH),
        height: Some(340.0),
    });

    let half = result.tolerance / 2.0;
    let mean = mean_used(result);
    let span = |sigma: Option<f64>| match (mean, sigma) {
        (Some(mean), Some(sigma)) => Some((data(Some(mean - half * sigma)), data(Some(mean + half * sigma)))),
        _ => None,
    };
    // v1 filled `capSpecBoth` with `{ low, high }`, which left its `{lsl}` and `{usl}` unfilled; now in both.
    let span_text = |sigma: Option<f64>| {
        span(sigma).map_or_else(|| "*".to_owned(), |(low, high)| t.v(results::capSpecBoth, &[("lsl", &low), ("usl", &high)]))
    };
    let interval_tip = |name: Localized, sigma: Option<f64>| {
        let ends = span(sigma);
        let low = ends.as_ref().map_or("*", |ends| ends.0.as_str()).to_owned();
        let high = ends.as_ref().map_or("*", |ends| ends.1.as_str()).to_owned();
        t.v(results::capIntervalTip, &[("name", &t.t(name)), ("low", &low), ("high", &high)])
    };
    let plot = capability_plot(&CapabilityPlotInput {
        title: t.t(results::capPlotTitle),
        label: t.v(
            results::capPlotLabel,
            &[
                ("within", &span_text(result.sigma.within)),
                ("overall", &span_text(result.sigma.overall)),
                ("spec", &spec_text(result, regional, t)),
            ],
        ),
        mean,
        within: result.sigma.within,
        overall: result.sigma.overall,
        half,
        spec: SpecLimits { lsl: result.lsl, usl: result.usl, target: result.target },
        names: PlotTexts { within: t.t(results::capWithin), overall: t.t(results::capOverall), specs: t.t(results::capSpecs) },
        tip: PlotTexts {
            within: interval_tip(results::capWithin, result.sigma.within),
            overall: interval_tip(results::capOverall, result.sigma.overall),
            specs: spec_text(result, regional, t),
        },
        decimal: chart_decimal(regional),
        width: Some(SUMMARY_WIDTH),
    });

    // The points of the control charts, the last subgroups and the probability plot (`brush::rows`).
    let mut parts = charts;
    parts.push(last.as_plot(1));
    parts.push(histogram(result, regional, t, Some(SUMMARY_WIDTH), Some(340.0)));
    parts.push(probability.as_plot(2));
    parts.push(plot);
    let label = t.v(
        results::capSummaryLabel,
        &[
            ("name", &result.name),
            ("count", &count.to_string()),
            ("a2", &a2_text),
            ("p", &p_text),
            ("cpk", &fixed(stat(&result.indices, "Cpk"), 2.0, regional)),
            ("ppk", &fixed(stat(&result.indices, "Ppk"), 2.0, regional)),
        ],
    );
    let drawing = stack_drawings(&parts, &label)?;
    let key = t.v(results::capSummaryKey, &[("half", &tick(half, if fractional(half) { 1.0 } else { 0.0 }, regional))]);
    Some((ViewGraph { title, drawing, parts, key: Some(key) }, readings))
}

fn readings(result: &CapabilityResult, regional: Regional, lang: Lang) -> Vec<String> {
    let t = Say(lang);
    let data = |value: Option<f64>| statistic(value, result.decimals, regional);
    let index = |value: Option<f64>| fixed(value, 2.0, regional);
    let cp = stat(&result.indices, "Cp");
    let cpl = stat(&result.indices, "CPL");
    let cpu = stat(&result.indices, "CPU");
    let cpk = stat(&result.indices, "Cpk");
    let ppk = stat(&result.indices, "Ppk");
    let mut out: Vec<String> = Vec::new();
    if result.n < 2.0 || result.sigma.overall.is_none() {
        return vec![t.v(results::capExplainNoData, &[("name", &result.name)])];
    }
    if result.sigma.overall == Some(0.0) {
        return vec![t.v(results::capExplainNoSpread, &[("name", &result.name)])];
    }

    // The indices: how far the nearer limit is, centering, and short against long term.
    let mut indices: Vec<String> = Vec::new();
    if let Some(cpk) = cpk {
        let lower = cpl.is_some_and(|cpl| cpu.is_none_or(|cpu| cpl <= cpu));
        indices.push(t.v(
            results::capExplainCpk,
            &[
                ("cpk", &index(Some(cpk))),
                ("limit", &t.t(if lower { results::capLsl } else { results::capUsl })),
                ("z", &fixed(Some(cpk * (result.tolerance / 2.0)), 2.0, regional)),
                ("ppk", &index(ppk)),
            ],
        ));
    } else {
        indices.push(t.t(results::capExplainNoWithin));
    }
    let mean = mean_used(result);
    match (result.lsl, result.usl) {
        (Some(lsl), Some(usl)) => {
            if let (Some(cp), Some(cpk), Some(mean)) = (cp, cpk, mean) {
                let middle = (lsl + usl) / 2.0;
                if cp - cpk <= js::max(0.05, 0.1 * cp) {
                    indices.push(t.v(results::capExplainCentered, &[("cp", &index(Some(cp)))]));
                } else {
                    indices.push(t.v(
                        results::capExplainOffCenter,
                        &[
                            ("cp", &index(Some(cp))),
                            ("offset", &data(Some((mean - middle).abs()))),
                            ("side", &t.t(if mean > middle { results::capSideUsl } else { results::capSideLsl })),
                        ],
                    ));
                }
            }
        }
        _ => indices.push(t.t(results::capExplainOneSided)),
    }
    if let (Some(cpk), Some(ppk)) = (cpk, ppk)
        && result.historical.sigma.is_none()
    {
        if ppk < 0.9 * cpk {
            indices.push(t.v(results::capExplainShifts, &[("ppk", &index(Some(ppk))), ("cpk", &index(Some(cpk)))]));
        } else if (ppk - cpk).abs() <= 0.1 * cpk {
            indices.push(t.v(results::capExplainStable, &[("ppk", &index(Some(ppk))), ("cpk", &index(Some(cpk)))]));
        }
    }
    if let Some(ppk) = ppk {
        indices.push(t.v(
            if ppk >= 1.33 { results::capExplainGood } else { results::capExplainBelow },
            &[("minimum", &fixed(Some(1.33), 2.0, regional)), ("critical", &fixed(Some(1.67), 2.0, regional))],
        ));
    }
    let interval = result.intervals.as_ref().and_then(|intervals| intervals.get("Ppk").copied().flatten());
    if let (Some(confidence), Some((Some(low), high))) = (&result.confidence, interval) {
        let level = level_text(confidence.level, regional);
        match high {
            Some(high) if confidence.sides == "two" => indices
                .push(t.v(results::capExplainInterval, &[("level", &level), ("low", &index(Some(low))), ("high", &index(Some(high)))])),
            _ => indices.push(t.v(results::capExplainBound, &[("level", &level), ("low", &index(Some(low)))])),
        }
    }
    out.push(indices.join(" "));

    // Parts per million: from the normal curve, and counted in the data.
    let mut ppm: Vec<String> = Vec::new();
    let ppm_text =
        |value: Option<f64>| value.map_or_else(|| "*".to_owned(), |value| tick(value, if value >= 100.0 { 0.0 } else { 2.0 }, regional));
    if result.ppm.overall.total.is_some() {
        ppm.push(t.v(
            results::capExplainPpm,
            &[("overall", &ppm_text(result.ppm.overall.total)), ("within", &ppm_text(result.ppm.within.total))],
        ));
    }
    let outside = js::round((result.ppm.observed.total.unwrap_or(0.0) * result.n) / 1e6);
    let n = number(result.n);
    if outside == 0.0 {
        ppm.push(t.v(results::capExplainObservedNone, &[("n", &n)]));
    } else if outside == 1.0 {
        ppm.push(t.v(results::capExplainObservedOne, &[("n", &n), ("ppm", &ppm_text(result.ppm.observed.total))]));
    } else {
        ppm.push(
            t.v(results::capExplainObserved, &[("count", &number(outside)), ("n", &n), ("ppm", &ppm_text(result.ppm.observed.total))]),
        );
    }
    out.push(ppm.join(" "));

    // How the numbers were worked out.
    let mut how: Vec<String> = Vec::new();
    if result.historical.sigma.is_none() && result.sigma.within.is_some() {
        let (unbiased, biased) = method(&result.method);
        let text = t.v(
            if result.unbiased { unbiased } else { biased },
            &[("d2", &fixed(Some(1.128), 3.0, regional)), ("d4", &fixed(Some(0.954), 3.0, regional))],
        );
        how.push(t.v(results::capExplainMethod, &[("sigma", &data(result.sigma.within)), ("method", &text)]));
    }
    if result.historical.mean.is_some() || result.historical.sigma.is_some() {
        how.push(t.t(results::capExplainHistorical));
    }
    if result.tolerance != 6.0 {
        how.push(t.v(
            results::capExplainTolerance,
            &[("k", &tick(result.tolerance, if fractional(result.tolerance) { 2.0 } else { 0.0 }, regional))],
        ));
    }
    if result.missing == 1.0 {
        how.push(t.t(results::explainMissingOne));
    } else if result.missing > 1.0 {
        how.push(t.v(results::explainMissing, &[("missing", &number(result.missing))]));
    }
    match result.summary.as_ref().and_then(|summary| summary.normality.p.as_ref()) {
        Some(p) => how.push(t.v(
            if significant(p) { results::capExplainNotNormal } else { results::capExplainNormal },
            &[("p", &p_in_words(p, regional, lang))],
        )),
        None if result.summary.is_none() => how.push(t.t(results::capExplainAssumptions)),
        None => {}
    }
    if !how.is_empty() {
        out.push(how.join(" "));
    }
    out
}

pub fn capability_view(result: &CapabilityResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let mut graphs: Vec<ViewGraph> = Vec::new();
    let mut explain: Vec<String> = Vec::new();
    if result.analysis == "summary" {
        if let Some((graph, readings)) = summary_graph(result, regional, t) {
            graphs.push(graph);
            explain.push(std::iter::once(t.t(results::capExplainChartsFirst)).chain(readings).collect::<Vec<_>>().join(" "));
        }
    } else if result.n > 0.0 {
        let title = t.v(results::capHistogramTitle, &[("name", &result.name)]);
        graphs.push(ViewGraph {
            title,
            drawing: histogram(result, regional, t, None, None),
            parts: Vec::new(),
            key: Some(t.t(results::capHistogramKey)),
        });
    }
    explain.extend(readings(result, regional, lang));

    let mut glossary: Vec<GlossaryEntry> = vec![
        entry("Cp".to_owned(), t.t(results::capGlossaryCp)),
        entry("Cpk".to_owned(), t.t(results::capGlossaryCpk)),
        entry("Pp, Ppk".to_owned(), t.t(results::capGlossaryPp)),
    ];
    if result.target.is_some() {
        glossary.push(entry("Cpm".to_owned(), t.t(results::capGlossaryCpm)));
    }
    glossary.push(entry("PPM".to_owned(), t.t(results::capGlossaryPpm)));
    glossary.push(entry(t.t(results::capStDevWithin), t.t(results::capGlossaryWithin)));
    glossary.push(entry(t.t(results::capStDevOverall), t.t(results::capGlossaryOverall)));
    if result.z_values {
        glossary.push(entry(t.t(results::capZBench), t.t(results::capGlossaryZ)));
    }
    if result.confidence.is_some() {
        glossary.push(entry(t.t(results::glossaryCiTerm), t.t(results::capGlossaryCi)));
    }
    if result.summary.is_some() {
        glossary.push(entry(t.t(results::ccGlossaryLimitsTerm), t.t(results::ccGlossaryLimits)));
        glossary.push(entry("A²".to_owned(), t.t(results::glossaryAd)));
    }
    ResultView { plain: Vec::new(), details: Vec::new(), tables: tables(result, regional, t), graphs, explain, glossary }
}

/// In plain words and The details: does the process fit inside the spec, by how much, and what next.
pub fn story(result: &CapabilityResult, regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    use super::plain::{chance, cutoff, join, m, p, share};
    use serde_json::Value;
    let s = |text: String| Value::String(text);
    let data = |value: Option<f64>| s(statistic(value, result.decimals, regional));
    let index = |value: Option<f64>| s(fixed(value, 2.0, regional));
    let spec = |value: Option<f64>| s(value.map_or_else(String::new, |value| display_number(value, regional)));
    let name = || s(result.name.clone());
    let k = s(tick(result.tolerance, if fractional(result.tolerance) { 2.0 } else { 0.0 }, regional));
    let mut details = vec![m("detailsCap", &[("k", k)])];
    let what = match (result.lsl, result.usl) {
        (Some(_), Some(_)) => m("plainCapWhatBoth", &[("lsl", spec(result.lsl)), ("usl", spec(result.usl))]),
        (Some(_), None) => m("plainCapWhatLower", &[("lsl", spec(result.lsl))]),
        _ => m("plainCapWhatUpper", &[("usl", spec(result.usl))]),
    };
    let mut plain = vec![what];
    let rendered = |plain: &[Value], details: &[Value]| {
        (super::test_result::render(plain, 0.0, regional, lang), super::test_result::render(details, 0.0, regional, lang))
    };
    if result.n < 2.0 || result.sigma.overall.is_none() {
        plain.push(m("plainCapNoData", &[("name", name())]));
        return rendered(&plain, &details);
    }
    if result.sigma.overall == Some(0.0) {
        plain.push(m("plainCapNoSpread", &[("name", name())]));
        return rendered(&plain, &details);
    }
    let pp = stat(&result.indices, "Pp");
    let cpk = stat(&result.indices, "Cpk");
    let ppk = stat(&result.indices, "Ppk");
    let mut said = vec![m(
        "plainCapSpread",
        &[("n", s(number(result.n))), ("name", name()), ("mean", data(result.mean)), ("sd", data(result.sigma.overall))],
    )];
    if result.missing == 1.0 {
        said.push(p("plainSumMissingOne"));
    } else if result.missing > 1.0 {
        said.push(m("plainSumMissing", &[("count", s(number(result.missing)))]));
    }
    if result.historical.mean.is_some() || result.historical.sigma.is_some() {
        said.push(p("plainCapGiven"));
    }
    plain.push(join(said));
    let mut off_center = false;
    if let Some(ppk) = ppk {
        let mut said = vec![m("plainCapScore", &[("ppk", index(Some(ppk)))])];
        said.push(p(if ppk >= 1.33 {
            "plainCapGood"
        } else if ppk >= 1.0 {
            "plainCapShort"
        } else {
            "plainCapPoor"
        }));
        // The score told is Ppk, so centered it would be Pp (Cp and Cpk tell the same of the
        // within-subgroup spread, which can differ).
        if let (Some(lsl), Some(usl), Some(pp), Some(mean)) = (result.lsl, result.usl, pp, mean_used(result)) {
            let middle = (lsl + usl) / 2.0;
            if pp - ppk > js::max(0.05, 0.1 * pp) {
                off_center = true;
                said.push(m(
                    "plainCapOffCenter",
                    &[
                        ("offset", data(Some((mean - middle).abs()))),
                        ("side", p(if mean > middle { "plainCapUpperEnd" } else { "plainCapLowerEnd" })),
                        ("pp", index(Some(pp))),
                    ],
                ));
            }
        }
        if let Some(cpk) = cpk
            && result.historical.sigma.is_none()
            && ppk < 0.9 * cpk
        {
            said.push(m("plainCapShifts", &[("ppk", index(Some(ppk))), ("cpk", index(Some(cpk)))]));
        }
        let interval = result.intervals.as_ref().and_then(|intervals| intervals.get("Ppk").copied().flatten());
        if let (Some(confidence), Some((Some(low), high))) = (&result.confidence, interval) {
            match high {
                Some(high) if confidence.sides == "two" => said.push(m(
                    "plainCapInterval",
                    &[("low", index(Some(low))), ("high", index(Some(high))), ("share", share(confidence.level))],
                )),
                _ => said.push(m("plainCapBound", &[("low", index(Some(low))), ("share", share(confidence.level))])),
            }
        }
        plain.push(join(said));
        details
            .push(m("detailsCapHere", &[("ppk", index(Some(ppk))), ("mean", data(mean_used(result))), ("sd", data(result.sigma.overall))]));
    }

    let ppm_text =
        |value: Option<f64>| s(value.map_or_else(|| "*".to_owned(), |value| tick(value, if value >= 100.0 { 0.0 } else { 2.0 }, regional)));
    let mut said = Vec::new();
    match result.ppm.overall.total {
        // Below 0.005 a million the two decimals would read 0.00: say "fewer than 0.01" instead.
        Some(total) if total < 0.005 => said.push(m("plainCapPpmTiny", &[("ppm", s(tick(0.01, 2.0, regional)))])),
        Some(_) => said.push(m("plainCapPpm", &[("ppm", ppm_text(result.ppm.overall.total))])),
        None => {}
    }
    let outside = js::round((result.ppm.observed.total.unwrap_or(0.0) * result.n) / 1e6);
    let n = s(number(result.n));
    said.push(match outside {
        0.0 => m("plainCapObservedNone", &[("n", n)]),
        1.0 => m("plainCapObservedOne", &[("n", n)]),
        _ => m("plainCapObserved", &[("count", s(number(outside))), ("n", n)]),
    });
    plain.push(join(said));

    let mut said = Vec::new();
    match &result.summary {
        Some(summary) => {
            if let Some(p_value) = &summary.normality.p {
                said.push(if significant(p_value) {
                    if p_value.bound.as_deref() == Some("<") {
                        m("plainCapNotBellBelow", &[("chance", cutoff(p_value.value))])
                    } else {
                        m("plainCapNotBell", &[("chance", chance(p_value.value))])
                    }
                } else {
                    p("plainCapBell")
                });
            }
            let fails = super::control_chart::failing_points(&summary.row);
            said.push(match fails {
                0 => p("plainCapSteady"),
                1 => p("plainCapUnsteadyOne"),
                _ => m("plainCapUnsteady", &[("count", s(fails.to_string()))]),
            });
        }
        None => said.push(p("plainCapAssume")),
    }
    if result.n > 0.0 && result.n < 30.0 {
        said.push(m("plainCapFew", &[("n", s(number(result.n)))]));
    }
    said.push(p(if ppk.is_some_and(|ppk| ppk >= 1.33) {
        "plainCapNextGood"
    } else if off_center {
        "plainCapNextCenter"
    } else {
        "plainCapNextSpread"
    }));
    plain.push(join(said));
    rendered(&plain, &details)
}
