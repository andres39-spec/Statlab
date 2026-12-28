//! The command line's surroundings in Node, for the npx package (v1's `src/node/cliIo.ts`): files
//! through `node:fs`, the terminal through its file descriptors, written and read synchronously so
//! `statlab mcp` can answer each line before reading the next, and `Intl` for the locale, its
//! formats and the text order, as v1 asks it.

use std::cmp::Ordering;

use js_sys::{Array, Intl, JsString, Object, Reflect, Uint8Array};
use statlab_cli::{Io, NaturalOrder};
use statlab_data::regional::{DEFAULT_REGIONAL, DateOrder, Decimal, Regional};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "node:fs")]
extern "C" {
    #[wasm_bindgen(js_name = readFileSync, catch)]
    fn read_file_sync(path: &str) -> Result<Uint8Array, JsValue>;
    #[wasm_bindgen(js_name = writeFileSync, catch)]
    fn write_file_sync(path: &str, data: &[u8]) -> Result<(), JsValue>;
    #[wasm_bindgen(js_name = mkdirSync, catch)]
    fn mkdir_sync(path: &str, options: &Object) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = writeSync, catch)]
    fn write_sync(fd: i32, data: &[u8]) -> Result<f64, JsValue>;
    #[wasm_bindgen(js_name = readSync, catch)]
    fn read_sync(fd: i32, buffer: &Uint8Array) -> Result<f64, JsValue>;
}

#[wasm_bindgen(module = "node:path")]
extern "C" {
    #[wasm_bindgen(js_name = resolve)]
    fn path_resolve(from: &str, to: &str) -> String;
    fn dirname(path: &str) -> String;
    #[wasm_bindgen(js_name = basename)]
    fn path_basename(path: &str) -> String;
    #[wasm_bindgen(js_name = extname)]
    fn path_extname(path: &str) -> String;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = process)]
    fn cwd() -> String;
    #[wasm_bindgen(js_namespace = crypto, js_name = randomUUID)]
    fn random_uuid() -> String;
    #[wasm_bindgen(js_namespace = Intl, js_name = getCanonicalLocales, catch)]
    fn get_canonical_locales(tag: &str) -> Result<Array, JsValue>;
}

/// An error's message, as v1's `error instanceof Error ? error.message : String(error)`.
fn message(error: &JsValue) -> String {
    match error.dyn_ref::<js_sys::Error>() {
        Some(error) => String::from(error.message()),
        None => error.as_string().unwrap_or_else(|| format!("{error:?}")),
    }
}

/// An error's code, such as EAGAIN.
fn code(error: &JsValue) -> Option<String> {
    Reflect::get(error, &"code".into()).ok().and_then(|code| code.as_string())
}

/// Wait a little without spinning, when a pipe has nothing to read or no room to write yet.
fn pause() {
    let buffer = js_sys::SharedArrayBuffer::new(4);
    let _ = js_sys::Atomics::wait_with_timeout(&js_sys::Int32Array::new(&buffer), 0, 0, 10.0);
}

pub struct NodeIo {
    cwd: String,
    locale: String,
    /// What standard input has given past the last line read.
    pending: Vec<u8>,
    closed: bool,
}

impl NodeIo {
    pub fn new() -> Self {
        let options = Intl::DateTimeFormat::new(&Array::new(), &Object::new()).resolved_options();
        let locale =
            Reflect::get(&options, &"locale".into()).ok().and_then(|locale| locale.as_string()).unwrap_or_else(|| "en-US".to_owned());
        NodeIo { cwd: cwd(), locale, pending: Vec::new(), closed: false }
    }

    fn write_all(fd: i32, mut data: &[u8]) {
        while !data.is_empty() {
            match write_sync(fd, data) {
                Ok(written) => data = &data[(written as usize).min(data.len())..],
                Err(error) if code(&error).as_deref() == Some("EAGAIN") => pause(),
                // A closed pipe (`statlab --help | head`) is not the command's failure.
                Err(_) => return,
            }
        }
    }
}

impl Default for NodeIo {
    fn default() -> Self {
        Self::new()
    }
}

impl Io for NodeIo {
    fn cwd(&self) -> String {
        self.cwd.clone()
    }
    fn locale(&self) -> String {
        self.locale.clone()
    }
    fn now(&self) -> f64 {
        js_sys::Date::now()
    }
    fn time_zone_offset(&self, time: f64) -> f64 {
        -js_sys::Date::new(&time.into()).get_timezone_offset()
    }
    fn basename(&self, file: &str) -> String {
        path_basename(file)
    }
    fn extname(&self, file: &str) -> String {
        path_extname(file)
    }
    fn resolve(&self, file: &str) -> String {
        path_resolve(&self.cwd, file)
    }
    fn read_file(&mut self, path: &str) -> Result<Vec<u8>, String> {
        read_file_sync(path).map(|bytes| bytes.to_vec()).map_err(|error| message(&error))
    }
    fn write_file(&mut self, path: &str, data: &[u8]) -> Result<(), String> {
        let options = Object::new();
        let _ = Reflect::set(&options, &"recursive".into(), &true.into());
        mkdir_sync(&dirname(path), &options).map_err(|error| message(&error))?;
        write_file_sync(path, data).map_err(|error| message(&error))
    }
    fn out(&mut self, line: &str) {
        Self::write_all(1, format!("{line}\n").as_bytes());
    }
    fn err(&mut self, line: &str) {
        Self::write_all(2, format!("{line}\n").as_bytes());
    }
    /// A line of standard input, as Node's readline splits them (at \n, and \r\n).
    fn read_line(&mut self) -> Option<String> {
        let buffer = Uint8Array::new_with_length(65_536);
        loop {
            if let Some(end) = self.pending.iter().position(|b| *b == b'\n') {
                let mut line: Vec<u8> = self.pending.drain(..=end).collect();
                line.pop();
                if line.last() == Some(&b'\r') {
                    line.pop();
                }
                return Some(String::from_utf8_lossy(&line).into_owned());
            }
            if self.closed {
                if self.pending.is_empty() {
                    return None;
                }
                let line = std::mem::take(&mut self.pending);
                return Some(String::from_utf8_lossy(&line).into_owned());
            }
            match read_sync(0, &buffer) {
                Ok(0.0) => self.closed = true,
                Ok(count) => self.pending.extend(buffer.subarray(0, count as u32).to_vec()),
                Err(error) if code(&error).as_deref() == Some("EAGAIN") => pause(),
                // Windows says EOF when a pipe closes.
                Err(_) => self.closed = true,
            }
        }
    }
    /// `regionalFor(locale)`, as v1 asks `Intl`.
    fn regional_for(&self, locale: &str) -> Regional {
        if !self.valid_locale(locale) {
            return DEFAULT_REGIONAL;
        }
        let locales = Array::of1(&locale.into());
        let parts = Intl::NumberFormat::new(&locales, &Object::new()).format_to_parts(1.5);
        let decimal = parts
            .iter()
            .find(|part| Reflect::get(part, &"type".into()).ok().and_then(|kind| kind.as_string()).as_deref() == Some("decimal"));
        let decimal = decimal.and_then(|part| Reflect::get(&part, &"value".into()).ok()).and_then(|value| value.as_string());
        let options = Object::new();
        for (key, value) in [("year", "numeric"), ("month", "2-digit"), ("day", "2-digit"), ("timeZone", "UTC")] {
            let _ = Reflect::set(&options, &key.into(), &value.into());
        }
        let date = js_sys::Date::new(&js_sys::Date::utc(2026.0, 10.0).into());
        let date = js_sys::Date::new(&(date.get_time() + 29.0 * 86_400_000.0).into());
        let order: String = Intl::DateTimeFormat::new(&locales, &options)
            .format_to_parts(&date)
            .iter()
            .filter_map(|part| Reflect::get(&part, &"type".into()).ok().and_then(|kind| kind.as_string()))
            .filter(|kind| kind == "day" || kind == "month" || kind == "year")
            .map(|kind| kind[..1].to_owned())
            .collect();
        Regional {
            decimal: if decimal.as_deref() == Some(",") { Decimal::Comma } else { Decimal::Point },
            date_order: match order.as_str() {
                "dmy" => DateOrder::Dmy,
                "mdy" => DateOrder::Mdy,
                "ymd" => DateOrder::Ymd,
                _ => DEFAULT_REGIONAL.date_order,
            },
        }
    }
    fn valid_locale(&self, tag: &str) -> bool {
        get_canonical_locales(tag).is_ok_and(|tags| tags.length() == 1)
    }
    /// `new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })`, as the analyses sort.
    fn natural_order(&self) -> NaturalOrder {
        let options = Object::new();
        let _ = Reflect::set(&options, &"numeric".into(), &true.into());
        let _ = Reflect::set(&options, &"sensitivity".into(), &"base".into());
        let compare = Intl::Collator::new(&Array::new(), &options).compare();
        Box::new(move |a: &str, b: &str| {
            let order = compare.call2(&JsValue::NULL, &JsString::from(a), &JsString::from(b)).ok().and_then(|c| c.as_f64()).unwrap_or(0.0);
            order.partial_cmp(&0.0).unwrap_or(Ordering::Equal)
        })
    }
    /// v1's `newEntryId`.
    fn new_entry_id(&mut self) -> String {
        format!("e-{}", random_uuid())
    }
}
