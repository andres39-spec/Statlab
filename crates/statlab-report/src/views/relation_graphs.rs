//! Graph › Scatterplot, Matrix plot and Bubble plot as views (`relationGraphsView.ts`):
//! correlations and least-squares lines in tables, the graphs, a reading in words and a glossary.

use super::descriptive::statistic;
use super::distribution_plot::short_number;
use super::result_strings as results;
use super::results::{BubblePlotResult, LineFit, MatrixPlotResult, ScatterplotResult};
use super::{
    Cell, GlossaryEntry, NamedRow, ResultView, Say, TableData, ViewGraph, ViewTable, chart_decimal, entry, join_present, list_separator,
    named_table, numeric_column, text_column, tick,
};
use crate::charts::axes::log10;
use crate::charts::matrix_plot::{MatrixInput, MatrixLayout, matrix_drawing};
use crate::charts::scatter::{Bubbles, Fit, ScatterInput, ScatterSeries, scatter_drawing};
use crate::i18n::{Lang, Localized};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

fn r3(r: Option<f64>, regional: Regional) -> Cell {
    Cell { shown: r.map_or_else(|| "*".to_owned(), |r| tick(r, 3.0, regional)), value: r }
}

/// A coefficient to 5 significant digits, keeping trailing zeros so a column of them lines up.
fn coefficient(value: Option<f64>, regional: Regional) -> Cell {
    let Some(x) = value else { return Cell { shown: "*".to_owned(), value } };
    let size = x.abs();
    if size == 0.0 {
        return Cell { shown: "0".to_owned(), value };
    }
    if !(1e-4..1e6).contains(&size) {
        return Cell { shown: short_number(x, regional), value };
    }
    Cell { shown: tick(x, js::max(0.0, 4.0 - log10(size).floor()), regional), value }
}

fn percent(rsq: Option<f64>, regional: Regional) -> Cell {
    Cell {
        shown: rsq.map_or_else(|| "*".to_owned(), |rsq| format!("{}%", tick(rsq * 100.0, 1.0, regional))),
        value: rsq.map(|rsq| rsq * 100.0),
    }
}

/// How strong a straight-line relationship is, from |r| (0.2 or more).
fn strength(r: f64) -> Localized {
    let a = r.abs();
    if a >= 0.9 {
        results::relVeryStrong
    } else if a >= 0.7 {
        results::relStrong
    } else if a >= 0.4 {
        results::relModerate
    } else {
        results::relWeak
    }
}

/// “r = 0.957: a very strong positive straight-line relationship”
fn correlation_words(r: f64, regional: Regional, lang: Lang) -> String {
    let t = Say(lang);
    let kind = t.t(strength(r));
    if r.abs() < 0.2 {
        return t.v(results::relSentenceNone, &[("r", &tick(r, 3.0, regional))]);
    }
    t.v(
        if r > 0.0 { results::relSentencePositive } else { results::relSentenceNegative },
        &[("r", &tick(r, 3.0, regional)), ("strength", &kind)],
    )
}

/// “Ra = 0.18128 + 9.4702 Feed”
fn equation(y: &str, x: &str, fit: &LineFit, regional: Regional) -> String {
    let intercept = fit.intercept.unwrap_or(f64::NAN);
    let slope = fit.slope.unwrap_or(f64::NAN);
    let b0 = short_number(intercept, regional);
    let sign = if slope < 0.0 { '−' } else { '+' };
    format!("{y} = {b0} {sign} {} {x}", short_number(slope.abs(), regional))
}

fn missing_rows(missing: f64, t: Say) -> Vec<String> {
    if missing == 1.0 {
        vec![t.t(results::relMissingOne)]
    } else if missing > 1.0 {
        vec![t.v(results::relMissing, &[("missing", &js::number_to_string(missing))])]
    } else {
        Vec::new()
    }
}

fn number(value: f64) -> String {
    js::number_to_string(value)
}

// ——— Scatterplot ———

pub fn scatter_view(result: &ScatterplotResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let linear = result.line == "linear";
    let group_name = result.group_name.as_deref();
    let grouped = group_name.is_some();
    let mut head = vec![t.t(results::relY), t.t(results::relX)];
    head.extend(group_name.map(str::to_owned));
    head.push(t.t(results::statN));
    head.push(t.t(results::relR));
    if linear {
        head.extend([t.t(results::relIntercept), t.t(results::relSlope), "S".to_owned(), t.t(results::relRsq)]);
    }
    let rows: Vec<NamedRow> = result
        .pairs
        .iter()
        .flat_map(|pair| {
            pair.groups.iter().map(move |group| {
                let mut names = vec![pair.y.name.clone(), pair.x.name.clone()];
                if grouped {
                    names.push(group.group.clone().unwrap_or_default());
                }
                let mut cells =
                    vec![Cell { shown: group.x.len().to_string(), value: Some(group.x.len() as f64) }, r3(group.fit.r, regional)];
                if linear {
                    cells.extend([
                        coefficient(group.fit.intercept, regional),
                        coefficient(group.fit.slope, regional),
                        Cell { shown: statistic(group.fit.s, pair.y.decimals, regional), value: group.fit.s },
                        percent(group.fit.rsq, regional),
                    ]);
                }
                NamedRow { names, cells }
            })
        })
        .collect();
    let labels = if grouped { 3 } else { 2 };
    let mut titles: Vec<Option<String>> = vec![None; labels];
    titles.extend([Some(t.t(results::relNTitle)), Some(t.t(results::relRTitle))]);
    if linear {
        titles.extend([None, Some(t.t(results::relSlopeTitle)), Some(t.t(results::relSTitle)), Some(t.t(results::relRsqTitle))]);
    }
    let tables = vec![ViewTable {
        caption: Some(t.t(if linear { results::relFitsCaption } else { results::relCorrelationCaption })),
        table: named_table(head, labels, &rows),
        titles: Some(titles),
    }];

    let mut graphs: Vec<ViewGraph> = Vec::new();
    let mut explain: Vec<String> = Vec::new();
    for (plot, pair) in result.pairs.iter().enumerate() {
        let shown: Vec<_> = pair.groups.iter().filter(|group| !group.x.is_empty()).collect();
        let title = match group_name {
            Some(group) => t.v(results::scatterTitleBy, &[("y", &pair.y.name), ("x", &pair.x.name), ("group", group)]),
            None => t.v(results::scatterTitle, &[("y", &pair.y.name), ("x", &pair.x.name)]),
        };
        if shown.is_empty() {
            explain.push(t.v(results::relExplainEmpty, &[("y", &pair.y.name), ("x", &pair.x.name)]));
            continue;
        }
        let value = |v: f64, decimals: f64| tick(v, decimals, regional);
        let only = if grouped { None } else { Some(shown[0]) };
        let subtitle = only.filter(|only| linear && only.fit.slope.is_some()).map(|only| {
            [
                equation(&pair.y.name, &pair.x.name, &only.fit, regional),
                format!("S {}", statistic(only.fit.s, pair.y.decimals, regional)),
                only.fit.rsq.map_or_else(String::new, |_| format!("{} {}", t.t(results::relRsq), percent(only.fit.rsq, regional).shown)),
            ]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
        });
        let n: usize = shown.iter().map(|group| group.x.len()).sum();
        let label = match only.and_then(|only| only.fit.r) {
            Some(r) => t.v(results::scatterLabel, &[("title", &title), ("n", &n.to_string()), ("r", &tick(r, 3.0, regional))]),
            None => t.v(results::scatterLabelNoR, &[("title", &title), ("n", &n.to_string())]),
        };
        let tips: Vec<Box<dyn Fn(usize) -> String + '_>> = shown
            .iter()
            .map(|&group| {
                Box::new(move |i: usize| {
                    let text = t.v(
                        results::scatterTip,
                        &[
                            ("x", &pair.x.name),
                            ("xv", &value(group.x[i], pair.x.decimals)),
                            ("y", &pair.y.name),
                            ("yv", &value(group.y[i], pair.y.decimals)),
                        ],
                    );
                    match &group.group {
                        None => text,
                        Some(name) => format!("{text} ({name})"),
                    }
                }) as Box<dyn Fn(usize) -> String + '_>
            })
            .collect();
        let drawing = scatter_drawing(&ScatterInput {
            title: title.clone(),
            subtitle,
            x_title: pair.x.name.clone(),
            y_title: pair.y.name.clone(),
            label,
            series: shown
                .iter()
                .enumerate()
                .map(|(k, group)| ScatterSeries {
                    name: group.group.clone(),
                    x: group.x.clone(),
                    y: group.y.clone(),
                    sizes: None,
                    labels: None,
                    tip: tips[k].as_ref(),
                    line: match (linear, group.fit.slope, group.fit.intercept) {
                        (true, Some(slope), Some(intercept)) => {
                            Some((Fit { intercept, slope }, equation(&pair.y.name, &pair.x.name, &group.fit, regional)))
                        }
                        _ => None,
                    },
                    connect: result.line == "connect",
                })
                .collect(),
            decimal: chart_decimal(regional),
            bubbles: None,
        });
        let key = join_present(&[
            t.t(results::scatterKey),
            if linear {
                t.t(results::scatterKeyLine)
            } else if result.line == "connect" {
                t.t(results::scatterKeyConnect)
            } else {
                String::new()
            },
            group_name.map_or_else(String::new, |group| t.v(results::scatterKeyGroups, &[("group", group)])),
        ]);
        graphs.push(ViewGraph { title, drawing, parts: Vec::new(), key: Some(key) }.as_plot(plot));

        let mut sentences: Vec<String> = Vec::new();
        for group in &shown {
            let name = group.group.as_ref().map_or_else(String::new, |group| t.v(results::relInGroup, &[("group", group)]));
            let head = t.v(
                results::relExplainPoints,
                &[("n", &group.x.len().to_string()), ("y", &pair.y.name), ("x", &pair.x.name), ("where", &name)],
            );
            sentences.push(match group.fit.r {
                None => format!("{head} {}", t.t(results::relExplainNoR)),
                Some(r) => format!("{head} {}", correlation_words(r, regional, lang)),
            });
            if let (true, Some(slope), Some(_)) = (linear, group.fit.slope, group.fit.intercept) {
                sentences.push(t.v(
                    results::relExplainLine,
                    &[
                        ("equation", &equation(&pair.y.name, &pair.x.name, &group.fit, regional)),
                        ("x", &pair.x.name),
                        ("y", &pair.y.name),
                        ("slope", &short_number(slope, regional)),
                    ],
                ));
                if group.fit.rsq.is_some() && group.fit.s.is_some() {
                    sentences.push(t.v(
                        results::relExplainFit,
                        &[
                            ("rsq", &percent(group.fit.rsq, regional).shown),
                            ("y", &pair.y.name),
                            ("s", &statistic(group.fit.s, pair.y.decimals, regional)),
                        ],
                    ));
                }
            }
        }
        sentences.extend(missing_rows(pair.missing, t));
        explain.push(sentences.join(" "));
    }
    if !graphs.is_empty() {
        explain.push(t.t(results::relExplainRead));
    }
    let mut glossary: Vec<GlossaryEntry> = vec![entry(t.t(results::relR), t.t(results::relGlossaryR))];
    if linear {
        glossary.push(entry(t.t(results::relGlossaryLineTerm), t.t(results::relGlossaryLine)));
        glossary.push(entry(t.t(results::relRsq), t.t(results::relGlossaryRsq)));
        glossary.push(entry("S".to_owned(), t.t(results::relGlossaryS)));
    }
    ResultView { plain: Vec::new(), details: Vec::new(), tables, graphs, explain, glossary }
}

// ——— Matrix plot ———

/// A triangle below the diagonal of a k × k table, as rows of text and columns of numbers.
fn triangle(
    head: &[String],
    names: &[String],
    variable: String,
    shown: &dyn Fn(usize, usize) -> String,
    value: &dyn Fn(usize, usize) -> Option<f64>,
) -> TableData {
    let k = names.len();
    let before = &names[..k.saturating_sub(1)];
    let after = names.get(1..).unwrap_or(&[]);
    let mut columns = vec![text_column(&variable, after.iter().cloned())];
    for (j, name) in before.iter().enumerate() {
        columns.push(numeric_column(name, (0..after.len()).map(|a| if j <= a { value(a + 1, j) } else { None })));
    }
    TableData {
        head: head.to_vec(),
        rows: after
            .iter()
            .enumerate()
            .map(|(a, name)| {
                std::iter::once(name.clone())
                    .chain((0..before.len()).map(|j| if j <= a { shown(a + 1, j) } else { String::new() }))
                    .collect()
            })
            .collect(),
        numeric: (0..head.len()).map(|i| i > 0).collect(),
        sheet: Worksheet { columns },
    }
}

pub fn matrix_view(result: &MatrixPlotResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let names: Vec<String> = result.variables.iter().map(|v| v.name.clone()).collect();
    let k = names.len();
    let r_at = |i: usize, j: usize| result.r.get(i).and_then(|row| row.get(j)).copied().flatten();
    let n_at = |i: usize, j: usize| result.n.get(i).and_then(|row| row.get(j)).copied().unwrap_or(f64::NAN);
    // The correlations below the diagonal, as a triangle.
    let mut head = vec![String::new()];
    head.extend(names[..k.saturating_sub(1)].iter().cloned());
    let correlation_table = triangle(&head, &names, t.t(results::graphVariable), &|i, j| r3(r_at(i, j), regional).shown, &r_at);
    let mut tables = vec![ViewTable { caption: Some(t.t(results::matrixCorrelationCaption)), table: correlation_table, titles: None }];
    struct Pair {
        i: usize,
        j: usize,
        r: Option<f64>,
        n: f64,
    }
    let pairs: Vec<Pair> =
        (0..k).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| Pair { i, j, r: r_at(i, j), n: n_at(i, j) }).collect();
    let mut counts: Vec<f64> = Vec::new();
    for pair in &pairs {
        // `new Set(...)`: SameValueZero, so NaN is one value.
        if !counts.iter().any(|&n| n == pair.n || (n.is_nan() && pair.n.is_nan())) {
            counts.push(pair.n);
        }
    }
    if counts.len() > 1 {
        tables.push(ViewTable {
            caption: Some(t.t(results::matrixNCaption)),
            table: triangle(&head, &names, t.t(results::graphVariable), &|i, j| number(n_at(i, j)), &|i, j| Some(n_at(i, j))),
            titles: None,
        });
    }

    let title = match &result.group_name {
        None => t.v(results::matrixTitle, &[("names", &names.join(", "))]),
        Some(group) => t.v(results::matrixTitleBy, &[("names", &names.join(", ")), ("group", group)]),
    };
    let value = |i: usize, v: f64| tick(v, result.variables[i].decimals, regional);
    let mut strongest: Vec<&Pair> = pairs.iter().filter(|p| p.r.is_some()).collect();
    strongest.sort_by(|a, b| {
        let (a, b) = (a.r.unwrap_or(f64::NAN).abs(), b.r.unwrap_or(f64::NAN).abs());
        b.partial_cmp(&a).unwrap_or(std::cmp::Ordering::Equal)
    });
    let lower = result.layout == "lower";
    let tip = |i: usize, j: usize, row: usize| {
        let at = |i: usize| result.variables[i].values.get(row).copied().flatten().unwrap_or(f64::NAN);
        let text = t.v(results::matrixTip, &[("y", &names[i]), ("yv", &value(i, at(i))), ("x", &names[j]), ("xv", &value(j, at(j)))]);
        match &result.groups {
            Some(groups) => {
                let group = groups.get(row).and_then(|&g| result.group_names.get(g)).map_or("undefined", String::as_str);
                format!("{text} ({group})")
            }
            None => text,
        }
    };
    let drawing = matrix_drawing(&MatrixInput {
        title: title.clone(),
        label: t.v(
            results::matrixLabel,
            &[
                ("title", &title),
                ("k", &k.to_string()),
                ("panels", &number((k * k.saturating_sub(1)) as f64 / if lower { 2.0 } else { 1.0 })),
            ],
        ),
        names: names.clone(),
        values: result.variables.iter().map(|v| v.values.clone()).collect(),
        groups: result.groups.clone(),
        group_names: result.group_names.clone(),
        layout: if lower { MatrixLayout::Lower } else { MatrixLayout::Full },
        lines: result.fits.as_ref().map(|fits| {
            fits.iter()
                .map(|row| {
                    row.iter()
                        .map(|cell| {
                            cell.as_ref().map(|cell| {
                                cell.iter()
                                    .map(|fit| match (fit.slope, fit.intercept) {
                                        (Some(slope), Some(intercept)) => Some(Fit { intercept, slope }),
                                        _ => None,
                                    })
                                    .collect()
                            })
                        })
                        .collect()
                })
                .collect()
        }),
        tip: &tip,
        decimal: chart_decimal(regional),
    });
    let key = join_present(&[
        t.t(results::matrixKey),
        if result.line { t.t(results::matrixKeyLine) } else { String::new() },
        match result.group_name.as_deref() {
            Some(group) if !group.is_empty() => t.v(results::scatterKeyGroups, &[("group", group)]),
            _ => String::new(),
        },
    ]);
    let graphs = vec![ViewGraph { title, drawing, parts: Vec::new(), key: Some(key) }];

    let mut sentences: Vec<String> = Vec::new();
    let r_of = |p: &Pair| p.r.unwrap_or(f64::NAN);
    if let Some(top) = strongest.first() {
        sentences.push(t.v(
            results::matrixExplainTop,
            &[("a", &names[top.j]), ("b", &names[top.i]), ("words", &correlation_words(r_of(top), regional, lang))],
        ));
        let others: Vec<&&Pair> = strongest[1..].iter().filter(|p| r_of(p).abs() >= 0.5).take(4).collect();
        if !others.is_empty() {
            let list = others
                .iter()
                .map(|p| format!("{} – {} (r = {})", names[p.j], names[p.i], tick(r_of(p), 2.0, regional)))
                .collect::<Vec<_>>()
                .join(list_separator(regional));
            sentences.push(t.v(results::matrixExplainOthers, &[("threshold", &tick(0.5, 1.0, regional)), ("list", &list)]));
        }
        let weak = strongest.iter().filter(|p| r_of(p).abs() < 0.3).count();
        let threshold = tick(0.3, 1.0, regional);
        if weak == 1 {
            sentences.push(t.v(results::matrixExplainWeakOne, &[("threshold", &threshold)]));
        } else if weak > 1 {
            sentences.push(t.v(results::matrixExplainWeak, &[("count", &weak.to_string()), ("threshold", &threshold)]));
        }
    } else {
        sentences.push(t.t(results::matrixExplainNone));
    }
    let explain = vec![sentences.join(" "), t.t(results::matrixExplainRead)];
    let mut glossary: Vec<GlossaryEntry> =
        vec![entry(t.t(results::matrixGlossaryTerm), t.t(results::matrixGlossary)), entry(t.t(results::relR), t.t(results::relGlossaryR))];
    if result.line {
        glossary.push(entry(t.t(results::relGlossaryLineTerm), t.t(results::relGlossaryLine)));
    }
    ResultView { plain: Vec::new(), details: Vec::new(), tables, graphs, explain, glossary }
}

// ——— Bubble plot ———

pub fn bubble_view(result: &BubblePlotResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let variables = [&result.x, &result.y, &result.size];
    let cell = |value: Option<f64>, decimals: f64| Cell { shown: statistic(value, decimals, regional), value };
    let n = result.points.len();
    let head = vec![
        t.t(results::graphVariable),
        t.t(results::statN),
        t.t(results::statMean),
        t.t(results::statStDev),
        t.t(results::statMinimum),
        t.t(results::statMaximum),
    ];
    let rows: Vec<NamedRow> = variables
        .iter()
        .map(|v| NamedRow {
            names: vec![v.name.clone()],
            cells: vec![
                Cell { shown: n.to_string(), value: Some(n as f64) },
                cell(v.mean, v.decimals),
                cell(v.stdev, v.decimals),
                cell(v.minimum, v.decimals),
                cell(v.maximum, v.decimals),
            ],
        })
        .collect();
    let table_data = named_table(head, 1, &rows);
    let value = |v: f64, decimals: f64| tick(v, decimals, regional);
    let group_name = result.group_name.as_deref();
    let grouped = group_name.is_some();
    let title = match group_name {
        Some(group) => t.v(results::bubbleTitleBy, &[("y", &result.y.name), ("x", &result.x.name), ("group", group)]),
        None => t.v(results::bubbleTitle, &[("y", &result.y.name), ("x", &result.x.name)]),
    };
    let mut graphs: Vec<ViewGraph> = Vec::new();
    let tip = |i: usize| {
        let p = &result.points[i];
        let where_ = [p.label.clone(), p.group.and_then(|g| result.group_names.get(g).cloned())]
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        let text = t.v(
            results::bubbleTip,
            &[
                ("x", &result.x.name),
                ("xv", &value(p.x, result.x.decimals)),
                ("y", &result.y.name),
                ("yv", &value(p.y, result.y.decimals)),
                ("size", &result.size.name),
                ("sv", &value(p.size, result.size.decimals)),
            ],
        );
        if where_.is_empty() { text } else { format!("{text} ({where_})") }
    };
    if n > 0 {
        let sets: Vec<(Option<String>, Vec<usize>)> = if grouped {
            result
                .group_names
                .iter()
                .enumerate()
                .map(|(g, name)| {
                    (Some(name.clone()), result.points.iter().enumerate().filter(|(_, p)| p.group == Some(g)).map(|(i, _)| i).collect())
                })
                .collect()
        } else {
            vec![(None, (0..n).collect())]
        };
        let sets: Vec<(Option<String>, Vec<usize>)> = sets.into_iter().filter(|(_, indices)| !indices.is_empty() || grouped).collect();
        let tips: Vec<Box<dyn Fn(usize) -> String + '_>> =
            sets.iter().map(|(_, indices)| Box::new(|k: usize| tip(indices[k])) as Box<dyn Fn(usize) -> String + '_>).collect();
        let format = |v: f64| short_number(v, regional);
        let drawing = scatter_drawing(&ScatterInput {
            title: title.clone(),
            subtitle: Some(t.v(results::bubbleSubtitle, &[("size", &result.size.name)])),
            x_title: result.x.name.clone(),
            y_title: result.y.name.clone(),
            label: t.v(results::bubbleLabel, &[("title", &title), ("n", &n.to_string()), ("size", &result.size.name)]),
            series: sets
                .iter()
                .enumerate()
                .map(|(s, (name, indices))| ScatterSeries {
                    name: name.clone(),
                    x: indices.iter().map(|&i| result.points[i].x).collect(),
                    y: indices.iter().map(|&i| result.points[i].y).collect(),
                    sizes: Some(indices.iter().map(|&i| result.points[i].size).collect()),
                    labels: Some(indices.iter().map(|&i| result.points[i].label.clone()).collect()),
                    tip: tips[s].as_ref(),
                    line: None,
                    connect: false,
                })
                .collect(),
            decimal: chart_decimal(regional),
            bubbles: Some(Bubbles { name: result.size.name.clone(), format: &format }),
        });
        let key = join_present(&[
            t.v(results::bubbleKey, &[("x", &result.x.name), ("y", &result.y.name), ("size", &result.size.name)]),
            group_name.map_or_else(String::new, |group| t.v(results::bubbleKeyGroups, &[("group", group)])),
        ]);
        graphs.push(ViewGraph { title, drawing, parts: Vec::new(), key: Some(key) });
    }

    let mut sentences: Vec<String> = Vec::new();
    if n == 0 {
        sentences.push(t.t(results::bubbleExplainEmpty));
    } else {
        sentences.push(t.v(results::bubbleExplainCount, &[("n", &n.to_string())]));
        if let Some(r) = result.r {
            sentences.push(format!(
                "{} {}",
                t.v(results::bubbleExplainPosition, &[("x", &result.x.name), ("y", &result.y.name)]),
                correlation_words(r, regional, lang)
            ));
        }
        let by_label = |i: usize| {
            let p = &result.points[i];
            p.label
                .clone()
                .unwrap_or_else(|| t.v(results::bubbleRow, &[("x", &value(p.x, result.x.decimals)), ("y", &value(p.y, result.y.decimals))]))
        };
        let (mut big, mut small) = (0, 0);
        for (i, p) in result.points.iter().enumerate() {
            if p.size > result.points[big].size {
                big = i;
            }
            if p.size < result.points[small].size {
                small = i;
            }
        }
        if big != small {
            sentences.push(t.v(
                results::bubbleExplainSizes,
                &[
                    ("big", &by_label(big)),
                    ("bigSize", &value(result.points[big].size, result.size.decimals)),
                    ("small", &by_label(small)),
                    ("smallSize", &value(result.points[small].size, result.size.decimals)),
                    ("size", &result.size.name),
                ],
            ));
        }
    }
    sentences.extend(missing_rows(result.missing, t));
    if result.negative == 1.0 {
        sentences.push(t.t(results::bubbleExplainNegativeOne));
    } else if result.negative > 1.0 {
        sentences.push(t.v(results::bubbleExplainNegative, &[("count", &number(result.negative))]));
    }
    let mut explain = vec![sentences.join(" ")];
    if n > 0 {
        explain.push(t.t(results::bubbleExplainRead));
    }
    ResultView {
        plain: Vec::new(),
        details: Vec::new(),
        tables: vec![ViewTable {
            caption: Some(t.t(results::bubbleCaption)),
            table: table_data,
            titles: Some(vec![None, Some(t.t(results::statNTitle)), None, Some(t.t(results::statStDevTitle))]),
        }],
        graphs,
        explain,
        glossary: vec![
            entry(t.t(results::bubbleGlossaryTerm), t.t(results::bubbleGlossary)),
            entry(t.t(results::relR), t.t(results::relGlossaryR)),
        ],
    }
}
