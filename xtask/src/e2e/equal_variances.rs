//! Stat › ANOVA › Test for equal variances in the app (P2d), run in the engine's worker, with the
//! numbers worked out by hand.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[("equal variances: a response by a factor, with and without normal data", by_factor_runs)];

fn by_factor_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Width", "type": "numeric", "values": [10, 11, 12, 10, 12, 14, 10, 13, 16] },
        { "name": "Head", "type": "text", "values": ["A", "A", "A", "B", "B", "B", "C", "C", "C"] },
    ])))?;
    page.wait_eq("10".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "Test for equal variances"], "Test for equal variances")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // One response column needs a factor.
    assert_eq!(page.prop(ok, "disabled")?, true);
    let factor = page.find(Some(dialog), "combobox", Name::Is("Factor (optional)"))?;
    page.select(factor, "1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let level = type_into(&mut page, dialog, "Confidence level (%)", "100")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(level, "95")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.anova.equal-variances");
    assert_eq!(call["input"]["levels"], json!([[10, 11, 12], [10, 12, 14], [10, 13, 16]]));
    assert_eq!(call["input"]["normal"], json!(false));
    // Standard deviations 1, 2 and 3. Levene's test on the distances from each median, (1, 0, 1),
    // (2, 0, 2) and (3, 0, 3): between 8/3 on 2 DF, within 28/3 on 6, so F = (4/3)/(14/9) = 6/7, and
    // its p-value on 2 and 6 DF is (1 + 2F/6)^−3 = 343/729 = 0.4705. Each interval is at
    // 1 − 0.05/3 = 98.3333%.
    let text = page.text(entry)?;
    for expected in ["Head", "1.000", "2.000", "3.000", "Multiple comparisons", "Levene", "0.86", "0.4705", "98.3333%"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    assert!(!text.contains("Bartlett: "), "{text}");

    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "Test for equal variances"], "Test for equal variances")?;
    let factor = page.find(Some(dialog), "combobox", Name::Is("Factor (optional)"))?;
    page.select(factor, "1")?;
    let normal = page.find(Some(dialog), "checkbox", Name::Starts("Assume normal data"))?;
    page.click(normal)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["input"]["normal"], json!(true));
    // Bartlett: S²p = 28/6, so T = [6 ln(28/6) − 2(ln 1 + ln 4 + ln 9)] / [1 + (3/2 − 1/6)/6] =
    // 1.69825, and its p-value on 2 DF is e^(−T/2) = 0.4278. The chi-square intervals of σ₁ = 1 at
    // 98.3333% are √(2/χ²), with χ² on 2 DF −2 ln q at q = 0.008333 and 0.991667, 9.5750 and 0.016736:
    // 0.457 to 10.932.
    let text = page.text(entry)?;
    for expected in ["Bartlett: ", "1.70", "0.4278", "0.4705", "(0.457, 10.932)"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
