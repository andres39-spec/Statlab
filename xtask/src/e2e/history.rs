//! File › Command history and recipes with Data and Calc commands (P10): what was run, run again,
//! saved as a recipe and run on other data.

use serde_json::{Value, json};

use super::{El, Name, Page, Site, Test, cell_el, column, finished_entry, last_entry, open_dialog, press_button, us, wait_column};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("history: lists what was run, in order, and saves it as a recipe with its Data and Calc commands", saves),
    ("history: runs the commands ticked again on the worksheet as it is now", runs_again),
    ("history: what was undone is marked and left out", undone),
    ("history: a result's edited settings take the place of its earlier ones", replaced),
    ("history: says why when a command can no longer run", refused),
    ("history: starts empty, and again with a new project", empty),
    ("recipe: Data and Calc commands change the worksheet for the steps after them, each one undo step", version_3),
];

const TITLE: &str = "Command history";

fn sheet() -> Value {
    json!([
        { "name": "Weight", "type": "numeric", "values": [5.3, 5.1, 4.9, 5.2] },
        { "name": "Line", "type": "text", "values": ["B", "A", "B", "A"] },
    ])
}

fn start(site: &Site) -> Result<Page> {
    let mut page = site.open(us().worksheet(sheet()))?;
    page.find(None, "grid", Name::Is("Worksheet"))?;
    wait_column(&mut page, 0, &["5.3"])?;
    Ok(page)
}

fn calculator(page: &mut Page, formula: &str, name: &str) -> Result<()> {
    let dialog = open_dialog(page, &["Calc", "Calculator"], "Calculator")?;
    let field = page.find(Some(dialog), "textbox", Name::Is("Formula"))?;
    page.fill(field, formula)?;
    let field = page.find(Some(dialog), "textbox", Name::Is("Name of the new column (optional)"))?;
    page.fill(field, name)?;
    press_button(page, Some(dialog), "OK")
}

fn sort(page: &mut Page) -> Result<()> {
    let dialog = open_dialog(page, &["Data", "Sort"], "Sort")?;
    press_button(page, Some(dialog), "OK")
}

fn open(page: &mut Page) -> Result<El> {
    open_dialog(page, &["File", "Command history"], TITLE)
}

fn boxes(page: &mut Page) -> Result<Value> {
    page.eval("[...document.querySelectorAll('.history__list li')].map((li) => { const box = li.querySelector('input'); return [box ? box.checked : null, li.textContent.trim()] })")
}

fn saves(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    calculator(&mut page, "'Weight' * 2", "Double")?;
    wait_column(&mut page, 2, &["10.6", "10.2", "9.8", "10.4"])?;
    sort(&mut page)?;
    wait_column(&mut page, 0, &["4.9", "5.1", "5.2", "5.3"])?;
    let cell = cell_el(&mut page, 5, 0)?;
    page.click(cell)?;
    page.type_text("6\n")?;
    page.wait_eq(vec!["6".to_owned()], |page| Ok(vec![column(page, 0, 6)?.remove(5)]))?;
    let dialog = open_dialog(&mut page, &["Graph", "Histogram"], "Histogram")?;
    press_button(&mut page, Some(dialog), "OK")?;
    finished_entry(&mut page)?;
    let dialog = open(&mut page)?;
    let lines = boxes(&mut page)?;
    assert_eq!(lines.as_array().unwrap().len(), 4, "{lines}");
    assert_eq!(lines[0], json!([true, "Calculator · Stored 'Weight' * 2 in C3."]));
    assert_eq!(lines[1], json!([true, "Sort · Sorted 3 columns by C1 Weight ↑."]));
    assert_eq!(lines[2], json!([null, "1 change made by hand in the worksheet · not in a script"]));
    assert_eq!(lines[3], json!([true, "Histogram · Weight"]));
    let name = page.find(Some(dialog), "textbox", Name::Is("Name"))?;
    page.fill(name, "Double and sort")?;
    press_button(&mut page, Some(dialog), "Save as recipe…")?;
    let (file, bytes) = page.download()?;
    assert_eq!(file, "Double and sort.recipe.json");
    let recipe: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!((&recipe["version"], &recipe["name"]), (&json!(3), &json!("Double and sort")));
    assert_eq!(recipe["steps"][0], json!({ "command": "calc.calculator", "settings": { "formula": "'Weight' * 2", "name": "Double" } }));
    assert_eq!(recipe["steps"][1], json!({ "command": "data.sort", "settings": { "by": [{ "column": "Weight", "descending": false }] } }));
    assert_eq!(recipe["steps"][2]["command"], "graph.histogram");
    assert_eq!(recipe["steps"][2]["settings"]["columns"], json!(["Weight"]));
    page.no_errors()
}

fn runs_again(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    calculator(&mut page, "'Weight' * 2", "Double")?;
    sort(&mut page)?;
    wait_column(&mut page, 0, &["4.9", "5.1", "5.2", "5.3"])?;
    let cell = cell_el(&mut page, 0, 0)?;
    page.click(cell)?;
    page.type_text("9\n")?;
    wait_column(&mut page, 0, &["9"])?;
    let dialog = open(&mut page)?;
    press_button(&mut page, Some(dialog), "Tick none")?;
    let run = page.find(Some(dialog), "button", Name::Is("Run again"))?;
    assert_eq!(page.prop(run, "disabled")?, true);
    let again = page.find(Some(dialog), "checkbox", Name::Starts("Sort"))?;
    page.click(again)?;
    press_button(&mut page, Some(dialog), "Run 1 command again")?;
    wait_column(&mut page, 0, &["5.1", "5.2", "5.3", "9"])?;
    assert!(last_entry(&mut page)?.contains("Sorted 3 columns"));
    // It is one undo step, and it is in the history too.
    let dialog = open(&mut page)?;
    assert_eq!(boxes(&mut page)?.as_array().unwrap().len(), 4);
    press_button(&mut page, Some(dialog), "Cancel")?;
    let grid = cell_el(&mut page, 0, 0)?;
    page.click(grid)?;
    page.press("Control+z")?;
    wait_column(&mut page, 0, &["9", "5.1", "5.2", "5.3"])?;
    page.no_errors()
}

fn undone(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    calculator(&mut page, "'Weight' * 2", "Double")?;
    sort(&mut page)?;
    wait_column(&mut page, 0, &["4.9"])?;
    let grid = cell_el(&mut page, 0, 0)?;
    page.click(grid)?;
    page.press("Control+z")?;
    wait_column(&mut page, 0, &["5.3"])?;
    let dialog = open(&mut page)?;
    let lines = boxes(&mut page)?;
    assert_eq!((&lines[0][0], &lines[1][0]), (&json!(true), &json!(false)));
    assert!(lines[1][1].as_str().unwrap().ends_with("· undone"), "{lines}");
    press_button(&mut page, Some(dialog), "Cancel")?;
    let grid = cell_el(&mut page, 0, 0)?;
    page.click(grid)?;
    page.press("Control+y")?;
    wait_column(&mut page, 0, &["4.9"])?;
    open(&mut page)?;
    assert_eq!(boxes(&mut page)?[1][0], true);
    page.no_errors()
}

fn replaced(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    let dialog = open_dialog(&mut page, &["Graph", "Histogram"], "Histogram")?;
    press_button(&mut page, Some(dialog), "OK")?;
    finished_entry(&mut page)?;
    press_button(&mut page, None, "Edit settings…")?;
    let dialog = page.find(None, "dialog", Name::Is("Histogram"))?;
    press_button(&mut page, Some(dialog), "Update result")?;
    let undo = page.find(None, "button", Name::Is("Undo"))?;
    let (stands, before) = (json!([true, "Histogram · Weight"]), json!([false, "Histogram · Weight · its settings were changed later"]));
    let dialog = open(&mut page)?;
    assert_eq!(boxes(&mut page)?, json!([before, stands]));
    press_button(&mut page, Some(dialog), "Cancel")?;
    page.click(undo)?;
    open(&mut page)?;
    assert_eq!(boxes(&mut page)?, json!([stands, [false, "Histogram · Weight · undone"]]));
    page.no_errors()
}

fn refused(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    sort(&mut page)?;
    wait_column(&mut page, 0, &["4.9"])?;
    let header = page.find(None, "columnheader", Name::Has("Weight"))?;
    page.double_click(header)?;
    page.press("Control+a")?;
    page.type_text("Mass\n")?;
    page.find(None, "columnheader", Name::Has("Mass"))?;
    let dialog = open(&mut page)?;
    press_button(&mut page, Some(dialog), "Run 1 command again")?;
    // Run recipe shows each step and what is wrong with it.
    let dialog = page.find(None, "dialog", Name::Is("Run recipe"))?;
    let text = page.text(dialog)?;
    assert!(text.contains("“Weight”"), "{text}");
    page.no_errors()
}

fn empty(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    let dialog = open(&mut page)?;
    assert!(page.text(dialog)?.contains("Nothing yet."));
    press_button(&mut page, Some(dialog), "Cancel")?;
    sort(&mut page)?;
    wait_column(&mut page, 0, &["4.9"])?;
    page.menu(&["File", "New project"])?;
    let ask = page.find(None, "dialog", Name::Any)?;
    press_button(&mut page, Some(ask), "Don’t save")?;
    page.wait_eq(json!("0"), |page| page.eval("'' + document.querySelectorAll('[role=dialog], dialog[open]').length"))?;
    let dialog = open(&mut page)?;
    assert!(page.text(dialog)?.contains("Nothing yet."));
    page.no_errors()
}

fn version_3(site: &Site) -> Result<()> {
    let mut page = start(site)?;
    let recipe = r#"{ "format": "statlab-recipe", "version": 3, "name": "Clean", "steps": [
        { "command": "calc.calculator", "settings": { "formula": "'Weight' * 1000", "name": "Grams" } },
        { "command": "data.subset", "settings": { "condition": "'Grams' > 5000" } },
        { "command": "graph.histogram", "settings": { "columns": ["Grams"] } },
        { "command": "calc.calculator", "settings": { "formula": "'Gramms' + 1" } } ] }"#;
    let dialog = open_dialog(&mut page, &["File", "Run recipe"], "Run recipe")?;
    let text = page.find(Some(dialog), "textbox", Name::Is("Recipe"))?;
    page.fill(text, recipe)?;
    page.wait_eq(true, |page| Ok(page.text(dialog)?.contains("3 of 4 steps ready to run.")))?;
    let shown = page.text(dialog)?;
    assert!(shown.contains("The formula has a mistake") && shown.contains("Gramms"), "{shown}");
    press_button(&mut page, Some(dialog), "Run 3 of 4 steps")?;
    wait_column(&mut page, 2, &["5300", "5100", "5200"])?;
    let entry = finished_entry(&mut page)?;
    assert!(page.text(entry)?.contains("Grams"));
    let grid = cell_el(&mut page, 0, 0)?;
    page.click(grid)?;
    page.press("Control+z")?;
    wait_column(&mut page, 2, &["5300", "5100", "4900", "5200"])?;
    page.press("Control+z")?;
    wait_column(&mut page, 2, &["", "", "", ""])?;
    page.no_errors()
}
