//! The decision tree (P12) in the app, run in the engine's worker on the Learn article's pouches.

use serde_json::json;

use super::{Name, Setup, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("decision tree_ the pouches split at 167 °C and 0.55 s, 2 of 20 wrong on their own rows and 7 when held out", pouches),
    ("decision tree_ numbers as classes, given chances, rows held back and a categorical predictor", other_choices),
    ("decision tree_ at 360 pixels, no part of the dialog or of the tree sticks out sideways", fits_a_phone),
    ("decision tree_ a text column that comes first is the response, in the random forest's dialog too", text_first),
];

const TITLE: &str = "Decision tree";
const MENU: [&str; 3] = ["Stat", "Predictive Analytics", "Decision tree"];

/// The 20 pouches of the Learn article, and two sealed but not tested yet, the second hotter than any.
fn sheet() -> serde_json::Value {
    let leaks =
        [true, true, true, true, true, false, true, false, true, false, true, false, false, true, false, false, true, false, false, false];
    let words: Vec<_> = leaks.iter().map(|&leak| json!(if leak { "Leak" } else { "Pass" })).chain([json!(null), json!(null)]).collect();
    let codes: Vec<_> = leaks.iter().map(|&leak| json!(u8::from(leak))).chain([json!(null), json!(null)]).collect();
    let jaw: Vec<_> = (0..22).map(|i| json!(["Left", "Right"][i % 2])).collect();
    json!([
        { "name": "Temp", "type": "numeric", "values": [158, 161, 163, 164, 166, 168, 169, 171, 172, 174, 175, 176, 178, 179, 181, 182, 184, 185, 187, 189, 170, 195] },
        { "name": "Dwell", "type": "numeric", "values": [0.8, 0.6, 0.9, 0.7, 0.8, 0.9, 0.6, 0.8, 0.4, 0.7, 0.5, 0.9, 0.6, 0.4, 0.5, 0.7, 0.5, 0.9, 0.6, 0.8, 0.7, 0.5] },
        { "name": "Result", "type": "text", "values": words },
        { "name": "Code", "type": "numeric", "values": codes },
        { "name": "Jaw", "type": "text", "values": jaw },
    ])
}

fn pouches(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(sheet()))?;
    page.wait_eq("158".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &MENU, TITLE)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response"))?;
    page.select(response, "2")?;
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C1 Temp", "C2 Dwell"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let most = page.find(Some(dialog), "radio", Name::Is("At most this many leaves"))?;
    page.click(most)?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Leaves", "3")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.predictive.decision-tree");
    assert_eq!(call["input"]["leaves"], json!(3));
    page.shot("stat.predictive.decision-tree")?;
    let text = page.text(entry)?;
    // The questions, the error on the pouches each tree had not seen, and the pouch hotter than any.
    for expected in [
        "167",
        "0.55",
        "35.0",
        "13 times in 20",
        "Rows it had not seen",
        "luck could explain",
        "beyond the data: Temp",
        "In plain words",
        "The details",
    ] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn other_choices(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(sheet()))?;
    page.wait_eq("158".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &MENU, TITLE)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response"))?;
    page.select(response, "3")?;
    let classes = page.find(Some(dialog), "checkbox", Name::Is("These numbers name classes"))?;
    page.click(classes)?;
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C1 Temp", "C2 Dwell"], true)?;
    let categorical = page.find(Some(dialog), "listbox", Name::Is("Categorical predictors"))?;
    page.pick_options(categorical, &["C5-T Jaw"], true)?;
    // One chance for each class.
    let given = page.find(Some(dialog), "radio", Name::Is("As given"))?;
    page.click(given)?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Chances, one for each class", "0.9")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Give one for each of the 2 classes.")))?;
    type_into(&mut page, dialog, "Chances, one for each class", "0.9 0.1")?;
    let held = page.find(Some(dialog), "radio", Name::Is("By a share of the rows held back"))?;
    page.click(held)?;
    type_into(&mut page, dialog, "Share held back, from 0.05 to 0.9", "0.25")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let input = last_call(&mut page)?["input"].clone();
    assert_eq!(input["classCount"], json!(2));
    assert_eq!(input["prior"], json!("given"));
    assert_eq!(input["given"], json!([0.9, 0.1]));
    assert_eq!(input["validation"], json!("held"));
    assert_eq!(input["predictors"][2]["levels"], json!(2));
    assert!(page.text(entry)?.contains("In plain words"));
    // The dialog opens again as it was left.
    let dialog = open_dialog(&mut page, &MENU, TITLE)?;
    let held = page.find(Some(dialog), "radio", Name::Is("By a share of the rows held back"))?;
    assert_eq!(page.prop(held, "checked")?, true);
    page.no_errors()
}

fn fits_a_phone(site: &Site) -> Result<()> {
    const PAST: &str = "function(){return [...this.querySelectorAll('*')].filter((e)=>e.getBoundingClientRect().right>innerWidth+1&&!e.closest('.table-scroll,table')).map((e)=>e.className.baseVal??e.className??e.tagName)}";
    let mut page = site.open(Setup { width: 360, height: 740, ..mx().worksheet(sheet()) })?;
    page.wait_eq("158".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &MENU, TITLE)?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response"))?;
    page.select(response, "2")?;
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C1 Temp", "C2 Dwell"], true)?;
    let most = page.find(Some(dialog), "radio", Name::Is("At most this many leaves"))?;
    page.click(most)?;
    type_into(&mut page, dialog, "Leaves", "3")?;
    page.shot("decision-tree-phone-dialog")?;
    let past = page.call(dialog, PAST, &[])?;
    assert_eq!(past, json!([]));
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    page.shot("decision-tree-phone")?;
    // The whole tree stands in the pane, where a wider graph scrolls in its own box; the page never does.
    let tree = page.css_one(Some(entry), "svg[aria-label^='Decision tree for']")?.expect("the tree");
    let past =
        page.call(tree, "function(){const r=this.getBoundingClientRect();return r.right>innerWidth+1?[r.left,r.right]:null}", &[])?;
    assert_eq!(past, json!(null));
    assert_eq!(page.eval("document.documentElement.scrollWidth <= innerWidth")?, json!(true));
    page.call(tree, "function(){this.scrollIntoView();return null}", &[])?;
    page.shot("decision-tree-phone-tree")?;
    page.no_errors()
}

/// The response the list shows is the one chosen, a class in text here, so a predictor is all OK waits for.
fn text_first(site: &Site) -> Result<()> {
    let columns = json!([
        { "name": "Line", "type": "text", "values": ["A", "A", "B", "B"] },
        { "name": "Strength", "type": "numeric", "values": [9, 6, 9, 0] },
    ]);
    for title in [TITLE, "Random forest"] {
        let mut page = site.open(mx().worksheet(columns.clone()))?;
        page.wait_eq("A".to_owned(), |page| cell(page, 0, 0))?;
        let dialog = open_dialog(&mut page, &["Stat", "Predictive Analytics", title], title)?;
        let response = page.find(Some(dialog), "combobox", Name::Is("Response"))?;
        assert_eq!(page.prop(response, "value")?, json!("0"), "{title}");
        let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
        assert_eq!(page.prop(ok, "disabled")?, true, "{title}");
        let predictors = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
        page.pick_options(predictors, &["C2 Strength"], true)?;
        page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
        page.no_errors()?;
    }
    Ok(())
}
