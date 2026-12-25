//! Learning by doing on the Learn site (P10): the quiz at the end of an article, the practice
//! exercises with their data, and the learning paths. Their files are JSON with both languages side
//! by side, under `content/learn/quizzes/`, `exercises/` and `paths/`; `content/learn/README.md`
//! gives the format. This module reads and checks them; `pages` draws them, and `marking` and
//! `progress` are what the page runs as the learner answers (statlab-web's `learn` feature).

pub mod marking;
pub mod pages;
pub mod progress;

use std::collections::HashSet;
use std::path::Path;

use statlab_data::json::{self, Js};
use statlab_data::menu_leaves::menu_leaf;
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};

use crate::Lang;
use crate::articles::Library;
use crate::names::{has_word, trademark};

/// A text in both languages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Text {
    pub en: String,
    pub es: String,
}

impl Text {
    pub fn get(&self, lang: Lang) -> &str {
        lang.pick(&self.en, &self.es)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub text: Text,
    pub right: bool,
    /// Why it is right, or what is wrong with it.
    pub why: Text,
}

/// A wrong number a learner is likely to reach, and what it comes from.
#[derive(Clone, Debug, PartialEq)]
pub struct Trap {
    pub value: f64,
    pub why: Text,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// Options, one or several of them right.
    Choices(Vec<Choice>),
    Number {
        answer: f64,
        tolerance: f64,
        unit: Option<Text>,
        /// Why the right number is right.
        why: Text,
        /// What to check when the number is wrong.
        hint: Text,
        traps: Vec<Trap>,
        /// For an exercise: where the engine's result holds it, as `step:/path/in/the/result`.
        from: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub text: Text,
    pub answer: Answer,
}

impl Question {
    /// Whether more than one option is right.
    pub fn many(&self) -> bool {
        matches!(&self.answer, Answer::Choices(choices) if choices.iter().filter(|choice| choice.right).count() > 1)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Quiz {
    /// The article's id.
    pub id: String,
    pub questions: Vec<Question>,
}

/// A data column of an exercise: numbers, or text in each language.
#[derive(Clone, Debug, PartialEq)]
pub struct DataColumn {
    pub key: String,
    pub name: Text,
    pub kind: ColumnType,
    pub en: Vec<Option<Value>>,
    pub es: Vec<Option<Value>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Exercise {
    pub id: String,
    pub slug: Text,
    pub title: Text,
    pub description: Text,
    /// The article that teaches its tool.
    pub article: String,
    /// The factory story, in Markdown.
    pub story: Text,
    pub columns: Vec<DataColumn>,
    /// The question to answer.
    pub task: Text,
    /// What to run in StatLab, one step an item, in Markdown; `{menu:<command>}` is its menu path.
    pub run: Vec<Text>,
    /// The same as recipe steps, a column named by its key as `$key`: the tests run them in the
    /// engine and hold the answers to what it gives.
    pub steps: Vec<Js>,
    pub questions: Vec<Question>,
    /// Numbers the solution takes from the story rather than from a result.
    pub givens: Vec<String>,
    pub plain: Text,
    pub details: Text,
}

impl Exercise {
    /// Its data as the worksheet StatLab opens.
    pub fn worksheet(&self, lang: Lang) -> Worksheet {
        Worksheet {
            columns: self
                .columns
                .iter()
                .map(|c| Column { name: c.name.get(lang).to_owned(), kind: c.kind, values: lang.pick(&c.en, &c.es).clone() })
                .collect(),
        }
    }

    pub fn rows(&self) -> usize {
        self.columns.iter().map(|c| c.en.len()).max().unwrap_or(0)
    }

    /// Its recipe steps with the columns' names in a language in place of `$key`.
    pub fn steps_in(&self, lang: Lang) -> Vec<Js> {
        fn named(value: &Js, exercise: &Exercise, lang: Lang) -> Js {
            match value {
                Js::String(text) => {
                    let column = text.strip_prefix('$').and_then(|key| exercise.columns.iter().find(|c| c.key == key));
                    Js::String(column.map_or_else(|| text.clone(), |c| c.name.get(lang).to_owned()))
                }
                Js::Array(items) => Js::Array(items.iter().map(|item| named(item, exercise, lang)).collect()),
                Js::Object(fields) => {
                    // `{ "en": …, "es": … }` is a text that differs, such as a group's name.
                    if let [(en, a), (es, b)] = fields.as_slice()
                        && en == "en"
                        && es == "es"
                    {
                        return lang.pick(a, b).clone();
                    }
                    Js::Object(fields.iter().map(|(key, value)| (key.clone(), named(value, exercise, lang))).collect())
                }
                _ => value.clone(),
            }
        }
        self.steps.iter().map(|step| named(step, self, lang)).collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathStep {
    /// An article, with its quiz when it has one.
    Article(String),
    Exercise(String),
    /// An example of Help › Examples, by its id.
    Example(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    pub title: Text,
    /// Why it comes here.
    pub why: Text,
    pub steps: Vec<PathStep>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LearningPath {
    pub id: String,
    /// Where the paths' page lists it.
    pub order: u32,
    pub slug: Text,
    pub title: Text,
    pub description: Text,
    /// Who it is for.
    pub who: Text,
    /// The belt whose course's topics it covers, such as "Yellow Belt": the page then says it is no
    /// certification.
    pub belt: Option<String>,
    pub modules: Vec<Module>,
    /// The final check's questions: an article's quiz and the question's number, from 1.
    pub last: Vec<(String, usize)>,
}

/// Everything under `quizzes/`, `exercises/` and `paths/`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lessons {
    pub quizzes: Vec<Quiz>,
    pub exercises: Vec<Exercise>,
    pub paths: Vec<LearningPath>,
}

impl Lessons {
    pub fn quiz(&self, article: &str) -> Option<&Quiz> {
        self.quizzes.iter().find(|quiz| quiz.id == article)
    }

    pub fn exercise(&self, id: &str) -> Option<&Exercise> {
        self.exercises.iter().find(|exercise| exercise.id == id)
    }

    /// The questions of a path's final check.
    pub fn final_questions(&self, path: &LearningPath) -> Vec<&Question> {
        path.last.iter().filter_map(|(article, number)| self.quiz(article)?.questions.get(number.checked_sub(1)?)).collect()
    }

    /// The keys of a path's steps, as `progress` counts them.
    pub fn step_keys(&self, path: &LearningPath) -> Vec<String> {
        let mut keys = Vec::new();
        for step in path.modules.iter().flat_map(|module| &module.steps) {
            match step {
                PathStep::Article(id) => {
                    keys.push(format!("read/{id}"));
                    if self.quiz(id).is_some() {
                        keys.push(format!("quiz/{id}"));
                    }
                }
                PathStep::Exercise(id) => keys.push(format!("practice/{id}")),
                PathStep::Example(id) => keys.push(format!("example/{id}")),
            }
        }
        if !path.last.is_empty() {
            keys.push(format!("final/{}", path.id));
        }
        keys
    }
}

// ---- Reading the files --------------------------------------------------------------------------

type Read<T> = Result<T, String>;

/// An object's fields, each asked for once, so a field no one asked for is a mistake.
struct Fields<'a> {
    at: String,
    fields: &'a [(String, Js)],
    known: Vec<&'static str>,
}

impl<'a> Fields<'a> {
    fn new(value: &'a Js, at: &str) -> Read<Fields<'a>> {
        match value {
            Js::Object(fields) => Ok(Fields { at: at.to_owned(), fields, known: Vec::new() }),
            _ => Err(format!("{at} must be an object")),
        }
    }

    fn optional(&mut self, key: &'static str) -> Option<&'a Js> {
        self.known.push(key);
        self.fields.iter().find(|(name, _)| name == key).map(|(_, value)| value)
    }

    fn need(&mut self, key: &'static str) -> Read<&'a Js> {
        self.optional(key).ok_or_else(|| format!("{} is missing \"{key}\"", self.at))
    }

    fn text(&mut self, key: &'static str) -> Read<Text> {
        let at = format!("{}'s \"{key}\"", self.at);
        read_text(self.need(key)?, &at)
    }

    fn id(&mut self, key: &'static str) -> Read<String> {
        match self.need(key)? {
            Js::String(text) if !text.is_empty() => Ok(text.clone()),
            _ => Err(format!("{}'s \"{key}\" must be a text", self.at)),
        }
    }

    fn number(&mut self, key: &'static str) -> Read<f64> {
        json::number(Some(self.need(key)?)).ok_or_else(|| format!("{}'s \"{key}\" must be a number", self.at))
    }

    fn list(&mut self, key: &'static str) -> Read<&'a [Js]> {
        json::array(Some(self.need(key)?)).ok_or_else(|| format!("{}'s \"{key}\" must be a list", self.at))
    }

    /// Whether every field was one the format has.
    fn end(self) -> Read<()> {
        match self.fields.iter().find(|(name, _)| !self.known.contains(&name.as_str())) {
            Some((name, _)) => Err(format!("{} has an unknown field \"{name}\"", self.at)),
            None => Ok(()),
        }
    }
}

fn read_text(value: &Js, at: &str) -> Read<Text> {
    let mut fields = Fields::new(value, at)?;
    let text = Text { en: fields.id("en")?, es: fields.id("es")? };
    fields.end()?;
    for part in [&text.en, &text.es] {
        if let Some(name) = trademark(part) {
            return Err(format!("{at} holds a trademark, {name}"));
        }
        if has_word(part, "Kaizen") {
            return Err(format!("{at} writes kaizen as a name"));
        }
        if part.trim() != part {
            return Err(format!("{at} begins or ends with a space"));
        }
    }
    Ok(text)
}

fn read_question(value: &Js, at: &str) -> Read<Question> {
    let mut fields = Fields::new(value, at)?;
    let text = fields.text("text")?;
    let answer = if let Some(options) = fields.optional("options") {
        let options = json::array(Some(options)).ok_or_else(|| format!("{at}'s \"options\" must be a list"))?;
        let mut choices = Vec::new();
        for (index, option) in options.iter().enumerate() {
            let at = format!("{at}, option {}", index + 1);
            let mut fields = Fields::new(option, &at)?;
            let right = match fields.optional("right") {
                None => false,
                Some(Js::Bool(right)) => *right,
                Some(_) => return Err(format!("{at}'s \"right\" must be true or false")),
            };
            choices.push(Choice { text: fields.text("text")?, right, why: fields.text("why")? });
            fields.end()?;
        }
        if choices.len() < 2 {
            return Err(format!("{at} needs at least two options"));
        }
        if !choices.iter().any(|choice| choice.right) {
            return Err(format!("{at} has no right answer"));
        }
        if choices.iter().all(|choice| choice.right) {
            return Err(format!("{at} has no wrong answer"));
        }
        for lang in [Lang::En, Lang::Es] {
            let mut texts: Vec<&str> = choices.iter().map(|choice| choice.text.get(lang)).collect();
            texts.sort_unstable();
            texts.dedup();
            if texts.len() < choices.len() {
                return Err(format!("{at} gives an option twice ({})", lang.code()));
            }
        }
        Answer::Choices(choices)
    } else {
        let answer = fields.number("answer")?;
        let tolerance = fields.number("tolerance")?;
        if !answer.is_finite() || !(tolerance.is_finite() && tolerance >= 0.0) {
            return Err(format!("{at}'s answer and tolerance must be numbers, the tolerance 0 or more"));
        }
        let unit = match fields.optional("unit") {
            Some(unit) => Some(read_text(unit, &format!("{at}'s \"unit\""))?),
            None => None,
        };
        let why = fields.text("why")?;
        let hint = fields.text("hint")?;
        let mut traps = Vec::new();
        for (index, trap) in fields.optional("traps").and_then(|traps| json::array(Some(traps))).unwrap_or_default().iter().enumerate() {
            let at = format!("{at}, trap {}", index + 1);
            let mut fields = Fields::new(trap, &at)?;
            let value = fields.number("value")?;
            if marking::is_answer(value, answer, tolerance) {
                return Err(format!("{at} is within the answer's tolerance"));
            }
            traps.push(Trap { value, why: fields.text("why")? });
            fields.end()?;
        }
        let from = match fields.optional("from") {
            Some(Js::String(from)) => Some(from.clone()),
            Some(_) => return Err(format!("{at}'s \"from\" must be a text")),
            None => None,
        };
        Answer::Number { answer, tolerance, unit, why, hint, traps, from }
    };
    fields.end()?;
    Ok(Question { text, answer })
}

fn read_questions(values: &[Js]) -> Read<Vec<Question>> {
    values.iter().enumerate().map(|(index, value)| read_question(value, &format!("question {}", index + 1))).collect()
}

fn parse(text: &str) -> Read<Js> {
    json::parse(text).map_err(|error| format!("not JSON: {error}"))
}

pub fn read_quiz(id: &str, text: &str) -> Read<Quiz> {
    let data = parse(text)?;
    let mut fields = Fields::new(&data, "the quiz")?;
    let questions = read_questions(fields.list("questions")?)?;
    fields.end()?;
    if !(3..=5).contains(&questions.len()) {
        return Err("a quiz has 3 to 5 questions".to_owned());
    }
    Ok(Quiz { id: id.to_owned(), questions })
}

fn read_values(value: &Js, kind: ColumnType, at: &str) -> Read<Vec<Option<Value>>> {
    let items = json::array(Some(value)).ok_or_else(|| format!("{at} must be a list"))?;
    items
        .iter()
        .map(|item| match (item, kind) {
            (Js::Null, _) => Ok(None),
            (Js::Number(n), ColumnType::Numeric) if n.is_finite() => Ok(Some(Value::Number(*n))),
            (Js::String(text), ColumnType::Text) => Ok(Some(Value::Text(text.clone()))),
            _ => Err(format!("{at} holds a value of the wrong kind")),
        })
        .collect()
}

fn read_column(value: &Js, at: &str) -> Read<DataColumn> {
    let mut fields = Fields::new(value, at)?;
    let key = fields.id("key")?;
    let name = fields.text("name")?;
    let kind = match fields.optional("text") {
        None => ColumnType::Numeric,
        Some(Js::Bool(true)) => ColumnType::Text,
        Some(_) => return Err(format!("{at}'s \"text\" must be true")),
    };
    let values = fields.need("values")?;
    // A list for both languages, or each language's own words.
    let (en, es) = if let Js::Object(_) = values {
        let mut by_lang = Fields::new(values, at)?;
        let (en, es) = (read_values(by_lang.need("en")?, kind, at)?, read_values(by_lang.need("es")?, kind, at)?);
        by_lang.end()?;
        (en, es)
    } else {
        let both = read_values(values, kind, at)?;
        (both.clone(), both)
    };
    fields.end()?;
    if en.len() != es.len() || en.is_empty() {
        return Err(format!("{at} needs the same rows in both languages, at least one"));
    }
    Ok(DataColumn { key, name, kind, en, es })
}

pub fn read_exercise(id: &str, text: &str) -> Read<Exercise> {
    let data = parse(text)?;
    let mut fields = Fields::new(&data, "the exercise")?;
    let columns: Vec<DataColumn> = fields
        .list("columns")?
        .iter()
        .enumerate()
        .map(|(index, column)| read_column(column, &format!("column {}", index + 1)))
        .collect::<Read<_>>()?;
    let strings = |values: &[Js]| -> Read<Vec<String>> {
        values.iter().map(|v| json::text(Some(v)).map(str::to_owned).ok_or_else(|| "\"givens\" must hold texts".to_owned())).collect()
    };
    let exercise = Exercise {
        id: id.to_owned(),
        slug: fields.text("slug")?,
        title: fields.text("title")?,
        description: fields.text("description")?,
        article: fields.id("article")?,
        story: fields.text("story")?,
        columns,
        task: fields.text("task")?,
        run: fields.list("run")?.iter().map(|step| read_text(step, "a step of \"run\"")).collect::<Read<_>>()?,
        steps: fields.list("steps")?.to_vec(),
        questions: read_questions(fields.list("questions")?)?,
        givens: strings(fields.optional("givens").and_then(|v| json::array(Some(v))).unwrap_or_default())?,
        plain: fields.text("plain")?,
        details: fields.text("details")?,
    };
    fields.end()?;
    if exercise.run.is_empty() || exercise.steps.is_empty() || exercise.questions.is_empty() {
        return Err("an exercise needs something to run, its recipe steps and questions".to_owned());
    }
    for step in exercise.run.iter() {
        for lang in [Lang::En, Lang::Es] {
            for (command, _) in menu_marks(step.get(lang)) {
                if menu_leaf(command) != Some(None) {
                    return Err(format!("\"run\" names a command that does not work, {command}"));
                }
            }
        }
    }
    for step in &exercise.steps {
        let command = json::text(step.get("command")).unwrap_or("");
        if menu_leaf(command) != Some(None) {
            return Err(format!("a step's command, \"{command}\", is not a working command"));
        }
    }
    Ok(exercise)
}

/// The `{menu:<command>}` marks of a text: each command and the mark as written.
pub(crate) fn menu_marks(text: &str) -> Vec<(&str, &str)> {
    text.match_indices("{menu:")
        .filter_map(|(at, open)| {
            let end = at + text[at..].find('}')?;
            Some((&text[at + open.len()..end], &text[at..=end]))
        })
        .collect()
}

pub fn read_path(id: &str, text: &str) -> Read<LearningPath> {
    let data = parse(text)?;
    let mut fields = Fields::new(&data, "the path")?;
    let mut modules = Vec::new();
    for (index, module) in fields.list("modules")?.iter().enumerate() {
        let at = format!("module {}", index + 1);
        let mut module = Fields::new(module, &at)?;
        let mut steps = Vec::new();
        for step in module.list("steps")? {
            let mut step = Fields::new(step, &format!("{at}'s step"))?;
            let text = |value: &Js| json::text(Some(value)).map(str::to_owned);
            let read = if let Some(id) = step.optional("article").and_then(text) {
                PathStep::Article(id)
            } else if let Some(id) = step.optional("exercise").and_then(text) {
                PathStep::Exercise(id)
            } else if let Some(id) = step.optional("example").and_then(text) {
                PathStep::Example(id)
            } else {
                return Err(format!("{at}: a step names an \"article\", an \"exercise\" or an \"example\""));
            };
            step.known.extend(["article", "exercise", "example"]);
            step.end()?;
            steps.push(read);
        }
        if steps.is_empty() {
            return Err(format!("{at} has no steps"));
        }
        modules.push(Module { title: module.text("title")?, why: module.text("why")?, steps });
        module.end()?;
    }
    let mut last = Vec::new();
    for question in fields.list("final")? {
        let mut question = Fields::new(question, "a question of \"final\"")?;
        let (quiz, number) = (question.id("quiz")?, question.number("question")?);
        question.end()?;
        if !(1.0..=5.0).contains(&number) || number.fract() != 0.0 {
            return Err("a question of \"final\" is given by its number in its quiz, from 1".to_owned());
        }
        last.push((quiz, number as usize));
    }
    let order = fields.number("order")?;
    let belt = match fields.optional("belt") {
        None => None,
        Some(Js::String(belt)) => Some(belt.clone()),
        Some(_) => return Err("\"belt\" must be the belt's name".to_owned()),
    };
    let path = LearningPath {
        id: id.to_owned(),
        order: if (0.0..=1_000.0).contains(&order) { order as u32 } else { return Err("\"order\" must be a number from 0 to 1000".into()) },
        slug: fields.text("slug")?,
        title: fields.text("title")?,
        description: fields.text("description")?,
        who: fields.text("who")?,
        belt,
        modules,
        last,
    };
    fields.end()?;
    Ok(path)
}

/// A file of `quizzes/`, `exercises/` or `paths/`: its folder, its name without `.json`, its text.
pub struct LessonSource {
    pub folder: &'static str,
    pub id: String,
    pub text: String,
}

const FOLDERS: [&str; 3] = ["quizzes", "exercises", "paths"];

/// The files under `content/learn/`, in file-name order.
pub fn read_lesson_sources(root: &Path) -> std::io::Result<Vec<LessonSource>> {
    let mut sources = Vec::new();
    for folder in FOLDERS {
        let at = root.join(folder);
        if !at.exists() {
            continue;
        }
        let mut names: Vec<String> = std::fs::read_dir(&at)?
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| name.ends_with(".json"))
            .collect();
        names.sort();
        for name in names {
            let text = std::fs::read_to_string(at.join(&name))?;
            sources.push(LessonSource { folder, id: name.trim_end_matches(".json").to_owned(), text });
        }
    }
    Ok(sources)
}

/// Every lesson that reads, and what is wrong with the others, one line each.
pub fn parse_lessons(sources: &[LessonSource]) -> (Lessons, Vec<String>) {
    let mut lessons = Lessons::default();
    let mut problems = Vec::new();
    for source in sources {
        let read = match source.folder {
            "quizzes" => read_quiz(&source.id, &source.text).map(|quiz| lessons.quizzes.push(quiz)),
            "exercises" => read_exercise(&source.id, &source.text).map(|exercise| lessons.exercises.push(exercise)),
            _ => read_path(&source.id, &source.text).map(|path| lessons.paths.push(path)),
        };
        if let Err(error) = read {
            problems.push(format!("content/learn/{}/{}.json: {error}", source.folder, source.id));
        }
    }
    lessons.paths.sort_by(|p, q| p.order.cmp(&q.order).then_with(|| p.id.cmp(&q.id)));
    (lessons, problems)
}

/// What is wrong between the lessons and the articles; empty when nothing is.
pub fn check_lessons(lessons: &Lessons, library: &Library) -> Vec<String> {
    let mut problems = Vec::new();
    let article = |id: &str| library.get(id, Lang::En).is_some() && library.get(id, Lang::Es).is_some();
    let examples: Vec<&str> = statlab_report::examples::examples().iter().map(|example| example.id).collect();
    for quiz in &lessons.quizzes {
        if !article(&quiz.id) {
            problems.push(format!("quizzes/{}: there is no article \"{}\"", quiz.id, quiz.id));
        }
    }
    for exercise in &lessons.exercises {
        if !article(&exercise.article) {
            problems.push(format!("exercises/{}: there is no article \"{}\"", exercise.id, exercise.article));
        }
        let mut keys = HashSet::new();
        for column in &exercise.columns {
            if !keys.insert(&column.key) {
                problems.push(format!("exercises/{}: two columns have the key \"{}\"", exercise.id, column.key));
            }
        }
    }
    for path in &lessons.paths {
        let at = format!("paths/{}", path.id);
        let mut seen = HashSet::new();
        for step in path.modules.iter().flat_map(|module| &module.steps) {
            let (kind, id, known) = match step {
                PathStep::Article(id) => ("article", id, article(id)),
                PathStep::Exercise(id) => ("exercise", id, lessons.exercise(id).is_some()),
                PathStep::Example(id) => ("example", id, examples.contains(&id.as_str())),
            };
            if !known {
                problems.push(format!("{at}: there is no {kind} \"{id}\""));
            }
            if !seen.insert((kind, id)) {
                problems.push(format!("{at}: the {kind} \"{id}\" comes twice"));
            }
        }
        let mut asked = HashSet::new();
        for (quiz, number) in &path.last {
            if lessons.quiz(quiz).is_none_or(|q| *number == 0 || q.questions.len() < *number) {
                problems.push(format!("{at}: the final check has no question {number} in the quiz \"{quiz}\""));
            }
            if !seen.contains(&("article", quiz)) {
                problems.push(format!("{at}: the final check asks about \"{quiz}\", which is not on the path"));
            }
            if !asked.insert((quiz, number)) {
                problems.push(format!("{at}: the final check asks question {number} of \"{quiz}\" twice"));
            }
        }
    }
    // The addresses: one page each, and none where an article is.
    for lang in [Lang::En, Lang::Es] {
        for slug in [pages::paths_slug(lang), pages::practice_slug(lang)] {
            if library.articles.iter().any(|a| a.lang == lang && a.slug == slug) {
                problems.push(format!("{}: an article's slug, \"{slug}\", is the lessons' own", lang.code()));
            }
        }
        for (what, slugs) in [
            ("exercises", lessons.exercises.iter().map(|e| e.slug.get(lang)).collect::<Vec<_>>()),
            ("paths", lessons.paths.iter().map(|p| p.slug.get(lang)).collect()),
        ] {
            let mut seen = HashSet::new();
            for slug in slugs {
                if !seen.insert(slug) {
                    problems.push(format!("{what}: two use the slug \"{slug}\" ({})", lang.code()));
                }
                if slug.is_empty() || !slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
                    problems.push(format!("{what}: the slug \"{slug}\" must be lowercase letters, digits and hyphens"));
                }
            }
        }
    }
    problems
}
