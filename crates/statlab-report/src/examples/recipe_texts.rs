//! What is wrong with a recipe, its steps or its data, in words (v1's `problemText`, `errorText`
//! and `recipeLog` in `src/recipes/recipe.ts`, and `dataProblemText` in `src/recipes/recipeData.ts`),
//! each translated at once, as the command line uses them. The variables are given in v1's order,
//! since `translate` fills them in that order.

use crate::examples::docs;
use crate::examples::recipe_strings as words;
use crate::i18n::{Lang, Localized, plural, strings as ui, translate};
use statlab_data::data_steps::ChangeProblem;
use statlab_data::formula::{FormulaError, FormulaErrorCode};
use statlab_data::recipe::{RecipeError, StepProblem};
use statlab_data::recipe_data::DataProblem;
use statlab_data::shape::ProblemKind;
use statlab_data::worksheet::ColumnType;

/// `MAX_NAME` in v1's `src/recipes/recipeData.ts`.
const MAX_NAME: usize = 200;

pub fn quote(text: &str) -> String {
    format!("“{text}”")
}

fn t(text: &Localized, lang: Lang, vars: &[(&str, &str)]) -> String {
    translate(text, lang, vars)
}

/// `problemText`: one problem with a step, for the step's command `id` if it has one.
pub fn problem_text(problem: &StepProblem, id: Option<&str>, lang: Lang) -> String {
    match problem {
        StepProblem::NoCommand => t(&words::recipeNoCommand, lang, &[]),
        StepProblem::UnknownCommand(command) => t(&words::recipeUnknownCommand, lang, &[("command", command)]),
        StepProblem::Planned { command, phase } => t(&words::recipePlanned, lang, &[("command", command), ("phase", phase)]),
        StepProblem::NotAnalysis(command) => t(&words::recipeNotAnalysis, lang, &[("command", command)]),
        StepProblem::StepKey(key) => t(&words::recipeStepKey, lang, &[("key", key)]),
        StepProblem::NoteText => t(&words::recipeNoteText, lang, &[]),
        StepProblem::Columns(names) => {
            let text = if names.len() == 1 { words::recipeNoColumn } else { words::recipeNoColumns };
            let names: Vec<String> = names.iter().map(|name| quote(name)).collect();
            t(&text, lang, &[("names", &names.join(", "))])
        }
        StepProblem::Setting(problem) => {
            if problem.path.is_empty() {
                return t(&words::recipeSettingsObject, lang, &[]);
            }
            let text = match problem.kind {
                ProblemKind::Missing => words::recipeSettingMissing,
                ProblemKind::Unknown => words::recipeSettingUnknown,
                ProblemKind::Expected => words::recipeSettingExpected,
            };
            t(&text, lang, &[("path", &problem.path), ("expected", problem.expected.as_deref().unwrap_or_default())])
        }
        StepProblem::Change(problem) => change_text(problem, lang),
        StepProblem::Rules => {
            let rules = id.and_then(docs::rules).unwrap_or_else(docs::no_rules);
            format!("{} {}", words::recipeRules.get(lang), rules.get(lang))
        }
    }
}

/// `errorText`: why a text is not a recipe.
pub fn error_text(error: &RecipeError, lang: Lang) -> String {
    match error {
        RecipeError::Empty => t(&words::recipeEmpty, lang, &[]),
        RecipeError::Json(detail) => t(&words::recipeJson, lang, &[("detail", detail)]),
        RecipeError::Shape => t(&words::recipeShape, lang, &[]),
        RecipeError::Project => t(&words::recipeProject, lang, &[]),
        RecipeError::Newer(version) => t(&words::recipeNewer, lang, &[("version", version)]),
        RecipeError::NoSteps => t(&words::recipeNoSteps, lang, &[]),
        RecipeError::TooMany(max) => t(&words::recipeTooMany, lang, &[("max", max)]),
    }
}

/// `recipeLog`: the log line for a recipe that ran `ready` of its `count` steps, as the text and the
/// variables the Output pane fills in (in both languages, since a project file keeps them so).
pub fn recipe_log(name: &str, ready: usize, count: usize) -> (Localized, Vec<(&'static str, String)>) {
    let quoted = if name.is_empty() { String::new() } else { format!(" {}", quote(name)) };
    if ready < count {
        (words::runRecipeLogSome, vec![("ready", ready.to_string()), ("count", count.to_string()), ("name", quoted)])
    } else {
        (plural(count as f64, words::runRecipeLogOne, words::runRecipeLogAll), vec![("count", count.to_string()), ("name", quoted)])
    }
}

/// `dataProblemText`: what is wrong with a recipe's data.
pub fn data_problem_text(problem: &DataProblem, lang: Lang) -> String {
    match problem {
        DataProblem::DataObject => t(&words::dataObject, lang, &[]),
        DataProblem::DataKey(key) => t(&words::dataKey, lang, &[("key", key)]),
        DataProblem::NoColumns => t(&words::dataNoColumns, lang, &[]),
        DataProblem::TooManyColumns(max) => t(&words::dataTooManyColumns, lang, &[("max", max)]),
        DataProblem::TooManyValues(max) => t(&words::dataTooManyValues, lang, &[("max", max)]),
        DataProblem::ColumnObject { column } => t(&words::dataColumnObject, lang, &[("column", &column.to_string())]),
        DataProblem::ColumnKey { column, name, key } => {
            t(&words::dataColumnKey, lang, &[("column", &column.to_string()), ("name", name), ("key", key)])
        }
        DataProblem::ColumnName { column } => {
            t(&words::dataColumnName, lang, &[("column", &column.to_string()), ("max", &MAX_NAME.to_string())])
        }
        DataProblem::DuplicateName { column, name } => {
            t(&words::dataDuplicateName, lang, &[("column", &column.to_string()), ("name", name)])
        }
        DataProblem::ColumnType { column, name } => t(&words::dataColumnType, lang, &[("column", &column.to_string()), ("name", name)]),
        DataProblem::ColumnValues { column, name } => t(&words::dataColumnValues, lang, &[("column", &column.to_string()), ("name", name)]),
        DataProblem::Value { column, name, row, expected } => {
            let expected = match expected {
                ColumnType::Numeric => words::dataExpectNumeric,
                ColumnType::Text => words::dataExpectText,
                ColumnType::Date => words::dataExpectDate,
            };
            let text = format!("{} {}", words::dataValue.get(lang), expected.get(lang));
            let mut out = text;
            for (key, value) in [("column", column.to_string()), ("name", name.clone()), ("row", row.to_string())] {
                out = out.replace(&format!("{{{key}}}"), &value);
            }
            out
        }
        DataProblem::MoreValues { column, name, count } => {
            t(&words::dataMoreValues, lang, &[("column", &column.to_string()), ("name", name), ("count", &count.to_string())])
        }
    }
}

/// `recipeStartLog`: the log line for a recipe that started a new project with its own `rows` of data.
pub fn recipe_start_log(name: &str, rows: usize) -> (Localized, Vec<(&'static str, String)>) {
    let quoted = if name.is_empty() { String::new() } else { format!(" {}", quote(name)) };
    (plural(rows as f64, words::runRecipeLogStartedOne, words::runRecipeLogStarted), vec![("rows", rows.to_string()), ("name", quoted)])
}

/// A formula error in words, with where it is (`formulaMessage`): "There is no column named
/// “Diametr”. (at character 1)"
pub fn formula_message(error: &FormulaError, lang: Lang) -> String {
    use FormulaErrorCode as Code;
    let text = match error.code {
        Code::Empty => ui::formulaEmpty,
        Code::Unexpected => ui::formulaUnexpected,
        Code::UnexpectedEnd => ui::formulaUnexpectedEnd,
        Code::Unclosed => ui::formulaUnclosed,
        Code::UnterminatedText => ui::formulaUnterminated,
        Code::UnknownColumn => ui::formulaUnknownColumn,
        Code::UnknownFunction => ui::formulaUnknownFunction,
        Code::Arguments => ui::formulaArguments,
        Code::NeedsNumbers => ui::formulaNeedsNumbers,
        Code::NeedsText => ui::formulaNeedsText,
        Code::NeedsDates => ui::formulaNeedsDates,
        Code::CannotCompare => ui::formulaCannotCompare,
        Code::IfTypes => ui::formulaIfTypes,
        Code::ReservedName => ui::formulaReservedName,
        Code::UnknownName => ui::formulaUnknownName,
        Code::TooComplex => ui::formulaTooComplex,
    };
    let message = translate(&text, lang, &[("detail", error.detail.as_deref().unwrap_or_default())]);
    if error.code == Code::Empty {
        return message;
    }
    let position = (error.position + 1).to_string();
    translate(&ui::previewAt, lang, &[("message", &message), ("position", &position)])
}

/// What a Data or Calc step cannot do, in words.
pub fn change_text(problem: &ChangeProblem, lang: Lang) -> String {
    let max = if lang == Lang::Es { "1.000.000" } else { "1,000,000" };
    match problem {
        ChangeProblem::Column => t(&words::recipeNotOnSheet, lang, &[]),
        ChangeProblem::Formula(error) => t(&words::recipeFormula, lang, &[("problem", &formula_message(error, lang))]),
        ChangeProblem::Condition => t(&ui::conditionNotLogical, lang, &[]),
        ChangeProblem::ConditionOrRows => t(&words::recipeConditionOrRows, lang, &[]),
        ChangeProblem::Rows => t(&ui::badRowNumbers, lang, &[]),
        ChangeProblem::SameColumn => t(&words::recipeSameColumn, lang, &[]),
        ChangeProblem::NoDates => t(&words::recipeNoDates, lang, &[]),
        ChangeProblem::NoNumbers => t(&words::recipeNoNumbers, lang, &[]),
        ChangeProblem::Pattern => t(&words::recipePattern, lang, &[("max", max)]),
        ChangeProblem::TooMany => t(&words::recipeTooManyValues, lang, &[("max", max)]),
        ChangeProblem::Parameters => t(&words::recipeParameters, lang, &[]),
    }
}
