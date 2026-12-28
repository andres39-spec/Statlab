//! Individual distribution identification, the Johnson transformation and automated capability (P11)
//! in the app, run in the engine's worker, with the numbers of the Learn articles' worked examples.

use serde_json::json;

use super::{Name, Setup, Site, Test, cell, column, entries, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("fits: the roughness of 30 bores against every distribution, then edited to three", identification_runs),
    ("fits: Johnson's curve for the purity, its transformed values in a new column", johnson_runs),
    ("fits: automated capability of the burr heights takes the Weibull", automated_runs),
    ("fits: the dialogs say what is missing, and refuse it", dialogs_check),
    ("fits: the identification's dialog on a phone", phone),
];

#[allow(clippy::approx_constant)] // 0.318 is a reading, not 1/π
const ROUGHNESS: [f64; 30] = [
    0.114, 0.092, 0.144, 0.191, 0.258, 0.168, 0.127, 0.115, 0.219, 0.318, 0.179, 0.095, 0.107, 0.313, 0.174, 0.077, 0.154, 0.098, 0.123,
    0.13, 0.119, 0.202, 0.156, 0.125, 0.19, 0.227, 0.08, 0.144, 0.106, 0.149,
];
const PURITY: [f64; 30] = [
    99.66, 99.77, 99.99, 99.91, 99.38, 99.8, 99.66, 99.83, 99.39, 99.85, 99.85, 99.99, 99.86, 99.89, 99.42, 100.02, 99.3, 99.95, 99.73,
    99.59, 99.65, 99.65, 99.87, 99.78, 99.98, 99.33, 99.8, 99.59, 99.92, 99.25,
];
const BURRS: [f64; 30] = [
    39.5, 11.0, 35.9, 5.7, 17.4, 15.7, 13.5, 23.0, 14.6, 22.7, 17.2, 17.3, 2.9, 22.8, 44.5, 16.8, 19.8, 7.7, 10.6, 32.5, 39.8, 14.5, 4.8,
    23.0, 30.8, 10.6, 14.6, 3.9, 7.1, 11.1,
];

const IDENTIFY: [&str; 3] = ["Stat", "Quality Tools", "Individual distribution identification"];
const JOHNSON: [&str; 3] = ["Stat", "Quality Tools", "Johnson transformation"];
const AUTOMATED: [&str; 4] = ["Stat", "Quality Tools", "Capability analysis", "Automated"];

fn setup(name: &str, values: &[f64]) -> Setup {
    mx().worksheet(json!([{ "name": name, "type": "numeric", "values": values }]))
}

fn identification_runs(site: &Site) -> Result<()> {
    let mut page = site.open(setup("Ra", &ROUGHNESS))?;
    page.wait_eq("0.114".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &IDENTIFY, "Individual distribution identification")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.distribution-id");
    assert_eq!(call["input"]["families"].as_array().map(Vec::len), Some(16));
    let text = page.text(entry)?;
    for expected in ["Ra", "3-parameter Weibull", "0.183", "0.902", "< 0.0025", "> 0.25", "7.42138", "Johnson transformation"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    // Sixteen probability plots, four to a panel.
    let panels = page.all(Some(entry), "img", Name::Any)?;
    assert_eq!(panels.len(), 4, "four panels");
    page.shot("fits-identification")?;

    // The dialog opens again with the last settings; three distributions alone.
    let dialog = open_dialog(&mut page, &IDENTIFY, "Individual distribution identification")?;
    press_button(&mut page, Some(dialog), "Clear")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    for name in ["Normal", "Lognormal", "Gamma"] {
        let tick = page.find(Some(dialog), "checkbox", Name::Is(name))?;
        page.click(tick)?;
    }
    type_into(&mut page, dialog, "Percentiles (%)", "1; 50; 99")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    page.wait_eq(2, |page| Ok(entries(page)?.len()))?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["input"]["families"], json!(["normal", "lognormal", "gamma"]));
    assert_eq!(call["input"]["percents"], json!([1, 50, 99]));
    assert_eq!(page.all(Some(entry), "img", Name::Any)?.len(), 1, "one panel");
    page.no_errors()
}

fn johnson_runs(site: &Site) -> Result<()> {
    let mut page = site.open(setup("Purity", &PURITY))?;
    page.wait_eq("99.66".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &JOHNSON, "Johnson transformation")?;
    page.shot("fits-johnson-dialog")?;
    let store = page.find(Some(dialog), "checkbox", Name::Is("Write the transformed values into a new column"))?;
    page.click(store)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    assert_eq!(last_call(&mut page)?["command"], "stat.quality.johnson");
    // SB at z = 0.36: γ −1.31086, η 0.913448, ε 98.5149, λ 1.54939, and p from 0.018 to 0.811.
    let text = page.text(entry)?;
    for expected in ["Purity", "0.913448", "98.5149", "0.018", "0.811", "Purity (Johnson)"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.shot("fits-johnson")?;
    // The transformed values stand beside the data, once, and a change in the data runs the
    // analysis again without writing them again.
    page.wait_for("the transformed values", |page| Ok(cell(page, 0, 1)?.starts_with("-0.36")))?;
    page.wait_for("their last one", |page| Ok(cell(page, 1, 1)?.starts_with("0.0138")))?;
    let first = super::cell_el(&mut page, 0, 0)?;
    page.click(first)?;
    page.type_text("99.61")?;
    page.press("Enter")?;
    page.wait_eq("99.61".to_owned(), |page| cell(page, 0, 0))?;
    page.wait_for("the analysis to run again", |page| Ok(super::requests(page)?.len() == 2))?;
    finished_entry(&mut page)?;
    assert_eq!(column(&mut page, 2, 2)?, ["", ""]);
    page.no_errors()
}

fn automated_runs(site: &Site) -> Result<()> {
    let mut page = site.open(setup("Burr", &BURRS))?;
    page.wait_eq("39.5".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &AUTOMATED, "Automated capability analysis")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Upper specification limit", "60")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.capability.automated");
    assert_eq!(call["input"]["usl"], 60.0);
    // The normal does not fit (p 0.033), the Weibull does: shape 1.74, scale 20.69, 1,699 PPM.
    let text = page.text(entry)?;
    for expected in ["Burr", "0.033", "Weibull", "20.69", "1699", "Johnson"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.shot("fits-automated")?;
    page.no_errors()
}

fn dialogs_check(site: &Site) -> Result<()> {
    let mut page = site.open(setup("Ra", &ROUGHNESS))?;
    page.wait_eq("0.114".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &IDENTIFY, "Individual distribution identification")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let percents = type_into(&mut page, dialog, "Percentiles (%)", "0; 50")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(percents, "")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "Clear")?;
    page.wait_for("what is missing", |page| Ok(page.text(dialog)?.contains("Choose at least one.")))?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "Choose all")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "Cancel")?;

    let dialog = open_dialog(&mut page, &JOHNSON, "Johnson transformation")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "P-value a Johnson curve must pass", "1.5")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "Cancel")?;

    // The lower limit above the upper one, and an α out of range.
    let dialog = open_dialog(&mut page, &AUTOMATED, "Automated capability analysis")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Upper specification limit", "0.4")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let lower = type_into(&mut page, dialog, "Lower specification limit", "0.5")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(lower, "")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "α for choosing the method", "0.9")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.no_errors()
}

fn phone(site: &Site) -> Result<()> {
    let mut page = site.open(Setup { width: 360, height: 740, ..setup("Ra", &ROUGHNESS) })?;
    for (path, name) in [(&IDENTIFY[..], "identification"), (&JOHNSON[..], "johnson"), (&AUTOMATED[..], "automated")] {
        page.menu(path)?;
        let dialog = page.find(None, "dialog", Name::Any)?;
        let over = page.eval(
            "(() => { const body = document.querySelector('.dialog__body'); \
             return [document.documentElement.scrollWidth <= 360, body.scrollWidth - body.clientWidth, \
             [...body.querySelectorAll('button,select,input,fieldset')].filter((el) => el.getBoundingClientRect().right > 361).map((el) => el.outerHTML.slice(0, 100))]; })()",
        )?;
        page.shot(&format!("fits-phone-{name}"))?;
        assert_eq!(over, json!([true, 0, []]), "{path:?}");
        press_button(&mut page, Some(dialog), "Cancel")?;
    }
    page.no_errors()
}
