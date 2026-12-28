//! The Assistant (P10): from a question asked in everyday words to a StatLab command with its
//! settings. `tree` holds each area's questions as data; this module walks them, says which columns
//! a chosen analysis needs, what is wrong with a choice before it runs, and builds the settings the
//! analysis and its report card run with. Nothing here draws or runs anything, so the dialog
//! (`statlab-web`'s `ui/assistant.rs`) and the tests work with the same code.

pub mod tree;

use serde_json::{Map, Value, json};
use statlab_data::assistant::{WITH_DIFFERENCE, area_of};
use statlab_data::json::{from_serde, to_serde};
use statlab_data::recipe::{StepCheck, check_step, recipe_defaults};
use statlab_data::source::column_ref;
use statlab_data::worksheet::{Column, ColumnType, Value as Cell, Worksheet, used_column_count};

use crate::i18n::Localized;

/// An area of the Assistant: its menu command, and the question it starts with.
pub struct Area {
    pub id: &'static str,
    pub start: &'static str,
    pub questions: &'static [Question],
    pub leaves: &'static [Leaf],
}

pub struct Question {
    pub id: &'static str,
    pub text: Localized,
    /// How to find out, where people often don't know.
    pub hint: Option<Localized>,
    pub answers: &'static [Answer],
}

pub struct Answer {
    pub label: Localized,
    /// What choosing it means.
    pub meaning: Localized,
    pub next: Next,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Next {
    /// Another question, by its id.
    Ask(&'static str),
    /// An analysis, by its leaf's id.
    Do(&'static str),
}

/// Where a path of questions ends: a StatLab command.
pub struct Leaf {
    pub id: &'static str,
    pub command: &'static str,
    /// Why this command answers the question.
    pub why: Localized,
    /// Its settings beyond the command's own defaults, as a recipe writes them.
    pub preset: &'static str,
    /// What the person fills in; none for a command whose own dialog opens instead (planning).
    pub fields: &'static [Field],
}

impl Leaf {
    /// Whether the command's own dialog opens: planning needs no data.
    pub fn opens(&self) -> bool {
        self.fields.is_empty()
    }

    /// Whether a report card goes with the result.
    pub fn has_card(&self) -> bool {
        !self.opens() && area_of(self.command).is_some()
    }
}

pub struct Field {
    /// The setting it fills in (`difference` and `inOrder` are the report card's own).
    pub key: &'static str,
    pub label: Localized,
    pub hint: Localized,
    pub kind: Kind,
}

/// What a column must hold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Holds {
    Numbers,
    /// Names or numbers taken as names.
    Groups,
}

pub enum Kind {
    Column(Holds),
    /// A column that may be left out.
    Optional(Holds),
    /// Several columns, at least this many.
    Columns(Holds, usize),
    /// One column, in a setting that takes a list.
    One(Holds),
    /// A number the analysis cannot do without.
    Number,
    /// A number that may be left out.
    MaybeNumber,
    /// How many are taken each time: the same number, or a column of numbers. The number offered.
    Size(&'static str),
    /// One of these values.
    Choice(&'static [(&'static str, Localized)]),
    /// Yes or no, with what it starts as.
    Tick(bool),
}

/// The Assistant's areas, in the menu's order.
pub fn areas() -> &'static [Area] {
    tree::AREAS
}

pub fn area(id: &str) -> Option<&'static Area> {
    areas().iter().find(|area| area.id == id)
}

impl Area {
    pub fn question(&self, id: &str) -> Option<&'static Question> {
        self.questions.iter().find(|question| question.id == id)
    }

    pub fn leaf(&self, id: &str) -> Option<&'static Leaf> {
        self.leaves.iter().find(|leaf| leaf.id == id)
    }

    /// The most questions still to answer from `next` on, itself among them.
    pub fn questions_left(&self, next: Next) -> usize {
        match next {
            Next::Do(_) => 0,
            Next::Ask(id) => {
                1 + self
                    .question(id)
                    .into_iter()
                    .flat_map(|question| question.answers)
                    .map(|answer| self.questions_left(answer.next))
                    .max()
                    .unwrap_or(0)
            }
        }
    }
}

/// What was filled in: a column by its position (-1 for none), a list of them, a number or null for
/// an empty box (the text itself when it is no number), a choice's word, a tick, or a size as `{ "column": position, "value": number }`.
pub type Filled = Map<String, Value>;

/// Something to put right before the analysis can run: the field it is in, and what to say.
#[derive(Clone, Debug, PartialEq)]
pub struct Trouble {
    pub field: &'static str,
    pub text: Localized,
    pub vars: Vec<(&'static str, String)>,
}

/// How many of a column's cells hold something.
fn held(column: &Column) -> usize {
    column.values.iter().flatten().count()
}

/// The columns offered: those that hold data.
pub fn columns_offered(worksheet: &Worksheet) -> Vec<usize> {
    (0..used_column_count(worksheet)).filter(|&index| held(&worksheet.columns[index]) > 0).collect()
}

fn suits(column: &Column, holds: Holds) -> bool {
    match holds {
        Holds::Numbers => column.kind == ColumnType::Numeric,
        Holds::Groups => column.kind != ColumnType::Date,
    }
}

/// How many different values a column holds, counted up to `most`.
fn distinct(column: &Column, most: usize) -> usize {
    let mut seen: Vec<&Cell> = Vec::new();
    for cell in column.values.iter().flatten() {
        if seen.len() >= most {
            break;
        }
        if !seen.contains(&cell) {
            seen.push(cell);
        }
    }
    seen.len()
}

/// What each field starts as: the first columns that hold what it needs and no other field took, a
/// column of names where names go if there is one.
pub fn first_guess(leaf: &Leaf, worksheet: &Worksheet) -> Filled {
    let offered = columns_offered(worksheet);
    let mut taken: Vec<usize> = Vec::new();
    let mut filled = Filled::new();
    let mut take = |holds: Holds| -> i64 {
        let free = |index: &&usize| !taken.contains(index) && suits(&worksheet.columns[**index], holds);
        let named = |index: &&usize| holds == Holds::Groups && worksheet.columns[**index].kind == ColumnType::Text;
        // Numbers used as names repeat: a column of 60 different values names nothing.
        let few = |index: &&usize| {
            let column = &worksheet.columns[**index];
            holds == Holds::Numbers || distinct(column, 51) * 2 <= held(column)
        };
        let found = offered
            .iter()
            .filter(free)
            .find(named)
            .or_else(|| offered.iter().filter(free).find(few))
            .or_else(|| offered.iter().find(free))
            .copied();
        found.map_or(-1, |index| {
            taken.push(index);
            index as i64
        })
    };
    for field in leaf.fields {
        let value = match field.kind {
            Kind::Column(holds) | Kind::One(holds) => json!(take(holds)),
            Kind::Optional(_) => json!(-1),
            Kind::Columns(holds, least) => json!((0..least).map(|_| take(holds)).filter(|index| *index >= 0).collect::<Vec<_>>()),
            Kind::Number | Kind::MaybeNumber => Value::Null,
            Kind::Size(value) => json!({ "column": -1, "value": value.parse::<f64>().ok() }),
            Kind::Choice(choices) => json!(choices.first().map(|(value, _)| *value)),
            Kind::Tick(on) => json!(on),
        };
        filled.insert(field.key.to_owned(), value);
    }
    filled
}

/// The positions a value names (none for -1).
fn positions(value: &Value) -> Vec<usize> {
    let one = |value: &Value| value.as_i64().filter(|index| *index >= 0).map(|index| index as usize);
    match value {
        Value::Array(items) => items.iter().filter_map(one).collect(),
        _ => one(value).into_iter().collect(),
    }
}

/// The fewest filled rows any analysis here can work with; the report card says when a few more
/// than that are still too few to trust.
const FEWEST_ROWS: usize = 2;

/// What must be put right before the analysis can run, in the fields' order: a choice not made, text
/// where numbers belong, too few values, one column in two places, limits the wrong way round.
pub fn troubles(leaf: &Leaf, worksheet: &Worksheet, filled: &Filled) -> Vec<Trouble> {
    let mut found = Vec::new();
    let mut used: Vec<(usize, &'static str)> = Vec::new();
    let name = |index: usize| column_ref(worksheet, index);
    for field in leaf.fields {
        let value = filled.get(field.key).unwrap_or(&Value::Null);
        let mut say = |text: Localized, vars: Vec<(&'static str, String)>| found.push(Trouble { field: field.key, text, vars });
        let mut hold = |indexes: &[usize], holds: Holds| {
            for &index in indexes {
                let Some(column) = worksheet.columns.get(index) else { continue };
                if !suits(column, holds) {
                    let text = if column.kind == ColumnType::Date { tree::troubleDates } else { tree::troubleText };
                    say(text, vec![("column", name(index))]);
                } else if held(column) < FEWEST_ROWS {
                    say(tree::troubleFew, vec![("column", name(index)), ("count", held(column).to_string())]);
                } else if used.iter().any(|(other, _)| *other == index) {
                    say(tree::troubleTwice, vec![("column", name(index))]);
                } else if holds == Holds::Groups && distinct(column, 2) < 2 {
                    say(tree::troubleOneGroup, vec![("column", name(index))]);
                }
                used.push((index, field.key));
            }
        };
        match field.kind {
            Kind::Column(holds) | Kind::One(holds) => {
                let chosen = positions(value);
                hold(&chosen, holds);
                if chosen.is_empty() {
                    say(tree::troubleColumn, Vec::new());
                }
            }
            Kind::Optional(holds) => hold(&positions(value), holds),
            Kind::Columns(holds, least) => {
                let chosen = positions(value);
                hold(&chosen, holds);
                if chosen.len() < least {
                    say(tree::troubleColumns, vec![("count", least.to_string())]);
                }
            }
            // Text that is no number stays text, so that it is never read as an empty box.
            Kind::Number if value.as_f64().is_none() => say(tree::troubleNumber, Vec::new()),
            Kind::MaybeNumber if value.is_string() => say(tree::troubleNumber, Vec::new()),
            Kind::Size(_) => {
                let chosen = positions(&value["column"]);
                hold(&chosen, Holds::Numbers);
                if chosen.is_empty() && value["value"].as_f64().is_none_or(|size| size <= 0.0 || size.fract() != 0.0) {
                    say(tree::troubleSize, Vec::new());
                }
            }
            _ => {}
        }
    }
    let number = |key: &str| filled.get(key).and_then(Value::as_f64);
    let asks = |key: &str| leaf.fields.iter().find(|field| field.key == key).map(|field| field.key);
    for (low, high) in [("lsl", "usl"), ("lower", "upper")] {
        if let (Some(_), Some(field)) = (asks(low), asks(high)) {
            match (number(low), number(high)) {
                (Some(low), Some(high)) if low >= high => found.push(Trouble { field, text: tree::troubleLimits, vars: Vec::new() }),
                (None, None) if low == "lsl" => found.push(Trouble { field: "lsl", text: tree::troubleNoLimit, vars: Vec::new() }),
                _ => {}
            }
        }
    }
    // What drives a result may all be numbers, all be groups, or both.
    let empty = |key: &str| filled.get(key).is_none_or(|value| positions(value).is_empty());
    if let (Some(field), Some(_)) = (asks("continuous"), asks("categorical"))
        && empty("continuous")
        && empty("categorical")
    {
        found.push(Trouble { field, text: tree::troubleNoCause, vars: Vec::new() });
    }
    if number("difference").is_some_and(|difference| difference <= 0.0) {
        found.push(Trouble { field: "difference", text: tree::troubleDifference, vars: Vec::new() });
    }
    found
}

/// The command's own settings for what was filled in, as a recipe writes them: its defaults, then
/// what the leaf sets, then the fields.
fn written(leaf: &Leaf, worksheet: &Worksheet, filled: &Filled) -> Map<String, Value> {
    let mut settings: Map<String, Value> =
        recipe_defaults(leaf.command).into_iter().map(|(key, value)| (key.to_owned(), to_serde(&value))).collect();
    let preset: Value = serde_json::from_str(leaf.preset).unwrap_or_default();
    settings.extend(preset.as_object().cloned().unwrap_or_default());
    let name = |index: usize| json!(column_ref(worksheet, index));
    for field in leaf.fields.iter().filter(|field| !CARDS_OWN.contains(&field.key)) {
        let value = filled.get(field.key).unwrap_or(&Value::Null);
        let value = match field.kind {
            Kind::Column(_) | Kind::Optional(_) => positions(value).first().map_or(Value::Null, |index| name(*index)),
            Kind::One(_) | Kind::Columns(..) => positions(value).into_iter().map(name).collect(),
            Kind::Size(_) => match positions(&value["column"]).first() {
                Some(index) => json!({ "kind": "column", "column": name(*index) }),
                None => json!({ "kind": "number", "value": value["value"] }),
            },
            Kind::Number | Kind::MaybeNumber | Kind::Choice(_) | Kind::Tick(_) => value.clone(),
        };
        settings.insert(field.key.to_owned(), value);
    }
    settings
}

/// The settings of the report card itself, which no analysis takes.
const CARDS_OWN: [&str; 2] = ["difference", "inOrder"];

/// The steps to run, each a command and its settings as `analysis_run` takes them: the analysis,
/// then its report card if it has one. `Err` where the choices break a rule of the command's own.
pub fn steps(leaf: &Leaf, worksheet: &Worksheet, filled: &Filled) -> Result<Vec<(String, Value)>, String> {
    let analysis = json!({ "command": leaf.command, "settings": written(leaf, worksheet, filled) });
    let mut steps = vec![analysis.clone()];
    if let Some(area) = area_of(leaf.command) {
        let mut settings = json!({ "analysis": analysis });
        for key in CARDS_OWN {
            let asked = leaf.fields.iter().any(|field| field.key == key);
            if asked && (key != "difference" || WITH_DIFFERENCE.contains(&leaf.command)) {
                settings[key] = filled.get(key).cloned().unwrap_or(Value::Null);
            }
        }
        steps.push(json!({ "command": area, "settings": settings }));
    }
    steps
        .iter()
        .map(|step| match check_step(&from_serde(step), worksheet) {
            StepCheck::Analysis { id, settings, .. } => Ok((id, to_serde(&settings))),
            other => Err(format!("{other:?}")),
        })
        .collect()
}
