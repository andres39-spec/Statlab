//! Stat › Equivalence Tests in the app (P2g), each dialog run in the engine's worker, with the
//! numbers worked out by hand.

use serde_json::json;

use super::{El, Name, Page, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("equivalence: 1-sample from a summary, 2-sample and paired", one_two_and_paired),
    ("equivalence: a 2×2 crossover with a text treatment column", crossover),
];

fn worksheet() -> serde_json::Value {
    json!([
        { "name": "Before", "type": "numeric", "values": [1, 2, 3, 4, 5] },
        { "name": "After", "type": "numeric", "values": [3, 4, 5, 6, 7] },
        { "name": "Gauge", "type": "numeric", "values": [10, 12, 14, 16] },
        { "name": "Master", "type": "numeric", "values": [9.5, 12, 13.5, 16] },
        { "name": "Strength", "type": "numeric", "values": [10, 11, 12, 12.5, 11, 10.4, 13, 12.2] },
        { "name": "Unit", "type": "numeric", "values": [1, 1, 2, 2, 3, 3, 4, 4] },
        { "name": "Period", "type": "numeric", "values": [1, 2, 1, 2, 1, 2, 1, 2] },
        { "name": "Coating", "type": "text", "values": ["Old", "New", "Old", "New", "New", "Old", "New", "Old"] },
    ])
}

/// The text of the entry an analysis adds, with its command checked.
fn run(page: &mut Page, dialog: El, command: &str) -> Result<String> {
    press_button(page, Some(dialog), "OK")?;
    let entry = finished_entry(page)?;
    assert_eq!(last_call(page)?["command"], command);
    page.text(entry)
}

fn contains(text: &str, expected: &[&str]) {
    for fragment in expected {
        assert!(text.contains(fragment), "{fragment} in {text}");
    }
}

/// 1-sample: 16 values of mean 10.5 and standard deviation 2 against 10 ± 1, so D = 0.5, SE = 0.5
/// on 15 degrees of freedom: the lower test's t = 3 (p = 0.0045) and the upper's t = −1 (p =
/// 0.1666), so equivalence is not shown. 2-sample: After 3 to 7 against Before 1 to 5, D = 2,
/// SE = 1 with Welch's 8 degrees of freedom; within −2.5 and 4 the upper test's t = −2 gives p =
/// 0.0403, the lower's t = 4.5 p = 0.0010, so equivalence is shown. Paired: Gauge − Master is 0.5,
/// 0, 0.5 and 0, mean 0.25 and SE 0.1443 on 3 degrees of freedom; above −0.5, t = 5.196 and p =
/// 0.0069.
fn one_two_and_paired(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(worksheet()))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;

    let dialog = open_dialog(&mut page, &["Stat", "Equivalence Tests", "1-sample"], "1-sample")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let summarized = page.find(Some(dialog), "radio", Name::Is("Summarized data"))?;
    page.click(summarized)?;
    type_into(&mut page, dialog, "Sample size", "16")?;
    type_into(&mut page, dialog, "Mean", "10.5")?;
    type_into(&mut page, dialog, "Standard deviation", "2")?;
    type_into(&mut page, dialog, "Target", "10")?;
    let lower = type_into(&mut page, dialog, "Lower limit", "1")?;
    type_into(&mut page, dialog, "Upper limit", "1")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("The lower limit must be below the upper limit.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(lower, "-1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let text = run(&mut page, dialog, "stat.equivalence.one-sample")?;
    contains(&text, &["0.1666", "0.004", "3.000", "15"]);
    assert_eq!(
        last_call(&mut page)?["input"],
        json!({
            "sample": { "n": 16, "mean": 10.5, "stdev": 2 }, "target": 10, "multiply": false,
            "hypothesis": "between", "lower": -1, "upper": 1, "level": 0.95,
        })
    );

    let dialog = open_dialog(&mut page, &["Stat", "Equivalence Tests", "2-sample"], "2-sample")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let test = page.find(Some(dialog), "combobox", Name::Is("Test sample"))?;
    let reference = page.find(Some(dialog), "combobox", Name::Is("Reference sample"))?;
    page.select(test, "1")?;
    page.select(reference, "1")?;
    type_into(&mut page, dialog, "Lower limit", "-2.5")?;
    type_into(&mut page, dialog, "Upper limit", "4")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.select(reference, "0")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let text = run(&mut page, dialog, "stat.equivalence.two-sample")?;
    contains(&text, &["After", "Before", "0.040", "8"]);
    let input = last_call(&mut page)?["input"].clone();
    assert_eq!((&input["test"], &input["reference"]), (&json!({ "values": [3, 4, 5, 6, 7] }), &json!({ "values": [1, 2, 3, 4, 5] })));
    assert_eq!((&input["form"], &input["pooled"]), (&json!("difference"), &json!(false)));

    let dialog = open_dialog(&mut page, &["Stat", "Equivalence Tests", "Paired"], "Paired")?;
    let test = page.find(Some(dialog), "combobox", Name::Is("Test sample"))?;
    let reference = page.find(Some(dialog), "combobox", Name::Is("Reference sample"))?;
    page.select(test, "2")?;
    page.select(reference, "3")?;
    let hypothesis = page.find(Some(dialog), "combobox", Name::Is("Alternative hypothesis"))?;
    page.select(hypothesis, "greater")?;
    type_into(&mut page, dialog, "Lower limit", "-0.5")?;
    let text = run(&mut page, dialog, "stat.equivalence.paired")?;
    contains(&text, &["Gauge", "Master", "0.007"]);
    let input = last_call(&mut page)?["input"].clone();
    assert_eq!((&input["hypothesis"], &input["lower"], &input["upper"]), (&json!("greater"), &json!(-0.5), &json!(null)));
    page.no_errors()
}

/// Units 1 and 2 had the old coating first (10 then 11, 12 then 12.5), units 3 and 4 the new one
/// (11 then 10.4, 13 then 12.2). The half differences are −0.5 and −0.25 in the first sequence,
/// 0.3 and 0.4 in the second, so New − Old is 0.35 + 0.375 = 0.725, s_pd = √(0.03625/2) = 0.1346
/// on 2 degrees of freedom; within ±2 the upper test's t = −9.47 gives p = 0.0055.
fn crossover(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(worksheet()))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Equivalence Tests", "2×2 crossover design"], "2×2 crossover design")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    for (name, value) in [("Response", "4"), ("Subjects", "5"), ("Period", "6"), ("Treatment", "7")] {
        let field = page.find(Some(dialog), "combobox", Name::Is(name))?;
        page.select(field, value)?;
    }
    // The test treatment starts as the last value in order, Old; a value the column lacks is refused.
    let level = page.find(Some(dialog), "textbox", Name::Is("Test treatment"))?;
    page.wait_eq(json!("Old"), |page| page.prop(level, "value"))?;
    type_into(&mut page, dialog, "Lower limit", "-2")?;
    type_into(&mut page, dialog, "Upper limit", "2")?;
    page.fill(level, "Newer")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(level, "New")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let text = run(&mut page, dialog, "stat.equivalence.crossover")?;
    contains(&text, &["0.725", "0.005"]);
    let input = last_call(&mut page)?["input"].clone();
    assert_eq!(input["treatment"], json!({ "levels": 2, "of": [1, 0, 1, 0, 0, 1, 0, 1] }));
    assert_eq!((&input["test"], &input["form"]), (&json!(0), &json!("difference")));
    page.no_errors()
}
