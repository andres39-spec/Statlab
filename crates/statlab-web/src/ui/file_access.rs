//! Opening and saving files on the user's computer, a translation of v1's `src/files/fileAccess.ts`.
//! Chrome and Edge offer the File System Access API, so Save can write back to the same file. Other
//! browsers fall back to a file input to open, and a download to save.

use std::cell::RefCell;
use std::rc::Rc;

use js_sys::{Array, Function, Promise, Uint8Array};
use leptos::prelude::*;
use statlab_report::writers::normalize::nfd;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use super::{get, object};

/// A kind of file the pickers offer.
pub(crate) struct FileKind {
    /// Shown in the browser's file picker.
    pub description: String,
    pub mime: &'static str,
    pub extensions: Vec<&'static str>,
}

/// What saving gave.
pub(crate) enum SaveResult {
    Saved { name: String, handle: JsValue, downloaded: bool },
    Cancelled,
    Failed,
}

fn picker_type(kind: &FileKind) -> JsValue {
    let extensions: Array = kind.extensions.iter().map(|extension| JsValue::from_str(extension)).collect();
    object(&[("description", kind.description.as_str().into()), ("accept", object(&[(kind.mime, extensions.into())]))])
}

fn error_name(error: &JsValue) -> String {
    get(error, "name").as_string().unwrap_or_default()
}

async fn call(target: &JsValue, method: &str, args: &[&JsValue]) -> Result<JsValue, JsValue> {
    let function: Function = get(target, method).dyn_into()?;
    let result = js_sys::Reflect::apply(&function, target, &args.iter().copied().collect::<Array>())?;
    match result.dyn_into::<Promise>() {
        Ok(promise) => JsFuture::from(promise).await,
        Err(value) => Ok(value),
    }
}

/// A file input, for browsers without the open picker.
async fn choose_with_input(extensions: &[&str]) -> Option<web_sys::File> {
    let input: web_sys::HtmlInputElement = document().create_element("input").ok()?.unchecked_into();
    input.set_type("file");
    input.set_accept(&extensions.join(","));
    input.set_hidden(true);
    let chosen: Rc<RefCell<Option<Function>>> = Rc::default();
    let promise = {
        let chosen = Rc::clone(&chosen);
        Promise::new(&mut move |resolve, _| *chosen.borrow_mut() = Some(resolve))
    };
    let finish = {
        let (input, chosen) = (input.clone(), Rc::clone(&chosen));
        move |file: JsValue| {
            input.remove();
            if let Some(resolve) = chosen.borrow_mut().take() {
                _ = resolve.call1(&JsValue::NULL, &file);
            }
        }
    };
    let changed = {
        let (input, finish) = (input.clone(), finish.clone());
        Closure::<dyn Fn()>::new(move || finish(input.files().and_then(|files| files.get(0)).map_or(JsValue::NULL, JsValue::from)))
    };
    let cancelled = Closure::<dyn Fn()>::new(move || finish(JsValue::NULL));
    _ = input.add_event_listener_with_callback("change", changed.as_ref().unchecked_ref());
    _ = input.add_event_listener_with_callback("cancel", cancelled.as_ref().unchecked_ref());
    if let Some(body) = document().body() {
        _ = body.append_child(&input);
    }
    input.click();
    let file = JsFuture::from(promise).await.ok()?;
    drop((changed, cancelled));
    file.dyn_into().ok()
}

/// Ask the user for a file, and the handle to save back to it where the browser gives one; none if
/// they cancel.
pub(crate) async fn choose_file(kinds: &[FileKind]) -> Option<(web_sys::File, JsValue)> {
    let window: JsValue = window().into();
    if get(&window, "showOpenFilePicker").is_function() {
        let types: Array = kinds.iter().map(picker_type).collect();
        let options = object(&[("types", types.into()), ("multiple", false.into())]);
        match call(&window, "showOpenFilePicker", &[&options]).await {
            Ok(handles) => {
                let handle = Array::from(&handles).get(0);
                if let Ok(file) = call(&handle, "getFile", &[]).await.and_then(|file| file.dyn_into::<web_sys::File>()) {
                    return Some((file, handle));
                }
            }
            Err(error) if error_name(&error) == "AbortError" => return None,
            // Not allowed here (inside an iframe, say): the file input instead.
            Err(_) => {}
        }
    }
    let extensions: Vec<&str> = kinds.iter().flat_map(|kind| kind.extensions.iter().copied()).collect();
    choose_with_input(&extensions).await.map(|file| (file, JsValue::NULL))
}

/// A file's text, as `file.text()` reads it.
pub(crate) async fn file_text(file: &web_sys::File) -> Option<String> {
    JsFuture::from(file.text()).await.ok()?.as_string()
}

/// A file's bytes.
pub(crate) async fn file_bytes(file: &web_sys::File) -> Option<Vec<u8>> {
    let buffer = JsFuture::from(file.array_buffer()).await.ok()?;
    Some(Uint8Array::new(&buffer).to_vec())
}

/// `downloadName`: a name safe for a download. Some Chromium browsers save a download whose name has
/// non-ASCII characters (Sin título) as just "download", with no extension, so accents are dropped
/// and other non-ASCII and reserved characters become _.
pub(crate) fn download_name(name: &str) -> String {
    nfd(name)
        .chars()
        .filter(|c| !is_diacritic(*c))
        .map(|c| if !(' '..='~').contains(&c) || "/\\:*?\"<>|".contains(c) { '_' } else { c })
        .collect()
}

/// The combining marks `\p{Diacritic}` matches among those NFD leaves after a Latin letter.
fn is_diacritic(c: char) -> bool {
    matches!(c, '\u{0300}'..='\u{036F}' | '\u{1AB0}'..='\u{1AFF}' | '\u{1DC0}'..='\u{1DFF}' | '\u{20D0}'..='\u{20FF}' | '\u{FE20}'..='\u{FE2F}')
}

pub(crate) fn blob(bytes: &[u8], mime: &str) -> Option<web_sys::Blob> {
    let parts = Array::of1(&Uint8Array::from(bytes));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type(mime);
    web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options).ok()
}

/// Download a file the browser saves where it keeps downloads.
pub(crate) fn download(bytes: &[u8], mime: &str, name: &str) {
    let Some(blob) = blob(bytes, mime) else { return };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else { return };
    let Ok(link) = document().create_element("a") else { return };
    let link: web_sys::HtmlAnchorElement = link.unchecked_into();
    link.set_href(&url);
    link.set_download(name);
    link.set_hidden(true);
    if let Some(body) = document().body() {
        _ = body.append_child(&link);
    }
    link.click();
    link.remove();
    set_timeout(move || _ = web_sys::Url::revoke_object_url(&url), std::time::Duration::from_secs(10));
}

async fn write_to(handle: &JsValue, bytes: &[u8], mime: &str) -> Result<(), JsValue> {
    let writable = call(handle, "createWritable", &[]).await?;
    let blob: JsValue = blob(bytes, mime).ok_or(JsValue::NULL)?.into();
    call(&writable, "write", &[&blob]).await?;
    call(&writable, "close", &[]).await?;
    Ok(())
}

/// Save a file. With `handle` (a file opened or saved before), write over it without asking.
/// Otherwise ask where to save; browsers without a save picker download it.
pub(crate) async fn save_file(bytes: &[u8], suggested_name: &str, kind: &FileKind, handle: &JsValue) -> SaveResult {
    let result: Result<SaveResult, JsValue> = async {
        if handle.is_object() {
            write_to(handle, bytes, kind.mime).await?;
            let name = get(handle, "name").as_string().unwrap_or_default();
            return Ok(SaveResult::Saved { name, handle: handle.clone(), downloaded: false });
        }
        let window: JsValue = window().into();
        if get(&window, "showSaveFilePicker").is_function() {
            let types = Array::of1(&picker_type(kind));
            let options = object(&[("suggestedName", suggested_name.into()), ("types", types.into())]);
            match call(&window, "showSaveFilePicker", &[&options]).await {
                Ok(handle) => {
                    write_to(&handle, bytes, kind.mime).await?;
                    let name = get(&handle, "name").as_string().unwrap_or_default();
                    return Ok(SaveResult::Saved { name, handle, downloaded: false });
                }
                Err(error) if error_name(&error) == "AbortError" => return Ok(SaveResult::Cancelled),
                Err(error) if error_name(&error) != "SecurityError" => return Err(error),
                // Not allowed here: download instead.
                Err(_) => {}
            }
        }
        let name = download_name(suggested_name);
        download(bytes, kind.mime, &name);
        Ok(SaveResult::Saved { name, handle: JsValue::NULL, downloaded: true })
    }
    .await;
    result.unwrap_or(SaveResult::Failed)
}
