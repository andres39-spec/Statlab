//! Graph › Bar chart and Pie chart, and Stat › Quality Tools in the app (v1's
//! src/analyses/categoryGraphs.app.test.ts and qualityTools.app.test.ts).

use serde_json::{Value, json};

use super::{El, Name, Page, Site, Test, assert_matches, cell, finished_entry, last_call, open_dialog, press_button, requests, rows, us};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("bar chart: counts the cursor's categories, stacked by a second as percents", bar_counts),
    ("bar chart: shows a statistic of a variable, percents only for values that add up", bar_function),
    ("pie chart: adds up values by labels, one pie per shift, with Other", pie_by_shift),
    ("run chart: runs single values, means or medians only for subgroups", run_chart),
    ("pareto chart: combines after a valid percent, and shows its Python", pareto_chart),
    ("cause-and-effect: draws the usual six branches and the columns chosen", cause_effect),
    ("cause-and-effect: keeps the branches added up to twelve", cause_effect_twelve),
    ("chunky-data: checks with a typed increment, refusing one not above zero", chunky_data),
];

fn scrap() -> Value {
    json!([
        { "name": "Defect", "type": "text", "values": ["Flash", "Short shot", "Flash", "Sink mark", "Flash", "Short shot", null] },
        { "name": "Shift", "type": "text", "values": ["Day", "Day", "Night", "Night", "Day", "Night", "Day"] },
        { "name": "Cost", "type": "numeric", "values": [120, 340, 95, 60, 130, 310, 75] },
    ])
}

fn cycles() -> Value {
    json!([
        { "name": "Cycle", "type": "numeric", "values": [14.2, 13.8, 14.5, 14.1, 15.2, 15.0, 15.3, 15.1] },
        { "name": "Defect", "type": "text", "values": ["Scratch", "Dent", "Scratch", "Burr", "Scratch", "Dent", null, "Scratch"] },
    ])
}

fn open(site: &Site, columns: Value, path: &[&str], title: &str) -> Result<(Page, El)> {
    let first = columns[0]["values"][0].clone();
    let first = first.as_str().map(str::to_owned).unwrap_or_else(|| first.to_string());
    let mut page = site.open(us().worksheet(columns))?;
    page.wait_eq(first, |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, path, title)?;
    Ok((page, dialog))
}

/// Choose an option of a drop-down list by its text.
fn choose(page: &mut Page, dialog: El, list: &str, text: &str) -> Result<()> {
    let el = page.find(Some(dialog), "combobox", Name::Is(list))?;
    let value =
        page.call(el, "function(t){const o=[...this.options].find((o)=>o.textContent===t);return o?o.value:null}", &[json!(text)])?;
    page.select(el, value.as_str().ok_or_else(|| format!("no option {text:?} in {list}"))?)
}

fn options(page: &mut Page, dialog: El, list: &str) -> Result<Vec<String>> {
    let el = page.find(Some(dialog), "combobox", Name::Is(list))?;
    let texts = page.call(el, "function(){return [...this.options].map((o)=>o.textContent)}", &[])?;
    Ok(texts.as_array().into_iter().flatten().filter_map(|text| text.as_str().map(str::to_owned)).collect())
}

fn click(page: &mut Page, dialog: El, role: &str, name: &str) -> Result<()> {
    let el = page.find(Some(dialog), role, Name::Is(name))?;
    page.click(el)
}

fn bar_counts(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, scrap(), &["Graph", "Bar chart"], "Bar chart")?;
    // The cursor sits in Defect, a text column, so the bars start as its counts.
    let counts = page.find(Some(dialog), "radio", Name::Is("Counts of each category"))?;
    assert_eq!(page.prop(counts, "checked")?, true);
    let axis = page.find(Some(dialog), "combobox", Name::Is("Categories along the axis"))?;
    assert_eq!(page.prop(axis, "value")?, "0");
    // Percents within a category need a second category.
    assert!(!options(&mut page, dialog, "Show")?.contains(&"Percent within each category".to_owned()));
    choose(&mut page, dialog, "Groups within each category (optional)", "C2-T Shift")?;
    click(&mut page, dialog, "radio", "Stacked")?;
    choose(&mut page, dialog, "Show", "Percent within each category")?;
    choose(&mut page, dialog, "Order of the categories", "Decreasing size")?;
    click(&mut page, dialog, "checkbox", "Write each bar’s value on it")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.bar");
    assert_matches(&call["input"], &json!({ "bars": "counts", "layout": "stack", "percent": "category", "order": "decreasing" }))?;
    assert_matches(
        &call["input"],
        &json!({ "categories": [{ "name": "Defect", "labels": ["Flash", "Short shot", "Flash", "Sink mark", "Flash", "Short shot", null], "levels": ["Flash", "Short shot", "Sink mark"] }, {}] }),
    )?;
    page.find(Some(entry), "img", Name::Starts("Bar chart of Defect, Shift. Flash, Day 66.7%; Flash, Night 33.3%"))?;
    let table = page.find(Some(entry), "table", Name::Any)?;
    assert_eq!(rows(&mut page, table)?[1], "FlashDay266.7%");
    let text = page.text(entry)?;
    assert!(text.contains("1 row without a category was left out."), "{text}");
    assert!(text.contains("Each stacked bar is a category’s total, split by Shift."), "{text}");
    page.no_errors()
}

fn bar_function(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, scrap(), &["Graph", "Bar chart"], "Bar chart")?;
    click(&mut page, dialog, "radio", "A function of a variable")?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Variables"))?;
    page.pick_options(list, &["C3 Cost"], true)?;
    // The default statistic, the mean, does not add up: no percents.
    let function = page.find(Some(dialog), "combobox", Name::Is("Function"))?;
    assert_eq!(page.prop(function, "value")?, "mean");
    assert_eq!(options(&mut page, dialog, "Show")?, ["The values"]);
    choose(&mut page, dialog, "Function", "Sum")?;
    page.wait_eq(vec!["The values".to_owned(), "Percent of all bars".to_owned()], |page| options(page, dialog, "Show"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    assert_matches(
        &last_call(&mut page)?["input"],
        &json!({ "bars": "function", "stat": "sum", "ys": [{ "name": "Cost", "values": [120, 340, 95, 60, 130, 310, 75] }] }),
    )?;
    // Flash 120 + 95 + 130, Short shot 340 + 310, Sink mark 60; the row without a defect is left out.
    page.find(Some(entry), "img", Name::Is("Bar chart of Sum of Cost by Defect. Flash 345; Short shot 650; Sink mark 60."))?;
    let text = page.text(entry)?;
    assert!(text.contains("The tallest bar is Short shot, at 650; the shortest is Sink mark, at 60."), "{text}");
    assert!(text.contains("Some bars rest on only one or two values"), "{text}");
    page.no_errors()
}

fn pie_by_shift(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, scrap(), &["Graph", "Pie chart"], "Pie chart")?;
    click(&mut page, dialog, "radio", "Values from a table")?;
    let values = page.find(Some(dialog), "listbox", Name::Is("Values"))?;
    page.pick_options(values, &["C3 Cost"], true)?;
    let categories = page.find(Some(dialog), "combobox", Name::Is("Categories"))?;
    assert_eq!(page.prop(categories, "value")?, "0");
    choose(&mut page, dialog, "By variable (optional)", "C2-T Shift")?;
    click(&mut page, dialog, "checkbox", "Combine small slices into Other")?;
    let under = page.find(Some(dialog), "textbox", Name::Is("Slices under this percent"))?;
    page.fill(under, "100")?;
    // Under 100% would put everything into Other.
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(under, "10")?;
    choose(&mut page, dialog, "Slice labels", "Name, value and percent")?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.pie");
    assert_matches(
        &call["input"],
        &json!({
            "pies": "table",
            "combine": 10,
            "columns": [{ "name": "Cost", "values": [120, 340, 95, 60, 130, 310, 75] }],
            "by": { "name": "Shift", "labels": ["Day", "Day", "Night", "Night", "Day", "Night", "Day"], "levels": ["Day", "Night"] },
        }),
    )?;
    let pies = page.all(Some(entry), "img", Name::Starts("Pie chart of Cost, Shift = "))?;
    assert_eq!(pies.len(), 2);
    assert_eq!(page.attr(pies[0], "aria-label")?.as_deref(), Some("Pie chart of Cost, Shift = Day. Short shot 57.6%; Flash 42.4%."));
    assert!(page.text(pies[1])?.contains("Short shot 310 (66.7%)"));
    let text = page.text(entry)?;
    assert!(
        text.contains(
            "Cost, Shift = Day: Short shot alone is more than half of the total of 590: 57.6%. 1 row without a category was left out."
        ),
        "{text}"
    );
    page.no_errors()
}

fn run_chart(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, cycles(), &["Stat", "Quality Tools", "Run chart"], "Run chart")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let size = page.find(Some(dialog), "textbox", Name::Is("Subgroup size"))?;
    assert_eq!(page.prop(size, "value")?, "1");
    assert!(page.query(Some(dialog), "group", Name::Is("Each subgroup’s point"))?.is_none());
    page.fill(size, "")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.type_text("2")?;
    page.find(Some(dialog), "group", Name::Is("Each subgroup’s point"))?;
    page.fill(size, "1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    assert_eq!(requests(&mut page)?.len(), 1);
    assert_eq!(
        last_call(&mut page)?,
        json!({ "command": "stat.quality.run-chart", "input": { "charts": [{ "name": "Cycle", "values": [14.2, 13.8, 14.5, 14.1, 15.2, 15, 15.3, 15.1] }], "plot": "mean" } })
    );
    // Four below the median of 14.75, then four above: 2 runs where 5 are expected, z = −2.29.
    let table = page.find(Some(entry), "table", Name::Is("Runs about the median"))?;
    assert_eq!(rows(&mut page, table)?[1], "Cycle814.75025.00040.0110.989");
    assert!(!page.all(Some(entry), "img", Name::Has("Run chart of Cycle"))?.is_empty());
    page.no_errors()
}

fn pareto_chart(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, cycles(), &["Stat", "Quality Tools", "Pareto chart"], "Pareto chart")?;
    let defects = page.find(Some(dialog), "combobox", Name::Is("Defects or categories"))?;
    assert_eq!(page.prop(defects, "value")?, "1");
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let percent = page.find(Some(dialog), "textbox", Name::Is("After this cumulative percent"))?;
    assert_eq!(page.prop(percent, "value")?, "95");
    page.fill(percent, "100")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    click(&mut page, dialog, "checkbox", "Combine the smallest categories into Other")?;
    page.wait_for("the percent to go", |page| {
        Ok(page.query(Some(dialog), "textbox", Name::Is("After this cumulative percent"))?.is_none())
    })?;
    assert_eq!(page.prop(ok, "disabled")?, false);
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    assert_eq!(
        last_call(&mut page)?,
        json!({ "command": "stat.quality.pareto", "input": { "defects": ["Scratch", "Dent", "Scratch", "Burr", "Scratch", "Dent", null, "Scratch"], "frequencies": null, "groups": null, "combine": null } })
    );
    let table = page.find(Some(entry), "table", Name::Any)?;
    assert_eq!(rows(&mut page, table)?, ["CategoryCountPercentCum %", "Scratch457.1%57.1%", "Dent228.6%85.7%", "Burr114.3%100.0%"]);
    assert!(!page.all(Some(entry), "img", Name::Has("Pareto chart of Defect"))?.is_empty());
    press_button(&mut page, Some(entry), "Show code")?;
    let code = page.css_one(Some(entry), "[aria-label='Python code']")?.ok_or("no Python code")?;
    let code = page.text(code)?;
    assert!(code.contains("combine = None"), "{code}");
    assert!(
        code.contains("defects = [\n    \"Scratch\", \"Dent\", \"Scratch\", \"Burr\", \"Scratch\", \"Dent\",\n    None, \"Scratch\",\n]"),
        "{code}"
    );
    page.no_errors()
}

fn cause_effect(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, cycles(), &["Stat", "Quality Tools", "Cause-and-effect"], "Cause-and-effect diagram")?;
    let first = page.find(Some(dialog), "textbox", Name::Is("Branch 1"))?;
    assert_eq!(page.prop(first, "value")?, "Personnel");
    let sixth = page.find(Some(dialog), "textbox", Name::Is("Branch 6"))?;
    assert_eq!(page.prop(sixth, "value")?, "Environment");
    super::type_into(&mut page, dialog, "Effect (the problem)", "Late orders")?;
    let causes = page.find(Some(dialog), "combobox", Name::Is("Causes of branch 1"))?;
    page.select(causes, "1")?;
    press_button(&mut page, Some(dialog), "Add a branch")?;
    super::type_into(&mut page, dialog, "Branch 7", "Suppliers")?;
    click(&mut page, dialog, "checkbox", "Leave out branches without causes")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let mut branches =
        vec![json!({ "label": "Personnel", "cells": ["Scratch", "Dent", "Scratch", "Burr", "Scratch", "Dent", null, "Scratch"] })];
    for label in ["Machines", "Materials", "Methods", "Measurements", "Environment", "Suppliers"] {
        branches.push(json!({ "label": label, "cells": [] }));
    }
    assert_eq!(
        last_call(&mut page)?,
        json!({ "command": "stat.quality.cause-effect", "input": { "effect": "Late orders", "branches": branches, "drop_empty": true } })
    );
    assert!(!page.all(Some(entry), "img", Name::Has("Cause-and-effect diagram for Late orders"))?.is_empty());
    assert!(page.text(entry)?.contains("The diagram lists 3 possible causes of Late orders on 1 branch."));
    page.no_errors()
}

fn cause_effect_twelve(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, cycles(), &["Stat", "Quality Tools", "Cause-and-effect"], "Cause-and-effect diagram")?;
    for n in 7..=12 {
        press_button(&mut page, Some(dialog), "Add a branch")?;
        page.find(Some(dialog), "textbox", Name::Is(&format!("Branch {n}")))?;
    }
    assert!(page.query(Some(dialog), "button", Name::Is("Add a branch"))?.is_none());
    super::type_into(&mut page, dialog, "Branch 12", "Last")?;
    super::type_into(&mut page, dialog, "Effect (the problem)", "Late orders")?;
    press_button(&mut page, Some(dialog), "OK")?;
    finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    let labels: Vec<&str> =
        call["input"]["branches"].as_array().into_iter().flatten().filter_map(|branch| branch["label"].as_str()).collect();
    // The six empty branches added are left out of the engine's input, as v1's builder leaves them.
    assert_eq!(labels, ["Personnel", "Machines", "Materials", "Methods", "Measurements", "Environment", "Last"]);
    page.no_errors()
}

fn chunky_data(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, cycles(), &["Stat", "Quality Tools", "Chunky-data"], "Chunky-data check")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let increment = super::type_into(&mut page, dialog, "Measurement increment (optional)", "0")?;
    page.wait_eq(Some("true".to_owned()), |page| page.attr(increment, "aria-invalid"))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(increment, "0.1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    assert_eq!(
        last_call(&mut page)?,
        json!({ "command": "stat.quality.chunky-data", "input": { "charts": [{ "name": "Cycle", "values": [14.2, 13.8, 14.5, 14.1, 15.2, 15, 15.3, 15.1] }], "increment": 0.1 } })
    );
    // The average moving range is 3.3 / 7 = 0.471 and its UCL 3.267 · 0.471 = 1.540, which holds
    // 16 values of 0.1 (0 to 1.5).
    let table = page.find(Some(entry), "table", Name::Is("Possible values within the limits"))?;
    assert_eq!(rows(&mut page, table)?[1], "Cyclemoving ranges70*1.54016adequate");
    assert!(page.text(entry)?.contains("With the increment you gave, 0.1,"));
    page.no_errors()
}
