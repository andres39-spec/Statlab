//! The checks for new versions (statlab-web's `ui/updates.rs`, `registerUpdates`), on stand-ins for
//! the browser's service worker container, registration, workers and page, with the app's own
//! interface module in Chromium (v1's src/app/serviceWorker.test.ts, which ran it in Node with fake
//! timers; here its waits are short and real).

use serde_json::{Value, json};

use super::{Page, Setup, Site, Test};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("updates: register /sw.js, always fetched from the server when checking", registers),
    ("updates: offer nothing, check again or reload on the first visit", first_visit),
    ("updates: offer a new version once downloaded, and switch to it on request", offers_and_switches),
    ("updates: say so when the new version fails to download", download_fails),
    ("updates: keep offering a downloaded version while a newer one downloads", newer_while_ready),
    ("updates: ask a version already waiting to take over, and offer it meanwhile", already_waiting),
    ("updates: check as the page opens and when it comes back into view, not too often", checks_on_view),
    ("updates: check regularly while the page stays open, quietly when offline", checks_regularly),
    ("updates: check on request and say when StatLab is up to date", up_to_date),
    ("updates: report a new version announced just after the server answered", late_announcement),
    ("updates: check on request and download a new version found", request_finds),
    ("updates: say when a requested check cannot reach the server, until one works", unreachable),
    ("updates: keep the app working when registration fails", registration_fails),
];

/// Stand-ins for the browser's objects, and `registerUpdates` from the interface's own module, with
/// short waits: a new version announces itself within ANNOUNCE ms, unasked checks come at least
/// QUIET ms apart, and the page checks every EVERY ms while it stays open.
const PRELUDE: &str = r#"
const starter = document.querySelector('script[src*="/start-"]').src;
const source = (await (await fetch(starter)).text()).match(/from "([^"]+statlab_interface-[^"]+\.js)"/)[1];
const { registerUpdates } = await import(source);
class FakeWorker extends EventTarget {
  state = 'installing'; messages = [];
  postMessage(message) { this.messages.push(message) }
  become(state) { this.state = state; this.dispatchEvent(new Event('statechange')) }
}
class FakeRegistration extends EventTarget {
  installing = null; waiting = null; updates = 0; onUpdate = () => Promise.resolve();
  update() { this.updates += 1; return this.onUpdate() }
  install(worker) { this.installing = worker; this.dispatchEvent(new Event('updatefound')) }
}
class FakeContainer extends EventTarget {
  constructor(controlled) { super(); this.controller = controlled ? {} : null; this.registration = new FakeRegistration(); this.registered = []; this.onRegister = () => Promise.resolve(this.registration) }
  register(url, options) { this.registered.push([url, options]); return this.onRegister() }
  takeOver() { this.controller = {}; this.dispatchEvent(new Event('controllerchange')) }
}
class FakePage extends EventTarget {
  visibilityState = 'visible';
  show(state) { this.visibilityState = state; this.dispatchEvent(new Event('visibilitychange')) }
}
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const ANNOUNCE = 150, QUIET = 600, EVERY = 2000;
const settle = () => wait(ANNOUNCE + 100);
function start(container, page = new FakePage()) {
  let reloads = 0;
  const update = registerUpdates(container, { reload: () => { reloads += 1 }, page, announceWithin: ANNOUNCE, quietGap: QUIET, checkEvery: EVERY });
  return { update, page, reloads: () => reloads };
}
"#;

/// Runs `body` after the prelude in the app's page and gives what it returns.
fn run(site: &Site, body: &str) -> Result<Value> {
    let mut page: Page = site.open(Setup::default())?;
    page.find(None, "menubar", super::Name::Is("Main menu"))?;
    let value = page.eval(&format!("(async () => {{ {PRELUDE}\n{body} }})()"))?;
    page.no_errors()?;
    Ok(value)
}

fn check(site: &Site, body: &str, expected: Value) -> Result<()> {
    let found = run(site, body)?;
    if found == expected { Ok(()) } else { Err(format!("expected {expected}, found {found}")) }
}

fn registers(site: &Site) -> Result<()> {
    check(
        site,
        "const container = new FakeContainer(false); const { update } = start(container); const before = update.status;
         await settle(); return [before, container.registered, update.status];",
        json!(["off", [["/sw.js", { "updateViaCache": "none" }]], "idle"]),
    )
}

fn first_visit(site: &Site) -> Result<()> {
    check(
        site,
        "const container = new FakeContainer(false); const { update, reloads } = start(container); await settle();
         const worker = new FakeWorker(); container.registration.install(worker); worker.become('installed'); container.takeOver();
         return [update.status, reloads(), container.registration.updates];",
        json!(["idle", 0, 0]),
    )
}

fn offers_and_switches(site: &Site) -> Result<()> {
    check(
        site,
        "const container = new FakeContainer(true); const { update, reloads } = start(container);
         let heard = 0; update.subscribe(() => { heard += 1 }); await settle();
         const worker = new FakeWorker(); container.registration.install(worker); const downloading = update.status;
         worker.become('installed'); const ready = update.status;
         update.apply(); const messages = worker.messages; container.takeOver();
         return [downloading, ready, heard > 0, messages, reloads()];",
        json!(["downloading", "ready", true, [{ "type": "skip-waiting" }], 1]),
    )
}

fn download_fails(site: &Site) -> Result<()> {
    check(
        site,
        "const container = new FakeContainer(true); const { update } = start(container); await settle();
         const worker = new FakeWorker(); container.registration.install(worker); worker.become('redundant'); return update.status;",
        json!("failed"),
    )
}

fn newer_while_ready(site: &Site) -> Result<()> {
    check(
        site,
        "const container = new FakeContainer(true); const { update } = start(container); await settle();
         const first = new FakeWorker(); container.registration.install(first); first.become('installed');
         const second = new FakeWorker(); container.registration.install(second); const a = update.status;
         first.become('redundant'); const b = update.status; second.become('installed'); update.apply();
         return [a, b, first.messages, second.messages];",
        json!(["ready", "ready", [], [{ "type": "skip-waiting" }]]),
    )
}

fn already_waiting(site: &Site) -> Result<()> {
    check(
        site,
        "const container = new FakeContainer(true); const waiting = new FakeWorker(); container.registration.waiting = waiting;
         const { update } = start(container); await settle(); return [update.status, waiting.messages];",
        json!(["ready", [{ "type": "take-over-if-alone" }]]),
    )
}

fn checks_on_view(site: &Site) -> Result<()> {
    check(
        site,
        "const container = new FakeContainer(true); const { page } = start(container); await settle();
         const checks = () => container.registration.updates; const opened = checks();
         page.show('hidden'); page.show('visible'); const soon = checks();
         await wait(QUIET); page.show('hidden'); const hidden = checks(); page.show('visible');
         return [opened, soon, hidden, checks()];",
        json!([1, 1, 1, 2]),
    )
}

fn checks_regularly(site: &Site) -> Result<()> {
    check(
        site,
        "const container = new FakeContainer(true); container.registration.onUpdate = () => Promise.reject(new Error('offline'));
         const { update } = start(container); await settle(); await wait(EVERY); await settle();
         return [container.registration.updates, update.status];",
        json!([2, "idle"]),
    )
}

fn up_to_date(site: &Site) -> Result<()> {
    check(
        site,
        "const container = new FakeContainer(true); const { update } = start(container); await settle();
         update.check(); const asked = update.status; const checks = container.registration.updates;
         await wait(ANNOUNCE - 100); const meanwhile = update.status; await wait(200);
         return [asked, checks, meanwhile, update.status];",
        json!(["checking", 2, "checking", "latest"]),
    )
}

fn late_announcement(site: &Site) -> Result<()> {
    check(
        site,
        "const container = new FakeContainer(true); const { update } = start(container); await settle();
         update.check(); await wait(ANNOUNCE / 3); container.registration.install(new FakeWorker()); await settle();
         return update.status;",
        json!("downloading"),
    )
}

fn request_finds(site: &Site) -> Result<()> {
    check(
        site,
        "const container = new FakeContainer(true); const { update } = start(container); await settle();
         const worker = new FakeWorker(); container.registration.onUpdate = () => { container.registration.install(worker); return Promise.resolve() };
         update.check(); await settle(); const found = update.status; update.check(); const checks = container.registration.updates;
         worker.become('installed'); return [found, checks, update.status];",
        json!(["downloading", 2, "ready"]),
    )
}

fn unreachable(site: &Site) -> Result<()> {
    check(
        site,
        "const container = new FakeContainer(true); const { update, page } = start(container); await settle();
         container.registration.onUpdate = () => { container.registration.onUpdate = () => Promise.resolve(); return Promise.reject(new Error('offline')) };
         update.check(); await settle(); const failed = update.status;
         await wait(QUIET); page.show('visible'); await settle(); return [failed, update.status];",
        json!(["failed", "latest"]),
    )
}

fn registration_fails(site: &Site) -> Result<()> {
    check(
        site,
        "const container = new FakeContainer(false); container.onRegister = () => Promise.reject(new Error('blocked'));
         const { update } = start(container); await settle(); update.check(); return update.status;",
        json!("off"),
    )
}
