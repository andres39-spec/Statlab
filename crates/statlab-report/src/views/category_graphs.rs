//! Graph › Bar chart and Graph › Pie chart as views (`categoryGraphsView.ts`): the chart, a table of
//! every bar or category, a reading in words and a glossary.

use super::descriptive::statistic;
use super::pareto::is_integer;
use super::plain;
use super::result_strings as results;
use super::results::{BarChartResult, Pie, PieChartResult, PieSlice};
use super::test_result::render;
use super::{CellsRow, GlossaryEntry, ResultView, Say, ViewGraph, ViewTable, cells_table, chart_decimal, entry, tick};
use crate::charts::bar_chart::{BarChartInput, BarSeries, bar_chart_drawing};
use crate::charts::pie_chart::{PieChartInput, PieSliceInput, pie_chart_drawing};
use crate::charts::shapes::{CATEGORY_FILLS, ColorRole};
use crate::i18n::{Lang, Localized};
use statlab_data::js;
use statlab_data::regional::Regional;

fn stat_name(stat: &str) -> Localized {
    match stat {
        "sum" => results::bcStatSum,
        "mean" => results::statMean,
        "median" => results::statMedian,
        "minimum" => results::statMinimum,
        "maximum" => results::statMaximum,
        "stdev" => results::statStDev,
        "count" => results::bcStatCount,
        _ => results::bcStatMissing,
    }
}

/// `ADDITIVE_STATS`: the statistics whose bars may be stacked into a total.
const ADDITIVE_STATS: [&str; 3] = ["sum", "count", "missing"];

fn write_percent(value: Option<f64>, regional: Regional) -> String {
    value.map_or_else(|| "*".to_owned(), |value| format!("{}%", tick(value, 1.0, regional)))
}

fn number(value: f64) -> String {
    js::number_to_string(value)
}

/// A list of names: "A, B and C".
fn list_of(names: &[String], t: Say) -> String {
    match names {
        [] | [_] => names.join(""),
        [rest @ .., last] => t.v(results::bcListAnd, &[("list", &rest.join(", ")), ("last", last)]),
    }
}

// ——— Bar chart ———

fn stacked_of(result: &BarChartResult) -> bool {
    result.layout == "stack" && result.inner.is_some()
}

/// A bar's place: its category and its series.
#[derive(Clone, Copy)]
struct Bar {
    o: usize,
    i: usize,
    value: f64,
}

pub fn bar_chart_view(result: &BarChartResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let bars = result.bars.as_str();
    let stat = result.stat.as_deref();
    let percents = result.percents.as_ref();
    let integer = bars == "counts" || stat == Some("count") || stat == Some("missing");
    let at = |list: &Vec<Vec<Option<f64>>>, o: usize, i: usize| list.get(o).and_then(|row| row.get(i)).copied().flatten();
    // A bar's value as the table and the labels write it.
    let write_value = |value: Option<f64>| {
        let Some(value) = value else { return "*".to_owned() };
        if integer {
            return tick(value, 0.0, regional);
        }
        if matches!(stat, Some("mean" | "median" | "stdev")) {
            return statistic(Some(value), result.decimals, regional);
        }
        tick(value, result.decimals, regional)
    };
    let shown = |o: usize, i: usize| match percents {
        Some(percents) => at(percents, o, i),
        None => at(&result.values, o, i),
    };
    let write_shown = |o: usize, i: usize| match percents {
        Some(percents) => write_percent(at(percents, o, i), regional),
        None => write_value(at(&result.values, o, i)),
    };
    let inner_count = result.inner.as_ref().map_or(1, Vec::len);
    let n_at = |o: usize, i: usize| result.n.as_ref().and_then(|n| n.get(o)).and_then(|row| row.get(i)).copied().unwrap_or(f64::NAN);

    // Names: what a bar measures, the axis and the legend.
    let stat_text = stat.map_or_else(String::new, |stat| t.t(stat_name(stat)));
    let single_y = if result.y_names.len() == 1 { Some(result.y_names[0].as_str()) } else { None };
    let single_y_truthy = single_y.filter(|name| !name.is_empty());
    let measure = match bars {
        "counts" => t.t(results::bcStatCount),
        "function" => match single_y_truthy {
            Some(name) => t.v(results::bcOf, &[("stat", &stat_text), ("name", name)]),
            None => stat_text.clone(),
        },
        _ => single_y.map_or_else(|| t.t(results::bcValue), str::to_owned),
    };
    let what = match bars {
        "counts" => result.category_names.join(", "),
        "function" => {
            if single_y_truthy.is_some() {
                measure.clone()
            } else {
                t.v(results::bcOf, &[("stat", &stat_text), ("name", &result.y_names.join(", "))])
            }
        }
        _ => result.y_names.join(", "),
    };
    let title = if bars != "counts" && !result.category_names.is_empty() {
        t.v(results::bcTitleBy, &[("what", &what), ("by", &result.category_names.join(", "))])
    } else {
        t.v(results::bcTitle, &[("what", &what)])
    };
    let several_ys = result.y_names.len() > 1;
    let outer_name = result
        .category_names
        .first()
        .cloned()
        .unwrap_or_else(|| t.t(if bars == "table" { results::bcRow } else { results::graphVariable }));
    let inner_name: Option<String> = result.inner.as_ref().map(|_| {
        if several_ys {
            t.t(results::graphVariable)
        } else {
            result.category_names.get(1).cloned().unwrap_or_else(|| "undefined".to_owned())
        }
    });
    let value_head = match bars {
        "counts" => t.t(results::bcStatCount),
        "function" => stat_text.clone(),
        _ => t.t(results::bcValue),
    };
    let percent_head =
        if result.percent == "category" { t.v(results::bcPercentWithin, &[("name", &outer_name)]) } else { t.t(results::bcPercentHead) };
    let bar_name = |o: usize, i: usize| match &result.inner {
        None => result.outer[o].clone(),
        Some(inner) => format!("{}, {}", result.outer[o], inner[i]),
    };

    // The table: a row per bar.
    let mut head = vec![outer_name.clone()];
    head.extend(inner_name.clone());
    head.push(value_head);
    if percents.is_some() {
        head.push(percent_head);
    }
    if result.n.is_some() {
        head.push(t.t(results::statN));
    }
    let mut rows: Vec<CellsRow> = Vec::new();
    for (o, outer) in result.outer.iter().enumerate() {
        for i in 0..inner_count {
            let inner = result.inner.as_ref().map(|inner| inner[i].clone());
            let mut cells = vec![outer.clone()];
            let mut values = vec![None];
            if let Some(inner) = inner {
                cells.push(inner);
                values.push(None);
            }
            cells.push(write_value(at(&result.values, o, i)));
            values.push(at(&result.values, o, i));
            if let Some(percents) = percents {
                cells.push(write_percent(at(percents, o, i), regional));
                values.push(at(percents, o, i));
            }
            if result.n.is_some() {
                cells.push(number(n_at(o, i)));
                values.push(Some(n_at(o, i)));
            }
            rows.push(CellsRow { cells, values });
        }
    }
    let label_columns = if inner_name.is_some() { 2 } else { 1 };
    let head_count = head.len();
    let numeric = (0..head_count).map(|i| i >= label_columns).collect();
    let titles =
        (0..head_count).map(|i| if result.n.is_some() && i == head_count - 1 { Some(t.t(results::bcNTitle)) } else { None }).collect();
    let tables = vec![ViewTable { table: cells_table(head, &rows, numeric), titles: Some(titles), caption: None }];

    // The reading.
    let mut explain: Vec<String> = Vec::new();
    // In plain words: the tallest and the shortest bar (or stack), as the reading writes them.
    let mut tallest: Option<[String; 4]> = None;
    let present: Vec<Bar> = (0..result.outer.len())
        .flat_map(|o| (0..inner_count).map(move |i| (o, i)))
        .filter_map(|(o, i)| shown(o, i).map(|value| Bar { o, i, value }))
        .collect();
    if present.is_empty() {
        explain.push(t.t(results::bcExplainEmpty));
    } else {
        if bars == "counts" {
            let total = result.values.iter().fold(0.0, |sum, row| sum + row.iter().fold(0.0, |s, v| s + v.unwrap_or(0.0)));
            explain.push(t.v(
                results::bcExplainCounts,
                &[
                    ("n", &number(total)),
                    ("k", &result.outer.len().to_string()),
                    ("name", result.category_names.first().map_or("undefined", String::as_str)),
                ],
            ));
        }
        if stacked_of(result) && result.percent != "category" {
            // Stacks: their heights are the categories' totals.
            let stacks: Vec<(String, f64)> = result
                .outer
                .iter()
                .enumerate()
                .filter_map(|(o, name)| {
                    let row: Vec<f64> = (0..inner_count).filter_map(|i| shown(o, i)).collect();
                    if row.is_empty() { None } else { Some((name.clone(), row.iter().fold(0.0, |sum, v| sum + v))) }
                })
                .collect();
            let write = |value: f64| if percents.is_some() { write_percent(Some(value), regional) } else { write_value(Some(value)) };
            if let Some(first) = stacks.first() {
                let mut top = first;
                let mut bottom = first;
                for stack in &stacks[1..] {
                    if stack.1 > top.1 {
                        top = stack;
                    }
                    if stack.1 < bottom.1 {
                        bottom = stack;
                    }
                }
                if stacks.len() > 1 && top.1 != bottom.1 {
                    tallest = Some([top.0.clone(), write(top.1), bottom.0.clone(), write(bottom.1)]);
                    explain.push(t.v(
                        results::bcExplainStackRange,
                        &[("top", &top.0), ("topValue", &write(top.1)), ("bottom", &bottom.0), ("bottomValue", &write(bottom.1))],
                    ));
                }
            }
        } else {
            let mut top = present[0];
            let mut bottom = present[0];
            for &bar in &present[1..] {
                if bar.value > top.value {
                    top = bar;
                }
                if bar.value < bottom.value {
                    bottom = bar;
                }
            }
            // Percents within a category compare shares, whatever the bars' heights.
            let range = if result.percent == "category" { results::bcExplainShareRange } else { results::bcExplainRange };
            if present.len() > 1 && top.value != bottom.value {
                tallest = Some([
                    bar_name(top.o, top.i),
                    write_shown(top.o, top.i),
                    bar_name(bottom.o, bottom.i),
                    write_shown(bottom.o, bottom.i),
                ]);
                explain.push(t.v(
                    range,
                    &[
                        ("top", &bar_name(top.o, top.i)),
                        ("topValue", &write_shown(top.o, top.i)),
                        ("bottom", &bar_name(bottom.o, bottom.i)),
                        ("bottomValue", &write_shown(bottom.o, bottom.i)),
                    ],
                ));
            } else if present.len() > 1 {
                explain.push(t.v(results::bcExplainEqual, &[("value", &write_shown(top.o, top.i))]));
            }
        }
        if result.percent == "category" && result.inner.is_some() {
            explain.push(t.v(results::bcExplainWithin, &[("name", &outer_name), ("inner", inner_name.as_deref().unwrap_or(""))]));
        }
        if result.percent == "total" {
            explain.push(t.t(results::bcExplainTotal));
        }
        let additive = stat.is_none_or(|stat| ADDITIVE_STATS.contains(&stat));
        if !additive {
            explain.push(t.t(results::bcExplainSpread));
        }
        if result.layout == "stack" && result.inner.is_some() && !additive {
            explain.push(t.t(results::bcExplainStackedStat));
        }
        if result.n.as_ref().is_some_and(|n| n.iter().any(|row| row.iter().any(|&n| n > 0.0 && n < 3.0))) {
            explain.push(t.t(results::bcExplainFew));
        }
    }
    if result.missing == 1.0 {
        explain.push(t.t(results::bcExplainMissingOne));
    } else if result.missing > 1.0 {
        explain.push(t.v(results::bcExplainMissing, &[("n", &number(result.missing))]));
    }

    // The chart, when every series can have a color of its own.
    let mut graphs: Vec<ViewGraph> = Vec::new();
    let too_many = result.inner.as_ref().is_some_and(|inner| inner.len() > CATEGORY_FILLS.len());
    if too_many {
        explain.push(t.v(
            results::bcExplainTooMany,
            &[
                ("name", inner_name.as_deref().unwrap_or("")),
                ("k", &result.inner.as_ref().map_or(0, Vec::len).to_string()),
                ("max", &CATEGORY_FILLS.len().to_string()),
            ],
        ));
    } else if !present.is_empty() {
        let series: Option<Vec<BarSeries>> = result
            .inner
            .as_ref()
            .map(|inner| inner.iter().enumerate().map(|(i, name)| BarSeries { name: name.clone(), color: CATEGORY_FILLS[i] }).collect());
        let stacked = result.layout == "stack" && series.is_some();
        let subtitle = match result.percent.as_str() {
            "total" => Some(t.t(results::bcSubtitleTotal)),
            "category" => Some(t.v(results::bcSubtitleWithin, &[("name", &outer_name)])),
            _ => None,
        };
        let tips: Vec<Vec<String>> = (0..result.outer.len())
            .map(|o| {
                (0..inner_count)
                    .map(|i| {
                        let mut parts = vec![match percents {
                            Some(percents) => {
                                format!("{} ({})", write_percent(at(percents, o, i), regional), write_value(at(&result.values, o, i)))
                            }
                            None => write_value(at(&result.values, o, i)),
                        }];
                        if result.n.is_some() {
                            parts.push(t.v(results::bcTipN, &[("n", &number(n_at(o, i)))]));
                        }
                        format!("{}: {}", bar_name(o, i), parts.join(", "))
                    })
                    .collect()
            })
            .collect();
        let parts: Vec<String> =
            present.iter().take(12).map(|bar| format!("{} {}", bar_name(bar.o, bar.i), write_shown(bar.o, bar.i))).collect();
        let key = series.as_ref().map(|_| {
            t.v(if stacked { results::bcKeyStack } else { results::bcKeyCluster }, &[("name", inner_name.as_deref().unwrap_or(""))])
        });
        graphs.push(ViewGraph {
            title: title.clone(),
            drawing: bar_chart_drawing(&BarChartInput {
                title: title.clone(),
                subtitle,
                label: format!("{title}. {}{}", parts.join("; "), if present.len() > 12 { "…" } else { "." }),
                x_title: result.category_names.first().cloned().or_else(|| if bars == "table" { Some(t.t(results::bcRow)) } else { None }),
                y_title: if percents.is_some() { t.t(results::bcPercentHead) } else { measure.clone() },
                categories: result.outer.clone(),
                series,
                legend_title: inner_name.clone(),
                stacked,
                values: (0..result.outer.len()).map(|o| (0..inner_count).map(|i| shown(o, i)).collect()).collect(),
                tips,
                texts: if result.labels {
                    Some(
                        (0..result.outer.len())
                            .map(|o| (0..inner_count).map(|i| shown(o, i).map(|_| write_shown(o, i))).collect())
                            .collect(),
                    )
                } else {
                    None
                },
                integer: integer && percents.is_none(),
                decimal: chart_decimal(regional),
            }),
            parts: Vec::new(),
            key,
        });
    }

    let mut glossary: Vec<GlossaryEntry> = vec![entry(t.t(results::bcGlossaryTerm), t.t(results::bcGlossary))];
    if result.inner.is_some() {
        let stacked = stacked_of(result);
        glossary.push(entry(
            t.t(if stacked { results::bcGlossaryStackTerm } else { results::bcGlossaryClusterTerm }),
            t.t(if stacked { results::bcGlossaryStack } else { results::bcGlossaryCluster }),
        ));
    }
    if result.percent == "category" {
        glossary.push(entry(t.t(results::bcGlossaryWithinTerm), t.t(results::bcGlossaryWithin)));
    }
    let mut plain = vec![plain::p("plainBarWhat")];
    if let Some([top, top_value, bottom, bottom_value]) = tallest {
        let s = serde_json::Value::String;
        plain.push(plain::m(
            "plainBarTop",
            &[("top", s(top)), ("topValue", s(top_value)), ("bottom", s(bottom)), ("bottomValue", s(bottom_value))],
        ));
    }
    plain.push(plain::p("plainBarNext"));
    let plain = render(&plain, 0.0, regional, lang);
    let details = render(&[plain::p("detailsBar")], 0.0, regional, lang);
    ResultView { plain, details, tables, graphs, explain, glossary }
}

// ——— Pie chart ———

/// Each category's color, the same in every pie: in the order they first get a slice, then neutral.
fn slice_colors(charts: &[Pie]) -> Vec<(String, ColorRole)> {
    let mut colors: Vec<(String, ColorRole)> = Vec::new();
    for pie in charts {
        for slice in &pie.slices {
            if let Some(label) = &slice.label
                && !colors.iter().any(|(name, _)| name == label)
            {
                let color = CATEGORY_FILLS.get(colors.len()).copied().unwrap_or(ColorRole::Muted);
                colors.push((label.clone(), color));
            }
        }
    }
    colors
}

pub fn pie_chart_view(result: &PieChartResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let table = result.pies == "table";
    let write_count = |value: f64| tick(value, if is_integer(value) { 0.0 } else { js::max(1.0, result.decimals) }, regional);
    let colors = slice_colors(&result.charts);
    let mut tables: Vec<ViewTable> = Vec::new();
    let mut graphs: Vec<ViewGraph> = Vec::new();
    let mut explain: Vec<String> = Vec::new();
    let several = result.charts.len() > 1;
    let mut other = false;
    let mut plain = vec![plain::p("plainPieWhat")];

    for pie in &result.charts {
        let name = match &pie.group {
            None => pie.variable.clone(),
            Some(group) => {
                t.v(results::pcNameBy, &[("name", &pie.variable), ("by", result.by_name.as_deref().unwrap_or("")), ("group", group)])
            }
        };
        let title = t.v(results::pcTitle, &[("name", &name)]);
        let mut sentences: Vec<String> = Vec::new();
        let value_head = if table { pie.variable.clone() } else { t.t(results::bcStatCount) };
        let first_head =
            if table { result.category_name.clone().unwrap_or_else(|| t.t(results::paCategory)) } else { pie.variable.clone() };
        let rows: Vec<CellsRow> = pie
            .categories
            .iter()
            .map(|c| CellsRow {
                cells: vec![c.label.clone(), write_count(c.count), write_percent(c.percent, regional)],
                values: vec![None, Some(c.count), c.percent],
            })
            .collect();
        tables.push(ViewTable {
            caption: if several { Some(title.clone()) } else { None },
            table: cells_table(vec![first_head, value_head, t.t(results::bcPercentHead)], &rows, vec![false, true, true]),
            titles: None,
        });

        let slices: Vec<&PieSlice> = pie.slices.iter().filter(|slice| slice.count > 0.0).collect();
        if slices.is_empty() || pie.total <= 0.0 {
            sentences.push(t.t(results::pcExplainEmpty));
        } else {
            let label_of = |slice: &PieSlice| slice.label.clone().unwrap_or_else(|| t.t(results::paOther));
            let named: Vec<&PieSlice> = slices.iter().copied().filter(|slice| slice.label.is_some()).collect();
            let top = match named.first() {
                Some(&first) => named[1..].iter().fold(first, |a, &b| if b.count > a.count { b } else { a }),
                None => slices[0],
            };
            let s = serde_json::Value::String;
            plain.push(plain::m(
                "plainPieTop",
                &[
                    ("name", s(name.clone())),
                    ("top", s(label_of(top))),
                    ("percent", s(write_percent(top.percent, regional))),
                    ("total", s(write_count(pie.total))),
                ],
            ));
            sentences.push(t.v(
                if top.percent.is_some_and(|percent| percent > 50.0) { results::pcExplainHalf } else { results::pcExplainTop },
                &[("top", &label_of(top)), ("percent", &write_percent(top.percent, regional)), ("total", &write_count(pie.total))],
            ));
            if named.len() >= 3 {
                let mut sorted = named.clone();
                sorted.sort_by(|x, y| y.count.partial_cmp(&x.count).unwrap_or(std::cmp::Ordering::Equal));
                let (a, b) = (sorted[0], sorted[1]);
                sentences.push(t.v(
                    results::pcExplainTwo,
                    &[
                        ("a", a.label.as_deref().unwrap_or("")),
                        ("b", b.label.as_deref().unwrap_or("")),
                        ("percent", &write_percent(Some(((a.count + b.count) / pie.total) * 100.0), regional)),
                    ],
                ));
            }
            let combined = slices.iter().copied().find(|slice| slice.label.is_none());
            if let Some(combined) = combined {
                other = true;
                let inside: Vec<String> = pie
                    .categories
                    .iter()
                    .filter(|c| c.count > 0.0 && !named.iter().any(|slice| slice.label.as_deref() == Some(c.label.as_str())))
                    .map(|c| c.label.clone())
                    .collect();
                sentences.push(if inside.len() <= 5 {
                    t.v(
                        results::pcExplainOther,
                        &[("names", &list_of(&inside, t)), ("percent", &write_percent(combined.percent, regional))],
                    )
                } else {
                    t.v(
                        results::pcExplainOtherMany,
                        &[("k", &number(combined.combined)), ("percent", &write_percent(combined.percent, regional))],
                    )
                });
            }
            if slices.len() > 6 {
                sentences.push(t.v(results::pcExplainMany, &[("k", &slices.len().to_string())]));
            }

            let text = |count: f64, percent: Option<f64>| match result.labels.as_str() {
                "count" => write_count(count),
                "both" => format!("{} ({})", write_count(count), write_percent(percent, regional)),
                _ => write_percent(percent, regional),
            };
            let other_tip = |slice: &PieSlice| t.v(results::paOtherTip, &[("count", &number(slice.combined))]);
            graphs.push(ViewGraph {
                title: title.clone(),
                drawing: pie_chart_drawing(&PieChartInput {
                    title: title.clone(),
                    subtitle: Some(t.v(results::pcSubtitle, &[("total", &write_count(pie.total))])),
                    label: format!(
                        "{title}. {}.",
                        slices
                            .iter()
                            .map(|slice| format!("{} {}", label_of(slice), write_percent(slice.percent, regional)))
                            .collect::<Vec<_>>()
                            .join("; ")
                    ),
                    slices: slices
                        .iter()
                        .map(|slice| PieSliceInput {
                            name: slice.label.clone().unwrap_or_else(|| other_tip(slice)),
                            value: slice.count,
                            color: match &slice.label {
                                None => ColorRole::Muted,
                                Some(label) => colors.iter().find(|(name, _)| name == label).map_or(ColorRole::Muted, |(_, color)| *color),
                            },
                            text: text(slice.count, slice.percent),
                            tip: t.v(
                                results::paTip,
                                &[
                                    ("label", &slice.label.clone().unwrap_or_else(|| other_tip(slice))),
                                    ("count", &write_count(slice.count)),
                                    ("percent", &write_percent(slice.percent, regional)),
                                ],
                            ),
                        })
                        .collect(),
                }),
                parts: Vec::new(),
                key: combined.map(|_| t.t(results::pcKeyOther)),
            });
        }
        if pie.missing == 1.0 {
            sentences.push(t.t(results::bcExplainMissingOne));
        } else if pie.missing > 1.0 {
            sentences
                .push(t.v(if table { results::pcExplainMissingValues } else { results::bcExplainMissing }, &[("n", &number(pie.missing))]));
        }
        explain.push(if several { format!("{name}: {}", sentences.join(" ")) } else { sentences.join(" ") });
    }
    if result.missing_by > 0.0 {
        explain
            .push(t.v(results::paExplainMissingBy, &[("n", &number(result.missing_by)), ("by", result.by_name.as_deref().unwrap_or(""))]));
    }
    if several && graphs.len() > 1 {
        explain.push(t.t(results::pcExplainCompare));
    }

    let mut glossary: Vec<GlossaryEntry> = vec![entry(t.t(results::pcGlossaryTerm), t.t(results::pcGlossary))];
    if other {
        glossary.push(entry(t.t(results::paOther), t.v(results::pcGlossaryOther, &[("max", &CATEGORY_FILLS.len().to_string())])));
    }
    plain.push(plain::p("plainPieNext"));
    let plain = render(&plain, 0.0, regional, lang);
    let details = render(&[plain::p("detailsPie")], 0.0, regional, lang);
    ResultView { plain, details, tables, graphs, explain, glossary }
}
