//! The numerical core v1's Python engine takes from NumPy, SciPy and CPython, translated to Rust
//! and held to them through src/data/references/numerics.json (scripts/references/numerics.py):
//! NumPy's pairwise sums, CPython's lgamma and SciPy's brentq bit for bit, erfc to the last bits;
//! the Gauss-Legendre nodes to the last bits and the weights to NumPy's own accuracy; and v1's own Python functions (d2 and d3,
//! c4, the mean and standard deviation, the least-squares line) to 12 significant digits, as the
//! differential tests ask of a command.

use serde_json::Value;
use statlab_core::constants::{c4, range_constants};
use statlab_core::moments::{LineFit, line_fit, mean_sd};
use statlab_core::pymath::{erfc, lgamma};
use statlab_core::quadrature::{arange, leggauss};
use statlab_core::roots::{RootError, brentq};
use statlab_core::sum::{np_mean, np_sum};
use std::sync::LazyLock;

static REFERENCES: LazyLock<Value> = LazyLock::new(|| {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/data/references/numerics.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
});

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
}

/// A JSON number, or NaN for null (v1's "no value").
fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

/// Whether two numbers agree to 12 significant digits (NaN with NaN).
fn agrees(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || a == b || (a - b).abs() <= 1e-12 * a.abs().max(b.abs())
}

#[test]
fn adds_as_numpy_does_value_for_value() {
    for case in REFERENCES["sums"].as_array().unwrap() {
        let values = numbers(&case["values"]);
        let n = values.len();
        assert_eq!(np_sum(&values).to_bits(), case["sum"].as_f64().unwrap().to_bits(), "sum of {n}");
        if n > 0 {
            assert_eq!(np_mean(&values).to_bits(), case["mean"].as_f64().unwrap().to_bits(), "mean of {n}");
            let (mean, sd) = mean_sd(&values);
            assert_eq!(mean.to_bits(), case["mean_sd"][0].as_f64().unwrap().to_bits(), "mean_sd mean of {n}");
            let expected = number(&case["mean_sd"][1]);
            assert!(sd.to_bits() == expected.to_bits() || (sd.is_nan() && expected.is_nan()), "mean_sd sd of {n}: {sd} against {expected}");
        }
    }
    // Pairwise addition is not the order of a plain loop: with values spread this widely, it shows.
    let case = &REFERENCES["sums"].as_array().unwrap().iter().find(|c| c["values"].as_array().unwrap().len() == 1000).unwrap();
    let plain: f64 = numbers(&case["values"]).iter().sum();
    assert_ne!(plain.to_bits(), case["sum"].as_f64().unwrap().to_bits());
    assert_eq!(np_sum(&[]), 0.0);
    assert!(np_sum(&[-0.0]).is_sign_positive(), "NumPy starts from 0.0, so −0 adds to +0");
    assert!(np_mean(&[]).is_nan());
}

#[test]
fn works_out_lgamma_and_erfc_as_cpython() {
    for pair in REFERENCES["lgamma"].as_array().unwrap() {
        let (x, expected) = (pair[0].as_f64().unwrap(), pair[1].as_f64().unwrap());
        assert_eq!(lgamma(x).to_bits(), expected.to_bits(), "lgamma({x}) = {} against {expected}", lgamma(x));
    }
    assert_eq!(lgamma(1.0), 0.0);
    assert_eq!(lgamma(2.0), 0.0);
    assert_eq!(lgamma(0.0), f64::INFINITY);
    assert_eq!(lgamma(-3.0), f64::INFINITY);
    assert_eq!(lgamma(f64::NEG_INFINITY), f64::INFINITY);
    assert!(lgamma(f64::NAN).is_nan());
    // CPython takes erfc from the platform's C library. The references come from glibc's, which
    // has its own; the app's Python (Pyodide) has musl's, fdlibm's, which the libm crate ports.
    // glibc's and fdlibm's differ by up to 2 units in the last place at about one point in ten,
    // so that is the tolerance here; the differential tests hold the Rust to Pyodide itself.
    for pair in REFERENCES["erfc"].as_array().unwrap() {
        let (x, expected) = (pair[0].as_f64().unwrap(), pair[1].as_f64().unwrap());
        let ulps = (erfc(x).to_bits() as i64 - expected.to_bits() as i64).abs();
        assert!(ulps <= 2, "erfc({x}) = {} against {expected}", erfc(x));
    }
}

fn function(name: &str) -> fn(f64) -> f64 {
    match name {
        "cubic" => |x| x * x * x - 2.0 * x - 5.0,
        "flat" => |x| (x - 1.0) * (x - 1.0) * (x - 1.0),
        "steep" => |x| 1e6 * x - 3.0,
        "rational" => |x| 1.0 / (x + 0.5) - 0.3,
        "kink" => |x| if x > 0.7 { x - 0.7 } else { 10.0 * (x - 0.7) },
        _ => unreachable!(),
    }
}

#[test]
fn finds_roots_as_scipy_brentq_step_for_step() {
    for case in REFERENCES["brentq"].as_array().unwrap() {
        let name = case["function"].as_str().unwrap();
        let f = function(name);
        let [a, b, xtol, rtol] = ["a", "b", "xtol", "rtol"].map(|k| case[k].as_f64().unwrap());
        let maxiter = case["maxiter"].as_u64().unwrap() as usize;
        let found = brentq(f, a, b, xtol, rtol, maxiter).unwrap();
        let label = format!("{name} on [{a}, {b}] in {maxiter}");
        assert_eq!(found.root.to_bits(), case["root"].as_f64().unwrap().to_bits(), "{label}: {}", found.root);
        assert_eq!(found.converged, case["converged"].as_bool().unwrap(), "{label}");
        assert_eq!(found.iterations as u64, case["iterations"].as_u64().unwrap(), "{label}");
        assert_eq!(found.function_calls as u64, case["function_calls"].as_u64().unwrap(), "{label}");
    }
}

#[test]
fn refuses_what_scipy_brentq_refuses() {
    let f = function("cubic");
    assert_eq!(brentq(f, 3.0, 4.0, 2e-12, 4.0 * f64::EPSILON, 100).unwrap_err(), RootError::SameSign);
    assert_eq!(brentq(f, 2.0, 3.0, 0.0, 4.0 * f64::EPSILON, 100).unwrap_err(), RootError::Tolerance);
    assert_eq!(brentq(f, 2.0, 3.0, 2e-12, f64::EPSILON, 100).unwrap_err(), RootError::Tolerance);
    assert_eq!(brentq(|x| if x > 2.5 { f64::NAN } else { x - 2.2 }, 2.0, 3.0, 2e-12, 1e-15, 100).unwrap_err(), RootError::NotANumber);
    // A root at an end is found at once.
    let found = brentq(|x| x - 2.0, 2.0, 3.0, 2e-12, 1e-15, 100).unwrap();
    assert_eq!((found.root, found.function_calls, found.converged), (2.0, 2, true));
}

#[test]
fn gives_numpys_gauss_legendre_nodes_and_weights() {
    for (n, expected) in REFERENCES["leggauss"].as_object().unwrap() {
        let n: usize = n.parse().unwrap();
        let (nodes, weights) = leggauss(n);
        let (want_nodes, want_weights) = (numbers(&expected[0]), numbers(&expected[1]));
        assert_eq!((nodes.len(), weights.len()), (n, n));
        for i in 0..n {
            assert!((nodes[i] - want_nodes[i]).abs() <= 4.0 * f64::EPSILON, "node {i} of {n}: {} against {}", nodes[i], want_nodes[i]);
            // NumPy's weights near the ends are 2e-12 off the exact ones (mpmath: the end weight of 100
            // nodes is 7.3463449050567e-4, NumPy's 7.346344905072278e-4, ours 7.34634490505586e-4).
            assert!((weights[i] / want_weights[i] - 1.0).abs() <= 5e-12, "weight {i} of {n}: {} against {}", weights[i], want_weights[i]);
        }
        // Exact for polynomials of degree up to 2n − 1: ∫ x^(2n−2) over [−1, 1] = 2 / (2n − 1).
        let moment: f64 = nodes.iter().zip(&weights).map(|(x, w)| w * x.powi(2 * n as i32 - 2)).sum();
        assert!((moment / (2.0 / (2.0 * n as f64 - 1.0)) - 1.0).abs() < 1e-13, "degree {} with {n} nodes", 2 * n - 2);
    }
}

#[test]
fn spaces_a_grid_as_numpy_arange() {
    let x = arange(-12.0, 12.05, 0.1);
    assert_eq!(x.len(), 241);
    let delta = (-12.0 + 0.1) - -12.0;
    for (i, v) in x.iter().enumerate() {
        assert_eq!(v.to_bits(), (-12.0 + i as f64 * delta).to_bits());
    }
    assert!(arange(1.0, 1.0, 0.1).is_empty());
    assert_eq!(arange(0.0, 3.0, 1.0), vec![0.0, 1.0, 2.0]);
}

#[test]
fn gives_v1s_d2_d3_and_c4() {
    let exact = {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/control-charts.json");
        let json: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        json["constants"].clone()
    };
    for (n, expected) in REFERENCES["range_constants"].as_object().unwrap() {
        let size: u32 = n.parse().unwrap();
        let (d2, d3) = range_constants(size);
        assert!(agrees(d2, expected["d2"].as_f64().unwrap()), "d2({n}) = {d2} against v1's {}", expected["d2"]);
        assert!(agrees(d3, expected["d3"].as_f64().unwrap()), "d3({n}) = {d3} against v1's {}", expected["d3"]);
        // And, like v1's, to the exact values (mpmath) to 12 digits, 2e-12 for d3.
        if let Some(e) = exact.get(n) {
            assert!((d2 / e["d2"].as_f64().unwrap() - 1.0).abs() < 1e-12, "d2({n}) = {d2} against the exact {}", e["d2"]);
            assert!((d3 / e["d3"].as_f64().unwrap() - 1.0).abs() < 2e-12, "d3({n}) = {d3} against the exact {}", e["d3"]);
        }
    }
    // d2(2) = 2/√π exactly; the grid gives it to 15 digits.
    assert!((range_constants(2).0 * std::f64::consts::PI.sqrt() / 2.0 - 1.0).abs() < 1e-14);
    for pair in REFERENCES["c4"].as_array().unwrap() {
        let (n, expected) = (pair[0].as_f64().unwrap(), pair[1].as_f64().unwrap());
        assert!(agrees(c4(n), expected), "c4({n}) = {} against v1's {expected}", c4(n));
    }
}

#[test]
fn fits_v1s_least_squares_line() {
    for case in REFERENCES["line_fit"].as_array().unwrap() {
        let (x, y) = (numbers(&case["x"]), numbers(&case["y"]));
        let LineFit { r, intercept, slope, s, rsq } = line_fit(&x, &y);
        let fit = &case["fit"];
        for (name, actual, key) in
            [("r", r, "r"), ("intercept", intercept, "Intercept"), ("slope", slope, "Slope"), ("S", s, "S"), ("R-sq", rsq, "R-sq")]
        {
            assert!(agrees(actual, number(&fit[key])), "{name} of {x:?}: {actual} against {}", fit[key]);
        }
    }
    // NIST's certified Norris values, to the 12 digits the line is worked out to.
    let graph: Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/graph-statistics.json")).unwrap(),
    )
    .unwrap();
    let norris = &graph["regression"]["norris"];
    let fit = line_fit(&numbers(&norris["x"]), &numbers(&norris["y"]));
    let certified = &norris["certified"];
    for (actual, key) in [(fit.intercept, "intercept"), (fit.slope, "slope"), (fit.s, "s"), (fit.rsq, "rsq")] {
        assert!((actual / certified[key].as_f64().unwrap() - 1.0).abs() < 1e-12, "{key}: {actual} against {}", certified[key]);
    }
}

/// v1's Weibull fit (src/analyses/probabilityPlot.ts), which the root finder is for: the maximum
/// likelihood shape k solves Σ yᵏ ln y / Σ yᵏ − 1/k − mean(ln y) = 0, y = x / max(x).
fn weibull_fit(x: &[f64]) -> (f64, f64) {
    let largest = x.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let y: Vec<f64> = x.iter().map(|v| v / largest).collect();
    let ln: Vec<f64> = y.iter().map(|v| v.ln()).collect();
    let mean_ln = np_mean(&ln);
    let score = |k: f64| {
        let w: Vec<f64> = y.iter().map(|v| v.powf(k)).collect();
        let wl: Vec<f64> = w.iter().zip(&ln).map(|(w, l)| w * l).collect();
        np_sum(&wl) / np_sum(&w) - 1.0 / k - mean_ln
    };
    let (mut lo, mut hi) = (0.01, 1.0);
    while score(hi) < 0.0 {
        (lo, hi) = (hi, hi * 2.0);
    }
    while score(lo) > 0.0 {
        lo /= 2.0;
    }
    let k = brentq(score, lo, hi, 1e-14, 1e-15, 100).unwrap().root;
    let powered: Vec<f64> = y.iter().map(|v| v.powf(k)).collect();
    (k, largest * np_mean(&powered).powf(1.0 / k))
}

#[test]
fn fits_the_weibull_of_v1s_probability_plot() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/probability-plot.json");
    let json: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut checked = 0;
    for case in json["cases"].as_array().unwrap().iter().filter(|c| c["distribution"] == "weibull") {
        let (k, scale) = weibull_fit(&numbers(&case["sorted"]));
        let params = numbers(&case["params"]);
        assert!(agrees(k, params[0]) && agrees(scale, params[1]), "{}: {k}, {scale} against {params:?}", case["name"]);
        checked += 1;
    }
    assert_eq!(checked, 2);
}
