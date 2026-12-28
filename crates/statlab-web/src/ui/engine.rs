//! The analyses' engine, a translation of v1's `src/engine/engine.ts`: the Rust engine runs in a web
//! worker that the page makes when it is first needed (`make_worker`), so long analyses leave the
//! interface responsive. The worker (`crate::worker`, in the engine's WebAssembly) answers each request
//! with its id: `done` with the outcome, or `error`, which may ask for a new worker.
//!
//! The worker is any object with `postMessage`, `terminate`, `onmessage` and `onerror`, so the
//! tests can stand in for it, as v1's `WorkerLike`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use js_sys::Function;
use statlab_data::json::{Js, parse};
use wasm_bindgen::prelude::*;

use super::{get, object};

/// Why a run gave no result (`EngineError`): the engine could not start, or the command reported
/// an error. `python` is the name projects have stored for the second since v1, whose engine was
/// Python.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EngineError {
    pub reason: &'static str,
    pub message: String,
}

type Done = Box<dyn FnOnce(Result<Js, EngineError>)>;

struct Pending {
    request: JsValue,
    done: Done,
}

struct Running {
    worker: JsValue,
    /// Its handlers, kept while it is the engine's worker.
    _listeners: [Closure<dyn Fn(JsValue)>; 2],
}

#[derive(Default)]
struct State {
    worker: Option<Running>,
    next_id: u32,
    pending: BTreeMap<u32, Pending>,
    /// Counts the workers made, so a replaced one's late answers are ignored.
    generation: u32,
}

/// The engine (`createEngine`), cloned cheaply.
#[derive(Clone)]
pub(crate) struct Engine {
    make_worker: Rc<Function>,
    state: Rc<RefCell<State>>,
}

fn call(target: &JsValue, method: &str, args: &[&JsValue]) {
    if let Ok(function) = get(target, method).dyn_into::<Function>() {
        _ = match args {
            [] => function.call0(target),
            [a] => function.call1(target, a),
            _ => function.call2(target, args[0], args[1]),
        };
    }
}

/// A JavaScript value as JSON text read back as JavaScript would (`JSON.stringify` then `parse`).
fn to_js(value: &JsValue) -> Js {
    js_sys::JSON::stringify(value).ok().and_then(|text| text.as_string()).and_then(|text| parse(&text).ok()).unwrap_or(Js::Null)
}

/// Stop a worker being replaced, and stop listening to it: its listeners are dropped with it, so
/// an answer it still sends must not reach them (the generation check in `answer` is v1's guard;
/// a dropped closure would throw before reaching it).
fn retire(worker: &JsValue) {
    _ = js_sys::Reflect::set(worker, &"onmessage".into(), &JsValue::NULL);
    _ = js_sys::Reflect::set(worker, &"onerror".into(), &JsValue::NULL);
    call(worker, "terminate", &[]);
}

impl Engine {
    pub fn new(make_worker: Function) -> Engine {
        Engine { make_worker: Rc::new(make_worker), state: Rc::default() }
    }

    /// The worker crashed: every waiting run fails, since one of them may be the cause, and the
    /// next one starts a new worker.
    fn fail(&self, message: String) {
        let pending = {
            let mut state = self.state.borrow_mut();
            if let Some(running) = state.worker.take() {
                retire(&running.worker);
            }
            std::mem::take(&mut state.pending)
        };
        for (_, waiting) in pending {
            (waiting.done)(Err(EngineError { reason: "start", message: message.clone() }));
        }
    }

    /// The Rust engine stopped: a new worker takes over what the old one had not answered.
    fn restart(&self) {
        {
            let mut state = self.state.borrow_mut();
            if let Some(running) = state.worker.take() {
                retire(&running.worker);
            }
            if state.pending.is_empty() {
                return;
            }
        }
        let worker = self.ensure_worker();
        let requests: Vec<JsValue> = self.state.borrow().pending.values().map(|waiting| waiting.request.clone()).collect();
        for request in requests {
            call(&worker, "postMessage", &[&request]);
        }
    }

    fn answer(&self, generation: u32, data: JsValue) {
        if self.state.borrow().generation != generation {
            // A replaced worker may still have answers on their way: its runs went to the new one.
            return;
        }
        let id = get(&data, "id").as_f64().unwrap_or(-1.0);
        let waiting = if id >= 0.0 { self.state.borrow_mut().pending.remove(&(id as u32)) } else { None };
        if get(&data, "type").as_string().as_deref() == Some("done") {
            if let Some(waiting) = waiting {
                (waiting.done)(Ok(to_js(&get(&get(&data, "outcome"), "value"))));
            }
            return;
        }
        let start = get(&data, "start").is_truthy();
        if let Some(waiting) = waiting {
            let message = get(&data, "message").as_string().unwrap_or_default();
            (waiting.done)(Err(EngineError { reason: if start { "start" } else { "python" }, message }));
        }
        if get(&data, "restart").is_truthy() {
            self.restart();
        }
    }

    fn ensure_worker(&self) -> JsValue {
        if let Some(running) = &self.state.borrow().worker {
            return running.worker.clone();
        }
        let worker = self.make_worker.call0(&JsValue::NULL).unwrap_or(JsValue::NULL);
        let generation = {
            let mut state = self.state.borrow_mut();
            state.generation += 1;
            state.generation
        };
        let on_message = {
            let engine = self.clone();
            Closure::<dyn Fn(JsValue)>::new(move |event: JsValue| engine.answer(generation, get(&event, "data")))
        };
        let on_error = {
            let engine = self.clone();
            Closure::<dyn Fn(JsValue)>::new(move |event: JsValue| {
                call(&event, "preventDefault", &[]);
                if engine.state.borrow().generation != generation {
                    return;
                }
                let message = get(&event, "message").as_string().filter(|message| !message.is_empty());
                engine.fail(message.unwrap_or_else(|| "The engine stopped.".to_owned()));
            })
        };
        _ = js_sys::Reflect::set(&worker, &"onmessage".into(), on_message.as_ref());
        _ = js_sys::Reflect::set(&worker, &"onerror".into(), on_error.as_ref());
        self.state.borrow_mut().worker = Some(Running { worker: worker.clone(), _listeners: [on_message, on_error] });
        worker
    }

    /// Run `command` in the Rust engine, which loads on first use, with `input` as JSON; `done`
    /// gets the result's value.
    pub fn run_rust(&self, command: &str, input: &serde_json::Value, done: impl FnOnce(Result<Js, EngineError>) + 'static) {
        let input = js_sys::JSON::parse(&input.to_string()).unwrap_or(JsValue::NULL);
        let id = {
            let mut state = self.state.borrow_mut();
            state.next_id += 1;
            state.next_id
        };
        let call_value = object(&[("command", command.into()), ("input", input)]);
        let request = object(&[("type", "rust".into()), ("id", JsValue::from_f64(id.into())), ("call", call_value)]);
        let worker = self.ensure_worker();
        self.state.borrow_mut().pending.insert(id, Pending { request: request.clone(), done: Box::new(done) });
        call(&worker, "postMessage", &[&request]);
    }
}
