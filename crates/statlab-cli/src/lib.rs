//! StatLab's command line, translated from v1's TypeScript (`src/node/cli.ts`, `cliArgs.ts`,
//! `cliData.ts`, `mcp.ts` and `src/i18n/cliStrings.ts`): `statlab run` runs a recipe on a data file
//! (or on the data it brings) and writes the report, `statlab check` checks a recipe against the
//! data without running it, `statlab ai-file` writes the file for AI assistants, and `statlab mcp`
//! offers the same to an AI app as an MCP server. Every step goes through the app's own code: the
//! recipe checks of File › Run recipe (`statlab_data`), the analyses' builders and the report
//! writers (`statlab_report`) and the Rust engine (`statlab_engine`), which takes the place of v1's
//! Python, so nothing is downloaded.
//!
//! What it touches outside itself is an [`Io`]: the native program's (`native`, for Windows, macOS
//! and Linux) or Node's, for the npx package (statlab-web's `cli` feature).

pub mod args;
pub mod cli;
pub mod data;
pub mod locale;
mod locale_data;
pub mod mcp;
#[cfg(not(target_family = "wasm"))]
pub mod native;
mod paths;
pub use statlab_report::examples::recipe_texts as texts;
pub mod words;

use std::cmp::Ordering;

use statlab_data::regional::Regional;

mod site {
    include!(concat!(env!("OUT_DIR"), "/site.rs"));
    include!("learn_links.rs");
}

/// The commit the command line was built from (v1's `__APP_COMMIT__`).
pub const BUILD: &str = site::BUILD;

/// The command line's version: in `statlab --version`, the MCP server's `serverInfo` and the
/// package the site publishes (`cargo xtask build` names the package by it, and xtask's repo
/// checks hold the guide, the Learn article and the plugin to it). Raise it whenever the command line changes: npx keeps the copy it first downloaded from
/// an address, so each version's address carries its number.
pub const CLI_VERSION: &str = "2.4.0";

/// This version's package, which `npx -y <address>` runs; the site keeps only the current one.
pub fn cli_tarball() -> String {
    format!("https://statlab.cc/cli/statlab-{CLI_VERSION}.tgz")
}

/// A text order, as `Intl.Collator` with numeric order gives it (see `locale::natural_compare`).
pub type NaturalOrder = Box<dyn Fn(&str, &str) -> Ordering>;

/// Everything the command line touches outside itself (v1's `CliIo`).
pub trait Io {
    /// The folder relative paths start from.
    fn cwd(&self) -> String;
    /// The system's locale, such as en-US: the starting point for --lang, --locale and --paper.
    fn locale(&self) -> String;
    /// Now, in milliseconds since 1970.
    fn now(&self) -> f64;
    /// The local time's offset from UTC at `time`, in minutes east (`-getTimezoneOffset()`).
    fn time_zone_offset(&self, time: f64) -> f64;
    /// `path.resolve(cwd, file)`: where a file named on the command line is.
    fn resolve(&self, file: &str) -> String;
    fn read_file(&mut self, path: &str) -> Result<Vec<u8>, String>;
    /// Write a file, making its folder if needed.
    fn write_file(&mut self, path: &str, data: &[u8]) -> Result<(), String>;
    /// A line for the terminal's output, and one for its errors.
    fn out(&mut self, line: &str);
    fn err(&mut self, line: &str);
    /// The next line on standard input, for `statlab mcp`; `None` once it closes.
    fn read_line(&mut self) -> Option<String>;
    /// `regionalFor(locale)`: how a locale writes numbers and dates.
    fn regional_for(&self, locale: &str) -> Regional;
    /// Whether `Intl.getCanonicalLocales` takes a tag.
    fn valid_locale(&self, tag: &str) -> bool;
    /// The text order the analyses sort groups by.
    fn natural_order(&self) -> NaturalOrder;
    /// A new output entry's id (v1's `newEntryId`: random).
    fn new_entry_id(&mut self) -> String;
    /// `path.basename(file)`, by the platform's rules (Windows takes `\` and `C:` too).
    fn basename(&self, file: &str) -> String {
        paths::basename(file, cfg!(windows)).to_owned()
    }
    /// `path.extname(file)`, by the platform's rules.
    fn extname(&self, file: &str) -> String {
        paths::extname(file, cfg!(windows)).to_owned()
    }
}

/// `learnLink(tool, lang)`: the Learn article about a menu tool, in the language, or else in English.
pub fn learn_link(tool: &str, lang: statlab_report::i18n::Lang) -> Option<statlab_report::writers::document::LearnLink> {
    let code = lang_code(lang);
    let find = |code: &str| site::LEARN.iter().find(|(id, at, ..)| *id == tool && *at == code);
    find(code)
        .or_else(|| find("en"))
        .map(|(_, _, path, title, _)| statlab_report::writers::document::LearnLink { path: (*path).to_owned(), title: (*title).to_owned() })
}

/// `learnSummaries[tool]?.[lang]`: a tool's Learn article and its description, for the file for AI
/// assistants (no English stand-in, as in v1).
pub fn learn_summary(tool: &str, lang: statlab_report::i18n::Lang) -> Option<statlab_report::examples::ai_file::LearnSummary> {
    let code = lang_code(lang);
    site::LEARN.iter().find(|(id, at, ..)| *id == tool && *at == code).map(|(_, _, path, _, description)| {
        statlab_report::examples::ai_file::LearnSummary { path: (*path).to_owned(), description: (*description).to_owned() }
    })
}

pub fn lang_code(lang: statlab_report::i18n::Lang) -> &'static str {
    match lang {
        statlab_report::i18n::Lang::En => "en",
        statlab_report::i18n::Lang::Es => "es",
    }
}

pub use cli::run_cli;
