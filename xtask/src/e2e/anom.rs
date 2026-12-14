//! Stat › ANOVA › Analysis of means in the app (P2d), run in the engine's worker, with the numbers
//! worked out by hand and h checked against Nelson's (1983) tables.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("anom: a response by a factor marks the levels outside the decision limits", by_factor_runs),
    ("anom: binomial samples need their size, and the proportions get limits", binomial_runs),
];

fn by_factor_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Strength", "type": "numeric", "values": [10, 12, 11, 15, 16, 17, 20, 21, 19] },
        { "name": "Supplier", "type": "text", "values": ["A", "A", "A", "B", "B", "B", "C", "C", "C"] },
    ])))?;
    page.wait_eq("10".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "Analysis of means"], "Analysis of means")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // Normal data need a factor.
    assert_eq!(page.prop(ok, "disabled")?, true);
    let factor = page.find(Some(dialog), "combobox", Name::Is("Factor"))?;
    page.select(factor, "1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let alpha = type_into(&mut page, dialog, "Significance level (α)", "0.7")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Enter a number from 0.000001 to 0.5.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(alpha, "0.05")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.anova.means");
    assert_eq!(call["input"]["distribution"], "normal");
    assert_eq!(call["input"]["levels"], json!([[10, 12, 11], [15, 16, 17], [20, 21, 19]]));
    assert_eq!(call["input"]["alpha"], json!(0.05));
    // Means 11, 16 and 20 about 15.667 with S = 1 on 6 DF; h(0.05; 3, 6) = 3.068 (Nelson: 3.07), so
    // the limits are 15.667 ± 3.068·√(6/27) = 14.220 to 17.113: A below, C above, B inside.
    let text = page.text(entry)?;
    for expected in ["Supplier", "15.667", "3.06827", "14.220", "17.113", "Exact", "(A, C)"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn binomial_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([{ "name": "Rejects", "type": "numeric", "values": [2, 3, 12, 4] }])))?;
    page.wait_eq("2".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "Analysis of means"], "Analysis of means")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let binomial = page.find(Some(dialog), "radio", Name::Is("Binomial (defectives in samples of one size)"))?;
    page.click(binomial)?;
    page.find(Some(dialog), "combobox", Name::Is("Counts"))?;
    // Binomial data need the samples' size.
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    let size = type_into(&mut page, dialog, "Sample size", "2.5")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Enter a whole number, at least 1.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(size, "50")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.anova.means");
    assert_eq!(call["input"]["distribution"], "binomial");
    assert_eq!(call["input"]["counts"], json!([2, 3, 12, 4]));
    assert_eq!(call["input"]["size"], json!(50));
    // 21 of 200: p̄ = 0.105, with h(0.05; 4, ∞) = 2.468 (Nelson: 2.47) the limits are
    // 0.105 ± 2.468·√(0.105·0.895/50)·√(3/4) = 0.012321 to 0.197679, so the third sample, 0.24, is out.
    let text = page.text(entry)?;
    for expected in
        ["Rejects", "0.105", "2.46848", "0.012321", "0.197679", "0.240000", "1 of the 4 points is outside the decision limits (3)"]
    {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
