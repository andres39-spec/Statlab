//! Repairable systems (P11), held to scripts/references/repairableSystems.py (exact fractions and
//! mpmath at 40 digits from the definitions): the Learn article's compressor, the e-Handbook's
//! reliability improvement test, Nelson's valve seats, seeded random fleets and the edges.

use serde_json::{Value, json};
use statlab_core::recurrent::anderson_darling_tail;
use statlab_engine::repairable::{RepairableInput, repairable_systems};

fn file() -> Value {
    let text =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/repairable-systems.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn run(input: &Value) -> Result<Value, String> {
    let input: RepairableInput = serde_json::from_value(input.clone()).unwrap();
    repairable_systems(&input).map(|out| serde_json::to_value(out).unwrap()).map_err(|e| e.to_string())
}

/// The largest gap between what the engine gives and the reference, over every number of it.
fn worst(path: &str, got: &Value, want: &Value, found: &mut (f64, String)) {
    match want {
        Value::Object(fields) => {
            for (key, want) in fields {
                worst(&format!("{path}.{key}"), &got[key], want, found);
            }
        }
        Value::Array(items) => {
            assert_eq!(got.as_array().map(Vec::len), Some(items.len()), "{path}");
            for (i, want) in items.iter().enumerate() {
                worst(&format!("{path}[{i}]"), &got[i], want, found);
            }
        }
        Value::Number(_) => {
            let want = want.as_f64().unwrap();
            let gap = got.as_f64().map_or(f64::INFINITY, |got| {
                // Sums that can cancel are known to the size of what they add.
                let floor = if path.ends_with(".z") || path.ends_with(".a2") || path.contains(".difference.") {
                    0.1
                } else if path.ends_with(".chi") || path.ends_with(".logLikelihood") {
                    1e-2
                } else {
                    1e-300
                };
                (got - want).abs() / want.abs().max(floor)
            });
            if gap > found.0 {
                *found = (gap, format!("{path}: {got} against {want}"));
            }
        }
        _ => assert_eq!(got, want, "{path}"),
    }
}

#[test]
fn matches_the_reference_cases() {
    let file = file();
    let cases = file["cases"].as_array().unwrap();
    assert!(cases.len() >= 26);
    let mut failed = Vec::new();
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let got = run(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut found = (0.0, String::new());
        worst(name, &got, &case["expected"], &mut found);
        println!("{:.1e} {}", found.0, found.1);
        if found.0 > 1e-11 {
            failed.push(found.1);
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn anderson_and_darlings_limit_keeps_its_digits() {
    for pair in file()["andersonDarling"].as_array().unwrap() {
        let (x, want) = (pair[0].as_f64().unwrap(), pair[1].as_f64().unwrap());
        let got = anderson_darling_tail(x);
        assert!((got - want).abs() <= 2e-14 * want, "{x}: {got} against {want}");
    }
    assert_eq!(anderson_darling_tail(0.0), 1.0);
    assert!(anderson_darling_tail(700.0) > 0.0 && anderson_darling_tail(700.0) < 1e-300);
    assert_eq!(anderson_darling_tail(f64::INFINITY), 0.0);
}

fn compressor() -> Value {
    json!({
        "systems": [{
            "times": [1850, 2270, 2890, 3120, 3130, 3320, 3570, 3620, 3640, 4020, 4410, 4800, 4880, 5560, 5980],
            "end": 6000,
        }],
        "ahead": 1000,
    })
}

/// Every number the Learn article works, as it prints it.
#[test]
fn the_articles_compressor_to_every_digit_it_prints() {
    let got = run(&compressor()).unwrap();
    let group = &got["groups"][0];
    let fixed = |v: &Value, digits: usize| format!("{:.digits$}", v.as_f64().unwrap());
    let fit = &group["fit"];
    assert_eq!(fixed(&fit["shape"]["estimate"], 2), "2.00");
    assert_eq!(format!("{:.2e}", fit["lambda"].as_f64().unwrap()), "4.34e-7");
    assert_eq!((fixed(&fit["exactShape"]["lower"], 2), fixed(&fit["exactShape"]["upper"], 2)), ("1.12".to_owned(), "3.12".to_owned()));
    let mil = &group["trend"]["pooled"]["mil"];
    assert_eq!((fixed(&mil["chi"], 2), mil["df"].as_u64(), fixed(&mil["p"], 3)), ("15.03".to_owned(), Some(30), "0.021".to_owned()));
    assert_eq!(fixed(&group["trend"]["pooled"]["laplace"]["p"], 3), "0.072");
    assert_eq!(fixed(&fit["at"][0]["intensity"]["estimate"], 4), "0.0050");
    assert_eq!(fixed(&fit["at"][0]["mtbf"]["estimate"], 0), "200");
    assert_eq!(fixed(&fit["ahead"]["estimate"], 1), "5.4");
    let steady = run(&{
        let mut input = compressor();
        input["model"] = json!("poisson");
        input
    })
    .unwrap();
    assert_eq!(fixed(&steady["groups"][0]["fit"]["mtbf"]["estimate"], 0), "400");
}

#[test]
fn refuses_what_it_cannot_follow() {
    let refused = |input: Value, says: &str| {
        let error = run(&input).unwrap_err();
        assert!(error.contains(says), "{error}");
    };
    refused(json!({ "systems": [] }), "no systems");
    refused(json!({ "systems": [{ "times": [], "end": 100 }] }), "No system in one of the groups was repaired");
    refused(json!({ "systems": [{ "times": [100, 100], "end": 100 }] }), "runs off to infinity");
    refused(json!({ "systems": [{ "times": [40, 100], "end": 90 }] }), "after the end");
    refused(json!({ "systems": [{ "times": [0], "end": 90 }] }), "above 0");
    refused(
        json!({ "systems": [{ "times": [5], "end": 5, "failure": true }], "method": "conditional" }),
        "no repair is left before the end",
    );
    refused(json!({ "systems": [{ "times": [5, 5], "end": 9 }], "method": "least-squares" }), "two ages or more");
    refused(json!({ "systems": [{ "times": [5], "end": 9, "costs": [-1] }] }), "cost of at least 0");
    // One repair at the end with another system's before it has a finite shape.
    assert!(run(&json!({ "systems": [{ "times": [100], "end": 100, "failure": true }, { "times": [], "end": 200 }] })).is_ok());
}

/// A hundred thousand repairs, and seeded fleets in every shape, without a panic, a NaN or a wait.
#[test]
fn takes_large_and_odd_fleets() {
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut draw = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut fitted = 0;
    for round in 0..3000 {
        let groups = 1 + (draw() * 3.0) as usize;
        let scale = [1.0, 1e-150, 1e150, 1e9, 1e-3][round % 5];
        let systems: Vec<Value> = (0..groups + (draw() * 6.0) as usize)
            .map(|i| {
                let end = (1.0 + (draw() * 9.0).floor()) * scale;
                let count = (draw() * 5.0) as usize;
                let mut times: Vec<f64> = (0..count).map(|_| end * (1.0 - (draw() * 8.0).floor() / 8.0)).collect();
                times.sort_by(f64::total_cmp);
                let failure = draw() < 0.4 && times.last() == Some(&end);
                let costs: Vec<f64> = times.iter().map(|_| (draw() * 4.0).floor() * 10.0).collect();
                let mut system = json!({ "times": times, "end": end, "failure": failure, "group": i % groups });
                if round % 2 == 0 {
                    system["costs"] = json!(costs);
                }
                system
            })
            .collect();
        let input = json!({
            "systems": systems,
            "model": if round % 7 == 0 { "poisson" } else { "power-law" },
            "method": (["ml", "conditional", "least-squares"][round % 3]),
            "level": ([0.95, 0.5, 0.9999][round % 3]),
            "at": [scale * 3.0],
            "ahead": scale,
        });
        fitted += usize::from(run(&input).is_ok());
    }
    assert!(fitted > 1000, "{fitted}");
    // One system with 100,000 repairs, and 10,000 systems with ten each.
    let many: Vec<f64> = (1..=100_000).map(|k| f64::from(k).powf(0.7)).collect();
    assert!(run(&json!({ "systems": [{ "times": many, "end": many[99_999], "failure": true }] })).is_ok());
    let fleet: Vec<Value> = (0..10_000)
        .map(|i| {
            let end = 500.0 + draw() * 500.0;
            let mut times: Vec<f64> = (0..10).map(|_| end * draw().max(1e-9)).collect();
            times.sort_by(f64::total_cmp);
            json!({ "times": times, "end": end, "group": i % 2 })
        })
        .collect();
    assert!(run(&json!({ "systems": fleet })).is_ok());
}
