//! The report as Markdown (GitHub-flavored tables), from v1's `src/report/markdown.ts`. Graphs are
//! either embedded as data URIs, so a single file is complete, or linked to the SVG files next to it
//! in the ZIP download.

use serde::Deserialize;
use statlab_data::js;

use super::base64;
use super::document::{Block, ReportDoc};
use super::view_types::TableData;
use crate::charts::shapes::{PRINT_PALETTE, drawing_to_svg};

/// `^` and `$` of a multiline JavaScript pattern: the line ends.
fn split_lines(text: &str) -> Vec<(&str, &str)> {
    // Each line with the terminator after it (empty for the last).
    let mut lines = Vec::new();
    let mut start = 0;
    for (at, c) in text.char_indices() {
        if js::is_line_terminator(c) {
            lines.push((&text[start..at], &text[at..at + c.len_utf8()]));
            start = at + c.len_utf8();
        }
    }
    lines.push((&text[start..], ""));
    lines
}

/// Text that Markdown shows as written: its markup characters escaped.
pub fn escape_markdown(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '|' | '~') {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    // `/^(\s*)(#+|[+=-]+|\d+[.)])(?=\s|$)/gm`: a line that would start a heading, a list or a rule
    // gets its mark escaped. White space before the mark may cross blank lines, which ends at the
    // same mark as matching from its own line.
    let mut out = String::with_capacity(escaped.len());
    for (line, end) in split_lines(&escaped) {
        let space = line.len() - line.trim_start_matches(js::is_space).len();
        let rest = &line[space..];
        let run = |accept: fn(char) -> bool| rest.find(|c: char| !accept(c)).unwrap_or(rest.len());
        let followed = |length: usize| rest[length..].chars().next().is_none_or(js::is_space);
        let mark = match rest.chars().next() {
            Some('#') => Some(run(|c| c == '#')).filter(|&n| followed(n)),
            Some('+' | '=' | '-') => Some(run(|c| matches!(c, '+' | '=' | '-'))).filter(|&n| followed(n)),
            Some('0'..='9') => {
                let digits = run(|c| c.is_ascii_digit());
                matches!(rest[digits..].chars().next(), Some('.' | ')')).then_some(digits + 1).filter(|&n| followed(n))
            }
            _ => None,
        };
        out.push_str(&line[..space]);
        match mark {
            Some(length) if rest.starts_with(|c: char| c.is_ascii_digit()) => {
                out.push_str(&rest[..length - 1]);
                out.push('\\');
                out.push_str(&rest[length - 1..]);
            }
            Some(_) => {
                out.push('\\');
                out.push_str(rest);
            }
            None => out.push_str(rest),
        }
        out.push_str(end);
    }
    out
}

/// `text.replace(/\s*\n\s*/g, ' ')`: each run of white space with a line break in it becomes a space.
fn join_lines(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut run = String::new();
    let flush = |out: &mut String, run: &mut String| {
        if run.contains('\n') {
            out.push(' ');
        } else {
            out.push_str(run);
        }
        run.clear();
    };
    for c in text.chars() {
        if js::is_space(c) {
            run.push(c);
        } else {
            flush(&mut out, &mut run);
            out.push(c);
        }
    }
    flush(&mut out, &mut run);
    out
}

fn cell(text: &str) -> String {
    let cell = join_lines(&escape_markdown(text));
    if cell.is_empty() { " ".to_owned() } else { cell }
}

fn table_markdown(table: &TableData) -> String {
    let mut lines = vec![
        format!("| {} |", table.head.iter().map(|text| cell(text)).collect::<Vec<_>>().join(" | ")),
        format!("| {} |", table.numeric.iter().map(|&numeric| if numeric { "---:" } else { ":---" }).collect::<Vec<_>>().join(" | ")),
    ];
    lines.extend(table.rows.iter().map(|row| format!("| {} |", row.iter().map(|text| cell(text)).collect::<Vec<_>>().join(" | "))));
    lines.join("\n")
}

/// A fence longer than any run of backticks in the code.
fn fence(code: &str) -> String {
    let mut longest = 0;
    let mut run = 0;
    for c in code.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    "`".repeat(3.max(longest + 1))
}

/// Graphs as data URIs, as links to their files in the ZIP, or as their labels alone (for an AI app reading the results).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MarkdownImages {
    Inline,
    Files,
    Labels,
}

/// Where a graph's SVG file sits in the ZIP download.
pub fn graph_path(name: &str) -> String {
    format!("graphs/{name}.svg")
}

fn block_markdown(block: &Block, images: MarkdownImages) -> String {
    match block {
        Block::Title { text } => format!("# {}", escape_markdown(text)),
        Block::Heading { text, level } => format!("{} {}", "#".repeat(usize::from(*level)), escape_markdown(text)),
        Block::Meta { text } => format!("*{}*", escape_markdown(text)),
        Block::Paragraph { text } => escape_markdown(text).replace('\n', "  \n"),
        Block::Table { table, note } => {
            let note = match note {
                Some(note) if !note.is_empty() => format!("*{}*", escape_markdown(note)),
                _ => String::new(),
            };
            [table_markdown(table), note].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join("\n\n")
        }
        Block::Drawing { drawing, name, .. } => {
            let alt = escape_markdown(&drawing.label);
            match images {
                MarkdownImages::Labels => format!("*[{alt}]*"),
                MarkdownImages::Inline => {
                    format!("![{alt}](data:image/svg+xml;base64,{})", base64(drawing_to_svg(drawing, &PRINT_PALETTE).as_bytes()))
                }
                MarkdownImages::Files => format!("![{alt}]({})", graph_path(name)),
            }
        }
        Block::Code { text, .. } => {
            let marks = fence(text);
            format!("{marks}python\n{}\n{marks}", text.trim_end_matches('\n'))
        }
        Block::Link { lead, text, url } => format!("{} [{}](<{url}>)", escape_markdown(lead), escape_markdown(text)),
    }
}

/// The whole report as one Markdown document.
pub fn report_markdown(doc: &ReportDoc, images: MarkdownImages) -> String {
    format!("{}\n", doc.blocks.iter().map(|block| block_markdown(block, images)).collect::<Vec<_>>().join("\n\n"))
}
