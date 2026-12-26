//! The Learn pages' quizzes, practice exercises and learning paths (P10): answering as a person
//! does, with the mouse and the keyboard, and what the browser keeps of it; and the app opening an
//! exercise's data from its link.

use serde_json::json;

use super::{El, Name, Page, Setup, Site, Test, press_button, wait_column};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("learning: marks a quiz's answers with why, keeps the score and clears it", quiz),
    ("learning: takes an exercise's numbers with a decimal comma, in Spanish", exercise_in_spanish),
    ("learning: keeps a path's progress across visits, and erases it with an undo", path),
    ("learning: starts with nothing kept when the storage is damaged", damaged),
    ("learning: opens an exercise's data in the app, asking before it replaces work", opens_data),
    ("learning: opens nothing a link from elsewhere names", refuses_links),
    ("learning: opens the learning paths from Help, in the app's language", help_menu),
    ("learning: fits a phone, with targets a finger can hit", phone),
];

const KEY: &str = "statlab.learn";
const HISTOGRAM: &str = "/learn/histogram/";

fn open(site: &Site, path: &'static str) -> Result<Page> {
    started(site.open(Setup { path, ..Setup::default() })?)
}

/// The page, once its script has made the questions answerable or shown the progress.
fn started(mut page: Page) -> Result<Page> {
    page.wait_for("the page's script", |page| {
        let ready = "document.querySelector('[data-quiz][data-started], .progress:not([hidden]), .state[data-state]') !== null";
        Ok(page.eval(ready)? == true)
    })?;
    Ok(page)
}

/// The quiz's questions, in order.
fn questions(page: &mut Page) -> Result<Vec<El>> {
    page.css(None, ".quiz__question")
}

/// What the page says about a question, once it says something with `part`.
fn told(page: &mut Page, question: El, part: &str) -> Result<String> {
    let mut said = String::new();
    page.wait_for(&format!("the page to say {part:?}"), |page| {
        let status = page.find(Some(question), "status", Name::Any)?;
        said = page.text(status)?;
        Ok(said.contains(part))
    })?;
    Ok(said)
}

fn choose(page: &mut Page, question: El, option: &str) -> Result<()> {
    let radio = page.find(Some(question), "radio", Name::Is(option))?;
    page.click(radio)
}

fn kept(page: &mut Page) -> Result<String> {
    Ok(page.eval(&format!("localStorage.getItem('{KEY}')"))?.as_str().unwrap_or_default().to_owned())
}

fn quiz(site: &Site) -> Result<()> {
    let mut page = open(site, HISTOGRAM)?;
    let asked = questions(&mut page)?;
    assert_eq!(asked.len(), 3);
    // The list of answers would give them away, so it leaves once the page can mark.
    assert_eq!(page.eval("document.querySelector('.quiz__answers').hidden")?, true);
    press_button(&mut page, Some(asked[0]), "Check answer")?;
    told(&mut page, asked[0], "Choose an answer first.")?;
    assert_eq!(kept(&mut page)?, "", "nothing answered, nothing kept");

    choose(&mut page, asked[0], "Report the average, which falls between the humps")?;
    press_button(&mut page, Some(asked[0]), "Check answer")?;
    let said = told(&mut page, asked[0], "Not quite.")?;
    assert!(said.contains("Hardly any shaft is that size.") && said.contains("Choose again and check."), "{said}");
    assert!(!said.contains("Splitting the data"), "a wrong answer does not give the right one away: {said}");
    // With the keyboard: the arrows move the choice, and Tab reaches the button.
    let chosen = page.find(Some(asked[0]), "radio", Name::Starts("Report the average"))?;
    page.call(chosen, "function () { this.focus() }", &[])?;
    page.press("ArrowDown")?;
    page.wait_for("the old verdict to leave", |page| {
        let status = page.find(Some(asked[0]), "status", Name::Any)?;
        Ok(page.text(status)?.is_empty())
    })?;
    page.press("ArrowDown")?;
    let split = page.find(Some(asked[0]), "radio", Name::Is("Split the data by machine, shift or supplier"))?;
    assert_eq!(page.prop(split, "checked")?, true);
    page.press("Tab")?;
    page.press("Enter")?;
    told(&mut page, asked[0], "Right. Two humps usually mean two groups mixed together.")?;
    let score = page.css_one(None, ".quiz__score")?.ok_or("no score")?;
    assert_eq!(page.text(score)?, "1 of 3 right so far.");

    choose(&mut page, asked[1], "Short pieces were sorted out before measuring")?;
    press_button(&mut page, Some(asked[1]), "Check answer")?;
    told(&mut page, asked[1], "Right.")?;
    choose(&mut page, asked[2], "Whether the process drifted during the week")?;
    press_button(&mut page, Some(asked[2]), "Check answer")?;
    told(&mut page, asked[2], "All 3 right: finished.")?;
    assert!(kept(&mut page)?.contains("quiz/histogram"));

    // Clearing empties the answers, keeps the score reached and gives focus to the first question.
    press_button(&mut page, None, "Clear my answers")?;
    let first = page.find(Some(asked[0]), "radio", Name::Starts("Report the average"))?;
    page.wait_for("the first question to take focus", |page| page.focused(first))?;
    assert_eq!(page.eval("document.querySelectorAll('.quiz input:checked').length")?, 0);
    page.goto(HISTOGRAM)?;
    page = started(page)?;
    let saved = page.css_one(None, ".quiz__saved")?.ok_or("no word on the last visit")?;
    assert_eq!(page.text(saved)?, "You have finished this one before, on this computer.");
    page.no_errors()
}

fn exercise_in_spanish(site: &Site) -> Result<()> {
    let mut page = open(site, "/es/aprende/ejercicios/t-de-2-muestras-adhesivos/")?;
    let asked = questions(&mut page)?;
    let answer = |page: &mut Page, index: usize, text: &str, said: &str| -> Result<String> {
        let field = page.find(Some(asked[index]), "textbox", Name::Is("Tu respuesta"))?;
        page.fill(field, text)?;
        page.press("Enter")?;
        told(page, asked[index], said)
    };
    // 44.62 − 42.05 = 2.57 N.
    answer(&mut page, 0, "2,57", "Correcto. 44.62 N contra 42.05 N.")?;
    answer(&mut page, 0, "-2,57", "Las muestras están al revés.")?;
    answer(&mut page, 0, "2.57", "Correcto.")?;
    answer(&mut page, 1, "0,5", "Inténtalo de nuevo.")?;
    answer(&mut page, 1, "nada", "Escribe un número, por ejemplo 1.33 o 1,33.")?;
    answer(&mut page, 1, "0,109", "Correcto.")?;
    choose(&mut page, asked[2], "Aún no se sabe, y bien podría valer la pena")?;
    press_button(&mut page, Some(asked[2]), "Revisar respuesta")?;
    told(&mut page, asked[2], "Correcto.")?;
    // The worked solution stays closed until it is asked for.
    assert_eq!(page.eval("document.getElementById('solution').open")?, false);
    // The list of exercises shows it in words.
    page.goto("/es/aprende/ejercicios/")?;
    page = started(page)?;
    let state = page.css_one(None, "[data-score='practice/two-sample-t-adhesives']")?.ok_or("no state")?;
    page.wait_eq("3 de 4 correctas".to_owned(), |page| page.text(state))?;
    page.no_errors()
}

const PATH: &str = "/learn/paths/yellow-belt-topics/";

fn count(page: &mut Page) -> Result<String> {
    let text = page.css_one(None, ".progress__text")?.ok_or("no progress")?;
    page.text(text)
}

fn path(site: &Site) -> Result<()> {
    let mut page = open(site, PATH)?;
    let steps = page.eval("document.querySelector('.progress').dataset.steps.split(' ').length")?.as_u64().unwrap_or(0);
    page.wait_eq(format!("0 of {steps} steps done"), count)?;
    let next = page.css_one(None, ".progress__next a")?.ok_or("no next step")?;
    assert_eq!(page.attr(next, "href")?.as_deref(), Some("/learn/six-sigma-explained/"));
    // Two readings ticked, one of them with the space bar.
    let first = page.find(None, "checkbox", Name::Starts("I have read it: What is Six Sigma?"))?;
    page.click(first)?;
    page.wait_eq(format!("1 of {steps} steps done"), count)?;
    let second = page.find(None, "checkbox", Name::Starts("I have read it: DMAIC"))?;
    page.call(second, "function () { this.focus() }", &[])?;
    page.press(" ")?;
    page.wait_eq(format!("2 of {steps} steps done"), count)?;

    // It is still there on the next visit, and on the list of paths.
    page.goto(PATH)?;
    page = started(page)?;
    page.wait_eq(format!("2 of {steps} steps done"), count)?;
    let first = page.find(None, "checkbox", Name::Starts("I have read it: What is Six Sigma?"))?;
    assert_eq!(page.prop(first, "checked")?, true);
    page.goto("/learn/paths/")?;
    page = started(page)?;
    let state = page.css_one(None, ".cards li .state")?.ok_or("no state")?;
    page.wait_eq(format!("2 of {steps} steps done"), |page| page.text(state))?;

    // Starting over can be undone.
    page.goto(PATH)?;
    page = started(page)?;
    press_button(&mut page, None, "Start this path over")?;
    page.wait_eq(format!("0 of {steps} steps done"), count)?;
    let undo = page.find(None, "button", Name::Is("Undo"))?;
    page.wait_for("Undo to take focus", |page| page.focused(undo))?;
    page.press("Enter")?;
    page.wait_eq(format!("2 of {steps} steps done"), count)?;
    let over = page.find(None, "button", Name::Is("Start this path over"))?;
    assert!(page.focused(over)?, "focus goes back where it was");
    page.click(over)?;
    page.goto(PATH)?;
    page = started(page)?;
    page.wait_eq(format!("0 of {steps} steps done"), count)?;
    page.no_errors()
}

fn damaged(site: &Site) -> Result<()> {
    for text in ["{", "[1,2]", "{\"version\":1,\"steps\":{\"quiz/histogram\":\"many\",\"read/histogram\":-4}}"] {
        let mut page = started(site.open(Setup { path: PATH, ..Setup::default() }.store(KEY, text))?)?;
        page.wait_for("no step done", |page| Ok(count(page)?.starts_with("0 of ")))?;
        let first = page.find(None, "checkbox", Name::Starts("I have read it: What is Six Sigma?"))?;
        page.click(first)?;
        page.wait_for("one step done", |page| Ok(count(page)?.starts_with("1 of ")))?;
        page.no_errors()?;
    }
    Ok(())
}

const DATA: &str = "/?open=/examples/en/practice/two-sample-t-adhesives.statlab";

fn opens_data(site: &Site) -> Result<()> {
    // The link the exercise gives, which opens a tab of its own.
    let mut page = open(site, "/learn/practice/two-sample-t-adhesives/")?;
    let link = page.find(None, "link", Name::Is("Open the data in StatLab"))?;
    assert_eq!(page.attr(link, "href")?.as_deref(), Some(DATA));
    assert_eq!(page.attr(link, "target")?.as_deref(), Some("_blank"));
    let csv = page.find(None, "link", Name::Is("Download the data (CSV)"))?;
    page.click(csv)?;
    let (name, bytes) = page.download()?;
    assert_eq!(name, "two-sample-t-adhesives.csv");
    let text = String::from_utf8_lossy(&bytes).into_owned();
    assert!(text.trim_start_matches('\u{feff}').starts_with("Current (N),New (N)"), "{text}");
    page.no_errors()?;

    let mut page = site.open(Setup { path: DATA, ..Setup::default() })?;
    wait_column(&mut page, 0, &["38.7", "37.7", "43.9"])?;
    // Off the address, so a reload keeps what was done since.
    assert_eq!(page.eval("location.pathname + location.search")?, "/");
    page.no_errors()?;

    // Work kept from the last visit is asked about first.
    let sheet = json!([{ "name": "Mine", "type": "numeric", "values": [1, 2, 3] }]);
    let mut page = site.open(Setup { path: DATA, ..Setup::default() }.worksheet(sheet))?;
    let prompt = page.find(None, "dialog", Name::Is("Save your changes?"))?;
    press_button(&mut page, Some(prompt), "Cancel")?;
    wait_column(&mut page, 0, &["1", "2", "3"])?;
    page.no_errors()
}

fn refuses_links(site: &Site) -> Result<()> {
    for path in ["/?open=//example.com/x.statlab", "/?open=https://example.com/x.statlab", "/?open=/examples/../secret.statlab"] {
        let sheet = json!([{ "name": "Mine", "type": "numeric", "values": [1, 2, 3] }]);
        let mut page = site.open(Setup { path, ..Setup::default() }.worksheet(sheet))?;
        wait_column(&mut page, 0, &["1", "2", "3"])?;
        page.settle()?;
        assert!(page.query(None, "dialog", Name::Any)?.is_none(), "{path}");
        let asked = page.eval("performance.getEntriesByType('resource').some((r) => r.name.includes('.statlab'))")?;
        assert_eq!(asked, false, "{path}");
        page.no_errors()?;
    }
    Ok(())
}

fn help_menu(site: &Site) -> Result<()> {
    for (lang, path, address) in
        [("en", ["Help", "Learning paths"], "/learn/paths/"), ("es", ["Ayuda", "Rutas de aprendizaje"], "/es/aprende/rutas/")]
    {
        let mut page = site.open(Setup::default().store("statlab.lang", lang))?;
        page.eval("window.opened = []; window.open = (...args) => { window.opened.push(args); return null }")?;
        page.menu(&path)?;
        page.wait_eq(json!([[address, "_blank", "noopener"]]), |page| page.eval("window.opened"))?;
        page.no_errors()?;
    }
    Ok(())
}

/// Nothing wider than the screen, and nothing to press lower than 44 pixels.
const TOO_SMALL: &str = "(() => {
  const wide = document.documentElement.scrollWidth > innerWidth;
  const small = [...document.querySelectorAll('main button, .quiz__option, .tick, .exercise__open a, .quiz__number input, .solution > summary')]
    .filter((el) => el.offsetParent !== null && el.getBoundingClientRect().height < 44)
    .map((el) => el.className + ' ' + el.textContent.slice(0, 30));
  return [wide, small];
})()";

fn phone(site: &Site) -> Result<()> {
    for path in [
        HISTOGRAM,
        PATH,
        "/learn/paths/",
        "/learn/practice/",
        "/learn/practice/two-sample-t-adhesives/",
        "/es/aprende/ejercicios/t-de-2-muestras-adhesivos/",
        "/es/aprende/rutas/",
    ] {
        let mut page = started(site.open(Setup { path, width: 360, height: 740, ..Setup::default() })?)?;
        let found = page.eval(TOO_SMALL)?;
        assert_eq!(found, json!([false, []]), "{path}");
        page.no_errors()?;
    }
    Ok(())
}
