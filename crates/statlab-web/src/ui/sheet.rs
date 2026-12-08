//! The page's worksheet (v1's `Worksheet` object, which `useWorksheet` keeps until R10e moves the
//! state into Rust), read into statlab-data's `Worksheet` for the dialogs, and their changes
//! written back as v1's objects. A column a change leaves as it was keeps its object, so the grid
//! and the live results see it unchanged, as after v1's own operations.

use std::cmp::Ordering;

use js_sys::{Array, Intl, JsString, Object};
use statlab_data::worksheet::{CellValue, Column, ColumnType, Value, Worksheet};
use wasm_bindgen::prelude::*;

use super::{get, object};

/// The page's worksheet and statlab-data's reading of it.
pub(crate) struct JsSheet {
    /// v1's worksheet object.
    pub object: JsValue,
    /// Its columns' objects, by position.
    columns: Vec<JsValue>,
    pub worksheet: Worksheet,
}

fn kind_of(text: Option<String>) -> ColumnType {
    match text.as_deref() {
        Some("text") => ColumnType::Text,
        Some("date") => ColumnType::Date,
        _ => ColumnType::Numeric,
    }
}

fn kind_name(kind: ColumnType) -> &'static str {
    match kind {
        ColumnType::Numeric => "numeric",
        ColumnType::Text => "text",
        ColumnType::Date => "date",
    }
}

fn read_value(value: JsValue) -> CellValue {
    if let Some(number) = value.as_f64() { Some(Value::Number(number)) } else { value.as_string().map(Value::Text) }
}

fn write_value(value: &CellValue) -> JsValue {
    match value {
        Some(Value::Number(number)) => JsValue::from_f64(*number),
        Some(Value::Text(text)) => JsValue::from_str(text),
        None => JsValue::NULL,
    }
}

fn read_column(column: &JsValue) -> Column {
    let values: Array = get(column, "values").dyn_into().unwrap_or_default();
    Column {
        name: get(column, "name").as_string().unwrap_or_default(),
        kind: kind_of(get(column, "type").as_string()),
        values: values.iter().map(read_value).collect(),
    }
}

impl JsSheet {
    pub fn read(worksheet: &JsValue) -> JsSheet {
        JsSheet::empty().reread(worksheet)
    }

    pub fn empty() -> JsSheet {
        JsSheet { object: JsValue::NULL, columns: Vec::new(), worksheet: Worksheet::default() }
    }

    /// Another worksheet of the page, reading again only the columns whose objects are new: an
    /// edit makes a new object for each column it changes.
    pub fn reread(&self, worksheet: &JsValue) -> JsSheet {
        let objects: Array = get(worksheet, "columns").dyn_into().unwrap_or_default();
        let columns: Vec<JsValue> = objects.iter().collect();
        let read = columns
            .iter()
            .enumerate()
            .map(|(index, column)| match (self.columns.get(index), self.worksheet.columns.get(index)) {
                (Some(object), Some(before)) if object == column => before.clone(),
                _ => read_column(column),
            })
            .collect();
        JsSheet { object: worksheet.clone(), columns, worksheet: Worksheet { columns: read } }
    }

    /// `changed` as v1's object, keeping the object of every column it leaves as it was here.
    pub fn write(&self, changed: &Worksheet) -> JsValue {
        if *changed == self.worksheet {
            return self.object.clone();
        }
        let columns = Array::new();
        for (index, column) in changed.columns.iter().enumerate() {
            match (self.columns.get(index), self.worksheet.columns.get(index)) {
                (Some(object), Some(before)) if before == column => columns.push(object),
                _ => {
                    let values = Array::new_with_length(column.values.len() as u32);
                    for (row, value) in column.values.iter().enumerate() {
                        values.set(row as u32, write_value(value));
                    }
                    columns.push(&object(&[
                        ("name", column.name.as_str().into()),
                        ("type", kind_name(column.kind).into()),
                        ("values", values.into()),
                    ]))
                }
            };
        }
        object(&[("columns", columns.into())])
    }
}

/// `new Intl.Collator(undefined, { numeric: true })`, as v1's Sort orders text.
pub(crate) fn natural_order() -> impl Fn(&str, &str) -> Ordering {
    let options = Object::new();
    _ = js_sys::Reflect::set(&options, &"numeric".into(), &true.into());
    let compare = Intl::Collator::new(&Array::new(), &options).compare();
    move |a: &str, b: &str| {
        let order = compare.call2(&JsValue::NULL, &a.into(), &b.into()).ok().and_then(|c| c.as_f64()).unwrap_or(0.0);
        order.partial_cmp(&0.0).unwrap_or(Ordering::Equal)
    }
}

/// `a.localeCompare(b)`, as v1's formulas compare text.
pub(crate) fn locale_compare(a: &str, b: &str) -> Ordering {
    f64::from(JsString::from(a).locale_compare(b, &Array::new(), &Object::new())).partial_cmp(&0.0).unwrap_or(Ordering::Equal)
}
