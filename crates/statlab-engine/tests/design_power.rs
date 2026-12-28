//! Power and sample size for 2-level factorial and Plackett-Burman designs against the reference
//! values of scripts/references/designPower.py (mpmath to 30 digits), to 12 significant digits:
//! replicates, runs and degrees of freedom exactly, effects and powers to 1e-12 of their value;
//! and the Learn articles' tables to the digits they print.

use serde_json::{Value, json};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/design-power.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn run(input: &Value) -> Value {
    let output = statlab_engine::run("stat.power.factorial", &input.to_string()).unwrap();
    serde_json::from_str(&output).unwrap()
}

fn refuses(input: Value) -> String {
    statlab_engine::run("stat.power.plackett-burman", &input.to_string()).unwrap_err().to_string()
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    if expected == 0.0 { actual.abs() < 1e-300 } else { (actual - expected).abs() <= tolerance * expected.abs() }
}

#[test]
fn every_reference_case_agrees_to_12_digits() {
    let references = references();
    for case in references["cases"].as_array().unwrap() {
        let label = case["label"].as_str().unwrap();
        let output = run(&case["input"]);
        let (rows, expected) = (output["rows"].as_array().unwrap(), case["rows"].as_array().unwrap());
        assert_eq!(rows.len(), expected.len(), "{label}");
        for (index, (row, want)) in rows.iter().zip(expected).enumerate() {
            for key in ["replicates", "runs", "df", "target"] {
                assert_eq!(row[key].as_f64(), want[key].as_f64(), "{label}[{index}].{key}");
            }
            for key in ["effect", "power"] {
                match (row[key].as_f64(), want[key].as_f64()) {
                    (Some(a), Some(e)) => assert!(close(a, e, 1e-12), "{label}[{index}].{key}: {a} against {e}"),
                    (a, e) => assert_eq!(a, e, "{label}[{index}].{key}"),
                }
            }
        }
    }
}

/// The powers at these replicates and effects, rounded to three decimals.
fn powers(corners: f64, terms: f64, centers: f64, replicates: f64, effects: &[f64]) -> Vec<Option<f64>> {
    let output = run(&json!({
        "corners": corners, "terms": terms, "centers": centers, "replicates": [replicates], "effects": effects, "powers": [],
        "sigma": 1, "alpha": 0.05,
    }));
    output["rows"].as_array().unwrap().iter().map(|row| row["power"].as_f64().map(|p| (p * 1000.0).round() / 1000.0)).collect()
}

#[test]
fn reproduces_the_factorial_articles_table() {
    // A 2³ with its main effects and two-factor interactions: 6 terms, at Δ/σ = 1, 1.5, 2 and 3.
    let grid = [1.0, 1.5, 2.0, 3.0];
    let some = |values: [f64; 4]| values.map(Some).to_vec();
    assert_eq!(powers(8.0, 6.0, 0.0, 1.0, &grid), some([0.093, 0.133, 0.176, 0.261]));
    assert_eq!(powers(8.0, 6.0, 4.0, 1.0, &grid), some([0.195, 0.369, 0.572, 0.880]));
    assert_eq!(powers(8.0, 6.0, 0.0, 2.0, &grid), some([0.431, 0.761, 0.944, 1.000]));
    assert_eq!(powers(8.0, 6.0, 0.0, 3.0, &grid), some([0.637, 0.933, 0.996, 1.000]));
    assert_eq!(powers(8.0, 6.0, 0.0, 4.0, &grid), some([0.776, 0.983, 1.000, 1.000]));
    // Its FAQ: a 2⁴ in 16 runs with 10 terms, 0.672 at 1.5σ.
    assert_eq!(powers(16.0, 10.0, 0.0, 1.0, &[1.5]), [Some(0.672)]);
    // For 80% power: 2 replicates at 2σ, 3 at 1.5σ and 5 at 1σ.
    let output =
        run(&json!({"corners": 8, "terms": 6, "replicates": [], "effects": [2, 1.5, 1], "powers": [0.8], "sigma": 1, "alpha": 0.05}));
    assert_eq!(output["solve"], "replicates");
    let found: Vec<f64> = output["rows"].as_array().unwrap().iter().map(|row| row["replicates"].as_f64().unwrap()).collect();
    assert_eq!(found, [2.0, 3.0, 5.0]);
    // Its worked example: 2 replicates and 3 center points, 19 runs, 11 degrees of freedom, 78%.
    let output =
        run(&json!({"corners": 8, "terms": 6, "centers": 3, "replicates": [2], "effects": [6], "powers": [], "sigma": 4, "alpha": 0.05}));
    let row = &output["rows"][0];
    assert_eq!((row["runs"].as_f64(), row["df"].as_f64()), (Some(19.0), Some(11.0)));
    assert_eq!((row["power"].as_f64().unwrap() * 100.0).round(), 78.0);
}

#[test]
fn reproduces_the_plackett_burman_articles_table() {
    let grid = [1.5, 2.0, 3.0];
    assert_eq!(powers(12.0, 5.0, 0.0, 1.0, &grid), [Some(0.585), Some(0.821), Some(0.989)]);
    assert_eq!(powers(12.0, 7.0, 0.0, 1.0, &grid), [Some(0.506), Some(0.737), Some(0.966)]);
    assert_eq!(powers(12.0, 9.0, 0.0, 1.0, &grid), [Some(0.316), Some(0.471), Some(0.745)]);
    // Eleven factors in 12 runs leave nothing for the error: no test.
    assert_eq!(powers(12.0, 11.0, 0.0, 1.0, &grid), [None, None, None]);
    assert_eq!(powers(12.0, 11.0, 4.0, 1.0, &grid), [Some(0.432), Some(0.644), Some(0.917)]);
    // The coating line: 7 factors, σ = 2 µm, effects of 4 and 3 µm.
    assert_eq!(powers(20.0, 7.0, 0.0, 1.0, &[2.0, 1.5]), [Some(0.983), Some(0.868)]);
    assert_eq!(powers(12.0, 7.0, 4.0, 1.0, &[2.0, 1.5]), [Some(0.842), Some(0.608)]);
}

#[test]
fn blocks_and_the_center_term_take_their_degrees_of_freedom() {
    let base =
        json!({"corners": 16, "terms": 10, "centers": 2, "replicates": [3], "effects": [1], "powers": [], "sigma": 1, "alpha": 0.05});
    let row = |extra: Value| {
        let mut input = base.clone();
        for (key, value) in extra.as_object().unwrap() {
            input[key] = value.clone();
        }
        run(&input)["rows"][0].clone()
    };
    // 48 corner runs and 2 center points: 50 runs less 10 terms, the center term and the constant.
    let plain = row(json!({}));
    assert_eq!((plain["runs"].as_f64(), plain["df"].as_f64()), (Some(50.0), Some(38.0)));
    // Each replicate a block: 2 center points in each, 54 runs, and 2 more terms.
    let blocked = row(json!({"blocks": true}));
    assert_eq!((blocked["runs"].as_f64(), blocked["df"].as_f64()), (Some(54.0), Some(40.0)));
    let open = row(json!({"curvature": false}));
    assert_eq!(open["df"].as_f64(), Some(39.0));
    // The center points add degrees of freedom only: the power rises a little, not as a replicate.
    assert!(open["power"].as_f64() > plain["power"].as_f64());
}

#[test]
fn effects_and_replicates_out_of_reach() {
    // A target at or below α is reached by no effect; neither is any with no degrees of freedom.
    let output =
        run(&json!({"corners": 8, "terms": 7, "replicates": [1, 2], "effects": [], "powers": [0.03, 0.6], "sigma": 1, "alpha": 0.05}));
    let effects: Vec<Option<f64>> = output["rows"].as_array().unwrap().iter().map(|row| row["effect"].as_f64()).collect();
    assert_eq!(effects[..3], [None, None, None]);
    assert!(effects[3].is_some_and(|e| e > 0.0));
    // A curve is drawn only where there is a test.
    assert_eq!(output["curves"].as_array().unwrap().len(), 1);
    // An effect too small for a million replicates.
    let output = run(&json!({"corners": 4, "terms": 2, "replicates": [], "effects": [1e-6], "powers": [0.99], "sigma": 1, "alpha": 0.05}));
    assert_eq!(output["rows"][0]["replicates"], Value::Null);
    assert_eq!(output["rows"][0]["power"], Value::Null);
}

#[test]
fn refuses_what_it_cannot_use() {
    let ok = json!({"corners": 12, "terms": 7, "replicates": [1], "effects": [2], "powers": [], "sigma": 1, "alpha": 0.05});
    let with = |key: &str, value: Value| {
        let mut input = ok.clone();
        input[key] = value;
        refuses(input)
    };
    assert_eq!(with("corners", json!(1.5)), "The corner points must be a whole number from 2 to 1,000,000.");
    assert_eq!(with("terms", json!(12)), "The model's terms must be a whole number from 1 to one less than the corner points.");
    assert_eq!(with("centers", json!(-1)), "The center points must be a whole number from 0 to 1,000,000.");
    assert_eq!(with("sigma", json!(0)), "The standard deviation must be above 0.");
    assert_eq!(with("alpha", json!(1)), "The significance level must be between 0 and 1.");
    assert_eq!(with("powers", json!([0.8])), "Give values for two of replicates, effects and power values, and leave the third empty.");
    assert_eq!(with("replicates", json!([0])), "Each number of replicates must be a whole number from 1 to 1,000,000.");
    assert_eq!(with("effects", json!([-1])), "Each effect must be above 0.");
    let mut input = ok.clone();
    input["replicates"] = json!([]);
    input["powers"] = json!([1]);
    assert_eq!(refuses(input), "Each power value must be between 0 and 1.");
}

/// A level far below anything used is answered, not taken as power 1: 1 − α/2 rounds to 1 below
/// 2.2e-16, which once gave no t quantile and a NaN that `min` turned into 1 (the gate review).
#[test]
fn tiny_levels_give_tiny_powers() {
    let at = |alpha: f64| {
        let out = run(&json!({ "corners": 16, "terms": 5, "centers": 0, "replicates": [2], "effects": [2], "powers": [],
            "sigma": 1, "alpha": alpha }));
        out["rows"][0]["power"].as_f64()
    };
    let p2 = at(2e-16).unwrap();
    assert!((p2 / 1.1089e-7 - 1.0).abs() < 1e-3, "{p2}");
    let p20 = at(1e-20).unwrap();
    assert!(p20 > 0.0 && p20 < 1e-10, "{p20}");
}
