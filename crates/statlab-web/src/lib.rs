//! StatLab in the browser. In R0 to R4 this is the Rust engine's entry point for the app's web
//! worker (src/engine/engine.worker.ts), built by `cargo xtask wasm`; R8 adds the interface.

use wasm_bindgen::prelude::*;

/// Run a command on its JSON input and give back its result as JSON, or throw why it could not.
#[wasm_bindgen]
pub fn run(command: &str, input: &str) -> Result<String, JsError> {
    statlab_engine::run(command, input).map_err(|error| JsError::new(&error.to_string()))
}

/// The commands the Rust engine runs, by their menu id.
#[wasm_bindgen]
pub fn commands() -> Vec<String> {
    statlab_engine::COMMANDS.iter().map(|command| (*command).to_owned()).collect()
}

/// This build's version, as in Cargo.toml.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}
