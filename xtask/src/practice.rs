//! The practice exercises' files (P10): each exercise's data as the project its page opens in
//! StatLab and as CSV, beside the examples; and the tests that hold every answer an exercise
//! checks, and every number its solution quotes, to what the Rust engine gives on those data.

use statlab_data::files::csv::{csv_options_for, worksheet_to_csv};
use statlab_data::files::project::{ProjectContent, project_to_json};
use statlab_data::js;
use statlab_data::json::Js;
use statlab_report::examples::build::{EXAMPLE_AUTHOR, example_regional};
use statlab_report::examples::examples_date;
use statlab_site::Lang;
use statlab_site::articles::SITE;
use statlab_site::learning::pages::{exercise_file, exercise_page_path};
use statlab_site::learning::{Exercise, Lessons};
use statlab_site::plain_words::prose;

use crate::Result;

fn s(text: &str) -> Js {
    Js::String(text.to_owned())
}

/// The project an exercise opens: its data, and a note with the question.
fn project(exercise: &Exercise, lang: Lang) -> Result<ProjectContent> {
    let title = exercise.title.get(lang);
    let mut note = vec![title.to_owned()];
    note.extend(prose(exercise.story.get(lang)));
    note.extend(prose(exercise.task.get(lang)));
    note.push(format!("{} {SITE}{}", lang.pick("Check your answers at", "Revisa tus respuestas en"), exercise_page_path(exercise, lang)));
    let note = Js::Object(vec![
        ("createdAt".to_owned(), s(&js::to_iso_string(examples_date()).ok_or("Invalid time value")?)),
        ("author".to_owned(), s(EXAMPLE_AUTHOR)),
        ("id".to_owned(), s(&format!("e-practice-{}-{}", exercise.id, lang.code()))),
        ("kind".to_owned(), s("note")),
        ("text".to_owned(), s(&note.join("\n\n"))),
    ]);
    Ok(ProjectContent {
        worksheet: exercise.worksheet(lang),
        info: Js::Object(vec![("title".to_owned(), s(title)), ("description".to_owned(), s(exercise.description.get(lang)))]),
        output: Js::Array(vec![note]),
        report: Js::Object(vec![("toggled".to_owned(), Js::Array(Vec::new())), ("paper".to_owned(), s("auto"))]),
        workspace: Js::Null,
        plant_floor: Js::Null,
    })
}

/// Every exercise's files: their paths from the site's root, and what they hold.
pub fn practice_files(lessons: &Lessons, app: &str) -> Result<Vec<(String, Vec<u8>)>> {
    let mut files = Vec::new();
    for exercise in &lessons.exercises {
        for lang in [Lang::En, Lang::Es] {
            let content = project(exercise, lang)?;
            let text = project_to_json(&content, examples_date(), EXAMPLE_AUTHOR, app)?;
            files.push((exercise_file(exercise, lang, ".statlab")[1..].to_owned(), text.into_bytes()));
            // With the byte-order mark, so a spreadsheet reads its accents.
            let csv = format!("\u{feff}{}", worksheet_to_csv(&content.worksheet, csv_options_for(example_regional(lang.into()))));
            files.push((exercise_file(exercise, lang, ".csv")[1..].to_owned(), csv.into_bytes()));
        }
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use serde_json::Value;
    use statlab_data::files::project::parse_project;
    use statlab_data::js::to_fixed;
    use statlab_data::json;
    use statlab_data::recipe::{StepCheck, check_step};
    use statlab_data::recipe_json::step_check_json;
    use statlab_report::scripts::steps::{StepRunOptions, run_analysis_entry};
    use statlab_report::views::plain;
    use statlab_report::views::results::AnalysisResult;
    use statlab_site::learning::marking::is_answer;
    use statlab_site::learning::{Answer, parse_lessons, read_lesson_sources};

    use super::*;
    use crate::example_notes::{quoted_numbers, view_numbers};

    fn lessons() -> Lessons {
        let sources = read_lesson_sources(&crate::root().join("content/learn")).unwrap();
        let (lessons, problems) = parse_lessons(&sources);
        assert_eq!(problems, Vec::<String>::new());
        lessons
    }

    /// An exercise's steps run on its data, as a recipe runs them: each step's saved result.
    fn results(exercise: &Exercise, lang: Lang) -> std::result::Result<Vec<Value>, String> {
        let worksheet = exercise.worksheet(lang);
        let natural = |a: &str, b: &str| statlab_data::collate::natural_compare(a, b);
        exercise
            .steps_in(lang)
            .iter()
            .enumerate()
            .map(|(index, step)| {
                let at = format!("{} ({}), step {}", exercise.id, lang.code(), index + 1);
                let check = check_step(step, &worksheet);
                let StepCheck::Analysis { id, settings, .. } = &check else {
                    return Err(format!("{at} does not check: {:?}", step_check_json(&check)));
                };
                let options = StepRunOptions {
                    worksheet: &worksheet,
                    regional: example_regional(lang.into()),
                    natural: &natural,
                    now: examples_date(),
                    author: Some(EXAMPLE_AUTHOR),
                };
                let entry = run_analysis_entry(id, settings, &options, &mut crate::build::engine, "")?;
                let entry = json::to_serde(&entry);
                if entry["status"]["state"] != "done" {
                    return Err(format!("{at} failed: {}", entry["status"]));
                }
                Ok(entry["status"]["result"].clone())
            })
            .collect()
    }

    /// Every number of a result with its pointer, for whoever writes an exercise.
    fn pointers(value: &Value, at: &str, out: &mut Vec<String>) {
        match value {
            Value::Number(n) => out.push(format!("{at} = {n}")),
            Value::Object(fields) => fields.iter().for_each(|(key, value)| pointers(value, &format!("{at}/{key}"), out)),
            Value::Array(items) => items.iter().enumerate().take(40).for_each(|(i, value)| pointers(value, &format!("{at}/{i}"), out)),
            _ => {}
        }
    }

    /// The place for a language, where the groups' order in each differs: `English | Spanish`.
    fn pick(from: &str, lang: Lang) -> &str {
        match (from.split_once(" | "), lang) {
            (Some((en, _)), Lang::En) => en,
            (Some((_, es)), Lang::Es) => es,
            (None, _) => from,
        }
    }

    /// The number at `step:/pointer` in the results: a number there, or how many items a list has.
    /// `100*1:/…` is a hundred times it, for a percent, and `1+1:/…` one more, for a row counted
    /// from 0.
    fn value_at(from: &str, results: &[Value]) -> Option<f64> {
        if let Some((factor, rest)) = from.split_once('*') {
            return Some(factor.parse::<f64>().ok()? * value_at(rest, results)?);
        }
        if let Some((more, rest)) = from.split_once('+') {
            return Some(more.parse::<f64>().ok()? + value_at(rest, results)?);
        }
        let (step, pointer) = from.split_once(':')?;
        match results.get(step.parse::<usize>().ok()?.checked_sub(1)?)?.pointer(pointer)? {
            Value::Array(items) => Some(items.len() as f64),
            value => value.as_f64(),
        }
    }

    fn decimals(value: f64) -> usize {
        js::number_to_string(value).split_once('.').map_or(0, |(_, fraction)| fraction.len())
    }

    /// Each number an exercise asks for is the engine's, rounded as it is written, in both
    /// languages; and its solution quotes only numbers the results show or the story gives.
    #[test]
    fn the_answers_are_the_engines() {
        let mut problems = Vec::new();
        for exercise in &lessons().exercises {
            for lang in [Lang::En, Lang::Es] {
                let at = format!("{} ({})", exercise.id, lang.code());
                let results = match results(exercise, lang) {
                    Ok(results) => results,
                    Err(error) => {
                        problems.push(error);
                        continue;
                    }
                };
                for (index, question) in exercise.questions.iter().enumerate() {
                    let Answer::Number { answer, tolerance, from, .. } = &question.answer else { continue };
                    let at = format!("{at}, question {}", index + 1);
                    let Some(from) = from else {
                        problems.push(format!("{at}: \"from\" must say where the engine's result holds the answer"));
                        continue;
                    };
                    let Some(value) = value_at(pick(from, lang), &results) else {
                        let mut all = Vec::new();
                        results.iter().enumerate().for_each(|(step, result)| pointers(result, &format!("{}:", step + 1), &mut all));
                        problems.push(format!("{at}: no number at \"{from}\"; the results hold\n    {}", all.join("\n    ")));
                        continue;
                    };
                    if to_fixed(value, decimals(*answer)) != to_fixed(*answer, decimals(*answer)) || !is_answer(value, *answer, *tolerance)
                    {
                        problems.push(format!("{at}: the answer is written {answer} ± {tolerance}, and the engine gives {value}"));
                    }
                }
                let shown: Vec<f64> = results
                    .iter()
                    .flat_map(|result| view_numbers(&AnalysisResult::from_value(result).expect("a saved result"), lang.into()))
                    .collect();
                let mut texts = vec![("plain", exercise.plain.get(lang)), ("details", exercise.details.get(lang))];
                for question in &exercise.questions {
                    match &question.answer {
                        Answer::Number { why, .. } => texts.push(("a question's why", why.get(lang))),
                        Answer::Choices(choices) => texts.extend(choices.iter().map(|choice| ("an option's why", choice.why.get(lang)))),
                    }
                }
                for (what, text) in texts {
                    let stray: Vec<String> = quoted_numbers(text)
                        .into_iter()
                        .filter(|n| !exercise.givens.contains(&n.written))
                        .filter(|n| {
                            !shown.iter().any(|value| {
                                let scaled: &[f64] = if n.percent { &[*value, value * 100.0] } else { &[*value] };
                                scaled.iter().any(|v| to_fixed(v.abs(), n.decimals) == to_fixed(n.value, n.decimals))
                            })
                        })
                        .map(|n| n.written)
                        .collect();
                    if !stray.is_empty() {
                        problems.push(format!("{at}: {what} quotes {stray:?}, which no result shows and \"givens\" does not list"));
                    }
                }
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// The solutions' plain words keep the rules of every result's (statlab-report's `plain::check`).
    #[test]
    fn the_solutions_plain_words_are_plain() {
        let mut problems = Vec::new();
        for exercise in &lessons().exercises {
            for lang in [Lang::En, Lang::Es] {
                let found = plain::check(&prose(exercise.plain.get(lang)), lang.into());
                if let Err(problem) = found {
                    problems.push(format!("{} ({}): {problem}", exercise.id, lang.code()));
                }
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[test]
    fn the_files_open_as_projects() {
        let lessons = lessons();
        let files = practice_files(&lessons, "test").unwrap();
        assert_eq!(files.len(), lessons.exercises.len() * 4);
        for (path, data) in &files {
            let text = String::from_utf8(data.clone()).unwrap();
            if path.ends_with(".statlab") {
                assert!(parse_project(&text).is_ok(), "{path}");
            } else {
                assert!(text.starts_with('\u{feff}') && text.lines().count() > 1, "{path}");
            }
        }
    }
}
