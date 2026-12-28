//! Stat › Time Series › Winters' method (P9) in the app, run in the engine's worker, on the Learn
//! article's quarterly compressor shipments, with the numbers held to the reference script
//! (`scripts/references/winters.py`, mpmath at 40 digits).

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("winters: the compressor shipments forecast a year ahead with their limits", forecasts),
    ("winters: a seasonal length of 1 is refused, and the search hides the weights", refuses_and_searches),
];

const SHIPMENTS: [f64; 20] = [
    438.0, 592.0, 687.0, 351.0, 506.0, 684.0, 751.0, 428.0, 522.0, 699.0, 850.0, 446.0, 551.0, 747.0, 898.0, 483.0, 610.0, 806.0, 951.0,
    502.0,
];

fn forecasts(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Shipments", "type": "numeric", "values": SHIPMENTS }])))?;
    page.wait_eq("438".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Time Series", "Winters' method…"], "Winters' method")?;
    type_into(&mut page, dialog, "Seasonal length", "4")?;
    type_into(&mut page, dialog, "Number of forecasts", "4")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.time-series.winters");
    assert_eq!(call["input"]["length"], 4);
    assert_eq!(call["input"]["model"], "multiplicative");
    assert_eq!(call["input"]["forecasts"], 4);
    // L₀ = 558.5; MAPE 6.82274%; the first forecast, period 21, 643.879 between 543.940 and 743.819.
    let text = page.text(entry)?;
    for expected in ["Shipments", "558.5", "6.82274", "643.879", "543.940", "743.819", "prediction limits are dashed"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn refuses_and_searches(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Shipments", "type": "numeric", "values": SHIPMENTS }])))?;
    page.wait_eq("438".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Time Series", "Winters' method…"], "Winters' method")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Seasonal length", "1")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Seasonal length", "4")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let search = page.find(Some(dialog), "checkbox", Name::Starts("Find the weights"))?;
    page.click(search)?;
    page.wait_eq(0, |page| Ok(page.all(Some(dialog), "textbox", Name::Is("Level (α)"))?.len()))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["input"]["optimize"], true);
    let text = page.text(entry)?;
    assert!(text.contains("chosen to make the misses one period ahead as small as they can be"), "{text}");
    page.no_errors()
}
