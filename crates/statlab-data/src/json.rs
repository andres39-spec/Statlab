//! JSON as JavaScript reads and writes it: `JSON.parse` and `JSON.stringify`, for the project files
//! and recipes v1's TypeScript checks field by field. serde_json reads the same text differently at
//! the edges JavaScript does not refuse: a number too large for a double is `Infinity` (not an
//! error), a key given twice keeps its first place and its last value, and `typeof` tells numbers,
//! strings, arrays and objects apart as the checks expect. A field that is not there is `None`,
//! JavaScript's `undefined`.
//!
//! Two limits, which no file StatLab writes comes near: a lone surrogate escape (`"\ud800"`), which
//! a JavaScript string keeps, becomes U+FFFD, since a Rust string cannot hold it; and nesting
//! deeper than 1,000 levels is refused (V8 reads far deeper), so that reading and dropping a value
//! never runs out of stack.

use serde_json::{Map, Number, Value};
use std::collections::HashMap;

use crate::js;

/// A JSON value as `JSON.parse` gives it.
#[derive(Clone, Debug, PartialEq)]
pub enum Js {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Js>),
    /// The keys in the order they first appeared, each with its last value.
    Object(Vec<(String, Js)>),
}

/// The deepest nesting `parse` reads.
pub const MAX_DEPTH: usize = 1000;

impl Js {
    /// `value[key]` for an object's own key; `None` (undefined) for anything else, since no field
    /// the checks read is a property of arrays or strings they would accept.
    pub fn get(&self, key: &str) -> Option<&Js> {
        match self {
            Js::Object(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, value)| value),
            _ => None,
        }
    }
}

/// `value?.[key]`: a field of a value that may itself be undefined.
pub fn get<'a>(value: Option<&'a Js>, key: &str) -> Option<&'a Js> {
    value.and_then(|value| value.get(key))
}

// ---- What the checks ask of a value --------------------------------------------------------

/// `typeof value === 'object' && value !== null`: objects and arrays.
pub fn is_record(value: Option<&Js>) -> bool {
    matches!(value, Some(Js::Object(_) | Js::Array(_)))
}

/// The same, without arrays (`&& !Array.isArray(value)`).
pub fn is_object(value: Option<&Js>) -> bool {
    matches!(value, Some(Js::Object(_)))
}

/// `value === null`.
pub fn is_null(value: Option<&Js>) -> bool {
    matches!(value, Some(Js::Null))
}

/// The number, if `typeof value === 'number'`.
pub fn number(value: Option<&Js>) -> Option<f64> {
    match value {
        Some(Js::Number(x)) => Some(*x),
        _ => None,
    }
}

/// `typeof value === 'number' && Number.isFinite(value)`.
pub fn is_number(value: Option<&Js>) -> bool {
    number(value).is_some_and(f64::is_finite)
}

/// `value === null || isNumber(value)`.
pub fn is_stat(value: Option<&Js>) -> bool {
    is_null(value) || is_number(value)
}

/// `Number.isInteger(value) && value >= 0`.
pub fn is_count(value: Option<&Js>) -> bool {
    number(value).is_some_and(|x| x.is_finite() && x.trunc() == x && x >= 0.0)
}

/// The string, if `typeof value === 'string'`.
pub fn text(value: Option<&Js>) -> Option<&str> {
    match value {
        Some(Js::String(text)) => Some(text),
        _ => None,
    }
}

pub fn is_text(value: Option<&Js>) -> bool {
    text(value).is_some()
}

/// `typeof value === 'boolean'`.
pub fn is_bool(value: Option<&Js>) -> bool {
    matches!(value, Some(Js::Bool(_)))
}

/// The items, if `Array.isArray(value)`.
pub fn array(value: Option<&Js>) -> Option<&[Js]> {
    match value {
        Some(Js::Array(items)) => Some(items),
        _ => None,
    }
}

/// `value === text`.
pub fn is(value: Option<&Js>, text: &str) -> bool {
    self::text(value) == Some(text)
}

/// `list.includes(value)` for a list of strings.
pub fn is_one_of(value: Option<&Js>, list: &[&str]) -> bool {
    text(value).is_some_and(|text| list.contains(&text))
}

/// `Array.isArray(value) && value.every(check)`.
pub fn every(value: Option<&Js>, check: impl Fn(Option<&Js>) -> bool) -> bool {
    array(value).is_some_and(|items| items.iter().all(|item| check(Some(item))))
}

// ---- JSON.parse ------------------------------------------------------------------------------

/// `JSON.parse(text)`, or the reason it throws.
pub fn parse(text: &str) -> Result<Js, String> {
    let mut parser = Parser { bytes: text.as_bytes(), text, at: 0 };
    parser.space();
    let value = parser.value(0)?;
    parser.space();
    if parser.at < parser.bytes.len() {
        return Err(parser.unexpected());
    }
    Ok(value)
}

struct Parser<'a> {
    bytes: &'a [u8],
    text: &'a str,
    at: usize,
}

impl Parser<'_> {
    fn unexpected(&self) -> String {
        match self.text[self.at..].chars().next() {
            Some(c) => format!("Unexpected token '{c}' at position {}", self.at),
            None => "Unexpected end of JSON input".to_owned(),
        }
    }

    fn space(&mut self) {
        while matches!(self.bytes.get(self.at), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn eat(&mut self, byte: u8) -> Result<(), String> {
        if self.bytes.get(self.at) == Some(&byte) {
            self.at += 1;
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    fn literal(&mut self, word: &str, value: Js) -> Result<Js, String> {
        if self.text[self.at..].starts_with(word) {
            self.at += word.len();
            Ok(value)
        } else {
            Err(self.unexpected())
        }
    }

    fn value(&mut self, depth: usize) -> Result<Js, String> {
        if depth > MAX_DEPTH {
            return Err("JSON nested too deeply".to_owned());
        }
        match self.bytes.get(self.at) {
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => self.string().map(Js::String),
            Some(b't') => self.literal("true", Js::Bool(true)),
            Some(b'f') => self.literal("false", Js::Bool(false)),
            Some(b'n') => self.literal("null", Js::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err(self.unexpected()),
        }
    }

    fn digits(&mut self) -> usize {
        let start = self.at;
        while self.bytes.get(self.at).is_some_and(u8::is_ascii_digit) {
            self.at += 1;
        }
        self.at - start
    }

    fn number(&mut self) -> Result<Js, String> {
        let start = self.at;
        if self.bytes.get(self.at) == Some(&b'-') {
            self.at += 1;
        }
        match self.bytes.get(self.at) {
            Some(b'0') => self.at += 1,
            Some(b'1'..=b'9') => {
                self.digits();
            }
            _ => return Err(self.unexpected()),
        }
        if self.bytes.get(self.at) == Some(&b'.') {
            self.at += 1;
            if self.digits() == 0 {
                return Err(self.unexpected());
            }
        }
        if matches!(self.bytes.get(self.at), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.bytes.get(self.at), Some(b'+' | b'-')) {
                self.at += 1;
            }
            if self.digits() == 0 {
                return Err(self.unexpected());
            }
        }
        // Rust's parse rounds correctly, as JavaScript's does, and gives ±∞ past the largest double.
        let x: f64 = self.text[start..self.at].parse().map_err(|_| self.unexpected())?;
        Ok(Js::Number(x))
    }

    fn hex4(&mut self) -> Result<u16, String> {
        let digits = self.bytes.get(self.at..self.at + 4).filter(|d| d.iter().all(u8::is_ascii_hexdigit));
        let Some(digits) = digits else {
            return Err("Bad Unicode escape in JSON".to_owned());
        };
        self.at += 4;
        Ok(u16::from_str_radix(std::str::from_utf8(digits).unwrap_or("0"), 16).unwrap_or(0))
    }

    fn string(&mut self) -> Result<String, String> {
        self.at += 1;
        let mut out = String::new();
        let mut units: Vec<u16> = Vec::new();
        loop {
            let start = self.at;
            while let Some(&b) = self.bytes.get(self.at) {
                if b == b'"' || b == b'\\' || b < 0x20 {
                    break;
                }
                self.at += 1;
            }
            if self.at > start {
                flush(&mut out, &mut units);
                out.push_str(&self.text[start..self.at]);
            }
            match self.bytes.get(self.at) {
                Some(b'"') => {
                    self.at += 1;
                    flush(&mut out, &mut units);
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.at += 1;
                    let escaped = match self.bytes.get(self.at) {
                        Some(b'"') => '"',
                        Some(b'\\') => '\\',
                        Some(b'/') => '/',
                        Some(b'b') => '\u{8}',
                        Some(b'f') => '\u{c}',
                        Some(b'n') => '\n',
                        Some(b'r') => '\r',
                        Some(b't') => '\t',
                        Some(b'u') => {
                            self.at += 1;
                            units.push(self.hex4()?);
                            continue;
                        }
                        _ => {
                            return Err(if self.at >= self.bytes.len() {
                                "Unterminated string in JSON".to_owned()
                            } else {
                                "Bad escaped character in JSON".to_owned()
                            });
                        }
                    };
                    self.at += 1;
                    flush(&mut out, &mut units);
                    out.push(escaped);
                }
                Some(_) => return Err("Bad control character in string literal in JSON".to_owned()),
                None => return Err("Unterminated string in JSON".to_owned()),
            }
        }
    }

    fn array(&mut self, depth: usize) -> Result<Js, String> {
        self.at += 1;
        self.space();
        let mut items = Vec::new();
        if self.bytes.get(self.at) == Some(&b']') {
            self.at += 1;
            return Ok(Js::Array(items));
        }
        loop {
            self.space();
            items.push(self.value(depth + 1)?);
            self.space();
            match self.bytes.get(self.at) {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    return Ok(Js::Array(items));
                }
                _ => return Err(self.unexpected()),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Js, String> {
        self.at += 1;
        self.space();
        let mut entries: Vec<(String, Js)> = Vec::new();
        let mut index: HashMap<String, usize> = HashMap::new();
        if self.bytes.get(self.at) == Some(&b'}') {
            self.at += 1;
            return Ok(Js::Object(entries));
        }
        loop {
            self.space();
            if self.bytes.get(self.at) != Some(&b'"') {
                return Err(self.unexpected());
            }
            let key = self.string()?;
            self.space();
            self.eat(b':')?;
            self.space();
            let value = self.value(depth + 1)?;
            match index.get(&key) {
                Some(&at) => entries[at].1 = value,
                None => {
                    index.insert(key.clone(), entries.len());
                    entries.push((key, value));
                }
            }
            self.space();
            match self.bytes.get(self.at) {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    return Ok(Js::Object(entries));
                }
                _ => return Err(self.unexpected()),
            }
        }
    }
}

/// Write pending UTF-16 units from `\u` escapes, a lone surrogate as U+FFFD.
fn flush(out: &mut String, units: &mut Vec<u16>) {
    if !units.is_empty() {
        out.extend(char::decode_utf16(units.drain(..)).map(|c| c.unwrap_or('\u{FFFD}')));
    }
}

// ---- JSON.stringify --------------------------------------------------------------------------

/// `JSON.stringify(value)`: numbers as `String(x)` (null when not finite), keys that are array
/// indices first and in order, as JavaScript keeps an object's properties, then the rest as they came.
pub fn stringify(value: &Js) -> String {
    let mut out = String::new();
    write(&mut out, value);
    out
}

/// Whether a key is an array index, which JavaScript lists before an object's other keys.
fn index_key(key: &str) -> Option<u32> {
    let n: u32 = key.parse().ok()?;
    (n != u32::MAX && n.to_string() == key).then_some(n)
}

/// An object's keys in JavaScript's order.
pub fn ordered(entries: &[(String, Js)]) -> Vec<&(String, Js)> {
    let mut indices: Vec<(u32, &(String, Js))> = entries.iter().filter_map(|entry| index_key(&entry.0).map(|n| (n, entry))).collect();
    if indices.is_empty() {
        return entries.iter().collect();
    }
    indices.sort_by_key(|(n, _)| *n);
    let mut keys: Vec<&(String, Js)> = indices.into_iter().map(|(_, entry)| entry).collect();
    keys.extend(entries.iter().filter(|entry| index_key(&entry.0).is_none()));
    keys
}

fn write(out: &mut String, value: &Js) {
    match value {
        Js::Null => out.push_str("null"),
        Js::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Js::Number(x) => out.push_str(&if x.is_finite() { js::number_to_string(*x) } else { "null".to_owned() }),
        Js::String(text) => write_string(out, text),
        Js::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(out, item);
            }
            out.push(']');
        }
        Js::Object(entries) => {
            out.push('{');
            for (i, (key, item)) in ordered(entries).into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_string(out, key);
                out.push(':');
                write(out, item);
            }
            out.push('}');
        }
    }
}

/// A string as `JSON.stringify` quotes it.
pub fn write_string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

// ---- To and from serde_json ------------------------------------------------------------------

/// The value serde_json reads, as JavaScript would hold it (serde_json keeps no number it cannot).
pub fn from_serde(value: &Value) -> Js {
    match value {
        Value::Null => Js::Null,
        Value::Bool(b) => Js::Bool(*b),
        Value::Number(n) => Js::Number(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(text) => Js::String(text.clone()),
        Value::Array(items) => Js::Array(items.iter().map(from_serde).collect()),
        Value::Object(map) => Js::Object(map.iter().map(|(k, v)| (k.clone(), from_serde(v))).collect()),
    }
}

/// The value as JSON writes it: a number that is not finite becomes null, as in `JSON.stringify`.
/// A number as serde_json reads it from `JSON.stringify`'s text: a whole number in range is an
/// integer, so a count read into `usize` takes it as it does from a file.
fn serde_number(x: f64) -> Value {
    if x.fract() == 0.0 && (0.0..18_446_744_073_709_551_616.0).contains(&x) {
        Value::from(x as u64)
    } else if x.fract() == 0.0 && (-9_223_372_036_854_775_808.0..0.0).contains(&x) {
        Value::from(x as i64)
    } else {
        Number::from_f64(x).map_or(Value::Null, Value::Number)
    }
}

pub fn to_serde(value: &Js) -> Value {
    match value {
        Js::Null => Value::Null,
        Js::Bool(b) => Value::Bool(*b),
        Js::Number(x) => serde_number(*x),
        Js::String(text) => Value::String(text.clone()),
        Js::Array(items) => Value::Array(items.iter().map(to_serde).collect()),
        Js::Object(entries) => Value::Object(ordered(entries).into_iter().map(|(k, v)| (k.clone(), to_serde(v))).collect::<Map<_, _>>()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_as_json_parse_does() {
        assert_eq!(parse("1e400"), Ok(Js::Number(f64::INFINITY)));
        assert_eq!(parse("-1e400"), Ok(Js::Number(f64::NEG_INFINITY)));
        // A key given twice keeps its first place and its last value.
        let value = parse(r#"{"a":1,"b":2,"a":3}"#).unwrap();
        assert_eq!(value, Js::Object(vec![("a".to_owned(), Js::Number(3.0)), ("b".to_owned(), Js::Number(2.0))]));
        assert_eq!(parse(r#""\ud800""#), Ok(Js::String("\u{fffd}".to_owned())));
        // Whole numbers come out as integers, as serde_json reads them from the text.
        let text = r#"[3,-2,0.5,1e20,-0]"#;
        assert_eq!(to_serde(&parse(text).unwrap()), serde_json::from_str::<Value>(r#"[3,-2,0.5,100000000000000000000,0]"#).unwrap());
        assert_eq!(parse(r#""\ud83d\ude00""#), Ok(Js::String("😀".to_owned())));
        for bad in ["", "01", "1.", "[1,]", "{\"a\":1,}", "'a'", "NaN", "\"\t\"", "[1] x"] {
            assert!(parse(bad).is_err(), "{bad:?}");
        }
        // The outermost value is at depth 0, so MAX_DEPTH + 1 arrays inside one another are read.
        let nested = |levels: usize| format!("{}{}", "[".repeat(levels), "]".repeat(levels));
        assert!(parse(&nested(MAX_DEPTH + 1)).is_ok());
        assert!(parse(&nested(MAX_DEPTH + 2)).is_err());
    }

    #[test]
    fn writes_as_json_stringify_does() {
        let value = parse(r#"{"b":1,"10":2,"2":3,"a":[1.5,-0,1e21,1e-7,null]}"#).unwrap();
        // Keys that are array indexes come first, in ascending order.
        assert_eq!(stringify(&value), r#"{"2":3,"10":2,"b":1,"a":[1.5,0,1e+21,1e-7,null]}"#);
        assert_eq!(stringify(&Js::Array(vec![Js::Number(f64::NAN), Js::Number(f64::INFINITY)])), "[null,null]");
        // Control characters are escaped; U+2028 is not.
        assert_eq!(stringify(&Js::String("\u{1}\"\\\u{2028}".to_owned())), "\"\\u0001\\\"\\\\\u{2028}\"");
    }
}
