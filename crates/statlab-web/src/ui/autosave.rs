//! Autosave in the browser's IndexedDB, a translation of `browserRecord` in v1's
//! src/data/storage.ts: on this computer only, nothing is uploaded. As the page closes, a
//! synchronous localStorage backup covers a write that may not finish; loading takes whichever copy
//! is newer. Fails quietly where storage is blocked (private windows); the app still works.
//!
//! Each kind of record (the worksheet, the rest of the project) has its own database key and backup
//! key, and its JSON form is the caller's: `write(value, savedAt)` gives the record to store,
//! `read(data)` gives `{ savedAt, value }` back, or null. The browser's `indexedDB` and
//! `localStorage` are reached through their JavaScript names, as v1 reaches them.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use js_sys::{Function, Promise, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, future_to_promise, spawn_local};

const DB_NAME: &str = "statlab";
const STORE: &str = "autosave";
/// Larger records skip the backup: localStorage holds only a few megabytes.
const BACKUP_MAX_CHARS: u32 = 3_000_000;

fn get(target: &JsValue, key: &str) -> Result<JsValue, JsValue> {
    Reflect::get(target, &JsValue::from_str(key))
}

fn set(target: &JsValue, key: &str, value: &JsValue) {
    let _ = Reflect::set(target, &JsValue::from_str(key), value);
}

fn call(target: &JsValue, method: &str, args: &[&JsValue]) -> Result<JsValue, JsValue> {
    let function: Function = get(target, method)?.dyn_into()?;
    let list = js_sys::Array::new();
    for arg in args {
        list.push(arg);
    }
    function.apply(target, &list)
}

fn global() -> JsValue {
    js_sys::global().into()
}

/// A record's time and value, as `read` gives them.
struct Saved {
    saved_at: f64,
    record: JsValue,
}

impl Saved {
    fn of(record: JsValue) -> Option<Saved> {
        if record.is_null() || record.is_undefined() {
            return None;
        }
        let saved_at = get(&record, "savedAt").ok()?.as_f64()?;
        Some(Saved { saved_at, record })
    }

    fn value(&self) -> JsValue {
        get(&self.record, "value").unwrap_or(JsValue::NULL)
    }
}

struct Inner {
    key: String,
    backup_key: String,
    write: Function,
    read: Function,
    /// One connection for the whole visit, so a save as the page closes starts at once.
    connection: RefCell<Option<Promise>>,
    /// When the backup in localStorage was taken, if there is one.
    backup_at: Cell<Option<f64>>,
}

/// The database, opened once and kept; a failure lets the next call try again.
fn database(inner: &Rc<Inner>) -> Promise {
    if let Some(connection) = inner.connection.borrow().as_ref() {
        return connection.clone();
    }
    let opening = Promise::new(&mut |resolve, reject| {
        let request =
            get(&global(), "indexedDB").and_then(|factory| call(&factory, "open", &[&JsValue::from_str(DB_NAME), &JsValue::from_f64(1.0)]));
        let request = match request {
            Ok(request) => request,
            Err(error) => {
                let _ = reject.call1(&JsValue::NULL, &error);
                return;
            }
        };
        let upgrading = request.clone();
        let upgrade = Closure::<dyn FnMut()>::new(move || {
            if let Ok(db) = get(&upgrading, "result") {
                let _ = call(&db, "createObjectStore", &[&JsValue::from_str(STORE)]);
            }
        });
        let succeeded = request.clone();
        let success = Closure::<dyn FnMut()>::new(move || {
            let _ = resolve.call1(&JsValue::NULL, &get(&succeeded, "result").unwrap_or(JsValue::NULL));
        });
        let failed = request.clone();
        let error = Closure::<dyn FnMut()>::new(move || {
            let _ = reject.call1(&JsValue::NULL, &get(&failed, "error").unwrap_or(JsValue::NULL));
        });
        set(&request, "onupgradeneeded", &upgrade.into_js_value());
        set(&request, "onsuccess", &success.into_js_value());
        set(&request, "onerror", &error.into_js_value());
    });
    let forget = Rc::clone(inner);
    let failed = Closure::<dyn FnMut(JsValue) -> JsValue>::new(move |error: JsValue| {
        *forget.connection.borrow_mut() = None;
        Promise::reject(&error).into()
    })
    .into_js_value();
    let connection: Promise = call(&opening, "catch", &[&failed]).map(JsCast::unchecked_into).unwrap_or(opening);
    *inner.connection.borrow_mut() = Some(connection.clone());
    connection
}

/// Runs one request in a transaction of its own: its result once the transaction completes.
async fn run(inner: &Rc<Inner>, mode: &str, action: impl FnOnce(&JsValue) -> Result<JsValue, JsValue>) -> Result<JsValue, JsValue> {
    let db = JsFuture::from(database(inner)).await?;
    let tx = call(&db, "transaction", &[&JsValue::from_str(STORE), &JsValue::from_str(mode)])?;
    let store = call(&tx, "objectStore", &[&JsValue::from_str(STORE)])?;
    let request = action(&store)?;
    let done = Promise::new(&mut |resolve, reject| {
        let finished = request.clone();
        let complete = Closure::<dyn FnMut()>::new(move || {
            let _ = resolve.call1(&JsValue::NULL, &get(&finished, "result").unwrap_or(JsValue::UNDEFINED));
        });
        let failing = tx.clone();
        let fail = Closure::<dyn FnMut()>::new(move || {
            let _ = reject.call1(&JsValue::NULL, &get(&failing, "error").unwrap_or(JsValue::NULL));
        })
        .into_js_value();
        set(&tx, "oncomplete", &complete.into_js_value());
        set(&tx, "onerror", &fail);
        set(&tx, "onabort", &fail);
    });
    JsFuture::from(done).await
}

fn local_storage() -> Result<JsValue, JsValue> {
    get(&global(), "localStorage")
}

fn read_backup(inner: &Inner) -> Option<Saved> {
    let text = call(&local_storage().ok()?, "getItem", &[&JsValue::from_str(&inner.backup_key)]).ok()?.as_string()?;
    if text.is_empty() {
        return None;
    }
    let data = js_sys::JSON::parse(&text).ok()?;
    Saved::of(inner.read.call1(&JsValue::NULL, &data).ok()?)
}

fn remove_backup(key: &str) {
    // Storage blocked: nothing to remove.
    if let Ok(storage) = local_storage() {
        let _ = call(&storage, "removeItem", &[&JsValue::from_str(key)]);
    }
}

async fn save(inner: Rc<Inner>, value: JsValue, saved_at: f64) {
    let written = async {
        let record = inner.write.call2(&JsValue::NULL, &value, &JsValue::from_f64(saved_at))?;
        let key = JsValue::from_str(&inner.key);
        run(&inner, "readwrite", |store| call(store, "put", &[&record, &key])).await
    };
    // Not saved; the next change tries again.
    if written.await.is_ok()
        && let Some(backup_at) = inner.backup_at.get()
        && backup_at <= saved_at
    {
        remove_backup(&inner.backup_key);
        inner.backup_at.set(None);
    }
}

/// Where one kind of record is kept between visits (v1's `RecordStore`).
#[wasm_bindgen]
pub struct RecordStore {
    inner: Rc<Inner>,
    /// False where the browser has no IndexedDB: then only a backup left earlier can load.
    available: bool,
}

#[wasm_bindgen]
impl RecordStore {
    /// The newer of the database's copy and the backup, as a promise of the value or null. A newer
    /// backup is written to the database first.
    pub fn load(&self) -> Promise {
        let inner = Rc::clone(&self.inner);
        let available = self.available;
        future_to_promise(async move {
            if !available {
                return Ok(read_backup(&inner).map_or(JsValue::NULL, |saved| saved.value()));
            }
            let key = JsValue::from_str(&inner.key);
            let stored = match run(&inner, "readonly", |store| call(store, "get", &[&key])).await {
                Ok(data) => Saved::of(inner.read.call1(&JsValue::NULL, &data)?),
                Err(_) => None,
            };
            let backup = read_backup(&inner);
            inner.backup_at.set(backup.as_ref().map(|saved| saved.saved_at));
            let newest = match (stored, backup) {
                (None, None) => None,
                (Some(stored), None) => Some((stored, false)),
                (None, Some(backup)) => Some((backup, true)),
                (Some(stored), Some(backup)) => Some(if backup.saved_at > stored.saved_at { (backup, true) } else { (stored, false) }),
            };
            Ok(match newest {
                Some((saved, from_backup)) => {
                    if from_backup {
                        save(Rc::clone(&inner), saved.value(), saved.saved_at).await;
                    }
                    saved.value()
                }
                None => JsValue::NULL,
            })
        })
    }

    /// Saves the value now, as a promise that never fails.
    pub fn save(&self, value: JsValue) -> Promise {
        let inner = Rc::clone(&self.inner);
        let available = self.available;
        future_to_promise(async move {
            if available {
                save(inner, value, js_sys::Date::now()).await;
            }
            Ok(JsValue::UNDEFINED)
        })
    }

    /// Saves right now, synchronously where possible, as the page closes: a backup in localStorage,
    /// then the database.
    pub fn flush(&self, value: JsValue) {
        if !self.available {
            return;
        }
        let inner = &self.inner;
        let saved_at = js_sys::Date::now();
        // Too big or blocked: the IndexedDB save below is the only copy.
        let backed_up = (|| -> Result<(), JsValue> {
            let record = inner.write.call2(&JsValue::NULL, &value, &JsValue::from_f64(saved_at))?;
            let text = js_sys::JSON::stringify(&record)?;
            if text.length() <= BACKUP_MAX_CHARS {
                call(&local_storage()?, "setItem", &[&JsValue::from_str(&inner.backup_key), &text.into()])?;
                inner.backup_at.set(Some(saved_at));
            }
            Ok(())
        })();
        let _ = backed_up;
        spawn_local(save(Rc::clone(inner), value, saved_at));
    }
}

/// A store for one kind of record: `key` in the database, `backupKey` in localStorage, and its JSON
/// form (`write(value, savedAt)` and `read(data)`, which gives `{ savedAt, value }` or null).
#[wasm_bindgen(js_name = recordStore)]
pub fn record_store(key: String, backup_key: String, write: Function, read: Function) -> RecordStore {
    let available = get(&global(), "indexedDB").is_ok_and(|factory| !factory.is_undefined());
    let inner = Inner { key, backup_key, write, read, connection: RefCell::new(None), backup_at: Cell::new(None) };
    RecordStore { inner: Rc::new(inner), available }
}
