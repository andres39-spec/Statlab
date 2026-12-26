//! The graphical summary as a view (`graphicalSummaryView.ts`): one table with a column per
//! variable, and for each variable a histogram with its normal curve, a boxplot on the same scale and
//! the confidence intervals.

use super::descriptive::{format_statistic, statistic};
use super::normality::{format_p, p_in_words, significant};
use super::result_strings as results;
use super::results::{GraphicalSummaryResult, SummaryRow, stat};
use super::{ResultView, Say, TableData, ViewGraph, ViewTable, chart_decimal, entry, list_separator, numeric_column, text_column, tick};
use crate::charts::histogram::{Bins, BoxValues, HistogramInput, Interval, NormalFit, histogram_panel, horizontal_box, interval_panel};
use crate::charts::shapes::{Drawing, stack_drawings};
use crate::i18n::{Lang, Localized};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

#[derive(Clone, Copy, PartialEq)]
enum Format {
    Count,
    Data,
    Square,
    Shape,
    Test,
    P,
}

/// The rows of the table: one statistic, or an interval from two.
enum Line {
    Stat { label: Localized, title: Option<Localized>, stat: &'static str, format: Format },
    Interval { label: Localized, interval: (&'static str, &'static str) },
}

const fn line(label: Localized, stat: &'static str, format: Format) -> Line {
    Line::Stat { label, title: None, stat, format }
}

const fn titled(label: Localized, title: Localized, stat: &'static str, format: Format) -> Line {
    Line::Stat { label, title: Some(title), stat, format }
}

const LINES: [Line; 17] = [
    line(results::summaryA2, "A2", Format::Test),
    line(results::normalityPValue, "P", Format::P),
    line(results::statMean, "Mean", Format::Data),
    titled(results::statStDev, results::statStDevTitle, "StDev", Format::Data),
    line(results::summaryVariance, "Variance", Format::Square),
    line(results::summarySkewness, "Skewness", Format::Shape),
    line(results::summaryKurtosis, "Kurtosis", Format::Shape),
    titled(results::statN, results::statNTitle, "N", Format::Count),
    titled(results::statNMissing, results::statNMissingTitle, "N*", Format::Count),
    line(results::statMinimum, "Minimum", Format::Data),
    titled(results::statQ1, results::statQ1Title, "Q1", Format::Data),
    line(results::statMedian, "Median", Format::Data),
    titled(results::statQ3, results::statQ3Title, "Q3", Format::Data),
    line(results::statMaximum, "Maximum", Format::Data),
    Line::Interval { label: results::summaryCiMean, interval: ("Mean lower", "Mean upper") },
    Line::Interval { label: results::summaryCiMedian, interval: ("Median lower", "Median upper") },
    Line::Interval { label: results::summaryCiStdev, interval: ("StDev lower", "StDev upper") },
];

fn show(row: &SummaryRow, name: &str, format: Format, regional: Regional) -> String {
    let value = stat(&row.stats, name);
    if format == Format::P {
        return format_p(row.p.as_ref(), regional);
    }
    let Some(value) = value else { return "*".to_owned() };
    match format {
        Format::Count => js::number_to_string(value),
        Format::Data => statistic(Some(value), row.decimals, regional),
        Format::Square => format_statistic(Some(value), false, js::min(10.0, 2.0 * row.decimals + 1.0), regional),
        Format::Shape => tick(value, 4.0, regional),
        _ => tick(value, 3.0, regional),
    }
}

fn summary_table(result: &GraphicalSummaryResult, regional: Regional, lang: Lang) -> (TableData, Vec<Option<String>>) {
    let t = Say(lang);
    let level = tick(result.confidence * 100.0, 0.0, regional);
    let head: Vec<String> = std::iter::once(t.t(results::summaryStatistic)).chain(result.rows.iter().map(|row| row.name.clone())).collect();
    let label_of = |line: &Line| match line {
        Line::Stat { label, .. } | Line::Interval { label, .. } => t.v(*label, &[("level", &level)]),
    };
    let rows = LINES
        .iter()
        .map(|line| {
            let label = label_of(line);
            let cells = result.rows.iter().map(|row| match line {
                Line::Interval { interval: (low, high), .. } => {
                    if stat(&row.stats, low).is_none() {
                        "*".to_owned()
                    } else {
                        t.v(
                            results::summaryRange,
                            &[("low", &show(row, low, Format::Data, regional)), ("high", &show(row, high, Format::Data, regional))],
                        )
                    }
                }
                Line::Stat { stat, format, .. } => show(row, stat, *format, regional),
            });
            std::iter::once(label).chain(cells).collect()
        })
        .collect();
    // For files: every number at full precision, intervals as two rows; a p-value bound (<0.005) as its value.
    let mut sheet_lines: Vec<(String, Vec<Option<f64>>)> = Vec::new();
    for line in &LINES {
        let label = label_of(line);
        match line {
            Line::Interval { interval: (low, high), .. } => {
                sheet_lines
                    .push((t.v(results::summaryLower, &[("name", &label)]), result.rows.iter().map(|row| stat(&row.stats, low)).collect()));
                sheet_lines.push((
                    t.v(results::summaryUpper, &[("name", &label)]),
                    result.rows.iter().map(|row| stat(&row.stats, high)).collect(),
                ));
            }
            Line::Stat { stat: name, .. } => sheet_lines.push((label, result.rows.iter().map(|row| stat(&row.stats, name)).collect())),
        }
    }
    let mut columns = vec![text_column(&head[0], sheet_lines.iter().map(|(label, _)| label.clone()))];
    for (i, row) in result.rows.iter().enumerate() {
        columns.push(numeric_column(&row.name, sheet_lines.iter().map(|(_, values)| values[i])));
    }
    let table = TableData { numeric: (0..head.len()).map(|i| i > 0).collect(), head, rows, sheet: Worksheet { columns } };
    let titles = std::iter::once(None)
        .chain(LINES.iter().map(|line| match line {
            Line::Stat { title: Some(title), .. } => Some(t.t(*title)),
            _ => None,
        }))
        .collect();
    (table, titles)
}

/// One variable's picture: histogram and normal curve, the boxplot under it on the same scale, then the intervals.
fn summary_drawing(row: &SummaryRow, confidence: f64, regional: Regional, lang: Lang) -> Option<Drawing> {
    let t = Say(lang);
    let s = |name: &str| stat(&row.stats, name);
    let n = s("N").filter(|&n| n != 0.0)?;
    let (q1, median, q3, mean) = (s("Q1")?, s("Median")?, s("Q3")?, s("Mean")?);
    let level = tick(confidence * 100.0, 0.0, regional);
    let data = |value: Option<f64>| value.map_or("*".to_owned(), |value| statistic(Some(value), row.decimals, regional));
    let edge = |value: f64| {
        let text = js::number_to_string(js::number(&js::to_fixed(value, js::min(10.0, row.decimals + 2.0) as usize)));
        super::with_mark(text, regional)
    };
    let tip = |low: f64, high: f64, count: f64| {
        t.v(results::barTip, &[("low", &edge(low)), ("high", &edge(high)), ("count", &js::number_to_string(count))])
    };
    let panel = histogram_panel(&HistogramInput {
        title: t.v(results::summaryTitle, &[("name", &row.name)]),
        subtitle: s("A2")
            .map(|a2| t.v(results::summarySubtitle, &[("a2", &tick(a2, 3.0, regional)), ("p", &format_p(row.p.as_ref(), regional))])),
        x_title: None,
        y_title: t.t(results::frequency),
        label: String::new(),
        bins: Bins { edges: &row.bins.edges, counts: &row.bins.counts },
        fit: s("StDev").filter(|&stdev| stdev > 0.0).map(|stdev| NormalFit { mean, stdev, n }),
        curve: None,
        tip: &tip,
        decimal: chart_decimal(regional),
        width: None,
        height: Some(300.0),
    });
    let width = panel.width;
    let outlier_tip = |value: f64| t.v(results::outlierTip, &[("value", &tick(value, row.decimals, regional))]);
    let low = s("Whisker low").or(s("Minimum")).unwrap_or(q1);
    let high = s("Whisker high").or(s("Maximum")).unwrap_or(q3);
    let strip = horizontal_box(
        &|value| panel.frame.x(value),
        24.0,
        11.0,
        &BoxValues { q1, median, q3, low, high, mean: None, outliers: &row.outliers },
        &outlier_tip,
    );
    let mut parts = vec![
        Drawing { width, height: panel.height, label: String::new(), font_size: 12.0, shapes: panel.shapes.clone() },
        Drawing { width, height: 48.0, label: String::new(), font_size: 12.0, shapes: strip },
    ];
    let mut intervals: Vec<Interval> = Vec::new();
    let mut add = |name: Localized, center: Option<f64>, low: Option<f64>, high: Option<f64>| {
        let (Some(center), Some(low), Some(high)) = (center, low, high) else { return };
        let label = t.t(name);
        let tip = t.v(
            results::intervalTip,
            &[("name", &label), ("center", &data(Some(center))), ("level", &level), ("low", &data(Some(low))), ("high", &data(Some(high)))],
        );
        intervals.push(Interval { label, center, low, high, tip });
    };
    add(results::summaryMean, Some(mean), s("Mean lower"), s("Mean upper"));
    add(results::summaryMedian, Some(median), s("Median lower"), s("Median upper"));
    if !intervals.is_empty() {
        parts.push(interval_panel(&t.v(results::summaryIntervals, &[("level", &level)]), &intervals, width, chart_decimal(regional)));
    }
    let label = t.v(
        results::summaryLabel,
        &[
            ("name", &row.name),
            ("level", &level),
            ("meanLow", &data(s("Mean lower"))),
            ("meanHigh", &data(s("Mean upper"))),
            ("medianLow", &data(s("Median lower"))),
            ("medianHigh", &data(s("Median upper"))),
        ],
    );
    stack_drawings(&parts, &label)
}

fn explain(row: &SummaryRow, confidence: f64, regional: Regional, lang: Lang) -> String {
    let t = Say(lang);
    let s = |name: &str| stat(&row.stats, name);
    let n = s("N").unwrap_or(0.0);
    let data = |value: Option<f64>| value.map_or("*".to_owned(), |value| statistic(Some(value), row.decimals, regional));
    let mut sentences: Vec<String> = Vec::new();
    if n == 0.0 {
        return t.v(results::explainEmpty, &[("name", &row.name)]);
    }
    sentences.push(if n == 1.0 {
        t.v(results::explainCountOne, &[("name", &row.name)])
    } else {
        t.v(results::explainCount, &[("name", &row.name), ("n", &js::number_to_string(n))])
    });
    let missing = s("N*").unwrap_or(0.0);
    if missing == 1.0 {
        sentences.push(t.t(results::explainMissingOne));
    } else if missing > 1.0 {
        sentences.push(t.v(results::explainMissing, &[("missing", &js::number_to_string(missing))]));
    }
    if let Some(p) = &row.p {
        let text = if significant(p) { results::summaryExplainNotNormal } else { results::summaryExplainNormal };
        sentences.push(t.v(text, &[("p", &p_in_words(p, regional, lang))]));
    }
    if let Some(skewness) = s("Skewness").filter(|_| n >= 10.0) {
        let skew = tick(skewness, 2.0, regional);
        if skewness > 0.5 {
            sentences.push(t.v(results::summaryExplainSkewRight, &[("skew", &skew)]));
        } else if skewness < -0.5 {
            sentences.push(t.v(results::summaryExplainSkewLeft, &[("skew", &skew)]));
        }
    }
    if let Some(kurtosis_value) = s("Kurtosis").filter(|_| n >= 20.0) {
        let kurtosis = tick(kurtosis_value, 2.0, regional);
        if kurtosis_value > 1.0 {
            sentences.push(t.v(results::summaryExplainHeavy, &[("kurtosis", &kurtosis)]));
        } else if kurtosis_value < -1.0 {
            sentences.push(t.v(results::summaryExplainLight, &[("kurtosis", &kurtosis)]));
        }
    }
    if s("Mean lower").is_some() && s("StDev lower").is_some() {
        sentences.push(t.v(
            results::summaryExplainIntervals,
            &[
                ("level", &tick(confidence * 100.0, 0.0, regional)),
                ("meanLow", &data(s("Mean lower"))),
                ("meanHigh", &data(s("Mean upper"))),
                ("sdLow", &data(s("StDev lower"))),
                ("sdHigh", &data(s("StDev upper"))),
            ],
        ));
        if s("Median lower").is_some() {
            sentences.push(t.v(results::summaryExplainMedian, &[("low", &data(s("Median lower"))), ("high", &data(s("Median upper")))]));
        }
    }
    if !row.outliers.is_empty() {
        let mut values = row
            .outliers
            .iter()
            .take(5)
            .map(|&value| tick(value, row.decimals, regional))
            .collect::<Vec<_>>()
            .join(list_separator(regional));
        if row.outliers.len() > 5 {
            values.push_str(" …");
        }
        sentences.push(if row.outliers.len() == 1 {
            t.v(results::summaryExplainOutliersOne, &[("values", &values)])
        } else {
            t.v(results::summaryExplainOutliers, &[("count", &row.outliers.len().to_string()), ("values", &values)])
        });
    }
    sentences.join(" ")
}

pub fn graphical_summary_view(result: &GraphicalSummaryResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let (table, titles) = summary_table(result, regional, lang);
    let graphs = result
        .rows
        .iter()
        .enumerate()
        .filter_map(|(plot, row)| {
            let drawing = summary_drawing(row, result.confidence, regional, lang)?.as_plot(plot);
            Some(ViewGraph {
                title: t.v(results::summaryTitle, &[("name", &row.name)]),
                drawing,
                parts: Vec::new(),
                key: Some(t.t(results::summaryKey)),
            })
        })
        .collect();
    ResultView {
        plain: Vec::new(),
        details: Vec::new(),
        tables: vec![ViewTable { table, titles: Some(titles), caption: None }],
        graphs,
        explain: result.rows.iter().map(|row| explain(row, result.confidence, regional, lang)).collect(),
        glossary: vec![
            entry("A²".to_owned(), t.t(results::glossaryAd)),
            entry(t.t(results::normalityPValue), t.t(results::glossaryPValue)),
            entry(t.t(results::summaryVariance), t.t(results::glossaryVariance)),
            entry(t.t(results::summarySkewness), t.t(results::glossarySkewness)),
            entry(t.t(results::summaryKurtosis), t.t(results::glossaryKurtosis)),
            entry(t.t(results::glossaryCiTerm), t.t(results::glossaryCi)),
        ],
    }
}
