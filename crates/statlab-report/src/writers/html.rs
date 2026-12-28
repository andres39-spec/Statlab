//! The report as one self-contained web page (v1's `src/report/html.ts`): the preview in the Report
//! dialog, the page it prints, and the HTML download. Graphs are inline SVG in fixed colors; nothing
//! loads from the network.

use super::document::{Block, ReportDoc, code};
use crate::charts::shapes::{FONT_FAMILY, PRINT_PALETTE, drawing_to_svg, escape};
use crate::i18n::strings as ui;
use crate::i18n::translate;
use crate::views::{TableData, is_long};

/// A string for CSS `content`, quoted and escaped. `<` is written `\3c ` so a title holding
/// `</style>` cannot end the style sheet and run script (M4 review).
fn css_string(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', " ").replace('<', "\\3c "))
}

/// "Page {page} of {pages}" as CSS content with page counters.
pub fn page_counter(template: &str) -> String {
    // `template.split(/(\{page\}|\{pages\})/).filter(Boolean)`: the text between the placeholders, and the placeholders.
    let mut parts: Vec<&str> = Vec::new();
    let mut rest = template;
    while let Some(at) = rest.find("{page") {
        let tail = &rest[at..];
        let length = if tail.starts_with("{page}") {
            6
        } else if tail.starts_with("{pages}") {
            7
        } else {
            parts.push(&rest[..at + 1]);
            rest = &rest[at + 1..];
            continue;
        };
        parts.push(&rest[..at]);
        parts.push(&tail[..length]);
        rest = &tail[length..];
    }
    parts.push(rest);
    // Text pieces split at a `{page` that is no placeholder are joined back, as one piece of the split.
    let mut pieces: Vec<String> = Vec::new();
    let mut text = String::new();
    for part in parts {
        if part == "{page}" || part == "{pages}" {
            if !text.is_empty() {
                pieces.push(css_string(&std::mem::take(&mut text)));
            }
            pieces.push(if part == "{page}" { "counter(page)" } else { "counter(pages)" }.to_owned());
        } else {
            text.push_str(part);
        }
    }
    if !text.is_empty() {
        pieces.push(css_string(&text));
    }
    pieces.join(" ")
}

fn table_html(table: &TableData, note: Option<&str>) -> String {
    let cell = |tag: &str, text: &str, i: usize| {
        let class = if table.is_numeric(i) {
            " class=\"num\""
        } else if is_long(text) {
            " class=\"long\""
        } else {
            ""
        };
        format!("<{tag}{class}>{}</{tag}>", escape(text))
    };
    let head: String = table.head.iter().enumerate().map(|(i, text)| cell("th", text, i)).collect();
    let rows: String = table
        .rows
        .iter()
        .map(|row| format!("<tr>{}</tr>", row.iter().enumerate().map(|(i, text)| cell("td", text, i)).collect::<String>()))
        .collect();
    let note = match note {
        Some(note) if !note.is_empty() => format!("<p class=\"meta\">{}</p>", escape(note)),
        _ => String::new(),
    };
    format!("<div class=\"table\"><table><thead><tr>{head}</tr></thead><tbody>{rows}</tbody></table></div>{note}")
}

fn block_html(block: &Block) -> String {
    match block {
        Block::Title { text } => format!("<h1>{}</h1>", escape(text)),
        Block::Heading { text, level } => format!("<h{level}>{}</h{level}>", escape(text)),
        Block::Meta { text } => format!("<p class=\"meta\">{}</p>", escape(text)),
        Block::Paragraph { text } => format!("<p>{}</p>", escape(text)),
        Block::Table { table, note, .. } => table_html(table, note.as_deref()),
        Block::Drawing { drawing, .. } => format!("<figure class=\"graph\">{}</figure>", drawing_to_svg(drawing, &PRINT_PALETTE)),
        Block::Code { text, .. } => format!("<pre><code>{}</code></pre>", escape(text)),
        Block::Link { lead, text, url } => {
            format!("<p>{} <a href=\"{}\" target=\"_blank\" rel=\"noopener\">{}</a></p>", escape(lead), escape(url), escape(text))
        }
    }
}

/// Paper sizes: Letter or A4.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Paper {
    Letter,
    A4,
}

fn style(doc: &ReportDoc, paper: Paper) -> String {
    let page = translate(&ui::reportPage, doc.lang, &[]);
    let (size, width) = match paper {
        Paper::Letter => ("letter", "8.5in"),
        Paper::A4 => ("A4", "210mm"),
    };
    format!(
        r#"
@page {{
  size: {size};
  margin: 0.75in 0.7in 0.8in;
  @bottom-left {{ content: {footer}; font: 8pt {FONT_FAMILY}; color: #57606b; }}
  @bottom-right {{ content: {counter}; font: 8pt {FONT_FAMILY}; color: #57606b; }}
}}
:root {{ color-scheme: light; }}
* {{ box-sizing: border-box; }}
html {{ background: #e9ecef; }}
body {{
  margin: 0 auto;
  padding: 0.75in 0.7in;
  max-width: {width};
  min-height: 100vh;
  background: #fff;
  color: #1b1f24;
  font: 10.5pt/1.45 {FONT_FAMILY};
  overflow-wrap: break-word;
}}
h1 {{ font-size: 20pt; line-height: 1.2; margin: 0 0 0.5em; }}
h2 {{ font-size: 14pt; margin: 1.6em 0 0.3em; break-after: avoid; }}
h3 {{ font-size: 11.5pt; margin: 1.1em 0 0.25em; break-after: avoid; }}
p {{ margin: 0 0 0.6em; white-space: pre-line; }}
.meta {{ color: #57606b; font-size: 8.5pt; }}
a {{ color: #1f4fbf; }}
.table {{ overflow-x: auto; margin: 0.5em 0 0.8em; }}
table {{ border-collapse: collapse; font-size: 9pt; font-variant-numeric: tabular-nums; }}
th, td {{ padding: 3px 8px; border-bottom: 1px solid #d9dde2; text-align: left; white-space: nowrap; vertical-align: top; }}
th {{ background: #f0f2f4; font-weight: 600; border-bottom-color: #b8bec7; }}
.num {{ text-align: right; }}
.long {{ min-width: 14em; white-space: normal; }}
thead {{ display: table-header-group; }}
tr {{ break-inside: avoid; }}
.graph {{ margin: 0.6em 0 0.9em; break-inside: avoid; }}
.graph svg {{ display: block; max-width: 100%; height: auto; }}
pre {{ background: #f5f6f7; border: 1px solid #e1e4e8; border-radius: 4px; padding: 8px 10px; font-size: 8pt; line-height: 1.35; white-space: pre-wrap; overflow-wrap: anywhere; }}
.empty {{ color: #57606b; font-style: italic; }}
@media (max-width: 640px) {{ body {{ padding: 20px 16px; }} }}
@media print {{
  html {{ background: none; }}
  body {{ padding: 0; max-width: none; min-height: 0; }}
  .table {{ overflow: visible; }}
  a {{ color: inherit; }}
}}"#,
        footer = css_string(&doc.footer),
        counter = page_counter(&page),
    )
}

/// The whole report as a standalone HTML page sized for the paper.
pub fn report_html(doc: &ReportDoc, paper: Paper, empty: Option<&str>) -> String {
    let body = match empty {
        Some(empty) if !empty.is_empty() && doc.blocks.len() <= 1 => format!("<p class=\"empty\">{}</p>", escape(empty)),
        _ => doc.blocks.iter().map(block_html).collect::<Vec<_>>().join("\n"),
    };
    [
        "<!doctype html>".to_owned(),
        format!("<html lang=\"{}\">", code(doc.lang)),
        "<head>".to_owned(),
        "<meta charset=\"utf-8\">".to_owned(),
        "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">".to_owned(),
        "<meta name=\"generator\" content=\"StatLab\">".to_owned(),
        format!("<title>{}</title>", escape(&doc.title)),
        format!("<style>{}</style>", style(doc, paper)),
        "</head>".to_owned(),
        "<body>".to_owned(),
        body,
        "</body>".to_owned(),
        "</html>".to_owned(),
        String::new(),
    ]
    .join("\n")
}
