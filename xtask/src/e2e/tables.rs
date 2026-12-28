//! Stat › Tables › Tally individual variables, Cross tabulation and chi-square, and Chi-square
//! goodness-of-fit test in the app (P2e), run in the engine's worker, with the numbers worked out
//! by hand.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button};
use crate::Result;

pub const TESTS: &[Test] = &[("tables: tally, a 2 × 2 cross tabulation and a goodness-of-fit test", tables_runs)];

/// Two lines' results, already counted: line 1 passed 3 and failed 1, line 2 passed 1 and failed 3.
/// Every expected count is 2, so Pearson's chi-square is 4 · 1²/2 = 2 on 1 degree of freedom
/// (p = 0.1573), and Fisher's exact test adds the tables 1, 3, 0 and 4 failures of line 1:
/// (16 + 16 + 1 + 1)/70 = 0.4857. A 4-cavity tool's 80 short shots, 18, 14, 31 and 17, against
/// equal shares of 20: chi-square 0.2 + 1.8 + 6.05 + 0.45 = 8.5 on 3 degrees of freedom (p = 0.0367).
fn tables_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Line", "type": "numeric", "values": [1, 1, 2, 2] },
        { "name": "Result", "type": "text", "values": ["Pass", "Fail", "Pass", "Fail"] },
        { "name": "Count", "type": "numeric", "values": [3, 1, 1, 3] },
        { "name": "Shots", "type": "numeric", "values": [18, 14, 31, 17] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;

    let dialog = open_dialog(&mut page, &["Stat", "Tables", "Tally individual variables"], "Tally individual variables")?;
    let variables = page.find(Some(dialog), "listbox", Name::Is("Variables"))?;
    page.pick_options(variables, &["C1 Line"], false)?;
    page.pick_options(variables, &["C2-T Result"], true)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.tables.tally");
    // Text levels in order: Fail before Pass.
    assert_eq!(call["input"]["columns"], json!([{ "levels": 2, "of": [1, 0, 1, 0] }]));
    let text = page.text(entry)?;
    for expected in ["Fail", "Pass", "50.00"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }

    let dialog = open_dialog(&mut page, &["Stat", "Tables", "Cross tabulation and chi-square"], "Cross tabulation and chi-square")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let frequencies = page.find(Some(dialog), "combobox", Name::Is("Frequencies (optional)"))?;
    // The same column twice cannot run.
    page.select(frequencies, "0")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose three different columns.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.select(frequencies, "2")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.tables.cross-tabulation");
    assert_eq!(call["input"]["frequencies"], json!([3, 1, 1, 3]));
    let text = page.text(entry)?;
    for expected in ["Pearson", "2.0000", "0.157", "0.486", "Fisher"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }

    let dialog = open_dialog(&mut page, &["Stat", "Tables", "Chi-square goodness-of-fit test"], "Chi-square goodness-of-fit test")?;
    let observed = page.find(Some(dialog), "combobox", Name::Is("Observed counts"))?;
    page.select(observed, "3")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.tables.chi-square-fit");
    assert_eq!(call["input"]["counts"], json!([18, 14, 31, 17]));
    let text = page.text(entry)?;
    for expected in ["8.5000", "0.037", "6.0500"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
