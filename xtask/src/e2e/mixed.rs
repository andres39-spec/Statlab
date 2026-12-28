//! Stat › ANOVA › Mixed effects model and Stat › Quality Tools › Gage study › Expanded gage R&R (P11)
//! in the app, run in the engine's worker, with the numbers worked out by hand.

use serde_json::json;

use super::{Name, Page, Setup, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("mixed: two presses on three batches at random, refusing no random factor", presses_on_batches),
    ("mixed: lots nested within suppliers, their terms ticked one by one, refusing a nesting in a circle", lots_within_suppliers),
    ("mixed: an expanded gage R&R of two gauges, its interactions unticked", expanded_study),
    ("mixed: both dialogs fit a phone 360 pixels wide", phone),
];

fn presses_on_batches(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Yield", "type": "numeric", "values": [10, 14, 18, 13, 16, 22] },
        { "name": "Press", "type": "text", "values": ["a", "a", "a", "b", "b", "b"] },
        { "name": "Batch", "type": "numeric", "values": [1, 2, 3, 1, 2, 3] },
    ])))?;
    page.wait_eq("10".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "Mixed effects model"], "Mixed effects model")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let fixed = page.find(Some(dialog), "listbox", Name::Is("Fixed factors"))?;
    page.pick_options(fixed, &["C2-T Press"], true)?;
    // Fixed factors alone are the general linear model's.
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least one random factor")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let random = page.find(Some(dialog), "listbox", Name::Is("Random factors"))?;
    page.pick_options(random, &["C3 Batch"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // Each batch ran once on each press, so their interaction can't be told from the error.
    let main = page.find(Some(dialog), "radio", Name::Is("Main effects: each factor and covariate alone"))?;
    page.click(main)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.anova.mixed");
    assert_eq!(call["input"]["terms"], json!([[0], [1]]));
    assert_eq!(call["input"]["method"], json!("reml"));
    assert_eq!(call["input"]["test"], json!("kenwardRoger"));
    // Press b less press a is 3, 2 and 4: a mean of 3 with a variance of 1, so the error's variance is
    // 0.5 and F = 3²/(1/3) = 27.00 on 1 and 2 degrees of freedom. The batches' means 11.5, 15 and 20
    // give a mean square of 36.5, so their variance is (36.5 − 0.5)/2 = 18, 97.30% of the total 18.5.
    let text = page.text(entry)?;
    for expected in ["Yield", "Press", "Batch", "18", "97.30", "0.5", "27.00", "14", "17", "Tukey"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn lots_within_suppliers(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Purity", "type": "numeric", "values": [10, 12, 14, 16, 20, 22, 24, 26, 30, 32, 34, 36] },
        { "name": "Supplier", "type": "text", "values": ["A", "A", "A", "A", "B", "B", "B", "B", "C", "C", "C", "C"] },
        { "name": "Lot", "type": "numeric", "values": [1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2] },
    ])))?;
    page.wait_eq("10".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "Mixed effects model"], "Mixed effects model")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let random = page.find(Some(dialog), "listbox", Name::Is("Random factors"))?;
    page.pick_options(random, &["C2-T Supplier", "C3 Lot"], true)?;
    let factor = page.find(Some(dialog), "combobox", Name::Is("Factor 1"))?;
    page.select(factor, "2")?;
    let within = page.find(Some(dialog), "combobox", Name::Is("Factor 1 is nested in"))?;
    page.select(within, "1")?;
    press_button(&mut page, Some(dialog), "Add a nested factor")?;
    let second = page.find(Some(dialog), "combobox", Name::Is("Factor 2"))?;
    page.select(second, "1")?;
    let circle = page.find(Some(dialog), "combobox", Name::Is("Factor 2 is nested in"))?;
    page.select(circle, "2")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("A factor cannot be nested in itself")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.select(second, "-1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let chosen = page.find(Some(dialog), "radio", Name::Is("Choose the terms one by one"))?;
    page.click(chosen)?;
    // A factor and the one it is nested in make no interaction, so both boxes are the two factors'.
    for term in ["Supplier", "Lot"] {
        let tick = page.find(Some(dialog), "checkbox", Name::Is(term))?;
        page.wait_eq(json!(true), |page| page.prop(tick, "checked"))?;
    }
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.anova.mixed");
    assert_eq!(call["input"]["terms"], json!([[0], [1]]));
    assert_eq!(call["input"]["factors"][1]["nested"], json!([0]));
    // Each lot's two readings lie 2 apart, so the error's variance is 2; the lots lie ±2 about their
    // supplier's mean, a mean square of 16, so theirs is (16 − 2)/2 = 7; and the suppliers' means 13,
    // 23 and 33 give 400, so theirs is (400 − 16)/4 = 96: 91.43%, 6.67% and 1.90% of 105.
    let text = page.text(entry)?;
    for expected in ["Purity", "Lot(Supplier)", "96", "7", "91.43", "6.67", "1.90", "105"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn expanded_study(site: &Site) -> Result<()> {
    // Two parts 8 apart, read twice by each of two operators with each of two gauges, gauge G2 reading
    // 2 above G1 and the two readings of each cell 1 either side of the truth.
    let of = |f: &dyn Fn(usize) -> i64| (0..16).map(f).collect::<Vec<_>>();
    let name = |a: &str, b: &str, bit: usize| (0..16).map(|i| if i >> bit & 1 == 0 { a } else { b }.to_owned()).collect::<Vec<_>>();
    let readings = of(&|i| 20 + 8 * (i as i64 >> 3 & 1) + 2 * (i as i64 >> 1 & 1) + if i & 1 == 0 { -1 } else { 1 });
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Reading", "type": "numeric", "values": readings },
        { "name": "Part", "type": "numeric", "values": of(&|i| (i as i64 >> 3) + 1) },
        { "name": "Who", "type": "text", "values": name("Ana", "Luis", 2) },
        { "name": "Gauge", "type": "text", "values": name("G1", "G2", 1) },
    ])))?;
    page.wait_eq("19".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Quality Tools", "Gage study", "Expanded gage R&R"];
    let dialog = open_dialog(&mut page, &path, "Expanded gage R&R")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let measurement = page.find(Some(dialog), "combobox", Name::Is("Measurement data"))?;
    page.select(measurement, "0")?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let part = page.find(Some(dialog), "combobox", Name::Is("Parts"))?;
    page.select(part, "1")?;
    let operator = page.find(Some(dialog), "combobox", Name::Is("Operators (optional)"))?;
    page.select(operator, "2")?;
    let others = page.find(Some(dialog), "listbox", Name::Is("Other factors"))?;
    page.pick_options(others, &["C4-T Gauge"], true)?;
    let chosen = page.find(Some(dialog), "radio", Name::Is("Choose the terms one by one"))?;
    page.click(chosen)?;
    for term in ["Part * Who", "Part * Gauge", "Who * Gauge"] {
        let tick = page.find(Some(dialog), "checkbox", Name::Is(term))?;
        page.wait_eq(json!(true), |page| page.prop(tick, "checked"))?;
        page.click(tick)?;
    }
    // The parts stay among the terms.
    let parts = page.find(Some(dialog), "checkbox", Name::Is("Part"))?;
    page.click(parts)?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.click(parts)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Or the tolerance's width (upper minus lower)", "40")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.quality.gage.expanded");
    assert_eq!(call["input"]["terms"], json!([[0], [1], [2]]));
    assert_eq!(call["input"]["process"], json!([0]));
    assert_eq!(call["input"]["tolerance"], json!(40));
    // The parts lie 4 either side of the mean, SS 16·4² = 256; the gauges 1, SS 16; the operators 0; and
    // every reading 1 off its cell, SS 16 on 12 degrees of freedom, MS 1.33333. So F = 192.00 and 12.00;
    // the parts' variance is (256 − 1.33333)/8 = 31.8333, the gauges' (16 − 1.33333)/8 = 1.83333 and the
    // operators' (0 − 1.33333)/8 below 0, counted as 0. The gage's 3.16667 is 9.05% of the total 35, and
    // ndc = ⌊1.41·√31.8333/√3.16667⌋ = ⌊4.47⌋ = 4.
    let text = page.text(entry)?;
    for expected in ["Reading", "192.00", "12.00", "31.8333", "1.83333", "3.16667", "9.05", "90.95", "-0.166667", "Ana", "G2"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

/// Nothing in the open dialog reaches past its sides.
fn fits(page: &mut Page) -> Result<()> {
    let over = page.eval(
        "(() => { const body = document.querySelector('dialog[open] .dialog__body'); \
         return [body.scrollWidth - body.clientWidth, \
         [...body.querySelectorAll('button,select,input,fieldset')].filter((el) => el.getBoundingClientRect().right > 361).map((el) => el.outerHTML.slice(0, 100))]; })()",
    )?;
    assert_eq!(over, json!([0, []]));
    Ok(())
}

fn phone(site: &Site) -> Result<()> {
    let mut page = site.open(Setup { width: 360, height: 740, ..mx() }.worksheet(json!([
        { "name": "Tensile strength", "type": "numeric", "values": [10, 12, 14, 16, 20, 22, 24, 26] },
        { "name": "Supplier of the resin", "type": "text", "values": ["A", "A", "A", "A", "B", "B", "B", "B"] },
        { "name": "Lot within its supplier", "type": "numeric", "values": [1, 1, 2, 2, 1, 1, 2, 2] },
        { "name": "Operator of the press", "type": "numeric", "values": [1, 2, 1, 2, 1, 2, 1, 2] },
    ])))?;
    page.wait_eq("10".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "Mixed effects model"], "Mixed effects model")?;
    fits(&mut page)?;
    let random = page.find(Some(dialog), "listbox", Name::Is("Random factors"))?;
    page.pick_options(random, &["C2-T Supplier of the resin", "C3 Lot within its supplier", "C4 Operator of the press"], true)?;
    let factor = page.find(Some(dialog), "combobox", Name::Is("Factor 1"))?;
    page.select(factor, "2")?;
    let within = page.find(Some(dialog), "combobox", Name::Is("Factor 1 is nested in"))?;
    page.select(within, "1")?;
    let chosen = page.find(Some(dialog), "radio", Name::Is("Choose the terms one by one"))?;
    page.click(chosen)?;
    page.find(Some(dialog), "checkbox", Name::Is("Supplier of the resin * Operator of the press"))?;
    fits(&mut page)?;
    press_button(&mut page, Some(dialog), "Cancel")?;

    let path = ["Stat", "Quality Tools", "Gage study", "Expanded gage R&R"];
    let dialog = open_dialog(&mut page, &path, "Expanded gage R&R")?;
    fits(&mut page)?;
    let part = page.find(Some(dialog), "combobox", Name::Is("Parts"))?;
    page.select(part, "1")?;
    let others = page.find(Some(dialog), "listbox", Name::Is("Other factors"))?;
    page.pick_options(others, &["C3 Lot within its supplier", "C4 Operator of the press"], true)?;
    let chosen = page.find(Some(dialog), "radio", Name::Is("Choose the terms one by one"))?;
    page.click(chosen)?;
    page.find(Some(dialog), "checkbox", Name::Is("Lot within its supplier * Operator of the press"))?;
    fits(&mut page)?;
    page.no_errors()
}
