//! Stat › Power and Sample Size in the app (P2h), each dialog run in the engine's worker, with the
//! numbers those of the Learn articles' worked examples.

use serde_json::json;

use super::{Name, Site, Test, es, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("power: 1-sample Z sample size, with two of three lists and a bad power value", one_z),
    ("power: one-way ANOVA's power with a decimal comma", one_way),
    ("power: sample size to estimate a proportion, with a bad margin", estimation),
    ("power: what tolerance intervals of 30 and 100 values allow, with a decimal comma", tolerance_intervals),
];

fn contains(text: &str, expected: &[&str]) {
    for fragment in expected {
        assert!(text.contains(fragment), "{fragment} in {text}");
    }
}

/// A filler at σ = 1.2 g and a 1.0 g shift, two-sided at α = 0.05: 90% power takes 16 jars, with
/// power 0.915 (Learn: sample size for a 1-sample Z test).
fn one_z(site: &Site) -> Result<()> {
    let mut page = site.open(mx())?;
    let dialog = open_dialog(&mut page, &["Stat", "Power and Sample Size", "1-sample Z"], "1-sample Z")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    type_into(&mut page, dialog, "Differences", "1")?;
    let powers = type_into(&mut page, dialog, "Power values", "0.9 1.5")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Enter power values between 0 and 1, such as 0.9.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(powers, "0.9")?;
    type_into(&mut page, dialog, "Known standard deviation (σ)", "1.2")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // All three lists given: nothing is left to work out.
    let sizes = type_into(&mut page, dialog, "Sample sizes", "10")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(sizes, "")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.power.one-z");
    assert_eq!(call["input"]["sizes"], json!([]));
    assert_eq!(call["input"]["effects"], json!([1]));
    assert_eq!(call["input"]["powers"], json!([0.9]));
    assert_eq!(call["input"]["sigma"], json!(1.2));
    assert_eq!(call["input"]["alternative"], "not-equal");
    assert_eq!(call["input"]["alpha"], json!(0.05));
    let text = page.text(entry)?;
    contains(&text, &["16", "0.915"]);
    Ok(())
}

/// Four cavities at σ = 0.04 mm and a largest difference of 0.06 mm: 10 parts a cavity give power
/// 0.765 and 11 give 0.812 (Learn: sample size for one-way ANOVA), typed with decimal commas.
fn one_way(site: &Site) -> Result<()> {
    let mut page = site.open(es())?;
    let dialog = open_dialog(&mut page, &["Stat", "Power and Sample Size", "One-way ANOVA"], "One-way ANOVA")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Sample sizes (each group)", "10 11")?;
    type_into(&mut page, dialog, "Largest differences between means", "0,06")?;
    type_into(&mut page, dialog, "Number of levels", "4")?;
    type_into(&mut page, dialog, "Standard deviation", "0,04")?;
    type_into(&mut page, dialog, "Significance level", "0,05")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    assert!(!page.text(dialog)?.contains("Alternative hypothesis"));
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.power.one-way");
    assert_eq!(call["input"]["effects"], json!([0.06]));
    assert_eq!(call["input"]["sizes"], json!([10, 11]));
    assert_eq!(call["input"]["levels"], json!(4));
    let text = page.text(entry)?;
    contains(&text, &["0,765", "0,812"]);
    Ok(())
}

/// A rework rate near 10% within ±3 points, 95% two-sided: the exact interval needs 492
/// assemblies (Learn: sample size for estimation).
fn estimation(site: &Site) -> Result<()> {
    let mut page = site.open(mx())?;
    let dialog = open_dialog(&mut page, &["Stat", "Power and Sample Size", "Sample size for estimation"], "Sample size for estimation")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let what = page.find(Some(dialog), "combobox", Name::Is("What to estimate"))?;
    page.select(what, "proportion")?;
    let planning = type_into(&mut page, dialog, "Planning proportion", "1.1")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Enter a proportion between 0 and 1.")))?;
    page.fill(planning, "0.1")?;
    let margins = type_into(&mut page, dialog, "Margins of error", "-0.03")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Enter margins above 0.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(margins, "0.03")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // Both lists given: nothing is left to work out.
    let sizes = type_into(&mut page, dialog, "Sample sizes", "100")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(sizes, "")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.power.estimation");
    assert_eq!(call["input"]["parameter"], "proportion");
    assert_eq!(call["input"]["planning"], json!(0.1));
    assert_eq!(call["input"]["margins"], json!([0.03]));
    assert_eq!(call["input"]["sizes"], json!([]));
    assert_eq!(call["input"]["interval"], "two-sided");
    assert_eq!(call["input"]["level"], json!(95));
    let text = page.text(entry)?;
    contains(&text, &["492", "0.0299782"]);
    Ok(())
}

/// 95% coverage with 95% confidence and a 5% chance of more: 30 values allow a normal interval
/// up to 99.776% and give the nonparametric one 44.65% confidence; 100 values, 98.6914% and
/// 96.29% (Help › Examples' fill weights), typed with decimal commas.
fn tolerance_intervals(site: &Site) -> Result<()> {
    let mut page = site.open(es())?;
    let dialog = open_dialog(
        &mut page,
        &["Stat", "Power and Sample Size", "Sample size for tolerance intervals"],
        "Sample size for tolerance intervals",
    )?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Minimum percentage of the population in the interval", "95")?;
    type_into(&mut page, dialog, "Chance of covering more than the maximum", "0,05")?;
    let sizes = type_into(&mut page, dialog, "Sample sizes", "30 1")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Enter whole numbers from 2 to 10,000,000.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(sizes, "30 100")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.power.tolerance-intervals");
    assert_eq!(call["input"]["coverage"], json!(95));
    assert_eq!(call["input"]["sizes"], json!([30, 100]));
    assert_eq!(call["input"]["targets"], json!([]));
    assert_eq!(call["input"]["interval"], "two-sided");
    assert_eq!(call["input"]["probability"], json!(0.05));
    let text = page.text(entry)?;
    contains(&text, &["99,776", "44,65", "98,6914", "96,29"]);
    Ok(())
}
