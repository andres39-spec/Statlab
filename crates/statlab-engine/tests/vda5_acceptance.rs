//! The VDA 5 study and the acceptance control chart (P8f), held to scripts/references/vda5Acceptance.py
//! (mpmath at 40 digits): the Learn articles' micrometer and rivet heads, every option and the edges.

use serde_json::{Value, json};
use statlab_engine::acceptance_chart::{AcceptanceChartInput, acceptance_chart};
use statlab_engine::vda5::{Vda5Input, vda5};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/vda5-acceptance.json")).unwrap();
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
            let mut gap = (have - want).abs() / want.abs().max(1e-300);
            // The fraction beyond a limit, Φ((LSL − x̄)/σ), takes the cancelling difference LSL − x̄
            // from the mean in doubles, and the tail multiplies its rounding by about z².
            if path.starts_with(".beyond") {
                gap /= 1e3;
            }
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
    if case["command"] == "vda5" {
        let input: Vda5Input = serde_json::from_value(case["input"].clone()).unwrap();
        vda5(&input).unwrap()
    } else {
        let input: AcceptanceChartInput = serde_json::from_value(case["input"].clone()).unwrap();
        acceptance_chart(&input).unwrap()
    }
}

#[test]
fn every_case_agrees_with_the_reference() {
    let cases = cases();
    assert!(cases.len() >= 19);
    for case in &cases {
        let got = run(case);
        let mut out = (0.0, String::new());
        worst("", &got, &case["output"], &mut out);
        // The edges a billion off lose what the doubles' readings themselves carry; the rest are
        // a few units in the last place.
        let allowed = if case["name"].as_str().unwrap().contains("billion") { 1e-9 } else { 1e-13 };
        assert!(out.0 <= allowed, "{}: {}", case["name"], out.1);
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
    // The micrometer on 20.000 ± 0.020 mm, in µm: u_MS 1.044, U_MS 2.09, Q_MS 10.4%; u_MP 1.473,
    // U_MP 2.95, Q_MP 14.7%; the conformance zone 19.9829 to 20.0171 mm.
    let mic = find("The micrometer");
    assert_eq!(round(&mic["uMs"], 3), 1.044);
    assert_eq!(round(&mic["bigUMs"], 2), 2.09);
    assert_eq!(round(&json!(mic["qMs"].as_f64().unwrap() * 100.0), 1), 10.4);
    assert_eq!(round(&mic["uMp"], 3), 1.473);
    assert_eq!(round(&mic["bigUMp"], 2), 2.95);
    assert_eq!(round(&json!(mic["qMp"].as_f64().unwrap() * 100.0), 1), 14.7);
    assert_eq!(round(&json!(mic["conformance"]["lower"].as_f64().unwrap() / 1000.0), 4), 19.9829);
    assert_eq!(round(&json!(mic["conformance"]["upper"].as_f64().unwrap() / 1000.0), 4), 20.0171);
    assert_eq!(mic["msCapable"], true);
    assert_eq!(mic["mpCapable"], true);
    assert_eq!(round(&json!(mic["resolutionShare"].as_f64().unwrap() * 100.0), 1), 2.5);
    // Repeatability on parts counts in the process, and the resolution in neither stage.
    let used: Vec<(String, bool, bool)> = mic["components"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["name"].as_str().unwrap().to_owned(), c["usedMs"].as_bool().unwrap(), c["usedMp"].as_bool().unwrap()))
        .collect();
    assert!(used.contains(&("Resolution".to_owned(), false, false)));
    assert!(used.contains(&("Repeatability on the reference".to_owned(), true, false)));
    assert!(used.contains(&("Repeatability on parts".to_owned(), false, true)));

    // The rivet heads on 9.50 ± 0.20 mm, σ = 0.030 mm, p₁ 0.1%, α 0.05, p₂ 2%, β 0.10: n = 8 (7.97),
    // the APLs 9.6073 and 9.3927, the ACLs 9.6247 and 9.3753, hour 23 above with about 1.2% beyond.
    let riv = find("The rivet heads (the");
    assert_eq!(riv["rejectable"]["n"], json!(8.0));
    assert_eq!(round(&riv["rejectable"]["exact"], 2), 7.97);
    assert_eq!(round(&riv["uapl"], 4), 9.6073);
    assert_eq!(round(&riv["lapl"], 4), 9.3927);
    assert_eq!(round(&riv["upper"][0], 4), 9.6247);
    assert_eq!(round(&riv["lower"][0], 4), 9.3753);
    assert_eq!(round(&riv["rejectable"]["urpl"], 4), 9.6384);
    assert_eq!(riv["outside"], json!([22]));
    assert_eq!(round(&json!(riv["beyond"][22].as_f64().unwrap() * 100.0), 1), 1.2);
    assert_eq!(round(&riv["cp"], 2), 2.22);
}

#[test]
fn refuses_what_it_cannot_work_out() {
    let vda = |input: Value| vda5(&serde_json::from_value::<Vda5Input>(input).unwrap()).unwrap_err().to_string();
    let ms = json!([{ "name": "Calibration", "stage": "ms", "kind": "standard", "value": 1 }]);
    assert!(vda(json!({ "components": ms })).contains("tolerance"));
    assert!(vda(json!({ "components": ms, "lsl": 5, "usl": 4 })).contains("below"));
    assert!(
        vda(json!({ "components": [{ "name": "Air", "stage": "mp", "kind": "standard", "value": 1 }], "tolerance": 10 }))
            .contains("system")
    );
    assert!(
        vda(json!({ "components": [{ "name": "x", "stage": "ms", "kind": "guess", "value": 1 }], "tolerance": 10 })).contains("component")
    );
    assert!(
        vda(json!({ "components": [{ "name": "x", "stage": "ms", "kind": "standard", "value": -1 }], "tolerance": 10 }))
            .contains("0 or more")
    );
    assert!(vda(json!({ "components": ms, "tolerance": 10, "readings": [1.0, 2.0] })).contains("reference"));
    assert!(vda(json!({ "components": ms, "tolerance": 10, "readings": [1.0], "reference": 1.0 })).contains("two readings"));
    assert!(vda(json!({ "components": ms, "tolerance": 10, "qMsLimit": 1.5 })).contains("Q_MS"));

    let chart = |input: Value| acceptance_chart(&serde_json::from_value::<AcceptanceChartInput>(input).unwrap()).unwrap_err().to_string();
    let groups = json!([[1.0, 1.1, 0.9], [1.0, 1.2, 0.8]]);
    assert!(chart(json!({ "subgroups": groups, "p1": 0.001, "alpha": 0.05 })).contains("specification limit"));
    assert!(chart(json!({ "subgroups": groups, "lsl": 2, "usl": 1, "p1": 0.001, "alpha": 0.05 })).contains("below"));
    assert!(chart(json!({ "subgroups": groups, "lsl": 0, "usl": 2, "p1": 0.6, "alpha": 0.05 })).contains("between 0 and 0.5"));
    assert!(chart(json!({ "subgroups": groups, "lsl": 0, "usl": 2, "p1": 0.01, "alpha": 0.05, "p2": 0.005 })).contains("rejectable"));
    assert!(chart(json!({ "subgroups": groups, "lsl": 0.9, "usl": 1.1, "p1": 0.001, "alpha": 0.05 })).contains("capable"));
    assert!(
        chart(json!({ "subgroups": [[1.0, 1.0], [2.0, 2.0]], "lsl": 0, "usl": 3, "p1": 0.001, "alpha": 0.05 })).contains("no variation")
    );
    assert!(chart(json!({ "subgroups": [[1.0], [null]], "lsl": 0, "usl": 3, "p1": 0.001, "alpha": 0.05 })).contains("moving ranges"));
    assert!(chart(json!({ "subgroups": [[null]], "lsl": 0, "usl": 3, "p1": 0.001, "alpha": 0.05, "sigma": 1 })).contains("at least one"));
}
