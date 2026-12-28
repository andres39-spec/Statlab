//! The storyboard report (P4): a project with a workspace told phase by phase. The roadmap and its
//! purpose with a table of its phases; then each phase in order, with its status (passed, by whom
//! and when, or open), its tollgate, the checklist with its ticks and the notes; each tool filed in
//! the phase, with its purpose, its fields and tables (computed values worked out, empty fields and
//! rows left out) and its drawing; and the analyses and notes of the Output attached to the phase,
//! each as the plain report writes it. What is attached to no phase follows under its own heading,
//! and the data close the report.
//!
//! It is generic over the tool library: every tool is written from its definition
//! (`statlab_data::workspace::tool`), so a new tool needs no change here.

use statlab_data::format::{display_number, format_number};
use statlab_data::js;
use statlab_data::json::{Js, text};
use statlab_data::workspace::{
    FieldDef, FieldKind, Section, TableDef, ToolDef, computed, entry_phase, tool, workspace_roadmap, workspace_tools,
};

use super::tool_drawing;
use crate::charts::shapes::Drawing;
use crate::i18n::storyboard as words;
use crate::i18n::strings as ui;
use crate::i18n::{Lang, translate};
use crate::views::{TableData, numeric_column, text_column};
use crate::writers::document::{
    Block, Included, OutputEntry, ReportDoc, ReportInput, ReportSettings, STORYBOARD, code, cover_blocks, data_blocks, entry_blocks,
    file_slug, paragraphs, report_analyses, reportable, title_of,
};
use crate::writers::intl::{DateStyle, format_date};
use statlab_data::files::xlsx::parse_iso_date;
use statlab_data::worksheet::Worksheet;

/// A value longer than this many UTF-16 units is written as a paragraph rather than a table cell.
const LONG_VALUE: usize = 120;

/// The workspace a report tells, when the project has one on a roadmap StatLab knows.
fn story_workspace<'a>(input: &ReportInput<'a>) -> Option<&'a Js> {
    input.workspace.filter(|workspace| workspace_roadmap(workspace).is_some())
}

/// Whether the project's report can be a storyboard: it has a workspace on a known roadmap.
pub fn has_storyboard(input: &ReportInput) -> bool {
    story_workspace(input).is_some()
}

/// Whether the report the settings ask for is the storyboard.
pub fn is_storyboard(input: &ReportInput, settings: &ReportSettings) -> bool {
    has_storyboard(input) && Included::new(input, settings).on(STORYBOARD)
}

fn t(text: &crate::i18n::Localized, lang: Lang, vars: &[(&str, &str)]) -> String {
    translate(text, lang, vars)
}

/// A date the workspace keeps, in the report's words: a day (`2026-12-20`) as that day, a moment
/// in the reader's local time; anything else as written.
fn when(value: &str, input: &ReportInput) -> String {
    let value = js::trim(value);
    let time = parse_iso_date(value);
    if time.is_nan() {
        return value.to_owned();
    }
    // A day alone is midnight UTC; in local time it could fall on the day before.
    let offset = if value.len() == 10 { 0.0 } else { input.time_zone_offset };
    format_date(time, offset, input.lang, DateStyle::Long)
}

/// A computed value as the reports write numbers they work out: 6 significant digits.
fn computed_text(value: f64, input: &ReportInput) -> String {
    format_number(js::number(&js::to_precision(value, 6)), input.regional)
}

/// A field's or a cell's value as the report shows it, with its number for files; `None` when it
/// is empty (an unticked box is empty in a list of fields, and "No" in a table's row).
fn value_of(field: &FieldDef, row: &Js, data: &Js, input: &ReportInput, in_table: bool) -> Option<(String, Option<f64>)> {
    let lang = code(input.lang);
    let value = row.get(field.key);
    match field.kind {
        FieldKind::Text | FieldKind::LongText | FieldKind::Date => {
            let value = js::trim(text(value).unwrap_or_default());
            (!value.is_empty()).then(|| (value.to_owned(), None))
        }
        FieldKind::Number => match value {
            Some(Js::Number(x)) if x.is_finite() && field.is_invalid(row) => {
                Some((t(&words::INVALID, input.lang, &[("value", &display_number(*x, input.regional))]), Some(*x)))
            }
            Some(Js::Number(x)) if x.is_finite() => Some((display_number(*x, input.regional), Some(*x))),
            _ => None,
        },
        FieldKind::Check => match value {
            Some(Js::Bool(true)) => Some((words::YES.get(input.lang).to_owned(), None)),
            _ if in_table => Some((words::NO.get(input.lang).to_owned(), None)),
            _ => None,
        },
        FieldKind::Choice(options) => {
            let chosen = text(value).unwrap_or_default();
            options.iter().find(|(id, _)| *id == chosen && !chosen.is_empty()).map(|(_, label)| (label.get(lang).to_owned(), None))
        }
        // A code (an action priority, a Kano category, a quadrant) in its words.
        FieldKind::Computed(_) => computed(&field.kind, row, data).map(|x| match field.code_text(x, lang) {
            Some(words) => (words.to_owned(), None),
            None => (computed_text(x, input), Some(x)),
        }),
    }
}

/// Whether a column holds numbers: typed or worked out, but not a code written in words.
fn is_numeric(column: &FieldDef) -> bool {
    match column.kind {
        FieldKind::Number => true,
        FieldKind::Computed(_) => column.codes.is_empty(),
        _ => false,
    }
}

/// Whether a row holds nothing the person typed: every cell blank, every box unticked.
fn is_empty_row(table: &TableDef, row: &Js, data: &Js, input: &ReportInput) -> bool {
    table
        .columns
        .iter()
        .filter(|column| !matches!(column.kind, FieldKind::Computed(_)))
        .all(|column| value_of(column, row, data, input, false).is_none())
}

/// A tool's table with its computed columns, the empty rows left out; `None` when no row is left.
fn tool_table(table: &TableDef, data: &Js, input: &ReportInput) -> Option<(TableData, Option<String>)> {
    let rows: Vec<&Js> =
        statlab_data::workspace::rows(data, table.key).iter().filter(|row| !is_empty_row(table, row, data, input)).collect();
    if rows.is_empty() {
        return None;
    }
    let lang = code(input.lang);
    let numeric: Vec<bool> = table.columns.iter().map(is_numeric).collect();
    let cells: Vec<Vec<(String, Option<f64>)>> = rows
        .iter()
        .map(|row| table.columns.iter().map(|column| value_of(column, row, data, input, true).unwrap_or_default()).collect())
        .collect();
    let head: Vec<String> = table.columns.iter().map(|column| column.label.get(lang).to_owned()).collect();
    let columns = head
        .iter()
        .enumerate()
        .map(|(i, name)| {
            if numeric[i] {
                numeric_column(name, cells.iter().map(|row| row[i].1))
            } else {
                text_column(name, cells.iter().map(|row| row[i].0.clone()))
            }
        })
        .collect();
    let totals: Vec<String> = table
        .totals
        .iter()
        .filter_map(|(label, f)| {
            let value = computed(&FieldKind::Computed(*f), data, data)?;
            Some(format!("{}: {}", label.get(lang), computed_text(value, input)))
        })
        .collect();
    let table = TableData {
        head,
        rows: cells.into_iter().map(|row| row.into_iter().map(|(shown, _)| shown).collect()).collect(),
        numeric,
        sheet: Worksheet { columns },
    };
    Some((table, (!totals.is_empty()).then(|| totals.join(" · "))))
}

/// A tool's title, or its kind's name when it has none.
fn tool_title(item: &Js, def: &ToolDef, lang: Lang) -> String {
    let title = js::trim(text(item.get("title")).unwrap_or_default());
    if title.is_empty() { def.name.get(code(lang)).to_owned() } else { title.to_owned() }
}

/// The name a tool's drawing and tables take as files: its id and title, as `t3-fishbone`.
fn tool_file_name(item: &Js, def: &ToolDef, lang: Lang) -> String {
    format!("{}-{}", text(item.get("id")).unwrap_or("tool"), file_slug(&tool_title(item, def, lang)))
}

/// A tool as the storyboard writes it, its title at `level`.
pub fn tool_blocks(item: &Js, input: &ReportInput, level: u8) -> Vec<Block> {
    let Some(def) = text(item.get("kind")).and_then(tool) else { return Vec::new() };
    let (lang, code) = (input.lang, code(input.lang));
    let data = item.get("data").unwrap_or(&Js::Null);
    let title = tool_title(item, def, lang);
    let mut blocks = vec![Block::Heading { text: title.clone(), level }];
    let kind = def.name.get(code);
    let edited = text(item.get("updatedAt")).filter(|at| !js::trim(at).is_empty());
    let meta = match edited {
        Some(at) => t(&words::EDITED, lang, &[("kind", kind), ("date", &when(at, input))]),
        None if title != kind => kind.to_owned(),
        None => String::new(),
    };
    if !meta.is_empty() {
        blocks.push(Block::Meta { text: meta });
    }
    blocks.push(Block::Paragraph { text: def.purpose.get(code).to_owned() });
    if let Some(drawing) = tool_drawing(def.kind, data, code) {
        blocks.push(Block::Drawing { drawing, parts: Vec::new(), name: tool_file_name(item, def, lang) });
    }
    for section in def.sections {
        match section {
            Section::Fields { heading, fields } => {
                let values: Vec<(&FieldDef, String)> =
                    fields.iter().filter_map(|field| value_of(field, data, data, input, false).map(|(shown, _)| (field, shown))).collect();
                if values.is_empty() {
                    continue;
                }
                if let Some(heading) = heading {
                    blocks.push(Block::Heading { text: heading.get(code).to_owned(), level: level + 1 });
                }
                let label_level = if heading.is_some() { level + 2 } else { level + 1 };
                // Short values together in a table of fields; a long one as its own paragraphs.
                let mut short: Vec<(String, String)> = Vec::new();
                let flush = |short: &mut Vec<(String, String)>, blocks: &mut Vec<Block>| {
                    if short.is_empty() {
                        return;
                    }
                    let head = vec![words::FIELD.get(lang).to_owned(), words::VALUE.get(lang).to_owned()];
                    let columns = vec![
                        text_column(&head[0], short.iter().map(|(label, _)| label.clone())),
                        text_column(&head[1], short.iter().map(|(_, value)| value.clone())),
                    ];
                    let rows = short.drain(..).map(|(label, value)| vec![label, value]).collect();
                    blocks.push(Block::Table {
                        table: TableData { head, rows, numeric: vec![false, false], sheet: Worksheet { columns } },
                        note: None,
                        wrap: true,
                    });
                };
                for (field, value) in values {
                    let long = matches!(field.kind, FieldKind::LongText) || value.contains('\n') || js::length(&value) > LONG_VALUE;
                    if long {
                        flush(&mut short, &mut blocks);
                        blocks.push(Block::Heading { text: field.label.get(code).to_owned(), level: label_level });
                        for paragraph in paragraphs(&value) {
                            let paragraph = js::trim(paragraph);
                            if !paragraph.is_empty() {
                                blocks.push(Block::Paragraph { text: paragraph.to_owned() });
                            }
                        }
                    } else {
                        short.push((field.label.get(code).to_owned(), value));
                    }
                }
                flush(&mut short, &mut blocks);
            }
            Section::Table(table) => {
                if let Some((data_table, note)) = tool_table(table, data, input) {
                    blocks.push(Block::Heading { text: table.label.get(code).to_owned(), level: level + 1 });
                    blocks.push(Block::Table { table: data_table, note, wrap: true });
                }
            }
        }
    }
    blocks
}

/// What a tool adds to the ZIP download beside the report: its drawing and its tables, by file name.
pub struct ToolFiles {
    pub name: String,
    pub drawing: Option<Drawing>,
    pub tables: Vec<TableData>,
}

/// The tools of the storyboard the settings ask for, as files; none when the report is the plain one.
pub fn tool_files(input: &ReportInput, settings: &ReportSettings) -> Vec<ToolFiles> {
    let Some(workspace) = story_workspace(input).filter(|_| is_storyboard(input, settings)) else { return Vec::new() };
    let lang = input.lang;
    workspace_tools(workspace)
        .iter()
        .filter_map(|item| {
            let def = text(item.get("kind")).and_then(tool)?;
            let data = item.get("data").unwrap_or(&Js::Null);
            let tables = def
                .sections
                .iter()
                .filter_map(|section| match section {
                    Section::Table(table) => tool_table(table, data, input).map(|(table, _)| table),
                    Section::Fields { .. } => None,
                })
                .collect();
            Some(ToolFiles { name: tool_file_name(item, def, lang), drawing: tool_drawing(def.kind, data, code(lang)), tables })
        })
        .collect()
}

/// The storyboard, or `None` when the project has no workspace on a known roadmap.
pub(crate) fn build_storyboard(input: &ReportInput, included: &Included) -> Option<ReportDoc> {
    let workspace = story_workspace(input)?;
    let map = workspace_roadmap(workspace)?;
    let (lang, code) = (input.lang, code(input.lang));
    let title = title_of(&input.info, lang);
    let date = format_date(input.now, input.time_zone_offset, lang, DateStyle::Long);
    let entries = reportable(input.entries);
    let analyses = report_analyses(entries.iter().copied());
    let current = text(workspace.get("current")).unwrap_or_default();
    let saved = statlab_data::json::array(workspace.get("phases")).unwrap_or_default();
    let phase_of =
        |entry: &OutputEntry| entry.id().and_then(|id| entry_phase(workspace, id)).filter(|id| map.phases.iter().any(|p| p.id == *id));
    let tools_in = |phase: &str| -> Vec<&Js> {
        workspace_tools(workspace)
            .iter()
            .filter(|item| text(item.get("phase")) == Some(phase) && text(item.get("kind")).and_then(tool).is_some())
            .collect()
    };

    let mut blocks = Vec::new();
    if included.on("cover") {
        blocks.extend(cover_blocks(input, &entries, &title, &date));
    }

    // The roadmap, and its phases at a glance.
    blocks.push(Block::Heading { text: t(&words::ROADMAP, lang, &[("name", map.name.get(code))]), level: 2 });
    blocks.push(Block::Paragraph { text: map.purpose.get(code).to_owned() });
    let status_of = |id: &str| {
        let phase = saved.iter().find(|phase| text(phase.get("id")) == Some(id));
        let passed = phase.is_some_and(|phase| text(phase.get("status")) == Some("passed"));
        (phase, passed)
    };
    let status_word = |id: &str, passed: bool| {
        if passed {
            words::PASSED
        } else if id == current {
            words::CURRENT
        } else {
            words::OPEN
        }
    };
    let head = vec![
        words::PHASE.get(lang).to_owned(),
        words::STATUS.get(lang).to_owned(),
        words::TOOLS.get(lang).to_owned(),
        words::ANALYSES.get(lang).to_owned(),
    ];
    let summary: Vec<(String, String, f64, f64)> = map
        .phases
        .iter()
        .enumerate()
        .map(|(i, phase)| {
            let (_, passed) = status_of(phase.id);
            let tools = tools_in(phase.id).len() as f64;
            let attached =
                entries.iter().filter(|entry| matches!(entry, OutputEntry::Analysis(_)) && phase_of(entry) == Some(phase.id)).count()
                    as f64;
            let name = t(&words::PHASE_HEADING, lang, &[("number", &(i + 1).to_string()), ("name", phase.name.get(code))]);
            (name, status_word(phase.id, passed).get(lang).to_owned(), tools, attached)
        })
        .collect();
    let columns = vec![
        text_column(&head[0], summary.iter().map(|row| row.0.clone())),
        text_column(&head[1], summary.iter().map(|row| row.1.clone())),
        numeric_column(&head[2], summary.iter().map(|row| Some(row.2))),
        numeric_column(&head[3], summary.iter().map(|row| Some(row.3))),
    ];
    let rows = summary.iter().map(|row| vec![row.0.clone(), row.1.clone(), row.2.to_string(), row.3.to_string()]).collect();
    blocks.push(Block::Table {
        table: TableData { head, rows, numeric: vec![false, false, true, true], sheet: Worksheet { columns } },
        note: None,
        wrap: true,
    });

    // Each phase in order.
    for (i, phase) in map.phases.iter().enumerate() {
        let (saved_phase, passed) = status_of(phase.id);
        blocks.push(Block::Heading {
            text: t(&words::PHASE_HEADING, lang, &[("number", &(i + 1).to_string()), ("name", phase.name.get(code))]),
            level: 2,
        });
        let field = |key: &str| js::trim(text(saved_phase.and_then(|phase| phase.get(key))).unwrap_or_default()).to_owned();
        let mut status = vec![status_word(phase.id, passed).get(lang).to_owned()];
        if passed {
            let (by, at) = (field("signedBy"), field("signedAt"));
            if !by.is_empty() {
                status.push(t(&words::SIGNED_BY, lang, &[("name", &by)]));
            }
            if !at.is_empty() {
                status.push(when(&at, input));
            }
        }
        blocks.push(Block::Meta { text: status.join(" · ") });
        blocks.push(Block::Paragraph { text: t(&words::TOLLGATE, lang, &[("text", phase.tollgate.get(code))]) });
        if !phase.checklist.is_empty() {
            let checks = statlab_data::json::array(saved_phase.and_then(|phase| phase.get("checks"))).unwrap_or_default();
            let head = vec![words::CHECKLIST.get(lang).to_owned(), words::DONE.get(lang).to_owned()];
            let rows: Vec<Vec<String>> = phase
                .checklist
                .iter()
                .enumerate()
                .map(|(k, check)| {
                    let done = matches!(checks.get(k), Some(Js::Bool(true)));
                    vec![check.get(code).to_owned(), if done { words::YES } else { words::NO }.get(lang).to_owned()]
                })
                .collect();
            let columns = vec![
                text_column(&head[0], rows.iter().map(|row| row[0].clone())),
                text_column(&head[1], rows.iter().map(|row| row[1].clone())),
            ];
            blocks.push(Block::Table {
                table: TableData { head, rows, numeric: vec![false, false], sheet: Worksheet { columns } },
                note: None,
                wrap: true,
            });
        }
        let mut contents = Vec::new();
        let notes = field("notes");
        if !notes.is_empty() {
            contents.push(Block::Heading { text: words::NOTES.get(lang).to_owned(), level: 3 });
            for paragraph in paragraphs(&notes) {
                contents.push(Block::Paragraph { text: js::trim(paragraph).to_owned() });
            }
        }
        for item in tools_in(phase.id) {
            contents.extend(tool_blocks(item, input, 3));
        }
        for entry in entries.iter().copied().filter(|entry| phase_of(entry) == Some(phase.id)) {
            contents.extend(entry_blocks(input, included, entry, &analyses, 3));
        }
        if contents.is_empty() {
            contents.push(Block::Paragraph { text: words::NOTHING_YET.get(lang).to_owned() });
        }
        blocks.extend(contents);
    }

    // What is attached to no phase.
    let outside: Vec<Block> = entries
        .iter()
        .copied()
        .filter(|entry| phase_of(entry).is_none())
        .flat_map(|entry| entry_blocks(input, included, entry, &analyses, 3))
        .collect();
    if !outside.is_empty() {
        blocks.push(Block::Heading { text: words::OUTSIDE.get(lang).to_owned(), level: 2 });
        blocks.push(Block::Paragraph { text: words::OUTSIDE_TEXT.get(lang).to_owned() });
        blocks.extend(outside);
    }

    if included.on("data") {
        blocks.extend(data_blocks(input));
    }
    blocks.push(Block::Meta { text: t(&ui::reportMadeWith, lang, &[]) });
    let footer = format!("{title} · {date}");
    Some(ReportDoc { title, lang, blocks, footer })
}
