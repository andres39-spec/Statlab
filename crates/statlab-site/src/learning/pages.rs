//! The lessons' part of the Learn site: the quiz at the end of an article, the practice exercises'
//! pages and list, and the learning paths' (/learn/paths/ and /es/aprende/rutas/). Every page reads
//! as it stands without JavaScript: a quiz lists its options, with the answers and why in a closed
//! `<details>`, and a path is a plan. The page's script (statlab-web's `learn` feature) then marks
//! the answers and keeps the progress.

use statlab_data::json::Js;

use super::marking::shown;
use super::{Answer, Exercise, LearningPath, Lessons, PathStep, Question, menu_marks};
use crate::articles::{Article, CATEGORIES, Library, SITE, article_path, category_name, hub_path};
use crate::markdown::{RenderOptions, render_article};
use crate::pages::{Head, head, json_ld_breadcrumbs, menu_path, obj, organization, s, short_title, site_footer, site_header};
use crate::{Lang, escape_html as esc};

/// The lessons' words.
fn w(key: &str, lang: Lang) -> &'static str {
    let (en, es) = match key {
        "quizTitle" => ("Check what you understood", "Comprueba lo que entendiste"),
        "quizIntro" => (
            "Choose an answer and check it: StatLab tells you why, and you can try again as often as you like.",
            "Elige una respuesta y revísala: StatLab te dice por qué, y puedes volver a intentarlo cuantas veces quieras.",
        ),
        "chooseMany" => ("Choose every right answer.", "Elige todas las respuestas correctas."),
        "yourNumber" => ("Your answer", "Tu respuesta"),
        "check" => ("Check answer", "Revisar respuesta"),
        "again" => ("Clear my answers", "Borrar mis respuestas"),
        "answers" => ("Answers and why", "Respuestas y por qué"),
        "right" => ("Right", "Correcta"),
        "wrong" => ("Wrong", "Incorrecta"),
        "answerIs" => ("Answer", "Respuesta"),
        "within" => ("anything within {t} counts", "vale cualquier valor a no más de {t}"),
        "ifYouGot" => ("If you got", "Si obtuviste"),
        "ifOther" => ("If you got something else", "Si obtuviste otra cosa"),
        "practiceThis" => ("Practice it with data", "Practícalo con datos"),
        "onPaths" => ("This article is on these learning paths:", "Este artículo está en estas rutas de aprendizaje:"),
        "paths" => ("Learning paths", "Rutas de aprendizaje"),
        "pathsTitle" => {
            ("Learning paths: Six Sigma belts, SPC, MSA, DOE and root cause", "Rutas de aprendizaje: cinturones Six Sigma, SPC, MSA y DOE")
        }
        "pathsDescription" => (
            "Free learning paths in order: articles, quizzes and practice exercises with data for Yellow, Green and Black Belt topics, SPC, measurement systems and experiments.",
            "Rutas de aprendizaje gratuitas y en orden: artículos, cuestionarios y ejercicios con datos para los temas de Yellow, Green y Black Belt, SPC, sistemas de medición y experimentos.",
        ),
        "pathsIntro" => (
            "A path puts the articles in an order that builds, with a quiz after each one, exercises on real-looking data and a final check. Take one from start to finish, or pick the parts you need.",
            "Una ruta pone los artículos en un orden donde cada uno se apoya en el anterior, con un cuestionario después de cada uno, ejercicios con datos como los de una planta y una revisión final. Recórrela completa o toma solo las partes que necesites.",
        ),
        "practice" => ("Practice exercises", "Ejercicios de práctica"),
        "practiceTitle" => {
            ("Practice exercises with data: SPC, capability, MSA and more", "Ejercicios de práctica con datos: SPC, capacidad, MSA y más")
        }
        "practiceDescription" => (
            "Free practice exercises for quality and process engineers: a plant situation, a data set to analyze, answers the page checks and a worked solution.",
            "Ejercicios de práctica gratuitos para ingeniería de calidad y procesos: una situación de planta, datos para analizar, respuestas que la página revisa y una solución paso a paso.",
        ),
        "practiceIntro" => (
            "Each exercise gives you a situation at a plant and its data. Open the data in StatLab, run the analysis, and check your numbers and your decision here. The situations and the data are invented.",
            "Cada ejercicio te da una situación en una planta y sus datos. Abre los datos en StatLab, corre el análisis y revisa aquí tus números y tu decisión. Las situaciones y los datos son inventados.",
        ),
        "belt" => (
            "This path covers the topics of a typical {belt} course. It is not a certification: StatLab gives no certificate, and employers and certifying bodies each set their own requirements.",
            "Esta ruta cubre los temas de un curso típico de {belt}. No es una certificación: StatLab no entrega certificados, y cada empresa y cada organismo certificador fija sus propios requisitos.",
        ),
        "whoFor" => ("Who it is for", "Para quién es"),
        "plan" => ("The plan", "El plan"),
        "article" => ("Article", "Artículo"),
        "minutes" => ("{n} min to read", "{n} min de lectura"),
        "hours" => ("about {n} hours", "unas {n} horas"),
        "exercise" => ("Exercise", "Ejercicio"),
        "example" => ("Example project", "Proyecto de ejemplo"),
        "openExample" => ("Open it in StatLab", "Ábrelo en StatLab"),
        "readReport" => ("Read its report", "Lee su reporte"),
        "quiz" => ("Quiz", "Cuestionario"),
        "questions" => ("{n} questions", "{n} preguntas"),
        "read" => ("I have read it", "Ya lo leí"),
        "gone" => ("I have gone through it", "Ya lo recorrí"),
        "finalTitle" => ("Final check", "Revisión final"),
        "finalIntro" => (
            "Questions from the path’s quizzes, mixed. If one stops you, its article is the place to go back to.",
            "Preguntas de los cuestionarios de la ruta, mezcladas. Si una te detiene, vuelve a su artículo.",
        ),
        "progress" => ("Your progress", "Tu avance"),
        "next" => ("Next:", "Sigue:"),
        "stays" => (
            "Your progress stays in this browser, on this computer. It is not sent anywhere, so it does not follow you to another computer, and clearing the browser’s data erases it.",
            "Tu avance se queda en este navegador, en esta computadora. No se envía a ningún lado, así que no te sigue a otra computadora, y se borra si limpias los datos del navegador.",
        ),
        "startOver" => ("Start this path over", "Empezar esta ruta de nuevo"),
        "startOverNote" => (
            "Steps this path shares with others are cleared there too.",
            "Los pasos que esta ruta comparte con otras también se borran ahí.",
        ),
        "eraseAll" => ("Erase all my progress", "Borrar todo mi avance"),
        "modules" => ("{n} modules", "{n} módulos"),
        "steps" => ("{n} steps", "{n} pasos"),
        "situation" => ("The situation", "La situación"),
        "data" => ("The data", "Los datos"),
        "rows" => ("rows", "filas"),
        "column" => ("Column", "Columna"),
        "first" => ("First values", "Primeros valores"),
        "openData" => ("Open the data in StatLab", "Abrir los datos en StatLab"),
        "csv" => ("Download the data (CSV)", "Descargar los datos (CSV)"),
        "openNote" => (
            "StatLab opens in a new tab with the data in the worksheet. If you have work open there, it asks before replacing it.",
            "StatLab se abre en otra pestaña con los datos en la hoja. Si tienes trabajo abierto ahí, te pregunta antes de reemplazarlo.",
        ),
        "question" => ("The question", "La pregunta"),
        "run" => ("What to run", "Qué correr"),
        "yourAnswers" => ("Your answers", "Tus respuestas"),
        "numbersNote" => ("Write numbers with a decimal point or a decimal comma.", "Escribe los números con punto o con coma decimal."),
        "solution" => ("Worked solution", "Solución paso a paso"),
        "plain" => ("In plain words", "En palabras sencillas"),
        "details" => ("The details", "Los detalles"),
        "learnFirst" => ("Read first:", "Lee primero:"),
        "hubPaths" => ("Follow a path", "Sigue una ruta"),
        "hubPathsText" => (
            "The articles in an order that builds, with quizzes and a final check: Yellow, Green and Black Belt topics, SPC, measurement systems, experiments and dominant-cause search.",
            "Los artículos en un orden donde cada uno se apoya en el anterior, con cuestionarios y una revisión final: temas de Yellow, Green y Black Belt, SPC, sistemas de medición, experimentos y búsqueda de la causa dominante.",
        ),
        "hubPracticeText" => (
            "Plant situations with data to analyze in StatLab, answers the page checks and worked solutions.",
            "Situaciones de planta con datos para analizar en StatLab, respuestas que la página revisa y soluciones paso a paso.",
        ),
        "learn" => ("Learn", "Aprende"),
        "breadcrumb" => ("Breadcrumb", "Ruta de navegación"),
        _ => unreachable!("no word {key}"),
    };
    lang.pick(en, es)
}

fn wn(key: &str, lang: Lang, n: usize) -> String {
    w(key, lang).replace("{n}", &n.to_string())
}

pub fn paths_slug(lang: Lang) -> &'static str {
    lang.pick("paths", "rutas")
}

pub fn practice_slug(lang: Lang) -> &'static str {
    lang.pick("practice", "ejercicios")
}

pub fn paths_path(lang: Lang) -> String {
    format!("{}{}/", hub_path(lang), paths_slug(lang))
}

pub fn practice_path(lang: Lang) -> String {
    format!("{}{}/", hub_path(lang), practice_slug(lang))
}

pub fn path_page_path(path: &LearningPath, lang: Lang) -> String {
    format!("{}{}/", paths_path(lang), path.slug.get(lang))
}

pub fn exercise_page_path(exercise: &Exercise, lang: Lang) -> String {
    format!("{}{}/", practice_path(lang), exercise.slug.get(lang))
}

/// Where an exercise's data are published, beside the examples, with an extension such as
/// `.statlab`.
pub fn exercise_file(exercise: &Exercise, lang: Lang, extension: &str) -> String {
    format!("/examples/{}/practice/{}{extension}", lang.code(), exercise.slug.get(lang))
}

/// The app's address that opens a project published on this site (statlab-web's `links.rs`).
pub fn open_link(file: &str) -> String {
    format!("/?open={file}")
}

/// Minutes to read an article: its words outside code blocks at 200 a minute.
pub fn minutes(body: &str) -> usize {
    let mut fenced = false;
    let mut words = 0;
    for line in body.lines() {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            words += line.split_whitespace().filter(|word| word.chars().any(char::is_alphanumeric)).count();
        }
    }
    words.div_ceil(200).max(1)
}

// ---- Questions ----------------------------------------------------------------------------------

/// The numbers a question's hint and traps name.
fn number_text(value: f64, unit: Option<&str>) -> String {
    match unit {
        Some("%") => format!("{}%", shown(value)),
        Some(unit) => format!("{} {}", shown(value), esc(unit)),
        None => shown(value),
    }
}

/// A set of questions with its answers: the quiz of an article (`key` is `quiz/<article>`), an
/// exercise's answers or a path's final check. `id` starts the ids of its parts.
pub fn questions_html(questions: &[&Question], key: &str, id: &str, lang: Lang) -> String {
    let mut items = String::new();
    let mut answers = String::new();
    for (index, question) in questions.iter().enumerate() {
        let q = format!("{id}-{}", index + 1);
        let text = esc(question.text.get(lang));
        let (kind, body, answer) = match &question.answer {
            Answer::Choices(choices) => {
                let many = question.many();
                let input = if many { "checkbox" } else { "radio" };
                let how = if many { format!("<p class=\"quiz__how\">{}</p>", w("chooseMany", lang)) } else { String::new() };
                let options: String = choices
                    .iter()
                    .enumerate()
                    .map(|(i, choice)| {
                        format!(
                            "<li><label class=\"quiz__option\"><input type=\"{input}\" name=\"{q}\" value=\"{i}\" autocomplete=\"off\"><span>{}</span></label></li>",
                            esc(choice.text.get(lang))
                        )
                    })
                    .collect();
                let whys: String = choices
                    .iter()
                    .map(|choice| {
                        format!(
                            "<li data-right=\"{}\"><strong>{}:</strong> {} <span class=\"quiz__why\">{}</span></li>",
                            choice.right,
                            w(if choice.right { "right" } else { "wrong" }, lang),
                            esc(choice.text.get(lang)),
                            esc(choice.why.get(lang))
                        )
                    })
                    .collect();
                (
                    if many { "many" } else { "one" },
                    format!("{how}<ul class=\"quiz__options\">{options}</ul>"),
                    format!("<ul class=\"quiz__whys\">{whys}</ul>"),
                )
            }
            Answer::Number { answer, tolerance, unit, why, hint, traps, .. } => {
                let unit = unit.as_ref().map(|unit| unit.get(lang));
                let after = unit.map_or(String::new(), |unit| format!(" <span class=\"quiz__unit\">{}</span>", esc(unit)));
                let field = format!(
                    "<p class=\"quiz__number\"><label for=\"{q}-number\">{}</label> <input id=\"{q}-number\" type=\"text\" inputmode=\"decimal\" autocomplete=\"off\" size=\"10\">{after}</p>",
                    w("yourNumber", lang)
                );
                let margin = if *tolerance > 0.0 {
                    format!(" ({})", w("within", lang).replace("{t}", &number_text(*tolerance, unit)))
                } else {
                    String::new()
                };
                let traps: String = traps
                    .iter()
                    .map(|trap| {
                        format!(
                            "<li data-trap=\"{}\"><strong>{} {}:</strong> <span class=\"quiz__why\">{}</span></li>",
                            trap.value,
                            w("ifYouGot", lang),
                            number_text(trap.value, unit),
                            esc(trap.why.get(lang))
                        )
                    })
                    .collect();
                (
                    "number",
                    field,
                    format!(
                        "<ul class=\"quiz__whys\"><li data-answer=\"{answer}\" data-tolerance=\"{tolerance}\"><strong>{}: {}</strong>{margin}. <span class=\"quiz__why\">{}</span></li>{traps}<li data-hint=\"true\"><strong>{}:</strong> <span class=\"quiz__why\">{}</span></li></ul>",
                        w("answerIs", lang),
                        number_text(*answer, unit),
                        esc(why.get(lang)),
                        w("ifOther", lang),
                        esc(hint.get(lang))
                    ),
                )
            }
        };
        items.push_str(&format!(
            "<li class=\"quiz__question\" data-kind=\"{kind}\"><fieldset><legend>{text}</legend>{body}</fieldset><button type=\"button\" class=\"quiz__check\" hidden>{}</button><div class=\"quiz__feedback\" role=\"status\"></div></li>",
            w("check", lang)
        ));
        answers.push_str(&format!("<li><p>{text}</p>{answer}</li>"));
    }
    format!(
        "<div class=\"quiz__body\" data-quiz=\"{key}\" data-lang=\"{lang}\">
<p class=\"quiz__saved\" hidden></p>
<ol class=\"quiz__list\">{items}</ol>
<p class=\"quiz__score\" hidden></p>
<button type=\"button\" class=\"quiz__again\" hidden>{again}</button>
<details class=\"quiz__answers\"><summary>{title}</summary><ol>{answers}</ol></details>
</div>",
        lang = lang.code(),
        again = w("again", lang),
        title = w("answers", lang),
    )
}

/// What follows an article: its quiz, the exercises on it and the paths it is on. Nothing for an
/// article with none of them.
pub fn after_article(article: &Article, lessons: &Lessons) -> String {
    let lang = article.lang;
    let mut out = String::new();
    if let Some(quiz) = lessons.quiz(&article.id) {
        let questions: Vec<&Question> = quiz.questions.iter().collect();
        out.push_str(&format!(
            "<section class=\"quiz\" id=\"quiz\" aria-labelledby=\"quiz-title\">\n<h2 id=\"quiz-title\">{}</h2>\n<p>{}</p>\n{}\n</section>\n",
            w("quizTitle", lang),
            w("quizIntro", lang),
            questions_html(&questions, &format!("quiz/{}", article.id), "q", lang)
        ));
    }
    let exercises: Vec<&Exercise> = lessons.exercises.iter().filter(|e| e.article == article.id).collect();
    if !exercises.is_empty() {
        let items: String = exercises.iter().map(|e| exercise_card(e, lang)).collect();
        out.push_str(&format!(
            "<section class=\"practice-links\" aria-labelledby=\"practice-title\">\n<h2 id=\"practice-title\">{}</h2>\n<ul class=\"cards\">{items}</ul>\n</section>\n",
            w("practiceThis", lang)
        ));
    }
    let on: Vec<String> = lessons
        .paths
        .iter()
        .filter(|path| path.modules.iter().flat_map(|m| &m.steps).any(|step| *step == PathStep::Article(article.id.clone())))
        .map(|path| format!("<a href=\"{}\">{}</a>", path_page_path(path, lang), esc(path.title.get(lang))))
        .collect();
    if !on.is_empty() {
        out.push_str(&format!("<p class=\"on-paths\">{} {}.</p>\n", w("onPaths", lang), on.join(", ")));
    }
    out
}

fn score_span(key: &str, of: usize) -> String {
    format!("<span class=\"state\" data-score=\"{key}\" data-of=\"{of}\"></span>")
}

fn exercise_card(exercise: &Exercise, lang: Lang) -> String {
    format!(
        "<li><a href=\"{}\">{}</a><p>{}</p>{}</li>",
        exercise_page_path(exercise, lang),
        esc(exercise.title.get(lang)),
        esc(exercise.description.get(lang)),
        score_span(&format!("practice/{}", exercise.id), exercise.questions.len())
    )
}

// ---- Page parts ---------------------------------------------------------------------------------

struct PageParts<'a> {
    lang: Lang,
    title: String,
    description: &'a str,
    /// Its address in each language.
    paths: (String, String),
    /// The page's trail after "Learn": names and addresses, the page itself last.
    trail: Vec<(String, String)>,
    /// What the structured data says it is.
    resource: Js,
    css: &'a str,
    script: Option<&'a str>,
    wide: bool,
}

fn page(parts: PageParts, main: &str) -> String {
    let lang = parts.lang;
    let (en, es) = &parts.paths;
    let (own, other) = lang.pick((en, es), (es, en));
    let mut trail = vec![(w("learn", lang).to_owned(), hub_path(lang).to_owned())];
    trail.extend(parts.trail);
    let crumbs: String =
        trail[..trail.len() - 1].iter().map(|(name, path)| format!("<li><a href=\"{path}\">{}</a></li>", esc(name))).collect();
    let page_head = head(Head {
        lang,
        title: format!("{} | StatLab", parts.title),
        description: parts.description.to_owned(),
        path: own.clone(),
        alternates: Some((en.clone(), es.clone())),
        article: false,
        css: parts.css,
        structured: vec![parts.resource, json_ld_breadcrumbs(&trail)],
        noindex: false,
        script: parts.script,
    });
    format!(
        "{page_head}
<body>
{}
<main id=\"main\" class=\"page{}\">
<nav class=\"crumbs\" aria-label=\"{}\"><ol>{crumbs}</ol></nav>
{main}
</main>
{}",
        site_header(lang, other),
        if parts.wide { " page--wide" } else { "" },
        w("breadcrumb", lang),
        site_footer(lang)
    )
}

/// schema.org's LearningResource, or a list of them.
fn resource(kind: &str, name: &str, description: &str, path: &str, lang: Lang, parts: Vec<(String, String)>) -> Js {
    let mut fields = vec![
        ("@context", s("https://schema.org")),
        ("@type", s("LearningResource")),
        ("learningResourceType", s(kind)),
        ("name", s(name)),
        ("description", s(description)),
        ("url", s(format!("{SITE}{path}"))),
        ("inLanguage", s(lang.code())),
        ("isAccessibleForFree", Js::Bool(true)),
        ("publisher", organization()),
    ];
    if !parts.is_empty() {
        let parts = parts
            .into_iter()
            .map(|(name, path)| obj(vec![("@type", s("LearningResource")), ("name", s(name)), ("url", s(format!("{SITE}{path}")))]))
            .collect();
        fields.push(("hasPart", Js::Array(parts)));
    }
    obj(fields)
}

/// A lesson's Markdown, its learn: links resolved and its `{menu:…}` marks filled.
fn markdown(text: &str, lang: Lang, library: &Library, at: &str, problems: &mut Vec<String>) -> String {
    let mut filled = text.to_owned();
    for (command, mark) in menu_marks(text) {
        filled = filled.replace(mark, &format!("**{}**", menu_path(command, lang).unwrap_or_default()));
    }
    let resolve = |id: &str| library.get(id, lang).map(article_path);
    let title_of = |id: &str| library.get(id, lang).map(|a| short_title(&a.title));
    let rendered = render_article(&filled, &RenderOptions { lang, resolve: &resolve, title_of: &title_of });
    problems.extend(rendered.problems.iter().map(|problem| format!("{at} ({}): {problem}", lang.code())));
    rendered.html
}

// ---- Exercises ----------------------------------------------------------------------------------

fn cell(value: Option<&Option<statlab_data::worksheet::Value>>) -> String {
    match value {
        Some(Some(statlab_data::worksheet::Value::Number(n))) => shown(*n),
        Some(Some(statlab_data::worksheet::Value::Text(text))) => esc(text),
        _ => "*".to_owned(),
    }
}

pub fn exercise_page(exercise: &Exercise, library: &Library, css: &str, script: Option<&str>, lang: Lang) -> (String, Vec<String>) {
    let mut problems = Vec::new();
    let at = format!("exercises/{}", exercise.id);
    let mut md = |text: &str| markdown(text, lang, library, &at, &mut problems);
    let title = exercise.title.get(lang);
    let path = exercise_page_path(exercise, lang);
    let columns: String = exercise
        .columns
        .iter()
        .map(|c| {
            let values = lang.pick(&c.en, &c.es);
            let first: Vec<String> = values.iter().take(5).map(|v| cell(Some(v))).collect();
            let more = if values.len() > 5 { ", …" } else { "" };
            format!("<tr><th scope=\"row\">{}</th><td>{}{more}</td></tr>", esc(c.name.get(lang)), first.join(", "))
        })
        .collect();
    let run: String = exercise
        .run
        .iter()
        .map(|step| {
            let html = md(step.get(lang));
            // One paragraph an item, without its <p>.
            let inner = html.trim().strip_prefix("<p>").and_then(|h| h.strip_suffix("</p>")).filter(|h| !h.contains("<p>"));
            format!("<li>{}</li>", inner.unwrap_or(&html))
        })
        .collect();
    let article = library.get(&exercise.article, lang);
    let read_first = article.map_or(String::new(), |a| {
        format!("<p class=\"meta\">{} <a href=\"{}\">{}</a></p>", w("learnFirst", lang), article_path(a), esc(&a.title))
    });
    let questions: Vec<&Question> = exercise.questions.iter().collect();
    let numbers = exercise.questions.iter().any(|q| matches!(q.answer, Answer::Number { .. }));
    let main = format!(
        "<article class=\"article exercise\">
<header class=\"article__header\">
<h1>{title}</h1>
{read_first}
</header>
<div class=\"prose\">
<h2 id=\"situation\">{situation_title}</h2>
{story}
<h2 id=\"data\">{data_title}</h2>
<div class=\"table-wrap\"><table><thead><tr><th scope=\"col\">{column}</th><th scope=\"col\">{first}</th></tr></thead><tbody>{columns}</tbody></table></div>
<p class=\"meta\">{rows} {rows_word}</p>
<p class=\"exercise__open\"><a class=\"button\" href=\"{open}\" target=\"_blank\" rel=\"noopener\">{open_word}</a> <a class=\"button button--quiet\" href=\"{csv}\" download>{csv_word}</a></p>
<p class=\"meta\">{open_note}</p>
<h2 id=\"question\">{question_title}</h2>
{task}
<h2 id=\"run\">{run_title}</h2>
<ol>{run}</ol>
</div>
<section class=\"quiz\" id=\"answers\" aria-labelledby=\"answers-title\">
<h2 id=\"answers-title\">{answers_title}</h2>
{numbers_note}
{questions}
</section>
<details class=\"solution\" id=\"solution\"><summary>{solution_title}</summary>
<div class=\"prose\">
<h3>{plain_title}</h3>
{plain}
<h3>{details_title}</h3>
{details}
</div>
</details>
</article>",
        title = esc(title),
        situation_title = w("situation", lang),
        story = md(exercise.story.get(lang)),
        data_title = w("data", lang),
        column = w("column", lang),
        first = w("first", lang),
        rows = exercise.rows(),
        rows_word = w("rows", lang),
        open = open_link(&exercise_file(exercise, lang, ".statlab")),
        open_word = w("openData", lang),
        csv = exercise_file(exercise, lang, ".csv"),
        csv_word = w("csv", lang),
        open_note = w("openNote", lang),
        question_title = w("question", lang),
        task = md(exercise.task.get(lang)),
        run_title = w("run", lang),
        answers_title = w("yourAnswers", lang),
        numbers_note = if numbers { format!("<p>{}</p>", w("numbersNote", lang)) } else { String::new() },
        questions = questions_html(&questions, &format!("practice/{}", exercise.id), "a", lang),
        solution_title = w("solution", lang),
        plain_title = w("plain", lang),
        plain = md(exercise.plain.get(lang)),
        details_title = w("details", lang),
        details = md(exercise.details.get(lang)),
    );
    let description = exercise.description.get(lang);
    let html = page(
        PageParts {
            lang,
            title: title.to_owned(),
            description,
            paths: (exercise_page_path(exercise, Lang::En), exercise_page_path(exercise, Lang::Es)),
            trail: vec![(w("practice", lang).to_owned(), practice_path(lang)), (title.to_owned(), path.clone())],
            resource: resource("Exercise", title, description, &path, lang, Vec::new()),
            css,
            script,
            wide: false,
        },
        &main,
    );
    (html, problems)
}

/// The exercises, by their article's topic.
pub fn practice_index(lessons: &Lessons, library: &Library, css: &str, script: Option<&str>, lang: Lang) -> String {
    let topic = |e: &Exercise| library.get(&e.article, lang).map(|a| a.category.as_str()).unwrap_or("spc");
    let sections: String = CATEGORIES
        .iter()
        .filter_map(|(category, _, _)| {
            let cards: String = lessons.exercises.iter().filter(|e| topic(e) == *category).map(|e| exercise_card(e, lang)).collect();
            (!cards.is_empty()).then(|| {
                format!(
                    "<section class=\"hub-section\" aria-labelledby=\"{category}\">\n<h2 id=\"{category}\">{}</h2>\n<ul class=\"cards\">{cards}</ul>\n</section>\n",
                    esc(category_name(category, lang))
                )
            })
        })
        .collect();
    let path = practice_path(lang);
    let main = format!(
        "<header class=\"hub-header\">\n<h1>{}</h1>\n<p class=\"lede\">{}</p>\n<p><a href=\"{}\">{}</a></p>\n</header>\n{sections}",
        w("practice", lang),
        w("practiceIntro", lang),
        paths_path(lang),
        w("paths", lang)
    );
    let parts = lessons.exercises.iter().map(|e| (e.title.get(lang).to_owned(), exercise_page_path(e, lang))).collect();
    page(
        PageParts {
            lang,
            title: w("practiceTitle", lang).to_owned(),
            description: w("practiceDescription", lang),
            paths: (practice_path(Lang::En), practice_path(Lang::Es)),
            trail: vec![(w("practice", lang).to_owned(), path.clone())],
            resource: resource("Exercises", w("practice", lang), w("practiceDescription", lang), &path, lang, parts),
            css,
            script,
            wide: true,
        },
        &main,
    )
}

// ---- Learning paths -----------------------------------------------------------------------------

/// Minutes a path takes, roughly: reading, 4 for a quiz, 20 for an exercise, 15 for an example and
/// for the final check.
fn path_minutes(path: &LearningPath, lessons: &Lessons, library: &Library, lang: Lang) -> usize {
    let steps: usize = path
        .modules
        .iter()
        .flat_map(|module| &module.steps)
        .map(|step| match step {
            PathStep::Article(id) => library.get(id, lang).map_or(0, |a| minutes(&a.body)) + if lessons.quiz(id).is_some() { 4 } else { 0 },
            PathStep::Exercise(_) => 20,
            PathStep::Example(_) => 15,
        })
        .sum();
    steps + if path.last.is_empty() { 0 } else { 15 }
}

fn hours(path: &LearningPath, lessons: &Lessons, library: &Library, lang: Lang) -> String {
    wn("hours", lang, ((path_minutes(path, lessons, library, lang) + 30) / 60).max(1))
}

fn step_html(step: &PathStep, number: usize, lessons: &Lessons, library: &Library, lang: Lang) -> String {
    let tick = |key: &str, words: &str, title: &str| {
        format!(
            "<label class=\"tick\" hidden><input type=\"checkbox\" data-mark=\"{key}\" autocomplete=\"off\" aria-label=\"{words}: {}\"><span>{words}</span></label>",
            esc(title),
            words = w(words, lang)
        )
    };
    let (keys, body) = match step {
        PathStep::Article(id) => {
            let Some(article) = library.get(id, lang) else { return String::new() };
            let path = article_path(article);
            let mut keys = format!("read/{id}");
            let quiz = lessons.quiz(id).map_or(String::new(), |quiz| {
                let n = quiz.questions.len();
                keys.push_str(&format!(" quiz/{id}"));
                format!(
                    "<span class=\"path-step__quiz\"><a href=\"{path}#quiz\" aria-label=\"{quiz_word}: {}\">{quiz_word}</a>, {} {}</span>",
                    esc(&short_title(&article.title)),
                    wn("questions", lang, n),
                    score_span(&format!("quiz/{id}"), n),
                    quiz_word = w("quiz", lang)
                )
            });
            let body = format!(
                "<p class=\"path-step__what\"><a href=\"{path}\">{}</a></p>\n<p class=\"path-step__more\"><span>{}, {}</span> {quiz}</p>\n{}",
                esc(&article.title),
                w("article", lang),
                wn("minutes", lang, minutes(&article.body)),
                tick(&format!("read/{id}"), "read", &article.title)
            );
            (keys, body)
        }
        PathStep::Exercise(id) => {
            let Some(exercise) = lessons.exercise(id) else { return String::new() };
            let key = format!("practice/{id}");
            let body = format!(
                "<p class=\"path-step__what\"><a href=\"{}\">{}</a></p>\n<p class=\"path-step__more\"><span>{}, {} {}</span></p>",
                exercise_page_path(exercise, lang),
                esc(exercise.title.get(lang)),
                w("exercise", lang),
                wn("questions", lang, exercise.questions.len()),
                score_span(&key, exercise.questions.len())
            );
            (key, body)
        }
        PathStep::Example(id) => {
            let examples = statlab_report::examples::examples();
            let Some(example) = examples.iter().find(|example| example.id == id) else { return String::new() };
            let file = |extension: &str| statlab_report::examples::example::example_path(example.file, lang.into(), extension);
            let title = example.title.get(lang.into());
            let key = format!("example/{id}");
            let body = format!(
                "<p class=\"path-step__what\"><a href=\"{}\" target=\"_blank\" rel=\"noopener\">{}</a></p>\n<p class=\"path-step__more\"><span>{}</span> <span>{}. <a href=\"{}\">{}</a></span></p>\n{}",
                open_link(&file(".statlab")),
                esc(title),
                w("example", lang),
                w("openExample", lang),
                file(".html"),
                w("readReport", lang),
                tick(&key, "gone", title)
            );
            (key, body)
        }
    };
    format!("<li class=\"path-step\" id=\"step-{number}\" data-steps=\"{keys}\">{body}</li>\n")
}

/// The box with a path's progress, which the page's script shows.
fn progress_box(keys: &[String], lang: Lang, path: Option<&LearningPath>) -> String {
    let (attribute, over, note) = match path {
        Some(_) => ("data-progress=\"path\"", "startOver", format!(" {}", w("startOverNote", lang))),
        None => ("data-progress=\"all\"", "eraseAll", String::new()),
    };
    let bar = match path {
        Some(_) => format!(
            "<p class=\"progress__bar\"><progress max=\"{}\" value=\"0\" aria-labelledby=\"progress-title\"></progress> <span class=\"progress__text\"></span></p>\n<p class=\"progress__next\">{} <a href=\"#step-1\"></a></p>\n",
            keys.len(),
            w("next", lang)
        ),
        None => String::new(),
    };
    format!(
        "<section class=\"progress\" {attribute} data-lang=\"{}\" data-steps=\"{}\" aria-labelledby=\"progress-title\" hidden>
<h2 id=\"progress-title\">{}</h2>
{bar}<p class=\"meta\">{}{note}</p>
<p class=\"progress__actions\"><button type=\"button\" class=\"progress__erase\">{}</button> <button type=\"button\" class=\"progress__undo\" hidden></button> <span class=\"progress__said\" role=\"status\"></span></p>
</section>",
        lang.code(),
        keys.join(" "),
        w("progress", lang),
        w("stays", lang),
        w(over, lang)
    )
}

pub fn path_page(path: &LearningPath, lessons: &Lessons, library: &Library, css: &str, script: Option<&str>, lang: Lang) -> String {
    let title = path.title.get(lang);
    let keys = lessons.step_keys(path);
    let mut number = 0;
    let modules: String = path
        .modules
        .iter()
        .enumerate()
        .map(|(index, module)| {
            let steps: String = module
                .steps
                .iter()
                .map(|step| {
                    number += 1;
                    step_html(step, number, lessons, library, lang)
                })
                .collect();
            format!(
                "<li class=\"path-module\"><h3 id=\"module-{}\">{}. {}</h3>\n<p>{}</p>\n<ol class=\"path-steps\">\n{steps}</ol></li>\n",
                index + 1,
                index + 1,
                esc(module.title.get(lang)),
                esc(module.why.get(lang))
            )
        })
        .collect();
    let last = lessons.final_questions(path);
    let final_check = if last.is_empty() {
        String::new()
    } else {
        format!(
            "<section class=\"quiz\" id=\"step-{}\" data-steps=\"final/{}\" aria-labelledby=\"final-title\">\n<h2 id=\"final-title\"><a href=\"#step-{}\">{}</a></h2>\n<p>{}</p>\n{}\n</section>",
            number + 1,
            path.id,
            number + 1,
            w("finalTitle", lang),
            w("finalIntro", lang),
            questions_html(&last, &format!("final/{}", path.id), "f", lang)
        )
    };
    let belt = path
        .belt
        .as_ref()
        .map_or(String::new(), |belt| format!("<p class=\"notice\">{}</p>\n", esc(&w("belt", lang).replace("{belt}", belt))));
    let own = path_page_path(path, lang);
    let main = format!(
        "<header class=\"hub-header\">
<h1>{title}</h1>
<p class=\"lede\">{description}</p>
<p class=\"meta\">{modules_count}, {steps_count}, {hours}</p>
</header>
{belt}<h2 id=\"who\">{who_title}</h2>
<p>{who}</p>
{progress}
<h2 id=\"plan\">{plan}</h2>
<ol class=\"path-modules\">
{modules}</ol>
{final_check}",
        title = esc(title),
        description = esc(path.description.get(lang)),
        modules_count = wn("modules", lang, path.modules.len()),
        steps_count = wn("steps", lang, keys.len()),
        hours = hours(path, lessons, library, lang),
        who_title = w("whoFor", lang),
        who = esc(path.who.get(lang)),
        progress = progress_box(&keys, lang, Some(path)),
        plan = w("plan", lang),
    );
    let parts = path
        .modules
        .iter()
        .flat_map(|module| &module.steps)
        .filter_map(|step| match step {
            PathStep::Article(id) => library.get(id, lang).map(|a| (a.title.clone(), article_path(a))),
            PathStep::Exercise(id) => lessons.exercise(id).map(|e| (e.title.get(lang).to_owned(), exercise_page_path(e, lang))),
            PathStep::Example(_) => None,
        })
        .collect();
    page(
        PageParts {
            lang,
            title: format!("{}: {}", title, lang.pick("learning path", "ruta de aprendizaje")),
            description: path.description.get(lang),
            paths: (path_page_path(path, Lang::En), path_page_path(path, Lang::Es)),
            trail: vec![(w("paths", lang).to_owned(), paths_path(lang)), (title.to_owned(), own.clone())],
            resource: resource("Learning path", title, path.description.get(lang), &own, lang, parts),
            css,
            script,
            wide: false,
        },
        &main,
    )
}

pub fn paths_index(lessons: &Lessons, library: &Library, css: &str, script: Option<&str>, lang: Lang) -> String {
    let cards: String = lessons
        .paths
        .iter()
        .map(|path| {
            let keys = lessons.step_keys(path);
            format!(
                "<li><a href=\"{}\">{}</a><p>{}</p><p class=\"meta\">{}, {}, {}</p><span class=\"state\" data-count=\"{}\"></span></li>",
                path_page_path(path, lang),
                esc(path.title.get(lang)),
                esc(path.description.get(lang)),
                wn("modules", lang, path.modules.len()),
                wn("steps", lang, keys.len()),
                hours(path, lessons, library, lang),
                keys.join(" ")
            )
        })
        .collect();
    let own = paths_path(lang);
    let main = format!(
        "<header class=\"hub-header\">\n<h1>{}</h1>\n<p class=\"lede\">{}</p>\n<p><a href=\"{}\">{}</a></p>\n</header>\n<ul class=\"cards\">{cards}</ul>\n{}",
        w("paths", lang),
        w("pathsIntro", lang),
        practice_path(lang),
        w("practice", lang),
        progress_box(&[], lang, None)
    );
    let parts = lessons.paths.iter().map(|p| (p.title.get(lang).to_owned(), path_page_path(p, lang))).collect();
    page(
        PageParts {
            lang,
            title: w("pathsTitle", lang).to_owned(),
            description: w("pathsDescription", lang),
            paths: (paths_path(Lang::En), paths_path(Lang::Es)),
            trail: vec![(w("paths", lang).to_owned(), own.clone())],
            resource: resource("Learning paths", w("paths", lang), w("pathsDescription", lang), &own, lang, parts),
            css,
            script,
            wide: true,
        },
        &main,
    )
}

/// The Learn hub's way in to the paths and the exercises.
pub fn hub_links(lessons: &Lessons, lang: Lang) -> String {
    let mut cards = String::new();
    if !lessons.paths.is_empty() {
        cards.push_str(&format!("<li><a href=\"{}\">{}</a><p>{}</p></li>", paths_path(lang), w("paths", lang), w("hubPathsText", lang)));
    }
    if !lessons.exercises.is_empty() {
        cards.push_str(&format!(
            "<li><a href=\"{}\">{}</a><p>{}</p></li>",
            practice_path(lang),
            w("practice", lang),
            w("hubPracticeText", lang)
        ));
    }
    if cards.is_empty() {
        return String::new();
    }
    format!(
        "<section class=\"hub-paths\" aria-labelledby=\"follow\">\n<h2 id=\"follow\">{}</h2>\n<ul class=\"cards cards--start\">{cards}</ul>\n</section>\n",
        w("hubPaths", lang)
    )
}
