//! The shell (statlab-web's `ui/mod.rs`): its language, the page's title and the keyboard
//! shortcuts, through the interface module's own `Shell` on a page where the app is not running
//! (v1's src/app/shell.test.ts, which ran it in jsdom), and the page's message when its
//! WebAssembly fails to load.

use serde_json::{Value, json};

use super::{Name, Setup, Site, Test};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("shell: prefer the saved language, and remember and show a new one", saved_language),
    ("shell: ignore an unknown saved language and take the browser's", unknown_saved),
    ("shell: use English for browsers in other languages", other_languages),
    ("shell: keep working when storage is blocked", storage_blocked),
    ("shell: name the project in the title and mark unsaved changes", title),
    ("shell: run each working command's shortcut and keep the browser's own away", shortcuts),
    ("shell: undo and redo the worksheet from anywhere but a text field", undo_redo),
    ("shell: leave every key alone while a dialog is open", dialog_open),
    ("shell: skip a key another handler took, and stop listening once unmounted", taken_and_unmounted),
    ("shell: show a message in both languages when the interface cannot load", start_failure),
    ("shell: the site's rules run no script written into the page and send nothing elsewhere", site_rules),
];

/// The interface module, loaded and started on the Learn hub (which does not run the app), with
/// `Shell` taken from it.
pub(super) const PRELUDE: &str = r#"
const home = await (await fetch('/')).text();
const start = await (await fetch(home.match(/src="([^"]+\/start-[^"]+\.js)"/)[1])).text();
const glue = start.match(/"([^"]+statlab_interface-[^"]+\.js)"/)[1];
const wasm = start.match(/"([^"]+statlab_interface_bg[^"]+)"/)[1];
const module = await import(glue);
await module.default({ module_or_path: wasm });
const { Shell } = module;
"#;

/// Ctrl and a key pressed on `target`, and a record of the shortcuts heard.
const KEYS: &str = r#"
const heard = { commands: [], undo: 0, redo: 0 };
const shell = new Shell();
let listening = shell.listenKeys((id) => heard.commands.push(id), () => { heard.undo += 1 }, () => { heard.redo += 1 });
function press(key, { shift = false, target = document.body } = {}) {
  const event = new KeyboardEvent('keydown', { key, ctrlKey: true, shiftKey: shift, bubbles: true, cancelable: true });
  target.dispatchEvent(event);
  return event.defaultPrevented;
}
"#;

/// Runs `body` after the prelude on the Learn hub, for a browser in `setup`, and gives what it
/// returns.
fn run(site: &Site, setup: Setup, body: &str) -> Result<Value> {
    let mut page = site.open(Setup { path: "/learn/", ..setup })?;
    let value = page.eval(&format!("(async () => {{ {PRELUDE}\n{body} }})()"))?;
    page.no_errors()?;
    Ok(value)
}

fn check(site: &Site, setup: Setup, body: &str, expected: Value) -> Result<()> {
    let found = run(site, setup, body)?;
    if found == expected { Ok(()) } else { Err(format!("expected {expected}, found {found}")) }
}

fn saved_language(site: &Site) -> Result<()> {
    check(
        site,
        Setup::default().store("statlab.lang", "es"),
        "const shell = new Shell(); const first = [shell.lang(), document.documentElement.lang];
         let heard = 0; const id = shell.onLang(() => { heard += 1 });
         shell.setLang('en');
         const changed = [heard, localStorage.getItem('statlab.lang'), document.documentElement.lang];
         shell.offLang(id); shell.setLang('es'); shell.setLang('fr');
         return [first, changed, heard, shell.lang()];",
        json!([["es", "es"], [1, "en", "en"], 1, "es"]),
    )
}

fn unknown_saved(site: &Site) -> Result<()> {
    check(site, Setup::default().locale("es-MX").store("statlab.lang", "fr"), "return new Shell().lang();", json!("es"))
}

fn other_languages(site: &Site) -> Result<()> {
    check(site, Setup::default().locale("de-DE"), "return new Shell().lang();", json!("en"))
}

fn storage_blocked(site: &Site) -> Result<()> {
    check(
        site,
        Setup::default(),
        "const blocked = () => { throw new DOMException('blocked', 'SecurityError') };
         Storage.prototype.getItem = blocked; Storage.prototype.setItem = blocked;
         const shell = new Shell(); const first = shell.lang(); shell.setLang('es');
         return [first, shell.lang()];",
        json!(["en", "es"]),
    )
}

fn title(site: &Site) -> Result<()> {
    check(
        site,
        Setup::default(),
        "const shell = new Shell(); const titles = [];
         shell.setProject('lot 12', false); titles.push(document.title);
         shell.setProject('lot 12', true); titles.push(document.title);
         shell.setProject(undefined, true); titles.push(document.title);
         return titles;",
        json!(["lot 12 — StatLab SPC", "• lot 12 — StatLab SPC", "StatLab SPC"]),
    )
}

fn shortcuts(site: &Site) -> Result<()> {
    check(
        site,
        Setup::default(),
        &format!(
            "{KEYS}
             const kept = [press('o'), press('s'), press('S', {{ shift: true }}), press('k')];
             const commands = [...heard.commands];
             return [kept, commands, press('q'), heard.commands.length];"
        ),
        json!([[true, true, true, true], ["file.open", "file.save", "file.save-as", "calc.super"], false, 4]),
    )
}

fn undo_redo(site: &Site) -> Result<()> {
    check(
        site,
        Setup::default(),
        &format!(
            "{KEYS}
             press('z'); press('y'); press('Z', {{ shift: true }});
             const counts = [heard.undo, heard.redo];
             const field = document.createElement('input');
             const editable = document.createElement('div');
             editable.contentEditable = 'true';
             document.body.append(field, editable);
             const kept = [press('z', {{ target: field }}), press('y', {{ target: field }}), press('z', {{ target: editable }})];
             return [counts, kept, [heard.undo, heard.redo]];"
        ),
        json!([[1, 2], [false, false, false], [1, 2]]),
    )
}

fn dialog_open(site: &Site) -> Result<()> {
    check(
        site,
        Setup::default(),
        &format!(
            "{KEYS}
             const dialog = document.createElement('dialog');
             dialog.setAttribute('open', '');
             document.body.append(dialog);
             const kept = [press('s'), press('z')];
             const during = [heard.commands.length, heard.undo];
             dialog.remove();
             press('s');
             return [kept, during, heard.commands];"
        ),
        json!([[false, false], [0, 0], ["file.save"]]),
    )
}

fn taken_and_unmounted(site: &Site) -> Result<()> {
    check(
        site,
        Setup::default(),
        &format!(
            "{KEYS}
             const taken = new KeyboardEvent('keydown', {{ key: 's', ctrlKey: true, bubbles: true, cancelable: true }});
             taken.preventDefault();
             document.body.dispatchEvent(taken);
             const before = heard.commands.length;
             listening.unmount();
             press('s');
             return [before, heard.commands.length];"
        ),
        json!([0, 0]),
    )
}

/// The headers of `public/_headers`, which the tests' server sends too: text that reached a page as
/// markup could neither run nor send anything. (Every test also fails on a rule the app breaks.)
fn site_rules(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default())?;
    page.expected_errors.push("Content Security Policy".to_owned());
    let ran = page.eval(
        "(async () => {
            window.ran = [];
            const inline = document.createElement('script');
            inline.textContent = 'window.ran.push(\"inline\")';
            document.body.append(inline);
            const holder = document.createElement('div');
            holder.innerHTML = '<img src=\"/none.png\" onerror=\"window.ran.push(\\'handler\\')\">';
            document.body.append(holder);
            await fetch('https://example.com/').catch(() => window.ran.push('refused'));
            await new Promise((done) => setTimeout(done, 300));
            return window.ran;
        })()",
    )?;
    if ran != json!(["refused"]) {
        return Err(format!("what ran in the page: {ran}"));
    }
    let policy = page.eval("fetch('/').then((r) => r.headers.get('content-security-policy'))")?;
    let kept = policy.as_str().is_some_and(|policy| policy.contains("frame-ancestors 'none'"));
    if kept { page.no_errors() } else { Err(format!("the page's rules read {policy}")) }
}

fn start_failure(site: &Site) -> Result<()> {
    let mut page = site.open(Setup { path: "/learn/", ..Setup::default() })?;
    let wasm = page.eval(
        "fetch('/').then((r) => r.text()).then((home) => fetch(home.match(/src=\"([^\"]+\\/start-[^\"]+\\.js)\"/)[1])).then((r) => r.text()).then((start) => start.match(/\"([^\"]+statlab_interface_bg[^\"]+)\"/)[1])",
    )?;
    let wasm = wasm.as_str().ok_or("no interface WebAssembly in the page")?.to_owned();
    page.refuse(&wasm, 404)?;
    // Nor the first screen, which the app would else be used by meanwhile.
    page.refuse("statlab_first", 404)?;
    page.goto("/")?;
    page.wait_for("the start failure message", |page| Ok(page.eval("!document.getElementById('start-failure').hidden")? == true))?;
    let alert = page.find(None, "alert", Name::Any)?;
    let text = page.text(alert)?;
    let expected = [
        "StatLab couldn't start. Reload the page; if it still fails, try a recent version of Chrome, Edge, Firefox or Safari.",
        "StatLab no pudo iniciar. Recarga la página; si sigue igual, prueba con una versión reciente de Chrome, Edge, Firefox o Safari.",
    ];
    if !expected.iter().all(|part| text.contains(part)) {
        return Err(format!("the message reads {text:?}"));
    }
    if page.css_one(None, "[role=menubar]")?.is_some() {
        return Err("the app started without its WebAssembly".to_owned());
    }
    Ok(())
}
