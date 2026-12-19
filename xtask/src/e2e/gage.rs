//! Stat › Quality Tools › Gage study › Gage R&R (crossed) in the app (P3b), run in the engine's
//! worker, with the numbers worked out by hand.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[("gage R&R (crossed): three parts by two inspectors, both methods", crossed_runs)];

fn crossed_runs(site: &Site) -> Result<()> {
    // Three parts about 10, 12 and 14, inspector B reading 0.2 above A, each pair of trials 0.2 apart.
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Part", "type": "numeric", "values": [1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3] },
        { "name": "Inspector", "type": "text", "values": ["A", "A", "B", "B", "A", "A", "B", "B", "A", "A", "B", "B"] },
        { "name": "Reading", "type": "numeric", "values": [9.9, 10.1, 10.1, 10.3, 11.9, 12.1, 12.1, 12.3, 13.9, 14.1, 14.1, 14.3] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Quality Tools", "Gage study", "Gage R&R (crossed)"];
    let dialog = open_dialog(&mut page, &path, "Gage R&R (crossed)")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // The readings first: a column chosen there is left out of the parts' and operators' lists.
    let measurement = page.find(Some(dialog), "combobox", Name::Is("Measurement data"))?;
    page.select(measurement, "2")?;
    let part = page.find(Some(dialog), "combobox", Name::Is("Parts"))?;
    page.select(part, "0")?;
    let operator = page.find(Some(dialog), "combobox", Name::Is("Operators (optional)"))?;
    page.select(operator, "1")?;
    // Limits and a tolerance together are refused.
    type_into(&mut page, dialog, "Lower specification limit", "11")?;
    type_into(&mut page, dialog, "Upper specification limit", "13")?;
    let tolerance = type_into(&mut page, dialog, "Or the tolerance's width (upper minus lower)", "2")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Give the limits or the tolerance's width, not both.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(tolerance, "")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.gage.crossed");
    assert_eq!(call["input"]["method"], "anova");
    assert_eq!(call["input"]["lower"], json!(11));
    assert_eq!(call["input"]["upper"], json!(13));
    assert_eq!(call["input"]["cells"], json!([[[9.9, 10.1], [10.1, 10.3]], [[11.9, 12.1], [12.1, 12.3]], [[13.9, 14.1], [14.1, 14.3]]]));
    // Each cell's two trials are 0.2 apart: repeatability's SS 6·0.02 = 0.12 on 6 DF. The parts'
    // means 10.1, 12.1 and 14.1 give SS 4·8 = 32, the inspectors' 12 and 12.2 SS 6·0.02 = 0.12, and
    // the interaction none, so its p-value is 1 and it joins the error: MS 0.24/8 = 0.015. Inspector
    // (0.12 − 0.015)/6 = 0.0175, part (16 − 0.015)/4 = 3.99625, gage 0.0325 of 4.02875: %Study Var
    // √(0.0325/4.02875) = 8.98%, and ndc ⌊1.41·√3.99625/√0.0325⌋ = ⌊15.6⌋ = 15. %Tolerance:
    // 6·√0.0325 = 1.08167 over 13 − 11 = 2, 54.08%.
    let text = page.text(entry)?;
    for expected in ["Inspector", "0.015", "3.99625", "8.98", "54.08", "15"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }

    // The Xbar and R method, from the ranges.
    let dialog = open_dialog(&mut page, &path, "Gage R&R (crossed)")?;
    // The readings first: a column chosen there is left out of the parts' and operators' lists.
    let measurement = page.find(Some(dialog), "combobox", Name::Is("Measurement data"))?;
    page.select(measurement, "2")?;
    let part = page.find(Some(dialog), "combobox", Name::Is("Parts"))?;
    page.select(part, "0")?;
    let operator = page.find(Some(dialog), "combobox", Name::Is("Operators (optional)"))?;
    page.select(operator, "1")?;
    let xbar_r = page.find(Some(dialog), "radio", Name::Is("Xbar and R (from the ranges)"))?;
    page.click(xbar_r)?;
    press_button(&mut page, Some(dialog), "OK")?;
    finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["input"]["method"], "xbarR");
    page.no_errors()
}
