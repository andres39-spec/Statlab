//! Stat › Reliability/Survival › Cox regression and Repairable systems (P11) in the app, run in the
//! engine's worker, with the numbers worked out by hand.

use serde_json::json;

use super::{Name, Site, Test, cell, entries, finished_entry, last_call, mx, open_dialog, press_button};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("hazard: Cox regression of two makers, reading the word for still running and refusing a column of three", cox_runs),
    ("hazard: Repairable systems of two pumps, by the power law and at a constant rate", repairable_runs),
];

fn cox_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Hours", "type": "numeric", "values": [1, 2, 3, 4] },
        { "name": "Ended", "type": "text", "values": ["Failed", "Failed", "Failed", "Running"] },
        { "name": "Maker", "type": "text", "values": ["A", "B", "A", "B"] },
        { "name": "Site", "type": "text", "values": ["x", "y", "z", "x"] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Reliability/Survival", "Cox regression"], "Cox regression")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least one continuous or categorical predictor.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let categorical = page.find(Some(dialog), "listbox", Name::Is("Categorical predictors"))?;
    page.pick_options(categorical, &["C3-T Maker"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // Three sites cannot say who failed; two endings can, and the dialog reads which is which.
    let status = page.find(Some(dialog), "combobox", Name::Is("How it ended (optional)"))?;
    page.select(status, "3")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("That column has 3 different values")))?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.select(status, "1")?;
    page.wait_for("the reading", |page| Ok(page.text(dialog)?.contains("Left empty, StatLab takes Running.")))?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.reliability.cox");
    assert_eq!(call["input"]["time"], json!([1, 2, 3, 4]));
    assert_eq!(call["input"]["event"], json!([1, 1, 1, 0]));
    assert_eq!(call["input"]["categorical"], json!([{ "levels": ["A", "B"], "codes": [0, 1, 0, 1] }]));
    // With θ the risk of a B against an A, the three failures give θ/((2 + 2θ)(1 + 2θ)(1 + θ)),
    // highest where 4θ² + θ − 1 = 0: θ = (√17 − 1)/8 = 0.390388 and b = ln θ = −0.940614.
    let text = page.text(entry)?;
    for expected in ["Maker", "0.3904", "0.940614", "Still running (censored)", "In plain words", "The details"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn repairable_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Hours", "type": "numeric", "values": [100, 200, 400, 50, 400] },
        { "name": "What", "type": "text", "values": ["Repair", "Repair", "End", "Repair", "End"] },
        { "name": "Pump", "type": "text", "values": ["P1", "P1", "P1", "P2", "P2"] },
        { "name": "Site", "type": "text", "values": ["x", "y", "z", "x", "y"] },
    ])))?;
    page.wait_eq("100".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Reliability/Survival", "Repairable systems"], "Repairable systems")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let status = page.find(Some(dialog), "combobox", Name::Is("Repair or end of watch (optional)"))?;
    page.select(status, "3")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("That column has 3 different values")))?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.select(status, "1")?;
    page.wait_for("the reading", |page| Ok(page.text(dialog)?.contains("Left empty, StatLab takes End.")))?;
    let system = page.find(Some(dialog), "combobox", Name::Is("System (optional)"))?;
    page.select(system, "2")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.reliability.repairable");
    assert_eq!(call["input"]["systems"][0]["times"], json!([100, 200]));
    assert_eq!(call["input"]["systems"][1], json!({ "times": [50], "end": 400, "failure": false, "group": 0 }));
    // Σ ln(400/t) = ln 4 + ln 2 + ln 8 = 6 ln 2, so the shape is 3/(6 ln 2) = 0.721348, and the
    // scale 400/1.5^(1/0.721348) = 228.006; the mean goes up by ½ at 50, 100 and 200.
    let text = page.text(entry)?;
    for expected in ["0.721348", "228.006", "Mean cumulative number of repairs a system", "In plain words", "The details"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    // At a constant rate: 3 repairs in 800 hours, one every 266.667.
    let dialog = open_dialog(&mut page, &["Stat", "Reliability/Survival", "Repairable systems"], "Repairable systems")?;
    let steady = page.find(Some(dialog), "radio", Name::Is("Constant (Poisson process)"))?;
    page.click(steady)?;
    let ahead = page.find(Some(dialog), "textbox", Name::Is("Expect the repairs of the next (optional)"))?;
    page.fill(ahead, "400")?;
    press_button(&mut page, Some(dialog), "OK")?;
    page.wait_eq(2, |page| Ok(entries(page)?.len()))?;
    let entry = finished_entry(&mut page)?;
    let text = page.text(entry)?;
    for expected in ["266.667", "0.00375", "Repairs to expect in the next 400"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
