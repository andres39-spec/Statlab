//! JSON text as JavaScript writes it, made readable by serde_json: `JSON.stringify` writes a lone
//! surrogate (half of an emoji cut in two, say in a column name) as an escape, `"\ud83d"`, which a
//! JavaScript string can hold and a Rust string cannot, so serde_json refuses the whole input. Each
//! lone surrogate escape becomes `�`, the replacement character, as statlab-data's own JSON
//! reader makes it; a pair of escapes that makes one character stays as it is.

use std::borrow::Cow;

/// The four hex digits of a `\u` escape starting at `at`, if they are there.
fn escape_at(bytes: &[u8], at: usize) -> Option<u16> {
    let digits = bytes.get(at..at + 6)?;
    if digits[0] != b'\\' || digits[1] != b'u' || !digits[2..].iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    digits[2..].iter().try_fold(0u16, |code, &digit| Some(code * 16 + (digit as char).to_digit(16)? as u16))
}

/// `json` with each lone surrogate escape replaced by `�`; borrowed when it has none.
pub fn without_lone_surrogates(json: &str) -> Cow<'_, str> {
    if !json.contains("\\u") {
        return Cow::Borrowed(json);
    }
    let bytes = json.as_bytes();
    let mut out = String::with_capacity(json.len());
    let (mut copied, mut at, mut changed) = (0, 0, false);
    while at < bytes.len() {
        if bytes[at] != b'\\' {
            at += 1;
            continue;
        }
        match escape_at(bytes, at) {
            Some(0xD800..=0xDBFF) if matches!(escape_at(bytes, at + 6), Some(0xDC00..=0xDFFF)) => at += 12,
            Some(0xD800..=0xDFFF) => {
                out.push_str(&json[copied..at]);
                out.push_str("\\ufffd");
                at += 6;
                copied = at;
                changed = true;
            }
            Some(_) => at += 6,
            // Any other escape is two characters, the second never a backslash that starts one.
            None => at += 2,
        }
    }
    if !changed {
        return Cow::Borrowed(json);
    }
    out.push_str(&json[copied..]);
    Cow::Owned(out)
}
