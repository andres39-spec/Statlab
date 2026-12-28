//! Stat › Reliability/Survival › Test plans, Warranty analysis and Stability study (P11) in the app,
//! run in the engine's worker on the Learn articles' worked examples, with the numbers held to the
//! reference scripts (`scripts/references/testPlans.py`, `warranty.py` and `stability.py`).

use serde_json::{Value, json};

use super::{El, Name, Page, Setup, Site, Test, assert_matches, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("reliability plans: 45, 20 and 12 bearings show 95% at 1,000 hours without a failure", demonstration),
    ("reliability plans: an accelerated plan asks for its stresses and names the best shares", accelerated),
    ("reliability plans: the drain pump's returns give 191 of 12 months and the next three", warranty),
    ("reliability plans: in Spanish, the second lot of tablets sets a shelf life of 23 months", stability),
    ("reliability plans: random lots need their column and a percent", random_lots),
    ("reliability plans: the stability worksheet writes its batches time by time", study_worksheet),
    ("reliability plans: the dialogs fit a phone 360 pixels wide", phone),
];

/// Choose an option of a drop-down list by its text.
fn choose(page: &mut Page, dialog: El, list: &str, text: &str) -> Result<()> {
    let el = page.find(Some(dialog), "combobox", Name::Is(list))?;
    let value =
        page.call(el, "function(t){const o=[...this.options].find((o)=>o.textContent===t);return o?o.value:null}", &[json!(text)])?;
    page.select(el, value.as_str().ok_or_else(|| format!("no option {text:?} in {list}"))?)
}

fn shows(page: &mut Page, entry: El, expected: &[&str]) -> Result<()> {
    let text = page.text(entry)?;
    for expected in expected {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

const PLANS: &[&str] = &["Stat", "Reliability/Survival", "Test plans…"];

fn demonstration(site: &Site) -> Result<()> {
    let mut page = site.open(mx())?;
    let dialog = open_dialog(&mut page, PLANS, "Test plans")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Shape expected (Weibull)", "2")?;
    type_into(&mut page, dialog, "At this time", "1000")?;
    type_into(&mut page, dialog, "Confidence level (%)", "90")?;
    type_into(&mut page, dialog, "Test times of each unit", "1000 1500 2000")?;
    // Sizes and times at once leave nothing to work out.
    type_into(&mut page, dialog, "Sample sizes", "10")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Sample sizes", "")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.reliability.test-plans");
    assert_matches(&call["input"], &json!({ "plan": "demonstration", "shape": 2, "level": 90, "times": [1000, 1500, 2000] }))?;
    let table = page.all(Some(entry), "table", Name::Any)?[0];
    let rows = super::rows(&mut page, table)?.join("\n");
    for units in ["45", "20", "12"] {
        assert!(rows.contains(units), "{units} in {rows}");
    }
    shows(&mut page, entry, &["In plain words", "The details"])
}

fn accelerated(site: &Site) -> Result<()> {
    let mut page = site.open(mx())?;
    let dialog = open_dialog(&mut page, PLANS, "Test plans")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    choose(&mut page, dialog, "Kind of plan", "Estimate it from harder stresses (accelerated)")?;
    type_into(&mut page, dialog, "Shape expected (Weibull)", "4")?;
    let slope = page.find(Some(dialog), "radio", Name::Is("By one point and the slope"))?;
    page.click(slope)?;
    type_into(&mut page, dialog, "Percent that fail (%)", "10")?;
    type_into(&mut page, dialog, "Percent failed (%)", "50")?;
    type_into(&mut page, dialog, "by this time", "4000")?;
    type_into(&mut page, dialog, "at this stress", "75")?;
    type_into(&mut page, dialog, "Activation energy (eV)", "0.9")?;
    type_into(&mut page, dialog, "Design stress (normal use)", "45")?;
    // A level on the other side of the design stress cannot stand for it.
    type_into(&mut page, dialog, "Stress levels of the test", "35 75 85")?;
    type_into(&mut page, dialog, "Sample sizes", "120")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Stress levels of the test", "65 75 85")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_matches(&call["input"], &json!({ "plan": "accelerated", "relation": "arrhenius", "design": 45, "stresses": [65, 75, 85] }))?;
    shows(&mut page, entry, &["In plain words", "The details"])
}

fn pump() -> Setup {
    let shipped = json!([2400, 2650, 2500, 2900, 3100, 2800]);
    let back = [
        json!([1, 2, 1, 1, 0, 2]),
        json!([4, 1, 1, 0, 1, null]),
        json!([1, 2, 3, 2, null, null]),
        json!([5, 0, 1, null, null, null]),
        json!([2, 4, null, null, null, null]),
        json!([2, null, null, null, null, null]),
    ];
    let mut columns = vec![json!({ "name": "Shipped", "type": "numeric", "values": shipped })];
    columns.extend(
        back.into_iter().enumerate().map(|(k, values)| json!({ "name": format!("Month {}", k + 1), "type": "numeric", "values": values })),
    );
    mx().worksheet(Value::Array(columns))
}

fn warranty(site: &Site) -> Result<()> {
    let mut page = site.open(pump())?;
    let dialog = open_dialog(&mut page, &["Stat", "Reliability/Survival", "Warranty analysis…"], "Warranty analysis")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    choose(&mut page, dialog, "Units shipped", "C1 Shipped")?;
    let list = page.find(Some(dialog), "listbox", Name::Any)?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.pick_options(list, &["C2 Month 1", "C3 Month 2", "C4 Month 3", "C5 Month 4", "C6 Month 5", "C7 Month 6"], true)?;
    type_into(&mut page, dialog, "Other ages to give the share returned by (optional)", "12 24")?;
    type_into(&mut page, dialog, "Periods to forecast", "3")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    assert_eq!(last_call(&mut page)?["command"], "stat.reliability.warranty");
    // 36.01 expected so far; 45.97 in the next three months, 33.65 to 61.32 by Poisson's limits and
    // 23.55 to 80.79 by StatLab's.
    shows(&mut page, entry, &["36.0098", "45.971", "33.653", "61.325", "23.549", "80.792", "In plain words"])
}

fn tablets() -> Value {
    let assay = [[100.7, 99.8, 99.2, 97.9, 98.7, 97.2], [100.0, 99.7, 98.9, 98.0, 97.9, 96.2], [100.8, 100.0, 99.8, 99.0, 98.6, 96.9]];
    let months = [0, 3, 6, 9, 12, 18].repeat(3);
    let lots: Vec<String> = (0..18).map(|i| format!("Lot {}", i / 6 + 1)).collect();
    let assay = assay.concat();
    json!([
        { "name": "Assay", "type": "numeric", "values": assay },
        { "name": "Month", "type": "numeric", "values": months },
        { "name": "Lot", "type": "text", "values": lots },
    ])
}

fn stability(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default().locale("es-MX").store("statlab.lang", "es").worksheet(tablets()))?;
    let path = ["Estadísticas", "Confiabilidad/Supervivencia", "Estudio de estabilidad…"];
    let dialog = open_dialog(&mut page, &path, "Estudio de estabilidad")?;
    let ok = page.find(Some(dialog), "button", Name::Is("Aceptar"))?;
    choose(&mut page, dialog, "Lo que se midió (la respuesta)", "C1 Assay")?;
    choose(&mut page, dialog, "Tiempo de almacenamiento", "C2 Month")?;
    choose(&mut page, dialog, "Lote (opcional)", "C3-T Lot")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Límite inferior (opcional)", "95")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.reliability.stability");
    assert_matches(&call["input"], &json!({ "lower": 95, "level": 95, "alpha": 0.25, "random": false }))?;
    // The article's shelf lives: 25.1, 23.0 and 26.3 months.
    shows(&mut page, entry, &["25.1", "23.0", "26.3", "Lot 2", "En palabras sencillas"])
}

fn random_lots(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(tablets()))?;
    let dialog = open_dialog(&mut page, &["Stat", "Reliability/Survival", "Stability study…"], "Stability study")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    choose(&mut page, dialog, "What was measured (the response)", "C1 Assay")?;
    choose(&mut page, dialog, "Time in storage", "C2 Month")?;
    type_into(&mut page, dialog, "Lower limit (optional)", "95")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let sample = page.find(Some(dialog), "radio", Name::Starts("a sample of all the batches"))?;
    page.click(sample)?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    choose(&mut page, dialog, "Batch (optional)", "C3-T Lot")?;
    type_into(&mut page, dialog, "Percent of the units to keep within the limits (optional)", "95")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    assert_matches(&last_call(&mut page)?["input"], &json!({ "random": true, "percent": 95 }))?;
    shows(&mut page, entry, &["In plain words", "The details"])
}

fn study_worksheet(site: &Site) -> Result<()> {
    let mut page = site.open(mx())?;
    let title = "Create stability study worksheet";
    let dialog = open_dialog(&mut page, &["Stat", "Reliability/Survival", "Create stability study worksheet…"], title)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Number of batches", "2")?;
    type_into(&mut page, dialog, "Batches' names (optional)", "Lot 1, Lot 2, Lot 3")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Batches' names (optional)", "Lot 1, Lot 2")?;
    type_into(&mut page, dialog, "Times to measure them at", "0 6 3")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Times to measure them at", "0 3 6")?;
    let shuffled = page.find(Some(dialog), "checkbox", Name::Is("Shuffle the batches within each time"))?;
    page.click(shuffled)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.click(ok)?;
    super::wait_column(&mut page, 1, &["Lot 1", "Lot 2", "Lot 1", "Lot 2", "Lot 1", "Lot 2"])?;
    super::wait_column(&mut page, 2, &["0", "0", "3", "3", "6", "6"])?;
    page.no_errors()
}

fn phone(site: &Site) -> Result<()> {
    for title in ["Test plans", "Warranty analysis", "Stability study", "Create stability study worksheet"] {
        let mut page = site.open(Setup { width: 360, height: 740, ..pump() })?;
        let dialog = open_dialog(&mut page, &["Stat", "Reliability/Survival", &format!("{title}…")], title)?;
        let sideways =
            page.call(dialog, "function(){return [document.documentElement.scrollWidth<=360,this.scrollWidth-this.clientWidth]}", &[])?;
        assert_eq!(sideways, json!([true, 0]), "{title}");
        press_button(&mut page, Some(dialog), "Cancel")?;
        page.no_errors()?;
    }
    Ok(())
}
