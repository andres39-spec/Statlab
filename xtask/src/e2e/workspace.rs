//! The project workspace (P4): starting one on a roadmap, its pane with the phases, tools and
//! analyses, the tool editor, attaching results to phases, tollgate reviews, and keeping all of it
//! in the project file and in autosave.

use serde_json::{Value, json};

use super::{El, Name, Page, Setup, Site, Test, finished_entry, mx, open_dialog, output, press_button, stored_session, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("workspace: starts a DMAIC workspace and adds a charter that works out its numbers", charter),
    ("workspace: adds, removes and puts back a tool, and asks before replacing the workspace", tools),
    ("workspace: attaches analyses to phases and passes and reopens a tollgate", tollgate),
    ("workspace: keeps everything in the project file and in autosave, in Spanish", saves_in_spanish),
    ("workspace: asks for a roadmap before a tool, and stacks the pane on a narrow screen", narrow),
    ("workspace: puts a removed tool back under a free id, and forgets it with the workspace", undo_ids),
    ("workspace: says so when a project holds tools this version cannot read", unknown_tools),
    ("workspace: shows each column's hint and reads coded columns as words", column_hints),
    ("workspace: attaches a suggested analysis to its phase, and offers every suggested analysis as a button", suggestions),
];

fn sheet() -> Value {
    json!([{ "name": "Diameter", "type": "numeric", "values": [10.2, 9.8, 10.1, 10] }])
}

fn open(site: &Site, setup: Setup) -> Result<Page> {
    let mut page = site.open(setup.worksheet(sheet()))?;
    page.find(None, "grid", Name::Any)?;
    Ok(page)
}

/// Start a workspace on the dialog's first choice (DMAIC); the pane, once it shows.
fn new_workspace(page: &mut Page, path: &[&str], title: &str, create: &str, pane: &str) -> Result<El> {
    let dialog = open_dialog(page, path, title)?;
    let dmaic = page.find(Some(dialog), "radio", Name::Is("DMAIC"))?;
    assert_eq!(page.prop(dmaic, "checked")?, true);
    press_button(page, Some(dialog), create)?;
    page.find(None, "region", Name::Is(pane))
}

fn status(page: &mut Page, root: El, name: &str) -> Result<El> {
    page.find(Some(root), "status", Name::Is(name))
}

fn closed(page: &mut Page, title: &str) -> Result<()> {
    page.wait_for(&format!("{title} to close"), |page| Ok(page.query(None, "dialog", Name::Is(title))?.is_none()))
}

/// The session autosave stored, once it holds `text`.
fn wait_stored(page: &mut Page, text: &str) -> Result<Value> {
    wait_stored_all(page, &[text])
}

/// The session autosave stored, once it holds every one of `texts` at once.
fn wait_stored_all(page: &mut Page, texts: &[&str]) -> Result<Value> {
    wait_stored_that(page, &format!("autosave to keep {texts:?}"), |session| {
        let written = session.to_string();
        texts.iter().all(|text| written.contains(text))
    })
}

/// The session autosave stored, once `done` holds of it: autosave writes a moment after each
/// change, so what it holds can be from before the last one.
fn wait_stored_that(page: &mut Page, what: &str, done: impl Fn(&Value) -> bool) -> Result<Value> {
    let mut found = Value::Null;
    page.wait_for(what, |page| {
        let stored = stored_session(page)?;
        let record: Value = serde_json::from_str(&stored).unwrap_or(Value::Null);
        let session = match &record["value"] {
            Value::String(text) => serde_json::from_str(text).unwrap_or(Value::Null),
            value => value.clone(),
        };
        if done(&session) {
            found = session;
            return Ok(true);
        }
        Ok(false)
    })?;
    Ok(found)
}

fn charter(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    let pane = new_workspace(&mut page, &["Project", "New workspace"], "New workspace", "Create", "Project workspace")?;
    let define = page.find(Some(pane), "tab", Name::Starts("Define"))?;
    assert_eq!(page.attr(define, "aria-selected")?.as_deref(), Some("true"));
    assert!(page.text(pane)?.contains("An approved charter with a baseline metric and a goal"));
    // The menu adds the charter to the current phase and opens it.
    let dialog = open_dialog(&mut page, &["Project", "Define and Plan", "Project charter"], "Project charter")?;
    assert!(page.text(dialog)?.contains("States the problem, the goal and its metric"));
    let gap = status(&mut page, dialog, "Change to reach the goal")?;
    assert_eq!(page.text(gap)?, "—");
    type_into(&mut page, dialog, "Baseline", "12.5")?;
    type_into(&mut page, dialog, "Goal", "8")?;
    // 8 − 12.5 = −4.5, which is 100 × −4.5 / 12.5 = −36% of the baseline.
    page.wait_eq("-4.5".to_owned(), |page| page.text(gap))?;
    let share = status(&mut page, dialog, "Change, % of the baseline")?;
    assert_eq!(page.text(share)?, "-36");
    // Text that is not a number is flagged and not kept: the field reads as blank.
    let goal = type_into(&mut page, dialog, "Goal", "eight")?;
    page.wait_eq(Some("true".to_owned()), |page| page.attr(goal, "aria-invalid"))?;
    assert!(page.text(dialog)?.contains("Type a number, or leave it blank."));
    assert_eq!(page.text(gap)?, "—");
    type_into(&mut page, dialog, "Goal", "10")?;
    page.wait_eq("-2.5".to_owned(), |page| page.text(gap))?;
    // The team table starts with three empty rows, which count no one; a named row counts, and
    // a row added takes focus.
    let team = status(&mut page, dialog, "Team members")?;
    assert_eq!(page.text(team)?, "—");
    type_into(&mut page, dialog, "Name, row 1", "Ana")?;
    page.wait_eq("1".to_owned(), |page| page.text(team))?;
    press_button(&mut page, Some(dialog), "Add row")?;
    let fourth = page.find(Some(dialog), "textbox", Name::Is("Name, row 4"))?;
    page.wait_for("the new row's first cell to take focus", |page| page.focused(fourth))?;
    page.type_text("Luis")?;
    page.wait_eq("2".to_owned(), |page| page.text(team))?;
    // Moving a row down keeps what was typed in it.
    press_button(&mut page, Some(dialog), "Move row 1 down")?;
    let second = page.find(Some(dialog), "textbox", Name::Is("Name, row 2"))?;
    page.wait_eq(json!("Ana"), |page| page.prop(second, "value"))?;
    press_button(&mut page, Some(dialog), "Remove row 4")?;
    page.wait_eq("1".to_owned(), |page| page.text(team))?;
    press_button(&mut page, Some(dialog), "Done")?;
    closed(&mut page, "Project charter")?;
    page.find(Some(pane), "button", Name::Is("Project charter"))?;
    let team = |session: &Value| -> Vec<String> {
        let rows = session["workspace"]["tools"][0]["data"]["team"].as_array().cloned().unwrap_or_default();
        rows.iter().filter_map(|row| row["name"].as_str().map(str::to_owned)).collect()
    };
    let session = wait_stored_that(&mut page, "autosave to keep the team without row 4", |session| team(session) == ["", "Ana", ""])?;
    let tool = &session["workspace"]["tools"][0];
    assert_eq!((tool["kind"].as_str(), tool["phase"].as_str()), (Some("charter"), Some("define")));
    assert_eq!((tool["data"]["baseline"].as_f64(), tool["data"]["goal"].as_f64()), (Some(12.5), Some(10.0)));
    // Project › Show workspace hides the pane and shows it again.
    page.menu(&["Project", "Show workspace"])?;
    page.wait_for("the pane to close", |page| Ok(page.query(None, "region", Name::Is("Project workspace"))?.is_none()))?;
    page.menu(&["Project", "Show workspace"])?;
    page.find(None, "region", Name::Is("Project workspace"))?;
    page.no_errors()
}

fn tools(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    let pane = new_workspace(&mut page, &["Project", "New workspace"], "New workspace", "Create", "Project workspace")?;
    // The pane adds the phase's usual tools, the charter first.
    let kind = page.find(Some(pane), "combobox", Name::Is("Tool to add"))?;
    assert_eq!(page.prop(kind, "value")?, "charter");
    page.select(kind, "sipoc")?;
    press_button(&mut page, Some(pane), "Add")?;
    let dialog = page.find(None, "dialog", Name::Is("SIPOC"))?;
    // The lesson is a link in the footer.
    let link = page.find(Some(dialog), "link", Name::Starts("Learn about this tool"))?;
    assert_eq!(page.attr(link, "href")?.as_deref(), Some("/learn/sipoc-diagram/"));
    type_into(&mut page, dialog, "Title", "SIPOC of the paint line")?;
    type_into(&mut page, dialog, "Process step, row 1", "Load parts")?;
    page.press("Escape")?;
    closed(&mut page, "SIPOC")?;
    let open_tool = page.find(Some(pane), "button", Name::Is("SIPOC of the paint line"))?;
    // Opened again, it shows what was typed.
    page.click(open_tool)?;
    let dialog = page.find(None, "dialog", Name::Is("SIPOC"))?;
    let step = page.find(Some(dialog), "textbox", Name::Is("Process step, row 1"))?;
    assert_eq!(page.prop(step, "value")?, "Load parts");
    press_button(&mut page, Some(dialog), "Done")?;
    closed(&mut page, "SIPOC")?;
    // Removed, then put back with Undo.
    press_button(&mut page, Some(pane), "Remove “SIPOC of the paint line”")?;
    page.wait_for("the tool to go", |page| Ok(page.query(Some(pane), "button", Name::Is("SIPOC of the paint line"))?.is_none()))?;
    assert!(page.text(pane)?.contains("Removed “SIPOC of the paint line”."));
    press_button(&mut page, Some(pane), "Undo")?;
    page.find(Some(pane), "button", Name::Is("SIPOC of the paint line"))?;
    // A second workspace asks before it replaces this one.
    let dialog = open_dialog(&mut page, &["Project", "New workspace"], "New workspace")?;
    let pdca = page.find(Some(dialog), "radio", Name::Is("PDCA"))?;
    page.click(pdca)?;
    press_button(&mut page, Some(dialog), "Create")?;
    let alert = page.find(Some(dialog), "alert", Name::Any)?;
    assert!(page.text(alert)?.contains("already has a DMAIC workspace with 1 tool"), "{}", page.text(alert)?);
    press_button(&mut page, Some(dialog), "Replace it")?;
    closed(&mut page, "New workspace")?;
    let pane = page.find(None, "region", Name::Is("Project workspace"))?;
    page.find(Some(pane), "tab", Name::Starts("Plan"))?;
    assert!(page.query(Some(pane), "button", Name::Is("SIPOC of the paint line"))?.is_none());
    page.no_errors()
}

fn tollgate(site: &Site) -> Result<()> {
    let mut page = open(site, mx().store("statlab.author", "Ana Pérez"))?;
    let pane = new_workspace(&mut page, &["Project", "New workspace"], "New workspace", "Create", "Project workspace")?;
    // An analysis run now goes to the current phase, Define.
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "Descriptive statistics"], "Descriptive statistics")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let show = "Show “Descriptive statistics” in the output";
    page.find(Some(pane), "button", Name::Is(show))?;
    let phase = page.find(Some(entry), "combobox", Name::Is("Phase of “Descriptive statistics”"))?;
    assert_eq!(page.prop(phase, "value")?, "define");
    // Moved to Measure in the Output pane, it leaves Define's list for Measure's.
    page.select(phase, "measure")?;
    page.wait_for("Define to lose the analysis", |page| Ok(page.query(Some(pane), "button", Name::Is(show))?.is_none()))?;
    // The phases are tabs: the arrow keys move between them.
    let define = page.find(Some(pane), "tab", Name::Starts("Define"))?;
    page.click(define)?;
    page.press("ArrowRight")?;
    let measure = page.find(Some(pane), "tab", Name::Starts("Measure"))?;
    page.wait_for("Measure to take focus", |page| page.focused(measure))?;
    assert_eq!(page.attr(measure, "aria-selected")?.as_deref(), Some("true"));
    let link = page.find(Some(pane), "button", Name::Is(show))?;
    page.click(link)?;
    page.wait_for("the entry to take focus", |page| page.focused(entry))?;
    // The review of Define: its questions, the reviewer from Project details, and the date.
    page.click(measure)?;
    page.press("Home")?;
    let define = page.find(Some(pane), "tab", Name::Starts("Define"))?;
    page.wait_for("Define to take focus", |page| page.focused(define))?;
    press_button(&mut page, Some(pane), "Tollgate review…")?;
    let review = page.find(None, "dialog", Name::Is("Tollgate review: Define"))?;
    let checks = page.all(Some(review), "checkbox", Name::Any)?;
    assert_eq!(checks.len(), 5);
    page.click(checks[0])?;
    page.click(checks[1])?;
    page.wait_for("the count of questions left", |page| Ok(page.text(review)?.contains("3 of 5 questions are not ticked yet.")))?;
    let reviewer = page.find(Some(review), "textbox", Name::Is("Reviewer"))?;
    assert_eq!(page.prop(reviewer, "value")?, "Ana Pérez");
    type_into(&mut page, review, "Notes", "Sponsor approved on the floor.")?;
    press_button(&mut page, Some(review), "Pass the phase")?;
    closed(&mut page, "Tollgate review: Define")?;
    // Measure is now current and shown; Define says it passed.
    let measure = page.find(Some(pane), "tab", Name::Starts("Measure"))?;
    page.wait_eq(Some("true".to_owned()), |page| page.attr(measure, "aria-selected"))?;
    page.wait_for("focus on the phase now current", |page| page.focused(measure))?;
    assert!(page.attr(measure, "class")?.unwrap_or_default().contains("stepper__step--current"));
    let define = page.find(Some(pane), "tab", Name::Starts("Define"))?;
    assert!(page.names(Some(pane), "tab")?[0].contains("passed"), "{:?}", page.names(Some(pane), "tab")?);
    page.click(define)?;
    page.wait_for("Define's sign-off", |page| Ok(page.text(pane)?.contains("by Ana Pérez.")))?;
    let session = wait_stored(&mut page, "\"passed\"")?;
    let ws = &session["workspace"];
    assert_eq!(ws["current"], "measure");
    assert_eq!(ws["phases"][0]["checks"], json!([true, true, false, false, false]));
    assert_eq!(ws["phases"][0]["notes"], "Sponsor approved on the floor.");
    assert_eq!(ws["links"][0]["phase"], "measure", "{ws}");
    // Reopened, Define is current again.
    press_button(&mut page, Some(pane), "Tollgate review…")?;
    let review = page.find(None, "dialog", Name::Is("Tollgate review: Define"))?;
    let checks = page.all(Some(review), "checkbox", Name::Any)?;
    assert_eq!(page.prop(checks[1], "checked")?, true);
    press_button(&mut page, Some(review), "Reopen the phase")?;
    closed(&mut page, "Tollgate review: Define")?;
    let define = page.find(Some(pane), "tab", Name::Starts("Define"))?;
    page.wait_for("Define to be current again", |page| {
        Ok(page.attr(define, "class")?.unwrap_or_default().contains("stepper__step--current"))
    })?;
    // No phase: the analysis leaves every list.
    let log = output(&mut page)?;
    let phase = page.find(Some(log), "combobox", Name::Is("Phase of “Descriptive statistics”"))?;
    page.select(phase, "")?;
    let session = wait_stored(&mut page, "\"links\":[]")?;
    assert_eq!(session["workspace"]["current"], "define");
    page.no_errors()
}

fn saves_in_spanish(site: &Site) -> Result<()> {
    let spanish = || Setup::default().locale("es-MX").store("statlab.lang", "es");
    let mut page = open(site, spanish())?;
    let pane = new_workspace(
        &mut page,
        &["Proyecto", "Nuevo espacio de trabajo"],
        "Nuevo espacio de trabajo",
        "Crear",
        "Espacio de trabajo del proyecto",
    )?;
    page.find(Some(pane), "tab", Name::Starts("Definir"))?;
    let dialog = open_dialog(&mut page, &["Proyecto", "Definir y planear", "Acta del proyecto"], "Acta del proyecto")?;
    type_into(&mut page, dialog, "Línea base", "12.5")?;
    type_into(&mut page, dialog, "Meta", "8")?;
    let gap = status(&mut page, dialog, "Cambio para llegar a la meta")?;
    page.wait_eq("-4.5".to_owned(), |page| page.text(gap))?;
    press_button(&mut page, Some(dialog), "Listo")?;
    closed(&mut page, "Acta del proyecto")?;
    // Saved with the project.
    page.menu(&["Archivo"])?;
    let save = page.find(None, "menuitem", Name::Is("Guardar proyecto"))?;
    page.click(save)?;
    let (name, bytes) = page.download()?;
    let project: Value = serde_json::from_slice(&bytes).map_err(|error| format!("{name}: {error}"))?;
    assert_eq!(project["workspace"]["roadmap"], "dmaic");
    assert_eq!(project["workspace"]["tools"][0]["data"]["baseline"].as_f64(), Some(12.5));
    assert_eq!(project["workspace"]["tools"][0]["title"], "Acta del proyecto");
    // Opened on another visit, the pane opens by itself with the charter.
    let mut other = site.open(spanish())?;
    other.find(None, "grid", Name::Any)?;
    let file = other.file("proyecto.statlab", &bytes)?;
    other.menu(&["Archivo", "Abrir proyecto"])?;
    other.choose_files(&[file])?;
    let pane = other.find(None, "region", Name::Is("Espacio de trabajo del proyecto"))?;
    let charter = other.find(Some(pane), "button", Name::Is("Acta del proyecto"))?;
    other.click(charter)?;
    let dialog = other.find(None, "dialog", Name::Is("Acta del proyecto"))?;
    let baseline = other.find(Some(dialog), "textbox", Name::Is("Línea base"))?;
    assert_eq!(other.prop(baseline, "value")?, "12.5");
    let gap = status(&mut other, dialog, "Cambio para llegar a la meta")?;
    assert_eq!(other.text(gap)?, "-4.5");
    press_button(&mut other, Some(dialog), "Listo")?;
    closed(&mut other, "Acta del proyecto")?;
    other.no_errors()?;
    // Reloaded, autosave brings the workspace back with its pane.
    wait_stored(&mut page, "\"charter\"")?;
    page.reload()?;
    let pane = page.find(None, "region", Name::Is("Espacio de trabajo del proyecto"))?;
    page.find(Some(pane), "button", Name::Is("Acta del proyecto"))?;
    page.no_errors()
}

fn narrow(site: &Site) -> Result<()> {
    let mut page = open(site, Setup { width: 420, height: 800, ..mx() })?;
    // A tool chosen with no workspace asks for a roadmap first, then opens in its first phase.
    let dialog = open_dialog(&mut page, &["Project", "Define and Plan", "SIPOC"], "New workspace")?;
    assert!(page.text(dialog)?.contains("then “SIPOC” opens in its first phase"));
    press_button(&mut page, Some(dialog), "Create")?;
    let editor = page.find(None, "dialog", Name::Is("SIPOC"))?;
    press_button(&mut page, Some(editor), "Done")?;
    closed(&mut page, "SIPOC")?;
    let pane = page.find(None, "region", Name::Is("Project workspace"))?;
    page.find(Some(pane), "button", Name::Is("SIPOC"))?;
    // On a phone the pane takes the screen's width, above the Output pane.
    let box_of = |page: &mut Page, selector: &str| -> Result<(f64, f64)> {
        let found = page.eval(&format!(
            "(() => {{ const r = document.querySelector('{selector}').getBoundingClientRect(); return [r.top, r.width]; }})()"
        ))?;
        Ok((found[0].as_f64().unwrap_or(f64::NAN), found[1].as_f64().unwrap_or(f64::NAN)))
    };
    let (pane_top, pane_width) = box_of(&mut page, ".projectpane")?;
    let (output_top, output_width) = box_of(&mut page, ".output")?;
    assert!(pane_width > 360.0 && (pane_width - output_width).abs() < 40.0, "{pane_width} {output_width}");
    assert!(pane_top < output_top, "{pane_top} {output_top}");
    // Its close button hides it.
    press_button(&mut page, Some(pane), "Hide the workspace")?;
    page.wait_for("the pane to close", |page| Ok(page.query(None, "region", Name::Is("Project workspace"))?.is_none()))?;
    page.no_errors()
}

/// Add a tool of a kind from the pane, name it and close it.
fn add_named(page: &mut Page, pane: El, kind: &str, dialog_title: &str, title: &str) -> Result<()> {
    let select = page.find(Some(pane), "combobox", Name::Is("Tool to add"))?;
    page.select(select, kind)?;
    press_button(page, Some(pane), "Add")?;
    let dialog = page.find(None, "dialog", Name::Is(dialog_title))?;
    if !title.is_empty() {
        type_into(page, dialog, "Title", title)?;
    }
    press_button(page, Some(dialog), "Done")?;
    closed(page, dialog_title)
}

fn undo_ids(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    let pane = new_workspace(&mut page, &["Project", "New workspace"], "New workspace", "Create", "Project workspace")?;
    // "Tool to add" lists each tool once, the phase's usual ones first.
    let values = page.eval("[...document.querySelectorAll('.projectpane__add option')].map(option => option.value)")?;
    let values: Vec<&str> = values.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let mut unique = values.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), values.len(), "{values:?}");
    assert_eq!(values.first(), Some(&"charter"));
    add_named(&mut page, pane, "sipoc", "SIPOC", "First SIPOC")?;
    add_named(&mut page, pane, "sipoc", "SIPOC", "Second SIPOC")?;
    // The first (t1) removed, a new tool takes a new id (t3), never the freed one; Undo puts the
    // first back under its own id, in its place.
    press_button(&mut page, Some(pane), "Remove “First SIPOC”")?;
    page.wait_for("the tool to go", |page| Ok(page.query(Some(pane), "button", Name::Is("First SIPOC"))?.is_none()))?;
    add_named(&mut page, pane, "sipoc", "SIPOC", "")?;
    press_button(&mut page, Some(pane), "Undo")?;
    let first = page.find(Some(pane), "button", Name::Is("First SIPOC"))?;
    page.wait_for("the tool put back to take focus", |page| page.focused(first))?;
    // Autosave may still hold the moment before Undo: wait for the new tool and the one put back.
    let session = wait_stored_all(&mut page, &["\"id\":\"t3\"", "\"title\":\"First SIPOC\""])?;
    let tools = session["workspace"]["tools"].as_array().cloned().unwrap_or_default();
    let ids: Vec<&str> = tools.iter().filter_map(|tool| tool["id"].as_str()).collect();
    let titles: Vec<&str> = tools.iter().filter_map(|tool| tool["title"].as_str()).collect();
    assert_eq!(titles, ["First SIPOC", "Second SIPOC", "SIPOC"], "{session}");
    assert_eq!(ids, ["t1", "t2", "t3"], "{session}");
    // Typing in the one put back leaves the new one as it was.
    page.click(first)?;
    let dialog = page.find(None, "dialog", Name::Is("SIPOC"))?;
    type_into(&mut page, dialog, "Process step, row 1", "Weigh")?;
    press_button(&mut page, Some(dialog), "Done")?;
    closed(&mut page, "SIPOC")?;
    page.wait_for("focus back on the tool", |page| page.focused(first))?;
    let fresh = page.find(Some(pane), "button", Name::Is("SIPOC"))?;
    page.click(fresh)?;
    let dialog = page.find(None, "dialog", Name::Is("SIPOC"))?;
    let step = page.find(Some(dialog), "textbox", Name::Is("Process step, row 1"))?;
    assert_eq!(page.prop(step, "value")?, "");
    press_button(&mut page, Some(dialog), "Done")?;
    closed(&mut page, "SIPOC")?;
    let session = wait_stored(&mut page, "Weigh")?;
    let weighed: Vec<&str> = session["workspace"]["tools"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|tool| tool.to_string().contains("Weigh"))
        .filter_map(|tool| tool["id"].as_str())
        .collect();
    assert_eq!(weighed, ["t1"], "{session}");
    // A tool removed, then a new workspace: nothing is left to put back.
    press_button(&mut page, Some(pane), "Remove “Second SIPOC”")?;
    page.wait_for("the Undo bar", |page| Ok(page.text(pane)?.contains("Removed “Second SIPOC”.")))?;
    let dialog = open_dialog(&mut page, &["Project", "New workspace"], "New workspace")?;
    press_button(&mut page, Some(dialog), "Create")?;
    press_button(&mut page, Some(dialog), "Replace it")?;
    closed(&mut page, "New workspace")?;
    let pane = page.find(None, "region", Name::Is("Project workspace"))?;
    page.wait_for("the Undo bar to go", |page| Ok(!page.text(pane)?.contains("Removed")))?;
    assert!(page.query(Some(pane), "button", Name::Is("Undo"))?.is_none());
    page.no_errors()
}

fn column_hints(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    let pane = new_workspace(&mut page, &["Project", "New workspace"], "New workspace", "Create", "Project workspace")?;
    let select = page.find(Some(pane), "combobox", Name::Is("Tool to add"))?;
    page.select(select, "pfmea")?;
    press_button(&mut page, Some(pane), "Add")?;
    let dialog = page.find(None, "dialog", Name::Is("Process FMEA"))?;
    // A rating's scale is under its column's name and describes each of its cells.
    let severity = page.find(Some(dialog), "textbox", Name::Is("Severity (S), row 1"))?;
    let described = |page: &mut Page, el: El| -> Result<String> {
        let ids = page.attr(el, "aria-describedby")?.unwrap_or_default();
        let found =
            page.eval(&format!("'{ids}'.split(' ').map(id => (document.getElementById(id) || {{}}).textContent || '').join(' ')"))?;
        Ok(found.as_str().unwrap_or_default().to_owned())
    };
    assert!(described(&mut page, severity)?.starts_with("How bad the effect is"), "{}", described(&mut page, severity)?);
    let more = page.css(Some(dialog), "details.tooled__colmore summary")?;
    assert!(!more.is_empty());
    assert_eq!(page.text(more[0])?, "What it means");
    type_into(&mut page, dialog, "Severity (S), row 1", "9")?;
    type_into(&mut page, dialog, "Occurrence (O), row 1", "9")?;
    type_into(&mut page, dialog, "Detection (D), row 1", "9")?;
    // The action priority reads as a word, with its codes still explained.
    let priority = status(&mut page, dialog, "Action priority, row 1")?;
    page.wait_eq("High".to_owned(), |page| page.text(priority))?;
    assert!(described(&mut page, priority)?.starts_with("High: act now"), "{}", described(&mut page, priority)?);
    let rpn = status(&mut page, dialog, "RPN, row 1")?;
    assert_eq!(page.text(rpn)?, "729");
    // A rating the scale does not take is flagged, not read silently.
    type_into(&mut page, dialog, "Detection (D), row 1", "11")?;
    let detection = page.find(Some(dialog), "textbox", Name::Is("Detection (D), row 1"))?;
    page.wait_eq(Some("true".to_owned()), |page| page.attr(detection, "aria-invalid"))?;
    assert!(described(&mut page, detection)?.contains("outside what the field takes"), "{}", described(&mut page, detection)?);
    type_into(&mut page, dialog, "Detection (D), row 1", "9")?;
    page.wait_eq(None, |page| page.attr(detection, "aria-invalid"))?;
    press_button(&mut page, Some(dialog), "Done")?;
    closed(&mut page, "Process FMEA")?;
    // An impact against effort's quadrant reads as words too.
    let select = page.find(Some(pane), "combobox", Name::Is("Tool to add"))?;
    page.select(select, "impact-effort")?;
    press_button(&mut page, Some(pane), "Add")?;
    let dialog = page.find(None, "dialog", Name::Starts("Impact"))?;
    let impact = page.find(Some(dialog), "textbox", Name::Is("Impact, row 1"))?;
    assert!(described(&mut page, impact)?.contains("1 (little) to 10 (a lot)"));
    assert!(page.text(dialog)?.contains("1 (little) to 10 (a lot)"));
    type_into(&mut page, dialog, "Impact, row 1", "9")?;
    type_into(&mut page, dialog, "Effort, row 1", "2")?;
    let quadrant = status(&mut page, dialog, "Quadrant, row 1")?;
    page.wait_eq("Quick win".to_owned(), |page| page.text(quadrant))?;
    page.press("Escape")?;
    page.wait_for("the editor to close", |page| Ok(page.query(None, "dialog", Name::Starts("Impact"))?.is_none()))?;
    page.no_errors()
}

fn suggestions(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    let pane = new_workspace(&mut page, &["Project", "New workspace"], "New workspace", "Create", "Project workspace")?;
    // Define is current; an analysis started from Measure's suggestions goes to Measure.
    let measure = page.find(Some(pane), "tab", Name::Starts("Measure"))?;
    page.click(measure)?;
    press_button(&mut page, Some(pane), "Graphical summary")?;
    let dialog = page.find(None, "dialog", Name::Is("Graphical summary"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let phase = page.find(Some(entry), "combobox", Name::Is("Phase of “Graphical summary”"))?;
    assert_eq!(page.prop(phase, "value")?, "measure");
    page.find(Some(pane), "button", Name::Is("Show “Graphical summary” in the output"))?;
    // The same analysis from the menu goes to the current phase.
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "Descriptive statistics"], "Descriptive statistics")?;
    press_button(&mut page, Some(dialog), "OK")?;
    page.wait_for("the second result", |page| {
        let log = output(page)?;
        Ok(page.query(Some(log), "combobox", Name::Is("Phase of “Descriptive statistics”"))?.is_some())
    })?;
    let log = output(&mut page)?;
    let phase = page.find(Some(log), "combobox", Name::Is("Phase of “Descriptive statistics”"))?;
    page.wait_eq(json!("define"), |page| page.prop(phase, "value"))?;
    // A dominant-cause search: its measurement agreement plot, built in P5, is a button beside the gage R&R.
    let dialog = open_dialog(&mut page, &["Project", "New workspace"], "New workspace")?;
    let dominant = page.find(Some(dialog), "radio", Name::Is("Dominant-cause search"))?;
    page.click(dominant)?;
    press_button(&mut page, Some(dialog), "Create")?;
    press_button(&mut page, Some(dialog), "Replace it")?;
    closed(&mut page, "New workspace")?;
    let pane = page.find(None, "region", Name::Is("Project workspace"))?;
    let check = page.find(Some(pane), "tab", Name::Starts("Check the measurement"))?;
    page.click(check)?;
    page.find(Some(pane), "button", Name::Starts("Measurement agreement"))?;
    assert!(page.css(Some(pane), ".projectpane__planned")?.is_empty());
    page.find(Some(pane), "button", Name::Starts("Gage R&R (crossed)"))?;
    page.no_errors()
}

fn unknown_tools(site: &Site) -> Result<()> {
    // An empty worksheet, so opening asks nothing.
    let mut page = site.open(mx())?;
    page.find(None, "grid", Name::Any)?;
    // A file from a newer StatLab: a charter this version reads and a tool it does not know.
    let text = super::projects::project_file(
        serde_json::json!([{ "name": "C1", "type": "numeric", "values": [1, 2] }]),
        serde_json::json!([]),
        "",
        "",
    )?;
    let mut project: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    project["version"] = 3.into();
    project["workspace"] = serde_json::json!({
        "roadmap": "dmaic",
        "current": "define",
        "tools": [
            { "id": "t1", "kind": "charter", "phase": "define", "title": "Project charter", "data": {} },
            { "id": "t2", "kind": "tool-from-the-future", "phase": "define", "title": "Something new", "data": {} }
        ]
    });
    let file = page.file("newer.statlab", project.to_string().as_bytes())?;
    page.menu(&["File", "Open project"])?;
    page.choose_files(&[file])?;
    let pane = page.find(None, "region", Name::Is("Project workspace"))?;
    page.find(Some(pane), "button", Name::Is("Project charter"))?;
    page.wait_for("the notice of the tool left out", |page| {
        Ok(page.eval("document.body.innerText")?.as_str().unwrap_or_default().contains("could not be read and were left out (1)"))
    })?;
    page.no_errors()
}
