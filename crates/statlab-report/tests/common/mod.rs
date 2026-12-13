//! What the tests of v1's analyses share: a worksheet, a command's run, the engine's output read
//! back, the project-file check and a result's view with its drawings as SVG.
#![allow(dead_code)]

use serde_json::{Value, json};
use statlab_data::json::{from_serde, to_serde};
use statlab_data::regional::Regional;
use statlab_data::results::is_analysis_result;
use statlab_data::worksheet::Worksheet;
use statlab_report::charts::shapes::{Drawing, Kind, PRINT_PALETTE, Shape, drawing_to_svg};
use statlab_report::i18n::Lang;
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::scripts::readers;
use statlab_report::views::results::AnalysisResult;
use statlab_report::views::{TableData, result_view};

pub fn regional(decimal: &str, date_order: &str) -> Regional {
    serde_json::from_value(json!({ "decimal": decimal, "dateOrder": date_order })).unwrap()
}

/// `{ decimal: '.', dateOrder: 'mdy' }`.
pub fn point() -> Regional {
    regional(".", "mdy")
}

/// `{ decimal: ',', dateOrder: 'dmy' }`.
pub fn comma() -> Regional {
    regional(",", "dmy")
}

/// A worksheet from v1's JSON: `{ columns: [{ name, type, values }] }`.
pub fn sheet(value: Value) -> Worksheet {
    serde_json::from_value(value).unwrap()
}

/// The browser's order of text, `Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })`.
pub fn natural(a: &str, b: &str) -> std::cmp::Ordering {
    statlab_data::collate::natural_compare(a, b)
}

/// A command's run: `{ script: { code, packages }, rust, fileName, source, meta }`.
pub fn build(id: &str, worksheet: &Worksheet, settings: Value) -> Value {
    build_in(id, worksheet, settings, point())
}

pub fn build_in(id: &str, worksheet: &Worksheet, settings: Value, regional: Regional) -> Value {
    analysis_run(id, worksheet, &settings, regional, &natural).unwrap().to_json()
}

pub fn code(run: &Value) -> &str {
    run["script"]["code"].as_str().unwrap()
}

/// The result the engine's output makes, as `run.read` reads it.
pub fn read(id: &str, meta: &Value, output: &Value) -> Option<Value> {
    readers::read(id, &from_serde(meta), Some(&from_serde(output))).map(|result| to_serde(&result))
}

/// The project-file check of a saved result.
pub fn checks(result: &Value) -> bool {
    is_analysis_result(Some(&from_serde(result)))
}

/// `{ ...base, ...change }`, as deep as the change goes no further than the top.
pub fn with(base: &Value, change: Value) -> Value {
    let mut out = base.clone();
    for (key, value) in change.as_object().unwrap() {
        out[key] = value.clone();
    }
    out
}

/// A table as the view gives it.
pub struct Table {
    pub head: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub data: TableData,
}

impl Table {
    /// The row whose first cell is this.
    pub fn row(&self, first: &str) -> &[String] {
        self.rows.iter().find(|row| row[0] == first).unwrap_or_else(|| panic!("no row {first}: {:?}", self.rows))
    }
}

/// A graph as the view gives it, drawn in the print palette.
pub struct Graph {
    pub title: String,
    pub label: String,
    pub svg: String,
    pub parts: Vec<String>,
    pub key: Option<String>,
    pub drawing: Drawing,
}

impl Graph {
    /// The drawing's shapes of this part.
    pub fn shapes(&self, part: &str) -> Vec<&Shape> {
        self.drawing.shapes.iter().filter(|shape| shape.is_part(part)).collect()
    }

    /// The text of the drawing's shapes of this part, '' for one that is not text.
    pub fn texts(&self, part: &str) -> Vec<String> {
        self.shapes(part).iter().map(|shape| if let Kind::Text { text, .. } = &shape.kind { text.clone() } else { String::new() }).collect()
    }

    /// How many shapes of this `data-part` the drawing has.
    pub fn count(&self, part: &str) -> usize {
        self.svg.matches(&format!("data-part=\"{part}\"")).count()
    }
}

pub struct Shown {
    pub tables: Vec<Table>,
    pub explain: Vec<String>,
    pub graphs: Vec<Graph>,
    pub captions: Vec<Option<String>>,
    pub glossary: Vec<String>,
}

pub fn view(result: &Value, regional: Regional, lang: Lang) -> Shown {
    let read = AnalysisResult::from_value(result).unwrap_or_else(|error| panic!("{error}: {result}"));
    let shown = result_view(&read, regional, lang);
    Shown {
        captions: shown.tables.iter().map(|table| table.caption.clone()).collect(),
        tables: shown
            .tables
            .into_iter()
            .map(|table| Table { head: table.table.head.clone(), rows: table.table.rows.clone(), data: table.table })
            .collect(),
        explain: shown.explain,
        graphs: shown
            .graphs
            .into_iter()
            .map(|graph| Graph {
                title: graph.title,
                label: graph.drawing.label.clone(),
                svg: drawing_to_svg(&graph.drawing, &PRINT_PALETTE),
                parts: graph.parts.iter().map(|part| drawing_to_svg(part, &PRINT_PALETTE)).collect(),
                key: graph.key,
                drawing: graph.drawing,
            })
            .collect(),
        glossary: shown.glossary.into_iter().map(|entry| entry.term).collect(),
    }
}

pub fn en(result: &Value) -> Shown {
    view(result, point(), Lang::En)
}

pub fn es(result: &Value) -> Shown {
    view(result, comma(), Lang::Es)
}

/// Every `name="…"` attribute's value in the order the SVG has them.
pub fn attributes<'a>(svg: &'a str, name: &str) -> Vec<&'a str> {
    let needle = format!(" {name}=\"");
    svg.match_indices(&needle)
        .map(|(at, _)| {
            let rest = &svg[at + needle.len()..];
            &rest[..rest.find('"').unwrap()]
        })
        .collect()
}

/// The text of every `<text>` element, in order.
pub fn texts(svg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(start) = rest.find("<text") {
        let after = &rest[start..];
        let open = after.find('>').unwrap();
        let close = after.find("</text>").unwrap();
        out.push(after[open + 1..close].to_owned());
        rest = &after[close..];
    }
    out
}
