//! Stat › Quality Tools › Gage study › Gage R&R (crossed) (P3b) and Gage R&R (nested) (P3c) in the
//! app, run in the engine's worker, with the numbers worked out by hand.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("gage R&R (crossed): three parts by two inspectors, both methods", crossed_runs),
    ("gage R&R (nested): two parts for each of two testers", nested_run),
];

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

fn nested_run(site: &Site) -> Result<()> {
    // Tester A pulls parts 1 and 2, tester B parts 3 and 4, two pieces each, 0.2 apart.
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Tester", "type": "text", "values": ["A", "A", "A", "A", "B", "B", "B", "B"] },
        { "name": "Part", "type": "numeric", "values": [1, 1, 2, 2, 3, 3, 4, 4] },
        { "name": "Pull", "type": "numeric", "values": [10.0, 10.2, 12.0, 12.2, 10.2, 10.4, 12.2, 12.4] },
    ])))?;
    page.wait_eq("A".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Quality Tools", "Gage study", "Gage R&R (nested)"];
    let dialog = open_dialog(&mut page, &path, "Gage R&R (nested)")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // The readings first: a column chosen there is left out of the parts' and operators' lists.
    let measurement = page.find(Some(dialog), "combobox", Name::Is("Measurement data"))?;
    page.select(measurement, "2")?;
    let part = page.find(Some(dialog), "combobox", Name::Is("Parts"))?;
    page.select(part, "1")?;
    // A nested study needs its operators: OK waits for them.
    assert_eq!(page.prop(ok, "disabled")?, true);
    let operator = page.find(Some(dialog), "combobox", Name::Is("Operators"))?;
    page.select(operator, "0")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // No method to choose: the nested study is fitted by ANOVA only.
    assert!(!page.text(dialog)?.contains("Xbar and R"));
    type_into(&mut page, dialog, "Or the tolerance's width (upper minus lower)", "4")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.gage.nested");
    assert_eq!(call["input"]["cells"], json!([[[10, 10.2], [12, 12.2]], [[10.2, 10.4], [12.2, 12.4]]]));
    assert_eq!(call["input"]["tolerance"], json!(4));
    assert!(call["input"].get("method").is_none());
    // The testers' means 11.1 and 11.3 about 11.2 give SS 2·2·0.02 = 0.08 on 1 DF; the parts about
    // their tester's mean, 2·4·1 = 8 on 2 DF, MS 4; each pair 0.2 apart, SS 4·0.02 = 0.08 on 4 DF,
    // MS 0.02. Parts within testers: F = 4/0.02 = 200. Reproducibility (0.08 − 4)/4 < 0 is 0; part
    // (4 − 0.02)/2 = 1.99, gage 0.02 of 2.01: %Study Var √(0.02/2.01) = 9.98%, %Tolerance
    // 6·√0.02/4 = 21.21%, and ndc ⌊1.41·√1.99/√0.02⌋ = ⌊14.06⌋ = 14.
    let text = page.text(entry)?;
    for expected in ["Part (Tester)", "200", "1.99", "9.98", "21.21", "14"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
