//! Descriptive statistics, the normality test and the graphical summary, as v1's
//! `src/analyses/descriptive.test.ts`, `normality.test.ts` and `graphicalSummary.test.ts` checked
//! them: their Show-code Python, reading the engine's output, the project-file check and the views.

mod common;

use common::{build, checks, code, comma, en, es, point, read, sheet, with};
use serde_json::{Value, json};
use statlab_data::worksheet::Value as Cell;
use statlab_report::scripts::descriptive::{data_decimals, variable_name};
use statlab_report::views::descriptive::{STATISTICS, format_statistic};
use statlab_report::views::normality::format_p;
use statlab_report::views::results::PValue;

fn descriptive_sheet() -> Value {
    json!({ "columns": [
        { "name": "Diameter", "type": "numeric", "values": [10.2, 9.85, null, 10, null] },
        { "name": "", "type": "numeric", "values": [1, 2] },
        { "name": "C2", "type": "numeric", "values": [3] },
        { "name": "Say \"hi\" \\ there", "type": "numeric", "values": [1e-7, 2.5e21] },
    ] })
}

#[test]
fn descriptive_python_holds_each_column_in_full_with_nan_for_missing_values_at_the_end_too() {
    let run = build("stat.basic.descriptive", &sheet(descriptive_sheet()), json!({ "columns": [0] }));
    assert_eq!(run["script"]["packages"], json!(["numpy"]));
    assert!(code(&run).contains("    \"Diameter\": [\n        10.2, 9.85, nan, 10, nan,\n    ],"), "{}", code(&run));
    assert!(code(&run).contains("method=\"weibull\""));
    assert_eq!(run["meta"], json!([{ "name": "Diameter", "decimals": 2 }]));
}

#[test]
fn descriptive_names_unnamed_columns_c1_c2_unless_a_column_already_has_that_name() {
    let worksheet = sheet(descriptive_sheet());
    assert_eq!(variable_name(&worksheet, 1), "C2_2");
    assert_eq!(variable_name(&sheet(json!({ "columns": [{ "name": "", "type": "numeric", "values": [1] }] })), 0), "C1");
    let run = build("stat.basic.descriptive", &worksheet, json!({ "columns": [1, 2] }));
    let names: Vec<&str> = run["meta"].as_array().unwrap().iter().map(|v| v["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["C2_2", "C2"]);
}

#[test]
fn descriptive_writes_names_as_python_strings_and_numbers_as_python_reads_them_back_exactly() {
    let run = build("stat.basic.descriptive", &sheet(descriptive_sheet()), json!({ "columns": [3] }));
    assert!(code(&run).contains("    \"Say \\\"hi\\\" \\\\ there\": [\n        1e-7, 2.5e+21,\n    ],"), "{}", code(&run));
}

#[test]
fn descriptive_breaks_long_columns_into_lines_of_ten_values() {
    let long = sheet(json!({ "columns": [{ "name": "X", "type": "numeric", "values": (0..25).collect::<Vec<_>>() }] }));
    let run = build("stat.basic.descriptive", &long, json!({ "columns": [0] }));
    let lines: Vec<&str> =
        code(&run).lines().filter(|line| line.starts_with("        ") && line.as_bytes().get(8).is_some_and(u8::is_ascii_digit)).collect();
    assert_eq!(
        lines,
        ["        0, 1, 2, 3, 4, 5, 6, 7, 8, 9,", "        10, 11, 12, 13, 14, 15, 16, 17, 18, 19,", "        20, 21, 22, 23, 24,"]
    );
}

fn descriptive_stats() -> Value {
    json!({ "N": 3, "N*": 1, "Mean": 10, "SE Mean": 0.1, "StDev": 0.2, "Minimum": 9.8, "Q1": 9.8, "Median": 10, "Q3": 10.2, "Maximum": 10.2 })
}

#[test]
fn descriptive_results_keep_the_statistics_in_order_for_each_variable() {
    let variables = json!([{ "name": "Diameter", "decimals": 2 }]);
    let stats = descriptive_stats();
    assert_eq!(
        read("stat.basic.descriptive", &variables, &json!({ "Diameter": stats })),
        Some(json!({ "kind": "descriptive", "rows": [{ "name": "Diameter", "decimals": 2, "stats": stats }] }))
    );
    let without = read("stat.basic.descriptive", &variables, &json!({ "Diameter": with(&stats, json!({ "StDev": null })) })).unwrap();
    assert_eq!(without["rows"][0]["stats"]["StDev"], Value::Null);
}

#[test]
fn descriptive_results_refuse_anything_else() {
    let variables = json!([{ "name": "Diameter", "decimals": 2 }]);
    let stats = descriptive_stats();
    let mut missing = stats.clone();
    missing.as_object_mut().unwrap().remove("Q3");
    for output in [Value::Null, json!({}), json!({ "Diameter": with(&stats, json!({ "Mean": "ten" })) }), json!({ "Diameter": missing })] {
        assert_eq!(read("stat.basic.descriptive", &variables, &output), None, "{output}");
    }
}

#[test]
fn a_columns_decimals_are_the_most_any_value_writes_at_six_significant_digits() {
    use statlab_data::js;
    // Each value written out, as the shortcut for values with no more decimals than those before must
    // agree with: values of every size, whole numbers of a decimal unit and not.
    let written = |x: f64| -> usize {
        let text = js::number_to_string(js::number(&js::to_precision(x, 6)));
        let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
        let decimals = mantissa.split_once('.').map_or(0, |(_, fraction)| fraction.len());
        (decimals as f64 - js::number(exponent)).clamp(0.0, 10.0) as usize
    };
    let mut state = 20261226_u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state >> 33
    };
    for _ in 0..3000 {
        let values: Vec<f64> = (0..5)
            .map(|_| {
                let unit = 10_f64.powi((next() % 12) as i32);
                let whole = (next() % 10_u64.pow((next() % 9) as u32 + 1)) as f64;
                let sign = if next() % 2 == 0 { 1.0 } else { -1.0 };
                sign * if next() % 4 == 0 { whole / unit / 3.0 } else { whole / unit }
            })
            .collect();
        let expected = values.iter().map(|x| written(*x)).max().unwrap();
        assert_eq!(data_decimals(&values.iter().map(|x| Some(Cell::Number(*x))).collect::<Vec<_>>()), expected, "{values:?}");
    }
}

#[test]
fn descriptive_results_use_two_more_decimals_than_the_data_has() {
    let numbers = |values: &[Option<f64>]| values.iter().map(|v| v.map(Cell::Number)).collect::<Vec<_>>();
    assert_eq!(data_decimals(&numbers(&[Some(10.2), Some(9.85), None, Some(10.0)])), 2);
    assert_eq!(data_decimals(&numbers(&[Some(12.0), Some(15.0)])), 0);
    assert_eq!(data_decimals(&numbers(&[Some(0.1 + 0.2)])), 1);
    assert_eq!(data_decimals(&numbers(&[Some(1e-7)])), 7);
    assert_eq!(data_decimals(&numbers(&[Some(1.0 / 3.0)])), 6); // Decimals at 6 significant digits.
    let (mx, de) = (common::regional(".", "dmy"), common::regional(",", "dmy"));
    assert_eq!(format_statistic(Some(10.033333333), false, 1.0, mx), "10.033");
    assert_eq!(format_statistic(Some(0.2081665999), false, 1.0, de), "0,208");
    assert_eq!(format_statistic(Some(9.8), false, 1.0, mx), "9.800");
    assert_eq!(format_statistic(Some(-0.00012), false, 0.0, mx), "-0.00012"); // Never 0.00 for a value that is not 0.
    // Counts as whole numbers, and a missing statistic as *.
    assert_eq!(format_statistic(Some(125.0), true, 4.0, mx), "125");
    assert_eq!(format_statistic(Some(0.0), true, 4.0, mx), "0");
    assert_eq!(format_statistic(None, false, 2.0, mx), "*");
    // Significant digits for very large or small values.
    assert_eq!(format_statistic(Some(2.5e21), false, 0.0, mx), "2.5e+21");
    assert_eq!(format_statistic(Some(1.23456789e-12), false, 2.0, de), "1,23457e-12");
    assert_eq!(STATISTICS, ["N", "N*", "Mean", "SE Mean", "StDev", "Minimum", "Q1", "Median", "Q3", "Maximum"]);
}

fn normality_output() -> Value {
    json!({ "N": 4, "N*": 1, "Mean": 2.5, "StDev": 1.2909944487358056, "statistic": 0.18, "p": 0.87, "bound": null, "sorted": [1, 2, 3, 4], "percent": [15.9, 38.6, 61.4, 84.1] })
}

fn normality_meta() -> Value {
    json!({ "name": "Bore", "decimals": 0, "test": "ad" })
}

fn normality(change: Value) -> Value {
    with(&read("stat.basic.normality", &normality_meta(), &normality_output()).unwrap(), change)
}

#[test]
fn normality_writes_the_column_and_the_chosen_test_into_the_script() {
    let worksheet = sheet(json!({ "columns": [{ "name": "Bore", "type": "numeric", "values": [20.01, null, 20.03] }] }));
    let run = build("stat.basic.normality", &worksheet, json!({ "column": 0, "test": "ks" }));
    for line in ["name = \"Bore\"", "20.01, nan, 20.03,", "test = \"ks\""] {
        assert!(code(&run).contains(line), "{line}");
    }
    assert_eq!(run["script"]["packages"], json!(["numpy"]));
    assert_eq!(run["meta"], json!({ "name": "Bore", "decimals": 2, "test": "ks" }));
}

#[test]
fn normality_reads_what_the_script_returns_and_refuses_anything_else() {
    let (output, meta) = (normality_output(), normality_meta());
    let result = read("stat.basic.normality", &meta, &output).unwrap();
    assert_eq!((&result["kind"], &result["n"], &result["missing"]), (&json!("normality"), &json!(4), &json!(1)));
    assert_eq!(result["p"], json!({ "value": 0.87, "bound": null }));
    assert_eq!(
        read("stat.basic.normality", &meta, &with(&output, json!({ "bound": ">", "p": 0.1 }))).unwrap()["p"],
        json!({ "value": 0.1, "bound": ">" })
    );
    let untested = read("stat.basic.normality", &meta, &with(&output, json!({ "statistic": null, "p": null }))).unwrap();
    assert_eq!((&untested["statistic"], &untested["p"]), (&Value::Null, &Value::Null));
    for change in [json!({ "sorted": [1, 2] }), json!({ "bound": "=" }), json!({ "N": -1 })] {
        assert_eq!(read("stat.basic.normality", &meta, &with(&output, change.clone())), None, "{change}");
    }
    assert_eq!(read("stat.basic.normality", &meta, &Value::Null), None);
}

#[test]
fn normality_checks_results_read_back_from_project_files() {
    assert!(checks(&normality(json!({}))));
    for change in [json!({ "test": "sw" }), json!({ "p": { "value": "x", "bound": null } }), json!({ "percent": [1] })] {
        assert!(!checks(&normality(change.clone())), "{change}");
    }
}

#[test]
fn normality_shows_p_values_to_three_decimals_or_as_bounds() {
    let p = |value: f64, bound: Option<&str>| PValue { value, bound: bound.map(str::to_owned) };
    assert_eq!(format_p(Some(&p(0.0047, None)), point()), "0.005");
    assert_eq!(format_p(Some(&p(0.005, Some("<"))), point()), "<0.005");
    assert_eq!(format_p(Some(&p(0.1, Some(">"))), comma()), ">0,100");
    assert_eq!(format_p(None, point()), "*");
}

#[test]
fn normality_reads_a_normal_looking_result_in_words_with_the_table_and_plot() {
    let shown = en(&normality(json!({})));
    assert_eq!(shown.tables[0].head, ["Variable", "N", "N*", "Mean", "StDev", "AD", "P-value"]);
    assert_eq!(shown.tables[0].rows[0], ["Bore", "4", "1", "2.50", "1.29", "0.180", "0.870"]);
    let words = &shown.explain[0];
    assert!(words.starts_with("The Anderson-Darling test compares the 4 values of Bore "), "{words}");
    assert!(words.contains("p-value is 0.870. That is above 0.05"), "{words}");
    assert!(words.contains("fewer than 20 values"));
    let graph = &shown.graphs[0];
    assert_eq!(graph.count("point"), 4);
    assert_eq!(graph.count("fit"), 1);
    assert!(graph.svg.contains(">Probability plot of Bore</text>"));
    assert!(graph.label.starts_with("Normal probability plot of Bore: 4 values "), "{}", graph.label);
    assert!(graph.label.ends_with(" AD 0.180, P-value 0.870."), "{}", graph.label);
}

#[test]
fn normality_says_when_the_data_are_not_normal_and_when_there_is_nothing_to_test() {
    let skewed = es(&normality(json!({ "test": "rj", "statistic": 0.9, "p": { "value": 0.01, "bound": "<" }, "n": 600 })));
    assert_eq!(skewed.tables[0].head[5], "RJ");
    assert_eq!(skewed.tables[0].rows[0][6], "<0,010");
    assert!(skewed.explain[0].contains("El valor p es menor que 0,010. Eso es menor que 0,05"), "{}", skewed.explain[0]);
    assert!(skewed.explain[0].contains("Con tantos valores"));
    assert_eq!(
        en(&normality(json!({ "n": 2, "statistic": null, "p": null }))).explain[0],
        "A normality test needs at least 3 values; Bore has 2."
    );
    assert!(
        en(&normality(json!({ "statistic": null, "p": null, "stdev": 0 }))).explain[0].starts_with("All the values of Bore are the same")
    );
}

fn summary_output() -> Value {
    let stats = json!({
        "N": 6, "N*": 0, "A2": 0.2, "P": 0.84, "Mean": 10, "StDev": 1, "Variance": 1, "Skewness": 1.2, "Kurtosis": 0.1,
        "Minimum": 8.5, "Q1": 9.2, "Median": 9.9, "Q3": 10.6, "Maximum": 13, "Mean lower": 9, "Mean upper": 11,
        "StDev lower": 0.6, "StDev upper": 2.4, "Median lower": null, "Median upper": null, "Whisker low": 8.5, "Whisker high": 10.9,
    });
    json!({ "Bore": { "stats": stats, "bound": null, "outliers": [13], "bins": { "edges": [8, 9, 10, 11, 12, 13, 14], "counts": [1, 2, 2, 0, 0, 1] } } })
}

fn summary_meta() -> Value {
    json!({ "variables": [{ "name": "Bore", "decimals": 1 }], "confidence": 0.95 })
}

fn summary() -> Value {
    read("stat.basic.graphical-summary", &summary_meta(), &summary_output()).expect("the summary reads")
}

#[test]
fn graphical_summary_writes_the_columns_their_resolution_and_the_confidence_level_into_the_script() {
    let worksheet = sheet(json!({ "columns": [{ "name": "Bore", "type": "numeric", "values": [9.5, null, 10.25] }] }));
    let run = build("stat.basic.graphical-summary", &worksheet, json!({ "columns": [0], "confidence": 0.9 }));
    for line in ["\"Bore\": [\n        9.5, nan, 10.25,", "decimals = {\"Bore\": 2}", "confidence = 0.9\n"] {
        assert!(code(&run).contains(line), "{line}");
    }
    assert_eq!(run["script"]["packages"], json!(["numpy", "scipy"]));
}

#[test]
fn graphical_summary_reads_what_the_script_returns_and_refuses_anything_else() {
    let result = summary();
    assert_eq!(result["rows"][0]["name"], "Bore");
    assert_eq!(result["rows"][0]["p"], json!({ "value": 0.84, "bound": null }));
    assert_eq!(result["rows"][0]["outliers"], json!([13]));
    assert!(checks(&result));
    let output = summary_output();
    let bore = &output["Bore"];
    let broken = [
        json!({ "Bore": with(bore, json!({ "bins": { "edges": [1, 2], "counts": [1, 1] } })) }),
        json!({ "Bore": with(bore, json!({ "bound": ">" })) }),
        json!({ "Bore": with(bore, json!({ "stats": with(&bore["stats"], json!({ "N": 1.5 })) })) }),
        json!({}),
    ];
    for output in broken {
        assert_eq!(read("stat.basic.graphical-summary", &summary_meta(), &output), None, "{output}");
    }
    assert!(!checks(&with(&result, json!({ "confidence": 95 }))));
}

#[test]
fn graphical_summary_shows_one_column_per_variable_with_intervals_as_ranges() {
    let shown = es(&summary());
    let table = &shown.tables[0];
    assert_eq!(table.head, ["Estadística", "Bore"]);
    assert_eq!(table.row("Media"), ["Media", "10,000"]);
    assert_eq!(table.row("IC de 95 % para la media"), ["IC de 95 % para la media", "9,000 a 11,000"]);
    assert_eq!(table.row("IC de 95 % para la mediana")[1], "*");
    assert_eq!(table.row("Asimetría")[1], "1,2000");
    // Files get the intervals as two full-precision rows.
    let labels = &table.data.sheet.columns[0].values;
    assert!(labels.contains(&Some(Cell::Text("IC de 95 % para la media, inferior".to_owned()))));
    assert_eq!(table.data.sheet.columns[1].kind, statlab_data::worksheet::ColumnType::Numeric);
}

#[test]
fn graphical_summary_draws_the_histogram_the_boxplot_with_its_outlier_and_the_mean_interval() {
    let shown = en(&summary());
    let graph = &shown.graphs[0];
    assert_eq!(graph.count("bar"), 4);
    assert_eq!(graph.count("fit"), 1);
    assert!(graph.count("outlier") >= 1);
    assert_eq!(graph.count("interval"), 1);
    assert!(graph.svg.contains("<title>9 to 10: 2</title>"));
    assert_eq!(graph.title, "Summary for Bore");
    assert!(shown.explain[0].contains("The Anderson-Darling p-value is 0.840. That is above 0.05"), "{}", shown.explain[0]);
    assert!(shown.explain[0].contains("1 value lies beyond the whiskers (13.0)"), "{}", shown.explain[0]);
}
