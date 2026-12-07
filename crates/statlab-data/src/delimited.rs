//! Delimited text: CSV, semicolon-separated files from Spanish-language Excel, and the
//! tab-separated text spreadsheets put on the clipboard. Follows RFC 4180 as Excel and Google
//! Sheets write it: a cell holding the delimiter, a quote or a line break is wrapped in quotes,
//! with quotes doubled. A translation of v1's `src/data/delimited.ts` and `tsv.ts`.
//!
//! The delimiter, quotes and line breaks are all ASCII, and UTF-8 never uses an ASCII byte inside
//! another character, so reading bytes finds the same cells as v1 reading UTF-16 code units.

/// Parse delimited text into rows of cells. Ragged rows are padded with blanks unless `pad` is
/// false. `delimiter` is one ASCII character.
pub fn parse_delimited(text: &str, delimiter: u8, pad: bool) -> Vec<Vec<String>> {
    if text.is_empty() {
        return Vec::new();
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

    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut i = 0;
    loop {
        let mut field: Option<String> = None;
        if bytes.get(i) == Some(&b'"') {
            // Quoted cell: read to the closing quote, turning "" into ".
            let mut value: Vec<u8> = Vec::new();
            let mut j = i + 1;
            while j < bytes.len() {
                if bytes[j] != b'"' {
                    value.push(bytes[j]);
                    j += 1;
                } else if bytes.get(j + 1) == Some(&b'"') {
                    value.push(b'"');
                    j += 2;
                } else {
                    if is_break(j + 1) {
                        // Cut only at ASCII bytes, so the value is whole UTF-8.
                        field = Some(String::from_utf8(value).unwrap_or_default());
                        i = j + 1;
                    }
                    break;
                }
            }
        }
        let field = match field {
            Some(field) => field,
            None => {
                // Plain cell, or a quote that never closes properly: take the text as it is.
                let end = field_end(i);
                let field = text[i..end].to_string();
                i = end;
                field
            }
        };
        row.push(field);

        if i >= bytes.len() {
            rows.push(row);
            break;
        }
        if bytes[i] == delimiter {
            i += 1;
            continue;
        }
        i += if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') { 2 } else { 1 };
        rows.push(std::mem::take(&mut row));
        if i >= bytes.len() {
            break; // A trailing line break does not start another row.
        }
    }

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
    let quote = |cell: &str| {
        if cell.contains(delimiter) || cell.contains(['"', '\n', '\r']) {
            format!("\"{}\"", cell.replace('"', "\"\""))
        } else {
            cell.to_string()
        }
    };
    let separator = delimiter.to_string();
    rows.iter().map(|row| row.iter().map(|cell| quote(cell)).collect::<Vec<_>>().join(&separator)).collect::<Vec<_>>().join("\r\n")
}

/// Tab-separated text, the format spreadsheets put on the clipboard.
pub fn parse_tsv(text: &str) -> Vec<Vec<String>> {
    parse_delimited(text, b'\t', true)
}

pub fn to_tsv(rows: &[Vec<String>]) -> String {
    to_delimited(rows, '\t')
}
