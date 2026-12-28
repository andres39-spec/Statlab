//! One-way ANOVA's comparisons with a control (Dunnett's) and with the best (Hsu's) against
//! scripts/references/dunnettTests.py: mpmath's double integrals and exact-in-40-digits means,
//! checked there against Dunnett's tables (1955 and 1964), Montgomery's Example 3.11 and SciPy's
//! `dunnett`; the Learn article's numbers to every digit it prints; what the intervals promise of
//! each other; and the edges.

use serde_json::{Value, json};

fn run(input: &Value) -> Result<Value, String> {
    statlab_engine::run("stat.anova.one-way", &input.to_string())
        .map(|output| serde_json::from_str(&output).unwrap())
        .map_err(|error| error.to_string())
}

fn agree(actual: &Value, expected: &Value, path: &str, scale: f64) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            assert!((a - e).abs() <= 1e-12 * e.abs().max(scale), "{path}: {a} != {e}");
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}");
            for (i, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{i}]"), scale);
            }
        }
        (Value::Object(a), Value::Object(e)) => {
            // An interval's end is the difference and the half-width, which may cancel.
            let size = |key: &str| e.get(key).and_then(Value::as_f64).unwrap_or(0.0).abs();
            for (key, expected) in e {
                let scale = if key == "lower" || key == "upper" { size("diff").max(size("lower")).max(size("upper")) } else { 0.0 };
                agree(a.get(key).unwrap_or(&Value::Null), expected, &format!("{path}.{key}"), scale);
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

#[test]
fn comparisons_agree_with_the_references() {
    let path = format!("{}/../../src/analyses/references/dunnett-tests.json", env!("CARGO_MANIFEST_DIR"));
    let references: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for case in references["cases"].as_array().unwrap() {
        let output = run(&case["input"]).unwrap();
        agree(&output["comparisons"], &case["comparisons"], case["name"].as_str().unwrap(), 0.0);
    }
}

const SUPPLIERS: [[f64; 6]; 4] = [
    [50.4, 51.6, 56.0, 53.6, 48.1, 52.0],
    [54.0, 55.9, 51.6, 56.1, 56.1, 59.3],
    [50.8, 51.2, 46.4, 55.4, 45.4, 52.6],
    [55.7, 54.4, 54.9, 54.9, 57.4, 56.2],
];

fn input(comparisons: Value) -> Value {
    json!({ "levels": SUPPLIERS, "equalVariances": true, "level": 0.95, "comparisons": comparisons })
}

fn printed(value: &Value, digits: usize) -> String {
    let text = format!("{:.digits$}", value.as_f64().unwrap());
    if text.trim_start_matches(['-', '0', '.']).is_empty() { "0".to_owned() } else { text }
}

/// The Learn article's worked example, to the digits it prints.
#[test]
fn the_article_reads_these_numbers() {
    let output = run(&input(json!(["dunnett", "hsu"]))).unwrap();
    let (dunnett, hsu) = (&output["comparisons"][0], &output["comparisons"][1]);
    assert_eq!((printed(&dunnett["critical"], 3), printed(&hsu["critical"], 3)), ("2.540".to_owned(), "2.192".to_owned()));
    let pairs: Vec<[String; 3]> = dunnett["pairs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pair| [printed(&pair["lower"], 2), printed(&pair["upper"], 2), printed(&pair["p"], 3)])
        .collect();
    assert_eq!(pairs, [["-0.42", "7.52", "0.086"], ["-5.62", "2.32", "0.596"], ["-0.34", "7.61", "0.078"]]);
    let best: Vec<[String; 2]> =
        hsu["best"].as_array().unwrap().iter().map(|row| [printed(&row["lower"], 2), printed(&row["upper"], 2)]).collect();
    assert_eq!(best, [["-7.06", "0"], ["-3.51", "3.35"], ["-8.71", "0"], ["-3.35", "3.51"]]);
}

/// The analysis is the one it was: neither the other comparisons nor the shape of the output know of
/// the new settings unless the new comparisons are asked for.
#[test]
fn the_other_comparisons_stay_as_they_were() {
    let plain = run(&input(json!(["tukey", "fisher"]))).unwrap();
    let mut given = input(json!(["tukey", "fisher"]));
    given["control"] = json!(3);
    given["alternative"] = json!("less");
    given["best"] = json!("smallest");
    assert_eq!(plain, run(&given).unwrap());
    assert!(plain["comparisons"][0].get("best").is_none());
    let all = run(&input(json!(["tukey", "fisher", "dunnett", "hsu"]))).unwrap();
    assert_eq!(all["comparisons"][0], plain["comparisons"][0]);
    assert_eq!(all["comparisons"][1], plain["comparisons"][1]);
}

fn numbers(output: &Value, method: usize) -> Vec<(f64, f64, f64, f64)> {
    let comparison = &output["comparisons"][method];
    let rows = if comparison["best"].is_array() { &comparison["best"] } else { &comparison["pairs"] };
    let of = |row: &Value, key: &str| row[key].as_f64().unwrap_or(f64::NAN);
    rows.as_array().unwrap().iter().map(|row| (of(row, "diff"), of(row, "lower"), of(row, "upper"), of(row, "p"))).collect()
}

/// Turning every sign swaps higher for lower and the largest for the smallest; the order of the
/// levels, a shift of a billion and a scale of 2^±500 change nothing else.
#[test]
fn symmetries() {
    let mut higher = input(json!(["dunnett", "hsu"]));
    higher["alternative"] = json!("greater");
    let forward = run(&higher).unwrap();
    let mut turned = higher.clone();
    turned["levels"] = json!(SUPPLIERS.map(|level| level.map(|v| -v)));
    turned["alternative"] = json!("less");
    turned["best"] = json!("smallest");
    let back = run(&turned).unwrap();
    for method in 0..2 {
        for (a, b) in numbers(&forward, method).iter().zip(numbers(&back, method)) {
            assert_eq!((a.0, a.3), (-b.0, b.3));
            assert!(a.1 == -b.2 || (a.1.is_nan() && b.2.is_nan()), "{a:?} {b:?}");
            assert!(a.2 == -b.1 || (a.2.is_nan() && b.1.is_nan()), "{a:?} {b:?}");
        }
    }
    for (shift, scale) in [(1e9, 1.0), (0.0, 500f64.exp2()), (0.0, (-500f64).exp2())] {
        let mut moved = higher.clone();
        moved["levels"] = json!(SUPPLIERS.map(|level| level.map(|v| (v + shift) * scale)));
        let moved = run(&moved).unwrap();
        for method in 0..2 {
            for (a, b) in numbers(&forward, method).iter().zip(numbers(&moved, method)) {
                // A billion off, the values themselves keep about 1e-7 of a unit.
                let close = |a: f64, b: f64| (a - b).abs() <= 1e-6 * a.abs().max(1e-6) || (a.is_nan() && b.is_nan());
                assert!(close(a.0, b.0 / scale) && close(a.1, b.1 / scale) && close(a.2, b.2 / scale) && close(a.3, b.3), "{a:?} {b:?}");
            }
        }
    }
}

#[test]
fn edges() {
    let with = |levels: Value, more: Value| {
        let mut given = json!({ "levels": levels, "equalVariances": true, "level": 0.95, "comparisons": ["dunnett", "hsu"] });
        for (key, value) in more.as_object().unwrap() {
            given[key.as_str()] = value.clone();
        }
        run(&given)
    };
    // No error left, or none seen: the differences, and nothing that needs their spread.
    for levels in [json!([[1.0], [2.0], [4.0]]), json!([[5.0, 5.0], [6.0, 6.0], [5.0, 5.0]])] {
        let output = with(levels, json!({})).unwrap();
        assert!(output["comparisons"][0]["critical"].is_null() && output["comparisons"][1]["critical"].is_null());
        assert!(numbers(&output, 0).iter().chain(&numbers(&output, 1)).all(|row| row.0.is_finite() && row.1.is_nan() && row.3.is_nan()));
    }
    // The means tie at the top: neither is shown to be the best, nor not to be.
    let tie = with(json!([[1.0, 3.0], [1.0, 3.0], [-9.0, -11.0]]), json!({})).unwrap();
    let rows = numbers(&tie, 1);
    assert_eq!((rows[0], rows[0].0), (rows[1], 0.0));
    assert!(rows[0].1 < 0.0 && rows[0].2 > 0.0 && rows[2].2 == 0.0 && rows[2].3 < 0.05, "{rows:?}");
    // One clear best has the lower bound 0.
    let clear = with(json!([[1.0, 1.2], [9.0, 9.1], [2.0, 2.1]]), json!({})).unwrap();
    let rows = numbers(&clear, 1);
    assert!(rows[1].1 == 0.0 && rows[1].2 > 0.0 && rows[1].3 < 0.05 && rows[0].2 == 0.0 && rows[2].2 == 0.0, "{rows:?}");
    // The control must have values, equal variances are assumed, and Hsu's needs 50% or more.
    assert!(with(json!([[1.0, 2.0], [null], [3.0, 4.0]]), json!({ "control": 1 })).unwrap_err().contains("control level"));
    assert!(with(json!([[1.0, 2.0], [3.0, 4.0]]), json!({ "control": 9 })).unwrap_err().contains("control level"));
    assert!(with(json!([[1.0, 2.0], [3.0, 4.0]]), json!({ "equalVariances": false })).unwrap_err().contains("equal variances"));
    assert!(with(json!([[1.0, 2.0], [3.0, 4.0]]), json!({ "level": 0.4 })).unwrap_err().contains("50%"));
    assert!(with(json!([[1.0, 2.0], [3.0, 4.0]]), json!({ "level": 0.4, "comparisons": ["dunnett"] })).is_ok());
    assert!(with(json!([[1.0, 2.0], [3.0, 4.0]]), json!({ "best": "middling" })).is_err());
}

/// The dialog's largest: 30 levels, every size different, by both methods.
#[test]
fn thirty_levels_of_thirty_sizes() {
    let levels: Vec<Vec<f64>> =
        (0..30).map(|i| (0..i + 2).map(|j| f64::from((7 * i + 11 * j) % 13) + 0.1 * f64::from(i)).collect()).collect();
    let started = std::time::Instant::now();
    let output = run(&json!({ "levels": levels, "equalVariances": true, "level": 0.95, "comparisons": ["dunnett", "hsu"] })).unwrap();
    assert!(numbers(&output, 0).len() == 29 && numbers(&output, 1).len() == 30);
    assert!(numbers(&output, 1).iter().all(|row| row.1 <= 0.0 && row.2 >= 0.0 && row.3 > 0.0 && row.3 < 1.0));
    println!("{:?}", started.elapsed());
}

/// Damaged inputs: a result or a refusal, never a panic, in bounded time.
#[test]
fn damaged_inputs_are_answered() {
    let mut state = 0x5EED_u64;
    let mut next = move |n: u64| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) % n
    };
    let odd =
        [json!(null), json!(0.0), json!(1e308), json!(-1e308), json!(1e-308), json!(5e-324), json!(1e9), json!("x"), json!(3.5), json!(-2)];
    for _ in 0..3000 {
        let levels: Vec<Vec<Value>> = (0..next(5))
            .map(|_| {
                (0..next(5)).map(|_| if next(8) == 0 { odd[next(odd.len() as u64) as usize].clone() } else { json!(next(4)) }).collect()
            })
            .collect();
        let level = [0.95, 0.5, 0.999, 0.01, 1.0][next(5) as usize];
        let comparisons = [["dunnett", "hsu"], ["hsu", "dunnett"]][next(2) as usize];
        let alternative = ["not-equal", "less", "greater"][next(3) as usize];
        let best = ["largest", "smallest"][next(2) as usize];
        let (equal, control) = (next(9) > 0, next(5));
        let mut given = json!({ "levels": levels, "equalVariances": equal, "level": level, "comparisons": comparisons,
            "control": control, "alternative": alternative, "best": best });
        if next(10) == 0 {
            let keys = ["levels", "level", "comparisons", "control", "alternative", "best"];
            given[keys[next(6) as usize]] = odd[next(odd.len() as u64) as usize].clone();
        }
        if let Ok(output) = run(&given) {
            for (_, lower, upper, p) in numbers(&output, 0).into_iter().chain(numbers(&output, 1)) {
                assert!(p.is_nan() || (0.0..=1.0).contains(&p), "{given}");
                assert!(lower.is_nan() || upper.is_nan() || lower <= upper, "{given}");
            }
        }
    }
}
