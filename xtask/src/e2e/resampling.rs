//! Stat › Resampling in the app (P2i), each dialog run in the engine's worker, with the numbers
//! worked out by hand.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[("resampling: the 1- and 2-sample bootstraps and the randomization test", resampling)];

fn worksheet() -> serde_json::Value {
    json!([
        { "name": "Torque", "type": "numeric", "values": [3, 5, 7, 8, 9, 12] },
        { "name": "Day", "type": "numeric", "values": [1, 2, 3] },
        { "name": "Night", "type": "numeric", "values": [4, 5, 6, 7] },
    ])
}

fn contains(text: &str, expected: &[&str]) {
    for fragment in expected {
        assert!(text.contains(fragment), "{fragment} in {text}");
    }
}

/// Torque's mean is 44/6 = 7.333; day 1, 2, 3 against night 4 to 7 differ by 2 − 5.5 = −3.5 in
/// their means. Of the C(7, 3) = 35 ways to split the seven values into three and four, only
/// {1, 2, 3} and {5, 6, 7} give means 3.5 apart, so the exact two-sided p = 2/35 = 0.057.
fn resampling(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(worksheet()))?;
    page.wait_eq("3".to_owned(), |page| cell(page, 0, 0))?;

    let dialog = open_dialog(&mut page, &["Stat", "Resampling", "1-sample bootstrap"], "1-sample bootstrap")?;
    let samples = page.find(Some(dialog), "listbox", Name::Is("Samples"))?;
    page.pick_options(samples, &["C1 Torque"], true)?;
    type_into(&mut page, dialog, "Number of resamples", "500")?;
    type_into(&mut page, dialog, "Seed", "7")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.resampling.bootstrap-one");
    assert_eq!(
        (&call["input"]["statistic"], &call["input"]["resamples"], &call["input"]["seed"], &call["input"]["level"]),
        (&json!("mean"), &json!(500), &json!(7), &json!(0.95))
    );
    contains(&page.text(entry)?, &["Torque", "7.333", "500"]);

    let dialog = open_dialog(&mut page, &["Stat", "Resampling", "2-sample bootstrap"], "2-sample bootstrap")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let first = page.find(Some(dialog), "combobox", Name::Is("Sample 1"))?;
    let second = page.find(Some(dialog), "combobox", Name::Is("Sample 2"))?;
    page.select(first, "1")?;
    page.select(second, "1")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose two different columns.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.select(second, "2")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.resampling.bootstrap-two");
    assert_eq!((&call["input"]["first"], &call["input"]["second"]), (&json!([1, 2, 3]), &json!([4, 5, 6, 7])));
    assert_eq!((&call["input"]["resamples"], &call["input"]["seed"]), (&json!(10000), &json!(2026)));
    let text = page.text(entry)?;
    contains(&text, &["Day", "Night"]);
    assert!(text.contains("−3.5") || text.contains("-3.5"), "{text}");

    let dialog = open_dialog(&mut page, &["Stat", "Resampling", "Randomization test"], "Randomization test")?;
    let first = page.find(Some(dialog), "combobox", Name::Is("Sample 1"))?;
    let second = page.find(Some(dialog), "combobox", Name::Is("Sample 2"))?;
    page.select(first, "1")?;
    page.select(second, "2")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.resampling.randomization");
    assert_eq!((&call["input"]["alternative"], &call["input"]["method"]), (&json!("not-equal"), &json!("auto")));
    contains(&page.text(entry)?, &["Every split", "in 35 ways; in 2 of them", "p = 0.057"]);
    page.no_errors()
}
