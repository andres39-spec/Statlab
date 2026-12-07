//! The builders as commands on JSON, for the differential tests and, until R10 brings the dialogs
//! into Rust, the page.
//!
//! - `build.run`: `{id, settings, worksheet, regional, ranks}` → v1's `analysisRun`, `{script, rust,
//!   fileName, source}`, with the builder's `meta`.
//! - `build.rerun`: `{id, settings, worksheet, regional, ranks}`, the settings as a result saved
//!   them (columns by name) → v1's `rerun`, `{run}`, `{missing}` or `{invalid: true}`.
//!
//! `ranks` gives the browser's text order (`Intl.Collator(undefined, { numeric: true, sensitivity:
//! 'base' })`), which Rust cannot work out alone: each text the builder may sort, with its place in
//! that order, texts the collator holds equal sharing one. Texts it lacks come after those it has, in
//! code-unit order.

use std::cmp::Ordering;
use std::collections::HashMap;

use serde_json::Value;
use statlab_data::regional::{DEFAULT_REGIONAL, Regional};
use statlab_data::worksheet::Worksheet;

use super::analyses::{analysis_run, rerun};

pub const COMMANDS: &[&str] = &["build.run", "build.rerun"];

pub fn run(command: &str, input: &Value) -> Option<Result<Value, String>> {
    if !COMMANDS.contains(&command) {
        return None;
    }
    Some(run_command(command, input))
}

fn run_command(command: &str, input: &Value) -> Result<Value, String> {
    let id = input.get("id").and_then(Value::as_str).ok_or("The input lacks the analysis's id.")?;
    let settings = input.get("settings").ok_or("The input lacks the settings.")?;
    let worksheet: Worksheet = serde_json::from_value(input.get("worksheet").cloned().unwrap_or(Value::Null))
        .map_err(|error| format!("The worksheet: {error}"))?;
    let regional: Regional = match input.get("regional") {
        None | Some(Value::Null) => DEFAULT_REGIONAL,
        Some(value) => serde_json::from_value(value.clone()).map_err(|error| format!("The regional settings: {error}"))?,
    };
    let ranks: HashMap<String, f64> = match input.get("ranks") {
        None | Some(Value::Null) => HashMap::new(),
        Some(value) => serde_json::from_value(value.clone()).map_err(|error| format!("The ranks: {error}"))?,
    };
    let natural = |a: &str, b: &str| match (ranks.get(a), ranks.get(b)) {
        (Some(x), Some(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => a.encode_utf16().cmp(b.encode_utf16()),
    };
    match command {
        "build.run" => analysis_run(id, &worksheet, settings, regional, &natural),
        _ => rerun(id, settings, &worksheet, regional, &natural),
    }
}
