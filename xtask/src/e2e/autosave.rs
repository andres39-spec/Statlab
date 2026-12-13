//! Autosave in the browser (statlab-web's `ui/autosave.rs`, v1's `browserRecord`): IndexedDB with a
//! localStorage backup written as the page closes, through the interface module's own
//! `recordStore` on a page where the app is not running, with Chromium's own IndexedDB (v1's
//! src/data/browserStore.test.ts, which gave jsdom one in memory).

use serde_json::{Value, json};

use super::{Setup, Site, Test};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("autosave: save into IndexedDB and load it back, with its time", saves_and_loads),
    ("autosave: load nothing from an empty database", empty),
    ("autosave: open the database once for the whole visit", opens_once),
    ("autosave: take a newer backup, write it to the database and remove it", newer_backup),
    ("autosave: keep an older backup until a later save supersedes it", older_backup),
    ("autosave: as the page closes, write the backup at once and the database after", flush),
    ("autosave: skip the backup of a record over 3,000,000 characters", large),
    ("autosave: try the database again after it failed to open", failed_open),
    ("autosave: without IndexedDB, load only a backup and save nothing", no_indexeddb),
];

/// A store of strings under the key "test", with Date.now, the opens of the database and what it
/// holds under our control.
const STORE: &str = r#"
const { recordStore } = module;
const BACKUP = 'statlab.testBackup';
const store = () => recordStore('test', BACKUP, (value, savedAt) => ({ savedAt, value }),
  (data) => (data && typeof data.savedAt === 'number' && typeof data.value === 'string' ? data : null));
let now = 0;
Date.now = () => now;
const factory = { opens: 0, failNext: false };
const open = indexedDB.open.bind(indexedDB);
indexedDB.open = (name, version) => {
  factory.opens += 1;
  if (JSON.stringify([name, version]) !== '["statlab",1]') throw new Error(`opened ${name} ${version}`);
  if (!factory.failNext) return open(name, version);
  factory.failNext = false;
  const request = { result: undefined, error: null, onsuccess: null, onerror: null, onupgradeneeded: null };
  setTimeout(() => { request.error = new Error('blocked'); request.onerror?.() });
  return request;
};
function stored() {
  return new Promise((done, failed) => {
    const request = open('statlab', 1);
    request.onupgradeneeded = () => request.result.createObjectStore('autosave');
    request.onerror = () => failed(request.error);
    request.onsuccess = () => {
      const db = request.result;
      const get = db.transaction('autosave', 'readonly').objectStore('autosave').get('test');
      get.onsuccess = () => { db.close(); done(get.result ?? null) };
      get.onerror = () => failed(get.error);
    };
  });
}
const backup = () => localStorage.getItem(BACKUP);
const setBackup = (savedAt, value) => localStorage.setItem(BACKUP, JSON.stringify({ savedAt, value }));
const settled = () => new Promise((done) => setTimeout(done, 50));
"#;

fn check(site: &Site, body: &str, expected: Value) -> Result<()> {
    let mut page = site.open(Setup { path: "/learn/", ..Setup::default() })?;
    let found = page.eval(&format!("(async () => {{ {}\n{STORE}\n{body} }})()", super::shell::PRELUDE))?;
    page.no_errors()?;
    if found == expected { Ok(()) } else { Err(format!("expected {expected}, found {found}")) }
}

fn saves_and_loads(site: &Site) -> Result<()> {
    check(
        site,
        "now = 1000; await store().save('first');
         return [await stored(), await store().load(), backup()];",
        json!([{ "savedAt": 1000, "value": "first" }, "first", null]),
    )
}

fn empty(site: &Site) -> Result<()> {
    check(site, "return await store().load();", json!(null))
}

fn opens_once(site: &Site) -> Result<()> {
    check(
        site,
        "const records = store(); await records.save('a'); await records.save('b'); await records.load();
         return factory.opens;",
        json!(1),
    )
}

fn newer_backup(site: &Site) -> Result<()> {
    check(
        site,
        "now = 100; await store().save('older'); setBackup(200, 'newer');
         const loaded = await store().load();
         return [loaded, await stored(), backup()];",
        json!(["newer", { "savedAt": 200, "value": "newer" }, null]),
    )
}

fn older_backup(site: &Site) -> Result<()> {
    check(
        site,
        "now = 200; await store().save('newer'); setBackup(100, 'older');
         const records = store(); const loaded = await records.load(); const kept = backup() !== null;
         now = 300; await records.save('latest');
         return [loaded, kept, backup()];",
        json!(["newer", true, null]),
    )
}

fn flush(site: &Site) -> Result<()> {
    check(
        site,
        "now = 500; const records = store(); records.flush('closing');
         const first = JSON.parse(backup() ?? 'null');
         await settled();
         return [first, await stored(), backup()];",
        json!([{ "savedAt": 500, "value": "closing" }, { "savedAt": 500, "value": "closing" }, null]),
    )
}

fn large(site: &Site) -> Result<()> {
    check(
        site,
        "now = 500; const records = store(); const big = 'x'.repeat(3_000_001);
         records.flush(big); const skipped = backup();
         await settled(); const saved = (await stored()).value === big;
         const fits = 'x'.repeat(3_000_000 - JSON.stringify({ savedAt: 500, value: '' }).length);
         records.flush(fits); const kept = backup() !== null;
         await settled();
         return [skipped, saved, kept];",
        json!([null, true, true]),
    )
}

fn failed_open(site: &Site) -> Result<()> {
    check(
        site,
        "factory.failNext = true; const records = store(); setBackup(100, 'backup');
         const loaded = await records.load();
         now = 300; await records.save('saved');
         return [loaded, factory.opens, await stored()];",
        json!(["backup", 2, { "savedAt": 300, "value": "saved" }]),
    )
}

fn no_indexeddb(site: &Site) -> Result<()> {
    check(
        site,
        "Object.defineProperty(window, 'indexedDB', { value: undefined, configurable: true });
         setBackup(100, 'left earlier');
         const records = store(); const loaded = await records.load();
         localStorage.clear();
         await records.save('ignored'); records.flush('ignored');
         await settled();
         return [loaded, backup(), await records.load()];",
        json!(["left earlier", null, null]),
    )
}
