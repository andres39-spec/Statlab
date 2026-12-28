//! Stat › Tables › Tabulated statistics against scripts/references/tabulated.py (exact fractions),
//! the Learn article's coating thickness, and Descriptive statistics' own numbers.

mod advanced;

use advanced::{agree, engine, references};
use serde_json::{Value, json};

fn tabulated(input: &Value) -> Result<Value, String> {
    engine("stat.tables.tabulated", input)
}

fn input_of(refs: &Value, case: &Value) -> Value {
    json!({ "factors": case["factors"], "variables": case["variables"], "statistics": refs["statistics"] })
}

#[test]
fn reproduce_the_reference_cases() {
    let refs = references("tabulated");
    let cases = refs["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 7);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let actual = tabulated(&input_of(&refs, case)).unwrap();
        for (v, values) in case["variables"].as_array().unwrap().iter().enumerate() {
            let largest = values.as_array().unwrap().iter().filter_map(Value::as_f64).fold(0.0, |m: f64, v| m.max(v.abs()));
            // A sum or mean of values that cancel keeps the digits their size leaves.
            let slack = 4.0 * f64::EPSILON * largest;
            agree(&actual["cells"][v], &case["expected"]["cells"][v], &format!("{name}, variable {v}"), 1e-13, slack);
        }
        for key in ["N", "missing", "levels"] {
            assert_eq!(actual[key], case["expected"][key], "{name}: {key}");
        }
    }
}

#[test]
fn reproduce_the_learn_articles_table() {
    let refs = references("tabulated");
    let result = tabulated(&input_of(&refs, &refs["cases"][0])).unwrap();
    let place = |name: &str| refs["statistics"].as_array().unwrap().iter().position(|s| s == name).unwrap();
    // As the tables print them: a tie goes up.
    let shown = |variable: usize, statistic: &str, digits: usize| -> Vec<Vec<String>> {
        let k = place(statistic);
        let line =
            |line: &Value| line.as_array().unwrap().iter().map(|cell| format!("{:.digits$}", cell[k].as_f64().unwrap() + 1e-9)).collect();
        result["cells"][variable][0].as_array().unwrap().iter().map(line).collect()
    };
    assert_eq!(
        shown(0, "mean", 2),
        [["50.95", "51.45", "50.83", "51.08"], ["52.70", "52.85", "55.63", "53.73"], ["51.83", "52.15", "53.23", "52.40"]]
    );
    assert_eq!(shown(0, "stdev", 2).iter().map(|row| row[3].clone()).collect::<Vec<_>>(), ["0.77", "1.77", "1.90"]);
    assert_eq!(shown(0, "stdev", 2)[1], ["1.43", "1.05", "1.08", "1.77"]);
    assert_eq!(shown(0, "count", 0), [["4", "4", "4", "12"], ["4", "4", "4", "12"], ["8", "8", "8", "24"]]);
    assert_eq!((shown(0, "minimum", 1)[2][3].as_str(), shown(0, "maximum", 1)[2][3].as_str()), ("49.8", "57.1"));
    assert_eq!(shown(1, "mean", 1).iter().map(|row| row[3].clone()).collect::<Vec<_>>(), ["182.0", "186.3", "184.2"]);
    assert_eq!(shown(1, "mean", 1)[1], ["185.6", "186.6", "186.8", "186.3"]);
}

#[test]
fn takes_descriptive_statistics_own_numbers() {
    let refs = references("tabulated");
    let case = &refs["cases"][2];
    let result = tabulated(&input_of(&refs, case)).unwrap();
    let used: Vec<usize> = (0..160).filter(|&k| case["factors"].as_array().unwrap().iter().all(|f| !f["of"][k].is_null())).collect();
    let values: Vec<&Value> = used.iter().map(|&k| &case["variables"][0][k]).collect();
    let plain = engine("stat.basic.descriptive", &json!({ "columns": [{ "name": "x", "values": values }] })).unwrap();
    // Every row, every column, every layer together.
    let layers = result["cells"][0].as_array().unwrap();
    let all = layers.last().unwrap().as_array().unwrap().last().unwrap().as_array().unwrap().last().unwrap();
    for (statistic, name) in
        [(0, "N"), (1, "N*"), (3, "Mean"), (4, "StDev"), (6, "Minimum"), (7, "Q1"), (8, "Median"), (9, "Q3"), (10, "Maximum")]
    {
        assert_eq!(all[statistic].as_f64(), plain["x"][name].as_f64(), "{name}");
    }
}

#[test]
fn refuses_what_it_cannot_tabulate() {
    let factor = |levels: usize, n: usize| json!({ "levels": levels, "of": (0..n).map(|k| k % levels).collect::<Vec<_>>() });
    let refused = |factors: Value, variables: Value, statistics: Value| {
        tabulated(&json!({ "factors": factors, "variables": variables, "statistics": statistics })).unwrap_err()
    };
    let ones = |n: usize| json!([vec![1.0; n]]);
    assert!(refused(json!([]), ones(1), json!(["mean"])).contains("one to three factors"));
    assert!(refused(json!([factor(1, 1)]), json!([]), json!(["mean"])).contains("at least one variable"));
    assert!(refused(json!([factor(1, 1)]), ones(1), json!([])).contains("at least one variable"));
    assert!(refused(json!([{ "levels": 1, "of": [null] }]), ones(1), json!(["mean"])).contains("No row has a level"));
    assert!(refused(json!([factor(1001, 1001)]), ones(1001), json!(["mean"])).contains("at most 1000 rows"));
    assert!(refused(json!([factor(999, 2000), factor(40, 2000)]), ones(2000), json!(["mean"])).contains("more than 20000 cells"));
    assert!(refused(json!([factor(1, 2)]), json!([[1.7e308, 1.7e308]]), json!(["mean"])).contains("too large to add up"));
}
