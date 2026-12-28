//! Dialogs that remember (P10): a command's dialog opens with its last settings of this project's
//! session, and a result's **Edit settings…** opens it with that result's own.
//!
//! A dialog's settings are what it already hands `Tool::run`: the JSON a recipe holds, with columns by
//! position. A dialog takes part by making each signal of a choice with [`Tool::start`], naming where
//! the settings keep it, in place of `RwSignal::new`:
//!
//! ```ignore
//! let column = tool.start("column", first);                // a column, -1 for none (null)
//! let level = tool.start("level", "95".to_owned());        // a text box holding a number
//! let size = tool.start("subgroup.value", String::new());  // a field inside another
//! let paired = tool.start_from(false, |saved| Some(saved.get("form")? == "paired"));
//! ```
//!
//! With nothing to start from, both give the default. A dialog that changes the worksheet rather than
//! running an analysis (`Tool::apply`) needs nothing more: its signals' own values are remembered.
//! The end-to-end sweep (`xtask/src/e2e/remember.rs`) names every command whose dialog does not come
//! back with the settings it ran.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Map, Value as Json, json};

use statlab_core::distribution_catalog::{DISTRIBUTION_IDS, DistributionId};
use statlab_data::js::number_to_string;
use statlab_data::json::{Js, to_serde};
use statlab_data::regional::Decimal;
use statlab_data::settings::{Reading, read_settings, shape_of};
use statlab_data::source::{column_ref, find_column};
use statlab_data::worksheet::{ColumnType, Worksheet};

use super::app::App;
use super::tools::Tool;

/// The last settings of a command in this session.
#[derive(Clone)]
pub(crate) enum Remembered {
    /// An analysis's settings, as a recipe holds them, and the kind of each column they name: they
    /// are offered again only while the worksheet has those columns, holding the same kind of data.
    Settings { settings: Js, columns: Vec<(String, ColumnType)> },
    /// The values of the signals of a dialog that changes the worksheet, by their paths, its columns
    /// by name.
    Choices(Json),
}

/// The kind of each column a result's settings name.
fn kinds_of(worksheet: &Worksheet, names: &Js) -> Vec<(String, ColumnType)> {
    let Js::Array(names) = names else { return Vec::new() };
    names
        .iter()
        .filter_map(|name| {
            let Js::String(name) = name else { return None };
            Some((name.clone(), worksheet.columns.get(find_column(worksheet, name)?)?.kind))
        })
        .collect()
}

impl Remembered {
    /// The settings of an analysis that ran: its `source`.
    pub fn of_source(source: &Js, worksheet: &Worksheet) -> Option<Remembered> {
        let columns = kinds_of(worksheet, source.get("columns").unwrap_or(&Js::Null));
        Some(Remembered::Settings { settings: source.get("settings")?.clone(), columns })
    }

    /// What a dialog can start from on this worksheet, or none when its columns have changed.
    fn start(&self, id: &str, worksheet: &Worksheet) -> Option<Json> {
        match self {
            Remembered::Settings { settings, columns } => {
                let same = |(name, kind): &(String, ColumnType)| {
                    find_column(worksheet, name).and_then(|index| worksheet.columns.get(index)).is_some_and(|column| column.kind == *kind)
                };
                columns.iter().all(same).then(|| settings_on(id, settings, worksheet).ok()).flatten()
            }
            Remembered::Choices(values) => placed(values, worksheet),
        }
    }
}

/// The key of a column's name in kept choices.
const COLUMN: &str = "$column";

/// Kept choices with their columns by position, or none when the worksheet lacks one or it now holds
/// another kind of data.
fn placed(values: &Json, worksheet: &Worksheet) -> Option<Json> {
    match values {
        Json::Object(fields) => match fields.get(COLUMN).and_then(Json::as_str) {
            Some(name) => {
                let index = find_column(worksheet, name)?;
                let kind = fields.get("kind").and_then(|kind| ColumnType::read(kind, Decimal::Point));
                (worksheet.columns.get(index).map(|column| column.kind) == kind).then(|| json!(index))
            }
            None => {
                let fields: Option<Map<String, Json>> =
                    fields.iter().map(|(key, value)| Some((key.clone(), placed(value, worksheet)?))).collect();
                fields.map(Json::Object)
            }
        },
        Json::Array(items) => items.iter().map(|item| placed(item, worksheet)).collect::<Option<Vec<_>>>().map(Json::Array),
        other => Some(other.clone()),
    }
}

/// A result's settings with its columns by position on this worksheet, as its dialog takes them; or
/// the columns the worksheet lacks (none when the settings are not ones this StatLab reads).
fn settings_on(id: &str, settings: &Js, worksheet: &Worksheet) -> Result<Json, Vec<String>> {
    match read_settings(id, settings, worksheet) {
        Reading::Settings(settings) => Ok(to_serde(&settings)),
        Reading::Wrong { missing, .. } => Err(missing),
    }
}

/// What a dialog opens with.
#[derive(Clone, Default)]
pub(crate) struct Start {
    /// The settings its signals start from; none for the defaults.
    pub settings: Option<Json>,
    /// The result whose settings it edits.
    pub edits: Option<String>,
    /// The columns the edited result reads that the worksheet no longer has.
    pub missing: Vec<String>,
    /// Whether the edited result's settings could not be read here, so it starts from the defaults.
    pub unread: bool,
}

/// What opening command `id` from the menus starts from: its last settings, if they still fit.
pub(crate) fn last(app: App, id: &str) -> Start {
    let worksheet = app.worksheet();
    let settings = if app.preferences.with_untracked(|preferences| preferences.remember) {
        app.remembered.with_value(|all| all.get(id).and_then(|kept| kept.start(id, &worksheet)))
    } else {
        None
    };
    Start { settings, ..Start::default() }
}

/// Opens the dialog of the analysis that gave this result, filled with the result's settings.
pub(crate) fn edit(app: App, entry: &str) {
    let found = app
        .output
        .with_untracked(|output| output.entries.iter().find(|each| statlab_data::json::text(each.get("id")) == Some(entry)).cloned());
    let Some(found) = found else { return };
    let (Some(id), Some(settings)) = (statlab_data::json::text(found.get("analysis")), found.get("source").and_then(|s| s.get("settings")))
    else {
        return;
    };
    let read = settings_on(id, settings, &app.worksheet());
    let edits = Some(entry.to_owned());
    let start = match read {
        Ok(settings) => Start { settings: Some(settings), edits, ..Start::default() },
        Err(missing) => Start { edits, missing, unread: true, ..Start::default() },
    };
    super::tools::open_from(app, id, start);
}

/// Whether a command's dialog can be opened on a result's settings.
pub(crate) fn editable(id: &str) -> bool {
    shape_of(id).is_some() && super::tools::has_dialog(id)
}

// ---- Values a signal keeps ----------------------------------------------------------------------

/// A value a dialog's signal holds, read from settings and written for the dialogs that keep their
/// choices.
pub(crate) trait Kept: Clone + Send + Sync + 'static {
    /// The value the settings give, or none when they give another kind.
    fn read(saved: &Json, decimal: Decimal) -> Option<Self>;
    fn write(&self) -> Json;
}

impl Kept for bool {
    fn read(saved: &Json, _: Decimal) -> Option<bool> {
        saved.as_bool()
    }
    fn write(&self) -> Json {
        json!(self)
    }
}

impl Kept for f64 {
    fn read(saved: &Json, _: Decimal) -> Option<f64> {
        saved.as_f64()
    }
    fn write(&self) -> Json {
        json!(self)
    }
}

/// A column by its position, -1 for none, which settings may also write as null.
impl Kept for i64 {
    fn read(saved: &Json, _: Decimal) -> Option<i64> {
        if saved.is_null() { Some(-1) } else { saved.as_f64().map(|x| x as i64) }
    }
    fn write(&self) -> Json {
        json!(self)
    }
}

impl Kept for usize {
    fn read(saved: &Json, _: Decimal) -> Option<usize> {
        saved.as_f64().filter(|x| *x >= 0.0).map(|x| x as usize)
    }
    fn write(&self) -> Json {
        json!(self)
    }
}

impl Kept for u8 {
    fn read(saved: &Json, _: Decimal) -> Option<u8> {
        saved.as_f64().filter(|x| (0.0..256.0).contains(x)).map(|x| x as u8)
    }
    fn write(&self) -> Json {
        json!(self)
    }
}

impl<T: Kept> Kept for Vec<T> {
    fn read(saved: &Json, decimal: Decimal) -> Option<Vec<T>> {
        // A list that may be left out is null then.
        if saved.is_null() {
            return Some(Vec::new());
        }
        saved.as_array()?.iter().map(|item| T::read(item, decimal)).collect()
    }
    fn write(&self) -> Json {
        Json::Array(self.iter().map(Kept::write).collect())
    }
}

/// A text box: text as it is, a number as this region writes it, and a list of
/// numbers apart by semicolons, `*` for one left out, as the boxes that take several read them.
impl Kept for String {
    fn read(saved: &Json, decimal: Decimal) -> Option<String> {
        match saved {
            // Left blank, or a box the settings had no use for: as the dialog starts.
            Json::Null => None,
            Json::String(text) => Some(text.clone()),
            Json::Number(_) => Some(number_words(saved.as_f64()?, decimal)),
            Json::Array(items) => {
                let texts: Option<Vec<String>> = items
                    .iter()
                    .map(|item| match item {
                        Json::Null => Some("*".to_owned()),
                        Json::Number(_) => Some(number_words(item.as_f64()?, decimal)),
                        Json::String(text) => Some(text.clone()),
                        _ => None,
                    })
                    .collect();
                Some(texts?.join("; "))
            }
            _ => None,
        }
    }
    fn write(&self) -> Json {
        json!(self)
    }
}

/// One of a dialog's fixed words (a method, a layout).
impl Kept for &'static str {
    fn read(saved: &Json, _: Decimal) -> Option<&'static str> {
        saved.as_str().map(interned)
    }
    fn write(&self) -> Json {
        json!(self)
    }
}

/// Choices held as an enum rather than a word, for the dialogs that write new columns.
macro_rules! kept_enum {
    ($type:ty: $($value:ident),+) => {
        impl Kept for $type {
            fn read(saved: &Json, _: Decimal) -> Option<$type> {
                match saved.as_str()? {
                    $(stringify!($value) => Some(<$type>::$value),)+
                    _ => None,
                }
            }
            fn write(&self) -> Json {
                match self {
                    $(<$type>::$value => json!(stringify!($value)),)+
                }
            }
        }
    };
}
kept_enum!(statlab_data::gage_worksheet::RunOrder: WithinOperators, All, Standard);
kept_enum!(ColumnType: Numeric, Text, Date);
kept_enum!(super::calc_tools::Mode: Pdf, Cdf, Inv);
kept_enum!(super::doe_dialogs::Surface: Composite, BoxBehnken);
kept_enum!(super::doe_dialogs::AlphaChoice: Rotatable, Orthogonal, FaceCentered, Custom);
kept_enum!(super::mixture_dialogs::Design: Lattice, Centroid, Extreme);

impl Kept for DistributionId {
    fn read(saved: &Json, _: Decimal) -> Option<Self> {
        let id = saved.as_str()?;
        DISTRIBUTION_IDS.into_iter().find(|each| each.as_str() == id)
    }
    fn write(&self) -> Json {
        json!(self.as_str())
    }
}

/// A rule of Recode: what is replaced and by what.
impl Kept for (String, String) {
    fn read(saved: &Json, decimal: Decimal) -> Option<Self> {
        let [from, to] = saved.as_array()?.as_slice() else { return None };
        Some((String::read(from, decimal)?, String::read(to, decimal)?))
    }
    fn write(&self) -> Json {
        json!([self.0, self.1])
    }
}

/// A word for as long as the page lives, each kept once: the words are the few choices settings name.
pub(crate) fn interned(word: &str) -> &'static str {
    thread_local! {
        static WORDS: RefCell<HashSet<&'static str>> = RefCell::default();
    }
    WORDS.with_borrow_mut(|words| match words.get(word) {
        Some(word) => word,
        None => {
            let kept: &'static str = Box::leak(word.to_owned().into_boxed_str());
            words.insert(kept);
            kept
        }
    })
}

/// A number as a text box of this region holds it.
pub(crate) fn number_words(value: f64, decimal: Decimal) -> String {
    let text = number_to_string(value);
    if decimal == Decimal::Comma { text.replace('.', ",") } else { text }
}

/// The value at `path` in settings: a key as it is, else its parts by the dots.
pub(crate) fn at<'a>(settings: &'a Json, path: &str) -> Option<&'a Json> {
    settings.get(path).or_else(|| {
        path.split('.').try_fold(settings, |value, part| match value {
            Json::Array(items) => items.get(part.parse::<usize>().ok()?),
            value => value.get(part),
        })
    })
}

/// Whether settings give something at `path`: not null, no column (-1) and no empty list.
pub(crate) fn given(settings: &Json, path: &str) -> bool {
    match at(settings, path) {
        None | Some(Json::Null) => false,
        Some(Json::Array(items)) => !items.is_empty(),
        Some(value) => value.as_f64() != Some(-1.0),
    }
}

/// The word a dialog's choice takes from whether the settings hold something: `yes` or `no`.
pub(crate) fn either(yes: bool, if_so: &'static str, if_not: &'static str) -> Option<&'static str> {
    Some(if yes { if_so } else { if_not })
}

/// A dialog's signals by path, each with what gives its value now, for the dialogs that keep their
/// choices rather than settings.
pub(crate) type Choices = Rc<RefCell<Vec<(String, Box<dyn Fn() -> Json>)>>>;

pub(crate) fn choices_now(choices: &Choices) -> Json {
    Json::Object(choices.borrow().iter().map(|(path, value)| (path.clone(), value())).collect::<Map<_, _>>())
}

impl Tool {
    /// The settings the dialog starts from, when it was opened with some.
    pub fn saved(self) -> Option<Rc<Json>> {
        self.start.get_value()
    }

    /// Whether the dialog starts from settings rather than its defaults: an effect that fills a
    /// field from another choice leaves it as it was saved the first time it runs.
    pub fn restored(self) -> bool {
        self.start.with_value(Option::is_some)
    }

    /// The signal of a choice kept at `path` in the settings, starting from what they say, else from
    /// `default` (or the user's own default, for a confidence level).
    pub fn start<T: Kept>(self, path: impl AsRef<str>, default: T) -> RwSignal<T> {
        let (path, decimal) = (path.as_ref(), self.regional.decimal);
        let saved = self.start.with_value(|saved| at(saved.as_ref()?, path).and_then(|value| T::read(value, decimal)));
        self.keep(path, saved.unwrap_or_else(|| self.preferred_level(path, default)))
    }

    /// The default confidence level the user prefers, in place of a dialog's 95%.
    fn preferred_level<T: Kept>(self, path: &str, default: T) -> T {
        if !matches!(path.rsplit('.').next(), Some("level" | "confidence")) {
            return default;
        }
        let level = self.app.preferences.with_untracked(|preferences| preferences.level);
        let preferred = match default.write() {
            Json::String(text) if text == "95" => json!(level),
            Json::Number(x) if x.as_f64() == Some(95.0) => json!(level),
            Json::Number(x) if x.as_f64() == Some(0.95) => json!(level / 100.0),
            _ => return default,
        };
        T::read(&preferred, self.regional.decimal).unwrap_or(default)
    }

    /// `start` for a column a dialog that changes the worksheet works on: it is remembered by name.
    pub fn start_column(self, path: &str, default: i64) -> RwSignal<i64> {
        let signal = self.start(path, default);
        self.keep_as(path, move || signal.try_get_untracked().map_or(Json::Null, |index| self.named(index)));
        signal
    }

    /// `start_column` for several columns.
    pub fn start_columns(self, path: &str, default: Vec<usize>) -> RwSignal<Vec<usize>> {
        let signal = self.start(path, default);
        self.keep_as(path, move || {
            Json::Array(signal.try_get_untracked().unwrap_or_default().iter().map(|&index| self.named(index as i64)).collect())
        });
        signal
    }

    /// A column by its name and kind on the dialog's worksheet, as `Remembered::Choices` keeps it.
    fn named(self, index: i64) -> Json {
        let sheet = self.worksheet();
        let column = usize::try_from(index).ok().and_then(|index| Some((index, sheet.worksheet.columns.get(index)?.kind)));
        column.map_or(json!(index), |(index, kind)| json!({ COLUMN: column_ref(&sheet.worksheet, index), "kind": kind.write() }))
    }

    /// `start` for a choice the settings hold in another form: `read` gives it from all of them.
    pub fn start_from<T: Send + Sync + 'static>(self, default: T, read: impl FnOnce(&Json) -> Option<T>) -> RwSignal<T> {
        let saved = self.start.with_value(|saved| read(saved.as_ref()?));
        RwSignal::new(saved.unwrap_or(default))
    }

    /// A text box of a number the settings hold divided by `scale` (a percentage kept as a fraction).
    pub fn start_scaled(self, path: impl AsRef<str>, default: String, scale: f64) -> RwSignal<String> {
        let decimal = self.regional.decimal;
        self.start_from(default, |saved| match at(saved, path.as_ref())? {
            Json::Null => None,
            value => {
                let scaled = value.as_f64()? * scale;
                Some(number_words(statlab_data::js::number(&statlab_data::js::to_precision(scaled, 14)), decimal))
            }
        })
    }

    /// The tests for special causes a chart's dialog ticks first, of those the chart has.
    pub fn usual_tests(self, available: &[u8]) -> Vec<u8> {
        self.app.preferences.with_untracked(|preferences| preferences.tests_among(available))
    }

    /// The confidence level, in percent, that a dialog's text box offers first.
    pub fn usual_level(self) -> String {
        self.preferred_level("level", "95".to_owned())
    }

    /// The text box of a confidence level in percent, which settings may keep as a fraction: the one
    /// saved, else the user's default.
    pub fn start_level(self, path: impl AsRef<str>) -> RwSignal<String> {
        let path = path.as_ref();
        let saved = self.start.with_value(|saved| at(saved.as_ref()?, path)?.as_f64());
        self.start_scaled(path, self.usual_level(), if saved.is_some_and(|level| level < 1.0) { 100.0 } else { 1.0 })
    }

    /// A number as a text box of this dialog holds it.
    pub fn number_words(self, value: f64) -> String {
        number_words(value, self.regional.decimal)
    }

    fn keep<T: Kept>(self, path: &str, value: T) -> RwSignal<T> {
        let signal = RwSignal::new(value);
        self.keep_as(path, move || signal.try_get_untracked().map_or(Json::Null, |value| value.write()));
        signal
    }

    /// Remember a choice at `path` as `write` gives it; a later one at the same path replaces it.
    fn keep_as(self, path: &str, write: impl Fn() -> Json + 'static) {
        self.choices.with_value(|choices| choices.borrow_mut().push((path.to_owned(), Box::new(write))));
    }

    /// Remember the choices of a dialog that writes new columns.
    pub(super) fn remember_choices(self, id: &'static str) {
        let values = self.choices.with_value(choices_now);
        self.app.remembered.update_value(|all| _ = all.insert(id, Remembered::Choices(values)));
    }
}

/// Remember the settings an analysis ran with.
pub(crate) fn remember_run(app: App, id: &'static str, source: &Js) {
    if let Some(kept) = Remembered::of_source(source, &app.worksheet()) {
        app.remembered.update_value(|all| _ = all.insert(id, kept));
    }
}
