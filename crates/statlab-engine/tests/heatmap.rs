//! Graph › Advanced › Heatmap against scripts/references/heatmap.py, which works each cell out in
//! exact fractions, clusters from the definition of average linkage and finds the color bands
//! exactly, and the Learn article's stamping presses.

mod advanced;

use advanced::{agree, engine, references};
use serde_json::{Value, json};
use statlab_engine::heatmap::{diverging_breaks, sequential_breaks};

fn heatmap(input: &Value) -> Result<Value, String> {
    engine("graph.advanced.heatmap", input)
}

#[test]
fn reproduce_the_reference_cases() {
    let refs = references("heatmap");
    let cases = refs["cases"].as_array().unwrap();
    assert!(cases.len() >= 20);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let actual = heatmap(&case["input"]).unwrap_or_else(|error| panic!("{name}: {error}"));
        // Means near 0 of values that cancel keep the digits the values' size leaves.
        let largest = case["expected"]["values"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|row| row.as_array().unwrap())
            .filter_map(Value::as_f64)
            .fold(0.0, |m: f64, v| m.max(v.abs()));
        agree(&actual, &case["expected"], name, 1e-13, 4.0 * f64::EPSILON * largest);
    }
}

#[test]
fn reproduce_the_learn_articles_presses() {
    let refs = references("heatmap");
    let input = &refs["cases"][0]["input"];
    let result = heatmap(input).unwrap();
    let shown = |v: &Value| format!("{:.2}", v.as_f64().unwrap() + 1e-9);
    let all = |v: &Value| v.as_array().unwrap().iter().map(shown).collect::<Vec<_>>();
    assert_eq!(all(&result["rowMeans"]), ["3.00", "3.60", "3.93", "3.42"]);
    assert_eq!(all(&result["columnMeans"]), ["5.18", "3.23", "3.18", "3.05", "2.88", "3.43"]);
    assert_eq!(shown(&result["grand"]), "3.49");
    let highest = &result["highest"];
    assert_eq!((highest["row"].as_u64(), highest["column"].as_u64(), highest["value"].as_f64()), (Some(2), Some(0), Some(8.4)));
    assert!(8.4 > 2.0 * result["grand"].as_f64().unwrap());
    assert_eq!(shown(&highest["rowRest"]), "3.04");
    assert_eq!(result["breaks"], json!([3.0, 4.0, 5.0, 6.0, 7.0, 8.0]));
    // Every press without Monday.
    let mut later = input.clone();
    for (k, value) in later["values"].as_array_mut().unwrap().iter_mut().enumerate() {
        if k % 6 == 0 {
            *value = Value::Null;
        }
    }
    let later = heatmap(&later).unwrap();
    assert_eq!(all(&later["rowMeans"]), ["2.76", "3.54", "3.04", "3.26"]);
    assert_eq!(later["columns"], json!([1, 2, 3, 4, 5]));
    assert_eq!(later["missing"], json!(4));
    assert_eq!(
        (later["highest"]["row"].as_u64(), later["highest"]["column"].as_u64(), later["highest"]["value"].as_f64()),
        (Some(1), Some(5), Some(4.9))
    );
}

#[test]
fn bands_hold_every_scale() {
    for (low, high) in [(2.0, 9.0), (0.0, 1.0), (-3.7, 12.9), (1e9, 1e9 + 3.0), (1e-300, 7e-300), (-1e300, 1e300), (0.1, 0.1 + 1e-15)] {
        let breaks = sequential_breaks(low, high);
        assert!(breaks.len() <= 6, "{low} to {high}: {breaks:?}");
        assert!(breaks.iter().all(|b| *b > low && *b < high) && breaks.windows(2).all(|w| w[0] < w[1]), "{breaks:?}");
    }
    assert_eq!(sequential_breaks(3.0, 3.0), Vec::<f64>::new());
    assert_eq!(diverging_breaks(0.0, 1.0), [-0.875, -0.625, -0.375, -0.125, 0.125, 0.375, 0.625, 0.875]);
    assert_eq!(diverging_breaks(5.0, 0.0), Vec::<f64>::new());
    for half in [1e-300, 0.3, 4.5, 4.500001, 7.0, 1e300] {
        let breaks = diverging_breaks(0.0, half);
        assert!(breaks.len().is_multiple_of(2) && (4..=8).contains(&breaks.len()), "{half}: {breaks:?}");
        assert!(breaks.iter().zip(breaks.iter().rev()).all(|(a, b)| *a == -*b));
    }
}

#[test]
fn refuses_what_it_cannot_draw() {
    let of = |levels: usize, of: Vec<Option<usize>>| json!({ "levels": levels, "of": of });
    let input = |rows: Value, columns: Value, values: Value| {
        json!({ "rows": rows, "columns": columns, "values": values, "statistic": "mean", "rowOrder": "given", "columnOrder": "given",
                "center": null, "low": null, "high": null })
    };
    let one = || of(1, vec![Some(0)]);
    let refused = |input: &Value| heatmap(input).unwrap_err();
    assert!(refused(&input(of(201, (0..201).map(Some).collect()), one(), json!([1.0]))).contains("at most 200 categories"));
    assert!(refused(&input(one(), one(), json!([null]))).contains("No row has"));
    assert!(refused(&input(of(1, vec![Some(4)]), one(), json!([1.0]))).contains("names a level"));
    let mut spread = input(one(), one(), json!([1.0]));
    spread["statistic"] = json!("stdev");
    assert!(refused(&spread).contains("needs at least two values"));
    let mut caps = input(one(), one(), json!([1.0]));
    (caps["low"], caps["high"]) = (json!(5.0), json!(5.0));
    assert!(refused(&caps).contains("low end of the scale"));
    let two = of(1, vec![Some(0), Some(0)]);
    let mut sum = input(two.clone(), two, json!([1.7e308, 1.7e308]));
    sum["statistic"] = json!("sum");
    assert!(refused(&sum).contains("too large"));
}
