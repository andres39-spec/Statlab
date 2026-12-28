//! v1's `src/recipes/recipe.ts` and `defaults.ts`: recipes, a list of StatLab commands with their
//! settings, columns by name, that StatLab runs on the worksheet as it is now (File › Run recipe).
//! StatLab writes one from results (File › Save recipe); a person or an AI assistant can write one
//! too, so reading is lenient about where the recipe sits in the text (the first JSON block of an
//! assistant's answer will do) and exact about what it asks for: each step is checked like a
//! project file's settings, and every problem is named, so whoever wrote it can fix it.
//!
//! Version 2 lets a recipe be a whole project: a description, notes between the steps, and its
//! own data (`recipe_data.rs`). Version 1 recipes are version 2 recipes without them. Version 3 adds
//! the Data and Calc commands (`data_steps.rs`), each of which changes the worksheet the steps after it
//! work on; a recipe without one is still written as version 2. The words
//! that explain each problem stay with the interface, in the TypeScript, until R8.
//!
//! One difference from v1: a text that is not JSON says why in words of its own, not V8's
//! (`JSON.parse`'s messages are the browser's).

use std::borrow::Cow;

use crate::data_steps::{ChangeProblem, DATA_STEPS, change, data_columns, is_data_step, plain_orders, read_data};
use crate::js;
use crate::json::{self, Js};
use crate::menu_leaves::menu_leaf;
use crate::results::ANALYSIS_IDS;
use crate::settings::{Reading, read_settings, write_settings};
use crate::shape::Problem;
use crate::worksheet::Worksheet;

/// What the first line of a recipe file says it is.
pub const RECIPE_FORMAT: &str = "statlab-recipe";
/// The newest version of a recipe, the one with Data and Calc commands.
pub const RECIPE_VERSION: f64 = 3.0;
/// The most steps a recipe holds, notes included.
pub const MAX_STEPS: usize = 200;
const MAX_NAME: f64 = 200.0;
const MAX_TEXT: usize = 100_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    pub name: String,
    /// What the project is about, for the report's first page.
    pub description: String,
    /// Each step as written, a command or a note: checked against the worksheet when it runs.
    pub steps: Vec<Js>,
    /// The data the recipe brings, as written: checked when it runs. None if it brings none.
    pub data: Option<Js>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RecipeError {
    Empty,
    Json(String),
    Shape,
    Project,
    Newer(String),
    NoSteps,
    TooMany(String),
}

// ---- Finding the recipe in a text -----------------------------------------------------------

fn is_terminator(c: char) -> bool {
    js::is_line_terminator(c)
}

/// The closing fence of a code block whose content ends at `e` (a line feed), if one is there:
/// `\n {0,3}` the opening fence `[ \t]*$`. Gives where the match ends.
fn closing(t: &[char], e: usize, fence: char, length: usize) -> Option<usize> {
    let n = t.len();
    let mut k = e + 1;
    let mut spaces = 0;
    while spaces < 3 && k < n && t[k] == ' ' {
        k += 1;
        spaces += 1;
    }
    for _ in 0..length {
        if k >= n || t[k] != fence {
            return None;
        }
        k += 1;
    }
    while k < n && (t[k] == ' ' || t[k] == '\t') {
        k += 1;
    }
    (k == n || is_terminator(t[k])).then_some(k)
}

/// A fenced code block starting at `p`, as the regular expression
/// `/^ {0,3}(`{3,}|~{3,})[^\n]*\n([\s\S]*?)\n {0,3}\1[ \t]*$/gm` finds it: its content and where
/// the match ends. A longer opening fence is tried first, then shorter ones, as the regular
/// expression backtracks.
fn fence_at(t: &[char], p: usize) -> Option<(String, usize)> {
    let n = t.len();
    if p > 0 && !is_terminator(t[p - 1]) {
        return None;
    }
    let mut i = p;
    let mut spaces = 0;
    while spaces < 3 && i < n && t[i] == ' ' {
        i += 1;
        spaces += 1;
    }
    let fence = *t.get(i)?;
    if fence != '`' && fence != '~' {
        return None;
    }
    let mut run = 0;
    while i + run < n && t[i + run] == fence {
        run += 1;
    }
    if run < 3 {
        return None;
    }
    // The rest of the opening line, then its line feed.
    let mut j = i + run;
    while j < n && t[j] != '\n' {
        j += 1;
    }
    if j >= n {
        return None;
    }
    let start = j + 1;
    for length in (3..=run).rev() {
        for e in start..n {
            if t[e] == '\n'
                && let Some(end) = closing(t, e, fence, length)
            {
                return Some((t[start..e].iter().collect(), end));
            }
        }
    }
    None
}

/// Fenced code blocks, in order: an assistant's answer puts its recipe in one.
fn code_blocks(text: &str) -> Vec<String> {
    let t: Vec<char> = text.chars().collect();
    let mut blocks = Vec::new();
    let mut p = 0;
    while p <= t.len() {
        match fence_at(&t, p) {
            Some((content, end)) => {
                blocks.push(content);
                p = end;
            }
            None => p += 1,
        }
    }
    blocks
}

/// Where the recipe may be: each code block, the text itself, and whatever lies between its first
/// and last bracket.
fn candidates(text: &str) -> Vec<String> {
    let mut out = code_blocks(text);
    out.push(text.to_owned());
    let first = text.find(['[', '{']);
    let last = text.rfind(['}', ']']);
    if let (Some(first), Some(last)) = (first, last)
        && last > first
    {
        out.push(text[first..=last].to_owned());
    }
    out
}

fn has(value: &Js, key: &str) -> bool {
    value.get(key).is_some()
}

fn looks_like_recipe(value: &Js) -> bool {
    matches!(value, Js::Array(_))
        || (matches!(value, Js::Object(_))
            && (has(value, "steps") || has(value, "data") || matches!(value.get("format"), Some(Js::String(_)))))
}

/// v1's `src/files/recipeFile.ts`, `looksLikeRecipeText`: whether a file's text is a recipe rather than a project file or data. A
/// light look only: Run recipe reads it properly.
pub fn looks_like_recipe_text(text: &str) -> bool {
    let Ok(value) = json::parse(text) else {
        // An assistant's answer saved as a file: the recipe is in it somewhere.
        return has_recipe_format(text);
    };
    let Js::Object(pairs) = &value else { return false };
    match value.get("format") {
        Some(Js::String(format)) if format == "statlab-recipe" => true,
        None => pairs.iter().any(|(key, _)| key == "steps" || key == "data"),
        _ => false,
    }
}

/// `/"format"\s*:\s*"statlab-recipe"/`.
fn has_recipe_format(text: &str) -> bool {
    let is_space = |c: char| c.is_whitespace() || c == '\u{feff}';
    text.match_indices("\"format\"").any(|(at, key)| {
        let rest = text[at + key.len()..].trim_start_matches(is_space);
        rest.strip_prefix(':').is_some_and(|rest| rest.trim_start_matches(is_space).starts_with("\"statlab-recipe\""))
    })
}

/// `parseRecipe`: the recipe in a text, or why there is none.
pub fn parse_recipe(text: &str) -> Result<Recipe, RecipeError> {
    let trimmed = js::trim(text);
    if trimmed.is_empty() {
        return Err(RecipeError::Empty);
    }
    let mut parsed: Option<Js> = None;
    let mut mistake: Option<String> = None;
    for candidate in candidates(trimmed) {
        match json::parse(&candidate) {
            Ok(value) => {
                if looks_like_recipe(&value) {
                    return read_recipe(value);
                }
                parsed.get_or_insert(value);
            }
            Err(error) => {
                mistake.get_or_insert(error);
            }
        }
    }
    match parsed {
        Some(value) => read_recipe(value),
        None => Err(RecipeError::Json(mistake.unwrap_or_default())),
    }
}

fn text_of(value: Option<&Js>, max: f64) -> String {
    match value {
        Some(Js::String(text)) => js::slice(js::trim(text), 0.0, Some(max)),
        _ => String::new(),
    }
}

fn read_recipe(value: Js) -> Result<Recipe, RecipeError> {
    if let Js::Array(steps) = value {
        return with_steps(Recipe { name: String::new(), description: String::new(), steps, data: None });
    }
    if !matches!(value, Js::Object(_)) {
        return Err(RecipeError::Shape);
    }
    let format = value.get("format");
    if matches!(format, Some(Js::String(format)) if format == "statlab-project") {
        return Err(RecipeError::Project);
    }
    if format.is_some() && !matches!(format, Some(Js::String(format)) if format == RECIPE_FORMAT) {
        return Err(RecipeError::Shape);
    }
    match value.get("version") {
        Some(Js::Number(version)) if *version > RECIPE_VERSION => return Err(RecipeError::Newer(js::number_to_string(*version))),
        None => {}
        Some(Js::Number(version)) if [1.0, 2.0, 3.0].contains(version) => {}
        Some(_) => return Err(RecipeError::Shape),
    }
    let data = value.get("data").cloned();
    let steps = match value.get("steps") {
        None if data.is_some() => Vec::new(),
        Some(Js::Array(steps)) => steps.clone(),
        _ => return Err(RecipeError::Shape),
    };
    with_steps(Recipe {
        name: text_of(value.get("name"), MAX_NAME),
        description: text_of(value.get("description"), MAX_TEXT as f64),
        steps,
        data,
    })
}

/// A recipe with data may have no steps: it starts a project with that data and nothing else.
fn with_steps(recipe: Recipe) -> Result<Recipe, RecipeError> {
    if recipe.steps.is_empty() && recipe.data.is_none() {
        return Err(RecipeError::NoSteps);
    }
    if recipe.steps.len() > MAX_STEPS {
        return Err(RecipeError::TooMany(MAX_STEPS.to_string()));
    }
    Ok(recipe)
}

// ---- Checking each step ------------------------------------------------------------------

/// Something wrong with one step.
#[derive(Clone, Debug, PartialEq)]
pub enum StepProblem {
    NoCommand,
    UnknownCommand(String),
    Planned {
        command: String,
        phase: String,
    },
    NotAnalysis(String),
    StepKey(String),
    NoteText,
    Columns(Vec<String>),
    Setting(Problem),
    Rules,
    /// A Data or Calc command the worksheet refuses, such as a formula with a mistake.
    Change(ChangeProblem),
}

/// A step ready to run, with its settings and the columns it reads (an analysis, or a Data or Calc
/// command that changes the worksheet), or a note, or what is wrong with it.
#[derive(Clone, Debug, PartialEq)]
pub enum StepCheck {
    Analysis { id: String, settings: Js, columns: Vec<String> },
    Data { id: String, settings: Js, columns: Vec<String> },
    Note(String),
    Bad { id: Option<String>, problems: Vec<StepProblem> },
}

/// The keys of an object other than these, in the order `Object.keys` gives them.
fn extra_keys(entries: &[(String, Js)], known: &[&str]) -> Vec<String> {
    json::ordered(entries).into_iter().filter(|(key, _)| !known.contains(&key.as_str())).map(|(key, _)| key.clone()).collect()
}

/// A note to put in the Output pane between the results, as written.
fn check_note(entries: &[(String, Js)], step: &Js) -> StepCheck {
    let extra = extra_keys(entries, &["note"]);
    if !extra.is_empty() {
        return StepCheck::Bad { id: None, problems: extra.into_iter().map(StepProblem::StepKey).collect() };
    }
    match step.get("note") {
        Some(Js::String(note)) if !js::trim(note).is_empty() && js::length(note) <= MAX_TEXT => StepCheck::Note(js::trim(note).to_owned()),
        _ => StepCheck::Bad { id: None, problems: vec![StepProblem::NoteText] },
    }
}

/// How many of the checks are commands, how many of those are ready, and how many are notes.
pub fn count_steps(checks: &[StepCheck]) -> (usize, usize, usize) {
    let notes = checks.iter().filter(|check| matches!(check, StepCheck::Note(_))).count();
    let ready = checks.iter().filter(|check| matches!(check, StepCheck::Analysis { .. } | StepCheck::Data { .. })).count();
    let bad = checks.iter().filter(|check| matches!(check, StepCheck::Bad { .. })).count();
    (ready + bad, ready, notes)
}

/// The version a recipe with these steps is written as: 3 when one is a Data or Calc command, else 2.
pub fn version_of(steps: &[Js]) -> f64 {
    if steps.iter().any(is_data_step) { RECIPE_VERSION } else { 2.0 }
}

/// Each step checked against the worksheet as the steps before it leave it.
pub fn check_steps(steps: &[Js], worksheet: &Worksheet) -> Vec<StepCheck> {
    let mut sheet = Cow::Borrowed(worksheet);
    let mut checks = Vec::with_capacity(steps.len());
    for step in steps {
        let (check, after) = check_on(step, &sheet);
        if let Some(after) = after {
            sheet = Cow::Owned(after);
        }
        checks.push(check);
    }
    checks
}

/// Why a command that is no analysis cannot be a step, given its leaf in the menus: one still to be
/// built, one that is not an analysis, or none at all.
fn why_not(command: &str, leaf: Option<Option<&str>>) -> StepProblem {
    match leaf {
        Some(Some(phase)) => StepProblem::Planned { command: command.to_owned(), phase: phase.to_owned() },
        Some(None) => StepProblem::NotAnalysis(command.to_owned()),
        None => StepProblem::UnknownCommand(command.to_owned()),
    }
}

/// `checkStep`: a step checked against the worksheet as it is now, its defaults filled in and its
/// columns found by name.
pub fn check_step(step: &Js, worksheet: &Worksheet) -> StepCheck {
    check_on(step, worksheet).0
}

/// A step's check, and the worksheet it leaves when it changes it.
fn check_on(step: &Js, worksheet: &Worksheet) -> (StepCheck, Option<Worksheet>) {
    let check = settings_check(step, worksheet);
    let StepCheck::Data { id, settings, .. } = &check else { return (check, None) };
    match change(id, settings, worksheet, plain_orders()) {
        Ok(change) => (check, Some(change.worksheet)),
        Err(problem) => (StepCheck::Bad { id: Some(id.clone()), problems: vec![StepProblem::Change(problem)] }, None),
    }
}

fn settings_check(step: &Js, worksheet: &Worksheet) -> StepCheck {
    let Js::Object(entries) = step else {
        return StepCheck::Bad { id: None, problems: vec![StepProblem::NoCommand] };
    };
    if has(step, "note") {
        return check_note(entries, step);
    }
    let command = match step.get("command") {
        Some(Js::String(command)) if !command.is_empty() => command,
        _ => return StepCheck::Bad { id: None, problems: vec![StepProblem::NoCommand] },
    };
    let data = DATA_STEPS.contains(&command.as_str());
    if !data && !ANALYSIS_IDS.contains(&command.as_str()) {
        return StepCheck::Bad { id: None, problems: vec![why_not(command, menu_leaf(command))] };
    }
    let id = command.clone();
    let extra = extra_keys(entries, &["command", "settings"]);
    if !extra.is_empty() {
        return StepCheck::Bad { id: Some(id), problems: extra.into_iter().map(StepProblem::StepKey).collect() };
    }
    let given = step.get("settings").cloned().unwrap_or(Js::Object(Vec::new()));
    if data {
        return reading_check(read_data(&id, &given, worksheet), id, |id, settings| {
            let columns = data_columns(id, &settings, worksheet);
            StepCheck::Data { id: id.to_owned(), settings, columns }
        });
    }
    // `{ ...RECIPE_DEFAULTS[id], ...given }`: the step's own settings over the defaults, one field at a time.
    let json = match given {
        Js::Object(given) => {
            let mut merged: Vec<(String, Js)> = recipe_defaults(&id).into_iter().map(|(key, value)| (key.to_owned(), value)).collect();
            for (key, value) in given {
                match merged.iter_mut().find(|(known, _)| *known == key) {
                    Some(entry) => entry.1 = value,
                    None => merged.push((key, value)),
                }
            }
            Js::Object(merged)
        }
        other => other,
    };
    reading_check(read_settings(&id, &json, worksheet), id, |id, settings| {
        let columns = write_settings(id, &settings, worksheet).map(|(_, columns)| columns).unwrap_or_default();
        StepCheck::Analysis { id: id.to_owned(), settings, columns }
    })
}

/// A step's check from the reading of its settings: ready, or all that is wrong with them.
fn reading_check(reading: Reading, id: String, ready: impl FnOnce(&str, Js) -> StepCheck) -> StepCheck {
    match reading {
        Reading::Settings(settings) => ready(&id, settings),
        Reading::Wrong { missing, problems, invalid } => {
            let mut out = Vec::new();
            if !missing.is_empty() {
                out.push(StepProblem::Columns(missing));
            }
            out.extend(problems.into_iter().map(StepProblem::Setting));
            if invalid {
                out.push(StepProblem::Rules);
            }
            StepCheck::Bad { id: Some(id), problems: out }
        }
    }
}

// ---- What a step may leave out -------------------------------------------------------------

pub(crate) fn s(text: &str) -> Js {
    Js::String(text.to_owned())
}

fn single() -> Js {
    Js::Object(vec![("kind".to_owned(), s("number")), ("value".to_owned(), Js::Number(1.0))])
}

/// The tests for special causes a chart runs unless told otherwise: Test 1 alone.
fn default_tests() -> Js {
    Js::Array(vec![Js::Number(1.0)])
}

fn default_sigma(kind: &str) -> &'static str {
    match kind {
        "xbar-r" | "r" => "rbar",
        "xbar-s" | "s" => "sbar",
        _ => "pooled",
    }
}

fn no_history(empty: Js) -> Js {
    Js::Object(vec![("mean".to_owned(), empty.clone()), ("sigma".to_owned(), empty)])
}

/// v1's `RECIPE_DEFAULTS`: the settings a step may leave out, as JSON, what each command's dialog
/// starts with. A step's settings go over these one field at a time, so an object or a list
/// replaces its default as a whole. Columns never have a default, nor does anything no default
/// could guess right, such as a subgroup size or what a bar chart's bars show.
pub fn recipe_defaults(id: &str) -> Vec<(&'static str, Js)> {
    if let Some(kind) = id
        .strip_prefix("stat.control-charts.")
        .and_then(|rest| rest.split_once('.'))
        .filter(|(family, _)| matches!(*family, "subgroups" | "individuals" | "attributes"))
        .map(|(_, kind)| kind)
        .filter(|kind| !matches!(*kind, "laney-p" | "laney-u" | "z-mr" | "i-mr-r-s" | "zone"))
    {
        // Individuals and C charts take one value per row, so their subgroup size is 1 too.
        let one = matches!(kind, "i-mr" | "i" | "mr" | "c");
        let mut defaults = vec![("layout", s("column"))];
        if one {
            defaults.push(("subgroup", single()));
        }
        defaults.extend([
            ("stage", Js::Null),
            ("tests", default_tests()),
            ("sigma", s(default_sigma(kind))),
            ("historical", no_history(Js::Array(Vec::new()))),
        ]);
        return defaults;
    }
    match id {
        "stat.basic.graphical-summary" => vec![("confidence", Js::Number(95.0))],
        "stat.basic.normality" => vec![("test", s("ad"))],
        "stat.basic.one-z" | "stat.basic.one-t" => vec![
            ("columns", Js::Array(Vec::new())),
            ("summary", Js::Null),
            ("hypothesized", Js::Null),
            ("alternative", s("not-equal")),
            ("level", Js::Number(95.0)),
        ],
        "stat.basic.two-t" => vec![
            ("first", Js::Null),
            ("second", Js::Null),
            ("samples", Js::Null),
            ("groups", Js::Null),
            ("summary", Js::Null),
            ("hypothesized", Js::Number(0.0)),
            ("alternative", s("not-equal")),
            ("level", Js::Number(95.0)),
            ("pooled", Js::Bool(false)),
        ],
        "stat.basic.paired-t" => vec![
            ("first", Js::Null),
            ("second", Js::Null),
            ("summary", Js::Null),
            ("hypothesized", Js::Number(0.0)),
            ("alternative", s("not-equal")),
            ("level", Js::Number(95.0)),
        ],
        "stat.basic.one-proportion" | "stat.basic.one-poisson" | "stat.basic.one-variance" => {
            let mut fields = vec![("columns", Js::Array(Vec::new())), ("summary", Js::Null)];
            match id {
                "stat.basic.one-proportion" => fields.push(("event", Js::Null)),
                "stat.basic.one-poisson" => fields.push(("length", Js::Number(1.0))),
                _ => {}
            }
            fields.extend([("hypothesized", Js::Null), ("alternative", s("not-equal")), ("level", Js::Number(95.0))]);
            match id {
                "stat.basic.one-proportion" => fields.push(("method", s("exact"))),
                "stat.basic.one-poisson" => fields.push(("method", s("exact"))),
                _ => {}
            }
            fields
        }
        "stat.basic.two-proportions" | "stat.basic.two-poisson" | "stat.basic.two-variances" => {
            let mut fields = vec![("first", Js::Null), ("second", Js::Null), ("summary", Js::Null)];
            match id {
                "stat.basic.two-proportions" => fields.push(("event", Js::Null)),
                "stat.basic.two-poisson" => fields.push(("length", Js::Number(1.0))),
                _ => {}
            }
            let h = if id == "stat.basic.two-variances" { 1.0 } else { 0.0 };
            fields.extend([("hypothesized", Js::Number(h)), ("alternative", s("not-equal")), ("level", Js::Number(95.0))]);
            fields.push(if id == "stat.basic.two-variances" { ("normal", Js::Bool(false)) } else { ("pooled", Js::Bool(false)) });
            fields
        }
        "stat.basic.correlation" => vec![("method", s("pearson")), ("level", Js::Number(95.0))],
        "stat.basic.outlier" => vec![("method", s("grubbs")), ("alternative", s("either")), ("level", Js::Number(95.0))],
        "stat.basic.poisson-fit" => vec![("frequencies", Js::Null), ("historical", Js::Null)],
        "stat.anova.one-way" => vec![
            ("factor", Js::Null),
            ("equalVariances", Js::Bool(true)),
            ("level", Js::Number(95.0)),
            ("comparisons", Js::Array(vec![s("tukey")])),
            ("control", Js::Null),
            ("alternative", Js::Null),
            ("best", Js::Null),
        ],
        "stat.anova.means" => vec![
            ("distribution", s("normal")),
            ("factor", Js::Null),
            ("factor2", Js::Null),
            ("size", Js::Null),
            ("alpha", Js::Number(0.05)),
        ],
        "stat.anova.equal-variances" => vec![("factor", Js::Null), ("level", Js::Number(95.0)), ("normal", Js::Bool(false))],
        "stat.anova.interaction" => vec![("full", Js::Bool(false))],
        "stat.tables.tally" => vec![("percents", Js::Bool(true)), ("cumulative", Js::Bool(false))],
        "stat.tables.cross-tabulation" => vec![
            ("frequencies", Js::Null),
            ("percents", s("none")),
            ("expected", Js::Bool(true)),
            ("contributions", Js::Bool(false)),
            ("residuals", Js::Bool(false)),
        ],
        "stat.tables.chi-square-fit" => {
            vec![("summarized", Js::Bool(true)), ("names", Js::Null), ("test", s("equal")), ("proportions", Js::Null)]
        }
        "stat.tables.tabulated" => vec![
            ("columnVariable", Js::Null),
            ("layerVariable", Js::Null),
            ("statistics", Js::Array(vec![s("count"), s("mean"), s("stdev")])),
        ],
        "stat.nonparametrics.sign" | "stat.nonparametrics.wilcoxon" => {
            vec![("hypothesized", Js::Null), ("alternative", s("not-equal")), ("level", Js::Number(95.0))]
        }
        "stat.nonparametrics.mann-whitney" => {
            vec![("hypothesized", Js::Number(0.0)), ("alternative", s("not-equal")), ("level", Js::Number(95.0))]
        }
        "stat.nonparametrics.runs" => vec![("above", Js::Null)],
        "stat.equivalence.one-sample" => vec![
            ("column", Js::Null),
            ("summary", Js::Null),
            ("target", Js::Number(0.0)),
            ("multiply", Js::Bool(false)),
            ("hypothesis", s("between")),
            ("lower", Js::Null),
            ("upper", Js::Null),
            ("level", Js::Number(95.0)),
        ],
        "stat.equivalence.two-sample" => vec![
            ("test", Js::Null),
            ("reference", Js::Null),
            ("summary", Js::Null),
            ("form", s("difference")),
            ("pooled", Js::Bool(false)),
            ("hypothesis", s("between")),
            ("lower", Js::Null),
            ("upper", Js::Null),
            ("level", Js::Number(95.0)),
        ],
        "stat.equivalence.paired" | "stat.equivalence.crossover" => vec![
            ("form", s("difference")),
            ("hypothesis", s("between")),
            ("lower", Js::Null),
            ("upper", Js::Null),
            ("level", Js::Number(95.0)),
        ],
        "stat.resampling.bootstrap-one" | "stat.resampling.bootstrap-two" => vec![
            ("statistic", s("mean")),
            ("resamples", Js::Number(10000.0)),
            ("seed", Js::Number(2026.0)),
            ("interval", s("two-sided")),
            ("level", Js::Number(95.0)),
        ],
        "stat.resampling.randomization" => vec![
            ("statistic", s("mean")),
            ("alternative", s("not-equal")),
            ("method", s("auto")),
            ("resamples", Js::Number(10000.0)),
            ("seed", Js::Number(2026.0)),
        ],
        "stat.power.estimation" => vec![
            ("known", Js::Bool(false)),
            ("length", Js::Number(1.0)),
            ("margins", Js::Array(vec![])),
            ("sizes", Js::Array(vec![])),
            ("interval", s("two-sided")),
            ("level", Js::Number(95.0)),
        ],
        "stat.power.tolerance-intervals" => vec![
            ("targets", Js::Array(vec![])),
            ("sizes", Js::Array(vec![])),
            ("interval", s("two-sided")),
            ("level", Js::Number(95.0)),
            ("probability", Js::Number(0.05)),
        ],
        "stat.power.factorial" | "stat.power.plackett-burman" => {
            let mut defaults = vec![];
            if id == "stat.power.factorial" {
                defaults.push(("order", Js::Number(2.0)));
            }
            defaults.extend([
                ("replicates", Js::Array(vec![])),
                ("effects", Js::Array(vec![])),
                ("powers", Js::Array(vec![])),
                ("centers", Js::Number(0.0)),
                ("blocks", Js::Bool(false)),
                ("curvature", Js::Bool(true)),
                ("sigma", Js::Number(1.0)),
                ("alpha", Js::Number(0.05)),
            ]);
            defaults
        }
        id if id.starts_with("stat.power.") => {
            let effects = match id {
                "stat.power.one-proportion" | "stat.power.two-proportions" => "proportions",
                "stat.power.one-variance" | "stat.power.two-variances" => "ratios",
                _ => "differences",
            };
            let mut defaults = vec![("sizes", Js::Array(vec![])), (effects, Js::Array(vec![])), ("powers", Js::Array(vec![]))];
            match id {
                "stat.power.one-variance" => defaults.push(("scale", s("stdev"))),
                "stat.power.two-variances" => defaults.extend([("scale", s("stdev")), ("method", s("f"))]),
                _ => {}
            }
            if id != "stat.power.one-way" {
                defaults.push(("alternative", s("not-equal")));
            }
            defaults.push(("alpha", Js::Number(0.05)));
            defaults
        }
        "graph.histogram" => vec![("fit", Js::Bool(false))],
        "graph.boxplot" | "graph.individual-value" => vec![("group", Js::Null), ("showMean", Js::Bool(false))],
        "graph.time-series" => vec![("stamp", Js::Null), ("overlay", Js::Bool(false))],
        "graph.probability" => vec![("distribution", s("normal")), ("level", Js::Number(95.0))],
        "graph.distribution" => vec![("shade", Js::Null)],
        "graph.dotplot" => vec![("group", Js::Null)],
        "graph.interval" => vec![
            ("group", Js::Null),
            ("bars", s("ci")),
            ("level", Js::Number(95.0)),
            ("pooled", Js::Bool(false)),
            ("showData", Js::Bool(false)),
        ],
        "graph.scatterplot" => vec![("group", Js::Null), ("line", s("none"))],
        "graph.matrix" => vec![("group", Js::Null), ("layout", s("full")), ("line", Js::Bool(false))],
        "graph.bubble" => vec![("group", Js::Null), ("label", Js::Null)],
        "graph.3d.contour" | "graph.3d.surface" | "graph.3d.wireframe" => vec![("mesh", Js::Number(25.0)), ("levels", Js::Number(0.0))],
        "graph.advanced.heatmap" => vec![
            ("value", Js::Null),
            ("statistic", s("mean")),
            ("rowOrder", s("data")),
            ("columnOrder", s("data")),
            ("scale", s("sequential")),
            ("center", Js::Null),
            ("low", Js::Null),
            ("high", Js::Null),
            ("show", Js::Bool(true)),
        ],
        "graph.advanced.correlogram" => {
            vec![("method", s("pearson")), ("level", Js::Number(95.0)), ("order", s("given")), ("shape", s("triangle"))]
        }
        // P10: the parallel coordinates, binned scatter and wafer plots.
        "graph.advanced.parallel" => {
            vec![("scale", s("range")), ("flipped", Js::Array(Vec::new())), ("group", Js::Null), ("top", Js::Null)]
        }
        "graph.advanced.binned-scatterplot" => vec![
            ("shape", s("rectangles")),
            ("rule", s("auto")),
            ("xBins", Js::Null),
            ("yBins", Js::Null),
            ("xWidth", Js::Null),
            ("yWidth", Js::Null),
            ("xStart", Js::Null),
            ("yStart", Js::Null),
            ("means", Js::Bool(false)),
            ("scale", s("linear")),
        ],
        "graph.advanced.wafer" => vec![
            ("measure", s("value")),
            ("pass", Js::Null),
            ("wafer", Js::Null),
            ("layout", s("each")),
            ("diameter", Js::Null),
            ("notch", s("bottom")),
            ("exclusion", Js::Number(0.0)),
            ("rings", Js::Number(3.0)),
            ("scale", s("sequential")),
            ("target", Js::Null),
            ("smooth", Js::Bool(false)),
        ],
        "graph.builder" => vec![
            ("ys", Js::Array(Vec::new())),
            ("x", Js::Null),
            ("color", Js::Null),
            ("panel", Js::Null),
            ("size", Js::Null),
            ("statistic", s("mean")),
            ("overlay", Js::Bool(false)),
            ("connect", Js::Bool(false)),
            ("means", Js::Bool(false)),
            ("fit", Js::Bool(false)),
            ("shared", Js::Bool(true)),
            ("filter", Js::Null),
            ("title", s("")),
        ],
        "graph.bar" => vec![
            ("ys", Js::Array(Vec::new())),
            ("stat", s("mean")),
            ("layout", s("cluster")),
            ("percent", s("none")),
            ("order", s("alphabetical")),
            ("labels", Js::Bool(false)),
        ],
        "graph.pie" => {
            vec![("categories", Js::Null), ("by", Js::Null), ("order", s("decreasing")), ("combine", Js::Null), ("labels", s("percent"))]
        }
        "stat.quality.run-chart" => vec![("layout", s("column")), ("subgroup", single()), ("plot", s("mean"))],
        "stat.quality.pareto" => vec![("frequencies", Js::Null), ("by", Js::Null), ("combine", Js::Number(95.0))],
        "stat.quality.cause-effect" => vec![("dropEmpty", Js::Bool(false))],
        "stat.quality.gage.crossed" => vec![
            ("operator", Js::Null),
            ("method", s("anova")),
            ("alpha", Js::Number(0.05)),
            ("multiplier", Js::Number(6.0)),
            ("lower", Js::Null),
            ("upper", Js::Null),
            ("tolerance", Js::Null),
            ("historical", Js::Null),
        ],
        "stat.quality.gage.run-chart" => vec![("operator", Js::Null)],
        "stat.quality.gage.linearity-bias" => vec![("variation", Js::Null), ("method", s("range"))],
        "stat.quality.gage.attribute" => {
            vec![("data", s("summarized")), ("trials", Js::Number(20.0)), ("accept", s("")), ("side", s("lower")), ("method", s("aiag"))]
        }
        "stat.quality.gage.emp" => {
            vec![("method", s("anova")), ("alpha", Js::Number(0.05)), ("decision", Js::Number(0.05)), ("increment", Js::Null)]
        }
        "stat.regression.fitted-line" => vec![
            ("model", s("linear")),
            ("level", Js::Number(95.0)),
            ("predict", Js::Array(Vec::new())),
            ("showCi", Js::Bool(true)),
            ("showPi", Js::Bool(true)),
            ("residuals", Js::Bool(true)),
        ],
        "stat.regression.fit" => vec![
            ("continuous", Js::Array(Vec::new())),
            ("categorical", Js::Array(Vec::new())),
            ("model", s("linear")),
            ("weights", Js::Null),
            ("residuals", Js::Bool(true)),
            ("selection", s("none")),
            ("alphaEnter", Js::Null),
            ("alphaRemove", Js::Null),
            ("hierarchical", Js::Bool(true)),
            ("predict", Js::Bool(false)),
            ("level", Js::Number(95.0)),
        ],
        "stat.regression.best-subsets" => vec![("always", Js::Array(Vec::new())), ("best", Js::Number(2.0))],
        "stat.anova.glm" => vec![
            ("covariates", Js::Array(Vec::new())),
            ("model", s("full")),
            ("means", Js::Bool(true)),
            ("comparisons", Js::Bool(true)),
            ("residuals", Js::Bool(true)),
            ("predict", Js::Bool(false)),
            ("level", Js::Number(95.0)),
            ("controlFactor", Js::Null),
            ("control", Js::Null),
            ("alternative", Js::Null),
        ],
        // P11: MANOVA.
        "stat.anova.manova" => vec![
            ("covariates", Js::Array(Vec::new())),
            ("model", s("full")),
            ("means", Js::Bool(true)),
            ("anovas", Js::Bool(true)),
            ("matrices", Js::Bool(true)),
        ],
        "stat.regression.binary-logistic" => vec![
            ("trials", Js::Null),
            ("event", Js::Null),
            ("continuous", Js::Array(Vec::new())),
            ("categorical", Js::Array(Vec::new())),
            ("model", s("linear")),
            ("link", s("logit")),
            ("level", Js::Number(95.0)),
            ("residuals", Js::Bool(true)),
            ("predict", Js::Bool(false)),
        ],
        "stat.regression.ordinal-logistic" => vec![
            ("frequencies", Js::Null),
            ("order", Js::Null),
            ("continuous", Js::Array(Vec::new())),
            ("categorical", Js::Array(Vec::new())),
            ("model", s("linear")),
            ("link", s("logit")),
            ("level", Js::Number(95.0)),
            ("predict", Js::Bool(false)),
        ],
        "stat.regression.nominal-logistic" => vec![
            ("frequencies", Js::Null),
            ("reference", Js::Null),
            ("continuous", Js::Array(Vec::new())),
            ("categorical", Js::Array(Vec::new())),
            ("model", s("linear")),
            ("level", Js::Number(95.0)),
            ("predict", Js::Bool(false)),
        ],
        "stat.regression.poisson" => vec![
            ("exposure", Js::Null),
            ("continuous", Js::Array(Vec::new())),
            ("categorical", Js::Array(Vec::new())),
            ("model", s("linear")),
            ("level", Js::Number(95.0)),
            ("residuals", Js::Bool(true)),
            ("predict", Js::Bool(false)),
        ],
        "stat.doe.factorial.analyze" => vec![
            ("levels", Js::Null),
            ("blocks", Js::Null),
            ("order", Js::Number(2.0)),
            ("curvature", Js::Bool(true)),
            ("alpha", Js::Number(0.05)),
            ("residuals", Js::Bool(true)),
        ],
        "stat.control-charts.attributes.laney-p" | "stat.control-charts.attributes.laney-u" => {
            vec![("tests", default_tests()), ("mean", Js::Null), ("sigma", Js::Null)]
        }
        "stat.control-charts.individuals.z-mr" => {
            vec![("means", Js::Null), ("sigmas", Js::Null), ("sigmaBy", s("constant")), ("tests", default_tests())]
        }
        "stat.control-charts.subgroups.i-mr-r-s" => {
            vec![("layout", s("column")), ("sigmaMethod", s("rbar")), ("within", s("r")), ("tests", default_tests())]
        }
        "stat.control-charts.subgroups.zone" => vec![
            ("layout", s("column")),
            ("sigmaMethod", s("pooled")),
            ("mean", Js::Null),
            ("sigma", Js::Null),
            ("weights", Js::Array(vec![Js::Number(0.0), Js::Number(2.0), Js::Number(4.0), Js::Number(8.0)])),
            ("reset", Js::Bool(true)),
        ],
        "stat.control-charts.rare-events.g" | "stat.control-charts.rare-events.t" => vec![
            ("baseline", Js::Null),
            ("distribution", s("weibull")),
            ("p", Js::Null),
            ("scale", Js::Null),
            ("shape", Js::Null),
            ("k", Js::Number(3.0)),
            ("tests", Js::Array(vec![Js::Number(1.0), Js::Number(2.0)])),
            ("run", Js::Number(9.0)),
        ],
        "stat.control-charts.multivariate.t-squared"
        | "stat.control-charts.multivariate.generalized-variance"
        | "stat.control-charts.multivariate.mewma" => {
            let mut defaults = vec![("baseline", Js::Null), ("mean", Js::Null), ("covariance", Js::Null)];
            match id {
                "stat.control-charts.multivariate.t-squared" => {
                    defaults.extend([("size", Js::Number(1.0)), ("estimatedFrom", Js::Null), ("alpha", Js::Number(0.00135))]);
                }
                "stat.control-charts.multivariate.generalized-variance" => {
                    defaults.extend([("determinant", Js::Null), ("k", Js::Number(3.0))]);
                }
                _ => defaults.extend([("size", Js::Number(1.0)), ("lambda", Js::Number(0.1)), ("h", Js::Null), ("arl", Js::Number(200.0))]),
            }
            defaults
        }
        "stat.control-charts.time-weighted.moving-average" => {
            vec![
                ("layout", s("column")),
                ("subgroup", single()),
                ("target", Js::Null),
                ("sigma", Js::Null),
                ("sigmaMethod", s("pooled")),
                ("span", Js::Number(3.0)),
                ("width", Js::Number(3.0)),
            ]
        }
        "stat.control-charts.time-weighted.ewma" => {
            vec![
                ("layout", s("column")),
                ("subgroup", single()),
                ("target", Js::Null),
                ("sigma", Js::Null),
                ("sigmaMethod", s("pooled")),
                ("lambda", Js::Number(0.2)),
                ("width", Js::Number(3.0)),
            ]
        }
        "stat.control-charts.time-weighted.cusum" => {
            vec![
                ("layout", s("column")),
                ("subgroup", single()),
                ("target", Js::Null),
                ("sigma", Js::Null),
                ("sigmaMethod", s("pooled")),
                ("k", Js::Number(0.5)),
                ("h", Js::Number(4.0)),
            ]
        }
        "stat.doe.factorial.binary" => vec![
            ("trials", Js::Null),
            ("event", Js::Null),
            ("levels", Js::Null),
            ("blocks", Js::Null),
            ("order", Js::Number(2.0)),
            ("curvature", Js::Bool(true)),
            ("link", s("logit")),
            ("alpha", Js::Number(0.05)),
            ("residuals", Js::Bool(true)),
        ],
        // P11: screening and split-plot designs.
        "stat.doe.screening.analyze" => vec![
            ("levels", Js::Null),
            ("blocks", Js::Null),
            ("terms", s("quadratic")),
            ("selection", s("forwardAicc")),
            ("alphaEnter", Js::Null),
            ("alphaRemove", Js::Null),
            ("hierarchical", Js::Bool(true)),
            ("alpha", Js::Number(0.05)),
            ("residuals", Js::Bool(true)),
        ],
        "stat.doe.factorial.analyze-split-plot" => vec![
            ("plots", Js::Null),
            ("blocks", Js::Null),
            ("order", Js::Number(2.0)),
            ("alpha", Js::Number(0.05)),
            ("residuals", Js::Bool(true)),
        ],
        "stat.doe.response-surface.analyze" => {
            vec![
                ("levels", Js::Null),
                ("blocks", Js::Null),
                ("model", s("full")),
                ("alpha", Js::Number(0.05)),
                ("residuals", Js::Bool(true)),
            ]
        }
        "stat.doe.mixture.analyze" => vec![
            ("blocks", Js::Null),
            ("model", s("quadratic")),
            ("pseudo", Js::Bool(false)),
            ("alpha", Js::Number(0.05)),
            ("trace", Js::Bool(true)),
            ("residuals", Js::Bool(true)),
        ],
        "stat.doe.taguchi.analyze" => vec![("signal", s("larger")), ("alpha", Js::Number(0.05))],
        "stat.regression.optimizer" => vec![("categorical", Js::Array(Vec::new())), ("model", s("quadratic")), ("level", Js::Number(95.0))],
        // P11: nonlinear, orthogonal and partial least squares regression.
        "stat.regression.nonlinear" => vec![
            ("curve", s("rise")),
            ("formula", s("")),
            ("parameters", Js::Array(Vec::new())),
            ("method", s("gauss-newton")),
            ("predict", Js::Array(Vec::new())),
            ("predictRows", Js::Bool(false)),
            ("level", Js::Number(95.0)),
            ("showCi", Js::Bool(true)),
            ("showPi", Js::Bool(true)),
            ("residuals", Js::Bool(true)),
        ],
        "stat.regression.pls" => vec![
            ("continuous", Js::Array(Vec::new())),
            ("categorical", Js::Array(Vec::new())),
            ("components", Js::Null),
            ("validation", s("one")),
            ("size", Js::Number(5.0)),
            ("groups", Js::Null),
            ("predict", Js::Bool(false)),
            ("level", Js::Number(95.0)),
            ("listed", Js::Bool(false)),
            ("residuals", Js::Bool(true)),
        ],
        "stat.regression.orthogonal" => vec![
            ("ratio", Js::Number(1.0)),
            ("compare", Js::Bool(true)),
            ("at", Js::Array(Vec::new())),
            ("level", Js::Number(95.0)),
            ("leastSquares", Js::Bool(true)),
            ("residuals", Js::Bool(true)),
        ],
        "stat.quality.attribute-agreement" => vec![("standard", Js::Null), ("ordered", Js::Bool(false)), ("level", Js::Number(95.0))],
        "stat.quality.gage.type-1" => vec![
            ("lower", Js::Null),
            ("upper", Js::Null),
            ("tolerance", Js::Null),
            ("percent", Js::Number(20.0)),
            ("multiplier", Js::Number(6.0)),
            ("resolution", Js::Null),
        ],
        "stat.quality.gage.nested" => vec![
            ("multiplier", Js::Number(6.0)),
            ("lower", Js::Null),
            ("upper", Js::Null),
            ("tolerance", Js::Null),
            ("historical", Js::Null),
        ],
        "stat.quality.chunky-data" => vec![("layout", s("column")), ("subgroup", single()), ("increment", Js::Null)],
        // P11: distribution identification, the Johnson transformation and automated capability.
        "stat.quality.distribution-id" | "stat.quality.johnson" | "stat.quality.capability.automated" => crate::fits::defaults(id),
        "stat.quality.capability.nonnormal" => vec![("lsl", Js::Null), ("usl", Js::Null), ("distribution", s("lognormal"))],
        "stat.quality.capability.nonparametric" => vec![("lsl", Js::Null), ("usl", Js::Null), ("confidence", Js::Number(95.0))],
        "stat.quality.box-cox" => {
            vec![("lsl", Js::Null), ("usl", Js::Null), ("lambdaChoice", s("rounded")), ("lambda", Js::Null)]
        }
        "stat.quality.capability.between-within" => {
            vec![("layout", s("column")), ("lsl", Js::Null), ("usl", Js::Null), ("method", s("pooled")), ("unbiased", Js::Bool(true))]
        }
        "stat.quality.capability.batch" => vec![("layout", s("column")), ("lsl", Js::Null), ("usl", Js::Null)],
        "stat.quality.capability.binomial" => vec![("confidence", Js::Number(95.0))],
        "stat.quality.capability.poisson" => vec![("confidence", Js::Number(95.0)), ("opportunities", Js::Null)],
        "stat.quality.tolerance-intervals" => vec![
            ("columns", Js::Array(Vec::new())),
            ("summary", Js::Null),
            ("coverage", Js::Number(95.0)),
            ("confidence", Js::Number(95.0)),
            ("interval", s("two-sided")),
        ],
        "stat.quality.acceptance-sampling" => vec![
            ("kind", s("attributes")),
            ("mode", s("create")),
            ("distribution", s("binomial")),
            ("sigma", s("unknown")),
            ("alpha", Js::Number(0.05)),
            ("beta", Js::Number(0.1)),
            ("lot", Js::Null),
            ("sizes", Js::Array(Vec::new())),
            ("acceptance", Js::Array(Vec::new())),
        ],
        "stat.quality.gage.vda-5" => vec![
            ("components", Js::Array(Vec::new())),
            ("readings", Js::Null),
            ("reference", Js::Null),
            ("lsl", Js::Null),
            ("usl", Js::Null),
            ("tolerance", Js::Null),
            ("k", Js::Number(2.0)),
            ("qMsLimit", Js::Number(15.0)),
            ("qMpLimit", Js::Number(30.0)),
            ("resolutionLimit", Js::Number(5.0)),
        ],
        "stat.quality.multi-vari" => vec![("center", s("mean"))],
        "stat.quality.variability" => vec![("model", s("nested")), ("sdChart", Js::Bool(true))],
        "stat.dominant-cause.measurement-agreement" => {
            vec![("band", s("range")), ("level", Js::Number(95.0)), ("guide", Js::Number(6.0))]
        }
        "stat.dominant-cause.tolerance-parallelogram" => {
            vec![("lsl", Js::Null), ("usl", Js::Null), ("band", s("sigma")), ("k", Js::Number(3.0)), ("level", Js::Number(95.0))]
        }
        // P5's dominant-cause tools.
        "stat.dominant-cause.concentration" => vec![
            ("layout", s("zones")),
            ("zones", Js::Null),
            ("x", Js::Null),
            ("y", Js::Null),
            ("counts", Js::Null),
            ("areas", Js::Null),
            ("columns", Js::Number(4.0)),
            ("rows", Js::Number(3.0)),
            ("xFrom", Js::Null),
            ("xTo", Js::Null),
            ("yFrom", Js::Null),
            ("yTo", Js::Null),
            ("seed", Js::Number(1.0)),
            ("simulations", Js::Number(10000.0)),
        ],
        "stat.dominant-cause.end-count" => vec![("first", Js::Null), ("second", Js::Null), ("samples", Js::Null), ("groups", Js::Null)],
        "stat.dominant-cause.b-vs-c" => vec![("direction", s("higher"))],
        "stat.control-charts.acceptance" => vec![
            ("layout", s("column")),
            ("subgroup", single()),
            ("lsl", Js::Null),
            ("usl", Js::Null),
            ("sigma", Js::Null),
            ("sigmaMethod", s("pooled")),
            ("p1", Js::Number(0.1)),
            ("alpha", Js::Number(0.05)),
            ("p2", Js::Null),
            ("beta", Js::Number(0.1)),
        ],
        "stat.dominant-cause.pre-control" => vec![("lsl", Js::Null), ("usl", Js::Null), ("target", Js::Null)],
        // P9: trend analysis and decomposition.
        "stat.time-series.trend" => vec![("model", s("linear")), ("forecasts", Js::Number(0.0)), ("origin", Js::Null)],
        "stat.time-series.decomposition" => vec![
            ("model", s("multiplicative")),
            ("components", s("trend")),
            ("first", Js::Number(1.0)),
            ("forecasts", Js::Number(0.0)),
            ("origin", Js::Null),
        ],
        // P9: cluster observations and cluster variables.
        "stat.multivariate.cluster-observations" => vec![
            ("labels", Js::Null),
            ("standardize", Js::Bool(false)),
            ("distance", s("euclidean")),
            ("linkage", s("single")),
            ("partition", s("clusters")),
            ("clusters", Js::Number(1.0)),
            ("similarity", Js::Null),
        ],
        "stat.multivariate.cluster-variables" => vec![
            ("distance", s("correlation")),
            ("linkage", s("single")),
            ("partition", s("clusters")),
            ("clusters", Js::Number(1.0)),
            ("similarity", Js::Null),
        ],
        // P9: the correlograms.
        "stat.time-series.autocorrelation" | "stat.time-series.partial-autocorrelation" | "stat.time-series.cross-correlation" => {
            vec![("lags", Js::Null), ("difference", Js::Number(0.0))]
        }
        // P11: correspondence analysis.
        "stat.multivariate.correspondence" => vec![
            ("data", s("raw")),
            ("rowVariable", Js::Null),
            ("columnVariable", Js::Null),
            ("frequencies", Js::Null),
            ("counts", Js::Array(Vec::new())),
            ("variables", Js::Array(Vec::new())),
            ("extraVariables", Js::Array(Vec::new())),
            ("extraRows", s("")),
            ("extraColumns", s("")),
            ("components", Js::Number(2.0)),
            ("map", s("symmetric")),
            ("tables", Js::Bool(false)),
        ],
        // P12: the decision tree.
        "stat.predictive.decision-tree" => vec![
            ("classes", Js::Bool(false)),
            ("continuous", Js::Array(Vec::new())),
            ("categorical", Js::Array(Vec::new())),
            ("prior", s("data")),
            ("priors", Js::Null),
            ("maxDepth", Js::Null),
            ("minSplit", Js::Number(10.0)),
            ("minLeaf", Js::Number(3.0)),
            ("validation", s("folds")),
            ("folds", Js::Number(10.0)),
            ("share", Js::Number(0.3)),
            ("groups", Js::Null),
            ("seed", Js::Number(1.0)),
            ("size", s("one-se")),
            ("leaves", Js::Null),
        ],
        // P11: discriminant analysis.
        "stat.multivariate.discriminant" => vec![
            ("method", s("linear")),
            ("prior", s("equal")),
            ("priors", Js::Null),
            ("cross", Js::Bool(true)),
            ("every", Js::Bool(false)),
            ("summary", Js::Bool(false)),
        ],
        // P12: the random forest.
        "stat.predictive.random-forest" => vec![
            ("classes", Js::Bool(false)),
            ("event", Js::Null),
            ("continuous", Js::Array(Vec::new())),
            ("categorical", Js::Array(Vec::new())),
            ("groups", Js::Null),
            ("trees", Js::Number(300.0)),
            ("tries", Js::Null),
            ("minLeaf", Js::Null),
            ("prior", s("data")),
            ("validation", s("oob")),
            ("folds", Js::Number(10.0)),
            ("share", Js::Number(0.3)),
            ("seed", Js::Number(1.0)),
        ],
        // P12: gradient boosting.
        "stat.predictive.gradient-boosting" => vec![
            ("classes", Js::Bool(false)),
            ("event", Js::Null),
            ("continuous", Js::Array(Vec::new())),
            ("categorical", Js::Array(Vec::new())),
            ("groups", Js::Null),
            ("trees", Js::Number(300.0)),
            ("rate", Js::Number(0.1)),
            ("limit", s("depth")),
            ("size", Js::Number(3.0)),
            ("minLeaf", Js::Number(5.0)),
            ("sample", Js::Number(0.5)),
            ("tries", Js::Null),
            ("choose", Js::Bool(true)),
            ("validation", s("auto")),
            ("folds", Js::Number(5.0)),
            ("share", Js::Number(0.3)),
            ("prior", s("data")),
            ("seed", Js::Number(1.0)),
        ],
        // P12: model comparison.
        "stat.predictive.model-comparison" => vec![
            ("classes", Js::Bool(false)),
            ("event", Js::Null),
            ("continuous", Js::Array(Vec::new())),
            ("categorical", Js::Array(Vec::new())),
            ("groups", Js::Null),
            ("candidates", Js::Array(["linear", "interactions", "quadratic", "tree", "forest", "boosting"].map(s).to_vec())),
            ("measure", s("loss")),
            ("folds", Js::Number(10.0)),
            ("alpha", Js::Number(0.05)),
            ("seed", Js::Number(1.0)),
        ],
        // P11: factor analysis.
        "stat.multivariate.factor" => vec![
            ("source", s("data")),
            ("n", Js::Null),
            ("matrix", s("correlation")),
            ("method", s("principal")),
            ("factors", Js::Null),
            ("rotation", s("varimax")),
            ("gamma", Js::Null),
            ("normalize", Js::Bool(true)),
            ("sort", Js::Bool(false)),
            ("residuals", Js::Bool(false)),
            ("scores", Js::Bool(false)),
        ],
        // P9: principal components and item analysis.
        "stat.multivariate.principal-components" => {
            vec![("matrix", s("correlation")), ("components", Js::Null), ("scores", Js::Bool(false))]
        }
        "stat.multivariate.item" => vec![("standardize", Js::Bool(false))],
        "stat.time-series.moving-average" => {
            vec![("length", Js::Number(3.0)), ("centered", Js::Bool(false)), ("forecasts", Js::Number(0.0)), ("origin", Js::Null)]
        }
        "stat.time-series.single-exponential" => {
            vec![("optimal", Js::Bool(true)), ("alpha", Js::Number(0.2)), ("forecasts", Js::Number(0.0)), ("origin", Js::Null)]
        }
        "stat.time-series.double-exponential" => vec![
            ("optimal", Js::Bool(true)),
            ("alpha", Js::Number(0.2)),
            ("gamma", Js::Number(0.2)),
            ("forecasts", Js::Number(0.0)),
            ("origin", Js::Null),
        ],
        "stat.quality.oee" => vec![
            ("entry", s("columns")),
            ("labels", Js::Null),
            ("planned", Js::Null),
            ("downtime", Js::Null),
            ("breakdowns", Js::Null),
            ("setups", Js::Null),
            ("smallStops", Js::Null),
            ("cycle", Js::Null),
            ("cycleValue", Js::Null),
            ("total", Js::Null),
            ("good", Js::Null),
            ("startupRejects", Js::Null),
            (
                "numbers",
                Js::Object(
                    ["planned", "downtime", "breakdowns", "setups", "smallStops", "total", "good", "startupRejects"]
                        .iter()
                        .map(|key| ((*key).to_owned(), Js::Null))
                        .collect(),
                ),
            ),
            ("timeUnit", s("minutes")),
            ("cycleUnit", s("seconds")),
        ],
        // P9: Winters' method.
        id if id.starts_with("assistant.") => crate::assistant::defaults(id),
        // P11: the expanded gage R&R.
        "stat.quality.gage.expanded" => vec![
            ("operator", Js::Number(-1.0)),
            ("factors", Js::Array(Vec::new())),
            ("fixed", Js::Array(Vec::new())),
            ("process", Js::Array(Vec::new())),
            ("nested", Js::Array(Vec::new())),
            ("model", s("twoWay")),
            ("terms", Js::Array(Vec::new())),
            ("alpha", Js::Number(0.05)),
            ("multiplier", Js::Number(6.0)),
            ("lower", Js::Null),
            ("upper", Js::Null),
            ("tolerance", Js::Null),
            ("historical", Js::Null),
        ],
        // P11: the mixed effects model.
        "stat.anova.mixed" => vec![
            ("fixed", Js::Array(Vec::new())),
            ("covariates", Js::Array(Vec::new())),
            ("nested", Js::Array(Vec::new())),
            ("model", s("twoWay")),
            ("terms", Js::Array(Vec::new())),
            ("method", s("reml")),
            ("test", s("kenwardRoger")),
            ("means", Js::Bool(true)),
            ("comparisons", Js::Bool(true)),
            ("residuals", Js::Bool(true)),
            ("predict", Js::Bool(false)),
            ("level", Js::Number(95.0)),
        ],
        // P11: Cox regression and repairable systems.
        "stat.reliability.cox" => vec![
            ("start", Js::Null),
            ("status", Js::Null),
            ("censored", Js::Null),
            ("continuous", Js::Array(Vec::new())),
            ("categorical", Js::Array(Vec::new())),
            ("model", s("linear")),
            ("strata", Js::Array(Vec::new())),
            ("cluster", Js::Null),
            ("ties", s("efron")),
            ("level", Js::Number(95.0)),
            ("transform", s("km")),
            ("times", Js::Array(Vec::new())),
            ("residuals", Js::Bool(true)),
            ("predict", Js::Bool(false)),
        ],
        "stat.reliability.repairable" => vec![
            ("status", Js::Null),
            ("ended", Js::Null),
            ("system", Js::Null),
            ("group", Js::Null),
            ("cost", Js::Null),
            ("model", s("power-law")),
            ("method", s("ml")),
            ("level", Js::Number(95.0)),
            ("at", Js::Array(Vec::new())),
            ("ahead", Js::Null),
        ],
        "stat.time-series.winters" => vec![
            ("model", s("multiplicative")),
            ("level", Js::Number(0.2)),
            ("trend", Js::Number(0.2)),
            ("seasonal", Js::Number(0.2)),
            ("optimize", Js::Bool(false)),
            ("forecasts", Js::Number(0.0)),
            ("origin", Js::Null),
            ("confidence", Js::Number(95.0)),
        ],
        // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
        "stat.time-series.arima" => vec![
            ("ar", Js::Number(0.0)),
            ("difference", Js::Number(0.0)),
            ("ma", Js::Number(0.0)),
            ("seasonalAr", Js::Number(0.0)),
            ("seasonalDifference", Js::Number(0.0)),
            ("seasonalMa", Js::Number(0.0)),
            ("period", Js::Number(1.0)),
            ("constant", Js::Bool(true)),
            ("method", s("likelihood")),
            ("start", Js::Null),
            ("forecasts", Js::Number(0.0)),
            ("origin", Js::Null),
            ("confidence", Js::Number(95.0)),
            ("residuals", Js::Bool(true)),
        ],
        "stat.time-series.best-arima" => vec![
            ("difference", Js::Number(0.0)),
            ("seasonalDifference", Js::Number(0.0)),
            ("period", Js::Number(1.0)),
            ("mostAr", Js::Number(2.0)),
            ("mostMa", Js::Number(2.0)),
            ("mostSeasonalAr", Js::Number(0.0)),
            ("mostSeasonalMa", Js::Number(0.0)),
            ("mostTerms", Js::Number(6.0)),
            ("constant", s("with")),
            ("criterion", s("aicc")),
            ("forecasts", Js::Number(0.0)),
            ("origin", Js::Null),
            ("confidence", Js::Number(95.0)),
            ("residuals", Js::Bool(true)),
        ],
        "stat.time-series.dickey-fuller" => vec![
            ("terms", s("constant")),
            ("choice", s("aic")),
            ("lags", Js::Null),
            ("difference", Js::Number(0.0)),
            ("alpha", Js::Number(0.05)),
        ],
        // P11: the distribution analysis of life data.
        "stat.reliability.distribution" => vec![
            ("end", Js::Null),
            ("status", Js::Null),
            ("censored", Js::Null),
            ("stopTime", Js::Null),
            ("stopFailures", Js::Null),
            ("frequencies", Js::Null),
            ("group", Js::Null),
            ("mode", Js::Null),
            ("analysis", s("fit")),
            ("distribution", s("weibull")),
            ("distributions", Js::Array(["weibull", "lognormal", "exponential", "loglogistic"].iter().map(|d| s(d)).collect())),
            ("method", s("ml")),
            ("assumed", Js::Null),
            ("positions", s("median")),
            ("estimate", s("kaplan-meier")),
            ("cuts", Js::Array(Vec::new())),
            ("percents", Js::Array([1.0, 5.0, 10.0, 25.0, 50.0, 75.0, 90.0].iter().map(|p| Js::Number(*p)).collect())),
            ("times", Js::Array(Vec::new())),
            ("confidence", Js::Number(95.0)),
        ],
        // P11: accelerated life testing, regression with life data and probit analysis.
        "stat.reliability.accelerated-life" | "stat.reliability.life-regression" | "stat.reliability.probit" => {
            crate::settings::life_stress::defaults(id)
        }
        // P11: test plans, warranty analysis and the stability study.
        "stat.reliability.test-plans" | "stat.reliability.warranty" | "stat.reliability.stability" => crate::life_plans::defaults(id),
        "stat.quality.capability.normal" | "stat.quality.capability.summary" => vec![
            ("layout", s("column")),
            ("lsl", Js::Null),
            ("usl", Js::Null),
            ("target", Js::Null),
            ("subgroupMethod", s("pooled")),
            ("individualMethod", s("average-mr")),
            ("unbiased", Js::Bool(true)),
            ("historical", no_history(Js::Null)),
            ("tolerance", Js::Number(6.0)),
            ("confidence", Js::Null),
            ("zValues", Js::Bool(false)),
            ("tests", default_tests()),
        ],
        _ => Vec::new(),
    }
}

// ---- Writing recipes ---------------------------------------------------------------------

/// `recipeFromEntries`: a recipe of these results, in order: each one's command and the settings it
/// ran with. Results from before StatLab kept their settings are left out.
pub fn recipe_from_entries(name: &str, entries: &[Js]) -> Recipe {
    let steps = entries
        .iter()
        .filter(|entry| matches!(entry.get("kind"), Some(Js::String(kind)) if kind == "analysis"))
        .filter_map(|entry| {
            let source = entry.get("source").filter(|source| crate::entries::is_truthy(Some(source)))?;
            Some(Js::Object(vec![
                ("command".to_owned(), entry.get("analysis").cloned().unwrap_or(Js::Null)),
                ("settings".to_owned(), source.get("settings").cloned().unwrap_or(Js::Null)),
            ]))
        })
        .collect();
    Recipe { name: name.to_owned(), description: String::new(), steps, data: None }
}

/// `jsonInline`: JSON on one line, with spaces, the way a person would write it.
pub fn json_inline(value: &Js) -> String {
    match value {
        Js::Array(items) => format!("[{}]", items.iter().map(json_inline).collect::<Vec<_>>().join(", ")),
        Js::Object(entries) if entries.is_empty() => "{}".to_owned(),
        Js::Object(entries) => {
            let fields: Vec<String> =
                json::ordered(entries).into_iter().map(|(key, item)| format!("{}: {}", quoted(key), json_inline(item))).collect();
            format!("{{ {} }}", fields.join(", "))
        }
        _ => json::stringify(value),
    }
}

fn quoted(text: &str) -> String {
    let mut out = String::new();
    json::write_string(&mut out, text);
    out
}

/// A list of items, one to a line, indented under its key.
fn lines(items: &[Js], indent: &str) -> String {
    items.iter().map(|item| format!("{indent}{}", json_inline(item))).collect::<Vec<_>>().join(",\n")
}

/// `recipeText`: a recipe file: what it is, its name and description on lines of their own, its
/// data a column to a line, then one step to a line.
pub fn recipe_text(recipe: &Recipe) -> String {
    let mut out = vec![
        "{".to_owned(),
        format!("  \"format\": {},", quoted(RECIPE_FORMAT)),
        format!("  \"version\": {},", js::number_to_string(version_of(&recipe.steps))),
        format!("  \"name\": {},", quoted(&recipe.name)),
    ];
    if !recipe.description.is_empty() {
        out.push(format!("  \"description\": {},", quoted(&recipe.description)));
    }
    if let Some(data) = &recipe.data {
        if let Js::Object(entries) = data
            && entries.len() == 1
            && let Some(Js::Array(columns)) = data.get("columns")
        {
            out.extend([
                "  \"data\": {".to_owned(),
                "    \"columns\": [".to_owned(),
                lines(columns, "      "),
                "    ]".to_owned(),
                "  },".to_owned(),
            ]);
        } else {
            out.push(format!("  \"data\": {},", json_inline(data)));
        }
    }
    out.push("  \"steps\": [".to_owned());
    if !recipe.steps.is_empty() {
        out.push(lines(&recipe.steps, "    "));
    }
    out.extend(["  ]".to_owned(), "}".to_owned(), String::new()]);
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Since P12 every command of the menus is built, so one still to come is made up here.
    #[test]
    fn says_which_phase_brings_a_command_still_to_be_built() {
        let command = "stat.made-up";
        assert_eq!(why_not(command, Some(Some("P99"))), StepProblem::Planned { command: command.into(), phase: "P99".into() });
        assert_eq!(why_not(command, Some(None)), StepProblem::NotAnalysis(command.into()));
        assert_eq!(why_not(command, menu_leaf(command)), StepProblem::UnknownCommand(command.into()));
    }

    #[test]
    fn finds_code_blocks_as_the_regular_expression_does() {
        assert_eq!(code_blocks("Here:\n```json\n[1]\n```\nDone"), vec!["[1]"]);
        // A longer opening fence closes with a shorter one once the longer finds no close.
        assert_eq!(code_blocks("````\n[1]\n```"), vec!["[1]"]);
        assert_eq!(code_blocks("~~~\na\n~~~~"), Vec::<String>::new());
        assert_eq!(code_blocks("```\n```"), Vec::<String>::new());
        assert_eq!(code_blocks("```\n\n```"), vec![""]);
        assert_eq!(code_blocks("    ```\na\n```"), Vec::<String>::new());
        assert_eq!(code_blocks("```\na\n```\n```\nb\n```"), vec!["a", "b"]);
        assert_eq!(code_blocks("x\r```\na\n``` \t\r\ny"), vec!["a"]);
    }

    #[test]
    fn reads_recipes_leniently() {
        let recipe = parse_recipe("Try this:\n```\n{\"name\": \" Shafts \", \"steps\": [{\"note\": \"Hi\"}]}\n```").unwrap();
        assert_eq!(recipe.name, "Shafts");
        assert_eq!(parse_recipe("  "), Err(RecipeError::Empty));
        assert_eq!(parse_recipe("{\"format\": \"statlab-project\"}"), Err(RecipeError::Project));
        assert_eq!(parse_recipe("{\"version\": 4, \"steps\": [1]}"), Err(RecipeError::Newer("4".to_owned())));
        assert_eq!(parse_recipe("[]"), Err(RecipeError::NoSteps));
        assert!(matches!(parse_recipe("nope"), Err(RecipeError::Json(_))));
    }
}
