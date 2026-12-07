//! Graph › Histogram, Boxplot, Individual value plot and Time series plot against the reference
//! values of scripts/references/normality.py (mpmath) and values worked by hand, as
//! src/analyses/graphs.python.test.ts holds v1's Python to them.

use serde_json::Value;
use statlab_engine::descriptive::NamedColumn;
use statlab_engine::graphical_summary::SummaryColumn;
use statlab_engine::graphs::{
    GroupedBox, GroupedInput, GroupedRow, HistogramInput, HistogramRow, TimeSeriesInput, grouped_graph, histogram_graph, time_series_graph,
};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/normality.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn relative(actual: f64, expected: f64) -> f64 {
    (actual - expected).abs() / expected.abs().max(1e-300)
}

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
}

fn some(values: &[f64]) -> Vec<Option<f64>> {
    values.iter().map(|v| Some(*v)).collect()
}

fn histogram_of(columns: Vec<(&str, Vec<Option<f64>>, u32)>) -> Vec<HistogramRow> {
    let columns = columns.into_iter().map(|(name, values, decimals)| SummaryColumn { name: name.into(), values, decimals }).collect();
    histogram_graph(&HistogramInput { columns }).unwrap().0.into_iter().map(|(_, row)| row).collect()
}

fn boxes_of(values: Vec<Vec<Option<f64>>>, individual: bool) -> Vec<GroupedRow> {
    let boxes = values.into_iter().map(|values| GroupedBox { variable: "X".into(), group: None, values }).collect();
    grouped_graph(&GroupedInput { boxes, individual })
}

#[test]
fn histograms_the_reference_datasets() {
    for (name, case) in references()["cases"].as_object().unwrap() {
        let values = numbers(&case["values"]);
        let [row] = histogram_of(vec![("X", some(&values), 6)]).try_into().unwrap();
        assert_eq!(row.n as f64, case["n"].as_f64().unwrap(), "{name}");
        assert!(relative(row.mean, case["mean"].as_f64().unwrap()) < 1e-12, "{name}");
        assert!(relative(row.stdev, case["stdev"].as_f64().unwrap()) < 1e-11, "{name}");
        assert!(relative(row.skewness, case["skewness"].as_f64().unwrap()) < 1e-9, "{name}");
        assert_eq!(row.bins.counts.iter().sum::<u64>() as usize, row.n, "{name}");
    }
}

#[test]
fn keeps_at_least_five_bars_when_rounding_the_width_up_would_leave_fewer() {
    // 24 values from 19.97 to 20.12: √24 asks for 5 bars, 0.15 / 5 = 0.03 rounds up to 0.05 (4 bars),
    // so the width drops to the next round number, 0.02: bars centred on 19.96 to 20.12, 9 of them.
    let values = [
        20.01, 20.03, 19.99, 20.0, 20.02, 20.04, 19.98, 20.01, 20.0, 20.05, 20.02, 19.99, 20.03, 20.01, 20.0, 20.12, 19.97, 20.02, 20.01,
        20.0, 20.03, 20.02, 20.01, 19.98,
    ];
    let [row] = histogram_of(vec![("Bore", some(&values), 2)]).try_into().unwrap();
    assert_eq!(row.bins.edges, [19.95, 19.97, 19.99, 20.01, 20.03, 20.05, 20.07, 20.09, 20.11, 20.13]);
    assert_eq!(row.bins.counts.iter().sum::<u64>(), 24);
}

#[test]
fn never_makes_bars_narrower_than_the_data_resolution() {
    // Whole numbers 1 to 3: three bars of width 1, not six of width 0.5.
    let [row] = histogram_of(vec![("X", some(&[1.0, 2.0, 2.0, 3.0, 3.0, 3.0]), 0)]).try_into().unwrap();
    assert_eq!(row.bins.edges, [0.5, 1.5, 2.5, 3.5]);
}

#[test]
fn counts_missing_values_and_handles_empty_and_constant_columns() {
    let rows = histogram_of(vec![
        ("A", vec![Some(1.0), None, Some(2.0), Some(3.0), None], 0),
        ("B", vec![None], 0),
        ("C", some(&[4.0, 4.0, 4.0]), 0),
    ]);
    assert_eq!((rows[0].n, rows[0].missing), (3, 2));
    assert_eq!((rows[1].n, rows[1].missing), (0, 1));
    assert!(rows[1].mean.is_nan() && rows[1].bins.edges.is_empty() && rows[1].bins.counts.is_empty());
    assert_eq!((rows[2].n, rows[2].stdev), (3, 0.0));
    assert!(rows[2].skewness.is_nan());
    assert_eq!(rows[2].bins.counts, [3]);
}

#[test]
fn keeps_the_last_column_of_a_repeated_name_in_the_first_place() {
    let rows = histogram_graph(&HistogramInput {
        columns: vec![
            SummaryColumn { name: "A".into(), values: some(&[1.0]), decimals: 0 },
            SummaryColumn { name: "B".into(), values: some(&[2.0]), decimals: 0 },
            SummaryColumn { name: "A".into(), values: some(&[3.0, 4.0]), decimals: 1 },
        ],
    })
    .unwrap();
    assert_eq!(rows.0.iter().map(|(name, row)| (name.as_str(), row.n)).collect::<Vec<_>>(), [("A", 2), ("B", 1)]);
}

#[test]
fn takes_quartiles_as_descriptive_statistics_does() {
    for (name, case) in references()["cases"].as_object().unwrap() {
        let [row] = boxes_of(vec![some(&numbers(&case["values"]))], false).try_into().unwrap();
        assert_eq!([row.q1, row.median, row.q3].to_vec(), numbers(&case["quartiles"]), "{name}");
        assert!(relative(row.mean, case["mean"].as_f64().unwrap()) < 1e-12, "{name}");
    }
}

#[test]
fn stops_the_whiskers_at_the_last_values_within_one_and_a_half_iqr() {
    // Sorted: 2 10 11 12 12 13 13 13 14 14 15 30. Q1 at rank 3.25 (11.25), median at rank 6.5 (13),
    // Q3 at rank 9.75 (14); IQR 2.75, so the fences are 7.125 and 18.125.
    let values = [13.0, 30.0, 10.0, 12.0, 14.0, 11.0, 13.0, 15.0, 12.0, 14.0, 13.0, 2.0];
    let [row] = boxes_of(vec![some(&values)], false).try_into().unwrap();
    assert_eq!((row.n, row.q1, row.median, row.q3), (12, 11.25, 13.0, 14.0));
    assert_eq!(row.outliers, [2.0, 30.0]);
    assert_eq!((row.whisker_low, row.whisker_high), (10.0, 15.0));
    assert_eq!(row.values, None);
}

#[test]
fn lists_every_value_in_order_for_the_individual_value_plot() {
    let [row] = boxes_of(vec![vec![Some(3.0), Some(1.0), None, Some(2.0), Some(1.0)]], true).try_into().unwrap();
    assert_eq!(row.values, Some(vec![1.0, 1.0, 2.0, 3.0]));
    assert_eq!((row.n, row.missing, row.minimum, row.maximum), (4, 1, 1.0, 3.0));
}

#[test]
fn handles_a_group_with_no_values() {
    let rows = boxes_of(vec![vec![None], some(&[5.0, 6.0])], false);
    assert_eq!((rows[0].n, rows[0].missing, rows[0].outliers.len()), (0, 1, 0));
    assert!(rows[0].median.is_nan());
    assert_eq!((rows[1].n, rows[1].median), (2, 5.5));
}

#[test]
fn keeps_a_time_series_in_worksheet_order_with_its_gaps() {
    let result = time_series_graph(&TimeSeriesInput {
        series: vec![
            NamedColumn { name: "Temp".into(), values: vec![Some(20.5), Some(21.0), None, Some(19.5), Some(22.0)] },
            NamedColumn { name: "Load".into(), values: some(&[5.0, 6.0]) },
        ],
    });
    let (temp, load) = (&result.0[0].1, &result.0[1].1);
    assert_eq!(temp.values[..2], [20.5, 21.0]);
    assert!(temp.values[2].is_nan());
    assert_eq!((temp.n, temp.missing, temp.mean, temp.minimum, temp.maximum), (4, 1, 20.75, 19.5, 22.0));
    let sd = ((0.25f64.powi(2) + 0.25f64.powi(2) + 1.25f64.powi(2) + 1.25f64.powi(2)) / 3.0).sqrt();
    assert!(relative(temp.stdev, sd) < 1e-12);
    assert_eq!(load.values, [5.0, 6.0]);
    let json = serde_json::to_value(&result).unwrap();
    assert_eq!(json["Temp"]["values"][2], Value::Null);
}
