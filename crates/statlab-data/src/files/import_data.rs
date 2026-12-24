//! Putting a file's rows into the worksheet: v1's `src/files/importData.ts`.

use serde::Deserialize;

use crate::js;
use crate::parse::{ParsedCell, parse_input};
use crate::regional::{DateOrder, Decimal, Regional};
use crate::worksheet::{EditResult, Worksheet, empty_worksheet, paste_block, used_column_count, write_block};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImportMode {
    /// Replace the worksheet.
    Replace,
    /// Add the new columns after the last used one.
    Append,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportOptions {
    /// The first row holds column names.
    pub header: bool,
    pub decimal: Decimal,
    pub date_order: DateOrder,
    pub mode: ImportMode,
    /// Columns (0 = the file's first) to keep as text, such as Excel cells stored as text.
    #[serde(default)]
    pub text_columns: Vec<usize>,
}

fn is_blank_row(row: &[String]) -> bool {
    row.iter().all(|cell| js::trim(cell).is_empty())
}

/// The rows before the blank ones at the end of the file.
fn data_end(rows: &[Vec<String>]) -> usize {
    let mut end = rows.len();
    while end > 0 && is_blank_row(&rows[end - 1]) {
        end -= 1;
    }
    end
}

/// The words other programs write for a missing value: NA (R), N/A, #N/A (Excel), NaN, NULL (SQL)
/// and a lone dash.
fn is_missing_marker(cell: &str) -> bool {
    let s = js::trim(cell);
    s == "-" || ["NA", "N/A", "#N/A", "NAN", "NULL"].iter().any(|marker| s.eq_ignore_ascii_case(marker))
}

/// The rows with each missing-value marker emptied in a column whose other cells are all numbers,
/// or all dates, so the column stays numeric (M4 review: one NA made a column text). A column with
/// other text keeps its markers as they are. The first row is left alone when it holds names.
fn blank_missing_markers(rows: &[Vec<String>], header: bool, regional: Regional, text_columns: &[usize]) -> Option<Vec<Vec<String>>> {
    let skip = usize::from(header);
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    let columns: Vec<usize> = (0..width)
        .filter(|&c| !text_columns.contains(&c))
        .filter(|&c| {
            let cells = rows.iter().skip(skip).filter_map(|row| row.get(c));
            let mut kind = None;
            let mut markers = false;
            for cell in cells {
                if is_missing_marker(cell) {
                    markers = true;
                    continue;
                }
                let this = match parse_input(cell, regional) {
                    ParsedCell::Missing => continue,
                    ParsedCell::Number(_) => 0,
                    ParsedCell::Date(_) => 1,
                    ParsedCell::Text(_) => return false,
                };
                if kind.is_some_and(|k| k != this) {
                    return false;
                }
                kind = Some(this);
            }
            markers && kind.is_some()
        })
        .collect();
    if columns.is_empty() {
        return None;
    }
    let mut out = rows.to_vec();
    for row in out.iter_mut().skip(skip) {
        for &c in &columns {
            if row.get(c).is_some_and(|cell| is_missing_marker(cell)) {
                row[c].clear();
            }
        }
    }
    Some(out)
}

/// Put a file's rows into the worksheet. Blank rows at the end of the file are ignored, and in a
/// column of numbers or dates the usual markers of a missing value (NA, N/A, #N/A, NaN, NULL, -)
/// are missing values.
pub fn import_rows(worksheet: &Worksheet, rows: &[Vec<String>], options: &ImportOptions) -> EditResult {
    let regional = Regional { decimal: options.decimal, date_order: options.date_order };
    let blanked = blank_missing_markers(&rows[..data_end(rows)], options.header, regional, &options.text_columns);
    let rows = blanked.as_deref().unwrap_or(rows);
    let block = &rows[..data_end(rows)];
    let replace = options.mode == ImportMode::Replace;
    let base = if replace { empty_worksheet() } else { worksheet.clone() };
    let left = if replace { 0 } else { used_column_count(worksheet) };
    if block.is_empty() {
        return EditResult { worksheet: base, conversions: Vec::new(), error: None };
    }
    if options.header {
        return paste_block(&base, -1, left, block, regional, None, &options.text_columns);
    }
    write_block(&base, 0, left, block, regional, &options.text_columns)
}

/// Whether the first row looks like column names: some text, and no numbers or dates.
pub fn suggest_header(rows: &[Vec<String>], regional: Regional) -> bool {
    match rows.first() {
        Some(first) if !is_blank_row(first) => {
            first.iter().all(|cell| js::trim(cell).is_empty() || matches!(parse_input(cell, regional), ParsedCell::Text(_)))
        }
        _ => false,
    }
}

/// How many data rows and columns a file holds, for summaries. Blank rows at the end are not
/// counted.
pub fn count_data(rows: &[Vec<String>], header: bool) -> (usize, usize) {
    let end = data_end(rows);
    (end.saturating_sub(usize::from(header)), rows[..end].iter().map(Vec::len).max().unwrap_or(0))
}
