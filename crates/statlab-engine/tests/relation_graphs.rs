//! Graph › Scatterplot, Matrix plot and Bubble plot against NIST StRD's certified Norris fit and the
//! reference values of scripts/references/graphStatistics.py (mpmath), as
//! src/analyses/relationGraphs.python.test.ts holds v1's Python to them.

use serde_json::Value;
use statlab_engine::descriptive::NamedColumn;
use statlab_engine::relation_graphs::{
    BubbleInput, Fit, MatrixInput, ScatterGroupInput, ScatterInput, ScatterPlotInput, bubble_plot, matrix_plot, scatterplot,
};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/graph-statistics.json", env!("CARGO_MANIFEST_DIR"));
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

fn one_line(x: &[f64], y: &[f64]) -> Fit {
    let input = ScatterInput {
        plots: vec![ScatterPlotInput {
            y: "y".into(),
            x: "x".into(),
            groups: vec![ScatterGroupInput { group: None, x: some(x), y: some(y) }],
        }],
        line: "linear".into(),
    };
    let result = scatterplot(&input);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].missing, 0);
    assert_eq!(result[0].groups[0].x.len(), x.len());
    result[0].groups[0].fit
}

fn assert_fit(fit: Fit, expected: &Value, bound: f64) {
    for (key, actual) in [("intercept", fit.intercept), ("slope", fit.slope), ("s", fit.s), ("rsq", fit.rsq)] {
        let expected = expected[key].as_f64().unwrap();
        assert!(relative(actual, expected) < bound, "{key}: {actual} vs {expected}");
    }
}

#[test]
fn fits_nists_norris_data_to_the_certified_values() {
    let reference = &references()["regression"]["norris"];
    let fit = one_line(&numbers(&reference["x"]), &numbers(&reference["y"]));
    // NIST asks for at least 6 matching digits; the script keeps 12.
    assert_fit(fit, &reference["certified"], 1e-12);
    assert!(relative(fit.r, reference["fit"]["r"].as_f64().unwrap()) < 1e-13);
}

#[test]
fn reproduces_the_feed_and_roughness_line_of_the_scatterplot_article() {
    let reference = &references()["regression"]["feed"];
    let fit = one_line(&numbers(&reference["x"]), &numbers(&reference["y"]));
    assert_fit(fit, &reference["fit"], 1e-12);
    assert!(relative(fit.r, reference["fit"]["r"].as_f64().unwrap()) < 1e-12);
}

#[test]
fn fits_each_group_and_leaves_out_rows_with_a_missing_value() {
    let x = [Some(1.0), Some(2.0), Some(3.0), Some(4.0), Some(1.0), Some(2.0), Some(3.0), None];
    let y = [2.0, 4.0, 6.0, 8.0, 1.0, 1.0, 1.0, 3.0].map(Some);
    let input = ScatterInput {
        plots: vec![ScatterPlotInput {
            y: "Y".into(),
            x: "X".into(),
            groups: vec![
                ScatterGroupInput { group: Some("A".into()), x: x[..4].to_vec(), y: y[..4].to_vec() },
                ScatterGroupInput { group: Some("B".into()), x: x[4..].to_vec(), y: y[4..].to_vec() },
            ],
        }],
        line: "linear".into(),
    };
    let result = scatterplot(&input);
    assert_eq!(result[0].missing, 1);
    let [a, b] = &result[0].groups[..] else { panic!("two groups") };
    assert_eq!((a.x.clone(), a.y.clone()), (vec![1.0, 2.0, 3.0, 4.0], vec![2.0, 4.0, 6.0, 8.0]));
    assert_eq!(a.fit, Fit { r: 1.0, intercept: 0.0, slope: 2.0, s: 0.0, rsq: 1.0 });
    assert_eq!((b.x.clone(), b.y.clone()), (vec![1.0, 2.0, 3.0], vec![1.0, 1.0, 1.0]));
    // A flat line: slope 0, but no correlation or R² for a Y that never changes.
    assert_eq!((b.fit.intercept, b.fit.slope, b.fit.s), (1.0, 0.0, 0.0));
    assert!(b.fit.r.is_nan() && b.fit.rsq.is_nan());
    let json = serde_json::to_string(&result).unwrap();
    assert!(json.contains(r#""fit":{"r":null,"Intercept":1.0,"Slope":0.0,"S":0.0,"R-sq":null}"#), "{json}");
    assert!(json.starts_with(r#"[{"N*":1,"groups":[{"x":[1.0,2.0,3.0,4.0]"#), "{json}");
}

#[test]
fn gives_the_correlations_of_the_molding_records() {
    let reference = &references()["correlation"]["molding"];
    // serde_json orders an object's keys alphabetically, so the order is written out here.
    let names = ["Melt temperature", "Hold pressure", "Cooling time", "Part weight"];
    let columns =
        names.iter().map(|name| NamedColumn { name: (*name).into(), values: some(&numbers(&reference["columns"][name])) }).collect();
    let result = matrix_plot(&MatrixInput { columns, groups: None, fit_lines: false });
    assert!(result.fits.is_none());
    for i in 0..4 {
        for j in 0..4 {
            assert_eq!(result.n[i][j], 10);
            let expected = reference["r"][i][j].as_f64().unwrap();
            assert!(relative(result.r[i][j], expected) < 1e-12, "r[{i}][{j}]: {} vs {expected}", result.r[i][j]);
        }
    }
}

#[test]
fn pairs_values_row_by_row_and_fits_each_group_in_each_panel() {
    let column = |name: &str, values: &[Option<f64>]| NamedColumn { name: name.into(), values: values.to_vec() };
    let input = MatrixInput {
        columns: vec![
            column("A", &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0].map(Some)),
            column("B", &[Some(2.0), Some(4.0), Some(6.0), None, Some(10.0), Some(13.0)]),
            column("C", &[Some(3.0), Some(1.0), Some(2.0), Some(5.0), Some(4.0), None]),
        ],
        groups: Some(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
        fit_lines: true,
    };
    let result = matrix_plot(&input);
    assert_eq!(result.n, vec![vec![6, 5, 5], vec![5, 5, 4], vec![5, 4, 5]]);
    assert_eq!(result.r[0][0], 1.0);
    let fits = result.fits.unwrap();
    // B on A in group 0: B = 2A exactly.
    assert_eq!(fits[1][0].as_ref().unwrap()[0], Fit { r: 1.0, intercept: 0.0, slope: 2.0, s: 0.0, rsq: 1.0 });
    assert_eq!(fits[1][0].as_ref().unwrap().len(), 2);
    assert!(fits[0][0].is_none());
}

#[test]
fn keeps_a_name_given_twice_once_with_its_last_values() {
    let column = |name: &str, values: &[f64]| NamedColumn { name: name.into(), values: some(values) };
    let input = MatrixInput {
        columns: vec![column("A", &[1.0, 2.0, 3.0]), column("B", &[3.0, 1.0, 2.0]), column("A", &[1.0, 2.0, 4.0])],
        groups: None,
        fit_lines: false,
    };
    let result = matrix_plot(&input);
    assert_eq!(result.n.len(), 2);
    let expected = matrix_plot(&MatrixInput { columns: vec![column("A", &[1.0, 2.0, 4.0]), column("B", &[3.0, 1.0, 2.0])], ..input });
    assert_eq!(result, expected);
}

#[test]
fn gives_no_correlation_on_the_diagonal_for_a_constant_or_single_value() {
    let input = MatrixInput {
        columns: vec![
            NamedColumn { name: "K".into(), values: some(&[2.0, 2.0, 2.0]) },
            NamedColumn { name: "One".into(), values: vec![Some(1.0), None, None] },
        ],
        groups: None,
        fit_lines: false,
    };
    let result = matrix_plot(&input);
    assert!(result.r[0][0].is_nan() && result.r[1][1].is_nan());
    assert_eq!(result.n, vec![vec![3, 1], vec![1, 1]]);
}

#[test]
fn keeps_bubbles_with_a_size_of_0_or_more() {
    let reference = &references()["correlation"]["presses"];
    let mut x = some(&numbers(&reference["columns"]["Age"]));
    let mut y = some(&numbers(&reference["columns"]["Downtime"]));
    let mut size = some(&numbers(&reference["columns"]["Output"]));
    x.extend([Some(9.0), None]);
    y.extend([Some(7.0), Some(3.0)]);
    size.extend([Some(-5.0), Some(10.0)]);
    let result = bubble_plot(&BubbleInput { x, y, size, groups: None });
    assert_eq!(result.rows, vec![0, 1, 2, 3, 4, 5, 6]);
    assert_eq!((result.missing, result.negative), (1, 1));
    assert!(relative(result.r, reference["r"].as_f64().unwrap()) < 1e-12);
    assert_eq!((result.x[6], result.y[6], result.size[6]), (21.0, 16.9, 140.0));
    assert_eq!((result.stats.size.minimum, result.stats.size.maximum), (60.0, 210.0));
}

#[test]
fn leaves_out_bubbles_with_no_group_and_describes_none() {
    let input = BubbleInput {
        x: vec![Some(1.0), Some(2.0), Some(3.0)],
        y: vec![Some(1.0), Some(2.0), Some(3.0)],
        size: vec![Some(1.0), Some(-1.0), Some(2.0)],
        groups: Some(vec![None, Some(0.0), None]),
    };
    let result = bubble_plot(&input);
    assert!(result.rows.is_empty());
    assert_eq!((result.missing, result.negative), (2, 1));
    let json = serde_json::to_string(&result).unwrap();
    assert!(json.contains(r#""x":{"Mean":null,"StDev":null,"Minimum":null,"Maximum":null}"#), "{json}");
}
