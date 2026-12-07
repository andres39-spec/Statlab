//! StatLab in the browser, built by `cargo xtask wasm` into two WebAssembly files: with the
//! `engine` feature, the Rust engine's entry point for the app's web worker
//! (src/engine/engine.worker.ts); with `data`, the worksheet's (formats, the formula language and
//! the Data and Calc operations) for the page. R8 adds the interface.

use wasm_bindgen::prelude::*;

#[cfg(all(feature = "engine", feature = "data"))]
compile_error!("Build statlab-web with either the engine (the default) or `--no-default-features --features data`, not both.");

/// Run a command on its JSON input and give back its result as JSON, or throw why it could not.
#[cfg(feature = "engine")]
#[wasm_bindgen]
pub fn run(command: &str, input: &str) -> Result<String, JsError> {
    statlab_engine::run(command, input).map_err(|error| JsError::new(&error.to_string()))
}

/// The commands the Rust engine runs, by their menu id.
#[cfg(feature = "engine")]
#[wasm_bindgen]
pub fn commands() -> Vec<String> {
    statlab_engine::COMMANDS.iter().map(|command| (*command).to_owned()).collect()
}

/// Run a worksheet command (`statlab_data::COMMANDS`) on its JSON input. Text is ordered as v1
/// orders it, by the browser's `localeCompare` and its `Intl.Collator` with numeric order.
#[cfg(feature = "data")]
#[wasm_bindgen]
pub fn run(command: &str, input: &str) -> Result<String, JsError> {
    use js_sys::{Array, Intl, JsString, Object};
    use std::cmp::Ordering;
    let sign = |c: f64| c.partial_cmp(&0.0).unwrap_or(Ordering::Equal);
    let compare = |a: &str, b: &str| sign(f64::from(JsString::from(a).locale_compare(b, &Array::new(), &Object::new())));
    let options = Object::new();
    js_sys::Reflect::set(&options, &"numeric".into(), &true.into()).map_err(|_| JsError::new("Intl.Collator"))?;
    let collator = Intl::Collator::new(&Array::new(), &options);
    let compare_naturally = collator.compare();
    let natural =
        |a: &str, b: &str| sign(compare_naturally.call2(&JsValue::NULL, &a.into(), &b.into()).ok().and_then(|c| c.as_f64()).unwrap_or(0.0));
    let order = statlab_data::TextOrder { compare: &compare, natural: &natural };
    statlab_data::run(command, input, &order).map_err(|error| JsError::new(&error))
}

/// The worksheet commands, by name.
#[cfg(feature = "data")]
#[wasm_bindgen]
pub fn commands() -> Vec<String> {
    statlab_data::COMMANDS.iter().map(|command| (*command).to_owned()).collect()
}

/// This build's version, as in Cargo.toml.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}
