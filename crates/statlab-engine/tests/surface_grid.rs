//! Contour, 3D surface and 3D wireframe plots against scripts/references/surfacePlots.py, which
//! works each node out in exact fractions (the means on a grid, Shepard's inverse-distance means
//! otherwise) and checks the Learn articles' grids: each node within a few units in the last place
//! of the largest |Z|, the contour levels and the mesh exactly.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/surface-plots.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn agree(actual: &Value, expected: &Value, path: &str, slack: f64) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            let slack = if [".levels[", ".xs[", ".ys[", ".points["].iter().any(|key| path.contains(key)) { 0.0 } else { slack };
            assert!((a - e).abs() <= slack, "{path}: {a} against {e}");
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}");
            for (i, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{i}]"), slack);
            }
        }
        (Value::Object(a), Value::Object(e)) => {
            assert_eq!(a.len(), e.len(), "{path}: {a:?} against {e:?}");
            for (key, e) in e {
                agree(&a[key], e, &format!("{path}.{key}"), slack);
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

fn plot(input: &Value) -> Result<Value, String> {
    run("graph.3d.contour", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

#[test]
fn reproduce_the_reference_cases() {
    let refs = references();
    let cases = refs["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 15);
    for case in cases {
        let data = &refs["datasets"][case["dataset"].as_str().unwrap()];
        let input = json!({ "x": data["x"], "y": data["y"], "z": data["z"], "mesh": case["mesh"], "levels": case["levels"] });
        let actual = plot(&input).unwrap();
        let expected = &case["expected"];
        let largest = expected["z"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|row| row.as_array().unwrap())
            .map(|v| v.as_f64().unwrap().abs())
            .fold(0.0, f64::max);
        agree(&actual, expected, case["name"].as_str().unwrap(), 8.0 * f64::EPSILON * largest);
    }
}

#[test]
fn each_command_draws_the_same_grid() {
    let input = json!({ "x": [1, 2, 1, 2], "y": [1, 1, 2, 2], "z": [3, 4, 5, 6.5] });
    let first = run("graph.3d.contour", &input.to_string()).unwrap();
    assert_eq!(first, run("graph.3d.surface", &input.to_string()).unwrap());
    assert_eq!(first, run("graph.3d.wireframe", &input.to_string()).unwrap());
    let result: Value = serde_json::from_str(&first).unwrap();
    assert_eq!(result["grid"], json!(true));
    assert_eq!(result["z"], json!([[3.0, 4.0], [5.0, 6.5]]));
    assert_eq!(result["levels"], json!([4.0, 5.0, 6.0]));
}

#[test]
fn the_interpolated_surface_passes_through_the_rows_and_stays_within_them() {
    let x = [0.0, 1.0, 0.0, 1.0, 0.3];
    let y = [0.0, 0.0, 1.0, 1.0, 0.6];
    let z = [1.0, 2.0, 3.0, 4.0, -7.0];
    let result = plot(&json!({ "x": x, "y": y, "z": z, "mesh": 11 })).unwrap();
    assert_eq!(result["grid"], json!(false));
    let grid = result["z"].as_array().unwrap();
    assert_eq!(grid[0][0], json!(1.0));
    assert_eq!(grid[10][10], json!(4.0));
    assert_eq!(grid[6][3], json!(-7.0), "the node at (0.3, 0.6) is the row there");
    for v in grid.iter().flat_map(|row| row.as_array().unwrap()) {
        let v = v.as_f64().unwrap();
        assert!((-7.0..=4.0).contains(&v), "{v}");
    }
    assert_eq!(result["lowest"], json!({ "x": 0.3, "y": 0.6, "z": -7.0, "edge": false }));
    assert_eq!(result["highest"], json!({ "x": 1.0, "y": 1.0, "z": 4.0, "edge": true }));
}

#[test]
fn scaling_x_or_y_leaves_the_surface_alone() {
    let x = [0.0, 1.0, 0.0, 1.0, 0.3, 0.8];
    let y = [0.0, 0.0, 1.0, 1.0, 0.6, 0.1];
    let z = [1.0, 2.0, 3.0, 4.0, -7.0, 0.5];
    let base = plot(&json!({ "x": x, "y": y, "z": z, "mesh": 9 })).unwrap();
    let scaled_x: Vec<f64> = x.iter().map(|v| v * 1024.0).collect();
    let scaled = plot(&json!({ "x": scaled_x, "y": y, "z": z, "mesh": 9 })).unwrap();
    assert_eq!(base["z"], scaled["z"]);
}

#[test]
fn round_levels_are_the_doubles_nearest_round_numbers() {
    use statlab_engine::surface_grid::contour_levels;
    assert_eq!(contour_levels(0.0, 1.0, 0), vec![0.2, 0.4, 0.6, 0.8]);
    assert_eq!(contour_levels(59.4, 82.3, 0), vec![60.0, 65.0, 70.0, 75.0, 80.0]);
    assert_eq!(contour_levels(-0.31, 0.29, 0), vec![-0.3, -0.2, -0.1, 0.0, 0.1, 0.2]);
    assert_eq!(contour_levels(1e15 + 0.125, 1e15 + 0.75, 0), vec![1e15 + 0.25, 1e15 + 0.375, 1e15 + 0.625]);
    // Round numbers that round to the same double are one level.
    assert_eq!(contour_levels(0.0, 4.0, 3), vec![1.0, 2.0, 3.0]);
    assert_eq!(contour_levels(2.0, 2.0, 0), Vec::<f64>::new());
    for (low, high) in [(1e-300, 3e-300), (-1e300, 1e300), (123.456, 123.457), (-5e-7, 9e-6)] {
        let levels = contour_levels(low, high, 0);
        assert!((1..=6).contains(&levels.len()), "{low} {high}: {levels:?}");
        assert!(levels.iter().all(|v| *v > low && *v < high), "{low} {high}: {levels:?}");
    }
}

#[test]
fn refuse_what_cannot_be_drawn() {
    let cases = [
        (json!({ "x": [1, 2], "y": [1, 2], "z": [1, 2] }), "at least 3 rows"),
        (json!({ "x": [1, 1, 1], "y": [1, 2, 3], "z": [1, 2, 3] }), "two different values"),
        (json!({ "x": [1, 2, 3], "y": [1, 2, 3], "z": [1, 2, 3], "mesh": 1 }), "mesh"),
        (json!({ "x": [1, 2, 3], "y": [1, 2, 3], "z": [1, 2, 3], "mesh": 101 }), "mesh"),
        (json!({ "x": [1, 2, 3], "y": [1, 2, 3], "z": [1, 2, 3], "levels": 7 }), "levels"),
        (json!({ "x": [-1.7e308, 1.7e308, 0], "y": [1, 2, 3], "z": [1, 2, 3] }), "too wide"),
    ];
    for (input, words) in cases {
        let error = plot(&input).unwrap_err();
        assert!(error.contains(words), "{input}: {error}");
    }
}
