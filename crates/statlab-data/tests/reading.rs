//! Reading cells, files' conventions and putting a file in the worksheet (v1's
//! src/data/parse.test.ts, src/files/detect.test.ts and importData.test.ts).

use statlab_data::delimited::parse_delimited;
use statlab_data::files::detect::{
    TextEncoding, decimal_unsettled, decode_text, detect_date_order, detect_decimal, detect_delimiter, detect_regional,
    detect_text_regional,
};
use statlab_data::files::import_data::{ImportMode, ImportOptions, import_rows, suggest_header};
use statlab_data::js::date_utc;
use statlab_data::parse::{ParsedCell, infer_type, parse_date, parse_input, parse_number};
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet, empty_worksheet, row_count};

const US: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Mdy };
const MX: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Dmy };
const ES: Regional = Regional { decimal: Decimal::Comma, date_order: DateOrder::Dmy };

fn rows(cells: &[&[&str]]) -> Vec<Vec<String>> {
    cells.iter().map(|row| row.iter().map(|cell| cell.to_string()).collect()).collect()
}

/// `Date.UTC` with a month from 1.
fn utc(y: f64, m: f64, d: f64, h: f64, min: f64, s: f64) -> f64 {
    date_utc(y, m - 1.0, d).unwrap() + ((h * 60.0 + min) * 60.0 + s) * 1000.0
}

fn day(y: f64, m: f64, d: f64) -> f64 {
    utc(y, m, d, 0.0, 0.0, 0.0)
}

#[test]
fn numbers_read_with_decimal_points() {
    for (text, value) in [
        ("12", 12.0),
        ("-3.5", -3.5),
        ("+0.25", 0.25),
        (".5", 0.5),
        ("5.", 5.0),
        ("1e-3", 0.001),
        ("2.5E+2", 250.0),
        ("  42  ", 42.0),
        ("1,234.5", 1234.5),
        ("1,234,567", 1234567.0),
        // The Unicode minus sign, as some programs copy it.
        ("\u{2212}7", -7.0),
    ] {
        assert_eq!(parse_number(text, Decimal::Point), Some(value), "{text:?}");
    }
}

#[test]
fn numbers_read_with_decimal_commas() {
    for (text, value) in [("1,5", 1.5), ("1,23", 1.23), ("-0,25", -0.25), ("1.234,5", 1234.5), ("1.234.567", 1234567.0)] {
        assert_eq!(parse_number(text, Decimal::Comma), Some(value), "{text:?}");
    }
}

#[test]
fn unambiguous_separators_read_whatever_the_preference_and_ambiguous_ones_follow_it() {
    assert_eq!(parse_number("1,5", Decimal::Point), Some(1.5));
    assert_eq!(parse_number("1.234,5", Decimal::Point), Some(1234.5));
    assert_eq!(parse_number("1.5", Decimal::Comma), Some(1.5));
    assert_eq!(parse_number("1,234.5", Decimal::Comma), Some(1234.5));
    assert_eq!(parse_number("1,234", Decimal::Point), Some(1234.0));
    assert_eq!(parse_number("1,234", Decimal::Comma), Some(1.234));
    assert_eq!(parse_number("1.234", Decimal::Point), Some(1.234));
    assert_eq!(parse_number("1.234", Decimal::Comma), Some(1234.0));
}

#[test]
fn what_is_not_a_number_is_refused() {
    for text in ["", "abc", "1.2.3,4,5", "12abc", "1 234", "NaN", "Infinity", "--1", ".", "1e", "0x10", "1e400"] {
        assert_eq!(parse_number(text, Decimal::Point), None, "{text:?}");
    }
}

#[test]
fn dates_read_in_iso_form_everywhere_and_slash_dates_in_the_regional_order() {
    for order in [DateOrder::Mdy, DateOrder::Dmy, DateOrder::Ymd] {
        assert_eq!(parse_date("2026-12-02", order), Some(day(2026.0, 12.0, 2.0)));
        assert_eq!(parse_date("2026-12-02 14:30", order), Some(utc(2026.0, 12.0, 2.0, 14.0, 30.0, 0.0)));
        assert_eq!(parse_date("2026-12-02T14:30:15", order), Some(utc(2026.0, 12.0, 2.0, 14.0, 30.0, 15.0)));
    }
    assert_eq!(parse_date("12/2/2026", DateOrder::Mdy), Some(day(2026.0, 12.0, 2.0)));
    assert_eq!(parse_date("2/12/2026", DateOrder::Dmy), Some(day(2026.0, 12.0, 2.0)));
    assert_eq!(parse_date("02.12.2026", DateOrder::Dmy), Some(day(2026.0, 12.0, 2.0)));
    assert_eq!(parse_date("2026/12/02", DateOrder::Dmy), Some(day(2026.0, 12.0, 2.0)));
    assert_eq!(parse_date("2/12/2026 8:05", DateOrder::Dmy), Some(utc(2026.0, 12.0, 2.0, 8.0, 5.0, 0.0)));
    // Two-digit years are 1970 to 2069.
    assert_eq!(parse_date("12/2/26", DateOrder::Mdy), Some(day(2026.0, 12.0, 2.0)));
    assert_eq!(parse_date("12/2/85", DateOrder::Mdy), Some(day(1985.0, 12.0, 2.0)));
}

#[test]
fn dates_know_leap_years_and_refuse_what_is_not_a_date() {
    assert_eq!(parse_date("29/02/2024", DateOrder::Dmy), Some(day(2024.0, 2.0, 29.0)));
    assert_eq!(parse_date("29/02/2023", DateOrder::Dmy), None);
    assert_eq!(parse_date("29/02/2000", DateOrder::Dmy), Some(day(2000.0, 2.0, 29.0)));
    assert_eq!(parse_date("29/02/1900", DateOrder::Dmy), None);
    for text in ["31/02/2026", "13/13/2026", "2026-13-01", "2026-12-02 24:00", "2026-12-02 10:60", "1/2", "1.5", "abc", "1.234.567"] {
        assert_eq!(parse_date(text, DateOrder::Dmy), None, "{text:?}");
    }
}

#[test]
fn input_is_missing_a_number_a_date_or_text_in_that_order() {
    assert_eq!(parse_input("", MX), ParsedCell::Missing);
    assert_eq!(parse_input("   ", MX), ParsedCell::Missing);
    assert_eq!(parse_input("*", MX), ParsedCell::Missing);
    assert_eq!(parse_input("10.25", MX), ParsedCell::Number(10.25));
    assert_eq!(parse_input("10,25", ES), ParsedCell::Number(10.25));
    assert_eq!(parse_input("2/12/2026", MX), ParsedCell::Date(day(2026.0, 12.0, 2.0)));
    assert_eq!(parse_input("12/2/2026", US), ParsedCell::Date(day(2026.0, 12.0, 2.0)));
    assert_eq!(parse_input("  Line A ", MX), ParsedCell::Text("Line A".into()));
}

#[test]
fn a_column_type_comes_from_its_cells_ignoring_missing_ones() {
    let p = |cells: &[&str]| cells.iter().map(|cell| parse_input(cell, MX)).collect::<Vec<_>>();
    assert_eq!(infer_type(&p(&["1", "", "2.5", "*"])), Some(ColumnType::Numeric));
    assert_eq!(infer_type(&p(&["2026-12-01", "", "2026-12-02"])), Some(ColumnType::Date));
    assert_eq!(infer_type(&p(&["A", "B", "3"])), Some(ColumnType::Text));
    // Numbers and dates together are text.
    assert_eq!(infer_type(&p(&["1", "2026-12-01"])), Some(ColumnType::Text));
    assert_eq!(infer_type(&p(&["", "*"])), None);
}

#[test]
fn the_delimiter_is_found() {
    for (text, delimiter) in [
        ("a,b,c\n1,2,3\n", b','),
        ("Diámetro;Línea\n10,02;A\n10,05;B", b';'),
        ("1,5;2,3\n1,7;2,4\n1,9;2,8", b';'),
        ("a\tb\n1\t2", b'\t'),
        ("a|b\n1|2", b'|'),
        // Semicolons inside quotes don't count.
        ("\"a;b\",c\n\"d;e\",f", b','),
    ] {
        assert_eq!(detect_delimiter(text, Decimal::Point), delimiter, "{text:?}");
    }
}

#[test]
fn one_column_stays_one_column() {
    let read = |text: &str, decimal| parse_delimited(text, detect_delimiter(text, decimal), true);
    assert_ne!(detect_delimiter("value\n1\n2", Decimal::Point), b'\n');
    assert_eq!(read("value\n1\n2", Decimal::Point), rows(&[&["value"], &["1"], &["2"]]));
    // A column of decimal commas from Spanish-language Excel.
    assert_eq!(read("Diámetro\n10,02\n10,05", Decimal::Point), rows(&[&["Diámetro"], &["10,02"], &["10,05"]]));
    // Integers separated by commas stay in columns even where people write 1,5.
    assert_eq!(detect_delimiter("a,b\n1,2\n3,4", Decimal::Comma), b',');
    // A headerless file that reads both ways follows the regional settings.
    assert_eq!(detect_delimiter("1,25\n3,75", Decimal::Point), b',');
    assert_eq!(read("1,25\n3,75", Decimal::Comma), rows(&[&["1,25"], &["3,75"]]));
}

#[test]
fn the_decimal_mark_and_date_order_are_found() {
    assert_eq!(detect_decimal(&rows(&[&["1,5", "2,25"], &["3,0", "4"]]), Decimal::Point), Decimal::Comma);
    assert_eq!(detect_decimal(&rows(&[&["1.5", "2,000.5"]]), Decimal::Comma), Decimal::Point);
    // The majority wins.
    assert_eq!(detect_decimal(&rows(&[&["1,5"], &["2,5"], &["3.5"]]), Decimal::Point), Decimal::Comma);
    // Numbers that read both ways keep the fallback.
    assert_eq!(detect_decimal(&rows(&[&["1,234", "5"]]), Decimal::Point), Decimal::Point);
    assert_eq!(detect_decimal(&rows(&[&["1,234", "5"]]), Decimal::Comma), Decimal::Comma);

    assert_eq!(detect_date_order(&rows(&[&["25/12/2026"], &["01/02/2026"]]), DateOrder::Mdy), DateOrder::Dmy);
    assert_eq!(detect_date_order(&rows(&[&["12/25/2026"], &["01/02/2026"]]), DateOrder::Dmy), DateOrder::Mdy);
    assert_eq!(detect_date_order(&rows(&[&["01/02/2026"], &["2026-12-25"]]), DateOrder::Mdy), DateOrder::Mdy);
    assert_eq!(detect_date_order(&rows(&[&["01/02/2026"]]), DateOrder::Dmy), DateOrder::Dmy);

    assert_eq!(detect_regional(&rows(&[&["1,5", "25/12/2026"]]), US), ES);
}

#[test]
fn text_decodes_from_utf8_windows_1252_and_utf16() {
    let utf8 = "\u{FEFF}Línea;Diámetro".as_bytes();
    assert_eq!(decode_text(utf8), ("Línea;Diámetro".to_owned(), TextEncoding::Utf8));
    let latin1: Vec<u8> = "Línea;Diámetro\r\nA;10,5".chars().map(|ch| ch as u8).collect();
    assert_eq!(decode_text(&latin1), ("Línea;Diámetro\r\nA;10,5".to_owned(), TextEncoding::Windows1252));
    assert_eq!(decode_text(&[0xff, 0xfe, 0x41, 0x00, 0x09, 0x00, 0xed, 0x00]), ("A\tí".to_owned(), TextEncoding::Utf16Le));
    assert_eq!(decode_text(&[0xfe, 0xff, 0x00, 0x41]), ("A".to_owned(), TextEncoding::Utf16Be));
}

fn options(header: bool, decimal: Decimal, date_order: DateOrder, mode: ImportMode, text_columns: Vec<usize>) -> ImportOptions {
    ImportOptions { header, decimal, date_order, mode, text_columns }
}

fn plain() -> ImportOptions {
    options(true, Decimal::Point, DateOrder::Dmy, ImportMode::Replace, Vec::new())
}

fn table() -> Vec<Vec<String>> {
    rows(&[&["Diameter", "Line", "Date"], &["10.02", "A", "01/12/2026"], &["10.05", "B", "02/12/2026"]])
}

fn number(x: f64) -> Option<Value> {
    Some(Value::Number(x))
}

fn text(s: &str) -> Option<Value> {
    Some(Value::Text(s.to_owned()))
}

fn column(name: &str, kind: ColumnType, values: Vec<Option<Value>>) -> Column {
    Column { name: name.to_owned(), kind, values }
}

#[test]
fn an_import_names_and_types_its_columns() {
    let sheet = import_rows(&empty_worksheet(), &table(), &plain()).worksheet;
    assert_eq!(
        sheet.columns,
        [
            column("Diameter", ColumnType::Numeric, vec![number(10.02), number(10.05)]),
            column("Line", ColumnType::Text, vec![text("A"), text("B")]),
            column("Date", ColumnType::Date, vec![number(day(2026.0, 12.0, 1.0)), number(day(2026.0, 12.0, 2.0))]),
        ]
    );
    let headerless = options(false, Decimal::Point, DateOrder::Dmy, ImportMode::Replace, Vec::new());
    let sheet = import_rows(&empty_worksheet(), &rows(&[&["1"], &["2"]]), &headerless).worksheet;
    assert_eq!(sheet.columns, [column("", ColumnType::Numeric, vec![number(1.0), number(2.0)])]);
}

#[test]
fn an_import_reads_the_chosen_decimal_mark_and_date_order() {
    let comma = options(true, Decimal::Comma, DateOrder::Dmy, ImportMode::Replace, Vec::new());
    let sheet = import_rows(&empty_worksheet(), &rows(&[&["x"], &["1,5"], &["1,234"]]), &comma).worksheet;
    assert_eq!(sheet.columns[0].values, [number(1.5), number(1.234)]);
    let mdy = options(true, Decimal::Point, DateOrder::Mdy, ImportMode::Replace, Vec::new());
    let sheet = import_rows(&empty_worksheet(), &rows(&[&["When"], &["12/01/2026"]]), &mdy).worksheet;
    assert_eq!(sheet.columns[0].values, [number(day(2026.0, 12.0, 1.0))]);
}

#[test]
fn an_import_replaces_the_worksheet_or_adds_after_its_last_used_column() {
    let start = Worksheet { columns: vec![column("Old", ColumnType::Numeric, (1..=4).map(|i| number(i.into())).collect())] };
    let sheet = import_rows(&start, &table(), &plain()).worksheet;
    assert_eq!(sheet.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Diameter", "Line", "Date"]);
    assert_eq!(row_count(&sheet), 2);

    let start = Worksheet { columns: vec![column("Line", ColumnType::Text, vec![text("X")]), column("", ColumnType::Numeric, vec![])] };
    let append = options(true, Decimal::Point, DateOrder::Dmy, ImportMode::Append, Vec::new());
    let sheet = import_rows(&start, &table(), &append).worksheet;
    assert_eq!(sheet.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Line", "Diameter", "Line_2", "Date"]);
    assert_eq!(sheet.columns[0].values, [text("X")]);
}

#[test]
fn an_import_keeps_text_columns_ignores_blank_rows_at_the_end_and_takes_a_lone_header() {
    let as_text = options(true, Decimal::Point, DateOrder::Dmy, ImportMode::Replace, vec![0]);
    let sheet = import_rows(&empty_worksheet(), &rows(&[&["Lot", "Size"], &["0012", "5"], &["0100", "6"]]), &as_text).worksheet;
    assert_eq!(
        sheet.columns.iter().map(|c| (c.kind, c.values.clone())).collect::<Vec<_>>(),
        [(ColumnType::Text, vec![text("0012"), text("0100")]), (ColumnType::Numeric, vec![number(5.0), number(6.0)])]
    );
    let sheet = import_rows(&empty_worksheet(), &rows(&[&["a"], &["1"], &[""], &[""]]), &plain()).worksheet;
    assert_eq!(row_count(&sheet), 1);
    let sheet = import_rows(&empty_worksheet(), &rows(&[&["A", "B"]]), &plain()).worksheet;
    assert_eq!(sheet.columns.iter().map(|c| (c.name.as_str(), c.values.len())).collect::<Vec<_>>(), [("A", 0), ("B", 0)]);
}

#[test]
fn a_header_is_suggested_when_the_first_row_is_text() {
    assert!(suggest_header(&table(), MX));
    assert!(suggest_header(&rows(&[&["Name", "Line"], &["Ana", "A"]]), MX));
    assert!(!suggest_header(&rows(&[&["10.02", "A"], &["10.05", "B"]]), MX));
    assert!(!suggest_header(&rows(&[&["01/12/2026"]]), MX));
    assert!(!suggest_header(&rows(&[&["", ""], &["1", "2"]]), MX));
    assert!(!suggest_header(&[], MX));
}

/// A file whose numbers all have three digits after their separator (25.012, 1,234) is read by its
/// own delimiter before the computer's language (M4 review: diameters came in a thousand times too
/// large in Spanish and German).
#[test]
fn the_delimiter_settles_a_decimal_separator_no_number_does() {
    let file = |text: &str, decimal: Decimal| {
        let delimiter = detect_delimiter(text, decimal);
        let rows = parse_delimited(text, delimiter, true);
        (detect_text_regional(&rows, Regional { decimal, date_order: DateOrder::Dmy }, delimiter).decimal, decimal_unsettled(&rows))
    };
    // Comma-separated: a decimal point, whatever the locale.
    assert_eq!(file("Diameter,Operator\n25.012,Ana\n25.008,Luis", Decimal::Comma), (Decimal::Point, true));
    // Semicolons: a decimal comma.
    assert_eq!(file("Peso;Largo\n1,234;10,500", Decimal::Point), (Decimal::Comma, true));
    // Tabs leave it to the locale, and say it was a guess.
    assert_eq!(file("a\tb\n25.012\t25.008", Decimal::Comma), (Decimal::Comma, true));
    // One column: its placeholder delimiter decides nothing.
    let column = rows(&[&["25.012"], &["25.008"]]);
    assert_eq!(detect_text_regional(&column, ES, b';').decimal, Decimal::Comma);
    assert_eq!(detect_text_regional(&column, US, b';').decimal, Decimal::Point);
    // A number that reads one way only settles it.
    assert!(!decimal_unsettled(&rows(&[&["25.012", "25.5"]])));
    assert!(!decimal_unsettled(&rows(&[&["12", "Ana"]])));
}

/// 0.123, 0,123 and -0,500 cannot be thousands, so each settles the decimal separator (M4 review).
#[test]
fn a_lone_zero_before_the_separator_is_a_decimal() {
    assert_eq!(detect_decimal(&rows(&[&["0.123"]]), Decimal::Comma), Decimal::Point);
    assert_eq!(detect_decimal(&rows(&[&["0,123"]]), Decimal::Point), Decimal::Comma);
    assert_eq!(detect_decimal(&rows(&[&["-0,500"]]), Decimal::Point), Decimal::Comma);
    assert_eq!(parse_number("0,123", Decimal::Point), Some(0.123));
    assert_eq!(parse_number("0.500", Decimal::Comma), Some(0.5));
    assert_eq!(parse_number("1,234", Decimal::Point), Some(1234.0));
}

/// In a column of numbers or dates, NA, N/A, #N/A, NaN, NULL and a lone dash are missing values;
/// a column with other text keeps them (M4 review: one NA made a numeric column text).
#[test]
fn missing_value_markers_keep_a_column_numeric() {
    let file = rows(&[&["Width", "Note"], &["1.5", "NA"], &["NA", "ok"], &["#N/A", "-"], &["2.5", "x"], &["null", ""], &["-", "y"]]);
    let options = ImportOptions {
        header: true,
        decimal: Decimal::Point,
        date_order: DateOrder::Dmy,
        mode: ImportMode::Replace,
        text_columns: vec![],
    };
    let sheet = import_rows(&empty_worksheet(), &file, &options).worksheet;
    assert_eq!(sheet.columns[0].kind, ColumnType::Numeric);
    assert_eq!(sheet.columns[0].values, [Some(Value::Number(1.5)), None, None, Some(Value::Number(2.5))]);
    assert_eq!(sheet.columns[1].kind, ColumnType::Text);
    assert_eq!(sheet.columns[1].values[0], Some(Value::Text("NA".to_owned())));
    // A column of markers alone stays as written.
    let only = rows(&[&["NA"], &["N/A"]]);
    let options = ImportOptions { header: false, ..options };
    assert_eq!(import_rows(&empty_worksheet(), &only, &options).worksheet.columns[0].kind, ColumnType::Text);
}
