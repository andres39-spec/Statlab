//! The VDA 5 study and the acceptance control chart (P8f) in the app, run in the engine's worker,
//! with numbers worked out by hand and the Learn article's rivet heads.

use serde_json::json;

use super::{Name, Site, Test, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("VDA 5 study: a micrometer's budget in µm gives Q_MS 9.85% and Q_MP 12.08%", vda5_runs),
    ("acceptance control chart: the rivet heads' limits 9.6247 and 9.3753 flag the last subgroup", chart_runs),
];

fn vda5_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx())?;
    let dialog = open_dialog(&mut page, &["Stat", "Quality Tools", "Gage study", "VDA 5 study"], "VDA 5 study")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    for (n, value) in [(1, "0.8"), (2, "1"), (3, "0.9"), (4, "0.7")] {
        type_into(&mut page, dialog, &format!("Value of component {n}"), value)?;
    }
    // No specification yet: the study cannot be worked out.
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Lower specification limit", "19980")?;
    type_into(&mut page, dialog, "Upper specification limit", "19970")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Upper specification limit", "20020")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.gage.vda-5");
    assert_eq!(call["input"]["components"][0]["k"], 2.0);
    assert_eq!(call["input"]["qMsLimit"], 0.15);
    // u_MS = √(0.4² + 0.9²) = 0.984886 (the step's 1/√12 gives way to the repeatability), U_MS =
    // 1.96977 and Q_MS = 2·1.96977/40 = 9.85%; with the operators u_MP = √(0.97 + 0.49) =
    // 1.20830, Q_MP = 12.08%.
    let text = page.text(entry)?;
    for expected in ["0.984886", "1.96977", "9.85", "1.2083", "12.08", "Capable"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

const RIVET_MEANS: [f64; 23] = [
    9.426, 9.430, 9.425, 9.446, 9.476, 9.476, 9.455, 9.461, 9.495, 9.500, 9.503, 9.516, 9.512, 9.538, 9.566, 9.560, 9.575, 9.566, 9.583,
    9.582, 9.609, 9.615, 9.632,
];
const OFFSETS: [f64; 8] = [-0.04, -0.03, -0.01, 0.0, 0.0, 0.01, 0.03, 0.04];

fn chart_runs(site: &Site) -> Result<()> {
    let values: Vec<f64> =
        RIVET_MEANS.iter().flat_map(|mean| OFFSETS.iter().map(move |offset| ((mean + offset) * 1000.0).round() / 1000.0)).collect();
    let mut page = site.open(mx().worksheet(json!([{ "name": "Head", "type": "numeric", "values": values }])))?;
    let dialog = open_dialog(&mut page, &["Stat", "Control Charts", "Acceptance control chart"], "Acceptance control chart")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Subgroup size", "8")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Lower specification limit", "9.3")?;
    type_into(&mut page, dialog, "Upper specification limit", "9.7")?;
    type_into(&mut page, dialog, "Standard deviation (σ)", "0.03")?;
    type_into(&mut page, dialog, "Rejectable fraction beyond a limit p₂ (%)", "0.05")?;
    // p₂ must be above p₁ = 0.1%.
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Rejectable fraction beyond a limit p₂ (%)", "2")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.control-charts.acceptance");
    assert_eq!(call["input"]["p1"], 0.001);
    assert_eq!(call["input"]["p2"], 0.02);
    // The APLs 9.7 − 3.09023·0.03 = 9.60729 and 9.39271, the ACLs 9.62474 and 9.37526 with
    // z(0.05)·0.03/√8; the 23rd mean, 9.632, crosses; subgroups of 8 meet both risks (7.97158).
    let text = page.text(entry)?;
    for expected in ["9.60729", "9.39271", "9.624", "9.375", "7.97158", "23"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
