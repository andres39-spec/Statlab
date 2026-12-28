//! The names the Learn site keeps out (CLAUDE.md, "Naming and legal"): the articles' tests and the
//! build's checks of the quizzes, exercises and learning paths share them.

/// Whether `text` holds `word` with a word boundary at both ends, as `\b` reads them.
pub fn has_word(text: &str, word: &str) -> bool {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(word)
        .any(|(at, _)| !text[..at].chars().next_back().is_some_and(is_word) && !text[at + word.len()..].chars().next().is_some_and(is_word))
}

/// v1's `TRADEMARKS`: the trademark in `text`, if any.
pub fn trademark(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    for name in [
        concat!("mini", "tab"),
        "shainin",
        "isoplot",
        "sixpack",
        "rolling top 5",
        "gemba kaizen",
        "gembakaizen",
        "blitz qfd",
        "global 8d",
        "treenet",
    ] {
        if lower.contains(name) {
            return Some(name.to_owned());
        }
    }
    for name in ["redx", "red x", "red-x", "greeny", "green y", "green-y"] {
        if has_word(&lower, name) {
            return Some(name.to_owned());
        }
    }
    for name in ["CART", "MARS"] {
        if has_word(text, name) {
            return Some(name.to_owned());
        }
    }
    ["Random Forests", "®", "™"].into_iter().find(|name| text.contains(name)).map(str::to_owned)
}
