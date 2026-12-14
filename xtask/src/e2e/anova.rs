//! Stat › ANOVA › One-way ANOVA in the app (P2d), run in the engine's worker, with the numbers worked
//! out by hand.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("anova: a response by a factor with Tukey's comparisons, refusing two responses", one_way_runs),
    ("anova: one column per level without equal variances gives Welch's test and Games-Howell", welch_runs),
];

fn one_way_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Strength", "type": "numeric", "values": [10, 12, 11, 15, 16, 17, 20, 21, 19] },
        { "name": "Supplier", "type": "text", "values": ["A", "A", "A", "B", "B", "B", "C", "C", "C"] },
        { "name": "Temp", "type": "numeric", "values": [1, 2, 3, 4, 5, 6, 7, 8, 9] },
    ])))?;
    page.wait_eq("10".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "One-way ANOVA"], "One-way ANOVA")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let factor = page.find(Some(dialog), "combobox", Name::Is("Factor (optional)"))?;
    page.select(factor, "1")?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Response"))?;
    page.pick_options(list, &["C1 Strength", "C3 Temp"], true)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("With a factor, choose one response column.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.pick_options(list, &["C3 Temp"], false)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.anova.one-way");
    assert_eq!(
        call["input"],
        json!({ "levels": [[10, 12, 11], [15, 16, 17], [20, 21, 19]], "equalVariances": true, "level": 0.95, "comparisons": ["tukey"] })
    );
    // Means 11, 16 and 20 about 15.667: the factor's SS is 3·(21.778 + 0.111 + 18.778) = 122 on 2
    // DF, the error's 2 + 2 + 2 = 6 on 6, so MS 61 and 1, F = 61, S = 1, R² = 122/128 = 95.31%.
    // B − A = 5 on SE √(2/3) = 0.8165, T = 6.12; every pair differs, so three letters.
    let text = page.text(entry)?;
    for expected in ["Supplier", "61.00", "95.31", "6.12", "Tukey", "Grouping"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn welch_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Line 1", "type": "numeric", "values": [5, 6, 7] },
        { "name": "Line 2", "type": "numeric", "values": [8, 10, 12] },
    ])))?;
    page.wait_eq("5".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "One-way ANOVA"], "One-way ANOVA")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Response"))?;
    page.pick_options(list, &["C1 Line 1"], true)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Without a factor, choose two or more columns")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.pick_options(list, &["C1 Line 1", "C2 Line 2"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let equal = page.find(Some(dialog), "checkbox", Name::Starts("Assume equal variances"))?;
    page.click(equal)?;
    page.find(Some(dialog), "checkbox", Name::Starts("Games-Howell"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.anova.one-way");
    assert_eq!(
        call["input"],
        json!({ "levels": [[5, 6, 7], [8, 10, 12]], "equalVariances": false, "level": 0.95, "comparisons": ["games-howell"] })
    );
    // Variances 1 and 4 over 3 values each: SE² = 1/3 + 4/3 = 5/3, so Welch's F = 16/(5/3) = 9.60 on
    // 1 and (5/3)²/((1/3)²/2 + (4/3)²/2) = 2.94 DF; Games-Howell's T for 2 − 1 is 4/√(5/3) = 3.10.
    let text = page.text(entry)?;
    for expected in ["Welch", "9.60", "2.94", "3.10", "Games-Howell"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
