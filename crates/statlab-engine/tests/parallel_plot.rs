//! The parallel coordinates plot against scripts/references/parallelCoordinates.py (mpmath, 50
//! digits), the Learn article's worked example to the digits it prints, and the edges.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/parallel-coordinates.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn plot(input: &Value) -> Result<Value, String> {
    run("graph.advanced.parallel", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

/// Equal within `digits` of the value, or 1e-14 for the places on the axes and the correlations.
fn agree(actual: &Value, expected: &Value, path: &str, relative: f64) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            let slack =
                if [".at[", ".r", ".shown"].iter().any(|key| path.contains(key)) { relative.max(1e-14) } else { relative * e.abs() };
            assert!((a - e).abs() <= slack, "{path}: {a} against {e}");
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}");
            for (i, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{i}]"), relative);
            }
        }
        (Value::Object(a), Value::Object(e)) => {
            assert_eq!(a.len(), e.len(), "{path}: {a:?} against {e:?}");
            for (key, e) in e {
                agree(&a[key], e, &format!("{path}.{key}"), relative);
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

#[test]
fn reproduces_the_reference_cases() {
    let refs = references();
    let cases = refs["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 15);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        agree(&plot(&case["input"]).unwrap(), &case["expected"], name, 1e-13);
    }
}

/// The numbers content/learn/en/parallel-coordinates-plot.md prints for its eight resin batches.
#[test]
fn holds_the_articles_worked_example() {
    let refs = references();
    let result = plot(&refs["cases"][0]["input"]).unwrap();
    let round = |v: &Value, digits: i32| (v.as_f64().unwrap() * 10f64.powi(digits)).round() / 10f64.powi(digits);
    let batch: Vec<f64> = result["lines"][3]["at"].as_array().unwrap().iter().map(|v| round(v, 2)).collect();
    assert_eq!(batch, [0.88, 0.11, 0.44, 0.67, 0.87]);
    let r: Vec<f64> = result["pairs"].as_array().unwrap().iter().map(|p| round(&p["r"], 2)).collect();
    assert_eq!(r, [-0.94, -0.08, 0.51, -0.13]);
    assert_eq!(round(&result["pairs"][0]["p"], 4), 0.0005);
    let compared = &result["comparison"]["axes"];
    let apart: Vec<bool> = compared.as_array().unwrap().iter().map(|a| a["apart"].as_bool().unwrap()).collect();
    assert_eq!(apart, [true, true, false, false, true]);
    assert_eq!((&compared[0]["topMin"], &compared[0]["topMax"], &compared[0]["restMax"]), (&json!(84.0), &json!(86.0), &json!(82.0)));
    assert_eq!((&compared[1]["topMin"], &compared[1]["topMax"], &compared[1]["restMin"]), (&json!(6.0), &json!(6.2), &json!(6.5)));
    assert_eq!((&compared[2]["share"], round(&compared[3]["share"], 3)), (&json!(2.0 / 3.0), 0.433));
    // 2/C(8, 3) = 1/28 on each of the five axes.
    assert_eq!(round(&compared[0]["chance"], 4), 0.0357);
    assert_eq!(round(&result["comparison"]["luck"], 3), 0.179);
}

#[test]
fn draws_at_most_two_thousand_lines_and_counts_every_row() {
    let values: Vec<f64> = (0..9001).map(f64::from).collect();
    let result = plot(&json!({
        "axes": [{ "values": values, "flipped": false }, { "values": values, "flipped": true }],
        "scale": "range", "groups": null, "groupCount": 0, "top": null,
    }))
    .unwrap();
    assert_eq!(result["rows"], 9001);
    let lines = result["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 2000);
    assert_eq!((&lines[0]["row"], &lines[1]["row"], &lines[1999]["row"]), (&json!(1), &json!(5), &json!(8997)));
    assert_eq!((&result["pairs"][0]["r"], &result["pairs"][0]["shown"]), (&json!(1.0), &json!(-1.0)));
}

#[test]
fn refuses_what_it_cannot_draw() {
    let axis = |values: Value| json!({ "values": values, "flipped": false });
    let input =
        |axes: Vec<Value>, count: usize| json!({ "axes": axes, "scale": "range", "groups": null, "groupCount": count, "top": null });
    assert_eq!(plot(&input(vec![axis(json!([1, 2]))], 0)).unwrap_err(), "Choose from 2 to 20 columns.");
    assert_eq!(
        plot(&input(vec![axis(json!([1, 2])), axis(json!([null, null]))], 0)).unwrap_err(),
        "Each column needs at least one number."
    );
    assert!(plot(&input(vec![axis(json!([1, 2])); 2], 8)).unwrap_err().contains("at most 7"));
    assert!(plot(&input(vec![axis(json!([1e200, 2])); 2], 0)).unwrap_err().contains("1e150"));
}
