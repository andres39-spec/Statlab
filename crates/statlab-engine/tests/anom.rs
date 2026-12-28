//! Stat › ANOVA › Analysis of means: the points, center lines and decision limits, on Montgomery's
//! etch rates (Design and Analysis of Experiments, 8th ed., Table 3.1), the Learn article's closure
//! weights by cavity (`content/learn/en/analysis-of-means.md`) and small cases worked out by hand;
//! the critical values are statlab-core's `anom`, held to mpmath in its own tests.

use serde_json::{Value, json};
use statlab_core::anom::{anom_isf, anom_sf};
use statlab_core::scipy::t_quantile;
use statlab_engine::run;

fn analyze(input: Value) -> Value {
    serde_json::from_str(&run("stat.anova.means", &input.to_string()).unwrap()).unwrap()
}

fn close(actual: &Value, expected: f64, tolerance: f64) {
    let actual = actual.as_f64().unwrap_or_else(|| panic!("{actual} is not a number"));
    assert!((actual - expected).abs() <= tolerance * expected.abs().max(1.0), "{actual} against {expected}");
}

fn etch_rates() -> Value {
    json!([
        [575.0, 542.0, 530.0, 539.0, 570.0],
        [565.0, 593.0, 590.0, 579.0, 610.0],
        [600.0, 651.0, 610.0, 637.0, 629.0],
        [725.0, 700.0, 715.0, 685.0, 710.0]
    ])
}

#[test]
fn etch_rates_by_power() {
    let out = analyze(json!({ "distribution": "normal", "alpha": 0.05, "levels": etch_rates() }));
    let chart = &out["charts"][0];
    assert_eq!(chart["effect"], "levels");
    assert_eq!(chart["method"], "exact");
    assert_eq!(out["DF"], 16);
    assert_eq!(out["N"], 20);
    // MS_error = 333.70 (Montgomery's Table 3.4).
    close(&out["S"], 333.7f64.sqrt(), 1e-14);
    close(&chart["center"], 617.75, 1e-15);
    let h = anom_isf(0.05, 4, 16.0);
    close(&chart["h"], h, 0.0);
    assert!((anom_sf(h, 4, 16.0) - 0.05).abs() < 1e-15);
    let width = h * 333.7f64.sqrt() * (15.0f64 / 100.0).sqrt();
    for (i, mean) in [551.2, 587.4, 625.4, 707.0].iter().enumerate() {
        close(&chart["points"][i], *mean, 1e-15);
        close(&chart["lower"][i], 617.75 - width, 1e-14);
        close(&chart["upper"][i], 617.75 + width, 1e-14);
    }
    // 160 W and 180 W fall below the lower limit and 220 W above the upper one.
    assert_eq!(chart["outside"], json!([true, true, false, true]));
    assert_eq!(chart["N"], json!([5, 5, 5, 5]));
}

#[test]
fn closure_weights_by_cavity() {
    // The Learn article's example, whose figures are printed to 4 decimals: h = 2.834 at α = 0.05
    // and 3.521 at 0.01 for k = 6 and ν = 24, S = 0.0656, center 12.4007, limits 12.3248 and
    // 12.4766 (12.3064 and 12.4950 at α = 0.01); cavity 3 is above and cavity 5 below at 0.05,
    // and cavity 5 just inside at 0.01.
    let cavities = json!([
        [12.41, 12.37, 12.38, 12.25, 12.51],
        [12.49, 12.40, 12.47, 12.44, 12.39],
        [12.58, 12.50, 12.50, 12.47, 12.55],
        [12.37, 12.41, 12.34, 12.39, 12.33],
        [12.35, 12.31, 12.32, 12.32, 12.24],
        [12.46, 12.53, 12.31, 12.31, 12.32]
    ]);
    let rounded = |value: &Value, places: i32| {
        let scale = 10f64.powi(places);
        (value.as_f64().unwrap() * scale).round() / scale
    };
    for (alpha, h, lower, upper, outside) in [
        (0.05, 2.834, 12.3248, 12.4766, [false, false, true, false, true, false]),
        (0.01, 3.521, 12.3064, 12.4950, [false, false, true, false, false, false]),
    ] {
        let out = analyze(json!({ "distribution": "normal", "alpha": alpha, "levels": cavities }));
        let chart = &out["charts"][0];
        assert_eq!(out["DF"], 24);
        assert_eq!(chart["method"], "exact");
        assert_eq!(rounded(&chart["h"], 3), h);
        assert_eq!(rounded(&out["S"], 4), 0.0656);
        assert_eq!(rounded(&chart["center"], 4), 12.4007);
        assert_eq!(rounded(&chart["lower"][0], 4), lower);
        assert_eq!(rounded(&chart["upper"][0], 4), upper);
        for (i, mean) in [12.384, 12.438, 12.52, 12.368, 12.308, 12.386].iter().enumerate() {
            close(&chart["points"][i], *mean, 1e-15);
        }
        assert_eq!(chart["outside"], json!(outside));
    }
}

#[test]
fn unequal_sizes_take_sidaks_value() {
    let out = analyze(json!({
        "distribution": "normal",
        "alpha": 0.1,
        "levels": [[1.0, 2.0, 3.0], [4.0, 6.0], [5.0, null, 7.0, 9.0, 4.0]]
    }));
    let chart = &out["charts"][0];
    assert_eq!(chart["method"], "sidak");
    // N = 9, k = 3: 6 degrees of freedom; SS within = 2 + 2 + 14.75.
    assert_eq!(out["DF"], 6);
    let s = (18.75f64 / 6.0).sqrt();
    close(&out["S"], s, 1e-15);
    let tail = (1.0 - 0.9f64.powf(1.0 / 3.0)) / 2.0;
    let h = -t_quantile(tail, 6.0);
    close(&chart["h"], h, 1e-14);
    let center = 41.0 / 9.0;
    close(&chart["center"], center, 1e-15);
    for (i, n) in [3.0f64, 2.0, 4.0].iter().enumerate() {
        let width = h * s * ((9.0 - n) / (9.0 * n)).sqrt();
        close(&chart["lower"][i], center - width, 1e-14);
        close(&chart["upper"][i], center + width, 1e-14);
    }
}

#[test]
fn two_levels_are_students_t_at_any_sizes() {
    let out = analyze(json!({ "distribution": "normal", "alpha": 0.05, "levels": [[1.0, 2.0, 3.0], [5.0, 6.0]] }));
    let chart = &out["charts"][0];
    assert_eq!(chart["method"], "exact");
    let h = -t_quantile(0.025, 3.0);
    close(&chart["h"], h, 1e-15);
    // ȳ₁ − ȳ = 2/5·(ȳ₁ − ȳ₂), so a point is outside exactly when the 2-sample t-test rejects.
    let s = (2.0f64 / 3.0).sqrt();
    let t = (5.5 - 2.0) / (s * (1.0f64 / 3.0 + 0.5).sqrt());
    assert!(t > h);
    assert_eq!(chart["outside"], json!([true, true]));
}

#[test]
fn two_factors_give_main_effects_and_their_interaction() {
    // 2 × 3 levels, 2 values each.
    let cells = json!([[[10.0, 12.0], [14.0, 13.0], [9.0, 11.0]], [[15.0, 16.0], [12.0, 14.0], [20.0, 18.0]]]);
    let out = analyze(json!({ "distribution": "normal", "alpha": 0.05, "cells": cells }));
    assert_eq!(out["DF"], 6);
    // Each cell's sum of squares: 2, 0.5, 2, 0.5, 2, 2.
    let mse: f64 = 9.0 / 6.0;
    close(&out["S"], mse.sqrt(), 1e-15);
    let grand = 164.0 / 12.0;
    let factor1 = &out["charts"][0];
    assert_eq!(factor1["effect"], "factor1");
    close(&factor1["points"][0], 69.0 / 6.0, 1e-15);
    close(&factor1["points"][1], 95.0 / 6.0, 1e-15);
    let h1 = anom_isf(0.05, 2, 6.0);
    close(&factor1["h"], h1, 0.0);
    close(&factor1["upper"][0], grand + h1 * (mse / 12.0).sqrt(), 1e-14);
    let factor2 = &out["charts"][1];
    assert_eq!(factor2["N"], json!([4, 4, 4]));
    let h2 = anom_isf(0.05, 3, 6.0);
    close(&factor2["lower"][2], grand - h2 * (mse * 2.0 / 12.0).sqrt(), 1e-14);
    let interaction = &out["charts"][2];
    assert_eq!(interaction["method"], "sidak");
    close(&interaction["center"], 0.0, 0.0);
    // With two levels of the first factor, Šidák's t is over the second's three levels.
    let h = -t_quantile((1.0 - 0.95f64.powf(1.0 / 3.0)) / 2.0, 6.0);
    close(&interaction["h"], h, 1e-14);
    close(&interaction["upper"][0], h * (mse * 2.0 / 12.0).sqrt(), 1e-14);
    // The effects sum to 0 across each row and column: cell (1, 1) is 11 − 11.5 − (13.25 − 164/12).
    let effects: Vec<f64> = interaction["points"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    close(&json!(effects[0]), 11.0 - 69.0 / 6.0 - (13.25 - grand), 1e-14);
    assert!((effects[0] + effects[1] + effects[2]).abs() < 1e-13);
    assert!((effects[0] + effects[3]).abs() < 1e-13);
}

#[test]
fn proportions_against_their_average() {
    let out = analyze(json!({ "distribution": "binomial", "alpha": 0.05, "counts": [8.0, 12.0, 4.0, 15.0, 11.0], "size": 100.0 }));
    let chart = &out["charts"][0];
    let pbar = 0.1;
    let h = anom_isf(0.05, 5, f64::INFINITY);
    close(&chart["h"], h, 0.0);
    close(&chart["center"], pbar, 1e-15);
    let width = h * (pbar * 0.9 / 100.0f64).sqrt() * 0.8f64.sqrt();
    close(&chart["lower"][0], pbar - width, 1e-14);
    close(&chart["upper"][0], pbar + width, 1e-14);
    close(&chart["points"][3], 0.15, 1e-15);
    assert_eq!(out["approximation"], true);
    // The exact value lies below Bonferroni's z(α/(2k)), and limits are narrower for it.
    assert!(h < statlab_core::pymath::normal_inv_cdf(1.0 - 0.05 / 10.0));
}

#[test]
fn counts_against_their_mean() {
    let out = analyze(json!({ "distribution": "poisson", "alpha": 0.01, "counts": [3.0, 9.0, 2.0, null, 6.0] }));
    let chart = &out["charts"][0];
    assert_eq!(out["N"], 4);
    close(&chart["center"], 5.0, 1e-15);
    let h = anom_isf(0.01, 4, f64::INFINITY);
    let width = h * 5.0f64.sqrt() * 0.75f64.sqrt();
    // The lower limit stops at 0.
    close(&chart["lower"][0], (5.0 - width).max(0.0), 1e-14);
    close(&chart["upper"][0], 5.0 + width, 1e-14);
    assert!(chart["points"][3].is_null());
    assert_eq!(out["approximation"], true);
    let small = analyze(json!({ "distribution": "poisson", "alpha": 0.05, "counts": [1.0, 2.0, 0.0] }));
    assert_eq!(small["approximation"], false);
}

#[test]
fn refuses_what_it_cannot_analyze() {
    let error = |input: Value| run("stat.anova.means", &input.to_string()).unwrap_err().to_string();
    assert!(error(json!({ "distribution": "normal", "alpha": 0.0, "levels": [[1.0, 2.0], [3.0, 4.0]] })).contains("significance level"));
    assert!(error(json!({ "distribution": "normal", "alpha": 0.05, "levels": [[1.0, 2.0]] })).contains("two levels"));
    assert!(error(json!({ "distribution": "normal", "alpha": 0.05, "levels": [[1.0], [2.0]] })).contains("at least two values"));
    assert!(
        error(json!({ "distribution": "normal", "alpha": 0.05, "cells": [[[1.0, 2.0], [3.0, 4.0]], [[5.0, 6.0], [7.0]]] }))
            .contains("same number of values")
    );
    assert!(error(json!({ "distribution": "binomial", "alpha": 0.05, "counts": [1.0, 2.0], "size": 0.5 })).contains("sample size"));
    assert!(error(json!({ "distribution": "binomial", "alpha": 0.05, "counts": [1.0, 20.0], "size": 10.0 })).contains("larger than"));
    assert!(error(json!({ "distribution": "poisson", "alpha": 0.05, "counts": [1.5, 2.0] })).contains("whole numbers"));
}
