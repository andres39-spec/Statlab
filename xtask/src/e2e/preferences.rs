//! File › Preferences and File › Command history (P10): what is kept, what it changes at once and
//! what a dialog then offers, and running the session's steps again or saving them as a recipe.

use serde_json::{Value, json};

use super::{
    El, Name, Page, Setup, Site, Test, column, entries, finished_entry, open_dialog, output, press_button, type_into, us, wait_column,
};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("preferences: changes the language, the numbers, the theme and the text at once, and keeps them", look),
    ("preferences: a dialog offers the level and the tests chosen, and results keep theirs", offers),
    ("preferences: Reset puts back what StatLab starts with", resets),
    ("preferences: Cancel and Escape change nothing and give focus back to the menu", cancels),
    ("preferences: damaged preferences only lose what is damaged", damaged),
    ("preferences: dialogs stop remembering when told to", forgets),
    ("preferences: reports take the paper chosen", paper),
    ("preferences: the grid answers clicks and keys with larger text", larger_grid),
    ("preferences: this dialog and the command history fit a phone 360 pixels wide", phone),
];

const KEY: &str = "statlab.preferences";

fn sheet() -> Value {
    json!([
        { "name": "Weight", "type": "numeric", "values": [5.1, 5.2, 4.9, 5.15, 5.3, 5.0, 5.2, 4.8] },
        { "name": "Line", "type": "text", "values": ["A", "B", "A", "B", "A", "B", "A", "B"] },
    ])
}

fn start(site: &Site) -> Result<Page> {
    let mut page = site.open(us().worksheet(sheet()))?;
    page.find(None, "grid", Name::Is("Worksheet"))?;
    wait_column(&mut page, 0, &["5.1"])?;
    Ok(page)
}

fn open(page: &mut Page) -> Result<El> {
    open_dialog(page, &["File", "Preferences"], "Preferences")
}

fn choose(page: &mut Page, dialog: El, name: &str, option: &str) -> Result<()> {
    let list = page.find(Some(dialog), "combobox", Name::Is(name))?;
    page.select(list, option)
}

fn kept(page: &mut Page) -> Result<Value> {
    let text = page.eval(&format!("localStorage.getItem('{KEY}')"))?;
    Ok(text.as_str().map_or(Value::Null, |text| serde_json::from_str(text).unwrap_or(Value::Null)))
}

fn background(page: &mut Page) -> Result<String> {
    Ok(page.eval("getComputedStyle(document.body).backgroundColor")?.as_str().unwrap_or_default().to_owned())
}

fn look(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    let light = background(&mut page)?;
    let dialog = open(&mut page)?;
    choose(&mut page, dialog, "Language", "es")?;
    choose(&mut page, dialog, "Theme", "dark")?;
    choose(&mut page, dialog, "Text size", "130")?;
    choose(&mut page, dialog, "Decimal separator", ",")?;
    type_into(&mut page, dialog, "Your name", "Ana")?;
    press_button(&mut page, Some(dialog), "Save")?;
    page.find(None, "grid", Name::Is("Hoja de trabajo"))?;
    page.wait_eq(json!("es"), |page| page.eval("document.documentElement.lang"))?;
    page.wait_eq(json!("rgb(17, 19, 23)"), |page| Ok(json!(background(page)?)))?;
    assert_ne!(light, background(&mut page)?);
    page.wait_eq(json!("5,1"), |page| page.eval("document.querySelector('[data-row=\"0\"][data-col=\"0\"]').textContent"))?;
    assert_eq!(kept(&mut page)?, json!({ "theme": "dark", "textSize": 130, "decimal": "," }));
    assert_eq!(page.eval("localStorage.getItem('statlab.author')")?, "Ana");
    page.reload()?;
    page.find(None, "grid", Name::Is("Hoja de trabajo"))?;
    assert_eq!(background(&mut page)?, "rgb(17, 19, 23)");
    assert_eq!(page.eval("getComputedStyle(document.documentElement).zoom")?, "1.3");
    page.no_errors()
}

fn level(page: &mut Page, dialog: El) -> Result<String> {
    let field = page.find(Some(dialog), "textbox", Name::Is("Confidence level (%)"))?;
    Ok(page.prop(field, "value")?.as_str().unwrap_or_default().to_owned())
}

fn offers(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    let dialog = open(&mut page)?;
    choose(&mut page, dialog, "Confidence level", "99")?;
    let two = page.find(Some(dialog), "checkbox", Name::Starts("Test 2:"))?;
    page.click(two)?;
    press_button(&mut page, Some(dialog), "Save")?;
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "1-sample t"], "1-sample t")?;
    assert_eq!(level(&mut page, dialog)?, "99");
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    assert!(page.text(entry)?.contains("99%"));
    let dialog = open_dialog(&mut page, &["Stat", "Control Charts", "Variables charts for individuals", "I-MR chart"], "I-MR chart")?;
    for (test, on) in [("Test 1:", true), ("Test 2:", true), ("Test 3:", false)] {
        let test = page.find(Some(dialog), "checkbox", Name::Starts(test))?;
        assert_eq!(page.prop(test, "checked")?, on);
    }
    press_button(&mut page, Some(dialog), "Cancel")?;
    // Back to 95%: the result keeps its 99%, and editing it opens at 99.
    let dialog = open(&mut page)?;
    choose(&mut page, dialog, "Confidence level", "95")?;
    press_button(&mut page, Some(dialog), "Save")?;
    press_button(&mut page, Some(entry), "Edit settings…")?;
    let dialog = page.find(None, "dialog", Name::Is("1-sample t"))?;
    assert_eq!(level(&mut page, dialog)?, "99");
    page.no_errors()
}

fn resets(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    let dialog = open(&mut page)?;
    choose(&mut page, dialog, "Theme", "dark")?;
    choose(&mut page, dialog, "Confidence level", "90")?;
    press_button(&mut page, Some(dialog), "Save")?;
    assert_eq!(kept(&mut page)?, json!({ "theme": "dark", "level": 90.0 }));
    let dialog = open(&mut page)?;
    press_button(&mut page, Some(dialog), "Reset")?;
    let theme = page.find(Some(dialog), "combobox", Name::Is("Theme"))?;
    page.wait_eq(vec!["As your system".to_owned()], |page| page.selected(theme))?;
    press_button(&mut page, Some(dialog), "Save")?;
    assert_eq!(kept(&mut page)?, Value::Null);
    page.no_errors()
}

fn cancels(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    let before = background(&mut page)?;
    for escape in [false, true] {
        let dialog = open(&mut page)?;
        choose(&mut page, dialog, "Theme", "dark")?;
        if escape {
            page.press("Escape")?
        } else {
            press_button(&mut page, Some(dialog), "Cancel")?
        }
        page.wait_eq(json!("File"), |page| page.eval("document.activeElement.textContent.trim()"))?;
        assert_eq!(background(&mut page)?, before);
        assert_eq!(kept(&mut page)?, Value::Null);
    }
    page.no_errors()
}

fn damaged(site: &Site) -> Result<()> {
    for text in ["{", "[1]", r#"{"theme":"dark","level":"many","tests":[1,99,"x"],"textSize":-3}"#] {
        let mut page = site.open(us().worksheet(sheet()).store(KEY, text))?;
        page.find(None, "grid", Name::Is("Worksheet"))?;
        let dialog = open(&mut page)?;
        let theme = page.find(Some(dialog), "combobox", Name::Is("Theme"))?;
        let expected = if text.contains("dark") { "Dark" } else { "As your system" };
        assert_eq!(page.selected(theme)?, [expected]);
        let size = page.find(Some(dialog), "combobox", Name::Is("Text size"))?;
        assert_eq!(page.selected(size)?, ["100%"]);
        page.no_errors()?;
    }
    Ok(())
}

fn forgets(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    let dialog = open(&mut page)?;
    let remember = page.find(Some(dialog), "checkbox", Name::Starts("Remember each dialog"))?;
    page.click(remember)?;
    press_button(&mut page, Some(dialog), "Save")?;
    let path = &["Stat", "Basic Statistics", "1-sample t"];
    let dialog = open_dialog(&mut page, path, "1-sample t")?;
    type_into(&mut page, dialog, "Confidence level (%)", "80")?;
    press_button(&mut page, Some(dialog), "OK")?;
    finished_entry(&mut page)?;
    let dialog = open_dialog(&mut page, path, "1-sample t")?;
    assert_eq!(level(&mut page, dialog)?, "95");
    page.no_errors()
}

fn paper(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    let dialog = open(&mut page)?;
    choose(&mut page, dialog, "Paper size", "a4")?;
    press_button(&mut page, Some(dialog), "Save")?;
    let dialog = open_dialog(&mut page, &["File", "Report"], "Report")?;
    let size = page.find(Some(dialog), "combobox", Name::Is("Paper size (PDF and printing)"))?;
    assert_eq!(page.selected(size)?, ["Automatic (A4)"]);
    page.no_errors()
}

/// Clicks, drags and typing land on the cells under them at every text size.
fn larger_grid(site: &Site) -> Result<()> {
    let mut page = site.open(us().worksheet(sheet()).store(KEY, r#"{"textSize":130}"#))?;
    page.find(None, "grid", Name::Is("Worksheet"))?;
    wait_column(&mut page, 0, &["5.1"])?;
    let cell = super::cell_el(&mut page, 4, 1)?;
    page.click(cell)?;
    page.type_text("Z\n")?;
    page.wait_eq(vec!["Z".to_owned()], |page| Ok(vec![column(page, 1, 5)?.remove(4)]))?;
    let (from, to) = (super::cell_el(&mut page, 1, 0)?, super::cell_el(&mut page, 3, 1)?);
    page.drag(from, to)?;
    page.wait_eq(json!(6), |page| page.eval("document.querySelectorAll('[role=gridcell][aria-selected=true]').length"))?;
    // The menus open under their names, and nothing runs off the page.
    page.menu(&["Stat", "Control Charts"])?;
    assert_eq!(page.eval("document.documentElement.scrollWidth <= window.innerWidth")?, true);
    page.press("Escape")?;
    page.press("Escape")?;
    _ = (entries(&mut page)?, output(&mut page)?);
    page.no_errors()
}

fn phone(site: &Site) -> Result<()> {
    let mut page = site.open(Setup { width: 360, height: 640, ..us().worksheet(sheet()) })?;
    page.find(None, "grid", Name::Is("Worksheet"))?;
    for (item, title) in [("Preferences", "Preferences"), ("Command history", "Command history")] {
        let dialog = open_dialog(&mut page, &["File", item], title)?;
        let wide = page.eval(
            "(() => { const dialog = document.querySelector('dialog[open]'); const box = dialog.getBoundingClientRect();
             const out = [...dialog.querySelectorAll('button, select, input, p, li')].filter((el) => el.getBoundingClientRect().right > box.right + 0.5);
             return [document.documentElement.scrollWidth <= 360, dialog.scrollWidth - dialog.clientWidth, out.length]; })()",
        )?;
        assert_eq!(wide, json!([true, 0, 0]), "{title}");
        press_button(&mut page, Some(dialog), "Cancel")?;
    }
    page.no_errors()
}
