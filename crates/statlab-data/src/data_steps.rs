//! The Data and Calc commands as steps (P10): sort, subset, stack, unstack, recode, change type,
//! extract from dates, the calculator, patterned and random data and a distribution's values, each with
//! settings of its own as an analysis has, columns by name, so a recipe (version 3), the command
//! history and the command line can prepare the data the way the menus do. One function, [`change`],
//! does the work for the dialogs and the recipes alike.
//!
//! What a person types in a cell, pastes, or inserts and deletes by hand is not a step.

use std::cmp::Ordering;
use std::collections::HashSet;

use statlab_core::distribution_catalog::{DistributionId, random_values, valid_parameters};
use statlab_core::random::{MAX_SEED, create_random};

use crate::format::column_label;
use crate::formula::{FormulaError, evaluate_formula};
use crate::json::{self, Js};
use crate::operations::{
    DatePart, Pattern, RecodeRule, SortKey, StackOptions, change_column_type, extract_date_part, filter_rows, parse_row_list,
    patterned_values, recode_column, sort_rows, stack_columns, store_column, unstack_column,
};
use crate::regional::{DateOrder, Decimal, Regional};
use crate::results::distribution::DISTRIBUTION_IDS;
use crate::settings::Reading;
use crate::shape::{Shape, choice, columns, list, nullable, num, whole};
use crate::source::{column_ref, find_column};
use crate::worksheet::{Column, ColumnType, Value, Worksheet, row_count, used_column_count};

/// The commands a recipe can hold as data steps, in the order of the menus.
pub const DATA_STEPS: [&str; 11] = [
    "data.sort",
    "data.subset",
    "data.stack",
    "data.unstack",
    "data.recode",
    "data.change-type",
    "data.extract-date",
    "calc.calculator",
    "calc.patterned",
    "calc.random",
    "calc.distributions",
];

/// The most values patterned or random data make at once.
pub const MAX_VALUES: f64 = 1_000_000.0;

const PARTS: [(&str, DatePart); 10] = [
    ("year", DatePart::Year),
    ("quarter", DatePart::Quarter),
    ("month", DatePart::Month),
    ("day", DatePart::Day),
    ("weekday", DatePart::Weekday),
    ("week", DatePart::Week),
    ("hour", DatePart::Hour),
    ("minute", DatePart::Minute),
    ("second", DatePart::Second),
    ("date", DatePart::Date),
];

const TYPES: [(&str, ColumnType); 3] = [("numeric", ColumnType::Numeric), ("text", ColumnType::Text), ("date", ColumnType::Date)];

/// The word a recipe has for a kind of column.
pub fn type_word(kind: ColumnType) -> &'static str {
    TYPES.iter().find(|(_, each)| *each == kind).map_or("text", |(word, _)| word)
}

/// The word a recipe has for a part of a date.
pub fn part_word(part: DatePart) -> &'static str {
    PARTS.iter().find(|(_, each)| *each == part).map_or("date", |(word, _)| word)
}

fn text() -> Shape {
    Shape::Text(10_000)
}

fn name() -> Shape {
    Shape::Text(200)
}

/// How numbers and dates written as text in the settings or in the cells read.
fn written(mut fields: Vec<(&'static str, Shape)>) -> Shape {
    fields.extend([("decimal", choice(&[".", ","])), ("dateOrder", choice(&["dmy", "mdy", "ymd"]))]);
    Shape::Obj(fields)
}

/// The settings of a data step, as recipes write them; none for any other command.
pub fn data_shape(id: &str) -> Option<Shape> {
    let many = 10_000;
    Some(match id {
        "data.sort" => Shape::Obj(vec![
            ("columns", nullable(columns(1, many))),
            ("by", list(Shape::Obj(vec![("column", Shape::Column), ("descending", Shape::Bool)]), 1, 10)),
        ]),
        "data.subset" => Shape::Obj(vec![("condition", nullable(text())), ("rows", nullable(text())), ("keep", Shape::Bool)]),
        "data.stack" => written(vec![("columns", columns(1, many)), ("name", name()), ("sources", nullable(name()))]),
        "data.unstack" => written(vec![("values", Shape::Column), ("by", Shape::Column)]),
        "data.recode" => written(vec![
            ("column", Shape::Column),
            ("rules", list(Shape::Obj(vec![("from", text()), ("to", text())]), 1, 1000)),
            ("name", nullable(name())),
        ]),
        "data.change-type" => written(vec![("column", Shape::Column), ("to", choice(&TYPES.map(|(word, _)| word)))]),
        "data.extract-date" => {
            Shape::Obj(vec![("column", Shape::Column), ("part", choice(&PARTS.map(|(word, _)| word))), ("name", nullable(name()))])
        }
        "calc.calculator" => Shape::Obj(vec![("formula", text()), ("name", nullable(name())), ("store", Shape::OptionalColumn)]),
        "calc.patterned" => Shape::Obj(vec![
            ("first", num()),
            ("last", num()),
            ("step", num()),
            ("each", whole(1.0, MAX_VALUES)),
            ("list", whole(1.0, MAX_VALUES)),
            ("name", name()),
        ]),
        "calc.random" => Shape::Obj(vec![
            ("distribution", choice(DISTRIBUTION_IDS)),
            ("values", list(num(), 0, 3)),
            ("rows", whole(1.0, MAX_VALUES)),
            ("columns", whole(1.0, MAX_VALUES)),
            ("name", name()),
            ("seed", whole(1.0, MAX_SEED)),
        ]),
        "calc.distributions" => Shape::Obj(vec![
            ("function", choice(&["density", "cumulative", "inverse"])),
            ("distribution", choice(DISTRIBUTION_IDS)),
            ("values", list(num(), 0, 3)),
            ("column", Shape::Column),
            ("name", name()),
        ]),
        _ => return None,
    })
}

/// What a data step may leave out, and what it is then.
pub fn data_defaults(id: &str) -> Vec<(&'static str, Js)> {
    let s = |text: &str| Js::String(text.to_owned());
    let mut fields = match id {
        "data.subset" => vec![("keep", Js::Bool(true))],
        "data.stack" => vec![("name", s("Stacked"))],
        "calc.patterned" => vec![("step", Js::Number(1.0)), ("each", Js::Number(1.0)), ("list", Js::Number(1.0))],
        "calc.random" => vec![("columns", Js::Number(1.0)), ("seed", Js::Number(1.0))],
        _ => Vec::new(),
    };
    if matches!(id, "data.stack" | "data.unstack" | "data.recode" | "data.change-type") {
        fields.extend([("decimal", s(".")), ("dateOrder", s("mdy"))]);
    }
    fields
}

/// Why a data step cannot change the worksheet, though its settings are of its shape.
#[derive(Clone, Debug, PartialEq)]
pub enum ChangeProblem {
    /// A column that is not on the worksheet, by position.
    Column,
    Formula(FormulaError),
    /// A subset's condition that gives no yes or no.
    Condition,
    /// A subset with both a condition and rows, or neither.
    ConditionOrRows,
    /// A list of rows that does not read as one.
    Rows,
    /// Unstacking a column by itself.
    SameColumn,
    /// Extracting from a column that holds no dates.
    NoDates,
    /// Values of a distribution for a column that holds no numbers.
    NoNumbers,
    /// A pattern that never gets from its first value to its last, or that makes too many.
    Pattern,
    /// More random values than StatLab makes at once.
    TooMany,
    /// Parameters the distribution does not take, or too large to sample.
    Parameters,
}

/// A worksheet after a data step.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub worksheet: Worksheet,
    /// The first column it wrote, for a step that writes new columns or over one.
    pub target: Option<usize>,
    /// How many of what it did: rows kept, columns made, or values that could not change type.
    pub count: usize,
}

/// How texts compare: `natural` for sorting (Line 2 before Line 10) and `text` for formulas' < and >.
#[derive(Clone, Copy)]
pub struct Orders<'a> {
    pub natural: &'a dyn Fn(&str, &str) -> Ordering,
    pub text: &'a dyn Fn(&str, &str) -> Ordering,
}

/// The orders of texts where no browser gives its own.
pub fn plain_orders() -> Orders<'static> {
    Orders { natural: &crate::collate::natural_compare, text: &plain_text }
}

fn plain_text(a: &str, b: &str) -> Ordering {
    crate::collate::locale_compare(a, b, crate::collate::Options { numeric: false, spanish: false })
}

fn number(s: &Js, key: &str) -> f64 {
    if let Some(Js::Number(x)) = s.get(key) { *x } else { f64::NAN }
}

fn string<'a>(s: &'a Js, key: &str) -> Option<&'a str> {
    if let Some(Js::String(text)) = s.get(key) { Some(text) } else { None }
}

fn items<'a>(s: &'a Js, key: &str) -> &'a [Js] {
    if let Some(Js::Array(items)) = s.get(key) { items } else { &[] }
}

fn numbers(s: &Js, key: &str) -> Vec<f64> {
    items(s, key).iter().filter_map(|value| if let Js::Number(x) = value { Some(*x) } else { None }).collect()
}

fn at(value: f64, worksheet: &Worksheet) -> Result<usize, ChangeProblem> {
    if value >= 0.0 && (value as usize) < worksheet.columns.len() { Ok(value as usize) } else { Err(ChangeProblem::Column) }
}

fn regional_of(s: &Js) -> Regional {
    Regional {
        decimal: if string(s, "decimal") == Some(",") { Decimal::Comma } else { Decimal::Point },
        date_order: match string(s, "dateOrder") {
            Some("dmy") => DateOrder::Dmy,
            Some("ymd") => DateOrder::Ymd,
            _ => DateOrder::Mdy,
        },
    }
}

/// The columns that hold something, or a name.
fn used(worksheet: &Worksheet) -> Vec<usize> {
    (0..used_column_count(worksheet)).collect()
}

fn numeric(name: String, values: impl Iterator<Item = Option<f64>>) -> Column {
    Column { name, kind: ColumnType::Numeric, values: values.map(|x| x.map(Value::Number)).collect() }
}

/// The rows a subset's condition or list of rows matches.
pub fn matching_rows(
    condition: Option<&str>,
    rows: Option<&str>,
    worksheet: &Worksheet,
    text: &dyn Fn(&str, &str) -> Ordering,
) -> Result<Vec<bool>, ChangeProblem> {
    let total = row_count(worksheet);
    match (condition, rows) {
        (Some(condition), None) => {
            let result = evaluate_formula(condition, worksheet, text).map_err(ChangeProblem::Formula)?;
            if result.kind != ColumnType::Numeric {
                return Err(ChangeProblem::Condition);
            }
            let at = |row: usize| if result.values.len() == 1 { result.values.first() } else { result.values.get(row) };
            Ok((0..total).map(|row| matches!(at(row), Some(Some(Value::Number(x))) if *x != 0.0)).collect())
        }
        (None, Some(rows)) => {
            let list = parse_row_list(rows).ok_or(ChangeProblem::Rows)?;
            let set: HashSet<u64> = list.into_iter().collect();
            Ok((0..total).map(|row| set.contains(&(row as u64))).collect())
        }
        _ => Err(ChangeProblem::ConditionOrRows),
    }
}

/// Runs a data step on a worksheet: `settings` with columns by position, as [`read_data`] gives them.
pub fn change(id: &str, settings: &Js, worksheet: &Worksheet, orders: Orders) -> Result<Change, ChangeProblem> {
    let s = settings;
    let column = |key: &str| at(number(s, key), worksheet);
    let next = used_column_count(worksheet);
    // A new column by its name, after the last.
    let add = |made: Column| Ok(Change { worksheet: store_column(worksheet, next, made), target: Some(next), count: 1 });
    match id {
        "data.sort" => {
            let chosen = match s.get("columns") {
                Some(Js::Array(_)) => numbers(s, "columns").into_iter().map(|x| at(x, worksheet)).collect::<Result<Vec<_>, _>>()?,
                _ => used(worksheet),
            };
            let keys = items(s, "by")
                .iter()
                .map(|key| {
                    Ok(SortKey {
                        column: at(number(key, "column"), worksheet)?,
                        descending: matches!(key.get("descending"), Some(Js::Bool(true))),
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;
            let count = chosen.len();
            Ok(Change { worksheet: sort_rows(worksheet, &chosen, &keys, orders.natural), target: None, count })
        }
        "data.subset" => {
            let keep = !matches!(s.get("keep"), Some(Js::Bool(false)));
            let rows = matching_rows(string(s, "condition"), string(s, "rows"), worksheet, orders.text)?;
            let count = rows.iter().filter(|matches| **matches == keep).count();
            let kept = filter_rows(worksheet, |row| rows.get(row).copied().unwrap_or(false) == keep);
            Ok(Change { worksheet: kept, target: None, count })
        }
        "data.stack" => {
            let chosen = numbers(s, "columns").into_iter().map(|x| at(x, worksheet)).collect::<Result<Vec<_>, _>>()?;
            let sources = string(s, "sources");
            let options = StackOptions {
                target: next,
                subscripts: sources.map(|_| next + 1),
                names: [string(s, "name").unwrap_or_default().to_owned(), sources.unwrap_or_default().to_owned()],
            };
            let count = chosen.len();
            Ok(Change { worksheet: stack_columns(worksheet, &chosen, &options, regional_of(s)), target: Some(next), count })
        }
        "data.unstack" => {
            let (values, by) = (column("values")?, column("by")?);
            if values == by {
                return Err(ChangeProblem::SameColumn);
            }
            let after = unstack_column(worksheet, values, by, next, regional_of(s));
            let count = after.columns.len().saturating_sub(next);
            Ok(Change { worksheet: after, target: Some(next), count })
        }
        "data.recode" => {
            let column = column("column")?;
            let rules: Vec<RecodeRule> = items(s, "rules")
                .iter()
                .map(|rule| RecodeRule {
                    from: string(rule, "from").unwrap_or_default().to_owned(),
                    to: string(rule, "to").unwrap_or_default().to_owned(),
                })
                .collect();
            let name = string(s, "name");
            let target = if name.is_some() { next } else { column };
            let mut after = recode_column(worksheet, column, &rules, target, regional_of(s));
            if let Some(name) = name {
                let coded = Column { name: name.to_owned(), ..after.columns.get(target).cloned().unwrap_or_default() };
                after = store_column(&after, target, coded);
            }
            Ok(Change { worksheet: after, target: Some(target), count: 1 })
        }
        "data.change-type" => {
            let column = column("column")?;
            let to = TYPES.iter().find(|(word, _)| string(s, "to") == Some(word)).map_or(ColumnType::Text, |(_, kind)| *kind);
            let changed = change_column_type(worksheet, column, to, regional_of(s));
            Ok(Change { worksheet: changed.worksheet, target: Some(column), count: changed.failed })
        }
        "data.extract-date" => {
            let column = column("column")?;
            if worksheet.columns[column].kind != ColumnType::Date {
                return Err(ChangeProblem::NoDates);
            }
            let (word, part) = *PARTS.iter().find(|(word, _)| string(s, "part") == Some(word)).unwrap_or(&PARTS[9]);
            let name = string(s, "name").map_or_else(|| format!("{}_{word}", name_of(worksheet, column)), str::to_owned);
            let made = extract_date_part(worksheet, column, part, next).columns.get(next).cloned().unwrap_or_default();
            add(Column { name, ..made })
        }
        "calc.calculator" => {
            let store = number(s, "store");
            let result = evaluate_formula(string(s, "formula").unwrap_or_default(), worksheet, orders.text).map_err(ChangeProblem::Formula)?;
            if store < 0.0 {
                return add(Column { name: string(s, "name").unwrap_or_default().to_owned(), kind: result.kind, values: result.values });
            }
            let target = at(store, worksheet)?;
            let name = worksheet.columns[target].name.clone();
            let after = store_column(worksheet, target, Column { name, kind: result.kind, values: result.values });
            Ok(Change { worksheet: after, target: Some(target), count: 1 })
        }
        "calc.patterned" => {
            let pattern = Pattern {
                first: number(s, "first"),
                last: number(s, "last"),
                step: number(s, "step"),
                each_times: number(s, "each"),
                list_times: number(s, "list"),
            };
            let values = patterned_values(pattern).ok_or(ChangeProblem::Pattern)?;
            add(numeric(string(s, "name").unwrap_or_default().to_owned(), values.into_iter().map(Some)))
        }
        "calc.random" => {
            let (id, values) = distribution(s)?;
            let (rows, many) = (number(s, "rows"), number(s, "columns"));
            if rows * many > MAX_VALUES {
                return Err(ChangeProblem::TooMany);
            }
            let (rows, many) = (rows as usize, many as usize);
            let drawn = random_values(id.spec(), &values, &mut create_random(number(s, "seed") as u32), rows * many)
                .ok_or(ChangeProblem::Parameters)?;
            let name = string(s, "name").unwrap_or_default();
            let mut after = worksheet.clone();
            for (j, values) in drawn.chunks(rows.max(1)).enumerate() {
                let name = if many > 1 && !name.is_empty() { format!("{name} {}", j + 1) } else { name.to_owned() };
                after = store_column(&after, next + j, numeric(name, values.iter().copied().map(Some)));
            }
            Ok(Change { worksheet: after, target: Some(next), count: many })
        }
        "calc.distributions" => {
            let (id, values) = distribution(s)?;
            let column = &worksheet.columns[column("column")?];
            if column.kind != ColumnType::Numeric {
                return Err(ChangeProblem::NoNumbers);
            }
            let function = string(s, "function").unwrap_or_default();
            let made = column.values.iter().map(|cell| match cell {
                Some(Value::Number(x)) => distribution_value(function, id, &values, *x),
                _ => None,
            });
            add(numeric(string(s, "name").unwrap_or_default().to_owned(), made))
        }
        _ => Err(ChangeProblem::Column),
    }
}

/// A column's name, or its label (C3) if it has none.
fn name_of(worksheet: &Worksheet, index: usize) -> String {
    worksheet
        .columns
        .get(index)
        .map(|column| column.name.clone())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| column_label(index, None))
}

fn distribution(s: &Js) -> Result<(DistributionId, Vec<f64>), ChangeProblem> {
    let id = string(s, "distribution").and_then(DistributionId::parse).ok_or(ChangeProblem::Parameters)?;
    let values = numbers(s, "values");
    if valid_parameters(id.spec(), &values) { Ok((id, values)) } else { Err(ChangeProblem::Parameters) }
}

/// A distribution's density, cumulative probability or inverse (`function`) at one value: none where it
/// has none, such as an infinite density.
pub fn distribution_value(function: &str, id: DistributionId, values: &[f64], x: f64) -> Option<f64> {
    let spec = id.spec();
    let result = match function {
        "density" => spec.pdf(x, values),
        "inverse" => spec.inv(x, values),
        _ => spec.cdf(x, values),
    };
    result.filter(|value| value.is_finite())
}

/// A data step's settings from JSON against a worksheet, its defaults filled in; or all that is wrong
/// with them.
pub fn read_data(id: &str, given: &Js, worksheet: &Worksheet) -> Reading {
    let Some(shape) = data_shape(id) else {
        return Reading::Wrong { missing: Vec::new(), problems: Vec::new(), invalid: true };
    };
    let json = match given {
        Js::Object(given) => {
            let mut merged: Vec<(String, Js)> = data_defaults(id).into_iter().map(|(key, value)| (key.to_owned(), value)).collect();
            for (key, value) in given {
                match merged.iter_mut().find(|(known, _)| known == key) {
                    Some(entry) => entry.1 = value.clone(),
                    None => merged.push((key.clone(), value.clone())),
                }
            }
            Js::Object(merged)
        }
        other => other.clone(),
    };
    let mut missing: Vec<String> = Vec::new();
    let mut problems = Vec::new();
    let mut find = |reference: &str| match find_column(worksheet, reference) {
        Some(index) => index as f64,
        None => {
            if !missing.iter().any(|name| name == reference) {
                missing.push(reference.to_owned());
            }
            -1.0
        }
    };
    match shape.read(&json, &mut find, &mut problems, "") {
        Some(settings) if missing.is_empty() => Reading::Settings(settings),
        _ => Reading::Wrong { missing, problems, invalid: false },
    }
}

/// A data step for a recipe: its settings with columns by name, and without what its defaults say.
pub fn data_step(id: &str, settings: &Js, worksheet: &Worksheet) -> Option<Js> {
    let written = data_shape(id)?.write(settings, &mut |index| column_ref(worksheet, index));
    let defaults = data_defaults(id);
    let Js::Object(fields) = written else { return None };
    let kept = fields
        .into_iter()
        .filter(|(key, value)| *value != Js::Null && !defaults.iter().any(|(known, usual)| known == key && usual == value))
        .collect();
    Some(Js::Object(vec![("command".to_owned(), Js::String(id.to_owned())), ("settings".to_owned(), Js::Object(kept))]))
}

/// The columns a data step reads, by name, each once.
pub fn data_columns(id: &str, settings: &Js, worksheet: &Worksheet) -> Vec<String> {
    let mut names = Vec::new();
    if let Some(shape) = data_shape(id) {
        shape.write(settings, &mut |index| {
            let name = column_ref(worksheet, index);
            if !names.contains(&name) {
                names.push(name.clone());
            }
            name
        });
    }
    names
}

/// Whether a step of a recipe is a data step.
pub fn is_data_step(step: &Js) -> bool {
    matches!(step.get("command"), Some(Js::String(id)) if DATA_STEPS.contains(&id.as_str()))
}

/// Settings from serde's JSON, as the dialogs make them.
pub fn from_dialog(settings: &serde_json::Value) -> Js {
    json::from_serde(settings)
}
