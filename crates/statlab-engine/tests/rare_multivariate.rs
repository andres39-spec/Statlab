//! The G and T charts and the multivariate charts (P8c) against their reference files
//! (scripts/references/rareEvents.py and multivariateCharts.py) and the Learn articles' examples.

use serde_json::{Value, json};
use statlab_engine::multivariate::{MultivariateInput, mewma_arl, multivariate_chart};
use statlab_engine::rare_events::{RareEventInput, rare_event_chart};

fn reference(name: &str) -> Value {
    let path = format!("{}/../../src/analyses/references/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).expect("reference file")).expect("JSON")
}

fn close(a: f64, b: f64, rel: f64, what: &str) {
    assert!((a - b).abs() <= rel * a.abs().max(b.abs()).max(1e-300), "{what}: {a} against {b}");
}

fn rare_input(input: &Value) -> RareEventInput {
    let mut input = input.clone();
    input["tests"] = json!([[1, 1], [2, input.get("k2").cloned().unwrap_or(json!(9))]]);
    serde_json::from_value(input).expect("input")
}

#[test]
fn rare_events_hold_every_reference_case() {
    let refs = reference("rare-events.json");
    for case in refs["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().unwrap_or_default();
        let expected = &case["expected"];
        let out = rare_event_chart(&rare_input(&case["input"])).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        for (key, got) in [("lower", out.lower), ("center", out.center), ("upper", out.upper), ("mean", out.mean), ("tail", out.tail)] {
            close(got, expected[key].as_f64().unwrap(), 1e-12, &format!("{name}: {key}"));
        }
        for (key, got) in [("p", out.p), ("scale", out.scale), ("shape", out.shape)] {
            if let Some(want) = expected[key].as_f64() {
                close(got.unwrap(), want, 1e-12, &format!("{name}: {key}"));
            }
        }
        let tests = serde_json::to_value(&out.tests).unwrap();
        assert_eq!(tests, expected["tests"], "{name}: tests");
    }
}

#[test]
fn the_learn_articles_examples() {
    // The surgical-site infections: ḡ = 100.6, p̂ = 0.00984, CL 69.1, UCL 667.0, Test 2 at infection 29.
    let infections = [
        286.0, 86.0, 144.0, 128.0, 78.0, 8.0, 74.0, 82.0, 35.0, 28.0, 118.0, 21.0, 191.0, 208.0, 42.0, 10.0, 324.0, 12.0, 14.0, 123.0,
        25.0, 43.0, 38.0, 33.0, 11.0, 21.0, 51.0, 4.0, 30.0,
    ];
    let g = rare_event_chart(&rare_input(&json!({ "chart": "g", "values": infections, "baseline": 20 }))).unwrap();
    assert_eq!(format!("{:.5}", g.p.unwrap()), "0.00984");
    assert_eq!(format!("{:.1} {:.1} {}", g.center, g.upper, g.lower), "69.1 667.0 0");
    assert!(g.tests[0].points.is_empty());
    assert_eq!(g.tests[1].points, vec![28]);
    // The drill breakages: θ̂ = 42.25, UCL 279.2, CL 29.3, LCL 0.06; breakage 25 above the UCL.
    let breakages = [
        37.1, 46.3, 22.0, 3.4, 37.2, 71.4, 108.0, 52.8, 3.8, 11.9, 56.6, 17.9, 47.9, 32.3, 100.8, 4.1, 28.3, 87.3, 12.2, 63.7, 38.8, 45.0,
        214.4, 168.4, 588.8,
    ];
    let t = rare_event_chart(&rare_input(&json!({ "chart": "t", "distribution": "exponential", "values": breakages, "baseline": 20 })))
        .unwrap();
    assert_eq!(format!("{:.2} {:.1} {:.1} {:.2}", t.scale.unwrap(), t.upper, t.center, t.lower), "42.25 279.2 29.3 0.06");
    assert_eq!(t.tests[0].points, vec![24]);
    // The housing: part 27's T² 25.0 against the Phase II limit 21.62 at α = 0.00135, part 25's 5.33.
    let housing = mv(&reference("multivariate-charts.json")["cases"][0]["input"]);
    assert_eq!(format!("{:.2}", housing.limits[0]), "21.62");
    assert_eq!(format!("{:.2} {:.2}", housing.values[6].unwrap(), housing.values[4].unwrap()), "25.10 5.33");
    assert_eq!(housing.signals, vec![6]);
    // The journals: |S| 777.6 and 13,634; UCL 1521.0 × 3.5057 = 5332.
    let journals = mv(&reference("multivariate-charts.json")["cases"][3]["input"]);
    assert_eq!(format!("{:.1} {:.0}", journals.values[0].unwrap(), journals.values[1].unwrap()), "777.6 13634");
    assert_eq!(format!("{:.0} {:.2}", journals.limits[0], journals.center), "5332 1140.75");
    // The milk powder: MEWMA 1.08 and 1.84 at the first two samples, past h = 8.8 at sample 15.
    let milk = mv(&reference("multivariate-charts.json")["cases"][5]["input"]);
    assert_eq!(format!("{:.2} {:.2}", milk.values[0].unwrap(), milk.values[1].unwrap()), "1.08 1.84");
    assert_eq!(format!("{:.2}", milk.values[14].unwrap()), "10.60");
    assert_eq!(milk.signals, vec![14]);
}

fn mv(input: &Value) -> statlab_engine::multivariate::MultivariateOutput {
    let parsed: MultivariateInput = serde_json::from_value(input.clone()).expect("input");
    multivariate_chart(&parsed).unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn multivariate_charts_hold_every_reference_case() {
    let refs = reference("multivariate-charts.json");
    for case in refs["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().unwrap_or_default();
        let expected = &case["expected"];
        let out = mv(&case["input"]);
        // A subgroup's |S| from few more rows than variables is ill-conditioned: its Cholesky factor
        // keeps about κ·ε of its digits, near 1e-11 for five variables in subgroups of six.
        let tol = if name.contains("1e") || name.starts_with("Generalized") { 1e-10 } else { 1e-11 };
        let values: Vec<Option<f64>> = expected["values"].as_array().unwrap().iter().map(Value::as_f64).collect();
        assert_eq!(values.len(), out.values.len(), "{name}");
        for (i, (want, got)) in values.iter().zip(&out.values).enumerate() {
            match (want, got) {
                (Some(w), Some(g)) => close(*g, *w, tol, &format!("{name}: value {i}")),
                (None, None) => {}
                _ => panic!("{name}: value {i} missing on one side"),
            }
        }
        close(out.center, expected["center"].as_f64().unwrap(), 1e-11, &format!("{name}: center"));
        match case["input"]["chart"].as_str().unwrap() {
            "t-squared" => {
                for (i, want) in expected["limits"].as_array().unwrap().iter().enumerate() {
                    close(out.limits[i], want.as_f64().unwrap(), 1e-11, &format!("{name}: limit {i}"));
                }
            }
            "generalized-variance" => {
                close(out.limits[0], expected["upper"].as_f64().unwrap(), 1e-11, &format!("{name}: upper"));
                close(out.lower, expected["lower"].as_f64().unwrap(), 1e-11, &format!("{name}: lower"));
                close(out.b2.unwrap(), expected["b2"].as_f64().unwrap(), 1e-15, &format!("{name}: b2"));
            }
            _ => close(out.h.unwrap(), expected["h"].as_f64().unwrap(), 1e-11, &format!("{name}: h")),
        }
        let signals: Vec<usize> = expected["signals"].as_array().unwrap().iter().map(|s| s.as_u64().unwrap() as usize).collect();
        assert_eq!(out.signals, signals, "{name}: signals");
    }
}

#[test]
fn the_mewma_run_length_matches_the_published_value() {
    // Lowry et al. (1992) and Prabhu and Runger (1997): p = 2, λ = 0.1, h = 8.64 gives about 200.
    let arl = mewma_arl(8.64, 2, 0.1);
    assert!((arl - 200.544318969680).abs() < 1e-9, "{arl}");
}

#[test]
fn refusals() {
    let bad = [
        json!({ "chart": "g", "values": [3.0, -1.0, 4.0] }),
        json!({ "chart": "g", "values": [0.0, 0.0, 0.0] }),
        json!({ "chart": "t", "values": [2.0, 2.0, 2.0] }),
        json!({ "chart": "t", "values": [2.0, 0.0, 5.0] }),
        json!({ "chart": "t", "values": [2.0, 3.0], "shape": 1.5 }),
        json!({ "chart": "g", "values": [5.0] }),
    ];
    for input in bad {
        assert!(rare_event_chart(&rare_input(&input)).is_err(), "{input}");
    }
    let tied = json!({ "chart": "t-squared", "variables": [[1.0, 2.0, 3.0, 4.0, 5.0], [2.0, 4.0, 6.0, 8.0, 10.0]] });
    assert!(multivariate_chart(&serde_json::from_value(tied).unwrap()).is_err());
    let small = json!({ "chart": "generalized-variance", "variables": [[1.0, 2.0, 3.0, 4.0], [2.0, 1.0, 6.0, 3.0]], "size": 2 });
    assert!(multivariate_chart(&serde_json::from_value(small).unwrap()).is_err());
}

#[test]
fn each_command_runs_its_own_chart() {
    // The control charts' generic route must not take these five.
    let g = json!({ "chart": "g", "values": [10.0, 3.0, 7.0, 12.0] });
    let out: Value = serde_json::from_str(&statlab_engine::run("stat.control-charts.rare-events.g", &g.to_string()).unwrap()).unwrap();
    assert_eq!(out["chart"], "g");
    assert!(statlab_engine::run("stat.control-charts.rare-events.t", &g.to_string()).is_err());
    let housing = reference("multivariate-charts.json")["cases"][0]["input"].clone();
    let out: Value =
        serde_json::from_str(&statlab_engine::run("stat.control-charts.multivariate.t-squared", &housing.to_string()).unwrap()).unwrap();
    assert_eq!(out["signals"], json!([6]));
    assert!(statlab_engine::run("stat.control-charts.multivariate.mewma", &housing.to_string()).is_err());
}
