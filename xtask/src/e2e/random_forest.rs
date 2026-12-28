//! The random forest (P12) in the app, run in the engine's worker on a die-casting cell's records.

use serde_json::{Value, json};

use super::{Name, Setup, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("random forest_ which castings leak: the class to look for, a new row, and the pressure before the humidity", leaks),
    ("random forest_ a number judged in turns on whole melts, and the dialog as it was left", porosity),
    ("random forest_ at 360 pixels, no part of the dialog or of the graphs sticks out sideways", fits_a_phone),
];

const TITLE: &str = "Random forest";
const MENU: [&str; 3] = ["Stat", "Predictive Analytics", "Random forest"];

/// 60 castings of 12 melts, leaking when the pressure is low or the plunger fast in cavity B, and
/// one not made yet, at a pressure below any.
fn sheet() -> Value {
    let pressure: Vec<i64> = (0..61).map(|i| if i == 60 { 50 } else { 56 + (i * 7) % 30 }).collect();
    let speed: Vec<f64> = (0..61).map(|i| f64::from((22 + (i * 11) % 19) as u32) / 10.0).collect();
    let humidity: Vec<i64> = (0..61).map(|i| 30 + (i * 17) % 47).collect();
    let cavity = |i: usize| ["A", "B"][i % 2];
    let leaks = |i: usize| pressure[i] < 65 || (cavity(i) == "B" && speed[i] > 3.4);
    let known = |i: usize, value: Value| if i < 60 { value } else { Value::Null };
    json!([
        { "name": "Pressure", "type": "numeric", "values": pressure },
        { "name": "Speed", "type": "numeric", "values": speed },
        { "name": "Humidity", "type": "numeric", "values": humidity },
        { "name": "Cavity", "type": "text", "values": (0..61).map(cavity).collect::<Vec<_>>() },
        { "name": "Leak test", "type": "text", "values": (0..61).map(|i| known(i, json!(if leaks(i) { "Leaks" } else { "Good" }))).collect::<Vec<_>>() },
        {
            "name": "Porosity", "type": "numeric",
            "values": (0..61).map(|i| known(i, json!(if leaks(i) { 2.5 } else { 1.0 } + (i % 5) as f64 / 10.0))).collect::<Vec<_>>(),
        },
        { "name": "Melt", "type": "numeric", "values": (0..61).map(|i| i / 5 + 1).collect::<Vec<_>>() },
    ])
}

fn leaks(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(sheet()))?;
    page.wait_eq("56".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &MENU, TITLE)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response"))?;
    page.select(response, "4")?;
    // The first of the numeric columns starts among the predictors only when it is chosen.
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C1 Pressure", "C2 Speed", "C3 Humidity"], true)?;
    let categorical = page.find(Some(dialog), "listbox", Name::Is("Categorical predictors"))?;
    page.pick_options(categorical, &["C4-T Cavity"], true)?;
    page.wait_for("the usual number of predictors tried", |page| Ok(page.text(dialog)?.contains("Left empty, 2 of them")))?;
    type_into(&mut page, dialog, "Class to look for", "Dents")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Enter one of the two classes: Good; Leaks.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    type_into(&mut page, dialog, "Class to look for", "Leaks")?;
    type_into(&mut page, dialog, "Predictors tried at each split (optional)", "5")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Enter a whole number from 1 to the number of predictors.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    type_into(&mut page, dialog, "Predictors tried at each split (optional)", "")?;
    type_into(&mut page, dialog, "Number of trees", "100")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.predictive.random-forest");
    assert_eq!(call["input"]["trees"], json!(100));
    assert_eq!(call["input"]["event"], json!(1));
    assert_eq!(call["input"]["tries"], json!(null));
    page.shot("stat.predictive.random-forest")?;
    let text = page.text(entry)?;
    for expected in ["In plain words", "The details", "Pressure", "not told from chance", "beyond the data: Pressure", "61"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn porosity(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(sheet()))?;
    page.wait_eq("56".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &MENU, TITLE)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response"))?;
    page.select(response, "5")?;
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C1 Pressure", "C2 Speed"], true)?;
    let groups = page.find(Some(dialog), "combobox", Name::Is("Rows that belong together (optional)"))?;
    page.select(groups, "6")?;
    let turns = page.find(Some(dialog), "radio", Name::Has("In turns"))?;
    page.click(turns)?;
    type_into(&mut page, dialog, "Number of parts (folds)", "1")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Number of parts (folds)", "4")?;
    type_into(&mut page, dialog, "Number of trees", "50")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let input = last_call(&mut page)?["input"].clone();
    assert_eq!(input["classes"], json!(null));
    assert_eq!(input["validation"], json!("folds"));
    assert_eq!(input["folds"], json!(4));
    assert_eq!(input["groups"][59], json!(11));
    let text = page.text(entry)?;
    assert!(text.contains("In plain words") && text.contains("Melt"), "{text}");
    // The dialog opens again as it was left.
    let dialog = open_dialog(&mut page, &MENU, TITLE)?;
    let turns = page.find(Some(dialog), "radio", Name::Has("In turns"))?;
    assert_eq!(page.prop(turns, "checked")?, true);
    page.no_errors()
}

fn fits_a_phone(site: &Site) -> Result<()> {
    const PAST: &str = "function(){return [...this.querySelectorAll('*')].filter((e)=>e.getBoundingClientRect().right>innerWidth+1&&!e.closest('.table-scroll,table')).map((e)=>e.className.baseVal??e.className??e.tagName)}";
    let mut page = site.open(Setup { width: 360, height: 740, ..mx().worksheet(sheet()) })?;
    page.wait_eq("56".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &MENU, TITLE)?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response"))?;
    page.select(response, "4")?;
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C1 Pressure", "C2 Speed"], true)?;
    type_into(&mut page, dialog, "Number of trees", "40")?;
    page.shot("random-forest-phone-dialog")?;
    let past = page.call(dialog, PAST, &[])?;
    assert_eq!(past, json!([]));
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    page.shot("random-forest-phone")?;
    // A graph keeps the size its words can be read at, and scrolls sideways within its own frame.
    let frames = page.css(Some(entry), ".chart")?;
    assert!(frames.len() >= 3, "{} graphs", frames.len());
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
