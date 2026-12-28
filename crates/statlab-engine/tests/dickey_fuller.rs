//! The augmented Dickey-Fuller test (P11), held to scripts/references/dickeyFuller.py (mpmath at 60
//! digits with MacKinnon's published surfaces, checked there against statsmodels), with the edges.

use serde_json::{Value, json};
use statlab_engine::run;

const COMMAND: &str = "stat.time-series.dickey-fuller";

fn test(input: &Value) -> Value {
    let out = run(COMMAND, &input.to_string()).unwrap_or_else(|error| panic!("{error}: {input}"));
    serde_json::from_str(&out).unwrap()
}

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/dickey-fuller.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

fn hold(what: &str, got: &Value, want: &Value) {
    match (got.as_f64(), want.as_f64()) {
        (Some(a), Some(b)) => assert!(a == b || (a - b).abs() <= 1e-12 * b.abs(), "{what}: {a} against {b}"),
        _ => assert_eq!(got, want, "{what}"),
    }
}

#[test]
fn matches_the_reference_cases() {
    let cases = cases();
    assert!(cases.len() >= 30);
    for case in &cases {
        let name = case["name"].as_str().unwrap();
        let (got, want) = (test(&case["input"]), &case["output"]);
        for key in ["n", "most", "lags", "used", "df", "sigma", "tau", "p", "bound"] {
            hold(&format!("{name}: {key}"), &got[key], &want[key]);
        }
        for (i, value) in want["critical"].as_array().unwrap().iter().enumerate() {
            hold(&format!("{name}: critical value {i}"), &got["critical"][i]["value"], value);
        }
        let estimates = got["estimates"].as_array().unwrap();
        assert_eq!(estimates.len(), want["estimates"].as_array().unwrap().len(), "{name}");
        for (i, row) in estimates.iter().enumerate() {
            for (key, from) in [("estimate", "estimates"), ("se", "se"), ("t", "t")] {
                hold(&format!("{name}: {key} {i}"), &row[key], &want[from][i]);
            }
        }
        let table = want["table"].as_array().unwrap();
        assert_eq!(got["table"].as_array().unwrap().len(), table.len(), "{name}");
        for (i, row) in table.iter().enumerate() {
            for key in ["lags", "aic", "bic", "tau", "used", "t", "p"] {
                hold(&format!("{name}: {key} of row {i}"), &got["table"][i][key], &row[key]);
            }
        }
    }
}

#[test]
fn the_verdict_follows_the_critical_value() {
    for case in cases() {
        let got = test(&case["input"]);
        let alpha = case["input"]["alpha"].as_f64().unwrap_or(0.05);
        let (tau, p) = (got["tau"].as_f64().unwrap(), got["p"].as_f64().unwrap());
        // Between two levels with critical values, the p-value decides only where they leave it open.
        let below = |c: &Value| tau <= c["value"].as_f64().unwrap();
        let rows = got["critical"].as_array().unwrap();
        let level = |c: &Value| c["alpha"].as_f64().unwrap();
        let expected = match rows.iter().find(|c| level(c) == alpha) {
            Some(own) => below(own),
            None if rows.iter().any(|c| level(c) < alpha && below(c)) => true,
            None if rows.iter().any(|c| level(c) > alpha && !below(c)) => false,
            None => p < alpha,
        };
        assert_eq!(got["rejected"], json!(expected), "{}", case["name"]);
    }
}

#[test]
fn units_origin_and_sign_do_not_matter() {
    let base = &cases()[1]["input"];
    let got = test(base);
    let change = |f: &dyn Fn(f64) -> f64| {
        let mut input = base.clone();
        input["values"] = base["values"].as_array().unwrap().iter().map(|v| json!(f(v.as_f64().unwrap()))).collect();
        test(&input)
    };
    assert_eq!(change(&|v| v * 2f64.powi(500))["tau"], got["tau"]);
    let turned = change(&|v| -v);
    hold("turned upside down", &turned["tau"], &got["tau"]);
    hold("its trend", &json!(-turned["estimates"][1]["estimate"].as_f64().unwrap()), &got["estimates"][1]["estimate"]);
}

#[test]
fn refuses_what_it_cannot_test() {
    let values: Vec<f64> = (0..12).map(|i| f64::from(i * i % 7)).collect();
    let says = |change: Value, start: &str| {
        let mut input = json!({ "values": values });
        for (key, value) in change.as_object().unwrap() {
            input[key] = value.clone();
        }
        let got = run(COMMAND, &input.to_string()).unwrap_err().to_string();
        assert!(got.starts_with(start), "{got}");
    };
    says(json!({ "values": [null] }), "The series has no values.");
    says(
        json!({ "values": [1.0, null, 2.0] }),
        "The Dickey-Fuller test needs a value in every row between the first and the last; row 2 is empty.",
    );
    says(json!({ "values": values[..9] }), "The Dickey-Fuller test needs at least 10 values, after any differences.");
    says(json!({ "values": (0..20).map(f64::from).collect::<Vec<_>>() }), "Every change from one value to the next is the same");
    says(json!({ "choice": "given" }), "Give the number of lagged changes.");
    says(json!({ "choice": "given", "lags": 5 }), "A series of 12 values has room for at most 3 lagged changes in this regression.");
    says(json!({ "choice": "best" }), "The number of lagged changes is chosen by AIC, by BIC");
    says(json!({ "terms": "cubic" }), "The regression has no constant, a constant, a trend or a quadratic trend.");
    says(json!({ "alpha": 0.0 }), "The significance level must lie between 0 and 1.");
    says(json!({ "difference": 3 }), "Take at most 2 differences before this test.");
    // Alternating values: the change is always minus twice the level.
    let swing: Vec<f64> = (0..20).map(|i| if i % 2 == 0 { 3.0 } else { -3.0 }).collect();
    says(json!({ "values": swing, "terms": "none" }), "The regression fits the changes exactly");
}

#[test]
fn damaged_inputs_end_in_numbers_or_a_refusal() {
    let mut state = 88172645463325252u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut tested = 0;
    for round in 0..600 {
        let n = 1 + (next() * 45.0) as usize;
        let mut last = 0.0;
        let mut values: Vec<Value> = (0..n)
            .map(|_| {
                last = last * 0.8 + next() - 0.5;
                json!((last * 1000.0f64).round() / 100.0)
            })
            .collect();
        for _ in 0..(next() * 4.0) as usize {
            let at = (next() * n as f64) as usize;
            let odd = [
                Value::Null,
                json!(0.0),
                json!(1e300),
                json!(-1.7e308),
                json!(5e-324),
                json!(1e9 + next()),
                json!(1e-160),
                values[0].clone(),
            ];
            values[at] = odd[(next() * 8.0) as usize].clone();
        }
        if next() < 0.15 {
            let step = (next() * 4.0).floor();
            values = (0..n).map(|t| json!((t as f64 * step) % 5.0)).collect();
        }
        let pick = |x: f64, from: &[&str]| json!(from[(x * from.len() as f64) as usize]);
        let input = json!({
            "values": values, "terms": pick(next(), &["none", "constant", "trend", "quadratic"]), "choice": pick(next(), &["aic", "bic", "t", "given"]),
            "lags": if next() < 0.5 { Value::Null } else { json!((next() * 8.0) as usize) }, "difference": (next() * 3.0) as usize, "alpha": 0.05,
        });
        if let Ok(out) = run(COMMAND, &input.to_string()) {
            tested += 1;
            let got: Value = serde_json::from_str(&out).unwrap();
            assert!(got["tau"].as_f64().is_some(), "{round}: {input}");
            let p = got["p"].as_f64().unwrap();
            assert!((0.0..=1.0).contains(&p), "{round}: {p}");
        }
    }
    assert!(tested > 150, "{tested}");
}

#[test]
fn the_learn_article_prints_the_engine_s_numbers() {
    // content/learn/<lang>/augmented-dickey-fuller-test.md: the quench tank.
    let shows = |what: &str, got: &Value, places: usize, printed: &str| {
        assert_eq!(format!("{:.places$}", got.as_f64().unwrap()), printed, "{what}");
    };
    let values = cases().into_iter().find(|c| c["name"] == "The Learn article: quench tank").unwrap()["input"]["values"].clone();
    let ask = |change: Value| {
        let mut input = json!({ "values": values });
        for (key, value) in change.as_object().unwrap() {
            input[key] = value.clone();
        }
        test(&input)
    };
    let level = ask(json!({}));
    assert_eq!((&level["most"], &level["lags"], &level["used"]), (&json!(10), &json!(1), &json!(58)));
    for (row, [estimate, se]) in [["2.7021", "1.3826"], ["-0.0891", "0.0452"], ["0.4823", "0.1214"]].iter().enumerate() {
        shows("coefficient", &level["estimates"][row]["estimate"], 4, estimate);
        shows("standard error", &level["estimates"][row]["se"], 4, se);
    }
    shows("tau", &level["tau"], 2, "-1.97");
    shows("p", &level["p"], 3, "0.300");
    for (row, printed) in ["-3.55", "-2.91", "-2.59"].iter().enumerate() {
        shows("critical value", &level["critical"][row]["value"], 2, printed);
    }
    for (k, printed) in ["-0.932", "-1.970", "-1.902", "-1.836", "-1.544"].iter().enumerate() {
        shows("tau by lagged changes", &ask(json!({ "choice": "given", "lags": k }))["tau"], 3, printed);
    }
    let trend = ask(json!({ "terms": "trend" }));
    shows("tau with a trend", &trend["tau"], 2, "-3.13");
    shows("its p", &trend["p"], 4, "0.0996");
    shows("its 5% value", &trend["critical"][1]["value"], 2, "-3.49");
    shows("its 10% value", &trend["critical"][2]["value"], 2, "-3.17");
    let changes = ask(json!({ "difference": 1 }));
    assert_eq!((&changes["lags"], &changes["used"]), (&json!(0), &json!(58)));
    shows("the changes' pull", &changes["estimates"][1]["estimate"], 3, "-0.577");
    shows("the changes' tau", &changes["tau"], 2, "-4.78");
    shows("their 1% value", &changes["critical"][0]["value"], 2, "-3.55");
}
