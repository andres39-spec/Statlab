//! Excel workbooks: v1's `src/files/xlsx.ts`, with what it takes from read-excel-file 9.3
//! (reading, as v1 calls it: every sheet, strings not trimmed) and write-excel-file 4.1 (writing
//! the one sheet v1 writes) translated beside it. The reader follows read-excel-file module by
//! module: the leading bytes, the archive, `parseFilePaths`, `parseSpreadsheetInfo`,
//! `parseSharedStrings`, `parseStyles`, `parseSheet`, `parseCell`, `isDateFormatStyle` and
//! `isDateFormat`, and `parseExcelTimestamp`. The writer gives, file for file, the XML
//! write-excel-file gives for v1's sheet. Two differences: an ISO 8601 date cell (`t="d"`, which
//! Excel writes only in its Strict format) is read in ECMAScript's date format, where V8 also
//! guesses at others, and a time without an offset in it is UTC, where V8 takes local time; and a
//! UTF-16 unit that is half of a pair and alone is U+FFFD (see `xml`).

use super::xml::{self, Event, unescape_xlsx};
use super::zip::{unzip, zip};
use crate::format::{column_label, format_date};
use crate::js;
use crate::regional::{DateOrder, Decimal, Regional};
use crate::worksheet::{ColumnType, Value, Worksheet, row_count, used_column_count};
use serde::Serialize;

/// Formats of the text `read_workbook` gives: decimal points and ISO dates, whatever the user's
/// locale. Import workbook rows with these.
pub const XLSX_FORMATS: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Ymd };

/// One sheet of a workbook, every cell as text in `XLSX_FORMATS`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkbookSheet {
    pub name: String,
    pub rows: Vec<Vec<String>>,
    /// Columns holding numbers stored as text in Excel ('0012'), which should stay text.
    pub text_columns: Vec<usize>,
}

/// A cell's value as read-excel-file gives it.
#[derive(Debug, Clone, PartialEq)]
enum Cell {
    Number(f64),
    Text(String),
    Boolean(bool),
    /// A `Date`, by its time (NaN when it is not a valid date).
    Date(f64),
}

/// A sheet's cells, row by row; None where a cell is empty.
type Rows = Vec<Vec<Option<Cell>>>;

fn not_found(path: &str) -> String {
    format!("\"{path}\" file not found inside the `.xlsx` file")
}

/// `validateLeadingBytes`: a ZIP archive starts "PK"; a legacy .xls file is refused by name.
fn validate_leading_bytes(bytes: &[u8]) -> Result<(), String> {
    const XLS: [u8; 4] = [0xD0, 0xCF, 0x11, 0xE0];
    if bytes.is_empty() {
        return Err("No data".to_owned());
    }
    if bytes.starts_with(b"PK") {
        return Ok(());
    }
    if bytes.starts_with(&XLS) {
        return Err("You passed a legacy `.xls` file. Only `.xlsx` files are supported".to_owned());
    }
    Err("Doesn't look like an `.xlsx` file".to_owned())
}

/// The relationships of `xl/workbook.xml`: where its sheets, shared strings and styles are.
#[derive(Default)]
struct FilePaths {
    /// By relationship id, in the order first met.
    sheets: Vec<(String, String)>,
    shared_strings: Option<String>,
    styles: Option<String>,
}

fn attribute<'a>(attributes: &'a [(String, String)], name: &str) -> Option<&'a str> {
    attributes.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
}

/// `parseFilePaths`.
fn parse_file_paths(content: &str) -> Result<FilePaths, String> {
    const TRANSITIONAL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
    const STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships/";
    let mut paths = FilePaths::default();
    xml::parse(content, &mut |event| {
        if let Event::Open("Relationship", attributes) = event {
            let kind = attribute(attributes, "Type").unwrap_or_default();
            let kind = kind.strip_prefix(TRANSITIONAL).or_else(|| kind.strip_prefix(STRICT));
            if let Some(kind @ ("styles" | "sharedStrings" | "worksheet")) = kind {
                let target = attribute(attributes, "Target").ok_or("Cannot read properties of undefined (reading '0')")?;
                let path = match target.strip_prefix('/') {
                    Some(rest) => rest.to_owned(),
                    None => format!("xl/{target}"),
                };
                match kind {
                    "styles" => paths.styles = Some(path),
                    "sharedStrings" => paths.shared_strings = Some(path),
                    _ => {
                        let id = attribute(attributes, "Id").unwrap_or("undefined").to_owned();
                        match paths.sheets.iter_mut().find(|(i, _)| *i == id) {
                            Some(slot) => slot.1 = path,
                            None => paths.sheets.push((id, path)),
                        }
                    }
                }
            }
        }
        Ok(())
    })?;
    Ok(paths)
}

struct SheetInfo {
    name: String,
    relation_id: Option<String>,
}

/// `parseSpreadsheetInfo`: whether dates count from 1904, and the sheets in order.
fn parse_spreadsheet_info(content: &str) -> Result<(bool, Vec<SheetInfo>), String> {
    let mut epoch1904: Option<bool> = None;
    let mut sheets = Vec::new();
    xml::parse(content, &mut |event| {
        match event {
            Event::Open("workbookPr", attributes) if epoch1904.is_none() => {
                epoch1904 = Some(attribute(attributes, "date1904") == Some("1"));
            }
            Event::Open("sheet", attributes) => {
                if let Some(name) = attribute(attributes, "name").filter(|name| !name.is_empty()) {
                    sheets.push(SheetInfo { name: unescape_xlsx(name), relation_id: attribute(attributes, "id").map(str::to_owned) });
                }
            }
            _ => {}
        }
        Ok(())
    })?;
    Ok((epoch1904.unwrap_or(false), sheets))
}

/// `parseSharedStrings`: rich text runs joined, phonetic runs left out.
fn parse_shared_strings(content: &str) -> Result<Vec<String>, String> {
    let mut strings = Vec::new();
    // si open; t, r and rPh open; the string so far.
    let mut si: Option<(bool, bool, bool, String)> = None;
    xml::parse(content, &mut |event| {
        match event {
            Event::Open("si", _) => si = Some((false, false, false, String::new())),
            Event::Close("si") => {
                if let Some((_, _, _, string)) = si.take() {
                    strings.push(unescape_xlsx(&string));
                }
            }
            Event::Open(tag, _) | Event::Close(tag) => {
                let open = matches!(event, Event::Open(..));
                if let Some((t, r, r_ph, _)) = si.as_mut() {
                    match tag {
                        "t" => *t = open,
                        "r" => *r = open,
                        "rPh" => *r_ph = open,
                        _ => {}
                    }
                }
            }
            Event::Text(text) => {
                if let Some((t, r, r_ph, string)) = si.as_mut()
                    && !*r_ph
                    && *t
                {
                    if *r {
                        string.push_str(&text);
                    } else {
                        *string = text;
                    }
                }
            }
        }
        Ok(())
    })?;
    Ok(strings)
}

/// A style's number format: its id, and its template for ids from 100.
#[derive(Clone, Debug, Default)]
struct NumberFormat {
    id: f64,
    template: Option<String>,
}

/// `parseStyles`: the number format of each cell style (`cellXfs`), merged over its base style.
fn parse_styles(content: &str) -> Result<Vec<Option<NumberFormat>>, String> {
    // Number formats by their id's text, as JavaScript keys an array.
    let mut number_formats: Vec<(String, NumberFormat)> = Vec::new();
    let mut base_styles: Vec<Option<NumberFormat>> = Vec::new();
    let mut styles: Vec<(Option<NumberFormat>, Option<f64>)> = Vec::new();
    let (mut cell_style_xfs, mut cell_xfs) = (false, false);
    let mut failure = None;
    xml::parse(content, &mut |event| {
        match event {
            Event::Open("numFmt", attributes) => {
                let id = attribute(attributes, "numFmtId").map_or(f64::NAN, js::number);
                let mut format = NumberFormat { id, template: None };
                if id >= 100.0 {
                    match attribute(attributes, "formatCode") {
                        Some(code) => format.template = Some(unescape_xlsx(code)),
                        None => {
                            failure = Some("Cannot read properties of undefined (reading 'indexOf')".to_owned());
                        }
                    }
                }
                let key = js::number_to_string(id);
                match number_formats.iter_mut().find(|(k, _)| *k == key) {
                    Some(slot) => slot.1 = format,
                    None => number_formats.push((key, format)),
                }
            }
            Event::Open("cellStyleXfs", _) => cell_style_xfs = true,
            Event::Open("cellXfs", _) => cell_xfs = true,
            Event::Close("cellStyleXfs") => cell_style_xfs = false,
            Event::Close("cellXfs") => cell_xfs = false,
            Event::Open("xf", attributes) => {
                let id = attribute(attributes, "numFmtId").filter(|id| !id.is_empty()).map(js::number);
                if cell_style_xfs {
                    base_styles.push(id.map(|id| NumberFormat { id, template: None }));
                } else if cell_xfs {
                    let format = id.map(|id| {
                        let key = js::number_to_string(id);
                        number_formats.iter().find(|(k, _)| *k == key).map_or(NumberFormat { id, template: None }, |(_, f)| f.clone())
                    });
                    let xf_id = attribute(attributes, "xfId").filter(|id| !id.is_empty()).map(js::number);
                    styles.push((format, xf_id));
                }
            }
            _ => {}
        }
        Ok(())
    })?;
    if let Some(failure) = failure {
        return Err(failure);
    }
    Ok(styles
        .into_iter()
        .map(|(format, xf_id)| match xf_id {
            // `if (style.xfId)`: 0 and NaN keep the style as it is.
            Some(x) if x != 0.0 && !x.is_nan() && format.is_none() => index_of(x, base_styles.len()).and_then(|k| base_styles[k].clone()),
            _ => format,
        })
        .collect())
}

/// The array index JavaScript reads for `x`: a whole number from 0 below `length`.
fn index_of(x: f64, length: usize) -> Option<usize> {
    (x.fract() == 0.0 && x >= 0.0 && x < length as f64).then_some(x as usize)
}

/// The built-in formats that are dates: those of every locale, then those of Chinese, Japanese
/// and Korean locales, then Thai ones.
const BUILT_IN_DATE_FORMAT_IDS: &[u8] = &[
    14, 15, 16, 17, 18, 19, 20, 21, 22, 45, 46, 47, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 50, 51, 52, 53, 54, 55, 56, 57, 58, 71, 72, 73,
    74, 75, 76, 77, 78, 79, 80, 81,
];

/// `isDateFormatStyle`, with no default date format and the template guessed at.
fn is_date_format_style(format: &Option<NumberFormat>) -> bool {
    let Some(format) = format else { return false };
    BUILT_IN_DATE_FORMAT_IDS.iter().any(|&id| f64::from(id) == format.id)
        || format.template.as_deref().is_some_and(|t| !t.is_empty() && is_date_format_template(t))
}

const DATE_FORMAT_TEMPLATE_TOKENS: &[&str] = &[
    "s", "ss", "m", "mm", "h", "hh", "am", "pm", "a", "p", "d", "dd", "ddd", "dddd", "aaa", "aaaa", "aaaaa", "mmm", "mmmm", "mmmmm", "y",
    "yy", "yyyy", "e", "ee", "eeee",
];

fn is_date_letter(c: u8) -> bool {
    matches!(c, b's' | b'm' | b'h' | b'd')
}

/// `isDateFormatTemplate`: a template whose every part, outside quoted text and brackets, is a
/// date or time token.
pub fn is_date_format_template(template: &str) -> bool {
    let mut template = template.to_lowercase();
    if template.ends_with(";@") {
        template.truncate(template.len() - 2);
    }
    // `\.` (any character but a line terminator) becomes a space.
    let mut escaped = String::with_capacity(template.len());
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek().is_some_and(|&next| !js::is_line_terminator(next)) {
            chars.next();
            escaped.push(' ');
        } else {
            escaped.push(c);
        }
    }
    escaped.split(';').any(is_date_format_sub_template)
}

fn is_date_format_sub_template(template: &str) -> bool {
    // "…" becomes a space.
    let mut a = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('"') {
        match rest[start + 1..].find('"') {
            Some(end) => {
                a.push_str(&rest[..start]);
                a.push(' ');
                rest = &rest[start + 1 + end + 1..];
            }
            None => break,
        }
    }
    a.push_str(rest);
    // (\[?[smhd]{1,2}\]?)[.,]00?0? becomes $1: fractions of seconds and the like dropped.
    let b = a.as_bytes();
    let mut c = String::with_capacity(a.len());
    let mut i = 0;
    while i < b.len() {
        let mut k = i;
        if b[k] == b'[' {
            k += 1;
        }
        let letters = (k..b.len().min(k + 2)).take_while(|&p| is_date_letter(b[p])).count();
        if letters > 0 {
            k += letters;
            if b.get(k) == Some(&b']') {
                k += 1;
            }
            if matches!(b.get(k), Some(b'.' | b',')) && b.get(k + 1) == Some(&b'0') {
                c.push_str(&a[i..k]);
                k += 2;
                for _ in 0..2 {
                    if b.get(k) == Some(&b'0') {
                        k += 1;
                    }
                }
                i = k;
                continue;
            }
        }
        let width = a[i..].chars().next().map_or(1, char::len_utf8);
        c.push_str(&a[i..i + width]);
        i += width;
    }
    // \[([smhd]{1,2})\] becomes $1; then any other [...] goes.
    let b = c.as_bytes();
    let mut d = String::with_capacity(c.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'[' {
            let letters = (i + 1..b.len().min(i + 3)).take_while(|&p| is_date_letter(b[p])).count();
            if letters > 0 && b.get(i + 1 + letters) == Some(&b']') {
                d.push_str(&c[i + 1..i + 1 + letters]);
                i += letters + 2;
                continue;
            }
        }
        let width = c[i..].chars().next().map_or(1, char::len_utf8);
        d.push_str(&c[i..i + width]);
        i += width;
    }
    let mut e = String::with_capacity(d.len());
    let mut rest = d.as_str();
    while let Some(start) = rest.find('[') {
        match rest[start..].find(']') {
            Some(end) => {
                e.push_str(&rest[..start]);
                rest = &rest[start + end + 1..];
            }
            None => {
                e.push_str(&rest[..=start]);
                rest = &rest[start + 1..];
            }
        }
    }
    e.push_str(rest);
    let mut tokens =
        e.split(|c: char| !(c.is_ascii_lowercase() || matches!(c, '0' | '#' | '?' | '%'))).filter(|t| !t.is_empty()).peekable();
    tokens.peek().is_some() && tokens.all(|token| DATE_FORMAT_TEMPLATE_TOKENS.contains(&token))
}

/// `parseExcelTimestamp`: an Excel serial date as a time.
pub fn parse_excel_timestamp(serial: f64, epoch1904: bool) -> f64 {
    let serial = if epoch1904 { serial + (4.0 * 365.0 + 1.0 + 1.0) } else { serial };
    let days_before_unix_epoch = 1.0 + 1.0 + 70.0 * 365.0 + 17.0;
    // Rounded, not floored: a serial is a double, so a whole minute such as 14:30 lands a fraction
    // of a microsecond below its millisecond about a third of the time, and v1's floor read it
    // as 14:29:59.999.
    ((serial - days_before_unix_epoch) * 86_400_000.0).round()
}

/// `new Date(text).getTime()` for ECMAScript's date-time format (`2024-01-02`,
/// `2024-01-02T03:04:05.678Z`, `+002024-01-02T03:04+05:30`), with V8's leniency in it: a day
/// past the month's end rolls over, `t` and `z` may be lower case, the seconds may have any
/// number of decimals, and the offset may lack its colon. NaN for anything else.
pub fn parse_iso_date(text: &str) -> f64 {
    iso_date(js::trim(text)).unwrap_or(f64::NAN)
}

fn iso_date(s: &str) -> Option<f64> {
    let b = s.as_bytes();
    let mut i = 0;
    let digits = |i: &mut usize, count: usize| -> Option<i64> {
        let part = b.get(*i..*i + count)?;
        if !part.iter().all(u8::is_ascii_digit) {
            return None;
        }
        *i += count;
        std::str::from_utf8(part).ok()?.parse().ok()
    };
    let year = match b.first()? {
        sign @ (b'+' | b'-') => {
            i = 1;
            let y = digits(&mut i, 6)?;
            if *sign == b'-' {
                if y == 0 {
                    return None;
                }
                -y
            } else {
                y
            }
        }
        _ => digits(&mut i, 4)?,
    };
    let (mut month, mut day) = (1, 1);
    if b.get(i) == Some(&b'-') {
        i += 1;
        month = digits(&mut i, 2)?;
        if b.get(i) == Some(&b'-') {
            i += 1;
            day = digits(&mut i, 2)?;
        }
    }
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let mut time = 0.0;
    if matches!(b.get(i), Some(b'T' | b't')) {
        i += 1;
        let hours = digits(&mut i, 2)?;
        if b.get(i) != Some(&b':') {
            return None;
        }
        i += 1;
        let minutes = digits(&mut i, 2)?;
        let (mut seconds, mut millis) = (0, 0.0);
        if b.get(i) == Some(&b':') {
            i += 1;
            seconds = digits(&mut i, 2)?;
            if b.get(i) == Some(&b'.') {
                i += 1;
                let start = i;
                while b.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1;
                }
                if i == start {
                    return None;
                }
                let fraction = &s[start..i.min(start + 3)];
                millis = fraction.parse::<f64>().ok()? * 10f64.powi(3 - fraction.len() as i32);
            }
        }
        if hours > 24 || minutes > 59 || seconds > 59 || (hours == 24 && (minutes > 0 || seconds > 0 || millis > 0.0)) {
            return None;
        }
        time = ((hours * 60 + minutes) * 60 + seconds) as f64 * 1000.0 + millis;
        match b.get(i) {
            Some(b'Z' | b'z') => i += 1,
            Some(sign @ (b'+' | b'-')) => {
                let sign = if *sign == b'-' { -1.0 } else { 1.0 };
                i += 1;
                let oh = digits(&mut i, 2)?;
                if b.get(i) == Some(&b':') {
                    i += 1;
                }
                let om = digits(&mut i, 2)?;
                if oh > 23 || om > 59 {
                    return None;
                }
                time -= sign * ((oh * 60 + om) * 60_000) as f64;
            }
            _ => {}
        }
    }
    if i != b.len() {
        return None;
    }
    let days = js::days_from_civil(year, month, 1) + day - 1;
    js::time_clip(days as f64 * 86_400_000.0 + time)
}

/// `parseCellAddress`: the row and column of `B12`.
fn parse_cell_address(address: &str) -> Result<(f64, f64), String> {
    let invalid = || format!("<c r=\"{address}\">");
    let mut column = 0.0;
    for (at, c) in address.char_indices() {
        if c.is_ascii_digit() {
            let row = js::number(&address[at..]);
            if row.is_nan() {
                return Err(invalid());
            }
            return Ok((row, column));
        }
        let mut units = [0u16; 2];
        for &unit in c.encode_utf16(&mut units).iter() {
            column = column * 26.0 + f64::from(unit) - 64.0;
        }
    }
    Err(invalid())
}

/// What `parseCell` makes of a cell: a value, nothing, or why it is not valid.
enum Parsed {
    Value(Cell),
    Empty,
    Error(&'static str),
}

struct Parameters<'a> {
    shared_strings: &'a [String],
    styles: Option<&'a [Option<NumberFormat>]>,
    epoch1904: bool,
}

/// `parseCell`, then `parseCellWithRepairAbility` and `parseCellAndTrimValue` (not trimming).
fn parse_cell(t: Option<&str>, s: Option<&str>, v: Option<&str>, inline: Option<&str>, p: &Parameters) -> Parsed {
    let t = t.filter(|t| !t.is_empty()).unwrap_or("n");
    let given = v.filter(|v| !v.is_empty());
    let text = |text: &str| if text.is_empty() { Parsed::Empty } else { Parsed::Value(Cell::Text(text.to_owned())) };
    match t {
        "str" => v.map_or(Parsed::Empty, text),
        "inlineStr" => inline.map_or(Parsed::Empty, text),
        "s" => {
            let Some(v) = given else { return Parsed::Empty };
            match index_of(js::number(v), p.shared_strings.len()) {
                Some(k) => text(&p.shared_strings[k]),
                None => Parsed::Error("VALUE_INVALID"),
            }
        }
        "b" => match given {
            None => Parsed::Empty,
            Some("1") => Parsed::Value(Cell::Boolean(true)),
            Some("0") => Parsed::Value(Cell::Boolean(false)),
            Some(_) => Parsed::Error("VALUE_INVALID"),
        },
        "e" => Parsed::Empty,
        "d" => {
            let Some(v) = given else { return Parsed::Empty };
            let time = parse_iso_date(v);
            if time.is_nan() { Parsed::Error("VALUE_INVALID") } else { Parsed::Value(Cell::Date(time)) }
        }
        "n" => {
            let Some(v) = given else { return Parsed::Empty };
            if let Some(s) = s.filter(|s| !s.is_empty()) {
                let style = p.styles.and_then(|styles| index_of(js::number(s), styles.len()).map(|k| &styles[k]));
                let Some(style) = style else { return Parsed::Error("FORMAT_INVALID") };
                if is_date_format_style(style) {
                    let serial = js::number(v);
                    if serial.is_nan() {
                        return Parsed::Error("VALUE_INVALID");
                    }
                    return Parsed::Value(Cell::Date(parse_excel_timestamp(serial, p.epoch1904)));
                }
            }
            let number = js::number(v);
            if number.is_nan() { Parsed::Error("VALUE_INVALID") } else { Parsed::Value(Cell::Number(number)) }
        }
        _ => Parsed::Error("TYPE_INVALID"),
    }
}

/// `if (x)` on a number.
fn truthy(x: Option<f64>) -> bool {
    x.is_some_and(|x| x != 0.0 && !x.is_nan())
}

/// `array.slice(0, end)` for a whole number of rows or columns.
fn slice_end(end: f64, length: usize) -> usize {
    if end.is_nan() { 0 } else { end.trunc().clamp(0.0, length as f64) as usize }
}

#[derive(Default)]
struct CellState {
    attributes: Vec<(String, String)>,
    v: bool,
    is: bool,
    t: bool,
    r: bool,
    r_ph: bool,
    v_text: Option<String>,
    inline_string: Option<String>,
}

/// `parseSheet`: the sheet's rows, from row 1 and column A, as long as its data reach.
fn parse_sheet(content: &str, p: &Parameters) -> Result<Rows, String> {
    let mut in_sheet_data = false;
    let mut rows: Rows = Vec::new();
    let mut row: Option<Vec<Option<Cell>>> = None;
    let mut row_number: Option<f64> = None;
    let mut cell: Option<CellState> = None;
    let mut cursor = (0.0, 0.0);
    let (mut row_count, mut column_count, mut data_row_count, mut data_column_count) = (0.0, 0.0, 0.0, 0.0);
    // read-excel-file means to throw at a cell's error, but its `THROW_ON_FIRST_CELL_ERROR` is a
    // `var` assigned after the parse that reads it, so it keeps the errors and throws the first
    // once the sheet is read; out-of-place rows and cells, and XML errors, throw at once.
    let mut first_error: Option<String> = None;
    xml::parse(content, &mut |event| {
        match event {
            Event::Open("dimension", attributes) => {
                let reference = attribute(attributes, "ref").ok_or("Cannot read properties of undefined (reading 'split')")?;
                for part in reference.split(':') {
                    parse_cell_address(part)?;
                }
            }
            Event::Open("sheetData", _) => in_sheet_data = true,
            _ if !in_sheet_data => {}
            Event::Open("row", attributes) => {
                if let Some(r) = attribute(attributes, "r").filter(|r| !r.is_empty()) {
                    row_number = Some(js::number(r));
                }
                row = Some(Vec::new());
            }
            Event::Open("c", attributes) => cell = Some(CellState { attributes: attributes.to_vec(), ..CellState::default() }),
            Event::Open(tag, _) => {
                if let Some(c) = cell.as_mut() {
                    match tag {
                        "v" => c.v = true,
                        "is" => {
                            c.is = true;
                            c.inline_string = Some(String::new());
                        }
                        "t" => c.t = true,
                        "r" => c.r = true,
                        "rPh" => c.r_ph = true,
                        _ => {}
                    }
                }
            }
            Event::Close("row") => {
                if truthy(row_number) {
                    let number = row_number.unwrap_or_default();
                    let previous = rows.len() as f64;
                    if number <= previous {
                        return Err(format!(
                            "Out-of-place <row/> number {} follows <row/> number {}",
                            js::number_to_string(number),
                            js::number_to_string(previous)
                        ));
                    }
                    while number > rows.len() as f64 + 1.0 {
                        rows.push(Vec::new());
                    }
                }
                let finished = row.take().ok_or("Cannot read properties of undefined (reading 'length')")?;
                if !finished.is_empty() {
                    data_row_count = row_number.unwrap_or(f64::NAN);
                }
                rows.push(finished);
                if let Some(number) = row_number
                    && number > row_count
                {
                    row_count = number;
                }
                row_number = None;
            }
            Event::Close("c") => {
                let Some(c) = cell.take() else { return Ok(()) };
                let get = |name: &str| attribute(&c.attributes, name);
                let address = get("r").ok_or("Cannot read properties of undefined (reading 'length')")?;
                let (r, column) = parse_cell_address(address)?;
                let parsed = parse_cell(get("t"), get("s"), c.v_text.as_deref(), c.inline_string.as_deref(), p);
                if r < cursor.0 || (r == cursor.0 && column <= cursor.1) {
                    return Err(format!(
                        "Out-of-place <c/> at row {} col {} follows <c/> at row {} col {}",
                        js::number_to_string(r),
                        js::number_to_string(column),
                        js::number_to_string(cursor.0),
                        js::number_to_string(cursor.1)
                    ));
                }
                cursor = (r, column);
                if !truthy(row_number) {
                    row_number = Some(r);
                }
                match parsed {
                    Parsed::Error(error) => {
                        if first_error.is_none() {
                            first_error =
                                Some(format!("<c/> at row {}, col {}: {error}", js::number_to_string(r), js::number_to_string(column)));
                        }
                    }
                    Parsed::Value(value) => {
                        let row = row.as_mut().ok_or("Cannot read properties of undefined (reading 'length')")?;
                        while column > row.len() as f64 + 1.0 {
                            row.push(None);
                        }
                        row.push(Some(value));
                        if column > data_column_count {
                            data_column_count = column;
                        }
                    }
                    Parsed::Empty => {}
                }
                if column > column_count {
                    column_count = column;
                }
            }
            Event::Close(tag) => {
                if let Some(c) = cell.as_mut() {
                    match tag {
                        "v" => {
                            c.v = false;
                            let text = c.v_text.take().unwrap_or_default();
                            c.v_text = Some(if attribute(&c.attributes, "t") == Some("str") { unescape_xlsx(&text) } else { text });
                        }
                        "is" => {
                            c.is = false;
                            c.inline_string = c.inline_string.take().map(|s| unescape_xlsx(&s));
                        }
                        "t" => c.t = false,
                        "r" => c.r = false,
                        "rPh" => c.r_ph = false,
                        _ => {}
                    }
                }
            }
            Event::Text(text) => {
                if let Some(c) = cell.as_mut() {
                    if c.v {
                        c.v_text = Some(text);
                    } else if c.is && !c.r_ph && c.t {
                        match (c.r, c.inline_string.as_mut()) {
                            (true, Some(s)) => s.push_str(&text),
                            _ => c.inline_string = Some(text),
                        }
                    }
                }
            }
        }
        Ok(())
    })?;
    if let Some(error) = first_error {
        return Err(error);
    }
    // Without a `<sheetData>`, read-excel-file's state has none to count rows in.
    if !in_sheet_data {
        return Err("Cannot read properties of undefined (reading 'rowCount')".to_owned());
    }
    if data_row_count < row_count {
        rows.truncate(slice_end(data_row_count, rows.len()));
    }
    let width = if data_column_count < column_count { slice_end(data_column_count, usize::MAX) } else { usize::MAX };
    let pad = if data_column_count.is_nan() { 0 } else { data_column_count.max(0.0) as usize };
    for row in &mut rows {
        row.truncate(width);
        while row.len() < pad {
            row.push(None);
        }
    }
    Ok(rows)
}

/// `TextDecoder`'s UTF-8, which replaces what is not and drops a byte-order mark.
fn decode_utf8(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    text.strip_prefix('\u{FEFF}').unwrap_or(&text).to_owned()
}

/// read-excel-file's `readXlsxFile(input, { trim: false })`: every sheet's name and cells.
/// The order of a JavaScript object's keys: those that are array indices ("0" to "4294967294",
/// written plainly) first, by value, then the rest as they were added.
fn js_key_order<T>(entries: Vec<(&str, T)>) -> Vec<(&str, T)> {
    let index = |key: &str| -> Option<u32> {
        let plain = key == "0" || (!key.starts_with('0') && !key.is_empty() && key.bytes().all(|b| b.is_ascii_digit()));
        key.parse::<u32>().ok().filter(|&v| plain && v != u32::MAX)
    };
    let (mut indices, others): (Vec<_>, Vec<_>) = entries.into_iter().partition(|(key, _)| index(key).is_some());
    indices.sort_by_key(|(key, _)| index(key));
    indices.extend(others);
    indices
}

fn read_xlsx_file(bytes: &[u8]) -> Result<Vec<(String, Rows)>, String> {
    validate_leading_bytes(bytes)?;
    let mut contents: Vec<(String, String)> = Vec::new();
    for (name, data) in unzip(bytes)? {
        let text = decode_utf8(&data);
        match contents.iter_mut().find(|(n, _)| *n == name) {
            Some(slot) => slot.1 = text,
            None => contents.push((name, text)),
        }
    }
    let content = |path: &str| contents.iter().find(|(n, _)| n == path).map(|(_, text)| text.as_str());
    const RELS: &str = "xl/_rels/workbook.xml.rels";
    const WORKBOOK: &str = "xl/workbook.xml";
    let paths = parse_file_paths(content(RELS).ok_or_else(|| not_found(RELS))?)?;
    let (epoch1904, sheets) = parse_spreadsheet_info(content(WORKBOOK).ok_or_else(|| not_found(WORKBOOK))?)?;
    let shared_strings = match content(paths.shared_strings.as_deref().unwrap_or("xl/sharedStrings.xml")) {
        Some(text) => parse_shared_strings(text)?,
        None => Vec::new(),
    };
    let styles = match content(paths.styles.as_deref().unwrap_or("xl/styles.xml")) {
        Some(text) => Some(parse_styles(text)?),
        None => None,
    };
    let parameters = Parameters { shared_strings: &shared_strings, styles: styles.as_deref(), epoch1904 };
    // `getSheetDataXmlFiles`: an object keyed by path, so two relations to one path keep the
    // second's id at the first's place, and only that id is read.
    let mut to_read: Vec<(&str, &str)> = Vec::new();
    for (id, path) in js_key_order(paths.sheets.iter().map(|(id, path)| (id.as_str(), path.as_str())).collect()) {
        if sheets.iter().any(|sheet| sheet.relation_id.as_deref() == Some(id)) {
            match to_read.iter_mut().find(|(p, _)| *p == path) {
                Some(slot) => slot.1 = id,
                None => to_read.push((path, id)),
            }
        }
    }
    // With no sheet to read, `readFiles` gives a plain object, which has no `then`.
    if to_read.is_empty() {
        return Err("readFiles(...).then is not a function".to_owned());
    }
    let mut data: Vec<(&str, Rows)> = Vec::new();
    for (path, id) in js_key_order(to_read) {
        let text = content(path).ok_or_else(|| not_found(path))?;
        data.push((id, parse_sheet(text, &parameters)?));
    }
    // A chart, macro or dialog sheet has no worksheet relation: it is left out, where v1 refused
    // the whole workbook.
    let is_worksheet = |sheet: &&SheetInfo| paths.sheets.iter().any(|(id, _)| Some(id.as_str()) == sheet.relation_id.as_deref());
    sheets
        .iter()
        .filter(is_worksheet)
        .map(|sheet| {
            let rows = data
                .iter()
                .find(|(id, _)| Some(*id) == sheet.relation_id.as_deref())
                .map(|(_, rows)| rows.clone())
                .ok_or("Cannot read properties of undefined (reading 'map')")?;
            Ok((sheet.name.clone(), rows))
        })
        .collect()
}

fn looks_numeric(text: &str) -> bool {
    let s = text.trim_start_matches(js::is_space);
    let s = s.strip_prefix(['+', '-']).unwrap_or(s);
    let b = s.as_bytes();
    b.first().is_some_and(u8::is_ascii_digit) || (b.first() == Some(&b'.') && b.get(1).is_some_and(u8::is_ascii_digit))
}

/// Whether a numeric-looking text cell would change if read as a number, so that its column
/// stays text: a code with leading zeros (0012), a sign (+5), an exponent (1e5), or more digits
/// than a double holds (an 18-digit serial number). A plain number stored as text (Excel's green
/// triangle, 25.012) reads as a number, where v1 made the whole column text (M4 review).
fn keeps_as_text(text: &str) -> bool {
    if !looks_numeric(text) {
        return false;
    }
    let s = js::trim(text);
    let unsigned = s.strip_prefix('-').unwrap_or(s);
    let b = unsigned.as_bytes();
    let leading_zero = b.len() > 1 && b[0] == b'0' && b[1].is_ascii_digit();
    let digits = unsigned.bytes().filter(u8::is_ascii_digit).skip_while(|&d| d == b'0').count();
    s.starts_with('+')
        || leading_zero
        || s.contains(['e', 'E'])
        || digits > 15
        || !unsigned.bytes().all(|c| c.is_ascii_digit() || c == b'.')
}

fn cell_text(value: &Option<Cell>) -> String {
    match value {
        None => String::new(),
        Some(Cell::Number(x)) => {
            if x.is_finite() {
                js::number_to_string(*x)
            } else {
                String::new()
            }
        }
        Some(Cell::Boolean(b)) => (if *b { "TRUE" } else { "FALSE" }).to_owned(),
        Some(Cell::Date(time)) => match js::time_clip(*time) {
            Some(time) => format_date(time, XLSX_FORMATS),
            None => String::new(),
        },
        Some(Cell::Text(text)) => text.clone(),
    }
}

/// Read every sheet of an .xlsx workbook.
pub fn read_workbook(bytes: &[u8]) -> Result<Vec<WorkbookSheet>, String> {
    Ok(read_xlsx_file(bytes)?
        .into_iter()
        .map(|(name, data)| {
            let width = data.iter().map(Vec::len).max().unwrap_or(0);
            let rows = data.iter().map(|row| (0..width).map(|c| cell_text(row.get(c).unwrap_or(&None))).collect()).collect();
            // Below the first row (which may be names), numeric-looking text marks the column as
            // text: codes such as 0012 always, and plain numbers stored as text unless the column
            // also holds real numbers, where they are Excel's stray "number stored as text" (M4
            // review: one such cell made a column of measurements text).
            let text_columns = (0..width)
                .filter(|&c| {
                    let cells = || data.iter().skip(1).filter_map(|row| row.get(c).and_then(Option::as_ref));
                    let numbers = cells().any(|cell| matches!(cell, Cell::Number(_)));
                    cells().any(|cell| matches!(cell, Cell::Text(t) if keeps_as_text(t) || (!numbers && looks_numeric(t))))
                })
                .collect();
            WorkbookSheet { name, rows, text_columns }
        })
        .collect())
}

// Writing: what write-excel-file gives for v1's one sheet.

const SHEET_HEAD: &str = r#"<?xml version="1.0" ?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:mv="urn:schemas-microsoft-com:mac:vml" xmlns:mx="http://schemas.microsoft.com/office/mac/excel/2008/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:x14="http://schemas.microsoft.com/office/spreadsheetml/2009/9/main" xmlns:x14ac="http://schemas.microsoft.com/office/spreadsheetml/2009/9/ac" xmlns:xm="http://schemas.microsoft.com/office/excel/2006/main"><sheetViews><sheetView tabSelected="1" workbookViewId="0"><pane ySplit="1" xSplit="0" topLeftCell="A2" activePane="bottomRight" state="frozen"/></sheetView></sheetViews>"#;
const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default ContentType="application/xml" Extension="xml"/><Default ContentType="application/vnd.openxmlformats-package.relationships+xml" Extension="rels"/><Override ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml" PartName="/xl/workbook.xml"/><Override ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml" PartName="/xl/sharedStrings.xml"/><Override ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml" PartName="/xl/styles.xml"/><Override ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml" PartName="/xl/worksheets/sheet1.xml"/></Types>"#;
const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId-workbook-1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
const WORKBOOK_RELS: &str = r#"<?xml version="1.0" ?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#;
const WORKBOOK: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:mx="http://schemas.microsoft.com/office/mac/excel/2008/main" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:mv="urn:schemas-microsoft-com:mac:vml" xmlns:x14="http://schemas.microsoft.com/office/spreadsheetml/2009/9/main" xmlns:x14ac="http://schemas.microsoft.com/office/spreadsheetml/2009/9/ac" xmlns:xm="http://schemas.microsoft.com/office/excel/2006/main"><workbookPr/><bookViews><workbookView/></bookViews><sheets><sheet r:id="rId1" sheetId="1" name="Data"/></sheets><definedNames/><calcPr/></workbook>"#;
const SHEET_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"></Relationships>"#;

/// write-excel-file's `removeInvalidXmlCharacters`: the characters XML cannot hold, then those
/// it discourages (U+10FFFE and U+10FFFF go with the character after them, unless that is a line
/// break, as its pattern has it).
fn remove_invalid_xml_characters(s: &str) -> String {
    let valid: String = s
        .chars()
        .filter(|&c| !matches!(c, '\0'..='\u{08}' | '\u{0B}' | '\u{0C}' | '\u{0E}'..='\u{1F}' | '\u{FFFD}'..='\u{FFFF}'))
        .collect();
    let mut out = String::with_capacity(valid.len());
    let mut chars = valid.chars().peekable();
    while let Some(c) = chars.next() {
        let code = c as u32;
        let plane_end = code > 0xFFFF && code & 0xFFFE == 0xFFFE;
        if matches!(c, '\u{7F}'..='\u{84}' | '\u{86}'..='\u{9F}' | '\u{FDD0}'..='\u{FDEF}') || (plane_end && code < 0x10_FFFE) {
            continue;
        }
        if plane_end {
            if chars.peek().is_some_and(|&next| !matches!(next, '\n' | '\r' | '\u{2028}' | '\u{2029}')) {
                chars.next();
                continue;
            }
            out.push(c);
            continue;
        }
        out.push(c);
    }
    out
}

/// `sanitizeTextContent`, or with `attribute` `sanitizeAttributeValue`.
/// A literal `_xHHHH_` in text written as `_x005F_xHHHH_`, so readers, which decode every
/// `_xHHHH_`, give it back as written (M4 review: part_x0041_rev came back as partArev).
fn escape_xlsx(s: &str) -> String {
    if !s.contains("_x") {
        return s.to_owned();
    }
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len() + 8);
    let mut copied = 0;
    for i in 0..b.len() {
        if i + 7 <= b.len() && b[i] == b'_' && b[i + 1] == b'x' && b[i + 2..i + 6].iter().all(u8::is_ascii_hexdigit) && b[i + 6] == b'_' {
            out.push_str(&s[copied..i]);
            out.push_str("_x005F");
            copied = i;
        }
    }
    out.push_str(&s[copied..]);
    out
}

fn sanitize(s: &str, attribute: bool) -> String {
    let s = remove_invalid_xml_characters(s);
    let s = s.replace('&', "&amp;").replace('>', "&gt;").replace('<', "&lt;");
    if attribute { s.replace('\'', "&apos;").replace('"', "&quot;") } else { s }
}

/// `getCellAddress`: `A1` for row and column 0.
fn cell_address(row: usize, column: usize) -> String {
    fn letters(column: usize) -> String {
        let letter = char::from(b'A' + (column % 26) as u8);
        if column / 26 == 0 { letter.to_string() } else { format!("{}{letter}", letters(column / 26 - 1)) }
    }
    format!("{}{}", letters(column), row + 1)
}

/// The cell styles write-excel-file makes as it meets them: 0 for none, then the bold header and
/// the date formats in the order first used.
#[derive(Default)]
struct Styles {
    bold: Option<usize>,
    formats: Vec<&'static str>,
    /// (format index or bold) in order, after style 0.
    order: Vec<Option<usize>>,
}

impl Styles {
    fn bold(&mut self) -> usize {
        if let Some(id) = self.bold {
            return id;
        }
        self.order.push(None);
        self.bold = Some(self.order.len());
        self.order.len()
    }

    fn format(&mut self, format: &'static str) -> usize {
        let k = match self.formats.iter().position(|&f| f == format) {
            Some(k) => k,
            None => {
                self.formats.push(format);
                self.formats.len() - 1
            }
        };
        match self.order.iter().position(|&o| o == Some(k)) {
            Some(p) => p + 1,
            None => {
                self.order.push(Some(k));
                self.order.len()
            }
        }
    }

    fn xml(&self) -> String {
        let mut xml =
            String::from(r#"<?xml version="1.0" ?><styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">"#);
        if !self.formats.is_empty() {
            xml += &format!(r#"<numFmts count="{}">"#, self.formats.len());
            for (i, format) in self.formats.iter().enumerate() {
                xml += &format!(r#"<numFmt numFmtId="{}" formatCode="{}"/>"#, 100 + i, sanitize(format, true));
            }
            xml += "</numFmts>";
        }
        let fonts = 1 + usize::from(self.bold.is_some());
        xml += &format!(r#"<fonts count="{fonts}">"#);
        xml += r#"<font><family val="2"/><scheme val="minor"/><color theme="1"/></font>"#;
        if self.bold.is_some() {
            xml += r#"<font><family val="2"/><scheme val="minor"/><b/><color theme="1"/></font>"#;
        }
        xml += r#"</fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills>"#;
        xml += r#"<borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders>"#;
        xml += &format!(r#"<cellXfs count="{}"><xf ></xf>"#, self.order.len() + 1);
        for style in &self.order {
            xml += &match style {
                None => r#"<xf fontId="1" applyFont="1"></xf>"#.to_owned(),
                Some(k) => format!(r#"<xf numFmtId="{}" applyNumberFormat="1"></xf>"#, 100 + k),
            };
        }
        xml + "</cellXfs></styleSheet>"
    }
}

/// The files of the workbook v1's `worksheetToXlsx` writes, by path, in write-excel-file's order.
pub fn xlsx_files(worksheet: &Worksheet) -> Vec<(&'static str, String)> {
    let columns = &worksheet.columns[..used_column_count(worksheet)];
    // Shared strings in the order first met, each once.
    let mut strings: Vec<String> = Vec::new();
    let mut ids: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut shared = |s: &str| -> usize {
        if let Some(&id) = ids.get(s) {
            return id;
        }
        ids.insert(s.to_owned(), strings.len());
        strings.push(s.to_owned());
        strings.len() - 1
    };
    let mut styles = Styles::default();
    let mut data = String::new();
    // The header row: the names, bold.
    let mut header = String::new();
    for (i, column) in columns.iter().enumerate() {
        let name = if column.name.is_empty() { column_label(i, None) } else { column.name.clone() };
        let style = styles.bold();
        header += &format!(r#"<c r="{}" s="{style}" t="s"><v>{}</v></c>"#, cell_address(0, i), shared(&name));
    }
    data += &row_xml(0, &header);
    for row in 0..row_count(worksheet) {
        let mut cells = String::new();
        for (i, column) in columns.iter().enumerate() {
            let address = cell_address(row + 1, i);
            match column.values.get(row) {
                None | Some(None) => {}
                Some(Some(Value::Text(text))) => {
                    if !text.is_empty() {
                        cells += &format!(r#"<c r="{address}" t="s"><v>{}</v></c>"#, shared(text));
                    }
                }
                Some(Some(Value::Number(x))) if column.kind == ColumnType::Date => {
                    let format = if x % 86_400_000.0 != 0.0 { "yyyy-mm-dd hh:mm:ss" } else { "yyyy-mm-dd" };
                    let style = styles.format(format);
                    let serial = match js::time_clip(*x) {
                        Some(time) => time / 86_400_000.0 + 25_569.0,
                        None => f64::NAN,
                    };
                    cells += &format!(r#"<c r="{address}" s="{style}"><v>{}</v></c>"#, js::number_to_string(serial));
                }
                Some(Some(Value::Number(x))) => {
                    cells += &format!(r#"<c r="{address}"><v>{}</v></c>"#, js::number_to_string(*x));
                }
            }
        }
        data += &row_xml(row + 1, &cells);
    }
    let mut sheet = String::from(SHEET_HEAD);
    if !columns.is_empty() {
        sheet += "<cols>";
        for i in 1..=columns.len() {
            sheet += &format!(r#"<col min="{i}" max="{i}" width="14" customWidth="1"/>"#);
        }
        sheet += "</cols>";
    }
    sheet += &format!("<sheetData>{data}</sheetData></worksheet>");
    let mut shared_strings =
        String::from(r#"<?xml version="1.0"?><sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">"#);
    for string in &strings {
        let space = if js::trim(string).len() == string.len() { "" } else { r#" xml:space="preserve""# };
        shared_strings += &format!("<si><t{space}>{}</t></si>", sanitize(&escape_xlsx(string), false));
    }
    shared_strings += "</sst>";
    vec![
        ("[Content_Types].xml", CONTENT_TYPES.to_owned()),
        ("_rels/.rels", RELS.to_owned()),
        ("xl/_rels/workbook.xml.rels", WORKBOOK_RELS.to_owned()),
        ("xl/workbook.xml", WORKBOOK.to_owned()),
        ("xl/worksheets/sheet1.xml", sheet),
        ("xl/worksheets/_rels/sheet1.xml.rels", SHEET_RELS.to_owned()),
        ("xl/styles.xml", styles.xml()),
        ("xl/sharedStrings.xml", shared_strings),
    ]
}

fn row_xml(row: usize, cells: &str) -> String {
    if cells.is_empty() { format!(r#"<row r="{}"/>"#, row + 1) } else { format!(r#"<row r="{}">{cells}</row>"#, row + 1) }
}

/// The worksheet as an .xlsx workbook with one sheet, "Data": a bold header row of column names,
/// then real number, text and date cells.
pub fn worksheet_to_xlsx(worksheet: &Worksheet) -> Vec<u8> {
    let files = xlsx_files(worksheet);
    let entries: Vec<(&str, &[u8])> = files.iter().map(|(path, text)| (*path, text.as_bytes())).collect();
    zip(&entries)
}
