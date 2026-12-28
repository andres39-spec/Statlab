//! MANOVA and the multivariate methods of P11 in the app, run in the engine's worker.

use serde_json::json;

use super::{Name, Setup, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("multi_ MANOVA: three small groups give Wilks' lambda 0.0385 and F 8.20", manova_runs),
    ("multi_ factor analysis: a typed correlation matrix of five attributes gives two factors with 93.2% of the variance", factor_runs),
    ("multi_ discriminant analysis: the resin lots sort 18 of 20, 17 left out one at a time, and a new lot at 0.54", discriminant_runs),
    (
        "multi_ correspondence analysis: the casting defects' table, then two questions, each from its own choice of data",
        correspondence_runs,
    ),
    ("multi_ at 360 pixels, no part of the four dialogs sticks out sideways", dialogs_fit_a_phone),
];

/// Johnson and Wichern's Example 6.9, whose Λ is 239/6215 and F 8.199 on 4 and 8 degrees of freedom.
fn manova_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Strength", "type": "numeric", "values": [9, 6, 9, 0, 2, 3, 1, 2] },
        { "name": "Finish", "type": "numeric", "values": [3, 2, 7, 4, 0, 8, 9, 7] },
        { "name": "Line", "type": "text", "values": ["A", "A", "A", "B", "B", "C", "C", "C"] },
    ])))?;
    page.wait_eq("9".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "MANOVA"], "MANOVA")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let responses = page.find(Some(dialog), "listbox", Name::Is("Responses"))?;
    page.pick_options(responses, &["C1 Strength"], true)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose 2 to 20 responses.")))?;
    page.pick_options(responses, &["C1 Strength", "C2 Finish"], true)?;
    page.wait_for("the factor's message", |page| Ok(page.text(dialog)?.contains("Choose at least one factor.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let factors = page.find(Some(dialog), "listbox", Name::Is("Factors"))?;
    page.pick_options(factors, &["C3-T Line"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.anova.manova");
    assert_eq!(call["input"]["terms"], json!([[0]]));
    page.shot(call["command"].as_str().unwrap_or_default())?;
    let text = page.text(entry)?;
    for expected in ["Wilks", "0.038455", "8.20", "In plain words", "Pillai"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

/// Johnson and Wichern's Example 9.3: the correlations of five ratings of a product, half of them
/// typed, whose first two eigenvalues are 2.85 and 1.81, 93.2% of the variance.
fn factor_runs(site: &Site) -> Result<()> {
    let columns = json!([
        { "name": "Taste", "type": "numeric", "values": [1, 0.02, 0.96, 0.42, 0.01] },
        { "name": "Price", "type": "numeric", "values": [null, 1, 0.13, 0.71, 0.85] },
        { "name": "Flavor", "type": "numeric", "values": [null, null, 1, 0.5, 0.11] },
        { "name": "Snack", "type": "numeric", "values": [null, null, null, 1, 0.79] },
        { "name": "Energy", "type": "numeric", "values": [null, null, null, null, 1] },
    ]);
    let mut page = site.open(mx().worksheet(columns))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Multivariate", "Factor analysis"], "Factor analysis")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Columns"))?;
    page.pick_options(list, &["C1 Taste", "C2 Price"], true)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose 3 to 50 columns.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.pick_options(list, &["C1 Taste", "C2 Price", "C3 Flavor", "C4 Snack", "C5 Energy"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let typed = page.find(Some(dialog), "radio", Name::Has("matrix"))?;
    page.click(typed)?;
    // Three factors are more than maximum likelihood can tell apart in five columns.
    let likelihood = page.find(Some(dialog), "radio", Name::Has("Maximum likelihood"))?;
    page.click(likelihood)?;
    type_into(&mut page, dialog, "Number of factors (optional)", "3")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    let principal = page.find(Some(dialog), "radio", Name::Has("Principal components"))?;
    page.click(principal)?;
    type_into(&mut page, dialog, "Number of factors (optional)", "2")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.multivariate.factor");
    assert_eq!(call["input"]["given"][1], json!([0.02, 1, null, null, null]));
    assert_eq!(call["input"]["rotation"], "varimax");
    page.shot(call["command"].as_str().unwrap_or_default())?;
    let text = page.text(entry)?;
    for expected in ["2.853", "1.806", "93.2", "0.979", "Taste", "In plain words"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

/// The Learn article's resin lots, and a new one with its outcome left empty.
fn discriminant_runs(site: &Site) -> Result<()> {
    let outcome: Vec<_> = (0..21)
        .map(|k| {
            if k < 10 {
                json!("Good")
            } else if k < 20 {
                json!("Short")
            } else {
                json!(null)
            }
        })
        .collect();
    let flow =
        [13.1, 11.6, 12.8, 12.9, 12.7, 12.9, 12.4, 12.9, 12.3, 12.3, 11.3, 12.2, 10.2, 11.2, 11.7, 10.7, 12.9, 12.0, 10.3, 11.6, 12.0];
    let moisture = [650, 650, 740, 520, 650, 600, 490, 530, 610, 480, 820, 1010, 410, 790, 850, 1140, 760, 920, 740, 850, 700];
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Outcome", "type": "text", "values": outcome },
        { "name": "Melt flow", "type": "numeric", "values": flow },
        { "name": "Moisture", "type": "numeric", "values": moisture },
    ])))?;
    page.wait_eq("Good".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Multivariate", "Discriminant analysis"], "Discriminant analysis")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let predictors = page.find(Some(dialog), "listbox", Name::Is("Predictors"))?;
    page.pick_options(predictors, &["C2 Melt flow", "C3 Moisture"], true)?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let groups = page.find(Some(dialog), "combobox", Name::Is("Known groups"))?;
    page.select(groups, "0")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // Given probabilities ask for one a group.
    let given = page.find(Some(dialog), "radio", Name::Is("As given"))?;
    page.click(given)?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Prior probabilities, one for each group", "0.9")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    let alike = page.find(Some(dialog), "radio", Name::Is("All alike"))?;
    page.click(alike)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.multivariate.discriminant");
    assert_eq!(call["input"]["levels"], json!(["Good", "Short"]));
    assert_eq!(call["input"]["codes"][20], json!(null));
    page.shot(call["command"].as_str().unwrap_or_default())?;
    let text = page.text(entry)?;
    for expected in ["18 of 20", "17 of 20", "-172.2", "27.68", "0.54", "In plain words"] {
        assert!(text.contains(expected) || text.contains(&expected.replace('-', "−")), "{expected} in {text}");
    }
    page.no_errors()
}

/// The Learn article's casting defects, typed as a table, then the same dialog on two questions.
fn correspondence_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Defect", "type": "text", "values": ["Scratch", "Dent", "Porosity", "Crack", "Burr"] },
        { "name": "Cell A", "type": "numeric", "values": [42, 18, 25, 8, 14] },
        { "name": "Cell B", "type": "numeric", "values": [38, 22, 12, 9, 16] },
        { "name": "Cell C", "type": "numeric", "values": [15, 30, 10, 24, 12] },
        { "name": "Cell D", "type": "numeric", "values": [20, 12, 41, 6, 15] },
        { "name": "Shift", "type": "text", "values": ["Day", "Night", "Day", "Night", "Day"] },
        { "name": "Repaired", "type": "text", "values": ["Yes", "No", "No", "No", "Yes"] },
    ])))?;
    page.wait_eq("Scratch".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Multivariate", "Correspondence analysis"], "Correspondence analysis")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let table = page.find(Some(dialog), "radio", Name::Has("A table typed"))?;
    page.click(table)?;
    let names = page.find(Some(dialog), "combobox", Name::Is("Names of the rows (optional)"))?;
    page.select(names, "0")?;
    let counts = page.find(Some(dialog), "listbox", Name::Is("Columns of counts"))?;
    page.pick_options(counts, &["C2 Cell A", "C3 Cell B", "C4 Cell C", "C5 Cell D"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // A supplementary row that is not in the table is named, and one that is, taken.
    type_into(&mut page, dialog, "Supplementary rows (optional)", "Bubble")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("The table has nothing called Bubble.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    type_into(&mut page, dialog, "Supplementary rows (optional)", "")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.multivariate.correspondence");
    assert_eq!(call["input"]["counts"][2], json!([25, 12, 10, 41]));
    // χ² = 73.46 on 12 degrees of freedom, an inertia of 0.1888, 68.0% and 30.9% of it on two axes.
    page.shot(call["command"].as_str().unwrap_or_default())?;
    let text = page.text(entry)?;
    for expected in ["73.4", "0.188", "68.0", "30.9", "Porosity", "In plain words"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    // Several questions at once.
    let dialog = open_dialog(&mut page, &["Stat", "Multivariate", "Correspondence analysis"], "Correspondence analysis")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let multiple = page.find(Some(dialog), "radio", Name::Has("Several columns"))?;
    page.click(multiple)?;
    let variables = page.find(Some(dialog), "listbox", Name::Is("Variables"))?;
    page.pick_options(variables, &["C6-T Shift"], true)?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.pick_options(variables, &["C6-T Shift", "C7-T Repaired"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    page.wait_for("the second analysis", |page| Ok(last_call(page)?["input"]["analysis"] == "multiple"))?;
    page.no_errors()
}

/// Each dialog on a phone 360 pixels wide, with nothing past the window's edge.
fn dialogs_fit_a_phone(site: &Site) -> Result<()> {
    let columns = json!([
        { "name": "Line", "type": "text", "values": ["A", "A", "A", "B", "B", "C", "C", "C"] },
        { "name": "Strength", "type": "numeric", "values": [9, 6, 9, 0, 2, 3, 1, 2] },
        { "name": "Finish", "type": "numeric", "values": [3, 2, 7, 4, 0, 8, 9, 7] },
        { "name": "Weight", "type": "numeric", "values": [5, 1, 4, 4, 6, 2, 3, 8] },
    ]);
    let mut page = site.open(Setup { width: 360, height: 740, ..mx().worksheet(columns) })?;
    page.wait_eq("A".to_owned(), |page| cell(page, 0, 0))?;
    for path in [
        ["Stat", "ANOVA", "MANOVA"],
        ["Stat", "Multivariate", "Factor analysis"],
        ["Stat", "Multivariate", "Discriminant analysis"],
        ["Stat", "Multivariate", "Correspondence analysis"],
    ] {
        let dialog = open_dialog(&mut page, &path, path[2])?;
        page.shot(&format!("multi-phone-{}", path[2]))?;
        let past = page.call(
            dialog,
            "function(){return [...this.querySelectorAll('*')].filter((e)=>e.getBoundingClientRect().right>innerWidth+1).map((e)=>e.className||e.tagName)}",
            &[],
        )?;
        assert_eq!(past, json!([]), "{}", path[2]);
        page.press("Escape")?;
        page.wait_for("the dialog to close", |page| Ok(page.query(None, "dialog", Name::Any)?.is_none()))?;
    }
    page.no_errors()
}
