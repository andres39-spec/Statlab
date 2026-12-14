//! Values near 10¹⁵⁷ or 10⁻¹⁶⁹, whose squares or fourth powers overflow or fall into the
//! subnormals, give the results ordinary values give, scaled: the engine works them in units of a
//! power of two, which is exact, so each number of the output is the one for the unscaled data times
//! 2^(d·k), d its dimension (0 for a statistic or p-value, 1 for a mean or standard deviation, 2
//! for a sum of squares), rounded once where that leaves the doubles. Found by the P2d gate review:
//! ANOVA gave NaN at 10¹⁶⁰, Games-Howell's degrees of freedom overflowed at 10⁷⁸, and the test for
//! equal variances lost its kurtosis at 10⁸⁰.

use serde_json::{Value, json};
use statlab_core::pymath::ldexp;
use statlab_engine::run;

fn output(command: &str, input: &Value) -> Value {
    serde_json::from_str(&run(command, &input.to_string()).unwrap()).unwrap()
}

/// Every number of `input` times 2^shift.
fn scaled(input: &Value, shift: i32) -> Value {
    match input {
        Value::Number(n) => n.as_f64().map_or(input.clone(), |v| json!(ldexp(v, shift))),
        Value::Array(items) => Value::Array(items.iter().map(|item| scaled(item, shift)).collect()),
        Value::Object(fields) => Value::Object(fields.iter().map(|(key, item)| (key.clone(), scaled(item, shift))).collect()),
        _ => input.clone(),
    }
}

/// Each number of `actual` is the one of `base` times 2^(d·shift), d 0, 1 or 2 (a missing one stands
/// for a value past the doubles, as JSON writes infinity and NaN).
fn agree(actual: &Value, base: &Value, shift: i32, path: &str) {
    match (actual, base) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            assert!((0..=2).any(|d| ldexp(b, d * shift) == a), "{path}: {a} is not {b} times a power of 2^{shift}");
        }
        (Value::Null, Value::Number(b)) => {
            let b = b.as_f64().unwrap();
            assert!(!ldexp(b, 2 * shift).is_finite(), "{path}: missing where {b} scales to a double");
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                agree(a, b, shift, &format!("{path}[{i}]"));
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(a.len(), b.len(), "{path}");
            for (key, b) in b {
                agree(&a[key], b, shift, &format!("{path}.{key}"));
            }
        }
        _ => assert_eq!(actual, base, "{path}"),
    }
}

/// The command on its input and on the input's values scaled by 2^±520 and 2^−560.
fn holds(command: &str, input: Value, data: &str) {
    let base = output(command, &input);
    for shift in [520, -520, -560, 260, -270] {
        let mut moved = input.clone();
        moved[data] = scaled(&input[data], shift);
        agree(&output(command, &moved), &base, shift, &format!("{command} at 2^{shift}"));
    }
}

/// Montgomery's etch rates (Design and Analysis of Experiments, Table 3.1).
fn etch_rates() -> Value {
    json!([
        [575.0, 542.0, 530.0, 539.0, 570.0],
        [565.0, 593.0, 590.0, 579.0, 610.0],
        [600.0, 651.0, 610.0, 637.0, 629.0],
        [725.0, 700.0, 715.0, 685.0, 710.0]
    ])
}

fn uneven() -> Value {
    json!([[12.0, 15.5, 9.8, 14.1, 11.2, 16.3, 10.4], [12.9, 13.1, 12.6, 13.4, 12.8, 13.0, 13.2, 12.7], [20.5, 18.25, 22.0, 19.0]])
}

#[test]
fn one_way_anova_scales() {
    let tukey = json!({ "levels": etch_rates(), "equalVariances": true, "level": 0.95, "comparisons": ["tukey", "fisher"] });
    holds("stat.anova.one-way", tukey, "levels");
    let welch = json!({ "levels": uneven(), "equalVariances": false, "level": 0.95, "comparisons": ["games-howell"] });
    holds("stat.anova.one-way", welch, "levels");
}

#[test]
fn analysis_of_means_scales() {
    holds("stat.anova.means", json!({ "distribution": "normal", "alpha": 0.05, "levels": uneven() }), "levels");
    let cells = json!([[[1.0, 2.0], [3.0, 4.5]], [[2.5, 3.0], [6.0, 5.0]], [[1.5, 0.5], [4.0, 4.25]]]);
    holds("stat.anova.means", json!({ "distribution": "normal", "alpha": 0.01, "cells": cells }), "cells");
}

#[test]
fn test_for_equal_variances_scales() {
    for normal in [false, true] {
        holds("stat.anova.equal-variances", json!({ "levels": uneven(), "level": 0.95, "normal": normal }), "levels");
        holds("stat.anova.equal-variances", json!({ "levels": etch_rates(), "level": 0.9, "normal": normal }), "levels");
    }
}

#[test]
fn decimal_values_near_the_ends_give_numbers() {
    let at = |factor: f64| -> Value {
        json!(
            etch_rates()
                .as_array()
                .unwrap()
                .iter()
                .map(|level| level.as_array().unwrap().iter().map(|v| v.as_f64().unwrap() * factor).collect::<Vec<_>>())
                .collect::<Vec<_>>()
        )
    };
    for factor in [1e160, 1e200, 1e-170, 1e78, -1e-82] {
        let anova =
            output("stat.anova.one-way", &json!({ "levels": at(factor), "equalVariances": true, "level": 0.95, "comparisons": ["tukey"] }));
        let f = anova["anova"]["F"].as_f64().unwrap();
        assert!((f - 66.7971).abs() < 1e-3, "{factor}: F {f}");
        assert!(anova["S"].as_f64().unwrap().is_finite(), "{factor}");
        let gh = output(
            "stat.anova.one-way",
            &json!({ "levels": at(factor), "equalVariances": false, "level": 0.95, "comparisons": ["games-howell"] }),
        );
        assert!(gh["comparisons"][0]["pairs"][0]["DF"].as_f64().unwrap() > 7.0, "{factor}: {gh}");
        let ev = output("stat.anova.equal-variances", &json!({ "levels": at(factor), "level": 0.95, "normal": false }));
        assert!(ev["mc"]["p"].as_f64().is_some(), "{factor}: {ev}");
    }
}

/// `holds` for inputs whose data sit under several keys (a sample, a target, limits).
fn holds_all(command: &str, input: Value, keys: &[&str]) {
    let base = output(command, &input);
    for shift in [520, -520, -560, 260, -270] {
        let mut moved = input.clone();
        for key in keys {
            moved[*key] = scaled(&input[*key], shift);
        }
        agree(&output(command, &moved), &base, shift, &format!("{command} at 2^{shift}"));
    }
}

fn first() -> Value {
    json!([12.0, 15.5, 9.8, 14.1, 11.2, 16.3, 10.4])
}

fn second() -> Value {
    json!([12.9, 13.1, 12.6, 13.4, 12.8, 13.0, 13.2])
}

// Found by the P2 gate review: the t tests and the equivalence tests gave a standard deviation of 0
// at 1e-200 and none at 1e200.
#[test]
fn t_tests_scale() {
    for alternative in ["not-equal", "less", "greater"] {
        let one = json!({ "samples": [{ "values": first() }, { "values": second() }], "hypothesized": 0.0, "alternative": alternative, "level": 0.95 });
        holds("stat.basic.one-t", one, "samples");
        for pooled in [false, true] {
            let two = json!({ "first": { "values": first() }, "second": { "values": second() }, "hypothesized": 0.0, "alternative": alternative, "level": 0.9, "pooled": pooled });
            holds_all("stat.basic.two-t", two, &["first", "second"]);
        }
        let paired = json!({ "first": first(), "second": second(), "hypothesized": 0.0, "alternative": alternative, "level": 0.95 });
        holds_all("stat.basic.paired-t", paired, &["first", "second"]);
    }
}

#[test]
fn equivalence_tests_scale() {
    let one =
        json!({ "sample": { "values": first() }, "target": 12.0, "hypothesis": "between", "lower": -1.5, "upper": 2.0, "level": 0.95 });
    holds_all("stat.equivalence.one-sample", one, &["sample", "target", "lower", "upper"]);
    for pooled in [false, true] {
        let two = json!({ "test": { "values": first() }, "reference": { "values": second() }, "pooled": pooled, "hypothesis": "between", "lower": -1.0, "upper": 1.0, "level": 0.95 });
        holds_all("stat.equivalence.two-sample", two, &["test", "reference", "lower", "upper"]);
        let ratio = json!({ "test": { "values": first() }, "reference": { "values": second() }, "form": "ratio", "pooled": pooled, "hypothesis": "between", "lower": 0.9, "upper": 1.1, "level": 0.95 });
        holds_all("stat.equivalence.two-sample", ratio, &["test", "reference"]);
    }
    let paired = json!({ "test": first(), "reference": second(), "hypothesis": "between", "lower": -1.0, "upper": 1.0, "level": 0.95 });
    holds_all("stat.equivalence.paired", paired, &["test", "reference", "lower", "upper"]);
    let ratio = json!({ "test": first(), "reference": second(), "form": "ratio", "hypothesis": "between", "lower": 0.8, "upper": 1.25, "level": 0.95 });
    holds_all("stat.equivalence.paired", ratio, &["test", "reference"]);
    let factor = |of: &[usize], levels: usize| json!({ "levels": levels, "of": of });
    let crossover = json!({
        "response": [10.2, 11.0, 9.8, 10.9, 11.4, 10.1, 10.6, 11.8, 9.9, 10.4, 11.1, 10.0],
        "subject": factor(&[0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5], 6),
        "period": factor(&[0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1], 2),
        "treatment": factor(&[0, 1, 0, 1, 0, 1, 1, 0, 1, 0, 1, 0], 2),
        "test": 1, "hypothesis": "between", "lower": -1.0, "upper": 1.0, "level": 0.95
    });
    holds_all("stat.equivalence.crossover", crossover, &["response", "lower", "upper"]);
}

#[test]
fn t_tests_near_the_ends_give_numbers() {
    for factor in [1e-200, 1e200, 1e160, -1e-170] {
        let values: Vec<f64> = [1.0, 2.0, 3.0, 5.0].iter().map(|v| v * factor).collect();
        let one = output(
            "stat.basic.one-t",
            &json!({ "samples": [{ "values": values }], "hypothesized": 0.0, "alternative": "not-equal", "level": 0.95 }),
        );
        let sd = one["samples"][0]["StDev"].as_f64().unwrap();
        assert!((sd / (1.707825127659933 * factor.abs()) - 1.0).abs() < 1e-14, "{factor}: {one}");
        assert!(one["samples"][0]["p"].as_f64().is_some(), "{factor}: {one}");
    }
}
