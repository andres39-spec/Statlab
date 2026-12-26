//! Run charts as views (`runChartView.ts`): the chart with its median, tables of the runs about the
//! median and the runs up or down with their approximate p-values, a reading in words and a glossary.

use super::descriptive::statistic;
use super::result_strings as results;
use super::results::{RunChartResult, RunChartRow};
use super::{
    CellsRow, GlossaryEntry, ResultView, Say, ViewGraph, ViewTable, capitalized, cells_table, chart_decimal, entry, join_present, tick,
};
use crate::charts::control_chart::{ControlChartInput, ControlPanel, LineLabels, control_chart_panels};
use crate::i18n::Lang;
use statlab_data::js;
use statlab_data::regional::Regional;

/// A p-value to 3 decimals, with the region's decimal mark.
pub fn write_p(value: Option<f64>, regional: Regional) -> String {
    value.map_or_else(|| "*".to_owned(), |value| tick(value, 3.0, regional))
}

fn number(value: f64) -> String {
    js::number_to_string(value)
}

fn point_name(row: &RunChartRow, i: usize, t: Say) -> String {
    if let Some(labels) = &row.labels {
        return labels.get(i).filter(|label| !label.is_empty()).cloned().unwrap_or_else(|| "*".to_owned());
    }
    t.v(if row.grouped { results::rcPointSubgroup } else { results::ccPointObservation }, &[("i", &(i + 1).to_string())])
}

fn rows_text(row: &RunChartRow, i: usize, t: Say) -> String {
    let (first, last) = row.rows.get(i).copied().unwrap_or((f64::NAN, f64::NAN));
    if first == last {
        t.v(results::ccRow, &[("first", &number(first))])
    } else {
        t.v(results::ccRows, &[("first", &number(first)), ("last", &number(last))])
    }
}

/// `(p ?? 1) < 0.05`.
fn below(p: Option<f64>) -> bool {
    p.unwrap_or(1.0) < 0.05
}

/// The reading of one chart's two tests.
fn reading(row: &RunChartRow, regional: Regional, t: Say) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let expected = |value: f64| tick(value, 1.0, regional);
    if let Some(about) = &row.about {
        let runs = number(about.runs);
        if about.z.is_none() {
            out.push(t.t(results::rcExplainNoAbout));
        } else if below(about.clustering) {
            out.push(t.v(
                results::rcExplainClustering,
                &[("runs", &runs), ("expected", &expected(about.expected)), ("p", &write_p(about.clustering, regional))],
            ));
        } else if below(about.mixtures) {
            out.push(t.v(
                results::rcExplainMixtures,
                &[("runs", &runs), ("expected", &expected(about.expected)), ("p", &write_p(about.mixtures, regional))],
            ));
        } else {
            out.push(t.v(
                results::rcExplainAboutRandom,
                &[
                    ("runs", &runs),
                    ("expected", &expected(about.expected)),
                    ("p1", &write_p(about.clustering, regional)),
                    ("p2", &write_p(about.mixtures, regional)),
                ],
            ));
        }
        if about.longest > 1.0 {
            out.push(t.v(
                results::rcExplainLongest,
                &[("k", &number(about.longest)), ("from", &point_name(row, about.first, t)), ("to", &point_name(row, about.last, t))],
            ));
        }
        if about.on_median == 1.0 {
            out.push(t.t(results::rcExplainOnMedianOne));
        } else if about.on_median > 1.0 {
            out.push(t.v(results::rcExplainOnMedian, &[("k", &number(about.on_median))]));
        }
    }
    if let Some(updown) = &row.updown {
        let runs = number(updown.runs);
        if updown.trends.is_none() {
            out.push(t.t(results::rcExplainUpDownNone));
        } else if below(updown.trends) {
            out.push(t.v(
                results::rcExplainTrends,
                &[("runs", &runs), ("expected", &expected(updown.expected)), ("p", &write_p(updown.trends, regional))],
            ));
        } else if below(updown.oscillation) {
            out.push(t.v(
                results::rcExplainOscillation,
                &[("runs", &runs), ("expected", &expected(updown.expected)), ("p", &write_p(updown.oscillation, regional))],
            ));
        } else {
            out.push(t.v(
                results::rcExplainUpDownRandom,
                &[
                    ("runs", &runs),
                    ("expected", &expected(updown.expected)),
                    ("p1", &write_p(updown.trends, regional)),
                    ("p2", &write_p(updown.oscillation, regional)),
                ],
            ));
        }
        if updown.flat == 1.0 {
            out.push(t.t(results::rcExplainFlatOne));
        } else if updown.flat > 1.0 {
            out.push(t.v(results::rcExplainFlat, &[("k", &number(updown.flat))]));
        }
    }
    out
}

pub fn run_chart_view(result: &RunChartResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let mut graphs: Vec<ViewGraph> = Vec::new();
    let mut explain: Vec<String> = Vec::new();
    let mut about_rows: Vec<CellsRow> = Vec::new();
    let mut updown_rows: Vec<CellsRow> = Vec::new();
    let mut signal = false;
    let mut few = false;

    for (plot, row) in result.rows.iter().enumerate() {
        let title = t.v(results::rcTitle, &[("name", &row.name)]);
        let points = row.points.iter().filter(|value| value.is_some()).count();
        let Some(row_median) = row.median.filter(|_| points > 0) else {
            explain.push(t.v(results::rcExplainNoData, &[("name", &row.name)]));
            continue;
        };
        let decimals = row.decimals + if row.grouped { 2.0 } else { 0.0 };
        let write = |value: f64| tick(value, decimals, regional);
        let median = statistic(Some(row_median), row.decimals, regional);
        explain.push(t.v(results::rcExplainPoints, &[("name", &row.name), ("n", &points.to_string()), ("median", &median)]));
        if row.grouped {
            explain.push(t.t(if result.plot == "median" { results::rcExplainGroupedMedian } else { results::rcExplainGroupedMean }));
        }
        explain.extend(reading(row, regional, t));
        if row.missing == 1.0 {
            explain.push(t.t(results::explainMissingOne));
        } else if row.missing > 1.0 {
            explain.push(t.v(results::explainMissing, &[("missing", &number(row.missing))]));
        }
        let about = row.about.as_ref();
        let updown = row.updown.as_ref();
        signal = signal
            || [
                about.and_then(|a| a.clustering),
                about.and_then(|a| a.mixtures),
                updown.and_then(|u| u.trends),
                updown.and_then(|u| u.oscillation),
            ]
            .iter()
            .any(|p| p.is_some_and(|p| p < 0.05));
        few = few || points < 10;

        if let Some(about) = about {
            about_rows.push(CellsRow {
                cells: vec![
                    row.name.clone(),
                    points.to_string(),
                    median.clone(),
                    number(about.runs),
                    tick(about.expected, 3.0, regional),
                    number(about.longest),
                    write_p(about.clustering, regional),
                    write_p(about.mixtures, regional),
                ],
                values: vec![
                    None,
                    Some(points as f64),
                    Some(row_median),
                    Some(about.runs),
                    Some(about.expected),
                    Some(about.longest),
                    about.clustering,
                    about.mixtures,
                ],
            });
        }
        if let Some(updown) = updown {
            updown_rows.push(CellsRow {
                cells: vec![
                    row.name.clone(),
                    number(updown.runs),
                    tick(updown.expected, 3.0, regional),
                    number(updown.longest),
                    write_p(updown.trends, regional),
                    write_p(updown.oscillation, regional),
                ],
                values: vec![None, Some(updown.runs), Some(updown.expected), Some(updown.longest), updown.trends, updown.oscillation],
            });
        }

        let center_label = t.v(results::rcMedianLabel, &[("value", &tick(row_median, row.decimals + 2.0, regional))]);
        let tip = |i: usize, value: f64| {
            t.v(results::ccTip, &[("At", &capitalized(&point_name(row, i, t))), ("rows", &rows_text(row, i, t)), ("value", &write(value))])
        };
        let drawings = control_chart_panels(&ControlChartInput {
            title: title.clone(),
            subtitle: None,
            label: t.v(
                results::rcLabel,
                &[
                    ("title", &title),
                    ("n", &points.to_string()),
                    ("median", &median),
                    ("runs", &about.map_or_else(|| "*".to_owned(), |about| number(about.runs))),
                    ("updown", &updown.map_or_else(|| "*".to_owned(), |updown| number(updown.runs))),
                ],
            ),
            x_title: t.t(if row.grouped { results::rcSubgroup } else { results::ccObservation }),
            panels: vec![ControlPanel {
                y_title: if row.grouped {
                    t.t(if result.plot == "median" { results::rcYMedian } else { results::rcYMean })
                } else {
                    row.name.clone()
                },
                values: row.points.clone(),
                center: row.points.iter().map(|_| row.median).collect(),
                ucl: row.points.iter().map(|_| None).collect(),
                lcl: row.points.iter().map(|_| None).collect(),
                failures: row.points.iter().map(|_| Vec::new()).collect(),
                labels: LineLabels { ucl: None, center: Some(center_label), lcl: None },
                tip: &tip,
                observations: row.observations.clone(),
                levels: None,
            }],
            stages: Vec::new(),
            x_labels: row.labels.clone(),
            decimal: chart_decimal(regional),
        });
        let Some(drawing) = drawings.into_iter().next() else { continue };
        let graph = ViewGraph {
            title,
            drawing,
            parts: Vec::new(),
            key: Some(join_present(&[t.t(results::rcKey), if row.grouped { t.t(results::rcKeyObservations) } else { String::new() }])),
        };
        graphs.push(graph.as_plot(plot));
    }
    if signal {
        explain.push(t.t(results::rcExplainSignal));
    }
    if few {
        explain.push(t.t(results::rcExplainFew));
    }

    let p_title = t.t(results::rcPTitle);
    let about_head = vec![
        t.t(results::analysisVariable),
        t.t(results::rcPoints),
        t.t(results::statMedian),
        t.t(results::rcRuns),
        t.t(results::rcExpected),
        t.t(results::rcLongest),
        t.t(results::rcPClustering),
        t.t(results::rcPMixtures),
    ];
    let updown_head = vec![
        t.t(results::analysisVariable),
        t.t(results::rcRuns),
        t.t(results::rcExpected),
        t.t(results::rcLongest),
        t.t(results::rcPTrends),
        t.t(results::rcPOscillation),
    ];
    let mut tables: Vec<ViewTable> = Vec::new();
    if !about_rows.is_empty() {
        let numeric = (0..about_head.len()).map(|i| i > 0).collect();
        tables.push(ViewTable {
            caption: Some(t.t(results::rcAboutCaption)),
            table: cells_table(about_head, &about_rows, numeric),
            titles: Some(vec![
                None,
                None,
                None,
                None,
                None,
                Some(t.t(results::rcLongestTitle)),
                Some(p_title.clone()),
                Some(p_title.clone()),
            ]),
        });
    }
    if !updown_rows.is_empty() {
        let numeric = (0..updown_head.len()).map(|i| i > 0).collect();
        tables.push(ViewTable {
            caption: Some(t.t(results::rcUpDownCaption)),
            table: cells_table(updown_head, &updown_rows, numeric),
            titles: Some(vec![None, None, None, Some(t.t(results::rcLongestTitle)), Some(p_title.clone()), Some(p_title)]),
        });
    }
    let glossary: Vec<GlossaryEntry> = vec![
        entry(t.t(results::rcGlossaryAboutTerm), t.t(results::rcGlossaryAbout)),
        entry(t.t(results::rcGlossaryUpDownTerm), t.t(results::rcGlossaryUpDown)),
        entry(t.t(results::rcGlossaryClusteringTerm), t.t(results::rcGlossaryClustering)),
        entry(t.t(results::rcGlossaryTrendsTerm), t.t(results::rcGlossaryTrends)),
    ];
    ResultView { plain: Vec::new(), details: Vec::new(), tables, graphs, explain, glossary }
}
