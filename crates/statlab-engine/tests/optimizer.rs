//! The response optimizer (Stat › Regression › Response optimizer) against the Learn article's
//! powder coating, to every digit it prints, and every case against
//! scripts/references/responseOptimizer.py, which finds each optimum by a search of its own (a
//! finer grid, SciPy's Nelder-Mead and Newton's method in mpmath at 50 digits).

use serde_json::Value;
use statlab_engine::run;

fn optimize(input: &Value) -> Result<Value, String> {
    run("stat.regression.optimizer", &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

fn references() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/response-optimizer.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn case(name: &str) -> Value {
    references()["cases"].as_array().unwrap().iter().find(|c| c["name"] == name).unwrap()["input"].clone()
}

fn near(a: &Value, b: f64, tolerance: f64, what: &str) {
    let a = a.as_f64().unwrap_or_else(|| panic!("{what}: {a}"));
    assert!((a - b).abs() <= tolerance * b.abs().max(1.0), "{what}: {a} against {b}");
}

fn printed(a: &Value, b: f64, decimals: i32, what: &str) {
    let a = a.as_f64().unwrap_or_else(|| panic!("{what}: {a}"));
    assert!((a - b).abs() <= 0.5 * 10f64.powi(-decimals), "{what}: {a} against {b}");
}

#[test]
fn the_learn_articles_coating() {
    // Thickness on its 25 µm target and adhesion as high as the thickness allows.
    let out = optimize(&case("coating")).unwrap();
    printed(&out["composite"], 0.840, 3, "D");
    printed(&out["responses"][0]["fit"], 25.00, 2, "thickness");
    printed(&out["responses"][0]["desirability"], 1.000, 3, "d thickness");
    printed(&out["responses"][1]["fit"], 10.82, 2, "adhesion");
    printed(&out["responses"][1]["desirability"], 0.706, 3, "d adhesion");
    printed(&out["settings"][0], 185.3, 1, "temperature");
    printed(&out["settings"][1], 15.5, 1, "time");
    assert_eq!(out["unique"], true);
    // Twice the importance on adhesion: the thickness stays at its target's corner, so the
    // settings do not move; only D does.
    let twice = optimize(&case("coating, adhesion twice as important")).unwrap();
    printed(&twice["settings"][0], 185.3, 1, "temperature");
    printed(&twice["settings"][1], 15.5, 1, "time");
    printed(&twice["composite"], 0.793, 3, "D");
    // Adhesion alone: 11.32 MPa at the end of the time's range.
    let alone = optimize(&case("coating, adhesion alone")).unwrap();
    printed(&alone["responses"][0]["fit"], 11.32, 2, "adhesion");
    printed(&alone["settings"][0], 196.7, 1, "temperature");
    assert_eq!(alone["settings"][1], 20.0);
}

#[test]
fn every_reference_case() {
    for case in references()["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let out = optimize(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        let e = &case["expected"];
        let what = |s: &str| format!("{name}: {s}");
        assert_eq!(out["met"], e["met"], "{}", what("met"));
        near(&out["composite"], e["composite"].as_f64().unwrap(), 1e-12, &what("D"));
        if e["met"] == false {
            continue;
        }
        assert_eq!(out["unique"], e["unique"], "{}", what("unique"));
        assert_eq!(out["levels"], e["levels"], "{}", what("levels"));
        if let Some(settings) = e["settings"].as_array() {
            for (j, x) in settings.iter().enumerate() {
                near(&out["settings"][j], x.as_f64().unwrap(), 1e-10, &what("setting"));
            }
        }
        for (i, r) in e["responses"].as_array().unwrap().iter().enumerate() {
            let got = &out["responses"][i];
            assert_eq!(got["n"], r["n"], "{}", what("n"));
            near(&got["desirability"], r["desirability"].as_f64().unwrap(), 1e-11, &what("d"));
            for key in ["s", "rSquared", "rSquaredAdj", "rSquaredPred"] {
                if let Some(v) = r[key].as_f64() {
                    near(&got[key], v, 1e-12, &what(key));
                }
            }
            // The fits and their intervals where the settings are the only best ones; where many
            // settings give the same D, the fit is the engine's own.
            if e["unique"] == true {
                let scale = r["s"].as_f64().unwrap().max(r["fit"].as_f64().unwrap().abs());
                for key in ["fit", "se", "lower", "upper", "piLower", "piUpper"] {
                    let v = r[key].as_f64().unwrap();
                    let g = got[key].as_f64().unwrap_or_else(|| panic!("{}", what(key)));
                    assert!((g - v).abs() <= 1e-10 * scale, "{}: {g} against {v}", what(key));
                }
            }
        }
    }
}

#[test]
fn the_curves_and_levels_meet_at_the_solution() {
    let out = optimize(&case("nozzle and pressure")).unwrap();
    let curve = &out["curves"][0];
    assert_eq!(curve["xs"].as_array().unwrap().len(), 41);
    assert_eq!(curve["xs"][0], 2.0);
    assert_eq!(curve["xs"][40], 6.0);
    // No point of the curve is above the solution's D, nor any level of the nozzle.
    let best = out["composite"].as_f64().unwrap();
    assert!(curve["composite"].as_array().unwrap().iter().all(|d| d.as_f64().unwrap() <= best + 1e-12));
    let levels = out["categories"][0]["composite"].as_array().unwrap();
    assert_eq!(levels.len(), 2);
    near(&levels[out["levels"][0].as_u64().unwrap() as usize], best, 1e-12, "D at the chosen nozzle");
}

#[test]
fn refuses_what_it_cannot_optimize() {
    let mut input = case("coating");
    input["responses"][0]["lower"] = 26.0.into();
    assert!(optimize(&input).unwrap_err().contains("limits in order"));
    let mut input = case("coating");
    input["responses"][1]["weight"] = 20.0.into();
    assert!(optimize(&input).unwrap_err().contains("0.1 to 10"));
    let mut input = case("coating");
    input["responses"] = Value::Array(Vec::new());
    assert!(optimize(&input).unwrap_err().contains("at least one response"));
    let mut input = case("coating");
    input["continuous"][1] = vec![15.0; 12].into();
    assert!(optimize(&input).unwrap_err().contains("at least two values"));
}

/// x from 0 to 1 in tenths, and a response near 100x with a little scatter.
fn steep(shift: f64) -> (Vec<f64>, Vec<f64>) {
    let x: Vec<f64> = (0..=10).map(|i| i as f64 / 10.0).collect();
    let y = x.iter().enumerate().map(|(i, x)| 100.0 * x + shift + [0.3, -0.2, 0.1, -0.4, 0.2][i % 5]).collect();
    (x, y)
}

#[test]
fn finds_a_goal_met_only_between_the_grids_points() {
    // A target band 0.1 wide on a response that climbs 1 between neighbors of the grid: no grid
    // point meets it, but a setting near x = 0.5037 does, exactly on target.
    let (x, y) = steep(0.0);
    let input = serde_json::json!({
        "continuous": [x], "categorical": [], "terms": [[0]],
        "responses": [{"y": y, "goal": "target", "lower": 50.32, "target": 50.37, "upper": 50.42}],
    });
    let out = optimize(&input).unwrap();
    assert_eq!(out["met"], true);
    near(&out["composite"], 1.0, 1e-12, "D");
    near(&out["responses"][0]["fit"], 50.37, 1e-12, "fit");
    // Two such bands on two predictors, each response steep in its own.
    let (mut x1, mut x2, mut y1, mut y2) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for i in 0..=10 {
        for j in 0..=10 {
            let wobble = [0.3, -0.2, 0.1, -0.4, 0.2][(i + 2 * j) % 5];
            x1.push(i as f64 / 10.0);
            x2.push(j as f64 / 10.0);
            y1.push(10.0 * i as f64 + wobble);
            y2.push(10.0 * j as f64 - wobble);
        }
    }
    let input = serde_json::json!({
        "continuous": [x1, x2], "categorical": [], "terms": [[0], [1]],
        "responses": [
            {"y": y1, "goal": "target", "lower": 50.32, "target": 50.37, "upper": 50.42},
            {"y": y2, "goal": "target", "lower": 30.92, "target": 30.97, "upper": 31.02},
        ],
    });
    let out = optimize(&input).unwrap();
    assert_eq!(out["met"], true, "{}", out["composite"]);
    near(&out["composite"], 1.0, 1e-12, "D of two bands");
}

#[test]
fn says_when_the_best_is_not_one_point() {
    // y = x² aimed at 0.25 is met in full at x = −0.5 and at x = 0.5.
    let x: Vec<f64> = (0..=20).map(|i| -1.0 + i as f64 / 10.0).collect();
    let y: Vec<f64> = x.iter().map(|x| x * x).collect();
    let input = serde_json::json!({
        "continuous": [x], "categorical": [], "terms": [[0], [0, 0]],
        "responses": [{"y": y, "goal": "target", "lower": 0.0, "target": 0.25, "upper": 1.0}],
    });
    let out = optimize(&input).unwrap();
    assert_eq!(out["met"], true);
    near(&out["composite"], 1.0, 1e-12, "D");
    near(&out["settings"][0].as_f64().unwrap().abs().into(), 0.5, 1e-10, "x");
    assert_eq!(out["unique"], false);
}

#[test]
fn refuses_a_predictor_in_no_term() {
    let mut input = case("oven and supplier");
    let terms: Vec<Value> = input["terms"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| !t.as_array().unwrap().iter().any(|f| f.as_u64() == Some(1)))
        .cloned()
        .collect();
    input["terms"] = terms.into();
    assert!(optimize(&input).unwrap_err().contains("in a term"), "{:?}", optimize(&input));
}
