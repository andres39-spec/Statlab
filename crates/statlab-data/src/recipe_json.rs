//! Recipes, steps, settings and their problems as JSON, in the shapes v1's TypeScript gives them
//! (`parseRecipe`, `checkStep`, `readRecipeData`, `prepareRecipe`, `readSettings`), for the
//! commands that run them side by side and, later, for the interface.

use serde_json::{Value as Json, json};

use crate::json::{self, Js};
use crate::recipe::{Recipe, RecipeError, StepCheck, StepProblem};
use crate::recipe_data::{DataProblem, PreparedRecipe};
use crate::settings::Reading;
use crate::shape::Problem;
use crate::worksheet::{ColumnType, Worksheet};

fn worksheet_json(worksheet: &Worksheet) -> Json {
    serde_json::to_value(worksheet).unwrap_or(Json::Null)
}

pub fn recipe_json(recipe: &Recipe) -> Json {
    let mut out = json!({
        "name": recipe.name,
        "description": recipe.description,
        "steps": json::to_serde(&Js::Array(recipe.steps.clone())),
    });
    if let Some(data) = &recipe.data {
        out["data"] = json::to_serde(data);
    }
    out
}

/// A recipe as the TypeScript passes it around: `{ name, description, steps, data? }`.
pub fn recipe_from_js(value: &Js) -> Option<Recipe> {
    let text = |key: &str| match value.get(key) {
        Some(Js::String(text)) => text.clone(),
        _ => String::new(),
    };
    let Some(Js::Array(steps)) = value.get("steps") else { return None };
    Some(Recipe { name: text("name"), description: text("description"), steps: steps.clone(), data: value.get("data").cloned() })
}

pub fn recipe_error_json(error: &RecipeError) -> Json {
    match error {
        RecipeError::Empty => json!({ "kind": "empty" }),
        RecipeError::Json(detail) => json!({ "kind": "json", "detail": detail }),
        RecipeError::Shape => json!({ "kind": "shape" }),
        RecipeError::Project => json!({ "kind": "project" }),
        RecipeError::Newer(version) => json!({ "kind": "newer", "version": version }),
        RecipeError::NoSteps => json!({ "kind": "no-steps" }),
        RecipeError::TooMany(max) => json!({ "kind": "too-many", "max": max }),
    }
}

pub fn problem_json(problem: &Problem) -> Json {
    let mut out = json!({ "path": problem.path, "kind": problem.kind.as_str() });
    if let Some(expected) = &problem.expected {
        out["expected"] = json!(expected);
    }
    out
}

fn step_problem_json(problem: &StepProblem) -> Json {
    match problem {
        StepProblem::NoCommand => json!({ "kind": "no-command" }),
        StepProblem::UnknownCommand(command) => json!({ "kind": "unknown-command", "command": command }),
        StepProblem::Planned { command, phase } => json!({ "kind": "planned", "command": command, "phase": phase }),
        StepProblem::NotAnalysis(command) => json!({ "kind": "not-analysis", "command": command }),
        StepProblem::StepKey(key) => json!({ "kind": "step-key", "key": key }),
        StepProblem::NoteText => json!({ "kind": "note-text" }),
        StepProblem::Columns(names) => json!({ "kind": "columns", "names": names }),
        StepProblem::Setting(problem) => json!({ "kind": "setting", "problem": problem_json(problem) }),
        StepProblem::Rules => json!({ "kind": "rules" }),
        StepProblem::Change(problem) => json!({ "kind": "change", "problem": format!("{problem:?}") }),
    }
}

pub fn step_check_json(check: &StepCheck) -> Json {
    match check {
        StepCheck::Analysis { id, settings, columns } => {
            json!({ "ok": true, "kind": "analysis", "id": id, "settings": json::to_serde(settings), "columns": columns })
        }
        StepCheck::Data { id, settings, columns } => {
            json!({ "ok": true, "kind": "data", "id": id, "settings": json::to_serde(settings), "columns": columns })
        }
        StepCheck::Note(text) => json!({ "ok": true, "kind": "note", "text": text }),
        StepCheck::Bad { id, problems } => {
            let mut out = json!({ "ok": false, "problems": problems.iter().map(step_problem_json).collect::<Vec<_>>() });
            if let Some(id) = id {
                out["id"] = json!(id);
            }
            out
        }
    }
}

fn type_name(kind: ColumnType) -> &'static str {
    match kind {
        ColumnType::Numeric => "numeric",
        ColumnType::Text => "text",
        ColumnType::Date => "date",
    }
}

pub fn data_problem_json(problem: &DataProblem) -> Json {
    match problem {
        DataProblem::DataObject => json!({ "kind": "data-object" }),
        DataProblem::DataKey(key) => json!({ "kind": "data-key", "key": key }),
        DataProblem::NoColumns => json!({ "kind": "no-columns" }),
        DataProblem::TooManyColumns(max) => json!({ "kind": "too-many-columns", "max": max }),
        DataProblem::TooManyValues(max) => json!({ "kind": "too-many-values", "max": max }),
        DataProblem::ColumnObject { column } => json!({ "kind": "column-object", "column": column }),
        DataProblem::ColumnKey { column, name, key } => json!({ "kind": "column-key", "column": column, "name": name, "key": key }),
        DataProblem::ColumnName { column } => json!({ "kind": "column-name", "column": column }),
        DataProblem::DuplicateName { column, name } => json!({ "kind": "duplicate-name", "column": column, "name": name }),
        DataProblem::ColumnType { column, name } => json!({ "kind": "column-type", "column": column, "name": name }),
        DataProblem::ColumnValues { column, name } => json!({ "kind": "column-values", "column": column, "name": name }),
        DataProblem::Value { column, name, row, expected } => {
            json!({ "kind": "value", "column": column, "name": name, "row": row, "expected": type_name(*expected) })
        }
        DataProblem::MoreValues { column, name, count } => json!({ "kind": "more-values", "column": column, "name": name, "count": count }),
    }
}

pub fn recipe_data_json(read: &Result<Worksheet, Vec<DataProblem>>) -> Json {
    match read {
        Ok(worksheet) => json!({ "worksheet": worksheet_json(worksheet) }),
        Err(problems) => json!({ "problems": problems.iter().map(data_problem_json).collect::<Vec<_>>() }),
    }
}

pub fn prepared_json(recipe: &Recipe, prepared: &PreparedRecipe) -> Json {
    let (commands, ready, notes) = prepared.counts;
    json!({
        "recipe": recipe_json(recipe),
        "data": prepared.data.as_ref().map_or(Json::Null, worksheet_json),
        "dataProblems": prepared.data_problems.iter().map(data_problem_json).collect::<Vec<_>>(),
        "worksheet": worksheet_json(&prepared.worksheet),
        "checks": prepared.checks.iter().map(step_check_json).collect::<Vec<_>>(),
        "counts": { "commands": commands, "ready": ready, "notes": notes },
    })
}

pub fn reading_json(reading: &Reading) -> Json {
    match reading {
        Reading::Settings(settings) => json!({ "settings": json::to_serde(settings) }),
        Reading::Wrong { missing, problems, invalid } => {
            json!({ "missing": missing, "problems": problems.iter().map(problem_json).collect::<Vec<_>>(), "invalid": invalid })
        }
    }
}
