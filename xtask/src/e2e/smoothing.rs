//! Moving average, single and double exponential smoothing (P9) in the app, run in the engine's
//! worker, on the three Learn articles' series.

use serde_json::json;

use super::{Name, Site, Test, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("smoothing: a moving average of 4 seal kits forecasts 131 with MSD 38.1914", moving_average),
    ("smoothing: single exponential smoothing chooses 0.310608 for the inserts", single),
    ("smoothing: double exponential smoothing with given weights starts from the line through every month", double),
];

const SEALS: [f64; 20] = [
    124.0, 130.0, 124.0, 104.0, 131.0, 125.0, 114.0, 127.0, 124.0, 124.0, 120.0, 127.0, 126.0, 133.0, 129.0, 142.0, 135.0, 131.0, 126.0,
    132.0,
];
const INSERTS: [f64; 20] = [
    218.0, 219.0, 213.0, 204.0, 204.0, 208.0, 210.0, 194.0, 190.0, 213.0, 200.0, 203.0, 210.0, 205.0, 198.0, 200.0, 178.0, 204.0, 193.0,
    188.0,
];
const FITTINGS: [f64; 24] = [
    298.0, 312.0, 323.0, 302.0, 308.0, 315.0, 332.0, 333.0, 343.0, 344.0, 346.0, 350.0, 351.0, 361.0, 353.0, 361.0, 370.0, 383.0, 371.0,
    372.0, 380.0, 394.0, 391.0, 405.0,
];

fn moving_average(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Kits", "type": "numeric", "values": SEALS }])))?;
    let dialog = open_dialog(&mut page, &["Stat", "Time Series", "Moving average"], "Moving average")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Length", "0")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Length", "4")?;
    type_into(&mut page, dialog, "Number of forecasts", "1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.time-series.moving-average");
    assert_eq!(call["input"]["length"], 4.0);
    let text = page.text(entry)?;
    for expected in ["38.1914", "131", "In plain words"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn single(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Inserts", "type": "numeric", "values": INSERTS }])))?;
    let dialog = open_dialog(&mut page, &["Stat", "Time Series", "Single exponential smoothing"], "Single exponential smoothing")?;
    // The optimal weight is the default.
    let optimal = page.find(Some(dialog), "radio", Name::Starts("Optimal"))?;
    assert_eq!(page.prop(optimal, "checked")?, true);
    type_into(&mut page, dialog, "Number of forecasts", "1")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.time-series.single-exponential");
    assert_eq!(call["input"]["optimal"], true);
    let text = page.text(entry)?;
    for expected in ["0.310608", "86.3763", "211"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn double(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Orders", "type": "numeric", "values": FITTINGS }])))?;
    let dialog = open_dialog(&mut page, &["Stat", "Time Series", "Double exponential smoothing"], "Double exponential smoothing")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let given = page.find(Some(dialog), "radio", Name::Is("Given"))?;
    page.click(given)?;
    type_into(&mut page, dialog, "Level (alpha)", "0.3")?;
    type_into(&mut page, dialog, "Trend (gamma)", "1.5")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Trend (gamma)", "0.1")?;
    type_into(&mut page, dialog, "Number of forecasts", "6")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.time-series.double-exponential");
    assert_eq!(call["input"]["gamma"], 0.1);
    let text = page.text(entry)?;
    // L₀ and T₀ from the line through all 24 months, and the MSD.
    for expected in ["297.775", "4.1713", "60.2705"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
