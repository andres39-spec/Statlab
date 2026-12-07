//! v1's `src/analyses/source.ts`: what a result remembers to run again when its data change (its
//! settings, the columns it reads by name, and a fingerprint of their data), and the check of one
//! read back from a project file.

use std::collections::HashSet;

use crate::js;
use crate::json::{Js, array, get, is_object, text};
use crate::worksheet::{Column, ColumnType, Value as Cell, Worksheet, unique_name};

/// `variableName` (`descriptive.ts`): a column's name, or C1, C2… for one without, made unique.
pub fn column_ref(worksheet: &Worksheet, index: usize) -> String {
    if let Some(column) = worksheet.columns.get(index)
        && !column.name.is_empty()
    {
        return column.name.clone();
    }
    let taken: HashSet<String> =
        worksheet.columns.iter().map(|column| column.name.to_lowercase()).filter(|name| !name.is_empty()).collect();
    unique_name(&format!("C{}", index + 1), &taken)
}

/// `findColumn`: the position of the column a name refers to. Names are unique whatever their case.
pub fn find_column(worksheet: &Worksheet, reference: &str) -> Option<usize> {
    let lower = reference.to_lowercase();
    if let Some(named) = worksheet.columns.iter().position(|column| column.name.to_lowercase() == lower) {
        return Some(named);
    }
    (0..worksheet.columns.len()).find(|&index| worksheet.columns[index].name.is_empty() && column_ref(worksheet, index) == reference)
}

/// The 64-bit hash of `source.ts` (two 32-bit lanes, after cyrb53), fed UTF-16 unit by unit.
struct Hasher {
    h1: u32,
    h2: u32,
}

impl Hasher {
    fn new() -> Self {
        Self { h1: 0xdead_beef, h2: 0x41c6_ce57 }
    }

    fn add(&mut self, text: &str) {
        for code in text.encode_utf16() {
            self.h1 = (self.h1 ^ u32::from(code)).wrapping_mul(2_654_435_761);
            self.h2 = (self.h2 ^ u32::from(code)).wrapping_mul(1_597_334_677);
        }
    }

    fn done(mut self) -> String {
        self.h1 = (self.h1 ^ (self.h1 >> 16)).wrapping_mul(2_246_822_507) ^ (self.h2 ^ (self.h2 >> 13)).wrapping_mul(3_266_489_909);
        self.h2 = (self.h2 ^ (self.h2 >> 16)).wrapping_mul(2_246_822_507) ^ (self.h1 ^ (self.h1 >> 13)).wrapping_mul(3_266_489_909);
        format!("{:08x}{:08x}", self.h2, self.h1)
    }
}

fn column_hash(column: &Column) -> String {
    let mut hash = Hasher::new();
    hash.add(match column.kind {
        ColumnType::Numeric => "numeric",
        ColumnType::Text => "text",
        ColumnType::Date => "date",
    });
    for value in &column.values {
        match value {
            None => hash.add("\u{2}"),
            Some(Cell::Number(x)) => hash.add(&format!("\u{3}{}", js::number_to_string(*x))),
            Some(Cell::Text(text)) => hash.add(&format!("\u{3}{text}")),
        }
    }
    hash.done()
}

/// `dataFingerprint`: the fingerprint of the named columns as the worksheet holds them now, or the
/// names it no longer has.
pub fn data_fingerprint(worksheet: &Worksheet, refs: &[String]) -> Result<String, Vec<String>> {
    let mut hash = Hasher::new();
    let mut missing = Vec::new();
    for reference in refs {
        match find_column(worksheet, reference) {
            None => missing.push(reference.clone()),
            Some(index) => hash.add(&format!("\u{1}{reference}\u{1}{}", column_hash(&worksheet.columns[index]))),
        }
    }
    if missing.is_empty() { Ok(hash.done()) } else { Err(missing) }
}

/// `isJson`: plain JSON, no deeper than 12 levels and no more than 20,000 values, as settings are.
fn is_json(value: &Js, depth: usize, left: &mut i64) -> bool {
    *left -= 1;
    if *left < 0 || depth > 12 {
        return false;
    }
    match value {
        Js::Null | Js::Bool(_) | Js::String(_) => true,
        Js::Number(x) => x.is_finite(),
        Js::Array(items) => items.iter().all(|item| is_json(item, depth + 1, left)),
        Js::Object(entries) => entries.iter().all(|(_, item)| is_json(item, depth + 1, left)),
    }
}

/// `readSource`: a source read back from a project file, as it was; none if anything is missing or wrong.
pub fn read_source(value: Option<&Js>) -> Option<Js> {
    if !is_object(value) {
        return None;
    }
    let (settings, columns, data) = (get(value, "settings"), get(value, "columns"), get(value, "data"));
    let fingerprint = text(data)?;
    if !settings.is_some_and(|settings| is_json(settings, 0, &mut 20_000))
        || fingerprint.len() != 16
        || !fingerprint.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return None;
    }
    let refs = array(columns)?;
    if refs.len() > 1000 || !refs.iter().all(|r| matches!(r, Js::String(r) if !r.is_empty() && js::length(r) <= 200)) {
        return None;
    }
    Some(Js::Object(vec![
        ("settings".to_owned(), settings?.clone()),
        ("columns".to_owned(), Js::Array(refs.to_vec())),
        ("data".to_owned(), Js::String(fingerprint.to_owned())),
    ]))
}
