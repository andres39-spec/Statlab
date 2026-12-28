//! Delimited and tab-separated text, CSV export and long files (v1's src/data/delimited.test.ts,
//! tsv.test.ts and extent.test.ts, and src/files/csv.test.ts).

use statlab_data::delimited::{parse_delimited, parse_tsv, to_delimited, to_tsv};
use statlab_data::files::csv::{CsvOptions, csv_options_for, worksheet_to_csv};
use statlab_data::files::import_data::{ImportMode, ImportOptions, count_data, import_rows};
use statlab_data::js::date_utc;
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet, empty_worksheet, row_count};

fn rows(cells: &[&[&str]]) -> Vec<Vec<String>> {
    cells.iter().map(|row| row.iter().map(|cell| cell.to_string()).collect()).collect()
}

#[test]
fn reads_comma_separated_text_with_crlf_and_a_trailing_line_break() {
    assert_eq!(parse_delimited("a,b\r\n1,2\r\n", b',', true), rows(&[&["a", "b"], &["1", "2"]]));
}

#[test]
fn reads_semicolon_separated_text_with_decimal_commas() {
    assert_eq!(parse_delimited("a;b\n1,5;2", b';', true), rows(&[&["a", "b"], &["1,5", "2"]]));
}

#[test]
fn unquotes_cells_holding_the_delimiter_quotes_and_line_breaks() {
    assert_eq!(
        parse_delimited("\"Smith, J\",\"say \"\"hi\"\"\",\"two\nlines\"\n", b',', true),
        rows(&[&["Smith, J", "say \"hi\"", "two\nlines"]])
    );
}

#[test]
fn accepts_old_mac_line_endings() {
    assert_eq!(parse_delimited("a,b\r1,2", b',', true), rows(&[&["a", "b"], &["1", "2"]]));
}

#[test]
fn keeps_blank_lines_inside_the_data_as_empty_rows() {
    assert_eq!(parse_delimited("a\n\nb", b',', true), rows(&[&["a"], &[""], &["b"]]));
}

#[test]
fn quotes_only_the_cells_that_need_it_and_round_trips() {
    assert_eq!(to_delimited(&rows(&[&["Smith, J", "x;y", "5\" bolt", "plain"]]), ','), "\"Smith, J\",x;y,\"5\"\" bolt\",plain");
    assert_eq!(to_delimited(&rows(&[&["Smith, J", "x;y"]]), ';'), "Smith, J;\"x;y\"");
    let block = rows(&[&["a,b", "c\nd", "e\"f"], &["", "1", "2"]]);
    assert_eq!(parse_delimited(&to_delimited(&block, ','), b',', true), block);
}

#[test]
fn reads_tab_separated_blocks_as_spreadsheets_copy_them() {
    assert_eq!(parse_tsv("Diameter\tLine\r\n10.02\tA\r\n10.05\tB\r\n"), rows(&[&["Diameter", "Line"], &["10.02", "A"], &["10.05", "B"]]));
    assert_eq!(parse_tsv("1\n2\n3"), rows(&[&["1"], &["2"], &["3"]]));
    assert_eq!(parse_tsv("42"), rows(&[&["42"]]));
    // Empty cells are kept and ragged rows padded.
    assert_eq!(parse_tsv("1\t\t3\n4\n"), rows(&[&["1", "", "3"], &["4", "", ""]]));
    // Quoted as Excel writes them.
    assert_eq!(parse_tsv("\"two\nlines\"\t\"a\tb\"\t\"5\"\" bolt\"\n"), rows(&[&["two\nlines", "a\tb", "5\" bolt"]]));
    // A stray quote inside an unquoted cell stays.
    assert_eq!(parse_tsv("5\" bolt\tx"), rows(&[&["5\" bolt", "x"]]));
    // An unterminated quote reads literally instead of swallowing the rest.
    assert_eq!(parse_tsv("\"abc\tdef\n1\t2"), rows(&[&["\"abc", "def"], &["1", "2"]]));
    assert!(parse_tsv("").is_empty());
}

#[test]
fn writes_tab_separated_text_quoting_what_needs_it() {
    assert_eq!(to_tsv(&rows(&[&["a", "b"], &["1", ""]])), "a\tb\r\n1\t");
    let block = rows(&[&["two\nlines", "a\tb", "5\" bolt", "plain"]]);
    let text = to_tsv(&block);
    assert_eq!(text, "\"two\nlines\"\t\"a\tb\"\t\"5\"\" bolt\"\tplain");
    assert_eq!(parse_tsv(&text), block);
}

fn csv_sheet() -> Worksheet {
    let number = |x: f64| Some(Value::Number(x));
    let text = |s: &str| Some(Value::Text(s.to_owned()));
    let day = date_utc(2026.0, 11.0, 2.0).unwrap();
    Worksheet {
        columns: vec![
            Column { name: "Diameter".into(), kind: ColumnType::Numeric, values: vec![number(10.5), None, number(9.75)] },
            Column { name: "Line".into(), kind: ColumnType::Text, values: vec![text("A"), text("B, east"), text("5\" bolt")] },
            Column {
                name: String::new(),
                kind: ColumnType::Date,
                values: vec![number(day), None, number(day + (8.0 * 60.0 + 5.0) * 60_000.0)],
            },
            Column { name: String::new(), kind: ColumnType::Numeric, values: vec![] },
        ],
    }
}

#[test]
fn csv_follows_the_regional_decimal_mark() {
    let regional = |decimal| Regional { decimal, date_order: DateOrder::Dmy };
    assert_eq!(csv_options_for(regional(Decimal::Point)), CsvOptions { delimiter: ',', decimal: Decimal::Point });
    assert_eq!(csv_options_for(regional(Decimal::Comma)), CsvOptions { delimiter: ';', decimal: Decimal::Comma });
}

#[test]
fn csv_writes_names_or_labels_values_blank_missing_cells_and_iso_dates() {
    let sheet = csv_sheet();
    assert_eq!(
        worksheet_to_csv(&sheet, CsvOptions { delimiter: ',', decimal: Decimal::Point }),
        "Diameter,Line,C3\r\n10.5,A,2026-12-02\r\n,\"B, east\",\r\n9.75,\"5\"\" bolt\",2026-12-02 08:05\r\n"
    );
    let comma = worksheet_to_csv(&sheet, CsvOptions { delimiter: ';', decimal: Decimal::Comma });
    assert_eq!(comma.split("\r\n").nth(1), Some("10,5;A;2026-12-02"));
    assert_eq!(worksheet_to_csv(&Worksheet::default(), CsvOptions { delimiter: ',', decimal: Decimal::Point }), "");
}

/// Long files overflowed v1's call stack past roughly 100,000 rows (`Math.max(...values)`).
#[test]
fn reads_a_long_csv_file_into_the_worksheet() {
    const LONG: usize = 300_000;
    let text: Vec<String> = (0..LONG).map(|i| format!("{i},{}", i % 7)).collect();
    let block = parse_delimited(&text.join("\r\n"), b',', true);
    assert_eq!(block.len(), LONG);
    assert_eq!(count_data(&block, false), (LONG, 2));
    let options = |header| ImportOptions {
        header,
        decimal: Decimal::Point,
        date_order: DateOrder::Mdy,
        mode: ImportMode::Replace,
        text_columns: Vec::new(),
    };
    assert_eq!(row_count(&import_rows(&empty_worksheet(), &block, &options(false)).worksheet), LONG);
    let mut named = rows(&[&["x", "y"]]);
    named.extend(block);
    let pasted = import_rows(&empty_worksheet(), &named, &options(true)).worksheet;
    assert_eq!(pasted.columns.iter().map(|column| column.name.as_str()).collect::<Vec<_>>(), ["x", "y"]);
}
