//! Stat › Regression › Fitted line plot (P6a) and Fit regression model (P6b) in the app, run in the
//! engine's worker, with the numbers worked out by hand.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("regression: a fitted line with a prediction, refusing the same column twice", fitted_line_runs),
    ("regression: a model with a continuous and a categorical predictor, refusing none", fit_regression_runs),
];

fn fitted_line_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Speed", "type": "numeric", "values": [1, 2, 3, 4, 5] },
        { "name": "Wear", "type": "numeric", "values": [2, 4, 5, 4, 5] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Regression", "Fitted line plot"], "Fitted line plot")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response (Y)"))?;
    let predictor = page.find(Some(dialog), "combobox", Name::Is("Predictor (X)"))?;
    page.select(response, "0")?;
    page.select(predictor, "0")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose a predictor other than the response.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.select(response, "1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let predict = type_into(&mut page, dialog, "Predict at these values of X", "six")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(predict, "6")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.regression.fitted-line");
    assert_eq!(
        call["input"],
        json!({ "x": [1, 2, 3, 4, 5], "y": [2, 4, 5, 4, 5], "rows": [1, 2, 3, 4, 5], "degree": 1, "confidence": 0.95, "predict": [6] })
    );
    // x̄ = 3 and ȳ = 4, Sxy = 6 and Sxx = 10: the slope is 0.6 and the constant 4 − 1.8 = 2.2. SST = 6
    // and SSR = 0.6²·10 = 3.6, so R² = 60.00% and F = 3.6/(2.4/3) = 4.50; at x = 6 the fit is 5.8.
    let text = page.text(entry)?;
    for expected in ["Wear", "Speed", "2.2", "0.6", "60.00", "4.50", "5.8"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn fit_regression_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Yield", "type": "numeric", "values": [3, 5, 4, 7, 8, 9, 10, 12] },
        { "name": "Dose", "type": "numeric", "values": [1, 2, 3, 4, 5, 6, 7, 8] },
        { "name": "Line", "type": "text", "values": ["a", "b", "a", "b", "a", "b", "a", "b"] },
    ])))?;
    page.wait_eq("3".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Regression", "Fit regression model"], "Fit regression model")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // The first numeric column is the response; with no predictor yet, the dialog asks for one.
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least one continuous or categorical predictor.")))?;
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C2 Dose"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let categorical = page.find(Some(dialog), "listbox", Name::Is("Categorical predictors"))?;
    page.pick_options(categorical, &["C3-T Line"], true)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.regression.fit");
    assert_eq!(call["input"]["continuous"], json!([[1, 2, 3, 4, 5, 6, 7, 8]]));
    assert_eq!(call["input"]["categorical"], json!([{ "levels": ["a", "b"], "codes": [0, 1, 0, 1, 0, 1, 0, 1] }]));
    assert_eq!(call["input"]["terms"], json!([[0], [1]]));
    // Line b's rows sit at the even doses, so the normal equations of (1, Dose, b) give the
    // constant 1.45, the slope 1.2 and b's step 0.8; SSE = 1.9 of SST = 67.5, so R² = 97.19%.
    let text = page.text(entry)?;
    for expected in ["Yield", "Dose", "Line", "1.45", "1.2", "0.8", "97.19"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
