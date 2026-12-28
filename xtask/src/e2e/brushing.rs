//! Selecting points in graphs and the screen's own pieces (P10): points picked with the mouse, a
//! box, the keyboard and a finger, marked in every graph and in the worksheet, written into a
//! column or kept alone; large graphs thinned; a new result shown from its start; the bar between
//! the panes; and dialogs that say what they need.

use serde_json::{Value, json};

use super::{El, Name, Page, Setup, Site, Test, cell, column, entries, finished_entry, mx, open_dialog, output, press_button};
use crate::Result;
use statlab_report::examples::menus::{MENUS, MenuEntry};

pub const TESTS: &[Test] = &[
    ("brushing: two odd points found with a box, marked in every graph and in the worksheet, then in a column", odd_points),
    ("brushing: by keyboard alone, read out row by row", by_keyboard),
    ("brushing: clicks take one, add and release; a change of data clears with a word", clicks_and_changes),
    ("brushing: only the rows selected stay, in one step that undo takes back", keep_only),
    ("brushing: by touch on a phone, with targets of 44 pixels", by_touch),
    ("large graphs: 20,000 points are thinned and the graph says so", thinned),
    ("output: a new result shows from its start", from_its_start),
    ("splitter: drags, takes the arrow keys, is remembered and goes back on a double click", splitter),
    ("dialogs: required fields say so in words, and the builders' refusals come in Spanish", required),
    ("dialogs: every one names its fields and groups, and marks required only what it waits for", every_dialog),
];

/// Shots of a mold with four cavities: the part's weight by packing pressure, cavity 3 light in
/// the last two shots (the case of the Learn article on selecting points).
fn shots() -> Value {
    let weight = [
        11.99, 11.98, 12.0, 12.01, 12.12, 12.1, 12.09, 12.09, 12.21, 12.23, 12.2, 12.18, 12.28, 12.33, 12.3, 12.27, 12.4, 12.38, 12.13,
        12.39, 12.49, 12.51, 12.19, 12.49,
    ];
    let of = |value: fn(usize) -> i64| (0..24).map(value).collect::<Vec<_>>();
    json!([
        { "name": "Pressure", "type": "numeric", "values": of(|i| 600 + 20 * (i as i64 / 4)) },
        { "name": "Weight", "type": "numeric", "values": weight },
        { "name": "Cavity", "type": "numeric", "values": of(|i| i as i64 % 4 + 1) },
        { "name": "Shot", "type": "numeric", "values": of(|i| i as i64 / 4 + 1) },
    ])
}

/// A tall window, so a graph and the panel of the rows selected are both in view.
fn tall() -> Setup {
    Setup { height: 1500, ..mx() }
}

/// A page with the shots drawn as a scatterplot and as weights in time order.
fn drawn(site: &Site, setup: Setup) -> Result<Page> {
    let mut page = site.open(setup.worksheet(shots()))?;
    page.wait_for("the worksheet", |page| Ok(cell(page, 0, 0).is_ok_and(|text| text == "600")))?;
    let dialog = open_dialog(&mut page, &["Graph", "Scatterplot"], "Scatterplot")?;
    press_button(&mut page, Some(dialog), "OK")?;
    finished_entry(&mut page)?;
    Ok(page)
}

fn time_series(page: &mut Page) -> Result<()> {
    let dialog = open_dialog(page, &["Graph", "Time series plot"], "Time series plot")?;
    let list = page.find(Some(dialog), "listbox", Name::Any)?;
    page.pick_options(list, &["C2 Weight"], true)?;
    page.pick_options(list, &["C1 Pressure", "C3 Cavity", "C4 Shot"], false)?;
    press_button(page, Some(dialog), "OK")?;
    page.wait_for("the second graph", |page| Ok(entries(page)?.len() == 2))?;
    finished_entry(page)?;
    Ok(())
}

/// Turn on Select points in the entry, and give its surface.
fn surface(page: &mut Page, entry: usize) -> Result<El> {
    let entry = entries(page)?[entry];
    let toggle = page.find(Some(entry), "button", Name::Is("Select points"))?;
    page.click(toggle)?;
    assert_eq!(page.attr(toggle, "aria-pressed")?.as_deref(), Some("true"));
    let list = page.find(Some(entry), "listbox", Name::Starts("Points of "))?;
    page.call(list, "function () { this.scrollIntoView({ block: 'center', behavior: 'instant' }) }", &[])?;
    page.settle()?;
    Ok(list)
}

/// The rows the panel says are selected, from its table.
fn selected(page: &mut Page) -> Result<Vec<String>> {
    let rows = page.eval("[...document.querySelectorAll('.brush__rows tbody th')].map((th) => th.innerText)")?;
    Ok(rows.as_array().into_iter().flatten().filter_map(|row| row.as_str().map(str::to_owned)).collect())
}

fn wait_selected(page: &mut Page, rows: &[&str]) -> Result<()> {
    let rows: Vec<String> = rows.iter().map(|row| (*row).to_owned()).collect();
    page.wait_eq(rows, selected)
}

fn panel(page: &mut Page) -> Result<String> {
    Ok(page.eval("document.querySelector('.brush')?.innerText ?? ''")?.as_str().unwrap_or_default().replace('\u{a0}', " "))
}

fn wait_panel(page: &mut Page, text: &str) -> Result<()> {
    page.wait_for(&format!("the panel to say {text:?}"), |page| Ok(panel(page)?.contains(text)))
}

/// The rows the worksheet shows as selected.
fn marked_rows(page: &mut Page) -> Result<Vec<String>> {
    let rows = page.eval("[...document.querySelectorAll('.ws__row.is-brushed .ws__rowhead')].map((head) => head.innerText)")?;
    Ok(rows.as_array().into_iter().flatten().filter_map(|row| row.as_str().map(str::to_owned)).collect())
}

/// How many rings each graph of the Output pane shows.
fn rings(page: &mut Page) -> Result<Vec<u64>> {
    let rings =
        page.eval("[...document.querySelectorAll('.chart__ring')].map((ring) => (ring.getAttribute('d').match(/M/g) ?? []).length)")?;
    Ok(rings.as_array().into_iter().flatten().filter_map(Value::as_u64).collect())
}

/// Where a point of the scatterplot is on the page: its marker's place, by its position among the markers.
fn marker(page: &mut Page, entry: usize, index: usize) -> Result<(f64, f64)> {
    let at = page.eval(&format!(
        "(() => {{ const markers = document.querySelectorAll('article')[{entry}].querySelectorAll('.chart__picture circle'); \
         const box = markers[{index}].getBoundingClientRect(); return [box.x + box.width / 2, box.y + box.height / 2] }})()"
    ))?;
    Ok((at[0].as_f64().ok_or("no marker")?, at[1].as_f64().ok_or("no marker")?))
}

fn odd_points(site: &Site) -> Result<()> {
    let mut page = drawn(site, tall())?;
    time_series(&mut page)?;
    surface(&mut page, 0)?;
    // A box around the two light parts, at 680 and 700 bar.
    let (first, second) = (marker(&mut page, 0, 18)?, marker(&mut page, 0, 22)?);
    page.drag_at((first.0 - 9.0, second.1 - 9.0), (second.0 + 9.0, first.1 + 9.0), "")?;
    wait_selected(&mut page, &["19", "23"])?;
    wait_panel(&mut page, "2 rows selected; they are marked in the worksheet and in every graph of them.")?;
    // Rings in both graphs, and the rows in the worksheet, brought into view.
    page.wait_eq(vec![2, 2], rings)?;
    page.wait_eq(vec!["19".to_owned(), "23".to_owned()], marked_rows)?;
    let head = page.find(None, "rowheader", Name::Is("19, selected in a graph"))?;
    assert_eq!(page.text(head)?, "19");

    // The panel lists the graph's columns, and the cavity once asked for: both rows are cavity 3's.
    let table = "[...document.querySelectorAll('.brush__rows tr')].map((row) => [...row.children].map((cell) => cell.innerText).join(' '))";
    assert_eq!(page.eval(table)?, json!(["Row C1 Pressure C2 Weight", "19 680 12.13", "23 700 12.19"]));
    page.eval("document.querySelector('.brush__columns').open = true")?;
    let cavity = page.find(None, "checkbox", Name::Is("C3 Cavity"))?;
    page.click(cavity)?;
    page.wait_eq(json!(["Row C1 Pressure C2 Weight C3 Cavity", "19 680 12.13 3", "23 700 12.19 3"]), |page| page.eval(table))?;
    page.shot("brushing")?;
    let below = page.eval("document.documentElement.scrollHeight - document.documentElement.clientHeight")?;
    assert_eq!(below, 0, "the page scrolls under the panes");

    // Marked in a new column, in one step.
    let name = page.find(None, "textbox", Name::Is("Its name"))?;
    page.fill(name, "Light")?;
    press_button(&mut page, None, "Mark")?;
    wait_panel(&mut page, "2 rows marked with 1 in C5 Light; the others have 0.")?;
    page.wait_for("the column", |page| Ok(cell(page, 18, 4)? == "1" && cell(page, 17, 4)? == "0" && cell(page, 22, 4)? == "1"))?;
    // The rows are still selected, and that column can take more marks.
    wait_selected(&mut page, &["19", "23"])?;
    let (x, y) = marker(&mut page, 0, 0)?;
    page.click_at((x, y), "Shift")?;
    wait_selected(&mut page, &["1", "19", "23"])?;
    let into = page.find(None, "combobox", Name::Is("Mark them in"))?;
    page.pick_options(into, &["C5 Light"], true)?;
    press_button(&mut page, None, "Mark")?;
    wait_panel(&mut page, "3 rows marked with 1 in C5 Light, beside the ones it had.")?;
    let grid = page.find(None, "grid", Name::Is("Worksheet"))?;
    page.call(grid, "function () { this.focus(); this.scrollTop = 0 }", &[])?;
    page.wait_for("the first row's mark", |page| Ok(cell(page, 0, 4).is_ok_and(|text| text == "1")))?;
    page.press("Control+z")?;
    page.wait_for("undo of the second marking", |page| Ok(cell(page, 0, 4)? == "0"))?;

    press_button(&mut page, None, "Clear the selection")?;
    page.wait_eq(vec![0, 0], rings)?;
    assert_eq!(marked_rows(&mut page)?, Vec::<String>::new());
    page.no_errors()
}

fn by_keyboard(site: &Site) -> Result<()> {
    let mut page = drawn(site, tall())?;
    let entry = entries(&mut page)?[0];
    let toggle = page.find(Some(entry), "button", Name::Is("Select points"))?;
    page.call(toggle, "function () { this.focus() }", &[])?;
    page.press("Enter")?;
    let list = page.find(Some(entry), "listbox", Name::Starts("Points of "))?;
    page.press("Tab")?;
    assert!(page.focused(list)?);
    // The first point, at the left and the top of the lowest pressure: 12.01 g, row 4.
    let current = |page: &mut Page| -> Result<String> {
        Ok(page.names(Some(list), "option")?.into_iter().next().unwrap_or_default().replace('\u{a0}', " "))
    };
    page.wait_eq("Row 4: Pressure 600, Weight 12.01".to_owned(), current)?;
    page.press("ArrowRight")?;
    page.wait_eq("Row 3: Pressure 600, Weight 12".to_owned(), current)?;
    page.press(" ")?;
    wait_selected(&mut page, &["3"])?;
    let option = page.find(Some(list), "option", Name::Any)?;
    assert_eq!(page.attr(option, "aria-selected")?.as_deref(), Some("true"));
    assert_eq!(page.attr(list, "aria-activedescendant")?, page.attr(option, "id")?);
    // The last one, and back over the others with Shift.
    page.press("End")?;
    page.wait_eq("Row 23: Pressure 700, Weight 12.19".to_owned(), current)?;
    page.press("Enter")?;
    wait_selected(&mut page, &["23"])?;
    page.press("Shift+ArrowLeft")?;
    // Rows 21 and 24 weigh the same at the same pressure, so they are one place.
    wait_selected(&mut page, &["21", "23", "24"])?;
    page.press("Control+a")?;
    wait_panel(&mut page, "24 rows selected")?;
    // Escape clears, then leaves the points and gives the focus back.
    page.press("Escape")?;
    wait_selected(&mut page, &[])?;
    page.press("Escape")?;
    page.wait_for("the focus back on the button", |page| page.focused(toggle))?;
    assert_eq!(page.attr(toggle, "aria-pressed")?.as_deref(), Some("false"));
    page.no_errors()
}

fn clicks_and_changes(site: &Site) -> Result<()> {
    let mut page = drawn(site, tall())?;
    surface(&mut page, 0)?;
    let (odd, other) = (marker(&mut page, 0, 18)?, marker(&mut page, 0, 1)?);
    page.click_at(odd, "")?;
    wait_selected(&mut page, &["19"])?;
    page.click_at(other, "Shift")?;
    wait_selected(&mut page, &["2", "19"])?;
    page.click_at(other, "Shift")?;
    wait_selected(&mut page, &["19"])?;
    page.click_at(other, "")?;
    wait_selected(&mut page, &["2"])?;
    // A column the graph does not read leaves the selection be; one it reads clears it.
    let grid = |page: &mut Page, row: usize, col: usize, text: &str| -> Result<()> {
        let at = super::cell_el(page, row, col)?;
        page.click(at)?;
        page.type_text(text)?;
        page.press("Enter")
    };
    grid(&mut page, 0, 4, "7")?;
    page.wait_for("the cell", |page| Ok(cell(page, 0, 4)? == "7"))?;
    assert_eq!(selected(&mut page)?, ["2"]);
    grid(&mut page, 0, 1, "12.05")?;
    wait_panel(&mut page, "The selection of 1 row was cleared: the data its graph was drawn from changed")?;
    assert_eq!(marked_rows(&mut page)?, Vec::<String>::new());
    let log = output(&mut page)?;
    let said = page.text(log)?;
    assert!(said.contains("its points no longer match the rows"), "{said}");
    press_button(&mut page, None, "Dismiss")?;
    page.wait_eq(String::new(), panel)?;
    // The selection is not saved.
    page.no_errors()
}

fn keep_only(site: &Site) -> Result<()> {
    let mut page = drawn(site, tall())?;
    surface(&mut page, 0)?;
    let odd = marker(&mut page, 0, 18)?;
    page.click_at(odd, "")?;
    let last = marker(&mut page, 0, 22)?;
    page.click_at(last, "Shift")?;
    wait_selected(&mut page, &["19", "23"])?;
    press_button(&mut page, None, "Keep only these rows")?;
    page.wait_for("two rows", |page| Ok(column(page, 1, 3)? == ["12.13", "12.19", ""]))?;
    wait_panel(&mut page, "The worksheet now holds only 2 rows.")?;
    let grid = page.find(None, "grid", Name::Is("Worksheet"))?;
    page.call(grid, "function () { this.focus() }", &[])?;
    page.press("Control+z")?;
    page.wait_for("the rows back", |page| Ok(column(page, 1, 3)? == ["11.99", "11.98", "12"]))?;
    page.no_errors()
}

/// The controls shown whose box is under 44 pixels either way, a label's box counting for its control.
const SMALL: &str = "(root) => [...document.querySelectorAll(root)].flatMap((part) => [...part.querySelectorAll('button, select, input, summary, textarea')]) \
    .filter((el) => el.checkVisibility() && !el.disabled) \
    .map((el) => [el, (el.matches('[type=checkbox], [type=radio]') ? el.closest('label') ?? el : el).getBoundingClientRect()]) \
    .filter(([, box]) => box.width && (box.width < 43.5 || box.height < 43.5)) \
    .map(([el, box]) => `${el.tagName} ${el.className} ${el.innerText} ${Math.round(box.width)}x${Math.round(box.height)}`)";

fn by_touch(site: &Site) -> Result<()> {
    let mut page = drawn(site, Setup { width: 360, height: 740, ..mx() })?;
    page.touch()?;
    assert_eq!(page.eval("matchMedia('(pointer: coarse)').matches")?, true);
    surface(&mut page, 0)?;
    // A graph keeps its words readable: at least 8 pixels tall, the pane scrolling sideways instead.
    let least = page.eval(
        "Math.min(...[...document.querySelectorAll('.chart__picture text')].map((text) => parseFloat(getComputedStyle(text).fontSize) * Math.hypot(text.getScreenCTM().a, text.getScreenCTM().b)))",
    )?;
    assert!(least.as_f64().is_some_and(|least| least >= 8.0), "{least}");
    let over = page.eval("document.documentElement.scrollWidth - document.documentElement.clientWidth")?;
    assert_eq!(over, 0, "the page scrolls sideways");
    // Each tap adds a point or takes it out.
    let first = marker(&mut page, 0, 1)?;
    page.tap_at(first)?;
    wait_selected(&mut page, &["2"])?;
    let next = marker(&mut page, 0, 5)?;
    page.tap_at(next)?;
    wait_selected(&mut page, &["2", "6"])?;
    let again = marker(&mut page, 0, 1)?;
    page.tap_at(again)?;
    wait_selected(&mut page, &["6"])?;
    page.shot("brushing-phone")?;
    page.eval("document.querySelector('.brush__columns').open = true")?;
    assert_eq!(page.eval(&format!("({SMALL})('.brush, .chart__select')"))?, json!([]));
    let dialog = open_dialog(&mut page, &["Graph", "Scatterplot"], "Scatterplot")?;
    page.find(Some(dialog), "button", Name::Is("OK"))?;
    assert_eq!(page.eval(&format!("({SMALL})('dialog[open]')"))?, json!([]));
    page.no_errors()
}

fn thinned(site: &Site) -> Result<()> {
    let count = 20_000;
    let wave = |i: usize, by: f64| ((i as f64 * by).sin() * 1000.0).round() / 1000.0;
    let columns = json!([
        { "name": "X", "type": "numeric", "values": (0..count).map(|i| wave(i, 0.7)).collect::<Vec<_>>() },
        { "name": "Y", "type": "numeric", "values": (0..count).map(|i| wave(i, 1.3)).collect::<Vec<_>>() },
    ]);
    let mut page = site.open(mx())?;
    page.find(None, "grid", Name::Any)?;
    let text = std::iter::once("X\tY".to_owned())
        .chain((0..count).map(|i| format!("{}\t{}", columns[0]["values"][i], columns[1]["values"][i])))
        .collect::<Vec<_>>()
        .join("\n");
    page.hold_clipboard();
    page.set_clipboard(&text)?;
    let at = super::cell_el(&mut page, 0, 0)?;
    page.click(at)?;
    page.press("Control+v")?;
    page.wait_for("the rows", |page| Ok(cell(page, 1, 1).is_ok_and(|text| text.contains("0."))))?;
    let dialog = open_dialog(&mut page, &["Graph", "Scatterplot"], "Scatterplot")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let picture = page_picture(&mut page, entry)?;
    let label = page.attr(picture, "aria-label")?.unwrap_or_default();
    assert!(label.contains("20,000 values, ") && label.contains(" drawn."), "{label}");
    let markers = page.eval("document.querySelectorAll('.chart__picture circle').length")?.as_u64().unwrap_or_default();
    assert!(markers > 5_000 && markers < 20_000, "{markers} drawn");
    page.no_errors()
}

fn page_picture(page: &mut Page, entry: El) -> Result<El> {
    page.css_one(Some(entry), ".chart__picture svg")?.ok_or_else(|| "no graph".to_owned())
}

/// How far below the pane's top its last entry starts, in pixels.
fn last_from_top(page: &mut Page) -> Result<f64> {
    let away = page.eval(
        "(() => { const body = document.querySelector('.output'); const last = [...body.querySelectorAll('article')].at(-1); \
         return last.getBoundingClientRect().top - body.getBoundingClientRect().top })()",
    )?;
    away.as_f64().ok_or_else(|| format!("{away}"))
}

fn from_its_start(site: &Site) -> Result<()> {
    let mut page = drawn(site, mx())?;
    time_series(&mut page)?;
    // The second result is taller than the pane, and starts at its top.
    page.wait_for("the new result's start", |page| Ok((0.0..=20.0).contains(&last_from_top(page)?)))?;
    let taller = page
        .eval("[...document.querySelectorAll('.output article')].at(-1).offsetHeight > document.querySelector('.output').clientHeight")?;
    assert_eq!(taller, true);
    // A note being written is at the end.
    press_button(&mut page, None, "Add note")?;
    page.wait_for("the note in view", |page| {
        Ok(page.eval("(() => { const body = document.querySelector('.output'); return body.scrollHeight - body.scrollTop - body.clientHeight < 3 })()")? == true)
    })?;
    page.no_errors()
}

fn splitter(site: &Site) -> Result<()> {
    let mut page = drawn(site, mx())?;
    let bar = page.find(None, "separator", Name::Is("Height of the Output pane"))?;
    let height = |page: &mut Page| -> Result<f64> {
        page.eval("document.querySelector('.output').closest('.pane').getBoundingClientRect().height")?
            .as_f64()
            .ok_or_else(|| "no height".to_owned())
    };
    let value = |page: &mut Page| -> Result<String> { Ok(page.attr(bar, "aria-valuenow")?.unwrap_or_default()) };
    assert_eq!(value(&mut page)?, "44");
    let before = height(&mut page)?;
    page.call(bar, "function () { this.focus() }", &[])?;
    page.press("ArrowDown")?;
    page.wait_eq("48".to_owned(), value)?;
    assert!(height(&mut page)? > before + 15.0);
    assert_eq!(page.attr(bar, "aria-valuetext")?.as_deref(), Some("48% of the height"));
    page.press("End")?;
    page.wait_eq("85".to_owned(), value)?;
    page.press("Home")?;
    page.wait_eq("15".to_owned(), value)?;
    // Dragged down by 200 pixels, and kept after a reload.
    let at = page.center_of(bar)?;
    let low = height(&mut page)?;
    page.drag_at(at, (at.0, at.1 + 200.0), "")?;
    page.wait_for("the drag", |page| Ok((height(page)? - low - 200.0).abs() < 8.0))?;
    let kept = value(&mut page)?;
    page.reload()?;
    let bar = page.find(None, "separator", Name::Any)?;
    assert_eq!(page.attr(bar, "aria-valuenow")?, Some(kept));
    page.double_click(bar)?;
    page.wait_for("the usual height", |page| Ok(page.attr(bar, "aria-valuenow")?.as_deref() == Some("44")))?;
    page.no_errors()
}

fn required(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(shots()))?;
    page.wait_for("the worksheet", |page| Ok(cell(page, 0, 0).is_ok_and(|text| text == "600")))?;
    let dialog = open_dialog(&mut page, &["Graph", "Scatterplot"], "Scatterplot")?;
    let ys = page.find(Some(dialog), "listbox", Name::Is("Y variables"))?;
    assert_eq!(page.attr(ys, "aria-required")?.as_deref(), Some("true"));
    let said = page.text(dialog)?;
    assert!(said.contains("Y variables (required)") && !said.contains("(optional) (required)"), "{said}");
    let groups = page.find(Some(dialog), "combobox", Name::Is("Groups (optional)"))?;
    assert_eq!(page.attr(groups, "aria-required")?, None);
    // With none chosen the button waits, and says for what.
    page.pick_options(ys, &["C2 Weight", "C3 Cavity", "C4 Shot"], false)?;
    page.wait_for("what OK waits for", |page| Ok(page.text(dialog)?.contains("Something is missing: fill in the required fields")))?;
    press_button(&mut page, Some(dialog), "Cancel")?;

    // Of two limits where one will do, neither is required by itself.
    let dialog = open_dialog(&mut page, &["Stat", "Quality Tools", "Capability analysis", "Nonnormal"], "Nonnormal capability analysis")?;
    let said = page.text(dialog)?;
    assert!(said.contains("Enter at least one specification limit.") && !said.contains("specification limit (required)"), "{said}");

    // A refusal of the builder's, in Spanish: a 2-sample t whose groups column has four groups.
    let mut page = site.open(Setup::default().locale("es-MX").worksheet(shots()))?;
    page.wait_for("the worksheet", |page| Ok(cell_es(page, 0, 0).is_ok_and(|text| text == "600")))?;
    let dialog = open_dialog(&mut page, &["Estadísticas", "Estadística básica", "t de 2 muestras"], "t de 2 muestras")?;
    let stacked = page.all_named(Some(dialog), "radio", Name::Any)?;
    let (stacked, _) = stacked.into_iter().find(|(_, name)| name.contains("una columna")).ok_or("no stacked layout")?;
    page.click(stacked)?;
    let groups = page.all_named(Some(dialog), "combobox", Name::Any)?;
    let (groups, _) = groups.into_iter().find(|(_, name)| name.starts_with("Grupos")).ok_or("no groups' column")?;
    page.pick_options(groups, &["C3 Cavity"], true)?;
    press_button(&mut page, Some(dialog), "Aceptar")?;
    page.wait_for("the refusal in Spanish", |page| Ok(page.text(dialog)?.contains("necesita exactamente 2 grupos; Cavity tiene 4.")))?;
    page.no_errors()
}

fn cell_es(page: &mut Page, row: usize, col: usize) -> Result<String> {
    let at = page.css_one(None, &format!("[data-row=\"{row}\"][data-col=\"{col}\"]"))?.ok_or("no cell")?;
    page.text(at)
}

/// The menu paths of the commands under Data, Calc, Stat and Graph that open a dialog.
fn dialogs_paths() -> Vec<Vec<&'static str>> {
    fn walk(entries: &'static [MenuEntry], path: &[&'static str], out: &mut Vec<Vec<&'static str>>) {
        for entry in entries {
            match entry {
                MenuEntry::Leaf(leaf) if leaf.phase.is_none() && leaf.label.en.ends_with('…') => {
                    out.push([path, &[leaf.label.en]].concat());
                }
                MenuEntry::Submenu(menu) => walk(menu.children, &[path, &[menu.label.en]].concat(), out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(MENUS, &[], &mut out);
    out.retain(|path| ["Data", "Calc", "Stat", "Graph"].contains(&path[0]));
    out
}

/// What an open dialog lacks: controls and groups of choices without a name, and text fields that
/// say they are required though the dialog runs with them empty.
const LACKS: &str = "(() => { const dialog = document.querySelector('dialog[open]'); const shown = (el) => el.checkVisibility(); \
    const words = (el) => (el?.innerText ?? el?.textContent ?? '').trim(); \
    const by = (el) => (el.getAttribute('aria-labelledby') ?? '').split(' ').map((id) => words(document.getElementById(id))).join(''); \
    const named = (el) => el.getAttribute('aria-label') || by(el) || [...(el.labels ?? [])].map(words).join('') || words(el.querySelector(':scope > legend')); \
    const lacks = [...dialog.querySelectorAll('input, select, textarea, fieldset, [role=group], [role=radiogroup], [role=listbox]')] \
        .filter((el) => shown(el) && !named(el)).map((el) => `no name: ${el.outerHTML.slice(0, 120)}`); \
    const waits = dialog.querySelector('button[type=submit]')?.disabled ?? false; \
    const empty = [...dialog.querySelectorAll('[aria-required=true]')].filter((el) => shown(el) && el.value === ''); \
    return [lacks.concat(waits ? [] : empty.map((el) => `not required: ${named(el)}`)), empty.map(named), \
        waits ? [...dialog.querySelectorAll('input')].filter((el) => shown(el) && el.value === '' && !el.matches('[aria-required=true]')).map(named) : []] })()";

fn every_dialog(site: &Site) -> Result<()> {
    let mut columns = shots();
    let list = columns.as_array_mut().ok_or("no columns")?;
    list.push(json!({ "name": "Machine", "type": "text", "values": (0..24).map(|i| ["North", "South"][i / 2 % 2]).collect::<Vec<_>>() }));
    list.push(json!({ "name": "Ones", "type": "numeric", "values": (0..24).map(|i| i % 2).collect::<Vec<_>>() }));
    let mut page = site.open(mx().worksheet(columns))?;
    page.wait_for("the worksheet", |page| Ok(cell(page, 0, 0).is_ok_and(|text| text == "600")))?;
    let paths = dialogs_paths();
    assert!(paths.len() > 150, "{} dialogs", paths.len());
    let mut lacks = Vec::new();
    for path in &paths {
        let name = path.join(" › ");
        page.menu(path)?;
        page.wait_for(&name, |page| Ok(page.eval("!!document.querySelector('dialog[open] form, dialog[open] .dialog__footer')")? == true))?;
        page.settle()?;
        let found = page.eval(LACKS)?;
        println!("SWEEP {name}: {found}");
        lacks.extend(found[0].as_array().into_iter().flatten().filter_map(Value::as_str).map(|what| format!("{name}: {what}")));
        page.press("Escape")?;
        page.wait_for("the dialog to close", |page| Ok(page.eval("!document.querySelector('dialog[open]')")? == true))?;
    }
    assert!(lacks.is_empty(), "{}", lacks.join("\n"));
    page.no_errors()
}
