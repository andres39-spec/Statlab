//! The user's preferences (P10), kept in this browser under one key as JSON: what the interface
//! looks like and what the dialogs offer first. The pure half, with native tests; the dialog is
//! `ui/preferences_dialog.rs`. The language and the author's name keep the keys they already had.
//!
//! A preference changes what a dialog offers, never a saved result or a recipe. Whatever the
//! browser hands back is read field by field, so a damaged or a newer record only loses the fields
//! this version cannot read.

use serde_json::{Map, Value, json};
use statlab_data::regional::{DateOrder, Decimal, Regional};

/// Where the browser keeps them.
#[cfg(any(feature = "ui", feature = "first"))]
pub(crate) const STORAGE_KEY: &str = "statlab.preferences";

/// Follow the system's light or dark mode, or keep to one.
pub(crate) const THEMES: [&str; 3] = ["system", "light", "dark"];
/// The interface's text sizes, in percent.
pub(crate) const TEXT_SIZES: [u32; 3] = [100, 115, 130];
/// The confidence levels a dialog can offer first, in percent.
pub(crate) const LEVELS: [f64; 3] = [90.0, 95.0, 99.0];
/// Paper sizes for reports; `auto` goes by the region.
pub(crate) const PAPERS: [&str; 3] = ["auto", "letter", "a4"];

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Preferences {
    pub theme: &'static str,
    pub text_size: u32,
    /// How numbers and dates are written; none follows the browser's region.
    pub decimal: Option<Decimal>,
    pub date_order: Option<DateOrder>,
    /// The confidence level dialogs offer, in percent.
    pub level: f64,
    /// The tests for special causes ticked when a control chart's dialog opens.
    pub tests: Vec<u8>,
    /// Whether a dialog opens with its last settings of the session.
    pub remember: bool,
    /// The paper of a new project's reports.
    pub paper: &'static str,
    /// Whether the welcome page shows each time StatLab opens (the page's own script reads this one
    /// too, `start_js` in xtask's `build.rs`, before the page is drawn).
    pub welcome: bool,
}

impl Default for Preferences {
    fn default() -> Preferences {
        Preferences {
            theme: "system",
            text_size: 100,
            decimal: None,
            date_order: None,
            level: 95.0,
            tests: vec![1],
            remember: true,
            paper: "auto",
            welcome: true,
        }
    }
}

fn one_of(value: Option<&Value>, list: &[&'static str], default: &'static str) -> &'static str {
    value.and_then(Value::as_str).and_then(|word| list.iter().copied().find(|each| *each == word)).unwrap_or(default)
}

impl Preferences {
    /// The preferences a stored text holds: each field that is missing or wrong takes its default.
    pub fn read(text: &str) -> Preferences {
        let usual = Preferences::default();
        let Ok(Value::Object(saved)) = serde_json::from_str::<Value>(text) else { return usual };
        let get = |key: &str| saved.get(key);
        let tests = get("tests").and_then(Value::as_array).map(|tests| {
            let mut tests: Vec<u8> =
                tests.iter().filter_map(Value::as_u64).filter(|test| (1..=8).contains(test)).map(|test| test as u8).collect();
            tests.sort_unstable();
            tests.dedup();
            tests
        });
        Preferences {
            theme: one_of(get("theme"), &THEMES, usual.theme),
            text_size: get("textSize")
                .and_then(Value::as_u64)
                .and_then(|size| TEXT_SIZES.into_iter().find(|each| u64::from(*each) == size))
                .unwrap_or(usual.text_size),
            decimal: get("decimal").and_then(|value| serde_json::from_value(value.clone()).ok()),
            date_order: get("dateOrder").and_then(|value| serde_json::from_value(value.clone()).ok()),
            level: get("level").and_then(Value::as_f64).filter(|level| LEVELS.contains(level)).unwrap_or(usual.level),
            tests: tests.unwrap_or(usual.tests),
            remember: get("remember").and_then(Value::as_bool).unwrap_or(usual.remember),
            paper: one_of(get("paper"), &PAPERS, usual.paper),
            welcome: get("welcome").and_then(Value::as_bool).unwrap_or(usual.welcome),
        }
    }

    /// The text to store: only what differs from the defaults, so a default improved later reaches
    /// whoever never chose; none when nothing does.
    pub fn write(&self) -> Option<String> {
        let usual = Preferences::default();
        let mut out = Map::new();
        let mut put = |key: &str, differs: bool, value: Value| {
            if differs {
                out.insert(key.to_owned(), value);
            }
        };
        put("theme", self.theme != usual.theme, json!(self.theme));
        put("textSize", self.text_size != usual.text_size, json!(self.text_size));
        put("decimal", self.decimal.is_some(), json!(self.decimal));
        put("dateOrder", self.date_order.is_some(), json!(self.date_order));
        put("level", self.level != usual.level, json!(self.level));
        put("tests", self.tests != usual.tests, json!(self.tests));
        put("remember", self.remember != usual.remember, json!(self.remember));
        put("paper", self.paper != usual.paper, json!(self.paper));
        put("welcome", self.welcome != usual.welcome, json!(self.welcome));
        (!out.is_empty()).then(|| Value::Object(out).to_string())
    }

    /// How numbers and dates are written, given the browser's own way.
    pub fn regional(&self, browser: Regional) -> Regional {
        Regional { decimal: self.decimal.unwrap_or(browser.decimal), date_order: self.date_order.unwrap_or(browser.date_order) }
    }

    /// The preferred tests among those a chart has.
    pub fn tests_among(&self, available: &[u8]) -> Vec<u8> {
        self.tests.iter().copied().filter(|test| available.contains(test)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use statlab_data::regional::DEFAULT_REGIONAL;

    #[test]
    fn what_is_written_reads_back() {
        let chosen = Preferences {
            theme: "dark",
            text_size: 130,
            decimal: Some(Decimal::Comma),
            date_order: Some(DateOrder::Ymd),
            level: 99.0,
            tests: vec![1, 2, 5],
            remember: false,
            paper: "a4",
            welcome: false,
        };
        assert_eq!(Preferences::read(&chosen.write().unwrap()), chosen);
        assert_eq!(Preferences::default().write(), None);
        let one = Preferences { level: 90.0, ..Preferences::default() };
        assert_eq!(one.write().as_deref(), Some(r#"{"level":90.0}"#));
    }

    #[test]
    fn no_tests_at_all_is_a_choice() {
        let none = Preferences { tests: vec![], ..Preferences::default() };
        assert_eq!(Preferences::read(&none.write().unwrap()).tests, Vec::<u8>::new());
    }

    #[test]
    fn damaged_content_only_loses_what_is_damaged() {
        for text in ["", "null", "[]", "3", "{", "\"dark\"", "{\"theme\": \"dark\""] {
            assert_eq!(Preferences::read(text), Preferences::default(), "{text}");
        }
        let read = Preferences::read(
            r#"{"theme":"neon","textSize":1e9,"decimal":";","dateOrder":7,"level":"95","tests":[9,2,"x",2,1,-1],"remember":"no","paper":["a4"],"newer":1}"#,
        );
        assert_eq!(read, Preferences { tests: vec![1, 2], ..Preferences::default() });
        let read = Preferences::read(r#"{"theme":"dark","level":94,"paper":"letter"}"#);
        assert_eq!(read, Preferences { theme: "dark", paper: "letter", ..Preferences::default() });
    }

    #[test]
    fn the_browser_decides_what_the_user_left() {
        let comma = Preferences { decimal: Some(Decimal::Comma), ..Preferences::default() };
        assert_eq!(comma.regional(DEFAULT_REGIONAL), Regional { decimal: Decimal::Comma, date_order: DateOrder::Mdy });
        assert_eq!(Preferences::default().regional(DEFAULT_REGIONAL), DEFAULT_REGIONAL);
        assert_eq!(Preferences { tests: vec![1, 2, 7], ..Preferences::default() }.tests_among(&[1, 2, 3, 4]), vec![1, 2]);
    }
}
