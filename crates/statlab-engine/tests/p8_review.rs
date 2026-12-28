//! What the P8 gate review found, held: inputs that hung, panicked or lost their digits, each with
//! the value worked out independently (SciPy or by hand) where there is one; the gamma fit far
//! from 0 is held by capabilityMore.py's reference cases.

use serde_json::{Value, json};
use statlab_engine::run;
use std::time::Instant;

fn call(command: &str, input: Value) -> Result<Value, String> {
    run(command, &input.to_string()).map(|text| serde_json::from_str(&text).unwrap()).map_err(|e| e.to_string())
}

/// A value past about 1e155 made the extreme value fits' spread overflow and their bracket loop
/// run for ever; now they fit or refuse, at once.
#[test]
fn an_extreme_value_fit_of_a_huge_value_returns() {
    for distribution in ["largest-extreme", "smallest-extreme"] {
        let started = Instant::now();
        let _ = call(
            "stat.quality.capability.nonnormal",
            json!({ "analysis": "nonnormal", "distribution": distribution, "lsl": 0.3, "usl": null,
                    "values": [1.805, 0.6809, 2.1363e200, 0.6777, 0.6464, 1.2505, 0.897] }),
        );
        assert!(started.elapsed().as_secs() < 5, "{distribution}");
    }
}

/// A value near the largest double overflowed the histogram's count of bars ("capacity overflow").
#[test]
fn a_value_near_the_largest_double_is_refused_not_a_panic() {
    let out = call(
        "stat.quality.tolerance-intervals",
        json!({ "samples": [[1.0, 2.0, 3.0, 1.7e308, 2.5]], "coverage": 0.95, "confidence": 0.95, "interval": "two-sided" }),
    );
    assert!(out.is_err(), "{out:?}");
}

/// Variables plans with σ estimated: Pa is the noncentral t's exactly (SciPy's
/// nct.sf(k√n, n − 1, z_p√n)), and the plan the smallest n that meets both risks with it.
#[test]
fn a_variables_plan_with_sigma_estimated_meets_both_risks_exactly() {
    let out = call(
        "stat.quality.acceptance-sampling",
        json!({ "kind": "variables", "mode": "create", "sigma": "unknown", "aql": 0.01, "rql": 0.05, "alpha": 0.05, "beta": 0.1 }),
    )
    .unwrap();
    let plan = &out["plans"][0];
    let (pa_good, pa_bad) = (plan["paAql"].as_f64().unwrap(), plan["paRql"].as_f64().unwrap());
    assert!((pa_good - 0.95).abs() < 1e-10, "{pa_good}");
    assert!(pa_bad <= 0.1, "{pa_bad}");
    // Wallis's approximation gave n = 54, whose exact Pa(RQL) is 0.10565: more items are needed.
    assert!(plan["n"].as_f64().unwrap() > 54.0, "{plan}");
    // Comparing Wallis's plan: SciPy's nct.sf gives 0.95279 and 0.10565.
    let out = call(
        "stat.quality.acceptance-sampling",
        json!({ "kind": "variables", "mode": "compare", "sigma": "unknown", "aql": 0.01, "rql": 0.05, "plans": [[54, 1.9433]] }),
    )
    .unwrap();
    let plan = &out["plans"][0];
    assert!((plan["paAql"].as_f64().unwrap() - 0.95279).abs() < 5e-5, "{plan}");
    assert!((plan["paRql"].as_f64().unwrap() - 0.10565).abs() < 5e-5, "{plan}");
}

/// For a binomial plan with c = n − 2, h(1) = 0 was taken for the AOQL's root: AOQL 0 at p = 1.
/// [2, 0]: p·(1 − p)² peaks at p = 1/3 with 4/27, times (N − n)/N.
#[test]
fn the_aoql_of_a_plan_with_c_two_below_n_is_its_peak() {
    let out = call(
        "stat.quality.acceptance-sampling",
        json!({ "kind": "attributes", "mode": "compare", "distribution": "binomial", "aql": 0.01, "rql": 0.5, "lot": 1000,
                "plans": [[2, 0], [3, 1]] }),
    )
    .unwrap();
    let first = &out["plans"][0];
    assert!((first["aoqlAt"].as_f64().unwrap() - 1.0 / 3.0).abs() < 1e-9, "{first}");
    assert!((first["aoql"].as_f64().unwrap() - 4.0 / 27.0 * 998.0 / 1000.0).abs() < 1e-12, "{first}");
    assert!(out["plans"][1]["aoql"].as_f64().unwrap() > 0.2);
}

/// A hypergeometric plan for close AQL and RQL took a minute; its Pa now sums a few hundred terms.
#[test]
fn a_hypergeometric_plan_for_close_levels_is_quick() {
    let started = Instant::now();
    let out = call(
        "stat.quality.acceptance-sampling",
        json!({ "kind": "attributes", "mode": "create", "distribution": "hypergeometric", "aql": 0.01, "rql": 0.0115, "lot": 1e7 }),
    )
    .unwrap();
    assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
    let plan = &out["plans"][0];
    assert!(plan["paAql"].as_f64().unwrap() >= 0.95 && plan["paRql"].as_f64().unwrap() <= 0.1, "{plan}");
}

/// The EWMA's limits scale with σ: the same data at 1e-170 and 1e160 give the same limits, scaled.
#[test]
fn ewma_limits_scale_with_the_data() {
    let base = [1.0, 2.0, 1.5, 1.2, 1.8, 1.4, 1.6, 1.1];
    let limits = |scale: f64| {
        let subgroups: Vec<Vec<f64>> = base.iter().map(|v| vec![v * scale]).collect();
        let out = call("stat.control-charts.time-weighted.ewma", json!({ "chart": "ewma", "subgroups": subgroups })).unwrap();
        let upper: Vec<f64> = out["upper"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() / scale).collect();
        (upper, out["outside"].as_array().unwrap().len())
    };
    let (one, signals) = limits(1.0);
    for scale in [1e-170, 1e160] {
        let (other, others) = limits(scale);
        assert_eq!(others, signals, "{scale}");
        for (a, b) in one.iter().zip(&other) {
            assert!((a / b - 1.0).abs() < 1e-12, "{scale}: {a} {b}");
        }
    }
}

/// A short in-control run length needs a MEWMA limit below 0.5, which the search did not reach.
#[test]
fn a_short_run_length_finds_its_mewma_limit() {
    let h = statlab_engine::multivariate::mewma_h(2, 0.05, 4.0).unwrap();
    assert!(h > 0.0 && h < 0.504, "{h}");
}
