//! The binned scatterplot against scripts/references/binnedScatterplot.py (exact fractions and
//! mpmath), the Learn article's worked example, and the edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_engine::run;

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/binned-scatterplot.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn plot(input: &Value) -> Result<Value, String> {
    run("graph.advanced.binned-scatterplot", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

fn with(settings: &Value, x: &Value, y: &Value) -> Value {
    let mut input = settings.clone();
    input["x"] = x.clone();
    input["y"] = y.clone();
    input
}

/// Counts exactly; other numbers within 1e-12 of themselves, or of `scale` (the largest value).
fn agree(actual: &Value, expected: &Value, path: &str, scale: f64) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) if e.is_f64() || a.is_f64() => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            let slack = if [".r", ".p", ".slope"].iter().any(|key| path.ends_with(key)) {
                if e == 0.0 { 1e-15 } else { 0.0 }
            } else {
                1e-15 * scale
            };
            assert!((a - e).abs() <= (1e-12 * e.abs()).max(slack), "{path}: {a} against {e}");
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}");
            for (i, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{i}]"), scale);
            }
        }
        (Value::Object(a), Value::Object(e)) => {
            assert_eq!(a.len(), e.len(), "{path}: {a:?} against {e:?}");
            for (key, e) in e {
                agree(&a[key], e, &format!("{path}.{key}"), scale);
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

#[test]
fn reproduces_the_reference_cases() {
    let refs = references();
    let cases = refs["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 16);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let data = case["dataset"].as_str().map_or(case, |set| &refs["datasets"][set]);
        let largest = [&data["x"], &data["y"]]
            .iter()
            .flat_map(|column| column.as_array().unwrap())
            .filter_map(Value::as_f64)
            .fold(0.0f64, |m, v| m.max(v.abs()));
        agree(&plot(&with(&case["settings"], &data["x"], &data["y"])).unwrap(), &case["expected"], name, 4.0 * largest);
    }
}

#[test]
fn every_point_lands_in_the_nearest_hexagon() {
    let mut random = create_random(77);
    let x: Vec<f64> = (0..2000).map(|_| random.next() * 10.0).collect();
    let y: Vec<f64> = (0..2000).map(|_| random.next() * 4.0).collect();
    for rule in ["auto", "count"] {
        let result = plot(&json!({
            "x": x, "y": y, "shape": "hexagons", "rule": rule, "xBins": 9, "yBins": 7,
            "xWidth": null, "yWidth": null, "xStart": null, "yStart": null, "means": false,
        }))
        .unwrap();
        let (wx, wy) = (result["xWidth"].as_f64().unwrap(), result["yWidth"].as_f64().unwrap());
        let cells: Vec<(f64, f64, u64)> = result["cells"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| (c["x"].as_f64().unwrap(), c["y"].as_f64().unwrap(), c["count"].as_u64().unwrap()))
            .collect();
        assert_eq!(cells.iter().map(|c| c.2).sum::<u64>(), 2000);
        // Counted again by brute force over the cells found.
        let mut counts = vec![0; cells.len()];
        for (x, y) in x.iter().zip(&y) {
            let d = |c: &(f64, f64, u64)| ((x - c.0) / wx).powi(2) + 0.75 * ((y - c.1) / wy).powi(2);
            let best = (0..cells.len()).min_by(|&a, &b| d(&cells[a]).total_cmp(&d(&cells[b]))).unwrap();
            counts[best] += 1;
        }
        let expected: Vec<u64> = cells.iter().map(|c| c.2).collect();
        assert_eq!(counts, expected, "{rule}");
    }
}

#[test]
fn refuses_what_it_cannot_bin() {
    let input = |x: Value, y: Value, rule: &str, width: Value, bins: Value| {
        json!({
            "x": x, "y": y, "shape": "rectangles", "rule": rule, "xBins": bins, "yBins": bins,
            "xWidth": width, "yWidth": width, "xStart": null, "yStart": null, "means": false,
        })
    };
    let refused = |x: Value, y: Value, rule: &str, width: Value, bins: Value| plot(&input(x, y, rule, width, bins)).unwrap_err();
    assert_eq!(refused(json!([1]), json!([2]), "auto", Value::Null, Value::Null), "Give at least 2 rows with both X and Y.");
    assert_eq!(refused(json!([1, 1]), json!([2, 3]), "auto", Value::Null, Value::Null), "X and Y each need at least two different values.");
    assert!(refused(json!([0, 101]), json!([0, 5]), "width", json!(1), Value::Null).contains("more than 100 bins"));
    assert!(refused(json!([1e18, 2e18]), json!([0, 5]), "width", json!(1), Value::Null).contains("more than 100 bins"));
    assert!(refused(json!([1, 2]), json!([0, 5]), "width", json!(0), Value::Null).contains("above 0"));
    assert!(refused(json!([1, 2]), json!([0, 5]), "count", Value::Null, json!(101)).contains("from 1 to 100"));
}
