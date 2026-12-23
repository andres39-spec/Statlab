//! Tolerance intervals and acceptance sampling (P8e) in the app, run in the engine's worker, with
//! the numbers of the Learn articles' worked examples.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("tolerance intervals: the heater elements' 95% confidence of 99% gives the exact k 3.62099", tolerance_runs),
    ("acceptance sampling: AQL 1% and RQL 5% give the connectors' plan of 132 with 3 accepted", sampling_runs),
];

const HEATERS: [f64; 20] =
    [50.3, 49.6, 50.8, 50.1, 49.2, 50.5, 51.0, 49.9, 50.2, 49.4, 50.7, 50.0, 49.8, 51.3, 50.4, 49.7, 50.6, 50.1, 48.9, 50.3];

fn tolerance_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Resistance", "type": "numeric", "values": HEATERS }])))?;
    page.wait_eq("50.3".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Quality Tools", "Tolerance intervals"], "Tolerance intervals")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Minimum percentage of the population in the interval", "100")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Minimum percentage of the population in the interval", "99")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.tolerance-intervals");
    assert_eq!(call["input"]["coverage"], 0.99);
    // x̄ = 50.14 and s = 0.604718: k₂ = 3.62099 (Howe's approximation prints 3.617), so the
    // interval runs from 47.9503 to 52.3297 Ω.
    let text = page.text(entry)?;
    for expected in ["Resistance", "3.62099", "47.9503", "52.3297"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn sampling_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx())?;
    let dialog = open_dialog(&mut page, &["Stat", "Quality Tools", "Acceptance sampling"], "Acceptance sampling")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Acceptable quality level, AQL (%)", "6")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Acceptable quality level, AQL (%)", "1")?;
    type_into(&mut page, dialog, "Lot size", "2000")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.acceptance-sampling");
    assert_eq!(call["input"]["aql"], 0.01);
    assert_eq!(call["input"]["lot"], 2000.0);
    // n = 132, c = 3: Pa(1%) = 0.9557, and an AOQL of 1.375% at about 2.22% incoming.
    let text = page.text(entry)?;
    for expected in ["132", "0.9557", "1.375"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
