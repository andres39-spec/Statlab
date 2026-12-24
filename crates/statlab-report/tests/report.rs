//! File › Report's document and the notebooks, as v1's `src/report/document.test.ts` and
//! `src/report/notebook.test.ts` checked them.

use serde_json::{Value, json};
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_data::worksheet::{Column, ColumnType, Value as Cell, Worksheet};
use statlab_report::i18n::Lang;
use statlab_report::views::result_view;
use statlab_report::views::results::AnalysisResult;
use statlab_report::writers::document::{
    AnalysisEntry, Block, DATA_MAX_ROWS, LearnLink, OutputEntry, ProjectInfo, ReportInput, ReportItem, ReportSettings, build_report,
    file_slug, is_included, report_items, toggle,
};
use statlab_report::writers::notebook::{NotebookResult, notebook};

const POINT: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Mdy };
const COMMA: Regional = Regional { decimal: Decimal::Comma, date_order: DateOrder::Dmy };
const AT: &str = "2026-12-02T15:30:00.000Z";
const NOW: f64 = 1_796_299_200_000.0; // 3 December 2026, 12:00 UTC

fn analysis(id: &str, status: Value) -> Value {
    json!({
        "id": id, "createdAt": AT, "author": "Ana", "kind": "analysis", "analysis": "stat.basic.descriptive",
        "title": { "en": "Descriptive statistics", "es": "Estadísticas descriptivas" },
        "code": "import numpy as np\nresult = {}", "fileName": "descriptive.py", "status": status,
    })
}

fn entries() -> Vec<OutputEntry> {
    let stats = json!({ "N": 5, "N*": 0, "Mean": 20.022, "SE Mean": 0.0086, "StDev": 0.0192, "Minimum": 20, "Q1": 20.005, "Median": 20.02, "Q3": 20.04, "Maximum": 20.05 });
    let result = json!({ "kind": "descriptive", "rows": [{ "name": "Bore", "decimals": 2, "stats": stats }] });
    serde_json::from_value(json!([
        { "id": "m1", "createdAt": AT, "kind": "message", "title": { "en": "Import", "es": "Importar" }, "text": { "en": "Imported {name}.", "es": "Se importó {name}." }, "vars": { "name": "bore.csv" }, "tone": "info" },
        { "id": "m2", "createdAt": AT, "kind": "message", "title": { "en": "Save", "es": "Guardar" }, "text": { "en": "Saved.", "es": "Guardado." }, "tone": "info", "transient": true },
        analysis("a1", json!({ "state": "done", "result": result })),
        analysis("a2", json!({ "state": "failed", "reason": "python", "message": "boom" })),
        { "id": "n1", "createdAt": AT, "author": "Luis", "kind": "note", "text": "Bore is centred.\n\nCheck the gauge next week." },
        { "id": "p1", "createdAt": AT, "kind": "planned", "leaf": { "kind": "leaf", "id": "xbar-r", "label": { "en": "Xbar-R", "es": "Xbar-R" }, "phase": "P2" }, "trail": [] },
    ]))
    .unwrap()
}

fn numbers(name: &str, values: impl IntoIterator<Item = f64>) -> Column {
    Column { name: name.into(), kind: ColumnType::Numeric, values: values.into_iter().map(|x| Some(Cell::Number(x))).collect() }
}

fn bore() -> Worksheet {
    Worksheet { columns: vec![numbers("Bore", [20.01, 20.03, 20.02, 20.05, 20.0])] }
}

fn learn(tool: &str, _: Lang) -> Option<LearnLink> {
    (tool == "stat.basic.descriptive")
        .then(|| LearnLink { path: "/learn/descriptive-statistics/".into(), title: "Descriptive statistics".into() })
}

/// The report of these entries with what may change, calling `f` with its input.
fn with<T>(worksheet: Worksheet, lang: Lang, regional: Regional, info: ProjectInfo, f: impl FnOnce(&ReportInput) -> T) -> T {
    let entries = entries();
    let view_of =
        |entry: &AnalysisEntry| result_view(&AnalysisResult::from_value(entry.status.get("result").unwrap()).unwrap(), regional, lang);
    f(&ReportInput {
        info,
        entries: &entries,
        worksheet,
        author: "Ana".into(),
        file_name: Some("bore.statlab".into()),
        regional,
        lang,
        now: NOW,
        time_zone_offset: 0.0,
        learn_link: Some(&learn),
        view_of: &view_of,
        workspace: None,
    })
}

fn info() -> ProjectInfo {
    ProjectInfo { title: "Bore study".into(), description: "Line 4 bores.\n\nGoal: Cpk ≥ 1.33.".into() }
}

fn english<T>(worksheet: Worksheet, f: impl FnOnce(&ReportInput) -> T) -> T {
    with(worksheet, Lang::En, POINT, info(), f)
}

fn defaults() -> ReportSettings {
    ReportSettings { toggled: Vec::new(), paper: "auto".into() }
}

fn item<'a>(items: &'a [ReportItem], key: &str) -> &'a ReportItem {
    items.iter().find(|item| item.key == key).unwrap()
}

#[test]
fn offers_the_cover_the_data_finished_analyses_with_their_parts_notes_and_saved_messages() {
    let items = english(bore(), report_items);
    let listed: Vec<(&str, &str, bool)> = items.iter().map(|item| (item.key.as_str(), item.label.as_str(), item.default_on)).collect();
    assert_eq!(
        listed,
        [
            ("cover", "Cover: title, description and authors", true),
            ("data", "Data (1 column, 5 rows)", true),
            ("m1", "Import: Imported bore.csv.", false),
            ("a1", "Descriptive statistics", true),
            // An analysis that failed is named, with why (M4 review).
            ("a2", "Descriptive statistics: did not finish", true),
            ("n1", "Note: Bore is centred. Check the gauge next week.", true),
        ]
    );
    let parts: Vec<(&str, bool)> = items[3].children.as_ref().unwrap().iter().map(|child| (child.key.as_str(), child.default_on)).collect();
    assert_eq!(parts, [("a1#table", true), ("a1#graph", true), ("a1#plain", true), ("a1#explain", true), ("a1#code", false)]);
}

#[test]
fn leaves_large_data_out_unless_asked() {
    let big = Worksheet { columns: (0..4).map(|i| numbers(&format!("X{i}"), (0..300).map(f64::from))).collect() };
    let items = english(big, report_items);
    let data = item(&items, "data");
    assert!(!data.default_on);
    assert!(is_included("data", data.default_on, &toggle(&defaults(), "data", &items)));
    let long = || Worksheet { columns: vec![numbers("X0", (0..700).map(f64::from))] };
    assert!(item(&english(long(), report_items), "data").default_on);
    let doc = english(long(), |input| build_report(input, &defaults()));
    let Some(Block::Table { table, note, .. }) = doc.blocks.iter().find(|block| matches!(block, Block::Table { .. })) else { panic!() };
    assert_eq!(table.rows.len(), DATA_MAX_ROWS);
    assert_eq!(
        note.as_deref(),
        Some("The first 500 of 700 rows. The full data are in the project file, and in data.csv in the ZIP download.")
    );
}

fn outline(blocks: &[Block]) -> Vec<String> {
    blocks
        .iter()
        .map(|block| match block {
            Block::Table { table, .. } => format!("table {}×{}", table.head.len(), table.rows.len()),
            Block::Drawing { name, .. } => format!("drawing {name}"),
            Block::Title { text } => format!("title: {text}"),
            Block::Heading { text, .. } => format!("heading: {text}"),
            Block::Meta { text } => format!("meta: {text}"),
            Block::Paragraph { text } => format!("paragraph: {text}"),
            Block::Code { text, .. } => format!("code: {text}"),
            Block::Link { text, .. } => format!("link: {text}"),
        })
        .collect()
}

#[test]
fn builds_the_default_report_in_output_order_without_the_code() {
    let doc = english(bore(), |input| build_report(input, &defaults()));
    assert_eq!(doc.title, "Bore study");
    assert_eq!(doc.footer, "Bore study · December 3, 2026");
    let lines = outline(&doc.blocks);
    let expected = [
        "title: Bore study",
        "paragraph: Line 4 bores.",
        "paragraph: Goal: Cpk ≥ 1.33.",
        "meta: Prepared by Ana, Luis · December 3, 2026",
        "meta: Project file: bore.statlab",
        "heading: Data",
        "table 1×5",
        "heading: Descriptive statistics",
        "meta: by Ana · Dec 2, 2026",
        "table 11×1",
        "drawing 01-descriptive-statistics",
        "meta: Box from Q1 to Q3 with a line at the median; a diamond at the mean; whiskers to the minimum and maximum.",
        "heading: In plain words",
        "paragraph: You asked for a summary of Bore:",
        "paragraph: Bore has 5 values. Their average is 20.0220,",
        "paragraph: Next: a histogram, a chart of bars that count the values in each range,",
        "heading: The details",
        "paragraph: Bore has 5 values. The mean (average) is 20.0220",
        "paragraph: The mean is the sum of the values over N;",
        "link: Descriptive statistics",
        "heading: Descriptive statistics",
        "paragraph: This analysis did not finish, so it has no result. The engine reported an error: boom",
        "heading: Note",
        "meta: by Luis",
        "paragraph: Bore is centred.",
        "paragraph: Check the gauge next week.",
        "meta: Made with StatLab (statlab.cc), free software provided as is, without warranty. Check important results independently.",
    ];
    assert_eq!(lines.len(), expected.len(), "{lines:#?}");
    for (line, expected) in lines.iter().zip(expected) {
        // A few lines go on (the time, the rest of the reading): their start is what v1 checked.
        assert!(line.starts_with(expected), "{line} ≠ {expected}");
    }
    let Some(Block::Link { lead, url, .. }) = doc.blocks.iter().find(|block| matches!(block, Block::Link { .. })) else { panic!() };
    assert_eq!((lead.as_str(), url.as_str()), ("Learn more:", "https://statlab.cc/learn/descriptive-statistics/"));
}

#[test]
fn follows_what_the_reader_ticks() {
    let items = english(bore(), report_items);
    let mut settings = defaults();
    for key in ["cover", "a1#code", "a1#graph", "m1", "n1"] {
        settings = toggle(&settings, key, &items);
    }
    let blocks = english(bore(), |input| build_report(input, &settings)).blocks;
    assert!(!blocks.iter().any(|block| matches!(block, Block::Title { .. } | Block::Drawing { .. })));
    assert!(blocks.iter().any(|block| matches!(block, Block::Code { .. })));
    let lines = outline(&blocks);
    assert!(
        lines.contains(&"paragraph: Imported bore.csv.".to_owned()) || lines.contains(&"meta: Imported bore.csv.".to_owned()),
        "{lines:#?}"
    );
    assert!(!lines.iter().any(|line| line.ends_with(": Bore is centred.")));
    // Leaving out an analysis leaves out all its parts.
    let without = english(bore(), |input| build_report(input, &toggle(&settings, "a1", &items))).blocks;
    assert!(!without.iter().any(|block| matches!(block, Block::Code { .. } | Block::Link { .. })));
    // Keys of entries that are gone are dropped.
    let mut stale = settings.clone();
    stale.toggled.push("gone".into());
    assert!(!toggle(&stale, "a1", &items).toggled.contains(&"gone".to_owned()));
}

#[test]
fn writes_everything_in_the_chosen_language_with_the_regions_numbers() {
    let untitled = ProjectInfo { title: String::new(), description: String::new() };
    let doc = with(bore(), Lang::Es, COMMA, untitled, |input| build_report(input, &defaults()));
    assert_eq!(doc.title, "Reporte de StatLab");
    let tables: Vec<_> =
        doc.blocks.iter().filter_map(|block| if let Block::Table { table, .. } = block { Some(table) } else { None }).collect();
    assert_eq!(tables[1].head[..4], ["Variable", "N", "N*", "Media"]);
    assert_eq!(tables[1].rows[0][3], "20,0220");
    assert_eq!(tables[1].sheet.columns[3].values, [Some(Cell::Number(20.022))]);
    assert!(doc.blocks.contains(&Block::Meta { text: "Preparado por Ana, Luis · 3 de diciembre de 2026".into() }));
}

#[test]
fn names_files_with_plain_words() {
    assert_eq!(file_slug("Estadísticas descriptivas: línea 4"), "estadisticas-descriptivas-linea-4");
    assert_eq!(file_slug("***"), "report");
}

// ---- Notebooks -------------------------------------------------------------------------------

const SCRIPT: &str =
    "# Histogram, as computed by StatLab (https://statlab.cc).\nimport numpy as np\n\nvalues = [1, 2, 3]\nresult = {\"n\": len(values)}\n";

fn result(title: &str, author: Option<&str>, when: &str, code: &str) -> NotebookResult {
    NotebookResult { title: title.into(), author: author.map(str::to_owned), when: when.into(), code: code.into() }
}

fn source(cell: &Value) -> String {
    cell["source"].as_array().unwrap().iter().map(|line| line.as_str().unwrap()).collect()
}

#[test]
fn notebooks_are_nbformat_4_5_files_whose_code_cells_hold_each_script_exactly() {
    let file: Value =
        serde_json::from_str(&notebook(&[result("Histogram", Some("Ana"), "2026-12-03T15:00:00Z", SCRIPT)], Lang::En, None, 0.0)).unwrap();
    assert_eq!(file["nbformat"], 4);
    assert_eq!(file["nbformat_minor"], 5);
    assert_eq!(file["metadata"]["kernelspec"], json!({ "name": "python3", "display_name": "Python 3", "language": "python" }));
    let cells = file["cells"].as_array().unwrap();
    assert_eq!(cells.iter().map(|cell| cell["cell_type"].as_str().unwrap()).collect::<Vec<_>>(), ["markdown", "code", "code"]);
    assert!(
        source(&cells[0]).starts_with("# Histogram\n\nby Ana · December 3, 2026 at 3:00 PM\n\nMade with StatLab (https://statlab.cc)."),
        "{}",
        source(&cells[0])
    );
    assert_eq!(source(&cells[1]), SCRIPT);
    let lines = cells[1]["source"].as_array().unwrap();
    assert!(lines[..lines.len() - 1].iter().all(|line| line.as_str().unwrap().ends_with('\n')));
    assert_eq!((&cells[1]["execution_count"], &cells[1]["outputs"], &cells[1]["metadata"]), (&Value::Null, &json!([]), &json!({})));
    assert_eq!(cells[2]["source"], json!(["result"]));
    // Every cell has its own id, as nbformat 4.5 asks.
    let ids: Vec<&str> = cells.iter().map(|cell| cell["id"].as_str().unwrap()).collect();
    assert_eq!(ids.iter().collect::<std::collections::HashSet<_>>().len(), ids.len());
    assert!(ids.iter().all(|id| (1..=64).contains(&id.len()) && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')));
}

#[test]
fn notebooks_give_each_of_several_results_its_own_heading_in_the_interface_language() {
    let results = [
        result("Histograma", None, "2026-12-03T15:00:00Z", "result = 1"),
        result("Gráfica de caja", Some("Luis"), "2026-12-03T16:00:00Z", "result = 2"),
    ];
    let file: Value = serde_json::from_str(&notebook(&results, Lang::Es, Some("Línea 3"), 0.0)).unwrap();
    let cells = file["cells"].as_array().unwrap();
    let markdown: Vec<String> = cells.iter().filter(|cell| cell["cell_type"] == "markdown").map(source).collect();
    assert!(markdown[0].starts_with("# Línea 3\n\nHecho con StatLab"));
    assert!(markdown[1].starts_with("## Histograma\n\n3 de diciembre de 2026"));
    assert!(markdown[2].starts_with("## Gráfica de caja\n\npor Luis · 3 de diciembre de 2026"));
    assert_eq!(cells.len(), 7);
}

#[test]
fn keeps_dollar_signs_and_braces_in_titles_and_authors_as_typed() {
    // v1 filled its messages with String.replace, so `$&` in a title or author came out as the
    // placeholder it replaced (fixed in R6, in v1 too).
    let title = "Cost $& $1 $$ {date}";
    let info = ProjectInfo { title: title.into(), description: String::new() };
    let doc = with(bore(), Lang::En, POINT, info, |input| build_report(input, &defaults()));
    assert_eq!(doc.title, title);
    assert_eq!(doc.footer, format!("{title} · December 3, 2026"));
    assert_eq!(outline(&doc.blocks)[0], format!("title: {title}"));
    let file: Value = serde_json::from_str(&notebook(
        &[result("Histogram", Some("Ana $& {name}"), "2026-12-03T15:00:00Z", SCRIPT)],
        Lang::En,
        Some(title),
        0.0,
    ))
    .unwrap();
    let markdown: Vec<String> =
        file["cells"].as_array().unwrap().iter().filter(|cell| cell["cell_type"] == "markdown").map(source).collect();
    assert_eq!(markdown.len(), 1);
    assert!(markdown[0].contains("by Ana $& {name} · December 3, 2026"), "{}", markdown[0]);
    let two = [
        result("Histogram", Some("Ana $& {name}"), "2026-12-03T15:00:00Z", SCRIPT),
        result("Boxplot", None, "2026-12-03T16:00:00Z", SCRIPT),
    ];
    let file: Value = serde_json::from_str(&notebook(&two, Lang::En, Some(title), 0.0)).unwrap();
    let markdown: Vec<String> =
        file["cells"].as_array().unwrap().iter().filter(|cell| cell["cell_type"] == "markdown").map(source).collect();
    assert!(markdown[0].starts_with(&format!("# {title}\n")), "{}", markdown[0]);
}
