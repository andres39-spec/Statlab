//! StatLab in the browser, built by `cargo xtask wasm` into six WebAssembly files: with the
//! `engine` feature, the Rust engine and its web worker (`worker.rs`); with `ui`, the interface
//! (Leptos); with `first`, the small first screen a first visit opens with while the interface loads
//! behind it; with `learn`, the interactive demos, quizzes and
//! progress of the Learn pages, which load it only when they have one; with `sw`, the service worker that keeps the app
//! working offline; and with `cli`, the command line for the npx package, which Node runs.

use wasm_bindgen::prelude::*;

// One file at a time: each build of this crate is one of them, with only its own code.
const _: () = assert!(
    (cfg!(feature = "engine") as u8
        + cfg!(feature = "cli") as u8
        + cfg!(feature = "ui") as u8
        + cfg!(feature = "first") as u8
        + cfg!(feature = "learn") as u8
        + cfg!(feature = "sw") as u8)
        <= 1,
    "Build statlab-web with one of the engine (the default), `--no-default-features --features cli`, `--features ui`, `--features first`, `--features learn` or `--features sw`."
);

#[cfg(feature = "cli")]
mod node;

#[cfg(feature = "engine")]
mod worker;

#[cfg(feature = "learn")]
mod learn;

#[cfg(feature = "learn")]
mod learn_lessons;

#[cfg(any(feature = "ui", test))]
mod links;

#[cfg(any(feature = "sw", test))]
mod routes;

#[cfg(feature = "sw")]
mod sw;

#[cfg(any(feature = "ui", test))]
mod builder;

#[cfg(any(feature = "ui", test))]
mod calc_pad;

#[cfg(any(feature = "ui", test))]
mod control_fields;

#[cfg(any(feature = "ui", feature = "first", test))]
#[cfg_attr(feature = "first", allow(dead_code))]
mod preferences;

#[cfg(any(feature = "ui", test))]
mod report_problem;

#[cfg(any(feature = "ui", test))]
mod session_history;

#[cfg(any(feature = "ui", feature = "first", test))]
mod grid;

#[cfg(any(feature = "ui", feature = "first", test))]
mod shell;

#[cfg(any(feature = "ui", test))]
mod phases;

#[cfg(any(feature = "ui", test))]
mod points;

#[cfg(feature = "ui")]
mod ui;

#[cfg(feature = "first")]
mod first;

/// `statlab` with these arguments, in Node: its exit status.
#[cfg(feature = "cli")]
#[wasm_bindgen(js_name = runCli)]
pub fn run_cli(argv: Vec<String>) -> i32 {
    statlab_cli::run_cli(&argv, &mut node::NodeIo::new())
}

/// The native program's stand-ins for `Intl` (`statlab_cli::locale`), for the tests that hold them
/// to Node's: `valid` takes a tag, `regional` a locale, and `compare` two texts as JSON `[a, b]`.
#[cfg(feature = "cli")]
#[wasm_bindgen]
pub fn run(command: &str, input: &str) -> Result<String, JsError> {
    use statlab_cli::locale;
    Ok(match command {
        "locale.valid" => locale::valid_locale(input).to_string(),
        "locale.regional" => {
            let regional = locale::regional_for(input);
            let decimal = if regional.decimal == statlab_data::regional::Decimal::Comma { "," } else { "." };
            let order = match regional.date_order {
                statlab_data::regional::DateOrder::Dmy => "dmy",
                statlab_data::regional::DateOrder::Mdy => "mdy",
                statlab_data::regional::DateOrder::Ymd => "ymd",
            };
            format!("{decimal}{order}")
        }
        "locale.compare" => {
            let pairs = statlab_data::json::parse(input).map_err(|error| JsError::new(&error))?;
            let statlab_data::json::Js::Array(pairs) = pairs else { return Err(JsError::new("Give an array of [a, b] pairs.")) };
            let signs: Vec<String> = pairs
                .iter()
                .map(|pair| {
                    let text = |index: usize| match pair {
                        statlab_data::json::Js::Array(items) => match items.get(index) {
                            Some(statlab_data::json::Js::String(text)) => text.as_str(),
                            _ => "",
                        },
                        _ => "",
                    };
                    (locale::natural_compare(text(0), text(1)) as i8).to_string()
                })
                .collect();
            format!("[{}]", signs.join(","))
        }
        _ => return Err(JsError::new(&format!("There is no command {command}."))),
    })
}

/// The commands `run` takes.
#[cfg(feature = "cli")]
#[wasm_bindgen]
pub fn commands() -> Vec<String> {
    ["locale.valid", "locale.regional", "locale.compare"].into_iter().map(str::to_owned).collect()
}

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

/// This build's version, as in Cargo.toml.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}
