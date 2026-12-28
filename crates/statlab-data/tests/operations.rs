//! The Data and Calc operations (v1's src/data/operations.test.ts). Text sorts here by
//! `natural_code_points`, the order used where no locale's collator is at hand; v1's tests ran
//! with Node's, which orders these values the same way.

use statlab_data::js::date_utc;
use statlab_data::operations::{
    DatePart, Pattern, RecodeRule, SortKey, StackOptions, change_column_type, delete_columns, delete_rows, extract_date_part, filter_rows,
    insert_columns, insert_rows, natural_code_points, parse_row_list, patterned_values, recode_column, sort_rows, stack_columns,
    store_column, unstack_column,
};
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};

const MX: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Dmy };

fn n(x: f64) -> Option<Value> {
    Some(Value::Number(x))
}

fn t(s: &str) -> Option<Value> {
    Some(Value::Text(s.to_owned()))
}

fn nums(values: &[Option<f64>]) -> Vec<Option<Value>> {
    values.iter().map(|value| value.map(Value::Number)).collect()
}

fn texts(values: &[&str]) -> Vec<Option<Value>> {
    values.iter().map(|value| t(value)).collect()
}

fn column(name: &str, kind: ColumnType, values: Vec<Option<Value>>) -> Column {
    Column { name: name.to_owned(), kind, values }
}

fn sheet(columns: Vec<Column>) -> Worksheet {
    Worksheet { columns }
}

fn values(worksheet: &Worksheet) -> Vec<Vec<Option<Value>>> {
    worksheet.columns.iter().map(|column| column.values.clone()).collect()
}

/// `Date.UTC` with a month from 1 and an hour.
fn day(y: f64, m: f64, d: f64, h: f64) -> f64 {
    date_utc(y, m - 1.0, d).unwrap() + h * 3_600_000.0
}

fn diameters() -> Worksheet {
    sheet(vec![
        column("Diameter", ColumnType::Numeric, nums(&[Some(10.2), Some(9.8), None, Some(10.0)])),
        column("Line", ColumnType::Text, texts(&["Line 10", "Line 2", "Line 1", "Line 2"])),
    ])
}

fn sort(worksheet: &Worksheet, columns: &[usize], keys: &[(usize, bool)]) -> Worksheet {
    let keys: Vec<SortKey> = keys.iter().map(|&(column, descending)| SortKey { column, descending }).collect();
    sort_rows(worksheet, columns, &keys, &natural_code_points)
}

#[test]
fn sorting_keeps_missing_values_last_and_ties_in_order() {
    let sorted = sort(&diameters(), &[0, 1], &[(0, false)]);
    assert_eq!(values(&sorted), [nums(&[Some(9.8), Some(10.0), Some(10.2), None]), texts(&["Line 2", "Line 2", "Line 10", "Line 1"])]);
    assert_eq!(values(&sort(&diameters(), &[0, 1], &[(0, true)]))[0], nums(&[Some(10.2), Some(10.0), Some(9.8), None]));
    // Text in natural order.
    let sorted = sort(&diameters(), &[0, 1], &[(1, false)]);
    assert_eq!(values(&sorted), [nums(&[None, Some(9.8), Some(10.0), Some(10.2)]), texts(&["Line 1", "Line 2", "Line 2", "Line 10"])]);
    // Later keys break ties.
    assert_eq!(sort(&diameters(), &[0, 1], &[(1, false), (0, true)]).columns[0].values, nums(&[None, Some(10.0), Some(9.8), Some(10.2)]));
    // Columns not chosen stay as they were.
    assert_eq!(sort(&diameters(), &[0], &[(0, false)]).columns[1], diameters().columns[1]);
}

#[test]
fn rows_are_kept_deleted_and_inserted_across_every_column() {
    assert_eq!(
        values(&filter_rows(&diameters(), |row| row != 1)),
        [nums(&[Some(10.2), None, Some(10.0)]), texts(&["Line 10", "Line 1", "Line 2"])]
    );
    assert_eq!(values(&delete_rows(&diameters(), 1, 2)), [nums(&[Some(10.2), Some(10.0)]), texts(&["Line 10", "Line 2"])]);
    assert_eq!(values(&insert_rows(&diameters(), 1, 2))[0], nums(&[Some(10.2), None, None, Some(9.8), None, Some(10.0)]));
}

#[test]
fn row_lists_read_like_1_to_3_and_7() {
    assert_eq!(parse_row_list("1:3, 7"), Some(vec![0, 1, 2, 6]));
    assert_eq!(parse_row_list(" 5 ; 2 "), Some(vec![1, 4]));
    assert_eq!(parse_row_list("3:1"), Some(vec![0, 1, 2]));
    assert_eq!(parse_row_list("0"), None);
    assert_eq!(parse_row_list("a"), None);
    assert_eq!(parse_row_list(""), None);
    // Past 2^53 a row number cannot be counted on from (this looped for ever before R5).
    assert_eq!(parse_row_list("100000000000000000000"), None);
    assert_eq!(parse_row_list("9007199254740991"), Some(vec![9007199254740990]));
}

#[test]
fn columns_are_inserted_deleted_and_stored_with_unique_names() {
    let inserted = insert_columns(&diameters(), 1, 2);
    assert_eq!(inserted.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Diameter", "", "", "Line"]);
    assert_eq!(delete_columns(&inserted, 1, 2), diameters());
    let stored = store_column(&diameters(), 3, column("diameter", ColumnType::Numeric, nums(&[Some(1.0), None])));
    assert_eq!(
        stored.columns.iter().map(|c| (c.name.as_str(), c.values.clone())).collect::<Vec<_>>(),
        [
            ("Diameter", nums(&[Some(10.2), Some(9.8), None, Some(10.0)])),
            ("Line", texts(&["Line 10", "Line 2", "Line 1", "Line 2"])),
            ("", vec![]),
            ("diameter_2", nums(&[Some(1.0), None])),
        ]
    );
}

fn wide() -> Worksheet {
    sheet(vec![column("Before", ColumnType::Numeric, nums(&[Some(1.0), Some(2.0)])), column("", ColumnType::Numeric, nums(&[Some(3.0)]))])
}

#[test]
fn stacking_records_where_each_value_came_from_and_mixes_types_as_text() {
    let options = StackOptions { target: 2, subscripts: Some(3), names: ["Stacked".into(), "Source".into()] };
    let stacked = stack_columns(&wide(), &[0, 1], &options, MX);
    assert_eq!(
        stacked.columns[2..],
        [
            column("Stacked", ColumnType::Numeric, nums(&[Some(1.0), Some(2.0), Some(3.0)])),
            column("Source", ColumnType::Text, texts(&["Before", "Before", "C2"])),
        ]
    );
    let mut mixed = wide();
    mixed.columns.push(column("Note", ColumnType::Text, texts(&["ok"])));
    let options = StackOptions { target: 3, subscripts: None, names: ["All".into(), String::new()] };
    assert_eq!(stack_columns(&mixed, &[0, 2], &options, MX).columns[3], column("All", ColumnType::Text, texts(&["1", "2", "ok"])));
}

#[test]
fn unstacking_makes_a_column_per_group_in_order_of_appearance() {
    let long = sheet(vec![
        column("Width", ColumnType::Numeric, nums(&[Some(4.1), Some(4.3), Some(4.2), Some(4.4), Some(4.0)])),
        column("Line", ColumnType::Text, vec![t("B"), t("A"), t("B"), None, t("A")]),
    ]);
    assert_eq!(
        unstack_column(&long, 0, 1, 2, MX).columns[2..],
        [
            column("Width_B", ColumnType::Numeric, nums(&[Some(4.1), Some(4.2)])),
            column("Width_A", ColumnType::Numeric, nums(&[Some(4.3), Some(4.0)])),
        ]
    );
}

/// A thousand groups unstack at once, each name kept unique (M4 review: 30 s for 200,000 rows).
#[test]
fn unstacking_many_groups_is_quick_and_names_stay_unique() {
    let rows = 200_000;
    let values: Vec<Option<f64>> = (0..rows).map(|i| Some(i as f64)).collect();
    let groups: Vec<Option<Value>> = (0..rows).map(|i| Some(Value::Text(format!("g{}", i % 1000)))).collect();
    let mut long = sheet(vec![column("Width", ColumnType::Numeric, nums(&values)), column("Line", ColumnType::Text, groups)]);
    long.columns.push(column("Width_g1", ColumnType::Numeric, nums(&[Some(1.0)])));
    let started = std::time::Instant::now();
    let wide = unstack_column(&long, 0, 1, 3, MX);
    assert!(started.elapsed().as_secs_f64() < 5.0, "{:?}", started.elapsed());
    assert_eq!(wide.columns.len(), 1003);
    assert_eq!(wide.columns[3].name, "Width_g0");
    assert_eq!(wide.columns[4].name, "Width_g1_2");
    assert_eq!(wide.columns[3].values.len(), 200);
    assert_eq!(wide.columns[1002].values[0], Some(Value::Number(999.0)));
}

fn rule(from: &str, to: &str) -> RecodeRule {
    RecodeRule { from: from.into(), to: to.into() }
}

#[test]
fn recoding_maps_values_and_ranges_and_types_the_result() {
    let sizes = sheet(vec![column("Size", ColumnType::Numeric, nums(&[Some(1.0), Some(5.0), Some(12.0), None, Some(7.0)]))]);
    let recoded = recode_column(&sizes, 0, &[rule("1:5", "Small"), rule("*", "Unknown")], 1, MX);
    assert_eq!(recoded.columns[1], column("", ColumnType::Text, texts(&["Small", "Small", "12", "Unknown", "7"])));
    // Text matches exactly; numbers recode to numbers.
    let shifts = sheet(vec![column("Shift", ColumnType::Text, texts(&["day", "night", "Day"]))]);
    let recoded = recode_column(&shifts, 0, &[rule("day", "1"), rule("night", "2"), rule("Day", "1")], 0, MX);
    assert_eq!(recoded.columns[0], column("Shift", ColumnType::Numeric, nums(&[Some(1.0), Some(2.0), Some(1.0)])));
    // A number no rule matches keeps every digit (M4 review: 0.30000000000000004 became 0.3).
    let exact = sheet(vec![column("X", ColumnType::Numeric, nums(&[Some(0.1 + 0.2), Some(2.0_f64.sqrt()), Some(9.0)]))]);
    let recoded = recode_column(&exact, 0, &[rule("9", "0")], 1, MX);
    assert_eq!(recoded.columns[1], column("", ColumnType::Numeric, nums(&[Some(0.1 + 0.2), Some(2.0_f64.sqrt()), Some(0.0)])));
}

#[test]
fn changing_a_type_converts_and_counts_what_could_not_be_read() {
    let x = sheet(vec![column("X", ColumnType::Text, vec![t("10.5"), t("n/a"), t("1,5"), None])]);
    let changed = change_column_type(&x, 0, ColumnType::Numeric, MX);
    assert_eq!(changed.worksheet.columns[0], column("X", ColumnType::Numeric, nums(&[Some(10.5), None, Some(1.5), None])));
    assert_eq!(changed.failed, 1);
    let numbers = sheet(vec![column("", ColumnType::Numeric, nums(&[Some(1.5), None]))]);
    let es = Regional { decimal: Decimal::Comma, date_order: DateOrder::Dmy };
    assert_eq!(
        change_column_type(&numbers, 0, ColumnType::Text, es).worksheet.columns[0],
        column("", ColumnType::Text, vec![t("1,5"), None])
    );
    // Dates and numbers convert through Excel's day numbers: 2 Dec 2026, 12:00 is 46358.5.
    let noon = day(2026.0, 12.0, 2.0, 12.0);
    let dates = sheet(vec![column("", ColumnType::Date, vec![n(noon)])]);
    let as_numbers = change_column_type(&dates, 0, ColumnType::Numeric, MX).worksheet;
    assert_eq!(as_numbers.columns[0].values, [n(46358.5)]);
    assert_eq!(change_column_type(&as_numbers, 0, ColumnType::Date, MX).worksheet.columns[0].values, [n(noon)]);
    let text = sheet(vec![column("", ColumnType::Text, texts(&["02/12/2026", "soon"]))]);
    let changed = change_column_type(&text, 0, ColumnType::Date, MX);
    assert_eq!(changed.worksheet.columns[0], column("", ColumnType::Date, vec![n(day(2026.0, 12.0, 2.0, 0.0)), None]));
    assert_eq!(changed.failed, 1);
}

#[test]
fn date_parts_are_extracted() {
    let when = sheet(vec![column("When", ColumnType::Date, vec![n(day(2026.0, 12.0, 31.0, 18.0)), None, n(day(2027.0, 1.0, 4.0, 6.0))])]);
    for (part, expected) in [
        (DatePart::Year, [2026.0, 2027.0]),
        (DatePart::Quarter, [4.0, 1.0]),
        (DatePart::Month, [12.0, 1.0]),
        (DatePart::Day, [31.0, 4.0]),
        // Thursday and Monday.
        (DatePart::Weekday, [4.0, 1.0]),
        // ISO weeks: 31 Dec 2026 is in week 53.
        (DatePart::Week, [53.0, 1.0]),
        (DatePart::Hour, [18.0, 6.0]),
    ] {
        let out = extract_date_part(&when, 0, part, 1);
        assert_eq!(out.columns[1], column("", ColumnType::Numeric, vec![n(expected[0]), None, n(expected[1])]), "{part:?}");
    }
    let dates = extract_date_part(&when, 0, DatePart::Date, 1);
    assert_eq!(dates.columns[1], column("", ColumnType::Date, vec![n(day(2026.0, 12.0, 31.0, 0.0)), None, n(day(2027.0, 1.0, 4.0, 0.0))]));
}

fn pattern(first: f64, last: f64, step: f64, each_times: f64, list_times: f64) -> Option<Vec<f64>> {
    patterned_values(Pattern { first, last, step, each_times, list_times })
}

#[test]
fn patterns_repeat_count_down_and_refuse_what_never_ends() {
    assert_eq!(pattern(1.0, 3.0, 1.0, 2.0, 2.0), Some(vec![1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0]));
    assert_eq!(pattern(1.0, 0.0, -0.25, 1.0, 1.0), Some(vec![1.0, 0.75, 0.5, 0.25, 0.0]));
    // Decimal steps without drift.
    assert_eq!(pattern(0.0, 0.3, 0.1, 1.0, 1.0), Some(vec![0.0, 0.1, 0.2, 0.3]));
    assert_eq!(pattern(1.0, 5.0, 0.0, 1.0, 1.0), None);
    assert_eq!(pattern(1.0, 5.0, -1.0, 1.0, 1.0), None);
    assert_eq!(pattern(1.0, 2.0, 1.0, 0.0, 1.0), None);
    assert_eq!(pattern(1.0, 1e7, 1.0, 1.0, 1.0), None);
}

/// Steps below 0.000001, which `String` writes with an exponent, keep their places (M4 review:
/// they gave zeros).
#[test]
fn tiny_steps_keep_their_places() {
    assert_eq!(pattern(0.0, 3e-7, 1e-7, 1.0, 1.0), Some(vec![0.0, 1e-7, 2e-7, 3e-7]));
    assert_eq!(pattern(0.1, 0.1000002, 1e-7, 1.0, 1.0), Some(vec![0.1, 0.1000001, 0.1000002]));
    assert_eq!(pattern(1e-10, 3e-10, 1e-10, 1.0, 1.0), Some(vec![1e-10, 2e-10, 3e-10]));
    assert_eq!(pattern(0.0, 5e-20, 2.5e-20, 1.0, 1.0), Some(vec![0.0, 2.5e-20, 5e-20]));
}

#[test]
fn missing_values_at_a_columns_end_stay_through_sorts_subsets_and_deletions() {
    let x = |values: &[Option<f64>]| sheet(vec![column("X", ColumnType::Numeric, nums(values))]);
    assert_eq!(values(&sort(&x(&[Some(3.0), None, Some(1.0)]), &[0], &[(0, false)])), [nums(&[Some(1.0), Some(3.0), None])]);
    assert_eq!(values(&filter_rows(&x(&[Some(1.0), Some(2.0), None, Some(4.0)]), |row| row != 3)), [nums(&[Some(1.0), Some(2.0), None])]);
    assert_eq!(values(&delete_rows(&x(&[None, Some(2.0), None]), 1, 1)), [nums(&[None, None])]);
    assert_eq!(
        values(&store_column(&Worksheet::default(), 0, column("R", ColumnType::Numeric, nums(&[Some(1.0), None])))),
        [nums(&[Some(1.0), None])]
    );
}

#[test]
fn rows_past_the_end_of_a_shorter_column_do_not_grow_it() {
    let ws = sheet(vec![
        column("Key", ColumnType::Numeric, nums(&[Some(3.0), Some(1.0), Some(2.0), Some(4.0)])),
        column("Short", ColumnType::Numeric, nums(&[Some(30.0), Some(10.0)])),
    ]);
    // Sorting by Key takes rows 2, 3, 1, 4: Short has no row 3, which becomes missing inside it.
    assert_eq!(
        values(&sort(&ws, &[0, 1], &[(0, false)])),
        [nums(&[Some(1.0), Some(2.0), Some(3.0), Some(4.0)]), nums(&[Some(10.0), None, Some(30.0)])]
    );
    assert_eq!(values(&delete_rows(&ws, 0, 0)), [nums(&[Some(1.0), Some(2.0), Some(4.0)]), nums(&[Some(10.0)])]);
}
