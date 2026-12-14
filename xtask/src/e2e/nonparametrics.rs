//! Stat › Nonparametrics in the app (P2f), each dialog run in the engine's worker, with the numbers
//! worked out by hand.

use serde_json::json;

use super::{El, Name, Page, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("nonparametrics: sign and Wilcoxon tests, Mann-Whitney and the runs test", one_and_two_samples),
    ("nonparametrics: Kruskal-Wallis, Mood's median test and the Friedman test", by_factors),
];

fn worksheet() -> serde_json::Value {
    json!([
        { "name": "Torque", "type": "numeric", "values": [3, 5, 7, 8, 9, 12] },
        { "name": "Day", "type": "numeric", "values": [1, 2, 3] },
        { "name": "Night", "type": "numeric", "values": [4, 5, 6, 7] },
        { "name": "Yield", "type": "numeric", "values": [1, 2, 3, 4, 5, 6, 7, 8, 9] },
        { "name": "Line", "type": "text", "values": ["A", "A", "A", "B", "B", "B", "C", "C", "C"] },
        { "name": "Cycle", "type": "numeric", "values": [1, 2, 1, 2, 1, 2, 1, 2] },
        { "name": "Hold", "type": "numeric", "values": [10, 20, 30, 11, 21, 31] },
        { "name": "Setting", "type": "numeric", "values": [1, 2, 3, 1, 2, 3] },
        { "name": "Shift", "type": "numeric", "values": [1, 1, 1, 2, 2, 2] },
    ])
}

/// The text of the entry an analysis adds, with its command checked.
fn run(page: &mut Page, dialog: El, command: &str) -> Result<String> {
    press_button(page, Some(dialog), "OK")?;
    let entry = finished_entry(page)?;
    let call = last_call(page)?;
    assert_eq!(call["command"], command);
    page.text(entry)
}

fn contains(text: &str, expected: &[&str]) {
    for fragment in expected {
        assert!(text.contains(fragment), "{fragment} in {text}");
    }
}

/// Torque 3, 5, 7, 8, 9 and 12 against a median of 4: 5 above and 1 below, so the sign test's
/// two-sided p = 2·7/64 = 0.21875; the distances −1, 1, 3, 4, 5 and 8 rank 1.5, 1.5, 3, 4, 5 and 6,
/// so Wilcoxon's W = 19.5. Day 1, 2, 3 against night 4 to 7: W = 6, the smallest of C(7, 3) = 35
/// rank sums, so the exact two-sided p = 2/35 = 0.05714, and the median of the 12 differences is
/// −3.5. The cycle 1, 2, 1, 2, … has 8 runs about its mean 1.5 where 5 are expected; 8 runs or 2
/// each have probability 2/70, so the exact p = 4/70 = 0.05714.
fn one_and_two_samples(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(worksheet()))?;
    page.wait_eq("3".to_owned(), |page| cell(page, 0, 0))?;

    for (item, command, expected) in [
        ("1-sample sign test", "stat.nonparametrics.sign", &["Torque", "0.219"][..]),
        ("1-sample Wilcoxon", "stat.nonparametrics.wilcoxon", &["Torque", "19.5"][..]),
    ] {
        let dialog = open_dialog(&mut page, &["Stat", "Nonparametrics", item], item)?;
        let samples = page.find(Some(dialog), "listbox", Name::Is("Samples"))?;
        page.pick_options(samples, &["C1 Torque"], true)?;
        type_into(&mut page, dialog, "Hypothesized median", "4")?;
        let text = run(&mut page, dialog, command)?;
        contains(&text, expected);
        let call = last_call(&mut page)?;
        assert_eq!((&call["input"]["median"], &call["input"]["level"]), (&json!(4), &json!(0.95)));
    }

    let dialog = open_dialog(&mut page, &["Stat", "Nonparametrics", "Mann-Whitney"], "Mann-Whitney")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let first = page.find(Some(dialog), "combobox", Name::Is("Sample 1"))?;
    let second = page.find(Some(dialog), "combobox", Name::Is("Sample 2"))?;
    page.select(first, "1")?;
    page.select(second, "1")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose two different columns.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.select(second, "2")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let text = run(&mut page, dialog, "stat.nonparametrics.mann-whitney")?;
    contains(&text, &["Day", "Night", "0.05714", "3.5"]);
    let call = last_call(&mut page)?;
    assert_eq!((&call["input"]["first"], &call["input"]["second"]), (&json!([1, 2, 3]), &json!([4, 5, 6, 7])));

    let dialog = open_dialog(&mut page, &["Stat", "Nonparametrics", "Runs test"], "Runs test")?;
    let samples = page.find(Some(dialog), "listbox", Name::Is("Samples"))?;
    page.pick_options(samples, &["C1 Torque"], false)?;
    page.pick_options(samples, &["C6 Cycle"], true)?;
    let text = run(&mut page, dialog, "stat.nonparametrics.runs")?;
    contains(&text, &["Cycle", "0.05714", "1.5"]);
    assert_eq!(last_call(&mut page)?["input"]["above"], json!(null));
    page.no_errors()
}

/// Yield 1 to 9 by line A, B, C (three each): mean ranks 2, 5 and 8, so H = 12/90·3·(9 + 0 + 9) =
/// 7.2 on 2 degrees of freedom, p = e^−3.6 = 0.02732. About the overall median 5, the lines have
/// 3, 2 and 0 values at or below it, so Mood's chi-square is 2.8 + 3.5 = 6.3, p = e^−3.15 =
/// 0.04285. Hold by setting in two shifts ranks 1, 2, 3 in both, rank sums 2, 4 and 6, so
/// Friedman's S = 12/24·(4 + 0 + 4) = 4, p = e^−2 = 0.1353.
fn by_factors(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(worksheet()))?;
    page.wait_eq("3".to_owned(), |page| cell(page, 0, 0))?;

    for (item, command, expected) in [
        ("Kruskal-Wallis", "stat.nonparametrics.kruskal-wallis", &["7.20", "0.02732"][..]),
        ("Mood's median test", "stat.nonparametrics.mood-median", &["6.30", "0.04285"][..]),
    ] {
        let dialog = open_dialog(&mut page, &["Stat", "Nonparametrics", item], item)?;
        let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
        let response = page.find(Some(dialog), "combobox", Name::Is("Response"))?;
        let factor = page.find(Some(dialog), "combobox", Name::Is("Factor"))?;
        page.select(response, "3")?;
        page.select(factor, "3")?;
        page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
        page.select(factor, "4")?;
        page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
        let text = run(&mut page, dialog, command)?;
        contains(&text, expected);
        assert_eq!(last_call(&mut page)?["input"]["factor"], json!({ "levels": 3, "of": [0, 0, 0, 1, 1, 1, 2, 2, 2] }));
    }

    let dialog = open_dialog(&mut page, &["Stat", "Nonparametrics", "Friedman test"], "Friedman test")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response"))?;
    let treatment = page.find(Some(dialog), "combobox", Name::Is("Treatment"))?;
    let block = page.find(Some(dialog), "combobox", Name::Is("Blocks"))?;
    page.select(response, "6")?;
    page.select(treatment, "7")?;
    page.select(block, "7")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.select(block, "8")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let text = run(&mut page, dialog, "stat.nonparametrics.friedman")?;
    contains(&text, &["4.00", "0.1353"]);
    page.no_errors()
}
