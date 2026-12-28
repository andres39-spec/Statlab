//! The dialog frame, the guide and Help › Examples (v1's src/app/dialog.test.ts,
//! src/guide/GuideDialog.test.ts and src/examples/ExamplesDialog.test.ts).

use super::{Name, Page, Setup, Site, Test};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("dialogs: are labelled modal dialogs, one at a time, that leave nothing behind", one_at_a_time),
    ("dialogs: give focus back to where it was when they close", focus_back),
    ("dialogs: close on Escape", close_on_escape),
    ("dialogs: start in their first field when asked, with a footer only when they have one", first_field_and_footer),
    ("guide: opens with a table of contents and the full text", guide_contents),
    ("guide: moves focus to a section chosen in the table of contents", guide_moves_focus),
    ("guide: opens at the shortcuts, in Spanish when the interface is", guide_in_spanish),
    ("guide: scrolls to the section the Help menu asked for", guide_scrolls),
    ("guide: closes with the close button", guide_closes),
    ("examples: lists the finished projects with their reports", examples_listed),
    ("examples: opens an example as a project", example_opens),
    ("examples: says so when an example can't be downloaded", example_missing),
    ("examples: offers the Spanish files in Spanish", examples_in_spanish),
];

fn dialog_count(page: &mut Page) -> Result<usize> {
    Ok(page.css(None, "dialog")?.len())
}

fn close_button(page: &mut Page, dialog: super::El) -> Result<super::El> {
    page.css_one(Some(dialog), ".dialog__close")?.ok_or_else(|| "no close button".to_owned())
}

fn one_at_a_time(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    page.menu(&["Help", "Examples"])?;
    let dialog = page.find(None, "dialog", Name::Is("Examples"))?;
    assert_eq!(page.prop(dialog, "open")?, true);
    assert_eq!(dialog_count(&mut page)?, 1);
    let close = close_button(&mut page, dialog)?;
    page.click(close)?;
    page.wait_eq(0, dialog_count)?;
    assert!(page.query(None, "dialog", Name::Any)?.is_none());
    page.no_errors()
}

fn focus_back(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    // Outside a modal dialog, the page is out of reach while it is open.
    let opener = page.find(None, "menuitem", Name::Is("File"))?;
    page.menu(&["File", "Project details"])?;
    let dialog = page.find(None, "dialog", Name::Is("Project details"))?;
    let close = close_button(&mut page, dialog)?;
    page.click(close)?;
    page.wait_eq(0, dialog_count)?;
    page.wait_for("focus on the File menu", |page| page.focused(opener))?;
    page.no_errors()
}

fn close_on_escape(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let help = page.find(None, "menuitem", Name::Is("Help"))?;
    page.menu(&["Help", "Examples"])?;
    page.find(None, "dialog", Name::Is("Examples"))?;
    page.press("Escape")?;
    page.wait_eq(0, dialog_count)?;
    page.wait_for("focus on the Help menu", |page| page.focused(help))?;
    page.no_errors()
}

fn first_field_and_footer(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    page.menu(&["File", "Project details"])?;
    let details = page.find(None, "dialog", Name::Is("Project details"))?;
    let first = page.all(Some(details), "textbox", Name::Any)?[0];
    page.wait_for("focus in the first field", |page| page.focused(first))?;
    let footer = page.css_one(Some(details), "footer")?.ok_or("no footer")?;
    assert_eq!(page.prop(footer, "hidden")?, false);
    let close = close_button(&mut page, details)?;
    page.click(close)?;
    page.wait_eq(0, dialog_count)?;
    page.menu(&["Help", "How to use StatLab"])?;
    let guide = page.find(None, "dialog", Name::Starts("How to use StatLab"))?;
    let footer = page.css_one(Some(guide), "footer")?.ok_or("no footer")?;
    assert_eq!(page.prop(footer, "hidden")?, true);
    page.no_errors()
}

fn open_guide(page: &mut Page, item: &str) -> Result<super::El> {
    page.menu(&["Help", item])?;
    page.find(None, "dialog", Name::Starts("How to use StatLab"))
}

fn guide_contents(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default().locale("es-MX").store("statlab.lang", "en"))?;
    let dialog = open_guide(&mut page, "How to use StatLab")?;
    let toc = page.find(Some(dialog), "navigation", Name::Is("Contents"))?;
    let entries = page.names(Some(toc), "link")?;
    // Each entry's number comes before its name.
    assert!(entries.iter().any(|entry| entry.ends_with(" The worksheet")), "{entries:?}");
    assert!(entries.iter().any(|entry| entry.ends_with(" Keyboard shortcuts")), "{entries:?}");
    page.heading(Some(dialog), 2, Name::Is("Importing data"))?;
    page.heading(Some(dialog), 3, Name::Is("The import dialog"))?;
    page.no_errors()
}

fn guide_moves_focus(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let dialog = open_guide(&mut page, "How to use StatLab")?;
    let link = page.find(Some(dialog), "link", Name::Ends(" Saving your work"))?;
    page.click(link)?;
    let heading = page.heading(Some(dialog), 2, Name::Is("Saving your work"))?;
    page.wait_for("focus on the section", |page| page.focused(heading))?;
    page.no_errors()
}

fn guide_in_spanish(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let language = page.find(None, "combobox", Name::Is("Language"))?;
    page.select(language, "es")?;
    page.menu(&["Ayuda", "Atajos de teclado"])?;
    let dialog = page.find(None, "dialog", Name::Is("Cómo usar StatLab"))?;
    let heading = page.heading(Some(dialog), 2, Name::Is("Atajos de teclado"))?;
    assert_eq!(page.attr(heading, "id")?.as_deref(), Some("guide-shortcuts"));
    page.find(Some(dialog), "cell", Name::Is("Guardar proyecto"))?;
    page.no_errors()
}

fn guide_scrolls(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let dialog = open_guide(&mut page, "Keyboard shortcuts")?;
    let heading = page.heading(Some(dialog), 2, Name::Is("Keyboard shortcuts"))?;
    // The section's heading is at the top of the guide's scrolled area, not below it.
    page.wait_for("the shortcuts in view", |page| {
        let inside = page.call(
            heading,
            "function(){const box=this.getBoundingClientRect();let area=this.parentElement;\
             while(area&&area.scrollHeight<=area.clientHeight)area=area.parentElement;\
             if(!area)return false;const view=area.getBoundingClientRect();\
             return area.scrollTop>0&&box.top>=view.top-1&&box.top<view.top+view.height/2}",
            &[],
        )?;
        Ok(inside == true)
    })?;
    page.no_errors()
}

fn guide_closes(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let dialog = open_guide(&mut page, "About StatLab")?;
    let link = page.find(Some(dialog), "link", Name::Is("github.com/andres39-spec/Statlab"))?;
    assert_eq!(page.attr(link, "target")?.as_deref(), Some("_blank"));
    let close = page.find(Some(dialog), "button", Name::Is("Close"))?;
    page.click(close)?;
    page.wait_eq(0, dialog_count)?;
    page.no_errors()
}

fn open_examples(page: &mut Page) -> Result<super::El> {
    page.menu(&["Help", "Examples…"])?;
    page.find(None, "dialog", Name::Is("Examples"))
}

fn examples_listed(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let dialog = open_examples(&mut page)?;
    let items = page.all(Some(dialog), "listitem", Name::Any)?;
    let mut titles = Vec::new();
    for item in &items {
        let heading = page.css_one(Some(*item), "h3")?.ok_or("no heading")?;
        titles.push(page.text(heading)?);
    }
    assert_eq!(
        titles,
        [
            "Shaft diameters on a CNC lathe",
            "Defects in an injection-molding cell",
            "Choosing a resin supplier in the lab",
            "Fill weights on a two-head filler",
            "Settings for a spot weld",
            "Noisy pumps: a dominant-cause search",
            "A coffee roastery’s demand and taste",
            "An uneven oxide film on wafers",
            "How long does an LED driver last?",
            "Which castings will leak?"
        ]
    );
    let pdf = page.find(Some(items[0]), "link", Name::Is("Report (PDF)"))?;
    assert_eq!(page.attr(pdf, "href")?.as_deref(), Some("/examples/en/shaft-diameters.pdf"));
    assert_eq!(page.attr(pdf, "download")?.as_deref(), Some("shaft-diameters.pdf"));
    let html = page.find(Some(items[0]), "link", Name::Is("Report (web page)"))?;
    assert_eq!(page.attr(html, "href")?.as_deref(), Some("/examples/en/shaft-diameters.html"));
    let text = page.text(items[0])?;
    assert!(text.contains("tools it uses"), "{text}");
    assert!(text.contains("Capability summary (normal)"), "{text}");
    // The files are there.
    for path in ["/examples/en/shaft-diameters.pdf", "/examples/en/shaft-diameters.html", "/examples/en/shaft-diameters.statlab"] {
        let status = page.eval(&format!("fetch('{path}').then((response) => response.status)"))?;
        assert_eq!(status, 200, "{path}");
    }
    page.no_errors()
}

fn example_opens(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let dialog = open_examples(&mut page)?;
    let first = page.all(Some(dialog), "listitem", Name::Any)?[0];
    let open = page.find(Some(first), "button", Name::Is("Open in StatLab"))?;
    page.click(open)?;
    page.wait_eq(0, dialog_count)?;
    let log = page.find(None, "log", Name::Is("Output"))?;
    page.wait_for("the example's notes", |page| Ok(page.text(log)?.contains("shaft-diameters.statlab")))?;
    let text = page.text(log)?;
    assert!(text.contains("CNC lathe"), "{text}");
    assert!(!super::cell(&mut page, 0, 0)?.is_empty());
    page.no_errors()
}

fn example_missing(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    page.refuse("resin-strength.statlab", 404)?;
    page.expected_errors.push("404".to_owned());
    let dialog = open_examples(&mut page)?;
    let third = page.all(Some(dialog), "listitem", Name::Any)?[2];
    let open = page.find(Some(third), "button", Name::Is("Open in StatLab"))?;
    page.click(open)?;
    let alert = page.find(Some(dialog), "alert", Name::Any)?;
    page.wait_for("the message", |page| Ok(page.text(alert)?.contains("couldn’t download this example (HTTP 404)")))?;
    for button in page.all(Some(dialog), "button", Name::Is("Open in StatLab"))? {
        assert_eq!(page.prop(button, "disabled")?, false);
    }
    page.no_errors()
}

fn examples_in_spanish(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default().store("statlab.lang", "es"))?;
    page.menu(&["Ayuda", "Ejemplos…"])?;
    let dialog = page.find(None, "dialog", Name::Is("Ejemplos"))?;
    let mut hrefs = Vec::new();
    for link in page.all(Some(dialog), "link", Name::Is("Reporte (PDF)"))? {
        hrefs.push(page.attr(link, "href")?.unwrap_or_default());
    }
    assert_eq!(
        hrefs,
        [
            "/examples/es/diametros-de-ejes.pdf",
            "/examples/es/defectos-de-moldeo.pdf",
            "/examples/es/resistencia-de-resina.pdf",
            "/examples/es/pesos-de-llenado.pdf",
            "/examples/es/soldadura-por-puntos.pdf",
            "/examples/es/ruido-de-bombas.pdf",
            "/examples/es/tostaduria-de-cafe.pdf",
            "/examples/es/pelicula-de-oxido.pdf",
            "/examples/es/pruebas-de-vida.pdf",
            "/examples/es/piezas-con-fuga.pdf"
        ]
    );
    page.no_errors()
}
