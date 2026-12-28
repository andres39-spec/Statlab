//! The Data and Calc menus' editing commands and the super calculator (v1's
//! src/tools/dataMenus.test.ts and src/tools/superCalculator.test.ts).

use serde_json::json;

use super::{El, Name, Page, Site, Test, cell, cell_el, entries, last_entry, mx, wait_column};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("data menus: run the calculator as one undo step, and log it", calculator_undo),
    ("data menus: insert and delete the selected rows and columns", insert_and_delete),
    ("data menus: start a dialog from the selected column", dialog_from_selection),
    ("super calculator: opens with the cursor in its input and works out each line", pad_works_out_lines),
    ("super calculator: reads columns, keeps variables, leaves the worksheet alone", pad_reads_columns),
    ("super calculator: shows what is wrong on Enter, and keeps the line", pad_shows_errors),
    ("super calculator: brings back earlier lines with the arrow keys", pad_history),
    ("super calculator: copies an answer in full", pad_copies),
    ("super calculator: takes focus back when asked again, and still closes", pad_focus_again),
    ("super calculator: closes straight after copying an answer", pad_closes_after_copy),
    ("super calculator: Ctrl+K, Escape, and its lines for next time", pad_remembers),
];

fn start(page: &mut Page) -> Result<()> {
    page.wait_eq("10.2".to_owned(), |page| cell(page, 0, 0))
}

fn worksheet() -> serde_json::Value {
    json!([
        { "name": "Diameter", "type": "numeric", "values": [10.2, 9.8, 10.1] },
        { "name": "Line", "type": "text", "values": ["A", "B", "A"] },
    ])
}

fn open(site: &Site) -> Result<Page> {
    let mut page = site.open(mx().worksheet(worksheet()))?;
    start(&mut page)?;
    Ok(page)
}

fn calculator_undo(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    page.menu(&["Calc", "Calculator"])?;
    let dialog = page.find(None, "dialog", Name::Is("Calculator"))?;
    let formula = page.find(Some(dialog), "textbox", Name::Is("Formula"))?;
    page.click(formula)?;
    page.type_text("'Diameter' - 10")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    page.click(ok)?;
    wait_column(&mut page, 2, &["0.2", "-0.2", "0.1"])?;
    assert!(page.query(None, "dialog", Name::Any)?.is_none());
    assert_eq!(last_entry(&mut page)?, "CalculatorStored 'Diameter' - 10 in C3.");
    page.press("Control+z")?;
    wait_column(&mut page, 2, &["", "", ""])?;
    page.no_errors()
}

fn insert_and_delete(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    let cell = cell_el(&mut page, 1, 0)?;
    page.click(cell)?;
    page.press("Shift+ArrowDown")?;
    page.menu(&["Data", "Insert rows"])?;
    wait_column(&mut page, 0, &["10.2", "*", "*", "9.8", "10.1"])?;
    assert!(last_entry(&mut page)?.contains("Inserted 2 empty rows before row 2."));
    page.menu(&["Data", "Delete rows"])?;
    wait_column(&mut page, 0, &["10.2", "9.8", "10.1"])?;
    let first = cell_el(&mut page, 0, 0)?;
    page.click(first)?;
    page.menu(&["Data", "Delete columns"])?;
    wait_column(&mut page, 0, &["A", "B", "A"])?;
    assert!(last_entry(&mut page)?.contains("Deleted column C1."));
    page.menu(&["Data", "Insert columns"])?;
    wait_column(&mut page, 1, &["A", "B", "A"])?;
    page.no_errors()
}

fn dialog_from_selection(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    let cell = cell_el(&mut page, 0, 1)?;
    page.click(cell)?;
    page.menu(&["Data", "Sort"])?;
    let dialog = page.find(None, "dialog", Name::Is("Sort"))?;
    let by = page.find(Some(dialog), "combobox", Name::Is("Sort by"))?;
    assert_eq!(page.prop(by, "value")?, "1");
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    page.click(ok)?;
    wait_column(&mut page, 1, &["A", "A", "B"])?;
    wait_column(&mut page, 0, &["10.2", "10.1", "9.8"])?;
    page.no_errors()
}

fn open_pad(page: &mut Page) -> Result<(El, El)> {
    page.menu(&["Calc", "Super calculator"])?;
    let pad = page.find(None, "complementary", Name::Is("Super calculator"))?;
    let input = page.find(Some(pad), "textbox", Name::Is("Expression"))?;
    Ok((pad, input))
}

fn answers(page: &mut Page, pad: El) -> Result<Vec<String>> {
    let log = page.find(Some(pad), "log", Name::Is("Calculations"))?;
    let values = page.css(Some(log), "li .calcpad__value")?;
    page.texts(&values)
}

fn wait_answers(page: &mut Page, pad: El, expected: &[&str]) -> Result<()> {
    let expected: Vec<String> = expected.iter().map(|text| (*text).to_owned()).collect();
    page.wait_eq(expected, |page| answers(page, pad))
}

fn pad_works_out_lines(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    let (pad, input) = open_pad(&mut page)?;
    page.wait_for("focus in the input", |page| page.focused(input))?;
    page.type_text("NORMINV(0.975)")?;
    page.wait_for("the answer as it is typed", |page| Ok(page.text(pad)?.contains("= 1.95996398454")))?;
    page.press("Enter")?;
    page.wait_eq(json!(""), |page| page.prop(input, "value"))?;
    wait_answers(&mut page, pad, &["= 1.95996398454"])?;
    page.type_text("ans * 2\n")?;
    wait_answers(&mut page, pad, &["= 1.95996398454", "= 3.91992796908"])?;
    page.no_errors()
}

fn pad_reads_columns(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    let (pad, input) = open_pad(&mut page)?;
    page.type_text("m = MEAN(Diameter)\n")?;
    page.type_text("Diameter - m\n")?;
    wait_answers(&mut page, pad, &["= 10.0333333333", "= 3 values: 0.166666666667, -0.233333333333, 0.0666666666667"])?;
    let variables = page.find(Some(pad), "region", Name::Is("Variables"))?;
    let items = page.all(Some(variables), "listitem", Name::Any)?;
    assert_eq!(page.texts(&items)?, ["ans = 3 values", "m = 10.0333333333"]);
    let insert = page.find(Some(variables), "button", Name::Is("Insert m"))?;
    page.click(insert)?;
    page.wait_eq(json!("m"), |page| page.prop(input, "value"))?;
    assert!(page.focused(input)?);
    // Nothing was written to the worksheet, and nothing was logged.
    assert_eq!(cell(&mut page, 0, 2)?, "");
    assert!(entries(&mut page)?.is_empty());
    page.no_errors()
}

fn pad_shows_errors(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    let (pad, input) = open_pad(&mut page)?;
    page.type_text("mean = 2\n")?;
    let alert = page.find(Some(pad), "alert", Name::Any)?;
    page.wait_eq("mean is the name of a function or keyword. Give the variable another name. (at character 1)".to_owned(), |page| {
        page.text(alert)
    })?;
    assert_eq!(page.prop(input, "value")?, "mean = 2");
    assert_eq!(page.attr(input, "aria-invalid")?.as_deref(), Some("true"));
    page.fill(input, "y + 1")?;
    page.press("Enter")?;
    page.wait_for("the next message", |page| {
        let alert = page.find(Some(pad), "alert", Name::Any)?;
        Ok(page.text(alert)? == "There is no column or variable named “y”. (at character 1)")
    })?;
    assert!(answers(&mut page, pad)?.is_empty());
    page.no_errors()
}

fn pad_history(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    let (pad, input) = open_pad(&mut page)?;
    page.type_text("1 + 1\n")?;
    page.type_text("2 + 2\n")?;
    wait_answers(&mut page, pad, &["= 2", "= 4"])?;
    page.type_text("draft")?;
    page.press("ArrowUp")?;
    page.wait_eq(json!("2 + 2"), |page| page.prop(input, "value"))?;
    page.press("ArrowUp")?;
    page.press("ArrowUp")?;
    page.wait_eq(json!("1 + 1"), |page| page.prop(input, "value"))?;
    page.press("ArrowDown")?;
    page.press("ArrowDown")?;
    page.wait_eq(json!("draft"), |page| page.prop(input, "value"))?;
    page.no_errors()
}

fn pad_copies(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    page.hold_clipboard();
    let (pad, _) = open_pad(&mut page)?;
    page.type_text("1/3\n")?;
    let copy = page.find(Some(pad), "button", Name::Is("Copy the answer to 1/3"))?;
    page.click(copy)?;
    page.wait_eq("0.333333333333333".to_owned(), Page::clipboard)?;
    let status = page.find(Some(pad), "status", Name::Any)?;
    page.wait_eq("Copied".to_owned(), |page| page.text(status))?;
    page.no_errors()
}

fn pad_focus_again(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    let (_, input) = open_pad(&mut page)?;
    for _ in 0..3 {
        let cell = cell_el(&mut page, 1, 0)?;
        page.click(cell)?;
        page.wait_for("focus in the grid", |page| Ok(!page.focused(input)?))?;
        page.press("Control+k")?;
        page.wait_for("focus in the pad", |page| page.focused(input))?;
    }
    page.press("Escape")?;
    page.wait_for("the pad to close", |page| Ok(page.query(None, "complementary", Name::Is("Super calculator"))?.is_none()))?;
    open_pad(&mut page)?;
    page.no_errors()
}

fn pad_closes_after_copy(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    page.hold_clipboard();
    let (pad, _) = open_pad(&mut page)?;
    page.type_text("2+3\n")?;
    let copy = page.find(Some(pad), "button", Name::Is("Copy the answer to 2+3"))?;
    page.click(copy)?;
    let close = page.find(Some(pad), "button", Name::Is("Close the super calculator"))?;
    page.click(close)?;
    page.wait_for("the pad to close", |page| Ok(page.query(None, "complementary", Name::Is("Super calculator"))?.is_none()))?;
    // The note's timer fires after the pad has gone.
    page.eval("new Promise((done) => setTimeout(done, 2200))")?;
    open_pad(&mut page)?;
    page.no_errors()
}

fn pad_remembers(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    let cell = cell_el(&mut page, 1, 0)?;
    page.click(cell)?;
    page.press("Control+k")?;
    let pad = page.find(None, "complementary", Name::Is("Super calculator"))?;
    let input = page.find(Some(pad), "textbox", Name::Is("Expression"))?;
    page.wait_for("focus in the pad", |page| page.focused(input))?;
    page.type_text("k = 7\n")?;
    page.wait_eq(json!({ "type": "numeric", "values": [7], "scalar": true }), |page| {
        page.eval("JSON.parse(localStorage.getItem('statlab.calculator')).variables.k")
    })?;
    page.press("Escape")?;
    page.wait_for("the pad to close", |page| Ok(page.query(None, "complementary", Name::Is("Super calculator"))?.is_none()))?;
    assert_eq!(page.eval("document.activeElement.closest('[role=grid]') !== null")?, true);
    page.reload()?;
    let (pad, _) = open_pad(&mut page)?;
    wait_answers(&mut page, pad, &["= 7"])?;
    let clear = page.find(Some(pad), "button", Name::Is("Clear calculations and variables"))?;
    page.click(clear)?;
    wait_answers(&mut page, pad, &[])?;
    assert_eq!(page.eval("localStorage.getItem('statlab.calculator')")?, serde_json::Value::Null);
    page.no_errors()
}
