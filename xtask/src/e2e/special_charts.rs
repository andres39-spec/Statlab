//! Laney's P′ chart and the zone chart (P8b) in the app, run in the engine's worker, with the
//! numbers of the Learn articles' worked examples.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("special charts: a Laney P′ chart of abandoned calls flags day 15 alone", laney_runs),
    ("special charts: a zone chart refuses falling scores and signals at subgroup 20", zone_runs),
];

const CALLS: [f64; 20] = [
    1950.0, 3088.0, 3044.0, 1900.0, 3182.0, 3093.0, 2248.0, 1850.0, 2659.0, 1922.0, 3012.0, 1976.0, 2010.0, 2469.0, 2785.0, 2325.0, 2832.0,
    1944.0, 2651.0, 2670.0,
];
const ABANDONED: [f64; 20] = [
    99.0, 145.0, 189.0, 110.0, 194.0, 194.0, 144.0, 137.0, 175.0, 83.0, 203.0, 99.0, 144.0, 171.0, 302.0, 181.0, 128.0, 88.0, 176.0, 184.0,
];

fn laney_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Abandoned", "type": "numeric", "values": ABANDONED },
        { "name": "Calls", "type": "numeric", "values": CALLS },
    ])))?;
    page.wait_eq("99".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Control Charts", "Attributes charts", "Laney P′ chart"], "Laney P′ chart")?;
    let in_column = page.find(Some(dialog), "radio", Name::Is("In a column"))?;
    page.click(in_column)?;
    let sizes = page.find(Some(dialog), "combobox", Name::Is("Subgroup sizes"))?;
    page.select(sizes, "1")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.control-charts.attributes.laney-p");
    assert_eq!(call["input"]["sizes"][0], 1950.0);
    // p̄ = 3146/49610 = 0.063415, σ_z = 2.818/1.12838 = 2.497, and day 15 (302 of 2785) alone is
    // past its upper limit of 0.0980.
    let text = page.text(entry)?;
    for expected in ["Abandoned", "0.0634", "2.49", "15"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

/// The zone chart article's loaves: each subgroup's printed mean, as four values about it with a
/// range of 12 g.
const LOAVES: [f64; 20] = [
    501.25, 501.75, 500.5, 499.0, 499.25, 501.0, 498.0, 500.5, 499.5, 505.25, 498.25, 503.5, 499.0, 496.5, 509.25, 503.25, 503.5, 503.25,
    505.75, 506.25,
];

fn zone_runs(site: &Site) -> Result<()> {
    let values: Vec<f64> = LOAVES.iter().flat_map(|&m| [m - 6.0, m + 6.0, m, m]).collect();
    let mut page = site.open(mx().worksheet(json!([{ "name": "Weight", "type": "numeric", "values": values }])))?;
    page.wait_eq("495.25".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Control Charts", "Variables charts for subgroups", "Zone chart"], "Zone chart")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Subgroup size", "4")?;
    type_into(&mut page, dialog, "Zone scores (zones 1 to 4)", "0; 4; 2; 8")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Zone scores (zones 1 to 4)", "0; 2; 4; 8")?;
    let method = page.find(Some(dialog), "combobox", Name::Is("Estimate σ within subgroups with"))?;
    page.select(method, "rbar")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.control-charts.subgroups.zone");
    assert_eq!(
        call["input"]["weights"].as_array().map(|w| w.iter().filter_map(serde_json::Value::as_f64).collect::<Vec<_>>()),
        Some(vec![0.0, 2.0, 4.0, 8.0])
    );
    // The center is 501.725 and the cumulative score first reaches 8 at subgroup 20.
    let text = page.text(entry)?;
    for expected in ["Weight", "501.725", "20"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
