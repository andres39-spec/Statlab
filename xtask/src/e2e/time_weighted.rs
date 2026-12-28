//! Stat › Control Charts › Time-weighted charts (P8a) in the app, run in the engine's worker, with
//! the numbers worked out by hand from Montgomery's tabular CUSUM (Introduction to Statistical
//! Quality Control, 6th ed., section 9.1).

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("time-weighted: a CUSUM against a target names the signal and the new mean", cusum_runs),
    ("time-weighted: an EWMA refuses a weight of 0 and runs with 0.1", ewma_runs),
];

const MONTGOMERY: [f64; 30] = [
    9.45, 7.99, 9.29, 11.66, 12.16, 10.18, 8.04, 11.46, 9.20, 10.34, 9.03, 11.47, 10.51, 9.40, 10.08, 9.37, 10.62, 10.31, 8.52, 10.84,
    10.90, 9.33, 12.29, 11.50, 10.60, 11.08, 10.38, 11.62, 11.31, 10.52,
];

fn cusum_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Thickness", "type": "numeric", "values": MONTGOMERY }])))?;
    page.wait_eq("9.45".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Control Charts", "Time-weighted charts", "CUSUM chart"], "CUSUM chart")?;
    type_into(&mut page, dialog, "Target (μ₀)", "10")?;
    type_into(&mut page, dialog, "Standard deviation (σ)", "1")?;
    type_into(&mut page, dialog, "Decision interval (h)", "5")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.control-charts.time-weighted.cusum");
    assert_eq!(call["input"]["k"], 0.5);
    assert_eq!(call["input"]["h"], 5.0);
    // C⁺ climbs from observation 23 and first passes h = 5 at observation 29, at 5.28; the new
    // mean is 10 + 0.5 + 5.28/7 = 11.254.
    let text = page.text(entry)?;
    for expected in ["Thickness", "5.28", "11.25", "29", "23"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn ewma_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Thickness", "type": "numeric", "values": MONTGOMERY }])))?;
    page.wait_eq("9.45".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Control Charts", "Time-weighted charts", "EWMA chart"], "EWMA chart")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Weight of the newest mean (λ)", "0")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Weight of the newest mean (λ)", "0.1")?;
    type_into(&mut page, dialog, "Limits' width (standard deviations, L)", "2.7")?;
    type_into(&mut page, dialog, "Target (μ₀)", "10")?;
    type_into(&mut page, dialog, "Standard deviation (σ)", "1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.control-charts.time-weighted.ewma");
    assert_eq!(call["input"]["lambda"], 0.1);
    // z₁ = 0.1·9.45 + 0.9·10 = 9.945, and the EWMA passes its upper limit at observations 28 and 29.
    let text = page.text(entry)?;
    for expected in ["9.945", "28", "29"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
