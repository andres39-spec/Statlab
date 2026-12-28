//! Reading what someone typed or pasted into a cell (v1's `parse.ts`): missing, a number in
//! either decimal convention, a date, or text. v1's regular expressions are written out as
//! matchers here, each giving what the expression matches.

use crate::js;
use crate::regional::{DateOrder, Decimal, Regional};
use crate::worksheet::ColumnType;

/// A cell as read.
#[derive(Clone, Debug, PartialEq)]
pub enum ParsedCell {
    Missing,
    Number(f64),
    Date(f64),
    Text(String),
}

/// v1's `POINT_DECIMAL` (a decimal point, optional comma thousands: 1234.5, 1,234.5, .5, 2.5e3)
/// when `point` is `.`, and `COMMA_DECIMAL` (1234,5, 1.234,5, ,5) when it is `,`.
fn decimal_number(s: &str, point: u8, thousands: u8) -> bool {
    let b = s.as_bytes();
    let mut i = usize::from(matches!(b.first(), Some(b'+' | b'-')));
    let run = |i: &mut usize| {
        let start = *i;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
        *i - start
    };
    if b.get(i) == Some(&point) {
        // \.\d+
        i += 1;
        if run(&mut i) == 0 {
            return false;
        }
    } else {
        let lead = run(&mut i);
        if lead == 0 {
            return false;
        }
        if b.get(i) == Some(&thousands) {
            // \d{1,3}(?:,\d{3})+ needs at most 3 digits first, and then groups of exactly 3.
            // A grouped number does not start with 0 (0,123 and 0.500 are decimals in either
            // convention's reading, not thousands), where v1 took them as either.
            if lead > 3 || b[i - lead] == b'0' {
                return false;
            }
            while b.get(i) == Some(&thousands) {
                i += 1;
                if run(&mut i) != 3 {
                    return false;
                }
            }
        }
        if b.get(i) == Some(&point) {
            i += 1;
            run(&mut i);
        }
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        if run(&mut i) == 0 {
            return false;
        }
    }
    i == b.len()
}

fn minus_signs(text: &str) -> String {
    js::trim(text).replace('\u{2212}', "-")
}

/// The decimal separator a number can only be read with ('1,5' → ','), or none if either works
/// or it is not a number.
pub fn decimal_hint(text: &str) -> Option<Decimal> {
    let s = minus_signs(text);
    let point = decimal_number(&s, b'.', b',');
    let comma = decimal_number(&s, b',', b'.');
    if point == comma {
        None
    } else if point {
        Some(Decimal::Point)
    } else {
        Some(Decimal::Comma)
    }
}

/// Read a number written with either decimal convention. When the text fits both (1,234 or
/// 1.234), `preferred` decides; when it fits only one (1,5 or 1,234.5), that one wins. None for
/// anything that is not a finite number.
pub fn parse_number(text: &str, preferred: Decimal) -> Option<f64> {
    let s = minus_signs(text);
    let point = decimal_number(&s, b'.', b',');
    let comma = decimal_number(&s, b',', b'.');
    if !point && !comma {
        return None;
    }
    let use_comma = comma && (!point || preferred == Decimal::Comma);
    let value = if use_comma { js::number(&s.replace('.', "").replacen(',', ".", 1)) } else { js::number(&s.replace(',', "")) };
    value.is_finite().then_some(value)
}

/// The next run of ASCII digits from `*i`, if it has `min` to `max` of them and no more.
fn digits(s: &[u8], i: &mut usize, min: usize, max: usize) -> Option<u32> {
    let start = *i;
    while *i < s.len() && s[*i].is_ascii_digit() {
        *i += 1;
    }
    let count = *i - start;
    if count < min || count > max {
        return None;
    }
    std::str::from_utf8(&s[start..*i]).ok()?.parse().ok()
}

/// Digit text of a date part, as the regular expression captured it.
struct Part {
    value: f64,
    len: usize,
}

fn part(s: &[u8], i: &mut usize, min: usize, max: usize) -> Option<Part> {
    let start = *i;
    let value = digits(s, i, min, max)?;
    Some(Part { value: f64::from(value), len: *i - start })
}

/// `(\d{1,2}):(\d{2})(?::(\d{2}))?` and the end, after the date's separator.
fn time(s: &[u8], i: &mut usize) -> Option<Clock> {
    let h = part(s, i, 1, 2)?.value;
    if s.get(*i) != Some(&b':') {
        return None;
    }
    *i += 1;
    let min = part(s, i, 2, 2)?.value;
    let mut sec = 0.0;
    if s.get(*i) == Some(&b':') {
        *i += 1;
        sec = part(s, i, 2, 2)?.value;
    }
    (*i == s.len()).then_some((h, min, sec))
}

/// v1's `ISO_DATE`: 2026-12-02, with an optional time after a space or T.
fn iso_date(s: &str) -> Option<[f64; 6]> {
    let b = s.as_bytes();
    let mut i = 0;
    let y = part(b, &mut i, 4, 4)?.value;
    if b.get(i) != Some(&b'-') {
        return None;
    }
    i += 1;
    let m = part(b, &mut i, 1, 2)?.value;
    if b.get(i) != Some(&b'-') {
        return None;
    }
    i += 1;
    let d = part(b, &mut i, 1, 2)?.value;
    if i == b.len() {
        return Some([y, m, d, 0.0, 0.0, 0.0]);
    }
    if !matches!(b[i], b' ' | b'T') {
        return None;
    }
    i += 1;
    let (h, min, sec) = time(b, &mut i)?;
    Some([y, m, d, h, min, sec])
}

/// Hours, minutes and seconds.
type Clock = (f64, f64, f64);

/// v1's `SEPARATED_DATE`: three parts with the same /, . or - between them, then an optional time
/// after white space. The parts as captured, and the time.
fn separated_date(s: &str) -> Option<(Part, Part, Part, Clock)> {
    let b = s.as_bytes();
    let mut i = 0;
    let a = part(b, &mut i, 1, 4)?;
    let separator = *b.get(i)?;
    if !matches!(separator, b'/' | b'.' | b'-') {
        return None;
    }
    i += 1;
    let m = part(b, &mut i, 1, 2)?;
    if b.get(i) != Some(&separator) {
        return None;
    }
    i += 1;
    let c = part(b, &mut i, 1, 4)?;
    if i == b.len() {
        return Some((a, m, c, (0.0, 0.0, 0.0)));
    }
    // \s+ (JavaScript's white space), then the time.
    let rest = &s[i..];
    let after = rest.trim_start_matches(js::is_space);
    if after.len() == rest.len() {
        return None;
    }
    let mut j = 0;
    let clock = time(after.as_bytes(), &mut j)?;
    Some((a, m, c, clock))
}

fn utc_timestamp(y: f64, m: f64, d: f64, h: f64, min: f64, s: f64) -> Option<f64> {
    if !(1.0..=12.0).contains(&m) || h > 23.0 || min > 59.0 || s > 59.0 {
        return None;
    }
    let leap = (y % 4.0 == 0.0 && y % 100.0 != 0.0) || y % 400.0 == 0.0;
    let max_day = match m as u32 {
        2 => {
            if leap {
                29.0
            } else {
                28.0
            }
        }
        4 | 6 | 9 | 11 => 30.0,
        _ => 31.0,
    };
    if d < 1.0 || d > max_day {
        return None;
    }
    // setUTCFullYear keeps years below 100 literal, unlike Date.UTC.
    Some(js::days_from_civil(y as i64, m as i64, d as i64) as f64 * js::DAY_MS + h * 3_600_000.0 + min * 60_000.0 + s * 1000.0)
}

fn full_year(part: &Part) -> f64 {
    match part.len {
        2 => {
            if part.value < 70.0 {
                2000.0 + part.value
            } else {
                1900.0 + part.value
            }
        }
        4 => part.value,
        _ => f64::NAN,
    }
}

/// Read a date, with an optional time, as a UTC timestamp. Worksheet dates have no time zone:
/// storing them as UTC keeps them stable across daylight-saving changes. Accepts ISO (2026-12-02
/// 14:30) everywhere, and d/m/y or m/d/y by `order`, with /, . or - between parts and two- or
/// four-digit years.
pub fn parse_date(text: &str, order: DateOrder) -> Option<f64> {
    let s = js::trim(text);
    if let Some([y, m, d, h, min, sec]) = iso_date(s) {
        return utc_timestamp(y, m, d, h, min, sec);
    }
    let (a, b, c, (h, min, sec)) = separated_date(s)?;
    let (y, m, d);
    if a.len == 4 {
        if c.len > 2 {
            return None;
        }
        (y, m, d) = (a.value, b.value, c.value);
    } else {
        if a.len > 2 {
            return None;
        }
        y = full_year(&c);
        (m, d) = if order == DateOrder::Mdy { (a.value, b.value) } else { (b.value, a.value) };
    }
    if y.is_nan() {
        return None;
    }
    utc_timestamp(y, m, d, h, min, sec)
}

/// Read what someone typed or pasted into a cell: missing, a number, a date, or text.
pub fn parse_input(text: &str, regional: Regional) -> ParsedCell {
    let s = js::trim(text);
    if s.is_empty() || s == "*" {
        return ParsedCell::Missing;
    }
    if let Some(number) = parse_number(s, regional.decimal) {
        return ParsedCell::Number(number);
    }
    if let Some(date) = parse_date(s, regional.date_order) {
        return ParsedCell::Date(date);
    }
    ParsedCell::Text(s.to_owned())
}

/// The column type that holds every cell: numeric, date, or text for anything mixed. None if
/// all are missing.
pub fn infer_type<'a>(cells: impl IntoIterator<Item = &'a ParsedCell>) -> Option<ColumnType> {
    let mut kind = None;
    for cell in cells {
        let cell_type = match cell {
            ParsedCell::Missing => continue,
            ParsedCell::Number(_) => ColumnType::Numeric,
            ParsedCell::Date(_) => ColumnType::Date,
            ParsedCell::Text(_) => return Some(ColumnType::Text),
        };
        if kind.is_some_and(|k| k != cell_type) {
            return Some(ColumnType::Text);
        }
        kind = Some(cell_type);
    }
    kind
}
