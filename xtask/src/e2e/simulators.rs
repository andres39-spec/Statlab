//! Help › Simulators (P10) in the app: the three guided exercises of the Learn articles done as a
//! person does them, on the real engine, in Spanish too, and what the panel does with focus, undo, a
//! reload and a phone. xtask's `simulators` test holds the same numbers to the models.

use serde_json::json;

use super::{
    El, Name, Page, Site, Test, cell, column, entries, finished_entry, last_call, last_entry, mx, open_dialog, press_button, type_into,
    wait_column,
};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("simulators: samples the line until the chart signals, stops it and reads the truth", line),
    ("simulators: measures a gage study, runs it and compares it with the truth", gauge),
    ("simulators: shoots a design, analyzes it and hits the target", catapult),
    ("simulators: speaks Spanish, with a decimal comma", spanish),
    ("simulators: keeps a run across a reload, and gives focus back", keeps),
    ("simulators: fits a phone, with targets a finger can hit", phone),
];

fn open(page: &mut Page) -> Result<El> {
    page.menu(&["Help", "Simulators"])?;
    page.find(None, "complementary", Name::Is("Simulators"))
}

fn choose(page: &mut Page, panel: El, simulator: &str) -> Result<()> {
    press_button(page, Some(panel), simulator)?;
    let button = page.find(Some(panel), "button", Name::Is(simulator))?;
    page.wait_eq(Some("true".to_owned()), |page| page.attr(button, "aria-pressed"))
}

fn pick(page: &mut Page, root: El, name: &str, value: &str) -> Result<()> {
    let list = page.find(Some(root), "combobox", Name::Is(name))?;
    page.select(list, value)
}

fn wait_said(page: &mut Page, root: El, part: &str) -> Result<()> {
    page.wait_for(&format!("the panel to say {part:?}"), |page| Ok(page.text(root)?.contains(part)))
}

fn start_line(page: &mut Page, panel: El, seed: &str, level: &str) -> Result<()> {
    type_into(page, panel, "Process number (seed)", seed)?;
    pick(page, panel, "Level", level)?;
    press_button(page, Some(panel), "Start")
}

fn line(site: &Site) -> Result<()> {
    let mut page = site.open(mx())?;
    let tall = page.eval("document.documentElement.scrollHeight")?;
    let panel = open(&mut page)?;
    // No process number that is not a whole number above 0.
    type_into(&mut page, panel, "Process number (seed)", "0")?;
    let start = page.find(Some(panel), "button", Name::Is("Start"))?;
    page.wait_eq(json!(true), |page| page.prop(start, "disabled"))?;
    start_line(&mut page, panel, "51", "medium")?;
    let next = page.find(Some(panel), "button", Name::Is("Next sample"))?;
    page.wait_for("focus on the first thing to do", |page| page.focused(next))?;
    for sample in [5, 10, 15, 20, 25] {
        press_button(&mut page, Some(panel), "Next 5 samples")?;
        wait_said(&mut page, panel, &format!("Samples up to {sample}"))?;
    }
    wait_column(&mut page, 0, &["1", "1", "1", "1", "1", "2"])?;
    // The panel's own step opens the chart's dialog; the samples' column gives the subgroups.
    press_button(&mut page, Some(panel), "Xbar-R chart…")?;
    let dialog = page.find(None, "dialog", Name::Starts("Xbar-R"))?;
    let data = page.find(Some(dialog), "listbox", Name::Any)?;
    page.pick_options(data, &["C1 Sample", "C2 Shaft"], false)?;
    page.pick_options(data, &["C3 Diameter"], true)?;
    let ids = page.find(Some(dialog), "radio", Name::Is("Subgroup IDs in a column"))?;
    page.click(ids)?;
    pick(&mut page, dialog, "ID column", "0")?;
    type_into(&mut page, dialog, "Mean", "20")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let chart = finished_entry(&mut page)?;
    page.wait_for("the chart", |page| Ok(page.text(chart)?.contains("Diameter")))?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.control-charts.subgroups.xbar-r");

    // Three more samples: the chart follows them, and the 28th is beyond the upper limit.
    for sample in [26, 27, 28] {
        press_button(&mut page, Some(panel), "Next sample")?;
        wait_said(&mut page, panel, &format!("Sample {sample}"))?;
    }
    wait_said(&mut page, panel, "20.0108")?;
    page.wait_for("the chart to follow", |page| Ok(page.text(chart)?.contains("1 point fails a test for special causes: 28 (test 1)")))?;
    // A long panel scrolls inside its own frame, not the page.
    assert_eq!(page.eval("document.documentElement.scrollHeight")?, tall);
    press_button(&mut page, Some(panel), "Stop and look for a cause")?;
    wait_said(&mut page, panel, "You found it: the insert's edge was chipped.")?;
    press_button(&mut page, Some(panel), "End and show the truth")?;
    let truth = page.heading(Some(panel), 3, Name::Is("What really happened"))?;
    page.wait_for("focus on the truth", |page| page.focused(truth))?;
    wait_said(&mut page, panel, "At shaft 541 the insert chipped")?;
    wait_said(&mut page, panel, "You stopped after 20 of those shafts, 1 of them bad.")?;
    assert_eq!(page.prop(next, "disabled")?, true, "the run is over");
    page.no_errors()
}

fn gauge(site: &Site) -> Result<()> {
    let mut page = site.open(mx())?;
    let panel = open(&mut page)?;
    choose(&mut page, panel, "Gauge")?;
    type_into(&mut page, panel, "Process number (seed)", "14")?;
    // One trial cannot show how the gauge repeats.
    type_into(&mut page, panel, "Times each", "1")?;
    let measure = page.find(Some(panel), "button", Name::Is("Measure"))?;
    page.wait_eq(json!(true), |page| page.prop(measure, "disabled"))?;
    type_into(&mut page, panel, "Times each", "3")?;
    page.wait_eq(json!(false), |page| page.prop(measure, "disabled"))?;
    page.click(measure)?;
    wait_said(&mut page, panel, "90 readings taken.")?;
    wait_column(&mut page, 3, &["25.004", "25.025", "24.99", "25.021"])?;

    press_button(&mut page, Some(panel), "Gage R&R (crossed)…")?;
    let dialog = page.find(None, "dialog", Name::Is("Gage R&R (crossed)"))?;
    pick(&mut page, dialog, "Measurement data", "3")?;
    pick(&mut page, dialog, "Parts", "0")?;
    pick(&mut page, dialog, "Operators (optional)", "1")?;
    type_into(&mut page, dialog, "Lower specification limit", "24.94")?;
    type_into(&mut page, dialog, "Upper specification limit", "25.06")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let text = page.text(entry)?;
    for expected in ["32.94", "27.97", "16.29", "28.63"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }

    // The truth compares the learner's own study, worked out again from the columns.
    press_button(&mut page, Some(panel), "End and show the truth")?;
    wait_said(&mut page, panel, "Your study says the gauge's own scatter is 32.9 percent")?;
    wait_said(&mut page, panel, "The truth for these pins and people is 32.3 percent.")?;
    wait_said(&mut page, panel, "Bruno reads 0.008 mm higher")?;
    let truth = page.heading(Some(panel), 3, Name::Is("What really happened"))?;
    page.wait_for("focus on the truth", |page| page.focused(truth))?;
    page.no_errors()
}

fn catapult(site: &Site) -> Result<()> {
    let mut page = site.open(mx())?;
    let panel = open(&mut page)?;
    choose(&mut page, panel, "Catapult")?;
    type_into(&mut page, panel, "Process number (seed)", "3")?;
    press_button(&mut page, Some(panel), "Start")?;
    wait_said(&mut page, panel, "The target is at 240 cm")?;
    // A setting out of its range says so, and nothing is shot.
    type_into(&mut page, panel, "Pull angle", "190")?;
    press_button(&mut page, Some(panel), "Shoot once")?;
    let alert = page.find(Some(panel), "alert", Name::Any)?;
    assert!(page.text(alert)?.contains("150"), "{}", page.text(alert)?);
    wait_said(&mut page, panel, "0 shots taken.")?;
    type_into(&mut page, panel, "Pull angle", "165")?;

    let dialog =
        open_dialog(&mut page, &["Stat", "DOE", "Factorial design", "Create 2-level factorial design"], "Create 2-level factorial design")?;
    for (i, (name, low, high)) in
        [("Pull angle", "155", "175"), ("Band tension", "6", "10"), ("Cup position", "22", "28")].iter().enumerate()
    {
        for (part, text) in [("name", name), ("low", low), ("high", high)] {
            type_into(&mut page, dialog, &format!("Factor {}: {part}", i + 1), text)?;
        }
    }
    type_into(&mut page, dialog, "Center points per block", "3")?;
    type_into(&mut page, dialog, "Seed", "1")?;
    press_button(&mut page, Some(dialog), "OK")?;

    // The columns named as the settings are chosen for the learner.
    wait_said(&mut page, panel, "11 of 11 runs left to shoot.")?;
    press_button(&mut page, Some(panel), "Shoot the next run")?;
    wait_said(&mut page, panel, "Shot 1: 122 cm.")?;
    wait_said(&mut page, panel, "10 of 11 runs left to shoot.")?;
    // Closed halfway and opened again, the design goes on where it was.
    page.press("Escape")?;
    let panel = open(&mut page)?;
    wait_said(&mut page, panel, "10 of 11 runs left to shoot.")?;
    press_button(&mut page, Some(panel), "Shoot every run left")?;
    wait_said(&mut page, panel, "All 11 runs are shot: their distances are in the column Distance.")?;
    wait_column(&mut page, 7, &["122", "212", "224", "183", "240", "243", "336", "174", "172", "220", "236"])?;

    press_button(&mut page, Some(panel), "Analyze factorial design…")?;
    let dialog = page.find(None, "dialog", Name::Is("Analyze factorial design"))?;
    pick(&mut page, dialog, "Response (Y)", "7")?;
    let factors = page.find(Some(dialog), "listbox", Name::Is("Factors"))?;
    page.pick_options(factors, &["C5 Pull angle", "C6 Band tension", "C7 Cup position"], true)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let text = page.text(entry)?;
    for expected in ["74.5", "65.5", "99.51", "6.99206"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }

    for (name, text) in [("Pull angle", "159.5"), ("Band tension", "9.2"), ("Cup position", "27.3")] {
        type_into(&mut page, panel, name, text)?;
    }
    press_button(&mut page, Some(panel), "Shoot 5 at the target")?;
    wait_said(&mut page, panel, "Shots 12 to 16: 245, 240, 241, 234, 235 cm.")?;
    // These go into columns of their own, after the design's.
    wait_column(&mut page, 8, &["12", "13", "14", "15", "16"])?;
    press_button(&mut page, Some(panel), "End and show the truth")?;
    wait_said(&mut page, panel, "landed at 239 cm on average, and the target was at 240 cm: 5 of them hit it.")?;
    page.no_errors()
}

fn spanish(site: &Site) -> Result<()> {
    let mut page = site.open(super::Setup::default().locale("es-ES").store("statlab.lang", "es"))?;
    page.menu(&["Ayuda", "Simuladores"])?;
    let panel = page.find(None, "complementary", Name::Is("Simuladores"))?;
    press_button(&mut page, Some(panel), "Instrumento de medición")?;
    type_into(&mut page, panel, "Número de proceso (semilla)", "14")?;
    let masters = page.find(Some(panel), "radio", Name::Starts("Pernos patrón"))?;
    page.click(masters)?;
    press_button(&mut page, Some(panel), "Medir")?;
    wait_said(&mut page, panel, "50 lecturas tomadas.")?;
    press_button(&mut page, Some(panel), "Terminar y mostrar la verdad")?;
    wait_said(&mut page, panel, "Tus lecturas ponen el error promedio en 0,0032 mm, y la verdad es 0,0042 mm.")?;

    press_button(&mut page, Some(panel), "Línea de maquinado")?;
    type_into(&mut page, panel, "Número de proceso (semilla)", "51")?;
    press_button(&mut page, Some(panel), "Empezar")?;
    type_into(&mut page, panel, "Mover el ajuste (mm)", "-0,004")?;
    press_button(&mut page, Some(panel), "Mover")?;
    wait_said(&mut page, panel, "-0,004")?;
    press_button(&mut page, Some(panel), "Siguiente muestra")?;
    wait_said(&mut page, panel, "Muestra 1")?;
    let log = last_entry(&mut page)?;
    assert!(log.contains("51") && log.contains("Diámetro"), "{log}");
    page.no_errors()
}

fn keeps(site: &Site) -> Result<()> {
    let mut page = site.open(mx())?;
    let panel = open(&mut page)?;
    let first = page.find(Some(panel), "button", Name::Is("Machining line"))?;
    page.wait_for("focus in the panel", |page| page.focused(first))?;
    start_line(&mut page, panel, "7", "easy")?;
    press_button(&mut page, Some(panel), "Next sample")?;
    wait_said(&mut page, panel, "Sample 1")?;
    press_button(&mut page, Some(panel), "Next sample")?;
    wait_said(&mut page, panel, "Sample 2")?;
    let sizes = column(&mut page, 2, 10)?;
    // Each press is one step to undo, and the next sample writes back what was undone.
    page.press("Control+z")?;
    page.wait_eq(String::new(), |page| cell(page, 5, 2))?;
    press_button(&mut page, Some(panel), "Next sample")?;
    page.wait_eq("3".to_owned(), |page| cell(page, 10, 0))?;
    assert_eq!(column(&mut page, 2, 10)?, sizes);
    let written = entries(&mut page)?.len();

    // Another visit: the same lathe, where it was left.
    page.wait_for("autosave", |page| Ok(super::stored(page, "worksheet")?.contains("Diameter")))?;
    page.reload()?;
    page.wait_eq("1".to_owned(), |page| cell(page, 0, 0))?;
    let panel = open(&mut page)?;
    press_button(&mut page, Some(panel), "Next sample")?;
    wait_said(&mut page, panel, "Sample 4")?;
    page.wait_eq("4".to_owned(), |page| cell(page, 15, 0))?;
    assert_eq!(entries(&mut page)?.len(), written, "it writes into the same columns, so it says nothing new");

    // Escape closes it. The super calculator takes its place, and the other way round.
    page.press("Escape")?;
    page.wait_for("the panel to close", |page| Ok(page.query(None, "complementary", Name::Is("Simulators"))?.is_none()))?;
    open(&mut page)?;
    page.menu(&["Calc", "Super calculator"])?;
    let pad = page.find(None, "complementary", Name::Is("Super calculator"))?;
    let input = page.find(Some(pad), "textbox", Name::Is("Expression"))?;
    page.wait_for("focus in the calculator", |page| page.focused(input))?;
    assert!(page.query(None, "complementary", Name::Is("Simulators"))?.is_none());
    page.no_errors()
}

fn phone(site: &Site) -> Result<()> {
    let mut page = site.open(super::Setup { width: 360, height: 740, ..mx() })?;
    let panel = open(&mut page)?;
    for (simulator, start) in [("Machining line", "Start"), ("Gauge", "Measure"), ("Catapult", "Start")] {
        choose(&mut page, panel, simulator)?;
        for when in ["before", "after"] {
            let found = page.eval(TOO_SMALL)?;
            assert_eq!(found, json!([false, []]), "{simulator}, {when} it starts");
            if when == "before" {
                press_button(&mut page, Some(panel), start)?;
                page.find(Some(panel), "button", Name::Is("End and show the truth"))?;
            }
        }
    }
    page.no_errors()
}

/// Whether the page scrolls sideways, and the panel's buttons and fields under 44 pixels high.
const TOO_SMALL: &str = "(() => {
    const small = [...document.querySelectorAll('.simpane button, .simpane select, .simpane input:not([type=checkbox]):not([type=radio])')]
        .filter((el) => el.getBoundingClientRect().height < 43.5)
        .map((el) => `${el.tagName} ${el.textContent || el.id} ${el.getBoundingClientRect().height}`);
    return [document.documentElement.scrollWidth > window.innerWidth, small];
})()";
