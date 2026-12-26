//! Graph › Graph builder in the app (P10), on the Learn article's coating thickness: columns put in
//! roles by the keyboard, the mouse and a finger, the live picture and its table, what does not fit,
//! undo, the filter, and the picture kept in the output or opened in its own command.

use serde_json::{Value, json};

use super::{
    El, Name, Page, Setup, Site, Test, assert_matches, cell, entries, finished_entry, last_call, open_dialog, press_button, rows, us,
};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("graph builder: a picture built and kept with the keyboard alone", keyboard),
    ("graph builder: columns dragged with the mouse, a drag let go with Escape", mouse),
    ("graph builder: columns dragged with a finger by the grip", finger),
    ("graph builder: lists, clear buttons, the gallery's reasons and undo", lists),
    ("graph builder: the filter by values and by a range", filters),
    ("graph builder: open in the dedicated command", opens_in),
    ("graph builder: the selected columns start in their roles", starts_with_selection),
    ("graph builder: in Spanish", spanish),
    ("graph builder: a phone's width, with targets a finger can hit", phone),
    ("graph builder: 100,000 rows drawn while the builder answers", many_rows),
    ("graph builder: an empty worksheet", empty),
];

const THICKNESS: [f64; 24] = [
    51.7, 49.8, 50.2, 52.1, 52.2, 51.0, 51.9, 50.7, 50.4, 51.2, 50.8, 50.9, 52.0, 53.1, 54.5, 51.2, 53.6, 53.3, 53.2, 51.3, 55.4, 55.5,
    57.1, 54.5,
];
const OVEN: [f64; 24] = [
    182.8, 181.9, 182.6, 183.4, 183.2, 182.4, 181.5, 181.1, 180.9, 181.5, 181.6, 181.1, 184.0, 188.0, 185.9, 184.5, 185.4, 189.1, 186.9,
    185.1, 187.5, 186.4, 188.8, 184.3,
];

fn coating() -> Value {
    let line: Vec<&str> = (0..24).map(|k| if k < 12 { "A" } else { "B" }).collect();
    let shift: Vec<usize> = (0..24).map(|k| k / 4 % 3 + 1).collect();
    json!([
        { "name": "Thickness", "type": "numeric", "values": THICKNESS },
        { "name": "Line", "type": "text", "values": line },
        { "name": "Shift", "type": "numeric", "values": shift },
        { "name": "Oven", "type": "numeric", "values": OVEN },
    ])
}

fn open_with(site: &Site, setup: Setup) -> Result<(Page, El)> {
    let mut page = site.open(setup.worksheet(coating()))?;
    page.wait_eq("51.7".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Graph", "Graph builder"], "Graph builder")?;
    Ok((page, dialog))
}

/// The button of a column in the list.
fn column(page: &mut Page, dialog: El, name: &str) -> Result<El> {
    page.wait_for(&format!("the column {name}"), |page| Ok(!page.all(Some(dialog), "button", Name::Starts(name))?.is_empty()))?;
    page.find(Some(dialog), "button", Name::Starts(name))
}

fn well(page: &mut Page, dialog: El, role: &str) -> Result<El> {
    page.css_one(Some(dialog), &format!("[data-well={role}]"))?.ok_or_else(|| format!("no well {role}"))
}

fn list(page: &mut Page, dialog: El, role: &str) -> Result<El> {
    page.css_one(Some(dialog), &format!("#builder-{role}"))?.ok_or_else(|| format!("no list {role}"))
}

/// The kind of picture chosen in the gallery.
fn wait_kind(page: &mut Page, dialog: El, name: &str) -> Result<()> {
    page.wait_eq(name.to_owned(), |page| match page.css_one(Some(dialog), ".builder__sketch[aria-pressed=true]")? {
        Some(sketch) => page.text(sketch),
        None => Ok(String::new()),
    })
}

fn said(page: &mut Page, dialog: El) -> Result<String> {
    let status = page.css_one(Some(dialog), ".builder [role=status]")?.ok_or("no status")?;
    page.text(status)
}

/// The summary table beneath the picture.
fn table(page: &mut Page, dialog: El) -> Result<Vec<String>> {
    let table = page.find(Some(dialog), "table", Name::Any)?;
    rows(page, table)
}

fn keyboard(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_with(site, us())?;
    // The first column of numbers starts in Y, so a picture is there at once.
    wait_kind(&mut page, dialog, "Histogram")?;
    let first = column(&mut page, dialog, "C1 Thickness")?;
    page.wait_for("focus on the first column", |page| page.focused(first))?;
    assert!(page.text(first)?.contains("Y"), "{}", page.text(first)?);

    // Tab to Line, open its menu, go down to X and choose it.
    page.press("Tab")?;
    let line = column(&mut page, dialog, "C2-T Line")?;
    page.wait_for("focus on Line", |page| page.focused(line))?;
    page.press("Enter")?;
    let menu = page.find(Some(dialog), "menu", Name::Is("Put Line in…"))?;
    let items = page.all(Some(menu), "menuitem", Name::Any)?;
    assert_eq!(items.len(), 4);
    page.wait_for("focus in the menu", |page| page.focused(items[0]))?;
    // Words cannot go in Y, and the menu says why.
    assert_eq!(page.attr(items[0], "aria-disabled")?.as_deref(), Some("true"));
    assert!(page.text(items[0])?.contains("Y needs numbers, and Line has none."), "{}", page.text(items[0])?);
    page.press("ArrowDown")?;
    page.wait_for("focus on X", |page| page.focused(items[1]))?;
    page.press("Enter")?;
    // Focus is back on the column, the change is spoken, and the picture has changed kind.
    page.wait_for("focus back on Line", |page| page.focused(line))?;
    page.wait_eq("Line is now in X. The picture is now: Boxplot.".to_owned(), |page| said(page, dialog))?;
    wait_kind(&mut page, dialog, "Boxplot")?;
    page.wait_for("both lines in the table", |page| Ok(table(page, dialog)?.len() == 3))?;
    let found = table(&mut page, dialog)?;
    // The article's numbers: A 51.08 ± 0.77 and B 53.73 ± 1.77.
    assert!(found[1].contains("51.08") && found[1].contains("0.77"), "{found:?}");
    assert!(found[2].contains("53.7") && found[2].contains("1.77"), "{found:?}");

    // Escape closes only the menu.
    page.press("Enter")?;
    page.find(Some(dialog), "menu", Name::Any)?;
    page.press("Escape")?;
    page.wait_for("the menu to close", |page| Ok(page.query(Some(dialog), "menu", Name::Any)?.is_none()))?;
    page.wait_for("focus back on Line", |page| page.focused(line))?;
    page.find(None, "dialog", Name::Is("Graph builder"))?;

    // Undo and redo from the keyboard.
    page.press("Control+z")?;
    page.wait_eq("Undone.".to_owned(), |page| said(page, dialog))?;
    wait_kind(&mut page, dialog, "Histogram")?;
    page.press("Control+y")?;
    wait_kind(&mut page, dialog, "Boxplot")?;

    let keep = page.find(Some(dialog), "button", Name::Is("Keep it"))?;
    page.call(keep, "function(){this.focus()}", &[])?;
    page.press("Enter")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.builder");
    let text = page.text(entry)?;
    for expected in ["Graph builder", "In plain words", "The details", "Line B averages highest", "Welch"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.wait_for("the builder to close", |page| Ok(page.query(None, "dialog", Name::Is("Graph builder"))?.is_none()))?;
    // Focus goes back to the menu the builder came from, not to the page.
    let on = page.eval("document.activeElement && document.activeElement !== document.body")?;
    assert_eq!(on, true);
    page.no_errors()
}

fn mouse(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_with(site, us())?;
    wait_kind(&mut page, dialog, "Histogram")?;
    let line = column(&mut page, dialog, "C2-T Line")?;
    let x = well(&mut page, dialog, "x")?;
    page.drag(line, x)?;
    wait_kind(&mut page, dialog, "Boxplot")?;
    // The drag opened no menu.
    assert!(page.query(Some(dialog), "menu", Name::Any)?.is_none());
    let select = list(&mut page, dialog, "x")?;
    assert_eq!(page.selected(select)?, ["C2-T Line"]);

    // Words dragged to Y are refused, and said so.
    let y = well(&mut page, dialog, "y")?;
    page.drag_over(line, y)?;
    page.wait_for("the refusal's mark", |page| Ok(page.attr(y, "class")?.unwrap_or_default().contains("builder__well--no")))?;
    page.let_go(y)?;
    page.wait_eq("Y needs numbers, and Line has none.".to_owned(), |page| said(page, dialog))?;
    assert_eq!(page.selected(select)?, ["C2-T Line"]);

    // Escape lets go of a column without closing the builder or moving anything.
    let shift = column(&mut page, dialog, "C3 Shift")?;
    let color = well(&mut page, dialog, "color")?;
    page.drag_over(shift, color)?;
    page.wait_for("the ghost", |page| Ok(page.css_one(Some(dialog), ".builder__ghost")?.is_some()))?;
    page.press("Escape")?;
    page.wait_for("the ghost to go", |page| Ok(page.css_one(Some(dialog), ".builder__ghost")?.is_none()))?;
    page.let_go(color)?;
    page.find(None, "dialog", Name::Is("Graph builder"))?;
    let select = list(&mut page, dialog, "color")?;
    assert_eq!(page.selected(select)?, ["(none)"]);

    // A click still opens the menu, and the menu moves the column.
    page.click(shift)?;
    let menu = page.find(Some(dialog), "menu", Name::Is("Put Shift in…"))?;
    let item = page.find(Some(menu), "menuitem", Name::Is("Put in Panel"))?;
    page.click(item)?;
    let select = list(&mut page, dialog, "panel")?;
    page.wait_eq(vec!["C3 Shift".to_owned()], |page| page.selected(select))?;
    // Three panels: each shift's name stands over its own.
    page.wait_for("six groups", |page| Ok(table(page, dialog)?.len() == 7))?;
    page.no_errors()
}

fn finger(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_with(site, us())?;
    wait_kind(&mut page, dialog, "Histogram")?;
    let grips = page.css(Some(dialog), ".builder__grip")?;
    let x = well(&mut page, dialog, "x")?;
    page.touch_drag(grips[1], x)?;
    let select = list(&mut page, dialog, "x")?;
    page.wait_eq(vec!["C2-T Line".to_owned()], |page| page.selected(select))?;
    wait_kind(&mut page, dialog, "Boxplot")?;
    page.no_errors()
}

fn lists(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_with(site, us())?;
    wait_kind(&mut page, dialog, "Histogram")?;
    // Without X, a scatterplot does not fit: pressing it says what it needs and changes nothing.
    let gallery = page.find(Some(dialog), "group", Name::Is("Kind of picture"))?;
    let scatter = page.find(Some(gallery), "button", Name::Is("Scatterplot"))?;
    assert_eq!(page.attr(scatter, "aria-disabled")?.as_deref(), Some("true"));
    page.click(scatter)?;
    page.wait_for("the reason", |page| Ok(page.text(dialog)?.contains("Scatterplot needs a column of numbers in X.")))?;
    wait_kind(&mut page, dialog, "Histogram")?;
    // The size has a place only in a scatterplot.
    assert!(page.css_one(Some(dialog), "#builder-size")?.is_none());

    // The article's third step: thickness against the oven's temperature, a color for each line.
    let x = list(&mut page, dialog, "x")?;
    page.select(x, "3")?;
    wait_kind(&mut page, dialog, "Scatterplot")?;
    page.wait_for("a place for the size", |page| Ok(page.css_one(Some(dialog), "#builder-size")?.is_some()))?;
    let color = list(&mut page, dialog, "color")?;
    page.select(color, "1")?;
    let fit = page.find(Some(dialog), "checkbox", Name::Is("Draw a fitted line for each group"))?;
    page.click(fit)?;
    page.wait_eq(json!(true), |page| page.prop(fit, "checked"))?;

    // Another Y goes in panels of its own; its chip takes it out.
    let y = list(&mut page, dialog, "y")?;
    page.select(y, "2")?;
    let remove = page.find(Some(dialog), "button", Name::Is("Take Shift out of Y"))?;
    page.click(remove)?;
    page.wait_eq("Shift is out of Y.".to_owned(), |page| said(page, dialog))?;
    page.wait_for("focus on Y's list", |page| page.focused(y))?;

    // Clearing the color leaves one line; undoing brings both back, redoing takes them again.
    let clear = page.find(Some(dialog), "button", Name::Is("Clear Color"))?;
    page.click(clear)?;
    page.wait_eq("Color is empty.".to_owned(), |page| said(page, dialog))?;
    page.wait_eq(vec!["(none)".to_owned()], |page| page.selected(color))?;
    press_button(&mut page, Some(dialog), "Undo")?;
    page.wait_eq(vec!["C2-T Line".to_owned()], |page| page.selected(color))?;
    press_button(&mut page, Some(dialog), "Redo")?;
    page.wait_eq(vec!["(none)".to_owned()], |page| page.selected(color))?;
    let redo = page.find(Some(dialog), "button", Name::Is("Redo"))?;
    assert_eq!(page.prop(redo, "disabled")?, true);
    press_button(&mut page, Some(dialog), "Undo")?;

    // The line of means over shifts by line, the article's second step.
    page.select(x, "2")?;
    let means = page.find(Some(gallery), "button", Name::Is("Line of means"))?;
    page.click(means)?;
    wait_kind(&mut page, dialog, "Line of means")?;
    page.wait_for("the six cells", |page| Ok(table(page, dialog)?.len() == 7))?;
    let found = table(&mut page, dialog)?;
    for (row, mean) in found[1..].iter().zip(["50.95", "52.70", "51.45", "52.85", "50.8", "55.6"]) {
        assert!(row.contains(mean), "{mean} in {row}");
    }
    // Its own statistic: the median, drawn and kept.
    let statistic = page.find(Some(dialog), "combobox", Name::Is("Show of each group"))?;
    page.select(statistic, "median")?;
    let title = page.find(Some(dialog), "textbox", Name::Is("Title (optional)"))?;
    page.fill(title, "Shifts by line")?;
    page.press("Tab")?;
    page.wait_for("the title on the picture", |page| Ok(page.text(dialog)?.contains("Shifts by line")))?;
    press_button(&mut page, Some(dialog), "Keep it")?;
    let entry = finished_entry(&mut page)?;
    assert_matches(&last_call(&mut page)?["input"], &json!({ "kind": "means", "statistic": "median" }))?;
    let text = page.text(entry)?;
    assert!(text.contains("Shifts by line"), "{text}");
    page.no_errors()
}

fn filters(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_with(site, us())?;
    let x = list(&mut page, dialog, "x")?;
    page.select(x, "2")?;
    wait_kind(&mut page, dialog, "Boxplot")?;
    page.wait_for("the shifts", |page| Ok(table(page, dialog)?.len() == 4))?;
    let filter = page.find(Some(dialog), "combobox", Name::Is("Filter the rows by"))?;
    page.select(filter, "1")?;
    let b = page.find(Some(dialog), "checkbox", Name::Is("B"))?;
    assert_eq!(page.prop(b, "checked")?, true);
    let a = page.find(Some(dialog), "checkbox", Name::Is("A"))?;
    page.click(a)?;
    // Line B alone: its shifts average 52.70, 52.85 and 55.63.
    page.wait_for("line B's shifts", |page| {
        let found = table(page, dialog)?;
        Ok(found.len() == 4 && found[1].contains("52.7") && found[2].contains("52.85"))
    })?;
    // None at all is no picture, and the builder says what to do.
    page.click(b)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least one value to keep.")))?;
    let keep = page.find(Some(dialog), "button", Name::Is("Keep it"))?;
    assert_eq!(page.prop(keep, "disabled")?, true);

    // A range of the oven's temperature: from 184 up are line B's 12 panels.
    page.select(filter, "3")?;
    let from = page.find(Some(dialog), "textbox", Name::Is("From"))?;
    page.fill(from, "abc")?;
    page.press("Tab")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Type a number, or leave it empty.")))?;
    page.fill(from, "184")?;
    page.press("Tab")?;
    page.wait_for("line B's shifts again", |page| {
        let found = table(page, dialog)?;
        Ok(found.len() == 4 && found[1].contains("52.7") && found[2].contains("52.85"))
    })?;
    page.click(keep)?;
    let entry = finished_entry(&mut page)?;
    let text = page.text(entry)?;
    assert!(text.contains("Oven") && text.contains("184"), "{text}");
    page.no_errors()
}

fn opens_in(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_with(site, us())?;
    let x = list(&mut page, dialog, "x")?;
    page.select(x, "1")?;
    wait_kind(&mut page, dialog, "Boxplot")?;
    // With panels no dedicated graph draws the same picture.
    let panel = list(&mut page, dialog, "panel")?;
    page.select(panel, "2")?;
    page.wait_for("the note", |page| Ok(page.text(dialog)?.contains("No other graph draws this same picture")))?;
    page.select(panel, "-1")?;
    let open = page.find(Some(dialog), "group", Name::Is("Open in"))?;
    press_button(&mut page, Some(open), "Boxplot")?;
    let entry = finished_entry(&mut page)?;
    assert_eq!(last_call(&mut page)?["command"], "graph.boxplot");
    let text = page.text(entry)?;
    assert!(text.starts_with("Boxplot"), "{text}");
    assert_eq!(entries(&mut page)?.len(), 1);
    page.wait_for("the builder to close", |page| Ok(page.query(None, "dialog", Name::Is("Graph builder"))?.is_none()))?;
    page.no_errors()
}

fn starts_with_selection(site: &Site) -> Result<()> {
    let mut page = site.open(us().worksheet(coating()))?;
    page.wait_eq("51.7".to_owned(), |page| cell(page, 0, 0))?;
    let shift = page.find(None, "columnheader", Name::Starts("C3"))?;
    page.click(shift)?;
    let oven = page.find(None, "columnheader", Name::Starts("C4"))?;
    page.click_with(oven, "Shift")?;
    let dialog = open_dialog(&mut page, &["Graph", "Graph builder"], "Graph builder")?;
    let x = list(&mut page, dialog, "x")?;
    assert_eq!(page.selected(x)?, ["C4 Oven"]);
    page.find(Some(dialog), "button", Name::Is("Take Shift out of Y"))?;
    page.no_errors()
}

fn spanish(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default().locale("es-MX").store("statlab.lang", "es").worksheet(coating()))?;
    page.wait_for("the worksheet", |page| Ok(!page.all(None, "gridcell", Name::Is("51.7"))?.is_empty()))?;
    let dialog = open_dialog(&mut page, &["Gráfica", "Generador de gráficas"], "Generador de gráficas")?;
    let line = column(&mut page, dialog, "C2-T Line")?;
    page.click(line)?;
    let item = page.find(Some(dialog), "menuitem", Name::Is("Poner en X"))?;
    page.click(item)?;
    page.wait_eq("Line ahora está en X. La gráfica ahora es: Gráfica de caja.".to_owned(), |page| said(page, dialog))?;
    press_button(&mut page, Some(dialog), "Conservarla")?;
    let entry = finished_entry(&mut page)?;
    let text = page.text(entry)?;
    for expected in ["Generador de gráficas", "En palabras sencillas", "Los detalles"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn phone(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_with(site, Setup { width: 360, height: 740, ..Setup::default() })?;
    let x = list(&mut page, dialog, "x")?;
    page.select(x, "1")?;
    wait_kind(&mut page, dialog, "Boxplot")?;
    page.wait_for("the table", |page| Ok(table(page, dialog)?.len() == 3))?;
    let line = column(&mut page, dialog, "C2-T Line")?;
    page.click(line)?;
    page.find(Some(dialog), "menu", Name::Any)?;
    // Nothing reaches past the page or the dialog's sides.
    let over = page.eval(
        "(() => { const body = document.querySelector('.dialog__body'); \
         return [document.documentElement.scrollWidth <= 360, body.scrollWidth - body.clientWidth, \
         [...body.querySelectorAll('button,select,input,fieldset,.builder__view')].filter((el) => el.getBoundingClientRect().right > 361).map((el) => el.outerHTML.slice(0, 100))]; })()",
    )?;
    assert_eq!(over, json!([true, 0, []]));
    // Only the body scrolls, so the buttons under it stay in sight.
    let scrolls = page
        .eval("(() => { const dialog = document.querySelector('dialog[open]'); return dialog.scrollHeight - dialog.clientHeight; })()")?;
    assert_eq!(scrolls, json!(0));
    // Under a finger every control is at least 44 pixels high.
    page.finger()?;
    page.wait_eq(json!(true), |page| page.eval("matchMedia('(pointer: coarse)').matches"))?;
    let small = page.eval(
        "[...document.querySelectorAll('.builder button, .builder select, .builder input:not([type=checkbox], [type=radio])')]\
         .filter((el) => el.offsetParent && el.getBoundingClientRect().height < 43.5)\
         .map((el) => `${el.className} ${el.textContent.slice(0, 30)} ${el.getBoundingClientRect().height}`)",
    )?;
    assert_eq!(small, json!([]));
    page.no_errors()
}

/// 100,000 rows of a wave with two groups: the pictures come one after another in the worker, and
/// the page answers meanwhile.
fn many_rows(site: &Site) -> Result<()> {
    let mut page = site.open(us().worksheet(coating()))?;
    page.wait_eq("51.7".to_owned(), |page| cell(page, 0, 0))?;
    let first = page.css_one(None, "[role=gridcell]")?.ok_or("no cell")?;
    page.click(first)?;
    page.eval(
        "(() => { const rows = []; for (let k = 0; k < 100000; k += 1) rows.push(`${(50 + Math.sin(k) * 3 + (k % 7) / 10).toFixed(3)}\\t${'AB'[k % 2]}\\t${k % 5}`); \
         const data = new DataTransfer(); data.setData('text/plain', rows.join('\\n')); \
         document.activeElement.dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true })); })()",
    )?;
    page.wait_eq("50".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Graph", "Graph builder"], "Graph builder")?;
    wait_kind(&mut page, dialog, "Histogram")?;
    let picture = page.css_one(Some(dialog), ".builder__picture")?.ok_or("no picture")?;
    let drawn = |page: &mut Page| {
        page.wait_eq(("false".to_owned(), true), |page| {
            Ok((page.attr(picture, "aria-busy")?.unwrap_or_default(), page.css_one(Some(dialog), ".builder__view svg")?.is_some()))
        })
    };
    drawn(&mut page)?;
    // Several choices in a row: the page takes each at once, and the last one is what is drawn.
    let mut slowest = 0.0_f64;
    for (role, value) in [("x", "1"), ("color", "2"), ("x", "-1"), ("x", "1")] {
        let select = list(&mut page, dialog, role)?;
        let took = page.call(
            select,
            "function(v){const t=performance.now();this.value=v;this.dispatchEvent(new Event('change',{bubbles:true}));\
             return new Promise((done)=>setTimeout(()=>done(performance.now()-t),0))}",
            &[json!(value)],
        )?;
        slowest = slowest.max(took.as_f64().unwrap_or(f64::INFINITY));
    }
    println!("    the slowest choice at 100,000 rows held the page {slowest:.0} ms");
    assert!(slowest < 1500.0, "{slowest} ms");
    page.wait_for("ten groups", |page| Ok(table(page, dialog)?.len() == 11))?;
    drawn(&mut page)?;
    page.no_errors()
}

fn empty(site: &Site) -> Result<()> {
    let mut page = site.open(us())?;
    let dialog = open_dialog(&mut page, &["Graph", "Graph builder"], "Graph builder")?;
    assert!(page.text(dialog)?.contains("The worksheet is empty."));
    let keep = page.find(Some(dialog), "button", Name::Is("Keep it"))?;
    assert_eq!(page.prop(keep, "disabled")?, true);
    page.no_errors()
}
