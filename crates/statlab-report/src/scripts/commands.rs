//! The builders, readers and step runner as commands on JSON, as v1's differential tests and, until
//! R10 brought the dialogs into Rust, the page called them.
//!
//! - `build.run`: `{id, settings, worksheet, regional, ranks}` → v1's `analysisRun`, `{script, rust,
//!   fileName, source}`, with the builder's `meta`.
//! - `build.rerun`: the same, with the settings as a result saved them (columns by name) → v1's
//!   `rerun`, `{run}`, `{missing}` or `{invalid: true}`.
//! - `build.read`: the same as `build.run`, and `value`, the engine's output as JSON text →
//!   `{result}`, v1's `run.read(value)` as JSON text, or null.
//! - `build.entry`: the same, `output`, `{value}` or `{error}` for what the engine gave, and `entryId`, `now`
//!   and `author` → `{entry}`, v1's `runAnalysisEntry` as JSON text.
//! - `build.steps`: `{steps, worksheet, regional, ranks, outputs, ids, now, author}`, the recipe's
//!   steps checked against the worksheet and run with the engine's outputs (each `{value}` or
//!   `{error}`, in order) → `{entries}`, v1's `runSteps` as JSON text.
//!
//! Results and entries come back as JSON text, since they go into project files as they are and
//! JSON text keeps their fields in v1's order. The engine's output comes in as text for the same
//! reason, and so that numbers JSON cannot write, such as 1e400, read as `JSON.parse` reads them.
//!
//! `ranks` gives the browser's text order (`Intl.Collator(undefined, { numeric: true, sensitivity:
//! 'base' })`), which Rust cannot work out alone: each text the builder may sort, with its place in
//! that order, texts the collator holds equal sharing one. Texts it lacks come after those it has, in
//! code-unit order.

use std::cmp::Ordering;
use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_data::json::{self, Js, from_serde};
use statlab_data::recipe::check_steps;
use statlab_data::regional::{DEFAULT_REGIONAL, Regional};
use statlab_data::worksheet::Worksheet;

use super::analyses::{AnalysisRun, Rerun, analysis_run, rerun};
use super::steps::{StepRunOptions, run_analysis_entry, run_steps};

pub const COMMANDS: &[&str] = &["build.run", "build.rerun", "build.read", "build.entry", "build.steps"];

pub fn run(command: &str, input: &Value) -> Option<Result<Value, String>> {
    if !COMMANDS.contains(&command) {
        return None;
    }
    Some(run_command(command, input))
}

/// The browser's text order from `ranks`.
pub fn natural_order(ranks: &HashMap<String, f64>) -> impl Fn(&str, &str) -> Ordering + '_ {
    |a: &str, b: &str| match (ranks.get(a), ranks.get(b)) {
        (Some(x), Some(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => a.encode_utf16().cmp(b.encode_utf16()),
    }
}

fn parse<T: for<'de> Deserialize<'de>>(input: &Value, key: &str, missing: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    match input.get(key) {
        None | Some(Value::Null) => missing(),
        Some(value) => serde_json::from_value(value.clone()).map_err(|error| format!("The {key}: {error}")),
    }
}

/// What the engine gave for one run: its output as JSON text, or the error it stopped with.
#[derive(Deserialize)]
pub struct EngineOutput {
    pub value: Option<String>,
    pub error: Option<String>,
}

impl EngineOutput {
    /// The output, or the error; an output that is not JSON stops the command.
    pub fn outcome(&self) -> Result<Result<Js, String>, String> {
        match (&self.value, &self.error) {
            (Some(text), _) => json::parse(text).map(Ok).map_err(|error| format!("The engine's output: {error}")),
            (None, Some(error)) => Ok(Err(error.clone())),
            (None, None) => Err("An engine output has neither value nor error.".to_owned()),
        }
    }
}

fn run_command(command: &str, input: &Value) -> Result<Value, String> {
    let worksheet: Worksheet = parse(input, "worksheet", || Err("The input lacks the worksheet.".to_owned()))?;
    let regional: Regional = parse(input, "regional", || Ok(DEFAULT_REGIONAL))?;
    let ranks: HashMap<String, f64> = parse(input, "ranks", || Ok(HashMap::new()))?;
    let natural = natural_order(&ranks);
    if command == "build.steps" {
        let steps: Vec<Value> = parse(input, "steps", || Err("The input lacks the steps.".to_owned()))?;
        let steps: Vec<Js> = steps.iter().map(from_serde).collect();
        let checks = check_steps(&steps, &worksheet);
        let outputs: Vec<EngineOutput> = parse(input, "outputs", || Ok(Vec::new()))?;
        let ids: Vec<String> = parse(input, "ids", || Ok(Vec::new()))?;
        let author: Option<String> = parse(input, "author", || Ok(None))?;
        let now: f64 = parse(input, "now", || Err("The input lacks the time.".to_owned()))?;
        let options = StepRunOptions { worksheet: &worksheet, regional, natural: &natural, now, author: author.as_deref() };
        let mut given = outputs.iter();
        let mut failure = None;
        let mut engine = |_: &AnalysisRun| match given.next().map(EngineOutput::outcome) {
            Some(Ok(outcome)) => outcome,
            Some(Err(error)) => {
                failure = Some(error.clone());
                Err(error)
            }
            None => {
                failure = Some("Too few engine outputs for the steps".to_owned());
                Err(String::new())
            }
        };
        let mut ids = ids.into_iter();
        let mut new_id = || ids.next().unwrap_or_default();
        let (entries, _) = run_steps(&checks, &options, &mut engine, &mut new_id, &mut |_| {})?;
        if let Some(failure) = failure {
            return Err(failure);
        }
        return Ok(json!({ "entries": json::stringify(&Js::Array(entries)) }));
    }
    let id = input.get("id").and_then(Value::as_str).ok_or("The input lacks the analysis's id.")?;
    let settings = input.get("settings").ok_or("The input lacks the settings.")?;
    match command {
        "build.run" => analysis_run(id, &worksheet, settings, regional, &natural).map(|run| run.to_json()),
        "build.rerun" => Ok(match rerun(id, &from_serde(settings), &worksheet, regional, &natural)? {
            Rerun::Run(run) => json!({ "run": run.to_json() }),
            Rerun::Missing(missing) => json!({ "missing": missing }),
            Rerun::Invalid => json!({ "invalid": true }),
        }),
        "build.read" => {
            let text = input.get("value").and_then(Value::as_str).ok_or("The input lacks the engine's output.")?;
            let value = json::parse(text).map_err(|error| format!("The engine's output: {error}"))?;
            let run = analysis_run(id, &worksheet, settings, regional, &natural)?;
            Ok(json!({ "result": run.read(Some(&value)).map(|result| json::stringify(&result)) }))
        }
        _ => {
            let output: EngineOutput = parse(input, "output", || Err("The input lacks the engine's output.".to_owned()))?;
            let outcome = output.outcome()?;
            let entry_id: String = parse(input, "entryId", || Err("The input lacks the entry's id.".to_owned()))?;
            let now: f64 = parse(input, "now", || Err("The input lacks the time.".to_owned()))?;
            let author: Option<String> = parse(input, "author", || Ok(None))?;
            let options = StepRunOptions { worksheet: &worksheet, regional, natural: &natural, now, author: author.as_deref() };
            let mut outcome = Some(outcome);
            let mut engine = |_: &AnalysisRun| outcome.take().unwrap_or_else(|| Err(String::new()));
            let entry = run_analysis_entry(id, &from_serde(settings), &options, &mut engine, &entry_id)?;
            Ok(json!({ "entry": json::stringify(&entry) }))
        }
    }
}
