//! The Graph menu's core graphs as views (`graphsView.ts`): a small table of the numbers behind each
//! graph, the graphs, a reading in words and a glossary.

use super::descriptive::statistic;
use super::result_strings as results;
use super::results::{GroupRow, GroupedResult, HistogramResult, HistogramRow, TimeSeriesResult};
use super::{
    Cell, NamedRow, ResultView, Say, ViewGraph, ViewTable, chart_decimal, entry, join_present, list_separator, named_table, tick, with_mark,
};
use crate::charts::groups::{GroupFrameInput, PointGroup, VerticalBox, boxplot_drawing, individual_value_drawing};
use crate::charts::histogram::{Bins, HistogramInput, NormalFit, histogram_drawing};
use crate::charts::shapes::Drawing;
use crate::charts::time_series::{TimeSeriesInput, TimeSeriesLine, time_series_drawing};
use crate::i18n::Lang;
use crate::i18n::strings as ui;
use statlab_data::js;
use statlab_data::regional::Regional;

/// Numbers as the region writes them: statistics with two more decimals than the data, values as recorded.
pub(super) fn data(value: Option<f64>, decimals: f64, regional: Regional) -> String {
    value.map_or("*".to_owned(), |value| tick(value, decimals, regional))
}

pub(super) fn count(value: f64) -> Cell {
    Cell { shown: js::number_to_string(value), value: Some(value) }
}

pub(super) fn cell(value: Option<f64>, decimals: f64, regional: Regional) -> Cell {
    Cell { shown: statistic(value, decimals, regional), value }
}

/// A list of values for a sentence, at most five.
fn listed(values: &[f64], decimals: f64, regional: Regional) -> String {
    let text = values.iter().take(5).map(|&value| tick(value, decimals, regional)).collect::<Vec<_>>().join(list_separator(regional));
    if values.len() > 5 { format!("{text} …") } else { text }
}

pub(super) fn missing_sentence(missing: f64, t: Say) -> Vec<String> {
    if missing == 1.0 {
        vec![t.t(results::explainMissingOne)]
    } else if missing > 1.0 {
        vec![t.v(results::explainMissing, &[("missing", &js::number_to_string(missing))])]
    } else {
        Vec::new()
    }
}

/// `[...new Set(names)]`: each once, in the order first seen.
pub(super) fn distinct(names: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in names {
        if !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

// ——— Histogram ———

pub(super) fn edge_text(value: f64, decimals: f64, regional: Regional) -> String {
    let text = js::number_to_string(js::number(&js::to_fixed(value, js::min(10.0, decimals + 2.0) as usize)));
    with_mark(text, regional)
}

fn tallest(row: &HistogramRow) -> usize {
    let mut best = 0;
    for (i, &count) in row.bins.counts.iter().enumerate() {
        if count > row.bins.counts[best] {
            best = i;
        }
    }
    best
}

pub fn histogram_view(result: &HistogramResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let stat = |value: Option<f64>, decimals: f64| statistic(value, decimals, regional);
    let head = vec![
        t.t(results::graphVariable),
        t.t(results::statN),
        t.t(results::statNMissing),
        t.t(results::statMean),
        t.t(results::statStDev),
        t.t(results::summarySkewness),
    ];
    let rows: Vec<NamedRow> = result
        .rows
        .iter()
        .map(|row| NamedRow {
            names: vec![row.name.clone()],
            cells: vec![
                count(row.n),
                count(row.missing),
                cell(row.mean, row.decimals, regional),
                cell(row.stdev, row.decimals, regional),
                Cell { shown: row.skewness.map_or("*".to_owned(), |skewness| tick(skewness, 4.0, regional)), value: row.skewness },
            ],
        })
        .collect();
    let table_data = named_table(head, 1, &rows);
    let mut graphs: Vec<ViewGraph> = Vec::new();
    let mut explain: Vec<String> = Vec::new();
    for row in &result.rows {
        let edge = |value: f64| edge_text(value, row.decimals, regional);
        if row.n == 0.0 || row.bins.counts.is_empty() {
            explain.push(t.v(results::graphExplainEmpty, &[("name", &row.name)]));
            continue;
        }
        let (edges, counts) = (&row.bins.edges, &row.bins.counts);
        let top = tallest(row);
        let fit = match (row.mean, row.stdev) {
            (Some(mean), Some(stdev)) if result.fit && stdev > 0.0 => Some(NormalFit { mean, stdev, n: row.n }),
            _ => None,
        };
        let title = t.v(results::histogramTitle, &[("name", &row.name)]);
        let n = js::number_to_string(row.n);
        let at = |i: usize| edges.get(i).copied().unwrap_or(f64::NAN);
        let vars: Vec<(&str, String)> = vec![
            ("name", row.name.clone()),
            ("n", n.clone()),
            ("bars", counts.len().to_string()),
            ("width", edge(at(1) - at(0))),
            ("low", edge(at(0))),
            ("high", edge(edges.last().copied().unwrap_or(f64::NAN))),
            ("barLow", edge(at(top))),
            ("barHigh", edge(at(top + 1))),
            ("count", js::number_to_string(counts[top])),
        ];
        let vars: Vec<(&str, &str)> = vars.iter().map(|(name, value)| (*name, value.as_str())).collect();
        let tip = |low: f64, high: f64, count: f64| {
            t.v(results::barTip, &[("low", &edge(low)), ("high", &edge(high)), ("count", &js::number_to_string(count))])
        };
        let drawing = histogram_drawing(&HistogramInput {
            title: title.clone(),
            subtitle: fit.as_ref().map(|fit| {
                t.v(
                    results::normalityPlotSubtitle,
                    &[("mean", &stat(Some(fit.mean), row.decimals)), ("stdev", &stat(Some(fit.stdev), row.decimals)), ("n", &n)],
                )
            }),
            x_title: Some(row.name.clone()),
            y_title: t.t(results::frequency),
            label: t.v(results::histogramLabel, &vars),
            bins: Bins { edges, counts },
            fit: fit.as_ref().map(|fit| NormalFit { mean: fit.mean, stdev: fit.stdev, n: fit.n }),
            curve: None,
            tip: &tip,
            decimal: chart_decimal(regional),
            width: None,
            height: None,
        });
        let key = join_present(&[t.t(results::histogramKey), if fit.is_some() { t.t(results::histogramKeyFit) } else { String::new() }]);
        graphs.push(ViewGraph { title, drawing, parts: Vec::new(), key: Some(key) });
        let mut sentences = match row.mean {
            Some(mean) if row.stdev == Some(0.0) => {
                vec![t.v(results::histogramExplainSame, &[("n", &n), ("name", &row.name), ("value", &tick(mean, row.decimals, regional))])]
            }
            _ => vec![t.v(results::histogramExplain, &vars)],
        };
        sentences.extend(missing_sentence(row.missing, t));
        if let Some(fit) = &fit {
            sentences.push(t.v(
                results::histogramExplainFit,
                &[("mean", &stat(Some(fit.mean), row.decimals)), ("stdev", &stat(Some(fit.stdev), row.decimals))],
            ));
        }
        if let Some(skewness) = row.skewness.filter(|_| row.n >= 10.0) {
            let skew = tick(skewness, 2.0, regional);
            if skewness > 0.5 {
                sentences.push(t.v(results::summaryExplainSkewRight, &[("skew", &skew)]));
            } else if skewness < -0.5 {
                sentences.push(t.v(results::summaryExplainSkewLeft, &[("skew", &skew)]));
            }
        }
        if row.n < 20.0 && row.stdev != Some(0.0) {
            sentences.push(t.t(results::histogramExplainFew));
        }
        explain.push(sentences.join(" "));
    }
    let mut glossary = vec![entry(t.t(results::glossaryBarTerm), t.t(results::glossaryBar))];
    if result.fit {
        glossary.push(entry(t.t(results::glossaryNormalCurveTerm), t.t(results::glossaryNormalCurve)));
    }
    glossary.push(entry(t.t(results::summarySkewness), t.t(results::glossarySkewness)));
    ResultView {
        plain: Vec::new(),
        details: Vec::new(),
        tables: vec![ViewTable {
            table: table_data,
            titles: Some(vec![
                None,
                Some(t.t(results::statNTitle)),
                Some(t.t(results::statNMissingTitle)),
                None,
                Some(t.t(results::statStDevTitle)),
            ]),
            caption: None,
        }],
        graphs,
        explain,
        glossary,
    }
}

// ——— Boxplot and individual value plot ———

/// What names a box: its variable, or its group when the graph is of one variable by group.
fn box_name(row: &GroupRow) -> String {
    match &row.group {
        None => row.variable.clone(),
        Some(group) => format!("{}, {group}", row.variable),
    }
}

fn axis_label(row: &GroupRow) -> String {
    row.group.clone().unwrap_or_else(|| row.variable.clone())
}

/// The graphs: one for all variables side by side, or one per variable, by group.
fn graph_sets(result: &GroupedResult) -> Vec<(Option<String>, Vec<&GroupRow>)> {
    if result.group_name.is_none() {
        return vec![(None, result.rows.iter().collect())];
    }
    distinct(result.rows.iter().map(|row| row.variable.clone()))
        .into_iter()
        .map(|variable| {
            let rows = result.rows.iter().filter(|row| row.variable == variable).collect();
            (Some(variable), rows)
        })
        .collect()
}

fn value_range(rows: &[&GroupRow]) -> Option<(f64, f64)> {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for row in rows {
        if let Some(minimum) = row.minimum {
            lo = js::min(lo, minimum);
        }
        if let Some(maximum) = row.maximum {
            hi = js::max(hi, maximum);
        }
    }
    (lo <= hi).then_some((lo, hi))
}

/// `groupedView`; `box_plot` for a boxplot, else an individual value plot.
pub fn grouped_view(result: &GroupedResult, box_plot: bool, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let stat = |value: Option<f64>, decimals: f64| statistic(value, decimals, regional);
    let grouped = result.group_name.is_some();
    let group_name = result.group_name.clone().unwrap_or_default();
    let names = if grouped { vec![t.t(results::graphVariable), group_name.clone()] } else { vec![t.t(results::graphVariable)] };
    let mut head = names.clone();
    if box_plot {
        head.extend([
            t.t(results::statN),
            t.t(results::statNMissing),
            t.t(results::statMinimum),
            t.t(results::statQ1),
            t.t(results::statMedian),
            t.t(results::statQ3),
            t.t(results::statMaximum),
            t.t(results::graphIqr),
            t.t(results::graphOutliers),
        ]);
    } else {
        head.extend([
            t.t(results::statN),
            t.t(results::statNMissing),
            t.t(results::statMean),
            t.t(results::statStDev),
            t.t(results::statMinimum),
            t.t(results::statMedian),
            t.t(results::statMaximum),
        ]);
    }
    let rows: Vec<NamedRow> = result
        .rows
        .iter()
        .map(|row| {
            let d = row.decimals;
            let iqr = match (row.q1, row.q3) {
                (Some(q1), Some(q3)) => Some(q3 - q1),
                _ => None,
            };
            let c = |value| cell(value, d, regional);
            let cells = if box_plot {
                vec![
                    count(row.n),
                    count(row.missing),
                    c(row.minimum),
                    c(row.q1),
                    c(row.median),
                    c(row.q3),
                    c(row.maximum),
                    c(iqr),
                    count(row.outliers.len() as f64),
                ]
            } else {
                vec![count(row.n), count(row.missing), c(row.mean), c(row.stdev), c(row.minimum), c(row.median), c(row.maximum)]
            };
            NamedRow {
                names: if grouped { vec![row.variable.clone(), row.group.clone().unwrap_or_default()] } else { vec![row.variable.clone()] },
                cells,
            }
        })
        .collect();
    let table_data = named_table(head, names.len(), &rows);
    let mut titles: Vec<Option<String>> = names.iter().map(|_| None).collect();
    titles.extend([Some(t.t(results::statNTitle)), Some(t.t(results::statNMissingTitle))]);
    if box_plot {
        titles.extend([
            None,
            Some(t.t(results::statQ1Title)),
            None,
            Some(t.t(results::statQ3Title)),
            None,
            Some(t.t(results::graphIqrTitle)),
        ]);
    } else {
        titles.extend([None, Some(t.t(results::statStDevTitle))]);
    }

    let mut graphs: Vec<ViewGraph> = Vec::new();
    for (plot, (variable, set)) in graph_sets(result).into_iter().enumerate() {
        let Some((lo, hi)) = value_range(&set) else { continue };
        let variables = distinct(set.iter().map(|row| row.variable.clone()));
        let name = variable.clone().unwrap_or_else(|| variables.join(", "));
        let title = if grouped {
            t.v(if box_plot { results::boxplotTitleBy } else { results::ivpTitleBy }, &[("name", &name), ("group", &group_name)])
        } else {
            t.v(if box_plot { results::boxplotTitle } else { results::ivpTitle }, &[("name", &name)])
        };
        let frame_input = |label: String| GroupFrameInput {
            title: title.clone(),
            subtitle: None,
            x_title: grouped.then(|| group_name.clone()),
            y_title: Some(if variables.len() == 1 { variables[0].clone() } else { t.t(results::graphData) }),
            label,
            labels: set.iter().map(|row| axis_label(row)).collect(),
            lo,
            hi,
            decimal: chart_decimal(regional),
        };
        let mean_tip = |row: &GroupRow| t.v(results::meanTip, &[("name", &box_name(row)), ("mean", &stat(row.mean, row.decimals))]);
        let drawing: Drawing = if box_plot {
            let outlier_tips: Vec<Box<dyn Fn(f64) -> String + '_>> = set
                .iter()
                .map(|row| {
                    Box::new(move |value: f64| t.v(results::outlierTip, &[("value", &data(Some(value), row.decimals, regional))]))
                        as Box<dyn Fn(f64) -> String + '_>
                })
                .collect();
            let boxes: Vec<Option<VerticalBox>> = set
                .iter()
                .zip(&outlier_tips)
                .map(|(row, outlier_tip)| {
                    let (Some(q1), Some(median), Some(q3), Some(low), Some(high)) = (row.q1, row.median, row.q3, row.low, row.high) else {
                        return None;
                    };
                    Some(VerticalBox {
                        q1,
                        median,
                        q3,
                        low,
                        high,
                        mean: if result.show_mean { row.mean } else { None },
                        outliers: row.outliers.clone(),
                        tip: t.v(
                            results::boxTip,
                            &[
                                ("name", &box_name(row)),
                                ("n", &js::number_to_string(row.n)),
                                ("q1", &stat(row.q1, row.decimals)),
                                ("median", &stat(row.median, row.decimals)),
                                ("q3", &stat(row.q3, row.decimals)),
                            ],
                        ),
                        outlier_tip: outlier_tip.as_ref(),
                        mean_tip: mean_tip(row),
                    })
                })
                .collect();
            let parts: Vec<String> = set
                .iter()
                .filter(|row| row.median.is_some())
                .map(|row| {
                    t.v(
                        results::boxLabelPart,
                        &[
                            ("name", &axis_label(row)),
                            ("median", &stat(row.median, row.decimals)),
                            ("q1", &stat(row.q1, row.decimals)),
                            ("q3", &stat(row.q3, row.decimals)),
                            ("low", &data(row.low, row.decimals, regional)),
                            ("high", &data(row.high, row.decimals, regional)),
                            ("outliers", &row.outliers.len().to_string()),
                        ],
                    )
                })
                .collect();
            boxplot_drawing(&frame_input(format!("{title}. {}.", parts.join("; "))), &boxes)
        } else {
            let tips: Vec<Box<dyn Fn(f64) -> String + '_>> = set
                .iter()
                .map(|row| {
                    Box::new(move |value: f64| {
                        t.v(results::valueTip, &[("name", &box_name(row)), ("value", &data(Some(value), row.decimals, regional))])
                    }) as Box<dyn Fn(f64) -> String + '_>
                })
                .collect();
            let groups: Vec<PointGroup> = set
                .iter()
                .zip(&tips)
                .map(|(row, tip)| PointGroup {
                    values: row.values.clone().unwrap_or_default(),
                    mean: if result.show_mean { row.mean } else { None },
                    tip: tip.as_ref(),
                    mean_tip: mean_tip(row),
                })
                .collect();
            let parts: Vec<String> = set
                .iter()
                .filter(|row| row.n > 0.0)
                .map(|row| {
                    t.v(
                        results::ivpLabelPart,
                        &[
                            ("name", &axis_label(row)),
                            ("n", &js::number_to_string(row.n)),
                            ("min", &data(row.minimum, row.decimals, regional)),
                            ("max", &data(row.maximum, row.decimals, regional)),
                            ("mean", &stat(row.mean, row.decimals)),
                        ],
                    )
                })
                .collect();
            individual_value_drawing(&frame_input(format!("{title}. {}.", parts.join("; "))), &groups)
        };
        let key = join_present(&[
            t.t(if box_plot { results::boxplotKey } else { results::ivpKey }),
            if result.show_mean { t.t(results::graphMeanKey) } else { String::new() },
        ]);
        graphs.push(ViewGraph { title, drawing, parts: Vec::new(), key: Some(key) }.as_plot(plot));
    }

    ResultView {
        plain: Vec::new(),
        details: Vec::new(),
        tables: vec![ViewTable { table: table_data, titles: Some(titles), caption: None }],
        graphs,
        explain: grouped_explain(result, box_plot, regional, lang),
        glossary: grouped_glossary(box_plot, lang),
    }
}

/// A paragraph per graph: each box or group in a sentence (up to 12), then how they compare.
fn grouped_explain(result: &GroupedResult, box_plot: bool, regional: Regional, lang: Lang) -> Vec<String> {
    let t = Say(lang);
    let stat = |value: Option<f64>, decimals: f64| statistic(value, decimals, regional);
    graph_sets(result)
        .into_iter()
        .map(|(_, set)| {
            let mut sentences: Vec<String> = Vec::new();
            let present: Vec<&GroupRow> = set.iter().copied().filter(|row| row.n > 0.0).collect();
            for row in if set.len() <= 12 { set.as_slice() } else { &[] } {
                let name = box_name(row);
                if row.n == 0.0 {
                    sentences.push(t.v(results::graphExplainEmpty, &[("name", &name)]));
                    continue;
                }
                if box_plot {
                    if row.n < 5.0 {
                        sentences.push(t.v(results::boxExplainFew, &[("name", &name), ("n", &js::number_to_string(row.n))]));
                    } else {
                        sentences.push(t.v(
                            results::boxExplain,
                            &[
                                ("name", &name),
                                ("median", &stat(row.median, row.decimals)),
                                ("q1", &stat(row.q1, row.decimals)),
                                ("q3", &stat(row.q3, row.decimals)),
                                ("low", &data(row.low, row.decimals, regional)),
                                ("high", &data(row.high, row.decimals, regional)),
                            ],
                        ));
                    }
                } else if row.n == 1.0 {
                    sentences.push(t.v(results::ivpExplainOne, &[("name", &name), ("value", &data(row.minimum, row.decimals, regional))]));
                } else {
                    sentences.push(t.v(
                        results::ivpExplain,
                        &[
                            ("name", &name),
                            ("n", &js::number_to_string(row.n)),
                            ("min", &data(row.minimum, row.decimals, regional)),
                            ("max", &data(row.maximum, row.decimals, regional)),
                            ("mean", &stat(row.mean, row.decimals)),
                        ],
                    ));
                }
                sentences.extend(missing_sentence(row.missing, t));
            }
            if box_plot {
                let outliers: Vec<(f64, f64)> =
                    set.iter().flat_map(|row| row.outliers.iter().map(|&value| (value, row.decimals))).collect();
                if !outliers.is_empty() {
                    let decimals = outliers.iter().fold(f64::NEG_INFINITY, |most, o| js::max(most, o.1));
                    let values = listed(&outliers.iter().map(|o| o.0).collect::<Vec<_>>(), decimals, regional);
                    sentences.push(if outliers.len() == 1 {
                        t.v(results::summaryExplainOutliersOne, &[("values", &values)])
                    } else {
                        t.v(results::summaryExplainOutliers, &[("count", &outliers.len().to_string()), ("values", &values)])
                    });
                }
            }
            if present.len() > 1 {
                let key = |row: &GroupRow| (if box_plot { row.median } else { row.mean }).unwrap_or(0.0);
                let low = present.iter().copied().reduce(|a, b| if key(b) < key(a) { b } else { a }).unwrap_or(present[0]);
                let high = present.iter().copied().reduce(|a, b| if key(b) > key(a) { b } else { a }).unwrap_or(present[0]);
                // Equal medians (or means) leave nothing to compare.
                if key(low) != key(high) {
                    sentences.push(t.v(
                        if box_plot { results::boxExplainCompare } else { results::ivpExplainCompare },
                        &[
                            ("low", &stat(Some(key(low)), low.decimals)),
                            ("lowName", &axis_label(low)),
                            ("high", &stat(Some(key(high)), high.decimals)),
                            ("highName", &axis_label(high)),
                        ],
                    ));
                }
            }
            sentences.join(" ")
        })
        .collect()
}

fn grouped_glossary(box_plot: bool, lang: Lang) -> Vec<super::GlossaryEntry> {
    let t = Say(lang);
    if box_plot {
        return vec![
            entry(t.t(results::glossaryBoxTerm), t.t(results::glossaryBox)),
            entry(t.t(results::glossaryWhiskerTerm), t.t(results::glossaryWhisker)),
            entry(t.t(results::glossaryOutlierTerm), t.t(results::glossaryOutlier)),
        ];
    }
    vec![
        entry(t.t(results::glossaryIndividualValueTerm), t.t(results::glossaryIndividualValue)),
        entry(t.t(results::statMean), t.t(results::glossaryMean)),
        entry(t.t(results::statStDev), t.t(results::glossaryStDev)),
    ]
}

// ——— Time series plot ———

pub fn time_series_view(result: &TimeSeriesResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let stat = |value: Option<f64>, decimals: f64| statistic(value, decimals, regional);
    let head = vec![
        t.t(ui::graphSeries),
        t.t(results::statN),
        t.t(results::statNMissing),
        t.t(results::statMean),
        t.t(results::statStDev),
        t.t(results::statMinimum),
        t.t(results::statMaximum),
    ];
    let rows: Vec<NamedRow> = result
        .rows
        .iter()
        .map(|row| {
            let c = |value| cell(value, row.decimals, regional);
            NamedRow {
                names: vec![row.name.clone()],
                cells: vec![count(row.n), count(row.missing), c(row.mean), c(row.stdev), c(row.minimum), c(row.maximum)],
            }
        })
        .collect();
    let table_data = named_table(head, 1, &rows);
    // `stamps[index] || '*'`, where an index past the end (or −1) is undefined.
    let stamp = |stamps: &Vec<String>, index: Option<usize>| {
        index.and_then(|i| stamps.get(i)).filter(|stamp| !stamp.is_empty()).cloned().unwrap_or_else(|| "*".to_owned())
    };
    let at = |index: Option<usize>| match &result.stamps {
        Some(stamps) => stamp(stamps, index),
        None => t.v(results::graphPoint, &[("i", &index.map_or("0".to_owned(), |i| (i + 1).to_string()))]),
    };
    let tip_at = |index: usize| match &result.stamps {
        Some(stamps) => stamp(stamps, Some(index)),
        None => (index + 1).to_string(),
    };
    let sets: Vec<Vec<&super::results::SeriesRow>> =
        if result.overlay { vec![result.rows.iter().collect()] } else { result.rows.iter().map(|row| vec![row]).collect() };
    let mut graphs: Vec<ViewGraph> = Vec::new();
    for (plot, rows) in sets.into_iter().enumerate() {
        let shown: Vec<_> = rows.into_iter().filter(|row| row.n > 0.0).collect();
        if shown.is_empty() {
            continue;
        }
        let title = t.v(results::tsTitle, &[("name", &shown.iter().map(|row| row.name.clone()).collect::<Vec<_>>().join(", "))]);
        let parts: Vec<String> = shown
            .iter()
            .map(|row| {
                t.v(
                    results::tsLabelPart,
                    &[
                        ("name", &row.name),
                        ("n", &js::number_to_string(row.n)),
                        ("min", &data(row.minimum, row.decimals, regional)),
                        ("max", &data(row.maximum, row.decimals, regional)),
                    ],
                )
            })
            .collect();
        let tips: Vec<Box<dyn Fn(usize, f64) -> String + '_>> = shown
            .iter()
            .map(|row| {
                let tip_at = &tip_at;
                Box::new(move |index: usize, value: f64| {
                    t.v(
                        results::tsTip,
                        &[("name", &row.name), ("at", &tip_at(index)), ("value", &data(Some(value), row.decimals, regional))],
                    )
                }) as Box<dyn Fn(usize, f64) -> String + '_>
            })
            .collect();
        let drawing = time_series_drawing(&TimeSeriesInput {
            title: title.clone(),
            subtitle: None,
            x_title: result.stamp_name.clone().unwrap_or_else(|| t.t(results::graphIndex)),
            y_title: Some(if shown.len() == 1 { shown[0].name.clone() } else { t.t(results::graphData) }),
            label: format!("{title}. {}.", parts.join("; ")),
            series: shown
                .iter()
                .zip(&tips)
                .map(|(row, tip)| TimeSeriesLine { name: row.name.clone(), values: row.values.clone(), tip: tip.as_ref() })
                .collect(),
            stamps: result.stamps.clone(),
            decimal: chart_decimal(regional),
        });
        graphs.push(ViewGraph { title, drawing, parts: Vec::new(), key: Some(t.t(results::tsKey)) }.as_plot(plot));
    }
    let mut explain: Vec<String> = result
        .rows
        .iter()
        .map(|row| {
            let (Some(minimum), Some(maximum)) = (row.minimum, row.maximum) else {
                return t.v(results::graphExplainEmpty, &[("name", &row.name)]);
            };
            if row.n == 0.0 {
                return t.v(results::graphExplainEmpty, &[("name", &row.name)]);
            }
            let min_at = row.values.iter().position(|value| *value == Some(minimum));
            let max_at = row.values.iter().position(|value| *value == Some(maximum));
            let mut sentences = vec![t.v(
                results::tsExplain,
                &[
                    ("name", &row.name),
                    ("n", &js::number_to_string(row.n)),
                    ("min", &data(Some(minimum), row.decimals, regional)),
                    ("minAt", &at(min_at)),
                    ("max", &data(Some(maximum), row.decimals, regional)),
                    ("maxAt", &at(max_at)),
                    ("mean", &stat(row.mean, row.decimals)),
                ],
            )];
            let gaps = row.values.iter().filter(|value| value.is_none()).count();
            if gaps == 1 {
                sentences.push(t.t(results::tsExplainGapOne));
            } else if gaps > 1 {
                sentences.push(t.v(results::tsExplainGaps, &[("missing", &gaps.to_string())]));
            }
            sentences.join(" ")
        })
        .collect();
    if result.rows.iter().any(|row| row.n > 0.0) {
        explain.push(t.t(results::tsExplainRead));
    }
    ResultView {
        plain: Vec::new(),
        details: Vec::new(),
        tables: vec![ViewTable {
            table: table_data,
            titles: Some(vec![
                None,
                Some(t.t(results::statNTitle)),
                Some(t.t(results::statNMissingTitle)),
                None,
                Some(t.t(results::statStDevTitle)),
            ]),
            caption: None,
        }],
        graphs,
        explain,
        glossary: vec![
            entry(t.t(results::glossaryTimeSeriesTerm), t.t(results::glossaryTimeSeries)),
            entry(
                if result.stamp_name.as_deref().is_some_and(|name| !name.is_empty()) {
                    t.t(results::graphStampTerm)
                } else {
                    t.t(results::graphIndex)
                },
                t.t(results::glossaryStamp),
            ),
        ],
    }
}
