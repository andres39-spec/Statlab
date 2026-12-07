//! The worksheet model (v1's `worksheet.ts`): typed columns addressed by position, and the edits
//! that write, paste, clear and rename. Worksheets are never changed in place: each edit gives a
//! new one, so each is one undo step.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::format::format_value;
use crate::js;
use crate::parse::{ParsedCell, infer_type, parse_input};
use crate::regional::Regional;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ColumnType {
    #[default]
    Numeric,
    Text,
    Date,
}

/// A number (numeric column), a UTC timestamp (date column) or a string (text column).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Number(f64),
    Text(String),
}

/// A cell: a value, or missing.
pub type CellValue = Option<Value>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Column {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: ColumnType,
    /// The column's rows. Missing values inside it are part of it, at its end too, so they count
    /// as missing (N*); cells past the end are outside the column and show blank.
    pub values: Vec<CellValue>,
}

/// Columns are addressed by position (C1 is index 0).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Worksheet {
    pub columns: Vec<Column>,
}

/// Inclusive cell range. Row -1 is the column-name row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Range {
    pub top: i64,
    pub left: usize,
    pub bottom: i64,
    pub right: usize,
}

/// A column whose type changed because of an edit, so the interface can say so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conversion {
    pub column: usize,
    pub from: ColumnType,
    pub to: ColumnType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EditError {
    #[serde(rename = "duplicate-name")]
    DuplicateName,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EditResult {
    pub worksheet: Worksheet,
    pub conversions: Vec<Conversion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<EditError>,
}

pub fn empty_worksheet() -> Worksheet {
    Worksheet::default()
}

pub fn row_count(worksheet: &Worksheet) -> usize {
    worksheet.columns.iter().map(|column| column.values.len()).max().unwrap_or(0)
}

pub fn cell_at(worksheet: &Worksheet, row: usize, column: usize) -> CellValue {
    worksheet.columns.get(column).and_then(|c| c.values.get(row).cloned().flatten())
}

pub fn has_data(column: &Column) -> bool {
    column.values.iter().any(Option::is_some)
}

/// Columns up to the last one that has rows (even if all missing) or a name.
pub fn used_column_count(worksheet: &Worksheet) -> usize {
    let mut count = worksheet.columns.len();
    while count > 0 && worksheet.columns[count - 1].values.is_empty() && worksheet.columns[count - 1].name.is_empty() {
        count -= 1;
    }
    count
}

fn unchanged(worksheet: Worksheet) -> EditResult {
    EditResult { worksheet, conversions: vec![], error: None }
}

/// Drop missing values from the end of `values` while `drop(row)` allows it.
fn trim_end(values: &mut Vec<CellValue>, drop: impl Fn(usize) -> bool) {
    let mut end = values.len();
    while end > 0 && values[end - 1].is_none() && drop(end - 1) {
        end -= 1;
    }
    values.truncate(end);
}

/// The worksheet's columns, padded with empty ones up to `count`.
fn columns_up_to(worksheet: &Worksheet, count: usize) -> Vec<Column> {
    let mut columns = worksheet.columns.clone();
    while columns.len() < count {
        columns.push(Column::default());
    }
    columns
}

fn fits(cells: &[ParsedCell], kind: ColumnType) -> bool {
    cells.iter().all(|cell| match cell {
        ParsedCell::Missing => true,
        ParsedCell::Number(_) => kind == ColumnType::Numeric,
        ParsedCell::Date(_) => kind == ColumnType::Date,
        ParsedCell::Text(_) => false,
    })
}

fn cell_value(text: &str, parsed: &ParsedCell, kind: ColumnType) -> CellValue {
    match kind {
        ColumnType::Text => {
            // In text columns only a blank is missing; * is text.
            let trimmed = js::trim(text);
            (!trimmed.is_empty()).then(|| Value::Text(trimmed.to_owned()))
        }
        ColumnType::Numeric => match parsed {
            ParsedCell::Number(x) => Some(Value::Number(*x)),
            _ => None,
        },
        ColumnType::Date => match parsed {
            ParsedCell::Date(x) => Some(Value::Number(*x)),
            _ => None,
        },
    }
}

/// Write a block of typed or pasted text with its top-left cell at (top, left). An empty column
/// takes its type from what is written. Text written into a numeric or date column turns it into
/// a text column (reported in `conversions`); numbers written into a text column are kept as
/// text. `text_columns` are block columns (0 = the block's first) to keep as text, such as Excel
/// cells stored as text ('0012').
pub fn write_block(
    worksheet: &Worksheet,
    top: usize,
    left: usize,
    block: &[Vec<String>],
    regional: Regional,
    text_columns: &[usize],
) -> EditResult {
    let width = block.iter().map(Vec::len).max().unwrap_or(0);
    if block.is_empty() || width == 0 {
        return unchanged(worksheet.clone());
    }
    let mut columns = columns_up_to(worksheet, left + width);
    let mut conversions = vec![];

    for c in 0..width {
        let index = left + c;
        let column = &columns[index];
        let raw: Vec<&str> = block.iter().map(|row| row.get(c).map_or("", String::as_str)).collect();
        let parsed: Vec<ParsedCell> = raw.iter().map(|text| parse_input(text, regional)).collect();

        let mut kind = column.kind;
        let mut values = column.values.clone();
        let force_text = text_columns.contains(&c) && parsed.iter().any(|cell| *cell != ParsedCell::Missing);
        if !has_data(column) {
            kind = if force_text { crate::worksheet::ColumnType::Text } else { infer_type(&parsed).unwrap_or(column.kind) };
        } else if kind != ColumnType::Text && (force_text || !fits(&parsed, kind)) {
            conversions.push(Conversion { column: index, from: kind, to: ColumnType::Text });
            values = values.iter().map(|value| value.as_ref().map(|_| Value::Text(format_value(value, kind, regional)))).collect();
            kind = ColumnType::Text;
        }

        let length = column.values.len();
        if values.len() < top + raw.len() {
            values.resize(top + raw.len(), None);
        }
        for (r, text) in raw.iter().enumerate() {
            values[top + r] = cell_value(text, &parsed[r], kind);
        }
        // The column now ends at its old end or at the last cell written with something in it, a *
        // included. Blank cells clear: written at the end, they shorten the column; past the end,
        // they never lengthen it.
        let blank = |row: usize| if row >= top && row < top + raw.len() { js::trim(raw[row - top]).is_empty() } else { row >= length };
        trim_end(&mut values, blank);
        let name = std::mem::take(&mut columns[index].name);
        columns[index] = Column { name, kind, values };
    }
    EditResult { worksheet: Worksheet { columns }, conversions, error: None }
}

/// `name`, or `name_2`, `name_3`... if a column already uses it (`taken` holds lower-case names).
pub fn unique_name(name: &str, taken: &HashSet<String>) -> String {
    if !taken.contains(&name.to_lowercase()) {
        return name.to_owned();
    }
    (2..).map(|n| format!("{name}_{n}")).find(|candidate| !taken.contains(&candidate.to_lowercase())).unwrap_or_default()
}

/// Set the names of consecutive columns from `left`, making each unique (ignoring case).
fn write_names(worksheet: &Worksheet, left: usize, names: &[String]) -> Worksheet {
    let mut columns = columns_up_to(worksheet, left + names.len());
    let in_range = |j: usize| j >= left && j < left + names.len();
    let mut taken: HashSet<String> =
        columns.iter().enumerate().filter(|(j, c)| !in_range(*j) && !c.name.is_empty()).map(|(_, c)| c.name.to_lowercase()).collect();
    for (i, raw) in names.iter().enumerate() {
        let mut name = js::trim(raw).to_owned();
        if !name.is_empty() {
            name = unique_name(&name, &taken);
            taken.insert(name.to_lowercase());
        }
        columns[left + i].name = name;
    }
    Worksheet { columns }
}

/// A first row of text sitting above at least one column of numbers or dates.
fn looks_like_header(block: &[Vec<String>], regional: Regional) -> bool {
    if block.len() < 2 {
        return false;
    }
    let width = block.iter().map(Vec::len).max().unwrap_or(0);
    let first = &block[0];
    for c in 0..width {
        if !matches!(parse_input(first.get(c).map_or("", String::as_str), regional), ParsedCell::Text(_)) {
            return false;
        }
    }
    (0..width).any(|c| {
        let below: Vec<ParsedCell> = block[1..].iter().map(|row| parse_input(row.get(c).map_or("", String::as_str), regional)).collect();
        matches!(infer_type(&below), Some(ColumnType::Numeric | ColumnType::Date))
    })
}

/// How far a single pasted value spreads over a larger selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fill {
    pub rows: usize,
    pub cols: usize,
}

/// Paste a block at (top, left). Pasting into the name row (top = -1) takes names from the
/// block's first row. Pasting at the top of empty columns does the same when the first row looks
/// like a header. A single value pasted over a larger selection (`fill`) fills it.
pub fn paste_block(
    worksheet: &Worksheet,
    top: i64,
    left: usize,
    block: &[Vec<String>],
    regional: Regional,
    fill: Option<Fill>,
    text_columns: &[usize],
) -> EditResult {
    if block.is_empty() {
        return unchanged(worksheet.clone());
    }
    let filled;
    let mut data: &[Vec<String>] = block;
    if let Some(fill) = fill
        && top >= 0
        && block.len() == 1
        && block[0].len() == 1
        && (fill.rows > 1 || fill.cols > 1)
    {
        filled = vec![vec![block[0][0].clone(); fill.cols]; fill.rows];
        data = &filled;
    }
    let width = data.iter().map(Vec::len).max().unwrap_or(0);
    let targets_empty = || worksheet.columns.iter().skip(left).take(width).all(|column| !has_data(column));

    let mut names = None;
    let mut start = top;
    if top == -1 {
        names = data.first().cloned();
        data = data.get(1..).unwrap_or(&[]);
        start = 0;
    } else if top == 0 && targets_empty() && looks_like_header(data, regional) {
        names = Some(data[0].clone());
        data = &data[1..];
    }

    let result = write_block(worksheet, start.max(0) as usize, left, data, regional, text_columns);
    match names {
        Some(names) => EditResult { worksheet: write_names(&result.worksheet, left, &names), ..result },
        None => result,
    }
}

/// Clear a range of cells (and names, if it includes the name row). Column types stay.
pub fn clear_range(worksheet: &Worksheet, range: Range) -> Worksheet {
    let mut columns = worksheet.columns.clone();
    for (index, column) in columns.iter_mut().enumerate() {
        if index < range.left || index > range.right {
            continue;
        }
        let from = range.top.max(0);
        let to = range.bottom.min(column.values.len() as i64 - 1);
        if from <= to && column.values[from as usize..=to as usize].iter().any(Option::is_some) {
            let (from, to) = (from as usize, to as usize);
            column.values[from..=to].fill(None);
            // Cleared cells at the end leave the column; a missing value above them stays.
            trim_end(&mut column.values, |row| row >= from && row <= to);
        }
        if range.top == -1 {
            column.name.clear();
        }
    }
    Worksheet { columns }
}

/// Name one column. Names are unique, ignoring case; a clash leaves the worksheet as it was.
pub fn rename_column(worksheet: &Worksheet, index: usize, raw: &str) -> EditResult {
    let name = js::trim(raw);
    let lower = name.to_lowercase();
    let clash = !name.is_empty() && worksheet.columns.iter().enumerate().any(|(j, c)| j != index && c.name.to_lowercase() == lower);
    if clash {
        return EditResult { error: Some(EditError::DuplicateName), ..unchanged(worksheet.clone()) };
    }
    if name == worksheet.columns.get(index).map_or("", |c| c.name.as_str()) {
        return unchanged(worksheet.clone());
    }
    let mut columns = columns_up_to(worksheet, index + 1);
    columns[index].name = name.to_owned();
    unchanged(Worksheet { columns })
}
