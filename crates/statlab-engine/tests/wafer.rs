//! The wafer plot against scripts/references/waferPlot.py (exact fractions and mpmath), the Learn
//! article's 13 sites to the digits it prints, and the edges.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/wafer-plot.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn plot(input: &Value) -> Result<Value, String> {
    run("graph.advanced.wafer", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

/// Within 1e-11 of the value, or of `spread` (how far apart the values lie) for the pattern's
/// coefficients, whose zeros are differences of the values.
fn agree(actual: &Value, expected: &Value, path: &str, spread: f64) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) if e.is_f64() || a.is_f64() => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            let slack = if path.contains(".tilt.") && !path.ends_with(".p") && !path.ends_with(".F") { 1e-13 * spread } else { 0.0 };
            let slack = if path.ends_with(".bowl.size") { 1e-13 * spread } else { slack };
            let slack = if path.ends_with(".direction") { 1e-11 } else { slack };
            assert!((a - e).abs() <= (1e-11 * e.abs()).max(slack), "{path}: {a} against {e}");
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}");
            for (i, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{i}]"), spread);
            }
        }
        (Value::Object(a), Value::Object(e)) => {
            assert_eq!(a.len(), e.len(), "{path}: {a:?} against {e:?}");
            for (key, e) in e {
                agree(&a[key], e, &format!("{path}.{key}"), spread);
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

#[test]
fn reproduces_the_reference_cases() {
    let refs = references();
    let cases = refs["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 21);
    for case in cases {
        let expected = &case["expected"];
        let spread = expected["high"].as_f64().unwrap() - expected["low"].as_f64().unwrap();
        agree(&plot(&case["input"]).unwrap(), expected, case["name"].as_str().unwrap(), spread);
    }
}

/// The numbers content/learn/en/wafer-plot.md prints for its oxide film.
#[test]
fn holds_the_articles_worked_example() {
    let refs = references();
    let result = plot(&refs["cases"][0]["input"]).unwrap();
    let round = |v: &Value, digits: i32| (v.as_f64().unwrap() * 10f64.powi(digits)).round() / 10f64.powi(digits);
    assert_eq!(result["diameter"], 200.0);
    let map = &result["maps"][0]["values"];
    assert_eq!((round(&map["mean"], 2), round(&map["sd"], 2)), (99.62, 1.07));
    assert_eq!((&map["min"], &map["max"]), (&json!(98.2), &json!(101.3)));
    assert_eq!((round(&map["byRange"], 2), round(&map["bySigma"], 2)), (1.56, 1.08));
    let rings: Vec<f64> = map["rings"].as_array().unwrap().iter().map(|r| round(&r["mean"], 3)).collect();
    assert_eq!(rings, [101.1, 100.65, 98.925]);
    // The edge 2.77 nm below the centre, and 1.91 nm from side to side, rising toward +x.
    assert_eq!((round(&map["bowl"]["size"], 2), round(&map["tilt"]["size"], 2)), (-2.77, 1.91));
    assert_eq!(round(&map["tilt"]["direction"], 0), -1.0);
    assert!(map["bowl"]["p"].as_f64().unwrap() < 0.001 && map["tilt"]["p"].as_f64().unwrap() < 0.001);
    // The outer ring's sites with negative x average 98.27 and those with positive x 99.57, 1.3 apart.
    let sites = result["maps"][0]["sites"].as_array().unwrap();
    let mean = |keep: &dyn Fn(f64) -> bool| {
        let values: Vec<f64> = sites
            .iter()
            .filter(|s| s["x"].as_f64().unwrap().hypot(s["y"].as_f64().unwrap()) > 80.0 && keep(s["x"].as_f64().unwrap()))
            .map(|s| s["value"].as_f64().unwrap())
            .collect();
        assert_eq!(values.len(), 3);
        json!(values.iter().sum::<f64>() / 3.0)
    };
    let (left, right) = (mean(&|x| x < 0.0), mean(&|x| x > 0.0));
    assert_eq!((round(&left, 2), round(&right, 2)), (98.27, 99.57));
}

fn input(x: Value, y: Value, values: Value) -> Value {
    json!({
        "x": x, "y": y, "values": values, "codes": null, "passes": [], "wafers": null, "waferCount": 0,
        "layout": "stack", "diameter": null, "exclusion": 0, "rings": 3, "smooth": false,
    })
}

#[test]
fn a_site_on_a_ring_border_belongs_to_the_outer_ring() {
    // On a 150 mm wafer the three rings are 25 mm wide.
    let result = plot(&input(json!([0, 25, 50, 75]), json!([0, 0, 0, 0]), json!([1, 2, 3, 4]))).unwrap();
    let counts: Vec<u64> = result["maps"][0]["values"]["rings"].as_array().unwrap().iter().map(|r| r["N"].as_u64().unwrap()).collect();
    assert_eq!(counts, [1, 1, 2]);
}

/// Values exactly on a plane leave nothing for a change toward the edge to explain.
#[test]
fn an_exact_tilt_has_no_change_toward_the_edge() {
    let mut sites = Vec::new();
    for ring in 0..4 {
        for step in 0..(if ring == 0 { 1 } else { 8 * ring }) {
            let at = std::f64::consts::TAU * f64::from(step) / f64::from((8 * ring).max(1));
            sites.push((f64::from(ring) * 48.0 * at.cos(), f64::from(ring) * 48.0 * at.sin()));
        }
    }
    assert_eq!(sites.len(), 49);
    let of = |value: &dyn Fn(&(f64, f64)) -> f64| json!(sites.iter().map(value).collect::<Vec<_>>());
    let found = plot(&input(of(&|s| s.0), of(&|s| s.1), of(&|s| 100.0 + 0.5 * s.0))).unwrap();
    let values = &found["maps"][0]["values"];
    assert_eq!((&values["tilt"]["p"], &values["bowl"]["p"]), (&json!(0.0), &json!(1.0)), "{values}");
}

#[test]
fn refuses_what_it_cannot_map() {
    let refused = |change: &dyn Fn(&mut Value)| {
        let mut input = input(json!([0, 10, 20]), json!([0, 5, 0]), json!([1, 2, 3]));
        change(&mut input);
        plot(&input).unwrap_err()
    };
    assert_eq!(refused(&|i| i["values"] = json!([1, 2, null])), "Give at least 3 rows with a position and a value.");
    assert!(refused(&|i| i["x"] = json!([0, 10, 200])).contains("past the edge of a 300 mm wafer"));
    assert!(refused(&|i| i["diameter"] = json!(30)).contains("outside the wafer"));
    assert!(refused(&|i| i["diameter"] = json!(0)).contains("above 0"));
    assert!(refused(&|i| i["exclusion"] = json!(50)).contains("less than the wafer's radius"));
    assert!(refused(&|i| i["rings"] = json!(11)).contains("from 1 to 10 rings"));
    assert!(refused(&|i| i["codes"] = json!([0, 0, 0])).contains("a column of values or a column of codes"));
    assert!(
        refused(&|i| {
            i["x"] = json!([40, 45, 44]);
            i["exclusion"] = json!(20);
        })
        .contains("leaves no site")
    );
}
