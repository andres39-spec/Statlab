//! Opening and saving files on the user's computer, a translation of v1's `src/files/fileAccess.ts`.
//! Chrome and Edge offer the File System Access API, so Save can write back to the same file. Other
//! browsers fall back to a file input to open, and a download to save.

use std::cell::RefCell;
use std::rc::Rc;

use js_sys::{Array, Function, Promise, Uint8Array};
use leptos::prelude::*;
use statlab_data::files::project::PROJECT_EXTENSION;
use statlab_report::i18n::{Localized, strings as ui};
use statlab_report::writers::normalize::nfd;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use super::app::App;
use super::{get, object};

pub(crate) const TEXT_EXTENSIONS: [&str; 5] = [".csv", ".tsv", ".txt", ".tab", ".dat"];
pub(crate) const WORKBOOK_EXTENSIONS: [&str; 2] = [".xlsx", ".xlsm"];

/// A kind of file the pickers offer.
pub(crate) struct FileKind {
    /// Shown in the browser's file picker.
    pub description: String,
    pub mime: &'static str,
    pub extensions: Vec<&'static str>,
}

/// The kinds of file the pickers offer.
pub(crate) fn kind(app: App, which: &str) -> FileKind {
    let description = |words: Localized| app.say(&words, &[]);
    match which {
        "project" => {
            FileKind { description: description(ui::fileKindProject), mime: "application/json", extensions: vec![PROJECT_EXTENSION] }
        }
        "data" => FileKind {
            description: description(ui::fileKindData),
            mime: "text/plain",
            extensions: TEXT_EXTENSIONS.iter().chain(&WORKBOOK_EXTENSIONS).copied().collect(),
        },
        "csv" => FileKind { description: description(ui::fileKindCsv), mime: "text/csv", extensions: vec![".csv"] },
        "xlsx" => FileKind {
            description: description(ui::fileKindXlsx),
            mime: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            extensions: vec![".xlsx"],
        },
        _ => FileKind { description: description(ui::fileKindRecipe), mime: "application/json", extensions: vec![".json"] },
    }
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

/// Whether v1's `\p{Diacritic}` matches `c`: the combining marks NFD leaves after a letter, and the
/// spacing accents as well (^, `, ´, ·), which v1 dropped from download names too.
fn is_diacritic(c: char) -> bool {
    let c = u32::from(c);
    DIACRITIC
        .binary_search_by(|&(start, end)| {
            if end < c {
                std::cmp::Ordering::Less
            } else if start > c {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// `\p{Diacritic}` as Node 22.23.5 has it (Unicode 17.0), in ranges of code points.
const DIACRITIC: [(u32, u32); 220] = [
    (0x5E, 0x5E),
    (0x60, 0x60),
    (0xA8, 0xA8),
    (0xAF, 0xAF),
    (0xB4, 0xB4),
    (0xB7, 0xB8),
    (0x2B0, 0x34E),
    (0x350, 0x357),
    (0x35D, 0x362),
    (0x374, 0x375),
    (0x37A, 0x37A),
    (0x384, 0x385),
    (0x483, 0x487),
    (0x559, 0x559),
    (0x591, 0x5BD),
    (0x5BF, 0x5BF),
    (0x5C1, 0x5C2),
    (0x5C4, 0x5C5),
    (0x5C7, 0x5C7),
    (0x64B, 0x652),
    (0x657, 0x658),
    (0x6DF, 0x6E0),
    (0x6E5, 0x6E6),
    (0x6EA, 0x6EC),
    (0x730, 0x74A),
    (0x7A6, 0x7B0),
    (0x7EB, 0x7F5),
    (0x818, 0x819),
    (0x898, 0x89F),
    (0x8C9, 0x8D2),
    (0x8E3, 0x8FE),
    (0x93C, 0x93C),
    (0x94D, 0x94D),
    (0x951, 0x954),
    (0x971, 0x971),
    (0x9BC, 0x9BC),
    (0x9CD, 0x9CD),
    (0xA3C, 0xA3C),
    (0xA4D, 0xA4D),
    (0xABC, 0xABC),
    (0xACD, 0xACD),
    (0xAFD, 0xAFF),
    (0xB3C, 0xB3C),
    (0xB4D, 0xB4D),
    (0xB55, 0xB55),
    (0xBCD, 0xBCD),
    (0xC3C, 0xC3C),
    (0xC4D, 0xC4D),
    (0xCBC, 0xCBC),
    (0xCCD, 0xCCD),
    (0xD3B, 0xD3C),
    (0xD4D, 0xD4D),
    (0xDCA, 0xDCA),
    (0xE3A, 0xE3A),
    (0xE47, 0xE4C),
    (0xE4E, 0xE4E),
    (0xEBA, 0xEBA),
    (0xEC8, 0xECC),
    (0xF18, 0xF19),
    (0xF35, 0xF35),
    (0xF37, 0xF37),
    (0xF39, 0xF39),
    (0xF3E, 0xF3F),
    (0xF82, 0xF84),
    (0xF86, 0xF87),
    (0xFC6, 0xFC6),
    (0x1037, 0x1037),
    (0x1039, 0x103A),
    (0x1063, 0x1064),
    (0x1069, 0x106D),
    (0x1087, 0x108D),
    (0x108F, 0x108F),
    (0x109A, 0x109B),
    (0x135D, 0x135F),
    (0x1714, 0x1715),
    (0x1734, 0x1734),
    (0x17C9, 0x17D3),
    (0x17DD, 0x17DD),
    (0x1939, 0x193B),
    (0x1A60, 0x1A60),
    (0x1A75, 0x1A7C),
    (0x1A7F, 0x1A7F),
    (0x1AB0, 0x1ABE),
    (0x1AC1, 0x1ACB),
    (0x1ACF, 0x1ADD),
    (0x1AE0, 0x1AEB),
    (0x1B34, 0x1B34),
    (0x1B44, 0x1B44),
    (0x1B6B, 0x1B73),
    (0x1BAA, 0x1BAB),
    (0x1BE6, 0x1BE6),
    (0x1BF2, 0x1BF3),
    (0x1C36, 0x1C37),
    (0x1C78, 0x1C7D),
    (0x1CD0, 0x1CE8),
    (0x1CED, 0x1CED),
    (0x1CF4, 0x1CF4),
    (0x1CF7, 0x1CF9),
    (0x1D2C, 0x1D6A),
    (0x1D9B, 0x1DBE),
    (0x1DC4, 0x1DCF),
    (0x1DF5, 0x1DFF),
    (0x1FBD, 0x1FBD),
    (0x1FBF, 0x1FC1),
    (0x1FCD, 0x1FCF),
    (0x1FDD, 0x1FDF),
    (0x1FED, 0x1FEF),
    (0x1FFD, 0x1FFE),
    (0x2CEF, 0x2CF1),
    (0x2E2F, 0x2E2F),
    (0x302A, 0x302F),
    (0x3099, 0x309C),
    (0x30FC, 0x30FC),
    (0xA66F, 0xA66F),
    (0xA67C, 0xA67D),
    (0xA67F, 0xA67F),
    (0xA69C, 0xA69D),
    (0xA6F0, 0xA6F1),
    (0xA700, 0xA721),
    (0xA788, 0xA78A),
    (0xA7F1, 0xA7F1),
    (0xA7F8, 0xA7F9),
    (0xA806, 0xA806),
    (0xA82C, 0xA82C),
    (0xA8C4, 0xA8C4),
    (0xA8E0, 0xA8F1),
    (0xA92B, 0xA92E),
    (0xA953, 0xA953),
    (0xA9B3, 0xA9B3),
    (0xA9C0, 0xA9C0),
    (0xA9E5, 0xA9E5),
    (0xAA7B, 0xAA7D),
    (0xAABF, 0xAAC2),
    (0xAAF6, 0xAAF6),
    (0xAB5B, 0xAB5F),
    (0xAB69, 0xAB6B),
    (0xABEC, 0xABED),
    (0xFB1E, 0xFB1E),
    (0xFE20, 0xFE2F),
    (0xFF3E, 0xFF3E),
    (0xFF40, 0xFF40),
    (0xFF70, 0xFF70),
    (0xFF9E, 0xFF9F),
    (0xFFE3, 0xFFE3),
    (0x102E0, 0x102E0),
    (0x10780, 0x10785),
    (0x10787, 0x107B0),
    (0x107B2, 0x107BA),
    (0x10A38, 0x10A3A),
    (0x10A3F, 0x10A3F),
    (0x10AE5, 0x10AE6),
    (0x10D22, 0x10D27),
    (0x10D4E, 0x10D4E),
    (0x10D69, 0x10D6D),
    (0x10EFA, 0x10EFA),
    (0x10EFD, 0x10EFF),
    (0x10F46, 0x10F50),
    (0x10F82, 0x10F85),
    (0x11046, 0x11046),
    (0x11070, 0x11070),
    (0x110B9, 0x110BA),
    (0x11133, 0x11134),
    (0x11173, 0x11173),
    (0x111C0, 0x111C0),
    (0x111CA, 0x111CC),
    (0x11235, 0x11236),
    (0x112E9, 0x112EA),
    (0x1133B, 0x1133C),
    (0x1134D, 0x1134D),
    (0x11366, 0x1136C),
    (0x11370, 0x11374),
    (0x113CE, 0x113D0),
    (0x113D2, 0x113D3),
    (0x113E1, 0x113E2),
    (0x11442, 0x11442),
    (0x11446, 0x11446),
    (0x114C2, 0x114C3),
    (0x115BF, 0x115C0),
    (0x1163F, 0x1163F),
    (0x116B6, 0x116B7),
    (0x1172B, 0x1172B),
    (0x11839, 0x1183A),
    (0x1193D, 0x1193E),
    (0x11943, 0x11943),
    (0x119E0, 0x119E0),
    (0x11A34, 0x11A34),
    (0x11A47, 0x11A47),
    (0x11A99, 0x11A99),
    (0x11C3F, 0x11C3F),
    (0x11D42, 0x11D42),
    (0x11D44, 0x11D45),
    (0x11D97, 0x11D97),
    (0x11DD9, 0x11DD9),
    (0x11F41, 0x11F42),
    (0x11F5A, 0x11F5A),
    (0x13447, 0x13455),
    (0x1612F, 0x1612F),
    (0x16AF0, 0x16AF4),
    (0x16B30, 0x16B36),
    (0x16D6B, 0x16D6C),
    (0x16F8F, 0x16F9F),
    (0x16FF0, 0x16FF1),
    (0x1AFF0, 0x1AFF3),
    (0x1AFF5, 0x1AFFB),
    (0x1AFFD, 0x1AFFE),
    (0x1CF00, 0x1CF2D),
    (0x1CF30, 0x1CF46),
    (0x1D167, 0x1D169),
    (0x1D16D, 0x1D172),
    (0x1D17B, 0x1D182),
    (0x1D185, 0x1D18B),
    (0x1D1AA, 0x1D1AD),
    (0x1E030, 0x1E06D),
    (0x1E130, 0x1E136),
    (0x1E2AE, 0x1E2AE),
    (0x1E2EC, 0x1E2EF),
    (0x1E5EE, 0x1E5EF),
    (0x1E8D0, 0x1E8D6),
    (0x1E944, 0x1E946),
    (0x1E948, 0x1E94A),
];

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
