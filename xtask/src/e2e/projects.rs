//! The File menu's project flows (v1's src/files/fileFlows.test.ts): importing, opening, saving and
//! exporting with real files and downloads, unsaved changes, notes, and sharing a project.

use serde_json::{Value, json};
use statlab_data::files::project::{ProjectContent, project_to_json};
use statlab_data::files::xlsx::parse_iso_date;
use statlab_data::json;
use statlab_data::worksheet::Worksheet;

use super::{El, Name, Page, Site, Test, cell, cell_el, entries, grid::header, last_entry, mx, output};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("file: imports a semicolon CSV from Spanish-language Excel, detecting its layout", imports_spanish_csv),
    ("file: lets the import be cancelled", cancels_import),
    ("file: saves the project as a download where the browser cannot save over files", saves_download),
    ("file: drops accents from a download's name, the spacing ones too", download_name),
    ("file: saves with Ctrl+S", saves_with_ctrl_s),
    ("file: opens a project, then marks unsaved changes after an edit", marks_unsaved),
    ("file: stays saved after Ctrl+Z with nothing to undo", stays_saved),
    ("file: reports a file that is not a project", not_a_project),
    ("file: explains what to do with an old .xls file", old_xls),
    ("file: exports CSV in the regional convention, readable by Excel", exports_csv),
    ("file: refuses to export an empty worksheet", refuses_empty_export),
    ("file: opens the import dialog for a file dropped on the worksheet", drops_file),
    ("sharing: opens a coworker's project with its results, notes and who saved it", opens_coworkers),
    ("sharing: saves notes signed by their author with the project", saves_notes),
    ("sharing: edits a note", edits_note),
    ("sharing: removes an entry and puts it back with Undo", removes_entry),
    ("sharing: downloads a copy to share without changing where Save writes", downloads_copy),
    ("sharing: asks before an open replaces unsaved work, and can be cancelled", asks_before_open),
    ("sharing: saves first when asked, then opens", saves_then_opens),
    ("sharing: starts a new project with empty output after asking", new_project),
    ("sharing: keeps the project title and the user's name from Project details", keeps_details),
    ("sharing: builds a report and keeps its choices in the project file", keeps_report_choices),
];

/// "Diámetro;Línea" with decimal commas, in Windows-1252, as Spanish-language Excel saves it.
fn spanish_csv() -> Vec<u8> {
    "Diámetro;Línea\r\n10,02;A\r\n10,05;B\r\n".chars().map(|c| u8::try_from(u32::from(c)).unwrap_or(b'?')).collect()
}

/// A project file as another computer would have saved it.
pub(super) fn project_file(columns: Value, output: Value, saved_by: &str, title: &str) -> Result<String> {
    let worksheet: Worksheet = serde_json::from_value(json!({ "columns": columns })).map_err(|error| error.to_string())?;
    let parse = |value: Value| json::parse(&value.to_string());
    let content = ProjectContent {
        worksheet,
        info: parse(json!({ "title": title, "description": "" }))?,
        output: parse(output)?,
        report: parse(json!({ "toggled": [], "paper": "auto" }))?,
        workspace: json::Js::Null,
        plant_floor: json::Js::Null,
    };
    project_to_json(&content, parse_iso_date("2026-12-01T15:30:00.000Z"), saved_by, "test")
}

fn open(site: &Site, author: &str) -> Result<Page> {
    let setup = if author.is_empty() { mx() } else { mx().store("statlab.author", author) };
    let mut page = site.open(setup)?;
    page.find(None, "grid", Name::Is("Worksheet"))?;
    Ok(page)
}

/// Choose a File menu command that asks for a file, and give it this one.
fn choose_file(page: &mut Page, path: &[&str], name: &str, bytes: &[u8]) -> Result<()> {
    let file = page.file(name, bytes)?;
    page.menu(path)?;
    page.choose_files(&[file])
}

/// File › Save project (not Save project as).
fn save_project(page: &mut Page) -> Result<()> {
    page.menu(&["File"])?;
    let item = page.find(None, "menuitem", Name::Is("Save project"))?;
    page.click(item)
}

fn wait_last_entry(page: &mut Page, text: &str) -> Result<()> {
    page.wait_for(&format!("an entry with {text:?}"), |page| Ok(last_entry(page)?.contains(text)))
}

fn title(page: &mut Page) -> Result<String> {
    Ok(page.eval("document.title")?.as_str().unwrap_or_default().to_owned())
}

fn import_spanish_csv(page: &mut Page) -> Result<()> {
    choose_file(page, &["File", "Import data"], "medidas.csv", &spanish_csv())?;
    let dialog = page.find(None, "dialog", Name::Is("Import data: medidas.csv"))?;
    let button = page.find(Some(dialog), "button", Name::Is("Import"))?;
    page.click(button)?;
    page.wait_eq("Diámetro".to_owned(), |page| header(page, -1, 0))
}

/// A downloaded project, read as JSON.
fn download_project(page: &mut Page) -> Result<(String, Value)> {
    let (name, bytes) = page.download()?;
    let project = serde_json::from_slice(&bytes).map_err(|error| format!("{name}: {error}"))?;
    Ok((name, project))
}

fn imports_spanish_csv(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    choose_file(&mut page, &["File", "Import data"], "medidas.csv", &spanish_csv())?;
    let dialog = page.find(None, "dialog", Name::Is("Import data: medidas.csv"))?;
    let delimiter = page.find(Some(dialog), "combobox", Name::Is("Delimiter"))?;
    assert_eq!(page.prop(delimiter, "value")?, ";");
    let decimal = page.find(Some(dialog), "combobox", Name::Is("Decimal separator"))?;
    assert_eq!(page.prop(decimal, "value")?, ",");
    let first = page.find(Some(dialog), "checkbox", Name::Is("First row has column names"))?;
    assert_eq!(page.prop(first, "checked")?, true);
    assert!(page.text(dialog)?.contains("2 rows × 2 columns"));
    // Windows-1252 accents decoded, and the preview shows names and values as the worksheet will.
    page.find(Some(dialog), "columnheader", Name::Is("Diámetro"))?;
    page.find(Some(dialog), "cell", Name::Is("10.02"))?;
    let button = page.find(Some(dialog), "button", Name::Is("Import"))?;
    page.click(button)?;
    page.wait_eq("Diámetro".to_owned(), |page| header(page, -1, 0))?;
    assert!(page.query(None, "dialog", Name::Any)?.is_none());
    assert_eq!([header(&mut page, -1, 1)?, cell(&mut page, 0, 0)?, cell(&mut page, 1, 1)?], ["Línea", "10.02", "B"]);
    wait_last_entry(&mut page, "Imported medidas.csv: 2 columns, 2 rows.")?;
    page.no_errors()
}

fn cancels_import(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    choose_file(&mut page, &["File", "Import data"], "medidas.csv", &spanish_csv())?;
    let dialog = page.find(None, "dialog", Name::Any)?;
    let cancel = page.find(Some(dialog), "button", Name::Is("Cancel"))?;
    page.click(cancel)?;
    page.wait_for("the dialog to close", |page| Ok(page.query(None, "dialog", Name::Any)?.is_none()))?;
    assert_eq!(header(&mut page, -1, 0)?, "");
    page.no_errors()
}

fn column_names(project: &Value) -> Vec<String> {
    project["worksheet"]["columns"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|column| column["name"].as_str().map(str::to_owned))
        .collect()
}

fn saves_download(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    import_spanish_csv(&mut page)?;
    save_project(&mut page)?;
    let (name, project) = download_project(&mut page)?;
    assert_eq!(name, "Untitled.statlab");
    assert_eq!(column_names(&project), ["Diámetro", "Línea"]);
    wait_last_entry(&mut page, "Saved Untitled.statlab to your downloads folder.")?;
    assert!(page.eval("document.body.textContent")?.as_str().unwrap_or_default().contains("Untitled.statlab"));
    assert_eq!(title(&mut page)?, "Untitled.statlab — StatLab SPC");
    page.no_errors()
}

fn download_name(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    let name = "Línea ^3`´·¸ \u{02c6}x \u{0483}線.statlab";
    let file = project_file(json!([{ "name": "W", "type": "numeric", "values": [1] }]), json!([]), "", "")?;
    choose_file(&mut page, &["File", "Open project"], name, file.as_bytes())?;
    wait_last_entry(&mut page, "Opened")?;
    save_project(&mut page)?;
    let (saved, _) = page.download()?;
    assert_eq!(saved, "Linea 3 x _.statlab");
    page.no_errors()
}

fn saves_with_ctrl_s(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    page.press("Control+s")?;
    let (name, _) = page.download()?;
    assert_eq!(name, "Untitled.statlab");
    page.no_errors()
}

fn open_line_3(page: &mut Page, columns: Value) -> Result<()> {
    let file = project_file(columns, json!([]), "", "")?;
    choose_file(page, &["File", "Open project"], "line-3.statlab", file.as_bytes())?;
    page.wait_eq("line-3.statlab — StatLab SPC".to_owned(), title)
}

fn marks_unsaved(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    open_line_3(
        &mut page,
        json!([
            { "name": "Width", "type": "numeric", "values": [4.2, 4.4, 4.1] },
            { "name": "Line", "type": "text", "values": ["A", "B", "A"] },
        ]),
    )?;
    wait_last_entry(&mut page, "Opened line-3.statlab: 2 columns, 3 rows and 0 items of output.")?;
    page.wait_eq("Width".to_owned(), |page| header(page, -1, 0))?;
    assert_eq!(cell(&mut page, 2, 0)?, "4.1");

    let below = cell_el(&mut page, 3, 0)?;
    page.click(below)?;
    page.type_text("4.3\n")?;
    page.wait_eq("• line-3.statlab — StatLab SPC".to_owned(), title)?;
    assert!(page.eval("document.body.textContent")?.as_str().unwrap_or_default().contains("unsaved changes"));

    // Undoing back to what was opened is no longer a change, as in v1; redoing is again.
    page.press("Control+z")?;
    page.wait_eq("line-3.statlab — StatLab SPC".to_owned(), title)?;
    page.press("Control+y")?;
    page.wait_eq("• line-3.statlab — StatLab SPC".to_owned(), title)?;
    page.no_errors()
}

fn stays_saved(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    open_line_3(&mut page, json!([{ "name": "Width", "type": "numeric", "values": [4.2] }]))?;
    page.press("Control+z")?;
    page.press("Control+y")?;
    page.settle()?;
    assert_eq!(title(&mut page)?, "line-3.statlab — StatLab SPC");
    page.no_errors()
}

fn not_a_project(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    choose_file(&mut page, &["File", "Open project"], "notes.statlab", br#"{"hello":"world"}"#)?;
    wait_last_entry(&mut page, "notes.statlab is not a StatLab project file.")?;
    page.no_errors()
}

fn old_xls(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    choose_file(&mut page, &["File", "Import data"], "old.xls", &[0xd0, 0xcf, 0x11, 0xe0])?;
    wait_last_entry(&mut page, "old.xls is an old Excel file (.xls)")?;
    page.no_errors()
}

fn exports_csv(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    import_spanish_csv(&mut page)?;
    page.menu(&["File", "Export data", "CSV file"])?;
    let (name, bytes) = page.download()?;
    assert_eq!(name, "Untitled.csv");
    // A UTF-8 byte-order mark, for Excel.
    assert_eq!(bytes[..3], [0xef, 0xbb, 0xbf]);
    assert_eq!(String::from_utf8_lossy(&bytes[3..]), "Diámetro,Línea\r\n10.02,A\r\n10.05,B\r\n");
    page.no_errors()
}

fn refuses_empty_export(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    page.menu(&["File", "Export data", "Excel workbook (.xlsx)"])?;
    wait_last_entry(&mut page, "The worksheet is empty")?;
    page.settle()?;
    assert!(page.download_count() == 0);
    page.no_errors()
}

fn drops_file(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    let pane = page.find(None, "region", Name::Is("Worksheet"))?;
    let bytes: Vec<Value> = spanish_csv().into_iter().map(Value::from).collect();
    page.call(
        pane,
        "function(bytes){const data=new DataTransfer();data.items.add(new File([Uint8Array.from(bytes)],'medidas.csv',{type:'text/csv'}));\
         window.e2eDrop=data;this.dispatchEvent(new DragEvent('dragover',{bubbles:true,cancelable:true,dataTransfer:data}))}",
        &[Value::Array(bytes)],
    )?;
    page.wait_for("the drop hint", |page| {
        Ok(page.eval("document.body.textContent")?.as_str().unwrap_or_default().contains("Drop the file to open or import it"))
    })?;
    page.call(
        pane,
        "function(){this.dispatchEvent(new DragEvent('drop',{bubbles:true,cancelable:true,dataTransfer:window.e2eDrop}))}",
        &[],
    )?;
    page.find(None, "dialog", Name::Is("Import data: medidas.csv"))?;
    page.no_errors()
}

fn coworker_output() -> Value {
    json!([
        {
            "id": "e-1", "createdAt": "2026-12-01T15:00:00.000Z", "author": "Luis", "kind": "analysis",
            "analysis": "stat.basic.descriptive", "title": { "en": "Descriptive statistics", "es": "Estadísticas descriptivas" },
            "code": "print(1)", "fileName": "descriptive_statistics.py",
            "status": { "state": "done", "result": { "kind": "descriptive", "rows": [{ "name": "Bore", "decimals": 2,
                "stats": { "N": 2, "N*": 0, "Mean": 20.015, "SE Mean": 0.005, "StDev": 0.00707, "Minimum": 20.01, "Q1": 20.01, "Median": 20.015, "Q3": 20.02, "Maximum": 20.02 } }] } },
        },
        { "id": "e-2", "createdAt": "2026-12-01T15:10:00.000Z", "author": "Luis", "kind": "note", "text": "Ana, can you check the gauge?" },
    ])
}

fn bore(saved_by: &str) -> Result<String> {
    project_file(json!([{ "name": "Bore", "type": "numeric", "values": [20.01, 20.02] }]), coworker_output(), saved_by, "")
}

fn add_note(page: &mut Page, text: &str) -> Result<()> {
    let add = page.find(None, "button", Name::Is("Add note"))?;
    page.click(add)?;
    let field = page.find(None, "textbox", Name::Is("Note text"))?;
    page.click(field)?;
    page.type_text(text)?;
    let save = page.find(None, "button", Name::Is("Save note"))?;
    page.click(save)?;
    wait_last_entry(page, text)
}

fn opens_coworkers(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    choose_file(&mut page, &["File", "Open project"], "bore.statlab", bore("Luis")?.as_bytes())?;
    wait_last_entry(&mut page, ": 1 columns, 2 rows and 2 items of output.")?;
    assert!(last_entry(&mut page)?.contains("Opened bore.statlab, last saved by Luis on "));
    let list = entries(&mut page)?;
    assert!(page.text(list[0])?.contains("Descriptive statistics"));
    // The result's tables load with the first result shown: the mean and the median.
    page.wait_eq(2, |page| Ok(page.all(Some(list[0]), "cell", Name::Is("20.0150"))?.len()))?;
    assert!(page.text(list[0])?.contains("by Luis"));
    assert!(page.text(list[1])?.contains("Ana, can you check the gauge?"));
    page.no_errors()
}

fn saves_notes(site: &Site) -> Result<()> {
    let mut page = open(site, "Ana")?;
    add_note(&mut page, "Gauge checked: OK.")?;
    assert!(last_entry(&mut page)?.contains("by Ana"));
    save_project(&mut page)?;
    let (_, project) = download_project(&mut page)?;
    assert_eq!(project["savedBy"], "Ana");
    // The "Saved" message is about this session only.
    let output = project["output"].as_array().cloned().unwrap_or_default();
    assert_eq!(output.len(), 1);
    assert_eq!(
        [&output[0]["kind"], &output[0]["text"], &output[0]["author"]],
        [&json!("note"), &json!("Gauge checked: OK."), &json!("Ana")]
    );
    page.no_errors()
}

fn edits_note(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    add_note(&mut page, "First try")?;
    let log = output(&mut page)?;
    let edit = page.find(Some(log), "button", Name::Is("Edit"))?;
    page.click(edit)?;
    let field = page.find(None, "textbox", Name::Is("Note text"))?;
    page.fill(field, "Second try")?;
    page.press("Control+Enter")?;
    wait_last_entry(&mut page, "Second try")?;
    assert!(last_entry(&mut page)?.contains("edited"));
    page.no_errors()
}

fn removes_entry(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    add_note(&mut page, "Keep me")?;
    let remove = page.find(None, "button", Name::Is("Remove “Note” from the output"))?;
    page.click(remove)?;
    page.wait_eq(0, |page| Ok(entries(page)?.len()))?;
    assert!(page.eval("document.body.textContent")?.as_str().unwrap_or_default().contains("Removed 1 item from the output."));
    let undo = page.find(None, "button", Name::Is("Undo"))?;
    page.wait_eq(true, |page| page.focused(undo))?;
    page.click(undo)?;
    wait_last_entry(&mut page, "Keep me")?;
    page.no_errors()
}

fn kinds(project: &Value) -> Vec<String> {
    project["output"].as_array().into_iter().flatten().filter_map(|entry| entry["kind"].as_str().map(str::to_owned)).collect()
}

fn downloads_copy(site: &Site) -> Result<()> {
    let mut page = open(site, "Ana")?;
    add_note(&mut page, "For Luis")?;
    page.menu(&["File", "Download a copy to share"])?;
    let (name, copy) = download_project(&mut page)?;
    assert_eq!(name, "Untitled.statlab");
    assert_eq!(kinds(&copy), ["note"]);
    wait_last_entry(&mut page, "Send it to a coworker")?;
    // Still an unsaved, untitled project.
    assert_eq!(title(&mut page)?, "StatLab SPC");
    page.no_errors()
}

fn save_prompt(page: &mut Page) -> Result<El> {
    page.find(None, "dialog", Name::Is("Save your changes?"))
}

fn asks_before_open(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    add_note(&mut page, "Unsaved thoughts")?;
    // The file is chosen first, then the prompt asks about the work it would replace.
    let bore = bore("Luis")?;
    choose_file(&mut page, &["File", "Open project"], "bore.statlab", bore.as_bytes())?;
    let prompt = save_prompt(&mut page)?;
    assert!(page.text(prompt)?.contains("Save the work in Untitled.statlab first?"));
    let cancel = page.find(Some(prompt), "button", Name::Is("Cancel"))?;
    page.click(cancel)?;
    page.wait_for("the prompt to close", |page| Ok(page.query(None, "dialog", Name::Any)?.is_none()))?;
    assert!(last_entry(&mut page)?.contains("Unsaved thoughts"));

    choose_file(&mut page, &["File", "Open project"], "bore.statlab", bore.as_bytes())?;
    let prompt = save_prompt(&mut page)?;
    let dont = page.find(Some(prompt), "button", Name::Is("Don’t save"))?;
    page.click(dont)?;
    wait_last_entry(&mut page, "Opened bore.statlab")?;
    let log = output(&mut page)?;
    assert!(!page.text(log)?.contains("Unsaved thoughts"));
    page.no_errors()
}

fn saves_then_opens(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    add_note(&mut page, "Worth keeping")?;
    choose_file(&mut page, &["File", "Open project"], "bore.statlab", bore("")?.as_bytes())?;
    let prompt = save_prompt(&mut page)?;
    let save = page.find(Some(prompt), "button", Name::Is("Save"))?;
    page.click(save)?;
    let (_, saved) = download_project(&mut page)?;
    wait_last_entry(&mut page, "Opened bore.statlab")?;
    let notes: Vec<&str> = saved["output"].as_array().into_iter().flatten().filter_map(|entry| entry["text"].as_str()).collect();
    assert_eq!(notes, ["Worth keeping"]);
    page.no_errors()
}

fn new_project(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    add_note(&mut page, "Old project")?;
    page.menu(&["File", "New project"])?;
    let prompt = save_prompt(&mut page)?;
    let dont = page.find(Some(prompt), "button", Name::Is("Don’t save"))?;
    page.click(dont)?;
    wait_last_entry(&mut page, "Started a new project")?;
    let log = output(&mut page)?;
    assert!(!page.text(log)?.contains("Old project"));
    page.no_errors()
}

fn keeps_details(site: &Site) -> Result<()> {
    let mut page = open(site, "")?;
    page.menu(&["File", "Project details"])?;
    let dialog = page.find(None, "dialog", Name::Is("Project details"))?;
    let title_field = page.find(Some(dialog), "textbox", Name::Is("Project title"))?;
    page.click(title_field)?;
    page.type_text("Line 3 bore study")?;
    let name = page.find(Some(dialog), "textbox", Name::Is("Your name"))?;
    page.click(name)?;
    page.type_text("Ana")?;
    let save = page.find(Some(dialog), "button", Name::Is("Save details"))?;
    page.click(save)?;
    page.wait_eq(json!("Ana"), |page| page.eval("localStorage.getItem('statlab.author')"))?;
    save_project(&mut page)?;
    let (_, project) = download_project(&mut page)?;
    assert_eq!([&project["info"]["title"], &project["savedBy"]], [&json!("Line 3 bore study"), &json!("Ana")]);
    page.no_errors()
}

fn keeps_report_choices(site: &Site) -> Result<()> {
    let mut page = open(site, "Ana")?;
    add_note(&mut page, "Bore is centred")?;
    page.menu(&["File", "Report"])?;
    let dialog = page.find(None, "dialog", Name::Is("Report"))?;
    let frame = page.css_one(None, "iframe[title='Report preview']")?.ok_or("no report preview")?;
    page.wait_for("the note in the preview", |page| Ok(page.attr(frame, "srcdoc")?.unwrap_or_default().contains("Bore is centred")))?;
    let cover = page.find(Some(dialog), "checkbox", Name::Starts("Cover"))?;
    page.click(cover)?;
    let close = page.find(Some(dialog), "button", Name::Is("Close"))?;
    page.click(close)?;
    page.menu(&["File", "Download a copy to share"])?;
    let (_, copy) = download_project(&mut page)?;
    assert_eq!(copy["report"], json!({ "toggled": ["cover"], "paper": "auto" }));
    page.no_errors()
}
