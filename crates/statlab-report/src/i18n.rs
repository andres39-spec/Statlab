//! English and Spanish, translated from v1's `src/i18n/i18n.ts`: every visible string is an
//! `{ en, es }` pair. `strings.rs` is v1's `ui` (`src/i18n/strings.ts`), key for key, with v1's
//! names; `src/i18n/strings.differential.test.ts` holds it to the TypeScript.

pub mod strings;

use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    En,
    Es,
}

/// One piece of interface text in every supported language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Localized {
    pub en: &'static str,
    pub es: &'static str,
}

impl Localized {
    pub fn get(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => self.en,
            Lang::Es => self.es,
        }
    }
}

/// Pick the string for `lang` and fill its `{name}` placeholders from `vars`, in their order.
pub fn translate(text: &Localized, lang: Lang, vars: &[(&str, &str)]) -> String {
    let mut out = text.get(lang).to_owned();
    for (name, value) in vars {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// The singular text for a count of exactly 1, the plural otherwise (the rule English and Spanish
/// share).
pub fn plural(count: f64, one: Localized, other: Localized) -> Localized {
    if count == 1.0 { one } else { other }
}

/// The commands: `i18n.ui`, every string of `ui` as `[key, { en, es }]` in its order, for the
/// differential test.
pub const COMMANDS: &[&str] = &["i18n.ui"];

pub fn run(command: &str, _input: &Value) -> Option<Result<Value, String>> {
    (command == "i18n.ui").then(|| Ok(strings::UI.iter().map(|(key, text)| json!([key, { "en": text.en, "es": text.es }])).collect()))
}
