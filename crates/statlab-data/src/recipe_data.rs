//! v1's `src/recipes/recipeData.ts`: the data a recipe can bring with it, the worksheet a project
//! starts from, as typed columns. An AI assistant writes it from what the person gave it, so
//! reading it is exact: every value must fit its column's type, and every problem is named by
//! column and row for the assistant to fix. Only what can mean one thing is taken as it is meant:
//! a number written as text in a numeric column, a number in a text column, an empty string for a
//! missing value.

use std::collections::HashSet;

use crate::js;
use crate::json::{self, Js};
use crate::parse::parse_date;
use crate::recipe::{Recipe, StepCheck, check_step, count_steps};
use crate::regional::DateOrder;
use crate::worksheet::{CellValue, Column, ColumnType, Value, Worksheet};

pub const MAX_DATA_COLUMNS: usize = 1000;
/// The most values a recipe's data may hold, all columns together.
pub const MAX_DATA_VALUES: usize = 2_000_000;
const MAX_NAME: usize = 200;
const MAX_CELL: usize = 10_000;
/// How many wrong values to list in one column before counting the rest.
const LISTED_VALUES: usize = 5;

/// Something wrong with a recipe's data. Columns and rows count from 1.
#[derive(Clone, Debug, PartialEq)]
pub enum DataProblem {
    DataObject,
    DataKey(String),
    NoColumns,
    TooManyColumns(String),
    TooManyValues(String),
    ColumnObject { column: usize },
    ColumnKey { column: usize, name: String, key: String },
    ColumnName { column: usize },
    DuplicateName { column: usize, name: String },
    ColumnType { column: usize, name: String },
    ColumnValues { column: usize, name: String },
    Value { column: usize, name: String, row: usize, expected: ColumnType },
    MoreValues { column: usize, name: String, count: usize },
}

/// `/^[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?$/`
fn is_number_text(text: &str) -> bool {
    let b = text.as_bytes();
    let mut i = 0;
    let digits = |i: &mut usize| {
        let start = *i;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
        *i - start
    };
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    if digits(&mut i) > 0 {
        if i < b.len() && b[i] == b'.' {
            i += 1;
            digits(&mut i);
        }
    } else if i < b.len() && b[i] == b'.' {
        i += 1;
        if digits(&mut i) == 0 {
            return false;
        }
    } else {
        return false;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        if digits(&mut i) == 0 {
            return false;
        }
    }
    i == b.len()
}

/// `/^\d{4}-\d{2}-\d{2}([T ]\d{2}:\d{2}(:\d{2})?)?$/`
fn is_iso_date(text: &str) -> bool {
    let b = text.as_bytes();
    let digits_at = |at: usize, count: usize| at + count <= b.len() && b[at..at + count].iter().all(u8::is_ascii_digit);
    let date = digits_at(0, 4) && b.get(4) == Some(&b'-') && digits_at(5, 2) && b.get(7) == Some(&b'-') && digits_at(8, 2);
    if !date {
        return false;
    }
    match b.len() {
        10 => true,
        16 | 19 => {
            matches!(b[10], b'T' | b' ')
                && digits_at(11, 2)
                && b[13] == b':'
                && digits_at(14, 2)
                && (b.len() == 16 || (b[16] == b':' && digits_at(17, 2)))
        }
        _ => false,
    }
}

/// A value read into a column of this type, or none if it does not fit.
fn cell(value: &Js, kind: ColumnType) -> Option<CellValue> {
    match value {
        Js::Null => return Some(None),
        Js::String(text) if text.is_empty() => return Some(None),
        _ => {}
    }
    match kind {
        ColumnType::Numeric => {
            let number = match value {
                Js::Number(x) => *x,
                Js::String(text) if is_number_text(js::trim(text)) => js::number(js::trim(text)),
                _ => f64::NAN,
            };
            number.is_finite().then_some(Some(Value::Number(number)))
        }
        ColumnType::Date => match value {
            Js::String(text) if is_iso_date(js::trim(text)) => {
                parse_date(js::trim(text), DateOrder::Ymd).map(|time| Some(Value::Number(time)))
            }
            _ => None,
        },
        ColumnType::Text => match value {
            Js::String(text) => (js::length(text) <= MAX_CELL).then(|| Some(Value::Text(text.clone()))),
            Js::Number(x) if x.is_finite() => Some(Some(Value::Text(js::number_to_string(*x)))),
            _ => None,
        },
    }
}

fn column_type(value: Option<&Js>) -> Option<ColumnType> {
    match value {
        Some(Js::String(kind)) => match kind.as_str() {
            "numeric" => Some(ColumnType::Numeric),
            "text" => Some(ColumnType::Text),
            "date" => Some(ColumnType::Date),
            _ => None,
        },
        _ => None,
    }
}

/// `readRecipeData`: a recipe's data as a worksheet, or every problem with it.
pub fn read_recipe_data(data: &Js) -> Result<Worksheet, Vec<DataProblem>> {
    let (Js::Object(entries), Some(Js::Array(given))) = (data, data.get("columns")) else {
        return Err(vec![DataProblem::DataObject]);
    };
    let extra: Vec<DataProblem> =
        json::ordered(entries).into_iter().filter(|(key, _)| key != "columns").map(|(key, _)| DataProblem::DataKey(key.clone())).collect();
    if !extra.is_empty() {
        return Err(extra);
    }
    if given.is_empty() {
        return Err(vec![DataProblem::NoColumns]);
    }
    if given.len() > MAX_DATA_COLUMNS {
        return Err(vec![DataProblem::TooManyColumns(MAX_DATA_COLUMNS.to_string())]);
    }
    let total: usize = given
        .iter()
        .map(|column| match (column, column.get("values")) {
            (Js::Object(_), Some(Js::Array(values))) => values.len(),
            _ => 0,
        })
        .sum();
    if total > MAX_DATA_VALUES {
        return Err(vec![DataProblem::TooManyValues(MAX_DATA_VALUES.to_string())]);
    }

    let mut problems = Vec::new();
    let mut columns = Vec::new();
    let mut names: HashSet<String> = HashSet::new();
    for (index, item) in given.iter().enumerate() {
        let column = index + 1;
        let Js::Object(fields) = item else {
            problems.push(DataProblem::ColumnObject { column });
            continue;
        };
        let name = match item.get("name") {
            Some(Js::String(name)) => js::trim(name).to_owned(),
            _ => String::new(),
        };
        if name.is_empty() || js::length(&name) > MAX_NAME {
            problems.push(DataProblem::ColumnName { column });
            continue;
        }
        if !names.insert(name.to_lowercase()) {
            problems.push(DataProblem::DuplicateName { column, name });
            continue;
        }
        if let Some((key, _)) = json::ordered(fields).into_iter().find(|(key, _)| !matches!(key.as_str(), "name" | "type" | "values")) {
            problems.push(DataProblem::ColumnKey { column, name, key: key.clone() });
            continue;
        }
        let Some(kind) = column_type(item.get("type")) else {
            problems.push(DataProblem::ColumnType { column, name });
            continue;
        };
        let Some(Js::Array(given_values)) = item.get("values") else {
            problems.push(DataProblem::ColumnValues { column, name });
            continue;
        };
        let mut values = Vec::with_capacity(given_values.len());
        let mut wrong = 0;
        for (row, value) in given_values.iter().enumerate() {
            match cell(value, kind) {
                Some(read) => values.push(read),
                None => {
                    wrong += 1;
                    if wrong <= LISTED_VALUES {
                        problems.push(DataProblem::Value { column, name: name.clone(), row: row + 1, expected: kind });
                    }
                }
            }
        }
        if wrong > LISTED_VALUES {
            problems.push(DataProblem::MoreValues { column, name: name.clone(), count: wrong - LISTED_VALUES });
        }
        columns.push(Column { name, kind, values });
    }
    if problems.is_empty() { Ok(Worksheet { columns }) } else { Err(problems) }
}

/// A recipe made ready to run: its data read, and each step checked against the worksheet it runs on.
#[derive(Clone, Debug, PartialEq)]
pub struct PreparedRecipe {
    /// The recipe's own data as a worksheet, or none if it brings none (or has problems).
    pub data: Option<Worksheet>,
    /// What is wrong with the recipe's data; nothing runs while there is something.
    pub data_problems: Vec<DataProblem>,
    /// The worksheet the steps run on: the recipe's data if it brings some, or else the one given.
    pub worksheet: Worksheet,
    pub checks: Vec<StepCheck>,
    /// How many steps are commands, how many of those are ready, and how many are notes.
    pub counts: (usize, usize, usize),
}

/// `prepareRecipe`: read a recipe's data, if it brings some, and check its steps against the
/// worksheet they will run on.
pub fn prepare_recipe(recipe: &Recipe, current: &Worksheet) -> PreparedRecipe {
    let read = recipe.data.as_ref().map(read_recipe_data);
    let (data, data_problems) = match read {
        None => (None, Vec::new()),
        Some(Ok(worksheet)) => (Some(worksheet), Vec::new()),
        Some(Err(problems)) => (None, problems),
    };
    let worksheet = match (&recipe.data, &data) {
        (None, _) => current.clone(),
        (Some(_), Some(data)) => data.clone(),
        (Some(_), None) => Worksheet::default(),
    };
    let checks: Vec<StepCheck> = recipe.steps.iter().map(|step| check_step(step, &worksheet)).collect();
    let counts = count_steps(&checks);
    PreparedRecipe { data, data_problems, worksheet, checks, counts }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_numbers_and_dates_as_v1_patterns_do() {
        for yes in ["1", "+1.5", "-.5", "1.", "1e3", "1.5E-3", "007"] {
            assert!(is_number_text(yes), "{yes}");
        }
        for no in ["", ".", "+", "1e", "1e+", "0x10", "1 2", "--1", "1.5.2", "e3"] {
            assert!(!is_number_text(no), "{no}");
        }
        for yes in ["2026-12-07", "2026-12-07T10:20", "2026-12-07 10:20:30"] {
            assert!(is_iso_date(yes), "{yes}");
        }
        for no in ["2026-12-7", "2026-12-07T10", "2026-12-07T10:20:3", "2026-12-07X10:20", "20261207", "2026-12-07T10:20:30Z"] {
            assert!(!is_iso_date(no), "{no}");
        }
    }
}
