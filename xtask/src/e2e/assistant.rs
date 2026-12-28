//! The Assistant menu (P10) in the app, run in the engine's worker: the questions one at a time with
//! the way back, by the mouse and by the keyboard alone, what is wrong with the columns said before
//! anything runs, and the analysis with its report card beside it.

use serde_json::json;

use super::{El, Name, Page, Setup, Site, Test, cell, entries, mx, open_dialog, press_button, requests, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("assistant: the questions lead to a 2-sample t with its report card", compares_two_machines),
    ("assistant: the report card follows the result its settings change, and Undo puts both back", card_follows),
    ("assistant: the keyboard alone goes through the questions and back", by_keyboard),
    ("assistant: says what is wrong with the columns before it runs", says_what_is_wrong),
    ("assistant: a process against its limits gets its report card on a narrow screen in Spanish", capability_on_a_phone),
    ("assistant: planning an experiment opens the design's own dialog", opens_the_design),
    ("assistant: someone who does not know where to start gets the file for an AI, on a phone in Spanish too", where_to_start),
];

const COMPARE: &str = "Compare with a target, two groups or more";

fn two_machines() -> serde_json::Value {
    let first = [20.1, 19.6, 20.4, 19.9, 20.7, 19.3, 20.0, 20.5, 19.8, 20.2, 19.5, 20.3];
    let second = [21.0, 21.6, 20.6, 21.3, 20.9, 21.8, 21.2, 20.7, 21.5, 21.1, 21.4, 20.8];
    json!([
        { "name": "Machine 1", "type": "numeric", "values": first },
        { "name": "Machine 2", "type": "numeric", "values": second },
        { "name": "Verdict", "type": "text", "values": ["ok", "ok", "bad", "ok", "ok", "ok", "bad", "ok", "ok", "ok", "ok", "ok"] },
    ])
}

fn open(site: &Site, setup: Setup, first: &str) -> Result<Page> {
    let mut page = site.open(setup)?;
    page.wait_eq(first.to_owned(), |page| cell(page, 0, 0))?;
    Ok(page)
}

/// Choose the answer that starts so and go on.
fn answer(page: &mut Page, dialog: El, label: &str) -> Result<()> {
    let radio = page.find(Some(dialog), "radio", Name::Starts(label))?;
    page.click(radio)?;
    press_button(page, Some(dialog), "Next")
}

fn progress(page: &mut Page, dialog: El) -> Result<String> {
    let line = page.css_one(Some(dialog), ".assistant__progress")?.ok_or("no progress")?;
    page.text(line)
}

/// Choose a column of a list by its name.
fn choose(page: &mut Page, dialog: El, list: &str, text: &str) -> Result<()> {
    let list = page.find(Some(dialog), "combobox", Name::Is(list))?;
    let value = page.call(
        list,
        "function (text) { return [...this.options].find((option) => option.text.endsWith(` ${text}`))?.value }",
        &[json!(text)],
    )?;
    page.select(list, value.as_str().ok_or_else(|| format!("no option {text}"))?)
}

/// The analysis and its card, once both have finished.
fn both(page: &mut Page) -> Result<(String, String)> {
    page.wait_for("the analysis and its report card", |page| {
        let found = entries(page)?;
        for entry in &found {
            if page.attr(*entry, "aria-busy")?.as_deref() == Some("true") {
                return Ok(false);
            }
        }
        Ok(found.len() == 2)
    })?;
    let found = entries(page)?;
    Ok((page.text(found[0])?, page.text(found[1])?))
}

fn compares_two_machines(site: &Site) -> Result<()> {
    let mut page = open(site, mx().worksheet(two_machines()), "20.1")?;
    let dialog = open_dialog(&mut page, &["Assistant", "Compare with a target"], COMPARE)?;
    assert!(progress(&mut page, dialog)?.starts_with("Question 1 of up to "));
    // Nothing is chosen for the person: Next waits for an answer.
    let next = page.find(Some(dialog), "button", Name::Is("Next"))?;
    assert_eq!(page.prop(next, "disabled")?, json!(true));
    let text = page.text(dialog)?;
    assert!(text.contains("Choose an answer to go on.") && !text.contains("Something is missing"), "{text}");
    answer(&mut page, dialog, "An average")?;
    answer(&mut page, dialog, "Another group")?;
    // Back shows the answer given, still marked.
    page.wait_for("the third question", |page| Ok(page.text(dialog)?.contains("Were the same items measured both times?")))?;
    press_button(&mut page, Some(dialog), "Back")?;
    let given = page.find(Some(dialog), "radio", Name::Starts("Another group"))?;
    assert_eq!(page.prop(given, "checked")?, json!(true));
    press_button(&mut page, Some(dialog), "Next")?;
    answer(&mut page, dialog, "No, different items")?;
    answer(&mut page, dialog, "One column for each group")?;
    page.wait_for("the data step", |page| Ok(page.text(dialog)?.contains("StatLab suggests: 2-sample t")))?;
    // The two number columns are offered already chosen.
    type_into(&mut page, dialog, "The smallest difference that would matter to you", "1")?;
    press_button(&mut page, Some(dialog), "Run with a report card")?;
    let (analysis, card) = both(&mut page)?;
    assert!(analysis.contains("Machine 1") && analysis.contains("Machine 2"), "{analysis}");
    assert!(card.contains("Good"), "{card}");
    assert!(analysis.starts_with("2-sample t") && card.starts_with("Report card"), "{card}");
    assert!(card.contains("In plain words") && card.contains("The details"), "{card}");
    let sent = requests(&mut page)?;
    let commands: Vec<&str> = sent.iter().filter_map(|request| request["call"]["command"].as_str()).collect();
    assert_eq!(commands, ["stat.basic.two-t", "assistant.tests"]);
    assert_eq!(sent[1]["call"]["input"]["options"]["difference"], 1.0);
    assert!(page.all(None, "dialog", Name::Any)?.is_empty());
    page.no_errors()
}

fn card_follows(site: &Site) -> Result<()> {
    let mut page = open(site, mx().worksheet(two_machines()), "20.1")?;
    let dialog = open_dialog(&mut page, &["Assistant", "Compare with a target"], COMPARE)?;
    answer(&mut page, dialog, "An average")?;
    answer(&mut page, dialog, "Another group")?;
    answer(&mut page, dialog, "No, different items")?;
    answer(&mut page, dialog, "One column for each group")?;
    press_button(&mut page, Some(dialog), "Run with a report card")?;
    let (first, card) = both(&mut page)?;
    let result = entries(&mut page)?[0];
    press_button(&mut page, Some(result), "Edit settings…")?;
    let dialog = page.find(None, "dialog", Name::Is("2-sample t"))?;
    let equal = page.find(Some(dialog), "checkbox", Name::Starts("Assume equal variances"))?;
    page.click(equal)?;
    press_button(&mut page, Some(dialog), "Update result")?;
    page.wait_eq(4, |page| Ok(requests(page)?.len()))?;
    both(&mut page)?;
    // The card checks the test as it now is, pooled, and not the one it first stood beside.
    let sent = requests(&mut page)?;
    let commands: Vec<&str> = sent.iter().filter_map(|request| request["call"]["command"].as_str()).collect();
    assert_eq!(commands[2..], ["assistant.tests", "stat.basic.two-t"]);
    assert_eq!(sent[2]["call"]["input"]["sections"]["analysis"]["input"], sent[3]["call"]["input"]);
    assert_ne!(sent[1]["call"]["input"]["sections"]["analysis"]["input"], sent[3]["call"]["input"]);
    let pane = page.css_one(None, ".output__undo")?.ok_or("no Undo")?;
    press_button(&mut page, Some(pane), "Undo")?;
    page.wait_for("both as they were", |page| Ok(both(page)? == (first.clone(), card.clone())))?;
    page.no_errors()
}

fn by_keyboard(site: &Site) -> Result<()> {
    let mut page = open(site, mx().worksheet(two_machines()), "20.1")?;
    let dialog = open_dialog(&mut page, &["Assistant", "Compare with a target"], COMPARE)?;
    // The dialog gives focus to the first answer; Space marks it, arrows move, Enter goes on.
    let first = page.find(Some(dialog), "radio", Name::Starts("An average"))?;
    page.wait_eq(true, |page| page.focused(first))?;
    page.press(" ")?;
    page.wait_eq(json!(true), |page| page.prop(first, "checked"))?;
    page.press("Enter")?;
    let target = page.find(Some(dialog), "radio", Name::Starts("A target or a known value"))?;
    page.wait_eq(true, |page| page.focused(target))?;
    page.press("ArrowDown")?;
    let group = page.find(Some(dialog), "radio", Name::Starts("Another group"))?;
    page.wait_eq(json!(true), |page| page.prop(group, "checked"))?;
    page.press("Enter")?;
    let same = page.find(Some(dialog), "radio", Name::Starts("Yes, the same items"))?;
    page.wait_eq(true, |page| page.focused(same))?;
    // Back by the keyboard: focus lands on the answer given before.
    page.press("Shift+Tab")?;
    page.press("Enter")?;
    let group = page.find(Some(dialog), "radio", Name::Starts("Another group"))?;
    page.wait_eq(true, |page| page.focused(group))?;
    page.press("ArrowUp")?;
    page.press("Enter")?;
    // The analysis: its heading takes focus, so a screen reader reads what is suggested.
    let heading = page.heading(Some(dialog), 3, Name::Is("StatLab suggests: 1-sample t"))?;
    page.wait_eq(true, |page| page.focused(heading))?;
    page.press("Escape")?;
    page.wait_eq(0, |page| Ok(page.all(None, "dialog", Name::Any)?.len()))?;
    page.no_errors()
}

fn says_what_is_wrong(site: &Site) -> Result<()> {
    let mut page = open(site, mx().worksheet(two_machines()), "20.1")?;
    let dialog = open_dialog(&mut page, &["Assistant", "Compare with a target"], COMPARE)?;
    answer(&mut page, dialog, "An average")?;
    answer(&mut page, dialog, "Another group")?;
    answer(&mut page, dialog, "No, different items")?;
    answer(&mut page, dialog, "One column for each group")?;
    let run = page.find(Some(dialog), "button", Name::Is("Run with a report card"))?;
    page.wait_eq(json!(false), |page| page.prop(run, "disabled"))?;
    choose(&mut page, dialog, "The second group's column", "Verdict")?;
    page.wait_eq(json!(true), |page| page.prop(run, "disabled"))?;
    let text = page.text(dialog)?;
    assert!(text.contains("Verdict holds text, and this needs numbers"), "{text}");
    choose(&mut page, dialog, "The second group's column", "Machine 1")?;
    page.wait_for("the column chosen twice", |page| Ok(page.text(dialog)?.contains("Machine 1 is already chosen in another place")))?;
    choose(&mut page, dialog, "The second group's column", "Machine 2")?;
    type_into(&mut page, dialog, "The smallest difference that would matter to you", "about one")?;
    page.wait_for("the text that is no number", |page| Ok(page.text(dialog)?.contains("Type a number.")))?;
    assert_eq!(page.prop(run, "disabled")?, json!(true));
    type_into(&mut page, dialog, "The smallest difference that would matter to you", "")?;
    page.wait_eq(json!(false), |page| page.prop(run, "disabled"))?;
    assert!(requests(&mut page)?.is_empty());
    page.no_errors()
}

fn capability_on_a_phone(site: &Site) -> Result<()> {
    let values: Vec<f64> = (0..60).map(|i| 25.0 + f64::from((i * 37) % 23 - 11) / 1000.0).collect();
    let mut setup = Setup::default().locale("es-MX").store("statlab.lang", "es");
    (setup.width, setup.height) = (360, 740);
    let mut page = site.open(setup.worksheet(json!([{ "name": "Diámetro", "type": "numeric", "values": values }])))?;
    page.wait_for("the stored worksheet", |page| {
        Ok(page.eval("document.querySelector('[data-row=\"0\"][data-col=\"0\"]')?.textContent")? == json!("24.989"))
    })?;
    page.menu(&["Asistente", "Comprobar si un proceso cumple"])?;
    let dialog = page.find(None, "dialog", Name::Any)?;
    for label in ["Una medida", "Una a la vez", "En el centro"] {
        let radio = page.find(Some(dialog), "radio", Name::Starts(label))?;
        page.click(radio)?;
        // Nothing sticks out sideways at 360 pixels, and each answer is big enough for a finger.
        let wide = page.call(dialog, "function () { return this.scrollWidth - this.clientWidth }", &[])?;
        assert!(wide.as_f64().is_some_and(|wide| wide <= 1.0), "{label}: {wide} px too wide");
        let tall = page.call(radio, "function () { return this.closest('label').getBoundingClientRect().height }", &[])?;
        assert!(tall.as_f64().is_some_and(|tall| tall >= 44.0), "{label}: {tall} px tall");
        press_button(&mut page, Some(dialog), "Siguiente")?;
    }
    type_into(&mut page, dialog, "El valor más bajo permitido", "24.98")?;
    type_into(&mut page, dialog, "El valor más alto permitido", "25.02")?;
    press_button(&mut page, Some(dialog), "Ejecutar con boleta de revisión")?;
    let (analysis, card) = both(&mut page)?;
    assert!(analysis.contains("Diámetro"), "{analysis}");
    assert!(card.contains("Cuidado") && card.contains("En palabras sencillas"), "{card}");
    page.no_errors()
}

fn opens_the_design(site: &Site) -> Result<()> {
    let mut page = open(site, mx().worksheet(two_machines()), "20.1")?;
    page.menu(&["Assistant", "Plan and analyze an experiment"])?;
    let dialog = page.find(None, "dialog", Name::Any)?;
    answer(&mut page, dialog, "Not yet, I am planning it")?;
    answer(&mut page, dialog, "To find the few settings")?;
    press_button(&mut page, Some(dialog), "Open it")?;
    page.find(None, "dialog", Name::Is("Create Plackett-Burman design"))?;
    page.no_errors()
}

/// The first choice of the menu says what to do with an AI and downloads the file that teaches it.
fn where_to_start(site: &Site) -> Result<()> {
    for (menu, choice, step, button, file, title) in [
        (
            "Assistant",
            "Don’t know where to start?",
            "Bring back what it writes",
            "Download",
            "statlab-for-ai-assistants.md",
            "# StatLab for AI assistants",
        ),
        (
            "Asistente",
            "¿No sabes por dónde empezar?",
            "Trae lo que escriba",
            "Descargar",
            "statlab-para-asistentes-de-ia.md",
            "# StatLab para asistentes de IA",
        ),
    ] {
        let spanish = menu == "Asistente";
        let mut setup = Setup::default();
        if spanish {
            setup = setup.locale("es-MX").store("statlab.lang", "es");
            (setup.width, setup.height) = (360, 740);
        }
        let mut page = site.open(setup)?;
        page.menu(&[menu, choice])?;
        let dialog = page.find(None, "dialog", Name::Is(choice))?;
        let steps = page.all(Some(dialog), "listitem", Name::Any)?;
        let steps = page.texts(&steps)?;
        assert_eq!(steps.len(), 3, "{steps:?}");
        assert!(steps[2].contains(step), "{steps:?}");
        let wide = page.call(dialog, "function () { return this.scrollWidth - this.clientWidth }", &[])?;
        assert!(wide.as_f64().is_some_and(|wide| wide <= 1.0), "{menu}: {wide} px too wide");
        // The window opens at its top, with the first step in view.
        let top = page.css_one(Some(dialog), ".tool__steps li")?.ok_or("no steps")?;
        let shown = page.call(top, "function () { const at = this.getBoundingClientRect(); const seen = document.elementFromPoint(at.left + 5, at.top + 5); return this === seen || this.contains(seen) }", &[])?;
        assert_eq!(shown, json!(true), "{menu}: the first step is out of view");
        press_button(&mut page, Some(dialog), button)?;
        let (name, bytes) = page.download()?;
        assert_eq!(name, file);
        assert!(String::from_utf8_lossy(&bytes).starts_with(title));
        page.no_errors()?;
    }
    Ok(())
}
