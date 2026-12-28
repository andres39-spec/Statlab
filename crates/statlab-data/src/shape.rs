//! v1's `src/analyses/shape.ts`: the shape of an analysis's settings. Each Stat and Graph command
//! describes its settings with these pieces, which (1) write the settings as plain JSON with every
//! column by name, so a result can run again on the worksheet as it is now and a recipe can name
//! its columns, (2) read such JSON back, field by field, since a project file or a recipe may come
//! from anyone, and (3) describe themselves, for the recipe documentation and the file for AI
//! assistants. Reading reports where a value is wrong, so a recipe gets a useful message rather
//! than a bare refusal.
//!
//! Settings are JSON values here as in the TypeScript, where they are plain objects: a column is
//! its position in the worksheet (a number, -1 for none) and a percent is a fraction.

use crate::js;
use crate::json::{self, Js};
use crate::recipe::recipe_defaults;
use crate::settings::shape_of;

/// Something wrong in a value, at a path such as "subgroup.value" or "tests[1]" ("" for the whole value).
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub path: String,
    pub kind: ProblemKind,
    /// What the shape takes at the path (none for an unknown field).
    pub expected: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemKind {
    /// A field the shape needs is not there.
    Missing,
    /// A field the shape does not know is.
    Unknown,
    /// A value is not what the shape takes.
    Expected,
}

impl ProblemKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ProblemKind::Missing => "missing",
            ProblemKind::Unknown => "unknown",
            ProblemKind::Expected => "expected",
        }
    }
}

/// Lists this long or longer count as having no limit, in the documentation.
const MANY: usize = 1000;
/// The longest column name a setting takes, in UTF-16 units.
const MAX_COLUMN: usize = 200;

/// A shape of settings.
#[derive(Clone, Debug)]
pub enum Shape {
    Bool,
    /// A finite number, optionally a whole one, between `min` and `max`.
    Num {
        min: f64,
        max: f64,
        integer: bool,
    },
    /// A percentage written as such (95) for a setting taken as a fraction (0.95).
    Percent {
        min: f64,
        max: f64,
    },
    /// Text of at most this many UTF-16 units.
    Text(usize),
    /// One of a list of values.
    Choice(Vec<Js>),
    Nullable(Box<Shape>),
    List {
        item: Box<Shape>,
        min: usize,
        max: usize,
    },
    /// An object with exactly these fields; a missing or unknown field makes it bad.
    Obj(Vec<(&'static str, Shape)>),
    /// One of several object shapes, told apart by the word in their `key` field.
    Tagged {
        key: &'static str,
        variants: Vec<(&'static str, Shape)>,
    },
    /// A worksheet column, by position in the settings and by name in JSON.
    Column,
    /// A column that may be left out: -1 in the settings, null in JSON.
    OptionalColumn,
    /// Another command with its own settings, as a recipe's step gives them (P10's report cards):
    /// one of these commands, its settings over that command's defaults.
    Step(&'static [&'static str]),
}

pub fn num() -> Shape {
    Shape::Num { min: f64::NEG_INFINITY, max: f64::INFINITY, integer: false }
}

pub fn num_from(min: f64, max: f64) -> Shape {
    Shape::Num { min, max, integer: false }
}

pub fn whole(min: f64, max: f64) -> Shape {
    Shape::Num { min, max, integer: true }
}

pub fn choice(values: &[&str]) -> Shape {
    Shape::Choice(values.iter().map(|value| Js::String((*value).to_owned())).collect())
}

/// One fixed value, such as the kind of a chart that a command always draws.
pub fn literal(value: &str) -> Shape {
    choice(&[value])
}

pub fn nullable(shape: Shape) -> Shape {
    Shape::Nullable(Box::new(shape))
}

pub fn list(item: Shape, min: usize, max: usize) -> Shape {
    Shape::List { item: Box::new(item), min, max }
}

/// One or more columns, at most `max`.
pub fn columns(min: usize, max: usize) -> Shape {
    list(Shape::Column, min, max)
}

/// `String(Number(value.toPrecision(12)))`.
fn trim(value: f64) -> String {
    js::number_to_string(js::number(&js::to_precision(value, 12)))
}

fn range(noun: &str, min: f64, max: f64) -> String {
    if min > f64::NEG_INFINITY && max < f64::INFINITY {
        format!("{noun} from {} to {}", trim(min), trim(max))
    } else if min > f64::NEG_INFINITY {
        format!("{noun} ≥ {}", trim(min))
    } else if max < f64::INFINITY {
        format!("{noun} ≤ {}", trim(max))
    } else {
        noun.to_owned()
    }
}

fn join(path: &str, key: &str) -> String {
    if path.is_empty() { key.to_owned() } else { format!("{path}.{key}") }
}

/// A column name as a setting takes it.
fn is_column_name(value: &Js) -> Option<&str> {
    match value {
        Js::String(name) if !name.is_empty() && js::length(name) <= MAX_COLUMN => Some(name),
        _ => None,
    }
}

impl Shape {
    /// What the JSON looks like, as a type: "number from 1 to 8", "[column name, …]". Objects
    /// spread over lines unless `inline`.
    pub fn doc(&self, inline: bool) -> String {
        match self {
            Shape::Bool => "true | false".to_owned(),
            Shape::Num { min, max, integer } => range(if *integer { "whole number" } else { "number" }, *min, *max),
            Shape::Percent { min, max } => range("percent", *min, *max),
            Shape::Text(_) => "text".to_owned(),
            Shape::Choice(values) => values.iter().map(json::stringify).collect::<Vec<_>>().join(" | "),
            Shape::Nullable(shape) => format!("{} | null", shape.doc(true)),
            Shape::List { item, min, max } => {
                let bounded = *max < MANY;
                let count = if *min > 0 && bounded {
                    format!(" ({min} to {max})")
                } else if *min > 0 {
                    format!(" ({min} or more)")
                } else if bounded {
                    format!(" (up to {max})")
                } else {
                    String::new()
                };
                format!("[{}, …]{count}", item.doc(true))
            }
            Shape::Obj(fields) => {
                let lines: Vec<String> = fields
                    .iter()
                    .map(|(key, shape)| format!("{}: {}", json::stringify(&Js::String((*key).to_owned())), shape.doc(true)))
                    .collect();
                if inline {
                    format!("{{ {} }}", lines.join(", "))
                } else {
                    format!("{{\n{}\n}}", lines.iter().map(|line| format!("  {line}")).collect::<Vec<_>>().join(",\n"))
                }
            }
            Shape::Tagged { variants, .. } => variants.iter().map(|(_, variant)| variant.doc(true)).collect::<Vec<_>>().join(" | "),
            Shape::Column => "column name".to_owned(),
            Shape::OptionalColumn => "column name | null".to_owned(),
            Shape::Step(commands) => {
                let commands: Vec<String> = commands.iter().map(|id| json::stringify(&Js::String((*id).to_owned()))).collect();
                format!("{{ \"command\": {}, \"settings\": that command's settings }}", commands.join(" | "))
            }
        }
    }

    /// The fields of an object shape, for documenting them one by one.
    pub fn fields(&self) -> &[(&'static str, Shape)] {
        match self {
            Shape::Obj(fields) => fields,
            _ => &[],
        }
    }

    /// JSON back into settings, with `find` giving the position of each named column (-1 if the
    /// worksheet has none of that name); none if it is not of this shape, after adding to
    /// `report` what is wrong and where.
    pub fn read(&self, value: &Js, find: &mut dyn FnMut(&str) -> f64, report: &mut Vec<Problem>, path: &str) -> Option<Js> {
        let expected = |report: &mut Vec<Problem>, doc: String| {
            report.push(Problem { path: path.to_owned(), kind: ProblemKind::Expected, expected: Some(doc) });
            None
        };
        match self {
            Shape::Bool => match value {
                Js::Bool(_) => Some(value.clone()),
                _ => expected(report, self.doc(false)),
            },
            Shape::Num { min, max, integer } => match value {
                Js::Number(x) if x.is_finite() && x >= min && x <= max && (!integer || x.fract() == 0.0) => Some(value.clone()),
                _ => expected(report, self.doc(false)),
            },
            Shape::Percent { min, max } => match value {
                Js::Number(x) if x.is_finite() && x >= min && x <= max => Some(Js::Number(x / 100.0)),
                _ => expected(report, self.doc(false)),
            },
            Shape::Text(max) => match value {
                Js::String(text) if js::length(text) <= *max => Some(value.clone()),
                _ => expected(report, self.doc(false)),
            },
            Shape::Choice(values) => {
                // `values.includes(value)`: the same string or number (no choice holds NaN).
                if values.iter().any(|choice| same_value_zero(choice, value)) {
                    Some(value.clone())
                } else {
                    expected(report, self.doc(false))
                }
            }
            Shape::Nullable(shape) => match value {
                Js::Null => Some(Js::Null),
                _ => shape.read(value, find, report, path),
            },
            Shape::List { item, min, max } => {
                let items = match value {
                    Js::Array(items) if items.len() >= *min && items.len() <= *max => items,
                    _ => return expected(report, self.doc(false)),
                };
                let mut out = Vec::with_capacity(items.len());
                let mut bad = false;
                for (index, element) in items.iter().enumerate() {
                    match item.read(element, find, report, &format!("{path}[{index}]")) {
                        Some(read) => out.push(read),
                        None => bad = true,
                    }
                }
                if bad { None } else { Some(Js::Array(out)) }
            }
            Shape::Obj(fields) => {
                let Js::Object(entries) = value else {
                    return expected(report, self.doc(!path.is_empty()));
                };
                let mut bad = false;
                for (key, _) in json::ordered(entries) {
                    if !fields.iter().any(|(field, _)| field == key) {
                        report.push(Problem { path: join(path, key), kind: ProblemKind::Unknown, expected: None });
                        bad = true;
                    }
                }
                let mut out = Vec::with_capacity(fields.len());
                for (key, shape) in fields {
                    let Some(field) = value.get(key) else {
                        // A column that may be left out may be missing too, as in settings saved
                        // before the command had it.
                        if matches!(shape, Shape::OptionalColumn) {
                            out.push(((*key).to_owned(), Js::Number(-1.0)));
                            continue;
                        }
                        // Likewise a value that may be null: left out, it is null.
                        if matches!(shape, Shape::Nullable(_)) {
                            out.push(((*key).to_owned(), Js::Null));
                            continue;
                        }
                        report.push(Problem { path: join(path, key), kind: ProblemKind::Missing, expected: Some(shape.doc(true)) });
                        bad = true;
                        continue;
                    };
                    match shape.read(field, find, report, &join(path, key)) {
                        Some(read) => out.push(((*key).to_owned(), read)),
                        None => bad = true,
                    }
                }
                if bad { None } else { Some(Js::Object(out)) }
            }
            Shape::Tagged { key, variants } => {
                if let Some(Js::String(tag)) = value.get(key)
                    && let Some((_, variant)) = variants.iter().find(|(name, _)| name == tag)
                {
                    return variant.read(value, find, report, path);
                }
                expected(report, self.doc(false))
            }
            Shape::Column => match is_column_name(value) {
                Some(name) => Some(Js::Number(find(name))),
                None => expected(report, "column name".to_owned()),
            },
            Shape::OptionalColumn => match value {
                Js::Null => Some(Js::Number(-1.0)),
                _ => match is_column_name(value) {
                    Some(name) => Some(Js::Number(find(name))),
                    None => expected(report, "column name | null".to_owned()),
                },
            },
            Shape::Step(commands) => {
                let Js::Object(entries) = value else { return expected(report, self.doc(false)) };
                let mut bad = false;
                for (key, _) in json::ordered(entries) {
                    if key != "command" && key != "settings" {
                        report.push(Problem { path: join(path, key), kind: ProblemKind::Unknown, expected: None });
                        bad = true;
                    }
                }
                let shape = match value.get("command") {
                    Some(Js::String(id)) if commands.contains(&id.as_str()) => shape_of(id).map(|shape| (id, shape)),
                    _ => None,
                };
                let Some((id, shape)) = shape else {
                    let names = Shape::Choice(commands.iter().map(|id| Js::String((*id).to_owned())).collect()).doc(true);
                    let kind = if value.get("command").is_some() { ProblemKind::Expected } else { ProblemKind::Missing };
                    report.push(Problem { path: join(path, "command"), kind, expected: Some(names) });
                    return None;
                };
                let settings = match value.get("settings") {
                    Some(Js::Object(given)) => {
                        // The defaults are written as JSON and so are the settings, one field over the other.
                        let mut merged: Vec<(String, Js)> =
                            recipe_defaults(id).into_iter().map(|(key, value)| (key.to_owned(), value)).collect();
                        for (key, value) in given {
                            match merged.iter_mut().find(|(known, _)| known == key) {
                                Some(entry) => entry.1 = value.clone(),
                                None => merged.push((key.clone(), value.clone())),
                            }
                        }
                        Js::Object(merged)
                    }
                    Some(other) => other.clone(),
                    None => Js::Object(recipe_defaults(id).into_iter().map(|(key, value)| (key.to_owned(), value)).collect()),
                };
                let read = shape.read(&settings, find, report, &join(path, "settings"))?;
                if bad {
                    return None;
                }
                Some(Js::Object(vec![("command".to_owned(), Js::String(id.clone())), ("settings".to_owned(), read)]))
            }
        }
    }

    /// The settings as JSON, with `name` giving each column's name. The settings are of this
    /// shape, as `read` gives them.
    pub fn write(&self, value: &Js, name: &mut dyn FnMut(usize) -> String) -> Js {
        match self {
            Shape::Percent { .. } => match value {
                Js::Number(x) => Js::Number(js::number(&js::to_precision(x * 100.0, 12))),
                _ => value.clone(),
            },
            Shape::Nullable(shape) => match value {
                Js::Null => Js::Null,
                _ => shape.write(value, name),
            },
            Shape::List { item, .. } => match value {
                Js::Array(items) => Js::Array(items.iter().map(|element| item.write(element, name)).collect()),
                _ => value.clone(),
            },
            Shape::Obj(fields) => Js::Object(
                fields.iter().map(|(key, shape)| ((*key).to_owned(), shape.write(value.get(key).unwrap_or(&Js::Null), name))).collect(),
            ),
            Shape::Tagged { key, variants } => match value.get(key) {
                Some(Js::String(tag)) => match variants.iter().find(|(name, _)| name == tag) {
                    Some((_, variant)) => variant.write(value, name),
                    None => value.clone(),
                },
                _ => value.clone(),
            },
            Shape::Column => Js::String(name(index(value))),
            Shape::OptionalColumn => match value {
                Js::Null => Js::Null,
                Js::Number(x) if *x < 0.0 => Js::Null,
                _ => Js::String(name(index(value))),
            },
            Shape::Step(_) => {
                let shape = match value.get("command") {
                    Some(Js::String(id)) => shape_of(id).map(|shape| (id, shape)),
                    _ => None,
                };
                let Some((id, shape)) = shape else { return value.clone() };
                let settings = shape.write(value.get("settings").unwrap_or(&Js::Null), name);
                Js::Object(vec![("command".to_owned(), Js::String(id.clone())), ("settings".to_owned(), settings)])
            }
            Shape::Bool | Shape::Num { .. } | Shape::Text(_) | Shape::Choice(_) => value.clone(),
        }
    }
}

/// A column's position in settings.
fn index(value: &Js) -> usize {
    match value {
        Js::Number(x) if *x >= 0.0 => *x as usize,
        _ => 0,
    }
}

/// `Array.prototype.includes`'s SameValueZero, for the strings and numbers of a choice.
fn same_value_zero(a: &Js, b: &Js) -> bool {
    match (a, b) {
        (Js::Number(x), Js::Number(y)) => x == y || (x.is_nan() && y.is_nan()),
        (Js::String(x), Js::String(y)) => x == y,
        _ => false,
    }
}
