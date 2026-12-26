//! The app as a whole: its menus, Output pane, language, updates and what it keeps across visits
//! (v1's src/app/app.test.ts).

use super::{Name, Setup, Site, Test};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("app: shows the menu bar, an empty output pane and the worksheet", shows_the_app),
    ("app: logs a chosen command with its menu path and planned phase", logs_a_planned_command),
    ("app: switches the whole interface to Spanish and remembers the choice", switches_to_spanish),
    ("app: checks for updates on request and says how it went", checks_for_updates),
    ("app: opens the Learn articles in a new tab", opens_learn_articles),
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
    page.no_errors()
}

fn logs_a_planned_command(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    page.menu(&["Stat", "Regression", "Orthogonal regression"])?;
    let log = page.find(None, "log", Name::Is("Output"))?;
    page.wait_eq("Stat › Regression › Orthogonal regression".to_owned(), |page| {
        let heading = page.css_one(Some(log), "h3")?.ok_or("no heading")?;
        page.text(heading)
    })?;
    let text = page.text(log)?;
    assert!(text.contains("It is planned for phase P11."), "{text}");
    assert!(text.contains("Read about this tool:"), "{text}");
    let lesson = page.find(Some(log), "link", Name::Ends("(opens in a new tab)"))?;
    let href = page.attr(lesson, "href")?.unwrap_or_default();
    assert!(href.starts_with("/learn/") && href.ends_with('/'), "{href}");

    let clear = page.find(None, "button", Name::Is("Clear"))?;
    page.click(clear)?;
    page.wait_for("the empty log", |page| Ok(page.text(log)?.contains("Choose an analysis")))?;
    page.no_errors()
}

fn switches_to_spanish(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    page.menu(&["Stat", "Regression", "Orthogonal regression"])?;
    let language = page.find(None, "combobox", Name::Is("Language"))?;
    page.select(language, "es")?;
    page.wait_eq(serde_json::json!("es"), |page| page.eval("document.documentElement.lang"))?;
    assert_eq!(page.eval("localStorage.getItem('statlab.lang')")?, "es");
    page.find(None, "menuitem", Name::Is("Estadísticas"))?;
    page.find(None, "combobox", Name::Is("Idioma"))?;
    let log = page.find(None, "log", Name::Is("Resultados"))?;
    let heading = page.css_one(Some(log), "h3")?.ok_or("no heading")?;
    assert_eq!(page.text(heading)?, "Estadísticas › Regresión › Regresión ortogonal");
    assert!(page.text(log)?.contains("Está prevista para la fase P11."));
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
    page.click(button)?;
    let status = page.css_one(None, ".statusbar__update")?.ok_or("no update status")?;
    assert_eq!(page.attr(status, "role")?.as_deref(), Some("status"));
    page.wait_eq("StatLab is up to date.".to_owned(), |page| page.text(status))?;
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

fn brings_back_the_output(site: &Site) -> Result<()> {
    let session = serde_json::json!({ "savedAt": 1, "value": {
        "info": { "title": "", "description": "" },
        "output": [{ "id": "e-1", "createdAt": "2026-12-01T10:00:00.000Z", "kind": "note", "text": "From yesterday" }],
        "report": { "toggled": [], "paper": "auto" },
    } });
    let mut page = site.open(Setup::default().store("statlab.sessionBackup", &session.to_string()))?;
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
