//! The worksheet's edits: writing, pasting, clearing and renaming, and missing values at a
//! column's end (v1's src/data/worksheet.test.ts).

use statlab_data::js::date_utc;
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_data::worksheet::{
    Column, ColumnType, Conversion, EditError, Fill, Range, Value, Worksheet, cell_at, clear_range, empty_worksheet, paste_block,
    rename_column, row_count, used_column_count, write_block,
};

const MX: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Dmy };
const ES: Regional = Regional { decimal: Decimal::Comma, date_order: DateOrder::Dmy };

fn rows(cells: &[&[&str]]) -> Vec<Vec<String>> {
    cells.iter().map(|row| row.iter().map(|cell| cell.to_string()).collect()).collect()
}

fn n(x: f64) -> Option<Value> {
    Some(Value::Number(x))
}

fn t(s: &str) -> Option<Value> {
    Some(Value::Text(s.to_owned()))
}

fn column(name: &str, kind: ColumnType, values: Vec<Option<Value>>) -> Column {
    Column { name: name.to_owned(), kind, values }
}

fn sheet(columns: Vec<Column>) -> Worksheet {
    Worksheet { columns }
}

fn numbers(values: &[Option<f64>]) -> Vec<Option<Value>> {
    values.iter().map(|value| value.map(Value::Number)).collect()
}

fn write(worksheet: &Worksheet, top: usize, left: usize, block: &[&[&str]], regional: Regional) -> Worksheet {
    write_block(worksheet, top, left, &rows(block), regional, &[]).worksheet
}

fn range(top: i64, left: usize, bottom: i64, right: usize) -> Range {
    Range { top, left, bottom, right }
}

#[test]
fn writing_types_an_empty_column_from_what_is_entered() {
    let result = write_block(&empty_worksheet(), 0, 0, &rows(&[&["10.02"], &["*"], &["10.05"]]), MX, &[]);
    assert_eq!(result.worksheet.columns[0], column("", ColumnType::Numeric, vec![n(10.02), None, n(10.05)]));
    assert!(result.conversions.is_empty());
}

#[test]
fn writing_makes_the_columns_and_rows_it_needs() {
    let sheet = write(&empty_worksheet(), 2, 2, &[&["5"]], MX);
    assert_eq!(sheet.columns.len(), 3);
    assert!(sheet.columns[0].values.is_empty());
    assert_eq!(sheet.columns[2].values, [None, None, n(5.0)]);
    assert_eq!(row_count(&sheet), 3);
}

#[test]
fn writing_text_turns_a_numeric_column_into_text_keeping_the_numbers_as_shown() {
    let start = sheet(vec![column("Diameter", ColumnType::Numeric, vec![n(10.5), None, n(11.0)])]);
    let result = write_block(&start, 1, 0, &rows(&[&["n/a"]]), ES, &[]);
    assert_eq!(result.worksheet.columns[0], column("Diameter", ColumnType::Text, vec![t("10,5"), t("n/a"), t("11")]));
    assert_eq!(result.conversions, [Conversion { column: 0, from: ColumnType::Numeric, to: ColumnType::Text }]);
    // The worksheet it was given stays as it was.
    assert_eq!(start.columns[0].kind, ColumnType::Numeric);
}

#[test]
fn writing_into_a_text_column_keeps_numbers_and_stars_as_typed() {
    let start = sheet(vec![column("Lot", ColumnType::Text, vec![t("A1")])]);
    let result = write_block(&start, 1, 0, &rows(&[&["1,5"]]), MX, &[]);
    assert_eq!(result.worksheet.columns[0].values, [t("A1"), t("1,5")]);
    assert!(result.conversions.is_empty());
    let start = sheet(vec![column("", ColumnType::Text, vec![t("A")])]);
    assert_eq!(write(&start, 1, 0, &[&["*"], &[""]], MX).columns[0].values, [t("A"), t("*")]);
}

#[test]
fn writing_reads_dates_and_retypes_a_column_whose_data_was_cleared() {
    let sheet0 = write(&empty_worksheet(), 0, 0, &[&["02/12/2026"], &["2026-12-03"]], MX);
    let day = |d| date_utc(2026.0, 11.0, d).unwrap();
    assert_eq!(sheet0.columns[0], column("", ColumnType::Date, vec![n(day(2.0)), n(day(3.0))]));
    let start = sheet(vec![column("X", ColumnType::Numeric, vec![])]);
    let result = write_block(&start, 0, 0, &rows(&[&["Good"]]), MX, &[]);
    assert_eq!(result.worksheet.columns[0], column("X", ColumnType::Text, vec![t("Good")]));
    assert!(result.conversions.is_empty());
}

#[test]
fn writing_blanks_over_a_columns_last_values_shortens_it() {
    let start = sheet(vec![column("", ColumnType::Numeric, numbers(&[Some(1.0), Some(2.0), Some(3.0)]))]);
    assert_eq!(write(&start, 1, 0, &[&[""], &[""]], MX).columns[0].values, [n(1.0)]);
}

fn excel() -> Vec<Vec<String>> {
    rows(&[&["Diameter", "Line", "Date"], &["10.02", "A", "01/12/2026"], &["10.05", "B", "02/12/2026"]])
}

fn paste(worksheet: &Worksheet, top: i64, left: usize, block: &[Vec<String>], fill: Option<Fill>) -> Worksheet {
    paste_block(worksheet, top, left, block, MX, fill, &[]).worksheet
}

#[test]
fn pasting_takes_names_from_a_text_row_above_numbers_or_dates() {
    let sheet0 = paste(&empty_worksheet(), 0, 0, &excel(), None);
    assert_eq!(
        sheet0.columns.iter().map(|c| (c.name.as_str(), c.kind)).collect::<Vec<_>>(),
        [("Diameter", ColumnType::Numeric), ("Line", ColumnType::Text), ("Date", ColumnType::Date)]
    );
    assert_eq!(cell_at(&sheet0, 1, 0), n(10.05));
    assert_eq!(row_count(&sheet0), 2);
    // When every column is text, the first row is data.
    let text = paste(&empty_worksheet(), 0, 0, &rows(&[&["A", "x"], &["B", "y"]]), None);
    assert_eq!(text.columns[0], column("", ColumnType::Text, vec![t("A"), t("B")]));
}

#[test]
fn pasting_looks_for_names_only_at_the_top_of_empty_columns() {
    let lower = paste(&empty_worksheet(), 3, 0, &excel(), None);
    assert_eq!((lower.columns[0].name.as_str(), lower.columns[0].kind), ("", ColumnType::Text));
    let filled = sheet(vec![column("", ColumnType::Numeric, vec![n(1.0)])]);
    assert_eq!(paste(&filled, 0, 0, &excel(), None).columns[0].name, "");
}

#[test]
fn pasting_into_the_name_row_takes_unique_names() {
    let sheet0 = paste(&empty_worksheet(), -1, 0, &rows(&[&["Width", "Width"], &["A", "B"]]), None);
    assert_eq!(sheet0.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Width", "Width_2"]);
    assert_eq!(sheet0.columns[0].values, [t("A")]);
    let start = sheet(vec![column("Line", ColumnType::Text, vec![])]);
    assert_eq!(paste(&start, -1, 1, &rows(&[&["line"]]), None).columns[1].name, "line_2");
}

#[test]
fn pasting_one_value_fills_the_selection() {
    let sheet0 = paste(&empty_worksheet(), 0, 0, &rows(&[&["7"]]), Some(Fill { rows: 2, cols: 2 }));
    assert_eq!(sheet0.columns.iter().map(|c| c.values.clone()).collect::<Vec<_>>(), [vec![n(7.0), n(7.0)], vec![n(7.0), n(7.0)]]);
}

#[test]
fn clearing_keeps_types_and_names_unless_the_name_row_is_cleared() {
    let start = sheet(vec![
        column("A", ColumnType::Numeric, numbers(&[Some(1.0), Some(2.0), Some(3.0)])),
        column("B", ColumnType::Text, vec![t("x"), t("y"), t("z")]),
    ]);
    let cleared = clear_range(&start, range(1, 0, 2, 0));
    assert_eq!(cleared.columns[0], column("A", ColumnType::Numeric, vec![n(1.0)]));
    assert_eq!(cleared.columns[1], start.columns[1]);
    let start = sheet(vec![column("A", ColumnType::Numeric, vec![n(1.0)])]);
    assert_eq!(clear_range(&start, range(-1, 0, 0, 0)).columns[0], column("", ColumnType::Numeric, vec![]));
}

#[test]
fn renaming_names_a_column_and_refuses_another_columns_name() {
    let start = sheet(vec![column("Diameter", ColumnType::Numeric, vec![n(1.0)])]);
    let result = rename_column(&start, 2, "  Line ");
    assert_eq!(result.error, None);
    assert_eq!(result.worksheet.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Diameter", "", "Line"]);
    let result = rename_column(&start, 1, "diameter");
    assert_eq!(result.error, Some(EditError::DuplicateName));
    assert_eq!(result.worksheet, start);
    assert_eq!(rename_column(&start, 0, "DIAMETER").worksheet.columns[0].name, "DIAMETER");
}

/// A * at a column's end counts as missing (N*); blank cells past its last entry are outside it.
#[test]
fn a_star_typed_at_or_past_the_end_is_kept_and_blanks_do_not_lengthen_a_column() {
    let start = sheet(vec![column("", ColumnType::Numeric, numbers(&[Some(1.0), Some(2.0)]))]);
    assert_eq!(write(&start, 2, 0, &[&["*"]], MX).columns[0].values, numbers(&[Some(1.0), Some(2.0), None]));
    assert_eq!(write(&start, 4, 0, &[&["*"]], MX).columns[0].values, numbers(&[Some(1.0), Some(2.0), None, None, None]));
    let start = sheet(vec![column("", ColumnType::Numeric, vec![n(1.0)])]);
    assert_eq!(write(&start, 0, 0, &[&["2"], &[""], &[""]], MX).columns[0].values, [n(2.0)]);
    let start = sheet(vec![column("", ColumnType::Numeric, numbers(&[Some(1.0), Some(2.0), None]))]);
    assert_eq!(write(&start, 1, 0, &[&[""]], MX).columns[0].values, numbers(&[Some(1.0), None, None]));
}

#[test]
fn missing_values_at_the_end_survive_a_paste_and_clearing_above_them() {
    let block = rows(&[&["A", "B"], &["1", "5"], &["*", ""], &["3", ""], &["*", ""]]);
    let sheet0 = paste(&empty_worksheet(), 0, 0, &block, None);
    assert_eq!(
        sheet0.columns.iter().map(|c| c.values.clone()).collect::<Vec<_>>(),
        [numbers(&[Some(1.0), None, Some(3.0), None]), numbers(&[Some(5.0)])]
    );
    let one = |values: &[Option<f64>]| sheet(vec![column("", ColumnType::Numeric, numbers(values))]);
    assert_eq!(clear_range(&one(&[Some(1.0), Some(2.0), Some(3.0)]), range(1, 0, 2, 0)).columns[0].values, numbers(&[Some(1.0)]));
    assert_eq!(clear_range(&one(&[Some(1.0), None, Some(3.0)]), range(2, 0, 2, 0)).columns[0].values, numbers(&[Some(1.0), None]));
    assert_eq!(clear_range(&one(&[Some(1.0), Some(2.0), None]), range(0, 0, 0, 0)).columns[0].values, numbers(&[None, Some(2.0), None]));
    // A column of missing values is used.
    assert_eq!(used_column_count(&one(&[None, None])), 1);
    assert_eq!(row_count(&one(&[None, None])), 2);
}
