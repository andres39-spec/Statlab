//! Guessing a text file's layout and conventions, and decoding its bytes: v1's
//! `src/files/detect.ts`.

use serde::Serialize;

use crate::delimited::parse_delimited;
use crate::js;
use crate::parse::{ParsedCell, decimal_hint, parse_input, parse_number};
use crate::regional::{DateOrder, Decimal, Regional};

const DELIMITERS: [u8; 4] = *b",;\t|";
/// Enough text to judge a file's layout without parsing all of it, in UTF-16 code units.
const SAMPLE_CHARS: usize = 64 * 1024;
/// Enough rows to judge number and date conventions.
pub const SAMPLE_ROWS: usize = 5000;

/// The most frequent value; the first to reach the highest count when several share it.
fn mode(values: &[usize]) -> usize {
    // Rows take few widths, so a short list of (width, count) does what v1's Map does.
    let mut counts: Vec<(usize, usize)> = Vec::new();
    let (mut best, mut best_count) = (0, 0);
    for &value in values {
        let count = match counts.iter_mut().find(|(width, _)| *width == value) {
            Some((_, count)) => {
                *count += 1;
                *count
            }
            None => {
                counts.push((value, 1));
                1
            }
        };
        if count > best_count {
            (best, best_count) = (value, count);
        }
    }
    best
}

/// `text.slice(0, SAMPLE_CHARS)` and whether that cut the text short. A surrogate pair cut in
/// half ends the sample with U+FFFD, in its last line, which is set aside as cut off.
fn sample(text: &str) -> (std::borrow::Cow<'_, str>, bool) {
    let mut units = 0;
    for (index, c) in text.char_indices() {
        let next = units + c.len_utf16();
        if next > SAMPLE_CHARS {
            if units == SAMPLE_CHARS {
                return (text[..index].into(), true);
            }
            return (format!("{}\u{FFFD}", &text[..index]).into(), true);
        }
        units = next;
    }
    (text.into(), false)
}

fn typed(cell: &str, regional: Regional) -> bool {
    !matches!(parse_input(cell, regional), ParsedCell::Text(_))
}

/// Guess the delimiter. The best candidate splits every line into the same number of cells (two
/// or more), produces cells that read as numbers or dates, and does not leave stray quotes behind.
///
/// One column, with no delimiter at all, is a candidate too: otherwise a single column of decimal
/// commas (10,02) from Spanish-language Excel would be split in two. When both readings fit
/// equally well, `decimal` (the user's locale) decides. For one column, the result is a delimiter
/// that does not occur in the text.
pub fn detect_delimiter(text: &str, decimal: Decimal) -> u8 {
    let (sample, truncated) = sample(text);
    let mut best = b',';
    let mut best_score = 0.0;
    for delimiter in DELIMITERS {
        // Unpadded, so a line the delimiter does not split stays one cell wide.
        let mut rows = parse_delimited(&sample, delimiter, false);
        if truncated {
            rows.pop(); // The last line may be cut off.
        }
        rows.retain(|row| row.iter().any(|cell| !js::trim(cell).is_empty()));
        if rows.is_empty() {
            continue;
        }
        let widths: Vec<usize> = rows.iter().map(Vec::len).collect();
        let width = mode(&widths);
        if width < 2 {
            continue;
        }
        let consistency = widths.iter().filter(|&&w| w == width).count() as f64 / rows.len() as f64;
        let cells: Vec<&str> = rows.iter().flatten().map(|cell| js::trim(cell)).filter(|cell| !cell.is_empty()).collect();
        let regional = Regional { decimal: if delimiter == b';' { Decimal::Comma } else { Decimal::Point }, date_order: DateOrder::Dmy };
        let typed_share = cells.iter().filter(|cell| typed(cell, regional)).count() as f64 / cells.len() as f64;
        let stray_quotes = cells.iter().filter(|cell| cell.contains('"')).count() as f64 / cells.len() as f64;
        let score = consistency + 0.5 * typed_share - 0.5 * stray_quotes;
        if score > best_score {
            (best, best_score) = (delimiter, score);
        }
    }

    let mut lines: Vec<&str> = split_lines(&sample);
    if truncated {
        lines.pop();
    }
    let lines: Vec<&str> = lines.into_iter().map(js::trim).filter(|line| !line.is_empty()).collect();
    if lines.is_empty() {
        return best;
    }
    let regional = Regional { decimal, date_order: DateOrder::Dmy };
    let typed_share = lines.iter().filter(|line| typed(line, regional)).count() as f64 / lines.len() as f64;
    // A header holding a comma (a,b) points to a comma-separated file, not one column.
    let header_has_comma = !typed(lines[0], regional) && lines[0].contains(',');
    let one_column = 1.0 + 0.5 * typed_share - if header_has_comma { 0.25 } else { 0.0 };
    #[allow(clippy::float_cmp)] // The same sums in the same order, as in v1.
    let one_column_wins = one_column > best_score || (one_column == best_score && typed_share > 0.0 && decimal == Decimal::Comma);
    if !one_column_wins {
        return best;
    }
    b";\t|,".iter().copied().find(|&candidate| !sample.as_bytes().contains(&candidate)).unwrap_or(best)
}

/// `text.split(/\r\n|\n|\r/)`.
fn split_lines(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let (mut lines, mut start, mut i) = (Vec::new(), 0, 0);
    while i < bytes.len() {
        if bytes[i] == b'\r' || bytes[i] == b'\n' {
            lines.push(&text[start..i]);
            i += if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') { 2 } else { 1 };
            start = i;
        } else {
            i += 1;
        }
    }
    lines.push(&text[start..]);
    lines
}

/// The decimal separator most numbers can only be read with; `fallback` when none settles it.
pub fn detect_decimal(rows: &[Vec<String>], fallback: Decimal) -> Decimal {
    let (mut point, mut comma) = (0, 0);
    for row in rows.iter().take(SAMPLE_ROWS) {
        for cell in row {
            match decimal_hint(cell) {
                Some(Decimal::Point) => point += 1,
                Some(Decimal::Comma) => comma += 1,
                None => {}
            }
        }
    }
    if point > comma {
        Decimal::Point
    } else if comma > point {
        Decimal::Comma
    } else {
        fallback
    }
}

/// v1's `SLASH_DATE`, `/^\s*(\d{1,2})[/.-](\d{1,2})[/.-](\d{2}|\d{4})(?:\s|$)/`: the first two
/// numbers of a date such as 25/12/2026.
fn slash_date(cell: &str) -> Option<(u32, u32)> {
    let rest = cell.trim_start_matches(js::is_space).as_bytes();
    let digits = |from: usize| rest[from..].iter().take_while(|b| b.is_ascii_digit()).count();
    let number = |from: usize, count: usize| rest[from..from + count].iter().fold(0, |n, b| n * 10 + u32::from(b - b'0'));
    let separator = |at: usize| matches!(rest.get(at), Some(b'/' | b'.' | b'-'));
    let a = digits(0);
    if !(1..=2).contains(&a) || !separator(a) {
        return None;
    }
    let b = digits(a + 1);
    if !(1..=2).contains(&b) || !separator(a + 1 + b) {
        return None;
    }
    let year_at = a + b + 2;
    let year = digits(year_at);
    let after = &cell[cell.len() - rest.len() + year_at + year..];
    let ends = after.chars().next().is_none_or(js::is_space);
    if !(year == 2 || year == 4) || !ends {
        return None;
    }
    Some((number(0, a), number(a + 1, b)))
}

/// Day-first or month-first, from dates whose day is above 12; `fallback` when none settles it.
pub fn detect_date_order(rows: &[Vec<String>], fallback: DateOrder) -> DateOrder {
    let (mut day_first, mut month_first) = (0, 0);
    for row in rows.iter().take(SAMPLE_ROWS) {
        for cell in row {
            let Some((a, b)) = slash_date(cell) else { continue };
            if a > 12 && b <= 12 {
                day_first += 1;
            } else if b > 12 && a <= 12 {
                month_first += 1;
            }
        }
    }
    if day_first > month_first {
        DateOrder::Dmy
    } else if month_first > day_first {
        DateOrder::Mdy
    } else {
        fallback
    }
}

/// Number and date conventions for a block of text cells, starting from the user's locale.
pub fn detect_regional(rows: &[Vec<String>], regional: Regional) -> Regional {
    Regional { decimal: detect_decimal(rows, regional.decimal), date_order: detect_date_order(rows, regional.date_order) }
}

/// The decimal separator a delimited file's own delimiter leaves: commas between fields leave the
/// point for decimals, and semicolons are the delimiter where the comma is the decimal separator.
/// None for tabs and bars, or when no row has more than one field (a one-column file's delimiter
/// is only a placeholder).
pub fn delimiter_decimal(rows: &[Vec<String>], delimiter: u8) -> Option<Decimal> {
    if !rows.iter().take(SAMPLE_ROWS).any(|row| row.len() > 1) {
        return None;
    }
    match delimiter {
        b',' => Some(Decimal::Point),
        b';' => Some(Decimal::Comma),
        _ => None,
    }
}

/// [`detect_regional`] for a delimited text file: when no number settles the decimal separator
/// (25.012 and 1,234 read either way), the delimiter decides before the computer's language does.
pub fn detect_text_regional(rows: &[Vec<String>], regional: Regional, delimiter: u8) -> Regional {
    let decimal = delimiter_decimal(rows, delimiter).unwrap_or(regional.decimal);
    detect_regional(rows, Regional { decimal, ..regional })
}

/// Whether the decimal separator is a guess: no number settles it, and some number reads
/// differently with a point than with a comma (1,234 is 1234 or 1.234). The import dialog, the
/// command line and `statlab mcp` say so, since every such number would be off a thousandfold.
pub fn decimal_unsettled(rows: &[Vec<String>]) -> bool {
    let mut ambiguous = false;
    for row in rows.iter().take(SAMPLE_ROWS) {
        for cell in row {
            if decimal_hint(cell).is_some() {
                return false;
            }
            ambiguous = ambiguous
                || parse_number(cell, Decimal::Point).zip(parse_number(cell, Decimal::Comma)).is_some_and(|(point, comma)| point != comma);
        }
    }
    ambiguous
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum TextEncoding {
    #[serde(rename = "utf-8")]
    Utf8,
    #[serde(rename = "utf-16le")]
    Utf16Le,
    #[serde(rename = "utf-16be")]
    Utf16Be,
    #[serde(rename = "windows-1252")]
    Windows1252,
}

/// The characters of bytes 0x80 to 0x9F in Windows-1252, as the WHATWG Encoding Standard (and so
/// every browser's TextDecoder) maps them; the five bytes Windows leaves unassigned map to the C1
/// control of the same number.
const WINDOWS_1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}', '\u{02C6}', '\u{2030}', '\u{0160}',
    '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}', '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}',
    '\u{2013}', '\u{2014}', '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
];

/// UTF-16 as TextDecoder reads it: a broken pair, or an odd byte at the end, becomes U+FFFD. A
/// lead surrogate still waiting for its pair when the bytes end in an odd one is one error with
/// it, as the WHATWG decoder counts them, so one U+FFFD.
fn decode_utf16(bytes: &[u8], little_endian: bool) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| if little_endian { u16::from_le_bytes([pair[0], pair[1]]) } else { u16::from_be_bytes([pair[0], pair[1]]) })
        .collect();
    let mut text: String = char::decode_utf16(units.iter().copied()).map(|c| c.unwrap_or('\u{FFFD}')).collect();
    let waiting_lead = units.last().is_some_and(|unit| (0xD800..0xDC00).contains(unit));
    if bytes.len() % 2 == 1 && !waiting_lead {
        text.push('\u{FFFD}');
    }
    text
}

/// Decode a text file. UTF-16 is recognized by its byte-order mark (Excel's "Unicode Text");
/// otherwise UTF-8 if the bytes are valid UTF-8, else Windows-1252, which Excel uses for plain
/// "CSV" on Windows. Byte-order marks are dropped.
pub fn decode_text(bytes: &[u8]) -> (String, TextEncoding) {
    if let [0xFF, 0xFE, rest @ ..] = bytes {
        return (decode_utf16(rest, true), TextEncoding::Utf16Le);
    }
    if let [0xFE, 0xFF, rest @ ..] = bytes {
        return (decode_utf16(rest, false), TextEncoding::Utf16Be);
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        return (text.strip_prefix('\u{FEFF}').unwrap_or(text).to_string(), TextEncoding::Utf8);
    }
    let text =
        bytes.iter().map(|&b| if (0x80..0xA0).contains(&b) { WINDOWS_1252_HIGH[usize::from(b - 0x80)] } else { char::from(b) }).collect();
    (text, TextEncoding::Windows1252)
}
