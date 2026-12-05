//! Calc › Random data and Calc › Probability distributions through the engine's JSON, against
//! values v1's TypeScript (src/tools/probability.ts) gives for the same input. The wider check on
//! seeded random input is src/data/distributions.differential.test.ts.
//!
//! Numbers must agree to 12 significant digits, as in the differential tests: the two languages
//! compute the same formulas, but their exp, ln and pow may differ in the last bit.

use serde_json::{Value, json};
use statlab_engine::run;

fn call(command: &str, input: Value) -> Value {
    serde_json::from_str(&run(command, &input.to_string()).unwrap()).unwrap()
}

/// Whether two results are the same, numbers agreeing to 12 significant digits.
fn agrees(actual: &Value, expected: &Value) -> bool {
    match (actual, expected) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            a == b || (a - b).abs() <= 1e-12 * a.abs().max(b.abs())
        }
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| agrees(a, b)),
        _ => actual == expected,
    }
}

#[track_caller]
fn assert_agrees(actual: Value, expected: Value) {
    assert!(agrees(&actual, &expected), "{actual} does not agree with {expected}");
}

fn error(command: &str, input: Value) -> String {
    run(command, &input.to_string()).unwrap_err().to_string()
}

#[test]
fn agrees_only_to_twelve_digits() {
    assert!(agrees(&json!([1.0, 0.33093633846922327]), &json!([1, 0.3309363384692233])));
    assert!(!agrees(&json!([0.33093633846]), &json!([0.3309363384692233])));
    assert!(!agrees(&json!([1, 2]), &json!([1])));
    assert!(!agrees(&json!([null]), &json!([0])));
}

#[test]
fn draws_the_typescripts_values_column_by_column() {
    let normal = json!({ "distribution": "normal", "parameters": [10, 2], "seed": 2026, "rows": 2, "columns": 2 });
    assert_agrees(call("calc.random", normal), json!([[6.6036367731438315, 8.037386668662553], [11.54955548759576, 7.245628879877846]]));
    let poisson = json!({ "distribution": "poisson", "parameters": [3.5], "seed": 7, "rows": 3, "columns": 2 });
    assert_agrees(call("calc.random", poisson), json!([[2.0, 3.0, 4.0], [3.0, 5.0, 4.0]]));
}

#[test]
fn gives_nothing_for_parameters_out_of_range() {
    let binomial = json!({ "distribution": "binomial", "parameters": [10, 1.5], "seed": 7, "rows": 3, "columns": 2 });
    assert_agrees(call("calc.random", binomial), Value::Null);
}

#[test]
fn makes_empty_columns_and_no_columns() {
    let input = |rows: usize, columns: usize| json!({ "distribution": "uniform", "parameters": [0, 1], "seed": 1, "rows": rows, "columns": columns });
    assert_agrees(call("calc.random", input(0, 3)), json!([[], [], []]));
    assert_agrees(call("calc.random", input(5, 0)), json!([]));
}

#[test]
fn refuses_what_the_dialog_never_sends() {
    let input = |distribution: &str, parameters: Value, seed: f64, rows: usize| json!({ "distribution": distribution, "parameters": parameters, "seed": seed, "rows": rows, "columns": 1 });
    assert_eq!(error("calc.random", input("cauchy", json!([0, 1]), 1.0, 1)), "There is no distribution named cauchy.");
    assert_eq!(error("calc.random", input("normal", json!([0]), 1.0, 1)), "The normal distribution takes 2 parameters, not 1.");
    for seed in [0.0, 1.5, 4_294_967_296.0] {
        assert_eq!(
            error("calc.random", input("normal", json!([0, 1]), seed, 1)),
            "The seed must be a whole number from 1 to 4,294,967,295."
        );
    }
    assert_eq!(error("calc.random", input("normal", json!([0, 1]), 1.0, 1_000_001)), "At most 1000000 values can be made in one go.");
    let overflow = json!({ "distribution": "normal", "parameters": [0, 1], "seed": 1, "rows": usize::MAX, "columns": 2 });
    assert_eq!(error("calc.random", overflow), "At most 1000000 values can be made in one go.");
    // No rows in billions of columns would still be billions of empty columns.
    let empty = json!({ "distribution": "normal", "parameters": [0, 1], "seed": 1, "rows": 0, "columns": 4_294_967_295_u64 });
    assert_eq!(error("calc.random", empty), "At most 1000000 values can be made in one go.");
}

#[test]
fn applies_each_function_and_leaves_out_what_has_no_value() {
    let weibull = |mode: &str| json!({ "mode": mode, "distribution": "weibull", "parameters": [1.5, 2, 0], "x": [0.05, 0.5, 2, -1] });
    assert_agrees(call("calc.distributions", weibull("pdf")), json!([0.11811758748534971, 0.3309363384692233, 0.27590958087858175, 0.0]));
    assert_agrees(call("calc.distributions", weibull("cdf")), json!([0.003945044858918577, 0.1175030974154046, 0.6321205588285577, 0.0]));
    assert_agrees(call("calc.distributions", weibull("inv")), json!([0.2761025331125684, 1.5664395375493028, null, null]));
    // The arcsine density is infinite at both ends.
    let beta = json!({ "mode": "pdf", "distribution": "beta", "parameters": [0.5, 0.5], "x": [0, 1] });
    assert_agrees(call("calc.distributions", beta), json!([null, null]));
}

#[test]
fn refuses_a_function_it_does_not_have() {
    let input = json!({ "mode": "hazard", "distribution": "normal", "parameters": [0, 1], "x": [0] });
    assert!(error("calc.distributions", input).starts_with("The input is not what this command takes"));
}
