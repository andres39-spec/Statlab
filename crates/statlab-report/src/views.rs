//! The result views, translated from v1's `src/analyses/*View.ts`, `view.ts` and `explain.ts`, with the words of
//! `src/i18n/resultStrings.ts`: a result as tables, graphs, plain-language sentences and a glossary.
//!
//! A result as what it shows: tables, graphs, a reading in words and a glossary, all written in one
//! language with the region's numbers. The Output pane draws it on screen and File › Report lays the
//! same pieces out in PDF, HTML and Markdown, so the two always agree.

pub mod capability;
pub mod category_graphs;
pub mod cause_effect;
pub mod chunky;
pub mod commands;
pub mod control_chart;
pub mod descriptive;
pub mod distribution_plot;
pub mod distribution_text;
pub mod explain;
pub mod graphical_summary;
pub mod graphs;
pub mod means_test;
pub mod normality;
pub mod pareto;
pub mod plain;
pub mod probability_plot;
pub mod relation_graphs;
pub mod result_strings;
pub mod results;
pub mod run_chart;
pub mod spread_graphs;
pub mod test_result;

use crate::charts::axes::Decimal as ChartDecimal;
use crate::charts::shapes::Drawing;
use crate::i18n::{Lang, Localized, translate};
use results::AnalysisResult;
use serde::{Deserialize, Serialize};
use statlab_data::regional::{Decimal, Regional};
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TableData {
    pub head: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// Which columns hold numbers (right-aligned).
    pub numeric: Vec<bool>,
    /// The same table with full-precision numbers, for CSV and Excel files.
    pub sheet: Worksheet,
}

/// A cell of more characters than this is a sentence rather than a value or a name: it runs onto
/// more lines instead of stretching its table (the report cards' findings, P10).
const LONG_CELL: usize = 60;

/// Whether a cell's text runs onto more lines.
pub fn is_long(cell: &str) -> bool {
    cell.chars().count() > LONG_CELL
}

impl TableData {
    /// Whether any cell runs onto more lines.
    pub fn has_long(&self) -> bool {
        self.rows.iter().flatten().any(|cell| is_long(cell))
    }

    /// `table.numeric[i]`, false past its end as JavaScript's undefined.
    pub fn is_numeric(&self, column: usize) -> bool {
        self.numeric.get(column) == Some(&true)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewTable {
    pub table: TableData,
    /// What a heading means, shown when pointing at it; by column.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub titles: Option<Vec<Option<String>>>,
    /// A heading above the table when a result has several.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewGraph {
    /// Such as "Summary plot" or "Histogram of Bore".
    pub title: String,
    /// The whole picture.
    pub drawing: Drawing,
    /// The same picture in pieces (one per column) that a page break may separate; empty if it is one piece.
    pub parts: Vec<Drawing>,
    /// How to read the graph, under it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
}

impl ViewGraph {
    /// Its data points as those of the result's `plot`th plot, as `brush::rows` numbers them.
    pub fn as_plot(mut self, plot: usize) -> ViewGraph {
        self.drawing = self.drawing.as_plot(plot);
        self.parts = self.parts.into_iter().map(|part| part.as_plot(plot)).collect();
        self
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GlossaryEntry {
    pub term: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ResultView {
    pub tables: Vec<ViewTable>,
    pub graphs: Vec<ViewGraph>,
    /// The reading in words, a paragraph each: the first part of The details.
    pub explain: Vec<String>,
    pub glossary: Vec<GlossaryEntry>,
    /// In plain words: the result told to someone who has never studied statistics, with its own
    /// numbers, every statistical word explained where it first appears, and no formulas or symbols.
    #[serde(default)]
    pub plain: Vec<String>,
    /// The rest of The details, after the reading: the method and its options, its assumptions and
    /// whether these data meet them, the formulas with this result's numbers, and the reference.
    #[serde(default)]
    pub details: Vec<String>,
}

/// Helpers every view uses: text in the chosen language (v1's `say`).
#[derive(Clone, Copy, Debug)]
pub struct Say(pub Lang);

impl Say {
    /// The text alone.
    pub fn t(self, text: Localized) -> String {
        translate(&text, self.0, &[])
    }

    /// The text with its `{name}` placeholders filled, in the order v1's object lists them.
    pub fn v(self, text: Localized, vars: &[(&str, &str)]) -> String {
        translate(&text, self.0, vars)
    }
}

/// A glossary entry.
pub fn entry(term: String, text: String) -> GlossaryEntry {
    GlossaryEntry { term, text }
}

/// The charts' decimal mark for the region's.
pub fn chart_decimal(regional: Regional) -> ChartDecimal {
    match regional.decimal {
        Decimal::Point => ChartDecimal::Point,
        Decimal::Comma => ChartDecimal::Comma,
    }
}

/// `formatTick(value, decimals, regional.decimal)`: fixed decimals, with the region's mark.
pub fn tick(value: f64, decimals: f64, regional: Regional) -> String {
    crate::charts::axes::format_tick(value, decimals as usize, chart_decimal(regional))
}

/// How many significant digits a reading gives a p-value beside α: 4, or more where 4 would print
/// it as α itself (0.049996 next to α = 0.05), up to 9, the most a saved "sig" format takes.
pub fn p_digits(p: f64, alpha: f64) -> usize {
    let alpha = statlab_data::js::number(&statlab_data::js::to_precision(alpha, 12));
    (4..=9).find(|&digits| statlab_data::js::number(&statlab_data::js::to_precision(p, digits)) != alpha).unwrap_or(9)
}

/// `regional.decimal === ','`.
pub fn comma(regional: Regional) -> bool {
    regional.decimal == Decimal::Comma
}

/// The list separator v1 uses in sentences: `; ` where the decimal mark is a comma.
pub fn list_separator(regional: Regional) -> &'static str {
    if comma(regional) { "; " } else { ", " }
}

/// `text.replace('.', ',')` where the region writes a decimal comma.
pub fn with_mark(text: String, regional: Regional) -> String {
    if comma(regional) { text.replacen('.', ",", 1) } else { text }
}

/// `text.charAt(0).toUpperCase() + text.slice(1)`: a first character outside the BMP is half a
/// UTF-16 pair to `charAt`, which leaves it as it is.
pub fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) if (first as u32) < 0x10000 => first.to_uppercase().chain(chars).collect(),
        _ => text.to_owned(),
    }
}

/// Whether Spanish writes “e” rather than “y” before this word, as ICU's list patterns do: before
/// a word that starts with “i”, or with “hi” unless a vowel “a” or “e” follows (“hielo”, “hiato”).
fn spanish_e(next: &str) -> bool {
    // ICU matches the whole word against `(?i)i.*|hi|hi[^ae].*`, with `.` taking line breaks too
    // (checked against Node at every code point, alone and around “i” and “hi”).
    let mut chars = next.chars();
    match (chars.next(), chars.next(), chars.next()) {
        (Some('i' | 'I'), ..) => true,
        (Some('h' | 'H'), Some('i' | 'I'), third) => !matches!(third, Some('a' | 'A' | 'e' | 'E')),
        _ => false,
    }
}

/// `new Intl.ListFormat(lang, { type: 'conjunction' }).format(items)`: “a, b, and c” in English,
/// “a, b y c” in Spanish (“e” before a word that sounds like “i”).
pub fn list_format(items: &[String], lang: Lang) -> String {
    match items {
        [] => String::new(),
        [only] => only.clone(),
        [rest @ .., last] => {
            let and = match lang {
                Lang::En if rest.len() == 1 => " and ",
                Lang::En => ", and ",
                Lang::Es if spanish_e(last) => " e ",
                Lang::Es => " y ",
            };
            format!("{}{and}{last}", rest.join(", "))
        }
    }
}

/// `values.filter(Boolean).join(' ')`, for keys built from optional sentences.
pub fn join_present(parts: &[String]) -> String {
    parts.iter().filter(|part| !part.is_empty()).cloned().collect::<Vec<_>>().join(" ")
}

/// A text column of a sheet.
pub fn text_column(name: &str, values: impl IntoIterator<Item = String>) -> Column {
    Column { name: name.to_owned(), kind: ColumnType::Text, values: values.into_iter().map(|value| Some(Value::Text(value))).collect() }
}

/// A numeric column of a sheet.
pub fn numeric_column(name: &str, values: impl IntoIterator<Item = Option<f64>>) -> Column {
    Column { name: name.to_owned(), kind: ColumnType::Numeric, values: values.into_iter().map(|value| value.map(Value::Number)).collect() }
}

/// A number as shown and as kept for files (`{ shown, value }`).
#[derive(Clone, Debug)]
pub struct Cell {
    pub shown: String,
    pub value: Option<f64>,
}

/// A row of `numberTable`: its name, and its numbers.
pub struct NumberRow {
    pub name: String,
    pub cells: Vec<Cell>,
}

/// What a result shows, in one language.
pub fn result_view(result: &AnalysisResult, regional: Regional, lang: Lang) -> ResultView {
    use AnalysisResult::*;
    let mut view = match result {
        Descriptive(result) => descriptive::descriptive_view(result, regional, lang),
        GraphicalSummary(result) => graphical_summary::graphical_summary_view(result, regional, lang),
        Normality(result) => normality::normality_view(result, regional, lang),
        MeansTest(result) => means_test::means_test_view(result, regional, lang),
        Test(result) => test_result::test_view(result, regional, lang),
        Histogram(result) => graphs::histogram_view(result, regional, lang),
        Boxplot(result) => graphs::grouped_view(result, true, regional, lang),
        IndividualValue(result) => graphs::grouped_view(result, false, regional, lang),
        TimeSeries(result) => graphs::time_series_view(result, regional, lang),
        ControlChart(result) => control_chart::control_chart_view(result, regional, lang),
        Capability(result) => capability::capability_view(result, regional, lang),
        RunChart(result) => run_chart::run_chart_view(result, regional, lang),
        Pareto(result) => pareto::pareto_view(result, regional, lang),
        CauseEffect(result) => cause_effect::cause_effect_view(result, regional, lang),
        Chunky(result) => chunky::chunky_view(result, regional, lang),
        ProbabilityPlot(result) => probability_plot::probability_plot_view(result, regional, lang),
        DistributionPlot(result) => distribution_plot::distribution_plot_view(result, regional, lang),
        Dotplot(result) => spread_graphs::dotplot_view(result, regional, lang),
        IntervalPlot(result) => spread_graphs::interval_view(result, regional, lang),
        Scatterplot(result) => relation_graphs::scatter_view(result, regional, lang),
        MatrixPlot(result) => relation_graphs::matrix_view(result, regional, lang),
        BubblePlot(result) => relation_graphs::bubble_view(result, regional, lang),
        BarChart(result) => category_graphs::bar_chart_view(result, regional, lang),
        PieChart(result) => category_graphs::pie_chart_view(result, regional, lang),
    };
    if let Some((plain, details)) = plain::story(result, regional, lang) {
        view.plain = plain;
        view.details = details;
    }
    for graph in &mut view.graphs {
        say_drawn(graph, regional, lang);
    }
    view
}

/// A graph of many thousands of points draws only those that can be seen (`charts::thin`): its
/// description and its key say how many.
fn say_drawn(graph: &mut ViewGraph, regional: Regional, lang: Lang) {
    let count = |(all, drawn): (usize, usize)| {
        let vars = [("values", thousands(all, regional)), ("drawn", thousands(drawn, regional))];
        (drawn < all).then(|| Say(lang).v(result_strings::graphDrawn, &[(vars[0].0, &vars[0].1), (vars[1].0, &vars[1].1)]))
    };
    if let Some(drawn) = count(graph.drawing.drawn()) {
        graph.drawing.label = format!("{} {drawn}", graph.drawing.label.trim_end());
        let why = Say(lang).t(result_strings::graphDrawnKey);
        graph.key = Some([graph.key.take().unwrap_or_default(), drawn, why].join(" ").trim().to_owned());
    }
    for part in &mut graph.parts {
        if let Some(drawn) = count(part.drawn()) {
            part.label = format!("{} {drawn}", part.label.trim_end());
        }
    }
}

/// A count with its thousands apart: 100,000, or 100 000 where a comma is the decimal mark.
pub(crate) fn thousands(count: usize, regional: Regional) -> String {
    let mark = if regional.decimal == Decimal::Comma { '\u{a0}' } else { ',' };
    let digits = count.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(mark);
        }
        out.push(digit);
    }
    out
}

/// A table of text rows: the first column names the row, the others hold numbers given as [shown, full].
pub fn number_table(head: Vec<String>, rows: &[NumberRow]) -> TableData {
    let mut columns = vec![text_column(&head[0], rows.iter().map(|row| row.name.clone()))];
    for (i, name) in head.iter().enumerate().skip(1) {
        columns.push(numeric_column(name, rows.iter().map(|row| row.cells.get(i - 1).and_then(|cell| cell.value))));
    }
    TableData {
        rows: rows
            .iter()
            .map(|row| std::iter::once(row.name.clone()).chain(row.cells.iter().map(|cell| cell.shown.clone())).collect())
            .collect(),
        numeric: (0..head.len()).map(|i| i > 0).collect(),
        sheet: Worksheet { columns },
        head,
    }
}

/// A table whose first `labels` columns name the row and whose other columns hold numbers (the
/// `table` of `graphsView.ts`, `spreadGraphsView.ts` and `relationGraphsView.ts`).
pub struct NamedRow {
    pub names: Vec<String>,
    pub cells: Vec<Cell>,
}

pub fn named_table(head: Vec<String>, labels: usize, rows: &[NamedRow]) -> TableData {
    let mut columns: Vec<Column> = Vec::new();
    for (i, name) in head.iter().take(labels).enumerate() {
        columns.push(text_column(name, rows.iter().map(|row| row.names.get(i).cloned().unwrap_or_default())));
    }
    for (i, name) in head.iter().enumerate().skip(labels) {
        columns.push(numeric_column(name, rows.iter().map(|row| row.cells.get(i - labels).and_then(|cell| cell.value))));
    }
    TableData {
        rows: rows.iter().map(|row| row.names.iter().cloned().chain(row.cells.iter().map(|cell| cell.shown.clone())).collect()).collect(),
        numeric: (0..head.len()).map(|i| i >= labels).collect(),
        sheet: Worksheet { columns },
        head,
    }
}

/// A row of `cellsTable`: text cells, with the numbers kept at full precision for files.
pub struct CellsRow {
    pub cells: Vec<String>,
    pub values: Vec<Option<f64>>,
}

/// A table of text cells, with the numbers kept at full precision for files (`cellsTable` of `runChartView.ts`).
pub fn cells_table(head: Vec<String>, rows: &[CellsRow], numeric: Vec<bool>) -> TableData {
    let columns = head
        .iter()
        .enumerate()
        .map(|(i, name)| {
            if numeric.get(i).copied().unwrap_or(false) {
                numeric_column(name, rows.iter().map(|row| row.values.get(i).copied().flatten()))
            } else {
                text_column(name, rows.iter().map(|row| row.cells.get(i).cloned().unwrap_or_default()))
            }
        })
        .collect();
    TableData { rows: rows.iter().map(|row| row.cells.clone()).collect(), numeric, sheet: Worksheet { columns }, head }
}
