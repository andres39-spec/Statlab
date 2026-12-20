//! EMP crossed against the worked study Minitab 22.6's help prints (the MSA manual's GageData:
//! 10 parts, operators A, B and C, three trials each) and the reference values of
//! scripts/references/empCrossed.py (mpmath to 40 digits).

use serde_json::{Value, json};
use statlab_engine::run;

/// The help's GageData, rows A's parts 1 to 10 three times each, then B's, then C's.
const A: [f64; 30] = [
    0.29, 0.41, 0.64, -0.56, -0.68, -0.58, 1.34, 1.17, 1.27, 0.47, 0.5, 0.64, -0.8, -0.92, -0.84, 0.02, -0.11, -0.21, 0.59, 0.75, 0.66,
    -0.31, -0.2, -0.17, 2.26, 1.99, 2.01, -1.36, -1.25, -1.31,
];
const B: [f64; 30] = [
    0.08, 0.25, 0.07, -0.47, -1.22, -0.68, 1.19, 0.94, 1.34, 0.01, 1.03, 0.2, -0.56, -1.2, -1.28, -0.2, 0.22, 0.06, 0.47, 0.55, 0.83,
    -0.63, 0.08, -0.34, 1.8, 2.12, 2.19, -1.68, -1.62, -1.5,
];
const C: [f64; 30] = [
    0.04, -0.11, -0.15, -1.38, -1.13, -0.96, 0.88, 1.09, 0.67, 0.14, 0.2, 0.11, -1.46, -1.07, -1.45, -0.29, -0.67, -0.49, 0.02, 0.01, 0.21,
    -0.46, -0.56, -0.49, 1.77, 1.45, 1.87, -1.49, -1.77, -2.16,
];

fn gage_data() -> Value {
    let cells: Vec<Vec<Vec<f64>>> =
        (0..10).map(|i| [A, B, C].iter().map(|operator| operator[3 * i..3 * i + 3].to_vec()).collect()).collect();
    json!(cells)
}

fn emp(input: &Value) -> Result<Value, String> {
    run("stat.quality.gage.emp", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

fn printed(value: &Value, shown: f64, places: i32) {
    let value = value.as_f64().unwrap();
    assert!((value - shown).abs() <= 10f64.powi(-places) / 2.0 * (1.0 + 1e-9), "{value} against {shown}");
}

/// Every number the help prints for its ANOVA study.
#[test]
fn reproduce_the_helps_worked_study() {
    let out = emp(&json!({"cells": gage_data(), "method": "anova", "alpha": 0.05, "decision": 0.05, "increment": null})).unwrap();
    assert_eq!(out["interaction"], false);
    let c = &out["components"];
    let expected = [
        ("testRetest", 0.03997, 3.394, 0.19993),
        ("operator", 0.05146, 4.368, 0.22684),
        ("part", 1.08645, 92.238, 1.04233),
        ("total", 1.17788, 100.0, 1.08530),
    ];
    assert_eq!(c.as_array().unwrap().len(), 4);
    for (row, (source, variance, percent, stdev)) in c.as_array().unwrap().iter().zip(expected) {
        assert_eq!(row["source"], source);
        printed(&row["variance"], variance, 5);
        printed(&row["percent"], percent, 3);
        printed(&row["stdev"], stdev, 5);
    }
    printed(&out["testRetest"], 0.1999, 4);
    assert_eq!(out["df"], 78.0);
    printed(&out["probableError"], 0.1349, 4);
    let icc = out["intraclass"].as_array().unwrap();
    assert_eq!(icc.len(), 2);
    printed(&icc[0]["value"], 0.9645, 4);
    printed(&icc[1]["value"], 0.9224, 4);
    assert_eq!(icc[0]["class"], 1);
    assert_eq!(icc[1]["class"], 1);
    printed(&out["biasImpact"], 0.0421, 4);
    let r = &out["resolution"];
    printed(&r["lower"], 0.013485, 6);
    printed(&r["smallest"], 0.029668, 6);
    assert_eq!(r["increment"], 0.01);
    assert_eq!(r["given"], false);
    printed(&r["largest"], 0.296676, 6);
    assert_eq!(r["recommended"], 0.1);
    // The help's reading of its charts: operator B's range on part 4 above the limit, A's average
    // above the analysis of main effects' upper limit and C's below the lower, B's mean range above
    // the analysis of mean ranges' upper limit.
    let charts = &out["charts"];
    assert_eq!(charts["spread"], "range");
    let upper = charts["spreadUpper"].as_f64().unwrap();
    let above: Vec<(usize, usize)> =
        (0..3).flat_map(|j| (0..10).map(move |i| (j, i))).filter(|&(j, i)| charts["spreads"][j][i].as_f64().unwrap() > upper).collect();
    assert_eq!(above, vec![(1, 3)]);
    let means: Vec<f64> = charts["operatorMeans"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert!(means[0] > charts["anomeUpper"].as_f64().unwrap());
    assert!(means[2] < charts["anomeLower"].as_f64().unwrap());
    let ranges: Vec<f64> = charts["operatorSpreads"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert!(ranges[1] > charts["anomrUpper"].as_f64().unwrap(), "{ranges:?} {}", charts["anomrUpper"]);
}

/// The Learn article's durometer on five seals: three inspectors, two readings each, to the
/// digits its note on what StatLab prints gives.
#[test]
fn the_learn_articles_seals() {
    let rows = [
        [70.0, 66.0, 69.0, 68.0, 67.0, 68.0],
        [70.0, 71.0, 71.0, 75.0, 71.0, 71.0],
        [69.0, 69.0, 69.0, 70.0, 70.0, 69.0],
        [72.0, 71.0, 71.0, 73.0, 71.0, 70.0],
        [72.0, 73.0, 74.0, 72.0, 72.0, 73.0],
    ];
    let cells: Vec<Vec<Vec<f64>>> = rows.iter().map(|r| (0..3).map(|o| vec![r[2 * o], r[2 * o + 1]]).collect()).collect();
    let out = emp(&json!({"cells": cells, "method": "anova", "alpha": 0.05, "decision": 0.05, "increment": null})).unwrap();
    printed(&out["anova"][2]["P"], 0.916, 3);
    printed(&out["testRetest"], 1.131, 3);
    printed(&out["probableError"], 0.763, 3);
    printed(&out["intraclass"][1]["value"], 0.693, 3);
    printed(&out["intraclass"][0]["value"], 0.719, 3);
    assert_eq!(out["intraclass"][1]["class"], json!(2));
    printed(&(out["intraclass"][1]["attenuation"].as_f64().unwrap() * 100.0).into(), 16.8, 1);
    printed(&out["resolution"]["smallest"], 0.168, 3);
    printed(&out["resolution"]["largest"], 1.68, 2);
    assert_eq!(out["resolution"]["increment"], json!(1.0));
    printed(&out["charts"]["anomeLower"], 69.84, 2);
    printed(&out["charts"]["anomeUpper"], 71.30, 2);
    let means: Vec<f64> = out["charts"]["operatorMeans"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    for (mean, shown) in means.iter().zip([70.3, 71.2, 70.2]) {
        assert!((mean - shown).abs() < 1e-9, "{mean}");
    }
    let out = emp(&json!({"cells": cells, "method": "xbarR", "alpha": 0.05, "decision": 0.05, "increment": null})).unwrap();
    printed(&out["probableError"], 0.821, 3);
    printed(&out["intraclass"][1]["value"], 0.687, 3);
}

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/emp-crossed.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn agree(actual: &Value, expected: &Value, path: &str, tolerance: f64) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            assert!((a - e).abs() <= tolerance * e.abs().max(1e-300), "{path}: {a} against {e}");
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}");
            for (i, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{i}]"), tolerance);
            }
        }
        (Value::Object(_), Value::Object(e)) => {
            for (key, e) in e {
                agree(&actual[key], e, &format!("{path}.{key}"), tolerance);
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

/// Every case of scripts/references/empCrossed.py (mpmath to 40 digits): to 1e-12 for the ANOVA
/// method, and to 1e-11 for Xbar and R, whose d₂ and d₃ the engine and the script each work out
/// by their own quadratures to about 12 and 13 digits.
#[test]
fn reproduce_the_reference_cases() {
    let refs = references();
    let cases = refs["cases"].as_array().unwrap();
    assert!(cases.len() >= 10);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let tolerance = if case["input"]["method"] == "xbarR" { 1e-11 } else { 1e-12 };
        let mut input = case["input"].clone();
        if let Some(dataset) = input["cells"].as_str() {
            input["cells"] = refs["datasets"][dataset].clone();
        }
        let out = emp(&input).unwrap_or_else(|e| panic!("{name}: {e}"));
        agree(&out, &case["expected"], name, tolerance);
    }
}

#[test]
fn refuses_studies_it_cannot_analyse() {
    let base = json!({"cells": gage_data(), "method": "anova", "alpha": 0.05, "decision": 0.05, "increment": null});
    let mut one_operator = base.clone();
    one_operator["cells"] = json!([[[1.0, 1.1]], [[2.0, 2.2]], [[3.0, 2.9]]]);
    assert!(emp(&one_operator).unwrap_err().contains("at least 2 operators"));
    for decision in [0.0, 1.0, -0.1] {
        let mut wrong = base.clone();
        wrong["decision"] = json!(decision);
        assert!(emp(&wrong).unwrap_err().contains("false alarm"), "{decision}");
    }
    for increment in [0.0, -0.01] {
        let mut wrong = base.clone();
        wrong["increment"] = json!(increment);
        assert!(emp(&wrong).unwrap_err().contains("increment"), "{increment}");
    }
}

/// The help's study scaled by 2^±600 keeps every share and class, and its spreads scale with it.
#[test]
fn keeps_far_magnitudes() {
    let input = |factor: f64| {
        let cells: Vec<Vec<Vec<f64>>> = (0..10)
            .map(|i| [A, B, C].iter().map(|operator| operator[3 * i..3 * i + 3].iter().map(|y| y * factor).collect()).collect())
            .collect();
        json!({"cells": cells, "method": "anova", "alpha": 0.05, "decision": 0.05, "increment": null})
    };
    let base = emp(&input(1.0)).unwrap();
    for factor in [2f64.powi(600), 2f64.powi(-600)] {
        let out = emp(&input(factor)).unwrap();
        for (a, b) in out["components"].as_array().unwrap().iter().zip(base["components"].as_array().unwrap()) {
            assert!((a["percent"].as_f64().unwrap() / b["percent"].as_f64().unwrap() - 1.0).abs() < 1e-13, "{a} against {b}");
            assert!((a["stdev"].as_f64().unwrap() / (b["stdev"].as_f64().unwrap() * factor) - 1.0).abs() < 1e-13, "{a} against {b}");
        }
        for (a, b) in out["intraclass"].as_array().unwrap().iter().zip(base["intraclass"].as_array().unwrap()) {
            assert!((a["value"].as_f64().unwrap() - b["value"].as_f64().unwrap()).abs() < 1e-13);
            assert_eq!(a["class"], b["class"]);
        }
        let pe = out["probableError"].as_f64().unwrap() / (base["probableError"].as_f64().unwrap() * factor);
        assert!((pe - 1.0).abs() < 1e-13, "{pe}");
    }
}
