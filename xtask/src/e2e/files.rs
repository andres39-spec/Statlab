//! File › Import data and File › Report (v1's src/files/importDialog.app.test.ts and
//! src/report/reportDialog.app.test.ts), with real files and real downloads.

use serde_json::{Value, json};
use statlab_data::files::{xlsx::xlsx_files, zip::zip};
use statlab_data::worksheet::Worksheet;

use super::{El, Name, Page, Setup, Site, Test, cell, grid::header, mx, press_button, stored_session, us};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("import: turns the header row into data when unchecked", import_header_row),
    ("import: reads the file again with another decimal separator", import_decimal),
    ("import: offers the sheets of a workbook, and no text options", import_sheets),
    ("import: asks where to put the data only when the worksheet has some", import_where),
    ("import: has nothing to import from a blank file", import_blank),
    ("report: lists the pieces with their defaults and previews the report", report_defaults),
    ("report: updates the preview and saves the choices as they change", report_choices),
    ("report: says so and disables downloads when nothing is ticked", report_nothing),
    ("report: downloads the whole report as PDF, HTML and Markdown", report_downloads),
    ("report: downloads one piece at a time", report_pieces),
    ("report: downloads everything as a ZIP with the project file", report_zip),
];

/// Open File › Import data on this file and give back its dialog.
fn import(site: &Site, setup: Setup, name: &str, bytes: &[u8]) -> Result<(Page, El)> {
    let mut page = site.open(setup)?;
    page.find(None, "grid", Name::Is("Worksheet"))?;
    let path = page.file(name, bytes)?;
    page.menu(&["File", "Import data"])?;
    page.choose_files(&[path])?;
    let dialog = page.find(None, "dialog", Name::Is(&format!("Import data: {name}")))?;
    Ok((page, dialog))
}

fn preview_names(page: &mut Page, dialog: El) -> Result<Vec<String>> {
    let names = page.css(Some(dialog), "th.preview__name")?;
    page.texts(&names)
}

fn import_header_row(site: &Site) -> Result<()> {
    let (mut page, dialog) = import(site, mx(), "a.csv", b"Lot,Size\nA,1\nB,2\n")?;
    assert_eq!(preview_names(&mut page, dialog)?, ["Lot", "Size"]);
    let first = page.find(Some(dialog), "checkbox", Name::Is("First row has column names"))?;
    page.click(first)?;
    page.wait_for("3 rows", |page| Ok(page.text(dialog)?.contains("3 rows × 2 columns")))?;
    assert_eq!(preview_names(&mut page, dialog)?, ["", ""]);
    press_button(&mut page, Some(dialog), "Import")?;
    page.wait_for("the dialog to close", |page| Ok(page.query(None, "dialog", Name::Any)?.is_none()))?;
    page.wait_eq("Lot".to_owned(), |page| cell(page, 0, 0))?;
    assert_eq!([header(&mut page, -1, 0)?, cell(&mut page, 0, 1)?, cell(&mut page, 2, 1)?], ["", "Size", "2"]);
    page.no_errors()
}

fn import_decimal(site: &Site) -> Result<()> {
    // Semicolons separate the columns, so the comma is the decimal separator, whatever the region
    // (M4 review: "1,234" read as 1234 in an English region); the dialog reads it again on request.
    let (mut page, dialog) = import(site, mx(), "a.csv", b"x;y\n1,234;a\n5;b\n")?;
    page.find(Some(dialog), "cell", Name::Is("1.234"))?;
    let decimal = page.find(Some(dialog), "combobox", Name::Is("Decimal separator"))?;
    page.select(decimal, ".")?;
    page.find(Some(dialog), "cell", Name::Is("1234"))?;
    // Tabs say nothing: three digits after a lone separator are a guess, and the dialog says so.
    let (mut page, dialog) = import(site, mx(), "b.txt", b"x\ty\n1,234\ta\n5\tb\n")?;
    let note = page.css_one(Some(dialog), "[role='note']")?.ok_or("no note that the decimal separator is a guess")?;
    assert!(page.text(note)?.contains("three digits after its separator"));
    page.no_errors()
}

/// A workbook with two sheets, "Line 1" (Width 4.2) and "Line 2" (Height 7.5), from the app's own
/// writer: its one sheet's files, with a second sheet beside it.
fn two_sheets() -> Result<Vec<u8>> {
    let sheet = |name: &str, value: f64| -> Result<Worksheet> {
        serde_json::from_value(json!({ "columns": [{ "name": name, "type": "numeric", "values": [value] }] }))
            .map_err(|error| error.to_string())
    };
    let first = xlsx_files(&sheet("Width", 4.2)?);
    let second = xlsx_files(&sheet("Height", 7.5)?);
    let file = |files: &[(&'static str, String)], path: &str| {
        files.iter().find(|(name, _)| *name == path).map(|(_, text)| text.clone()).unwrap_or_default()
    };
    let mut files: Vec<(String, String)> = Vec::new();
    for (path, text) in &first {
        let text = match *path {
            "[Content_Types].xml" => text.replace(
                "</Types>",
                r#"<Override ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml" PartName="/xl/worksheets/sheet2.xml"/></Types>"#,
            ),
            "xl/_rels/workbook.xml.rels" => text.replace(
                "</Relationships>",
                r#"<Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/></Relationships>"#,
            ),
            "xl/workbook.xml" => text.replace(r#"name="Data"/>"#, r#"name="Line 1"/><sheet r:id="rId4" sheetId="2" name="Line 2"/>"#),
            // Each sheet's name is its first shared string; the second sheet's becomes the second.
            "xl/sharedStrings.xml" => text.replace("</sst>", "<si><t>Height</t></si></sst>"),
            _ => text.clone(),
        };
        files.push(((*path).to_owned(), text));
    }
    files.push((
        "xl/worksheets/sheet2.xml".to_owned(),
        file(&second, "xl/worksheets/sheet1.xml").replacen(r#"t="s"><v>0</v>"#, r#"t="s"><v>1</v>"#, 1),
    ));
    let entries: Vec<(&str, &[u8])> = files.iter().map(|(path, text)| (path.as_str(), text.as_bytes())).collect();
    Ok(zip(&entries))
}

fn import_sheets(site: &Site) -> Result<()> {
    let (mut page, dialog) = import(site, mx(), "lines.xlsx", &two_sheets()?)?;
    assert!(page.query(Some(dialog), "combobox", Name::Is("Delimiter"))?.is_none());
    assert_eq!(preview_names(&mut page, dialog)?, ["Width"]);
    let sheet = page.find(Some(dialog), "combobox", Name::Is("Sheet"))?;
    let value = page.call(sheet, "function(){return [...this.options].find((o)=>o.textContent==='Line 2').value}", &[])?;
    page.select(sheet, value.as_str().unwrap_or_default())?;
    page.wait_eq(vec!["Height".to_owned()], |page| preview_names(page, dialog))?;
    page.no_errors()
}

fn import_where(site: &Site) -> Result<()> {
    let setup = mx().worksheet(json!([{ "name": "Old", "type": "numeric", "values": [1] }]));
    let mut page = site.open(setup)?;
    page.wait_eq("Old".to_owned(), |page| header(page, -1, 0))?;
    let path = page.file("a.csv", b"a\n1\n")?;
    page.menu(&["File", "Import data"])?;
    page.choose_files(&[path])?;
    let dialog = page.find(None, "dialog", Name::Is("Import data: a.csv"))?;
    let replace = page.find(Some(dialog), "radio", Name::Is("Replace the worksheet"))?;
    assert_eq!(page.prop(replace, "checked")?, true);
    page.find(Some(dialog), "radio", Name::Is("Add after the current columns"))?;
    page.no_errors()
}

fn import_blank(site: &Site) -> Result<()> {
    let (mut page, dialog) = import(site, mx(), "blank.csv", b"\n\n")?;
    assert!(page.text(dialog)?.contains("This file has no data to import."));
    let button = page.find(Some(dialog), "button", Name::Is("Import"))?;
    assert_eq!(page.prop(button, "disabled")?, true);
    assert!(page.query(Some(dialog), "radio", Name::Is("Replace the worksheet"))?.is_none());
    page.no_errors()
}

/// The Bore study's data and output, as if autosaved, with File › Report open.
fn report(site: &Site) -> Result<(Page, El)> {
    let at = "2026-12-02T15:30:00.000Z";
    let result = json!({
        "kind": "descriptive",
        "rows": [{ "name": "Bore", "decimals": 2, "stats": { "N": 5, "N*": 0, "Mean": 20.022, "SE Mean": 0.0086, "StDev": 0.0192, "Minimum": 20, "Q1": 20.005, "Median": 20.02, "Q3": 20.04, "Maximum": 20.05 } }],
    });
    let output = json!([
        { "id": "m1", "createdAt": at, "kind": "message", "title": { "en": "Import", "es": "Importar" }, "text": { "en": "Imported {name}.", "es": "Se importó {name}." }, "vars": { "name": "bore.csv" }, "tone": "info" },
        {
            "id": "a1", "createdAt": at, "author": "Ana", "kind": "analysis", "analysis": "stat.basic.descriptive",
            "title": { "en": "Descriptive statistics", "es": "Estadísticas descriptivas" },
            "code": "result = {}\n", "fileName": "descriptive.py", "status": { "state": "done", "result": result },
        },
        { "id": "n1", "createdAt": at, "author": "Luis", "kind": "note", "text": "Bore is centred." },
    ]);
    let session = json!({ "savedAt": 1, "value": { "info": { "title": "Bore study", "description": "" }, "output": output, "report": { "toggled": [], "paper": "auto" } } });
    let setup = us()
        .worksheet(json!([{ "name": "Bore", "type": "numeric", "values": [20.01, 20.03, 20.02, 20.05, 20] }]))
        .store("statlab.sessionBackup", &session.to_string())
        .store("statlab.author", "Ana");
    let mut page = site.open(setup)?;
    let log = page.find(None, "log", Name::Is("Output"))?;
    page.wait_for("the note", |page| Ok(page.text(log)?.contains("Bore is centred.")))?;
    page.menu(&["File", "Report"])?;
    let dialog = page.find(None, "dialog", Name::Is("Report"))?;
    Ok((page, dialog))
}

fn preview(page: &mut Page) -> Result<String> {
    let frame = page.css_one(None, "iframe[title='Report preview']")?.ok_or("no report preview")?;
    Ok(page.attr(frame, "srcdoc")?.unwrap_or_default())
}

fn checked(page: &mut Page, dialog: El, name: Name) -> Result<bool> {
    let el = page.find(Some(dialog), "checkbox", name)?;
    Ok(page.prop(el, "checked")? == json!(true))
}

fn tick(page: &mut Page, dialog: El, name: Name) -> Result<()> {
    let el = page.find(Some(dialog), "checkbox", name)?;
    page.click(el)
}

/// The report settings the session last stored.
fn stored_report(page: &mut Page) -> Result<Value> {
    let text = stored_session(page)?;
    let record: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let value = match &record["value"] {
        Value::String(text) => serde_json::from_str(text).unwrap_or(Value::Null),
        value => value.clone(),
    };
    Ok(value["report"].clone())
}

fn report_defaults(site: &Site) -> Result<()> {
    let (mut page, dialog) = report(site)?;
    assert!(checked(&mut page, dialog, Name::Starts("Cover"))?);
    assert!(checked(&mut page, dialog, Name::Starts("Data (1 column, 5 rows)"))?);
    assert!(!checked(&mut page, dialog, Name::Starts("Import: Imported bore.csv"))?);
    assert!(checked(&mut page, dialog, Name::Is("Descriptive statistics"))?);
    assert!(!checked(&mut page, dialog, Name::Is("Python code"))?);
    assert!(checked(&mut page, dialog, Name::Starts("Note: Bore is centred"))?);
    let html = preview(&mut page)?;
    assert!(html.contains("<h1>Bore study</h1>"));
    assert!(!html.contains("Python code"));
    page.no_errors()
}

fn report_choices(site: &Site) -> Result<()> {
    let (mut page, dialog) = report(site)?;
    tick(&mut page, dialog, Name::Is("Python code"))?;
    page.wait_eq(json!({ "toggled": ["a1#code"], "paper": "auto" }), stored_report)?;
    page.wait_for("the code in the preview", |page| Ok(preview(page)?.contains("<pre><code>result = {}")))?;

    tick(&mut page, dialog, Name::Is("Descriptive statistics"))?;
    let table = page.find(Some(dialog), "checkbox", Name::Is("Table"))?;
    page.wait_eq(json!(true), |page| page.prop(table, "disabled"))?;
    page.wait_for("the analysis to leave the preview", |page| Ok(!preview(page)?.contains("Descriptive statistics")))?;

    let paper = page.find(Some(dialog), "combobox", Name::Is("Paper size (PDF and printing)"))?;
    page.select(paper, "a4")?;
    page.wait_for("A4 in the preview", |page| Ok(preview(page)?.contains("size: A4;")))?;

    press_button(&mut page, Some(dialog), "Back to the defaults")?;
    page.wait_eq(json!({ "toggled": [], "paper": "a4" }), stored_report)?;
    assert!(checked(&mut page, dialog, Name::Is("Descriptive statistics"))?);
    page.no_errors()
}

fn report_nothing(site: &Site) -> Result<()> {
    let (mut page, dialog) = report(site)?;
    for name in [Name::Starts("Cover"), Name::Starts("Data"), Name::Is("Descriptive statistics"), Name::Starts("Note")] {
        tick(&mut page, dialog, name)?;
    }
    page.wait_for("the empty preview", |page| Ok(preview(page)?.contains("Nothing is ticked yet")))?;
    let pdf = page.find(Some(dialog), "button", Name::Is("PDF"))?;
    assert_eq!(page.prop(pdf, "disabled")?, true);
    page.no_errors()
}

/// Press a download button and take the file it saves.
fn download(page: &mut Page, dialog: El, button: &str) -> Result<(String, Vec<u8>)> {
    press_button(page, Some(dialog), button)?;
    page.download()
}

fn report_downloads(site: &Site) -> Result<()> {
    let (mut page, dialog) = report(site)?;
    let (name, pdf) = download(&mut page, dialog, "PDF")?;
    assert_eq!(name, "bore-study.pdf");
    assert!(pdf.starts_with(b"%PDF-1.7"));
    let (name, html) = download(&mut page, dialog, "Web page (HTML)")?;
    assert_eq!(name, "bore-study.html");
    assert!(String::from_utf8_lossy(&html).contains("<h1>Bore study</h1>"));
    let (name, markdown) = download(&mut page, dialog, "Markdown")?;
    assert_eq!(name, "bore-study.md");
    assert!(String::from_utf8_lossy(&markdown).contains("# Bore study"));
    let status = page.find(Some(dialog), "status", Name::Any)?;
    page.wait_eq("Downloaded bore-study.md.".to_owned(), |page| page.text(status))?;
    page.no_errors()
}

fn report_pieces(site: &Site) -> Result<()> {
    let (mut page, dialog) = report(site)?;
    let (name, csv) = download(&mut page, dialog, "Download the table of Descriptive statistics as CSV")?;
    assert_eq!(name, "01-descriptive-statistics.csv");
    assert!(String::from_utf8_lossy(&csv).contains("Variable,N,N*,Mean"));
    let (name, svg) = download(&mut page, dialog, "Download Summary plot (Descriptive statistics) as SVG")?;
    assert_eq!(name, "01-descriptive-statistics.svg");
    assert!(String::from_utf8_lossy(&svg).contains(r#"<svg xmlns="http://www.w3.org/2000/svg""#));
    let (name, python) = download(&mut page, dialog, "Download the Python code of Descriptive statistics as .py")?;
    assert_eq!(name, "01-descriptive-statistics.py");
    assert_eq!(python, b"result = {}\n");
    let (name, notebook) = download(&mut page, dialog, "Download the Python code of Descriptive statistics as .ipynb")?;
    assert_eq!(name, "01-descriptive-statistics.ipynb");
    let notebook: Value = serde_json::from_slice(&notebook).map_err(|error| error.to_string())?;
    let sources: Vec<String> = notebook["cells"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|cell| cell["source"].as_array().into_iter().flatten().filter_map(Value::as_str).collect())
        .collect();
    assert_eq!(sources.len(), 3);
    assert!(sources[0].starts_with("# Descriptive statistics\n"));
    assert_eq!(sources[1..], ["result = {}\n", "result"]);
    let (name, _) = download(&mut page, dialog, "Download the data as CSV")?;
    assert_eq!(name, "bore-study-data.csv");
    page.no_errors()
}

fn report_zip(site: &Site) -> Result<()> {
    let (mut page, dialog) = report(site)?;
    let (name, bytes) = download(&mut page, dialog, "Everything (ZIP)")?;
    assert_eq!(name, "bore-study.zip");
    let names: Vec<String> = statlab_data::files::zip::unzip(&bytes)?.into_iter().map(|(name, _)| name).collect();
    for name in [
        "report.pdf",
        "report.html",
        "report.md",
        "graphs/01-descriptive-statistics.svg",
        "tables/01-descriptive-statistics.csv",
        "code/01-descriptive-statistics.py",
        "code/notebook.ipynb",
        "data/data.csv",
        // The project file, named as File › Save project names it.
        "Bore study.statlab",
    ] {
        assert!(names.iter().any(|entry| entry.ends_with(name)), "{name} not in {names:?}");
    }
    page.no_errors()
}
