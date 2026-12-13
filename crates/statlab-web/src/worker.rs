//! The engine's worker, a translation of v1's `src/engine/engine.worker.ts`: the page
//! (`ui/engine.rs`) sends each request with its id, and the worker answers `done` with the
//! outcome, or `error`.
//!
//! `cargo xtask build` writes the worker's script: wasm-bindgen's glue, a list that keeps the
//! requests that arrive while the WebAssembly loads, and a call to `serve` with them once it has.
//! If it can't load, the script throws, and the page fails the waiting runs as v1 did when the
//! engine could not start; its next run starts a new worker, which tries again.
//!
//! Where it differs from v1: the requests run as they come rather than through a promise chain,
//! which is the same order; and a bug in the engine (a panic, after which WebAssembly's memory can't
//! be trusted) is reported from the panic hook, with `restart`, just before the WebAssembly stops,
//! where v1 caught the trap. A trap that is not a panic (running out of memory aborts without the
//! hook) reaches the worker's `error` event instead, which answers the request it stopped, with
//! the browser's message and `restart`, as v1's catch did.

use std::cell::Cell;

use js_sys::{Array, Function, JSON, Object, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

thread_local! {
    /// The request being run, for the panic hook.
    static CURRENT: Cell<Option<f64>> = const { Cell::new(None) };
}

fn set(target: &JsValue, key: &str, value: &JsValue) {
    _ = Reflect::set(target, &key.into(), value);
}

fn get(target: &JsValue, key: &str) -> JsValue {
    Reflect::get(target, &key.into()).unwrap_or(JsValue::UNDEFINED)
}

fn post(message: &JsValue) {
    let scope = js_sys::global();
    if let Ok(post) = get(&scope, "postMessage").dyn_into::<Function>() {
        _ = post.call1(&scope, message);
    }
}

fn error(id: f64, message: &str, restart: bool) -> JsValue {
    error_with(id, &message.into(), restart)
}

/// The reply `error`, with a message already in JavaScript (so a trap's needs no memory here).
fn error_with(id: f64, message: &JsValue, restart: bool) -> JsValue {
    let reply: JsValue = Object::new().into();
    set(&reply, "type", &"error".into());
    set(&reply, "id", &id.into());
    set(&reply, "message", message);
    if restart {
        set(&reply, "restart", &true.into());
    }
    reply
}

/// Runs one request and answers it.
fn answer(request: &JsValue) {
    let id = get(request, "id").as_f64().unwrap_or(-1.0);
    let call = get(request, "call");
    let command = get(&call, "command").as_string().unwrap_or_default();
    let input = JSON::stringify(&get(&call, "input")).ok().and_then(|text| text.as_string()).unwrap_or_else(|| "null".to_owned());
    CURRENT.with(|current| current.set(Some(id)));
    let outcome = statlab_engine::run(&command, &input);
    CURRENT.with(|current| current.set(None));
    let reply = match outcome
        .map_err(|error| error.to_string())
        .and_then(|text| JSON::parse(&text).map_err(|_| "The engine gave a result that is not JSON.".to_owned()))
    {
        Ok(value) => {
            let outcome: JsValue = Object::new().into();
            set(&outcome, "value", &value);
            set(&outcome, "stdout", &"".into());
            let reply: JsValue = Object::new().into();
            set(&reply, "type", &"done".into());
            set(&reply, "id", &id.into());
            set(&reply, "outcome", &outcome);
            reply
        }
        Err(message) => error(id, &message, false),
    };
    post(&reply);
}

/// Answers the requests that came while the WebAssembly loaded (`waiting`, their data in order),
/// then every one that comes.
#[wasm_bindgen]
pub fn serve(waiting: Array) {
    std::panic::set_hook(Box::new(|info| {
        if let Some(id) = CURRENT.with(Cell::take) {
            post(&error(id, &info.to_string(), true));
        }
    }));
    let scope = js_sys::global();
    // The page hears of a bug from the message above, and of any other trap from this one, which
    // answers the request it stopped (a panic has already answered it); the error stays here.
    let quiet = Closure::<dyn Fn(JsValue)>::new(|event: JsValue| {
        if let Some(id) = CURRENT.with(Cell::take) {
            post(&error_with(id, &get(&event, "message"), true));
        }
        if let Ok(prevent) = get(&event, "preventDefault").dyn_into::<Function>() {
            _ = prevent.call0(&event);
        }
    });
    let on_message = Closure::<dyn Fn(JsValue)>::new(|event: JsValue| answer(&get(&event, "data")));
    if let Ok(listen) = get(&scope, "addEventListener").dyn_into::<Function>() {
        _ = listen.call2(&scope, &"error".into(), quiet.as_ref());
    }
    set(&scope, "onmessage", on_message.as_ref());
    // They last as long as the worker.
    quiet.forget();
    on_message.forget();
    for request in waiting.iter() {
        answer(&request);
    }
}
