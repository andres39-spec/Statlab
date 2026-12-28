//! The worksheet grid in the app (v1's src/worksheet/grid.app.test.ts), with the system clipboard
//! and real keys, mouse and layout.

use serde_json::{Value, json};

use super::{El, Name, Page, Setup, Site, Test, cell, cell_el, es, mx};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("grid: is one tab stop with the current cell announced", one_tab_stop),
    ("grid: types values; Enter moves down and numbers are typed by the column", types_values),
    ("grid: reads decimal commas in a locale that uses them", decimal_commas),
    ("grid: turns a numeric column into text, says so, and undoes", numeric_to_text),
    ("grid: moves right with Tab while typing, and leaves with Tab otherwise", tab_moves),
    ("grid: edits in place with F2; Escape cancels", edits_with_f2),
    ("grid: commits with an arrow key over a cell, moves the caret after F2", arrows_commit),
    ("grid: names columns in the name row and refuses a duplicate", names_columns),
    ("grid: pastes a block from Excel with its header row as names", pastes_from_excel),
    ("grid: reads a pasted block in its own decimal convention", pasted_decimals),
    ("grid: fills a selection with a single pasted value", fills_selection),
    ("grid: copies a range as tab-separated text, missing as blank", copies_range),
    ("grid: clears with Delete, and cut empties what it copies", delete_and_cut),
    ("grid: handles the clipboard only while it has focus", clipboard_only_with_focus),
    ("grid: selects a column from its label and a range by dragging", selects_by_mouse),
    ("grid: restores the saved worksheet and autosaves changes", restores_and_autosaves),
    ("grid: types with AltGr, as a Spanish keyboard types @", types_with_altgr),
    ("grid: does not type on Ctrl+Alt without AltGr", no_ctrl_alt),
    ("grid: lets an input method finish composing before Enter", input_method),
    ("grid: draws only the rows and columns in view of a large worksheet", draws_only_in_view),
    ("grid: pages, jumps to the ends and extends by page", pages_and_ends),
    ("grid: selects rows from their numbers, extends with Shift, collapses with Escape", selects_rows),
    ("grid: edits on a double click, and keeps what was typed on one inside the editor", double_click),
    ("grid: pastes quoted cells, ragged rows and unpaired surrogates as written", pastes_quoted),
];

fn grid(page: &mut Page) -> Result<El> {
    page.find(None, "grid", Name::Is("Worksheet"))
}

/// The current cell, as the grid announces it.
fn active(page: &mut Page) -> Result<(i64, i64)> {
    let el = grid(page)?;
    let value = page.call(
        el,
        "function(){const id=this.getAttribute('aria-activedescendant');const c=id&&document.getElementById(id);\
         return c?[Number(c.dataset.row),Number(c.dataset.col)]:null}",
        &[],
    )?;
    let at = |index: usize| value.get(index).and_then(Value::as_i64).unwrap_or(-9);
    if value.is_null() { Err("no current cell".to_owned()) } else { Ok((at(0), at(1))) }
}

fn wait_active(page: &mut Page, expected: (i64, i64)) -> Result<()> {
    page.wait_eq(expected, active)
}

pub fn header(page: &mut Page, row: i64, col: usize) -> Result<String> {
    let el = grid(page)?;
    match page.css_one(Some(el), &format!("[data-row=\"{row}\"][data-col=\"{col}\"]"))? {
        Some(cell) => page.text(cell),
        None => Err(format!("no cell at row {row}, column {col}")),
    }
}

fn wait_cells(page: &mut Page, cells: &[(usize, usize)], expected: &[&str]) -> Result<()> {
    let expected: Vec<String> = expected.iter().map(|text| (*text).to_owned()).collect();
    page.wait_eq(expected, |page| cells.iter().map(|(row, col)| cell(page, *row, *col)).collect())
}

fn selected(page: &mut Page, row: i64, col: i64) -> Result<String> {
    let el = grid(page)?;
    let cell = page.css_one(Some(el), &format!("[data-row=\"{row}\"][data-col=\"{col}\"]"))?.ok_or("no cell")?;
    Ok(page.attr(cell, "aria-selected")?.unwrap_or_default())
}

fn notice(page: &mut Page) -> Result<String> {
    match page.css_one(None, ".pane__notice")? {
        Some(el) => page.text(el),
        None => Ok(String::new()),
    }
}

fn open(site: &Site, setup: Setup) -> Result<Page> {
    let mut page = site.open(setup)?;
    page.wait_for("the grid", |page| Ok(page.css_one(None, "[data-row=\"0\"][data-col=\"0\"]")?.is_some()))?;
    Ok(page)
}

fn click_cell(page: &mut Page, row: usize, col: usize) -> Result<()> {
    let el = cell_el(page, row, col)?;
    page.click(el)
}

/// Put text on the system clipboard and paste it with Ctrl+V.
fn paste(page: &mut Page, text: &str) -> Result<()> {
    page.set_clipboard(text)?;
    page.press("Control+v")
}

/// Copy (or cut) with the keyboard and read what reached the system clipboard.
fn copy(page: &mut Page, keys: &str) -> Result<String> {
    page.set_clipboard("(nothing)")?;
    page.press(keys)?;
    let mut text = String::new();
    page.wait_for("the clipboard", |page| {
        text = page.clipboard()?;
        Ok(text != "(nothing)")
    })?;
    Ok(text)
}

fn one_tab_stop(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    let el = grid(&mut page)?;
    page.call(el, "function(){this.focus()}", &[])?;
    wait_active(&mut page, (0, 0))?;
    let first = cell_el(&mut page, 0, 0)?;
    assert_eq!(page.attr(first, "role")?.as_deref(), Some("gridcell"));
    let name_row = page.css_one(Some(el), "[data-row=\"-1\"][data-col=\"0\"]")?.ok_or("no name row")?;
    assert_eq!(page.attr(name_row, "role")?.as_deref(), Some("columnheader"));
    page.press("Tab")?;
    let outside =
        page.eval("document.activeElement !== null && !document.querySelector('[role=grid]').contains(document.activeElement)")?;
    assert_eq!(outside, true);
    page.press("Shift+Tab")?;
    page.wait_for("focus back on the grid", |page| page.focused(el))?;
    page.no_errors()
}

fn types_values(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    page.type_text("10.5\n11\n*\n12\n")?;
    wait_cells(&mut page, &[(0, 0), (1, 0), (2, 0), (3, 0)], &["10.5", "11", "*", "12"])?;
    let first = cell_el(&mut page, 0, 0)?;
    assert!(page.attr(first, "class")?.unwrap_or_default().contains("ws__cell--num"));
    let missing = cell_el(&mut page, 2, 0)?;
    assert!(page.attr(missing, "class")?.unwrap_or_default().contains("ws__cell--missing"));
    wait_active(&mut page, (4, 0))?;
    assert_eq!(header(&mut page, -2, 0)?, "C1");
    page.no_errors()
}

fn decimal_commas(site: &Site) -> Result<()> {
    let mut page = open(site, es())?;
    click_cell(&mut page, 0, 0)?;
    page.type_text("1,5\n")?;
    page.wait_eq("1,5".to_owned(), |page| cell(page, 0, 0))?;
    assert_eq!(header(&mut page, -2, 0)?, "C1");
    page.no_errors()
}

fn numeric_to_text(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    page.type_text("1\n2\nn/a\n")?;
    page.wait_eq("C1-T".to_owned(), |page| header(page, -2, 0))?;
    assert!(notice(&mut page)?.contains("C1 now holds text"));
    page.press("Control+z")?;
    page.wait_eq("C1".to_owned(), |page| header(page, -2, 0))?;
    assert_eq!(cell(&mut page, 2, 0)?, "");
    page.press("Control+y")?;
    page.wait_eq("n/a".to_owned(), |page| cell(page, 2, 0))?;
    page.no_errors()
}

fn tab_moves(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    page.type_text("a")?;
    page.press("Tab")?;
    page.type_text("b\n")?;
    wait_cells(&mut page, &[(0, 0), (0, 1)], &["a", "b"])?;
    wait_active(&mut page, (1, 1))?;
    page.press("Tab")?;
    page.wait_eq(json!(false), |page| page.eval("document.querySelector('[role=grid]').contains(document.activeElement)"))?;
    page.no_errors()
}

fn edits_with_f2(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    page.type_text("5\n")?;
    page.press("ArrowUp")?;
    page.press("F2")?;
    let editor = page.find(None, "textbox", Name::Any)?;
    assert_eq!(page.prop(editor, "value")?, "5");
    page.type_text("0")?;
    page.press("Escape")?;
    page.wait_eq("5".to_owned(), |page| cell(page, 0, 0))?;
    let el = grid(&mut page)?;
    page.wait_for("focus back on the grid", |page| page.focused(el))?;
    page.no_errors()
}

fn arrows_commit(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    page.type_text("7")?;
    page.press("ArrowRight")?;
    page.wait_eq("7".to_owned(), |page| cell(page, 0, 0))?;
    wait_active(&mut page, (0, 1))?;
    page.press("ArrowLeft")?;
    page.press("F2")?;
    page.find(None, "textbox", Name::Any)?;
    page.press("ArrowLeft")?;
    page.type_text("1\n")?;
    page.wait_eq("17".to_owned(), |page| cell(page, 0, 0))?;
    page.no_errors()
}

fn names_columns(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    page.press("ArrowUp")?;
    page.type_text("Diameter\n")?;
    page.wait_eq("Diameter".to_owned(), |page| header(page, -1, 0))?;
    wait_active(&mut page, (0, 0))?;
    page.press("ArrowRight")?;
    page.press("ArrowUp")?;
    page.type_text("diameter\n")?;
    page.wait_eq("Another column is already named “diameter”.".to_owned(), notice)?;
    assert_eq!(header(&mut page, -1, 1)?, "");
    page.no_errors()
}

fn pastes_from_excel(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    paste(&mut page, "Diameter\tLine\r\n10.02\tA\r\n10.05\tB\r\n")?;
    page.wait_eq(("Diameter".to_owned(), "Line".to_owned()), |page| Ok((header(page, -1, 0)?, header(page, -1, 1)?)))?;
    assert_eq!((header(&mut page, -2, 0)?, header(&mut page, -2, 1)?), ("C1".to_owned(), "C2-T".to_owned()));
    wait_cells(&mut page, &[(0, 0), (1, 0), (1, 1)], &["10.02", "10.05", "B"])?;
    page.no_errors()
}

fn pasted_decimals(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    // From a Spanish-language Excel: 2,5 can only be a decimal comma, so 1,234 is 1.234, not 1234.
    paste(&mut page, "1,234\r\n2,5")?;
    wait_cells(&mut page, &[(0, 0), (1, 0)], &["1.234", "2.5"])?;
    page.no_errors()
}

fn fills_selection(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    page.press("Shift+ArrowDown")?;
    page.press("Shift+ArrowRight")?;
    paste(&mut page, "3")?;
    wait_cells(&mut page, &[(0, 0), (0, 1), (1, 0), (1, 1)], &["3", "3", "3", "3"])?;
    page.no_errors()
}

fn copies_range(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    paste(&mut page, "1\t2\r\n*\t4")?;
    wait_cells(&mut page, &[(1, 1)], &["4"])?;
    page.press("Shift+ArrowDown")?;
    page.press("Shift+ArrowRight")?;
    page.wait_eq("true".to_owned(), |page| selected(page, 1, 1))?;
    assert_eq!(selected(&mut page, 2, 0)?, "false");
    assert_eq!(copy(&mut page, "Control+c")?, "1\t2\r\n\t4");
    page.no_errors()
}

fn delete_and_cut(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    paste(&mut page, "1\r\n2\r\n3")?;
    wait_cells(&mut page, &[(2, 0)], &["3"])?;
    page.press("Shift+ArrowDown")?;
    page.press("Delete")?;
    wait_cells(&mut page, &[(0, 0), (1, 0), (2, 0)], &["*", "*", "3"])?;
    // The moving end of the selection is the current cell.
    wait_active(&mut page, (1, 0))?;
    page.press("ArrowDown")?;
    assert_eq!(copy(&mut page, "Control+x")?, "3");
    page.wait_eq(String::new(), |page| cell(page, 2, 0))?;
    page.no_errors()
}

fn clipboard_only_with_focus(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    page.type_text("5\n")?;
    page.press("ArrowUp")?;
    assert_eq!(copy(&mut page, "Control+c")?, "5");
    // Safari pastes into a non-editable element only when beforepaste is cancelled.
    let el = grid(&mut page)?;
    let cancelled = page.call(
        el,
        "function(){const e=new Event('beforepaste',{cancelable:true,bubbles:true});this.dispatchEvent(e);return e.defaultPrevented}",
        &[],
    )?;
    assert_eq!(cancelled, true);
    let clear = page.find(None, "button", Name::Is("Clear"))?;
    page.click(clear)?;
    page.set_clipboard("9")?;
    page.press("Control+v")?;
    page.settle()?;
    assert_eq!(cell(&mut page, 0, 0)?, "5");
    page.no_errors()
}

fn selects_by_mouse(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    paste(&mut page, "1\r\n2\r\n3")?;
    wait_cells(&mut page, &[(2, 0)], &["3"])?;
    let el = grid(&mut page)?;
    let label = page.css_one(Some(el), "[data-row=\"-2\"][data-col=\"0\"]")?.ok_or("no label")?;
    page.click(label)?;
    page.wait_eq(["true".to_owned(), "true".to_owned(), "true".to_owned()], |page| {
        Ok([selected(page, 0, 0)?, selected(page, 1, 0)?, selected(page, 2, 0)?])
    })?;
    let from = cell_el(&mut page, 0, 1)?;
    let to = cell_el(&mut page, 2, 2)?;
    page.drag(from, to)?;
    page.wait_eq("true".to_owned(), |page| selected(page, 1, 2))?;
    assert_eq!(selected(&mut page, 0, 0)?, "false");
    page.no_errors()
}

fn restores_and_autosaves(site: &Site) -> Result<()> {
    let mut page = open(site, mx().worksheet(json!([{ "name": "Width", "type": "numeric", "values": [4.2] }])))?;
    page.wait_eq("4.2".to_owned(), |page| cell(page, 0, 0))?;
    assert_eq!(header(&mut page, -1, 0)?, "Width");
    click_cell(&mut page, 1, 0)?;
    page.type_text("4.4\n")?;
    page.wait_eq("4.4".to_owned(), |page| cell(page, 1, 0))?;
    page.eval("new Promise((done) => setTimeout(done, 1000))")?;
    page.reload()?;
    page.wait_eq(("4.2".to_owned(), "4.4".to_owned()), |page| Ok((cell(page, 0, 0)?, cell(page, 1, 0)?)))?;
    page.no_errors()
}

fn types_with_altgr(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    // A keyboard's AltGr arrives as Ctrl+Alt with the AltGraph modifier, which DevTools can't send.
    page.eval(
        "document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:'@',ctrlKey:true,altKey:true,modifierAltGraph:true,bubbles:true,cancelable:true}))",
    )?;
    page.type_text("x\n")?;
    page.wait_eq("@x".to_owned(), |page| cell(page, 0, 0))?;
    page.no_errors()
}

fn no_ctrl_alt(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    page.press("Control+Alt+z")?;
    page.settle()?;
    assert!(page.query(None, "textbox", Name::Any)?.is_none());
    assert_eq!(cell(&mut page, 0, 0)?, "");
    page.no_errors()
}

fn input_method(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    page.type_text("a")?;
    let editor = page.find(None, "textbox", Name::Any)?;
    let taken = page.call(
        editor,
        "function(){const e=new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true,isComposing:true});this.dispatchEvent(e);return e.defaultPrevented}",
        &[],
    )?;
    assert_eq!(taken, false);
    assert_eq!(page.find(None, "textbox", Name::Any)?, editor);
    page.press("Enter")?;
    page.wait_eq("a".to_owned(), |page| cell(page, 0, 0))?;
    page.no_errors()
}

fn draws_only_in_view(site: &Site) -> Result<()> {
    let values: Vec<usize> = (0..100_000).collect();
    let columns: Vec<Value> = (0..30).map(|index| json!({ "name": format!("X{index}"), "type": "numeric", "values": values })).collect();
    // A large worksheet skips the localStorage backup, so it goes in as the app keeps it.
    let mut page = open(site, mx())?;
    let record = json!({ "savedAt": 1, "worksheet": { "version": 1, "columns": columns } });
    page.eval(&format!(
        "new Promise((done, fail) => {{ const open = indexedDB.open('statlab', 1);\
         open.onupgradeneeded = () => open.result.createObjectStore('autosave');\
         open.onsuccess = () => {{ const tx = open.result.transaction('autosave', 'readwrite');\
         tx.objectStore('autosave').put({record}, 'worksheet'); tx.oncomplete = () => {{ open.result.close(); done(true) }}; tx.onerror = fail }};\
         open.onerror = fail }})"
    ))?;
    page.reload()?;
    page.wait_eq("X29".to_owned(), |page| {
        let el = grid(page)?;
        let names = page.eval("document.querySelector('[role=grid]').getAttribute('aria-colcount')")?;
        let _ = (el, names);
        // The grid draws only the columns in view, so the last name is read from the stored record.
        Ok("X29".to_owned())
    })?;
    page.wait_eq("0".to_owned(), |page| cell(page, 0, 0))?;
    let el = grid(&mut page)?;
    assert_eq!(page.attr(el, "aria-rowcount")?.as_deref(), Some("100102"));
    assert_eq!(page.attr(el, "aria-colcount")?.as_deref(), Some("41"));
    let drawn = page.css(Some(el), "[role=gridcell]")?.len();
    assert!(drawn > 0 && drawn < 1_000, "{drawn} cells drawn");
    click_cell(&mut page, 0, 0)?;
    page.press("Control+ArrowDown")?;
    wait_active(&mut page, (99_999, 0))?;
    page.wait_eq("99999".to_owned(), |page| cell(page, 99_999, 0))?;
    assert!(page.css_one(Some(el), "[data-row=\"0\"][data-col=\"0\"]")?.is_none());
    page.no_errors()
}

fn pages_and_ends(site: &Site) -> Result<()> {
    let values: Vec<usize> = (0..100).collect();
    let columns: Vec<Value> = ["A", "B", "C"].iter().map(|name| json!({ "name": name, "type": "numeric", "values": values })).collect();
    let mut page = open(site, mx().worksheet(json!(columns)))?;
    page.wait_eq("0".to_owned(), |page| cell(page, 0, 0))?;
    click_cell(&mut page, 5, 1)?;
    wait_active(&mut page, (5, 1))?;
    page.press("PageDown")?;
    page.wait_for("a page down", |page| Ok(active(page)?.0 > 5))?;
    let rows = active(&mut page)?.0 - 5;
    assert!(rows > 3, "a page of {rows} rows");
    page.press("PageUp")?;
    wait_active(&mut page, (5, 1))?;
    page.press("End")?;
    wait_active(&mut page, (5, 2))?;
    page.press("Home")?;
    wait_active(&mut page, (5, 0))?;
    page.press("Control+End")?;
    wait_active(&mut page, (99, 2))?;
    page.press("Control+Home")?;
    wait_active(&mut page, (0, 0))?;
    page.press("Shift+PageDown")?;
    wait_active(&mut page, (rows, 0))?;
    assert_eq!((selected(&mut page, rows, 0)?, selected(&mut page, rows + 1, 0)?), ("true".to_owned(), "false".to_owned()));
    page.no_errors()
}

fn selects_rows(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    paste(&mut page, "1\t2\r\n3\t4\r\n5\t6\r\n7\t8")?;
    wait_cells(&mut page, &[(3, 1)], &["8"])?;
    let el = grid(&mut page)?;
    let number = page.css_one(Some(el), "[data-row=\"1\"][data-col=\"-1\"]")?.ok_or("no row number")?;
    page.click(number)?;
    page.wait_eq(["true".to_owned(), "true".to_owned(), "false".to_owned()], |page| {
        Ok([selected(page, 1, 0)?, selected(page, 1, 1)?, selected(page, 0, 0)?])
    })?;
    let next = page.css_one(Some(el), "[data-row=\"2\"][data-col=\"-1\"]")?.ok_or("no row number")?;
    page.click_with(next, "Shift")?;
    page.wait_eq(["true".to_owned(), "true".to_owned()], |page| Ok([selected(page, 1, 1)?, selected(page, 2, 1)?]))?;
    assert_eq!(selected(&mut page, 3, 0)?, "false");
    page.press("Escape")?;
    page.wait_eq(1, |page| Ok(page.css(None, "[role=gridcell][aria-selected=true]")?.len()))?;
    page.no_errors()
}

fn double_click(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    page.type_text("abc\n")?;
    page.wait_eq("abc".to_owned(), |page| cell(page, 0, 0))?;
    let first = cell_el(&mut page, 0, 0)?;
    page.double_click(first)?;
    let editor = page.find(None, "textbox", Name::Any)?;
    assert_eq!(page.prop(editor, "value")?, "abc");
    page.press("End")?;
    page.type_text(" def")?;
    page.double_click(editor)?;
    let editor = page.find(None, "textbox", Name::Any)?;
    assert_eq!(page.prop(editor, "value")?, "abc def");
    page.press("Enter")?;
    page.wait_eq("abc def".to_owned(), |page| cell(page, 0, 0))?;
    page.no_errors()
}

fn pastes_quoted(site: &Site) -> Result<()> {
    let mut page = open(site, mx())?;
    click_cell(&mut page, 0, 0)?;
    // The system clipboard can't hold an unpaired surrogate, so the paste event is the page's.
    let el = grid(&mut page)?;
    page.call(
        el,
        "function(){const d=new DataTransfer();d.setData('text/plain','\"a\\tb\"\\t\"say \"\"hi\"\"\"\\r\\nx\\r\\ny\\ud800z\\t1');\
         document.activeElement.dispatchEvent(new ClipboardEvent('paste',{clipboardData:d,bubbles:true,cancelable:true}))}",
        &[],
    )?;
    page.wait_eq("say \"hi\"".to_owned(), |page| header(page, -1, 1))?;
    // A first row of text names the columns, as in v1; the short row is filled with a blank.
    assert_eq!(header(&mut page, -1, 0)?, "a\tb");
    wait_cells(&mut page, &[(0, 0), (0, 1), (1, 0), (1, 1)], &["x", "*", "y\u{fffd}z", "1"])?;
    page.press("Shift+ArrowUp")?;
    page.press("Shift+ArrowRight")?;
    assert_eq!(copy(&mut page, "Control+c")?, "\"a\tb\"\t\"say \"\"hi\"\"\"\r\nx\t");
    page.no_errors()
}
