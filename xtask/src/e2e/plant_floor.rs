//! Data › Plant-floor data entry (P10): a station set up once, readings keyed, tapped, pasted and
//! typed by a gauge, alarms answered beside the reading, and all of it back after a reload.

use serde_json::{Value, json};

use super::{
    El, Name, Page, Setup, Site, Test, es, finished_entry, mx, open_dialog, output, press_button, stored_session, type_into, wait_column,
};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("plant floor: an I-MR station from its setup to an answered alarm, an undo and a reload", individuals),
    ("plant floor: limits worked out from the station's first points, then held", estimates),
    ("plant floor: a P chart station counts with its plus and minus keys", defectives),
    ("plant floor: Pre-Control says when to adjust, with decimal commas, in Spanish", zones),
    ("plant floor: limits from readings already there, a pasted block and a slipped decimal mark", baseline),
    ("plant floor: fits a phone 360 pixels wide", phone),
    ("plant floor: a project keeps its station, and says when it cannot read one", projects),
];

const PATH: &[&str] = &["Data", "Plant-floor data entry"];
const SETUP: &str = "Plant-floor data entry";

fn open(site: &Site, setup: Setup) -> Result<Page> {
    let mut page = site.open(setup)?;
    page.find(None, "grid", Name::Any)?;
    Ok(page)
}

fn said(page: &mut Page, text: &str) -> Result<()> {
    page.wait_for(&format!("the screen to say {text:?}"), |page| Ok(text_of(page)?.contains(text)))
}

fn text_of(page: &mut Page) -> Result<String> {
    let shown = page.eval("document.querySelector('.floor')?.innerText ?? ''")?;
    Ok(shown.as_str().unwrap_or_default().replace('\u{a0}', " "))
}

/// The alarm's words, as a screen reader is told them.
fn alarm(page: &mut Page) -> Result<String> {
    Ok(page.eval("document.querySelector('.floor__alarm [role=alert]')?.innerText ?? ''")?.as_str().unwrap_or_default().to_owned())
}

fn wait_alarm(page: &mut Page, text: &str) -> Result<()> {
    page.wait_for(&format!("the alarm {text:?}"), |page| Ok(alarm(page)?.contains(text)))
}

/// A reading typed where the focus is, as a gauge types it, and the screen's word that it is written.
fn enter(page: &mut Page, text: &str) -> Result<()> {
    page.type_text(text)?;
    page.press("Enter")
}

fn closed(page: &mut Page, title: &str) -> Result<()> {
    page.wait_for(&format!("{title} to close"), |page| Ok(page.query(None, "dialog", Name::Is(title))?.is_none()))
}

fn choose(page: &mut Page, dialog: El, name: &str) -> Result<()> {
    let radio = page.find(Some(dialog), "radio", Name::Is(name))?;
    page.click(radio)
}

/// A station of single readings about 25 with σ 0.01, its limits known.
fn known(page: &mut Page) -> Result<El> {
    let setup = open_dialog(page, PATH, SETUP)?;
    type_into(page, setup, "What is measured or counted", "Diameter")?;
    type_into(page, setup, "Unit", "mm")?;
    type_into(page, setup, "Lower specification limit", "24.95")?;
    type_into(page, setup, "Upper specification limit", "25.05")?;
    choose(page, setup, "Known values")?;
    type_into(page, setup, "Process mean (μ)", "25")?;
    type_into(page, setup, "Standard deviation of single readings (σ)", "0.01")?;
    Ok(setup)
}

fn individuals(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    let setup = open_dialog(&mut page, PATH, SETUP)?;
    // Nothing filled in: it says what to correct and stays open.
    press_button(&mut page, Some(setup), "Open the station")?;
    page.wait_for("the first problem", |page| Ok(page.text(setup)?.contains("Say what is measured or counted.")))?;
    press_button(&mut page, Some(setup), "Cancel")?;
    closed(&mut page, SETUP)?;

    let setup = known(&mut page)?;
    type_into(&mut page, setup, "Other things to record with each reading", "Operator: Ana, Luis")?;
    press_button(&mut page, Some(setup), "Open the station")?;
    let floor = page.find(None, "dialog", Name::Is("Diameter (mm)"))?;
    let reading = page.find(Some(floor), "textbox", Name::Is("Reading"))?;
    page.wait_for("the focus in the reading's field", |page| page.focused(reading))?;
    let operator = page.find(Some(floor), "combobox", Name::Is("Operator"))?;
    // Chosen from its list, which gives the focus back to the reading.
    page.eval("(() => { const list = document.querySelector('#floor-field-0'); list.focus(); list.value = 'Ana'; list.dispatchEvent(new Event('change', { bubbles: true })); })()")?;
    assert_eq!(page.prop(operator, "value")?, "Ana");
    assert!(page.focused(reading)?);
    // Typed, then tapped on the keypad, which leaves the focus where it was.
    enter(&mut page, "25.003")?;
    said(&mut page, "Written: 25.003 mm.")?;
    for key in ["2", "4", "Decimal mark", "9", "9", "8", "8", "Delete the last digit", "Enter"] {
        press_button(&mut page, Some(floor), key)?;
    }
    said(&mut page, "Written: 24.998 mm.")?;
    said(&mut page, "No alarm. Go on.")?;
    said(&mut page, "Reading 3")?;
    assert!(page.focused(reading)?);
    // Not a number: said, and nothing written.
    enter(&mut page, "25.0.1")?;
    said(&mut page, "“25.0.1” is not a number. Nothing was written.")?;

    // Past the top line, not past the specification.
    enter(&mut page, "25.041")?;
    wait_alarm(&mut page, "Reading 3 is unusually high")?;
    assert!(!alarm(&mut page)?.contains("Specification"), "{}", alarm(&mut page)?);
    said(&mut page, "1 alarm waits for an answer.")?;
    // The operator goes on; the alarm stays, and one beyond the specification joins it.
    enter(&mut page, "25.052")?;
    said(&mut page, "2 alarms wait for an answer.")?;
    wait_alarm(&mut page, "1 of 2")?;
    press_button(&mut page, Some(floor), "Write what was found and done")?;
    press_button(&mut page, Some(floor), "Save the answer")?;
    said(&mut page, "Say what was found or what was done.")?;
    press_button(&mut page, Some(floor), "Tool worn or broken")?;
    press_button(&mut page, Some(floor), "Changed the tool")?;
    press_button(&mut page, Some(floor), "Save the answer")?;
    wait_alarm(&mut page, "Out of specification: 25.052 mm")?;
    assert!(alarm(&mut page)?.contains("Reading 4 is unusually high"));
    // In the operator's own words, from the keyboard.
    press_button(&mut page, Some(floor), "Write what was found and done")?;
    let own = page.css_one(Some(floor), "#floor-found")?.ok_or("no field for what was found")?;
    page.fill(own, "Chips under the part")?;
    page.press("Enter")?;
    said(&mut page, "No alarm. Go on.")?;
    page.wait_for("the focus back in the reading's field", |page| page.focused(reading))?;

    // A mistyped reading, undone.
    enter(&mut page, "25.02")?;
    said(&mut page, "Reading 6")?;
    press_button(&mut page, Some(floor), "Undo last reading")?;
    said(&mut page, "Removed: 25.02 mm. Enter it again.")?;
    said(&mut page, "Reading 5")?;
    enter(&mut page, "25.002")?;
    said(&mut page, "Reading 6")?;

    // The tablet restarts: the same screen, with everything on it.
    page.wait_for("autosave", |page| Ok(stored_session(page)?.contains("\"running\":true")))?;
    page.wait_for("the worksheet's autosave", |page| Ok(super::stored(page, "worksheet")?.contains("25.002")))?;
    // It opens on the station, with no welcome page in its way.
    page.goto("/")?;
    let floor = page.find(None, "dialog", Name::Is("Diameter (mm)"))?;
    page.wait_for("the welcome page to give way", |page| Ok(page.css_one(None, "#welcome")?.is_none()))?;
    said(&mut page, "Reading 6")?;
    said(&mut page, "No alarm. Go on.")?;
    enter(&mut page, "24.996")?;
    said(&mut page, "Reading 7")?;

    // The setup opens over it, and Cancel comes back.
    press_button(&mut page, Some(floor), "Setup…")?;
    let setup = page.find(None, "dialog", Name::Is(SETUP))?;
    press_button(&mut page, Some(setup), "Cancel")?;
    closed(&mut page, SETUP)?;
    let floor = page.find(None, "dialog", Name::Is("Diameter (mm)"))?;
    said(&mut page, "Reading 7")?;

    // The chart as an ordinary result, and the readings in the worksheet.
    press_button(&mut page, Some(floor), "Send the chart to Output")?;
    said(&mut page, "The chart is in the Output pane.")?;
    press_button(&mut page, Some(floor), "Exit")?;
    closed(&mut page, "Diameter (mm)")?;
    let entry = finished_entry(&mut page)?;
    let text = page.text(entry)?;
    assert!(text.contains("I-MR") && text.contains("25.03"), "{text}");
    wait_column(&mut page, 1, &["25.003", "24.998", "25.041", "25.052", "25.002", "24.996"])?;
    wait_column(&mut page, 2, &["Ana", "Ana", "Ana", "Ana", "Ana", ""])?;
    wait_column(&mut page, 3, &["", "", "Tool worn or broken", "Chips under the part", "", ""])?;
    wait_column(&mut page, 4, &["", "", "Changed the tool", "", ""])?;
    // Closed on purpose, it stays closed.
    page.wait_for("autosave", |page| Ok(stored_session(page)?.contains("\"running\":false")))?;
    page.reload()?;
    output(&mut page)?;
    page.settle()?;
    assert!(page.query(None, "dialog", Name::Any)?.is_none());
    // Its setup goes on where it was.
    let setup = open_dialog(&mut page, PATH, SETUP)?;
    let on = page.find(Some(setup), "radio", Name::Is("The station's columns, after its 6 readings"))?;
    assert_eq!(page.prop(on, "checked")?, true);
    press_button(&mut page, Some(setup), "Open the station")?;
    said(&mut page, "Reading 7")?;
    page.no_errors()
}

fn estimates(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    let setup = open_dialog(&mut page, PATH, SETUP)?;
    type_into(&mut page, setup, "What is measured or counted", "Force")?;
    let chart = page.find(Some(setup), "combobox", Name::Is("Chart"))?;
    page.select(chart, "xbar-r")?;
    type_into(&mut page, setup, "Readings in each sample", "2")?;
    type_into(&mut page, setup, "Points to wait for", "3")?;
    press_button(&mut page, Some(setup), "Open the station")?;
    let floor = page.find(None, "dialog", Name::Is("Force"))?;
    said(&mut page, "Sample 1: reading 1 of 2")?;
    for text in ["10", "11", "10.5", "11.5", "10"] {
        enter(&mut page, text)?;
        said(&mut page, &format!("Written: {text}."))?;
    }
    said(&mut page, "Sample 3: reading 2 of 2")?;
    said(&mut page, "still being worked out: point 2 of 3")?;
    enter(&mut page, "12")?;
    said(&mut page, "Lines from 3 points, held since then.")?;
    // The last of them was wrong: the lines wait for it again.
    press_button(&mut page, Some(floor), "Undo last reading")?;
    said(&mut page, "still being worked out: point 2 of 3")?;
    enter(&mut page, "11")?;
    said(&mut page, "Lines from 3 points, held since then.")?;
    // R̄ = 1 and x̿ = 10.75, so the top line is 12.63: a sample past it is an alarm.
    enter(&mut page, "13")?;
    enter(&mut page, "13")?;
    wait_alarm(&mut page, "The average of sample 4 is unusually high")?;
    wait_alarm(&mut page, "It comes to 13")?;
    page.no_errors()
}

fn defectives(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    let setup = open_dialog(&mut page, PATH, SETUP)?;
    type_into(&mut page, setup, "What is measured or counted", "Bad caps")?;
    let chart = page.find(Some(setup), "combobox", Name::Is("Chart"))?;
    page.select(chart, "p")?;
    // Counts have no specification, and four tests.
    page.wait_for("the specification to go", |page| {
        Ok(page.query(Some(setup), "textbox", Name::Is("Lower specification limit"))?.is_none())
    })?;
    choose(&mut page, setup, "Known values")?;
    type_into(&mut page, setup, "Share of defective parts, from 0 to 1", "0.02")?;
    press_button(&mut page, Some(setup), "Open the station")?;
    let floor = page.find(None, "dialog", Name::Is("Bad caps"))?;
    for key in ["One more", "One more", "One more", "One fewer", "Enter"] {
        press_button(&mut page, Some(floor), key)?;
    }
    said(&mut page, "Written: 2.")?;
    said(&mut page, "Sample 2")?;
    // None found is an entry too, of a smaller sample this time.
    let inspected = page.find(Some(floor), "textbox", Name::Is("Inspected"))?;
    page.fill(inspected, "50")?;
    press_button(&mut page, Some(floor), "0")?;
    press_button(&mut page, Some(floor), "Enter")?;
    said(&mut page, "Sample 3")?;
    // A finger that presses twice, or an Enter with nothing typed, is not a sample with none.
    press_button(&mut page, Some(floor), "Enter")?;
    page.wait_for("a blank Enter to be told", |page| {
        press_button(page, Some(floor), "Enter")?;
        Ok(text_of(page)?.contains("Nothing was typed. Press 0 and Enter if there were none."))
    })?;
    assert!(text_of(&mut page)?.contains("Sample 3"));
    page.wait_for("the usual number inspected", |page| Ok(page.prop(inspected, "value")? == "100"))?;
    let count = page.find(Some(floor), "textbox", Name::Is("Defective parts"))?;
    page.click(count)?;
    enter(&mut page, "101")?;
    said(&mut page, "101 is more than the number inspected. Nothing was written.")?;
    page.fill(count, "2.5")?;
    page.press("Enter")?;
    said(&mut page, "A count is a whole number, 0 or more. Nothing was written.")?;
    page.fill(count, "8")?;
    page.press("Enter")?;
    wait_alarm(&mut page, "Sample 3 has more defective parts than usual")?;
    press_button(&mut page, Some(floor), "Exit")?;
    closed(&mut page, "Bad caps")?;
    wait_column(&mut page, 1, &["2", "0", "8"])?;
    wait_column(&mut page, 2, &["100", "50", "100"])?;
    page.no_errors()
}

fn zones(site: &Site) -> Result<()> {
    let mut page = open(site, Setup::default().locale("es-ES"))?;
    let setup = open_dialog(&mut page, &["Datos", "Captura en planta"], "Captura en planta")?;
    type_into(&mut page, setup, "Qué se mide o se cuenta", "Espesor")?;
    type_into(&mut page, setup, "Unidad", "mm")?;
    let chart = page.find(Some(setup), "combobox", Name::Is("Gráfica"))?;
    page.select(chart, "pre-control")?;
    type_into(&mut page, setup, "Límite inferior de especificación", "2,4")?;
    type_into(&mut page, setup, "Límite superior de especificación", "2,6")?;
    press_button(&mut page, Some(setup), "Abrir la estación")?;
    let floor = page.find(None, "dialog", Name::Is("Espesor (mm)"))?;
    said(&mut page, "Antes de arrancar: 0 de 5")?;
    // The keypad types the comma of the station's settings; a gauge may send a point.
    for key in ["2", "Signo decimal", "5", "Registrar"] {
        press_button(&mut page, Some(floor), key)?;
    }
    said(&mut page, "Registrado: 2,5 mm.")?;
    said(&mut page, "Antes de arrancar: 1 de 5")?;
    for text in ["2.51", "2,49", "+2.500", "2,52 mm"] {
        enter(&mut page, text)?;
    }
    said(&mut page, "En producción. Mide dos piezas seguidas")?;
    enter(&mut page, "2,57")?;
    said(&mut page, "Mide ahora la segunda pieza del par")?;
    enter(&mut page, "2,58")?;
    wait_alarm(&mut page, "Ajusta el proceso: está alto")?;
    page.wait_for("autosave", |page| Ok(super::stored(page, "worksheet")?.contains("2.58")))?;
    press_button(&mut page, Some(floor), "Salir")?;
    closed(&mut page, "Espesor (mm)")?;
    // The grid's name is in Spanish too.
    let cells = "[...document.querySelectorAll('[data-row][data-col=\"1\"]')].map((cell) => cell.innerText.trim()).filter((text) => /^\\d,/.test(text)).join(' ')";
    page.wait_eq(json!("2,5 2,51 2,49 2,5 2,52 2,57 2,58"), |page| page.eval(cells))?;
    page.no_errors()
}

fn baseline(site: &Site) -> Result<()> {
    let sheet = json!([{ "name": "Bore", "type": "numeric", "values": [25.01, 25.0, 25.02, 24.99, 25.0, 25.01, 24.99, 25.0] }]);
    let mut page = open(site, es().worksheet(sheet))?;
    wait_column(&mut page, 0, &["25,01"])?;
    let setup = open_dialog(&mut page, PATH, SETUP)?;
    type_into(&mut page, setup, "What is measured or counted", "Bore")?;
    choose(&mut page, setup, "Readings already in the worksheet")?;
    choose(&mut page, setup, "A column already there, after its readings")?;
    press_button(&mut page, Some(setup), "Open the station")?;
    let floor = page.find(None, "dialog", Name::Is("Bore"))?;
    said(&mut page, "Lines from 8 points, held since then.")?;
    said(&mut page, "Reading 9")?;
    let undo = page.find(Some(floor), "button", Name::Is("Undo last reading"))?;
    assert_eq!(page.prop(undo, "disabled")?, true, "what was there before is not the station's to undo");

    // The decimal mark slipped: asked about, and what the gauge sends meanwhile waits behind it.
    enter(&mut page, "250,1")?;
    said(&mut page, "Is 250,1 right?")?;
    enter(&mut page, "25,00")?;
    said(&mut page, "Answer first. Waiting behind it: 1.")?;
    said(&mut page, "25 is kept. Say first whether 250,1 is right.")?;
    // The screen does not close over them, whichever way it is asked to.
    press_button(&mut page, Some(floor), "Exit")?;
    said(&mut page, "Before you leave, say whether 250,1 is right: it is not in the worksheet yet.")?;
    for _ in 0..3 {
        page.press("Escape")?;
    }
    press_button(&mut page, Some(floor), "Setup…")?;
    page.settle()?;
    assert!(page.query(None, "dialog", Name::Is(SETUP))?.is_none());
    // Nor does a tablet that restarts lose them: it asks again.
    page.wait_for("autosave", |page| Ok(stored_session(page)?.contains("\"value\":250.1")))?;
    page.reload()?;
    let floor = page.find(None, "dialog", Name::Is("Bore"))?;
    said(&mut page, "Is 250,1 right?")?;
    said(&mut page, "Waiting behind it: 1.")?;
    press_button(&mut page, Some(floor), "It was 25,01")?;
    said(&mut page, "2 readings written.")?;
    said(&mut page, "Reading 11")?;
    // A pasted column goes in as one step, up to a reading nobody would expect; or not at all.
    page.set_clipboard("25,01\n25,02\nBore\n")?;
    page.press("Control+v")?;
    said(&mut page, "“Bore” is not a number. Nothing was written.")?;
    page.set_clipboard("25,00\r\n24,99\r\n99\r\n25,01\r\n")?;
    page.press("Control+v")?;
    said(&mut page, "Is 99 right?")?;
    press_button(&mut page, Some(floor), "No, leave it out")?;
    said(&mut page, "Reading 14")?;
    // Escape leaves too.
    page.press("Escape")?;
    closed(&mut page, "Bore")?;
    wait_column(&mut page, 0, &["25,01", "25", "25,02", "24,99", "25", "25,01", "24,99", "25", "25,01", "25", "25", "24,99", "25,01"])?;
    page.no_errors()
}

/// Nothing wider than the window, and every control big enough for a finger.
fn fits(page: &mut Page) -> Result<()> {
    let wide = page.eval(
        "(() => { const dialog = document.querySelector('dialog[open]'); const body = dialog.querySelector('.dialog__body'); \
         return [document.documentElement.scrollWidth <= 360, dialog.scrollWidth - dialog.clientWidth, body.scrollWidth - body.clientWidth, dialog.getBoundingClientRect().width]; })()",
    )?;
    assert_eq!(wide, json!([true, 0, 0, 360]));
    let small = page.eval(
        "[...document.querySelectorAll('dialog[open] :is(button, input, select)')].filter((control) => { const box = control.getBoundingClientRect(); \
         return box.width && (box.height < 44 || box.width < 44); }).map((control) => control.outerHTML.slice(0, 120))",
    )?;
    assert_eq!(small, json!([]));
    Ok(())
}

fn phone(site: &Site) -> Result<()> {
    let mut page = open(site, Setup { width: 360, height: 640, ..mx() })?;
    let setup = known(&mut page)?;
    let over = page.eval(
        "(() => { const body = document.querySelector('dialog[open] .dialog__body'); return body.scrollWidth - body.clientWidth; })()",
    )?;
    assert_eq!(over, 0);
    press_button(&mut page, Some(setup), "Open the station")?;
    let floor = page.find(None, "dialog", Name::Is("Diameter (mm)"))?;
    enter(&mut page, "25.003")?;
    enter(&mut page, "25.043")?;
    wait_alarm(&mut page, "Reading 2 is unusually high")?;
    fits(&mut page)?;
    press_button(&mut page, Some(floor), "Write what was found and done")?;
    page.find(Some(floor), "button", Name::Is("Changed the tool"))?;
    fits(&mut page)?;
    page.no_errors()
}

fn projects(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    let setup = known(&mut page)?;
    press_button(&mut page, Some(setup), "Open the station")?;
    let floor = page.find(None, "dialog", Name::Is("Diameter (mm)"))?;
    enter(&mut page, "25.003")?;
    said(&mut page, "Reading 2")?;
    press_button(&mut page, Some(floor), "Exit")?;
    closed(&mut page, "Diameter (mm)")?;
    page.menu(&["File", "Download a copy to share"])?;
    let (name, bytes) = page.download()?;
    let mut project: Value = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    assert_eq!((project["version"].clone(), project["plantFloor"]["measure"].clone()), (4.into(), "Diameter".into()), "{name}");

    // Saved with its screen open, it opens with it closed.
    project["plantFloor"]["running"] = true.into();
    let mut other = open(site, mx())?;
    let file = other.file("station.statlab", project.to_string().as_bytes())?;
    other.menu(&["File", "Open project"])?;
    other.choose_files(&[file])?;
    wait_column(&mut other, 1, &["25.003"])?;
    assert!(other.query(None, "dialog", Name::Any)?.is_none());
    let setup = open_dialog(&mut other, PATH, SETUP)?;
    press_button(&mut other, Some(setup), "Open the station")?;
    said(&mut other, "Reading 2")?;
    // The column taken away beneath it: said, and nothing can be written.
    let floor = other.find(None, "dialog", Name::Is("Diameter (mm)"))?;
    press_button(&mut other, Some(floor), "Exit")?;
    closed(&mut other, "Diameter (mm)")?;
    other.no_errors()?;

    project["plantFloor"]["version"] = 2.into();
    let mut newer = open(site, mx())?;
    let file = newer.file("newer.statlab", project.to_string().as_bytes())?;
    newer.menu(&["File", "Open project"])?;
    newer.choose_files(&[file])?;
    newer.wait_for("the notice of the station left out", |page| {
        Ok(page
            .eval("document.body.innerText")?
            .as_str()
            .unwrap_or_default()
            .contains("The plant-floor station in “newer.statlab” could not be read"))
    })?;
    page.no_errors()?;
    newer.no_errors()
}
