//! Graph › Graph builder against scripts/references/graphBuilder.py (exact fractions and mpmath),
//! the Learn article's coating thickness, the dedicated graphs' own numbers, and what a picture of
//! many points leaves out.

mod advanced;

use advanced::{agree, engine, references};
use serde_json::{Value, json};

fn build(input: &Value) -> Result<Value, String> {
    engine("graph.builder", input)
}

/// An input of one Y column and nothing else, with some fields set.
fn input(kind: &str, ys: Value, set: &[(&str, Value)]) -> Value {
    let columns = ys.as_array().unwrap();
    let mut out = json!({
        "kind": kind, "ys": ys, "decimals": vec![1; columns.len()], "x": null, "across": null, "color": null, "panel": null,
        "size": null, "statistic": "mean", "shared": true, "span": columns.first().map_or(0, |y| y.as_array().unwrap().len()),
    });
    for (key, value) in set {
        out[*key] = value.clone();
    }
    out
}

fn factor(levels: usize, n: usize) -> Value {
    json!({ "levels": levels, "of": (0..n).map(|k| k % levels).collect::<Vec<_>>() })
}

#[test]
fn reproduce_the_reference_cases() {
    let refs = references("graph-builder");
    let cases = refs["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 38);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let actual = build(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        // A fitted line through values far from 0 keeps the digits their size leaves its intercept.
        agree(&actual, &case["expected"], name, 1e-11, 1e-13);
    }
}

#[test]
fn reproduce_the_learn_articles_graphs() {
    let refs = references("graph-builder");
    let result = |name: &str| {
        let case = refs["cases"].as_array().unwrap().iter().find(|case| case["name"] == name).unwrap();
        build(&case["input"]).unwrap()
    };
    let shown = |value: &Value, digits: usize| format!("{:.digits$}", value.as_f64().unwrap() + 1e-9);
    let each = |result: &Value, key: &str| -> Vec<String> {
        result["panels"][0]["groups"].as_array().unwrap().iter().map(|group| shown(&group[key], 2)).collect()
    };
    let lines = result("The thickness by line");
    assert_eq!((each(&lines, "mean"), each(&lines, "stdev")), (vec!["51.08".into(), "53.73".into()], vec!["0.77".into(), "1.77".into()]));
    assert!(lines["checks"][0]["p"].as_f64().unwrap() < 0.001);
    let shifts = result("The mean thickness by shift, a line for each line");
    assert_eq!(each(&shifts, "value"), ["50.95", "52.70", "51.45", "52.85", "50.83", "55.63"]);
    // The lines differ; the shifts, taken alone, do not by more than chance.
    let p = |of: &str| shifts["checks"].as_array().unwrap().iter().find(|check| check["of"] == of).unwrap()["p"].as_f64().unwrap();
    assert!(p("color") < 0.001 && p("x") > 0.05, "{shifts}");
    let oven = result("The thickness against the oven temperature, colored by line");
    let slopes: Vec<String> =
        oven["panels"][0]["groups"].as_array().unwrap().iter().map(|group| shown(&group["line"]["slope"], 2)).collect();
    assert_eq!(slopes, ["0.46", "0.53"]);
}

#[test]
fn takes_the_dedicated_graphs_own_numbers() {
    let refs = references("graph-builder");
    let values = &refs["cases"][0]["input"]["ys"][0];
    let own = build(&input("histogram", json!([values]), &[])).unwrap();
    let histogram = engine("graph.histogram", &json!({ "columns": [{ "name": "y", "decimals": 1, "values": values }] })).unwrap();
    assert_eq!(own["panels"][0]["edges"], histogram["y"]["bins"]["edges"]);
    assert_eq!(own["panels"][0]["groups"][0]["counts"], histogram["y"]["bins"]["counts"]);
    let boxed = build(&input("boxplot", json!([values]), &[])).unwrap();
    let boxplot =
        engine("graph.boxplot", &json!({ "boxes": [{ "variable": "y", "group": null, "values": values }], "individual": false })).unwrap();
    let (mine, theirs) = (&boxed["panels"][0]["groups"][0], &boxplot[0]);
    for (key, name) in [("q1", "Q1"), ("median", "Median"), ("q3", "Q3"), ("low", "Whisker low"), ("high", "Whisker high")] {
        let theirs = theirs.get(name).or_else(|| theirs["stats"].get(name)).unwrap_or_else(|| panic!("{theirs}"));
        assert_eq!(&mine[key], theirs, "{key}");
    }
}

#[test]
fn draws_points_that_fall_on_one_another_once() {
    let n = 60_000;
    // A fine lattice inside a disc.
    let across: Vec<f64> = (0..n).map(|k| ((k * 7919) % 10_007) as f64 / 10.0).collect();
    let y: Vec<f64> = (0..n).map(|k| ((k * 104_729) % 10_009) as f64 / 10.0).collect();
    let set = [("across", json!(across)), ("color", factor(3, n))];
    let result = build(&input("scatter", json!([y]), &set)).unwrap();
    let thinned: Vec<usize> = serde_json::from_value(result["thinned"].clone()).unwrap();
    assert_eq!(thinned[0], n);
    // Points spread this evenly come down to the coarsest grid, 51 by 51 for each color.
    assert!(thinned[1] <= 3 * 51 * 51, "{thinned:?}");
    let groups = result["panels"][0]["groups"].as_array().unwrap();
    assert_eq!(groups.iter().map(|g| g["N"].as_u64().unwrap()).sum::<u64>(), n as u64);
    // The statistics and the line are of every point.
    let whole = build(&input("histogram", json!([y]), &[("color", factor(3, n))])).unwrap();
    assert_eq!(groups[1]["mean"], whole["panels"][0]["groups"][1]["mean"]);
    // A long series keeps its lowest and highest values.
    let series = build(&input("series", json!([y]), &[])).unwrap();
    let points = series["panels"][0]["groups"][0]["points"].as_array().unwrap();
    assert!(points.len() <= 5000, "{}", points.len());
    let highest = points.iter().map(|p| p[1].as_f64().unwrap()).fold(0.0, f64::max);
    assert_eq!(highest, y.iter().copied().fold(0.0, f64::max));
    assert!(points.windows(2).all(|pair| pair[0][0].as_f64() < pair[1][0].as_f64()));
}

#[test]
fn says_which_panels_are_left_out() {
    let y: Vec<f64> = (0..90).map(|k| f64::from(k % 7)).collect();
    let result = build(&input("boxplot", json!([y, y]), &[("panel", factor(30, 90))])).unwrap();
    assert_eq!(result["panels"].as_array().unwrap().len(), 24);
    assert_eq!(result["panel"], json!((0..12).collect::<Vec<_>>()));
    assert_eq!(result["over"], json!((12..30).collect::<Vec<_>>()));
    assert_eq!(result["N"], 36);
}

#[test]
fn refuses_what_it_cannot_draw() {
    let refused = |kind: &str, ys: Value, set: &[(&str, Value)]| build(&input(kind, ys, set)).unwrap_err();
    let ones = |n: usize| json!([vec![1.0; n]]);
    assert!(refused("histogram", json!([]), &[]).contains("needs a column of numbers for Y"));
    assert!(refused("scatter", ones(3), &[]).contains("numbers for X"));
    assert!(refused("map", ones(3), &[("x", factor(2, 3))]).contains("one for the color"));
    assert!(refused("bar", ones(3), &[]).contains("needs a column for X"));
    assert!(refused("boxplot", ones(60), &[("x", factor(60, 60))]).contains("at most 50 along its axis"));
    assert!(refused("boxplot", ones(60), &[("color", factor(8, 60))]).contains("takes at most 7"));
    assert!(refused("individual", ones(5001), &[]).contains("at most 5000 values"));
    assert!(refused("boxplot", ones(1), &[("x", json!({ "levels": 1, "of": [null] }))]).contains("No row has a value"));
    assert!(refused("boxplot", json!([[1e160, 2.0]]), &[]).contains("too large"));
    let sizes = [("across", json!(vec![1.0; 2001])), ("size", json!(vec![1.0; 2001]))];
    assert!(refused("scatter", ones(2001), &sizes).contains("take the size away"));
}
