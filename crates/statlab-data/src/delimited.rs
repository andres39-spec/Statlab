//! Delimited text: CSV, semicolon-separated files from Spanish-language Excel, and the
//! tab-separated text spreadsheets put on the clipboard. Follows RFC 4180 as Excel and Google
//! Sheets write it: a cell holding the delimiter, a quote or a line break is wrapped in quotes,
//! with quotes doubled. A translation of v1's `src/data/delimited.ts` and `tsv.ts`.
//!
//! The delimiter, quotes and line breaks are all ASCII, and UTF-8 never uses an ASCII byte inside
//! another character, so reading bytes finds the same cells as v1 reading UTF-16 code units.

/// One cell of delimited text: its text is `text[start..end]`, with each doubled quote read as
/// one when it was quoted with doubled quotes inside. `ends_row` marks a row's last cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    pub start: usize,
    pub end: usize,
    pub doubled_quotes: bool,
    pub ends_row: bool,
}

impl Field {
    pub fn text<'a>(&self, text: &'a str) -> std::borrow::Cow<'a, str> {
        let raw = &text[self.start..self.end];
        if self.doubled_quotes { raw.replace("\"\"", "\"").into() } else { raw.into() }
    }
}

/// The cells of delimited text in order, without copying them: the worksheet's paste hands
/// 100,000 rows to the page as slices of the text the clipboard gave. `delimiter` is one ASCII
/// character.
pub fn delimited_fields(text: &str, delimiter: u8, mut each: impl FnMut(Field)) {
    if text.is_empty() {
        return;
    }
    let bytes = text.as_bytes();
    let is_break = |i: usize| i >= bytes.len() || bytes[i] == delimiter || bytes[i] == b'\n' || bytes[i] == b'\r';
    let field_end = |from: usize| {
        let mut i = from;
        while !is_break(i) {
            i += 1;
        }
        i
    };

    let mut i = 0;
    loop {
        let mut quoted: Option<(usize, usize, bool)> = None;
        if bytes.get(i) == Some(&b'"') {
            // Quoted cell: read to the closing quote; "" stands for ".
            let mut doubled = false;
            let mut j = i + 1;
            while j < bytes.len() {
                if bytes[j] != b'"' {
                    j += 1;
                } else if bytes.get(j + 1) == Some(&b'"') {
                    doubled = true;
                    j += 2;
                } else {
                    if is_break(j + 1) {
                        // Cut only at ASCII bytes, so the value is whole UTF-8.
                        quoted = Some((i + 1, j, doubled));
                        i = j + 1;
                    }
                    break;
                }
            }
        }
        let (start, end, doubled_quotes) = quoted.unwrap_or_else(|| {
            // Plain cell, or a quote that never closes properly: take the text as it is.
            let end = field_end(i);
            let field = (i, end, false);
            i = end;
            field
        });
        let field = |ends_row| Field { start, end, doubled_quotes, ends_row };

        if i >= bytes.len() {
            each(field(true));
            break;
        }
        if bytes[i] == delimiter {
            each(field(false));
            i += 1;
            continue;
        }
        i += if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') { 2 } else { 1 };
        each(field(true));
        if i >= bytes.len() {
            break; // A trailing line break does not start another row.
        }
    }
}

/// Parse delimited text into rows of cells. Ragged rows are padded with blanks unless `pad` is
/// false. `delimiter` is one ASCII character.
pub fn parse_delimited(text: &str, delimiter: u8, pad: bool) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    delimited_fields(text, delimiter, |field| {
        row.push(field.text(text).into_owned());
        if field.ends_row {
            rows.push(std::mem::take(&mut row));
        }
    });
    if !pad {
        return rows;
    }
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    for row in &mut rows {
        row.resize(width, String::new());
    }
    rows
}

/// Join rows into delimited text with CRLF line breaks, quoting only cells that need it.
pub fn to_delimited(rows: &[Vec<String>], delimiter: char) -> String {
    let mut text = String::new();
    for (r, row) in rows.iter().enumerate() {
        if r > 0 {
            text.push_str("\r\n");
        }
        for (c, cell) in row.iter().enumerate() {
            if c > 0 {
                text.push(delimiter);
            }
            push_delimited_cell(&mut text, cell, delimiter);
        }
    }
    text
}

/// One cell of `to_delimited`, written onto `text`: in quotes, with quotes doubled, only if it
/// holds the delimiter, a quote or a line break.
pub fn push_delimited_cell(text: &mut String, cell: &str, delimiter: char) {
    if cell.contains(delimiter) || cell.contains(['"', '\n', '\r']) {
        text.push('"');
        text.push_str(&cell.replace('"', "\"\""));
        text.push('"');
    } else {
        text.push_str(cell);
    }
}

/// Tab-separated text, the format spreadsheets put on the clipboard.
pub fn parse_tsv(text: &str) -> Vec<Vec<String>> {
    parse_delimited(text, b'\t', true)
}

pub fn to_tsv(rows: &[Vec<String>]) -> String {
    to_delimited(rows, '\t')
}
