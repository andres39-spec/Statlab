//! Registers the service worker that keeps StatLab working offline (src/sw/sw.ts), looks for new
//! versions, and tells the app how that stands; a translation of v1's src/app/serviceWorker.ts.
//!
//! A new version waits until this page reloads into it: switching while the page runs would leave
//! the page asking for files that only the old version had. The app offers a button for that.
//!
//! Browsers look for a new version when a page opens, but an app on a phone's Home Screen is often
//! resumed rather than opened, and its timers stop in the background. So StatLab also looks when it
//! opens and whenever it comes back into view, and the status bar has a button to look right away.
//!
//! The worker container, the registration, the workers and the page are reached through their
//! JavaScript properties and methods, as v1 reaches them, so tests can stand in for them.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use js_sys::{Function, Object, Promise, Reflect};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    // The global timers and clock, looked up when called, as v1's are (so tests can fake them).
    #[wasm_bindgen(js_name = setTimeout)]
    fn set_timeout(callback: &Function, ms: f64);
    #[wasm_bindgen(js_name = setInterval)]
    fn set_interval(callback: &Function, ms: f64);
}

fn now() -> f64 {
    js_sys::Date::now()
}

fn get(target: &JsValue, key: &str) -> JsValue {
    Reflect::get(target, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED)
}

/// Calls a method by name; an error, or a method that is not there, is `Err`.
fn call(target: &JsValue, method: &str, args: &[&JsValue]) -> Result<JsValue, JsValue> {
    let function: Function = get(target, method).dyn_into()?;
    let list = js_sys::Array::new();
    for arg in args {
        list.push(arg);
    }
    function.apply(target, &list)
}

fn listen(target: &JsValue, event: &str, handler: impl FnMut() + 'static) {
    let handler = Closure::<dyn FnMut()>::new(handler).into_js_value();
    let _ = call(target, "addEventListener", &[&JsValue::from_str(event), &handler]);
}

fn function(handler: impl FnMut() + 'static) -> Function {
    Closure::<dyn FnMut()>::new(handler).into_js_value().unchecked_into()
}

fn message(kind: &str) -> JsValue {
    let object = Object::new();
    let _ = Reflect::set(&object, &JsValue::from_str("type"), &JsValue::from_str(kind));
    object.into()
}

/// A number option, or its default.
fn number(options: &JsValue, key: &str, default: f64) -> f64 {
    get(options, key).as_f64().unwrap_or(default)
}

/// How the updates stand, as v1's `UpdateStatus`:
/// - `off`: no service worker, so nothing to check (development, or a browser that blocks it).
/// - `idle`: nothing to report.
/// - `checking`: a check the user asked for is under way.
/// - `downloading`: a new version was found and is downloading.
/// - `latest`: the last check found no newer version.
/// - `failed`: a check the user asked for, or a download, could not reach the server.
/// - `ready`: a new version is downloaded and waiting.
struct State {
    status: Cell<&'static str>,
    listeners: RefCell<Vec<(u32, Function)>>,
    next_listener: Cell<u32>,
    registration: RefCell<Option<JsValue>>,
    waiting: RefCell<Option<JsValue>>,
    last_check: Cell<f64>,
    container: JsValue,
    announce_within: f64,
}

impl State {
    fn show(&self, next: &'static str) {
        if next == self.status.get() {
            return;
        }
        self.status.set(next);
        let listeners: Vec<Function> = self.listeners.borrow().iter().map(|(_, listener)| listener.clone()).collect();
        for listener in listeners {
            let _ = listener.call0(&JsValue::NULL);
        }
    }

    fn controlled(&self) -> bool {
        let controller = get(&self.container, "controller");
        !controller.is_null() && !controller.is_undefined()
    }

    fn look(self: &Rc<Self>, asked: bool) {
        let Some(registration) = self.registration.borrow().clone() else { return };
        self.last_check.set(now());
        if asked {
            self.show("checking");
        }
        let answered = {
            let state = Rc::clone(self);
            // A new version announces itself with `updatefound`, which may come just after this.
            Closure::<dyn FnMut(JsValue)>::new(move |_| {
                let within = state.announce_within;
                let state = Rc::clone(&state);
                let later = function(move || {
                    if matches!(state.status.get(), "checking" | "failed") {
                        state.show("latest");
                    }
                });
                set_timeout(&later, within);
            })
            .into_js_value()
        };
        let unreachable = {
            let state = Rc::clone(self);
            Closure::<dyn FnMut(JsValue)>::new(move |_| {
                if state.status.get() == "checking" {
                    state.show("failed");
                }
            })
            .into_js_value()
        };
        match call(&registration, "update", &[]) {
            Ok(promise) => {
                let _ = call(&Promise::resolve(&promise), "then", &[&answered, &unreachable]);
            }
            Err(error) => {
                let _ = unreachable.unchecked_ref::<Function>().call1(&JsValue::NULL, &error);
            }
        }
    }

    fn look_quietly(self: &Rc<Self>, quiet_gap: f64) {
        if now() - self.last_check.get() >= quiet_gap {
            self.look(false);
        }
    }
}

/// StatLab's updates, as the status bar shows them (v1's `AppUpdate`).
#[wasm_bindgen]
pub struct Updates {
    state: Rc<State>,
}

#[wasm_bindgen]
impl Updates {
    /// Calls `listener` whenever the status changes; the function returned stops that.
    pub fn subscribe(&self, listener: Function) -> Function {
        let id = self.state.next_listener.get();
        self.state.next_listener.set(id + 1);
        self.state.listeners.borrow_mut().push((id, listener));
        let state = Rc::clone(&self.state);
        function(move || state.listeners.borrow_mut().retain(|(other, _)| *other != id))
    }

    #[wasm_bindgen(getter)]
    pub fn status(&self) -> String {
        self.state.status.get().to_owned()
    }

    /// Looks for a new version now. Does nothing while a check or download is under way.
    pub fn check(&self) {
        if matches!(self.state.status.get(), "idle" | "latest" | "failed") {
            self.state.look(true);
        }
    }

    /// Switches to the downloaded version; every open StatLab page then reloads.
    pub fn apply(&self) {
        if let Some(waiting) = self.state.waiting.borrow().as_ref() {
            let _ = call(waiting, "postMessage", &[&message("skip-waiting")]);
        }
    }
}

/// Registers /sw.js with `container` (the browser's `navigator.serviceWorker`) and starts looking
/// for new versions. `options` may give `reload` (default `location.reload()`), `checkEvery` (how
/// often to look while the page stays open, default an hour), `quietGap` (the shortest time between
/// two checks the user did not ask for, default a minute), `announceWithin` (how long to wait, after
/// the server answers a check, for the browser to announce a new version before saying there is
/// none, default a second: the two arrive separately) and `page` (default `document`), in ms.
#[wasm_bindgen(js_name = registerUpdates)]
pub fn register_updates(container: JsValue, options: JsValue) -> Updates {
    let global: JsValue = js_sys::global().into();
    let reload: Function = get(&options, "reload").dyn_into().unwrap_or_else(|_| {
        let location = get(&global, "location");
        function(move || {
            let _ = call(&location, "reload", &[]);
        })
    });
    let check_every = number(&options, "checkEvery", 60.0 * 60.0 * 1000.0);
    let quiet_gap = number(&options, "quietGap", 60.0 * 1000.0);
    let announce_within = number(&options, "announceWithin", 1000.0);
    let page = match get(&options, "page") {
        page if page.is_undefined() => get(&global, "document"),
        page => page,
    };
    let state = Rc::new(State {
        status: Cell::new("off"),
        listeners: RefCell::new(Vec::new()),
        next_listener: Cell::new(0),
        registration: RefCell::new(None),
        waiting: RefCell::new(None),
        last_check: Cell::new(f64::NEG_INFINITY),
        container: container.clone(),
        announce_within,
    });

    // On the first visit the worker takes control of the page without a reload. After that, a
    // change of controller means a new version took over (from this page or another tab).
    let controlled = Rc::new(Cell::new(state.controlled()));
    let reloading = Rc::new(Cell::new(false));
    listen(&container, "controllerchange", move || {
        if controlled.get() && !reloading.get() {
            reloading.set(true);
            let _ = reload.call0(&JsValue::NULL);
        }
        controlled.set(true);
    });

    {
        let state = Rc::clone(&state);
        let watched = page.clone();
        listen(&page, "visibilitychange", move || {
            if get(&watched, "visibilityState").as_string().as_deref() == Some("visible") {
                state.look_quietly(quiet_gap);
            }
        });
    }

    let registered = {
        let state = Rc::clone(&state);
        Closure::<dyn FnMut(JsValue)>::new(move |found: JsValue| {
            *state.registration.borrow_mut() = Some(found.clone());
            {
                let state = Rc::clone(&state);
                let registration = found.clone();
                listen(&found, "updatefound", move || {
                    let worker = get(&registration, "installing");
                    // Without a controller this is the first install, not an update.
                    if !worker.is_truthy() || !state.controlled() {
                        return;
                    }
                    // A downloaded version stays on offer while a newer one downloads.
                    if state.status.get() != "ready" {
                        state.show("downloading");
                    }
                    let state = Rc::clone(&state);
                    let changed = worker.clone();
                    listen(&worker, "statechange", move || match get(&changed, "state").as_string().as_deref() {
                        Some("installed") => {
                            *state.waiting.borrow_mut() = Some(changed.clone());
                            state.show("ready");
                        }
                        Some("redundant") if state.waiting.borrow().is_none() && state.status.get() == "downloading" => {
                            state.show("failed");
                        }
                        _ => {}
                    });
                });
            }
            let waiting = get(&found, "waiting");
            if waiting.is_truthy() && state.controlled() {
                // This page opened on an older version while a newer one waited, as happens when a
                // phone keeps the app alive in the background. The newer one takes over at once,
                // reloading this page, unless another StatLab window is open (src/sw/sw.ts); Reload
                // is on offer meanwhile.
                *state.waiting.borrow_mut() = Some(waiting.clone());
                state.show("ready");
                let _ = call(&waiting, "postMessage", &[&message("take-over-if-alone")]);
            } else {
                state.show("idle");
            }
            if state.controlled() {
                state.look(false);
            }
            let state = Rc::clone(&state);
            set_interval(&function(move || state.look_quietly(quiet_gap)), check_every);
        })
        .into_js_value()
    };
    let register_options = Object::new();
    let _ = Reflect::set(&register_options, &JsValue::from_str("updateViaCache"), &JsValue::from_str("none"));
    // Without the worker StatLab still runs; it only needs the internet to open.
    let ignore = Closure::<dyn FnMut(JsValue)>::new(|_| {}).into_js_value();
    if let Ok(promise) = call(&container, "register", &[&JsValue::from_str("/sw.js"), &register_options.into()])
        && let Ok(next) = call(&Promise::resolve(&promise), "then", &[&registered])
    {
        let _ = call(&next, "catch", &[&ignore]);
    }
    Updates { state }
}
