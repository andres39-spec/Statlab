//! Create gage R&R study worksheet: every combination once, in the order asked for.

use statlab_data::gage_worksheet::{
    GageColumnNames, GageRun, MOST_RUNS, RunOrder, add_gage_worksheet, gage_runs, operator_letters, study_size_ok,
};
use statlab_data::worksheet::{ColumnType, Value, Worksheet, used_column_count};

/// Each (trial, operator, part) once, whatever the order.
fn every_combination_once(runs: &[GageRun], parts: usize, operators: usize, trials: usize) {
    assert_eq!(runs.len(), parts * operators * trials);
    let mut seen = vec![false; runs.len()];
    for run in runs {
        assert!(run.part < parts && run.operator < operators && run.trial < trials);
        assert_eq!(run.standard, (run.trial * operators + run.operator) * parts + run.part);
        assert!(!seen[run.standard], "{run:?} twice");
        seen[run.standard] = true;
    }
}

#[test]
fn the_standard_order_takes_trials_then_operators_then_parts() {
    let runs = gage_runs(3, 2, 2, RunOrder::Standard, 1);
    every_combination_once(&runs, 3, 2, 2);
    let order: Vec<(usize, usize, usize)> = runs.iter().map(|run| (run.trial, run.operator, run.part)).collect();
    assert_eq!(
        order,
        [
            (0, 0, 0),
            (0, 0, 1),
            (0, 0, 2),
            (0, 1, 0),
            (0, 1, 1),
            (0, 1, 2),
            (1, 0, 0),
            (1, 0, 1),
            (1, 0, 2),
            (1, 1, 0),
            (1, 1, 1),
            (1, 1, 2)
        ]
    );
}

#[test]
fn shuffles_the_parts_within_each_operator_and_trial() {
    let (parts, operators, trials) = (10, 3, 2);
    let runs = gage_runs(parts, operators, trials, RunOrder::WithinOperators, 20261220);
    every_combination_once(&runs, parts, operators, trials);
    // The operators still take turns, each a block of every part once.
    for (k, block) in runs.chunks(parts).enumerate() {
        assert!(block.iter().all(|run| run.trial == k / operators && run.operator == k % operators));
    }
    // And the parts' order is not the standard one in every block, nor the same in each.
    let orders: Vec<Vec<usize>> = runs.chunks(parts).map(|block| block.iter().map(|run| run.part).collect()).collect();
    assert!(orders.iter().any(|order| *order != (0..parts).collect::<Vec<_>>()));
    assert!(orders.windows(2).any(|pair| pair[0] != pair[1]));
}

#[test]
fn shuffles_every_run_when_asked() {
    let runs = gage_runs(10, 3, 2, RunOrder::All, 7);
    every_combination_once(&runs, 10, 3, 2);
    // The operators no longer take the runs in blocks.
    assert!(runs.chunks(10).any(|block| block.iter().any(|run| run.operator != block[0].operator)));
}

#[test]
fn a_seed_gives_the_same_sheet_and_another_seed_another() {
    for order in [RunOrder::WithinOperators, RunOrder::All] {
        assert_eq!(gage_runs(10, 3, 3, order, 42), gage_runs(10, 3, 3, order, 42));
        assert_ne!(gage_runs(10, 3, 3, order, 42), gage_runs(10, 3, 3, order, 43));
    }
}

#[test]
fn each_part_comes_first_about_as_often_as_any_other() {
    // 20,000 shuffles of 4 parts: each about 5,000 times first, within 4 standard deviations (61).
    let mut first = [0usize; 4];
    for seed in 1..=20_000 {
        first[gage_runs(4, 1, 1, RunOrder::WithinOperators, seed)[0].part] += 1;
    }
    for count in first {
        assert!(count.abs_diff(5_000) < 4 * 61, "{first:?}");
    }
}

#[test]
fn names_operators_as_columns_are_lettered() {
    assert_eq!(operator_letters(3), ["A", "B", "C"]);
    let many = operator_letters(30);
    assert_eq!((many[25].as_str(), many[26].as_str(), many[29].as_str()), ("Z", "AA", "AD"));
}

#[test]
fn limits_the_studys_size() {
    assert!(study_size_ok(10, 3, 2));
    assert!(study_size_ok(2, 1, 1));
    assert!(!study_size_ok(1, 3, 2), "one part");
    assert!(!study_size_ok(10, 0, 2));
    assert!(!study_size_ok(10, 3, 0));
    assert!(!study_size_ok(501, 1, 1));
    assert!(!study_size_ok(10, 51, 1));
    assert!(!study_size_ok(10, 1, 21));
    assert!(!study_size_ok(500, 50, 20), "{} runs", 500 * 50 * 20);
    assert!(500 * 50 * 4 <= MOST_RUNS && study_size_ok(500, 50, 4));
}

#[test]
fn writes_six_columns_after_the_last_used_one() {
    let worksheet = Worksheet {
        columns: vec![statlab_data::worksheet::Column {
            name: "Part".to_owned(),
            kind: ColumnType::Numeric,
            values: vec![Some(Value::Number(1.0))],
        }],
    };
    let runs = gage_runs(2, 2, 1, RunOrder::Standard, 1);
    let names = GageColumnNames {
        run: "Run order",
        standard: "Std order",
        part: "Part",
        operator: "Operator",
        trial: "Trial",
        measurement: "Bore",
    };
    let sheet = add_gage_worksheet(&worksheet, &runs, &["Ana".to_owned(), "Luis".to_owned()], &names);
    assert_eq!(used_column_count(&sheet), 7);
    let names: Vec<&str> = sheet.columns.iter().map(|column| column.name.as_str()).collect();
    // A name already taken gets a number, as every new column does.
    assert_eq!(names, ["Part", "Run order", "Std order", "Part_2", "Operator", "Trial", "Bore"]);
    let numbers = |j: usize| -> Vec<f64> {
        sheet.columns[j].values.iter().map(|value| if let Some(Value::Number(x)) = value { *x } else { f64::NAN }).collect()
    };
    assert_eq!(numbers(1), [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(numbers(2), [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(numbers(3), [1.0, 2.0, 1.0, 2.0]);
    let operators: Vec<Option<Value>> = sheet.columns[4].values.clone();
    assert_eq!(operators[0], Some(Value::Text("Ana".to_owned())));
    assert_eq!(operators[3], Some(Value::Text("Luis".to_owned())));
    assert_eq!(sheet.columns[4].kind, ColumnType::Text);
    assert_eq!(numbers(5), [1.0, 1.0, 1.0, 1.0]);
    assert_eq!(sheet.columns[6].values, vec![None; 4]);
    assert_eq!(sheet.columns[6].kind, ColumnType::Numeric);
}
