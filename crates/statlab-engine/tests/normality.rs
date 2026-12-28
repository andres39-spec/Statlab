//! The normality tests against the reference values of scripts/references/normality.py (mpmath to
//! 30 digits, checked against SciPy and statsmodels) and its simulated critical values, with the
//! tolerances v1's Python is held to (src/analyses/normality.python.test.ts).

use serde_json::Value;
use statlab_engine::normality::{NormalityInput, NormalityTest, anderson_darling_p, kolmogorov_smirnov_p, normality_test, ryan_joiner_p};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/normality.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn relative(actual: f64, expected: f64) -> f64 {
    (actual - expected).abs() / expected.abs().max(1e-300)
}

fn values(case: &Value) -> Vec<Option<f64>> {
    case["values"].as_array().unwrap().iter().map(|v| v.as_f64()).collect()
}

fn run(values: Vec<Option<f64>>, test: NormalityTest) -> statlab_engine::normality::NormalityOutput {
    normality_test(&NormalityInput { values, test })
}

#[test]
fn reproduces_the_reference_statistics_and_p_values() {
    let refs = references();
    for (name, case) in refs["cases"].as_object().unwrap() {
        let ad = run(values(case), NormalityTest::Ad);
        assert_eq!(ad.n, case["n"].as_u64().unwrap() as usize, "{name}");
        assert!(relative(ad.mean, case["mean"].as_f64().unwrap()) < 1e-12, "{name} mean");
        assert!(relative(ad.stdev, case["stdev"].as_f64().unwrap()) < 1e-11, "{name} stdev");
        assert!(relative(ad.statistic, case["ad"]["a2"].as_f64().unwrap()) < 1e-9, "{name} A²");
        let p = case["ad"]["p"].as_f64().unwrap();
        if p < 0.005 {
            assert_eq!((ad.p, ad.bound), (0.005, Some("<")), "{name}");
        } else {
            assert!(relative(ad.p, p) < 1e-9, "{name} p {} {p}", ad.p);
        }
        let rj = run(values(case), NormalityTest::Rj);
        assert!(relative(rj.statistic, case["rj"]["r"].as_f64().unwrap()) < 1e-10, "{name} R");
        let ks = run(values(case), NormalityTest::Ks);
        assert!(relative(ks.statistic, case["ks"]["d"].as_f64().unwrap()) < 1e-10, "{name} D");
    }
}

#[test]
fn plots_each_value_at_its_median_rank_in_order() {
    let result = run(vec![Some(3.0), Some(1.0), None, Some(2.0)], NormalityTest::Ad);
    assert_eq!(result.sorted, vec![1.0, 2.0, 3.0]);
    assert_eq!(result.missing, 1);
    for (i, p) in result.percent.iter().enumerate() {
        assert!((p - 100.0 * (i as f64 + 1.0 - 0.3) / 3.4).abs() < 1e-12);
    }
}

#[test]
fn gives_no_statistic_for_fewer_than_three_values_or_values_all_the_same() {
    for test in [NormalityTest::Ad, NormalityTest::Rj, NormalityTest::Ks] {
        assert!(run(vec![Some(1.0), Some(2.0)], test).statistic.is_nan());
        let same = run(vec![Some(4.0); 4], test);
        assert!(same.statistic.is_nan() && same.p.is_nan());
        assert_eq!(same.stdev, 0.0);
        let none = run(vec![None], test);
        assert_eq!((none.n, none.missing), (0, 1));
        assert!(none.mean.is_nan() && none.stdev.is_nan());
    }
}

#[test]
fn p_values_match_simulated_critical_values() {
    let refs = references();
    let levels = [0.1, 0.05, 0.01];
    let near = |(p, bound): (f64, Option<&str>), alpha: f64, tolerance: f64| {
        if bound.is_some() { (p - alpha).abs() < 1e-10 } else { (p - alpha).abs() / alpha < tolerance }
    };
    for (n, sim) in refs["simulated"].as_object().unwrap() {
        let n: usize = n.parse().unwrap();
        let at = |key: &str, i: usize| sim[key][i].as_f64().unwrap();
        for (i, &alpha) in levels.iter().enumerate() {
            assert!(near(anderson_darling_p(at("a2", i), n), alpha, 0.12), "AD n {n} α {alpha}");
            assert!(near(ryan_joiner_p(at("r", i), n), alpha, 0.1), "RJ n {n} α {alpha}");
            assert!(near(kolmogorov_smirnov_p(at("d", i), n), alpha, 0.15), "KS n {n} α {alpha}");
        }
    }
}

#[test]
fn anderson_darling_stays_below_its_bound_for_every_large_statistic() {
    // exp(1.2937 − 5.709a + 0.0186a²) is smallest at a ≈ 153 and passes 1 past a ≈ 307, where Python's
    // math.exp also overflows from about 401.7.
    for a2 in [1.5, 10.0, 153.0, 344.1, 391.2, 921.0, 1e6, f64::INFINITY] {
        assert_eq!(anderson_darling_p(a2, 5000), (0.005, Some("<")), "A² {a2}");
    }
}

#[test]
fn writes_the_result_the_script_returns() {
    let output = statlab_engine::run("stat.basic.normality", r#"{"values": [1, 2, null, 4], "test": "ks"}"#).unwrap();
    let value: Value = serde_json::from_str(&output).unwrap();
    let mut keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["Mean", "N", "N*", "StDev", "bound", "p", "percent", "sorted", "statistic"]);
    assert_eq!(value["N*"], 1);
    let none = statlab_engine::run("stat.basic.normality", r#"{"values": [5, 5, 5], "test": "rj"}"#).unwrap();
    let none: Value = serde_json::from_str(&none).unwrap();
    assert_eq!((&none["statistic"], &none["p"], &none["bound"]), (&Value::Null, &Value::Null, &Value::Null));
}

#[test]
fn refuses_values_whose_squares_overflow_or_underflow() {
    for values in ["[1e300, 2e300, -1e300, 1.5e300]", "[0, 0, 0, 1e-300]"] {
        let input = format!(r#"{{"values": {values}, "test": "rj"}}"#);
        let error = statlab_engine::run("stat.basic.normality", &input).expect_err(values);
        assert!(error.to_string().contains("1e150") || error.to_string().contains("1e-150"), "{error}");
    }
}
