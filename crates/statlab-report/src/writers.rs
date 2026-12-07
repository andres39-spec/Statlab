//! The report writers, translated from v1's `src/report/` (`document.ts`, `html.ts`, `markdown.ts`, `pdf.ts`,
//! `fontMetrics.ts`, `notebook.ts`, `bundle.ts`, `zip.ts`): a project as HTML, Markdown, PDF, a
//! notebook and a ZIP. `intl.rs` and `normalize.rs` (with the tables in `unicode.rs`) give the parts of
//! JavaScript they use that Rust lacks: `Intl.DateTimeFormat`'s dates in English and Spanish, and
//! Unicode's NFC and NFD.
//!
//! Where they differ from v1, each module says so: dates are read only in ISO 8601 (as R5's files),
//! the local time is a fixed offset from UTC that the caller gives (V8 knows the zone's rules), and a
//! lone surrogate (text cut in the middle of an emoji) is U+FFFD, which the PDF writes as "?" just as
//! v1 writes the half it keeps.

pub mod bundle;
pub mod commands;
pub mod document;
pub mod font_metrics;
pub mod html;
pub mod intl;
pub mod markdown;
pub mod normalize;
pub mod notebook;
pub mod pdf;
pub mod unicode;
pub mod view_types;
pub mod zip;

/// Bytes as base64 (RFC 4648, with padding), as `btoa` writes a binary string.
pub fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16) | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8) | u32::from(*chunk.get(2).unwrap_or(&0));
        out.push(char::from(DIGITS[(n >> 18) as usize & 63]));
        out.push(char::from(DIGITS[(n >> 12) as usize & 63]));
        out.push(if chunk.len() > 1 { char::from(DIGITS[(n >> 6) as usize & 63]) } else { '=' });
        out.push(if chunk.len() > 2 { char::from(DIGITS[n as usize & 63]) } else { '=' });
    }
    out
}

/// Base64 text back to bytes, or why it is not base64.
pub fn from_base64(text: &str) -> Result<Vec<u8>, String> {
    let value = |c: u8| -> Result<u32, String> {
        Ok(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err(format!("Not base64: {}", char::from(c))),
        }
        .into())
    };
    let bytes = text.trim_end_matches('=').as_bytes();
    let mut out = Vec::with_capacity(bytes.len() * 3 / 4);
    for chunk in bytes.chunks(4) {
        let mut n = 0;
        for (i, &c) in chunk.iter().enumerate() {
            n |= value(c)? << (18 - 6 * i);
        }
        out.push((n >> 16) as u8);
        if chunk.len() > 2 {
            out.push((n >> 8) as u8);
        }
        if chunk.len() > 3 {
            out.push(n as u8);
        }
    }
    Ok(out)
}
