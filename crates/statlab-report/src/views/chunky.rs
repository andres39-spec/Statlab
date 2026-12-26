//! Chunky-data checks as views (`chunkyView.ts`): the range chart with the values the range can take,
//! tables of the increment and of the count within the limits, and a verdict in words by Wheeler's rule.

use super::descriptive::statistic;
use super::result_strings as results;
use super::results::{ChunkyResult, ChunkyRow};
use super::{
    CellsRow, GlossaryEntry, ResultView, Say, ViewGraph, ViewTable, capitalized, cells_table, chart_decimal, entry, tick, with_mark,
};
use crate::charts::control_chart::{ControlChartInput, ControlPanel, LineLabels, control_chart_panels};
use crate::i18n::{Lang, Localized};
use statlab_data::js;
use statlab_data::regional::Regional;

/// Possible values drawn as lines on the chart, up to this many.
const MOST_LEVELS: f64 = 40.0;

fn verdict(verdict: &str) -> Localized {
    match verdict {
        "adequate" => results::ckAdequate,
        "borderline" => results::ckBorderline,
        "chunky" => results::ckChunky,
        _ => results::ckSevere,
    }
}

fn explain_of(verdict: &str) -> Localized {
    match verdict {
        "adequate" => results::ckExplainAdequate,
        "borderline" => results::ckExplainBorderline,
        "chunky" => results::ckExplainChunky,
        _ => results::ckExplainSevere,
    }
}

fn number(value: f64) -> String {
    js::number_to_string(value)
}

/// A number as written, to 12 significant digits, with the region's decimal mark.
pub(crate) fn plain(value: f64, regional: Regional) -> String {
    with_mark(number(js::number(&js::to_precision(value, 12))), regional)
}

/// The multiples of the increment within the widest limits, or None when there are too many to draw.
fn levels_of(row: &ChunkyRow) -> Option<Vec<f64>> {
    let increment = row.increment?;
    if row.limits.is_empty() {
        return None;
    }
    let lo = row.limits.iter().fold(f64::INFINITY, |lo, limits| js::min(lo, limits.lcl.unwrap_or(0.0)));
    let hi = row.limits.iter().fold(f64::NEG_INFINITY, |hi, limits| js::max(hi, limits.ucl.unwrap_or(0.0)));
    let first = (lo / increment - 1e-9).ceil();
    let last = (hi / increment + 1e-9).floor();
    let count = last - first + 1.0;
    if count > MOST_LEVELS {
        return None;
    }
    // `Array.from({ length })` takes a length that is not a number as 0.
    let length = js::max(0.0, count);
    let length = if length.is_nan() { 0 } else { length as usize };
    Some((0..length).map(|k| (first + k as f64) * increment).collect())
}

/// The last value of a list that is not null.
fn last(list: &[Option<f64>]) -> Option<f64> {
    list.iter().rev().find_map(|value| *value)
}

pub fn chunky_view(result: &ChunkyResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let mut graphs: Vec<ViewGraph> = Vec::new();
    let mut explain: Vec<String> = Vec::new();
    let mut data_rows: Vec<CellsRow> = Vec::new();
    let mut limit_rows: Vec<CellsRow> = Vec::new();

    for (plot, row) in result.rows.iter().enumerate() {
        let increment = row.increment.map_or_else(|| "*".to_owned(), |value| plain(value, regional));
        let n = row.n;
        data_rows.push(CellsRow {
            cells: vec![
                row.name.clone(),
                number(n),
                if row.given && row.increment.is_some() { t.v(results::ckGiven, &[("value", &increment)]) } else { increment.clone() },
                number(row.distinct),
                statistic(row.sigma, row.decimals, regional),
            ],
            values: vec![None, Some(n), row.increment, Some(row.distinct), row.sigma],
        });
        if n == 0.0 {
            explain.push(t.v(results::rcExplainNoData, &[("name", &row.name)]));
            continue;
        }
        if row.increment.is_none() && !row.given {
            explain.push(t.v(results::ckExplainConstant, &[("name", &row.name), ("n", &number(n))]));
        } else {
            explain.push(t.v(
                if row.given { results::ckExplainGiven } else { results::ckExplainIncrement },
                &[("name", &row.name), ("increment", &increment), ("distinct", &number(row.distinct)), ("n", &number(n))],
            ));
        }
        let Some(first_limits) = row.limits.first() else {
            explain.push(t.v(results::ckExplainNoRanges, &[("name", &row.name)]));
            continue;
        };

        let decimals = row.decimals + 2.0;
        let write = |value: Option<f64>| value.map_or_else(|| "*".to_owned(), |value| tick(value, decimals, regional));
        for limits in &row.limits {
            let kind = if row.individual { t.t(results::ckMoving) } else { t.v(results::ckSubgroupsOf, &[("n", &number(limits.n))]) };
            limit_rows.push(CellsRow {
                cells: vec![
                    row.name.clone(),
                    kind.clone(),
                    number(limits.ranges),
                    number(limits.zeros),
                    write(limits.lcl),
                    write(limits.ucl),
                    number(limits.values),
                    t.t(verdict(&limits.verdict)),
                ],
                values: vec![None, None, Some(limits.ranges), Some(limits.zeros), limits.lcl, limits.ucl, Some(limits.values), None],
            });
            let threshold = if limits.n == 2.0 { 3.0 } else { 4.0 };
            let count = if limits.verdict == "severe" {
                t.v(if limits.values == 1.0 { results::ckValuesOne } else { results::ckValuesMany }, &[("count", &number(limits.values))])
            } else {
                number(limits.values)
            };
            explain.push(t.v(
                explain_of(&limits.verdict),
                &[("kind", &kind), ("ucl", &write(limits.ucl)), ("count", &count), ("borderline", &number(threshold + 1.0))],
            ));
            if limits.zeros > 0.0 {
                explain.push(t.v(results::ckExplainZeros, &[("zeros", &number(limits.zeros)), ("ranges", &number(limits.ranges))]));
            }
        }
        if row.missing == 1.0 {
            explain.push(t.t(results::explainMissingOne));
        } else if row.missing > 1.0 {
            explain.push(t.v(results::explainMissing, &[("missing", &number(row.missing))]));
        }

        // The range chart, with the possible values of the range drawn across it.
        let title = t.v(if row.individual { results::ckChartTitleMR } else { results::ckChartTitle }, &[("name", &row.name)]);
        let levels = levels_of(row);
        let line = |name: Localized, value: Option<f64>| {
            value.map(|value| t.v(results::ccLineLabel, &[("line", &t.t(name)), ("value", &write(Some(value)))]))
        };
        let point_name = |i: usize| match &row.labels {
            Some(labels) => labels.get(i).filter(|label| !label.is_empty()).cloned().unwrap_or_else(|| "*".to_owned()),
            None => t.v(if row.individual { results::ccPointObservation } else { results::ccPointSample }, &[("i", &(i + 1).to_string())]),
        };
        let rows_text = |i: usize| {
            let (first, last_row) = row.rows.get(i).copied().unwrap_or((f64::NAN, f64::NAN));
            if first == last_row {
                t.v(results::ccRow, &[("first", &number(first))])
            } else {
                t.v(results::ccRows, &[("first", &number(first)), ("last", &number(last_row))])
            }
        };
        let ranges: f64 = row.limits.iter().map(|limits| limits.ranges).sum();
        let tip = |i: usize, value: f64| {
            t.v(
                results::ccTip,
                &[("At", &capitalized(&point_name(i))), ("rows", &rows_text(i)), ("value", &tick(value, row.decimals, regional))],
            )
        };
        let drawings = control_chart_panels(&ControlChartInput {
            title: title.clone(),
            subtitle: None,
            label: t.v(
                results::ckLabel,
                &[("title", &title), ("n", &number(ranges)), ("count", &number(first_limits.values)), ("ucl", &write(first_limits.ucl))],
            ),
            x_title: t.t(if row.individual { results::ccObservation } else { results::ccSample }),
            panels: vec![ControlPanel {
                y_title: t.t(if row.individual { results::ccYMR } else { results::ccYR }),
                values: row.ranges.clone(),
                center: row.center.clone(),
                ucl: row.ucl.clone(),
                lcl: row.lcl.clone(),
                failures: row.ranges.iter().map(|_| Vec::new()).collect(),
                labels: LineLabels {
                    ucl: line(results::ccUcl, last(&row.ucl)),
                    center: line(results::ccCl, last(&row.center)),
                    lcl: line(results::ccLcl, last(&row.lcl)),
                },
                tip: &tip,
                observations: None,
                levels: levels.clone(),
            }],
            stages: Vec::new(),
            x_labels: row.labels.clone(),
            decimal: chart_decimal(regional),
        });
        let Some(drawing) = drawings.into_iter().next() else { continue };
        let key = if levels.is_some() { t.v(results::ckKey, &[("increment", &increment)]) } else { t.t(results::ckKeyMany) };
        graphs.push(ViewGraph { title, drawing, parts: Vec::new(), key: Some(key) }.as_plot(plot));
    }
    if !limit_rows.is_empty() {
        explain.push(t.t(results::ckExplainRule));
    }

    let data_head = vec![
        t.t(results::analysisVariable),
        t.t(results::statN),
        t.t(results::ckIncrement),
        t.t(results::ckDistinct),
        t.t(results::ccSigmaWithin),
    ];
    let limit_head = vec![
        t.t(results::analysisVariable),
        t.t(results::ckRangesOf),
        t.t(results::ckRanges),
        t.t(results::ckZeros),
        t.t(results::ccLclHead),
        t.t(results::ccUclHead),
        t.t(results::ckValues),
        t.t(results::ckVerdict),
    ];
    let mut tables: Vec<ViewTable> = vec![ViewTable {
        caption: Some(t.t(results::ckDataCaption)),
        table: cells_table(data_head, &data_rows, vec![false, true, true, true, true]),
        titles: Some(vec![
            None,
            Some(t.t(results::statNTitle)),
            Some(t.t(results::ckIncrementTitle)),
            None,
            Some(t.t(results::ccSigmaWithinTitle)),
        ]),
    }];
    if !limit_rows.is_empty() {
        tables.push(ViewTable {
            caption: Some(t.t(results::ckLimitsCaption)),
            table: cells_table(limit_head, &limit_rows, vec![false, false, true, true, true, true, true, false]),
            titles: Some(vec![None, None, None, None, None, None, Some(t.t(results::ckValuesTitle)), None]),
        });
    }
    let glossary: Vec<GlossaryEntry> = vec![
        entry(t.t(results::ckGlossaryIncrementTerm), t.t(results::ckGlossaryIncrement)),
        entry(t.t(results::ckGlossaryChunkyTerm), t.t(results::ckGlossaryChunky)),
        entry(t.t(results::ckGlossaryValuesTerm), t.t(results::ckGlossaryValues)),
    ];
    ResultView { plain: Vec::new(), details: Vec::new(), tables, graphs, explain, glossary }
}
