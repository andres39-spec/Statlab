//! Stat › Basic Statistics' correlation, outlier test and goodness-of-fit test for Poisson in the
//! app (P2c), run in the engine's worker, with the numbers worked out by hand.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("association: Spearman's correlation of two columns, refusing one column", correlation_runs),
    ("association: Grubbs' test of the largest value names its row", outlier_runs),
    ("association: Dixon's r10 of three values, the end with the larger ratio", dixon_runs),
    ("association: a Poisson fit with frequencies and a historical mean, refusing the same column twice", poisson_fit_runs),
];

fn correlation_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Speed", "type": "numeric", "values": [1, 2, 3, 4, 5] },
        { "name": "Wear", "type": "numeric", "values": [2, 4, 5, 4, 5] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "Correlation"], "Correlation")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Samples"))?;
    page.pick_options(list, &["C1 Speed"], true)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least two columns.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.pick_options(list, &["C1 Speed", "C2 Wear"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let spearman = page.find(Some(dialog), "radio", Name::Is("Spearman (ranks: any steady rise or fall)"))?;
    page.click(spearman)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.basic.correlation");
    assert_eq!(call["input"], json!({ "columns": [[1, 2, 3, 4, 5], [2, 4, 5, 4, 5]], "method": "spearman", "level": 0.95 }));
    // Wear's ranks are 1, 2.5, 4.5, 2.5, 4.5: Σ dx·dy = 7, Σ dx² = 10 and Σ dy² = 9, so ρ = 7/√90 = 0.7379.
    let text = page.text(entry)?;
    for expected in ["Speed", "Wear", "0.7379", "Spearman"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn outlier_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Torque", "type": "numeric", "values": [10, 11, 9, 10, 30, 10] }])))?;
    page.wait_eq("10".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "Outlier test"], "Outlier test")?;
    let side = page.find(Some(dialog), "combobox", Name::Is("Value to test"))?;
    page.select(side, "largest")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.basic.outlier");
    assert_eq!(call["input"], json!({ "columns": [[10, 11, 9, 10, 30, 10]], "method": "grubbs", "alternative": "largest" }));
    // The mean is 13.333 and s = √(335.33/5) = 8.1894, so G = 16.667/8.1894 = 2.035, for 30 in row 5.
    let text = page.text(entry)?;
    for expected in ["Torque", "2.035", "row 5"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn dixon_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Torque", "type": "numeric", "values": [10, 30, 11] }])))?;
    page.wait_eq("10".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Basic Statistics", "Outlier test"], "Outlier test")?;
    let method = page.find(Some(dialog), "combobox", Name::Is("Test"))?;
    page.select(method, "r10")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.basic.outlier");
    assert_eq!(call["input"], json!({ "columns": [[10, 30, 11]], "method": "r10", "alternative": "either" }));
    // The largest end's ratio is (30 − 11)/(30 − 10) = 0.95, the smallest's 0.05; for three normal
    // values P(r10 > r) = (3/π)·atan(√3(1 − r)/(1 + r)) = 0.04238, doubled for either end: 0.08476.
    let text = page.text(entry)?;
    for expected in ["Torque", "Dixon", "0.950", "0.08476", "row 2"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn poisson_fit_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Defects", "type": "numeric", "values": [0, 1, 2, 3] },
        { "name": "Units", "type": "numeric", "values": [5, 8, 4, 3] },
    ])))?;
    page.wait_eq("0".to_owned(), |page| cell(page, 0, 0))?;
    let dialog =
        open_dialog(&mut page, &["Stat", "Basic Statistics", "Goodness-of-fit test for Poisson"], "Goodness-of-fit test for Poisson")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let frequencies = page.find(Some(dialog), "combobox", Name::Is("Frequencies (optional)"))?;
    page.select(frequencies, "0")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose a different column for the frequencies.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.select(frequencies, "1")?;
    let historical = type_into(&mut page, dialog, "Historical mean (optional)", "-1")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(historical, "1.2")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.basic.poisson-fit");
    assert_eq!(call["input"], json!({ "values": [0, 1, 2, 3], "frequencies": [5, 8, 4, 3], "historical": 1.2 }));
    // 20 units against a Poisson mean of 1.2: P(X = 0) = e^−1.2 = 0.301194, so 6.0239 units expected.
    let text = page.text(entry)?;
    for expected in ["Defects", "0.301194", "6.0239"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
