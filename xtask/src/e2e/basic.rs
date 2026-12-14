//! Stat › Basic Statistics' tests of proportions, rates and variances in the app (P2b), run in the
//! engine's worker: a 1 proportion from a text column with its event, a 1-sample Poisson rate with
//! a length of observation, and 2 variances with the F test, with the numbers worked out by hand.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, requests, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("basic tests: a 1 proportion from a text column with its event", one_proportion_runs),
    ("basic tests: a 1-sample Poisson rate per unit of a length, refusing a length of 0", one_poisson_runs),
    ("basic tests: 2 variances with the F test, refusing the same column twice", two_variances_runs),
];

fn one_proportion_runs(site: &Site) -> Result<()> {
    let results = ["Good", "Bad", "Good", "Good", "Bad", "Good", "Bad", "Good", "Good", "Bad"];
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Seal", "type": "text", "values": results },
        { "name": "Width", "type": "numeric", "values": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10] },
    ])))?;
    page.wait_eq("Good".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "1 proportion"], "1 proportion")?;
    assert!(requests(&mut page)?.is_empty());
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // A text column is offered, and the worksheet's selection starts in C1.
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Event (optional)", "Bad")?;
    let hypothesized = type_into(&mut page, dialog, "Hypothesized proportion (optional)", "1.5")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(hypothesized, "0.5")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let method = page.find(Some(dialog), "combobox", Name::Is("Method"))?;
    page.select(method, "normal")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.basic.one-proportion");
    assert_eq!(call["input"]["samples"], json!([{ "values": results, "event": "Bad" }]));
    assert_eq!(call["input"]["method"], "normal");
    assert_eq!(call["input"]["hypothesized"], json!(0.5));
    // 4 of 10 are Bad: Z = (0.4 − 0.5)/√(0.5 · 0.5/10) = −0.632, p = 0.527.
    let text = page.text(entry)?;
    for expected in ["Seal", "Bad", "10", "0.527"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    assert!(text.contains("−0.63") || text.contains("-0.63"), "{text}");
    page.no_errors()
}

fn one_poisson_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Stops", "type": "numeric", "values": [3, 1, 4, 2] }])))?;
    page.wait_eq("3".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "1-sample Poisson rate"], "1-sample Poisson rate")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let length = type_into(&mut page, dialog, "Length of observation of each count", "0")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(length, "2")?;
    type_into(&mut page, dialog, "Hypothesized rate (optional)", "1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.basic.one-poisson");
    assert_eq!(call["input"]["samples"], json!([{ "values": [3, 1, 4, 2] }]));
    assert_eq!(call["input"]["length"], json!(2));
    assert_eq!(call["input"]["method"], "exact");
    // 10 occurrences in 4 counts of length 2: a rate of 1.25 per unit. Against a mean of 8 the
    // counts as unlikely as 10 are 10 and up and 6 and down, so p = 0.2834 + 0.3134 = 0.597.
    let text = page.text(entry)?;
    for expected in ["Stops", "1.25", "0.597"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn two_variances_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Line A", "type": "numeric", "values": [1, 2, 3, 4, 5] },
        { "name": "Line B", "type": "numeric", "values": [2, 4, 6, 8, 10] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "2 variances"], "2 variances")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let first = page.find(Some(dialog), "combobox", Name::Is("Sample 1"))?;
    let second = page.find(Some(dialog), "combobox", Name::Is("Sample 2"))?;
    page.select(first, "0")?;
    page.select(second, "0")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose two different columns.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.select(second, "1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let hypothesized = page.find(Some(dialog), "textbox", Name::Is("Hypothesized ratio of standard deviations (σ₁/σ₂)"))?;
    assert_eq!(page.prop(hypothesized, "value")?, "1");
    let normal = page.find(Some(dialog), "checkbox", Name::Is("Use the F test and intervals for normal data"))?;
    page.click(normal)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.basic.two-variances");
    assert_eq!(call["input"]["first"], json!({ "values": [1, 2, 3, 4, 5] }));
    assert_eq!(call["input"]["second"], json!({ "values": [2, 4, 6, 8, 10] }));
    assert_eq!(call["input"]["normal"], json!(true));
    // Variances 2.5 and 10: F = 0.25 with 4 and 4 degrees of freedom, and p = 2 · P(F ≤ 0.25) = 0.208.
    let text = page.text(entry)?;
    for expected in ["Line A", "Line B", "0.25", "0.208"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
