//! Gradient boosting (P12) in the app, run in the engine's worker.

use serde_json::{Value, json};

use super::{Name, Setup, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("gradient_boosting: the Learn article's pouches, two of them predicted", pouches_run),
    ("gradient_boosting: a pass or fail response, with a category, its batches kept together", classes_run),
    ("gradient_boosting: at 360 pixels, no part of the dialog sticks out sideways", dialog_fits_a_phone),
];

const MENU: &[&str] = &["Stat", "Predictive Analytics", "Gradient boosting"];

/// The Learn article's 60 pouches, from the article itself, and the two it predicts.
fn pouches() -> Result<Value> {
    let path = crate::root().join("content/learn/en/gradient-boosting.md");
    let article = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let block = article.split("```\n").find(|part| part.starts_with("187 1.2")).ok_or("the article has no pouches")?;
    let numbers: Vec<f64> = block.split_whitespace().filter_map(|word| word.parse().ok()).collect();
    let column = |name: &str, k: usize, more: [Option<f64>; 2]| {
        let values: Vec<Option<f64>> = numbers.iter().skip(k).step_by(4).copied().map(Some).chain(more).collect();
        json!({ "name": name, "type": "numeric", "values": values })
    };
    Ok(json!([
        column("Strength", 3, [None, None]),
        column("Temperature", 0, [Some(165.0), Some(195.0)]),
        column("Dwell", 1, [Some(1.0), Some(1.4)]),
        column("Pressure", 2, [Some(3.0), Some(2.0)]),
    ]))
}

fn pouches_run(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(pouches()?))?;
    page.wait_eq("13".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, MENU, "Gradient boosting")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let predictors = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(predictors, &["C2 Temperature", "C3 Dwell", "C4 Pressure"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // A share of the rows out of its range, a tree too deep, and choosing the trees on no rows.
    type_into(&mut page, dialog, "Learning rate, from 0.001 to 1", "2")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Enter a number between 0.001 and 1.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    type_into(&mut page, dialog, "Learning rate, from 0.001 to 1", "0.1")?;
    type_into(&mut page, dialog, "Size of each tree", "12")?;
    page.wait_for("the size's message", |page| Ok(page.text(dialog)?.contains("Trees may be 1 to 10 questions deep")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    type_into(&mut page, dialog, "Size of each tree", "3")?;
    let none = page.find(Some(dialog), "radio", Name::Has("On the same rows"))?;
    page.click(none)?;
    page.wait_for("the choice's message", |page| Ok(page.text(dialog)?.contains("Choosing the number of trees needs rows held back")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let auto = page.find(Some(dialog), "radio", Name::Has("Let StatLab choose"))?;
    page.click(auto)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.predictive.gradient-boosting");
    assert_eq!((&call["input"]["trees"], &call["input"]["validation"]), (&json!(300), &json!("auto")));
    page.shot(call["command"].as_str().unwrap_or_default())?;
    let text = page.text(entry)?;
    for expected in ["240, chosen among 0 to 300", "2.7192", "80.97", "16.4", "Temperature", "In plain words", "So the model does help"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

/// 80 caps by torque and supplier, eight a batch: those tightened past 12 crack, and supplier B's
/// past 10.
fn classes_run(site: &Site) -> Result<()> {
    let torque = |i: usize| ((i * 37) % 80) as f64 / 10.0 + 6.0;
    let supplier = |i: usize| ["A", "B", "C"][(i * 7 + i / 5) % 3];
    let cracks = |i: usize| torque(i) > if supplier(i) == "B" { 10.0 } else { 12.0 };
    let texts =
        |name: &str, of: &dyn Fn(usize) -> String| json!({ "name": name, "type": "text", "values": (0..80).map(of).collect::<Vec<_>>() });
    let mut page = site.open(mx().worksheet(json!([
        texts("Cap", &|i| if cracks(i) { "Cracked" } else { "Good" }.to_owned()),
        { "name": "Torque", "type": "numeric", "values": (0..80).map(torque).collect::<Vec<_>>() },
        texts("Supplier", &|i| supplier(i).to_owned()),
        texts("Batch", &|i| format!("L{:02}", i / 8 + 1)),
    ])))?;
    page.wait_eq("Good".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, MENU, "Gradient boosting")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response"))?;
    page.select(response, "0")?;
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C2 Torque"], true)?;
    let categorical = page.find(Some(dialog), "listbox", Name::Is("Categorical predictors"))?;
    page.pick_options(categorical, &["C3-T Supplier"], true)?;
    let batches = page.find(Some(dialog), "combobox", Name::Is("Rows that belong together (optional)"))?;
    page.select(batches, "3")?;
    type_into(&mut page, dialog, "Class whose chance is shown (optional)", "Cracked")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["input"]["response"]["names"], json!(["Good", "Cracked"]));
    assert_eq!(call["input"]["groups"][8], 1);
    let text = page.text(entry)?;
    for expected in ["Predicted Cracked", "10 groups of Batch", "Area under the ROC curve", "In plain words"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn dialog_fits_a_phone(site: &Site) -> Result<()> {
    let columns = json!([
        { "name": "Line", "type": "text", "values": ["A", "A", "B", "B"] },
        { "name": "Strength", "type": "numeric", "values": [9, 6, 9, 0] },
        { "name": "Finish", "type": "numeric", "values": [3, 2, 7, 4] },
    ]);
    let mut page = site.open(Setup { width: 360, height: 740, ..mx().worksheet(columns) })?;
    page.wait_eq("A".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, MENU, "Gradient boosting")?;
    page.shot("gradient-boosting-phone")?;
    // The response the list shows is the one chosen, a class in text here, so no list of predictors has it.
    let response = page.find(Some(dialog), "combobox", Name::Is("Response"))?;
    assert_eq!(page.prop(response, "value")?, json!("0"));
    let predictors = page.find(Some(dialog), "listbox", Name::Is("Categorical predictors"))?;
    assert_eq!(page.prop(predictors, "length")?, json!(2));
    page.pick_options(predictors, &["C2 Strength"], true)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let past = page.call(
        dialog,
        "function(){return [...this.querySelectorAll('*')].filter((e)=>e.getBoundingClientRect().right>innerWidth+1).map((e)=>e.className||e.tagName)}",
        &[],
    )?;
    assert_eq!(past, json!([]));
    page.no_errors()
}
