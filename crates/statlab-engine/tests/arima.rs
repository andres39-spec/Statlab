//! ARIMA and the best ARIMA (P11), held to scripts/references/arima.py: every estimate at 50 digits
//! from the covariance matrix itself, checked there against the NIST/SEMATECH e-Handbook's airline
//! model (section 6.4.4.10) and R's own reference output for `lh` and `USAccDeaths`; with the edges,
//! what must not change the answer, and a few thousand damaged inputs.

use serde_json::{Value, json};
use statlab_engine::run;

const ARIMA: &str = "stat.time-series.arima";
const BEST: &str = "stat.time-series.best-arima";

fn references() -> Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/arima.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn fit(input: &Value) -> Value {
    let out = run(ARIMA, &input.to_string()).unwrap_or_else(|error| panic!("{error}: {input}"));
    serde_json::from_str(&out).unwrap()
}

fn refused(command: &str, input: &Value) -> String {
    run(command, &input.to_string()).unwrap_err().to_string()
}

fn numbers(value: &Value) -> Vec<Option<f64>> {
    value.as_array().unwrap().iter().map(Value::as_f64).collect()
}

/// The largest gap between two lists, relative to the larger of the value expected and `floor`; a
/// number missing on one side only is infinitely far.
fn gap(got: &[Option<f64>], want: &[Option<f64>], floor: f64) -> f64 {
    assert_eq!(got.len(), want.len());
    got.iter()
        .zip(want)
        .map(|(a, b)| match (a, b) {
            (Some(a), Some(b)) if a == b => 0.0,
            (Some(a), Some(b)) => (a - b).abs() / b.abs().max(floor),
            (None, None) => 0.0,
            _ => f64::INFINITY,
        })
        .fold(0.0, f64::max)
}

fn of(rows: &Value, key: &str) -> Vec<Option<f64>> {
    rows.as_array().unwrap().iter().map(|row| row[key].as_f64()).collect()
}

#[test]
fn matches_the_reference_cases() {
    let refs = references();
    let cases = refs["cases"].as_array().unwrap();
    assert!(cases.len() >= 35);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let (got, want) = (fit(&case["input"]), &case["output"]);
        let hold = |what: &str, got: &[Option<f64>], want: &[Option<f64>], floor: f64| {
            let off = gap(got, want, floor);
            assert!(off < 1e-12, "{name}: {what} {off:e}: {got:?} against {want:?}");
        };
        for key in ["used", "df", "ss", "ms", "logLikelihood", "aic", "aicc", "bic"] {
            hold(key, &[got[key].as_f64()], &[want[key].as_f64()], 0.0);
        }
        let estimates = &got["estimates"];
        hold("estimates", &of(estimates, "estimate"), &numbers(&want["estimates"]), 0.0);
        hold("standard errors", &of(estimates, "se"), &numbers(&want["se"]), 0.0);
        let tested = want["t"].as_array().unwrap().len();
        hold("t", &of(estimates, "t")[..tested], &numbers(&want["t"]), 0.0);
        hold("p", &of(estimates, "p")[..tested], &numbers(&want["p"]), 0.0);
        for (a, b) in got["correlations"].as_array().unwrap().iter().zip(want["correlations"].as_array().unwrap()) {
            hold("correlations", &numbers(a), &numbers(b), 1.0);
        }
        // A residual is held to the residuals' spread, a fit to the values' size.
        let (lost, sigma) = (got["n"].as_u64().unwrap() - got["used"].as_u64().unwrap(), got["sigma"].as_f64().unwrap());
        hold("residuals", &numbers(&got["residuals"])[lost as usize..], &numbers(&want["residuals"]), sigma);
        hold("fits", &numbers(&got["fits"])[lost as usize..], &numbers(&want["fits"]), 0.0);
        for key in ["lag", "q", "df", "p"] {
            hold("Ljung and Box", &of(&got["ljungBox"], key), &of(&want["ljungBox"], key), 0.0);
        }
        let roots: Vec<Option<f64>> = ["ar", "sar", "ma", "sma"].iter().map(|key| got["roots"][key].as_f64()).collect();
        hold("roots", &roots, &numbers(&want["roots"]), 0.0);
        assert_eq!(got["held"], want["held"], "{name}");
        if !want["forecasts"].is_null() {
            for key in ["period", "forecast", "se", "lower", "upper"] {
                hold(key, &of(&got["forecasts"], key), &of(&want["forecasts"], key), sigma);
            }
        }
    }
}

#[test]
fn matches_the_search_for_the_best_model() {
    let refs = references();
    let key = |m: &Value| {
        let n = |k: &str| m[k].as_u64().unwrap();
        (m["constant"].as_bool().unwrap(), n("ar"), n("ma"), n("seasonalAr"), n("seasonalMa"))
    };
    for case in refs["best"].as_array().unwrap() {
        let got: Value = serde_json::from_str(&run(BEST, &case["input"].to_string()).unwrap()).unwrap();
        let models = got["models"].as_array().unwrap();
        let wanted = case["models"].as_array().unwrap();
        assert_eq!(models.len(), wanted.len(), "{}", case["name"]);
        for want in wanted {
            let model = models.iter().find(|m| key(m) == key(want)).unwrap();
            for measure in ["logLikelihood", "aic", "aicc", "bic"] {
                let off = gap(&[model[measure].as_f64()], &[want[measure].as_f64()], 0.0);
                assert!(off < 1e-12, "{} {want}: {measure} {}", case["name"], model[measure]);
            }
            assert_eq!(model["held"], want["held"], "{} {want}", case["name"]);
        }
        let best = &models[got["best"].as_u64().unwrap() as usize];
        assert_eq!(key(best), key(&case["best"]), "{}", case["name"]);
        // The chosen model's results are ARIMA's own for it.
        let mut input = case["input"].clone();
        for (to, from) in [("ar", "ar"), ("ma", "ma"), ("seasonalAr", "seasonalAr"), ("seasonalMa", "seasonalMa"), ("constant", "constant")]
        {
            input[to] = best[from].clone();
        }
        let alone = fit(&input);
        for part in ["estimates", "ss", "logLikelihood", "ljungBox"] {
            assert_eq!(alone[part], got[part], "{}: {part}", case["name"]);
        }
    }
}

/// xorshift, for seeded series.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn normal(&mut self) -> f64 {
        (0..12).map(|_| self.next()).sum::<f64>() - 6.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() * n as f64) as usize
    }
}

fn walk(rng: &mut Rng, n: usize) -> Vec<f64> {
    let (mut level, mut shock) = (20.0, 0.0);
    (0..n)
        .map(|t| {
            let a = rng.normal();
            level += 0.3 * a - 0.2 * shock;
            shock = a;
            ((level + a + 2.0 * ((t % 4) as f64 - 1.5)) * 100.0).round() / 100.0
        })
        .collect()
}

#[test]
fn a_larger_model_never_fits_worse() {
    let mut rng = Rng(77);
    for round in 0..2 {
        let values = walk(&mut rng, 30);
        let input = json!({
            "values": values, "difference": round, "seasonalDifference": 0, "period": 4, "mostAr": 1, "mostMa": 1,
            "mostSeasonalAr": 1, "mostSeasonalMa": 1, "mostTerms": 4, "constant": "both",
        });
        let got: Value = serde_json::from_str(&run(BEST, &input.to_string()).unwrap()).unwrap();
        let models = got["models"].as_array().unwrap();
        assert_eq!(models.len(), 32);
        let order = |m: &Value| ["ar", "ma", "seasonalAr", "seasonalMa"].map(|k| m[k].as_u64().unwrap());
        for small in models {
            for large in models {
                let kept = small["constant"].as_bool() <= large["constant"].as_bool();
                let inside = kept && order(small).iter().zip(order(large)).all(|(a, b)| *a <= b);
                // A larger model whose best lies at the edge, where its parts cancel, is given at its
                // best point inside and says so.
                let inside = inside && large["edge"] != json!(true);
                if let (true, Some(a), Some(b)) = (inside, small["logLikelihood"].as_f64(), large["logLikelihood"].as_f64()) {
                    assert!(b > a - 1e-7, "{small} above {large}");
                }
            }
        }
        // The best has the least AICc of all.
        let least = models.iter().filter_map(|m| m["aicc"].as_f64()).fold(f64::INFINITY, f64::min);
        assert!((got["aicc"].as_f64().unwrap() - least).abs() < 1e-9);
    }
}

#[test]
fn finds_the_narrow_peaks() {
    // A cycle the series happens to hold, where a factor of each part nearly cancels: the likelihood's
    // best peak is about 2π/n wide. The Show-code Python's own search, from other starts, ends there too
    // (the engine once stopped 0.05 lower).
    let values: &[f64] = &[
        12.01, 10.25, 11.14, 11.4, 9.52, 9.33, 9.89, 9.97, 9.12, 10.87, 9.6, 12.13, 7.59, 9.47, 9.63, 10.56, 9.21, 11.19, 10.56, 8.41, 8.8,
        9.68, 9.44, 11.04, 11.58, 8.9, 8.98, 9.73, 8.93, 9.92, 11.29, 9.4, 8.09, 9.29, 9.34, 11.89, 11.89, 9.43, 9.03, 9.79, 9.05, 12.45,
        10.53, 10.02, 11.07, 8.43, 11.46, 11.44,
    ];
    let got = fit(&json!({ "values": values, "ar": 2, "ma": 2, "seasonalAr": 1, "seasonalMa": 1, "period": 6 }));
    assert!((got["logLikelihood"].as_f64().unwrap() + 67.61605933901969).abs() < 1e-9, "{}", got["logLikelihood"]);
    assert_eq!(got["held"], json!(["ma"]));

    // Two peaks 0.0033 apart. At the best a moving average root stands on the unit circle, where a
    // double's rounding of the likelihood, some 4e-9, once made the search take the other.
    let values: &[f64] = &[
        -0.77, 0.76, 0.13, -0.84, 1.0, 0.34, -0.01, 1.75, 1.18, -0.84, 0.04, -0.22, -0.88, 1.0, 0.27, -0.04, -0.03, -0.49, -2.41, -0.21,
        0.09, -0.8, -2.72, -1.86, -0.31, 0.26, 0.14, -0.67, 0.84, -0.18, 0.6, 0.02, -1.05, -0.71, -1.34, 0.75, -0.27, -0.09, -1.1, -2.08,
        -0.8, 0.76, 0.84, 0.8, -0.13, -1.63, 0.94, -0.05, -0.22,
    ];
    let got = fit(&json!({ "values": values, "ar": 2, "ma": 2, "seasonalAr": 1, "seasonalMa": 1, "period": 6 }));
    assert!((got["logLikelihood"].as_f64().unwrap() + 61.87590977331).abs() < 1e-9, "{}", got["logLikelihood"]);
    assert_eq!(got["held"], json!(["ma"]));

    // A series about 50 with no constant: an autoregressive root a hair inside the unit circle stands
    // in for the mean, at a true peak and not at the edge.
    let values: &[f64] = &[
        51.2, 50.72, 48.25, 51.04, 50.19, 49.11, 46.44, 50.81, 51.58, 50.22, 50.07, 51.3, 53.38, 48.12, 48.38, 48.33, 50.42, 49.79, 48.18,
        51.07, 51.59, 52.98, 49.59, 50.79, 53.13, 50.56, 48.06, 46.94, 50.87, 49.21, 46.81, 49.18, 50.79, 52.97, 48.91, 49.88, 53.47, 50.6,
        48.79, 48.19, 48.36, 49.27, 48.54, 49.95, 50.16, 50.8, 52.19, 52.86, 52.19, 50.72, 50.68, 48.43, 48.14, 47.1, 47.65, 50.18, 49.51,
        51.0, 52.45, 52.24, 53.23, 48.7, 50.12, 47.23, 48.09, 47.95, 44.89, 49.95, 51.34, 50.63, 50.29, 52.86, 55.61, 48.84, 46.95,
    ];
    let got = fit(&json!({ "values": values, "ar": 1, "ma": 1, "seasonalAr": 1, "period": 6, "constant": false }));
    assert!((got["logLikelihood"].as_f64().unwrap() + 119.50054865955988).abs() < 1e-9, "{}", got["logLikelihood"]);
    let root = got["estimates"][0]["estimate"].as_f64().unwrap();
    assert!((1.0 - root - 1.2592485e-7).abs() < 1e-13, "{root}");

    // Least squares that fall away to the edge, where the search once stopped on its way out and gave
    // coefficients of a series that would grow without end.
    let values: &[f64] = &[
        12.07, 11.74, 11.8, 11.39, 14.39, 12.9, 13.59, 13.23, 16.48, 14.09, 15.25, 13.91, 15.66, 12.55, 12.79, 6.51, 2.36, -6.87, -13.65,
        -28.19, -40.0, -56.07, -70.28, -93.21, -114.04, -136.71, -157.68, -186.2, -211.76, -239.21, -264.75, -296.57, -326.27, -356.02,
        -384.76, -420.31, -455.6, -487.89, -519.14, -556.84, -595.29, -629.94, -664.37, -705.44, -748.73, -785.86, -823.11, -866.77,
        -912.57, -950.71, -989.18, -1034.31, -1081.28, -1119.56, -1158.54, -1205.36, -1253.41, -1292.22, -1332.97, -1382.53, -1432.66,
        -1473.55, -1517.52, -1569.04, -1621.14, -1665.94, -1715.93, -1772.55, -1830.72, -1883.07, -1940.93, -2007.36, -2075.95, -2138.61,
        -2207.5, -2286.72, -2369.55, -2446.91, -2530.95, -2625.81, -2725.69, -2820.83, -2923.19, -3038.11, -3157.9, -3273.32, -3395.99,
        -3532.4, -3673.32, -3809.88,
    ];
    let input = json!({
        "values": values, "ar": 2, "difference": 1, "ma": 1, "seasonalDifference": 1, "period": 4, "method": "leastSquares",
    });
    assert!(refused(ARIMA, &input).contains("has no lowest point"));
}

#[test]
fn units_and_signs_carry_through() {
    let mut rng = Rng(5);
    let values = walk(&mut rng, 60);
    let input = |values: Vec<f64>| json!({ "values": values, "ar": 1, "difference": 1, "seasonalMa": 1, "period": 4, "forecasts": 4 });
    let base = fit(&input(values.clone()));
    for power in [400, -400] {
        let unit = 2f64.powi(power);
        let got = fit(&input(values.iter().map(|v| v * unit).collect()));
        let (a, b) = (&got["estimates"], &base["estimates"]);
        assert_eq!(a[0], b[0]);
        assert_eq!(a[1], b[1]);
        assert_eq!(a[2]["estimate"].as_f64().unwrap(), b[2]["estimate"].as_f64().unwrap() * unit);
        assert_eq!(a[2]["p"], b[2]["p"]);
        for key in ["forecast", "se", "lower", "upper"] {
            assert_eq!(got["forecasts"][3][key].as_f64().unwrap(), base["forecasts"][3][key].as_f64().unwrap() * unit);
        }
        assert_eq!(got["ljungBox"], base["ljungBox"]);
    }
    // Turned upside down, the terms stay and the constant and the forecasts change sign.
    let got = fit(&input(values.iter().map(|v| -v).collect()));
    let close = |a: &Value, b: f64| assert!((a.as_f64().unwrap() - b).abs() < 1e-12 * b.abs().max(1.0), "{a} against {b}");
    close(&got["estimates"][0]["estimate"], base["estimates"][0]["estimate"].as_f64().unwrap());
    close(&got["estimates"][2]["estimate"], -base["estimates"][2]["estimate"].as_f64().unwrap());
    close(&got["forecasts"][3]["lower"], -base["forecasts"][3]["upper"].as_f64().unwrap());
}

#[test]
fn starting_values_are_tried_and_change_nothing_good() {
    let refs = references();
    let case = refs["cases"].as_array().unwrap().iter().find(|c| c["name"] == "Series G in logarithms, ARIMA(0,1,1)(0,1,1)12").unwrap();
    let mut input = case["input"].clone();
    let plain = fit(&input);
    input["start"] = json!([0.9, -0.8]);
    let got = fit(&input);
    assert_eq!(got["estimates"], plain["estimates"]);
    input["start"] = json!([0.9]);
    assert_eq!(refused(ARIMA, &input), "Give 2 starting values, one for each term, or none.");
    input["start"] = json!([0.9, 1.4]);
    assert!(refused(ARIMA, &input).starts_with("These starting values describe a series that would grow"));
}

#[test]
fn refuses_what_it_cannot_fit() {
    let values = json!([3.0, 4.0, 2.0, 5.0, 4.5, 3.5, 6.0, 5.5]);
    let says = |change: Value, start: &str| {
        let mut input = json!({ "values": values, "ar": 1 });
        for (key, value) in change.as_object().unwrap() {
            input[key] = value.clone();
        }
        let got = refused(ARIMA, &input);
        assert!(got.starts_with(start), "{got}");
    };
    says(json!({ "values": [null, null] }), "The series has no values.");
    says(json!({ "values": [null, 4.2] }), "The series has a single value");
    says(
        json!({ "values": [1.0, 2.0, null, 4.0, 5.0] }),
        "ARIMA needs a value in every row between the first and the last; row 3 is empty.",
    );
    says(
        json!({ "values": [null, 1.0, null, 4.0, 5.0] }),
        "ARIMA needs a value in every row between the first and the last; row 3 is empty.",
    );
    says(json!({ "values": [7.0, 7.0, 7.0, 7.0, 7.0] }), "Every value is the same");
    says(json!({ "values": [1.1, 2.2, 3.3, 4.4, 5.5, 6.6], "difference": 1 }), "After the differences every value is the same");
    says(json!({ "difference": 4 }), "Take at most 3 differences and 2 seasonal ones.");
    says(json!({ "difference": 3, "values": [1.0, 2.0, 4.0, 3.0] }), "These differences use up 3 values and the series has 4");
    says(json!({ "ar": 6 }), "Ask for at most 5 terms of each kind and 3 seasonal ones.");
    says(json!({ "ar": 4, "ma": 2 }), "The model estimates 7 numbers and the differences leave 8 values; it needs at least 9.");
    says(json!({ "ar": 0, "seasonalAr": 1, "period": 9 }), "The model looks back 9 periods and the differences leave 8 values");
    says(json!({ "ar": 0, "seasonalAr": 1, "period": 1 }), "The length of the season must be a whole number from 2 to 366.");
    says(json!({ "origin": 0, "forecasts": 1 }), "The forecasts can start from row 1 to row 8.");
    says(json!({ "origin": 9, "forecasts": 1 }), "The forecasts can start from row 1 to row 8.");
    says(json!({ "forecasts": 1001 }), "Ask for at most 1000 forecasts.");
    says(json!({ "confidence": 1.0 }), "The confidence level must lie between 0 and 100%.");
    says(json!({ "method": "moments" }), "The method is maximum likelihood or least squares.");
    // A plain difference too many: the sum of squares falls all the way to the unit circle.
    let refs = references();
    let case = refs["cases"].as_array().unwrap().iter().find(|c| c["name"] == "A series differenced once too often").unwrap();
    let mut input = case["input"].clone();
    input["method"] = json!("leastSquares");
    assert!(refused(ARIMA, &input).starts_with("The sum of squares has no lowest point"));
    let best = json!({ "values": values, "difference": 1, "mostAr": 1, "mostMa": 1, "mostTerms": 2, "criterion": "r2" });
    assert_eq!(refused(BEST, &best), "The criterion is AICc, AIC or BIC.");
}

#[test]
fn damaged_inputs_end_in_numbers_or_a_refusal() {
    // No panic, no number that is not one (serde_json writes those as null, so each part is looked
    // at), and nothing slow.
    let mut rng = Rng(2027);
    let rounds = 150;
    let mut fitted = 0;
    for round in 0..rounds {
        let n = 1 + rng.below(40);
        let mut values: Vec<Value> = walk(&mut rng, n).iter().map(|v| json!(v)).collect();
        for _ in 0..rng.below(4) {
            let at = rng.below(n);
            values[at] = match rng.below(9) {
                0 => Value::Null,
                1 => json!(0.0),
                2 => json!(1e300),
                3 => json!(-1.7e308),
                4 => json!(5e-324),
                5 => json!(1e9 + rng.next()),
                6 => values[0].clone(),
                7 => json!(-1e150 * rng.next()),
                _ => json!(1e-160),
            };
        }
        if rng.below(8) == 0 {
            // Few different values, or a straight line.
            let step = rng.below(3) as f64;
            values = (0..n).map(|t| json!((t as f64 * step) % 5.0)).collect();
        }
        let input = json!({
            "values": values, "ar": rng.below(3), "ma": rng.below(3), "difference": rng.below(3), "seasonalAr": rng.below(2),
            "seasonalMa": rng.below(2), "seasonalDifference": rng.below(2), "period": rng.below(8), "constant": rng.below(2) == 0,
            "method": if rng.below(4) == 0 { "leastSquares" } else { "likelihood" }, "forecasts": rng.below(5),
            "origin": if rng.below(4) == 0 { json!(1 + rng.below(n)) } else { Value::Null }, "confidence": 0.9,
        });
        if let Ok(out) = run(ARIMA, &input.to_string()) {
            fitted += 1;
            let got: Value = serde_json::from_str(&out).unwrap();
            let all = got["estimates"].as_array().unwrap();
            let small = values.iter().filter_map(Value::as_f64).all(|v| v.abs() < 1e200);
            assert!(!small || all.iter().all(|e| e["estimate"].as_f64().is_some()), "{round}: {input}");
            for e in all.iter().filter(|e| ["ar", "ma", "sar", "sma"].contains(&e["kind"].as_str().unwrap())) {
                assert!(e["estimate"].as_f64().unwrap().abs() <= 2.0 + 1e-12, "{round}: {e}");
                assert!(e["se"].is_null() || e["se"].as_f64().unwrap() > 0.0);
            }
            for root in ["ar", "sar", "ma", "sma"] {
                assert!(got["roots"][root].as_f64().is_none_or(|r| r < 1.0 + 1e-6), "{round}: {input}: {}", got["roots"]);
            }
        }
    }
    assert!(fitted > rounds / 4, "{fitted}");
}

/// A value as an article prints it.
fn shows(what: &str, got: &Value, places: usize, printed: &str) {
    assert_eq!(format!("{:.places$}", got.as_f64().unwrap()), printed, "{what}");
}

#[test]
fn the_learn_articles_print_the_engine_s_numbers() {
    let refs = references();
    let input = |list: &str, name: &str| refs[list].as_array().unwrap().iter().find(|c| c["name"] == name).unwrap()["input"].clone();
    // content/learn/<lang>/arima.md: the brightener.
    let mut bath = input("cases", "The Learn article: brightener, AR(1)");
    bath["forecasts"] = json!(6);
    let got = fit(&bath);
    for (i, [estimate, se, t]) in [["0.6622", "0.1084", "6.11"], ["1.3497", "0.4339", "3.11"]].iter().enumerate() {
        shows("estimate", &got["estimates"][i]["estimate"], 4, estimate);
        shows("standard error", &got["estimates"][i]["se"], 4, se);
        shows("t", &got["estimates"][i]["t"], 2, t);
    }
    assert!(got["estimates"][0]["p"].as_f64().unwrap() < 0.001);
    shows("p", &got["estimates"][1]["p"], 3, "0.003");
    shows("mean", &got["estimates"][2]["estimate"], 4, "3.9954");
    shows("its standard error", &got["estimates"][2]["se"], 4, "0.0448");
    for (key, places, printed) in [
        ("ss", 4, "0.6160"),
        ("ms", 5, "0.01283"),
        ("df", 0, "48"),
        ("sigma", 3, "0.113"),
        ("logLikelihood", 2, "38.68"),
        ("aicc", 2, "-70.83"),
    ] {
        shows(key, &got[key], places, printed);
    }
    for (row, [q, p]) in [["8.72", "0.648"], ["13.75", "0.934"], ["22.00", "0.957"], ["31.37", "0.961"]].iter().enumerate() {
        shows("Q", &got["ljungBox"][row]["q"], 2, q);
        shows("its p", &got["ljungBox"][row]["p"], 3, p);
    }
    let acf = ["0.059", "-0.006", "-0.085", "-0.050", "-0.028", "-0.017", "-0.046", "0.181", "0.022", "-0.103", "-0.235", "-0.141"];
    for (row, printed) in acf.iter().enumerate() {
        shows("residual autocorrelation", &got["acf"][row]["r"], 3, printed);
    }
    let ahead = [
        ["3.846", "3.624", "4.068"],
        ["3.897", "3.630", "4.163"],
        ["3.930", "3.646", "4.214"],
        ["3.952", "3.661", "4.243"],
        ["3.967", "3.673", "4.261"],
        ["3.976", "3.681", "4.272"],
    ];
    for (row, printed) in ahead.iter().enumerate() {
        for (key, printed) in ["forecast", "lower", "upper"].iter().zip(printed) {
            shows(key, &got["forecasts"][row][key], 3, printed);
        }
    }
    let mut squares = bath.clone();
    squares["method"] = json!("leastSquares");
    let got = fit(&squares);
    shows("least squares", &got["estimates"][0]["estimate"], 3, "0.677");
    shows("its standard error", &got["estimates"][0]["se"], 3, "0.114");
    shows("its mean", &got["estimates"][2]["estimate"], 3, "3.995");
    let mut two = bath;
    two["ar"] = json!(2);
    let got = fit(&two);
    for (key, places, printed) in [("estimate", 3, "-0.116"), ("se", 3, "0.146"), ("t", 2, "-0.79"), ("p", 3, "0.432")] {
        shows(key, &got["estimates"][1][key], places, printed);
    }
    shows("AICc", &got["aicc"], 2, "-69.09");

    // content/learn/<lang>/forecast-with-best-arima.md: the quench tank.
    let mut tank = input("best", "The Learn article: quench tank");
    tank["forecasts"] = json!(7);
    let got: Value = serde_json::from_str(&run(BEST, &tank.to_string()).unwrap()).unwrap();
    let printed = [
        (0, 0, ["-38.639", "79.28", "79.35", "81.35"]),
        (0, 1, ["-33.228", "70.46", "70.67", "74.61"]),
        (0, 2, ["-32.753", "71.51", "71.94", "77.74"]),
        (1, 0, ["-32.762", "69.52", "69.74", "73.68"]),
        (1, 1, ["-32.686", "71.37", "71.81", "77.60"]),
        (1, 2, ["-32.666", "73.33", "74.07", "81.64"]),
        (2, 0, ["-32.668", "71.34", "71.77", "77.57"]),
        (2, 1, ["-31.286", "70.57", "71.31", "78.88"]),
        (2, 2, ["-31.183", "72.37", "73.50", "82.75"]),
    ];
    let models = got["models"].as_array().unwrap();
    assert_eq!(models.len(), printed.len());
    for (ar, ma, row) in printed {
        let model = models.iter().find(|m| m["ar"] == json!(ar) && m["ma"] == json!(ma)).unwrap();
        shows("log-likelihood", &model["logLikelihood"], 3, row[0]);
        for (key, printed) in ["aic", "aicc", "bic"].iter().zip(&row[1..]) {
            shows(key, &model[key], 2, printed);
        }
    }
    assert_eq!((&got["ar"], &got["ma"]), (&json!(1), &json!(0)));
    for (key, places, printed) in [("estimate", 3, "0.423"), ("se", 3, "0.117"), ("t", 2, "3.62")] {
        shows(key, &got["estimates"][0][key], places, printed);
    }
    for (key, places, printed) in [("variance", 4, "0.1772"), ("ms", 4, "0.1802"), ("df", 0, "58")] {
        shows(key, &got[key], places, printed);
    }
    for (row, [q, p]) in [["13.65", "0.253"], ["20.42", "0.616"], ["39.33", "0.282"], ["51.29", "0.309"]].iter().enumerate() {
        shows("Q", &got["ljungBox"][row]["q"], 2, q);
        shows("its p", &got["ljungBox"][row]["p"], 3, p);
    }
    let ahead = [
        ["28.36", "27.53", "29.19"],
        ["28.34", "26.89", "29.79"],
        ["28.33", "26.37", "30.30"],
        ["28.33", "25.92", "30.74"],
        ["28.33", "25.53", "31.13"],
        ["28.33", "25.18", "31.47"],
        ["28.33", "24.87", "31.79"],
    ];
    for (row, printed) in ahead.iter().enumerate() {
        for (key, printed) in ["forecast", "lower", "upper"].iter().zip(printed) {
            shows(key, &got["forecasts"][row][key], 2, printed);
        }
    }
    let one = |ar: usize, ma: usize, constant: bool| {
        fit(&json!({ "values": tank["values"], "ar": ar, "difference": 1, "ma": ma, "constant": constant }))
    };
    let rich = one(2, 1, false);
    for (row, printed) in ["1.341", "-0.468", "0.926"].iter().enumerate() {
        shows("ARIMA(2,1,1)", &rich["estimates"][row]["estimate"], 3, printed);
    }
    let drift = one(1, 0, true);
    shows("the drift", &drift["estimates"][2]["estimate"], 3, "-0.044");
    shows("its standard error", &drift["estimates"][2]["se"], 3, "0.093");
    shows("its AICc", &drift["aicc"], 2, "71.73");
}
