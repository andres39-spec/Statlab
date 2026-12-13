//! StatLab's service worker, a translation of v1's `src/sw/sw.ts`: keeps the app working without
//! internet after the first visit.
//!
//! - Install: caches this build's page, scripts, styles, fonts and icons (`cargo xtask build` lists
//!   them).
//! - Fetch: answers the app from that cache, the engine's WebAssembly included. Everything else goes
//!   to the network.
//! - Activate: deletes the caches of older builds, and the Python engine's from before M1.
//!
//! A new build waits until the page asks it to take over (`ui/updates.rs`): when the user chooses
//! Reload, or at once when the app opens on an older build and no other app window is open.
//!
//! `cargo xtask build` writes /sw.js: wasm-bindgen's glue, this WebAssembly inline, compiled at
//! once, and a call to `serve` with the build's version and files. The worker must add its
//! listeners while its script first runs, which is why the WebAssembly is inline rather than
//! fetched.

use std::rc::Rc;

use js_sys::{Array, Promise, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, future_to_promise};
use web_sys::{
    Cache, CacheStorage, Client, ClientQueryOptions, ClientType, ExtendableEvent, ExtendableMessageEvent, FetchEvent, Request,
    RequestCache, RequestInit, Response, ServiceWorkerGlobalScope, Url,
};

use crate::routes::{Request as Route, Strategy, app_cache_name, may_take_over, stale_caches, strategy_for};

struct Config {
    app_cache: String,
    paths: Vec<String>,
    origin: String,
}

fn scope() -> ServiceWorkerGlobalScope {
    js_sys::global().unchecked_into()
}

fn caches() -> Result<CacheStorage, JsValue> {
    scope().caches()
}

async fn open(name: &str) -> Result<Cache, JsValue> {
    Ok(JsFuture::from(caches()?.open(name)).await?.unchecked_into())
}

/// An address's origin and path, as `URL` splits it.
fn split(address: &str) -> Option<(String, String)> {
    let url = Url::new(address).ok()?;
    Some((url.origin(), url.pathname()))
}

async fn precache(config: Rc<Config>) -> Result<JsValue, JsValue> {
    let cache = open(&config.app_cache).await?;
    let puts = config.paths.iter().map(|path| {
        let cache = cache.clone();
        let path = path.clone();
        future_to_promise(async move {
            // Files under /assets/ have a content hash in their names, so the HTTP cache's copy is
            // right; the page and icons are checked with the server first.
            let init = RequestInit::new();
            init.set_cache(if path.starts_with("/assets/") { RequestCache::Default } else { RequestCache::NoCache });
            let request = Request::new_with_str_and_init(&path, &init)?;
            let response: Response = JsFuture::from(scope().fetch_with_request(&request)).await?.unchecked_into();
            if !response.ok() {
                return Err(js_sys::Error::new(&format!("Could not cache {path}: HTTP {}", response.status())).into());
            }
            JsFuture::from(cache.put_with_str(&path, &response)).await
        })
    });
    JsFuture::from(Promise::all(&puts.collect::<Array>())).await
}

async fn activate(config: Rc<Config>) -> Result<JsValue, JsValue> {
    let names: Vec<String> = Array::from(&JsFuture::from(caches()?.keys()).await?).iter().filter_map(|name| name.as_string()).collect();
    let stale = stale_caches(&names, std::slice::from_ref(&config.app_cache));
    let deletes: Array =
        stale.iter().map(|name| caches().map(|caches| JsValue::from(caches.delete(name))).unwrap_or(JsValue::UNDEFINED)).collect();
    JsFuture::from(Promise::all(&deletes)).await?;
    // Take charge of the open pages right away.
    JsFuture::from(scope().clients().claim()).await
}

async fn take_over_if_alone(origin: String) -> Result<JsValue, JsValue> {
    let options = ClientQueryOptions::new();
    options.set_type(ClientType::Window);
    options.set_include_uncontrolled(true);
    let clients = Array::from(&JsFuture::from(scope().clients().match_all_with_options(&options)).await?);
    let windows: Vec<(String, String)> = clients.iter().filter_map(|client| split(&client.unchecked_into::<Client>().url())).collect();
    if may_take_over(&windows, &origin) {
        JsFuture::from(scope().skip_waiting()?).await?;
    }
    Ok(JsValue::UNDEFINED)
}

async fn respond(config: Rc<Config>, request: Request, strategy: Strategy) -> Result<JsValue, JsValue> {
    let cache = open(&config.app_cache).await?;
    let key = if strategy == Strategy::App { "/".to_owned() } else { split(&request.url()).map(|(_, path)| path).unwrap_or_default() };
    let cached = JsFuture::from(cache.match_with_str(&key)).await?;
    if cached.is_undefined() || cached.is_null() { JsFuture::from(scope().fetch_with_request(&request)).await } else { Ok(cached) }
}

fn listen<E: JsCast + 'static>(kind: &str, handler: impl Fn(E) + 'static) {
    let closure = Closure::<dyn Fn(JsValue)>::new(move |event: JsValue| handler(event.unchecked_into()));
    _ = scope().add_event_listener_with_callback(kind, closure.as_ref().unchecked_ref());
    // The worker's listeners last as long as the worker.
    closure.forget();
}

/// Starts the worker with its build's `version` and the `paths` to cache (`{ version, paths }`).
#[wasm_bindgen]
pub fn serve(build: JsValue) {
    let version = Reflect::get(&build, &"version".into()).ok().and_then(|value| value.as_string()).unwrap_or_default();
    let paths = Reflect::get(&build, &"paths".into())
        .map(|paths| Array::from(&paths).iter().filter_map(|path| path.as_string()).collect())
        .unwrap_or_default();
    let config = Rc::new(Config { app_cache: app_cache_name(&version), paths, origin: scope().location().origin() });

    let on_install = Rc::clone(&config);
    listen("install", move |event: ExtendableEvent| {
        _ = event.wait_until(&future_to_promise(precache(Rc::clone(&on_install))));
    });
    let on_activate = Rc::clone(&config);
    listen("activate", move |event: ExtendableEvent| {
        _ = event.wait_until(&future_to_promise(activate(Rc::clone(&on_activate))));
    });
    let on_message = Rc::clone(&config);
    listen("message", move |event: ExtendableMessageEvent| {
        let data = event.data();
        let kind = if data.is_object() { Reflect::get(&data, &"type".into()).ok().and_then(|kind| kind.as_string()) } else { None };
        match kind.as_deref() {
            // The user chose Reload.
            Some("skip-waiting") => {
                _ = scope().skip_waiting();
            }
            // An app page has just opened on the older build while this one waited (a phone
            // resumes apps rather than reopening them): take over now, unless another app window
            // is open.
            Some("take-over-if-alone") => {
                _ = event.wait_until(&future_to_promise(take_over_if_alone(on_message.origin.clone())));
            }
            _ => {}
        }
    });
    let on_fetch = config;
    listen("fetch", move |event: FetchEvent| {
        let request = event.request();
        let Some((origin, path)) = split(&request.url()) else { return };
        let mode = Reflect::get(&request, &"mode".into()).ok().and_then(|mode| mode.as_string()).unwrap_or_default();
        let route = Route { origin: &origin, path: &path, mode: &mode, method: &request.method() };
        let strategy = strategy_for(&route, &on_fetch.origin, &on_fetch.paths);
        if strategy != Strategy::Network {
            _ = event.respond_with(&future_to_promise(respond(Rc::clone(&on_fetch), request, strategy)));
        }
    });
}
