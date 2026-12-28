//! Distribution analysis of life data (P11), held to scripts/references/lifeDistribution.py (mpmath
//! at 60 digits; Meeker and Escobar's shock absorbers, Lawless's ball bearings, the e-Handbook's
//! sections 8.2.1.5, 8.4.1.3 and 8.4.5.1 and the 6-MP trial among its cases) and to the Learn
//! article's fan bearings, with the edges the data can take.

use serde_json::{Value, json};
use statlab_engine::run;

const COMMAND: &str = "stat.reliability.distribution";

fn call(input: &Value) -> Result<Value, String> {
    run(COMMAND, &input.to_string()).map(|text| serde_json::from_str(&text).unwrap()).map_err(|e| e.to_string())
}

/// Every number the reference gives, against the engine's: relative to itself, or to `floor` where
/// that is larger (a statistic near 0, a location near 0).
struct Differences {
    limit: f64,
    worst: (f64, String),
    failures: Vec<String>,
}

impl Differences {
    fn new(limit: f64) -> Differences {
        Differences { limit, worst: (0.0, String::new()), failures: Vec::new() }
    }

    fn compare(&mut self, path: &str, got: &Value, want: &Value, floor: f64) {
        match want {
            Value::Object(map) => {
                // An estimate near 0 beside its own error is held to that error.
                let floor = match (map.get("estimate").and_then(Value::as_f64), map.get("se").and_then(Value::as_f64)) {
                    (Some(e), Some(se)) => e.abs().max(se),
                    _ => floor,
                };
                for (key, value) in map {
                    // The reference does not say why a fit is refused where it gives none.
                    if key == "refused" && value.is_null() {
                        continue;
                    }
                    self.compare(&format!("{path}.{key}"), &got[key.as_str()], value, floor);
                }
            }
            Value::Array(items) => {
                if got.as_array().map(Vec::len) != Some(items.len()) {
                    self.failures.push(format!("{path}: {} items for {}", got.as_array().map_or(0, Vec::len), items.len()));
                    return;
                }
                for (i, item) in items.iter().enumerate() {
                    self.compare(&format!("{path}[{i}]"), &got[i], item, floor);
                }
            }
            Value::Number(number) => {
                let want = number.as_f64().unwrap();
                let Some(have) = got.as_f64() else {
                    self.failures.push(format!("{path}: {got} for {want}"));
                    return;
                };
                let gap = (have - want).abs() / want.abs().max(floor).max(1e-300);
                if gap > self.worst.0 {
                    self.worst = (gap, format!("{path}: {have} for {want}"));
                }
                if gap > self.limit {
                    self.failures.push(format!("{path}: {have} for {want}, {gap:.1e}"));
                }
            }
            _ if got != want => self.failures.push(format!("{path}: {got} for {want}")),
            _ => {}
        }
    }

    fn done(self) {
        println!("{:.2e} at {}", self.worst.0, self.worst.1);
        assert!(
            self.failures.is_empty(),
            "{} differences:\n{}",
            self.failures.len(),
            self.failures[..self.failures.len().min(30)].join("\n")
        );
    }
}

#[test]
fn reproduces_the_references() {
    let path = std::env::var("LIFE_REFERENCE")
        .unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/life-distribution.json").to_owned());
    let cases: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert!(cases.len() > 60);
    let mut differences = Differences::new(2e-11);
    for case in &cases {
        let name = case["name"].as_str().unwrap();
        // A threshold near a billion is a double, a tenth of a millionth of a unit from the next, and
        // the shape and scale follow it.
        differences.limit = if name == "least squares, a billion off" { 1e-7 } else { 2e-11 };
        match call(&case["input"]) {
            Ok(got) => differences.compare(name, &got, &case["result"], 0.0),
            // Where every sample is refused, the reference has no fit.
            Err(message) => differences.failures.push(format!("{name}: {message}")),
        }
    }
    differences.done();
}

fn right(failures: &[f64], running: &[f64]) -> Value {
    let start: Vec<f64> = failures.iter().chain(running).copied().collect();
    let end: Vec<Option<f64>> = failures.iter().map(|t| Some(*t)).chain(running.iter().map(|_| None)).collect();
    json!({ "start": start, "end": end })
}

const FANS: [f64; 9] = [455.0, 760.0, 935.0, 1080.0, 1195.0, 1310.0, 1440.0, 1570.0, 1785.0];

fn fans(analysis: &str, families: &[&str]) -> Value {
    json!({
        "analysis": analysis, "samples": [right(&FANS, &[2000.0; 3])], "families": families,
        "percents": [1, 10], "times": [1000], "confidence": 0.95,
    })
}

fn fit(result: &Value) -> &Value {
    &result["samples"][0]["fit"]
}

fn shown(value: &Value, decimals: usize) -> String {
    format!("{:.decimals$}", value.as_f64().unwrap())
}

/// Every number the Learn article prints of its 12 fan bearings.
#[test]
fn reproduces_the_learn_article() {
    let result = call(&fans("fit", &["weibull"])).unwrap();
    let ml = fit(&result);
    assert_eq!(shown(&ml["parameters"][0]["estimate"], 2), "2.37");
    assert_eq!(shown(&ml["parameters"][1]["estimate"], 0), "1683");
    assert_eq!([shown(&ml["parameters"][0]["lower"], 2), shown(&ml["parameters"][0]["upper"], 2)], ["1.35", "4.15"]);
    assert_eq!([shown(&ml["percentiles"][0]["estimate"], 0), shown(&ml["percentiles"][1]["estimate"], 0)], ["241", "650"]);
    assert_eq!(shown(&ml["survival"][0]["survival"]["estimate"], 3), "0.747");
    assert_eq!(shown(&ml["mean"]["estimate"], 0), "1491");
    assert_eq!(shown(&ml["logLikelihood"], 2), "-73.42");
    assert_eq!(shown(&ml["correlation"], 3), "0.996");
    // The curve's grid passes 1,000 hours: 2000 × 1.25 / 100 hours a step.
    assert_eq!(ml["curve"]["time"][40], json!(1000.0));
    assert_eq!(shown(&ml["curve"]["hazard"][40], 5), "0.00069");
    let percents: Vec<String> =
        ml["points"]["percent"].as_array().unwrap().iter().map(|p| format!("{:.4}", p.as_f64().unwrap() / 100.0)).collect();
    assert_eq!(percents, ["0.0565", "0.1371", "0.2177", "0.2984", "0.3790", "0.4597", "0.5403", "0.6210", "0.7016"]);

    let mut input = fans("fit", &["weibull"]);
    input["method"] = json!("ls");
    let result = call(&input).unwrap();
    let ls = fit(&result);
    assert_eq!(shown(&ls["parameters"][0]["estimate"], 2), "2.33");
    assert_eq!(shown(&ls["parameters"][1]["estimate"], 0), "1639");
    assert_eq!(shown(&ls["percentiles"][1]["estimate"], 0), "624");

    let result = call(&fans("compare", &["weibull", "lognormal", "exponential"])).unwrap();
    let fits = &result["samples"][0]["fits"];
    let values: Vec<String> = (0..3).map(|i| shown(&fits[i]["logLikelihood"], 2)).collect();
    assert_eq!(values, ["-73.42", "-73.16", "-76.64"]);
    assert_eq!([shown(&fits[1]["b10"]["estimate"], 0), shown(&fits[2]["b10"]["estimate"], 0)], ["685", "194"]);

    // What StatLab prints beside the B10 and the share still running.
    assert_eq!([shown(&ml["b10"]["lower"], 0), shown(&ml["b10"]["upper"], 0)], ["359", "1179"]);
    let alive = &ml["survival"][0]["survival"];
    assert_eq!([shown(&alive["lower"], 3), shown(&alive["upper"], 3)], ["0.473", "0.892"]);
    // Twelve that all ran 2,000 hours, the shape assumed.
    let mut input = fans("fit", &["weibull"]);
    input["samples"] = json!([right(&[], &[2000.0; 12])]);
    input["assumed"] = json!(2.37);
    let result = call(&input).unwrap();
    let promise = &result["samples"][0]["promise"];
    assert_eq!(shown(&promise["b10"], 0), "1390");
    assert_eq!(shown(&promise["parameters"][1]["least"], 0), "3592");
}

fn message(input: &Value) -> String {
    call(input).unwrap_err()
}

#[test]
fn refuses_what_has_no_answer_and_says_why() {
    let one = |sample: Value, family: &str| json!({ "analysis": "fit", "samples": [sample], "families": [family] });
    assert!(message(&one(right(&[], &[100.0, 200.0]), "weibull")).starts_with("No unit failed"));
    assert!(message(&one(right(&[5.0, 5.0, 5.0], &[]), "weibull")).starts_with("One single failure time"));
    assert!(message(&one(right(&[-1.0, 5.0], &[]), "lognormal")).contains("times above 0"));
    let left = json!({ "start": [null, null], "end": [5.0, 6.0] });
    assert!(message(&one(left, "weibull")).starts_with("Every unit had failed by its first look"));
    let backwards = json!({ "start": [7.0], "end": [6.0] });
    assert!(message(&one(backwards, "weibull")).contains("before it was last seen running"));
    let half = json!({ "start": [7.0, 8.0], "end": [7.0, 8.0], "count": [1.5, 1.0] });
    assert!(message(&one(half, "weibull")).starts_with("Frequencies must be whole"));
    assert!(message(&one(right(&[1.0], &[]), "gumbel")).contains("no life distribution of that name"));
    let mut assumed = one(right(&[1.0, 2.0], &[]), "weibull3");
    assumed["assumed"] = json!(2.0);
    assert!(message(&assumed).starts_with("An assumed shape"));
    let mut modes = fans("modes", &["weibull"]);
    modes["modes"] = json!(2);
    assert!(message(&modes).starts_with("Every failed unit needs what failed"));
    let mut below = fans("survival", &[]);
    below["samples"][0]["start"][0] = json!(-1.0);
    below["samples"][0]["end"][0] = json!(-1.0);
    assert!(message(&below).starts_with("Times on test"));
    let empty = json!({ "analysis": "fit", "samples": [{ "start": [], "end": [] }], "families": ["weibull"] });
    assert_eq!(message(&empty), "A sample has no times.");
}

/// Units that differ only in when they began: a sample of records of weight 1, or fewer records with
/// frequencies, in any order, gives the same fit.
#[test]
fn frequencies_and_order_change_nothing() {
    let alone = call(&json!({ "analysis": "fit", "families": ["lognormal"], "times": [3], "percents": [10],
        "samples": [right(&[2.0, 2.0, 4.0, 5.0, 5.0, 5.0, 9.0], &[4.0, 9.0, 9.0, 9.0])] }))
    .unwrap();
    let counted = call(&json!({ "analysis": "fit", "families": ["lognormal"], "times": [3], "percents": [10],
        "samples": [{ "start": [9, 9, 5, 4, 4, 2, 7], "end": [null, 9, 5, 4, null, 2, 7], "count": [3, 1, 3, 1, 1, 2, 0] }] }))
    .unwrap();
    let mut differences = Differences::new(1e-13);
    differences.compare("", &counted, &alone, 0.0);
    differences.done();
}

/// Times a billion off, near the ends of the doubles or in other units give the same shape and the
/// same chances.
#[test]
fn units_change_only_the_times() {
    let mut input = fans("fit", &["weibull"]);
    let plain = call(&input).unwrap();
    for factor in [1e150, 1e-150, 1.0 / 24.0] {
        for key in ["start", "end"] {
            for v in input["samples"][0][key].as_array_mut().unwrap() {
                if let Some(t) = v.as_f64() {
                    *v = json!(t * factor);
                }
            }
        }
        input["times"] = json!([1000.0 * factor]);
        let scaled = call(&input).unwrap();
        for path in ["/parameters/0/estimate", "/parameters/0/se", "/survival/0/survival/lower", "/correlation", "/andersonDarling"] {
            let (a, b) = (fit(&plain).pointer(path).unwrap().as_f64().unwrap(), fit(&scaled).pointer(path).unwrap().as_f64().unwrap());
            assert!((a / b - 1.0).abs() < 1e-11, "{factor:e} {path}: {a} and {b}");
        }
        input = fans("fit", &["weibull"]);
    }
    // A straight line far from 0, where only the location moves.
    let far: Vec<f64> = FANS.iter().map(|t| 1e9 + t).collect();
    let near = call(&fans("fit", &["normal"])).unwrap();
    let mut input = fans("fit", &["normal"]);
    input["samples"] = json!([right(&far, &[1e9 + 2000.0; 3])]);
    input["times"] = json!([1e9 + 1000.0]);
    let off = call(&input).unwrap();
    for path in ["/parameters/1/estimate", "/survival/0/survival/estimate", "/iqr/upper", "/andersonDarling"] {
        let (a, b) = (fit(&near).pointer(path).unwrap().as_f64().unwrap(), fit(&off).pointer(path).unwrap().as_f64().unwrap());
        assert!((a / b - 1.0).abs() < 1e-11, "a billion off {path}: {a} and {b}");
    }
}

/// A system of one mode is its mode, and a test without a failure keeps its promise.
#[test]
fn one_way_to_fail_is_the_plain_fit() {
    let mut input = fans("modes", &["weibull"]);
    input["modes"] = json!(1);
    input["samples"][0]["mode"] = json!([0, 0, 0, 0, 0, 0, 0, 0, 0, null, null, null]);
    let modes = call(&input).unwrap();
    let plain = call(&fans("fit", &["weibull"])).unwrap();
    let mut differences = Differences::new(1e-9);
    for key in ["median", "b10", "mean", "percentiles", "survival"] {
        differences.compare(key, &modes["samples"][0]["system"][key], &fit(&plain)[key], 0.0);
    }
    differences.done();
    assert_eq!(modes["samples"][0]["without"], json!([]));
}

fn damaged(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    (*seed >> 11) as f64 / (1u64 << 53) as f64
}

/// Thousands of small, odd and damaged inputs: every one gives a result with numbers in it or a
/// reason, never a panic, a NaN or a wait.
#[test]
fn damaged_inputs_never_break_it() {
    let families = [
        "weibull",
        "lognormal",
        "exponential",
        "loglogistic",
        "weibull3",
        "lognormal3",
        "exponential2",
        "loglogistic3",
        "smallest-extreme",
        "largest-extreme",
        "normal",
        "logistic",
    ];
    let mut seed = 20_261_227u64;
    let (mut given, mut refused) = (0, 0);
    let rounds = if cfg!(debug_assertions) { 1500 } else { 20_000 };
    for round in 0..rounds {
        let mut r = || damaged(&mut seed);
        let odd = [0.0f64, -1.0, 1e-300, 1e300, 1e-9, 1e9, 5.0, 5.0, 1.7e308];
        let samples: Vec<Value> = (0..1 + (r() * 2.5) as usize)
            .map(|_| {
                let n = (r() * r() * 14.0) as usize;
                let scale = if r() < 0.1 { odd[(r() * 9.0) as usize].abs() } else { 100.0 };
                let (mut start, mut end, mut count, mut mode) = (vec![], vec![], vec![], vec![]);
                let looks = r() < 0.3;
                for _ in 0..n {
                    let mut t = (r() * 20.0).ceil() / 20.0 * scale * if r() < 0.3 { 1.0 } else { 0.5 + r() };
                    if r() < 0.02 {
                        t = odd[(r() * 9.0) as usize];
                    }
                    let kind = r();
                    let (a, b) = if kind < 0.5 {
                        (Some(t), Some(t))
                    } else if kind < 0.8 || !looks {
                        (Some(t), None)
                    } else if kind < 0.87 {
                        (None, Some(t))
                    } else {
                        (Some(t), Some(t + r() * scale * 0.4))
                    };
                    start.push(a);
                    end.push(b);
                    count.push(if r() < 0.9 { 1.0 } else { (r() * 5.0).floor() });
                    mode.push(b.map(|_| (r() * 3.0) as usize));
                }
                json!({ "start": start, "end": end, "count": count, "mode": mode })
            })
            .collect();
        let analysis = ["fit", "fit", "compare", "survival", "modes"][(r() * 5.0) as usize];
        let chosen: Vec<&str> =
            if analysis == "compare" { families[..(1.0 + r() * 11.0) as usize].to_vec() } else { vec![families[(r() * 12.0) as usize]] };
        let mut input = json!({
            "analysis": analysis, "samples": samples, "families": chosen, "modes": 3, "percents": [0.1, 10, 99.9], "times": [50, 0, 1e6],
            "method": if r() < 0.7 { "ml" } else { "ls" }, "confidence": ([0.95, 0.5, 0.9999][(r() * 3.0) as usize]),
            "estimate": if r() < 0.7 { "kaplan-meier" } else { "actuarial" },
            "positions": (["median", "herd-johnson", "modified-km", "km"][(r() * 4.0) as usize]),
        });
        if r() < 0.2 {
            input["assumed"] = json!(([0.01, 0.5, 2.0, 50.0][(r() * 4.0) as usize]));
        }
        let start = std::time::Instant::now();
        match call(&input) {
            Ok(result) => {
                given += 1;
                assert_eq!(result["analysis"], json!(analysis));
            }
            Err(reason) => {
                refused += 1;
                assert!(reason.ends_with('.'), "{round}: {reason}\n{input}");
            }
        }
        assert!(start.elapsed().as_secs() < 20, "{round}: {:?}\n{input}", start.elapsed());
    }
    println!("{given} given, {refused} refused");
    assert!(given > rounds / 3);
}
