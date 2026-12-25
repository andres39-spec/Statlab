//! The project report as data (v1's `src/report/document.ts`): which pieces it can hold (the items
//! the Report dialog lists, each with a checkbox) and the document those choices make, as blocks
//! that the HTML, Markdown and PDF writers each lay out. Everything is written in one language,
//! with the region's numbers.
//!
//! What each analysis shows comes from `view_of`, the result views, which the report takes as a
//! function as v1 calls `resultView`. Dates are read as ISO 8601 (`parse_iso_date`, as R5's files
//! read them), and written in the local time `time_zone_offset` minutes east of UTC (see `intl.rs`).
//! A message's `vars` fill its text in the order they arrive; after a trip through JSON that is the
//! order of their names, where v1 keeps the order they were written in, which differs only when one
//! value holds another's placeholder.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;
use statlab_data::files::xlsx::parse_iso_date;
use statlab_data::format::{column_label, display_value};
use statlab_data::js;
use statlab_data::json::Js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{Worksheet, row_count, used_column_count};

use super::intl::{DateStyle, format_date};
use super::normalize::nfd;
use crate::charts::shapes::Drawing;
use crate::i18n::strings as ui;
use crate::i18n::{Lang, Localized, plural, translate};
use crate::views::{ResultView, TableData};

pub const SITE: &str = "https://statlab.cc";

/// Above this many cells the data start unticked, and the report shows only the first rows.
pub const DATA_DEFAULT_CELLS: usize = 1_000;
pub const DATA_MAX_ROWS: usize = 500;

/// Text in both languages, as an entry keeps it (v1's `Localized`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Text {
    pub en: String,
    pub es: String,
}

impl Text {
    pub fn get(&self, lang: Lang) -> &str {
        match lang {
            Lang::En => &self.en,
            Lang::Es => &self.es,
        }
    }
}

/// `translate(text, lang, vars)` for an entry's own text: each `{name}` replaced, in the order of `vars`.
pub fn fill(text: &str, vars: &[(String, String)]) -> String {
    let mut out = text.to_owned();
    for (name, value) in vars {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

fn t(text: &Localized, lang: Lang, vars: &[(&str, &str)]) -> String {
    translate(text, lang, vars)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectInfo {
    pub title: String,
    pub description: String,
}

/// A message's placeholders and their values, in the order they come.
fn vars<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Vec<(String, String)>>, D::Error> {
    let map: Option<serde_json::Map<String, Value>> = Option::deserialize(deserializer)?;
    Ok(map.map(|map| map.into_iter().map(|(name, value)| (name, value.as_str().unwrap_or_default().to_owned())).collect()))
}

/// What a command did, or why it could not.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageEntry {
    pub id: String,
    pub created_at: String,
    #[serde(default)]
    pub author: Option<String>,
    pub title: Text,
    pub text: Text,
    #[serde(default, deserialize_with = "vars")]
    pub vars: Option<Vec<(String, String)>>,
    /// About this session only: not saved with the project, nor offered in the report.
    #[serde(default)]
    pub transient: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisEntry {
    pub id: String,
    pub created_at: String,
    #[serde(default)]
    pub author: Option<String>,
    /// The menu tool, such as `stat.basic.descriptive`.
    pub analysis: String,
    pub title: Text,
    /// The Python that runs (or ran) the analysis, with its data written in.
    pub code: String,
    /// `{ state: 'done', result }`, or how it failed; the result views read the result.
    pub status: Value,
    /// When it last ran again on changed data.
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteEntry {
    pub id: String,
    pub created_at: String,
    #[serde(default)]
    pub author: Option<String>,
    pub text: String,
}

/// An entry of the Output pane's log; a planned tool's, which the report never shows, is `Planned`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum OutputEntry {
    Message(MessageEntry),
    Analysis(AnalysisEntry),
    Note(NoteEntry),
    #[serde(other)]
    Planned,
}

impl OutputEntry {
    /// The entry's id; a planned tool's has none.
    pub fn id(&self) -> Option<&str> {
        match self {
            OutputEntry::Message(entry) => Some(&entry.id),
            OutputEntry::Analysis(entry) => Some(&entry.id),
            OutputEntry::Note(entry) => Some(&entry.id),
            OutputEntry::Planned => None,
        }
    }

    fn author(&self) -> Option<&str> {
        match self {
            OutputEntry::Message(entry) => entry.author.as_deref(),
            OutputEntry::Analysis(entry) => entry.author.as_deref(),
            OutputEntry::Note(entry) => entry.author.as_deref(),
            OutputEntry::Planned => None,
        }
    }
}

/// The Learn article about a tool.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LearnLink {
    pub path: String,
    pub title: String,
}

/// v1's `learnLink(tool, lang)`.
pub type LearnLinkOf<'a> = dyn Fn(&str, Lang) -> Option<LearnLink> + 'a;

pub struct ReportInput<'a> {
    pub info: ProjectInfo,
    pub entries: &'a [OutputEntry],
    pub worksheet: Worksheet,
    /// The name in Project details, which signs the report along with the entries' authors.
    pub author: String,
    /// The project's file name, if it has one.
    pub file_name: Option<String>,
    pub regional: Regional,
    pub lang: Lang,
    /// Milliseconds since 1970.
    pub now: f64,
    /// The local time's offset from UTC, in minutes east (`-now.getTimezoneOffset()`).
    pub time_zone_offset: f64,
    /// The Learn article about a tool, if there is one.
    pub learn_link: Option<&'a LearnLinkOf<'a>>,
    /// What an analysis shows, in the report's language and numbers (v1's `viewOf`, `resultView`).
    pub view_of: &'a dyn Fn(&AnalysisEntry) -> ResultView,
    /// The project workspace (P4), if the project has one: its report is then the storyboard,
    /// the project told phase by phase, unless the reader unticks it.
    pub workspace: Option<&'a Js>,
}

/// Something the report can include, with a checkbox in the Report dialog.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportItem {
    pub key: String,
    pub label: String,
    pub default_on: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<ReportItem>>,
}

/// What the report builder remembers (`statlab_data::report_settings` reads it from files).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReportSettings {
    /// Report items whose check box differs from its default, by item key.
    pub toggled: Vec<String>,
    pub paper: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Block {
    Title {
        text: String,
    },
    Heading {
        text: String,
        level: u8,
    },
    Meta {
        text: String,
    },
    Paragraph {
        text: String,
    },
    Table {
        table: TableData,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        note: Option<String>,
        /// Whether a cell too wide for its column runs onto more lines in the PDF rather than being
        /// cut with "…": the storyboard's checklists and tools' tables, whose words matter. HTML and
        /// Markdown always wrap.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        wrap: bool,
    },
    /// `parts` are the same picture in pieces (one per column) that a page break may separate.
    Drawing {
        drawing: Drawing,
        parts: Vec<Drawing>,
        name: String,
    },
    Code {
        text: String,
        name: String,
    },
    Link {
        lead: String,
        text: String,
        url: String,
    },
}

fn lang_code<S: Serializer>(lang: &Lang, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(code(*lang))
}

/// `en` or `es`.
pub fn code(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "en",
        Lang::Es => "es",
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReportDoc {
    pub title: String,
    #[serde(serialize_with = "lang_code")]
    pub lang: Lang,
    pub blocks: Vec<Block>,
    /// For the foot of every page.
    pub footer: String,
}

/// The analyses that finished, which are the ones a report can show.
pub fn finished(entry: &OutputEntry) -> Option<&AnalysisEntry> {
    match entry {
        OutputEntry::Analysis(analysis) if analysis.status.get("state").and_then(Value::as_str) == Some("done") => Some(analysis),
        _ => None,
    }
}

/// An analysis that did not finish, with why, in the reader's language: a report names it rather
/// than leaving it out (M4 review: `statlab run` said the report says why, and it did not).
pub fn failure(entry: &OutputEntry, lang: Lang) -> Option<(&AnalysisEntry, String)> {
    let OutputEntry::Analysis(analysis) = entry else { return None };
    if analysis.status.get("state").and_then(Value::as_str) != Some("failed") {
        return None;
    }
    let message = analysis.status.get("message").and_then(Value::as_str).unwrap_or_default();
    let why = match analysis.status.get("reason").and_then(Value::as_str).unwrap_or_default() {
        "start" => translate(&ui::analysisStartFailed, lang, &[("message", message)]),
        "python" => translate(&ui::analysisPythonFailed, lang, &[("message", &crate::i18n::engine_errors::engine_error(message, lang))]),
        "interrupted" => ui::analysisInterrupted.get(lang).to_owned(),
        _ => ui::analysisBadResult.get(lang).to_owned(),
    };
    Some((analysis, why))
}

/// What the report can show, in Output order. Messages about files and planned tools are never offered.
pub(crate) fn reportable(entries: &[OutputEntry]) -> Vec<&OutputEntry> {
    entries
        .iter()
        .filter(|entry| {
            finished(entry).is_some()
                || failure(entry, Lang::En).is_some()
                || matches!(entry, OutputEntry::Note(_))
                || matches!(entry, OutputEntry::Message(message) if message.transient != Some(true))
        })
        .collect()
}

/// A finished analysis with the name its files get: its place among the analyses and its English title.
pub struct ReportAnalysis<'a> {
    pub entry: &'a AnalysisEntry,
    /// Such as 01-descriptive-statistics; the same whatever is ticked, so files keep their names.
    pub name: String,
}

pub fn report_analyses<'a>(entries: impl IntoIterator<Item = &'a OutputEntry>) -> Vec<ReportAnalysis<'a>> {
    entries
        .into_iter()
        .filter_map(finished)
        .enumerate()
        .map(|(i, entry)| ReportAnalysis { entry, name: format!("{:02}-{}", i + 1, file_slug(&entry.title.en)) })
        .collect()
}

/// The file name of one of a result's several graphs or tables: 01-histogram, or 01-histogram-2 for the second.
pub fn part_name(name: &str, index: usize, count: usize) -> String {
    if count > 1 { format!("{name}-{}", index + 1) } else { name.to_owned() }
}

/// `text.replace(/\s+/g, ' ')`.
fn collapse_space(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        if js::is_space(c) {
            space = true;
        } else {
            if space {
                out.push(' ');
                space = false;
            }
            out.push(c);
        }
    }
    if space {
        out.push(' ');
    }
    out
}

fn shorten(text: &str, length: usize) -> String {
    let line = js::trim(&collapse_space(text)).to_owned();
    if js::length(&line) > length {
        format!("{}…", js::slice(&line, 0.0, Some((length - 1) as f64)).trim_end_matches(js::is_space))
    } else {
        line
    }
}

pub fn title_of(info: &ProjectInfo, lang: Lang) -> String {
    let title = js::trim(&info.title);
    if title.is_empty() { t(&ui::reportUntitled, lang, &[]) } else { title.to_owned() }
}

/// The pieces of the report, each with its default: everything but the Python code, and the data only when small.
pub fn report_items(input: &ReportInput) -> Vec<ReportItem> {
    let lang = input.lang;
    let columns = used_column_count(&input.worksheet);
    let rows = row_count(&input.worksheet);
    let mut items = Vec::new();
    if crate::workspace::storyboard::has_storyboard(input) {
        items.push(ReportItem {
            key: STORYBOARD.into(),
            label: crate::i18n::storyboard::ITEM.get(lang).to_owned(),
            default_on: true,
            children: None,
        });
    }
    items.push(ReportItem { key: "cover".into(), label: t(&ui::reportCover, lang, &[]), default_on: true, children: None });
    if columns > 0 {
        let (count_columns, count_rows) = (columns.to_string(), rows.to_string());
        items.push(ReportItem {
            key: "data".into(),
            label: t(
                &ui::reportData,
                lang,
                &[
                    ("columns", &t(&plural(columns as f64, ui::reportColumnsOne, ui::reportColumns), lang, &[("count", &count_columns)])),
                    ("rows", &t(&plural(rows as f64, ui::reportRowsOne, ui::reportRows), lang, &[("count", &count_rows)])),
                ],
            ),
            default_on: columns * rows <= DATA_DEFAULT_CELLS,
            children: None,
        });
    }
    for entry in reportable(input.entries) {
        if let Some(analysis) = finished(entry) {
            let view = (input.view_of)(analysis);
            let mut children = Vec::new();
            let child = |key: &str, label: String, default_on: bool| ReportItem {
                key: format!("{}#{key}", analysis.id),
                label,
                default_on,
                children: None,
            };
            if !view.tables.is_empty() {
                children.push(child("table", t(if view.tables.len() > 1 { &ui::reportTables } else { &ui::reportTable }, lang, &[]), true));
            }
            if !view.graphs.is_empty() {
                let label = if view.graphs.len() > 1 { t(&ui::reportGraphs, lang, &[]) } else { view.graphs[0].title.clone() };
                children.push(child("graph", label, true));
            }
            if !view.plain.is_empty() {
                children.push(child("plain", t(&ui::plainTitle, lang, &[]), true));
            }
            if !view.explain.is_empty() || !view.details.is_empty() {
                children.push(child("explain", t(&ui::explainTitle, lang, &[]), true));
            }
            children.push(child("code", t(&ui::reportCode, lang, &[]), false));
            items.push(ReportItem {
                key: analysis.id.clone(),
                label: analysis.title.get(lang).to_owned(),
                default_on: true,
                children: Some(children),
            });
        } else if let Some((analysis, _)) = failure(entry, lang) {
            items.push(ReportItem {
                key: analysis.id.clone(),
                label: format!("{}: {}", analysis.title.get(lang), t(&ui::reportDidNotFinish, lang, &[])),
                default_on: true,
                children: None,
            });
        } else if let OutputEntry::Note(note) = entry {
            items.push(ReportItem {
                key: note.id.clone(),
                label: format!("{}: {}", t(&ui::note, lang, &[]), shorten(&note.text, 60)),
                default_on: true,
                children: None,
            });
        } else if let OutputEntry::Message(message) = entry {
            let text = fill(message.text.get(lang), message.vars.as_deref().unwrap_or_default());
            items.push(ReportItem {
                key: message.id.clone(),
                label: format!("{}: {}", message.title.get(lang), shorten(&text, 60)),
                default_on: false,
                children: None,
            });
        }
    }
    items
}

/// The report item that tells a project with a workspace phase by phase; unticked, the report is
/// the plain one. Kept in `toggled` like every item, so files saved before it read as they did.
pub const STORYBOARD: &str = "storyboard";

/// Whether a piece is in the report: its default, unless the reader flipped it.
pub fn is_included(key: &str, default_on: bool, settings: &ReportSettings) -> bool {
    default_on != settings.toggled.iter().any(|k| k == key)
}

/// Flip one piece, keeping only keys the report still has.
pub fn toggle(settings: &ReportSettings, key: &str, items: &[ReportItem]) -> ReportSettings {
    let keys: Vec<&str> = items
        .iter()
        .flat_map(|item| std::iter::once(item.key.as_str()).chain(item.children.iter().flatten().map(|child| child.key.as_str())))
        .collect();
    let toggled: Vec<String> = if settings.toggled.iter().any(|k| k == key) {
        settings.toggled.iter().filter(|k| *k != key).cloned().collect()
    } else {
        settings.toggled.iter().cloned().chain(std::iter::once(key.to_owned())).collect()
    };
    ReportSettings { toggled: toggled.into_iter().filter(|k| keys.contains(&k.as_str())).collect(), paper: settings.paper.clone() }
}

/// The worksheet as a table, up to DATA_MAX_ROWS rows.
pub fn data_table(worksheet: &Worksheet, regional: Regional) -> (TableData, usize, usize) {
    let columns = &worksheet.columns[..used_column_count(worksheet)];
    let total = row_count(worksheet);
    let shown = total.min(DATA_MAX_ROWS);
    let head = columns
        .iter()
        .enumerate()
        .map(|(i, column)| {
            let label = column_label(i, Some(column));
            if column.name.is_empty() { label } else { format!("{label} {}", column.name) }
        })
        .collect();
    let rows = (0..shown)
        .map(|row| columns.iter().map(|column| display_value(&column.values.get(row).cloned().flatten(), column.kind, regional)).collect())
        .collect();
    let table = TableData {
        head,
        rows,
        numeric: columns.iter().map(|column| column.kind != statlab_data::worksheet::ColumnType::Text).collect(),
        sheet: Worksheet { columns: columns.to_vec() },
    };
    (table, shown, total)
}

/// "Ana · 3 December 2026": who added something and when.
fn signature(author: Option<&str>, created_at: &str, input: &ReportInput) -> String {
    let date = parse_iso_date(created_at);
    let when = if date.is_nan() { String::new() } else { format_date(date, input.time_zone_offset, input.lang, DateStyle::MediumShort) };
    let by = match author {
        Some(name) if !name.is_empty() => t(&ui::entryBy, input.lang, &[("name", name)]),
        _ => String::new(),
    };
    [by, when].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ")
}

/// `text.split(/\n\s*\n/)`: pieces between blank lines.
pub(crate) fn paragraphs(text: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut start = 0;
    let mut at = 0;
    while let Some(offset) = text[at..].find('\n') {
        let newline = at + offset;
        // The run of white space after this line break, and the last line break in it.
        let rest = &text[newline + 1..];
        let run = rest.find(|c: char| !js::is_space(c)).unwrap_or(rest.len());
        match rest[..run].rfind('\n') {
            Some(last) => {
                pieces.push(&text[start..newline]);
                start = newline + 1 + last + 1;
                at = start;
            }
            None => at = newline + 1,
        }
    }
    pieces.push(&text[start..]);
    pieces
}

/// The report's items and settings: whether each piece is in.
pub(crate) struct Included<'a> {
    items: Vec<ReportItem>,
    settings: &'a ReportSettings,
}

impl Included<'_> {
    pub(crate) fn new<'a>(input: &ReportInput, settings: &'a ReportSettings) -> Included<'a> {
        Included { items: report_items(input), settings }
    }

    pub(crate) fn on(&self, key: &str) -> bool {
        let item = self
            .items
            .iter()
            .find(|candidate| candidate.key == key)
            .or_else(|| self.items.iter().flat_map(|candidate| candidate.children.iter().flatten()).find(|child| child.key == key));
        item.is_some_and(|item| is_included(&item.key, item.default_on, self.settings))
    }
}

/// The cover: the title, the description, who prepared it and when, and the project's file.
pub(crate) fn cover_blocks(input: &ReportInput, entries: &[&OutputEntry], title: &str, date: &str) -> Vec<Block> {
    let lang = input.lang;
    let mut blocks = vec![Block::Title { text: title.to_owned() }];
    let description = js::trim(&input.info.description);
    if !description.is_empty() {
        for paragraph in paragraphs(description) {
            blocks.push(Block::Paragraph { text: js::trim(paragraph).to_owned() });
        }
    }
    let mut authors: Vec<&str> = Vec::new();
    for name in entries.iter().map(|entry| js::trim(entry.author().unwrap_or_default())).chain(std::iter::once(js::trim(&input.author))) {
        if !name.is_empty() && !authors.contains(&name) {
            authors.push(name);
        }
    }
    let lines = [
        if authors.is_empty() {
            t(&ui::reportPrepared, lang, &[("date", date)])
        } else {
            t(&ui::reportPreparedBy, lang, &[("names", &authors.join(", ")), ("date", date)])
        },
        match &input.file_name {
            Some(name) if !name.is_empty() => t(&ui::reportProjectFile, lang, &[("name", name)]),
            _ => String::new(),
        },
    ];
    for line in lines.into_iter().filter(|line| !line.is_empty()) {
        blocks.push(Block::Meta { text: line });
    }
    blocks
}

/// The worksheet, under its heading.
pub(crate) fn data_blocks(input: &ReportInput) -> Vec<Block> {
    let lang = input.lang;
    let (table, shown, total) = data_table(&input.worksheet, input.regional);
    let note = (shown < total).then(|| t(&ui::reportDataCut, lang, &[("shown", &shown.to_string()), ("total", &total.to_string())]));
    vec![Block::Heading { text: t(&ui::reportDataHeading, lang, &[]), level: 2 }, Block::Table { table, note, wrap: false }]
}

/// One entry of the Output as the report writes it (an analysis with its tables, graphs,
/// explanations and code as ticked, an analysis that did not finish with why, a note or a message),
/// its heading at `level` and its parts' one below; nothing if it is not ticked. `names` are the
/// analyses' file names, from `report_analyses`.
pub(crate) fn entry_blocks(
    input: &ReportInput,
    included: &Included,
    entry: &OutputEntry,
    names: &[ReportAnalysis],
    level: u8,
) -> Vec<Block> {
    let lang = input.lang;
    let on = |key: &str| included.on(key);
    let mut blocks = Vec::new();
    match entry {
        OutputEntry::Analysis(analysis) if finished(entry).is_some() => {
            if !on(&analysis.id) {
                return blocks;
            }
            // A later analysis with the same id takes the name, as v1's Map does.
            let name = names
                .iter()
                .rev()
                .find(|named| named.entry.id == analysis.id)
                .map_or_else(|| analysis.id.clone(), |named| named.name.clone());
            blocks.push(Block::Heading { text: analysis.title.get(lang).to_owned(), level });
            let by = signature(analysis.author.as_deref(), &analysis.created_at, input);
            if !by.is_empty() {
                blocks.push(Block::Meta { text: by });
            }
            let view = (input.view_of)(analysis);
            if on(&format!("{}#table", analysis.id)) {
                for table in &view.tables {
                    if let Some(caption) = table.caption.as_ref().filter(|caption| !caption.is_empty()) {
                        blocks.push(Block::Heading { text: caption.clone(), level: level + 1 });
                    }
                    blocks.push(Block::Table { table: table.table.clone(), note: None, wrap: table.table.has_long() });
                }
            }
            if on(&format!("{}#graph", analysis.id)) {
                for (i, graph) in view.graphs.iter().enumerate() {
                    blocks.push(Block::Drawing {
                        drawing: graph.drawing.clone(),
                        parts: graph.parts.clone(),
                        name: part_name(&name, i, view.graphs.len()),
                    });
                    if let Some(key) = graph.key.as_ref().filter(|key| !key.is_empty()) {
                        blocks.push(Block::Meta { text: key.clone() });
                    }
                }
            }
            if !view.plain.is_empty() && on(&format!("{}#plain", analysis.id)) {
                blocks.push(Block::Heading { text: t(&ui::plainTitle, lang, &[]), level: level + 1 });
                for paragraph in &view.plain {
                    blocks.push(Block::Paragraph { text: paragraph.clone() });
                }
            }
            if on(&format!("{}#explain", analysis.id)) {
                blocks.push(Block::Heading { text: t(&ui::explainTitle, lang, &[]), level: level + 1 });
                for paragraph in view.explain.iter().chain(&view.details) {
                    blocks.push(Block::Paragraph { text: paragraph.clone() });
                }
                if let Some(link) = input.learn_link.and_then(|learn| learn(&analysis.analysis, lang)) {
                    blocks.push(Block::Link { lead: t(&ui::learnMore, lang, &[]), text: link.title, url: format!("{SITE}{}", link.path) });
                }
            }
            if on(&format!("{}#code", analysis.id)) {
                blocks.push(Block::Heading { text: t(&ui::reportCode, lang, &[]), level: level + 1 });
                blocks.push(Block::Code { text: analysis.code.clone(), name });
            }
        }
        OutputEntry::Analysis(analysis) => {
            let Some((_, why)) = failure(entry, lang) else { return blocks };
            if !on(&analysis.id) {
                return blocks;
            }
            blocks.push(Block::Heading { text: analysis.title.get(lang).to_owned(), level });
            blocks.push(Block::Paragraph { text: format!("{} {why}", t(&ui::reportDidNotFinishText, lang, &[])) });
        }
        OutputEntry::Note(note) => {
            if !on(&note.id) {
                return blocks;
            }
            blocks.push(Block::Heading { text: t(&ui::note, lang, &[]), level });
            let by = signature(note.author.as_deref(), &note.created_at, input);
            if !by.is_empty() {
                blocks.push(Block::Meta { text: by });
            }
            for paragraph in paragraphs(&note.text) {
                blocks.push(Block::Paragraph { text: js::trim(paragraph).to_owned() });
            }
        }
        OutputEntry::Message(message) => {
            if !on(&message.id) {
                return blocks;
            }
            blocks.push(Block::Heading { text: message.title.get(lang).to_owned(), level: level + 1 });
            blocks.push(Block::Paragraph { text: fill(message.text.get(lang), message.vars.as_deref().unwrap_or_default()) });
        }
        OutputEntry::Planned => {}
    }
    blocks
}

/// The report the settings ask for: the storyboard when the project has a workspace and it is
/// ticked, else every entry in Output order.
pub fn build_report(input: &ReportInput, settings: &ReportSettings) -> ReportDoc {
    let included = Included::new(input, settings);
    if included.on(STORYBOARD)
        && let Some(doc) = crate::workspace::storyboard::build_storyboard(input, &included)
    {
        return doc;
    }
    let lang = input.lang;
    let title = title_of(&input.info, lang);
    let date = format_date(input.now, input.time_zone_offset, lang, DateStyle::Long);
    let mut blocks = Vec::new();
    let entries = reportable(input.entries);
    if included.on("cover") {
        blocks.extend(cover_blocks(input, &entries, &title, &date));
    }
    if included.on("data") {
        blocks.extend(data_blocks(input));
    }
    let analyses = report_analyses(entries.iter().copied());
    for entry in entries.iter().copied() {
        blocks.extend(entry_blocks(input, &included, entry, &analyses, 2));
    }
    blocks.push(Block::Meta { text: t(&ui::reportMadeWith, lang, &[]) });
    let footer = format!("{title} · {date}");
    ReportDoc { title, lang, blocks, footer }
}

/// A file name from a title: lowercase ASCII words joined by hyphens.
pub fn file_slug(text: &str) -> String {
    // NFD without the combining diacritics (U+0300 to U+036F), in lowercase; then every run of
    // anything but a-z and 0-9 is one hyphen. No other character lowercases to ASCII once decomposed.
    let mut slug = String::new();
    for c in nfd(text).chars().filter(|c| !('\u{300}'..='\u{36F}').contains(c)) {
        let c = c.to_ascii_lowercase();
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            slug.push(c);
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_matches('-');
    let slug = slug.get(..60).unwrap_or(slug).trim_end_matches('-');
    if slug.is_empty() { "report".to_owned() } else { slug.to_owned() }
}
