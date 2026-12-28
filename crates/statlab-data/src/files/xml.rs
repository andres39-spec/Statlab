//! The XML parsing of v1's Excel reader: read-excel-file 9.3 drives saxen 11 in its plain
//! (non-namespace) mode, so this follows saxen's scan. Text between tags is one event (comments
//! and processing instructions split it; CDATA sections, which read-excel-file never listens for,
//! are skipped), attributes are parsed as saxen parses them (one it warns about is left out), and
//! the entities decoded are saxen's: `&amp;` `&lt;` `&gt;` `&quot;` `&apos;` (and their upper-case
//! names), and decimal and hexadecimal references taken as one UTF-16 unit each, as
//! `String.fromCharCode` takes them. Names lose their namespace prefix, as read-excel-file's
//! `trimXmlnsPrefix` does. A UTF-16 unit that is half of a pair and alone becomes U+FFFD, since
//! Rust's strings cannot hold it.

/// What the parser met.
pub enum Event<'a> {
    /// An opening tag (also for `<x/>`, followed by its closing): its name and attributes, both
    /// without namespace prefixes, the values decoded.
    Open(&'a str, &'a [(String, String)]),
    Close(&'a str),
    /// Decoded text inside the root element.
    Text(String),
}

fn is_space(w: u8) -> bool {
    w == 32 || (9..14).contains(&w)
}

fn find(xml: &str, what: &str, from: usize) -> Option<usize> {
    xml.get(from..)?.find(what).map(|k| k + from)
}

/// `name` after its first colon (`r:id` is `id`); an attribute named `xmlns:…` keeps its prefix.
pub fn trim_prefix(name: &str, attribute: bool) -> &str {
    for (i, c) in name.char_indices() {
        if c == ':' && !(attribute && i == 5 && name.starts_with("xmlns")) {
            return &name[i + 1..];
        }
    }
    name
}

/// `String.fromCharCode(n)`: n taken modulo 2^16.
fn char_code(n: f64) -> u16 {
    if !n.is_finite() { 0 } else { n.trunc().rem_euclid(65536.0) as u16 }
}

/// saxen's `decodeEntities`, as UTF-16 units.
fn decode_units(s: &str) -> Vec<u16> {
    let bytes = s.as_bytes();
    let mut out: Vec<u16> = Vec::with_capacity(s.len());
    let mut copied = 0;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'&' {
            i += 1;
            continue;
        }
        let run = |from: usize, ok: fn(u8) -> bool| {
            let mut k = from;
            while k < bytes.len() && ok(bytes[k]) {
                k += 1;
            }
            k
        };
        let mut replaced: Option<(usize, Vec<u16>)> = None;
        if bytes.get(i + 1) == Some(&b'#') {
            let end = run(i + 2, |b| b.is_ascii_digit());
            if end > i + 2 && bytes.get(end) == Some(&b';') {
                replaced = Some((end + 1, vec![char_code(s[i + 2..end].parse::<f64>().unwrap_or(f64::NAN))]));
            } else if matches!(bytes.get(i + 2), Some(b'x' | b'X')) {
                let end = run(i + 3, |b| b.is_ascii_hexdigit());
                if end > i + 3 && bytes.get(end) == Some(&b';') {
                    // `parseInt(x, 16)`, rounded as V8 rounds it.
                    let value = crate::js::non_decimal(&s[i + 3..end], 16);
                    replaced = Some((end + 1, vec![char_code(value)]));
                }
            }
        } else {
            let end = run(i + 1, |b| b.is_ascii_alphanumeric() || b == b'_');
            if end > i + 1 && bytes.get(end) == Some(&b';') {
                let text = match &s[i + 1..end] {
                    "amp" | "AMP" => "&",
                    "apos" | "APOS" => "'",
                    "gt" | "GT" => ">",
                    "lt" | "LT" => "<",
                    "quot" | "QUOT" => "\"",
                    _ => &s[i..=end],
                };
                replaced = Some((end + 1, text.encode_utf16().collect()));
            }
        }
        match replaced {
            Some((next, units)) => {
                out.extend(s[copied..i].encode_utf16());
                out.extend(units);
                copied = next;
                i = next;
            }
            None => i += 1,
        }
    }
    out.extend(s[copied..].encode_utf16());
    out
}

/// saxen's `decodeEntities`.
pub fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_owned();
    }
    String::from_utf16_lossy(&decode_units(s))
}

/// saxen's `getAttrs` on the attributes of a tag, `s` from `start`; then read-excel-file's
/// renaming, where a prefixed name gives its value to the name without the prefix.
fn attributes(s: &str, start: usize) -> Vec<(String, String)> {
    let b = s.as_bytes();
    let l = b.len();
    let at = |k: usize| b.get(k).copied();
    let name_char = |w: u8| w.is_ascii_alphanumeric() || w == b':' || w == b'.' || w == b'-' || w == b'_';
    let mut attrs: Vec<(String, String)> = Vec::new();
    let mut i = start;
    'parse: while i < l {
        let mut skip = false;
        let w = b[i];
        if is_space(w) {
            i += 1;
            continue;
        }
        if !(w.is_ascii_alphabetic() || w == b'_' || w == b':') {
            skip = true;
        }
        let mut j = i + 1;
        while j < l {
            let w = b[j];
            if name_char(w) {
                j += 1;
                continue;
            }
            if is_space(w) {
                // A name without a value.
                i = j + 1;
                continue 'parse;
            }
            if w == b'=' {
                break;
            }
            skip = true;
            j += 1;
        }
        let name = &s[i..j.min(l)];
        let mut value = None;
        let quote = at(j + 1);
        let mut end: Option<usize>;
        if quote == Some(b'"') || quote == Some(b'\'') {
            let (q, other) = if quote == Some(b'"') { ("\"", "'") } else { ("'", "\"") };
            i = j + 2;
            end = find(s, q, i);
            if end.is_none() {
                end = find(s, other, i);
                if end.is_some() {
                    skip = true;
                }
            }
        } else {
            skip = true;
            j += 1;
            while j < l && !at(j + 1).is_some_and(is_space) {
                j += 1;
            }
            end = Some(j);
        }
        let j_end = match end {
            Some(e) => e,
            None => {
                skip = true;
                l
            }
        };
        if !skip {
            value = Some(&s[i..j_end]);
        }
        let mut j = j_end;
        i = j;
        while j + 1 < l {
            if is_space(b[j + 1]) {
                break;
            }
            if i == j {
                skip = true;
            }
            j += 1;
        }
        i = j + 2;
        if skip || attrs.iter().any(|(n, _)| n == name) {
            continue;
        }
        attrs.push((name.to_owned(), value.unwrap_or_default().to_owned()));
    }
    // read-excel-file's renaming: a prefixed name's value goes to the name without its prefix,
    // over the unprefixed one.
    let mut renamed: Vec<(String, String)> = Vec::with_capacity(attrs.len());
    for prefixed in [false, true] {
        for (name, value) in &attrs {
            let short = trim_prefix(name, true);
            if (short.len() != name.len()) != prefixed {
                continue;
            }
            let value = decode_entities(value);
            match renamed.iter_mut().find(|(n, _)| n == short) {
                Some(slot) => slot.1 = value,
                None => renamed.push((short.to_owned(), value)),
            }
        }
    }
    renamed
}

/// Parse `xml`, calling `on` for each tag and text, or say why it is not XML.
pub fn parse(xml: &str, on: &mut dyn FnMut(Event) -> Result<(), String>) -> Result<(), String> {
    let b = xml.as_bytes();
    let mut stack: Vec<&str> = Vec::new();
    let mut root = false;
    let mut j = 0;
    loop {
        let Some(i) = find(xml, "<", j) else {
            if !stack.is_empty() {
                return Err("unexpected end of file".to_owned());
            }
            if !root {
                return Err("missing start tag".to_owned());
            }
            return Ok(());
        };
        root = true;
        if j != i && !stack.is_empty() {
            on(Event::Text(decode_entities(&xml[j..i])))?;
        }
        let w = b.get(i + 1).copied();
        if w == Some(b'!') {
            if xml[i + 2..].starts_with("[CDATA[") {
                j = find(xml, "]]>", i).ok_or("unclosed cdata")? + 3;
                continue;
            }
            if xml[i + 2..].starts_with("--") {
                j = find(xml, "-->", i).ok_or("unclosed comment")? + 3;
                continue;
            }
        }
        if w == Some(b'?') {
            j = find(xml, "?>", i).ok_or("unclosed question")? + 2;
            continue;
        }
        // The tag's end, past quoted text.
        let mut x = i + 1;
        loop {
            match b.get(x) {
                None => return Err("unclosed tag".to_owned()),
                Some(b'"') => x = find(xml, "\"", x + 1).unwrap_or(x),
                Some(b'\'') => x = find(xml, "'", x + 1).unwrap_or(x),
                Some(b'>') => break,
                _ => {}
            }
            x += 1;
        }
        j = x;
        if w == Some(b'!') {
            j += 1;
            continue;
        }
        if w == Some(b'/') {
            let name = stack.pop().ok_or("missing open tag")?;
            let q = i + 2 + name.len();
            if xml.get(i + 2..q) != Some(name) {
                return Err("closing tag mismatch".to_owned());
            }
            if !b[q.min(j)..j].iter().all(|&w| is_space(w)) {
                return Err("close tag".to_owned());
            }
            on(Event::Close(trim_prefix(name, false)))?;
        } else {
            let self_closing = b[j - 1] == b'/' && j - 1 > i;
            let tag = &xml[i + 1..if self_closing { j - 1 } else { j }];
            let first = tag.bytes().next();
            if !first.is_some_and(|w| w.is_ascii_alphabetic() || w == b'_' || w == b':') {
                return Err("illegal first char nodeName".to_owned());
            }
            let mut name = tag;
            let mut attrs = Vec::new();
            for (q, w) in tag.bytes().enumerate().skip(1) {
                if w.is_ascii_alphanumeric() || matches!(w, b':' | b'-' | b'_' | b'.') {
                    continue;
                }
                if is_space(w) {
                    name = &tag[..q];
                    attrs = attributes(tag, q);
                    break;
                }
                return Err("invalid nodeName".to_owned());
            }
            on(Event::Open(trim_prefix(name, false), &attrs))?;
            if self_closing {
                on(Event::Close(trim_prefix(name, false)))?;
            } else {
                stack.push(name);
            }
        }
        j += 1;
    }
}

/// read-excel-file's `unescapeXlsxString`: `_xHHHH_` is the UTF-16 unit HHHH.
pub fn unescape_xlsx(s: &str) -> String {
    if !s.contains("_x") {
        return s.to_owned();
    }
    let b = s.as_bytes();
    let mut out: Vec<u16> = Vec::with_capacity(s.len());
    let mut copied = 0;
    let mut i = 0;
    while i + 7 <= b.len() {
        if b[i] == b'_' && b[i + 1] == b'x' && b[i + 2..i + 6].iter().all(u8::is_ascii_hexdigit) && b[i + 6] == b'_' {
            out.extend(s[copied..i].encode_utf16());
            out.push(u16::from_str_radix(&s[i + 2..i + 6], 16).unwrap_or(0));
            i += 7;
            copied = i;
        } else {
            i += 1;
        }
    }
    out.extend(s[copied..].encode_utf16());
    String::from_utf16_lossy(&out)
}
