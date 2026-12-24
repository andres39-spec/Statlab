//! Stat › Dominant-Cause Tools in the app (P5): Tukey's end-count test, the B vs C test, paired
//! comparisons and product/process search, run in the engine's worker on the Learn articles'
//! capping heads, cooling insert and fuel caps, with the chances counted by hand.

use serde_json::json;

use super::{El, Name, Page, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("dominant-cause tools: an end count of 8 between two capping heads, and B vs C with every B ahead", end_count_and_b_vs_c),
    ("dominant-cause tools: paired comparisons and product/process search rank flatness first", good_against_bad),
];

const HEAD_A: [f64; 8] = [14.2, 15.1, 13.8, 14.6, 15.4, 14.0, 14.9, 13.5];
const HEAD_B: [f64; 8] = [15.8, 16.3, 14.8, 15.6, 16.9, 15.2, 16.1, 14.1];

/// The text of the entry an analysis adds, with its command checked.
fn run(page: &mut Page, dialog: El, command: &str) -> Result<String> {
    press_button(page, Some(dialog), "OK")?;
    let entry = finished_entry(page)?;
    assert_eq!(last_call(page)?["command"], command);
    page.text(entry)
}

/// A JSON list of numbers, which the page writes 14 for 14.0.
fn numbers(list: &serde_json::Value) -> Vec<f64> {
    list.as_array().map(|values| values.iter().filter_map(serde_json::Value::as_f64).collect()).unwrap_or_default()
}

fn contains(text: &str, expected: &[&str]) {
    for fragment in expected {
        assert!(text.contains(fragment), "{fragment} in {text}");
    }
}

/// Head B holds the top: 5 of its caps above head A's highest (15.4) and 3 of head A's below B's
/// lowest (14.1), an end count of 8. Of the C(16, 8) = 12,870 splits of the 16 caps, 128·2 reach a
/// count of 8 with either head on top, so P = 128/6435 = 0.0199, printed 0.020. The panels' 3 new inserts
/// (lower is better) all beat the 3 current ones, which 1 split in C(6, 3) = 20 does: P = 0.05.
fn end_count_and_b_vs_c(site: &Site) -> Result<()> {
    let torque: Vec<f64> = HEAD_A.iter().chain(&HEAD_B).copied().collect();
    let heads: Vec<&str> = (0..16).map(|row| if row < 8 { "A" } else { "B" }).collect();
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Torque", "type": "numeric", "values": torque },
        { "name": "Head", "type": "text", "values": heads },
        { "name": "New insert", "type": "numeric", "values": [0.42, 0.38, 0.45] },
        { "name": "Current insert", "type": "numeric", "values": [0.71, 0.66, 0.80] },
    ])))?;
    page.wait_eq("14.2".to_owned(), |page| cell(page, 0, 0))?;

    let dialog = open_dialog(&mut page, &["Stat", "Dominant-Cause Tools", "Tukey end-count test"], "Tukey end-count test")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let first = page.find(Some(dialog), "combobox", Name::Is("First group"))?;
    let second = page.find(Some(dialog), "combobox", Name::Is("Second group"))?;
    page.select(first, "2")?;
    page.select(second, "2")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose two different columns.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let stacked = page.find(Some(dialog), "radio", Name::Is("Both groups in one column, with a column naming each row's group"))?;
    page.click(stacked)?;
    let samples = page.find(Some(dialog), "combobox", Name::Is("Values"))?;
    let groups = page.find(Some(dialog), "combobox", Name::Is("Groups"))?;
    page.select(samples, "0")?;
    page.select(groups, "1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let text = run(&mut page, dialog, "stat.dominant-cause.end-count")?;
    contains(&text, &["B holds the top", "an end count of 8", "0.020", "95%"]);
    let call = last_call(&mut page)?;
    assert_eq!(numbers(&call["input"]["first"]), HEAD_A.to_vec());
    assert_eq!(numbers(&call["input"]["second"]), HEAD_B.to_vec());

    let dialog = open_dialog(&mut page, &["Stat", "Dominant-Cause Tools", "B vs C test"], "B vs C test")?;
    let better = page.find(Some(dialog), "combobox", Name::Is("B: units made the better way"))?;
    let current = page.find(Some(dialog), "combobox", Name::Is("C: units made the current way"))?;
    page.select(better, "2")?;
    page.select(current, "3")?;
    let lower = page.find(Some(dialog), "radio", Name::Is("Lower"))?;
    page.click(lower)?;
    let text = run(&mut page, dialog, "stat.dominant-cause.b-vs-c")?;
    contains(&text, &["0.05", "0.45", "0.66"]);
    let call = last_call(&mut page)?;
    assert_eq!(call["input"]["higher"], json!(false));
    assert_eq!(numbers(&call["input"]["better"]), [0.42, 0.38, 0.45]);
    page.no_errors()
}

/// Six good and six leaking fuel caps: every leaking cap less flat than every good one, an end
/// count of 6 + 6 = 12, which 2 of the C(12, 6) = 924 splits reach (P = 0.002165, printed 0.002);
/// hardness's 4 + 3 = 7 is reached by 32 (P = 0.03463, printed 0.035).
fn good_against_bad(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Flatness", "type": "numeric", "values": [0.04, 0.06, 0.03, 0.05, 0.07, 0.05, 0.12, 0.09, 0.15, 0.11, 0.10, 0.13] },
        { "name": "Hardness", "type": "numeric", "values": [62, 64, 61, 65, 63, 66, 67, 70, 63.5, 69, 71, 65.5] },
        { "name": "Status", "type": "text", "values": ["Good", "Good", "Good", "Good", "Good", "Good", "Leak", "Leak", "Leak", "Leak", "Leak", "Leak"] },
    ])))?;
    page.wait_eq("0.04".to_owned(), |page| cell(page, 0, 0))?;

    for (item, command, list) in [
        ("Paired comparisons", "stat.dominant-cause.paired-comparisons", "Characteristics"),
        ("Product/process search", "stat.dominant-cause.product-process-search", "Process parameters"),
    ] {
        let dialog = open_dialog(&mut page, &["Stat", "Dominant-Cause Tools", item], item)?;
        let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
        let columns = page.find(Some(dialog), "listbox", Name::Is(list))?;
        page.pick_options(columns, &["C1 Flatness", "C2 Hardness"], true)?;
        // The good/bad column starts at Status and its value at Good, the one that reads as good.
        let good = page.find(Some(dialog), "textbox", Name::Is("Value that means good"))?;
        page.wait_eq(json!("Good"), |page| page.prop(good, "value"))?;
        page.fill(good, " ")?;
        page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
        page.fill(good, "good")?;
        page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
        let text = run(&mut page, dialog, command)?;
        contains(&text, &["Flatness", "an end count of 12", "0.002", "0.035"]);
        assert!(text.find("Flatness") < text.find("Hardness"), "flatness ranks first in {text}");
        let call = last_call(&mut page)?;
        assert_eq!(call["input"]["bad"].as_array().map(Vec::len), Some(12));
    }
    page.no_errors()
}
