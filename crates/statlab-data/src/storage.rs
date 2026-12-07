//! The versioned JSON form of a worksheet, for autosave and project files: v1's
//! `src/data/storage.ts`, but for the browser's IndexedDB and localStorage, which stay with the
//! page (R8).

use serde::Serialize;
use serde_json::Value;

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

fn valid_value(value: &Value, kind: ColumnType) -> Option<CellValue> {
    match value {
        Value::Null => Some(None),
        Value::String(text) if kind == ColumnType::Text => Some(Some(Cell::Text(text.clone()))),
        Value::Number(number) if kind != ColumnType::Text => number.as_f64().filter(|x| x.is_finite()).map(|x| Some(Cell::Number(x))),
        _ => None,
    }
}

/// Read stored data back, or none if it is not a valid worksheet.
pub fn deserialize(data: &Value) -> Option<Worksheet> {
    let record = data.as_object()?;
    if record.get("version").and_then(Value::as_f64) != Some(1.0) {
        return None;
    }
    let mut columns = Vec::new();
    for column in record.get("columns")?.as_array()? {
        let column = column.as_object()?;
        let name = column.get("name")?.as_str()?;
        let values = column.get("values")?.as_array()?;
        let kind = match column.get("type")?.as_str()? {
            "numeric" => ColumnType::Numeric,
            "text" => ColumnType::Text,
            "date" => ColumnType::Date,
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
