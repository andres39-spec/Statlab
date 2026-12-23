//! Stat › Control Charts against the reference values v1's Python passes
//! (src/analyses/references/control-charts.json, from scripts/references/controlCharts.py: Minitab's
//! documented formulas worked out point by point, and the NIST/SEMATECH e-Handbook examples), and
//! against the sequences built by hand for each test for special causes in
//! src/analyses/controlCharts.python.test.ts.

use serde_json::Value;
use statlab_engine::control_charts::{ChartData, ChartRow, ControlChartInput, Historical, control_charts};

fn references() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/control-charts.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("the reference file")).expect("JSON")
}

const ALL_TESTS: [(u32, u32); 8] = [(1, 3), (2, 9), (3, 6), (4, 14), (5, 2), (6, 4), (7, 15), (8, 8)];

fn options(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|items| items.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

/// Equal to within 1e-10 of the larger of 1 and the reference, or both missing (as the Python test).
fn close(got: &[f64], want: &Value, what: &str) {
    let want = options(want);
    assert_eq!(got.len(), want.len(), "{what}: length");
    for (i, (got, want)) in got.iter().zip(&want).enumerate() {
        match want {
            None => assert!(got.is_nan(), "{what} point {}: {got} should be missing", i + 1),
            Some(want) => assert!((got - want).abs() <= 1e-10 * want.abs().max(1.0), "{what} point {}: {got} != {want}", i + 1),
        }
    }
}

/// Where a stage column's value changes, read at each point's first row.
fn stage_starts(stage: Option<&Vec<Value>>, first_rows: &[usize]) -> Vec<usize> {
    let Some(stage) = stage else { return vec![0] };
    let mut starts = Vec::new();
    for (point, &row) in first_rows.iter().enumerate() {
        if point == 0 || stage[row] != stage[first_rows[point - 1]] {
            starts.push(point);
        }
    }
    starts
}

/// The chart's data, as the app prepares it from the reference case's worksheet.
fn data_of(case: &Value) -> ChartData {
    let data = &case["data"];
    let stage = data["stage"].as_array();
    let chart = case["chart"].as_str().unwrap();
    let mut out = ChartData { name: "X".into(), subgroups: None, values: None, counts: None, sizes: None, stages: vec![0] };
    if ["p", "np", "c", "u"].contains(&chart) {
        let counts = options(&data["counts"]);
        out.stages = stage_starts(stage, &(0..counts.len()).collect::<Vec<_>>());
        if chart != "c" {
            out.sizes = Some(match data["size"].as_f64() {
                Some(size) => vec![Some(size); counts.len()],
                None => options(&data["sizes"]),
            });
        }
        out.counts = Some(counts);
    } else if ["i-mr", "i", "mr"].contains(&chart) {
        let values = options(&data["values"]);
        out.stages = stage_starts(stage, &(0..values.len()).collect::<Vec<_>>());
        out.values = Some(values);
    } else {
        let (groups, first_rows): (Vec<Vec<Option<f64>>>, Vec<usize>) = if let Some(rows) = data["rows"].as_array() {
            (rows.iter().map(options).collect(), (0..rows.len()).collect())
        } else {
            let values = options(&data["values"]);
            let mut groups: Vec<Vec<Option<f64>>> = Vec::new();
            let mut first_rows = Vec::new();
            if let Some(size) = data["size"].as_u64() {
                for (k, chunk) in values.chunks(size as usize).enumerate() {
                    groups.push(chunk.to_vec());
                    first_rows.push(k * size as usize);
                }
            } else {
                let ids = data["ids"].as_array().unwrap();
                for (row, value) in values.iter().enumerate() {
                    if row == 0 || ids[row] != ids[row - 1] {
                        groups.push(Vec::new());
                        first_rows.push(row);
                    }
                    groups.last_mut().unwrap().push(*value);
                }
            }
            (groups, first_rows)
        };
        out.stages = stage_starts(stage, &first_rows);
        out.subgroups = Some(groups);
    }
    out
}

fn historical(settings: &Value) -> Historical {
    let or_none = |values: Vec<Option<f64>>| if values.is_empty() { vec![None] } else { values };
    Historical { mean: or_none(options(&settings["mean"])), sigma: or_none(options(&settings["sd"])) }
}

fn run(chart: &str, data: ChartData, tests: &[(u32, u32)], sigma: &str, historical: Historical) -> ChartRow {
    let input = ControlChartInput { chart: chart.into(), charts: vec![data], tests: tests.to_vec(), sigma: sigma.into(), historical };
    let mut result = control_charts(&input).expect("a result");
    assert_eq!(result.0.len(), 1);
    result.0.remove(0).1
}

#[test]
fn reproduces_every_reference_case() {
    let references = references();
    let cases = references["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 18);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let chart = case["chart"].as_str().unwrap();
        let settings = &case["settings"];
        let sigma = settings["sigma"].as_str().unwrap_or("rbar");
        // Subgroup cases hold all three panels: Xbar-R and Xbar-S charts, with the case's estimate of σ, show them.
        let kinds: Vec<&str> = if ["xbar-r", "xbar-s", "xbar", "r", "s"].contains(&chart) { vec!["xbar-r", "xbar-s"] } else { vec![chart] };
        for kind in kinds {
            let row = run(kind, data_of(case), &ALL_TESTS, sigma, historical(settings));
            let starts: Vec<usize> = row.stages.iter().map(|stage| stage.start).collect();
            let want_starts: Vec<usize> =
                case["stages"].as_array().unwrap().iter().map(|s| s["start"].as_u64().unwrap() as usize).collect();
            assert_eq!(starts, want_starts, "{name}: stages");
            let means: Vec<f64> = row.stages.iter().map(|stage| stage.mean).collect();
            let sigmas: Vec<f64> = row.stages.iter().map(|stage| stage.sigma).collect();
            close(
                &means,
                &Value::Array(case["stages"].as_array().unwrap().iter().map(|s| s["mean"].clone()).collect()),
                &format!("{name}: means"),
            );
            close(
                &sigmas,
                &Value::Array(case["stages"].as_array().unwrap().iter().map(|s| s["sigma"].clone()).collect()),
                &format!("{name}: sigmas"),
            );
            for (statistic, panel) in &row.panels.0 {
                let want = &case["panels"][statistic];
                assert!(want.is_object(), "{name}: no reference panel {statistic}");
                close(&panel.values, &want["values"], &format!("{name} {kind} {statistic} values"));
                close(&panel.center, &want["center"], &format!("{name} {kind} {statistic} center"));
                close(&panel.ucl, &want["ucl"], &format!("{name} {kind} {statistic} ucl"));
                close(&panel.lcl, &want["lcl"], &format!("{name} {kind} {statistic} lcl"));
            }
        }
    }
}

fn reference(name: &str) -> Value {
    references()["cases"].as_array().unwrap().iter().find(|case| case["name"] == name).unwrap().clone()
}

#[test]
fn finds_the_nist_wafer_with_31_defects_above_the_c_chart_limit_of_28_but_not_the_one_at_28() {
    let case = reference("nist-c");
    let row = run("c", data_of(&case), &[(1, 3)], "rbar", historical(&case["settings"]));
    assert_eq!(row.panels.0[0].1.tests.0, vec![("1".to_owned(), vec![23])]);
    assert_eq!((row.n, row.missing), (25, 0));
}

#[test]
fn finds_nist_wafers_15_and_23_above_the_p_chart_limit() {
    let case = reference("nist-p");
    let row = run("p", data_of(&case), &ALL_TESTS, "rbar", historical(&case["settings"]));
    let tests: Vec<(String, Vec<usize>)> =
        ["1", "2", "3", "4"].iter().map(|t| (t.to_string(), if *t == "1" { vec![14, 22] } else { vec![] })).collect();
    assert_eq!(row.panels.0[0].1.tests.0, tests);
}

/// Failing points (counting from 1) of each test, on an I chart with mean 0 and σ 1 so that each value is its own z.
fn failures(values: &[Option<f64>], tests: &[u32], stages: &[usize]) -> Vec<(u32, Vec<usize>)> {
    let chosen: Vec<(u32, u32)> = ALL_TESTS.iter().copied().filter(|(test, _)| tests.contains(test)).collect();
    let data =
        ChartData { name: "Z".into(), subgroups: None, values: Some(values.to_vec()), counts: None, sizes: None, stages: stages.to_vec() };
    let row = run("i", data, &chosen, "rbar", Historical { mean: vec![Some(0.0)], sigma: vec![Some(1.0)] });
    row.panels.0[0].1.tests.0.iter().map(|(test, points)| (test.parse().unwrap(), points.iter().map(|i| i + 1).collect())).collect()
}

fn some(values: &[f64]) -> Vec<Option<f64>> {
    values.iter().copied().map(Some).collect()
}

#[test]
fn test_1_a_point_more_than_3_sigma_away_strictly() {
    assert_eq!(failures(&some(&[0.0, 3.01, -3.0, 3.0, -3.5]), &[1], &[0]), vec![(1, vec![2, 5])]);
}

#[test]
fn test_2_nine_points_in_a_row_on_one_side_a_point_on_the_center_line_breaks_the_run() {
    let nine = [0.5, 0.2, 1.0, 0.1, 2.0, 0.3, 0.4, 0.1, 0.6];
    let mut values = vec![-1.0];
    values.extend(nine);
    values.extend([0.2, -0.1]);
    assert_eq!(failures(&some(&values), &[2], &[0]), vec![(2, vec![10, 11])]);
    assert_eq!(failures(&some(&[0.5, 0.2, 1.0, 0.1, 0.0, 0.3, 0.4, 0.1, 0.6, 0.6]), &[2], &[0]), vec![(2, vec![])]);
    let negative: Vec<f64> = nine.iter().map(|z| -z).collect();
    assert_eq!(failures(&some(&negative), &[2], &[0]), vec![(2, vec![9])]);
}

#[test]
fn test_3_six_points_each_rising_or_each_falling_from_the_one_before_equal_neighbours_break_it() {
    // Six rises in a row span seven points: the seventh fails, as common quality software flags it.
    assert_eq!(failures(&some(&[0.0, -1.0, -0.5, -0.2, 0.1, 0.4, 0.9, 0.3]), &[3], &[0]), vec![(3, vec![])]);
    assert_eq!(failures(&some(&[0.0, -1.0, -0.5, -0.2, 0.1, 0.4, 0.9, 1.2, 0.3]), &[3], &[0]), vec![(3, vec![8])]);
    assert_eq!(failures(&some(&[1.0, 0.8, 0.5, 0.2, 0.0, -0.4, -0.5, -0.6]), &[3], &[0]), vec![(3, vec![7, 8])]);
    assert_eq!(failures(&some(&[0.0, 0.1, 0.2, 0.2, 0.3, 0.4, 0.5, 0.6]), &[3], &[0]), vec![(3, vec![])]);
}

#[test]
fn test_4_fourteen_points_each_moving_the_other_way_fifteen_points_in_all() {
    let zigzag: Vec<f64> = (0..16).map(|i| if i % 2 == 1 { 0.5 } else { -0.5 }).collect();
    assert_eq!(failures(&some(&zigzag[..15]), &[4], &[0]), vec![(4, vec![15])]);
    assert_eq!(failures(&some(&zigzag), &[4], &[0]), vec![(4, vec![15, 16])]);
    assert_eq!(failures(&some(&zigzag[..14]), &[4], &[0]), vec![(4, vec![])]);
}

#[test]
fn test_5_two_out_of_three_points_more_than_2_sigma_away_on_one_side() {
    assert_eq!(failures(&some(&[2.5, 0.0, 2.1]), &[5], &[0]), vec![(5, vec![3])]);
    assert_eq!(failures(&some(&[2.5, 2.1, 0.0, 0.0]), &[5], &[0]), vec![(5, vec![2])]);
    assert_eq!(failures(&some(&[2.5, -2.5, 2.5]), &[5], &[0]), vec![(5, vec![3])]);
    assert_eq!(failures(&some(&[2.5, -2.5, 0.5, -2.2]), &[5], &[0]), vec![(5, vec![4])]);
    assert_eq!(failures(&some(&[2.5, -2.5, 0.5, 2.2]), &[5], &[0]), vec![(5, vec![])]);
}

#[test]
fn test_6_four_out_of_five_points_more_than_1_sigma_away_on_one_side() {
    assert_eq!(failures(&some(&[1.5, 1.2, 0.0, 1.1, 1.9]), &[6], &[0]), vec![(6, vec![5])]);
    assert_eq!(failures(&some(&[1.5, 1.2, 0.0, 1.1, -1.9, 1.3]), &[6], &[0]), vec![(6, vec![])]);
}

#[test]
fn test_7_fifteen_points_in_a_row_within_1_sigma() {
    let mut values = vec![1.5];
    values.extend((0..15).map(|i| f64::from(i % 3) * 0.3 - 0.3));
    values.push(0.2);
    assert_eq!(failures(&some(&values), &[7], &[0]), vec![(7, vec![16, 17])]);
}

#[test]
fn test_8_eight_points_in_a_row_more_than_1_sigma_away() {
    assert_eq!(failures(&some(&[1.5, -1.2, 1.1, -2.0, 1.3, 1.4, -1.6, 1.2, 0.0]), &[8], &[0]), vec![(8, vec![8])]);
}

#[test]
fn passes_over_missing_values_and_starts_again_at_each_stage() {
    let values = [Some(0.5), Some(0.2), Some(1.0), None, Some(0.1), Some(2.0), Some(0.3), Some(0.4), Some(0.1), Some(0.6)];
    assert_eq!(failures(&values, &[2], &[0]), vec![(2, vec![10])]);
    assert_eq!(failures(&some(&[0.5, 0.2, 1.0, 0.1, 2.0, 0.3, 0.4, 0.1, 0.6, 0.6]), &[2], &[0, 5]), vec![(2, vec![])]);
}

#[test]
fn runs_only_tests_1_to_4_on_the_moving_range_chart() {
    let values = some(&[0.0, 5.0, 0.0, 0.1, 0.2, 0.1, 0.0, 0.1, 0.2, 0.1, 0.0, 0.2, 0.1]);
    let data = ChartData { name: "X".into(), subgroups: None, values: Some(values), counts: None, sizes: None, stages: vec![0] };
    let row = run("i-mr", data, &[(1, 3), (2, 9), (5, 2), (7, 15)], "rbar", Historical { mean: vec![None], sigma: vec![None] });
    let tests = |k: usize| row.panels.0[k].1.tests.0.iter().map(|(test, _)| test.clone()).collect::<Vec<_>>();
    assert_eq!(tests(0), ["1", "2", "5", "7"]);
    assert_eq!(tests(1), ["1", "2"]);
}

#[test]
fn leaves_a_subgroup_of_one_value_without_a_range_and_an_empty_subgroup_without_a_point() {
    let groups =
        vec![vec![Some(1.0), Some(2.0)], vec![Some(3.0), None], vec![Some(5.0), Some(6.0)], vec![None, None], vec![Some(4.0), Some(8.0)]];
    let data = ChartData { name: "X".into(), subgroups: Some(groups), values: None, counts: None, sizes: None, stages: vec![0] };
    let row = run("xbar-r", data, &ALL_TESTS, "rbar", Historical { mean: vec![None], sigma: vec![None] });
    let nan = f64::NAN;
    let same =
        |got: &[f64], want: &[f64]| got.len() == want.len() && got.iter().zip(want).all(|(a, b)| a == b || (a.is_nan() && b.is_nan()));
    assert!(same(&row.panels.0[0].1.values, &[1.5, 3.0, 5.5, nan, 6.0]));
    assert!(same(&row.panels.0[1].1.values, &[1.0, nan, 1.0, nan, 4.0]));
    assert_eq!(row.sizes, Some(vec![2.0, 1.0, 2.0, 0.0, 2.0]));
    assert_eq!((row.n, row.missing), (7, 3));
}

#[test]
fn makes_one_chart_per_variable_and_a_repeated_name_keeps_its_first_place() {
    let column = |name: &str, values: &[f64]| ChartData {
        name: name.into(),
        subgroups: None,
        values: Some(some(values)),
        counts: None,
        sizes: None,
        stages: vec![0],
    };
    let input = ControlChartInput {
        chart: "i-mr".into(),
        charts: vec![
            column("A", &[1.0, 2.0, 3.0, 2.0, 1.0, 2.0]),
            column("B", &[10.0, 12.0, 11.0, 13.0, 12.0, 11.0]),
            column("A", &[4.0, 5.0]),
        ],
        tests: vec![(1, 3)],
        sigma: "rbar".into(),
        historical: Historical { mean: vec![None], sigma: vec![None] },
    };
    let result = control_charts(&input).unwrap();
    let names: Vec<&str> = result.0.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["A", "B"]);
    assert_eq!(result.0[0].1.stages[0].mean, 4.5);
    assert!((result.0[1].1.stages[0].mean - 11.5).abs() < 1e-12);
}

#[test]
fn refuses_what_v1s_python_raises_on() {
    // More stages than historical values: Python's IndexError.
    let data = ChartData {
        name: "X".into(),
        subgroups: None,
        values: Some(some(&[1.0, 2.0, 3.0, 4.0])),
        counts: None,
        sizes: None,
        stages: vec![0, 1, 2],
    };
    let input = ControlChartInput {
        chart: "i".into(),
        charts: vec![data],
        tests: vec![],
        sigma: "rbar".into(),
        historical: Historical { mean: vec![Some(1.0), Some(2.0)], sigma: vec![None] },
    };
    assert!(control_charts(&input).is_err());
    // A proportion above 1: math.sqrt of a negative number.
    let data = ChartData {
        name: "X".into(),
        subgroups: None,
        values: None,
        counts: Some(some(&[3.0, 5.0])),
        sizes: Some(some(&[2.0, 2.0])),
        stages: vec![0],
    };
    let input = ControlChartInput {
        chart: "p".into(),
        charts: vec![data],
        tests: vec![],
        sigma: "rbar".into(),
        historical: Historical { mean: vec![None], sigma: vec![None] },
    };
    assert!(control_charts(&input).is_err());
}

#[test]
fn refuses_stages_out_of_order_or_past_the_data_and_too_few_sizes_rather_than_crash() {
    for (command, input) in [
        (
            "stat.control-charts.individuals.i",
            r#"{"chart":"i","charts":[{"name":"X","values":[1,2,3,4],"stages":[2,1]}],"tests":[[1,3]],"sigma":"rbar","historical":{"mean":[]}}"#,
        ),
        (
            "stat.control-charts.individuals.i",
            r#"{"chart":"i","charts":[{"name":"X","values":[1,2,3,4],"stages":[0,9]}],"tests":[[1,3]],"sigma":"rbar","historical":{"mean":[]}}"#,
        ),
        (
            "stat.control-charts.subgroups.xbar-r",
            r#"{"chart":"xbar-r","charts":[{"name":"X","subgroups":[[1,2],[3,4]],"stages":[0,3]}],"tests":[[1,3]],"sigma":"rbar","historical":{"mean":[]}}"#,
        ),
        (
            "stat.control-charts.attributes.p",
            r#"{"chart":"p","charts":[{"name":"X","counts":[1,2,3],"sizes":[5,5],"stages":[0]}],"tests":[[1,3]],"sigma":"rbar","historical":{"mean":[]}}"#,
        ),
    ] {
        let error = statlab_engine::run(command, input).expect_err(input);
        assert!(error.to_string().contains("The input is not what this command takes"), "{error}");
    }
}

#[test]
fn refuses_negative_counts_counts_above_the_sample_size_and_values_squares_cannot_hold() {
    let p = |counts: &str| {
        format!(
            r#"{{"chart":"p","charts":[{{"name":"X","counts":{counts},"sizes":[10,20,30],"stages":[0]}}],"tests":[[1,3]],"sigma":"rbar","historical":{{"mean":[null],"sigma":[null]}}}}"#
        )
    };
    let above = statlab_engine::run("stat.control-charts.attributes.p", &p("[11,2,3]")).expect_err("above");
    assert!(above.to_string().contains("can't be larger than its subgroup size"), "{above}");
    let negative = statlab_engine::run("stat.control-charts.attributes.p", &p("[1,-2,3]")).expect_err("negative");
    assert!(negative.to_string().contains("below 0"), "{negative}");
    let fine = statlab_engine::run("stat.control-charts.attributes.p", &p("[5,6,7]"));
    assert!(fine.is_ok(), "{fine:?}");
    let i_mr = |values: &str| {
        format!(
            r#"{{"chart":"i-mr","charts":[{{"name":"X","values":{values},"stages":[0]}}],"tests":[[1,3]],"sigma":"rbar","historical":{{"mean":[null],"sigma":[null]}}}}"#
        )
    };
    for values in ["[1e300, 2e300, 1.5e300]", "[1e-300, 2e-300, 1.5e-300]", "[1, 1, 1e151]"] {
        let error = statlab_engine::run("stat.control-charts.individuals.i-mr", &i_mr(values)).expect_err(values);
        assert!(error.to_string().contains("1e150") || error.to_string().contains("1e-150"), "{error}");
    }
    assert!(statlab_engine::run("stat.control-charts.individuals.i-mr", &i_mr("[1e149, 2e149, 1.5e149]")).is_ok());
}
