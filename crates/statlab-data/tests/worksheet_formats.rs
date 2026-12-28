//! The stored worksheet and autosave records, undo history, and how cells are shown (v1's
//! src/data/storage.test.ts, history.test.ts and format.test.ts).

use serde_json::json;
use statlab_data::format::{column_label, display_number, display_value, format_date, format_number, format_value};
use statlab_data::history::{HISTORY_LIMIT, History};
use statlab_data::js::date_utc;
use statlab_data::json;
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_data::storage::{deserialize, deserialize_js, newest_autosave, read_autosave, serialize};
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};

fn number(x: f64) -> Option<Value> {
    Some(Value::Number(x))
}

fn text(s: &str) -> Option<Value> {
    Some(Value::Text(s.to_owned()))
}

fn column(name: &str, kind: ColumnType, values: Vec<Option<Value>>) -> Column {
    Column { name: name.to_owned(), kind, values }
}

fn day(month: f64, date: f64) -> f64 {
    date_utc(2026.0, month, date).unwrap()
}

#[test]
fn the_stored_worksheet_round_trips_through_json() {
    let sheet = Worksheet {
        columns: vec![
            column("Diameter", ColumnType::Numeric, vec![number(10.02), None, number(10.05)]),
            column("Line", ColumnType::Text, vec![text("A"), None, text("B")]),
            column("When", ColumnType::Date, vec![number(day(11.0, 2.0))]),
            column("", ColumnType::Numeric, vec![]),
        ],
    };
    let stored = serde_json::to_value(serialize(&sheet)).unwrap();
    assert_eq!(stored["version"], 1);
    assert_eq!(deserialize(&stored), Some(sheet));
}

#[test]
fn the_stored_worksheet_refuses_what_is_not_one() {
    let cases = [
        json!(null),
        json!("worksheet"),
        json!({ "version": 99, "columns": [] }),
        json!({ "version": 1, "columns": {} }),
        json!({ "version": 1, "columns": [{ "name": "", "type": "complex", "values": [] }] }),
        json!({ "version": 1, "columns": [{ "name": "", "type": "numeric", "values": ["1"] }] }),
        json!({ "version": 1, "columns": [{ "name": "", "type": "text", "values": [1] }] }),
        json!({ "version": 1, "columns": [{ "type": "numeric", "values": [] }] }),
    ];
    for data in cases {
        assert_eq!(deserialize(&data), None, "{data}");
    }
    // A number too large for a double, which JSON.parse reads as Infinity.
    let infinite = json::parse(r#"{"version":1,"columns":[{"name":"","type":"numeric","values":[1e400]}]}"#).unwrap();
    assert_eq!(deserialize_js(&infinite), None);
}

#[test]
fn autosave_records_read_with_their_time_or_as_oldest() {
    let older = Worksheet { columns: vec![column("A", ColumnType::Numeric, vec![number(1.0)])] };
    let newer = Worksheet { columns: vec![column("A", ColumnType::Numeric, vec![number(1.0), number(2.0)])] };
    let record = json!({ "savedAt": 5, "worksheet": serialize(&newer) });
    let read = read_autosave(&record).unwrap();
    assert_eq!((read.saved_at, read.worksheet), (5.0, newer.clone()));
    let bare = read_autosave(&serde_json::to_value(serialize(&older)).unwrap()).unwrap();
    assert_eq!((bare.saved_at, bare.worksheet), (0.0, older.clone()));
    assert!(read_autosave(&json!({ "savedAt": 5, "worksheet": "nope" })).is_none());
    assert!(read_autosave(&json!(null)).is_none());

    let at = |(time, _): &(f64, &str)| *time;
    let (database, backup) = ((10.0, "database"), (20.0, "backup"));
    assert_eq!(newest_autosave(Some(database), Some(backup), at), Some(backup));
    assert_eq!(newest_autosave(Some(backup), Some(database), at), Some(backup));
    assert_eq!(newest_autosave(None, Some(database), at), Some(database));
    assert_eq!(newest_autosave(None::<(f64, &str)>, None, at), None);
}

#[test]
fn history_undoes_and_redoes_in_order() {
    let h = History::new("a").push("b").push("c");
    assert!(h.can_undo());
    let h = h.undo();
    assert_eq!(h.present, "b");
    let h = h.undo();
    assert_eq!(h.present, "a");
    assert!(!h.can_undo());
    assert_eq!(h.clone().undo(), h);
    let h = h.redo();
    assert_eq!(h.present, "b");
    assert!(h.can_redo());
}

#[test]
fn history_drops_the_redo_branch_on_a_new_change_and_ignores_the_same_value() {
    let h = History::new("a").push("b").push("c").undo().push("d");
    assert!(!h.can_redo());
    assert_eq!(h.undo().present, "b");
    let h = History::new("a");
    assert_eq!(h.clone().push("a"), h);
}

#[test]
fn history_keeps_at_most_its_limit_of_undo_steps() {
    let mut h = History::new(0);
    for i in 1..=HISTORY_LIMIT + 10 {
        h = h.push(i);
    }
    assert_eq!(h.past.len(), HISTORY_LIMIT);
    assert_eq!(h.past[0], 10);
}

const US: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Mdy };
const MX: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Dmy };
const ES: Regional = Regional { decimal: Decimal::Comma, date_order: DateOrder::Dmy };
const JP: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Ymd };

#[test]
fn numbers_show_as_entered_with_the_regional_decimal_mark() {
    assert_eq!(format_number(12.0, MX), "12");
    assert_eq!(format_number(10.0234, MX), "10.0234");
    assert_eq!(format_number(0.1 + 0.2, MX), "0.3");
    assert_eq!(format_number(-1234.5, MX), "-1234.5");
    assert_eq!(format_number(1e21, MX), "1e+21");
    assert_eq!(format_number(10.25, ES), "10,25");
    assert_eq!(format_number(1.5e-7, ES), "1,5e-7");
    // Whole numbers keep every digit, such as a 16-digit serial number, and the largest double
    // keeps its digits rather than reading Infinity (M4 review).
    assert_eq!(format_number(1_234_567_890_123_456.0, MX), "1234567890123456");
    assert_eq!(format_number(f64::MAX, MX), "1.7976931348623157e+308");
    assert_eq!(display_number(f64::MAX, MX), "1.7976931348623157e+308");
    assert_eq!(format_number(-f64::MAX, ES), "-1,7976931348623157e+308");
}

#[test]
fn displayed_numbers_hide_the_noise_calculations_leave() {
    assert_eq!(format_number(10.2 - 10.0, MX), "0.199999999999999");
    assert_eq!(display_number(10.2 - 10.0, MX), "0.2");
    assert_eq!(display_number(1000.2 - 1000.0, MX), "0.2");
    assert_eq!(display_number(1.0 / 3.0, ES), "0,333333333333");
    // The digits before the decimal point are never cut.
    assert_eq!(display_number(12345678901234.0, MX), "12345678901234");
    assert_eq!(display_number(1234567890123.25, MX), "1234567890123");
    assert_eq!(display_number(0.0, MX), "0");
    assert_eq!(display_number(-2.5e-9, MX), "-2.5e-9");
    // Only in numeric columns.
    assert_eq!(display_value(&number(10.2 - 10.0), ColumnType::Numeric, MX), "0.2");
    assert_eq!(display_value(&None, ColumnType::Numeric, MX), "*");
    assert_eq!(display_value(&text("10.2 - 10"), ColumnType::Text, MX), "10.2 - 10");
}

#[test]
fn dates_follow_the_regional_order_with_their_time() {
    let date = day(11.0, 2.0);
    assert_eq!(format_date(date, US), "12/02/2026");
    assert_eq!(format_date(date, MX), "02/12/2026");
    assert_eq!(format_date(date, JP), "2026-12-02");
    assert_eq!(format_date(date + (8.0 * 60.0 + 5.0) * 60_000.0, MX), "02/12/2026 08:05");
    assert_eq!(format_date(date + ((8.0 * 60.0 + 5.0) * 60.0 + 9.0) * 1000.0, MX), "02/12/2026 08:05:09");
}

#[test]
fn values_show_by_column_type_and_missing_ones_as_a_star_or_blank() {
    assert_eq!(format_value(&None, ColumnType::Numeric, MX), "*");
    assert_eq!(format_value(&None, ColumnType::Date, MX), "*");
    assert_eq!(format_value(&None, ColumnType::Text, MX), "");
    assert_eq!(format_value(&number(1.5), ColumnType::Numeric, ES), "1,5");
    assert_eq!(format_value(&number(day(11.0, 2.0)), ColumnType::Date, MX), "02/12/2026");
    assert_eq!(format_value(&text("Line A"), ColumnType::Text, MX), "Line A");
}

#[test]
fn column_labels_count_from_c1_and_mark_text_and_date_columns_with_data() {
    assert_eq!(column_label(0, None), "C1");
    assert_eq!(column_label(9, Some(&column("", ColumnType::Numeric, vec![number(1.0)]))), "C10");
    assert_eq!(column_label(1, Some(&column("", ColumnType::Text, vec![text("A")]))), "C2-T");
    assert_eq!(column_label(2, Some(&column("", ColumnType::Date, vec![number(0.0)]))), "C3-D");
    assert_eq!(column_label(3, Some(&column("", ColumnType::Text, vec![]))), "C4");
}
