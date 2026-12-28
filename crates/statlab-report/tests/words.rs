//! The interface's words and the messages built from them, as v1's `src/i18n/i18n.test.ts`, and
//! the words of `src/recipes/recipe.test.ts` and `recipeData.test.ts`.

use std::collections::HashSet;

use statlab_data::recipe::StepProblem;
use statlab_data::recipe_data::DataProblem;
use statlab_data::results::ANALYSIS_IDS;
use statlab_data::settings::shape_of;
use statlab_data::shape::{Problem, ProblemKind};
use statlab_data::worksheet::ColumnType;
use statlab_report::examples::docs::{notes, rules};
use statlab_report::examples::recipe_strings::RECIPES;
use statlab_report::examples::recipe_texts::{data_problem_text, problem_text};
use statlab_report::i18n::builder::BUILDER;
use statlab_report::i18n::dialogs::DIALOGS;
use statlab_report::i18n::strings::UI;
use statlab_report::i18n::{Lang, Localized, plural, translate};
use statlab_report::views::result_strings::RESULTS;

/// `{name}` placeholders, sorted.
fn placeholders(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        rest = &rest[open + 1..];
        let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        if !name.is_empty() && rest[name.len()..].starts_with('}') {
            out.push(name);
        }
    }
    out.sort();
    out
}

const TEXT: Localized = Localized { en: "Planned for phase {phase}.", es: "Prevista para la fase {phase}." };

#[test]
fn translate_picks_the_language_and_fills_every_placeholder() {
    assert_eq!(translate(&TEXT, Lang::Es, &[("phase", "P1")]), "Prevista para la fase P1.");
    assert_eq!(translate(&Localized { en: "{a} and {a}", es: "" }, Lang::En, &[("a", "x")]), "x and x");
    // A placeholder without a value is left as it is.
    assert_eq!(translate(&TEXT, Lang::En, &[]), "Planned for phase {phase}.");
}

#[test]
fn plural_uses_the_singular_for_exactly_one() {
    let one = Localized { en: "1 row", es: "1 fila" };
    let other = Localized { en: "{count} rows", es: "{count} filas" };
    assert_eq!(plural(1.0, one, other), one);
    assert_eq!(plural(0.0, one, other), other);
    assert_eq!(plural(2.0, one, other), other);
}

#[test]
fn every_string_exists_in_both_languages_with_the_same_placeholders() {
    for (key, text) in UI.iter().chain(RESULTS).chain(DIALOGS).chain(BUILDER).chain(RECIPES).chain(statlab_report::i18n::designs::DESIGNS) {
        for lang in [Lang::En, Lang::Es] {
            assert!(!text.get(lang).trim().is_empty(), "{key} ({lang:?})");
            assert_eq!(placeholders(text.get(lang)), placeholders(text.en), "{key} ({lang:?}) placeholders");
        }
    }
}

#[test]
fn result_dialog_and_recipe_strings_are_kept_apart_with_no_name_in_two_of_them() {
    let keys = |list: &[(&'static str, Localized)]| list.iter().map(|(key, _)| *key).collect::<HashSet<_>>();
    let (ui, results, dialogs, recipes) = (keys(UI), keys(RESULTS), keys(DIALOGS), keys(RECIPES));
    for key in &results {
        assert!(!ui.contains(key) && !dialogs.contains(key), "{key}");
    }
    for key in &dialogs {
        assert!(!ui.contains(key), "{key}");
    }
    for key in &recipes {
        assert!(!ui.contains(key) && !results.contains(key) && !dialogs.contains(key), "{key}");
    }
    // Each list names each string once.
    for list in [UI, RESULTS, DIALOGS, RECIPES] {
        assert_eq!(keys(list).len(), list.len());
    }
}

#[test]
fn recipe_documentation_has_every_note_and_rule_in_both_languages() {
    for id in ANALYSIS_IDS {
        let shape = shape_of(id).unwrap();
        let mut fields: Vec<&str> = shape.fields().iter().map(|(key, _)| *key).collect();
        let notes = notes(id);
        let mut documented: Vec<&str> = notes.iter().map(|(key, _)| *key).collect();
        fields.sort_unstable();
        documented.sort_unstable();
        assert_eq!(documented, fields, "{id}");
        for text in notes.iter().map(|(_, text)| text.clone()).chain(rules(id)) {
            assert!(!text.en.trim().is_empty() && !text.es.trim().is_empty(), "{id}");
        }
    }
}

#[test]
fn puts_each_step_problem_in_words_in_either_language() {
    let setting = |path: &str, kind, expected: Option<&str>| {
        StepProblem::Setting(Problem { path: path.into(), kind, expected: expected.map(str::to_owned) })
    };
    let text = |problem: StepProblem, lang| problem_text(&problem, None, lang);
    assert_eq!(text(StepProblem::Columns(vec!["Diametre".into()]), Lang::En), "The worksheet has no column named “Diametre”.");
    assert_eq!(text(StepProblem::Columns(vec!["A".into(), "B".into()]), Lang::Es), "La hoja no tiene columnas llamadas “A”, “B”.");
    assert_eq!(text(setting("fit", ProblemKind::Expected, Some("true | false")), Lang::En), "“fit” must be true | false.");
    assert_eq!(
        text(setting("columns", ProblemKind::Missing, Some("[column name, …]")), Lang::En),
        "“columns” is missing: it takes [column name, …]."
    );
    assert_eq!(text(setting("bins", ProblemKind::Unknown, None), Lang::Es), "“bins” no es una opción de este comando.");
    assert_eq!(
        text(StepProblem::Planned { command: "stat.basic.one-proportion".into(), phase: "P2".into() }, Lang::En),
        "“stat.basic.one-proportion” is planned for phase P2; StatLab can’t run it yet."
    );
    assert_eq!(
        text(StepProblem::StepKey("comment".into()), Lang::En),
        r#"A step takes "command" and "settings", or "note" alone, not “comment”."#
    );
    assert_eq!(text(StepProblem::NoteText, Lang::Es), r#""note" debe ser texto, de hasta 100 000 caracteres."#);
}

#[test]
fn puts_each_data_problem_in_words_in_either_language() {
    let value = |column, name: &str, row, expected| DataProblem::Value { column, name: name.into(), row, expected };
    assert_eq!(
        data_problem_text(&value(2, "Day", 3, ColumnType::Date), Lang::En),
        r#"Column 2 (“Day”), row 3: a date column takes dates written as "YYYY-MM-DD" or "YYYY-MM-DD HH:MM", or null when missing."#
    );
    assert_eq!(
        data_problem_text(&value(1, "Width", 2, ColumnType::Numeric), Lang::Es),
        "Columna 1 (“Width”), fila 2: una columna numérica lleva números, o null cuando falta el valor."
    );
    assert_eq!(
        data_problem_text(&DataProblem::DuplicateName { column: 2, name: "width".into() }, Lang::En),
        "Column 2: another column is already named “width” (names are unique, ignoring case)."
    );
    assert_eq!(
        data_problem_text(&DataProblem::MoreValues { column: 1, name: "Width".into(), count: 45 }, Lang::En),
        "Column 1 (“Width”): 45 more values like these."
    );
    assert_eq!(data_problem_text(&DataProblem::DataObject, Lang::En), r#""data" must be { "columns": [ … ] }."#);
}
