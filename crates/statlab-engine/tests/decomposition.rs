//! Decomposition (P9), held to scripts/references/decomposition.py (exact fractions): the Learn
//! article's circulator pumps both ways, Box and Jenkins's airline passengers, seeded series and
//! the edges.

use serde_json::{Value, json};
use statlab_engine::decomposition::{DecompositionInput, decomposition};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/decomposition.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

/// The fields that are differences of two values of the data's size (in the additive model, the
/// raw seasonal values and indices too): each is held against the series' spread.
fn is_difference(path: &str, additive: bool) -> bool {
    ["residuals", ".mad", "Detrended", "detrended"].iter().any(|key| path.contains(key))
        || (additive && ["raw", "medians", "indices", "seasonal"].iter().any(|key| path.contains(key)))
}

/// The largest difference between what the engine gives and what the reference expects, relative
/// to the value, or for a difference of values to the series' spread; a text, a flag or a missing
/// value that differs is infinitely far.
fn worst(path: &str, got: &Value, expected: &Value, spread: f64, additive: bool, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, spread, additive, out);
            }
        }
        Value::Array(items) => {
            if got.as_array().map(Vec::len) != Some(items.len()) {
                *out = (f64::INFINITY, format!("{path}: {} items against {}", got.as_array().map_or(0, Vec::len), items.len()));
                return;
            }
            for (i, item) in items.iter().enumerate() {
                worst(&format!("{path}[{i}]"), &got[i], item, spread, additive, out);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let Some(have) = got.as_f64() else {
                *out = (f64::INFINITY, format!("{path}: missing, expected {want}"));
                return;
            };
            let size = if is_difference(path, additive) {
                want.abs().max(spread * 1e-3)
            } else if path.contains(".msd") {
                want.abs().max(spread * spread * 1e-6)
            } else if path.contains(".coefficients[1]") {
                want.abs().max(spread * 1e-3)
            } else {
                want.abs()
            };
            let gap = if want == have { 0.0 } else { (have - want).abs() / size.max(1e-300) };
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::Bool(want) if got.as_bool() != Some(*want) => *out = (f64::INFINITY, format!("{path}: {got} against {want}")),
        Value::String(want) if got.as_str() != Some(want.as_str()) => *out = (f64::INFINITY, format!("{path}: {got} against {want}")),
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {}
    }
}

fn attempt(input: Value) -> Result<Value, String> {
    let input: DecompositionInput = serde_json::from_value(input).unwrap();
    decomposition(&input).map_err(|e| e.to_string())
}

#[test]
fn matches_the_reference_cases() {
    let cases = cases();
    assert!(cases.len() >= 25);
    let mut report = Vec::new();
    for case in &cases {
        let got = attempt(case["input"].clone()).unwrap();
        let values: Vec<f64> = case["input"]["values"].as_array().unwrap().iter().filter_map(Value::as_f64).collect();
        let (lo, hi) = values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(*v), h.max(*v)));
        // A flat series has no spread: its differences are held against its size.
        let spread = if hi > lo { hi - lo } else { hi.abs() };
        let additive = case["input"]["model"] == "additive";
        let mut out = (0.0, String::new());
        worst("", &got, &case["output"], spread, additive, &mut out);
        report.push(format!("{:e} {}: {}", out.0, case["name"], out.1));
        if out.0 >= 1e-12 {
            report.push(format!("FAILED {}", case["name"]));
        }
    }
    eprintln!("{}", report.join("\n"));
    assert!(!report.iter().any(|line| line.starts_with("FAILED")));
}

#[test]
fn refuses_what_it_cannot_work_with() {
    let refuse = |input: Value, words: &str| {
        let message = attempt(input).unwrap_err();
        assert!(message.contains(words), "{message}");
    };
    let eight = json!([1, 2, 3, 4, 5, 6, 7, 8]);
    refuse(json!({ "values": eight, "length": 4, "model": "logarithmic" }), "multiplicative or additive");
    refuse(json!({ "values": eight, "length": 4, "model": "additive", "components": "both" }), "seasonal pattern only");
    refuse(json!({ "values": eight, "length": 1, "model": "additive" }), "whole number from 2 to 1000");
    refuse(json!({ "values": eight, "length": 4.5, "model": "additive" }), "whole number from 2 to 1000");
    refuse(json!({ "values": eight, "length": 4, "model": "additive", "first": 5 }), "from 1 to 4");
    refuse(json!({ "values": eight, "length": 4, "model": "additive", "forecasts": -1 }), "whole number, 0 or more");
    refuse(json!({ "values": eight, "length": 4, "model": "additive", "forecasts": 1001 }), "at most 1000 forecasts");
    refuse(json!({ "values": eight, "length": 4, "model": "additive", "origin": 9 }), "row from 1 to 8");
    refuse(json!({ "values": [1, 2, null, 4, 5, 6, 7, 8], "length": 4, "model": "additive" }), "row 3 is missing");
    refuse(json!({ "values": [1, 2, 3, 4, 5, 6, 7], "length": 4, "model": "additive" }), "two full seasons, 8 values");
    refuse(json!({ "values": eight, "length": 4, "model": "additive", "origin": 7 }), "two full seasons");
    refuse(json!({ "values": [1, 2, 3, 0, 5, 6, 7, 8], "length": 4, "model": "multiplicative" }), "every value above 0");
}

#[test]
fn ignores_empty_cells_after_the_series() {
    let a = attempt(json!({ "values": [1, 2, 3, 4, 5, 6, 7, 8.5, null, null], "length": 4, "model": "additive" })).unwrap();
    let b = attempt(json!({ "values": [1, 2, 3, 4, 5, 6, 7, 8.5], "length": 4, "model": "additive" })).unwrap();
    assert_eq!(a, b);
}

#[test]
fn reproduces_the_learn_article_to_the_digits_it_prints() {
    let pumps = [833, 978, 1101, 1399, 945, 1076, 1191, 1640, 1027, 1180, 1331, 1797, 1087, 1272, 1429, 1959, 1209, 1374, 1533, 2064];
    let fit = |model: &str| attempt(json!({ "values": pumps, "length": 4, "model": model, "forecasts": 4 })).unwrap();
    let fixed = |values: &Value, decimals: usize| -> Vec<String> {
        values.as_array().unwrap().iter().map(|v| v.as_f64().map_or("-".into(), |v| format!("{v:.decimals$}"))).collect()
    };
    let out = fit("multiplicative");
    assert_eq!(out["movingAverage"][2], 1091.75);
    assert_eq!(fixed(&out["raw"], 3)[2], "1.008");
    assert_eq!(fixed(&out["raw"], 3).iter().step_by(4).skip(1).cloned().collect::<Vec<_>>(), ["0.828", "0.804", "0.785", "0.803"]);
    assert_eq!(fixed(&out["medians"], 4), ["0.8036", "0.8980", "0.9883", "1.3184"]);
    let total: f64 = out["medians"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).sum();
    assert_eq!(format!("{total:.4}"), "4.0082");
    assert_eq!(fixed(&out["indices"], 4), ["0.8019", "0.8961", "0.9862", "1.3157"]);
    assert_eq!(format!("{:.2}", out["coefficients"][0].as_f64().unwrap()), "1017.13");
    assert_eq!(format!("{:.3}", out["coefficients"][1].as_f64().unwrap()), "28.524");
    assert_eq!(fixed(&out["adjusted"], 1)[..2], ["1038.7", "1091.4"]);
    assert_eq!(fixed(&out["adjusted"], 1)[19], "1568.8");
    assert_eq!(format!("{:.2}", out["mape"].as_f64().unwrap()), "1.14");
    assert_eq!(format!("{:.1}", out["mad"].as_f64().unwrap()), "14.7");
    assert_eq!(format!("{:.0}", out["msd"].as_f64().unwrap()), "562");
    assert_eq!(fixed(&out["forecasts"], 1), ["1296.0", "1473.8", "1650.2", "2238.9"]);
    let out = fit("additive");
    assert_eq!(fixed(&out["indices"], 2), ["-269.83", "-135.77", "-13.08", "418.67"]);
    assert_eq!(format!("{:.2}", out["coefficients"][0].as_f64().unwrap()), "1020.44");
    assert_eq!(format!("{:.3}", out["coefficients"][1].as_f64().unwrap()), "28.648");
    assert_eq!(format!("{:.2}", out["mape"].as_f64().unwrap()), "2.62");
    assert_eq!(format!("{:.1}", out["mad"].as_f64().unwrap()), "33.1");
    assert_eq!(format!("{:.0}", out["msd"].as_f64().unwrap()), "2142");
}
