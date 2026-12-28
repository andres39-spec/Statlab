//! Pre-Control and the OEE calculator (P5) in the app, run in the engine's worker, with numbers
//! worked out by hand and the OEE Learn article's packaging machine; and the dominant-cause
//! roadmap's two lock tools, the key-settings lock plan and process certification.

use serde_json::json;

use super::{Name, Page, Site, Test, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("Pre-Control: qualifies on five greens, adjusts on two high yellows and stops on opposite yellows", pre_control_runs),
    ("OEE calculator: the packaging machine's shift gives 89.6%, 86.8%, 96.0% and 74.7%", oee_runs),
    ("key-settings lock plan: counts the settings with an owner, a lock and a check", lock_plan),
    ("process certification: production starts only when every applicable item is ready", certification),
];

fn pre_control_runs(site: &Site) -> Result<()> {
    // 497 to 507 g: green 499.5 to 504.5.
    let values = [502.0, 501.0, 503.0, 500.5, 502.0, 502.0, 503.0, 505.0, 505.5, 502.0, 501.0, 502.0, 503.0, 502.0, 498.0, 506.0];
    let mut page = site.open(mx().worksheet(json!([{ "name": "Weight", "type": "numeric", "values": values }])))?;
    let dialog = open_dialog(&mut page, &["Stat", "Dominant-Cause Tools", "Pre-Control"], "Pre-Control")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Lower specification limit", "497")?;
    type_into(&mut page, dialog, "Target (one limit only)", "502")?;
    // With both limits the target stays empty.
    type_into(&mut page, dialog, "Upper specification limit", "507")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Target (one limit only)", "")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.dominant-cause.pre-control");
    assert_eq!(call["input"]["lsl"], 497.0);
    let text = page.text(entry)?;
    for expected in
        ["499.5", "504.5", "Five greens: run", "Both yellow high: adjust down", "Yellows on opposite sides: stop, reduce variation"]
    {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn oee_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx())?;
    let dialog = open_dialog(&mut page, &["Stat", "Quality Tools", "OEE calculator"], "OEE calculator")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // An empty worksheet starts with numbers for one period.
    let numbers = page.find(Some(dialog), "radio", Name::Is("Numbers for one period"))?;
    assert_eq!(page.prop(numbers, "checked")?, true);
    let split = page.find(Some(dialog), "radio", Name::Is("Breakdowns and setups apart"))?;
    page.click(split)?;
    type_into(&mut page, dialog, "Planned production time", "450")?;
    type_into(&mut page, dialog, "Breakdowns (optional)", "25")?;
    type_into(&mut page, dialog, "Setups and adjustments (optional)", "22")?;
    type_into(&mut page, dialog, "Small stops (optional)", "18")?;
    type_into(&mut page, dialog, "Total count", "700")?;
    type_into(&mut page, dialog, "Good count", "702")?;
    type_into(&mut page, dialog, "Ideal cycle time", "0.5")?;
    // More good parts than parts made is refused.
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Good count", "672")?;
    // Times in minutes by default; the cycle time, in seconds by default, set to minutes.
    let times = page.find(Some(dialog), "group", Name::Is("Unit of the times"))?;
    let minutes = page.find(Some(times), "radio", Name::Is("Minutes"))?;
    let cycle = page.find(Some(dialog), "group", Name::Is("Unit of the ideal cycle time"))?;
    let cycle_minutes = page.find(Some(cycle), "radio", Name::Is("Minutes"))?;
    assert!(page.prop(minutes, "checked")? == true);
    page.click(cycle_minutes)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.oee");
    assert_eq!(call["input"]["cycleUnit"], "minutes");
    // 403/450, 350/403, 672/700 and 336/450; reduced speed 53 − 18 = 35 minutes.
    let text = page.text(entry)?;
    for expected in ["89.6", "86.8", "96.0", "74.7", "35"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

/// Add a tool from the Project menu (which starts a workspace on the first roadmap if needed).
fn add_tool(page: &mut Page, item: &str, title: &str) -> Result<super::El> {
    page.find(None, "grid", Name::Any)?;
    let dialog = open_dialog(page, &["Project", "New workspace"], "New workspace")?;
    let roadmap = page.find(Some(dialog), "radio", Name::Starts("Dominant-cause search"))?;
    page.click(roadmap)?;
    press_button(page, Some(dialog), "Create")?;
    page.find(None, "region", Name::Is("Project workspace"))?;
    open_dialog(page, &["Project", "Risk and Control", item], title)
}

fn lock_plan(site: &Site) -> Result<()> {
    let mut page = site.open(mx())?;
    let dialog = add_tool(&mut page, "Key-settings lock plan", "Key-settings lock plan")?;
    type_into(&mut page, dialog, "Key setting, row 1", "Barrel temperature")?;
    type_into(&mut page, dialog, "Who may change it, row 1", "Process technician")?;
    type_into(&mut page, dialog, "How often it is checked, row 1", "Each shift")?;
    let lock = page.find(Some(dialog), "combobox", Name::Is("How it is locked, row 1"))?;
    page.select(lock, "software")?;
    type_into(&mut page, dialog, "Key setting, row 2", "Cooling water")?;
    type_into(&mut page, dialog, "Who may change it, row 2", "Maintenance")?;
    // Two settings, both with an owner, one locked and checked.
    page.wait_for("the totals", |page| {
        let text = page.text(dialog)?;
        Ok(text.contains("With an owner, %100") && text.contains("Fully locked (all three), %50"))
    })?;
    press_button(&mut page, Some(dialog), "Done")?;
    page.no_errors()
}

fn certification(site: &Site) -> Result<()> {
    let mut page = site.open(mx())?;
    let dialog = add_tool(&mut page, "Process certification", "Process certification")?;
    // One row for each area to start: management first.
    let area = page.find(Some(dialog), "combobox", Name::Is("Area, row 1"))?;
    assert_eq!(page.prop(area, "value")?, "management");
    type_into(&mut page, dialog, "Item, row 1", "Owner signed off")?;
    let status = page.find(Some(dialog), "combobox", Name::Is("Status, row 1"))?;
    page.select(status, "ready")?;
    type_into(&mut page, dialog, "Item, row 2", "Gauges calibrated")?;
    let second = page.find(Some(dialog), "combobox", Name::Is("Status, row 2"))?;
    page.select(second, "not-ready")?;
    type_into(&mut page, dialog, "Item, row 3", "Clean room")?;
    let third = page.find(Some(dialog), "combobox", Name::Is("Status, row 3"))?;
    page.select(third, "na")?;
    let start = page.find(Some(dialog), "status", Name::Is("Production may start"))?;
    page.wait_eq("Not yet".to_owned(), |page| page.text(start))?;
    let readiness = page.find(Some(dialog), "status", Name::Is("Readiness, %"))?;
    assert_eq!(page.text(readiness)?, "50");
    page.select(second, "ready")?;
    page.wait_eq("Yes".to_owned(), |page| page.text(start))?;
    assert_eq!(page.text(readiness)?, "100");
    press_button(&mut page, Some(dialog), "Done")?;
    page.no_errors()
}
