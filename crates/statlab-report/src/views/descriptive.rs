//! Descriptive statistics as a view (`descriptiveView.ts`): the table, the summary plot of each
//! column, the reading in words and what each statistic means. With `formatStatistic` of
//! `descriptive.ts`, which every view writes its statistics with.

use super::explain::explain_descriptive;
use super::result_strings as results;
use super::results::{DescriptiveResult, stat};
use super::{ResultView, Say, TableData, ViewGraph, ViewTable, chart_decimal, entry, numeric_column, text_column};
use crate::charts::shapes::{Drawing, stack_drawings};
use crate::charts::summary_plot::{FiveNumbers, summary_plot_drawing};
use crate::i18n::{Lang, Localized};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

/// The conventional default statistics, in the usual order.
pub const STATISTICS: [&str; 10] = ["N", "N*", "Mean", "SE Mean", "StDev", "Minimum", "Q1", "Median", "Q3", "Maximum"];

/// Significant digits for values too large or too small for fixed decimals.
const FALLBACK_DIGITS: usize = 6;

/// A statistic as the results table shows it: counts (`count`, N and N*) as whole numbers; others
/// with two more decimals than the data, or 6 significant digits if that would show 0 or a huge
/// number.
pub fn format_statistic(value: Option<f64>, count: bool, decimals: f64, regional: Regional) -> String {
    let Some(value) = value else { return "*".to_owned() };
    let text = if count {
        js::number_to_string(value)
    } else {
        let fixed = js::to_fixed(value, (decimals + 2.0) as usize);
        if value.abs() >= 1e15 || (value != 0.0 && js::number(&fixed) == 0.0) {
            js::number_to_string(js::number(&js::to_precision(value, FALLBACK_DIGITS)))
        } else {
            fixed
        }
    };
    super::with_mark(text, regional)
}

/// `formatStatistic(value, 'Mean', decimals, regional)`, as most views call it.
pub fn statistic(value: Option<f64>, decimals: f64, regional: Regional) -> String {
    format_statistic(value, false, decimals, regional)
}

/// `HEADERS`: each statistic's heading, and what it means where that needs saying.
pub fn header(statistic: &str) -> (Localized, Option<Localized>) {
    match statistic {
        "N" => (results::statN, Some(results::statNTitle)),
        "N*" => (results::statNMissing, Some(results::statNMissingTitle)),
        "Mean" => (results::statMean, None),
        "SE Mean" => (results::statSEMean, Some(results::statSEMeanTitle)),
        "StDev" => (results::statStDev, Some(results::statStDevTitle)),
        "Minimum" => (results::statMinimum, None),
        "Q1" => (results::statQ1, Some(results::statQ1Title)),
        "Median" => (results::statMedian, None),
        "Q3" => (results::statQ3, Some(results::statQ3Title)),
        _ => (results::statMaximum, None),
    }
}

/// The statistics that the glossary defines, each with the table's own heading.
const GLOSSARY: [(&[&str], Localized); 7] = [
    (&["N"], results::glossaryN),
    (&["N*"], results::glossaryNMissing),
    (&["Mean"], results::glossaryMean),
    (&["SE Mean"], results::glossarySEMean),
    (&["StDev"], results::glossaryStDev),
    (&["Q1", "Median", "Q3"], results::glossaryQuartiles),
    (&["Minimum", "Maximum"], results::glossaryExtremes),
];

const fn is_count(statistic: &str) -> bool {
    matches!(statistic.as_bytes(), b"N" | b"N*")
}

/// One row per variable, one column per statistic: shown numbers, and full numbers for files.
pub fn descriptive_table(result: &DescriptiveResult, regional: Regional, lang: Lang) -> TableData {
    let t = Say(lang);
    let head: Vec<String> = std::iter::once(t.t(results::analysisVariable)).chain(STATISTICS.iter().map(|s| t.t(header(s).0))).collect();
    let rows = result
        .rows
        .iter()
        .map(|row| {
            std::iter::once(row.name.clone())
                .chain(STATISTICS.iter().map(|s| format_statistic(stat(&row.stats, s), is_count(s), row.decimals, regional)))
                .collect()
        })
        .collect();
    let mut columns = vec![text_column(&head[0], result.rows.iter().map(|row| row.name.clone()))];
    for (i, s) in STATISTICS.iter().enumerate() {
        columns.push(numeric_column(&head[i + 1], result.rows.iter().map(|row| stat(&row.stats, s))));
    }
    TableData { numeric: (0..head.len()).map(|i| i > 0).collect(), head, rows, sheet: Worksheet { columns } }
}

/// The summary plot of each column that has one.
pub fn descriptive_drawings(result: &DescriptiveResult, regional: Regional, lang: Lang) -> Vec<Drawing> {
    let t = Say(lang);
    result
        .rows
        .iter()
        .filter_map(|row| {
            let s = |name| stat(&row.stats, name);
            let (min, q1, median, q3, max, mean) = (s("Minimum"), s("Q1"), s("Median"), s("Q3"), s("Maximum"), s("Mean"));
            let show = |value: Option<f64>| statistic(value, row.decimals, regional);
            let label = t.v(
                results::summaryPlotLabel,
                &[
                    ("name", &row.name),
                    ("min", &show(min)),
                    ("q1", &show(q1)),
                    ("median", &show(median)),
                    ("q3", &show(q3)),
                    ("max", &show(max)),
                    ("mean", &show(mean)),
                ],
            );
            summary_plot_drawing(&FiveNumbers { min, q1, median, q3, max, mean }, &row.name, &label, chart_decimal(regional))
        })
        .collect()
}

pub fn descriptive_view(result: &DescriptiveResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let parts = descriptive_drawings(result, regional, lang);
    let label = parts.iter().map(|part| part.label.clone()).collect::<Vec<_>>().join(" ");
    let drawing = stack_drawings(&parts, &label);
    let titles = std::iter::once(None).chain(STATISTICS.iter().map(|s| header(s).1.map(|title| t.t(title)))).collect();
    ResultView {
        plain: Vec::new(),
        details: Vec::new(),
        tables: vec![ViewTable { table: descriptive_table(result, regional, lang), titles: Some(titles), caption: None }],
        graphs: drawing
            .map(|drawing| ViewGraph {
                title: t.t(results::summaryPlotTitle),
                drawing,
                parts: if parts.len() > 1 { parts.clone() } else { Vec::new() },
                key: Some(t.t(results::summaryPlotKey)),
            })
            .into_iter()
            .collect(),
        explain: result
            .rows
            .iter()
            .map(|row| {
                explain_descriptive(row, regional)
                    .into_iter()
                    .map(|sentence| {
                        let vars: Vec<(&str, &str)> = sentence.vars.iter().map(|(name, value)| (*name, value.as_str())).collect();
                        t.v(sentence.text, &vars)
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect(),
        glossary: GLOSSARY
            .iter()
            .map(|(terms, text)| entry(terms.iter().map(|term| t.t(header(term).0)).collect::<Vec<_>>().join(", "), t.t(*text)))
            .collect(),
    }
}
