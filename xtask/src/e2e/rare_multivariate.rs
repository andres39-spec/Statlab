//! The G chart and the T² chart (P8c) in the app, run in the engine's worker, with the numbers of
//! the Learn articles' worked examples.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("rare event charts: a G chart of procedures between infections flags the run at infection 29", g_runs),
    ("multivariate charts: a T² chart of the housings against their Phase I summary flags part 27", t_squared_runs),
];

const GAPS: [f64; 29] = [
    286.0, 86.0, 144.0, 128.0, 78.0, 8.0, 74.0, 82.0, 35.0, 28.0, 118.0, 21.0, 191.0, 208.0, 42.0, 10.0, 324.0, 12.0, 14.0, 123.0, 25.0,
    43.0, 38.0, 33.0, 11.0, 21.0, 51.0, 4.0, 30.0,
];

fn g_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Procedures", "type": "numeric", "values": GAPS }])))?;
    page.wait_eq("286".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Control Charts", "Rare event charts", "G chart"], "G chart")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Points that set the lines", "1")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Points that set the lines", "20")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.control-charts.rare-events.g");
    assert_eq!(call["input"]["baseline"], 20.0);
    // p̂ = 1/101.6 = 0.00984, the center line 69.08 and the upper limit 667.04; infections 21 to 29
    // are nine in a row below the center line.
    let text = page.text(entry)?;
    for expected in ["Procedures", "0.00984252", "69.0766", "667.036", "29"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn t_squared_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Length", "type": "numeric",
          "values": [119.957, 120.040, 120.044, 120.013, 119.902, 120.011, 120.080, 119.993, 120.055, 120.016] },
        { "name": "Width", "type": "numeric",
          "values": [59.992, 60.010, 60.013, 60.004, 59.938, 60.014, 59.961, 60.011, 60.054, 60.012] },
    ])))?;
    page.wait_eq("119.957".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Control Charts", "Multivariate charts", "T² chart"], "T² chart")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Means, one per variable", "120.0135; 60.0079")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    let (s1, s2, r): (f64, f64, f64) = (0.0485, 0.0372, 0.862);
    let covariance = format!("{}; {}; {}; {}", s1 * s1, r * s1 * s2, r * s1 * s2, s2 * s2);
    type_into(&mut page, dialog, "Covariance matrix, row by row", &covariance)?;
    type_into(&mut page, dialog, "Observations behind the given values", "20")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.control-charts.multivariate.t-squared");
    assert_eq!(call["input"]["estimatedFrom"], 20.0);
    // The Phase II limit is 21.62 at α = 0.00135, and part 27's T² of 25.10 is past it.
    let text = page.text(entry)?;
    for expected in ["Length", "21.621405", "25.1", "27"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
