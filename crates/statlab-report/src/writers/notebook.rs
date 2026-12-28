//! Results' Python as a Jupyter notebook (.ipynb, nbformat 4.5), from v1's `src/report/notebook.ts`:
//! a Markdown cell naming each result, its script exactly as Show code shows it, and a cell that
//! shows `result`, the values StatLab reads from the script. Opens in Jupyter, VS Code, Google Colab
//! and other notebook tools. The text is `JSON.stringify(file, null, 1)`, byte for byte.

use serde::Deserialize;
use statlab_data::files::xlsx::parse_iso_date;
use statlab_data::json::{Js, ordered, write_string};

use super::intl::{DateStyle, format_date};
use crate::i18n::{Lang, Localized};

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct NotebookResult {
    pub title: String,
    /// Who ran it, if they gave a name.
    #[serde(default)]
    pub author: Option<String>,
    /// When it ran (or last ran again), as an ISO date and time.
    pub when: String,
    pub code: String,
}

const MADE_WITH: Localized = Localized {
    en: "Made with StatLab (https://statlab.cc). Each result’s first cell is the Python behind it, with its data written in; the next shows `result`, the values StatLab reads from it. The cells run with Python 3, NumPy and SciPy.",
    es: "Hecho con StatLab (https://statlab.cc). La primera celda de cada resultado es el código de Python detrás de él, con sus datos incluidos; la siguiente muestra `result`, los valores que StatLab lee de él. Las celdas corren con Python 3, NumPy y SciPy.",
};
const BY: Localized = Localized { en: "by {name}", es: "por {name}" };
const UNTITLED: Localized = Localized { en: "StatLab results", es: "Resultados de StatLab" };

/// Text as a notebook stores it: lines, each but the last ending in a newline.
fn lines(text: &str) -> Js {
    let all: Vec<&str> = text.split('\n').collect();
    let count = all.len();
    Js::Array(
        all.into_iter()
            .enumerate()
            .map(|(i, line)| if i < count - 1 { format!("{line}\n") } else { line.to_owned() })
            .enumerate()
            .filter(|(i, line)| !line.is_empty() || *i < count - 1)
            .map(|(_, line)| Js::String(line))
            .collect(),
    )
}

fn object(fields: Vec<(&str, Js)>) -> Js {
    Js::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

fn text(value: &str) -> Js {
    Js::String(value.to_owned())
}

/// `JSON.stringify(value, null, 1)`.
fn pretty(out: &mut String, value: &Js, depth: usize) {
    let indent = |out: &mut String, depth: usize| {
        out.push('\n');
        out.push_str(&" ".repeat(depth));
    };
    match value {
        Js::Array(items) if !items.is_empty() => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                indent(out, depth + 1);
                pretty(out, item, depth + 1);
            }
            indent(out, depth);
            out.push(']');
        }
        Js::Object(entries) if !entries.is_empty() => {
            out.push('{');
            for (i, (key, item)) in ordered(entries).into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                indent(out, depth + 1);
                write_string(out, key);
                out.push_str(": ");
                pretty(out, item, depth + 1);
            }
            indent(out, depth);
            out.push('}');
        }
        _ => out.push_str(&statlab_data::json::stringify(value)),
    }
}

/// The notebook, as the text of an .ipynb file. With one result, its title heads the notebook.
/// Times are written in the local time `offset` minutes east of UTC.
pub fn notebook(results: &[NotebookResult], lang: Lang, title: Option<&str>, offset: f64) -> String {
    let mut cells: Vec<Js> = Vec::new();
    let markdown = |cells: &mut Vec<Js>, source: &str| {
        let id = format!("cell-{}", cells.len() + 1);
        cells.push(object(vec![
            ("cell_type", text("markdown")),
            ("id", Js::String(id)),
            ("metadata", Js::Object(Vec::new())),
            ("source", lines(source)),
        ]));
    };
    let code = |cells: &mut Vec<Js>, source: &str| {
        let id = format!("cell-{}", cells.len() + 1);
        cells.push(object(vec![
            ("cell_type", text("code")),
            ("id", Js::String(id)),
            ("metadata", Js::Object(Vec::new())),
            ("execution_count", Js::Null),
            ("outputs", Js::Array(Vec::new())),
            ("source", lines(source)),
        ]));
    };
    let date = |iso: &str| {
        let value = parse_iso_date(iso);
        if value.is_nan() { String::new() } else { format_date(value, offset, lang, DateStyle::LongShort) }
    };
    let meta = |result: &NotebookResult| {
        let by = match result.author.as_deref() {
            Some(name) if !name.is_empty() => BY.get(lang).replacen("{name}", name, 1),
            _ => String::new(),
        };
        [by, date(&result.when)].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ")
    };

    let single = results.len() == 1;
    let heading = match title {
        Some(title) if !title.is_empty() => title.to_owned(),
        _ if single => results[0].title.clone(),
        _ => UNTITLED.get(lang).to_owned(),
    };
    let first = if single { meta(&results[0]) } else { String::new() };
    let lead = if first.is_empty() { String::new() } else { format!("{first}\n\n") };
    markdown(&mut cells, &format!("# {heading}\n\n{lead}{}", MADE_WITH.get(lang)));
    for result in results {
        if !single {
            let meta = meta(result);
            markdown(&mut cells, &format!("## {}{}", result.title, if meta.is_empty() { String::new() } else { format!("\n\n{meta}") }));
        }
        code(&mut cells, &result.code);
        code(&mut cells, "result");
    }
    let file = object(vec![
        ("cells", Js::Array(cells)),
        (
            "metadata",
            object(vec![
                ("kernelspec", object(vec![("name", text("python3")), ("display_name", text("Python 3")), ("language", text("python"))])),
                (
                    "language_info",
                    object(vec![("name", text("python")), ("file_extension", text(".py")), ("mimetype", text("text/x-python"))]),
                ),
            ]),
        ),
        ("nbformat", Js::Number(4.0)),
        ("nbformat_minor", Js::Number(5.0)),
    ]);
    let mut out = String::new();
    pretty(&mut out, &file, 0);
    out.push('\n');
    out
}

/// "histogram.py" → "histogram.ipynb".
pub fn notebook_name(file_name: &str) -> String {
    let cut = file_name.len().saturating_sub(3);
    let base = match file_name.get(cut..) {
        Some(end) if end.eq_ignore_ascii_case(".py") => &file_name[..cut],
        _ => file_name,
    };
    format!("{base}.ipynb")
}
