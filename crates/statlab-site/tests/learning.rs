//! The quizzes, practice exercises and learning paths of `content/learn/` (P10): the files that are
//! refused and why, and the pages they become.

use std::path::Path;
use std::sync::LazyLock;

use statlab_site::Lang;
use statlab_site::articles::article_path;
use statlab_site::learning::pages::{exercise_page_path, hub_links, path_page_path, paths_path, practice_path};
use statlab_site::learning::{Answer, LessonSource, Lessons, PathStep, check_lessons, parse_lessons, read_lesson_sources};
use statlab_site::site::{Site, build_site, read_sources};

static SITE: LazyLock<Site> = LazyLock::new(|| {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/learn");
    let script = Some("/assets/learn-demos-0.js");
    build_site(&read_sources(&root).unwrap(), &read_lesson_sources(&root).unwrap(), "/assets/learn.css", "2026-12-25", script)
});

fn page(path: &str) -> &'static str {
    let name = format!("{}index.html", path.trim_start_matches('/'));
    &SITE.files.iter().find(|file| file.file_name == name).unwrap_or_else(|| panic!("no page {path}")).source
}

fn count(text: &str, part: &str) -> usize {
    text.matches(part).count()
}

/// What is said about one file.
fn problem(folder: &'static str, text: &str) -> String {
    parse_lessons(&[LessonSource { folder, id: "a".to_owned(), text: text.to_owned() }]).1.join("\n")
}

/// A quiz whose first question is this one, with two good ones after it.
fn quiz(first: &str) -> String {
    let choice = |text: &str, right: bool| {
        let right = if right { "\"right\": true, " } else { "" };
        format!(
            "{{ {right}\"text\": {{ \"en\": \"{text}\", \"es\": \"{text}\" }}, \"why\": {{ \"en\": \"Because.\", \"es\": \"Porque sí.\" }} }}"
        )
    };
    let good = |n: u8| {
        format!(
            "{{ \"text\": {{ \"en\": \"Question {n}?\", \"es\": \"¿Pregunta {n}?\" }}, \"options\": [{}, {}] }}",
            choice("One", true),
            choice("Two", false)
        )
    };
    format!("{{ \"questions\": [{first}, {}, {}] }}", good(2), good(3))
}

const TEXT: &str = "\"text\": { \"en\": \"How many?\", \"es\": \"¿Cuántos?\" }";
const SAID: &str = "\"why\": { \"en\": \"Add.\", \"es\": \"Suma.\" }, \"hint\": { \"en\": \"Add.\", \"es\": \"Suma.\" }";

#[test]
fn a_quiz_that_is_wrong_is_refused_with_why() {
    let option = |right: &str, en: &str| {
        format!("{{ {right}\"text\": {{ \"en\": \"{en}\", \"es\": \"{en}\" }}, \"why\": {{ \"en\": \"Yes.\", \"es\": \"Sí.\" }} }}")
    };
    let right = "\"right\": true, ";
    let asked = |options: &[String]| quiz(&format!("{{ {TEXT}, \"options\": [{}] }}", options.join(", ")));
    assert_eq!(problem("quizzes", &asked(&[option(right, "4"), option("", "5")])), "");
    assert_eq!(problem("quizzes", &quiz(&format!("{{ {TEXT}, \"answer\": 4, \"tolerance\": 0.5, {SAID} }}"))), "");
    let cases: Vec<(String, &str)> = vec![
        ("{".to_owned(), "not JSON"),
        ("{ \"questions\": [] }".to_owned(), "a quiz has 3 to 5 questions"),
        (asked(&[option("", "4"), option("", "5")]), "has no right answer"),
        (asked(&[option(right, "4"), option(right, "5")]), "has no wrong answer"),
        (asked(&[option(right, "4"), option("", "4")]), "gives an option twice"),
        (asked(&[option(right, "4")]), "needs at least two options"),
        (quiz(&format!("{{ {TEXT}, \"answer\": \"four\", \"tolerance\": 0.5, {SAID} }}")), "\"answer\" must be a number"),
        (quiz(&format!("{{ {TEXT}, \"answer\": 4, \"tolerance\": -1, {SAID} }}")), "tolerance 0 or more"),
        (quiz(&format!("{{ {TEXT}, \"answer\": 4, \"tolerance\": 1 }}")), "missing"),
        (quiz(&format!("{{ {TEXT}, \"answers\": 4, \"tolerance\": 1, {SAID} }}")), "\"answer"),
        // A question without its Spanish.
        (quiz("{ \"text\": { \"en\": \"How many?\" }, \"options\": [] }"), "\"es\""),
        // Names the site keeps out.
        (asked(&[option(right, "A Red X search"), option("", "5")]), "trademark"),
        (asked(&[option(right, "A Kaizen event"), option("", "5")]), "kaizen as a name"),
        // A number a learner could reach that is itself right.
        (
            quiz(&format!(
                "{{ {TEXT}, \"answer\": 4, \"tolerance\": 1, {SAID}, \"traps\": [{{ \"value\": 4.5, \"why\": {{ \"en\": \"No.\", \"es\": \"No.\" }} }}] }}"
            )),
            "within the answer's tolerance",
        ),
    ];
    for (text, expected) in cases {
        let found = problem("quizzes", &text);
        assert!(found.contains(expected) && found.starts_with("content/learn/quizzes/a.json: "), "{expected}: {found:?}\n{text}");
    }
}

#[test]
fn lessons_that_point_nowhere_are_refused() {
    let words = |text: &str| format!("{{ \"en\": \"{text}\", \"es\": \"{text} es\" }}");
    let path = format!(
        "{{ \"order\": 1, \"slug\": {{ \"en\": \"a\", \"es\": \"a-es\" }}, \"title\": {t}, \"description\": {t}, \"who\": {t}, \
         \"modules\": [{{ \"title\": {t}, \"why\": {t}, \"steps\": [{{ \"article\": \"histogram\" }}, {{ \"article\": \"no-such\" }}, \
         {{ \"article\": \"histogram\" }}, {{ \"exercise\": \"no-such\" }}, {{ \"example\": \"no-such\" }}] }}], \
         \"final\": [{{ \"quiz\": \"histogram\", \"question\": 5 }}, {{ \"quiz\": \"sipoc-diagram\", \"question\": 1 }}] }}",
        t = words("T")
    );
    let source = |folder, id: &str, text: String| LessonSource { folder, id: id.to_owned(), text };
    let (lessons, problems) = parse_lessons(&[
        source("quizzes", "histogram", quiz(&format!("{{ {TEXT}, \"answer\": 4, \"tolerance\": 1, {SAID} }}"))),
        source("quizzes", "no-article", quiz(&format!("{{ {TEXT}, \"answer\": 4, \"tolerance\": 1, {SAID} }}"))),
        source("paths", "a", path),
    ]);
    assert_eq!(problems, Vec::<String>::new());
    let found = check_lessons(&lessons, &SITE.library).join("\n");
    for expected in [
        "quizzes/no-article: there is no article \"no-article\"",
        "there is no article \"no-such\"",
        "there is no exercise \"no-such\"",
        "there is no example \"no-such\"",
        "the article \"histogram\" comes twice",
        "the final check has no question 5 in the quiz \"histogram\"",
        "the final check asks about \"sipoc-diagram\", which is not on the path",
    ] {
        assert!(found.contains(expected), "{expected}\n{found}");
    }
}

#[test]
fn the_content_is_all_there() {
    assert_eq!(SITE.problems, Vec::<String>::new());
    let lessons = &SITE.lessons;
    let order: Vec<&str> = lessons.paths.iter().map(|path| path.id.as_str()).collect();
    assert_eq!(
        order,
        ["yellow-belt", "green-belt", "black-belt", "spc", "measurement-systems", "design-of-experiments", "dominant-cause-search"]
    );
    assert!(lessons.quizzes.len() >= 80, "{} quizzes", lessons.quizzes.len());
    assert!(lessons.exercises.len() >= 16, "{} exercises", lessons.exercises.len());
    let steps: Vec<&PathStep> = lessons.paths.iter().flat_map(|path| &path.modules).flat_map(|module| &module.steps).collect();
    for step in &steps {
        // Every article on a path checks what was understood.
        if let PathStep::Article(id) = step {
            assert!(lessons.quiz(id).is_some(), "no quiz for {id}");
        }
    }
    for exercise in &lessons.exercises {
        let on_a_path = steps.iter().any(|step| **step == PathStep::Exercise(exercise.id.clone()));
        assert!(on_a_path, "{} is on no path", exercise.id);
        // Each asks for a number and for a decision.
        let numbers = exercise.questions.iter().filter(|question| matches!(question.answer, Answer::Number { .. })).count();
        assert!(numbers > 0 && numbers < exercise.questions.len(), "{} needs a number and a decision", exercise.id);
    }
    for path in &lessons.paths {
        assert!(path.last.len() >= 6, "{}'s final check is short", path.id);
        // Only the belts' pages carry a belt's name, for the notice.
        assert_eq!(path.belt.is_some(), path.id.ends_with("-belt"), "{}", path.id);
    }
}

#[test]
fn an_article_ends_with_its_quiz_which_reads_without_javascript() {
    let article = SITE.library.get("histogram", Lang::En).unwrap();
    let html = page(&article_path(article));
    let quiz = html.split("<section class=\"quiz\"").nth(1).expect("a quiz").split("</section>").next().unwrap();
    assert!(html.contains("/assets/learn-demos-0.js"), "the page needs the script that marks");
    assert!(quiz.contains("data-quiz=\"quiz/histogram\" data-lang=\"en\""));
    let questions = SITE.lessons.quiz("histogram").unwrap().questions.len();
    assert_eq!(count(quiz, "<fieldset><legend>"), questions);
    // What only works with the script stays hidden until it starts; the answers are closed.
    assert_eq!(count(quiz, "<button"), questions + 1);
    assert_eq!(count(quiz, " hidden>Check answer</button>"), questions);
    assert!(quiz.contains("<details class=\"quiz__answers\"><summary>Answers and why</summary>"));
    assert!(!quiz.contains("<details class=\"quiz__answers\" open"));
    // Each question's feedback is a live region, empty until there is something to say.
    assert_eq!(count(quiz, "role=\"status\""), questions);
    for question in &SITE.lessons.quiz("histogram").unwrap().questions {
        if let Answer::Choices(choices) = &question.answer {
            for choice in choices {
                assert_eq!(count(quiz, &statlab_site::escape_html(&choice.why.en)), 1, "{}", choice.why.en);
            }
        }
    }
    let spanish = page(&article_path(SITE.library.get("histogram", Lang::Es).unwrap()));
    assert!(spanish.contains("<summary>Respuestas y por qué</summary>") && spanish.contains("Comprueba lo que entendiste"));
    // The way on from here.
    let on = SITE.lessons.paths.iter().find(|path| path.id == "yellow-belt").unwrap();
    assert!(html.contains(&format!("<a href=\"{}\">", path_page_path(on, Lang::En))), "the paths it is on");
}

#[test]
fn an_exercise_opens_its_data_in_statlab_and_checks_its_answers() {
    for exercise in &SITE.lessons.exercises {
        for (lang, open, solution) in
            [(Lang::En, "Open the data in StatLab", "Worked solution"), (Lang::Es, "Abrir los datos en StatLab", "Solución paso a paso")]
        {
            let html = page(&exercise_page_path(exercise, lang));
            let file = format!("/examples/{}/practice/{}", lang.code(), exercise.slug.get(lang));
            assert!(
                html.contains(&format!("href=\"/?open={file}.statlab\" target=\"_blank\" rel=\"noopener\">{open}</a>")),
                "{}",
                exercise.id
            );
            assert!(html.contains(&format!("href=\"{file}.csv\" download>")), "{}", exercise.id);
            assert_eq!(count(html, "<fieldset><legend>"), exercise.questions.len());
            assert!(html.contains(&format!("<details class=\"solution\" id=\"solution\"><summary>{solution}</summary>")));
            assert_eq!(count(html, "<h1>"), 1);
            assert!(!html.contains("{menu:") && !html.contains("](learn:"), "{} has a mark left", exercise.id);
            assert!(html.contains("\"learningResourceType\":\"Exercise\"") && html.contains("\"isAccessibleForFree\":true"));
        }
        // The article it practices links to it.
        let article = SITE.library.get(&exercise.article, Lang::Es).unwrap();
        assert!(page(&article_path(article)).contains(&exercise_page_path(exercise, Lang::Es)), "{}", exercise.id);
    }
    let index = page(&practice_path(Lang::Es));
    assert!(SITE.lessons.exercises.iter().all(|exercise| index.contains(&exercise_page_path(exercise, Lang::Es))));
}

#[test]
fn a_path_reads_as_a_plan_and_a_belt_is_no_certification() {
    for path in &SITE.lessons.paths {
        for (lang, notice, stays) in [
            (Lang::En, "It is not a certification", "It is not sent anywhere"),
            (Lang::Es, "No es una certificación", "No se envía a ningún lado"),
        ] {
            let html = page(&path_page_path(path, lang));
            assert_eq!(html.contains(notice), path.belt.is_some(), "{} ({})", path.id, lang.code());
            assert!(html.contains(stays), "{} says where the progress is kept", path.id);
            let steps: Vec<&PathStep> = path.modules.iter().flat_map(|module| &module.steps).collect();
            assert_eq!(count(html, "<li class=\"path-step\""), steps.len());
            for step in steps {
                if let PathStep::Article(id) = step {
                    let at = article_path(SITE.library.get(id, lang).unwrap());
                    assert!(
                        html.contains(&format!("<a href=\"{at}\">")) && html.contains(&format!("<a href=\"{at}#quiz\" aria-label=")),
                        "{id}"
                    );
                }
            }
            // The boxes to tick and the progress wait for the script; the plan does not.
            assert_eq!(count(html, "<label class=\"tick\" hidden>"), count(html, "class=\"tick\""));
            assert!(html.contains("aria-labelledby=\"progress-title\" hidden>"));
            assert_eq!(count(html, "<fieldset><legend>"), path.last.len());
            assert!(html.contains("\"learningResourceType\":\"Learning path\""));
        }
    }
}

#[test]
fn every_new_page_is_in_the_sitemap_with_its_translation_and_the_hub_leads_to_them() {
    let sitemap = &SITE.files.iter().find(|file| file.file_name == "sitemap.xml").unwrap().source;
    let mut pairs = vec![(paths_path(Lang::En), paths_path(Lang::Es)), (practice_path(Lang::En), practice_path(Lang::Es))];
    pairs.extend(SITE.lessons.paths.iter().map(|p| (path_page_path(p, Lang::En), path_page_path(p, Lang::Es))));
    pairs.extend(SITE.lessons.exercises.iter().map(|e| (exercise_page_path(e, Lang::En), exercise_page_path(e, Lang::Es))));
    assert_eq!((paths_path(Lang::En).as_str(), paths_path(Lang::Es).as_str()), ("/learn/paths/", "/es/aprende/rutas/"));
    for (en, es) in pairs {
        for (own, other, lang) in [(&en, &es, "es"), (&es, &en, "en")] {
            assert!(sitemap.contains(&format!("<loc>https://statlab.cc{own}</loc>")), "{own}");
            let html = page(own);
            assert!(html.contains(&format!("hreflang=\"{lang}\" href=\"https://statlab.cc{other}\"")), "{own}");
            assert!(html.contains(&format!("<link rel=\"canonical\" href=\"https://statlab.cc{own}\"")), "{own}");
        }
    }
    for (lang, hub) in [(Lang::En, "/learn/"), (Lang::Es, "/es/aprende/")] {
        assert!(page(hub).contains(&paths_path(lang)) && page(hub).contains(&practice_path(lang)));
    }
    // A site with no lessons has no way in to them.
    assert_eq!(hub_links(&Lessons::default(), Lang::En), "");
}
