//! The menu bar (statlab-web's `ui/menubar.rs`) on the app's own menus: the WAI-ARIA menubar
//! pattern with the keyboard and the mouse, as v1's React menu bar behaved (v1's
//! src/app/menuBar.test.ts, which ran the Rust menu bar in jsdom).

use std::time::Duration;

use serde_json::json;

use super::{El, Name, Page, Setup, Site, Test};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("menu bar: is a single tab stop, on the first menu", single_tab_stop),
    ("menu bar: moves between closed menus with the arrow keys and wraps", arrows_wrap),
    ("menu bar: opens a menu with ArrowDown and skips separators", arrow_down_opens),
    ("menu bar: opens with Enter, and ArrowUp opens on the last item", enter_and_arrow_up),
    ("menu bar: opens a submenu with ArrowRight and closes it with ArrowLeft or Escape", submenus),
    ("menu bar: moves to the next or previous menu from inside a menu", next_and_previous),
    ("menu bar: chooses a command with Enter and gives focus back once its dialog closes", enter_chooses),
    ("menu bar: jumps to an item by its first letter", type_ahead),
    ("menu bar: closes when Tab moves focus out", tab_closes),
    ("menu bar: works with the mouse: click to open, hover to switch menus, click a command", mouse),
    ("menu bar: opens a submenu after resting on it, and closes on an outside click", rest_and_outside_click),
    ("menu bar: ignores a menu opening under a resting pointer", resting_pointer),
    ("menu bar: keeps a submenu open when the pointer crosses a sibling on the way into it", crossing_a_sibling),
    ("menu bar: clicking an open menu closes it", click_closes),
    ("menu bar: clicking an open submenu closes it until the pointer moves on", click_closes_submenu),
    ("menu bar: shows the shortcut of a working command, and no phase", shortcuts),
    ("menu bar: names every command plainly, since none waits for a phase", phases),
    ("menu bar: speaks the chosen language, menus included", spanish),
    ("menu bar: on a phone, a finger scrolls the open menu to its last command and never the page behind it", phone),
];

fn item(page: &mut Page, name: Name) -> Result<El> {
    page.find(None, "menuitem", name)
}

fn is_focused(page: &mut Page, name: Name) -> Result<bool> {
    let el = item(page, name)?;
    page.focused(el)
}

fn wait_focus(page: &mut Page, name: Name) -> Result<()> {
    let label = format!("{name:?}");
    page.wait_for(&format!("focus on {label}"), |page| is_focused(page, name))
}

fn expanded(page: &mut Page, name: Name) -> Result<Option<String>> {
    let el = item(page, name)?;
    page.attr(el, "aria-expanded")
}

fn menus(page: &mut Page) -> Result<usize> {
    Ok(page.all(None, "menu", Name::Any)?.len())
}

fn wait_closed(page: &mut Page) -> Result<()> {
    page.wait_eq(0, menus)
}

/// The app with focus on the menu bar's first menu, as Tab gives it.
fn focus_menubar(site: &Site) -> Result<Page> {
    let mut page = site.open(Setup::default())?;
    let file = item(&mut page, Name::Is("File"))?;
    page.call(file, "function(){this.focus()}", &[])?;
    Ok(page)
}

fn single_tab_stop(site: &Site) -> Result<()> {
    let mut page = focus_menubar(site)?;
    page.find(None, "menubar", Name::Is("Main menu"))?;
    let (file, data) = (item(&mut page, Name::Is("File"))?, item(&mut page, Name::Is("Data"))?);
    assert_eq!(page.attr(file, "tabindex")?.as_deref(), Some("0"));
    assert_eq!(page.attr(data, "tabindex")?.as_deref(), Some("-1"));
    page.press("Tab")?;
    let language = page.find(None, "combobox", Name::Is("Language"))?;
    page.wait_for("focus on the language", |page| page.focused(language))?;
    page.no_errors()
}

fn arrows_wrap(site: &Site) -> Result<()> {
    let mut page = focus_menubar(site)?;
    page.press("ArrowRight")?;
    wait_focus(&mut page, Name::Is("Data"))?;
    let data = item(&mut page, Name::Is("Data"))?;
    assert_eq!(page.attr(data, "tabindex")?.as_deref(), Some("0"));
    assert_eq!(menus(&mut page)?, 0);
    page.press("ArrowLeft")?;
    page.press("ArrowLeft")?;
    wait_focus(&mut page, Name::Is("Help"))?;
    page.press("Home")?;
    wait_focus(&mut page, Name::Is("File"))?;
    page.press("End")?;
    wait_focus(&mut page, Name::Is("Help"))?;
    page.no_errors()
}

fn arrow_down_opens(site: &Site) -> Result<()> {
    let mut page = focus_menubar(site)?;
    page.press("ArrowDown")?;
    wait_focus(&mut page, Name::Is("New project"))?;
    assert_eq!(expanded(&mut page, Name::Is("File"))?.as_deref(), Some("true"));
    page.find(None, "menu", Name::Is("File"))?;
    page.press("ArrowDown")?;
    wait_focus(&mut page, Name::Starts("Open project"))?;
    page.press("ArrowUp")?;
    page.press("ArrowUp")?;
    wait_focus(&mut page, Name::Starts("Preferences"))?;
    page.press("Home")?;
    wait_focus(&mut page, Name::Is("New project"))?;
    page.press("End")?;
    wait_focus(&mut page, Name::Starts("Preferences"))?;
    page.no_errors()
}

fn enter_and_arrow_up(site: &Site) -> Result<()> {
    let mut page = focus_menubar(site)?;
    page.press("Enter")?;
    wait_focus(&mut page, Name::Is("New project"))?;
    page.press("Escape")?;
    wait_closed(&mut page)?;
    wait_focus(&mut page, Name::Is("File"))?;
    page.press("ArrowUp")?;
    wait_focus(&mut page, Name::Starts("Preferences"))?;
    page.no_errors()
}

fn submenus(site: &Site) -> Result<()> {
    let mut page = focus_menubar(site)?;
    // The last item is Preferences, and Export data the one above it.
    page.press("ArrowUp")?;
    wait_focus(&mut page, Name::Starts("Preferences"))?;
    page.press("ArrowUp")?;
    wait_focus(&mut page, Name::Is("Export data"))?;
    page.press("ArrowRight")?;
    wait_focus(&mut page, Name::Starts("CSV file"))?;
    assert_eq!(expanded(&mut page, Name::Is("Export data"))?.as_deref(), Some("true"));
    page.press("ArrowLeft")?;
    wait_focus(&mut page, Name::Is("Export data"))?;
    assert!(page.query(None, "menu", Name::Is("Export data"))?.is_none());
    page.press("Enter")?;
    wait_focus(&mut page, Name::Starts("CSV file"))?;
    page.press("Escape")?;
    wait_focus(&mut page, Name::Is("Export data"))?;
    page.find(None, "menu", Name::Is("File"))?;
    page.no_errors()
}

fn next_and_previous(site: &Site) -> Result<()> {
    let mut page = focus_menubar(site)?;
    page.press("ArrowDown")?;
    wait_focus(&mut page, Name::Is("New project"))?;
    page.press("ArrowRight")?;
    wait_focus(&mut page, Name::Starts("Sort"))?;
    assert!(page.query(None, "menu", Name::Is("File"))?.is_none());
    page.press("ArrowLeft")?;
    wait_focus(&mut page, Name::Is("New project"))?;
    page.no_errors()
}

fn enter_chooses(site: &Site) -> Result<()> {
    let mut page = focus_menubar(site)?;
    page.press("ArrowRight")?;
    page.press("ArrowDown")?;
    wait_focus(&mut page, Name::Starts("Sort"))?;
    page.press("Enter")?;
    let dialog = page.find(None, "dialog", Name::Is("Sort"))?;
    wait_closed(&mut page)?;
    page.wait_for("focus in the dialog", |page| {
        Ok(page.call(dialog, "function(){return this.contains(document.activeElement)}", &[])? == true)
    })?;
    page.press("Escape")?;
    page.wait_for("the dialog to close", |page| Ok(page.query(None, "dialog", Name::Any)?.is_none()))?;
    wait_focus(&mut page, Name::Is("Data"))?;
    page.no_errors()
}

fn type_ahead(site: &Site) -> Result<()> {
    let mut page = focus_menubar(site)?;
    page.press("ArrowDown")?;
    wait_focus(&mut page, Name::Is("New project"))?;
    page.press("r")?;
    wait_focus(&mut page, Name::Starts("Report"))?;
    page.press("r")?;
    wait_focus(&mut page, Name::Starts("Run recipe"))?;
    page.press("e")?;
    wait_focus(&mut page, Name::Is("Export data"))?;
    page.press("Escape")?;
    wait_focus(&mut page, Name::Is("File"))?;
    page.press("h")?;
    wait_focus(&mut page, Name::Is("Help"))?;
    page.no_errors()
}

fn tab_closes(site: &Site) -> Result<()> {
    let mut page = focus_menubar(site)?;
    page.press("ArrowDown")?;
    wait_focus(&mut page, Name::Is("New project"))?;
    page.press("Tab")?;
    wait_closed(&mut page)?;
    page.no_errors()
}

fn mouse(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let file = item(&mut page, Name::Is("File"))?;
    page.click(file)?;
    page.find(None, "menu", Name::Is("File"))?;
    let data = item(&mut page, Name::Is("Data"))?;
    page.hover(data)?;
    page.find(None, "menu", Name::Is("Data"))?;
    page.wait_for("the File menu to close", |page| Ok(page.query(None, "menu", Name::Is("File"))?.is_none()))?;
    let sort = item(&mut page, Name::Starts("Sort"))?;
    page.click(sort)?;
    page.find(None, "dialog", Name::Is("Sort"))?;
    wait_closed(&mut page)?;
    page.no_errors()
}

fn rest_and_outside_click(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let file = item(&mut page, Name::Is("File"))?;
    page.click(file)?;
    let export = item(&mut page, Name::Is("Export data"))?;
    page.hover(export)?;
    page.find(None, "menu", Name::Is("Export data"))?;
    let log = page.find(None, "log", Name::Is("Output"))?;
    page.click(log)?;
    wait_closed(&mut page)?;
    page.no_errors()
}

fn resting_pointer(site: &Site) -> Result<()> {
    let mut page = focus_menubar(site)?;
    page.press("ArrowDown")?;
    wait_focus(&mut page, Name::Is("New project"))?;
    // Browsers fire enter and over events, without movement, when an element appears under the pointer.
    let export = item(&mut page, Name::Is("Export data"))?;
    page.call(
        export,
        "function(){this.dispatchEvent(new PointerEvent('pointerover',{bubbles:true,pointerType:'mouse'}));\
         this.dispatchEvent(new PointerEvent('pointerenter',{pointerType:'mouse'}))}",
        &[],
    )?;
    page.settle()?;
    assert!(is_focused(&mut page, Name::Is("New project"))?);
    page.no_errors()
}

fn crossing_a_sibling(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let file = item(&mut page, Name::Is("File"))?;
    page.click(file)?;
    let export = item(&mut page, Name::Is("Export data"))?;
    page.hover(export)?;
    let submenu = page.find(None, "menu", Name::Is("Export data"))?;
    // Found and measured before the pointer crosses, as a quick pointer is already on its way to it:
    // looked up between the moves, a slow machine could find it gone if the crossing had opened
    // Import data's.
    let csv = page.find(Some(submenu), "menuitem", Name::Starts("CSV file"))?;
    let import = item(&mut page, Name::Starts("Import data"))?;
    page.sweep(&[import, csv])?;
    std::thread::sleep(Duration::from_millis(300));
    page.settle()?;
    page.find(None, "menu", Name::Is("Export data"))?;
    wait_focus(&mut page, Name::Starts("CSV file"))?;
    page.no_errors()
}

fn click_closes(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let file = item(&mut page, Name::Is("File"))?;
    page.click(file)?;
    page.find(None, "menu", Name::Is("File"))?;
    page.click(file)?;
    wait_closed(&mut page)?;
    assert_eq!(page.attr(file, "aria-expanded")?.as_deref(), Some("false"));
    page.no_errors()
}

fn click_closes_submenu(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let file = item(&mut page, Name::Is("File"))?;
    page.click(file)?;
    let export = item(&mut page, Name::Is("Export data"))?;
    page.click(export)?;
    page.wait_eq(Some("true".to_owned()), |page| page.attr(export, "aria-expanded"))?;
    page.click(export)?;
    page.wait_eq(Some("false".to_owned()), |page| page.attr(export, "aria-expanded"))?;
    assert!(page.query(None, "menuitem", Name::Starts("CSV file"))?.is_none());
    assert_eq!(page.attr(file, "aria-expanded")?.as_deref(), Some("true"));
    // Resting on it, moving within it, does not open it again.
    page.hover_at(export, (5.0, 1.0))?;
    std::thread::sleep(Duration::from_millis(250));
    page.settle()?;
    assert_eq!(page.attr(export, "aria-expanded")?.as_deref(), Some("false"));
    page.click(export)?;
    page.wait_eq(Some("true".to_owned()), |page| page.attr(export, "aria-expanded"))?;
    page.no_errors()
}

fn shortcuts(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let file = item(&mut page, Name::Is("File"))?;
    page.click(file)?;
    let save = item(&mut page, Name::Is("Save project"))?;
    assert_eq!(page.attr(save, "aria-keyshortcuts")?.as_deref(), Some("Control+S"));
    assert_eq!(page.prop(save, "textContent")?, "Save projectCtrl+S");
    let save_as = item(&mut page, Name::Starts("Save project as"))?;
    assert_eq!(page.attr(save_as, "aria-keyshortcuts")?.as_deref(), Some("Control+Shift+S"));
    assert_eq!(page.prop(save_as, "textContent")?, "Save project as…Ctrl+Shift+S");
    page.no_errors()
}

fn phases(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    // The Stat menu is long and Predictive Analytics near its end: open it again if the submenu
    // closed before its items appeared (seen on CI's slower runners).
    let mut tries = 0;
    loop {
        page.menu(&["Stat", "Predictive Analytics"])?;
        let open = page.wait_until(std::time::Duration::from_secs(4), |page| {
            Ok(page.query(None, "menuitem", Name::Starts("Decision tree"))?.is_some())
        })?;
        tries += 1;
        if open || tries == 3 {
            break;
        }
        page.press("Escape")?;
        page.press("Escape")?;
    }
    // Since P12 no command waits for a phase, whose badge would end an item's name for screen readers.
    let items = page.all_named(None, "menuitem", Name::Any)?;
    assert!(items.iter().all(|(_, name)| !name.contains("coming in phase")));
    let last = item(&mut page, Name::Is("Automated model comparison…"))?;
    page.click(last)?;
    page.find(None, "dialog", Name::Is("Automated model comparison"))?;
    page.no_errors()
}

fn spanish(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    let language = page.find(None, "combobox", Name::Is("Language"))?;
    page.select(language, "es")?;
    page.find(None, "menubar", Name::Is("Menú principal"))?;
    page.menu(&["Gráfica"])?;
    let stat = item(&mut page, Name::Is("Estadísticas"))?;
    page.hover(stat)?;
    page.find(None, "menu", Name::Is("Estadísticas"))?;
    let predictive = item(&mut page, Name::Is("Análisis predictivo"))?;
    page.open_submenu(predictive)?;
    item(&mut page, Name::Is("Comparación automática de modelos…"))?;
    // Into the submenu, down past "Árbol", and back to it by typing "a".
    page.press("ArrowRight")?;
    page.press("ArrowDown")?;
    page.press("a")?;
    wait_focus(&mut page, Name::Starts("Árbol de decisión"))?;
    page.no_errors()
}

/// The user's recording of 28 December 2026: Stat ended below an iPhone's screen, and swiping over
/// it moved the worksheet behind it.
fn phone(site: &Site) -> Result<()> {
    const MENU: &str = "document.querySelector('.menubar__entry > .menu')";
    let above_foot = |page: &mut Page, what: &str| {
        page.wait_eq(json!(true), |page| page.eval(&format!("{what}.getBoundingClientRect().bottom <= innerHeight")))
    };
    for (width, height, lang, names) in [
        (428, 926, "en", ["Stat", "File", "Predictive Analytics"]),
        (360, 640, "en", ["Stat", "File", "Predictive Analytics"]),
        (390, 844, "es", ["Estadísticas", "Archivo", "Análisis predictivo"]),
    ] {
        let mut page = site.open(Setup { width, height, locale: if lang == "es" { "es-MX" } else { "en-US" }, ..Setup::default() })?;
        page.touch()?;
        let middle = (f64::from(width) / 2.0, f64::from(height) * 0.7);
        let tap = |page: &mut Page, name: &str| {
            let item = page.find(None, "menuitem", Name::Starts(name))?;
            let at = page.center_of(item)?;
            page.tap_at(at)
        };
        // The page does scroll under a finger when no menu is open, so the check below can fail.
        page.swipe_up((middle.0, 150.0), 60.0)?;
        page.wait_for("the page to scroll", |page| Ok(page.eval("scrollY")?.as_f64().is_some_and(|y| y > 0.0)))?;
        page.eval("scrollTo(0, 0)")?;
        page.wait_eq(json!(0), |page| page.eval("scrollY"))?;
        if width == 428 {
            assert_eq!(page.eval("new Set([...document.querySelectorAll('.menubar__item')].map((e) => e.offsetTop)).size")?, json!(1));
        }

        tap(&mut page, names[0])?;
        above_foot(&mut page, MENU)?;
        page.shot(&format!("menu-phone-{width}-{lang}"))?;
        for _ in 0..4 {
            page.swipe_up(middle, 300.0)?;
        }
        above_foot(&mut page, &format!("{MENU}.lastElementChild"))?;
        assert_eq!(page.eval("scrollY")?, json!(0), "the page moved behind the menu");

        // What opens under the last item comes into view.
        tap(&mut page, names[2])?;
        above_foot(&mut page, &format!("{MENU}.querySelector('.menu')"))?;
        page.shot(&format!("menu-phone-{width}-{lang}-submenu"))?;
        assert_eq!(page.eval("scrollY")?, json!(0));

        // A short menu has nothing to scroll, and the page still stays.
        tap(&mut page, names[0])?;
        tap(&mut page, names[1])?;
        above_foot(&mut page, MENU)?;
        page.swipe_up(middle, 300.0)?;
        page.swipe_up((middle.0, 250.0), 200.0)?;
        assert_eq!(page.eval("scrollY")?, json!(0), "the page moved behind a short menu");
        page.no_errors()?;
    }
    Ok(())
}
