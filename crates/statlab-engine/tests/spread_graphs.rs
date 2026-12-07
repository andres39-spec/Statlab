//! Graph › Dotplot and Graph › Interval plot against NIST StRD's certified one-way ANOVA results,
//! Montgomery's etch-rate interval and the reference values of scripts/references/graphStatistics.py
//! (mpmath), as src/analyses/spreadGraphs.python.test.ts holds v1's Python to them.

use serde_json::Value;
use statlab_engine::graphs::GroupedBox;
use statlab_engine::spread_graphs::{Bars, DotplotInput, IntervalInput, IntervalOutput, dotplot, interval_plot};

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

fn row(variable: &str, group: Option<&str>, values: &[f64]) -> GroupedBox {
    GroupedBox { variable: variable.into(), group: group.map(Into::into), values: values.iter().map(|v| Some(*v)).collect() }
}

/// One variable's groups, as { label: values }, in the order given.
fn grouped(groups: &[(String, Vec<f64>)]) -> Vec<GroupedBox> {
    groups.iter().map(|(label, values)| row("Y", Some(label), values)).collect()
}

fn intervals(rows: Vec<GroupedBox>, bars: Bars, level: f64, pooled: bool) -> IntervalOutput {
    interval_plot(&IntervalInput { rows, bars, level, pooled, show_data: false })
}

fn reference_groups(groups: &Value) -> Vec<(String, Vec<f64>)> {
    let mut groups: Vec<(String, Vec<f64>)> =
        groups.as_object().unwrap().iter().map(|(label, values)| (label.clone(), numbers(values))).collect();
    // The worksheet orders groups as the app does: numbers ascending, text alphabetically.
    groups.sort_by(|a, b| match (a.0.parse::<f64>(), b.0.parse::<f64>()) {
        (Ok(x), Ok(y)) => x.total_cmp(&y),
        _ => a.0.cmp(&b.0),
    });
    groups
}

#[test]
fn pools_to_nist_certified_residual_standard_deviation() {
    let references = references();
    for name in ["SiRstv", "AtmWtAg"] {
        let path = format!("{}/../../src/analyses/references/nist/anova/{name}.dat", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let certified: f64 = lines
            .iter()
            .find(|line| line.trim_start().starts_with("Standard Deviation"))
            .unwrap()
            .split_whitespace()
            .last()
            .unwrap()
            .parse()
            .unwrap();
        let start = lines.iter().position(|line| line.starts_with("Data:  Instrument")).unwrap();
        let mut groups: Vec<(String, Vec<f64>)> = Vec::new();
        for line in &lines[start + 1..] {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if let [label, value] = parts[..] {
                match groups.iter_mut().find(|(name, _)| name == label) {
                    Some(group) => group.1.push(value.parse().unwrap()),
                    None => groups.push((label.to_owned(), vec![value.parse().unwrap()])),
                }
            }
        }
        let result = intervals(grouped(&groups), Bars::Ci, 95.0, true);
        let pooled = &result.pooled.as_ref().unwrap().0[0].1;
        // At least 9 matching digits on the average-difficulty set, 12 on the lower one.
        assert!(relative(pooled.stdev, certified) < if name == "AtmWtAg" { 1e-9 } else { 1e-12 }, "{name}");
        let reference = &references["interval"][name]["pooled"];
        assert_eq!(pooled.df, reference["df"].as_i64().unwrap(), "{name}");
        for ((label, _), row) in groups.iter().zip(&result.rows) {
            let expected = &reference["groups"][label];
            assert!(relative(row.lower, expected["lower"].as_f64().unwrap()) < 1e-12, "{name} {label}");
            assert!(relative(row.upper, expected["upper"].as_f64().unwrap()) < 1e-12, "{name} {label}");
            assert_eq!(row.df, Some(pooled.df));
        }
    }
}

#[test]
fn reproduces_montgomery_etch_rate_interval() {
    let groups = reference_groups(&references()["interval"]["etch"]["groups"]);
    let result = intervals(grouped(&groups), Bars::Ci, 95.0, true);
    let at_220 = &result.rows[groups.iter().position(|(label, _)| label == "220").unwrap()];
    // 689.68 to 724.32, with a pooled variance of 333.70 on 16 degrees of freedom.
    assert_eq!(((at_220.lower * 100.0).round(), (at_220.upper * 100.0).round()), (68968.0, 72432.0));
    let pooled = &result.pooled.unwrap().0[0].1;
    assert_eq!(((pooled.stdev * pooled.stdev * 100.0).round(), pooled.df), (33370.0, 16));
}

#[test]
fn gives_each_furnace_its_own_t_interval_and_standard_error_bars() {
    let references = references();
    let groups = reference_groups(&references["interval"]["hardness"]["groups"]);
    let ci = intervals(grouped(&groups), Bars::Ci, 95.0, false);
    let se = intervals(grouped(&groups), Bars::Se, 95.0, false);
    let ci90 = intervals(grouped(&groups), Bars::Ci, 90.0, false);
    assert!(ci.pooled.is_none());
    for (i, (label, _)) in groups.iter().enumerate() {
        let expected = &references["interval"]["hardness"]["individual"][label];
        let row = &ci.rows[i];
        assert_eq!((row.n, row.df), (6, Some(5)));
        for (found, key) in [(row.mean, "mean"), (row.stdev, "stdev"), (row.se_mean, "se"), (row.lower, "lower"), (row.upper, "upper")] {
            assert!(relative(found, expected[key].as_f64().unwrap()) < 1e-12, "{label} {key}");
        }
        assert!(relative(se.rows[i].lower, expected["seLower"].as_f64().unwrap()) < 1e-12, "{label}");
        assert!(relative(se.rows[i].upper, expected["seUpper"].as_f64().unwrap()) < 1e-12, "{label}");
        let expected90 = &references["interval"]["hardness90"]["individual"][label];
        assert!(relative(ci90.rows[i].lower, expected90["lower"].as_f64().unwrap()) < 1e-12, "{label}");
    }
}

#[test]
fn pools_by_variable_and_keeps_a_single_value_interval_with_a_pooled_sigma() {
    let rows = || {
        vec![
            row("A", Some("x"), &[5.0, 7.0, 9.0]),
            GroupedBox { variable: "A".into(), group: Some("y".into()), values: vec![Some(6.0), None] },
            row("B", Some("x"), &[1.0, 2.0, 3.0]),
            GroupedBox { variable: "B".into(), group: Some("y".into()), values: vec![Some(3.0), None] },
        ]
    };
    let own = interval_plot(&IntervalInput { rows: rows(), bars: Bars::Ci, level: 95.0, pooled: false, show_data: true });
    assert_eq!(own.rows.iter().map(|row| (row.n, row.missing)).collect::<Vec<_>>(), [(3, 0), (1, 1), (3, 0), (1, 1)]);
    assert!(own.rows[1].lower.is_nan() && own.rows[1].df.is_none());
    assert_eq!(own.rows[0].values, Some(vec![5.0, 7.0, 9.0]));
    let pooled = intervals(rows(), Bars::Ci, 95.0, true);
    // A: groups x (5, 7, 9; s² = 4) and y (6 alone): s_p = 2 on 2 degrees of freedom.
    let pool: Vec<(&str, f64, i64)> = pooled.pooled.as_ref().unwrap().0.iter().map(|(name, p)| (name.as_str(), p.stdev, p.df)).collect();
    assert_eq!(pool, [("A", 2.0, 2), ("B", 1.0, 2)]);
    // t(0.975, 2) = (2p − 1)/√(2p(1 − p)) with p = 0.975, exactly for 2 degrees of freedom.
    let t = 0.95 / (2.0f64 * 0.975 * 0.025).sqrt();
    assert!(relative(pooled.rows[1].lower, 6.0 - t * 2.0) < 1e-12);
    assert_eq!(pooled.rows[1].values, None);
}

#[test]
fn stacks_the_cycle_times_one_column_per_second() {
    let reference = &references()["dotplot"]["cycle"];
    let result = dotplot(&DotplotInput { rows: vec![row("Cycle time", None, &numbers(&reference["values"]))], decimals: 0 }).unwrap();
    assert_eq!(result.width, 1.0);
    let row = &result.rows[0];
    assert_eq!(row.centers, numbers(&reference["centers"]));
    assert_eq!(row.counts.iter().map(|c| *c as f64).collect::<Vec<_>>(), numbers(&reference["counts"]));
    assert!(relative(row.mean, reference["mean"].as_f64().unwrap()) < 1e-13);
    assert!(relative(row.stdev, reference["stdev"].as_f64().unwrap()) < 1e-13);
    assert_eq!((row.minimum, row.median, row.maximum), (43.0, 45.0, 58.0));
}

#[test]
fn widens_the_intervals_when_the_range_spans_more_than_sixty_steps() {
    let reference = &references()["dotplot"]["wide"];
    let result = dotplot(&DotplotInput { rows: vec![row("Gap", None, &numbers(&reference["values"]))], decimals: 2 }).unwrap();
    assert_eq!(result.width, reference["width"].as_f64().unwrap());
    assert_eq!(result.rows[0].centers, numbers(&reference["centers"]));
    assert_eq!(result.rows[0].counts.iter().map(|c| *c as f64).collect::<Vec<_>>(), numbers(&reference["counts"]));
}

#[test]
fn shares_one_width_among_rows_and_counts_missing_values() {
    let rows = vec![
        row("X", Some("1"), &[1.5, 2.0]),
        GroupedBox { variable: "X".into(), group: Some("2".into()), values: vec![Some(2.0), Some(3.5), None] },
    ];
    let result = dotplot(&DotplotInput { rows, decimals: 1 }).unwrap();
    assert_eq!(result.width, 0.1);
    let found: Vec<_> = result.rows.iter().map(|row| (row.n, row.missing, row.centers.clone(), row.counts.clone())).collect();
    assert_eq!(found, [(2, 0, vec![1.5, 2.0], vec![1, 1]), (2, 1, vec![2.0, 3.5], vec![1, 1])]);
}
