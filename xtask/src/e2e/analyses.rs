//! Stat › Basic Statistics, Control Charts and Capability analysis in the app, run in the engine's
//! worker (v1's src/analyses/descriptive.app.test.ts, controlCharts.app.test.ts and
//! capability.app.test.ts, which answered for the engine; here the engine answers itself).

use serde_json::{Value, json};

use super::{
    El, Name, Page, Site, Test, cell, cell_el, entries, finished_entry, last_call, mx, open_dialog, output, press_button, requests, rows,
    type_into,
};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("descriptive: opens without asking the engine, offering only numeric columns", descriptive_opens),
    ("descriptive: runs in the engine and shows the statistics and the Python", descriptive_runs),
    ("descriptive: says what the results mean and links to the lesson", descriptive_reads),
    ("descriptive: starts from the selected columns", descriptive_from_selection),
    ("descriptive: a result removed while it runs and put back with Undo shows its result", descriptive_removed_while_running),
    ("descriptive: says what went wrong when the engine reports an error", descriptive_error),
    ("control charts: offer the tests, with test 1 chosen, and check the known values", imr_dialog),
    ("control charts: run the chart and show the limits and the graph", imr_runs),
    ("capability: asks for a column, a subgroup size and a limit, in order", capability_dialog),
    ("capability: runs and shows the indices, the PPM and the histogram", capability_runs),
    ("capability: says what went wrong when the engine reports an error", capability_error),
];

fn descriptive_sheet() -> Value {
    json!([
        { "name": "Diameter", "type": "numeric", "values": [10.2, 9.8, null, 10] },
        { "name": "Line", "type": "text", "values": ["A", "B", "A", "B"] },
        { "name": "Width", "type": "numeric", "values": [4, 5] },
    ])
}

fn open_descriptive(site: &Site) -> Result<(Page, El)> {
    let mut page = site.open(mx().worksheet(descriptive_sheet()))?;
    page.wait_eq("10.2".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "Descriptive statistics"], "Descriptive statistics")?;
    Ok((page, dialog))
}

fn descriptive_opens(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_descriptive(site)?;
    assert!(requests(&mut page)?.is_empty());
    let list = page.find(Some(dialog), "listbox", Name::Is("Variables"))?;
    assert_eq!(page.names(Some(list), "option")?, ["C1 Diameter", "C3 Width"]);
    // The worksheet's selection starts in C1, so the dialog starts with it.
    assert_eq!(page.selected(list)?, ["C1 Diameter"]);
    page.pick_options(list, &["C1 Diameter"], false)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    // The footer links to the lesson and to the formulas, each in a new tab.
    let mut links = Vec::new();
    for link in page.all(Some(dialog), "link", Name::Any)? {
        links.push([page.text(link)?, page.attr(link, "href")?.unwrap_or_default(), page.attr(link, "target")?.unwrap_or_default()]);
    }
    assert_eq!(
        links,
        [
            ["Learn about this tool (opens in a new tab)", "/learn/descriptive-statistics/", "_blank"],
            ["Formulas (opens in a new tab)", "/learn/formulas/#descriptive-statistics", "_blank"],
        ]
    );
    page.no_errors()
}

/// The result arrived while the entry was removed; Undo puts back the finished result, where it put
/// back "Calculating…" for good (M4 review).
fn descriptive_removed_while_running(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_descriptive(site)?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Variables"))?;
    page.pick_options(list, &["C1 Diameter"], true)?;
    page.eval("e2e.hold = true")?;
    press_button(&mut page, Some(dialog), "OK")?;
    page.wait_for("the dialog to close", |page| Ok(page.query(None, "dialog", Name::Any)?.is_none()))?;
    let entry = page.wait_eq(1, |page| Ok(entries(page)?.len())).and_then(|()| Ok(entries(&mut page)?[0]))?;
    let remove = page.find(Some(entry), "button", Name::Starts("Remove"))?;
    page.click(remove)?;
    page.wait_eq(0, |page| Ok(entries(page)?.len()))?;
    page.eval("e2e.release()")?;
    page.wait_eq(1, |page| Ok(requests(page)?.len()))?;
    // Time for the engine to load and answer while the entry is gone.
    std::thread::sleep(std::time::Duration::from_millis(2000));
    press_button(&mut page, None, "Undo")?;
    let entry = finished_entry(&mut page)?;
    page.find(Some(entry), "table", Name::Any)?;
    page.no_errors()
}

fn descriptive_runs(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_descriptive(site)?;
    page.hold_clipboard();
    let list = page.find(Some(dialog), "listbox", Name::Is("Variables"))?;
    page.pick_options(list, &["C1 Diameter"], true)?;
    // The engine waits, so the entry shows it is busy.
    page.eval("e2e.hold = true")?;
    press_button(&mut page, Some(dialog), "OK")?;
    page.wait_for("the dialog to close", |page| Ok(page.query(None, "dialog", Name::Any)?.is_none()))?;
    let entry = page.wait_eq(1, |page| Ok(entries(page)?.len())).and_then(|()| Ok(entries(&mut page)?[0]))?;
    assert_eq!(page.attr(entry, "aria-busy")?.as_deref(), Some("true"));
    assert_eq!(
        last_call(&mut page)?,
        json!({ "command": "stat.basic.descriptive", "input": { "columns": [{ "name": "Diameter", "values": [10.2, 9.8, null, 10] }] } })
    );
    assert_eq!(requests(&mut page)?.len(), 1);
    page.eval("e2e.release()")?;
    let entry = finished_entry(&mut page)?;
    let table = page.find(Some(entry), "table", Name::Any)?;
    assert_eq!(
        page.names(Some(table), "columnheader")?,
        ["Variable", "N", "N*", "Mean", "SE Mean", "StDev", "Minimum", "Q1", "Median", "Q3", "Maximum"]
    );
    let row = page.all(Some(table), "row", Name::Any)?[1];
    let cells = page.all(Some(row), "cell", Name::Any)?;
    assert_eq!(page.texts(&cells)?, ["3", "1", "10.000", "0.115", "0.200", "9.800", "9.800", "10.000", "10.200", "10.200"]);
    let header = page.find(Some(row), "rowheader", Name::Any)?;
    assert_eq!(page.text(header)?, "Diameter");

    press_button(&mut page, Some(entry), "Show code")?;
    let code = page
        .find(Some(entry), "region", Name::Is("Python code"))
        .or_else(|_| page.css_one(Some(entry), "[aria-label='Python code']")?.ok_or_else(|| "no Python code".to_owned()))?;
    let code = page.text(code)?;
    assert!(code.contains("\"Diameter\": [\n        10.2, 9.8, nan, 10,\n    ],"), "{code}");
    press_button(&mut page, Some(entry), "Copy code")?;
    page.wait_eq(code, Page::clipboard)?;

    // The Rust: a program that runs the engine on the same input, and the engine's own source.
    let python = page.find(Some(entry), "button", Name::Is("Python"))?;
    assert_eq!(page.attr(python, "aria-pressed")?.as_deref(), Some("true"));
    press_button(&mut page, Some(entry), "Rust")?;
    let rust = page.css_one(Some(entry), "[aria-label='Rust code']")?.ok_or("no Rust code")?;
    let program = page.text(rust)?;
    assert!(program.contains("const COMMAND: &str = \"stat.basic.descriptive\";"), "{program}");
    assert!(program.contains(r##"const INPUT: &str = r#"{"columns":[{"name":"Diameter","values":[10.2,9.8,null,10]}]}"#;"##), "{program}");
    assert!(program.contains("statlab_engine::run(COMMAND, INPUT)"), "{program}");
    assert!(page.query(Some(entry), "button", Name::Is("Download notebook"))?.is_none());
    press_button(&mut page, Some(entry), "Copy code")?;
    page.wait_eq(program, Page::clipboard)?;
    press_button(&mut page, Some(entry), "Download main.rs")?;
    let (name, bytes) = page.download()?;
    assert_eq!(name, "main.rs");
    assert!(String::from_utf8_lossy(&bytes).contains("stat.basic.descriptive"));
    let files = page.css(Some(entry), "details.code__source summary")?;
    let names = page.texts(&files)?;
    assert_eq!(names[0], "statlab-engine/src/descriptive.rs", "{names:?}");
    assert!(names.contains(&"statlab-core/src/moments.rs".to_owned()), "{names:?}");
    page.click(files[0])?;
    page.wait_for("the engine's source", |page| {
        let block = page.css_one(Some(entry), "details.code__source pre")?;
        Ok(match block {
            Some(block) => page.text(block)?.contains("pub fn descriptive_statistics"),
            None => false,
        })
    })?;
    press_button(&mut page, Some(entry), "Python")?;
    assert!(page.css_one(Some(entry), "[aria-label='Python code']")?.is_some());
    page.no_errors()
}

fn descriptive_reads(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_descriptive(site)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    page.find(Some(entry), "table", Name::Any)?;
    // Open at first: In plain words, with the region's numbers; The details start closed.
    let details = page.css(Some(entry), "details")?;
    let mut plain = None;
    let mut reading = None;
    let mut glossary = None;
    for el in details {
        let summary = page.css_one(Some(el), "summary")?.ok_or("no summary")?;
        match page.text(summary)?.as_str() {
            "In plain words" => plain = Some(el),
            "The details" => reading = Some(el),
            "What each statistic means" => glossary = Some(el),
            _ => {}
        }
    }
    let plain = plain.ok_or("no plain words")?;
    assert_eq!(page.prop(plain, "open")?, true);
    let text = page.text(plain)?;
    assert!(text.contains("Diameter has 3 values") && text.contains("average is 10.000"), "{text}");
    let reading = reading.ok_or("no reading")?;
    assert_eq!(page.prop(reading, "open")?, false);
    let text = page.prop(reading, "textContent")?;
    let text = text.as_str().unwrap_or_default();
    assert!(text.contains("Diameter has 3 values. 1 empty cell was left out. The mean (average) is 10.000"), "{text}");
    assert!(text.contains("the t value for 2 degrees of freedom"), "{text}");
    // The glossary starts closed, and stays the way the reader leaves it for the next results.
    let glossary = glossary.ok_or("no glossary")?;
    assert_eq!(page.prop(glossary, "open")?, false);
    let summary = page.css_one(Some(glossary), "summary")?.ok_or("no summary")?;
    page.click(summary)?;
    page.wait_eq(json!(true), |page| page.prop(glossary, "open"))?;
    let definition = page.call(
        glossary,
        "function(){const t=[...this.querySelectorAll('dt')].find((d)=>d.textContent==='SE Mean');return t&&t.nextElementSibling.textContent}",
        &[],
    )?;
    assert!(definition.as_str().unwrap_or_default().starts_with("standard error of the mean"), "{definition}");
    page.wait_eq(json!("1"), |page| page.eval("localStorage.getItem('statlab.open.glossary')"))?;
    let plot = page.find(Some(entry), "img", Name::Starts("Summary plot of Diameter: minimum 9.800, Q1 9.800, median 10.000"))?;
    assert_eq!(page.tag(plot)?, "svg");
    let links = page.all(Some(entry), "link", Name::Ends("(opens in a new tab)"))?;
    assert_eq!(page.attr(links[0], "href")?.as_deref(), Some("/learn/descriptive-statistics/"));
    assert_eq!(page.attr(links[0], "target")?.as_deref(), Some("_blank"));
    assert_eq!(page.text(links[1])?, "Formulas (opens in a new tab)");
    assert_eq!(page.attr(links[1], "href")?.as_deref(), Some("/learn/formulas/#descriptive-statistics"));
    page.no_errors()
}

fn descriptive_from_selection(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(descriptive_sheet()))?;
    page.wait_eq("4".to_owned(), |page| cell(page, 0, 2))?;
    let width = cell_el(&mut page, 0, 2)?;
    page.click(width)?;
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "Descriptive statistics"], "Descriptive statistics")?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Variables"))?;
    assert_eq!(page.selected(list)?, ["C3 Width"]);
    page.no_errors()
}

fn descriptive_error(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_descriptive(site)?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Variables"))?;
    page.pick_options(list, &["C1 Diameter", "C3 Width"], true)?;
    page.eval("e2e.fail = 'The input is not what this command takes'")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let log = output(&mut page)?;
    let alert = page.find(Some(log), "alert", Name::Any)?;
    page.wait_eq("The engine reported an error: The input is not what this command takes".to_owned(), |page| page.text(alert))?;
    page.no_errors()
}

fn imr_sheet() -> Value {
    json!([
        { "name": "Width", "type": "numeric", "values": [10, 10.1, 9.9, 10.5, 10, 10.1, 9.9, 10] },
        { "name": "Phase", "type": "text", "values": ["A", "A", "A", "A", "B", "B", "B", "B"] },
    ])
}

fn open_imr(site: &Site) -> Result<(Page, El)> {
    let mut page = site.open(mx().worksheet(imr_sheet()))?;
    page.wait_eq("10".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Control Charts", "Variables charts for individuals", "I-MR chart"], "I-MR chart")?;
    Ok((page, dialog))
}

fn imr_dialog(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_imr(site)?;
    let tests = page.find(Some(dialog), "group", Name::Is("Tests for special causes"))?;
    let boxes = page.all(Some(tests), "checkbox", Name::Any)?;
    assert_eq!(boxes.len(), 8);
    let mut checked = Vec::new();
    for el in &boxes {
        checked.push(page.prop(*el, "checked")? == true);
    }
    assert_eq!(checked, [true, false, false, false, false, false, false, false]);
    page.find(Some(tests), "checkbox", Name::Is("Test 2: 9 points in a row on the same side of the center line"))?;

    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let mean = type_into(&mut page, dialog, "Mean", "ten")?;
    page.wait_eq(Some("true".to_owned()), |page| page.attr(mean, "aria-invalid"))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let stages = page.find(Some(dialog), "combobox", Name::Is("Stages (optional)"))?;
    let value = page.call(stages, "function(){return [...this.options].find((o)=>o.textContent==='C2-T Phase').value}", &[])?;
    page.select(stages, value.as_str().unwrap_or_default())?;
    page.fill(mean, "10 10 10")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Give one value, or one for each of the 2 stages.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(mean, "10 *")?;
    page.wait_eq(None, |page| page.attr(mean, "aria-invalid"))?;
    assert_eq!(page.prop(ok, "disabled")?, false);
    page.no_errors()
}

fn imr_runs(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_imr(site)?;
    let stages = page.find(Some(dialog), "combobox", Name::Is("Stages (optional)"))?;
    let value = page.call(stages, "function(){return [...this.options].find((o)=>o.textContent==='C2-T Phase').value}", &[])?;
    page.select(stages, value.as_str().unwrap_or_default())?;
    let test2 = page.find(Some(dialog), "checkbox", Name::Is("Test 2: 9 points in a row on the same side of the center line"))?;
    page.click(test2)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    assert_eq!(
        last_call(&mut page)?,
        json!({
            "command": "stat.control-charts.individuals.i-mr",
            "input": {
                "chart": "i-mr",
                "charts": [{ "name": "Width", "values": [10, 10.1, 9.9, 10.5, 10, 10.1, 9.9, 10], "stages": [0, 4] }],
                "tests": [[1, 3], [2, 9]],
                "sigma": "pooled",
                "historical": { "mean": [null], "sigma": [null] },
            },
        })
    );
    assert_eq!(requests(&mut page)?.len(), 1);
    let limits = page.find(Some(entry), "table", Name::Is("Control limits"))?;
    assert_eq!(page.all(Some(limits), "row", Name::Any)?.len(), 5);
    assert!(!page.all(Some(entry), "img", Name::Has("I-MR chart of Width"))?.is_empty());
    // Stage A: mean 10.125 and σ = 0.300 / d2 = 0.266, so 10.5 is within its limits (9.327 to 10.923).
    let lines = rows(&mut page, limits)?;
    assert_eq!(lines[1], "WidthI chartA9.32710.12510.923");
    assert!(text_of(&mut page, entry)?.contains("No point of the I chart of Width fails tests 1 and 2"));
    page.no_errors()
}

fn text_of(page: &mut Page, el: El) -> Result<String> {
    page.text(el)
}

fn capability_sheet() -> Value {
    json!([{ "name": "Bore", "type": "numeric", "values": [10.1, 10.3, 9.9, 10.0, 10.2, 10.4, 9.8, 10.1, 10.0, 10.2] }])
}

fn open_capability(site: &Site) -> Result<(Page, El)> {
    let mut page = site.open(mx().worksheet(capability_sheet()))?;
    page.wait_eq("10.1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Quality Tools", "Capability analysis", "Normal"], "Normal capability analysis")?;
    Ok((page, dialog))
}

fn capability_dialog(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_capability(site)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let variable = page.find(Some(dialog), "combobox", Name::Is("Variable"))?;
    assert_eq!(page.prop(variable, "value")?, "0");
    assert!(page.text(dialog)?.contains("Enter at least one specification limit."));
    assert_eq!(page.prop(ok, "disabled")?, true);
    type_into(&mut page, dialog, "Subgroup size", "2")?;
    let lsl = type_into(&mut page, dialog, "Lower specification limit", "11")?;
    type_into(&mut page, dialog, "Upper specification limit", "10.5")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("The lower limit must be below the upper limit.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(lsl, "nine")?;
    page.wait_eq(Some("true".to_owned()), |page| page.attr(lsl, "aria-invalid"))?;
    page.fill(lsl, "9.5")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // Intervals need a level from 50 to 99.9.
    let intervals = page.find(Some(dialog), "checkbox", Name::Is("Confidence intervals for the indices"))?;
    page.click(intervals)?;
    let level = page.find(Some(dialog), "textbox", Name::Is("Confidence level (%)"))?;
    assert_eq!(page.prop(level, "value")?, "95");
    page.fill(level, "100")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(level, "90")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // The capability summary's tests are not offered here.
    assert!(page.query(Some(dialog), "group", Name::Is("Tests for special causes"))?.is_none());
    page.no_errors()
}

fn capability_runs(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_capability(site)?;
    type_into(&mut page, dialog, "Subgroup size", "2")?;
    type_into(&mut page, dialog, "Lower specification limit", "9.5")?;
    type_into(&mut page, dialog, "Upper specification limit", "10.6")?;
    let method = page.find(Some(dialog), "combobox", Name::Is("Subgroups of 2 or more values"))?;
    page.select(method, "rbar")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.capability.normal");
    for (key, value) in
        [("name", json!("Bore")), ("lsl", json!(9.5)), ("usl", json!(10.6)), ("target", Value::Null), ("method", json!("rbar"))]
    {
        assert_eq!(call["input"][key], value, "{key}");
    }
    assert_eq!(call["input"]["confidence"], Value::Null);
    assert_eq!(call["input"]["summary"], Value::Null);
    assert_eq!(call["input"]["subgroups"][0], json!([10.1, 10.3]));
    let potential = page.find(Some(entry), "table", Name::Is("Potential (within) capability"))?;
    let lines = rows(&mut page, potential)?;
    assert!(lines.iter().any(|line| line.starts_with("Cpk")), "{lines:?}");
    page.find(Some(entry), "table", Name::Is("Performance (parts per million)"))?;
    assert!(!page.all(Some(entry), "img", Name::Has("Capability histogram of Bore"))?.is_empty());
    let text = page.text(entry)?;
    assert!(text.contains("None of the 10 values is outside the specification"), "{text}");
    page.no_errors()
}

fn capability_error(site: &Site) -> Result<()> {
    let (mut page, dialog) = open_capability(site)?;
    assert!(requests(&mut page)?.is_empty());
    type_into(&mut page, dialog, "Subgroup size", "2")?;
    type_into(&mut page, dialog, "Upper specification limit", "10.6")?;
    page.eval("e2e.fail = 'The input is not what this command takes'")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let log = output(&mut page)?;
    let alert = page.find(Some(log), "alert", Name::Any)?;
    page.wait_eq("The engine reported an error: The input is not what this command takes".to_owned(), |page| page.text(alert))?;
    assert!(requests(&mut page)?.iter().all(|request| request["type"] == "rust"));
    page.no_errors()
}
