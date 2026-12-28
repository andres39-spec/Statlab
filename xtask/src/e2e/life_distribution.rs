//! Stat › Reliability/Survival › Distribution analysis (P11) in the app, run in the engine's
//! worker, on the Learn article's fan bearings (nine failures, three still running at 2,000 hours)
//! with the numbers held to the reference script (`scripts/references/lifeDistribution.py`, mpmath
//! at 60 digits); and the parts of its dialog that come and go with what is asked.

use serde_json::{Value, json};

use super::{El, Name, Page, Setup, Site, Test, cell, entries, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("life_distribution: the fan bearings by a Weibull, three still running", bearings),
    ("life_distribution: two designs compared with no distribution assumed", survival),
    ("life_distribution: each way of failing, looks now and then, and a sealed test", questions),
    ("life_distribution: a word it cannot tell waits for the person, and settings come back", tells_and_remembers),
    ("life_distribution: fits a phone 360 pixels wide", phone),
];

const PATH: &[&str] = &["Stat", "Reliability/Survival", "Distribution analysis…"];
const HOURS: [f64; 12] = [455.0, 760.0, 935.0, 1080.0, 1195.0, 1310.0, 1440.0, 1570.0, 1785.0, 2000.0, 2000.0, 2000.0];

/// The bearings, with the words given for a failed and a running one, what failed, and two cages.
fn sheet(failed: &str, running: &str) -> Value {
    let status: Vec<&str> = (0..12).map(|i| if i < 9 { failed } else { running }).collect();
    let part = ["Cage", "Race", "Cage", "Race", "Race", "Cage", "Race", "Race", "Cage"];
    let parts: Vec<Value> = (0..12).map(|i| part.get(i).map_or(Value::Null, |p| json!(p))).collect();
    let cage: Vec<&str> = (0..12).map(|i| if i % 2 == 0 { "Steel" } else { "Brass" }).collect();
    json!([
        { "name": "Hours", "type": "numeric", "values": HOURS },
        { "name": "Status", "type": "text", "values": status },
        { "name": "What failed", "type": "text", "values": parts },
        { "name": "Cage", "type": "text", "values": cage },
        { "name": "Running at", "type": "numeric", "values": [null, 250, 500, 1000] },
        { "name": "Failed by", "type": "numeric", "values": [250, 500, 1000, null] },
        { "name": "Units", "type": "numeric", "values": [3, 8, 14, 5] },
    ])
}

fn opened(site: &Site, setup: Setup, columns: Value) -> Result<(Page, El)> {
    let mut page = site.open(setup.worksheet(columns))?;
    page.wait_eq("455".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, PATH, "Distribution analysis")?;
    Ok((page, dialog))
}

/// Choose an option by its words, or a column by its name (its option reads "C2-T Status").
fn choose(page: &mut Page, dialog: El, label: &str, option: &str) -> Result<()> {
    let list = page.find(Some(dialog), "combobox", Name::Starts(label))?;
    let value = page.call(
        list,
        "function(t){return [...this.options].find((o)=>o.text===t||/^C\\d/.test(o.text)&&o.text.endsWith(' '+t))?.value}",
        &[json!(option)],
    )?;
    page.select(list, value.as_str().ok_or_else(|| format!("no option {option} in {label}"))?)
}

/// The analysis just run, once `count` of them are in the Output pane.
fn ran(page: &mut Page, count: usize) -> Result<El> {
    page.wait_for("the new analysis", |page| Ok(entries(page)?.len() == count))?;
    finished_entry(page)
}

fn bearings(site: &Site) -> Result<()> {
    let (mut page, dialog) = opened(site, mx(), sheet("Failed", "Running"))?;
    choose(&mut page, dialog, "Which units were still running", "Status")?;
    // StatLab says which word it takes for still running.
    page.wait_for("the word it takes", |page| Ok(page.text(dialog)?.contains("StatLab takes these as still running: Running.")))?;
    type_into(&mut page, dialog, "Share still running at times (optional)", "1000")?;
    page.shot("life-dialog")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.reliability.distribution");
    assert_eq!(call["input"]["analysis"], "fit");
    assert_eq!(call["input"]["samples"][0]["end"][9], Value::Null);
    let text = page.text(entry)?;
    // β 2.36743, η 1682.69, B10 650.405 and 74.699% still running at 1,000 hours.
    for expected in ["2.36743", "1682.69", "650.405", "74.699", "9 of the 12 units failed"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    // The share still running, the probability plot and the hazard.
    assert_eq!(page.css(Some(entry), ".chart__picture svg")?.len(), 3);
    page.shot("life-result")?;
    page.no_errors()
}

fn survival(site: &Site) -> Result<()> {
    let (mut page, dialog) = opened(site, mx(), sheet("Failed", "Running"))?;
    let assumed_none = page.find(Some(dialog), "radio", Name::Starts("The share still running over time"))?;
    page.click(assumed_none)?;
    // No distribution to choose then, and its own estimates.
    page.wait_eq(0, |page| Ok(page.all(Some(dialog), "combobox", Name::Is("Distribution"))?.len()))?;
    choose(&mut page, dialog, "Which units were still running", "Status")?;
    choose(&mut page, dialog, "Compare groups by", "Cage")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["input"]["samples"].as_array().map(Vec::len), Some(2));
    assert_eq!(call["input"]["estimate"], "kaplan-meier");
    let text = page.text(entry)?;
    for expected in ["Steel", "Brass", "Log-rank", "Wilcoxon"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn questions(site: &Site) -> Result<()> {
    let (mut page, dialog) = opened(site, mx(), sheet("Failed", "Running"))?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // Each way of failing waits for the column that says what failed.
    let ways = page.find(Some(dialog), "radio", Name::Starts("How much each way of failing"))?;
    page.click(ways)?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    choose(&mut page, dialog, "What failed", "What failed")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["input"]["modes"], 2);
    assert_eq!(call["input"]["samples"][0]["mode"][9], Value::Null);
    let text = page.text(entry)?;
    for expected in ["Cage", "Race", "Without Cage"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }

    // Looks now and then: the last look a unit ran at and the first it was found failed.
    let dialog = open_dialog(&mut page, PATH, "Distribution analysis")?;
    let one = page.find(Some(dialog), "radio", Name::Starts("How long units last"))?;
    page.click(one)?;
    choose(&mut page, dialog, "Time to failure", "Running at")?;
    let looks = page.find(Some(dialog), "radio", Name::Starts("They were looked at"))?;
    page.click(looks)?;
    choose(&mut page, dialog, "First found failed", "Failed by")?;
    choose(&mut page, dialog, "How many units each row stands for", "Units")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = ran(&mut page, 2)?;
    let call = last_call(&mut page)?;
    assert_eq!(
        call["input"]["samples"][0],
        json!({ "start": [null, 250, 500, 1000], "end": [250, 500, 1000, null], "count": [3, 8, 14, 5] })
    );
    assert!(page.text(entry)?.contains("Failed between two looks"));

    // No failures: the shape assumed gives the life shown at the least.
    let mut page = {
        drop(page);
        site.open(mx().worksheet(json!([{ "name": "Hours", "type": "numeric", "values": [2000, 2000, 2000, 1500] }])))?
    };
    page.wait_eq("2000".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, PATH, "Distribution analysis")?;
    type_into(&mut page, dialog, "The test stopped at time (optional)", "1500")?;
    type_into(&mut page, dialog, "Shape to assume (optional)", "2")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let text = page.text(entry)?;
    assert!(text.contains("At least") && text.contains("only how long they last at the least"), "{text}");
    page.no_errors()
}

fn tells_and_remembers(site: &Site) -> Result<()> {
    let (mut page, dialog) = opened(site, mx(), sheet("Kaput", "Fine"))?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    choose(&mut page, dialog, "Which units were still running", "Status")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    assert!(page.text(dialog)?.contains("StatLab cannot tell which word means still running; choose it."));
    choose(&mut page, dialog, "The word for still running", "Fine")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // One column cannot be both.
    choose(&mut page, dialog, "Compare groups by", "Status")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    choose(&mut page, dialog, "Compare groups by", "Cage")?;
    press_button(&mut page, Some(dialog), "OK")?;
    finished_entry(&mut page)?;
    let first = last_call(&mut page)?;
    // The dialog opens again as it was left, and gives the same input.
    let dialog = open_dialog(&mut page, PATH, "Distribution analysis")?;
    let word = page.find(Some(dialog), "combobox", Name::Starts("The word for still running"))?;
    assert_eq!(page.selected(word)?, ["Fine"]);
    press_button(&mut page, Some(dialog), "OK")?;
    ran(&mut page, 2)?;
    let second = last_call(&mut page)?;
    assert_eq!(first["input"], second["input"]);
    page.no_errors()
}

fn phone(site: &Site) -> Result<()> {
    let (mut page, dialog) = opened(site, Setup { width: 360, height: 740, ..mx() }, sheet("Failed", "Running"))?;
    let wide = page.eval("document.documentElement.scrollWidth")?;
    assert!(wide.as_f64().is_some_and(|w| w <= 360.0), "{wide}");
    let over = page.call(dialog, "function(){return this.scrollWidth-this.clientWidth}", &[])?;
    assert!(over.as_f64().is_some_and(|w| w <= 1.0), "{over}");
    page.shot("life-phone")?;
    page.no_errors()
}
