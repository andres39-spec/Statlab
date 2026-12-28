//! Stat › Reliability/Survival › Accelerated life testing, Regression with life data and Probit
//! analysis (P11) in the app, run in the engine's worker, on the three Learn articles' worked
//! examples, whose numbers the reference scripts work out with mpmath
//! (`scripts/references/acceleratedLife.py`, `lifeRegression.py` and `probitAnalysis.py`).

use serde_json::{Value, json};

use super::{El, Name, Page, Setup, Site, Test, cell, finished_entry, last_call, open_dialog, press_button, type_into, us};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("accel: the capacitors' life carried from the oven to 55 °C, with what the checks say", capacitors),
    ("accel: a stress in use the relation cannot take, and a second stress without its pair, wait", refuses),
    ("accel: two suppliers' hoses at two pressures, and a pressure not tested", hoses),
    ("accel: the scanner housings' drops, and an outcome a row in Spanish", housings),
    ("accel: the three dialogs on a phone 360 pixels wide", phone),
];

const TEMPERATURES: [(f64, &[f64], usize); 3] = [
    (85.0, &[1140.0, 1460.0, 1920.0, 2510.0, 2800.0], 5),
    (105.0, &[730.0, 1260.0, 2030.0, 2290.0, 2670.0, 2690.0, 2810.0], 3),
    (125.0, &[150.0, 610.0, 630.0, 650.0, 700.0, 830.0, 860.0, 1050.0, 1450.0, 1930.0], 0),
];

fn spanish() -> Setup {
    Setup::default().locale("es-MX").store("statlab.lang", "es")
}

fn number(name: &str, values: &[Option<f64>]) -> Value {
    json!({ "name": name, "type": "numeric", "values": values })
}

fn words(name: &str, values: &[&str]) -> Value {
    json!({ "name": name, "type": "text", "values": values })
}

fn capacitor_sheet() -> Value {
    let (mut hours, mut celsius, mut status) = (Vec::new(), Vec::new(), Vec::new());
    for (temperature, failed, running) in TEMPERATURES {
        for hour in failed.iter().copied().chain(std::iter::repeat_n(3000.0, running)) {
            hours.push(Some(hour));
            celsius.push(Some(temperature));
            status.push(if hour < 3000.0 { "Failed" } else { "Running" });
        }
    }
    json!([number("Hours", &hours), number("Oven °C", &celsius), words("Status", &status)])
}

fn pick(page: &mut Page, dialog: El, label: &str, value: &str) -> Result<()> {
    let list = page.find(Some(dialog), "combobox", Name::Is(label))?;
    page.select(list, value)
}

fn says(page: &mut Page, dialog: El, words: &str) -> Result<()> {
    page.wait_for(words, |page| Ok(page.text(dialog)?.contains(words)))
}

fn holds(text: &str, expected: &[&str]) {
    for expected in expected {
        assert!(text.contains(expected), "{expected} in {text}");
    }
}

fn capacitors(site: &Site) -> Result<()> {
    let mut page = site.open(us().worksheet(capacitor_sheet()))?;
    page.wait_eq("1140".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Reliability/Survival", "Accelerated life testing…"];
    let dialog = open_dialog(&mut page, &path, "Accelerated life testing")?;
    pick(&mut page, dialog, "Times", "0")?;
    pick(&mut page, dialog, "Stress", "1")?;
    // The status says by itself which of its values means failed.
    pick(&mut page, dialog, "Status", "2")?;
    says(&mut page, dialog, "Leave it empty for Failed.")?;
    type_into(&mut page, dialog, "Stress in ordinary use", "55")?;
    type_into(&mut page, dialog, "Percents to give the time of failure of", "10")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.reliability.accelerated-life");
    assert_eq!(call["input"]["stresses"][0]["design"][0].as_f64(), Some(55.0));
    // Ea 0.4444 eV, B10 at 55 °C 5815.66 h between 2048.60 and 16509.8; the relation's p 0.032.
    let text = page.text(entry)?;
    holds(&text, &["0.444", "5815.66", "2048.6", "16509.8", "0.032", "In plain words", "The details"]);
    page.no_errors()
}

fn refuses(site: &Site) -> Result<()> {
    let mut page = site.open(us().worksheet(capacitor_sheet()))?;
    page.wait_eq("1140".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Reliability/Survival", "Accelerated life testing…"];
    let dialog = open_dialog(&mut page, &path, "Accelerated life testing")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    pick(&mut page, dialog, "Times", "0")?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    pick(&mut page, dialog, "Stress", "1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Stress in ordinary use", "-300")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    // Below absolute zero as a temperature, a plain number for a straight line.
    pick(&mut page, dialog, "How life goes with the stress", "linear")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.press("Escape")?;
    page.no_errors()
}

fn hoses(site: &Site) -> Result<()> {
    let cells: [(&str, f64, [f64; 5]); 4] = [
        ("A", 21.0, [54.0, 195.0, 228.0, 293.0, 354.0]),
        ("A", 28.0, [38.0, 52.0, 95.0, 113.0, 139.0]),
        ("B", 21.0, [210.0, 400.0, 400.0, 400.0, 400.0]),
        ("B", 28.0, [71.0, 150.0, 162.0, 169.0, 298.0]),
    ];
    let units = || cells.iter().flat_map(|(supplier, pressure, lives)| lives.iter().map(move |life| (*supplier, *pressure, *life)));
    let life: Vec<Option<f64>> = units().map(|u| Some(u.2)).chain([None, None]).collect();
    let pressure: Vec<Option<f64>> = units().map(|u| Some(u.1)).chain([Some(24.0), Some(24.0)]).collect();
    let status: Vec<&str> = units().map(|u| if u.2 < 400.0 { "Failed" } else { "Running" }).collect();
    let supplier: Vec<&str> = units().map(|u| u.0).chain(["A", "B"]).collect();
    let sheet = json!([number("Life", &life), number("Pressure", &pressure), words("Status", &status), words("Supplier", &supplier)]);
    let mut page = site.open(us().worksheet(sheet))?;
    page.wait_eq("54".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Reliability/Survival", "Regression with life data…"];
    let dialog = open_dialog(&mut page, &path, "Regression with life data")?;
    pick(&mut page, dialog, "Times", "0")?;
    pick(&mut page, dialog, "Status", "2")?;
    let continuous = page.find(Some(dialog), "listbox", Name::Is("Continuous predictors"))?;
    page.pick_options(continuous, &["C2 Pressure"], true)?;
    let categorical = page.find(Some(dialog), "listbox", Name::Is("Categorical predictors"))?;
    page.pick_options(categorical, &["C4-T Supplier"], true)?;
    let predict = page.find(Some(dialog), "checkbox", Name::Starts("Give the times for the rows"))?;
    page.click(predict)?;
    type_into(&mut page, dialog, "Percents to give the time of failure of", "10")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.reliability.life-regression");
    // B lasts 2.17 times as long as A; the B10 at 24 MPa is 69.5 thousand cycles for A and 150.5 for B.
    let text = page.text(entry)?;
    holds(&text, &["2.16", "69.5", "150.5", "In plain words", "The details"]);
    page.no_errors()
}

fn housings(site: &Site) -> Result<()> {
    let height = [0.6, 0.8, 1.0, 1.2, 1.4, 1.6].map(Some);
    let sheet = json!([
        number("Height", &height),
        number("Dropped", &[Some(15.0); 6]),
        number("Cracked", &[0.0, 2.0, 3.0, 9.0, 11.0, 14.0].map(Some))
    ]);
    let mut page = site.open(us().worksheet(sheet))?;
    page.wait_eq("0.6".to_owned(), |page| cell(page, 0, 0))?;
    let path = ["Stat", "Reliability/Survival", "Probit analysis…"];
    let dialog = open_dialog(&mut page, &path, "Probit analysis")?;
    pick(&mut page, dialog, "Stress", "0")?;
    pick(&mut page, dialog, "Units that gave way", "2")?;
    pick(&mut page, dialog, "Units tried", "1")?;
    type_into(&mut page, dialog, "Stresses to give the chance of holding at", "0.8")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.reliability.probit");
    assert_eq!(call["input"]["trials"], json!([15, 15, 15, 15, 15, 15]));
    // μ 1.18398 m; the 5% height 0.718 m between 0.463 and 0.857; 0.9126 hold at 0.8 m.
    let text = page.text(entry)?;
    holds(&text, &["1.18", "0.718", "0.463", "0.857", "0.912", "In plain words", "The details"]);
    page.no_errors()?;

    let (mut stress, mut outcome) = (Vec::new(), Vec::new());
    for (kv, dead) in [(2.0, 0), (3.0, 1), (4.0, 2), (5.0, 4), (6.0, 5)] {
        for unit in 0..5 {
            stress.push(Some(kv));
            outcome.push(if unit < dead { "Muerto" } else { "Bien" });
        }
    }
    let mut page = site.open(spanish().worksheet(json!([number("kV", &stress), words("Resultado", &outcome)])))?;
    page.find(None, "grid", Name::Any)?;
    let path = ["Estadísticas", "Confiabilidad/Supervivencia", "Análisis probit…"];
    let dialog = open_dialog(&mut page, &path, "Análisis probit")?;
    pick(&mut page, dialog, "Esfuerzo", "0")?;
    pick(&mut page, dialog, "Unidades que cedieron", "1")?;
    says(&mut page, dialog, "Déjalo vacío para Muerto.")?;
    press_button(&mut page, Some(dialog), "Aceptar")?;
    let entry = finished_entry(&mut page)?;
    let text = page.text(entry)?;
    holds(&text, &["En palabras sencillas", "Los detalles"]);
    page.no_errors()
}

/// Nothing in the dialogs reaches past a phone's sides, in the longer language, with a second
/// stress's fields shown too.
fn phone(site: &Site) -> Result<()> {
    let mut page = site.open(Setup { width: 360, height: 740, ..spanish() }.worksheet(capacitor_sheet()))?;
    page.find(None, "grid", Name::Any)?;
    for (item, title) in [
        ("Pruebas de vida acelerada…", "Pruebas de vida acelerada"),
        ("Regresión con datos de vida…", "Regresión con datos de vida"),
        ("Análisis probit…", "Análisis probit"),
    ] {
        let dialog = open_dialog(&mut page, &["Estadísticas", "Confiabilidad/Supervivencia", item], title)?;
        if item.starts_with("Pruebas") {
            pick(&mut page, dialog, "Segundo esfuerzo", "1")?;
        }
        let over = page.eval(
            "(() => { const body = document.querySelector('dialog[open] .dialog__body'); \
             return [document.documentElement.scrollWidth <= 360, body.scrollWidth - body.clientWidth, \
             [...body.querySelectorAll('button, select, input, fieldset, textarea')].filter((el) => el.getBoundingClientRect().right > 361).map((el) => el.outerHTML.slice(0, 100))]; })()",
        )?;
        assert_eq!(over, json!([true, 0, []]), "{title}");
        page.press("Escape")?;
        page.wait_eq(json!(0), |page| page.eval("document.querySelectorAll('dialog[open]').length"))?;
    }
    page.no_errors()
}
