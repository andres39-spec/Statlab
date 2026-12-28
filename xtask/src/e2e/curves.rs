//! Stat › Regression › Nonlinear, Orthogonal and Partial least squares regression (P11) in the app,
//! run in the engine's worker, with the numbers of their Learn articles' worked examples.

use serde_json::json;

use super::{Name, Setup, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("curves: the Learn article's cure curve from the list, predicted at 30 hours", cure_curve_runs),
    ("curves: a formula of one's own with a limit and a locked number, refusing one that does not read", own_formula_runs),
    ("curves: the Learn article's two coating gauges compared, one column at a time and by repeats", gauges_compared),
    ("curves: the Learn article's melt flow predicted from eight signals that move together", melt_flow_predicted),
    ("curves: the three dialogs fit a phone 360 pixels wide, in Spanish", phone),
];

/// The adhesive's lap-shear strength (MPa) every 2 hours of cure, from the Learn article.
fn cure() -> serde_json::Value {
    json!([
        { "name": "Cure time", "type": "numeric", "values": [2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24] },
        { "name": "Strength", "type": "numeric", "values": [4.4, 8.2, 9.2, 12.7, 13.4, 14.3, 15.1, 15.7, 16.6, 17.5, 17.7, 18] },
    ])
}

fn cure_curve_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(cure()))?;
    page.wait_eq("2".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Regression", "Nonlinear regression"], "Nonlinear regression")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response (Y)"))?;
    page.select(response, "1")?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least one predictor.")))?;
    let predictors = page.find(Some(dialog), "listbox", Name::Is("Predictors (X)"))?;
    page.pick_options(predictors, &["C1 Cure time"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // The list's first curve is the rise to a level, its formula shown under it.
    page.wait_for("the formula", |page| Ok(page.text(dialog)?.contains("Y = θ1*(1 - exp(-θ2*x))")))?;
    type_into(&mut page, dialog, "Predict at these values of X", "30")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.regression.nonlinear");
    assert_eq!(call["input"]["algorithm"], "gauss-newton");
    assert_eq!(call["input"]["best"], json!(true));
    assert_eq!(call["input"]["predict"], json!([[30]]));
    // At 30 hours the curve gives 18.5794·(1 − e^(−0.128561·30)) = 18.187, past the data.
    let text = page.text(entry)?;
    for expected in ["18.5794", "0.128561", "17.6913", "19.6317", "0.111144", "0.14788", "-0.8924", "0.504716", "18.1867", "In plain words"]
    {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn own_formula_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(cure()))?;
    page.wait_eq("2".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Regression", "Nonlinear regression"], "Nonlinear regression")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response (Y)"))?;
    page.select(response, "1")?;
    let predictors = page.find(Some(dialog), "listbox", Name::Is("Predictors (X)"))?;
    page.pick_options(predictors, &["C1 Cure time"], true)?;
    let curve = page.find(Some(dialog), "combobox", Name::Is("Curve"))?;
    page.select(curve, "own")?;
    // A formula still open says so and holds OK back.
    let formula = type_into(&mut page, dialog, "What the response equals", "full*(1 - exp(-rate*x)")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("A parenthesis of the curve's formula is never closed.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(formula, "full*(1 - exp(-rate*x))")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // Each number of the formula has its start, limits and lock; a locked one needs its value.
    let more = page.css_one(Some(dialog), "summary")?.ok_or("no starting values")?;
    page.click(more)?;
    let lock = page.find(Some(dialog), "checkbox", Name::Is("Lock full at its start"))?;
    page.click(lock)?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Check full:")))?;
    type_into(&mut page, dialog, "Start of full", "20")?;
    type_into(&mut page, dialog, "Least rate", "0")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["input"]["formula"], "full*(1 - exp(-rate*x))");
    let parameters = call["input"]["parameters"].as_array().unwrap();
    assert_eq!((&parameters[0]["name"], &parameters[0]["start"], &parameters[0]["locked"]), (&json!("full"), &json!(20), &json!(true)));
    assert_eq!((&parameters[1]["name"], &parameters[1]["lower"], &parameters[1]["locked"]), (&json!("rate"), &json!(0), &json!(false)));
    // With the level held at 20, Σ xᵢ e^(−bxᵢ)(yᵢ − 20(1 − e^(−bxᵢ))) = 0 at b = 0.107581.
    let text = page.text(entry)?;
    for expected in ["locked", "rate", "0.107581"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

/// The article's 20 panels: the microscope's and the handheld gauge's readings (µm).
fn gauges_compared(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Microscope", "type": "numeric", "values": [67.6, 69, 50.9, 36.6, 23.6, 43.8, 42.9, 22.5, 21.9, 79.8, 57.9, 34.1, 46.1, 78.1, 72.8, 70.3, 42.5, 48.2, 60.8, 22.5] },
        { "name": "Handheld", "type": "numeric", "values": [73.1, 72.3, 48.5, 38.5, 21.2, 44.2, 45.8, 18.9, 22.6, 82.4, 63, 32.4, 48.9, 79.2, 75.9, 71.5, 47.6, 52.2, 67.5, 25.1] },
    ])))?;
    page.wait_eq("67.6".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Regression", "Orthogonal regression"], "Orthogonal regression")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let judged = page.find(Some(dialog), "listbox", Name::Is("Readings of the instrument to judge (Y)"))?;
    page.pick_options(judged, &["C2 Handheld"], true)?;
    // The column given to one side leaves the other.
    assert_eq!(page.prop(ok, "disabled")?, true);
    let other = page.find(Some(dialog), "listbox", Name::Is("Readings of the one to compare it with (X)"))?;
    page.pick_options(other, &["C1 Microscope"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // One reading of each cannot give the ratio.
    let repeats = page.find(Some(dialog), "radio", Name::Is("Estimate it from the repeated readings"))?;
    page.click(repeats)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least two columns of readings for each instrument.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let given = page.find(Some(dialog), "radio", Name::Is("I know the error variance ratio"))?;
    page.click(given)?;
    let ratio = type_into(&mut page, dialog, "Error variance ratio (Y over X)", "0")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Type a number above 0.")))?;
    page.fill(ratio, "4")?;
    type_into(&mut page, dialog, "Read the line at these values of X (optional)", "30 50 70")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.regression.orthogonal");
    assert_eq!((&call["input"]["ratio"], &call["input"]["at"]), (&json!(4), &json!([30, 50, 70])));
    let text = page.text(entry)?;
    for expected in
        ["1.07194", "-1.62272", "1.00739", "1.13649", "1.713", "0.0312", "1.06842", "0.535392", "1.97413", "3.41288", "In plain words"]
    {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

/// The article's 20 extruder batches, with its new batch and one far hotter than any.
fn melt_flow_predicted(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Zone 1", "type": "numeric", "values": [194, 194, 193.3, 197.5, 190.7, 200.8, 185.4, 191.6, 197.4, 193.2, 197.4, 197.4, 197.3, 194.5, 194.1, 204.1, 194.1, 192.9, 190.1, 196.2, 196, 210] },
        { "name": "Zone 2", "type": "numeric", "values": [203.1, 204.1, 205.4, 208.3, 202.2, 211.2, 196.3, 201.1, 209.1, 202.5, 208.3, 207.6, 207.7, 204.9, 203.6, 214.5, 203.3, 203.4, 200.2, 206.2, 206, 221] },
        { "name": "Zone 3", "type": "numeric", "values": [215, 215, 215.6, 218.2, 212.2, 221.4, 207, 211.6, 218.8, 213.7, 218.7, 218.1, 218.1, 215.7, 214.3, 224.7, 214.9, 214.1, 211, 216.5, 216.5, 231] },
        { "name": "Zone 4", "type": "numeric", "values": [218.8, 218.4, 219.3, 223.3, 215.9, 226.3, 211.8, 215.3, 223.6, 217.4, 221.9, 222, 221.8, 219.2, 218.1, 228.5, 218.9, 218.8, 215.1, 220.5, 220.5, 235.5] },
        { "name": "Die", "type": "numeric", "values": [221.6, 224.6, 222.2, 227, 220.1, 230.8, 214.2, 220.6, 226.1, 221, 225.4, 224.9, 225.6, 223.8, 221.8, 231.9, 222.1, 222, 218.9, 225.2, 224.5, 239] },
        { "name": "Screw", "type": "numeric", "values": [81, 83, 67, 80, 78, 84, 71, 72, 67, 68, 83, 70, 82, 77, 82, 71, 81, 82, 75, 68, 75, 70] },
        { "name": "Motor", "type": "numeric", "values": [47.4, 45, 38.5, 45.5, 44.7, 46.5, 41.4, 41.7, 38.9, 38.4, 46.3, 40.5, 44.7, 44.8, 47.2, 39.3, 47.1, 48.5, 44.8, 39.7, 43, 38] },
        { "name": "Melt pressure", "type": "numeric", "values": [16, 15.6, 13.5, 14.9, 15.5, 15.7, 14.5, 14.8, 13.9, 13.7, 15.8, 14.2, 15.5, 15.2, 15.7, 14, 15.9, 15.9, 15.1, 13.9, 15, 13] },
        { "name": "MFI", "type": "numeric", "values": [10.67, 10.56, 11.84, 11.41, 9.66, 12.49, 9.67, 10.15, 13.04, 11.4, 11.13, 12.23, 11.81, 11.22, 10.75, 13.97, 10.3, 10.07, 10.01, 12.28, null, null] },
    ])))?;
    page.wait_eq("194".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Regression", "Partial least squares"], "Partial least squares")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let responses = page.find(Some(dialog), "listbox", Name::Is("Responses (Y)"))?;
    page.pick_options(responses, &["C9 MFI"], true)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least one continuous or categorical predictor.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    let signals = ["C1 Zone 1", "C2 Zone 2", "C3 Zone 3", "C4 Zone 4", "C5 Die", "C6 Screw", "C7 Motor", "C8 Melt pressure"];
    page.pick_options(continuous, &signals, true)?;
    // Left out by the groups of a column: which one must be said.
    let groups = page.find(Some(dialog), "radio", Name::Is("The groups of a column (a batch, a day)"))?;
    page.click(groups)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose the column that says which rows are left out together.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let one = page.find(Some(dialog), "radio", Name::Is("One row at a time"))?;
    page.click(one)?;
    let most = type_into(&mut page, dialog, "Most components to try (optional)", "51")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Give a whole number from 1 to 50, or leave it blank.")))?;
    page.fill(most, "")?;
    let predict = page.find(Some(dialog), "checkbox", Name::Is("Predict the rows that have every predictor but no response"))?;
    page.click(predict)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.regression.pls");
    assert_eq!(call["input"]["y"][0].as_array().map(Vec::len), Some(20));
    let text = page.text(entry)?;
    for expected in
        ["95.23", "93.41", "0.270219", "169.61", "0.0498858", "-0.226072", "-34.2303", "11.5115", "10.9264", "12.0965", "In plain words"]
    {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn phone(site: &Site) -> Result<()> {
    let setup = Setup { width: 360, height: 740, ..Setup::default().locale("es-MX").store("statlab.lang", "es") };
    let mut page = site.open(setup.worksheet(cure()))?;
    let grid = page.find(None, "grid", Name::Is("Hoja de trabajo"))?;
    page.wait_for("the worksheet", |page| Ok(page.text(grid)?.contains("4,4") || page.text(grid)?.contains("4.4")))?;
    for title in ["Regresión no lineal", "Regresión ortogonal", "Mínimos cuadrados parciales"] {
        let dialog = open_dialog(&mut page, &["Estadísticas", "Regresión", title], title)?;
        if title == "Regresión no lineal" {
            // The table of parameters, at its widest with a formula of one's own.
            let response = page.find(Some(dialog), "combobox", Name::Is("Respuesta (Y)"))?;
            page.select(response, "1")?;
            let predictors = page.find(Some(dialog), "listbox", Name::Is("Predictores (X)"))?;
            page.pick_options(predictors, &["C1 Cure time"], true)?;
            let curve = page.find(Some(dialog), "combobox", Name::Is("Curva"))?;
            page.select(curve, "own")?;
            type_into(&mut page, dialog, "A qué es igual la respuesta", "arranque + total*(1 - exp(-tasa*'Cure time'))")?;
            page.eval("document.querySelector('dialog[open] details').open = true")?;
            page.find(Some(dialog), "checkbox", Name::Is("Dejar arranque fijo en su inicio"))?;
        }
        let wide = page.eval(
            "(() => { const dialog = document.querySelector('dialog[open]'); const box = dialog.getBoundingClientRect();
             const out = [...dialog.querySelectorAll('button, select, input, textarea, p, li, label, legend')]
               .filter((el) => el.getBoundingClientRect().right > box.right + 0.5);
             return [document.documentElement.scrollWidth <= 360, dialog.scrollWidth - dialog.clientWidth, out.map((el) => el.outerHTML.slice(0, 80))]; })()",
        )?;
        assert_eq!(wide, json!([true, 0, []]), "{title}");
        press_button(&mut page, Some(dialog), "Cancelar")?;
    }
    page.no_errors()
}
