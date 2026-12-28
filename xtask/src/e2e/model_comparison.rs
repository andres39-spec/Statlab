//! Automated model comparison (P12) in the app, run in the engine's worker on a die-casting cell's
//! records.

use serde_json::{Value, json};

use super::{Name, Setup, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("model comparison_ which model predicts the leaks, a row to predict, and the models ticked", leaks),
    ("model comparison_ a number on whole melts, and the dialog as it was left", porosity),
    ("model comparison_ at 360 pixels, no part of the dialog or of the graphs sticks out sideways", fits_a_phone),
];

const TITLE: &str = "Automated model comparison";
const MENU: [&str; 3] = ["Stat", "Predictive Analytics", "Automated model comparison"];
const COMMAND: &str = "stat.predictive.model-comparison";

/// 60 castings of 12 melts, leaking when the pressure is low or the plunger fast in cavity B, and
/// one not made yet, at a pressure below any.
fn sheet() -> Value {
    let pressure: Vec<i64> = (0..61).map(|i| if i == 60 { 50 } else { 56 + (i * 7) % 30 }).collect();
    let speed: Vec<f64> = (0..61).map(|i| f64::from((22 + (i * 11) % 19) as u32) / 10.0).collect();
    let cavity = |i: usize| ["A", "B"][i % 2];
    let leaks = |i: usize| pressure[i] < 65 || (cavity(i) == "B" && speed[i] > 3.4);
    let known = |i: usize, value: Value| if i < 60 { value } else { Value::Null };
    json!([
        { "name": "Pressure", "type": "numeric", "values": pressure },
        { "name": "Speed", "type": "numeric", "values": speed },
        { "name": "Cavity", "type": "text", "values": (0..61).map(cavity).collect::<Vec<_>>() },
        { "name": "Leak test", "type": "text", "values": (0..61).map(|i| known(i, json!(if leaks(i) { "Leaks" } else { "Good" }))).collect::<Vec<_>>() },
        {
            "name": "Porosity", "type": "numeric",
            "values": (0..61).map(|i| known(i, json!(if leaks(i) { 2.5 } else { 1.0 } + (i % 5) as f64 / 10.0))).collect::<Vec<_>>(),
        },
        { "name": "Melt", "type": "numeric", "values": (0..61).map(|i| i / 5 + 1).collect::<Vec<_>>() },
    ])
}

/// Every model but those the test keeps, which would take the time of the whole suite.
const SLOW: [&str; 4] = ["Regression with interactions", "Quadratic regression", "Random forest", "Gradient boosting"];

fn leaks(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(sheet()))?;
    page.wait_eq("56".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &MENU, TITLE)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response"))?;
    page.select(response, "3")?;
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C1 Pressure", "C2 Speed"], true)?;
    let categorical = page.find(Some(dialog), "listbox", Name::Is("Categorical predictors"))?;
    page.pick_options(categorical, &["C3-T Cavity"], true)?;
    // At least one model has to be ticked.
    for name in SLOW.into_iter().chain(["Regression: each", "Decision tree"]) {
        let model = page.find(Some(dialog), "checkbox", Name::Has(name))?;
        assert_eq!(page.prop(model, "checked")?, true, "{name}");
        page.click(model)?;
    }
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Tick at least one model.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    for name in ["Regression: each", "Decision tree"] {
        let model = page.find(Some(dialog), "checkbox", Name::Has(name))?;
        page.click(model)?;
    }
    type_into(&mut page, dialog, "Number of parts (folds)", "2")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Enter a whole number from 3 to 20.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    type_into(&mut page, dialog, "Number of parts (folds)", "5")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], COMMAND);
    assert_eq!(call["input"]["candidates"], json!(["linear", "tree"]));
    assert_eq!(call["input"]["measure"], json!("loss"));
    page.shot(COMMAND)?;
    let text = page.text(entry)?;
    for expected in ["In plain words", "The details", "Guessing", "Decision tree", "61", "Pressure"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    // Five parts of 12 rows leave the chances unsettled, though the tree names most classes right.
    assert!(text.contains("compare them again, ranked by the share of rows put in the wrong class"), "{text}");
    page.no_errors()
}

fn porosity(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(sheet()))?;
    page.wait_eq("56".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &MENU, TITLE)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response"))?;
    page.select(response, "4")?;
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C1 Pressure", "C2 Speed"], true)?;
    let groups = page.find(Some(dialog), "combobox", Name::Is("Rows that belong together (optional)"))?;
    page.select(groups, "5")?;
    for name in &SLOW[1..] {
        let model = page.find(Some(dialog), "checkbox", Name::Has(name))?;
        page.click(model)?;
    }
    type_into(&mut page, dialog, "Number of parts (folds)", "4")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let input = last_call(&mut page)?["input"].clone();
    assert_eq!(input["classes"], json!(null));
    assert_eq!(input["candidates"], json!(["linear", "interactions", "tree"]));
    assert_eq!(input["folds"], json!(4));
    assert_eq!(input["groups"][59], json!(11));
    let text = page.text(entry)?;
    assert!(text.contains("In plain words") && text.contains("Melt"), "{text}");
    // The dialog opens again as it was left.
    let dialog = open_dialog(&mut page, &MENU, TITLE)?;
    for (name, on) in [("Regression with interactions", true), ("Quadratic regression", false), ("Random forest", false)] {
        let model = page.find(Some(dialog), "checkbox", Name::Has(name))?;
        assert_eq!(page.prop(model, "checked")?, on, "{name}");
    }
    page.no_errors()
}

fn fits_a_phone(site: &Site) -> Result<()> {
    const PAST: &str = "function(){return [...this.querySelectorAll('*')].filter((e)=>e.getBoundingClientRect().right>innerWidth+1&&!e.closest('.table-scroll,table')).map((e)=>e.className.baseVal??e.className??e.tagName)}";
    let mut page = site.open(Setup { width: 360, height: 740, ..mx().worksheet(sheet()) })?;
    page.wait_eq("56".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &MENU, TITLE)?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response"))?;
    page.select(response, "3")?;
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C1 Pressure", "C2 Speed"], true)?;
    for name in &SLOW[2..] {
        let model = page.find(Some(dialog), "checkbox", Name::Has(name))?;
        page.click(model)?;
    }
    page.shot("model-comparison-phone-dialog")?;
    assert_eq!(page.call(dialog, PAST, &[])?, json!([]));
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    page.shot("model-comparison-phone")?;
    // A graph keeps the size its words can be read at, and scrolls sideways within its own frame.
    let frames = page.css(Some(entry), ".chart")?;
    assert!(frames.len() >= 2, "{} graphs", frames.len());
    for frame in frames {
        let past = page.call(
            frame,
            "function(){const r=this.getBoundingClientRect(); return r.right>innerWidth+1||(this.scrollWidth>this.clientWidth+1&&getComputedStyle(this).overflowX!=='auto') ? `${this.textContent.slice(0,60)}: ${r.left} to ${r.right}` : null}",
            &[],
        )?;
        assert_eq!(past, Value::Null);
    }
    let page_wide = page.call(entry, "function(){return document.documentElement.scrollWidth<=360}", &[])?;
    assert_eq!(page_wide, json!(true));
    page.no_errors()
}
