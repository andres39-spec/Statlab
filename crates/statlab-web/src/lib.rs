//! StatLab in the browser, built by `cargo xtask wasm` into eight WebAssembly files: with the
//! `engine` feature, the Rust engine's entry point for the app's web worker
//! (src/engine/engine.worker.ts); with `data`, the worksheet's (formats, the formula language,
//! the Data and Calc operations, text and project files, and recipes) for the page; with
//! `excel`, Excel workbooks, loaded only when one is opened or saved; and with `report`, the
//! outputs (charts as shapes and SVG); and with `cli`, the command line for the npx package, which
//! Node runs; and with `ui`, the interface (Leptos), which the page loads before it starts: the
//! menus, the app bar, the status bar, the language, the keyboard shortcuts and the worksheet grid
//! so far, the rest as R10 brings it; and with `learn`, the interactive demos of the Learn pages,
//! which load it only when they have one; and with `sw`, the service worker that keeps the app
//! working offline.

use wasm_bindgen::prelude::*;

// One file at a time: each build of this crate is one of them, with only its own code.
const _: () = assert!(
    (cfg!(feature = "engine") as u8
        + cfg!(feature = "data") as u8
        + cfg!(feature = "excel") as u8
        + cfg!(feature = "report") as u8
        + cfg!(feature = "cli") as u8
        + cfg!(feature = "ui") as u8
        + cfg!(feature = "learn") as u8
        + cfg!(feature = "sw") as u8)
        <= 1,
    "Build statlab-web with one of the engine (the default), `--no-default-features --features data`, `--features excel`, `--features report`, `--features cli`, `--features ui`, `--features learn` or `--features sw`."
);

#[cfg(feature = "cli")]
mod node;

#[cfg(feature = "engine")]
mod worker;

#[cfg(feature = "learn")]
mod learn;

#[cfg(any(feature = "sw", test))]
mod routes;

#[cfg(feature = "sw")]
mod sw;

#[cfg(any(feature = "ui", test))]
mod calc_pad;

#[cfg(any(feature = "ui", test))]
mod control_fields;

#[cfg(any(feature = "ui", test))]
mod grid;

#[cfg(any(feature = "ui", test))]
mod shell;

#[cfg(feature = "ui")]
mod ui;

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

/// Every sheet of an .xlsx workbook, as JSON: `[{ name, rows, textColumns }]`, every cell as
/// text with decimal points and ISO dates. Throws why the file could not be read.
#[cfg(feature = "excel")]
#[wasm_bindgen(js_name = readWorkbook)]
pub fn read_workbook(bytes: &[u8]) -> Result<String, JsError> {
    let sheets = statlab_data::files::xlsx::read_workbook(bytes).map_err(|error| JsError::new(&error))?;
    serde_json::to_string(&sheets).map_err(|error| JsError::new(&error.to_string()))
}

/// The worksheet (as JSON) as an .xlsx workbook with one sheet, "Data".
#[cfg(feature = "excel")]
#[wasm_bindgen(js_name = worksheetToXlsx)]
pub fn worksheet_to_xlsx(worksheet: &str) -> Result<Vec<u8>, JsError> {
    let worksheet = serde_json::from_str(worksheet).map_err(|error| JsError::new(&error.to_string()))?;
    Ok(statlab_data::files::xlsx::worksheet_to_xlsx(&worksheet))
}

/// Run an output command (`statlab_report::commands()`) on its JSON input.
#[cfg(feature = "report")]
#[wasm_bindgen]
pub fn run(command: &str, input: &str) -> Result<String, JsError> {
    statlab_report::run(command, input).map_err(|error| JsError::new(&error))
}

/// The output commands, by name.
#[cfg(feature = "report")]
#[wasm_bindgen]
pub fn commands() -> Vec<String> {
    statlab_report::commands().into_iter().map(str::to_owned).collect()
}

/// This build's version, as in Cargo.toml.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}
