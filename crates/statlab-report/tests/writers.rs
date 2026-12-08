//! A few fixed cases of File › Report's writers; the differential tests in
//! `src/report/report.differential.test.ts` hold every writer to v1 in Node, byte for byte.

use statlab_report::i18n::Lang;
use statlab_report::writers::document::file_slug;
use statlab_report::writers::intl::{DateStyle, format_date};
use statlab_report::writers::markdown::escape_markdown;
use statlab_report::writers::normalize::{nfc, nfd};
use statlab_report::writers::notebook::notebook_name;
use statlab_report::writers::pdf::win_ansi;
use statlab_report::writers::zip::{ZipFile, crc32, zip};
use statlab_report::writers::{base64, from_base64};

#[test]
fn base64_both_ways() {
    assert_eq!(base64(b"hello"), "aGVsbG8=");
    assert_eq!(base64(b""), "");
    assert_eq!(from_base64("aGVsbG8=").unwrap(), b"hello");
    let bytes: Vec<u8> = (0..=255).collect();
    assert_eq!(from_base64(&base64(&bytes)).unwrap(), bytes);
}

#[test]
fn normalizes_as_javascript() {
    assert_eq!(nfc("e\u{301}"), "é");
    assert_eq!(nfd("é"), "e\u{301}");
    // Marks sort by combining class: below (220) before above (230).
    assert_eq!(nfd("a\u{301}\u{316}"), "a\u{316}\u{301}");
    // Hangul syllables are worked out, not listed.
    assert_eq!(nfd("한"), "\u{1112}\u{1161}\u{11AB}");
    assert_eq!(nfc("\u{1112}\u{1161}\u{11AB}"), "한");
    // Singletons never compose back: the Ångström sign becomes Å.
    assert_eq!(nfc("\u{212B}"), "Å");
}

#[test]
fn pdf_text_in_win_ansi() {
    assert_eq!(win_ansi("€ café"), [0x80, b' ', b'c', b'a', b'f', 0xE9]);
    // Combining marks join their letter; letters outside the encoding keep their base or become ?.
    assert_eq!(win_ansi("e\u{301}"), [0xE9]);
    assert_eq!(win_ansi("ā"), b"a");
    assert_eq!(win_ansi("中"), b"?");
}

#[test]
fn file_slugs() {
    assert_eq!(file_slug("Análisis de Capacidad (línea 3) — Ñandú"), "analisis-de-capacidad-linea-3-nandu");
    assert_eq!(file_slug("***"), "report");
    assert_eq!(file_slug(&"a".repeat(80)).len(), 60);
}

#[test]
fn dates_as_intl_writes_them() {
    let time = 1_796_655_849_000.0; // 7 December 2026, 15:04:09 UTC
    assert_eq!(format_date(time, 0.0, Lang::En, DateStyle::MediumShort), "Dec 7, 2026, 3:04 PM");
    assert_eq!(format_date(time, 0.0, Lang::En, DateStyle::Long), "December 7, 2026");
    assert_eq!(format_date(time, 330.0, Lang::En, DateStyle::LongShort), "December 7, 2026 at 8:34 PM");
    assert_eq!(format_date(time, 0.0, Lang::Es, DateStyle::MediumShort), "7 dic 2026, 15:04");
    assert_eq!(format_date(time, 0.0, Lang::Es, DateStyle::Long), "7 de diciembre de 2026");
    assert_eq!(format_date(time, 330.0, Lang::Es, DateStyle::LongShort), "7 de diciembre de 2026 a las 20:34");
}

#[test]
fn markdown_escapes() {
    assert_eq!(escape_markdown("a*b_c"), "a\\*b\\_c");
    assert_eq!(escape_markdown("# not a heading"), "\\# not a heading");
}

#[test]
fn notebook_names() {
    assert_eq!(notebook_name("histogram.py"), "histogram.ipynb");
    assert_eq!(notebook_name("Histogram.PY"), "Histogram.ipynb");
    assert_eq!(notebook_name("año"), "año.ipynb");
}

#[test]
fn stored_zip() {
    assert_eq!(crc32(b"hello"), 0x3610_a686);
    let archive = zip(&[ZipFile { name: "a.txt".into(), data: b"hello".to_vec() }], 1_796_655_849_000.0, 0.0);
    assert_eq!(&archive[..4], b"PK\x03\x04");
    // A local header (30 + name + data), a central entry (46 + name) and the end record (22).
    assert_eq!(archive.len(), 30 + 5 + 5 + 46 + 5 + 22);
    assert_eq!(&archive[archive.len() - 22..archive.len() - 18], b"PK\x05\x06");
}
