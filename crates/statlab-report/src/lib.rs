//! StatLab's outputs, translated from v1's TypeScript: charts as lists of shapes that become SVG
//! on screen and in files and vector graphics in PDF reports (`src/charts/`), the result views, the
//! analyses' builders with the Show-code Python, the reports and notebooks, the examples and the
//! file for AI assistants.

// Every text of the explanations is one chain of the commands' lists (`views/plain`), which P11's
// commands take past the compiler's default depth.
#![recursion_limit = "256"]

pub mod assistant;
// P10: the worksheet rows behind a graph's points, for selecting them on screen.
pub mod brush;
pub mod charts;
pub mod commands;
pub mod examples;
pub mod i18n;
pub mod plant_floor;
pub mod scripts;
pub mod simulators;
pub mod views;
pub mod workspace;
pub mod writers;

use serde_json::Value;

/// A part's commands: their names, and what runs them (`None` for a command not its own).
type Part = (&'static [&'static str], fn(&str, &Value) -> Option<Result<Value, String>>);

const PARTS: [Part; 6] = [
    (commands::COMMANDS, commands::run),
    (i18n::COMMANDS, i18n::run),
    (views::commands::COMMANDS, views::commands::run),
    (scripts::commands::COMMANDS, scripts::commands::run),
    (writers::commands::COMMANDS, writers::commands::run),
    (examples::commands::COMMANDS, examples::commands::run),
];

/// Every command, by name.
pub fn commands() -> Vec<&'static str> {
    PARTS.iter().flat_map(|(names, _)| names.iter().copied()).collect()
}

/// Run a command on its JSON input, and give back its JSON output.
pub fn run(command: &str, input: &str) -> Result<String, String> {
    // A lone surrogate, which JavaScript's text can hold, becomes U+FFFD rather than refusing the input.
    let input: Value = serde_json::from_str(&statlab_core::json_text::without_lone_surrogates(input)).map_err(|error| error.to_string())?;
    let output = PARTS.iter().find_map(|(_, run)| run(command, &input)).unwrap_or_else(|| Err(format!("Unknown command: {command}")))?;
    serde_json::to_string(&output).map_err(|error| error.to_string())
}
