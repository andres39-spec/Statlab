//! Stat › Regression › Fitted line plot (P6a), Fit regression model (P6b, its stepwise selection P6c), Best subsets (P6d) and
//! Binary logistic and Poisson regression (P6e), Stat › ANOVA › General linear model (P6g), Stat › Regression › Response optimizer (P6h) and Stat › DOE › Factorial design › Analyze factorial design (P7b) and Response surface design › Analyze response surface design (P7e) and Mixture design › Analyze mixture design (P7g) and Taguchi design › Analyze Taguchi design (P7h) in the app, run in the engine's worker, with the numbers worked out by hand.

use serde_json::json;

use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("regression: a fitted line with a prediction, refusing the same column twice", fitted_line_runs),
    ("regression: a model with a continuous and a categorical predictor and a row to predict, refusing none", fit_regression_runs),
    ("regression: stepwise selection of Hald's cement, refusing an alpha to enter above the alpha to remove", stepwise_runs),
    ("regression: best subsets of Hald's cement, refusing 11 models of each size", best_subsets_runs),
    ("regression: binary logistic regression of text outcomes one a row, with the event typed", binary_logistic_runs),
    ("regression: Poisson regression of counts over an exposure with a row to predict, refusing a predictor-less model", poisson_runs),
    ("regression: a general linear model of two crossed factors with Tukey's comparisons, refusing no factor", general_linear_model_runs),
    ("regression: the response optimizer maximizing a curve, refusing a goal without limits", response_optimizer_runs),
    ("regression: a replicated 2x2 factorial with a text factor, refusing a factor of four levels", factorial_runs),
    ("regression: a factorial with two botched runs and their planned levels, refusing levels the wrong way round", botched_factorial_runs),
    ("regression: a factorial with a pass or fail response, events out of trials", binary_factorial_runs),
    ("regression: a central composite design's surface and its maximum, refusing a factor of one value", response_surface_runs),
    ("regression: Cornell's yarn blends by Scheffé's quadratic, refusing the special cubic of two components", mixture_runs),
    ("regression: the Learn article's crimps by a Taguchi L9, refusing a nominal ratio of one response", taguchi_runs),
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
        { "name": "Yield", "type": "numeric", "values": [3, 5, 4, 7, 8, 9, 10, 12, null] },
        { "name": "Dose", "type": "numeric", "values": [1, 2, 3, 4, 5, 6, 7, 8, 9] },
        { "name": "Line", "type": "text", "values": ["a", "b", "a", "b", "a", "b", "a", "b", "a"] },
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
    // Row 9 has a dose and a line but no yield: it is predicted, not fitted.
    let predict = page.find(Some(dialog), "checkbox", Name::Starts("Predict the rows"))?;
    page.click(predict)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.regression.fit");
    assert_eq!(call["input"]["continuous"], json!([[1, 2, 3, 4, 5, 6, 7, 8]]));
    assert_eq!(call["input"]["categorical"], json!([{ "levels": ["a", "b"], "codes": [0, 1, 0, 1, 0, 1, 0, 1] }]));
    assert_eq!(call["input"]["terms"], json!([[0], [1]]));
    assert_eq!(call["input"]["predict"], json!({ "continuous": [[9]], "categorical": [[0]], "rows": [9] }));
    assert_eq!(call["input"]["level"], json!(0.95));
    // Line b's rows sit at the even doses, so the normal equations of (1, Dose, b) give the
    // constant 1.45, the slope 1.2 and b's step 0.8; SSE = 1.9 of SST = 67.5, so R² = 97.19%.
    // Row 9, line a at a dose of 9, is predicted at 1.45 + 9·1.2 = 12.25, past every dose fitted.
    let text = page.text(entry)?;
    for expected in ["Yield", "Dose", "Line", "1.45", "1.2", "0.8", "97.19", "Predictions, with 95% intervals", "12.25"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn stepwise_runs(site: &Site) -> Result<()> {
    // Hald's cement (Draper and Smith, Applied Regression Analysis, section 15.2).
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Heat", "type": "numeric", "values": [78.5, 74.3, 104.3, 87.6, 95.9, 109.2, 102.7, 72.5, 93.1, 115.9, 83.8, 113.3, 109.4] },
        { "name": "X1", "type": "numeric", "values": [7, 1, 11, 11, 7, 11, 3, 1, 2, 21, 1, 11, 10] },
        { "name": "X2", "type": "numeric", "values": [26, 29, 56, 31, 52, 55, 71, 31, 54, 47, 40, 66, 68] },
        { "name": "X3", "type": "numeric", "values": [6, 15, 8, 8, 6, 9, 17, 22, 18, 4, 23, 9, 8] },
        { "name": "X4", "type": "numeric", "values": [60, 52, 20, 47, 33, 22, 6, 44, 22, 26, 34, 12, 12] },
    ])))?;
    page.wait_eq("78.5".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Regression", "Fit regression model"], "Fit regression model")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C2 X1", "C3 X2", "C4 X3", "C5 X4"], true)?;
    let selection = page.find(Some(dialog), "combobox", Name::Is("Choose the terms"))?;
    page.select(selection, "stepwise")?;
    // Stepwise fills in its alphas, 0.15 to enter and to remove; one to enter above the one to
    // remove is refused.
    let enter = page.find(Some(dialog), "textbox", Name::Is("Alpha to enter"))?;
    let remove = page.find(Some(dialog), "textbox", Name::Is("Alpha to remove"))?;
    assert_eq!(page.prop(enter, "value")?, json!("0.15"));
    assert_eq!(page.prop(remove, "value")?, json!("0.15"));
    page.fill(enter, "0.2")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("The alpha to enter must be at most the alpha to remove.")))?;
    page.fill(enter, "0.15")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.regression.fit");
    assert_eq!(call["input"]["selection"], json!({ "method": "stepwise", "alphaEnter": 0.15, "alphaRemove": 0.15, "hierarchical": true }));
    // As the textbooks give it: X4, X1 and X2 enter, then X4 leaves (p = 0.205), which leaves
    // Heat = 52.5773 + 1.46831 X1 + 0.662250 X2.
    let text = page.text(entry)?;
    for expected in ["Stepwise", "52.5773", "1.46831", "0.66225", "0.205"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn best_subsets_runs(site: &Site) -> Result<()> {
    // Hald's cement, as Montgomery, Peck and Vining's Table 10.1 lists every subset.
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Heat", "type": "numeric", "values": [78.5, 74.3, 104.3, 87.6, 95.9, 109.2, 102.7, 72.5, 93.1, 115.9, 83.8, 113.3, 109.4] },
        { "name": "X1", "type": "numeric", "values": [7, 1, 11, 11, 7, 11, 3, 1, 2, 21, 1, 11, 10] },
        { "name": "X2", "type": "numeric", "values": [26, 29, 56, 31, 52, 55, 71, 31, 54, 47, 40, 66, 68] },
        { "name": "X3", "type": "numeric", "values": [6, 15, 8, 8, 6, 9, 17, 22, 18, 4, 23, 9, 8] },
        { "name": "X4", "type": "numeric", "values": [60, 52, 20, 47, 33, 22, 6, 44, 22, 26, 34, 12, 12] },
    ])))?;
    page.wait_eq("78.5".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Regression", "Best subsets"], "Best subsets")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let free = page.find(Some(dialog), "listbox", Name::Is("Free predictors"))?;
    page.pick_options(free, &["C2 X1", "C3 X2", "C4 X3", "C5 X4"], true)?;
    let best = page.find(Some(dialog), "textbox", Name::Is("Models of each size"))?;
    assert_eq!(page.prop(best, "value")?, json!("2"));
    page.fill(best, "11")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Enter a whole number from 1 to 10.")))?;
    page.fill(best, "2")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.regression.best-subsets");
    assert_eq!(call["input"]["best"], json!(2));
    assert_eq!(call["input"]["free"].as_array().map(Vec::len), Some(4));
    // X1 and X2: R-sq 97.87% and Cp 2.68; X4 alone 67.45%; all four 98.24%.
    let text = page.text(entry)?;
    for expected in ["Best subsets regression of Heat", "97.87", "2.68", "67.45", "98.24"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn binary_logistic_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Result", "type": "text", "values": ["bad", "ok", "ok", "ok", "bad", "ok", "ok", "ok", "bad", "bad", "ok", "bad", "bad", "bad", "ok", "bad"] },
        { "name": "Line", "type": "text", "values": ["a", "a", "a", "a", "a", "a", "a", "a", "b", "b", "b", "b", "b", "b", "b", "b"] },
    ])))?;
    page.wait_eq("bad".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Regression", "Binary logistic regression"], "Binary logistic regression")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response (Y)"))?;
    page.select(response, "0")?;
    // With no predictor the dialog waits for one.
    assert_eq!(page.prop(ok, "disabled")?, true);
    let categorical = page.find(Some(dialog), "listbox", Name::Is("Categorical predictors"))?;
    page.pick_options(categorical, &["C2-T Line"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // Blank, the event is the second value in order (ok); "bad" is typed instead.
    let event = type_into(&mut page, dialog, "Event", "bad")?;
    assert_eq!(page.prop(event, "value")?, json!("bad"));
    let gompit = page.find(Some(dialog), "radio", Name::Is("Gompit"))?;
    page.click(gompit)?;
    let logit = page.find(Some(dialog), "radio", Name::Is("Logit (odds ratios)"))?;
    page.click(logit)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.regression.binary-logistic");
    assert_eq!(call["input"]["y"], json!([1, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 1, 1, 1, 0, 1]));
    assert_eq!(call["input"]["link"], "logit");
    // One predictor of two levels is saturated: line a has 2 bad of 8, so the constant is ln(2/6) = −1.09861,
    // and line b 6 of 8, so its step is ln 3 − ln(1/3) = 2 ln 3 = 2.19722, an odds ratio of 9.
    let text = page.text(entry)?;
    for expected in ["Result", "Line", "-1.09861", "2.19722", "9"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn poisson_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Defects", "type": "numeric", "values": [2, 4, 9, 3, null] },
        { "name": "Hours", "type": "numeric", "values": [2, 2, 3, 1, 5] },
        { "name": "Shift", "type": "text", "values": ["day", "day", "night", "night", "night"] },
    ])))?;
    page.wait_eq("2".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Regression", "Poisson regression"], "Poisson regression")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response (Y)"))?;
    page.select(response, "0")?;
    // Hours is the exposure, not a predictor; with no predictor the dialog asks for one.
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C2 Hours"], false)?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least one continuous or categorical predictor.")))?;
    let exposure = page.find(Some(dialog), "combobox", Name::Is("Exposure"))?;
    page.select(exposure, "1")?;
    let categorical = page.find(Some(dialog), "listbox", Name::Is("Categorical predictors"))?;
    page.pick_options(categorical, &["C3-T Shift"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let predict = page.find(Some(dialog), "checkbox", Name::Starts("Predict the rows"))?;
    page.click(predict)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.regression.poisson");
    assert_eq!(call["input"]["y"], json!([2, 4, 9, 3]));
    assert_eq!(call["input"]["exposure"], json!([2, 2, 3, 1]));
    assert_eq!(call["input"]["predict"], json!({ "continuous": [], "categorical": [[1]], "rows": [5], "exposure": [5] }));
    // Saturated again: the day shift's rate is 6 defects in 4 hours, so the constant is ln 1.5 = 0.405465,
    // and the night's 12 in 4, twice as many, a step of ln 2 = 0.693147. Row 5, a night shift of 5
    // hours, is predicted at 3 an hour, 15 defects.
    let text = page.text(entry)?;
    for expected in ["Defects", "Shift", "0.405465", "0.693147", "2", "Predictions, with 95% intervals", "15"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn general_linear_model_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Yield", "type": "numeric", "values": [10, 12, 14, 16, 20, 22, 28, 30] },
        { "name": "Press", "type": "text", "values": ["a", "a", "a", "a", "b", "b", "b", "b"] },
        { "name": "Mold", "type": "text", "values": ["x", "x", "y", "y", "x", "x", "y", "y"] },
    ])))?;
    page.wait_eq("10".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "General linear model"], "General linear model")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // The first numeric column is the response; with no factor yet, the dialog asks for one.
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least one factor.")))?;
    let factors = page.find(Some(dialog), "listbox", Name::Is("Factors"))?;
    page.pick_options(factors, &["C2-T Press", "C3-T Mold"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.anova.glm");
    assert_eq!(call["input"]["terms"], json!([[0], [1], [0, 1]]));
    assert_eq!(call["input"]["categorical"][0], json!({ "levels": ["a", "b"], "codes": [0, 0, 0, 0, 1, 1, 1, 1] }));
    assert_eq!(call["input"]["effects"], json!(true));
    // The cell means are 11, 15, 21 and 29 about the grand mean 19, each cell ±1: SSE = 8 on 4
    // degrees of freedom, MSE = 2. The presses' means 13 and 25 give SS = 4·(36 + 36) = 288 and
    // F = 144.00, the molds' 16 and 22 SS = 72 and F = 36.00, and the interaction's ±1 SS = 8 and
    // F = 4.00. Tukey's difference of the presses is 12 with SE √(2·(1/4 + 1/4)) = 1.
    let text = page.text(entry)?;
    for expected in ["Yield", "Press", "Mold", "144.00", "36.00", "4.00", "Fitted means", "13", "25", "Tukey"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn response_optimizer_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Temp", "type": "numeric", "values": [1, 2, 3, 4, 5, 6, 7] },
        { "name": "Yield", "type": "numeric", "values": [11, 16, 19, 20, 19, 16, 11] },
    ])))?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Regression", "Response optimizer"], "Response optimizer")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // The selected column starts as the first response; to maximize it needs a lower limit below its target.
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.wait_for("the goal's message", |page| Ok(page.text(dialog)?.contains("Check response 1")))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response 1"))?;
    page.select(response, "1")?;
    let lower = type_into(&mut page, dialog, "Lower 1", "10")?;
    type_into(&mut page, dialog, "Target 1", "25")?;
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C1 Temp"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.fill(lower, "30")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(lower, "10")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.regression.optimizer");
    assert_eq!(call["input"]["continuous"], json!([[1, 2, 3, 4, 5, 6, 7]]));
    assert_eq!(call["input"]["terms"], json!([[0], [0, 0]]));
    assert_eq!(call["input"]["level"], json!(0.95));
    // Yield is exactly 20 − (Temp − 4)², so the best temperature is 4, where the yield is 20 and
    // its desirability (20 − 10)/(25 − 10) = 0.6667.
    let text = page.text(entry)?;
    for expected in ["Temp", "Yield", "Settings that best meet the goals", "20", "0.6667"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn factorial_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Yield", "type": "numeric", "values": [43.5, 44.5, 51.5, 52.5, 45.5, 46.5, 57.5, 58.5] },
        { "name": "Temp", "type": "numeric", "values": [10, 10, 20, 20, 10, 10, 20, 20] },
        { "name": "Supplier", "type": "text", "values": ["A", "A", "A", "A", "B", "B", "B", "B"] },
        { "name": "Batch", "type": "numeric", "values": [1, 2, 3, 4, 1, 2, 3, 4] },
    ])))?;
    page.wait_eq("43.5".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "DOE", "Factorial design", "Analyze factorial design"], "Analyze factorial design")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least one factor.")))?;
    let factors = page.find(Some(dialog), "listbox", Name::Is("Factors"))?;
    page.pick_options(factors, &["C2 Temp", "C4 Batch"], true)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Batch has 4 different values")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.pick_options(factors, &["C4 Batch"], false)?;
    page.pick_options(factors, &["C3-T Supplier"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.doe.factorial.analyze");
    assert_eq!(call["input"]["factors"], json!([[-1, -1, 1, 1, -1, -1, 1, 1], [-1, -1, -1, -1, 1, 1, 1, 1]]));
    assert_eq!(call["input"]["terms"], json!([[0], [1], [0, 1]]));
    // Yield is 50 + 5A + 2B + AB ± 0.5, so the effects are 10, 4 and 2; SSE = 8·0.25 = 2 on 4
    // degrees of freedom, S = √0.5 = 0.707107, each coefficient's SE 0.25 and Temp's t 20.
    let text = page.text(entry)?;
    for expected in
        ["Yield", "Temp", "Supplier", "0.707107", "Pareto chart of the standardized effects", "Normal plot of the standardized effects"]
    {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn response_surface_runs(site: &Site) -> Result<()> {
    // Montgomery's chemical process (Design and Analysis of Experiments, 8th ed., Example 11.2): a
    // rotatable central composite design of time and temperature with 5 center points.
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Yield", "type": "numeric", "values": [76.5, 77.0, 78.0, 79.5, 79.9, 80.3, 80.0, 79.7, 79.8, 78.4, 75.6, 78.5, 77.0] },
        { "name": "Time", "type": "numeric", "values": [80, 80, 90, 90, 85, 85, 85, 85, 85, 92.07, 77.93, 85, 85] },
        { "name": "Temp", "type": "numeric", "values": [170, 180, 170, 180, 175, 175, 175, 175, 175, 175, 175, 182.07, 167.93] },
        { "name": "Line", "type": "numeric", "values": [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1] },
    ])))?;
    page.wait_eq("76.5".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "DOE", "Response surface design", "Analyze response surface design"];
    let dialog = open_dialog(&mut page, &path, "Analyze response surface design")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least 2 factors.")))?;
    let factors = page.find(Some(dialog), "listbox", Name::Is("Factors"))?;
    page.pick_options(factors, &["C2 Time", "C4 Line"], true)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Line takes only one value")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.pick_options(factors, &["C4 Line"], false)?;
    page.pick_options(factors, &["C3 Temp"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.doe.response-surface.analyze");
    // Five values set evenly about 85 and 175: coded by the second and fourth.
    let ranges: Vec<Vec<f64>> = serde_json::from_value(call["input"]["ranges"].clone()).map_err(|e| e.to_string())?;
    assert_eq!(ranges, [[80.0, 90.0], [170.0, 180.0]]);
    assert_eq!(call["input"]["terms"], json!([[0], [1], [0, 0], [1, 1], [0, 1]]));
    // The book's maximum: about 80.21 at 86.95 minutes and 176.53 °F.
    let text = page.text(entry)?;
    for expected in ["Yield", "Time", "Temp", "maximum", "80.2124", "86.9462", "176.529", "Stationary point"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn mixture_runs(site: &Site) -> Result<()> {
    // Cornell's yarn elongation (Montgomery, Design and Analysis of Experiments, 8th ed., Example
    // 11.5): a {3, 2} simplex lattice in proportions, each blend spun two or three times.
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Elongation", "type": "numeric", "values": [11.0, 12.4, 15.0, 14.8, 16.1, 8.8, 10.0, 10.0, 9.7, 11.8, 16.8, 16.0, 17.7, 16.4, 16.6] },
        { "name": "PE", "type": "numeric", "values": [1, 1, 0.5, 0.5, 0.5, 0, 0, 0, 0, 0, 0, 0, 0.5, 0.5, 0.5] },
        { "name": "PS", "type": "numeric", "values": [0, 0, 0.5, 0.5, 0.5, 1, 1, 0.5, 0.5, 0.5, 0, 0, 0, 0, 0] },
        { "name": "PP", "type": "numeric", "values": [0, 0, 0, 0, 0, 0, 0, 0.5, 0.5, 0.5, 1, 1, 0.5, 0.5, 0.5] },
    ])))?;
    page.wait_eq("11".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "DOE", "Mixture design", "Analyze mixture design"], "Analyze mixture design")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least 2 components.")))?;
    let components = page.find(Some(dialog), "listbox", Name::Is("Components"))?;
    page.pick_options(components, &["C2 PE", "C3 PS"], true)?;
    let special = page.find(Some(dialog), "radio", Name::Is("Special cubic: quadratic and each three's blending"))?;
    page.click(special)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("The special cubic needs 3 components or more.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.pick_options(components, &["C4 PP"], true)?;
    let quadratic = page.find(Some(dialog), "radio", Name::Is("Quadratic: linear and each pair's blending"))?;
    page.click(quadratic)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.doe.mixture.analyze");
    assert_eq!(call["input"]["model"], "quadratic");
    // The book's fit: 11.7 x1 + 9.4 x2 + 16.4 x3 + 19.0 x1x2 + 11.4 x1x3 − 9.6 x2x3, so PE and PS
    // blend 19/4 = 4.75 above the straight line.
    let text = page.text(entry)?;
    for expected in ["Elongation", "PE", "11.7", "16.4", "4.75", "Response trace (Cox direction)", "Scheffé"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn taguchi_runs(site: &Site) -> Result<()> {
    // The Learn article's crimped terminals: an L9 of crimp height, strip length, press speed and
    // anvil, each run crimped on wire from three lots, its pull-out force (N).
    let mut page = site.open(mx().worksheet(json!([
        { "name": "N1", "type": "numeric", "values": [101, 110, 103, 112, 119, 119, 111, 124, 120] },
        { "name": "N2", "type": "numeric", "values": [112, 113, 111, 122, 124, 128, 123, 128, 129] },
        { "name": "N3", "type": "numeric", "values": [119, 118, 120, 131, 132, 134, 132, 134, 135] },
        { "name": "Height", "type": "numeric", "values": [1.30, 1.30, 1.30, 1.25, 1.25, 1.25, 1.20, 1.20, 1.20] },
        { "name": "Strip", "type": "numeric", "values": [4.0, 4.5, 5.0, 4.0, 4.5, 5.0, 4.0, 4.5, 5.0] },
        { "name": "Speed", "type": "numeric", "values": [100, 150, 200, 150, 200, 100, 200, 100, 150] },
        { "name": "Anvil", "type": "text", "values": ["I", "II", "III", "III", "I", "II", "II", "III", "I"] },
    ])))?;
    page.wait_eq("101".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "DOE", "Taguchi design", "Analyze Taguchi design"], "Analyze Taguchi design")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let responses = page.find(Some(dialog), "listbox", Name::Is("Responses (one column for each noise condition)"))?;
    let factors = page.find(Some(dialog), "listbox", Name::Is("Control factors"))?;
    page.pick_options(factors, &["C4 Height", "C5 Strip", "C6 Speed", "C7-T Anvil"], true)?;
    let nominal = page.find(Some(dialog), "radio", Name::Is("Nominal is best: 10·log₁₀(mean²/variance)"))?;
    page.click(nominal)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("A nominal-is-best ratio needs at least 2 response columns.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.pick_options(responses, &["C2 N2", "C3 N3"], true)?;
    let larger = page.find(Some(dialog), "radio", Name::Is("Larger is better"))?;
    page.click(larger)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.doe.taguchi.analyze");
    assert_eq!(call["input"]["signal"], "larger");
    // The article's ratios: 41.60 dB overall, crimp height's delta 1.05 ranked first, the best
    // levels 1.20 mm, 4.5 mm, 100 and anvil I, where every factor's gain predicts 42.22 dB.
    let text = page.text(entry)?;
    for expected in ["Height", "Anvil", "41.596", "1.049", "42.223", "129.333", "Best levels"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn botched_factorial_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Yield", "type": "numeric", "values": [43.5, 44.5, 51.5, 52.0, 45.5, 46.9, 57.5, 58.5] },
        { "name": "Temp", "type": "numeric", "values": [10, 10, 20, 19.5, 10, 10.5, 20, 20] },
        { "name": "Supplier", "type": "text", "values": ["A", "A", "A", "A", "B", "B", "B", "B"] },
    ])))?;
    page.wait_eq("43.5".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "DOE", "Factorial design", "Analyze factorial design"], "Analyze factorial design")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let factors = page.find(Some(dialog), "listbox", Name::Is("Factors"))?;
    page.pick_options(factors, &["C2 Temp", "C3-T Supplier"], true)?;
    // Two runs missed their temperature, so Temp has four settings and needs its planned levels.
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Temp has 4 different values")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let levels = type_into(&mut page, dialog, "Planned levels (optional)", "20 10")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("the low one smaller")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(levels, "10 20")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.doe.factorial.analyze");
    // 19.5 is (2·19.5 − 30)/10 = 0.9 and 10.5 is −0.9, coded as they were run.
    assert_eq!(call["input"]["factors"], json!([[-1, -1, 1, 0.9, -1, -0.9, 1, 1], [-1, -1, -1, -1, 1, 1, 1, 1]]));
    assert_eq!(call["input"]["ranges"], json!([[10, 20], null]));
    let text = page.text(entry)?;
    for expected in ["Yield", "Temp", "In 2 of the trials a setting missed its planned level"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn binary_factorial_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Fails", "type": "numeric", "values": [3, 9, 2, 8, 4, 10, 1, 7] },
        { "name": "Tests", "type": "numeric", "values": [20, 20, 20, 20, 20, 20, 20, 20] },
        { "name": "Temp", "type": "numeric", "values": [150, 170, 150, 170, 150, 170, 150, 170] },
        { "name": "Line", "type": "text", "values": ["a", "a", "b", "b", "a", "a", "b", "b"] },
    ])))?;
    page.wait_eq("3".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "DOE", "Factorial design", "Analyze binary response"], "Analyze binary response")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response (Y)"))?;
    page.select(response, "0")?;
    // Without a trials column each row is one outcome, and the event is asked for.
    type_into(&mut page, dialog, "Event", "1")?;
    let trials = page.find(Some(dialog), "combobox", Name::Is("Trials"))?;
    page.select(trials, "1")?;
    let factors = page.find(Some(dialog), "listbox", Name::Is("Factors"))?;
    page.pick_options(factors, &["C3 Temp", "C4-T Line"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let main = page.find(Some(dialog), "radio", Name::Is("Main effects only"))?;
    page.click(main)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.doe.factorial.binary");
    assert_eq!(call["input"]["y"], json!([3, 9, 2, 8, 4, 10, 1, 7]));
    assert_eq!(call["input"]["trials"], json!([20, 20, 20, 20, 20, 20, 20, 20]));
    assert_eq!(call["input"]["factors"], json!([[-1, 1, -1, 1, -1, 1, -1, 1], [-1, -1, 1, 1, -1, -1, 1, 1]]));
    assert_eq!(call["input"]["terms"], json!([[0], [1]]));
    assert_eq!(call["input"]["link"], "logit");
    let text = page.text(entry)?;
    for expected in ["Fails", "Temp", "Line", "In plain words", "The details"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
