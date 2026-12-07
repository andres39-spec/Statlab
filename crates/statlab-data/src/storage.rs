//! The versioned JSON form of a worksheet, for autosave and project files: v1's
//! `src/data/storage.ts`, but for the browser's IndexedDB and localStorage, which stay with the
//! page (R8).

use serde::Serialize;
use serde_json::Value;

use crate::json::{self, Js};
use crate::worksheet::{CellValue, Column, ColumnType, Value as Cell, Worksheet};

/// The stored form of a worksheet: `{ "version": 1, "columns": [...] }`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StoredWorksheet {
    pub version: u8,
    pub columns: Vec<Column>,
}

pub fn serialize(worksheet: &Worksheet) -> StoredWorksheet {
    StoredWorksheet { version: 1, columns: worksheet.columns.clone() }
}

fn valid_value(value: &Js, kind: ColumnType) -> Option<CellValue> {
    match value {
        Js::Null => Some(None),
        Js::String(text) if kind == ColumnType::Text => Some(Some(Cell::Text(text.clone()))),
        Js::Number(x) if kind != ColumnType::Text && x.is_finite() => Some(Some(Cell::Number(*x))),
        _ => None,
    }
}

/// Read stored data back, or none if it is not a valid worksheet.
pub fn deserialize(data: &Value) -> Option<Worksheet> {
    deserialize_js(&json::from_serde(data))
}

/// `deserialize` of a value as `JSON.parse` reads it.
pub fn deserialize_js(data: &Js) -> Option<Worksheet> {
    let record = Some(data);
    if !json::is_record(record) || json::number(json::get(record, "version")) != Some(1.0) {
        return None;
    }
    let mut columns = Vec::new();
    for column in json::array(json::get(record, "columns"))? {
        let column = Some(column);
        if !json::is_record(column) {
            return None;
        }
        let name = json::text(json::get(column, "name"))?;
        let values = json::array(json::get(column, "values"))?;
        let kind = match json::text(json::get(column, "type")) {
            Some("numeric") => ColumnType::Numeric,
            Some("text") => ColumnType::Text,
            Some("date") => ColumnType::Date,
            _ => return None,
        };
        let values = values.iter().map(|value| valid_value(value, kind)).collect::<Option<Vec<_>>>()?;
        columns.push(Column { name: name.to_string(), kind, values });
    }
    Some(Worksheet { columns })
}

/// An autosaved worksheet and when it was saved.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Autosave {
    pub saved_at: f64,
    pub worksheet: Worksheet,
}

/// Read an autosave record. A bare worksheet (saved before records had times) counts as oldest.
pub fn read_autosave(data: &Value) -> Option<Autosave> {
    if let Some(saved_at) = data.as_object().and_then(|record| record.get("savedAt")).and_then(Value::as_f64) {
        let worksheet = deserialize(data.get("worksheet").unwrap_or(&Value::Null))?;
        return Some(Autosave { saved_at, worksheet });
    }
    deserialize(data).map(|worksheet| Autosave { saved_at: 0.0, worksheet })
}

/// The newer of two autosaves; the first when they were saved at the same time.
pub fn newest_autosave<T>(a: Option<T>, b: Option<T>, saved_at: impl Fn(&T) -> f64) -> Option<T> {
    match (a, b) {
        (None, b) => b,
        (a, None) => a,
        (Some(a), Some(b)) => Some(if saved_at(&b) > saved_at(&a) { b } else { a }),
    }
}
