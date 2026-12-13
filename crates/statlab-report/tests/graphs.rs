//! Graph › Histogram, Boxplot, Individual value plot and Time series plot, as v1's
//! `src/analyses/graphs.test.ts` checked them: groups in order, the Python, reading the engine's
//! output, the project-file check and the views.

mod common;

use common::{build, build_in, checks, code, comma, en, es, natural, point, read, sheet, with};
use serde_json::{Value, json};
use statlab_data::worksheet::Value as Cell;
use statlab_report::charts::groups::side_by_side;
use statlab_report::scripts::graphs::grouped_series;

fn groups(worksheet: &Value, group: usize, regional: statlab_data::regional::Regional) -> Vec<(String, Vec<Option<f64>>)> {
    let (series, _) = grouped_series(&sheet(worksheet.clone()), &[0], Some(group), regional, &natural);
    series
        .into_iter()
        .map(|s| {
            let values = s.values.iter().map(|v| v.as_ref().map(|v| if let Cell::Number(x) = v { *x } else { f64::NAN })).collect();
            (s.group.unwrap_or_default(), values)
        })
        .collect()
}

fn owned(items: &[(&str, &[Option<f64>])]) -> Vec<(String, Vec<Option<f64>>)> {
    items.iter().map(|(group, values)| ((*group).to_owned(), values.to_vec())).collect()
}

#[test]
fn groups_order_text_alphabetically_numbers_before_letters_and_2_before_10() {
    let worksheet = json!({ "columns": [
        { "name": "Y", "type": "numeric", "values": [1, 2, 3, 4, 5] },
        { "name": "Line", "type": "text", "values": ["b", "Line 10", "A", "Line 2", "b"] },
    ] });
    let (_, name) = grouped_series(&sheet(worksheet.clone()), &[0], Some(1), point(), &natural);
    assert_eq!(name.as_deref(), Some("Line"));
    assert_eq!(
        groups(&worksheet, 1, point()),
        owned(&[("A", &[Some(3.0)]), ("b", &[Some(1.0), Some(5.0)]), ("Line 2", &[Some(4.0)]), ("Line 10", &[Some(2.0)])])
    );
}

#[test]
fn groups_order_numbers_and_dates_ascending_and_write_them_as_the_worksheet_does() {
    const DAY: f64 = 1_796_256_000_000.0; // 3 December 2026, UTC
    let worksheet = json!({ "columns": [
        { "name": "Y", "type": "numeric", "values": [1, 2, 3, 4] },
        { "name": "Shift", "type": "numeric", "values": [10, 2.5, 10, null] },
        { "name": "Day", "type": "date", "values": [DAY + 86_400_000.0, DAY, DAY, DAY] },
    ] });
    let names: Vec<String> = groups(&worksheet, 1, comma()).into_iter().map(|(group, _)| group).collect();
    assert_eq!(names, ["2,5", "10"]);
    assert_eq!(groups(&worksheet, 2, comma()), owned(&[("03/12/2026", &[Some(2.0), Some(3.0), Some(4.0)]), ("04/12/2026", &[Some(1.0)])]));
}

#[test]
fn groups_count_rows_beyond_a_shorter_variable_as_missing_values_of_their_group() {
    let worksheet = json!({ "columns": [
        { "name": "Y", "type": "numeric", "values": [1] },
        { "name": "G", "type": "text", "values": ["a", "a", "b"] },
    ] });
    assert_eq!(groups(&worksheet, 1, point()), owned(&[("a", &[Some(1.0), None]), ("b", &[None])]));
}

#[test]
fn groups_write_each_boxs_data_into_the_script() {
    let worksheet = sheet(json!({ "columns": [
        { "name": "Bore", "type": "numeric", "values": [20.01, 20.03] },
        { "name": "Machine", "type": "text", "values": ["A", "B"] },
    ] }));
    let run = build("graph.individual-value", &worksheet, json!({ "columns": [0], "group": 1, "showMean": true }));
    for line in
        ["{\"variable\": \"Bore\", \"group\": \"A\", \"values\": [\n        20.01,\n    ]},", "show_mean = True", "\"values\": data"]
    {
        assert!(code(&run).contains(line), "{line}\n{}", code(&run));
    }
    assert_eq!(
        run["meta"]["series"],
        json!([{ "variable": "Bore", "group": "A", "decimals": 2 }, { "variable": "Bore", "group": "B", "decimals": 2 }])
    );
}

#[test]
fn points_side_by_side_spread_equal_values_symmetrically_and_pack_many_into_the_room_there_is() {
    assert_eq!(side_by_side(&[100.0, 100.0, 100.0, 50.0], 8.0, 100.0), [-8.0, 0.0, 8.0, 0.0]);
    assert_eq!(side_by_side(&[100.0, 96.0, 30.0], 8.0, 100.0), [-4.0, 4.0, 0.0]);
    let offsets = side_by_side(&[10.0; 11], 8.0, 40.0);
    assert_eq!((offsets[0], offsets[10], offsets[5]), (-20.0, 20.0, 0.0));
}

fn histogram_output() -> Value {
    json!({ "Bore": { "N": 6, "N*": 1, "Mean": 10, "StDev": 1, "Skewness": 0.8, "bins": { "edges": [8, 9, 10, 11, 12], "counts": [1, 2, 2, 1] } } })
}

fn histogram_meta(fit: bool, columns: Value, picked: Value) -> Value {
    build("graph.histogram", &sheet(json!({ "columns": columns })), json!({ "columns": picked, "fit": fit }))["meta"].clone()
}

fn bore() -> Value {
    json!([{ "name": "Bore", "type": "numeric", "values": [9] }])
}

#[test]
fn histogram_reads_the_scripts_result_and_refuses_anything_else() {
    let meta = histogram_meta(true, bore(), json!([0]));
    let result = read("graph.histogram", &meta, &histogram_output()).unwrap();
    assert_eq!((&result["kind"], &result["fit"]), (&json!("histogram"), &json!(true)));
    let row = &result["rows"][0];
    assert_eq!((&row["name"], &row["n"], &row["missing"], &row["skewness"]), (&json!("Bore"), &json!(6), &json!(1), &json!(0.8)));
    assert!(checks(&result));
    let bins = json!({ "Bore": with(&histogram_output()["Bore"], json!({ "bins": { "edges": [1], "counts": [1] } })) });
    assert_eq!(read("graph.histogram", &meta, &bins), None);
    assert_eq!(read("graph.histogram", &meta, &json!({})), None);
    assert!(!checks(&with(&result, json!({ "fit": "yes" }))));
}

#[test]
fn histogram_draws_the_bars_and_the_curve_and_reads_them_in_words() {
    let shown = en(&read("graph.histogram", &histogram_meta(true, bore(), json!([0])), &histogram_output()).unwrap());
    let graph = &shown.graphs[0];
    assert_eq!((graph.count("bar"), graph.count("fit")), (4, 1));
    assert_eq!(graph.title, "Histogram of Bore");
    assert!(
        shown.explain[0].starts_with("The histogram sorts the 6 values of Bore into 4 bars 1 wide, from 8 to 12. The tallest bar, from 9 to 10, holds 2 of them. 1 empty cell was left out. The curve"),
        "{}",
        shown.explain[0]
    );
    assert_eq!(shown.tables[0].rows[0], ["Bore", "6", "1", "10.00", "1.00", "0.8000"]);
    assert_eq!(shown.glossary, ["Bar", "Normal curve", "Skewness"]);
}

#[test]
fn histogram_leaves_out_the_curve_when_not_asked_for_and_says_when_a_column_is_empty() {
    let columns = json!([{ "name": "Bore", "type": "numeric", "values": [9] }, { "name": "Gap", "type": "numeric", "values": [null] }]);
    let meta = histogram_meta(false, columns, json!([0, 1]));
    let gap = json!({ "N": 0, "N*": 1, "Mean": null, "StDev": null, "Skewness": null, "bins": { "edges": [], "counts": [] } });
    let shown = es(&read("graph.histogram", &meta, &with(&histogram_output(), json!({ "Gap": gap }))).unwrap());
    assert_eq!(shown.graphs.len(), 1);
    assert_eq!(shown.graphs[0].count("fit"), 0);
    assert_eq!(shown.explain[1], "Gap no tiene valores que graficar.");
}

fn row(extra: Value) -> Value {
    with(
        &json!({ "N": 5, "N*": 0, "Mean": 3, "StDev": 1.5, "Minimum": 1, "Q1": 1.5, "Median": 3, "Q3": 4.5, "Maximum": 5, "Whisker low": 1, "Whisker high": 5, "outliers": [] }),
        extra,
    )
}

fn boxplot_meta() -> Value {
    let worksheet = sheet(json!({ "columns": [
        { "name": "Bore", "type": "numeric", "values": [1, 2, 3, 4, 5, 1, 2, 3, 4, 20] },
        { "name": "Machine", "type": "text", "values": ["A", "A", "A", "A", "A", "B", "B", "B", "B", "B"] },
    ] }));
    build("graph.boxplot", &worksheet, json!({ "columns": [0], "group": 1, "showMean": true }))["meta"].clone()
}

fn boxplot() -> Value {
    let output = json!([row(json!({})), row(json!({ "Mean": 6, "Median": 3.5, "Maximum": 20, "Whisker high": 4, "outliers": [20] }))]);
    read("graph.boxplot", &boxplot_meta(), &output).unwrap()
}

#[test]
fn boxplot_reads_one_row_per_box_and_checks_results_read_back_from_files() {
    let result = boxplot();
    let rows: Vec<(&Value, &Value, &Value)> =
        result["rows"].as_array().unwrap().iter().map(|r| (&r["variable"], &r["group"], &r["outliers"])).collect();
    assert_eq!(rows, [(&json!("Bore"), &json!("A"), &json!([])), (&json!("Bore"), &json!("B"), &json!([20]))]);
    assert!(checks(&result));
    assert_eq!(read("graph.boxplot", &boxplot_meta(), &json!([row(json!({}))])), None);
    assert_eq!(read("graph.boxplot", &boxplot_meta(), &json!([row(json!({})), row(json!({ "outliers": ["x"] }))])), None);
    assert!(!checks(&with(&result, json!({ "kind": "violin" }))));
}

#[test]
fn boxplot_draws_a_box_per_group_with_outliers_and_means_and_compares_the_medians() {
    let shown = en(&boxplot());
    let graph = &shown.graphs[0];
    assert_eq!((graph.count("box"), graph.count("outlier"), graph.count("mean")), (2, 1, 2));
    assert_eq!(graph.title, "Boxplot of Bore by Machine");
    assert!(graph.key.as_deref().unwrap().contains("Diamonds mark the means."));
    assert_eq!(shown.tables[0].head[..3], ["Variable", "Machine", "N"]);
    assert_eq!(shown.tables[0].rows[1], ["Bore", "B", "5", "0", "1.00", "1.50", "3.50", "4.50", "20.00", "3.00", "1"]);
    for words in [
        "Bore, A: the median is 3.00; the middle half of the values lies between 1.50 and 4.50, and the whiskers reach from 1 to 5.",
        "1 value lies beyond the whiskers (20)",
        "The medians run from 3.00 (A) to 3.50 (B).",
    ] {
        assert!(shown.explain[0].contains(words), "{words}\n{}", shown.explain[0]);
    }
}

#[test]
fn boxplot_puts_several_variables_side_by_side_on_one_graph_when_there_are_no_groups() {
    let two =
        sheet(json!({ "columns": [{ "name": "A", "type": "numeric", "values": [1] }, { "name": "B", "type": "numeric", "values": [2] }] }));
    let meta = build("graph.boxplot", &two, json!({ "columns": [0, 1], "group": -1, "showMean": false }))["meta"].clone();
    let shown = common::view(
        &read("graph.boxplot", &meta, &json!([row(json!({ "N": 3 })), row(json!({ "Median": 4 }))])).unwrap(),
        point(),
        statlab_report::i18n::Lang::Es,
    );
    assert_eq!(shown.graphs.len(), 1);
    assert_eq!(shown.graphs[0].title, "Gráfica de caja de A, B");
    assert!(shown.explain[0].contains("A tiene solo 3 valores"));
    assert!(shown.explain[0].contains("Las medianas van de 3.00 (A) a 4.00 (B)."), "{}", shown.explain[0]);
}

fn individual_meta() -> Value {
    let worksheet = sheet(json!({ "columns": [{ "name": "Gap", "type": "numeric", "values": [0.1, 0.1, 0.2] }] }));
    build("graph.individual-value", &worksheet, json!({ "columns": [0], "group": -1, "showMean": false }))["meta"].clone()
}

fn individual() -> Value {
    let output = json!([row(json!({ "N": 3, "Mean": 0.13333, "Minimum": 0.1, "Maximum": 0.2, "values": [0.1, 0.1, 0.2] }))]);
    read("graph.individual-value", &individual_meta(), &output).unwrap()
}

#[test]
fn individual_value_plot_needs_every_value_back_from_the_script() {
    assert_eq!(read("graph.individual-value", &individual_meta(), &json!([row(json!({}))])), None);
    let result = individual();
    assert!(checks(&result));
    let mut without = result.clone();
    without["rows"][0].as_object_mut().unwrap().remove("values");
    assert!(!checks(&without));
}

#[test]
fn individual_value_plot_draws_every_value_equal_ones_side_by_side() {
    let shown = en(&individual());
    let graph = &shown.graphs[0];
    assert_eq!((graph.count("point"), graph.count("mean")), (3, 0));
    let xs: Vec<f64> = graph
        .svg
        .match_indices("data-part=\"point\" cx=\"")
        .map(|(at, needle)| {
            let rest = &graph.svg[at + needle.len()..];
            rest[..rest.find('"').unwrap()].parse().unwrap()
        })
        .collect();
    assert_ne!(xs[0], xs[1]);
    assert!((xs[0] + xs[1] - 2.0 * xs[2]).abs() < 1e-6, "{xs:?}");
    assert_eq!(shown.explain[0], "Gap: 3 values, from 0.1 to 0.2, with mean 0.133.");
}

fn series_sheet() -> statlab_data::worksheet::Worksheet {
    let day = 86_400_000.0;
    sheet(json!({ "columns": [
        { "name": "Temp", "type": "numeric", "values": [20.5, 21, null, 19.5, 22] },
        { "name": "Load", "type": "numeric", "values": [5, 6, 7, 6, 5] },
        { "name": "Day", "type": "date", "values": [0.0, day, 2.0 * day, 3.0 * day, 4.0 * day] },
    ] }))
}

fn series_output() -> Value {
    json!({
        "Temp": { "N": 4, "N*": 1, "Mean": 20.75, "StDev": 1.0408, "Minimum": 19.5, "Maximum": 22, "values": [20.5, 21, null, 19.5, 22] },
        "Load": { "N": 5, "N*": 0, "Mean": 5.8, "StDev": 0.83666, "Minimum": 5, "Maximum": 7, "values": [5, 6, 7, 6, 5] },
    })
}

#[test]
fn time_series_labels_the_time_axis_with_the_stamp_column_as_the_worksheet_writes_it() {
    let meta = build("graph.time-series", &series_sheet(), json!({ "columns": [0, 1], "stamp": 2, "overlay": true }))["meta"].clone();
    assert_eq!((&meta["overlay"], &meta["stampName"]), (&json!(true), &json!("Day")));
    assert_eq!(meta["stamps"], json!(["01/01/1970", "01/02/1970", "01/03/1970", "01/04/1970", "01/05/1970"]));
    let result = read("graph.time-series", &meta, &series_output()).unwrap();
    assert!(checks(&result));
    assert!(!checks(&with(&result, json!({ "stamps": [1] }))));
    let broken = with(&series_output(), json!({ "Temp": with(&series_output()["Temp"], json!({ "values": ["x"] })) }));
    assert_eq!(read("graph.time-series", &meta, &broken), None);
}

#[test]
fn time_series_overlays_the_series_with_a_key_breaking_the_line_at_missing_values() {
    let meta = build("graph.time-series", &series_sheet(), json!({ "columns": [0, 1], "stamp": 2, "overlay": true }))["meta"].clone();
    let shown = en(&read("graph.time-series", &meta, &series_output()).unwrap());
    assert_eq!(shown.graphs.len(), 1);
    let graph = &shown.graphs[0];
    // Temp: two runs around the gap; Load: one line.
    assert_eq!((graph.count("line"), graph.count("point"), graph.count("legend")), (3, 9, 2));
    assert!(graph.svg.contains("<title>Temp, 01/04/1970: 19.5</title>"));
    assert_eq!(graph.title, "Time series plot of Temp, Load");
    assert_eq!(
        shown.explain[0],
        "Temp: 4 values, from 19.5 (at 01/04/1970) to 22.0 (at 01/05/1970), with mean 20.750. 1 missing value leaves a gap in the line."
    );
    assert!(shown.explain.last().unwrap().starts_with("Look for trends"));
}

#[test]
fn time_series_draws_a_graph_per_series_numbered_1_2_3_without_a_stamp_column() {
    let meta = build_in("graph.time-series", &series_sheet(), json!({ "columns": [0, 1], "stamp": -1, "overlay": false }), comma())["meta"]
        .clone();
    let shown = es(&read("graph.time-series", &meta, &series_output()).unwrap());
    assert_eq!(shown.graphs.len(), 2);
    assert_eq!(shown.graphs[1].count("legend"), 0);
    assert_eq!(shown.explain[1], "Load: 5 valores, de 5 (en punto 1) a 7 (en punto 3), con media 5,80.");
}
