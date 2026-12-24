//! P5's multi-vari and variability charts, measurement agreement plot and realistic tolerance
//! parallelogram in the app, run in the engine's worker, with the numbers worked out by hand.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("multi-vari chart: two nested factors split the variance 28, 7 and 2", multi_vari_runs),
    ("variability chart: the same values crossed give 32, 8, 0 and 2", variability_runs),
    ("measurement agreement plot: six parts read twice give a ratio of 50.00", agreement_runs),
    ("tolerance parallelogram: a line through six pairs holds the cause between 1.70573 and 5.29427", parallelogram_runs),
];

/// Two levels of A, two of B within each, two values a cell: the cells' means 2, 6, 10 and 14 and
/// A's 4 and 12. MS(A) = 128, MS(B within A) = 16 and MS(within) = 2, so σ²(A) = (128 − 16)/4 = 28,
/// σ²(B) = (16 − 2)/2 = 7 and σ²(within) = 2: A takes 28/37 = 75.68%.
fn study() -> serde_json::Value {
    json!([
        { "name": "Y", "type": "numeric", "values": [1, 3, 5, 7, 9, 11, 13, 15] },
        { "name": "A", "type": "numeric", "values": [1, 1, 1, 1, 2, 2, 2, 2] },
        { "name": "B", "type": "numeric", "values": [1, 1, 2, 2, 1, 1, 2, 2] },
    ])
}

fn multi_vari_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(study()))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Quality Tools", "Multi-vari chart"], "Multi-vari chart")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // The first numeric column is the response; the factors are still to choose.
    assert_eq!(page.prop(ok, "disabled")?, true);
    let factors = page.find(Some(dialog), "listbox", Name::Starts("Factors"))?;
    page.pick_options(factors, &["C2 A", "C3 B"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.multi-vari");
    let text = page.text(entry)?;
    for expected in ["B (within A)", "128", "28", "75.68", "18.92", "5.41", "In plain words"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

/// Crossed, A × B explains nothing (each cell is its row's and column's mean apart), so its
/// component is 0 and σ²(A) = 128/4 = 32, σ²(B) = 32/4 = 8: A takes 32/42 = 76.19%.
fn variability_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(study()))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Quality Tools", "Variability chart"], "Variability chart")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let factors = page.find(Some(dialog), "listbox", Name::Starts("Factors"))?;
    page.pick_options(factors, &["C2 A", "C3 B"], true)?;
    let crossed = page.find(Some(dialog), "radio", Name::Starts("Crossed"))?;
    page.click(crossed)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.variability");
    assert_eq!(call["input"]["model"], "crossed");
    let text = page.text(entry)?;
    for expected in ["A × B", "B at each A", "76.19", "19.05", "4.76"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

/// Six parts, each pair within 0.2 of the 45° line: the band enclosing every point is 0.2828 wide
/// across the line (0.2·√2) and 14.1421 long (10·√2), a ratio of 50.00; the mean difference
/// 0.0167 gives t = 0.28 on 5 degrees of freedom.
fn agreement_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "First", "type": "numeric", "values": [10.0, 12.0, 14.0, 16.0, 18.0, 20.0] },
        { "name": "Second", "type": "numeric", "values": [10.1, 11.9, 14.2, 15.8, 18.0, 20.1] },
    ])))?;
    page.wait_eq("10".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Dominant-Cause Tools", "Measurement agreement plot"], "Measurement agreement plot")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Confidence level (%)", "30")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Enter a number from 50 to 99.99.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    type_into(&mut page, dialog, "Confidence level (%)", "95")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.dominant-cause.measurement-agreement");
    assert_eq!(call["input"]["level"], 0.95);
    let text = page.text(entry)?;
    for expected in ["14.1421", "0.2828", "50.00", "0.0167", "0.793"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

/// Out = 0.12 + 1.96571·X with S = 0.157661; a band of ±3 S (0.472984) meets the limits 3 and 11
/// at X = (3 + 0.472984 − 0.12)/1.96571 = 1.70573 and (11 − 0.472984 − 0.12)/1.96571 = 5.29427.
fn parallelogram_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "X", "type": "numeric", "values": [1, 2, 3, 4, 5, 6] },
        { "name": "Out", "type": "numeric", "values": [2.1, 3.9, 6.2, 7.9, 10.1, 11.8] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(
        &mut page,
        &["Stat", "Dominant-Cause Tools", "Realistic tolerance parallelogram"],
        "Realistic tolerance parallelogram",
    )?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // No limit yet.
    assert_eq!(page.prop(ok, "disabled")?, true);
    type_into(&mut page, dialog, "Output's lower specification limit", "11")?;
    type_into(&mut page, dialog, "Output's upper specification limit", "3")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("The lower limit must be below the upper one.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    type_into(&mut page, dialog, "Output's lower specification limit", "3")?;
    type_into(&mut page, dialog, "Output's upper specification limit", "11")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.dominant-cause.tolerance-parallelogram");
    let text = page.text(entry)?;
    for expected in ["1.96571", "0.157661", "0.472984", "1.70573", "5.29427"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
