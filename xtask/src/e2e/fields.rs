//! Entry fields on a phone: wide enough to read what is typed, tall enough for a finger, and with
//! words large enough that the iPhone does not magnify the page when one takes the focus.

use serde_json::{Value, json};

use super::{Name, Page, Setup, Site, Test, open_dialog, press_button, us};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("fields: a phone's dialogs have room to type in", dialogs),
    ("fields: a phone's workspace tables have room to type in", tables),
    ("fields: a long entry in a cell shows past the cell's edge", cell),
];

/// Commands whose dialogs hold each kind of field: under radio buttons, among them, in tables, alone.
const COMMANDS: &[&[&str]] = &[
    &["Data", "Plant-floor data entry"],
    &["Calc", "Probability distributions"],
    &["Calc", "Random data"],
    &["Graph", "Histogram"],
    &["Stat", "Basic Statistics", "1-sample t"],
    &["Stat", "Regression", "Response optimizer"],
    &["Stat", "DOE", "Factorial design", "Create 2-level factorial design"],
    &["Stat", "DOE", "Mixture design", "Create mixture design"],
    &["Stat", "Control Charts", "Variables charts for subgroups", "Xbar-R chart"],
    &["Stat", "Quality Tools", "Capability analysis", "Normal"],
    &["Stat", "Power and Sample Size", "1-sample t"],
];

/// The open dialog's fields narrower than `wide`, shorter than 44 pixels or in words under 16.
fn cramped(page: &mut Page, wide: u32) -> Result<Value> {
    page.eval(&format!(
        "(() => {{ const fields = [...document.querySelectorAll('.dialog__body :is(input:not([type=checkbox],[type=radio]),select,textarea)')] \
         .filter((el) => el.getClientRects().length); \
         return [fields.length > 0, fields.filter((el) => {{ const box = el.getBoundingClientRect(); \
         return box.width < {wide} || box.height < 43.5 || parseFloat(getComputedStyle(el).fontSize) < 16; }}) \
         .map((el) => `${{el.labels?.[0]?.textContent ?? el.ariaLabel}}: ${{el.offsetWidth}} × ${{el.offsetHeight}}, ${{getComputedStyle(el).fontSize}}`)]; }})()"
    ))
}

fn phone() -> Setup {
    let columns = json!([
        { "name": "Diameter", "type": "numeric", "values": [25.01, 25.02, 24.99, 25.0] },
        { "name": "Machine", "type": "text", "values": ["A", "B", "A", "B"] },
    ]);
    Setup { width: 390, height: 664, ..us().worksheet(columns) }
}

fn dialogs(site: &Site) -> Result<()> {
    let mut page = site.open(phone())?;
    page.touch()?;
    for path in COMMANDS {
        page.menu(path)?;
        page.find(None, "dialog", Name::Any)?;
        assert_eq!(cramped(&mut page, 130)?, json!([true, []]), "{path:?}");
        page.press("Escape")?;
        page.wait_for("the dialog to close", |page| Ok(page.query(None, "dialog", Name::Any)?.is_none()))?;
    }
    page.no_errors()
}

fn tables(site: &Site) -> Result<()> {
    let mut page = site.open(phone())?;
    page.touch()?;
    let create = open_dialog(&mut page, &["Project", "New workspace"], "New workspace")?;
    press_button(&mut page, Some(create), "Create")?;
    page.find(None, "region", Name::Is("Project workspace"))?;
    for path in [["Project", "Define and Plan", "Project charter"], ["Project", "Risk and Control", "Process FMEA"]] {
        page.menu(&path)?;
        page.find(None, "dialog", Name::Any)?;
        // Numbers of a few digits have narrower columns than words.
        assert_eq!(cramped(&mut page, 90)?, json!([true, []]), "{path:?}");
        let words = page.eval(
            "Math.min(...[...document.querySelectorAll('.tooled__table input:not([type=checkbox], .tooled__number)')].map((el) => el.offsetWidth))",
        )?;
        assert!(words.as_f64().is_some_and(|width| width >= 200.0), "{path:?}: {words}");
        page.press("Escape")?;
        page.wait_for("the dialog to close", |page| Ok(page.query(None, "dialog", Name::Any)?.is_none()))?;
    }
    page.no_errors()
}

fn cell(site: &Site) -> Result<()> {
    let mut page = site.open(phone())?;
    page.touch()?;
    let second = super::cell_el(&mut page, 0, 1)?;
    // Two quick taps start the edit; without this the iPhone magnifies the page as well.
    assert_eq!(page.eval("getComputedStyle(document.documentElement).touchAction")?, json!("manipulation"));
    page.double_click(second)?;
    let width = "document.querySelector('.ws__editor')?.offsetWidth ?? 0";
    page.wait_for("the cell's field", |page| Ok(page.eval(width)?.as_f64() > Some(0.0)))?;
    let before = page.eval(width)?.as_f64();
    page.type_text("Tool worn, changed")?;
    page.wait_for("the field to grow", |page| Ok(page.eval(width)?.as_f64() > before.map(|width| width + 40.0)))?;
    page.press("Enter")?;
    super::wait_column(&mut page, 1, &["ATool worn, changed"])?;
    page.no_errors()
}
