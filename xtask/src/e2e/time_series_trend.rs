//! Trend analysis and decomposition (P9) in the app, run in the engine's worker, on the Learn
//! articles' fasteners and circulator pumps.

use serde_json::json;

use super::{Name, Site, Test, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("trend analysis: the fasteners' exponential growth, 412.684·1.02619ᵗ with six forecasts", trend_runs),
    ("decomposition: the pumps' seasonal indices and trend, refusing a season past its length", decomposition_runs),
];

const FASTENERS: [f64; 24] = [
    475.0, 385.0, 461.0, 451.0, 465.0, 482.0, 455.0, 507.0, 505.0, 611.0, 556.0, 557.0, 573.0, 579.0, 585.0, 615.0, 650.0, 650.0, 693.0,
    684.0, 706.0, 757.0, 753.0, 749.0,
];

const PUMPS: [f64; 20] = [
    833.0, 978.0, 1101.0, 1399.0, 945.0, 1076.0, 1191.0, 1640.0, 1027.0, 1180.0, 1331.0, 1797.0, 1087.0, 1272.0, 1429.0, 1959.0, 1209.0,
    1374.0, 1533.0, 2064.0,
];

fn trend_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Orders", "type": "numeric", "values": FASTENERS }])))?;
    let dialog = open_dialog(&mut page, &["Stat", "Time Series", "Trend analysis"], "Trend analysis")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let exponential = page.find(Some(dialog), "radio", Name::Is("Exponential growth"))?;
    page.click(exponential)?;
    // A fraction of a forecast is refused.
    type_into(&mut page, dialog, "Number of forecasts", "2.5")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Number of forecasts", "6")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.time-series.trend");
    assert_eq!(call["input"]["model"], "exponential");
    assert_eq!(call["input"]["forecasts"], 6.0);
    let text = page.text(entry)?;
    // 412.684·1.02619ᵗ, MAPE 3.2856, the forecast for period 25 787.679.
    for expected in ["412.684", "1.02619", "3.28559", "787.679", "In plain words", "The details"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn decomposition_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Pumps", "type": "numeric", "values": PUMPS }])))?;
    let dialog = open_dialog(&mut page, &["Stat", "Time Series", "Decomposition"], "Decomposition")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Seasonal length", "4")?;
    // The first value's place in the season is at most its length.
    type_into(&mut page, dialog, "First value\u{2019}s place in the season", "5")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "First value\u{2019}s place in the season", "1")?;
    type_into(&mut page, dialog, "Number of forecasts", "4")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.time-series.decomposition");
    assert_eq!(call["input"]["length"], 4.0);
    assert_eq!(call["input"]["model"], "multiplicative");
    let text = page.text(entry)?;
    // The indices 0.801936 to 1.31569, the trend 1017.13 + 28.524·t and the fourth forecast 2238.92.
    for expected in ["0.801936", "1.31569", "1017.13", "28.524", "2238.92"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
