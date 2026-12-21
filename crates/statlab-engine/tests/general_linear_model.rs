//! The general linear model (Stat › ANOVA › General linear model) against Montgomery's worked
//! examples (Design and Analysis of Experiments, 8th ed.): the battery life by material and
//! temperature (Example 5.1, Table 5.1) and the fiber strength by machine with the diameter as a
//! covariate (section 15.3, Table 15.10); the Learn article's brackets by oven and supplier with
//! the glass content as a covariate, to every digit it prints; every other case against
//! scripts/references/generalLinearModel.py (mpmath at 60 digits).

use serde_json::{Value, json};
use statlab_engine::run;

fn glm(input: &Value) -> Result<Value, String> {
    run("stat.anova.glm", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

fn close(a: &Value, b: f64, digits: f64, what: &str) {
    let a = a.as_f64().unwrap_or_else(|| panic!("{what}: {a}"));
    assert!((a - b).abs() <= 0.5 * 10f64.powf(-digits), "{what}: {a} against {b}");
}

fn battery() -> Value {
    // Material 1 to 3 by temperature 15, 70 and 125 °F, four batteries each.
    let life = [
        [[130, 155, 74, 180], [34, 40, 80, 75], [20, 70, 82, 58]],
        [[150, 188, 159, 126], [136, 122, 106, 115], [25, 70, 58, 45]],
        [[138, 110, 168, 160], [174, 120, 150, 139], [96, 82, 60, 104]],
    ];
    let (mut y, mut material, mut temperature) = (Vec::new(), Vec::new(), Vec::new());
    for (m, temps) in life.iter().enumerate() {
        for (t, values) in temps.iter().enumerate() {
            for &v in values {
                y.push(v as f64);
                material.push(m);
                temperature.push(t);
            }
        }
    }
    json!({
        "y": y,
        "categorical": [
            {"levels": ["1", "2", "3"], "codes": material},
            {"levels": ["15", "70", "125"], "codes": temperature},
        ],
        "terms": [[0], [1], [0, 1]],
        "means": true,
        "comparisons": true,
    })
}

#[test]
fn battery_life_by_material_and_temperature() {
    let out = glm(&battery()).unwrap();
    // Table 5.5: the sums of squares, balanced, so sequential and adjusted agree.
    for (i, (ss, f)) in [(10683.72, 7.91), (39118.72, 28.97), (9613.78, 3.56)].into_iter().enumerate() {
        close(&out["terms"][i]["ss"], ss, 2.0, "adjusted SS");
        close(&out["sequential"][i]["ss"], ss, 2.0, "sequential SS");
        close(&out["terms"][i]["f"], f, 2.0, "F");
    }
    close(&out["error"]["ss"], 18230.75, 2.0, "error SS");
    close(&out["total"]["ss"], 77646.97, 2.0, "total SS");
    close(&out["error"]["df"], 27.0, 9.0, "error DF");
    // The material means (Example 5.1) and the cell means at 70 °F (Figure 5.9).
    let means = &out["means"][0]["means"];
    for (i, m) in [83.1667, 108.3333, 125.0833].into_iter().enumerate() {
        close(&means[i]["mean"], m, 4.0, "material mean");
    }
    let cells = &out["means"][2]["means"];
    for (i, m) in [57.25, 119.75, 145.75].into_iter().enumerate() {
        close(&cells[i * 3 + 1]["mean"], m, 2.0, "cell mean at 70");
    }
    // Every material mean's standard error is √(MSE/12).
    let mse = 18230.75 / 27.0;
    close(&means[0]["se"], (mse / 12.0f64).sqrt(), 9.0, "SE of a mean");
    // Tukey's comparisons of the materials: 3 against 1 apart at 5%, 2 sharing a letter with both.
    let tukey = &out["comparisons"][0];
    close(&tukey["pairs"][1]["diff"], 125.0833 - 83.1667, 3.0, "3 − 1");
    assert!(tukey["pairs"][1]["p"].as_f64().unwrap() < 0.05);
    assert!(tukey["pairs"][0]["p"].as_f64().unwrap() > 0.05);
    assert_eq!(tukey["grouping"], json!(["B", "AB", "A"]));
}

#[test]
fn fiber_strength_by_machine_with_diameter() {
    let y = [36, 41, 39, 42, 49, 40, 48, 39, 45, 44, 35, 37, 42, 34, 32];
    let x = [20, 25, 24, 25, 32, 22, 28, 22, 30, 28, 21, 23, 26, 21, 15];
    let machine: Vec<usize> = (0..15).map(|i| i / 5).collect();
    let input = json!({
        "y": y,
        "continuous": [x],
        "categorical": [{"levels": ["1", "2", "3"], "codes": machine}],
        "terms": [[0], [1]],
        "means": true,
        "comparisons": true,
    });
    let out = glm(&input).unwrap();
    // Table 15.13: the slope 0.954, SSE 27.99 on 11, the machines' adjusted SS 13.28, F 2.61.
    close(&out["coefficients"][1]["coef"], 0.954, 3.0, "slope");
    close(&out["error"]["ss"], 27.99, 2.0, "SSE");
    close(&out["terms"][1]["ss"], 13.28, 2.0, "machines' adjusted SS");
    close(&out["terms"][1]["f"], 2.61, 2.0, "F");
    close(&out["terms"][1]["p"], 0.118, 3.0, "p");
    // The adjusted means 40.38, 41.42 and 38.80.
    for (i, m) in [40.38, 41.42, 38.80].into_iter().enumerate() {
        close(&out["means"][0]["means"][i]["mean"], m, 2.0, "adjusted mean");
    }
    // Montgomery's sequential sums of squares: the diameter first, 305.13, then the machines.
    close(&out["sequential"][0]["ss"], 305.13, 2.0, "diameter's sequential SS");
}

#[test]
fn refuses_what_it_cannot_fit() {
    let mut input = battery();
    input["terms"] = json!([[0], [1], [0, 0]]);
    assert!(glm(&input).is_err());
    input["terms"] = json!([[0], [1], [0, 1]]);
    input["selection"] = json!({"method": "stepwise"});
    assert!(glm(&input).is_err());
}

fn references() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/general-linear-model.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Keys whose values are sums of squares, in the response's units squared.
const SQUARED: [&str; 1] = ["ss"];
/// Keys whose values are tests or chances, without units.
const PURE: [&str; 5] = ["t", "f", "p", "rSquared", "confidence"];

/// Every number the reference gives within 1e-10 of it (relative), or, near 0, of the response's
/// spread (its square for sums of squares); the reference's keys only, since it leaves out what
/// Fit regression model's tests already hold.
fn agree(rust: &Value, reference: &Value, path: &str, spread: f64, key: &str) {
    match (rust, reference) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            let floor = if SQUARED.contains(&key) {
                1e-12 * spread * spread
            } else if PURE.contains(&key) {
                1e-12
            } else {
                1e-12 * spread
            };
            assert!((a - b).abs() <= 1e-10 * b.abs() + floor, "{path}: Rust {a}, reference {b}");
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: length");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                agree(a, b, &format!("{path}[{i}]"), spread, key);
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            for (k, b) in b {
                let a = a.get(k).unwrap_or(&Value::Null);
                agree(a, b, &format!("{path}.{k}"), spread, k);
            }
        }
        _ => assert_eq!(rust, reference, "{path}"),
    }
}

#[test]
fn reproduce_the_reference_cases() {
    for case in references()["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let out = glm(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        let y: Vec<f64> = case["input"]["y"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let mean = y.iter().sum::<f64>() / y.len() as f64;
        let spread = y.iter().fold(0.0f64, |m, v| m.max((v - mean).abs()));
        agree(&out, &case["output"], name, spread, "");
    }
}

/// The Learn article's 18 brackets: oven, supplier, glass content (%) and flexural strength (MPa).
fn brackets(terms: Value) -> Value {
    let rows = [
        (0, 0, 30.0, 123.4),
        (0, 0, 25.4, 107.3),
        (0, 0, 28.4, 116.7),
        (0, 0, 27.4, 116.8),
        (0, 1, 28.5, 122.1),
        (0, 1, 28.8, 120.9),
        (0, 2, 29.5, 120.6),
        (0, 2, 31.3, 127.5),
        (0, 2, 30.6, 128.2),
        (1, 0, 31.3, 121.9),
        (1, 0, 28.2, 112.6),
        (1, 1, 28.6, 120.3),
        (1, 1, 28.7, 116.8),
        (1, 1, 28.3, 116.8),
        (1, 1, 27.9, 118.0),
        (1, 2, 31.1, 124.0),
        (1, 2, 32.0, 125.7),
        (1, 2, 31.3, 124.7),
    ];
    json!({
        "y": rows.iter().map(|r| r.3).collect::<Vec<_>>(),
        "continuous": [rows.iter().map(|r| r.2).collect::<Vec<_>>()],
        "categorical": [
            {"levels": ["1", "2"], "codes": rows.iter().map(|r| r.0).collect::<Vec<_>>()},
            {"levels": ["A", "B", "C"], "codes": rows.iter().map(|r| r.1).collect::<Vec<_>>()},
        ],
        "terms": terms,
        "means": true,
        "comparisons": true,
    })
}

#[test]
fn the_learn_articles_brackets() {
    // Glass content, oven and supplier (StatLab lists the covariate first).
    let out = glm(&brackets(json!([[0], [1], [2]]))).unwrap();
    for (i, (ss, f)) in [(202.20, 78.70), (49.51, 19.27), (41.47, 8.07)].into_iter().enumerate() {
        close(&out["terms"][i]["ss"], ss, 2.0, "adjusted SS");
        close(&out["terms"][i]["f"], f, 2.0, "F");
    }
    close(&out["terms"][1]["p"], 0.001, 3.0, "oven's p");
    close(&out["terms"][2]["p"], 0.005, 3.0, "supplier's p");
    close(&out["terms"][2]["ms"], 20.73, 2.0, "supplier's adjusted MS");
    close(&out["error"]["ss"], 33.40, 2.0, "error SS");
    close(&out["error"]["ms"], 2.569, 3.0, "error MS");
    close(&out["total"]["ss"], 475.54, 2.0, "total SS");
    close(&out["s"], 1.603, 3.0, "S");
    close(&(out["rSquared"].as_f64().unwrap() * 100.0).into(), 92.98, 2.0, "R²");
    close(&(out["rSquaredAdj"].as_f64().unwrap() * 100.0).into(), 90.82, 2.0, "R²(adj)");
    close(&out["coefficients"][1]["coef"], 3.047, 3.0, "glass content's coefficient");
    close(&out["coefficients"][1]["se"], 0.343, 3.0, "its SE");
    // Glass content's sequential SS, which comes first here, equals its adjusted one in the article's order.
    let ovens = &out["means"][0]["means"];
    for (i, (m, se)) in [(122.09, 0.57), (118.39, 0.57)].into_iter().enumerate() {
        close(&ovens[i]["mean"], m, 2.0, "oven's adjusted mean");
        close(&ovens[i]["se"], se, 2.0, "its SE");
    }
    let suppliers = &out["means"][1]["means"];
    for (i, (m, se)) in [(118.41, 0.71), (122.29, 0.75), (120.02, 0.87)].into_iter().enumerate() {
        close(&suppliers[i]["mean"], m, 2.0, "supplier's adjusted mean");
        close(&suppliers[i]["se"], se, 2.0, "its SE");
    }
    // The article's order, oven and supplier before the glass content: the sequential SS it prints;
    // and supplier first, which moves only oven's sequential SS.
    let out = glm(&brackets(json!([[1], [2], [0]]))).unwrap();
    // Oven's is exactly 0.405 (9·9/18 times the means' 0.3 squared), which the article rounds to 0.41.
    close(&out["sequential"][0]["ss"], 0.405, 9.0, "oven's sequential SS");
    for (i, ss) in [(1, 239.54), (2, 202.20)] {
        close(&out["sequential"][i]["ss"], ss, 2.0, "sequential SS");
    }
    let out = glm(&brackets(json!([[2], [1], [0]]))).unwrap();
    close(&out["sequential"][1]["ss"], 3.94, 2.0, "oven's sequential SS after supplier");
    close(&out["terms"][1]["ss"], 49.51, 2.0, "oven's adjusted SS, whatever the order");
    // The first model, with the oven by supplier interaction.
    let out = glm(&brackets(json!([[0], [1], [2], [1, 2]]))).unwrap();
    close(&out["terms"][3]["f"], 0.61, 2.0, "the interaction's F");
    close(&out["terms"][3]["p"], 0.562, 3.0, "the interaction's p");
}
