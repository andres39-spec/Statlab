//! Results that follow their data (v1's src/app/liveResults.app.test.ts): after an edit, a result
//! whose columns changed runs again in place (or offers Update when auto-update is off), and says
//! when a column it needs is gone.

use serde_json::{Value, json};

use super::{
    El, Name, Page, Site, Test, cell, cell_el, finished_entry, grid::header, open_dialog, press_button, requests, stored_session, us,
};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("live results: run again when a value they use changes, keeping the old result until the new one", follow),
    ("live results: offer Update when auto-update is off, and say when a column is gone", update),
];

fn start(follow: bool) -> super::Setup {
    let setup = us().worksheet(json!([
        { "name": "Diameter", "type": "numeric", "values": [10.2, 9.8, 10] },
        { "name": "Width", "type": "numeric", "values": [4, 5, 6] },
    ]));
    if follow { setup } else { setup.store("statlab.followData", "off") }
}

/// Descriptive statistics of Diameter, the cursor's column.
fn setup(site: &Site, follow: bool) -> Result<(Page, El)> {
    let mut page = site.open(start(follow))?;
    page.wait_eq("10.2".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "Descriptive statistics"], "Descriptive statistics")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    page.find(Some(entry), "table", Name::Any)?;
    Ok((page, entry))
}

fn runs(page: &mut Page) -> Result<usize> {
    Ok(requests(page)?.len())
}

/// The mean in the statistics table (Variable, N, N*, Mean, …).
fn mean(page: &mut Page, entry: El) -> Result<String> {
    let value = page.call(entry, "function(){return this.querySelector('table').rows[1].querySelectorAll('td')[2].textContent}", &[])?;
    Ok(value.as_str().unwrap_or_default().to_owned())
}

fn edit(page: &mut Page, row: usize, col: usize, text: &str) -> Result<()> {
    let el = cell_el(page, row, col)?;
    page.click(el)?;
    page.type_text(text)
}

/// Wait longer than the app's pause before it reruns, for checks that nothing ran.
fn pause(page: &mut Page) -> Result<()> {
    page.eval("new Promise((done) => setTimeout(done, 700))")?;
    Ok(())
}

fn follow(site: &Site) -> Result<()> {
    let (mut page, entry) = setup(site, true)?;
    page.hold_clipboard();
    // The mean of 10.2, 9.8 and 10.
    assert_eq!(mean(&mut page, entry)?, "10.000");
    // Another column changes: nothing to do.
    edit(&mut page, 0, 1, "40\n")?;
    pause(&mut page)?;
    assert_eq!(runs(&mut page)?, 1);

    page.eval("e2e.hold = true")?;
    edit(&mut page, 2, 0, "16\n")?;
    page.wait_eq(2, runs)?;
    assert_eq!(requests(&mut page)?[1]["call"]["input"], json!({ "columns": [{ "name": "Diameter", "values": [10.2, 9.8, 16] }] }));
    // While it runs, the old result stays, marked as updating.
    page.wait_for("the entry to say it is updating", |page| Ok(page.text(entry)?.contains("Updating with the changed data…")))?;
    assert_eq!(page.attr(entry, "aria-busy")?.as_deref(), Some("true"));
    assert_eq!(mean(&mut page, entry)?, "10.000");

    page.eval("e2e.release()")?;
    // (10.2 + 9.8 + 16) / 3 = 12.
    page.wait_eq("12.000".to_owned(), |page| mean(page, entry))?;
    let text = page.text(entry)?;
    assert!(!text.contains("Updating with the changed data…"), "{text}");
    assert!(text.contains("· updated "), "{text}");
    // Show code shows the script that made the new result.
    press_button(&mut page, Some(entry), "Show code")?;
    let code = page.css_one(Some(entry), "[aria-label='Python code']")?.ok_or("no Python code")?;
    let code = page.text(code)?;
    assert!(code.contains("10.2, 9.8, 16,"), "{code}");
    // So does the notebook.
    press_button(&mut page, Some(entry), "Download notebook")?;
    let (name, bytes) = page.download()?;
    assert_eq!(name, "descriptive_statistics.ipynb");
    let notebook: Value = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    let source = |cell: &Value| cell["source"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<String>();
    assert!(source(&notebook["cells"][0]).starts_with("# Descriptive statistics\n"));
    assert_eq!(source(&notebook["cells"][1]), code);
    // The project keeps what it needs to run the result again.
    page.wait_for("the session to keep the result's source", |page| {
        let saved = stored_session(page)?;
        Ok(saved.contains(r#""source":{"settings":{"columns":["Diameter"]}"#))
    })?;
    page.no_errors()
}

fn update(site: &Site) -> Result<()> {
    let (mut page, entry) = setup(site, false)?;
    let auto = page.find(None, "checkbox", Name::Is("Auto-update"))?;
    assert_eq!(page.prop(auto, "checked")?, false);
    edit(&mut page, 1, 0, "11\n")?;
    let update = page.find(Some(entry), "button", Name::Is("Update"))?;
    assert!(page.text(entry)?.contains("Its data changed since this ran."));
    assert_eq!(runs(&mut page)?, 1);
    page.click(update)?;
    // (10.2 + 11 + 10) / 3 = 10.4.
    page.wait_eq("10.400".to_owned(), |page| mean(page, entry))?;
    assert_eq!(runs(&mut page)?, 2);
    page.wait_for("Update to go", |page| Ok(page.query(Some(entry), "button", Name::Is("Update"))?.is_none()))?;

    // Renaming the column leaves the result on its old data, and says why.
    let first = cell_el(&mut page, 0, 0)?;
    page.click(first)?;
    page.press("ArrowUp")?;
    page.type_text("Dia\n")?;
    page.wait_eq("Dia".to_owned(), |page| header(page, -1, 0))?;
    page.wait_for("the entry to say the column is gone", |page| Ok(page.text(entry)?.contains("no column is named “Diameter” now")))?;
    assert_eq!(mean(&mut page, entry)?, "10.400");

    // Turning auto-update on runs nothing that cannot run.
    page.click(auto)?;
    pause(&mut page)?;
    assert_eq!(runs(&mut page)?, 2);
    page.no_errors()
}
