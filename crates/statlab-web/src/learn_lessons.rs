//! The Learn pages' quizzes, exercises and learning paths (P10): marks the answers with why, keeps
//! the learner's progress in this browser and shows it on the paths. What marks and what is kept
//! is statlab-site's `learning` (`marking`, `progress`), tested there natively; the pages are drawn
//! in full by the build, and this only makes their questions answerable.

use std::cell::RefCell;
use std::rc::Rc;

use statlab_site::Lang;
use statlab_site::learning::marking::{Verdict, is_answer, mark, readings, word};
use statlab_site::learning::progress::{Mark, PROGRESS_KEY, Progress};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, Element, EventTarget, HtmlElement, HtmlInputElement, HtmlProgressElement};

fn page() -> Option<Document> {
    web_sys::window()?.document()
}

fn load() -> Progress {
    // Storage can be blocked (private windows, site policies): then nothing was kept.
    let text = web_sys::window().and_then(|window| window.local_storage().ok()??.get_item(PROGRESS_KEY).ok()?);
    text.map_or_else(Progress::default, |text| Progress::read(&text))
}

fn save(progress: &Progress) {
    if let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok()?) {
        _ = storage.set_item(PROGRESS_KEY, &progress.write());
    }
}

/// Read what is kept, change it and keep it: another tab may have changed it since.
fn change(edit: impl FnOnce(&mut Progress)) {
    let mut progress = load();
    edit(&mut progress);
    save(&progress);
    show_progress(&progress);
}

fn all(root: &Element, selector: &str) -> Vec<Element> {
    let Ok(found) = root.query_selector_all(selector) else { return Vec::new() };
    (0..found.length()).filter_map(|index| found.get(index)?.dyn_into().ok()).collect()
}

fn in_page(selector: &str) -> Vec<Element> {
    page().and_then(|page| page.document_element()).map(|root| all(&root, selector)).unwrap_or_default()
}

fn one(root: &Element, selector: &str) -> Option<Element> {
    root.query_selector(selector).ok().flatten()
}

fn data(element: &Element, name: &str) -> String {
    element.get_attribute(&format!("data-{name}")).unwrap_or_default()
}

fn show(element: &Element, shown: bool) {
    _ = if shown { element.remove_attribute("hidden") } else { element.set_attribute("hidden", "") };
}

fn lang_of(element: &Element) -> Lang {
    if data(element, "lang") == "es" { Lang::Es } else { Lang::En }
}

fn page_lang() -> Lang {
    let lang = page().and_then(|page| page.document_element()?.get_attribute("lang"));
    if lang.as_deref() == Some("es") { Lang::Es } else { Lang::En }
}

/// Listen for as long as the page lives.
fn listen(target: &EventTarget, event: &str, run: impl FnMut(web_sys::Event) + 'static) {
    let listener = Closure::<dyn FnMut(web_sys::Event)>::new(run);
    _ = target.add_event_listener_with_callback(event, listener.as_ref().unchecked_ref());
    listener.forget();
}

// ---- Questions ----------------------------------------------------------------------------------

struct Asked {
    item: Element,
    /// Its answers, from the closed list the build wrote.
    answers: Element,
    kind: String,
}

struct Quiz {
    root: Element,
    key: String,
    lang: Lang,
    questions: Vec<Asked>,
    right: RefCell<Vec<bool>>,
}

impl Asked {
    fn inputs(&self) -> Vec<HtmlInputElement> {
        all(&self.item, "input").into_iter().filter_map(|input| input.dyn_into().ok()).collect()
    }

    /// Whether the answer is right, or none if there is none yet; and what to say, in paragraphs.
    fn mark(&self, lang: Lang) -> (Option<bool>, Vec<String>) {
        let say = |key: &str| word(key, lang, 0, 0);
        let whys = all(&self.answers, "li");
        let why = |item: &Element| one(item, ".quiz__why").and_then(|why| why.text_content()).unwrap_or_default();
        let inputs = self.inputs();
        if self.kind == "number" {
            let values = readings(&inputs.first().map(|input| input.value()).unwrap_or_default());
            if values.is_empty() {
                return (None, vec![say("write")]);
            }
            let number = |item: &Element, name: &str| statlab_data::js::number(&data(item, name));
            let of = |name: &'static str| whys.iter().find(move |item| item.has_attribute(&format!("data-{name}")));
            let Some(answer) = of("answer") else { return (None, Vec::new()) };
            let (target, tolerance) = (number(answer, "answer"), number(answer, "tolerance"));
            if values.iter().any(|value| is_answer(*value, target, tolerance)) {
                return (Some(true), vec![format!("{} {}", say("right"), why(answer))]);
            }
            // A trap is near enough at the answer's own tolerance.
            let trap = whys.iter().filter(|item| item.has_attribute("data-trap")).find(|item| {
                let trap = number(item, "trap");
                values.iter().any(|value| is_answer(*value, trap, tolerance))
            });
            let told = trap.or_else(|| of("hint")).map(&why).unwrap_or_default();
            return (Some(false), vec![format!("{} {told} {}", say("wrong"), say("againNumber"))]);
        }
        let right: Vec<bool> = whys.iter().map(|item| data(item, "right") == "true").collect();
        let chosen: Vec<bool> = inputs.iter().map(|input| input.checked()).collect();
        let many = self.kind == "many";
        match mark(&right, &chosen) {
            Verdict::Empty => (None, vec![say(if many { "chooseSome" } else { "choose" })]),
            Verdict::Right => {
                let mut said = vec![say("right")];
                said.extend(whys.iter().zip(&right).filter(|(_, right)| **right).map(|(item, _)| why(item)));
                if !many {
                    said = vec![said.join(" ")];
                }
                (Some(true), said)
            }
            Verdict::Missing(1) => (Some(false), vec![say("missingOne")]),
            Verdict::Missing(n) => (Some(false), vec![word("missing", lang, n, 0)]),
            Verdict::Wrong(wrong) => {
                let mut said: Vec<String> = wrong.iter().filter_map(|index| whys.get(*index)).map(&why).collect();
                if let Some(first) = said.first_mut() {
                    *first = format!("{} {first}", say("wrong"));
                }
                said.push(say("again"));
                (Some(false), said)
            }
        }
    }

    fn feedback(&self, state: &str, said: &[String]) {
        let Some(place) = one(&self.item, ".quiz__feedback") else { return };
        _ = place.set_attribute("data-state", state);
        let html: String = said.iter().map(|text| format!("<p>{}</p>", statlab_site::escape_html(text))).collect();
        place.set_inner_html(&html);
    }
}

impl Quiz {
    fn check(&self, index: usize) {
        let question = &self.questions[index];
        let (right, mut said) = question.mark(self.lang);
        let Some(right) = right else {
            question.feedback("ask", &said);
            return;
        };
        self.right.borrow_mut()[index] = right;
        let (n, of) = (self.right.borrow().iter().filter(|right| **right).count(), self.questions.len());
        if right && n == of {
            said.push(word("all", self.lang, n, of));
        }
        question.feedback(if right { "right" } else { "wrong" }, &said);
        self.show_score();
        change(|progress| progress.score(&self.key, n as u32, of as u32));
    }

    fn show_score(&self) {
        let (n, of) = (self.right.borrow().iter().filter(|right| **right).count(), self.questions.len());
        if let Some(score) = one(&self.root, ".quiz__score") {
            score.set_text_content(Some(&word(if n == of { "all" } else { "score" }, self.lang, n, of)));
            show(&score, true);
        }
        if let Some(again) = one(&self.root, ".quiz__again") {
            show(&again, true);
        }
    }

    /// A changed answer is not marked until it is checked again.
    fn changed(&self, index: usize) {
        self.questions[index].feedback("", &[]);
        self.right.borrow_mut()[index] = false;
        if one(&self.root, ".quiz__score").is_some_and(|score| !score.has_attribute("hidden")) {
            self.show_score();
        }
    }

    fn clear(&self) {
        for question in &self.questions {
            for input in question.inputs() {
                if input.type_() == "text" {
                    input.set_value("");
                } else {
                    input.set_checked(false);
                }
            }
            question.feedback("", &[]);
        }
        self.right.borrow_mut().fill(false);
        for selector in [".quiz__score", ".quiz__again"] {
            if let Some(element) = one(&self.root, selector) {
                show(&element, false);
            }
        }
        // The button that had focus is gone: back to the first question.
        if let Some(first) = self.questions.first().and_then(|question| question.inputs().into_iter().next()) {
            _ = first.focus();
        }
    }
}

fn start_quiz(root: Element) {
    if root.has_attribute("data-started") {
        return;
    }
    let items = all(&root, ".quiz__question");
    let answers = all(&root, ".quiz__answers > ol > li");
    if items.is_empty() || items.len() != answers.len() {
        return;
    }
    let (key, lang) = (data(&root, "quiz"), lang_of(&root));
    let questions: Vec<Asked> =
        items.into_iter().zip(answers).map(|(item, answers)| Asked { kind: data(&item, "kind"), item, answers }).collect();
    let count = questions.len();
    let quiz = Rc::new(Quiz { root, key, lang, questions, right: RefCell::new(vec![false; count]) });
    for (index, question) in quiz.questions.iter().enumerate() {
        if let Some(button) = one(&question.item, ".quiz__check") {
            show(&button, true);
            let quiz = Rc::clone(&quiz);
            listen(&button, "click", move |_| quiz.check(index));
        }
        let changed = Rc::clone(&quiz);
        listen(&question.item, "input", move |_| changed.changed(index));
        if question.kind == "number" {
            let quiz = Rc::clone(&quiz);
            listen(&question.item, "keydown", move |event| {
                let enter = event.dyn_ref::<web_sys::KeyboardEvent>().is_some_and(|event| event.key() == "Enter");
                let field = event.target().is_some_and(|target| target.dyn_ref::<HtmlInputElement>().is_some());
                if enter && field {
                    event.prevent_default();
                    quiz.check(index);
                }
            });
        }
    }
    if let Some(again) = one(&quiz.root, ".quiz__again") {
        let quiz = Rc::clone(&quiz);
        listen(&again, "click", move |_| quiz.clear());
    }
    if let Some(saved) = one(&quiz.root, ".quiz__saved") {
        let said = match load().get(&quiz.key) {
            Some(Mark::Score(right, of)) if right < of => word("beforePart", lang, right as usize, of as usize),
            Some(_) => word("before", lang, 0, 0),
            None => String::new(),
        };
        saved.set_text_content(Some(&said));
        show(&saved, !said.is_empty());
    }
    // The answers come with each check now, and the list would give them away.
    if let Some(list) = one(&quiz.root, ".quiz__answers") {
        show(&list, false);
    }
    _ = quiz.root.set_attribute("data-started", "true");
}

// ---- Progress -----------------------------------------------------------------------------------

fn state_word(progress: &Progress, key: &str, of: usize, lang: Lang) -> (&'static str, String) {
    match progress.get(key) {
        Some(mark) if mark.is_done() => ("done", word("done", lang, 0, 0)),
        Some(Mark::Score(right, of)) => ("part", word("part", lang, right as usize, of as usize)),
        _ => ("none", word("notStarted", lang, 0, of)),
    }
}

fn steps_of(element: &Element, name: &str) -> Vec<String> {
    data(element, name).split_whitespace().map(str::to_owned).collect()
}

/// Show the progress everywhere the page names a step.
fn show_progress(progress: &Progress) {
    let lang = page_lang();
    for element in in_page("[data-score]") {
        let of = data(&element, "of").parse().unwrap_or(0);
        let (state, text) = state_word(progress, &data(&element, "score"), of, lang);
        _ = element.set_attribute("data-state", state);
        element.set_text_content(Some(&text));
    }
    for element in in_page("input[data-mark]") {
        if let Some(input) = element.dyn_ref::<HtmlInputElement>() {
            input.set_checked(progress.is_done(&data(&element, "mark")));
        }
    }
    let count = |keys: &[String]| progress.count(&keys.iter().map(String::as_str).collect::<Vec<_>>());
    for element in in_page("[data-count]") {
        let keys = steps_of(&element, "count");
        let n = count(&keys);
        let state = if n == 0 {
            "none"
        } else if n == keys.len() {
            "done"
        } else {
            "part"
        };
        let text = match state {
            "none" => "notStarted",
            "done" => "pathDone",
            _ => "steps",
        };
        _ = element.set_attribute("data-state", state);
        element.set_text_content(Some(&word(text, lang, n, keys.len())));
    }
    for item in in_page(".path-step") {
        let keys = steps_of(&item, "steps");
        _ = item.set_attribute("data-state", if count(&keys) == keys.len() { "done" } else { "open" });
    }
    let Some(root) = in_page(".progress[data-progress=path]").into_iter().next() else { return };
    let keys = steps_of(&root, "steps");
    let n = count(&keys);
    if let Some(bar) = one(&root, "progress").and_then(|bar| bar.dyn_into::<HtmlProgressElement>().ok()) {
        bar.set_value(n as f64);
    }
    if let Some(text) = one(&root, ".progress__text") {
        text.set_text_content(Some(&word(if n == keys.len() { "pathDone" } else { "steps" }, lang, n, keys.len())));
    }
    if let Some(next) = one(&root, ".progress__next") {
        // The first step with something left, by the words of its own link.
        let step = in_page(".path-step, section.quiz[data-steps]").into_iter().find(|item| {
            let keys = steps_of(item, "steps");
            count(&keys) < keys.len()
        });
        let link = step.as_ref().and_then(|step| one(step, "a"));
        if let (Some(from), Some(to)) = (&link, one(&next, "a")) {
            to.set_text_content(from.text_content().as_deref());
            _ = to.set_attribute("href", &from.get_attribute("href").unwrap_or_default());
            for name in ["target", "rel"] {
                _ = match from.get_attribute(name) {
                    Some(value) => to.set_attribute(name, &value),
                    None => to.remove_attribute(name),
                };
            }
        }
        show(&next, link.is_some());
    }
}

fn start_progress(root: Element) {
    let lang = lang_of(&root);
    let path = data(&root, "progress") == "path";
    let keys = steps_of(&root, "steps");
    let (Some(erase), Some(undo), Some(said)) =
        (one(&root, ".progress__erase"), one(&root, ".progress__undo"), one(&root, ".progress__said"))
    else {
        return;
    };
    undo.set_text_content(Some(&word("undo", lang, 0, 0)));
    // What was erased, for Undo, until the page closes.
    let before: Rc<RefCell<Option<Progress>>> = Rc::default();
    let focus = |element: &Element| _ = element.dyn_ref::<HtmlElement>().map(|element| element.focus());
    {
        let (before, undo, said) = (Rc::clone(&before), undo.clone(), said.clone());
        listen(&erase, "click", move |_| {
            *before.borrow_mut() = Some(load());
            let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
            change(|progress| if path { progress.erase(&keys) } else { *progress = Progress::default() });
            said.set_text_content(Some(&word("erased", lang, 0, 0)));
            show(&undo, true);
            focus(&undo);
        });
    }
    let undone = undo.clone();
    listen(&undo, "click", move |_| {
        if let Some(kept) = before.borrow_mut().take() {
            change(|progress| *progress = kept);
        }
        said.set_text_content(None);
        focus(&erase);
        show(&undone, false);
    });
    show(&root, true);
}

/// Starts the page's questions and shows its progress.
pub fn start_lessons() {
    in_page("[data-quiz]").into_iter().for_each(start_quiz);
    let shows = !in_page("[data-score], [data-count], [data-mark], [data-progress]").is_empty();
    if !shows {
        return;
    }
    in_page(".progress[data-progress]").into_iter().for_each(start_progress);
    for element in in_page("input[data-mark]") {
        if let Ok(Some(label)) = element.closest(".tick") {
            show(&label, true);
        }
        let Ok(input) = element.dyn_into::<HtmlInputElement>() else { continue };
        let key = data(&input, "mark");
        listen(&input.clone(), "change", move |_| {
            let checked = input.checked();
            change(|progress| progress.put(&key, checked.then_some(Mark::Done)));
        });
    }
    show_progress(&load());
    // A quiz finished in another tab, or before coming back to this page, shows at once.
    if let Some(window) = web_sys::window() {
        for event in ["storage", "pageshow", "focus"] {
            listen(&window, event, |_| show_progress(&load()));
        }
    }
}
