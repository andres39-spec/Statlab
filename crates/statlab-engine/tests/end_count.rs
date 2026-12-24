//! The dominant-cause tests of two groups (P5), held to scripts/references/endCount.py (exact
//! fractions, checked by every split up to 20 values; mpmath at 40 digits past 500 values): Tukey's
//! table and the Learn articles' capping heads, cooling insert, fuel caps and molding shots, ties,
//! unequal groups and the edges.

use serde_json::{Value, json};
use statlab_engine::end_count::{BVsCInput, EndCountInput, SearchInput, b_vs_c, end_count, search};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/end-count.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

/// The largest relative difference between what the engine gives and what the reference expects,
/// over every number the reference gives, with the path where it falls.
fn worst(path: &str, got: &Value, expected: &Value, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, out);
            }
        }
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                worst(&format!("{path}[{i}]"), &got[i], item, out);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let Some(have) = got.as_f64() else {
                *out = (f64::INFINITY, format!("{path}: missing, expected {want}"));
                return;
            };
            let gap = if want == 0.0 { have.abs() } else { (have - want).abs() / want.abs() };
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::Bool(want) if got.as_bool() != Some(*want) => *out = (f64::INFINITY, format!("{path}: {got} against {want}")),
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {}
    }
}

fn run(case: &Value) -> Value {
    match case["command"].as_str().unwrap() {
        "end-count" => end_count(&serde_json::from_value::<EndCountInput>(case["input"].clone()).unwrap()).unwrap(),
        "b-vs-c" => b_vs_c(&serde_json::from_value::<BVsCInput>(case["input"].clone()).unwrap()).unwrap(),
        _ => search(&serde_json::from_value::<SearchInput>(case["input"].clone()).unwrap()).unwrap(),
    }
}

#[test]
fn every_case_agrees_with_the_reference() {
    let cases = cases();
    assert!(cases.len() >= 25);
    for case in &cases {
        let got = run(case);
        let mut out = (0.0, String::new());
        worst("", &got, &case["output"], &mut out);
        // Pascal's triangle in doubles keeps the exact chances to about 1e-13; Tukey's chance for
        // large groups is summed term by term where the reference takes its closed form.
        assert!(out.0 <= 2e-13, "{}: {}", case["name"], out.1);
    }
}

fn find(name: &str) -> Value {
    let case = cases().into_iter().find(|case| case["name"].as_str().unwrap().starts_with(name)).unwrap();
    run(&case)
}

fn round(v: &Value, digits: i32) -> f64 {
    let scale = 10f64.powi(digits);
    (v.as_f64().unwrap() * scale).round() / scale
}

#[test]
fn the_learn_articles_numbers() {
    // The capping heads: B holds the top, 5 above A's highest and 3 of A below B's lowest, an end
    // count of 8 with an exact chance of 0.020; the middle values 14.4 and 15.7 N·m.
    let heads = find("The capping heads");
    assert_eq!((heads["count"].as_f64(), heads["top"].as_f64(), heads["bottom"].as_f64()), (Some(8.0), Some(5.0), Some(3.0)));
    assert_eq!(heads["high"], json!(1));
    assert_eq!(round(&heads["p"], 3), 0.020);
    assert_eq!(round(&heads["first"]["median"], 1), 14.4);
    assert_eq!(round(&heads["second"]["median"], 2), 15.7);
    assert_eq!(heads["confidence"], json!(0.95));

    // The cooling insert: all three B panels beat all three C panels, 1 in 20 by luck; the gap from
    // the worst B to the best C 0.21 mm and the medians 0.29 mm apart.
    let panels = find("The cooling insert");
    assert_eq!(panels["allOutrank"], true);
    assert_eq!(panels["pAll"].as_f64(), Some(0.05));
    assert_eq!(round(&panels["p"], 3), 0.05);
    assert_eq!(round(&panels["gap"], 2), 0.21);
    assert_eq!(round(&panels["medianDiff"], 2), -0.29);

    // The fuel caps: flatness 12 (0.002) and hardness 7 (0.035).
    let caps = find("The fuel caps");
    assert_eq!(caps["features"][0]["count"].as_f64(), Some(12.0));
    assert_eq!(round(&caps["features"][0]["p"], 3), 0.002);
    assert_eq!(caps["features"][1]["count"].as_f64(), Some(7.0));
    assert_eq!(round(&caps["features"][1]["p"], 3), 0.035);
    assert_eq!(round(&caps["features"][0]["good"]["median"], 3), 0.05);
    assert_eq!(round(&caps["features"][0]["bad"]["median"], 3), 0.115);

    // The molding shots: hold pressure 12 (0.001) and cushion 8 (0.020), the medians 610 and 594 bar
    // and 4.05 and 3.45 mm.
    let shots = find("The molding shots");
    assert_eq!(shots["features"][0]["count"].as_f64(), Some(12.0));
    assert_eq!(round(&shots["features"][0]["p"], 3), 0.001);
    assert_eq!(shots["features"][1]["count"].as_f64(), Some(8.0));
    assert_eq!(round(&shots["features"][1]["p"], 3), 0.020);
    assert_eq!(round(&shots["features"][0]["good"]["median"], 0), 610.0);
    assert_eq!(round(&shots["features"][0]["bad"]["median"], 0), 594.0);
    assert_eq!(round(&shots["features"][1]["good"]["median"], 2), 4.05);
    assert_eq!(round(&shots["features"][1]["bad"]["median"], 2), 3.45);
}

#[test]
fn tukeys_table_for_two_groups_of_eight() {
    // Two groups of 8, apart from each other by a count of t: exact chances 0.039, 0.020, 0.005 and
    // 0.001 for 7, 8, 10 and 12 (the Learn article's table).
    for (t, want) in [(7usize, 0.039), (8, 0.020), (10, 0.005), (12, 0.001)] {
        // B's top half of t above A, half of t of A below B's lowest.
        let (top, bottom) = (t.div_ceil(2), t / 2);
        let a: Vec<Option<f64>> = (0..8).map(|i| Some(i as f64)).collect();
        let b: Vec<Option<f64>> =
            (0..8).map(|i| Some(if i < top { 100.0 + i as f64 } else { bottom as f64 - 0.5 + i as f64 / 100.0 })).collect();
        let out = end_count(&EndCountInput { first: a, second: b }).unwrap();
        assert_eq!(out["count"].as_f64(), Some(t as f64), "{out}");
        assert_eq!(round(&out["p"], 3), want, "{t}");
    }
}

#[test]
fn refuses_what_it_cannot_work_out() {
    let ec = |first: Vec<Option<f64>>, second: Vec<Option<f64>>| end_count(&EndCountInput { first, second }).unwrap_err().to_string();
    assert!(ec(vec![None], vec![Some(1.0)]).contains("at least one value"));
    assert!(ec(vec![Some(f64::INFINITY)], vec![Some(1.0)]).contains("finite"));
    let bc = |better: Vec<Option<f64>>, current: Vec<Option<f64>>| {
        b_vs_c(&BVsCInput { better, current, higher: true }).unwrap_err().to_string()
    };
    assert!(bc(vec![], vec![Some(1.0)]).contains("at least one unit"));
    assert!(bc(vec![Some(1.0); 60], vec![Some(2.0); 41]).contains("at most 100"));
    let s = |features: Vec<Vec<Option<f64>>>, bad: Vec<Option<bool>>| search(&SearchInput { features, bad }).unwrap_err().to_string();
    assert!(s(vec![], vec![Some(true)]).contains("at least one characteristic"));
    assert!(s(vec![vec![Some(1.0)]], vec![Some(true), Some(false)]).contains("one value a unit"));
    assert!(s(vec![vec![Some(1.0), Some(2.0)]], vec![Some(true), Some(true)]).contains("one good unit"));
    assert!(s(vec![vec![Some(1.0), None]], vec![Some(false), Some(true)]).contains("Characteristic 1"));
}
