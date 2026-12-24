//! Writing cells as text (v1's `format.ts`).

use crate::js;
use crate::regional::{DateOrder, Decimal, Regional};
use crate::worksheet::{CellValue, Column, ColumnType};

fn number_text(value: f64, regional: Regional, digits: usize) -> String {
    let mut text = js::to_precision_number(value, digits);
    // The largest doubles round up past the largest double at 15 digits and would read
    // "Infinity": they keep their shortest digits instead (M4 review).
    if value.is_finite() && !js::number(&text).is_finite() {
        text = js::number_to_string(value);
    }
    if regional.decimal == Decimal::Comma { text.replacen('.', ",", 1) } else { text }
}

/// A number as it reads back exactly: its shortest digits, with the regional decimal separator.
pub fn exact_number(value: f64, regional: Regional) -> String {
    let text = js::number_to_string(value);
    if regional.decimal == Decimal::Comma { text.replacen('.', ",", 1) } else { text }
}

/// A number as entered, minus binary floating-point noise (0.1 + 0.2 shows as 0.3): 15
/// significant digits, all a double holds for certain, which editing, copying and export use.
/// A whole number keeps every digit (a 16-digit serial number such as 1234567890123456), where v1
/// rounded it to 15.
pub fn format_number(value: f64, regional: Regional) -> String {
    if value.is_finite() && value.trunc() == value {
        return exact_number(value, regional);
    }
    number_text(value, regional, 15)
}

/// Significant digits a cell shows.
const SHOWN_DIGITS: f64 = 12.0;

/// A number as a cell shows it: at most 12 significant digits, so a calculated 10.2 − 10 shows as
/// 0.2 rather than 0.199999999999999, but never fewer than the digits before the decimal point.
pub fn display_number(value: f64, regional: Regional) -> String {
    let whole = libm::log10(value.abs()).floor() + 1.0;
    let digits = js::min(15.0, js::max(SHOWN_DIGITS, whole));
    number_text(value, regional, digits as usize)
}

/// A UTC timestamp as a numeric date in the locale's order, with the time if it has one. Beyond
/// the dates JavaScript holds, every part reads NaN, as in v1.
pub fn format_date(timestamp: f64, regional: Regional) -> String {
    let parts = js::UtcDate::new(timestamp);
    let get = |f: fn(&js::UtcDate) -> f64| parts.as_ref().map_or(f64::NAN, f);
    let (y, m, day) = (js::pad(get(|d| d.year), 4), js::pad(get(|d| d.month) + 1.0, 2), js::pad(get(|d| d.day), 2));
    let date = match regional.date_order {
        DateOrder::Ymd => format!("{y}-{m}-{day}"),
        DateOrder::Dmy => format!("{day}/{m}/{y}"),
        DateOrder::Mdy => format!("{m}/{day}/{y}"),
    };
    let (h, min, s) = (get(|d| d.hours), get(|d| d.minutes), get(|d| d.seconds));
    if h == 0.0 && min == 0.0 && s == 0.0 {
        return date;
    }
    // `s ? ... : ''`: NaN and 0 leave the seconds out.
    let seconds = if s != 0.0 && !s.is_nan() { format!(":{}", js::pad(s, 2)) } else { String::new() };
    format!("{date} {}:{}{seconds}", js::pad(h, 2), js::pad(min, 2))
}

/// A cell's value as text, in full. Missing numbers and dates show as *, missing text as blank.
pub fn format_value(value: &CellValue, kind: ColumnType, regional: Regional) -> String {
    match value {
        None => if kind == ColumnType::Text { "" } else { "*" }.to_owned(),
        Some(crate::worksheet::Value::Text(text)) => text.clone(),
        Some(crate::worksheet::Value::Number(x)) => {
            if kind == ColumnType::Date {
                format_date(*x, regional)
            } else {
                format_number(*x, regional)
            }
        }
    }
}

/// How a cell shows in the worksheet: as `format_value`, with numbers shortened by
/// `display_number`.
pub fn display_value(value: &CellValue, kind: ColumnType, regional: Regional) -> String {
    match value {
        Some(crate::worksheet::Value::Number(x)) if kind == ColumnType::Numeric => display_number(*x, regional),
        _ => format_value(value, kind, regional),
    }
}

/// Column label: C1, C2... with -T for text and -D for date columns that hold data.
pub fn column_label(index: usize, column: Option<&Column>) -> String {
    let base = format!("C{}", index + 1);
    match column {
        Some(column) if column.values.iter().any(Option::is_some) => match column.kind {
            ColumnType::Text => format!("{base}-T"),
            ColumnType::Date => format!("{base}-D"),
            ColumnType::Numeric => base,
        },
        _ => base,
    }
}
