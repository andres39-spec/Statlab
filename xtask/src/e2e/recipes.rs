//! A whole project an AI assistant wrote as a recipe, opened in StatLab (v1's
//! src/recipes/aiProject.app.test.ts): File › Open (or Import) shows it in Run recipe, and one click
//! starts the project with its data, notes and analyses.

use serde_json::json;

use super::{El, Name, Page, Site, Test, cell, entries, grid::header, requests, us};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("ai project: opens in Run recipe and starts the project with its data, notes and analyses", opens_project),
    ("ai project: asks to save the work in progress first, and keeps it if cancelled", asks_to_save),
    ("ai project: names what is wrong with its data and runs nothing", names_errors),
    ("ai project: runs a recipe without data on the worksheet, naming the project after it", runs_on_worksheet),
];

const DESCRIPTION: &str = "Are the shafts from lathe 3 within 25.00 ± 0.05 mm?";

/// The project, in its keys' own order (the dialog shows the file's text as it is).
fn project(data: &str) -> String {
    let data = if data.is_empty() { String::new() } else { format!(r#""data":{data},"#) };
    format!(
        r#"{{"format":"statlab-recipe","version":2,"name":"Lathe 3 diameters","description":"{DESCRIPTION}",{data}"steps":[{{"note":"Five shafts measured on the bench micrometer, one missing."}},{{"command":"stat.basic.descriptive","settings":{{"columns":["Diameter"]}}}}]}}"#
    )
}

const DATA: &str = r#"{"columns":[{"name":"Diameter","type":"numeric","values":[25.012,24.998,25.004,25.021,null]},{"name":"Shift","type":"text","values":["A","B","A","B","A"]},{"name":"Measured","type":"date","values":["2026-12-01","2026-12-01 14:30","2026-12-02","2026-12-02","2026-12-03"]}]}"#;

/// The text as `JSON.stringify(value, null, 2)` writes it.
fn pretty(page: &mut Page, text: &str) -> Result<String> {
    let value = page.eval(&format!("JSON.stringify({text}, null, 2)"))?;
    Ok(value.as_str().unwrap_or_default().to_owned())
}

/// Choose a File menu command that opens a file, and give it this file.
fn open_file(page: &mut Page, command: &str, name: &str, text: &str) -> Result<El> {
    let path = page.file(name, text.as_bytes())?;
    page.menu(&["File", command])?;
    page.choose_files(&[path])?;
    page.find(None, "dialog", Name::Is("Run recipe"))
}

fn items(page: &mut Page, root: El) -> Result<Vec<String>> {
    let items = page.all(Some(root), "listitem", Name::Any)?;
    page.texts(&items)
}

fn entry_texts(page: &mut Page) -> Result<Vec<String>> {
    let entries = entries(page)?;
    page.texts(&entries)
}

fn project_title(page: &mut Page) -> Result<String> {
    page.menu(&["File", "Project details"])?;
    let details = page.find(None, "dialog", Name::Is("Project details"))?;
    let title = page.find(Some(details), "textbox", Name::Is("Project title"))?;
    let value = page.prop(title, "value")?;
    Ok(value.as_str().unwrap_or_default().to_owned())
}

fn opens_project(site: &Site) -> Result<()> {
    let mut page = site.open(us())?;
    page.find(None, "grid", Name::Is("Worksheet"))?;
    let text = pretty(&mut page, &project(DATA))?;
    let dialog = open_file(&mut page, "Open project", "lathe-3.statlab.json", &text)?;
    let recipe = page.find(Some(dialog), "textbox", Name::Is("Recipe"))?;
    assert_eq!(page.prop(recipe, "value")?, json!(text));

    let data = page.find(Some(dialog), "region", Name::Is("Data"))?;
    let data = page.text(data)?;
    assert!(data.contains("Diameter (numeric), Shift (text), Measured (date/time) · 5 rows"), "{data}");
    assert!(data.contains("starts a new project"), "{data}");
    let steps = page.find(Some(dialog), "region", Name::Is("Steps of “Lathe 3 diameters”"))?;
    assert!(page.text(steps)?.contains(DESCRIPTION));
    assert_eq!(
        items(&mut page, steps)?,
        ["✎NoteFive shafts measured on the bench micrometer, one missing.", "✓Descriptive statistics, readyDiameter"]
    );

    let start = page.find(Some(dialog), "button", Name::Is("Start the project and run 1 step"))?;
    page.click(start)?;
    page.wait_for("the dialog to close", |page| Ok(page.query(None, "dialog", Name::Any)?.is_none()))?;
    page.wait_eq("Diameter".to_owned(), |page| header(page, -1, 0))?;
    assert_eq!([header(&mut page, -1, 1)?, header(&mut page, -1, 2)?], ["Shift", "Measured"]);
    assert_eq!([cell(&mut page, 0, 0)?, cell(&mut page, 1, 1)?, cell(&mut page, 4, 0)?], ["25.012", "B", "*"]);
    assert_eq!(cell(&mut page, 1, 2)?, "12/01/2026 14:30");
    page.wait_eq(4, |page| Ok(entries(page)?.len()))?;
    let log = entry_texts(&mut page)?;
    assert!(log[0].contains("Started a new project with the data the recipe “Lathe 3 diameters” brings: 5 rows."), "{}", log[0]);
    assert!(log[1].contains("Ran the recipe “Lathe 3 diameters”: 1 step."), "{}", log[1]);
    assert!(log[2].contains("Five shafts measured on the bench micrometer, one missing."), "{}", log[2]);
    assert!(log[3].contains("Descriptive statistics"), "{}", log[3]);
    // The analysis runs on the recipe's data, in the Rust engine.
    let runs = requests(&mut page)?;
    assert_eq!(runs.len(), 1);
    assert!(runs[0]["call"]["input"].to_string().contains("25.012"));

    // The project takes the recipe's name and description, ready for File › Report.
    assert_eq!(project_title(&mut page)?, "Lathe 3 diameters");
    let details = page.find(None, "dialog", Name::Is("Project details"))?;
    let description = page.find(Some(details), "textbox", Name::Is("Description"))?;
    assert_eq!(page.prop(description, "value")?, DESCRIPTION);
    page.no_errors()
}

fn asks_to_save(site: &Site) -> Result<()> {
    let mut page = site.open(us().worksheet(json!([{ "name": "Old", "type": "numeric", "values": [1, 2] }])))?;
    page.wait_eq("Old".to_owned(), |page| header(page, -1, 0))?;
    // An assistant's whole answer, saved as a text file, will do.
    let answer = format!("Here is your project:\n\n```json\n{}\n```\n", project(DATA));
    let dialog = open_file(&mut page, "Import data", "answer.txt", &answer)?;
    let start = page.find(Some(dialog), "button", Name::Is("Start the project and run 1 step"))?;
    page.click(start)?;
    let prompt = page.find(None, "dialog", Name::Is("Save your changes?"))?;
    let cancel = page.find(Some(prompt), "button", Name::Is("Cancel"))?;
    page.click(cancel)?;
    page.wait_for("the prompt to close", |page| Ok(page.query(None, "dialog", Name::Is("Save your changes?"))?.is_none()))?;
    page.settle()?;
    assert_eq!(header(&mut page, -1, 0)?, "Old");
    assert!(entries(&mut page)?.is_empty());
    page.no_errors()
}

fn names_errors(site: &Site) -> Result<()> {
    let mut page = site.open(us())?;
    page.find(None, "grid", Name::Is("Worksheet"))?;
    let broken = project(
        r#"{"columns":[{"name":"Diameter","type":"numeric","values":[25.01,"about 25",24.99]},{"name":"diameter","type":"text","values":[]}]}"#,
    );
    let text = pretty(&mut page, &broken)?;
    let dialog = open_file(&mut page, "Open project", "lathe-3.statlab.json", &text)?;
    let data = page.find(Some(dialog), "region", Name::Is("Data"))?;
    assert_eq!(
        items(&mut page, data)?,
        [
            "Column 1 (“Diameter”), row 2: a numeric column takes numbers, or null when missing.",
            "Column 2: another column is already named “diameter” (names are unique, ignoring case).",
        ]
    );
    assert!(page.query(Some(dialog), "region", Name::Starts("Steps"))?.is_none());
    let start = page.find(Some(dialog), "button", Name::Is("Start the project"))?;
    assert_eq!(page.prop(start, "disabled")?, true);
    page.no_errors()
}

fn runs_on_worksheet(site: &Site) -> Result<()> {
    let mut page = site.open(us().worksheet(json!([{ "name": "Diameter", "type": "numeric", "values": [25.01, 24.99] }])))?;
    page.wait_eq("Diameter".to_owned(), |page| header(page, -1, 0))?;
    page.menu(&["File", "Run recipe"])?;
    let dialog = page.find(None, "dialog", Name::Is("Run recipe"))?;
    let recipe = page.find(Some(dialog), "textbox", Name::Is("Recipe"))?;
    page.click(recipe)?;
    page.insert_text(&project(""))?;
    page.wait_for("the steps", |page| Ok(page.query(Some(dialog), "button", Name::Is("Run 1 step"))?.is_some()))?;
    assert!(page.query(Some(dialog), "region", Name::Is("Data"))?.is_none());
    let run = page.find(Some(dialog), "button", Name::Is("Run 1 step"))?;
    page.click(run)?;
    page.wait_eq(3, |page| Ok(entries(page)?.len()))?;
    assert_eq!(header(&mut page, -1, 0)?, "Diameter");
    let log = entry_texts(&mut page)?;
    assert!(log[0].contains("Ran the recipe “Lathe 3 diameters”: 1 step."), "{}", log[0]);
    assert!(log[1].contains("Five shafts measured"), "{}", log[1]);
    assert!(log[2].contains("Descriptive statistics"), "{}", log[2]);
    assert_eq!(project_title(&mut page)?, "Lathe 3 diameters");
    page.no_errors()
}
