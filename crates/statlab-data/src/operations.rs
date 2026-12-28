//! The Data and Calc menu operations (v1's `operations.ts`). Every function returns a new
//! worksheet and leaves the one it was given unchanged, so each operation is one undo step.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use crate::format::{column_label, exact_number, format_value};
use crate::js;
use crate::parse::{parse_date, parse_number};
use crate::regional::Regional;
use crate::worksheet::{CellValue, Column, ColumnType, Value, Worksheet, row_count, unique_name, write_block};

/// Excel's day number for 1970-01-01 (its dates count days from 1899-12-30).
const EXCEL_EPOCH_OFFSET: f64 = 25569.0;

/// A column's values at `rows`, in that order. Rows past the column's end are not part of it: at
/// the end of the result they are left out, elsewhere they become missing values. Missing values
/// that were in the column stay, at the end too.
fn pick(values: &[CellValue], rows: &[usize]) -> Vec<CellValue> {
    let mut end = rows.len();
    while end > 0 && rows[end - 1] >= values.len() {
        end -= 1;
    }
    rows[..end].iter().map(|&row| values.get(row).cloned().flatten()).collect()
}

fn with_columns(worksheet: &Worksheet, count: usize) -> Vec<Column> {
    let mut columns = worksheet.columns.clone();
    while columns.len() < count {
        columns.push(Column::default());
    }
    columns
}

/// Put a column at `index`, creating empty columns before it if needed. A name already used by
/// another column gets a number added (Width_2).
pub fn store_column(worksheet: &Worksheet, index: usize, column: Column) -> Worksheet {
    let mut columns = with_columns(worksheet, index + 1);
    let taken: HashSet<String> =
        columns.iter().enumerate().filter(|(j, c)| *j != index && !c.name.is_empty()).map(|(_, c)| c.name.to_lowercase()).collect();
    let name = if column.name.is_empty() { String::new() } else { unique_name(&column.name, &taken) };
    columns[index] = Column { name, ..column };
    Worksheet { columns }
}

// ---- Sort ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortKey {
    pub column: usize,
    pub descending: bool,
}

/// A natural order of text by code points, where no locale's collator is at hand: runs of digits
/// compare by their value, so Line 2 comes before Line 10.
pub fn natural_code_points(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let take = |it: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut run = String::new();
                    while let Some(c) = it.peek().copied().filter(char::is_ascii_digit) {
                        run.push(c);
                        it.next();
                    }
                    run
                };
                let (p, q) = (take(&mut x), take(&mut y));
                let (p, q) = (p.trim_start_matches('0'), q.trim_start_matches('0'));
                let order = p.len().cmp(&q.len()).then_with(|| p.cmp(q));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(c), Some(d)) => {
                if c != d {
                    return c.cmp(&d);
                }
                x.next();
                y.next();
            }
        }
    }
}

/// Text of a cell for sorting, as JavaScript's `String(x)`.
fn sort_text(value: &Value) -> String {
    match value {
        Value::Text(s) => s.clone(),
        Value::Number(x) => js::number_to_string(*x),
    }
}

/// Reorder the rows of `columns` by the key columns. Stable; missing values go last in either
/// direction; text sorts naturally (Line 2 before Line 10) by `natural`, which v1 takes from the
/// browser's `Intl.Collator` with `numeric: true`. A value that is not a number (only an Invalid
/// Date's part can be) sorts after every number, where v1's order is the sort's own.
pub fn sort_rows(worksheet: &Worksheet, columns: &[usize], keys: &[SortKey], natural: &dyn Fn(&str, &str) -> Ordering) -> Worksheet {
    let length = |i: usize| worksheet.columns.get(i).map_or(0, |c| c.values.len());
    let rows = columns.iter().copied().chain(keys.iter().map(|k| k.column)).map(length).max().unwrap_or(0);
    let cell = |column: usize, row: usize| worksheet.columns.get(column).and_then(|c| c.values.get(row)).and_then(Option::as_ref);
    let mut order: Vec<usize> = (0..rows).collect();
    order.sort_by(|&a, &b| {
        for key in keys {
            let c = match (cell(key.column, a), cell(key.column, b)) {
                (None, None) => continue,
                (None, Some(_)) => return Ordering::Greater,
                (Some(_), None) => return Ordering::Less,
                (Some(Value::Number(x)), Some(Value::Number(y))) => match (x.is_nan(), y.is_nan()) {
                    (false, false) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
                    (nx, ny) => nx.cmp(&ny),
                },
                (Some(x), Some(y)) => natural(&sort_text(x), &sort_text(y)),
            };
            if c != Ordering::Equal {
                return if key.descending { c.reverse() } else { c };
            }
        }
        a.cmp(&b)
    });
    let mut result = worksheet.columns.clone();
    let mut seen = HashSet::new();
    for &index in columns {
        if !seen.insert(index) {
            continue;
        }
        if let Some(column) = worksheet.columns.get(index) {
            result[index] = Column { values: pick(&column.values, &order), ..column.clone() };
        }
    }
    Worksheet { columns: result }
}

// ---- Rows ---------------------------------------------------------------------------

/// Keep only the rows `keep` accepts (0-based), across every column.
pub fn filter_rows(worksheet: &Worksheet, keep: impl Fn(usize) -> bool) -> Worksheet {
    let kept: Vec<usize> = (0..row_count(worksheet)).filter(|&row| keep(row)).collect();
    Worksheet { columns: worksheet.columns.iter().map(|column| Column { values: pick(&column.values, &kept), ..column.clone() }).collect() }
}

/// Delete rows first..last (0-based, inclusive).
pub fn delete_rows(worksheet: &Worksheet, first: usize, last: usize) -> Worksheet {
    filter_rows(worksheet, |row| row < first || row > last)
}

/// Insert `count` empty rows before row `at` (0-based).
pub fn insert_rows(worksheet: &Worksheet, at: usize, count: usize) -> Worksheet {
    let columns = worksheet
        .columns
        .iter()
        .map(|column| {
            if column.values.len() <= at {
                return column.clone();
            }
            let mut values = column.values.clone();
            values.splice(at..at, std::iter::repeat_n(None, count));
            Column { values, ..column.clone() }
        })
        .collect();
    Worksheet { columns }
}

/// Row numbers typed by a person, 1-based: "1:5, 8, 10:12" (commas, semicolons or spaces between
/// parts). Sorted 0-based rows, or none if it cannot be read. Numbers past 2^53 cannot be counted
/// one by one, so they are not read (v1 looped forever on them until R5).
pub fn parse_row_list(text: &str) -> Option<Vec<u64>> {
    let parts: Vec<&str> = text.split(|c: char| c == ',' || c == ';' || js::is_space(c)).filter(|part| !part.is_empty()).collect();
    if parts.is_empty() {
        return None;
    }
    const SAFE: f64 = 9_007_199_254_740_991.0;
    let mut rows = std::collections::BTreeSet::new();
    for part in parts {
        let (first, second) = part.split_once(':').unwrap_or((part, part));
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if !digits(first) || !digits(second) {
            return None;
        }
        let (a, b) = (js::number(first), js::number(second));
        if a < 1.0 || b < 1.0 || a > SAFE || b > SAFE || (b - a).abs() > 1_000_000.0 {
            return None;
        }
        let (low, high) = (a.min(b) as u64, a.max(b) as u64);
        rows.extend((low..=high).map(|row| row - 1));
    }
    Some(rows.into_iter().collect())
}

// ---- Columns ------------------------------------------------------------------------

pub fn insert_columns(worksheet: &Worksheet, at: usize, count: usize) -> Worksheet {
    let mut columns = with_columns(worksheet, at);
    columns.splice(at..at, std::iter::repeat_n(Column::default(), count));
    Worksheet { columns }
}

pub fn delete_columns(worksheet: &Worksheet, first: usize, last: usize) -> Worksheet {
    Worksheet {
        columns: worksheet
            .columns
            .iter()
            .enumerate()
            .filter(|(index, _)| *index < first || *index > last)
            .map(|(_, c)| c.clone())
            .collect(),
    }
}

// ---- Stack and unstack ---------------------------------------------------------------

/// A column's name, or its label (C3) if it has none.
fn name_of(worksheet: &Worksheet, index: usize) -> String {
    match worksheet.columns.get(index) {
        Some(column) if !column.name.is_empty() => column.name.clone(),
        _ => column_label(index, None),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StackOptions {
    pub target: usize,
    pub subscripts: Option<usize>,
    pub names: [String; 2],
}

/// Stack columns into one, top to bottom, at `target`; optionally a `subscripts` column records
/// which column each value came from. Mixed types stack as text.
pub fn stack_columns(worksheet: &Worksheet, sources: &[usize], options: &StackOptions, regional: Regional) -> Worksheet {
    let empty = Column::default();
    let columns: Vec<&Column> = sources.iter().map(|&i| worksheet.columns.get(i).unwrap_or(&empty)).collect();
    let mut types = vec![];
    for column in &columns {
        if column.values.iter().any(Option::is_some) && !types.contains(&column.kind) {
            types.push(column.kind);
        }
    }
    let kind = match types.len() {
        0 => ColumnType::Numeric,
        1 => types[0],
        _ => ColumnType::Text,
    };
    let mut stacked = vec![];
    let mut subscripts = vec![];
    for (k, column) in columns.iter().enumerate() {
        for value in &column.values {
            let as_text = kind == ColumnType::Text && value.is_some() && column.kind != ColumnType::Text;
            stacked.push(if as_text { Some(Value::Text(format_value(value, column.kind, regional))) } else { value.clone() });
            subscripts.push(Some(Value::Text(name_of(worksheet, sources[k]))));
        }
    }
    let mut result = store_column(worksheet, options.target, Column { name: options.names[0].clone(), kind, values: stacked });
    if let Some(index) = options.subscripts {
        result = store_column(&result, index, Column { name: options.names[1].clone(), kind: ColumnType::Text, values: subscripts });
    }
    result
}

/// Split one column into a column per subscript value, in order of first appearance, from `at`
/// onward. Rows whose subscript is missing are left out.
pub fn unstack_column(worksheet: &Worksheet, values_index: usize, by_index: usize, at: usize, regional: Regional) -> Worksheet {
    let empty = Column::default();
    let source = worksheet.columns.get(values_index).unwrap_or(&empty);
    let by = worksheet.columns.get(by_index).unwrap_or(&empty);
    let mut groups: Vec<(String, Vec<CellValue>)> = vec![];
    // Each group's place by its label, and the columns stored in one copy of the worksheet: a
    // search and a copy per group took 30 s for 1,000 groups (M4 review).
    let mut place: HashMap<String, usize> = HashMap::new();
    for row in 0..source.values.len().max(by.values.len()) {
        let key = by.values.get(row).cloned().flatten();
        if key.is_none() {
            continue;
        }
        let label = format_value(&key, by.kind, regional);
        let value = source.values.get(row).cloned().flatten();
        match place.get(&label) {
            Some(&at) => groups[at].1.push(value),
            None => {
                place.insert(label.clone(), groups.len());
                groups.push((label, vec![value]));
            }
        }
    }
    let mut columns = with_columns(worksheet, at + groups.len());
    let mut taken: HashMap<String, usize> = HashMap::new();
    for column in &columns {
        if !column.name.is_empty() {
            *taken.entry(column.name.to_lowercase()).or_default() += 1;
        }
    }
    for (offset, (label, values)) in groups.into_iter().enumerate() {
        let index = at + offset;
        // As `store_column`: the name made unique among the other columns' names.
        let old = columns[index].name.to_lowercase();
        if let Some(count) = taken.get_mut(&old).filter(|_| !old.is_empty()) {
            *count -= 1;
        }
        let others: HashSet<String> = taken.iter().filter(|(_, count)| **count > 0).map(|(name, _)| name.clone()).collect();
        let name = unique_name(&format!("{}_{label}", name_of(worksheet, values_index)), &others);
        *taken.entry(name.to_lowercase()).or_default() += 1;
        columns[index] = Column { name, kind: source.kind, values };
    }
    Worksheet { columns }
}

// ---- Recode ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecodeRule {
    /// A value, a range "low:high" (numbers and dates), or * for missing.
    pub from: String,
    pub to: String,
}

/// `^(.+?):(.+)$`: the first colon with something before and after it, none of it a line
/// terminator.
fn range_parts(text: &str) -> Option<(&str, &str)> {
    if text.chars().any(js::is_line_terminator) {
        return None;
    }
    let (i, _) = text.char_indices().find(|&(i, c)| c == ':' && i > 0 && i + 1 < text.len())?;
    Some((&text[..i], &text[i + 1..]))
}

enum Matcher {
    Missing,
    Text(String),
    Between(f64, f64),
    Never,
}

/// Replace values by rules into column `target` (which may be the column itself). Values no rule
/// matches are kept. The result is typed from what it holds, as if typed in: all numbers make a
/// numeric column, any text makes a text column.
pub fn recode_column(worksheet: &Worksheet, index: usize, rules: &[RecodeRule], target: usize, regional: Regional) -> Worksheet {
    let empty = Column::default();
    let column = worksheet.columns.get(index).unwrap_or(&empty);
    let read = |text: &str| {
        if column.kind == ColumnType::Date { parse_date(text, regional.date_order) } else { parse_number(text, regional.decimal) }
    };
    let matchers: Vec<Matcher> = rules
        .iter()
        .map(|rule| {
            let from = js::trim(&rule.from);
            if from == "*" {
                return Matcher::Missing;
            }
            if column.kind == ColumnType::Text {
                return Matcher::Text(from.to_owned());
            }
            let (low, high) = match range_parts(from) {
                Some((low, high)) => (read(low), read(high)),
                None => (read(from), read(from)),
            };
            match (low, high) {
                (Some(low), Some(high)) => Matcher::Between(js::min(low, high), js::max(low, high)),
                _ => Matcher::Never,
            }
        })
        .collect();
    let matches = |matcher: &Matcher, value: &CellValue| match (matcher, value) {
        (Matcher::Missing, value) => value.is_none(),
        (Matcher::Text(from), Some(Value::Text(text))) => text == from,
        (Matcher::Between(low, high), Some(Value::Number(x))) => x >= low && x <= high,
        _ => false,
    };
    let texts: Vec<Vec<String>> = column
        .values
        .iter()
        .map(|value| match matchers.iter().position(|m| matches(m, value)) {
            Some(rule) => vec![rules[rule].to.clone()],
            // A number no rule matches keeps every digit, where v1 passed it through 15.
            None => vec![match value {
                None => String::new(),
                Some(Value::Number(x)) if column.kind == ColumnType::Numeric => exact_number(*x, regional),
                _ => format_value(value, column.kind, regional),
            }],
        })
        .collect();
    let name = if target == index { column.name.clone() } else { String::new() };
    let cleared = store_column(worksheet, target, Column { name, kind: ColumnType::Numeric, values: vec![] });
    write_block(&cleared, 0, target, &texts, regional, &[]).worksheet
}

// ---- Change data type ------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Changed {
    pub worksheet: Worksheet,
    pub failed: usize,
}

/// Convert a column to another type. Text becomes numbers or dates where it reads as one (the
/// rest become missing and are counted in `failed`). Dates and numbers convert through Excel's
/// day numbers, so 46358.5 is 2 Dec 2026, 12:00.
pub fn change_column_type(worksheet: &Worksheet, index: usize, to: ColumnType, regional: Regional) -> Changed {
    let empty = Column::default();
    let column = worksheet.columns.get(index).unwrap_or(&empty);
    if column.kind == to {
        return Changed { worksheet: worksheet.clone(), failed: 0 };
    }
    let mut failed = 0;
    let values = column
        .values
        .iter()
        .map(|value| match value {
            None => None,
            Some(_) if to == ColumnType::Text => Some(Value::Text(format_value(value, column.kind, regional))),
            Some(Value::Number(x)) => Some(Value::Number(if to == ColumnType::Numeric {
                x / js::DAY_MS + EXCEL_EPOCH_OFFSET
            } else {
                js::round((x - EXCEL_EPOCH_OFFSET) * js::DAY_MS)
            })),
            Some(Value::Text(text)) => {
                let read =
                    if to == ColumnType::Numeric { parse_number(text, regional.decimal) } else { parse_date(text, regional.date_order) };
                if read.is_none() {
                    failed += 1;
                }
                read.map(Value::Number)
            }
        })
        .collect();
    let worksheet = store_column(worksheet, index, Column { name: column.name.clone(), kind: to, values });
    Changed { worksheet, failed }
}

// ---- Dates ----------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatePart {
    Year,
    Quarter,
    Month,
    Day,
    Weekday,
    Week,
    Hour,
    Minute,
    Second,
    Date,
}

/// ISO 8601 week number: weeks start on Monday, and week 1 holds the year's first Thursday. As in
/// v1, `Date.UTC` reads the years 0 to 99 as 1900 to 1999.
fn iso_week(date: &js::UtcDate) -> f64 {
    let Some(start) = js::date_utc(date.year, date.month, date.day) else {
        return f64::NAN;
    };
    let day = start / js::DAY_MS;
    let weekday = (day + 4.0).rem_euclid(7.0);
    let thursday = day + 3.0 - (weekday + 6.0) % 7.0;
    let Some(thursday) = js::time_clip(thursday * js::DAY_MS) else {
        return f64::NAN;
    };
    let year = js::UtcDate::new(thursday).map_or(f64::NAN, |d| d.year);
    let Some(year_start) = js::date_utc(year, 0.0, 1.0) else {
        return f64::NAN;
    };
    ((thursday - year_start) / js::DAY_MS / 7.0).floor() + 1.0
}

fn part_of(date: &js::UtcDate, part: DatePart) -> f64 {
    match part {
        DatePart::Year => date.year,
        DatePart::Quarter => (date.month / 3.0).floor() + 1.0,
        DatePart::Month => date.month + 1.0,
        DatePart::Day => date.day,
        DatePart::Weekday => (date.weekday + 6.0) % 7.0 + 1.0,
        DatePart::Week => iso_week(date),
        DatePart::Hour => date.hours,
        DatePart::Minute => date.minutes,
        DatePart::Second => date.seconds,
        DatePart::Date => f64::NAN,
    }
}

/// Take one part of a date column into column `target`: numbers, or the date without its time.
/// Past the dates JavaScript holds, a part is NaN, as in v1.
pub fn extract_date_part(worksheet: &Worksheet, index: usize, part: DatePart, target: usize) -> Worksheet {
    let empty = Column::default();
    let column = worksheet.columns.get(index).unwrap_or(&empty);
    let values = column
        .values
        .iter()
        .map(|value| match value {
            Some(Value::Number(x)) => Some(Value::Number(if part == DatePart::Date {
                (x / js::DAY_MS).floor() * js::DAY_MS
            } else {
                js::UtcDate::new(*x).map_or(f64::NAN, |date| part_of(&date, part))
            })),
            _ => None,
        })
        .collect();
    let kind = if part == DatePart::Date { ColumnType::Date } else { ColumnType::Numeric };
    store_column(worksheet, target, Column { name: String::new(), kind, values })
}

// ---- Patterned data -------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pattern {
    pub first: f64,
    pub last: f64,
    pub step: f64,
    /// How many times each value repeats in a row.
    pub each_times: f64,
    /// How many times the whole list repeats.
    pub list_times: f64,
}

const MAX_PATTERN: f64 = 1_000_000.0;

/// The decimal places `String(x)` stands for: the digits after its point, and for exponent
/// notation those less the exponent (1e-7 has 7, 2.5e-10 has 11), where v1 counted none.
fn decimals(x: f64) -> usize {
    let text = js::number_to_string(x);
    let (mantissa, exponent) = text.split_once('e').map_or((text.as_str(), 0), |(m, e)| (m, e.parse::<i64>().unwrap_or(0)));
    let fraction = mantissa.split_once('.').map_or(0, |(_, fraction)| fraction.len());
    usize::try_from((fraction as i64 - exponent).max(0)).unwrap_or(0)
}

/// A sequence like 1 1 2 2 3 3 1 1 2 2 3 3, or none if the pattern is invalid or too long.
pub fn patterned_values(pattern: Pattern) -> Option<Vec<f64>> {
    let Pattern { first, last, step, each_times, list_times } = pattern;
    let valid = [first, last, step].iter().all(|x| x.is_finite()) && step != 0.0 && (last - first) * step >= 0.0;
    let integer = |x: f64| x.is_finite() && x.trunc() == x;
    if !valid || !integer(each_times) || !integer(list_times) || each_times < 1.0 || list_times < 1.0 {
        return None;
    }
    let count = ((last - first).abs() / step.abs() + 1e-9).floor() + 1.0;
    if count * each_times * list_times > MAX_PATTERN {
        return None;
    }
    // first + k·step, rounded to the step's decimals so 0.1 steps do not drift (0.30000000000000004).
    // At most 100 places, all `toFixed` allows, so steps of 1e-20 keep theirs.
    let places = decimals(first).max(decimals(step)).min(100);
    let list = (0..count as usize).map(|k| js::number(&js::to_fixed(first + k as f64 * step, places)));
    let repeated: Vec<f64> = list.flat_map(|value| std::iter::repeat_n(value, each_times as usize)).collect();
    Some((0..list_times as usize).flat_map(|_| repeated.iter().copied()).collect())
}
