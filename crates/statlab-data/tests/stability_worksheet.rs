//! The stability study's worksheet (P11): every batch tested at every time, time by time.

use statlab_data::stability_worksheet::{MOST_BATCHES, StabilityNames, add_stability_worksheet, stability_rows, study_ok};
use statlab_data::worksheet::{ColumnType, Value, Worksheet};

#[test]
fn tests_every_batch_at_every_time() {
    assert_eq!(stability_rows(2, 2, 2, None), [(0, 0), (0, 0), (1, 0), (1, 0), (0, 1), (0, 1), (1, 1), (1, 1)]);
    // Shuffled, the times still come in turn, each with every batch, and a seed gives the same rows.
    let rows = stability_rows(6, 5, 1, Some(7));
    assert_eq!(rows, stability_rows(6, 5, 1, Some(7)));
    assert_ne!(rows, stability_rows(6, 5, 1, None));
    for (time, here) in rows.chunks(6).enumerate() {
        let mut batches: Vec<usize> = here.iter().map(|(batch, _)| *batch).collect();
        batches.sort_unstable();
        assert_eq!(batches, [0, 1, 2, 3, 4, 5]);
        assert!(here.iter().all(|(_, at)| *at == time));
    }
}

#[test]
fn refuses_what_is_no_study() {
    assert!(study_ok(3, &[0.0, 3.0, 6.0], 1));
    assert!(!study_ok(0, &[0.0, 3.0], 1));
    assert!(!study_ok(MOST_BATCHES + 1, &[0.0, 3.0], 1));
    assert!(!study_ok(3, &[0.0], 1));
    assert!(!study_ok(3, &[3.0, 0.0], 1));
    assert!(!study_ok(3, &[0.0, 0.0], 1));
    assert!(!study_ok(3, &[-1.0, 3.0], 1));
    assert!(!study_ok(3, &[0.0, f64::NAN], 1));
    assert!(!study_ok(3, &[0.0, 3.0], 0));
}

#[test]
fn writes_four_columns() {
    let names = StabilityNames { run: "Run order", batch: "Batch", time: "Month", response: "Assay" };
    let batches = ["Lot 1".to_owned(), "Lot 2".to_owned()];
    let sheet = add_stability_worksheet(&Worksheet { columns: vec![] }, &stability_rows(2, 2, 1, None), &batches, &[0.0, 3.0], &names);
    let written: Vec<(&str, ColumnType)> = sheet.columns.iter().map(|column| (column.name.as_str(), column.kind)).collect();
    assert_eq!(
        written,
        [("Run order", ColumnType::Numeric), ("Batch", ColumnType::Text), ("Month", ColumnType::Numeric), ("Assay", ColumnType::Numeric)]
    );
    assert_eq!(sheet.columns[1].values[1], Some(Value::Text("Lot 2".to_owned())));
    assert_eq!(sheet.columns[2].values[2], Some(Value::Number(3.0)));
    assert_eq!(sheet.columns[3].values, vec![None; 4]);
}
