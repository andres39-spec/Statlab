//! Stat › Basic Statistics' tests of means in the app (P2a), run in the engine's worker: a 2-sample t
//! from two columns and a 1-sample t from summarized data, with the numbers worked out by hand.

use serde_json::{Value, json};

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, requests, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("tests of means: a 2-sample t from two columns, refusing the same column twice", two_sample_runs),
    ("tests of means: a 1-sample t from summarized data, refusing a level of 100", summarized_runs),
    ("tests of means: a 2-sample t from one column split by a column of groups", stacked_runs),
    ("tests of means: a 2-sample t split by three groups keeps its dialog open and says why", stacked_refused),
];

fn two_sample_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Before", "type": "numeric", "values": [1, 2, 3, 4, 5] },
        { "name": "Shift", "type": "text", "values": ["A", "B", "A", "B", "A"] },
        { "name": "After", "type": "numeric", "values": [3, 4, 5, 6, 7] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "2-sample t"], "2-sample t")?;
    assert!(requests(&mut page)?.is_empty());
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let first = page.find(Some(dialog), "combobox", Name::Is("Sample 1"))?;
    let second = page.find(Some(dialog), "combobox", Name::Is("Sample 2"))?;
    // Only numeric columns are offered, and the worksheet's selection starts in C1.
    assert_eq!(page.prop(first, "value")?, "0");
    page.select(second, "0")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose two different columns.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.select(second, "2")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let hypothesized = page.find(Some(dialog), "textbox", Name::Is("Hypothesized difference"))?;
    assert_eq!(page.prop(hypothesized, "value")?, "0");
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    assert_eq!(
        last_call(&mut page)?,
        json!({
            "command": "stat.basic.two-t",
            "input": {
                "first": { "values": [1, 2, 3, 4, 5] }, "second": { "values": [3, 4, 5, 6, 7] },
                "hypothesized": 0, "alternative": "not-equal", "level": 0.95, "pooled": false,
            },
        })
    );
    // Means 3 and 5, each standard deviation √2.5, so the difference's standard error is 1, T = −2
    // with Welch's 8 degrees of freedom, and p = 0.0805.
    let text = page.text(entry)?;
    for expected in ["Before", "After", "8", "0.081"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    assert!(text.contains("−2.00") || text.contains("-2.00"), "{text}");
    page.no_errors()
}

fn stacked_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Before", "type": "numeric", "values": [1, 2, 3, 4, 5, 6] },
        { "name": "Shift", "type": "text", "values": ["B", "A", "B", "A", "B", "A"] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "2-sample t"], "2-sample t")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let stacked = page.find(Some(dialog), "radio", Name::Is("Both samples in one column"))?;
    page.click(stacked)?;
    let samples = page.find(Some(dialog), "combobox", Name::Is("Samples"))?;
    let groups = page.find(Some(dialog), "combobox", Name::Is("Groups"))?;
    assert_eq!(page.prop(samples, "value")?, "0");
    assert_eq!(page.prop(groups, "value")?, "1");
    page.select(groups, "0")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.select(groups, "1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    // The groups in their natural order: A (2, 4, 6) first, then B (1, 3, 5).
    assert_eq!(
        last_call(&mut page)?,
        json!({
            "command": "stat.basic.two-t",
            "input": {
                "first": { "values": [2, 4, 6] }, "second": { "values": [1, 3, 5] },
                "hypothesized": 0, "alternative": "not-equal", "level": 0.95, "pooled": false,
            },
        })
    );
    // Means 4 and 3, each standard deviation 2, so the standard error is √(8/3) = 1.633 and T = 0.61.
    let text = page.text(entry)?;
    for expected in ["A", "B", "0.61"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

/// A refusal of the settings before the analysis can start stays in the dialog, which keeps them to
/// fix, where the dialog closed and the message went only to the console (M4 review).
fn stacked_refused(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Before", "type": "numeric", "values": [1, 2, 3, 4, 5, 6] },
        { "name": "Shift", "type": "text", "values": ["B", "A", "C", "A", "B", "C"] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "2-sample t"], "2-sample t")?;
    let stacked = page.find(Some(dialog), "radio", Name::Is("Both samples in one column"))?;
    page.click(stacked)?;
    press_button(&mut page, Some(dialog), "OK")?;
    page.wait_for("the refusal", |page| Ok(page.css_one(Some(dialog), "[role='alert']")?.is_some()))?;
    let alert = page.css_one(Some(dialog), "[role='alert']")?.expect("the refusal");
    let text = page.text(alert)?;
    assert!(text.contains("exactly 2 groups"), "{text}");
    // Still open, with its settings, and nothing in the Output pane.
    let groups = page.find(Some(dialog), "combobox", Name::Is("Groups"))?;
    assert_eq!(page.prop(groups, "value")?, "1");
    assert!(page.css_one(None, ".output__entry")?.is_none());
    page.no_errors()
}

fn summarized_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Width", "type": "numeric", "values": [4, 5] }])))?;
    page.wait_eq("4".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "1-sample t"], "1-sample t")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let summarized = page.find(Some(dialog), "radio", Name::Is("Summarized data"))?;
    page.click(summarized)?;
    type_into(&mut page, dialog, "Sample size", "16")?;
    type_into(&mut page, dialog, "Mean", "10.5")?;
    type_into(&mut page, dialog, "Standard deviation", "2")?;
    type_into(&mut page, dialog, "Hypothesized mean", "10")?;
    let level = type_into(&mut page, dialog, "Confidence level (%)", "100")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(level, "95")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let alternative = page.find(Some(dialog), "combobox", Name::Is("Alternative hypothesis"))?;
    page.select(alternative, "greater")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    assert_eq!(
        last_call(&mut page)?,
        json!({
            "command": "stat.basic.one-t",
            "input": {
                "samples": [{ "n": 16, "mean": 10.5, "stdev": 2 }],
                "hypothesized": 10, "alternative": "greater", "level": 0.95,
            },
        })
    );
    // SE = 2/√16 = 0.5, so T = 1 with 15 degrees of freedom and p = 0.1666.
    let text = page.text(entry)?;
    for expected in ["1.00", "15", "0.167"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    assert!(!text.contains(&Value::Null.to_string()), "{text}");
    page.no_errors()
}
