//! How the browser orders text: v1's Sort and its formulas compare text as the browser's
//! `Intl.Collator` and `localeCompare` do.

use std::cmp::Ordering;

use js_sys::{Array, Intl, JsString, Object};
use wasm_bindgen::prelude::*;

/// `new Intl.Collator(undefined, { numeric: true })`, as v1's Sort orders text.
pub(crate) fn natural_order() -> impl Fn(&str, &str) -> Ordering {
    let options = Object::new();
    _ = js_sys::Reflect::set(&options, &"numeric".into(), &true.into());
    let compare = Intl::Collator::new(&Array::new(), &options).compare();
    move |a: &str, b: &str| {
        let order = compare.call2(&JsValue::NULL, &a.into(), &b.into()).ok().and_then(|c| c.as_f64()).unwrap_or(0.0);
        order.partial_cmp(&0.0).unwrap_or(Ordering::Equal)
    }
}

/// `a.localeCompare(b)`, as v1's formulas compare text.
pub(crate) fn locale_compare(a: &str, b: &str) -> Ordering {
    f64::from(JsString::from(a).locale_compare(b, &Array::new(), &Object::new())).partial_cmp(&0.0).unwrap_or(Ordering::Equal)
}
