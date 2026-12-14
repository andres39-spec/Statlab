//! Stat › ANOVA › Main effects plot and Interaction plot in the app (P2d), run in the engine's
//! worker, with the numbers worked out by hand.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button};
use crate::Result;

pub const TESTS: &[Test] = &[("factor plots: main effects and interaction of a 2 × 2 experiment", two_by_two_runs)];

/// A 2 × 2 experiment, each combination run twice: (8, 10) gives 5 and 7, (8, 16) 6 and 8,
/// (10, 10) 9 and 11, (10, 16) 13 and 15, so the combinations' means are 6, 7, 10 and 14 and the
/// overall mean 9.25. Current's levels average 6.5 and 12 (a spread of 5.5), Time's 8 and 10.5
/// (2.5), and the interaction effect is ((14 − 7) − (10 − 6))/2 = 1.5.
fn two_by_two_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Strength", "type": "numeric", "values": [5, 9, 6, 13, 7, 11, 8, 15] },
        { "name": "Current", "type": "numeric", "values": [8, 10, 8, 10, 8, 10, 8, 10] },
        { "name": "Time", "type": "text", "values": ["short", "short", "long", "long", "short", "short", "long", "long"] },
    ])))?;
    page.wait_eq("5".to_owned(), |page| cell(page, 0, 0))?;

    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "Main effects plot"], "Main effects plot")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // The first numeric column is the response; the factors are still to choose.
    assert_eq!(page.prop(ok, "disabled")?, true);
    let factors = page.find(Some(dialog), "listbox", Name::Is("Factors"))?;
    page.pick_options(factors, &["C2 Current", "C3-T Time"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.anova.main-effects");
    assert_eq!(call["input"]["responses"], json!([[5, 9, 6, 13, 7, 11, 8, 15]]));
    // Levels in their natural order: 8 before 10, "long" before "short".
    assert_eq!(call["input"]["factors"][1], json!({ "levels": 2, "of": [1, 1, 0, 0, 1, 1, 0, 0] }));
    let text = page.text(entry)?;
    for expected in ["Current", "Time", "9.25", "6.5", "12.0", "5.5", "8.0", "10.5", "2.5", "has no test"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }

    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "Interaction plot"], "Interaction plot")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let factors = page.find(Some(dialog), "listbox", Name::Is("Factors"))?;
    page.pick_options(factors, &["C2 Current"], true)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least 2 factors.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.pick_options(factors, &["C2 Current", "C3-T Time"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let full = page.find(Some(dialog), "checkbox", Name::Starts("Draw each pair both ways round"))?;
    page.click(full)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.anova.interaction");
    let text = page.text(entry)?;
    for expected in ["Current × Time", "1.5", "14.0", "6.0", "7.0", "10.0"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
