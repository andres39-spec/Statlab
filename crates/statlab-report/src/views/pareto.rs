//! Pareto charts as views (`paretoView.ts`): a chart and a table per group, and a reading that names
//! the vital few.

use super::result_strings as results;
use super::results::{ParetoBar, ParetoResult};
use super::{
    CellsRow, GlossaryEntry, ResultView, Say, ViewGraph, ViewTable, cells_table, chart_decimal, entry, join_present, list_separator, tick,
};
use crate::charts::pareto::{ParetoBarInput, ParetoInput, pareto_drawing};
use crate::i18n::Lang;
use statlab_data::js;
use statlab_data::regional::Regional;

/// The share of the total that the bars reach before one of them passes this percent.
const VITAL: f64 = 80.0;

/// `Number.isInteger`.
pub(super) fn is_integer(value: f64) -> bool {
    value.is_finite() && value.trunc() == value
}

fn number(value: f64) -> String {
    js::number_to_string(value)
}

pub fn pareto_view(result: &ParetoResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let write_count = |value: f64| tick(value, if is_integer(value) { 0.0 } else { js::max(result.decimals, 1.0) }, regional);
    let write_percent = |value: Option<f64>| value.map_or_else(|| "*".to_owned(), |value| format!("{}%", tick(value, 1.0, regional)));
    let mut graphs: Vec<ViewGraph> = Vec::new();
    let mut tables: Vec<ViewTable> = Vec::new();
    let mut explain: Vec<String> = Vec::new();
    let label_of = |bar: &ParetoBar| bar.label.clone().unwrap_or_else(|| t.t(results::paOther));
    let separator = list_separator(regional);
    let mut other = false;

    for group in &result.groups {
        let title = match &group.name {
            None => t.v(results::paTitle, &[("name", &result.defects)]),
            Some(name) => {
                t.v(results::paTitleBy, &[("name", &result.defects), ("by", result.by.as_deref().unwrap_or("")), ("group", name)])
            }
        };
        let categories: f64 = group.bars.iter().map(|bar| if bar.label.is_none() { bar.combined } else { 1.0 }).sum();
        let Some(top) = group.bars.first() else {
            explain.push(match &group.name {
                None => t.t(results::paExplainEmpty),
                Some(name) => format!("{name}: {}", t.t(results::paExplainEmpty)),
            });
            continue;
        };
        if group.total > 0.0 {
            let counted = if categories == 1.0 {
                t.t(results::paCategoriesOne)
            } else {
                t.v(results::paCategoriesMany, &[("k", &number(categories))])
            };
            let vars = [
                ("categories", counted.as_str()),
                ("total", &write_count(group.total)),
                ("top", &label_of(top)),
                ("percent", &write_percent(top.percent)),
                ("group", group.name.as_deref().unwrap_or("")),
            ];
            explain.push(t.v(if group.name.is_none() { results::paExplainTotal } else { results::paExplainTotalBy }, &vars));
            // The vital few: the bars needed to reach 80% of the total.
            let reach = group.bars.iter().position(|bar| bar.cumulative.unwrap_or(0.0) >= VITAL - 1e-9);
            if let Some(reach) = reach
                && group.bars[reach].label.is_some()
                && categories > 2.0
            {
                let m = reach + 1;
                if m as f64 <= js::max(1.0, (categories * 0.4).ceil()) {
                    let names = group.bars[..m].iter().map(label_of).collect::<Vec<_>>().join(separator);
                    explain.push(t.v(
                        results::paExplainVital,
                        &[
                            ("m", &m.to_string()),
                            ("k", &number(categories)),
                            ("names", &names),
                            ("percent", &write_percent(group.bars[reach].cumulative)),
                        ],
                    ));
                } else {
                    explain.push(t.v(results::paExplainFlat, &[("m", &m.to_string()), ("k", &number(categories))]));
                }
            }
        } else {
            explain.push(t.t(results::paExplainZero));
        }
        let combined = group.bars.iter().find(|bar| bar.label.is_none());
        if let (Some(combined), Some(combine)) = (combined, result.combine) {
            other = true;
            explain.push(t.v(
                results::paExplainOther,
                &[
                    ("count", &number(combined.combined)),
                    ("percent", &write_percent(combined.percent)),
                    ("combine", &tick(combine, if is_integer(combine) { 0.0 } else { 1.0 }, regional)),
                ],
            ));
        }
        if group.missing == 1.0 {
            explain.push(t.t(results::paExplainMissingOne));
        } else if group.missing > 1.0 {
            explain.push(t.v(results::paExplainMissing, &[("n", &number(group.missing))]));
        }

        let other_tip = |bar: &ParetoBar| t.v(results::paOtherTip, &[("count", &number(bar.combined))]);
        let bars: Vec<ParetoBarInput> = group
            .bars
            .iter()
            .map(|bar| ParetoBarInput {
                label: label_of(bar),
                count: bar.count,
                cumulative: bar.cumulative,
                other: bar.label.is_none(),
                tip: t.v(
                    results::paTip,
                    &[
                        ("label", &bar.label.clone().unwrap_or_else(|| other_tip(bar))),
                        ("count", &write_count(bar.count)),
                        ("percent", &write_percent(bar.percent)),
                    ],
                ),
                cumulative_tip: t.v(results::paCumulativeTip, &[("label", &label_of(bar)), ("percent", &write_percent(bar.cumulative))]),
            })
            .collect();
        let y_title = result.frequencies.clone().unwrap_or_else(|| t.t(results::paCount));
        graphs.push(ViewGraph {
            title: title.clone(),
            drawing: pareto_drawing(&ParetoInput {
                title: title.clone(),
                subtitle: None,
                label: t.v(
                    results::paLabel,
                    &[
                        ("title", &title),
                        ("k", &bars.len().to_string()),
                        ("total", &write_count(group.total)),
                        ("top", &label_of(top)),
                        ("percent", &write_percent(top.percent)),
                    ],
                ),
                y_title: y_title.clone(),
                percent_title: t.t(results::paPercent),
                bars,
                total: group.total,
                decimal: chart_decimal(regional),
            }),
            parts: Vec::new(),
            key: Some(join_present(&[t.t(results::paKey), if combined.is_some() { t.t(results::paKeyOther) } else { String::new() }])),
        });
        let head = vec![t.t(results::paCategory), y_title, t.t(results::paPercent), t.t(results::paCumulative)];
        let rows: Vec<CellsRow> = group
            .bars
            .iter()
            .map(|bar| CellsRow {
                cells: vec![
                    bar.label.clone().unwrap_or_else(|| other_tip(bar)),
                    write_count(bar.count),
                    write_percent(bar.percent),
                    write_percent(bar.cumulative),
                ],
                values: vec![None, Some(bar.count), bar.percent, bar.cumulative],
            })
            .collect();
        tables.push(ViewTable {
            caption: group.name.as_ref().map(|_| title.clone()),
            table: cells_table(head, &rows, vec![false, true, true, true]),
            titles: Some(vec![None, None, None, Some(t.t(results::paCumulativeTitle))]),
        });
    }
    if result.missing_by > 0.0 {
        explain.push(t.v(results::paExplainMissingBy, &[("n", &number(result.missing_by)), ("by", result.by.as_deref().unwrap_or(""))]));
    }

    let mut glossary: Vec<GlossaryEntry> = vec![
        entry(t.t(results::paGlossaryParetoTerm), t.t(results::paGlossaryPareto)),
        entry(t.t(results::paCumulativeTitle).to_lowercase(), t.t(results::paGlossaryCumulative)),
    ];
    if other {
        glossary.push(entry(t.t(results::paOther), t.t(results::paGlossaryOther)));
    }
    ResultView { plain: Vec::new(), details: Vec::new(), tables, graphs, explain, glossary }
}
