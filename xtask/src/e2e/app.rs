//! The app as a whole: its menus, Output pane, language, updates and what it keeps across visits
//! (v1's src/app/app.test.ts).

use super::{Name, Setup, Site, Test};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("app: shows the menu bar, an empty output pane and the worksheet", shows_the_app),
    ("app: opens the last command built, with its lesson, and clears the output", opens_the_last_command_built),
    ("app: switches the whole interface to Spanish and remembers the choice", switches_to_spanish),
    ("app: checks for updates on request and says how it went", checks_for_updates),
    ("app: opens the Learn articles in a new tab", opens_learn_articles),
    ("app: reports a problem on GitHub with its words and details filled in", reports_a_problem),
    ("app: the Beta label and the status bar open the report too, in Spanish on a phone", beta_on_a_phone),
    ("app: keeps the stored worksheet when Ctrl+Z or Ctrl+Y comes first", undo_before_loading_keeps_the_worksheet),
    ("app: brings back the last visit's output and saves new notes", brings_back_the_output),
];

fn shows_the_app(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let menubar = page.find(None, "menubar", Name::Is("Main menu"))?;
    let items = page.all(Some(menubar), "menuitem", Name::Any)?;
    assert_eq!(page.texts(&items)?, ["File", "Data", "Calc", "Stat", "Graph", "Assistant", "Project", "Help"]);
    let log = page.find(None, "log", Name::Is("Output"))?;
    assert!(page.text(log)?.contains("Choose an analysis"));
    page.find(None, "grid", Name::Is("Worksheet"))?;
    let heading = page.css_one(None, "h1")?.ok_or("no h1")?;
    assert!(page.text(heading)?.contains("StatLab"));
    assert!(page.css_one(None, "#welcome")?.is_none(), "the page's first screen stays behind the app");
    page.no_errors()
}

/// Since P12 no command waits for a phase, so the menus open every one of them: the last to be built
/// opens its dialog, under its menu path, with its lesson.
fn opens_the_last_command_built(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default().store("statlab.sessionBackup", &yesterday()))?;
    let log = page.find(None, "log", Name::Is("Output"))?;
    page.wait_for("yesterday's note", |page| Ok(page.text(log)?.contains("From yesterday")))?;
    page.menu(&["Stat", "Predictive Analytics", "Automated model comparison"])?;
    let dialog = page.find(None, "dialog", Name::Is("Automated model comparison"))?;
    let lesson = page.find(Some(dialog), "link", Name::Is("Learn about this tool (opens in a new tab)"))?;
    let href = page.attr(lesson, "href")?.unwrap_or_default();
    assert!(href.starts_with("/learn/") && href.ends_with('/'), "{href}");
    page.press("Escape")?;
    page.wait_for("the dialog to close", |page| Ok(page.query(None, "dialog", Name::Any)?.is_none()))?;
    assert!(!page.text(log)?.contains("planned for phase"));

    let clear = page.find(None, "button", Name::Is("Clear"))?;
    page.click(clear)?;
    page.wait_for("the empty log", |page| Ok(page.text(log)?.contains("Choose an analysis")))?;
    page.no_errors()
}

fn switches_to_spanish(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let language = page.find(None, "combobox", Name::Is("Language"))?;
    page.select(language, "es")?;
    page.wait_eq(serde_json::json!("es"), |page| page.eval("document.documentElement.lang"))?;
    assert_eq!(page.eval("localStorage.getItem('statlab.lang')")?, "es");
    page.find(None, "menuitem", Name::Is("Estadísticas"))?;
    page.find(None, "combobox", Name::Is("Idioma"))?;
    let log = page.find(None, "log", Name::Is("Resultados"))?;
    assert!(page.text(log)?.contains("Elige un análisis"));
    page.menu(&["Estadísticas", "Análisis predictivo", "Comparación automática de modelos"])?;
    page.find(None, "dialog", Name::Is("Comparación automática de modelos"))?;
    page.press("Escape")?;
    // It stays Spanish on the next visit.
    page.reload()?;
    page.find(None, "menuitem", Name::Is("Estadísticas"))?;
    page.no_errors()
}

fn checks_for_updates(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    // The service worker registers on the first visit; its button appears once it has.
    let button = page.find(None, "button", Name::Is("Check for updates"))?;
    assert_eq!(page.attr(button, "title")?.as_deref(), Some("Ask statlab.cc whether a newer version of StatLab is out"));
    // The first check waits until the app is saved for use offline, over 15 seconds on a slow machine.
    let saved = page.wait_until(std::time::Duration::from_secs(90), |page| {
        Ok(page.eval("navigator.serviceWorker.getRegistration().then((worker) => Boolean(worker?.active))")? == true)
    })?;
    assert!(saved, "the app was not saved for use offline within 90 seconds");
    page.click(button)?;
    let status = page.css_one(None, ".statusbar__update")?.ok_or("no update status")?;
    assert_eq!(page.attr(status, "role")?.as_deref(), Some("status"));
    // The browser's answer can take over ten seconds there too.
    page.wait_until(std::time::Duration::from_secs(90), |page| Ok(page.text(status)? == "StatLab is up to date."))?;
    assert_eq!(page.text(status)?, "StatLab is up to date.");
    assert_eq!(page.attr(button, "aria-disabled")?.as_deref(), Some("false"));
    page.no_errors()
}

fn opens_learn_articles(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    page.eval("window.opened = []; window.open = (...args) => { window.opened.push(args); return null }")?;
    page.menu(&["Help", "Learn statistics (articles)"])?;
    page.wait_eq(serde_json::json!([["/learn/", "_blank", "noopener"]]), |page| page.eval("window.opened"))?;
    page.no_errors()
}

fn reports_a_problem(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    page.eval("window.opened = []; window.open = (...args) => { window.opened.push(args); return null }")?;
    let dialog = super::open_dialog(&mut page, &["Help", "Report a problem"], "Report a problem")?;
    let text = page.text(dialog)?;
    assert!(text.contains("StatLab is in beta") && text.contains("Build: ") && text.contains("Language: en"), "{text}");
    let field = page.find(Some(dialog), "textbox", Name::Starts("What went wrong?"))?;
    page.fill(field, "The Cpk is off & odd")?;
    super::press_button(&mut page, Some(dialog), "Continue on GitHub")?;
    page.wait_eq(serde_json::json!(1), |page| page.eval("window.opened.length"))?;
    let address = page.eval("window.opened[0][0]")?;
    assert!(
        address.as_str().unwrap_or_default().starts_with(
            "https://github.com/andres39-spec/Statlab/issues/new?title=The%20Cpk%20is%20off%20%26%20odd&body=The%20Cpk%20is%20off%20%26%20odd%0A%0ABuild%3A%20"
        ),
        "{address}"
    );
    assert_eq!(page.eval("window.opened[0].slice(1)")?, serde_json::json!(["_blank", "noopener"]));
    page.wait_eq(serde_json::json!(0), |page| page.eval("document.querySelectorAll('[role=dialog]').length"))?;
    page.no_errors()
}

fn beta_on_a_phone(site: &Site) -> Result<()> {
    let mut page = site.open(Setup { width: 360, height: 740, ..Setup::default() }.store("statlab.lang", "es"))?;
    for name in ["Beta: qué significa y cómo reportar un problema", "Reportar un problema"] {
        let button = page.find(None, "button", Name::Is(name))?;
        page.click(button)?;
        let dialog = page.find(None, "dialog", Name::Is("Reportar un problema"))?;
        assert!(page.text(dialog)?.contains("StatLab está en beta"));
        assert_eq!(page.eval("document.documentElement.scrollWidth <= innerWidth")?, true, "{name}");
        page.press("Escape")?;
        page.wait_eq(serde_json::json!(true), |page| {
            page.eval("!document.querySelector('[role=dialog]') && document.activeElement.tagName === 'BUTTON'")
        })?;
    }
    page.no_errors()
}

fn undo_before_loading_keeps_the_worksheet(site: &Site) -> Result<()> {
    let columns = serde_json::json!([{ "name": "C1", "type": "numeric", "values": [5, 6] }]);
    let mut page = site.open(Setup::default().worksheet(columns))?;
    page.press("Control+z")?;
    page.press("Control+y")?;
    page.wait_eq("6".to_owned(), |page| super::cell(page, 1, 0))?;
    page.eval("new Promise((done) => setTimeout(done, 1500))")?;
    page.reload()?;
    page.wait_eq("6".to_owned(), |page| super::cell(page, 1, 0))?;
    page.no_errors()
}

/// The session an earlier visit left: one note.
pub fn yesterday() -> String {
    serde_json::json!({ "savedAt": 1, "value": {
        "info": { "title": "", "description": "" },
        "output": [{ "id": "e-1", "createdAt": "2026-12-01T10:00:00.000Z", "kind": "note", "text": "From yesterday" }],
        "report": { "toggled": [], "paper": "auto" },
    } })
    .to_string()
}

fn brings_back_the_output(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default().store("statlab.sessionBackup", &yesterday()))?;
    let log = page.find(None, "log", Name::Is("Output"))?;
    page.wait_for("yesterday's note", |page| Ok(page.text(log)?.contains("From yesterday")))?;
    let add = page.find(None, "button", Name::Is("Add note"))?;
    page.click(add)?;
    let text = page.find(None, "textbox", Name::Is("Note text"))?;
    page.click(text)?;
    page.type_text("And today")?;
    page.press("Control+Enter")?;
    page.wait_for("today's note", |page| Ok(page.text(log)?.contains("And today")))?;
    page.eval("new Promise((done) => setTimeout(done, 1000))")?;
    page.reload()?;
    let log = page.find(None, "log", Name::Is("Output"))?;
    page.wait_for("both notes after reloading", |page| {
        let text = page.text(log)?;
        Ok(text.contains("From yesterday") && text.contains("And today"))
    })?;
    let text = page.text(log)?;
    assert!(text.find("From yesterday") < text.find("And today"), "{text}");
    page.no_errors()
}
