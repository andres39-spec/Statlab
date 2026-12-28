//! Stat › Time Series › Autocorrelation, Partial autocorrelation and Cross correlation (P9) in the
//! app, run in the engine's worker, on the Learn articles' brightener readings and paint booth,
//! whose numbers the reference script works out independently (`scripts/references/correlogram.py`).

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("correlogram: autocorrelation of hourly readings gives Ljung and Box's Q and refuses 0 lags", autocorrelation_runs),
    ("correlogram: partial autocorrelation takes differences first", partial_runs),
    ("correlogram: cross correlation refuses one column twice and finds the lead at lag −2", cross_runs),
];

const BRIGHTENER: [f64; 50] = [
    4.16, 3.94, 3.98, 4.13, 4.10, 4.19, 4.42, 4.33, 4.19, 4.04, 4.11, 4.05, 4.02, 4.00, 4.08, 3.93, 3.76, 3.54, 3.82, 3.89, 4.10, 4.07,
    3.96, 4.03, 4.01, 3.86, 3.79, 4.07, 4.09, 4.11, 4.05, 3.95, 4.07, 4.04, 3.94, 3.94, 3.85, 3.92, 4.08, 3.95, 4.14, 4.02, 4.03, 3.92,
    3.92, 3.95, 3.91, 3.85, 3.82, 3.77,
];

const HUMIDITY: [f64; 40] = [
    56.0, 57.0, 54.0, 54.0, 53.0, 56.0, 56.0, 54.0, 52.0, 53.0, 54.0, 54.0, 58.0, 59.0, 49.0, 47.0, 51.0, 52.0, 55.0, 55.0, 62.0, 54.0,
    54.0, 61.0, 59.0, 59.0, 55.0, 50.0, 54.0, 55.0, 51.0, 51.0, 53.0, 52.0, 53.0, 55.0, 55.0, 53.0, 56.0, 58.0,
];

const COATING: [f64; 40] = [
    41.3, 41.5, 41.1, 40.6, 42.5, 42.1, 42.8, 42.1, 40.7, 42.5, 43.8, 42.5, 41.9, 42.8, 41.1, 41.1, 43.9, 43.9, 43.3, 42.8, 42.5, 42.1,
    38.6, 41.6, 42.9, 40.3, 40.2, 40.6, 42.3, 44.0, 42.9, 42.2, 43.3, 43.2, 43.3, 41.7, 42.6, 42.0, 41.1, 42.9,
];

fn autocorrelation_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Brightener", "type": "numeric", "values": BRIGHTENER.to_vec() }])))?;
    page.wait_eq("4.16".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Time Series", "Autocorrelation…"], "Autocorrelation")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Number of lags", "0")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Number of lags", "12")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.time-series.autocorrelation");
    assert_eq!(call["input"]["lags"], 12.0);
    assert_eq!(call["input"]["values"].as_array().map(Vec::len), Some(50));
    // r₁ = 0.6714/1.0703 = 0.627, its limit 2.0096/√50 = 0.284, and Q at 6 and 12 lags 28.49 and 40.26.
    let text = page.text(entry)?;
    for expected in ["Brightener", "0.627", "0.284", "28.49", "40.26"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn partial_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Brightener", "type": "numeric", "values": BRIGHTENER.to_vec() }])))?;
    page.wait_eq("4.16".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Time Series", "Partial autocorrelation…"], "Partial autocorrelation")?;
    type_into(&mut page, dialog, "Differences at lag", "1")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.time-series.partial-autocorrelation");
    assert_eq!(call["input"]["difference"], 1.0);
    assert_eq!(call["input"]["lags"], json!(null));
    // 49 changes, so the default is ⌊49/4⌋ = 12 lags.
    let text = page.text(entry)?;
    for expected in ["Brightener", "49", "12"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn cross_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Humidity", "type": "numeric", "values": HUMIDITY.to_vec() },
        { "name": "Coating", "type": "numeric", "values": COATING.to_vec() },
    ])))?;
    page.wait_eq("56".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Time Series", "Cross correlation…"], "Cross correlation")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let second = page.find(Some(dialog), "combobox", Name::Is("Second series"))?;
    page.select(second, "0")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.select(second, "1")?;
    type_into(&mut page, dialog, "Number of lags", "6")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.time-series.cross-correlation");
    assert_eq!(call["input"]["lags"], 6.0);
    // The peak, −0.8748 at lag −2: humidity leads the coating weight by two readings; the limits
    // are ±2/√40 = ±0.316.
    let text = page.text(entry)?;
    for expected in ["Humidity", "Coating", "-0.8748", "0.316"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    assert!(text.contains("−2") || text.contains("-2"), "{text}");
    page.no_errors()
}
