//! The run chart, the chunky-data check and the cause-and-effect diagram against the reference
//! values and hand-built cases v1's Python passes (src/analyses/references/quality-tools.json, from
//! scripts/references/qualityTools.py: Minitab's runs formulas, Wheeler's rheostat knobs and his
//! Figure 9; and src/analyses/qualityTools.python.test.ts).

use serde_json::Value;
use statlab_core::constants::range_constants;
use statlab_engine::quality_tools::{
    Branch, CauseEffectInput, ChunkyInput, ChunkyRow, RunChartInput, RunChartRow, Series, cause_effect, chunky_check, increment_of,
    possible_values, run_chart,
};

fn references() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/quality-tools.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("the reference file")).expect("JSON")
}

fn options(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|items| items.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

/// Equal to within 1e-10 of the larger of 1 and the reference, as v1's Python tests held v1 (the
/// reference p-values come from mpmath), or both missing (NaN or None).
fn near(got: Option<f64>, want: &Value, what: &str) {
    let got = got.filter(|v| !v.is_nan());
    match (got, want.as_f64()) {
        (None, None) => {}
        (Some(got), Some(want)) => assert!((got - want).abs() <= 1e-10 * want.abs().max(1.0), "{what}: {got} != {want}"),
        _ => panic!("{what}: {got:?} != {want}"),
    }
}

/// The subgroups the app makes from a reference case's data: single values, fixed-size runs,
/// runs of equal IDs or rows; and whether an ID column marks them.
fn subgroups(data: &Value) -> (Vec<Vec<Option<f64>>>, bool) {
    if let Some(rows) = data["rows"].as_array() {
        return (rows.iter().map(options).collect(), false);
    }
    let values = options(&data["values"]);
    if let Some(ids) = data["ids"].as_array() {
        let mut groups: Vec<Vec<Option<f64>>> = Vec::new();
        for (row, value) in values.iter().enumerate() {
            if row == 0 || ids[row] != ids[row - 1] {
                groups.push(Vec::new());
            }
            groups.last_mut().unwrap().push(*value);
        }
        return (groups, true);
    }
    let size = data["size"].as_u64().unwrap_or(1) as usize;
    (values.chunks(size).map(<[Option<f64>]>::to_vec).collect(), false)
}

/// A run chart's series: its subgroups, or its values when every subgroup holds one.
fn run_series(name: &str, groups: Vec<Vec<Option<f64>>>) -> Series {
    if groups.iter().any(|group| group.len() > 1) {
        Series { name: name.into(), values: None, subgroups: Some(groups) }
    } else {
        Series { name: name.into(), values: Some(groups.iter().map(|group| group.first().copied().flatten()).collect()), subgroups: None }
    }
}

fn one_run_chart(series: Series, plot: &str) -> RunChartRow {
    let mut result = run_chart(&RunChartInput { charts: vec![series], plot: plot.into() }).expect("a chart");
    result.0.remove(0).1
}

#[test]
fn run_chart_reproduces_every_reference_case() {
    let references = references();
    let cases = references["runChart"].as_array().unwrap();
    assert!(cases.len() >= 12);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let (groups, _) = subgroups(&case["data"]);
        let row = one_run_chart(run_series("X", groups), case["settings"]["plot"].as_str().unwrap());
        let want = &case["expected"];
        assert_eq!((row.n, row.missing), (want["N"].as_u64().unwrap() as usize, want["missing"].as_u64().unwrap() as usize), "{name}");
        let points = options(&want["points"]);
        assert_eq!(row.points.len(), points.len(), "{name}: points");
        for (got, want) in row.points.iter().zip(&want["points"].as_array().unwrap().clone()) {
            near(Some(*got), want, &format!("{name}: point"));
        }
        near(row.median, &want["median"], &format!("{name}: median"));
        match (&row.about, want["about"].is_null()) {
            (None, true) => {}
            (Some(about), false) => {
                let w = &want["about"];
                let counts = [about.runs, about.above, about.below, about.longest, about.first, about.last];
                let wanted = ["runs", "above", "below", "longest", "longestFrom", "longestTo"].map(|key| w[key].as_u64().unwrap() as usize);
                assert_eq!(counts, wanted, "{name}: runs about the median");
                near(Some(about.expected), &w["expected"], &format!("{name}: E(R)"));
                near(about.z, &w["z"], &format!("{name}: Z about"));
                near(about.clustering, &w["clustering"], &format!("{name}: clustering"));
                near(about.mixtures, &w["mixtures"], &format!("{name}: mixtures"));
            }
            _ => panic!("{name}: runs about the median"),
        }
        match (&row.updown, want["updown"].is_null()) {
            (None, true) => {}
            (Some(updown), false) if want["updown"]["z"].is_null() => {
                // Every point repeats the one before: no step to test.
                assert_eq!(updown.runs, 0, "{name}: runs up or down");
                assert!(updown.z.is_none() && updown.trends.is_none() && updown.oscillation.is_none(), "{name}");
            }
            (Some(updown), false) => {
                let w = &want["updown"];
                let counts = [updown.runs, updown.longest, updown.first, updown.last];
                let wanted = ["runs", "longest", "longestFrom", "longestTo"].map(|key| w[key].as_u64().unwrap() as usize);
                assert_eq!(counts, wanted, "{name}: runs up or down");
                near(Some(updown.expected), &w["expected"], &format!("{name}: E(V)"));
                near(updown.z, &w["z"], &format!("{name}: Z up or down"));
                near(updown.trends, &w["trends"], &format!("{name}: trends"));
                near(updown.oscillation, &w["oscillation"], &format!("{name}: oscillation"));
            }
            _ => panic!("{name}: runs up or down"),
        }
    }
}

fn some(values: &[f64]) -> Vec<Option<f64>> {
    values.iter().copied().map(Some).collect()
}

#[test]
fn run_chart_counts_the_points_on_the_median_and_the_flat_steps() {
    let row = one_run_chart(
        Series { name: "X".into(), values: Some(some(&[5.0, 3.0, 5.0, 7.0, 5.0, 5.0, 2.0, 8.0, 5.0, 6.0, 4.0])), subgroups: None },
        "mean",
    );
    assert_eq!(row.about.unwrap().on_median, 5);
    assert_eq!(row.updown.unwrap().flat, 1);
}

#[test]
fn run_chart_leaves_steps_to_an_equal_value_out_of_the_runs_up_and_down() {
    // Coarse readings of a steady process: the repeats are neither rises nor falls, so they give no
    // false trend. Without them the points are 5 6 5 4 5 6 5: 4 runs where about 4.33 are expected.
    let coarse = [5.0, 5.0, 5.0, 6.0, 5.0, 5.0, 5.0, 5.0, 4.0, 5.0, 5.0, 5.0, 5.0, 5.0, 6.0, 5.0, 5.0, 5.0, 5.0, 5.0];
    let updown = one_run_chart(Series { name: "X".into(), values: Some(some(&coarse)), subgroups: None }, "mean").updown.unwrap();
    assert_eq!((updown.runs, updown.flat), (4, 13));
    assert!((updown.expected - 13.0 / 3.0).abs() < 1e-15);
    assert!(updown.trends.unwrap() > 0.05, "{:?}", updown.trends);
    // A constant series has no step to test.
    let flat = one_run_chart(Series { name: "X".into(), values: Some(some(&[3.0; 20])), subgroups: None }, "mean").updown.unwrap();
    assert_eq!((flat.runs, flat.flat), (0, 19));
    assert!(flat.z.is_none() && flat.trends.is_none() && flat.oscillation.is_none());
}

#[test]
fn run_chart_plots_each_subgroups_median_and_makes_one_chart_per_column() {
    let groups = |values: &[Option<f64>]| Some(values.chunks(2).map(<[Option<f64>]>::to_vec).collect());
    let input = RunChartInput {
        charts: vec![
            Series { name: "A".into(), values: None, subgroups: groups(&[Some(1.0), Some(2.0), None, Some(4.0), Some(5.0), Some(6.0)]) },
            Series { name: "B".into(), values: None, subgroups: groups(&some(&[6.0, 5.0, 4.0, 3.0, 2.0, 1.0])) },
        ],
        plot: "median".into(),
    };
    let result = run_chart(&input).unwrap();
    assert_eq!(result.0.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["A", "B"]);
    assert_eq!(result.0[0].1.points, [1.5, 4.0, 5.5]);
    assert_eq!(result.0[1].1.points, [5.5, 3.5, 1.5]);
}

fn one_check(groups: Vec<Vec<Option<f64>>>, ids: bool, increment: Option<f64>) -> ChunkyRow {
    let series = if !ids && groups.iter().all(|group| group.len() <= 1) {
        Series { name: "X".into(), values: Some(groups.iter().map(|group| group.first().copied().flatten()).collect()), subgroups: None }
    } else {
        Series { name: "X".into(), values: None, subgroups: Some(groups) }
    };
    let mut result = chunky_check(&ChunkyInput { charts: vec![series], increment }).expect("a check");
    result.0.remove(0).1
}

#[test]
fn chunky_check_reproduces_every_reference_case() {
    let references = references();
    for case in references["chunky"]["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (groups, ids) = subgroups(&case["data"]);
        let row = one_check(groups, ids, case["settings"]["increment"].as_f64());
        let want = &case["expected"];
        near(row.increment, &want["increment"], &format!("{name}: increment"));
        assert_eq!(row.distinct, want["distinct"].as_u64().unwrap() as usize, "{name}: distinct");
        near(row.sigma, &want["sigma"], &format!("{name}: sigma"));
        let sizes = want["sizes"].as_array().unwrap();
        assert_eq!(row.limits.len(), sizes.len(), "{name}: sizes");
        for (limits, w) in row.limits.iter().zip(sizes) {
            assert_eq!(limits.n as u64, w["n"].as_u64().unwrap(), "{name}");
            assert_eq!(
                (limits.ranges as u64, limits.zeros as u64),
                (w["ranges"].as_u64().unwrap(), w["zeros"].as_u64().unwrap()),
                "{name}"
            );
            assert_eq!(limits.values, w["values"].as_f64().unwrap(), "{name}: possible values");
            assert_eq!(limits.verdict, w["verdict"].as_str().unwrap(), "{name}: verdict");
            near(Some(limits.center), &w["center"], &format!("{name}: center"));
            near(Some(limits.ucl), &w["ucl"], &format!("{name}: UCL"));
            near(limits.lcl, &w["lcl"], &format!("{name}: LCL"));
        }
    }
}

#[test]
fn chunky_check_draws_the_moving_ranges_none_for_the_first_value_or_across_a_missing_one() {
    let values = [Some(12.0), Some(12.01), None, Some(12.0), Some(12.02), Some(12.0)];
    let row = one_check(values.iter().map(|v| vec![*v]).collect(), false, None);
    assert_eq!((row.n, row.missing), (5, 1));
    let ranges: Vec<Option<f64>> = row.ranges.iter().map(|v| (!v.is_nan()).then_some(*v)).collect();
    assert_eq!(ranges.iter().map(Option::is_some).collect::<Vec<_>>(), [false, true, false, false, true, true]);
    assert!((ranges[1].unwrap() - 0.01).abs() < 1e-12 && (ranges[4].unwrap() - 0.02).abs() < 1e-12);
    let bar = (0.01 + 0.02 + 0.02) / 3.0;
    assert!((row.center[1] - bar).abs() < 1e-12 && row.center[0].is_nan() && row.center[2].is_nan());
    assert!(row.lcl.iter().all(|v| v.is_nan()));
}

#[test]
fn reproduces_wheelers_figure_9_the_possible_values_when_sigma_equals_the_increment() {
    let references = references();
    for want in references["chunky"]["figure9"].as_array().unwrap() {
        let n = want["n"].as_u64().unwrap() as u32;
        let (d2, d3) = range_constants(n);
        let (ucl, lcl) = (d2 + 3.0 * d3, d2 - 3.0 * d3);
        let lcl = (lcl > 0.0).then_some(lcl);
        assert_eq!(possible_values(Some(1.0), lcl, ucl).unwrap(), want["values"].as_f64().unwrap(), "n = {n}");
        near(Some(ucl), &want["ucl"], "UCL");
        near(lcl, &want["lcl"], "LCL");
    }
}

#[test]
fn finds_the_increment_from_the_values_as_written_to_12_digits() {
    assert_eq!(increment_of(&[0.1 + 0.2, 0.6, 1.25]), Some(0.05));
    assert_eq!(increment_of(&[3.0, 3.0]), None);
    assert_eq!(increment_of(&[]), None);
    assert_eq!(increment_of(&[-0.0, 0.0]), None);
    assert_eq!(increment_of(&[12.0, 12.01, 12.02]), Some(0.01));
    // Values far apart need whole numbers past 2^128: 1e30 and 1e-12 differ by 10^42 − 1 steps of
    // 1e-12, which is their gcd, and 1e30 − 1e-12 rounds to 1e30 (as CPython gives).
    assert_eq!(increment_of(&[1e30, 1e-12]), Some(1e30));
    assert_eq!(increment_of(&[1e300, 2e300]), Some(1e300));
    assert_eq!(increment_of(&[5e-324, 1e-323]), Some(5e-324));
    // 1/3 to 12 digits, 0.333333333333, against 0: a step of 1e-12 times 333333333333.
    assert_eq!(increment_of(&[1.0 / 3.0, 0.0]), Some(0.333333333333));
}

#[test]
fn cause_effect_lists_each_branchs_causes_without_blanks_or_repeats() {
    let cells = |items: &[Option<&str>]| items.iter().map(|item| item.map(str::to_owned)).collect::<Vec<_>>();
    let branches = vec![
        Branch {
            label: "Personnel".into(),
            cells: cells(&[Some("Training"), Some(""), Some("New hire"), Some("Training"), None, Some("  Fatigue ")]),
        },
        Branch { label: "Machines".into(), cells: cells(&[None, None]) },
        Branch { label: "Temp".into(), cells: cells(&[Some("20"), Some("25"), Some("20")]) },
        Branch { label: "Methods".into(), cells: vec![] },
    ];
    let result = cause_effect(&CauseEffectInput { effect: "Shaft too large".into(), branches: branches.clone(), drop_empty: false });
    assert_eq!(result.effect, "Shaft too large");
    let listed: Vec<(&str, Vec<&str>)> =
        result.branches.iter().map(|b| (b.label.as_str(), b.causes.iter().map(String::as_str).collect())).collect();
    assert_eq!(
        listed,
        [("Personnel", vec!["Training", "New hire", "Fatigue"]), ("Machines", vec![]), ("Temp", vec!["20", "25"]), ("Methods", vec![])]
    );
    let dropped = cause_effect(&CauseEffectInput { effect: String::new(), branches, drop_empty: true });
    assert_eq!(dropped.branches.iter().map(|b| b.label.as_str()).collect::<Vec<_>>(), ["Personnel", "Temp"]);
}

#[test]
fn cause_effect_strips_what_python_strips_and_keeps_at_most_200_causes() {
    let many: Vec<Option<String>> = (0..250).map(|i| Some(format!("Cause {i}"))).chain([Some("\u{1c}\u{a0} x\u{3000}".into())]).collect();
    let result = cause_effect(&CauseEffectInput {
        effect: String::new(),
        branches: vec![Branch { label: "L".into(), cells: many }],
        drop_empty: false,
    });
    assert_eq!(result.branches[0].causes.len(), 200);
    let single = cause_effect(&CauseEffectInput {
        effect: String::new(),
        branches: vec![Branch { label: "L".into(), cells: vec![Some("\u{1c}\u{a0} x\u{3000}".into()), Some("\u{1f}".into())] }],
        drop_empty: false,
    });
    assert_eq!(single.branches[0].causes, ["x"]);
}

#[test]
fn an_increment_past_the_largest_double_is_infinite_as_python_makes_it() {
    // float(Decimal(2e308)) is inf; Python then raises when it counts the possible values.
    assert_eq!(increment_of(&[-1e308, 1e308]), Some(f64::INFINITY));
}
