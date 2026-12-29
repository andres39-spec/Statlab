//! What the browser keeps between visits, as the interface (`app.rs`) and its first screen
//! (`first/app.rs`) both keep it: the worksheet's autosave, and the browser's own way of writing
//! numbers and dates.

use js_sys::Function;
use leptos::prelude::*;
use statlab_data::regional::Regional;
use statlab_data::storage::{deserialize, serialize};
use statlab_data::worksheet::Worksheet;
use wasm_bindgen::prelude::*;

use super::{get, object};

/// Where something is kept between visits (v1's `RecordStore`): an object with `load()`, `save(value)`
/// and, optionally, `flush(value)`, in v1's shapes.
pub(crate) struct Store(pub JsValue);

impl Store {
    pub async fn load(&self) -> Option<JsValue> {
        let load = get(&self.0, "load").dyn_into::<Function>().ok()?;
        let promise = load.call0(&self.0).ok()?.dyn_into::<js_sys::Promise>().ok()?;
        let value = wasm_bindgen_futures::JsFuture::from(promise).await.ok()?;
        (!value.is_null() && !value.is_undefined()).then_some(value)
    }

    pub fn save(&self, value: &JsValue) {
        if let Ok(save) = get(&self.0, "save").dyn_into::<Function>() {
            _ = save.call1(&self.0, value);
        }
    }

    pub fn flush(&self, value: &JsValue) {
        match get(&self.0, "flush").dyn_into::<Function>() {
            Ok(flush) => _ = flush.call1(&self.0, value),
            Err(_) => self.save(value),
        }
    }
}

/// A Rust value as the JavaScript `JSON.parse` would give for its JSON.
pub(crate) fn to_js(text: &str) -> JsValue {
    js_sys::JSON::parse(text).unwrap_or(JsValue::NULL)
}

pub(crate) fn js_text(value: &JsValue) -> Option<String> {
    js_sys::JSON::stringify(value).ok()?.as_string()
}

pub(crate) fn worksheet_js(worksheet: &Worksheet) -> JsValue {
    to_js(&serde_json::to_string(&serialize(worksheet)).unwrap_or_default())
}

pub(crate) fn worksheet_from_js(value: &JsValue) -> Option<Worksheet> {
    deserialize(&serde_json::from_str(&js_text(value)?).ok()?)
}

/// The browser's number and date conventions (v1's `regionalFor(navigator.language)`).
pub(crate) fn browser_regional() -> Regional {
    use statlab_data::regional::{DEFAULT_REGIONAL, DateOrder, Decimal};
    let locales = js_sys::Array::of1(&JsValue::from_str(&window().navigator().language().unwrap_or_default()));
    let parts = |formatter: JsValue, value: JsValue| -> Vec<(String, String)> {
        let Ok(format) = get(&formatter, "formatToParts").dyn_into::<Function>() else { return Vec::new() };
        let parts = format.call1(&formatter, &value).ok().map(|parts| js_sys::Array::from(&parts)).unwrap_or_default();
        parts
            .iter()
            .map(|part| (get(&part, "type").as_string().unwrap_or_default(), get(&part, "value").as_string().unwrap_or_default()))
            .collect()
    };
    let number = js_sys::Intl::NumberFormat::new(&locales, &js_sys::Object::new());
    let decimal = parts(number.into(), 1.5.into()).into_iter().find(|(kind, _)| kind == "decimal").map(|(_, value)| value);
    let options = object(&[("year", "numeric".into()), ("month", "2-digit".into()), ("day", "2-digit".into()), ("timeZone", "UTC".into())]);
    let dates = js_sys::Intl::DateTimeFormat::new(&locales, &options.unchecked_into());
    let order: String = parts(dates.into(), js_sys::Date::new(&(js_sys::Date::utc(2026.0, 10.0) + 29.0 * 86_400_000.0).into()).into())
        .into_iter()
        .filter(|(kind, _)| kind == "day" || kind == "month" || kind == "year")
        .filter_map(|(kind, _)| kind.chars().next())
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

/// The worksheet's store: autosave in this browser (`autosave.rs`), its record `{ savedAt, worksheet }`.
pub(crate) fn sheet_store() -> JsValue {
    let write_sheet = Closure::<dyn Fn(JsValue, JsValue) -> JsValue>::new(|value: JsValue, saved_at: JsValue| {
        object(&[("savedAt", saved_at), ("worksheet", value)])
    });
    let read_sheet = Closure::<dyn Fn(JsValue) -> JsValue>::new(|data: JsValue| {
        let read = || -> Option<JsValue> {
            let text = js_text(&data)?;
            let saved = statlab_data::storage::read_autosave(&serde_json::from_str(&text).ok()?)?;
            Some(object(&[("savedAt", saved.saved_at.into()), ("value", worksheet_js(&saved.worksheet))]))
        };
        read().unwrap_or(JsValue::NULL)
    });
    super::autosave::record_store(
        "worksheet".to_owned(),
        "statlab.worksheetBackup".to_owned(),
        write_sheet.into_js_value().unchecked_into(),
        read_sheet.into_js_value().unchecked_into(),
    )
    .into()
}

/// The most cells the first screen draws itself: past that, reading them twice would be felt.
#[cfg_attr(feature = "ui", allow(dead_code))]
const MOST_CELLS: usize = 50_000;

/// The worksheet an earlier visit left, empty if none, for the first screen to open on; none when
/// there is more to show than a worksheet (results, notes, a workspace, a station), which only the
/// interface can.
#[cfg_attr(feature = "ui", allow(dead_code))]
pub(crate) async fn kept_worksheet() -> Option<Worksheet> {
    // Loading moves a newer backup into the database, so the session's record passes through whole.
    let write = Closure::<dyn Fn(JsValue, JsValue) -> JsValue>::new(|record: JsValue, _| record);
    let read = Closure::<dyn Fn(JsValue) -> JsValue>::new(|data: JsValue| {
        let saved_at = get(&data, "savedAt");
        if saved_at.as_f64().is_some() { object(&[("savedAt", saved_at), ("value", data)]) } else { JsValue::NULL }
    });
    let session = super::autosave::record_store(
        "session".to_owned(),
        "statlab.sessionBackup".to_owned(),
        write.into_js_value().unchecked_into(),
        read.into_js_value().unchecked_into(),
    );
    if let Some(record) = Store(session.into()).load().await
        && !is_blank_session(&get(&record, "value"))
    {
        return None;
    }
    let sheet = Store(sheet_store()).load().await.and_then(|value| worksheet_from_js(&value)).unwrap_or_default();
    let cells: usize = sheet.columns.iter().map(|column| column.values.len()).sum();
    (cells <= MOST_CELLS).then_some(sheet)
}

/// Whether a stored session (`session_fields` in `app.rs`) holds nothing a person would see.
#[cfg_attr(feature = "ui", allow(dead_code))]
fn is_blank_session(session: &JsValue) -> bool {
    let output = get(session, "output");
    let absent = |key: &str| {
        let value = get(session, key);
        value.is_null() || value.is_undefined()
    };
    let info = get(session, "info");
    js_sys::Array::is_array(&output)
        && js_sys::Array::from(&output).length() == 0
        && absent("workspace")
        && absent("plantFloor")
        && ["title", "description"].iter().all(|key| get(&info, key).as_string().is_none_or(|text| text.is_empty()))
}
