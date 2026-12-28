//! The engine's refusals in Spanish (`i18n::engine_errors`): every message `statlab-engine` can
//! give has its pair of templates, with as many slots in Spanish as in English, and the table
//! holds nothing the engine no longer says.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use statlab_report::i18n::Lang;
use statlab_report::i18n::builder_errors::{BUILDER_ERRORS, BUILDER_WORDS};
use statlab_report::i18n::engine_errors::{ENGINE_ERRORS, WORDS, engine_error, slots};

/// Calls whose argument is a message: the error's constructor, the helpers several modules wrap it
/// in (`fn err(message: &str)`), and gage.rs's `balanced`, which takes the message it refuses with.
const CALLS: &[&str] = &["EngineError::new(", "err(", "balanced("];

/// Calls whose argument is a builder's message (P10): the errors and the ways to them.
const BUILDER_CALLS: &[&str] = &["Err(", "ok_or(", "ok_or_else("];

/// The builders' files whose messages no reader of a dialog or a report sees: Python and Rust text
/// for Show code, and the commands that take JSON.
const NOT_BUILDERS: &[&str] = &["commands.rs", "steps.rs", "rust_program.rs"];

/// Literals in the engine's messages that are not messages: none so far. A literal that is not
/// user-facing may be listed here, with a comment saying why.
const SKIP: &[&str] = &[];

/// The engine's source, each module's tests left out and its comments blanked.
fn engine_sources() -> Vec<(String, String)> {
    sources("../statlab-engine/src")
}

fn builder_sources() -> Vec<(String, String)> {
    let files = sources("src/scripts").into_iter();
    files.filter(|(name, _)| !NOT_BUILDERS.contains(&name.as_str()) && !name.ends_with("_python.rs")).collect()
}

fn sources(folder: &str) -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().path()).collect();
    files.sort();
    files
        .into_iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .map(|path| {
            let text = std::fs::read_to_string(&path).unwrap();
            let code = without_comments(&text);
            let code = match code.find("#[cfg(test)]") {
                Some(at) if code[at..].trim_start_matches("#[cfg(test)]").trim_start().starts_with("mod ") => code[..at].to_owned(),
                _ => code,
            };
            (path.file_name().unwrap().to_string_lossy().into_owned(), code)
        })
        .collect()
}

/// The length of a char literal starting at `i`, if one does (`'"'`, `'\''`), so that its quote
/// is not read as a string's.
fn char_literal(code: &str, i: usize) -> Option<usize> {
    let mut chars = code.get(i..)?.char_indices();
    if chars.next()?.1 != '\'' {
        return None;
    }
    if chars.next()?.1 == '\\' {
        chars.next()?;
    }
    let (at, close) = chars.next()?;
    (close == '\'').then_some(at + 1)
}

/// The source with each `//` comment blanked, strings and char literals kept.
fn without_comments(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let end = string_end(bytes, i);
            out.extend_from_slice(&bytes[i..end]);
            i = end;
        } else if let Some(len) = char_literal(text, i) {
            out.extend_from_slice(&bytes[i..i + len]);
            i += len;
        } else if bytes[i..].starts_with(b"//") {
            while i < bytes.len() && bytes[i] != b'\n' {
                out.push(b' ');
                i += 1;
            }
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

/// Where the string literal starting at `start` ends, past its closing quote.
fn string_end(bytes: &[u8], start: usize) -> usize {
    let mut j = start + 1;
    while bytes[j] != b'"' {
        j += if bytes[j] == b'\\' { 2 } else { 1 };
    }
    j + 1
}

/// The text a string literal stands for: its escapes read, a line continuation skipped.
fn literal_text(raw: &str) -> String {
    let mut out = String::new();
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('\n') => {
                while chars.peek().is_some_and(|c| c.is_whitespace()) {
                    chars.next();
                }
            }
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

/// A `format!` string with each placeholder (`{name}`, `{}`, `{:.3}`) a `{}`, and `{{` and `}}` read.
fn template_of(format: &str) -> String {
    let mut out = String::new();
    let mut rest = format;
    while let Some(c) = rest.chars().next() {
        if rest.starts_with("{{") || rest.starts_with("}}") {
            out.push(c);
            rest = &rest[2..];
        } else if c == '{' {
            let close = rest.find('}').unwrap();
            out.push_str("{}");
            rest = &rest[close + 1..];
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// What the parenthesis just opened at `at` is: a `format!`, a method's call, or anything else.
#[derive(Clone, Copy, PartialEq)]
enum Paren {
    Format,
    Method,
    Other,
}

/// Every message the engine can refuse with, as a template, with the module it is in: the
/// literals in the argument of each call in [`CALLS`] (a `format!` string's placeholders made
/// slots), and the `&str` constants named there. A literal compared with `==` or `!=`, an argument
/// of a method (`.replace(…)`) or empty is not a message.
fn engine_messages() -> BTreeMap<String, String> {
    messages_in(engine_sources(), CALLS)
}

fn messages_in(sources: Vec<(String, String)>, calls: &[&str]) -> BTreeMap<String, String> {
    // By name, then by file, since two files may give one name to different texts.
    let mut constants: HashMap<String, BTreeMap<&str, String>> = HashMap::new();
    for (file, code) in &sources {
        let mut rest = code.as_str();
        while let Some(at) = rest.find("const ") {
            rest = &rest[at + 6..];
            let name: String = rest.chars().take_while(|c| c.is_ascii_uppercase() || *c == '_').collect();
            let after = rest[name.len()..].trim_start();
            if !name.is_empty() && after.starts_with(": &str") {
                let value = after.trim_start_matches(": &str").trim_start().trim_start_matches('=').trim_start();
                if value.starts_with('"') {
                    let end = string_end(value.as_bytes(), 0);
                    constants.entry(name).or_default().insert(file.as_str(), literal_text(&value[1..end - 1]));
                }
            }
        }
    }
    let mut messages = BTreeMap::new();
    for (file, code) in &sources {
        let bytes = code.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let Some(call) = calls.iter().find(|call| {
                bytes[i..].starts_with(call.as_bytes())
                    && (call.starts_with("EngineError")
                        || call.starts_with("ok_or")
                        || i == 0
                        || !(bytes[i - 1].is_ascii_alphanumeric() || b"_.:".contains(&bytes[i - 1])))
            }) else {
                i += 1;
                continue;
            };
            let mut j = i + call.len();
            let mut stack = vec![Paren::Other];
            while !stack.is_empty() {
                let c = bytes[j];
                if c == b'"' {
                    let end = string_end(bytes, j);
                    let text = literal_text(&code[j + 1..end - 1]);
                    let before = code[..j].trim_end();
                    let after = code[end..].trim_start();
                    let compared = before.ends_with("==") || before.ends_with("!=") || after.starts_with("==") || after.starts_with("!=");
                    if !(text.is_empty() || compared || stack.contains(&Paren::Method)) {
                        if before.ends_with("format!(") {
                            messages.entry(template_of(&text)).or_insert_with(|| file.clone());
                        } else {
                            assert!(
                                !stack.contains(&Paren::Format),
                                "{file}: {text:?} is a piece of a message; give the message its words in each language instead"
                            );
                            messages.entry(text).or_insert_with(|| file.clone());
                        }
                    }
                    j = end;
                    continue;
                }
                if let Some(len) = char_literal(code, j) {
                    j += len;
                    continue;
                }
                if bytes[j..].starts_with(b"format!(") {
                    stack.push(Paren::Format);
                    j += "format!(".len();
                    continue;
                }
                match c {
                    b'(' => {
                        let name_start = code[..j].trim_end_matches(|c: char| c.is_ascii_alphanumeric() || c == '_').len();
                        let method = name_start < j && name_start > 0 && bytes[name_start - 1] == b'.';
                        stack.push(if method { Paren::Method } else { Paren::Other });
                    }
                    b')' => {
                        stack.pop();
                    }
                    b'A'..=b'Z' if !bytes[j - 1].is_ascii_alphanumeric() && bytes[j - 1] != b'_' => {
                        let name: String = code[j..].chars().take_while(|c| c.is_ascii_uppercase() || *c == '_').collect();
                        if let Some(texts) = constants.get(&name).filter(|_| name.len() > 1) {
                            // The file's own constant, or else those it may have from another file.
                            let own = texts.get(file.as_str());
                            for text in own.into_iter().chain(texts.values().filter(|_| own.is_none())) {
                                messages.entry(text.clone()).or_insert_with(|| file.clone());
                            }
                            j += name.len();
                            continue;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            i = j;
        }
    }
    for skip in SKIP {
        messages.remove(*skip);
    }
    messages
}

#[test]
fn every_message_of_the_engine_has_its_spanish() {
    let messages = engine_messages();
    assert!(messages.len() > 500, "found only {} messages; has the engine's source moved?", messages.len());
    let table: BTreeSet<&str> = ENGINE_ERRORS.iter().map(|(en, _)| *en).collect();
    let missing: Vec<String> = messages
        .iter()
        .filter(|(message, _)| !table.contains(message.as_str()))
        .map(|(message, file)| format!("{file}: {message}"))
        .collect();
    assert!(missing.is_empty(), "these engine messages have no Spanish in i18n/engine_errors.rs:\n{}", missing.join("\n"));
}

#[test]
fn the_table_holds_only_what_the_engine_says() {
    // Every entry is one of the engine's messages, an instance of one (a helper's word spelled
    // out), EMP crossed's wording of a crossed gage R&R study's, or the graph builder's own refusal,
    // whose filter works before the engine does.
    let messages = engine_messages();
    let templates: Vec<Vec<&str>> = messages.keys().map(|message| message.split("{}").collect()).collect();
    let stale: Vec<&str> = ENGINE_ERRORS
        .iter()
        .map(|(en, _)| *en)
        .filter(|en| {
            let emp = en.strip_prefix("An EMP study").map(|rest| format!("A gage R&R study{rest}"));
            !messages.contains_key(*en)
                && *en != "The filter leaves no rows to draw."
                && !emp.is_some_and(|gage| messages.contains_key(&gage))
                && !templates.iter().any(|segments| segments.len() > 1 && slots(en, segments).is_some())
        })
        .collect();
    assert!(stale.is_empty(), "these entries match nothing the engine says:\n{}", stale.join("\n"));
}

/// A builder's messages: P10's table, or the engine's when both say the same.
#[test]
fn every_refusal_of_a_builder_has_its_spanish_and_the_table_nothing_else() {
    let messages = messages_in(builder_sources(), BUILDER_CALLS);
    assert!(messages.len() > 120, "found only {} messages; have the builders moved?", messages.len());
    let table: BTreeSet<&str> = ENGINE_ERRORS.iter().chain(BUILDER_ERRORS).map(|(en, _)| *en).collect();
    let missing: Vec<String> = messages
        .iter()
        .filter(|(message, _)| !table.contains(message.as_str()))
        .map(|(message, file)| format!("{file}: {message}"))
        .collect();
    assert!(missing.is_empty(), "these refusals have no Spanish in i18n/builder_errors.rs:\n{}", missing.join("\n"));
    let stale: Vec<&str> = BUILDER_ERRORS.iter().map(|(en, _)| *en).filter(|en| !messages.contains_key(*en)).collect();
    assert!(stale.is_empty(), "these entries match nothing a builder says:\n{}", stale.join("\n"));
    assert_eq!(
        engine_error(
            "Turno has 5 different settings: give its low and high levels, so runs set off them are coded as they were run, or keep two levels and center points at their midpoint.",
            Lang::Es
        ),
        "Turno tiene 5 ajustes distintos: indica sus niveles bajo y alto, para codificar como se corrieron las corridas que se apartaron de ellos, o deja dos niveles y puntos centrales a la mitad."
    );
    assert_eq!(engine_error("Cluster variables takes 2 to 50 columns.", Lang::Es), "Agrupar variables admite de 2 a 50 columnas.");
}

#[test]
fn each_pair_has_the_same_slots_and_reads_in_spanish() {
    let mut seen = BTreeSet::new();
    for (en, es) in ENGINE_ERRORS.iter().chain(BUILDER_ERRORS) {
        assert!(seen.insert(*en), "{en:?} is in the table twice");
        assert_eq!(en.matches("{}").count(), es.matches("{}").count(), "{en:?} and {es:?} have different slots");
        assert_ne!(en, es, "{en:?} is not translated");
        assert_eq!(es.trim(), *es, "{es:?} has spaces at its ends");
        assert!(!es.contains("  "), "{es:?} has a double space");
        let end = |text: &str| text.chars().last().filter(|c| !c.is_alphabetic());
        assert_eq!(end(en), end(es), "{en:?} and {es:?} end differently");
    }
    for (en, es) in WORDS.iter().chain(BUILDER_WORDS) {
        assert_ne!(en, es);
    }
}

#[test]
fn translates_at_display_time_and_keeps_the_slots() {
    let es = |message: &str| engine_error(message, Lang::Es);
    assert_eq!(
        engine_error("The significance level must be between 0 and 1.", Lang::En),
        "The significance level must be between 0 and 1."
    );
    assert_eq!(es("The significance level must be between 0 and 1."), "El nivel de significancia debe estar entre 0 y 1.");
    assert_eq!(
        es("Subgroup 3 counts 12 defectives out of 10 items: a P or NP chart's count can't be larger than its subgroup size."),
        "El subgrupo 3 cuenta 12 defectuosos de 10 artículos: el conteo de una gráfica P o NP no puede ser mayor que el tamaño de su subgrupo."
    );
    assert_eq!(es("Diámetro (mm) needs at least 2 values."), "Diámetro (mm) necesita al menos 2 valores.");
    assert_eq!(es("The exponential distribution takes 1 parameters, not 2."), "La distribución exponencial lleva 1 parámetros, no 2.");
    // The most specific template wins: the plain refusal over its `format!` cousin.
    assert_eq!(es("The input is not what this command takes."), "La entrada no es la que este comando recibe.");
    assert_eq!(
        es("The input is not what this command takes: missing field `values` at line 1 column 2."),
        "La entrada no es la que este comando recibe: missing field `values` at line 1 column 2."
    );
    // A helper's word reads in Spanish where it is spelled out.
    assert_eq!(
        es("Part B-7 has two different known standard deviations."),
        "La pieza B-7 tiene dos desviaciones estándar conocidas distintas."
    );
    assert_eq!(es("An EMP study needs at least 2 parts."), "Un estudio EMP necesita al menos 2 piezas.");
    // A message the table does not know comes back as it is.
    assert_eq!(es("Something new went wrong."), "Something new went wrong.");
    assert_eq!(es(""), "");
}
