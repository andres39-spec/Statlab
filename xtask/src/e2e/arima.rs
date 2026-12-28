//! Stat › Time Series › ARIMA, Forecast with best ARIMA and Augmented Dickey-Fuller test (P11) in
//! the app, run in the engine's worker, on the Learn articles' brightener and quench tank, with the
//! numbers held to the reference scripts (`scripts/references/arima.py` and `dickeyFuller.py`, mpmath).

use serde_json::json;

use super::{El, Name, Page, Setup, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("arima: the brightener's model with its forecasts and limits", one_model),
    ("arima: seasonal terms need a length, and starting values one for each term", refuses),
    ("arima: the best model for the quench tank, by AICc", best_model),
    ("arima: the Dickey-Fuller test of the quench tank", dickey_fuller),
    ("arima: the three dialogs fit a phone 360 pixels wide", phone),
];

const BATH: [f64; 50] = [
    4.16, 3.94, 3.98, 4.13, 4.1, 4.19, 4.42, 4.33, 4.19, 4.04, 4.11, 4.05, 4.02, 4.0, 4.08, 3.93, 3.76, 3.54, 3.82, 3.89, 4.1, 4.07, 3.96,
    4.03, 4.01, 3.86, 3.79, 4.07, 4.09, 4.11, 4.05, 3.95, 4.07, 4.04, 3.94, 3.94, 3.85, 3.92, 4.08, 3.95, 4.14, 4.02, 4.03, 3.92, 3.92,
    3.95, 3.91, 3.85, 3.82, 3.77,
];
const TANK: [f64; 60] = [
    30.8, 30.5, 30.5, 30.7, 30.7, 31.1, 31.2, 31.6, 32.5, 32.6, 32.7, 32.5, 32.5, 31.9, 31.3, 31.0, 31.3, 32.0, 31.6, 31.1, 31.2, 30.2,
    29.5, 29.2, 29.7, 30.2, 30.3, 30.2, 30.0, 30.6, 30.7, 30.6, 30.7, 30.7, 30.6, 30.0, 29.8, 29.4, 29.8, 30.4, 30.6, 31.0, 31.0, 31.6,
    31.8, 32.2, 31.8, 31.7, 30.9, 29.5, 28.7, 27.9, 27.6, 28.6, 28.6, 28.3, 28.3, 28.5, 28.5, 28.4,
];

/// The dialog of one of the three commands, on a worksheet of one column.
fn opened(site: &Site, setup: Setup, name: &str, values: &[f64], command: &str) -> Result<(Page, El)> {
    let mut page = site.open(setup.worksheet(json!([{ "name": name, "type": "numeric", "values": values }])))?;
    page.wait_eq(values[0].to_string(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Time Series", &format!("{command}…")], command)?;
    Ok((page, dialog))
}

fn choose(page: &mut Page, dialog: El, label: &str, value: &str) -> Result<()> {
    let list = page.find(Some(dialog), "combobox", Name::Is(label))?;
    page.select(list, value)
}

fn one_model(site: &Site) -> Result<()> {
    let (mut page, dialog) = opened(site, mx(), "Brightener", &BATH, "ARIMA")?;
    type_into(&mut page, dialog, "Number of forecasts", "6")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.time-series.arima");
    assert_eq!((&call["input"]["ar"], &call["input"]["constant"]), (&json!(1), &json!(true)));
    assert_eq!((&call["input"]["method"], &call["input"]["forecasts"]), (&json!("likelihood"), &json!(6)));
    // φ₁ 0.6622 (SE 0.1084, t 6.11), the mean 3.9954, AICc −70.83, Q₁₂ 8.72 with p 0.648, and the
    // first forecast 3.846 between 3.624 and 4.068.
    let text = page.text(entry)?;
    for expected in ["Brightener", "0.662", "0.108", "3.995", "0.648", "3.846", "3.624", "4.068", "In plain words", "The details"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn refuses(site: &Site) -> Result<()> {
    let (mut page, dialog) = opened(site, mx(), "Brightener", &BATH, "ARIMA")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    choose(&mut page, dialog, "Seasonal autoregressive (P)", "1")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    assert!(page.text(dialog)?.contains("Seasonal terms need a length of 2 or more."));
    type_into(&mut page, dialog, "Seasonal length", "7")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // Two terms, so one starting value is not enough.
    type_into(&mut page, dialog, "Starting values", "0.5")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    assert!(page.text(dialog)?.contains("Give one starting value for each term of the model."));
    type_into(&mut page, dialog, "Starting values", "0.5; 0.1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["input"]["start"], json!([0.5, 0.1]));
    assert_eq!((&call["input"]["seasonalAr"], &call["input"]["period"]), (&json!(1), &json!(7)));
    page.no_errors()
}

fn best_model(site: &Site) -> Result<()> {
    let (mut page, dialog) = opened(site, mx(), "Tank", &TANK, "Forecast with best ARIMA")?;
    choose(&mut page, dialog, "Differences (d)", "1")?;
    let none = page.find(Some(dialog), "radio", Name::Is("In none"))?;
    page.click(none)?;
    type_into(&mut page, dialog, "Number of forecasts", "7")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.time-series.best-arima");
    assert_eq!((&call["input"]["difference"], &call["input"]["constant"]), (&json!(1), &json!("without")));
    assert_eq!((&call["input"]["criterion"], &call["input"]["mostTerms"]), (&json!("aicc"), &json!(6)));
    // Nine models from (0, 1, 0), AICc 79.35, up to (2, 1, 2); (0, 1, 1) has 70.67.
    let text = page.text(entry)?;
    for expected in ["Tank", "79.347", "70.670", "In plain words", "The details"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn dickey_fuller(site: &Site) -> Result<()> {
    let (mut page, dialog) = opened(site, mx(), "Tank", &TANK, "Augmented Dickey-Fuller test")?;
    // A number of lagged changes must be given once "A number I give" is chosen.
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let given = page.find(Some(dialog), "radio", Name::Is("A number I give"))?;
    page.click(given)?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    let aic = page.find(Some(dialog), "radio", Name::Is("As many as AIC chooses"))?;
    page.click(aic)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.time-series.dickey-fuller");
    assert_eq!((&call["input"]["terms"], &call["input"]["choice"]), (&json!("constant"), &json!("aic")));
    // τ −1.970 with one lagged change, p 0.300, against −2.91 at 5%.
    let text = page.text(entry)?;
    for expected in ["Tank", "1.970", "0.300", "2.91", "In plain words", "The details"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn phone(site: &Site) -> Result<()> {
    for command in ["ARIMA", "Forecast with best ARIMA", "Augmented Dickey-Fuller test"] {
        let (mut page, dialog) = opened(site, Setup { width: 360, height: 740, ..mx() }, "Tank", &TANK, command)?;
        let wide = page.call(
            dialog,
            "function () { const body = this.querySelector('.dialog__body') ?? this; \
             return [document.documentElement.scrollWidth <= 360, body.scrollWidth - body.clientWidth, this.getBoundingClientRect().right <= 360]; }",
            &[],
        )?;
        assert_eq!(wide, json!([true, 0, true]), "{command}");
        page.no_errors()?;
    }
    Ok(())
}
