//! What an example project is made of (v1's `src/examples/example.ts`): its data, as columns named
//! in each language, and its story, as notes and analyses in the order they appear in the Output
//! pane. The site's build runs every analysis (`build.rs`) and publishes each example as a project
//! file and a report.

use statlab_data::json::Js;
use statlab_data::worksheet::{CellValue, ColumnType, Value};

use crate::i18n::{Lang, Localized};

/// A column's name in the example's language, by the key the example gives it.
pub type ColumnName<'a> = dyn Fn(&str) -> String + 'a;

/// A column's values: the same in both languages, or each language's own (text such as defect names).
pub enum ColumnValues {
    Same(Vec<CellValue>),
    ByLang(Box<dyn Fn(Lang) -> Vec<CellValue>>),
}

pub struct ExampleColumn {
    pub key: &'static str,
    pub name: Localized,
    pub kind: ColumnType,
    pub values: Option<ColumnValues>,
    /// A Calc › Calculator formula that makes the column from the others, logged as the app logs it.
    pub formula: Option<Formula>,
}

/// A calculated column's formula, with the example's column names in a language.
pub type Formula = Box<dyn Fn(&ColumnName) -> String>;

/// A step's settings, with the example's column names in a language.
pub type StepSettings = Box<dyn Fn(&ColumnName, Lang) -> Js>;

pub enum ExampleItem {
    Note(Localized),
    /// Where the Calc › Calculator message for a formula column goes in the log.
    Calculation(&'static str),
    Step {
        command: &'static str,
        settings: StepSettings,
    },
}

pub struct Example {
    pub id: &'static str,
    /// The published files' name, without extension, in each language.
    pub file: Localized,
    pub title: Localized,
    /// Two or three sentences: the story and what it shows.
    pub summary: Localized,
    pub columns: Vec<ExampleColumn>,
    pub items: Vec<ExampleItem>,
    /// Numbers the notes take from the story rather than from a result, such as a specification
    /// limit or a cost, written as the notes write them. Every other number a note quotes must be
    /// one that a result shows (`src/node/examples.python.test.ts`), so the notes cannot drift from
    /// the results.
    pub givens: &'static [&'static str],
}

pub const fn note(en: &'static str, es: &'static str) -> ExampleItem {
    ExampleItem::Note(Localized { en, es })
}

pub fn calculation(column: &'static str) -> ExampleItem {
    ExampleItem::Calculation(column)
}

pub fn step(command: &'static str, settings: impl Fn(&ColumnName, Lang) -> Js + 'static) -> ExampleItem {
    ExampleItem::Step { command, settings: Box::new(settings) }
}

/// The file extensions an example is published with.
pub const EXTENSIONS: [&str; 3] = [".statlab", ".pdf", ".html"];

/// `examplePath`: where an example's files are published, from the site's root.
pub fn example_path(file: Localized, lang: Lang, extension: &str) -> String {
    format!("/examples/{}/{}{extension}", lang_code(lang), file.get(lang))
}

pub fn lang_code(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "en",
        Lang::Es => "es",
    }
}

// ---- Settings as JSON: the TypeScript writes them as object literals ----

/// An object with these fields, in this order.
pub fn object<const N: usize>(fields: [(&str, Js); N]) -> Js {
    Js::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

pub fn text(value: impl Into<String>) -> Js {
    Js::String(value.into())
}

pub fn number(value: f64) -> Js {
    Js::Number(value)
}

pub fn list(items: impl IntoIterator<Item = Js>) -> Js {
    Js::Array(items.into_iter().collect())
}

/// A list of column names.
pub fn names<const N: usize>(column: &ColumnName, keys: [&str; N]) -> Js {
    list(keys.map(|key| text(column(key))))
}

/// Numbers as cells.
pub fn number_cells(values: impl IntoIterator<Item = f64>) -> Vec<CellValue> {
    values.into_iter().map(|value| Some(Value::Number(value))).collect()
}

/// Text as cells.
pub fn text_cells<S: Into<String>>(values: impl IntoIterator<Item = S>) -> Vec<CellValue> {
    values.into_iter().map(|value| Some(Value::Text(value.into()))).collect()
}
