//! The text files: delimited text, format detection and decoding, as v1 reads them.

use statlab_data::delimited::{parse_delimited, to_delimited};
use statlab_data::files::detect::{TextEncoding, decode_text, detect_date_order, detect_decimal, detect_delimiter};
use statlab_data::regional::{DateOrder, Decimal};

fn rows(cells: &[&[&str]]) -> Vec<Vec<String>> {
    cells.iter().map(|row| row.iter().map(|cell| cell.to_string()).collect()).collect()
}

#[test]
fn reads_and_writes_rfc_4180() {
    let text = "Width,Note\r\n1.5,\"say \"\"hi\"\", then\nstop\"\r\n2,\"open\nquote";
    let read = parse_delimited(text, b',', true);
    assert_eq!(read, rows(&[&["Width", "Note"], &["1.5", "say \"hi\", then\nstop"], &["2", "\"open"], &["quote", ""]]));
    assert_eq!(parse_delimited("a;b\n", b';', true), rows(&[&["a", "b"]]));
    assert_eq!(parse_delimited("a\nb,c", b',', false), rows(&[&["a"], &["b", "c"]]));
    assert_eq!(to_delimited(&rows(&[&["a,b", "x"], &["\"q\"", "é"]]), ','), "\"a,b\",x\r\n\"\"\"q\"\"\",é");
}

#[test]
fn guesses_the_delimiter_and_conventions() {
    assert_eq!(detect_delimiter("a;b\n1,5;2,5\n3;4", Decimal::Point), b';');
    assert_eq!(detect_delimiter("a\tb\n1\t2", Decimal::Point), b'\t');
    // One column of decimal commas is one column, not two.
    assert_eq!(detect_delimiter("Width\n10,02\n9,98\n10,1", Decimal::Comma), b';');
    assert_eq!(detect_decimal(&rows(&[&["1.234,5", "2,5"]]), Decimal::Point), Decimal::Comma);
    assert_eq!(detect_date_order(&rows(&[&["25/12/2026"], &["1/2/2026"]]), DateOrder::Mdy), DateOrder::Dmy);
    assert_eq!(detect_date_order(&rows(&[&["12/25/26 10:30"]]), DateOrder::Dmy), DateOrder::Mdy);
    assert_eq!(detect_date_order(&rows(&[&["12/25/202"]]), DateOrder::Dmy), DateOrder::Dmy);
}

#[test]
fn decodes_as_browsers_do() {
    assert_eq!(decode_text(b"\xEF\xBB\xBFa,b"), ("a,b".to_string(), TextEncoding::Utf8));
    assert_eq!(decode_text(b"\xFF\xFEa\x00\xE9\x00"), ("aé".to_string(), TextEncoding::Utf16Le));
    assert_eq!(decode_text(b"\xFE\xFF\x00a\xD8\x3D"), ("a\u{FFFD}".to_string(), TextEncoding::Utf16Be));
    // A lead surrogate cut off with an odd byte after it is one error.
    assert_eq!(decode_text(b"\xFF\xFE\x3D\xD8A").0, "\u{FFFD}");
    assert_eq!(decode_text(b"caf\xE9 \x80 \x81"), ("café € \u{81}".to_string(), TextEncoding::Windows1252));
}
