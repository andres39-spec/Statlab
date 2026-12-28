//! Binary logistic and Poisson regression against the reference values of
//! scripts/references/glmRegression.py (mpmath to 60 digits): Bliss's beetles by the three links,
//! the Challenger's O-rings, the Learn articles' solder joints and pinholes, seeded data with
//! factors, interactions, repeated settings, an aliased predictor, predictors near 1e±100 and large
//! counts; and the refusals.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/glm-regression.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn command(family: &str) -> &'static str {
    if family == "binomial" { "stat.regression.binary-logistic" } else { "stat.regression.poisson" }
}

fn fitted(command: &str, input: &Value) -> Result<Value, String> {
    run(command, &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

/// Values that are differences near a fit (residuals and their kin), measured against 1.
const NEAR_ZERO: [&str; 4] = ["residuals", "residual", "standardized", "z"];

/// Every number within 1e-12 of the reference (relative), or within 1e-11 for values near a fit
/// (an expected count of 10⁸ events, known to a rounding, moves its deviance residual by about
/// √(mμ)·ε); p-values within 1e-10, since a chi-square of 680 known to 1e-14 moves a tail of
/// 3e-142 by 680·1e-14/2 of itself.
fn agree(rust: &Value, reference: &Value, path: &str, near: bool) {
    match (rust, reference) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            let floor = if near { 1e-11 } else { 0.0 };
            let tail = path.ends_with(".p") || path.ends_with("P");
            let relative = if tail { 1e-10 } else { 1e-12 };
            assert!((a - b).abs() <= relative * b.abs() + floor, "{path}: Rust {a}, reference {b}");
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: length");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                agree(a, b, &format!("{path}[{i}]"), near);
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: keys {:?} against {:?}", a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
            for (key, b) in b {
                let a = a.get(key).unwrap_or_else(|| panic!("{path}.{key}: missing"));
                agree(a, b, &format!("{path}.{key}"), near || NEAR_ZERO.contains(&key.as_str()));
            }
        }
        _ => assert_eq!(rust, reference, "{path}"),
    }
}

#[test]
fn reproduce_the_reference_cases() {
    for case in references()["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut input = case["input"].clone();
        let family = input.as_object_mut().unwrap().remove("family").unwrap();
        let out = fitted(command(family.as_str().unwrap()), &input).unwrap_or_else(|e| panic!("{name}: {e}"));
        agree(&out, &case["output"], name, false);
    }
}

fn printed(value: &Value, shown: f64, places: i32) {
    let value = value.as_f64().unwrap();
    let scale = 10f64.powi(places);
    assert!(((value * scale).round() - shown * scale).abs() < 0.5, "{value} is not {shown} to {places} places");
}

#[test]
fn reproduce_the_learn_articles() {
    // Solder joints: 40 boards at each peak temperature.
    let out = fitted(
        "stat.regression.binary-logistic",
        &json!({"y": [18, 10, 12, 2, 3, 1], "trials": [40, 40, 40, 40, 40, 40], "continuous": [[232, 236, 240, 244, 248, 252]], "terms": [[0]], "units": [5]}),
    )
    .unwrap();
    printed(&out["coefficients"][0]["coef"], 36.54, 2);
    printed(&out["coefficients"][1]["coef"], -0.15833, 5);
    printed(&out["coefficients"][1]["se"], 0.03099, 5);
    printed(&out["regression"]["lr"], 33.62, 2);
    printed(&out["nullDeviance"], 39.09, 2);
    printed(&out["goodness"]["deviance"]["chi"], 5.47, 2);
    printed(&out["goodness"]["pearson"]["p"], 0.241, 3);
    printed(&out["ratios"][0]["ratio"], 0.453, 3);
    printed(&out["fits"][4], 0.061, 3);
    // Pinholes on 16 rolls, with the area inspected as the exposure.
    let out = fitted(
        "stat.regression.poisson",
        &json!({
            "y": [9, 9, 10, 7, 9, 10, 16, 12, 7, 1, 10, 2, 10, 8, 14, 12],
            "continuous": [[40, 40, 50, 50, 60, 60, 70, 70, 40, 40, 50, 50, 60, 60, 70, 70], [110, 130, 120, 140, 110, 130, 120, 140, 120, 140, 110, 130, 120, 140, 110, 130]],
            "exposure": [50, 60, 55, 45, 50, 60, 40, 55, 60, 50, 45, 55, 50, 60, 45, 50],
            "terms": [[0], [1]], "units": [10, 10],
        }),
    )
    .unwrap();
    printed(&out["coefficients"][1]["coef"], 0.03016, 5);
    printed(&out["coefficients"][2]["se"], 0.00751, 5);
    printed(&out["regression"]["lr"], 22.10, 2);
    printed(&out["goodness"]["pearson"]["chi"], 13.05, 2);
    printed(&out["terms"][0]["lr"], 15.93, 2);
    printed(&out["terms"][1]["lr"], 6.89, 2);
    printed(&out["ratios"][0]["upper"], 1.572, 3);
}

#[test]
fn refuse_what_cannot_be_fitted() {
    let refused = |command: &str, input: Value, message: &str| {
        let error = fitted(command, &input).unwrap_err();
        assert!(error.contains(message), "{error}");
    };
    let logistic = "stat.regression.binary-logistic";
    // Complete separation: every event above 5, every nonevent below.
    refused(logistic, json!({"y": [0, 0, 0, 1, 1, 1], "continuous": [[1, 2, 3, 6, 7, 8]], "terms": [[0]]}), "separate the events");
    // Quasi-separation: a level of a factor with no events.
    refused(
        logistic,
        json!({"y": [0, 0, 0, 1, 0, 1, 1, 0], "categorical": [{"levels": ["a", "b"], "codes": [0, 0, 0, 1, 1, 1, 1, 1]}], "terms": [[0]]}),
        "separate the events",
    );
    refused(logistic, json!({"y": [1, 1, 1], "continuous": [[1, 2, 3]], "terms": [[0]]}), "both events and nonevents");
    refused(logistic, json!({"y": [2, 0, 1], "continuous": [[1, 2, 3]], "terms": [[0]]}), "from 0 to the trials");
    refused(logistic, json!({"y": [1, 0, 1], "trials": [1, 0, 2], "continuous": [[1, 2, 3]], "terms": [[0]]}), "at least 1");
    refused(logistic, json!({"y": [1, 0, 1], "link": "probit", "continuous": [[1, 2, 3]], "terms": [[0]]}), "logit, normit or gompit");
    refused(logistic, json!({"y": [1, 0, 1], "continuous": [[1, 2, 3]], "terms": [[0]], "level": 1}), "confidence level");
    let poisson = "stat.regression.poisson";
    refused(poisson, json!({"y": [0, 0, 0], "continuous": [[1, 2, 3]], "terms": [[0]]}), "all 0");
    refused(poisson, json!({"y": [1.5, 0, 3], "continuous": [[1, 2, 3]], "terms": [[0]]}), "whole numbers");
    refused(poisson, json!({"y": [1, 0, 3], "exposure": [1, 0, 2], "continuous": [[1, 2, 3]], "terms": [[0]]}), "exposure must be above 0");
    refused(
        poisson,
        json!({"y": [1, 0, 3], "exposure": [1, 1, 2], "continuous": [[1, 2, 3]], "terms": [[0]], "predict": {"continuous": [[4]], "rows": [4]}}),
        "need an exposure",
    );
    refused(
        poisson,
        json!({"y": [1, 0, 3], "continuous": [[1, 2, 3]], "terms": [[0]], "predict": {"continuous": [[4]], "rows": [4], "exposure": [2]}}),
        "need an exposure",
    );
    refused(
        logistic,
        json!({"y": [1, 0, 1], "continuous": [[1, 2, 3]], "terms": [[0]], "predict": {"continuous": [[4]], "rows": [4], "exposure": [1]}}),
        "no exposure",
    );
    // A level whose counts are all 0 sends its mean to 0.
    refused(
        poisson,
        json!({"y": [0, 0, 0, 4, 6, 5], "categorical": [{"levels": ["a", "b"], "codes": [0, 0, 0, 1, 1, 1]}], "terms": [[0]]}),
        "run to 0",
    );
}

/// The normit's and gompit's tails fall far faster than the logit's, so their optimum can put a mean
/// within 1e-13 of 0 or 1 without any separation: such fits are made (the logit's fit decides,
/// since whether an optimum exists does not depend on the link). And counts whose zeros' means run
/// toward 0 still have an optimum when the rows with a count above 0 fix every coefficient.
#[test]
fn fit_steep_links_and_vanishing_means_that_are_not_separated() {
    // Every trial an event at the lowest settings, by the gompit link.
    let gompit = json!({
        "y": [9.0, 2.0, 23.0, 13.0, 9.0, 5.0, 1.0, 3.0, 0.0, 8.0, 6.0, 2.0, 25.0, 8.0, 6.0, 1.0, 5.0, 2.0, 44.0, 32.0],
        "trials": [9.0, 2.0, 31.0, 25.0, 9.0, 39.0, 18.0, 3.0, 19.0, 23.0, 47.0, 10.0, 25.0, 28.0, 44.0, 21.0, 18.0, 32.0, 44.0, 32.0],
        "continuous": [[1422.690591949989, 1235.7543797829076, 1866.0307132632581, 1743.0977433738817, 1394.5673365885668, 2668.3739329028285, 2799.053126813139, 1217.8112956799143, 3886.441277808416, 2144.5097100345893, 2979.8653634905513, 3624.650229029535, 367.1808487520659, 2267.064393610269, 2674.981921221844, 2957.372362493907, 2551.870980882316, 2767.6349162125043, 282.4780284537778, 826.3891589951502]],
        "terms": [[0]], "link": "gompit",
    });
    // Events by the normit link on two predictors, some means near 0.
    let normit = json!({
        "y": [0.0, 1.0, 3.0, 3.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 5.0, 0.0, 2.0, 3.0, 3.0, 0.0, 3.0, 5.0, 0.0, 2.0, 1.0, 0.0, 2.0, 2.0, 3.0, 1.0, 4.0, 0.0],
        "trials": [4.0, 4.0, 3.0, 3.0, 5.0, 5.0, 1.0, 1.0, 1.0, 5.0, 5.0, 5.0, 4.0, 3.0, 3.0, 3.0, 2.0, 3.0, 5.0, 1.0, 2.0, 1.0, 2.0, 3.0, 5.0, 3.0, 4.0, 4.0, 5.0],
        "continuous": [[143.78354220113746, -68.21354154430848, -155.52745056680843, 46.14617159088641, 158.89401860220255, 56.418851480733636, 153.3357397486931, 109.17920701943198, -138.39199248612616, -45.487214989182306, 18.665894065882064, -36.23528520908032, 208.03700583764635, 46.21181514068503, 123.7308582861296, -10.717052250133513, 55.87098784387673, -29.325775296229967, -136.8298236866341, 127.88205827225626, 130.7186135519529, 1.6020562551641122, -15.660603724475859, -188.28209898742296, 76.31632552791451, 16.795273581970953, 76.09244619261253, -72.12706943911161, 101.27942430351327], [164.37648531126175, 78.31436145137815, 57.88591375452035, -107.8098318932419, 251.6888636265365, 148.3582435875984, 42.76032669308288, 96.54219139130097, -27.278453153823023, 162.80410894482463, 154.8100524794828, -63.18142736785791, 322.240623924484, 40.8317442785951, -46.675896123921575, -78.15337510622827, 83.81976206653746, -2.664406036775368, -19.58478554380507, 26.063435636598435, -23.441171353458685, 15.767276434159342, 134.17687839856984, 131.3571395820033, 60.28319518983004, 38.78332679605709, 65.6335286306373, 74.67462461428765, 95.69807487866014]],
        "terms": [[0], [1]], "link": "normit",
    });
    for input in [&gompit, &normit] {
        let out = fitted("stat.regression.binary-logistic", input).unwrap();
        assert!(out["deviance"].as_f64().unwrap().is_finite(), "{out}");
        let mut logit = input.clone();
        logit["link"] = json!("logit");
        fitted("stat.regression.binary-logistic", &logit).unwrap();
    }
    // Counts of 5 at 0 and a million at 7 with zeros between: the means at 1 to 6 fall to 1e-21,
    // yet the line's optimum exists, where Σ(y − μ) = 0 and Σx(y − μ) = 0.
    let x: Vec<f64> = (0..8).map(f64::from).collect();
    let y = [5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1e6];
    let out = fitted("stat.regression.poisson", &json!({"y": y, "continuous": [x], "terms": [[0]]})).unwrap();
    let (a, b) = (out["coefficients"][0]["coef"].as_f64().unwrap(), out["coefficients"][1]["coef"].as_f64().unwrap());
    let mu: Vec<f64> = x.iter().map(|v| (a + b * v).exp()).collect();
    let total = y.iter().zip(&mu).map(|(y, m)| y - m).sum::<f64>();
    let moment = x.iter().zip(y.iter().zip(&mu)).map(|(x, (y, m))| x * (y - m)).sum::<f64>();
    assert!(total.abs() < 1e-6 && moment.abs() < 1e-5, "Σ(y − μ) {total}, Σx(y − μ) {moment}");
    // With a square, the zeros between two counts let the curve fall without bound: refused.
    let error = fitted("stat.regression.poisson", &json!({"y": y, "continuous": [x], "terms": [[0], [0, 0]]})).unwrap_err();
    assert!(error.contains("run off without bound"), "{error}");
}

/// Models that fit badly but have an optimum (M4 review 8): full scoring steps overshot, ran the
/// means to 0 and 1 and read that as separation; a converged optimum with a fitted chance below
/// 1e-13 counted as separation; a reduced model fitted only for one term's test refused the whole
/// analysis; and the gompit's scoring circled its optimum without settling (in mpmath too).
#[test]
fn fit_badly_fitting_models_that_have_an_optimum() {
    // x and x² on chances from 9e-5 to 0.999: mpmath at 34 digits, statsmodels and a plain
    // reweighted least squares agree; a linear program finds no separation.
    let quadratic = json!({"y": [0, 0, 50, 0, 0, 41, 0, 100, 3, 0], "trials": [100, 100, 50, 20, 20, 50, 20, 100, 100, 100],
        "continuous": [[-5, -4, 4, -2, -4, 1, -4, 4, -2, -3]], "categorical": [], "terms": [[0], [0, 0]], "link": "logit", "level": 0.95});
    let out = fitted("stat.regression.binary-logistic", &quadratic).unwrap();
    let close = |value: &Value, expected: f64, tolerance: f64| {
        let v = value.as_f64().unwrap();
        assert!((v - expected).abs() <= tolerance * expected.abs(), "{v} against {expected}");
    };
    for (j, (coef, se)) in [(-0.2680041829, 0.4647526), (1.836522944, 0.25291903), (0.003380056985, 0.13864301)].into_iter().enumerate() {
        close(&out["coefficients"][j]["coef"], coef, 1e-9);
        close(&out["coefficients"][j]["se"], se, 1e-7);
    }
    close(&out["deviance"], 2.35933332913, 1e-11);
    // The reduced model of x² alone is fitted for x's test, which it now has.
    assert!(out["terms"][0]["lr"].as_f64().is_some(), "{}", out["terms"]);

    // A converged optimum whose smallest fitted chance is about 5e-14.
    let tiny = json!({"continuous": [[0.78, 0.84, -0.71, 0.36, 0.26, -0.74, -0.66, -0.53, 0.76, -0.36, 0.17, 0.3, -1.4, 0.3, -0.18, -1.13, 0.6, 0.23, -1.95, 0.15, 0.33, 1.12, -0.11, 0.92, -0.9, 0.42, -0.44, 0.51, 0.76, 0.72], [-0.06, -1.76, 0.33, -0.79, 0.2, -0.23, -1.29, 0.74, 0.11, 0.06, 0.94, 0.18, -0.64, 0.17, -1.38, -0.54, -0.33, -0.53, -1.77, 0.71, -1.66, -1.04, 0.07, 0.05, -1.08, 1.53, -0.84, 1.03, 1.18, 0.71]], "categorical": [{"levels": ["L0", "L1", "L2"], "codes": [2, 1, 1, 1, 1, 0, 2, 0, 2, 1, 0, 2, 0, 0, 1, 0, 2, 2, 2, 0, 2, 2, 1, 0, 1, 2, 0, 1, 0, 1]}], "terms": [[0], [1], [2], [0, 0]], "level": 0.99, "link": "logit", "y": [0, 0, 1, 0, 1, 0, 0, 1, 0, 1, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1]});
    let out = fitted("stat.regression.binary-logistic", &tiny).unwrap();
    close(&out["deviance"], 11.739093, 1e-7);

    // The gompit's scoring circles this optimum; Newton's method on the observed information
    // settles where mpmath at 40 digits solves the score equations.
    let gompit = json!({"y": [200, 48, 30, 64, 19, 0, 8, 0, 0, 189, 5, 2, 9, 12, 198, 99, 92, 0, 20, 0], "trials": [200, 50, 50, 200, 20, 20, 20, 100, 200, 200, 20, 200, 20, 20, 200, 100, 200, 20, 20, 50], "continuous": [[-5.0, -2.0, 0.0, 0.0, -3.0, 5.0, 1.0, 3.0, 2.0, -2.0, 1.0, 5.0, 2.0, -1.0, -5.0, -3.0, 1.0, 4.0, -3.0, 5.0], [-5.0, -3.0, 4.0, 0.0, 2.0, 5.0, 4.0, -3.0, -5.0, 1.0, 5.0, 2.0, 5.0, -1.0, 4.0, -4.0, 5.0, -1.0, 1.0, -3.0]], "terms": [[0], [1]], "link": "gompit", "level": 0.95});
    let out = fitted("stat.regression.binary-logistic", &gompit).unwrap();
    for (j, coef) in [-0.608_441_658_058_016_8, -0.642_045_394_203_024_6, 0.091_935_681_258_777_7].into_iter().enumerate() {
        close(&out["coefficients"][j]["coef"], coef, 1e-12);
    }
    close(&out["deviance"], 170.813_161_531_066_94, 1e-13);
}
