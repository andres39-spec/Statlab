//! Lone surrogate escapes, which `JSON.stringify` writes and serde_json refuses, become U+FFFD.

use statlab_core::json_text::without_lone_surrogates;
use std::borrow::Cow;

fn read(json: &str) -> String {
    serde_json::from_str(&without_lone_surrogates(json)).expect("readable")
}

#[test]
fn lone_surrogates_become_the_replacement_character() {
    assert_eq!(read(r#""a\ud83db""#), "a\u{FFFD}b");
    assert_eq!(read(r#""\ude00""#), "\u{FFFD}");
    assert_eq!(read(r#""\uD83D😀""#), "\u{FFFD}😀");
    assert_eq!(read(r#""\ud83d""#), "\u{FFFD}");
    assert_eq!(read(r#""\ud83d\n""#), "\u{FFFD}\n");
}

#[test]
fn leaves_everything_else_as_it_is() {
    for json in [r#""😀 😀 é \\ud83d \"A""#, r#"{"a": [1, "\\", "\\\\ud800"]}"#, "\"plain\""] {
        assert!(matches!(without_lone_surrogates(json), Cow::Borrowed(_)), "{json}");
    }
    assert_eq!(read(r#""\\ud83d""#), "\\ud83d");
}
