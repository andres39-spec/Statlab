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
    let mut found = Value::Null;
    page.wait_for(&format!("autosave to keep {text}"), |page| {
        let stored = stored_session(page)?;
        let record: Value = serde_json::from_str(&stored).unwrap_or(Value::Null);
        let session = match &record["value"] {
            Value::String(text) => serde_json::from_str(text).unwrap_or(Value::Null),
            value => value.clone(),
        };
        if session.to_string().contains(text) {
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
    // The team table starts with three rows; a row added is counted and takes focus.
    let team = status(&mut page, dialog, "Team members")?;
    assert_eq!(page.text(team)?, "3");
    type_into(&mut page, dialog, "Name, row 1", "Ana")?;
    press_button(&mut page, Some(dialog), "Add row")?;
    page.wait_eq("4".to_owned(), |page| page.text(team))?;
    let fourth = page.find(Some(dialog), "textbox", Name::Is("Name, row 4"))?;
    page.wait_for("the new row's first cell to take focus", |page| page.focused(fourth))?;
    page.type_text("Luis")?;
    // Moving a row down keeps what was typed in it.
    press_button(&mut page, Some(dialog), "Move row 1 down")?;
    let second = page.find(Some(dialog), "textbox", Name::Is("Name, row 2"))?;
    page.wait_eq(json!("Ana"), |page| page.prop(second, "value"))?;
    press_button(&mut page, Some(dialog), "Remove row 4")?;
    page.wait_eq("3".to_owned(), |page| page.text(team))?;
    press_button(&mut page, Some(dialog), "Done")?;
    closed(&mut page, "Project charter")?;
    page.find(Some(pane), "button", Name::Is("Project charter"))?;
    let session = wait_stored(&mut page, "\"Ana\"")?;
    let tool = &session["workspace"]["tools"][0];
    assert_eq!((tool["kind"].as_str(), tool["phase"].as_str()), (Some("charter"), Some("define")));
    assert_eq!((tool["data"]["baseline"].as_f64(), tool["data"]["goal"].as_f64()), (Some(12.5), Some(10.0)));
    let names: Vec<&str> = tool["data"]["team"].as_array().into_iter().flatten().filter_map(|row| row["name"].as_str()).collect();
    assert_eq!(names, ["", "Ana", ""]);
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
