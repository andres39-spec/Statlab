//! Graph › Advanced plots (P10): the parallel coordinates plot, the binned scatterplot and the
//! wafer plot, from their dialogs to the Output pane.

use serde_json::{Value, json};

use super::{El, Name, Page, Site, Test, assert_matches, cell, finished_entry, last_call, open_dialog, press_button, rows, type_into, us};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("parallel coordinates plot: moves and flips axes from the keyboard, compares the group on top", parallel_plot),
    ("binned scatterplot: checks the widths, bins the points and gives each strip's mean", binned_scatterplot),
    ("binned scatterplot: hexagons with a number of bins and logarithmic colors", binned_hexagons),
    ("wafer plot: maps a measurement about a target, wafer by wafer", wafer_values),
    ("wafer plot: maps the codes of the dies and gives the yield", wafer_codes),
];

fn open(site: &Site, item: &str, title: &str, columns: Vec<Value>) -> Result<(Page, El)> {
    let first = match &columns[0]["values"][0] {
        Value::String(text) => text.clone(),
        value => value.to_string(),
    };
    let mut page = site.open(us().worksheet(json!(columns)))?;
    page.wait_eq(first, |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Graph", "Advanced plots", item], title)?;
    Ok((page, dialog))
}

/// Choose an option of a drop-down list by its text.
fn choose(page: &mut Page, dialog: El, list: &str, text: &str) -> Result<()> {
    let el = page.find(Some(dialog), "combobox", Name::Is(list))?;
    let value =
        page.call(el, "function(t){const o=[...this.options].find((o)=>o.textContent===t);return o?o.value:null}", &[json!(text)])?;
    page.select(el, value.as_str().ok_or_else(|| format!("no option {text:?} in {list}"))?)
}

fn pick_radio(page: &mut Page, dialog: El, name: &str) -> Result<()> {
    let el = page.find(Some(dialog), "radio", Name::Is(name))?;
    page.click(el)
}

/// The axes in the order the dialog lists them.
fn axes(page: &mut Page, dialog: El) -> Result<Vec<String>> {
    let names = page.css(Some(dialog), ".axis-order__name")?;
    page.texts(&names)
}

/// The Learn article's eight batches.
fn batches() -> Vec<Value> {
    vec![
        json!({ "name": "Temp", "type": "numeric", "values": [78, 82, 80, 85, 79, 86, 81, 84] }),
        json!({ "name": "pH", "type": "numeric", "values": [6.8, 6.6, 6.9, 6.1, 6.7, 6.0, 6.5, 6.2] }),
        json!({ "name": "Mix", "type": "numeric", "values": [42, 38, 45, 40, 36, 44, 39, null] }),
        json!({ "name": "Result", "type": "text", "values": ["Pass", "Pass", "Pass", "Fail", "Pass", "Fail", "Pass", "Fail"] }),
    ]
}

fn parallel_plot(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, "Parallel coordinates plot", "Parallel coordinates plot", batches())?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Columns (one axis each)"))?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    page.wait_eq(vec!["C1 Temp".to_owned(), "C2 pH".to_owned(), "C3 Mix".to_owned()], |page| axes(page, dialog))?;
    // One axis compares nothing.
    page.pick_options(list, &["C2 pH", "C3 Mix"], false)?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    // A column chosen again goes to the end.
    page.pick_options(list, &["C3 Mix"], true)?;
    page.pick_options(list, &["C2 pH"], true)?;
    page.wait_eq(vec!["C1 Temp".to_owned(), "C3 Mix".to_owned(), "C2 pH".to_owned()], |page| axes(page, dialog))?;

    // Moved from the keyboard: the focus stays with the axis, on the other button at the end.
    let up = page.find(Some(dialog), "button", Name::Is("Move C2 pH up, one axis to the left"))?;
    page.call(up, "function(){this.focus()}", &[])?;
    page.press("Enter")?;
    page.wait_eq(vec!["C1 Temp".to_owned(), "C2 pH".to_owned(), "C3 Mix".to_owned()], |page| axes(page, dialog))?;
    page.wait_for("the focus on pH's button", |page| {
        let up = page.find(Some(dialog), "button", Name::Is("Move C2 pH up, one axis to the left"))?;
        page.focused(up)
    })?;
    page.press("Enter")?;
    page.wait_eq(vec!["C2 pH".to_owned(), "C1 Temp".to_owned(), "C3 Mix".to_owned()], |page| axes(page, dialog))?;
    page.wait_for("the focus on pH's other button", |page| {
        let down = page.find(Some(dialog), "button", Name::Is("Move C2 pH down, one axis to the right"))?;
        page.focused(down)
    })?;
    page.press("Enter")?;
    page.wait_eq(vec!["C1 Temp".to_owned(), "C2 pH".to_owned(), "C3 Mix".to_owned()], |page| axes(page, dialog))?;

    let flip = page.find(Some(dialog), "checkbox", Name::Is("Draw C2 pH upside down"))?;
    page.click(flip)?;
    choose(&mut page, dialog, "Groups (optional)", "C4-T Result")?;
    page.find(Some(dialog), "combobox", Name::Is("Group on top"))?;
    choose(&mut page, dialog, "Group on top", "Fail")?;
    press_button(&mut page, Some(dialog), "OK")?;

    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.advanced.parallel");
    let table = page.find(Some(entry), "table", Name::Is("Fail against the rest, axis by axis"))?;
    let compared = rows(&mut page, table)?;
    assert_eq!(compared.len(), 4, "{compared:?}");
    assert!(compared[1].starts_with("Temp") && compared[1].contains("Yes") && compared[1].ends_with("1.000"), "{compared:?}");
    assert!(compared[2].starts_with("pH") && compared[2].contains("Yes") && compared[2].ends_with("0.000"), "{compared:?}");
    assert!(compared[3].starts_with("Mix") && compared[3].contains("No"), "{compared:?}");
    let text = page.text(entry)?;
    // Eight batches, one of them without its mixing time.
    assert!(text.contains("8 rows over 3 axes") && text.contains("In plain words"), "{text}");
    page.no_errors()
}

fn points() -> Vec<Value> {
    vec![
        json!({ "name": "Celsius", "type": "numeric", "values": [22, 23, 24, 25, 26, 27, 28, 28.5, 29, 30.9] }),
        json!({ "name": "Deviation", "type": "numeric", "values": [-6, -5, -3, -4, -2, -1, 0, 1, 0.5, 2] }),
    ]
}

fn binned_scatterplot(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, "Binned scatterplot", "Binned scatterplot", points())?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    choose(&mut page, dialog, "Y variable", "C2 Deviation")?;
    choose(&mut page, dialog, "X variable", "C1 Celsius")?;
    pick_radio(&mut page, dialog, "A width")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Width in X", "0")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Type a number above 0.")))?;
    type_into(&mut page, dialog, "Width in X", "3")?;
    type_into(&mut page, dialog, "Width in Y", "4")?;
    type_into(&mut page, dialog, "A bin starts at X =", "22")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let means = page.find(Some(dialog), "checkbox", Name::Has("mean of Y"))?;
    page.click(means)?;
    page.click(ok)?;

    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.advanced.binned-scatterplot");
    assert_matches(
        &call["input"],
        &json!({ "shape": "rectangles", "rule": "width", "xWidth": 3, "yWidth": 4, "xStart": 22, "yStart": null, "means": true }),
    )?;
    // 22 to 25: −6, −5 and −3; 25 to 28: −4, −2 and −1; 28 to 31: 0, 1, 0.5 and 2.
    let table = page.find(Some(entry), "table", Name::Is("Mean of Deviation in each strip of Celsius"))?;
    let strips = rows(&mut page, table)?;
    assert_eq!(strips.len(), 4, "{strips:?}");
    for (row, mean) in strips[1..].iter().zip(["-4.66", "-2.33", "0.875"]) {
        assert!(row.contains(mean), "{strips:?}");
    }
    assert!(page.text(entry)?.contains("10 points fall in 4 bins"), "{}", page.text(entry)?);
    page.no_errors()
}

fn binned_hexagons(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, "Binned scatterplot", "Binned scatterplot", points())?;
    pick_radio(&mut page, dialog, "Hexagons")?;
    pick_radio(&mut page, dialog, "A number of bins")?;
    type_into(&mut page, dialog, "Bins along X", "101")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Type a whole number from 1 to 100.")))?;
    type_into(&mut page, dialog, "Bins along X", "4")?;
    type_into(&mut page, dialog, "Bins along Y", "3")?;
    let log = page.all_named(Some(dialog), "radio", Name::Has("ogarithm"))?;
    page.click(log.first().ok_or("no logarithmic colors")?.0)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_matches(&call["input"], &json!({ "shape": "hexagons", "rule": "count", "xBins": 4, "yBins": 3, "xWidth": null }))?;
    assert!(page.text(entry)?.contains("10 points fall in"));
    page.no_errors()
}

/// Two wafers of the 13-site oxide film: the Learn article's, and one a nanometer thicker.
fn film() -> Vec<Value> {
    let x = [0, 0, 45, 0, -45, 0, 64, 90, 64, 0, -64, -90, -64];
    let y = [0, 45, 0, -45, 0, 90, 64, 0, -64, -90, -64, 0, 64];
    let film = [101.1, 100.6, 101.3, 100.7, 100.0, 98.9, 99.5, 99.8, 99.4, 99.0, 98.3, 98.2, 98.3];
    let second = film.map(|v: f64| ((v + 1.0) * 10.0).round() / 10.0);
    let (x, y, film, wafers) = ([x, x].concat(), [y, y].concat(), [film, second].concat(), [["W1"; 13], ["W2"; 13]].concat());
    vec![
        json!({ "name": "X", "type": "numeric", "values": x }),
        json!({ "name": "Y", "type": "numeric", "values": y }),
        json!({ "name": "Film", "type": "numeric", "values": film }),
        json!({ "name": "Wafer", "type": "text", "values": wafers }),
    ]
}

fn wafer_values(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, "Wafer plot", "Wafer plot", film())?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    choose(&mut page, dialog, "Wafer (optional)", "C4-T Wafer")?;
    page.find(Some(dialog), "radio", Name::Is("A map for each one"))?;
    pick_radio(&mut page, dialog, "Below and above a target")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Target", "100")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.advanced.wafer");
    let table = page.find(Some(entry), "table", Name::Is("Film over the wafer"))?;
    let wafers = rows(&mut page, table)?;
    assert_eq!(wafers.len(), 3, "{wafers:?}");
    assert!(wafers[1].starts_with("W1") && wafers[1].contains("99.62") && wafers[1].ends_with("1.561.08"), "{wafers:?}");
    let text = page.text(entry)?;
    assert!(text.contains("W1: The center is higher than the edge by about 2.77"), "{text}");
    page.no_errors()
}

fn wafer_codes(site: &Site) -> Result<()> {
    // A 5 × 5 square of dies, those in the left column failing.
    let spot = |k: usize| [(k % 5) as i64 * 20 - 40, (k / 5) as i64 * 20 - 40];
    let along = |axis: usize| (0..25).map(|k| spot(k)[axis]).collect::<Vec<_>>();
    let tests: Vec<&str> = (0..25).map(|k| if k % 5 == 0 { "Open" } else { "Good" }).collect();
    let columns = vec![
        json!({ "name": "X", "type": "numeric", "values": along(0) }),
        json!({ "name": "Y", "type": "numeric", "values": along(1) }),
        json!({ "name": "Test", "type": "text", "values": tests }),
    ];
    let (mut page, dialog) = open(site, "Wafer plot", "Wafer plot", columns)?;
    let code = page.all_named(Some(dialog), "radio", Name::Has("code"))?;
    page.click(code.first().ok_or("no choice for codes")?.0)?;
    choose(&mut page, dialog, "Column to draw", "C3-T Test")?;
    type_into(&mut page, dialog, "Codes that pass", "Good")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let table = page.find(Some(entry), "table", Name::Is("Yield by Test"))?;
    assert_eq!(rows(&mut page, table)?.last().map(String::as_str), Some("252080.00"));
    // Sites up to 56.6 mm from the center: the smallest standard wafer that holds them is 125 mm.
    assert!(page.text(entry)?.contains("125 mm"), "{}", page.text(entry)?);
    page.no_errors()
}
