//! The numerical core v1's Python engine takes from NumPy, SciPy and CPython, translated to Rust
//! and held to them through src/data/references/numerics.json (scripts/references/numerics.py,
//! which runs v1's own Python): NumPy's pairwise sums and grids, CPython's lgamma, SciPy's brentq,
//! v1's mean, standard deviation and least-squares line bit for bit; erfc within 2 units in the
//! last place of the correctly rounded value; the Gauss-Legendre nodes to the last bit and the
//! weights to 2e-13 of the exact ones; v1's d2 and d3 to 1e-14 and 1e-13, and c4 to 12 digits;
//! NumPy's quantiles at rank (n + 1)p and Python's normal inverse (statistics.NormalDist) bit for bit.
//!
//! "Bit for bit" holds where both sides use the same exp, ln and pow, as these native tests do
//! (glibc's). In the app, the WebAssembly's exp, ln and pow (Rust's own) and Pyodide's differ in
//! the last bit at a few percent of arguments, so the app agrees to about 1e-14 instead, except
//! where a formula magnifies that bit (c4 at large n, below); each command's differential test
//! held the WebAssembly to Pyodide until R11, and `cargo xtask referee` holds the engine to CPython.

use serde_json::Value;
use statlab_core::constants::{c4, range_constants};
use statlab_core::moments::{LineFit, line_fit, mean_sd, np_corrcoef};
use statlab_core::pymath::{erfc, lgamma, normal_inv_cdf};
use statlab_core::quadrature::{arange, leggauss};
use statlab_core::roots::{RootError, brentq};
use statlab_core::scipy::{binomial_half_cdfs, binomial_pmf, kurtosis_unbiased, log_ndtr, ndtr, skew_unbiased, t_quantile, t_upper_tail};
use statlab_core::sum::{np_mean, np_median, np_quantile_weibull, np_sum, sort_floats};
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
    // CPython takes erfc from the platform's C library, so no platform's is the reference: the
    // correctly rounded value (mpmath) is, and the libm crate's stays within 2 units in the last
    // place of it, as glibc's does; Pyodide's differs from both by an ulp or two at some points.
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
            assert!((nodes[i] - want_nodes[i]).abs() <= f64::EPSILON, "node {i} of {n}: {} against {}", nodes[i], want_nodes[i]);
            // NumPy's own weights near the ends are 2e-12 off the exact ones at n = 100 (mpmath: the
            // end weight is 7.3463449050567e-4, NumPy's 7.346344905072278e-4, ours 7.34634490505586e-4),
            // so against NumPy the tolerance is its error; against the exact ones, below, it is 2e-13.
            assert!((weights[i] / want_weights[i] - 1.0).abs() <= 5e-12, "weight {i} of {n}: {} against {}", weights[i], want_weights[i]);
        }
        if let Some(exact) = REFERENCES["leggauss_exact_weights"].get(n.to_string()) {
            for (i, want) in numbers(exact).iter().enumerate() {
                assert!((weights[i] / want - 1.0).abs() <= 2e-13, "weight {i} of {n}: {} against the exact {want}", weights[i]);
            }
        }
        // Exact for polynomials of degree up to 2n − 1: ∫ x^(2n−2) over [−1, 1] = 2 / (2n − 1).
        let moment: f64 = nodes.iter().zip(&weights).map(|(x, w)| w * x.powi(2 * n as i32 - 2)).sum();
        assert!((moment / (2.0 / (2.0 * n as f64 - 1.0)) - 1.0).abs() < 1e-13, "degree {} with {n} nodes", 2 * n - 2);
    }
}

#[test]
fn spaces_a_grid_as_numpy_arange() {
    for case in REFERENCES["arange"].as_array().unwrap() {
        let [start, stop, step] = [0, 1, 2].map(|i| case["args"][i].as_f64().unwrap());
        let got: Vec<u64> = arange(start, stop, step).iter().map(|v| v.to_bits()).collect();
        let want: Vec<u64> = numbers(&case["values"]).iter().map(|v| v.to_bits()).collect();
        assert_eq!(got, want, "arange({start}, {stop}, {step})");
    }
    // The fourth value of v1's grid is −12 + 3·delta, not −12 + 3·0.1.
    assert_ne!(arange(-12.0, 12.05, 0.1)[3].to_bits(), (-12.0 + 3.0 * 0.1_f64).to_bits());
}

#[test]
fn gives_v1s_d2_d3_and_c4() {
    let exact = {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/control-charts.json");
        let json: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        json["constants"].clone()
    };
    let mut checked = 0;
    for (n, expected) in REFERENCES["range_constants"].as_object().unwrap() {
        let size: u32 = n.parse().unwrap();
        let (d2, d3) = range_constants(size);
        // The nodes' and weights' last bits are not NumPy's, which d3 feels at 1e-14 and d2 not at all.
        assert!((d2 / expected["d2"].as_f64().unwrap() - 1.0).abs() < 1e-14, "d2({n}) = {d2} against v1's {}", expected["d2"]);
        assert!((d3 / expected["d3"].as_f64().unwrap() - 1.0).abs() < 1e-13, "d3({n}) = {d3} against v1's {}", expected["d3"]);
        // And, like v1's, to the exact values (mpmath): the grid's own error.
        if let Some(e) = exact.get(n) {
            assert!((d2 / e["d2"].as_f64().unwrap() - 1.0).abs() < 1e-14, "d2({n}) = {d2} against the exact {}", e["d2"]);
            assert!((d3 / e["d3"].as_f64().unwrap() - 1.0).abs() < 2e-13, "d3({n}) = {d3} against the exact {}", e["d3"]);
            checked += 1;
        }
    }
    assert_eq!(checked, 52, "the exact sizes from 2 to 100");
    // d2(2) = 2/√π exactly; the grid gives it to 15 digits.
    assert!((range_constants(2).0 * std::f64::consts::PI.sqrt() / 2.0 - 1.0).abs() < 1e-14);
    // Against the exact c4, v1's formula is right to its own bound: the two log-gammas, about
    // (n/2)·ln(n/2) each, cancel, so a unit in their last place is ε·(n/2)·ln(n/2) of c4. That is
    // also how far the app's WebAssembly and Pyodide can part, since their ln differs by an ulp at
    // a few percent of arguments: 12 digits up to n ≈ 2,000, 1e-11 at 10⁴, 1e-8 at 10⁷. Past 1,000
    // values c4 now takes the ratio's own series, exact to a few units in the last place, so v1's
    // values are held there only to v1's bound.
    let bound = |n: f64| 4.0 * f64::EPSILON * (1.0 + n / 2.0 * (n / 2.0).ln());
    for pair in REFERENCES["c4"].as_array().unwrap() {
        let (n, expected) = (pair[0].as_f64().unwrap(), pair[1].as_f64().unwrap());
        let near = n > 1000.0 && (c4(n) / expected - 1.0).abs() <= bound(n);
        assert!(agrees(c4(n), expected) || near, "c4({n}) = {} against v1's {expected}", c4(n));
    }
    let mut sizes = 0;
    for (n, e) in exact.as_object().unwrap() {
        let n: f64 = n.parse().unwrap();
        let want = e["c4"].as_f64().unwrap();
        assert!((c4(n) / want - 1.0).abs() <= bound(n), "c4({n}) = {} against the exact {want}", c4(n));
        sizes += 1;
    }
    assert_eq!(sizes, 52);
}

#[test]
fn fits_v1s_least_squares_line() {
    for case in REFERENCES["line_fit"].as_array().unwrap() {
        let (x, y) = (numbers(&case["x"]), numbers(&case["y"]));
        let LineFit { r, intercept, slope, s, rsq } = line_fit(&x, &y);
        let fit = &case["fit"];
        // Only + − × ÷ and √, after NumPy's sums, so bit for bit.
        for (name, actual, key) in
            [("r", r, "r"), ("intercept", intercept, "Intercept"), ("slope", slope, "Slope"), ("S", s, "S"), ("R-sq", rsq, "R-sq")]
        {
            let want = number(&fit[key]);
            assert!(actual.to_bits() == want.to_bits() || (actual.is_nan() && want.is_nan()), "{name} of {x:?}: {actual} against {want}");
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

#[test]
fn takes_quantiles_at_rank_n_plus_1_p_as_numpy() {
    let cases = REFERENCES["quantile_weibull"].as_array().unwrap();
    assert!(cases.len() >= 30);
    for case in cases {
        let sorted = numbers(&case["sorted"]);
        for (p, q) in numbers(&case["p"]).into_iter().zip(numbers(&case["q"])) {
            assert_eq!(np_quantile_weibull(&sorted, p).to_bits(), q.to_bits(), "p = {p} of {} values", sorted.len());
        }
        assert_eq!(np_median(&sorted).to_bits(), case["median"].as_f64().unwrap().to_bits(), "the median of {} values", sorted.len());
    }
    assert!(np_median(&[]).is_nan());
    // Below rank 1 and above rank n, the smallest and largest value.
    assert_eq!(np_quantile_weibull(&[1.0, 2.0, 3.0], 0.1), 1.0);
    assert_eq!(np_quantile_weibull(&[1.0, 2.0, 3.0], 0.9), 3.0);
    assert!(np_quantile_weibull(&[], 0.5).is_nan());
}

#[test]
fn sorts_as_the_standard_library_does() {
    let mut state = 20261207_u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    for n in [0, 1, 2, 3, 4, 5, 7, 8, 9, 16, 17, 100, 1000, 1023, 1025] {
        let values: Vec<f64> = (0..n).map(|_| if next() < 0.3 { (next() * 5.0).floor() } else { (next() - 0.5) * 1e6 }).collect();
        let (mut ours, mut theirs) = (values.clone(), values);
        sort_floats(&mut ours);
        theirs.sort_by(f64::total_cmp);
        assert_eq!(
            ours.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            theirs.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            "{n} values"
        );
    }
    let mut special = [0.0, f64::NAN, -0.0, f64::INFINITY, -1.0, f64::NEG_INFINITY];
    sort_floats(&mut special);
    assert_eq!(format!("{special:?}"), "[-inf, -1.0, -0.0, 0.0, inf, NaN]");
}

#[test]
fn inverts_the_normal_as_python_statistics() {
    let cases = REFERENCES["normal_inv_cdf"].as_array().unwrap();
    assert!(cases.len() > 400);
    for case in cases {
        let (p, x) = (case[0].as_f64().unwrap(), case[1].as_f64().unwrap());
        assert_eq!(normal_inv_cdf(p).to_bits(), x.to_bits(), "inv_cdf({p})");
    }
    // Python raises an error outside (0, 1); here that is NaN.
    for p in [0.0, 1.0, -0.5, 2.0, f64::NAN] {
        assert!(normal_inv_cdf(p).is_nan(), "{p}");
    }
}

#[test]
fn correlates_as_numpy_corrcoef() {
    let cases = REFERENCES["corrcoef"].as_array().unwrap();
    assert_eq!(cases.len(), 24);
    let floats = |v: &Value| v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect::<Vec<_>>();
    for case in cases {
        let (x, y, r) = (floats(&case["x"]), floats(&case["y"]), case["r"].as_f64().unwrap());
        // NumPy here sums its products with BLAS; Pyodide's, like this one, in a plain loop.
        let found = np_corrcoef(&x, &y);
        assert!((found - r).abs() <= 8.0 * f64::EPSILON, "corrcoef: {found} against {r} for {x:?}");
        assert!((-1.0..=1.0).contains(&found));
    }
}

#[test]
fn takes_the_log_of_the_normal_probability_as_scipy() {
    let cases = REFERENCES["log_ndtr"].as_array().unwrap();
    assert!(cases.len() > 300);
    let mut worst = 0.0_f64;
    for case in cases {
        let (x, expected) = (case[0].as_f64().unwrap(), case[1].as_f64().unwrap());
        // SciPy's erfc and the libm crate's part by up to 10 ulps here. Past x = 8, where
        // the value is −erfc(x/√2)/2 and below 1e-15, both carry the rounding of exp(−x²/2): at x = 30,
        // SciPy is 5.7e-14 from mpmath's 40 digits, glibc's erfc 1.8e-14, the libm crate's 3e-14.
        let found = log_ndtr(x);
        let error = (found - expected).abs() / expected.abs();
        let tolerance = if x > 8.0 { 1e-13 } else { 16.0 * f64::EPSILON };
        if x <= 8.0 {
            worst = worst.max(error / f64::EPSILON);
        }
        assert!(error <= tolerance, "log_ndtr({x}): {found} against {expected}");
    }
    eprintln!("log_ndtr: up to x = 8, at worst {worst:.1} ulps from SciPy");
    assert!(log_ndtr(f64::NAN).is_nan());
    assert_eq!(log_ndtr(f64::INFINITY), 0.0);
}

#[test]
fn takes_skewness_and_kurtosis_as_scipy() {
    let cases = REFERENCES["skew_kurtosis"].as_array().unwrap();
    assert_eq!(cases.len(), 25);
    for case in cases {
        let x: Vec<f64> = case["x"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        for (found, expected) in [(skew_unbiased(&x), &case["skew"]), (kurtosis_unbiased(&x), &case["kurtosis"])] {
            match expected.as_f64() {
                // NumPy's pow and this one part by an ulp; a third or fourth power of a deviation,
                // averaged, keeps that to a few ulps of the result.
                Some(expected) => {
                    assert!((found - expected).abs() <= 1e-14 * expected.abs().max(1.0), "{found} against {expected} for {x:?}")
                }
                None => assert!(found.is_nan(), "{found} for {x:?}"),
            }
        }
    }
}

#[test]
fn sums_the_binomial_with_half_as_scipy() {
    let cases = REFERENCES["binom_half_cdf"].as_array().unwrap();
    let mut worst = 0.0_f64;
    for case in cases {
        let n = case["n"].as_u64().unwrap();
        let expected: Vec<f64> = case["cdf"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let found: Vec<f64> = binomial_half_cdfs(n).collect();
        assert_eq!(found.len(), expected.len());
        for (k, (found, expected)) in found.iter().zip(&expected).enumerate() {
            let error = if *expected == 0.0 { found.abs() } else { (found - expected).abs() / expected };
            // The median's interval reads 1 − 2·cdf, where a cdf below 1e-12 is lost to rounding;
            // far below it (2.7e-226 at n = 1075) the two part by up to 1e-13.
            let tolerance = if *expected >= 1e-12 { 1e-13 } else { 1e-11 };
            if *expected >= 1e-12 {
                worst = worst.max(error);
            }
            assert!(error < tolerance, "binom.cdf({k}, {n}, 0.5): {found} against {expected}");
        }
    }
    eprintln!("binom.cdf(k, n, 0.5): from 1e-12 up, at worst {worst:.1e} from SciPy");
}

#[test]
fn takes_the_t_distribution_as_scipy() {
    // Each case: SciPy's value and the exact one (mpmath, 40 digits). This holds to the exact value
    // within 1e-14; SciPy's own t.ppf parts from it by up to 1.2e-13 near p = ½, so against SciPy the
    // bound is 2e-13.
    let mut worst = [0.0_f64; 4];
    for (key, slot) in [("t_sf", 2), ("t_ppf", 0)] {
        for case in REFERENCES[key].as_array().unwrap() {
            let (x, df) = (case[0].as_f64().unwrap(), case[1].as_f64().unwrap());
            let (scipy, exact) = (case[2].as_f64().unwrap(), case[3].as_f64().unwrap());
            let found = if key == "t_ppf" { t_quantile(x, df) } else { t_upper_tail(x, df) };
            let (to_exact, to_scipy) = ((found - exact).abs() / exact.abs(), (found - scipy).abs() / scipy.abs());
            (worst[slot], worst[slot + 1]) = (worst[slot].max(to_exact), worst[slot + 1].max(to_scipy));
            assert!(to_exact < 1e-14, "{key}({x}, {df}): {found}, exactly {exact}");
            assert!(to_scipy < 2e-13, "{key}({x}, {df}): {found}, SciPy {scipy}");
        }
    }
    eprintln!("t.ppf at worst {:.1e} from exact, {:.1e} from SciPy; t.sf {:.1e} and {:.1e}", worst[0], worst[1], worst[2], worst[3]);
    assert!(t_quantile(0.0, 5.0).is_nan() && t_quantile(0.95, 0.0).is_nan());
    assert_eq!(t_quantile(0.5, 7.0), 0.0);
}

#[test]
fn ndtr_is_scipys_normal_cumulative_probability() {
    // scipy.special.ndtr (SciPy 1.18.1), each side of 1/√2 and far into both tails. Its erf and erfc
    // are Cephes', ours the libm crate's: they part by a few ulps in the lower tail (30 at most out
    // to −10 over 20,000 points, R4b's probe), well inside 1e-13.
    let cases = [
        (-37.5, 4.605353009581954e-308),
        (-20.0, 2.7536241186061556e-89),
        (-8.0, 6.22096057427174e-16),
        (-4.5, 3.3976731247300535e-06),
        (-1.0, 0.15865525393145707),
        (-0.5, 0.3085375387259869),
        (0.0, 0.5),
        (0.3, 0.6179114221889526),
        (0.75, 0.7733726476231317),
        (1.0, 0.8413447460685429),
        (2.5, 0.9937903346742238),
        (4.5, 0.9999966023268753),
        (8.0, 0.9999999999999993),
        (9.0, 1.0),
    ];
    for (x, expected) in cases {
        let found = ndtr(x);
        assert!((found - expected).abs() <= 1e-13 * expected, "ndtr({x}) = {found}, SciPy {expected}");
    }
    // Near 1 it rounds as SciPy does, 1 − ½·erfc(x/√2), exactly.
    assert_eq!(ndtr(4.5), 0.9999966023268753);
}

#[test]
#[allow(clippy::excessive_precision, reason = "mpmath's values, to 20 digits")]
fn binomial_pmf_keeps_its_digits_for_large_counts() {
    // C(n, k) p^k (1 − p)^(n − k) by mpmath at 50 digits. The density from ln Γ terms (v1's
    // `binomial_pdf`) parts from these by 1e-12 at n = 1000, where the terms near 5,900 cancel;
    // Loader's saddle-point method, like Boost's (SciPy's binom.pmf), keeps about 15 digits.
    let cases = [
        (3.0, 1000.0, 0.01, 0.0073932227782228452633),
        (8.0, 1000.0, 0.01, 0.11282406866670626679),
        (10.0, 1000.0, 0.01, 0.12574021112620737993),
        (30.0, 1000.0, 0.01, 1.4179959906581918595e-7),
        (0.0, 1000.0, 0.01, 0.000043171247410658241911),
        (1000.0, 1000.0, 0.999, 0.36769542477096371772),
        (500.0, 1000.0, 0.5, 0.025225018178360801907),
        (3.0, 10.0, 0.3, 0.266827932),
        (0.0, 10.0, 0.3, 0.02824752490000000448),
        (10.0, 10.0, 0.3, 5.9048999999999978147e-6),
        (7.0, 20.0, 0.5, 0.0739288330078125),
        (12345.0, 100000.0, 0.1234, 0.0038306404726962530242),
        (1.0, 1.0, 0.5, 0.5),
        (150.0, 200.0, 0.73, 0.052909978208052913077),
    ];
    for (k, n, p, expected) in cases {
        let found = binomial_pmf(k, n, p);
        assert!((found - expected).abs() <= 2e-15 * expected, "{k} of {n} at {p}: {found} against {expected}");
    }
    // The ends: certain outcomes, and nothing outside 0 to n.
    assert_eq!(binomial_pmf(0.0, 10.0, 0.0), 1.0);
    assert_eq!(binomial_pmf(3.0, 10.0, 0.0), 0.0);
    assert_eq!(binomial_pmf(10.0, 10.0, 1.0), 1.0);
    assert_eq!(binomial_pmf(9.0, 10.0, 1.0), 0.0);
    assert_eq!(binomial_pmf(0.0, 0.0, 0.4), 1.0);
    assert_eq!(binomial_pmf(11.0, 10.0, 0.4), 0.0);
}

/// Student's t past t²/ν = the largest double: the tail is 1/(π t) for one degree of freedom
/// (P(T > t) = atan(1/t)/π), and 0, not NaN, where it underflows. The tail is exp of about
/// −ν/2·2 ln t, near −690 at 1e300, whose rounding exp magnifies to a few units in the 13th digit.
#[test]
fn t_tail_past_an_overflowing_square() {
    for t in [1e150, 1e160, 1e200, 1e300] {
        let exact = 1.0 / (std::f64::consts::PI * t);
        let found = t_upper_tail(t, 1.0);
        assert!(((found - exact) / exact).abs() < 5e-13, "t = {t}: {found} against {exact}");
    }
    assert_eq!(t_upper_tail(1e200, 3.0), 0.0);
    assert_eq!(t_upper_tail(f64::INFINITY, 3.0), 0.0);
}
