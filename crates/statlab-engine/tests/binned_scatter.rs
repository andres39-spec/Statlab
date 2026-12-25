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

/// The Learn article's table: parts by spindle temperature (columns from 22 to 25 up to 34 to
/// 37 °C) and deviation (rows from 8 to 12 down to −12 to −8 µm).
const BORES: [[u64; 5]; 6] =
    [[0, 0, 0, 1, 0], [0, 0, 30, 144, 11], [2, 22, 504, 660, 14], [32, 102, 485, 186, 1], [93, 48, 31, 3, 0], [30, 1, 0, 0, 0]];

/// The article prints its bore gauge's counts, not its 2,400 readings, so these are readings with
/// exactly those counts: seeded draws of a bore that grows 0.9 µm for each °C past 31 °C, with
/// normal noise of 1.9 µm, each kept only while its bin still needs one (and 5 of them beyond the
/// tolerance of −10 µm). The article's means, slope and correlation are these readings'.
fn bore_gauge() -> (Vec<f64>, Vec<f64>) {
    let mut random = create_random(2400);
    let mut left = BORES;
    let mut beyond = 5;
    let (mut x, mut y) = (Vec::new(), Vec::new());
    while x.len() < 2400 {
        let warming = random.next() < 0.3;
        let share = random.next();
        let mut normal = || (0..12).map(|_| random.next()).sum::<f64>() - 6.0;
        let celsius = if warming { 22.0 + 7.0 * share } else { 31.0 + 1.5 * normal() };
        let micrometers = 0.9 * (celsius - 31.0) + 0.9 + 1.9 * normal();
        let (celsius, micrometers) = ((celsius * 100.0).round() / 100.0, (micrometers * 10.0).round() / 10.0);
        if !(22.0..37.0).contains(&celsius) || !(-12.0..12.0).contains(&micrometers) {
            continue;
        }
        let (column, row) = (((celsius - 22.0) / 3.0).floor() as usize, 5 - ((micrometers + 12.0) / 4.0).floor() as usize);
        let low = micrometers < -10.0;
        // The lowest bin at the left keeps room for the 5 beyond the tolerance.
        let room = if row == 5 && column == 0 && !low { left[row][column] > beyond } else { left[row][column] > 0 };
        if !room || (low && beyond == 0) {
            continue;
        }
        left[row][column] -= 1;
        beyond -= u64::from(low);
        x.push(celsius);
        y.push(micrometers);
    }
    (x, y)
}

/// The numbers content/learn/en/binned-scatterplot.md prints for its bore gauge.
#[test]
fn holds_the_articles_worked_example() {
    let (x, y) = bore_gauge();
    let result = plot(&json!({
        "x": x, "y": y, "shape": "rectangles", "rule": "width", "xBins": null, "yBins": null,
        "xWidth": 3, "yWidth": 4, "xStart": 22, "yStart": -12, "means": true,
    }))
    .unwrap();
    // Every count of the table.
    let mut table = [[0; 5]; 6];
    for cell in result["cells"].as_array().unwrap() {
        let (x, y) = (cell["x"].as_f64().unwrap(), cell["y"].as_f64().unwrap());
        table[5 - ((y + 12.0) / 4.0) as usize][((x - 22.0) / 3.0) as usize] = cell["count"].as_u64().unwrap();
    }
    assert_eq!(table, BORES);
    let round = |v: &Value, digits: i32| (v.as_f64().unwrap() * 10f64.powi(digits)).round() / 10f64.powi(digits);
    let columns = result["columns"].as_array().unwrap();
    assert_eq!(columns.iter().map(|c| c["N"].as_u64().unwrap()).collect::<Vec<_>>(), [157, 173, 1050, 994, 26]);
    assert_eq!(columns.iter().map(|c| round(&c["mean"], 2)).collect::<Vec<_>>(), [-5.84, -2.85, -0.09, 1.81, 3.58]);
    // The two fullest bins, 48.5% of the parts; the parts below 28 °C, those below −8 µm and beyond −10 µm.
    assert_eq!((result["fullest"].as_u64(), (504 + 660) * 1000 / 2400), (Some(660), 485));
    let count = |keep: &dyn Fn(f64, f64) -> bool| x.iter().zip(&y).filter(|(x, y)| keep(**x, **y)).count();
    assert_eq!((count(&|x, _| x < 28.0), count(&|_, y| y < -8.0), count(&|x, y| x < 28.0 && y < -8.0)), (330, 31, 31));
    assert_eq!(count(&|_, y| y < -10.0), 5);
    assert_eq!((round(&result["slope"], 2), round(&result["r"], 3)), (0.9, 0.753));
}
