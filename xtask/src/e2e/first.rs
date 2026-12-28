//! The welcome page, and the first screen a visit opens with while the rest of the app loads: held
//! back here for as long as each test wants, as a slow connection does.

use serde_json::{Value, json};

use super::page::READY;
use super::{Name, Page, Setup, Site, Test, cell, wait_column};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("first: the welcome page stays until OK, which a phone always shows", welcome_stays),
    ("first: OK closes the welcome page before anything has loaded", welcome_before_loading),
    ("first: the welcome page can be turned off, and on again in Preferences", welcome_off),
    ("first: the app takes the first screen's place with nothing to see", unseen),
    ("first: the same in Spanish on a phone, with nothing typed yet", unseen_on_a_phone),
    ("first: the same in the dark with larger text, the language changed meanwhile", unseen_as_set),
    ("first: what was typed, its undo, the selection, the scroll and the focus go on", goes_on),
    ("first: a cell being typed is left alone until it is done", waits_for_the_editor),
    ("first: a command chosen before the app has come opens by itself", command_waits),
    ("first: a file chosen and a button clicked before the app has come go on by themselves", others_wait),
    ("first: tries again when the app can't load, and says so to who waits", tries_again),
    ("first: a visit with work kept opens on it", kept_work),
];

const INTERFACE: &str = "statlab_interface_bg";

/// The address "/" with the interface held back: only the first screen is up.
fn hold(site: &Site, setup: Setup) -> Result<Page> {
    let mut page = site.open(Setup { path: "/robots.txt", ..setup })?;
    page.hold(INTERFACE)?;
    page.goto("/")?;
    page.wait_for("the first screen", |page| Ok(page.css_one(None, "[role=menubar]")?.is_some()))?;
    Ok(page)
}

fn past_welcome(page: &mut Page) -> Result<()> {
    let ok = page.find(None, "button", Name::Is("OK"))?;
    page.click(ok)?;
    page.wait_for("the welcome page to close", |page| Ok(page.css_one(None, "#welcome")?.is_none()))
}

fn release(page: &mut Page) -> Result<()> {
    page.let_through()?;
    page.wait_for("the whole app", |page| Ok(page.eval(READY)? == true))
}

/// Whether OK is wholly inside the window.
const OK_IN_SIGHT: &str = "(() => { const at = document.querySelector('.welcome__ok').getBoundingClientRect(); \
    return at.top >= 0 && at.left >= 0 && at.bottom <= innerHeight && at.right <= innerWidth && at.height >= 44; })()";

fn welcome_stays(site: &Site) -> Result<()> {
    for (locale, width, height, title) in [
        ("en-US", 390, 600, "StatLab SPC: free statistics software for engineers"),
        ("es-MX", 390, 600, "StatLab SPC: software de estadística gratis para ingeniería"),
        ("en-US", 1280, 800, "StatLab SPC: free statistics software for engineers"),
    ] {
        let mut page = site.open(Setup { path: "/robots.txt", width, height, ..Setup::default().locale(locale) })?;
        page.goto("/")?;
        page.wait_for("the whole app", |page| Ok(page.eval(READY)? == true))?;
        std::thread::sleep(std::time::Duration::from_millis(1200));
        let dialog = page.find(None, "dialog", Name::Is("StatLab SPC"))?;
        page.find(Some(dialog), "heading", Name::Is(title))?;
        page.shot(&format!("welcome-{locale}-{width}"))?;
        assert_eq!(page.eval(OK_IN_SIGHT)?, true, "OK at the top of the words, {locale} {width}");
        if width == 390 {
            // The words scroll between the edges; OK stays.
            let top = page.eval(
                "(() => { const text = document.querySelector('.welcome__text'); text.scrollTop = 1e6; return text.scrollTop; })()",
            )?;
            assert!(top.as_f64().is_some_and(|top| top > 50.0), "{top}");
            assert_eq!(page.eval(OK_IN_SIGHT)?, true, "OK at the end of the words");
            assert_eq!(page.eval("document.documentElement.scrollWidth <= innerWidth")?, true);
        }
        past_welcome(&mut page)?;
        // It shows each time.
        page.goto("/")?;
        page.find(None, "dialog", Name::Is("StatLab SPC"))?;
        // Enter is OK too: the button has the focus.
        page.wait_for("the whole app", |page| Ok(page.eval(READY)? == true))?;
        page.press("Enter")?;
        page.wait_for("the welcome page to close", |page| Ok(page.css_one(None, "#welcome")?.is_none()))?;
        page.no_errors()?;
    }
    Ok(())
}

fn welcome_before_loading(site: &Site) -> Result<()> {
    let mut page = site.open(Setup { path: "/robots.txt", ..Setup::default() })?;
    page.hold("statlab_first_bg")?;
    page.goto("/")?;
    let ok = page.find(None, "button", Name::Is("OK"))?;
    page.click(ok)?;
    assert_eq!(page.eval("document.getElementById('welcome').open")?, false);
    page.let_through()?;
    page.wait_for("the whole app", |page| Ok(page.eval(READY)? == true))?;
    assert!(page.css_one(None, "#welcome")?.is_none());
    page.no_errors()
}

fn welcome_off(site: &Site) -> Result<()> {
    let mut page = site.open(Setup { path: "/robots.txt", ..Setup::default() })?;
    page.goto("/")?;
    let again = page.find(None, "checkbox", Name::Is("Show this page each time"))?;
    page.click(again)?;
    past_welcome(&mut page)?;
    page.goto("/")?;
    page.wait_for("the whole app", |page| Ok(page.eval(READY)? == true))?;
    assert!(page.css_one(None, "#welcome")?.is_none(), "it was turned off");
    page.menu(&["File", "Preferences"])?;
    let dialog = page.find(None, "dialog", Name::Is("Preferences"))?;
    let again = page.find(Some(dialog), "checkbox", Name::Is("Show the welcome page each time StatLab opens"))?;
    assert_eq!(page.prop(again, "checked")?, false);
    page.click(again)?;
    let save = page.find(Some(dialog), "button", Name::Is("Save"))?;
    page.click(save)?;
    page.goto("/")?;
    page.find(None, "dialog", Name::Is("StatLab SPC"))?;
    page.no_errors()
}

/// What a person can see or a screen reader say: the page's elements with their attributes, words,
/// places and states, but for the comments Leptos marks its places with.
const LOOKS: &str = "(() => { const lines = []; const walk = (el, depth) => { \
    const at = el.getBoundingClientRect(); \
    const attrs = [...el.attributes].map((a) => a.name + '=' + a.value).sort().join(' '); \
    const words = [...el.childNodes].filter((n) => n.nodeType === 3).map((n) => n.data).join('|'); \
    lines.push([' '.repeat(depth) + el.tagName, attrs, words, el.value ?? '', el.checked ?? '', \
      [at.left, at.top, at.width, at.height].map(Math.round).join(',')].join(' ~ ')); \
    for (const child of el.children) walk(child, depth + 1); }; \
    walk(document.getElementById('root'), 0); \
    return { lines, focus: document.activeElement?.outerHTML.slice(0, 200), title: document.title, lang: document.documentElement.lang, \
      scroll: [scrollX, scrollY] }; })()";

/// Records, at each frame the browser draws, how many app screens the person sees and where the focus is.
const WATCH: &str = "window.frames_seen = []; (function look() { \
    const screens = [...document.querySelectorAll('.app')].filter((app) => app.getClientRects().length > 0); \
    window.frames_seen.push(screens.length + ' ' + (document.activeElement?.getAttribute('role') ?? document.activeElement?.tagName) \
      + ' ' + [...document.querySelectorAll('.app:not([hidden] *) .statusbar button')].map((button) => button.textContent).join()); \
    requestAnimationFrame(look); })(); true";

/// How far apart two pictures are: the pixels that differ, and the largest difference of a color, of 255.
const PIXELS: &str = "(async () => { const read = async (png) => { \
    const image = new Image(); image.src = 'data:image/png;base64,' + png; await image.decode(); \
    const canvas = new OffscreenCanvas(image.width, image.height); const draw = canvas.getContext('2d'); \
    draw.drawImage(image, 0, 0); return draw.getImageData(0, 0, image.width, image.height); }; \
    const [was, is] = [await read('BEFORE'), await read('AFTER')]; \
    if (was.width !== is.width || was.height !== is.height) return { largest: 255 }; \
    let [pixels, largest] = [0, 0]; for (let i = 0; i < was.data.length; i += 4) { \
      const apart = Math.max(...[0, 1, 2].map((c) => Math.abs(was.data[i + c] - is.data[i + c]))); \
      if (apart > 0) { pixels += 1; largest = Math.max(largest, apart); } } \
    return { pixels, largest }; })()";

/// The app comes: the page's elements and its picture are the same before and after, and at no frame
/// in between is there none, two, or the focus elsewhere.
fn same_before_and_after(page: &mut Page, name: &str) -> Result<()> {
    page.settle()?;
    let (looks, picture) = (page.eval(LOOKS)?, page.picture()?);
    page.shot(&format!("{name}-before"))?;
    page.eval(WATCH)?;
    release(page)?;
    page.settle()?;
    let (after, after_picture) = (page.eval(LOOKS)?, page.picture()?);
    page.shot(&format!("{name}-after"))?;
    let frames = page.eval("[...new Set(window.frames_seen)]")?;
    assert_eq!(frames.as_array().map(Vec::len), Some(1), "what the frames showed: {frames}");
    assert!(frames[0].as_str().is_some_and(|frame| frame.starts_with("1 ")), "{frames}");
    let empty = Vec::new();
    let lines = |looks: &Value| {
        looks["lines"].as_array().unwrap_or(&empty).iter().map(|line| line.as_str().unwrap_or_default().to_owned()).collect::<Vec<_>>()
    };
    let (was, is) = (lines(&looks), lines(&after));
    let differ: Vec<String> =
        was.iter().zip(&is).filter(|(was, is)| was != is).take(6).map(|(was, is)| format!("\n- {was}\n+ {is}")).collect();
    let cells = |lines: &[String]| {
        let at = |name: &str| {
            lines.iter().filter_map(|line| line.split(name).nth(1)?.split(' ').next()?.parse::<i64>().ok()).collect::<Vec<_>>()
        };
        let ends = |at: Vec<i64>| (at.iter().min().copied(), at.iter().max().copied());
        (ends(at("data-row=")), ends(at("data-col=")))
    };
    let counts = (was.len(), is.len(), cells(&was), cells(&is));
    assert!(differ.is_empty() && was.len() == is.len(), "elements and cells drawn {counts:?}:{}", differ.concat());
    for key in ["focus", "title", "lang", "scroll"] {
        assert_eq!(looks[key], after[key], "{key}");
    }
    // Redrawing only what changed, as moving the panes does, leaves Chromium's rounded corners a few
    // levels of 255 off a full drawing: nothing anyone could see, and all that is allowed.
    let apart = page.eval(&PIXELS.replace("BEFORE", &picture).replace("AFTER", &after_picture))?;
    let largest = apart["largest"].as_i64().unwrap_or(255);
    assert!(largest <= 8, "the page looks different once the app has come: {apart}");
    Ok(())
}

fn unseen(site: &Site) -> Result<()> {
    let mut page = hold(site, Setup::default())?;
    // Behind the welcome page too: it stays as it was, scrolled where it was.
    page.eval("document.querySelector('.welcome__text').scrollTop = 40")?;
    same_before_and_after(&mut page, "welcome")?;
    past_welcome(&mut page)?;

    let mut page = hold(site, Setup::default())?;
    past_welcome(&mut page)?;
    let grid = page.find(None, "grid", Name::Is("Worksheet"))?;
    click_cell(&mut page, 0, 0)?;
    page.type_text("12.5\n13\n")?;
    assert!(page.focused(grid)?);
    same_before_and_after(&mut page, "typed")?;
    page.no_errors()?;

    // The bar between the panes moved, and still under the person's keys.
    let mut page = hold(site, Setup::default())?;
    past_welcome(&mut page)?;
    let bar = page.find(None, "separator", Name::Any)?;
    let was = page.attr(bar, "aria-valuenow")?;
    page.call(bar, "function(){this.focus()}", &[])?;
    page.press("ArrowUp")?;
    page.press("ArrowUp")?;
    page.wait_for("the bar to move", |page| Ok(page.attr(bar, "aria-valuenow")? != was))?;
    same_before_and_after(&mut page, "bar")?;
    page.no_errors()
}

fn click_cell(page: &mut Page, row: usize, col: usize) -> Result<()> {
    // In either language, so not by the grid's name.
    let cell = page.css_one(None, &format!("[role=grid] [data-row=\"{row}\"][data-col=\"{col}\"]"))?.ok_or("no such cell")?;
    page.click(cell)
}

fn unseen_on_a_phone(site: &Site) -> Result<()> {
    let mut page = hold(site, Setup { width: 390, height: 664, ..Setup::default().locale("es-MX") })?;
    past_welcome(&mut page)?;
    page.find(None, "menuitem", Name::Is("Estadísticas"))?;
    same_before_and_after(&mut page, "phone")?;
    page.no_errors()
}

fn unseen_as_set(site: &Site) -> Result<()> {
    let mut page = hold(site, Setup::default().store("statlab.preferences", r#"{"theme":"dark","textSize":115,"decimal":","}"#))?;
    assert_eq!(page.eval(OK_IN_SIGHT)?, true, "OK with larger text");
    past_welcome(&mut page)?;
    let language = page.find(None, "combobox", Name::Is("Language"))?;
    page.select(language, "es")?;
    page.find(None, "menuitem", Name::Is("Estadísticas"))?;
    let follow = page.find(None, "checkbox", Name::Is("Autoactualizar"))?;
    page.click(follow)?;
    click_cell(&mut page, 1, 1)?;
    page.type_text("2,5\n")?;
    same_before_and_after(&mut page, "set")?;
    let follow = page.find(None, "checkbox", Name::Is("Autoactualizar"))?;
    assert_eq!(page.prop(follow, "checked")?, false);
    page.no_errors()
}

fn goes_on(site: &Site) -> Result<()> {
    let mut page = hold(site, Setup::default())?;
    past_welcome(&mut page)?;
    click_cell(&mut page, 0, 0)?;
    page.type_text("1\n2\n3\n")?;
    page.press("Control+z")?;
    wait_column(&mut page, 0, &["1", "2", ""])?;
    // Far down the sheet and to the right, a few cells selected.
    for _ in 0..4 {
        page.press("PageDown")?;
    }
    for _ in 0..12 {
        page.press("ArrowRight")?;
    }
    page.press("Shift+ArrowDown")?;
    page.press("Shift+ArrowRight")?;
    let place = "(() => { const grid = document.querySelector('[role=grid]'); return { at: grid.getAttribute('aria-activedescendant'), \
        scroll: [grid.scrollTop, grid.scrollLeft], selected: grid.querySelectorAll('[aria-selected=true]').length }; })()";
    let before = page.eval(place)?;
    assert!(before["scroll"][0].as_f64() > Some(100.0) && before["scroll"][1].as_f64() > Some(100.0), "{before}");
    same_before_and_after(&mut page, "scrolled")?;
    assert_eq!(page.eval(place)?, before);
    // Undo and redo have the steps made before the app came.
    page.press("Control+Home")?;
    page.press("Control+y")?;
    wait_column(&mut page, 0, &["1", "2", "3"])?;
    for expected in [["1", "2", ""], ["1", "", ""], ["", "", ""]] {
        page.press("Control+z")?;
        wait_column(&mut page, 0, &expected)?;
    }
    page.press("Control+y")?;
    wait_column(&mut page, 0, &["1", "", ""])?;
    // And autosave goes on.
    std::thread::sleep(std::time::Duration::from_millis(600));
    page.reload()?;
    wait_column(&mut page, 0, &["1", "", ""])?;
    page.no_errors()
}

fn waits_for_the_editor(site: &Site) -> Result<()> {
    let mut page = hold(site, Setup::default())?;
    past_welcome(&mut page)?;
    click_cell(&mut page, 0, 0)?;
    page.type_text("4")?;
    page.let_through()?;
    std::thread::sleep(std::time::Duration::from_millis(2500));
    assert_eq!(page.eval(READY)?, false, "the app came while a cell was being typed");
    page.type_text("2\n")?;
    page.wait_for("the whole app", |page| Ok(page.eval(READY)? == true))?;
    assert_eq!(cell(&mut page, 0, 0)?, "42");
    // The next key goes to the next cell.
    page.type_text("7\n")?;
    wait_column(&mut page, 0, &["42", "7"])?;
    page.no_errors()
}

fn command_waits(site: &Site) -> Result<()> {
    let mut page = hold(site, Setup::default())?;
    past_welcome(&mut page)?;
    page.menu(&["Stat", "Basic Statistics", "Descriptive statistics"])?;
    // Only after a moment does the page say what it is doing.
    page.wait_eq(json!("Opening Descriptive statistics…"), |page| page.eval("document.querySelector('.opening')?.textContent ?? null"))?;
    release(&mut page)?;
    page.find(None, "dialog", Name::Is("Descriptive statistics"))?;
    assert!(page.css_one(None, ".opening")?.is_none());
    page.no_errors()
}

fn others_wait(site: &Site) -> Result<()> {
    // Each in turn: the file, and the button clicked after it.
    let mut page = hold(site, Setup::default())?;
    past_welcome(&mut page)?;
    let path = page.file("widths.csv", b"Width\n1.5\n2.5\n")?;
    page.menu(&["File", "Import data"])?;
    page.choose_files(&[path])?;
    page.settle()?;
    let note = page.find(None, "button", Name::Is("Add note"))?;
    page.click(note)?;
    release(&mut page)?;
    page.find(None, "dialog", Name::Has("widths.csv"))?;
    assert!(page.eval("document.querySelector('.app textarea') !== null")? == true, "the note was forgotten");
    page.no_errors()?;

    // The status bar's own buttons, which look alike.
    let mut page = hold(site, Setup::default())?;
    past_welcome(&mut page)?;
    let check = page.find(None, "button", Name::Is("Check for updates"))?;
    page.click(check)?;
    release(&mut page)?;
    page.settle()?;
    assert!(page.eval("document.querySelector('dialog') === null")? == true, "checking for updates opened a window");
    page.no_errors()
}

fn tries_again(site: &Site) -> Result<()> {
    let mut page = site.open(Setup { path: "/robots.txt", ..Setup::default() })?;
    page.refuse(INTERFACE, 503)?;
    page.goto("/")?;
    page.wait_for("the first screen", |page| Ok(page.css_one(None, "[role=menubar]")?.is_some()))?;
    past_welcome(&mut page)?;
    std::thread::sleep(std::time::Duration::from_millis(700));
    assert!(page.css_one(None, ".opening")?.is_none(), "nobody waits yet");
    page.menu(&["Help", "Examples"])?;
    page.wait_eq(json!(true), |page| {
        page.eval("document.querySelector('.opening')?.textContent.startsWith('Couldn’t reach statlab.cc') ?? false")
    })?;
    page.accept_again()?;
    page.wait_for("the whole app", |page| Ok(page.eval(READY)? == true))?;
    page.find(None, "dialog", Name::Is("Examples"))?;
    Ok(())
}

fn kept_work(site: &Site) -> Result<()> {
    let setup = Setup::default().worksheet(json!([{ "name": "Old", "type": "numeric", "values": [1, 2] }]));
    // A worksheet alone opens at once, to go on with.
    let mut page = hold(site, setup)?;
    past_welcome(&mut page)?;
    wait_column(&mut page, 0, &["1", "2"])?;
    same_before_and_after(&mut page, "kept")?;
    wait_column(&mut page, 0, &["1", "2"])?;
    click_cell(&mut page, 2, 0)?;
    page.type_text("3\n")?;
    wait_column(&mut page, 0, &["1", "2", "3"])?;
    page.press("Control+z")?;
    page.press("Control+z")?;
    wait_column(&mut page, 0, &["1", "2"])?;
    page.no_errors()?;

    // Results or notes, which only the app can show, wait for it, and the page says so.
    let kept = Setup::default().store("statlab.sessionBackup", &super::app::yesterday());
    let mut page = site.open(Setup { path: "/robots.txt", ..kept })?;
    page.hold(INTERFACE)?;
    page.goto("/")?;
    page.wait_eq(json!(true), |page| page.eval("getComputedStyle(document.querySelector('.page-opening')).opacity === '1'"))?;
    assert!(page.css_one(None, "[role=menubar]")?.is_none(), "an empty Output showed before the kept one");
    page.let_through()?;
    page.welcomed()?;
    assert!(page.eval("getComputedStyle(document.querySelector('.page-opening')).display")? == "none");

    // The same for a project's output alone, kept in the browser's backup: looking for it loses nothing,
    // on this visit or the next.
    let mut page = site.open(Setup::default().store("statlab.sessionBackup", &super::app::yesterday()))?;
    for _ in 0..2 {
        let log = page.find(None, "log", Name::Is("Output"))?;
        page.wait_for("yesterday's note", |page| Ok(page.text(log)?.contains("From yesterday")))?;
        page.reload()?;
    }
    page.no_errors()
}
