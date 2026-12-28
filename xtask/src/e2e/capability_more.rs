//! Nonnormal and Poisson capability (P8d) in the app, run in the engine's worker, with the numbers
//! of the Learn articles' worked examples.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("capability: a Weibull fit of the housings' flatness against 40 µm gives Ppk 1.29", nonnormal_runs),
    ("capability: Poisson capability of the solder joints gives 0.15875 defects a board", poisson_runs),
];

const FLATNESS: [f64; 30] = [
    8.2, 10.2, 23.3, 14.8, 5.3, 11.0, 8.3, 11.8, 5.3, 12.3, 12.2, 22.4, 12.7, 13.8, 5.6, 30.3, 4.6, 18.1, 9.5, 7.4, 8.2, 8.1, 13.1, 10.5,
    21.4, 4.8, 11.0, 7.4, 15.6, 4.2,
];

fn nonnormal_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Flatness", "type": "numeric", "values": FLATNESS }])))?;
    page.wait_eq("8.2".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Quality Tools", "Capability analysis", "Nonnormal"], "Nonnormal capability analysis")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Upper specification limit", "40")?;
    let fit = page.find(Some(dialog), "combobox", Name::Is("Distribution to fit"))?;
    page.select(fit, "weibull")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.capability.nonnormal");
    assert_eq!(call["input"]["distribution"], "weibull");
    // The Weibull's shape 2.04332 and scale 13.2926, its 99.865th percentile 33.492 µm and
    // Ppk = (40 − 11.1099)/(33.492 − 11.1099) = 1.29077.
    let text = page.text(entry)?;
    for expected in ["Flatness", "2.04332", "13.2926", "1.29077"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

const JOINTS: [f64; 20] = [8.0, 5.0, 4.0, 8.0, 7.0, 6.0, 8.0, 7.0, 4.0, 8.0, 6.0, 5.0, 5.0, 5.0, 9.0, 5.0, 9.0, 3.0, 10.0, 5.0];

fn poisson_runs(site: &Site) -> Result<()> {
    let boards = [40.0; 20];
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Defects", "type": "numeric", "values": JOINTS },
        { "name": "Boards", "type": "numeric", "values": boards },
    ])))?;
    page.wait_eq("8".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Quality Tools", "Capability analysis", "Poisson"], "Poisson capability analysis")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let sizes = page.find(Some(dialog), "combobox", Name::Is("Sizes column"))?;
    page.select(sizes, "1")?;
    type_into(&mut page, dialog, "Opportunities for a defect on each unit", "0")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Opportunities for a defect on each unit", "120")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.capability.poisson");
    assert_eq!(call["input"]["opportunities"], 120.0);
    // 127 defects on 800 boards, 0.15875 a board, 85.321% of boards with none, 1322.92 DPMO.
    let text = page.text(entry)?;
    for expected in ["Defects", "0.15875", "85.321", "1322.92"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
