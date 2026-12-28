//! P11's logistic regressions of several categories, one-way ANOVA's comparisons with a control and
//! with the best and the general linear model's with a control, in the app and run in the engine's
//! worker, with the numbers worked out by hand: Stat › Regression › Ordinal logistic regression and
//! Nominal logistic regression, Stat › ANOVA › One-way ANOVA with Dunnett's and Hsu's comparisons and
//! Stat › ANOVA › General linear model with Dunnett's.

use serde_json::json;

use super::{Name, Setup, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("logits: ordinal logistic regression of typed grades, refusing an order that leaves one out", ordinal_runs),
    ("logits: nominal logistic regression of counted defects against a chosen reference event", nominal_runs),
    ("logits: one-way ANOVA's comparisons with a chosen control and with the best", control_and_best),
    ("logits: the general linear model's comparisons of a factor's fitted means with a control's", model_with_control),
    ("logits: the four dialogs in Spanish fit a phone 360 pixels wide", on_a_phone),
];

fn ordinal_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Grade", "type": "text", "values": [
            "Good", "Good", "Fair", "Fair", "Poor", "Poor", "Poor", "Poor",
            "Good", "Good", "Good", "Good", "Fair", "Fair", "Poor", "Poor", null,
        ] },
        { "name": "Line", "type": "text", "values": ["a", "a", "a", "a", "a", "a", "a", "a", "b", "b", "b", "b", "b", "b", "b", "b", "b"] },
    ])))?;
    page.wait_eq("Good".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Regression", "Ordinal logistic regression"], "Ordinal logistic regression")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response (Y)"))?;
    page.select(response, "0")?;
    // The natural order is the alphabet's, which the dialog shows.
    page.wait_for("the order it keeps", |page| Ok(page.text(dialog)?.contains("Blank keeps this order: Fair; Good; Poor.")))?;
    let categorical = page.find(Some(dialog), "listbox", Name::Is("Categorical predictors"))?;
    page.pick_options(categorical, &["C2-T Line"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Order of the categories, from first to last", "Good; Fair")?;
    page.wait_for("the refusal", |page| Ok(page.text(dialog)?.contains("The order leaves out Poor.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    type_into(&mut page, dialog, "Order of the categories, from first to last", "Good; Fair; Poor")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let predict = page.find(Some(dialog), "checkbox", Name::Starts("Predict the rows"))?;
    page.click(predict)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.regression.ordinal-logistic");
    assert_eq!(call["input"]["y"], json!([0, 0, 1, 1, 2, 2, 2, 2, 0, 0, 0, 0, 1, 1, 2, 2]));
    assert_eq!(call["input"]["link"], "logit");
    assert_eq!(call["input"]["predict"]["rows"], json!([17]));
    // On line a the odds of Good are 2 to 6 and of Good or Fair 4 to 4; on line b 4 to 4 and 6 to 2:
    // three times as much at both cuts, so the model fits exactly. The constants are ln(1/3) =
    // −1.09861 and 0, line b's step ln 3 = 1.09861 and its odds ratio 3, and row 17 is Good with a
    // chance of 0.5, Fair and Poor with 0.25.
    let text = page.text(entry)?;
    for expected in [
        "Constant: Good or before",
        "Constant: Fair or before",
        "-1.09861",
        "1.09861",
        "Line: b vs a",
        "Proportional odds (score)",
        "0.5000",
        "0.2500",
    ] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn nominal_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Defect", "type": "text", "values": ["Burr", "Crack", "Dent", "Burr", "Crack", "Dent"] },
        { "name": "Parts", "type": "numeric", "values": [2, 4, 2, 6, 2, 3] },
        { "name": "Press", "type": "text", "values": ["a", "a", "a", "b", "b", "b"] },
    ])))?;
    page.wait_eq("Burr".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "Regression", "Nominal logistic regression"], "Nominal logistic regression")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let response = page.find(Some(dialog), "combobox", Name::Is("Response (Y)"))?;
    page.select(response, "0")?;
    let frequencies = page.find(Some(dialog), "combobox", Name::Is("Frequencies"))?;
    page.select(frequencies, "1")?;
    let categorical = page.find(Some(dialog), "listbox", Name::Is("Categorical predictors"))?;
    page.pick_options(categorical, &["C3-T Press"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    // Unless another is chosen, the reference event is the last in order, Dent; Crack is the second.
    let reference = page.find(Some(dialog), "combobox", Name::Is("Reference event"))?;
    assert!(page.text(dialog)?.contains("The last in order (Dent)"));
    page.select(reference, "2")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.regression.nominal-logistic");
    assert_eq!(call["input"]["y"], json!([0, 1, 2, 0, 1, 2]));
    assert_eq!(call["input"]["frequencies"], json!([2, 4, 2, 6, 2, 3]));
    assert_eq!(call["input"]["reference"], 1);
    // One factor of two levels fits exactly: against Crack, Burr's odds are 2/4 on press a and 6/2 on
    // b, a constant of ln(1/2) = −0.693147 and a step of ln 6 = 1.79176, an odds ratio of 6; Dent's
    // are 2/4 and 3/2, a step of ln 3 = 1.09861 and a ratio of 3.
    let text = page.text(entry)?;
    for expected in ["Crack (reference event)", "Burr / Crack", "Dent / Crack", "-0.693147", "1.79176", "1.09861", "Press: b vs a"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn control_and_best(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Hours", "type": "numeric", "values": [11, 10, 12, 11, 11, 10, 9, 11, 10, 10, 8, 7, 9, 8, 8] },
        { "name": "Coating", "type": "text", "values": ["C", "C", "C", "C", "C", "A", "A", "A", "A", "A", "B", "B", "B", "B", "B"] },
    ])))?;
    page.wait_eq("11".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "One-way ANOVA"], "One-way ANOVA")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let factor = page.find(Some(dialog), "combobox", Name::Is("Factor (optional)"))?;
    page.select(factor, "1")?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Response"))?;
    page.pick_options(list, &["C1 Hours"], true)?;
    // The control and what counts as best are asked only with their comparisons.
    assert!(!page.text(dialog)?.contains("Control level") && !page.text(dialog)?.contains("The best mean is"));
    for name in ["Tukey", "Dunnett", "Hsu MCB"] {
        let method = page.find(Some(dialog), "checkbox", Name::Starts(name))?;
        page.click(method)?;
    }
    page.wait_for("the control", |page| Ok(page.text(dialog)?.contains("The best mean is")))?;
    // The levels in their natural order: A, B and C, so B is the second.
    let control = page.find(Some(dialog), "combobox", Name::Is("Control level"))?;
    page.select(control, "1")?;
    let ways = page.find(Some(dialog), "combobox", Name::Is("Look for levels"))?;
    page.select(ways, "greater")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.anova.one-way");
    assert_eq!(
        call["input"],
        json!({
            "levels": [[10, 9, 11, 10, 10], [8, 7, 9, 8, 8], [11, 10, 12, 11, 11]], "equalVariances": true, "level": 0.95,
            "comparisons": ["dunnett", "hsu"], "control": 1, "alternative": "greater", "best": "largest",
        })
    );
    // Means 10, 8 and 11, each with a sum of squares of 2 over 5 values: S² = 6/12 = 0.5, and a
    // difference's standard error √(0.5·2/5) = √0.2 = 0.44721. Against B, A's T is 2/0.44721 = 4.47
    // and C's 3/0.44721 = 6.71. Dunnett's (1955) one-sided 5% value for two comparisons and 12
    // degrees of freedom is 2.11, so the bounds are 2 − 2.11·0.44721 = 1.06 and 2.06 (1.057 and 2.057); and the best:
    // A less C is −1 with an upper end of −1 + 0.94 below 0, so C alone may be the best, and its
    // interval ends at 1 + 0.94 = 1.94.
    let text = page.text(entry)?;
    for expected in [
        "Dunnett comparisons with the control, B",
        "A − B",
        "C − B",
        "4.47",
        "6.71",
        "1.057",
        "2.057",
        "Hsu comparisons with the best, the largest mean",
        "(-1.94",
        "1.94",
        "to conclude that it is C: every other group can be ruled out",
    ] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn model_with_control(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Hours", "type": "numeric", "values": [7, 9, 11, 13, 5, 7, 9, 11, 8, 10, 12, 14] },
        { "name": "Coating", "type": "text", "values": ["A", "A", "A", "A", "B", "B", "B", "B", "C", "C", "C", "C"] },
        { "name": "Shift", "type": "text", "values": ["am", "am", "pm", "pm", "am", "am", "pm", "pm", "am", "am", "pm", "pm"] },
    ])))?;
    page.wait_eq("7".to_owned(), |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, &["Stat", "ANOVA", "General linear model"], "General linear model")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let factors = page.find(Some(dialog), "listbox", Name::Is("Factors"))?;
    page.pick_options(factors, &["C2-T Coating", "C3-T Shift"], true)?;
    let main = page.find(Some(dialog), "radio", Name::Starts("Main effects"))?;
    page.click(main)?;
    // The control level is asked only once a factor to compare is chosen.
    assert!(!page.text(dialog)?.contains("Control level"));
    let compared = page.find(Some(dialog), "combobox", Name::Is("Compare the means of a factor with a control (Dunnett)"))?;
    page.select(compared, "1")?;
    page.wait_for("the control", |page| Ok(page.text(dialog)?.contains("Control level")))?;
    let control = page.find(Some(dialog), "combobox", Name::Is("Control level"))?;
    page.select(control, "1")?;
    let ways = page.find(Some(dialog), "combobox", Name::Is("Look for levels"))?;
    page.select(ways, "greater")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.anova.glm");
    assert_eq!(call["input"]["terms"], json!([[0], [1]]));
    assert_eq!(call["input"]["control"], json!({ "factor": 0, "level": 1, "alternative": "greater" }));
    // The coatings' means are 10, 8 and 11, the shifts 2 below and above, and every row is 1 off:
    // SSE = 12 on 12 − 4 = 8 degrees of freedom, S² = 1.5, and a difference's standard error
    // √(1.5·(1/4 + 1/4)) = 0.8660. Against B, A's T is 2/0.8660 = 2.31 and C's 3/0.8660 = 3.46. The
    // design is balanced, so Dunnett's (1955) one-sided 5% value for two comparisons and 8 degrees of
    // freedom holds, 2.22 (2.21735): the bounds are 0.0797224 and 1.07972, both above 0.
    let text = page.text(entry)?;
    for expected in [
        "Dunnett comparisons of the fitted means of Coating with the control, B",
        "A − B",
        "C − B",
        "0.866",
        "2.31",
        "3.46",
        "0.0797224",
        "1.07972",
        "0.043",
        "0.008",
        "a higher true average: A and C.",
    ] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn on_a_phone(site: &Site) -> Result<()> {
    let setup = Setup { width: 360, height: 740, ..Setup::default().locale("es-MX").store("statlab.lang", "es") };
    let mut page = site.open(setup.worksheet(json!([
        { "name": "Horas de la prueba", "type": "numeric", "values": [7, 9, 11, 13, 5, 7, 9, 11, 8, 10, 12, 14] },
        { "name": "Recubrimiento", "type": "text", "values": ["A", "A", "A", "A", "B", "B", "B", "B", "C", "C", "C", "C"] },
    ])))?;
    page.wait_for("the worksheet", |page| Ok(!page.all(None, "gridcell", Name::Is("7"))?.is_empty()))?;
    for (path, title) in [
        (["Estadísticas", "Regresión", "Regresión logística ordinal"], "Regresión logística ordinal"),
        (["Estadísticas", "Regresión", "Regresión logística nominal"], "Regresión logística nominal"),
        (["Estadísticas", "ANOVA", "ANOVA de un factor"], "ANOVA de un factor"),
        (["Estadísticas", "ANOVA", "Modelo lineal general"], "Modelo lineal general"),
    ] {
        let dialog = open_dialog(&mut page, &path, title)?;
        match title {
            "ANOVA de un factor" => {
                let factor = page.find(Some(dialog), "combobox", Name::Starts("Factor"))?;
                page.select(factor, "1")?;
                for name in ["Dunnett", "MCB de Hsu"] {
                    let method = page.find(Some(dialog), "checkbox", Name::Starts(name))?;
                    page.click(method)?;
                }
                page.find(Some(dialog), "combobox", Name::Is("Nivel de control"))?;
            }
            "Modelo lineal general" => {
                let factors = page.find(Some(dialog), "listbox", Name::Is("Factores"))?;
                page.pick_options(factors, &["C2-T Recubrimiento"], true)?;
                let compared = page.find(Some(dialog), "combobox", Name::Starts("Comparar las medias"))?;
                page.select(compared, "1")?;
                page.find(Some(dialog), "combobox", Name::Is("Nivel de control"))?;
            }
            _ => {}
        }
        // Nothing reaches past the dialog's sides or the page's.
        let over = page.eval(
            "(() => { const body = document.querySelector('.dialog__body'); \
             return [document.documentElement.scrollWidth <= 360, body.scrollWidth - body.clientWidth <= 1, \
             [...body.querySelectorAll('button,select,input,textarea,fieldset,label')].filter((el) => el.getBoundingClientRect().right > 361) \
             .map((el) => el.outerHTML.slice(0, 100))]; })()",
        )?;
        assert_eq!(over, json!([true, true, []]), "{title}");
        press_button(&mut page, Some(dialog), "Cancelar")?;
    }
    page.no_errors()
}
