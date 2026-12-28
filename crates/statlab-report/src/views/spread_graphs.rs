//! Graph › Dotplot and Graph › Interval plot as views (`spreadGraphsView.ts`): the numbers behind
//! each row of dots or each interval, the graphs, a reading in words and a glossary.

use super::descriptive::statistic;
use super::graphs::{cell, count, data, distinct, missing_sentence};
use super::pareto::is_integer;
use super::result_strings as results;
use super::results::{DotRow, DotplotResult, IntervalPlotResult, IntervalRow, PooledStdev};
use super::{GlossaryEntry, NamedRow, ResultView, Say, ViewGraph, ViewTable, chart_decimal, entry, join_present, named_table, tick};
use crate::charts::axes::{log10, pow10};
use crate::charts::dotplot::{DotStacks, DotplotInput, dotplot_drawing};
use crate::charts::groups::{GroupFrameInput, IntervalMark, interval_drawing};
use crate::i18n::Lang;
use statlab_data::js;
use statlab_data::regional::Regional;

/// What the two kinds of row share.
trait Row {
    fn variable(&self) -> &str;
    fn group(&self) -> Option<&str>;
}

impl Row for DotRow {
    fn variable(&self) -> &str {
        &self.variable
    }
    fn group(&self) -> Option<&str> {
        self.group.as_deref()
    }
}

impl Row for IntervalRow {
    fn variable(&self) -> &str {
        &self.variable
    }
    fn group(&self) -> Option<&str> {
        self.group.as_deref()
    }
}

fn row_name(row: &dyn Row) -> String {
    match row.group() {
        None => row.variable().to_owned(),
        Some(group) => format!("{}, {group}", row.variable()),
    }
}

fn axis_label(row: &dyn Row) -> String {
    row.group().unwrap_or(row.variable()).to_owned()
}

/// One graph's rows: for every variable together, or for one variable by group.
struct GraphSet<'a, R> {
    variable: Option<String>,
    rows: Vec<&'a R>,
}

/// The graphs: one for every variable together, or one per variable by group.
fn graph_sets<'a, R: Row>(rows: &'a [R], group_name: Option<&str>) -> Vec<GraphSet<'a, R>> {
    if group_name.is_none() {
        return vec![GraphSet { variable: None, rows: rows.iter().collect() }];
    }
    distinct(rows.iter().map(|row| row.variable().to_owned()))
        .into_iter()
        .map(|variable| GraphSet { rows: rows.iter().filter(|row| row.variable() == variable).collect(), variable: Some(variable) })
        .collect()
}

/// The tables' name columns and their headings.
fn name_head(group_name: Option<&str>, t: Say) -> Vec<String> {
    match group_name {
        None => vec![t.t(results::graphVariable)],
        Some(group_name) => vec![t.t(results::graphVariable), group_name.to_owned()],
    }
}

fn names_of(row: &dyn Row, group_name: Option<&str>) -> Vec<String> {
    match group_name {
        None => vec![row.variable().to_owned()],
        Some(_) => vec![row.variable().to_owned(), row.group().unwrap_or("").to_owned()],
    }
}

fn number(value: f64) -> String {
    js::number_to_string(value)
}

// ——— Dotplot ———

/// Decimals that write the interval width and the centers exactly.
pub(super) fn width_decimals(width: f64) -> f64 {
    js::max(0.0, js::min(10.0, -(log10(width) + 1e-9).floor()))
}

pub fn dotplot_view(result: &DotplotResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let stat = |value: Option<f64>, decimals: f64| statistic(value, decimals, regional);
    let group_name = result.group_name.as_deref();
    let names = name_head(group_name, t);
    let mut head = names.clone();
    head.extend([
        t.t(results::statN),
        t.t(results::statNMissing),
        t.t(results::statMean),
        t.t(results::statStDev),
        t.t(results::statMinimum),
        t.t(results::statMedian),
        t.t(results::statMaximum),
    ]);
    let rows: Vec<NamedRow> = result
        .rows
        .iter()
        .map(|row| NamedRow {
            names: names_of(row, group_name),
            cells: vec![
                count(row.n),
                count(row.missing),
                cell(row.mean, row.decimals, regional),
                cell(row.stdev, row.decimals, regional),
                cell(row.minimum, row.decimals, regional),
                cell(row.median, row.decimals, regional),
                cell(row.maximum, row.decimals, regional),
            ],
        })
        .collect();
    let table_data = named_table(head, names.len(), &rows);
    let wd = width_decimals(result.width);
    let at = |value: f64| tick(value, wd, regional);
    let width = at(result.width);
    let resolution = result.rows.iter().fold(0.0, |most, row| js::max(most, row.decimals));
    let exact = (result.width - pow10(-resolution)).abs() < 1e-12;

    let mut graphs: Vec<ViewGraph> = Vec::new();
    for (plot, set) in graph_sets(&result.rows, group_name).into_iter().enumerate() {
        let rows: Vec<&DotRow> = set.rows.iter().copied().filter(|row| row.n > 0.0).collect();
        if rows.is_empty() {
            continue;
        }
        let variables = distinct(rows.iter().map(|row| row.variable.clone()));
        let name = set.variable.clone().unwrap_or_else(|| variables.join(", "));
        let title = match group_name {
            None => t.v(results::dotTitle, &[("name", &name)]),
            Some(group) => t.v(results::dotTitleBy, &[("name", &name), ("group", group)]),
        };
        let parts: Vec<String> = rows
            .iter()
            .map(|row| {
                t.v(
                    results::dotLabelPart,
                    &[
                        ("name", &axis_label(*row)),
                        ("n", &number(row.n)),
                        ("min", &data(row.minimum, row.decimals, regional)),
                        ("max", &data(row.maximum, row.decimals, regional)),
                    ],
                )
            })
            .collect();
        let tips: Vec<Box<dyn Fn(f64, f64) -> String + '_>> = rows
            .iter()
            .map(|&row| {
                Box::new(move |center: f64, n: f64| {
                    t.v(
                        if n == 1.0 { results::dotTipOne } else { results::dotTip },
                        &[("name", &row_name(row)), ("at", &at(center)), ("count", &number(n))],
                    )
                }) as Box<dyn Fn(f64, f64) -> String + '_>
            })
            .collect();
        let (drawing, per_dot) = dotplot_drawing(&DotplotInput {
            title: title.clone(),
            x_title: if variables.len() == 1 { variables[0].clone() } else { t.t(results::graphData) },
            label: format!("{title}. {}.", parts.join("; ")),
            width: result.width,
            rows: rows
                .iter()
                .enumerate()
                .map(|(i, row)| DotStacks {
                    name: axis_label(*row),
                    centers: row.centers.clone(),
                    counts: row.counts.clone(),
                    tip: tips[i].as_ref(),
                })
                .collect(),
            decimal: chart_decimal(regional),
        });
        let key = t.v(if per_dot == 1.0 { results::dotKey } else { results::dotKeyMany }, &[("width", &width), ("n", &number(per_dot))]);
        graphs.push(ViewGraph { title, drawing, parts: Vec::new(), key: Some(key) }.as_plot(plot));
    }

    let mut explain: Vec<String> = graph_sets(&result.rows, group_name)
        .iter()
        .map(|set| {
            let mut sentences: Vec<String> = Vec::new();
            let listed: &[&DotRow] = if set.rows.len() <= 12 { &set.rows } else { &[] };
            for row in listed {
                let name = row_name(*row);
                if row.n == 0.0 {
                    sentences.push(t.v(results::graphExplainEmpty, &[("name", &name)]));
                    continue;
                }
                let most = row.counts.iter().fold(f64::NEG_INFINITY, |most, &count| js::max(most, count));
                let tallest = row.counts.iter().position(|&count| count == most);
                let tallest_count = tallest.map(|i| row.counts[i]);
                let min = data(row.minimum, row.decimals, regional);
                let max = data(row.maximum, row.decimals, regional);
                sentences.push(if row.n == 1.0 {
                    t.v(results::ivpExplainOne, &[("name", &name), ("value", &min)])
                } else if tallest_count == Some(1.0) {
                    t.v(
                        results::dotExplainApart,
                        &[
                            ("name", &name),
                            ("n", &number(row.n)),
                            ("min", &min),
                            ("max", &max),
                            ("median", &stat(row.median, row.decimals)),
                        ],
                    )
                } else {
                    let at_text = tallest.and_then(|i| row.centers.get(i)).map_or_else(|| "undefined".to_owned(), |&center| at(center));
                    t.v(
                        results::dotExplain,
                        &[
                            ("name", &name),
                            ("n", &number(row.n)),
                            ("min", &min),
                            ("max", &max),
                            ("median", &stat(row.median, row.decimals)),
                            ("at", &at_text),
                            ("count", &tallest_count.map_or_else(|| "undefined".to_owned(), number)),
                        ],
                    )
                });
                sentences.extend(missing_sentence(row.missing, t));
            }
            let present: Vec<&DotRow> = set.rows.iter().copied().filter(|row| row.n > 0.0 && row.median.is_some()).collect();
            if present.len() > 1 {
                let median = |row: &DotRow| row.median.unwrap_or(f64::NAN);
                let mut low = present[0];
                let mut high = present[0];
                for &row in &present[1..] {
                    if median(row) < median(low) {
                        low = row;
                    }
                    if median(row) > median(high) {
                        high = row;
                    }
                }
                if low.median != high.median {
                    sentences.push(t.v(
                        results::dotExplainCompare,
                        &[
                            ("low", &stat(low.median, low.decimals)),
                            ("lowName", &axis_label(low)),
                            ("high", &stat(high.median, high.decimals)),
                            ("highName", &axis_label(high)),
                        ],
                    ));
                }
            }
            sentences.join(" ")
        })
        .collect();
    if result.rows.iter().any(|row| row.n > 0.0) {
        explain.push(t.v(if exact { results::dotExplainResolution } else { results::dotExplainWidth }, &[("width", &width)]));
    }

    let mut titles: Vec<Option<String>> = names.iter().map(|_| None).collect();
    titles.extend([Some(t.t(results::statNTitle)), Some(t.t(results::statNMissingTitle)), None, Some(t.t(results::statStDevTitle))]);
    ResultView {
        plain: Vec::new(),
        details: Vec::new(),
        tables: vec![ViewTable { table: table_data, titles: Some(titles), caption: None }],
        graphs,
        explain,
        glossary: vec![
            entry(t.t(results::dotGlossaryTerm), t.t(results::dotGlossary)),
            entry(t.t(results::dotGlossaryWidthTerm), t.t(results::dotGlossaryWidth)),
            entry(t.t(results::statMedian), t.t(results::dotGlossaryMedian)),
        ],
    }
}

// ——— Interval plot ———

pub fn interval_view(result: &IntervalPlotResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let stat = |value: Option<f64>, decimals: f64| statistic(value, decimals, regional);
    let ci = result.bars == "ci";
    let level = result.level.map_or_else(String::new, |level| tick(level, if is_integer(level) { 0.0 } else { 1.0 }, regional));
    let group_name = result.group_name.as_deref();
    let names = name_head(group_name, t);
    let mut head = names.clone();
    head.extend([
        t.t(results::statN),
        t.t(results::statNMissing),
        t.t(results::statMean),
        t.t(results::statStDev),
        t.t(results::statSEMean),
        t.t(results::ipLower),
        t.t(results::ipUpper),
    ]);
    let caption = if ci {
        t.v(if result.pooled.is_some() { results::ipCaptionCiPooled } else { results::ipCaptionCi }, &[("level", &level)])
    } else {
        t.t(if result.pooled.is_some() { results::ipCaptionSePooled } else { results::ipCaptionSe })
    };
    let rows: Vec<NamedRow> = result
        .rows
        .iter()
        .map(|row| NamedRow {
            names: names_of(row, group_name),
            cells: vec![
                count(row.n),
                count(row.missing),
                cell(row.mean, row.decimals, regional),
                cell(row.stdev, row.decimals, regional),
                cell(row.se, row.decimals, regional),
                cell(row.lower, row.decimals, regional),
                cell(row.upper, row.decimals, regional),
            ],
        })
        .collect();
    let table_data = named_table(head, names.len(), &rows);
    let mut titles: Vec<Option<String>> = names.iter().map(|_| None).collect();
    titles.extend([
        Some(t.t(results::statNTitle)),
        Some(t.t(results::statNMissingTitle)),
        None,
        Some(t.t(results::statStDevTitle)),
        Some(t.t(results::statSEMeanTitle)),
    ]);
    let mut tables = vec![ViewTable { caption: Some(caption), table: table_data, titles: Some(titles) }];
    let pooled_of = |variable: &str| -> Option<&PooledStdev> {
        result.pooled.as_ref().and_then(|pooled| pooled.iter().find(|p| p.variable == variable))
    };
    if let Some(pooled) = &result.pooled {
        let decimals =
            |variable: &str| result.rows.iter().filter(|row| row.variable == variable).fold(0.0, |most, row| js::max(most, row.decimals));
        let rows: Vec<NamedRow> = pooled
            .iter()
            .map(|p| NamedRow { names: vec![p.variable.clone()], cells: vec![cell(p.stdev, decimals(&p.variable), regional), count(p.df)] })
            .collect();
        tables.push(ViewTable {
            caption: Some(t.t(results::ipPooledCaption)),
            table: named_table(vec![t.t(results::graphVariable), t.t(results::ipPooledStDev), t.t(results::ipDf)], 1, &rows),
            titles: Some(vec![None, Some(t.t(results::ipPooledStDevTitle)), Some(t.t(results::ipDfTitle))]),
        });
    }

    let mut graphs: Vec<ViewGraph> = Vec::new();
    for (plot, set) in graph_sets(&result.rows, group_name).into_iter().enumerate() {
        let values: Vec<f64> = set
            .rows
            .iter()
            .flat_map(|row| [row.lower, row.upper, row.mean].into_iter().flatten().chain(row.values.iter().flatten().copied()))
            .collect();
        if values.is_empty() {
            continue;
        }
        let variables = distinct(set.rows.iter().map(|row| row.variable.clone()));
        let name = set.variable.clone().unwrap_or_else(|| variables.join(", "));
        let title = match group_name {
            None => t.v(results::ipTitle, &[("name", &name)]),
            Some(group) => t.v(results::ipTitleBy, &[("name", &name), ("group", group)]),
        };
        let pooled = set.variable.as_deref().and_then(pooled_of);
        let subtitle = [
            if ci { t.v(results::ipSubtitleCi, &[("level", &level)]) } else { t.t(results::ipSubtitleSe) },
            pooled.map_or_else(String::new, |pooled| t.v(results::ipSubtitlePooled, &[("sd", &stat(pooled.stdev, set.rows[0].decimals))])),
        ]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
        let value_tips: Vec<Box<dyn Fn(f64) -> String + '_>> = set
            .rows
            .iter()
            .map(|&row| {
                Box::new(move |value: f64| {
                    t.v(results::valueTip, &[("name", &row_name(row)), ("value", &data(Some(value), row.decimals, regional))])
                }) as Box<dyn Fn(f64) -> String + '_>
            })
            .collect();
        let marks: Vec<Option<IntervalMark>> = set
            .rows
            .iter()
            .enumerate()
            .map(|(i, row)| {
                let mean = row.mean?;
                Some(IntervalMark {
                    mean,
                    lower: row.lower,
                    upper: row.upper,
                    values: if result.show_data { row.values.clone() } else { None },
                    tip: if row.lower.is_none() {
                        t.v(results::meanTip, &[("name", &row_name(*row)), ("mean", &stat(row.mean, row.decimals))])
                    } else {
                        t.v(
                            results::ipTip,
                            &[
                                ("name", &row_name(*row)),
                                ("mean", &stat(row.mean, row.decimals)),
                                ("lower", &stat(row.lower, row.decimals)),
                                ("upper", &stat(row.upper, row.decimals)),
                            ],
                        )
                    },
                    value_tip: Some(value_tips[i].as_ref()),
                })
            })
            .collect();
        let parts: Vec<String> = set
            .rows
            .iter()
            .filter(|row| row.lower.is_some())
            .map(|row| {
                t.v(
                    results::ipLabelPart,
                    &[
                        ("name", &axis_label(*row)),
                        ("mean", &stat(row.mean, row.decimals)),
                        ("lower", &stat(row.lower, row.decimals)),
                        ("upper", &stat(row.upper, row.decimals)),
                    ],
                )
            })
            .collect();
        let drawing = interval_drawing(
            &GroupFrameInput {
                title: title.clone(),
                subtitle: Some(subtitle),
                x_title: result.group_name.clone(),
                y_title: Some(if variables.len() == 1 { variables[0].clone() } else { t.t(results::graphData) }),
                label: format!("{title}. {}.", parts.join("; ")),
                labels: set.rows.iter().map(|row| axis_label(*row)).collect(),
                lo: values.iter().fold(f64::INFINITY, |lo, &value| js::min(lo, value)),
                hi: values.iter().fold(f64::NEG_INFINITY, |hi, &value| js::max(hi, value)),
                decimal: chart_decimal(regional),
            },
            &marks,
        );
        let key = join_present(&[
            if ci { t.v(results::ipKeyCi, &[("level", &level)]) } else { t.t(results::ipKeySe) },
            if result.show_data { t.t(results::ipKeyData) } else { String::new() },
        ]);
        graphs.push(ViewGraph { title, drawing, parts: Vec::new(), key: Some(key) }.as_plot(plot));
    }

    let mut explain: Vec<String> = graph_sets(&result.rows, group_name)
        .iter()
        .map(|set| {
            let mut sentences: Vec<String> = Vec::new();
            let listed: &[&IntervalRow] = if set.rows.len() <= 12 { &set.rows } else { &[] };
            for row in listed {
                let name = row_name(*row);
                let n = number(row.n);
                let mean = stat(row.mean, row.decimals);
                let lower = stat(row.lower, row.decimals);
                let upper = stat(row.upper, row.decimals);
                let vars = [("name", name.as_str()), ("n", &n), ("mean", &mean), ("lower", &lower), ("upper", &upper), ("level", &level)];
                if row.n == 0.0 {
                    sentences.push(t.v(results::graphExplainEmpty, &[("name", &name)]));
                } else if row.lower.is_none() {
                    sentences.push(t.v(results::ipExplainOne, &[("name", &name), ("value", &data(row.mean, row.decimals, regional))]));
                } else {
                    sentences.push(t.v(if ci { results::ipExplainCi } else { results::ipExplainSe }, &vars));
                }
                sentences.extend(missing_sentence(row.missing, t));
            }
            let pooled = set.variable.as_deref().and_then(pooled_of);
            if let Some(pooled) = pooled
                && pooled.stdev.is_some()
            {
                sentences
                    .push(t.v(results::ipExplainPooled, &[("sd", &stat(pooled.stdev, set.rows[0].decimals)), ("df", &number(pooled.df))]));
            }
            let present: Vec<&IntervalRow> =
                set.rows.iter().copied().filter(|row| row.mean.is_some() && row.lower.is_some() && row.upper.is_some()).collect();
            if present.len() > 1 {
                let mean = |row: &IntervalRow| row.mean.unwrap_or(f64::NAN);
                let (mut low, mut high) = (0, 0);
                for i in 1..present.len() {
                    if mean(present[i]) < mean(present[low]) {
                        low = i;
                    }
                    if mean(present[i]) > mean(present[high]) {
                        high = i;
                    }
                }
                let (low, high) = (present[low], present[high]);
                if !std::ptr::eq(low, high) && low.mean != high.mean {
                    let vars = [("low", axis_label(low)), ("high", axis_label(high))];
                    let vars = [(vars[0].0, vars[0].1.as_str()), (vars[1].0, vars[1].1.as_str())];
                    if !ci {
                        sentences.push(t.v(results::ipExplainCompareSe, &vars));
                    } else {
                        let apart = low.upper.unwrap_or(f64::NAN) < high.lower.unwrap_or(f64::NAN);
                        sentences.push(t.v(if apart { results::ipExplainApart } else { results::ipExplainOverlap }, &vars));
                    }
                }
            }
            sentences.join(" ")
        })
        .collect();
    if result.rows.iter().any(|row| row.lower.is_some()) {
        explain.push(t.t(if ci { results::ipExplainRead } else { results::ipExplainSeRead }));
    }

    let mut glossary: Vec<GlossaryEntry> = vec![
        if ci {
            entry(t.t(results::glossaryCiTerm), t.v(results::ipGlossaryCi, &[("level", &level)]))
        } else {
            entry(t.t(results::ipGlossarySeTerm), t.t(results::ipGlossarySe))
        },
        entry(t.t(results::statSEMean), t.t(results::glossarySEMean)),
    ];
    if result.pooled.is_some() {
        glossary.push(entry(t.t(results::ipPooledStDev), t.t(results::ipGlossaryPooled)));
    }
    ResultView { plain: Vec::new(), details: Vec::new(), tables, graphs, explain, glossary }
}
