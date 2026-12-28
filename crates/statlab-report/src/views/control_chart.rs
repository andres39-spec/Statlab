//! Control charts as views (`controlChartView.ts`): the chart (one or two panels), tables of the
//! estimates, the limits and the points that fail each test, a reading in words and a glossary.

use super::descriptive::statistic;
use super::result_strings as results;
use super::results::{ControlChartResult, ControlChartRow, ControlPanelResult};
use super::{
    GlossaryEntry, ResultView, Say, TableData, ViewGraph, ViewTable, capitalized, chart_decimal, entry, join_present, list_separator,
    numeric_column, text_column, tick,
};
use crate::charts::control_chart::{ControlChartInput, ControlPanel, LineLabels, Stage, control_chart_panels};
use crate::charts::shapes::stack_drawings;
use crate::i18n::strings as ui;
use crate::i18n::{Lang, Localized};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

/// The control charts' families (`ChartFamily`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    Subgroups,
    Individuals,
    Attributes,
}

/// `familyOf`.
pub fn family_of(kind: &str) -> Family {
    match kind {
        "i-mr" | "i" | "mr" => Family::Individuals,
        "p" | "np" | "c" | "u" => Family::Attributes,
        _ => Family::Subgroups,
    }
}

fn chart_name(kind: &str) -> Localized {
    match kind {
        "xbar-r" => results::ccChartXbarR,
        "xbar-s" => results::ccChartXbarS,
        "xbar" => results::ccChartXbar,
        "r" => results::ccChartR,
        "s" => results::ccChartS,
        "i-mr" => results::ccChartIMR,
        "i" => results::ccChartI,
        "mr" => results::ccChartMR,
        "p" => results::ccChartP,
        "np" => results::ccChartNP,
        "c" => results::ccChartC,
        _ => results::ccChartU,
    }
}

pub(crate) fn panel_name(statistic: &str) -> Localized {
    match statistic {
        "xbar" => results::ccPanelXbar,
        "r" => results::ccPanelR,
        "s" => results::ccPanelS,
        "i" => results::ccPanelI,
        "mr" => results::ccPanelMR,
        "p" => results::ccPanelP,
        "np" => results::ccPanelNP,
        "c" => results::ccPanelC,
        _ => results::ccPanelU,
    }
}

fn y_title(statistic: &str) -> Localized {
    match statistic {
        "xbar" => results::ccYXbar,
        "r" => results::ccYR,
        "s" => results::ccYS,
        "i" => results::ccYI,
        "mr" => results::ccYMR,
        "p" => results::ccYP,
        "np" => results::ccYNP,
        "c" => results::ccYC,
        _ => results::ccYU,
    }
}

/// `TEST_TEXT`: what each test looks for.
pub fn test_text(test: f64) -> Option<Localized> {
    [ui::ccTest1, ui::ccTest2, ui::ccTest3, ui::ccTest4, ui::ccTest5, ui::ccTest6, ui::ccTest7, ui::ccTest8]
        .get((test as usize).wrapping_sub(1))
        .copied()
        .filter(|_| test.fract() == 0.0)
}

/// Decimals for a panel's numbers: two more than the data for means and ranges, as for other
/// statistics; proportions and rates get at least 4.
pub(crate) fn decimals_for(statistic: &str, row: &ControlChartRow) -> f64 {
    match statistic {
        "p" | "u" => js::max(4.0, row.decimals + 2.0),
        "np" | "c" => 2.0,
        _ => row.decimals + 2.0,
    }
}

/// `list.slice(from, to)`, clamped as JavaScript clamps it.
fn sliced<T>(list: &[T], from: usize, to: usize) -> &[T] {
    let to = to.min(list.len());
    if from >= to { &[] } else { &list[from..to] }
}

/// The values a list takes, written once: "12.5", or "12.1 to 12.9" when they change.
pub(crate) fn span_of(
    values: &[Option<f64>],
    from: usize,
    to: usize,
    write: &dyn Fn(Option<f64>) -> String,
    t: Say,
) -> (String, Option<f64>) {
    let present: Vec<f64> = sliced(values, from, to).iter().filter_map(|value| *value).collect();
    if present.is_empty() {
        return ("*".to_owned(), None);
    }
    let low = present.iter().fold(f64::INFINITY, |a, &b| js::min(a, b));
    let high = present.iter().fold(f64::NEG_INFINITY, |a, &b| js::max(a, b));
    if write(Some(low)) == write(Some(high)) {
        return (write(Some(low)), Some(low));
    }
    (t.v(results::ccRange, &[("low", &write(Some(low))), ("high", &write(Some(high)))]), None)
}

fn text_table(head: Vec<String>, rows: Vec<Vec<String>>, numeric: Vec<bool>, values: Option<&[Vec<Option<f64>>]>) -> TableData {
    let columns = head
        .iter()
        .enumerate()
        .map(|(i, name)| match values {
            Some(values) if numeric[i] => numeric_column(name, values.iter().map(|row| row.get(i).copied().flatten())),
            _ => text_column(name, rows.iter().map(|row| row.get(i).cloned().unwrap_or_default())),
        })
        .collect();
    TableData { head, rows, numeric, sheet: Worksheet { columns } }
}

fn number(value: f64) -> String {
    js::number_to_string(value)
}

pub(super) fn join_tests(tests: &[f64], t: Say) -> String {
    if tests.len() == 1 {
        return t.v(results::ccTestOne, &[("test", &number(tests[0]))]);
    }
    let (last, rest) = tests.split_last().map_or((String::from("undefined"), &[][..]), |(last, rest)| (number(*last), rest));
    let list = rest.iter().map(|&test| number(test)).collect::<Vec<_>>().join(", ") + &t.t(results::ccAnd) + &last;
    t.v(results::ccTestMany, &[("tests", &list)])
}

/// Point i's tests, from the panel's list of failing points per test.
pub(crate) fn failures_by_point(panel: &ControlPanelResult, length: usize) -> Vec<Vec<f64>> {
    let mut out = vec![Vec::new(); length];
    for entry in &panel.tests {
        for &point in &entry.points {
            if let Some(tests) = out.get_mut(point) {
                tests.push(entry.test);
            }
        }
    }
    out
}

/// The last value of a list that is not null.
fn last(list: &[Option<f64>]) -> Option<f64> {
    list.iter().rev().find_map(|value| *value)
}

/// A panel ready to draw, with its tooltips and line labels, and the reading of its tests (None when it runs none).
pub struct DrawnPanel<'a> {
    pub y_title: String,
    pub values: Vec<Option<f64>>,
    pub center: Vec<Option<f64>>,
    pub ucl: Vec<Option<f64>>,
    pub lcl: Vec<Option<f64>>,
    pub failures: Vec<Vec<f64>>,
    pub labels: LineLabels,
    pub tip: Box<dyn Fn(usize, f64) -> String + 'a>,
    pub reading: Option<String>,
}

impl DrawnPanel<'_> {
    /// The panel as the chart takes it.
    pub fn panel(&self) -> ControlPanel<'_> {
        ControlPanel {
            y_title: self.y_title.clone(),
            values: self.values.clone(),
            center: self.center.clone(),
            ucl: self.ucl.clone(),
            lcl: self.lcl.clone(),
            failures: self.failures.clone(),
            labels: self.labels.clone(),
            tip: self.tip.as_ref(),
            observations: None,
            levels: None,
        }
    }
}

/// A panel's point by name: its label, or "observation 3" / "sample 3".
fn point_name(row: &ControlChartRow, family: Family, i: usize, t: Say) -> String {
    match &row.labels {
        Some(labels) => labels.get(i).filter(|label| !label.is_empty()).cloned().unwrap_or_else(|| "*".to_owned()),
        None => t.v(
            if family == Family::Individuals { results::ccPointObservation } else { results::ccPointSample },
            &[("i", &(i + 1).to_string())],
        ),
    }
}

/// The worksheet rows behind a point: "row 4" or "rows 4–8".
fn rows_text(row: &ControlChartRow, i: usize, t: Say) -> String {
    let (first, last) = row.rows.get(i).copied().unwrap_or((f64::NAN, f64::NAN));
    if first == last {
        t.v(results::ccRow, &[("first", &number(first))])
    } else {
        t.v(results::ccRows, &[("first", &number(first)), ("last", &number(last))])
    }
}

pub fn drawn_panel<'a>(
    panel: &'a ControlPanelResult,
    row: &'a ControlChartRow,
    family: Family,
    regional: Regional,
    t: Say,
) -> DrawnPanel<'a> {
    let points = row.rows.len();
    let decimals = decimals_for(&panel.statistic, row);
    let write = move |value: Option<f64>| value.map_or("*".to_owned(), |value| tick(value, decimals, regional));
    let panel_text = t.t(panel_name(&panel.statistic));
    let failed = failures_by_point(panel, points);
    let line = |name: Localized, value: Option<f64>| {
        value.map(|value| t.v(results::ccLineLabel, &[("line", &t.t(name)), ("value", &write(Some(value)))]))
    };
    let failed_for_tip = failed.clone();
    let tip = move |i: usize, value: f64| {
        let mut tip = t.v(
            results::ccTip,
            &[("At", &capitalized(&point_name(row, family, i, t))), ("rows", &rows_text(row, i, t)), ("value", &write(Some(value)))],
        );
        if let Some(Some(size)) = row.sizes.as_ref().and_then(|sizes| sizes.get(i))
            && family == Family::Subgroups
        {
            tip = t.v(results::ccTipSize, &[("tip", &tip), ("n", &number(*size))]);
        }
        match failed_for_tip.get(i) {
            Some(tests) if !tests.is_empty() => t.v(results::ccTipFails, &[("tip", &tip), ("tests", &join_tests(tests, t))]),
            _ => tip,
        }
    };
    let drawn = |reading: Option<String>| DrawnPanel {
        y_title: t.t(y_title(&panel.statistic)),
        values: panel.values.clone(),
        center: panel.center.clone(),
        ucl: panel.ucl.clone(),
        lcl: panel.lcl.clone(),
        failures: failed
            .iter()
            .map(|tests| if tests.is_empty() { Vec::new() } else { vec![tests.iter().fold(f64::INFINITY, |a, &b| js::min(a, b))] })
            .collect(),
        labels: LineLabels {
            ucl: line(results::ccUcl, last(&panel.ucl)),
            center: line(results::ccCl, last(&panel.center)),
            lcl: line(results::ccLcl, last(&panel.lcl)),
        },
        tip: Box::new(tip.clone()),
        reading,
    };

    // The reading: stable, or which points fail.
    let failing: Vec<usize> = failed.iter().enumerate().filter(|(_, tests)| !tests.is_empty()).map(|(i, _)| i).collect();
    let tests: Vec<f64> = panel.tests.iter().map(|entry| entry.test).collect();
    if tests.is_empty() {
        return drawn(None);
    }
    if failing.is_empty() {
        let n = panel.values.iter().filter(|value| value.is_some()).count();
        return drawn(Some(t.v(
            results::ccExplainStable,
            &[("panel", &panel_text), ("name", &row.name), ("tests", &join_tests(&tests, t)), ("n", &n.to_string())],
        )));
    }
    let items: Vec<String> = failing
        .iter()
        .take(8)
        .map(|&i| t.v(results::ccFailPoint, &[("at", &point_name(row, family, i, t)), ("tests", &join_tests(&failed[i], t))]))
        .collect();
    let mut list = items.join(list_separator(regional));
    if failing.len() > 8 {
        list = t.v(results::ccMore, &[("list", &list), ("count", &(failing.len() - 8).to_string())]);
    }
    drawn(Some(if failing.len() == 1 {
        t.v(results::ccExplainFailsOne, &[("panel", &panel_text), ("name", &row.name), ("list", &list)])
    } else {
        t.v(results::ccExplainFails, &[("panel", &panel_text), ("name", &row.name), ("count", &failing.len().to_string()), ("list", &list)])
    }))
}

/// How many points of a chart fail at least one test.
pub fn failing_points(row: &ControlChartRow) -> usize {
    row.panels.iter().map(|panel| failures_by_point(panel, row.rows.len()).iter().filter(|tests| !tests.is_empty()).count()).sum()
}

pub fn control_chart_view(result: &ControlChartResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let family = family_of(&result.chart);
    let chart_text = t.t(chart_name(&result.chart));
    let staged = result.rows.iter().any(|row| row.stages.len() > 1 || row.stages.first().is_none_or(|stage| stage.name.is_some()));
    let known = result.historical.mean.iter().any(Option::is_some) || result.historical.sigma.iter().any(Option::is_some);
    let mut graphs: Vec<ViewGraph> = Vec::new();
    let mut explain: Vec<String> = Vec::new();
    let mut estimate_rows: Vec<Vec<String>> = Vec::new();
    let mut estimate_values: Vec<Vec<Option<f64>>> = Vec::new();
    let mut limit_rows: Vec<Vec<String>> = Vec::new();
    let mut limit_values: Vec<Vec<Option<f64>>> = Vec::new();
    let mut test_rows: Vec<Vec<String>> = Vec::new();

    for (plot, row) in result.rows.iter().enumerate() {
        let points = row.rows.len();
        let title = t.v(results::ccTitle, &[("chart", &chart_text), ("name", &row.name)]);
        if row.n == 0.0 || points == 0 {
            explain.push(t.v(results::ccExplainNoData, &[("name", &row.name)]));
            continue;
        }
        let stage_name = |k: usize| row.stages[k].name.clone().unwrap_or_else(|| t.t(results::ccAll));
        let end_of = |k: usize| row.stages.get(k + 1).map_or(points, |stage| stage.start);

        // Estimates, stage by stage.
        let mean_decimals = if family == Family::Attributes { decimals_for(&result.chart, row) } else { row.decimals + 2.0 };
        for (k, stage) in row.stages.iter().enumerate() {
            let end = end_of(k);
            let is_known = |list: &[Option<f64>]| (if list.len() > 1 { list.get(k) } else { list.first() }).copied().flatten().is_some();
            let mark =
                |text: String, given: bool| if given && text != "*" { t.v(results::ccHistorical, &[("value", &text)]) } else { text };
            let mean = mark(statistic(stage.mean, mean_decimals - 2.0, regional), is_known(&result.historical.mean));
            // The points this stage plots: the subgroups with a value on the first panel, so empty
            // cells and empty subgroups, which the chart leaves out, are not counted.
            let count = row.panels.first().map_or(end - stage.start, |panel| {
                panel.values.get(stage.start..end.min(panel.values.len())).map_or(0, |values| values.iter().filter(|v| v.is_some()).count())
            }) as f64;
            let mut cells = vec![row.name.clone(), stage_name(k), number(count), mean];
            let mut values: Vec<Option<f64>> = vec![None, None, Some(count), stage.mean];
            if family != Family::Attributes {
                cells.push(mark(statistic(stage.sigma, row.decimals, regional), is_known(&result.historical.sigma)));
                values.push(stage.sigma);
            }
            estimate_rows.push(cells);
            estimate_values.push(values);
        }

        let mut drawn_panels: Vec<DrawnPanel> = Vec::new();
        for panel in &row.panels {
            let decimals = decimals_for(&panel.statistic, row);
            let write = move |value: Option<f64>| value.map_or("*".to_owned(), |value| tick(value, decimals, regional));
            let panel_text = t.t(panel_name(&panel.statistic));
            // The limits table: each stage's center line and limits (a range when subgroup sizes vary).
            for (k, stage) in row.stages.iter().enumerate() {
                let end = end_of(k);
                let cells: Vec<(String, Option<f64>)> =
                    [&panel.lcl, &panel.center, &panel.ucl].iter().map(|list| span_of(list, stage.start, end, &write, t)).collect();
                let mut shown = vec![row.name.clone(), capitalized(&panel_text), stage_name(k)];
                shown.extend(cells.iter().map(|cell| cell.0.clone()));
                limit_rows.push(shown);
                let mut values = vec![None, None, None];
                values.extend(cells.iter().map(|cell| cell.1));
                limit_values.push(values);
            }
            for entry in &panel.tests {
                let list = entry
                    .points
                    .iter()
                    .map(|&i| match &row.labels {
                        Some(labels) => labels.get(i).filter(|label| !label.is_empty()).cloned().unwrap_or_else(|| "*".to_owned()),
                        None => (i + 1).to_string(),
                    })
                    .collect::<Vec<_>>()
                    .join(list_separator(regional));
                test_rows.push(vec![
                    row.name.clone(),
                    capitalized(&panel_text),
                    t.v(ui::ccTestNumber, &[("test", &number(entry.test))]),
                    test_text(entry.test).map_or_else(|| "undefined".to_owned(), |text| t.t(text)),
                    if list.is_empty() { t.t(results::ccNone) } else { list },
                ]);
            }
            let drawn = drawn_panel(panel, row, family, regional, t);
            if let Some(reading) = &drawn.reading {
                explain.push(reading.clone());
            }
            drawn_panels.push(drawn);
        }

        // How the limits were built.
        let stage = &row.stages[0];
        let mean = statistic(stage.mean, mean_decimals - 2.0, regional);
        let sigma = statistic(stage.sigma, row.decimals, regional);
        if row.stages.len() == 1 {
            match family {
                Family::Subgroups => {
                    let method = match result.sigma.as_deref() {
                        Some("sbar") => results::ccMethodSbar,
                        Some("pooled") => results::ccMethodPooled,
                        _ => results::ccMethodRbar,
                    };
                    explain.push(t.v(results::ccExplainVariables, &[("mean", &mean), ("sigma", &sigma), ("method", &t.t(method))]));
                }
                Family::Individuals => explain.push(t.v(results::ccExplainIndividuals, &[("mean", &mean), ("sigma", &sigma)])),
                Family::Attributes => {
                    let text = match result.chart.as_str() {
                        "p" => results::ccExplainP,
                        "np" => results::ccExplainNP,
                        "c" => results::ccExplainC,
                        _ => results::ccExplainU,
                    };
                    explain.push(t.v(text, &[("rate", &mean)]));
                }
            }
        } else {
            let names = (0..row.stages.len()).map(stage_name).collect::<Vec<_>>().join(", ");
            explain.push(t.v(results::ccExplainStages, &[("count", &row.stages.len().to_string()), ("names", &names)]));
        }
        if let Some(sizes) = &row.sizes
            && family != Family::Individuals
            && result.chart != "c"
        {
            let mut distinct: Vec<f64> = Vec::new();
            for size in sizes.iter().flatten().filter(|&&size| size > 0.0) {
                if !distinct.contains(size) {
                    distinct.push(*size);
                }
            }
            if distinct.len() > 1 {
                explain.push(t.t(results::ccExplainUnequal));
            }
        }
        if row.missing == 1.0 {
            explain.push(t.t(results::explainMissingOne));
        } else if row.missing > 1.0 {
            explain.push(t.v(results::explainMissing, &[("missing", &number(row.missing))]));
        }

        let first = drawn_panels.first().map(|panel| panel.labels.clone()).unwrap_or_default();
        let star = |label: &Option<String>| label.clone().unwrap_or_else(|| "*".to_owned());
        let label = t.v(
            results::ccLabel,
            &[
                ("title", &title),
                ("n", &points.to_string()),
                ("center", &star(&first.center)),
                ("lcl", &star(&first.lcl)),
                ("ucl", &star(&first.ucl)),
                ("fails", &failing_points(row).to_string()),
            ],
        );
        let drawings = control_chart_panels(&ControlChartInput {
            title: title.clone(),
            subtitle: None,
            label,
            x_title: t.t(if family == Family::Individuals { results::ccObservation } else { results::ccSample }),
            panels: drawn_panels.iter().map(DrawnPanel::panel).collect(),
            stages: if staged {
                row.stages.iter().enumerate().map(|(k, s)| Stage { start: s.start, name: stage_name(k) }).collect()
            } else {
                Vec::new()
            },
            x_labels: row.labels.clone(),
            decimal: chart_decimal(regional),
        });
        let Some(drawing) = stack_drawings(&drawings, &title) else { continue };
        let graph = ViewGraph {
            title,
            drawing,
            parts: if drawings.len() > 1 { drawings } else { Vec::new() },
            key: Some(join_present(&[t.t(results::ccKey), if staged { t.t(results::ccKeyStages) } else { String::new() }])),
        };
        graphs.push(graph.as_plot(plot));
    }
    if known {
        explain.push(t.t(results::ccExplainKnown));
    }
    if !graphs.is_empty() {
        explain.push(t.t(results::ccExplainSpec));
    }

    let mean_head = if family == Family::Attributes {
        t.t(match result.chart.as_str() {
            "p" | "np" => results::ccProportion,
            "c" => results::ccMeanCount,
            _ => results::ccMeanPerUnit,
        })
    } else {
        t.t(results::statMean)
    };
    let mut estimate_head = vec![t.t(results::analysisVariable), t.t(results::ccStage), t.t(results::ccPoints), mean_head];
    if family != Family::Attributes {
        estimate_head.push(t.t(results::ccSigmaWithin));
    }
    let estimate_numeric = (0..estimate_head.len()).map(|i| i >= 2).collect();
    let mut tables = vec![
        ViewTable {
            caption: Some(t.t(results::ccEstimates)),
            table: text_table(estimate_head, estimate_rows, estimate_numeric, Some(&estimate_values)),
            titles: Some(vec![None, None, None, None, Some(t.t(results::ccSigmaWithinTitle))]),
        },
        ViewTable {
            caption: Some(t.t(results::ccLimits)),
            table: text_table(
                vec![
                    t.t(results::analysisVariable),
                    t.t(results::ccChart),
                    t.t(results::ccStage),
                    t.t(results::ccLclHead),
                    t.t(results::ccCenterHead),
                    t.t(results::ccUclHead),
                ],
                limit_rows,
                vec![false, false, false, true, true, true],
                Some(&limit_values),
            ),
            titles: None,
        },
    ];
    if !test_rows.is_empty() {
        tables.push(ViewTable {
            caption: Some(t.t(results::ccTests)),
            table: text_table(
                vec![
                    t.t(results::analysisVariable),
                    t.t(results::ccChart),
                    t.t(results::ccTest),
                    t.t(results::ccLooksFor),
                    t.t(results::ccFailedAt),
                ],
                test_rows,
                vec![false; 5],
                None,
            ),
            titles: None,
        });
    }

    let mut glossary: Vec<GlossaryEntry> = vec![
        entry(t.t(results::ccGlossaryCenterTerm), t.t(results::ccGlossaryCenter)),
        entry(t.t(results::ccGlossaryLimitsTerm), t.t(results::ccGlossaryLimits)),
        entry(t.t(results::ccGlossarySpecialTerm), t.t(results::ccGlossarySpecial)),
        entry(t.t(results::ccGlossaryTestsTerm), t.t(results::ccGlossaryTests)),
    ];
    if family != Family::Attributes {
        glossary.push(entry(t.t(results::ccSigmaWithin), t.t(results::ccGlossarySigma)));
    }
    if family == Family::Subgroups {
        glossary.push(entry(t.t(results::ccGlossarySubgroupTerm), t.t(results::ccGlossarySubgroup)));
    }
    if family == Family::Individuals {
        glossary.push(entry(t.t(results::ccYMR), t.t(results::ccGlossaryMovingRange)));
    }
    if staged {
        glossary.push(entry(t.t(results::ccStage), t.t(results::ccGlossaryStage)));
    }
    ResultView { plain: Vec::new(), details: Vec::new(), tables, graphs, explain, glossary }
}
